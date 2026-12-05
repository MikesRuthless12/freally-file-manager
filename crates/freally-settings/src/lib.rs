//! `freally-settings` — persistent user preferences + named profiles.
//!
//! Settings live in `settings.toml` at the OS config dir
//! (`%APPDATA%\freally-file-manager` / `~/Library/Application Support/freally-file-manager` /
//! `$XDG_CONFIG_HOME/freally`) and are round-trippable via `serde`.
//! Every field uses `#[serde(default)]` so forward-compatibility is
//! free: an older `settings.toml` missing a field gets the default
//! on load; a newer binary writing a field that an older binary
//! doesn't know about just ignores the unknown keys.
//!
//! Profiles are named snapshots of `Settings`: the user saves a
//! current config as "Archive verify" or "Fast local" and flips
//! between them without touching individual knobs. Each profile is
//! one JSON file under `settings-profiles/` — JSON because users are
//! expected to share / commit / diff these, and TOML's lack of
//! a canonical stable ordering makes JSON the nicer portable format
//! despite TOML being the preferred main-file format.
//!
//! The crate intentionally does NOT depend on `freally-core` or
//! `freally-hash` — it's a pure preference + IO layer. The Tauri
//! shell translates the enum variants here to the engine types at
//! enqueue time. Keeping the split means the engine stays free of
//! UI-layer concerns (theme, telemetry flag, intercept-default-copy)
//! and this crate stays free of heavyweight engine dependencies.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub mod conflict_profile;
pub mod defaults;
pub mod error;
/// FFM-M21 — portable mode: keep every written file beside the binary
/// and refuse the OS integrations that would outlive the stick.
pub mod portable;
pub mod profiles;

pub use conflict_profile::{
    ConflictMatch, ConflictProfile, ConflictProfileSettings, ConflictRule, ConflictRuleResolution,
};
pub use error::{Result, SettingsError};
pub use profiles::{ProfileInfo, ProfileStore};

// ---------------------------------------------------------------------
// Settings root
// ---------------------------------------------------------------------

/// The top-level preferences blob. Round-trips to TOML. Every nested
/// group carries `#[serde(default)]` so a new field added in a later
/// phase doesn't invalidate on-disk settings from an older run.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Settings {
    pub general: GeneralSettings,
    /// Settings ▸ Accessibility (2026-12-05). See [`AccessibilitySettings`].
    pub accessibility: AccessibilitySettings,
    pub transfer: TransferSettings,
    pub shell: ShellSettings,
    pub secure_delete: SecureDeleteSettings,
    /// FFM-M03 — trash-aware delete + move-to-trash safety nets.
    pub safety: SafetySettings,
    pub advanced: AdvancedSettings,
    /// Phase 14a — enumeration-time filters (include/exclude globs,
    /// size range, date range, attribute bits). See [`FilterSettings`].
    pub filters: FilterSettings,
    /// Phase 15 — auto-update channel + throttle state. See
    /// [`UpdaterSettings`].
    pub updater: UpdaterSettings,
    /// Phase 19a — disk-backed scan database configuration. See
    /// [`ScanSettings`].
    pub scan: ScanSettings,
    /// Phase 21 — bandwidth shaping (global cap + schedule +
    /// auto-throttle rules). See [`NetworkSettings`].
    pub network: NetworkSettings,
    /// Phase 22 — named conflict profiles + the currently-active
    /// selection. Each profile is an ordered list of
    /// `(glob → resolution)` rules + an optional fallback. The
    /// runner consults the active profile before raising a
    /// collision prompt so that previously-answered patterns
    /// auto-resolve. See [`ConflictProfileSettings`].
    pub conflict_profiles: ConflictProfileSettings,
    /// Phase 25 — two-way sync pair definitions + global defaults.
    /// See [`SyncSettings`].
    pub sync: SyncSettings,
    /// Phase 53 — non-text merge previews. See [`MergeSettings`].
    #[serde(default)]
    pub merge: MergeSettings,
    /// Phase 27 — content-defined chunk store. Gates delta-resume +
    /// same-job dedup + the moonshot phases that layer on top. See
    /// [`ChunkStoreSettings`].
    pub chunk_store: ChunkStoreSettings,
    /// Phase 49c — backup sources: folders the user has designated for
    /// on-demand snapshotting into the unified repository. See
    /// [`BackupSettings`].
    pub backup: BackupSettings,
    /// Phase 49q — engine-job notifications (on success / failure),
    /// delivered to the configured server webhooks.
    pub notifications: NotificationSettings,
    /// Phase 28 — tray-resident Drop Stack. See
    /// [`DropStackSettings`].
    pub drop_stack: DropStackSettings,
    /// Phase 29 — drag-and-drop polish (spring-load, drag thumbnails,
    /// invalid-target highlight). See [`DndSettings`].
    pub dnd: DndSettings,
    /// Phase 30 — cross-platform path translation (Unicode NFC/NFD,
    /// opt-in line-ending rewrite for text files, Windows reserved-
    /// name handling, `\\?\` long-path prefix). See
    /// [`PathTranslationSettings`].
    pub path_translation: PathTranslationSettings,
    /// Phase 31 — power-aware copying (pause on battery, slow-down
    /// on metered networks, pause during Zoom calls / fullscreen,
    /// thermal-throttle cap). See [`PowerPoliciesSettings`].
    pub power: PowerPoliciesSettings,
    /// Phase 32 — cloud backend matrix (S3, R2, B2, Azure Blob, GCS,
    /// OneDrive, Drive, Dropbox, WebDAV, SFTP, FTP, LocalFs). Stores
    /// the list of configured remotes; secrets live in the OS
    /// keychain, not here. See [`RemoteSettings`].
    pub remotes: RemoteSettings,
    /// Phase 33 — mount-as-filesystem (FUSE / WinFsp). Persists the
    /// "mount latest snapshot on launch" toggle + the target
    /// mountpoint. Active mounts themselves are runtime-only.
    pub mount: MountSettings,
    /// Phase 34 — audit log export + WORM mode. See [`AuditSettings`].
    /// Off by default so a fresh install ships no log file until the
    /// user explicitly enables the toggle in Settings → Advanced →
    /// Audit log.
    pub audit: AuditSettings,
    /// Phase 35 — destination encryption + on-the-fly compression.
    /// Both stages are off by default so existing workflows see no
    /// behaviour change until the user explicitly opts in via
    /// Settings → Transfer. See [`CryptSettings`].
    pub crypt: CryptSettings,
    /// Roadmap 17.5t — the forensic chain-of-custody manifest (Phase 43):
    /// whether every new copy or move job writes a signed manifest, whether
    /// the manifest is shown when the job ends, and the RFC 3161 timestamp
    /// authority asked to timestamp it. Off by default. See
    /// [`ProvenanceSettings`].
    pub provenance: ProvenanceSettings,
    /// Phase 37 — mobile-companion pairing + push-notification
    /// settings. Off by default; the runner only spins up the
    /// pair-server when the user toggles `pair_enabled` in Settings
    /// → Mobile. See [`MobileSettings`]. Provider credentials
    /// (`apns_p8_pem` / `fcm_service_account_json`) are stored
    /// here for now; the Phase 37 follow-up that wires the
    /// keychain-backed APNs / FCM signers will move them to the OS
    /// keychain.
    pub mobile: MobileSettings,
    /// Phase 39 — browser-accessible recovery UI (loopback HTTP
    /// server backed by `freally-recovery`). Off by default;
    /// enabling it via Settings → Advanced spins the axum runner
    /// inside the Tauri shell. Bind address defaults to `127.0.0.1`
    /// and a non-loopback bind requires the explicit
    /// `allow_non_loopback` toggle (with the warning string from
    /// `settings-recovery-non-loopback-warning`). See
    /// [`RecoverySettings`].
    pub recovery: RecoverySettings,
    /// Phase 45 — named queues + tray destination targets. Carries
    /// the persistent piece of the queue UX (the pinned-destination
    /// list). Active queues themselves are runtime state owned by
    /// the Tauri shell's `QueueRegistry`. See [`QueueSettings`].
    pub queue: QueueSettings,
    /// Phase 48 — server mode + observability. Which protocols to
    /// expose, the bind address / served root / read-only flag, the
    /// auth mode, the OpenTelemetry endpoint, and the webhook
    /// destinations. Off by default (no protocols, loopback bind, no
    /// auth) — a fresh install opens no port until the user enables a
    /// protocol and clicks Start in Settings → Server. The live
    /// `ServerHandle` is runtime state owned by the Tauri shell's
    /// `ServerRegistry`. See [`ServerSettings`].
    pub server: ServerSettings,
    /// Phase 49k — the registered repositories + the active selection
    /// (the multi-repo "Repository" screen).
    pub repository: RepositorySettings,
    /// FFM-M17 — installed scheduled runs. Backend-owned: written only
    /// by the schedule commands, which also install/remove the matching
    /// OS artifact. See [`ScheduleSettings`].
    pub schedules: ScheduleSettings,
    /// FFM-M20 — favorite sources / destinations / pairs and the
    /// recent-pair ring. Backend-owned: written only by the favorites
    /// commands. See [`FavoritesSettings`].
    pub favorites: FavoritesSettings,
    /// First-run EULA acceptance (public-release gate). Recorded only
    /// by the `eula_accept` command — the Settings UI never writes it,
    /// and `update_settings` carries it across wholesale replaces. See
    /// [`EulaSettings`].
    pub eula: EulaSettings,
}

impl Settings {
    /// Copy every **backend-owned** group from `prev` onto `self`.
    ///
    /// The Settings modal round-trips through a `SettingsDto` that
    /// models only the groups the modal actually renders, and
    /// `SettingsDto::into_settings` rebuilds from
    /// [`Settings::default`]. Any group the DTO does not model would
    /// therefore be reset to its default by an ordinary "Save" in the
    /// modal — silently discarding the user's pinned tray
    /// destinations, registered repositories, cloud remotes, sync
    /// pairs, conflict profiles, schedules, and favorites.
    ///
    /// The groups below are the ones written by dedicated commands
    /// rather than by the modal. Calling this immediately after
    /// `into_settings` is what keeps a wholesale replace from
    /// destroying them.
    ///
    /// **When adding a new backend-owned group to [`Settings`], add it
    /// here too** — `backend_owned_groups_survive_a_wholesale_replace`
    /// in this module's tests fails loudly if it is forgotten.
    pub fn carry_backend_owned_from(&mut self, prev: &Settings) {
        self.carry_install_records_from(prev);
        // The rest are genuine user preferences that simply have no
        // home in the modal's DTO. `update_settings` must keep them
        // because the modal cannot round-trip them — but a *reset* or
        // a profile load must not, which is what
        // `carry_install_records_from` is for.
        self.conflict_profiles = prev.conflict_profiles.clone();
        self.chunk_store = prev.chunk_store.clone();
        self.notifications = prev.notifications.clone();
        self.drop_stack = prev.drop_stack.clone();
        self.sync.default_mode = prev.sync.default_mode;
        self.sync.conflict_suffix_format = prev.sync.conflict_suffix_format;
        self.sync
            .host_label_override
            .clone_from(&prev.sync.host_label_override);
        // `merge` is written by the Merge view (ffmpeg opt-in + path) and
        // `sync.tri_tree` by the Phase 52 toggle — neither has a home in
        // the Settings modal's DTO, so without carrying them an unrelated
        // save (changing the theme) silently reset both to defaults:
        // ffmpeg previews turned themselves off, and the three-tree sync
        // engine reverted to the vector-clock matrix.
        self.merge = prev.merge.clone();
        self.sync.tri_tree = prev.sync.tri_tree;
    }

    /// Copy only the **per-install records** from `prev` onto `self` —
    /// the subset of backend-owned state that is a *record of what this
    /// machine has* rather than a preference about how it behaves.
    ///
    /// This is the narrow carry that "Reset to defaults" and "Load
    /// profile" need. [`Self::carry_backend_owned_from`] is
    /// deliberately wider: it also preserves preference groups the
    /// Settings modal's DTO cannot round-trip, which is correct for a
    /// modal save and wrong for a reset — a user resetting to defaults
    /// because their drop-stack geometry or notification webhooks are
    /// broken must actually get those reset.
    ///
    /// What stays, and why each is a record rather than a preference:
    ///
    /// - `eula` — a legal acceptance recorded by `eula_accept`.
    /// - `repository`, `remotes`, `backup.sources`, `sync.pairs` —
    ///   registrations naming absolute paths, credentials and on-disk
    ///   state DBs that exist on *this* machine. Dropping them orphans
    ///   the state they point at.
    /// - `schedules` — each row mirrors an installed OS artifact.
    ///   Forgetting one leaves it firing forever with no UI to remove
    ///   it, which is the same orphan class as §2.2/§2.4.
    /// - `favorites`, `queue` — pinned destinations, affinity groups
    ///   and the recent-pair ring, all keyed to local paths.
    ///
    /// Note `sync` and `backup` are split at field level: the *pairs*
    /// and *sources* are records, while the sync defaults are
    /// preferences and reset with everything else.
    pub fn carry_install_records_from(&mut self, prev: &Settings) {
        self.eula = prev.eula.clone();
        self.queue = prev.queue.clone();
        self.repository = prev.repository.clone();
        self.remotes = prev.remotes.clone();
        self.schedules = prev.schedules.clone();
        self.favorites = prev.favorites.clone();
        self.sync.pairs.clone_from(&prev.sync.pairs);
        self.backup.sources.clone_from(&prev.backup.sources);
        // The desktop's mobile identity and its paired phones: written by
        // the backend (`mobile_pair_commit`, `mobile_revoke`, the
        // onboarding QR), never by the modal. A save from a snapshot taken
        // before the id was minted wiped it (found 2026-11-16 by the app
        // leg's settings sweep), and dropping a pairing orphans the phone.
        self.mobile
            .desktop_peer_id
            .clone_from(&prev.mobile.desktop_peer_id);
        self.mobile.pairings.clone_from(&prev.mobile.pairings);
    }

    /// Blank every secret: the push keys, the recovery and server tokens, the
    /// server password, and each webhook's URL and Pushover keys. A profile
    /// export carries none of them, since a profile is made to be shared
    /// (Gemini's review, S-12).
    pub fn strip_secrets(&mut self) {
        for secret in [
            &mut self.mobile.apns_p8_pem,
            &mut self.mobile.fcm_service_account_json,
            &mut self.recovery.token,
            &mut self.server.auth.token,
            &mut self.server.auth.password,
        ] {
            secret.clear();
        }
        for hook in &mut self.server.webhooks {
            hook.url.clear();
            hook.pushover_token.clear();
            hook.pushover_user.clear();
        }
    }

    /// On loading a profile: wherever its secret is blank (an exported one's
    /// all are), keep `prev`'s, this machine's own. A webhook takes back only
    /// its own: the one in the same place with the same target.
    pub fn keep_secrets_from(&mut self, prev: &Settings) {
        fn keep(mine: &mut String, theirs: &str) {
            if mine.is_empty() {
                theirs.clone_into(mine);
            }
        }
        keep(&mut self.mobile.apns_p8_pem, &prev.mobile.apns_p8_pem);
        keep(
            &mut self.mobile.fcm_service_account_json,
            &prev.mobile.fcm_service_account_json,
        );
        keep(&mut self.recovery.token, &prev.recovery.token);
        keep(&mut self.server.auth.token, &prev.server.auth.token);
        keep(&mut self.server.auth.password, &prev.server.auth.password);
        for (mine, theirs) in self.server.webhooks.iter_mut().zip(&prev.server.webhooks) {
            if mine.target == theirs.target {
                keep(&mut mine.url, &theirs.url);
                keep(&mut mine.pushover_token, &theirs.pushover_token);
                keep(&mut mine.pushover_user, &theirs.pushover_user);
            }
        }
    }
}

// ---------------------------------------------------------------------
// FFM-M17 — scheduled runs
// ---------------------------------------------------------------------

/// FFM-M17 — the persisted record of every scheduled run this install
/// has created. The OS scheduler holds the authoritative artifact; this
/// list is what lets the app show, edit, and remove them without
/// parsing localized `schtasks` / `systemctl` output.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct ScheduleSettings {
    /// One entry per scheduled run, in creation order.
    pub entries: Vec<ScheduleEntry>,
}

/// One scheduled run. The command it installs is always this app's own
/// binary invoked with its shipped `--enqueue` CLI, so a schedule can
/// never name an arbitrary program.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct ScheduleEntry {
    /// Stable slug — `[a-z0-9-]{1,48}`; also the OS artifact's name.
    pub id: String,
    /// User-facing label, shown here and in the OS scheduler.
    pub label: String,
    /// `"copy"` or `"move"`.
    pub verb: String,
    /// Manifest (TXT / CSV / JSON) listing the source set, per FFM-M13.
    pub files_from: String,
    /// Destination root.
    pub destination: String,
    /// Optional root whose structure is preserved under the
    /// destination instead of flattening to basenames.
    pub relative_to: String,
    /// `"hourly"`, `"daily"`, or `"weekly"`.
    pub trigger: String,
    /// Day of week for `"weekly"`, 0 = Sunday.
    pub weekday: u32,
    /// Hour of day for `"daily"` / `"weekly"`.
    pub hour: u32,
    /// Minutes past the hour.
    pub minute: u32,
    /// Run a firing missed while the machine was off, rather than
    /// waiting for the next window.
    pub run_when_available: bool,
}

// ---------------------------------------------------------------------
// FFM-M20 — favorites & recent pairs
// ---------------------------------------------------------------------

