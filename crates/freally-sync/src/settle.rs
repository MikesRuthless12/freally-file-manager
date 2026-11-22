//! Settling a conflict the engine already resolved.
//!
//! When both sides changed a file, the engine picks a winner by its rule,
//! copies the winner's content to both sides, and keeps the loser's old
//! content beside the file on the loser's side, as
//! `name.sync-conflict-<time>-<host>.ext`. The person then settles it:
//!
//! - **keep the winner's side:** the kept copy is deleted;
//! - **keep the loser's side:** the kept copy goes back in place on both
//!   sides (so the next pass sees nothing to do);
//! - **keep both:** nothing moves; the kept copy stays beside the file, and
//!   the next pass carries it to the other side as any new file.
//!
//! Which side lost is read from where the kept copy sits: beside the file on
//! that side. A kept copy anywhere else, or one that isn't a conflict copy,
//! is refused, so the call can only ever touch the pair's own file and its
//! own conflict copy.

use std::path::{Path, PathBuf};

use crate::error::{Result, SyncError};
use crate::walker::join_relpath;

/// Which side the person keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keep {
    Left,
    Right,
    Both,
}

const MARK: &str = ".sync-conflict-";

fn io(path: &Path, source: std::io::Error) -> SyncError {
    SyncError::Io {
        path: path.to_path_buf(),
        source,
    }
}

