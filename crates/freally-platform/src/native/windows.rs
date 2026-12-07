//! Windows native fast path.
//!
//! Strategy: `CopyFileExW` with our progress callback. The kernel's
//! own copy implementation is the fastest portable path on NTFS, ReFS,
//! and Dev Drive, and it integrates with VSS / sparse files / EFS.
//!
//! Pause / resume / cancel: `LPPROGRESS_ROUTINE` returns one of
//! `PROGRESS_CONTINUE` / `PROGRESS_CANCEL` / `PROGRESS_QUIET` /
//! `PROGRESS_STOP`. We poll [`CopyControl`] inside the callback —
//! `PROGRESS_CANCEL` aborts and discards the dst, `PROGRESS_QUIET`
//! mutes further callbacks but lets the copy finish, and we busy-spin
//! while paused (the callback runs on the I/O worker thread, so a
//! short spin is fine; the user-visible effect is a paused throughput
//! display that resumes immediately on `resume()`).
//!
//! Buffering: `CopyFileExW` accepts `COPY_FILE_NO_BUFFERING` to bypass
//! the cache for files ≥256 MiB — the same threshold Windows
//! Explorer / Robocopy use internally.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Instant;

use freally_core::{CopyControl, CopyEvent};
use tokio::sync::mpsc;
use windows_sys::Win32::Foundation::{BOOL, FALSE, GetLastError, TRUE};
use windows_sys::Win32::Storage::FileSystem::{CopyFileExW, LPPROGRESS_ROUTINE_CALLBACK_REASON};

use super::{NativeOutcome, PROGRESS_MIN_BYTES, PROGRESS_MIN_INTERVAL};
use crate::outcome::ChosenStrategy;

/// Below this size CopyFileExW's default buffered path wins:
/// the source is almost certainly already in page cache and the
/// destination write gets coalesced through the cache layer. At
/// or above, `COPY_FILE_NO_BUFFERING` avoids double-buffering
/// through the cache and lets the kernel stream directly to the
/// disk — much better for sustained throughput on cross-volume
/// copies.
///
/// Phase 13b tried 64 MiB to match Robocopy's internal threshold
/// but it REGRESSED the 256 MiB C→E benchmark by ~3× (338 →
/// 103 MiB/s): cross-volume copies between 64 MiB and the point
/// where the source fits in RAM benefit enormously from
/// page-cache read-prefetching + write coalescing on exFAT.
/// We put it back to 256 MiB (Windows Explorer's default); the
/// 10 GiB C→C workload still picks up the NO_BUFFERING path
/// since it sits well above the threshold.
///
/// Phase 38 follow-up: the threshold can be overridden at runtime
/// via `FREALLY_NO_BUFFERING_THRESHOLD_MB=<N>` (set to a very
/// large number to effectively disable). Used by `xtask bench-vs`
/// to A/B test on Dev Drive / NVMe-equipped machines where the
/// page-cache regression argument may not apply.
/// Phase 43 — minimum file size to engage `COPY_FILE_NO_BUFFERING`.
///
/// Background: Phase 13b shipped a 256 MiB threshold (Windows
/// Explorer's default). Phase 42 added an adaptive cap of 1 GiB
/// (`free_RAM / 4` clamped to `[256 MiB, 1 GiB]`) to limit
/// SuperFetch standby-list pollution on multi-GiB copies. That cap
/// lined Freally up to "lose" the head-to-head bench on the 10 GiB
/// workload because every other tested tool (cmd copy, RoboCopy
/// without `/J`, default-config TeraCopy) leaves writes buffered
/// and returns from the syscall before bytes are physically on
/// disk. Freally with `NO_BUFFERING` engaged was correctly waiting
/// for durability — but on the bench clock that looked 30 % slower.
///
/// Phase 43 reverses the priority: match Explorer / cmd / RoboCopy
/// throughput numbers on the common case, and only escalate to
/// `NO_BUFFERING` when the file genuinely cannot fit in the OS
/// write-back cache. The default floor is 16 GiB; the adaptive
/// formula uses `free_phys_ram` directly (not `/4`) so a 32 GiB
/// host with 24 GiB free will engage `NO_BUFFERING` only above
/// 24 GiB. The `FREALLY_NO_BUFFERING_THRESHOLD_MB` env var still
/// wins over both for opt-in tuning.
const NO_BUFFERING_THRESHOLD_DEFAULT: u64 = 16 * 1024 * 1024 * 1024;

fn no_buffering_threshold(_topo: &crate::topology::VolumeTopology) -> u64 {
    // Env-var override always wins. Cached per-process so the
    // string parse / env access happens once; set the variable
    // before launching the binary if you need a per-run override
    // (the bench harness does this via `Start-Process -Environment`).
    static ENV_OVERRIDE: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
    let override_val = ENV_OVERRIDE.get_or_init(|| {
        std::env::var("FREALLY_NO_BUFFERING_THRESHOLD_MB")
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .map(|mb| mb.saturating_mul(1024 * 1024))
    });
    if let Some(v) = override_val {
        return *v;
    }

    // Phase 43 default (restored): max(free_phys_ram, 16 GiB) for
    // every bus type. Phase 46 introduced a 1 GiB NVMe-specific
    // floor on the premise that PCIe Gen3+ outpaces page-cache
    // coalescing; head-to-head bench falsified that on real
    // hardware (CopyFileExW buffered won by ~3× at 256 MiB).
    let free = free_phys_ram_bytes().unwrap_or(0);
    free.max(NO_BUFFERING_THRESHOLD_DEFAULT)
}

/// Phase 42 — query free physical RAM via `GlobalMemoryStatusEx`.
/// Returns `None` on probe failure (so the threshold falls back to
/// the static 16 GiB default per Phase 43).
fn free_phys_ram_bytes() -> Option<u64> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut info: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    info.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    // SAFETY: info is a properly-sized MEMORYSTATUSEX with dwLength set.
    let ok = unsafe { GlobalMemoryStatusEx(&mut info) };
    if ok == 0 {
        return None;
    }
    Some(info.ullAvailPhys)
}

/// Phase 46 — does the current process token hold
/// `SE_MANAGE_VOLUME_NAME`?
///
/// `SetFileValidData` requires this privilege. When held, the
/// parallel-chunk + overlapped pipelines can default-on the lazy-
/// zero skip without forcing the user to set
/// `FREALLY_SKIP_ZERO_FILL=1` manually. Cached per-process —
/// privileges don't shift across a process's lifetime under
/// normal conditions (no DropProcessPrivileges call, no token
/// re-issuance).
///
/// Probes via `LookupPrivilegeValueW` + `OpenProcessToken` +
/// `PrivilegeCheck`. Returns `false` on any FFI failure
/// (conservative — we'd rather miss the optimisation than
/// surprise-engage it on a process that doesn't actually hold
/// the privilege).
pub(crate) fn has_manage_volume_privilege() -> bool {
    use std::sync::OnceLock;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, LUID};
    use windows_sys::Win32::Security::{
        LUID_AND_ATTRIBUTES, LookupPrivilegeValueW, PRIVILEGE_SET, PrivilegeCheck, TOKEN_QUERY,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    static CACHED: OnceLock<bool> = OnceLock::new();
    *CACHED.get_or_init(|| {
        // 1. Lookup the LUID for SeManageVolumePrivilege.
        let priv_name: Vec<u16> = "SeManageVolumePrivilege"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let mut luid: LUID = unsafe { std::mem::zeroed() };
        // SAFETY: priv_name is a NUL-terminated UTF-16 buffer; LUID
        // is a plain POD struct that LookupPrivilegeValueW writes
        // into. The NULL system-name pointer means "local system".
        let ok = unsafe { LookupPrivilegeValueW(std::ptr::null(), priv_name.as_ptr(), &mut luid) };
        if ok == 0 {
            return false;
        }

        // 2. Open the current process token with TOKEN_QUERY rights.
        let mut token: HANDLE = std::ptr::null_mut();
        // SAFETY: GetCurrentProcess returns a pseudo-handle that's
        // always valid; token is a stack-allocated HANDLE that
        // OpenProcessToken writes into.
        let ok = unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) };
        if ok == 0 {
            return false;
        }

        // 3. Build a one-entry PRIVILEGE_SET and ask Windows whether
        //    it's enabled in the token. `Control: 0` (i.e. neither
        //    `PRIVILEGE_SET_ALL_NECESSARY` nor flags) is fine for a
        //    single-privilege check; "any" and "all" coincide.
        let mut priv_set = PRIVILEGE_SET {
            PrivilegeCount: 1,
            Control: 0,
            Privilege: [LUID_AND_ATTRIBUTES {
                Luid: luid,
                Attributes: 0,
            }],
        };
        let mut result: i32 = 0;
        // SAFETY: token is a valid HANDLE owned by this scope until
        // the CloseHandle below; priv_set is properly sized for one
        // privilege; result is a stack-allocated BOOL that
        // PrivilegeCheck writes into.
        let check_ok = unsafe { PrivilegeCheck(token, &mut priv_set, &mut result) };
        // SAFETY: token was opened above; we own it.
        unsafe {
            CloseHandle(token);
        }
        check_ok != 0 && result != 0
    })
}
const ERROR_REQUEST_ABORTED: u32 = 1235;

