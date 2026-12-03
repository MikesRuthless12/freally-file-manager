//! The default copy handler's way into Explorer, from the app's side.
//!
//! The handler lives in `freally_shellext.dll` (`interceptor.rs`): once
//! that DLL is loaded into an `explorer.exe`, Explorer's Ctrl+V, its
//! menu's Paste and a drag between folders are handed to Freally. Explorer
//! loads the DLL by itself only when it builds one of our menus; this
//! loads it before the first paste: a message hook on one window thread of
//! each Explorer process makes Windows load the DLL there, the DLL puts
//! the handler in and pins itself, and the hook is taken off again.
//!
//! It runs while the copy handler is Freally or ask (Settings → Shell,
//! asked at the first start), checks every half second for an Explorer
//! that has none yet (a restarted Explorer, a folder window in its own
//! process), and never touches anything for a portable copy. Which copy
//! handler is chosen is written where the DLL reads it, at each paste.
#![allow(unsafe_code)]

use freally_settings::PasteEngine;

/// Write who copies Explorer's pastes and drops where the handler inside
/// Explorer reads it (`HKCU\Software\Freally\FileManager\CopyHandler`).
pub fn write_engine(engine: PasteEngine, only_without_scroll_lock: bool) {
    #[cfg(windows)]
    {
        if !freally_settings::portable::allows_os_integration() {
            return;
        }
        use freally_shellext::consts::{
            APP_PATH_VALUE, COPY_HANDLER_KEY, COPY_HANDLER_VALUE, SCROLL_LOCK_VALUE,
        };
        use freally_shellext::registry::write_value;
        if let Err(e) = write_value(COPY_HANDLER_KEY, COPY_HANDLER_VALUE, engine.as_str()) {
            eprintln!("[copy-handler] could not write the choice: {}", e.message());
        }
        let _ = write_value(
            COPY_HANDLER_KEY,
            SCROLL_LOCK_VALUE,
            if only_without_scroll_lock { "1" } else { "0" },
        );
        // Where the app is, for the handler's own copy of the DLL: the
        // installed app whenever one is installed (`registered_exe`).
        let Some(exe) = registered_exe() else {
            return;
        };
        let _ = write_value(COPY_HANDLER_KEY, APP_PATH_VALUE, &exe.to_string_lossy());
        // With the app closed: the small loader (no window) that starts
        // with Windows and keeps the handler in every Explorer, started at
        // once too. Gone when the copy handler is Windows.
        if engine == PasteEngine::Windows {
            let _ = freally_platform::hide_console(&mut std::process::Command::new(
                freally_platform::system_tool("reg.exe"),
            ))
            .args(["delete", RUN_KEY, "/v", LOADER_RUN_VALUE, "/f"])
            .output();
        } else {
            let command = format!("\"{}\" --copy-handler", exe.display());
            let _ = write_value(RUN_KEY, LOADER_RUN_VALUE, &command);
            let _ = freally_platform::hide_console(&mut std::process::Command::new(&exe))
                .arg("--copy-handler")
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn();
        }
    }
    // macOS and Linux: the choice lives in the settings file; the small
    // loader (`--copy-handler`) catches Finder's ⌘V or a Linux file
    // manager's Ctrl+V (freally-paste-catch), starts with the session
    // while Freally answers pastes, and is started at once too.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    {
        let _ = only_without_scroll_lock;
        if !freally_settings::portable::allows_os_integration() {
            return;
        }
        let on = engine != PasteEngine::Windows;
        if let Err(e) = unix_loader::set_login_item(on) {
            eprintln!("[copy-handler] login item: {e}");
        }
        if on && let Ok(exe) = std::env::current_exe() {
            // hidden like every program the app starts (a no-op off Windows)
            let _ = freally_platform::hide_console(&mut std::process::Command::new(exe))
                .arg("--copy-handler")
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn();
        }
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    let _ = (engine, only_without_scroll_lock);
}

/// How often the watcher looks for an Explorer without the handler. Half
/// a second (found 2026-11-17: at 5 s, a folder window opened in a new
/// Explorer process and pasted into at once was Windows' own copy); one
/// listing of the windows is cheap.
pub const WATCH_EVERY: std::time::Duration = std::time::Duration::from_millis(500);

/// The Run key and value of the copy handler's loader.
pub const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
pub const LOADER_RUN_VALUE: &str = "FreallyCopyHandler";

