//! Freally File Manager v1.1.0 — Tauri 2.x application shell.
//!
//! The Rust side wires the Phase 1–4 engines to the Svelte frontend:
//!
//! - `cli` — argv parsing for shell-integration entry points
//!   (`freally --enqueue <verb> <paths…>`). Stable across Phase 7
//!   (Windows COM DLL, macOS Finder Sync, Linux `.desktop` / KDE
//!   ServiceMenu / Thunar UCA all funnel through this surface).
//! - `commands` — the `#[tauri::command]` surface the UI calls into.
//! - `runner` — spawns one tokio task per queued job, bridges engine
//!   [`freally_core::CopyEvent`] onto the Tauri event bus, and keeps
//!   the queue's `bytes_done` / `files_done` / `state` fields in sync
//!   so a fresh `list_jobs` after a reconnect re-renders cleanly.
//! - `shell` — shared enqueue helper plus a dispatcher the
//!   single-instance plugin and the initial-launch setup hook both
//!   call to route a parsed [`cli::CliAction`] into the running app.
//! - `state::AppState` — shared `Queue` + globals incarnation, cloned
//!   into every command through `State<'_, AppState>`.
//! - `ipc` — serde DTOs that cross the boundary. Field names are
//!   camelCase to match idiomatic TypeScript; event names
//!   (`job-added`, `job-progress`, ...) are kebab-case constants.
//! - `i18n` — Fluent-lite loader: all 18 `.ftl` files are
//!   `include_str!`'d so the packaged binary is self-contained, with
//!   a minimal key-only parser that Phase 11 will replace with real
//!   `fluent-rs`.
//! - `icon` / `reveal` — path→icon classification and a
//!   "show in folder" bridge.
//!
//! Window defaults come from `tauri.conf.json` (720×480, min 560×360,
//! drag-drop enabled). The frontend learns about dropped paths via
//! the `tauri://drag-drop` window event which this crate translates
//! into the `drop-received` IPC event for the Svelte layer.

pub mod audit_commands;
#[cfg(windows)]
pub mod broker_auth;
pub mod bugreport;
pub mod certificate_commands;
pub mod cli;
pub mod clipboard;
pub mod clipboard_watcher;
pub mod cloud_commands;
pub mod collab_commands;
pub mod collisions;
pub mod commands;
// Roadmap 17.5aj — each copy from Explorer its own small panel, chained top to bottom.
pub mod copy_chain;
pub mod crypt_commands;
pub mod diag_sampler;
pub mod dropstack;
#[cfg(test)]
mod program_name_tests;
pub mod provenance_commands;
// Phase 17d — live UAC/pkexec/osascript privilege escalation: the
// caller-side spawner + JSON-RPC handshake to the elevated
// freally-helper, used by commands::retry_elevated.
pub mod backup_commands;
pub mod caption;
pub mod eject;
pub mod elevate;
pub mod elevate_batch;
pub mod errors;
pub mod eula;
pub mod explorer_hook;
pub mod failed_commands;
/// FFM-M20 — favorite sources / destinations / pairs + recent pairs.
pub mod favorites_commands;
pub mod filelist_commands;
pub mod filename_doctor;
pub mod global_paste;
pub mod hash_commands;
pub mod hashing;
pub mod i18n;
pub mod icon;
#[cfg(windows)]
pub mod instance_broker;
pub mod ipc;
pub mod ipc_safety;
pub mod job_gate;
pub mod keep_awake;
pub mod live_mirror;
pub mod mergeview_commands;
pub mod mobile_commands;
pub mod mount_commands;
mod notifications;
// Settings → Shell → Notify on job completion: the system's notice.
mod desktop_notice;
pub mod long_paths;
pub mod offload_commands;
mod outbox;
pub mod paste_chooser;
pub mod plugin_commands;
pub mod power;
pub mod preflight_report;
pub mod preview_commands;
pub mod queue_commands;
pub mod reaudit_commands;
pub mod recovery_commands;
pub mod report_util;
pub mod repository_commands;
pub mod reveal;
pub mod rival_handlers;
pub mod runas;
pub mod runner;
pub mod salvage_commands;
pub mod sanitize_commands;
/// FFM-M17 — install / list / remove user-level scheduled runs.
pub mod schedule_commands;
pub mod server_commands;
pub mod shell;
pub mod shell_commands;
pub mod shell_package;
pub mod sidecar_commands;
pub mod splash;
mod startup_settings;
pub mod state;
pub mod sync_commands;
/// FFM-M21 + FFM-M24 — portable-mode status and launch-at-login.
pub mod system_commands;
pub mod system_copy;
pub mod target_commands;
mod tasks;
pub mod thumbnail;
pub mod trash_commands;
pub mod undo_commands;
pub mod updater;
pub mod verify_progress;
pub mod windows_copy;

use std::sync::Mutex;

use tauri::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, DragDropEvent, Emitter, Manager, Runtime, WindowEvent};

use crate::cli::CliAction;
use crate::queue_commands::PinnedDestinationDto;
use crate::state::AppState;

/// Stable id of the main tray icon. Used to look the icon up via
/// [`AppHandle::tray_by_id`] when [`rebuild_tray_menu`] swaps in a
/// freshly-built menu after a pinned destination was added or
/// removed (Phase 45.6).
pub const TRAY_ICON_ID: &str = "freally-main-tray";

/// Tauri event name fired when the user clicks a pinned destination
/// in the tray menu. Payload is a [`PinnedDestinationDto`]; the
/// frontend listens via `EVENTS.trayTargetClicked` and stashes the
/// destination as the active drop target.
pub const EVENT_TRAY_TARGET_CLICKED: &str = "tray-target-clicked";

/// Menu-id prefix for dynamically-generated pinned-destination
/// items. The suffix after the colon is a stable 64-bit hash of the
/// row's `(label, path)` content (see [`tray_target_menu_id`]). The
/// menu-event handler decodes the hash and looks the row up in the
/// current pinned list — content-addressed so concurrent pin
/// reorders/removals between menu-build and click can never
/// misroute the event to the wrong destination.
const TRAY_TARGET_ID_PREFIX: &str = "tray-target:";

/// Hash a pinned destination into the suffix used in its tray menu
/// id. Stable for the lifetime of one process (DefaultHasher seeds
/// per-process); we never persist these ids, so cross-run stability
/// isn't required. 64 bits is more than enough headroom for the
/// `MAX_PINNED_DESTINATIONS = 50` cap enforced at the IPC layer.
fn tray_target_menu_id(p: &PinnedDestinationDto) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut h = DefaultHasher::new();
    p.label.hash(&mut h);
    p.path.hash(&mut h);
    format!("{TRAY_TARGET_ID_PREFIX}{:016x}", h.finish())
}

/// The tray menu's own words in the chosen language (an empty choice is
/// the system's); they were English in every language (the RC wiring
/// check, 2026-11-18).
fn tray_words(language: &str) -> [String; 3] {
    let locale = if language.is_empty() {
        crate::i18n::system_locale()
    } else {
        language.to_string()
    };
    let words = crate::i18n::translations(&locale);
    let word = |key: &str, english: &str| {
        words
            .get(key)
            .cloned()
            .unwrap_or_else(|| english.to_string())
    };
    [
        word("tray-show", "Show"),
        word("dropstack-tray-open", "Drop Stack"),
        word("tray-quit", "Quit"),
    ]
}

/// Build the main tray menu from the current pinned-destinations
/// snapshot. Static items (`Show`, `Drop Stack`, `Quit`) anchor the
/// menu; pinned destinations are inserted between Drop Stack and
/// Quit, separated by `PredefinedMenuItem::separator`. An empty
/// pinned list collapses to the original 3-item menu.
fn build_tray_menu<R: Runtime>(
    app: &AppHandle<R>,
    pinned: &[PinnedDestinationDto],
) -> tauri::Result<Menu<R>> {
    let language = app
        .try_state::<AppState>()
        .map(|s| s.settings_snapshot().general.language)
        .unwrap_or_default();
    let [show_word, dropstack_word, quit_word] = tray_words(&language);
    let show = MenuItem::with_id(app, "tray-show", show_word, true, None::<&str>)?;
    let dropstack = MenuItem::with_id(app, "tray-dropstack", dropstack_word, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "tray-quit", quit_word, true, None::<&str>)?;

    if pinned.is_empty() {
        return Menu::with_items(app, &[&show, &dropstack, &quit]);
    }

    // Build the dynamic pinned-destination items first so the
    // borrow check is satisfied when assembling the final
    // `&[&dyn IsMenuItem]` slice.
    let mut pinned_items: Vec<MenuItem<R>> = Vec::with_capacity(pinned.len());
    for p in pinned.iter() {
        let id = tray_target_menu_id(p);
        // Display "Label — Path" so the user can tell two same-
        // labelled rows apart at a glance.
        let display = format!("{} — {}", p.label, p.path);
        pinned_items.push(MenuItem::with_id(app, id, display, true, None::<&str>)?);
    }
    let sep_top = PredefinedMenuItem::separator(app)?;
    let sep_bot = PredefinedMenuItem::separator(app)?;

    let mut items: Vec<&dyn tauri::menu::IsMenuItem<R>> = Vec::new();
    items.push(&show);
    items.push(&dropstack);
    items.push(&sep_top);
    for it in &pinned_items {
        items.push(it);
    }
    items.push(&sep_bot);
    items.push(&quit);
    Menu::with_items(app, &items)
}