/// The watcher that tells a native copy's progress: it reads the byte
/// count the copy's callback stores and sends a `CopyEvent::Progress`
/// at most every [`PROGRESS_MIN_INTERVAL`].
///
/// ⛔ It ends when the copy returns, never at its next tick. It used to
/// be told only by its own timer: the copy returned, and the caller
/// then awaited a watcher that slept out the rest of its 50 ms before
/// noticing. Every file copied through `CopyFileExW` with progress on
/// (every file the app copies) cost at least that long, so a worker
/// finished at most about twenty files a second however small they
/// were: 10 000 files of 4 KiB took the app 212 s where robocopy took
/// 9 (measured 2026-11-16). `--quiet` skipped the watcher, which is why
/// the engine's benchmarks never saw it.
struct ProgressWatch {
    done: Arc<tokio::sync::Notify>,
    task: tokio::task::JoinHandle<()>,
}

impl ProgressWatch {
    /// Start watching, or `None` where there is nothing to tell: the
    /// caller asked for no progress, or the file is smaller than one
    /// step of progress ([`PROGRESS_MIN_BYTES`]) and could never report
    /// any. The copy's own callback (pause, cancel) is not this.
    fn start(
        disable_callback: bool,
        total: u64,
        ctx: &Arc<CallbackCtx>,
        events: &mpsc::Sender<CopyEvent>,
    ) -> Option<Self> {
        if disable_callback || total < PROGRESS_MIN_BYTES {
            return None;
        }
        let done = Arc::new(tokio::sync::Notify::new());
        let done_for_poll = done.clone();
        let events = events.clone();
        let ctx = ctx.clone();
        let started = Instant::now();
        let task = tokio::spawn(async move {
            // ⛔ The first tick is one interval away, never "now". An
            // interval's immediate first tick still waits for the timer's
            // next turn (up to a Windows timer quantum, 15.6 ms), and a
            // watcher parked on it could not hear the copy return: every
            // file of 16 KiB or more waited for it (measured 2026-11-16:
            // 7 to 11 ms a file, a folder of medium files four times
            // slower with progress on). Here the only thing awaited is
            // the `select!`, so the copy's return is heard at once.
            let mut ticker = tokio::time::interval_at(
                tokio::time::Instant::now() + PROGRESS_MIN_INTERVAL,
                PROGRESS_MIN_INTERVAL,
            );
            ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            let mut last_emit_bytes: u64 = 0;
            loop {
                tokio::select! {
                    // The copy returned: nothing more to tell.
                    _ = done_for_poll.notified() => break,
                    _ = ticker.tick() => {}
                }
                let bytes = ctx.bytes.load(Ordering::Relaxed);
                if bytes.saturating_sub(last_emit_bytes) >= PROGRESS_MIN_BYTES {
                    let rate = super::fast_rate_bps(bytes, started.elapsed());
                    let _ = events
                        .send(CopyEvent::Progress {
                            bytes,
                            total,
                            rate_bps: rate,
                        })
                        .await;
                    last_emit_bytes = bytes;
                }
                // The caller left without `finish` (it handed the copy
                // to another path): its context is gone, so stop.
                if Arc::strong_count(&ctx) == 1 {
                    break;
                }
            }
        });
        Some(Self { done, task })
    }

    /// The copy has returned. `notify_one` keeps its permit when the
    /// watcher is not waiting at that instant, so the wake is never lost.
    async fn finish(self) {
        self.done.notify_one();
        let _ = self.task.await;
    }
}

// Stable Win32 ABI constants. windows-sys 0.59 ships these under
// `Win32::System::WindowsProgramming` which would require an extra
// feature flag — we just inline the ABI values to keep the dependency
// surface narrow.
const PROGRESS_CONTINUE: u32 = 0;
const PROGRESS_CANCEL: u32 = 1;
const PROGRESS_STOP: u32 = 2;
const PROGRESS_QUIET: u32 = 3;
const COPY_FILE_NO_BUFFERING: u32 = 0x00001000;
/// Phase 42 — Win10 1903+ (always satisfied on Win11+ baseline).
/// Negotiates SMB v3.1.1 traffic compression on remote (UNC) dests.
/// Free win on slow links; ignored when dest is local. Incompatible
/// with SMB Direct / RDMA — but those are server SKUs and the
/// negotiation simply skips the flag, so passing it unconditionally
/// on UNC dests is safe.
const COPY_FILE_REQUEST_COMPRESSED_TRAFFIC: u32 = 0x10000000;

#[allow(dead_code)] // forward-compat: Windows error codes
const ERROR_NOT_SUPPORTED: u32 = 50;
#[allow(dead_code)]
const _PROGRESS_STOP_USED: u32 = PROGRESS_STOP;

/// Phase 13 tuning: the callback runs on `CopyFileExW`'s internal
/// worker thread and every microsecond it spends stalls the copy.
/// We used to `send` on an `mpsc::UnboundedSender` per-callback,
/// which adds a heap allocation + cross-thread hand-off 4 000 times
/// in a 256 MiB copy — measurable even when it's only ~100 ns per
/// call. The new shape is strictly atomic-only:
///
/// - Callback: check cancel → check pause → store bytes → return.
///   No channel send, no allocation, no syscalls unless paused.
/// - Progress emission: a tokio polling task reads `bytes` every
///   `PROGRESS_MIN_INTERVAL` and decides whether to emit a
///   `CopyEvent::Progress`. This caps emissions at ~20 / s regardless
///   of internal chunk count, and keeps the hot callback path as
///   close to a no-op as we can get on Rust's ABI.
struct CallbackCtx {
    ctrl: CopyControl,
    bytes: AtomicU64,
    cancel_flag: AtomicBool,
}

unsafe extern "system" fn progress_routine(
    total_file_size: i64,
    total_bytes_transferred: i64,
    _stream_size: i64,
    _stream_bytes_transferred: i64,
    _stream_number: u32,
    _callback_reason: LPPROGRESS_ROUTINE_CALLBACK_REASON,
    _src_handle: *mut core::ffi::c_void,
    _dst_handle: *mut core::ffi::c_void,
    ctx_raw: *const core::ffi::c_void,
) -> u32 {
    // SAFETY: ctx_raw was set via copyfile_state_set's symmetric
    // pointer in the dispatcher, where it points at an `Arc<CallbackCtx>`
    // that outlives the CopyFileExW call.
    let ctx = unsafe { &*(ctx_raw as *const CallbackCtx) };

    if ctx.ctrl.is_cancelled() {
        ctx.cancel_flag.store(true, Ordering::Release);
        return PROGRESS_CANCEL;
    }

    // Park inside the callback while paused. `CopyFileExW` runs the
    // callback on the worker thread that's also driving the copy, so
    // returning slowly stalls the I/O — exactly what we want.
    while ctx.ctrl.is_paused() {
        std::thread::sleep(std::time::Duration::from_millis(20));
        if ctx.ctrl.is_cancelled() {
            ctx.cancel_flag.store(true, Ordering::Release);
            return PROGRESS_CANCEL;
        }
    }

    // Fast path: single relaxed atomic store. The polling task picks
    // this up; we do NOT allocate / send / cross thread boundaries here.
    if total_bytes_transferred >= 0 {
        ctx.bytes
            .store(total_bytes_transferred as u64, Ordering::Relaxed);
    }

    // Once we've reached EOF we can ask Windows to stop firing the
    // callback to save crossings — pure micro-opt.
    if total_file_size >= 0 && total_bytes_transferred == total_file_size {
        return PROGRESS_QUIET;
    }
    PROGRESS_CONTINUE
}

