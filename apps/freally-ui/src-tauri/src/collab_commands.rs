//! Phase 51 — end-to-end encrypted collaboration IPC.
//!
//! Exposes [`freally_collab`]'s roster, envelope crypto, signed
//! revocation, and SAS verification to the frontend.
//!
//! # Where the roster and admin key live
//!
//! The roster is public metadata (labels + X25519 public keys) and
//! lives beside `settings.toml` as `collab-roster.json`. The **admin
//! signing seed** is a secret — anyone holding it can forge a
//! revocation — so it goes through the same credential store cloud
//! backends use: an age-encrypted file on a portable drive (FFM-M21),
//! the OS keychain otherwise. It is never written to the roster file.
//!
//! # What this does not do
//!
//! Revocation is forward-only: removing a member changes who can read
//! files encrypted *afterwards* and cannot claw back what they already
//! had. The UI copy says so, and `freally_collab`'s crate docs explain
//! why a truthful implementation is impossible.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use freally_collab::{AdminKey, Roster};
use serde::Serialize;

use crate::state::AppState;

/// Keychain/credential-store entry holding the admin signing seed.
///
/// Deliberately namespaced away from the cloud backend names so a
/// backend called `collab` cannot collide with it.
const ADMIN_KEY_ENTRY: &str = "collab-admin-key";

/// `<config-root>/collab-roster.json`.
fn roster_path(state: &AppState) -> PathBuf {
    let settings_path = state.settings_path.as_path();
    settings_path
        .parent()
        .map(|d| d.join("collab-roster.json"))
        .unwrap_or_else(|| PathBuf::from("collab-roster.json"))
}

/// Held from a membership change's read of the roster to its save: two at
/// once each read it, and the later save dropped the earlier's member
/// (Gemini's review, B-80).
static ROSTER_CHANGE: Mutex<()> = Mutex::new(());

fn load_roster(state: &AppState) -> Result<Option<Roster>, String> {
    load_roster_at(&roster_path(state))
}

fn load_roster_at(path: &Path) -> Result<Option<Roster>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => {
            let roster = Roster::from_json(&text).map_err(|e| format!("roster: {e}"))?;
            // This is trusted local state, not authenticated peer input.
            // `verify_revocations` checks tokens against the roster's own
            // `admin_public`, so it proves internal consistency rather
            // than origin, and nothing signs `members` at all. It catches
            // a truncated or hand-edited file, not a hostile one — and it
            // does not need to: the roster lives in the per-user config
            // dir, where anyone who can write it can already load a wasm
            // plugin with self-granted capabilities.
            //
            // There is no peer-import path today. If one is ever added,
            // the roster body needs its own signature and `admin_public`
            // must be pinned against the credential store's key first.
            roster
                .verify_revocations()
                .map_err(|e| format!("roster: {e}"))?;
            Ok(Some(roster))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("roster: {e}")),
    }
}

fn save_roster_at(path: &Path, roster: &Roster) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).map_err(|e| format!("roster: {e}"))?;
    }
    let json = roster.to_json().map_err(|e| format!("roster: {e}"))?;
    // Stage + rename. A crash partway through a plain write leaves a
    // truncated roster, and `load_roster` hard-errors on malformed
    // JSON — which would take the whole collaboration panel down with
    // no way back. Matches the tmp+rename in `plugin_commands` and
    // `dropstack`.
    // A staging name of its own, so another writer's can't be renamed
    // half-written into place (B-80).
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let tmp = path.with_extension(format!("json.{}.{nanos}.tmp", std::process::id()));
    std::fs::write(&tmp, json).map_err(|e| format!("roster: {e}"))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("roster: {e}"))
}

/// Where the admin signing seed is kept: the credential store, or a
/// test's memory.
trait AdminKeyStore {
    /// The stored key, if there is one; never mints.
    fn load_key(&self) -> Result<Option<AdminKey>, String>;
    /// Mint a key and store it.
    fn mint_key(&self) -> Result<AdminKey, String>;
}

