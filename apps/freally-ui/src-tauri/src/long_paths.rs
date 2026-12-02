//! Windows' own long-path setting (owner, 2026-11-21: "the ability to
//! change the option for Windows to long paths … or both?"). Freally copies
//! a path of any length itself (`freally-platform`'s `win_path`); this
//! setting is for every other program: with it on, Explorer and the
//! programs that say they read long paths can open what Freally put there.
//! It is one value for the whole computer
//! (`HKLM\SYSTEM\CurrentControlSet\Control\FileSystem\LongPathsEnabled`),
//! so turning it on asks Windows' permission once: this app again,
//! elevated, with [`ENABLE_FLAG`] (`runas`).

use serde::Serialize;

/// The elevated run that turns Windows' long paths on.
pub const ENABLE_FLAG: &str = "--enable-long-paths";
#[cfg(windows)]
const KEY: &str = r"HKLM\SYSTEM\CurrentControlSet\Control\FileSystem";
#[cfg(any(windows, test))]
const VALUE: &str = "LongPathsEnabled";

/// Whether this system has the setting, and whether it is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LongPathsStatus {
    pub supported: bool,
    pub enabled: bool,
}

/// The setting as Windows has it now.
pub fn status() -> LongPathsStatus {
    #[cfg(windows)]
    {
        LongPathsStatus {
            supported: true,
            enabled: read_enabled(),
        }
    }
    #[cfg(not(windows))]
    LongPathsStatus {
        supported: false,
        enabled: false,
    }
}

#[cfg(windows)]
fn read_enabled() -> bool {
    freally_platform::hide_console(&mut std::process::Command::new(
        freally_platform::system_tool("reg.exe"),
    ))
    .args(["query", KEY, "/v", VALUE])
    .output()
    .ok()
    .filter(|out| out.status.success())
    .is_some_and(|out| enabled_in(&String::from_utf8_lossy(&out.stdout)))
}

/// `reg query`'s answer, e.g. `    LongPathsEnabled    REG_DWORD    0x1`.
#[cfg(any(windows, test))]
fn enabled_in(answer: &str) -> bool {
    answer
        .lines()
        .filter(|line| line.contains(VALUE))
        .any(|line| line.split_whitespace().last() == Some("0x1"))
}

/// Settings ▸ Transfer: Windows' long paths, on or off.
#[tauri::command]
pub fn long_paths_status() -> LongPathsStatus {
    status()
}

/// Settings ▸ Transfer ▸ Turn on: Windows asks its permission once, then
/// the setting as Windows has it now.
#[tauri::command]
pub async fn long_paths_enable() -> Result<LongPathsStatus, String> {
    if !status().supported {
        return Err("Windows-only".to_string());
    }
    if !status().enabled {
        tauri::async_runtime::spawn_blocking(|| {
            crate::runas::run_self_elevated(&[ENABLE_FLAG.to_string()])
        })
        .await
        .map_err(|e| e.to_string())??;
    }
    Ok(status())
}

/// [`ENABLE_FLAG`], elevated: write the value. The exit code says whether
/// it took (0), for the run that asked.
pub fn run_enable_elevated() -> i32 {
    #[cfg(windows)]
    {
        // By full path: this runs elevated (Gemini's review, S-1).
        let reg = crate::elevate::system32_tool("reg.exe");
        let wrote = freally_platform::hide_console(&mut std::process::Command::new(reg))
            .args(["add", KEY, "/v", VALUE, "/t", "REG_DWORD", "/d", "1", "/f"])
            .status()
            .is_ok_and(|s| s.success());
        if wrote { 0 } else { 1 }
    }
    #[cfg(not(windows))]
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_value_is_read_from_reg_querys_answer() {
        let on = "\r\nHKEY_LOCAL_MACHINE\\SYSTEM\\CurrentControlSet\\Control\\FileSystem\r\n    LongPathsEnabled    REG_DWORD    0x1\r\n";
        assert!(enabled_in(on));
        assert!(!enabled_in(&on.replace("0x1", "0x0")));
        assert!(!enabled_in(""));
        assert!(!enabled_in(
            "    NtfsDisable8dot3NameCreation    REG_DWORD    0x1"
        ));
    }
}