/// Phase 13c — `Auto`-strategy gate for parallel multi-chunk copy.
/// Engages ONLY on topologies where N concurrent streams map onto
/// independent hardware queues (RAID / SMB / iSCSI / file-backed
/// virtual). Returns `None` on single-spindle SSD / NVMe / SATA / USB,
/// where parallel chunks regress (Phase 13c −25%/−76% measurements).
/// A future belt-and-suspenders `same_physical_disk` probe
/// (`IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS`) could additionally guard the
/// distinct-disk case, but `parallel_chunk_friendly()` already keeps the
/// path off for every single-spindle bus class, so it's deferred.
fn auto_parallel_chunks(total: u64, dst_topo: &crate::topology::VolumeTopology) -> Option<usize> {
    (total >= super::parallel::MIN_FILE_FOR_PARALLEL && dst_topo.parallel_chunk_friendly())
        .then_some(super::parallel::DEFAULT_NUM_CHUNKS)
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn try_native_copy(
    src: PathBuf,
    dst: PathBuf,
    total: u64,
    ctrl: CopyControl,
    events: mpsc::Sender<CopyEvent>,
    // Phase 43 — when `true`, skip installing the per-chunk progress
    // callback on `CopyFileExW` / `CopyFile2` and skip the polling
    // task that drives `CopyEvent::Progress`. The CLI sets this on
    // `--quiet` runs where no UI is consuming progress; the GUI
    // leaves it `false` so the per-50 ms progress stream still drives
    // its bar. Saves a kernel→user thread crossing per kernel chunk
    // (~tens of thousands on multi-GB copies).
    disable_callback: bool,
    // Phase 13c — selects the parallel multi-chunk path. `ParallelChunks`
    // forces it (expert override); any other strategy uses the
    // topology-gated `auto_parallel_chunks` + the `FREALLY_PARALLEL_CHUNKS`
    // env escape hatch.
    strategy: freally_core::CopyStrategy,
) -> NativeOutcome {
    // Phase 13c — an explicit `ParallelChunks` selection is an expert
    // override: skip the IoRing + overlapped fast paths entirely so
    // control reaches the parallel-chunk block below (otherwise the
    // auto-overlapped path `return`s first on the very multi-queue
    // topologies a user would force parallel chunks for). `Auto` and
    // every other strategy are unaffected — they keep the existing
    // IoRing → overlapped → auto-overlapped → parallel ordering.
    let force_parallel = matches!(strategy, freally_core::CopyStrategy::ParallelChunks);

    // Phase 47 — opt-in IoRing fast path (Win 11 22000+).
    // Gate behind `FREALLY_IORING_IO=1`. When the env var is set
    // and the file is ≥256 MiB, attempt the IoRing path. If the
    // kernel doesn't support it (Win 10 / older 22H2 / DLL absent),
    // `try_ioring_copy` returns `Unsupported` and we fall through
    // to the IOCP overlapped / CopyFileExW pathways below. See
    // `windows_ioring.rs` for capability detection.
    if !force_parallel && super::windows_ioring::requested(total).is_some() {
        match super::windows_ioring::try_ioring_copy(
            src.clone(),
            dst.clone(),
            total,
            ctrl.clone(),
            events.clone(),
        )
        .await
        {
            NativeOutcome::Unsupported => {
                // Fall through to overlapped IOCP / CopyFileExW.
            }
            other => return other,
        }
    }

    // Phase 38 follow-up — opt-in Robocopy-style overlapped I/O
    // pipeline for large files. Gate behind
    // `FREALLY_OVERLAPPED_IO=1` so users can A/B test against
    // the default `CopyFileExW` path on NVMe / Dev Drive hardware
    // without risking the default path until numbers prove it
    // universally wins.
    if !force_parallel && super::windows_overlapped::requested(total).is_some() {
        return super::windows_overlapped::try_overlapped_copy(src, dst, total, ctrl, events).await;
    }

    // Phase 41 / 42 / 46 — auto-engage overlapped pipeline.
    //
    // History:
    //   - Phase 41 (cross-volume, ≥1 GiB): closed the COMPETITOR-TEST
    //     gap on 10 GiB · C→E (USB-attached SSD) where Robocopy beat
    //     us by ~48 %. Same-volume NVMe stayed on the buffered
    //     `CopyFileExW` default.
    //   - Phase 42 added the IOCTL_STORAGE_QUERY_PROPERTY topology
    //     probe so slot/buffer/QD/NO_BUFFERING become per-bus
    //     decisions instead of fixed USB-tuned defaults.
    //   - Phase 46 (this change) drops the hard cross-volume gate on
    //     bus types that always benefit from a deep pipeline: NVMe
    //     (256 MiB threshold) and networked / multi-spindle storage
    //     (SMB / iSCSI / RAID / VHDX, 1 GiB threshold). Other bus
    //     types (SATA SSD / USB / HDD / SD) keep the Phase 41
    //     cross-volume + 1 GiB rule — same-volume SATA SSD already
    //     saturates on plain CopyFileExW.
    //
    // Probe topology once up front so it's available for both the
    // overlapped routing decision AND the NO_BUFFERING threshold
    // below (which on NVMe is 1 GiB, see `no_buffering_threshold`).
    // The probe is cached per-volume in `topology.rs` so re-calling
    // for the same drive is a hash-map hit, not an IOCTL.
    //
    // Opt out via `FREALLY_DISABLE_AUTO_OVERLAPPED=1` if the new
    // same-volume engagement regresses on a specific user's
    // hardware (it ships an env-var escape hatch, not a recompile).
    let dst_topo = crate::topology::probe(&dst)
        .unwrap_or_else(crate::topology::VolumeTopology::conservative_default);
    let auto_overlapped_disabled = std::env::var("FREALLY_DISABLE_AUTO_OVERLAPPED")
        .ok()
        .as_deref()
        .is_some_and(|v| matches!(v, "1" | "true" | "on"));
    let auto_overlapped_threshold = if auto_overlapped_disabled {
        None
    } else {
        dst_topo.auto_overlapped_threshold(is_cross_volume(&src, &dst))
    };
    if !force_parallel
        && let Some(threshold) = auto_overlapped_threshold
        && total >= threshold
    {
        // Per-bus slot/buffer/QD picker per the swarm-research table:
        //   NVMe   → 1 MiB / QD 8 / NO_BUFFERING on
        //   SATA SSD → 256 KiB / QD 4 / NO_BUFFERING on
        //   HDD    → 4 MiB / QD 1 / NO_BUFFERING off (cache friendly)
        //   USB    → 512 KiB / QD ≤4 / NO_BUFFERING off
        //   SMB    → 1 MiB / QD 8 / NO_BUFFERING off
        let buffer_kb = dst_topo.recommended_buffer_bytes() / 1024;
        let slots = dst_topo.recommended_queue_depth();
        let no_buffering = dst_topo.overlapped_past_the_cache();
        return super::windows_overlapped::try_overlapped_copy_with_config(
            src,
            dst,
            total,
            ctrl,
            events,
            Some(slots),
            Some(buffer_kb),
            Some(no_buffering),
        )
        .await;
    }

    // Phase 13c — parallel multi-chunk copy for large files. Two ways in:
    //   * `CopyStrategy::ParallelChunks` — explicit expert override:
    //     engages on ANY topology ≥ the 1 GiB floor (honours an explicit
    //     `FREALLY_PARALLEL_CHUNKS=<N>` count, else `DEFAULT_NUM_CHUNKS`).
    //   * any other strategy (incl. `Auto`) — the `FREALLY_PARALLEL_CHUNKS`
    //     env escape hatch still works for A/B testing; otherwise
    //     `auto_parallel_chunks` engages ONLY where the N streams map onto
    //     independent hardware queues (RAID / SMB / iSCSI / file-backed
    //     virtual). It NEVER auto-fires on a single SSD / NVMe / SATA /
    //     USB spindle, where it regresses (Phase 13c −25%/−76%).
    let parallel_chunks = match strategy {
        freally_core::CopyStrategy::ParallelChunks => super::parallel::requested_chunks(total)
            .or_else(|| {
                (total >= super::parallel::MIN_FILE_FOR_PARALLEL)
                    .then_some(super::parallel::DEFAULT_NUM_CHUNKS)
            }),
        _ => super::parallel::requested_chunks(total)
            .or_else(|| auto_parallel_chunks(total, &dst_topo)),
    };
    if let Some(n) = parallel_chunks {
        return super::parallel::parallel_chunk_copy(src, dst, total, n, ctrl, events).await;
    }

    // Phase 42 — pre-copy attribute probe. The result feeds:
    // - the CopyFile2-vs-CopyFileExW routing decision (sparse
    //   sources on Win11 22H2+ go through CopyFile2 with
    //   COPY_FILE_ENABLE_SPARSE_COPY for native sparseness
    //   preservation),
    // - downstream logging (cloud placeholders / encrypted /
    //   compressed sources warrant a one-line log entry),
    // - the eventual hardlink-set scanner (#13) once it exists.
    let src_attrs = crate::attrs::probe(&src).unwrap_or_default();

    // Phase 42 follow-up — surface the noteworthy attribute classes
    // to stderr so operators see why a copy is slow / hydrating
    // network bytes / re-keying EFS material. The most user-impactful
    // one is `is_recall_on_data_access` — modern OneDrive cloud-only
    // placeholders silently trigger gigabyte-scale downloads when
    // read, and the user deserves a heads-up before the copy starts.
    // (Stays as `eprintln!` to match the existing
    // `freally-platform: WARNING — …` style elsewhere in this crate;
    // there's no tracing subscriber wired at this layer.)
    if src_attrs.is_recall_on_data_access {
        eprintln!(
            "freally-platform: NOTE — source {:?} is a OneDrive / Cloud Files \
             placeholder (RECALL_ON_DATA_ACCESS); reading it will trigger a \
             transparent hydration download from the cloud provider before \
             the copy can complete.",
            src
        );
    }
    if src_attrs.is_encrypted {
        eprintln!(
            "freally-platform: NOTE — source {:?} is EFS-encrypted; \
             CopyFileExW will re-encrypt at the destination using the source \
             keys (cross-volume copies to non-NTFS targets may fail without \
             OpenEncryptedFileRaw).",
            src
        );
    }
    if src_attrs.is_compressed {
        eprintln!(
            "freally-platform: NOTE — source {:?} is NTFS-compressed; the \
             kernel decompresses on read and the destination is written \
             uncompressed unless FSCTL_SET_COMPRESSION is reapplied.",
            src
        );
    }

    let mut flags: u32 = if total >= no_buffering_threshold(&dst_topo) {
        COPY_FILE_NO_BUFFERING
    } else {
        0
    };
    // Phase 42 — opportunistic SMB traffic compression on UNC dests.
    // Always-satisfied on the Win11+ baseline (introduced in
    // Win10 1903); on local dests the kernel ignores the flag.
    //
    // Phase 40 — when the flag is engaged, fire a one-shot
    // `SmbCompressionActive` event so the UI can render the header
    // badge + post-completion "Saved over the network" toast. The
    // negotiated chained-compression algorithm is server-decided in
    // the SMB 3.1.1 handshake and is not surfaced through any public
    // user-mode API today, so we report `"unknown"` as the wire
    // string. A future kernel-mode probe can fill this in without
    // breaking the wire format.
    if crate::topology::is_unc_path(&dst) {
        flags |= COPY_FILE_REQUEST_COMPRESSED_TRAFFIC;
        let _ = events
            .send(CopyEvent::SmbCompressionActive { algo: "unknown" })
            .await;
    }

    // Before `Started` and the progress watch: CopyFile2's path sends its
    // own of both, and sending them here first sent `Started` twice
    // (Gemini's review, B-92).
    //
    // Phase 42 — sparse sources on Win11 22H2+ benefit from
    // CopyFile2's `COPY_FILE_ENABLE_SPARSE_COPY` flag, which
    // preserves unallocated zero ranges natively. Route through the
    // CopyFile2 wrapper instead of CopyFileExW. Falls back to
    // CopyFileExW on older Win11 builds (21H2 → manual sparse
    // pathway in `engine.rs`).
    if src_attrs.is_sparse && crate::os::is_win11_22h2_plus() {
        return try_copy_file_2(
            src.clone(),
            dst.clone(),
            total,
            ctrl.clone(),
            events.clone(),
            flags,
            true, // enable_sparse_copy
            disable_callback,
        )
        .await;
    }

    super::emit_started(&src, &dst, total, &events).await;

    let ctx = Arc::new(CallbackCtx {
        ctrl: ctrl.clone(),
        bytes: AtomicU64::new(0),
        cancel_flag: AtomicBool::new(false),
    });

    // Phase 13 tuning: progress is a polling task that reads the
    // callback's atomic every `PROGRESS_MIN_INTERVAL` rather than
    // reacting to a per-chunk channel send. This keeps the hot
    // callback path allocation-free and shaves real wall-clock
    // time off cached same-volume copies (where callback overhead
    // is a large fraction of the syscall time).
    //
    // Phase 43 — the polling task only runs when the caller wants
    // progress events. CLI `--quiet` and bench harnesses pass
    // `disable_callback = true`, in which case we skip both the
    // task spawn AND the per-chunk callback installation below.
    let progress = ProgressWatch::start(disable_callback, total, &ctx, &events);

    let src_w = wide(&src);
    let dst_w = wide(&dst);
    // Phase 42 — tightened invariants. `wide()` always appends a NUL,
    // but we sanity-guard the FFI precondition explicitly so any future
    // refactor that strips the terminator gets caught in debug.
    debug_assert_eq!(
        src_w.last().copied(),
        Some(0u16),
        "src wide buffer must be NUL-terminated for CopyFileExW"
    );
    debug_assert_eq!(
        dst_w.last().copied(),
        Some(0u16),
        "dst wide buffer must be NUL-terminated for CopyFileExW"
    );
    // An empty file is copied like any other (CopyFileExW makes an empty
    // destination); asserting it had bytes panicked a debug build on one
    // (Gemini's review, B-92).

    let ctx_for_block = ctx.clone();
    // Phase 43 — when the caller opted out of progress events
    // (e.g. CLI `--quiet`), pass NULL for the progress callback so
    // CopyFileExW doesn't fire it per kernel chunk. Saves a thread
    // crossing per chunk; on a 10 GiB copy that's tens of thousands
    // of avoided crossings. The cancel-pending flag is unused in
    // this path because a callback-less copy can't cooperatively
    // cancel mid-stream — callers wanting cancel should leave the
    // callback installed.
    let join = tokio::task::spawn_blocking(move || {
        let mut cancel_pending: BOOL = FALSE;
        // SAFETY: src_w and dst_w are NUL-terminated UTF-16 buffers
        // owned by this scope; the callback context outlives this
        // call (held via Arc); cancel_pending is read but not mutated
        // by CopyFileExW once the call returns.
        let ok = unsafe {
            CopyFileExW(
                src_w.as_ptr(),
                dst_w.as_ptr(),
                if disable_callback {
                    None
                } else {
                    Some(progress_routine)
                },
                if disable_callback {
                    std::ptr::null()
                } else {
                    Arc::as_ptr(&ctx_for_block) as *const core::ffi::c_void
                },
                &mut cancel_pending as *mut BOOL,
                flags,
            )
        };
        if ok == TRUE {
            Ok(())
        } else {
            // SAFETY: GetLastError is thread-local and always valid to
            // call after a Windows API failure.
            let raw = unsafe { GetLastError() };
            Err(io::Error::from_raw_os_error(raw as i32))
        }
    })
    .await;

    drop(ctx);
    // The copy has returned: the watcher ends now, not at its next tick.
    if let Some(progress) = progress {
        progress.finish().await;
    }

    match join {
        Ok(Ok(())) => {
            // CopyFileExW guarantees the destination matches `total`
            // bytes on success.
            let bytes = total;
            NativeOutcome::Done {
                strategy: ChosenStrategy::CopyFileExW,
                bytes,
            }
        }
        Ok(Err(e)) => {
            // Map cancellation: ERROR_REQUEST_ABORTED is what
            // CopyFileExW returns when the callback returned
            // PROGRESS_CANCEL.
            if e.raw_os_error() == Some(ERROR_REQUEST_ABORTED as i32) {
                return NativeOutcome::Cancelled;
            }
            NativeOutcome::Io(e)
        }
        Err(join_err) => NativeOutcome::Io(io::Error::other(format!(
            "CopyFileExW spawn_blocking panicked: {join_err}"
        ))),
    }
}

/// A small file copied right here, for a caller already off the async
/// runtime (the engine's one blocking call per small file, 17.5ak,
/// 2026-12-07): Windows' own `CopyFileExW`, as the async path calls it for
/// a small file, with no progress callback (a file of at most
/// `ONE_CALL_LIMIT` copies in a few milliseconds). `None` for a file the
/// async path must take: a share (its traffic compression and that
/// event), a destination on the source's own volume that is not NTFS (a
/// block clone is tried there first, as the dispatcher does), a cloud
/// placeholder or a sparse file (CopyFile2's sparse copy), or a big-file
/// path asked for by its environment switch.
pub(crate) fn copy_small_blocking(
    src: &Path,
    dst: &Path,
    source: &std::fs::Metadata,
) -> Option<io::Result<()>> {
    use std::os::windows::fs::MetadataExt;
    const SPARSE: u32 = 0x0000_0200;
    const RECALL_ON_OPEN: u32 = 0x0004_0000;
    const RECALL_ON_DATA_ACCESS: u32 = 0x0040_0000;
    let total = source.len();
    if source.file_attributes() & (SPARSE | RECALL_ON_OPEN | RECALL_ON_DATA_ACCESS) != 0
        || crate::topology::is_unc_path(dst)
        || super::windows_ioring::requested(total).is_some()
        || super::windows_overlapped::requested(total).is_some()
        || super::parallel::requested_chunks(total).is_some()
    {
        return None;
    }
    // The dispatcher's own rule: a block clone is tried only on one volume
    // that is not NTFS (unknown counts as one volume).
    let one_volume = match (volume_serial(src), volume_serial(dst)) {
        (Some(a), Some(b)) => a == b,
        _ => true,
    };
    if one_volume && filesystem_name(dst).as_deref() != Some("ntfs") {
        return None;
    }
    let src_w = wide(src);
    let dst_w = wide(dst);
    let mut cancel_pending: BOOL = FALSE;
    // SAFETY: both buffers are NUL-terminated UTF-16 owned by this scope;
    // no progress routine, so no context pointer outlives the call.
    let ok = unsafe {
        CopyFileExW(
            src_w.as_ptr(),
            dst_w.as_ptr(),
            None,
            std::ptr::null(),
            &mut cancel_pending as *mut BOOL,
            0,
        )
    };
    Some(if ok == TRUE {
        Ok(())
    } else {
        // SAFETY: GetLastError is thread-local and valid after a failure.
        Err(io::Error::from_raw_os_error(
            unsafe { GetLastError() } as i32
        ))
    })
}

// ---------------------------------------------------------------------
// Phase 42 — CopyFile2 path (sparse-source Win11 22H2+).
// ---------------------------------------------------------------------

/// `COPY_FILE_ENABLE_SPARSE_COPY` from `winbase.h` — Win11 22H2+ flag
/// that tells CopyFile2 to preserve sparse unallocated ranges
/// natively, skipping the read-zeros / write-zeros round-trip.
const COPY_FILE_ENABLE_SPARSE_COPY: u32 = 0x20000000;

/// CopyFile2 message types we care about. Stable Win32 ABI.
const COPYFILE2_CALLBACK_CHUNK_FINISHED: u32 = 2;
const COPYFILE2_CALLBACK_ERROR: u32 = 5;

/// CopyFile2 callback action codes.
const COPYFILE2_PROGRESS_CONTINUE: u32 = 0;
const COPYFILE2_PROGRESS_CANCEL: u32 = 1;
const COPYFILE2_PROGRESS_QUIET: u32 = 3;

/// Minimal header for `COPYFILE2_MESSAGE`. The full union has many
/// variants — we read the fixed prefix (`Type`, `dwPadding`) and
/// then re-cast the buffer to the variant we need based on `Type`.
/// Stable Win32 ABI; layout matches `winbase.h`.
#[repr(C)]
#[allow(non_snake_case)]
struct CopyFile2MessageHeader {
    Type: u32,
    dwPadding: u32,
}

/// `COPYFILE2_MESSAGE.Info.ChunkFinished` — the variant we read for
/// progress accounting.
#[repr(C)]
#[allow(non_snake_case)]
struct CopyFile2ChunkFinished {
    header: CopyFile2MessageHeader,
    dwStreamNumber: u32,
    dwReserved: u32,
    hSourceFile: *mut core::ffi::c_void,
    hDestinationFile: *mut core::ffi::c_void,
    uliChunkNumber: u64,
    uliChunkSize: u64,
    uliStreamSize: u64,
    uliStreamBytesTransferred: u64,
    uliTotalFileSize: u64,
    uliTotalBytesTransferred: u64,
}

/// `COPYFILE2_EXTENDED_PARAMETERS` layout per `winbase.h`. We hand-
/// roll this so we don't need an extra windows-sys feature flag for
/// the CopyFile2 path while the migration remains scoped to sparse
/// sources.
#[repr(C)]
#[allow(non_snake_case)]
struct CopyFile2ExtendedParameters {
    dwSize: u32,
    dwCopyFlags: u32,
    pfCancel: *mut BOOL,
    pProgressRoutine: Option<
        unsafe extern "system" fn(*const CopyFile2MessageHeader, *mut core::ffi::c_void) -> u32,
    >,
    pvCallbackContext: *mut core::ffi::c_void,
}

// Defensive compile-time assertions: the three hand-rolled structs
// above must match the `winbase.h` ABI exactly or we'll silently
// corrupt CopyFile2's parameter / message reads. The offsets below
// are the documented x64 layout; the `target_pointer_width = "64"`
// gate keeps a future 32-bit-Windows port building (where pointer
// fields would shift). The shipped MSVC x64 toolchain is the only
// supported target today.
#[cfg(target_pointer_width = "64")]
const _: () = {
    use std::mem::{offset_of, size_of};

    // CopyFile2MessageHeader — { u32, u32 }, total 8 bytes.
    assert!(offset_of!(CopyFile2MessageHeader, Type) == 0);
    assert!(offset_of!(CopyFile2MessageHeader, dwPadding) == 4);
    assert!(size_of::<CopyFile2MessageHeader>() == 8);

    // CopyFile2ChunkFinished — { header(8), 2×u32(8), 2×ptr(16), 6×u64(48) }.
    assert!(offset_of!(CopyFile2ChunkFinished, header) == 0);
    assert!(offset_of!(CopyFile2ChunkFinished, dwStreamNumber) == 8);
    assert!(offset_of!(CopyFile2ChunkFinished, dwReserved) == 12);
    assert!(offset_of!(CopyFile2ChunkFinished, hSourceFile) == 16);
    assert!(offset_of!(CopyFile2ChunkFinished, hDestinationFile) == 24);
    assert!(offset_of!(CopyFile2ChunkFinished, uliChunkNumber) == 32);
    assert!(offset_of!(CopyFile2ChunkFinished, uliChunkSize) == 40);
    assert!(offset_of!(CopyFile2ChunkFinished, uliStreamSize) == 48);
    assert!(offset_of!(CopyFile2ChunkFinished, uliStreamBytesTransferred) == 56);
    assert!(offset_of!(CopyFile2ChunkFinished, uliTotalFileSize) == 64);
    assert!(offset_of!(CopyFile2ChunkFinished, uliTotalBytesTransferred) == 72);

    // CopyFile2ExtendedParameters — { 2×u32, ptr, fn-ptr, ptr } = 32 bytes.
    assert!(offset_of!(CopyFile2ExtendedParameters, dwSize) == 0);
    assert!(offset_of!(CopyFile2ExtendedParameters, dwCopyFlags) == 4);
    assert!(offset_of!(CopyFile2ExtendedParameters, pfCancel) == 8);
    assert!(offset_of!(CopyFile2ExtendedParameters, pProgressRoutine) == 16);
    assert!(offset_of!(CopyFile2ExtendedParameters, pvCallbackContext) == 24);
    assert!(size_of::<CopyFile2ExtendedParameters>() == 32);
};

unsafe extern "system" {
    /// `CopyFile2` from kernel32. Declared inline so we don't need to
    /// add `Win32_Storage_FileSystem` extras for this single function;
    /// the symbol is part of the ABI-stable kernel32 surface and has
    /// been since Windows 8.
    ///
    /// `extern "system"` is the canonical ABI for Win32 imports — on
    /// x64 it coincides with the platform C ABI, but on the (now-rare)
    /// 32-bit Windows target it resolves to `stdcall`. Using the
    /// canonical ABI here insulates the FFI surface from any future
    /// 32-bit Windows port regression.
    fn CopyFile2(
        pwszExistingFileName: *const u16,
        pwszNewFileName: *const u16,
        pExtendedParameters: *const CopyFile2ExtendedParameters,
    ) -> i32; // HRESULT
}

unsafe extern "system" fn copyfile2_callback(
    msg_ptr: *const CopyFile2MessageHeader,
    ctx_raw: *mut core::ffi::c_void,
) -> u32 {
    // SAFETY: ctx_raw points at the same `CallbackCtx` we wired up
    // for the CopyFileExW path; layout is identical (we reuse the
    // type so callers see one telemetry surface).
    let ctx = unsafe { &*(ctx_raw as *const CallbackCtx) };

    if ctx.ctrl.is_cancelled() {
        ctx.cancel_flag.store(true, Ordering::Release);
        return COPYFILE2_PROGRESS_CANCEL;
    }

    while ctx.ctrl.is_paused() {
        std::thread::sleep(std::time::Duration::from_millis(20));
        if ctx.ctrl.is_cancelled() {
            ctx.cancel_flag.store(true, Ordering::Release);
            return COPYFILE2_PROGRESS_CANCEL;
        }
    }

    // SAFETY: msg_ptr is a valid CopyFile2 message for the duration
    // of this callback per Win32 contract.
    let header = unsafe { &*msg_ptr };
    if header.Type == COPYFILE2_CALLBACK_CHUNK_FINISHED {
        // Re-cast the message buffer to the ChunkFinished variant.
        let chunk: &CopyFile2ChunkFinished =
            unsafe { &*(msg_ptr as *const CopyFile2ChunkFinished) };
        ctx.bytes
            .store(chunk.uliTotalBytesTransferred, Ordering::Relaxed);
        if chunk.uliTotalBytesTransferred == chunk.uliTotalFileSize {
            return COPYFILE2_PROGRESS_QUIET;
        }
    } else if header.Type == COPYFILE2_CALLBACK_ERROR {
        // Surfaced via the HRESULT return; no action needed here.
        return COPYFILE2_PROGRESS_CONTINUE;
    }

    COPYFILE2_PROGRESS_CONTINUE
}

#[allow(clippy::too_many_arguments)]
async fn try_copy_file_2(
    src: PathBuf,
    dst: PathBuf,
    total: u64,
    ctrl: CopyControl,
    events: mpsc::Sender<CopyEvent>,
    base_flags: u32,
    enable_sparse_copy: bool,
    // Phase 43 — symmetric with `try_native_copy`. When `true`, skip
    // both the polling task and the per-chunk `copyfile2_callback`
    // installation; CopyFile2 runs without firing its progress
    // callback per chunk.
    disable_callback: bool,
) -> NativeOutcome {
    super::emit_started(&src, &dst, total, &events).await;

    let ctx = Arc::new(CallbackCtx {
        ctrl: ctrl.clone(),
        bytes: AtomicU64::new(0),
        cancel_flag: AtomicBool::new(false),
    });

    let progress = ProgressWatch::start(disable_callback, total, &ctx, &events);

    let src_w = wide(&src);
    let dst_w = wide(&dst);
    let mut flags = base_flags;
    if enable_sparse_copy {
        flags |= COPY_FILE_ENABLE_SPARSE_COPY;
    }

    let ctx_for_block = ctx.clone();
    let join = tokio::task::spawn_blocking(move || {
        let mut cancel: BOOL = FALSE;
        let params = CopyFile2ExtendedParameters {
            dwSize: std::mem::size_of::<CopyFile2ExtendedParameters>() as u32,
            dwCopyFlags: flags,
            pfCancel: &mut cancel as *mut BOOL,
            pProgressRoutine: if disable_callback {
                None
            } else {
                Some(copyfile2_callback)
            },
            pvCallbackContext: if disable_callback {
                std::ptr::null_mut()
            } else {
                Arc::as_ptr(&ctx_for_block) as *mut core::ffi::c_void
            },
        };
        // SAFETY: src_w / dst_w are NUL-terminated UTF-16; params is a
        // properly-sized COPYFILE2_EXTENDED_PARAMETERS owned by this
        // scope; ctx is held via Arc for the duration of the call.
        let hresult = unsafe { CopyFile2(src_w.as_ptr(), dst_w.as_ptr(), &params) };
        if hresult >= 0 {
            Ok(())
        } else {
            Err(copyfile2_hresult_to_io_error(hresult))
        }
    })
    .await;

    drop(ctx);
    if let Some(progress) = progress {
        progress.finish().await;
    }

    match join {
        Ok(Ok(())) => NativeOutcome::Done {
            strategy: ChosenStrategy::CopyFileExW, // share telemetry slot
            bytes: total,
        },
        Ok(Err(e)) => {
            if e.raw_os_error() == Some(ERROR_REQUEST_ABORTED as i32) {
                return NativeOutcome::Cancelled;
            }
            NativeOutcome::Io(e)
        }
        Err(join_err) => NativeOutcome::Io(io::Error::other(format!(
            "CopyFile2 spawn_blocking panicked: {join_err}"
        ))),
    }
}

fn wide(path: &Path) -> Vec<u16> {
    crate::win_path::wide(path)
}

/// Translate a CopyFile2 HRESULT failure into the right `io::Error`
/// variant. Phase 42 ABI-safety hardening (wave-1) carved this out:
///
/// HRESULT layout: bit 31 = severity, bits 16..28 = facility, bits
/// 0..15 = code. `io::Error::from_raw_os_error` only makes sense when
/// facility == 7 (`FACILITY_WIN32`) — that's the case we get for the
/// vast majority of CopyFile2 failures (file-not-found, access-denied,
/// disk-full, etc.). For non-Win32 facilities (RPC=4, security=9,
/// HTTP=12, etc.) the low 16 bits don't correspond to a Win32 error
/// code at all, so synthesise a descriptive `io::Error::other`
/// instead. Lifted out of the closure so the wave-2 unit test can
/// exercise both branches without driving a real CopyFile2 call.
fn copyfile2_hresult_to_io_error(hresult: i32) -> io::Error {
    let facility = (hresult >> 16) & 0x1FFF;
    if facility == 7 {
        io::Error::from_raw_os_error(hresult & 0xFFFF)
    } else {
        io::Error::other(format!(
            "CopyFile2 HRESULT 0x{hresult:08x} (facility {facility})"
        ))
    }
}

/// Phase 41 — returns true iff `src` and `dst` (or `dst`'s parent
/// directory if `dst` doesn't exist yet) live on different volumes
/// per `helpers::volume_id`. Used by the auto-engage heuristic for
/// the overlapped-pipeline path on cross-volume large copies.
///
/// Conservative: any failure to identify a volume returns `false`
/// so we don't accidentally engage the deeper-pipeline path on a
/// same-volume NVMe copy where `CopyFileExW` already wins.
fn is_cross_volume(src: &Path, dst: &Path) -> bool {
    let src_id = match crate::helpers::volume_id(src) {
        Some(id) => id,
        None => return false,
    };
    // dst probably doesn't exist yet — probe its parent.
    let dst_probe = dst.parent().unwrap_or(dst);
    let dst_id = match crate::helpers::volume_id(dst_probe) {
        Some(id) => id,
        None => return false,
    };
    src_id != dst_id
}

// ---------------------------------------------------------------------
// Helpers: SSD probe + filesystem name
// ---------------------------------------------------------------------

pub(crate) fn is_ssd(path: &Path) -> Option<bool> {
    let probe_target = if path.exists() {
        path.to_path_buf()
    } else {
        path.parent()?.to_path_buf()
    };
    let abs = std::fs::canonicalize(&probe_target).ok()?;
    let abs_str = abs.to_string_lossy().into_owned();
    let letter = abs_str
        .chars()
        .find(|c| c.is_ascii_alphabetic())
        .map(|c| c.to_ascii_uppercase())?;
    let script = format!(
        "$ErrorActionPreference='SilentlyContinue'; \
         (Get-Partition -DriveLetter '{letter}' | Get-Disk | \
          Get-PhysicalDisk | Select-Object -First 1 -ExpandProperty MediaType)"
    );
    let out = crate::hide_console(&mut std::process::Command::new(crate::system_tool(
        "powershell.exe",
    )))
    .arg("-NoProfile")
    .arg("-NonInteractive")
    .arg("-ExecutionPolicy")
    .arg("Bypass")
    .arg("-Command")
    .arg(&script)
    .output()
    .ok()?;
    if !out.status.success() {
        return None;
    }
    let token = String::from_utf8_lossy(&out.stdout)
        .trim()
        .to_ascii_lowercase();
    if token.is_empty() {
        return None;
    }
    match token.as_str() {
        "ssd" | "scm" => Some(true),
        "hdd" => Some(false),
        _ => None,
    }
}

/// What a folder's volume is: its serial number and its file system
/// (lowercase: `"ntfs"`, `"refs"`, `"exfat"`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct VolumeFacts {
    pub(crate) serial: Option<u64>,
    pub(crate) fs: Option<String>,
}

