//! `IExplorerCommand` implementations for the Copy + Move verbs.
//!
//! Each struct exposes one canonical name / GUID / display string.
//! Everything else delegates into [`crate::spawn`] so the UI-facing
//! metadata and the action logic stay decoupled.
//!
//! `IExplorerCommand` is the modern replacement for `IContextMenu`:
//! Explorer calls our `Invoke` with an `IShellItemArray` carrying
//! every selected item, and we extract `SIGDN_FILESYSPATH` paths
//! from each item before handing them to `freally --enqueue`.

#![cfg(windows)]

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;

use windows::Win32::Foundation::{E_NOTIMPL, E_POINTER};
use windows::Win32::System::Com::IBindCtx;
use windows::Win32::UI::Shell::{
    ECS_ENABLED, IEnumExplorerCommand, IExplorerCommand, IExplorerCommand_Impl, IShellItemArray,
    SIGDN_FILESYSPATH,
};
use windows::core::{BOOL, GUID, PWSTR, Ref, Result as WinResult};
use windows_implement::implement;

use crate::consts::{
    CLSID_COPY, CLSID_HASH, CLSID_MOVE, CLSID_PASTE, DISPLAY_COPY, DISPLAY_HASH, DISPLAY_MOVE,
    DISPLAY_PASTE,
};
use crate::spawn::{Verb, spawn_detached};

/// "Copy with Freally File Manager" — queues a copy job per selected item.
#[implement(IExplorerCommand)]
pub struct CopyCommand;

/// "Move with Freally File Manager" — queues a move job per selected item.
#[implement(IExplorerCommand)]
pub struct MoveCommand;

/// FFM-M09 — "Hash with Freally File Manager" — opens the hash
/// inspector over the selection. Reads only; queues nothing.
#[implement(IExplorerCommand)]
pub struct HashCommand;

/// "Paste with Freally File Manager" as a command (Windows 11's own menu
/// lists only commands): shown while files are on the clipboard, as
/// Explorer's Paste is; it starts the app on the folder, which reads what
/// Explorer's Copy or Cut left there.
#[implement(IExplorerCommand)]
pub struct PasteCommand;

impl IExplorerCommand_Impl for PasteCommand_Impl {
    fn GetTitle(&self, _psiitemarray: Ref<'_, IShellItemArray>) -> WinResult<PWSTR> {
        alloc_pwstr(DISPLAY_PASTE)
    }

    fn GetIcon(&self, _psiitemarray: Ref<'_, IShellItemArray>) -> WinResult<PWSTR> {
        app_icon()
    }

    fn GetToolTip(&self, _psiitemarray: Ref<'_, IShellItemArray>) -> WinResult<PWSTR> {
        Err(E_NOTIMPL.into())
    }

    fn GetCanonicalName(&self) -> WinResult<GUID> {
        Ok(CLSID_PASTE)
    }

    fn GetState(
        &self,
        _psiitemarray: Ref<'_, IShellItemArray>,
        _foktobeslow: BOOL,
    ) -> WinResult<u32> {
        use windows::Win32::System::DataExchange::IsClipboardFormatAvailable;
        use windows::Win32::System::Ole::CF_HDROP;
        use windows::Win32::UI::Shell::ECS_HIDDEN;
        // SAFETY: a read-only probe of the clipboard's formats.
        let files = unsafe { IsClipboardFormatAvailable(CF_HDROP.0.into()) }.is_ok();
        Ok(if files {
            ECS_ENABLED.0 as u32
        } else {
            ECS_HIDDEN.0 as u32
        })
    }

    fn Invoke(
        &self,
        psiitemarray: Ref<'_, IShellItemArray>,
        _pbc: Ref<'_, IBindCtx>,
    ) -> WinResult<()> {
        let Some(array) = psiitemarray.as_ref() else {
            return Err(E_POINTER.into());
        };
        let Some(folder) = collect_paths(array)?.into_iter().next() else {
            return Ok(());
        };
        crate::spawn::spawn_paste(&folder)
            .map_err(|e| windows::core::Error::from_hresult(io_error_hresult(&e)))
    }

    fn GetFlags(&self) -> WinResult<u32> {
        Ok(0)
    }

    fn EnumSubCommands(&self) -> WinResult<IEnumExplorerCommand> {
        Err(E_NOTIMPL.into())
    }
}

/// The app's own icon for the menu (`"<app>.exe",0`).
fn app_icon() -> WinResult<PWSTR> {
    match crate::spawn::host_exe() {
        Some(exe) => alloc_pwstr(&format!("{},0", exe.display())),
        None => Err(E_NOTIMPL.into()),
    }
}

impl IExplorerCommand_Impl for CopyCommand_Impl {
    fn GetTitle(&self, _psiitemarray: Ref<'_, IShellItemArray>) -> WinResult<PWSTR> {
        alloc_pwstr(DISPLAY_COPY)
    }

    fn GetIcon(&self, _psiitemarray: Ref<'_, IShellItemArray>) -> WinResult<PWSTR> {
        app_icon()
    }

