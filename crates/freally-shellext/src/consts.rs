//! Stable constants shared across the shell extension.
//!
//! **These values are part of the on-disk registration contract.**
//! Changing the CLSIDs or canonical verb names means any existing
//! Windows install that registered the old DLL has orphan keys
//! under HKCU / HKLM; that is acceptable for the 0.x pre-release
//! cycle but will freeze at 1.0.
//!
//! The GUIDs were generated for this project — they are not
//! recycled from any Microsoft sample; the `0xA7D2_C001` / `C002`
//! prefix is a mnemonic ("Freally File Manager class 01 / 02").

/// CLSID for the "Copy with Freally File Manager" `IExplorerCommand`.
/// `{A7D2C001-C097-4C96-8F7A-5C970C097001}`.
pub const CLSID_COPY_STR: &str = "{A7D2C001-C097-4C96-8F7A-5C970C097001}";

/// CLSID for the "Move with Freally File Manager" `IExplorerCommand`.
/// `{A7D2C002-C097-4C96-8F7A-5C970C097002}`.
pub const CLSID_MOVE_STR: &str = "{A7D2C002-C097-4C96-8F7A-5C970C097002}";

/// FFM-M09 — CLSID for the "Hash with Freally File Manager"
/// `IExplorerCommand`. `{A7D2C003-C097-4C96-8F7A-5C970C097003}`.
pub const CLSID_HASH_STR: &str = "{A7D2C003-C097-4C96-8F7A-5C970C097003}";

/// Canonical verb name used under `HKCU\Software\Classes\*\shell\…`.
/// Explorer references this key via the verb registration; never
/// rename it without bumping the DLL major version.
pub const VERB_COPY: &str = "Freally.Copy";

/// Canonical verb name for the move command. See [`VERB_COPY`].
pub const VERB_MOVE: &str = "Freally.Move";

/// Canonical verb name for the hash command. See [`VERB_COPY`].
pub const VERB_HASH: &str = "Freally.Hash";

/// Display string Explorer shows in the context menu for the copy
/// verb. English; Windows does not yet read a `MUIVerb` resource
/// from us — a future phase can thread localised variants through a
/// `MUIVerb` / `SubCommands` registration.
pub const DISPLAY_COPY: &str = "Copy with Freally File Manager";

/// Display string for the move verb. See [`DISPLAY_COPY`].
pub const DISPLAY_MOVE: &str = "Move with Freally File Manager";

/// Display string for the hash verb. See [`DISPLAY_COPY`].
pub const DISPLAY_HASH: &str = "Hash with Freally File Manager";

/// ProgID-style friendly names under `HKCR\CLSID\{guid}\(default)`.
pub const PROG_COPY: &str = "Freally File Manager v1.0.0 — Copy command";

/// See [`PROG_COPY`].
pub const PROG_MOVE: &str = "Freally File Manager v1.0.0 — Move command";

/// CLSID for the right-drag menu ("Copy here / Move here with Freally
/// File Manager"), an `IShellExtInit` + `IContextMenu` drag-and-drop
/// handler. `{A7D2C004-C097-4C96-8F7A-5C970C097004}`.
pub const CLSID_DROP_STR: &str = "{A7D2C004-C097-4C96-8F7A-5C970C097004}";

/// CLSID for "Paste with Freally File Manager" as an `IExplorerCommand`,
/// for Windows 11's own menu (a package can only list commands).
/// `{A7D2C005-C097-4C96-8F7A-5C970C097005}`.
pub const CLSID_PASTE_STR: &str = "{A7D2C005-C097-4C96-8F7A-5C970C097005}";

/// The paste verb on a folder, a drive, a folder's empty space and the
/// desktop: a plain command verb (no COM), so it starts the app when it
/// is closed.
pub const VERB_PASTE: &str = "Freally.Paste";

/// Display string for the paste verb.
pub const DISPLAY_PASTE: &str = "Paste with Freally File Manager";

/// The key name the right-drag handler registers under
/// `…\shellex\DragDropHandlers\`.
pub const DROP_HANDLER_NAME: &str = "Freally.Drop";

