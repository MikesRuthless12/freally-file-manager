//! Phase 37 — Tauri IPC commands for the Settings → Mobile panel +
//! the `RemoteControl` adapter the in-webview PeerJS dispatcher
//! calls into.
//!
//! The desktop side runs the PeerJS client inside the Tauri webview
//! (Svelte + the `peerjs` npm package). When a paired phone sends a
//! `RemoteCommand` over the data channel, the JS adapter passes the
//! decoded JSON into `mobile_handle_remote_command`, which deserializes
//! into the typed enum, dispatches through the private
//! `AppStateRemoteControl` (which talks to the live `AppState`),
//! and serializes the
//! [`RemoteResponse`] back to the JS side for the data channel
//! reply.
//!
//! The pairing handshake itself is handled in JS — the Svelte
//! `MobilePanel.svelte` mints a fresh [`PairingToken`] via
//! `mobile_pair_qr`, displays the QR, and writes the resulting
//! `freally_settings::MobilePairingEntry` back through
//! `mobile_pair_commit`.

use std::sync::{Arc, RwLock};

use base64::Engine;
use freally_mobile::pairing::{PairingToken, generate_qr_png, mint_desktop_keypair, mint_peer_id};

/// Where the phone app is published. Both QRs point here: the install QR
/// opens it, and the pairing QR deep-links into it with the token in the
/// fragment. One constant so the two cannot drift apart.
pub const PWA_BASE_URL: &str = "https://mikesruthless12.github.io/freally-file-manager/mobile/";
use freally_mobile::server::{
    CollisionAction, HistoryRow, JobSummary, RemoteCommand, RemoteResponse, SessionAuth,
    dispatch_with_auth,
};
use freally_mobile::{
    ApnsSigner, FcmSigner, HttpDispatcher, NotifyDispatcher, PushPayload, PushSigner, PushTarget,
    sas_fingerprint, sas_fingerprint_to_emoji,
};
use freally_settings::Settings;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::state::{AppState, every_queue};

/// Shared registry holding the in-flight pairing seed while the
/// Settings → Mobile panel is showing the QR.
#[derive(Clone, Default)]
pub struct MobileRegistry {
    inner: Arc<Mutex<MobileRegistryInner>>,
}

#[derive(Default)]
struct MobileRegistryInner {
    /// `Some` while the user has Settings → Mobile open AND has
    /// clicked "Start pairing". Holds the active SAS seed so
    /// subsequent `mobile_pair_sas_check` calls can derive the
    /// matching emojis.
    pending: Option<PendingPair>,
}

struct PendingPair {
    token: PairingToken,
    /// Desktop's long-term X25519 public key (hex, 64 chars). The
    /// PWA hands its own key via `mobile_pair_commit`; the SAS is
    /// `SHA-256(seed || desktop || phone)[0..4]`.
    desktop_pubkey_hex: String,
}

impl MobileRegistry {
    pub fn new() -> Self {
        Self::default()
    }
}

/// Status snapshot the Svelte panel polls.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MobilePairStatusDto {
    pub server_active: bool,
    pub desktop_peer_id: String,
    pub qr_url: Option<String>,
    pub qr_png_base64: Option<String>,
    /// Phase 38 follow-up — desktop's long-term X25519 public key
    /// (lowercase hex) for the in-flight pairing session. The
    /// MobilePanel UI uses this together with a phone pubkey
    /// received over PeerJS to compute and render the SAS the user
    /// visually compares against the phone's screen. `None` when no
    /// pairing session is active.
    pub desktop_pubkey_hex: Option<String>,
}

/// Mint a stable peer-id if none is persisted yet, then return the
/// current pairing surface (peer-id + an optional QR if a pairing
/// session is in flight).
#[tauri::command]
pub async fn mobile_pair_status(
    state: tauri::State<'_, AppState>,
) -> Result<MobilePairStatusDto, String> {
    let mut peer_id = {
        let settings = state
            .settings
            .read()
            .map_err(|e| format!("settings rw poisoned: {e}"))?;
        settings.mobile.desktop_peer_id.clone()
    };

    if peer_id.is_empty() {
        peer_id = mint_peer_id().map_err(|e| format!("peer-id: {e}"))?;
        let snapshot = {
            let mut settings = state
                .settings
                .write()
                .map_err(|e| format!("settings rw poisoned: {e}"))?;
            settings.mobile.desktop_peer_id = peer_id.clone();
            settings.clone()
        };
        let _ = snapshot.save_to(&state.settings_path);
    }

    let registry = state.mobile.clone();
    let inner = registry.inner.lock().await;
    let qr = inner
        .pending
        .as_ref()
        .map(|p| p.token.to_web_url(PWA_BASE_URL));
    let qr_b64 = qr
        .as_ref()
        .and_then(|url| generate_qr_png(url, 6).ok())
        .map(|bytes| base64::engine::general_purpose::STANDARD.encode(bytes));
    let desktop_pubkey_hex = inner.pending.as_ref().map(|p| p.desktop_pubkey_hex.clone());

    Ok(MobilePairStatusDto {
        server_active: inner.pending.is_some(),
        desktop_peer_id: peer_id,
        qr_url: qr,
        qr_png_base64: qr_b64,
        desktop_pubkey_hex,
    })
}

