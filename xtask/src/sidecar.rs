//! Stage the privileged helper as a Tauri sidecar.
//!
//! `freally-helper` is a separate binary that holds every elevated path
//! the UI process must never touch: shell-extension install/uninstall,
//! hardware secure-erase, and elevated-retry on a permission-denied
//! copy. `elevate::sibling_helper` looks for it next to the running
//! executable and refuses to elevate when it is not there.
//!
//! Nothing was putting it there. `tauri.conf.json` declared no
//! `externalBin` and no `resources`, and the release workflow never
//! built the crate, so the shipped installers contained exactly one
//! file — `freally-ui.exe` — and every elevated path failed with
//! "helper binary not found" in the field while working fine from a dev
//! checkout, where the two binaries happen to share `target/debug/`.
//!
//! Tauri resolves `externalBin` entries by appending the target triple,
//! so the file it looks for is
//! `binaries/freally-helper-<triple>[.exe]`. This builds the helper for
//! that triple and puts it there. It is a build input, not a source
//! file: `binaries/` is git-ignored and regenerated on every build.

use std::path::{Path, PathBuf};
use std::process::Command;

/// `cargo run -p xtask -- stage-helper --target <triple>`
///
/// `--target` is required rather than inferred. Every release build
/// passes an explicit `--target` to `tauri build` (the Intel macOS
/// bundle is cross-compiled on an Apple Silicon runner), so guessing
/// the host triple would silently stage the wrong binary for exactly
/// the build that is hardest to notice it in.
pub fn run(args: Vec<String>) -> Result<(), String> {
    let target = parse_target(&args)?;
    let root = workspace_root()?;

    let status = Command::new(cargo())
        .current_dir(&root)
        .args([
            "build",
            "--release",
            "--locked",
            "-p",
            "freally-helper",
            "--bin",
            "freally-helper",
            "--target",
            &target,
        ])
        .status()
        .map_err(|e| format!("could not run cargo build: {e}"))?;
    if !status.success() {
        return Err(format!("cargo build for {target} failed"));
    }

    let exe_suffix = if target.contains("windows") {
        ".exe"
    } else {
        ""
    };
    let built = target_dir(&root)
        .join(&target)
        .join("release")
        .join(format!("freally-helper{exe_suffix}"));
    if !built.is_file() {
        return Err(format!(
            "helper binary missing after a successful build: {}",
            built.display()
        ));
    }

    let dest_dir = root
        .join("apps")
        .join("freally-ui")
        .join("src-tauri")
        .join("binaries");
    std::fs::create_dir_all(&dest_dir)
        .map_err(|e| format!("could not create {}: {e}", dest_dir.display()))?;
    let dest = dest_dir.join(format!("freally-helper-{target}{exe_suffix}"));
    stage_copy(|s, d| std::fs::copy(s, d), &built, &dest)
        .map_err(|e| format!("could not copy helper to {}: {e}", dest.display()))?;

    let bytes = std::fs::metadata(&dest).map(|m| m.len()).unwrap_or(0);
    println!(
        "staged {} ({bytes} bytes) for bundling as a sidecar",
        dest.display()
    );
    if target.contains("windows") {
        stage_shell_extension(&root, &target, &dest_dir)?;
        stage_shell_package(&root, &dest_dir)?;
    }
    Ok(())
}

/// The subject of the key that signs the Windows 11 menu package; the
/// package's `Publisher` must be the same.
const SHELL_PACKAGE_PUBLISHER: &str = "CN=Freally File Manager";

