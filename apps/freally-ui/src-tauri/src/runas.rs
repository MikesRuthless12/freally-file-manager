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
    let params = HSTRING::from(command_line(args)?);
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

/// The elevated run's command line: each argument quoted the way
/// `CommandLineToArgvW` (how the elevated process splits it) reads it back
/// whole. The arguments were joined by spaces as given, so one holding a
/// space, a quote or a trailing backslash was split or merged across the UAC
/// boundary (Gemini's review, S-53). A control character is refused.
#[cfg_attr(not(windows), allow(dead_code))]
fn command_line(args: &[String]) -> Result<String, String> {
    let mut line = String::new();
    for (n, arg) in args.iter().enumerate() {
        if arg.chars().any(char::is_control) {
            return Err(format!("argument {n} holds a control character"));
        }
        if n > 0 {
            line.push(' ');
        }
        if !arg.is_empty() && !arg.contains([' ', '"']) {
            line.push_str(arg);
            continue;
        }
        // Inside quotes, backslashes are literal unless a quote follows:
        // then each is doubled, and the quote escaped; so are the ones
        // before the closing quote.
        line.push('"');
        let mut backslashes = 0;
        for c in arg.chars() {
            match c {
                '\\' => backslashes += 1,
                '"' => {
                    line.extend(std::iter::repeat_n('\\', backslashes * 2 + 1));
                    line.push('"');
                    backslashes = 0;
                }
                _ => {
                    line.extend(std::iter::repeat_n('\\', backslashes));
                    line.push(c);
                    backslashes = 0;
                }
            }
        }
        line.extend(std::iter::repeat_n('\\', backslashes * 2));
        line.push('"');
    }
    Ok(line)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// S-53 (Gemini, 2026-12-01): the arguments crossed the UAC boundary
    /// joined by spaces, so one holding a space, a quote or a trailing
    /// backslash was split or merged on the elevated side.
    #[test]
    fn each_argument_arrives_whole() {
        let line =
            |args: &[&str]| command_line(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>());
        assert_eq!(line(&["--flag", "{0A1B}"]).unwrap(), "--flag {0A1B}");
        assert_eq!(line(&["a b"]).unwrap(), r#""a b""#);
        assert_eq!(line(&[r#"say "hi""#]).unwrap(), r#""say \"hi\"""#);
        assert_eq!(line(&[r"C:\my dir\"]).unwrap(), r#""C:\my dir\\""#);
        assert_eq!(line(&[r"C:\plain\"]).unwrap(), r"C:\plain\");
        assert_eq!(line(&[""]).unwrap(), r#""""#);
        assert!(line(&["bad\narg"]).is_err(), "a control character");
    }

    /// S-53: what the elevated process actually gets. Windows' own parser
    /// reads the line back into exactly the arguments that went in.
    #[cfg(windows)]
    #[test]
    fn windows_reads_each_argument_back_whole() {
        use windows::Win32::Foundation::{HLOCAL, LocalFree};
        use windows::Win32::UI::Shell::CommandLineToArgvW;
        use windows::core::HSTRING;

        let args: Vec<String> = [
            "--remove-copy-handlers",
            "a b",
            r#"say "hi""#,
            r"C:\my dir\",
            r"C:\plain\",
            r#"back\\"quote"#,
            "",
            "{0A1B2C3D-0000-0000-0000-000000000000}",
        ]
        .iter()
        .map(|a| a.to_string())
        .collect();
        let line = HSTRING::from(format!("prog.exe {}", command_line(&args).unwrap()));
        let mut count = 0i32;
        // SAFETY: the line outlives the call; the returned block is read
        // within its `count` entries and freed once.
        let parsed: Vec<String> = unsafe {
            let argv = CommandLineToArgvW(&line, &mut count);
            assert!(!argv.is_null());
            let out = (0..count as usize)
                .map(|i| (*argv.add(i)).to_string().unwrap())
                .collect();
            let _ = LocalFree(Some(HLOCAL(argv.cast())));
            out
        };
        assert_eq!(parsed[1..], args[..]);
    }
}
