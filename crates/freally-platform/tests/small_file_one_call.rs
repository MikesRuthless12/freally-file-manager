//! The platform's half of the engine's one blocking call per small file
//! (17.5ak, 2026-12-07): on Windows the hook copies a small file right on
//! the calling thread with `CopyFileExW`; elsewhere it leaves the file to
//! the async path, where a block clone is tried first.

use freally_core::FastCopyHook;
use freally_platform::PlatformFastCopyHook;

#[cfg(target_os = "windows")]
#[test]
fn a_small_file_is_copied_by_windows_in_the_one_call() {
    let d = tempfile::tempdir().unwrap();
    let (src, dst) = (d.path().join("a.bin"), d.path().join("b.bin"));
    let bytes: Vec<u8> = (0..4096u32).map(|i| (i % 251) as u8).collect();
    std::fs::write(&src, &bytes).unwrap();
    let look = std::fs::metadata(&src).unwrap();

    let copied = PlatformFastCopyHook.copy_small_blocking(&src, &dst, &look);

    assert!(
        matches!(copied, Some(Ok(()))),
        "copied in the call: {copied:?}"
    );
    assert_eq!(std::fs::read(&dst).unwrap(), bytes);
    assert_eq!(
        std::fs::metadata(&dst).unwrap().modified().unwrap(),
        look.modified().unwrap(),
        "Windows keeps the file's time, as the async path's copy does"
    );
}

#[cfg(target_os = "windows")]
#[test]
fn a_failed_copy_comes_back_as_the_error() {
    let d = tempfile::tempdir().unwrap();
    let src = d.path().join("a.bin");
    std::fs::write(&src, b"words").unwrap();
    let look = std::fs::metadata(&src).unwrap();
    // A destination folder that isn't there.
    let dst = d.path().join("missing").join("b.bin");

    let copied = PlatformFastCopyHook.copy_small_blocking(&src, &dst, &look);

    assert!(matches!(copied, Some(Err(_))), "{copied:?}");
}

#[cfg(not(target_os = "windows"))]
#[test]
fn elsewhere_the_async_path_keeps_the_file() {
    let d = tempfile::tempdir().unwrap();
    let src = d.path().join("a.bin");
    std::fs::write(&src, b"words").unwrap();
    let look = std::fs::metadata(&src).unwrap();
    assert!(
        PlatformFastCopyHook
            .copy_small_blocking(&src, &d.path().join("b.bin"), &look)
            .is_none()
    );
}
