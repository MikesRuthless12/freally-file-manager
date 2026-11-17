//! The drives a copy can go to, with their free space: the Target tab's
//! "Drives" list (owner, 2026-11-17: the main window "like Teracopy",
//! "on par or better").
//!
//! Windows: every lettered drive that is ready (`GetLogicalDrives`,
//! `GetVolumeInformationW`, `GetDiskFreeSpaceExW`). macOS: what is mounted
//! under `/Volumes`. Linux: the real mounts in `/proc/mounts` (no `proc`,
//! `tmpfs`, `squashfs` snap images or other pseudo file systems).

use std::path::PathBuf;

/// One drive or mounted volume.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveInfo {
    /// Where it is: `C:\`, `/Volumes/Backup`, `/media/me/USB`.
    pub root: PathBuf,
    /// Its name (`Windows`, `Backup`); empty when it has none.
    pub label: String,
    /// The bytes free for this user to write.
    pub free_bytes: u64,
    /// The drive's whole size, in bytes.
    pub total_bytes: u64,
}

/// Every drive ready to copy to, in order. Empty when none can be read.
pub fn list_drives() -> Vec<DriveInfo> {
    imp::list()
}

/// Whether a Linux mount is a place people copy files to. Pure.
pub fn is_user_mount(fs_type: &str, mount_point: &str) -> bool {
    const PSEUDO: [&str; 22] = [
        "proc",
        "sysfs",
        "devtmpfs",
        "devpts",
        "tmpfs",
        "securityfs",
        "cgroup",
        "cgroup2",
        "pstore",
        "bpf",
        "debugfs",
        "tracefs",
        "configfs",
        "fusectl",
        "mqueue",
        "hugetlbfs",
        "autofs",
        "squashfs",
        "overlay",
        "nsfs",
        "efivarfs",
        "binfmt_misc",
    ];
    if PSEUDO.contains(&fs_type) || fs_type.starts_with("fuse.gvfs") || fs_type == "fuse.portal" {
        return false;
    }
    let system = [
        "/proc",
        "/sys",
        "/dev",
        "/run",
        "/snap",
        "/boot/efi",
        "/var/lib/docker",
    ];
    mount_point == "/"
        || mount_point == "/home"
        || !system
            .iter()
            .any(|s| mount_point == *s || mount_point.starts_with(&format!("{s}/")))
}

/// `/proc/mounts` writes a space in a mount point as `\040`. Pure.
pub fn unescape_mount(s: &str) -> String {
    s.replace("\\040", " ")
        .replace("\\011", "\t")
        .replace("\\134", "\\")
}

#[cfg(windows)]
mod imp {
    use super::DriveInfo;
    use std::path::PathBuf;
    use windows_sys::Win32::Storage::FileSystem::{
        GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW,
    };

    const DRIVE_NO_ROOT_DIR: u32 = 1;

    pub fn list() -> Vec<DriveInfo> {
        // SAFETY: a plain query of the logical-drive bitmask.
        let mask = unsafe { GetLogicalDrives() };
        let mut out = Vec::new();
        for n in 0..26u32 {
            if mask & (1 << n) == 0 {
                continue;
            }
            let letter = char::from(b'A' + n as u8);
            let root = format!("{letter}:\\");
            let wide: Vec<u16> = root.encode_utf16().chain(Some(0)).collect();
            // SAFETY: `wide` is a NUL-terminated root path that outlives
            // each call; every out-pointer is a live local.
            unsafe {
                if GetDriveTypeW(wide.as_ptr()) == DRIVE_NO_ROOT_DIR {
                    continue;
                }
                let (mut free, mut total, mut _all_free) = (0u64, 0u64, 0u64);
                // Not ready (an empty card reader, a disc drive): skipped.
                if GetDiskFreeSpaceExW(wide.as_ptr(), &mut free, &mut total, &mut _all_free) == 0 {
                    continue;
                }
                let mut name = [0u16; 261];
                let label = if GetVolumeInformationW(
                    wide.as_ptr(),
                    name.as_mut_ptr(),
                    name.len() as u32,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    0,
                ) != 0
                {
                    let end = name.iter().position(|&c| c == 0).unwrap_or(0);
                    String::from_utf16_lossy(&name[..end])
                } else {
                    String::new()
                };
                out.push(DriveInfo {
                    root: PathBuf::from(&root),
                    label,
                    free_bytes: free,
                    total_bytes: total,
                });
            }
        }
        out
    }
}

