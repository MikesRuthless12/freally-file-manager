//! The default copy handler at the folder's drop: Explorer's Ctrl+V, its
//! menu's Paste and a drag between folders all end as a drop on the target
//! folder's drop target. Here that drop is handed to Freally before any
//! copy starts.
//!
//! Found 2026-11-17 on Windows 11 build 26300 (owner: *"it didn't take
//! over for my app being the default"*): Explorer's paste no longer passes
//! through the shell's `IFileOperation` table ([`crate::interceptor`]
//! wrapped it, and was never called), so the catch moved up to the drop,
//! which every paste and drag still goes through. The `IFileOperation`
//! layer stays for whatever still uses it.
//!
//! **How.** Two method tables shared by every instance in the process are
//! wrapped, once:
//! - the file system folder's (`IShellFolder`): `CreateViewObject` and
//!   `GetUIObjectOf`, so each drop target a folder hands out is known with
//!   the folder it drops into (the folder itself, or the subfolder an item
//!   was dropped on);
//! - its drop target's (`IDropTarget`): `DragEnter` (a right-button drag
//!   is noted, its menu stays Windows'), `Drop` (the hand-off) and
//!   `Release` (a target that is gone is forgotten).
//!
//! A drop Freally takes is cancelled for Windows (`DragLeave`, no effect):
//! nothing is copied, moved or deleted by Explorer, and Freally does the
//! job, or asks, as Settings say. Anything unknown (a drop target not
//! known with its folder, an item not on disk, a link, a right-button
//! drag, a drop into the folder the items are in, the copy handler set to
//! Windows) goes on to Windows untouched. Nothing here may panic: it runs
//! inside `explorer.exe`.
#![cfg(windows)]

use std::collections::HashMap;
use std::ffi::{OsStr, OsString, c_void};
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use windows::Win32::Foundation::{E_FAIL, HWND, POINTL, S_OK};
use windows::Win32::System::Com::{
    CoTaskMemFree, DVASPECT_CONTENT, FORMATETC, IDataObject, TYMED_HGLOBAL,
};
use windows::Win32::System::DataExchange::RegisterClipboardFormatW;
use windows::Win32::System::Memory::{PAGE_PROTECTION_FLAGS, PAGE_READWRITE, VirtualProtect};
use windows::Win32::System::Ole::{
    DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_MOVE, DROPEFFECT_NONE, IDropTarget, IDropTarget_Vtbl,
    ReleaseStgMedium,
};
use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::{
    BHID_SFObject, IPersistFolder2, IShellFolder, IShellFolder_Vtbl, IShellItem,
    SHCreateItemFromIDList, SHCreateItemFromParsingName, SHCreateItemWithParent,
};
use windows::core::{GUID, HRESULT, IUnknown, Interface, PCWSTR, w};

use crate::interceptor::{Queued, engine, item_path, items_paths, log, plan, store_slot, wide};

type CreateViewObjectFn =
    unsafe extern "system" fn(*mut c_void, HWND, *const GUID, *mut *mut c_void) -> HRESULT;
type GetUiObjectOfFn = unsafe extern "system" fn(
    *mut c_void,
    HWND,
    u32,
    *const *const ITEMIDLIST,
    *const GUID,
    *const u32,
    *mut *mut c_void,
) -> HRESULT;
type DragEnterFn = unsafe extern "system" fn(
    *mut c_void,
    *mut c_void,
    MODIFIERKEYS_FLAGS,
    POINTL,
    *mut DROPEFFECT,
) -> HRESULT;
type DragLeaveFn = unsafe extern "system" fn(*mut c_void) -> HRESULT;
type ReleaseFn = unsafe extern "system" fn(*mut c_void) -> u32;

#[derive(Clone, Copy)]
struct Originals {
    create_view_object: CreateViewObjectFn,
    get_ui_object_of: GetUiObjectOfFn,
    drag_enter: DragEnterFn,
    drag_leave: DragLeaveFn,
    drop: DragEnterFn,
    release: ReleaseFn,
    /// The drop target table wrapped (only its drop targets are known).
    drop_table: usize,
}

static ORIGINALS: OnceLock<Originals> = OnceLock::new();

/// Where each known drop target drops, and whether the drag over it now
/// is a right-button one.
#[derive(Debug, Clone)]
struct Target {
    dest: OsString,
    right_drag: bool,
}

static TARGETS: Mutex<Option<HashMap<usize, Target>>> = Mutex::new(None);