/// FFM-M20 — bookmarked locations and pairs, plus the recently-used
/// pair ring the drop dialog offers as one-click destinations.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct FavoritesSettings {
    /// Bookmarks, in user order.
    pub entries: Vec<FavoriteEntry>,
    /// Most-recently-used source→destination pairs, newest first.
    /// Maintained automatically; capped by the commands that write it.
    pub recent_pairs: Vec<RecentPair>,
}

/// One bookmark. `kind` is `"source"`, `"destination"`, or `"pair"`;
/// `destination` is meaningful only for `"pair"`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct FavoriteEntry {
    /// Stable id (uuid-ish slug) so a rename doesn't orphan hotkeys.
    pub id: String,
    /// User-facing label.
    pub label: String,
    /// `"source"` | `"destination"` | `"pair"`.
    pub kind: String,
    /// The bookmarked path (the *source* side of a pair).
    pub path: String,
    /// Destination side, for `kind == "pair"`.
    pub destination: String,
    /// Optional accelerator, e.g. `"CmdOrCtrl+Shift+1"`. Empty = none.
    pub hotkey: String,
}

/// One remembered source→destination pair.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct RecentPair {
    /// Source root the user copied from.
    pub source: String,
    /// Destination root the user copied to.
    pub destination: String,
    /// Last use, ms since epoch — drives the newest-first ordering.
    pub used_at_ms: i64,
}

/// First-run EULA acceptance state. `accepted_version` holds the exact
/// `EULA_VERSION` the user accepted; the gate re-shows whenever it
/// differs from the version embedded in the running binary.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct EulaSettings {
    /// The EULA version the user accepted, `None` until first accept.
    pub accepted_version: Option<String>,
}

/// Phase 49k — the multi-repository list + which one is active (the Kopia
/// "Repository" screen). `active` is a `RepoEntry.id`; `""` = the default
/// chunk-store path.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct RepositorySettings {
    /// Registered repositories (create/connect adds; forget removes — data
    /// on disk is never touched by forget).
    pub repos: Vec<RepoEntry>,
    /// Active repository id (a `RepoEntry.id`); empty = the default path.
    pub active: String,
}

/// Phase 49k — one registered repository.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct RepoEntry {
    /// Stable id (uuid v4).
    pub id: String,
    /// User-facing label.
    pub name: String,
    /// Root directory of the repository.
    pub path: String,
    /// Creation timestamp (ms since epoch).
    pub created_at_ms: i64,
}

/// Write `bytes` to `path` whole or not at all: staged beside it, then
/// renamed into place. The staging name is this write's own (process,
/// time, a counter): one fixed `.tmp` for every writer let two at once
/// (the window and the CLI) write over each other's half, rename it into
/// place, or find the other had already moved it (Gemini's review,
/// B-100). On Unix only the owner may read the staged file.
pub(crate) fn write_atomically(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write as _;
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(
        ".{}.{nanos}.{}.tmp",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let tmp = path.with_file_name(name);
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let written = options
        .open(&tmp)
        .and_then(|mut file| file.write_all(bytes));
    if let Err(e) = written {
        let _ = fs::remove_file(&tmp);
        return Err(SettingsError::Write {
            path: tmp,
            source: e,
        });
    }
    fs::rename(&tmp, path).map_err(|e| {
        // Rename can fail cross-volume; best-effort cleanup so a stale
        // staging file doesn't linger.
        let _ = fs::remove_file(&tmp);
        SettingsError::Write {
            path: path.to_path_buf(),
            source: e,
        }
    })
}

impl Settings {
    /// Load from `path`. Missing file → default settings (not an
    /// error); malformed TOML → `SettingsError::Parse`.
    pub fn load_from(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = fs::read_to_string(path).map_err(|e| SettingsError::Read {
            path: path.to_path_buf(),
            source: e,
        })?;
        let settings: Settings = toml::from_str(&raw).map_err(|e| SettingsError::Parse {
            path: path.to_path_buf(),
            message: e.to_string(),
        })?;
        Ok(settings)
    }

    /// Write to `path` atomically — stage to a temp sibling then
    /// rename so a partial write can never leave the main file in a
    /// half-baked state. Creates parent directories on demand.
    pub fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|e| SettingsError::Write {
                path: parent.to_path_buf(),
                source: e,
            })?;
        }
        let serialized = toml::to_string_pretty(self).map_err(|e| SettingsError::Serialize {
            message: e.to_string(),
        })?;
        write_atomically(path, serialized.as_bytes())
    }

    /// Resolve the default path for the main settings file under the
    /// OS config dir. Errors only if `directories` can't resolve a
    /// home directory at all (very rare — sandboxed cron-ish envs).
    pub fn default_path() -> Result<PathBuf> {
        // FFM-M21 — under portable mode this resolves beside the binary
        // instead of the OS config dir.
        Ok(portable::config_root()?.join("settings.toml"))
    }
}

pub(crate) fn project_dirs() -> Result<directories::ProjectDirs> {
    directories::ProjectDirs::from("dev", "freally", "freally-file-manager")
        .ok_or(SettingsError::NoConfigDir)
}

// ---------------------------------------------------------------------
// General
// ---------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct GeneralSettings {
    /// BCP-47 locale code (`"en"`, `"fr"`, `"pt-BR"`, …). Empty string
    /// means "auto-detect from the OS" — the UI layer resolves via
    /// `navigator.languages` / `LC_ALL` / `LANG`.
    pub language: String,
    pub theme: ThemePreference,
    /// Launch on OS startup. Phase 12 stores this flag; actual OS
    /// registration (Windows Run key, macOS LoginItems, Linux
    /// autostart .desktop) lands in Phase 14.
    pub start_with_os: bool,
    pub single_instance: bool,
    /// Close to tray rather than exit. Stored flag; tray-icon wiring
    /// lands in Phase 14.
    pub minimize_to_tray: bool,
    /// How the UI surfaces per-file errors raised by the engine.
    /// `Modal` (default) is a blocking alert dialog — right for
    /// single-file copies where one failure means "stop and tell me".
    /// `Drawer` is a non-blocking corner panel — right for big trees
    /// with many expected errors (permission issues on a profile
    /// migration) where modal-every-error is punishing. The collision
    /// prompt is always modal; only error prompts honour this toggle.
    pub error_display_mode: ErrorDisplayMode,
    /// Register a system-wide hotkey that reads files from the OS
    /// clipboard and pipes them through Freally File Manager's staging dialog.
    /// Enabled by default because it costs nothing until the user
    /// presses the combo — no pasteboard polling, no permission asks.
    pub paste_shortcut_enabled: bool,
    /// The hotkey combo for the paste-via-Copy-That feature. Tauri's
    /// `global-shortcut` plugin parses this string directly — see
    /// <https://v2.tauri.app/plugin/global-shortcut/> for the grammar.
    /// `CmdOrCtrl` resolves to Cmd on macOS, Ctrl on Windows / Linux.
    pub paste_shortcut: String,
    /// Background task that polls the OS clipboard every ~500 ms and
    /// surfaces a toast when files appear, hinting the user can press
    /// the paste hotkey. Opt-in — polling is cheap but not free, and
    /// users who prefer zero background work keep the default `false`.
    pub clipboard_watcher_enabled: bool,
    /// Phase 20 — when `true`, the resume modal is skipped and any
    /// unfinished jobs detected at startup are silently re-enqueued.
    /// Phase 42 follow-up: default flipped to `true` per user
    /// directive. Most users want crash-resume to "just work"; the
    /// modal-on-first-launch added friction without payoff. Users
    /// who prefer a prompt can flip it back via Settings -> General.
    pub auto_resume_interrupted: bool,
    /// Phase 37 follow-up #2 — has the user dismissed the
    /// first-launch "install the Freally File Manager mobile companion PWA"
    /// modal? Default `false` — fresh installs see the modal once
    /// and either pair a phone or click "Maybe later" (which flips
    /// this to `true` so the modal doesn't reappear). Re-pairing
    /// from Settings → Mobile is always available regardless.
    pub mobile_onboarding_dismissed: bool,
    /// Roadmap 17.5e — the family's interface sounds: a modal opening
    /// and closing, a drawer shown and hidden, each exactly as long as
    /// its move. On by default; only this switch silences them.
    pub interface_sounds: bool,
    /// Their volume, 0 to 100.
    pub interface_sounds_volume: u8,
    /// How many jobs run at once; the others wait, queued, in order
    /// (owner, 2026-11-17: "it only does one at a time"). 0: no limit.
    pub jobs_at_once: u8,
}

/// Settings ▸ Accessibility (the owner, 2026-12-04: really good accessibility
/// in every app). The ids are the UI kit's (`ui-kit/a11y.js`), which applies
/// them; a group of its own, so its tab's Restore Defaults touches only these.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct AccessibilitySettings {
    /// `none`, `red-green`, `blue-yellow` or `mono`: repaints every colour
    /// that carries a meaning.
    pub color_vision: String,
    /// `system` follows the OS's increased-contrast setting; `normal`; `high`.
    pub contrast: String,
    /// `system` follows the OS's reduced-motion setting; `on` reduces; `off` doesn't.
    pub reduce_motion: String,
    /// The whole interface's size, 100 to 200 (%).
    pub text_size: u16,
}

impl Default for AccessibilitySettings {
    fn default() -> Self {
        Self {
            color_vision: "none".to_string(),
            contrast: "system".to_string(),
            reduce_motion: "system".to_string(),
            text_size: 100,
        }
    }
}

const COLOR_VISIONS: [&str; 4] = ["none", "red-green", "blue-yellow", "mono"];
const CONTRASTS: [&str; 3] = ["system", "normal", "high"];
const MOTIONS: [&str; 3] = ["system", "on", "off"];

impl AccessibilitySettings {
    /// Within the kit's choices: an id it doesn't know goes back to its
    /// default, the size within 100-200 %.
    pub fn clean(&mut self) {
        let defaults = Self::default();
        if !COLOR_VISIONS.contains(&self.color_vision.as_str()) {
            self.color_vision = defaults.color_vision;
        }
        if !CONTRASTS.contains(&self.contrast.as_str()) {
            self.contrast = defaults.contrast;
        }
        if !MOTIONS.contains(&self.reduce_motion.as_str()) {
            self.reduce_motion = defaults.reduce_motion;
        }
        self.text_size = self.text_size.clamp(100, 200);
    }
}

impl Default for GeneralSettings {
    fn default() -> Self {
        Self {
            language: String::new(),
            theme: ThemePreference::Auto,
            start_with_os: false,
            single_instance: true,
            minimize_to_tray: false,
            error_display_mode: ErrorDisplayMode::Modal,
            paste_shortcut_enabled: true,
            paste_shortcut: defaults::DEFAULT_PASTE_SHORTCUT.to_string(),
            clipboard_watcher_enabled: false,
            // Phase 42 - default flipped to true per user directive
            // so fresh installs auto-resume any unfinished journal
            // jobs at startup without prompting.
            auto_resume_interrupted: true,
            mobile_onboarding_dismissed: false,
            interface_sounds: true,
            interface_sounds_volume: 70,
            jobs_at_once: 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemePreference {
    #[default]
    Auto,
    Light,
    Dark,
}

/// How error prompts appear. See `GeneralSettings::error_display_mode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ErrorDisplayMode {
    /// Full-screen alert dialog with a dark backdrop; blocks the app
    /// until the user picks an action.
    #[default]
    Modal,
    /// Corner panel; non-blocking, no backdrop. The queue keeps
    /// advancing while the user triages.
    Drawer,
}

impl ErrorDisplayMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Modal => "modal",
            Self::Drawer => "drawer",
        }
    }
}

// ---------------------------------------------------------------------
// Transfer
// ---------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct TransferSettings {
    /// Copy-loop buffer size in bytes. Clamped by the engine to
    /// `freally-core`'s `[MIN_BUFFER_SIZE, MAX_BUFFER_SIZE]` window
    /// — we don't import that crate here just for the constants, so
    /// the clamp lives in `TransferSettings::effective_buffer_size`
    /// mirroring the engine's behaviour.
    pub buffer_size_bytes: usize,
    pub verify: VerifyChoice,
    pub concurrency: ConcurrencyChoice,
    pub reflink: ReflinkPreference,
    pub fsync_on_close: bool,
    pub preserve_timestamps: bool,
    pub preserve_permissions: bool,
    /// Preserve filesystem ACLs (NTFS SACL / POSIX.1e ACLs). Phase 12
    /// stores the flag; the `copy_file` engine does not yet consume
    /// it — landing alongside the Phase 14 "advanced features" work.
    pub preserve_acls: bool,
    /// Phase 14 — minimum free space to leave on the destination
    /// volume, in bytes. `0` disables the guard (engine never stops
    /// mid-tree on size grounds). When `> 0`, the engine re-checks
    /// the destination's free bytes before starting each file and
    /// halts cleanly (emitting a `TreeStopped` event with the count
    /// of files actually written) if completing the next file would
    /// push the volume below this reserve. A preflight check in the
    /// UI surfaces the shortfall before the engine even starts.
    pub reserve_free_space_bytes: u64,
    /// Phase 19b — what the engine does when a source file is
    /// exclusively locked by another process.
    ///
    /// Mirrors `freally_core::LockedFilePolicy`. Kept as a separate
    /// enum here so this crate stays free of a `freally-core`
    /// dependency; the Tauri bridge translates at enqueue time.
    pub on_locked: LockedFilePolicyChoice,
    /// Phase 23 — preserve source sparseness on the destination.
    ///
    /// When `true` (the default), `CopyOptions::preserve_sparseness`
    /// is set at enqueue time and the engine's sparse pathway copies
    /// only the allocated extents. `false` forces a dense copy even
    /// when the source has holes — useful when the user needs the
    /// destination to be fully allocated (e.g. latency-sensitive VM
    /// disks where on-demand allocation hurts first-write cost).
    pub preserve_sparseness: bool,
    /// Phase 13c — force the parallel multi-chunk copy path (Windows).
    ///
    /// `false` (the default) leaves strategy selection to the engine's
    /// topology gate: parallel chunks auto-engage only on multi-queue
    /// arrays (RAID / SMB / iSCSI), never on a single SSD/NVMe. `true`
    /// forces `CopyStrategy::ParallelChunks` for every copy — an EXPERT
    /// override for striped / RAID / network destinations; it REGRESSES
    /// a single SSD/NVMe (−25%/−76%), so it stays off unless opted in.
    #[serde(default)]
    pub force_parallel_chunks: bool,
    /// Phase 24 — security-metadata preservation. Master toggle for
    /// the entire metadata pass; when `false`, none of the per-stream
    /// flags below have any effect because the engine never enters
    /// the `meta_ops.transfer` path.
    pub preserve_security_metadata: bool,
    /// Phase 24 — preserve the Windows Mark-of-the-Web stream
    /// (`Zone.Identifier` ADS) that SmartScreen / Office Protected
    /// View key off. Security-sensitive: turning this off lets a
    /// downloaded executable shed its origin marker on copy.
    pub preserve_motw: bool,
    /// Phase 24 — preserve POSIX ACLs and the broader xattr surface
    /// (`user.*` / `system.posix_acl_*` / `trusted.*`). The
    /// `system.posix_acl_*` entries also flow through
    /// `MetaSnapshot::posix_acl` so the UI can render them.
    pub preserve_posix_acls: bool,
    /// Phase 24 — preserve the `security.selinux` xattr (Mandatory
    /// Access Control label). Required for daemons running under
    /// SELinux confined contexts to keep accessing the file after
    /// the copy.
    pub preserve_selinux_contexts: bool,
    /// Phase 24 — preserve macOS resource forks
    /// (`<file>/..namedfork/rsrc` + `com.apple.ResourceFork` xattr)
    /// and Finder info (`com.apple.FinderInfo` — color tags, Carbon
    /// metadata).
    pub preserve_resource_forks: bool,
    /// Phase 24 — when the destination filesystem can't accept the
    /// foreign metadata streams (e.g. macOS resource fork landing on
    /// a Linux ext4 share, Windows ADS on a FAT32 USB), serialise
    /// them into an `._<filename>` AppleDouble sidecar so the data
    /// survives the trip. Default ON; only meaningful when
    /// `preserve_security_metadata` is also ON.
    pub appledouble_fallback: bool,
    /// Phase 38 — destination dedup ladder mode. Wire string
    /// mirrors `freally_platform::DedupMode`:
    /// `"auto-ladder" | "reflink-only" | "hardlink-aggressive" | "off"`.
    /// Default `"off"` — the engine takes its regular `copy_file`
    /// path until the user opts in to the ladder. Stored as a
    /// stringly-typed field so this crate stays free of a
    /// `freally-platform` dep edge.
    pub dedup_mode: String,
    /// Phase 38 — when the dedup ladder reaches the hardlink leg,
    /// what files does it apply to? Wire string mirrors
    /// `freally_platform::HardlinkPolicy`:
    /// `"never" | "read-only-only" | "always"`. Default
    /// `"read-only-only"` — hardlinks share state, so the safe
    /// default only hardlinks files the user already marked
    /// read-only.
    pub dedup_hardlink_policy: String,
    /// Phase 38 — opt-in pre-pass dedup scan. When `true`, the
    /// runner BLAKE3-hashes both the source + destination trees
    /// in parallel before kicking off the copy and surfaces a
    /// modal proposing per-file hardlink / reflink / skip actions
    /// for content that's already at the destination. Defaults to
    /// `false` because hashing two trees adds I/O the user hasn't
    /// asked for unless they want it.
    pub dedup_prescan: bool,
    /// Phase 42 — opt-in paranoid post-write verification.
    ///
    /// When `true`, the engine re-hashes the destination after the
    /// byte copy completes (in addition to the streaming
    /// [`verify`](Self::verify) checksum captured during read) so a
    /// silent disk corruption between write + close is caught before
    /// the job is marked successful. Defaults to `false` because the
    /// extra read pass roughly doubles destination I/O and the
    /// in-stream verify already covers the common-case "bytes left
    /// the source intact" check.
    ///
    /// Mirrors the `paranoid_verify` field on
    /// `freally_core::CopyOptions` (Phase 42 engine knob); the
    /// settings → engine bridge in the Tauri runner reads this flag
    /// when constructing the per-job `CopyOptions`.
    #[serde(default)]
    pub paranoid_verify: bool,
    /// Phase 42 — number of times the engine retries opening a
    /// source file that returns a sharing-violation
    /// (Windows `ERROR_SHARING_VIOLATION` / Linux `EBUSY`) before
    /// surfacing the error to the [`on_locked`](Self::on_locked)
    /// policy. Mirrors the `sharing_violation_retries` field on
    /// `freally_core::CopyOptions`. Default `3` matches the engine's
    /// historical short-loop behaviour.
    #[serde(default = "defaults::default_sharing_violation_retries")]
    pub sharing_violation_retries: u32,
    /// Phase 42 — base delay (milliseconds) for the exponential
    /// backoff between sharing-violation retries. The engine doubles
    /// this on each subsequent attempt up to
    /// [`sharing_violation_retries`](Self::sharing_violation_retries)
    /// total tries. Mirrors `sharing_violation_base_delay_ms` on
    /// `freally_core::CopyOptions`. Default `50` ms matches the
    /// engine's historical timing.
    #[serde(default = "defaults::default_sharing_violation_base_delay_ms")]
    pub sharing_violation_base_delay_ms: u64,
    /// FFM-M23 — what to do when a source file changes underneath a
    /// copy. Defaults to [`SourceStabilityChoice::Warn`]: the torn copy
    /// is reported and marked, but not deleted or retried behind the
    /// user's back.
    #[serde(default)]
    pub source_stability: SourceStabilityChoice,
}

