//! Shared application state managed by the Tauri runtime.
//!
//! One `AppState` instance lives inside `tauri::Manager::manage`, cloned
//! cheaply into every command handler via `State<'_, AppState>`. All
//! substate is `Arc`-wrapped so clones are free; the state itself is
//! `Clone + Send + Sync`.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};

use freally_core::{Queue, QueueId, QueueRegistry};
use freally_history::History;
use freally_journal::{Journal, UnfinishedJob};
use freally_platform::PlatformVolumeProbe;
use freally_settings::{ProfileStore, Settings};
use freally_shape::Shape;

use crate::clipboard_watcher::WatcherHandle;
use crate::collisions::CollisionRegistry;
use crate::errors::ErrorRegistry;

/// Broadcast channel capacity for the legacy default queue. Mirrors
/// `freally_core::queue::DEFAULT_BROADCAST_CAPACITY`, which is
/// crate-private — duplicated here as a single named constant so the
/// shared-counter wiring in [`AppState::new_with`] doesn't bake an
/// unexplained magic 1024 into the constructor body.
const DEFAULT_QUEUE_BROADCAST_CAPACITY: usize = 1024;

/// Top-level shared state wired into Tauri.
#[derive(Clone)]
pub struct AppState {
    /// The job queue. Every command mutates jobs through here; the
    /// queue's broadcast channel is the single source of truth for
    /// lifecycle transitions.
    pub queue: Queue,
    /// Incarnation counter bumped on every progress event —
    /// the runner uses this to decide how often to synthesise a
    /// `globals-tick` payload without calling into the frontend
    /// faster than it can repaint.
    pub globals: Arc<std::sync::atomic::AtomicU64>,
    /// Phase 8 — pending error prompts awaiting user resolution,
    /// plus the in-memory error log the footer drawer reads from.
    pub errors: ErrorRegistry,
    /// Phase 8 — pending collision prompts. Engine emits
    /// `CopyEvent::Collision` → runner parks the oneshot here →
    /// frontend's `CollisionModal` replies via `resolve_collision`.
    pub collisions: CollisionRegistry,
    /// Phase 9 — SQLite-backed copy history. `None` when the disk
    /// open failed at startup (read-only user profile, locked DB,
    /// permission denied). The runner checks `is_some()` before
    /// recording; the Tauri commands surface a typed error.
    pub history: Option<History>,
    /// Phase 12 — live user preferences. Read-write behind a lock
    /// so hot-reload (IPC `update_settings` call) is visible to the
    /// next `enqueue_jobs` without restart. The `settings_path`
    /// companion field is where the state is persisted on every
    /// update (atomic write via `Settings::save_to`).
    pub settings: Arc<RwLock<Settings>>,
    /// Where the live `settings` are persisted. Defaults to
    /// `Settings::default_path()` — the OS config dir — but tests
    /// override with a tempdir path.
    pub settings_path: Arc<PathBuf>,
    /// Phase 12 — named profile store. Lazily creates its
    /// directory on first save; construction has no IO.
    pub profiles: ProfileStore,
    /// Post-Phase-12 — the clipboard-watcher task handle. `Some`
    /// while the opt-in setting is on; swapped to `None` when the
    /// user toggles off. Drop stops the task within one poll
    /// interval. Wrapped in `Mutex` because `update_settings` needs
    /// a `&mut` view to start / stop without cloning `AppState`.
    pub clipboard_watcher: Arc<Mutex<Option<WatcherHandle>>>,
    /// Phase 49f — ids of backup sources whose scheduled run is currently
    /// in flight, so the minute tick never double-fires a long backup.
    pub backups_running: Arc<Mutex<std::collections::HashSet<String>>>,
    /// Phase 49j — registry of long, cancellable tasks (gc / compaction /
    /// migration) backing the Tasks & progress center.
    pub tasks: crate::tasks::TaskRegistry,
    /// Phase 20 — durable resume journal. `None` when the redb file
    /// open failed at startup (read-only profile, locked DB, etc.);
    /// the runner skips checkpointing in that case but otherwise
    /// works unchanged.
    pub journal: Option<Journal>,
    /// Phase 20 — unfinished jobs detected at app start. The
    /// frontend's `ResumePromptModal` reads this once via
    /// `pending_resumes()`, then this slot stays as the canonical
    /// list until the user resumes/discards each row. Wrapped in a
    /// Mutex<Vec<...>> so resolution can drain without cloning the
    /// whole AppState.
    pub startup_unfinished: Arc<Mutex<Vec<UnfinishedJob>>>,
    /// Phase 21 — shared bandwidth-shaping bucket. Always present
    /// (rate `None` = unlimited); the runner attaches a sink
    /// pointing at this Shape to every queued job's CopyOptions.
    /// Hot-updated via `Shape::set_rate` from the schedule poller
    /// task spawned in `lib.rs::run`.
    pub shape: Arc<Shape>,
    /// Phase 25 — registry of actively-running sync pair IDs keyed
    /// to their `SyncControl`. Pause / cancel IPC commands look up
    /// the handle here; absent entries mean the pair is idle.
    pub syncs: crate::sync_commands::SyncRegistry,
    /// Phase 26 — registry of pairs running in live-mirror mode.
    /// Each entry owns a stop flag the watcher loop checks between
    /// iterations.
    pub live_mirrors: crate::live_mirror::LiveMirrorRegistry,
    /// Phase 28 — tray-resident Drop Stack. Holds the list of
    /// staged paths + persists JSON to
    /// `<config-dir>/dropstack.json` on every mutation.
    pub dropstack: crate::dropstack::DropStackRegistry,
    /// Phase 31 — power-aware copying broadcast bus. The runner's
    /// subscriber task consumes PowerEvents, maps them through
    /// `PowerPoliciesSettings`, and drives pause_all / resume_all /
    /// shape cap. Test-only `inject_power_event` IPC shares this
    /// same bus so the smoke test can fire synthetic events through
    /// the real end-to-end path without the OS probes.
    pub power_bus: freally_power::PowerBus,
    /// Phase 32 — cloud backend matrix. Owns the in-memory
    /// `BackendRegistry` that mirrors `RemoteSettings::backends` on
    /// disk. The Add-backend wizard + test-connection IPC read and
    /// write through this registry; operators are built on-demand by
    /// `freally_cloud::make_operator` using the persisted config +
    /// the secret pulled from the OS keychain.
    pub cloud_backends: Arc<freally_cloud::BackendRegistry>,
    /// Phase 33 — mount-as-filesystem registry. Holds one live
    /// `MountHandle` per currently-mounted `job_row_id`. Phase 33b
    /// uses `freally_mount::NoopBackend` for every mount; Phase 33c
    /// swaps in `fuser` / `winfsp` behind the mount crate's feature
    /// flags.
    pub mounts: crate::mount_commands::MountRegistry,
    /// Phase 34 — audit sink registry. Holds an `Arc<AuditSink>`
    /// when `Settings::audit.enabled` is true and the open
    /// succeeded; the runner records `JobStarted` / `JobCompleted`
    /// / `FileCopied` / `FileFailed` / `CollisionResolved` /
    /// `SettingsChanged` into the sink via helpers in
    /// `audit_commands`.
    pub audit: crate::audit_commands::AuditRegistry,
    /// Phase 37 — mobile-pairing registry. Holds the in-flight
    /// `PairServerHandle` while Settings → Mobile shows the QR; the
    /// runner spins it up via `mobile_pair_start` and tears it down
    /// via `mobile_pair_stop` (or when a successful pairing
    /// commits).
    pub mobile: crate::mobile_commands::MobileRegistry,
    /// Phase 37 follow-up #2 — OS wake-lock guard. `Some` while
    /// the PWA's "Keep desktop awake" toggle is on; release on
    /// drop / Goodbye / Exit so the screensaver isn't permanently
    /// suppressed.
    pub wake_lock: std::sync::Arc<Mutex<Option<freally_platform::WakeLock>>>,
    /// FFM-M05 — reference-counted keep-awake for the duration of any
    /// running job. Independent of `wake_lock` (the mobile toggle) so
    /// neither releases the other. Armed/disarmed by the runner.
    pub job_keep_awake: std::sync::Arc<crate::keep_awake::KeepAwake>,
    /// Phase 39 — browser-accessible recovery UI. Holds the live
    /// `freally_recovery::JoinHandle` while the user has Settings →
    /// Advanced → "Recovery web UI" enabled; `None` when the toggle
    /// is off. `recovery_commands::recovery_apply` is the only
    /// writer.
    pub recovery: crate::recovery_commands::RecoveryRegistry,
    /// Phase 48 — server mode + observability. Holds the live
    /// `freally_server::ServerHandle` while the user has a server
    /// running from Settings → Server; `None` when stopped.
    /// `server_commands::{server_start, server_stop}` are the only
    /// writers.
    pub server: crate::server_commands::ServerRegistry,
    /// Phase 45 — multi-queue registry keyed by physical destination
    /// drive. The single-queue `queue` field above stays as the
    /// process-wide default for back-compat (`QueueId::DEFAULT`); the
    /// registry owns every other queue spawned by
    /// `start_copy` / `start_move` routing / drag-merge / F2 mode. Wires
    /// `PlatformVolumeProbe` so `route()` can discriminate by
    /// `volume_id` + label tabs with the Windows drive letter.
    pub queues: QueueRegistry,
    /// Phase 31b — registry of in-flight cloud transfers (S3 / SFTP /
    /// WebDAV via `cloud_commands`). Holds each transfer's tokio abort
    /// handle so the power policy can *cancel* them on a metered /
    /// cellular connection (cloud streams can't pause, only cancel), and
    /// the UI can disable the pause button + offer cancel while a cloud
    /// transfer is active. See [`crate::cloud_commands::CloudTransfers`].
    pub cloud_transfers: Arc<crate::cloud_commands::CloudTransfers>,
    /// Copy and move runners not yet past their last journal and history
    /// write; an exit that cancels them waits for these (B-76).
    pub live_runners: Arc<std::sync::atomic::AtomicUsize>,
    /// Wakes the power rules when a job is enqueued or Settings are saved:
    /// they heard only the hardware, so a job started on battery ran on,
    /// and a changed rule waited for the next transition (B-79).
    pub power_nudge: Arc<tokio::sync::Notify>,
    /// Phase 49b — the unified content-addressed
    /// [`Repository`](freally_chunk::Repository) plus its underlying
    /// [`ChunkStore`](freally_chunk::ChunkStore), opened **once** at
    /// startup and shared by every consumer (Library IPC, the recovery
    /// web UI, the mount backend, the delta-resume sink). `None` when the
    /// chunk store is unavailable (open failed / disabled) — the Library
    /// tab then surfaces "repository-unavailable", mirroring the
    /// `history` / `journal` optional-feature idiom. Holding ONE handle
    /// is what makes a process-lifetime open safe: a second
    /// `ChunkStore::open` of the same `index.redb` would deadlock on
    /// redb's exclusive file lock.
    pub chunk_store: Option<Arc<freally_chunk::ChunkStore>>,
    /// Jobs at once: a job waits here for its turn (`job_gate`).
    pub job_gate: Arc<crate::job_gate::JobGate>,
    /// Phase 49b — see [`AppState::chunk_store`]. Built on the same
    /// shared store handle via `Repository::with_store`, so the
    /// snapshot catalog and the chunk store share one redb open.
    /// Phase 49k — `Arc<RwLock>` (so `AppState` stays `Clone`) lets the
    /// Repository wizard's `set_active` SWAP the live handle at runtime.
    /// Read via [`AppState::repository`]; swapped via [`AppState::set_repository`].
    repository_handle: Arc<std::sync::RwLock<Option<Arc<freally_chunk::Repository>>>>,
    /// Phase 49k — the startup (default-path) repository, kept so
    /// `set_active("")` can restore it without re-opening (which would
    /// clash with the still-held default chunk-store lock).
    default_repository: Option<Arc<freally_chunk::Repository>>,
    /// FFM-M21 — the passphrase that unlocks the portable credential
    /// file, held for this process only and never persisted.
    ///
    /// `None` until the user unlocks, and always `None` on a normal
    /// install, which uses the OS keychain and needs no passphrase.
    portable_credential_key: Arc<Mutex<Option<secrecy::SecretString>>>,
}