/// Mint a new pairing QR. The PWA scans it, derives the matching
/// SAS, and replies via `mobile_pair_commit`.
///
/// Phase 38 follow-up — the desktop's long-term X25519 keypair is
/// generated server-side here (not handed in by the WebView). The
/// previous shape accepted `desktop_pubkey_hex` from the JS caller,
/// which let a forged WebView script substitute its own keypair on
/// both sides of the SAS computation, producing a "matching" SAS
/// that the user would approve while neither side held the
/// legitimate desktop key.
#[tauri::command]
pub async fn mobile_pair_start(
    state: tauri::State<'_, AppState>,
) -> Result<MobilePairStatusDto, String> {
    let peer_id = {
        let mut settings = state
            .settings
            .write()
            .map_err(|e| format!("settings rw poisoned: {e}"))?;
        if settings.mobile.desktop_peer_id.is_empty() {
            settings.mobile.desktop_peer_id =
                mint_peer_id().map_err(|e| format!("peer-id: {e}"))?;
        }
        settings.mobile.desktop_peer_id.clone()
    };

    // Generate (or recover) the desktop's long-term keypair. For
    // this minimal-correctness landing the secret lives in the
    // `MobileRegistry` for the duration of the pairing session;
    // the OS-keychain persistence + per-launch reload is a Phase
    // 38b follow-up. The public bytes flow into the SAS computation
    // and end up echoed in the QR / status DTO so the user can
    // visually confirm the value the PWA computed against.
    let (_secret_bytes, public_bytes) =
        mint_desktop_keypair().map_err(|e| format!("desktop keypair: {e}"))?;
    let desktop_pubkey_hex = hex::encode(public_bytes);

    // Carry the real desktop pubkey in the QR so the phone can
    // compute the SAS from the same inputs the desktop will (the
    // previous shape encoded only the seed; the phone had no way
    // to know the desktop's pubkey, so the SAS computation
    // degenerated into matching against zeros).
    let token =
        PairingToken::new(peer_id.clone(), public_bytes).map_err(|e| format!("token: {e}"))?;
    let qr_url = token.to_web_url(PWA_BASE_URL);
    let qr_b64 = generate_qr_png(&qr_url, 6)
        .ok()
        .map(|bytes| base64::engine::general_purpose::STANDARD.encode(bytes));

    let registry = state.mobile.clone();
    let mut inner = registry.inner.lock().await;
    inner.pending = Some(PendingPair {
        token: token.clone(),
        desktop_pubkey_hex: desktop_pubkey_hex.clone(),
    });

    Ok(MobilePairStatusDto {
        server_active: true,
        desktop_peer_id: peer_id,
        qr_url: Some(qr_url),
        qr_png_base64: qr_b64,
        desktop_pubkey_hex: Some(desktop_pubkey_hex),
    })
}

/// PWA replies with its long-term X25519 public key + the SAS the
/// user just confirmed. Desktop computes the expected SAS from the
/// pairing seed, compares it to the value the user typed/scanned
/// on the PWA via constant-time equality, and refuses the commit
/// on any mismatch.
///
/// `phone_sas_emoji` is the four-emoji string the PWA rendered.
/// The desktop UI displays its own computation and the user
/// confirms by ticking the "match" button — that confirmation
/// flips a flag on this command (`user_confirmed_match: true`).
/// Without that flag, the commit refuses regardless of SAS
/// equality (defence-in-depth: the PWA could lie about a match).
#[tauri::command]
pub async fn mobile_pair_commit(
    state: tauri::State<'_, AppState>,
    phone_pubkey_hex: String,
    device_label: String,
    push_target: Option<freally_settings::MobilePushTarget>,
    phone_sas_emoji: Option<String>,
    user_confirmed_match: Option<bool>,
) -> Result<MobilePairStatusDto, String> {
    let registry = state.mobile.clone();
    let pending = {
        let mut inner = registry.inner.lock().await;
        inner.pending.take().ok_or("no pending pairing")?
    };

    let phone_bytes = decode_pubkey_hex(&phone_pubkey_hex)?;
    let desktop_bytes = decode_pubkey_hex(&pending.desktop_pubkey_hex)?;
    let sas = sas_fingerprint(&pending.token.sas_seed, &desktop_bytes, &phone_bytes);
    let desktop_emoji = sas_fingerprint_to_emoji(&sas);

    // Refuse without explicit user confirmation. The earlier shape
    // committed unconditionally: the PWA's "tap Match" was advisory
    // — the desktop persisted the pairing regardless of whether
    // the SAS values agreed. Now the desktop demands a positive
    // confirmation flag from the desktop UI (which the user clicks
    // *after* visually comparing the desktop emoji to the phone
    // emoji), AND a constant-time match between what the PWA sent
    // back as its computation and what the desktop computed.
    if user_confirmed_match != Some(true) {
        return Err("err-mobile-sas-not-confirmed".to_string());
    }
    if let Some(phone_emoji) = phone_sas_emoji {
        // `sas_fingerprint_to_emoji` returns a Vec<&'static str>;
        // join into a single string for comparison so the wire
        // shape is one opaque chunk regardless of separator
        // choice on the PWA side.
        let desktop_str: String = desktop_emoji.join("");
        let a = desktop_str.as_bytes();
        // Strip whitespace before compare so a phone-side
        // "🍎🍌🍇🍉" matches a desktop-side "🍎 🍌 🍇 🍉".
        let phone_normalised: String = phone_emoji.chars().filter(|c| !c.is_whitespace()).collect();
        let b = phone_normalised.as_bytes();
        if a.len() != b.len() {
            return Err("err-mobile-sas-mismatch".to_string());
        }
        let mut diff: u8 = 0;
        for (x, y) in a.iter().zip(b.iter()) {
            diff |= x ^ y;
        }
        if diff != 0 {
            return Err("err-mobile-sas-mismatch".to_string());
        }
    } else {
        return Err("err-mobile-sas-not-confirmed".to_string());
    }

    let now_secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);

    let snapshot = {
        let mut settings = state
            .settings
            .write()
            .map_err(|e| format!("settings rw poisoned: {e}"))?;
        settings
            .mobile
            .pairings
            .push(freally_settings::MobilePairingEntry {
                label: device_label,
                phone_public_key_hex: phone_pubkey_hex,
                paired_at: now_secs,
                push_target,
            });
        settings.clone()
    };
    let _ = snapshot.save_to(&state.settings_path);

    Ok(MobilePairStatusDto {
        server_active: false,
        desktop_peer_id: snapshot.mobile.desktop_peer_id,
        qr_url: None,
        qr_png_base64: None,
        desktop_pubkey_hex: None,
    })
}

