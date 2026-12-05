//! Windows access lists: a file's own DACL copied onto its copy
//! (Settings → Transfer → Preserve ACLs; the RC wiring check found the
//! box saved and read by nothing, 2026-11-18).
//!
//! What is copied is what belongs to the file itself: its explicit
//! entries, and whether it blocks inheritance. Entries a file only
//! inherits from its folder are left to the destination's folder, as
//! Explorer leaves them, so a copy into a shared folder still gets that
//! folder's rights. A file that blocks inheritance keeps its list whole.

use std::io;
use std::path::Path;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{ERROR_SUCCESS, LocalFree};
use windows_sys::Win32::Security::Authorization::{
    GetNamedSecurityInfoW, SE_FILE_OBJECT, SetNamedSecurityInfoW,
};
use windows_sys::Win32::Security::{
    ACE_HEADER, ACL, ACL_SIZE_INFORMATION, AclSizeInformation, AddAce, DACL_SECURITY_INFORMATION,
    GetAce, GetAclInformation, GetSecurityDescriptorControl, INHERITED_ACE, InitializeAcl,
    PROTECTED_DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, SE_DACL_PROTECTED,
    UNPROTECTED_DACL_SECURITY_INFORMATION,
};

fn wide(path: &Path) -> Vec<u16> {
    crate::win_path::wide(path)
}

/// The security descriptor `GetNamedSecurityInfoW` hands back, freed
/// with `LocalFree` when dropped.
struct Descriptor(PSECURITY_DESCRIPTOR);

impl Drop for Descriptor {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: allocated by GetNamedSecurityInfoW, freed once.
            unsafe { LocalFree(self.0) };
        }
    }
}

/// A file's own access list, read: its ACL revision, its explicit
/// entries (each ACE's bytes, header included) and whether it blocks
/// inheritance (then every entry is its own).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnAccessList {
    /// The ACL's revision (`ACL_REVISION`, or `ACL_REVISION_DS` with object entries).
    pub revision: u8,
    /// Each entry the file holds of its own, as its bytes (header included).
    pub entries: Vec<Vec<u8>>,
    /// Whether the file blocks inheritance from its folder.
    pub protected: bool,
}

