//! The default copy handler, inside Explorer: a paste (Ctrl+V, the menu's
//! Paste) or a drop that copies or moves files between folders is handed
//! to Freally File Manager, which asks (Windows Explorer or Freally) or
//! copies, as its Settings say.
//!
//! Owner, 2026-11-17, choosing to take over Explorer's own Ctrl+V and
//! drag; *"the copy/paste right-click context menu item for Desktop/
//! Windows Explorer, it should ask when you do that too"*.
//!
//! **Where it catches them.** Ctrl+V, the menu's Paste and a drop all end
//! in the target folder's drop target, which performs the copy with the
//! shell's file operation object (`IFileOperation`). Every instance in a
//! process shares one method table: the copy and move calls are wrapped
//! there, once, so the items and the destination are known, and the final
//! "perform" either goes on to Windows (as before) or, for a plain file
//! copy or move between folders, hands the job to Freally instead.
//!
//! **Safety, in someone else's process.** Release builds abort on a panic,
//! and this runs inside `explorer.exe`: nothing here can panic (no
//! unwrap, no indexing; a poisoned lock is taken as is). Anything unknown
//! (an item that isn't a file on disk, a mixed operation, the Recycle
//! Bin, a copy into the folder it came from, Freally not found, the copy
//! handler set to Windows) goes on to Windows' own copy untouched. The
//! module is pinned once the table points into it, so Explorer can never
//! unload code it still calls.
#![cfg(windows)]

use std::collections::HashMap;
use std::ffi::{OsStr, OsString, c_void};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use windows::Win32::Foundation::{E_FAIL, HMODULE, S_OK};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree, IDataObject,
};
use windows::Win32::System::LibraryLoader::{
    GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_PIN, GetModuleFileNameW,
    GetModuleHandleExW,
};
use windows::Win32::System::Memory::{PAGE_PROTECTION_FLAGS, PAGE_READWRITE, VirtualProtect};
use windows::Win32::UI::Shell::{
    FileOperation, IEnumShellItems, IFileOperation, IFileOperation_Vtbl, IPersistIDList,
    IShellItem, IShellItemArray, SHCreateItemFromIDList, SHCreateShellItemArrayFromDataObject,
    SIGDN_FILESYSPATH,
};
use windows::core::{HRESULT, IUnknown, Interface, PCWSTR};

use crate::consts::{COPY_HANDLER_KEY, COPY_HANDLER_VALUE};

type ItemsFn = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void) -> HRESULT;
type ItemFn = unsafe extern "system" fn(
    *mut c_void,
    *mut c_void,
    *mut c_void,
    PCWSTR,
    *mut c_void,
) -> HRESULT;
type PerformFn = unsafe extern "system" fn(*mut c_void) -> HRESULT;
type ReleaseFn = unsafe extern "system" fn(*mut c_void) -> u32;

/// The table's own entries, called for everything this module passes on.
#[derive(Clone, Copy)]
struct Originals {
    copy_items: ItemsFn,
    move_items: ItemsFn,
    copy_item: ItemFn,
    move_item: ItemFn,
    perform: PerformFn,
    release: ReleaseFn,
}

static ORIGINALS: OnceLock<Originals> = OnceLock::new();

/// Test door: how many times each wrapped entry was reached
/// (copy/move items, copy/move item, perform).
#[doc(hidden)]
pub static REACHED: [std::sync::atomic::AtomicUsize; 3] = [
    std::sync::atomic::AtomicUsize::new(0),
    std::sync::atomic::AtomicUsize::new(0),
    std::sync::atomic::AtomicUsize::new(0),
];

static INSTALLED: AtomicBool = AtomicBool::new(false);

/// One copy or move queued on a file operation. `sources` / `dest` are
/// `None` when an item is not a file on disk (a phone, a zip, a library).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Queued {
    pub is_move: bool,
    pub sources: Option<Vec<OsString>>,
    pub dest: Option<OsString>,
}