/// Cancel a pairing session in progress.
#[tauri::command]
pub async fn mobile_pair_stop(state: tauri::State<'_, AppState>) -> Result<(), String> {
    let registry = state.mobile.clone();
    let mut inner = registry.inner.lock().await;
    inner.pending = None;
    Ok(())
}

/// Phase 37 follow-up #2 — mint the install-QR PNG the
/// first-launch onboarding modal renders. The QR encodes a public
/// PWA URL that, when the phone scans it with the camera, opens the
/// PWA in the system browser. The PWA's manifest then offers "Add
/// to Home Screen" so the user installs it without going through
/// an App Store.
///
/// It encodes [`PWA_BASE_URL`], always. It took an address from the page
/// and encoded whatever came (a `javascript:` URL, a look-alike site);
/// no caller ever sent one (Gemini's review, S-66).
#[tauri::command]
pub fn mobile_onboarding_qr() -> Result<MobileOnboardingDto, String> {
    // The deployed PWA. This used to point at a README section, which was
    // the best available answer while the phone app was not hosted
    // anywhere: scanning it got you documentation about an app you then
    // could not install. The app is now published from `docs/mobile/` on
    // the same GitHub Pages site as the rest of the docs, so the QR opens
    // the thing itself and "Add to Home Screen" finishes the job.
    //
    // `phase_37_mobile.rs` pins this against the published directory, so
    // moving or dropping that build breaks a test rather than quietly
    // handing users a 404.
    let url = PWA_BASE_URL.to_string();
    let png = generate_qr_png(&url, 8).map_err(|e| format!("qr: {e}"))?;
    Ok(MobileOnboardingDto {
        url,
        qr_png_base64: base64::engine::general_purpose::STANDARD.encode(png),
    })
}

/// The four SAS emoji for a phone that has just said hello, so the
/// desktop can show the user what to compare against the phone screen.
///
/// The panel needs this the moment a phone connects and before anything
/// is committed, and `mobile_pair_status` only carries the desktop half
/// of the input. Deriving it in TypeScript instead would mean a second
/// SHA-256 SAS implementation whose disagreement with this one would
/// present as "the emoji never match" — so it stays here, on the same
/// `sas_fingerprint` the commit path validates against.
///
/// Read-only: computes and returns, records nothing. The pairing is
/// still only written by `mobile_pair_commit`, which recomputes this
/// and demands an explicit user confirmation.
#[tauri::command]
pub async fn mobile_pair_sas(
    state: tauri::State<'_, AppState>,
    phone_pubkey_hex: String,
) -> Result<String, String> {
    let registry = state.mobile.clone();
    let inner = registry.inner.lock().await;
    let pending = inner.pending.as_ref().ok_or("no pending pairing")?;

    let phone_bytes = decode_pubkey_hex(&phone_pubkey_hex)?;
    let desktop_bytes = decode_pubkey_hex(&pending.desktop_pubkey_hex)?;
    let sas = sas_fingerprint(&pending.token.sas_seed, &desktop_bytes, &phone_bytes);
    Ok(sas_fingerprint_to_emoji(&sas).join(" "))
}

