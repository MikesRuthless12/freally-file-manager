//! Per-request handler — translates a `Request` into a
//! `Response`. Pure-Rust + `#![forbid(unsafe_code)]`-clean (the
//! lib already declares this); the actual elevated work
//! (`std::fs::copy` for elevated retry, `RegSetKeyValueW` for
//! shell-extension install) runs through std-only surfaces. When
//! the OS surface itself needs unsafe (e.g. NVMe Sanitize ioctl
//! for `HardwareErase`), the handler returns a typed
//! "unavailable" response and lets the caller fall through —
//! Phase 44 wires the actual ioctls behind a separate feature
//! gate.
//!
//! The handler is deliberately stateless. Per-session bookkeeping
//! (which shell extensions the helper installed during this
//! session, etc.) lives one layer up in the binary
//! (`bin/helper.rs`) so this module is unit-testable without a
//! pipe.

use freally_core::safety::no_follow_open_flags;
use freally_core::validate_path_no_traversal;

use crate::capability::{Capability, check};
use crate::rpc::{Request, Response, ShellExtensionKind};

/// Dispatch a single request. Returns the response the binary
/// will write back over the pipe.
pub fn handle_request(request: &Request, granted: &[Capability]) -> Response {
    // Phase 17a — every path-typed request gets a lexical traversal
    // guard before the handler dispatches. The IPC layer in the
    // main app already gates input, but defence-in-depth: never
    // trust a path arriving from an external process, even one we
    // spawned ourselves.
    if let Some(off) = path_to_validate(request)
        && let Err(err) = validate_path_no_traversal(off)
    {
        return Response::PathRejected {
            offending: off.to_path_buf(),
            localized_key: err.localized_key().to_string(),
        };
    }

    // Capability gate.
    if let Err(e) = check(request, granted) {
        return Response::CapabilityDenied { reason: e.reason() };
    }

    match request {
        Request::Hello { version } => {
            if *version == crate::rpc::PROTOCOL_VERSION {
                match session_id() {
                    Ok(sid) => Response::HelloOk {
                        version: crate::rpc::PROTOCOL_VERSION,
                        session_id: sid,
                    },
                    Err(e) => Response::Failed {
                        localized_key: "err-randomness-unavailable".to_string(),
                        message: format!("session-id mint failed: {e}"),
                    },
                }
            } else {
                Response::ProtocolMismatch {
                    helper_version: crate::rpc::PROTOCOL_VERSION,
                    caller_version: *version,
                }
            }
        }
        Request::ProveRoot { dir, nonce } => prove_root(dir, nonce),
        Request::Shutdown => Response::ShuttingDown,
        Request::ElevatedRetry { src, dst } => handle_elevated_retry(src, dst),
        Request::InstallShellExtension { target } => handle_install_shell_extension(*target),
        Request::UninstallShellExtension { target } => handle_uninstall_shell_extension(*target),
        Request::HardwareErase { device } => Response::HardwareEraseUnavailable {
            reason: format!(
                "Phase 44 will wire the per-OS ioctls (NVMe Sanitize / OPAL Crypto Erase / \
                 ATA Secure Erase) for {}. Until then, use Clear-method shred + FDE \
                 rotation — see docs/SECURITY.md § Phase 4 for the workflow.",
                device.display()
            ),
        },
        Request::GrantCapabilities { .. } => {
            // The binary's run-loop handles this special-cased
            // because it mutates per-session state. If a caller
            // ever routes a GrantCapabilities through the
            // stateless `handle_request` directly, surface a
            // typed `Failed` rather than panicking — the request
            // shape is valid, the call site is wrong.
            Response::Failed {
                localized_key: "err-helper-grant-out-of-band".to_string(),
                message: "GrantCapabilities must be handled by the helper binary's run-loop, \
                          not the stateless handle_request entry point"
                    .to_string(),
            }
        }
    }
}

#[cfg(unix)]
fn prove_root(dir: &std::path::Path, nonce: &str) -> Response {
    match crate::root_proof::write_proof(dir, nonce) {
        Ok(()) => Response::RootProven,
        Err(message) => Response::Failed {
            localized_key: "err-helper-root-proof".to_string(),
            message,
        },
    }
}

