//! The paste chooser: a small window of its own that asks who copies a
//! paste from Explorer, Windows Explorer or Freally File Manager.
//!
//! Owner, 2026-11-17: *"it should only come up with the "Windows Explorer"
//! file copy with its icon or "Freally File Manager" file copy with it's
//! icon whenever there is a paste in windows explorer, a ctrl+v or a
//! dragging and moving of files not when the app first starts"*. So a
//! paste never opens the app's main window: the chooser comes up alone.
//! "Windows Explorer" copies with Windows' own copy and the app window is
//! never seen; "Freally File Manager" opens the app with the copy.
//! Settings → Shell (asked once at the first start) can skip the question.

use std::sync::Mutex;

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::ipc::ShellEnqueueDto;
use crate::shell::{ShellRequest, deliver};

/// The chooser window's label (its capability is `paste-chooser.json`).
pub const PASTE_WINDOW_LABEL: &str = "paste-chooser";

/// The paste waiting for an answer. A second paste while the chooser is
/// open replaces it (the window shows the newer one).
static WAITING: Mutex<Option<ShellEnqueueDto>> = Mutex::new(None);

/// Who copies a paste.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Engine {
    Windows,
    Freally,
}

impl Engine {
    pub fn from_wire(s: &str) -> Option<Self> {
        match s {
            "windows" => Some(Engine::Windows),
            "freally" => Some(Engine::Freally),
            _ => None,
        }
    }
}

/// Keep `paste` for the chooser, and bring the chooser up.
pub fn ask(app: &AppHandle, paste: ShellEnqueueDto) -> Result<(), String> {
    *WAITING.lock().map_err(|_| "paste-chooser lock poisoned")? = Some(paste);
    if let Some(win) = app.get_webview_window(PASTE_WINDOW_LABEL) {
        // Already open: it reloads the paste and comes to the front.
        let _ = tauri::Emitter::emit(&win, "paste-choice-changed", ());
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
        return Ok(());
    }
    WebviewWindowBuilder::new(app, PASTE_WINDOW_LABEL, WebviewUrl::App("paste-chooser.html".into()))
        .title("Paste — Freally File Manager")
        .inner_size(440.0, 300.0)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .always_on_top(true)
        .center()
        .focused(true)
        .build()
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// The paste the chooser shows (left waiting until it is answered).
#[tauri::command]
pub fn paste_choice_request() -> Option<ShellEnqueueDto> {
    WAITING.lock().ok().and_then(|w| w.clone())
}

/// The chooser's answer: `"windows"` or `"freally"`. The chooser closes.
#[tauri::command]
pub fn paste_choose(app: AppHandle, engine: String) -> Result<(), String> {
    let engine = Engine::from_wire(&engine).ok_or_else(|| format!("unknown engine: {engine}"))?;
    let paste = WAITING
        .lock()
        .map_err(|_| "paste-chooser lock poisoned")?
        .take()
        .ok_or("nothing is waiting to be pasted")?;
    if let Some(win) = app.get_webview_window(PASTE_WINDOW_LABEL) {
        let _ = win.close();
    }
    run(&app, paste, engine);
    Ok(())
}

/// Copy `paste` with `engine`: Windows' own copy (no app window), or
/// Freally's (the app's window opens on it).
pub fn run(app: &AppHandle, mut paste: ShellEnqueueDto, engine: Engine) {
    match engine {
        Engine::Windows => {
            let Some(dest) = paste.destination.clone() else {
                return;
            };
            let is_move = paste.verb == "move";
            let sources = paste.paths.iter().map(std::path::PathBuf::from).collect();
            // Explorer's, Finder's or the Linux file manager's own copy.
            std::thread::spawn(move || {
                if let Err(e) = crate::system_copy::run(is_move, sources, dest.into()) {
                    eprintln!("[paste] the system's copy failed: {e}");
                }
            });
        }
        Engine::Freally => {
            paste.engine = Some("freally");
            deliver(app, ShellRequest::Enqueue(paste));
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.show();
                let _ = win.unminimize();
                let _ = win.set_focus();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chooser_answers_windows_or_freally_and_nothing_else() {
        assert_eq!(Engine::from_wire("windows"), Some(Engine::Windows));
        assert_eq!(Engine::from_wire("freally"), Some(Engine::Freally));
        assert_eq!(Engine::from_wire("ask"), None);
        assert_eq!(Engine::from_wire(""), None);
    }
}
