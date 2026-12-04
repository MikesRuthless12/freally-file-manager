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
//! A normal install: one file, `provenance-signing-key.pem`, beside
//! `settings.toml`, like an SSH private key: written whole and renamed into
//! place, readable only by its owner on Unix, under the user's own profile
//! on Windows.
//!
//! ⛔ A **portable** install keeps it in the stick's credential vault
//! (`credentials.age`, the user's passphrase), never as a plain file on the
//! stick (Gemini's review, S-48): a plain file there is readable by anyone
//! who holds the stick. A plain file from before is moved into the vault
//! when it is unlocked, read back, then overwritten and removed by the app
//! (the owner, 2026-12-04: "App wipes it"). While the vault is locked no key
//! is used or stored ([`KeyStore::Locked`]). Only the public half ever leaves
//! the machine, and only when exported. The settings never hold it.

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

/// The name the signing key is kept under in a portable install's vault.
const VAULT_ENTRY: &str = "provenance-signing-key";

/// Where this install keeps the signing key (S-48).
pub enum KeyStore {
    /// A normal install: the PEM file beside the settings.
    File(PathBuf),
    /// A portable install: the stick's credential vault.
    Vault(freally_cloud::Credentials),
    /// A portable install whose vault is not unlocked this session: no key
    /// is used or stored, and the plain file is never read in its place.
    Locked,
}

impl KeyStore {
    /// The signing key, when one is kept and it reads.
    pub fn load(&self) -> Option<SigningKey> {
        match self {
            Self::File(path) => load_signing_key(path),
            Self::Vault(vault) => match vault.load(VAULT_ENTRY) {
                Ok(Some(pem)) => match freally_provenance::signing_key_from_pem(&pem) {
                    Ok(key) => Some(key),
                    Err(e) => {
                        tracing::warn!(error = %e, "the vault's provenance signing key does not read");
                        None
                    }
                },
                Ok(None) => None,
                Err(e) => {
                    tracing::warn!(error = %e, "the credential vault did not read");
                    None
                }
            },
            Self::Locked => None,
        }
    }

    /// Keep `key` as the signing key, replacing any before it.
    pub fn save(&self, key: &SigningKey) -> Result<(), String> {
        match self {
            Self::File(path) => store_key(path, key),
            Self::Vault(vault) => {
                let pem = freally_provenance::signing_key_to_pem(key).map_err(|e| e.to_string())?;
                vault.store(VAULT_ENTRY, &pem).map_err(|e| e.to_string())
            }
            Self::Locked => Err("cloud-error-credentials-locked".to_string()),
        }
    }
}

/// This install's key store. In portable mode a plain key file left from
/// before is moved into the vault first, when it is unlocked.
pub fn key_store(state: &AppState) -> KeyStore {
    let path = key_path(&state.settings_path);
    if freally_settings::portable::portable_root().is_none() {
        return KeyStore::File(path);
    }
    match crate::cloud_commands::credential_store(state) {
        Ok(vault) => {
            if let Err(e) = migrate_into_vault(&path, &vault) {
                tracing::warn!(path = %path.display(), error = %e, "the plain provenance key was not moved into the vault");
            }
            KeyStore::Vault(vault)
        }
        Err(_) => KeyStore::Locked,
    }
}

/// Move a plain key file at `path` into `vault`: store it, read it back,
/// and only then overwrite and remove the file. `Ok(false)` when there is
/// no file; an error, leaving the file where it is, when it does not read
/// as a key or the vault does not take it.
pub fn migrate_into_vault(path: &Path, vault: &freally_cloud::Credentials) -> Result<bool, String> {
    if !path.is_file() {
        return Ok(false);
    }
    let key = read_key_file(path)?;
    let pem = freally_provenance::signing_key_to_pem(&key).map_err(|e| e.to_string())?;
    vault.store(VAULT_ENTRY, &pem).map_err(|e| e.to_string())?;
    let back = vault
        .load(VAULT_ENTRY)
        .map_err(|e| e.to_string())?
        .ok_or("the vault did not keep the key")?;
    let back = freally_provenance::signing_key_from_pem(&back).map_err(|e| e.to_string())?;
    if back.verifying_key() != key.verifying_key() {
        return Err("the vault gave back another key".to_string());
    }
    wipe_file(path).map_err(|e| format!("{}: {e}", path.display()))?;
    tracing::info!(path = %path.display(), "the provenance key moved into the vault; the plain file is wiped");
    Ok(true)
}