    fn GetToolTip(&self, _psiitemarray: Ref<'_, IShellItemArray>) -> WinResult<PWSTR> {
        Err(E_NOTIMPL.into())
    }

    fn GetCanonicalName(&self) -> WinResult<GUID> {
        Ok(CLSID_COPY)
    }

    fn GetState(
        &self,
        _psiitemarray: Ref<'_, IShellItemArray>,
        _foktobeslow: BOOL,
    ) -> WinResult<u32> {
        Ok(ECS_ENABLED.0 as u32)
    }

    fn Invoke(
        &self,
        psiitemarray: Ref<'_, IShellItemArray>,
        _pbc: Ref<'_, IBindCtx>,
    ) -> WinResult<()> {
        invoke_with_verb(Verb::Copy, psiitemarray)
    }

    fn GetFlags(&self) -> WinResult<u32> {
        // ECF_DEFAULT == 0 — neither icon-only, separator, nor
        // hidden-when-disabled. Keeps Explorer's rendering logic
        // simple and matches every other regular verb.
        Ok(0)
    }

    fn EnumSubCommands(&self) -> WinResult<IEnumExplorerCommand> {
        // We are a leaf verb, not a submenu host.
        Err(E_NOTIMPL.into())
    }
}

impl IExplorerCommand_Impl for MoveCommand_Impl {
    fn GetTitle(&self, _psiitemarray: Ref<'_, IShellItemArray>) -> WinResult<PWSTR> {
        alloc_pwstr(DISPLAY_MOVE)
    }

    fn GetIcon(&self, _psiitemarray: Ref<'_, IShellItemArray>) -> WinResult<PWSTR> {
        app_icon()
    }

    fn GetToolTip(&self, _psiitemarray: Ref<'_, IShellItemArray>) -> WinResult<PWSTR> {
        Err(E_NOTIMPL.into())
    }

    fn GetCanonicalName(&self) -> WinResult<GUID> {
        Ok(CLSID_MOVE)
    }

    fn GetState(
        &self,
        _psiitemarray: Ref<'_, IShellItemArray>,
        _foktobeslow: BOOL,
    ) -> WinResult<u32> {
        Ok(ECS_ENABLED.0 as u32)
    }

    fn Invoke(
        &self,
        psiitemarray: Ref<'_, IShellItemArray>,
        _pbc: Ref<'_, IBindCtx>,
    ) -> WinResult<()> {
        invoke_with_verb(Verb::Move, psiitemarray)
    }

    fn GetFlags(&self) -> WinResult<u32> {
        Ok(0)
    }

    fn EnumSubCommands(&self) -> WinResult<IEnumExplorerCommand> {
        Err(E_NOTIMPL.into())
    }
}

impl IExplorerCommand_Impl for HashCommand_Impl {
    fn GetTitle(&self, _psiitemarray: Ref<'_, IShellItemArray>) -> WinResult<PWSTR> {
        alloc_pwstr(DISPLAY_HASH)
    }

    fn GetIcon(&self, _psiitemarray: Ref<'_, IShellItemArray>) -> WinResult<PWSTR> {
        app_icon()
    }

    fn GetToolTip(&self, _psiitemarray: Ref<'_, IShellItemArray>) -> WinResult<PWSTR> {
        Err(E_NOTIMPL.into())
    }

    fn GetCanonicalName(&self) -> WinResult<GUID> {
        Ok(CLSID_HASH)
    }

    fn GetState(
        &self,
        _psiitemarray: Ref<'_, IShellItemArray>,
        _foktobeslow: BOOL,
    ) -> WinResult<u32> {
        Ok(ECS_ENABLED.0 as u32)
    }

    fn Invoke(
        &self,
        psiitemarray: Ref<'_, IShellItemArray>,
        _pbc: Ref<'_, IBindCtx>,
    ) -> WinResult<()> {
        invoke_with_verb(Verb::Hash, psiitemarray)
    }

    fn GetFlags(&self) -> WinResult<u32> {
        Ok(0)
    }

    fn EnumSubCommands(&self) -> WinResult<IEnumExplorerCommand> {
        Err(E_NOTIMPL.into())
    }
}

/// Shared `Invoke` body: pull every filesystem path out of the
/// `IShellItemArray` and hand them to `spawn_detached`.
fn invoke_with_verb(verb: Verb, array: Ref<'_, IShellItemArray>) -> WinResult<()> {
    let Some(array) = array.as_ref() else {
        return Err(E_POINTER.into());
    };
    let paths = collect_paths(array)?;
    if paths.is_empty() {
        // No actionable items — treat as a no-op success. Explorer
        // will simply close the menu.
        return Ok(());
    }
    // `CreateProcessW` failures surface as `std::io::Error` via the
    // OsString-arg `Command::spawn`; convert to HRESULT.
    spawn_detached(verb, None, &paths)
        .map_err(|e| windows::core::Error::from_hresult(io_error_hresult(&e)))
}

