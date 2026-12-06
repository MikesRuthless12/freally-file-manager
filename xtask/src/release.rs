//! Phase 16 release orchestrator.
//!
//! `xtask release` drives the free-first packaging path locally —
//! the same one `.github/workflows/release.yml` runs on each hosted
//! runner. It deliberately avoids any paid signing service: macOS
//! gets an ad-hoc codesign (`APPLE_SIGNING_IDENTITY=-`), Windows
//! ships unsigned, and Linux relies on the optional self-generated
//! GPG key if one is in the caller's keyring.
//!
//! Subcommand shape:
//!     xtask release                  # build for current host only
//!     xtask release --bundles msi,nsis
//!     xtask release --target aarch64-apple-darwin
//!     xtask release --dry-run        # print what we would do, do nothing
//!
//! The tauri bundler is invoked through pnpm to match the CI
//! workflow exactly; if pnpm is missing we print a useful error
//! rather than silently falling back to npm/yarn.

use std::env;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::repo_root;

#[derive(Debug, Default)]
struct ReleaseArgs {
    bundles: Option<String>,
    target: Option<String>,
    dry_run: bool,
}

/// Parse `args` (already advanced past the `release` token) into a
/// typed record. Unknown flags fail the subcommand instead of being
/// ignored — packaging is the wrong place to silently drop options.
fn parse_args<I, S>(args: I) -> Result<ReleaseArgs, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let mut out = ReleaseArgs::default();
    let mut iter = args.into_iter();
    while let Some(raw) = iter.next() {
        let s = raw.as_ref().to_string_lossy().into_owned();
        match s.as_str() {
            "--bundles" => {
                out.bundles = iter
                    .next()
                    .map(|v| v.as_ref().to_string_lossy().into_owned());
                if out.bundles.is_none() {
                    return Err("--bundles requires a value (e.g. msi,nsis)".into());
                }
            }
            "--target" => {
                out.target = iter
                    .next()
                    .map(|v| v.as_ref().to_string_lossy().into_owned());
                if out.target.is_none() {
                    return Err("--target requires a value (e.g. aarch64-apple-darwin)".into());
                }
            }
            "--dry-run" => out.dry_run = true,
            other => return Err(format!("unknown flag: `{other}`")),
        }
    }
    Ok(out)
}

/// Pick a reasonable default bundle list for the host OS. Matches
/// the matrix in `.github/workflows/release.yml`.
fn default_bundles() -> &'static str {
    if cfg!(target_os = "windows") {
        "msi,nsis"
    } else if cfg!(target_os = "macos") {
        "app,dmg"
    } else {
        "deb,rpm,appimage"
    }
}