/// Rebuild the live tray menu in place. Cheap — invoked after every
/// `queue_pin_destination` / `queue_unpin_destination` so the menu
/// reflects the persisted list without the user having to relaunch.
pub fn rebuild_tray_menu<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let pinned = match app.try_state::<AppState>() {
        Some(s) => crate::queue_commands::queue_get_pinned_impl(s.inner()),
        None => Vec::new(),
    };
    let menu = build_tray_menu(app, &pinned)?;
    if let Some(tray) = app.tray_by_id(TRAY_ICON_ID) {
        tray.set_menu(Some(menu))?;
    }
    Ok(())
}

/// Resolve the menu id back to the pinned destination it was
/// generated from. Looks the row up by content hash, not by index,
/// so a concurrent pin reorder/removal between menu-build and click
/// returns `None` (the user dropped onto a stale menu — silently
/// no-op) instead of misrouting to whichever row now occupies the
/// old index slot.
fn pinned_target_for_menu_id<R: Runtime>(
    app: &AppHandle<R>,
    menu_id: &str,
) -> Option<PinnedDestinationDto> {
    if !menu_id.starts_with(TRAY_TARGET_ID_PREFIX) {
        return None;
    }
    let state = app.try_state::<AppState>()?;
    let pinned = crate::queue_commands::queue_get_pinned_impl(state.inner());
    pinned
        .into_iter()
        .find(|p| tray_target_menu_id(p) == menu_id)
}

/// Phase 49b — resolve the chunk-store root from settings
/// (`location_override`, else [`freally_chunk::default_chunk_store_path`]),
/// open it **once**, and build the unified [`freally_chunk::Repository`]
/// over that *same* shared handle. Returns `None` on any failure — the
/// Library tab then surfaces "repository-unavailable", exactly as the old
/// per-call transient open did.
///
/// Opening is independent of `ChunkStoreSettings::enabled`: an
/// already-populated store stays readable in the Library even when the
/// user has turned *recording* off, and the recovery web UI (which shares
/// this handle) can start regardless of the chunk-store toggle. An empty
/// store is cheap — the GB-scale cost is the chunk bytes themselves, which
/// only accumulate when recording is on.
/// Bridge the settings-layer compression mirror to the chunk crate's
/// `RepoCompression` (Phase 49h). Lives here because `freally-settings`
/// has no `freally-chunk` edge.
pub(crate) fn compression_from_settings(
    c: &freally_settings::RepoCompressionSettings,
) -> freally_chunk::RepoCompression {
    use freally_chunk::{CompressionLevel, RepoCompression};
    use freally_settings::RepoCompressionSettings as S;
    match *c {
        S::Off => RepoCompression::Off,
        S::Auto { level } => RepoCompression::Auto {
            level: CompressionLevel(level),
        },
        S::Always { level } => RepoCompression::Always {
            level: CompressionLevel(level),
        },
    }
}

