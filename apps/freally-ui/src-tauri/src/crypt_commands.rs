//! Phase 35 — Tauri-side encryption + compression glue.
//!
//! The runner builds a [`freally_crypt::FreallyCryptHook`] from
//! `Settings::crypt` ahead of each job enqueue and attaches it to
//! the job's `CopyOptions::transform`. The engine short-circuits to
//! the sink's transform path whenever the hook is present; verify,
//! fast paths, sparse + chunk-store are skipped by construction (see
//! `freally_core::copy_file` for the exclusion rationale).
//!
//! This module is intentionally slim: the passphrase flow is
//! **deferred** to Phase 35 follow-up. When `encryption_mode ==
//! "passphrase"` the runner logs to stderr and treats the mode as
//! off; the Settings → Encryption UI accepts the passphrase and
//! stores it in the keychain as a Phase 36-ish follow-up.
//! Everything else (compression, recipients-from-file encryption)
//! works end-to-end today.

use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

use freally_crypt::{
    CompressionLevel, CompressionPolicy, DEFAULT_DENY_EXTENSIONS, EncryptionPolicy,
    FreallyCryptHook, Recipient,
};
use freally_settings::CryptSettings;

use serde::Serialize;

/// Snapshot of the effective crypt configuration surfaced through
/// IPC. The Settings UI reads this to populate its panel + show a
/// live "active / disabled" badge.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CryptStatusDto {
    /// Encryption will run for new copies (at least one valid
    /// recipient parsed + the mode is not "off").
    pub encryption_active: bool,
    /// Compression will run for new copies (mode != "off").
    pub compression_active: bool,
    /// Parsed recipients list — kinds only, never the key material.
    pub recipient_kinds: Vec<String>,
    /// Size of the effective compression deny-extension set
    /// (built-in + user-supplied extras). Informational, shown next
    /// to the slider so the user sees the blast radius.
    pub deny_extension_count: usize,
    /// Clamped compression level that will run when the policy is
    /// active. Always 1..=22.
    pub effective_level: i32,
}

/// Parse a recipients file — one recipient per non-blank,
/// non-comment line. Lines starting with `#` are ignored.
fn parse_recipients_file(path: &Path) -> Result<Vec<Recipient>, String> {
    // A recipients list is a few lines; reading any file the setting
    // names whole, however large, could exhaust memory (Gemini's review, S-49).
    const MAX_RECIPIENTS_FILE: u64 = 1024 * 1024;
    let file = std::fs::File::open(path).map_err(|e| format!("read {path:?}: {e}"))?;
    let mut raw = String::new();
    std::io::Read::read_to_string(
        &mut std::io::Read::take(file, MAX_RECIPIENTS_FILE + 1),
        &mut raw,
    )
    .map_err(|e| format!("read {path:?}: {e}"))?;
    if raw.len() as u64 > MAX_RECIPIENTS_FILE {
        return Err(format!("{path:?} is over 1 MiB: not a recipients list"));
    }
    let mut out = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with("age1") {
            out.push(Recipient::X25519(trimmed.to_string()));
        } else if trimmed.starts_with("ssh-") {
            out.push(Recipient::Ssh(trimmed.to_string()));
        } else {
            return Err(format!(
                "unrecognised recipient (expected `age1…` or `ssh-…`): `{trimmed}`"
            ));
        }
    }
    Ok(out)
}

/// Build the engine-facing hook from live settings. Returns `None`
/// when neither stage is active. Errors surface as user-legible
/// strings that the Settings UI / runner pipe into a toast.
pub fn build_hook(settings: &CryptSettings) -> Result<Option<Arc<FreallyCryptHook>>, String> {
    let compression = build_compression_policy(settings);
    let encryption = build_encryption_policy(settings)?;
    if matches!(compression, CompressionPolicy::Off) && encryption.is_none() {
        return Ok(None);
    }
    Ok(Some(Arc::new(FreallyCryptHook::new(
        compression,
        encryption,
    ))))
}

fn build_compression_policy(settings: &CryptSettings) -> CompressionPolicy {
    let level = CompressionLevel::clamp(settings.compression_level);
    match settings.compression_mode.to_ascii_lowercase().as_str() {
        "always" => CompressionPolicy::Always { level },
        "smart" => {
            // Built-in defaults + any extras the user configured.
            let mut deny: HashSet<String> = DEFAULT_DENY_EXTENSIONS
                .iter()
                .map(|s| (*s).to_string())
                .collect();
            for ext in &settings.compression_extra_deny {
                let trimmed = ext.trim_start_matches('.').to_ascii_lowercase();
                if !trimmed.is_empty() {
                    deny.insert(trimmed);
                }
            }
            CompressionPolicy::SmartByExtension {
                default_level: level,
                deny_extensions: deny,
            }
        }
        _ => CompressionPolicy::Off,
    }
}