const MK_RBUTTON: u32 = 0x2;
const MK_SHIFT: u32 = 0x4;
const MK_CONTROL: u32 = 0x8;
const MK_ALT: u32 = 0x20;

/// Copy or move, for a drop Freally may take; `None` for Windows (a
/// link). Pure: the whole rule.
///
/// - The effects the source allows decide when only one of copy and move
///   is allowed (a paste of cut files allows only move; of copied ones,
///   only copy).
/// - Then the keys, as in Explorer: Shift moves, Ctrl copies, Alt or
///   Ctrl+Shift makes a link (Windows').
/// - Then the source's preferred effect (a cut on the clipboard).
/// - Then Explorer's default: a move on the same drive, a copy to another.
pub fn copy_or_move(
    keys: u32,
    allowed: u32,
    preferred: Option<u32>,
    sources: &[OsString],
    dest: &OsStr,
) -> Option<bool> {
    let can_copy = allowed & DROPEFFECT_COPY.0 != 0;
    let can_move = allowed & DROPEFFECT_MOVE.0 != 0;
    match (can_copy, can_move) {
        (false, false) => return None,
        (true, false) => return Some(false),
        (false, true) => return Some(true),
        (true, true) => {}
    }
    if keys & MK_ALT != 0 || (keys & MK_CONTROL != 0 && keys & MK_SHIFT != 0) {
        return None;
    }
    if keys & MK_SHIFT != 0 {
        return Some(true);
    }
    if keys & MK_CONTROL != 0 {
        return Some(false);
    }
    if let Some(p) = preferred {
        if p & DROPEFFECT_MOVE.0 != 0 && p & DROPEFFECT_COPY.0 == 0 {
            return Some(true);
        }
        if p & DROPEFFECT_COPY.0 != 0 {
            return Some(false);
        }
    }
    let drive = |p: &OsStr| -> String {
        Path::new(p)
            .components()
            .next()
            .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
            .unwrap_or_default()
    };
    let to = drive(dest);
    Some(!sources.is_empty() && sources.iter().all(|s| drive(s) == to))
}

/// Wrap the folder's and its drop target's tables, once per process.
///
/// # Safety
/// Writes method pointers into the shell's own tables (made writable for
/// the moment, their protection put back), each with one atomic
/// pointer-sized store ([`crate::interceptor::store_slot`]), so a call on
/// another thread sees the old entry or the new one. Needs COM on this
/// thread. Should the second table fail, the first one's hooks only note
/// targets, and drops fall back to Explorer's own.
pub unsafe fn patch() -> windows::core::Result<()> {
    // A folder on disk that is always there: this process's temp folder.
    let temp = wide(std::env::temp_dir().as_os_str());
    let item: IShellItem = unsafe { SHCreateItemFromParsingName(PCWSTR(temp.as_ptr()), None) }?;
    let folder: IShellFolder = unsafe { item.BindToHandler(None, &BHID_SFObject) }?;
    let target: IDropTarget = unsafe { folder.CreateViewObject(HWND::default()) }?;

    let folder_table = unsafe { *(folder.as_raw() as *mut *mut IShellFolder_Vtbl) };
    let drop_table = unsafe { *(target.as_raw() as *mut *mut IDropTarget_Vtbl) };
    if folder_table.is_null() || drop_table.is_null() {
        return Err(E_FAIL.into());
    }
    // Read through shared references; written below only through the raw
    // table pointers (B-18).
    let f = unsafe { &*folder_table };
    let d = unsafe { &*drop_table };
    if d.Drop as usize == hooked_drop as *const () as usize {
        return Ok(()); // already ours
    }
    let originals = Originals {
        create_view_object: f.CreateViewObject,
        get_ui_object_of: f.GetUIObjectOf,
        drag_enter: d.DragEnter,
        drag_leave: d.DragLeave,
        drop: d.Drop,
        release: d.base__.Release,
        drop_table: drop_table as usize,
    };
    if ORIGINALS.set(originals).is_err() {
        return Ok(());
    }
    crate::interceptor::pin_this_module();
    unsafe {
        write_table(
            folder_table as *const c_void,
            std::mem::size_of::<IShellFolder_Vtbl>(),
            // SAFETY: aligned method slots of the live table, writable now.
            || {
                store_slot(
                    &raw mut (*folder_table).CreateViewObject,
                    hooked_create_view_object,
                );
                store_slot(
                    &raw mut (*folder_table).GetUIObjectOf,
                    hooked_get_ui_object_of,
                );
            },
        )?;
        write_table(
            drop_table as *const c_void,
            std::mem::size_of::<IDropTarget_Vtbl>(),
            // SAFETY: aligned method slots of the live table, writable now.
            || {
                store_slot(&raw mut (*drop_table).DragEnter, hooked_drag_enter);
                store_slot(&raw mut (*drop_table).Drop, hooked_drop);
                store_slot(&raw mut (*drop_table).base__.Release, hooked_release);
            },
        )?;
    }
    Ok(())
}

