//! The `fast_copy` dispatcher.
//!
//! Tries strategies in order — reflink → OS-native → async fallback —
//! and reports back which one actually moved the bytes. Honours
//! [`CopyOptions::strategy`] so callers can scope the attempt window
//! (e.g. `NoReflink` for filesystems where reflink has known bugs).

use std::path::{Path, PathBuf};
use std::time::Instant;

use freally_core::{CopyControl, CopyError, CopyEvent, CopyOptions, CopyStrategy, copy_file};
use tokio::sync::mpsc;

use crate::native::{self, NativeOutcome};
use crate::outcome::{ChosenStrategy, FastCopyOutcome};
use crate::reflink_path::{self, ReflinkOutcome};

/// Attempt the fastest available copy from `src` to `dst`.
///
/// Returns the final [`FastCopyOutcome`] on success. On failure, the
/// dispatcher emits `CopyEvent::Failed` and returns `Err`. The
/// destination is not unlinked automatically — callers using
/// [`freally_core::copy_file`] get cleanup via the engine's own
/// `keep_partial` path.
pub async fn fast_copy(
    src: &Path,
    dst: &Path,
    opts: CopyOptions,
    ctrl: CopyControl,
    events: mpsc::Sender<CopyEvent>,
) -> Result<FastCopyOutcome, CopyError> {
    let src_owned: PathBuf = src.to_path_buf();
    let dst_owned: PathBuf = dst.to_path_buf();

    // Resolve total byte count up front so each strategy can emit
    // accurate Started / Progress events. A symlink source with
    // follow=false is forwarded straight to the async engine — the
    // platform layer doesn't have a generic symlink-clone primitive.
    let metadata_result = if opts.follow_symlinks {
        tokio::fs::metadata(&src_owned).await
    } else {
        tokio::fs::symlink_metadata(&src_owned).await
    };
    let src_meta = match metadata_result {
        Ok(m) => m,
        Err(e) => {
            let err = CopyError::from_io(&src_owned, &dst_owned, e);
            let _ = events.send(CopyEvent::Failed { err: err.clone() }).await;
            return Err(err);
        }
    };
    if !opts.follow_symlinks && src_meta.file_type().is_symlink() {
        return run_async_fallback(&src_owned, &dst_owned, opts, ctrl, events).await;
    }
    fast_copy_sized(src, dst, src_meta.len(), opts, ctrl, events).await
}

