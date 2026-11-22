//! Roadmap 17.5t — Settings → Forensic chain-of-custody, wired.
//!
//! Until 2026-11-18 the tab was a Phase 43 placeholder: its switches
//! lived in the component and were forgotten on close, the TSA URL went
//! nowhere, and Generate / Import / Export only toasted "staged". Now:
//!
//! - its three settings are a group of their own
//!   (`freally_settings::ProvenanceSettings`, through the Settings DTO);
//! - the signing key is made here (`provenance_keygen`), or taken from a
//!   PKCS#8 PEM ed25519 key (`provenance_import_key`, what
//!   `freally provenance keygen` writes), and its public half written
//!   out for whoever verifies (`provenance_export_public_key`);
//! - the runner (`runner.rs`) builds a [`freally_provenance::FreallyProvenanceSink`]
//!   for each new copy or move job while the setting is on, and writes the
//!   signed manifest beside the destination when the job succeeds
//!   ([`manifest_path_for`]).
//!
//! # Where the key lives
//!
//! One file, `provenance-signing-key.pem`, beside `settings.toml` (so in
//! portable mode beside the binary, with everything else), like an SSH
//! private key: written whole and renamed into place, readable only by
//! its owner on Unix, under the user's own profile on Windows. Only the
//! public half ever leaves the machine, and only when exported. The
//! settings never hold it.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use freally_provenance::{FreallyProvenanceSink, SigningKey, SinkConfig, VerifyingKey};
use freally_settings::ProvenanceSettings;
use serde::Serialize;
use tauri::State;

use crate::ipc_safety::validate_ipc_path;
use crate::state::AppState;

/// The signing key's file, beside the settings.
pub const KEY_FILE: &str = "provenance-signing-key.pem";

/// The manifest's name beside a job's destination.
pub const MANIFEST_SUFFIX: &str = ".freally-provenance.cbor";

/// A PEM key file is a few hundred bytes; anything far larger is not one.
const KEY_FILE_LIMIT: u64 = 16 * 1024;

/// Where the signing key is kept for this app's settings.
pub fn key_path(settings_path: &Path) -> PathBuf {
    settings_path
        .parent()
        .map_or_else(|| PathBuf::from(KEY_FILE), |dir| dir.join(KEY_FILE))
}

/// The signing key, when one has been made or imported and it still
/// reads; `None` otherwise (a damaged file is said in the log).
pub fn load_signing_key(path: &Path) -> Option<SigningKey> {
    let pem = std::fs::read_to_string(path).ok()?;
    match freally_provenance::signing_key_from_pem(&pem) {
        Ok(key) => Some(key),
        Err(e) => {
            tracing::warn!(path = %path.display(), error = %e, "the provenance signing key does not read");
            None
        }
    }
}

/// A short, stable name for a public key, shown in the tab:
/// `ed25519:` and the first 16 bytes of its BLAKE3, in hex.
pub fn fingerprint(key: &VerifyingKey) -> String {
    let digest = blake3::hash(key.as_bytes());
    format!("ed25519:{}", hex::encode(&digest.as_bytes()[..16]))
}

/// Write the signing key whole, then rename it into place, owner-only.
fn store_key(path: &Path, key: &SigningKey) -> Result<(), String> {
    let pem = freally_provenance::signing_key_to_pem(key).map_err(|e| e.to_string())?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let tmp = path.with_extension("pem.tmp");
    write_private(&tmp, pem.as_bytes()).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(unix)]
fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

#[cfg(not(unix))]
fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    std::fs::write(path, bytes)
}

/// Where a job's manifest is written: beside its destination, never
/// inside a copied tree (`D:\Backup\Photos` → `D:\Backup\Photos.freally-provenance.cbor`).
pub fn manifest_path_for(dst: &Path) -> PathBuf {
    let mut name = dst
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_default();
    if name.is_empty() {
        name.push("job");
    }
    name.push(MANIFEST_SUFFIX);
    dst.with_file_name(name)
}