pub(crate) fn run<I, S>(args: I) -> Result<(), String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let args = parse_args(args)?;
    let root = repo_root().ok_or("could not locate repo root (Cargo.toml + locales/)")?;
    // ⛔ Nothing flagged is released, from here as from release.yml (the owner's rule
    // *Always legal, always disclosed*; TASK-LEGAL1). Found 2026-12-05: this script built
    // installers without asking the register.
    let register = std::fs::read_to_string(root.join("docs").join("legal-review.md"))
        .map_err(|e| format!("the legal register (docs/legal-review.md) can't be read: {e}"))?;
    let flags = open_flags(&register);
    if !flags.is_empty() {
        return Err(format!(
            "the legal gate: {} open flag(s) in docs/legal-review.md, and nothing is released while one is open: {}",
            flags.len(),
            flags.join("; ")
        ));
    }
    let ui_dir: PathBuf = root.join("apps").join("freally-ui");
    if !ui_dir.is_dir() {
        return Err(format!(
            "expected apps/freally-ui at {}, but it does not exist",
            ui_dir.display()
        ));
    }

    // `unwrap_or` instead of `unwrap_or_else(default_bundles)` — the
    // function-pointer form locks the return lifetime to `'static`,
    // which then forces `args.bundles` to outlive the function. Eager
    // evaluation is fine: `default_bundles()` is a const-fn-equivalent
    // branch over `cfg!` flags.
    let fallback_bundles = default_bundles();
    let bundles = args.bundles.as_deref().unwrap_or(fallback_bundles);

    // pnpm is our contracted package manager (see apps/freally-ui
    // `pnpm-lock.yaml`). If the dev forgot to install it, surfacing
    // "pnpm: command not found" one layer deep is noise — catch it
    // at the door with a specific message.
    let Some(pnpm) = which("pnpm") else {
        return Err(
            "pnpm is required for `xtask release` (install via https://pnpm.io/installation, then retry)"
                .into(),
        );
    };

    let mut cmd = tool_command(&pnpm);
    cmd.current_dir(&ui_dir);
    cmd.arg("tauri").arg("build");
    if let Some(tgt) = args.target.as_deref() {
        cmd.arg("--target").arg(tgt);
    }
    cmd.arg("--bundles").arg(bundles);

    // Ad-hoc codesign on macOS — the dash identity keeps Gatekeeper
    // satisfied without requiring a paid Apple Developer cert. Only
    // set on macOS hosts (or when the target explicitly is darwin);
    // setting it unconditionally on Linux/Windows risks tripping
    // future Tauri logic that reads the var even when not signing.
    let target = args.target.as_deref().unwrap_or("");
    let needs_apple_signing = cfg!(target_os = "macos") || target.contains("darwin");
    if needs_apple_signing {
        cmd.env("APPLE_SIGNING_IDENTITY", "-");
    }
    cmd.stdout(Stdio::inherit()).stderr(Stdio::inherit());

    eprintln!(
        "[xtask release] running: cd {} && pnpm tauri build {}{}--bundles {}{}",
        ui_dir.display(),
        if args.target.is_some() {
            "--target "
        } else {
            ""
        },
        args.target.as_deref().unwrap_or(""),
        bundles,
        if args.dry_run { " (DRY RUN)" } else { "" },
    );
    if args.dry_run {
        return Ok(());
    }

    let status = cmd
        .status()
        .map_err(|e| format!("failed to spawn pnpm tauri build: {e}"))?;
    if !status.success() {
        return Err(format!("pnpm tauri build failed with status {status}"));
    }
    eprintln!("[xtask release] done");
    Ok(())
}

/// The first cell of every register row whose verdict is `flagged`: every Markdown table in
/// `docs/legal-review.md` with a `Verdict` column, read as `scripts/check-legal-flags.mjs`
/// reads it (bold or code marks ignored).
fn open_flags(markdown: &str) -> Vec<String> {
    let cells = |line: &str| -> Vec<String> {
        let t = line.trim();
        let t = t.strip_prefix('|').unwrap_or(t);
        let t = t.strip_suffix('|').unwrap_or(t);
        t.split('|').map(|c| c.trim().to_string()).collect()
    };
    let plain = |cell: &str| cell.replace(['*', '_', '`'], "").trim().to_lowercase();
    let mut flags = Vec::new();
    let mut verdict_at: Option<usize> = None;
    for line in markdown.lines() {
        if !line.trim().starts_with('|') {
            verdict_at = None;
            continue;
        }
        let row = cells(line);
        let Some(at) = verdict_at else {
            verdict_at = Some(
                row.iter()
                    .position(|c| plain(c) == "verdict")
                    .unwrap_or(usize::MAX),
            );
            continue;
        };
        let rule = |c: &String| {
            let c = c.trim_start_matches(':').trim_end_matches(':');
            !c.is_empty() && c.chars().all(|ch| ch == '-')
        };
        if row.iter().all(rule) {
            continue;
        }
        // The verdict's first word decides: "**flagged** (a reason)" is a flag too.
        if row.get(at).is_some_and(|c| {
            plain(c).split(|ch: char| !ch.is_alphanumeric()).next() == Some("flagged")
        }) {
            flags.push(row[0].replace(['*', '`'], ""));
        }
    }
    flags
}