/// [`fast_copy`] for a source already read: `total` is its length, and it
/// is not a link to be kept as a link. The engine reads every source
/// before it gets here, so the dispatcher does not read it again (a read
/// opens the file on Windows: 2026-11-21).
pub async fn fast_copy_sized(
    src: &Path,
    dst: &Path,
    total: u64,
    opts: CopyOptions,
    ctrl: CopyControl,
    events: mpsc::Sender<CopyEvent>,
) -> Result<FastCopyOutcome, CopyError> {
    let src_owned: PathBuf = src.to_path_buf();
    let dst_owned: PathBuf = dst.to_path_buf();
    let started = Instant::now();

    // ---------- 1. Reflink ----------
    //
    // Reflink is a same-volume operation — it clones the backing
    // extents by reference, which is meaningless across volumes. A
    // cross-volume request to the reflink syscall is always a hard
    // rejection on every known COW filesystem, but the syscall still
    // costs a file-open / probe cycle. Skip it when we can cheaply
    // prove src and dst live on different volumes; fall through to
    // the OS-native accelerated path directly.
    //
    // Phase 43 — probe destination filesystem once up front so we can
    // both decide reflink eligibility AND cache the answer for the
    // CopyFileExW dispatch. Pure-NTFS destinations have no reflink
    // syscall to attempt (NTFS predates `FSCTL_DUPLICATE_EXTENTS_TO_FILE`
    // and the Win11 24H2 ReFS work doesn't apply); skipping the probe
    // saves a CreateFile + IOCTL round trip per copy.
    let dst_probe_path = dst_owned.parent().unwrap_or(&dst_owned).to_path_buf();
    let src_volume_id = crate::helpers::volume_id(&src_owned);
    let dst_volume_id = crate::helpers::volume_id(&dst_probe_path);
    let same_volume = match (src_volume_id, dst_volume_id) {
        (Some(a), Some(b)) => a == b,
        // One or both probes failed — conservatively assume "maybe
        // same" so we don't mask reflink on unusual filesystems.
        _ => true,
    };
    let dst_fs_name: Option<String> = {
        #[cfg(windows)]
        {
            crate::helpers::filesystem_name(&dst_owned)
        }
        #[cfg(not(windows))]
        {
            None
        }
    };
    let dst_is_ntfs = dst_fs_name
        .as_deref()
        .map(|s| s.eq_ignore_ascii_case("ntfs"))
        .unwrap_or(false);
    // Phase 47 (2026-04-30) — re-enable the explicit reflink probe on
    // 24H2+ ReFS unconditionally. Phase 42 had skipped the probe on
    // 24H2+ ReFS on the assumption that CopyFileExW would auto-engage
    // `FSCTL_DUPLICATE_EXTENTS_TO_FILE` natively. A head-to-head Dev
    // Drive bench falsified that for freshly-written sources: cold-
    // cache CopyFileExW falls through to byte-copy (10 GB cold:
    // 7602 ms / 1347 MiB/s vs Robocopy 76 ms / 134 GiB/s = 100× gap).
    // Always trying our explicit FSCTL closes that gap (10 GB cold:
    // 150 ms / 68 GiB/s post-fix — 51× speedup).
    //
    // A subsequent attempt to route small files (< 1 GiB) BACK to
    // CopyFileExW on the assumption that explicit FSCTL had per-call
    // overhead that hurt at small sizes was bench-falsified: explicit
    // reflink is consistently FASTER than CopyFileExW for small files
    // too because the reflink-copy crate's call path skips the
    // attribute probe, event-channel spawn, and progress callback
    // machinery that CopyFileExW's wrapper carries. So we keep
    // explicit reflink on for everything ReFS — the 10 GB WARM case
    // (44 ms → 163 ms) is the one acknowledged trade-off.
    let skip_explicit_reflink_for_24h2_refs = false;

    // Phase 43 — NTFS has no reflink syscall to attempt. Skip the
    // explicit `try_reflink` probe; CopyFileExW is the only realistic
    // accelerator on this filesystem and it runs unconditionally below.
    let skip_explicit_reflink_for_ntfs = dst_is_ntfs;

    if same_volume
        && !skip_explicit_reflink_for_24h2_refs
        && !skip_explicit_reflink_for_ntfs
        && matches!(opts.strategy, CopyStrategy::Auto | CopyStrategy::AlwaysFast)
    {
        match reflink_path::try_reflink(src_owned.clone(), dst_owned.clone()).await {
            ReflinkOutcome::Cloned => {
                let elapsed = started.elapsed();
                let rate = rate_bps(total, elapsed);
                emit_started(&src_owned, &dst_owned, total, &events).await;
                let _ = events
                    .send(CopyEvent::Progress {
                        bytes: total,
                        total,
                        rate_bps: rate,
                    })
                    .await;
                let _ = events
                    .send(CopyEvent::Completed {
                        src: src_owned.clone(),
                        bytes: total,
                        duration: elapsed,
                        rate_bps: rate,
                    })
                    .await;
                return Ok(FastCopyOutcome {
                    strategy: ChosenStrategy::Reflink,
                    bytes: total,
                    duration: elapsed,
                    rate_bps: rate,
                });
            }
            ReflinkOutcome::NotSupported => {
                // Fall through to the next strategy.
            }
            ReflinkOutcome::Io(e) => {
                let err = CopyError::from_io(&src_owned, &dst_owned, e);
                let _ = events.send(CopyEvent::Failed { err: err.clone() }).await;
                return Err(err);
            }
        }
    }

    // ---------- 2. OS-native accelerated path ----------
    if !matches!(opts.strategy, CopyStrategy::AlwaysAsync) {
        let started_native = Instant::now();
        // Phase 43 — propagate the no-progress-callback hint through to
        // `CopyFileExW` / `CopyFile2`. The CLI sets this on `--quiet`;
        // GUI callers leave it `false` so their progress bars stay live.
        match native::try_native_copy(
            src_owned.clone(),
            dst_owned.clone(),
            total,
            ctrl.clone(),
            events.clone(),
            opts.disable_progress_callback,
            opts.strategy,
        )
        .await
        {
            NativeOutcome::Done { strategy, bytes } => {
                let elapsed = started_native.elapsed();
                let rate = rate_bps(bytes, elapsed);
                let _ = events
                    .send(CopyEvent::Completed {
                        src: src_owned.clone(),
                        bytes,
                        duration: elapsed,
                        rate_bps: rate,
                    })
                    .await;
                return Ok(FastCopyOutcome {
                    strategy,
                    bytes,
                    duration: elapsed,
                    rate_bps: rate,
                });
            }
            NativeOutcome::Cancelled => {
                let err = CopyError::from_io(
                    &src_owned,
                    &dst_owned,
                    std::io::Error::new(std::io::ErrorKind::Interrupted, "copy cancelled"),
                );
                let _ = events.send(CopyEvent::Failed { err: err.clone() }).await;
                return Err(err);
            }
            NativeOutcome::Unsupported => {
                // fall through to async fallback (or strict-fail).
            }
            NativeOutcome::Io(e) => {
                let err = CopyError::from_io(&src_owned, &dst_owned, e);
                let _ = events.send(CopyEvent::Failed { err: err.clone() }).await;
                return Err(err);
            }
        }
    }

    // ---------- 3. AlwaysFast hard-fails here ----------
    if matches!(opts.strategy, CopyStrategy::AlwaysFast) {
        let err = CopyError::from_io(
            &src_owned,
            &dst_owned,
            std::io::Error::other(
                "no fast path available (CopyStrategy::AlwaysFast); reflink and OS-native both reported NotSupported",
            ),
        );
        let _ = events.send(CopyEvent::Failed { err: err.clone() }).await;
        return Err(err);
    }

    // ---------- 4. Async fallback ----------
    run_async_fallback(&src_owned, &dst_owned, opts, ctrl, events).await
}