/// Said to the window when a job's manifest is written and Settings →
/// Forensic's "Show manifest after each completed job" is on.
pub const EVENT_MANIFEST: &str = "provenance-manifest";

/// A job's manifest, written: where, how many files, signed, stamped.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestDto {
    pub job_id: u64,
    pub path: String,
    pub files: usize,
    pub signed: bool,
    pub stamped: bool,
    /// Why there is no timestamp, when one was asked for.
    pub stamp_error: Option<String>,
}

/// The roots a job's files are recorded against: a tree's own (its files
/// relative to it), a single file's folders (the file by its name).
pub fn roots_for(src: &Path, dst: &Path, src_is_dir: bool) -> (PathBuf, PathBuf) {
    if src_is_dir {
        (src.to_path_buf(), dst.to_path_buf())
    } else {
        let parent = |p: &Path| p.parent().map_or_else(PathBuf::new, Path::to_path_buf);
        (parent(src), parent(dst))
    }
}

/// The sink one job records into: signed with the key the tab made or
/// imported (unsigned when there is none), stamped by the TSA when one is
/// named.
pub fn sink_for_job(
    settings: &ProvenanceSettings,
    settings_path: &Path,
    src: &Path,
    dst: &Path,
    src_is_dir: bool,
) -> Arc<FreallyProvenanceSink> {
    let (src_root, dst_root) = roots_for(src, dst, src_is_dir);
    let mut config = SinkConfig::new(src_root, dst_root);
    config.signing_key = load_signing_key(&key_path(settings_path));
    let tsa = settings.tsa_url.trim();
    config.tsa_url = (!tsa.is_empty()).then(|| tsa.to_string());
    FreallyProvenanceSink::new(config)
}

/// Write a finished job's manifest beside its destination, off the async
/// workers (signing, and the TSA's round trip). `None` when nothing was
/// recorded (a move within one drive is a rename: no byte was read) or the
/// manifest could not be written (said in the log).
pub async fn finish_job(
    sink: Arc<FreallyProvenanceSink>,
    dst: PathBuf,
    job_id: u64,
) -> Option<ManifestDto> {
    if sink.file_count() == 0 {
        tracing::info!(job_id, "provenance: no file was read, so no manifest");
        return None;
    }
    let path = manifest_path_for(&dst);
    let at = path.clone();
    let written =
        tauri::async_runtime::spawn_blocking(move || sink.finalize_to_path_unless_stamp_fails(&at))
            .await;
    match written {
        Ok(Ok((manifest, stamp_error))) => Some(ManifestDto {
            job_id,
            path: path.display().to_string(),
            files: manifest.files.len(),
            signed: manifest.signature.is_some(),
            stamped: manifest.timestamp.is_some(),
            stamp_error: stamp_error.map(|e| e.to_string()),
        }),
        Ok(Err(e)) => {
            tracing::warn!(job_id, path = %path.display(), error = %e, "provenance: the manifest was not written");
            None
        }
        Err(e) => {
            tracing::warn!(job_id, error = %e, "provenance: the manifest task failed");
            None
        }
    }
}

/// The tab's key line: the stored key's fingerprint, or none.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProvenanceKeyDto {
    pub fingerprint: Option<String>,
}

fn key_dto(path: &Path) -> ProvenanceKeyDto {
    ProvenanceKeyDto {
        fingerprint: load_signing_key(path).map(|k| fingerprint(&k.verifying_key())),
    }
}

/// The signing key the tab shows: its fingerprint, or none yet.
#[tauri::command]
pub fn provenance_key_status(state: State<'_, AppState>) -> ProvenanceKeyDto {
    key_dto(&key_path(&state.settings_path))
}

/// Make a new signing key (replacing any before it: the tab asks first).
#[tauri::command]
pub fn provenance_keygen(state: State<'_, AppState>) -> Result<ProvenanceKeyDto, String> {
    let path = key_path(&state.settings_path);
    store_key(&path, &freally_provenance::generate_signing_key())?;
    Ok(key_dto(&path))
}

