//! A job's verify pass in its progress (owner, 2026-11-21: "if verify is
//! on, is copying half of the progressbar percentage and then verifying the
//! other half, and does it keep a timer countdown for verifying, or does it
//! even have the percentage in the progressbar for verifying the files
//! after they have been copied, if not then it should").
//!
//! Until then a single file's verify reset the job's bar to 0 % and filled
//! it again, a folder's verify events overwrote the whole job's progress
//! with one file's, and the time left never counted the verify. With
//! verify on, a job's work is its bytes copied and its bytes verified: the
//! bar is the two halves of one whole, and the time left is what remains
//! of both at the job's own pace so far.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The verify passes of one job, file by file (several at once in a
/// folder).
#[derive(Debug, Default)]
pub struct VerifyTally {
    /// Each file's verify under way: bytes verified so far, and its size.
    under_way: HashMap<PathBuf, (u64, u64)>,
    /// Bytes of the files whose verify finished.
    finished: u64,
}

impl VerifyTally {
    pub fn started(&mut self, src: &Path, total: u64) {
        self.under_way.insert(src.to_path_buf(), (0, total));
    }

    pub fn progress(&mut self, src: &Path, bytes: u64) {
        if let Some(file) = self.under_way.get_mut(src) {
            file.0 = bytes.min(file.1);
        }
    }

    pub fn completed(&mut self, src: &Path) {
        if let Some((_, total)) = self.under_way.remove(src) {
            self.finished += total;
        }
    }

    fn under_way_verified(&self) -> u64 {
        self.under_way.values().map(|(bytes, _)| *bytes).sum()
    }

    fn under_way_size(&self) -> u64 {
        self.under_way.values().map(|(_, size)| *size).sum()
    }
}

/// A job's bytes copied and bytes verified, of its `total`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Work {
    pub copied: u64,
    pub verified: u64,
    pub total: u64,
}

impl Work {
    /// The job's work from what the engine reported. In a folder the
    /// engine counts a file's bytes (`reported`, from `TreeProgress`) once
    /// its copy *and* its verify are done, so a file being verified is
    /// copied already; a single file's copy counts as it goes, and is whole
    /// once its verify has started.
    pub fn of(in_tree: bool, reported: u64, total: u64, tally: &VerifyTally) -> Self {
        let (copied, verified) = if in_tree {
            (
                reported + tally.under_way_size(),
                reported + tally.under_way_verified(),
            )
        } else if tally.finished > 0 || !tally.under_way.is_empty() {
            (total, tally.finished + tally.under_way_verified())
        } else {
            (reported, 0)
        };
        Self {
            copied: copied.min(total),
            verified: verified.min(total),
            total,
        }
    }

    /// Time left for what remains of the copy and the verify together, at
    /// the job's own pace so far (each byte is read once by each pass).
    pub fn eta_seconds(&self, elapsed: Duration) -> Option<u64> {
        let all = self.total.saturating_mul(2);
        let done = self.copied + self.verified;
        if done == 0 || done >= all || elapsed.is_zero() {
            return None;
        }
        let per_second = done as f64 / elapsed.as_secs_f64();
        Some(((all - done) as f64 / per_second).ceil() as u64)
    }
}

/// The highest copy and verify figures a job has shown. A tree file's
/// verify ends, and leaves the tally, a moment before the tree counts the
/// file as done; a flush in that moment saw the file in neither, and the
/// bar fell by its share (the app leg's `copy.verify-progress`, 2026-12-03:
/// "86 → 94 → 99 → 34"). The work only ever grows, so neither figure is
/// shown below its highest.
#[derive(Debug, Default, Clone, Copy)]
pub struct Floor {
    copied: u64,
    verified: u64,
}

impl Floor {
    /// `work`, with each figure no lower than it has been.
    pub fn raise(&mut self, work: Work) -> Work {
        self.copied = self.copied.max(work.copied).min(work.total);
        self.verified = self.verified.max(work.verified).min(work.total);
        Work {
            copied: self.copied,
            verified: self.verified,
            total: work.total,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_file_is_copied_then_verified_one_whole() {
        let src = Path::new("C:/a.bin");
        let mut tally = VerifyTally::default();
        // Copying: half of it.
        assert_eq!(
            Work::of(false, 500, 1000, &tally),
            Work {
                copied: 500,
                verified: 0,
                total: 1000
            }
        );
        // Its verify under way: the copy is whole, the verify counts.
        tally.started(src, 1000);
        tally.progress(src, 250);
        assert_eq!(
            Work::of(false, 990, 1000, &tally),
            Work {
                copied: 1000,
                verified: 250,
                total: 1000
            }
        );
        tally.completed(src);
        assert_eq!(
            Work::of(false, 1000, 1000, &tally),
            Work {
                copied: 1000,
                verified: 1000,
                total: 1000
            }
        );
    }

    #[test]
    fn a_folder_counts_every_file_being_verified_never_one_for_the_job() {
        let (a, b) = (Path::new("C:/d/a"), Path::new("C:/d/b"));
        let mut tally = VerifyTally::default();
        // 400 of 1000 bytes done (copied and verified); `a` (200) and `b`
        // (300) copied and being verified.
        tally.started(a, 200);
        tally.started(b, 300);
        tally.progress(a, 100);
        tally.progress(b, 150);
        assert_eq!(
            Work::of(true, 400, 1000, &tally),
            Work {
                copied: 900,
                verified: 650,
                total: 1000
            }
        );
        // `a`'s verify done: the engine now counts it in its own bytes.
        tally.completed(a);
        assert_eq!(
            Work::of(true, 600, 1000, &tally),
            Work {
                copied: 900,
                verified: 750,
                total: 1000
            }
        );
    }

    #[test]
    fn a_file_leaving_the_verify_before_the_tree_counts_it_never_takes_the_bar_back() {
        // The tree's order (2026-12-03, the app leg's copy.verify-progress red,
        // "86 → 94 → 99 → 34"): a file's VerifyCompleted leaves the tally, and
        // only then does the tree's TreeProgress count it as done. A flush in
        // between saw the file in neither, and the bar fell by its share.
        let big = Path::new("C:/d/big");
        let mut tally = VerifyTally::default();
        let mut floor = Floor::default();
        tally.started(big, 600);
        tally.progress(big, 600);
        let before = floor.raise(Work::of(true, 300, 1000, &tally));
        assert_eq!((before.copied, before.verified), (900, 900));
        tally.completed(big); // the verify is over; the tree has not said so yet
        let between = floor.raise(Work::of(true, 300, 1000, &tally));
        assert_eq!(
            (between.copied, between.verified),
            (900, 900),
            "never below what was shown"
        );
        let after = floor.raise(Work::of(true, 900, 1000, &tally)); // TreeProgress counted it
        assert_eq!((after.copied, after.verified), (900, 900));
    }

    #[test]
    fn the_time_left_counts_the_verify_too() {
        // Half the copy in 10 s, nothing verified: three halves remain.
        let w = Work {
            copied: 500,
            verified: 0,
            total: 1000,
        };
        assert_eq!(w.eta_seconds(Duration::from_secs(10)), Some(30));
        // Copied, half verified in 15 s: one half remains.
        let w = Work {
            copied: 1000,
            verified: 500,
            total: 1000,
        };
        assert_eq!(w.eta_seconds(Duration::from_secs(15)), Some(5));
        let done = Work {
            copied: 1000,
            verified: 1000,
            total: 1000,
        };
        assert_eq!(done.eta_seconds(Duration::from_secs(20)), None);
    }
}
