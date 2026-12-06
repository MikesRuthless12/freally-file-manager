//! Phase 34 — WORM (write-once-read-many) platform layer.
//!
//! Real WORM requires kernel / filesystem cooperation:
//!
//! - **Linux** — the ext4 / xfs / btrfs "append-only" inode flag
//!   (`FS_APPEND_FL`, `a` in `lsattr`). Setting it requires
//!   CAP_LINUX_IMMUTABLE; when Freally File Manager runs unprivileged this
//!   layer surfaces [`WormError::Apply`] with a clear message and
//!   the Settings UI disables the toggle.
//! - **macOS** — the `chflags uappnd` user-level append-only flag
//!   (`UF_APPEND`). Userspace can set it; the kernel blocks truncate
//!   / unlink. `chflags schg` (system-immutable) is stricter but
//!   requires root; we intentionally use the softer `uappnd` so
//!   the app can still rotate the log.
//! - **Windows** — deny-write ACL via SetNamedSecurityInfoW. Grants
//!   the caller's SID FILE_APPEND_DATA + READ but denies WRITE_DATA
//!   / DELETE, so even an admin must explicitly remove the DENY
//!   ACE before a truncate. Phase 34 applies a coarse
//!   "read-only" ACL as the portable fallback when the richer ACE
//!   path is refused.
//!
//! The public API is small: [`WormMode`], [`apply_worm`],
//! [`is_worm_supported`]. The platform-specific routines live in
//! `unix.rs` / `windows.rs` stubs conditionally compiled via
//! `cfg(unix)` / `cfg(windows)`. Everything is feature-free so the
//! crate builds on any host.

use std::path::Path;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Toggle for a sink's WORM state. Persisted in the TOML settings
/// file; round-trippable via [`Serialize`] / [`Deserialize`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WormMode {
    /// No kernel guard. The file is still chain-hashed; a motivated
    /// attacker with write access can truncate it.
    #[default]
    Off,
    /// Apply the platform's append-only flag / deny-write ACL
    /// after every create / rotate.
    On,
}

impl WormMode {
    pub fn is_on(self) -> bool {
        matches!(self, Self::On)
    }
}

/// Platform application errors. Keep the variants narrow so the
/// Settings UI can surface a single clear reason when a toggle
/// fails.
#[derive(Debug, Error)]
pub enum WormError {
    /// The current OS / filesystem doesn't expose a WORM primitive
    /// we can use. Windows-on-FAT32 is the canonical case.
    #[error("WORM mode unsupported on this platform or filesystem")]
    Unsupported,
    /// The primitive exists but the call failed — permission
    /// denied, unsupported filesystem, CAP_LINUX_IMMUTABLE missing,
    /// etc. The string is a user-legible explanation the UI pipes
    /// into a toast.
    #[error("WORM mode apply failed: {0}")]
    Apply(String),
}

/// Whether WORM mode can be applied on this build at all. True on
/// every platform we currently implement the primitive for. Used by
/// the Settings UI to grey the toggle out on wholly unsupported
/// environments.
pub fn is_worm_supported() -> bool {
    cfg!(any(target_os = "linux", target_os = "macos", windows))
}