impl AdminKeyStore for freally_cloud::Credentials {
    fn load_key(&self) -> Result<Option<AdminKey>, String> {
        let Some(hex) = self.load(ADMIN_KEY_ENTRY).map_err(|e| e.to_string())? else {
            return Ok(None);
        };
        let raw = hex_to_seed(&hex).ok_or("collab-admin-key-corrupt")?;
        Ok(Some(AdminKey::from_seed(&raw)))
    }

    fn mint_key(&self) -> Result<AdminKey, String> {
        let key = AdminKey::generate().map_err(|e| e.to_string())?;
        self.store(ADMIN_KEY_ENTRY, &seed_to_hex(&key.seed()))
            .map_err(|e| e.to_string())?;
        Ok(key)
    }
}

/// The admin key, checked against the one the roster was created with.
///
/// The roster lives beside `settings.toml` while the seed lives in the
/// credential store, and those two can part company — a restored config
/// dir, a new machine, or toggling portable mode (which swaps the OS
/// keychain for the encrypted file). A fresh key would sign a revocation
/// the roster's own `admin_public` can't verify; from that point
/// `load_roster` hard-errors and every collab command, including read-only
/// `collab_roster`, fails permanently with no way back. Refusing up front
/// leaves the roster intact, and nothing is minted for a roster that
/// already has its key (Gemini's review, B-80).
fn admin_key_for(store: &impl AdminKeyStore, roster: &Roster) -> Result<AdminKey, String> {
    match store.load_key()? {
        Some(key) if seed_to_hex(&key.public()) == roster.admin_public => Ok(key),
        _ => Err(
            "this install's collaboration admin key does not match the roster's; \
             restore the original key before changing membership"
                .to_string(),
        ),
    }
}

/// Add `label` to the roster at `path`, creating the roster (and minting
/// its admin key, unless one is stored) on first use. A roster that exists
/// takes a change only from its own admin key.
fn add_member_at(
    store: &impl AdminKeyStore,
    path: &Path,
    label: &str,
    recipient: &str,
) -> Result<(), String> {
    let _change = ROSTER_CHANGE.lock().unwrap_or_else(|p| p.into_inner());
    let mut roster = match load_roster_at(path)? {
        Some(roster) => {
            admin_key_for(store, &roster)?;
            roster
        }
        None => {
            let admin = match store.load_key()? {
                Some(key) => key,
                None => store.mint_key()?,
            };
            Roster::new(&admin)
        }
    };
    roster
        .add_member(label, recipient)
        .map_err(|e| e.to_string())?;
    save_roster_at(path, &roster)
}

/// Revoke `label` from the roster at `path`, signed by its admin key.
fn remove_member_at(store: &impl AdminKeyStore, path: &Path, label: &str) -> Result<(), String> {
    let _change = ROSTER_CHANGE.lock().unwrap_or_else(|p| p.into_inner());
    let mut roster = load_roster_at(path)?.ok_or("collab-no-roster")?;
    let admin = admin_key_for(store, &roster)?;
    roster
        .remove_member(label, &admin)
        .map_err(|e| e.to_string())?;
    save_roster_at(path, &roster)
}

fn seed_to_hex(seed: &[u8; 32]) -> String {
    seed.iter().map(|b| format!("{b:02x}")).collect()
}

fn hex_to_seed(s: &str) -> Option<[u8; 32]> {
    if s.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = u8::from_str_radix(s.get(i * 2..i * 2 + 2)?, 16).ok()?;
    }
    Some(out)
}

/// One member, as the panel renders it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CollabMemberDto {
    pub label: String,
    /// `age1…` public key. Public by design — it is what a peer needs.
    pub recipient: String,
}

/// The collaboration panel's whole state.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CollabRosterDto {
    /// Whether a roster exists yet.
    pub initialized: bool,
    pub epoch: u64,
    pub members: Vec<CollabMemberDto>,
    /// Labels revoked so far, newest last.
    pub revoked: Vec<String>,
}

/// `collab_roster()` — the current roster, or an empty one.
#[tauri::command]
pub fn collab_roster(state: tauri::State<'_, AppState>) -> Result<CollabRosterDto, String> {
    let Some(roster) = load_roster(&state)? else {
        return Ok(CollabRosterDto {
            initialized: false,
            epoch: 0,
            members: Vec::new(),
            revoked: Vec::new(),
        });
    };
    Ok(CollabRosterDto {
        initialized: true,
        epoch: roster.epoch,
        members: roster
            .members
            .iter()
            .map(|m| CollabMemberDto {
                label: m.label.clone(),
                recipient: m.recipient.clone(),
            })
            .collect(),
        revoked: roster.revocations.iter().map(|r| r.label.clone()).collect(),
    })
}

