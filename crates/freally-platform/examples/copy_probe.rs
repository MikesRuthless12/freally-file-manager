//! Where a tree copy's time goes: the same source folder copied several
//! ways, each timed, so a change to the engine's per-file path can be
//! judged against the system's own copy and against robocopy.
//!
//! ```text
//! cargo run --release -p freally-platform --example copy_probe -- <src dir> <scratch dir> [modes]
//! ```
//!
//! `modes` is a comma list (default: all): `std1`, `stdN`, `tree`,
//! `tree-async`, `tree-c1`, `tree-c8`, `tree-c16`, `tree-progress`,
//! `tree-current`. Each mode copies into its own fresh folder under the
//! scratch dir, which is emptied first.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use freally_core::{CopyControl, CopyEvent, CopyOptions, CopyStrategy, TreeOptions, copy_tree};
use freally_platform::PlatformFastCopyHook;
use tokio::sync::mpsc;

fn files_under(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("read_dir") {
        let entry = entry.expect("entry");
        if entry.file_type().expect("type").is_dir() {
            files_under(&entry.path(), out);
        } else {
            out.push(entry.path());
        }
    }
}

fn fresh(dir: &Path) {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).expect("mkdir");
    // the deletes settle in the file system's log
    std::thread::sleep(Duration::from_millis(300));
}

fn std_one(files: &[PathBuf], src: &Path, dst: &Path) -> Duration {
    let started = Instant::now();
    for file in files {
        let rel = file.strip_prefix(src).expect("under src");
        let to = dst.join(rel);
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent).expect("mkdir");
        }
        std::fs::copy(file, &to).expect("copy");
    }
    started.elapsed()
}

fn std_n(files: &[PathBuf], src: &Path, dst: &Path, threads: usize) -> Duration {
    for file in files {
        if let Some(parent) = dst.join(file.strip_prefix(src).unwrap()).parent() {
            std::fs::create_dir_all(parent).expect("mkdir");
        }
    }
    let next = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let files = Arc::new(files.to_vec());
    let started = Instant::now();
    let workers: Vec<_> = (0..threads)
        .map(|_| {
            let next = next.clone();
            let files = files.clone();
            let src = src.to_path_buf();
            let dst = dst.to_path_buf();
            std::thread::spawn(move || {
                loop {
                    let at = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(file) = files.get(at) else { break };
                    let to = dst.join(file.strip_prefix(&src).unwrap());
                    std::fs::copy(file, &to).expect("copy");
                }
            })
        })
        .collect();
    for w in workers {
        w.join().expect("join");
    }
    started.elapsed()
}

#[allow(clippy::too_many_arguments)]
fn tree(
    src: &Path,
    dst: &Path,
    concurrency: usize,
    strategy: CopyStrategy,
    progress: bool,
    current_thread: bool,
    stability: freally_core::stability::SourceStability,
    sparse: bool,
) -> Duration {
    let rt = if current_thread {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
    } else {
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
    }
    .expect("runtime");
    rt.block_on(async {
        let (tx, mut rx) = mpsc::channel::<CopyEvent>(512);
        let reader = tokio::spawn(async move { while rx.recv().await.is_some() {} });
        let opts = TreeOptions {
            file: CopyOptions {
                fast_copy_hook: Some(Arc::new(PlatformFastCopyHook)),
                disable_progress_callback: !progress,
                strategy,
                source_stability: stability,
                preserve_sparseness: sparse,
                sparse_ops: if sparse {
                    Some(Arc::new(freally_platform::PlatformSparseOps))
                } else {
                    None
                },
                ..CopyOptions::default()
            },
            concurrency,
            ..TreeOptions::default()
        };
        let started = Instant::now();
        copy_tree(src, dst, opts, CopyControl::new(), tx)
            .await
            .expect("copy_tree");
        let took = started.elapsed();
        let _ = reader.await;
        took
    })
}

/// Each file through the platform's fast path alone, one at a time: the
/// dispatcher's cost without the engine's around it.
fn hook_only(files: &[PathBuf], src: &Path, dst: &Path) -> Duration {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("rt");
    for file in files {
        if let Some(parent) = dst.join(file.strip_prefix(src).unwrap()).parent() {
            std::fs::create_dir_all(parent).expect("mkdir");
        }
    }
    rt.block_on(async {
        let (tx, mut rx) = mpsc::channel::<CopyEvent>(512);
        let reader = tokio::spawn(async move { while rx.recv().await.is_some() {} });
        let started = Instant::now();
        for file in files {
            let to = dst.join(file.strip_prefix(src).unwrap());
            freally_platform::fast_copy(
                file,
                &to,
                CopyOptions {
                    disable_progress_callback: true,
                    ..CopyOptions::default()
                },
                CopyControl::new(),
                tx.clone(),
            )
            .await
            .expect("fast_copy");
        }
        let took = started.elapsed();
        drop(tx);
        let _ = reader.await;
        took
    })
}

