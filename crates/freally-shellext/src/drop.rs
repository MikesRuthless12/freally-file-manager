//! The right-drag menu: "Copy here / Move here with Freally File Manager".
//!
//! Explorer shows it when items are dragged with the right mouse button
//! onto a folder, a folder's empty space (the desktop too) or a drive:
//! Windows' own "Copy here / Move here", and these two beside them.
//! Either starts Freally with the folder the drag ended on, so the copy
//! begins at once, app open or closed.
#![cfg(windows)]

use std::cell::RefCell;
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;

use windows::Win32::Foundation::{E_INVALIDARG, E_NOTIMPL, E_POINTER, HGLOBAL};
use windows::Win32::System::Com::{
    DVASPECT_CONTENT, FORMATETC, IDataObject, STGMEDIUM, TYMED_HGLOBAL,
};
use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::Ole::{CF_HDROP, ReleaseStgMedium};
use windows::Win32::System::Registry::HKEY;
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::{
    CMF_DEFAULTONLY, CMINVOKECOMMANDINFO, DragQueryFileW, GCS_VERBA, GCS_VERBW, GPFIDL_DEFAULT,
    HDROP, IContextMenu, IContextMenu_Impl, IShellExtInit, IShellExtInit_Impl,
    SHGetPathFromIDListEx,
};
use windows::Win32::UI::WindowsAndMessaging::{HMENU, InsertMenuW, MF_BYPOSITION, MF_STRING};
use windows::core::{HRESULT, HSTRING, PSTR, Ref, Result as WinResult};
use windows_implement::implement;

use crate::consts::{DISPLAY_DROP_COPY, DISPLAY_DROP_MOVE};
use crate::spawn::{Verb, spawn_detached};

/// The handler. Explorer calls `Initialize` with the drag's items and
/// the folder it ended on, then `QueryContextMenu`, then (on a click)
/// `InvokeCommand`.
#[implement(IShellExtInit, IContextMenu)]
#[derive(Default)]
pub struct DropMenu {
    folder: RefCell<Option<OsString>>,
    paths: RefCell<Vec<OsString>>,
}

/// The canonical verbs of the two items, for callers that name them.
pub const DROP_VERBS: [&str; 2] = ["freally.copyhere", "freally.movehere"];

impl IShellExtInit_Impl for DropMenu_Impl {
    // The COM interface's own signature (the `windows` crate's trait): it
    // cannot be `unsafe`, and Explorer is its only caller.
    #[allow(clippy::not_unsafe_ptr_arg_deref)]
    fn Initialize(
        &self,
        pidlfolder: *const ITEMIDLIST,
        pdtobj: Ref<'_, IDataObject>,
        _hkeyprogid: HKEY,
    ) -> WinResult<()> {
        let mut buf = vec![0u16; 32_768];
        // SAFETY: Explorer hands a valid ITEMIDLIST or null; the buffer is
        // sized for a long path and the call writes a NUL-ended string.
        let found = !pidlfolder.is_null()
            && unsafe { SHGetPathFromIDListEx(pidlfolder, &mut buf, GPFIDL_DEFAULT) }.as_bool();
        let folder = found.then(|| {
            let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            OsString::from_wide(&buf[..len])
        });
        *self.folder.borrow_mut() = folder.filter(|f| !f.is_empty());
        *self.paths.borrow_mut() = match pdtobj.as_ref() {
            Some(data) => dropped_paths(data)?,
            None => Vec::new(),
        };
        Ok(())
    }
}

impl IContextMenu_Impl for DropMenu_Impl {
    fn QueryContextMenu(
        &self,
        hmenu: HMENU,
        indexmenu: u32,
        idcmdfirst: u32,
        _idcmdlast: u32,
        uflags: u32,
    ) -> HRESULT {
        // Only the default verb is wanted (a plain drop): add nothing, so
        // Windows' own copy stays the default.
        if uflags & CMF_DEFAULTONLY != 0
            || self.folder.borrow().is_none()
            || self.paths.borrow().is_empty()
        {
            return HRESULT(0);
        }
        for (offset, title) in [DISPLAY_DROP_COPY, DISPLAY_DROP_MOVE].iter().enumerate() {
            // SAFETY: Explorer's menu handle; the title outlives the call.
            let added = unsafe {
                InsertMenuW(
                    hmenu,
                    indexmenu + offset as u32,
                    MF_BYPOSITION | MF_STRING,
                    (idcmdfirst + offset as u32) as usize,
                    &HSTRING::from(*title),
                )
            };
            if let Err(e) = added {
                return e.code();
            }
        }
        // Success, carrying the number of command ids used: Explorer
        // reserves them and routes a click on either to InvokeCommand.
        HRESULT(DROP_VERBS.len() as i32)
    }

