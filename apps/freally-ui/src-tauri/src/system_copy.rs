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

/// osascript's arguments: `-e <script> <destination> <sources…>`.
///
/// osascript reads its options up to the first path, so a destination
/// starting with `-` (`-e`) was read as a second `-e`, and the path after it
/// was run as AppleScript (Gemini's review, S-52). Only absolute paths go in,
/// and an absolute path starts with `/`, never `-`. (Not `--` as well:
/// whether osascript passes it on to the script's argv cannot be checked
/// without a Mac, and if it did, `item 1 of argv` would no longer be the
/// destination.)
pub fn finder_args(
    is_move: bool,
    sources: &[PathBuf],
    destination: &Path,
) -> Result<Vec<std::ffi::OsString>, String> {
    if let Some(path) = std::iter::once(destination)
        .chain(sources.iter().map(PathBuf::as_path))
        .find(|path| !path.is_absolute())
    {
        return Err(format!("not an absolute path: {}", path.display()));
    }
    let mut args: Vec<std::ffi::OsString> = vec!["-e".into(), finder_script(is_move).into()];
    args.push(destination.into());
    args.extend(sources.iter().map(|s| s.as_os_str().to_owned()));
    Ok(args)
}

#[cfg(target_os = "macos")]
fn finder(is_move: bool, sources: &[PathBuf], destination: &Path) -> Result<(), String> {
    let out = std::process::Command::new("osascript")
        .args(finder_args(is_move, sources, destination)?)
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

    /// S-52 (Gemini, 2026-12-01): osascript read its options up to the
    /// first path, so a destination starting with `-` (`-e`) was read as a
    /// second `-e`, and the next path was run as AppleScript.
    #[test]
    fn finder_paths_come_after_the_end_of_options() {
        let root = if cfg!(windows) { "C:/" } else { "/" };
        let dest = PathBuf::from(format!("{root}dest"));
        let src = vec![PathBuf::from(format!("{root}a.txt"))];
        let args = finder_args(false, &src, &dest).expect("absolute paths");
        assert_eq!(args[0], "-e");
        assert_eq!(args[2], dest.as_os_str());
        assert_eq!(args[3], src[0].as_os_str());
        // No path can be read as an option.
        assert!(
            args[2..]
                .iter()
                .all(|a| !a.to_string_lossy().starts_with('-'))
        );

        assert!(
            finder_args(false, &src, Path::new("-e")).is_err(),
            "a relative destination"
        );
        assert!(
            finder_args(false, &[PathBuf::from("-e")], &dest).is_err(),
            "a relative source"
        );
    }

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
