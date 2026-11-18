//! Phase 25 — Tauri IPC surface for two-way sync with vector-clock
//! conflict detection.
//!
//! The Rust runtime owns each active sync run's [`SyncControl`] via
//! a shared [`SyncRegistry`], keyed by the persisted pair ID. That
//! lets the frontend pause / cancel a running sync by pair ID after
//! `start_sync` returns without holding a reference. Sync lifecycle
//! events are forwarded onto the Tauri event bus using the
//! `EVENT_SYNC_*` constants in [`crate::ipc`].

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};
use std::time::Instant;

use freally_settings::SyncPairConfig;
use freally_sync::{SyncControl, SyncEvent, SyncMode, SyncOptions, SyncPair, SyncReport, sync};
use tauri::{AppHandle, Emitter};
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::ipc::{
    EVENT_SYNC_ACTION, EVENT_SYNC_CANCELLED, EVENT_SYNC_COMPLETED, EVENT_SYNC_CONFLICT,
    EVENT_SYNC_FAILED, EVENT_SYNC_STARTED, EVENT_SYNC_WALK_COMPLETED, EVENT_SYNC_WALK_STARTED,
    SyncActionDto, SyncCompletedDto, SyncConflictDto, SyncFailedDto, SyncPairDto, SyncStartedDto,
    SyncWalkDto,
};
use crate::state::AppState;

/// One row in the sync registry. `ctrl` is cheap-cloneable; the
/// other fields are informational so an in-progress stop by pair ID
/// can log "was syncing `<label>`".
#[derive(Clone)]
struct SyncHandle {
    ctrl: SyncControl,
    #[allow(dead_code)]
    label: String,
}

#[derive(Clone, Default)]
pub struct SyncRegistry {
    inner: Arc<RwLock<HashMap<String, SyncHandle>>>,
}

impl SyncRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Claim `pair_id` for a new run, or report that it is already
    /// taken — under ONE lock acquisition.
    ///
    /// `start_sync` used to check `get()` and then `insert()`, two
    /// separate acquisitions. Two concurrent starts for the same pair
    /// both passed the check, both ran a pass over the same
    /// `.freally-sync.db`, and whichever finished first executed
    /// `registry.remove(&pair_id)` — deleting the *other* run's row,
    /// leaving it uncancellable and reported as `running: false` while
    /// it was still writing.
    fn try_claim(&self, pair_id: String, handle: SyncHandle) -> bool {
        let mut guard = self.inner.write().expect("sync registry poisoned");
        if guard.contains_key(&pair_id) {
            return false;
        }
        guard.insert(pair_id, handle);
        true
    }

    fn remove(&self, pair_id: &str) {
        self.inner
            .write()
            .expect("sync registry poisoned")
            .remove(pair_id);
    }

    fn get(&self, pair_id: &str) -> Option<SyncHandle> {
        self.inner
            .read()
            .expect("sync registry poisoned")
            .get(pair_id)
            .cloned()
    }

    /// List of active (running or paused) pair IDs.
    pub fn active_ids(&self) -> Vec<String> {
        self.inner
            .read()
            .expect("sync registry poisoned")
            .keys()
            .cloned()
            .collect()
    }
}

// ---------------------------------------------------------------------
// IPC: CRUD + run surface
// ---------------------------------------------------------------------

/// List every configured pair from `Settings::sync`. Returns DTOs
/// suitable for direct render in the Svelte layer.
#[tauri::command]
pub fn list_sync_pairs(state: tauri::State<'_, AppState>) -> Vec<SyncPairDto> {
    let snap = state.settings_snapshot();
    let active = state.syncs.active_ids();
    let live = state.live_mirrors.active_ids();
    snap.sync
        .pairs
        .iter()
        .map(|c| pair_config_to_dto(c, active.contains(&c.id), live.contains(&c.id)))
        .collect()
}

