//! Roadmap 17.5q — a folder of small files copies as fast as the
//! system can copy it.
//!
//! The owner, 2026-11-16: *"the benchmarks are lying on my machine where
//! they once said that they were copying a lot of files fast, they no
//! longer are"*. Measured that day on his NVMe drive, 10 000 files of
//! 4 KiB: robocopy 8.7 s, the bare engine 76.6 s, the app 212.5 s.
//!
//! The engine's benchmarks had only ever timed a few large files, or
//! ran with progress switched off (`--quiet`), which skips the part
//! that was slow: for every file copied through `CopyFileExW` the
//! engine started a progress watcher that wakes every 50 ms, and after
//! the copy returned it waited for the watcher's next wake-up before
//! moving on. A worker could not finish more than about twenty files a
//! second, however small.
//!
//! This test is the floor. It copies the same small files four ways
//! and holds each engine path to a share of what the system's own
//! copy (`std::fs::copy`, one file at a time) manages on the same
//! disk, at the same moment, under the same antivirus:
//!
//! 1. the system's copy, one file at a time (the yardstick);
//! 2. the engine's tree copy with progress off (what `--quiet` and the
//!    old benchmarks ran);
//! 3. the engine's tree copy with progress on (what the app runs);
//! 4. the engine's single-file copy, one at a time, with progress on
//!    (the per-file cost with nothing running beside it).
//!
//! The shares are generous on purpose (a shared CI runner is noisy):
//! the fault this guards against was twelve times slower, not twice.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use freally_core::{CopyControl, CopyEvent, CopyOptions, TreeOptions, copy_file, copy_tree};
use freally_platform::PlatformFastCopyHook;
use tempfile::tempdir;
use tokio::sync::mpsc;

/// Enough files that a per-file stall shows, few enough for every runner.
const FILES: usize = 400;
const SIZE: usize = 4096;

/// `FILES` small files in a few folders, each with its own bytes.
fn seed(root: &Path) -> Vec<PathBuf> {
    let mut made = Vec::with_capacity(FILES);
    for i in 0..FILES {
        let dir = root.join(format!("d{:02}", i / 100));
        if i % 100 == 0 {
            std::fs::create_dir_all(&dir).expect("mkdir");
        }
        let mut bytes = vec![0u8; SIZE];
        for (at, b) in bytes.iter_mut().enumerate() {
            *b = ((i * 31 + at * 7) % 251) as u8;
        }
        let path = dir.join(format!("f{i:04}.bin"));
        std::fs::write(&path, &bytes).expect("write");
        made.push(path);
    }
    made
}

fn count_files(root: &Path) -> usize {
    let mut n = 0;
    for entry in std::fs::read_dir(root).expect("read_dir") {
        let entry = entry.expect("entry");
        if entry.file_type().expect("type").is_dir() {
            n += count_files(&entry.path());
        } else {
            n += 1;
        }
    }
    n
}

/// The app's options for a copy: the platform's fast paths attached.
fn options(progress: bool) -> CopyOptions {
    CopyOptions {
        fast_copy_hook: Some(Arc::new(PlatformFastCopyHook)),
        disable_progress_callback: !progress,
        ..CopyOptions::default()
    }
}

/// Something has to read the engine's events, as the app's runner does.
fn drained() -> (mpsc::Sender<CopyEvent>, tokio::task::JoinHandle<usize>) {
    let (tx, mut rx) = mpsc::channel::<CopyEvent>(512);
    let reader = tokio::spawn(async move {
        let mut seen = 0usize;
        while rx.recv().await.is_some() {
            seen += 1;
        }
        seen
    });
    (tx, reader)
}

async fn tree(src: &Path, dst: &Path, progress: bool) -> Duration {
    let (tx, reader) = drained();
    let opts = TreeOptions {
        file: options(progress),
        ..TreeOptions::default()
    };
    let started = Instant::now();
    copy_tree(src, dst, opts, CopyControl::new(), tx)
        .await
        .expect("copy_tree");
    let took = started.elapsed();
    let _ = reader.await;
    assert_eq!(count_files(dst), FILES, "every file landed");
    took
}

/// Every file copied through the engine's single-file copy, one after
/// another, progress on.
async fn one_at_a_time(files: &[PathBuf], dst: &Path) -> Duration {
    std::fs::create_dir_all(dst).expect("mkdir");
    let (tx, reader) = drained();
    let started = Instant::now();
    for (i, file) in files.iter().enumerate() {
        copy_file(
            file,
            &dst.join(format!("{i}.bin")),
            options(true),
            CopyControl::new(),
            tx.clone(),
        )
        .await
        .expect("copy_file");
    }
    let took = started.elapsed();
    drop(tx);
    let _ = reader.await;
    took
}

