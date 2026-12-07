//! Job runner — drives the copy / move engine for a single queued
//! job, forwards per-file + tree progress into the Tauri event bus,
//! and maintains the queue's lifecycle state so the UI can read it
//! back via `list_jobs`.
//!
//! One task per job, spawned by the invoking Tauri command. The task
//! owns the destination `mpsc::Sender<CopyEvent>` that the engine
//! emits on; a sibling task drains the receiver and forwards.
//!
//! Progress events are throttled by the engine itself (16 KiB / 50 ms,
//! per `PROGRESS_MIN_*` in `freally-core::engine`). Each progress
//! tick here also synthesises a `globals-tick` event so the header
//! strip and footer can bind to aggregate counters without holding
//! their own state machine.

use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use freally_core::{
    CollisionPolicy, CopyControl, CopyError, CopyErrorKind, CopyEvent, CopyOptions, ErrorPolicy,
    FilterSet, Job, JobId, JobKind, JobState, MoveOptions, Queue, TreeOptions, copy_file_resolving,
    copy_tree, move_file, move_tree,
};
use freally_history::{ItemRow, JobRowId, JobSummary};
use tauri::{AppHandle, Emitter};
use tokio::sync::mpsc;

use crate::ipc::{
    CollisionPromptDto, EVENT_COLLISION_RAISED, EVENT_ERROR_RAISED, EVENT_GLOBALS_TICK,
    EVENT_JOB_ADDED, EVENT_JOB_CANCELLED, EVENT_JOB_COMPLETED, EVENT_JOB_FAILED, EVENT_JOB_PAUSED,
    EVENT_JOB_PROGRESS, EVENT_JOB_RESUMED, EVENT_JOB_STARTED, EVENT_META_TRANSLATED_TO_APPLEDOUBLE,
    EVENT_SNAPSHOT_CREATED, EVENT_SPARSENESS_NOT_SUPPORTED, ErrorPromptDto, GlobalsDto, JobDto,
    JobFailedDto, JobIdDto, JobProgressDto, MetaTranslatedToAppleDoubleDto, SnapshotCreatedDto,
    SparsenessNotSupportedDto,
};
use crate::keep_awake::KeepAwakeGuard;
use crate::state::AppState;

/// How big is the per-job mpsc channel between engine and runner.
/// 512 is comfortable headroom for the 50-ms throttle in the copy
/// engine; a slow event drain won't back-pressure the copy loop into
/// stalling I/O.
const EVENT_CHANNEL: usize = 512;

/// Arguments for a single runner task. Grouped into a struct so
/// the command layer can hand the runner everything it needs
/// without tripping clippy's `too_many_arguments`, and so future
/// optional knobs (`CollisionPolicy`, `TreeOptions.concurrency`)
/// can slot in without reshaping every call site.
pub(crate) struct RunJob {
    pub app: AppHandle,
    pub state: AppState,
    /// Phase 45.7 — the queue this job lives in. Owned by either
    /// `state.queue` (the legacy default) or one of the registry
    /// queues in `state.queues`. All state-mutating calls
    /// (`start`, `set_progress`, `mark_completed`, `mark_failed`,
    /// `get`) flow through this handle so registry-routed jobs
    /// land in their own queue's lifecycle, and `JobDto`
    /// emissions stamp the right `queueId` for the
    /// `JobListTabs` filter.
    pub queue: Queue,
    pub id: JobId,
    pub kind: JobKind,
    pub src: PathBuf,
    pub dst: Option<PathBuf>,
    pub ctrl: CopyControl,
    pub verifier: Option<freally_core::Verifier>,
    pub copy_opts: CopyOptions,
    /// Phase 8 — tree-level collision policy. Defaults to `Skip`
    /// at the engine level; the command layer upgrades to `Prompt`
    /// when the user leaves the setting on "Ask".
    pub collision_policy: CollisionPolicy,
    /// Phase 8 — how to respond to per-file failures inside a tree
    /// copy. Defaults to `Abort` (pre-8 behaviour); the command
    /// layer flips to `Ask` so the frontend can surface prompts.
    pub error_policy: ErrorPolicy,
    /// Phase 13c — maximum concurrent file copies inside a tree.
    /// Resolved at enqueue time from `Settings.transfer.concurrency`
    /// plus `freally_platform::recommend_concurrency` for the
    /// `Auto` case. `None` falls back to the engine's built-in
    /// default (4) so tests that construct `RunJob` by hand still work.
    pub tree_concurrency: Option<usize>,
    /// Phase 14a — enumeration-time filters built from
    /// `Settings.filters`. `None` or an empty `FilterSet` leaves the
    /// pre-14a behaviour unchanged (every discovered entry enters
    /// the plan).
    pub filters: Option<FilterSet>,
    /// A job of several items (a paste or a drop of many): each copied or
    /// moved into `dst` under its own name, all as ONE job: one progress,
    /// one history row, one count (owner, 2026-12-02). `src` is then only
    /// the folder they came from, shown, never copied. Empty for a job of
    /// one item, `src` itself.
    pub items: Vec<PathBuf>,
}

/// Entry point for a newly-enqueued job. Caller has already added
/// the job to the queue and emitted `job-added`; this task drives
/// the engine and cleans up.
/// Counts one runner in [`AppState::live_runners`] until it's dropped,
/// so an exit can wait for its last journal and history writes (Gemini's
/// review, B-76).
pub(crate) struct LiveRunner(std::sync::Arc<std::sync::atomic::AtomicUsize>);

impl LiveRunner {
    pub(crate) fn enter(live: &std::sync::Arc<std::sync::atomic::AtomicUsize>) -> Self {
        live.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Self(live.clone())
    }
}

impl Drop for LiveRunner {
    fn drop(&mut self) {
        self.0.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
    }
}

/// The journal's own file: the portable root's when portable, else the OS
/// data folder's (as `lib.rs` opens it).
fn journal_file() -> Option<PathBuf> {
    match freally_settings::portable::portable_root() {
        Some(root) => Some(root.join("freally-journal.redb")),
        None => freally_journal::default_journal_path().ok(),
    }
}

/// The volume a path is on, asked of the nearest folder that exists (a
/// copy's destination may not exist yet).
fn volume_of(path: &Path) -> Option<u64> {
    path.ancestors()
        .find(|p| p.exists())
        .and_then(freally_platform::volume_id)
}

/// Whether a job may keep a resume journal: only when its destination's
/// drive is known and is not the journal's own. A drive that can't be asked
/// counts as the same one (the owner's choice, 2026-12-05; see `run_job`).
pub(crate) fn journal_allowed(
    journal_volume: Option<u64>,
    destination_volume: Option<u64>,
) -> bool {
    matches!((journal_volume, destination_volume), (Some(j), Some(d)) if j != d)
}

fn journal_allowed_for(dst: Option<&Path>) -> bool {
    let Some(dst) = dst else {
        return false;
    };
    journal_allowed(
        journal_file().as_deref().and_then(volume_of),
        volume_of(dst),
    )
}

