//! Shell-integration bridge.
//!
//! The CLI path (`freally --enqueue <verb> <paths…>`) and the
//! IPC path (the `start_copy` / `start_move` commands invoked by the
//! Svelte frontend) share this module's [`enqueue_jobs`] helper so
//! they land identical jobs in the queue — same ids, same progress
//! events, same terminal states.
//!
//! [`dispatch_cli_action`] is the entry point [`crate::run`] and
//! the single-instance plugin callback both use to route an already-
//! parsed [`crate::cli::CliAction`] into the running app.

use std::path::{Path, PathBuf};

use freally_core::{
    CollisionPolicy, CopyOptions, ErrorPolicy, FilterSet, JobKind, Verifier,
    validate_path_no_traversal,
};
use tauri::{AppHandle, Emitter, Manager};

use crate::cli::{CliAction, EnqueueArgs, EnqueueVerb};
use crate::ipc::{
    ClipboardFilesDetectedDto, EVENT_CLIPBOARD_FILES_DETECTED, EVENT_HASH_INSPECT,
    EVENT_SHELL_ENQUEUE, JobDto, ShellEnqueueDto,
};
use crate::runner::{RunJob, emit_job_added, run_job};
use crate::state::AppState;

/// Shared enqueue body. Used by both the Tauri command layer and the
/// CLI dispatcher; the two call sites funnel through here so the
/// queue only learns about a job one way.
///
/// Returns the list of newly allocated job ids. The caller is
/// responsible for reporting them upstream (HTTP-style for commands,
/// log-only for CLI).
#[allow(clippy::too_many_arguments)]
pub fn enqueue_jobs(
    app: &AppHandle,
    state: &AppState,
    kind: JobKind,
    sources: Vec<PathBuf>,
    dst_root: &Path,
    copy_opts: CopyOptions,
    verifier: Option<Verifier>,
    collision_policy: CollisionPolicy,
    error_policy: ErrorPolicy,
    tree_concurrency: Option<usize>,
    filters: Option<FilterSet>,
) -> Vec<u64> {
    let mut ids = Vec::with_capacity(sources.len());
    // Settings → Favorites' recent pairs: every batch that starts is one.
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    crate::favorites_commands::record_started_pairs(state, &sources, dst_root, now_ms);
    for src in sources {
        if src.as_os_str().is_empty() {
            continue;
        }
        let dst = destination_for(&src, dst_root);

        // Phase 45.7 — route through the per-drive registry instead
        // of the legacy default queue. Sources whose destination
        // lives on the same physical drive land in the same named
        // queue (`"D: queue"` etc.); F2-mode short-circuits this and
        // piles every routed job into whichever queue currently owns
        // a running job. Falls back to a single anonymous "default"
        // queue when the platform probe yields no drive id.
        let (qid, id, ctrl) = state.queues.route(kind, src.clone(), Some(dst.clone()));
        let queue = state
            .queues
            .get(qid)
            .expect("just-routed queue must exist in registry");
        // Phase 22 — seed per-job collision rules from the user's
        // currently-active ConflictProfile. Later appends (via the
        // `add_conflict_rule` IPC) extend this list; the runner
        // consults it before raising any collision prompt.
        {
            let live = state.settings_snapshot();
            if let Some(profile) = live.conflict_profiles.active_profile() {
                state.collisions.seed_rules(id.as_u64(), profile.clone());
            }
        }
        let snapshot = queue.get(id).expect("just-added job must be in queue");
        // Stamp the routed queue's id onto the DTO so the
        // JobListTabs filter places the row under the right tab.
        emit_job_added(app, JobDto::from_job_in_queue(&snapshot, queue.id()));

        let run = RunJob {
            app: app.clone(),
            state: state.clone(),
            queue,
            id,
            kind,
            src,
            dst: Some(dst),
            ctrl,
            verifier: verifier.clone(),
            copy_opts: copy_opts.clone(),
            collision_policy: collision_policy.clone(),
            error_policy,
            tree_concurrency,
            filters: filters.clone(),
        };
        // `tauri::async_runtime::spawn` uses the runtime Tauri itself
        // manages, so this call site works from both the #[tauri::command]
        // path (which is already inside a tokio context) and the CLI
        // setup-hook path (which is not). A bare `tokio::spawn` panics
        // with "no reactor running" when invoked from setup.
        tauri::async_runtime::spawn(async move {
            run_job(run).await;
        });
        ids.push(id.as_u64());
    }
    ids
}