/// # Safety
/// `table` is a method table of `size` bytes in this process.
unsafe fn write_table(
    table: *const c_void,
    size: usize,
    write: impl FnOnce(),
) -> windows::core::Result<()> {
    let mut old = PAGE_PROTECTION_FLAGS(0);
    unsafe { VirtualProtect(table, size, PAGE_READWRITE, &mut old) }?;
    write();
    let mut ignored = PAGE_PROTECTION_FLAGS(0);
    unsafe { VirtualProtect(table, size, old, &mut ignored) }?;
    Ok(())
}

/// A folder's own path on disk, from the folder object.
fn folder_path(folder: *mut c_void) -> Option<OsString> {
    // SAFETY: borrowed for this call only; the id list is ours to free.
    unsafe {
        let unknown = IUnknown::from_raw_borrowed(&folder)?;
        let persist = unknown.cast::<IPersistFolder2>().ok()?;
        let id = persist.GetCurFolder().ok()?;
        let item: windows::core::Result<IShellItem> = SHCreateItemFromIDList(id);
        CoTaskMemFree(Some(id as *const c_void));
        item.ok().and_then(|i| item_path(&i))
    }
}

/// Note a drop target the folder handed out, if it is one of the wrapped
/// kind and drops into a folder on disk.
fn remember(target: *mut c_void, dest: Option<OsString>) {
    let Some(o) = ORIGINALS.get() else { return };
    if target.is_null() {
        return;
    }
    // SAFETY: a COM object's first field is its method table.
    let table = unsafe { *(target as *const usize) };
    if table != o.drop_table {
        return;
    }
    let dest = dest.filter(|d| Path::new(d).is_dir());
    let mut targets = TARGETS.lock().unwrap_or_else(|e| e.into_inner());
    record(
        targets.get_or_insert_with(HashMap::new),
        target as usize,
        dest,
    );
}

/// Note the drop target at `key`: dropping into `dest`, or into no folder
/// this hook handles. Whatever was noted at `key` before goes first: it was
/// an earlier object at the same address (one released through another
/// interface, which the Release hook never saw), and a target that drops
/// into no folder on disk returned early and inherited its folder
/// (Gemini's review, B-17).
fn record(targets: &mut HashMap<usize, Target>, key: usize, dest: Option<OsString>) {
    targets.remove(&key);
    if let Some(dest) = dest {
        targets.insert(
            key,
            Target {
                dest,
                right_drag: false,
            },
        );
    }
}

fn target_of(this: *mut c_void) -> Option<Target> {
    TARGETS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()?
        .get(&(this as usize))
        .cloned()
}

unsafe extern "system" fn hooked_create_view_object(
    this: *mut c_void,
    owner: HWND,
    riid: *const GUID,
    out: *mut *mut c_void,
) -> HRESULT {
    let Some(o) = ORIGINALS.get() else {
        return E_FAIL;
    };
    let hr = unsafe { (o.create_view_object)(this, owner, riid, out) };
    // SAFETY: COM hands valid pointers; read only after success.
    if hr.is_ok() && !riid.is_null() && !out.is_null() && unsafe { *riid } == IDropTarget::IID {
        remember(unsafe { *out }, folder_path(this));
    }
    hr
}

unsafe extern "system" fn hooked_get_ui_object_of(
    this: *mut c_void,
    owner: HWND,
    count: u32,
    children: *const *const ITEMIDLIST,
    riid: *const GUID,
    reserved: *const u32,
    out: *mut *mut c_void,
) -> HRESULT {
    let Some(o) = ORIGINALS.get() else {
        return E_FAIL;
    };
    let hr = unsafe { (o.get_ui_object_of)(this, owner, count, children, riid, reserved, out) };
    // SAFETY: COM hands valid pointers; read only after success.
    if hr.is_ok()
        && count == 1
        && !children.is_null()
        && !riid.is_null()
        && !out.is_null()
        && unsafe { *riid } == IDropTarget::IID
    {
        // Dropped on one item of this folder: a subfolder drops into itself.
        let dest = unsafe {
            IUnknown::from_raw_borrowed(&this)
                .and_then(|u| u.cast::<IShellFolder>().ok())
                .and_then(|f| SHCreateItemWithParent::<_, IShellItem>(None, &f, *children).ok())
                .and_then(|i| item_path(&i))
        };
        remember(unsafe { *out }, dest);
    }
    hr
}

