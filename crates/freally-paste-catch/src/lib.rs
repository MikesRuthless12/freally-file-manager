//! Catch a paste before the file manager copies it (owner, 2026-11-17: on
//! macOS and Linux, "if someone pastes or ctrl+v's a file into the desktop
//! or something, … ask if you want my app to do it instead as soon as it
//! starts").
//!
//! Windows has its own way (the copy handler inside Explorer,
//! `freally-shellext`). Finder and the Linux file managers offer no hook
//! into their copying, so the paste is caught one step earlier, at the key:
//!
//! - **macOS**: an event tap sees ⌘V (and ⌥⌘V, Finder's "Move Item Here")
//!   while Finder is in front with files on the pasteboard, keeps it from
//!   Finder, and hands it to Freally with Finder's insertion location
//!   (the front window's folder, or the desktop). It needs the
//!   Accessibility permission, asked once.
//! - **Linux (X11)**: a key grab sees Ctrl+V while a known file manager or
//!   the desktop is in front and files are on the clipboard; anything else
//!   is passed on untouched (the key is sent again with the grab off).
//!   The destination is the window's title when that is a folder;
//!   otherwise Freally asks where.
//! - **Wayland, or anything else**: [`run`] answers `Unsupported`; the
//!   "Paste with Freally File Manager" menu entries still work.
//!
//! What happens next is the app's: with Freally the default it copies,
//! otherwise its chooser asks; "Finder" (or the file manager) chosen, the
//! app has the system copy it.

use std::path::PathBuf;

/// One paste caught.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caught {
    /// Where the paste was going, when known.
    pub destination: Option<PathBuf>,
    /// The key asked for a move (⌥⌘V in Finder).
    pub is_move: bool,
}

/// Why [`run`] could not start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatchError {
    /// This system offers no way (Windows: Explorer's own handler; Wayland).
    Unsupported(&'static str),
    /// The permission it needs was not given (macOS Accessibility); the
    /// system has been asked to show its prompt.
    NeedsPermission,
    /// It could not start for another reason.
    Failed(String),
}

impl std::fmt::Display for CatchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unsupported(why) => write!(f, "not available here: {why}"),
            Self::NeedsPermission => write!(f, "needs the Accessibility permission"),
            Self::Failed(e) => write!(f, "{e}"),
        }
    }
}

/// What the app answers for a paste the key would start: take it, or let
/// the file manager have it.
pub trait Catcher: Send + Sync + 'static {
    /// Files are on the clipboard and Freally (or its question) should
    /// have this paste. Asked for every paste key in a file manager.
    fn wants(&self) -> bool;
    /// The paste, kept from the file manager. Runs off the key's thread.
    fn caught(&self, paste: Caught);
}

/// Catch pastes until the process ends. Blocks.
pub fn run(catcher: impl Catcher) -> Result<(), CatchError> {
    imp::run(catcher)
}

/// The Linux file managers (and desktops) whose Ctrl+V is caught, by the
/// first part of `WM_CLASS` (the instance) or the second (the class).
/// Pure.
pub fn is_file_manager(wm_class: &str) -> bool {
    const KNOWN: [&str; 14] = [
        "nautilus",
        "org.gnome.nautilus",
        "nemo",
        "nemo-desktop",
        "caja",
        "thunar",
        "xfdesktop",
        "dolphin",
        "pcmanfm",
        "pcmanfm-qt",
        "spacefm",
        "desktop_window",
        "ding",
        "io.elementary.files",
    ];
    wm_class
        .split('\0')
        .filter(|s| !s.is_empty())
        .any(|part| KNOWN.contains(&part.to_lowercase().as_str()))
}