pub(crate) async fn run_job(job: RunJob) {
    let _live = LiveRunner::enter(&job.state.live_runners);
    let RunJob {
        app,
        state,
        queue,
        id,
        kind,
        src,
        dst,
        ctrl,
        verifier,
        copy_opts,
        collision_policy,
        error_policy,
        tree_concurrency,
        filters,
        items,
    } = job;
    tracing::info!(
        id = id.as_u64(),
        queue_id = queue.id().as_u64(),
        ?kind,
        src = %src.display(),
        dst = ?dst.as_ref().map(|p| p.display().to_string()),
        "run_job starting",
    );
    // One job at a time (Settings ▸ General ▸ Jobs at once): wait, queued,
    // for this job's turn. Cancelled while waiting: it never starts (the
    // queue has already marked it and told the window).
    let gate = std::sync::Arc::clone(&state.job_gate);
    let limit_state = state.clone();
    let wait_ctrl = ctrl.clone();
    let Some(_slot) = gate
        .wait(
            id.as_u64(),
            move || usize::from(limit_state.settings_snapshot().general.jobs_at_once),
            move || wait_ctrl.is_cancelled(),
        )
        .await
    else {
        forget_job(&state, id);
        emit_globals(&app, &state);
        return;
    };
    queue.start(id);
    let _ = app.emit(EVENT_JOB_STARTED, JobIdDto { id: id.as_u64() });
    // Paused while it waited its turn: it starts paused, as it was left
    // (the engine below waits on the same pause).
    if ctrl.is_paused() {
        queue.pause_job(id);
        let _ = app.emit(EVENT_JOB_PAUSED, JobIdDto { id: id.as_u64() });
    }
    emit_globals(&app, &state);

    // A job that cannot start at all fails here, before the history, journal
    // and audit rows below: a copy or move with no destination failed only
    // after them and left them "running" for good, a phantom resume at every
    // launch (Gemini's review, B-26).
    if let Err(message) = preflight(kind, dst.as_deref()) {
        finish_fail(
            &app,
            &state,
            &queue,
            id,
            CopyError {
                kind: CopyErrorKind::IoOther,
                src: src.clone(),
                dst: PathBuf::new(),
                raw_os_error: None,
                message,
            },
        )
        .await;
        forget_job(&state, id);
        return;
    }

    // FFM-M05 — inhibit sleep for the lifetime of this job when the
    // setting is on. The guard disarms on every exit path (success,
    // failure, early return, panic-unwind), so the OS wake-lock is
    // released the moment the last running job ends.
    let _keep_awake = state
        .settings_snapshot()
        .power
        .keep_awake_during_jobs
        .then(|| KeepAwakeGuard::arm(state.job_keep_awake.clone()));
    // 17.5ak — at full speed while the job runs: Windows throttles a
    // process whose window isn't in front (every copy taken from Explorer),
    // which cost 19 % on small files (2026-12-06). The last job's end gives
    // the choice back to Windows.
    let _full_speed = freally_platform::full_speed();

    // Phase 35 — build the crypt transform hook HERE, before any of the
    // audit / history / journal side effects below.
    //
    // `build_encryption_policy` is fail-closed by design: an `Err` means
    // the user asked for encryption and we cannot honour it (recipients
    // file moved, unreadable, empty, or one typo'd `age1…` line).
    // Continuing would copy the job to the destination in cleartext
    // while Settings still reads "encrypting", so the job has to fail —
    // but failing *after* `begin_job` / `record_history_start` would
    // strand a journal row in `Running` (offering a phantom resume at
    // every launch, forever) and a history row at `status = "running"`
    // with nothing to sweep it. Deciding before those run keeps the
    // failure clean.
    let crypt_hook = {
        let snap = state.settings_snapshot();
        match crate::crypt_commands::build_hook(&snap.crypt) {
            Ok(hook) => hook,
            Err(e) => {
                tracing::error!(
                    error = %e,
                    "crypt hook build failed; refusing to start the job rather than \
                     copying in cleartext",
                );
                finish_fail(
                    &app,
                    &state,
                    &queue,
                    id,
                    CopyError {
                        kind: CopyErrorKind::IoOther,
                        src: src.clone(),
                        dst: dst.clone().unwrap_or_default(),
                        raw_os_error: None,
                        message: e,
                    },
                )
                .await;
                forget_job(&state, id);
                return;
            }
        }
    };

    // Phase 34 — fire a `JobStarted` audit record on the active
    // sink. No-op when audit is disabled.
    let job_started_at = std::time::Instant::now();
    let audit_job_id = format!("job-{}", id.as_u64());
    let kind_wire_audit = match kind {
        JobKind::Copy => "copy",
        JobKind::Move => "move",
        JobKind::Delete => "delete",
        JobKind::SecureDelete => "secure-delete",
        JobKind::Verify => "verify",
    };
    crate::audit_commands::record_job_started(
        &state.audit,
        &audit_job_id,
        kind_wire_audit,
        &src,
        dst.as_deref(),
    );

    // Phase 9 — record the job-start into the SQLite history. `None`
    // return means history is disabled (in-memory AppState or disk
    // open failed at boot); the runner still works, just without
    // persistence.
    let history_row =
        record_history_start(&state, kind, &src, dst.as_deref(), &items, &verifier).await;

    let (tx, rx) = mpsc::channel::<CopyEvent>(EVENT_CHANNEL);

    let app_for_events = app.clone();
    let state_for_events = state.clone();
    let queue_for_events = queue.clone();
    // Per-job counter the forward_events task increments on every
    // `CopyEvent::FileError`. Shared via Arc so `run_job` can read
    // the final tally for `record_finish` instead of deriving it
    // from `files_total - files_done` (which mis-counts on
    // cancellation / early abort).
    let files_failed_counter = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
    let files_failed_counter_for_events = files_failed_counter.clone();
    let forwarder = tokio::spawn(forward_events(
        app_for_events,
        state_for_events,
        queue_for_events,
        id,
        rx,
        history_row,
        files_failed_counter_for_events,
        verifier.is_some(),
    ));

    let mut copy_opts_with_verify = copy_opts;
    copy_opts_with_verify.verify = verifier;

    // Phase 20 — wire a per-job journal sink onto the CopyOptions
    // so the engine checkpoints into the redb-backed journal every
    // 50 ms. The runner allocates the JobRowId once per queued job;
    // single-file copies use file_idx=0, tree copies advance through
    // a shared atomic so each per-file copy_file invocation gets a
    // monotonic index. Failure to begin the journal entry is non-
    // fatal — the copy still runs, just without resume on the next
    // launch.
    // ⛔ No resume journal for a copy onto the journal's own drive (the
    // owner's choice, 2026-12-05: "Design around now"; Apple's application
    // US 2022/0365906 resumes a copy from records stored on the
    // destination's own storage device). Such a copy, cut short, shows in
    // History as interrupted, and its re-run skips the files already whole.
    let journal_here = journal_allowed_for(dst.as_deref());
    let journal_row = state
        .journal
        .as_ref()
        .filter(|_| journal_here)
        .and_then(|j| {
            let kind_wire = match kind {
                JobKind::Copy => "copy",
                JobKind::Move => "move",
                JobKind::Delete => "delete",
                JobKind::SecureDelete => "secure-delete",
                JobKind::Verify => "verify",
            };
            let rec = freally_journal::JobRecord::new(kind_wire, src.clone(), dst.clone())
                .with_items(items.clone());
            match j.begin_job(rec) {
                Ok(row) => Some(row),
                Err(e) => {
                    tracing::warn!(error = %e, "run_job journal begin_job failed");
                    None
                }
            }
        });
    if let (Some(j), Some(row)) = (state.journal.as_ref(), journal_row) {
        copy_opts_with_verify.journal = Some(std::sync::Arc::new(
            freally_journal::FreallyJournalSink::new(j.clone(), row),
        ));
    }
    // Clone the trait-object handle so we can call the per-job
    // terminator (`finish_job_*`) after the engine returns; the
    // engine itself only ever calls per-file methods.
    let journal_sink_for_terminator = copy_opts_with_verify.journal.clone();

    // Phase 21 — attach the AppState's shared bandwidth-shaping
    // bucket. Always wired (even when the rate is unlimited) so a
    // runtime `set_rate` call from the Settings IPC handler takes
    // effect on every in-flight job without re-enqueuing. The sink
    // is cheap to clone and short-circuits when the shape's current
    // rate is `None`.
    copy_opts_with_verify.shape = Some(std::sync::Arc::new(freally_shape::FreallyShapeSink::new(
        state.shape.clone(),
    )));

    // Phase 35 — attach the crypt transform hook when Settings has
    // either encryption or compression turned on. The hook owns
    // the pipeline end-to-end (spawn_blocking + age + zstd); the
    // engine's `copy_file` short-circuits to it. Building the hook
    // once per queued job keeps the recipient-file parse + deny-
    // set construction off the hot path.
    //
    // `build_encryption_policy` is deliberately fail-closed and says
    // so: every `Err` here means the user asked for encryption and we
    // could not honour it (recipients file moved, unreadable, empty,
    // or one typo'd `age1…` line). Continuing would write the whole
    // job to the destination in cleartext while Settings still reads
    // "encrypting" — and there is no UI surface that would contradict
    // it, since `crypt_status` has no frontend caller. So fail the
    // job instead, and let the user see why.
    if let Some(hook) = crypt_hook {
        copy_opts_with_verify.transform = Some(hook);
        // Byte-exact verify cannot run against a transformed
        // destination, so strip any verifier the DTO asked for. The
        // audit + history record the transform happened via the
        // eventual `CompressionSavings` event path.
        copy_opts_with_verify.verify = None;
    }

    // Roadmap 17.5t — Settings → Forensic chain-of-custody. With "Sign
    // every new job by default" on, a copy or move records every file it
    // lands (BLAKE3 root and Bao outboard, from the bytes it reads), and
    // its manifest is written beside the destination when it succeeds
    // (below). Not under a transform: an encrypted or compressed
    // destination never hashes to its source's digests.
    let provenance = {
        let snap = state.settings_snapshot();
        match (&dst, kind) {
            (Some(dst_path), JobKind::Copy | JobKind::Move)
                if snap.provenance.enable_by_default
                    && copy_opts_with_verify.transform.is_none() =>
            {
                let src_is_dir = tokio::fs::metadata(&src).await.is_ok_and(|m| m.is_dir());
                // A portable install's key is in its vault (S-48), opened with
                // scrypt: off the async workers.
                let store = crate::provenance_commands::key_store(&state);
                let signing_key = crate::ipc_safety::off_main(move || Ok(store.load()))
                    .await
                    .unwrap_or(None);
                let sink = crate::provenance_commands::sink_for_job(
                    &snap.provenance,
                    signing_key,
                    &src,
                    dst_path,
                    src_is_dir,
                );
                Some((sink, dst_path.clone(), snap.provenance.show_after_job))
            }
            _ => None,
        }
    };
    if let Some((sink, _, _)) = provenance.as_ref() {
        copy_opts_with_verify.provenance =
            Some(freally_core::ProvenancePolicy { sink: sink.clone() });
    }

    // Phase 49b — feed the unified content-addressed Repository. Two
    // independent, default-off hooks gated by ChunkStoreSettings:
    //   * the dedup / delta-resume sink writes chunks *during* the copy so
    //     a later `snapshot_files` dedups to no-ops — only when the chunk
    //     store's master `enabled` toggle is on;
    //   * the versioning sink captures the about-to-be-overwritten
    //     destination as a `Version` snapshot before the engine truncates
    //     it (the previously-deferred Phase 42 hook), gated on
    //     `snapshot_on_overwrite`. Both share the one `Arc` opened at
    //     startup; both no-op when the startup open failed.
    {
        let cs = state.settings_snapshot().chunk_store;
        if cs.enabled
            && let Some(repo) = state.repository()
        {
            // Use the ACTIVE repository's store (Phase 49k lets the user switch
            // repositories at runtime). Pinning the startup-default
            // `state.chunk_store` here would desync after a switch: delta-resume
            // chunks would land in the OLD store while the copy/version snapshot
            // below records into the NEW one — silently breaking dedup and
            // roughly doubling on-disk size.
            copy_opts_with_verify.chunk_store = Some(std::sync::Arc::new(
                freally_chunk::FreallyChunkSink::new(repo.store_arc()),
            ));
        }
        if cs.snapshot_on_overwrite
            && let Some(repo) = state.repository()
        {
            copy_opts_with_verify.versioning.enabled = true;
            copy_opts_with_verify.versioning_sink = Some(std::sync::Arc::new(
                crate::repository_commands::RepositoryVersioningSink::new(repo),
            ));
        }
    }

    let result: Result<(), CopyError> = match (kind, dst.clone()) {
        (JobKind::Copy | JobKind::Move, None) => {
            finish_fail(
                &app,
                &state,
                &queue,
                id,
                CopyError {
                    kind: CopyErrorKind::IoOther,
                    src: src.clone(),
                    dst: PathBuf::new(),
                    raw_os_error: None,
                    message: format!("{} job has no destination", kind_to_wire(kind)),
                },
            )
            .await;
            return;
        }
        (JobKind::Copy | JobKind::Move, Some(dst_path)) if !items.is_empty() => {
            run_items(
                &state,
                kind,
                &items,
                &dst_path,
                copy_opts_with_verify,
                collision_policy,
                error_policy,
                tree_concurrency,
                filters.clone(),
                ctrl,
                tx.clone(),
            )
            .await
        }
        (JobKind::Copy | JobKind::Move, Some(dst_path)) => {
            run_one(
                &state,
                kind,
                &src,
                &dst_path,
                copy_opts_with_verify,
                collision_policy,
                error_policy,
                tree_concurrency,
                filters.clone(),
                ctrl,
                tx.clone(),
            )
            .await
        }
        // Phase 5 wires copy + move only. The enum carries the rest so
        // the queue is forward-compatible, but enqueueing these today
        // fails cleanly so the UI doesn't pretend to have started work it
        // isn't doing.
        _ => Err(CopyError {
            kind: CopyErrorKind::IoOther,
            src: src.clone(),
            dst: dst.clone().unwrap_or_default(),
            raw_os_error: None,
            message: format!("job kind `{kind:?}` is not wired into the Phase 5 runner yet"),
        }),
    };

    let engine_ms = job_started_at.elapsed().as_millis() as u64;
    drop(tx);
    let _ = forwarder.await;
    tracing::info!(
        id = id.as_u64(),
        engine_ms,
        drained_ms = job_started_at.elapsed().as_millis() as u64 - engine_ms,
        "runner: the engine returned",
    );

    // Terminal status for both the queue-level emit and the
    // history-level finish stamp.
    let terminal_status: &'static str = match &result {
        Ok(()) => {
            if queue
                .get(id)
                .map(|j| j.state == JobState::Cancelled)
                .unwrap_or(false)
            {
                "cancelled"
            } else {
                "succeeded"
            }
        }
        Err(err) if err.is_cancelled() => "cancelled",
        Err(_) => "failed",
    };

    // Phase 20 — terminal journal call. The engine's per-file
    // `finish_file` already captured each file's BLAKE3; this
    // promotes the job-level row to a terminal status so it stops
    // showing up in `unfinished()` on the next launch.
    if let Some(sink) = journal_sink_for_terminator.as_ref() {
        match terminal_status {
            "succeeded" => sink.finish_job_succeeded(),
            "cancelled" => sink.finish_job_cancelled(),
            _ => sink.finish_job_failed(),
        }
    }

    match result {
        Ok(()) => {
            // Check cancel: a cancelled job may return Ok from
            // copy_file if the cancel raced the final write.
            if terminal_status == "cancelled" {
                let _ = app.emit(EVENT_JOB_CANCELLED, JobIdDto { id: id.as_u64() });
            } else {
                queue.mark_completed(id);
                let _ = app.emit(EVENT_JOB_COMPLETED, JobIdDto { id: id.as_u64() });
            }
        }
        Err(err) => {
            if err.is_cancelled() {
                // Runner already flipped state to Cancelled via
                // `Queue::cancel_job`; just emit the UI-facing event.
                let _ = app.emit(EVENT_JOB_CANCELLED, JobIdDto { id: id.as_u64() });
            } else {
                // Single-file / early-abort failure path: the
                // engine didn't loop through forward_events long
                // enough to emit a per-file FileError or Completed,
                // so log the failure as a one-row item now. (Tree
                // paths already self-emit per-file events above.)
                if let Some(row) = history_row
                    && !err.src.as_os_str().is_empty()
                {
                    let history = state.history.clone();
                    if let Some(h) = history {
                        let item = ItemRow {
                            job_row_id: row.as_i64(),
                            src: err.src.clone(),
                            dst: err.dst.clone(),
                            size: 0,
                            status: "failed".into(),
                            hash_hex: None,
                            error_code: Some(crate::errors::kind_name(err.kind).to_string()),
                            error_msg: Some(err.message.clone()),
                            timestamp_ms: now_ms() as i64,
                        };
                        let _ = h.record_item(&item).await;
                    }
                }
                queue.mark_failed(id, err.clone());
                let _ = app.emit(
                    EVENT_JOB_FAILED,
                    JobFailedDto {
                        id: id.as_u64(),
                        message: err.message.clone(),
                    },
                );
            }
        }
    }

    // Phase 22 — drop per-job collision state (apply-all cache +
    // accumulated rules) so a later job with the same id (not
    // possible today but defensive) doesn't inherit stale choices.
    forget_job(&state, id);

    // Phase 9 — stamp the terminal status + final totals into the
    // history row.
    let snapshot_for_totals = queue.get(id);
    let total_bytes = snapshot_for_totals
        .as_ref()
        .map(|j| j.bytes_done)
        .unwrap_or(0);
    let files_ok = snapshot_for_totals
        .as_ref()
        .map(|j| j.files_done)
        .unwrap_or(0);
    // Use the per-file FileError counter we accumulated in
    // `forward_events` rather than `files_total - files_done`. The
    // subtraction was wrong on cancelled jobs and on early aborts:
    // a cancellation at 10/100 done with 0 errors would record
    // `files_failed = 90` even though the engine never reached
    // those files. The atomic is bumped on every CopyEvent::FileError;
    // the engine fires one of those per file failure.
    let mut files_failed = files_failed_counter.load(std::sync::atomic::Ordering::Relaxed);
    // Single-file failure: the engine doesn't fire FileError for the
    // top-level Failed event (that goes out as the outer Result),
    // so add 1 when the job terminated as failed and no per-file
    // failure was already recorded.
    if terminal_status == "failed" && files_failed == 0 {
        files_failed = 1;
    }
    if let Some(row) = history_row
        && let Some(history) = &state.history
    {
        let _ = history
            .record_finish(row, terminal_status, total_bytes, files_ok, files_failed)
            .await;
    }

    // Phase 34 — fire `JobCompleted` into the audit sink with the
    // terminal status + the same totals history records. The ms
    // duration is measured from the start of `run_job` so it
    // reflects wall-clock runtime including queue-to-start latency.
    crate::audit_commands::record_job_completed(
        &state.audit,
        &audit_job_id,
        terminal_status,
        files_ok,
        files_failed,
        total_bytes,
        job_started_at.elapsed().as_millis() as u64,
    );

    // Roadmap 17.5t — the job's manifest, written when it succeeded, and
    // shown when Settings → Forensic asks for it.
    if terminal_status == "succeeded"
        && let Some((sink, dst_root, show)) = provenance
        && let Some(written) =
            crate::provenance_commands::finish_job(sink, dst_root, id.as_u64()).await
        && show
    {
        let _ = app.emit(crate::provenance_commands::EVENT_MANIFEST, written);
    }

    // Phase 49b — record a `Copy` snapshot of the destination into the
    // unified timeline when the job succeeded and `snapshot_on_copy` is on.
    // The dedup / delta-resume sink already wrote the chunks during the
    // copy, so `snapshot_files` re-reads only to build the manifest —
    // chunks dedup to no-ops. Off by default precisely because of that
    // re-read pass. Best-effort in `spawn_blocking` (chunk I/O is
    // blocking); a snapshot failure never fails the already-finished job.
    if terminal_status == "succeeded"
        && matches!(kind, JobKind::Copy | JobKind::Move)
        && let Some(dst_root) = dst.clone()
        && let Some(repo) = state.repository()
        && state.settings_snapshot().chunk_store.snapshot_on_copy
    {
        let src_label = src.clone();
        let now = now_ms() as i64;
        // A job of several items wrote only its items into the folder:
        // the folder's other files are not this copy's (owner, 2026-12-02).
        let roots: Vec<PathBuf> = if items.is_empty() {
            vec![dst_root.clone()]
        } else {
            items
                .iter()
                .map(|item| crate::shell::destination_for(item, &dst_root))
                .collect()
        };
        let _ = tokio::task::spawn_blocking(move || {
            let files: Vec<PathBuf> = roots.iter().flat_map(|r| collect_dst_files(r)).collect();
            if files.is_empty() {
                return;
            }
            let keys: Vec<String> = files
                .iter()
                .map(|p| p.to_string_lossy().into_owned())
                .collect();
            let pairs: Vec<(&str, &std::path::Path)> = keys
                .iter()
                .zip(files.iter())
                .map(|(k, p)| (k.as_str(), p.as_path()))
                .collect();
            let label = format!("{} → {}", src_label.display(), dst_root.display());
            if let Err(e) =
                repo.snapshot_files(freally_chunk::SnapshotKind::Copy, &label, now, &pairs)
            {
                tracing::warn!(error = %e, "Phase 49b copy snapshot failed");
            }
        })
        .await;
    }

    emit_globals(&app, &state);
}