/// How long an answer about a folder's volume is kept. Long enough that
/// a tree copy asks once for each folder, short enough that a drive
/// swapped under the same letter is seen again within moments.
const VOLUME_FACTS_KEPT: std::time::Duration = std::time::Duration::from_secs(5);

/// The most folders remembered at once; past it the memory starts over.
const VOLUME_FACTS_MOST: usize = 1024;

type VolumeMemory = std::collections::HashMap<PathBuf, (Instant, VolumeFacts)>;

fn volume_memory() -> &'static std::sync::Mutex<VolumeMemory> {
    static MEMORY: std::sync::OnceLock<std::sync::Mutex<VolumeMemory>> = std::sync::OnceLock::new();
    MEMORY.get_or_init(|| std::sync::Mutex::new(VolumeMemory::new()))
}

/// Whether an answer asked at `asked` still stands at `now`.
fn still_stands(asked: Instant, now: Instant) -> bool {
    now.saturating_duration_since(asked) < VOLUME_FACTS_KEPT
}

/// The folder whose volume a path is on: the path where it is a folder,
/// else its parent (a file, or a file that is not made yet, is on its
/// folder's volume).
fn folder_of(path: &Path) -> &Path {
    #[cfg(test)]
    FOLDER_CHECKS.with(|n| n.set(n.get() + 1));
    if path.is_dir() {
        return path;
    }
    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => path,
    }
}

