//! Freally in Windows 11's first right-click menu.
//!
//! Windows 11 lists only packaged commands in its first menu; the classic
//! entries ("Copy / Move / Paste with Freally File Manager") stay under
//! "Show more options". The package (`windows/shell-package`, built and
//! signed by `cargo xtask sidecar`) is a sparse one: identity only, its
//! commands served by `freally_shellext.dll` from the install folder.
//!
//! Its certificate must be trusted for every account (Trusted People) before
//! Windows installs it: that one step runs elevated (`--trust-shell-package`,
//! Windows asks); the package itself is installed for the user. An update
//! re-installs it when the certificate is already trusted, asking nothing.

use serde::Serialize;

/// The package's name (`AppxManifest.xml`'s `Identity`).
pub const PACKAGE_NAME: &str = "Freally.FileManager.Shell";
/// The elevated run that trusts the package's certificate.
pub const TRUST_FLAG: &str = "--trust-shell-package";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackageStatus {
    /// Windows 11, an installed copy, the package beside the app.
    pub supported: bool,
    /// In Windows 11's first menu now.
    pub installed: bool,
    /// Its certificate is trusted (installing asks nothing more).
    pub trusted: bool,
}

/// Windows 11 is build 22000 and later. Pure.
pub fn is_windows_11(build: u32) -> bool {
    build >= 22000
}

/// The package and its certificate beside the app, and the folder the
/// package serves its commands from.
#[cfg(windows)]
fn files() -> Option<(std::path::PathBuf, std::path::PathBuf, std::path::PathBuf)> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?.to_path_buf();
    let msix = dir.join("freally-shell.msix");
    let cer = dir.join("freally-shell.cer");
    (msix.is_file() && cer.is_file() && dir.join("freally_shellext.dll").is_file())
        .then_some((msix, cer, dir))
}

#[cfg(windows)]
fn windows_build() -> u32 {
    freally_shellext::registry::read_sz(
        r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "CurrentBuildNumber",
    )
    .and_then(|b| b.trim().parse().ok())
    .unwrap_or(0)
}

