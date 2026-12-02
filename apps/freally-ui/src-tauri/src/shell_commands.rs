//! FFM-M01 — Explorer copy-verb takeover control surface.
//!
//! The stored [`freally_settings::ShellSettings::intercept_default_copy`]
//! flag now drives a real registry override: when on, Explorer's built-in
//! copy verb (Ctrl+C / Ctrl+V / drag-copy) is rerouted into Freally's
//! queue via `HKCU\…\*\shell\copy\DelegateExecute`. `update_settings`
//! calls [`sync_copy_interceptor`] whenever the flag flips; this module
//! also exposes a status probe and a one-click revert command.
//!
//! Windows-only: Finder and GTK expose no equivalent copy-verb hook, so
//! on other platforms every entry point is a benign no-op and the status
//! reports `supported: false`.

use serde::Serialize;

/// Apply or revert the copy interceptor to match `enabled`.
///
/// Returns the OS error message on failure (most commonly: the copy
/// handler DLL is not registered, so arming is refused to avoid breaking
/// the user's Ctrl+C). No-op success on non-Windows.
#[cfg(windows)]
pub fn sync_copy_interceptor(enabled: bool) -> Result<(), String> {
    use freally_shellext::registry;
    let res = if enabled {
        registry::apply_copy_interceptor()
    } else {
        registry::remove_copy_interceptor()
    };
    res.map_err(|e| e.message())
}

#[cfg(not(windows))]
pub fn sync_copy_interceptor(_enabled: bool) -> Result<(), String> {
    Ok(())
}

/// Locate the shell-extension DLL that ships beside the app (packaged)
/// or in the cargo target dir (dev). The registration writes this path
/// into `InprocServer32` so Explorer can load the handler.
#[cfg(windows)]
fn shellext_dll_path() -> Option<std::path::PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    [
        dir.join("freally_shellext.dll"),
        dir.join("deps").join("freally_shellext.dll"),
    ]
    .into_iter()
    .find(|p| p.exists())
}

/// [`shellext_dll_path`] for the copy handler's watcher.
#[cfg(windows)]
pub fn shellext_dll_path_pub() -> Option<std::path::PathBuf> {
    shellext_dll_path()
}

/// Register or unregister the Explorer context-menu handler — the
/// actual `HKCU\…\CLSID\…` + verb keys, done from inside the app so the
/// Settings checkbox controls the real registry state (not just a
/// stored preference). Unregistering also removes the copy interceptor,
/// which would otherwise point Explorer's copy verb at a class we just
/// deleted. No-op success on non-Windows (Finder/GTK integration is
/// installer-managed there).
#[cfg(windows)]
pub fn sync_context_menu_registration(enabled: bool) -> Result<(), String> {
    use freally_shellext::registry::{self, InstallScope};
    // FFM-M21 — a portable install must not write its absolute path
    // into HKCU. The stick gets unplugged and the host is left with
    // context-menu entries pointing at a drive letter that now belongs
    // to something else. Enabling is refused; disabling still runs, so
    // a user who went portable *after* registering can still clean up.
    if enabled && !freally_settings::portable::allows_os_integration() {
        return Err("err-shell-portable".to_string());
    }
    if enabled {
        let dll = shellext_dll_path()
            .ok_or("the Freally shell-extension DLL was not found next to the app")?;
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let keys = registry::all_registration_keys(
            InstallScope::PerUser,
            &dll.to_string_lossy(),
            &exe.to_string_lossy(),
        );
        // Written only when something differs (a first start, a moved or
        // updated install, a cleaner that removed them), then Explorer is
        // told, so the entries show without signing out.
        if !registry::registration_matches(&keys) {
            registry::apply_registration(&keys).map_err(|e| e.message())?;
            registry::notify_shell_changed();
        }
        Ok(())
    } else {
        // Drop the interceptor first — it references the CLSID below.
        let _ = registry::remove_copy_interceptor();
        // The delete path only reads key names, so empty paths are fine
        // for composing the keys to remove.
        let keys = registry::all_registration_keys(InstallScope::PerUser, "", "");
        registry::delete_registration(&keys).map_err(|e| e.message())?;
        registry::notify_shell_changed();
        Ok(())
    }
}

/// Elsewhere the file manager's entries (Finder's, Nautilus's, Nemo's) are
/// the installer's: nothing to write here, as the comment above says (found
/// 2026-11-17: the Linux build failed, the stand-in had gone missing).
#[cfg(not(windows))]
pub fn sync_context_menu_registration(_enabled: bool) -> Result<(), String> {
    Ok(())
}

/// At every start: the Explorer entries match the setting and point at
/// this app (found 2026-11-17: nothing registered them on a fresh
/// install; they were written only when the Settings switch was flipped).
/// A portable copy leaves the registry alone.
pub fn ensure_context_menu_registration(enabled: bool) {
    if !enabled || !freally_settings::portable::allows_os_integration() {
        return;
    }
    if let Err(e) = sync_context_menu_registration(true) {
        eprintln!("[shell-context-menu] {e}");
    }
}