#[cfg(unix)]
mod imp {
    use super::DriveInfo;
    use std::path::{Path, PathBuf};

    fn space(path: &Path) -> Option<(u64, u64)> {
        use std::ffi::CString;
        use std::os::unix::ffi::OsStrExt;
        let c = CString::new(path.as_os_str().as_bytes()).ok()?;
        // SAFETY: a zeroed statvfs filled by the call; `c` is NUL-ended.
        let mut sv: libc::statvfs = unsafe { std::mem::zeroed() };
        if unsafe { libc::statvfs(c.as_ptr(), &mut sv) } != 0 {
            return None;
        }
        let unit = sv.f_frsize as u64;
        Some((
            (sv.f_bavail as u64).saturating_mul(unit),
            (sv.f_blocks as u64).saturating_mul(unit),
        ))
    }

    fn entry(root: PathBuf, label: String) -> Option<DriveInfo> {
        let (free_bytes, total_bytes) = space(&root)?;
        (total_bytes > 0).then_some(DriveInfo {
            root,
            label,
            free_bytes,
            total_bytes,
        })
    }

    #[cfg(target_os = "macos")]
    pub fn list() -> Vec<DriveInfo> {
        let mut out: Vec<DriveInfo> = std::fs::read_dir("/Volumes")
            .map(|dir| {
                dir.flatten()
                    .filter_map(|e| entry(e.path(), e.file_name().to_string_lossy().into_owned()))
                    .collect()
            })
            .unwrap_or_default();
        out.sort_by(|a, b| a.label.cmp(&b.label));
        out
    }

    #[cfg(not(target_os = "macos"))]
    pub fn list() -> Vec<DriveInfo> {
        let mounts = std::fs::read_to_string("/proc/mounts").unwrap_or_default();
        let mut out: Vec<DriveInfo> = Vec::new();
        for line in mounts.lines() {
            let mut cols = line.split_whitespace();
            let (Some(_dev), Some(point), Some(fs)) = (cols.next(), cols.next(), cols.next())
            else {
                continue;
            };
            let point = super::unescape_mount(point);
            if !super::is_user_mount(fs, &point) || out.iter().any(|d| d.root == Path::new(&point))
            {
                continue;
            }
            let label = Path::new(&point)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "/".to_string());
            if let Some(d) = entry(PathBuf::from(&point), label) {
                out.push(d);
            }
        }
        out
    }
}

#[cfg(not(any(windows, unix)))]
mod imp {
    pub fn list() -> Vec<super::DriveInfo> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linux_lists_disks_and_usb_sticks_but_never_pseudo_file_systems() {
        assert!(is_user_mount("ext4", "/"));
        assert!(is_user_mount("ext4", "/home"));
        assert!(is_user_mount("vfat", "/media/me/USB STICK"));
        assert!(is_user_mount("ntfs3", "/mnt/data"));
        assert!(!is_user_mount("proc", "/proc"));
        assert!(!is_user_mount("tmpfs", "/run/user/1000"));
        assert!(!is_user_mount("squashfs", "/snap/core/123"));
        assert!(!is_user_mount("vfat", "/boot/efi"));
        assert!(!is_user_mount("fuse.gvfsd-fuse", "/run/user/1000/gvfs"));
    }

    #[test]
    fn a_space_in_a_mount_point_is_read_back() {
        assert_eq!(
            unescape_mount("/media/me/USB\\040STICK"),
            "/media/me/USB STICK"
        );
    }

    #[test]
    fn this_machine_has_at_least_one_drive_with_room_counted() {
        let drives = list_drives();
        assert!(!drives.is_empty(), "no drive found");
        for d in &drives {
            assert!(d.total_bytes >= d.free_bytes, "{d:?}");
        }
    }
}
