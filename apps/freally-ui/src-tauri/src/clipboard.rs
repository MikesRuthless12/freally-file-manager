// Raw Win32 / NSPasteboard FFI requires `unsafe`; same relaxation
// freally-shellext makes for the same reason. Scoped to this module
// so the rest of the UI crate keeps the workspace default.
#![allow(unsafe_code)]

//! Cross-platform OS clipboard reader — file URLs only.
//!
//! The post-Phase-12 paste-hotkey + clipboard-watcher features both
//! need to answer the same question: "are there files on the OS
//! clipboard right now, and what are their paths?" Each OS exposes
//! this differently; this module hides the difference behind two
//! functions:
//!
//! - [`read_file_paths`] returns every absolute path currently on the
//!   clipboard, or an empty `Vec` if the clipboard holds something
//!   other than files (text, image, nothing at all).
//! - [`sequence_token`] returns a monotonically-increasing counter
//!   that the poll-based watcher uses to detect "clipboard changed
//!   since last tick" without re-reading the actual contents on every
//!   tick. Not every OS has a stable counter (Linux/Wayland doesn't
//!   expose one); on those targets we synthesise one from the text
//!   contents' hash so the watcher at least sees *content* changes.
//!
//! The module is intentionally free of Tauri imports so the file-URL
//! parser can be host-tested. Callers (`global_paste.rs`,
//! `clipboard_watcher.rs`) do the event-emitting.

use std::path::PathBuf;

/// Errors a clipboard read can surface. Keep the variants low-churn —
/// callers typically just log and fall through to "no files".
#[derive(Debug, thiserror::Error)]
pub enum ClipboardError {
    #[error("clipboard backend unavailable: {0}")]
    Unavailable(String),
    #[error("clipboard read failed: {0}")]
    ReadFailed(String),
}

/// Read every absolute file path currently on the OS clipboard.
///
/// Returns an empty `Vec` (not an error) when the clipboard holds
/// non-file content — text, image, nothing at all. That way the paste
/// hotkey callback can just check `is_empty()` to decide whether to
/// open the staging dialog or surface a "no files on clipboard" toast.
pub fn read_file_paths() -> Result<Vec<PathBuf>, ClipboardError> {
    #[cfg(windows)]
    return windows_impl::read_file_paths();
    #[cfg(target_os = "macos")]
    return macos_impl::read_file_paths();
    #[cfg(target_os = "linux")]
    return linux_impl::read_file_paths();
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    return Ok(Vec::new());
}

/// Whether a paste of what is on the clipboard is a move: Explorer's Cut
/// leaves "Preferred DropEffect" = DROPEFFECT_MOVE (2); its Copy leaves
/// COPY | LINK (5). No value at all (another app's file list) is a copy.
pub fn paste_is_move(drop_effect: Option<u32>) -> bool {
    const DROPEFFECT_COPY: u32 = 1;
    const DROPEFFECT_MOVE: u32 = 2;
    drop_effect.is_some_and(|e| e & DROPEFFECT_MOVE != 0 && e & DROPEFFECT_COPY == 0)
}

/// The files on the clipboard, and whether Explorer cut them (a move)
/// rather than copied them.
pub fn read_paste() -> Result<(Vec<PathBuf>, bool), ClipboardError> {
    #[cfg(windows)]
    let (paths, effect) = windows_impl::read_paste()?;
    #[cfg(not(windows))]
    let (paths, effect) = (read_file_paths()?, None);
    Ok((paths, paste_is_move(effect)))
}

/// What the clipboard watcher keeps between looks (Gemini's review, O-9):
/// the last token, and on Linux one clipboard handle, its text read once a
/// look. Linux opened a new clipboard, read and hashed its whole text, then
/// opened another and read it all again on a change.
pub struct ClipboardWatch {
    last: u64,
    #[cfg(target_os = "linux")]
    board: Option<arboard::Clipboard>,
}

impl ClipboardWatch {
    /// Seeded with what's on the clipboard now, so only a change is news.
    pub fn new() -> Self {
        let mut watch = Self {
            last: 0,
            #[cfg(target_os = "linux")]
            board: None,
        };
        let _ = watch.changed_files();
        watch
    }