fn open_repository_blocking(
    settings: &freally_settings::Settings,
) -> Option<(
    std::sync::Arc<freally_chunk::ChunkStore>,
    Option<std::sync::Arc<freally_chunk::Repository>>,
)> {
    /// Resolve `chunk_store.remote_backend` into a cached object-store
    /// backend, or `None` to fall back to the local store.
    fn build_remote_pack_backend(
        cs: &freally_settings::ChunkStoreSettings,
        settings: &freally_settings::Settings,
        root: &std::path::Path,
    ) -> Option<Box<dyn freally_chunk::BlobBackend>> {
        let entry = settings
            .remotes
            .backends
            .iter()
            .find(|b| b.name == cs.remote_backend)?;
        let dto = match cloud_commands::entry_to_cloud_backend(entry) {
            Ok(b) => b,
            Err(e) => {
                tracing::warn!(error = %e, name = %cs.remote_backend, "repository remote is misconfigured; using the local store");
                return None;
            }
        };
        // Startup runs before any portable credential unlock, so a
        // portable install cannot read its remote secret yet. Falling
        // back to the local store is the honest outcome — the
        // alternative is an unopenable Library at every launch.
        if freally_settings::portable::portable_root().is_some() {
            tracing::warn!(
                name = %cs.remote_backend,
                "a remote-backed repository needs the portable credential file unlocked; using the local store"
            );
            return None;
        }
        let secret = freally_cloud::Credentials::Keychain
            .load(&dto.name)
            .ok()
            .flatten();
        let remote = match freally_chunk_remote::OpendalBackend::new(&dto, secret.as_deref()) {
            Ok(b) => b,
            Err(e) => {
                tracing::warn!(error = %e, name = %cs.remote_backend, "cannot open the repository remote; using the local store");
                return None;
            }
        };
        let cache_dir = if cs.remote_cache_dir.is_empty() {
            root.join("cache")
        } else {
            std::path::PathBuf::from(&cs.remote_cache_dir)
        };
        Some(Box::new(freally_chunk_remote::CachingBackend::new(
            remote, cache_dir,
        )))
    }

    let cs = &settings.chunk_store;
    let root = if let Some(r) =
        freally_settings::portable::portable_root().filter(|_| cs.location_override.is_empty())
    {
        r.join("chunks")
    } else if cs.location_override.is_empty() {
        match freally_chunk::default_chunk_store_path() {
            Ok(p) => p,
            Err(e) => {
                tracing::warn!(error = %e, "cannot resolve chunk store path; Library unavailable");
                return None;
            }
        }
    } else {
        std::path::PathBuf::from(&cs.location_override)
    };
    // Open ONLY when the store is enabled or already exists on disk. A
    // brand-new user who never enabled it then pays nothing — no directory,
    // no redb file, and no process-lifetime exclusive `index.redb` lock that
    // would block the CLI (`freally migrate`/`export`) against the same
    // default store. An existing store is opened regardless so the Library
    // still shows prior data when recording is off.
    if !cs.enabled && !root.join("index.redb").exists() {
        return None;
    }
    // Phase 50g — when a cloud remote is named, the store's packs live
    // in that object store: appended locally, uploaded once per pack on
    // rollover, and read back through a local read-through cache.
    // Anything that fails here degrades to the plain local store rather
    // than leaving the Library unavailable.
    let remote_backend = if cs.remote_backend.is_empty() {
        None
    } else {
        build_remote_pack_backend(cs, settings, &root)
    };

    let opened = match remote_backend {
        Some(backend) => freally_chunk::ChunkStore::open_with_backend(
            &root,
            freally_chunk::PACK_ROLLOVER_BYTES,
            backend,
        ),
        None => freally_chunk::ChunkStore::open(&root),
    };
    let store = match opened {
        Ok(s) => std::sync::Arc::new(s),
        Err(e) => {
            tracing::warn!(error = %e, path = %root.display(), "chunk store open failed; Library + recovery unavailable");
            return None;
        }
    };
    // A broken/unwritable catalog (`repository.redb`) must NOT discard the
    // good chunk store: recovery + mount only need the store, so they stay
    // available while the Library (which needs the snapshot catalog) degrades
    // to "repository-unavailable".
    let repository = match freally_chunk::Repository::with_store(store.clone()) {
        Ok(mut r) => {
            // Phase 49h — apply the persisted at-rest compression policy.
            r.set_compression(compression_from_settings(&cs.compression));
            Some(std::sync::Arc::new(r))
        }
        Err(e) => {
            tracing::warn!(error = %e, "repository catalog open failed; Library unavailable (chunk store still serves recovery/mount)");
            None
        }
    };
    Some((store, repository))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let argv: Vec<std::ffi::OsString> = std::env::args_os().collect();

    // The runs the app starts elevated do their one job before anything
    // else: no panic hook writing reports, no portable folder made, no
    // user settings read as Administrator, where a junction planted in a
    // user folder could redirect what an elevated process writes
    // (Gemini's review, S-14).
    match cli::parse_args(argv.clone()) {
        // Other apps' copy takeovers, removed.
        Ok(CliAction::RemoveCopyHandlers(clsids)) => {
            std::process::exit(rival_handlers::run_remove_elevated(&clsids));
        }
        Ok(CliAction::TrustShellPackage) => {
            std::process::exit(shell_package::run_trust_elevated());
        }
        // Windows' long paths turned on.
        Ok(CliAction::EnableLongPaths) => {
            std::process::exit(long_paths::run_enable_elevated());
        }
        _ => {}
    }

    // Opt-in bug reporting: the hook only writes a scrubbed file to
    // disk. Nothing is transmitted, and the next launch asks the user
    // before anything leaves the machine.
    bugreport::install_panic_hook();

    // FFM-M21 — decide portable mode *first*. `freally_settings::portable`
    // caches its answer the first time anything asks for a path, and
    // `Settings::default_path()` is reached well before argv dispatch —
    // so setting this later would leave the app reading settings from
    // one root and writing them to another.
    if freally_settings::portable::init(cli::portable_requested(&argv))
        && let Err(e) = freally_settings::portable::ensure_root()
    {
        eprintln!("freally: could not create the portable data directory: {e}");
    }

    // The preferences a start honours before anything else (the RC wiring
    // check: Log level, Single instance, History retention and the history's
    // Database path were saved and read by nothing). Loaded once, here.
    let (settings, settings_path) = load_settings_blocking();

    // Wave-2 observability — install a default tracing subscriber so
    // structured `tracing::warn!` / `info!` / `debug!` calls from the
    // platform + core engines + runner land on stderr instead of being
    // silently dropped. The level is Settings → Advanced's, unless
    // `FREALLY_LOG` overrides it; a try-init keeps a future audit-side
    // reconfiguration (Phase 34's `AuditLayer`) from panicking on a
    // double-set.
    init_tracing_subscriber(settings.advanced.log_level);

    let action = cli::parse_args(argv.clone()).unwrap_or_else(|err| {
        // Flag errors print the reason + the usage block and launch
        // normally, so a mis-typed shell extension argv never strands
        // the user with a silent no-op. The binary's primary purpose
        // is still the GUI.
        eprintln!("freally: {err}");
        eprintln!("{}", cli::HELP);
        CliAction::Run
    });

    match &action {
        CliAction::PrintHelp => {
            println!("{}", cli::HELP);
            return;
        }
        CliAction::PrintVersion => {
            println!("freally {}", cli::VERSION);
            return;
        }
        // The installers: write the Explorer entries after an install (as
        // the setting says), remove them before an uninstall.
        CliAction::RegisterShell => {
            shell_commands::ensure_context_menu_registration(settings.shell.context_menu_enabled);
            // An update (roadmap 17.5s: the program's new name): the copy
            // handler's AppPath and its Run entry point at this program before
            // it is first opened.
            explorer_hook::write_engine(
                settings.shell.paste_engine,
                settings.shell.copy_handler_scroll_lock,
            );
            // An update: the Windows 11 menu package follows the new app.
            shell_package::refresh_if_installed();
            return;
        }
        CliAction::UnregisterShell => {
            if let Err(e) = shell_commands::sync_context_menu_registration(false) {
                eprintln!("[shell-context-menu] {e}");
            }
            if let Err(e) = shell_package::remove() {
                eprintln!("[shell-package] {e}");
            }
            return;
        }
        // The copy handler with the app closed: no window, no Tauri.
        CliAction::CopyHandler => {
            explorer_hook::run_resident();
            return;
        }
        // The elevated runs were dispatched at the top of `run`.
        _ => {}
    }

    // Phase 40 — second-instance fast bail. If our process-wide
    // mutex is already owned, a sibling `freally-ui` is already
    // running; forward our argv through the named-pipe broker
    // instead of doing the full Tauri boot. Saves ~5-7 seconds
    // per `--enqueue` invocation on Windows. On any failure
    // (no server, pipe busy, write error) we fall through to the
    // normal first-instance boot — the existing
    // tauri-plugin-single-instance still kicks in inside
    // builder.run() as a safety net.
    //
    // The mutex is claimed by every launch that gets this far, a plain one
    // included: only the shell-extension launches used to ask, so after a
    // normal start no instance owned it, every later shell launch took
    // itself for the first and paid the whole boot (Gemini's review, B-23).
    #[cfg(windows)]
    let second_instance = instance_broker::is_second_instance();
    #[cfg(windows)]
    if second_instance
        && matches!(
            &action,
            CliAction::Enqueue(_)
                | CliAction::Hash(_)
                | CliAction::Paste(_)
                | CliAction::Handoff(_)
        )
    {
        let argv: Vec<String> = std::env::args().collect();
        match instance_broker::try_forward_argv(&argv) {
            Ok(()) => return,
            Err(e) => {
                eprintln!("[broker] forward failed, falling through to full boot: {e}");
                // fall through; normal boot path will set up the
                // single-instance plugin + builder.run() will
                // detect + forward via the older mechanism.
            }
        }
    }

    // The setup hook consumes this once; the Mutex<Option<_>> lets
    // the closure be `Fn` (Tauri's setup bound) while still allowing
    // a one-shot move-out on first call.
    let initial_action = Mutex::new(Some(action));

    // FFM-M24 — captured for the setup hook below, which decides
    // whether the main window is shown at all.
    // A launch by a paste from Explorer starts in the tray: the chooser (or
    // Windows' own copy) comes up alone, and the main window only if
    // Freally is chosen.
    let start_minimized = cli::start_minimized_requested(&argv)
        || matches!(
            &initial_action.lock().ok().and_then(|g| g.clone()),
            Some(CliAction::Paste(_) | CliAction::Handoff(_))
        );
    let mut builder = tauri::Builder::default();

    // Single-instance plugin: routes a second launch's argv back to
    // the first live instance, which re-parses and dispatches. Only when
    // Settings → General asks for one instance (it is on by default);
    // `--enqueue` copies reach a running app through the instance broker
    // either way.
    #[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
    if settings.general.single_instance {
        builder = builder.plugin(tauri_plugin_single_instance::init(
            |app: &tauri::AppHandle, argv: Vec<String>, _cwd: String| {
                let os_argv: Vec<std::ffi::OsString> =
                    argv.into_iter().map(std::ffi::OsString::from).collect();
                match cli::parse_args(os_argv) {
                    Ok(a) => shell::dispatch_cli_action(app, a),
                    Err(err) => {
                        eprintln!("freally: second invocation rejected: {err}");
                    }
                }
            },
        ));
    }

    // Phase 9 — open (or create) the SQLite history at the OS
    // user-data directory. Failure is non-fatal: the app still
    // launches with `history: None`, the runner skips recording,
    // and the history drawer shows a typed "unavailable" message.
    // Its place is Settings → Advanced's Database path when one is
    // chosen, else the portable root's, else the OS data folder.
    let history = open_history_blocking(startup_settings::history_location(
        freally_settings::portable::portable_root(),
        settings.advanced.database_path.as_deref(),
    ));

    // History retention (Settings → Advanced): rows older than its days
    // are purged once each start, off the start's own path.
    if let (Some(history), Some(days)) = (
        history.clone(),
        startup_settings::retention_days(settings.advanced.history_retention_days),
    ) {
        tauri::async_runtime::spawn(async move {
            match history.purge_older_than(days).await {
                Ok(n) if n > 0 => tracing::info!(purged = n, days, "history retention"),
                Ok(_) => {}
                Err(e) => tracing::warn!(error = %e, "history retention failed"),
            }
        });
    }

    // Phase 12 — the preferences were loaded first thing (above). The
    // profiles store: a bogus `settings-profiles/` directory just
    // surfaces an empty profile list.
    let profiles = match freally_settings::ProfileStore::default_store() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("freally: profiles store init failed: {e}");
            freally_settings::ProfileStore::new(std::path::PathBuf::new())
        }
    };

    let app_state = state::AppState::new_with(history, settings, settings_path, profiles);

    // Phase 32 — hydrate the cloud-backend registry from the
    // `Settings::remotes.backends` mirror so the first
    // `test_backend_connection` hits memory instead of re-parsing
    // TOML. Best-effort — invalid rows are skipped with a stderr
    // log; a later upsert from the Add-backend wizard brings the
    // registry back in sync with disk.
    {
        let snap = app_state.settings_snapshot();
        cloud_commands::hydrate_registry_from_settings(&app_state.cloud_backends, &snap);
    }

    // Phase 20 — open the resume journal alongside history. Failure
    // is non-fatal: the runner skips checkpointing and the resume
    // modal stays empty, but the app still launches.
    let opened_journal = match freally_settings::portable::portable_root() {
        Some(root) => freally_journal::Journal::open(&root.join("freally-journal.redb")),
        None => freally_journal::Journal::open_default(),
    };
    let app_state = match opened_journal {
        Ok(j) => {
            let unfinished = j.unfinished().unwrap_or_else(|e| {
                eprintln!("freally: journal scan at startup failed: {e}");
                Vec::new()
            });
            app_state.with_journal(j, unfinished)
        }
        Err(e) => {
            eprintln!("freally: journal open failed: {e}");
            app_state
        }
    };

    // Phase 49b — open the unified chunk repository ONCE and share the
    // single handle with every consumer (Library IPC, the recovery web
    // UI, the mount backend, the delta-resume sink). This replaces the
    // old per-call transient open: redb takes an exclusive file lock on
    // `index.redb`, so a second concurrent `ChunkStore::open` would block
    // — holding one shared handle is what makes a process-lifetime open
    // safe. Opening is unconditional, like history + the journal above;
    // whether copy/sync actually records into it is gated separately in
    // the runner by `ChunkStoreSettings::enabled` + the `snapshot_on_*`
    // toggles. A `None` here is non-fatal — the Library tab surfaces
    // "repository-unavailable", exactly as the transient-open path did.
    let app_state = match open_repository_blocking(&app_state.settings_snapshot()) {
        Some((store, repo)) => app_state.with_repository(store, repo),
        None => app_state,
    };

    // Post-Phase-12 — system-wide paste hotkey. The plugin registers
    // no combos at build time; `global_paste::register_paste_shortcut`
    // does that from the setup hook based on live settings. Handler
    // dispatches to `handle_paste_press`, which reads the clipboard
    // and funnels files through the existing shell-enqueue event.
    let paste_handler =
        |app: &tauri::AppHandle,
         shortcut: &tauri_plugin_global_shortcut::Shortcut,
         event: tauri_plugin_global_shortcut::ShortcutEvent| {
            // Compared as shortcuts, not as text (Gemini's review, B-31).
            if !crate::global_paste::shortcut_matches(app, shortcut, event.state()) {
                return;
            }
            crate::global_paste::handle_paste_press(app);
        };

    builder
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(paste_handler)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        // Phase 16 — the Tauri updater plugin is now wired. The
        // `[plugins.updater]` block in `tauri.conf.json` carries the
        // real ed25519 (minisign) pubkey + the owned GitHub Releases
        // endpoint, and `bundle.createUpdaterArtifacts` is true so the
        // release pipeline emits signed bundles + `latest.json`. The
        // plugin verifies every download against the compiled-in
        // pubkey before installing. (`updater.rs` still contains the
        // manifest-prefetch + 24h-throttle helper layered on top.)
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(app_state)
        .on_window_event(|window, event| {
            match event {
                WindowEvent::DragDrop(DragDropEvent::Drop { paths, .. })
                    if drop_is_the_main_windows(window.label()) =>
                {
                    eprintln!(
                        "[drop-received] paths={}",
                        paths
                            .iter()
                            .map(|p| p.to_string_lossy().into_owned())
                            .collect::<Vec<_>>()
                            .join(" | ")
                    );
                    let dto = ipc::DropReceivedDto {
                        paths: paths
                            .iter()
                            .map(|p| p.to_string_lossy().into_owned())
                            .collect(),
                    };
                    let _ = window.app_handle().emit(ipc::EVENT_DROP_RECEIVED, dto);
                }
                // Phase 16 — "Minimize to tray on close". When the user
                // toggles the General-tab checkbox ON, pressing the
                // window's X button hides the window into the tray
                // instead of tearing down the process. The tray icon
                // registered below keeps the runtime alive and lets
                // the user restore / quit from its menu.
                // ⛔ The main window's only: the paste chooser, the intro and
                // the Drop Stack close as asked (found 2026-11-17 by the app
                // leg: with a copy resuming, closing the chooser held it open
                // behind "Cancel running jobs?").
                WindowEvent::CloseRequested { .. } if window.label() != "main" => {}
                // A copy chain panel closed by any means leaves the chain, which closes up.
                WindowEvent::Destroyed => {
                    copy_chain::on_destroyed(window.app_handle(), window.label());
                }
                WindowEvent::CloseRequested { api, .. } => {
                    let handle = window.app_handle();
                    if let Some(state) = handle.try_state::<AppState>() {
                        let minimize = state.settings_snapshot().general.minimize_to_tray;
                        if minimize {
                            // "Minimize to tray" on — the X hides the
                            // window instead of exiting; no jobs touched.
                            api.prevent_close();
                            let _ = window.hide();
                        } else if has_jobs_in_progress(state.inner()) {
                            // Exiting for real with work in flight — hold
                            // the close and confirm first. On Yes we cancel
                            // everything + exit; on No the window stays.
                            // (No prompt when nothing is running.)
                            api.prevent_close();
                            confirm_cancel_and_exit(handle.clone());
                        }
                        // else: exiting with nothing running — let it close.
                    }
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            // First-run EULA acceptance gate (public-release requirement):
            // the frontend blocks the main UI until `eula_status` reports
            // the current version accepted.
            eula::eula_status,
            eula::eula_accept,
            eula::eula_decline_quit,
            // Roadmap 17.5f — the caption follows the theme, draws no title.
            caption::caption_set,
            // FFM-M01 — Explorer copy-verb takeover status + revert,
            // and the paste chooser's plain "System copy / move".
            shell::shell_take_pending,
            rival_handlers::copy_rivals_list,
            rival_handlers::copy_rivals_remove,
            shell_package::shell_package_status,
            shell_package::shell_package_set,
            long_paths::long_paths_status,
            long_paths::long_paths_enable,
            target_commands::list_drives,
            target_commands::open_folders,
            paste_chooser::paste_choice_request,
            splash::splash_finished,
            splash::splash_seen,
            paste_chooser::paste_choose,
            // Roadmap 17.5aj — the copy chain's panels.
            copy_chain::chain_open,
            copy_chain::chain_state,
            copy_chain::chain_drag,
            copy_chain::chain_expand,
            copy_chain::chain_restore,
            copy_chain::chain_leave,
            windows_copy::explorer_icon,
            shell_commands::system_paste,
            // FFM-M02 — transactional undo (preview + apply + Ctrl+Z).
            undo_commands::undo_plan,
            undo_commands::undo_apply,
            undo_commands::undo_last_candidate,
            // FFM-M03 — plain delete-to-trash.
            trash_commands::trash_delete,
            // FFM-M04 — eject / safely-remove a destination volume.
            eject::eject_volume,
            // FFM-M07 — failed-file ledger + export.
            failed_commands::job_failed_items,
            failed_commands::export_failed_items,
            // FFM-M08 — checksum sidecar create + verify.
            sidecar_commands::sidecar_create,
            sidecar_commands::sidecar_verify,
            // FFM-M09 — hash inspector + clipboard compare.
            hash_commands::hash_inspect,
            hash_commands::hash_parse_digest,
            // FFM-M10 — copy-verification certificate export.
            certificate_commands::export_job_certificate,
            provenance_commands::provenance_key_status,
            provenance_commands::provenance_keygen,
            provenance_commands::provenance_import_key,
            provenance_commands::provenance_export_public_key,
            // FFM-M11 — verify-only re-audit (writes nothing).
            reaudit_commands::reaudit_run,
            // FFM-M12 — cross-filesystem filename doctor.
            filename_doctor::filename_doctor_scan,
            filename_doctor::filename_doctor_apply,
            // FFM-M13 — file-list import as a copy source.
            filelist_commands::filelist_import,
            filelist_commands::filelist_plan,
            filelist_commands::filelist_prepare_dirs,
            // FFM-M14 — preflight / dry-run report export.
            preflight_report::export_preflight_report,
            // FFM-M15 — damaged-media salvage (explicit, never automatic).
            salvage_commands::salvage_copy,
            // FFM-M16 — whole-job elevated batch with a consent ledger.
            elevate_batch::elevate_batch_ledger,
            elevate_batch::elevate_batch_apply,
            commands::start_copy,
            commands::start_move,
            commands::pause_job,
            commands::resume_job,
            commands::cancel_job,
            commands::remove_job,
            commands::pause_all,
            commands::resume_all,
            commands::cancel_all,
            // Phase 42 / Gap #14 — Tauri 2.0 Channel<T> opt-in for
            // hot-path progress. Frontend stays on `listen` until a
            // future phase migrates it.
            commands::list_jobs,
            commands::globals,
            commands::file_icon,
            commands::reveal_in_folder,
            commands::translations,
            commands::available_locales,
            commands::system_locale,
            // Phase 8 — error / collision / log surface.
            commands::resolve_error,
            commands::resolve_collision,
            commands::error_log,
            commands::clear_error_log,
            commands::error_log_export,
            commands::retry_elevated,
            commands::quick_hash_for_collision,
            // Phase 9 — SQLite history surface.
            commands::history_search,
            commands::history_items,
            commands::history_purge,
            commands::history_export_csv,
            commands::history_rerun,
            // Phase 10 — cumulative totals + daily buckets + reset.
            commands::history_totals,
            commands::history_daily,
            commands::history_clear_all,
            commands::history_delete,
            // Phase 12 — settings + profiles + debug hook.
            commands::get_settings,
            commands::default_settings,
            commands::update_settings,
            commands::reset_settings,
            commands::list_profiles,
            commands::save_profile,
            commands::load_profile,
            commands::delete_profile,
            commands::export_profile,
            commands::import_profile,
            commands::post_completion_action,
            // Phase 14 — preflight free-space + path-size probes.
            commands::destination_free_bytes,
            commands::path_total_bytes,
            commands::path_sizes_individual,
            commands::path_metadata,
            commands::enumerate_tree_files,
            // Phase 15 — auto-update manifest check + dismiss.
            commands::updater_check_now,
            commands::updater_dismiss_version,
            // Phase 19a — disk-backed scan lifecycle.
            // Phase 20 — durable resume journal surface.
            commands::pending_resumes,
            commands::discard_resume,
            commands::discard_all_resumes,
            // Phase 21 — bandwidth shape introspection + schedule lint.
            commands::current_shape_rate,
            commands::validate_schedule_spec,
            // Phase 22 — aggregate conflict dialog (thumbnails +
            // per-pattern rules + conflict profiles).
            commands::thumbnail_for,
            commands::add_conflict_rule,
            commands::current_conflict_rules,
            commands::list_conflict_profiles,
            commands::save_conflict_profile,
            commands::delete_conflict_profile,
            commands::set_active_conflict_profile,
            // Phase 25 — two-way sync pair management + lifecycle.
            sync_commands::list_sync_pairs,
            sync_commands::add_sync_pair,
            sync_commands::remove_sync_pair,
            sync_commands::start_sync,
            sync_commands::sync_engine_get,
            sync_commands::sync_engine_set,
            sync_commands::pause_sync,
            sync_commands::resume_sync,
            sync_commands::cancel_sync,
            sync_commands::sync_resolve_conflict,
            // Phase 26 — live-mirror loop lifecycle.
            live_mirror::start_live_mirror,
            live_mirror::stop_live_mirror,
            // Phase 28 — tray-resident Drop Stack.
            dropstack::dropstack_add,
            dropstack::dropstack_remove,
            dropstack::dropstack_clear,
            dropstack::dropstack_list,
            dropstack::dropstack_copy_all_to,
            dropstack::dropstack_move_all_to,
            // Phase 29 — destination picker + drag-out staging.
            commands::list_directory,
            commands::list_roots,
            // Phase 31 — power-aware copying test-inject IPC.
            // Phase 32 — cloud backend matrix CRUD + test-connection.
            cloud_commands::list_backends,
            cloud_commands::add_backend,
            cloud_commands::update_backend,
            cloud_commands::remove_backend,
            cloud_commands::test_backend_connection,
            // Phase 32c — local <-> backend transfer.
            cloud_commands::copy_local_to_backend,
            cloud_commands::copy_backend_to_local,
            cloud_commands::cancel_cloud_transfers,
            cloud_commands::active_cloud_transfer_count,
            bugreport::bug_report_context,
            bugreport::bug_report_preview,
            bugreport::bug_report_submit,
            bugreport::bug_report_picture,
            bugreport::bug_report_clear_crash,
            bugreport::bug_report_simulate,
            mergeview_commands::merge_detect,
            mergeview_commands::merge_image_compare,
            mergeview_commands::merge_image_blend,
            mergeview_commands::merge_psd_layers,
            mergeview_commands::merge_audio_compare,
            mergeview_commands::merge_video_compare,
            mergeview_commands::merge_pdf_compare,
            mergeview_commands::merge_ffmpeg_status,
            mergeview_commands::merge_video_thumbnails,
            mergeview_commands::merge_ffmpeg_prefs_get,
            mergeview_commands::merge_ffmpeg_prefs_set,
            collab_commands::collab_roster,
            collab_commands::collab_add_member,
            collab_commands::collab_remove_member,
            collab_commands::collab_generate_identity,
            collab_commands::collab_sas,
            collab_commands::collab_encrypt,
            collab_commands::collab_decrypt,
            cloud_commands::portable_credentials_status,
            cloud_commands::portable_credentials_unlock,
            cloud_commands::portable_credentials_lock,
            // Phase 33 — mount-as-filesystem CRUD.
            mount_commands::list_mounts,
            mount_commands::mount_snapshot,
            mount_commands::unmount_snapshot,
            mount_commands::mount_repo_snapshot,
            mount_commands::unmount_repo_snapshot,
            mount_commands::mount_backend_name,
            // Phase 34 — audit log export + WORM mode.
            audit_commands::audit_status,
            audit_commands::audit_test_write,
            audit_commands::audit_verify,
            audit_commands::audit_verify_file,
            // Phase 35 — encryption + compression status surface.
            crypt_commands::crypt_status,
            // Phase 37 follow-up — mobile pairing + push +
            // PeerJS data-channel command dispatcher.
            mobile_commands::mobile_pair_start,
            mobile_commands::mobile_pair_status,
            mobile_commands::mobile_pair_commit,
            mobile_commands::mobile_pair_stop,
            mobile_commands::mobile_revoke,
            mobile_commands::mobile_send_test_push,
            mobile_commands::mobile_handle_remote_command,
            mobile_commands::mobile_onboarding_qr,
            mobile_commands::mobile_onboarding_dismiss,
            mobile_commands::mobile_validate_broker,
            mobile_commands::mobile_pair_sas,
            // Phase 39 — browser-accessible recovery UI.
            recovery_commands::recovery_status,
            recovery_commands::recovery_apply,
            recovery_commands::recovery_rotate_token,
            // Phase 48 — server mode + observability (Settings → Server).
            server_commands::server_status,
            server_commands::server_start,
            server_commands::server_stop,
            // Phase 40 Part B — SMB compression probe + cloud-VM
            // offload-template wizard.
            offload_commands::render_offload_template,
            // Phase 41 — pre-execution tree-diff preview.
            preview_commands::compute_tree_diff,
            // Phase 42 Part B — per-file rolling versions panel.
            // Phase 49 — unified chunk repository (Library tab).
            repository_commands::repository_stats,
            repository_commands::repository_snapshots,
            // Phase 49o — snapshot diff / compare.
            repository_commands::repository_diff,
            // Phase 49r — statistics / report.
            repository_commands::repository_report,
            repository_commands::repository_export_report,
            // Phase 49h — at-rest compression policy.
            repository_commands::repository_compression_get,
            repository_commands::repository_compression_set,
            // Phase 49i — full compaction (task-based).
            repository_commands::repository_compact,
            // Phase 49k — multi-repository management.
            repository_commands::repository_list,
            repository_commands::repository_create,
            repository_commands::repository_connect,
            repository_commands::repository_set_active,
            repository_commands::repository_disconnect,
            repository_commands::repository_change_password,
            // Phase 49l — Sources dashboard.
            repository_commands::repository_sources,
            // Phase 49n — verify & repair.
            repository_commands::repository_verify,
            repository_commands::repository_repair,
            // Phase 49j — tasks & progress center.
            tasks::tasks_list,
            tasks::task_cancel,
            // Phase 49c — backup sources ("Back up now").
            backup_commands::sources_list,
            backup_commands::sources_add,
            backup_commands::sources_update,
            backup_commands::sources_remove,
            backup_commands::backup_now,
            // Phase 49e — per-source retention + prune.
            backup_commands::sources_set_retention,
            backup_commands::repository_prune,
            backup_commands::repository_prune_preview,
            // Phase 49f — per-source scheduling.
            backup_commands::sources_set_schedule,
            backup_commands::backup_sources_status,
            // Phase 49d — restore browser.
            repository_commands::snapshot_tree,
            repository_commands::restore_preview,
            repository_commands::restore_paths,
            repository_commands::repository_forget,
            repository_commands::repository_gc,
            // Phase 49p — pinning / metadata / pin-protected prune.
            repository_commands::repository_set_pinned,
            repository_commands::repository_set_label,
            repository_commands::repository_set_description,
            repository_commands::repository_set_tags,
            repository_commands::repository_list_keys,
            repository_commands::repository_add_key,
            repository_commands::repository_remove_key,
            repository_commands::repository_generate_recovery_key,
            repository_commands::repository_replicate,
            repository_commands::repository_remote_get,
            repository_commands::repository_remote_set,
            repository_commands::repository_prune_policy,
            // Phase 49q — notifications (toggles + test current webhook destinations).
            notifications::notifications_get,
            notifications::notifications_set,
            notifications::notifications_test,
            // Notify on job completion (Settings → Shell).
            desktop_notice::show_desktop_notice,
            // Phase 44.2 — SSD-aware whole-drive sanitize IPC.
            sanitize_commands::sanitize_list_devices,
            sanitize_commands::sanitize_capabilities_cmd,
            sanitize_commands::sanitize_run,
            sanitize_commands::sanitize_free_space_trim,
            // Phase 45.2 — named-queue / drag-merge / F2-mode IPC.
            queue_commands::queue_list,
            queue_commands::queue_merge,
            queue_commands::queue_set_f2_mode,
            queue_commands::queue_pin_destination,
            queue_commands::queue_get_pinned,
            queue_commands::queue_unpin_destination,
            // FFM-M18 — manual override of physical-drive detection.
            queue_commands::queue_get_affinity,
            queue_commands::queue_set_affinity,
            // FFM-M19 — per-job priority and queue move.
            queue_commands::queue_boost_job,
            queue_commands::queue_clear_boost,
            // FFM-M17 — install / list / remove user-level schedules.
            schedule_commands::schedule_list,
            schedule_commands::schedule_save,
            schedule_commands::schedule_remove,
            // FFM-M20 — favorites & recent pairs.
            favorites_commands::favorites_list,
            favorites_commands::favorites_save,
            favorites_commands::favorites_remove,
            favorites_commands::favorites_recent_pairs,
            // FFM-M21 + FFM-M24 — portable status, launch at login.
            system_commands::portable_status,
            system_commands::autostart_status,
            system_commands::autostart_set,
            // Phase 46.6 — Settings → Plugins UI. The plugin store
            // lives at `<config_dir>/plugins/`; these commands
            // round-trip enable/disable/grant state through
            // `state.toml` files and surface the on-disk manifest +
            // capabilities to the Settings panel. See
            // `plugin_commands.rs` for the full lifecycle.
            plugin_commands::plugin_list,
            plugin_commands::plugin_enable,
            plugin_commands::plugin_disable,
            plugin_commands::plugin_install_from_file,
            plugin_commands::plugin_install_from_url,
            plugin_commands::plugin_grant_capability,
            plugin_commands::plugin_revoke_capability,
        ])
        .setup(move |app| {
            // Phase 44.2b — install the platform-native CoW probe so
            // `freally-secure-delete::shred_file` refuses honestly
            // on Btrfs / ZFS / APFS / bcachefs / ReFS. First-set wins
            // per OnceLock; calling once at startup is correct.
            freally_secure_delete::set_cow_probe(freally_platform::is_cow_filesystem);

            // The thumbnail cache's month-old entries, once a start, off the
            // window's thread (the owner's yes, 2026-12-03).
            std::thread::spawn(|| {
                crate::thumbnail::sweep_cache(crate::thumbnail::THUMB_MAX_AGE_MS)
            });

            // FFM-M18 — push the persisted queue-affinity overrides into
            // the live registry. Without this a restart silently drops
            // every override until the user reopens the Queue pane, and
            // the first copies after launch route by the very
            // detection the user corrected.
            if let Some(s) = app.try_state::<AppState>() {
                crate::queue_commands::apply_persisted_affinity(s.inner());
            }

            // FFM-M24 — launch minimized when the login item started us.
            // The window is created hidden-capable by Tauri; skipping the
            // show keeps a login launch in the tray, which is the entire
            // point of the feature.
            if start_minimized && let Some(win) = app.get_webview_window("main") {
                let _ = win.hide();
            }

            // Phase 40 — start the named-pipe broker that future
            // `--enqueue` invocations talk to instead of booting a
            // second Tauri instance. See `instance_broker.rs`.
            // Windows-only — macOS/Linux still rely on
            // tauri-plugin-single-instance's argv-forwarding path.
            #[cfg(windows)]
            instance_broker::start_pipe_server(app.handle().clone());

            // Phase 16 / 28 / 45.6 — tray icon + dynamic menu. Visible
            // regardless of the "minimize to tray" setting; the
            // setting only changes what the window's close button
            // does. Phase 28 added the Drop Stack entry between Show
            // and Quit; Phase 45.6 inserts pinned destinations
            // between them via `build_tray_menu` and rebuilds the
            // menu on every pin/unpin via [`rebuild_tray_menu`].
            let pinned_initial = match app.try_state::<AppState>() {
                Some(s) => crate::queue_commands::queue_get_pinned_impl(s.inner()),
                None => Vec::new(),
            };
            let menu = build_tray_menu(&app.handle().clone(), &pinned_initial)?;
            let _tray = TrayIconBuilder::with_id(TRAY_ICON_ID)
                .tooltip("Freally File Manager v1.1.0")
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event: MenuEvent| {
                    let id = event.id.as_ref();
                    match id {
                        "tray-show" => show_main_window(app),
                        "tray-dropstack" => {
                            // Fire-and-forget — the Tauri runtime
                            // owns the async context for the command.
                            let handle = app.clone();
                            tauri::async_runtime::spawn(async move {
                                let _ = dropstack::dropstack_toggle_window(handle).await;
                            });
                        }
                        "tray-quit" => {
                            // Same confirm-and-cancel as the window close:
                            // if a job is in progress, ask before quitting
                            // (Yes cancels all + exits, No stays); quit
                            // immediately when nothing is running.
                            match app.try_state::<AppState>() {
                                Some(state) if has_jobs_in_progress(state.inner()) => {
                                    confirm_cancel_and_exit(app.clone());
                                }
                                _ => app.exit(0),
                            }
                        }
                        _ if id.starts_with(TRAY_TARGET_ID_PREFIX) => {
                            // Phase 45.6 — clicking a pinned
                            // destination forwards the row to the
                            // frontend. The Svelte side stashes it
                            // as the active drop target and
                            // bypasses DropStagingDialog on the next
                            // file drop.
                            if let Some(target) = pinned_target_for_menu_id(app, id) {
                                let _ = app.emit(EVENT_TRAY_TARGET_CLICKED, target);
                            }
                        }
                        _ => {}
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    // Left-click on the tray icon restores the main
                    // window. Right-click opens the menu (Tauri's
                    // default behaviour when `show_menu_on_left_click`
                    // is false).
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_main_window(tray.app_handle());
                    }
                })
                .build(app)?;

            // Register the configured paste hotkey if enabled. Live
            // re-binding (user flips the setting) goes through the
            // `update_paste_shortcut` IPC command; this path is the
            // first-run / cold-start case only.
            let handle = app.handle().clone();
            if let Some(state) = handle.try_state::<AppState>() {
                let snap = state.settings_snapshot();
                if snap.general.paste_shortcut_enabled
                    && let Err(e) =
                        global_paste::register_paste_shortcut(&handle, &snap.general.paste_shortcut)
                {
                    eprintln!("[paste-hotkey] initial register failed: {e}");
                }
                if snap.general.clipboard_watcher_enabled {
                    let watcher = clipboard_watcher::spawn(handle.clone());
                    if let Ok(mut slot) = state.clipboard_watcher.lock() {
                        *slot = Some(watcher);
                    }
                }

                // Phase 21 — apply persisted NetworkSettings on cold
                // start, then spawn the minute-tick schedule poller.
                // The poller re-evaluates `effective_shape_rate`
                // every 60 seconds; if the value changed, it emits
                // `shape-rate-changed` so the header badge updates
                // without a UI poll.
                state::apply_network_settings_to_shape(&state.shape, &snap.network);
                let poll_handle = handle.clone();
                tauri::async_runtime::spawn(async move {
                    let mut interval = tokio::time::interval(std::time::Duration::from_secs(60));
                    // Skip the immediate first tick — startup already
                    // applied the rate above.
                    interval.tick().await;
                    let mut last_rate: Option<u64> = poll_handle
                        .try_state::<AppState>()
                        .and_then(|s| s.shape.current_rate().map(|r| r.bytes_per_second()));
                    loop {
                        interval.tick().await;
                        let Some(state) = poll_handle.try_state::<AppState>() else {
                            break;
                        };
                        let snap = state.settings_snapshot();
                        state::apply_network_settings_to_shape(&state.shape, &snap.network);
                        // Phase 49f — run any backup sources whose schedule is due.
                        backup_commands::backup_tick(&poll_handle);
                        let new_rate = state.shape.current_rate().map(|r| r.bytes_per_second());
                        if new_rate != last_rate {
                            let _ = poll_handle.emit(
                                ipc::EVENT_SHAPE_RATE_CHANGED,
                                commands::build_shape_rate_dto(state.inner()),
                            );
                            last_rate = new_rate;
                        }
                    }
                });
            }

            // Phase 28 — load persisted Drop Stack entries. Paths
            // that no longer resolve are dropped from the stack and
            // announced to the frontend via one event per missing
            // path so the UI can render a one-time toast.
            if let Some(state) = app.handle().try_state::<AppState>() {
                let registry = state.dropstack.clone();
                match registry.load() {
                    Ok(missing) => {
                        for p in &missing {
                            dropstack::emit_path_missing(app.handle(), p);
                        }
                    }
                    Err(e) => {
                        eprintln!("freally: dropstack load failed: {e}");
                    }
                }
            }

            // Phase 31 — power-aware copying. Spawn the probe poller
            // (real battery + x86 thermal + stubs for the per-OS FFI
            // probes that land in Phase 31b), then the subscriber
            // task that maps PowerEvents into pause_all / resume_all
            // / shape cap via the user's PowerPoliciesSettings.
            if let Some(state) = app.handle().try_state::<AppState>() {
                let app_state: AppState = state.inner().clone();
                let probes = freally_power::ProbeSet::production();
                // Share the thermal probe with the diagnostics sampler so it
                // reports the same Phase 31 throttle signal the poller acts on
                // (cheap CPUID read on x86; stub elsewhere). Cloned before
                // `probes` moves into the poller below.
                let diag_thermal = probes.thermal.clone();
                // `spawn_poller` calls bare `tokio::spawn` inside; we
                // need to enter Tauri's tokio context first. See the
                // shell.rs:89 comment about the setup-hook path.
                //
                // `clippy::async_yields_async`: yielding the
                // `JoinHandle` is the entire point — we keep it in
                // `_poller` so the runtime keeps the task alive.
                // Awaiting here would block until the poller exits,
                // which never happens during normal app run.
                //
                // The probes are read only while the power rules are on:
                // they were read every five seconds for good (Gemini's
                // review, O-6). Turned on again, the first read reports
                // the machine as it is.
                let rules = app_state.clone();
                #[allow(clippy::async_yields_async)]
                let _poller = tauri::async_runtime::block_on(async {
                    app_state.power_bus.spawn_poller_while(
                        probes,
                        freally_power::bus::DEFAULT_POLL_PERIOD,
                        move || rules.settings_snapshot().power.enabled,
                    )
                });
                // Phase 47 — diagnostics sampler: 1 Hz system + throughput
                // sampling -> classified bottleneck -> EVENT_JOB_DIAG while a
                // copy runs, feeding the live speed-graph annotations.
                let _diag = diag_sampler::spawn_diag_sampler(
                    app_state.clone(),
                    app.handle().clone(),
                    diag_thermal,
                );
                let _subscriber = power::spawn_power_subscriber(app_state, app.handle().clone());
            }

            // Phase 45.2 — forward QueueRegistryEvent → Tauri events
            // (`queue-added` / `queue-removed` / `queue-merged` /
            // `queue-job-routed`). The handle returned by
            // `spawn_registry_event_pump` is dropped here on purpose —
            // the spawned task keeps itself alive while AppState is
            // around, and the broadcast channel closes naturally on
            // app shutdown so the loop exits cleanly.
            // ... and every queue's own pauses and resumes → `job-paused`
            // / `job-resumed`, whoever pressed them (the registry's pump
            // starts one for each queue it adds).
            // The registry is subscribed before its queues are listed: a
            // queue added in between gets two forwarders (the page sets
            // the same state twice), never none.
            if let Some(state) = app.handle().try_state::<AppState>() {
                let _pump = queue_commands::spawn_registry_event_pump(
                    app.handle().clone(),
                    state.queues.clone(),
                );
                queue_commands::spawn_queue_pause_pump(app.handle().clone(), &state.queue);
                for queue in state.queues.queues() {
                    queue_commands::spawn_queue_pause_pump(app.handle().clone(), &queue);
                }
            }

            if let Some(action) = initial_action.lock().ok().and_then(|mut g| g.take()) {
                // ⛔ THE FREALLY INTRO (the owner, 2026-11-17): a plain launch plays it, and
                // the main window (hidden by tauri.conf.json until now) appears when it ends.
                // Any other launch (a paste, the context menu, the login item) opens straight
                // onto its work: the dispatch shows the window where it should.
                let plain = splash::launch_may_play(&action, start_minimized);
                if !(plain && splash::open(app.handle())) {
                    shell::dispatch_cli_action(&app.handle().clone(), action);
                }
            }

            // The Explorer entries ("Copy / Move / Hash / Paste with
            // Freally File Manager", the right-drag menu) match the setting
            // and point at this app; off the UI thread, it touches the
            // registry.
            {
                let shell = app.state::<state::AppState>().settings_snapshot().shell;
                std::thread::spawn(move || {
                    shell_commands::ensure_context_menu_registration(shell.context_menu_enabled);
                    explorer_hook::write_engine(shell.paste_engine, shell.copy_handler_scroll_lock);
                });
                // The default copy handler: loaded into Explorer while the
                // copy handler is Freally or ask.
                let handle = app.handle().clone();
                explorer_hook::start(move || {
                    handle
                        .state::<state::AppState>()
                        .settings_snapshot()
                        .shell
                        .paste_engine
                });
            }

            // Phase 33 — auto-mount the latest snapshot if the user
            // has enabled `settings.mount.mount_on_launch`. Best-
            // effort: any failure logs to stderr and launch proceeds.
            {
                let handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    let state: tauri::State<'_, state::AppState> = handle.state();
                    mount_commands::mount_latest_on_launch(&state).await;
                });
            }

            // Phase 34 — open the audit sink if the user has audit
            // logging turned on, then record the app-launch
            // `LoginEvent`. Failures log to stderr and the launch
            // continues with the sink idle (matches the Phase 33
            // mount-on-launch convention).
            {
                let handle = app.handle().clone();
                let state: tauri::State<'_, state::AppState> = handle.state();
                let snap = state.settings_snapshot();
                match audit_commands::build_sink(&snap.audit) {
                    Ok(sink) => {
                        state.audit.set(sink);
                        audit_commands::record_login(&state.audit);
                    }
                    Err(e) => {
                        eprintln!("[audit] startup sink open failed: {e}");
                    }
                }
            }

            // Phase 39 — start the recovery web UI if the user has
            // the toggle on. Best-effort; any failure logs and the
            // launch continues with the server idle (matches every
            // other "auto-start on launch" Phase 33+ convention).
            {
                let handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    let state: tauri::State<'_, state::AppState> = handle.state();
                    if !state.settings_snapshot().recovery.enabled {
                        return;
                    }
                    if let Err(e) = recovery_commands::recovery_apply(state).await {
                        eprintln!("[recovery] startup serve failed: {e}");
                    }
                });
            }

            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while running Freally File Manager v1.1.0")
        .run(|app_handle, event| {
            // Phase 49 — on a remote-backed store the tail of the
            // current pack stays local until it rolls over at 512 MB.
            // Exiting without sealing leaves every chunk written since
            // that rollover reachable only from this machine, which is
            // exactly the failure `ChunkStore::seal_active` exists to
            // prevent. `RunEvent::Exit` is the single choke point every
            // path reaches — tray Quit, the cancel-and-exit prompt, and
            // a plain window close. No-ops on a colocated backend.
            if matches!(event, tauri::RunEvent::Exit)
                && let Some(state) = app_handle.try_state::<AppState>()
                && let Some(store) = state.chunk_store.clone()
                && let Err(e) = store.seal_active()
            {
                eprintln!("[shutdown] sealing the active pack failed: {e}");
            }
        });
}