/// What a whole operation becomes when Freally takes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Handoff {
    pub is_move: bool,
    pub dest: OsString,
    pub sources: Vec<OsString>,
}

/// Queued copies and moves, by file operation (its address).
static PENDING: Mutex<Option<HashMap<usize, Vec<Queued>>>> = Mutex::new(None);

/// Test door: the copy handler as if read from the registry.
#[doc(hidden)]
pub static ENGINE_OVERRIDE: Mutex<Option<String>> = Mutex::new(None);

/// Who copies, as Freally's Settings last wrote it (`ask`, `freally`,
/// `windows`). Nothing written: Windows.
pub(crate) fn engine() -> String {
    let forced = ENGINE_OVERRIDE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    if forced.is_none() && scroll_lock_hands_to_windows() {
        return "windows".to_string();
    }
    forced
        .or_else(|| crate::registry::read_sz(COPY_HANDLER_KEY, COPY_HANDLER_VALUE))
        .unwrap_or_else(|| "windows".to_string())
}

/// "Only when Scroll Lock is off" is set and Scroll Lock is on.
fn scroll_lock_hands_to_windows() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_SCROLL};
    let wanted = crate::registry::read_sz(COPY_HANDLER_KEY, crate::consts::SCROLL_LOCK_VALUE)
        .is_some_and(|v| v == "1");
    // SAFETY: a read of this thread's keyboard state.
    wanted && unsafe { GetKeyState(VK_SCROLL.0 as i32) } & 1 == 1
}

/// Whether Freally takes this operation, and how. Pure: the whole rule.
///
/// Freally takes it only when the copy handler is Freally or ask, and
/// every queued item is a plain copy (or every one a plain move) of files
/// on disk into one folder on disk that is not the folder they are in,
/// and none comes out of the Recycle Bin. Anything else is Windows'.
pub fn plan(engine: &str, queued: &[Queued]) -> Option<Handoff> {
    if engine != "freally" && engine != "ask" {
        return None;
    }
    let first = queued.first()?;
    let dest = first.dest.clone()?;
    let mut sources = Vec::new();
    for q in queued {
        if q.is_move != first.is_move || q.dest.as_deref() != Some(dest.as_os_str()) {
            return None;
        }
        for src in q.sources.as_ref()? {
            let lower = src.to_string_lossy().to_lowercase();
            if lower.contains("\\$recycle.bin\\") {
                return None;
            }
            if Path::new(src)
                .parent()
                .is_some_and(|p| same_path(p.as_os_str(), &dest))
            {
                return None;
            }
            // A folder dropped on itself or one of its own subfolders:
            // Windows refuses it and says why.
            if same_path(src, &dest) || inside(&dest, src) {
                return None;
            }
            sources.push(src.clone());
        }
    }
    (!sources.is_empty()).then_some(Handoff {
        is_move: first.is_move,
        dest,
        sources,
    })
}

/// Whether `path` lies inside `folder` (any case, by whole names).
fn inside(path: &OsStr, folder: &OsStr) -> bool {
    let norm = |s: &OsStr| {
        s.to_string_lossy()
            .replace('/', "\\")
            .trim_end_matches('\\')
            .to_lowercase()
    };
    norm(path).starts_with(&format!("{}\\", norm(folder)))
}

pub(crate) fn same_path(a: &OsStr, b: &OsStr) -> bool {
    let norm = |s: &OsStr| {
        s.to_string_lossy()
            .trim_end_matches(['\\', '/'])
            .to_lowercase()
    };
    norm(a) == norm(b)
}