/// Every queue a job can be in: the legacy default one and each the router
/// made (every routed copy and move lives in one of those).
pub fn every_queue(legacy: &Queue, routed: &QueueRegistry) -> Vec<Queue> {
    std::iter::once(legacy.clone())
        .chain(routed.queues())
        .collect()
}

impl AppState {
    /// [`every_queue`] of this state.
    pub fn every_queue(&self) -> Vec<Queue> {
        every_queue(&self.queue, &self.queues)
    }

    /// Construct with history disabled and default-path settings.
    /// Used by tests that don't exercise the filesystem settings
    /// store; production callers use [`AppState::new_with`].
    pub fn new() -> Self {
        Self::new_with(
            None,
            Settings::default(),
            PathBuf::new(),
            ProfileStore::new(PathBuf::new()),
        )
    }

    /// Construct with a ready `History` handle, pre-loaded settings,
    /// and a profile store. Phase 20 callers also wire the resume
    /// journal via [`AppState::with_journal`] right after
    /// construction. Production startup (`lib.rs`) does both.
    pub fn new_with(
        history: Option<History>,
        settings: Settings,
        settings_path: PathBuf,
        profiles: ProfileStore,
    ) -> Self {
        // Phase 45.7 follow-up — share the job-id counter between
        // the legacy default queue and the registry. Without this,
        // both `Queue::new()` and `QueueRegistry::new()` would mint
        // ids starting at 1 from independent counters, so the first
        // legacy job and the first routed job would both surface as
        // `JobId(1)` — a collision that would corrupt event-routing
        // once Phase 45.4+ runner reconciliation moves jobs between
        // the two surfaces. Constructing the registry first and
        // handing its counter to `Queue::with_shared_counter` keeps
        // every job id unique across the whole AppState.
        let queues = QueueRegistry::new().with_probe(Arc::new(PlatformVolumeProbe));
        let queue = Queue::with_shared_counter(
            QueueId::DEFAULT,
            "default",
            DEFAULT_QUEUE_BROADCAST_CAPACITY,
            queues.shared_job_id_counter(),
        );
        Self {
            queue,
            globals: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            errors: ErrorRegistry::new(),
            collisions: CollisionRegistry::new(),
            history,
            settings: Arc::new(RwLock::new(settings)),
            settings_path: Arc::new(settings_path),
            profiles,
            clipboard_watcher: Arc::new(Mutex::new(None)),
            backups_running: Arc::new(Mutex::new(std::collections::HashSet::new())),
            tasks: crate::tasks::TaskRegistry::default(),
            journal: None,
            startup_unfinished: Arc::new(Mutex::new(Vec::new())),
            // Default-unlimited Shape; the lib.rs startup hook calls
            // `apply_network_settings_to_shape` to honour the persisted
            // NetworkSettings on the first tick.
            shape: Arc::new(Shape::new(None)),
            syncs: crate::sync_commands::SyncRegistry::new(),
            live_mirrors: crate::live_mirror::LiveMirrorRegistry::new(),
            // Default-empty DropStack pointed at the OS config dir
            // (or an ephemeral test path when the default resolver
            // fails — tests override via `with_dropstack_path`).
            dropstack: crate::dropstack::DropStackRegistry::new(
                crate::dropstack::default_dropstack_path()
                    .unwrap_or_else(|| std::path::PathBuf::from("dropstack.json")),
            ),
            // Idle bus — the runner attaches the real probes in
            // `lib.rs::run` once the Tauri runtime is up. Tests and
            // the smoke leave the bus idle and drive it via
            // `inject_power_event`.
            power_bus: freally_power::PowerBus::new(),
            // Phase 32 — empty registry; `lib.rs::run` hydrates it
            // from `settings.remotes.backends` after Settings load.
            cloud_backends: Arc::new(freally_cloud::BackendRegistry::new()),
            // Phase 33 — empty mount registry; populated lazily when
            // the user invokes `mount_snapshot` or by
            // `mount_latest_on_launch` at startup if the setting is on.
            mounts: crate::mount_commands::MountRegistry::new(),
            // Phase 34 — idle audit registry; `lib.rs::run` builds
            // a sink from `settings.audit` when the user has the
            // toggle on, otherwise it stays empty.
            audit: crate::audit_commands::AuditRegistry::new(),
            // Phase 37 — idle mobile registry; the user spins the
            // pair-server up on demand from Settings → Mobile.
            mobile: crate::mobile_commands::MobileRegistry::new(),
            // Phase 37 follow-up #2 — wake-lock idle by default.
            // The PWA's "Keep desktop awake" toggle acquires it on
            // demand.
            wake_lock: Arc::new(Mutex::new(None)),
            // FFM-M05 — idle until the first job arms it.
            job_keep_awake: Arc::new(crate::keep_awake::KeepAwake::new()),
            // Phase 42 / Gap #14 — empty channel registry; frontend
            // opts in per-job via the `register_progress_channel`
            // command (see `progress_channel.rs`).
            // Phase 39 — idle recovery server. `recovery_apply` at
            // boot (and on every `update_settings`) flips this to
            // `Some` when the user has the toggle on.
            recovery: crate::recovery_commands::RecoveryRegistry::new(),
            // Phase 48 — idle server registry. `server_start` flips this
            // to `Some` when the user clicks Start in Settings → Server.
            server: crate::server_commands::ServerRegistry::new(),
            // Phase 45 — registry seeded with the platform volume
            // probe. Routing decisions go through
            // `helpers::volume_id` (Windows VolumeSerialNumber /
            // Unix `st_dev`); spawned-queue labels read the Windows
            // drive letter and fall back to `"queue N"` on Unix.
            // Phase 45.7 — built above (before the literal) so its
            // shared job-id counter can flow into the legacy default
            // queue, keeping JobIds unique across both surfaces.
            queues,
            // Phase 31b — empty cloud-transfer registry; cloud commands
            // register/deregister their abort handles as transfers run.
            cloud_transfers: Arc::new(crate::cloud_commands::CloudTransfers::default()),
            live_runners: Arc::default(),
            power_nudge: Arc::default(),
            // Phase 49b — opened once in `lib.rs::run` via
            // `with_repository`; `None` here (and in every test
            // constructor) so the Library tab degrades cleanly to
            // "repository-unavailable".
            chunk_store: None,
            job_gate: Arc::new(crate::job_gate::JobGate::default()),
            repository_handle: Arc::new(std::sync::RwLock::new(None)),
            default_repository: None,
            portable_credential_key: Arc::new(Mutex::new(None)),
        }
    }

