//! Side-by-side verification helpers.
//!
//! `verify_pair` hashes two files with the same algorithm and reports
//! whether they match. The copy engine's verify hook uses a more
//! targeted path (it hashes the source during the copy itself to avoid
//! a re-read), but this helper is what a caller uses when they already
//! have a source and destination on disk — e.g. verifying an older
//! copy, or a "re-verify from sidecar" user action.

use std::path::Path;

use freally_core::CopyControl;
use tokio::sync::mpsc;

use crate::algorithm::HashAlgorithm;
use crate::error::HashError;
use crate::event::HashEvent;
use crate::streaming::hash_file_async;

/// Result of a paired hash comparison.
#[derive(Debug, Clone)]
pub struct VerifyOutcome {
    pub algorithm: HashAlgorithm,
    pub src_digest: Vec<u8>,
    pub dst_digest: Vec<u8>,
    pub matched: bool,
}

impl VerifyOutcome {
    pub fn src_hex(&self) -> String {
        hex::encode(&self.src_digest)
    }
    pub fn dst_hex(&self) -> String {
        hex::encode(&self.dst_digest)
    }
}

/// Hash `src` and `dst` in parallel, return the two digests and
/// whether they match. Events from both streams are multiplexed onto
/// `events`. Cancellation on either stream aborts both (via the shared
/// `CopyControl`), and so does a side that fails or panics: the error
/// returned is that side's, never its sibling's "cancelled".
pub async fn verify_pair(
    src: &Path,
    dst: &Path,
    algorithm: HashAlgorithm,
    ctrl: CopyControl,
    events: mpsc::Sender<HashEvent>,
) -> Result<VerifyOutcome, HashError> {
    let src_path = src.to_path_buf();
    let dst_path = dst.to_path_buf();
    let ctrl_src = ctrl.clone();
    let ctrl_dst = ctrl.clone();
    let events_src = events.clone();
    let events_dst = events;

    let src_task = tokio::spawn(async move {
        let stop = StopSiblingUnlessDone::new(&ctrl_src);
        stop.done_if(hash_file_async(&src_path, algorithm, ctrl_src, events_src).await)
    });
    let dst_task = tokio::spawn(async move {
        let stop = StopSiblingUnlessDone::new(&ctrl_dst);
        stop.done_if(hash_file_async(&dst_path, algorithm, ctrl_dst, events_dst).await)
    });

    let (src_res, dst_res) = tokio::join!(src_task, dst_task);
    // A panicked task reads as cancelled; its guard has already stopped
    // the other side.
    let src_res = src_res.unwrap_or_else(|_| Err(HashError::cancelled(src)));
    let dst_res = dst_res.unwrap_or_else(|_| Err(HashError::cancelled(dst)));
    let (src_report, dst_report) = match (src_res, dst_res) {
        (Ok(s), Ok(d)) => (s, d),
        // The side that failed is the reason; the other was only stopped.
        (Err(e), Err(other)) if e.is_cancelled() && !other.is_cancelled() => return Err(other),
        (Err(e), _) | (_, Err(e)) => return Err(e),
    };

    let matched = src_report.digest == dst_report.digest;
    Ok(VerifyOutcome {
        algorithm,
        src_digest: src_report.digest,
        dst_digest: dst_report.digest,
        matched,
    })
}

/// Cancels the shared control when its side ends without a digest (an
/// error or a panic), so the sibling stops at its next chunk rather than
/// hashing to its end before the error is seen (Gemini's review, O-15).
struct StopSiblingUnlessDone {
    ctrl: CopyControl,
    done: bool,
}

impl StopSiblingUnlessDone {
    fn new(ctrl: &CopyControl) -> Self {
        Self {
            ctrl: ctrl.clone(),
            done: false,
        }
    }

    fn done_if<T>(mut self, res: Result<T, HashError>) -> Result<T, HashError> {
        self.done = res.is_ok();
        res
    }
}

impl Drop for StopSiblingUnlessDone {
    fn drop(&mut self) {
        if !self.done {
            self.ctrl.cancel();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn verify_pair_matches_identical_files() {
        let dir = tempdir().unwrap();
        let a = dir.path().join("a.bin");
        let b = dir.path().join("b.bin");
        let payload = vec![0xABu8; 4096];
        tokio::fs::write(&a, &payload).await.unwrap();
        tokio::fs::write(&b, &payload).await.unwrap();

        let (tx, _) = mpsc::channel::<HashEvent>(64);
        let outcome = verify_pair(&a, &b, HashAlgorithm::Sha256, CopyControl::new(), tx)
            .await
            .unwrap();
        assert!(outcome.matched);
        assert_eq!(outcome.src_hex(), outcome.dst_hex());
    }

    #[tokio::test]
    async fn verify_pair_detects_mismatch() {
        let dir = tempdir().unwrap();
        let a = dir.path().join("a.bin");
        let b = dir.path().join("b.bin");
        tokio::fs::write(&a, b"one").await.unwrap();
        tokio::fs::write(&b, b"two").await.unwrap();

        let (tx, _) = mpsc::channel::<HashEvent>(64);
        let outcome = verify_pair(&a, &b, HashAlgorithm::Sha256, CopyControl::new(), tx)
            .await
            .unwrap();
        assert!(!outcome.matched);
        assert_ne!(outcome.src_hex(), outcome.dst_hex());
    }

    /// O-15 (Gemini, 2026-12-01): one side failing at once (a missing
    /// file) left the other hashing to its end (100+ GiB, perhaps) before
    /// the error came back. The failure stops the sibling, and the error
    /// returned is the one that failed, never the sibling's "cancelled".
    /// A paused control holds the sibling, so the old code never returned.
    #[tokio::test]
    async fn a_side_that_fails_stops_the_other() {
        let dir = tempdir().unwrap();
        let present = dir.path().join("present.bin");
        let missing = dir.path().join("missing.bin");
        tokio::fs::write(&present, vec![7u8; 4096]).await.unwrap();

        for (src, dst) in [(&missing, &present), (&present, &missing)] {
            let ctrl = CopyControl::new();
            ctrl.pause();
            let (tx, _) = mpsc::channel::<HashEvent>(64);
            let res = tokio::time::timeout(
                std::time::Duration::from_secs(5),
                verify_pair(src, dst, HashAlgorithm::Sha256, ctrl, tx),
            )
            .await
            .expect("the failing side stops its sibling");
            let err = res.expect_err("a missing file can't verify");
            assert_eq!(err.kind, crate::error::HashErrorKind::NotFound, "{err}");
            assert_eq!(err.path, *missing);
        }
    }
}
