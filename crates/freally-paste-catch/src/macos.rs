//! macOS: an event tap on ⌘V / ⌥⌘V while Finder is in front.
//!
//! The tap's callback must answer at once (macOS turns a slow tap off), so
//! it only looks: Finder in front, the key, files on the pasteboard, the
//! app wanting it. A caught paste is dropped there and handled on a thread
//! of its own (Finder's insertion location asked over AppleScript).

use std::sync::Arc;

use core_foundation::base::TCFType;
use core_foundation::boolean::CFBoolean;
use core_foundation::dictionary::CFDictionary;
use core_foundation::runloop::CFRunLoop;
use core_foundation::string::CFString;
use core_graphics::event::{
    CGEventFlags, CGEventTap, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement,
    CGEventType, CallbackResult, EventField,
};
use objc2_app_kit::NSWorkspace;

use super::{CatchError, Catcher, Caught, folder_from_osascript};

/// `kVK_ANSI_V`.
const KEY_V: i64 = 9;
const FINDER: &str = "com.apple.finder";

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrustedWithOptions(options: core_foundation::dictionary::CFDictionaryRef)
    -> bool;
}

/// Whether this process may watch keys; asks macOS to show its prompt
/// when not.
fn trusted_or_ask() -> bool {
    let key = CFString::new("AXTrustedCheckOptionPrompt");
    let options =
        CFDictionary::from_CFType_pairs(&[(key.as_CFType(), CFBoolean::true_value().as_CFType())]);
    // SAFETY: a plain query with a valid dictionary.
    unsafe { AXIsProcessTrustedWithOptions(options.as_concrete_TypeRef()) }
}

fn finder_in_front() -> bool {
    let workspace = NSWorkspace::sharedWorkspace();
    workspace
        .frontmostApplication()
        .and_then(|app| app.bundleIdentifier())
        .is_some_and(|id| id.to_string() == FINDER)
}

/// Finder's insertion location: the front window's folder, or the desktop.
/// (macOS only, as this whole file is: no console to hide.)
#[cfg(target_os = "macos")]
fn finder_destination() -> Option<std::path::PathBuf> {
    let out = std::process::Command::new("osascript")
        .args([
            "-e",
            "tell application \"Finder\" to get POSIX path of (insertion location as alias)",
        ])
        .output()
        .ok()?;
    folder_from_osascript(&String::from_utf8_lossy(&out.stdout))
}

pub fn run(catcher: impl Catcher) -> Result<(), CatchError> {
    if !trusted_or_ask() {
        return Err(CatchError::NeedsPermission);
    }
    let catcher = Arc::new(catcher);
    let for_tap = Arc::clone(&catcher);
    CGEventTap::with_enabled(
        CGEventTapLocation::Session,
        CGEventTapPlacement::HeadInsertEventTap,
        CGEventTapOptions::Default,
        vec![CGEventType::KeyDown],
        move |_proxy, kind, event| {
            if !matches!(kind, CGEventType::KeyDown) {
                return CallbackResult::Keep;
            }
            let key = event.get_integer_value_field(EventField::KEYBOARD_EVENT_KEYCODE);
            let flags = event.get_flags();
            let command = flags.contains(CGEventFlags::CGEventFlagCommand);
            let others =
                flags.intersects(CGEventFlags::CGEventFlagShift | CGEventFlags::CGEventFlagControl);
            if key != KEY_V || !command || others || !finder_in_front() || !for_tap.wants() {
                return CallbackResult::Keep;
            }
            let is_move = flags.contains(CGEventFlags::CGEventFlagAlternate);
            let catcher = Arc::clone(&for_tap);
            std::thread::spawn(move || {
                catcher.caught(Caught {
                    destination: finder_destination(),
                    is_move,
                })
            });
            // Kept from Finder: Freally (or its question) has this paste.
            CallbackResult::Drop
        },
        CFRunLoop::run_current,
    )
    .map_err(|()| CatchError::Failed("macOS refused the event tap".to_string()))
}
