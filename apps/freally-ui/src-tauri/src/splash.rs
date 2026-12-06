//! The Freally intro (the owner, 2026-11-17: *"it will be a "Freally" staple"*; replaced
//! 2026-12-04: *"no music, nothing else"*): a transparent, frameless window centred on the
//! screen, nothing else in it, where the app's own logo stands still while freallyproducts.com's
//! scanner sweeps down it twice (2 s each), silent, from the fleet's intro kit (`src/intro-kit/`,
//! synced from `Freally Bugs/intro-kit`). The main window starts hidden and appears when it ends.
//! (Until 2026-12-04 it played a scene and a beat; both are retired.)
//!
//! After Freally Sourcerer's (`src-tauri/src/splash.rs`) and Wavelyne's: the page hands over when
//! its animation ends, and a watchdog hands over if the page never does, so the app always
//! appears.
//!
//! It plays on a plain launch only: a launch by a paste from Explorer, the context menu's verbs,
//! the login item (minimized) or the copy handler's loader opens straight onto its work.
//!
//! ⛔⛔ **It plays on the app's first run only, and never again** (the owner, 2026-12-04: "it can
//! just be literally a first run splash screen and literally never show again", "for all my
//! apps"): once it has played through, the record says so and every later start opens straight
//! onto the app. No Skip setting: there is nothing left to skip. The record is its own file,
//! `splash.json` beside `settings.toml`.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder};

use crate::state::AppState;

/// The label of the app's main window (tauri.conf.json's).
pub const MAIN_WINDOW: &str = "main";

/// The transparent window the intro plays in.
pub const SPLASH_WINDOW: &str = "splash";

/// The intro, plus its fade: the intro kit's `SCAN_MS` (two sweeps of the website's scanner over
/// the icon, 4000 ms) + `LEAVE_MS` (420). ⛔ `splash_window.test.ts` fails the build if Rust, the
/// kit and the stylesheet part (the owner, 2026-12-04: the scanner intro, silent).
pub const SPLASH_MS: u64 = 4000 + 420;

/// How long past the intro the watchdog waits before it hands over itself: a page that threw,
/// a missing asset or a webview that never started must not leave the app without a window.
pub const SPLASH_GRACE_MS: u64 = 4000;

#[derive(Debug, Default, Serialize, Deserialize)]
struct Record {
    seen: bool,
}

/// Whether the intro has played all the way through on this install.
pub fn seen_in(path: &Path) -> bool {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Record>(&text).ok())
        .is_some_and(|record| record.seen)
}

/// Record that the intro has played through, written aside and renamed into place.
pub fn record_seen(path: &Path) -> std::io::Result<()> {
    let json =
        serde_json::to_string_pretty(&Record { seen: true }).map_err(std::io::Error::other)?;
    // On a fresh install the settings folder isn't there yet: the write failed, and the
    // intro would have played again at the next start (Gemini's review, B-111).
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, json)?;
    std::fs::rename(&tmp, path)
}

/// Whether the intro plays: on the first run only, until it has played through once; never
/// after that (the owner, 2026-12-04).
pub fn plays(seen: bool) -> bool {
    !seen
}

/// Whether a launch may play the intro at all: a plain start only (the exe, the Start menu, a
/// shortcut). A paste or a drag from Explorer that starts the closed app, a further copy while it
/// runs, the context menu's verbs and the login item open straight onto their work (the owner,
/// 2026-11-22: *"ensure that doing multiple copying processes doesn't open up the intro at all as
/// well, it should only open it up if you double click the exe or open the exe another way"*;
/// roadmap 17.5aj).
pub fn launch_may_play(action: &crate::cli::CliAction, start_minimized: bool) -> bool {
    matches!(action, crate::cli::CliAction::Run) && !start_minimized
}

fn record_path(app: &AppHandle) -> Option<PathBuf> {
    let state = app.try_state::<AppState>()?;
    Some(state.settings_path.parent()?.join("splash.json"))
}