/// `freally-file-manager.exe --copy-handler`: the copy handler with the app closed.
/// No window and no tray: while the choice written in the registry is
/// Freally or ask, it loads the handler into every Explorer process (a
/// restarted Explorer too), checking every few seconds; when the choice is
/// Windows, or gone, it ends. One at a time (a named mutex).
pub fn run_resident() {
    #[cfg(windows)]
    {
        if !freally_settings::portable::allows_os_integration() {
            return;
        }
        use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
        use windows_sys::Win32::System::Threading::CreateMutexW;
        let name: Vec<u16> = "Local\\FreallyFileManagerCopyHandler\0"
            .encode_utf16()
            .collect();
        // SAFETY: a named mutex owned by this process for its life.
        let mutex = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
        if mutex.is_null() || unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            return; // one is running already
        }
        use freally_shellext::consts::{COPY_HANDLER_KEY, COPY_HANDLER_VALUE};
        let mut done = std::collections::HashSet::new();
        loop {
            match freally_shellext::registry::read_sz(COPY_HANDLER_KEY, COPY_HANDLER_VALUE)
                .as_deref()
            {
                Some("freally") | Some("ask") => windows_impl::reach_every_explorer(&mut done),
                _ => return,
            }
            std::thread::sleep(WATCH_EVERY);
        }
    }
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    unix_loader::run();
}

/// macOS and Linux: the loader that catches the paste key in Finder or a
/// file manager and hands the paste to the app.
/// One argument of a Desktop Entry `Exec=` line, quoted as the spec reads
/// it: inside double quotes `"`, `` ` ``, `$` and `\` take a backslash, the
/// string-value escapes then double every backslash, and `%` (a field code)
/// is `%%`. A line break would end the entry: refused. The line was written
/// indented with the path as it came, so autostart never found its command
/// (Gemini's review, S-15).
#[cfg(any(target_os = "linux", test))]
fn desktop_exec_arg(arg: &str) -> Result<String, String> {
    if arg.chars().any(char::is_control) {
        return Err("the program path holds a control character".to_string());
    }
    let mut out = String::from('"');
    for c in arg.chars() {
        match c {
            '"' | '`' | '$' => {
                out.push_str(r"\\");
                out.push(c);
            }
            '\\' => out.push_str(r"\\\\"),
            '%' => out.push_str("%%"),
            c => out.push(c),
        }
    }
    out.push('"');
    Ok(out)
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
mod unix_loader {
    use freally_paste_catch::{Catcher, Caught};
    use freally_settings::PasteEngine;

    struct ToTheApp;

    impl Catcher for ToTheApp {
        /// Freally (or its question) answers pastes, and files are on the
        /// clipboard. Read fresh at each key: a change in Settings counts.
        fn wants(&self) -> bool {
            let (settings, _) = crate::load_settings_blocking();
            settings.shell.paste_engine != PasteEngine::Windows
                && crate::clipboard::read_file_paths().is_ok_and(|p| !p.is_empty())
        }

        fn caught(&self, paste: Caught) {
            let Ok(exe) = std::env::current_exe() else {
                return;
            };
            let Ok((paths, cut)) = crate::clipboard::read_paste() else {
                return;
            };
            if paths.is_empty() {
                return;
            }
            let verb = if paste.is_move || cut { "move" } else { "copy" };
            let mut cmd = std::process::Command::new(exe);
            freally_platform::hide_console(&mut cmd);
            match paste.destination {
                // Where the paste was going: the app copies, or asks who.
                Some(dest) => cmd
                    .arg("--handoff")
                    .arg(verb)
                    .arg("--destination")
                    .arg(dest)
                    .arg("--")
                    .args(&paths),
                // Not known (a file manager that shows no path): the app
                // asks where.
                None => cmd.arg("--enqueue").arg(verb).arg("--").args(&paths),
            };
            let _ = cmd.spawn();
        }
    }

    /// One loader at a time: a socket of its own name; a second one finds
    /// it taken and ends.
    fn first_one() -> Option<std::os::unix::net::UnixListener> {
        let dir = std::env::var_os("XDG_RUNTIME_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        let path = dir.join("freally-copy-handler.sock");
        if std::os::unix::net::UnixStream::connect(&path).is_ok() {
            return None;
        }
        let _ = std::fs::remove_file(&path);
        std::os::unix::net::UnixListener::bind(&path).ok()
    }

    pub fn run() {
        if !freally_settings::portable::allows_os_integration() {
            return;
        }
        let Some(_one) = first_one() else { return };
        if let Err(e) = freally_paste_catch::run(ToTheApp) {
            eprintln!("[copy-handler] {e}");
        }
    }

    /// Start the loader with the session (on) or not (off).
    pub fn set_login_item(on: bool) -> Result<(), String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let home = std::env::var_os("HOME")
            .map(std::path::PathBuf::from)
            .ok_or("no HOME")?;
        #[cfg(target_os = "macos")]
        let (file, body) = (
            home.join("Library/LaunchAgents/com.freally.filemanager.copy-handler.plist"),
            format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?>
                 <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">
                 <plist version=\"1.0\"><dict>                 <key>Label</key><string>com.freally.filemanager.copy-handler</string>                 <key>ProgramArguments</key><array><string>{}</string><string>--copy-handler</string></array>                 <key>RunAtLoad</key><true/>                 </dict></plist>
",
                xml_escape(&exe.to_string_lossy())
            ),
        );
        #[cfg(target_os = "linux")]
        let (file, body) = (
            home.join(".config/autostart/freally-copy-handler.desktop"),
            format!(
                "[Desktop Entry]\nType=Application\nName=Freally File Manager copy handler\nExec={} --copy-handler\nNoDisplay=true\nX-GNOME-Autostart-enabled=true\n",
                super::desktop_exec_arg(&exe.to_string_lossy())?
            ),
        );
        if on {
            if let Some(parent) = file.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            std::fs::write(&file, body).map_err(|e| e.to_string())
        } else {
            match std::fs::remove_file(&file) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
                _ => Ok(()),
            }
        }
    }

    #[cfg(target_os = "macos")]
    fn xml_escape(s: &str) -> String {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    }
}

