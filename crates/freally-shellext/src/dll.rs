//! DLL entry points.
//!
//! Four exports make this crate's `.dll` a legal COM in-proc server:
//!
//! - `DllGetClassObject` — COM calls this to get our class factory.
//! - `DllCanUnloadNow` — COM calls this periodically; we always
//!   answer `S_FALSE` (never unload: see the function).
//! - `DllRegisterServer` — `regsvr32` calls this to install the keys.
//! - `DllUnregisterServer` — `regsvr32 /u` calls this to remove them.
//!
//! We also keep a global module instance (`MODULE_HANDLE`) so we can
//! resolve the DLL's own path in `DllRegisterServer` without asking
//! the caller. The handle is set by `DllMain`.

#![cfg(windows)]

use std::ffi::c_void;
use std::sync::atomic::{AtomicIsize, Ordering};

use windows::Win32::Foundation::{
    CLASS_E_CLASSNOTAVAILABLE, E_FAIL, E_POINTER, HINSTANCE, HMODULE, MAX_PATH, S_FALSE, S_OK,
};
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows::Win32::System::SystemServices::DLL_PROCESS_ATTACH;
use windows::core::{BOOL, GUID, HRESULT, Interface};
use windows_core::ComObject;

use crate::consts::{CLSID_COPY, CLSID_DROP, CLSID_HASH, CLSID_MOVE, CLSID_PASTE, HOST_EXE};
use crate::factory::{CopyFactory, DropFactory, HashFactory, MoveFactory, PasteFactory};
use crate::registry::{
    InstallScope, all_registration_keys, apply_registration, delete_registration,
};

/// Cached handle to this DLL, set by `DllMain` on load.
static MODULE_HANDLE: AtomicIsize = AtomicIsize::new(0);

/// DLL entry point. `windows` does not provide a Rust-friendly
/// `DllMain` wrapper in 0.61; we hand-roll the signature so we can
/// stash `HINSTANCE` on process attach.
///
/// # Safety
///
/// Called by the Windows loader; must not touch anything that needs
/// CRT init beyond what the loader has already done.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllMain(
    hinstance: HINSTANCE,
    reason: u32,
    _reserved: *mut c_void,
) -> BOOL {
    if reason == DLL_PROCESS_ATTACH {
        MODULE_HANDLE.store(hinstance.0 as isize, Ordering::SeqCst);
    }
    BOOL::from(true)
}

/// COM entry point: hand out a class factory for the requested CLSID.
///
/// # Safety
///
/// `rclsid` and `riid` must point at valid GUIDs; `ppv` must be a
/// valid out-pointer. COM guarantees this.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: *const GUID,
    riid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if ppv.is_null() {
        return E_POINTER;
    }
    // SAFETY: caller hands us a valid out-pointer.
    unsafe {
        *ppv = std::ptr::null_mut();
    }
    if rclsid.is_null() || riid.is_null() {
        return E_POINTER;
    }
    // Explorer asked for one of our classes: in Explorer, the copy handler
    // goes in (once; nothing elsewhere).
    crate::interceptor::install_in_explorer();
    // SAFETY: rclsid came from COM.
    let clsid = unsafe { *rclsid };
    let factory_unknown: windows::core::IUnknown = if clsid == CLSID_COPY {
        ComObject::new(CopyFactory).into_interface()
    } else if clsid == CLSID_MOVE {
        ComObject::new(MoveFactory).into_interface()
    } else if clsid == CLSID_HASH {
        ComObject::new(HashFactory).into_interface()
    } else if clsid == CLSID_DROP {
        ComObject::new(DropFactory).into_interface()
    } else if clsid == CLSID_PASTE {
        ComObject::new(PasteFactory).into_interface()
    } else {
        return CLASS_E_CLASSNOTAVAILABLE;
    };

    // SAFETY: riid is a valid GUID pointer, ppv is a valid out-ptr.
    unsafe {
        let iid = &*riid;
        match factory_unknown.query(iid, ppv) {
            code if code.is_ok() => S_OK,
            code => code,
        }
    }
}

/// The hook procedure Freally's app installs on Explorer's window threads
/// (`SetWindowsHookExW(WH_GETMESSAGE, …)`), so Windows loads this DLL into
/// Explorer before the first paste or drop, not only once a menu is
/// opened. It puts the copy handler in on the first message and passes
/// every message on untouched.
///
/// # Safety
/// Called by Windows with the hook's own arguments.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn FreallyExplorerHook(
    code: i32,
    wparam: windows::Win32::Foundation::WPARAM,
    lparam: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    crate::interceptor::install_in_explorer();
    // SAFETY: the arguments Windows gave, passed on.
    unsafe { windows::Win32::UI::WindowsAndMessaging::CallNextHookEx(None, code, wparam, lparam) }
}

/// Always `S_FALSE`: the DLL stays loaded until its host exits. No
/// object it hands out counts itself (the `#[implement]` types carry no
/// module count, and `LockServer` is all a host may call), so it can
/// never know it is idle; a host that unloaded it while a menu object
/// was alive (any program's Open or Save dialog hosts them) would call
/// into unmapped code. In Explorer the copy handler pins the module
/// anyway. Until 2026-11-21 an instance count nothing ever raised let
/// this answer `S_OK` with objects alive.
#[unsafe(no_mangle)]
pub extern "system" fn DllCanUnloadNow() -> HRESULT {
    S_FALSE
}

