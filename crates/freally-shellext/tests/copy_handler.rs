//! The default copy handler, proved without Explorer: the handler is put
//! into this test's own process, then files are dropped on a real folder
//! the way Explorer's Ctrl+V, its menu's Paste and a drag do (the folder's
//! own drop target, a real shell data object). The handler must catch the
//! copy and hand it to Freally (caught by the extension's capture door),
//! and must leave it to Windows when the copy handler is set to Windows.
#![cfg(windows)]

use std::ffi::OsString;
use std::time::{Duration, Instant};

use freally_shellext::interceptor::{ENGINE_OVERRIDE, install};
use freally_shellext::spawn::CAPTURE;
use windows::Win32::Foundation::POINTL;
use windows::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree, IDataObject,
};
use windows::Win32::System::Ole::{DROPEFFECT, DROPEFFECT_COPY, IDropTarget};
use windows::Win32::System::SystemServices::{MK_LBUTTON, MODIFIERKEYS_FLAGS};
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::{
    BHID_DataObject, BHID_SFViewObject, IShellItem, SHCreateItemFromParsingName,
    SHCreateShellItemArrayFromIDLists, SHParseDisplayName,
};
use windows::core::HSTRING;

fn pidl(path: &std::path::Path) -> *mut ITEMIDLIST {
    let mut out: *mut ITEMIDLIST = std::ptr::null_mut();
    unsafe { SHParseDisplayName(&HSTRING::from(path.as_os_str()), None, &mut out, 0, None) }
        .expect("parse a path into an item id");
    out
}

/// Drop `files` on `folder` with the left button, copy only: what a paste
/// or a drag ends in.
fn drop_on(folder: &std::path::Path, files: &[std::path::PathBuf]) {
    let ids: Vec<*mut ITEMIDLIST> = files.iter().map(|f| pidl(f)).collect();
    let consts: Vec<*const ITEMIDLIST> = ids.iter().map(|p| *p as *const ITEMIDLIST).collect();
    let array = unsafe { SHCreateShellItemArrayFromIDLists(&consts) }.unwrap();
    let data: IDataObject = unsafe { array.BindToHandler(None, &BHID_DataObject) }.unwrap();
    let target_item: IShellItem =
        unsafe { SHCreateItemFromParsingName(&HSTRING::from(folder.as_os_str()), None) }.unwrap();
    let target: IDropTarget =
        unsafe { target_item.BindToHandler(None, &BHID_SFViewObject) }.unwrap();
    let keys = MODIFIERKEYS_FLAGS(MK_LBUTTON.0);
    let mut effect: DROPEFFECT = DROPEFFECT_COPY;
    unsafe { target.DragEnter(&data, keys, POINTL::default(), &mut effect) }.unwrap();
    let mut effect: DROPEFFECT = DROPEFFECT_COPY;
    unsafe { target.Drop(&data, keys, POINTL::default(), &mut effect) }.unwrap();
    for p in ids {
        unsafe { CoTaskMemFree(Some(p as *const _)) };
    }
}

/// Wait, pumping this thread's messages as Explorer's window threads do
/// (the shell finishes a drop through them).
fn wait_for(what: &str, mut done: impl FnMut() -> bool, dest: &std::path::Path) {
    use windows::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, MSG, PM_REMOVE, PeekMessageW, TranslateMessage,
    };
    let started = Instant::now();
    while !done() {
        let listing: Vec<_> = std::fs::read_dir(dest)
            .map(|r| r.flatten().map(|e| e.file_name()).collect())
            .unwrap_or_default();
        let reached: Vec<usize> = freally_shellext::interceptor::REACHED
            .iter()
            .map(|r| r.load(std::sync::atomic::Ordering::SeqCst))
            .collect();
        assert!(
            started.elapsed() < Duration::from_secs(15),
            "timed out waiting for {what}; the folder holds {listing:?}; wrapped entries reached {reached:?}; last queued {:?}",
            freally_shellext::interceptor::LAST_QUEUED.lock().unwrap()
        );
        let mut msg = MSG::default();
        unsafe {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn a_drop_on_a_folder_goes_to_freally_or_to_windows_as_the_copy_handler_says() {
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }
        .ok()
        .ok();
    assert!(install(), "the copy handler goes in");

    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("src");
    let dest = dir.path().join("dest");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::create_dir_all(&dest).unwrap();
    let one = src.join("one.txt");
    let two = src.join("two.txt");
    std::fs::write(&one, b"one").unwrap();
    std::fs::write(&two, b"two two").unwrap();

    // Freally as the copy handler: the drop is handed to Freally, and
    // Windows copies nothing.
    *ENGINE_OVERRIDE.lock().unwrap() = Some("freally".into());
    *CAPTURE.lock().unwrap() = Some(Vec::new());
    drop_on(&dest, std::slice::from_ref(&one));
    wait_for(
        "the hand-off",
        || {
            CAPTURE
                .lock()
                .unwrap()
                .as_ref()
                .is_some_and(|c| !c.is_empty())
        },
        &dest,
    );
    let calls = CAPTURE.lock().unwrap().take().unwrap();
    let os = |s: &str| OsString::from(s);
    let args = &calls[0][1..];
    assert_eq!(args.len(), 6, "{args:?}");
    assert_eq!(
        [&args[0], &args[1], &args[2], &args[4]],
        [
            &os("--handoff"),
            &os("copy"),
            &os("--destination"),
            &os("--")
        ],
        "{args:?}"
    );
    // The same file, not the same text: the shell hands over the long form
    // (`runneradmin`) while tempfile's path can carry an 8.3 short name
    // (`RUNNER~1`): GitHub's Windows runner, 2026-12-05 (as
    // `phase_07b_shellext_invoke.rs`).
    let same = |got: &OsString, want: &std::path::Path| {
        std::fs::canonicalize(got).unwrap() == std::fs::canonicalize(want).unwrap()
    };
    assert!(same(&args[3], &dest), "the destination: {args:?}");
    assert!(same(&args[5], &one), "the file: {args:?}");
    std::thread::sleep(Duration::from_millis(500));
    assert!(
        !dest.join("one.txt").exists(),
        "Windows copied nothing: Freally has it"
    );

    // Windows as the copy handler: Windows copies, nothing is handed over.
    *ENGINE_OVERRIDE.lock().unwrap() = Some("windows".into());
    *CAPTURE.lock().unwrap() = Some(Vec::new());
    drop_on(&dest, std::slice::from_ref(&two));
    wait_for("Windows' own copy", || dest.join("two.txt").exists(), &dest);
    assert_eq!(std::fs::read(dest.join("two.txt")).unwrap(), b"two two");
    assert!(
        CAPTURE.lock().unwrap().take().unwrap().is_empty(),
        "nothing handed to Freally"
    );
}
