//! Phase 16 smoke test — free-first packaging guarantee.
//!
//! Every packaging artifact + CI workflow we ship must be reachable
//! without paying for a code-signing certificate, Apple Developer
//! membership, or Azure Trusted Signing subscription. This test is a
//! tripwire: if a future edit silently wires a paid service into
//! `release.yml`, the assertion here fires *before* the tag.
//!
//! The test is deliberately filesystem-only — it doesn't need a
//! Tauri runtime, a webview, or network. It asserts:
//!
//! 1. `.github/workflows/release.yml` exists and, outside YAML comment
//!    lines, never references any of the paid-signing tokens listed
//!    below. Comment lines (`^\s*#`) are allowed — we document the
//!    upgrade path in `docs/SIGNING_UPGRADE.md` and want the
//!    commented-out job blocks to stay readable.
//! 2. `tauri.conf.json` sets `bundle.macOS.signingIdentity = "-"` so
//!    macOS bundles use the free ad-hoc codesign.
//! 3. Every packaging manifest under `packaging/` exists and is
//!    non-empty (winget, Chocolatey, Homebrew cask, Flatpak + appdata,
//!    AUR PKGBUILD).
//! 4. `docs/SIGNING_UPGRADE.md` exists and mentions each of the three
//!    free-first platforms.
//! 5. `xtask release` subcommand is registered in `xtask/src/main.rs`.
//!
//! On failure the assertion prints the offending line/file so the
//! next reader can fix forward without hunting.

use std::fs;
use std::path::{Path, PathBuf};

/// Tokens that imply a paid signing service is being invoked for
/// real (not just documented in comments). These are the tokens any
/// CI upgrade to paid signing would legitimately need; the whole
/// point of Phase 16 is to ship *without* them.
const FORBIDDEN_LIVE_TOKENS: &[&str] = &[
    // Apple Notary / Developer ID
    "APPLE_CERTIFICATE:",
    "APPLE_CERTIFICATE_PASSWORD:",
    "APPLE_APP_SPECIFIC_PASSWORD:",
    "APPLE_TEAM_ID:",
    "APPLE_ID:",
    "DEVELOPER_ID_APPLICATION",
    "notarytool submit",
    // Azure Trusted Signing
    "AZURE_TENANT_ID:",
    "AZURE_CLIENT_ID:",
    "AZURE_CLIENT_SECRET:",
    "Azure/trusted-signing-action",
    // Legacy EV cert workflows
    "WINDOWS_PFX_BASE64:",
    "WINDOWS_PFX_PASSWORD:",
    "signtool.exe sign",
];

fn repo_root() -> PathBuf {
    // CARGO_MANIFEST_DIR points into the UI crate when run via its
    // `[[test]]` registration, so walk up until we find the workspace
    // root (Cargo.toml + locales/ — same marker `xtask` uses).
    let here = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut cur: &Path = &here;
    loop {
        if cur.join("Cargo.toml").is_file() && cur.join("locales").is_dir() {
            return cur.to_path_buf();
        }
        cur = match cur.parent() {
            Some(p) => p,
            None => break,
        };
    }
    panic!(
        "could not locate repo root from CARGO_MANIFEST_DIR={}",
        here.display()
    );
}

fn read_to_string(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display()))
}

/// The privileged helper must be declared as a bundled sidecar.
///
/// It was not, and nothing noticed: `freally-helper` built fine, its
/// own tests passed, and elevation worked from a dev checkout because
/// both binaries land in the same `target/` directory there. Only the
/// shipped installers were broken — they carried `freally-ui` and
/// nothing else, so `elevate::sibling_helper` found no helper beside
/// the executable and every elevated path (elevated-retry on a
/// permission-denied copy, shell-extension install/uninstall, hardware
/// secure-erase) failed in the field with "helper binary not found".
///
/// Asserting on the manifest catches a regression without building an
/// installer: drop the `externalBin` entry and the shipped artifact
/// silently loses the helper again.
#[test]
fn tauri_conf_bundles_the_privileged_helper() {
    let root = repo_root();
    let conf = read_to_string(&root.join("apps/freally-ui/src-tauri/tauri.conf.json"));
    let v: serde_json::Value = serde_json::from_str(&conf).expect("tauri.conf.json parses");

    let external = v["bundle"]["externalBin"]
        .as_array()
        .expect("bundle.externalBin must be declared");
    assert!(
        external
            .iter()
            .filter_map(serde_json::Value::as_str)
            .any(|s| s.ends_with("freally-helper")),
        "the helper must be bundled as a sidecar; got {external:?}"
    );

    // Tauri resolves the entry by appending the target triple, so the
    // declared path must not already carry one, or an extension.
    for entry in external.iter().filter_map(serde_json::Value::as_str) {
        assert!(
            !entry.ends_with(".exe"),
            "externalBin entries are triple-suffixed by Tauri, not spelled out \
             per platform: {entry}"
        );
    }
}

