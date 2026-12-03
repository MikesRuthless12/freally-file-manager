//! Phase 48 — Tauri IPC commands for the Settings → Server panel.
//!
//! The actual server lives in `freally-server`; the Tauri shell's job
//! here is lifecycle (start / stop on the panel's Start / Stop control)
//! and reporting (running? bound address? `/metrics` URL). The persisted
//! `ServerSettings` round-trips through `settings.toml` with the rest of
//! the settings (the panel edits it via the standard `update_settings`
//! flow); these commands read that saved config when the user clicks
//! Start. Mirrors the Phase 39 `recovery_commands` registry shape.

use std::path::PathBuf;
use std::sync::Arc;

use freally_server::{AuthMode, Protocol, ServerConfig, ServerHandle, serve};
use serde::Serialize;
use tokio::sync::Mutex;

use crate::state::AppState;

/// Shared registry holding the live `ServerHandle` while the user has a
/// server running from Settings → Server. `None` when stopped. A
/// `tokio::sync::Mutex` (not `std::sync`) because the start / stop
/// commands hold it across the `serve().await` / `shutdown().await`
/// suspension points.
#[derive(Clone, Default)]
pub struct ServerRegistry {
    pub inner: Arc<Mutex<Option<ServerHandle>>>,
    /// Phase 49q — the OTLP exporter guard for the running server.
    ///
    /// Held for exactly as long as the server runs: dropping it flushes
    /// pending spans and shuts the exporter's runtime down, so it must
    /// not be a local in `server_start`.
    pub otel: Arc<Mutex<Option<freally_server::OtelGuard>>>,
}

impl ServerRegistry {
    pub fn new() -> Self {
        Self::default()
    }
}

/// Status snapshot the Settings panel renders. `metrics_url` is set only
/// while running with an HTTP-family protocol (WebDAV / HTTP) enabled —
/// the `/metrics` endpoint shares that listener; SFTP / S3 have no scrape
/// surface.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerStatusDto {
    pub running: bool,
    /// The socket the listener actually bound to (reflects the
    /// OS-assigned port when the config used `:0`). `None` when stopped.
    pub bound_addr: Option<String>,
    /// `http://<addr>/metrics` when running with WebDAV / HTTP on.
    pub metrics_url: Option<String>,
}

impl ServerStatusDto {
    fn stopped() -> Self {
        Self {
            running: false,
            bound_addr: None,
            metrics_url: None,
        }
    }
}

/// Build a live [`ServerConfig`] from the persisted [`ServerSettings`].
fn build_config(s: &freally_settings::ServerSettings) -> ServerConfig {
    let mut protocols = Vec::new();
    if s.webdav {
        protocols.push(Protocol::WebDav);
    }
    if s.http {
        protocols.push(Protocol::Http);
    }
    if s.s3 {
        protocols.push(Protocol::S3);
    }
    if s.sftp {
        protocols.push(Protocol::Sftp);
    }

    let auth = match s.auth.mode.as_str() {
        "bearer" => AuthMode::Bearer {
            token: s.auth.token.clone(),
        },
        "basic" => AuthMode::Basic {
            user: s.auth.user.clone(),
            password: s.auth.password.clone(),
        },
        "none" | "" => AuthMode::None,
        // A mode this app does not know fails closed: a sign-in with no
        // secret, which admits no one (Gemini's review, S-20). It fell back
        // to no sign-in at all.
        _ => AuthMode::Bearer {
            token: String::new(),
        },
    };

    // Empty root → the process working directory, matching
    // `ServerConfig::default`'s `"."`.
    let root = if s.root.trim().is_empty() {
        PathBuf::from(".")
    } else {
        PathBuf::from(&s.root)
    };

    ServerConfig {
        bind_addr: s.bind_addr.clone(),
        protocols,
        auth,
        root,
        readonly: s.readonly,
    }
}

/// Snapshot a live handle into the wire DTO.
fn status_from_handle(handle: &ServerHandle) -> ServerStatusDto {
    let addr = handle.local_addr();
    let http_family = handle.config().protocols.iter().any(|p| p.is_http_family());
    ServerStatusDto {
        running: handle.is_running(),
        bound_addr: Some(addr.to_string()),
        metrics_url: http_family.then(|| format!("http://{addr}/metrics")),
    }
}

/// `server_status` — read-only snapshot for the Settings panel.
#[tauri::command]
pub async fn server_status(state: tauri::State<'_, AppState>) -> Result<ServerStatusDto, String> {
    let lock = state.server.inner.lock().await;
    Ok(match lock.as_ref() {
        Some(handle) => status_from_handle(handle),
        None => ServerStatusDto::stopped(),
    })
}