/// The volume a path is on, asked of the system once for each folder
/// and remembered for [`VOLUME_FACTS_KEPT`].
///
/// ⛔ This is on the hot path of every copied file. The dispatcher, the
/// topology probe and the cross-volume check each asked the system for
/// the source's and the destination's volume themselves: six
/// `GetVolumePathNameW` + `GetVolumeInformationW` pairs for one file,
/// each of them a real call into the volume (a millisecond or more on a
/// machine with a filter driver on the volume, not the microseconds the
/// old comment here promised). On a folder of small files that was most
/// of the time: the tree copy with progress off ran at a fifth of
/// `std::fs::copy` done one file at a time (measured 2026-11-16).
pub(crate) fn volume_facts(path: &Path) -> VolumeFacts {
    // From memory first, with no trip to the disk: the path itself (a
    // folder asked before) or its parent (a file in one). ⛔ Asking the
    // disk whether the path is a folder before reading the memory was
    // four trips for every copied file (measured 2026-11-21).
    if path.is_absolute() {
        let now = Instant::now();
        let memory = volume_memory().lock().unwrap_or_else(|e| e.into_inner());
        for key in [Some(path), path.parent()].into_iter().flatten() {
            if let Some((asked, facts)) = memory.get(key)
                && still_stands(*asked, now)
            {
                return facts.clone();
            }
        }
    }
    let folder = folder_of(path);
    // A relative folder means a different place when the process moves:
    // it is asked every time.
    if !folder.is_absolute() {
        return ask_volume(folder);
    }
    let now = Instant::now();
    {
        let memory = volume_memory().lock().unwrap_or_else(|e| e.into_inner());
        if let Some((asked, facts)) = memory.get(folder)
            && still_stands(*asked, now)
        {
            return facts.clone();
        }
    }
    let facts = ask_volume(folder);
    let mut memory = volume_memory().lock().unwrap_or_else(|e| e.into_inner());
    if memory.len() >= VOLUME_FACTS_MOST {
        memory.clear();
    }
    memory.insert(folder.to_path_buf(), (now, facts.clone()));
    facts
}