/// Compose the destination path for one source. Each source lands
/// under `dst_root` with its own basename, so a multi-item enqueue
/// doesn't overwrite entries onto each other.
///
/// Drive roots (`C:\`, `D:\`, …) have no `file_name()`, so we fall
/// back to the drive letter itself. That way copying the whole of
/// `C:\` into `D:\Dest\` lands as `D:\Dest\C\` rather than silently
/// dumping the drive's contents into `D:\Dest\` and colliding with
/// anything already there. Non-Windows roots (`/`) fall back to
/// `"root"`.
pub fn destination_for(src: &Path, dst_root: &Path) -> PathBuf {
    if let Some(name) = src.file_name() {
        return dst_root.join(name);
    }
    let fallback = drive_letter_folder(src).unwrap_or_else(|| "root".to_string());
    dst_root.join(fallback)
}

/// Extract `"C"` from `C:\`, `"D"` from `D:\`, `"Photos"` from
/// `\\fileserver\Photos\`, etc. Returns `None` when the path
/// doesn't start with any recognisable prefix (Unix `/` and bare
/// relative paths take the `"root"` fallback above).
fn drive_letter_folder(src: &Path) -> Option<String> {
    use std::path::Component;
    let first = src.components().next()?;
    let Component::Prefix(prefix) = first else {
        return None;
    };
    #[cfg(windows)]
    {
        use std::path::Prefix;
        match prefix.kind() {
            Prefix::Disk(letter) | Prefix::VerbatimDisk(letter) => {
                Some((letter as char).to_string())
            }
            Prefix::UNC(_, share) | Prefix::VerbatimUNC(_, share) => {
                let s = share.to_string_lossy().into_owned();
                if s.is_empty() { None } else { Some(s) }
            }
            _ => None,
        }
    }
    #[cfg(not(windows))]
    {
        let raw = prefix.as_os_str().to_string_lossy();
        let cleaned = raw.trim_end_matches(':').to_string();
        if cleaned.is_empty() {
            None
        } else {
            Some(cleaned)
        }
    }
}

/// One request from Explorer, the command line or the paste hotkey,
/// waiting for the window to take it.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "kebab-case", tag = "kind")]
pub enum ShellRequest {
    /// Files to copy or move: the chooser, or straight into the queue.
    Enqueue(ShellEnqueueDto),
    /// Files for the hash inspector.
    Hash { paths: Vec<String> },
}

/// Requests not yet taken by the window. A launch from Explorer with the
/// app closed is dispatched while the window is still loading, before
/// its page listens: an event sent then is lost (found 2026-11-17: Copy
/// with Freally, Hash with Freally did nothing when the app was closed).
/// So a request waits here, the event only says one is waiting, and the
/// page takes what waits when it loads and on every event: each is
/// handled exactly once.
static PENDING: std::sync::Mutex<Vec<ShellRequest>> = std::sync::Mutex::new(Vec::new());

/// Queue a request for the window.
pub fn queue_request(request: ShellRequest) {
    if let Ok(mut pending) = PENDING.lock() {
        pending.push(request);
    }
}

/// Everything waiting, oldest first; the queue is left empty.
pub fn take_pending() -> Vec<ShellRequest> {
    PENDING
        .lock()
        .map(|mut p| std::mem::take(&mut *p))
        .unwrap_or_default()
}

