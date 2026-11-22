//! Paths for the Win32 calls that take a raw wide string (`CopyFile2`,
//! `CreateFileW`, `CreateHardLinkW`, the stream and security calls).
//!
//! Rust's own file calls hand Windows a long absolute path in its `\\?\`
//! form by themselves. A raw Win32 call does not: unless Windows' long-path
//! setting is on *and* the program says it is long-path aware, Windows
//! refuses a path of 260 characters or more ("The system cannot find the
//! path specified"). Until 2026-11-21 every copy into a folder that deep
//! failed on the fast path, even with the setting on (the owner: "what
//! happens if there is too long of a path from one place to another").
#![cfg(windows)]

use std::os::windows::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};

/// From this many UTF-16 units a path goes in its `\\?\` form: 260
/// (`MAX_PATH`) less the 12 a folder's own 8.3 entry may need, as Rust's
/// standard library counts.
const LONG: usize = 248;

/// `path` as a Win32 call should see it: a long absolute path in its
/// extended-length form, anything else as it is. A path with `.` or `..`
/// is left alone, since the `\\?\` form turns off the normalisation that
/// would resolve them.
pub fn for_win32(path: &Path) -> PathBuf {
    let Some(text) = path.to_str() else {
        return path.to_path_buf();
    };
    if !path.is_absolute()
        || freally_core::path_utf16_len(path) < LONG
        || text.starts_with(r"\\?\")
        || text.starts_with(r"\\.\")
        || path
            .components()
            .any(|c| matches!(c, Component::CurDir | Component::ParentDir))
    {
        return path.to_path_buf();
    }
    // The extended-length form takes backslashes only.
    freally_core::apply_long_path_prefix(Path::new(&text.replace('/', "\\")))
}

/// `path` as a NUL-terminated wide string for a Win32 call.
pub fn wide(path: &Path) -> Vec<u16> {
    for_win32(path)
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_path_is_left_as_it_is() {
        let p = Path::new(r"C:\Users\me\file.txt");
        assert_eq!(for_win32(p), p);
    }

    #[test]
    fn a_long_drive_path_takes_the_extended_form() {
        let long = format!(r"C:\{}\file.txt", "d".repeat(300));
        assert_eq!(
            for_win32(Path::new(&long)),
            PathBuf::from(format!(r"\\?\{long}"))
        );
    }

    #[test]
    fn a_long_share_path_takes_the_unc_form() {
        let long = format!(r"\\server\share\{}\file.txt", "d".repeat(300));
        let want = format!(r"\\?\UNC\server\share\{}\file.txt", "d".repeat(300));
        assert_eq!(for_win32(Path::new(&long)), PathBuf::from(want));
    }

    #[test]
    fn forward_slashes_become_backslashes_in_the_extended_form() {
        let long = format!("C:/{}/file.txt", "d".repeat(300));
        let want = format!(r"\\?\C:\{}\file.txt", "d".repeat(300));
        assert_eq!(for_win32(Path::new(&long)), PathBuf::from(want));
    }

    #[test]
    fn a_long_path_with_dot_dot_or_a_prefix_already_is_left_alone() {
        let dots = format!(r"C:\{}\..\file.txt", "d".repeat(300));
        assert_eq!(for_win32(Path::new(&dots)), PathBuf::from(&dots));
        let done = format!(r"\\?\C:\{}\file.txt", "d".repeat(300));
        assert_eq!(for_win32(Path::new(&done)), PathBuf::from(&done));
    }

    #[test]
    fn wide_ends_with_its_nul() {
        assert_eq!(wide(Path::new("C:\\a")).last(), Some(&0));
    }
}