/// The Windows 11 menu package (`windows/shell-package/AppxManifest.xml`):
/// packed with makeappx, signed with the build machine's own key, and
/// staged as `binaries/freally-shell.msix` with its certificate
/// (`freally-shell.cer`) for the app to register beside its install.
///
/// The key lives outside the repo: `FREALLY_SHELL_PFX`, or
/// `%LOCALAPPDATA%\Freally\signing\freally-shell.pfx`, made on first use.
fn stage_shell_package(root: &Path, dest_dir: &Path) -> Result<(), String> {
    let ui = root.join("apps").join("freally-ui").join("src-tauri");
    let layout_src = ui.join("windows").join("shell-package");
    let version = app_version(&ui)?;
    let work = target_dir(root).join("shell-package");
    let _ = std::fs::remove_dir_all(&work);
    let layout = work.join("layout");
    std::fs::create_dir_all(layout.join("Assets")).map_err(|e| e.to_string())?;
    let manifest = std::fs::read_to_string(layout_src.join("AppxManifest.xml"))
        .map_err(|e| format!("could not read the package manifest: {e}"))?
        .replace("@VERSION@", &format!("{version}.0"))
        .replace("@PUBLISHER@", SHELL_PACKAGE_PUBLISHER);
    std::fs::write(layout.join("AppxManifest.xml"), manifest).map_err(|e| e.to_string())?;
    for logo in [
        "StoreLogo.png",
        "Square150x150Logo.png",
        "Square44x44Logo.png",
    ] {
        std::fs::copy(
            ui.join("icons").join(logo),
            layout.join("Assets").join(logo),
        )
        .map_err(|e| format!("could not copy {logo}: {e}"))?;
    }

    let sdk = windows_sdk_bin().ok_or("the Windows SDK (makeappx, signtool) was not found")?;
    let msix = dest_dir.join("freally-shell.msix");
    let _ = std::fs::remove_file(&msix);
    run_tool(
        Command::new(sdk.join("makeappx.exe"))
            .args(["pack", "/o", "/nv", "/d"])
            .arg(&layout)
            .arg("/p")
            .arg(&msix),
        "makeappx",
    )?;

    let pfx = std::env::var_os("FREALLY_SHELL_PFX")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default())
                .join("Freally")
                .join("signing")
                .join("freally-shell.pfx")
        });
    let cer = dest_dir.join("freally-shell.cer");
    // Make the key once (it stays on this machine), and export the
    // certificate the app trusts on the user's PC.
    let script = format!(
        r#"$ErrorActionPreference='Stop'; $pfx='{pfx}'; $pw=ConvertTo-SecureString -String 'freally' -Force -AsPlainText;
if (-not (Test-Path $pfx)) {{
  New-Item -ItemType Directory -Force (Split-Path $pfx) | Out-Null;
  $c=New-SelfSignedCertificate -Type Custom -Subject '{subject}' -KeyUsage DigitalSignature -FriendlyName 'Freally File Manager shell package' -CertStoreLocation Cert:\CurrentUser\My -NotAfter (Get-Date).AddYears(20) -TextExtension @('2.5.29.37={{text}}1.3.6.1.5.5.7.3.3','2.5.29.19={{text}}');
  Export-PfxCertificate -Cert $c -FilePath $pfx -Password $pw | Out-Null;
  Remove-Item ('Cert:\CurrentUser\My\'+$c.Thumbprint)
}};
$x=New-Object System.Security.Cryptography.X509Certificates.X509Certificate2($pfx,'freally');
[IO.File]::WriteAllBytes('{cer}', $x.Export('Cert'))"#,
        pfx = pfx.display(),
        subject = SHELL_PACKAGE_PUBLISHER,
        cer = cer.display(),
    );
    run_tool(
        Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-Command", &script]),
        "the signing key",
    )?;
    run_tool(
        Command::new(sdk.join("signtool.exe"))
            .args(["sign", "/q", "/fd", "SHA256", "/p", "freally", "/f"])
            .arg(&pfx)
            .arg(&msix),
        "signtool",
    )?;
    println!("staged {} (signed) and {}", msix.display(), cer.display());
    Ok(())
}

/// The app's version from `tauri.conf.json` (`1.2.3`).
fn app_version(ui: &Path) -> Result<String, String> {
    let conf = std::fs::read_to_string(ui.join("tauri.conf.json")).map_err(|e| e.to_string())?;
    conf.lines()
        .find_map(|l| {
            let l = l.trim();
            l.strip_prefix("\"version\": \"")
                .and_then(|r| r.split('"').next())
                .map(str::to_string)
        })
        .ok_or_else(|| "no version in tauri.conf.json".to_string())
}

