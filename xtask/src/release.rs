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
//!
//! ⛔ **The release carries the report key** (owner, 2026-10-01;
//! `apps/freally-ui/src-tauri/src/report.rs`): `keys["file-manager"].k1`
//! from `~/.freally-bugs/keys.json` (made by Freally Bugs' `deploy.py`)
//! goes into the build's environment as `FREALLY_REPORT_KEY`, which
//! `report::build_key` reads at compile time. It is never printed, never
//! an argument, and never written into the repository or a log. Without
//! the file the app is built without a key — it offers no Report button
//! and keeps no crash to report — and this says so, loudly. The gates
//! (`scripts/ci-local.mjs`, CI) build without it, and a stray
//! `FREALLY_REPORT_KEY` in the shell never decides what a release carries.
//! This is Freally Flipcopy's `scripts/release-local.mjs` key handling
//! (`reportKey` / `buildEnv`), with this product's key.

use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::repo_root;

/// This product's slug in Freally Bugs' keys file: `keys["file-manager"]`.
const REPORT_PRODUCT: &str = "file-manager";

/// The variable `report::build_key` reads at compile time (`option_env!`).
const REPORT_KEY_VAR: &str = "FREALLY_REPORT_KEY";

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
    if which("pnpm").is_none() {
        return Err(
            "pnpm is required for `xtask release` (install via https://pnpm.io/installation, then retry)"
                .into(),
        );
    }

    // The report key — said loudly when there is none, never printed.
    let report = keys_file()
        .ok_or_else(|| "no home folder to find .freally-bugs/keys.json in".to_string())
        .and_then(|file| report_key(&file));
    match &report {
        Ok(_) => eprintln!(
            "[xtask release] the report key (keys[\"{REPORT_PRODUCT}\"].k1) goes into this release build"
        ),
        Err(why) => {
            eprintln!();
            eprintln!("[xtask release] ⚠⚠⚠ NO REPORT KEY — {why}.");
            eprintln!(
                "[xtask release] ⚠⚠⚠ This build is made WITHOUT one: it offers no Report button and keeps no crash to report."
            );
            eprintln!();
        }
    }

    let mut cmd = tauri_build(
        &ui_dir,
        args.target.as_deref(),
        bundles,
        report.as_deref().ok(),
    );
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

/// The release build: `pnpm tauri build` in `ui_dir`, carrying
/// `report_key` as `FREALLY_REPORT_KEY` — or, without one, with the
/// variable removed, so a stray one from the shell never decides what a
/// release carries. ⛔ The key goes into the child's environment only:
/// never an argument, never printed.
fn tauri_build(
    ui_dir: &Path,
    target: Option<&str>,
    bundles: &str,
    report_key: Option<&str>,
) -> Command {
    let mut cmd = Command::new("pnpm");
    cmd.current_dir(ui_dir);
    cmd.arg("tauri").arg("build");
    if let Some(tgt) = target {
        cmd.arg("--target").arg(tgt);
    }
    cmd.arg("--bundles").arg(bundles);
    match report_key {
        Some(key) => cmd.env(REPORT_KEY_VAR, key),
        None => cmd.env_remove(REPORT_KEY_VAR),
    };

    // Ad-hoc codesign on macOS — the dash identity keeps Gatekeeper
    // satisfied without requiring a paid Apple Developer cert. Only
    // set on macOS hosts (or when the target explicitly is darwin);
    // setting it unconditionally on Linux/Windows risks tripping
    // future Tauri logic that reads the var even when not signing.
    let needs_apple_signing =
        cfg!(target_os = "macos") || target.is_some_and(|tgt| tgt.contains("darwin"));
    if needs_apple_signing {
        cmd.env("APPLE_SIGNING_IDENTITY", "-");
    }
    cmd
}

/// Where Freally Bugs (`deploy.py`) keeps the products' report keys:
/// `~/.freally-bugs/keys.json`.
fn keys_file() -> Option<PathBuf> {
    env::var_os("USERPROFILE")
        .or_else(|| env::var_os("HOME"))
        .map(|home| PathBuf::from(home).join(".freally-bugs").join("keys.json"))
}