/// `collab_add_member(label, recipient)` — add a collaborator.
///
/// Creates the roster (and the admin key) on first use.
#[tauri::command]
pub fn collab_add_member(
    state: tauri::State<'_, AppState>,
    label: String,
    recipient: String,
) -> Result<(), String> {
    let store = crate::cloud_commands::credential_store(&state)?;
    add_member_at(&store, &roster_path(&state), &label, &recipient)
}

/// `collab_remove_member(label)` — revoke a collaborator.
///
/// Forward-only: this changes who can read files encrypted after it and
/// cannot claw back what the member already had.
#[tauri::command]
pub fn collab_remove_member(
    state: tauri::State<'_, AppState>,
    label: String,
) -> Result<(), String> {
    let store = crate::cloud_commands::credential_store(&state)?;
    remove_member_at(&store, &roster_path(&state), &label)
}

/// `collab_generate_identity()` — mint a keypair for a new member.
///
/// Returns `[secret, recipient]`. The secret is shown **once** for the
/// member to store; nothing here persists it.
#[tauri::command]
pub fn collab_generate_identity() -> Vec<String> {
    let (secret, recipient) = freally_collab::generate_member();
    vec![secret, recipient]
}

/// `collab_sas(a, b)` — the short code two people read to each other to
/// confirm they hold each other's real keys.
///
/// Order-independent, so neither side has to agree an ordering first.
#[tauri::command]
pub fn collab_sas(a: String, b: String) -> String {
    freally_collab::sas(&a, &b)
}

/// The largest file sealed for the team or opened from it: it is held whole
/// in memory, with its sealed (or opened) copy beside it (RC review,
/// 2026-11-18: a 10 GB file would have exhausted memory).
const TEAM_FILE_CAP: u64 = 256 * 1024 * 1024;

/// A file read whole for sealing or opening, refused past `cap` before a
/// byte is read.
fn read_for_team(src: &std::path::Path, cap: u64) -> Result<Vec<u8>, String> {
    let len = std::fs::metadata(src)
        .map_err(|e| format!("read {}: {e}", src.display()))?
        .len();
    if len > cap {
        return Err(format!(
            "{} is too large to seal or open for the team ({len} bytes; at most {cap})",
            src.display()
        ));
    }
    std::fs::read(src).map_err(|e| format!("read {}: {e}", src.display()))
}

/// `collab_encrypt(path, dst)` — encrypt a file to every member.
#[tauri::command]
pub async fn collab_encrypt(
    state: tauri::State<'_, AppState>,
    path: String,
    dst: String,
) -> Result<(), String> {
    let src = crate::ipc_safety::validate_ipc_path(&path).map_err(|e| e.to_string())?;
    let out = crate::ipc_safety::validate_ipc_path(&dst).map_err(|e| e.to_string())?;
    let roster = load_roster(&state)?.ok_or("collab-no-roster")?;
    // Up to 256 MiB read, sealed and written: off the main thread
    // (Gemini's review, O-21).
    crate::ipc_safety::off_main(move || {
        let plaintext = read_for_team(&src, TEAM_FILE_CAP)?;
        let sealed = freally_collab::encrypt_for(&roster, &plaintext).map_err(|e| e.to_string())?;
        std::fs::write(&out, sealed).map_err(|e| format!("write {}: {e}", out.display()))
    })
    .await
}