/// FFM-M23 — policy for a source file that changed while it was being
/// read.
///
/// Verify-against-a-running-source cannot see this: re-hashing the
/// source after the copy compares the *new* source against the
/// destination, so a file rewritten mid-read hashes equal to whatever
/// landed and the torn copy passes. Only re-stat'ing size + mtime
/// across the read pass closes that window.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SourceStabilityChoice {
    /// Do not re-stat. Fastest; matches pre-FFM-M23 behaviour.
    Off,
    /// Record the mismatch, mark the item, and keep going.
    #[default]
    Warn,
    /// Copy the file again once, then fall back to `Warn` if the
    /// source is still moving.
    Recopy,
    /// Fail the item with a distinct error class.
    Fail,
}

impl SourceStabilityChoice {
    /// Stable wire name — used by the IPC DTO and the settings TOML.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Warn => "warn",
            Self::Recopy => "recopy",
            Self::Fail => "fail",
        }
    }

    /// Parse a wire name; anything unknown falls back to the default
    /// rather than erroring, matching how every other choice enum here
    /// treats a value written by a newer build.
    pub fn from_wire(s: &str) -> Self {
        match s {
            "off" => Self::Off,
            "recopy" => Self::Recopy,
            "fail" => Self::Fail,
            _ => Self::Warn,
        }
    }
}

impl Default for TransferSettings {
    fn default() -> Self {
        Self {
            buffer_size_bytes: defaults::DEFAULT_BUFFER_SIZE,
            verify: VerifyChoice::Off,
            concurrency: ConcurrencyChoice::Auto,
            reflink: ReflinkPreference::Prefer,
            fsync_on_close: false,
            preserve_timestamps: true,
            preserve_permissions: true,
            preserve_acls: false,
            reserve_free_space_bytes: 0,
            on_locked: LockedFilePolicyChoice::default(),
            preserve_sparseness: true,
            force_parallel_chunks: false,
            preserve_security_metadata: true,
            preserve_motw: true,
            preserve_posix_acls: true,
            preserve_selinux_contexts: true,
            preserve_resource_forks: true,
            appledouble_fallback: true,
            dedup_mode: "off".into(),
            dedup_hardlink_policy: "read-only-only".into(),
            dedup_prescan: false,
            paranoid_verify: false,
            sharing_violation_retries: defaults::default_sharing_violation_retries(),
            sharing_violation_base_delay_ms: defaults::default_sharing_violation_base_delay_ms(),
            source_stability: SourceStabilityChoice::default(),
        }
    }
}

/// Phase 19b — mirror of `freally_core::LockedFilePolicy`.
///
/// `Ask` is the default so first-run users see the prompt once and can
/// opt into per-volume remember; subsequent runs honour the user's
/// choice without re-asking.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LockedFilePolicyChoice {
    /// Ask the user the first time per volume. Remembered choice
    /// (Skip / Retry / Snapshot) stored under
    /// `TransferSettings::volume_snapshot_prefs` (added in the
    /// per-volume remember follow-up).
    #[default]
    Ask,
    /// Short exponential backoff inside the engine; on exhaustion,
    /// surface the sharing-violation error. Pre-Phase-19b behaviour.
    Retry,
    /// Skip locked files after the retry loop exhausts.
    Skip,
    /// Fall through to a filesystem snapshot (VSS / ZFS / Btrfs / APFS).
    Snapshot,
}

impl LockedFilePolicyChoice {
    /// Stable wire string the Tauri bridge uses to round-trip the
    /// setting across the IPC boundary.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Ask => "ask",
            Self::Retry => "retry",
            Self::Skip => "skip",
            Self::Snapshot => "snapshot",
        }
    }

    /// Parse the wire string. Unknown values fall back to `Ask` to
    /// keep forward-compatibility: an older binary reading a settings
    /// file written by a newer one won't panic on a variant it
    /// doesn't know.
    pub fn from_wire(s: &str) -> Self {
        match s {
            "retry" => Self::Retry,
            "skip" => Self::Skip,
            "snapshot" => Self::Snapshot,
            _ => Self::Ask,
        }
    }
}

impl TransferSettings {
    /// Clamp `buffer_size_bytes` to the engine's `[MIN, MAX]` range.
    /// Mirrors `freally_core::options::{MIN_BUFFER_SIZE, MAX_BUFFER_SIZE}`.
    /// See `defaults.rs` for the constants; keep in sync if the
    /// engine relaxes its bounds.
    pub fn effective_buffer_size(&self) -> usize {
        self.buffer_size_bytes
            .clamp(defaults::MIN_BUFFER_SIZE, defaults::MAX_BUFFER_SIZE)
    }
}

/// Verify algorithm selection. Mirrors `freally_hash::HashAlgorithm`
/// plus an explicit `Off` variant. We keep a separate enum here so
/// this crate doesn't depend on `freally-hash`.
///
/// **Default UX note**: this enum defaults to [`Off`](Self::Off) while
/// [`LockedFilePolicyChoice`] defaults to
/// [`Ask`](LockedFilePolicyChoice::Ask). The asymmetry is intentional —
/// see the doc comment on [`Off`](Self::Off) for the reasoning. Don't
/// "fix" it without re-reading that note first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VerifyChoice {
    /// `Off` is the intentional default; verification is opt-in
    /// because it doubles destination I/O (the engine has to re-read
    /// every byte it just wrote to compute the post-write hash).
    /// Users who care about silent-corruption resilience can flip
    /// this to a hash family of their choice; everyone else gets the
    /// fast path. This is the opposite stance from
    /// [`LockedFilePolicyChoice`], which defaults to
    /// [`Ask`](LockedFilePolicyChoice::Ask) — locked files are an
    /// uncommon-but-correctness-critical event the user should
    /// always be aware of, while verification is a cost-benefit
    /// trade-off the user is best placed to make per-job.
    #[default]
    Off,
    Crc32,
    Md5,
    Sha1,
    Sha256,
    Sha512,
    XxHash3_64,
    XxHash3_128,
    Blake3,
}

/// Concurrency strategy for `copy_tree` / `move_tree`. `Auto` hands
/// control to `freally_platform::recommend_concurrency`; `Manual`
/// caps at 16 (the Phase 6 heuristic's observed ceiling before
/// diminishing returns on SSDs).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ConcurrencyChoice {
    #[default]
    Auto,
    Manual(u8),
}

impl ConcurrencyChoice {
    /// Resolved worker count given the platform recommendation.
    /// `Auto` returns `auto_hint`; `Manual(n)` clamps to `[1, 16]`.
    pub fn resolved(&self, auto_hint: u8) -> u8 {
        match self {
            Self::Auto => auto_hint,
            Self::Manual(n) => (*n).clamp(1, 16),
        }
    }
}

/// Reflink / OS-native fast-path preference. Maps 1-to-1 onto
/// `freally_core::CopyStrategy`: `Prefer → Auto`, `Avoid → NoReflink`,
/// `Disabled → AlwaysAsync`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReflinkPreference {
    /// Try reflink first, then OS-native copy, then async loop.
    #[default]
    Prefer,
    /// Skip reflink but still use OS-native fast paths.
    Avoid,
    /// Disable every fast path — always use the async byte-by-byte engine.
    Disabled,
}

// ---------------------------------------------------------------------
// Shell
// ---------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct ShellSettings {
    /// Register the OS context-menu entries (right-click → "Copy with
    /// Freally File Manager"). Phase 7 ships the actual COM / Finder Sync / GIO
    /// wiring; Phase 12 adds a user-level on/off flag that the
    /// installer respects on first run and subsequent launches honour.
    pub context_menu_enabled: bool,
    /// Windows-only. When on, the COM copy-hook intercepts Explorer's
    /// default Ctrl+C / Ctrl+V / drag-copy verb and routes it into
    /// Freally's queue (FFM-M01). The Tauri shell applies/reverts the
    /// `HKCU\…\*\shell\copy` override to match this flag; a fresh
    /// install ships it off.
    pub intercept_default_copy: bool,
    /// Show an OS notification when a job completes.
    pub notify_on_completion: bool,
    /// Who copies what is pasted from Explorer ("Paste with Freally File
    /// Manager", or a paste the default copy handler catches): ask each
    /// time, always Freally, or always Windows' own copy.
    pub paste_engine: PasteEngine,
    /// The first start has asked who copies Explorer's pastes (Freally as
    /// the default copy handler, or ask every time). Asked once; after that
    /// only Settings changes it.
    pub copy_handler_asked: bool,
    /// With Freally the default copy handler: only while Scroll Lock is
    /// off (on, Windows copies), as TeraCopy offers.
    pub copy_handler_scroll_lock: bool,
}

impl Default for ShellSettings {
    fn default() -> Self {
        Self {
            context_menu_enabled: true,
            intercept_default_copy: false,
            notify_on_completion: true,
            paste_engine: PasteEngine::Ask,
            copy_handler_asked: false,
            copy_handler_scroll_lock: false,
        }
    }
}

/// Who copies a paste that comes from Explorer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PasteEngine {
    /// Show the chooser: Freally, Windows, or more options.
    #[default]
    Ask,
    /// Freally's verified copy, without asking.
    Freally,
    /// Windows' own plain copy, without asking.
    Windows,
}

impl PasteEngine {
    /// The wire name the interface uses.
    pub fn as_str(self) -> &'static str {
        match self {
            PasteEngine::Ask => "ask",
            PasteEngine::Freally => "freally",
            PasteEngine::Windows => "windows",
        }
    }

    /// From the wire name; anything unknown asks.
    pub fn from_wire(s: &str) -> Self {
        match s {
            "freally" => PasteEngine::Freally,
            "windows" => PasteEngine::Windows,
            _ => PasteEngine::Ask,
        }
    }
}

// ---------------------------------------------------------------------
// Secure delete
// ---------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct SecureDeleteSettings {
    pub method: ShredMethodChoice,
    /// Require a second confirmation before shred on non-empty
    /// selections. Defaults to ON — irreversible action deserves the
    /// two-step.
    pub confirm_twice: bool,
}

impl Default for SecureDeleteSettings {
    fn default() -> Self {
        Self {
            method: ShredMethodChoice::DoD3Pass,
            confirm_twice: true,
        }
    }
}

/// FFM-M03 — trash-aware delete + move-to-trash safety nets. All
/// opt-in so existing workflows are unchanged until the user turns
/// one on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct SafetySettings {
    /// Ask before sending a selection to the OS trash. On by default —
    /// delete is reversible via trash, but a stray keypress shouldn't
    /// silently move files.
    pub confirm_trash_delete: bool,
    /// When a move job would unlink its source after a verified copy,
    /// send that source to the OS trash instead — a recoverable move.
    pub move_source_to_trash: bool,
}

impl Default for SafetySettings {
    fn default() -> Self {
        Self {
            confirm_trash_delete: true,
            move_source_to_trash: false,
        }
    }
}

/// Mirrors `freally_secure_delete::ShredMethod`. Kept separate so
/// this crate doesn't depend on the secure-delete crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ShredMethodChoice {
    Zero,
    Random,
    #[default]
    DoD3Pass,
    DoD7Pass,
    Gutmann,
    Nist80088,
}

// ---------------------------------------------------------------------
// Advanced
// ---------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct AdvancedSettings {
    pub log_level: LogLevel,
    /// Always `false`. The field exists so the TOML surface carries
    /// it explicitly ("yes we thought about telemetry, and no, it
    /// never phones home") but there is no UI toggle and the Tauri
    /// layer asserts this stays off.
    #[serde(skip_deserializing)]
    pub telemetry: bool,
    pub error_policy: ErrorPolicyChoice,
    /// Days of history retained before auto-purge.
    ///
    /// Stored value `0` means "the user has not customised this
    /// setting" — it is **not** "never purge". The `history_purge`
    /// IPC call interprets `0` by falling back to its built-in
    /// 30-day default, so a fresh install with a default-constructed
    /// `Settings` still gets the 30-day rolling retention window the
    /// rest of the product assumes. To opt out of auto-purge entirely
    /// the user has to set an explicit large value (e.g. `36500` for
    /// "100 years"). The `0`-as-sentinel scheme is what keeps the
    /// settings TOML's "default-shaped" rows from accidentally
    /// pinning retention to something other than 30 days when the
    /// IPC call's default ever evolves.
    pub history_retention_days: u32,
    /// Override the SQLite database location. `None` = use
    /// `freally_history::History::default_path()` (OS data dir).
    pub database_path: Option<PathBuf>,
}

impl Default for AdvancedSettings {
    fn default() -> Self {
        Self {
            log_level: LogLevel::Info,
            telemetry: false,
            error_policy: ErrorPolicyChoice::Ask,
            history_retention_days: 0,
            database_path: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LogLevel {
    Off,
    Trace,
    Debug,
    #[default]
    Info,
    Warn,
    Error,
}

/// Mirrors `freally_core::ErrorPolicy`. Flattened for TOML round-
/// trip (the enum-with-fields variant serialises cleanly as a
/// nested table).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ErrorPolicyChoice {
    /// Stop on the first failure and ask the user.
    #[default]
    Ask,
    /// Record the failure and continue.
    Skip,
    /// Retry N times with a fixed backoff before falling through to Skip.
    RetryN { max_attempts: u8, backoff_ms: u64 },
    /// Cancel the whole tree on first failure.
    Abort,
}

// ---------------------------------------------------------------------
// Filters (Phase 14a)
// ---------------------------------------------------------------------

/// TOML-friendly mirror of `freally_core::FilterSet`.
///
/// Kept in this crate so `Settings` can round-trip cleanly without
/// pulling in a `freally-core` dependency; the Tauri bridge is
/// responsible for translating into `FilterSet` at enqueue time.
///
/// Date fields use Unix epoch seconds (signed — so pre-1970 mtimes
/// don't silently wrap); `None` means "no bound on that end of the
/// range". Size fields use `u64` bytes; `None` is unbounded.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct FilterSettings {
    /// Master toggle. When `false`, the whole filter set is treated
    /// as empty regardless of the lists below — this lets the user
    /// temporarily disable filtering without losing the configured
    /// patterns.
    pub enabled: bool,
    /// Include whitelist — if non-empty, a file must match at least
    /// one pattern to survive. Directories are not gated.
    pub include_globs: Vec<String>,
    /// Exclude blacklist — any match (file or directory) is pruned.
    pub exclude_globs: Vec<String>,
    pub min_size_bytes: Option<u64>,
    pub max_size_bytes: Option<u64>,
    pub min_mtime_unix_secs: Option<i64>,
    pub max_mtime_unix_secs: Option<i64>,
    pub skip_hidden: bool,
    pub skip_system: bool,
    pub skip_readonly: bool,
}

impl FilterSettings {
    /// True when there is nothing the engine needs to do — either
    /// the master switch is off or every field is at its default.
    /// The Tauri bridge skips compile/attach when this holds.
    ///
    /// Note on the "enabled-but-no-patterns" case: this method also
    /// returns `true` when `enabled == true` but every other field is
    /// at its default. The reasoning is that "filter on, no
    /// predicates configured" can never reject a file — the filter
    /// would accept everything, which is the same observable behaviour
    /// as the disabled state. Skipping compile/attach in that case
    /// avoids walking the filter pipeline for zero benefit.
    pub fn is_effectively_empty(&self) -> bool {
        !self.enabled
            || (self.include_globs.is_empty()
                && self.exclude_globs.is_empty()
                && self.min_size_bytes.is_none()
                && self.max_size_bytes.is_none()
                && self.min_mtime_unix_secs.is_none()
                && self.max_mtime_unix_secs.is_none()
                && !self.skip_hidden
                && !self.skip_system
                && !self.skip_readonly)
    }
}

// ---------------------------------------------------------------------
// Updater (Phase 15)
// ---------------------------------------------------------------------

/// Release channel the updater consumes manifests from. The channel
/// name is substituted into the endpoint URL (`{{channel}}`) so the
/// server can serve separate `stable.json` / `beta.json` manifests
/// from a single deployment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum UpdateChannel {
    #[default]
    Stable,
    Beta,
}

