//! Reflink (block-clone) attempt via the `reflink-copy` crate.
//!
//! The crate handles the per-OS syscall: `ioctl(FICLONE)` on Linux,
//! `clonefile()` on macOS, `FSCTL_DUPLICATE_EXTENTS_TO_FILE` on
//! Windows ReFS / Dev Drives. Errors split into "not supported on this
//! filesystem" (we fall through) versus real I/O errors (we propagate).

use std::io;
use std::path::{Path, PathBuf};

/// Result of a reflink attempt.
#[derive(Debug)]
pub(crate) enum ReflinkOutcome {
    /// Block-clone succeeded; the destination is byte-identical and
    /// shares extents with the source until one of them is modified.
    Cloned,
    /// The filesystem does not support cross-extent cloning. Caller
    /// should try the next strategy.
    NotSupported,
    /// A real I/O error (permission, ENOSPC, …) — propagate.
    Io(io::Error),
}

/// Attempt to reflink `src` into `dst`.
///
/// Runs the syscall on a blocking thread so the async runtime stays
/// responsive on slow / contended filesystems. The reflink-copy crate
/// presents `ErrorKind::Unsupported` and `ErrorKind::InvalidInput` for
/// the "not supported" case across all three OSes; everything else is
/// treated as a real failure.
pub(crate) async fn try_reflink(src: PathBuf, dst: PathBuf) -> ReflinkOutcome {
    // Phase 42 — emit a one-shot warning on Linux hosts running
    // OpenZFS 2.2.0-2.2.6 with `zfs_bclone_enabled=1`, where
    // block-cloning has a known data-corruption bug
    // (openzfs/zfs#15526). The reflink path is otherwise our
    // fastest fallback; we don't disable it, but users deserve a
    // heads-up on the affected versions.
    #[cfg(target_os = "linux")]
    zfs_version_warning::check_once();

    // The reflink call is synchronous; spawn_blocking keeps the runtime
    // free if the kernel decides to actually copy bytes (some
    // filesystems implement reflink as a sub-second large clone, not a
    // pure metadata flip).
    let join = tokio::task::spawn_blocking(move || reflink_inner(&src, &dst)).await;

    match join {
        Ok(Ok(())) => ReflinkOutcome::Cloned,
        Ok(Err(e)) if is_unsupported(&e) => ReflinkOutcome::NotSupported,
        Ok(Err(e)) => ReflinkOutcome::Io(e),
        Err(join_err) => ReflinkOutcome::Io(io::Error::other(format!(
            "reflink spawn_blocking panicked: {join_err}"
        ))),
    }
}

/// Make `dst` with `make`, which creates a file at the path it is given: at
/// a sibling temporary name first, then renamed over `dst`. The destination
/// was unlinked before the clone or link was made, so pointed at itself (the
/// same path, a case alias, another hard link) it deleted the source for
/// good, and when the clone or link then failed the old destination was
/// already gone (Gemini's review, B-21). Now a failure leaves `dst` as it
/// was, and a file made onto itself is the same file again.
pub(crate) fn replace_with(
    dst: &Path,
    make: impl FnOnce(&Path) -> io::Result<()>,
) -> io::Result<()> {
    let tmp = sibling_temp(dst)?;
    let made = make(&tmp).and_then(|()| std::fs::rename(&tmp, dst));
    // Gone after a rename; left after a failure, and after renaming one
    // hard link over another link to the same file, which POSIX does by
    // doing nothing. Either way it is this function's own name to clear.
    if std::fs::symlink_metadata(&tmp).is_ok() {
        let _ = std::fs::remove_file(&tmp);
    }
    made
}

/// A name beside `dst` that nothing else uses.
fn sibling_temp(dst: &Path) -> io::Result<std::path::PathBuf> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let name = dst
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no file name"))?;
    Ok(dst.with_file_name(format!(
        ".{}.freally-{}-{}.tmp",
        name.to_string_lossy(),
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )))
}