/// Queue a request and tell the window one is waiting.
pub fn deliver(app: &AppHandle, request: ShellRequest) {
    let event = match request {
        ShellRequest::Enqueue(_) => EVENT_SHELL_ENQUEUE,
        ShellRequest::Hash { .. } => EVENT_HASH_INSPECT,
    };
    queue_request(request);
    let _ = app.emit(event, ());
}

/// The window takes the requests waiting for it (at load, and on each
/// `shell-enqueue` / `hash-inspect` event).
#[tauri::command]
pub fn shell_take_pending() -> Vec<ShellRequest> {
    take_pending()
}

/// Dispatch a parsed CLI action against a running app.
///
/// Called twice in the app lifecycle:
/// - from the setup hook of the first (real) launch, when the user
///   invoked the binary with `--enqueue`;
/// - from the `tauri-plugin-single-instance` callback, when a second
///   invocation came in while the first was still running.
///
/// Behaviour:
/// - `Run` → bring the main window to front.
/// - `PrintHelp` / `PrintVersion` → echo to stdout (the primary
///   already handled these before Tauri started, but a second
///   invocation might still be routed here).
/// - `Enqueue { destination: Some(_) }` → push jobs directly to the
///   queue.
/// - `Enqueue { destination: None }` → emit a `shell-enqueue` event
///   for the frontend's drop-staging dialog.
pub fn dispatch_cli_action(app: &AppHandle, action: CliAction) {
    // A paste from Explorer brings up only the chooser (or nothing at all,
    // when Settings says Windows copies): never the app's main window.
    if !matches!(action, CliAction::Paste(_) | CliAction::Handoff(_)) {
        bring_to_front(app);
    }
    match action {
        CliAction::Run => {}
        CliAction::PrintHelp => println!("{}", crate::cli::HELP),
        CliAction::PrintVersion => println!("freally {}", crate::cli::VERSION),
        // Forwarded to a running app, the installer flags act as at a
        // cold start: the entries match the setting, or are removed.
        CliAction::RegisterShell => crate::shell_commands::ensure_context_menu_registration(
            app.state::<AppState>()
                .settings_snapshot()
                .shell
                .context_menu_enabled,
        ),
        CliAction::UnregisterShell => {
            if let Err(e) = crate::shell_commands::sync_context_menu_registration(false) {
                eprintln!("[shell-context-menu] {e}");
            }
        }
        CliAction::CopyHandler
        | CliAction::RemoveCopyHandlers(_)
        | CliAction::TrustShellPackage
        | CliAction::EnableLongPaths => {}
        CliAction::Enqueue(args) => dispatch_enqueue(app, args),
        // FFM-M09 — hashing writes nothing and creates no job, so the
        // paths go straight to the frontend's hash inspector. The same
        // lexical guard the enqueue path uses still applies: a hostile
        // argv should not get a `..` escape read back to it.
        CliAction::Hash(paths) => {
            let paths: Vec<String> = paths
                .iter()
                .filter(|p| validate_path_no_traversal(p).is_ok())
                .map(|p| p.to_string_lossy().into_owned())
                .collect();
            if !paths.is_empty() {
                deliver(app, ShellRequest::Hash { paths });
            }
        }
        CliAction::Paste(folder) => dispatch_paste(app, &folder),
        CliAction::Handoff(args) => {
            if let Some(folder) = args.destination.as_deref() {
                let paths = args
                    .paths
                    .iter()
                    .filter(|p| validate_path_no_traversal(p).is_ok())
                    .map(|p| p.to_string_lossy().into_owned())
                    .collect();
                route_paste(app, folder, paths, args.verb == EnqueueVerb::Move);
            }
        }
    }
}