impl UpdateChannel {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Stable => "stable",
            Self::Beta => "beta",
        }
    }
}

/// Phase 15 — auto-update preferences and throttle state.
///
/// The updater hits `endpoints` once per launch (gated by the 24 h
/// `last_check_unix_secs` throttle) unless `auto_check` is off. When
/// a newer version is announced, the UI surfaces a notification and
/// offers to install-on-quit via Tauri's updater plugin. Signing
/// material lives in `tauri.conf.json` → `plugins.updater.pubkey`;
/// this struct intentionally carries no crypto material.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct UpdaterSettings {
    /// Master switch. `true` by default — silent check-on-launch is
    /// an expected part of a modern desktop app. `false` disables
    /// both the automatic launch check and the 24 h throttle; the
    /// user can still trigger a manual check from Settings.
    pub auto_check: bool,
    /// Release channel. `stable` by default; `beta` opts into
    /// pre-release manifests.
    pub channel: UpdateChannel,
    /// Unix epoch seconds of the last successful check. `0` means
    /// "never checked" and always lets the next launch check fire.
    /// Signed so a clock skew back to pre-1970 doesn't pin the
    /// throttle forever.
    pub last_check_unix_secs: i64,
    /// Version string the user actively dismissed ("skip this
    /// release"). While non-empty, the updater surfaces no banner
    /// for exactly that version — a newer version flips this back
    /// to empty on its own.
    pub dismissed_version: String,
    /// Minimum seconds between two automatic checks. Default is
    /// 86_400 (24 h). `0` disables the throttle — only useful for
    /// tests; the UI pins the setting at 24 h and offers no knob.
    pub check_interval_secs: u32,
}

impl Default for UpdaterSettings {
    fn default() -> Self {
        Self {
            auto_check: true,
            channel: UpdateChannel::Stable,
            last_check_unix_secs: 0,
            dismissed_version: String::new(),
            check_interval_secs: 86_400,
        }
    }
}

impl UpdaterSettings {
    /// True when `now` is far enough past `last_check_unix_secs` for
    /// the next automatic check to fire. `check_interval_secs == 0`
    /// degenerates to "always fire" (the test knob). A negative /
    /// zero `last_check` is treated as "never checked".
    pub fn due_for_check(&self, now_unix_secs: i64) -> bool {
        if self.check_interval_secs == 0 {
            return true;
        }
        if self.last_check_unix_secs <= 0 {
            return true;
        }
        let elapsed = now_unix_secs.saturating_sub(self.last_check_unix_secs);
        elapsed >= self.check_interval_secs as i64
    }
}

/// Phase 19a — disk-backed scan database preferences.
///
/// Every field is serialized with `#[serde(default)]` so an older
/// `settings.toml` missing the `[scan]` table loads with defaults
/// and a newer on-disk file with extra keys decodes cleanly on
/// pre-Phase-19a binaries (they drop the unknown keys).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct ScanSettings {
    /// Compute BLAKE3 content hashes while the enumerator streams
    /// entries into the DB. Off by default — hashing roughly doubles
    /// scan time on HDD storage; leave opt-in for users who need
    /// deterministic source hashes for the Phase 3 verify pipeline.
    pub hash_during_scan: bool,
    /// Override the on-disk location of `scan-<uuid>.db` and
    /// `main.db`. `None` keeps the default
    /// `<config-dir>/scans/`.
    pub database_path: Option<PathBuf>,
    /// Days a completed scan DB is retained before the background
    /// sweeper deletes it. `0` disables auto-cleanup. The default
    /// of 7 matches TeraCopy's retention window.
    pub auto_delete_after_days: u32,
    /// Hard cap on the number of scan DBs the sweeper keeps on
    /// disk. Older DBs are pruned past this count regardless of the
    /// age window. Default 50.
    pub max_scans_to_keep: u32,
}

impl Default for ScanSettings {
    fn default() -> Self {
        Self {
            hash_during_scan: false,
            database_path: None,
            auto_delete_after_days: 7,
            max_scans_to_keep: 50,
        }
    }
}

/// Phase 21 — bandwidth shaping preferences.
///
/// `mode` decides the shape's source of truth:
/// - `Off` → unlimited (engine runs at storage native speed).
/// - `Fixed { bytes_per_second }` → static cap.
/// - `Schedule` → time-of-day rules in `schedule_spec` drive
///   `Shape::set_rate` once per minute.
///
/// `auto_*` rules layer on top of the chosen mode: when the OS
/// reports the matching state, `Shape::set_rate` is called with the
/// rule's value (overriding the schedule for that minute). Phase
/// 21's `current_network_class` / `current_power_state` are stubbed
/// to "Unmetered / PluggedIn", so the auto rules persist but do
/// nothing on disk yet — the per-OS bridges land in Phase 31.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct NetworkSettings {
    pub mode: BandwidthMode,
    /// Used when `mode == Fixed`. Bytes per second; `0` is rejected
    /// upstream (the wire boundary) so it can't degrade silently
    /// into "off".
    pub fixed_bytes_per_second: u64,
    /// rclone-style schedule string, used when `mode == Schedule`.
    /// Empty = "no rules" (effectively unlimited).
    pub schedule_spec: String,
    pub auto_on_metered: AutoThrottleRule,
    pub auto_on_battery: AutoThrottleRule,
    pub auto_on_cellular: AutoThrottleRule,
}

impl Default for NetworkSettings {
    fn default() -> Self {
        Self {
            mode: BandwidthMode::Off,
            fixed_bytes_per_second: 0,
            schedule_spec: String::new(),
            auto_on_metered: AutoThrottleRule::Unchanged,
            auto_on_battery: AutoThrottleRule::Unchanged,
            auto_on_cellular: AutoThrottleRule::Unchanged,
        }
    }
}

/// `BandwidthMode` mirrors the three-way Settings-tab selector
/// "Off / fixed value / use schedule". Stored as a kebab-case
/// string in TOML so an older binary (no idea what `Schedule` is)
/// silently falls back to `Off`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BandwidthMode {
    /// Unlimited (engine ignores `Shape`). Default.
    #[default]
    Off,
    /// Fixed cap from `fixed_bytes_per_second`.
    Fixed,
    /// Time-of-day schedule from `schedule_spec`.
    Schedule,
}

impl BandwidthMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Fixed => "fixed",
            Self::Schedule => "schedule",
        }
    }
}

/// One row of the auto-throttle table — what the engine should do
/// when the OS reports the matching condition. `Unchanged` lets the
/// schedule / fixed cap apply unmodified; `Pause` makes Shape
/// effectively block (rate = 0); `Cap` overrides with a fixed cap.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "kind", content = "value")]
pub enum AutoThrottleRule {
    /// Don't override — the global mode (`Off` / `Fixed` / `Schedule`)
    /// stays authoritative for this condition. Default.
    #[default]
    Unchanged,
    /// Block the copy entirely while the condition holds. Translates
    /// to `Shape::set_rate(Some(ByteRate(0)))`.
    Pause,
    /// Cap to N bytes/s while the condition holds. Translates to
    /// `Shape::set_rate(Some(ByteRate(value)))`.
    Cap { bytes_per_second: u64 },
}

impl AutoThrottleRule {
    /// Stable wire string — `unchanged` / `pause` / `cap-NN`. The
    /// IPC layer uses a tagged DTO so cap values round-trip cleanly;
    /// this short form is the user-visible label.
    pub fn label(self) -> &'static str {
        match self {
            Self::Unchanged => "unchanged",
            Self::Pause => "pause",
            Self::Cap { .. } => "cap",
        }
    }
}

// ---------------------------------------------------------------------
// Sync (Phase 25)
// ---------------------------------------------------------------------

/// Top-level sync state: the list of configured pairs + the defaults
/// Phase 53 — non-text merge previews.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct MergeSettings {
    /// Opt in to decoded video thumbnails.
    ///
    /// Off by default and never bundled: this drives a binary the user
    /// installed themselves, which is what keeps ffmpeg's LGPL terms
    /// off this project entirely. Enabling it without ffmpeg present is
    /// not an error — the merge view falls back to the structural diff.
    pub ffmpeg_enabled: bool,
    /// Explicit ffmpeg path. Empty = search PATH.
    pub ffmpeg_path: String,
}

/// a new pair inherits when the user clicks "Add".
///
/// Mirrors `freally_sync::SyncPair` / `SyncMode` at the settings
/// boundary so this crate stays free of a `freally-sync` dependency;
/// the Tauri bridge translates the DTO at enqueue time.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct SyncSettings {
    /// All configured sync pairs. Each pair has its own state DB at
    /// `.freally-sync.db` under its left root by default; the path
    /// override is available when the DB needs to live elsewhere
    /// (read-only left root, shared NAS left root, etc).
    pub pairs: Vec<SyncPairConfig>,
    /// Default mode for a freshly-added pair.
    pub default_mode: SyncModeChoice,
    /// Default conflict-preservation suffix format. Reserved for a
    /// future phase that lets the user customise this; the engine
    /// reads it but the UI does not yet expose the knob.
    pub conflict_suffix_format: ConflictSuffixFormat,
    /// Phase 52 — decide conflicts with the three-tree state
    /// machine instead of the Phase 25 vector-clock matrix.
    ///
    /// Off by default. Both engines agree on every unambiguous
    /// case (see engine.rs's parity tests); this exists so the new
    /// one can be exercised on real pairs before it becomes the
    /// only one.
    #[serde(default)]
    pub tri_tree: bool,
    /// Host identifier for this device. Empty = "use the OS hostname
    /// at runtime". Override for fleet deployments where the OS
    /// hostname isn't a friendly label.
    pub host_label_override: String,
}

/// One configured pair.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct SyncPairConfig {
    /// Stable pair ID (UUID v4 string, generated when the pair is
    /// created). Used as the key in the IPC surface so a rename of
    /// `label` doesn't lose the on-disk DB association.
    pub id: String,
    /// User-visible label — "Documents ↔ NAS", "Photos ↔ Backup".
    pub label: String,
    /// Left-hand side absolute path.
    pub left: String,
    /// Right-hand side absolute path.
    pub right: String,
    /// Sync mode. Default is `TwoWay`.
    pub mode: SyncModeChoice,
    /// Optional override for the pair DB path. Empty → default
    /// `<left>/.freally-sync.db`.
    pub db_path_override: String,
    /// ISO-8601 last-run timestamp (UTC). Empty = "never run".
    pub last_run_at: String,
    /// Summary of the last run, for the pair row in the UI:
    /// `"+3 / −1 / !2"` = 3 copies, 1 delete, 2 conflicts.
    pub last_run_summary: String,
    /// Phase 26 — when `true`, enabling this pair starts a live
    /// filesystem watcher on `left` and re-syncs on every debounced
    /// change. Default `false` — live mirror is an explicit opt-in
    /// because it runs a background thread per watched pair.
    pub live_mirror: bool,
}

/// Mirror of `freally_sync::SyncMode`. Kept as a separate enum so
/// this crate has no engine dependency.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SyncModeChoice {
    #[default]
    TwoWay,
    MirrorLeftToRight,
    MirrorRightToLeft,
    ContributeLeftToRight,
}

impl SyncModeChoice {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::TwoWay => "two-way",
            Self::MirrorLeftToRight => "mirror-left-to-right",
            Self::MirrorRightToLeft => "mirror-right-to-left",
            Self::ContributeLeftToRight => "contribute-left-to-right",
        }
    }

    pub fn from_wire(s: &str) -> Self {
        match s {
            "mirror-left-to-right" => Self::MirrorLeftToRight,
            "mirror-right-to-left" => Self::MirrorRightToLeft,
            "contribute-left-to-right" => Self::ContributeLeftToRight,
            _ => Self::TwoWay,
        }
    }
}

/// Placeholder for a future per-pair conflict-suffix format
/// (`syncthing-style`, `timestamp-only`, `host-only`, etc).
/// Currently only the Syncthing-style default is implemented.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ConflictSuffixFormat {
    /// `name.sync-conflict-YYYYMMDD-HHMMSS-<host>.ext`. Default.
    #[default]
    Syncthing,
}

// ---------------------------------------------------------------------
// Phase 27 — chunk store
// ---------------------------------------------------------------------

/// Content-defined chunk store configuration.
///
/// Phase 49h — TOML mirror of `freally_chunk::RepoCompression`. Kebab
/// tagged-enum so it round-trips cleanly and an older binary falls back to
/// `off`. The bridge → `RepoCompression` lives in the Tauri/CLI layer
/// (this crate has no freally-chunk edge). `level` is the zstd level
/// (1..=22, clamped downstream).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "kebab-case")]
pub enum RepoCompressionSettings {
    /// Never compress (default; pre-49h behaviour).
    #[default]
    Off,
    /// Try zstd at `level`; keep it only when it wins.
    Auto {
        /// zstd level (1..=22).
        level: i32,
    },
    /// Compress every chunk at `level` (raw fallback if not smaller).
    Always {
        /// zstd level (1..=22).
        level: i32,
    },
}

/// The chunk store is always optional — Freally File Manager works identically
/// with it disabled. When enabled, every copy ingests its source
/// files into the store so that (a) a retry of the same copy only
/// re-writes the chunks that actually changed, and (b) within one
/// job, files that share content blocks store those blocks once.
/// The moonshot Phases 49–51 extend the same store for backup + P2P
/// sync + encrypted collaboration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct ChunkStoreSettings {
    /// Master toggle. Default `false` — opt-in so new users don't
    /// pay the disk cost of a chunk store they might not need.
    pub enabled: bool,
    /// Absolute path to the chunk-store root. Empty string = "use
    /// `freally_chunk::default_chunk_store_path` at runtime", which
    /// resolves to `<data-dir>/chunks/` under the Freally File Manager project
    /// dir.
    pub location_override: String,
    /// Phase 50g — name of a configured cloud remote
    /// (`RemoteSettings::backends[].name`) that holds this repository's
    /// pack objects. Empty = a plain local store, the default.
    ///
    /// The store still appends to a local staging pack and uploads it
    /// as one object on rollover, so a slow link costs one request per
    /// pack rather than one per chunk.
    #[serde(default)]
    pub remote_backend: String,
    /// Phase 50g — directory for the read-through pack cache used when
    /// `remote_backend` is set. Empty = `<store-root>/cache`.
    #[serde(default)]
    pub remote_cache_dir: String,
    /// Maximum store size in bytes. `0` disables the cap (unbounded).
    /// The default of 20 GiB is generous enough to hold a few
    /// full-disk backups' worth of chunks on a typical workstation.
    pub max_size_bytes: u64,
    /// Prune chunks that haven't been referenced for this many days.
    /// `0` disables pruning. Default 60 days.
    pub prune_older_than_days: u32,
    /// Phase 49b — record a `Copy` snapshot in the unified
    /// [`Repository`](freally_chunk::Repository) timeline after every
    /// successful copy/move job, so the Library tab's Snapshots view and
    /// the dedup hero include copies (not just versions/backups). Default
    /// `false`: recording re-reads the destination to compute manifests,
    /// a cost the user opts into.
    pub snapshot_on_copy: bool,
    /// Phase 49b — record a `Sync` snapshot of just the files a sync
    /// round actually changed (cheap — only touched files are re-read).
    /// Default `false`.
    pub snapshot_on_sync: bool,
    /// Phase 49b — before the copy engine overwrites an existing
    /// destination file, capture its current contents as a `Version`
    /// snapshot in the unified timeline (the previously-deferred Phase 42
    /// snapshot-on-overwrite hook). Default `false`: this re-reads + chunks
    /// the old file on the copy hot path, a cost the user opts into.
    pub snapshot_on_overwrite: bool,
    /// Phase 49h — at-rest chunk compression policy. Default `Off`. Applied
    /// when the repository is opened (a change takes effect on next launch);
    /// existing chunks are never rewritten (dedup-by-hash).
    pub compression: RepoCompressionSettings,
}

impl Default for ChunkStoreSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            location_override: String::new(),
            remote_backend: String::new(),
            remote_cache_dir: String::new(),
            // 20 GiB.
            max_size_bytes: 20 * 1024 * 1024 * 1024,
            prune_older_than_days: 60,
            snapshot_on_copy: false,
            snapshot_on_sync: false,
            snapshot_on_overwrite: false,
            compression: RepoCompressionSettings::Off,
        }
    }
}

// ---------------------------------------------------------------------
// Phase 49c — backup sources
// ---------------------------------------------------------------------

/// Backup sources: the folders the user has designated for on-demand
/// snapshotting into the unified repository. Mirrors [`SyncSettings`] —
/// a flat list keyed by stable UUID so a label edit never loses the
/// timeline association.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct BackupSettings {
    /// All configured backup sources.
    pub sources: Vec<SourceConfig>,
}