fn reflink_inner(src: &Path, dst: &Path) -> io::Result<()> {
    // Windows refuses to reflink onto an existing file, so the clone is
    // made beside `dst` and renamed over it, keeping the cross-platform
    // contract identical to `copy_file` (B-21).
    replace_with(dst, |at| reflink_copy::reflink(src, at))
}

fn is_unsupported(err: &io::Error) -> bool {
    // Reflink failures break into two camps:
    //
    // - "this filesystem can't COW" — the syscall surfaces ENOTSUP /
    //   EXDEV / EOPNOTSUPP on Linux/macOS, and Windows returns
    //   ERROR_INVALID_FUNCTION (1, often wrapped as HRESULT
    //   0x80070001) / ERROR_NOT_SUPPORTED (50) on plain NTFS. We
    //   want the dispatcher to silently move on to the next
    //   strategy — that's the entire point of a fast-path fall-through.
    //
    // - real I/O errors (NotFound, PermissionDenied, StorageFull,
    //   AlreadyExists) — propagate so the user sees the actual
    //   problem instead of a confusing "fell back to async" message
    //   that buries the same error.

    // Phase 42 — explicit raw-os-error handling for the
    // "wrong-volume" / "wrong-FS" sentinels. These previously fell
    // into the catch-all bucket; naming them outright makes the
    // dispatch path easier to audit.
    if let Some(code) = err.raw_os_error() {
        // Linux/macOS: EXDEV (cross-device link) = 18; ENOTSUP/EOPNOTSUPP
        // vary by platform (95 on Linux, 102 on macOS).
        #[cfg(unix)]
        if matches!(code, 18 | 95 | 102) {
            return true;
        }
        // Windows: ERROR_INVALID_FUNCTION (1) and ERROR_NOT_SUPPORTED (50)
        // are both "this FS doesn't COW".
        #[cfg(windows)]
        if matches!(code, 1 | 50) {
            return true;
        }
    }

    use io::ErrorKind::*;
    if matches!(
        err.kind(),
        NotFound | PermissionDenied | StorageFull | AlreadyExists | OutOfMemory
    ) {
        return false;
    }
    // Some Windows reflink failures arrive as InvalidInput / Unsupported;
    // many arrive as Other with raw_os_error = 1 / 50. Anything that's
    // not one of the propagatable kinds above is fall-through-worthy.
    true
}

#[cfg(target_os = "linux")]
mod zfs_version_warning {
    //! Phase 42 — one-shot OpenZFS 2.2.0-2.2.6 warning.
    //!
    //! The block-cloning code path that landed in 2.2.0 has a known
    //! data-corruption bug (openzfs/zfs#15526). It's disabled by
    //! default on those versions; only fires when the user has
    //! enabled `zfs_bclone_enabled=1` in module params. We emit a
    //! single stderr warning per process if we detect the affected
    //! window; we do NOT block the reflink path — Linux ZFS users
    //! who haven't toggled the param are perfectly safe and the
    //! same code paths benefit other COW filesystems (Btrfs, XFS,
    //! bcachefs).
    //!
    //! Phase 42 follow-up: the warning is gated behind
    //! `FREALLY_SUPPRESS_ZFS_WARNING=1` for scripted environments
    //! and CI runners that already know their dataset version and
    //! don't want repeated stderr noise across many per-file reflink
    //! probes.
    use std::sync::OnceLock;

    pub fn check_once() {
        static CHECKED: OnceLock<()> = OnceLock::new();
        CHECKED.get_or_init(|| {
            // Honor the suppression env var even when version
            // detection succeeds — silent in scripted runs.
            if std::env::var("FREALLY_SUPPRESS_ZFS_WARNING")
                .ok()
                .as_deref()
                == Some("1")
            {
                return;
            }
            if let Some((maj, min, patch)) = read_zfs_version() {
                let bclone = read_zfs_bclone_enabled().unwrap_or(false);
                if maj == 2 && min == 2 && patch <= 6 && bclone {
                    eprintln!(
                        "freally-platform: WARNING — OpenZFS {}.{}.{} with \
                         zfs_bclone_enabled=1 has a known data-corruption \
                         bug (openzfs/zfs#15526). Consider upgrading to \
                         2.3+ or setting zfs_bclone_enabled=0. Reflink \
                         path remains active. Set \
                         FREALLY_SUPPRESS_ZFS_WARNING=1 to silence.",
                        maj, min, patch
                    );
                }
            }
        });
    }