    /// The files on the clipboard, if it changed since the last look and
    /// holds some.
    #[cfg(not(target_os = "linux"))]
    pub fn changed_files(&mut self) -> Option<Vec<PathBuf>> {
        let token = sequence_token();
        if token == self.last {
            return None;
        }
        self.last = token;
        read_file_paths().ok().filter(|paths| !paths.is_empty())
    }

    /// The files on the clipboard, if it changed since the last look and
    /// holds some: one read of its text, through one handle.
    #[cfg(target_os = "linux")]
    pub fn changed_files(&mut self) -> Option<Vec<PathBuf>> {
        use std::hash::{Hash, Hasher};
        let board = match &mut self.board {
            Some(board) => board,
            None => self.board.insert(arboard::Clipboard::new().ok()?),
        };
        let text = match board.get_text() {
            Ok(text) => text,
            Err(arboard::Error::ContentNotAvailable) => String::new(),
            Err(_) => {
                // Opened afresh next time.
                self.board = None;
                String::new()
            }
        };
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        text.hash(&mut hasher);
        let token = hasher.finish();
        if token == self.last {
            return None;
        }
        self.last = token;
        let paths = linux_impl::parse_uri_list(&text);
        (!paths.is_empty()).then_some(paths)
    }
}

impl Default for ClipboardWatch {
    fn default() -> Self {
        Self::new()
    }
}

/// Monotonically-increasing token that changes whenever the
/// clipboard contents change. The watcher compares successive calls;
/// equality means "nothing happened, skip the work".
pub fn sequence_token() -> u64 {
    #[cfg(windows)]
    return windows_impl::sequence_token();
    #[cfg(target_os = "macos")]
    return macos_impl::sequence_token();
    #[cfg(target_os = "linux")]
    return linux_impl::sequence_token();
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    return 0;
}

// ---------------------------------------------------------------------
// Windows: CF_HDROP + GetClipboardSequenceNumber
// ---------------------------------------------------------------------

#[cfg(windows)]
mod windows_impl {
    use super::{ClipboardError, PathBuf};
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;