/// One configured backup source.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct SourceConfig {
    /// Stable UUID-v4 id (the IPC key; survives label edits).
    pub id: String,
    /// User-visible label ("Documents", "Photos 2025").
    pub label: String,
    /// Absolute path of the folder to back up.
    pub path: String,
    /// Exclude globs (gitignore-ish), matched against the relpath.
    pub exclude_globs: Vec<String>,
    /// ISO-8601 last successful run (UTC). Empty = never.
    pub last_run_at: String,
    /// Snapshot id of the last successful run, for "view in timeline".
    pub last_snapshot_id: Option<u64>,
    /// Phase 49e — retention policy applied to THIS source's snapshots
    /// after each run (and on demand via "Prune now"). Default
    /// [`RetentionSettings::KeepAll`] so existing sources never start
    /// silently deleting history on upgrade.
    pub retention: RetentionSettings,
    /// Phase 49f — auto-run schedule spec (`""` / `@hourly` / `@daily` /
    /// `@weekly` / `M H * * *`). Empty = manual-only. Parsed by
    /// `freally_shape::BackupSchedule`.
    pub schedule: String,
    /// Phase 49f — whether the schedule auto-runs on the minute tick. A
    /// disabled source is still runnable on demand. Default `false`.
    pub enabled: bool,
    /// Phase 49g — include-glob whitelist (empty = capture everything not
    /// excluded). Matched against source-root-relative paths.
    pub include_globs: Vec<String>,
    /// Phase 49g — skip dotfiles / Windows hidden-attribute files.
    pub skip_hidden: bool,
}

/// TOML/JSON mirror of `freally_core::versioning::RetentionPolicy`
/// (Phase 49e). Kebab-tagged so it round-trips cleanly and an older
/// binary that doesn't recognise a variant falls back to `keep-all`.
///
/// This crate deliberately has no `freally-core` / `freally-chunk`
/// edge (it stays a leaf), so the bridge to the real `RetentionPolicy`
/// lives in the Tauri/CLI layer — exactly like the existing
/// `RetentionPolicyDto`. `KeepAll` maps to `RetentionPolicy::None`
/// (renamed in the UI vocabulary because "Keep all" reads clearer than
/// "None").
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum RetentionSettings {
    /// Keep every snapshot of this source forever.
    #[default]
    KeepAll,
    /// Keep the `n` newest snapshots; prune the rest.
    LastN {
        /// Number of newest snapshots to retain.
        n: u32,
    },
    /// Prune snapshots older than `days` days.
    OlderThanDays {
        /// Age cutoff in days.
        days: u32,
    },
    /// Grandfather-Father-Son rolling retention — keep the newest per
    /// hour / day / week / month bucket up to each count.
    Gfs {
        /// Newest-per-hour buckets to keep.
        hourly: u32,
        /// Newest-per-day buckets to keep.
        daily: u32,
        /// Newest-per-week buckets to keep.
        weekly: u32,
        /// Newest-per-month buckets to keep.
        monthly: u32,
    },
}

// ---------------------------------------------------------------------
// Phase 28 — tray-resident Drop Stack
// ---------------------------------------------------------------------

/// Drop Stack preferences.
///
/// The Drop Stack itself (the list of staged paths) is persisted in
/// a separate `dropstack.json` file under the same config dir —
/// this struct holds only the UI knobs that govern the tray icon +
/// window behaviour, which belong with every other Settings
/// category.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct DropStackSettings {
    /// Show the tray icon on app start. Default `true` — Freally File Manager
    /// has had a tray icon since Phase 16; the Drop Stack-specific
    /// menu items extend the existing tray surface.
    pub show_tray_icon: bool,
    /// Pin the Drop Stack window always-on-top. Default `false`;
    /// power users flip this on so the window floats over their
    /// source applications while they drag.
    pub always_on_top: bool,
    /// Open the Drop Stack window automatically on app start.
    /// Default `false` — the window is lazy until the user clicks
    /// the tray icon or the "Drop Stack" menu entry.
    pub open_on_start: bool,
    /// Last-known window geometry. `None` = "let Tauri pick"
    /// (720×480 default). Phase 28 persists whatever Tauri reports
    /// on `CloseRequested` so the user's preferred size + position
    /// survive restarts.
    pub window_bounds: Option<DropStackBounds>,
}

impl Default for DropStackSettings {
    fn default() -> Self {
        Self {
            show_tray_icon: true,
            always_on_top: false,
            open_on_start: false,
            window_bounds: None,
        }
    }
}

/// Drop Stack window geometry. Coordinates are logical (Tauri's
/// default). The `monitor` field is a stable identifier so moving
/// the window across monitors doesn't make the next open show up
/// off-screen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct DropStackBounds {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    /// Monitor label (OS-provided) the window was last positioned
    /// on. Empty string = "unknown"; the app falls back to the
    /// primary monitor.
    pub monitor: String,
}

impl Default for DropStackBounds {
    fn default() -> Self {
        Self {
            x: 100,
            y: 100,
            width: 380,
            height: 520,
            monitor: String::new(),
        }
    }
}

// ---------------------------------------------------------------------
// Phase 29 — drag-and-drop polish
// ---------------------------------------------------------------------

/// Drag-and-drop UX preferences.
///
/// Governs Phase 29's spring-loaded folders, drag thumbnails, and the
/// error-border treatment on invalid drop targets. Changes take effect
/// the next time the DestinationPicker or DropTarget component is
/// mounted — no restart required.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct DndSettings {
    /// Master toggle for spring-loaded folders. Default `true`.
    pub spring_load_enabled: bool,
    /// Spring-load delay in milliseconds. Clamped to
    /// [`DND_MIN_SPRING_MS`] .. [`DND_MAX_SPRING_MS`] on both read and
    /// write so a hand-edited TOML file can't push the value outside
    /// the spec'd 200..2000 ms band. Default `650` — matches macOS
    /// Finder's well-known figure.
    pub spring_load_delay_ms: u32,
    /// Render a drag thumbnail (canvas composited via `setDragImage`)
    /// when dragging rows out of in-app surfaces like the Drop Stack.
    /// Default `true`; users on low-end GPUs or with prefers-reduced-
    /// motion can turn it off.
    pub show_drag_thumbnails: bool,
    /// Paint the red error border + tooltip on drop targets that
    /// aren't writable (read-only FS, insufficient permission).
    /// Default `true`. Off falls back to the plain hover border so
    /// the target visually looks droppable; the actual copy will
    /// still fail with the underlying permission error.
    pub highlight_invalid_targets: bool,
}

/// Minimum spring-load delay (50 ms). Anything shorter opens folders
/// the moment the cursor nicks the edge, which defeats the "deliberate
/// hover" intent.
pub const DND_MIN_SPRING_MS: u32 = 50;

/// Maximum spring-load delay (5 000 ms). Guard against accidental huge
/// values in hand-edited TOML — the UI caps its slider at 2 000 ms but
/// the clamp gives us one more safety net.
pub const DND_MAX_SPRING_MS: u32 = 5_000;

impl Default for DndSettings {
    fn default() -> Self {
        Self {
            spring_load_enabled: true,
            spring_load_delay_ms: 650,
            show_drag_thumbnails: true,
            highlight_invalid_targets: true,
        }
    }
}

impl DndSettings {
    /// Returns the effective spring-load delay, clamped into the
    /// valid band. Callers should prefer this over raw field access
    /// so out-of-range TOML can't reach the UI.
    pub fn effective_spring_ms(&self) -> u32 {
        self.spring_load_delay_ms
            .clamp(DND_MIN_SPRING_MS, DND_MAX_SPRING_MS)
    }
}

// ---------------------------------------------------------------------
// Phase 30 — cross-platform path translation
// ---------------------------------------------------------------------

/// Destination platform selection for path translation. Mirrors
/// `freally_core::translate::TargetOs` but kept local so this crate
/// stays independent of `freally-core`; the Tauri bridge translates
/// at enqueue time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TargetOsChoice {
    /// Resolve to the host OS at enqueue time. Right default for the
    /// common "copy from one local drive to another" case; only flip
    /// when the destination is a networked / mounted filesystem from
    /// a different platform.
    #[default]
    Auto,
    Windows,
    MacOs,
    Linux,
}

impl TargetOsChoice {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Windows => "windows",
            Self::MacOs => "macos",
            Self::Linux => "linux",
        }
    }

    /// Parse the wire string. Unknown values fall back to `Auto` so
    /// an older binary reading a settings file written by a newer
    /// one never panics on a variant it doesn't know.
    pub fn from_wire(s: &str) -> Self {
        match s {
            "windows" => Self::Windows,
            "macos" => Self::MacOs,
            "linux" => Self::Linux,
            _ => Self::Auto,
        }
    }
}

/// Unicode normalization mode selector. Mirrors
/// `freally_core::translate::NormalizationMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NormalizationModeChoice {
    /// NFC for Windows + Linux destinations; leave macOS alone.
    /// Default because it's the "do the right thing" answer for
    /// cross-platform sync.
    #[default]
    Auto,
    /// Force composed form (NFC).
    Nfc,
    /// Force decomposed form (NFD).
    Nfd,
    /// Don't renormalize — copy the source name unchanged.
    AsIs,
}

impl NormalizationModeChoice {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Nfc => "nfc",
            Self::Nfd => "nfd",
            Self::AsIs => "as-is",
        }
    }

    pub fn from_wire(s: &str) -> Self {
        match s {
            "nfc" => Self::Nfc,
            "nfd" => Self::Nfd,
            "as-is" => Self::AsIs,
            _ => Self::Auto,
        }
    }
}

/// Line-ending rewrite mode selector. Mirrors
/// `freally_core::translate::LineEndingMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LineEndingModeChoice {
    /// Preserve whatever the source has. Default.
    #[default]
    AsIs,
    /// Force CRLF (`\r\n`).
    Crlf,
    /// Force LF (`\n`).
    Lf,
}

impl LineEndingModeChoice {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::AsIs => "as-is",
            Self::Crlf => "crlf",
            Self::Lf => "lf",
        }
    }

    pub fn from_wire(s: &str) -> Self {
        match s {
            "crlf" => Self::Crlf,
            "lf" => Self::Lf,
            _ => Self::AsIs,
        }
    }
}

/// Reserved-Windows-name strategy selector. Mirrors
/// `freally_core::translate::ReservedNameStrategy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReservedNameChoice {
    /// Append `_` between the stem and extension. Default — keeps
    /// the copy moving without a user prompt.
    #[default]
    Suffix,
    /// Reject with a typed error so the UI can surface it in the
    /// aggregate conflict dialog.
    Reject,
}

impl ReservedNameChoice {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Suffix => "suffix",
            Self::Reject => "reject",
        }
    }

    pub fn from_wire(s: &str) -> Self {
        match s {
            "reject" => Self::Reject,
            _ => Self::Suffix,
        }
    }
}

/// Long-path strategy selector. Mirrors
/// `freally_core::translate::LongPathStrategy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LongPathChoice {
    /// Prefix with `\\?\` (or `\\?\UNC\`). Default — Windows 10
    /// 1607+ handles both transparently, and legacy tools can still
    /// round-trip the long-path form through the Win32 API.
    #[default]
    Win32LongPath,
    /// Shrink the filename stem to fit inside MAX_PATH.
    Truncate,
    /// Reject with a typed error.
    Reject,
}

impl LongPathChoice {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Win32LongPath => "win32-long-path",
            Self::Truncate => "truncate",
            Self::Reject => "reject",
        }
    }

    pub fn from_wire(s: &str) -> Self {
        match s {
            "truncate" => Self::Truncate,
            "reject" => Self::Reject,
            _ => Self::Win32LongPath,
        }
    }
}

/// Persistent cross-platform translation preferences. TOML-round-
/// trippable; the Tauri bridge builds
/// `freally_core::translate::PathPolicy` at enqueue time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct PathTranslationSettings {
    /// Master toggle. When `false`, the runner skips the translator
    /// entirely and the engine sees the source path unchanged —
    /// matching pre-Phase-30 behaviour. Default `true`.
    pub enabled: bool,
    pub target_os: TargetOsChoice,
    pub unicode_normalization: NormalizationModeChoice,
    pub line_endings: LineEndingModeChoice,
    pub reserved_name_strategy: ReservedNameChoice,
    pub long_path_strategy: LongPathChoice,
    /// Lowercase extensions (no leading dot) eligible for
    /// line-ending conversion. Default matches
    /// `freally_core::translate::default_text_extensions()`.
    pub line_ending_allowlist: Vec<String>,
}

impl Default for PathTranslationSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            target_os: TargetOsChoice::Auto,
            unicode_normalization: NormalizationModeChoice::Auto,
            line_endings: LineEndingModeChoice::AsIs,
            reserved_name_strategy: ReservedNameChoice::Suffix,
            long_path_strategy: LongPathChoice::Win32LongPath,
            line_ending_allowlist: default_text_extensions_for_settings(),
        }
    }
}

/// Mirror of `freally_core::translate::default_text_extensions()`
/// kept inline so this crate doesn't pull in `freally-core`. Sync
/// by hand if the engine's allowlist changes — the Phase-30 smoke
/// test asserts parity between the two lists.
pub fn default_text_extensions_for_settings() -> Vec<String> {
    [
        "txt", "md", "csv", "json", "xml", "yaml", "yml", "ini", "conf", "sh", "py", "rs", "ts",
        "js", "css", "html",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect()
}

// ---------------------------------------------------------------------
// Phase 31 — power-aware copying
// ---------------------------------------------------------------------

/// Per-dimension policy choice with a uniform `Continue / Pause /
/// Cap` shape. Mirrors `freally_power::BatteryPolicy` and
/// `freally_power::NetworkPolicy` — kept local so this crate stays
/// independent of `freally-power`. The Tauri bridge translates at
/// enqueue time.
///
/// `Cap` carries the rate as bytes-per-second (matches the
/// `NetworkSettings::fixed_bytes_per_second` wire format from Phase
/// 21).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "kind")]
pub enum PowerRuleChoice {
    #[default]
    Continue,
    Pause,
    Cap {
        bytes_per_second: u64,
    },
}

impl PowerRuleChoice {
    /// Stable short wire string — used by the IPC DTO so older
    /// frontends that expect string enums round-trip cleanly.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Continue => "continue",
            Self::Pause => "pause",
            Self::Cap { .. } => "cap",
        }
    }
}

/// Thermal-specific policy. The `CapPercent` variant caps to a
/// *percent of the current shape rate* and is kept for back-compat /
/// `settings.toml` round-trip, but the UI offers only Continue /
/// Pause and the default is `Pause` — pause copies while the CPU is
/// thermal-throttling so the engine's I/O isn't adding to the heat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "kind")]
pub enum ThermalRuleChoice {
    Continue,
    #[default]
    Pause,
    CapPercent {
        percent: u8,
    },
}

impl ThermalRuleChoice {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Continue => "continue",
            Self::Pause => "pause",
            Self::CapPercent { .. } => "cap-percent",
        }
    }
}

/// Full power-policy settings group. Round-trips via TOML; the Tauri
/// runner subscribes to `freally_power::PowerBus` and maps each
/// event through these rules.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct PowerPoliciesSettings {
    /// Master toggle. When `false`, the runner skips the power
    /// subscriber entirely — pre-Phase-31 behaviour. Default `true`
    /// so the default policies take effect immediately after upgrade.
    pub enabled: bool,
    /// "On battery" rule. Default `Continue` — existing behaviour
    /// for any user who hasn't changed their Settings.
    pub battery: PowerRuleChoice,
    /// "On metered network" rule. Default `Continue`.
    pub metered: PowerRuleChoice,
    /// "On cellular network" rule. Default `Continue`.
    pub cellular: PowerRuleChoice,
    /// "When presenting (Zoom / Teams / Keynote / PowerPoint / Meet)"
    /// rule. Default `Pause` per the Phase 31 brief.
    pub presentation: PowerRuleChoice,
    /// "When any app is fullscreen" rule. Default `Continue`.
    pub fullscreen: PowerRuleChoice,
    /// "When CPU is thermal-throttling" rule. Default `Pause`
    /// (the cap option was removed from the UI — see `ThermalRuleChoice`).
    pub thermal: ThermalRuleChoice,
    /// FFM-M05 — hold a system wake-lock (inhibit sleep + screensaver)
    /// for as long as any local job is running, so a long copy on an
    /// idle desktop isn't interrupted by the machine sleeping. Default
    /// `true`; released the moment the last active job finishes.
    pub keep_awake_during_jobs: bool,
}

impl Default for PowerPoliciesSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            battery: PowerRuleChoice::Continue,
            metered: PowerRuleChoice::Continue,
            cellular: PowerRuleChoice::Continue,
            presentation: PowerRuleChoice::Pause,
            fullscreen: PowerRuleChoice::Continue,
            thermal: ThermalRuleChoice::default(),
            keep_awake_during_jobs: true,
        }
    }
}

// ---------------------------------------------------------------------
// Phase 32 — cloud backend matrix (RemoteSettings)
// ---------------------------------------------------------------------
//
// The settings layer owns *persistence*; the `freally-cloud` crate
// owns *operators + credentials*. These types are the on-disk mirror
// of `freally_cloud::Backend`. They stay here (rather than in
// `freally-cloud`) to keep this crate free of the OpenDAL dep — the
// Tauri shell translates `BackendConfigEntry` into
// `freally_cloud::Backend` when it builds operators.

/// Phase 32 — list of user-configured remote backends + a per-backend
/// default-root override. Secrets never live here; they're in the OS
/// keychain under `freally-cloud/<name>` via the
/// `freally-cloud::Credentials` API. The entries round-trip through
/// TOML so older builds without Phase 32 support just ignore the
/// `remotes` table.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct RemoteSettings {
    /// Configured backends, in display order. Duplicate names are
    /// collapsed at registry-load time (see
    /// `freally_cloud::BackendRegistry::from_snapshot`).
    pub backends: Vec<BackendConfigEntry>,
    /// Per-backend name that the runner defaults to when a user
    /// picks "Copy to remote…" without naming one. Empty = no
    /// default; the picker opens unfiltered.
    pub default_backend: String,
}