/// A value loaded once: tried again only while loading fails, then kept.
#[cfg(any(windows, test))]
struct LoadOnce<T>(std::sync::Mutex<Option<T>>);

#[cfg(any(windows, test))]
impl<T: Copy> LoadOnce<T> {
    const fn new() -> Self {
        Self(std::sync::Mutex::new(None))
    }

    fn get(&self, load: impl FnOnce() -> Option<T>) -> Option<T> {
        let mut slot = self.0.lock().unwrap_or_else(|p| p.into_inner());
        if slot.is_none() {
            *slot = load();
        }
        *slot
    }
}

/// Start the watcher (Windows, an installed copy only). `engine` reads the
/// live setting each round.
pub fn start(engine: impl Fn() -> PasteEngine + Send + 'static) {
    #[cfg(windows)]
    {
        if !freally_settings::portable::allows_os_integration() {
            return;
        }
        std::thread::spawn(move || {
            let mut done = std::collections::HashSet::new();
            loop {
                if engine() != PasteEngine::Windows {
                    windows_impl::reach_every_explorer(&mut done);
                }
                std::thread::sleep(WATCH_EVERY);
            }
        });
    }
    #[cfg(not(windows))]
    let _ = engine;
}

#[cfg(windows)]
mod windows_impl {
    use std::collections::HashSet;

    use windows::Win32::Foundation::{HMODULE, HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetClassNameW, GetWindowThreadProcessId, HOOKPROC, PostThreadMessageW,
        SetWindowsHookExW, UnhookWindowsHookEx, WH_GETMESSAGE, WM_NULL,
    };
    use windows::core::BOOL;
    use windows::core::{HSTRING, s};

    /// The window classes of Explorer's own windows: the taskbar, the
    /// desktop, a folder window.
    const EXPLORER_CLASSES: [&str; 3] = ["Shell_TrayWnd", "Progman", "CabinetWClass"];

    /// One window thread of each Explorer process (by process id).
    fn explorer_threads() -> Vec<(u32, u32)> {
        unsafe extern "system" fn each(hwnd: HWND, found: LPARAM) -> BOOL {
            // SAFETY: `found` is the vector passed below, alive for the walk.
            let found = unsafe { &mut *(found.0 as *mut Vec<(u32, u32)>) };
            let mut class = [0u16; 64];
            // SAFETY: the buffer is ours; Windows writes at most its length.
            let len = unsafe { GetClassNameW(hwnd, &mut class) } as usize;
            let name = String::from_utf16_lossy(class.get(..len).unwrap_or_default());
            if EXPLORER_CLASSES.contains(&name.as_str()) {
                let mut pid = 0u32;
                // SAFETY: a plain query of a window Windows just gave us.
                let tid = unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
                if tid != 0 && !found.iter().any(|(p, _)| *p == pid) {
                    found.push((pid, tid));
                }
            }
            BOOL(1)
        }
        let mut found: Vec<(u32, u32)> = Vec::new();
        // SAFETY: the callback only reads windows and writes `found`.
        let _ = unsafe { EnumWindows(Some(each), LPARAM(&mut found as *mut _ as isize)) };
        found
    }

