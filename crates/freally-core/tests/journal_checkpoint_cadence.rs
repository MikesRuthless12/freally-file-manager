//! O-1 (Gemini, 2026-12-01): a journaled copy checkpointed on the progress
//! event's cadence, every 50 ms: each time a flush, an fdatasync and a
//! journal transaction, twenty a second per file, which cut a disk's
//! sequential speed. A checkpoint is due every few seconds now, the first
//! one still at once so a short copy is on record.

use std::future::Future;
use std::path::Path;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use freally_core::{CopyControl, CopyOptions, JournalSink, ResumePlan, ShapeSink, copy_file};
use tokio::sync::mpsc;

#[derive(Debug, Default)]
struct Counting {
    checkpoints: AtomicU64,
}

impl JournalSink for Counting {
    fn checkpoint(&self, _: u64, _: &Path, _: u64, _: u64, _: [u8; 32]) {
        self.checkpoints.fetch_add(1, Ordering::SeqCst);
    }
    fn finish_file(&self, _: u64, _: &Path, _: u64, _: [u8; 32]) {}
    fn resume_plan(&self, _: u64) -> ResumePlan {
        ResumePlan::Restart
    }
    fn finish_job_succeeded(&self) {}
    fn finish_job_failed(&self) {}
    fn finish_job_cancelled(&self) {}
}

/// Holds each read for 10 ms, so the copy takes about two thirds of a second.
#[derive(Debug)]
struct Pacing;

impl ShapeSink for Pacing {
    fn permit<'a>(&'a self, _: u64) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        Box::pin(tokio::time::sleep(Duration::from_millis(10)))
    }
    fn is_limiting(&self) -> bool {
        true
    }
}

#[tokio::test]
async fn a_journaled_copy_checkpoints_every_few_seconds_not_every_tick() {
    let dir = tempfile::tempdir().unwrap();
    let (src, dst) = (dir.path().join("src.bin"), dir.path().join("dst.bin"));
    let body: Vec<u8> = (0..4 * 1024 * 1024).map(|i| (i % 251) as u8).collect();
    std::fs::write(&src, &body).unwrap();
    let journal = Arc::new(Counting::default());
    let opts = CopyOptions {
        journal: Some(journal.clone()),
        shape: Some(Arc::new(Pacing)),
        buffer_size: 64 * 1024,
        ..CopyOptions::default()
    };
    let (tx, mut rx) = mpsc::channel(1024);
    let drain = tokio::spawn(async move { while rx.recv().await.is_some() {} });
    copy_file(&src, &dst, opts, CopyControl::new(), tx)
        .await
        .expect("the copy succeeds");
    drain.await.unwrap();
    assert_eq!(std::fs::read(&dst).unwrap(), body);
    let n = journal.checkpoints.load(Ordering::SeqCst);
    assert!(
        (1..=2).contains(&n),
        "{n} checkpoints in a copy of under a second"
    );
}