    /// Test hook — override the DropStack persistence path. Avoids
    /// tests racing each other over the OS config dir.
    pub fn with_dropstack_path(mut self, path: PathBuf) -> Self {
        self.dropstack = crate::dropstack::DropStackRegistry::new(path);
        self
    }

    /// Phase 20 — attach an opened `Journal` and the
    /// `Vec<UnfinishedJob>` the boot-time sweep produced. Builder-
    /// shaped so `lib.rs::run` can chain it after `new_with`.
    pub fn with_journal(mut self, journal: Journal, unfinished: Vec<UnfinishedJob>) -> Self {
        self.journal = Some(journal);
        self.startup_unfinished = Arc::new(Mutex::new(unfinished));
        self
    }

    /// Phase 49b — attach the shared chunk store + unified repository,
    /// opened once in `lib.rs::run` from the **same** `Arc<ChunkStore>`
    /// (via `Repository::with_store`). The repository is `Option` because a
    /// broken/unwritable snapshot catalog (`repository.redb`) must NOT take
    /// the good chunk store down with it — recovery + mount only need the
    /// store, so they stay available while just the Library degrades.
    /// Builder-shaped so `run` can chain it after `new_with`, like
    /// [`AppState::with_journal`].
    pub fn with_repository(
        mut self,
        store: Arc<freally_chunk::ChunkStore>,
        repository: Option<Arc<freally_chunk::Repository>>,
    ) -> Self {
        self.chunk_store = Some(store);
        self.default_repository = repository.clone();
        if let Ok(mut g) = self.repository_handle.write() {
            *g = repository;
        }
        self
    }