/// `collab_decrypt(path, dst, secret)` — decrypt with your own identity.
#[tauri::command]
pub async fn collab_decrypt(path: String, dst: String, secret: String) -> Result<(), String> {
    let src = crate::ipc_safety::validate_ipc_path(&path).map_err(|e| e.to_string())?;
    let out = crate::ipc_safety::validate_ipc_path(&dst).map_err(|e| e.to_string())?;
    // Up to 256 MiB read, opened and written: off the main thread (O-21).
    crate::ipc_safety::off_main(move || {
        let sealed = read_for_team(&src, TEAM_FILE_CAP)?;
        let plaintext =
            freally_collab::decrypt_with(&secret, &sealed).map_err(|e| e.to_string())?;
        std::fs::write(&out, plaintext).map_err(|e| format!("write {}: {e}", out.display()))
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An admin-key store in memory: the credential store's file form
    /// costs seconds a read in a debug build.
    #[derive(Default)]
    struct Memory(std::sync::Mutex<Option<[u8; 32]>>);

    impl AdminKeyStore for Memory {
        fn load_key(&self) -> Result<Option<AdminKey>, String> {
            Ok(self
                .0
                .lock()
                .unwrap()
                .map(|seed| AdminKey::from_seed(&seed)))
        }
        fn mint_key(&self) -> Result<AdminKey, String> {
            let key = AdminKey::generate().map_err(|e| e.to_string())?;
            *self.0.lock().unwrap() = Some(key.seed());
            Ok(key)
        }
    }

    /// B-80 (Gemini, 2026-12-01): an add fetched the admin key before it
    /// read the roster, so an install whose store lacked the roster's key
    /// minted and stored a new one that could never match it.
    #[test]
    fn an_add_to_a_roster_needs_its_admin_key_and_mints_none() {
        let d = tempfile::tempdir().unwrap();
        let roster = d.path().join("collab-roster.json");
        let owner = Memory::default();
        let (_, alice) = freally_collab::generate_member();
        add_member_at(&owner, &roster, "alice", &alice).unwrap();
        assert!(
            owner.load_key().unwrap().is_some(),
            "the first add mints it"
        );

        let other = Memory::default();
        let (_, bob) = freally_collab::generate_member();
        assert!(add_member_at(&other, &roster, "bob", &bob).is_err());
        assert!(other.load_key().unwrap().is_none(), "no key minted for it");
        add_member_at(&owner, &roster, "bob", &bob).unwrap();
        assert_eq!(load_roster_at(&roster).unwrap().unwrap().members.len(), 2);
    }

    /// Two changes at once each read the roster, and the later save
    /// dropped the earlier's member, both staging through one file (B-80).
    #[test]
    fn changes_at_once_keep_every_member() {
        let d = tempfile::tempdir().unwrap();
        let roster = std::sync::Arc::new(d.path().join("collab-roster.json"));
        let owner = std::sync::Arc::new(Memory::default());
        let (_, first) = freally_collab::generate_member();
        add_member_at(owner.as_ref(), &roster, "m0", &first).unwrap();
        let adds: Vec<_> = (1..=8)
            .map(|i| {
                let (owner, roster) = (owner.clone(), roster.clone());
                std::thread::spawn(move || {
                    let (_, recipient) = freally_collab::generate_member();
                    add_member_at(owner.as_ref(), &roster, &format!("m{i}"), &recipient)
                })
            })
            .collect();
        for add in adds {
            add.join().unwrap().unwrap();
        }
        assert_eq!(load_roster_at(&roster).unwrap().unwrap().members.len(), 9);
    }

    #[test]
    fn a_file_past_the_cap_is_refused_whole_before_it_is_read() {
        let d = tempfile::tempdir().unwrap();
        let small = d.path().join("small.bin");
        let big = d.path().join("big.bin");
        std::fs::write(&small, [1u8; 10]).unwrap();
        std::fs::write(&big, [1u8; 11]).unwrap();
        assert_eq!(read_for_team(&small, 10).unwrap().len(), 10);
        let err = read_for_team(&big, 10).unwrap_err();
        assert!(err.contains("too large"), "{err}");
    }

    #[test]
    fn seed_hex_round_trips() {
        let seed = [7u8; 32];
        let hex = seed_to_hex(&seed);
        assert_eq!(hex.len(), 64);
        assert_eq!(hex_to_seed(&hex), Some(seed));
    }

    #[test]
    fn corrupt_seed_hex_is_rejected_rather_than_padded() {
        // Silently accepting a short seed would derive a *different*
        // admin key and invalidate every existing revocation.
        assert_eq!(hex_to_seed("abcd"), None);
        assert_eq!(hex_to_seed(&"z".repeat(64)), None);
    }
}