/// This product's report key from `file`, as `FREALLY_REPORT_KEY` takes
/// it (`k1:<64 hex>`), or why not. ⛔ The why names the file and never its
/// contents: a JSON parse error quotes the text it choked on.
fn report_key(file: &Path) -> Result<String, String> {
    let unreadable = || format!("{} could not be read", file.display());
    let text = fs::read_to_string(file).map_err(|_| unreadable())?;
    let keys: serde_json::Value = serde_json::from_str(&text).map_err(|_| unreadable())?;
    match keys
        .pointer(&format!("/keys/{REPORT_PRODUCT}/k1"))
        .and_then(serde_json::Value::as_str)
    {
        Some(hex) if hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()) => {
            Ok(format!("k1:{hex}"))
        }
        _ => Err(format!(
            "{} has no keys[\"{REPORT_PRODUCT}\"].k1 of 64 hex characters",
            file.display()
        )),
    }
}

/// Minimal `which` lookup: returns `Some(PathBuf)` if `name` resolves
/// on the process PATH, `None` otherwise. Avoids pulling in the
/// `which` crate just for one probe.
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

    #[test]
    fn default_bundles_is_non_empty() {
        assert!(!default_bundles().is_empty());
    }

    // ⛔ Owner, 2026-10-01: a release carries the product's report key —
    // read from Freally Bugs' keys file, into the build's environment only,
    // never printed.

    /// `report_key` of a keys file holding `text` (or none at all).
    fn key_of(text: Option<&str>) -> Result<String, String> {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("keys.json");
        if let Some(text) = text {
            fs::write(&file, text).unwrap();
        }
        report_key(&file)
    }

    #[test]
    fn the_report_key_is_the_files_file_manager_k1() {
        let hex = "ab".repeat(32);
        let keys = format!(
            r#"{{"keys": {{"flipcopy": {{"k1": "{}"}}, "file-manager": {{"k1": "{hex}"}}}}}}"#,
            "cd".repeat(32)
        );
        assert_eq!(key_of(Some(&keys)), Ok(format!("k1:{hex}")));
    }

    #[test]
    fn the_report_key_is_never_another_products() {
        let hex = "ab".repeat(32);
        let keys = format!(
            r#"{{"keys": {{"flipcopy": {{"k1": "{hex}"}}, "midi-master": {{"k1": "{hex}"}}}}}}"#
        );
        assert!(key_of(Some(&keys)).is_err());
    }

    #[test]
    fn no_report_key_says_why_without_quoting_the_file() {
        let hex = "ab".repeat(32);
        let damaged = format!(r#"{{"keys": {{"file-manager": {{"k1": "{hex}""#);
        let not_hex = r#"{"keys": {"file-manager": {"k1": "not hex"}}}"#;
        let short = format!(r#"{{"keys": {{"file-manager": {{"k1": "{}"}}}}}}"#, &hex[..62]);
        for text in [
            None,
            Some(damaged.as_str()),
            Some(r#"{"keys": {}}"#),
            Some(not_hex),
            Some(short.as_str()),
        ] {
            let why = key_of(text).unwrap_err();
            assert!(why.contains("keys.json"), "{why}");
            assert!(!why.contains(&hex[..62]), "the file's contents leaked: {why}");
        }
    }

    #[test]
    fn the_key_goes_into_the_builds_environment_only() {
        let hex = "ab".repeat(32);
        let key = format!("k1:{hex}");
        let keyed = tauri_build(Path::new("."), None, "msi,nsis", Some(&key));
        assert!(
            keyed
                .get_envs()
                .any(|(name, value)| name == REPORT_KEY_VAR && value == Some(OsStr::new(&key))),
            "the build carries the key"
        );
        assert!(
            keyed
                .get_args()
                .all(|arg| !arg.to_string_lossy().contains(&hex)),
            "never an argument"
        );

        // ⛔ a build without a key removes a stray one from the shell
        let keyless = tauri_build(Path::new("."), None, "msi,nsis", None);
        assert!(
            keyless
                .get_envs()
                .any(|(name, value)| name == REPORT_KEY_VAR && value.is_none()),
            "a stray FREALLY_REPORT_KEY never decides what a release carries"
        );
    }
}