    use windows::Win32::Foundation::{HANDLE, HWND};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, GetClipboardData, GetClipboardSequenceNumber, IsClipboardFormatAvailable,
        OpenClipboard,
    };
    use windows::Win32::System::Ole::CF_HDROP;
    use windows::Win32::UI::Shell::{DragQueryFileW, HDROP};

    /// The clipboard, held open until dropped: open and close are paired,
    /// since an early return without CloseClipboard would starve other
    /// apps' reads.
    struct Session;

    impl Drop for Session {
        fn drop(&mut self) {
            // SAFETY: paired with the OpenClipboard in `open_session`.
            unsafe {
                let _ = CloseClipboard();
            }
        }
    }

    /// Open the clipboard, the one place this module does.
    fn open_session() -> Result<Session, ClipboardError> {
        // SAFETY: HWND::default() == NULL means "current task's
        // clipboard" per MSDN. Fails while another app holds it.
        if unsafe { OpenClipboard(Some(HWND::default())) }.is_err() {
            return Err(ClipboardError::Unavailable(
                "OpenClipboard failed — another app may hold the clipboard".into(),
            ));
        }
        Ok(Session)
    }

    /// Whether the clipboard holds a file list. A read-only probe that
    /// needs no session.
    fn has_files() -> bool {
        // SAFETY: windows 0.61 surfaces the absent-format case as Err.
        unsafe { IsClipboardFormatAvailable(CF_HDROP.0.into()) }.is_ok()
    }

    /// The files and Explorer's cut/copy flag, read in ONE session. Two
    /// sessions let another app change the clipboard between them, or
    /// hold it at the second open, which turned a Cut into a Copy
    /// (Gemini's review, B-86).
    pub fn read_paste() -> Result<(Vec<PathBuf>, Option<u32>), ClipboardError> {
        if !has_files() {
            return Ok((Vec::new(), None));
        }
        let _session = open_session()?;
        Ok((hdrop_paths()?, drop_effect()))
    }

    /// Explorer's "Preferred DropEffect", read inside a session.
    fn drop_effect() -> Option<u32> {
        use windows::Win32::Foundation::HGLOBAL;
        use windows::Win32::System::DataExchange::RegisterClipboardFormatW;
        use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};

        // SAFETY: a constant, NUL-ended format name.
        let format = unsafe { RegisterClipboardFormatW(windows::core::w!("Preferred DropEffect")) };
        // SAFETY: a read-only probe.
        if format == 0 || unsafe { IsClipboardFormatAvailable(format) }.is_err() {
            return None;
        }
        // SAFETY: the format is on the clipboard; the handle is valid until
        // the session closes, and the value is one DWORD.
        unsafe {
            let handle = GetClipboardData(format).ok()?;
            let global = HGLOBAL(handle.0);
            // Any app can put this format on the clipboard, at any size: fewer
            // than four bytes and the read below ran past the block (Gemini's
            // review, S-45).
            if GlobalSize(global) < std::mem::size_of::<u32>() {
                return None;
            }
            let ptr = GlobalLock(global) as *const u32;
            if ptr.is_null() {
                return None;
            }
            let value = ptr.read_unaligned();
            let _ = GlobalUnlock(global);
            Some(value)
        }
    }

    pub fn sequence_token() -> u64 {
        // Session-scoped, wraps at 2^32; we upcast to u64 so the
        // watcher's saturating-compare logic stays trivial.
        unsafe { GetClipboardSequenceNumber() as u64 }
    }

    pub fn read_file_paths() -> Result<Vec<PathBuf>, ClipboardError> {
        // Fast-exit when the clipboard has no file list at all — no
        // need to OpenClipboard if CF_HDROP isn't registered.
        if !has_files() {
            return Ok(Vec::new());
        }
        let _session = open_session()?;
        hdrop_paths()
    }

    /// The CF_HDROP file list, read inside a session.
    fn hdrop_paths() -> Result<Vec<PathBuf>, ClipboardError> {
        // SAFETY: the caller asserted IsClipboardFormatAvailable.
        let handle = unsafe { GetClipboardData(CF_HDROP.0.into()) };
        let handle: HANDLE = match handle {
            Ok(h) => h,
            Err(e) => {
                return Err(ClipboardError::ReadFailed(format!(
                    "GetClipboardData(CF_HDROP): {e}"
                )));
            }
        };
        let hdrop = HDROP(handle.0 as *mut _);

        // First call with index 0xFFFFFFFF asks DragQueryFileW for the
        // file count; subsequent calls pull each path's wide-char
        // buffer by index.
        // SAFETY: HDROP came straight from GetClipboardData; MSDN
        // guarantees it's valid until CloseClipboard below.
        let count = unsafe { DragQueryFileW(hdrop, u32::MAX, None) };
        if count == 0 {
            return Ok(Vec::new());
        }

        let mut out = Vec::with_capacity(count as usize);
        // Windows paths cap at 32 767 wide chars with the long-path
        // opt-in; allocate per-index, sized to what DragQueryFileW
        // reports (it returns the length needed sans NUL when `buf`
        // is None / 0-length).
        for i in 0..count {
            // SAFETY: `hdrop` valid; `None` buf asks for the length.
            let len_no_nul = unsafe { DragQueryFileW(hdrop, i, None) };
            if len_no_nul == 0 {
                continue;
            }
            let mut buf = vec![0u16; (len_no_nul as usize) + 1];
            // SAFETY: `buf` is sized len+1 to hold the trailing NUL.
            let copied = unsafe { DragQueryFileW(hdrop, i, Some(&mut buf[..])) };
            if copied == 0 {
                continue;
            }
            let os: OsString = OsStringExt::from_wide(&buf[..copied as usize]);
            let path = PathBuf::from(os);
            if !path.as_os_str().is_empty() {
                out.push(path);
            }
        }
        Ok(out)
    }
}

// ---------------------------------------------------------------------
// macOS: NSPasteboard + changeCount
// ---------------------------------------------------------------------

#[cfg(target_os = "macos")]
mod macos_impl {
    use super::{ClipboardError, PathBuf, file_uri_bytes, path_from_bytes};

    use objc2_app_kit::{NSPasteboard, NSPasteboardTypeFileURL};