/// Opens the intro's window if it plays, arming the watchdog. `false` when it does not play (or
/// cannot open), in which case the caller shows the app at once.
///
/// ⚠ Not on macOS: a transparent window there needs Tauri's private macOS API, which this app
/// does not take; the Mac opens straight onto the app.
pub fn open(app: &AppHandle) -> bool {
    let seen = record_path(app).is_some_and(|path| seen_in(&path));
    if cfg!(target_os = "macos") || !plays(seen) {
        return false;
    }
    let Ok(window) =
        WebviewWindowBuilder::new(app, SPLASH_WINDOW, WebviewUrl::App("splash.html".into()))
            .title("Freally File Manager")
            .decorations(false)
            .transparent(true)
            .skip_taskbar(true)
            .always_on_top(true)
            .resizable(false)
            .shadow(false)
            .focused(false)
            .visible(true)
            .build()
    else {
        return false;
    };
    // ⛔ Every click and every move goes through to whatever is under it: the window covers the
    // whole monitor, and it took the desktop and every other app from the person while it played
    // (owner, 2026-11-22: "still let's me click my desktop or other applications even when the
    // intro is going on"). It has nothing to click, and it plays on the first run only.
    let _ = window.set_ignore_cursor_events(true);
    // The whole monitor, so the transparent window has no edge anywhere near the icon.
    if let Some(monitor) = window.primary_monitor().ok().flatten() {
        let size = monitor.size();
        let position = monitor.position();
        let _ = window.set_size(PhysicalSize::new(size.width, size.height));
        let _ = window.set_position(PhysicalPosition::new(position.x, position.y));
    }
    let watchdog = app.clone();
    let _ = std::thread::Builder::new()
        .name("freally-splash-watchdog".into())
        .spawn(move || {
            std::thread::sleep(Duration::from_millis(SPLASH_MS + SPLASH_GRACE_MS));
            let main = watchdog.clone();
            let _ = watchdog.run_on_main_thread(move || hand_over(&main));
        });
    true
}

/// Set by the first hand-over.
static HANDED_OVER: AtomicBool = AtomicBool::new(false);

/// Whether this is the first hand-over: the page and the watchdog both call it, and the
/// watchdog's, 12 s on, showed again a window the person had hidden to the tray since
/// (Gemini's review, B-111).
fn first_hand_over(flag: &AtomicBool) -> bool {
    !flag.swap(true, Ordering::AcqRel)
}

/// Closes the intro's window if it is still open and shows the app. The page and the watchdog
/// may both call it; the first wins.
pub fn hand_over(app: &AppHandle) {
    if !first_hand_over(&HANDED_OVER) {
        return;
    }
    if let Some(splash) = app.get_webview_window(SPLASH_WINDOW) {
        let _ = splash.close();
    }
    if let Some(window) = app.get_webview_window(MAIN_WINDOW)
        && !window.is_visible().unwrap_or(false)
    {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// The intro has ended: record it if it played all the way through, then hand over.
#[tauri::command]
pub fn splash_finished(app: AppHandle, played_through: bool) {
    if played_through && let Some(path) = record_path(&app) {
        let _ = record_seen(&path);
    }
    hand_over(&app);
}

/// Whether the intro has played through (it never plays again once it has).
#[tauri::command]
pub fn splash_seen(app: AppHandle) -> bool {
    record_path(&app).is_some_and(|path| seen_in(&path))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Roadmap 17.5aj: a copy never starts with the intro, cold or warm.
    #[test]
    fn a_copy_from_explorer_never_plays_the_intro() {
        use crate::cli::{CliAction, EnqueueArgs, EnqueueVerb};
        let handoff = || EnqueueArgs {
            verb: EnqueueVerb::Copy,
            paths: vec!["C:/a/x".into()],
            destination: Some("D:/b".into()),
            files_from: None,
            relative_to: None,
        };
        assert!(launch_may_play(&CliAction::Run, false), "a plain start");
        assert!(
            !launch_may_play(&CliAction::Run, true),
            "the login item, minimized"
        );
        assert!(!launch_may_play(&CliAction::Paste("D:/b".into()), false));
        assert!(!launch_may_play(&CliAction::Handoff(handoff()), false));
        assert!(!launch_may_play(&CliAction::Enqueue(handoff()), false));
        assert!(!launch_may_play(&CliAction::CopyHandler, false));
    }

    /// B-111 (Gemini, 2026-12-01): on a fresh install the settings folder
    /// isn't there yet, the record failed to write, and the intro would have
    /// played again at every start.
    #[test]
    fn the_record_is_written_on_a_fresh_install() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("not-yet").join("splash.json");
        record_seen(&path).unwrap();
        assert!(seen_in(&path));
    }

    /// B-111: the page and the watchdog both hand over, and the watchdog's,
    /// 12 s on, showed again a window the person had hidden to the tray.
    /// The first wins.
    #[test]
    fn only_the_first_hand_over_acts() {
        let flag = AtomicBool::new(false);
        assert!(first_hand_over(&flag));
        assert!(!first_hand_over(&flag));
    }

    #[test]
    fn it_plays_on_the_first_run_only() {
        assert!(plays(false), "the first run: not yet seen");
        assert!(!plays(true), "never again once it has played through");
    }

    #[test]
    fn the_record_is_kept_and_a_damaged_one_is_not_seen() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("splash.json");
        assert!(!seen_in(&path));
        record_seen(&path).unwrap();
        assert!(seen_in(&path));
        std::fs::write(&path, b"{ not json").unwrap();
        assert!(!seen_in(&path));
    }
}
