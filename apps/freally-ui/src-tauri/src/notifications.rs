//! Phase 49q — job-lifecycle notifications.
//!
//! Fans a [`JobNotification`] out to the configured server webhooks
//! (Phase 48 [`WebhookSink`]) when a backup/job completes or fails, gated
//! by the user's [`NotificationSettings`](freally_settings::NotificationSettings)
//! on-success / on-failure toggles. Best-effort: each sink delivers in its
//! own task and one failure never blocks the job or the other sinks.
//!
//! Destinations reuse the server-mode webhook list ([`ServerSettings::webhooks`])
//! so the user configures webhooks in one place; these notifications just
//! add the engine-job lifecycle as a trigger.

use freally_server::{JobNotification, PushoverCreds, WebhookSink, WebhookTarget};
use freally_settings::WebhookSettings;

use crate::state::AppState;

/// Map a persisted [`WebhookSettings`] to a [`WebhookSink`], or `None` if
/// the target string is unrecognised.
fn webhook_sink(s: &WebhookSettings) -> Option<WebhookSink> {
    let target = match s.target.as_str() {
        "slack" => WebhookTarget::Slack,
        "discord" => WebhookTarget::Discord,
        "ntfy" => WebhookTarget::Ntfy,
        "pushover" => WebhookTarget::Pushover,
        _ => return None,
    };
    let pushover = (target == WebhookTarget::Pushover).then(|| PushoverCreds {
        token: s.pushover_token.clone(),
        user: s.pushover_user.clone(),
    });
    Some(WebhookSink {
        target,
        url: s.url.clone(),
        pushover,
    })
}

/// Deliver `event` to every sink concurrently, best-effort. A sink failure
/// is logged (host + category only, never the secret URL), never propagated.
pub(crate) async fn deliver_all(sinks: Vec<WebhookSink>, event: JobNotification) {
    if sinks.is_empty() {
        return;
    }
    // Bounded, and never redirected: a webhook answers where it was asked,
    // and a redirect could steer the POST (secrets in its body) to an
    // internal address (Gemini's review, S-22).
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap_or_else(|_| reqwest::Client::new());
    let mut tasks = Vec::with_capacity(sinks.len());
    for sink in sinks {
        let client = client.clone();
        let event = event.clone();
        tasks.push(tokio::spawn(async move {
            if let Err(e) = sink.deliver(&client, &event).await {
                tracing::warn!(error = %e, "notification webhook delivery failed");
            }
        }));
    }
    for t in tasks {
        let _ = t.await;
    }
}

/// Fire `event` to the configured server webhooks IF the matching
/// on-success / on-failure toggle is set. Reads the live settings.
pub(crate) async fn dispatch(state: &AppState, event: JobNotification) {
    let settings = state.settings_snapshot();
    let gated = if event.ok {
        settings.notifications.on_success
    } else {
        settings.notifications.on_failure
    };
    if !gated {
        return;
    }
    let sinks: Vec<WebhookSink> = settings
        .server
        .webhooks
        .iter()
        .filter_map(webhook_sink)
        .collect();
    push_all(&settings, &event).await;
    deliver_all(sinks, event).await;
}

/// Phase 49q — fan the same notification out to every paired mobile
/// device that has a push target.
///
/// Phase 37 shipped the whole push stack (APNs / FCM signers, the
/// dispatcher, per-pairing targets) and Settings → Mobile could send a
/// *test* push, but nothing ever pushed a real job outcome: backup
/// completion only reached server webhooks. A user who paired a phone
/// specifically to be told when a long transfer finished got nothing.
///
/// Best-effort and never fatal: a device with no target is skipped, an
/// unconfigured signer or a provider rejection is logged. A failed push
/// must not affect the job it is reporting on.
async fn push_all(settings: &freally_settings::Settings, event: &JobNotification) {
    use freally_mobile::{NotifyDispatcher, PushPayload, PushTarget};

    // One dispatcher per provider, kept between jobs, and every device at
    // once: each device was signed and connected afresh, one after another
    // (Gemini's review, O-23).
    let mut sends = tokio::task::JoinSet::new();
    for pairing in &settings.mobile.pairings {
        let Some(target) = pairing.push_target.clone() else {
            continue;
        };
        let target = match target {
            freally_settings::MobilePushTarget::Apns { token } => PushTarget::Apns { token },
            freally_settings::MobilePushTarget::Fcm { token } => PushTarget::Fcm { token },
            freally_settings::MobilePushTarget::StubEndpoint { url } => {
                PushTarget::StubEndpoint { url }
            }
        };
        let dispatcher = match dispatcher_for(&target, &settings.mobile) {
            Ok(d) => d,
            Err(e) => {
                tracing::debug!(error = %e, "skipping push: signer unavailable");
                continue;
            }
        };
        let payload = PushPayload {
            title: event.title.clone(),
            body: event.body.clone(),
            icon: None,
            deep_link: None,
        };
        sends.spawn(async move {
            if let Err(e) = dispatcher.send(&target, &payload).await {
                tracing::debug!(error = %e, "push delivery failed");
            }
        });
    }
    while sends.join_next().await.is_some() {}
}

/// Which provider a kept dispatcher is for, and a fingerprint of the
/// credentials it was built from: changed credentials get a new one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum DispatcherKey {
    Apns(u64),
    Fcm(u64),
    Stub,
}

/// Dispatchers kept between notifications, so FCM's OAuth token and the
/// HTTP client's connections live on (Gemini's review, O-23). A handful
/// at most; emptied if it ever passes eight.
static DISPATCHERS: std::sync::LazyLock<
    std::sync::Mutex<
        std::collections::HashMap<DispatcherKey, std::sync::Arc<freally_mobile::HttpDispatcher>>,
    >,
