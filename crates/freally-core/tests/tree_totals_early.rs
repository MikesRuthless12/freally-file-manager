//! A tree's totals are whole early, not as its copy goes: the walk runs ahead
//! of the copy. Since Gemini's O-2 (a copy permit before each file's task)
//! the dispatcher held the walker's two-chunk channel for a chunk's whole
//! copy, so the totals grew with the copy, and a copy's percent read 96 % of
//! the first chunk, then fell to 34 % when the rest was found (the app leg's
//! copy.verify-progress, 2026-12-03).

use freally_core::{CopyControl, CopyEvent, TreeOptions, copy_tree};
use tokio::sync::mpsc;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_trees_totals_are_whole_long_before_its_copy_is() {
    const FILES: u64 = 3000; // several of the walker's chunks (256, 512, 1024, …)
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("src");
    std::fs::create_dir(&src).unwrap();
    for i in 0..FILES {
        std::fs::write(src.join(format!("f{i:05}.bin")), [7u8; 64]).unwrap();
    }
    let opts = TreeOptions {
        concurrency: 1,
        ..TreeOptions::default()
    };
    let (tx, mut rx) = mpsc::channel(1024);
    let seen = tokio::spawn(async move {
        let mut progress = Vec::new();
        while let Some(event) = rx.recv().await {
            if let CopyEvent::TreeProgress {
                files_done,
                files_total,
                ..
            } = event
            {
                progress.push((files_done, files_total));
            }
        }
        progress
    });
    copy_tree(&src, &dir.path().join("dst"), opts, CopyControl::new(), tx)
        .await
        .unwrap();
    let progress = seen.await.unwrap();
    assert_eq!(
        progress.last().map(|p| p.0),
        Some(FILES),
        "every file copied"
    );
    let whole_at = progress
        .iter()
        .find(|(_, total)| *total == FILES)
        .map(|(done, _)| *done)
        .unwrap();
    assert!(
        whole_at < FILES / 2,
        "the totals were whole only once {whole_at} of {FILES} files were copied"
    );
}