// ---------------------------------------------------------------------
// FFM-M01 — paste chooser "System copy / move".
// ---------------------------------------------------------------------

/// What [`system_paste`] returns for the completion toast. `items` are
/// files copied plus whole entries moved by rename (a same-volume
/// renamed folder counts once, with 0 bytes — nothing was rewritten).
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemPasteReport {
    pub items: u64,
    pub bytes: u64,
}

/// Plain unverified recursive transfer — the deliberate contrast to
/// Freally's verified engine: no hashing, no journal, no queue, like
/// the OS file manager's own paste. Overwrites existing files, exactly
/// as an OS paste does after its confirm.
pub(crate) fn plain_transfer(
    src: &std::path::Path,
    target: &std::path::Path,
    report: &mut SystemPasteReport,
) -> Result<(), String> {
    // Looked at as itself, never through a link: following links as it
    // recursed, a link to its own folder recursed until the path was too
    // long, and one out of the tree copied whatever it pointed at (Gemini's
    // review, S-56). A link is copied as a link.
    let meta = std::fs::symlink_metadata(src).map_err(|e| format!("{}: {e}", src.display()))?;
    if meta.file_type().is_symlink() {
        #[cfg(unix)]
        {
            let points_to =
                std::fs::read_link(src).map_err(|e| format!("{}: {e}", src.display()))?;
            std::os::unix::fs::symlink(points_to, target)
                .map_err(|e| format!("{}: {e}", target.display()))?;
            report.items += 1;
            return Ok(());
        }
        #[cfg(not(unix))]
        return Err(format!("links are not copied here: {}", src.display()));
    }
    if meta.is_dir() {
        // Pasting a folder into itself would recurse forever. Compared as
        // real paths: written paths let a destination reached through a
        // link inside the source pass (S-56).
        let inside = match (
            src.canonicalize(),
            target.parent().map(std::path::Path::canonicalize),
        ) {
            (Ok(src), Some(Ok(parent))) => parent.starts_with(src),
            _ => target.starts_with(src),
        };
        if inside {
            return Err(format!(
                "cannot paste a folder into itself: {}",
                src.display()
            ));
        }
        std::fs::create_dir_all(target).map_err(|e| format!("{}: {e}", target.display()))?;
        let entries = std::fs::read_dir(src).map_err(|e| format!("{}: {e}", src.display()))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("{}: {e}", src.display()))?;
            plain_transfer(&entry.path(), &target.join(entry.file_name()), report)?;
        }
    } else {
        let bytes = std::fs::copy(src, target).map_err(|e| format!("{}: {e}", src.display()))?;
        report.items += 1;
        report.bytes += bytes;
    }
    Ok(())
}

/// Whether a system paste's `verb` is a move: "copy" or "move", nothing
/// else. Anything that was not "move" was taken as a copy (Gemini's review,
/// S-56).
pub(crate) fn paste_is_move(verb: &str) -> Result<bool, String> {
    match verb {
        "copy" => Ok(false),
        "move" => Ok(true),
        other => Err(format!("not a paste verb: {other:?}")),
    }
}

pub(crate) fn remove_source(src: &std::path::Path) -> Result<(), String> {
    let res = if src.is_dir() {
        std::fs::remove_dir_all(src)
    } else {
        std::fs::remove_file(src)
    };
    res.map_err(|e| format!("{}: {e}", src.display()))
}

/// The paste chooser's "System copy / move" row: a fast, unverified
/// filesystem transfer on a blocking thread. `verb` is `"copy"` or
/// `"move"`; move tries a same-volume rename first and falls back to
/// copy + delete across volumes.
#[tauri::command]
pub async fn system_paste(
    verb: String,
    sources: Vec<String>,
    destination: String,
) -> Result<SystemPasteReport, String> {
    // Route every path through the IPC gate, matching every sibling
    // command (trash / eject / sidecar / export). Defense-in-depth: it
    // rejects U+FFFD-mangled, NUL/control-char, and `..` payloads before
    // any filesystem op.
    let dest = crate::ipc_safety::validate_ipc_path(&destination).map_err(|e| e.to_string())?;
    let is_move = paste_is_move(&verb)?;
    let mut srcs = Vec::with_capacity(sources.len());
    for s in &sources {
        srcs.push(crate::ipc_safety::validate_ipc_path(s).map_err(|e| e.to_string())?);
    }
    tauri::async_runtime::spawn_blocking(move || {
        if !dest.is_dir() {
            return Err(format!("destination is not a folder: {}", dest.display()));
        }
        // On Windows, "Windows Explorer" is Windows' own copy: its progress
        // window, its replace-or-skip questions, its Undo.
        #[cfg(windows)]
        {
            let items = srcs.len() as u64;
            crate::windows_copy::run(is_move, srcs, dest)?;
            Ok(SystemPasteReport { items, bytes: 0 })
        }
        #[cfg(not(windows))]
        {
            let mut report = SystemPasteReport::default();
            for src in &srcs {
                let name = src
                    .file_name()
                    .ok_or_else(|| format!("source has no file name: {}", src.display()))?;
                let target = dest.join(name);
                if is_move && std::fs::rename(src, &target).is_ok() {
                    report.items += 1;
                    continue;
                }
                plain_transfer(src, &target, &mut report)?;
                if is_move {
                    remove_source(src)?;
                }
            }
            Ok(report)
        }
    })
    .await
    .map_err(|e| format!("system paste task failed: {e}"))?
}