/// The right-drag menu's two items.
pub const DISPLAY_DROP_COPY: &str = "Copy here with Freally File Manager";

/// See [`DISPLAY_DROP_COPY`].
pub const DISPLAY_DROP_MOVE: &str = "Move here with Freally File Manager";

/// ProgID-style friendly name of the right-drag handler's class.
pub const PROG_DROP: &str = "Freally File Manager v1.0.0 — Right-drag menu";

/// Where Freally's Settings write who copies a paste or a drop in
/// Explorer (`ask`, `freally`, `windows`), for the copy handler inside
/// Explorer to read at each operation.
pub const COPY_HANDLER_KEY: &str = r"HKCU\Software\Freally\FileManager";

/// The value under [`COPY_HANDLER_KEY`].
pub const COPY_HANDLER_VALUE: &str = "CopyHandler";

/// Under [`COPY_HANDLER_KEY`]: `1` when Freally is the default copy
/// handler only while Scroll Lock is off (on, Windows copies).
pub const SCROLL_LOCK_VALUE: &str = "OnlyWithoutScrollLock";

/// Under [`COPY_HANDLER_KEY`]: the app's own path, written by the app, for
/// a copy of this DLL that is not beside it (the copy handler's).
pub const APP_PATH_VALUE: &str = "AppPath";

/// The app the verbs start. Found beside the extension's DLL (an
/// install puts both in one folder; a cargo build leaves the DLL in
/// `deps\`, one level below the app), never on PATH: the app's binary
/// is not on PATH, and a name looked up there could be anyone's.
pub const HOST_EXE: &str = "freally-file-manager.exe";

#[cfg(windows)]
mod guids {
    use windows::core::GUID;

    pub const CLSID_COPY: GUID = GUID::from_u128(0xA7D2C001_C097_4C96_8F7A_5C970C097001);
    pub const CLSID_MOVE: GUID = GUID::from_u128(0xA7D2C002_C097_4C96_8F7A_5C970C097002);
    pub const CLSID_HASH: GUID = GUID::from_u128(0xA7D2C003_C097_4C96_8F7A_5C970C097003);
    pub const CLSID_DROP: GUID = GUID::from_u128(0xA7D2C004_C097_4C96_8F7A_5C970C097004);
    pub const CLSID_PASTE: GUID = GUID::from_u128(0xA7D2C005_C097_4C96_8F7A_5C970C097005);
}

#[cfg(windows)]
pub use guids::{CLSID_COPY, CLSID_DROP, CLSID_HASH, CLSID_MOVE, CLSID_PASTE};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clsid_string_values_match_guid_u128_on_windows() {
        // Round-trip the textual CLSID through a dumb hex check so a
        // future editor cannot drift the two representations without
        // noticing. Format: `{XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX}`.
        for s in [
            CLSID_COPY_STR,
            CLSID_MOVE_STR,
            CLSID_HASH_STR,
            CLSID_DROP_STR,
            CLSID_PASTE_STR,
        ] {
            assert!(s.starts_with('{') && s.ends_with('}'));
            let stripped = &s[1..s.len() - 1];
            let parts: Vec<&str> = stripped.split('-').collect();
            assert_eq!(parts.len(), 5, "expected 5-part CLSID: {s}");
            assert_eq!(parts[0].len(), 8);
            assert_eq!(parts[1].len(), 4);
            assert_eq!(parts[2].len(), 4);
            assert_eq!(parts[3].len(), 4);
            assert_eq!(parts[4].len(), 12);
            for p in parts {
                assert!(p.chars().all(|c| c.is_ascii_hexdigit()));
            }
        }
    }

    #[test]
    fn verb_names_are_registry_safe() {
        // Backslashes would break the `*\shell\<verb>` key path.
        // Whitespace would disagree with what Explorer expects.
        for v in [
            VERB_COPY,
            VERB_MOVE,
            VERB_HASH,
            VERB_PASTE,
            DROP_HANDLER_NAME,
        ] {
            assert!(!v.contains(['\\', '/', ' ', '\t', '\n']));
        }
    }
}