> = std::sync::LazyLock::new(Default::default);

/// The kept dispatcher for `target`'s provider, built on first use.
fn dispatcher_for(
    target: &freally_mobile::PushTarget,
    mobile: &freally_settings::MobileSettings,
) -> Result<std::sync::Arc<freally_mobile::HttpDispatcher>, String> {
    use freally_mobile::{HttpDispatcher, PushTarget};
    use std::hash::{Hash, Hasher};

    let fingerprint = |parts: &[&str]| {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        parts.hash(&mut h);
        h.finish()
    };
    let key = match target {
        PushTarget::Apns { .. } => DispatcherKey::Apns(fingerprint(&[
            mobile.apns_team_id.as_str(),
            mobile.apns_key_id.as_str(),
            mobile.apns_bundle_id.as_str(),
            mobile.apns_p8_pem.as_str(),
        ])),
        PushTarget::Fcm { .. } => {
            DispatcherKey::Fcm(fingerprint(&[mobile.fcm_service_account_json.as_str()]))
        }
        PushTarget::StubEndpoint { .. } => DispatcherKey::Stub,
    };
    let mut kept = DISPATCHERS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(d) = kept.get(&key) {
        return Ok(d.clone());
    }
    let dispatcher = match crate::mobile_commands::build_signer_for(target, mobile)? {
        Some(signer) => HttpDispatcher::new().with_signer(signer),
        None => HttpDispatcher::new(),
    };
    if kept.len() >= 8 {
        kept.clear();
    }
    let d = std::sync::Arc::new(dispatcher);
    kept.insert(key, d.clone());
    Ok(d)
}

/// `notifications_test` — send a test notification to the configured
/// webhooks now, ignoring the on-success/on-failure gates, so the user can
/// verify their destinations from Settings. Returns the number of sinks
/// attempted.
#[tauri::command]
pub async fn notifications_test(state: tauri::State<'_, AppState>) -> Result<usize, String> {
    let sinks: Vec<WebhookSink> = state
        .settings_snapshot()
        .server
        .webhooks
        .iter()
        .filter_map(webhook_sink)
        .collect();
    let n = sinks.len();
    deliver_all(
        sinks,
        JobNotification {
            kind: "test".into(),
            title: "Freally File Manager".into(),
            body: "Test notification".into(),
            ok: true,
        },
    )
    .await;
    Ok(n)
}

/// Wire shape for [`freally_settings::NotificationSettings`].
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationSettingsDto {
    pub on_success: bool,
    pub on_failure: bool,
}

/// Read the notification toggles.
#[tauri::command]
pub fn notifications_get(state: tauri::State<'_, AppState>) -> NotificationSettingsDto {
    let n = state.settings_snapshot().notifications;
    NotificationSettingsDto {
        on_success: n.on_success,
        on_failure: n.on_failure,
    }
}

/// Set + persist the notification toggles.
#[tauri::command]
pub fn notifications_set(
    on_success: bool,
    on_failure: bool,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let mut guard = state.settings.write().map_err(|e| e.to_string())?;
    guard.notifications.on_success = on_success;
    guard.notifications.on_failure = on_failure;
    let path = state.settings_path.as_path();
    if path.as_os_str().is_empty() {
        return Ok(()); // tests use an empty path; skip persistence
    }
    guard
        .save_to(path)
        .map_err(|e| format!("save settings: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// O-23 (Gemini, 2026-12-01): every job built a new signer and HTTP
    /// client for each paired device, so FCM fetched a fresh OAuth token
    /// and each push opened a new TLS connection, one device after
    /// another. A dispatcher is kept per provider and credentials, and a
    /// job's pushes go out together.
    #[test]
    fn a_dispatcher_is_kept_between_pushes() {
        let mobile = freally_settings::MobileSettings::default();
        let stub = freally_mobile::PushTarget::StubEndpoint {
            url: "http://127.0.0.1:9/push".into(),
        };
        let a = dispatcher_for(&stub, &mobile).unwrap();
        let b = dispatcher_for(&stub, &mobile).unwrap();
        assert!(std::sync::Arc::ptr_eq(&a, &b));

        let all = include_str!("notifications.rs");
        let code: String = all[..all.find("mod tests {").unwrap()]
            .split_whitespace()
            .collect();
        assert!(
            code.contains("JoinSet::new()")
                && !code.contains(
                    "HttpDispatcher::new().with_signer(s),None=>HttpDispatcher::new(),};letpayload"
                )
        );
    }

    fn settings(target: &str) -> WebhookSettings {
        WebhookSettings {
            target: target.into(),
            url: "https://hooks.example/x".into(),
            pushover_token: "tok".into(),
            pushover_user: "usr".into(),
        }
    }

    #[test]
    fn webhook_sink_maps_known_targets() {
        assert_eq!(
            webhook_sink(&settings("slack")).unwrap().target,
            WebhookTarget::Slack
        );
        assert_eq!(
            webhook_sink(&settings("discord")).unwrap().target,
            WebhookTarget::Discord
        );
        assert_eq!(
            webhook_sink(&settings("ntfy")).unwrap().target,
            WebhookTarget::Ntfy
        );
    }

    #[test]
    fn pushover_carries_creds_others_dont() {
        let p = webhook_sink(&settings("pushover")).unwrap();
        assert_eq!(p.target, WebhookTarget::Pushover);
        let creds = p.pushover.unwrap();
        assert_eq!(creds.token, "tok");
        assert_eq!(creds.user, "usr");
        assert!(webhook_sink(&settings("slack")).unwrap().pushover.is_none());
    }

    #[test]
    fn unknown_target_is_rejected() {
        assert!(webhook_sink(&settings("carrier-pigeon")).is_none());
    }
}