/// "Paste with Freally File Manager": what Explorer's Copy or Cut left on
/// the clipboard, into the folder the paste was chosen on. The window
/// asks who copies (Freally or Windows) unless Settings says.
fn dispatch_paste(app: &AppHandle, folder: &Path) {
    if let Err(e) = validate_path_no_traversal(folder) {
        eprintln!("[paste] rejected folder `{}`: {e}", folder.display());
        return;
    }
    let (paths, is_move) = crate::clipboard::read_paste().unwrap_or_else(|e| {
        eprintln!("[paste] clipboard read failed: {e}");
        (Vec::new(), false)
    });
    let paths: Vec<String> = paths
        .iter()
        .filter(|p| validate_path_no_traversal(p).is_ok())
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    if paths.is_empty() {
        // Nothing copied in Explorer: say so rather than open a chooser.
        let shortcut = app
            .state::<AppState>()
            .settings_snapshot()
            .general
            .paste_shortcut;
        let _ = app.emit(
            EVENT_CLIPBOARD_FILES_DETECTED,
            ClipboardFilesDetectedDto {
                paths: Vec::new(),
                count: 0,
                shortcut,
            },
        );
        return;
    }
    route_paste(app, folder, paths, is_move);
}

/// A paste or drop from Explorer (its "Paste with Freally" entry, or the
/// copy handler's Ctrl+V, Paste and drag): who copies it, as Settings say.
fn route_paste(app: &AppHandle, folder: &Path, paths: Vec<String>, is_move: bool) {
    if paths.is_empty() || validate_path_no_traversal(folder).is_err() {
        return;
    }
    let paste = ShellEnqueueDto {
        verb: if is_move { "move" } else { "copy" },
        paths,
        destination: Some(folder.to_string_lossy().into_owned()),
        engine: None,
    };
    // Who copies it: Settings says, or the chooser (a small window of its
    // own) asks. Neither opens the app's main window unless Freally copies.
    use crate::paste_chooser::{Engine, run};
    match app
        .state::<AppState>()
        .settings_snapshot()
        .shell
        .paste_engine
    {
        freally_settings::PasteEngine::Windows => run(app, paste, Engine::Windows),
        freally_settings::PasteEngine::Freally => run(app, paste, Engine::Freally),
        freally_settings::PasteEngine::Ask => {
            if let Err(e) = crate::paste_chooser::ask(app, paste) {
                eprintln!("[paste] could not open the chooser: {e}");
            }
        }
    }
}