/// The newest Windows SDK's x64 tool folder.
fn windows_sdk_bin() -> Option<PathBuf> {
    let base = PathBuf::from(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let mut versions: Vec<PathBuf> = std::fs::read_dir(&base)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.join("x64").join("makeappx.exe").is_file())
        .collect();
    versions.sort();
    versions.pop().map(|p| p.join("x64"))
}

fn run_tool(cmd: &mut Command, what: &str) -> Result<(), String> {
    let out = cmd
        .output()
        .map_err(|e| format!("could not run {what}: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "{what} failed: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ))
    }
}

/// The Explorer entries' DLL (`freally_shellext.dll`: Copy / Move / Hash
/// with Freally File Manager, the right-drag menu), staged as
/// `binaries/freally_shellext.dll` for `tauri.windows.conf.json` to ship
/// beside the app. Found 2026-11-17: no installer ever carried it, so the
/// context-menu switch failed with "DLL not found" on every install.
fn stage_shell_extension(root: &Path, target: &str, dest_dir: &Path) -> Result<(), String> {
    let status = Command::new(cargo())
        .current_dir(root)
        .args([
            "build",
            "--release",
            "--locked",
            "-p",
            "freally-shellext",
            "--lib",
            "--target",
            target,
        ])
        .status()
        .map_err(|e| format!("could not run cargo build: {e}"))?;
    if !status.success() {
        return Err(format!(
            "cargo build of the shell extension for {target} failed"
        ));
    }
    let built = target_dir(root)
        .join(target)
        .join("release")
        .join("freally_shellext.dll");
    if !built.is_file() {
        return Err(format!(
            "shell extension missing after a successful build: {}",
            built.display()
        ));
    }
    let dest = dest_dir.join("freally_shellext.dll");
    std::fs::copy(&built, &dest).map_err(|e| {
        format!(
            "could not copy the shell extension to {}: {e}",
            dest.display()
        )
    })?;
    println!("staged {} for bundling beside the app", dest.display());
    Ok(())
}

/// `--target <triple>` or `--target=<triple>`, and nothing else.
///
/// Deliberately not a loop: every branch returns on the first
/// argument, so looping would only obscure that this takes exactly one
/// option.
/// The helper into `dest`. `std::fs::copy` also copies its permission bits,
/// which a Windows folder mounted into the Linux container refuses ("Operation
/// not permitted": the local Linux runner, 2026-12-06, a 0-byte file left
/// behind); there the bytes alone are written. Any other error stays an error.
fn stage_copy(
    copy: impl Fn(&Path, &Path) -> std::io::Result<u64>,
    src: &Path,
    dest: &Path,
) -> std::io::Result<u64> {
    match copy(src, dest) {
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            let bytes = std::fs::read(src)?;
            std::fs::write(dest, &bytes)?;
            Ok(bytes.len() as u64)
        }
        other => other,
    }
}

fn parse_target(args: &[String]) -> Result<String, String> {
    let mut it = args.iter();
    let Some(first) = it.next() else {
        return Err("missing --target <rust-target-triple>".to_string());
    };
    if let Some(v) = first.strip_prefix("--target=") {
        return non_empty(v);
    }
    if first == "--target" {
        return non_empty(it.next().map(String::as_str).unwrap_or_default());
    }
    Err(format!("unknown argument `{first}`"))
}

fn non_empty(v: &str) -> Result<String, String> {
    if v.trim().is_empty() {
        Err("--target needs a value".to_string())
    } else {
        Ok(v.trim().to_string())
    }
}

fn cargo() -> String {
    std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string())
}