/// Wrap the file operation's table, once per process. Needs COM on this
/// thread (every Explorer thread has it). `false` if it could not.
pub fn install() -> bool {
    if INSTALLED.swap(true, Ordering::SeqCst) {
        return true;
    }
    // SAFETY: see `patch`.
    let result = unsafe { patch() };
    // The drop layer (crate::drop_hook): where Explorer's paste and drag
    // are caught on builds whose paste skips IFileOperation.
    // SAFETY: see `drop_hook::patch`.
    let dropped = unsafe { crate::drop_hook::patch() };
    let said = |r: &windows::core::Result<()>| match r {
        Ok(()) => "ok".to_string(),
        Err(e) => e.message(),
    };
    log(&format!(
        "install file-operation {} drop {}",
        said(&result),
        said(&dropped)
    ));
    let ok = result.is_ok() || dropped.is_ok();
    if !ok {
        INSTALLED.store(false, Ordering::SeqCst);
    }
    ok
}

/// [`install`], in Explorer only: the DLL is also loaded by any program
/// that shows a folder (an Open dialog), and is left alone there.
pub fn install_in_explorer() -> bool {
    // ⛔ Every message Explorer handles passes through here: once in, one
    // atomic read and nothing more (it read its own module path, under the
    // loader lock, on every message: 2026-11-21).
    if INSTALLED.load(Ordering::Relaxed) {
        return true;
    }
    let mut buf = [0u16; 520];
    // SAFETY: NULL module = this process's executable; the buffer is ours.
    let len = unsafe { GetModuleFileNameW(None, &mut buf) } as usize;
    let exe = OsString::from_wide(buf.get(..len).unwrap_or_default());
    let is_explorer = Path::new(&exe)
        .file_name()
        .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("explorer.exe"));
    is_explorer && install()
}

/// Point one method slot at `hook` with a single aligned, pointer-sized
/// atomic store, so a call on another thread reads the old entry or the new
/// one. Plain writes through a `&mut` to a table other threads are calling
/// through were a data race (Gemini's review, B-18).
///
/// # Safety
/// `slot` is an aligned, writable method slot of a live table, and `F` is a
/// function pointer type (one pointer wide).
pub(crate) unsafe fn store_slot<F: Copy>(slot: *mut F, hook: F) {
    const { assert!(std::mem::size_of::<F>() == std::mem::size_of::<usize>()) };
    // SAFETY: F is pointer-sized (checked above); the slot is aligned and
    // writable per this function's contract.
    unsafe {
        let value: usize = std::mem::transmute_copy(&hook);
        std::sync::atomic::AtomicUsize::from_ptr(slot.cast::<usize>())
            .store(value, std::sync::atomic::Ordering::Release);
    }
}

/// # Safety
/// Writes six method pointers into the shell's own `IFileOperation` table
/// (made writable for the moment, its protection put back), each with
/// [`store_slot`].
unsafe fn patch() -> windows::core::Result<()> {
    let op: IFileOperation =
        unsafe { CoCreateInstance(&FileOperation, None, CLSCTX_INPROC_SERVER) }?;
    let table = unsafe { *(op.as_raw() as *mut *mut IFileOperation_Vtbl) };
    if table.is_null() {
        return Err(E_FAIL.into());
    }
    // Read through a shared reference; written below only through `table`.
    let t = unsafe { &*table };
    if t.PerformOperations as usize == hooked_perform as *const () as usize {
        return Ok(()); // already ours (a second copy of this module)
    }
    let originals = Originals {
        copy_items: t.CopyItems,
        move_items: t.MoveItems,
        copy_item: t.CopyItem,
        move_item: t.MoveItem,
        perform: t.PerformOperations,
        release: t.base__.Release,
    };
    if ORIGINALS.set(originals).is_err() {
        return Ok(());
    }
    pin_this_module();
    let size = std::mem::size_of::<IFileOperation_Vtbl>();
    let mut old = PAGE_PROTECTION_FLAGS(0);
    unsafe { VirtualProtect(table as *const c_void, size, PAGE_READWRITE, &mut old) }?;
    // SAFETY: each is an aligned method slot of the live table, writable now.
    unsafe {
        store_slot(&raw mut (*table).CopyItems, hooked_copy_items);
        store_slot(&raw mut (*table).MoveItems, hooked_move_items);
        store_slot(&raw mut (*table).CopyItem, hooked_copy_item);
        store_slot(&raw mut (*table).MoveItem, hooked_move_item);
        store_slot(&raw mut (*table).PerformOperations, hooked_perform);
        store_slot(&raw mut (*table).base__.Release, hooked_release);
    }
    let mut ignored = PAGE_PROTECTION_FLAGS(0);
    unsafe { VirtualProtect(table as *const c_void, size, old, &mut ignored) }?;
    Ok(())
}