/// Build the [`EncryptionPolicy`] for the engine from live settings.
///
/// **Intentional fail-closed for `"passphrase"` mode.** Passphrase
/// entry (prompt + keychain stash) is deferred to a Phase 35
/// follow-up. Until that follow-up lands, returning `Ok(None)` for
/// `"passphrase"` would silently downgrade an explicit user request
/// for "encrypt with passphrase" into a plaintext copy, leaving every
/// file at the destination in the clear with no error surfaced.
/// Returning `Err(...)` is the only safe choice — it surfaces a
/// typed error key the Settings UI translates into the localized
/// "passphrase mode is pending" toast and refuses to start the job.
/// The error message contains the Fluent key
/// `err-passphrase-mode-pending-phase-35-follow-up` which the UI
/// renders verbatim while the Phase 35 follow-up work is in flight.
fn build_encryption_policy(settings: &CryptSettings) -> Result<Option<EncryptionPolicy>, String> {
    match settings.encryption_mode.to_ascii_lowercase().as_str() {
        "off" | "" => Ok(None),
        "passphrase" => {
            // Passphrase entry is deferred (the prompt + keychain
            // stash lands in a Phase 35 follow-up). Until then, fail
            // closed: returning `Ok(None)` here would silently
            // downgrade an explicit user request for "encrypt with
            // passphrase" into a plaintext copy, leaving every file
            // at the destination in the clear with no error
            // surfaced. Refuse to start the job until the body fill
            // lands.
            //
            // The error string carries both the original
            // engine-level key and the new phase-tagged hint so the
            // UI can swap to the more descriptive toast without
            // breaking existing tests that grep for the original.
            Err(
                "err-encryption-passphrase-not-yet-supported err-passphrase-mode-pending-phase-35-follow-up"
                    .to_string(),
            )
        }
        "recipients" => {
            if settings.recipients_file.trim().is_empty() {
                return Err("recipients mode selected but no recipients file configured".into());
            }
            let recipients = parse_recipients_file(Path::new(&settings.recipients_file))?;
            if recipients.is_empty() {
                return Err("recipients file is empty".into());
            }
            Ok(Some(EncryptionPolicy::strict(recipients)))
        }
        other => Err(format!("unknown encryption mode: `{other}`")),
    }
}

#[tauri::command]
pub fn crypt_status(state: tauri::State<'_, crate::state::AppState>) -> CryptStatusDto {
    let settings = state.settings_snapshot();
    let cfg = &settings.crypt;

    let compression = build_compression_policy(cfg);
    let compression_active = !matches!(compression, CompressionPolicy::Off);

    let (encryption_active, recipient_kinds) = match build_encryption_policy(cfg) {
        Ok(Some(policy)) => {
            let kinds = policy
                .recipients
                .iter()
                .map(|r| r.kind().to_string())
                .collect();
            (true, kinds)
        }
        _ => (false, Vec::new()),
    };

    // Deny-extension count: only meaningful under Smart mode.
    let deny_extension_count = match &compression {
        CompressionPolicy::SmartByExtension {
            deny_extensions, ..
        } => deny_extensions.len(),
        _ => 0,
    };

    CryptStatusDto {
        encryption_active,
        compression_active,
        recipient_kinds,
        deny_extension_count,
        effective_level: CompressionLevel::clamp(cfg.compression_level).as_i32(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// S-49 (Gemini, 2026-12-01): the recipients file was read whole,
    /// however large the file the setting named.
    #[test]
    fn an_oversized_recipients_file_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("recipients.txt");
        std::fs::write(&path, "# padding\n".repeat(200 * 1024)).unwrap();
        assert!(parse_recipients_file(&path).is_err());
    }

    #[test]
    fn default_settings_produce_no_hook() {
        let hook = build_hook(&CryptSettings::default()).unwrap();
        assert!(hook.is_none());
    }

    #[test]
    fn always_mode_activates_compression() {
        let cfg = CryptSettings {
            compression_mode: "always".into(),
            compression_level: 5,
            ..CryptSettings::default()
        };
        let hook = build_hook(&cfg).unwrap().expect("hook");
        let plan = hook.will_transform("txt");
        assert_eq!(plan.compression_level_i32, Some(5));
        assert!(!plan.encrypted);
    }

    #[test]
    fn smart_mode_adds_user_extras_to_deny_list() {
        let cfg = CryptSettings {
            compression_mode: "smart".into(),
            compression_extra_deny: vec!["log".into()],
            ..CryptSettings::default()
        };
        let hook = build_hook(&cfg).unwrap().expect("hook");
        let plan = hook.will_transform("log");
        assert!(plan.compression_level_i32.is_none());
    }

    #[test]
    fn unknown_encryption_mode_fails() {
        let cfg = CryptSettings {
            encryption_mode: "magic".into(),
            ..CryptSettings::default()
        };
        let err = build_hook(&cfg).unwrap_err();
        assert!(err.contains("unknown encryption mode"));
    }
}