/// Re-emit a terminal failure with a synthesised error. Keeps the
/// "no destination" edge case one line at the call site.
/// Why a job cannot start at all: asked before anything is written for it.
fn preflight(kind: JobKind, dst: Option<&std::path::Path>) -> Result<(), String> {
    match (kind, dst) {
        (JobKind::Copy, None) => Err("copy job has no destination".to_string()),
        (JobKind::Move, None) => Err("move job has no destination".to_string()),
        _ => Ok(()),
    }
}

/// Drop the job's collision and error state (its rules, its cached
/// answers). The finish tail did; the early returns did not, and kept it.
fn forget_job(state: &AppState, id: JobId) {
    state.collisions.clear_job(id.as_u64());
    state.errors.clear_job(id.as_u64());
}

async fn finish_fail(app: &AppHandle, state: &AppState, queue: &Queue, id: JobId, err: CopyError) {
    queue.mark_failed(id, err.clone());
    let _ = app.emit(
        EVENT_JOB_FAILED,
        JobFailedDto {
            id: id.as_u64(),
            message: err.message,
        },
    );
    emit_globals(app, state);
}

/// Drain the engine's event channel and forward into Tauri events.
///
/// Each incoming `CopyEvent` updates the queue's live counters,
/// emits a typed IPC event, and — on every progress tick — fires
/// a globals summary so header + footer stay in sync.
#[allow(clippy::too_many_arguments)]
async fn forward_events(
    app: AppHandle,
    state: AppState,
    queue: Queue,
    id: JobId,
    mut rx: mpsc::Receiver<CopyEvent>,
    history_row: Option<JobRowId>,
    files_failed: std::sync::Arc<std::sync::atomic::AtomicU64>,
    verifies: bool,
) {
    let mut last_files_total: u64 = 0;
    let mut last_bytes_total: u64 = 0;
    // The copy's own bytes as the engine last said them (a single file's
    // `Progress`, a folder's `TreeProgress`): a verify pass's progress
    // counts on top of them, never in their place.
    let mut last_copy_bytes: u64 = 0;
    // Phase 16 — once the engine fires `TreeStarted`, per-file
    // `Started` events inside that tree must NOT reset the queue's
    // files-total back to 1 (which was the old single-file fallback
    // behaviour). Track whether we're inside a tree so the Started
    // branch knows to leave `last_files_total` / `last_bytes_total`
    // alone.
    let mut in_tree_mode = false;
    // Track how many files have actually started inside the tree so
    // we can show 1/103 → 2/103 → … as the engine progresses. The
    // TreeProgress event pushes the authoritative `files_done`
    // later; this is just so Started-before-first-TreeProgress
    // doesn't regress the counter.
    let mut tree_files_started: u64 = 0;
    // The shared `files_failed` atomic is bumped from the
    // `CopyEvent::FileError` branch; `run_job` reads it after the
    // engine returns to populate `record_finish`.
    // Phase 9 — per-file history bookkeeping, by file: `Started` puts a
    // file in flight, `VerifyCompleted` keeps its digest, `Completed` or
    // `FileError` takes it out for its history row. Several files are in
    // flight at once in a tree (`crate::outbox::InFlight`).
    let mut in_flight = crate::outbox::InFlight::default();

    // Phase 13d — per-file UI activity feed. Monotonic `seq` gives
    // the frontend a stable ordering key so out-of-order emissions
    // (unlikely but allowed) still render consistently. `last_emit`
    // rate-limits Progress ticks so a many-small-files tree doesn't
    // spam the event bus.
    let job_id_u64 = id.as_u64();
    let mut activity_seq: u64 = 0;
    let mut last_progress_emit = std::time::Instant::now();
    let progress_min_interval = std::time::Duration::from_millis(120);
    // FFM-M23 — stability-guard verdicts awaiting the `Completed` that
    // closes out their file, keyed by source path.
    //
    // A bare `Option` was wrong twice over. The engine emits
    // `SourceChanged` *before* `Completed` now (it used to be the other
    // way round, which meant the verdict was always read one file late),
    // but in tree mode several files are in flight at once on this one
    // channel, so an unkeyed slot could still hand file A's verdict to
    // file B. Keying on `src` makes the pairing explicit.
    let mut source_changed_by_src: std::collections::HashMap<std::path::PathBuf, String> =
        std::collections::HashMap::new();

    // What this job has to tell the window and the history is gathered
    // here and sent a few times a second, never once per file: the
    // engine waits on this channel, so every message this loop awaits
    // is time a folder of small files is not being copied.
    let mut gathered = Gathered {
        verify: verifies.then(|| VerifyState {
            tally: crate::verify_progress::VerifyTally::default(),
            since: std::time::Instant::now(),
            in_tree: false,
            queue: queue.clone(),
            floor: crate::verify_progress::Floor::default(),
        }),
        ..Gathered::default()
    };
    // Where this job's time went, said once at its end: how many events
    // the engine sent, how long they took to handle, how long the sends
    // to the window and the history took. The engine waits on this
    // channel, so a slow loop here is a slow copy.
    let mut tally = Tally::default();
    let mut send_tick = tokio::time::interval(crate::outbox::SEND_EVERY);
    send_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    loop {
        let evt = tokio::select! {
            // The tick first: it is ready ten times a second, so it
            // never starves the events, and a busy channel never
            // starves it.
            biased;
            _ = send_tick.tick() => {
                let at = std::time::Instant::now();
                gathered.send(&app, &state).await;
                tally.sent(at);
                continue;
            }
            evt = rx.recv() => match evt {
                Some(evt) => evt,
                // The engine is done: the last rows go out below.
                None => break,
            },
        };
        let at = std::time::Instant::now();
        if gathered.is_full() {
            gathered.send(&app, &state).await;
            tally.sent(at);
        }
        let handled = std::time::Instant::now();
        tally.events += 1;
        match evt {
            CopyEvent::Started {
                src,
                dst,
                total_bytes,
            } => {
                if !in_tree_mode {
                    // Real single-file job — Started is the only size
                    // signal we'll get.
                    last_bytes_total = total_bytes;
                    last_files_total = 1;
                    queue.set_progress(id, 0, total_bytes, 0, 1);
                } else {
                    // Tree job: TreeProgress is the authoritative
                    // source for the aggregate counters, so we
                    // touch only per-file bookkeeping here. A
                    // write to the queue on every Started was
                    // clobbering `bytes_done` / `files_done` back
                    // to 0, which produced the oscillating top
                    // counter the user reported.
                    tree_files_started = tree_files_started.saturating_add(1);
                }
                // Per-file activity ping: "a file just started". Fires
                // for both single-file jobs and per-file starts inside
                // a tree (the engine emits Started for each file).
                activity_seq += 1;
                gathered.activity.push(crate::ipc::FileActivityDto {
                    job_id: job_id_u64,
                    seq: activity_seq,
                    phase: "start",
                    src: src.to_string_lossy().into_owned(),
                    dst: dst.to_string_lossy().into_owned(),
                    bytes_done: 0,
                    bytes_total: total_bytes,
                    is_dir: false,
                    message: None,
                });
                last_progress_emit = std::time::Instant::now();
                in_flight.started(src, dst);
            }
            CopyEvent::TreeEnumerating {
                files_so_far,
                bytes_so_far,
            } => {
                // Streaming walk is in progress AND copies are
                // already running in parallel. Only update the
                // denominator (files_total, bytes_total) — never
                // touch the numerator, otherwise every walker tick
                // stomps the `files_done / bytes_done` the copiers
                // have already advanced. That bug showed up as a
                // top counter stuck on `0 B / 852 GiB` while the
                // Activity list showed dozens of completed rows.
                in_tree_mode = true;
                if let Some(v) = gathered.verify.as_mut() {
                    v.in_tree = true;
                }
                last_files_total = files_so_far;
                last_bytes_total = bytes_so_far;
                let (cur_bytes, cur_files) = queue
                    .get(id)
                    .map(|j| (j.bytes_done, j.files_done))
                    .unwrap_or((0, 0));
                queue.set_progress(id, cur_bytes, bytes_so_far, cur_files, files_so_far);
                gathered.progress = Some(progress_dto(
                    id,
                    cur_bytes,
                    bytes_so_far,
                    cur_files,
                    files_so_far,
                    0,
                ));
            }
            CopyEvent::TreeStarted {
                total_files,
                total_bytes,
                ..
            } => {
                in_tree_mode = true;
                if let Some(v) = gathered.verify.as_mut() {
                    v.in_tree = true;
                }
                tree_files_started = 0;
                last_files_total = total_files;
                last_bytes_total = total_bytes;
                queue.set_progress(id, 0, total_bytes, 0, total_files);
                // Fire the tree totals at the UI *immediately* so the
                // JobRow ring + bottom ProgressBar show the right
                // denominator (e.g. "0 / 103", "0 B / 4.9 GiB")
                // before the first per-file Progress event lands.
                // Without this the ring would sit at whatever the
                // initial enqueue default was (`0 / 1`) until the
                // first TreeProgress ticks in a few hundred ms later.
                gathered.progress = Some(progress_dto(id, 0, total_bytes, 0, total_files, 0));
            }
            CopyEvent::Progress {
                bytes,
                total,
                rate_bps,
            } => {
                // Phase 39 GUI fix — rate-limit BOTH the aggregate
                // emit (`EVENT_JOB_PROGRESS` + globals) and the
                // per-row activity emit. Tauri 2's `emit` JSON-
                // serialises and hops the WebView2 boundary on
                // every call, and benchmarks (Tauri discussion
                // #11915) show ~10-200 ms per emit on Windows. The
                // engine throttles per-file Progress to 50 ms, but
                // 4 parallel-chunk workers can push 80+ events/sec
                // through this branch — driving the WebView2 IPC
                // queue into seconds of backlog on a 10 GiB copy.
                // Gating to ~8 Hz (120 ms) is well above the human-
                // perception ceiling and recovers measurable
                // throughput on the GUI side.
                let throttle_now = last_progress_emit.elapsed() >= progress_min_interval;
                if !in_tree_mode {
                    // Always update the in-memory queue state so a
                    // late-attaching subscriber sees current bytes.
                    last_copy_bytes = bytes;
                    queue.set_progress(id, bytes, total, 0, 1);
                    if throttle_now {
                        gathered.progress = Some(progress_dto(id, bytes, total, 0, 1, rate_bps));
                    }
                }
                // Rate-limited per-file progress tick for the
                // activity list. The engine's per-file progress says
                // how far, not which file: it goes on a row only when
                // one file is in flight, never on whichever started last.
                if throttle_now && let Some(sole) = in_flight.sole() {
                    activity_seq += 1;
                    gathered.activity.push(crate::ipc::FileActivityDto {
                        job_id: job_id_u64,
                        seq: activity_seq,
                        phase: "progress",
                        src: sole.to_string_lossy().into_owned(),
                        dst: String::new(),
                        bytes_done: bytes,
                        bytes_total: total,
                        is_dir: false,
                        message: None,
                    });
                    last_progress_emit = std::time::Instant::now();
                }
            }
            CopyEvent::TreeProgress {
                bytes_done,
                bytes_total,
                files_done,
                files_total,
                rate_bps,
            } => {
                last_copy_bytes = bytes_done;
                queue.set_progress(id, bytes_done, bytes_total, files_done, files_total);
                gathered.progress = Some(progress_dto(
                    id,
                    bytes_done,
                    bytes_total,
                    files_done,
                    files_total,
                    rate_bps,
                ));
            }
            CopyEvent::Paused => {
                gathered.send(&app, &state).await;
                let _ = app.emit(EVENT_JOB_PAUSED, JobIdDto { id: id.as_u64() });
                emit_globals(&app, &state);
            }
            CopyEvent::Resumed => {
                gathered.send(&app, &state).await;
                let _ = app.emit(EVENT_JOB_RESUMED, JobIdDto { id: id.as_u64() });
                emit_globals(&app, &state);
            }
            CopyEvent::VerifyStarted {
                src, total_bytes, ..
            } => {
                // The verify pass counts on top of the copy, file by
                // file (`verify_progress`), never as a reset of the
                // job's bar (until 2026-11-21 it restarted at 0 %).
                if let Some(v) = gathered.verify.as_mut() {
                    v.tally.started(&src, total_bytes);
                }
            }
            CopyEvent::VerifyProgress {
                src,
                bytes,
                rate_bps,
                ..
            } => {
                if let Some(v) = gathered.verify.as_mut() {
                    v.tally.progress(&src, bytes);
                }
                let files_done = queue.get(id).map_or(0, |j| j.files_done);
                gathered.progress = Some(progress_dto(
                    id,
                    last_copy_bytes,
                    last_bytes_total,
                    files_done,
                    last_files_total,
                    rate_bps,
                ));
            }
            CopyEvent::VerifyCompleted { src, src_hex, .. } => {
                if let Some(v) = gathered.verify.as_mut() {
                    v.tally.completed(&src);
                }
                // Keep the digest on its own file, for its history row
                // and its copy certificate.
                in_flight.verified(&src, src_hex);
            }
            CopyEvent::VerifyFailed { .. } => {
                // Engine returns VerifyFailed as part of the final
                // Result. No state transition here.
            }
            CopyEvent::SourceChanged {
                src,
                detail,
                recopying,
            } => {
                // FFM-M23 — something rewrote the source while the
                // engine was reading it, so the destination is
                // internally inconsistent. Post-copy verify cannot see
                // this (it re-hashes the *current* source against the
                // bytes that landed), which is exactly why the job
                // must not report a plain green tick.
                //
                // `recopying: true` is the interim ping under the
                // `Recopy` policy — a second attempt is about to run,
                // and it emits its own final verdict. Only a
                // `recopying: false` event is terminal for the file.
                if !recopying {
                    source_changed_by_src.insert(src.clone(), detail.clone());
                }
                activity_seq += 1;
                gathered.activity.push(crate::ipc::FileActivityDto {
                    job_id: job_id_u64,
                    seq: activity_seq,
                    phase: "source-changed",
                    src: src.to_string_lossy().into_owned(),
                    dst: String::new(),
                    bytes_done: 0,
                    bytes_total: 0,
                    is_dir: false,
                    message: Some(detail),
                });
            }
            CopyEvent::Completed {
                src: completed_src,
                bytes,
                ..
            } => {
                // In tree mode, per-file Completed events fire as
                // each file finishes — but TreeProgress (fired by
                // the tree engine right after) is the authoritative
                // update for files_done / files_total. Writing the
                // max-of-everything here was jamming files_done all
                // the way to the current discovered total, which
                // TreeProgress then "corrected" back on the next
                // tick → the oscillating counter. Only touch the
                // queue in single-file mode.
                if !in_tree_mode {
                    queue.set_progress(
                        id,
                        bytes,
                        last_bytes_total.max(bytes),
                        last_files_total.max(1),
                        last_files_total.max(1),
                    );
                }
                // FFM-M23 — take the stability verdict for this file,
                // if the guard raised one. A torn file is "done" in
                // the sense that the bytes landed, but it is not a
                // faithful copy, so it must not be indistinguishable
                // from a good one in history or in the activity list.
                // Key on the file that actually completed. Using
                // `last_activity_src` (the most recent `Started`)
                // mis-attributed the verdict under tree concurrency:
                // file A could be flagged torn, file B start, then A
                // complete — and the lookup would miss, writing A to
                // history as a faithful `ok` copy while leaving its
                // verdict in the map to be blamed on a later file.
                let torn = source_changed_by_src.remove(&completed_src);
                // Per-file "done" ping — flip the row's icon to a
                // checkmark on the frontend side.
                activity_seq += 1;
                gathered.activity.push(crate::ipc::FileActivityDto {
                    job_id: job_id_u64,
                    seq: activity_seq,
                    phase: if torn.is_some() {
                        "source-changed"
                    } else {
                        "done"
                    },
                    src: completed_src.to_string_lossy().into_owned(),
                    dst: String::new(),
                    bytes_done: bytes,
                    bytes_total: bytes,
                    is_dir: false,
                    message: None,
                });
                // Phase 9 — persist the item row. Only if history
                // is active and we saw this file's `Started`.
                let finished = in_flight.finished(&completed_src);
                if let (Some(row), Some(item)) = (history_row, finished.clone())
                    && state.history.is_some()
                {
                    // Phase 34 — record FileCopied in the audit sink
                    // before handing ownership of `item` to the
                    // history row. Hash is whatever Verify emitted;
                    // empty when `verify = None` was configured.
                    let audit_job_id_local = format!("job-{job_id_u64}");
                    crate::audit_commands::record_file_copied(
                        &state.audit,
                        &audit_job_id_local,
                        &completed_src,
                        &item.dst,
                        item.hash_hex.as_deref(),
                        bytes,
                    );
                    let entry = ItemRow {
                        job_row_id: row.as_i64(),
                        src: completed_src,
                        dst: item.dst,
                        size: bytes,
                        // FFM-M23 — a torn copy gets its own status so
                        // the history row, the failed-item ledger and
                        // the certificate export can all tell it apart
                        // from a clean `ok`.
                        status: if torn.is_some() {
                            "source-changed".into()
                        } else {
                            "ok".into()
                        },
                        hash_hex: item.hash_hex,
                        error_code: torn.as_ref().map(|_| "source-changed".to_string()),
                        error_msg: torn,
                        timestamp_ms: now_ms() as i64,
                    };
                    gathered.items.push(entry);
                } else {
                    // Without history the audit still wants its
                    // file-copied record, with the file that finished.
                    let audit_job_id_local = format!("job-{job_id_u64}");
                    crate::audit_commands::record_file_copied(
                        &state.audit,
                        &audit_job_id_local,
                        &completed_src,
                        finished
                            .as_ref()
                            .map_or(std::path::Path::new(""), |f| f.dst.as_path()),
                        finished.as_ref().and_then(|f| f.hash_hex.as_deref()),
                        bytes,
                    );
                }
            }
            CopyEvent::TreeCompleted { bytes, files, .. } => {
                queue.set_progress(id, bytes, bytes, files, files);
                if gathered.verify.is_some() {
                    queue.set_verified(id, bytes, bytes);
                }
            }
            CopyEvent::Failed { .. } => {
                // Terminal per-file / per-tree failure — handled after
                // the engine returns from the top-level copy_* call.
            }
            CopyEvent::FileError { err } => {
                // Per-file failure absorbed by the engine's error
                // policy (Skip / exhausted RetryN). Log it and keep
                // going; the tree continues.
                files_failed.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                state.errors.log_auto(id.as_u64(), &err);
                // Flip the row to an error icon in the live list.
                activity_seq += 1;
                gathered.activity.push(crate::ipc::FileActivityDto {
                    job_id: job_id_u64,
                    seq: activity_seq,
                    phase: "error",
                    src: err.src.to_string_lossy().into_owned(),
                    dst: err.dst.to_string_lossy().into_owned(),
                    bytes_done: 0,
                    bytes_total: 0,
                    is_dir: false,
                    message: Some(err.message.clone()),
                });
                // Phase 9 — also record the item in history.
                let kind_str = crate::errors::kind_name(err.kind);
                // Phase 34 — mirror the item failure into the audit
                // sink; active-only when the feature is enabled.
                let audit_job_id_local = format!("job-{job_id_u64}");
                crate::audit_commands::record_file_failed(
                    &state.audit,
                    &audit_job_id_local,
                    &err.src,
                    kind_str,
                    &err.message,
                );
                if let Some(row) = history_row
                    && state.history.is_some()
                {
                    let entry = ItemRow {
                        job_row_id: row.as_i64(),
                        src: err.src.clone(),
                        dst: err.dst.clone(),
                        size: 0,
                        status: "failed".into(),
                        hash_hex: None,
                        error_code: Some(kind_str.to_string()),
                        error_msg: Some(err.message.clone()),
                        timestamp_ms: now_ms() as i64,
                    };
                    gathered.items.push(entry);
                }
                // The failed file is no longer in flight; the others are.
                in_flight.finished(&err.src);
            }
            CopyEvent::Collision(mut coll) => {
                let job_id = id.as_u64();
                // Honour a prior "Apply to all" decision without
                // bothering the user again.
                if let Some(cached) = state.collisions.cached_resolution(job_id) {
                    coll.resolve(cached);
                    continue;
                }
                // Phase 22 — consult the job's accumulated conflict
                // rules (seeded from the active ConflictProfile,
                // appended to by "Apply to all of this extension"
                // bulk actions). First match wins; fallback applies
                // if nothing matched.
                let src_path = coll.src.clone();
                let dst_path = coll.dst.clone();
                let (src_size, src_modified_ms) = peek_meta(&src_path).await;
                let (dst_size, dst_modified_ms) = peek_meta(&dst_path).await;
                // A "keep both" rule looks for a free name, up to 10,000
                // stats: on the blocking pool, not this async worker
                // (Gemini's review, O-21).
                if let Some((rule_res, matched_pattern)) =
                    state.collisions.consult_rules(job_id, &src_path, None)
                    && let Some(resolved) = {
                        let dst = dst_path.clone();
                        tokio::task::spawn_blocking(move || {
                            crate::collisions::apply_rule_resolution(
                                rule_res,
                                src_size,
                                dst_size,
                                src_modified_ms.map(|m| m as i64),
                                dst_modified_ms.map(|m| m as i64),
                                &dst,
                            )
                        })
                        .await
                        .ok()
                        .flatten()
                    }
                {
                    let engine_wire = crate::collisions::resolution_name(&resolved);
                    // Phase 34 — audit the rule-auto-resolved
                    // decision. Interactive-resolve audits live
                    // in `commands::resolve_collision` so the
                    // user-facing picker records with the
                    // right attribution.
                    let audit_job_id_local = format!("job-{job_id}");
                    crate::audit_commands::record_collision_resolved(
                        &state.audit,
                        &audit_job_id_local,
                        &src_path,
                        &dst_path,
                        engine_wire,
                    );
                    let _ = app.emit(
                        crate::ipc::EVENT_COLLISION_AUTO_RESOLVED,
                        crate::ipc::CollisionAutoResolvedDto {
                            job_id,
                            src: src_path.to_string_lossy().into_owned(),
                            dst: dst_path.to_string_lossy().into_owned(),
                            resolution: engine_wire,
                            rule_resolution: rule_res.as_str(),
                            matched_rule_pattern: matched_pattern,
                        },
                    );
                    coll.resolve(resolved);
                    continue;
                }
                // KeepBoth with a 10 000-name search miss — fall
                // through to the interactive prompt below.
                // Extract the oneshot before we reach for the paths
                // (taking moves the Sender out of the Option).
                let Some(tx) = coll.resolver.take() else {
                    // Cloned placeholder from a broadcast subscriber —
                    // nothing to drive here.
                    continue;
                };
                let new_id =
                    state
                        .collisions
                        .register(job_id, src_path.clone(), dst_path.clone(), tx);
                // The prompt opens over a list that is up to date.
                gathered.send(&app, &state).await;
                let _ = app.emit(
                    EVENT_COLLISION_RAISED,
                    CollisionPromptDto {
                        id: new_id,
                        job_id,
                        src: src_path.to_string_lossy().into_owned(),
                        dst: dst_path.to_string_lossy().into_owned(),
                        src_size,
                        src_modified_ms,
                        dst_size,
                        dst_modified_ms,
                    },
                );
            }
            CopyEvent::ErrorPrompt(mut prompt) => {
                let job_id = id.as_u64();
                // Honour an earlier "Skip all of this kind" decision.
                if let Some(cached) = state.errors.cached_action_for(job_id, &prompt.err) {
                    prompt.resolve(cached);
                    continue;
                }
                let Some(tx) = prompt.resolver.take() else {
                    continue;
                };
                let err = prompt.err.clone();
                let new_id = state.errors.register(job_id, err.clone(), tx);
                // The prompt opens over a list that is up to date.
                gathered.send(&app, &state).await;
                let _ = app.emit(
                    EVENT_ERROR_RAISED,
                    ErrorPromptDto {
                        id: new_id,
                        job_id,
                        src: err.src.to_string_lossy().into_owned(),
                        dst: err.dst.to_string_lossy().into_owned(),
                        kind: crate::errors::kind_name(err.kind),
                        localized_key: err.localized_key(),
                        message: err.message.clone(),
                        raw_os_error: err.raw_os_error,
                        created_at_ms: now_ms(),
                    },
                );
            }
            CopyEvent::SnapshotCreated {
                kind,
                original,
                snap_mount,
            } => {
                let _ = app.emit(
                    EVENT_SNAPSHOT_CREATED,
                    SnapshotCreatedDto {
                        job_id: id.as_u64(),
                        kind,
                        original: original.to_string_lossy().into_owned(),
                        snap_mount: snap_mount.to_string_lossy().into_owned(),
                    },
                );
            }
            CopyEvent::SparsenessNotSupported { dst_fs } => {
                let _ = app.emit(
                    EVENT_SPARSENESS_NOT_SUPPORTED,
                    SparsenessNotSupportedDto {
                        job_id: id.as_u64(),
                        dst_fs: dst_fs.to_string(),
                    },
                );
            }
            CopyEvent::SourceFoldersKept { root, folders } => {
                let _ = app.emit(
                    crate::ipc::EVENT_SOURCE_FOLDERS_KEPT,
                    crate::ipc::SourceFoldersKeptDto {
                        job_id: id.as_u64(),
                        root: root.to_string_lossy().into_owned(),
                        folders,
                    },
                );
            }
            CopyEvent::MetaTranslatedToAppleDouble { ext } => {
                let _ = app.emit(
                    EVENT_META_TRANSLATED_TO_APPLEDOUBLE,
                    MetaTranslatedToAppleDoubleDto {
                        job_id: id.as_u64(),
                        ext,
                    },
                );
            }
            CopyEvent::CompressionSavings { ratio, bytes_saved } => {
                // Phase 35 — fan the sink's savings report out to the
                // UI as a `compression-savings` event so job rows can
                // render the `💾 256 MiB → 84 MiB (67% saved)` badge.
                let _ = app.emit(
                    crate::ipc::EVENT_COMPRESSION_SAVINGS,
                    crate::ipc::CompressionSavingsDto {
                        job_id: id.as_u64(),
                        ratio,
                        bytes_saved,
                    },
                );
            }
            CopyEvent::SmbCompressionActive { algo } => {
                // Phase 40 — surface the SMB-flag-pass to the UI so
                // Header.svelte can render the
                // "🗜 SMB compression requested" badge while the job
                // is running. `algo` is a wire-stable algorithm name;
                // today the value is the literal `"unknown"` because
                // Windows does not expose the negotiated chained-
                // compression algorithm to user mode.
                let _ = app.emit(
                    crate::ipc::EVENT_SMB_COMPRESSION_ACTIVE,
                    crate::ipc::SmbCompressionActiveDto {
                        job_id: id.as_u64(),
                        algo: algo.to_string(),
                    },
                );
            }
            // `CopyEvent` is `#[non_exhaustive]`; any future variant
            // is forwarded as a no-op so the runner never panics on
            // an unknown lifecycle event.
            _ => {}
        }
        tally.busy += handled.elapsed();
    }
    // Everything still held, before the runner says the job is over:
    // the history must hold every file and the window its last count
    // when `job-completed` arrives.
    let at = std::time::Instant::now();
    gathered.send(&app, &state).await;
    tally.sent(at);
    tracing::info!(
        id = id.as_u64(),
        events = tally.events,
        handling_ms = tally.busy.as_millis() as u64,
        sends = tally.sends,
        sending_ms = tally.sending.as_millis() as u64,
        wall_ms = tally.started.elapsed().as_millis() as u64,
        "runner: the job's events, handled",
    );
}