/// Where cargo actually writes build output.
///
/// Not always `<root>/target`: `CARGO_TARGET_DIR` relocates it, and
/// the Linux parity container sets it to `/target` so the build cache
/// lives in a volume rather than on the bind-mounted source. Assuming
/// the default made staging fail there with "helper binary missing
/// after a successful build" — the build had succeeded, we were just
/// looking in the wrong place. A relative value is resolved against
/// the workspace root, which is where cargo resolves it from too.
fn target_dir(root: &Path) -> PathBuf {
    resolve_target_dir(root, std::env::var_os("CARGO_TARGET_DIR"))
}

/// The path half of [`target_dir`], with the environment passed in.
///
/// Separated so it can be tested directly. Setting `CARGO_TARGET_DIR`
/// from a test would need an `unsafe` block — the workspace denies
/// those — and would leak into whatever else reads it concurrently.
fn resolve_target_dir(root: &Path, configured: Option<std::ffi::OsString>) -> PathBuf {
    match configured {
        Some(v) if !v.is_empty() => {
            let p = PathBuf::from(v);
            if p.is_absolute() { p } else { root.join(p) }
        }
        _ => root.join("target"),
    }
}

/// The workspace root, from this crate's manifest directory.
fn workspace_root() -> Result<PathBuf, String> {
    let manifest = std::env::var("CARGO_MANIFEST_DIR")
        .map_err(|_| "CARGO_MANIFEST_DIR is not set".to_string())?;
    Path::new(&manifest)
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| "xtask manifest has no parent".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(args: &[&str]) -> Vec<String> {
        args.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn target_is_parsed_in_both_spellings() {
        assert_eq!(
            parse_target(&v(&["--target", "x86_64-pc-windows-msvc"])).unwrap(),
            "x86_64-pc-windows-msvc"
        );
        assert_eq!(
            parse_target(&v(&["--target=aarch64-apple-darwin"])).unwrap(),
            "aarch64-apple-darwin"
        );
    }

    /// `CARGO_TARGET_DIR` moves the build output. The Linux parity
    /// container sets it to an absolute path outside the workspace, and
    /// assuming `<root>/target` made staging fail there even though the
    /// build had succeeded.
    #[test]
    fn target_dir_follows_cargo_target_dir() {
        let root = Path::new("/work");
        let os = |s: &str| Some(std::ffi::OsString::from(s));

        assert_eq!(
            resolve_target_dir(root, None),
            root.join("target"),
            "default layout"
        );
        assert_eq!(
            resolve_target_dir(root, os("")),
            root.join("target"),
            "an empty override is not an override"
        );
        assert_eq!(
            resolve_target_dir(root, os("/target")),
            PathBuf::from("/target"),
            "an absolute override is used as-is"
        );
        assert_eq!(
            resolve_target_dir(root, os("build-out")),
            root.join("build-out"),
            "a relative override resolves against the workspace root"
        );
    }

    /// Guessing the host triple would stage the wrong binary for the
    /// cross-compiled Intel macOS bundle, which is the build least
    /// likely to have anyone notice.
    #[test]
    fn a_refused_copy_writes_the_bytes_alone() {
        let dir = tempfile::tempdir().unwrap();
        let (src, dest) = (dir.path().join("helper"), dir.path().join("staged"));
        std::fs::write(&src, b"the helper").unwrap();
        fn refused(_: &Path, _: &Path) -> std::io::Result<u64> {
            Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied))
        }
        assert_eq!(stage_copy(refused, &src, &dest).unwrap(), 10);
        assert_eq!(std::fs::read(&dest).unwrap(), b"the helper");
        // Any other failure is still a failure.
        fn missing(_: &Path, _: &Path) -> std::io::Result<u64> {
            Err(std::io::Error::from(std::io::ErrorKind::NotFound))
        }
        assert!(stage_copy(missing, &src, &dest).is_err());
    }

    #[test]
    fn a_missing_target_is_an_error_not_a_guess() {
        assert!(parse_target(&[]).is_err());
        assert!(parse_target(&v(&["--target"])).is_err());
        assert!(parse_target(&v(&["--target="])).is_err());
        assert!(parse_target(&v(&["--wat", "x"])).is_err());
    }
}