fn dispatch_enqueue(app: &AppHandle, mut args: EnqueueArgs) {
    let kind = match args.verb {
        EnqueueVerb::Copy => JobKind::Copy,
        EnqueueVerb::Move => JobKind::Move,
    };

    // FFM-M13 — `--files-from` appends the manifest's entries to the
    // argv paths. A missing listed path is reported and skipped rather
    // than failing the whole run: a manifest is usually a *previous*
    // run's output, so staleness is the normal case, not an error.
    if let Some(manifest) = args.files_from.take() {
        match read_manifest(&manifest) {
            Ok(listed) => args.paths.extend(listed),
            Err(e) => {
                eprintln!("[cli enqueue] --files-from {}: {e}", manifest.display());
                return;
            }
        }
    }
    if args.paths.is_empty() {
        eprintln!("[cli enqueue] nothing to do — no paths and an empty manifest");
        return;
    }

    // Phase 17a — the CLI path bypasses `start_copy` / `start_move`,
    // so we run the same lexical safety guard here. A shell-extension
    // COM DLL or scripted pipeline is just as valid an attacker as
    // the webview; rejecting before `enqueue_jobs` runs keeps the
    // job out of the history log + queue entirely.
    for p in &args.paths {
        if let Err(e) = validate_path_no_traversal(p) {
            eprintln!("[cli enqueue] rejected source `{}`: {e}", p.display());
            return;
        }
    }

    // `--relative-to` shapes where each file lands, so it gets the same
    // check as every other path (S-56).
    if let Some(root) = &args.relative_to
        && let Err(e) = validate_path_no_traversal(root)
    {
        eprintln!(
            "[cli enqueue] rejected --relative-to `{}`: {e}",
            root.display()
        );
        return;
    }

    if let Some(dst_root) = args.destination {
        if let Err(e) = validate_path_no_traversal(&dst_root) {
            eprintln!(
                "[cli enqueue] rejected destination `{}`: {e}",
                dst_root.display()
            );
            return;
        }
        // Non-interactive: skip the staging dialog and drop straight
        // into the queue. Used by scripted pipelines and tests.
        let state = app.state::<AppState>().inner().clone();
        // Phase 39 — attach the platform fast-copy hook so the
        // CLI-enqueue path uses `CopyFileExW` + reflink instead of
        // the async-fallback Rust loop. On Windows 11 NVMe the
        // unhooked path runs at ~600 MiB/s; the hook unlocks the
        // 2400+ MiB/s `CopyFileExW` ceiling we measured headlessly.
        let copy_opts = CopyOptions {
            fast_copy_hook: Some(std::sync::Arc::new(freally_platform::PlatformFastCopyHook)),
            ..CopyOptions::default()
        };
        // FFM-M13 — `--relative-to` preserves each file's path relative
        // to that root. The engine takes one destination root per job,
        // so the plan becomes one enqueue per relative directory;
        // without the flag it stays a single flat group.
        let groups =
            crate::filelist_commands::plan_import(&args.paths, args.relative_to.as_deref());
        for (rel_dir, sources) in groups {
            let dst = if rel_dir.is_empty() {
                dst_root.clone()
            } else {
                dst_root.join(&rel_dir)
            };
            let _ = enqueue_jobs(
                app,
                &state,
                kind,
                sources,
                &dst,
                copy_opts.clone(),
                None,
                // Scripted enqueue inherits the engine default (Skip on
                // collision, Abort on error) to stay deterministic; an
                // interactive caller overrides via the commands layer.
                CollisionPolicy::default(),
                ErrorPolicy::default(),
                // Phase 13c — scripted enqueue uses the engine default
                // concurrency; the interactive commands layer threads in
                // `Settings.transfer.concurrency` via `resolve_concurrency`.
                None,
                // Phase 14a — scripted / CLI enqueue does NOT apply the
                // persisted filter set. The CLI is meant for "copy this
                // exact list of paths" and a surprise `skip-hidden`
                // leaking from Settings would silently drop files the
                // user explicitly requested. The interactive commands
                // layer applies filters instead.
                None,
            );
        }
    } else {
        // Interactive: hand the paths to the frontend; it reuses the
        // drop-staging modal to pick a destination, then calls back
        // through `start_copy` / `start_move`.
        let dto = ShellEnqueueDto {
            verb: args.verb.as_str(),
            paths: args
                .paths
                .iter()
                .map(|p| p.to_string_lossy().into_owned())
                .collect(),
            destination: None,
            engine: None,
        };
        deliver(app, ShellRequest::Enqueue(dto));
    }
}

/// FFM-M13 — read a `--files-from` manifest into a path list, reusing
/// the same TXT / CSV / JSON parser the IPC import uses.
fn read_manifest(manifest: &Path) -> Result<Vec<PathBuf>, String> {
    read_manifest_capped(manifest, MAX_MANIFEST_BYTES)
}

/// The largest `--files-from` manifest read.
const MAX_MANIFEST_BYTES: u64 = 64 * 1024 * 1024;

/// A `--files-from` manifest's paths, refused unread past `cap` bytes and
/// read through the cap. It was read whole, whatever its size (Gemini's
/// review, S-56). The paths it lists go through the same traversal check
/// as the argv paths, below.
fn read_manifest_capped(manifest: &Path, cap: u64) -> Result<Vec<PathBuf>, String> {
    use crate::filelist_commands::{ListFormat, parse_list};
    use std::io::Read;
    let size = std::fs::metadata(manifest)
        .map_err(|e| e.to_string())?
        .len();
    if size > cap {
        return Err(format!(
            "the manifest is {size} bytes, over the {cap}-byte limit"
        ));
    }
    let mut text = String::new();
    std::fs::File::open(manifest)
        .map_err(|e| e.to_string())?
        .take(cap + 1)
        .read_to_string(&mut text)
        .map_err(|e| e.to_string())?;
    if text.len() as u64 > cap {
        return Err(format!("the manifest is over the {cap}-byte limit"));
    }
    Ok(parse_list(&text, ListFormat::from_path(manifest))?
        .into_iter()
        .map(PathBuf::from)
        .collect())
}

