//! Symlink follow vs. no-follow.
//!
//! On Windows, creating a symlink requires either admin rights or
//! Developer Mode. These tests skip (PASS) if symlink creation fails
//! so CI doesn't need elevation.

mod common;

use std::path::Path;

use common::{run_copy, write_random};
use freally_core::CopyOptions;
use tempfile::tempdir;

fn try_symlink_file(target: &Path, link: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, link)
    }
    #[cfg(windows)]
    {
        std::os::windows::fs::symlink_file(target, link)
    }
}

#[tokio::test]
async fn follow_symlinks_copies_the_target_contents() {
    let dir = tempdir().unwrap();
    let real = dir.path().join("real.bin");
    let link = dir.path().join("link.bin");
    let dst = dir.path().join("out.bin");
    let expected = write_random(&real, 32 * 1024, 21);
    if try_symlink_file(&real, &link).is_err() {
        eprintln!("skipping: no symlink privilege on this host");
        return;
    }

    let opts = CopyOptions {
        follow_symlinks: true,
        ..Default::default()
    };
    let (report, _) = run_copy(&link, &dst, opts).await;
    let report = report.unwrap();
    assert_eq!(report.bytes as usize, expected.len());
    // Destination must be a regular file, not a symlink.
    let md = std::fs::symlink_metadata(&dst).unwrap();
    assert!(!md.file_type().is_symlink());
    assert_eq!(std::fs::read(&dst).unwrap(), expected);
}

#[tokio::test]
async fn no_follow_clones_the_symlink_itself() {
    let dir = tempdir().unwrap();
    let real = dir.path().join("real.bin");
    let link = dir.path().join("link.bin");
    let dst = dir.path().join("out.bin");
    write_random(&real, 512, 22);
    if try_symlink_file(&real, &link).is_err() {
        eprintln!("skipping: no symlink privilege on this host");
        return;
    }

    let opts = CopyOptions {
        follow_symlinks: false,
        ..Default::default()
    };
    let (report, _) = run_copy(&link, &dst, opts).await;
    let report = report.unwrap();
    assert_eq!(report.bytes, 0, "symlink clone reports 0 bytes");

    let md = std::fs::symlink_metadata(&dst).unwrap();
    assert!(md.file_type().is_symlink(), "dst must itself be a symlink");
    let target = std::fs::read_link(&dst).unwrap();
    assert_eq!(target, real);
}

/// B-88 (Gemini, 2026-12-01): a link copied over an existing destination
/// failed with `AlreadyExists` even with overwriting allowed, where a file
/// would have been replaced.
#[tokio::test]
async fn no_follow_replaces_an_existing_destination_when_allowed() {
    let dir = tempdir().unwrap();
    let real = dir.path().join("real.bin");
    let link = dir.path().join("link.bin");
    let dst = dir.path().join("out.bin");
    write_random(&real, 512, 23);
    write_random(&dst, 64, 24);
    if try_symlink_file(&real, &link).is_err() {
        eprintln!("skipping: no symlink privilege on this host");
        return;
    }
    let opts = CopyOptions {
        follow_symlinks: false,
        fail_if_exists: false,
        ..Default::default()
    };
    let (report, _) = run_copy(&link, &dst, opts).await;
    report.expect("an allowed overwrite replaces the destination");
    assert!(
        std::fs::symlink_metadata(&dst)
            .unwrap()
            .file_type()
            .is_symlink()
    );

    // Refused when overwriting isn't allowed, and the file stays.
    let kept = dir.path().join("kept.bin");
    write_random(&kept, 64, 25);
    let opts = CopyOptions {
        follow_symlinks: false,
        fail_if_exists: true,
        ..Default::default()
    };
    let (report, _) = run_copy(&link, &kept, opts).await;
    assert!(report.is_err());
    assert!(
        !std::fs::symlink_metadata(&kept)
            .unwrap()
            .file_type()
            .is_symlink()
    );
}

/// B-88 (Gemini, 2026-12-01): a tree's links were copied and counted done,
/// but never counted in its total, so "done" ran past "total".
#[tokio::test]
async fn a_trees_links_count_in_its_total() {
    use freally_core::{CopyControl, CopyEvent, TreeOptions, copy_tree};
    let dir = tempdir().unwrap();
    let src = dir.path().join("src");
    let dst = dir.path().join("dst");
    std::fs::create_dir_all(&src).unwrap();
    write_random(&src.join("a.bin"), 64, 26);
    write_random(&src.join("b.bin"), 64, 27);
    if try_symlink_file(&src.join("a.bin"), &src.join("link.bin")).is_err() {
        eprintln!("skipping: no symlink privilege on this host");
        return;
    }
    let (tx, mut rx) = tokio::sync::mpsc::channel::<CopyEvent>(1024);
    let copying = tokio::spawn({
        let (src, dst) = (src.clone(), dst.clone());
        async move { copy_tree(&src, &dst, TreeOptions::default(), CopyControl::new(), tx).await }
    });
    let mut last = None;
    while let Some(ev) = rx.recv().await {
        if let CopyEvent::TreeProgress {
            files_done,
            files_total,
            ..
        } = ev
        {
            last = Some((files_done, files_total));
        }
    }
    copying.await.unwrap().expect("the tree copies");
    assert_eq!(last, Some((3, 3)), "two files and a link, done of total");
}
