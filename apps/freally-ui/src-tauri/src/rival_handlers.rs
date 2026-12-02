//! Other copy handlers: TeraCopy and the like.
//!
//! An app that takes over Explorer's copies puts its own hook inside
//! Explorer, as Freally does. Two cannot both answer a paste: whichever
//! sits earlier wins, and TeraCopy's sits earlier than ours (found
//! 2026-11-17: with Freally the default, Ctrl+V brought up TeraCopy's own
//! question). So when Freally is made the default, the app finds them and
//! asks once to remove them (owner, 2026-11-17: "if my copy handler is used
//! as the default then it needs to override teracopy's or any other copy
//! app's copying process"; "get rid of Teracopy's hook handler and use
//! ours").
//!
//! What is removed is the other app's registration as a copy takeover: its
//! entries in Explorer's handler lists, which its own "default copy
//! handler" option writes. Its files, its class and its menus are left as
//! they are, so the app still runs, and turning its option on again
//! registers it again (owner: "they can reset it themselves with the other
//! app"). Freally offers no way back of its own. Entries written for every
//! account (under HKLM) are removed by a second, elevated run of the app
//! (`--remove-copy-handlers`), so Windows asks for permission once.
//! Explorer is restarted after, since it holds the hooks it loaded.
#![allow(unsafe_code)]

use serde::Serialize;

/// One copy handler of another app, found in Explorer's lists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Rival {
    /// The app, as people know it (`TeraCopy`).
    pub name: String,
    /// Its class id, braces included.
    pub clsid: String,
    /// The DLL Explorer loads for it.
    pub dll: String,
    /// Registered for every account: removing it asks Windows' permission.
    pub machine_wide: bool,
}

/// The copy takeovers known by name: a piece of the handler's key name or
/// DLL path, and the app's name. Plain right-drag menus (7-Zip, WinRAR)
/// are never on it: only apps that replace Explorer's copying.
const KNOWN: [(&str, &str); 9] = [
    ("teracopy", "TeraCopy"),
    ("ultracopier", "Ultracopier"),
    ("catchcopy", "Ultracopier"),
    ("supercopier", "SuperCopier"),
    ("extremecopy", "ExtremeCopy"),
    ("killcopy", "KillCopy"),
    ("copyhandler", "Copy Handler"),
    ("chext.dll", "Copy Handler"),
    ("fastcopy", "FastCopy"),
];

/// Freally's own classes (never a rival).
const OURS: &str = "{a7d2c0";

/// The app a handler belongs to, if it is a known copy takeover. Pure.
pub fn known_name(key_name: &str, dll: &str) -> Option<&'static str> {
    let key = key_name.to_lowercase();
    let dll = dll.to_lowercase();
    if key.starts_with(OURS) || dll.contains("freally_shellext") {
        return None;
    }
    KNOWN
        .iter()
        .find(|(needle, _)| key.contains(needle) || dll.contains(needle))
        .map(|(_, name)| *name)
}

/// The file kinds whose handler lists Explorer reads on a drop or paste.
pub const HOSTS: [&str; 5] = ["*", "Directory", "Folder", "Drive", "AllFilesystemObjects"];
/// The handler lists a copy takeover registers in.
pub const LISTS: [&str; 2] = ["DragDropHandlers", "CopyHookHandlers"];

/// The flag of the elevated run that removes machine-wide entries.
pub const REMOVE_FLAG: &str = "--remove-copy-handlers";

/// Every other app's copy takeover registered for Explorer. Empty off
/// Windows.
pub fn find() -> Vec<Rival> {
    #[cfg(windows)]
    {
        windows_impl::find()
            .into_iter()
            .map(|(rival, _)| rival)
            .collect()
    }
    #[cfg(not(windows))]
    Vec::new()
}

/// Remove the given takeovers' registrations (asking Windows' permission
/// for machine-wide ones), then restart Explorer so the hooks it already
/// loaded are gone. `Err` says what is still registered.
pub fn remove(clsids: &[String]) -> Result<(), String> {
    #[cfg(windows)]
    {
        windows_impl::remove(clsids, false)?;
        if windows_impl::any_machine_wide(clsids) {
            windows_impl::run_elevated(clsids)?;
        }
        windows_impl::restart_explorer();
        let left: Vec<String> = find()
            .into_iter()
            .filter(|r| clsids.iter().any(|c| c.eq_ignore_ascii_case(&r.clsid)))
            .map(|r| r.name)
            .collect();
        if left.is_empty() {
            Ok(())
        } else {
            Err(format!("still registered: {}", left.join(", ")))
        }
    }
    #[cfg(not(windows))]
    {
        let _ = clsids;
        Ok(())
    }
}