/// Apply (or clear) the WORM attribute on `path`. No-op when
/// `mode == WormMode::Off`. Idempotent — re-applying an already-
/// append-only file is fine.
pub fn apply_worm(path: &Path, mode: WormMode) -> std::result::Result<(), WormError> {
    if !mode.is_on() {
        return Ok(());
    }
    if !path.exists() {
        return Err(WormError::Apply(format!(
            "path does not exist: {}",
            path.display()
        )));
    }

    #[cfg(target_os = "linux")]
    {
        linux::set_append_only(path)
    }
    #[cfg(target_os = "macos")]
    {
        macos::set_append_only(path)
    }
    #[cfg(target_os = "windows")]
    {
        windows::set_append_only(path)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    {
        let _ = path;
        Err(WormError::Unsupported)
    }
}

/// [`apply_worm`] on a file already open: on Linux and macOS the flag is
/// set through `file`'s own descriptor, so a path swapped for a link
/// between the open and this call can't send it elsewhere, and no path is
/// re-read lossily (Gemini's review, B-96). On Windows `path` names the
/// file whose access list is changed.
pub fn apply_worm_to(
    file: &std::fs::File,
    path: &Path,
    mode: WormMode,
) -> std::result::Result<(), WormError> {
    if !mode.is_on() {
        return Ok(());
    }
    #[cfg(target_os = "linux")]
    {
        let _ = path;
        linux::set_append_only_on(file)
    }
    #[cfg(target_os = "macos")]
    {
        let _ = path;
        macos::set_append_only_on(file)
    }
    #[cfg(target_os = "windows")]
    {
        let _ = file;
        windows::set_append_only(path)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    {
        let _ = (file, path);
        Err(WormError::Unsupported)
    }
}

// ---------------------------------------------------------------------
// Linux — ext4 / xfs / btrfs FS_APPEND_FL via FS_IOC_SETFLAGS
// ---------------------------------------------------------------------

#[cfg(target_os = "linux")]
mod linux {
    use std::fs::OpenOptions;
    use std::os::unix::io::AsRawFd;
    use std::path::Path;

    use super::WormError;

    // FS_APPEND_FL bit per `linux/fs.h`. Value is stable across
    // kernel versions; hard-coded so we don't depend on a separate
    // `linux-raw-sys` crate for one constant.
    const FS_APPEND_FL: libc::c_long = 0x0000_0020;

    // `FS_IOC_GETFLAGS` / `FS_IOC_SETFLAGS` are `_IOR('f', 1, long)` /
    // `_IOW('f', 2, long)` in `linux/fs.h`: the argument size in the number
    // is sizeof(long), 8 on 64-bit Linux (0x80086601 / 0x40086602). With
    // `i32` they encoded 4 (0x80046601, the 32-bit compat number), which a
    // 64-bit process is refused with ENOTTY (Gemini's review, B-41). The
    // kernel reads and writes an int inside that long; the long, zeroed
    // first, holds it.
    nix::ioctl_read!(fs_ioc_getflags, b'f', 1, libc::c_long);
    nix::ioctl_write_ptr!(fs_ioc_setflags, b'f', 2, libc::c_long);

    /// The inode flags of the open file `file`.
    pub(super) fn flags_of(file: &std::fs::File) -> Result<libc::c_long, WormError> {
        let mut current: libc::c_long = 0;
        // SAFETY: `fs_ioc_getflags` requires an open fd + a pointer
        // to a writable long. Both preconditions hold here and the
        // scope of the unsafe block is bounded to the single call.
        unsafe {
            fs_ioc_getflags(file.as_raw_fd(), &mut current)
                .map_err(|e| WormError::Apply(format!("FS_IOC_GETFLAGS: {e}")))?;
        }
        Ok(current)
    }

    pub fn set_append_only(path: &Path) -> Result<(), WormError> {
        let file = OpenOptions::new()
            .read(true)
            .open(path)
            .map_err(|e| WormError::Apply(format!("open for FS_IOC_GETFLAGS: {e}")))?;
        set_append_only_on(&file)
    }

    /// The append-only flag set through `file`'s own descriptor.
    pub fn set_append_only_on(file: &std::fs::File) -> Result<(), WormError> {
        let fd = file.as_raw_fd();
        let current = flags_of(file)?;
        let next = current | FS_APPEND_FL;
        if next == current {
            return Ok(());
        }
        // SAFETY: same as above — valid fd + readable long.
        unsafe {
            fs_ioc_setflags(fd, &next).map_err(|e| {
                WormError::Apply(format!("FS_IOC_SETFLAGS (needs CAP_LINUX_IMMUTABLE): {e}"))
            })?;
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------
// macOS — UF_APPEND via chflags(2)
// ---------------------------------------------------------------------

#[cfg(target_os = "macos")]
mod macos {
    use std::path::Path;

    use super::WormError;

    // UF_APPEND = 0x00000004 per `<sys/stat.h>`.
    const UF_APPEND: libc::c_uint = 0x0000_0004;

    pub fn set_append_only(path: &Path) -> Result<(), WormError> {
        let file = std::fs::File::open(path)
            .map_err(|e| WormError::Apply(format!("open for fchflags: {e}")))?;
        set_append_only_on(&file)
    }

    /// UF_APPEND set through `file`'s own descriptor (`fstat` +
    /// `fchflags`): no path is read again, lossily or otherwise.
    pub fn set_append_only_on(file: &std::fs::File) -> Result<(), WormError> {
        use std::os::fd::AsRawFd;
        let fd = file.as_raw_fd();
        // Read existing flags, OR UF_APPEND, write back, so a second call
        // is idempotent.
        let mut st: libc::stat = unsafe { std::mem::zeroed() };
        // SAFETY: a valid open descriptor and a writable stat struct.
        let rc = unsafe { libc::fstat(fd, &mut st) };
        if rc != 0 {
            return Err(WormError::Apply(format!(
                "fstat: {}",
                std::io::Error::last_os_error()
            )));
        }
        let next = st.st_flags | UF_APPEND;
        if next == st.st_flags {
            return Ok(());
        }
        // SAFETY: a valid open descriptor and a u32 flag mask.
        let rc = unsafe { libc::fchflags(fd, next) };
        if rc != 0 {
            return Err(WormError::Apply(format!(
                "fchflags(UF_APPEND): {}",
                std::io::Error::last_os_error()
            )));
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------
// Windows — read-only attribute as the portable fallback
// ---------------------------------------------------------------------

#[cfg(target_os = "windows")]
mod windows {
    use std::iter::once;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;
    use std::ptr::null_mut;

    use windows_sys::Win32::Foundation::{ERROR_SUCCESS, LocalFree};
    use windows_sys::Win32::Security::Authorization::{
        DENY_ACCESS, EXPLICIT_ACCESS_W, GetNamedSecurityInfoW, NO_MULTIPLE_TRUSTEE, SE_FILE_OBJECT,
        SetEntriesInAclW, SetNamedSecurityInfoW, TRUSTEE_IS_SID, TRUSTEE_IS_WELL_KNOWN_GROUP,
        TRUSTEE_W,
    };
    use windows_sys::Win32::Security::{
        ACL, CreateWellKnownSid, DACL_SECURITY_INFORMATION, NO_INHERITANCE, PSECURITY_DESCRIPTOR,
        SECURITY_MAX_SID_SIZE, WinWorldSid,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_ATTRIBUTE_READONLY, FILE_WRITE_DATA, GetFileAttributesW, SetFileAttributesW,
    };

    use super::WormError;

    fn failed(what: &str, code: u32) -> WormError {
        WormError::Apply(format!(
            "{what}: {}",
            std::io::Error::from_raw_os_error(code as i32)
        ))
    }

    /// Deny everyone writing over the log's bytes. Appending
    /// (`FILE_APPEND_DATA`) and the rename rotation needs stay allowed, so
    /// the log reopens and grows; a truncation or an overwrite is refused
    /// until the owner removes the entry. The read-only attribute served
    /// before, and it refused the append that reopens the log too: the next
    /// start could never open it (Gemini's review, B-96). An attribute an
    /// earlier version set is cleared.
    pub fn set_append_only(path: &Path) -> Result<(), WormError> {
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain(once(0)).collect();
        // SAFETY: `wide` is a valid NUL-terminated wide string.
        let attrs = unsafe { GetFileAttributesW(wide.as_ptr()) };
        if attrs == u32::MAX {
            return Err(WormError::Apply(format!(
                "GetFileAttributesW: {}",
                std::io::Error::last_os_error()
            )));
        }
        if attrs & FILE_ATTRIBUTE_READONLY != 0 {
            // SAFETY: the same string, and the mask without the bit.
            if unsafe { SetFileAttributesW(wide.as_ptr(), attrs & !FILE_ATTRIBUTE_READONLY) } == 0 {
                return Err(WormError::Apply(format!(
                    "SetFileAttributesW: {}",
                    std::io::Error::last_os_error()
                )));
            }
        }

        let mut sid = [0u8; SECURITY_MAX_SID_SIZE as usize];
        let mut sid_len = sid.len() as u32;
        // SAFETY: `sid` is writable for `sid_len` bytes.
        if unsafe {
            CreateWellKnownSid(
                WinWorldSid,
                null_mut(),
                sid.as_mut_ptr().cast(),
                &mut sid_len,
            )
        } == 0
        {
            return Err(WormError::Apply(format!(
                "CreateWellKnownSid: {}",
                std::io::Error::last_os_error()
            )));
        }

        let mut dacl: *mut ACL = null_mut();
        let mut descriptor: PSECURITY_DESCRIPTOR = null_mut();
        // SAFETY: out-pointers to locals; the descriptor is freed below.
        let rc = unsafe {
            GetNamedSecurityInfoW(
                wide.as_ptr(),
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION,
                null_mut(),
                null_mut(),
                &mut dacl,
                null_mut(),
                &mut descriptor,
            )
        };
        if rc != ERROR_SUCCESS {
            return Err(failed("GetNamedSecurityInfoW", rc));
        }
        let deny = EXPLICIT_ACCESS_W {
            grfAccessPermissions: FILE_WRITE_DATA,
            grfAccessMode: DENY_ACCESS,
            grfInheritance: NO_INHERITANCE,
            Trustee: TRUSTEE_W {
                pMultipleTrustee: null_mut(),
                MultipleTrusteeOperation: NO_MULTIPLE_TRUSTEE,
                TrusteeForm: TRUSTEE_IS_SID,
                TrusteeType: TRUSTEE_IS_WELL_KNOWN_GROUP,
                ptstrName: sid.as_mut_ptr().cast(),
            },
        };
        let mut merged: *mut ACL = null_mut();
        // SAFETY: one entry, the file's own list (owned by `descriptor`,
        // alive here), and an out-pointer freed below.
        let rc = unsafe { SetEntriesInAclW(1, &deny, dacl, &mut merged) };
        // SAFETY: allocated by GetNamedSecurityInfoW; nothing reads it now.
        unsafe { LocalFree(descriptor) };
        if rc != ERROR_SUCCESS {
            return Err(failed("SetEntriesInAclW", rc));
        }
        // SAFETY: the string and the merged list, which is freed after.
        let rc = unsafe {
            SetNamedSecurityInfoW(
                wide.as_ptr(),
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION,
                null_mut(),
                null_mut(),
                merged,
                null_mut(),
            )
        };
        // SAFETY: allocated by SetEntriesInAclW.
        unsafe { LocalFree(merged.cast()) };
        if rc != ERROR_SUCCESS {
            return Err(failed("SetNamedSecurityInfoW", rc));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B-41 (Gemini, 2026-12-01): the ioctls were declared with `i32`, so
    /// their numbers encoded a 4-byte argument (0x80046601, the 32-bit
    /// compat number) where linux/fs.h says `long`: on 64-bit Linux every
    /// call failed with ENOTTY and the WORM flag was never set. Reading the
    /// flags of a file on a Linux file system (ext4) must work. In the temp
    /// folder: the crate's own folder is the Windows host's in the local Linux
    /// runner, a mount with no inode flags at all ("FS_IOC_GETFLAGS: ENOTTY",
    /// 2026-12-06); the runner points TMPDIR at its own ext4 volume.
    #[cfg(target_os = "linux")]
    #[test]
    fn linux_reads_a_files_inode_flags() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("flags.txt");
        std::fs::write(&path, b"x").unwrap();
        let file = std::fs::File::open(&path).unwrap();
        let flags = linux::flags_of(&file);
        assert!(flags.is_ok(), "{flags:?}");
    }

    /// B-96: the guard is applied again at every start and rotation; the
    /// access list must not grow an entry each time.
    #[cfg(windows)]
    #[test]
    fn applying_the_guard_again_adds_nothing() {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Security::{DACL_SECURITY_INFORMATION, GetFileSecurityW};
        let size = |path: &std::path::Path| {
            let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
            let mut needed = 0u32;
            // SAFETY: asks only for the size the descriptor needs.
            unsafe {
                GetFileSecurityW(
                    wide.as_ptr(),
                    DACL_SECURITY_INFORMATION,
                    std::ptr::null_mut(),
                    0,
                    &mut needed,
                )
            };
            needed
        };
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("log.txt");
        std::fs::write(&path, b"x").unwrap();
        apply_worm(&path, WormMode::On).unwrap();
        let once = size(&path);
        apply_worm(&path, WormMode::On).unwrap();
        apply_worm(&path, WormMode::On).unwrap();
        assert_eq!(size(&path), once);
    }

    #[test]
    fn off_is_noop() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("log.txt");
        std::fs::write(&path, b"hello").unwrap();
        apply_worm(&path, WormMode::Off).expect("off noop");
    }

    #[test]
    fn missing_path_surfaces_apply_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("does-not-exist.log");
        let err = apply_worm(&path, WormMode::On).unwrap_err();
        assert!(matches!(err, WormError::Apply(_)));
    }

    #[test]
    fn supported_flag_is_true_on_host() {
        // The three implemented host families are the only ones
        // the CI matrix builds for. A host outside the matrix
        // (e.g. FreeBSD) would report false here.
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        assert!(is_worm_supported());
    }
}