/// Overwrite `path` with zeros, flush it, and remove it. On flash storage the
/// old blocks may outlive the overwrite (wear levelling); this is the most a
/// program can do. Only ever a key file, which `read_key_file` caps at 16 KiB.
fn wipe_file(path: &Path) -> std::io::Result<()> {
    use std::io::Write;
    let len = std::fs::metadata(path)?.len().min(KEY_FILE_LIMIT);
    {
        let mut file = std::fs::OpenOptions::new().write(true).open(path)?;
        file.write_all(&vec![0u8; len as usize])?;
        file.sync_all()?;
    }
    std::fs::remove_file(path)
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
    signing_key: Option<SigningKey>,
    src: &Path,
    dst: &Path,
    src_is_dir: bool,
) -> Arc<FreallyProvenanceSink> {
    let (src_root, dst_root) = roots_for(src, dst, src_is_dir);
    let mut config = SinkConfig::new(src_root, dst_root);
    config.signing_key = signing_key;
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

/// The tab's key line: the stored key's fingerprint, or none; `locked` when
/// a portable install's vault must be unlocked first (S-48).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProvenanceKeyDto {
    pub fingerprint: Option<String>,
    pub locked: bool,
}

fn key_dto(store: &KeyStore) -> ProvenanceKeyDto {
    ProvenanceKeyDto {
        fingerprint: store.load().map(|k| fingerprint(&k.verifying_key())),
        locked: matches!(store, KeyStore::Locked),
    }
}

/// The signing key the tab shows: its fingerprint, or none yet.
#[tauri::command]
pub fn provenance_key_status(state: State<'_, AppState>) -> ProvenanceKeyDto {
    key_dto(&key_store(&state))
}

/// Make a new signing key (replacing any before it: the tab asks first).
#[tauri::command]
pub fn provenance_keygen(state: State<'_, AppState>) -> Result<ProvenanceKeyDto, String> {
    let store = key_store(&state);
    store.save(&freally_provenance::generate_signing_key())?;
    Ok(key_dto(&store))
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
    let store = key_store(&state);
    store.save(&key)?;
    Ok(key_dto(&store))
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
    let key = key_store(&state)
        .load()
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

    fn vault(dir: &Path) -> freally_cloud::Credentials {
        freally_cloud::Credentials::EncryptedFile {
            path: dir.join("credentials.age"),
            passphrase: secrecy::SecretString::from("a test passphrase".to_string()),
        }
    }

    /// S-48 (Gemini, 2026-12-01): a portable install kept the signing key as
    /// a plain PEM file on the stick. It moves into the stick's credential
    /// vault, is read back from there, and the plain file is overwritten and
    /// removed (the owner, 2026-12-04: "App wipes it").
    #[test]
    fn a_portable_key_moves_into_the_vault_and_its_plain_file_is_wiped() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(KEY_FILE);
        let key = freally_provenance::generate_signing_key();
        store_key(&path, &key).unwrap();
        let vault = vault(dir.path());
        assert!(migrate_into_vault(&path, &vault).unwrap(), "moved");
        assert!(!path.exists(), "the plain file is gone");
        let store = KeyStore::Vault(vault);
        assert_eq!(
            store
                .load()
                .expect("the key, from the vault")
                .verifying_key(),
            key.verifying_key()
        );
        assert!(
            !migrate_into_vault(&path, &store_vault(&store)).unwrap(),
            "nothing left to move"
        );
    }

    fn store_vault(store: &KeyStore) -> freally_cloud::Credentials {
        match store {
            KeyStore::Vault(freally_cloud::Credentials::EncryptedFile { path, passphrase }) => {
                freally_cloud::Credentials::EncryptedFile {
                    path: path.clone(),
                    passphrase: passphrase.clone(),
                }
            }
            _ => panic!("not a vault"),
        }
    }

    /// S-48: a file that is not a key is never wiped: nothing was moved.
    #[test]
    fn a_plain_file_that_does_not_read_is_left_where_it_is() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(KEY_FILE);
        std::fs::write(&path, "not a key").unwrap();
        assert!(migrate_into_vault(&path, &vault(dir.path())).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "not a key");
    }

    /// S-48: while a portable install's vault is locked, no key is used or
    /// stored: the plain file is never read in its place.
    #[test]
    fn a_locked_vault_neither_gives_nor_takes_a_key() {
        assert!(KeyStore::Locked.load().is_none());
        assert!(
            KeyStore::Locked
                .save(&freally_provenance::generate_signing_key())
                .is_err()
        );
        let dir = tempfile::tempdir().unwrap();
        let file = KeyStore::File(dir.path().join(KEY_FILE));
        let key = freally_provenance::generate_signing_key();
        file.save(&key).unwrap();
        assert_eq!(file.load().unwrap().verifying_key(), key.verifying_key());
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