unsafe extern "system" fn hooked_drag_enter(
    this: *mut c_void,
    data: *mut c_void,
    keys: MODIFIERKEYS_FLAGS,
    pt: POINTL,
    effect: *mut DROPEFFECT,
) -> HRESULT {
    let Some(o) = ORIGINALS.get() else {
        return E_FAIL;
    };
    if let Some(t) = TARGETS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_mut()
        .and_then(|m| m.get_mut(&(this as usize)))
    {
        t.right_drag = keys.0 & MK_RBUTTON != 0;
    }
    unsafe { (o.drag_enter)(this, data, keys, pt, effect) }
}

/// The source's preferred effect ("Preferred DropEffect": a cut on the
/// clipboard says move).
fn preferred_effect(data: &IDataObject) -> Option<u32> {
    // SAFETY: a registered format's id; the medium is released below.
    unsafe {
        let format = RegisterClipboardFormatW(w!("Preferred DropEffect"));
        if format == 0 {
            return None;
        }
        let request = FORMATETC {
            cfFormat: format as u16,
            ptd: std::ptr::null_mut(),
            dwAspect: DVASPECT_CONTENT.0,
            lindex: -1,
            tymed: TYMED_HGLOBAL.0 as u32,
        };
        let mut medium = data.GetData(&request).ok()?;
        // Only an HGLOBAL of at least four bytes is read (B-16).
        let value = crate::drop::medium_hglobal(&medium).and_then(crate::drop::read_dword);
        ReleaseStgMedium(&mut medium);
        value
    }
}

unsafe extern "system" fn hooked_drop(
    this: *mut c_void,
    data: *mut c_void,
    keys: MODIFIERKEYS_FLAGS,
    pt: POINTL,
    effect: *mut DROPEFFECT,
) -> HRESULT {
    let Some(o) = ORIGINALS.get() else {
        return E_FAIL;
    };
    if let Some(handled) = unsafe { take_drop(o, this, data, keys, effect) } {
        return handled;
    }
    unsafe { (o.drop)(this, data, keys, pt, effect) }
}

/// The drop for Freally, or `None` for Windows.
///
/// # Safety
/// The arguments are `Drop`'s own.
unsafe fn take_drop(
    o: &Originals,
    this: *mut c_void,
    data: *mut c_void,
    keys: MODIFIERKEYS_FLAGS,
    effect: *mut DROPEFFECT,
) -> Option<HRESULT> {
    let target = target_of(this);
    let engine = engine();
    let allowed = if effect.is_null() {
        0
    } else {
        unsafe { (*effect).0 }
    };
    let Some(target) = target else {
        log(&format!(
            "drop: a target not known with its folder (engine={engine})"
        ));
        return None;
    };
    if engine != "freally" && engine != "ask" {
        log(&format!(
            "drop into {}: engine={engine}, Windows'",
            target.dest.to_string_lossy()
        ));
        return None;
    }
    if target.right_drag {
        log("drop: a right-button drag, Windows' menu");
        return None;
    }
    let sources = items_paths(data);
    // SAFETY: borrowed for this call only.
    let preferred = unsafe { IUnknown::from_raw_borrowed(&data) }
        .and_then(|u| u.cast::<IDataObject>().ok())
        .and_then(|d| preferred_effect(&d));
    let is_move = copy_or_move(
        keys.0,
        allowed,
        preferred,
        sources.as_deref().unwrap_or_default(),
        &target.dest,
    );
    log(&format!(
        "drop into {} keys={:#x} allowed={allowed:#x} preferred={preferred:?} sources={} move={is_move:?}",
        target.dest.to_string_lossy(),
        keys.0,
        sources
            .as_ref()
            .map_or("unreadable".to_string(), |s| s.len().to_string()),
    ));
    let is_move = is_move?;
    let queued = [Queued {
        is_move,
        sources,
        dest: Some(target.dest.clone()),
    }];
    let handoff = plan(&engine, &queued)?;
    let verb = if handoff.is_move {
        crate::spawn::Verb::Move
    } else {
        crate::spawn::Verb::Copy
    };
    let spawned = crate::spawn::spawn_handoff(verb, &handoff.dest, &handoff.sources);
    log(&format!(
        "drop handoff {}",
        match &spawned {
            Ok(()) => "ok".to_string(),
            Err(e) => e.to_string(),
        }
    ));
    spawned.ok()?;
    // Freally has it: the drop ends for Windows with nothing done.
    unsafe {
        let _ = (o.drag_leave)(this);
        if !effect.is_null() {
            *effect = DROPEFFECT_NONE;
        }
    }
    Some(S_OK)
}