    /// Phase 49k — the startup default repository (for `set_active("")`).
    pub fn default_repository(&self) -> Option<Arc<freally_chunk::Repository>> {
        self.default_repository.clone()
    }

    /// The portable credential passphrase, if the user unlocked it in
    /// this session. Always `None` on a normal install.
    pub fn portable_credential_key(&self) -> Option<secrecy::SecretString> {
        self.portable_credential_key.lock().ok()?.clone()
    }

    /// Hold the passphrase for the rest of this process.
    ///
    /// Deliberately has no disk side effect: persisting it anywhere on
    /// the stick would put the key next to the ciphertext and reduce
    /// the file to obfuscation.
    pub fn set_portable_credential_key(&self, pw: secrecy::SecretString) {
        if let Ok(mut g) = self.portable_credential_key.lock() {
            *g = Some(pw);
        }
    }

    /// Forget the passphrase — used by an explicit lock action.
    pub fn clear_portable_credential_key(&self) {
        if let Ok(mut g) = self.portable_credential_key.lock() {
            *g = None;
        }
    }

    /// Phase 49k — the active unified repository handle (read lease on the
    /// `RwLock`). `None` when unavailable.
    pub fn repository(&self) -> Option<Arc<freally_chunk::Repository>> {
        self.repository_handle.read().ok().and_then(|g| g.clone())
    }

