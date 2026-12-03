//! A tree's journal file numbers start where its options say: a job of
//! several items gives each item numbers of its own, so the items' rows
//! never overwrite one another (owner, 2026-12-02).

use std::path::Path;
use std::sync::{Arc, Mutex};

use freally_core::{CopyControl, CopyOptions, JournalSink, ResumePlan, TreeOptions, copy_tree};
use tokio::sync::mpsc;

#[derive(Debug, Default)]
struct Seen(Mutex<Vec<u64>>);

impl JournalSink for Seen {
    fn checkpoint(&self, idx: u64, _: &Path, _: u64, _: u64, _: [u8; 32]) {
        self.0.lock().unwrap().push(idx);
    }
    fn finish_file(&self, idx: u64, _: &Path, _: u64, _: [u8; 32]) {
        self.0.lock().unwrap().push(idx);
    }
    fn resume_plan(&self, _: u64) -> ResumePlan {
        ResumePlan::Restart
    }
    fn finish_job_succeeded(&self) {}
    fn finish_job_failed(&self) {}
    fn finish_job_cancelled(&self) {}
}

#[tokio::test]
async fn a_trees_journal_numbers_start_at_its_base() {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("src");
    std::fs::create_dir(&src).unwrap();
    std::fs::write(src.join("a.bin"), b"a").unwrap();
    std::fs::write(src.join("b.bin"), b"b").unwrap();
    let sink = Arc::new(Seen::default());
    let base = 7u64 << 32;
    let file = CopyOptions {
        journal: Some(sink.clone()),
        journal_file_idx: base,
        ..CopyOptions::default()
    };
    let opts = TreeOptions {
        file,
        ..TreeOptions::default()
    };
    let (tx, mut rx) = mpsc::channel(256);
    let drain = tokio::spawn(async move { while rx.recv().await.is_some() {} });
    copy_tree(&src, &dir.path().join("dst"), opts, CopyControl::new(), tx)
        .await
        .unwrap();
    drain.await.unwrap();
    let seen = sink.0.lock().unwrap().clone();
    assert!(!seen.is_empty());
    assert!(
        seen.iter().all(|&i| (base..base + 2).contains(&i)),
        "{seen:?}"
    );
}