// How many times this thread asked the disk whether a path is a folder.
#[cfg(test)]
thread_local! {
    static FOLDER_CHECKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many times the system was asked about each folder, for the tests.
#[cfg(test)]
fn asked_of_the_system() -> &'static std::sync::Mutex<std::collections::HashMap<PathBuf, usize>> {
    static ASKED: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<PathBuf, usize>>> =
        std::sync::OnceLock::new();
    ASKED.get_or_init(Default::default)
}

// How many times this thread walked a path up to its volume root.
#[cfg(test)]
thread_local! {
    static PATH_WALKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Ask the system about a folder's volume: of the folder itself where it
/// exists, else by its path.
///
/// ⛔ Never by its path first. `GetVolumePathNameW` opens every folder up to
/// the drive's root looking for a mount point: 2.45 ms an ask on a folder
/// ten deep, against 0.064 ms for the same answer read from the folder's
/// own handle (measured 2026-12-06). With sixteen workers reaching a new
/// folder together, the walks were most of what kept a copy of small files
/// from going faster with more workers. The handle also answers for where
/// the folder's files really land when it is a junction to another drive,
/// which the walk did not.
fn ask_volume(folder: &Path) -> VolumeFacts {
    #[cfg(test)]
    {
        *asked_of_the_system()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .entry(folder.to_path_buf())
            .or_default() += 1;
    }
    ask_volume_by_handle(folder).unwrap_or_else(|| ask_volume_by_path(folder))
}

/// The serial and file system of the volume a folder is on, read from the
/// folder's own handle (`GetVolumeInformationByHandleW`). `None` when the
/// folder can't be opened (not made yet, no right to read its attributes).
fn ask_volume_by_handle(folder: &Path) -> Option<VolumeFacts> {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_FLAG_BACKUP_SEMANTICS, FILE_READ_ATTRIBUTES, FILE_SHARE_DELETE,
        FILE_SHARE_READ, FILE_SHARE_WRITE, GetVolumeInformationByHandleW, OPEN_EXISTING,
    };

    let wide = crate::win_path::wide(folder);
    // SAFETY: `wide` is NUL-terminated; the security attributes and the
    // template are documented as optional (null). Only the attributes are
    // asked for, sharing everything, so nobody else's use is blocked;
    // `FILE_FLAG_BACKUP_SEMANTICS` is what opens a folder.
    let handle = unsafe {
        CreateFileW(
            wide.as_ptr(),
            FILE_READ_ATTRIBUTES,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS,
            std::ptr::null_mut(),
        )
    };
    if handle.is_null() || handle == INVALID_HANDLE_VALUE {
        return None;
    }
    let mut serial: u32 = 0;
    let mut fs_name_buf: [u16; 64] = [0; 64];
    // SAFETY: `handle` is open until the `CloseHandle` below; `serial`
    // lives for the call; `fs_name_buf` holds every documented file-system
    // name; the unused out-parameters take NULL per the Win32 contract.
    let ok = unsafe {
        GetVolumeInformationByHandleW(
            handle,
            std::ptr::null_mut(),
            0,
            &mut serial,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            fs_name_buf.as_mut_ptr(),
            fs_name_buf.len() as u32,
        )
    };
    // SAFETY: opened above, closed once.
    unsafe { CloseHandle(handle) };
    (ok != 0).then(|| facts_from(serial, &fs_name_buf))
}

