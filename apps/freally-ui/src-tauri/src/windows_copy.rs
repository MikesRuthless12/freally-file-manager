//! "Windows Explorer" in the paste chooser: Windows' own copy, the way
//! Explorer does it (`IFileOperation`: its progress window, its "replace
//! or skip" questions, its Undo), and Explorer's own icon for the chooser.
//!
//! Raw COM and GDI calls, each with its SAFETY note, as `clipboard.rs`.
#![allow(unsafe_code)]
//!
//! Owner, 2026-11-17: *"it should only come up with the "Windows
//! Explorer" file copy with its icon or "Freally File Manager" file copy
//! with it's icon"*. Before this, the "System copy" row was a plain Rust
//! copy of our own, which is neither Explorer's copy nor what it says.

#[cfg(windows)]
use std::path::PathBuf;

/// Copy (or move) `sources` into `destination` with Windows' own file
/// operation, on a thread of its own (the shell wants a single-threaded
/// apartment). Returns once Windows has finished, with whether the
/// person stopped any of it in Windows' dialog.
#[cfg(windows)]
pub fn run(is_move: bool, sources: Vec<PathBuf>, destination: PathBuf) -> Result<bool, String> {
    std::thread::spawn(move || run_on_this_thread(is_move, &sources, &destination))
        .join()
        .map_err(|_| "the Windows copy stopped unexpectedly".to_string())?
}

#[cfg(windows)]
fn run_on_this_thread(
    is_move: bool,
    sources: &[PathBuf],
    destination: &std::path::Path,
) -> Result<bool, String> {
    use windows::Win32::System::Com::{
        CLSCTX_ALL, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoCreateInstance,
        CoInitializeEx, CoUninitialize,
    };
    use windows::Win32::UI::Shell::{
        FOF_ALLOWUNDO, FOF_NOCONFIRMMKDIR, FileOperation, IFileOperation, IShellItem,
        SHCreateItemFromParsingName,
    };
    use windows::core::HSTRING;

    // SAFETY: paired with CoUninitialize below, on this thread only.
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) }
        .ok()
        .map_err(|e| e.message())?;
    let result = (|| -> windows::core::Result<bool> {
        // SAFETY: plain COM calls on interfaces this thread created; every
        // string outlives the call it is passed to.
        unsafe {
            let op: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;
            op.SetOperationFlags(FOF_ALLOWUNDO | FOF_NOCONFIRMMKDIR)?;
            let into: IShellItem =
                SHCreateItemFromParsingName(&HSTRING::from(destination.as_os_str()), None)?;
            for src in sources {
                let item: IShellItem =
                    SHCreateItemFromParsingName(&HSTRING::from(src.as_os_str()), None)?;
                if is_move {
                    op.MoveItem(&item, &into, None, None)?;
                } else {
                    op.CopyItem(&item, &into, None, None)?;
                }
            }
            op.PerformOperations()?;
            Ok(op.GetAnyOperationsAborted()?.as_bool())
        }
    })();
    // SAFETY: paired with the CoInitializeEx above.
    unsafe { CoUninitialize() };
    result.map_err(|e| e.message())
}

/// Explorer's own icon, 64 px, as a PNG `data:` URL (read from Windows,
/// never shipped). `None` where there is no Explorer or it can't be read.
#[tauri::command]
pub fn explorer_icon() -> Option<String> {
    #[cfg(windows)]
    {
        use base64::Engine;
        let png = explorer_icon_png()?;
        Some(format!(
            "data:image/png;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(png)
        ))
    }
    #[cfg(not(windows))]
    {
        None
    }
}

#[cfg(windows)]
fn explorer_icon_png() -> Option<Vec<u8>> {
    use windows::Win32::Graphics::Gdi::{
        BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GetDC,
        GetDIBits, GetObjectW, HGDIOBJ, ReleaseDC,
    };
    use windows::Win32::UI::Shell::SHDefExtractIconW;
    use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};
    use windows::core::HSTRING;

    let windir = std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into());
    let explorer = std::path::Path::new(&windir).join("explorer.exe");
    let mut icon = HICON::default();
    // SAFETY: Windows fills `icon` with a fresh icon the code below
    // destroys; every handle derived from it is released before return.
    unsafe {
        SHDefExtractIconW(
            &HSTRING::from(explorer.as_os_str()),
            0,
            0,
            Some(&mut icon),
            None,
            64,
        )
        .ok()
        .ok()?;
        let mut info = ICONINFO::default();
        let got = GetIconInfo(icon, &mut info);
        let pixels = got.ok().and_then(|()| {
            let mut bm = BITMAP::default();
            let size = std::mem::size_of::<BITMAP>() as i32;
            if GetObjectW(HGDIOBJ(info.hbmColor.0), size, Some((&raw mut bm).cast())) == 0 {
                return None;
            }
            let (w, h) = (bm.bmWidth, bm.bmHeight);
            let len = icon_buffer_len(w, h)?;
            let mut bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h, // top-down rows
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bgra = vec![0u8; len];
            let dc = GetDC(None);
            let lines = GetDIBits(
                dc,
                info.hbmColor,
                0,
                h as u32,
                Some(bgra.as_mut_ptr().cast()),
                &mut bmi,
                DIB_RGB_COLORS,
            );
            ReleaseDC(None, dc);
            (lines == h).then_some((w as u32, h as u32, bgra))
        });
        let _ = DeleteObject(HGDIOBJ(info.hbmColor.0));
        let _ = DeleteObject(HGDIOBJ(info.hbmMask.0));
        let _ = DestroyIcon(icon);
        let (w, h, bgra) = pixels?;
        encode_png(w, h, bgra_to_rgba(bgra))
    }
}