    /// Phase 49k — swap the active repository handle (the wizard's
    /// create / connect / set-active paths).
    pub fn set_repository(&self, repository: Option<Arc<freally_chunk::Repository>>) {
        if let Ok(mut g) = self.repository_handle.write() {
            *g = repository;
        }
    }

    /// Snapshot the current settings. Short lock window; callers
    /// should drop before any long-running work.
    pub fn settings_snapshot(&self) -> Settings {
        self.settings
            .read()
            .expect("settings lock poisoned")
            .clone()
    }

    /// Change the settings and save them, holding the write lock from the
    /// read to the swap: `change` edits a copy, the copy is saved, then it
    /// becomes the live settings, so a refused change or a failed save leaves
    /// both as they were. Returns the settings before, after, and what
    /// `change` answered. A save read the settings, built the new ones and
    /// only then took the lock, so another command's save in between was
    /// overwritten (Gemini's review, B-72).
    pub fn update_settings_with<T>(
        &self,
        change: impl FnOnce(&mut Settings) -> Result<T, String>,
    ) -> Result<(Settings, Settings, T), String> {
        let mut live = self
            .settings
            .write()
            .map_err(|_| "settings-lock-poisoned".to_string())?;
        let prev = live.clone();
        let mut next = prev.clone();
        let answer = change(&mut next)?;
        self.persist_settings(&next)?;
        *live = next.clone();
        drop(live);
        self.power_nudge.notify_one();
        Ok((prev, next, answer))
    }

