//! Walk one side of a sync pair and return a `relpath → SideState`
//! map.
//!
//! The walker is deliberately synchronous: walkdir + streaming
//! BLAKE3 hashing is CPU-bound and small compared to the copy pass
//! that follows. Running inside `spawn_blocking` from the async
//! engine keeps the reactor free.
//!
//! Entries are normalized to forward-slash separators so the DB key
//! space is stable across Windows ↔ Linux ↔ macOS. The sync state DB
//! uses the same convention.
//!
//! The `.freally-sync.db` file itself is skipped — it lives inside
//! the left root by default and must not appear as a synced relpath.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use walkdir::WalkDir;

use crate::error::{Result, SyncError};
use crate::types::{FileMeta, SideState};

const HASH_BUF_SIZE: usize = 64 * 1024;

/// Walk one side and return a sorted `relpath → SideState` map.
/// Missing root → empty map (not an error). An `db_filename` the
/// walker should skip lets the caller exclude the pair DB file when
/// it lives inside the tree.
pub fn scan_side(root: &Path, skip_filenames: &[&str]) -> Result<BTreeMap<String, SideState>> {
    scan_side_until(root, skip_filenames, || false)
}

/// [`scan_side`], asking `stop` before each file; `true` ends the walk
/// with [`SyncError::Cancelled`]. Every file is opened and hashed, so a
/// big side takes a while, and a pass cancelled while it reads must
/// stop there (RC mark, 2026-11-18: the app leg's `@sync.cancel` saw a
/// cancelled pass go on reading for over 30 s).
pub fn scan_side_until(
    root: &Path,
    skip_filenames: &[&str],
    stop: impl Fn() -> bool,
) -> Result<BTreeMap<String, SideState>> {
    if !root.exists() {
        return Err(SyncError::RootNotAccessible {
            path: root.to_path_buf(),
            reason: "path does not exist".to_string(),
        });
    }
    if !root.is_dir() {
        return Err(SyncError::RootNotAccessible {
            path: root.to_path_buf(),
            reason: "path is not a directory".to_string(),
        });
    }
    // A symlinked / junctioned root must be refused loudly, never walked.
    //
    // `is_dir()` follows the link, so such a root passes the checks
    // above. With `follow_root_links(false)` below the walk then yields
    // only the root entry, which the loop skips — producing an EMPTY
    // map. That is the most dangerous possible result here: the engine
    // reads "left absent, had baseline, right present" and emits
    // `SyncAction::Delete` for every file, so a mirror pass would wipe
    // the other side. Fail the pass instead.
    match std::fs::symlink_metadata(root) {
        Ok(md) if md.file_type().is_symlink() => {
            return Err(SyncError::RootNotAccessible {
                path: root.to_path_buf(),
                reason: "path is a symlink or junction; point the pair at the \
                         real directory so a scan cannot come back empty"
                    .to_string(),
            });
        }
        Ok(_) => {}
        Err(e) => {
            return Err(SyncError::RootNotAccessible {
                path: root.to_path_buf(),
                reason: format!("cannot stat path: {e}"),
            });
        }
    }

    let mut out = BTreeMap::new();
    // `follow_root_links` defaults to true, so this must be set explicitly
    // or a symlinked sync root is walked into its target - and this listing
    // drives destination deletions.
    for entry in WalkDir::new(root)
        .follow_links(false)
        .follow_root_links(false)
    {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                // walkdir's transient errors (permission denied on
                // one subfolder, etc.) shouldn't abort the whole
                // walk — record the path + keep going. A stricter
                // policy could surface these as conflicts, but for
                // now we log via the typed error path only when the
                // entire root is inaccessible.
                let path = e.path().map(|p| p.to_path_buf()).unwrap_or_default();
                return Err(SyncError::Io {
                    path,
                    source: e
                        .into_io_error()
                        .unwrap_or_else(|| std::io::Error::other("walkdir transient error")),
                });
            }
        };
        if !entry.file_type().is_file() {
            continue;
        }
        if stop() {
            return Err(SyncError::Cancelled);
        }
        let rel = entry.path().strip_prefix(root).map_err(|_| SyncError::Io {
            path: entry.path().to_path_buf(),
            source: std::io::Error::other("strip_prefix failed"),
        })?;

        // Skip the pair DB + any caller-supplied exclusions.
        if let Some(name) = rel.file_name().and_then(|n| n.to_str())
            && skip_filenames.contains(&name)
        {
            continue;
        }

        let relpath = normalize_relpath(rel);
        let meta = read_file_meta(entry.path())?;
        out.insert(
            relpath.clone(),
            SideState {
                relpath,
                meta: Some(meta),
            },
        );
    }
    Ok(out)
}