/// The facts from a volume's serial and its NUL-terminated file-system name.
fn facts_from(serial: u32, fs_name_buf: &[u16]) -> VolumeFacts {
    let len = fs_name_buf.iter().position(|&c| c == 0).unwrap_or(0);
    let fs = String::from_utf16_lossy(&fs_name_buf[..len])
        .trim()
        .to_ascii_lowercase();
    VolumeFacts {
        serial: Some(serial as u64),
        fs: if fs.is_empty() { None } else { Some(fs) },
    }
}

/// The folder's volume root (`GetVolumePathNameW`), then that volume's
/// serial and file system in one `GetVolumeInformationW`.
fn ask_volume_by_path(folder: &Path) -> VolumeFacts {
    use windows_sys::Win32::Storage::FileSystem::{GetVolumeInformationW, GetVolumePathNameW};

    #[cfg(test)]
    PATH_WALKS.with(|n| n.set(n.get() + 1));

    let wide = crate::win_path::wide(folder);

    // Step 1 — resolve any subpath to its volume root (e.g.
    // `C:\Users\miken\Desktop` → `C:\`). `GetVolumeInformationW`
    // refuses anything other than a volume root.
    let mut root_buf: [u16; 260] = [0; 260];
    // SAFETY: `wide` is NUL-terminated; `root_buf` is a fixed-size
    // buffer sized to `MAX_PATH + 1` per Win32 documented limit.
    let path_ok =
        unsafe { GetVolumePathNameW(wide.as_ptr(), root_buf.as_mut_ptr(), root_buf.len() as u32) };
    if path_ok == 0 {
        return VolumeFacts::default();
    }

    // Step 2 — the volume's serial number and the file system it
    // carries, together.
    let mut serial: u32 = 0;
    let mut fs_name_buf: [u16; 64] = [0; 64];
    // SAFETY: `root_buf` was NUL-terminated by GetVolumePathNameW;
    // `serial` lives for the call; `fs_name_buf` is sized to fit every
    // documented FS name string; the unused out-parameters take NULL
    // per the Win32 contract.
    let ok = unsafe {
        GetVolumeInformationW(
            root_buf.as_ptr(),
            std::ptr::null_mut(),
            0,
            &mut serial,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            fs_name_buf.as_mut_ptr(),
            fs_name_buf.len() as u32,
        )
    };
    if ok == 0 {
        return VolumeFacts::default();
    }
    facts_from(serial, &fs_name_buf)
}

/// Best-effort filesystem-name probe.
///
/// Returns the lowercase filesystem token (`"ntfs"`, `"refs"`, `"exfat"`,
/// `"fat32"`, etc.) or `None` if the probe fails (unknown path,
/// unmounted volume, permission denied at the volume root). Files that
/// don't yet exist (typical for the destination of an in-flight copy)
/// are answered for their folder. See [`volume_facts`].
pub(crate) fn filesystem_name(path: &Path) -> Option<String> {
    volume_facts(path).fs
}

