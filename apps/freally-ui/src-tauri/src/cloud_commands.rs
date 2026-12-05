//! Phase 32 — IPC surface for the cloud backend matrix.
//!
//! The frontend Settings → Remotes tab calls these commands to
//! enumerate configured backends, create or edit them, delete them,
//! and round-trip a "test connection" request through
//! `freally_cloud::make_target` + a live `stat("/")` call.
//!
//! Secrets (access keys, OAuth tokens, SFTP passwords) are passed to
//! `add_backend` as a single opaque `secret` string and written to
//! the OS keychain via `freally_cloud::Credentials`. They never
//! cross the IPC boundary on reads: the frontend holds
//! name + kind + config only and prompts for the secret on re-edit
//! if the user needs to rotate it.

use std::collections::HashMap;
use std::sync::Mutex;

use freally_cloud::{
    AzureBlobConfig, Backend, BackendConfig, BackendKind, BackendRegistry, Credentials, FtpConfig,
    GcsConfig, LocalFsConfig, OAuthConfig, S3Config, SftpConfig, WebdavConfig, copy_from_target,
    copy_to_target, make_target,
};
use freally_settings::{
    AzureBlobBackendConfig, BackendConfigEntry, BackendKindChoice, FtpBackendConfig,
    GcsBackendConfig, LocalFsBackendConfig, OAuthBackendConfig, S3BackendConfig, SftpBackendConfig,
    WebdavBackendConfig,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};
use tokio::task::AbortHandle;

use crate::ipc_safety::{err_string, validate_ipc_path};
use crate::state::AppState;

/// `<portable-root>/credentials.age` — where a portable install keeps
/// its backend secrets.
fn credential_file_path(root: &std::path::Path) -> std::path::PathBuf {
    root.join("credentials.age")
}

/// The credential store this install should use.
///
/// A normal install uses the OS keychain. A portable install must not:
/// the entry would stay on the host after the stick is unplugged,
/// which is both a leak and a credential the next machine cannot
/// reach. It uses an age-encrypted file instead, which needs the
/// passphrase the user unlocked with this session — hence the
/// `cloud-error-credentials-locked` path when they have not.
/// A backend's secret, read on the blocking pool: a portable install's
/// credential file is opened with scrypt, a key slow by design, and the
/// OS keychain can wait on the system (Gemini's review, O-21).
async fn load_secret(state: &AppState, backend_name: &str) -> Result<Option<String>, String> {
    let store = credential_store(state)?;
    let name = backend_name.to_string();
    crate::ipc_safety::off_main(move || store.load(&name).map_err(|e| e.to_string())).await
}

pub(crate) fn credential_store(state: &AppState) -> Result<Credentials, String> {
    match freally_settings::portable::portable_root() {
        None => Ok(Credentials::Keychain),
        Some(root) => {
            let passphrase = state
                .portable_credential_key()
                .ok_or("cloud-error-credentials-locked")?;
            Ok(Credentials::EncryptedFile {
                path: credential_file_path(root),
                passphrase,
            })
        }
    }
}

/// What the Cloud pane needs to decide between "unlock", "choose a
/// passphrase", and "nothing to do".
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortableCredentialsStatus {
    /// Whether this install keeps credentials in a file at all.
    pub portable: bool,
    /// Whether the passphrase has been supplied in this session.
    pub unlocked: bool,
    /// Whether a credential file already exists. Drives "unlock an
    /// existing file" vs "pick a passphrase for a new one".
    pub initialized: bool,
}

/// `portable_credentials_status()` — see [`PortableCredentialsStatus`].
#[tauri::command]
pub fn portable_credentials_status(state: tauri::State<'_, AppState>) -> PortableCredentialsStatus {
    match freally_settings::portable::portable_root() {
        None => PortableCredentialsStatus {
            portable: false,
            unlocked: false,
            initialized: false,
        },
        Some(root) => PortableCredentialsStatus {
            portable: true,
            unlocked: state.portable_credential_key().is_some(),
            initialized: credential_file_path(root).is_file(),
        },
    }
}

/// `portable_credentials_unlock(passphrase)` — hold the passphrase for
/// the rest of this process.
///
/// When a credential file already exists the passphrase is verified
/// against it first, so a typo surfaces here instead of later as a
/// backend that mysteriously has no secret.
#[tauri::command]
pub fn portable_credentials_unlock(
    passphrase: String,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    if passphrase.is_empty() {
        return Err("cloud-error-credentials-empty-passphrase".to_string());
    }
    let Some(root) = freally_settings::portable::portable_root() else {
        return Err("cloud-error-credentials-not-portable".to_string());
    };
    let passphrase = secrecy::SecretString::from(passphrase);
    let path = credential_file_path(root);
    if path.is_file() {
        let probe = Credentials::EncryptedFile {
            path,
            passphrase: passphrase.clone(),
        };
        // Any legal name works — a successful decrypt is the check;
        // whether that name happens to be present is irrelevant.
        probe.load("probe").map_err(|e| match e {
            freally_cloud::CredentialsError::Undecryptable => {
                "cloud-error-credentials-bad-passphrase".to_string()
            }
            other => other.to_string(),
        })?;
    }
    state.set_portable_credential_key(passphrase);
    // A plain provenance key left on the stick moves into the vault now that
    // it opens (Gemini's review, S-48).
    let _ = crate::provenance_commands::key_store(&state);
    Ok(())
}

/// `portable_credentials_lock()` — forget the passphrase without
/// restarting the app.
#[tauri::command]
pub fn portable_credentials_lock(state: tauri::State<'_, AppState>) {
    state.clear_portable_credential_key();
}

/// Tauri event fired whenever the count of in-flight cloud transfers
/// changes. The frontend listens and disables the pause button while
/// the count is > 0 (cloud transfers can't pause — only cancel).
pub const EVENT_CLOUD_TRANSFERS_CHANGED: &str = "cloud-transfers-changed";

/// Command-error message when a cloud transfer is refused at start
/// because the metered/cellular power rule is active.
pub const CLOUD_METERED_PAUSE_MSG: &str = "cloud transfers are paused on a metered or cellular connection — switch to an unmetered network, or turn off the metered/cellular rule in Settings → Power";