/// Run a PowerShell script hidden; its trimmed output, or `Err` with what
/// it wrote.
#[cfg(windows)]
fn powershell(script: &str) -> Result<String, String> {
    let out = freally_platform::hide_console(&mut std::process::Command::new(
        freally_platform::system_tool("powershell.exe"),
    ))
    .args([
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-Command",
        script,
    ])
    .output()
    .map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if out.status.success() {
        Ok(text)
    } else {
        Err(format!(
            "{text} {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

/// A path for a PowerShell single-quoted string. PowerShell ends such a
/// string at any of its four single quotes, the curly ones too, so each is
/// doubled (Gemini's review, S-1).
#[cfg(windows)]
fn quoted(p: &std::path::Path) -> String {
    let mut out = String::from("'");
    for c in p.display().to_string().chars() {
        if matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}') {
            out.push(c);
        }
        out.push(c);
    }
    out.push('\'');
    out
}

pub fn status() -> PackageStatus {
    #[cfg(windows)]
    {
        let none = PackageStatus {
            supported: false,
            installed: false,
            trusted: false,
        };
        if !freally_settings::portable::allows_os_integration() || !is_windows_11(windows_build()) {
            return none;
        }
        let Some((_, cer, _)) = files() else {
            return none;
        };
        let script = format!(
            "$t=(New-Object System.Security.Cryptography.X509Certificates.X509Certificate2({cer})).Thumbprint; \
             $p=[bool](Get-AppxPackage -Name '{PACKAGE_NAME}'); \
             $c=Test-Path (\"Cert:\\LocalMachine\\TrustedPeople\\\" + $t); \"$p $c\"",
            cer = quoted(&cer),
        );
        let answer = powershell(&script).unwrap_or_default();
        let mut words = answer.split_whitespace();
        let installed = words.next() == Some("True");
        let trusted = words.next() == Some("True");
        PackageStatus {
            supported: true,
            installed,
            trusted,
        }
    }
    #[cfg(not(windows))]
    PackageStatus {
        supported: false,
        installed: false,
        trusted: false,
    }
}

/// Put Freally in Windows 11's first menu: trust the certificate if it is
/// not yet (Windows asks), then install the package for this user.
pub fn install() -> Result<(), String> {
    #[cfg(windows)]
    {
        let now = status();
        if !now.supported {
            return Err(
                "Windows 11's first menu needs Windows 11 and an installed copy".to_string(),
            );
        }
        if !now.trusted {
            crate::runas::run_self_elevated(&[TRUST_FLAG.to_string()])?;
        }
        install_trusted()?;
        if status().installed {
            Ok(())
        } else {
            Err("Windows did not add the package".to_string())
        }
    }
    #[cfg(not(windows))]
    Err("Windows-only".to_string())
}

/// Install (or update) the package, its certificate already trusted.
#[cfg(windows)]
fn install_trusted() -> Result<(), String> {
    let (msix, _, dir) = files().ok_or("the menu package is not beside the app")?;
    powershell(&format!(
        "Add-AppxPackage -Path {} -ExternalLocation {} -ForceUpdateFromAnyVersion",
        quoted(&msix),
        quoted(&dir)
    ))
    .map(|_| ())
}

/// After an install or update (`--register-shell`): re-install the package
/// when it was in the menu and its certificate is trusted. Asks nothing.
pub fn refresh_if_installed() {
    #[cfg(windows)]
    {
        let now = status();
        if now.supported
            && now.installed
            && now.trusted
            && let Err(e) = install_trusted()
        {
            eprintln!("[shell-package] {e}");
        }
    }
}

/// Take Freally out of Windows 11's first menu (the classic entries stay).
pub fn remove() -> Result<(), String> {
    #[cfg(windows)]
    {
        powershell(&format!(
            "Get-AppxPackage -Name '{PACKAGE_NAME}' | Remove-AppxPackage"
        ))
        .map(|_| ())
    }
    #[cfg(not(windows))]
    Ok(())
}

/// `--trust-shell-package`, elevated: add the package's certificate (the
/// one beside this app, nothing else) to Trusted People for every account.
pub fn run_trust_elevated() -> i32 {
    #[cfg(windows)]
    {
        let Some((_, cer, _)) = files() else { return 1 };
        let certutil = crate::elevate::system32_tool("certutil.exe");
        let out = freally_platform::hide_console(&mut std::process::Command::new(certutil))
            .args(["-f", "-addstore", "TrustedPeople"])
            .arg(&cer)
            .output();
        match out {
            Ok(o) if o.status.success() => 0,
            _ => 1,
        }
    }
    #[cfg(not(windows))]
    1
}

#[tauri::command]
pub async fn shell_package_status() -> PackageStatus {
    tauri::async_runtime::spawn_blocking(status)
        .await
        .unwrap_or(PackageStatus {
            supported: false,
            installed: false,
            trusted: false,
        })
}

#[tauri::command]
pub async fn shell_package_set(on: bool) -> Result<PackageStatus, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if on { install() } else { remove() }?;
        Ok(status())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    /// S-1 (Gemini, 2026-12-01): PowerShell ends a single-quoted string at
    /// any of its four single quotes, the curly ones too, so each is doubled.
    #[cfg(windows)]
    #[test]
    fn every_quote_powershell_reads_as_single_is_doubled() {
        let path = std::path::Path::new("C:\\a\u{2018}b\u{2019}c\u{201A}d\u{201B}e'f");
        assert_eq!(
            super::quoted(path),
            "'C:\\a\u{2018}\u{2018}b\u{2019}\u{2019}c\u{201A}\u{201A}d\u{201B}\u{201B}e''f'"
        );
    }

    /// S-1: the elevated steps run Windows' own tools by their full path, so
    /// a `certutil.exe` or `reg.exe` dropped beside a per-user install (which
    /// Windows searches first for a bare name) never runs as Administrator.
    #[cfg(windows)]
    #[test]
    fn elevated_tools_are_named_by_full_path() {
        for tool in ["certutil.exe", "reg.exe"] {
            let path = crate::elevate::system32_tool(tool);
            assert!(path.is_absolute(), "{}", path.display());
            assert!(
                path.to_string_lossy()
                    .to_ascii_lowercase()
                    .ends_with(&format!("\\system32\\{tool}")),
                "{}",
                path.display()
            );
        }
    }

    #[test]
    fn windows_11_is_build_22000_and_later() {
        assert!(!super::is_windows_11(19045), "Windows 10 22H2");
        assert!(super::is_windows_11(22000));
        assert!(super::is_windows_11(26300));
    }
}