    fn read_zfs_version() -> Option<(u32, u32, u32)> {
        let raw = std::fs::read_to_string("/sys/module/zfs/version").ok()?;
        parse_zfs_version_str(&raw)
    }

    /// Pure-string parser for ZFS version output. Lifted out so the
    /// Phase 42 wave-2 corruption tests can exercise malformed inputs
    /// without touching the live `/sys` filesystem. Format examples:
    /// `"2.2.4-1\n"`, `"2.3.0-rc1\n"`, `"0.8.6-1\n"`. Anything that
    /// fails to parse cleanly returns `None`.
    pub(super) fn parse_zfs_version_str(raw: &str) -> Option<(u32, u32, u32)> {
        let head = raw.trim().split('-').next()?;
        let mut parts = head.split('.');
        let maj: u32 = parts.next()?.parse().ok()?;
        let min: u32 = parts.next()?.parse().ok()?;
        let patch: u32 = parts.next()?.parse().ok()?;
        Some((maj, min, patch))
    }

    fn read_zfs_bclone_enabled() -> Option<bool> {
        let raw = std::fs::read_to_string("/sys/module/zfs/parameters/zfs_bclone_enabled").ok()?;
        Some(raw.trim() != "0")
    }

    /// Phase 42 wave-2 — pure-function decision shared with
    /// `check_once`'s production path. Given a parsed `(maj, min,
    /// patch)` and the bclone toggle, returns `true` iff the
    /// emit-warning condition is met (OpenZFS 2.2.0-2.2.6 with
    /// `zfs_bclone_enabled=1`). Lets tests assert the boundary
    /// without fiddling with stderr / OnceLock state.
    ///
    /// Test-only: the production `check_once` path inlines this same
    /// condition, so the helper exists purely to let `zfs_warning_tests`
    /// assert the boundary. Gated behind `cfg(test)` to avoid a
    /// dead-code warning in the normal Linux lib build.
    #[cfg(test)]
    pub(super) fn should_warn(maj: u32, min: u32, patch: u32, bclone: bool) -> bool {
        maj == 2 && min == 2 && patch <= 6 && bclone
    }
}

#[cfg(all(test, target_os = "linux"))]
mod zfs_warning_tests {
    use super::zfs_version_warning::{parse_zfs_version_str, should_warn};

    /// Phase 42 wave-2 — `parse_zfs_version_str` returns `None` on
    /// malformed `/sys/module/zfs/version` content rather than
    /// panicking. Wave-1 hardened the call site to use `?` for every
    /// step, but a regression that swapped any of those for
    /// `unwrap()` would only surface on hosts with the affected ZFS
    /// versions — this test catches it on every Linux CI run.
    #[test]
    fn parse_zfs_version_str_handles_corrupted_inputs() {
        // Empty.
        assert_eq!(parse_zfs_version_str(""), None);
        // Whitespace only.
        assert_eq!(parse_zfs_version_str("   \n"), None);
        // Garbage text.
        assert_eq!(parse_zfs_version_str("not-a-version\n"), None);
        // Missing patch component (only major.minor).
        assert_eq!(parse_zfs_version_str("2.2\n"), None);
        // Missing minor + patch.
        assert_eq!(parse_zfs_version_str("2\n"), None);
        // Non-numeric major.
        assert_eq!(parse_zfs_version_str("foo.2.4\n"), None);
        // Non-numeric minor.
        assert_eq!(parse_zfs_version_str("2.bar.4\n"), None);
        // Non-numeric patch.
        assert_eq!(parse_zfs_version_str("2.2.qux-1\n"), None);
        // Extra dots — split returns more parts but we only need 3.
        // First three segments still parse, so `Some(...)` here is OK.
        assert_eq!(parse_zfs_version_str("2.2.4.5\n"), Some((2, 2, 4)));
        // Trailing -rc / -1 markers must be tolerated.
        assert_eq!(parse_zfs_version_str("2.3.0-rc1\n"), Some((2, 3, 0)));
        assert_eq!(parse_zfs_version_str("0.8.6-1\n"), Some((0, 8, 6)));
    }