/// Does this volume treat `Foo.txt` and `foo.txt` as the same file?
///
/// Probed, not assumed. NTFS, exFAT and a default-configured APFS are
/// case-insensitive while ext4 is not — but any of them can be mounted
/// the other way, and a sync root is often a network share whose
/// semantics come from the far end, not from the host running us.
///
/// The probe flips the case of one letter in the final component and
/// asks whether the same directory answers to the new spelling.
/// Comparing *canonicalized* paths rather than merely "did the stat
/// succeed" is what makes it sound on a case-sensitive volume that
/// happens to hold both `Photos` and `photos`: there the two
/// canonicalize differently, so we correctly answer false.
///
/// Errs toward `false` — treating a case-insensitive volume as
/// sensitive costs a redundant copy, while the reverse would collapse
/// two genuinely distinct files onto one.
pub(crate) fn is_case_insensitive(root: &Path) -> bool {
    let Some(name) = root.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    let Some(flipped) = flip_one_ascii_letter(name) else {
        return false;
    };
    let probe = root.with_file_name(flipped);
    match (std::fs::canonicalize(&probe), std::fs::canonicalize(root)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// Flip the case of the first ASCII letter, or `None` when there is
/// none to flip (a purely numeric or symbolic directory name tells us
/// nothing about the volume).
fn flip_one_ascii_letter(name: &str) -> Option<String> {
    let idx = name.char_indices().find_map(|(i, c)| {
        if c.is_ascii_alphabetic() {
            Some(i)
        } else {
            None
        }
    })?;
    let mut out = String::with_capacity(name.len());
    for (i, c) in name.char_indices() {
        if i == idx {
            if c.is_ascii_uppercase() {
                out.push(c.to_ascii_lowercase());
            } else {
                out.push(c.to_ascii_uppercase());
            }
        } else {
            out.push(c);
        }
    }
    Some(out)
}

/// The key two spellings of one filename share on a case-insensitive
/// volume. Only ever used to *group* relpaths — never to name a file,
/// because the on-disk spelling is what has to be opened.
pub(crate) fn fold_relpath(relpath: &str) -> String {
    relpath.to_lowercase()
}

/// Normalize a relative path to forward-slash form. Idempotent.
pub(crate) fn normalize_relpath(p: &Path) -> String {
    let mut s = String::with_capacity(p.as_os_str().len());
    for (i, c) in p.components().enumerate() {
        if i > 0 {
            s.push('/');
        }
        match c {
            std::path::Component::Normal(os) => s.push_str(&os.to_string_lossy()),
            std::path::Component::RootDir => {}
            std::path::Component::Prefix(_) => {}
            std::path::Component::CurDir => {}
            // ParentDir should never appear — we walk forward. If it
            // does, keep it verbatim so the caller notices.
            std::path::Component::ParentDir => s.push_str(".."),
        }
    }
    s
}

/// Reconstruct an absolute path from a pair root + normalized
/// relpath. Handles Windows + Unix separators uniformly.
///
/// Returns `None` when the relpath contains a `..` segment, an
/// embedded NUL/control char, or a Windows drive prefix — any of
/// which would let an attacker who can write the sync `.freally-sync.db`
/// (which lives inside the synced tree by default) plant a baseline
/// row whose key escapes the pair root. Callers must treat `None`
/// as a fatal-for-this-relpath outcome and skip the operation.
pub(crate) fn join_relpath(root: &Path, relpath: &str) -> Option<PathBuf> {
    if relpath.contains('\0') {
        return None;
    }
    if relpath.chars().any(|c| c.is_control() && c != '\t') {
        return None;
    }
    // NOTE: no substring test for `..` here. The per-segment loop below
    // does that correctly, and a `contains("..")` check also rejected
    // ordinary filenames — `archive..2024.zip`, `photo..raw.cr2`. Every
    // caller propagates a `None` with `?`, so one such file failed the
    // entire pass and every action sorting after it, on every run,
    // forever. Same reasoning for `:`, which is a perfectly legal
    // filename character on Linux and macOS: the drive-prefix case is
    // what matters, and that is a `:` at position 1 of the whole path.
    if relpath.starts_with('/') || relpath.starts_with('\\') {
        return None;
    }
    let b = relpath.as_bytes();
    if b.len() >= 2 && b[1] == b':' && b[0].is_ascii_alphabetic() {
        return None;
    }
    let mut p = root.to_path_buf();
    for segment in relpath.split('/').filter(|s| !s.is_empty()) {
        // Defence-in-depth: a segment containing `..` already fails
        // the top-level guard, but reject Windows-separator-bearing
        // segments here too — `foo\..\bar` is a single POSIX
        // component but parses with separators on Windows.
        if segment == ".." || segment.contains('\\') {
            return None;
        }
        p.push(segment);
    }
    Some(p)
}

/// Capture one file's mtime + size + BLAKE3 digest.
pub(crate) fn read_file_meta(path: &Path) -> Result<FileMeta> {
    let md = std::fs::metadata(path).map_err(|e| SyncError::Io {
        path: path.to_path_buf(),
        source: e,
    })?;
    let mtime_ms = md
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let size = md.len();
    let blake3 = hash_file(path)?;
    Ok(FileMeta {
        mtime_ms,
        size,
        blake3,
    })
}

fn hash_file(path: &Path) -> Result<[u8; 32]> {
    let f = File::open(path).map_err(|e| SyncError::Io {
        path: path.to_path_buf(),
        source: e,
    })?;
    let mut reader = BufReader::with_capacity(HASH_BUF_SIZE, f);
    let mut hasher = blake3::Hasher::new();
    let mut buf = [0u8; HASH_BUF_SIZE];
    loop {
        let n = reader.read(&mut buf).map_err(|e| SyncError::Io {
            path: path.to_path_buf(),
            source: e,
        })?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(*hasher.finalize().as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn scan_empty_dir_returns_empty_map() {
        let d = tempdir().unwrap();
        let map = scan_side(d.path(), &[]).unwrap();
        assert!(map.is_empty());
    }

    /// RC mark, 2026-11-18: a pass cancelled while it reads a side stops
    /// reading, rather than opening and hashing every file left.
    #[test]
    fn a_scan_asked_to_stop_stops_before_the_next_file() {
        use std::cell::Cell;
        let d = tempdir().unwrap();
        for i in 0..50 {
            std::fs::write(d.path().join(format!("f{i}.txt")), b"x").unwrap();
        }
        let asked = Cell::new(0);
        let err = scan_side_until(d.path(), &[], || {
            asked.set(asked.get() + 1);
            asked.get() > 3
        })
        .unwrap_err();
        assert!(matches!(err, SyncError::Cancelled), "got {err:?}");
        assert_eq!(asked.get(), 4, "asked once a file, until it said stop");
    }

    #[test]
    fn scan_missing_dir_is_typed_error() {
        let err = scan_side(Path::new("/does/not/exist"), &[]).unwrap_err();
        assert!(matches!(err, SyncError::RootNotAccessible { .. }));
    }

    #[test]
    fn scan_one_file_reports_relpath_hash_size_mtime() {
        let d = tempdir().unwrap();
        std::fs::write(d.path().join("hello.txt"), b"hello").unwrap();
        let map = scan_side(d.path(), &[]).unwrap();
        assert_eq!(map.len(), 1);
        let v = map.get("hello.txt").unwrap();
        assert_eq!(v.relpath, "hello.txt");
        let m = v.meta.as_ref().unwrap();
        assert_eq!(m.size, 5);
        assert_ne!(m.blake3, [0u8; 32]);
    }

    #[test]
    fn scan_nested_dirs_use_forward_slash() {
        let d = tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("sub/deeper")).unwrap();
        std::fs::write(d.path().join("sub/deeper/x.txt"), b"x").unwrap();
        let map = scan_side(d.path(), &[]).unwrap();
        assert_eq!(map.len(), 1);
        assert!(map.contains_key("sub/deeper/x.txt"));
    }

    #[test]
    fn scan_skips_pair_db_file() {
        let d = tempdir().unwrap();
        std::fs::write(d.path().join(".freally-sync.db"), b"db").unwrap();
        std::fs::write(d.path().join("real.txt"), b"r").unwrap();
        let map = scan_side(d.path(), &[".freally-sync.db"]).unwrap();
        assert!(!map.contains_key(".freally-sync.db"));
        assert!(map.contains_key("real.txt"));
    }

    #[test]
    fn hashes_differ_for_different_content() {
        let d = tempdir().unwrap();
        std::fs::write(d.path().join("a.txt"), b"AAA").unwrap();
        std::fs::write(d.path().join("b.txt"), b"BBB").unwrap();
        let map = scan_side(d.path(), &[]).unwrap();
        let ha = map.get("a.txt").unwrap().meta.as_ref().unwrap().blake3;
        let hb = map.get("b.txt").unwrap().meta.as_ref().unwrap().blake3;
        assert_ne!(ha, hb);
    }

    #[test]
    fn join_relpath_round_trips() {
        let root = Path::new("/tmp/sync");
        let joined = join_relpath(root, "foo/bar/baz.txt").expect("safe relpath joins to Some(_)");
        assert!(joined.ends_with("foo/bar/baz.txt") || joined.ends_with("foo\\bar\\baz.txt"));
    }

    #[test]
    fn join_relpath_rejects_traversal_and_separators() {
        let root = Path::new("/tmp/sync");
        assert!(join_relpath(root, "../etc/passwd").is_none());
        assert!(join_relpath(root, "foo/../bar").is_none());
        assert!(join_relpath(root, "/etc/passwd").is_none());
        assert!(join_relpath(root, "C:\\Windows").is_none());
        assert!(join_relpath(root, "foo\\..\\bar").is_none());
        assert!(join_relpath(root, "foo\nbar").is_none());
        assert!(join_relpath(root, "foo\0bar").is_none());
    }

    /// Ordinary filenames that merely *contain* `..` or `:` must join.
    ///
    /// The guard used to be `relpath.contains("..")` and
    /// `relpath.contains(':')`. Every caller propagates a `None` with
    /// `?`, so a single file named `archive..2024.zip` failed the whole
    /// sync pass — and every action sorting after it in `BTreeSet`
    /// order — on every run, permanently.
    #[test]
    fn join_relpath_accepts_ordinary_names_with_dots_and_colons() {
        let root = Path::new("/tmp/sync");
        for name in [
            "archive..2024.zip",
            "photo..raw.cr2",
            "a..b/c..d.txt",
            "..leading-dots.txt",
            "trailing..",
            "notes:draft.md",
            "12:30 meeting.txt",
        ] {
            assert!(
                join_relpath(root, name).is_some(),
                "{name} is an ordinary filename and must join",
            );
        }
    }

    /// …while a real `..` *segment* or drive prefix still cannot.
    #[test]
    fn join_relpath_still_rejects_real_escapes() {
        let root = Path::new("/tmp/sync");
        for name in [
            "..",
            "../x",
            "a/../../x",
            "a/..",
            "D:/drive.txt",
            "z:relative.txt",
        ] {
            assert!(
                join_relpath(root, name).is_none(),
                "{name} escapes the pair root and must be rejected",
            );
        }
    }
}