/// Keep this DLL loaded for the life of the process: the table points
/// into it from now on.
pub(crate) fn pin_this_module() {
    let mut module = HMODULE::default();
    // SAFETY: the address is a function of this module; Windows only
    // looks it up and adds the pin.
    let _ = unsafe {
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_PIN,
            PCWSTR(hooked_perform as *const () as *const u16),
            &mut module,
        )
    };
}

/// Test door: the last copy or move queued.
#[doc(hidden)]
pub static LAST_QUEUED: Mutex<Option<Queued>> = Mutex::new(None);

/// A line in `%LOCALAPPDATA%\Freally\FileManager\handler\handler.log`
/// when `HKCU\Software\Freally\FileManager\HandlerLog` is `1` (the
/// Explorer pass and a support case turn it on): what the handler saw and
/// chose, per operation. Never fails, never blocks the copy.
pub fn log(msg: &str) {
    if crate::registry::read_sz(COPY_HANDLER_KEY, "HandlerLog").as_deref() != Some("1") {
        return;
    }
    let Some(base) = std::env::var_os("LOCALAPPDATA") else {
        return;
    };
    let dir = std::path::PathBuf::from(base)
        .join("Freally")
        .join("FileManager")
        .join("handler");
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("handler.log"))
    {
        use std::io::Write;
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let _ = writeln!(f, "{secs} pid {} {msg}", std::process::id());
    }
}

fn queue(this: *mut c_void, entry: Queued) {
    log(&format!(
        "queued {} sources={} dest={}",
        if entry.is_move { "move" } else { "copy" },
        entry
            .sources
            .as_ref()
            .map_or("unreadable".to_string(), |s| s.len().to_string()),
        entry.dest.as_ref().map_or("unreadable".to_string(), |d| d
            .to_string_lossy()
            .into_owned()),
    ));
    *LAST_QUEUED.lock().unwrap_or_else(|e| e.into_inner()) = Some(entry.clone());
    let mut pending = PENDING.lock().unwrap_or_else(|e| e.into_inner());
    pending
        .get_or_insert_with(HashMap::new)
        .entry(this as usize)
        .or_default()
        .push(entry);
}

fn take(this: *mut c_void) -> Vec<Queued> {
    let mut pending = PENDING.lock().unwrap_or_else(|e| e.into_inner());
    pending
        .as_mut()
        .and_then(|m| m.remove(&(this as usize)))
        .unwrap_or_default()
}

/// A shell item's path on disk, or `None` (not a file on disk).
pub(crate) fn item_path(item: &IShellItem) -> Option<OsString> {
    // SAFETY: the returned string is ours to free, and is freed.
    unsafe {
        let name = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let text = name.as_wide().to_vec();
        CoTaskMemFree(Some(name.0 as *const c_void));
        (!text.is_empty()).then(|| OsString::from_wide(&text))
    }
}