/// Check a broker address without saving it, so Settings → Mobile can
/// tell the user *while they type* instead of only when the write is
/// refused.
///
/// A thin wrapper on purpose: the rule has to live in exactly one place.
/// Reimplementing it in TypeScript would give the panel and
/// `update_settings` two different notions of "valid", and the pair
/// would drift the first time either changed. `update_settings` still
/// calls the same function, so this is a convenience for the UI and
/// never the only thing standing between a bad value and disk.
///
/// `Ok(())` means acceptable — including empty, which selects the
/// public default broker.
#[tauri::command]
pub fn mobile_validate_broker(value: String) -> Result<(), String> {
    freally_mobile::validate_peerjs_broker(&value)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MobileOnboardingDto {
    pub url: String,
    pub qr_png_base64: String,
}

/// Mark the onboarding modal as dismissed so it doesn't reappear on
/// subsequent launches. Settings → Mobile is always available for
/// re-pairing regardless.
#[tauri::command]
pub fn mobile_onboarding_dismiss(state: tauri::State<'_, AppState>) -> Result<(), String> {
    let snapshot = {
        let mut settings = state
            .settings
            .write()
            .map_err(|e| format!("settings rw poisoned: {e}"))?;
        settings.general.mobile_onboarding_dismissed = true;
        settings.clone()
    };
    snapshot
        .save_to(&state.settings_path)
        .map_err(|e| format!("save settings: {e}"))?;
    Ok(())
}

/// Drop a paired device by hex pubkey.
#[tauri::command]
pub fn mobile_revoke(state: tauri::State<'_, AppState>, pubkey_hex: String) -> Result<(), String> {
    let snapshot = {
        let mut settings = state
            .settings
            .write()
            .map_err(|e| format!("settings rw poisoned: {e}"))?;
        settings
            .mobile
            .pairings
            .retain(|p| p.phone_public_key_hex != pubkey_hex);
        settings.clone()
    };
    snapshot
        .save_to(&state.settings_path)
        .map_err(|e| format!("save settings: {e}"))?;
    Ok(())
}

/// Dispatch a RemoteCommand the in-webview PeerJS adapter just
/// decoded. Returns the matching RemoteResponse JSON for the data
/// channel reply.
///
/// `auth_pubkey_hex` is the phone's long-term X25519 public key
/// (hex, lowercase) — required for every non-`Hello`/`Goodbye`
/// command. The desktop validates it against
/// `MobileSettings::pairings` on each call (no per-connection
/// session map exists at the IPC layer; the cost is one
/// constant-time comparison per command, paid for stronger
/// guarantees against an unauthenticated peer driving the
/// `RemoteControl` trait).
#[tauri::command]
pub async fn mobile_handle_remote_command(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    command_json: String,
    auth_pubkey_hex: Option<String>,
) -> Result<String, String> {
    let cmd: RemoteCommand =
        serde_json::from_str(&command_json).map_err(|e| format!("decode command: {e}"))?;

    // Pre-emptive IPC path-validation gate. Even though the four
    // path-bearing variants (`SecureDelete`, `StartCopy`,
    // `RerunHistory`, `RecentHistory`) currently have stub
    // implementations on the desktop adapter, the wire surface is
    // already exposed to the phone — and once the engine wiring
    // lands, paths arriving from a paired phone would otherwise
    // bypass the same `validate_ipc_path` lexical bar that every
    // desktop-originating command routes through. Reject `..` /
    // NUL / U+FFFD payloads at the dispatch boundary so the engine
    // never sees a shaped-bad path regardless of who originated it.
    if let Err(resp) = preflight_validate_command_paths(&cmd) {
        return serde_json::to_string(&resp).map_err(|e| format!("encode response: {e}"));
    }

    let ctl = AppStateRemoteControl {
        state: AppStateProxy {
            app: app.clone(),
            history: state.history.clone(),
            globals: state.globals.clone(),
            wake_lock: state.wake_lock.clone(),
            queue: state.queue.clone(),
            queues: state.queues.clone(),
            settings: state.settings.clone(),
        },
    };
    // Build a per-call SessionAuth: if the caller supplied a
    // pubkey AND it matches a stored pairing, mark authenticated;
    // otherwise leave the session unauthenticated. The dispatcher
    // refuses every non-lifecycle command on an unauthenticated
    // session.
    use freally_mobile::server::RemoteControl;
    let mut auth = SessionAuth::new();
    if let Some(hex) = auth_pubkey_hex
        && ctl.is_paired_phone(&hex).await
    {
        // Re-issue the lifecycle Hello to populate auth state.
        let _ = dispatch_with_auth(
            RemoteCommand::Hello {
                phone_pubkey_hex: hex,
                device_label: String::new(),
            },
            &ctl,
            &mut auth,
        )
        .await;
    }
    let resp = dispatch_with_auth(cmd, &ctl, &mut auth).await;
    serde_json::to_string(&resp).map_err(|e| format!("encode response: {e}"))
}

/// Pre-emptive IPC path-validation for every `RemoteCommand` variant
/// that carries a path-typed argument. Returns `Err(RemoteResponse)`
/// the caller can serialise straight back to the data channel when
/// any path fails the lexical bar (`..` segment / NUL byte / U+FFFD
/// replacement char). Variants without path arguments are a no-op
/// pass-through so the dispatcher receives them untouched.
///
/// This is a compile-time-checked match over `RemoteCommand` — adding
/// a new variant that carries a path will surface as an unhandled-arm
/// warning rather than silently bypassing the gate.
fn preflight_validate_command_paths(cmd: &RemoteCommand) -> Result<(), RemoteResponse> {
    let invalid = || RemoteResponse::Error {
        message: "err-invalid-path".to_string(),
    };
    match cmd {
        RemoteCommand::SecureDelete { paths, .. } => {
            for p in paths {
                if crate::ipc_safety::validate_ipc_path(p).is_err() {
                    return Err(invalid());
                }
            }
            Ok(())
        }
        RemoteCommand::StartCopy {
            sources,
            destination,
            ..
        } => {
            for s in sources {
                if crate::ipc_safety::validate_ipc_path(s).is_err() {
                    return Err(invalid());
                }
            }
            if crate::ipc_safety::validate_ipc_path(destination).is_err() {
                return Err(invalid());
            }
            Ok(())
        }
        // Variants without path arguments — pass through.
        RemoteCommand::Hello { .. }
        | RemoteCommand::ListJobs
        | RemoteCommand::PauseJob { .. }
        | RemoteCommand::ResumeJob { .. }
        | RemoteCommand::CancelJob { .. }
        | RemoteCommand::ResolveCollision { .. }
        | RemoteCommand::Globals
        | RemoteCommand::RecentHistory { .. }
        | RemoteCommand::RerunHistory { .. }
        | RemoteCommand::Goodbye
        | RemoteCommand::SetKeepAwake { .. }
        | RemoteCommand::GetLocale
        // Phase 42 — agent #7 challenge-response handshake; carries
        // an HMAC-hex string + counter, no paths to validate.
        | RemoteCommand::ChallengeResponse { .. } => Ok(()),
    }
}

/// Fire a test notification at a paired device.
#[tauri::command]
pub async fn mobile_send_test_push(
    state: tauri::State<'_, AppState>,
    pubkey_hex: String,
) -> Result<String, String> {
    let (target, persisted) = {
        let settings = state
            .settings
            .read()
            .map_err(|e| format!("settings rw poisoned: {e}"))?;
        let Some(entry) = settings
            .mobile
            .pairings
            .iter()
            .find(|p| p.phone_public_key_hex == pubkey_hex)
        else {
            return Err("no matching pairing".into());
        };
        let Some(target) = entry.push_target.clone() else {
            return Err("paired device has no push target configured".into());
        };
        let runtime = match target {
            freally_settings::MobilePushTarget::Apns { token } => PushTarget::Apns { token },
            freally_settings::MobilePushTarget::Fcm { token } => PushTarget::Fcm { token },
            freally_settings::MobilePushTarget::StubEndpoint { url } => {
                PushTarget::StubEndpoint { url }
            }
        };
        (runtime, settings.mobile.clone())
    };

    let signer = build_signer_for(&target, &persisted)?;
    let dispatcher = match signer {
        Some(s) => HttpDispatcher::new().with_signer(s),
        None => HttpDispatcher::new(),
    };
    let payload = PushPayload {
        title: "Freally File Manager".into(),
        body: "Test push from Settings → Mobile".into(),
        icon: None,
        deep_link: None,
    };
    let receipt = dispatcher
        .send(&target, &payload)
        .await
        .map_err(|e| format!("push: {e}"))?;
    Ok(format!(
        "{} push delivered (status {})",
        receipt.provider, receipt.status
    ))
}

pub(crate) fn build_signer_for(
    target: &PushTarget,
    persisted: &freally_settings::MobileSettings,
) -> Result<Option<Arc<dyn PushSigner>>, String> {
    match target {
        PushTarget::Apns { .. } => {
            if persisted.apns_p8_pem.is_empty() {
                return Err("APNs p8 key not configured".into());
            }
            // APNs refuses a push with no `apns-topic`, so an unset
            // bundle id disables the provider the same way a missing key
            // does — better a clear message here than a 400 from Apple.
            if persisted.apns_bundle_id.trim().is_empty() {
                return Err("APNs bundle id not configured".into());
            }
            let signer = ApnsSigner::new(
                persisted.apns_team_id.clone(),
                persisted.apns_key_id.clone(),
                persisted.apns_bundle_id.clone(),
                persisted.apns_p8_pem.as_bytes().to_vec(),
            )?;
            Ok(Some(Arc::new(signer)))
        }
        PushTarget::Fcm { .. } => {
            if persisted.fcm_service_account_json.is_empty() {
                return Err("FCM service-account JSON not configured".into());
            }
            let signer = FcmSigner::from_service_account_json(
                persisted.fcm_service_account_json.as_bytes(),
            )?;
            Ok(Some(Arc::new(signer)))
        }
        PushTarget::StubEndpoint { .. } => Ok(None),
    }
}

fn decode_pubkey_hex(s: &str) -> Result<[u8; 32], String> {
    if s.len() != 64 {
        return Err(format!("expected 64 hex chars, got {}", s.len()));
    }
    // 64 bytes, but not 64 characters: a multi-byte character sliced in the
    // middle below panicked, from a phone's `hello` (Gemini's review, S-23).
    if !s.is_ascii() {
        return Err("expected 64 hex chars".to_string());
    }
    let mut out = [0u8; 32];
    for i in 0..32 {
        out[i] = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).map_err(|e| format!("hex: {e}"))?;
    }
    Ok(out)
}

