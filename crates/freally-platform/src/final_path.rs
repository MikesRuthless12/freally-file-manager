//! The path the system resolved an open file to.
//!
//! A path checked by name can be redirected by a link above it, a junction
//! or a directory symlink, between the check and the open (Gemini's review,
//! S-4: the elevated helper's copy). The open handle's own final path says
//! where the file really is, after every link was followed.

/// The final path of an open file (`GetFinalPathNameByHandleW`, the drive
/// letter form), without the `\\?\` prefix (a UNC path keeps its `\\`).
#[cfg(windows)]
pub fn final_path_of(file: &std::fs::File) -> std::io::Result<std::path::PathBuf> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_NAME_NORMALIZED, GetFinalPathNameByHandleW, VOLUME_NAME_DOS,
    };

    let mut buf = vec![0u16; 512];
    loop {
        // SAFETY: the handle is `file`'s, open for the whole call; `buf` is a
        // writable buffer of exactly `buf.len()` u16s.
        let n = unsafe {
            GetFinalPathNameByHandleW(
                file.as_raw_handle() as _,
                buf.as_mut_ptr(),
                buf.len() as u32,
                FILE_NAME_NORMALIZED | VOLUME_NAME_DOS,
            )
        } as usize;
        if n == 0 {
            return Err(std::io::Error::last_os_error());
        }
        if n < buf.len() {
            buf.truncate(n);
            break;
        }
        // Too small: `n` is the size it needs, its terminating NUL included.
        buf.resize(n + 1, 0);
    }
    let wide = match buf.as_slice() {
        [92, 92, 63, 92, 85, 78, 67, 92, rest @ ..] => [&[92u16, 92][..], rest].concat(), // \\?\UNC\ → \\
        [92, 92, 63, 92, rest @ ..] => rest.to_vec(),                                     // \\?\
        all => all.to_vec(),
    };
    Ok(OsString::from_wide(&wide).into())
}
