//! "Show in folder" — open the platform file manager at the
//! containing folder with the item pre-selected where possible.
//!
//! - Windows: `explorer.exe /select,<path>`
//! - macOS:   `open -R <path>` (reveals + selects)
//! - Linux:   `xdg-open <parent>` (best-effort; desktop environments
//!   differ on whether they can select a specific item from a URI —
//!   we open the enclosing folder either way).

use std::path::Path;
use std::process::Command;

pub fn reveal(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Err(format!("path does not exist: {}", path.display()));
    }
    platform_reveal(path)
}

#[cfg(target_os = "windows")]
fn platform_reveal(path: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;

    // Explorer parses `/select,<path>` as a single argument split on
    // the comma. `raw_arg` avoids Rust's automatic quoting which would
    // break this convention.
    let arg = explorer_select_arg(path)?;
    Command::new(freally_platform::system_tool("explorer.exe"))
        .raw_arg(&arg)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Explorer's `/select,"<path>"`, written raw. A quote would end the
/// argument and hand explorer.exe the rest as arguments of its own (and it
/// runs a program it is handed); no Windows name holds one, so it is
/// refused (RC review, 2026-11-18).
#[cfg_attr(not(windows), allow(dead_code))]
fn explorer_select_arg(path: &Path) -> Result<String, String> {
    let shown = path.display().to_string();
    if shown.contains('"') {
        return Err(format!("not a Windows path: {shown}"));
    }
    Ok(format!("/select,\"{shown}\""))
}

#[cfg(target_os = "macos")]
fn platform_reveal(path: &Path) -> Result<(), String> {
    Command::new("open")
        .arg("-R")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(all(unix, not(target_os = "macos")))]
fn platform_reveal(path: &Path) -> Result<(), String> {
    let target = if path.is_file() {
        path.parent().unwrap_or(path)
    } else {
        path
    };
    Command::new("xdg-open")
        .arg(target)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The argument is written raw: a quote in the path would end it, and
    /// what follows would reach explorer.exe as arguments of its own (and
    /// explorer runs a program it is handed). No Windows name holds one.
    #[test]
    fn a_path_with_a_quote_never_reaches_explorer() {
        assert_eq!(
            explorer_select_arg(Path::new(r"C:\Users\me\a.txt")).unwrap(),
            r#"/select,"C:\Users\me\a.txt""#
        );
        assert!(explorer_select_arg(Path::new(r#"C:\x" C:\Windows\notepad.exe"#)).is_err());
    }
}