/// The bytes a `w`×`h` 32-bit icon takes, or `None` for a size no icon
/// has: zero, negative, or past 1024 a side (Gemini's review, B-77).
pub fn icon_buffer_len(w: i32, h: i32) -> Option<usize> {
    let side = |n: i32| usize::try_from(n).ok().filter(|n| (1..=1024).contains(n));
    Some(side(w)? * side(h)? * 4)
}

/// Windows hands 32-bit icons over as BGRA; an icon with no alpha at all
/// (an old one) is opaque.
pub fn bgra_to_rgba(mut pixels: Vec<u8>) -> Vec<u8> {
    let any_alpha = pixels.chunks_exact(4).any(|p| p[3] != 0);
    for p in pixels.chunks_exact_mut(4) {
        p.swap(0, 2);
        if !any_alpha {
            p[3] = 255;
        }
    }
    pixels
}

#[cfg(windows)]
fn encode_png(w: u32, h: u32, rgba: Vec<u8>) -> Option<Vec<u8>> {
    use image::ImageEncoder;
    let mut out = Vec::new();
    image::codecs::png::PngEncoder::new(&mut out)
        .write_image(&rgba, w, h, image::ExtendedColorType::Rgba8)
        .ok()?;
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_pixels_turn_from_bgra_to_rgba_and_old_icons_are_opaque() {
        assert_eq!(bgra_to_rgba(vec![1, 2, 3, 128]), vec![3, 2, 1, 128]);
        assert_eq!(
            bgra_to_rgba(vec![1, 2, 3, 0, 4, 5, 6, 0]),
            vec![3, 2, 1, 255, 6, 5, 4, 255]
        );
    }

    /// B-77 (Gemini, 2026-12-01): the icon's width and height went into
    /// `(w * h * 4) as usize` unchecked; a zero, negative or huge size from a
    /// malformed icon overflowed or asked for a vast buffer.
    #[test]
    fn an_icon_buffer_is_sized_only_for_a_sane_icon() {
        assert_eq!(icon_buffer_len(64, 64), Some(64 * 64 * 4));
        assert_eq!(icon_buffer_len(1024, 1024), Some(1024 * 1024 * 4));
        for (w, h) in [
            (0, 64),
            (64, 0),
            (-64, 64),
            (64, -64),
            (1025, 64),
            (i32::MAX, i32::MAX),
        ] {
            assert_eq!(icon_buffer_len(w, h), None, "{w}x{h}");
        }
    }

    #[cfg(windows)]
    #[test]
    fn explorers_icon_is_read_from_windows() {
        let url = explorer_icon().expect("Explorer's icon");
        assert!(url.starts_with("data:image/png;base64,"));
        assert!(url.len() > 1_000, "a real picture, not an empty one");
    }

    #[cfg(windows)]
    #[test]
    fn windows_own_copy_copies_and_moves() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src");
        let dst = dir.path().join("dst");
        std::fs::create_dir_all(src.join("folder")).unwrap();
        std::fs::create_dir_all(&dst).unwrap();
        std::fs::write(src.join("a.txt"), b"alpha").unwrap();
        std::fs::write(src.join("folder").join("b.txt"), b"beta").unwrap();

        let aborted = run(
            false,
            vec![src.join("a.txt"), src.join("folder")],
            dst.clone(),
        )
        .unwrap();
        assert!(!aborted);
        assert_eq!(std::fs::read(dst.join("a.txt")).unwrap(), b"alpha");
        assert_eq!(
            std::fs::read(dst.join("folder").join("b.txt")).unwrap(),
            b"beta"
        );
        assert!(src.join("a.txt").exists(), "a copy leaves the source");

        let moved = dir.path().join("moved");
        std::fs::create_dir_all(&moved).unwrap();
        run(true, vec![src.join("a.txt")], moved.clone()).unwrap();
        assert!(moved.join("a.txt").exists());
        assert!(!src.join("a.txt").exists(), "a move takes it away");
    }
}