/// Command-error message when an in-flight cloud transfer is aborted
/// (metered/cellular pause, or a manual cancel).
pub const CLOUD_CANCELLED_MSG: &str = "cloud transfer cancelled";

/// Registry of in-flight cloud transfers, held by [`AppState`]. Each
/// running transfer registers its tokio [`AbortHandle`] so the power
/// policy can *cancel* it on a metered/cellular connection — a cloud
/// stream can't pause, only cancel, so cancel is the cloud equivalent
/// of pausing a local job — the UI can offer a cancel button, and the
/// pause button is disabled while any cloud transfer is active.
#[derive(Default)]
pub struct CloudTransfers {
    inner: Mutex<CloudTransfersInner>,
}

#[derive(Default)]
struct CloudTransfersInner {
    next_id: u64,
    active: HashMap<u64, AbortHandle>,
    /// `true` while the metered/cellular rule is pausing network
    /// transfers; the start-gate refuses new cloud transfers.
    paused: bool,
}

impl CloudTransfers {
    /// Register an in-flight transfer's abort handle; returns its id.
    pub fn register(&self, abort: AbortHandle) -> u64 {
        let mut g = self.inner.lock().expect("cloud_transfers lock");
        g.next_id += 1;
        let id = g.next_id;
        g.active.insert(id, abort);
        id
    }

    /// Drop a finished transfer from the registry.
    pub fn deregister(&self, id: u64) {
        if let Ok(mut g) = self.inner.lock() {
            g.active.remove(&id);
        }
    }

    /// Cancel one transfer by id (manual UI cancel). Returns `true`
    /// when a matching active transfer was aborted.
    pub fn cancel(&self, id: u64) -> bool {
        let mut g = self.inner.lock().expect("cloud_transfers lock");
        match g.active.remove(&id) {
            Some(h) => {
                h.abort();
                true
            }
            None => false,
        }
    }

    /// Cancel every active transfer (metered/cellular pause). Returns
    /// the number aborted.
    pub fn cancel_all(&self) -> usize {
        let mut g = self.inner.lock().expect("cloud_transfers lock");
        let n = g.active.len();
        for (_, h) in g.active.drain() {
            h.abort();
        }
        n
    }

    /// Set the start-gate (driven by the power runner): `true` while a
    /// metered/cellular pause rule is active.
    pub fn set_paused(&self, paused: bool) {
        if let Ok(mut g) = self.inner.lock() {
            g.paused = paused;
        }
    }

    /// `true` when new cloud transfers should be refused.
    pub fn is_paused(&self) -> bool {
        self.inner.lock().map(|g| g.paused).unwrap_or(false)
    }

    /// Count of cloud transfers in flight. The UI disables the pause
    /// button while this is > 0.
    pub fn active_count(&self) -> usize {
        self.inner.lock().map(|g| g.active.len()).unwrap_or(0)
    }
}

/// Wire-form for a single backend. Round-trips directly from the
/// Svelte `BackendDto` type; the kind-specific `config` sub-object
/// is one of the 12 variants keyed on `kind`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackendDto {
    pub name: String,
    pub kind: String,
    pub config: BackendConfigDto,
    #[serde(default)]
    pub enabled_in_build: bool,
}

/// Kind-specific config. All variants carry plain strings / u16s —
/// the Svelte wizard validates before submit.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct BackendConfigDto {
    pub root: String,
    pub bucket: String,
    pub region: String,
    pub endpoint: String,
    pub container: String,
    pub account_name: String,
    pub service_account: String,
    pub client_id: String,
    pub host: String,
    pub username: String,
    pub port: u16,
}

/// Test-connection response DTO.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TestConnectionResult {
    pub ok: bool,
    /// Fluent key suffix when !ok. The frontend resolves the full key
    /// via `t()` — `cloud-error-<reason>`.
    pub reason: Option<&'static str>,
    pub detail: Option<String>,
}

// ---------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------

/// List every configured backend from `settings.remotes.backends`.
#[tauri::command]
pub fn list_backends(state: tauri::State<'_, AppState>) -> Vec<BackendDto> {
    let snap = state.settings_snapshot();
    snap.remotes.backends.iter().map(entry_to_dto).collect()
}

/// Carry the pinning fields the wizard does not carry (an SFTP known_hosts
/// file, an FTPS CA bundle, set by hand in settings.toml) from `old` into an
/// edit of it that left them empty (Gemini's review, S-49: an edit wiped
/// them).
fn keep_pins(old: &BackendConfigEntry, new: &mut BackendConfigEntry) {
    if let (Some(old), Some(new)) = (&old.sftp, &mut new.sftp)
        && new.known_hosts_path.is_empty()
    {
        new.known_hosts_path = old.known_hosts_path.clone();
    }
    if let (Some(old), Some(new)) = (&old.ftp, &mut new.ftp)
        && new.ca_bundle_path.is_none()
    {
        new.ca_bundle_path = old.ca_bundle_path.clone();
    }
}