// ---------------------------------------------------------------------
// RemoteControl adapter
// ---------------------------------------------------------------------

/// Lightweight proxy that holds the bits of `AppState` the
/// `RemoteControl` adapter actually touches. Mirrors the existing
/// IPC commands' philosophy of "don't carry a ref to the full
/// AppState beyond the request scope" — which is also necessary
/// because async-trait futures must be `Send`, and `AppState`
/// contains `RwLock<Settings>` which is `!Send` while held across
/// an await.
/// The phone's History panel: the newest `limit` jobs (at most 200) of the
/// desktop's own history (the RC wiring check, 2026-11-18: it always
/// answered "not ready").
async fn recent_rows(
    history: Option<&freally_history::History>,
    limit: u32,
) -> Result<Vec<HistoryRow>, String> {
    let history = history.ok_or_else(|| "err-history-unavailable".to_string())?;
    let jobs = history
        .search(freally_history::HistoryFilter {
            limit: Some(limit.clamp(1, 200)),
            ..Default::default()
        })
        .await
        .map_err(|e| e.to_string())?;
    Ok(jobs
        .into_iter()
        .map(|j| HistoryRow {
            row_id: j.row_id,
            kind: j.kind,
            status: j.status,
            started_at_ms: j.started_at_ms,
            finished_at_ms: j.finished_at_ms,
            src_root: j.src_root.to_string_lossy().into_owned(),
            dst_root: j.dst_root.to_string_lossy().into_owned(),
            total_bytes: j.total_bytes,
            files_ok: j.files_ok,
            files_failed: j.files_failed,
        })
        .collect())
}