/// Where a job's event loop spent its time (see `forward_events`).
struct Tally {
    started: std::time::Instant,
    events: u64,
    busy: std::time::Duration,
    sends: u64,
    sending: std::time::Duration,
}

impl Default for Tally {
    fn default() -> Self {
        Self {
            started: std::time::Instant::now(),
            events: 0,
            busy: std::time::Duration::ZERO,
            sends: 0,
            sending: std::time::Duration::ZERO,
        }
    }
}

impl Tally {
    fn sent(&mut self, at: std::time::Instant) {
        self.sends += 1;
        self.sending += at.elapsed();
    }
}

/// What a job has to tell the window and the history since the last
/// send: the files' activity rows, their history rows, and the newest
/// progress (a later one replaces an earlier one that was never sent).
#[derive(Default)]
struct Gathered {
    activity: crate::outbox::ActivityBatch,
    items: Vec<ItemRow>,
    progress: Option<JobProgressDto>,
    /// The job's verify passes, when it verifies its copies.
    verify: Option<VerifyState>,
}

/// A verifying job's verify passes, counted into its progress at each send.
struct VerifyState {
    tally: crate::verify_progress::VerifyTally,
    since: std::time::Instant,
    in_tree: bool,
    queue: Queue,
    /// The figures already shown, so the bar never dips (`Floor`).
    floor: crate::verify_progress::Floor,
}