/// The serial number of the volume a path is on, or `None` if the probe
/// fails. See [`volume_facts`].
pub(crate) fn volume_serial(path: &Path) -> Option<u64> {
    volume_facts(path).serial
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ⛔ The fault behind a folder of medium files copying four times
    /// slower with progress on: the watcher sat in its interval's
    /// "immediate" first tick, which only fires on the timer's next turn
    /// (up to a Windows timer quantum, 15.6 ms), so a copy that returned
    /// first waited that long for the watcher to hear it. Measured
    /// 2026-11-16: 870 of 1 200 files waited 7 to 11 ms each.
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn a_copy_that_returns_is_not_held_by_its_progress_watcher() {
        let (tx, mut rx) = mpsc::channel::<CopyEvent>(64);
        let reader = tokio::spawn(async move { while rx.recv().await.is_some() {} });
        const FILES: u32 = 40;
        let started = Instant::now();
        for _ in 0..FILES {
            let ctx = Arc::new(CallbackCtx {
                ctrl: CopyControl::new(),
                bytes: AtomicU64::new(0),
                cancel_flag: AtomicBool::new(false),
            });
            let watch = ProgressWatch::start(false, 1024 * 1024, &ctx, &tx).expect("watching");
            // the copy returns at once
            drop(ctx);
            watch.finish().await;
        }
        let took = started.elapsed();
        drop(tx);
        let _ = reader.await;
        assert!(
            took < std::time::Duration::from_millis(u64::from(FILES) * 2),
            "{FILES} copies that returned at once waited {took:?} for their watchers"
        );
    }

    fn asks_about(folder: &Path) -> usize {
        asked_of_the_system()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(folder)
            .copied()
            .unwrap_or(0)
    }

    /// The fault: six questions to the system for every copied file. A
    /// folder's volume is asked once, whatever is asked about in it: the
    /// folder, a file in it, a file that is not made yet (a copy's
    /// destination), its serial or its file system.
    #[test]
    fn a_folder_is_asked_about_its_volume_once() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let folder = tmp.path();
        let file = folder.join("here.bin");
        std::fs::write(&file, b"x").expect("write");
        let not_yet = folder.join("not-made-yet.bin");

        let before = asks_about(folder);
        let serial = volume_serial(folder);
        for _ in 0..50 {
            assert_eq!(volume_serial(&file), serial);
            assert_eq!(volume_serial(&not_yet), serial);
            assert_eq!(volume_serial(folder), serial);
            assert!(filesystem_name(&not_yet).is_some());
        }
        assert!(serial.is_some(), "a real folder has a volume");
        assert_eq!(asks_about(folder) - before, 1);
    }

    /// The fault behind the engine running at half the speed of a plain
    /// copy on small files (2026-11-21): every lookup asked the disk
    /// whether its path was a folder before reading the memory, four
    /// times for each copied file. A folder already asked answers for
    /// itself and its files from memory, with no trip to the disk.
    #[test]
    fn a_remembered_folder_answers_without_a_trip_to_the_disk() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let folder = tmp.path();
        let file = folder.join("here.bin");
        std::fs::write(&file, b"x").expect("write");
        let serial = volume_serial(folder);
        assert!(serial.is_some());
        let before = FOLDER_CHECKS.with(std::cell::Cell::get);
        for _ in 0..50 {
            assert_eq!(volume_serial(&file), serial);
            assert_eq!(volume_serial(folder), serial);
            assert!(filesystem_name(&folder.join("not-made-yet.bin")).is_some());
        }
        assert_eq!(FOLDER_CHECKS.with(std::cell::Cell::get) - before, 0);
    }

    #[test]
    fn a_file_is_on_its_folders_volume_and_each_folder_is_its_own_question() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let inner = tmp.path().join("inner");
        std::fs::create_dir(&inner).expect("mkdir");
        let file = inner.join("f.bin");
        std::fs::write(&file, b"x").expect("write");
        assert_eq!(folder_of(&file), inner.as_path());
        assert_eq!(folder_of(&inner), inner.as_path());
        assert_eq!(folder_of(&inner.join("nope.bin")), inner.as_path());
        // the same volume, asked for each folder on its own
        assert_eq!(volume_serial(&file), volume_serial(tmp.path()));
        assert_eq!(asks_about(&inner), 1);
    }

    #[test]
    fn an_answer_stands_for_a_few_seconds_and_no_longer() {
        let asked = Instant::now();
        assert!(still_stands(asked, asked));
        assert!(still_stands(
            asked,
            asked + std::time::Duration::from_secs(4)
        ));
        assert!(!still_stands(asked, asked + VOLUME_FACTS_KEPT));
        assert!(!still_stands(
            asked,
            asked + std::time::Duration::from_secs(60)
        ));
    }

    /// ⛔ The fault behind more workers copying slower (2026-12-06): a
    /// folder's volume was asked by walking its path (`GetVolumePathNameW`
    /// opens every folder up to the drive's root: 2.45 ms an ask on a deep
    /// folder, against 0.064 ms read from the folder's own handle), and
    /// every worker that reached a new folder at the same moment asked it.
    /// A folder that exists is asked through its own handle, with no walk,
    /// and the answer is the walk's.
    #[test]
    fn a_folder_that_exists_is_asked_through_its_own_handle_not_its_path() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let deep = tmp.path().join("a").join("b").join("c").join("d");
        std::fs::create_dir_all(&deep).expect("mkdir");
        let walks = PATH_WALKS.with(std::cell::Cell::get);
        let facts = ask_volume(&deep);
        assert_eq!(
            PATH_WALKS.with(std::cell::Cell::get) - walks,
            0,
            "a folder that exists is not walked up to its root"
        );
        assert!(facts.serial.is_some() && facts.fs.is_some(), "{facts:?}");
        assert_eq!(
            facts,
            ask_volume_by_path(&deep),
            "the same answer as the walk"
        );
    }

    /// A folder not made yet has no handle to ask: it is answered by its
    /// path, as before (a copy's destination folder can be asked about
    /// before the copy makes it).
    #[test]
    fn a_folder_not_made_yet_is_still_answered_by_its_path() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let not_yet = tmp.path().join("not-made-yet");
        assert_eq!(ask_volume(&not_yet), ask_volume_by_path(tmp.path()));
        assert!(ask_volume(&not_yet).serial.is_some());
    }

    #[test]
    fn a_path_on_no_volume_has_no_facts() {
        let facts = volume_facts(Path::new("\\\\?\\Z:\\does\\not\\exist"));
        assert_eq!(facts, VolumeFacts::default());
    }

    use crate::topology::{BusType, MediaClass, VolumeTopology};

    fn topo(bus: BusType) -> VolumeTopology {
        VolumeTopology {
            bus_type: bus,
            media_class: MediaClass::Ssd,
            bytes_per_physical_sector: 4096,
        }
    }

    // Phase 13c — `Auto` must engage parallel chunks ONLY on multi-queue
    // topologies, never on a single SSD / NVMe / SATA / USB spindle
    // (where it regresses −25%/−76%).
    #[test]
    fn auto_parallel_chunks_off_for_single_spindle_classes() {
        let big = crate::native::parallel::MIN_FILE_FOR_PARALLEL;
        for bus in [BusType::Nvme, BusType::Sata, BusType::Usb, BusType::Other] {
            assert_eq!(
                auto_parallel_chunks(big, &topo(bus)),
                None,
                "single-spindle {bus:?} must NOT auto-engage parallel chunks"
            );
        }
    }

    #[test]
    fn auto_parallel_chunks_on_for_array_and_network_classes() {
        let big = crate::native::parallel::MIN_FILE_FOR_PARALLEL;
        for bus in [
            BusType::Raid,
            BusType::Smb,
            BusType::Iscsi,
            BusType::FileBackedVirtual,
        ] {
            assert_eq!(
                auto_parallel_chunks(big, &topo(bus)),
                Some(crate::native::parallel::DEFAULT_NUM_CHUNKS),
                "{bus:?} should auto-engage parallel chunks"
            );
        }
    }

    #[test]
    fn auto_parallel_chunks_respects_the_1gib_floor() {
        // Below the 1 GiB floor, even a parallel-friendly array stays off.
        let small = crate::native::parallel::MIN_FILE_FOR_PARALLEL - 1;
        assert_eq!(auto_parallel_chunks(small, &topo(BusType::Raid)), None);
    }

    #[test]
    fn auto_parallel_chunks_off_for_unknown_or_probe_failure_topology() {
        // A failed/unrecognized topology probe falls back to
        // `conservative_default()` (BusType::Other). Auto must NOT engage
        // parallel chunks there: an undetectable disk (no RAID, no known
        // type) safely uses the default single-stream path.
        let big = crate::native::parallel::MIN_FILE_FOR_PARALLEL;
        assert_eq!(
            auto_parallel_chunks(
                big,
                &crate::topology::VolumeTopology::conservative_default()
            ),
            None,
            "unknown / probe-failure topology must fall back to the default"
        );
    }

    #[test]
    fn wide_terminates_with_nul() {
        let w = wide(Path::new("C:/foo"));
        assert!(w.last().copied() == Some(0));
        // Make sure the prefix decodes back.
        let body = &w[..w.len() - 1];
        let s = String::from_utf16(body).unwrap();
        assert_eq!(s, "C:/foo");
    }

    /// Phase 43 — `filesystem_name` should resolve C:\ to a known FS
    /// without spawning a subprocess. The exact value depends on the
    /// CI rig (NTFS / ReFS / Dev Drive), so we just assert it's one of
    /// the documented Windows tokens. Negative test below covers the
    /// failure mode.
    #[test]
    fn filesystem_name_returns_known_token_for_c_drive() {
        let fs = filesystem_name(Path::new("C:\\"));
        if let Some(name) = fs {
            assert!(
                matches!(name.as_str(), "ntfs" | "refs" | "exfat" | "fat32" | "fat"),
                "C:\\ filesystem token `{name}` is not in the documented Windows set"
            );
        }
        // None is acceptable on unusual rigs (e.g. CI containers
        // without a mounted C: volume root).
    }

    /// Phase 43 — bogus path must return `None` rather than panicking
    /// or shelling out. `\\?\Z:\\does\\not\\exist` resolves to a non-
    /// existent volume root; the Win32 probe fails cleanly.
    #[test]
    fn filesystem_name_returns_none_on_unmounted_volume() {
        let fs = filesystem_name(Path::new("\\\\?\\Z:\\does\\not\\exist"));
        assert!(
            fs.is_none(),
            "filesystem_name on unmounted Z: should be None, got {fs:?}"
        );
    }

    /// The NO_BUFFERING threshold must default to at least 16 GiB so
    /// files in the 1–16 GiB band stay buffered (matching cmd /
    /// RoboCopy / Explorer semantics). The exact value is
    /// `max(free_phys_ram, 16 GiB)`, so on a RAM-rich host it can be
    /// higher; we assert the floor. Applies to every bus type — the
    /// Phase 46 NVMe-specific 1 GiB floor was reverted after a
    /// head-to-head bench showed `CopyFileExW` buffered beats
    /// NO_BUFFERING by ~3× on same-volume NVMe at 256 MiB.
    #[test]
    fn no_buffering_threshold_floor_is_16_gib() {
        let topo = crate::topology::VolumeTopology::conservative_default();
        let threshold = no_buffering_threshold(&topo);
        assert!(
            threshold >= 16 * 1024 * 1024 * 1024,
            "Phase 43 floor regressed: threshold={threshold}, expected >= 16 GiB"
        );
    }

    #[test]
    fn no_buffering_threshold_nvme_uses_phase43_floor() {
        let topo = crate::topology::VolumeTopology {
            bus_type: crate::topology::BusType::Nvme,
            media_class: crate::topology::MediaClass::Ssd,
            bytes_per_physical_sector: 4096,
        };
        let threshold = no_buffering_threshold(&topo);
        assert!(
            threshold >= 16 * 1024 * 1024 * 1024,
            "NVMe should use the same Phase 43 floor as other bus types: threshold={threshold}"
        );
    }

    /// Phase 42 wave-2 — a CopyFile2 HRESULT with facility ==
    /// FACILITY_WIN32 (7) maps to `io::Error::from_raw_os_error`,
    /// preserving the real Win32 error code so call sites can match
    /// `e.raw_os_error() == Some(ERROR_REQUEST_ABORTED)` and the
    /// like.
    #[test]
    fn copyfile2_hresult_facility_win32_uses_from_raw_os_error() {
        // 0x80070005 = severity-failure | facility 7 | code 5
        // (ERROR_ACCESS_DENIED).
        let hresult: i32 = 0x80070005u32 as i32;
        let err = copyfile2_hresult_to_io_error(hresult);
        assert_eq!(
            err.raw_os_error(),
            Some(5),
            "FACILITY_WIN32 HRESULT must round-trip to its Win32 error code"
        );
    }

    /// Phase 42 wave-2 — the wave-1 fix's payoff: HRESULTs in a
    /// non-Win32 facility (FACILITY_RPC=4, FACILITY_SECURITY=9,
    /// FACILITY_HTTP=12, …) must NOT pass through
    /// `from_raw_os_error`. Their low 16 bits aren't a Win32 errno;
    /// translating them as such would produce nonsense
    /// `io::ErrorKind` mappings. The fix returns
    /// `io::Error::other(...)` carrying the full HRESULT in the
    /// message so log readers / SIEMs still see the original value.
    #[test]
    fn copyfile2_hresult_facility_rpc_uses_io_error_other() {
        // 0x80040005 = severity-failure | facility 4 (FACILITY_RPC)
        // | code 5. The low 16 bits look like ERROR_ACCESS_DENIED
        // but they're really an RPC failure code; mapping via
        // from_raw_os_error would mislabel the error.
        let hresult: i32 = 0x80040005u32 as i32;
        let err = copyfile2_hresult_to_io_error(hresult);
        assert_eq!(
            err.raw_os_error(),
            None,
            "non-Win32 facility must NOT be wrapped via from_raw_os_error \
             (otherwise the Win32-error mapping would mislabel it)"
        );
        // io::Error::other lands in ErrorKind::Other on every Rust
        // version; the message must carry the raw HRESULT so
        // operators can decode it manually.
        assert_eq!(err.kind(), io::ErrorKind::Other);
        let rendered = format!("{err}");
        assert!(
            rendered.contains("0x80040005"),
            "error message must include the original HRESULT for ops triage: {rendered}"
        );
        assert!(
            rendered.contains("facility 4"),
            "error message must include the parsed facility number: {rendered}"
        );
    }

    /// Phase 42 wave-2 — additional non-Win32 facilities to lock
    /// in the boundary (FACILITY_SECURITY=9, FACILITY_HTTP=12). All
    /// should fall through to the io::Error::other branch.
    #[test]
    fn copyfile2_hresult_other_non_win32_facilities_use_io_error_other() {
        for (hresult, facility) in [
            (0x80090001u32 as i32, 9),  // FACILITY_SECURITY
            (0x800C0001u32 as i32, 12), // FACILITY_HTTP (Windows decimal 12 = 0xC)
        ] {
            let err = copyfile2_hresult_to_io_error(hresult);
            assert_eq!(
                err.raw_os_error(),
                None,
                "facility {facility}: must not pass through from_raw_os_error"
            );
            let rendered = format!("{err}");
            assert!(
                rendered.contains(&format!("facility {facility}")),
                "facility {facility}: rendering missing facility tag: {rendered}"
            );
        }
    }
}
