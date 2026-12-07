//! A small file copied in one blocking call (17.5ak's lever left untried
//! overnight, tried at the owner's word on 2026-12-07: *"go ahead and try
//! it and then test it with our own benchmarks"*). Its before-look, the
//! copy, the access list and the after-look run in one trip off the async
//! runtime, instead of a trip each; every safety step stays.
//!
//! ⚠ Cleared in the 2026-12-06 check (`docs/legal-review.md`, one blocking
//! call per small file): one task does all of one file, so a file's copy is
//! never split into separately queued work items (Google/Actifio
//! US 10,089,185).

use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use freally_core::meta::{MetaApplyOutcome, MetaOps, MetaPolicy, MetaSnapshot};
use freally_core::{
    CopyControl, CopyError, CopyEvent, CopyOptions, CopyReport, FastCopyHook, FastCopyHookOutcome,
    ONE_CALL_LIMIT, copy_file,
};
use tokio::sync::mpsc;

#[derive(Debug, Default)]
struct Hook {
    one_call: AtomicUsize,
    async_way: AtomicUsize,
    one_call_thread: Mutex<Option<std::thread::ThreadId>>,
    /// Write to the source while the copy runs.
    tamper: bool,
    /// Leave half a file and fail.
    fail: bool,
}

impl FastCopyHook for Hook {
    fn try_copy<'a>(
        &'a self,
        src: PathBuf,
        dst: PathBuf,
        _opts: CopyOptions,
        _ctrl: CopyControl,
        events: mpsc::Sender<CopyEvent>,
    ) -> Pin<Box<dyn Future<Output = Result<FastCopyHookOutcome, CopyError>> + Send + 'a>> {
        self.async_way.fetch_add(1, Ordering::SeqCst);
        Box::pin(async move {
            let bytes = std::fs::copy(&src, &dst).map_err(|e| CopyError::from_io(&src, &dst, e))?;
            let _ = events
                .send(CopyEvent::Started {
                    src: src.clone(),
                    dst: dst.clone(),
                    total_bytes: bytes,
                })
                .await;
            let _ = events
                .send(CopyEvent::Completed {
                    src: src.clone(),
                    bytes,
                    duration: std::time::Duration::ZERO,
                    rate_bps: 0,
                })
                .await;
            Ok(FastCopyHookOutcome::Done(CopyReport {
                src,
                dst,
                bytes,
                duration: std::time::Duration::ZERO,
                rate_bps: 0,
                source_changed: None,
            }))
        })
    }

    fn copy_small_blocking(
        &self,
        src: &Path,
        dst: &Path,
        _source: &std::fs::Metadata,
    ) -> Option<std::io::Result<()>> {
        self.one_call.fetch_add(1, Ordering::SeqCst);
        *self.one_call_thread.lock().unwrap() = Some(std::thread::current().id());
        if self.fail {
            std::fs::write(dst, b"half").unwrap();
            return Some(Err(std::io::Error::other("the disk said no")));
        }
        let copied = std::fs::copy(src, dst).map(|_| ());
        if self.tamper {
            let mut text = std::fs::read(src).unwrap();
            text.extend_from_slice(b" and more");
            std::fs::write(src, text).unwrap();
        }
        Some(copied)
    }
}

#[derive(Debug, Default)]
struct AccessLists(AtomicUsize);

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
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

fn opts(hook: &Arc<Hook>) -> CopyOptions {
    CopyOptions {
        fast_copy_hook: Some(hook.clone()),
        ..CopyOptions::default()
    }
}

async fn copied(
    src: &Path,
    dst: &Path,
    opts: CopyOptions,
) -> (Result<CopyReport, CopyError>, Vec<CopyEvent>) {
    let (tx, mut rx) = mpsc::channel::<CopyEvent>(64);
    let result = copy_file(src, dst, opts, CopyControl::new(), tx).await;
    let mut seen = Vec::new();
    while let Ok(event) = rx.try_recv() {
        seen.push(event);
    }
    (result, seen)
}

fn names(seen: &[CopyEvent]) -> Vec<&'static str> {
    seen.iter()
        .map(|e| match e {
            CopyEvent::Started { .. } => "Started",
            CopyEvent::Completed { .. } => "Completed",
            CopyEvent::SourceChanged { .. } => "SourceChanged",
            CopyEvent::Failed { .. } => "Failed",
            _ => "other",
        })
        .filter(|n| *n != "other")
        .collect()
}