/// One TOML-persisted backend descriptor. The kind-specific config
/// is stored as a sibling `Option<...>` rather than a tagged enum so
/// `#[serde(default)]`-driven forward compat still works when a
/// future build adds a new kind — older readers see `kind = "..."`
/// plus one or more unrecognised sub-tables and keep the entry
/// intact without panicking.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct BackendConfigEntry {
    pub name: String,
    pub kind: BackendKindChoice,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_fs: Option<LocalFsBackendConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub s3: Option<S3BackendConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r2: Option<S3BackendConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub b2: Option<S3BackendConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub azure_blob: Option<AzureBlobBackendConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gcs: Option<GcsBackendConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub onedrive: Option<OAuthBackendConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub google_drive: Option<OAuthBackendConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dropbox: Option<OAuthBackendConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webdav: Option<WebdavBackendConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sftp: Option<SftpBackendConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ftp: Option<FtpBackendConfig>,
}

/// Which of the 12 backend kinds this entry configures. Wire string
/// mirrors `freally_cloud::BackendKind::wire`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BackendKindChoice {
    S3,
    R2,
    B2,
    AzureBlob,
    Gcs,
    Onedrive,
    GoogleDrive,
    Dropbox,
    Webdav,
    Sftp,
    Ftp,
    #[default]
    LocalFs,
}

impl BackendKindChoice {
    /// Stable wire string — kept in lockstep with
    /// `freally_cloud::BackendKind::wire`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::S3 => "s3",
            Self::R2 => "r2",
            Self::B2 => "b2",
            Self::AzureBlob => "azure-blob",
            Self::Gcs => "gcs",
            Self::Onedrive => "onedrive",
            Self::GoogleDrive => "google-drive",
            Self::Dropbox => "dropbox",
            Self::Webdav => "webdav",
            Self::Sftp => "sftp",
            Self::Ftp => "ftp",
            Self::LocalFs => "local-fs",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct LocalFsBackendConfig {
    pub root: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct S3BackendConfig {
    pub bucket: String,
    pub region: String,
    pub endpoint: String,
    pub root: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct AzureBlobBackendConfig {
    pub container: String,
    pub account_name: String,
    pub endpoint: String,
    pub root: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct GcsBackendConfig {
    pub bucket: String,
    pub service_account: String,
    pub root: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct OAuthBackendConfig {
    pub client_id: String,
    pub root: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct WebdavBackendConfig {
    pub endpoint: String,
    pub username: String,
    pub root: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct SftpBackendConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub root: String,
    /// Path to an OpenSSH-format `known_hosts` file. Empty falls
    /// back to `$HOME/.ssh/known_hosts` at IPC time. With a
    /// missing/empty file the backend's host-key verifier returns
    /// `Ok(true)` for any presented key (silent TOFU); the
    /// fallback closes that gap on every host that has the
    /// standard OpenSSH layout.
    pub known_hosts_path: String,
}

impl Default for SftpBackendConfig {
    fn default() -> Self {
        Self {
            host: String::new(),
            port: 22,
            username: String::new(),
            root: String::new(),
            known_hosts_path: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct FtpBackendConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub root: String,
    /// Phase 42 — optional path to a PEM-encoded CA bundle the
    /// FTPS handshake should consult. Best-effort hook;
    /// `freally_cloud::FtpConfig::ca_bundle_path` doc-comment
    /// explains the rustls-feature-flag caveats.
    pub ca_bundle_path: Option<std::path::PathBuf>,
}

impl Default for FtpBackendConfig {
    fn default() -> Self {
        Self {
            host: String::new(),
            port: 21,
            username: String::new(),
            root: String::new(),
            ca_bundle_path: None,
        }
    }
}

// ---------------------------------------------------------------------
// Phase 33 — mount-as-filesystem (MountSettings)
// ---------------------------------------------------------------------

/// Phase 33 — persisted preferences for the `freally-mount` integration.
/// Active mount handles + their mountpoints live at runtime in the
/// Tauri `AppState.mounts` registry; this struct only captures the
/// "start with the latest snapshot mounted" toggle + its target path.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct MountSettings {
    /// When `true`, the Tauri runner's startup hook (see
    /// `apps/freally-ui/src-tauri/src/mount_commands.rs::mount_latest_on_launch`)
    /// picks the most recent successful history row and mounts it at
    /// [`Self::mount_on_launch_path`]. No-op when the path is empty
    /// or history has no rows.
    pub mount_on_launch: bool,
    /// Absolute path the auto-mount lands at. Empty = disabled (the
    /// toggle can be on without a configured path if the user is
    /// between a toggle-on + path-picker step).
    pub mount_on_launch_path: String,
}

// ---------------------------------------------------------------------
// Phase 34 — audit log export + WORM mode (AuditSettings)
// ---------------------------------------------------------------------

/// Enterprise-grade audit-log preferences. Off by default. When on,
/// the Tauri runner opens a `freally_audit::AuditSink` at startup
/// (or on the first `update_settings` flip) and records the
/// brief's eight `freally_audit::AuditEvent` variants.
///
/// `format` persists the kebab-case
/// `freally_audit::AuditFormat` identifier (`csv`, `json-lines`,
/// `syslog`, `cef`, `leef`) — the audit crate's enum is mirrored as a
/// string here so [`Settings`] can round-trip without taking a hard
/// dep on `freally-audit` (keeps the settings crate a pure preference
/// layer, consistent with the Phase 9 / 27 pattern).
///
/// `worm` stores the kebab-case `freally_audit::WormMode`
/// identifier (`off` / `on`) for the same reason.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct AuditSettings {
    /// Master toggle. Off = no sink, no log file, no tracing fan-out.
    pub enabled: bool,
    /// Kebab-case format identifier. Default `"json-lines"`.
    pub format: String,
    /// Absolute path to the audit log file. Empty = derive a default
    /// under `<config-dir>/audit/freally-audit.log` at sink open
    /// time.
    pub file_path: String,
    /// Kebab-case WORM state (`"off"` / `"on"`). Default `"off"`.
    /// When `on`, Freally File Manager applies the platform's append-only flag
    /// after every create / rotation.
    pub worm: String,
    /// Rotation threshold in bytes. Zero = no rotation. Default
    /// 10 MiB.
    pub max_size_bytes: u64,
    /// Optional remote syslog destination (`host:port`). Phase 34
    /// writes the file path sink only; the remote bridge is a
    /// Phase 36 CLI follow-up. Persisted here so the Settings UI can
    /// collect the value ahead of time.
    pub syslog_destination: String,
}

impl Default for AuditSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            format: "json-lines".into(),
            file_path: String::new(),
            worm: "off".into(),
            max_size_bytes: 10 * 1024 * 1024,
            syslog_destination: String::new(),
        }
    }
}

// ---------------------------------------------------------------------
// Phase 35 — encryption + compression (CryptSettings)
// ---------------------------------------------------------------------

/// Persisted encryption + compression preferences. The live
/// `freally_crypt::EncryptionPolicy` / `CompressionPolicy` are
/// built from these strings at copy time by the Tauri runner.
///
/// The enum-shaped fields (`encryption_mode`, `compression_mode`)
/// are kebab-case strings for the same reason `audit.format` is:
/// keeps the settings crate a pure preference layer with no
/// `freally-crypt` dep.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct CryptSettings {
    /// `"off" | "passphrase" | "recipients"`. When `"passphrase"`,
    /// the Settings UI pops a password modal at copy-start time —
    /// the passphrase never touches disk. When `"recipients"`, the
    /// `recipients_file` path is read for `age1…` / SSH keys.
    pub encryption_mode: String,
    /// Absolute path to a file with one recipient per line (an
    /// `age1…` string or an SSH public key). Ignored unless
    /// `encryption_mode == "recipients"`.
    pub recipients_file: String,
    /// `"off" | "always" | "smart"`. Default `"off"`.
    pub compression_mode: String,
    /// zstd level 1–22. UI slider clamps; defaults to 3 (zstd's
    /// own CLI default and the workspace's "useful + fast" pick).
    pub compression_level: i32,
    /// Extra file extensions the Smart policy should deny on top
    /// of the built-in defaults (`jpg`, `mp4`, `zip`, …). Lowercase,
    /// no leading dot.
    pub compression_extra_deny: Vec<String>,
}

/// Roadmap 17.5t — Settings → Forensic chain-of-custody. Read by the
/// runner at each job's start: with `enable_by_default` on, a copy or move
/// job records every file it lands (BLAKE3 root, Bao outboard) and, when it
/// succeeds, writes a manifest beside the destination, signed with the
/// signing key the tab made or imported (the key itself is never here: it
/// is a file of its own beside the settings, `provenance-signing-key.pem`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct ProvenanceSettings {
    /// Every new copy or move job writes a manifest. Off by default.
    pub enable_by_default: bool,
    /// The manifest is announced when its job ends (a toast that opens it).
    pub show_after_job: bool,
    /// An RFC 3161 timestamp authority (`https://…`); empty asks none.
    pub tsa_url: String,
}

impl Default for ProvenanceSettings {
    fn default() -> Self {
        Self {
            enable_by_default: false,
            show_after_job: true,
            tsa_url: String::new(),
        }
    }
}

impl Default for CryptSettings {
    fn default() -> Self {
        Self {
            encryption_mode: "off".into(),
            recipients_file: String::new(),
            compression_mode: "off".into(),
            compression_level: 3,
            compression_extra_deny: Vec::new(),
        }
    }
}

// ---------------------------------------------------------------------
// Phase 37 — mobile companion (MobileSettings)
// ---------------------------------------------------------------------

/// Persisted mobile-companion preferences. Mirrors
/// `freally_mobile::MobileSettings` but with stringly-typed fields
/// so this crate stays free of the reqwest / x25519 dep tree the
/// mobile crate carries. The Tauri runner converts on demand.
///
/// Off by default — a fresh install ships with `pair_enabled =
/// false` and the runner skips registering the desktop peer-id
/// with PeerJS until the user flips the toggle on in Settings →
/// Mobile.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct MobileSettings {
    /// Master toggle for new-device enrolment. While `true`, the
    /// Settings → Mobile panel shows the pairing QR + accepts new
    /// pairing handshakes.
    pub pair_enabled: bool,
    /// "Always connect to mobile app" — when `true`, the runner
    /// auto-registers the persisted `desktop_peer_id` with the
    /// PeerJS broker on every launch so already-paired phones can
    /// connect anytime the desktop is running.
    pub auto_connect: bool,
    /// PeerJS broker URL. Empty string means the public default
    /// (`0.peerjs.com`); production deployments override with a
    /// self-hosted broker.
    pub peerjs_broker: String,
    /// Stable PeerJS peer-id the desktop registers under. Minted
    /// once via `freally_mobile::mint_peer_id` and persisted so
    /// already-paired phones can reconnect without re-pairing.
    pub desktop_peer_id: String,
    /// Persisted records of every device that has completed
    /// pairing.
    pub pairings: Vec<MobilePairingEntry>,
    /// PEM-encoded `.p8` ECDSA P-256 private key Apple issues for
    /// APNs token-based authentication. Empty string disables APNs
    /// pushes. The Phase 37 follow-up moves this to the OS keychain;
    /// holding it in TOML in the meantime keeps the runner wiring
    /// simple while the per-platform keychain helpers ship.
    pub apns_p8_pem: String,
    /// Apple-issued team identifier (10 chars).
    pub apns_team_id: String,
    /// Apple-issued key identifier (10 chars).
    pub apns_key_id: String,
    /// The iOS app bundle identifier, sent as the mandatory
    /// `apns-topic` header. APNs rejects a push without it, so an
    /// empty value disables APNs the same way a missing key does.
    #[serde(default)]
    pub apns_bundle_id: String,
    /// Google service-account JSON for FCM HTTP v1. Empty string
    /// disables FCM pushes.
    pub fcm_service_account_json: String,
}

/// One persisted pairing record. Mirrors
/// `freally_mobile::PairingRecord`; the binary X25519 public key is
/// hex-encoded so settings TOML stays human-readable + cross-tool
/// compatible.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct MobilePairingEntry {
    pub label: String,
    /// Lowercase hex-encoded 32-byte X25519 public key.
    pub phone_public_key_hex: String,
    /// Unix-epoch seconds when the pairing was committed.
    pub paired_at: i64,
    /// Optional push target. Schema mirrors
    /// `freally_mobile::PushTarget`'s tagged-enum wire form.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub push_target: Option<MobilePushTarget>,
}

/// Tagged push-target sub-record persisted in the `pairings` array.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MobilePushTarget {
    Apns {
        token: String,
    },
    Fcm {
        token: String,
    },
    /// Smoke-test only.
    StubEndpoint {
        url: String,
    },
}

// ---------------------------------------------------------------------
// Recovery web UI (Phase 39)
// ---------------------------------------------------------------------

/// Persistent state for the Phase 39 browser-accessible recovery UI.
///
/// The Tauri shell consults this struct on every start: when
/// [`RecoverySettings::enabled`] is `true`, it constructs the bind
/// `SocketAddr` from `bind_address` + `port` and calls
/// `freally_recovery::serve()` with the persisted token and the
/// shared `History` + `ChunkStore` handles. When `enabled` is
/// `false`, the recovery server is never started — no port is
/// opened.
///
/// `bind_address` is forced back to `127.0.0.1` whenever
/// `allow_non_loopback` is `false`, even if the user manually
/// edited `settings.toml` to point at a routable interface. The
/// invariant lives at the Tauri shell's load-time validation step,
/// not in this struct's `Default` impl, so unit tests can poke at
/// non-loopback states without tripping the guard.
///
/// `token` defaults to an empty string; the Tauri shell mints a
/// fresh Crockford-base32 token on first launch (or any rotation
/// click) via `freally_recovery::generate_token()`. Keeping the
/// token in TOML means restarts pick up the same one — users who
/// bookmarked `http://127.0.0.1:<port>?t=<token>` after the first
/// launch don't have to re-paste on every cold start.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct RecoverySettings {
    /// Master toggle. Off by default — recovery is opt-in.
    pub enabled: bool,
    /// Bind address. Defaults to loopback; non-loopback requires
    /// `allow_non_loopback = true`.
    pub bind_address: String,
    /// TCP port. `0` = let the OS pick a free one on first launch
    /// and persist whatever it returned so subsequent runs keep the
    /// same URL bookmarks.
    pub port: u16,
    /// Bearer token. Empty string means "the runner will mint one
    /// on next start." Crockford-base32, 32 chars when minted.
    pub token: String,
    /// Allow `bind_address` to point at a non-loopback interface.
    /// Off by default — flipping this requires the user to
    /// acknowledge the warning rendered from the
    /// `settings-recovery-non-loopback-warning` Fluent key.
    pub allow_non_loopback: bool,
}

impl Default for RecoverySettings {
    fn default() -> Self {
        Self {
            enabled: false,
            bind_address: "127.0.0.1".to_string(),
            port: 0,
            token: String::new(),
            allow_non_loopback: false,
        }
    }
}

// ---------------------------------------------------------------------
// Phase 45 — named queues + tray destination targets
// ---------------------------------------------------------------------

/// Persistent state for the Phase 45 queue UX:
/// - `pinned_destinations` — the user-curated list of "drop here"
///   targets shown under the tray icon (Subfeature D, lands fully in
///   Phase 45.6). Phase 45.2 ships the persistence + IPC plumbing so
///   the UI can edit the list before the tray menu renders it.
///
/// `auto_enqueue_next` (F2 mode) is intentionally NOT persisted — it's
/// a transient runtime flag the user toggles per-session via the F2
/// shortcut.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct QueueSettings {
    /// Tray destination targets. Order is significant — the tray menu
    /// renders them top-to-bottom in the same order. Empty by default.
    pub pinned_destinations: Vec<PinnedDestination>,
    /// FFM-M18 — user overrides for physical-drive detection. Empty by
    /// default, so routing behaves exactly as the probe says until the
    /// user declares a group.
    pub affinity_groups: Vec<AffinityGroupSetting>,
}

/// FFM-M18 — one persisted queue-affinity group.
///
/// A group is a **name plus a set of path prefixes that share one
/// queue**. Two prefixes in one group force-merges them (the
/// VHDX-on-`C:`-mounted-as-`T:` case); one prefix per group
/// force-splits paths the probe wrongly lumped together.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct AffinityGroupSetting {
    /// Queue name shown in the tab strip.
    pub name: String,
    /// Path prefixes claimed by this group. Longest match wins.
    pub prefixes: Vec<String>,
    /// Worker count for this queue. `0` inherits the global
    /// `transfer.concurrency`; `1` is HDD-mode (serialize to avoid
    /// seek thrash).
    pub workers: u32,
}

/// A single "drop here" target shown under the tray icon.
///
/// `path` may be a local filesystem path (`C:\Users\me\Inbox`) or any
/// Phase 32 backend URI (`s3://bucket/inbox`, `sftp://host/path`); the
/// tray drop handler routes it through `QueueRegistry::route` exactly
/// like any other destination.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct PinnedDestination {
    /// User-supplied label rendered in the tray menu (e.g. `"Inbox"`).
    pub label: String,
    /// Destination path or backend URI.
    pub path: String,
}

// ---------------------------------------------------------------------
// Phase 48 — server mode + observability (ServerSettings)
// ---------------------------------------------------------------------