impl Gathered {
    /// Enough rows are held that waiting for the tick would only grow
    /// one message.
    fn is_full(&self) -> bool {
        self.activity.len() >= crate::outbox::SEND_AT_ROWS
            || self.items.len() >= crate::outbox::SEND_AT_ROWS
    }

    /// Write the history rows in one transaction, and send the window
    /// one message of activity rows and one progress.
    async fn send(&mut self, app: &AppHandle, state: &AppState) {
        if !self.items.is_empty() {
            let rows = std::mem::take(&mut self.items);
            if let Some(history) = &state.history
                && let Err(e) = history.record_items(rows).await
            {
                tracing::warn!(error = %e, "history: a batch of item rows was not written");
            }
        }
        if !self.activity.is_empty() {
            let _ = app.emit(crate::ipc::EVENT_FILE_ACTIVITY_BATCH, self.activity.take());
        }
        if let Some(mut dto) = self.progress.take() {
            // With verify on, the job's progress is its copy and its verify
            // together: one bar of two halves, and the time left for both.
            if let Some(v) = &mut self.verify {
                let work = v.floor.raise(crate::verify_progress::Work::of(
                    v.in_tree,
                    dto.bytes_done,
                    dto.bytes_total,
                    &v.tally,
                ));
                dto.bytes_done = work.copied;
                dto.bytes_verified = Some(work.verified);
                dto.eta_seconds = work.eta_seconds(v.since.elapsed());
                v.queue
                    .set_verified(JobId::from_u64(dto.id), work.copied, work.verified);
            }
            send_progress(app, state, dto);
        }
    }
}

