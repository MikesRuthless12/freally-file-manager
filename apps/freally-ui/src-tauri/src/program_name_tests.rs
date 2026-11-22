//! Roadmap 17.5s — the program's own name, held in every place it is written.
//!
//! The app shipped as `freally-ui.exe` until 1.1.0, the name Freally
//! Sourcerer also ships: Tauri's installer ends a running app by its
//! program's name, so installing either app closed the other's windows. It
//! is `freally-file-manager.exe` now (the owner, 2026-11-18: "Rename it"),
//! and the name lives in more places than the bundle: the Explorer
//! handler finds the program beside its DLL by name, the installers'
//! hooks run it by name, the Windows 11 menu's package names it. One that
//! drifted from `tauri.conf.json`'s `mainBinaryName` would leave Explorer
//! starting nothing.

use std::path::Path;

fn read(rel: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// `mainBinaryName` from `tauri.conf.json`, with `.exe`.
fn program() -> String {
    let conf: serde_json::Value = serde_json::from_str(&read("tauri.conf.json")).unwrap();
    let name = conf["mainBinaryName"]
        .as_str()
        .expect("tauri.conf.json names the program");
    format!("{name}.exe")
}

#[test]
fn the_program_is_not_sourcerers() {
    assert_eq!(program(), "freally-file-manager.exe");
    let cargo = read("Cargo.toml");
    assert!(cargo.contains("default-run = \"freally-file-manager\""));
    assert!(
        cargo.contains("[[bin]]\nname = \"freally-file-manager\"")
            || cargo.contains("[[bin]]\r\nname = \"freally-file-manager\"")
    );
}

/// The handler is Windows' (the crate is a Windows-only dependency).
#[cfg(windows)]
#[test]
fn the_explorer_handler_starts_this_program() {
    assert_eq!(freally_shellext::consts::HOST_EXE, program());
}

#[test]
fn the_installers_run_this_program_and_remove_the_old_one_by_path() {
    let nsis = read("windows/installer-hooks.nsh");
    let exe = program();
    assert!(nsis.contains(&format!("\"$INSTDIR\\{exe}\" --register-shell")));
    assert!(nsis.contains(&format!("\"$INSTDIR\\{exe}\" --unregister-shell")));
    // An update from 1.0.x: the old program stopped only where it runs from
    // this install folder (never by name alone: Sourcerer's is the same
    // name), then removed.
    assert!(nsis.contains("!insertmacro FREALLY_REMOVE_OLD_PROGRAM"));
    assert!(nsis.contains("$$_.Path -eq '$INSTDIR\\freally-ui.exe'"));
    assert!(nsis.contains("Delete \"$INSTDIR\\freally-ui.exe\""));
    assert!(!nsis.contains("taskkill"), "never by image name");

    let wix = read("windows/shell-entries.wxs");
    assert!(wix.contains(&format!("[INSTALLDIR]{exe}&quot; --register-shell")));
    assert!(wix.contains(&format!("[INSTALLDIR]{exe}&quot; --unregister-shell")));
    assert!(!wix.contains("freally-ui.exe"));

    let package = read("windows/shell-package/AppxManifest.xml");
    assert!(package.contains(&format!("Executable=\"{exe}\"")));
}