/// Windows' own `CopyFileExW`, one file at a time, with or without a
/// progress callback that does nothing: whether the callback alone costs.
#[cfg(windows)]
fn raw_copyfile(files: &[PathBuf], src: &Path, dst: &Path, with_callback: bool) -> Duration {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        CopyFileExW, LPPROGRESS_ROUTINE_CALLBACK_REASON,
    };

    unsafe extern "system" fn nothing(
        _: i64,
        _: i64,
        _: i64,
        _: i64,
        _: u32,
        _: LPPROGRESS_ROUTINE_CALLBACK_REASON,
        _: *mut core::ffi::c_void,
        _: *mut core::ffi::c_void,
        _: *const core::ffi::c_void,
    ) -> u32 {
        0
    }
    let wide = |p: &Path| -> Vec<u16> { p.as_os_str().encode_wide().chain(Some(0)).collect() };
    for file in files {
        if let Some(parent) = dst.join(file.strip_prefix(src).unwrap()).parent() {
            std::fs::create_dir_all(parent).expect("mkdir");
        }
    }
    let started = Instant::now();
    for file in files {
        let to = dst.join(file.strip_prefix(src).unwrap());
        let (a, b) = (wide(file), wide(&to));
        let mut cancel = 0i32;
        let ok = unsafe {
            CopyFileExW(
                a.as_ptr(),
                b.as_ptr(),
                if with_callback { Some(nothing) } else { None },
                std::ptr::null(),
                &mut cancel,
                0,
            )
        };
        assert!(ok != 0, "CopyFileExW failed");
    }
    started.elapsed()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let src = PathBuf::from(&args[1]);
    let scratch = PathBuf::from(&args[2]);
    let modes = args.get(3).cloned().unwrap_or_else(|| {
        "std1,stdN,tree,tree-async,tree-c1,tree-c8,tree-c16,tree-progress,tree-current".into()
    });
    let mut files = Vec::new();
    files_under(&src, &mut files);
    let n = files.len();
    let bytes: u64 = files
        .iter()
        .map(|f| std::fs::metadata(f).unwrap().len())
        .sum();
    println!("{n} files, {:.1} MiB", bytes as f64 / 1048576.0);
    let default_c = TreeOptions::default().concurrency;
    let warn = freally_core::stability::SourceStability::Warn;
    let off = freally_core::stability::SourceStability::Off;
    for mode in modes.split(',') {
        let dst = scratch.join(mode);
        fresh(&dst);
        let took = match mode {
            "std1" => std_one(&files, &src, &dst),
            "stdN" => std_n(&files, &src, &dst, 8),
            "hook1" => hook_only(&files, &src, &dst),
            #[cfg(windows)]
            "cfx" => raw_copyfile(&files, &src, &dst, false),
            #[cfg(windows)]
            "cfx-cb" => raw_copyfile(&files, &src, &dst, true),
            "tree" => tree(
                &src,
                &dst,
                default_c,
                CopyStrategy::Auto,
                false,
                false,
                warn,
                false,
            ),
            "tree-app" => tree(
                &src,
                &dst,
                default_c,
                CopyStrategy::Auto,
                true,
                false,
                warn,
                true,
            ),
            "tree-async" => tree(
                &src,
                &dst,
                default_c,
                CopyStrategy::AlwaysAsync,
                false,
                false,
                warn,
                false,
            ),
            "tree-c1" => tree(&src, &dst, 1, CopyStrategy::Auto, false, false, warn, false),
            "tree-c1-off" => tree(&src, &dst, 1, CopyStrategy::Auto, false, false, off, false),
            "tree-c1-sparse" => tree(&src, &dst, 1, CopyStrategy::Auto, false, false, warn, true),
            "tree-c8" => tree(&src, &dst, 8, CopyStrategy::Auto, false, false, warn, false),
            "tree-c16" => tree(
                &src,
                &dst,
                16,
                CopyStrategy::Auto,
                false,
                false,
                warn,
                false,
            ),
            "tree-progress" => tree(
                &src,
                &dst,
                default_c,
                CopyStrategy::Auto,
                true,
                false,
                warn,
                false,
            ),
            "tree-current" => tree(
                &src,
                &dst,
                default_c,
                CopyStrategy::Auto,
                false,
                true,
                warn,
                false,
            ),
            other => {
                eprintln!("no mode {other}");
                continue;
            }
        };
        println!(
            "  {mode:<14} {:>8.2} s  {:>7.0} files/s",
            took.as_secs_f64(),
            n as f64 / took.as_secs_f64()
        );
        let _ = std::fs::remove_dir_all(&dst);
    }
}