/// Emit one progress event + globals tick. Rate from the engine is
/// the live instantaneous figure; ETA is derived from bytes-remaining
/// at that rate. When rate is 0 we return `None` — the frontend
/// paints "calculating…" rather than a bogus infinity.
fn progress_dto(
    id: JobId,
    bytes_done: u64,
    bytes_total: u64,
    files_done: u64,
    files_total: u64,
    rate_bps: u64,
) -> JobProgressDto {
    JobProgressDto {
        id: id.as_u64(),
        bytes_done,
        bytes_total,
        files_done,
        files_total,
        bytes_verified: None,
        rate_bps,
        eta_seconds: eta_seconds(bytes_done, bytes_total, rate_bps),
    }
}

/// Send one progress to the window, with the globals it changes.
fn send_progress(app: &AppHandle, state: &AppState, dto: JobProgressDto) {
    let _ = app.emit(EVENT_JOB_PROGRESS, dto);
    emit_globals(app, state);
}

fn eta_seconds(bytes_done: u64, bytes_total: u64, rate_bps: u64) -> Option<u64> {
    if rate_bps == 0 || bytes_total == 0 || bytes_done >= bytes_total {
        return None;
    }
    let remaining = bytes_total - bytes_done;
    Some(remaining / rate_bps)
}

/// Walk the queue snapshot and derive a `GlobalsDto`. Cheap —
/// snapshot is O(n) in job count, which is bounded in practice.
pub fn build_globals(queue: &Queue) -> GlobalsDto {
    build_globals_from_jobs(&queue.snapshot())
}

/// Phase 45.7 — aggregate the legacy default queue and every
/// registry queue into a single `GlobalsDto`. Used by the
/// `globals` IPC command + `emit_globals` so the header strip /
/// footer counters reflect every running job, not just the legacy
/// queue's. Cheap: O(N) over all queued jobs, which is bounded in
/// practice (~thousands).
pub fn build_globals_for_state(state: &AppState) -> GlobalsDto {
    let mut jobs = state.queue.snapshot();
    for q in state.queues.queues() {
        jobs.extend(q.snapshot());
    }
    build_globals_from_jobs(&jobs)
}

/// Source + destination of the *sole* running job across all queues, for
/// the Phase 47 diagnostics sampler's per-volume disk attribution. Returns
/// `None` unless exactly one job is running — with several concurrent
/// copies, per-volume disk readings can't be correlated against the global
/// throughput, so the sampler leaves the disk fields unset instead.
pub fn sole_running_job_paths(state: &AppState) -> Option<(PathBuf, Option<PathBuf>)> {
    let mut jobs = state.queue.snapshot();
    for q in state.queues.queues() {
        jobs.extend(q.snapshot());
    }
    let mut running = jobs.into_iter().filter(|j| j.state == JobState::Running);
    let first = running.next()?;
    // More than one running job → ambiguous attribution.
    if running.next().is_some() {
        return None;
    }
    Some((first.src, first.dst))
}

fn build_globals_from_jobs(jobs: &[Job]) -> GlobalsDto {
    let mut active = 0u64;
    let mut queued = 0u64;
    let mut paused = 0u64;
    let mut failed = 0u64;
    let mut succeeded = 0u64;
    let mut bytes_done = 0u64;
    let mut bytes_total = 0u64;
    let mut errors = 0u64;

    for job in jobs {
        match job.state {
            JobState::Running => active += 1,
            JobState::Pending => queued += 1,
            JobState::Paused => paused += 1,
            JobState::Failed => {
                failed += 1;
                errors += 1;
            }
            JobState::Succeeded => succeeded += 1,
            JobState::Cancelled => {}
        }
        // Only count live jobs in running totals so a completed job
        // doesn't double its bytes into the "current batch" bar.
        if matches!(
            job.state,
            JobState::Running | JobState::Paused | JobState::Pending
        ) {
            bytes_done += job.bytes_done;
            bytes_total += job.bytes_total;
        }
    }

    let state = overall_state(active, paused, failed, jobs);
    GlobalsDto {
        state,
        active_jobs: active,
        queued_jobs: queued,
        paused_jobs: paused,
        failed_jobs: failed,
        succeeded_jobs: succeeded,
        bytes_done,
        bytes_total,
        // Rate is carried per-job in `job-progress`; the frontend
        // sums live rates across running jobs for the global figure.
        // The Rust side emits 0 here and the frontend replaces it.
        rate_bps: 0,
        eta_seconds: None,
        errors,
    }
}

fn overall_state(active: u64, paused: u64, failed: u64, jobs: &[Job]) -> &'static str {
    if active > 0 {
        "copying"
    } else if paused > 0 {
        "paused"
    } else if failed > 0 {
        "error"
    } else if jobs.iter().any(|j| j.state == JobState::Pending) {
        "copying"
    } else {
        "idle"
    }
}

pub(crate) fn emit_globals(app: &AppHandle, state: &AppState) {
    let g = build_globals_for_state(state);
    state.globals.fetch_add(1, Ordering::Relaxed);
    let _ = app.emit(EVENT_GLOBALS_TICK, g);
}

/// Helper for the "job added" emit — the command layer calls this
/// after `queue.add` so the UI learns about the job before the
/// runner task even starts.
pub fn emit_job_added(app: &AppHandle, dto: JobDto) {
    let _ = app.emit(EVENT_JOB_ADDED, dto);
}

/// Read size + mtime for a filesystem path, returning `(None, None)`
/// if the path is missing or the call fails. Used by the collision
/// prompt to prime the modal's source / destination preview panes.
async fn peek_meta(path: &std::path::Path) -> (Option<u64>, Option<u64>) {
    let Ok(md) = tokio::fs::metadata(path).await else {
        return (None, None);
    };
    let size = Some(md.len());
    let mtime = md
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64);
    (size, mtime)
}

/// Phase 49b — collect every regular file under `root` (or just `root`
/// itself when it is a file) for snapshotting into the Repository.
/// Symlinks + special files are skipped; unreadable directories are
/// stepped over silently (best-effort, like the snapshot it feeds).
/// Iterative — a deep tree can't blow the stack.
fn collect_dst_files(root: &std::path::Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(meta) = std::fs::symlink_metadata(root) else {
        return out;
    };
    if meta.is_file() {
        out.push(root.to_path_buf());
        return out;
    }
    if !meta.is_dir() {
        return out;
    }
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            if ft.is_dir() {
                stack.push(entry.path());
            } else if ft.is_file() {
                out.push(entry.path());
            }
            // symlinks + specials are intentionally skipped.
        }
    }
    out
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// How many files a tree copy works on at once: the count the job, its
/// drive's group or Settings named, else what its own two drives take
/// (17.5ak: eight from NVMe to NVMe, four otherwise).
async fn tree_workers(
    named: Option<usize>,
    source_is_dir: bool,
    src: &std::path::Path,
    dst: &std::path::Path,
) -> usize {
    tree_workers_by(
        named,
        source_is_dir,
        src,
        dst,
        freally_platform::topology::tree_workers_for,
    )
    .await
}

/// [`tree_workers`], with the question to the drives given (a test's own).
///
/// The drives are asked only for a folder with no count named, and on a
/// blocking thread: their probe opens the folder and the volume, and a
/// share that doesn't answer would hold a runtime thread for its whole
/// timeout (found in the 2026-12-07 review). A single file has no workers.
async fn tree_workers_by(
    named: Option<usize>,
    source_is_dir: bool,
    src: &std::path::Path,
    dst: &std::path::Path,
    ask_drives: impl FnOnce(&std::path::Path, &std::path::Path) -> usize + Send + 'static,
) -> usize {
    use freally_platform::topology::DEFAULT_TREE_WORKERS;
    match named {
        Some(n) => n,
        None if !source_is_dir => DEFAULT_TREE_WORKERS,
        None => {
            let (src, dst) = (src.to_path_buf(), dst.to_path_buf());
            tokio::task::spawn_blocking(move || ask_drives(&src, &dst))
                .await
                .unwrap_or(DEFAULT_TREE_WORKERS)
        }
    }
}

