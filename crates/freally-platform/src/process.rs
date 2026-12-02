//! Phase 44.3a — Process-control helpers.
//!
//! Houses the `unsafe` corner needed to keep `freally-secure-delete`
//! `#![forbid(unsafe_code)]`-clean. Today it ships one helper:
//! [`linux_make_child_undumpable`], which closes the Phase 44.2
//! SECURITY MEDIUM finding (PSID argv leak via `/proc/<pid>/cmdline`)
//! by instructing a child process to mark itself non-dumpable
//! before `execve`.
//!
//! `prctl(PR_SET_DUMPABLE, 0)` makes the calling process's
//! `/proc/<pid>/{cmdline, environ, maps, ...}` non-readable to other
//! UIDs. The same UID can still read them; root can always read
//! everything. The threat model Phase 44.2 worried about
//! (unprivileged local attacker on a multi-user system racing
//! `cat /proc/*/cmdline` to capture an OPAL PSID) is closed by
//! this — the attacker's UID differs from the operator's.

use std::process::Command;

/// Phase 44.3a (Linux only) — install a `pre_exec` hook on `cmd`
/// that calls `prctl(PR_SET_DUMPABLE, 0)` in the child after fork
/// but before exec. Closes the PSID argv leak by making
/// `/proc/<pid>/cmdline` unreadable to other UIDs.
///
/// The hook returns `Ok(())` on success and `Err(io::Error::last_os_error())`
/// on failure; the child won't `execve` if `prctl` fails. In
/// practice `PR_SET_DUMPABLE` only fails if PR_SET_DUMPABLE is
/// unsupported (kernel < 2.6.13 — well below our MSRV's effective
/// kernel floor) — so the failure path is effectively dead but
/// surfaces the right errno if it ever fires.
///
/// **Caller contract:** invoke BEFORE `Command::spawn` /
/// `Command::output` / `Command::status`. Calling after the child
/// has been spawned is a no-op (the hook is registered, but no
/// child is fork'd against the registration).
///
/// On non-Linux Unixes this is a no-op (`prctl` doesn't exist on
/// macOS / *BSD).
#[cfg(target_os = "linux")]
pub fn linux_make_child_undumpable(cmd: &mut Command) {
    use std::os::unix::process::CommandExt;
    // SAFETY: pre_exec runs in the child between fork and exec.
    // Per the std docs, code in this hook must be async-signal-safe
    // — `libc::prctl` is documented to be (it's a single syscall).
    // We never deref a raw pointer or transmute; the only side
    // effect is the prctl(2) call itself.
    unsafe {
        cmd.pre_exec(|| {
            // PR_SET_DUMPABLE = 4; SUID_DUMP_DISABLE = 0. Phase 44.3
            // post-review (H1) — pass arg2 as `c_ulong` (the
            // kernel-ABI width) so 32-bit Linux targets don't
            // misalign the variadic stack. PR_SET_DUMPABLE only
            // consumes arg2; trailing args omitted.
            let r = libc::prctl(libc::PR_SET_DUMPABLE, 0_i32 as libc::c_ulong);
            if r == -1 {
                Err(std::io::Error::last_os_error())
            } else {
                Ok(())
            }
        });
    }
}

/// No-op on non-Linux platforms — the `prctl(PR_SET_DUMPABLE, 0)`
/// mechanism is Linux-specific. The cmdline-leak threat model is
/// also Linux-specific (macOS doesn't expose argv to other users
/// via procfs; Windows doesn't expose argv at all without
/// SE_DEBUG_NAME privilege).
#[cfg(not(target_os = "linux"))]
pub fn linux_make_child_undumpable(_cmd: &mut Command) {}

/// Windows' `CREATE_NO_WINDOW` process-creation flag.
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Start `cmd` with no console window of its own.
///
/// A console program (powershell, reg, schtasks, ffmpeg, mountvol,
/// shutdown) started from a window app opens a console window on Windows
/// unless told not to: one flashed up for every probe the app made (the
/// owner, 2026-11-17: "console windows were popping up"). Every program
/// the app starts goes through this; `tests/no_console_windows.rs` holds
/// every `Command::new` to it. A no-op elsewhere.
pub fn hide_console(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// A Windows tool's full path in Windows' own folders: `explorer.exe` in
/// the Windows folder, `powershell.exe` in its folder under System32, every
/// other tool in System32. Anywhere else, the bare name.
///
/// Started by bare name, a tool was looked for in the app's own folder
/// before System32, so a tool of the same name there ran instead: with
/// admin rights where the app ran elevated, as the reg.exe calls do
/// (Gemini's review, S-54). The folders come from Windows itself, not
/// from `%SystemRoot%`, which the environment can change.
pub fn system_tool(name: &str) -> std::path::PathBuf {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::SystemInformation::{
            GetSystemDirectoryW, GetWindowsDirectoryW,
        };
        let folder = |get: unsafe extern "system" fn(*mut u16, u32) -> u32| {
            let mut buf = [0u16; 260];
            // SAFETY: the buffer and its length in u16s are passed together;
            // the return value is how many units were written.
            let n = unsafe { get(buf.as_mut_ptr(), buf.len() as u32) } as usize;
            (n > 0 && n < buf.len()).then(|| {
                use std::os::windows::ffi::OsStringExt;
                std::path::PathBuf::from(std::ffi::OsString::from_wide(&buf[..n]))
            })
        };
        let windows_dir = folder(GetWindowsDirectoryW).unwrap_or_else(|| {
            std::env::var_os("SystemRoot").map_or_else(|| r"C:\Windows".into(), Into::into)
        });
        let system_dir =
            folder(GetSystemDirectoryW).unwrap_or_else(|| windows_dir.join("System32"));
        match name.to_ascii_lowercase().as_str() {
            "explorer.exe" => windows_dir.join(name),
            "powershell.exe" => system_dir.join("WindowsPowerShell").join("v1.0").join(name),
            _ => system_dir.join(name),
        }
    }
    #[cfg(not(windows))]
    {
        std::path::PathBuf::from(name)
    }
}

/// This process's user id, from the kernel. `$USER` can be anything the
/// environment says (S-54).
#[cfg(unix)]
pub fn current_uid() -> u32 {
    // SAFETY: getuid has no preconditions and cannot fail.
    unsafe { libc::getuid() }
}

#[cfg(all(test, windows))]
mod system_tool_tests {
    use super::system_tool;

    /// S-54 (Gemini, 2026-12-01): Windows tools were started by bare name,
    /// and the search tries the app's own folder before System32. A tool of
    /// the same name in that folder ran instead: with admin rights where
    /// the app ran elevated (the reg.exe calls).
    #[test]
    fn windows_tools_are_found_in_windows_own_folders() {
        for (name, tail) in [
            ("reg.exe", r"System32\reg.exe"),
            ("shutdown.exe", r"System32\shutdown.exe"),
            ("rundll32.exe", r"System32\rundll32.exe"),
            ("explorer.exe", r"explorer.exe"),
            (
                "powershell.exe",
                r"System32\WindowsPowerShell\v1.0\powershell.exe",
            ),
        ] {
            let path = system_tool(name);
            assert!(path.is_absolute(), "{}", path.display());
            assert!(
                path.to_string_lossy()
                    .to_ascii_lowercase()
                    .ends_with(&tail.to_ascii_lowercase()),
                "{}",
                path.display()
            );
            assert!(path.exists(), "{}", path.display());
        }
    }
}
