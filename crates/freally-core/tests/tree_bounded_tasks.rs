//! O-2 (Gemini, 2026-12-01): a tree copy spawned one task for every file
//! the walk found before taking a concurrency permit, and reaped none until
//! the walk ended: a million-file tree held a million live tasks, and an
//! Abort waited for the whole walk. A file's task is spawned once a permit
//! is free, and finished ones are reaped as the copy goes.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use freally_core::{CopyControl, ShapeSink, TreeOptions, copy_tree};
use tokio::sync::mpsc;

/// Holds each read a little, so the copy is still going while it's watched.
#[derive(Debug)]
struct Pacing;

impl ShapeSink for Pacing {
    fn permit<'a>(&'a self, _: u64) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        Box::pin(tokio::time::sleep(Duration::from_millis(2)))
    }
    fn is_limiting(&self) -> bool {
        true
    }
}

#[tokio::test]
async fn a_tree_copy_keeps_no_more_tasks_alive_than_it_runs() {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("src");
    std::fs::create_dir(&src).unwrap();
    for i in 0..400 {
        std::fs::write(src.join(format!("f{i:04}.txt")), b"a small file").unwrap();
    }
    let dst = dir.path().join("dst");

    let mut opts = TreeOptions {
        concurrency: 2,
        ..TreeOptions::default()
    };
    opts.file.shape = Some(Arc::new(Pacing));

    let most = Arc::new(AtomicUsize::new(0));
    let watching = Arc::new(std::sync::atomic::AtomicBool::new(true));
    let watcher = {
        let (most, watching) = (most.clone(), watching.clone());
        tokio::spawn(async move {
            let metrics = tokio::runtime::Handle::current().metrics();
            while watching.load(Ordering::SeqCst) {
                most.fetch_max(metrics.num_alive_tasks(), Ordering::SeqCst);
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
        })
    };
    let (tx, mut rx) = mpsc::channel(4096);
    let drain = tokio::spawn(async move { while rx.recv().await.is_some() {} });
    copy_tree(&src, &dst, opts, CopyControl::new(), tx)
        .await
        .expect("the tree copies");
    watching.store(false, Ordering::SeqCst);
    watcher.await.unwrap();
    drain.await.unwrap();

    assert_eq!(std::fs::read_dir(&dst).unwrap().count(), 400);
    // Two copies, the watcher, the drain and the walker's blocking task,
    // with a little room: never one per file.
    let most = most.load(Ordering::SeqCst);
    assert!(most <= 12, "{most} tasks alive at once for a 400-file tree");
}