    pub fn sequence_token() -> u64 {
        // `changeCount` is an NSInteger that bumps every time any app
        // writes to the general pasteboard. Session-scoped; stable
        // across our polling interval.
        // SAFETY: `generalPasteboard` returns a non-null singleton for
        // the lifetime of the app; `changeCount` is a simple getter.
        // `allow(unused_unsafe)`: newer `objc2-app-kit` marks these
        // calls safe; older versions required `unsafe`. The block
        // stays for doc-comment locality even when clippy says the
        // wrapper is redundant.
        //
        // In a pool of its own: these run on Tokio's threads, which have
        // none, so whatever the pasteboard autoreleased stayed until the
        // thread ended, and a polling watcher's threads never do (Gemini's
        // review, B-86).
        objc2::rc::autoreleasepool(|_| {
            #[allow(unused_unsafe)]
            unsafe {
                let pb = NSPasteboard::generalPasteboard();
                pb.changeCount() as u64
            }
        })
    }

    pub fn read_file_paths() -> Result<Vec<PathBuf>, ClipboardError> {
        // In a pool of its own, as `sequence_token` is (B-86).
        objc2::rc::autoreleasepool(|_| {
            // SAFETY: every Obj-C call here is on the main pasteboard
            // singleton with reference-type arguments; the returned
            // NSPasteboardItem's `stringForType:` yields a retained
            // NSString we convert to `String` before drop.
            #[allow(unused_unsafe)]
            unsafe {
                let pb = NSPasteboard::generalPasteboard();
                let Some(items) = pb.pasteboardItems() else {
                    return Ok(Vec::new());
                };
                let mut out = Vec::with_capacity(items.count());
                for i in 0..items.count() {
                    let item = items.objectAtIndex(i);
                    // `public.file-url` is the UTI the Finder copy hands
                    // over. A regular text copy won't have it, so the
                    // loop naturally shorts when the clipboard is text.
                    let Some(ns) = item.stringForType(NSPasteboardTypeFileURL) else {
                        continue;
                    };
                    // `file:///…`, or `file://localhost/…` (RFC 8089,
                    // from apps that round-trip through the web
                    // share-sheet); a remote host names no local file.
                    if let Some(bytes) = file_uri_bytes(&ns.to_string()) {
                        out.push(path_from_bytes(bytes));
                    }
                }
                Ok(out)
            }
        })
    }
}

// ---------------------------------------------------------------------
// Linux: arboard text read + text/uri-list / GNOME x-special parse
// ---------------------------------------------------------------------

#[cfg(target_os = "linux")]
mod linux_impl {
    use super::{ClipboardError, PathBuf, file_uri_bytes, path_from_bytes};
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    /// `arboard` doesn't expose a portable "file list" reader, but
    /// every GTK/KDE/Qt file manager writes the selection as
    /// `text/uri-list` on the primary clipboard when the user hits
    /// Ctrl+C. GNOME additionally writes an `x-special/gnome-copied-files`
    /// blob that starts with the verb (`copy\n` / `cut\n`) followed
    /// by URIs. Both variants appear in the plain-text read; we
    /// tolerate both shapes.
    pub fn read_file_paths() -> Result<Vec<PathBuf>, ClipboardError> {
        let mut board =
            arboard::Clipboard::new().map_err(|e| ClipboardError::Unavailable(e.to_string()))?;
        let text = match board.get_text() {
            Ok(t) => t,
            Err(arboard::Error::ContentNotAvailable) => return Ok(Vec::new()),
            Err(e) => return Err(ClipboardError::ReadFailed(e.to_string())),
        };
        Ok(parse_uri_list(&text))
    }

    pub fn sequence_token() -> u64 {
        // No portable kernel-level sequence counter on Linux; the
        // watcher asks for the text and hashes it so at least
        // content changes register. Cost: ~one string alloc per
        // poll, which at 500 ms intervals is negligible.
        let mut h = DefaultHasher::new();
        let Ok(mut board) = arboard::Clipboard::new() else {
            return 0;
        };
        if let Ok(text) = board.get_text() {
            text.hash(&mut h);
            h.finish()
        } else {
            0
        }
    }