    /// A copy of the DLL for Explorer to hold: Explorer keeps the handler
    /// loaded until it restarts, and must never lock the app's own DLL
    /// (an update could not replace it, a build could not write it). One
    /// copy per DLL build, in the user's app data, named by its size and
    /// time.
    fn handler_copy() -> Option<std::path::PathBuf> {
        let dll = crate::shell_commands::shellext_dll_path_pub()?;
        let meta = std::fs::metadata(&dll).ok()?;
        let stamp = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_secs());
        let dir = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
            .join("Freally")
            .join("FileManager")
            .join("handler");
        let copy = dir.join(format!("freally_shellext-{}-{stamp}.dll", meta.len()));
        if !copy.is_file() {
            std::fs::create_dir_all(&dir).ok()?;
            std::fs::copy(&dll, &copy).ok()?;
        }
        Some(copy)
    }

    /// The handler's DLL and its hook procedure, loaded into this process
    /// once: it was loaded again every round, a LoadLibraryW with no
    /// FreeLibrary and the loader lock taken twice a second, and its copy
    /// looked up on disk each time (Gemini's review, O-8). It stays loaded
    /// for the life of the process, as it always did. Kept as addresses:
    /// the module handle and the procedure are not `Send` as types.
    fn hook() -> Option<(HMODULE, HOOKPROC)> {
        static HOOK: super::LoadOnce<(usize, usize)> = super::LoadOnce::new();
        let (module, proc) = HOOK.get(|| {
            let dll = handler_copy()?;
            // SAFETY: loads our own DLL into this process to name its hook.
            let module = unsafe { LoadLibraryW(&HSTRING::from(dll.as_os_str())) }.ok()?;
            // SAFETY: the export is `FreallyExplorerHook`, a hook procedure.
            let proc = unsafe { GetProcAddress(module, s!("FreallyExplorerHook")) }?;
            Some((module.0 as usize, proc as usize))
        })?;
        // SAFETY: both addresses came from the loads above, of a module
        // never freed; the export is a hook procedure.
        let hook_proc: HOOKPROC = Some(unsafe {
            std::mem::transmute::<usize, unsafe extern "system" fn(i32, WPARAM, LPARAM) -> LRESULT>(
                proc,
            )
        });
        Some((HMODULE(module as *mut core::ffi::c_void), hook_proc))
    }

    /// Load the copy handler into every Explorer process not reached yet.
    pub fn reach_every_explorer(done: &mut HashSet<u32>) {
        let Some((module, hook_proc)) = hook() else {
            return;
        };
        let live = explorer_threads();
        done.retain(|pid| live.iter().any(|(p, _)| p == pid));
        for (pid, tid) in live {
            if done.contains(&pid) {
                continue;
            }
            // SAFETY: a message hook on one Explorer thread: Windows loads
            // the DLL there and calls the procedure on its next message,
            // which the posted WM_NULL provides. Taken off right after;
            // the DLL pins itself once the handler is in.
            unsafe {
                let Ok(hook) =
                    SetWindowsHookExW(WH_GETMESSAGE, hook_proc, Some(module.into()), tid)
                else {
                    continue;
                };
                let _ = PostThreadMessageW(tid, WM_NULL, WPARAM(0), LPARAM(0));
                std::thread::sleep(std::time::Duration::from_millis(400));
                let _ = UnhookWindowsHookEx(hook);
            }
            done.insert(pid);
        }
    }
}

/// The program the copy handler's registration names (its `AppPath` and
/// its loader's Run entry): the installed app whenever one is installed,
/// whichever copy of Freally writes it (owner, 2026-11-21: "when i restart
/// … it goes back to using Windows for copying again": a build folder's
/// copy had taken the registration, a clean of the build folder deleted it,
/// and at the next sign-in nothing was there to start). A copy that is not
/// the installed one names itself only when none is installed, or when the
/// Explorer pass asks for it (`RegisterThisExe` under the handler's key,
/// naming the build it tests; it puts the key back afterwards).
#[cfg(any(windows, test))]
fn registration_target(
    current: std::path::PathBuf,
    installed: Option<std::path::PathBuf>,
    this_one: bool,
) -> std::path::PathBuf {
    match installed {
        Some(installed) if !this_one => installed,
        _ => current,
    }
}