/// Append a new pair and persist settings.
#[tauri::command]
pub fn add_sync_pair(
    label: String,
    left: String,
    right: String,
    mode: Option<String>,
    state: tauri::State<'_, AppState>,
) -> Result<SyncPairDto, String> {
    if left.trim().is_empty() || right.trim().is_empty() {
        return Err("left and right paths are required".to_string());
    }
    let mut guard = state.settings.write().map_err(|e| e.to_string())?;
    let id = Uuid::new_v4().hyphenated().to_string();
    let chosen_mode = mode
        .as_deref()
        .map(freally_settings::SyncModeChoice::from_wire)
        .unwrap_or(guard.sync.default_mode);
    let cfg = SyncPairConfig {
        id,
        label,
        left,
        right,
        mode: chosen_mode,
        db_path_override: String::new(),
        last_run_at: String::new(),
        last_run_summary: String::new(),
        live_mirror: false,
    };
    guard.sync.pairs.push(cfg.clone());
    let path = state.settings_path.as_ref().clone();
    let snapshot = guard.clone();
    drop(guard);
    if !path.as_os_str().is_empty() {
        snapshot.save_to(&path).map_err(|e| e.to_string())?;
    }
    Ok(pair_config_to_dto(&cfg, false, false))
}

/// Remove a pair by id. The `.freally-sync.db` on disk is preserved
/// so an accidental remove can be recovered by re-adding the pair
/// with the same left root. Explicit file cleanup is a follow-up UI
/// affordance.
#[tauri::command]
pub fn remove_sync_pair(pair_id: String, state: tauri::State<'_, AppState>) -> Result<(), String> {
    // If the pair is running, cancel it first so the registry doesn't
    // reference a pair that no longer exists.
    if let Some(h) = state.syncs.get(&pair_id) {
        h.ctrl.cancel();
        state.syncs.remove(&pair_id);
    }
    let mut guard = state.settings.write().map_err(|e| e.to_string())?;
    let before = guard.sync.pairs.len();
    guard.sync.pairs.retain(|p| p.id != pair_id);
    if guard.sync.pairs.len() == before {
        return Err(format!("unknown pair id: {pair_id}"));
    }
    let path = state.settings_path.as_ref().clone();
    let snapshot = guard.clone();
    drop(guard);
    if !path.as_os_str().is_empty() {
        snapshot.save_to(&path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Kick off a sync run for the pair with id `pair_id`. Returns
/// immediately; progress events fire asynchronously. Returns an
/// error if the pair is unknown or already running.
#[tauri::command]
pub async fn start_sync(
    pair_id: String,
    app: AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<String, String> {
    let (cfg, host_label_override) = {
        let snap = state.settings_snapshot();
        let cfg = snap
            .sync
            .pairs
            .iter()
            .find(|p| p.id == pair_id)
            .cloned()
            .ok_or_else(|| format!("unknown pair id: {pair_id}"))?;
        let host = snap.sync.host_label_override;
        (cfg, host)
    };

    let ctrl = SyncControl::new();
    let claimed = state.syncs.try_claim(
        pair_id.clone(),
        SyncHandle {
            ctrl: ctrl.clone(),
            label: cfg.label.clone(),
        },
    );
    if !claimed {
        return Err(format!("pair {pair_id} is already running"));
    }

    let left = PathBuf::from(&cfg.left);
    let right = PathBuf::from(&cfg.right);
    let mut pair_builder = SyncPair::new(cfg.label.clone(), &left, &right);
    if !cfg.db_path_override.is_empty() {
        pair_builder = pair_builder.with_db_path(cfg.db_path_override.clone());
    }
    if !host_label_override.is_empty() {
        pair_builder = pair_builder.with_host_label(host_label_override);
    }
    let pair = pair_builder;
    let mode = match cfg.mode {
        freally_settings::SyncModeChoice::TwoWay => SyncMode::TwoWay,
        freally_settings::SyncModeChoice::MirrorLeftToRight => SyncMode::MirrorLeftToRight,
        freally_settings::SyncModeChoice::MirrorRightToLeft => SyncMode::MirrorRightToLeft,
        freally_settings::SyncModeChoice::ContributeLeftToRight => SyncMode::ContributeLeftToRight,
    };

    // Phase 49b — accumulate the relpaths the round actually writes (Copy
    // / KeepConflict actions) so the run task can record a `Sync` snapshot
    // of just those files into the unified Repository.
    let changed: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));

    let (tx, rx) = mpsc::channel::<SyncEvent>(256);
    let app_for_events = app.clone();
    let pair_id_for_events = pair_id.clone();
    let forwarder = tokio::spawn(forward_sync_events(
        app_for_events,
        pair_id_for_events,
        rx,
        changed.clone(),
    ));

    let _ = app.emit(
        EVENT_SYNC_STARTED,
        SyncStartedDto {
            pair_id: pair_id.clone(),
            label: cfg.label.clone(),
            left: cfg.left.clone(),
            right: cfg.right.clone(),
            mode: cfg.mode.as_str().to_string(),
        },
    );

    let registry = state.syncs.clone();
    let started_at = Instant::now();
    let app_for_run = app;
    let pair_id_for_run = pair_id.clone();
    let settings_handle = state.settings.clone();
    let settings_path = state.settings_path.clone();
    // Phase 49b — captures for the post-run `Sync` snapshot.
    let repository = state.repository();
    let snapshot_on_sync = state.settings_snapshot().chunk_store.snapshot_on_sync;
    // Phase 52 — captured here rather than inside the task: the
    // decision engine must not change halfway through a run.
    let use_tri_tree = state.settings_snapshot().sync.tri_tree;
    let sync_right = cfg.right.clone();
    let sync_label = cfg.label;
    let changed_for_run = changed;

    tokio::spawn(async move {
        let opts = SyncOptions {
            // Phase 52 — opt into the three-tree decision engine.
            tri_tree: use_tri_tree,
            ..SyncOptions::default()
        };
        let result = sync(&pair, mode, opts, ctrl, tx).await;
        // Drain the event forwarder before reading `changed`: `sync` drops
        // `tx` on return, closing the channel, so this await completes once
        // the forwarder has processed every `ActionCompleted` event —
        // otherwise the Sync snapshot below could miss trailing files.
        let _ = forwarder.await;
        registry.remove(&pair_id_for_run);
        match result {
            Ok(report) => {
                update_last_run(&settings_handle, &settings_path, &pair_id_for_run, &report);
                let _ = app_for_run.emit(
                    EVENT_SYNC_COMPLETED,
                    SyncCompletedDto {
                        pair_id: pair_id_for_run.clone(),
                        applied_left: report.applied_left as u64,
                        applied_right: report.applied_right as u64,
                        deleted_left: report.deleted_left as u64,
                        deleted_right: report.deleted_right as u64,
                        conflicts: report.conflicts.len() as u64,
                        cancelled: report.cancelled,
                        duration_ms: started_at.elapsed().as_millis() as u64,
                    },
                );

                // Phase 49b — record a `Sync` snapshot of the files this
                // round wrote, when enabled. Each changed relpath is
                // resolved against the right root; only files present are
                // snapshotted (dedup makes the re-read nearly free).
                if snapshot_on_sync && let Some(repo) = repository.clone() {
                    let rels = changed_for_run
                        .lock()
                        .map(|mut g| std::mem::take(&mut *g))
                        .unwrap_or_default();
                    if !rels.is_empty() {
                        let now = chrono::Utc::now().timestamp_millis();
                        let _ = tokio::task::spawn_blocking(move || {
                            let abs: Vec<PathBuf> = rels
                                .iter()
                                .map(|r| PathBuf::from(&sync_right).join(r))
                                .filter(|p| p.exists())
                                .collect();
                            if abs.is_empty() {
                                return;
                            }
                            let keys: Vec<String> = abs
                                .iter()
                                .map(|p| p.to_string_lossy().into_owned())
                                .collect();
                            let pairs: Vec<(&str, &std::path::Path)> = keys
                                .iter()
                                .zip(abs.iter())
                                .map(|(k, p)| (k.as_str(), p.as_path()))
                                .collect();
                            if let Err(e) = repo.snapshot_files(
                                freally_chunk::SnapshotKind::Sync,
                                &sync_label,
                                now,
                                &pairs,
                            ) {
                                tracing::warn!(error = %e, "Phase 49b sync snapshot failed");
                            }
                        })
                        .await;
                    }
                }
            }
            Err(err) => {
                if matches!(err, freally_sync::SyncError::Cancelled) {
                    let _ = app_for_run.emit(
                        EVENT_SYNC_CANCELLED,
                        SyncFailedDto {
                            pair_id: pair_id_for_run.clone(),
                            message: "cancelled".to_string(),
                        },
                    );
                } else {
                    let _ = app_for_run.emit(
                        EVENT_SYNC_FAILED,
                        SyncFailedDto {
                            pair_id: pair_id_for_run.clone(),
                            message: err.to_string(),
                        },
                    );
                }
            }
        }
    });

    Ok(pair_id)
}

/// Pause a running sync by pair id. Idempotent — pausing an already-
/// paused sync is a no-op.
#[tauri::command]
pub fn pause_sync(pair_id: String, state: tauri::State<'_, AppState>) -> Result<(), String> {
    match state.syncs.get(&pair_id) {
        Some(h) => {
            h.ctrl.pause();
            Ok(())
        }
        None => Err(format!("unknown or idle pair id: {pair_id}")),
    }
}

/// Resume a paused sync by pair id. Idempotent — resuming a running
/// sync is a no-op.
///
/// `pause_sync` shipped without this counterpart, so `SyncControl::resume`
/// was unreachable from the IPC surface: a paused pass parked in
/// `wait_while_paused()` awaiting a notify that nothing could send. The
/// registry row persisted, so `list_sync_pairs` reported `running: true`
/// forever, `start_sync` kept returning "already running", and the only
/// exit was `cancel_sync` — which throws the whole pass away.
#[tauri::command]
pub fn resume_sync(pair_id: String, state: tauri::State<'_, AppState>) -> Result<(), String> {
    match state.syncs.get(&pair_id) {
        Some(h) => {
            h.ctrl.resume();
            Ok(())
        }
        None => Err(format!("unknown or idle pair id: {pair_id}")),
    }
}

/// Cancel a running sync by pair id.
#[tauri::command]
pub fn cancel_sync(pair_id: String, state: tauri::State<'_, AppState>) -> Result<(), String> {
    match state.syncs.get(&pair_id) {
        Some(h) => {
            h.ctrl.cancel();
            Ok(())
        }
        None => Err(format!("unknown or idle pair id: {pair_id}")),
    }
}

/// Settle a conflict the engine already resolved (the conflict view's
/// Keep left / Keep right / Keep both): `keep` is `"left"`, `"right"` or
/// `"both"`. See `freally_sync::settle` for what each does on disk; the
/// kept copy must be the pair's own conflict copy, beside the file.
#[tauri::command]
pub fn sync_resolve_conflict(
    pair_id: String,
    relpath: String,
    preservation_path: String,
    keep: String,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let kept_copy = crate::ipc_safety::validate_ipc_path(&preservation_path).map_err(crate::ipc_safety::err_string)?;
    let keep = match keep.as_str() {
        "left" => freally_sync::settle::Keep::Left,
        "right" => freally_sync::settle::Keep::Right,
        "both" => freally_sync::settle::Keep::Both,
        other => return Err(format!("unknown side to keep: {other}")),
    };
    if state.syncs.get(&pair_id).is_some() {
        return Err(format!("pair {pair_id} is running; settle its conflicts when it ends"));
    }
    let cfg = state
        .settings_snapshot()
        .sync
        .pairs
        .iter()
        .find(|p| p.id == pair_id)
        .cloned()
        .ok_or_else(|| format!("unknown pair id: {pair_id}"))?;
    freally_sync::settle::settle_conflict(
        &PathBuf::from(&cfg.left),
        &PathBuf::from(&cfg.right),
        &relpath,
        &kept_copy,
        keep,
    )
    .map_err(|e| e.to_string())
}

// ---------------------------------------------------------------------
// Event forwarding
// ---------------------------------------------------------------------

async fn forward_sync_events(
    app: AppHandle,
    pair_id: String,
    mut rx: mpsc::Receiver<SyncEvent>,
    changed: Arc<Mutex<Vec<String>>>,
) {
    while let Some(evt) = rx.recv().await {
        match evt {
            SyncEvent::WalkStarted { side } => {
                let _ = app.emit(
                    EVENT_SYNC_WALK_STARTED,
                    SyncWalkDto {
                        pair_id: pair_id.clone(),
                        side: direction_wire(side),
                        files_total: None,
                    },
                );
            }
            SyncEvent::WalkCompleted { side, files_total } => {
                let _ = app.emit(
                    EVENT_SYNC_WALK_COMPLETED,
                    SyncWalkDto {
                        pair_id: pair_id.clone(),
                        side: direction_wire(side),
                        files_total: Some(files_total),
                    },
                );
            }
            SyncEvent::ActionCompleted { action } => {
                // Phase 49b — remember the files this round actually wrote
                // (Copy / KeepConflict) so the run task can snapshot just
                // those into the unified Repository.
                if matches!(
                    action,
                    freally_sync::SyncAction::Copy { .. }
                        | freally_sync::SyncAction::KeepConflict { .. }
                ) && let Ok(mut g) = changed.lock()
                {
                    g.push(action.relpath().to_string());
                }
                let _ = app.emit(
                    EVENT_SYNC_ACTION,
                    SyncActionDto {
                        pair_id: pair_id.clone(),
                        relpath: action.relpath().to_string(),
                        kind: action_kind_wire(&action),
                    },
                );
            }
            SyncEvent::Conflict(c) => {
                let _ = app.emit(
                    EVENT_SYNC_CONFLICT,
                    SyncConflictDto {
                        pair_id: pair_id.clone(),
                        relpath: c.relpath,
                        kind: conflict_kind_wire(c.kind).to_string(),
                        winner_side: direction_wire(c.winner).to_string(),
                        loser_side: direction_wire(c.loser).to_string(),
                        loser_preservation_path: c
                            .loser_preservation_path
                            .to_string_lossy()
                            .into_owned(),
                    },
                );
            }
            _ => {}
        }
    }
}

fn direction_wire(d: freally_sync::Direction) -> &'static str {
    match d {
        freally_sync::Direction::LeftToRight => "left-to-right",
        freally_sync::Direction::RightToLeft => "right-to-left",
    }
}

fn conflict_kind_wire(k: freally_sync::ConflictKind) -> &'static str {
    match k {
        freally_sync::ConflictKind::ConcurrentWrite => "concurrent-write",
        freally_sync::ConflictKind::DeleteEdit => "delete-edit",
        freally_sync::ConflictKind::AddAdd => "add-add",
        freally_sync::ConflictKind::CorruptEqual => "corrupt-equal",
    }
}

