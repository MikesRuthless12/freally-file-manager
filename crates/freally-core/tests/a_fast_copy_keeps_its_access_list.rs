//! RC mark, 2026-11-18: build 4's app leg (`@settings.preserve-acls`)
//! found a copy made by the native fast path (`CopyFileExW`) without its
//! file's own access list. `copy_file` returned as soon as the fast hook
//! was done, before the security-metadata step, and `CopyFileExW` does
//! not carry a file's own DACL entries.

use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use freally_core::{
    CopyControl, CopyError, CopyEvent, CopyOptions, CopyReport, FastCopyHook, FastCopyHookOutcome,
    MetaApplyOutcome, MetaOps, MetaPolicy, MetaSnapshot, copy_file,
};
use tokio::sync::mpsc;

/// A fast path that copies the bytes and nothing else, as `CopyFileExW`
/// leaves a file's own access list behind.
#[derive(Debug, Default)]
struct BytesOnly;

impl FastCopyHook for BytesOnly {
    fn try_copy<'a>(
        &'a self,
        src: PathBuf,
        dst: PathBuf,
        _opts: CopyOptions,
        _ctrl: CopyControl,
        _events: mpsc::Sender<CopyEvent>,
    ) -> Pin<Box<dyn Future<Output = Result<FastCopyHookOutcome, CopyError>> + Send + 'a>> {
        Box::pin(async move {
            let bytes = tokio::fs::read(&src).await.expect("read source");
            tokio::fs::write(&dst, &bytes).await.expect("write dest");
            Ok(FastCopyHookOutcome::Done(CopyReport {
                src,
                dst,
                bytes: bytes.len() as u64,
                duration: Duration::ZERO,
                rate_bps: 0,
                source_changed: None,
            }))
        })
    }
}

/// Counts the access lists it is asked to copy.
#[derive(Debug, Default)]
struct AccessLists {
    copied: AtomicU64,
}

impl MetaOps for AccessLists {
    fn capture(&self, _path: &Path) -> std::io::Result<MetaSnapshot> {
        Ok(MetaSnapshot::default())
    }
    fn apply(
        &self,
        _path: &Path,
        _snapshot: &MetaSnapshot,
        _policy: &MetaPolicy,
    ) -> std::io::Result<MetaApplyOutcome> {
        Ok(MetaApplyOutcome::default())
    }
    fn copy_access_control(&self, _src: &Path, _dst: &Path) -> std::io::Result<()> {
        self.copied.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

async fn fast_copy(preserve_acls: bool) -> u64 {
    let dir = tempfile::tempdir().expect("tempdir");
    let src = dir.path().join("guarded.txt");
    let dst = dir.path().join("copy.txt");
    tokio::fs::write(&src, b"kept to its own readers\n")
        .await
        .expect("write source");
    let lists = Arc::new(AccessLists::default());
    let mut opts = CopyOptions {
        fast_copy_hook: Some(Arc::new(BytesOnly)),
        meta_ops: Some(lists.clone()),
        ..CopyOptions::default()
    };
    opts.preserve_security_metadata = false;
    opts.meta_policy.preserve_nt_acls = preserve_acls;
    let (tx, mut rx) = mpsc::channel(64);
    let drain = tokio::spawn(async move { while rx.recv().await.is_some() {} });
    copy_file(&src, &dst, opts, CopyControl::new(), tx)
        .await
        .expect("copy");
    drain.await.expect("drain");
    assert_eq!(
        tokio::fs::read(&dst).await.expect("read copy"),
        b"kept to its own readers\n"
    );
    lists.copied.load(Ordering::SeqCst)
}

#[tokio::test]
async fn a_file_copied_by_the_fast_path_gets_its_own_access_list() {
    assert_eq!(
        fast_copy(true).await,
        1,
        "Preserve ACLs on: the fast copy keeps the file's own list"
    );
}

#[tokio::test]
async fn with_preserve_acls_off_the_fast_path_leaves_the_list_alone() {
    assert_eq!(fast_copy(false).await, 0);
}
