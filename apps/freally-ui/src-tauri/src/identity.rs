//! The app's identifier, and the move from the one it shipped under.
//!
//! Owner, 2026-10-02: *"move all of them to com.freallyproducts"*. Every
//! Freally app's id is the company's domain reversed (Freally Products LLC,
//! freallyproducts.com). Releases up to 1.0.0 shipped as `com.freally.filemanager`.
//!
//! # What the identifier names on disk, and what it does not
//!
//! Tauri and the webview keep folders named after the identifier:
//! - the OS's config, data, local-data and cache folders;
//! - on macOS, also `~/Library/{Logs,WebKit,HTTPStorages}`.
//!
//! The webview's profile is among them. Its localStorage holds the UI's own
//! preferences (sort mode, collision policy, reserve bytes, activity toggle);
//! an upgraded install that started a fresh profile would quietly reset them.
//! [`migrate_identifier_folders`] moves each old folder to its new name, once,
//! before the Tauri app is built. That has to be before the build, because
//! Tauri creates the config windows (and so their webview profile) before the
//! setup hook runs.
//!
//! ⚠ **The person's own data is not here, and does not move.** History,
//! journal, chunks, scans, audit, plugins and crash reports live under
//! `directories::ProjectDirs` for ("com", "Freally", …), and settings, profiles
//! and thumbnails under ("dev", "freally", …), and neither path involves this
//! identifier. Rust code never calls Tauri's `app_*_dir`.
//!
//! Portable installs are unaffected either way: this only ever moves a folder
//! named exactly after the old identifier, in the OS's own folders.

use std::path::{Path, PathBuf};

/// The identifier this build ships under: `tauri.conf.json`'s `identifier`,
/// pinned equal by `the_identifier_is_the_companys_and_tauri_conf_agrees`.
///
/// Owner, 2026-10-02: "move all of them to com.freallyproducts".
pub const IDENTIFIER: &str = "com.freallyproducts.file-manager";

/// The identifier every release up to 1.0.0 shipped under.
pub const OLD_IDENTIFIER: &str = "com.freally.filemanager";

/// Every folder the identifier names a child of, on this OS.
fn roots() -> Vec<PathBuf> {
    let Some(base) = directories::BaseDirs::new() else {
        return Vec::new();
    };
    let mut roots: Vec<PathBuf> = vec![
        base.config_dir().to_path_buf(),
        base.data_dir().to_path_buf(),
        base.data_local_dir().to_path_buf(),
        base.cache_dir().to_path_buf(),
    ];
    if cfg!(target_os = "macos") {
        let library = base.home_dir().join("Library");
        for sub in ["Logs", "WebKit", "HTTPStorages"] {
            roots.push(library.join(sub));
        }
    }
    // Several of these are one folder on some systems (data and local data on
    // Linux; data and config on macOS). Each is moved from once.
    roots.sort();
    roots.dedup();
    roots
}

/// Move each folder the previous identifier left to the new identifier's name,
/// once, before the Tauri app is built.
///
/// Best-effort: a folder that can't be moved (a file in it held open, say by an
/// old copy still running) stays where it is, whole, and the app starts that
/// one afresh.
pub fn migrate_identifier_folders() {
    for root in roots() {
        migrate_in(&root);
    }
}

/// What [`migrate_in`] did with one root.
#[derive(Debug, PartialEq, Eq)]
enum Migration {
    /// The old folder now has the new name.
    Moved,
    /// Nothing to move: there is no old folder, or the new one already exists
    /// (the move happened before, or the app has run under the new identifier).
    /// Nothing is overwritten, and the old one is left exactly as it was.
    Nothing,
    /// The OS refused the rename; the old folder is untouched.
    Failed,
}