    /// Public for unit tests. Accepts either a bare `file://…` list
    /// (one per line), a GNOME `copy\nfile://…` block, or a plain
    /// absolute-path list (some apps skip the URI encoding entirely).
    /// Silently drops non-`file://` URIs so a browser-copied link
    /// doesn't spawn a paste dialog.
    pub fn parse_uri_list(text: &str) -> Vec<PathBuf> {
        let mut out = Vec::new();
        for raw in text.lines() {
            let line = raw.trim();
            // Skip GNOME's verb prefix, blank lines, and comments.
            if line.is_empty() || line == "copy" || line == "cut" || line.starts_with('#') {
                continue;
            }
            if line.starts_with("file://") {
                // A local file URI only; `file://localhost/a` is `/a`, and
                // a remote host names nothing here (B-86).
                if let Some(bytes) = file_uri_bytes(line) {
                    out.push(path_from_bytes(bytes));
                }
            } else if line.starts_with('/') {
                // Some apps (older GTK) write raw absolute paths when
                // nothing else is available. Accept them.
                out.push(PathBuf::from(line));
            }
        }
        out
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn parses_bare_uri_list() {
            let txt = "file:///home/mike/a.bin\nfile:///home/mike/b.bin\n";
            let paths = parse_uri_list(txt);
            assert_eq!(paths.len(), 2);
            assert_eq!(paths[0], PathBuf::from("/home/mike/a.bin"));
            assert_eq!(paths[1], PathBuf::from("/home/mike/b.bin"));
        }

        #[test]
        fn parses_gnome_x_special_block() {
            let txt = "copy\nfile:///tmp/one\nfile:///tmp/two\n";
            let paths = parse_uri_list(txt);
            assert_eq!(paths.len(), 2);
            assert!(paths.iter().all(|p| p.starts_with("/tmp")));
        }

        #[test]
        fn percent_decodes_spaces() {
            let txt = "file:///home/mike/with%20space.bin\n";
            let paths = parse_uri_list(txt);
            assert_eq!(paths[0], PathBuf::from("/home/mike/with space.bin"));
        }

        #[test]
        fn drops_non_file_uris() {
            let txt = "http://example.com/a\nfile:///ok\nftp://server/b";
            let paths = parse_uri_list(txt);
            assert_eq!(paths.len(), 1);
            assert_eq!(paths[0], PathBuf::from("/ok"));
        }

        #[test]
        fn accepts_bare_absolute_paths() {
            let txt = "/opt/raw/path.bin\n/other/file.txt\n";
            let paths = parse_uri_list(txt);
            assert_eq!(paths.len(), 2);
        }

        #[test]
        fn ignores_comments_and_blank_lines() {
            let txt = "\n# a comment\ncopy\nfile:///x\n\n";
            let paths = parse_uri_list(txt);
            assert_eq!(paths.len(), 1);
        }
    }
}

/// The bytes `s` percent-decodes to: `%XX` is one byte, anything else is
/// kept as it is. Decoded by byte, so a UTF-8 name comes back as itself; the
/// old decoder pushed each byte as a char (é became Ã©) and sliced the
/// string by byte index, which panicked on a `%` before a multi-byte
/// character (Gemini's review, B-22).
#[cfg_attr(windows, allow(dead_code))]
fn percent_decode_bytes(s: &str) -> Vec<u8> {
    let hex = |b: u8| (b as char).to_digit(16).map(|d| d as u8);
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && let (Some(&hi), Some(&lo)) = (bytes.get(i + 1), bytes.get(i + 2))
            && let (Some(hi), Some(lo)) = (hex(hi), hex(lo))
        {
            out.push(hi << 4 | lo);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    out
}

/// The local path a `file:` URI names, percent-decoded: `file:///a`, or
/// `file://localhost/a` in any case. A remote host (`file://server/a`)
/// names no local path. On Linux the `localhost` form kept `localhost/a`,
/// a relative path, and on macOS a remote host became a local folder
/// (Gemini's review, B-86).
#[cfg_attr(windows, allow(dead_code))]
fn file_uri_bytes(uri: &str) -> Option<Vec<u8>> {
    let rest = uri.strip_prefix("file://")?;
    let path = if rest.starts_with('/') {
        rest
    } else {
        let (host, _) = rest.split_once('/')?;
        if !host.eq_ignore_ascii_case("localhost") {
            return None;
        }
        &rest[host.len()..]
    };
    Some(percent_decode_bytes(path)).filter(|bytes| !bytes.is_empty())
}

/// A path from percent-decoded bytes: a Unix path is bytes, UTF-8 or not.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn path_from_bytes(bytes: Vec<u8>) -> PathBuf {
    use std::os::unix::ffi::OsStringExt;
    PathBuf::from(std::ffi::OsString::from_vec(bytes))
}