#[cfg(test)]
mod tests {
    use super::*;

    /// S-56 (Gemini, 2026-12-01): a verb that was not "move" was taken as
    /// "copy", whatever it said.
    #[test]
    fn only_copy_and_move_are_paste_verbs() {
        assert_eq!(paste_is_move("copy"), Ok(false));
        assert_eq!(paste_is_move("move"), Ok(true));
        for bad in ["", "Move", "delete", "copy "] {
            assert!(paste_is_move(bad).is_err(), "{bad:?}");
        }
    }

    /// S-56: the plain copy followed symlinks as it recursed, so a link to
    /// its own folder recursed until the path was too long, and a link out
    /// of the tree copied whatever it pointed at. A link is now copied as a
    /// link.
    #[cfg(unix)]
    #[test]
    fn a_link_is_copied_as_a_link_never_followed() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("a.txt"), b"hello").unwrap();
        std::os::unix::fs::symlink(".", src.join("loop")).unwrap();
        let target = dir.path().join("out");
        let mut report = SystemPasteReport::default();
        plain_transfer(&src, &target, &mut report).expect("no endless recursion");
        let copied = std::fs::symlink_metadata(target.join("loop")).unwrap();
        assert!(copied.file_type().is_symlink());
        assert_eq!(
            std::fs::read_link(target.join("loop")).unwrap(),
            std::path::Path::new(".")
        );
        assert_eq!(std::fs::read(target.join("a.txt")).unwrap(), b"hello");
    }

    /// S-56: the self-paste check compared paths as written, so a
    /// destination reached through a link inside the source passed it.
    #[cfg(unix)]
    #[test]
    fn a_folder_is_not_pasted_into_itself_through_a_link() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src");
        std::fs::create_dir_all(src.join("inner")).unwrap();
        let via = dir.path().join("via");
        std::os::unix::fs::symlink(src.join("inner"), &via).unwrap();
        let mut report = SystemPasteReport::default();
        let err = plain_transfer(&src, &via.join("src"), &mut report).unwrap_err();
        assert!(err.contains("into itself"), "{err}");
    }

    #[test]
    fn plain_transfer_copies_a_tree_and_counts_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src");
        std::fs::create_dir_all(src.join("nested")).unwrap();
        std::fs::write(src.join("a.txt"), b"hello").unwrap();
        std::fs::write(src.join("nested").join("b.txt"), b"world!!").unwrap();

        let mut report = SystemPasteReport::default();
        let target = dir.path().join("dst").join("src");
        plain_transfer(&src, &target, &mut report).unwrap();

        assert_eq!(report.items, 2);
        assert_eq!(report.bytes, 12);
        assert_eq!(std::fs::read(target.join("a.txt")).unwrap(), b"hello");
        assert_eq!(
            std::fs::read(target.join("nested").join("b.txt")).unwrap(),
            b"world!!"
        );
    }

    #[test]
    fn plain_transfer_overwrites_existing_files() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("a.txt");
        let dst = dir.path().join("out.txt");
        std::fs::write(&src, b"new-content").unwrap();
        std::fs::write(&dst, b"old").unwrap();

        let mut report = SystemPasteReport::default();
        plain_transfer(&src, &dst, &mut report).unwrap();
        assert_eq!(std::fs::read(&dst).unwrap(), b"new-content");
    }

    #[test]
    fn plain_transfer_refuses_folder_into_itself() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("folder");
        std::fs::create_dir_all(&src).unwrap();
        let mut report = SystemPasteReport::default();
        let err = plain_transfer(&src, &src.join("folder"), &mut report).unwrap_err();
        assert!(err.contains("into itself"), "{err}");
    }

    #[test]
    fn remove_source_handles_files_and_dirs() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("f.txt");
        std::fs::write(&f, b"x").unwrap();
        remove_source(&f).unwrap();
        assert!(!f.exists());

        let d = dir.path().join("d");
        std::fs::create_dir_all(d.join("inner")).unwrap();
        remove_source(&d).unwrap();
        assert!(!d.exists());
    }
}