/// Move `<root>/<OLD_IDENTIFIER>` to `<root>/<IDENTIFIER>`, if the old folder
/// exists and the new one does not. A rename, not a copy: on one volume it is
/// atomic, so the profile is never half here and half there.
fn migrate_in(root: &Path) -> Migration {
    let old = root.join(OLD_IDENTIFIER);
    let new = root.join(IDENTIFIER);
    if !old.is_dir() || new.exists() {
        return Migration::Nothing;
    }
    match std::fs::rename(&old, &new) {
        Ok(()) => Migration::Moved,
        Err(_) => Migration::Failed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh root folder of a test's own.
    fn root(name: &str) -> PathBuf {
        let dir = std::env::temp_dir()
            .join("freally-file-manager-tests")
            .join(format!("identity-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// ⛔ Owner, 2026-10-02: the identifier is the company's domain reversed,
    /// and the constant the migration moves TO is the one Tauri actually uses.
    #[test]
    fn the_identifier_is_the_companys_and_tauri_conf_agrees() {
        assert_eq!(IDENTIFIER, "com.freallyproducts.file-manager");
        let conf: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).expect("tauri.conf.json");
        assert_eq!(conf["identifier"], IDENTIFIER);
        assert_ne!(OLD_IDENTIFIER, IDENTIFIER);
    }

    /// A webview profile moves whole, localStorage and all.
    #[test]
    fn an_old_profile_moves_to_the_new_name_with_its_local_storage() {
        let root = root("moves");
        let storage = root.join(OLD_IDENTIFIER).join("EBWebView").join("Default").join("Local Storage");
        std::fs::create_dir_all(&storage).unwrap();
        std::fs::write(storage.join("leveldb.log"), "freally.sortMode").unwrap();

        assert_eq!(migrate_in(&root), Migration::Moved);
        assert!(!root.join(OLD_IDENTIFIER).exists(), "the old folder is gone");
        let moved = root
            .join(IDENTIFIER)
            .join("EBWebView")
            .join("Default")
            .join("Local Storage")
            .join("leveldb.log");
        assert_eq!(std::fs::read_to_string(moved).unwrap(), "freally.sortMode");

        // Once: a second launch finds nothing to do.
        assert_eq!(migrate_in(&root), Migration::Nothing);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A new folder that already exists is never overwritten, and the old one
    /// is left exactly as it was.
    #[test]
    fn an_existing_new_folder_is_never_overwritten() {
        let root = root("both");
        std::fs::create_dir_all(root.join(OLD_IDENTIFIER)).unwrap();
        std::fs::write(root.join(OLD_IDENTIFIER).join("old.txt"), "old").unwrap();
        std::fs::create_dir_all(root.join(IDENTIFIER)).unwrap();
        std::fs::write(root.join(IDENTIFIER).join("new.txt"), "new").unwrap();

        assert_eq!(migrate_in(&root), Migration::Nothing);
        assert_eq!(
            std::fs::read_to_string(root.join(IDENTIFIER).join("new.txt")).unwrap(),
            "new"
        );
        assert!(!root.join(IDENTIFIER).join("old.txt").exists());
        assert!(root.join(OLD_IDENTIFIER).join("old.txt").is_file());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn nothing_to_move_is_nothing_done() {
        let root = root("nothing");
        assert_eq!(migrate_in(&root), Migration::Nothing, "a fresh install");
        assert!(!root.join(IDENTIFIER).exists(), "and no folder made");

        // A FILE under the old name is not a folder this app ever made.
        std::fs::write(root.join(OLD_IDENTIFIER), "not a folder").unwrap();
        assert_eq!(migrate_in(&root), Migration::Nothing);
        assert!(root.join(OLD_IDENTIFIER).is_file());
        assert_eq!(migrate_in(&root.join("no such root")), Migration::Nothing);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Every root is listed once, and on macOS the Library folders the webview
    /// uses are among them.
    #[test]
    fn the_roots_are_unique_and_cover_the_webviews_folders() {
        let roots = roots();
        let mut unique = roots.clone();
        unique.dedup();
        assert_eq!(roots, unique);
        if cfg!(target_os = "macos") {
            assert!(roots.iter().any(|r| r.ends_with("Library/WebKit")));
            assert!(roots.iter().any(|r| r.ends_with("Library/HTTPStorages")));
        }
    }
}