/// Windows needs no proof: its pipe admits administrators only.
#[cfg(not(unix))]
fn prove_root(_dir: &std::path::Path, _nonce: &str) -> Response {
    Response::Failed {
        localized_key: "err-helper-root-proof".to_string(),
        message: "a root proof is asked for on Linux and macOS only".to_string(),
    }
}

fn path_to_validate(req: &Request) -> Option<&std::path::Path> {
    match req {
        Request::ProveRoot { dir, .. } => Some(dir.as_path()),
        Request::ElevatedRetry { src, .. } => Some(src.as_path()),
        Request::HardwareErase { device } => Some(device.as_path()),
        _ => None,
    }
}

fn handle_elevated_retry(src: &std::path::Path, dst: &std::path::Path) -> Response {
    // Phase 17a — re-validate dst (the path-to-validate helper
    // returns src; dst gets its own pass).
    if let Err(err) = validate_path_no_traversal(dst) {
        return Response::PathRejected {
            offending: dst.to_path_buf(),
            localized_key: err.localized_key().to_string(),
        };
    }

    // Phase 17c — refuse to follow a symlink at `src`. `std::fs::copy`
    // would silently follow whatever the link points at, which under
    // an elevated token means an attacker who can swap `src` for a
    // symlink between the unprivileged main app's path validation and
    // the helper's copy can read any file the elevated token can. Open
    // src with O_NOFOLLOW (Unix) / FILE_FLAG_OPEN_REPARSE_POINT
    // (Windows), then byte-copy into dst.
    match copy_no_follow(src, dst) {
        Ok(bytes) => Response::ElevatedRetryOk { bytes },
        Err(e) => {
            let key = if freally_core::safety::is_no_follow_rejection(&e) {
                "err-path-escape"
            } else {
                match e.kind() {
                    std::io::ErrorKind::PermissionDenied => "err-permission-denied",
                    std::io::ErrorKind::NotFound => "err-not-found",
                    _ => "err-io-other",
                }
            };
            Response::ElevatedRetryFailed {
                localized_key: key.to_string(),
                message: e.to_string(),
            }
        }
    }
}

/// Open both `src` and `dst` with the platform's no-follow flag set,
/// then stream src's bytes into dst. Returns the number of bytes
/// copied. Refuses to follow a symlink at *either* end so an
/// attacker who races a symlink onto the destination path between
/// the caller's lexical validation and this open can't redirect an
/// elevated write to a victim file (e.g. `/etc/sudoers`,
/// `C:\Windows\System32\drivers\etc\hosts`). The src side closes the
/// equivalent read-redirect race.
///
/// The helper runs elevated, so this is a privilege boundary: no link
/// anywhere on either path, not only at its last part (S-4).
fn copy_no_follow(src: &std::path::Path, dst: &std::path::Path) -> std::io::Result<u64> {
    use std::io::{Read, Write};

    let flags = no_follow_open_flags();
    let mut src_opts = std::fs::OpenOptions::new();
    src_opts.read(true);
    let mut dst_opts = std::fs::OpenOptions::new();
    // ⛔ Never truncated at the open: a redirected open would already have
    // emptied the file it reached. Emptied only once it is confirmed (S-4).
    dst_opts.write(true).create(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        src_opts.custom_flags(flags as i32);
        dst_opts.custom_flags(flags as i32);
        // A new copy is the owner's alone, never the umask's 0644 (S-4).
        dst_opts.mode(0o600);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        src_opts.custom_flags(flags);
        dst_opts.custom_flags(flags);
    }
    // ⛔ S-4 (Gemini's review; critical): the no-follow flag guards only the
    // last part of a path. No part above it may be a link either: refused
    // before anything is opened, and each open handle checked after, so a
    // link swapped in between is caught too.
    refuse_links_above(src)?;
    refuse_links_above(dst)?;
    let mut sf = src_opts.open(src)?;
    confirm_opened(&sf, src)?;
    let mut df = dst_opts.open(dst)?;
    confirm_opened(&df, dst)?;
    df.set_len(0)?;
    let mut buf = [0u8; 64 * 1024];
    let mut total: u64 = 0;
    loop {
        let n = sf.read(&mut buf)?;
        if n == 0 {
            break;
        }
        df.write_all(&buf[..n])?;
        total = total.saturating_add(n as u64);
    }
    df.flush()?;
    Ok(total)
}