/// `regsvr32 freally-shellext.dll` lands here.
///
/// Writes the per-user registration (HKCU). System-wide install is
/// reserved for the MSI installer, which calls `register_server` in
/// the rlib surface with [`InstallScope::LocalMachine`].
#[unsafe(no_mangle)]
pub extern "system" fn DllRegisterServer() -> HRESULT {
    match register_server(InstallScope::PerUser) {
        Ok(()) => S_OK,
        Err(_) => E_FAIL,
    }
}

/// `regsvr32 /u freally-shellext.dll` lands here.
#[unsafe(no_mangle)]
pub extern "system" fn DllUnregisterServer() -> HRESULT {
    match unregister_server(InstallScope::PerUser) {
        Ok(()) => S_OK,
        Err(_) => E_FAIL,
    }
}

/// High-level registration helper. Usable from the rlib surface
/// (integration tests, packaging scripts).
pub fn register_server(scope: InstallScope) -> windows::core::Result<()> {
    let dll = dll_path()?;
    let dir = dll
        .parent()
        .map(std::path::Path::to_path_buf)
        .unwrap_or_default();
    let exe = crate::spawn::pick_host(&dir, std::path::Path::exists)
        .unwrap_or_else(|| dir.join(HOST_EXE));
    let keys = all_registration_keys(scope, &dll.to_string_lossy(), &exe.to_string_lossy());
    apply_registration(&keys)?;
    crate::registry::notify_shell_changed();
    Ok(())
}

/// Inverse of [`register_server`].
pub fn unregister_server(scope: InstallScope) -> windows::core::Result<()> {
    // Rebuild the registration tuples with a dummy DLL path so we
    // can reuse the same key-list — `delete_registration` ignores
    // the value column.
    let keys = all_registration_keys(scope, "", "");
    delete_registration(&keys)?;
    crate::registry::notify_shell_changed();
    Ok(())
}

/// The folder this DLL was loaded from (the app sits beside it, or one
/// folder up in a cargo build).
pub fn module_dir() -> std::io::Result<std::path::PathBuf> {
    let dll = dll_path().map_err(|e| std::io::Error::other(e.message()))?;
    Ok(dll
        .parent()
        .map(std::path::Path::to_path_buf)
        .unwrap_or_default())
}

/// Resolve the on-disk path of this DLL via `GetModuleFileNameW` on
/// the cached `HINSTANCE` from `DllMain`.
fn dll_path() -> windows::core::Result<std::path::PathBuf> {
    let hinst = HMODULE(MODULE_HANDLE.load(Ordering::SeqCst) as *mut c_void);
    module_file_name(hinst, MAX_PATH as usize)
}

/// `hinst`'s file, read into a buffer that grows until the whole path
/// fits: `MAX_PATH` cut an install deeper than 260 units short, and the
/// cut-off path was registered and searched beside (Gemini's review,
/// B-93). Kept as UTF-16, so no name is changed by the read.
fn module_file_name(hinst: HMODULE, first: usize) -> windows::core::Result<std::path::PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    // The longest path Windows has, and its NUL.
    const LONGEST: usize = 32_768;
    let mut size = first.max(1);
    loop {
        let mut buf = vec![0u16; size];
        // SAFETY: `buf` is writable for its length; the call writes at
        // most that many code units, NUL included.
        let len = unsafe { GetModuleFileNameW(Some(hinst), &mut buf) } as usize;
        if len == 0 {
            return Err(windows::core::Error::from_win32());
        }
        // A full buffer means the path was cut to fit it.
        if len < size {
            return Ok(std::ffi::OsString::from_wide(&buf[..len]).into());
        }
        if size >= LONGEST {
            return Err(windows::core::Error::from_win32());
        }
        size = (size * 2).min(LONGEST);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B-93 (Gemini, 2026-12-01): the module's path was read into a
    /// `MAX_PATH` buffer, so an install deeper than 260 units registered
    /// (and searched beside) a cut-off path. The buffer grows until the
    /// whole path fits.
    #[test]
    fn a_module_path_longer_than_the_first_buffer_comes_back_whole() {
        let whole = module_file_name(HMODULE::default(), MAX_PATH as usize).unwrap();
        assert_eq!(module_file_name(HMODULE::default(), 8).unwrap(), whole);
        assert!(whole.exists(), "{whole:?}");
    }

    /// No object this DLL hands out counts itself (the `#[implement]`
    /// types have no module count), so the DLL cannot tell when it is idle.
    /// It must never ask to be unloaded: a host that unloads it while one of
    /// its menu objects is alive (any program's Open or Save dialog) calls
    /// into unmapped code (RC mark, 2026-11-21).
    #[test]
    fn the_dll_never_asks_to_be_unloaded() {
        assert_eq!(DllCanUnloadNow(), S_FALSE);
    }
}