fn per_second(took: Duration) -> f64 {
    FILES as f64 / took.as_secs_f64()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_folder_of_small_files_copies_as_fast_as_the_system_can() {
    let tmp = tempdir().expect("tempdir");
    let src = tmp.path().join("src");
    let files = seed(&src);

    // The best of four rounds for each: the workspace's other tests share
    // the disk, and one of their bursts once made a round 2.2 times the
    // system's while alone it is two thirds (2026-11-22, `ci:local`).
    //
    // Each round runs the three in another order. In one fixed order the
    // quiet tree copy always came straight after the yardstick's 400 new
    // files, while the virus scan was still reading them: it lost every
    // round, on this PC (331 ms against the progress copy's 266) and on
    // GitHub's Windows runner (658 ms against 379, past the floor), though
    // for a 4 KiB file the two differ only in whether `CopyFileExW` is
    // given its progress callback (2026-12-05). Rotated, each path takes
    // each place once.
    //
    // The one-at-a-time copy is in the rotation too. Timed once, last, it
    // came straight after 3 600 new files: on GitHub's Windows runner it
    // took 1.32 s against the system's 180 ms (2026-12-07, run
    // 47761041966), while on this PC it was 1.6 times the system's.
    let (mut plain, mut quiet, mut shown, mut single) =
        (Duration::MAX, Duration::MAX, Duration::MAX, Duration::MAX);
    for round in 0..4 {
        for step in 0..4 {
            match (round + step) % 4 {
                // 1. The yardstick: the system's own copy, one file at a time.
                0 => {
                    let plain_dst = tmp.path().join(format!("plain-{round}"));
                    std::fs::create_dir_all(&plain_dst).expect("mkdir");
                    let started = Instant::now();
                    for (i, file) in files.iter().enumerate() {
                        std::fs::copy(file, plain_dst.join(format!("{i}.bin"))).expect("std copy");
                    }
                    plain = plain.min(started.elapsed());
                }
                // 2. The engine's tree copy, progress off.
                1 => {
                    let dst = tmp.path().join(format!("quiet-{round}"));
                    quiet = quiet.min(tree(&src, &dst, false).await);
                }
                // 3. The engine's tree copy, progress on: the app's path.
                2 => {
                    let dst = tmp.path().join(format!("shown-{round}"));
                    shown = shown.min(tree(&src, &dst, true).await);
                }
                // 4. One file at a time through the engine, progress on.
                _ => {
                    let dst = tmp.path().join(format!("single-{round}"));
                    single = single.min(one_at_a_time(&files, &dst).await);
                }
            }
        }
    }

    eprintln!(
        "small files ({FILES} x {SIZE} B):\n  \
         the system, one at a time     {:>7.0} files/s  ({plain:?})\n  \
         the engine's tree, quiet      {:>7.0} files/s  ({quiet:?})\n  \
         the engine's tree, progress   {:>7.0} files/s  ({shown:?})\n  \
         the engine, one at a time     {:>7.0} files/s  ({single:?})",
        per_second(plain),
        per_second(quiet),
        per_second(shown),
        per_second(single),
    );

    // Where the system's own copy costs something per file (Windows: half a
    // millisecond, the virus scan included), the engine is held to it: the
    // tree copies run several files at once, so half its speed is the floor
    // (the fault was a twelfth), and one at a time a quarter. Where it costs
    // next to nothing (Linux's in-kernel copy of a cached 4 KiB file, 15 µs
    // in the parity container, 2026-11-22), no async engine matches it, and
    // a stall per file shows as a ceiling instead: a millisecond a file.
    let held = |took: Duration, times: u32| {
        if cfg!(windows) {
            took <= plain * times
        } else {
            took <= Duration::from_millis(FILES as u64)
        }
    };
    assert!(
        held(quiet, 2),
        "the engine's tree copy (progress off) took {quiet:?}; the system, one \
         file at a time, took {plain:?}"
    );
    assert!(
        held(shown, 2),
        "the engine's tree copy with progress on, the app's path, took {shown:?}; \
         the system, one file at a time, took {plain:?}: a per-file stall is back"
    );
    // One at a time, the engine may cost a little over the system's own
    // call (its checks, its events), never a stall per file.
    assert!(
        held(single, 4),
        "the engine, one file at a time, took {single:?}; the system took {plain:?}"
    );
}

/// The sparse probe is skipped for files that cannot have holes, and
/// still made for one that can: a file the system marks sparse is still
/// seen as one, so its holes are still kept.
#[test]
fn a_file_marked_sparse_is_still_looked_at() {
    use freally_core::sparse::{SparseOps, may_have_holes};
    let tmp = tempdir().expect("tempdir");
    let plain = tmp.path().join("plain.bin");
    std::fs::write(&plain, vec![1u8; 128 * 1024]).expect("write");
    assert!(!may_have_holes(&std::fs::metadata(&plain).unwrap()));

    let holed = tmp.path().join("holed.bin");
    std::fs::write(&holed, b"").expect("create");
    let ops = freally_platform::PlatformSparseOps;
    if ops.supports_sparse(tmp.path()) && ops.make_destination_sparse(&holed).is_ok() {
        let f = std::fs::OpenOptions::new()
            .write(true)
            .open(&holed)
            .expect("open");
        f.set_len(8 * 1024 * 1024).expect("extend with a hole");
        drop(f);
        assert!(
            may_have_holes(&std::fs::metadata(&holed).unwrap()),
            "a file marked sparse with a hole must still be probed"
        );
    } else {
        eprintln!("this file system cannot mark a file sparse: nothing to check");
    }
}