/// The error a refused link is reported as: the no-follow rejection
/// (`err-path-escape`), as the open's own flag reports one.
fn link_refused() -> std::io::Error {
    #[cfg(windows)]
    return std::io::Error::from_raw_os_error(1920); // ERROR_CANT_ACCESS_FILE
    #[cfg(target_os = "linux")]
    return std::io::Error::from_raw_os_error(40); // ELOOP
    #[cfg(not(any(windows, target_os = "linux")))]
    return std::io::Error::from_raw_os_error(62); // ELOOP on Apple and the BSDs
}

/// Refuses `path` when any folder above it is a link: a symlink, or on
/// Windows a junction (`is_symlink` is true for both there, and false for a
/// reparse point that redirects nowhere, a cloud file's placeholder). A
/// folder that does not exist yet is passed over: the open reports it.
fn refuse_links_above(path: &std::path::Path) -> std::io::Result<()> {
    for folder in path.ancestors().skip(1) {
        if folder.as_os_str().is_empty() {
            break;
        }
        let Ok(meta) = std::fs::symlink_metadata(folder) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            return Err(link_refused());
        }
    }
    Ok(())
}

/// Confirms an open file is the one asked for: not itself a link, and, on
/// Windows, at exactly the path asked for once every link was followed (a
/// junction swapped in above it after `refuse_links_above` is caught here).
fn confirm_opened(file: &std::fs::File, asked: &std::path::Path) -> std::io::Result<()> {
    if file.metadata()?.file_type().is_symlink() {
        return Err(link_refused());
    }
    #[cfg(windows)]
    {
        let real = freally_platform::final_path::final_path_of(file)?;
        let asked = std::path::absolute(asked)?;
        // Compared plain: `\\?\` (a long path's form) and `\\?\UNC\` off,
        // one kind of slash, one case (NTFS's own names are not case-kept).
        let plain = |p: &std::path::Path| {
            let s = p.to_string_lossy().replace('/', "\\");
            let s = match (s.strip_prefix(r"\\?\UNC\"), s.strip_prefix(r"\\?\")) {
                (Some(unc), _) => format!(r"\\{unc}"),
                (None, Some(local)) => local.to_string(),
                (None, None) => s,
            };
            s.to_lowercase()
        };
        if plain(&real) != plain(&asked) {
            return Err(link_refused());
        }
    }
    #[cfg(not(windows))]
    let _ = asked;
    Ok(())
}

fn handle_install_shell_extension(target: ShellExtensionKind) -> Response {
    if !target.is_native_to_current_host() {
        return Response::ShellExtensionUnsupported {
            target,
            reason: format!(
                "{} is not a native shell extension for {} — refused at the helper",
                target.wire_label(),
                std::env::consts::OS
            ),
        };
    }
    // The per-OS body fills (Windows `RegCreateKeyExW` against HKLM,
    // macOS plist write under `/Library/PreferencePanes/`, Linux
    // symlink into the distro's extensions dir) are not yet
    // implemented. Returning `ShellExtensionInstalled` here would lie
    // to the caller — the UI would flip to "installed" while the
    // registry/plist/symlink remained absent. Surface as
    // `ShellExtensionUnsupported` with a clear "scaffold" reason so
    // the caller treats it as a no-op until the body fill lands.
    Response::ShellExtensionUnsupported {
        target,
        reason: format!(
            "{} install scaffolded but not yet implemented — the per-OS body fill (Phase 17d follow-up) lands alongside the shell-extension manifest changes in `crates/freally-shellext/`",
            target.wire_label()
        ),
    }
}

fn handle_uninstall_shell_extension(target: ShellExtensionKind) -> Response {
    if !target.is_native_to_current_host() {
        return Response::ShellExtensionUnsupported {
            target,
            reason: format!(
                "{} is not a native shell extension for {} — refused at the helper",
                target.wire_label(),
                std::env::consts::OS
            ),
        };
    }
    // Symmetric with install — until the per-OS body fill lands the
    // helper cannot honestly claim to have uninstalled anything.
    Response::ShellExtensionUnsupported {
        target,
        reason: format!(
            "{} uninstall scaffolded but not yet implemented — the per-OS body fill (Phase 17d follow-up) lands alongside `crates/freally-shellext/`",
            target.wire_label()
        ),
    }
}

fn session_id() -> Result<String, std::io::Error> {
    let mut bytes = [0u8; 16];
    // Phase 17d — fail closed when CSPRNG entropy is unavailable.
    // The previous fallback synthesised a `ts-{nanos}` id from the
    // wall clock, giving an attacker who can observe (or roughly
    // approximate) the time-of-spawn a directly-guessable session
    // token. If a future caller branches replay-protection or
    // capability-correlation on the session id, that fallback
    // becomes a forgery primitive against an elevated helper.
    getrandom::fill(&mut bytes)
        .map_err(|e| std::io::Error::other(format!("getrandom failed: {e}")))?;
    Ok(hex::encode(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// ⛔ S-4 (Gemini's review, 2026-12-01; critical): the elevated copy
    /// refused a link only at the path's last part, so a junction above it
    /// redirected an elevated read or write anywhere on the disk.
    #[cfg(windows)]
    /// A temporary folder with no link or junction anywhere above it: these
    /// tests make their own junctions, and S-4's "no link anywhere on either
    /// path" refuses a base that already has one. GitHub's Windows runner's
    /// temp folder does (OS error 1920, found 2026-12-05), so the base is the
    /// build tree's own `target/helper-test-tmp`.
    fn plain_tempdir() -> tempfile::TempDir {
        // The workspace's own target folder, named without `..` (the helper
        // refuses a parent step anywhere in a path).
        let workspace = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(std::path::Path::parent)
            .unwrap();
        let base = workspace.join("target").join("helper-test-tmp");
        std::fs::create_dir_all(&base).unwrap();
        tempfile::tempdir_in(&base).unwrap()
    }

    #[test]
    fn the_elevated_copy_refuses_a_junction_above_either_end() {
        let tmp = plain_tempdir();
        let real = tmp.path().join("real");
        std::fs::create_dir(&real).unwrap();
        std::fs::write(real.join("victim.txt"), b"keep me").unwrap();
        let link = tmp.path().join("link");
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&link)
            .arg(&real)
            .output()
            .unwrap();
        assert!(made.status.success(), "the test's junction was made");
        let src = tmp.path().join("src.txt");
        std::fs::write(&src, b"new bytes").unwrap();

        // A write through the junction: refused, the victim untouched, nothing new made there.
        let err = copy_no_follow(&src, &link.join("victim.txt")).unwrap_err();
        assert!(freally_core::safety::is_no_follow_rejection(&err), "{err}");
        assert_eq!(std::fs::read(real.join("victim.txt")).unwrap(), b"keep me");
        let err = copy_no_follow(&src, &link.join("planted.txt")).unwrap_err();
        assert!(freally_core::safety::is_no_follow_rejection(&err), "{err}");
        assert!(
            !real.join("planted.txt").exists(),
            "no file made through the junction"
        );
        // A read through the junction: refused.
        let err =
            copy_no_follow(&link.join("victim.txt"), &tmp.path().join("out.txt")).unwrap_err();
        assert!(freally_core::safety::is_no_follow_rejection(&err), "{err}");
        // A plain copy still works, over an existing file too.
        let plain = tmp.path().join("plain.txt");
        assert_eq!(copy_no_follow(&src, &plain).unwrap(), 9);
        std::fs::write(&plain, b"a longer old file").unwrap();
        assert_eq!(copy_no_follow(&src, &plain).unwrap(), 9);
        assert_eq!(std::fs::read(&plain).unwrap(), b"new bytes");
        // A long-path form of the same path (`\\?\C:\…`, as the app's long
        // paths pass them) is the same file, not a redirect.
        let verbatim = PathBuf::from(format!(r"\\?\{}", plain.display()));
        assert_eq!(copy_no_follow(&src, &verbatim).unwrap(), 9);
    }

    fn all_caps() -> Vec<Capability> {
        vec![
            Capability::Lifecycle,
            Capability::ElevatedRetry,
            Capability::ShellExtension,
            Capability::HardwareErase,
        ]
    }

    #[test]
    fn hello_with_correct_version_returns_hello_ok() {
        let r = handle_request(
            &Request::Hello {
                version: crate::rpc::PROTOCOL_VERSION,
            },
            &all_caps(),
        );
        match r {
            Response::HelloOk { version, .. } => assert_eq!(version, crate::rpc::PROTOCOL_VERSION),
            other => panic!("expected HelloOk, got {other:?}"),
        }
    }

    #[test]
    fn hello_with_wrong_version_returns_protocol_mismatch() {
        let r = handle_request(&Request::Hello { version: 9999 }, &all_caps());
        assert!(matches!(r, Response::ProtocolMismatch { .. }));
    }

    #[test]
    fn shutdown_is_acknowledged() {
        let r = handle_request(&Request::Shutdown, &all_caps());
        assert_eq!(r, Response::ShuttingDown);
    }

    #[test]
    fn capability_denied_for_request_without_grant() {
        let r = handle_request(
            &Request::ElevatedRetry {
                src: PathBuf::from("/a"),
                dst: PathBuf::from("/b"),
            },
            &[],
        );
        assert!(matches!(r, Response::CapabilityDenied { .. }));
    }

    #[test]
    fn traversal_path_rejected_before_capability_check() {
        // Even with full caps, a traversal-laden request fails at
        // the Phase 17a gate.
        let r = handle_request(
            &Request::ElevatedRetry {
                src: PathBuf::from("foo/../etc/passwd"),
                dst: PathBuf::from("/tmp/dst"),
            },
            &all_caps(),
        );
        match r {
            Response::PathRejected { localized_key, .. } => {
                assert_eq!(localized_key, "err-path-escape");
            }
            other => panic!("expected PathRejected, got {other:?}"),
        }
    }

    #[test]
    fn hardware_erase_returns_unavailable_with_pointer() {
        let r = handle_request(
            &Request::HardwareErase {
                device: PathBuf::from("/dev/nvme0n1"),
            },
            &all_caps(),
        );
        match r {
            Response::HardwareEraseUnavailable { reason } => {
                assert!(reason.contains("Phase 44"));
                assert!(reason.contains("FDE rotation") || reason.contains("Clear"));
            }
            other => panic!("expected HardwareEraseUnavailable, got {other:?}"),
        }
    }

    #[test]
    fn install_unsupported_kind_for_host_surfaces_unsupported() {
        // A Windows host asked to install the macOS Finder Sync
        // bundle should refuse rather than pretending to succeed.
        #[cfg(not(target_os = "macos"))]
        {
            let r = handle_request(
                &Request::InstallShellExtension {
                    target: ShellExtensionKind::MacosFinderSync,
                },
                &all_caps(),
            );
            assert!(matches!(r, Response::ShellExtensionUnsupported { .. }));
        }
    }

    #[test]
    fn elevated_retry_round_trips_a_real_file() {
        let dir = plain_tempdir();
        let src = dir.path().join("src.bin");
        let dst = dir.path().join("dst.bin");
        std::fs::write(&src, b"hello").unwrap();
        let r = handle_request(
            &Request::ElevatedRetry {
                src,
                dst: dst.clone(),
            },
            &all_caps(),
        );
        match r {
            Response::ElevatedRetryOk { bytes } => assert_eq!(bytes, 5),
            other => panic!("expected ElevatedRetryOk, got {other:?}"),
        }
        assert_eq!(std::fs::read(&dst).unwrap(), b"hello");
    }
}