/// Wave-2 observability — install the process-wide tracing
/// subscriber once. Honours `FREALLY_LOG` (e.g. `FREALLY_LOG=debug`,
/// `FREALLY_LOG=freally_core=trace,info`) and otherwise follows Settings → Advanced's
/// Log level. Uses `try_init` so re-entry (tests that call `run()`
/// multiple times, future audit-side overrides) doesn't panic.
fn init_tracing_subscriber(level: freally_settings::LogLevel) {
    use tracing_subscriber::EnvFilter;

    let filter = EnvFilter::new(startup_settings::log_filter(
        std::env::var("FREALLY_LOG").ok(),
        level,
    ));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .with_target(true)
        .try_init();
}

/// `true` when any copy/move job is in progress — pending, running, or
/// paused — across the default queue and every registry queue, or a
/// cloud transfer is in flight. Drives the "cancel running jobs?" exit
/// prompt: we only ask when there's actually work to lose.
fn has_jobs_in_progress(state: &AppState) -> bool {
    use freally_core::JobState;
    fn any_active(q: &freally_core::Queue) -> bool {
        q.snapshot().iter().any(|j| {
            matches!(
                j.state,
                JobState::Pending | JobState::Running | JobState::Paused
            )
        })
    }
    if any_active(&state.queue) {
        return true;
    }
    for q in state.queues.queues() {
        if any_active(&q) {
            return true;
        }
    }
    state.cloud_transfers.active_count() > 0
}