async fn run_async_fallback(
    src: &Path,
    dst: &Path,
    opts: CopyOptions,
    ctrl: CopyControl,
    events: mpsc::Sender<CopyEvent>,
) -> Result<FastCopyOutcome, CopyError> {
    // Prevent infinite recursion: strip the hook from the options we
    // pass to copy_file so it doesn't re-enter the dispatcher.
    let mut downgraded = opts;
    downgraded.fast_copy_hook = None;
    downgraded.strategy = CopyStrategy::AlwaysAsync;
    // FFM-M23 — the *outer* `copy_file` that reached this dispatcher
    // already brackets the whole read with its stability stats. Leaving
    // the policy on here would run a second, nested guard inside that
    // window: four stats per file instead of two, on what is the normal
    // path for any pair where reflink and the OS-native copy both
    // report `Unsupported` (cross-filesystem copies, external drives,
    // network mounts). The outer guard's window strictly contains this
    // one, so nothing is lost by turning the inner one off.
    downgraded.source_stability = freally_core::stability::SourceStability::Off;
    let report = copy_file(src, dst, downgraded, ctrl, events).await?;
    Ok(FastCopyOutcome {
        strategy: ChosenStrategy::AsyncFallback,
        bytes: report.bytes,
        duration: report.duration,
        rate_bps: report.rate_bps,
    })
}

async fn emit_started(src: &Path, dst: &Path, total: u64, events: &mpsc::Sender<CopyEvent>) {
    let _ = events
        .send(CopyEvent::Started {
            src: src.to_path_buf(),
            dst: dst.to_path_buf(),
            total_bytes: total,
        })
        .await;
}

fn rate_bps(bytes: u64, elapsed: std::time::Duration) -> u64 {
    let secs = elapsed.as_secs_f64();
    if secs <= 0.0 {
        return 0;
    }
    (bytes as f64 / secs) as u64
}
