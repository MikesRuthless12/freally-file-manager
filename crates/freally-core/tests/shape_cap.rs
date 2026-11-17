//! The bandwidth cap (Settings → bandwidth, Fixed or Schedule) holds for
//! every copy, not only for the ones that happen to take the engine's own
//! loop.
//!
//! Found by the app leg (2026-11-17): with a 2 MiB/s cap set, a tree of
//! 8 000 small files still copied whole in about a second. Every file went
//! through the fast-copy hook (reflink / `CopyFileExW`), which moves the
//! bytes itself and never asks the shaping bucket; only the dense loop
//! does. While a cap is limiting, the engine now takes the loop that honours
//! it. With no cap, the fast path is untouched.

use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use freally_core::{
    CopyControl, CopyError, CopyEvent, CopyOptions, CopyReport, FastCopyHook, FastCopyHookOutcome,
    ShapeSink, copy_file,
};
use tokio::sync::mpsc;

/// A fast path that copies the bytes itself and counts its calls.
#[derive(Debug, Default)]
struct CountingHook {
    calls: AtomicU64,
}

impl FastCopyHook for CountingHook {
    fn try_copy<'a>(
        &'a self,
        src: PathBuf,
        dst: PathBuf,
        _opts: CopyOptions,
        _ctrl: CopyControl,
        _events: mpsc::Sender<CopyEvent>,
    ) -> Pin<Box<dyn Future<Output = Result<FastCopyHookOutcome, CopyError>> + Send + 'a>> {
        self.calls.fetch_add(1, Ordering::SeqCst);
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

/// A shaping bucket that grants at once and records every byte asked of it.
#[derive(Debug)]
struct RecordingSink {
    limiting: bool,
    permitted: AtomicU64,
}

impl ShapeSink for RecordingSink {
    fn permit<'a>(&'a self, bytes: u64) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        self.permitted.fetch_add(bytes, Ordering::SeqCst);
        Box::pin(async {})
    }

    fn is_limiting(&self) -> bool {
        self.limiting
    }
}

const LEN: usize = 256 * 1024;

/// Copy one file of `LEN` bytes with the hook and the sink attached.
async fn copy_with(limiting: bool) -> (Arc<CountingHook>, Arc<RecordingSink>) {
    let dir = tempfile::tempdir().expect("tempdir");
    let src = dir.path().join("src.bin");
    let dst = dir.path().join("dst.bin");
    let body: Vec<u8> = (0..LEN).map(|i| (i % 251) as u8).collect();
    tokio::fs::write(&src, &body).await.expect("write source");

    let hook = Arc::new(CountingHook::default());
    let sink = Arc::new(RecordingSink {
        limiting,
        permitted: AtomicU64::new(0),
    });
    let opts = CopyOptions {
        fast_copy_hook: Some(hook.clone()),
        shape: Some(sink.clone()),
        ..CopyOptions::default()
    };
    let (tx, mut rx) = mpsc::channel(256);
    let drain = tokio::spawn(async move { while rx.recv().await.is_some() {} });
    copy_file(&src, &dst, opts, CopyControl::new(), tx)
        .await
        .expect("copy");
    drain.await.expect("drain");
    assert_eq!(
        tokio::fs::read(&dst).await.expect("read dest"),
        body,
        "the copy is whole"
    );
    (hook, sink)
}

#[tokio::test]
async fn a_limiting_cap_takes_every_byte_through_its_bucket() {
    let (hook, sink) = copy_with(true).await;
    assert_eq!(
        hook.calls.load(Ordering::SeqCst),
        0,
        "the fast path moves bytes the cap never sees"
    );
    assert_eq!(sink.permitted.load(Ordering::SeqCst), LEN as u64);
}

#[tokio::test]
async fn with_no_cap_the_fast_path_still_copies() {
    let (hook, _sink) = copy_with(false).await;
    assert_eq!(hook.calls.load(Ordering::SeqCst), 1);
}
