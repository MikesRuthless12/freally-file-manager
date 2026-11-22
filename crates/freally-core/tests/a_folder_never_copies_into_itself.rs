//! A folder is never copied or moved into itself (the RC review of the
//! shell extension, 2026-11-18). Explorer refuses to drop a folder on one
//! of its own subfolders; with Freally as the copy handler that drop came
//! to Freally, and the engine took it: the tree walk reads each folder as
//! it reaches it, so it walked into the copy it was making and copied that
//! again, deeper each time. Now the destination inside the source (or the
//! source itself) is refused before anything is written.

use std::path::Path;
use std::time::Duration;

use freally_core::{CopyControl, CopyEvent, MoveOptions, TreeOptions, copy_tree, move_tree};
use tempfile::tempdir;
use tokio::sync::mpsc;

fn write(p: &Path, text: &str) {
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

/// A small tree: `a\x.txt`, `a\b\y.txt`.
fn tree(root: &Path) -> std::path::PathBuf {
    let a = root.join("a");
    write(&a.join("x.txt"), "x");
    write(&a.join("b").join("y.txt"), "y");
    a
}

/// Refused for this reason, not another.
fn refused(result: Result<(), freally_core::CopyError>) {
    let err = result.expect_err("refused");
    assert!(err.message.contains("inside"), "says why: {}", err.message);
}

async fn copied(src: &Path, dst: &Path) -> Result<(), freally_core::CopyError> {
    let (src, dst) = (src.to_path_buf(), dst.to_path_buf());
    let (tx, mut rx) = mpsc::channel::<CopyEvent>(256);
    let task = tokio::spawn(async move {
        copy_tree(&src, &dst, TreeOptions::default(), CopyControl::new(), tx)
            .await
            .map(|_| ())
    });
    let drain = async { while rx.recv().await.is_some() {} };
    let ((), result) = tokio::time::timeout(Duration::from_secs(30), async {
        tokio::join!(drain, async { task.await.unwrap() })
    })
    .await
    .expect("the copy ends");
    result
}

async fn moved(src: &Path, dst: &Path) -> Result<(), freally_core::CopyError> {
    let (src, dst) = (src.to_path_buf(), dst.to_path_buf());
    let (tx, mut rx) = mpsc::channel::<CopyEvent>(256);
    let task = tokio::spawn(async move {
        move_tree(&src, &dst, MoveOptions::default(), CopyControl::new(), tx)
            .await
            .map(|_| ())
    });
    let drain = async { while rx.recv().await.is_some() {} };
    let ((), result) = tokio::time::timeout(Duration::from_secs(30), async {
        tokio::join!(drain, async { task.await.unwrap() })
    })
    .await
    .expect("the move ends");
    result
}

#[tokio::test]
async fn a_folder_copied_into_its_own_subfolder_is_refused_and_nothing_is_written() {
    let dir = tempdir().unwrap();
    let a = tree(dir.path());
    let into = a.join("b").join("a");
    refused(copied(&a, &into).await);
    assert!(!into.exists(), "nothing written");
    assert_eq!(
        std::fs::read_dir(a.join("b")).unwrap().count(),
        1,
        "b holds only y.txt"
    );
}

#[tokio::test]
async fn a_folder_copied_onto_itself_is_refused() {
    let dir = tempdir().unwrap();
    let a = tree(dir.path());
    refused(copied(&a, &a).await);
    assert_eq!(
        std::fs::read_dir(&a).unwrap().count(),
        2,
        "x.txt and b, nothing beside them"
    );
}

#[tokio::test]
async fn a_folder_moved_into_its_own_subfolder_is_refused_and_keeps_every_file() {
    let dir = tempdir().unwrap();
    let a = tree(dir.path());
    let into = a.join("b").join("a");
    refused(moved(&a, &into).await);
    assert!(!into.exists(), "nothing written");
    assert!(
        a.join("x.txt").is_file() && a.join("b").join("y.txt").is_file(),
        "the source whole"
    );
}

#[tokio::test]
async fn the_same_path_spelled_another_way_is_still_refused() {
    let dir = tempdir().unwrap();
    let a = tree(dir.path());
    // Through `.` and, on Windows, in another case.
    let spelled = if cfg!(windows) {
        dir.path().join(".").join("A").join("B").join("a")
    } else {
        dir.path().join(".").join("a").join("b").join("a")
    };
    refused(copied(&a, &spelled).await);
    assert!(!a.join("b").join("a").exists());
}

#[tokio::test]
async fn a_sibling_that_only_shares_the_name_prefix_copies() {
    let dir = tempdir().unwrap();
    let a = tree(dir.path());
    let beside = dir.path().join("ab").join("a");
    copied(&a, &beside).await.expect("a sibling is not inside");
    assert_eq!(
        std::fs::read_to_string(beside.join("b").join("y.txt")).unwrap(),
        "y"
    );
}