/// Cancel every in-flight job (default + registry queues) and abort
/// every cloud transfer. Invoked when the user confirms exit while work
/// is running.
fn cancel_all_jobs(state: &AppState) {
    for job in state.queue.snapshot() {
        state.queue.cancel_job(job.id);
    }
    for q in state.queues.queues() {
        for job in q.snapshot() {
            q.cancel_job(job.id);
        }
    }
    state.cloud_transfers.cancel_all();
}

/// Show a Yes/No "cancel running jobs?" dialog; on **Yes**, cancel all
/// jobs and exit; on **No**, do nothing (the caller has already held the
/// close, so the window stays open). Used by the window-close path (when
/// "Minimize to tray" is off) and the tray Quit item when a job is in
/// progress. Non-blocking — the callback fires when the user answers, so
/// it's safe to call from the window-event / menu-event handlers.
fn confirm_cancel_and_exit(app: AppHandle) {
    use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
    app.dialog()
        .message("Jobs are still in progress. Exiting will cancel them.\n\nExit and cancel the running jobs?")
        .title("Cancel running jobs?")
        .kind(MessageDialogKind::Warning)
        .buttons(MessageDialogButtons::YesNo)
        .show(move |confirmed| {
            if confirmed {
                let live = app.try_state::<AppState>().map(|state| {
                    cancel_all_jobs(state.inner());
                    state.live_runners.clone()
                });
                // The cancelled runners write their journal and history
                // rows first (2 s at most), else the next launch offers to
                // resume them (Gemini's review, B-76).
                std::thread::spawn(move || {
                    if let Some(live) = live {
                        wait_for_runners(&live, std::time::Duration::from_secs(2));
                    }
                    app.exit(0);
                });
            }
        });
}