/// Every workflow that builds the app has to stage the sidecar first.
///
/// `--no-bundle` does not skip this: Tauri resolves declared resources
/// before it decides not to bundle, so a build with no staged helper
/// fails outright with "resource path ... does not exist".
#[test]
fn every_build_workflow_stages_the_sidecar() {
    let root = repo_root();
    for wf in ["ci.yml", "release.yml"] {
        let path = root.join(".github").join("workflows").join(wf);
        let text = read_to_string(&path);
        if !text.contains("tauri build") {
            continue;
        }
        assert!(
            text.contains("stage-helper"),
            "{wf} runs `tauri build` but never stages the helper sidecar"
        );
    }

    // The local runner mirrors CI, so it needs the same step.
    let local = read_to_string(&root.join("scripts").join("ci-local.mjs"));
    assert!(
        local.contains("stage-helper"),
        "scripts/ci-local.mjs must stage the helper before `tauri build`"
    );
}

#[test]
fn release_workflow_has_no_live_paid_tokens() {
    let root = repo_root();
    let path = root.join(".github").join("workflows").join("release.yml");
    assert!(
        path.is_file(),
        "missing release workflow at {}",
        path.display()
    );

    let content = read_to_string(&path);
    let mut offenders: Vec<(usize, &str, String)> = Vec::new();
    for (idx, line) in content.lines().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('#') {
            // Commented blocks are documentation, not live config —
            // the whole "upgrade path" story in SIGNING_UPGRADE.md
            // depends on them being readable here.
            continue;
        }
        for token in FORBIDDEN_LIVE_TOKENS {
            if line.contains(token) {
                offenders.push((idx + 1, token, line.to_string()));
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "release.yml contains live references to paid-signing tokens:\n{}",
        offenders
            .iter()
            .map(|(n, t, l)| format!("  line {n}: token `{t}` in `{}`", l.trim()))
            .collect::<Vec<_>>()
            .join("\n"),
    );
}

#[test]
fn release_workflow_runs_on_free_runners() {
    let root = repo_root();
    let path = root.join(".github").join("workflows").join("release.yml");
    let content = read_to_string(&path);
    // Only free GitHub-hosted runner labels are allowed. If a later
    // edit points this workflow at a self-hosted runner (which may
    // cost money or require a paid signing HSM), the assertion here
    // fires before the tag lands.
    let free_runner_labels = [
        "ubuntu-latest",
        "macos-latest",
        "macos-13",
        "macos-14",
        "windows-latest",
    ];
    let mut any_runs_on_line = false;
    for line in content.lines() {
        let trimmed = line.trim_start();
        if !trimmed.starts_with("runs-on:") {
            continue;
        }
        any_runs_on_line = true;
        let has_free = free_runner_labels
            .iter()
            .any(|lbl| trimmed.contains(lbl) || trimmed.contains("matrix."));
        assert!(
            has_free,
            "release.yml `runs-on:` line is not a free GitHub-hosted label: {}",
            trimmed,
        );
    }
    assert!(
        any_runs_on_line,
        "release.yml has no `runs-on:` lines — did the workflow lose its jobs?",
    );
}

#[test]
fn tauri_conf_uses_ad_hoc_codesign() {
    let root = repo_root();
    let path = root
        .join("apps")
        .join("freally-ui")
        .join("src-tauri")
        .join("tauri.conf.json");
    let content = read_to_string(&path);
    assert!(
        content.contains("\"signingIdentity\": \"-\""),
        "tauri.conf.json must set bundle.macOS.signingIdentity to \"-\" (ad-hoc); got:\n{content}"
    );
    // Phase 16 — the updater plugin is wired with the real ed25519
    // (minisign) public key. This guard pins the exact configured
    // pubkey so a stray edit (or a regression back to a placeholder /
    // a foreign key) fails the build rather than shipping a mismatched
    // updater that silently refuses every signed download.
    const UPDATER_PUBKEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEMwNUExOTc5MzUzMzI3RUQKUldUdEp6TTFlUmxhd0dHUURMSGxEcmcwdnV6N2dhQm4wT2xaOFdNcThKTmcxTWpLM2c4OHRyUjgK";
    assert!(
        content.contains(UPDATER_PUBKEY),
        "tauri.conf.json must carry the configured updater pubkey ({UPDATER_PUBKEY}); got:\n{content}"
    );
}

#[test]
fn packaging_manifests_exist_and_are_non_empty() {
    let root = repo_root();
    let required_files: &[&[&str]] = &[
        &["packaging", "README.md"],
        &["packaging", "windows", "winget", "Freally.Freally.yaml"],
        &[
            "packaging",
            "windows",
            "winget",
            "Freally.Freally.locale.en-US.yaml",
        ],
        &[
            "packaging",
            "windows",
            "winget",
            "Freally.Freally.installer.yaml",
        ],
        &["packaging", "windows", "chocolatey", "freally.nuspec"],
        &[
            "packaging",
            "windows",
            "chocolatey",
            "tools",
            "chocolateyinstall.ps1",
        ],
        &["packaging", "macos", "homebrew-cask", "freally.rb"],
        &[
            "packaging",
            "linux",
            "flatpak",
            "com.freallyproducts.file-manager.yml",
        ],
        &[
            "packaging",
            "linux",
            "flatpak",
            "com.freallyproducts.file-manager.appdata.xml",
        ],
        &["packaging", "linux", "aur", "PKGBUILD"],
    ];
    for parts in required_files {
        let mut p = root.clone();
        for seg in *parts {
            p.push(seg);
        }
        assert!(p.is_file(), "missing packaging manifest: {}", p.display());
        let meta = fs::metadata(&p).unwrap_or_else(|e| panic!("stat {}: {e}", p.display()));
        assert!(
            meta.len() > 16,
            "packaging manifest is suspiciously small: {} ({} bytes)",
            p.display(),
            meta.len(),
        );
    }
}

#[test]
fn signing_upgrade_doc_covers_each_platform() {
    // `docs/SIGNING_UPGRADE.md` lives under `.gitignore` alongside the
    // other strategic planning docs (ROADMAP / CHANGELOG / ARCHITECTURE
    // — see `.gitignore` § "Strategic docs kept local-only"). Fresh
    // clones and CI runners won't see it; that's deliberate. When the
    // file *is* on disk (maintainer working copy), the content check
    // below still fires so the upgrade-path story stays honest.
    let root = repo_root();
    let path = root.join("docs").join("SIGNING_UPGRADE.md");
    if !path.is_file() {
        eprintln!(
            "skip signing-upgrade-doc check: {} not present on disk (gitignored)",
            path.display()
        );
        return;
    }
    let content = read_to_string(&path);
    for needle in [
        "Azure Trusted Signing",
        "Apple Developer",
        "GPG_SIGNING_KEY",
        "MiniSign",
        "APPLE_SIGNING_IDENTITY",
    ] {
        assert!(
            content.contains(needle),
            "docs/SIGNING_UPGRADE.md is missing expected section / keyword `{needle}`"
        );
    }
}

#[test]
fn xtask_release_subcommand_wired_up() {
    let root = repo_root();
    let main = read_to_string(&root.join("xtask").join("src").join("main.rs"));
    assert!(
        main.contains("Some(\"release\")"),
        "xtask/src/main.rs must dispatch the `release` subcommand (Phase 16)"
    );
    assert!(
        main.contains("mod release;"),
        "xtask/src/main.rs must `mod release;` the Phase 16 release orchestrator"
    );
}

/// "Report this" (owner, 2026-10-01): both release paths build with the
/// product's bug-report key, and neither prints it. `xtask release` reads
/// `keys["file-manager"].k1` from Freally Bugs' keys file itself (its
/// unit tests pin how); the hosted workflow takes it from its secret into
/// the Tauri build step's environment, and only ever tests whether it is
/// set.
#[test]
fn both_release_paths_carry_the_report_key_and_never_print_it() {
    let root = repo_root();
    let workflow = read_to_string(&root.join(".github").join("workflows").join("release.yml"));
    let live: Vec<&str> = workflow
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .collect();
    let build = live
        .iter()
        .position(|line| line.contains("pnpm tauri build --target"))
        .expect("release.yml runs `pnpm tauri build`");
    let step = live[..build]
        .iter()
        .rposition(|line| line.trim_start().starts_with("- name:"))
        .expect("the Tauri build is a named step");
    assert!(
        live[step..build]
            .iter()
            .any(|line| line.trim() == "FREALLY_REPORT_KEY: ${{ secrets.FREALLY_REPORT_KEY }}"),
        "the Tauri build step must take FREALLY_REPORT_KEY from its secret"
    );
    for line in &live {
        let echoes = line.contains("echo") || line.contains("printf") || line.contains("print(");
        assert!(
            !(echoes && line.contains("$FREALLY_REPORT_KEY")),
            "release.yml must never print the report key: `{}`",
            line.trim()
        );
    }

    let xtask = read_to_string(&root.join("xtask").join("src").join("release.rs"));
    assert!(
        xtask.contains("\"FREALLY_REPORT_KEY\"") && xtask.contains("\"file-manager\""),
        "xtask release must build with keys[\"file-manager\"].k1 as FREALLY_REPORT_KEY"
    );
}

#[test]
fn release_workflow_triggers_only_on_tags_or_manual() {
    let root = repo_root();
    let content = read_to_string(&root.join(".github").join("workflows").join("release.yml"));
    // Either a tag-pattern push trigger or a workflow_dispatch; never
    // a blanket `on: push` that would run the release path on every
    // commit to main (which would burn artifact storage needlessly).
    assert!(
        content.contains("tags: [\"v*.*.*\"]") || content.contains("tags:\n      - \"v*.*.*\""),
        "release.yml must trigger on tag pattern v*.*.*"
    );
    assert!(
        !content.contains("branches: [main]") && !content.contains("branches:\n      - main"),
        "release.yml must NOT trigger on branch push — tags only (plus manual dispatch)"
    );
}

/// The installers' licence text must say exactly what `LICENSE` says.
///
/// `bundle.licenseFile` points at `installer-license.txt` rather than at
/// `LICENSE` because of how Tauri builds the WiX licence dialog: it
/// converts the file to RTF by replacing every newline with `\par`, and
/// the generated RTF sets `\sa200` — ten points of space after every
/// paragraph. `LICENSE` is hard-wrapped at 72 columns, so each wrapped
/// line became its own spaced paragraph and the MSI showed a blank gap
/// after every line. The installer copy carries one unwrapped line per
/// paragraph so the dialog wraps it itself.
///
/// Two files holding the same legal text is a drift hazard, so this
/// asserts the installer copy is exactly `LICENSE` unwrapped. Edit one
/// without the other and this fails, naming the paragraph that differs.
#[test]
fn installer_license_matches_the_repo_license() {
    let root = repo_root();
    let license = read_to_string(&root.join("LICENSE"));
    let installer = read_to_string(&root.join("apps/freally-ui/src-tauri/installer-license.txt"));

    let expected = unwrap_paragraphs(&license);
    let actual: Vec<&str> = installer.lines().filter(|l| !l.trim().is_empty()).collect();

    for (i, (want, got)) in expected.iter().zip(actual.iter()).enumerate() {
        assert_eq!(
            want, got,
            "installer-license.txt paragraph {i} differs from LICENSE\n\
             LICENSE:   {want}\ninstaller: {got}"
        );
    }
    assert_eq!(
        expected.len(),
        actual.len(),
        "installer-license.txt has {} paragraphs, LICENSE unwraps to {}",
        actual.len(),
        expected.len()
    );

    // The whole point of the separate file: no blank lines, because WiX
    // already spaces paragraphs and a blank line would stack on top of it.
    assert!(
        !installer.contains("\n\n"),
        "installer-license.txt must not contain blank lines — WiX adds \\sa200 \
         after every paragraph, so a blank line renders as a doubled gap"
    );
}

/// Join each hard-wrapped block of `LICENSE` into one line. Bullets
/// starting `  * ` begin a new paragraph and absorb their own
/// continuation lines; blank lines separate paragraphs and are dropped.
fn unwrap_paragraphs(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut current = String::new();
    let flush = |current: &mut String, out: &mut Vec<String>| {
        if !current.is_empty() {
            out.push(std::mem::take(current));
        }
    };
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            flush(&mut current, &mut out);
        } else if line.starts_with("  * ") {
            flush(&mut current, &mut out);
            current.push_str("  * ");
            current.push_str(trimmed.trim_start_matches("* "));
        } else if current.is_empty() {
            current.push_str(trimmed);
        } else {
            current.push(' ');
            current.push_str(trimmed);
        }
    }
    flush(&mut current, &mut out);
    out
}