    /// Write `settings` to [`Self::settings_path`].
    ///
    /// A dozen command modules had each grown their own byte-identical
    /// copy of this three-line body; this is the one place that knows
    /// the rule. An **empty** path means "don't persist" — tests build
    /// an `AppState` that way so they never write into the developer's
    /// real OS config directory — so it is a success, not an error.
    pub fn persist_settings(&self, settings: &Settings) -> Result<(), String> {
        let path = self.settings_path.as_path();
        if path.as_os_str().is_empty() {
            return Ok(());
        }
        settings
            .save_to(path)
            .map_err(|e| format!("save settings: {e}"))
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------
// Phase 21 — translate NetworkSettings -> the live Shape rate.
// ---------------------------------------------------------------------

/// Compute the effective rate the [`Shape`] should be set to right
/// now, given the user's persisted NetworkSettings + the live
/// network/power state from `freally-shape::auto`.
///
/// Auto-throttle rules win over the configured mode (Off / Fixed /
/// Schedule) because their entire purpose is "override when the
/// matching condition holds". Within the auto rules, the order is
/// `cellular > metered > battery` — most restrictive first, so a
/// laptop on cellular battery doesn't accidentally honour the
/// looser metered cap.
///
/// Returns `None` for unlimited, `Some(ByteRate(0))` for paused,
/// `Some(ByteRate(n))` for cap.
pub fn effective_shape_rate(
    settings: &freally_settings::NetworkSettings,
) -> Option<freally_shape::ByteRate> {
    shape_rate_and_source(settings).0
}

/// [`effective_shape_rate`] with what set it: `auto-cellular`,
/// `auto-metered` or `auto-battery` while that rule's condition holds,
/// else the mode's `off`, `settings` or `schedule`.
pub fn shape_rate_and_source(
    settings: &freally_settings::NetworkSettings,
) -> (Option<freally_shape::ByteRate>, &'static str) {
    // Auto rules — Phase 21 stubs always return Unmetered /
    // PluggedIn so these branches don't fire in practice. Wire is
    // ready for the per-OS bridges that Phase 31 lands.
    shape_rate_for(
        settings,
        freally_shape::current_network_class(),
        freally_shape::current_power_state(),
    )
}

/// The rate and its source on network `net` and power `power`. A rule
/// is the source only while its condition holds (Gemini's review, B-75).
fn shape_rate_for(
    settings: &freally_settings::NetworkSettings,
    net: freally_shape::NetworkClass,
    power: freally_shape::PowerState,
) -> (Option<freally_shape::ByteRate>, &'static str) {
    use freally_settings::{AutoThrottleRule, BandwidthMode};
    use freally_shape::{ByteRate, NetworkClass, PowerState};

    let candidate_overrides = [
        (
            net == NetworkClass::Cellular,
            settings.auto_on_cellular,
            "auto-cellular",
        ),
        (
            net == NetworkClass::Metered,
            settings.auto_on_metered,
            "auto-metered",
        ),
        (
            power == PowerState::OnBattery,
            settings.auto_on_battery,
            "auto-battery",
        ),
    ];
    for (active, rule, source) in candidate_overrides {
        if !active {
            continue;
        }
        match rule {
            AutoThrottleRule::Unchanged => {}
            AutoThrottleRule::Pause => return (Some(ByteRate::new(0)), source),
            AutoThrottleRule::Cap { bytes_per_second } => {
                return (Some(ByteRate::new(bytes_per_second)), source);
            }
        }
    }

    // Fall through to the configured mode.
    match settings.mode {
        BandwidthMode::Off => (None, "off"),
        BandwidthMode::Fixed => {
            let rate = (settings.fixed_bytes_per_second != 0)
                .then(|| ByteRate::new(settings.fixed_bytes_per_second));
            (rate, "settings")
        }
        BandwidthMode::Schedule => {
            // Empty / unparseable schedules degrade to "no rule
            // applies" which is unlimited. Surfacing a parse error
            // is the Settings UI's job; the runner just runs.
            let parsed = freally_shape::Schedule::parse(&settings.schedule_spec).ok();
            let rate = parsed
                .as_ref()
                .and_then(|s| s.current_limit(chrono::Local::now()));
            (rate, "schedule")
        }
    }
}

/// Recompute + apply the effective rate to the AppState's shared
/// Shape. Called once at startup, on every settings update, and on
/// the schedule poller's minute tick.
pub fn apply_network_settings_to_shape(
    shape: &Shape,
    settings: &freally_settings::NetworkSettings,
) {
    shape.set_rate(effective_shape_rate(settings));
}

#[cfg(test)]
mod shape_source_tests {
    use super::*;
    use freally_settings::{AutoThrottleRule, BandwidthMode};
    use freally_shape::{ByteRate, NetworkClass, PowerState};

    /// B-75 (Gemini, 2026-12-01): the rate's source said "auto-cellular"
    /// whenever a cellular rule was set, on any network; it names a rule
    /// only while that rule's condition holds.
    #[test]
    fn a_rule_is_the_source_only_while_its_condition_holds() {
        let mut net = freally_settings::NetworkSettings {
            mode: BandwidthMode::Fixed,
            fixed_bytes_per_second: 1_000,
            auto_on_cellular: AutoThrottleRule::Pause,
            auto_on_battery: AutoThrottleRule::Cap {
                bytes_per_second: 500,
            },
            ..Default::default()
        };
        assert_eq!(
            shape_rate_for(&net, NetworkClass::Unmetered, PowerState::PluggedIn),
            (Some(ByteRate::new(1_000)), "settings")
        );
        assert_eq!(
            shape_rate_for(&net, NetworkClass::Cellular, PowerState::PluggedIn),
            (Some(ByteRate::new(0)), "auto-cellular")
        );
        assert_eq!(
            shape_rate_for(&net, NetworkClass::Unmetered, PowerState::OnBattery),
            (Some(ByteRate::new(500)), "auto-battery")
        );
        net.mode = BandwidthMode::Off;
        assert_eq!(
            shape_rate_for(&net, NetworkClass::Metered, PowerState::PluggedIn),
            (None, "off"),
            "no metered rule: the mode stands"
        );
    }
}

#[cfg(test)]
mod settings_update_tests {
    use super::*;

    /// B-72 (Gemini, 2026-12-01): a settings save read the settings, built
    /// the new ones and only then took the lock, so another command's save in
    /// between was overwritten. The lock is held from the read to the swap.
    #[test]
    fn the_lock_is_held_from_the_read_to_the_swap() {
        let state = std::sync::Arc::new(AppState::new());
        let (_, next, held) = state
            .update_settings_with(|s| {
                s.eula.accepted_version = Some("v".into());
                let other = state.clone();
                // Another command, trying to read or save meanwhile, waits.
                Ok(
                    std::thread::spawn(move || other.settings.try_write().is_err())
                        .join()
                        .unwrap(),
                )
            })
            .unwrap();
        assert!(held, "another writer got in between");
        assert_eq!(next.eula.accepted_version.as_deref(), Some("v"));
        assert_eq!(
            state.settings_snapshot().eula.accepted_version.as_deref(),
            Some("v")
        );
    }

    #[test]
    fn a_refused_change_leaves_the_settings_as_they_were() {
        let state = AppState::new();
        let before = state.settings_snapshot();
        let refused: Result<(Settings, Settings, ()), String> = state.update_settings_with(|s| {
            s.eula.accepted_version = Some("v".into());
            Err("no".into())
        });
        assert!(refused.is_err());
        assert_eq!(state.settings_snapshot().eula, before.eula);
    }
}