/// Waits up to `budget` until no runner is live; true when none is.
fn wait_for_runners(live: &std::sync::atomic::AtomicUsize, budget: std::time::Duration) -> bool {
    let deadline = std::time::Instant::now() + budget;
    while live.load(std::sync::atomic::Ordering::SeqCst) > 0 {
        if std::time::Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    true
}

/// Phase 16 — restore the main window from the tray. `show` +
/// `unminimize` + `set_focus` is the idiomatic bring-to-front
/// combination on every Tauri 2.x target; missing pieces no-op.
fn show_main_window(app: &tauri::AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

/// Phase 9 — synchronous helper for opening the SQLite history from
/// the non-async `run()` entry point. Spins a private 1-thread
/// Tokio runtime just to call `History::open_default()` (which is
/// async) and block on its completion. Returns `None` on any error
/// so the UI can still boot.
fn open_history_blocking(location: Option<std::path::PathBuf>) -> Option<freally_history::History> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .ok()?;
    let opened_history = match location {
        Some(path) => rt.block_on(freally_history::History::open_at(path)),
        None => rt.block_on(freally_history::History::open_default()),
    };
    match opened_history {
        Ok(h) => {
            // A job a crash or a reboot left "running" says it was
            // interrupted (the owner's choice, 2026-12-05): nothing runs yet,
            // so every such row is stale.
            match rt.block_on(h.mark_running_interrupted()) {
                Ok(n) if n > 0 => eprintln!("freally: {n} interrupted job(s) in the history"),
                Ok(_) => {}
                Err(e) => eprintln!("freally: history: interrupted jobs not marked: {e}"),
            }
            Some(h)
        }
        Err(e) => {
            eprintln!("freally: history open failed: {e}");
            None
        }
    }
}

/// Phase 12 — load `settings.toml` from the OS config dir. Returns
/// `(Settings, path)` — the companion path is handed to `AppState`
/// so every subsequent `update_settings` writes back to the same
/// file without re-resolving.
pub(crate) fn load_settings_blocking() -> (freally_settings::Settings, std::path::PathBuf) {
    match freally_settings::Settings::default_path() {
        Ok(path) => {
            let settings = freally_settings::Settings::load_from(&path).unwrap_or_else(|e| {
                eprintln!("freally: settings load failed ({e}); falling back to defaults");
                freally_settings::Settings::default()
            });
            (settings, path)
        }
        Err(e) => {
            eprintln!("freally: settings path resolution failed: {e}");
            (
                freally_settings::Settings::default(),
                std::path::PathBuf::new(),
            )
        }
    }
}

#[cfg(test)]
mod tray_words_tests {
    use super::tray_words;

    #[test]
    fn the_tray_speaks_the_chosen_language() {
        assert_eq!(
            tray_words("de"),
            [
                "Anzeigen".to_string(),
                "Drop Stack".into(),
                "Beenden".into()
            ]
        );
        assert_eq!(tray_words("ja")[2], "終了");
        assert_eq!(
            tray_words("en"),
            ["Show".to_string(), "Drop Stack".into(), "Quit".into()]
        );
        assert_eq!(
            tray_words("xx-unknown")[0],
            "Show",
            "an unknown language falls back to English"
        );
    }
}

/// Whether a drop on the window labelled `label` is the main window's to
/// handle (`drop-received`). The Drop Stack takes its own drops; broadcasting
/// them too made the main window stage or start a copy of the same files
/// (Gemini's review, B-24).
fn drop_is_the_main_windows(label: &str) -> bool {
    label == "main"
}

#[cfg(test)]
mod drop_route_tests {
    use super::*;

    #[test]
    fn only_the_main_windows_drops_reach_the_main_window() {
        assert!(drop_is_the_main_windows("main"));
        assert!(!drop_is_the_main_windows(dropstack::DROPSTACK_WINDOW_LABEL));
        assert!(!drop_is_the_main_windows("paste-chooser"));
    }
}

#[cfg(test)]
mod exit_drain_tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{Duration, Instant};

    /// B-76 (Gemini, 2026-12-01): exit came straight after the cancel, before
    /// the runners wrote their journal and history rows, so the next launch
    /// offered to resume jobs the user had cancelled.
    #[test]
    fn exit_waits_for_the_runners_and_not_forever() {
        let live = Arc::new(AtomicUsize::new(0));
        let runner = runner::LiveRunner::enter(&live);
        assert_eq!(live.load(Ordering::SeqCst), 1);
        let ends = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(60));
            drop(runner);
        });
        let started = Instant::now();
        assert!(wait_for_runners(&live, Duration::from_secs(5)));
        assert!(started.elapsed() >= Duration::from_millis(50), "it waited");
        ends.join().unwrap();

        let _stuck = runner::LiveRunner::enter(&live);
        let started = Instant::now();
        assert!(!wait_for_runners(&live, Duration::from_millis(80)));
        assert!(started.elapsed() < Duration::from_secs(2), "bounded");
    }
}