/// Insert a new backend entry. Rejects with a typed error when a
/// backend with the same name already exists. Secret (when `Some`) is
/// written to the OS keychain under `freally-cloud/<name>`.
#[tauri::command]
pub fn add_backend(
    dto: BackendDto,
    secret: Option<String>,
    state: tauri::State<'_, AppState>,
) -> Result<BackendDto, String> {
    validate_local_root(&dto)?;
    let name_trim = dto.name.trim().to_owned();
    if name_trim.is_empty() {
        return Err("backend name is required".into());
    }
    // Reject `Some("")` at the IPC boundary. The caller is expected to
    // pass `None` when the user has not supplied a secret; an explicit
    // empty string is almost certainly a wizard bug (uninitialised
    // form field) and would otherwise either get written to the
    // keychain as a zero-length value (some OSes accept it) or be
    // silently skipped further down (`if !s.is_empty()`), neither of
    // which is what the user asked for.
    if let Some(ref s) = secret
        && s.is_empty()
    {
        return Err("err-empty-secret".into());
    }

    let entry = dto_to_entry(&dto).ok_or_else(|| "invalid backend config".to_string())?;
    let backend = entry_to_cloud_backend(&entry).map_err(|e| e.to_string())?;

    // The name must be free before anything is written: storing the secret
    // first would overwrite another backend's under the same name.
    {
        let guard = state.settings.read().map_err(|e| e.to_string())?;
        if guard.remotes.backends.iter().any(|b| b.name == entry.name) {
            return Err(format!("backend `{}` already exists", entry.name));
        }
    }
    // The secret first (Gemini's review, S-49): settings were saved before
    // it, so a refused or locked credential store left a backend in
    // settings with no secret, and the two out of step.
    if let Some(s) = secret.as_deref()
        && !s.is_empty()
    {
        credential_store(&state)?
            .store(&backend.name, s)
            .map_err(|e| e.to_string())?;
    }

    // Mutate persisted settings.
    let mut guard = state.settings.write().map_err(|e| e.to_string())?;
    if guard.remotes.backends.iter().any(|b| b.name == entry.name) {
        return Err(format!("backend `{}` already exists", entry.name));
    }
    guard.remotes.backends.push(entry.clone());
    let snapshot = guard.clone();
    let path = state.settings_path.as_ref().clone();
    drop(guard);
    if !path.as_os_str().is_empty() {
        snapshot.save_to(&path).map_err(|e| e.to_string())?;
    }

    state.cloud_backends.upsert(backend);
    Ok(entry_to_dto(&entry))
}

/// Replace (or insert) a backend by name. The keychain entry is
/// updated only when `secret` is `Some`; passing `None` leaves the
/// existing keychain value alone so the UI can edit config without
/// forcing re-entry of the secret.
#[tauri::command]
pub fn update_backend(
    dto: BackendDto,
    secret: Option<String>,
    state: tauri::State<'_, AppState>,
) -> Result<BackendDto, String> {
    validate_local_root(&dto)?;
    // Mirror `add_backend`: `Some("")` is a wizard bug, never the
    // user's intent. `None` (don't rotate the keychain entry) is
    // still the legitimate "edit config without changing the secret"
    // path the doc-comment above describes.
    if let Some(ref s) = secret
        && s.is_empty()
    {
        return Err("err-empty-secret".into());
    }

    let mut entry = dto_to_entry(&dto).ok_or_else(|| "invalid backend config".to_string())?;

    // The secret first, so settings never get ahead of it (S-49).
    if let Some(s) = secret.as_deref()
        && !s.is_empty()
    {
        credential_store(&state)?
            .store(&entry.name, s)
            .map_err(|e| e.to_string())?;
    }

    let mut guard = state.settings.write().map_err(|e| e.to_string())?;
    if let Some(slot) = guard
        .remotes
        .backends
        .iter_mut()
        .find(|b| b.name == entry.name)
    {
        // The pins the form does not carry stay as they were (S-49).
        keep_pins(slot, &mut entry);
        *slot = entry.clone();
    } else {
        guard.remotes.backends.push(entry.clone());
    }
    let snapshot = guard.clone();
    let path = state.settings_path.as_ref().clone();
    drop(guard);
    if !path.as_os_str().is_empty() {
        snapshot.save_to(&path).map_err(|e| e.to_string())?;
    }

    // Built from the entry as kept, pins included.
    let backend = entry_to_cloud_backend(&entry).map_err(|e| e.to_string())?;
    state.cloud_backends.upsert(backend);
    Ok(entry_to_dto(&entry))
}

/// Remove a backend by name. Drops the keychain secret + persists
/// settings + removes the registry entry. Idempotent on the keychain
/// side: a missing entry is silently skipped.
#[tauri::command]
pub fn remove_backend(name: String, state: tauri::State<'_, AppState>) -> Result<(), String> {
    let mut guard = state.settings.write().map_err(|e| e.to_string())?;
    let before = guard.remotes.backends.len();
    guard.remotes.backends.retain(|b| b.name != name);
    if guard.remotes.backends.len() == before {
        return Err(format!("backend `{name}` not found"));
    }
    if guard.remotes.default_backend == name {
        guard.remotes.default_backend.clear();
    }
    let snapshot = guard.clone();
    let path = state.settings_path.as_ref().clone();
    drop(guard);
    if !path.as_os_str().is_empty() {
        snapshot.save_to(&path).map_err(|e| e.to_string())?;
    }

    credential_store(&state)?
        .delete(&name)
        .map_err(|e| e.to_string())?;
    let _ = state.cloud_backends.remove(&name);
    Ok(())
}