/// Phase 9 — insert the `jobs` row at job start. Returns `None` if
/// history is disabled (e.g. in-memory `AppState` used by tests)
/// or if the insert failed; the runner continues regardless.
/// One item copied or moved to `dst_path`, as the job's kind says: a
/// folder as a tree, a file on its own. A job of several items runs this
/// once per item ([`run_items`]).
#[allow(clippy::too_many_arguments)]
async fn run_one(
    state: &AppState,
    kind: JobKind,
    src: &std::path::Path,
    dst_path: &std::path::Path,
    copy_opts_with_verify: CopyOptions,
    collision_policy: CollisionPolicy,
    error_policy: ErrorPolicy,
    tree_concurrency: Option<usize>,
    filters: Option<FilterSet>,
    ctrl: CopyControl,
    tx: mpsc::Sender<CopyEvent>,
) -> Result<(), CopyError> {
    let source_is_dir = tokio::fs::metadata(src)
        .await
        .map(|m| m.is_dir())
        .unwrap_or(false);
    let workers = tree_workers(tree_concurrency, source_is_dir, src, dst_path).await;
    let tree_options = |file: CopyOptions| TreeOptions {
        file,
        collision: collision_policy.clone(),
        on_error: error_policy,
        concurrency: workers,
        filters: filters.clone(),
        ..TreeOptions::default()
    };
    match kind {
        JobKind::Copy => {
            tracing::debug!(
                source_is_dir,
                op = if source_is_dir {
                    "copy_tree"
                } else {
                    "copy_file"
                },
                "run_job dispatching copy",
            );
            if source_is_dir {
                let out = copy_tree(src, dst_path, tree_options(copy_opts_with_verify), ctrl, tx)
                    .await
                    .map(|_| ());
                tracing::debug!(
                    ok = out.is_ok(),
                    error = out.as_ref().err().map(|e| e.message.as_str()),
                    "run_job copy_tree returned",
                );
                out
            } else {
                // A file already there is answered by the job's clash policy,
                // as each file of a tree is (copy_file alone replaced it unasked).
                copy_file_resolving(
                    src,
                    dst_path,
                    &collision_policy,
                    copy_opts_with_verify,
                    ctrl,
                    tx,
                )
                .await
                .map(|_| ())
            }
        }
        JobKind::Move => {
            // FFM-M03 safety net: when "move source to trash" is on, run
            // the move as a verified copy and then send the source to
            // the OS trash instead of unlinking it — a recoverable move.
            // The copy is byte-verified first, so the source only goes
            // to the trash after the destination is proven good.
            //
            // Guarded on "no enumeration filters active": a filtered
            // move copies only the matching files, but trashing the
            // whole source would then send the *excluded* files to the
            // trash even though they were never moved to the
            // destination. When filters are present we fall through to
            // the plain `move_tree`/`move_file` path, which respects the
            // filters and doesn't trash — the safety net degrades off
            // rather than move data the user didn't ask to move.
            let filters_active = filters.as_ref().is_some_and(|f| !f.is_empty());
            if state.settings_snapshot().safety.move_source_to_trash && !filters_active {
                // `Ok(false)` means the copy succeeded but the FFM-M23
                // source-stability guard saw the source change during
                // the read, so the destination is internally
                // inconsistent and the source must not be trashed.
                let copy_result: Result<bool, CopyError> = if source_is_dir {
                    copy_tree(src, dst_path, tree_options(copy_opts_with_verify), ctrl, tx)
                        .await
                        // Anything skipped at a clash or failed was not copied:
                        // trashing the whole source would take it too.
                        .map(|r| r.source_changed == 0 && r.skipped == 0 && r.errored == 0)
                } else {
                    copy_file_resolving(
                        src,
                        dst_path,
                        &collision_policy,
                        copy_opts_with_verify,
                        ctrl,
                        tx,
                    )
                    .await
                    // Skipped (None): nothing copied, the source stays.
                    .map(|r| r.is_some_and(|r| r.source_changed.is_none()))
                };
                // Trash the source only after a verified copy succeeds —
                // and surface a trash failure as the job's failure, so a
                // "move" that couldn't remove its source isn't reported
                // as done with the source still in place.
                match copy_result {
                    // Torn source, or something skipped or failed: keep it. The job still succeeds —
                    // the bytes did land — but it degraded to a copy,
                    // which the SourceChanged event has already
                    // recorded on the history row.
                    Ok(false) => Ok(()),
                    Ok(true) => {
                        let src_for_trash = src.to_path_buf();
                        tauri::async_runtime::spawn_blocking(move || trash::delete(&src_for_trash))
                            .await
                            .map_err(|e| CopyError {
                                kind: CopyErrorKind::IoOther,
                                src: src.to_path_buf(),
                                dst: dst_path.to_path_buf(),
                                raw_os_error: None,
                                message: format!("trash task failed: {e}"),
                            })
                            .and_then(|r| {
                                r.map_err(|e| CopyError {
                                    kind: CopyErrorKind::IoOther,
                                    src: src.to_path_buf(),
                                    dst: dst_path.to_path_buf(),
                                    raw_os_error: None,
                                    message: format!("could not send source to trash: {e}"),
                                })
                            })
                    }
                    Err(e) => Err(e),
                }
            } else {
                // The job's own choices answer each file of a move that goes
                // file by file (into a folder already there, or across drives):
                // before, that path used the defaults, and deleted every source.
                let move_opts = MoveOptions {
                    tree: Some(tree_options(copy_opts_with_verify.clone())),
                    copy: copy_opts_with_verify,
                    ..MoveOptions::default()
                };
                if source_is_dir {
                    move_tree(src, dst_path, move_opts, ctrl, tx)
                        .await
                        .map(|_| ())
                } else {
                    move_file(src, dst_path, move_opts, ctrl, tx)
                        .await
                        .map(|_| ())
                }
            }
        }
        other => Err(CopyError {
            kind: CopyErrorKind::IoOther,
            src: src.to_path_buf(),
            dst: dst_path.to_path_buf(),
            raw_os_error: None,
            message: format!("job kind `{other:?}` is not wired into the Phase 5 runner yet"),
        }),
    }
}

/// The items of a job of several, one after another into `dst_root`, each
/// under its own name, as ONE job: one start with the totals of them all,
/// each file's own events as they are, the progress carried across the
/// items and never back, one finish. Each item was a job of its own: 75
/// jobs for one paste, 75 history rows, and the window counting none done
/// while they landed (owner, 2026-12-02). An item that fails is one failed
/// file and the rest go on, unless the job's errors abort it; a cancel
/// stops it between items as within one.
#[allow(clippy::too_many_arguments)]
async fn run_items(
    state: &AppState,
    kind: JobKind,
    items: &[PathBuf],
    dst_root: &std::path::Path,
    copy_opts: CopyOptions,
    collision_policy: CollisionPolicy,
    error_policy: ErrorPolicy,
    tree_concurrency: Option<usize>,
    filters: Option<FilterSet>,
    ctrl: CopyControl,
    tx: mpsc::Sender<CopyEvent>,
) -> Result<(), CopyError> {
    let measured: Vec<(u64, u64)> = {
        let owned = items.to_vec();
        let n = owned.len();
        tokio::task::spawn_blocking(move || {
            owned
                .iter()
                .map(|i| measure_item(i.as_path()))
                .collect::<Vec<_>>()
        })
        .await
        .unwrap_or_else(|_| vec![(1, 0); n])
    };
    let total_files: u64 = measured.iter().map(|m| m.0).sum();
    let total_bytes: u64 = measured.iter().map(|m| m.1).sum();
    let started = std::time::Instant::now();
    let _ = tx
        .send(CopyEvent::TreeStarted {
            root_src: items[0].parent().map(PathBuf::from).unwrap_or_default(),
            root_dst: dst_root.to_path_buf(),
            total_files,
            total_bytes,
        })
        .await;
    let totals = Done {
        files: total_files,
        bytes: total_bytes,
    };
    let mut done = Done::default();
    for (k, (item, &(item_files, item_bytes))) in items.iter().zip(&measured).enumerate() {
        if ctrl.is_cancelled() {
            // Cancelled as the engine says it (`CopyError::is_cancelled`).
            return Err(CopyError {
                kind: CopyErrorKind::Interrupted,
                src: item.clone(),
                dst: dst_root.to_path_buf(),
                raw_os_error: None,
                message: "copy cancelled by caller".to_string(),
            });
        }
        let dst_item = crate::shell::destination_for(item, dst_root);
        let is_dir = tokio::fs::metadata(item).await.is_ok_and(|m| m.is_dir());
        let mut opts = copy_opts.clone();
        // Journal numbers of its own for each item: the items' rows would
        // overwrite one another.
        opts.journal_file_idx = (k as u64) << 32;
        let (item_tx, item_rx) = mpsc::channel::<CopyEvent>(EVENT_CHANNEL);
        let relay = tokio::spawn(relay_item(
            item_rx,
            tx.clone(),
            done,
            totals,
            is_dir,
            started,
        ));
        let out = run_one(
            state,
            kind,
            item,
            &dst_item,
            opts,
            collision_policy.clone(),
            error_policy,
            tree_concurrency,
            filters.clone(),
            ctrl.clone(),
            item_tx,
        )
        .await;
        let reached = relay.await.unwrap_or(done);
        match out {
            Ok(()) => {}
            Err(e) if e.is_cancelled() => return Err(e),
            Err(e) if matches!(error_policy, ErrorPolicy::Abort) => return Err(e),
            Err(err) => {
                let _ = tx.send(CopyEvent::FileError { err }).await;
            }
        }
        // The item is done, landed, skipped or failed: all of it counts.
        done = Done {
            files: reached.files.max(done.files + item_files),
            bytes: reached.bytes.max(done.bytes + item_bytes),
        };
        let _ = tx.send(done.progress(totals, started)).await;
    }
    let duration = started.elapsed();
    let _ = tx
        .send(CopyEvent::TreeCompleted {
            files: done.files,
            bytes: done.bytes,
            duration,
            rate_bps: done.rate(started),
        })
        .await;
    Ok(())
}

/// Files and bytes so far in a job of several items.
#[derive(Debug, Default, Clone, Copy)]
struct Done {
    files: u64,
    bytes: u64,
}

impl Done {
    fn rate(self, started: std::time::Instant) -> u64 {
        let secs = started.elapsed().as_secs_f64();
        if secs > 0.0 {
            (self.bytes as f64 / secs) as u64
        } else {
            0
        }
    }

    /// The job's progress: never past its totals, which grow only if the
    /// items held more than they were counted at.
    fn progress(self, totals: Done, started: std::time::Instant) -> CopyEvent {
        CopyEvent::TreeProgress {
            files_done: self.files,
            files_total: totals.files.max(self.files),
            bytes_done: self.bytes,
            bytes_total: totals.bytes.max(self.bytes),
            rate_bps: self.rate(started),
        }
    }
}

/// One item's events into its job's: a folder's own start, count and
/// finish are the job's now, and its progress is carried on from the items
/// before it; a file's progress is made the job's; every file's own events
/// pass as they are. Never back. Returns what the job reached.
async fn relay_item(
    mut rx: mpsc::Receiver<CopyEvent>,
    tx: mpsc::Sender<CopyEvent>,
    before: Done,
    totals: Done,
    is_dir: bool,
    started: std::time::Instant,
) -> Done {
    let mut reached = before;
    while let Some(evt) = rx.recv().await {
        let item_at = match &evt {
            CopyEvent::TreeStarted { .. }
            | CopyEvent::TreeEnumerating { .. }
            | CopyEvent::TreeCompleted { .. } => continue,
            CopyEvent::TreeProgress {
                files_done,
                bytes_done,
                ..
            } => {
                let at = Done {
                    files: before.files + files_done,
                    bytes: before.bytes + bytes_done,
                };
                reached = Done {
                    files: reached.files.max(at.files),
                    bytes: reached.bytes.max(at.bytes),
                };
                let _ = tx.send(reached.progress(totals, started)).await;
                continue;
            }
            CopyEvent::Progress { bytes, .. } if !is_dir => Some(Done {
                files: before.files,
                bytes: before.bytes + bytes,
            }),
            CopyEvent::Completed { bytes, .. } if !is_dir => Some(Done {
                files: before.files + 1,
                bytes: before.bytes + bytes,
            }),
            _ => None,
        };
        if tx.send(evt).await.is_err() {
            break;
        }
        if let Some(at) = item_at {
            reached = Done {
                files: reached.files.max(at.files),
                bytes: reached.bytes.max(at.bytes),
            };
            let _ = tx.send(reached.progress(totals, started)).await;
        }
    }
    reached
}

/// How many files and bytes `item` holds, counted before a job of several
/// starts so its one bar spans them all. A file is one; a folder, its files
/// (links not followed); an item that can't be read, one file of nothing.
fn measure_item(item: &std::path::Path) -> (u64, u64) {
    match std::fs::metadata(item) {
        Ok(m) if m.is_dir() => collect_dst_files(item).iter().fold((0, 0), |(n, b), f| {
            (
                n + 1,
                b + std::fs::metadata(f).map(|m| m.len()).unwrap_or(0),
            )
        }),
        Ok(m) => (1, m.len()),
        Err(_) => (1, 0),
    }
}

/// A job's items, as its history row keeps them.
pub(crate) fn items_json(items: &[PathBuf]) -> String {
    serde_json::json!({ "items": items }).to_string()
}

/// The items a history row keeps (see [`items_json`]); none for a job of
/// one item, or a row written before.
pub(crate) fn items_of(options_json: Option<&str>) -> Vec<PathBuf> {
    options_json
        .and_then(|json| serde_json::from_str::<serde_json::Value>(json).ok())
        .and_then(|v| serde_json::from_value(v.get("items")?.clone()).ok())
        .unwrap_or_default()
}

