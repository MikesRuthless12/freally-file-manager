//! The Target tab's places: the drives with their free space, and the
//! folders open in the file manager right now (TeraCopy's "File managers").

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriveDto {
    pub root: String,
    pub label: String,
    pub free_bytes: u64,
    pub total_bytes: u64,
}

/// Every drive ready to copy to, with its free and total space.
#[tauri::command]
pub async fn list_drives() -> Vec<DriveDto> {
    tauri::async_runtime::spawn_blocking(|| {
        freally_platform::list_drives()
            .into_iter()
            .map(|d| DriveDto {
                root: d.root.to_string_lossy().into_owned(),
                label: d.label,
                free_bytes: d.free_bytes,
                total_bytes: d.total_bytes,
            })
            .collect()
    })
    .await
    .unwrap_or_default()
}

/// The folders open in Explorer (Windows) or Finder (macOS) now, each
/// once, in window order. Empty on Linux, whose file managers share no
/// way to ask.
#[tauri::command]
pub async fn open_folders() -> Vec<String> {
    tauri::async_runtime::spawn_blocking(open_folders_now)
        .await
        .unwrap_or_default()
}

fn open_folders_now() -> Vec<String> {
    #[cfg(windows)]
    let out = freally_platform::hide_console(&mut std::process::Command::new(freally_platform::system_tool("powershell.exe")))
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "(New-Object -ComObject Shell.Application).Windows() | ForEach-Object { try { $_.Document.Folder.Self.Path } catch {} }",
        ])
        .output();
    #[cfg(target_os = "macos")]
    let out = std::process::Command::new("osascript")
        .args([
            "-e",
            "tell application \"Finder\" to set out to \"\"",
            "-e",
            "tell application \"Finder\" to repeat with w in (every Finder window)\nset out to out & (POSIX path of (target of w as alias)) & linefeed\nend repeat",
            "-e",
            "return out",
        ])
        .output();
    #[cfg(not(any(windows, target_os = "macos")))]
    let out: std::io::Result<std::process::Output> =
        Err(std::io::Error::other("no common way on Linux"));
    let Ok(out) = out else { return Vec::new() };
    folders_from(&String::from_utf8_lossy(&out.stdout))
}

/// One folder per line, real folders only, each once. Pure but for the
/// existence check.
pub fn folders_from(text: &str) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        // Explorer's virtual places (This PC, Recycle Bin) are `::{CLSID}`.
        if line.starts_with("::") || !std::path::Path::new(line).is_dir() {
            continue;
        }
        if !seen.iter().any(|s| s.eq_ignore_ascii_case(line)) {
            seen.push(line.to_string());
        }
    }
    seen
}

#[cfg(test)]
mod tests {
    #[test]
    fn virtual_places_missing_folders_and_repeats_are_left_out() {
        let here = std::env::temp_dir();
        let here = here.to_string_lossy();
        let text = format!(
            "::{{20D04FE0-3AEA-1069-A2D8-08002B30309D}}\n{here}\n\n{here}\nZ:\\no\\such\\folder\n"
        );
        assert_eq!(super::folders_from(&text), vec![here.to_string()]);
    }
}