fn action_kind_wire(a: &freally_sync::SyncAction) -> String {
    match a {
        freally_sync::SyncAction::Noop { .. } => "noop".to_string(),
        freally_sync::SyncAction::Copy { direction, .. } => {
            format!("copy-{}", direction_wire(*direction))
        }
        freally_sync::SyncAction::Delete { direction, .. } => {
            format!("delete-{}", direction_wire(*direction))
        }
        freally_sync::SyncAction::KeepConflict { .. } => "keep-conflict".to_string(),
    }
}

fn pair_config_to_dto(c: &SyncPairConfig, running: bool, live_mirror: bool) -> SyncPairDto {
    SyncPairDto {
        id: c.id.clone(),
        label: c.label.clone(),
        left: c.left.clone(),
        right: c.right.clone(),
        mode: c.mode.as_str().to_string(),
        last_run_at: c.last_run_at.clone(),
        last_run_summary: c.last_run_summary.clone(),
        running,
        live_mirror,
    }
}

fn update_last_run(
    settings: &Arc<std::sync::RwLock<freally_settings::Settings>>,
    settings_path: &Arc<PathBuf>,
    pair_id: &str,
    report: &SyncReport,
) {
    let Ok(mut guard) = settings.write() else {
        return;
    };
    let now = chrono::Utc::now().to_rfc3339();
    let summary = format!(
        "+{} / −{} / !{}",
        report.applied_left + report.applied_right,
        report.deleted_left + report.deleted_right,
        report.conflicts.len()
    );
    for p in guard.sync.pairs.iter_mut() {
        if p.id == pair_id {
            p.last_run_at = now;
            p.last_run_summary = summary;
            break;
        }
    }
    let snapshot = guard.clone();
    drop(guard);
    if !settings_path.as_os_str().is_empty() {
        let _ = snapshot.save_to(settings_path);
    }
}

// ---------------------------------------------------------------------
// Phase 52 — which conflict engine sync pairs use.
// ---------------------------------------------------------------------

/// `sync_engine_get()` — `true` when pairs decide with the three-tree
/// state machine rather than the Phase 25 vector-clock matrix.
#[tauri::command]
pub fn sync_engine_get(state: tauri::State<'_, AppState>) -> bool {
    state.settings_snapshot().sync.tri_tree
}

/// `sync_engine_set(enabled)` — switch the conflict engine.
///
/// Applies to the next run of each pair, not to one already in flight:
/// `sync_start` captures the choice before spawning so the engine
/// cannot change halfway through a pass.
#[tauri::command]
pub fn sync_engine_set(state: tauri::State<'_, AppState>, enabled: bool) -> Result<(), String> {
    let mut guard = state.settings.write().map_err(|e| e.to_string())?;
    guard.sync.tri_tree = enabled;
    let path = state.settings_path.as_path();
    if path.as_os_str().is_empty() {
        return Ok(());
    }
    guard
        .save_to(path)
        .map_err(|e| format!("save settings: {e}"))
}