/// `server_start` — build a [`ServerConfig`] from the saved
/// [`ServerSettings`], `serve()` it, and stash the handle. Any prior
/// handle is torn down first so a config change takes effect. Returns
/// the bound address (via the status DTO) or the server error's stable
/// Fluent key (`err-server-*`) so the frontend toast can localize it.
#[tauri::command]
pub async fn server_start(state: tauri::State<'_, AppState>) -> Result<ServerStatusDto, String> {
    let settings = state.settings_snapshot().server.clone();
    let config = build_config(&settings);

    let mut lock = state.server.inner.lock().await;
    // Tear down anything already running so a restart picks up the new
    // config (bind address, protocols, auth, root, read-only).
    if let Some(handle) = lock.take() {
        handle.shutdown().await;
    }

    // Phase 49q — close the GUI-serve telemetry gap. `ServerSettings`
    // has carried `otel_endpoint` since Phase 48 and the Settings pane
    // has always shown it, but only the CLI's `serve` ever called
    // `install_otel`. Starting the server from the GUI therefore
    // exported nothing, silently, no matter what the user configured.
    //
    // A telemetry failure must never stop the file server: an
    // unreachable collector is logged and the server still serves.
    let otel_guard = if settings.otel_endpoint.trim().is_empty() {
        None
    } else {
        match freally_server::install_otel(&freally_server::OtelConfig {
            endpoint: settings.otel_endpoint.clone(),
            enabled: true,
        }) {
            Ok(guard) => Some(guard),
            Err(e) => {
                tracing::warn!(
                    error = %e,
                    "OTel exporter unavailable; serving without trace export"
                );
                None
            }
        }
    };

    let handle = serve(config)
        .await
        .map_err(|e| e.localized_key().to_string())?;
    let status = status_from_handle(&handle);
    *lock = Some(handle);
    // Replacing the previous guard drops it, which flushes the old
    // exporter — do it only once the new server is actually up.
    let old = std::mem::replace(&mut *state.server.otel.lock().await, otel_guard);
    drop_off_thread(old).await;
    Ok(status)
}

/// `server_stop` — take the live handle and drain it. Idempotent: a
/// stop with nothing running just reports stopped.
#[tauri::command]
pub async fn server_stop(state: tauri::State<'_, AppState>) -> Result<ServerStatusDto, String> {
    let mut lock = state.server.inner.lock().await;
    if let Some(handle) = lock.take() {
        handle.shutdown().await;
    }
    // Drop after the server drains so in-flight spans still export.
    let old = state.server.otel.lock().await.take();
    drop_off_thread(old).await;
    Ok(ServerStatusDto::stopped())
}

/// Drop an OTel guard on the blocking pool: its drop flushes the spans it
/// still holds over HTTP, up to the exporter's timeout, and it did so on
/// this async worker (Gemini's review, O-21).
async fn drop_off_thread(guard: Option<freally_server::OtelGuard>) {
    if let Some(guard) = guard {
        let _ = tauri::async_runtime::spawn_blocking(move || drop(guard)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_config_maps_protocols_and_auth() {
        let s = freally_settings::ServerSettings {
            webdav: true,
            http: false,
            s3: false,
            sftp: false,
            bind_addr: "127.0.0.1:0".to_string(),
            root: String::new(),
            readonly: true,
            auth: freally_settings::ServerAuthSettings {
                mode: "bearer".to_string(),
                token: "tok".to_string(),
                ..Default::default()
            },
            otel_endpoint: String::new(),
            webhooks: Vec::new(),
        };
        let cfg = build_config(&s);
        assert_eq!(cfg.protocols, vec![Protocol::WebDav]);
        assert!(cfg.readonly);
        assert_eq!(cfg.root, PathBuf::from("."));
        assert!(matches!(cfg.auth, AuthMode::Bearer { token } if token == "tok"));
    }

    /// S-20 (Gemini, 2026-12-01): an auth mode the app does not know fails
    /// closed, a sign-in with no secret that admits no one; it fell back to no
    /// sign-in at all.
    #[test]
    fn build_config_unknown_auth_fails_closed() {
        let s = freally_settings::ServerSettings {
            auth: freally_settings::ServerAuthSettings {
                mode: "garbage".to_string(),
                ..Default::default()
            },
            root: "/srv".to_string(),
            ..Default::default()
        };
        let cfg = build_config(&s);
        assert!(!matches!(cfg.auth, AuthMode::None));
        assert!(cfg.auth.secret_missing(), "admits no one");
        assert!(cfg.protocols.is_empty());
        assert_eq!(cfg.root, PathBuf::from("/srv"));
    }
}