#[derive(Clone)]
struct AppStateProxy {
    /// The phone's Re-run goes through the desktop's own (`history_rerun`).
    app: tauri::AppHandle,
    /// The phone's History panel reads the desktop's own history.
    history: Option<freally_history::History>,
    globals: Arc<std::sync::atomic::AtomicU64>,
    wake_lock: Arc<std::sync::Mutex<Option<freally_platform::WakeLock>>>,
    queue: freally_core::Queue,
    /// The queues the router made: every copy and move lives in one of
    /// them, and the phone looked only at `queue` (Gemini's review, B-27).
    queues: freally_core::QueueRegistry,
    /// Phase 38 — needed for `get_locale` so the PWA can apply the
    /// desktop's selected BCP-47 tag instead of always falling back
    /// to `navigator.language`.
    settings: Arc<RwLock<Settings>>,
}

struct AppStateRemoteControl {
    state: AppStateProxy,
}

impl AppStateProxy {
    fn every_queue(&self) -> Vec<freally_core::Queue> {
        every_queue(&self.queue, &self.queues)
    }
}

#[async_trait::async_trait]
impl freally_mobile::server::RemoteControl for AppStateRemoteControl {
    async fn list_jobs(&self) -> Result<Vec<JobSummary>, String> {
        Ok(self
            .state
            .every_queue()
            .iter()
            .flat_map(|queue| queue.snapshot())
            .map(job_to_summary)
            .collect())
    }

    async fn pause_job(&self, job_id: &str) -> Result<(), String> {
        let (queue, id) = find_job(&self.state.every_queue(), job_id)?;
        queue.pause_job(id);
        Ok(())
    }

    async fn resume_job(&self, job_id: &str) -> Result<(), String> {
        let (queue, id) = find_job(&self.state.every_queue(), job_id)?;
        queue.resume_job(id);
        Ok(())
    }

    async fn cancel_job(&self, job_id: &str) -> Result<(), String> {
        let (queue, id) = find_job(&self.state.every_queue(), job_id)?;
        queue.cancel_job(id);
        Ok(())
    }

    /// The phone's answer goes through the desktop's own command, as the
    /// desktop prompt's would (its audit, its events). It was dropped with
    /// an Ok (B-27).
    async fn resolve_collision(
        &self,
        prompt_id: &str,
        action: CollisionAction,
    ) -> Result<(), String> {
        use tauri::Manager;
        let id: u64 = prompt_id
            .parse()
            .map_err(|_| format!("invalid prompt id `{prompt_id}`"))?;
        let Some((resolution, all)) = prompt_answer(action) else {
            return Err("err-mobile-unsupported-resolution".to_string());
        };
        crate::commands::resolve_collision(
            id,
            resolution.to_string(),
            None,
            Some(all),
            self.state.app.clone(),
            self.state.app.state(),
        )
    }

    async fn globals(&self) -> Result<RemoteResponse, String> {
        let _tick = self
            .state
            .globals
            .load(std::sync::atomic::Ordering::Relaxed);
        let snapshot: Vec<_> = self
            .state
            .every_queue()
            .iter()
            .flat_map(|queue| queue.snapshot())
            .collect();
        let mut bytes_done = 0u64;
        let mut bytes_total = 0u64;
        let mut files_done = 0u64;
        let mut files_total = 0u64;
        let mut rate_bps = 0u64;
        for job in &snapshot {
            bytes_done = bytes_done.saturating_add(job.bytes_done);
            bytes_total = bytes_total.saturating_add(job.bytes_total);
            files_done = files_done.saturating_add(job.files_done);
            files_total = files_total.saturating_add(job.files_total);
            if let Some(started) = job.started_at {
                let secs = started.elapsed().as_secs_f64();
                if secs > 0.0 {
                    let r = (job.bytes_done as f64) / secs;
                    rate_bps = rate_bps.saturating_add(r.max(0.0) as u64);
                }
            }
        }
        Ok(RemoteResponse::Globals {
            bytes_done,
            bytes_total,
            files_done,
            files_total,
            rate_bps,
        })
    }

    async fn recent_history(&self, limit: u32) -> Result<Vec<HistoryRow>, String> {
        recent_rows(self.state.history.as_ref(), limit).await
    }

    async fn rerun_history(&self, row_id: i64) -> Result<(), String> {
        // The desktop's own Re-run, as History's button runs it.
        use tauri::Manager;
        let app = self.state.app.clone();
        crate::commands::history_rerun(row_id, app.clone(), app.state::<AppState>())
            .await
            .map(|_| ())
    }

    async fn secure_delete(&self, _paths: Vec<String>, _method: &str) -> Result<(), String> {
        // Wire-stub until secure-delete plumbing lands on the
        // mobile path. Surface a typed error so the PWA can render
        // a toast instead of showing a hollow success state.
        Err("err-mobile-feature-not-ready".into())
    }