/// [`registration_target`] for this run: the installed app if there is
/// one (where its installer put it: the uninstall entry's folder in either
/// hive, else the installers' own default folders), else this program.
#[cfg(windows)]
fn registered_exe() -> Option<std::path::PathBuf> {
    use std::path::PathBuf;
    const EXE: &str = "freally-file-manager.exe";
    const UNINSTALL: &str =
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Freally File Manager";
    let current = std::env::current_exe().ok()?;
    let from_entry = ["HKCU", "HKLM"].into_iter().filter_map(|hive| {
        freally_shellext::registry::read_sz(&format!(r"{hive}\{UNINSTALL}"), "InstallLocation")
            .map(|dir| PathBuf::from(dir.trim_matches('"')).join(EXE))
    });
    let defaults = ["LOCALAPPDATA", "ProgramFiles"]
        .into_iter()
        .filter_map(std::env::var_os)
        .map(|dir| PathBuf::from(dir).join("Freally File Manager").join(EXE));
    let installed = from_entry.chain(defaults).find(|p| p.is_file());
    let this_one = freally_shellext::registry::read_sz(
        freally_shellext::consts::COPY_HANDLER_KEY,
        "RegisterThisExe",
    )
    .is_some_and(|named| named.eq_ignore_ascii_case(&current.to_string_lossy()));
    Some(registration_target(current, installed, this_one))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// O-8 (Gemini, 2026-12-01): the watcher loaded the handler's DLL again
    /// every half second, a LoadLibraryW with no FreeLibrary and the loader
    /// lock taken twice a second. It's loaded once, and tried again only
    /// while loading fails.
    #[test]
    fn the_hook_is_loaded_once_and_retried_only_while_it_fails() {
        let hook = LoadOnce::new();
        let mut loads = 0;
        assert_eq!(
            hook.get(|| {
                loads += 1;
                None::<u32>
            }),
            None
        );
        assert_eq!(
            hook.get(|| {
                loads += 1;
                Some(7)
            }),
            Some(7)
        );
        assert_eq!(
            hook.get(|| {
                loads += 1;
                Some(8)
            }),
            Some(7)
        );
        assert_eq!(loads, 2);
    }

    /// S-15 (Gemini, 2026-12-01): the autostart entry's `Exec=` line was
    /// written indented, with the path as it came; autostart never found
    /// its command, and a `"`, `$`, `%` or `\` in the path broke it.
    #[test]
    fn an_exec_argument_is_quoted_as_the_desktop_entry_spec_reads_it() {
        assert_eq!(
            desktop_exec_arg("/opt/Freally File Manager/freally").unwrap(),
            r#""/opt/Freally File Manager/freally""#
        );
        assert_eq!(
            desktop_exec_arg(r#"/opt/a"b$c`d\e%f"#).unwrap(),
            r#""/opt/a\\"b\\$c\\`d\\\\e%%f""#
        );
        assert!(desktop_exec_arg("/opt/a\nExec=/bin/sh").is_err());
    }

    #[test]
    fn a_build_folders_copy_names_the_installed_app() {
        let build =
            PathBuf::from(r"C:\src\target\x86_64-pc-windows-msvc\release\freally-file-manager.exe");
        let installed =
            PathBuf::from(r"C:\Program Files\Freally File Manager\freally-file-manager.exe");
        assert_eq!(
            registration_target(build.clone(), Some(installed.clone()), false),
            installed
        );
        assert_eq!(
            registration_target(installed.clone(), Some(installed.clone()), false),
            installed
        );
    }

    #[test]
    fn it_names_itself_with_none_installed_or_when_the_explorer_pass_asks() {
        let build = PathBuf::from(r"C:\src\target\release\freally-file-manager.exe");
        let installed =
            PathBuf::from(r"C:\Program Files\Freally File Manager\freally-file-manager.exe");
        assert_eq!(registration_target(build.clone(), None, false), build);
        assert_eq!(
            registration_target(build.clone(), Some(installed), true),
            build
        );
    }
}