/// Persisted server-mode + observability preferences (Phase 48).
///
/// Mirrors the live `freally_server::ServerConfig` / `WebhookSink` /
/// `OtelConfig` at the settings boundary so this crate stays free of
/// the `freally-server` dep (axum / russh / opentelemetry); the Tauri
/// shell translates these into the live types when it calls `serve()`.
///
/// Off by default: no protocols enabled, loopback bind, no auth — a
/// fresh install opens no port until the user toggles a protocol on and
/// clicks Start in Settings → Server. The enum-shaped pieces
/// (`auth.mode`, `webhooks[].target`) are kebab-case strings for the
/// same reason `audit.format` / `crypt.encryption_mode` are: it keeps
/// this crate a pure preference layer with no server dependency.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct ServerSettings {
    /// Expose WebDAV (read/write file access over HTTP). HTTP-family —
    /// shares the listener with `http` + the `/metrics` endpoint.
    pub webdav: bool,
    /// Expose the plain-HTTP file surface (shares the WebDAV handler).
    pub http: bool,
    /// Expose the S3-compatible REST API (its own axum router).
    pub s3: bool,
    /// Expose SFTP (its own SSH transport).
    pub sftp: bool,
    /// Bind address, e.g. `"127.0.0.1:8080"`.
    pub bind_addr: String,
    /// Filesystem root the server exposes. Empty = the process working
    /// directory (`"."`), resolved by the Tauri shell at start time.
    pub root: String,
    /// Refuse write methods (PUT / DELETE / MKCOL / MOVE / COPY / …).
    pub readonly: bool,
    /// How clients authenticate.
    pub auth: ServerAuthSettings,
    /// OTLP/HTTP traces endpoint (full path, e.g.
    /// `"http://localhost:4318/v1/traces"`). Empty = OpenTelemetry
    /// export disabled.
    pub otel_endpoint: String,
    /// Webhook destinations notified on job lifecycle events.
    pub webhooks: Vec<WebhookSettings>,
}

impl Default for ServerSettings {
    fn default() -> Self {
        Self {
            webdav: false,
            http: false,
            s3: false,
            sftp: false,
            bind_addr: "127.0.0.1:8080".to_string(),
            root: String::new(),
            readonly: false,
            auth: ServerAuthSettings::default(),
            otel_endpoint: String::new(),
            webhooks: Vec::new(),
        }
    }
}

/// Server client-authentication preferences (Phase 48). Mirrors
/// `freally_server::AuthMode` as flat strings. `mode` is
/// `"none" | "bearer" | "basic"`; the relevant secret field is read
/// per-mode (`token` for bearer, `user` + `password` for basic).
/// Unknown `mode` values fall back to `"none"` at the IPC boundary so
/// an older binary reading a newer settings file never panics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct ServerAuthSettings {
    /// `"none" | "bearer" | "basic"`.
    pub mode: String,
    /// Bearer token — read only when `mode == "bearer"`.
    pub token: String,
    /// Basic-auth username — read only when `mode == "basic"`.
    pub user: String,
    /// Basic-auth password — read only when `mode == "basic"`.
    pub password: String,
}

impl Default for ServerAuthSettings {
    fn default() -> Self {
        Self {
            mode: "none".to_string(),
            token: String::new(),
            user: String::new(),
            password: String::new(),
        }
    }
}

/// One persisted webhook destination (Phase 48). Mirrors
/// `freally_server::WebhookSink`. `target` is
/// `"slack" | "discord" | "ntfy" | "pushover"`; `pushover_token` /
/// `pushover_user` are read only when `target == "pushover"` (the
/// other services authenticate via the secret baked into `url`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct WebhookSettings {
    /// `"slack" | "discord" | "ntfy" | "pushover"`.
    pub target: String,
    /// Full webhook URL (or the ntfy topic URL / Pushover endpoint).
    pub url: String,
    /// Pushover application token — only used when `target == "pushover"`.
    pub pushover_token: String,
    /// Pushover user key — only used when `target == "pushover"`.
    pub pushover_user: String,
}

/// Phase 49q — engine-job notification preferences. Destinations are the
/// configured server webhooks ([`ServerSettings::webhooks`]); these toggles
/// gate WHEN a notification fires. Both default off (opt-in).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct NotificationSettings {
    /// Fire a webhook when a backup/job completes successfully.
    pub on_success: bool,
    /// Fire a webhook when a backup/job fails.
    pub on_failure: bool,
}

// ---------------------------------------------------------------------
// Convenience surface
// ---------------------------------------------------------------------

/// Map our flat `ShredMethodChoice` into whatever enum downstream
/// crates use. Kept here so consumers don't redo it in every IPC
/// handler.
impl ShredMethodChoice {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Zero => "zero",
            Self::Random => "random",
            Self::DoD3Pass => "dod-3-pass",
            Self::DoD7Pass => "dod-7-pass",
            Self::Gutmann => "gutmann",
            Self::Nist80088 => "nist-800-88",
        }
    }
}

impl VerifyChoice {
    /// The wire-format string consumed by `HashAlgorithm::from_str`
    /// in `freally-hash`. `Off` is mapped to `None` because the
    /// engine interprets "no verify" as `CopyOptions::verify = None`.
    pub fn as_algorithm(&self) -> Option<&'static str> {
        match self {
            Self::Off => None,
            Self::Crc32 => Some("crc32"),
            Self::Md5 => Some("md5"),
            Self::Sha1 => Some("sha1"),
            Self::Sha256 => Some("sha256"),
            Self::Sha512 => Some("sha512"),
            Self::XxHash3_64 => Some("xxhash3-64"),
            Self::XxHash3_128 => Some("xxhash3-128"),
            Self::Blake3 => Some("blake3"),
        }
    }
}

impl ThemePreference {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

impl LogLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Trace => "trace",
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Warn => "warn",
            Self::Error => "error",
        }
    }
}