    // The COM interface's own signature, as `Initialize` above.
    #[allow(clippy::not_unsafe_ptr_arg_deref)]
    fn InvokeCommand(&self, pici: *const CMINVOKECOMMANDINFO) -> WinResult<()> {
        // SAFETY: Explorer hands a valid CMINVOKECOMMANDINFO or null.
        let Some(info) = (unsafe { pici.as_ref() }) else {
            return Err(E_POINTER.into());
        };
        let verb = drop_verb(info.lpVerb.0 as usize, || {
            // SAFETY: a verb that is not an offset is a NUL-ended string.
            unsafe { info.lpVerb.to_string() }.unwrap_or_default()
        })
        .ok_or_else(|| windows::core::Error::from(E_INVALIDARG))?;
        let folder = self
            .folder
            .borrow()
            .clone()
            .ok_or_else(|| windows::core::Error::from(E_INVALIDARG))?;
        let paths = self.paths.borrow().clone();
        spawn_detached(verb, Some(&folder), &paths).map_err(|e| {
            windows::core::Error::from_hresult(HRESULT::from_win32(
                e.raw_os_error().unwrap_or(0) as u32
            ))
        })
    }

    fn GetCommandString(
        &self,
        idcmd: usize,
        utype: u32,
        _preserved: *const u32,
        pszname: PSTR,
        cchmax: u32,
    ) -> WinResult<()> {
        let verb = DROP_VERBS
            .get(idcmd)
            .ok_or_else(|| windows::core::Error::from(E_INVALIDARG))?;
        if pszname.is_null() || cchmax == 0 {
            return Err(E_POINTER.into());
        }
        let room = cchmax as usize - 1;
        if utype == GCS_VERBW {
            let wide: Vec<u16> = verb.encode_utf16().take(room).chain([0]).collect();
            // SAFETY: Explorer's buffer holds `cchmax` wide characters.
            unsafe {
                std::ptr::copy_nonoverlapping(wide.as_ptr(), pszname.0.cast::<u16>(), wide.len());
            }
            Ok(())
        } else if utype == GCS_VERBA {
            let narrow: Vec<u8> = verb.bytes().take(room).chain([0]).collect();
            // SAFETY: Explorer's buffer holds `cchmax` bytes.
            unsafe { std::ptr::copy_nonoverlapping(narrow.as_ptr(), pszname.0, narrow.len()) };
            Ok(())
        } else {
            Err(E_NOTIMPL.into())
        }
    }
}

/// Which of the two items a `CMINVOKECOMMANDINFO::lpVerb` names: a value
/// that fits in 16 bits is the item's offset; anything else points at a
/// verb string.
pub fn drop_verb(raw: usize, as_text: impl FnOnce() -> String) -> Option<Verb> {
    let index = if raw <= 0xFFFF {
        raw
    } else {
        let text = as_text();
        DROP_VERBS
            .iter()
            .position(|v| v.eq_ignore_ascii_case(&text))?
    };
    match index {
        0 => Some(Verb::Copy),
        1 => Some(Verb::Move),
        _ => None,
    }
}

/// The HGLOBAL `medium` carries, if it carries one. A drag source answers a
/// request for an HGLOBAL with whatever medium it likes (or a null one), and
/// the union was read as an HGLOBAL whatever it held, inside explorer.exe
/// (Gemini's review, B-16).
pub(crate) fn medium_hglobal(medium: &STGMEDIUM) -> Option<HGLOBAL> {
    if medium.tymed != TYMED_HGLOBAL.0 as u32 {
        return None;
    }
    // SAFETY: `tymed` says the union holds its HGLOBAL member.
    let global = unsafe { medium.u.hGlobal };
    (!global.is_invalid()).then_some(global)
}

/// The DWORD at the start of `global`, if the block holds four bytes: it was
/// read whatever the block's size (B-16). Unlocked only if it was locked.
pub(crate) fn read_dword(global: HGLOBAL) -> Option<u32> {
    // SAFETY: `global` is a live block; the read stays inside its size, and
    // the lock is released exactly when it was taken.
    unsafe {
        if GlobalSize(global) < std::mem::size_of::<u32>() {
            return None;
        }
        let p = GlobalLock(global) as *const u32;
        if p.is_null() {
            return None;
        }
        let value = p.read_unaligned();
        let _ = GlobalUnlock(global);
        Some(value)
    }
}