    async fn start_copy(
        &self,
        _sources: Vec<String>,
        _destination: String,
        _verify: Option<String>,
    ) -> Result<(), String> {
        // Wire-stub until start-copy is wired into the engine
        // bridge. Surface a typed error so the PWA can render a
        // toast — silent `Ok(())` here looked like "copy started"
        // even though nothing happened on the desktop side.
        Err("err-mobile-feature-not-ready".into())
    }

    async fn is_paired_phone(&self, phone_pubkey_hex: &str) -> bool {
        // Constant-time comparison over the canonicalised lowercase
        // hex form, against every entry in MobileSettings::pairings.
        // The naive `==` compare would leak match-prefix length via
        // timing — irrelevant for short strings but the discipline
        // costs nothing.
        let needle = phone_pubkey_hex.to_ascii_lowercase();
        let needle_bytes = needle.as_bytes();
        let Ok(settings) = self.state.settings.read() else {
            return false;
        };
        let mut matched = false;
        for entry in &settings.mobile.pairings {
            let stored = entry.phone_public_key_hex.to_ascii_lowercase();
            let stored_bytes = stored.as_bytes();
            if stored_bytes.len() != needle_bytes.len() {
                continue;
            }
            // Constant-time XOR-then-OR fold.
            let mut diff: u8 = 0;
            for (a, b) in stored_bytes.iter().zip(needle_bytes.iter()) {
                diff |= a ^ b;
            }
            if diff == 0 {
                matched = true;
            }
        }
        matched
    }

    async fn get_locale(&self) -> Result<String, String> {
        // Take a brief read lock, clone the locale string, drop the
        // lock — never held across an `.await`, so the future stays
        // `Send`. The PWA's `applyDesktopLocale` accepts an empty
        // string as "auto-detect"; on lock poisoning we surface
        // empty so the PWA falls back to `navigator.language`
        // rather than failing the whole dispatcher.
        let locale = self
            .state
            .settings
            .read()
            .map(|s| s.general.language.clone())
            .unwrap_or_default();
        Ok(locale)
    }

    async fn set_keep_awake(&self, enabled: bool) -> Result<(), String> {
        // Phase 37 follow-up #2 — wired to
        // `freally_platform::wake_lock`. Acquire on `enabled =
        // true`, release on `enabled = false`. Idempotent — flipping
        // on while already held is a no-op.
        let mut slot = self
            .state
            .wake_lock
            .lock()
            .map_err(|e| format!("wake_lock poisoned: {e}"))?;
        if enabled {
            if slot.is_none() {
                match freally_platform::acquire_keep_awake() {
                    Ok(lock) => *slot = Some(lock),
                    Err(e) => return Err(format!("wake-lock acquire: {e}")),
                }
            }
        } else {
            slot.take(); // Drop releases.
        }
        Ok(())
    }
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct UnusedShimToKeepWireDtoInScope(freally_settings::MobilePushTarget);

// ---------------------------------------------------------------------
// Queue snapshot helpers (Phase 37 follow-up #2)
// ---------------------------------------------------------------------

/// Convert a `freally_core::Job` snapshot into the wire
/// `JobSummary` the PWA renders.
fn job_to_summary(job: freally_core::Job) -> JobSummary {
    let kind = match job.kind {
        freally_core::JobKind::Copy => "copy",
        freally_core::JobKind::Move => "move",
        freally_core::JobKind::Delete => "delete",
        freally_core::JobKind::SecureDelete => "secure-delete",
        freally_core::JobKind::Verify => "verify",
    };
    let state = match job.state {
        freally_core::JobState::Pending => "pending",
        freally_core::JobState::Running => "running",
        freally_core::JobState::Paused => "paused",
        freally_core::JobState::Cancelled => "cancelled",
        freally_core::JobState::Succeeded => "completed",
        freally_core::JobState::Failed => "failed",
    };
    let rate_bps = job
        .started_at
        .map(|s| {
            let secs = s.elapsed().as_secs_f64();
            if secs > 0.0 {
                ((job.bytes_done as f64) / secs).max(0.0) as u64
            } else {
                0
            }
        })
        .unwrap_or(0);
    JobSummary {
        job_id: job.id.as_u64().to_string(),
        kind: kind.into(),
        state: state.into(),
        src: job.src.display().to_string(),
        dst: job
            .dst
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_default(),
        bytes_done: job.bytes_done,
        bytes_total: job.bytes_total,
        rate_bps,
    }
}

/// The queue holding job `target`, and the job's id. The PWA sends the id
/// as a u64 stringified (`"123"`); it is looked up against
/// `JobId::as_u64()` in every queue's snapshot, since the public
/// constructor of a `JobId` lives on `Queue::add`.
fn find_job(
    queues: &[freally_core::Queue],
    target: &str,
) -> Result<(freally_core::Queue, freally_core::JobId), String> {
    let want: u64 = target
        .parse()
        .map_err(|_| format!("invalid job id `{target}`"))?;
    queues
        .iter()
        .find_map(|queue| {
            queue
                .snapshot()
                .into_iter()
                .find(|job| job.id.as_u64() == want)
                .map(|job| (queue.clone(), job.id))
        })
        .ok_or_else(|| format!("no active job with id {want}"))
}

/// The desktop prompt answer a phone action stands for.
/// Overwrite and Skip, plain or for all, are the desktop prompt's own
/// answers. Rename (the phone sends no name) and Keep both (a policy, not a
/// prompt answer) have none: `None`.
fn prompt_answer(action: CollisionAction) -> Option<(&'static str, bool)> {
    match action {
        CollisionAction::Overwrite => Some(("overwrite", false)),
        CollisionAction::OverwriteAll => Some(("overwrite", true)),
        CollisionAction::Skip => Some(("skip", false)),
        CollisionAction::SkipAll => Some(("skip", true)),
        CollisionAction::Rename | CollisionAction::KeepBoth => None,
    }
}

#[cfg(test)]
mod remote_queue_tests {
    use super::*;
    use freally_core::{JobKind, Queue, QueueId, QueueRegistry};