/// A window title that is a folder (Thunar, PCManFM and Nemo can show the
/// full path), or `None`. Pure but for the existence check.
pub fn folder_in_title(title: &str) -> Option<PathBuf> {
    // "/home/me/Pictures - File Manager" (Thunar, PCManFM): the part before
    // a dash; "Pictures - /home/me/Pictures" (Nemo's full-path titles): the
    // part after one. Every split is tried, so a folder whose own name has a
    // " - " in it is still found.
    let mut candidates = vec![title];
    for (at, _) in title.match_indices(" - ") {
        candidates.push(&title[..at]);
        candidates.push(&title[at + 3..]);
    }
    candidates.into_iter().map(str::trim).find_map(|part| {
        let expanded = if let Some(rest) = part.strip_prefix('~') {
            std::env::var_os("HOME").map(|h| PathBuf::from(h).join(rest.trim_start_matches('/')))?
        } else {
            PathBuf::from(part)
        };
        (expanded.is_absolute() && expanded.is_dir()).then_some(expanded)
    })
}

/// Finder's answer for its insertion location (`osascript`), as a folder.
/// Pure.
pub fn folder_from_osascript(out: &str) -> Option<PathBuf> {
    let line = out.lines().next()?.trim();
    if !line.starts_with('/') {
        return None;
    }
    let trimmed = line.trim_end_matches('/');
    Some(PathBuf::from(if trimmed.is_empty() {
        "/"
    } else {
        trimmed
    }))
}

#[cfg(target_os = "macos")]
#[path = "macos.rs"]
mod imp;

#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod imp;

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
mod imp {
    pub fn run(_catcher: impl super::Catcher) -> Result<(), super::CatchError> {
        Err(super::CatchError::Unsupported(
            "Windows has the copy handler inside Explorer",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_known_file_managers_and_desktops_are_caught_and_nothing_else() {
        assert!(is_file_manager("org.gnome.Nautilus\0org.gnome.Nautilus\0"));
        assert!(is_file_manager("nemo\0Nemo\0"));
        assert!(is_file_manager("thunar\0Thunar\0"));
        assert!(is_file_manager("dolphin\0dolphin\0"));
        assert!(is_file_manager("desktop_window\0Nautilus\0"));
        assert!(
            !is_file_manager("gnome-terminal-server\0Gnome-terminal\0"),
            "a terminal's Ctrl+V is its own"
        );
        assert!(!is_file_manager("code\0Code\0"));
        assert!(!is_file_manager(""));
    }

    #[test]
    fn finder_insertion_location_is_read_as_a_folder() {
        assert_eq!(
            folder_from_osascript("/Users/me/Desktop/\n"),
            Some(PathBuf::from("/Users/me/Desktop"))
        );
        assert_eq!(folder_from_osascript("/\n"), Some(PathBuf::from("/")));
        assert_eq!(folder_from_osascript("execution error: …"), None);
    }

    #[test]
    fn a_title_is_a_destination_only_when_it_is_a_folder() {
        let here = std::env::temp_dir();
        let title = format!("{} - File Manager", here.display());
        assert_eq!(folder_in_title(&title), Some(here.clone()));
        assert_eq!(
            folder_in_title("Pictures"),
            None,
            "a bare name is not a place"
        );
        assert_eq!(folder_in_title("/no/such/folder - Files"), None);
    }

    /// Nemo with full-path titles names its window "name - /the/full/path"
    /// (found 2026-11-17 in the Linux end to end: the destination was not
    /// read, and the paste asked where instead of copying).
    #[test]
    fn nemo_names_the_folder_after_a_dash() {
        let here = std::env::temp_dir();
        let name = here
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let title = format!("{name} - {}", here.display());
        assert_eq!(folder_in_title(&title), Some(here));
    }

    #[test]
    fn elsewhere_it_says_why_it_cannot_catch() {
        #[cfg(not(any(target_os = "macos", target_os = "linux")))]
        {
            struct Never;
            impl Catcher for Never {
                fn wants(&self) -> bool {
                    false
                }
                fn caught(&self, _: Caught) {}
            }
            assert!(matches!(run(Never), Err(CatchError::Unsupported(_))));
        }
    }
}
