//! This app again, elevated: Windows asks the user's permission (UAC), the
//! run does one small job named by its flag (`--remove-copy-handlers`,
//! `--trust-shell-package`) before Tauri starts, and exits. Used only for
//! what cannot be done for one account: entries for every account.
#![allow(unsafe_code)]

/// Run this app elevated with `args` (no window) and wait for it. `Err`
/// when permission was refused or the run failed (its exit code not 0).
#[cfg(windows)]
pub fn run_self_elevated(args: &[String]) -> Result<(), String> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject};
    use windows::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
    use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
    use windows::core::{HSTRING, PCWSTR, w};

    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let file = HSTRING::from(exe.as_os_str());
    let params = HSTRING::from(args.join(" "));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(params.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    // SAFETY: the strings outlive the call; the process handle it returns
    // is waited on and closed.
    unsafe {
        ShellExecuteExW(&mut info).map_err(|_| "Windows' permission was not given".to_string())?;
        if info.hProcess.is_invalid() {
            return Err("the permission run did not start".to_string());
        }
        WaitForSingleObject(info.hProcess, INFINITE);
        let mut code = 1u32;
        let _ = GetExitCodeProcess(info.hProcess, &mut code);
        let _ = CloseHandle(info.hProcess);
        if code != 0 {
            return Err(format!(
                "the run with Windows' permission failed (exit {code})"
            ));
        }
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn run_self_elevated(_args: &[String]) -> Result<(), String> {
    Err("Windows-only".to_string())
}
