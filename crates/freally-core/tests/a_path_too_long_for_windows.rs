//! A file whose destination is longer than a Windows program that does not
//! read long paths can open (259 characters): kept long, shortened, or
//! skipped, as the job says (owner, 2026-11-21: "what happens if there is
//! too long of a path from one place to another, is there an option to
//! shorten the path name before copying to Windows … or both?").
#![cfg(windows)]

use std::path::{Path, PathBuf};
use std::time::Duration;

use freally_core::{
    CopyControl, CopyErrorKind, CopyEvent, ErrorPolicy, LongPathStrategy, TreeOptions, copy_tree,
};
use tempfile::tempdir;
use tokio::sync::mpsc;

/// A source tree whose one file's name is long enough that, copied under
/// `dst`, its path passes 259 characters.
fn source(root: &Path) -> (PathBuf, String) {
    let src = root.join("src");
    std::fs::create_dir_all(&src).unwrap();
    let name = format!("{}.txt", "a-very-long-file-name-".repeat(9));
    std::fs::write(src.join(&name), "long").unwrap();
    std::fs::write(src.join("short.txt"), "short").unwrap();
    (src, name)
}

/// Copy `src` into `dst` with `strategy`; the events the copy sent.
async fn copy(src: &Path, dst: &Path, strategy: LongPathStrategy) -> Vec<CopyEvent> {
    let mut opts = TreeOptions {
        on_error: ErrorPolicy::Skip,
        ..TreeOptions::default()
    };
    opts.file.long_paths = strategy;
    let (src, dst) = (src.to_path_buf(), dst.to_path_buf());
    let (tx, mut rx) = mpsc::channel::<CopyEvent>(256);
    let task =
        tokio::spawn(async move { copy_tree(&src, &dst, opts, CopyControl::new(), tx).await });
    let mut events = Vec::new();
    let collect = async {
        while let Some(e) = rx.recv().await {
            events.push(e);
        }
    };
    tokio::time::timeout(Duration::from_secs(30), async {
        tokio::join!(collect, async {
            task.await.unwrap().expect("the tree copy ends")
        })
    })
    .await
    .expect("in time");
    events
}

fn dst_dir(root: &Path) -> PathBuf {
    // Deep enough that `<dst>\<the long name>` passes 259 characters (the
    // tree copy puts the source folder's contents straight into `dst`).
    root.join("out").join("d".repeat(60))
}

fn names_in(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn kept_long_the_file_lands_under_its_own_name() {
    let dir = tempdir().unwrap();
    let (src, name) = source(dir.path());
    let dst = dst_dir(dir.path());
    assert!(dst.join(&name).as_os_str().len() > 259);
    copy(&src, &dst, LongPathStrategy::Win32LongPath).await;
    assert_eq!(names_in(&dst), vec![name, "short.txt".to_string()]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn shortened_the_file_fits_keeps_its_extension_and_the_short_one_is_untouched() {
    let dir = tempdir().unwrap();
    let (src, name) = source(dir.path());
    let dst = dst_dir(dir.path());
    copy(&src, &dst, LongPathStrategy::Truncate).await;
    let names = names_in(&dst);
    assert_eq!(names.len(), 2, "{names:?}");
    assert!(names.contains(&"short.txt".to_string()));
    let short = names.iter().find(|n| *n != "short.txt").unwrap();
    assert_ne!(short, &name, "the long name was shortened");
    assert!(short.ends_with(".txt"), "{short}");
    assert!(short.starts_with("a-very-long-file-name-"), "{short}");
    let full = dst.join(short);
    assert!(
        full.as_os_str().len() <= 259,
        "{} characters",
        full.as_os_str().len()
    );
    assert_eq!(std::fs::read_to_string(full).unwrap(), "long");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn skipped_the_file_is_refused_as_too_long_and_the_rest_is_copied() {
    let dir = tempdir().unwrap();
    let (src, _) = source(dir.path());
    let dst = dst_dir(dir.path());
    let events = copy(&src, &dst, LongPathStrategy::Reject).await;
    assert_eq!(names_in(&dst), vec!["short.txt".to_string()]);
    let refused = events.iter().any(
        |e| matches!(e, CopyEvent::FileError { err, .. } if err.kind == CopyErrorKind::PathTooLong),
    );
    assert!(refused, "the file's error says why: {events:?}");
}
