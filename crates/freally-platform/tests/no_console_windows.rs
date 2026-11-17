//! No console window ever flashes up from the app.
//!
//! Found by the owner (2026-11-17: "console windows were popping up"): the
//! app starts console programs (powershell, reg, schtasks, ffmpeg, mountvol,
//! shutdown) to ask Windows things, and a console program started from a
//! window app opens a console window of its own unless it is told not to
//! (`CREATE_NO_WINDOW`). Only two call sites said so.
//!
//! This reads the source of every crate the app ships and the app itself,
//! and fails on any `Command::new` that can run on Windows without the
//! no-window flag within the same statement (`hide_console(...)`, or
//! `creation_flags` with `CREATE_NO_WINDOW`). Files that only build for
//! macOS or Linux, tests, examples and the CLI (a console program already)
//! are left out, by name.

use std::fs;
use std::path::{Path, PathBuf};

/// Source files that never build for Windows, or start only window
/// programs (Explorer), with why.
const NOT_ON_WINDOWS: &[(&str, &str)] = &[
    ("freally-platform/src/native/linux.rs", "Linux only"),
    ("freally-platform/src/native/macos.rs", "macOS only"),
    ("freally-secure-delete/src/linux_helper.rs", "Linux only"),
    ("freally-secure-delete/src/macos_helper.rs", "macOS only"),
    ("freally-snapshot/src/backends/apfs.rs", "macOS only"),
    ("freally-snapshot/src/backends/btrfs.rs", "Linux only"),
    ("freally-snapshot/src/backends/zfs.rs", "Linux only"),
];

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if !matches!(
                name.as_str(),
                "tests" | "examples" | "benches" | "target" | "node_modules"
            ) {
                rust_files(&path, out);
            }
        } else if name.ends_with(".rs") {
            out.push(path);
        }
    }
}

/// The lines from a `Command::new` to the end of its statement (`;`), or
/// the next 12 lines, whichever comes first.
fn statement_from(lines: &[&str], at: usize) -> String {
    let mut out = String::new();
    for line in lines.iter().skip(at).take(12) {
        out.push_str(line);
        out.push('\n');
        if line.trim_end().ends_with(';') {
            break;
        }
    }
    out
}

#[test]
fn every_program_the_app_starts_on_windows_hides_its_console() {
    let root = workspace();
    let mut files = Vec::new();
    rust_files(&root.join("crates"), &mut files);
    rust_files(
        &root
            .join("apps")
            .join("freally-ui")
            .join("src-tauri")
            .join("src"),
        &mut files,
    );
    assert!(
        files.len() > 100,
        "the sources were not read ({})",
        files.len()
    );

    let mut offenders = Vec::new();
    for file in files {
        let rel = file
            .strip_prefix(root.join("crates"))
            .unwrap_or(&file)
            .to_string_lossy()
            .replace('\\', "/");
        if rel.starts_with("freally-cli/") || rel.starts_with("xtask/") {
            continue; // console programs themselves
        }
        if NOT_ON_WINDOWS.iter().any(|(f, _)| rel.ends_with(f)) {
            continue;
        }
        let text = fs::read_to_string(&file).unwrap_or_default();
        // Code after `#[cfg(test)] mod tests` is the file's unit tests.
        let body = text
            .split("#[cfg(test)]\nmod tests")
            .next()
            .unwrap_or(&text);
        let lines: Vec<&str> = body.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            if !line.contains("Command::new(") || line.trim_start().starts_with("//") {
                continue;
            }
            let statement = statement_from(&lines, i);
            // A Unix-only program in a cross-platform file (open, xdg-open,
            // diskutil, osascript, systemctl …) sits under a non-Windows cfg:
            // on its own lines, or on the function around it.
            let fn_line = (0..i).rev().find(|&j| {
                let t = lines[j].trim_start();
                [
                    "fn ",
                    "pub fn ",
                    "pub(crate) fn ",
                    "async fn ",
                    "pub async fn ",
                    "pub(crate) async fn ",
                ]
                .iter()
                .any(|p| t.starts_with(p))
            });
            let above = [
                lines[i.saturating_sub(4)..i].join("\n"),
                fn_line
                    .map(|j| lines[j.saturating_sub(3)..j].join("\n"))
                    .unwrap_or_default(),
            ]
            .join("\n");
            let unix_only = above.contains("target_os = \"macos\"")
                || above.contains("target_os = \"linux\"")
                || above.contains("cfg(unix)")
                || above.contains("not(windows)")
                || above.contains("not(target_os = \"windows\")");
            let window_program =
                statement.contains("explorer.exe") || statement.contains("rundll32");
            // Hidden in the statement, or on the builder a few lines on.
            let after = lines[i..(i + 8).min(lines.len())].join("\n");
            let hidden = statement.contains("hide_console(")
                || statement.contains("CREATE_NO_WINDOW")
                || after.contains("hide_console(&mut cmd)")
                || after.contains("creation_flags(CREATE_NO_WINDOW");
            if !(unix_only || window_program || hidden) {
                offenders.push(format!("{rel}:{}: {}", i + 1, line.trim()));
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "a program started without hiding its console window (it flashes up on Windows):\n{}",
        offenders.join("\n")
    );
}