unsafe extern "system" fn hooked_release(this: *mut c_void) -> u32 {
    let Some(o) = ORIGINALS.get() else { return 0 };
    // The entry is removed after the release, not under the lock around it:
    // a Release can run destructors that release more objects (and re-enter
    // here). Should a new target take this address in between, its fresh
    // entry is what goes, and its drop falls back to Explorer's own: safe.
    let left = unsafe { (o.release)(this) };
    if left == 0
        && let Some(m) = TARGETS.lock().unwrap_or_else(|e| e.into_inner()).as_mut()
    {
        m.remove(&(this as usize));
    }
    left
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B-17 (Gemini, 2026-12-01): a drop target released through another
    /// interface left its entry behind; a new target at the same address
    /// that drops into no folder on disk (the Recycle Bin) was then sent to
    /// the old folder, because its own note returned early.
    #[test]
    fn a_new_target_at_a_reused_address_forgets_the_old_folder() {
        let mut targets = HashMap::new();
        record(&mut targets, 0x1000, Some(OsString::from("C:/Old")));
        record(&mut targets, 0x1000, None);
        assert!(!targets.contains_key(&0x1000), "the old folder was kept");
        record(&mut targets, 0x1000, Some(OsString::from("C:/New")));
        assert_eq!(targets[&0x1000].dest, OsString::from("C:/New"));
    }

    const COPY: u32 = 1;
    const MOVE: u32 = 2;
    const LINK: u32 = 4;

    fn s(p: &[&str]) -> Vec<OsString> {
        p.iter().map(OsString::from).collect()
    }

    #[test]
    fn a_paste_does_what_the_clipboard_says() {
        let src = s(&[r"C:\a\x.txt"]);
        assert_eq!(
            copy_or_move(0, MOVE, Some(MOVE), &src, OsStr::new(r"C:\b")),
            Some(true),
            "cut, then paste"
        );
        assert_eq!(
            copy_or_move(0, COPY | LINK, Some(COPY | LINK), &src, OsStr::new(r"C:\b")),
            Some(false),
            "copy, then paste"
        );
        // Ctrl is down for Ctrl+V: a cut is still a move.
        assert_eq!(
            copy_or_move(MK_CONTROL, MOVE, Some(MOVE), &src, OsStr::new(r"C:\b")),
            Some(true)
        );
    }

    #[test]
    fn a_drag_follows_explorer() {
        let all = COPY | MOVE | LINK;
        let src = s(&[r"C:\a\x.txt"]);
        assert_eq!(
            copy_or_move(0, all, None, &src, OsStr::new(r"C:\b")),
            Some(true),
            "same drive: move"
        );
        assert_eq!(
            copy_or_move(0, all, None, &src, OsStr::new(r"D:\b")),
            Some(false),
            "another drive: copy"
        );
        assert_eq!(
            copy_or_move(MK_SHIFT, all, None, &src, OsStr::new(r"D:\b")),
            Some(true),
            "Shift moves"
        );
        assert_eq!(
            copy_or_move(MK_CONTROL, all, None, &src, OsStr::new(r"C:\b")),
            Some(false),
            "Ctrl copies"
        );
        assert_eq!(
            copy_or_move(MK_ALT, all, None, &src, OsStr::new(r"D:\b")),
            None,
            "Alt links: Windows'"
        );
        assert_eq!(
            copy_or_move(MK_CONTROL | MK_SHIFT, all, None, &src, OsStr::new(r"D:\b")),
            None,
            "Ctrl+Shift links"
        );
        assert_eq!(
            copy_or_move(0, LINK, None, &src, OsStr::new(r"D:\b")),
            None,
            "only a link allowed"
        );
        assert_eq!(
            copy_or_move(0, COPY, None, &src, OsStr::new(r"C:\b")),
            Some(false),
            "a source that only copies"
        );
    }

    #[test]
    fn mixed_drives_copy() {
        let src = s(&[r"C:\a\x.txt", r"D:\y.txt"]);
        assert_eq!(
            copy_or_move(0, COPY | MOVE, None, &src, OsStr::new(r"C:\b")),
            Some(false)
        );
    }
}