/// The file paths a drag carries (`CF_HDROP`).
pub(crate) fn dropped_paths(data: &IDataObject) -> WinResult<Vec<OsString>> {
    let format = FORMATETC {
        cfFormat: CF_HDROP.0,
        ptd: std::ptr::null_mut(),
        dwAspect: DVASPECT_CONTENT.0,
        lindex: -1,
        tymed: TYMED_HGLOBAL.0 as u32,
    };
    // SAFETY: a standard HDROP request; the medium is released below.
    let mut medium = unsafe { data.GetData(&format) }?;
    // Asking for an HGLOBAL does not make the source send one (B-16).
    let Some(hglobal) = medium_hglobal(&medium) else {
        // SAFETY: the medium came from GetData and is released once.
        unsafe { ReleaseStgMedium(&mut medium) };
        return Ok(Vec::new());
    };
    let hdrop = HDROP(hglobal.0);
    let mut out = Vec::new();
    // SAFETY: `hdrop` stays valid until ReleaseStgMedium below; each
    // buffer is sized from the length the first call reports.
    unsafe {
        let count = DragQueryFileW(hdrop, u32::MAX, None);
        for i in 0..count {
            let len = DragQueryFileW(hdrop, i, None) as usize;
            let mut buf = vec![0u16; len + 1];
            let copied = DragQueryFileW(hdrop, i, Some(&mut buf)) as usize;
            if copied > 0 {
                out.push(OsString::from_wide(&buf[..copied]));
            }
        }
        ReleaseStgMedium(&mut medium);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::ManuallyDrop;
    use windows::Win32::Foundation::GlobalFree;
    use windows::Win32::System::Com::{STGMEDIUM_0, TYMED_ISTREAM};
    use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc};

    fn medium(tymed: u32, global: HGLOBAL) -> STGMEDIUM {
        STGMEDIUM {
            tymed,
            u: STGMEDIUM_0 { hGlobal: global },
            pUnkForRelease: ManuallyDrop::new(None),
        }
    }

    /// B-16 (Gemini, 2026-12-01): a drag source may answer a request for an
    /// HGLOBAL with another kind of medium (or a null one); the union was
    /// read as an HGLOBAL whatever it held, inside explorer.exe.
    #[test]
    fn only_an_hglobal_medium_is_read_as_one() {
        let bogus = HGLOBAL(0x1000 as *mut core::ffi::c_void);
        assert!(medium_hglobal(&medium(TYMED_ISTREAM.0 as u32, bogus)).is_none());
        assert!(medium_hglobal(&medium(TYMED_HGLOBAL.0 as u32, HGLOBAL::default())).is_none());
        assert_eq!(
            medium_hglobal(&medium(TYMED_HGLOBAL.0 as u32, bogus)),
            Some(bogus)
        );
    }

    /// B-16: the drop effect was read as 4 bytes from a block that may hold
    /// fewer.
    #[test]
    fn a_dword_is_read_only_from_a_block_that_holds_one() {
        // SAFETY: blocks this test allocates, fills and frees.
        unsafe {
            let short = GlobalAlloc(GMEM_MOVEABLE, 2).unwrap();
            assert_eq!(read_dword(short), None, "a 2-byte block");
            let _ = GlobalFree(Some(short));

            let whole = GlobalAlloc(GMEM_MOVEABLE, 4).unwrap();
            let p = GlobalLock(whole) as *mut u32;
            p.write_unaligned(5);
            let _ = GlobalUnlock(whole);
            assert_eq!(read_dword(whole), Some(5));
            let _ = GlobalFree(Some(whole));
        }
    }

    #[test]
    fn an_offset_or_a_verb_string_names_the_item() {
        let never = || unreachable!("an offset is not read as text");
        assert_eq!(drop_verb(0, never), Some(Verb::Copy));
        assert_eq!(drop_verb(1, never), Some(Verb::Move));
        assert_eq!(drop_verb(2, never), None);
        assert_eq!(
            drop_verb(0x1_0000, || "Freally.MoveHere".into()),
            Some(Verb::Move)
        );
        assert_eq!(
            drop_verb(0x1_0000, || "copy".into()),
            None,
            "never Windows' own verb"
        );
    }
}
