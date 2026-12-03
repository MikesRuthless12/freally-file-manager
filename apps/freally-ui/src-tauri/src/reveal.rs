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
    // Made whole first: a bare name's parent is "", which xdg-open can't
    // open, and a name starting with '-' reads to `open` as an option
    // (Gemini's review, B-110).
    let path = std::path::absolute(path).map_err(|e| e.to_string())?;
    if !path.exists() {
        return Err(format!("path does not exist: {}", path.display()));
    }
    platform_reveal(&path)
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
    // A trailing backslash escaped the closing quote, and explorer opened
    // the wrong folder (B-110). Trailing separators go; a drive root keeps
    // its one and is written unquoted, which it can be: it holds no space.
    let trimmed = shown.trim_end_matches(['\\', '/']);
    if trimmed.len() == 2 && trimmed.ends_with(':') {
        return Ok(format!("/select,{trimmed}\\"));
    }
    Ok(format!("/select,\"{trimmed}\""))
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

    /// B-110 (Gemini, 2026-12-01): a trailing backslash escaped the closing
    /// quote, and explorer opened the wrong folder. Trailing separators go;
    /// a drive root keeps its one, unquoted (it holds no space).
    #[test]
    fn a_trailing_backslash_never_escapes_the_quote() {
        assert_eq!(
            explorer_select_arg(Path::new(r"C:\Users\me\")).unwrap(),
            r#"/select,"C:\Users\me""#
        );
        assert_eq!(
            explorer_select_arg(Path::new(r"D:\")).unwrap(),
            r"/select,D:\"
        );
    }

    /// B-110: a bare name's parent is "", which xdg-open can't open, and a
    /// name starting with '-' reads to `open` as an option. The path is
    /// made whole first.
    #[test]
    fn a_relative_path_is_made_whole() {
        let err = reveal(Path::new("no-such-file-freally-b110")).unwrap_err();
        let whole = std::env::current_dir()
            .unwrap()
            .join("no-such-file-freally-b110");
        assert!(err.contains(&whole.display().to_string()), "{err}");
    }
}