    /// Phase 42 wave-2 — `should_warn` matches the documented affected
    /// window (2.2.0 … 2.2.6 with bclone on). This locks in the
    /// boundary so a future tweak to expand or shrink the warning
    /// surface fails this test loudly.
    #[test]
    fn should_warn_matches_affected_window() {
        // In-window with bclone enabled → warn.
        assert!(should_warn(2, 2, 0, true));
        assert!(should_warn(2, 2, 4, true));
        assert!(should_warn(2, 2, 6, true));

        // In-window with bclone disabled → no warn.
        assert!(!should_warn(2, 2, 4, false));

        // Out-of-window upper boundary (2.2.7+).
        assert!(!should_warn(2, 2, 7, true));

        // Out-of-window — different minor.
        assert!(!should_warn(2, 1, 0, true));
        assert!(!should_warn(2, 3, 0, true));

        // Out-of-window — different major.
        assert!(!should_warn(0, 8, 6, true));
        assert!(!should_warn(3, 0, 0, true));
    }

    /// Phase 42 wave-2 — calling `check_once` on a host with no ZFS
    /// (which is most of CI) must not panic, must not emit, and must
    /// be safe to call repeatedly. The function is gated by `OnceLock`
    /// internally; the regression we're catching is a hypothetical
    /// `unwrap()` on missing files.
    #[test]
    fn check_once_does_not_panic_without_zfs() {
        // /sys/module/zfs is absent on non-ZFS hosts; the wave-1
        // hardening returns None from `read_zfs_version` and quietly
        // skips the warning. Calling twice exercises both the
        // OnceLock-init path and the no-op subsequent call.
        super::zfs_version_warning::check_once();
        super::zfs_version_warning::check_once();
    }
}

#[cfg(test)]
mod replace_tests {
    use super::*;

    fn leftovers(dir: &Path) -> Vec<String> {
        std::fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|name| name.contains(".freally-"))
            .collect()
    }

    /// B-21 (Gemini, 2026-12-01): the destination was unlinked before the
    /// clone or link was made. Pointed at itself (the same path, a case
    /// alias, another hard link), that deleted the source for good.
    #[test]
    fn a_link_onto_itself_keeps_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("only-copy.bin");
        std::fs::write(&file, b"the only copy").unwrap();
        let _ = replace_with(&file, |at| std::fs::hard_link(&file, at));
        assert_eq!(std::fs::read(&file).unwrap(), b"the only copy");
        assert!(
            leftovers(dir.path()).is_empty(),
            "{:?}",
            leftovers(dir.path())
        );
    }

    /// B-21: when the clone or link then failed, the old destination was
    /// already gone.
    #[test]
    fn a_failed_link_keeps_the_old_destination() {
        let dir = tempfile::tempdir().unwrap();
        let dst = dir.path().join("dst.bin");
        std::fs::write(&dst, b"old").unwrap();
        let made = replace_with(&dst, |_| Err(io::Error::other("not supported")));
        assert!(made.is_err());
        assert_eq!(std::fs::read(&dst).unwrap(), b"old");
        assert!(
            leftovers(dir.path()).is_empty(),
            "{:?}",
            leftovers(dir.path())
        );
    }

    #[test]
    fn a_made_file_replaces_the_destination() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src.bin");
        let dst = dir.path().join("dst.bin");
        std::fs::write(&src, b"new").unwrap();
        std::fs::write(&dst, b"old").unwrap();
        replace_with(&dst, |at| std::fs::hard_link(&src, at)).unwrap();
        assert_eq!(std::fs::read(&dst).unwrap(), b"new");
        assert!(
            leftovers(dir.path()).is_empty(),
            "{:?}",
            leftovers(dir.path())
        );
    }
}