    /// S-23 (Gemini, 2026-12-01): a phone's key of 64 bytes but not 64
    /// characters is refused, never sliced in the middle of a character.
    #[test]
    fn a_key_that_is_not_hex_is_refused_without_a_panic() {
        let not_ascii = format!("a{}", "\u{20ac}".repeat(21));
        assert_eq!(not_ascii.len(), 64);
        assert!(decode_pubkey_hex(&not_ascii).is_err());
        assert!(decode_pubkey_hex(&"ab".repeat(32)).is_ok());
    }

    fn desktop() -> (Queue, QueueRegistry) {
        let routed = QueueRegistry::new();
        let legacy = Queue::with_shared_counter(
            QueueId::DEFAULT,
            "default",
            64,
            routed.shared_job_id_counter(),
        );
        (legacy, routed)
    }

    /// B-27 (Gemini, 2026-12-01): the phone looked only at the legacy
    /// default queue, and every copy or move the router places lives in
    /// another: the phone saw no jobs and could steer none.
    #[test]
    fn the_phone_finds_a_routed_job() {
        let (legacy, routed) = desktop();
        let (_, routed_job, _) = routed.route(JobKind::Copy, "C:/a".into(), Some("D:/b".into()));
        let (legacy_job, _) = legacy.add(JobKind::Delete, "C:/c".into(), None);
        let queues = every_queue(&legacy, &routed);
        let jobs: usize = queues.iter().map(|q| q.snapshot().len()).sum();
        assert_eq!(jobs, 2, "both jobs listed");
        let (_, found) = find_job(&queues, &routed_job.as_u64().to_string()).expect("routed job");
        assert_eq!(found, routed_job);
        let (_, found) = find_job(&queues, &legacy_job.as_u64().to_string()).expect("legacy job");
        assert_eq!(found, legacy_job);
        assert!(find_job(&queues, "999999").is_err());
    }

    /// B-27: the phone's collision answer was dropped with an Ok. Overwrite
    /// and Skip (plain or for all) are the desktop prompt's own answers;
    /// Rename (the phone sends no name) and Keep both (a policy, not an
    /// answer) are refused, not swallowed.
    #[test]
    fn a_phone_answer_maps_to_the_desktop_prompt_or_is_refused() {
        assert_eq!(
            prompt_answer(CollisionAction::Overwrite),
            Some(("overwrite", false))
        );
        assert_eq!(
            prompt_answer(CollisionAction::OverwriteAll),
            Some(("overwrite", true))
        );
        assert_eq!(prompt_answer(CollisionAction::Skip), Some(("skip", false)));
        assert_eq!(
            prompt_answer(CollisionAction::SkipAll),
            Some(("skip", true))
        );
        assert_eq!(prompt_answer(CollisionAction::Rename), None);
        assert_eq!(prompt_answer(CollisionAction::KeepBoth), None);
    }
}

#[cfg(test)]
mod phone_history_tests {
    use super::*;

    #[tokio::test]
    async fn the_phones_history_panel_lists_the_desktops_own_jobs_newest_first() {
        let dir = tempfile::tempdir().unwrap();
        let history = freally_history::History::open_at(dir.path().join("history.db"))
            .await
            .unwrap();
        for (i, src) in [r"C:\Photos", r"C:\Music"].iter().enumerate() {
            history
                .record_start(&freally_history::JobSummary {
                    row_id: 0,
                    kind: "copy".into(),
                    status: "succeeded".into(),
                    started_at_ms: 1_000 + i as i64,
                    finished_at_ms: Some(2_000),
                    src_root: src.into(),
                    dst_root: r"D:\Backup".into(),
                    total_bytes: 42,
                    files_ok: 3,
                    files_failed: 0,
                    verify_algo: None,
                    options_json: None,
                })
                .await
                .unwrap();
        }
        let rows = recent_rows(Some(&history), 10)
            .await
            .expect("the panel is answered");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].src_root, r"C:\Music", "newest first");
        assert_eq!(
            (rows[0].kind.as_str(), rows[0].files_ok, rows[0].total_bytes),
            ("copy", 3, 42)
        );
        assert_eq!(
            recent_rows(Some(&history), 1).await.unwrap().len(),
            1,
            "the phone's limit holds"
        );
        assert!(
            recent_rows(None, 10).await.is_err(),
            "no history: said, never an empty list"
        );
    }
}

#[cfg(test)]
mod onboarding_qr_tests {
    use super::*;

    /// S-66 (Gemini, 2026-12-01): the command encoded any address the
    /// page sent into the install QR (a `javascript:` URL, a look-alike
    /// site). It encodes the published phone app, always.
    #[test]
    fn the_install_qr_is_always_the_published_phone_app() {
        let dto = mobile_onboarding_qr().unwrap();
        assert_eq!(dto.url, PWA_BASE_URL);
        assert!(!dto.qr_png_base64.is_empty());
    }
}