/// Test a configured backend by building an
/// [`freally_cloud::CopyTarget`] + issuing a `stat("/")`.
/// Returns a DTO the frontend renders as "Connection successful" /
/// "Connection failed — `<reason>`". The outer `Result` is always
/// `Ok` — failures are reported in-band via `TestConnectionResult`
/// so the UI can render a localized reason. Tauri's async-command
/// harness requires a `Result` return when `tauri::State<'_, _>` is
/// an argument.
#[tauri::command]
pub async fn test_backend_connection(
    name: String,
    state: tauri::State<'_, AppState>,
) -> Result<TestConnectionResult, String> {
    let entry = {
        let snap = state.settings_snapshot();
        match snap.remotes.backends.iter().find(|b| b.name == name) {
            Some(e) => e.clone(),
            None => {
                return Ok(TestConnectionResult {
                    ok: false,
                    reason: Some("not-found"),
                    detail: Some(format!("backend `{name}` is not configured")),
                });
            }
        }
    };

    let backend = match entry_to_cloud_backend(&entry) {
        Ok(b) => b,
        Err(e) => {
            return Ok(TestConnectionResult {
                ok: false,
                reason: Some("invalid-config"),
                detail: Some(e.to_string()),
            });
        }
    };

    let secret = match load_secret(&state, &backend.name).await {
        Ok(s) => s,
        Err(e) => {
            return Ok(TestConnectionResult {
                ok: false,
                reason: Some("keychain"),
                detail: Some(e.to_string()),
            });
        }
    };

    // `make_target`, not `make_operator`: SFTP has no OpenDAL driver
    // in this build (`services-sftp` pulls the GPL `openssh` crate and
    // does not build on Windows), so `make_operator` returns
    // `BackendNotEnabled` for it. `make_target` routes SFTP to the
    // in-tree `SftpTarget`. Every SFTP remote failed its connection
    // test — and both transfer directions below — until this changed.
    let target = match make_target(&backend, secret.as_deref()) {
        Ok(t) => t,
        Err(e) => {
            return Ok(TestConnectionResult {
                ok: false,
                reason: Some(e.fluent_key().trim_start_matches("cloud-error-")),
                detail: Some(e.to_string()),
            });
        }
    };

    // Bound the network probe at 15 s. A misconfigured / hostile
    // SFTP/FTP/WebDAV endpoint can hold the future open indefinitely;
    // without this timeout the Tauri command pins a runtime worker
    // and any concurrent settings IPC blocks behind the read lock the
    // wizard re-takes on every keystroke.
    // `CopyTarget::stat` already folds "absent" into `Ok(None)`, so both
    // `Ok` shapes mean the endpoint answered. That matters for flat S3
    // buckets, where `stat("/")` legitimately reports NotFound for the
    // root prefix even though the bucket exists.
    match tokio::time::timeout(std::time::Duration::from_secs(15), target.stat("/")).await {
        Ok(Ok(_)) => Ok(TestConnectionResult {
            ok: true,
            reason: None,
            detail: None,
        }),
        Ok(Err(e)) => Ok(TestConnectionResult {
            ok: false,
            reason: Some(e.fluent_key().trim_start_matches("cloud-error-")),
            detail: Some(e.to_string()),
        }),
        Err(_elapsed) => Ok(TestConnectionResult {
            ok: false,
            reason: Some("network"),
            detail: Some("test connection timed out after 15s".to_string()),
        }),
    }
}

/// Reject a remote object key that would escape the backend root.
///
/// `dst_key` / `src_key` arrive over IPC and reach the backend
/// verbatim. Object stores treat the key as an opaque name, but the
/// LocalFs and SFTP targets resolve it against a filesystem root,
/// where a `..` segment, a backslash (a separator on Windows), or a
/// drive prefix walks straight out of it. This is the key-typed
/// sibling of [`validate_ipc_path`], which guards the *local* side
/// of the same two commands.
/// A local-folder backend's root is a local path like any other: through
/// the IPC guard (Gemini's review, S-49).
fn validate_local_root(dto: &BackendDto) -> Result<(), String> {
    if wire_to_kind_choice(&dto.kind) == Some(BackendKindChoice::LocalFs) {
        validate_ipc_path(&dto.config.root).map_err(err_string)?;
    }
    Ok(())
}

fn validate_object_key(key: &str) -> Result<(), crate::ipc_safety::IpcError> {
    use crate::ipc_safety::IpcError;
    if key.trim().is_empty() {
        return Err(IpcError::EmptyPath);
    }
    // Any control character, not only NUL: a line break or escape in a
    // key reaches logs, listings and remote names (Gemini's review, S-49).
    if key.contains('\\') || key.chars().any(char::is_control) {
        return Err(IpcError::PathEscape);
    }
    if key.contains('\u{FFFD}') {
        return Err(IpcError::InvalidEncoding);
    }
    // Only a *drive prefix* is rejected, not `:` in general — object
    // keys legitimately carry timestamps (`logs/2026-08-19T12:00:00Z`).
    if key.as_bytes().get(1) == Some(&b':') {
        return Err(IpcError::PathEscape);
    }
    if key.split('/').any(|seg| seg == "..") {
        return Err(IpcError::PathEscape);
    }
    Ok(())
}