async fn record_history_start(
    state: &AppState,
    kind: freally_core::JobKind,
    src: &std::path::Path,
    dst: Option<&std::path::Path>,
    items: &[PathBuf],
    verifier: &Option<freally_core::Verifier>,
) -> Option<JobRowId> {
    let history = state.history.as_ref()?;
    let summary = JobSummary {
        row_id: 0,
        kind: kind_to_wire(kind).to_string(),
        status: "running".into(),
        started_at_ms: now_ms() as i64,
        finished_at_ms: None,
        src_root: src.to_path_buf(),
        dst_root: dst.map(|p| p.to_path_buf()).unwrap_or_default(),
        total_bytes: 0,
        files_ok: 0,
        files_failed: 0,
        // The `Verifier` value doesn't expose its algorithm name
        // publicly today; Phase 11+ can thread that through. For
        // now `"sha256"` vs `None` is the interesting distinction
        // the History column needs — if *any* verifier is set,
        // record a placeholder so queries on `verify_algo IS NOT
        // NULL` still work.
        verify_algo: verifier.as_ref().map(|_| "configured".to_string()),
        // A job of several items keeps them: a re-run copies them, never
        // the folder they came from (owner, 2026-12-02).
        options_json: (!items.is_empty()).then(|| items_json(items)),
    };
    history.record_start(&summary).await.ok()
}

fn kind_to_wire(kind: freally_core::JobKind) -> &'static str {
    use freally_core::JobKind;
    match kind {
        JobKind::Copy => "copy",
        JobKind::Move => "move",
        JobKind::Delete => "delete",
        JobKind::SecureDelete => "secure-delete",
        JobKind::Verify => "verify",
    }
}

#[cfg(test)]
mod preflight_tests {
    use super::*;

    /// B-26 (Gemini, 2026-12-01): a copy or a move with no destination
    /// failed only after its history, journal and audit rows were written,
    /// leaving them "running" for good (a phantom resume at every launch).
    #[test]
    fn a_copy_or_move_without_a_destination_fails_before_it_starts() {
        assert!(preflight(JobKind::Copy, None).is_err());
        assert!(preflight(JobKind::Move, None).is_err());
        assert!(preflight(JobKind::Copy, Some(std::path::Path::new("D:/to"))).is_ok());
        assert!(
            preflight(JobKind::Delete, None).is_ok(),
            "a delete needs no destination"
        );
        assert!(preflight(JobKind::Verify, None).is_ok());
    }

    /// 17.5ak: a count the job, a drive's group or Settings name wins; with
    /// none (Settings on Auto) the job's own two drives decide.
    #[tokio::test]
    async fn a_named_worker_count_wins_and_auto_asks_the_jobs_drives() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let (src, dst) = (tmp.path().join("from"), tmp.path().join("to"));
        assert_eq!(tree_workers(Some(3), true, &src, &dst).await, 3);
        assert_eq!(
            tree_workers(None, true, &src, &dst).await,
            freally_platform::topology::tree_workers_for(&src, &dst)
        );
    }

    /// ⛔ Found in the 2026-12-07 review: the drives were asked on the async
    /// runtime, for every job. Their probe opens the folder and the volume:
    /// a share that doesn't answer held a runtime thread for its whole
    /// timeout, even for a single file, which has no workers at all. They
    /// are asked only for a folder with no count named, on a blocking thread.
    #[tokio::test(flavor = "current_thread")]
    async fn the_drives_are_asked_only_for_a_folder_and_never_on_the_runtime() {
        let (src, dst) = (
            std::path::Path::new("C:/from"),
            std::path::Path::new("D:/to"),
        );
        let runtime = std::thread::current().id();
        let asked_on = std::sync::Arc::new(std::sync::Mutex::new(None));
        let seen = asked_on.clone();
        let n = tree_workers_by(None, true, src, dst, move |_, _| {
            *seen.lock().unwrap() = Some(std::thread::current().id());
            8
        })
        .await;
        assert_eq!(n, 8);
        let asked_on = asked_on
            .lock()
            .unwrap()
            .expect("a folder on Auto asks its drives");
        assert_ne!(
            asked_on, runtime,
            "asked on a blocking thread, not the runtime's"
        );

        let never = |_: &std::path::Path, _: &std::path::Path| -> usize {
            panic!("these drives are never asked")
        };
        assert_eq!(
            tree_workers_by(None, false, src, dst, never).await,
            freally_platform::topology::DEFAULT_TREE_WORKERS,
            "a single file has no workers to count"
        );
        assert_eq!(tree_workers_by(Some(3), true, src, dst, never).await, 3);
    }
}

#[cfg(test)]
mod items_tests {

    /// The owner's choice (2026-12-05, Apple's application US 2022/0365906):
    /// a copy onto the journal's own drive keeps no resume journal; one to
    /// another drive does; a drive that can't be asked counts as the same.
    #[test]
    fn a_copy_onto_the_journals_drive_keeps_no_journal() {
        assert!(!super::journal_allowed(Some(7), Some(7)), "same drive");
        assert!(super::journal_allowed(Some(7), Some(9)), "another drive");
        assert!(
            !super::journal_allowed(None, Some(9)),
            "journal drive unknown"
        );
        assert!(
            !super::journal_allowed(Some(7), None),
            "destination drive unknown"
        );
    }

    use super::*;

    /// Each start's (files, bytes) total.
    type Starts = Vec<(u64, u64)>;
    /// Each progress: (files done, files total, bytes done, bytes total).
    type Progress = Vec<(u64, u64, u64, u64)>;

    fn tree_events(events: &[CopyEvent]) -> (Starts, usize, Progress) {
        let starts = events
            .iter()
            .filter_map(|e| match e {
                CopyEvent::TreeStarted {
                    total_files,
                    total_bytes,
                    ..
                } => Some((*total_files, *total_bytes)),
                _ => None,
            })
            .collect();
        let finishes = events
            .iter()
            .filter(|e| matches!(e, CopyEvent::TreeCompleted { .. }))
            .count();
        let progress = events
            .iter()
            .filter_map(|e| match e {
                CopyEvent::TreeProgress {
                    files_done,
                    files_total,
                    bytes_done,
                    bytes_total,
                    ..
                } => Some((*files_done, *files_total, *bytes_done, *bytes_total)),
                _ => None,
            })
            .collect();
        (starts, finishes, progress)
    }

    /// Owner, 2026-12-02 (see `crate::shell::job_plans`): a job of several
    /// items runs as one tree: one start with the totals of them all, the
    /// progress carried across the items and never back, one finish. An
    /// item that fails is one failed file, and the rest still land.
    #[tokio::test]
    async fn a_job_of_several_items_is_one_tree() {
        let dir = tempfile::tempdir().unwrap();
        let from = dir.path().join("from");
        std::fs::create_dir_all(from.join("folder")).unwrap();
        std::fs::write(from.join("a.bin"), vec![1u8; 1000]).unwrap();
        std::fs::write(from.join("b.bin"), vec![2u8; 3000]).unwrap();
        std::fs::write(from.join("folder").join("c.bin"), vec![3u8; 500]).unwrap();
        std::fs::write(from.join("folder").join("d.bin"), vec![4u8; 500]).unwrap();
        let dst = dir.path().join("to");
        std::fs::create_dir_all(&dst).unwrap();
        let items = vec![
            from.join("a.bin"),
            from.join("gone.bin"),
            from.join("folder"),
            from.join("b.bin"),
        ];

        let (tx, mut rx) = mpsc::channel(4096);
        let out = run_items(
            &AppState::new(),
            JobKind::Copy,
            &items,
            &dst,
            CopyOptions::default(),
            CollisionPolicy::Prompt,
            ErrorPolicy::Skip,
            None,
            None,
            CopyControl::new(),
            tx,
        )
        .await;
        assert!(out.is_ok(), "{out:?}");
        let mut events = Vec::new();
        while let Ok(e) = rx.try_recv() {
            events.push(e);
        }

        let (starts, finishes, progress) = tree_events(&events);
        assert_eq!(starts, vec![(5, 5000)], "one start, every item counted");
        assert_eq!(finishes, 1, "one finish");
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, CopyEvent::TreeEnumerating { .. })),
            "an item's own count is not the job's"
        );
        assert!(!progress.is_empty());
        assert!(
            progress
                .windows(2)
                .all(|w| w[1].0 >= w[0].0 && w[1].2 >= w[0].2),
            "never back: {progress:?}"
        );
        assert!(
            progress.iter().all(|p| p.1 == 5 && p.3 == 5000),
            "one denominator: {progress:?}"
        );
        assert_eq!(progress.last().map(|p| (p.0, p.2)), Some((5, 5000)));
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, CopyEvent::FileError { .. }))
                .count(),
            1,
            "the missing item is one failed file"
        );
        assert_eq!(std::fs::read(dst.join("a.bin")).unwrap().len(), 1000);
        assert_eq!(std::fs::read(dst.join("b.bin")).unwrap().len(), 3000);
        assert!(dst.join("folder").join("d.bin").is_file());
    }

    /// A move of several items moves each into the destination and leaves
    /// none behind; one cancelled stops before the next item.
    #[tokio::test]
    async fn a_move_of_several_items_moves_each_and_stops_when_cancelled() {
        let dir = tempfile::tempdir().unwrap();
        let from = dir.path().join("from");
        std::fs::create_dir_all(from.join("folder")).unwrap();
        std::fs::write(from.join("a.lnk"), b"link").unwrap();
        std::fs::write(from.join("folder").join("c.bin"), b"c").unwrap();
        let dst = dir.path().join("to");
        std::fs::create_dir_all(&dst).unwrap();
        let items = vec![from.join("a.lnk"), from.join("folder")];
        let (tx, mut rx) = mpsc::channel(4096);
        let out = run_items(
            &AppState::new(),
            JobKind::Move,
            &items,
            &dst,
            CopyOptions::default(),
            CollisionPolicy::Prompt,
            ErrorPolicy::Skip,
            None,
            None,
            CopyControl::new(),
            tx,
        )
        .await;
        assert!(out.is_ok(), "{out:?}");
        while rx.try_recv().is_ok() {}
        assert!(dst.join("a.lnk").is_file() && !from.join("a.lnk").exists());
        assert!(dst.join("folder").join("c.bin").is_file() && !from.join("folder").exists());

        let ctrl = CopyControl::new();
        ctrl.cancel();
        let (tx, _rx) = mpsc::channel(4096);
        std::fs::write(from.join("b.bin"), b"b").unwrap();
        let out = run_items(
            &AppState::new(),
            JobKind::Move,
            &[from.join("b.bin")],
            &dst,
            CopyOptions::default(),
            CollisionPolicy::Prompt,
            ErrorPolicy::Skip,
            None,
            None,
            ctrl,
            tx,
        )
        .await;
        assert!(out.is_err_and(|e| e.is_cancelled()));
        assert!(from.join("b.bin").is_file(), "nothing moved once cancelled");
    }

    /// The window hears a job's items, so it lists and counts them, never
    /// every file of the folder they came from.
    #[test]
    fn the_window_hears_a_jobs_items() {
        let q = Queue::new();
        let (id, _) = q.add(
            JobKind::Copy,
            PathBuf::from("from"),
            Some(PathBuf::from("to")),
        );
        q.set_items(
            id,
            vec![
                PathBuf::from("from").join("a"),
                PathBuf::from("from").join("b"),
            ],
        );
        let dto = JobDto::from_job_in_queue(&q.get(id).unwrap(), q.id());
        assert_eq!(dto.items.len(), 2);
        assert!(dto.items[0].ends_with('a') && dto.items[1].ends_with('b'));
        let (one, _) = q.add(JobKind::Copy, PathBuf::from("x"), Some(PathBuf::from("to")));
        assert!(
            JobDto::from_job_in_queue(&q.get(one).unwrap(), q.id())
                .items
                .is_empty()
        );
    }

    /// The history keeps a job's items, so a re-run copies them, never the
    /// folder they came from.
    #[test]
    fn the_items_round_trip_through_the_history() {
        let items = vec![PathBuf::from("a"), PathBuf::from("b c")];
        assert_eq!(items_of(Some(&items_json(&items))), items);
        assert!(items_of(None).is_empty());
        assert!(items_of(Some("{}")).is_empty());
        assert!(items_of(Some("not json")).is_empty());
    }
}
