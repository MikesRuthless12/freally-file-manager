//! A destination past Windows' old 260-character limit copies on the fast
//! path (owner, 2026-11-21: "what happens if there is too long of a path
//! from one place to another"). Rust's own file calls take a long absolute
//! path in its `\\?\` form by themselves; the Win32 calls this crate makes
//! (`CopyFile2`, `CreateFileW`, …) were handed the path raw, and without
//! Windows' long-path setting and a long-path-aware program Windows refuses
//! a raw path that long.
#![cfg(windows)]

use std::path::PathBuf;

use freally_core::{CopyControl, CopyEvent, CopyOptions};
use freally_platform::{ChosenStrategy, fast_copy};
use tempfile::tempdir;
use tokio::sync::mpsc;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_file_copies_on_the_fast_path_into_a_folder_past_260_characters() {
    let dir = tempdir().unwrap();
    let src = dir.path().join("src.bin");
    let bytes: Vec<u8> = (0..64 * 1024u32).map(|i| (i % 251) as u8).collect();
    std::fs::write(&src, &bytes).unwrap();

    let mut deep: PathBuf = dir.path().to_path_buf();
    while deep.as_os_str().len() < 300 {
        deep.push("a-folder-name-forty-characters-long-xyz");
    }
    std::fs::create_dir_all(&deep).unwrap();
    let dst = deep.join("dst.bin");
    assert!(dst.as_os_str().len() > 260);

    let (tx, mut rx) = mpsc::channel::<CopyEvent>(1024);
    let drain = tokio::spawn(async move { while rx.recv().await.is_some() {} });
    let outcome = fast_copy(&src, &dst, CopyOptions::default(), CopyControl::new(), tx)
        .await
        .expect("a destination past 260 characters copies");
    drain.await.unwrap();

    assert_eq!(std::fs::read(&dst).unwrap(), bytes);
    assert_eq!(
        outcome.strategy,
        ChosenStrategy::CopyFileExW,
        "on the native fast path, not only through a fallback"
    );
}