/// Settle one conflict of the pair `left` ↔ `right` (see the module).
pub fn settle_conflict(
    left: &Path,
    right: &Path,
    relpath: &str,
    kept_copy: &Path,
    keep: Keep,
) -> Result<()> {
    let unsafe_path = || SyncError::UnsafeRelpath(relpath.to_string());
    let left_file = join_relpath(left, relpath).ok_or_else(unsafe_path)?;
    let right_file = join_relpath(right, relpath).ok_or_else(unsafe_path)?;
    // Never through a link on either side: it could lead out of the pair.
    crate::engine::refuse_links(left, relpath)?;
    crate::engine::refuse_links(right, relpath)?;

    let is_conflict_copy = kept_copy
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.contains(MARK));
    if !is_conflict_copy {
        return Err(SyncError::UnsafeRelpath(kept_copy.display().to_string()));
    }
    let beside = |file: &PathBuf| file.parent().is_some() && file.parent() == kept_copy.parent();
    let (loser, loser_file, winner_file) = if beside(&left_file) {
        (Keep::Left, &left_file, &right_file)
    } else if beside(&right_file) {
        (Keep::Right, &right_file, &left_file)
    } else {
        return Err(SyncError::UnsafeRelpath(kept_copy.display().to_string()));
    };

    match keep {
        Keep::Both => Ok(()),
        k if k == loser => {
            // Only a real file is put back: a link planted under a
            // conflict copy's name would carry whatever it points at to
            // the other side.
            let meta = std::fs::symlink_metadata(kept_copy).map_err(|e| io(kept_copy, e))?;
            if !meta.file_type().is_file() {
                return Err(SyncError::UnsafeRelpath(kept_copy.display().to_string()));
            }
            // The loser's old content back in place, on both sides.
            std::fs::rename(kept_copy, loser_file).map_err(|e| io(kept_copy, e))?;
            if let Some(parent) = winner_file.parent() {
                std::fs::create_dir_all(parent).map_err(|e| io(parent, e))?;
            }
            std::fs::copy(loser_file, winner_file).map_err(|e| io(winner_file, e))?;
            Ok(())
        }
        _ => match std::fs::remove_file(kept_copy) {
            // The winner kept: its content is already on both sides.
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(io(kept_copy, e)),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pair after a conflict on `notes/a.txt`: the right side won ("new"
    /// on both sides), the left's "mine" kept beside its file.
    fn after_conflict() -> (tempfile::TempDir, PathBuf, PathBuf, PathBuf) {
        let d = tempfile::tempdir().unwrap();
        let left = d.path().join("left");
        let right = d.path().join("right");
        for root in [&left, &right] {
            std::fs::create_dir_all(root.join("notes")).unwrap();
            std::fs::write(root.join("notes/a.txt"), "new").unwrap();
        }
        let kept = left.join("notes/a.sync-conflict-20261118-120000-pc.txt");
        std::fs::write(&kept, "mine").unwrap();
        (d, left, right, kept)
    }

    fn read(p: &Path) -> String {
        std::fs::read_to_string(p).unwrap()
    }

    #[test]
    fn keeping_the_winner_deletes_the_kept_copy() {
        let (_d, left, right, kept) = after_conflict();
        settle_conflict(&left, &right, "notes/a.txt", &kept, Keep::Right).unwrap();
        assert!(!kept.exists());
        assert_eq!(read(&left.join("notes/a.txt")), "new");
        assert_eq!(read(&right.join("notes/a.txt")), "new");
    }

    #[test]
    fn keeping_the_loser_puts_its_content_back_on_both_sides() {
        let (_d, left, right, kept) = after_conflict();
        settle_conflict(&left, &right, "notes/a.txt", &kept, Keep::Left).unwrap();
        assert!(!kept.exists());
        assert_eq!(read(&left.join("notes/a.txt")), "mine");
        assert_eq!(read(&right.join("notes/a.txt")), "mine");
    }

    #[test]
    fn keeping_both_moves_nothing() {
        let (_d, left, right, kept) = after_conflict();
        settle_conflict(&left, &right, "notes/a.txt", &kept, Keep::Both).unwrap();
        assert_eq!(read(&kept), "mine");
        assert_eq!(read(&left.join("notes/a.txt")), "new");
    }

    /// A "kept copy" that is a link (planted in the synced folder) is
    /// refused: keeping it would copy whatever it points at to the other
    /// side.
    #[test]
    fn a_kept_copy_that_is_a_link_is_refused() {
        let (d, left, right, kept) = after_conflict();
        let secret = d.path().join("secret.txt");
        std::fs::write(&secret, "not yours").unwrap();
        std::fs::remove_file(&kept).unwrap();
        #[cfg(unix)]
        let linked = std::os::unix::fs::symlink(&secret, &kept).is_ok();
        #[cfg(windows)]
        let linked = std::os::windows::fs::symlink_file(&secret, &kept).is_ok();
        if !linked {
            // Windows without the right to make links: nothing to test here.
            return;
        }
        assert!(settle_conflict(&left, &right, "notes/a.txt", &kept, Keep::Left).is_err());
        assert_eq!(read(&right.join("notes/a.txt")), "new");
        assert_eq!(read(&left.join("notes/a.txt")), "new");
    }

    #[test]
    fn a_copy_that_is_not_a_conflict_copy_or_not_beside_the_file_is_refused() {
        let (_d, left, right, kept) = after_conflict();
        // Not a conflict copy: the pair's own file.
        let own = left.join("notes/a.txt");
        assert!(settle_conflict(&left, &right, "notes/a.txt", &own, Keep::Right).is_err());
        assert_eq!(read(&own), "new");
        // A conflict copy elsewhere (another folder of the tree).
        let elsewhere = left.join("b.sync-conflict-20261118-120000-pc.txt");
        std::fs::write(&elsewhere, "other").unwrap();
        assert!(settle_conflict(&left, &right, "notes/a.txt", &elsewhere, Keep::Right).is_err());
        assert!(elsewhere.exists());
        // A relpath that escapes the pair.
        assert!(settle_conflict(&left, &right, "../x.txt", &kept, Keep::Right).is_err());
        assert!(kept.exists());
    }

    /// A folder on the other side that is a link out of the pair is never
    /// written through when the loser's copy goes back (the RC security
    /// review, 2026-11-18).
    #[test]
    fn a_link_on_the_other_side_is_never_written_through() {
        let (d, left, right, kept) = after_conflict();
        let outside = d.path().join("outside");
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::remove_dir_all(right.join("notes")).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(&outside, right.join("notes")).unwrap();
        #[cfg(windows)]
        assert!(
            std::process::Command::new("cmd")
                .args(["/C", "mklink", "/J"])
                .arg(right.join("notes"))
                .arg(&outside)
                .output()
                .unwrap()
                .status
                .success()
        );
        assert!(settle_conflict(&left, &right, "notes/a.txt", &kept, Keep::Left).is_err());
        assert!(
            !outside.join("a.txt").exists(),
            "nothing landed outside the pair"
        );
        assert_eq!(read(&kept), "mine", "the kept copy is untouched");
    }
}