/// The HRESULT for an `io::Error`: its OS code, or `E_FAIL` when it has
/// none. `from_win32(0)` is `S_OK`, so an error with no OS code told the
/// shell the call had worked (Gemini's review, B-93).
pub(crate) fn io_error_hresult(e: &std::io::Error) -> windows::core::HRESULT {
    e.raw_os_error()
        .map_or(windows::Win32::Foundation::E_FAIL, |code| {
            windows::core::HRESULT::from_win32(code as u32)
        })
}

/// Walk an `IShellItemArray`, extracting each item's
/// `SIGDN_FILESYSPATH`. Items that don't have a filesystem path
/// (zip entries, virtual shell namespaces) are silently skipped
/// rather than failing the whole `Invoke` — the shell menu should
/// still queue whatever is queueable.
///
/// `pub` so the Phase 7 in-process Invoke smoke
/// (`tests/smoke/phase_07b_shellext_invoke.rs`) can drive the real
/// `IShellItemArray` -> paths extraction without a live Explorer
/// session; production callers reach it only through `Invoke`.
pub fn collect_paths(array: &IShellItemArray) -> WinResult<Vec<OsString>> {
    // SAFETY: `array` is a live COM pointer owned by Explorer for
    // the duration of the `Invoke` call.
    let count = unsafe { array.GetCount() }?;
    let mut out = Vec::with_capacity(count as usize);
    for i in 0..count {
        // SAFETY: 0 <= i < count; GetItemAt returns an item we own.
        let Ok(item) = (unsafe { array.GetItemAt(i) }) else {
            continue;
        };
        // SAFETY: the returned PWSTR is allocated with CoTaskMemAlloc
        // and we release it via `CoTaskMemFree` as soon as we have
        // the OsString copy in hand. Note: the windows crate wraps
        // the free in its `PWSTR::Drop` via the `BSTR`-like type —
        // but for raw PWSTRs we need manual cleanup.
        match unsafe { item.GetDisplayName(SIGDN_FILESYSPATH) } {
            Ok(pwstr) => {
                let os = pwstr_to_os(pwstr);
                // SAFETY: the PWSTR came from CoTaskMemAlloc via
                // IShellItem::GetDisplayName; free it per contract.
                unsafe {
                    windows::Win32::System::Com::CoTaskMemFree(Some(pwstr.0.cast()));
                }
                if !os.is_empty() {
                    out.push(os);
                }
            }
            Err(_) => continue,
        }
    }
    Ok(out)
}

/// Read a zero-terminated `PWSTR` into an `OsString` without
/// re-encoding — the Windows filesystem is UTF-16 and `freally`'s
/// CLI parser is `OsString`-clean, so we preserve every code unit.
fn pwstr_to_os(p: PWSTR) -> OsString {
    if p.is_null() {
        return OsString::new();
    }
    // SAFETY: GetDisplayName returns a null-terminated UTF-16
    // string; walk until we hit the NUL.
    let mut len = 0;
    unsafe {
        while *p.0.add(len) != 0 {
            len += 1;
        }
    }
    // SAFETY: len is < isize::MAX because GetDisplayName returns a
    // MAX_PATH-ish buffer; slice length matches.
    let slice = unsafe { std::slice::from_raw_parts(p.0, len) };
    OsString::from_wide(slice)
}

/// Allocate a CoTaskMem-owned PWSTR holding `s` (UTF-16 + NUL).
/// Explorer takes ownership and frees it via `CoTaskMemFree`.
fn alloc_pwstr(s: &str) -> WinResult<PWSTR> {
    use windows::Win32::System::Com::CoTaskMemAlloc;

    // UTF-8 → UTF-16 + trailing NUL.
    let mut wide: Vec<u16> = s.encode_utf16().collect();
    wide.push(0);
    let bytes = wide.len() * std::mem::size_of::<u16>();
    // SAFETY: CoTaskMemAlloc returns a heap pointer owned by the
    // caller; we fill it with the UTF-16 contents then hand off.
    let raw = unsafe { CoTaskMemAlloc(bytes) };
    if raw.is_null() {
        return Err(windows::core::Error::from_hresult(
            windows::Win32::Foundation::E_OUTOFMEMORY,
        ));
    }
    let dst = raw as *mut u16;
    // SAFETY: `dst` came from CoTaskMemAlloc with `bytes` room;
    // source is a Rust-owned Vec<u16> of equal length.
    unsafe {
        std::ptr::copy_nonoverlapping(wide.as_ptr(), dst, wide.len());
    }
    Ok(PWSTR(dst))
}

#[cfg(test)]
mod hresult_tests {
    use super::io_error_hresult;

    /// B-93 (Gemini, 2026-12-01): an error with no OS code became
    /// `HRESULT::from_win32(0)`, which is `S_OK`: a failed spawn told the
    /// shell it had worked.
    #[test]
    fn an_error_without_an_os_code_is_still_a_failure() {
        let hr = io_error_hresult(&std::io::Error::other("no OS code"));
        assert!(hr.is_err(), "{hr:?}");
        let denied = io_error_hresult(&std::io::Error::from_raw_os_error(5));
        assert_eq!(denied, windows::core::HRESULT::from_win32(5));
    }
}