/// Read `path`'s own access list. `None` for a NULL DACL (no list at
/// all: everyone may do anything), which a copy cannot be given here.
pub fn read_own_access_list(path: &Path) -> io::Result<Option<OwnAccessList>> {
    let name = wide(path);
    let mut dacl: *mut ACL = null_mut();
    let mut sd: PSECURITY_DESCRIPTOR = null_mut();
    // SAFETY: every out pointer is a live local; the name is NUL-ended.
    let rc = unsafe {
        GetNamedSecurityInfoW(
            name.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            &mut dacl,
            null_mut(),
            &mut sd,
        )
    };
    if rc != ERROR_SUCCESS {
        return Err(io::Error::from_raw_os_error(rc as i32));
    }
    let _sd = Descriptor(sd);
    if dacl.is_null() {
        return Ok(None);
    }
    let mut control = 0u16;
    let mut sd_revision = 0u32;
    // SAFETY: `sd` is the descriptor just read.
    if unsafe { GetSecurityDescriptorControl(sd, &mut control, &mut sd_revision) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let protected = control & SE_DACL_PROTECTED != 0;

    let mut info = ACL_SIZE_INFORMATION {
        AceCount: 0,
        AclBytesInUse: 0,
        AclBytesFree: 0,
    };
    // SAFETY: `dacl` points into `sd`, alive until `_sd` drops.
    if unsafe {
        GetAclInformation(
            dacl,
            (&mut info as *mut ACL_SIZE_INFORMATION).cast(),
            std::mem::size_of::<ACL_SIZE_INFORMATION>() as u32,
            AclSizeInformation,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    let mut entries = Vec::new();
    for index in 0..info.AceCount {
        let mut ace: *mut core::ffi::c_void = null_mut();
        // SAFETY: index < AceCount; `ace` points into the live DACL.
        if unsafe { GetAce(dacl, index, &mut ace) } == 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: every ACE starts with an ACE_HEADER whose AceSize
        // covers the whole entry.
        let header = unsafe { &*(ace as *const ACE_HEADER) };
        if !protected && u32::from(header.AceFlags) & INHERITED_ACE != 0 {
            continue;
        }
        let bytes =
            unsafe { std::slice::from_raw_parts(ace as *const u8, usize::from(header.AceSize)) };
        entries.push(bytes.to_vec());
    }
    // SAFETY: `dacl` is non-null and points at a whole ACL header.
    let revision = unsafe { (*dacl).AclRevision };
    Ok(Some(OwnAccessList {
        revision,
        entries,
        protected,
    }))
}

/// Give `dst` the access list `src` has of its own. Returns `false`
/// when there was nothing to give (a list only inherited, or none):
/// `dst` keeps what its own folder gives it.
pub fn copy_own_access_list(src: &Path, dst: &Path) -> io::Result<bool> {
    let Some(own) = read_own_access_list(src)? else {
        return Ok(false);
    };
    if !own.protected && own.entries.is_empty() {
        return Ok(false);
    }
    let size = std::mem::size_of::<ACL>() + own.entries.iter().map(Vec::len).sum::<usize>();
    let size = (size + 3) & !3;
    // DWORD-aligned, as an ACL must be.
    let mut buffer = vec![0u32; size / 4];
    let acl = buffer.as_mut_ptr().cast::<ACL>();
    let revision = u32::from(own.revision);
    // SAFETY: `buffer` holds `size` bytes, aligned.
    if unsafe { InitializeAcl(acl, size as u32, revision) } == 0 {
        return Err(io::Error::last_os_error());
    }
    for entry in &own.entries {
        // SAFETY: each entry is a whole ACE read from a valid ACL; the
        // buffer was sized for all of them. u32::MAX appends.
        if unsafe {
            AddAce(
                acl,
                revision,
                u32::MAX,
                entry.as_ptr().cast(),
                entry.len() as u32,
            )
        } == 0
        {
            return Err(io::Error::last_os_error());
        }
    }
    let inheritance = if own.protected {
        PROTECTED_DACL_SECURITY_INFORMATION
    } else {
        UNPROTECTED_DACL_SECURITY_INFORMATION
    };
    let name = wide(dst);
    // SAFETY: `acl` is a valid ACL in `buffer`, alive across the call.
    let rc = unsafe {
        SetNamedSecurityInfoW(
            name.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION | inheritance,
            null_mut(),
            null_mut(),
            acl,
            null(),
        )
    };
    if rc != ERROR_SUCCESS {
        return Err(io::Error::from_raw_os_error(rc as i32));
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    /// `icacls`, by SID so no account name depends on the system's language.
    fn icacls(path: &Path, args: &[&str]) {
        let out = Command::new("icacls")
            .arg(path)
            .args(args)
            .output()
            .expect("icacls runs");
        assert!(
            out.status.success(),
            "icacls {args:?}: {}",
            String::from_utf8_lossy(&out.stdout)
        );
    }

    /// An ordinary folder for an ACL test: on GitHub's Windows runner a file
    /// made in the system's temp folder took that folder's three entries as
    /// its own once icacls touched it (4 and 5 own entries where 1 and 2 were
    /// set; found 2026-12-05). The workspace's own target folder is ordinary.
    fn acl_tempdir() -> tempfile::TempDir {
        let workspace = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(std::path::Path::parent)
            .unwrap();
        let base = workspace.join("target").join("acl-test-tmp");
        std::fs::create_dir_all(&base).unwrap();
        tempfile::tempdir_in(&base).unwrap()
    }

    #[test]
    fn a_files_own_entries_reach_its_copy_and_inherited_ones_stay_the_folders() {
        let dir = acl_tempdir();
        let src = dir.path().join("src.txt");
        let dst = dir.path().join("dst.txt");
        std::fs::write(&src, b"a").unwrap();
        std::fs::write(&dst, b"a").unwrap();
        // BUILTIN\Users may read; the Guests account is denied writing.
        icacls(&src, &["/grant", "*S-1-5-32-545:(R)"]);
        icacls(&src, &["/deny", "*S-1-5-32-546:(W)"]);

        let before = read_own_access_list(&dst).unwrap().unwrap();
        assert!(
            before.entries.is_empty(),
            "a new file has only what its folder gives"
        );

        assert!(copy_own_access_list(&src, &dst).unwrap());
        let theirs = read_own_access_list(&src).unwrap().unwrap();
        let ours = read_own_access_list(&dst).unwrap().unwrap();
        assert_eq!(theirs.entries.len(), 2, "the two entries set above");
        assert_eq!(ours, theirs, "the copy's own list is the original's");
    }

    #[test]
    fn a_file_that_blocks_inheritance_keeps_its_whole_list_blocked() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("locked.txt");
        let dst = dir.path().join("copy.txt");
        std::fs::write(&src, b"a").unwrap();
        std::fs::write(&dst, b"a").unwrap();
        // Inheritance cut, the inherited entries kept as its own.
        icacls(&src, &["/inheritance:d"]);

        assert!(copy_own_access_list(&src, &dst).unwrap());
        let theirs = read_own_access_list(&src).unwrap().unwrap();
        let ours = read_own_access_list(&dst).unwrap().unwrap();
        assert!(theirs.protected && ours.protected, "the block goes with it");
        assert_eq!(ours.entries, theirs.entries);
    }

    #[test]
    fn a_file_with_only_inherited_entries_leaves_its_copy_alone() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("plain.txt");
        let dst = dir.path().join("copy.txt");
        std::fs::write(&src, b"a").unwrap();
        std::fs::write(&dst, b"a").unwrap();
        assert!(!copy_own_access_list(&src, &dst).unwrap());
        assert!(
            read_own_access_list(&dst)
                .unwrap()
                .unwrap()
                .entries
                .is_empty()
        );
    }
}
