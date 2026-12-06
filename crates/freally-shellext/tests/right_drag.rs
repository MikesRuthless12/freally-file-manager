//! The right-drag menu, driven as Explorer drives it: the drag's items
//! as a real shell data object, the folder it ended on as a real item
//! id, a real popup menu, and a click on each item. The launch is caught
//! by the extension's capture door instead of starting the app.
#![cfg(windows)]

use std::ffi::OsString;

use freally_shellext::drop::DropMenu;
use freally_shellext::spawn::CAPTURE;
use windows::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree, IDataObject,
};
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::{
    BHID_DataObject, CMF_DEFAULTONLY, CMF_NORMAL, CMINVOKECOMMANDINFO, IContextMenu, IShellExtInit,
    SHCreateShellItemArrayFromIDLists, SHParseDisplayName,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreatePopupMenu, DestroyMenu, GetMenuItemCount, GetMenuStringW, MF_BYPOSITION,
};
use windows::core::{HSTRING, Interface, PCSTR};
use windows_core::ComObject;

fn pidl(path: &std::path::Path) -> *mut ITEMIDLIST {
    let mut out: *mut ITEMIDLIST = std::ptr::null_mut();
    unsafe { SHParseDisplayName(&HSTRING::from(path.as_os_str()), None, &mut out, 0, None) }
        .expect("parse a path into an item id");
    out
}

/// The folder's long name. A temp folder can be named by its short one
/// (GitHub's Windows runner: `C:\Users\RUNNER~1\…`), while the shell hands
/// the extension each item's long name, so the test works in the long one.
fn long_name(path: &std::path::Path) -> std::path::PathBuf {
    let full = std::fs::canonicalize(path).unwrap();
    let full = full.to_str().unwrap();
    std::path::PathBuf::from(full.strip_prefix(r"\\?\").unwrap_or(full))
}

fn menu_text(menu: windows::Win32::UI::WindowsAndMessaging::HMENU, at: u32) -> String {
    let mut buf = [0u16; 128];
    let n = unsafe { GetMenuStringW(menu, at, Some(&mut buf), MF_BYPOSITION) };
    String::from_utf16_lossy(&buf[..n as usize])
}

#[test]
fn a_right_drag_offers_copy_and_move_here_and_starts_freally_on_that_folder() {
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }
        .ok()
        .ok();
    let dir = tempfile::tempdir().unwrap();
    let root = long_name(dir.path());
    let a = root.join("a.txt");
    let b = root.join("b folder");
    let dest = root.join("Backup");
    std::fs::write(&a, b"a").unwrap();
    std::fs::create_dir(&b).unwrap();
    std::fs::create_dir(&dest).unwrap();

    // The drag's items, as Explorer hands them: a shell data object.
    let items = [pidl(&a), pidl(&b)];
    let array =
        unsafe { SHCreateShellItemArrayFromIDLists(&items.map(|p| p as *const ITEMIDLIST)) }
            .unwrap();
    let data: IDataObject = unsafe { array.BindToHandler(None, &BHID_DataObject) }.unwrap();
    let folder = pidl(&dest);

    let handler: IContextMenu = ComObject::new(DropMenu::default()).into_interface();
    let init: IShellExtInit = handler.cast().unwrap();
    unsafe { init.Initialize(Some(folder as *const ITEMIDLIST), &data, None) }.unwrap();

    // A plain left-drop asks only for the default: Windows' own copy stays.
    let menu = unsafe { CreatePopupMenu() }.unwrap();
    let hr = unsafe { handler.QueryContextMenu(menu, 0, 100, 0x7FFF, CMF_DEFAULTONLY) };
    assert_eq!(hr.0, 0);
    assert_eq!(unsafe { GetMenuItemCount(Some(menu)) }, 0);

    // A right-drop: the two items, ids reserved for both.
    let hr = unsafe { handler.QueryContextMenu(menu, 0, 100, 0x7FFF, CMF_NORMAL) };
    assert_eq!(hr.0, 2, "success carrying the two command ids used");
    assert_eq!(menu_text(menu, 0), "Copy here with Freally File Manager");
    assert_eq!(menu_text(menu, 1), "Move here with Freally File Manager");

    // A click on each: Freally starts on the folder the drag ended on.
    *CAPTURE.lock().unwrap() = Some(Vec::new());
    for offset in [0usize, 1] {
        let info = CMINVOKECOMMANDINFO {
            cbSize: std::mem::size_of::<CMINVOKECOMMANDINFO>() as u32,
            lpVerb: PCSTR(offset as *const u8),
            ..Default::default()
        };
        unsafe { handler.InvokeCommand(&info) }.unwrap();
    }
    let calls = CAPTURE.lock().unwrap().take().unwrap();
    let os = |s: &str| OsString::from(s);
    for (call, verb) in calls.iter().zip(["copy", "move"]) {
        assert!(
            call[0]
                .to_string_lossy()
                .ends_with("freally-file-manager.exe"),
            "{call:?}"
        );
        assert_eq!(
            call[1..],
            [
                os("--enqueue"),
                os(verb),
                os("--destination"),
                dest.clone().into_os_string(),
                os("--"),
                a.clone().into_os_string(),
                b.clone().into_os_string(),
            ]
        );
    }
    assert_eq!(calls.len(), 2);

    unsafe {
        let _ = DestroyMenu(menu);
        for p in items.into_iter().chain([folder]) {
            CoTaskMemFree(Some(p as *const _));
        }
    }
}