/// Minimal `which` lookup: returns `Some(PathBuf)` if `name` resolves
/// on the process PATH, `None` otherwise. Avoids pulling in the
/// `which` crate just for one probe.
/// A command for the tool `which` found, by that path: on Windows
/// `Command::new("pnpm")` looks only for `pnpm.exe`, and pnpm installs a
/// `.cmd` shim, so the release failed to start (Gemini's review, B-104).
fn tool_command(resolved: &Path) -> Command {
    Command::new(resolved)
}

fn which(name: &str) -> Option<PathBuf> {
    let exts: Vec<String> = if cfg!(windows) {
        env::var("PATHEXT")
            .unwrap_or_else(|_| ".EXE;.CMD;.BAT".into())
            .split(';')
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect()
    } else {
        vec![String::new()]
    };
    let path = env::var_os("PATH")?;
    for dir in env::split_paths(&path) {
        for ext in &exts {
            let candidate = dir.join(format!("{name}{ext}"));
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B-104 (Gemini, 2026-12-01): on Windows `Command::new("pnpm")` looks
    /// only for `pnpm.exe`, while pnpm (like npm) installs a `.cmd` shim:
    /// `which` found it and the release then ran the bare name and failed
    /// to start. The resolved path starts. (npm's shim stands in for
    /// pnpm's; skipped where there is none.)
    #[cfg(windows)]
    #[test]
    fn a_cmd_shim_runs_by_its_resolved_path() {
        let Some(found) = which("npm") else {
            eprintln!("skipping: no npm here");
            return;
        };
        assert!(
            Command::new("npm").arg("--version").output().is_err(),
            "the bare name"
        );
        let ran = tool_command(&found)
            .arg("--version")
            .output()
            .expect("the shim starts");
        assert!(ran.status.success());
    }

    #[test]
    fn parses_default_args() {
        let args = parse_args(Vec::<&str>::new()).unwrap();
        assert!(args.bundles.is_none());
        assert!(args.target.is_none());
        assert!(!args.dry_run);
    }

    #[test]
    fn parses_bundles_and_target() {
        let args = parse_args([
            "--bundles",
            "msi,nsis",
            "--target",
            "x86_64-pc-windows-msvc",
        ])
        .unwrap();
        assert_eq!(args.bundles.as_deref(), Some("msi,nsis"));
        assert_eq!(args.target.as_deref(), Some("x86_64-pc-windows-msvc"));
        assert!(!args.dry_run);
    }

    #[test]
    fn parses_dry_run() {
        let args = parse_args(["--dry-run"]).unwrap();
        assert!(args.dry_run);
    }

    #[test]
    fn rejects_unknown_flag() {
        let err = parse_args(["--no-such-flag"]).unwrap_err();
        assert!(err.contains("unknown flag"), "got {err:?}");
    }

    #[test]
    fn rejects_bundles_without_value() {
        let err = parse_args(["--bundles"]).unwrap_err();
        assert!(err.contains("requires a value"), "got {err:?}");
    }

    /// The release refuses while the register holds a flag, as release.yml's preflight does
    /// (watched red 2026-12-05: `xtask release` never read the register).
    #[test]
    fn a_flagged_row_holds_the_release_and_a_cleared_one_does_not() {
        let register = "| What | Verdict | Why |
|---|---|---|
| **The copy engine** | cleared (own code) | own |
| `A codec` | **flagged** (a live patent) | a live patent |

Text.

| Other | Notes |
|---|---|
| x | flagged |
";
        assert_eq!(open_flags(register), vec!["A codec".to_string()]);
        assert!(
            open_flags(
                "| What | Verdict |
|:--|:-:|
| a | cleared |
| b | changed |
"
            )
            .is_empty()
        );
    }

    /// This repository's own register holds no open flag (else no release is made).
    #[test]
    fn the_register_holds_no_open_flag() {
        let root = repo_root().expect("repo root");
        let register =
            std::fs::read_to_string(root.join("docs").join("legal-review.md")).expect("register");
        assert_eq!(open_flags(&register), Vec::<String>::new());
    }

    #[test]
    fn default_bundles_is_non_empty() {
        assert!(!default_bundles().is_empty());
    }
}