/// The paths of a copy's items, whichever of the four forms the shell
/// hands over: a shell item array, a data object, an item enumerator, or
/// an item id holder. `None` if any item is not a file on disk.
pub(crate) fn items_paths(items: *mut c_void) -> Option<Vec<OsString>> {
    // SAFETY: borrowed for this call only; the caller still owns it.
    let unknown = unsafe { IUnknown::from_raw_borrowed(&items) }?;
    if let Ok(array) = unknown.cast::<IShellItemArray>() {
        return array_paths(&array);
    }
    if let Ok(data) = unknown.cast::<IDataObject>() {
        // SAFETY: a standard conversion of the caller's data object.
        if let Ok(array) =
            unsafe { SHCreateShellItemArrayFromDataObject::<_, IShellItemArray>(&data) }
            && let Some(paths) = array_paths(&array)
        {
            return Some(paths);
        }
        return crate::drop::dropped_paths(&data)
            .ok()
            .filter(|p| !p.is_empty());
    }
    if let Ok(caller) = unknown.cast::<IEnumShellItems>() {
        // Read from a clone: the operation keeps the caller's enumerator
        // to perform from, and running it to its end left that operation
        // (when Windows performs it) nothing to copy. One that can't clone
        // is read, then reset (Gemini's review, B-93).
        // SAFETY: plain calls on the caller's enumerator.
        let (list, reset_after) = match unsafe { caller.Clone() } {
            Ok(copy) => (copy, false),
            Err(_) => (caller.clone(), true),
        };
        let mut out = Vec::new();
        let read = (|| {
            loop {
                let mut got = [None];
                let mut fetched = 0u32;
                // SAFETY: one item at a time into our own slot.
                let hr = unsafe { list.Next(&mut got, Some(&mut fetched)) };
                if hr.is_err() || fetched == 0 {
                    return Some(());
                }
                let [Some(item)] = got else {
                    return Some(());
                };
                out.push(item_path(&item)?);
            }
        })();
        if reset_after {
            // SAFETY: rewinds the caller's enumerator to its start.
            let _ = unsafe { caller.Reset() };
        }
        read?;
        return (!out.is_empty()).then_some(out);
    }
    if let Ok(holder) = unknown.cast::<IPersistIDList>() {
        // SAFETY: the id list returned is ours to free, and is freed.
        unsafe {
            let id = holder.GetIDList().ok()?;
            let item: windows::core::Result<IShellItem> = SHCreateItemFromIDList(id);
            CoTaskMemFree(Some(id as *const c_void));
            return item.ok().and_then(|i| item_path(&i)).map(|p| vec![p]);
        }
    }
    None
}

fn array_paths(array: &IShellItemArray) -> Option<Vec<OsString>> {
    // SAFETY: plain reads of the array.
    let count = unsafe { array.GetCount() }.ok()?;
    let mut out = Vec::new();
    for i in 0..count {
        let item = unsafe { array.GetItemAt(i) }.ok()?;
        out.push(item_path(&item)?);
    }
    Some(out)
}

fn one_path(item: *mut c_void) -> Option<OsString> {
    // SAFETY: borrowed for this call only.
    let unknown = unsafe { IUnknown::from_raw_borrowed(&item) }?;
    item_path(&unknown.cast::<IShellItem>().ok()?)
}

unsafe extern "system" fn hooked_copy_items(
    this: *mut c_void,
    items: *mut c_void,
    dest: *mut c_void,
) -> HRESULT {
    REACHED[0].fetch_add(1, Ordering::SeqCst);
    let Some(o) = ORIGINALS.get() else {
        return E_FAIL;
    };
    let hr = unsafe { (o.copy_items)(this, items, dest) };
    if hr.is_ok() {
        queue(
            this,
            Queued {
                is_move: false,
                sources: items_paths(items),
                dest: one_path(dest),
            },
        );
    }
    hr
}

unsafe extern "system" fn hooked_move_items(
    this: *mut c_void,
    items: *mut c_void,
    dest: *mut c_void,
) -> HRESULT {
    REACHED[0].fetch_add(1, Ordering::SeqCst);
    let Some(o) = ORIGINALS.get() else {
        return E_FAIL;
    };
    let hr = unsafe { (o.move_items)(this, items, dest) };
    if hr.is_ok() {
        queue(
            this,
            Queued {
                is_move: true,
                sources: items_paths(items),
                dest: one_path(dest),
            },
        );
    }
    hr
}