/// `--remove-copy-handlers {clsid}…`, run elevated: remove the
/// machine-wide entries of those takeovers. Only known takeovers are
/// touched, whatever the arguments say. Exit code 0 when done.
pub fn run_remove_elevated(clsids: &[String]) -> i32 {
    #[cfg(windows)]
    {
        match windows_impl::remove(clsids, true) {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("[copy-handlers] {e}");
                1
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = clsids;
        0
    }
}

/// Other apps' copy takeovers registered for Explorer (TeraCopy…).
#[tauri::command]
pub async fn copy_rivals_list() -> Vec<Rival> {
    tauri::async_runtime::spawn_blocking(find)
        .await
        .unwrap_or_default()
}

/// Remove the chosen takeovers (Windows asks permission for machine-wide
/// ones) and restart Explorer. Only while Freally is the default copy
/// handler: the question is asked when it is made so.
#[tauri::command]
pub async fn copy_rivals_remove(
    state: tauri::State<'_, crate::state::AppState>,
    clsids: Vec<String>,
) -> Result<(), String> {
    if state.settings_snapshot().shell.paste_engine != freally_settings::PasteEngine::Freally {
        return Err("Freally File Manager is not the default copy handler".to_string());
    }
    tauri::async_runtime::spawn_blocking(move || remove(&clsids))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(windows)]
mod windows_impl {
    use super::{HOSTS, LISTS, REMOVE_FLAG, Rival, known_name};
    use freally_shellext::registry::{delete_tree, read_sz};
    use windows::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, RegCloseKey, RegEnumKeyExW,
        RegOpenKeyExW,
    };
    use windows::core::{HSTRING, PWSTR};

    /// The subkey names under `path`.
    fn subkeys(hive: HKEY, path: &str) -> Vec<String> {
        let mut key = HKEY::default();
        // SAFETY: a read-only open of a key; closed below.
        if unsafe { RegOpenKeyExW(hive, &HSTRING::from(path), Some(0), KEY_READ, &mut key) }
            .is_err()
        {
            return Vec::new();
        }
        let mut out = Vec::new();
        for index in 0.. {
            let mut name = [0u16; 256];
            let mut len = name.len() as u32;
            // SAFETY: the buffer is ours and its length is passed.
            let rc = unsafe {
                RegEnumKeyExW(
                    key,
                    index,
                    Some(PWSTR(name.as_mut_ptr())),
                    &mut len,
                    None,
                    None,
                    None,
                    None,
                )
            };
            if rc.is_err() {
                break;
            }
            out.push(String::from_utf16_lossy(
                name.get(..len as usize).unwrap_or_default(),
            ));
        }
        // SAFETY: the key opened above.
        let _ = unsafe { RegCloseKey(key) };
        out
    }

    /// The DLL a class loads (the account's entry first, as Explorer reads).
    fn class_dll(clsid: &str, machine: bool) -> String {
        class_keys(clsid, machine)
            .iter()
            .find_map(|k| read_sz(k, "").filter(|d| !d.is_empty()))
            .unwrap_or_default()
    }

    /// Where a class's DLL is read, in order. For an entry for every
    /// account (`machine`), only the machine's class: the account's is the
    /// user's to write, and a class planted there must not decide what
    /// the elevated removal deletes for everyone (Gemini's review, S-13).
    fn class_keys(clsid: &str, machine: bool) -> Vec<String> {
        let machine_key = format!(r"HKLM\Software\Classes\CLSID\{clsid}\InprocServer32");
        if machine {
            vec![machine_key]
        } else {
            vec![
                format!(r"HKCU\Software\Classes\CLSID\{clsid}\InprocServer32"),
                machine_key,
            ]
        }
    }

    /// Each takeover found, with every handler-list entry naming it
    /// (`HKLM\…\shellex\DragDropHandlers\TeraCopy`).
    pub fn find() -> Vec<(Rival, Vec<String>)> {
        let mut found: Vec<(Rival, Vec<String>)> = Vec::new();
        for (hive, prefix) in [(HKEY_LOCAL_MACHINE, "HKLM"), (HKEY_CURRENT_USER, "HKCU")] {
            for host in HOSTS {
                for list in LISTS {
                    let path = format!(r"Software\Classes\{host}\shellex\{list}");
                    for name in subkeys(hive, &path) {
                        let entry = format!(r"{prefix}\{path}\{name}");
                        let value = read_sz(&entry, "").unwrap_or_default();
                        let clsid = if value.starts_with('{') {
                            value
                        } else {
                            name.clone()
                        };
                        // A class id and nothing else goes into a key path.
                        if !is_clsid(&clsid) {
                            continue;
                        }
                        if let Some((rival, entries)) = found
                            .iter_mut()
                            .find(|(r, _)| r.clsid.eq_ignore_ascii_case(&clsid))
                        {
                            rival.machine_wide |= prefix == "HKLM";
                            entries.push(entry);
                            continue;
                        }
                        let dll = class_dll(&clsid, prefix == "HKLM");
                        let Some(app) = known_name(&name, &dll) else {
                            continue;
                        };
                        let rival = Rival {
                            name: app.to_string(),
                            clsid,
                            dll,
                            machine_wide: prefix == "HKLM",
                        };
                        found.push((rival, vec![entry]));
                    }
                }
            }
        }
        found
    }

    pub fn any_machine_wide(clsids: &[String]) -> bool {
        find()
            .iter()
            .any(|(r, _)| r.machine_wide && clsids.iter().any(|c| c.eq_ignore_ascii_case(&r.clsid)))
    }

    /// Delete the entries of the named takeovers: the account's own, or
    /// (`machine`) the ones for every account.
    pub fn remove(clsids: &[String], machine: bool) -> Result<(), String> {
        let prefix = if machine { r"HKLM\" } else { r"HKCU\" };
        for (rival, entries) in find() {
            if !clsids.iter().any(|c| c.eq_ignore_ascii_case(&rival.clsid)) {
                continue;
            }
            for entry in entries.iter().filter(|e| e.starts_with(prefix)) {
                delete_tree(entry).map_err(|e| format!("{entry}: {}", e.message()))?;
            }
        }
        Ok(())
    }

    /// This app again, elevated (Windows asks), to remove the
    /// machine-wide entries; waits for it.
    pub fn run_elevated(clsids: &[String]) -> Result<(), String> {
        let args: Vec<String> = std::iter::once(REMOVE_FLAG.to_string())
            .chain(clsids.iter().filter(|c| is_clsid(c)).cloned())
            .collect();
        crate::runas::run_self_elevated(&args)
            .map_err(|e| format!("the entries for every account could not be removed: {e}"))
    }

    /// `{8-4-4-4-12}` hex, nothing else (the elevated run's arguments).
    fn is_clsid(s: &str) -> bool {
        let inner = s.strip_prefix('{').and_then(|r| r.strip_suffix('}'));
        inner.is_some_and(|i| {
            i.len() == 36
                && i.char_indices().all(|(n, c)| {
                    if [8, 13, 18, 23].contains(&n) {
                        c == '-'
                    } else {
                        c.is_ascii_hexdigit()
                    }
                })
        })
    }

    /// Restart Explorer (Restart Manager: it is shut down and started
    /// again, as an installer does), so the hooks it holds are let go.
    pub fn restart_explorer() {
        use windows::Win32::Foundation::{CloseHandle, FILETIME};
        use windows::Win32::System::RestartManager::{
            CCH_RM_SESSION_KEY, RM_UNIQUE_PROCESS, RmEndSession, RmForceShutdown,
            RmRegisterResources, RmRestart, RmShutdown, RmStartSession,
        };
        use windows::Win32::System::Threading::{
            GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
        };
        use windows::Win32::UI::WindowsAndMessaging::{GetShellWindow, GetWindowThreadProcessId};

        let mut pid = 0u32;
        // SAFETY: plain queries of the shell's own window.
        unsafe {
            GetWindowThreadProcessId(GetShellWindow(), Some(&mut pid));
        }
        if pid == 0 {
            return;
        }
        let (mut created, mut exited, mut kernel, mut user) = (
            FILETIME::default(),
            FILETIME::default(),
            FILETIME::default(),
            FILETIME::default(),
        );
        // SAFETY: a query-only handle, closed right after.
        unsafe {
            let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
                return;
            };
            let _ = GetProcessTimes(handle, &mut created, &mut exited, &mut kernel, &mut user);
            let _ = CloseHandle(handle);
        }
        let process = RM_UNIQUE_PROCESS {
            dwProcessId: pid,
            ProcessStartTime: created,
        };
        let mut session = 0u32;
        let mut key = [0u16; CCH_RM_SESSION_KEY as usize + 1];
        // SAFETY: a Restart Manager session of our own, ended below.
        unsafe {
            if RmStartSession(&mut session, None, PWSTR(key.as_mut_ptr())).is_err() {
                return;
            }
            if RmRegisterResources(session, None, Some(&[process]), None).is_ok()
                && RmShutdown(session, RmForceShutdown.0 as u32, None).is_ok()
            {
                let _ = RmRestart(session, None, None);
            }
            let _ = RmEndSession(session);
        }
    }

    #[cfg(test)]
    mod tests {
        #[test]
        fn only_a_class_id_reaches_the_elevated_run() {
            assert!(super::is_clsid("{C2175ABC-D15D-4828-AA36-10C662E32999}"));
            assert!(!super::is_clsid(
                "{C2175ABC-D15D-4828-AA36-10C662E32999} --x"
            ));
            assert!(!super::is_clsid("C2175ABC-D15D-4828-AA36-10C662E32999"));
            assert!(!super::is_clsid("{..\\..\\HKLM}"));
        }

        /// S-13 (Gemini, 2026-12-01): the account's classes are the user's
        /// to write. A machine-wide entry's class read there first let a
        /// planted class make the elevated removal delete any handler for
        /// every account.
        #[test]
        fn a_machine_wide_entry_is_identified_by_the_machine_class_only() {
            let id = "{C2175ABC-D15D-4828-AA36-10C662E32999}";
            let keys = super::class_keys(id, true);
            assert!(keys.iter().all(|k| k.starts_with(r"HKLM\")), "{keys:?}");
            assert!(super::class_keys(id, false)[0].starts_with(r"HKCU\"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::known_name;

    #[test]
    fn teracopy_and_the_other_copy_takeovers_are_known() {
        assert_eq!(
            known_name("TeraCopy", r"C:\Program Files\TeraCopy\TeraCopy.dll"),
            Some("TeraCopy")
        );
        assert_eq!(
            known_name(
                "{C2175ABC-D15D-4828-AA36-10C662E32999}",
                r"C:\x\TeraCopy.dll"
            ),
            Some("TeraCopy")
        );
        assert_eq!(
            known_name("catchcopy", r"C:\Program Files\Ultracopier\catchcopy64.dll"),
            Some("Ultracopier")
        );
        assert_eq!(known_name("SuperCopier", ""), Some("SuperCopier"));
    }

    #[test]
    fn plain_right_drag_menus_and_freally_itself_are_left_alone() {
        assert_eq!(
            known_name("7-Zip", r"C:\Program Files\7-Zip\7-zip.dll"),
            None
        );
        assert_eq!(
            known_name("WinRAR", r"C:\Program Files\WinRAR\rarext.dll"),
            None
        );
        assert_eq!(
            known_name("{A7D2C004-C097-4C96-8F7A-5C970C097004}", ""),
            None
        );
        assert_eq!(
            known_name("Freally.Drop", r"C:\x\freally_shellext.dll"),
            None
        );
    }
}

#[cfg(all(test, windows))]
mod machine_tests {
    /// Reads this machine's real lists (nothing is written): never lists
    /// Freally, and names each rival's DLL.
    #[test]
    fn the_lists_are_read_and_freally_is_never_a_rival() {
        let found = super::find();
        for rival in &found {
            eprintln!(
                "found: {} {} {} machine-wide={}",
                rival.name, rival.clsid, rival.dll, rival.machine_wide
            );
            assert!(!rival.clsid.to_lowercase().starts_with(super::OURS));
        }
    }
}