/// Take a PKCS#8 PEM ed25519 private key from a file (what
/// `freally provenance keygen --out` writes) as the signing key.
#[tauri::command]
pub fn provenance_import_key(
    path: String,
    state: State<'_, AppState>,
) -> Result<ProvenanceKeyDto, String> {
    let from = validate_ipc_path(&path).map_err(|e| e.to_string())?;
    let key = read_key_file(&from)?;
    let to = key_path(&state.settings_path);
    store_key(&to, &key)?;
    Ok(key_dto(&to))
}

fn read_key_file(from: &Path) -> Result<SigningKey, String> {
    let size = std::fs::metadata(from)
        .map_err(|e| format!("{}: {e}", from.display()))?
        .len();
    if size > KEY_FILE_LIMIT {
        return Err(format!("{}: not a PEM key ({size} bytes)", from.display()));
    }
    let pem = std::fs::read_to_string(from).map_err(|e| format!("{}: {e}", from.display()))?;
    freally_provenance::signing_key_from_pem(&pem).map_err(|e| format!("{}: {e}", from.display()))
}

/// Write the signing key's public half (PEM) to `path`, for whoever
/// verifies the manifests. Fails when there is no key yet.
#[tauri::command]
pub fn provenance_export_public_key(
    path: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let to = validate_ipc_path(&path).map_err(|e| e.to_string())?;
    let key = load_signing_key(&key_path(&state.settings_path))
        .ok_or("no signing key yet: generate or import one first")?;
    let pem = freally_provenance::verifying_key_to_pem(&key.verifying_key())
        .map_err(|e| e.to_string())?;
    std::fs::write(&to, pem).map_err(|e| format!("{}: {e}", to.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_is_kept_beside_the_settings() {
        let settings = Path::new("C:/data/FreallyData/settings.toml");
        assert_eq!(
            key_path(settings),
            Path::new("C:/data/FreallyData").join(KEY_FILE)
        );
    }

    #[test]
    fn a_stored_key_reads_back_with_the_same_fingerprint() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(KEY_FILE);
        assert!(
            load_signing_key(&path).is_none(),
            "no key before one is made"
        );
        let key = freally_provenance::generate_signing_key();
        store_key(&path, &key).unwrap();
        let back = load_signing_key(&path).expect("the key reads back");
        assert_eq!(
            fingerprint(&back.verifying_key()),
            fingerprint(&key.verifying_key())
        );
        assert!(fingerprint(&key.verifying_key()).starts_with("ed25519:"));
        assert_eq!(
            fingerprint(&key.verifying_key()).len(),
            "ed25519:".len() + 32
        );
    }

    #[cfg(unix)]
    #[test]
    fn the_key_file_is_its_owners_alone() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(KEY_FILE);
        store_key(&path, &freally_provenance::generate_signing_key()).unwrap();
        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    #[test]
    fn an_imported_key_must_be_a_pem_key() {
        let dir = tempfile::tempdir().unwrap();
        let junk = dir.path().join("junk.pem");
        std::fs::write(&junk, "not a key").unwrap();
        assert!(read_key_file(&junk).is_err());
        let big = dir.path().join("big.pem");
        std::fs::write(&big, vec![b'a'; (KEY_FILE_LIMIT + 1) as usize]).unwrap();
        assert!(read_key_file(&big).unwrap_err().contains("not a PEM key"));
        let good = dir.path().join("good.pem");
        let key = freally_provenance::generate_signing_key();
        std::fs::write(&good, freally_provenance::signing_key_to_pem(&key).unwrap()).unwrap();
        assert_eq!(
            read_key_file(&good).unwrap().verifying_key(),
            key.verifying_key()
        );
    }

    #[test]
    fn the_manifest_sits_beside_the_destination() {
        assert_eq!(
            manifest_path_for(Path::new("D:/Backup/Photos")),
            Path::new("D:/Backup/Photos.freally-provenance.cbor")
        );
        assert_eq!(
            manifest_path_for(Path::new("D:/Backup/report.pdf")),
            Path::new("D:/Backup/report.pdf.freally-provenance.cbor")
        );
    }
}