#[cfg(test)]
mod decode_tests {
    use super::percent_decode_bytes;

    /// B-22 (Gemini, 2026-12-01): each decoded byte was pushed as a char,
    /// so every non-ASCII name copied from Finder, Nautilus or Dolphin came
    /// back as mojibake (é as Ã©).
    #[test]
    fn utf8_escapes_decode_to_their_bytes() {
        assert_eq!(
            percent_decode_bytes("/tmp/caf%C3%A9"),
            "/tmp/café".as_bytes()
        );
        assert_eq!(percent_decode_bytes("/tmp/café"), "/tmp/café".as_bytes());
        assert_eq!(percent_decode_bytes("/tmp/a%20b%20"), b"/tmp/a b ");
    }

    /// B-22: a `%` before a multi-byte character sliced the string inside
    /// that character and panicked.
    #[test]
    fn a_stray_percent_is_kept_as_is() {
        assert_eq!(percent_decode_bytes("/tmp/%é"), "/tmp/%é".as_bytes());
        assert_eq!(percent_decode_bytes("/tmp/100%"), b"/tmp/100%");
        assert_eq!(percent_decode_bytes("/tmp/%2"), b"/tmp/%2");
        assert_eq!(percent_decode_bytes("/tmp/%zz"), b"/tmp/%zz");
    }

    /// B-86 (Gemini, 2026-12-01): on Linux `file://localhost/home/a` kept
    /// `localhost/home/a`, a relative path; on macOS a remote host became a
    /// local folder. Only a local file URI names a local path.
    #[test]
    fn a_file_uri_is_a_local_path_or_nothing() {
        use super::file_uri_bytes;
        let some = |b: &str| Some(b.as_bytes().to_vec());
        assert_eq!(file_uri_bytes("file:///home/a%20b"), some("/home/a b"));
        assert_eq!(file_uri_bytes("file://localhost/home/a"), some("/home/a"));
        assert_eq!(file_uri_bytes("file://LOCALHOST/home/a"), some("/home/a"));
        assert_eq!(
            file_uri_bytes("file://server/share/a"),
            None,
            "a remote host"
        );
        assert_eq!(file_uri_bytes("file://"), None);
        assert_eq!(file_uri_bytes("https://example.org/a"), None);
    }
}

#[cfg(test)]
mod paste_tests {
    use super::paste_is_move;

    /// B-86 (Gemini, 2026-12-01): a paste opened the clipboard twice, once
    /// for the files and once for Explorer's cut/copy flag; another app
    /// holding it at the second open turned a Cut into a Copy. The Windows
    /// side opens it in one place, and a paste reads both in that session.
    /// (Pinned by its text: a real test would overwrite the user's clipboard.)
    #[test]
    fn a_paste_reads_the_clipboard_in_one_session() {
        let src = include_str!("clipboard.rs");
        let start = src.find("mod windows_impl {").unwrap();
        let end = src[start..].find("\n}\n").unwrap() + start;
        let windows = &src[start..end];
        assert_eq!(windows.matches("OpenClipboard(Some(").count(), 1);
        let paste = &windows[windows.find("pub fn read_paste()").unwrap()..];
        let paste = &paste[..paste.find("\n    }\n").unwrap()];
        assert_eq!(paste.matches("open_session()").count(), 1, "{paste}");
        assert!(paste.contains("hdrop_paths()") && paste.contains("drop_effect()"));
    }

    #[test]
    fn explorer_cut_pastes_as_a_move_and_copy_as_a_copy() {
        assert!(paste_is_move(Some(2)), "Cut: DROPEFFECT_MOVE");
        assert!(!paste_is_move(Some(5)), "Copy: COPY | LINK");
        assert!(!paste_is_move(Some(1)));
        assert!(!paste_is_move(Some(3)), "copy or move offered: a copy");
        assert!(!paste_is_move(None), "no effect at all: a copy");
    }
}