unsafe extern "system" fn hooked_copy_item(
    this: *mut c_void,
    item: *mut c_void,
    dest: *mut c_void,
    name: PCWSTR,
    sink: *mut c_void,
) -> HRESULT {
    REACHED[1].fetch_add(1, Ordering::SeqCst);
    let Some(o) = ORIGINALS.get() else {
        return E_FAIL;
    };
    let hr = unsafe { (o.copy_item)(this, item, dest, name, sink) };
    if hr.is_ok() {
        // A copy under a new name is Windows' (Freally keeps names).
        let sources = if name.is_null() {
            one_path(item).map(|p| vec![p])
        } else {
            None
        };
        queue(
            this,
            Queued {
                is_move: false,
                sources,
                dest: one_path(dest),
            },
        );
    }
    hr
}

unsafe extern "system" fn hooked_move_item(
    this: *mut c_void,
    item: *mut c_void,
    dest: *mut c_void,
    name: PCWSTR,
    sink: *mut c_void,
) -> HRESULT {
    REACHED[1].fetch_add(1, Ordering::SeqCst);
    let Some(o) = ORIGINALS.get() else {
        return E_FAIL;
    };
    let hr = unsafe { (o.move_item)(this, item, dest, name, sink) };
    if hr.is_ok() {
        let sources = if name.is_null() {
            one_path(item).map(|p| vec![p])
        } else {
            None
        };
        queue(
            this,
            Queued {
                is_move: true,
                sources,
                dest: one_path(dest),
            },
        );
    }
    hr
}

unsafe extern "system" fn hooked_perform(this: *mut c_void) -> HRESULT {
    REACHED[2].fetch_add(1, Ordering::SeqCst);
    let Some(o) = ORIGINALS.get() else {
        return E_FAIL;
    };
    let queued = take(this);
    let engine = engine();
    let planned = plan(&engine, &queued);
    log(&format!(
        "perform engine={engine} queued={} handoff={}",
        queued.len(),
        planned.is_some()
    ));
    if let Some(handoff) = planned {
        let dest = handoff.dest.clone();
        let verb = if handoff.is_move {
            crate::spawn::Verb::Move
        } else {
            crate::spawn::Verb::Copy
        };
        let spawned = crate::spawn::spawn_handoff(verb, &dest, &handoff.sources);
        log(&format!(
            "handoff spawn {}",
            match &spawned {
                Ok(()) => "ok".to_string(),
                Err(e) => e.to_string(),
            }
        ));
        if spawned.is_ok() {
            // Freally has it; Windows does nothing with this operation.
            return S_OK;
        }
    }
    unsafe { (o.perform)(this) }
}

unsafe extern "system" fn hooked_release(this: *mut c_void) -> u32 {
    let Some(o) = ORIGINALS.get() else { return 0 };
    let left = unsafe { (o.release)(this) };
    if left == 0 {
        let _ = take(this);
    }
    left
}

