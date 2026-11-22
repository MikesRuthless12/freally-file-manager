//! Where a tree copy's time goes: the engine's tree copy over one source,
//! with each per-file pass the app attaches turned on or off by name, so
//! the cost of each is measured on its own (the owner, 2026-11-21: the app
//! must run as fast as its engine, and as fast as Robocopy or faster).
//!
//! ```text
//! cargo run --release -p freally-platform --example tree_bench -- <src> <dst-root> [pass,…]
//! ```
//!
//! Passes: `meta` (the security-metadata hook), `sparse` (the extent
//! hook), `progress` (the platform's per-chunk progress callback),
//! `conc=N` (tree workers), `app` (all three, as the app's defaults).
//! Each run copies into a fresh folder under `<dst-root>` and prints
//! `seconds files/s`.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use freally_core::{CopyControl, CopyEvent, CopyOptions, TreeOptions, copy_tree};

#[tokio::main(flavor = "multi_thread")]
async fn main() {
    let mut args = std::env::args().skip(1);
    let src = PathBuf::from(args.next().expect("<src>"));
    let root = PathBuf::from(args.next().expect("<dst-root>"));
    let passes: Vec<String> = args
        .next()
        .unwrap_or_default()
        .split(',')
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect();
    let on = |name: &str| {
        passes
            .iter()
            .any(|p| p == name || (p == "app" && matches!(name, "meta" | "sparse" | "progress")))
    };
    // `full`: the process opts out of Windows' power throttling
    // (efficiency mode), as a copier the user is waiting on should.
    #[cfg(windows)]
    if passes.iter().any(|p| p == "full") {
        use windows_sys::Win32::System::Threading::{
            GetCurrentProcess, PROCESS_POWER_THROTTLING_CURRENT_VERSION,
            PROCESS_POWER_THROTTLING_EXECUTION_SPEED, PROCESS_POWER_THROTTLING_STATE,
            ProcessPowerThrottling, SetProcessInformation,
        };
        let state = PROCESS_POWER_THROTTLING_STATE {
            Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
            ControlMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
            StateMask: 0,
        };
        // SAFETY: a documented struct of the documented size, for the
        // current process's own pseudo-handle.
        let ok = unsafe {
            SetProcessInformation(
                GetCurrentProcess(),
                ProcessPowerThrottling,
                &state as *const _ as *const core::ffi::c_void,
                std::mem::size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
            )
        };
        eprintln!("power throttling off: {}", ok != 0);
    }
    let conc = passes
        .iter()
        .find_map(|p| p.strip_prefix("conc=").and_then(|n| n.parse().ok()))
        .unwrap_or_else(|| TreeOptions::default().concurrency);

    let mut opts = CopyOptions {
        fast_copy_hook: Some(Arc::new(freally_platform::PlatformFastCopyHook)),
        disable_progress_callback: !on("progress"),
        ..CopyOptions::default()
    };
    if on("sparse") {
        opts.sparse_ops = Some(Arc::new(freally_platform::PlatformSparseOps));
    }
    if on("meta") {
        opts.meta_ops = Some(Arc::new(freally_platform::PlatformMetaOps));
    }
    // Each of the per-file steps switched off, to find the costly one.
    if on("nohook") {
        opts.fast_copy_hook = None;
    }
    if on("nostab") {
        opts.source_stability = freally_core::stability::SourceStability::Off;
    }
    if on("notimes") {
        opts.preserve_times = false;
    }
    if on("noperms") {
        opts.preserve_permissions = false;
    }

    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dst = root.join(format!("tree-bench-{stamp}"));
    let (tx, mut rx) = tokio::sync::mpsc::channel::<CopyEvent>(1024);
    let drain = tokio::spawn(async move {
        let mut n = 0u64;
        while rx.recv().await.is_some() {
            n += 1;
        }
        n
    });
    // `std`: Rust's own copy, file after file; `file`: the engine's
    // single-file copy, file after file. Both on one thread, to split the
    // tree's own cost from the per-file copy's.
    if on("std") || on("file") || on("dispatch") {
        let mut files = Vec::new();
        let mut stack = vec![src.clone()];
        while let Some(dir) = stack.pop() {
            for e in std::fs::read_dir(&dir).expect("read_dir").flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p)
                } else {
                    files.push(p)
                }
            }
        }
        let t0 = Instant::now();
        for f in &files {
            let to = dst.join(f.strip_prefix(&src).expect("under src"));
            std::fs::create_dir_all(to.parent().expect("parent")).expect("mkdir");
            if on("std") {
                std::fs::copy(f, &to).expect("copy");
            } else if on("dispatch") {
                freally_platform::fast_copy(f, &to, opts.clone(), CopyControl::new(), tx.clone())
                    .await
                    .expect("fast_copy");
            } else {
                freally_core::copy_file(f, &to, opts.clone(), CopyControl::new(), tx.clone())
                    .await
                    .expect("copy_file");
            }
        }
        let took = t0.elapsed().as_secs_f64();
        println!(
            "{:<28} {took:6.2} s  {:7.0} files/s  ({:.2} ms/file)",
            passes.join(","),
            files.len() as f64 / took,
            took * 1000.0 / files.len() as f64
        );
        let _ = std::fs::remove_dir_all(&dst);
        return;
    }
    let tree = TreeOptions {
        file: opts,
        concurrency: conc,
        ..TreeOptions::default()
    };
    let t0 = Instant::now();
    let report = copy_tree(&src, &dst, tree, CopyControl::new(), tx)
        .await
        .expect("copy_tree");
    let took = t0.elapsed().as_secs_f64();
    let events = drain.await.unwrap_or(0);
    println!(
        "{:<28} {took:6.2} s  {:7.0} files/s  ({} files, {events} events)",
        if passes.is_empty() {
            "bare".to_owned()
        } else {
            passes.join(",")
        },
        report.files as f64 / took,
        report.files,
    );
    let _ = std::fs::remove_dir_all(&dst);
}