impl From<io::ErrorKind> for SettingsError {
    fn from(kind: io::ErrorKind) -> Self {
        SettingsError::Io { kind }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    /// Settings ▸ Accessibility (the owner, 2026-12-04; 2026-12-05): a new
    /// file, and an older one without the fields, follows the OS with no colour
    /// remap at 100 %; a value the UI kit does not know is put back to its
    /// default, and the size kept within 100-200 %.
    #[test]
    fn accessibility_follows_the_os_by_default_and_keeps_to_the_kits_choices() {
        let fresh = AccessibilitySettings::default();
        assert_eq!(fresh.color_vision, "none");
        assert_eq!(fresh.contrast, "system");
        assert_eq!(fresh.reduce_motion, "system");
        assert_eq!(fresh.text_size, 100);
        let older: Settings = toml::from_str("[general]\nlanguage = \"en\"\n").unwrap();
        assert_eq!(older.accessibility.color_vision, "none");
        assert_eq!(older.accessibility.text_size, 100);
        let mut odd = AccessibilitySettings {
            color_vision: "sepia".into(),
            contrast: "max".into(),
            reduce_motion: "maybe".into(),
            text_size: 250,
            ..AccessibilitySettings::default()
        };
        odd.clean();
        assert_eq!(
            (
                odd.color_vision.as_str(),
                odd.contrast.as_str(),
                odd.reduce_motion.as_str(),
                odd.text_size
            ),
            ("none", "system", "system", 200)
        );
        let mut kept = AccessibilitySettings {
            color_vision: "mono".into(),
            text_size: 150,
            ..AccessibilitySettings::default()
        };
        kept.clean();
        assert_eq!((kept.color_vision.as_str(), kept.text_size), ("mono", 150));
    }

    /// B-100 (Gemini, 2026-12-01): every save staged through one
    /// `settings.toml.tmp`, so two writers at once (the window and the
    /// CLI) wrote over each other's half and renamed it into place, or
    /// found the other had already moved it. Each save stages under a
    /// name of its own.
    #[test]
    fn saves_at_once_each_land_whole() {
        let dir = tempdir().unwrap();
        let path = std::sync::Arc::new(dir.path().join("settings.toml"));
        let writers: Vec<_> = (0..8)
            .map(|i| {
                let path = path.clone();
                std::thread::spawn(move || {
                    let mut s = Settings::default();
                    s.general.interface_sounds_volume = i;
                    (0..25).try_for_each(|_| s.save_to(&path))
                })
            })
            .collect();
        for w in writers {
            w.join().unwrap().expect("every save lands");
        }
        let read = Settings::load_from(&path).expect("a whole file");
        assert!(read.general.interface_sounds_volume < 8);
    }

    /// Roadmap 17.5e: the interface sounds are on by default, at 70, and a
    /// settings file written before they existed loads with those defaults.
    #[test]
    fn interface_sounds_default_on_and_older_files_load() {
        let g = GeneralSettings::default();
        assert!(g.interface_sounds);
        assert_eq!(g.interface_sounds_volume, 70);
        let d = tempdir().unwrap();
        let path = d.path().join("settings.toml");
        std::fs::write(&path, "[general]\ntheme = \"dark\"\n").unwrap();
        let s = Settings::load_from(&path).unwrap();
        assert!(s.general.interface_sounds);
        assert_eq!(s.general.interface_sounds_volume, 70);
        std::fs::write(
            &path,
            "[general]\ninterface-sounds = false\ninterface-sounds-volume = 20\n",
        )
        .unwrap();
        let s = Settings::load_from(&path).unwrap();
        assert!(!s.general.interface_sounds);
        assert_eq!(s.general.interface_sounds_volume, 20);
    }

    #[test]
    fn defaults_round_trip_via_toml() {
        let d = tempdir().unwrap();
        let path = d.path().join("settings.toml");
        let s0 = Settings::default();
        s0.save_to(&path).unwrap();
        let s1 = Settings::load_from(&path).unwrap();
        assert_eq!(s0, s1);
    }

    #[test]
    fn missing_file_returns_defaults() {
        let d = tempdir().unwrap();
        let s = Settings::load_from(&d.path().join("nope.toml")).unwrap();
        assert_eq!(s, Settings::default());
    }

    #[test]
    fn partial_toml_fills_missing_fields_with_defaults() {
        // Older binaries' on-disk toml might only carry a subset of
        // the current fields. Serde's `#[serde(default)]` on each
        // group means the load never fails on missing keys.
        let d = tempdir().unwrap();
        let path = d.path().join("settings.toml");
        fs::write(
            &path,
            r#"
[general]
language = "fr"
theme = "dark"

[transfer]
buffer-size-bytes = 4194304
"#,
        )
        .unwrap();

        let s = Settings::load_from(&path).unwrap();
        assert_eq!(s.general.language, "fr");
        assert_eq!(s.general.theme, ThemePreference::Dark);
        assert_eq!(s.transfer.buffer_size_bytes, 4_194_304);
        // Fields not in the TOML fall back to defaults.
        assert_eq!(s.shell, ShellSettings::default());
        assert_eq!(s.advanced, AdvancedSettings::default());
    }

    #[test]
    fn telemetry_is_never_deserialized() {
        // Even if a malicious / old settings.toml has `telemetry = true`,
        // the field is `#[serde(skip_deserializing)]` so the in-memory
        // value stays the Default::default() (= false).
        let d = tempdir().unwrap();
        let path = d.path().join("settings.toml");
        fs::write(
            &path,
            r#"
[advanced]
telemetry = true
log-level = "debug"
"#,
        )
        .unwrap();
        let s = Settings::load_from(&path).unwrap();
        assert!(
            !s.advanced.telemetry,
            "telemetry must never deserialize to true"
        );
        assert_eq!(s.advanced.log_level, LogLevel::Debug);
    }

    #[test]
    fn buffer_size_clamp() {
        let t = TransferSettings {
            buffer_size_bytes: 1, // below MIN
            ..Default::default()
        };
        assert_eq!(t.effective_buffer_size(), defaults::MIN_BUFFER_SIZE);

        let t = TransferSettings {
            buffer_size_bytes: usize::MAX, // above MAX
            ..Default::default()
        };
        assert_eq!(t.effective_buffer_size(), defaults::MAX_BUFFER_SIZE);

        let t = TransferSettings {
            buffer_size_bytes: 4 * 1024 * 1024,
            ..Default::default()
        };
        assert_eq!(t.effective_buffer_size(), 4 * 1024 * 1024);
    }

    #[test]
    fn concurrency_manual_clamps_to_16() {
        assert_eq!(ConcurrencyChoice::Manual(0).resolved(8), 1);
        assert_eq!(ConcurrencyChoice::Manual(1).resolved(8), 1);
        assert_eq!(ConcurrencyChoice::Manual(16).resolved(8), 16);
        assert_eq!(ConcurrencyChoice::Manual(200).resolved(8), 16);
    }

    #[test]
    fn concurrency_auto_uses_hint() {
        assert_eq!(ConcurrencyChoice::Auto.resolved(4), 4);
    }

    #[test]
    fn verify_as_algorithm_strings() {
        assert_eq!(VerifyChoice::Off.as_algorithm(), None);
        assert_eq!(VerifyChoice::Sha256.as_algorithm(), Some("sha256"));
        assert_eq!(VerifyChoice::Blake3.as_algorithm(), Some("blake3"));
    }

    #[test]
    fn error_display_mode_defaults_to_modal() {
        // Default is Modal — safe conservative choice so an unpatched
        // older binary that ignores this field still ships the
        // blocking dialog shape every user is used to.
        assert_eq!(
            GeneralSettings::default().error_display_mode,
            ErrorDisplayMode::Modal
        );
        assert_eq!(ErrorDisplayMode::default(), ErrorDisplayMode::Modal);
        assert_eq!(ErrorDisplayMode::Modal.as_str(), "modal");
        assert_eq!(ErrorDisplayMode::Drawer.as_str(), "drawer");
    }

    #[test]
    fn error_display_mode_round_trips_via_toml() {
        let d = tempdir().unwrap();
        let path = d.path().join("settings.toml");
        let mut s = Settings::default();
        s.general.error_display_mode = ErrorDisplayMode::Drawer;
        s.save_to(&path).unwrap();
        let back = Settings::load_from(&path).unwrap();
        assert_eq!(back.general.error_display_mode, ErrorDisplayMode::Drawer);
    }

    #[test]
    fn error_display_mode_serialises_as_kebab_case() {
        // On-disk TOML carries the wire string directly — verify so a
        // future enum-name change can't silently break saved files.
        let mut s = Settings::default();
        s.general.error_display_mode = ErrorDisplayMode::Drawer;
        let dumped = toml::to_string(&s).unwrap();
        assert!(
            dumped.contains(r#"error-display-mode = "drawer""#),
            "TOML dump missing kebab-case field:\n{dumped}"
        );
    }

    #[test]
    fn paste_shortcut_defaults() {
        let g = GeneralSettings::default();
        assert!(g.paste_shortcut_enabled, "paste hotkey is on by default");
        assert_eq!(g.paste_shortcut, "CmdOrCtrl+Shift+V");
        assert!(!g.clipboard_watcher_enabled, "clipboard polling is opt-in");
    }

    #[test]
    fn paste_shortcut_round_trips_via_toml() {
        let d = tempdir().unwrap();
        let path = d.path().join("settings.toml");
        let mut s = Settings::default();
        s.general.paste_shortcut_enabled = false;
        s.general.paste_shortcut = "Alt+Shift+V".to_string();
        s.general.clipboard_watcher_enabled = true;
        s.save_to(&path).unwrap();
        let back = Settings::load_from(&path).unwrap();
        assert!(!back.general.paste_shortcut_enabled);
        assert_eq!(back.general.paste_shortcut, "Alt+Shift+V");
        assert!(back.general.clipboard_watcher_enabled);
    }

    #[test]
    fn atomic_save_leaves_no_stale_tmp() {
        let d = tempdir().unwrap();
        let path = d.path().join("settings.toml");
        Settings::default().save_to(&path).unwrap();
        assert!(path.exists());
        assert!(!d.path().join("settings.toml.tmp").exists());
    }

    #[test]
    fn filters_default_is_effectively_empty() {
        assert!(FilterSettings::default().is_effectively_empty());
        assert!(Settings::default().filters.is_effectively_empty());
    }

    #[test]
    fn filters_disabled_master_treats_everything_as_empty() {
        // Even with populated lists, enabled=false must short-circuit.
        let f = FilterSettings {
            enabled: false,
            include_globs: vec!["**/*.txt".into()],
            min_size_bytes: Some(100),
            ..Default::default()
        };
        assert!(f.is_effectively_empty());
    }

    #[test]
    fn filters_round_trip_via_toml() {
        let d = tempdir().unwrap();
        let path = d.path().join("settings.toml");
        let s = Settings {
            filters: FilterSettings {
                enabled: true,
                include_globs: vec!["**/*.rs".into(), "**/*.md".into()],
                exclude_globs: vec!["**/target/**".into()],
                min_size_bytes: Some(1024),
                max_size_bytes: Some(10 * 1024 * 1024),
                min_mtime_unix_secs: Some(1_700_000_000),
                max_mtime_unix_secs: None,
                skip_hidden: true,
                skip_system: false,
                skip_readonly: true,
            },
            ..Settings::default()
        };
        s.save_to(&path).unwrap();
        let back = Settings::load_from(&path).unwrap();
        assert_eq!(back.filters, s.filters);
    }

    #[test]
    fn backup_sources_round_trip_via_toml() {
        let d = tempdir().unwrap();
        let path = d.path().join("settings.toml");
        let s = Settings {
            backup: BackupSettings {
                sources: vec![
                    SourceConfig {
                        id: "11111111-2222-3333-4444-555555555555".into(),
                        label: "Documents".into(),
                        path: "/home/me/Documents".into(),
                        exclude_globs: vec!["**/*.tmp".into(), "node_modules/**".into()],
                        last_run_at: "2026-06-30T14:03:00Z".into(),
                        last_snapshot_id: Some(42),
                        retention: RetentionSettings::LastN { n: 7 },
                        schedule: "@daily".into(),
                        enabled: true,
                        include_globs: vec!["**/*.rs".into()],
                        skip_hidden: true,
                    },
                    SourceConfig::default(),
                ],
            },
            ..Settings::default()
        };
        s.save_to(&path).unwrap();
        let back = Settings::load_from(&path).unwrap();
        assert_eq!(back.backup, s.backup);
    }

    #[test]
    fn updater_defaults_are_auto_check_stable_24h() {
        let u = UpdaterSettings::default();
        assert!(u.auto_check);
        assert_eq!(u.channel, UpdateChannel::Stable);
        assert_eq!(u.check_interval_secs, 86_400);
        assert_eq!(u.last_check_unix_secs, 0);
        assert!(u.dismissed_version.is_empty());
    }

    #[test]
    fn updater_due_for_check_honors_throttle() {
        // Fresh defaults — never checked → always due.
        let u = UpdaterSettings::default();
        assert!(u.due_for_check(1_748_736_000));

        // Checked one second ago → not due yet.
        let u = UpdaterSettings {
            last_check_unix_secs: 1_748_735_999,
            ..Default::default()
        };
        assert!(!u.due_for_check(1_748_736_000));

        // Checked exactly 24 h ago → due.
        let u = UpdaterSettings {
            last_check_unix_secs: 1_748_736_000 - 86_400,
            ..Default::default()
        };
        assert!(u.due_for_check(1_748_736_000));

        // Interval = 0 (test knob) → always due.
        let u = UpdaterSettings {
            check_interval_secs: 0,
            last_check_unix_secs: 1_748_735_999,
            ..Default::default()
        };
        assert!(u.due_for_check(1_748_736_000));
    }

    #[test]
    fn updater_round_trips_via_toml() {
        let d = tempdir().unwrap();
        let path = d.path().join("settings.toml");
        let s = Settings {
            updater: UpdaterSettings {
                auto_check: false,
                channel: UpdateChannel::Beta,
                last_check_unix_secs: 1_748_736_000,
                dismissed_version: "1.2.3".to_string(),
                check_interval_secs: 3_600,
            },
            ..Settings::default()
        };
        s.save_to(&path).unwrap();
        let back = Settings::load_from(&path).unwrap();
        assert_eq!(back.updater, s.updater);
    }

    #[test]
    fn updater_toml_uses_kebab_case_keys() {
        let mut s = Settings::default();
        s.updater.channel = UpdateChannel::Beta;
        s.updater.dismissed_version = "0.9.9".to_string();
        let dumped = toml::to_string(&s).unwrap();
        assert!(dumped.contains("auto-check = true"), "{dumped}");
        assert!(dumped.contains(r#"channel = "beta""#), "{dumped}");
        assert!(
            dumped.contains(r#"dismissed-version = "0.9.9""#),
            "{dumped}"
        );
        assert!(dumped.contains("check-interval-secs = 86400"), "{dumped}");
    }

    #[test]
    fn network_defaults_off() {
        let n = NetworkSettings::default();
        assert_eq!(n.mode, BandwidthMode::Off);
        assert_eq!(n.fixed_bytes_per_second, 0);
        assert_eq!(n.schedule_spec, "");
        assert_eq!(n.auto_on_metered, AutoThrottleRule::Unchanged);
        assert_eq!(n.auto_on_battery, AutoThrottleRule::Unchanged);
        assert_eq!(n.auto_on_cellular, AutoThrottleRule::Unchanged);
    }

    #[test]
    fn network_round_trips_via_toml() {
        let d = tempdir().unwrap();
        let path = d.path().join("settings.toml");
        let s = Settings {
            network: NetworkSettings {
                mode: BandwidthMode::Schedule,
                fixed_bytes_per_second: 5 * 1024 * 1024,
                schedule_spec: "08:00,512k 18:00,10M Sat-Sun,unlimited".to_string(),
                auto_on_metered: AutoThrottleRule::Cap {
                    bytes_per_second: 1024 * 1024,
                },
                auto_on_battery: AutoThrottleRule::Pause,
                auto_on_cellular: AutoThrottleRule::Cap {
                    bytes_per_second: 100 * 1024,
                },
            },
            ..Settings::default()
        };
        s.save_to(&path).unwrap();
        let back = Settings::load_from(&path).unwrap();
        assert_eq!(back.network, s.network);
    }

    #[test]
    fn network_toml_uses_kebab_case_keys() {
        let mut s = Settings::default();
        s.network.mode = BandwidthMode::Fixed;
        s.network.fixed_bytes_per_second = 4 * 1024 * 1024;
        let dumped = toml::to_string(&s).unwrap();
        assert!(dumped.contains(r#"mode = "fixed""#), "{dumped}");
        assert!(
            dumped.contains("fixed-bytes-per-second = 4194304"),
            "{dumped}"
        );
    }

    #[test]
    fn filters_toml_uses_kebab_case_keys() {
        let mut s = Settings::default();
        s.filters.enabled = true;
        s.filters.skip_hidden = true;
        s.filters.min_mtime_unix_secs = Some(1_700_000_000);
        let dumped = toml::to_string(&s).unwrap();
        assert!(dumped.contains("skip-hidden = true"), "{dumped}");
        assert!(
            dumped.contains("min-mtime-unix-secs = 1700000000"),
            "{dumped}"
        );
    }

    #[test]
    fn remotes_round_trip_preserves_config() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join("settings.toml");
        let mut s = Settings::default();
        s.remotes.backends.push(BackendConfigEntry {
            name: "prod-s3".into(),
            kind: BackendKindChoice::S3,
            s3: Some(S3BackendConfig {
                bucket: "my-bucket".into(),
                region: "us-east-1".into(),
                endpoint: String::new(),
                root: "archive/".into(),
            }),
            ..Default::default()
        });
        s.save_to(&path).unwrap();
        let back = Settings::load_from(&path).unwrap();
        assert_eq!(back.remotes, s.remotes);
    }

    #[test]
    fn server_defaults_are_all_off() {
        let s = ServerSettings::default();
        assert!(!s.webdav && !s.http && !s.s3 && !s.sftp);
        assert_eq!(s.bind_addr, "127.0.0.1:8080");
        assert!(s.root.is_empty());
        assert!(!s.readonly);
        assert_eq!(s.auth.mode, "none");
        assert!(s.otel_endpoint.is_empty());
        assert!(s.webhooks.is_empty());
        // The top-level default carries the same all-off server block.
        assert_eq!(Settings::default().server, ServerSettings::default());
    }

    #[test]
    fn server_round_trips_via_toml() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join("settings.toml");
        let s = Settings {
            server: ServerSettings {
                webdav: true,
                http: true,
                s3: false,
                sftp: false,
                bind_addr: "0.0.0.0:9000".to_string(),
                root: "/srv/share".to_string(),
                readonly: true,
                auth: ServerAuthSettings {
                    mode: "bearer".to_string(),
                    token: "s3cr3t".to_string(),
                    user: String::new(),
                    password: String::new(),
                },
                otel_endpoint: "http://localhost:4318/v1/traces".to_string(),
                webhooks: vec![
                    WebhookSettings {
                        target: "slack".to_string(),
                        url: "https://hooks.slack.com/services/T/B/X".to_string(),
                        pushover_token: String::new(),
                        pushover_user: String::new(),
                    },
                    WebhookSettings {
                        target: "pushover".to_string(),
                        url: "https://api.pushover.net/1/messages.json".to_string(),
                        pushover_token: "app-tok".to_string(),
                        pushover_user: "user-key".to_string(),
                    },
                ],
            },
            ..Settings::default()
        };
        s.save_to(&path).unwrap();
        let back = Settings::load_from(&path).unwrap();
        assert_eq!(back.server, s.server);
    }

    #[test]
    fn server_toml_uses_kebab_case_keys() {
        let mut s = Settings::default();
        s.server.webdav = true;
        s.server.otel_endpoint = "http://localhost:4318/v1/traces".to_string();
        let dumped = toml::to_string(&s).unwrap();
        assert!(dumped.contains("webdav = true"), "{dumped}");
        assert!(
            dumped.contains(r#"bind-addr = "127.0.0.1:8080""#),
            "{dumped}"
        );
        assert!(
            dumped.contains(r#"otel-endpoint = "http://localhost:4318/v1/traces""#),
            "{dumped}"
        );
    }

    /// A `Settings` whose every **backend-owned** group carries a value
    /// no default would produce. Used to prove the wholesale-replace
    /// carry-over covers all of them.
    fn settings_with_every_backend_owned_group_populated() -> Settings {
        let mut s = Settings::default();
        s.eula.accepted_version = Some("2026-07-31".to_string());
        s.queue.pinned_destinations.push(PinnedDestination {
            label: "Inbox".to_string(),
            path: "/inbox".to_string(),
        });
        s.queue.affinity_groups.push(AffinityGroupSetting {
            name: "One spindle".to_string(),
            prefixes: vec!["/drive/A".to_string()],
            workers: 1,
        });
        s.repository.repos.push(RepoEntry {
            id: "r1".to_string(),
            name: "Archive".to_string(),
            path: "/repo".to_string(),
            created_at_ms: 1,
        });
        s.repository.active = "r1".to_string();
        s.remotes.default_backend = "s3-main".to_string();
        s.conflict_profiles.active = Some("archive".to_string());
        s.sync.pairs.push(SyncPairConfig {
            id: "p1".to_string(),
            label: "Documents ↔ NAS".to_string(),
            ..SyncPairConfig::default()
        });
        s.backup.sources.push(SourceConfig {
            id: "b1".to_string(),
            label: "Photos".to_string(),
            ..SourceConfig::default()
        });
        s.chunk_store.location_override = "/chunks".to_string();
        s.notifications.on_success = !s.notifications.on_success;
        s.drop_stack.always_on_top = !s.drop_stack.always_on_top;
        s.schedules.entries.push(ScheduleEntry {
            id: "nightly".to_string(),
            label: "Nightly".to_string(),
            ..ScheduleEntry::default()
        });
        s.favorites.entries.push(FavoriteEntry {
            id: "f1".to_string(),
            label: "Photos".to_string(),
            ..FavoriteEntry::default()
        });
        s
    }

    /// The Settings modal round-trips through a DTO that models only
    /// the groups it renders, and rebuilds the rest from
    /// `Settings::default()`. Without the carry-over, an ordinary
    /// "Save" in the modal silently discards the user's pinned
    /// destinations, repositories, remotes, sync pairs, schedules, and
    /// favorites.
    ///
    /// This is the regression guard: it simulates the wholesale replace
    /// and asserts every backend-owned group survived. Adding a new
    /// backend-owned group to `Settings` without adding it to
    /// `carry_backend_owned_from` fails here as soon as it is added to
    /// the fixture above.
    #[test]
    fn backend_owned_groups_survive_a_wholesale_replace() {
        let prev = settings_with_every_backend_owned_group_populated();

        // What `SettingsDto::into_settings()` produces: a fresh default
        // carrying only the modal's own fields.
        let mut next = Settings::default();
        next.general.language = "fr".to_string();
        next.carry_backend_owned_from(&prev);

        assert_eq!(next.general.language, "fr", "the modal's edit must land");
        assert_eq!(next.eula, prev.eula);
        assert_eq!(next.queue, prev.queue);
        assert_eq!(next.repository, prev.repository);
        assert_eq!(next.remotes, prev.remotes);
        assert_eq!(next.conflict_profiles, prev.conflict_profiles);
        assert_eq!(next.sync, prev.sync);
        assert_eq!(next.backup, prev.backup);
        assert_eq!(next.chunk_store, prev.chunk_store);
        assert_eq!(next.notifications, prev.notifications);
        assert_eq!(next.drop_stack, prev.drop_stack);
        assert_eq!(next.schedules, prev.schedules);
        assert_eq!(next.favorites, prev.favorites);
    }

    /// The narrow carry keeps every per-install *record* — the things
    /// that name absolute paths, credentials, on-disk state DBs or
    /// installed OS artifacts, and would be orphaned by dropping them.
    #[test]
    fn install_records_survive_a_reset() {
        let prev = settings_with_every_backend_owned_group_populated();

        let mut next = Settings::default();
        next.carry_install_records_from(&prev);

        assert_eq!(
            next.eula, prev.eula,
            "a legal acceptance is not a preference"
        );
        assert_eq!(next.queue, prev.queue);
        assert_eq!(next.repository, prev.repository);
        assert_eq!(next.remotes, prev.remotes);
        assert_eq!(
            next.schedules, prev.schedules,
            "dropping a schedule row orphans the OS task it mirrors",
        );
        assert_eq!(next.favorites, prev.favorites);
        assert_eq!(
            next.sync.pairs, prev.sync.pairs,
            "each pair owns an on-disk state DB",
        );
        assert_eq!(next.backup.sources, prev.backup.sources);
    }

    /// ...and resets everything that is merely a preference the modal's
    /// DTO happens not to model. This is the actual §4.1 bug: "Reset to
    /// defaults" reported success and left all of these untouched.
    #[test]
    fn a_reset_actually_resets_the_preference_groups() {
        let prev = settings_with_every_backend_owned_group_populated();
        let defaults = Settings::default();

        let mut next = Settings::default();
        next.carry_install_records_from(&prev);

        assert_eq!(
            next.conflict_profiles, defaults.conflict_profiles,
            "a broken conflict profile must be resettable",
        );
        assert_eq!(
            next.chunk_store, defaults.chunk_store,
            "a bad chunk-store location must be resettable",
        );
        assert_eq!(
            next.notifications, defaults.notifications,
            "bad notification webhooks must be resettable",
        );
        assert_eq!(
            next.drop_stack, defaults.drop_stack,
            "a broken drop-stack geometry must be resettable",
        );
        assert_eq!(
            next.sync.default_mode, defaults.sync.default_mode,
            "sync *defaults* are preferences even though pairs are not",
        );
        // Sanity: the fixture really did differ, so the assertions
        // above are not passing vacuously.
        assert_ne!(prev.chunk_store, defaults.chunk_store);
        assert_ne!(prev.notifications, defaults.notifications);
        assert_ne!(prev.drop_stack, defaults.drop_stack);
        assert_ne!(prev.conflict_profiles, defaults.conflict_profiles);
    }

    #[test]
    fn the_carry_over_never_touches_a_dto_owned_group() {
        // The carry-over must not reach beyond backend-owned state and
        // resurrect a preference the user just changed in the modal.
        let mut prev = Settings::default();
        prev.transfer.buffer_size_bytes = 4096;
        prev.general.theme = ThemePreference::Dark;

        let mut next = Settings::default();
        next.transfer.buffer_size_bytes = 1 << 20;
        next.general.theme = ThemePreference::Light;
        next.carry_backend_owned_from(&prev);

        assert_eq!(next.transfer.buffer_size_bytes, 1 << 20);
        assert_eq!(next.general.theme, ThemePreference::Light);
    }

    /// Found 2026-11-16 by the app leg's settings sweep: toggling any
    /// setting wiped `mobile.desktop_peer_id`. The modal saves its whole
    /// snapshot, taken before the backend minted the id (or a phone was
    /// paired), and `into_settings` rebuilt `mobile` from that snapshot.
    /// The desktop's identity and its paired phones are records the backend
    /// writes (`mobile_pair_commit`, `mobile_revoke`, the onboarding QR),
    /// never the modal: a save keeps them, and so does a reset.
    #[test]
    fn a_save_or_a_reset_keeps_the_desktops_mobile_identity_and_its_paired_phones() {
        let mut prev = Settings::default();
        prev.mobile.desktop_peer_id = "X85HX6J11747HBZHR0XBFTC780K3HVTJ".into();
        prev.mobile.pairings.push(MobilePairingEntry {
            label: "Phone".into(),
            phone_public_key_hex: "ab".repeat(32),
            paired_at: 1_700_000_000,
            push_target: None,
        });

        let mut saved = Settings::default();
        saved.mobile.auto_connect = !prev.mobile.auto_connect;
        saved.carry_backend_owned_from(&prev);
        assert_eq!(saved.mobile.desktop_peer_id, prev.mobile.desktop_peer_id);
        assert_eq!(saved.mobile.pairings, prev.mobile.pairings);
        // The modal's own mobile preference is still the modal's.
        assert_eq!(saved.mobile.auto_connect, !prev.mobile.auto_connect);

        let mut reset = Settings::default();
        reset.carry_install_records_from(&prev);
        assert_eq!(reset.mobile.desktop_peer_id, prev.mobile.desktop_peer_id);
        assert_eq!(reset.mobile.pairings, prev.mobile.pairings);
    }

    #[test]
    fn build_3_groups_round_trip_through_toml() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.toml");
        let s = settings_with_every_backend_owned_group_populated();
        s.save_to(&path).unwrap();
        let back = Settings::load_from(&path).unwrap();
        assert_eq!(back.schedules, s.schedules);
        assert_eq!(back.favorites, s.favorites);
        assert_eq!(back.queue.affinity_groups, s.queue.affinity_groups);
    }

    #[test]
    fn source_stability_defaults_to_warn_and_round_trips() {
        assert_eq!(
            Settings::default().transfer.source_stability,
            SourceStabilityChoice::Warn
        );
        for choice in [
            SourceStabilityChoice::Off,
            SourceStabilityChoice::Warn,
            SourceStabilityChoice::Recopy,
            SourceStabilityChoice::Fail,
        ] {
            assert_eq!(SourceStabilityChoice::from_wire(choice.as_str()), choice);
        }
        // An unknown wire value from a newer build degrades to the
        // default rather than erroring the whole settings load.
        assert_eq!(
            SourceStabilityChoice::from_wire("teleport"),
            SourceStabilityChoice::Warn
        );
    }
}
