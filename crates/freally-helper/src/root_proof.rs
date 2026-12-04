//! Proof that the peer on the other end of the Unix elevation socket runs as
//! root (Gemini's review, S-17).
//!
//! On Linux and macOS the app waits for the helper on a loopback port, and
//! anything on the machine can connect to it. A peer that connected first
//! could answer for the helper (`ElevatedRetryOk { bytes: 0 }`: files
//! silently dropped) and read the paths it was sent. A secret handed to the
//! helper on its command line proves nothing: any account can read another
//! process's arguments. So the app names, after the peer connects, a fresh
//! directory of its own (0700) and a nonce; the helper writes the nonce into
//! a new file there; the app accepts only a regular file owned by root that
//! holds it. Another account cannot write in that directory, and a process
//! of the app's own account cannot make a file root owns.

use std::io::{Read, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::Path;

/// The proof's name inside the directory the app names.
pub const PROOF_FILE: &str = "proof";

/// The helper's side, running as root: write `nonce` into a new file in
/// `dir`. `dir` must be a real directory (not a link), open to its owner
/// only, and not root's: the account asking's own, never a system folder.
/// An existing name, a link included, is refused (`create_new`).
pub fn write_proof(dir: &Path, nonce: &str) -> Result<(), String> {
    if !dir.is_absolute() {
        return Err("the proof directory must be absolute".into());
    }
    if nonce.len() < 32
        || nonce.len() > 128
        || !nonce
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
        return Err("the nonce is not one the app makes".into());
    }
    let md = std::fs::symlink_metadata(dir).map_err(|e| format!("proof directory: {e}"))?;
    if !md.file_type().is_dir() || md.uid() == 0 || md.mode() & 0o077 != 0 {
        return Err("the proof directory is not a private directory of the account asking".into());
    }
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(dir.join(PROOF_FILE))
        .map_err(|e| format!("proof file: {e}"))?;
    file.write_all(nonce.as_bytes())
        .map_err(|e| format!("proof file: {e}"))
}

/// The app's side: the proof in `dir` is a regular file root owns, holding
/// `nonce`. The checks are of the file opened, not of the name, so it can't
/// be swapped between the look and the read.
pub fn verify_proof(dir: &Path, nonce: &str) -> Result<(), String> {
    let file = std::fs::File::open(dir.join(PROOF_FILE))
        .map_err(|e| format!("no proof from the peer: {e}"))?;
    let md = file.metadata().map_err(|e| format!("proof: {e}"))?;
    if !md.is_file() || md.uid() != 0 {
        return Err("the proof was not written by root".into());
    }
    let mut held = String::new();
    (&file)
        .take(256)
        .read_to_string(&mut held)
        .map_err(|e| format!("proof: {e}"))?;
    if held != nonce {
        return Err("the proof does not hold this connection's nonce".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    const NONCE: &str = "0123456789abcdef0123456789abcdef";

    fn running_as_root() -> bool {
        let probe = tempfile::NamedTempFile::new().unwrap();
        probe.as_file().metadata().unwrap().uid() == 0
    }

    fn private_dir() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
        dir
    }

    /// S-17: the helper writes only into a private directory of the account
    /// asking: never root's own, never one open to others, never through a
    /// link, never over a name already there.
    #[test]
    fn the_helper_writes_its_proof_only_where_it_should() {
        assert!(
            write_proof(Path::new("/"), NONCE).is_err(),
            "root's own directory"
        );
        assert!(write_proof(Path::new("relative"), NONCE).is_err());

        let dir = private_dir();
        if running_as_root() {
            // The account asking is not root: give the directory to another.
            std::os::unix::fs::chown(dir.path(), Some(1000), Some(1000)).unwrap();
        }
        assert!(
            write_proof(dir.path(), "short").is_err(),
            "a nonce the app never makes"
        );

        let open = private_dir();
        std::fs::set_permissions(open.path(), std::fs::Permissions::from_mode(0o755)).unwrap();
        if running_as_root() {
            std::os::unix::fs::chown(open.path(), Some(1000), Some(1000)).unwrap();
        }
        assert!(write_proof(open.path(), NONCE).is_err(), "open to others");

        let link = private_dir();
        let via = link.path().join("via");
        std::os::unix::fs::symlink(dir.path(), &via).unwrap();
        assert!(write_proof(&via, NONCE).is_err(), "through a link");

        assert!(write_proof(dir.path(), NONCE).is_ok());
        assert!(
            write_proof(dir.path(), NONCE).is_err(),
            "a name already there"
        );
    }

    /// S-17: the app accepts only root's file holding its nonce.
    #[test]
    fn only_roots_file_with_the_nonce_is_a_proof() {
        let dir = private_dir();
        assert!(verify_proof(dir.path(), NONCE).is_err(), "no proof at all");
        let proof = dir.path().join(PROOF_FILE);
        std::fs::write(&proof, NONCE).unwrap();
        if running_as_root() {
            assert!(verify_proof(dir.path(), NONCE).is_ok(), "root's file");
            assert!(verify_proof(dir.path(), "another-nonce-another-nonce-1234").is_err());
            std::os::unix::fs::chown(&proof, Some(1000), Some(1000)).unwrap();
        }
        assert!(
            verify_proof(dir.path(), NONCE).is_err(),
            "a file another account owns, with the right nonce"
        );
    }
}