/// Phase 32c — transfer a single local file to a configured backend.
/// The backend is identified by its registry `name`; the secret
/// (when required) is pulled from the keychain just as
/// `test_backend_connection` does.
#[tauri::command]
pub async fn copy_local_to_backend(
    backend_name: String,
    src_path: String,
    dst_key: String,
    app: AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<u64, String> {
    // Phase 17e — gate src_path through the same lexical + encoding
    // bar every other path-typed Tauri command uses. Without this an
    // attacker-controlled IPC payload could exfiltrate files via
    // `..` traversal (the LocalFs path the engine ultimately opens).
    let src = validate_ipc_path(&src_path).map_err(err_string)?;
    validate_object_key(&dst_key).map_err(err_string)?;
    // Phase 31b — a cloud upload is always network-bound, so refuse to
    // start one while the metered/cellular power rule is active (it
    // would burn metered/cellular data).
    if state.cloud_transfers.is_paused() {
        return Err(CLOUD_METERED_PAUSE_MSG.to_string());
    }
    let backend = state
        .cloud_backends
        .get(&backend_name)
        .ok_or_else(|| format!("backend `{backend_name}` is not registered"))?;
    let secret = load_secret(&state, &backend.name).await?;
    let target = make_target(&backend, secret.as_deref()).map_err(|e| e.to_string())?;
    run_cloud_transfer(&app, state.inner(), async move {
        copy_to_target(&src, &target, &dst_key).await
    })
    .await
}

/// Phase 32c — pull a remote object onto the local filesystem. The
/// mirror of `copy_local_to_backend`.
#[tauri::command]
pub async fn copy_backend_to_local(
    backend_name: String,
    src_key: String,
    dst_path: String,
    app: AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<u64, String> {
    // Phase 17e — same gate the local→cloud direction uses: a forged
    // IPC payload with `..` segments would otherwise let the download
    // land outside the user's chosen destination.
    let dst = validate_ipc_path(&dst_path).map_err(err_string)?;
    validate_object_key(&src_key).map_err(err_string)?;
    // Phase 31b — a cloud download consumes the connection too; refuse
    // to start one while the metered/cellular power rule is active.
    if state.cloud_transfers.is_paused() {
        return Err(CLOUD_METERED_PAUSE_MSG.to_string());
    }
    let backend = state
        .cloud_backends
        .get(&backend_name)
        .ok_or_else(|| format!("backend `{backend_name}` is not registered"))?;
    let secret = load_secret(&state, &backend.name).await?;
    let target = make_target(&backend, secret.as_deref()).map_err(|e| e.to_string())?;
    run_cloud_transfer(&app, state.inner(), async move {
        copy_from_target(&target, &src_key, &dst).await
    })
    .await
}

/// Run a cloud transfer future as an abortable tokio task, tracked in
/// the [`CloudTransfers`] registry so the power policy (metered/cellular)
/// or a manual UI cancel can abort it mid-flight. Emits the active-count
/// event on start + finish so the front-end can disable the pause button
/// while a cloud transfer is running.
async fn run_cloud_transfer<F>(app: &AppHandle, state: &AppState, fut: F) -> Result<u64, String>
where
    F: std::future::Future<Output = Result<u64, freally_cloud::BackendError>> + Send + 'static,
{
    let handle = tokio::spawn(fut);
    let id = state.cloud_transfers.register(handle.abort_handle());
    let _ = app.emit(
        EVENT_CLOUD_TRANSFERS_CHANGED,
        state.cloud_transfers.active_count(),
    );
    let outcome = handle.await;
    state.cloud_transfers.deregister(id);
    let _ = app.emit(
        EVENT_CLOUD_TRANSFERS_CHANGED,
        state.cloud_transfers.active_count(),
    );
    match outcome {
        Ok(Ok(bytes)) => Ok(bytes),
        Ok(Err(e)) => Err(e.to_string()),
        // Aborted by the power policy (metered/cellular) or a manual cancel.
        Err(join) if join.is_cancelled() => Err(CLOUD_CANCELLED_MSG.to_string()),
        Err(join) => Err(format!("cloud transfer task failed: {join}")),
    }
}

/// Cancel every cloud transfer in flight (the Remotes pane's Cancel).
/// The window never learns a transfer's registry id (a transfer answers
/// only when it ends), so the cancel is for all of them. Returns how many
/// were aborted.
#[tauri::command]
pub fn cancel_cloud_transfers(state: tauri::State<'_, AppState>) -> usize {
    state.cloud_transfers.cancel_all()
}

/// Number of cloud transfers currently in flight. The front-end reads
/// this (and listens for `cloud-transfers-changed`) to disable the
/// pause button while a cloud transfer is active.
#[tauri::command]
pub fn active_cloud_transfer_count(state: tauri::State<'_, AppState>) -> usize {
    state.cloud_transfers.active_count()
}

/// Seed the in-memory registry from persisted settings. Called by
/// `lib.rs::run` after `AppState` is constructed so the runner's
/// first `test_backend_connection` doesn't have to round-trip
/// through the TOML store.
pub fn hydrate_registry_from_settings(
    registry: &BackendRegistry,
    settings: &freally_settings::Settings,
) {
    for entry in &settings.remotes.backends {
        if let Ok(b) = entry_to_cloud_backend(entry) {
            registry.upsert(b);
        }
    }
}

// ---------------------------------------------------------------------
// DTO / entry / Backend mappers
// ---------------------------------------------------------------------

fn entry_to_dto(entry: &BackendConfigEntry) -> BackendDto {
    let mut cfg = BackendConfigDto::default();
    match entry.kind {
        BackendKindChoice::LocalFs => {
            if let Some(c) = &entry.local_fs {
                cfg.root = c.root.clone();
            }
        }
        BackendKindChoice::S3 => fill_s3(&mut cfg, entry.s3.as_ref()),
        BackendKindChoice::R2 => fill_s3(&mut cfg, entry.r2.as_ref()),
        BackendKindChoice::B2 => fill_s3(&mut cfg, entry.b2.as_ref()),
        BackendKindChoice::AzureBlob => {
            if let Some(c) = &entry.azure_blob {
                cfg.container = c.container.clone();
                cfg.account_name = c.account_name.clone();
                cfg.endpoint = c.endpoint.clone();
                cfg.root = c.root.clone();
            }
        }
        BackendKindChoice::Gcs => {
            if let Some(c) = &entry.gcs {
                cfg.bucket = c.bucket.clone();
                cfg.service_account = c.service_account.clone();
                cfg.root = c.root.clone();
            }
        }
        BackendKindChoice::Onedrive => fill_oauth(&mut cfg, entry.onedrive.as_ref()),
        BackendKindChoice::GoogleDrive => fill_oauth(&mut cfg, entry.google_drive.as_ref()),
        BackendKindChoice::Dropbox => fill_oauth(&mut cfg, entry.dropbox.as_ref()),
        BackendKindChoice::Webdav => {
            if let Some(c) = &entry.webdav {
                cfg.endpoint = c.endpoint.clone();
                cfg.username = c.username.clone();
                cfg.root = c.root.clone();
            }
        }
        BackendKindChoice::Sftp => {
            if let Some(c) = &entry.sftp {
                cfg.host = c.host.clone();
                cfg.port = c.port;
                cfg.username = c.username.clone();
                cfg.root = c.root.clone();
            }
        }
        BackendKindChoice::Ftp => {
            if let Some(c) = &entry.ftp {
                cfg.host = c.host.clone();
                cfg.port = c.port;
                cfg.username = c.username.clone();
                cfg.root = c.root.clone();
            }
        }
    }
    let kind_wire = entry.kind.as_str().to_owned();
    let enabled_in_build = kind_to_cloud_kind(entry.kind).is_enabled();
    BackendDto {
        name: entry.name.clone(),
        kind: kind_wire,
        config: cfg,
        enabled_in_build,
    }
}

fn fill_s3(dto: &mut BackendConfigDto, src: Option<&S3BackendConfig>) {
    if let Some(c) = src {
        dto.bucket = c.bucket.clone();
        dto.region = c.region.clone();
        dto.endpoint = c.endpoint.clone();
        dto.root = c.root.clone();
    }
}

fn fill_oauth(dto: &mut BackendConfigDto, src: Option<&OAuthBackendConfig>) {
    if let Some(c) = src {
        dto.client_id = c.client_id.clone();
        dto.root = c.root.clone();
    }
}

pub(crate) fn dto_to_entry(dto: &BackendDto) -> Option<BackendConfigEntry> {
    let kind = wire_to_kind_choice(&dto.kind)?;
    let mut entry = BackendConfigEntry {
        name: dto.name.trim().to_owned(),
        kind,
        ..Default::default()
    };
    let c = &dto.config;
    match kind {
        BackendKindChoice::LocalFs => {
            entry.local_fs = Some(LocalFsBackendConfig {
                root: c.root.clone(),
            });
        }
        BackendKindChoice::S3 => entry.s3 = Some(s3_from_dto(c)),
        BackendKindChoice::R2 => entry.r2 = Some(s3_from_dto(c)),
        BackendKindChoice::B2 => entry.b2 = Some(s3_from_dto(c)),
        BackendKindChoice::AzureBlob => {
            entry.azure_blob = Some(AzureBlobBackendConfig {
                container: c.container.clone(),
                account_name: c.account_name.clone(),
                endpoint: c.endpoint.clone(),
                root: c.root.clone(),
            });
        }
        BackendKindChoice::Gcs => {
            entry.gcs = Some(GcsBackendConfig {
                bucket: c.bucket.clone(),
                service_account: c.service_account.clone(),
                root: c.root.clone(),
            });
        }
        BackendKindChoice::Onedrive => {
            entry.onedrive = Some(OAuthBackendConfig {
                client_id: c.client_id.clone(),
                root: c.root.clone(),
            });
        }
        BackendKindChoice::GoogleDrive => {
            entry.google_drive = Some(OAuthBackendConfig {
                client_id: c.client_id.clone(),
                root: c.root.clone(),
            });
        }
        BackendKindChoice::Dropbox => {
            entry.dropbox = Some(OAuthBackendConfig {
                client_id: c.client_id.clone(),
                root: c.root.clone(),
            });
        }
        BackendKindChoice::Webdav => {
            entry.webdav = Some(WebdavBackendConfig {
                endpoint: c.endpoint.clone(),
                username: c.username.clone(),
                root: c.root.clone(),
            });
        }
        BackendKindChoice::Sftp => {
            entry.sftp = Some(SftpBackendConfig {
                host: c.host.clone(),
                port: if c.port == 0 { 22 } else { c.port },
                username: c.username.clone(),
                root: c.root.clone(),
                // Empty here defers to `default_known_hosts_path`
                // at engine-bind time. A future Settings panel can
                // surface this directly via the DTO.
                known_hosts_path: String::new(),
            });
        }
        BackendKindChoice::Ftp => {
            entry.ftp = Some(FtpBackendConfig {
                host: c.host.clone(),
                port: if c.port == 0 { 21 } else { c.port },
                username: c.username.clone(),
                root: c.root.clone(),
                // The wizard DTO does not yet surface
                // `ca_bundle_path`; persisted entries that the
                // user hand-edits in TOML round-trip via the
                // settings layer. A future Settings panel can
                // wire this through the DTO.
                ca_bundle_path: None,
            });
        }
    }
    Some(entry)
}

fn s3_from_dto(c: &BackendConfigDto) -> S3BackendConfig {
    S3BackendConfig {
        bucket: c.bucket.clone(),
        region: c.region.clone(),
        endpoint: c.endpoint.clone(),
        root: c.root.clone(),
    }
}

fn kind_to_cloud_kind(k: BackendKindChoice) -> BackendKind {
    match k {
        BackendKindChoice::S3 => BackendKind::S3,
        BackendKindChoice::R2 => BackendKind::R2,
        BackendKindChoice::B2 => BackendKind::B2,
        BackendKindChoice::AzureBlob => BackendKind::AzureBlob,
        BackendKindChoice::Gcs => BackendKind::Gcs,
        BackendKindChoice::Onedrive => BackendKind::Onedrive,
        BackendKindChoice::GoogleDrive => BackendKind::GoogleDrive,
        BackendKindChoice::Dropbox => BackendKind::Dropbox,
        BackendKindChoice::Webdav => BackendKind::Webdav,
        BackendKindChoice::Sftp => BackendKind::Sftp,
        BackendKindChoice::Ftp => BackendKind::Ftp,
        BackendKindChoice::LocalFs => BackendKind::LocalFs,
    }
}

fn wire_to_kind_choice(wire: &str) -> Option<BackendKindChoice> {
    Some(match wire {
        "s3" => BackendKindChoice::S3,
        "r2" => BackendKindChoice::R2,
        "b2" => BackendKindChoice::B2,
        "azure-blob" => BackendKindChoice::AzureBlob,
        "gcs" => BackendKindChoice::Gcs,
        "onedrive" => BackendKindChoice::Onedrive,
        "google-drive" => BackendKindChoice::GoogleDrive,
        "dropbox" => BackendKindChoice::Dropbox,
        "webdav" => BackendKindChoice::Webdav,
        "sftp" => BackendKindChoice::Sftp,
        "ftp" => BackendKindChoice::Ftp,
        "local-fs" => BackendKindChoice::LocalFs,
        _ => return None,
    })
}

/// Resolve the user's default OpenSSH-format `known_hosts` path
/// (`~/.ssh/known_hosts`). Used as the SFTP fallback when the user
/// hasn't explicitly configured one — eliminates the silent TOFU
/// that the previous shape exhibited (empty string → verifier
/// returns `Ok(true)` for any presented host key).
fn default_known_hosts_path() -> String {
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_default();
    if home.is_empty() {
        return String::new();
    }
    let mut p = std::path::PathBuf::from(home);
    p.push(".ssh");
    p.push("known_hosts");
    p.to_string_lossy().into_owned()
}

pub(crate) fn entry_to_cloud_backend(
    entry: &BackendConfigEntry,
) -> Result<Backend, freally_cloud::BackendError> {
    let kind = kind_to_cloud_kind(entry.kind);
    let config = match entry.kind {
        BackendKindChoice::LocalFs => BackendConfig::LocalFs(LocalFsConfig {
            root: entry
                .local_fs
                .as_ref()
                .map(|c| c.root.clone())
                .unwrap_or_default(),
        }),
        BackendKindChoice::S3 => BackendConfig::S3(s3_to_cloud(entry.s3.as_ref())),
        BackendKindChoice::R2 => BackendConfig::R2(s3_to_cloud(entry.r2.as_ref())),
        BackendKindChoice::B2 => BackendConfig::B2(s3_to_cloud(entry.b2.as_ref())),
        BackendKindChoice::AzureBlob => {
            let c = entry.azure_blob.clone().unwrap_or_default();
            BackendConfig::AzureBlob(AzureBlobConfig {
                container: c.container,
                account_name: c.account_name,
                endpoint: c.endpoint,
                root: c.root,
            })
        }
        BackendKindChoice::Gcs => {
            let c = entry.gcs.clone().unwrap_or_default();
            BackendConfig::Gcs(GcsConfig {
                bucket: c.bucket,
                service_account: c.service_account,
                root: c.root,
            })
        }
        BackendKindChoice::Onedrive => {
            BackendConfig::Onedrive(oauth_to_cloud(entry.onedrive.as_ref()))
        }
        BackendKindChoice::GoogleDrive => {
            BackendConfig::GoogleDrive(oauth_to_cloud(entry.google_drive.as_ref()))
        }
        BackendKindChoice::Dropbox => {
            BackendConfig::Dropbox(oauth_to_cloud(entry.dropbox.as_ref()))
        }
        BackendKindChoice::Webdav => {
            let c = entry.webdav.clone().unwrap_or_default();
            BackendConfig::Webdav(WebdavConfig {
                endpoint: c.endpoint,
                username: c.username,
                root: c.root,
            })
        }
        BackendKindChoice::Sftp => {
            let c = entry.sftp.clone().unwrap_or_default();
            // Default to the user's `~/.ssh/known_hosts` when the
            // settings entry doesn't supply one. Without a
            // populated `known_hosts_path` the SFTP target's host-
            // key verifier returns `Ok(true)` for any presented
            // key (silent TOFU), which under an active MITM hands
            // the user's password to the attacker.
            let known_hosts_path = if c.known_hosts_path.is_empty() {
                default_known_hosts_path()
            } else {
                c.known_hosts_path.clone()
            };
            BackendConfig::Sftp(SftpConfig {
                host: c.host,
                port: c.port,
                username: c.username,
                root: c.root,
                known_hosts_path,
            })
        }
        BackendKindChoice::Ftp => {
            let c = entry.ftp.clone().unwrap_or_default();
            BackendConfig::Ftp(FtpConfig {
                host: c.host,
                port: c.port,
                username: c.username,
                root: c.root,
                ca_bundle_path: c.ca_bundle_path,
            })
        }
    };
    let _ = kind;
    Ok(Backend {
        name: entry.name.clone(),
        kind: kind_to_cloud_kind(entry.kind),
        config,
    })
}

fn s3_to_cloud(c: Option<&S3BackendConfig>) -> S3Config {
    let c = c.cloned().unwrap_or_default();
    S3Config {
        bucket: c.bucket,
        region: c.region,
        endpoint: c.endpoint,
        root: c.root,
    }
}

fn oauth_to_cloud(c: Option<&OAuthBackendConfig>) -> OAuthConfig {
    let c = c.cloned().unwrap_or_default();
    OAuthConfig {
        client_id: c.client_id,
        root: c.root,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// S-49 (Gemini, 2026-12-01): the wizard carries no pinning fields, so
    /// editing a backend wiped the SFTP known_hosts file and the FTPS CA
    /// bundle set by hand in settings.toml. An edit keeps them.
    #[test]
    fn an_edit_keeps_the_pins_it_does_not_carry() {
        let old = BackendConfigEntry {
            sftp: Some(SftpBackendConfig {
                host: "h".into(),
                port: 22,
                username: "u".into(),
                root: "/".into(),
                known_hosts_path: "C:/keys/known_hosts".into(),
            }),
            ftp: Some(FtpBackendConfig {
                host: "h".into(),
                port: 21,
                username: "u".into(),
                root: "/".into(),
                ca_bundle_path: Some("C:/keys/ca.pem".into()),
            }),
            ..BackendConfigEntry::default()
        };
        let mut edited = old.clone();
        edited.sftp.as_mut().unwrap().known_hosts_path = String::new();
        edited.ftp.as_mut().unwrap().ca_bundle_path = None;
        edited.sftp.as_mut().unwrap().host = "new-host".into();
        keep_pins(&old, &mut edited);
        assert_eq!(
            edited.sftp.as_ref().unwrap().known_hosts_path,
            "C:/keys/known_hosts"
        );
        assert_eq!(
            edited.ftp.as_ref().unwrap().ca_bundle_path.as_deref(),
            Some(std::path::Path::new("C:/keys/ca.pem"))
        );
        assert_eq!(
            edited.sftp.as_ref().unwrap().host,
            "new-host",
            "the edit itself stands"
        );
    }

    /// S-49 (Gemini, 2026-12-01): only NUL was refused; a line break or
    /// an escape in a key reached logs, listings and remote names.
    #[test]
    fn an_object_key_with_a_control_character_is_refused() {
        assert!(validate_object_key("logs/a\nb.txt").is_err());
        assert!(validate_object_key("logs/\u{1b}[31mred.txt").is_err());
        assert!(validate_object_key("logs/2026-08-19T12:00:00Z").is_ok());
    }

    /// S-49: a local-folder backend's root skipped the IPC path guard.
    #[test]
    fn a_local_folder_root_goes_through_the_path_guard() {
        let dto = |root: &str| BackendDto {
            name: "local".into(),
            kind: "local-fs".into(),
            config: BackendConfigDto {
                root: root.into(),
                ..Default::default()
            },
            enabled_in_build: true,
        };
        // A traversal as this OS spells one: on Linux and macOS `\` is no
        // separator, so `C:\backups\..\Windows` is a single (odd) name there,
        // not a way out (found 2026-12-05 on the hosted Linux run).
        let (escape, plain) = if cfg!(windows) {
            (r"C:\backups\..\Windows", r"C:\backups")
        } else {
            ("/backups/../etc", "/backups")
        };
        assert!(validate_local_root(&dto(escape)).is_err());
        assert!(validate_local_root(&dto(plain)).is_ok());
    }

    #[test]
    fn object_key_guard_accepts_ordinary_keys() {
        for k in [
            "file.bin",
            "nested/dir/file.bin",
            "logs/2026-08-19T12:00:00Z.json",
            "has spaces and (parens).txt",
            "unicode/é—日本語.bin",
            "..leading-dots-are-fine.txt",
            "dir/..hidden/f",
        ] {
            assert!(validate_object_key(k).is_ok(), "should accept {k:?}");
        }
    }

    #[test]
    fn object_key_guard_rejects_escapes() {
        for k in [
            "",
            "   ",
            "../secrets",
            "a/../../etc/passwd",
            "dir/..",
            "..",
            "windows\\path\\file",
            "C:/Windows/System32/config",
            "d:relative",
            "nul\0byte",
        ] {
            assert!(validate_object_key(k).is_err(), "should reject {k:?}");
        }
    }

    #[tokio::test]
    async fn cloud_transfers_track_and_cancel() {
        let reg = CloudTransfers::default();
        assert_eq!(reg.active_count(), 0);
        assert!(!reg.is_paused());

        // A never-ending task stands in for an in-flight cloud transfer.
        let handle = tokio::spawn(std::future::pending::<()>());
        let id = reg.register(handle.abort_handle());
        assert_eq!(reg.active_count(), 1);

        // Cancel by id aborts the task and clears the registry entry.
        assert!(reg.cancel(id));
        assert_eq!(reg.active_count(), 0);
        assert!(handle.await.unwrap_err().is_cancelled());
        // Cancelling an unknown id is a no-op.
        assert!(!reg.cancel(id));
    }

    #[tokio::test]
    async fn cancel_all_aborts_every_active_transfer() {
        let reg = CloudTransfers::default();
        let h1 = tokio::spawn(std::future::pending::<()>());
        let h2 = tokio::spawn(std::future::pending::<()>());
        reg.register(h1.abort_handle());
        reg.register(h2.abort_handle());
        assert_eq!(reg.active_count(), 2);
        assert_eq!(reg.cancel_all(), 2);
        assert_eq!(reg.active_count(), 0);
        assert!(h1.await.unwrap_err().is_cancelled());
        assert!(h2.await.unwrap_err().is_cancelled());
    }

    #[test]
    fn metered_pause_gate_round_trips() {
        let reg = CloudTransfers::default();
        assert!(!reg.is_paused());
        reg.set_paused(true);
        assert!(reg.is_paused());
        reg.set_paused(false);
        assert!(!reg.is_paused());
    }

    #[test]
    fn dto_round_trip_preserves_s3_fields() {
        let dto = BackendDto {
            name: "prod".into(),
            kind: "s3".into(),
            config: BackendConfigDto {
                bucket: "my-bucket".into(),
                region: "us-west-2".into(),
                endpoint: "https://example.com".into(),
                root: "archive/".into(),
                ..Default::default()
            },
            enabled_in_build: true,
        };
        let entry = dto_to_entry(&dto).expect("entry");
        assert_eq!(entry.kind, BackendKindChoice::S3);
        let s3 = entry.s3.as_ref().expect("s3 slot");
        assert_eq!(s3.bucket, "my-bucket");
        assert_eq!(s3.region, "us-west-2");
        let back = entry_to_dto(&entry);
        assert_eq!(back.name, dto.name);
        assert_eq!(back.kind, dto.kind);
        assert_eq!(back.config.bucket, dto.config.bucket);
        assert_eq!(back.config.region, dto.config.region);
    }

    #[test]
    fn wire_strings_align_with_settings_choice() {
        for k in &[
            BackendKindChoice::S3,
            BackendKindChoice::R2,
            BackendKindChoice::B2,
            BackendKindChoice::AzureBlob,
            BackendKindChoice::Gcs,
            BackendKindChoice::Onedrive,
            BackendKindChoice::GoogleDrive,
            BackendKindChoice::Dropbox,
            BackendKindChoice::Webdav,
            BackendKindChoice::Sftp,
            BackendKindChoice::Ftp,
            BackendKindChoice::LocalFs,
        ] {
            let parsed = wire_to_kind_choice(k.as_str()).expect("wire parse");
            assert_eq!(parsed, *k);
        }
    }

    #[test]
    fn sftp_port_fallback_honors_default() {
        let dto = BackendDto {
            name: "sftp-default".into(),
            kind: "sftp".into(),
            config: BackendConfigDto {
                host: "example.com".into(),
                username: "user".into(),
                port: 0,
                ..Default::default()
            },
            enabled_in_build: false,
        };
        let entry = dto_to_entry(&dto).unwrap();
        assert_eq!(entry.sftp.as_ref().unwrap().port, 22);
    }

    #[test]
    fn hydrate_registry_skips_invalid_rows() {
        let registry = BackendRegistry::new();
        let mut settings = freally_settings::Settings::default();
        settings.remotes.backends.push(BackendConfigEntry {
            name: "good".into(),
            kind: BackendKindChoice::LocalFs,
            local_fs: Some(LocalFsBackendConfig {
                root: "/tmp".into(),
            }),
            ..Default::default()
        });
        // Unknown kinds are already rejected at parse time — simulate
        // a row that had its kind-specific config stripped.
        settings.remotes.backends.push(BackendConfigEntry {
            name: "empty".into(),
            kind: BackendKindChoice::S3,
            ..Default::default()
        });
        hydrate_registry_from_settings(&registry, &settings);
        assert_eq!(
            registry.len(),
            2,
            "both entries registered (validation happens at operator-build)"
        );
        assert!(registry.get("good").is_some());
        assert!(registry.get("empty").is_some());
    }
}