/// A `\0`-ended wide string, for registry and path calls.
pub fn wide(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(Some(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(is_move: bool, sources: &[&str], dest: &str) -> Queued {
        Queued {
            is_move,
            sources: Some(sources.iter().map(OsString::from).collect()),
            dest: Some(dest.into()),
        }
    }

    #[test]
    fn freally_takes_a_plain_copy_or_move_between_folders() {
        let copy = [q(false, &[r"C:\a\x.txt", r"C:\a\y"], r"D:\b")];
        assert_eq!(
            plan("ask", &copy),
            Some(Handoff {
                is_move: false,
                dest: r"D:\b".into(),
                sources: vec![r"C:\a\x.txt".into(), r"C:\a\y".into()],
            })
        );
        assert!(plan("freally", &[q(true, &[r"C:\a\x.txt"], r"D:\b")]).is_some_and(|h| h.is_move));
    }

    #[test]
    fn windows_keeps_everything_else() {
        let copy = [q(false, &[r"C:\a\x.txt"], r"D:\b")];
        assert_eq!(
            plan("windows", &copy),
            None,
            "the copy handler set to Windows"
        );
        assert_eq!(plan("", &copy), None, "nothing chosen yet");
        assert_eq!(
            plan("ask", &[]),
            None,
            "nothing queued (a delete, a rename)"
        );
        let phone = Queued {
            is_move: false,
            sources: None,
            dest: Some(r"D:\b".into()),
        };
        assert_eq!(
            plan("ask", &[phone]),
            None,
            "an item that is not a file on disk"
        );
        let to_zip = Queued {
            is_move: false,
            sources: Some(vec![r"C:\a\x".into()]),
            dest: None,
        };
        assert_eq!(
            plan("ask", &[to_zip]),
            None,
            "into a place that is not a folder on disk"
        );
        assert_eq!(
            plan("ask", &[q(false, &[r"C:\a\x.txt"], r"C:\a\")]),
            None,
            "a copy into its own folder"
        );
        assert_eq!(
            plan(
                "ask",
                &[q(true, &[r"C:\$Recycle.Bin\S-1-5\$R1.txt"], r"C:\a")]
            ),
            None,
            "a restore from the Recycle Bin"
        );
        assert_eq!(
            plan(
                "ask",
                &[
                    q(false, &[r"C:\a\x"], r"D:\b"),
                    q(true, &[r"C:\a\y"], r"D:\b")
                ]
            ),
            None,
            "a copy and a move together"
        );
        assert_eq!(
            plan(
                "ask",
                &[
                    q(false, &[r"C:\a\x"], r"D:\b"),
                    q(false, &[r"C:\a\y"], r"E:\c")
                ]
            ),
            None,
            "two destinations"
        );
    }

    /// The RC review, 2026-11-18: Windows refuses to drop a folder on
    /// itself or one of its own subfolders, and says why; Freally took
    /// that drop (and its engine copied into the copy it was making).
    #[test]
    fn a_folder_dropped_on_itself_or_inside_itself_stays_windows() {
        assert_eq!(
            plan("freally", &[q(false, &[r"C:\a"], r"C:\a\b")]),
            None,
            "into its own subfolder"
        );
        assert_eq!(
            plan("freally", &[q(true, &[r"C:\A\"], r"c:\a\b\c")]),
            None,
            "any case, a trailing backslash"
        );
        assert_eq!(
            plan("freally", &[q(false, &[r"C:\a"], r"C:\a")]),
            None,
            "onto itself"
        );
        assert!(
            plan("freally", &[q(false, &[r"C:\a"], r"C:\ab")]).is_some(),
            "a sibling sharing the name's start is not inside"
        );
    }
}

#[cfg(test)]
mod enumerator_tests {
    use super::*;
    use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
    use windows::Win32::UI::Shell::{
        SHCreateItemFromParsingName, SHCreateShellItemArrayFromShellItem,
    };
    use windows::core::HSTRING;

    /// B-93 (Gemini, 2026-12-01): reading a copy's items ran the caller's
    /// enumerator to its end, and the operation Windows performs from it
    /// afterwards (when the handler leaves the copy to Windows) found none.
    #[test]
    fn reading_a_copys_items_leaves_its_enumerator_whole() {
        // SAFETY: this thread's own apartment, for the shell calls below.
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.txt");
        std::fs::write(&file, b"a").unwrap();
        let item: IShellItem =
            unsafe { SHCreateItemFromParsingName(&HSTRING::from(file.as_os_str()), None) }.unwrap();
        let array: IShellItemArray = unsafe { SHCreateShellItemArrayFromShellItem(&item) }.unwrap();
        let list: IEnumShellItems = unsafe { array.EnumItems() }.unwrap();

        let paths = items_paths(list.as_raw()).expect("the copy's paths");
        assert_eq!(paths.len(), 1);

        let mut got = [None];
        let mut fetched = 0u32;
        let _ = unsafe { list.Next(&mut got, Some(&mut fetched)) };
        assert_eq!(fetched, 1, "the operation still has its item");
    }
}
