//! The system's own copy, when the chooser's answer is the system
//! (Windows Explorer, Finder, the Linux file manager): the files go
//! through the file manager's own copying, with its own progress.
//!
//! - Windows: Explorer's file operation (`windows_copy`).
//! - macOS: Finder's `duplicate` / `move` (AppleScript; the paths are
//!   arguments, never written into the script).
//! - Linux: Nautilus's file operations over D-Bus (its progress shows);
//!   else KDE's `kioclient`; else plain `cp -a` / `mv`.

use std::path::{Path, PathBuf};

/// Copy (or move) `sources` into `destination` with the system's own copy.
pub fn run(is_move: bool, sources: Vec<PathBuf>, destination: PathBuf) -> Result<(), String> {
    #[cfg(windows)]
    {
        crate::windows_copy::run(is_move, sources, destination).map(|_| ())
    }
    #[cfg(target_os = "macos")]
    {
        finder(is_move, &sources, &destination)
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        linux(is_move, &sources, &destination)
    }
    #[cfg(not(any(windows, unix)))]
    {
        let _ = (is_move, sources, destination);
        Err("no system copy here".to_string())
    }
}

/// The AppleScript that has Finder copy or move: the destination is the
/// first argument, every source after it.
pub fn finder_script(is_move: bool) -> String {
    let verb = if is_move { "move" } else { "duplicate" };
    format!(
        "on run argv\n\
         set target to (POSIX file (item 1 of argv)) as alias\n\
         set picked to {{}}\n\
         repeat with p in (items 2 thru -1 of argv)\n\
         set end of picked to (POSIX file (p as text)) as alias\n\
         end repeat\n\
         tell application \"Finder\" to {verb} picked to target\n\
         end run"
    )
}

#[cfg(target_os = "macos")]
fn finder(is_move: bool, sources: &[PathBuf], destination: &Path) -> Result<(), String> {
    let out = std::process::Command::new("osascript")
        .arg("-e")
        .arg(finder_script(is_move))
        .arg(destination)
        .args(sources)
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// A path as a `file://` URI: every byte but the unreserved ones and `/`
/// written as `%XX`. Pure.
pub fn file_uri(path: &Path) -> String {
    let text = path.to_string_lossy();
    let mut out = String::from("file://");
    for b in text.as_bytes() {
        match *b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' => {
                out.push(char::from(*b))
            }
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

/// A GVariant text literal for a list of strings (`['a', 'b']`), each
/// quote and backslash escaped. Pure.
pub fn gvariant_strings(items: &[String]) -> String {
    let quoted: Vec<String> = items
        .iter()
        .map(|s| format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'")))
        .collect();
    format!("[{}]", quoted.join(", "))
}

#[cfg(all(unix, not(target_os = "macos")))]
fn linux(is_move: bool, sources: &[PathBuf], destination: &Path) -> Result<(), String> {
    use std::process::Command;
    let uris: Vec<String> = sources.iter().map(|p| file_uri(p)).collect();
    // GNOME's Files: its own progress, its own conflicts.
    let method = if is_move { "MoveURIs" } else { "CopyURIs" };
    let nautilus = Command::new("gdbus")
        .args([
            "call",
            "--session",
            "--dest",
            "org.gnome.Nautilus",
            "--object-path",
            "/org/gnome/Nautilus/FileOperations2",
            "--method",
            &format!("org.gnome.Nautilus.FileOperations2.{method}"),
            &gvariant_strings(&uris),
            &format!("'{}'", file_uri(destination).replace('\'', "\\'")),
            "{}",
        ])
        .output();
    if nautilus.is_ok_and(|o| o.status.success()) {
        return Ok(());
    }
    // KDE: kioclient shows its own progress too.
    for kio in ["kioclient6", "kioclient5", "kioclient"] {
        let ok = Command::new(kio)
            .arg(if is_move { "move" } else { "copy" })
            .args(&uris)
            .arg(file_uri(destination))
            .status()
            .is_ok_and(|s| s.success());
        if ok {
            return Ok(());
        }
    }
    let status = if is_move {
        Command::new("mv")
            .arg("--")
            .args(sources)
            .arg(destination)
            .status()
    } else {
        Command::new("cp")
            .args(["-a", "--"])
            .args(sources)
            .arg(destination)
            .status()
    }
    .map_err(|e| e.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{status}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_becomes_a_file_uri_with_its_odd_bytes_escaped() {
        assert_eq!(
            file_uri(Path::new("/home/me/My Pictures/a#1.jpg")),
            "file:///home/me/My%20Pictures/a%231.jpg"
        );
        assert_eq!(file_uri(Path::new("/tmp/é")), "file:///tmp/%C3%A9");
    }

    #[test]
    fn a_gvariant_list_escapes_quotes_and_backslashes() {
        assert_eq!(
            gvariant_strings(&["file:///a".into(), "it's\\".into()]),
            "['file:///a', 'it\\'s\\\\']"
        );
    }

    #[test]
    fn finder_is_told_to_duplicate_or_move_with_the_paths_as_arguments() {
        let copy = finder_script(false);
        assert!(copy.contains("to duplicate picked to target"));
        assert!(finder_script(true).contains("to move picked to target"));
        assert!(!copy.contains('/'), "no path is written into the script");
    }
}