fn bring_to_front(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// S-56 (Gemini, 2026-12-01): a `--files-from` manifest was read whole,
    /// whatever its size.
    #[test]
    fn a_manifest_over_the_cap_is_refused() {
        let dir = std::env::temp_dir().join(format!("fm-s56-manifest-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let list = dir.join("list.txt");
        std::fs::write(&list, "a.txt\nb.txt\n").unwrap();
        assert!(read_manifest_capped(&list, 4).is_err(), "over the cap");
        assert_eq!(
            read_manifest_capped(&list, 1024).expect("within it").len(),
            2
        );
    }

    #[test]
    fn a_request_made_before_the_window_listens_waits_and_is_taken_once() {
        let _ = take_pending();
        queue_request(ShellRequest::Hash {
            paths: vec![r"C:\a.iso".into()],
        });
        queue_request(ShellRequest::Enqueue(ShellEnqueueDto {
            verb: "move",
            paths: vec![r"C:\b".into()],
            destination: Some(r"D:\Backup".into()),
            engine: None,
        }));
        let taken = serde_json::to_value(take_pending()).unwrap();
        assert_eq!(taken[0]["kind"], "hash");
        assert_eq!(taken[0]["paths"][0], r"C:\a.iso");
        assert_eq!(taken[1]["kind"], "enqueue");
        assert_eq!(taken[1]["verb"], "move");
        assert_eq!(taken[1]["destination"], r"D:\Backup");
        assert!(take_pending().is_empty(), "each request is taken once");
    }

    #[test]
    fn destination_for_appends_basename() {
        let dst = destination_for(Path::new("/a/b/c.txt"), Path::new("/dst"));
        assert_eq!(dst, PathBuf::from("/dst/c.txt"));
    }

    #[test]
    fn destination_for_handles_trailing_slash_unix_root() {
        // Unix `/` has no `file_name()` and no drive prefix, so the
        // fallback is the "root" sentinel.
        let dst = destination_for(Path::new("/"), Path::new("/dst"));
        assert_eq!(dst, PathBuf::from("/dst/root"));
    }

    #[cfg(windows)]
    #[test]
    fn destination_for_windows_drive_root_uses_letter() {
        let dst = destination_for(Path::new(r"C:\"), Path::new(r"D:\Dest"));
        assert_eq!(dst, PathBuf::from(r"D:\Dest\C"));
    }

    #[cfg(windows)]
    #[test]
    fn destination_for_windows_drive_subfolder_keeps_basename() {
        // A non-root path under a drive still gets its file name as
        // usual — `C:\Music` → `D:\Dest\Music`.
        let dst = destination_for(Path::new(r"C:\Music"), Path::new(r"D:\Dest"));
        assert_eq!(dst, PathBuf::from(r"D:\Dest\Music"));
    }

    #[cfg(windows)]
    #[test]
    fn destination_for_windows_unc_share_root_uses_share_name() {
        // `\\server\Photos\` has no `file_name()`; fall back to the
        // share name so copying a whole SMB share lands as
        // `D:\Dest\Photos\` rather than merging into `D:\Dest\`.
        let dst = destination_for(Path::new(r"\\fileserver\Photos\"), Path::new(r"D:\Dest"));
        assert_eq!(dst, PathBuf::from(r"D:\Dest\Photos"));
    }

    #[cfg(windows)]
    #[test]
    fn destination_for_windows_unc_file_keeps_basename() {
        // `\\server\Photos\vacation\IMG_001.jpg` → `D:\Dest\IMG_001.jpg`.
        let src = Path::new(r"\\fileserver\Photos\vacation\IMG_001.jpg");
        let dst = destination_for(src, Path::new(r"D:\Dest"));
        assert_eq!(dst, PathBuf::from(r"D:\Dest\IMG_001.jpg"));
    }
}
