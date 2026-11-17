//! move_file / move_tree — same-volume rename fast path, and
//! cross-device fallback shaped by the strict_rename flag.

mod common;

use freally_core::{CopyControl, CopyEvent, MoveOptions, move_file, move_tree};
use tempfile::tempdir;
use tokio::sync::mpsc;

use common::write_random;

async fn run_move_file(
    src: &std::path::Path,
    dst: &std::path::Path,
    opts: MoveOptions,
) -> Result<freally_core::CopyReport, freally_core::CopyError> {
    let (tx, mut rx) = mpsc::channel::<CopyEvent>(256);
    let ctrl = CopyControl::new();
    let src = src.to_path_buf();
    let dst = dst.to_path_buf();
    let task = tokio::spawn(async move { move_file(&src, &dst, opts, ctrl, tx).await });
    while rx.recv().await.is_some() {}
    task.await.unwrap()
}

#[tokio::test]
async fn move_file_same_volume_is_atomic_rename() {
    let dir = tempdir().unwrap();
    let src = dir.path().join("a.bin");
    let dst = dir.path().join("b.bin");
    std::fs::write(&src, b"payload").unwrap();

    run_move_file(&src, &dst, MoveOptions::default())
        .await
        .unwrap();
    assert!(!src.exists(), "source should be gone after move");
    assert_eq!(std::fs::read(&dst).unwrap(), b"payload");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn move_file_into_nested_missing_parent_errors() {
    // Without create_dir_all the destination's parent is missing —
    // rename fails, and since it's NotFound (not EXDEV) the strict
    // path applies.
    let dir = tempdir().unwrap();
    let src = dir.path().join("a.bin");
    std::fs::write(&src, b"x").unwrap();
    let dst = dir.path().join("nope/nested/b.bin");

    let res = run_move_file(&src, &dst, MoveOptions::default()).await;
    assert!(res.is_err());
    assert!(src.exists(), "source must remain on rename failure");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn move_tree_same_volume_is_atomic_rename() {
    let dir = tempdir().unwrap();
    let src = dir.path().join("src");
    let dst = dir.path().join("dst");
    std::fs::create_dir_all(src.join("a/b")).unwrap();
    write_random(&src.join("a/b/f.bin"), 4096, 10);
    std::fs::write(src.join("top.txt"), b"top").unwrap();

    let (tx, mut rx) = mpsc::channel::<CopyEvent>(128);
    let ctrl = CopyControl::new();
    let src_task = src.clone();
    let dst_task = dst.clone();
    let task = tokio::spawn(async move {
        move_tree(&src_task, &dst_task, MoveOptions::default(), ctrl, tx).await
    });
    while rx.recv().await.is_some() {}
    task.await.unwrap().unwrap();

    assert!(!src.exists(), "source tree should be gone");
    assert!(dst.join("a/b/f.bin").is_file());
    assert_eq!(std::fs::read(dst.join("top.txt")).unwrap(), b"top");
}

/// Found by the app leg (2026-11-17, `@history.undo`): a folder moved on
/// one volume is a single rename, and the engine reported 0 files for it.
/// So the history recorded no file rows (Undo offered "0 of 0" to move
/// back), and the job's row said 0 files. The rename still happens at
/// once; the engine then reports every file it moved, as a copy does.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_renamed_tree_reports_every_file_it_moved() {
    let dir = tempdir().unwrap();
    let src = dir.path().join("src");
    let dst = dir.path().join("dst");
    std::fs::create_dir_all(src.join("a/b")).unwrap();
    std::fs::create_dir_all(src.join("empty")).unwrap();
    write_random(&src.join("a/b/f.bin"), 4096, 10);
    std::fs::write(src.join("top.txt"), b"top").unwrap();
    std::fs::write(src.join("a/mid.txt"), b"middle").unwrap();

    let (tx, mut rx) = mpsc::channel::<CopyEvent>(4);
    let ctrl = CopyControl::new();
    let (src_task, dst_task) = (src.clone(), dst.clone());
    let task = tokio::spawn(async move {
        move_tree(&src_task, &dst_task, MoveOptions::default(), ctrl, tx).await
    });
    let mut started = Vec::new();
    let mut completed = Vec::new();
    let mut tree_started = None;
    let mut tree_completed = None;
    while let Some(evt) = rx.recv().await {
        match evt {
            CopyEvent::Started {
                src,
                dst,
                total_bytes,
            } => started.push((src, dst, total_bytes)),
            CopyEvent::Completed { src, bytes, .. } => completed.push((src, bytes)),
            CopyEvent::TreeStarted {
                total_files,
                total_bytes,
                ..
            } => tree_started = Some((total_files, total_bytes)),
            CopyEvent::TreeCompleted { files, bytes, .. } => tree_completed = Some((files, bytes)),
            _ => {}
        }
    }
    let report = task.await.unwrap().unwrap();

    assert!(!src.exists(), "the source tree is gone");
    let total = 4096 + 3 + 6;
    assert_eq!((report.files, report.bytes), (3, total));
    assert_eq!(tree_started, Some((3, total)));
    assert_eq!(tree_completed, Some((3, total)));
    started.sort();
    let want: Vec<(std::path::PathBuf, std::path::PathBuf, u64)> = vec![
        (
            src.join("a").join("b").join("f.bin"),
            dst.join("a").join("b").join("f.bin"),
            4096,
        ),
        (
            src.join("a").join("mid.txt"),
            dst.join("a").join("mid.txt"),
            6,
        ),
        (src.join("top.txt"), dst.join("top.txt"), 3),
    ];
    assert_eq!(started, want, "each file, from where it was to where it is");
    completed.sort();
    assert_eq!(
        completed,
        want.iter()
            .map(|(s, _, n)| (s.clone(), *n))
            .collect::<Vec<_>>()
    );
}

#[tokio::test]
async fn strict_rename_surfaces_rename_errors_as_is() {
    // With strict_rename = true, a broken parent becomes a hard
    // error without triggering the copy fallback.
    let dir = tempdir().unwrap();
    let src = dir.path().join("a.bin");
    std::fs::write(&src, b"x").unwrap();
    let dst = dir.path().join("does/not/exist/a.bin");

    let opts = MoveOptions {
        strict_rename: true,
        ..Default::default()
    };
    let res = run_move_file(&src, &dst, opts).await;
    assert!(res.is_err());
    assert!(src.exists());
}