#[tokio::test(flavor = "current_thread")]
async fn a_small_file_is_copied_in_one_blocking_call_off_the_runtime() {
    let d = tempfile::tempdir().unwrap();
    let (src, dst) = (d.path().join("a.txt"), d.path().join("b.txt"));
    std::fs::write(&src, vec![7u8; 4096]).unwrap();
    let hook = Arc::new(Hook::default());

    let (result, seen) = copied(&src, &dst, opts(&hook)).await;

    let report = result.expect("copied");
    assert_eq!(report.bytes, 4096);
    assert_eq!(std::fs::read(&dst).unwrap(), vec![7u8; 4096]);
    assert_eq!(hook.one_call.load(Ordering::SeqCst), 1, "one blocking call");
    assert_eq!(
        hook.async_way.load(Ordering::SeqCst),
        0,
        "and not the async way"
    );
    assert_ne!(
        *hook.one_call_thread.lock().unwrap(),
        Some(std::thread::current().id()),
        "the call ran off the runtime's own thread"
    );
    assert_eq!(
        names(&seen),
        ["Started", "Completed"],
        "each once, in order"
    );
    assert!(report.source_changed.is_none());
}

#[tokio::test(flavor = "current_thread")]
async fn a_file_past_the_limit_goes_the_async_way() {
    let d = tempfile::tempdir().unwrap();
    let (src, dst) = (d.path().join("big.bin"), d.path().join("big-copy.bin"));
    std::fs::write(&src, vec![1u8; ONE_CALL_LIMIT as usize + 1]).unwrap();
    let hook = Arc::new(Hook::default());

    let (result, _) = copied(&src, &dst, opts(&hook)).await;

    result.expect("copied");
    assert_eq!(hook.one_call.load(Ordering::SeqCst), 0);
    assert_eq!(hook.async_way.load(Ordering::SeqCst), 1);
}

#[tokio::test(flavor = "current_thread")]
async fn a_source_changed_under_the_one_call_is_still_caught() {
    let d = tempfile::tempdir().unwrap();
    let (src, dst) = (d.path().join("a.txt"), d.path().join("b.txt"));
    std::fs::write(&src, b"the first words").unwrap();
    let hook = Arc::new(Hook {
        tamper: true,
        ..Hook::default()
    });

    let (result, seen) = copied(&src, &dst, opts(&hook)).await;

    let report = result.expect("kept, by the default Warn");
    assert_eq!(hook.one_call.load(Ordering::SeqCst), 1);
    assert!(report.source_changed.is_some(), "the report says it tore");
    assert_eq!(
        names(&seen),
        ["Started", "SourceChanged", "Completed"],
        "the verdict before the file's Completed"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn a_failed_one_call_fails_the_file_and_leaves_no_partial() {
    let d = tempfile::tempdir().unwrap();
    let (src, dst) = (d.path().join("a.txt"), d.path().join("b.txt"));
    std::fs::write(&src, b"words").unwrap();
    let hook = Arc::new(Hook {
        fail: true,
        ..Hook::default()
    });

    let (result, seen) = copied(&src, &dst, opts(&hook)).await;

    assert!(result.is_err());
    assert_eq!(names(&seen), ["Failed"]);
    assert!(!dst.exists(), "the half file is removed");
    assert_eq!(
        std::fs::read(&src).unwrap(),
        b"words",
        "the source untouched"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn the_access_list_is_still_copied_in_the_one_call() {
    let d = tempfile::tempdir().unwrap();
    let (src, dst) = (d.path().join("a.txt"), d.path().join("b.txt"));
    std::fs::write(&src, b"words").unwrap();
    let hook = Arc::new(Hook::default());
    let lists = Arc::new(AccessLists::default());
    let mut options = opts(&hook);
    options.meta_ops = Some(lists.clone());
    options.meta_policy.preserve_nt_acls = true;

    let (result, _) = copied(&src, &dst, options).await;

    result.expect("copied");
    assert_eq!(hook.one_call.load(Ordering::SeqCst), 1);
    assert_eq!(
        lists.0.load(Ordering::SeqCst),
        1,
        "its access list copied once"
    );
}
