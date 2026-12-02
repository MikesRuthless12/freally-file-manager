//! Phase 32 — backend descriptors + the `make_operator` factory.

use serde::{Deserialize, Serialize};

use crate::error::BackendError;

/// One configured remote: a stable user-facing name + the typed
/// [`BackendKind`] + the kind-specific [`BackendConfig`]. Secrets do
/// not live here — they're stored in the OS keychain under
/// `freally-cloud/<name>` via [`crate::credentials::Credentials`].
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Backend {
    pub name: String,
    pub kind: BackendKind,
    #[serde(default)]
    pub config: BackendConfig,
}

/// Twelve top-level backends Freally File Manager surfaces in the Add-backend
/// wizard. The string identifiers in the `wire` attribute are stable
/// — they round-trip through TOML and the IPC `BackendDto`.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "kebab-case")]
pub enum BackendKind {
    S3,
    R2,
    B2,
    AzureBlob,
    Gcs,
    Onedrive,
    GoogleDrive,
    Dropbox,
    Webdav,
    Sftp,
    Ftp,
    LocalFs,
}

impl BackendKind {
    /// Stable wire string used by IPC + the Phase 32 Fluent
    /// `backend-*` keys. Mirrored exactly by the `serde(rename_all =
    /// "kebab-case")` derive — kept as a separate `&'static str`
    /// helper because the enum's `Display` would otherwise carry the
    /// debug formatter.
    pub fn wire(&self) -> &'static str {
        match self {
            BackendKind::S3 => "s3",
            BackendKind::R2 => "r2",
            BackendKind::B2 => "b2",
            BackendKind::AzureBlob => "azure-blob",
            BackendKind::Gcs => "gcs",
            BackendKind::Onedrive => "onedrive",
            BackendKind::GoogleDrive => "google-drive",
            BackendKind::Dropbox => "dropbox",
            BackendKind::Webdav => "webdav",
            BackendKind::Sftp => "sftp",
            BackendKind::Ftp => "ftp",
            BackendKind::LocalFs => "local-fs",
        }
    }

    /// Fluent display key for the picker (`backend-s3`, etc).
    pub fn fluent_key(&self) -> &'static str {
        match self {
            BackendKind::S3 => "backend-s3",
            BackendKind::R2 => "backend-r2",
            BackendKind::B2 => "backend-b2",
            BackendKind::AzureBlob => "backend-azure-blob",
            BackendKind::Gcs => "backend-gcs",
            BackendKind::Onedrive => "backend-onedrive",
            BackendKind::GoogleDrive => "backend-google-drive",
            BackendKind::Dropbox => "backend-dropbox",
            BackendKind::Webdav => "backend-webdav",
            BackendKind::Sftp => "backend-sftp",
            BackendKind::Ftp => "backend-ftp",
            BackendKind::LocalFs => "backend-local-fs",
        }
    }

    /// All twelve kinds in a stable display order. Used by the
    /// Add-backend wizard's combo box and by the smoke test's parity
    /// scan.
    pub const fn all() -> &'static [BackendKind] {
        &[
            BackendKind::S3,
            BackendKind::R2,
            BackendKind::B2,
            BackendKind::AzureBlob,
            BackendKind::Gcs,
            BackendKind::Onedrive,
            BackendKind::GoogleDrive,
            BackendKind::Dropbox,
            BackendKind::Webdav,
            BackendKind::Sftp,
            BackendKind::Ftp,
            BackendKind::LocalFs,
        ]
    }

    /// Whether [`make_operator`] can successfully build an operator
    /// for this kind in the current build. Phase 32f flipped SFTP
    /// from "config-only" to "supported via custom russh backend"
    /// — SFTP now bypasses OpenDAL (whose `services-sftp` driver
    /// pulls the GPL/Windows-broken `openssh` crate) and uses
    /// [`crate::SftpTarget`] instead. Because that path isn't an
    /// opendal operator, `make_operator` still returns
    /// `BackendError::BackendNotEnabled { kind: "sftp" }` for
    /// `Sftp` — the caller uses [`crate::make_target`] instead
    /// to resolve either an opendal-backed or an
    /// SFTP-native `CopyTarget` by kind.
    pub fn is_enabled(&self) -> bool {
        true
    }
}

/// Per-kind config. The variants intentionally don't share fields
/// because S3's `region` has no meaning to a `WebDAV` endpoint and
/// vice versa — keeping the data model tagged stops the UI from
/// rendering the wrong inputs.
///
/// Secrets (S3 secret access key, SFTP password, etc.) live in the
/// keychain, never in `BackendConfig`. The wizard collects them once
/// and stores them via [`crate::credentials::Credentials::store`];
/// `make_operator` reads them back at operator-build time.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum BackendConfig {
    LocalFs(LocalFsConfig),
    S3(S3Config),
    R2(S3Config),
    B2(S3Config),
    AzureBlob(AzureBlobConfig),
    Gcs(GcsConfig),
    Onedrive(OAuthConfig),
    GoogleDrive(OAuthConfig),
    Dropbox(OAuthConfig),
    Webdav(WebdavConfig),
    Sftp(SftpConfig),
    Ftp(FtpConfig),
    /// Sentinel used when a `Backend` is constructed without a config
    /// — only legal during a TOML round-trip on a partially-populated
    /// row from older builds. `make_operator` rejects it.
    #[default]
    Empty,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LocalFsConfig {
    /// Absolute path the operator's `/` resolves to.
    pub root: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct S3Config {
    pub bucket: String,
    /// Region name — required by the AWS S3 driver, ignored by
    /// custom-endpoint backends like R2 / B2 but still stored for
    /// display.
    pub region: String,
    /// Optional custom endpoint URL; set for R2 / B2 / MinIO /
    /// LocalStack. Empty string = use the AWS default endpoint for
    /// the configured `region`.
    #[serde(default)]
    pub endpoint: String,
    /// Optional prefix prepended to every key. Empty = bucket root.
    #[serde(default)]
    pub root: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AzureBlobConfig {
    pub container: String,
    pub account_name: String,
    /// Optional custom endpoint URL; defaults to
    /// `https://<account>.blob.core.windows.net`.
    #[serde(default)]
    pub endpoint: String,
    #[serde(default)]
    pub root: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GcsConfig {
    pub bucket: String,
    /// Optional service-account email; the OAuth token itself sits in
    /// the keychain under the backend's secret slot.
    #[serde(default)]
    pub service_account: String,
    #[serde(default)]
    pub root: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OAuthConfig {
    /// OAuth client identifier — the secret half lives in the
    /// keychain.
    pub client_id: String,
    #[serde(default)]
    pub root: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WebdavConfig {
    pub endpoint: String,
    pub username: String,
    #[serde(default)]
    pub root: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SftpConfig {
    pub host: String,
    #[serde(default = "default_sftp_port")]
    pub port: u16,
    pub username: String,
    #[serde(default)]
    pub root: String,
    /// Phase 32h — path to an OpenSSH-format `known_hosts` file.
    /// When non-empty, the SFTP handshake pins the server key
    /// against entries matching `(host, port)` in this file;
    /// missing entries + mismatches surface as an auth error.
    ///
    /// When empty the handshake **fails closed** — it does not trust
    /// on first use, which is what this used to promise. Accepting an
    /// unknown key is the exact MITM a host-key check exists to stop,
    /// so an unset path means "not configured", not "trust anything".
    #[serde(default)]
    pub known_hosts_path: String,
}

fn default_sftp_port() -> u16 {
    22
}

/// FTP backend config.
///
/// **Phase 32h security limitation — system trust only.** OpenDAL
/// 0.54's `services-ftp` driver does not yet expose a TLS hook
/// for pinning server trust against a custom CA bundle, so the
/// FTPS handshake [`make_operator`] builds always relies on the
/// OS root certificate store. On corporate networks where IT has
/// pushed an MITM root certificate, the handshake will succeed
/// against the on-path inspector and the user's FTP password is
/// captured in cleartext from the inspector's perspective. Phase
/// 32i is tracked to either:
///
/// - Bypass OpenDAL's FTP driver with a custom `CopyTarget` impl
///   (mirroring the SFTP-via-russh approach in
///   [`crate::SftpTarget`]) that wires a `rustls::ClientConfig`
///   built from a user-supplied `RootCertStore`, OR
/// - Contribute an upstream `tls_config` hook to the
///   `services-ftp` builder.
///
/// Until that lands, deployments where corporate-MITM is a
/// concern should use SFTP (which already pins via
/// [`SftpConfig::known_hosts_path`]) or one of the S3-class
/// backends (which use `reqwest` + `rustls` directly and are not
/// affected). The IPC `cloud_commands::add_backend` surface
/// exposes this limitation in the FTP wizard's UI string.
///
/// # Phase 42 follow-up — `ca_bundle_path`
///
/// The [`ca_bundle_path`](Self::ca_bundle_path) field is plumbed
/// through the wizard / TOML / wire format so the persisted
/// config is forward-compatible: a future Phase 32i (either a
/// custom FTPS target mirroring [`crate::SftpTarget`] or an
/// upstream OpenDAL `tls_config` hook) can consume the path
/// without forcing a settings-file migration.
///
/// As of Phase 42 the field is **validated but not yet
/// honoured** by [`make_operator`]: rustls (which `suppaftp`
/// uses) does not consult `SSL_CERT_FILE`, and mutating process
/// env mid-flight requires `unsafe` under Rust 2024 — this
/// crate is `forbid(unsafe_code)` by policy. The validation
/// (file-exists pre-check) keeps the user from persisting a
/// dangling path that silently no-ops; the actual trust override
/// lands with Phase 32i.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FtpConfig {
    pub host: String,
    #[serde(default = "default_ftp_port")]
    pub port: u16,
    pub username: String,
    #[serde(default)]
    pub root: String,
    /// Phase 42 — optional path to a PEM-encoded CA bundle the
    /// FTPS handshake should use *in addition to* the system
    /// trust store. Best-effort hook — see the type's doc-comment
    /// for the full caveat list.
    #[serde(default)]
    pub ca_bundle_path: Option<std::path::PathBuf>,
}

fn default_ftp_port() -> u16 {
    21
}

/// Build a configured [`opendal::Operator`] from a [`Backend`] +
/// (optionally) a previously-loaded credential bundle.
///
/// `secret` semantics:
/// - `Some` — apply the supplied secret to the relevant operator
///   builder fields (`access_key_id` / `secret_access_key` for S3,
///   etc.). The caller usually retrieves it from
///   [`crate::credentials::Credentials::load`] keyed on the
///   backend's name.
/// - `None` — let opendal pull defaults from the environment
///   (`AWS_ACCESS_KEY_ID` / instance metadata) where supported.
pub fn make_operator(
    backend: &Backend,
    secret: Option<&str>,
) -> Result<opendal::Operator, BackendError> {
    match &backend.config {
        BackendConfig::LocalFs(cfg) => {
            if cfg.root.is_empty() {
                return Err(BackendError::InvalidConfig(
                    "local-fs backend requires a non-empty root path".into(),
                ));
            }
            let builder = opendal::services::Fs::default().root(&cfg.root);
            Ok(opendal::Operator::new(builder)?)
        }
        BackendConfig::S3(cfg) | BackendConfig::R2(cfg) | BackendConfig::B2(cfg) => {
            if cfg.bucket.is_empty() {
                return Err(BackendError::InvalidConfig(
                    "s3-class backend requires a non-empty bucket".into(),
                ));
            }
            let mut builder = opendal::services::S3::default().bucket(&cfg.bucket);
            if !cfg.region.is_empty() {
                builder = builder.region(&cfg.region);
            }
            if !cfg.endpoint.is_empty() {
                builder = builder.endpoint(&cfg.endpoint);
            }
            if !cfg.root.is_empty() {
                builder = builder.root(&cfg.root);
            }
            // Secret format: "<access_key>\n<secret_key>" — the
            // wizard packs both halves into the keychain entry under
            // the same backend name. Phase 32b adds session-token
            // support for STS-issued credentials.
            if let Some(s) = secret {
                if let Some((ak, sk)) = s.split_once('\n') {
                    builder = builder
                        .access_key_id(ak.trim())
                        .secret_access_key(sk.trim());
                } else {
                    return Err(BackendError::InvalidConfig(
                        "s3 secret bundle must be `<access_key>\\n<secret_key>`".into(),
                    ));
                }
            }
            Ok(opendal::Operator::new(builder)?)
        }
        BackendConfig::AzureBlob(cfg) => {
            if cfg.container.is_empty() || cfg.account_name.is_empty() {
                return Err(BackendError::InvalidConfig(
                    "azure-blob backend requires container + account_name".into(),
                ));
            }
            // An Azure storage account name is 3 to 24 lowercase letters
            // and digits. It went into the endpoint's host as typed, so
            // `evil.example/x?` or `a@b` aimed the requests, and the
            // account key, somewhere else (Gemini's review, S-60).
            let name = &cfg.account_name;
            if !(3..=24).contains(&name.len())
                || !name
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            {
                return Err(BackendError::InvalidConfig(format!(
                    "`{name}` is not an Azure storage account name (3 to 24 lowercase letters and digits)"
                )));
            }
            // Azure Storage's builder refuses to build without an
            // endpoint. Synthesize the canonical public URL from
            // account_name when the user didn't supply one
            // (the common case — custom endpoints are for
            // Azurite / sovereign clouds / private-link setups).
            let default_endpoint = format!("https://{}.blob.core.windows.net", cfg.account_name);
            let endpoint = if cfg.endpoint.is_empty() {
                default_endpoint.as_str()
            } else {
                cfg.endpoint.as_str()
            };
            let mut builder = opendal::services::Azblob::default()
                .container(&cfg.container)
                .account_name(&cfg.account_name)
                .endpoint(endpoint);
            if !cfg.root.is_empty() {
                builder = builder.root(&cfg.root);
            }
            if let Some(s) = secret {
                // Azure Storage uses one shared key at a time.
                builder = builder.account_key(s);
            }
            Ok(opendal::Operator::new(builder)?)
        }
        BackendConfig::Gcs(cfg) => {
            if cfg.bucket.is_empty() {
                return Err(BackendError::InvalidConfig(
                    "gcs backend requires a bucket".into(),
                ));
            }
            let mut builder = opendal::services::Gcs::default().bucket(&cfg.bucket);
            if !cfg.service_account.is_empty() {
                builder = builder.service_account(&cfg.service_account);
            }
            if !cfg.root.is_empty() {
                builder = builder.root(&cfg.root);
            }
            if let Some(s) = secret {
                // Secret is the raw JSON service-account credentials.
                builder = builder.credential(s);
            }
            Ok(opendal::Operator::new(builder)?)
        }
        BackendConfig::Onedrive(cfg) => {
            let secret = secret.ok_or_else(|| {
                BackendError::InvalidConfig(
                    "onedrive backend requires an access token in the keychain".into(),
                )
            })?;
            let token = access_token_of(secret, now_unix())?;
            let mut builder = opendal::services::Onedrive::default().access_token(token);
            if !cfg.root.is_empty() {
                builder = builder.root(&cfg.root);
            }
            Ok(opendal::Operator::new(builder)?)
        }
        BackendConfig::GoogleDrive(cfg) => {
            let secret = secret.ok_or_else(|| {
                BackendError::InvalidConfig(
                    "google-drive backend requires an access token in the keychain".into(),
                )
            })?;
            let token = access_token_of(secret, now_unix())?;
            let mut builder = opendal::services::Gdrive::default().access_token(token);
            if !cfg.root.is_empty() {
                builder = builder.root(&cfg.root);
            }
            Ok(opendal::Operator::new(builder)?)
        }
        BackendConfig::Dropbox(cfg) => {
            let secret = secret.ok_or_else(|| {
                BackendError::InvalidConfig(
                    "dropbox backend requires an access token in the keychain".into(),
                )
            })?;
            let token = access_token_of(secret, now_unix())?;
            let mut builder = opendal::services::Dropbox::default().access_token(token);
            if !cfg.root.is_empty() {
                builder = builder.root(&cfg.root);
            }
            Ok(opendal::Operator::new(builder)?)
        }
        BackendConfig::Webdav(cfg) => {
            if cfg.endpoint.is_empty() {
                return Err(BackendError::InvalidConfig(
                    "webdav backend requires an endpoint URL".into(),
                ));
            }
            let mut builder = opendal::services::Webdav::default().endpoint(&cfg.endpoint);
            if !cfg.username.is_empty() {
                builder = builder.username(&cfg.username);
            }
            if !cfg.root.is_empty() {
                builder = builder.root(&cfg.root);
            }
            if let Some(s) = secret {
                builder = builder.password(s);
            }
            Ok(opendal::Operator::new(builder)?)
        }
        BackendConfig::Sftp(_) => Err(BackendError::BackendNotEnabled { kind: "sftp" }),
        BackendConfig::Ftp(cfg) => {
            if cfg.host.is_empty() {
                return Err(BackendError::InvalidConfig(
                    "ftp backend requires a host".into(),
                ));
            }
            // Reject hosts that contain URL-structural characters
            // (`/`, `@`, `:`, `?`, `#`, `\` plus whitespace and
            // anything URL-encoded would smuggle through). A host
            // like `evil.com:443/p?@victim.com` would otherwise
            // produce an endpoint URL whose authority component
            // points somewhere different than the wizard displayed.
            if cfg
                .host
                .chars()
                .any(|c| matches!(c, '/' | '@' | ':' | '?' | '#' | '\\') || c.is_whitespace())
            {
                return Err(BackendError::InvalidConfig(
                    "ftp host must be a bare hostname or IP literal — drop any `/`, `@`, `:`, `?`, `#`, or whitespace"
                        .into(),
                ));
            }
            // Phase 32h — security limitation tracked on the
            // `FtpConfig` doc-comment: OpenDAL 0.54's services-ftp
            // driver does not expose a hook for pinning server
            // trust against a custom CA bundle, so the FTPS
            // handshake always rides the OS root store. When the
            // host is on a corporate-MITM network this is
            // captureable; document the limitation here and on
            // the public type rather than silently presenting an
            // unsafe primitive.
            //
            // Phase 42 — `cfg.ca_bundle_path` is plumbed through
            // the persisted config so a future Phase 32i (custom
            // FTP target / upstream OpenDAL TLS hook) can consume
            // it without a settings-file migration. We deliberately
            // do NOT export `SSL_CERT_FILE` here: `rustls` (used
            // by `suppaftp`) does not consult that variable, and
            // mutating process env mid-flight requires `unsafe`
            // under Rust 2024 — this crate is `forbid(unsafe_code)`
            // by policy. Revisit once OpenDAL exposes a TLS hook.
            let port = if cfg.port == 0 { 21 } else { cfg.port };
            let endpoint = format!("ftps://{}:{port}", cfg.host);
            if let Some(bundle) = cfg.ca_bundle_path.as_deref()
                && !bundle.is_file()
            {
                return Err(BackendError::InvalidConfig(format!(
                    "ftp ca_bundle_path does not point at a readable file: {}",
                    bundle.display()
                )));
            }
            let mut builder = opendal::services::Ftp::default().endpoint(&endpoint);
            if !cfg.username.is_empty() {
                builder = builder.user(&cfg.username);
            }
            if !cfg.root.is_empty() {
                builder = builder.root(&cfg.root);
            }
            if let Some(s) = secret {
                builder = builder.password(s);
            }
            Ok(opendal::Operator::new(builder)?)
        }
        BackendConfig::Empty => Err(BackendError::InvalidConfig(
            "backend has no config — re-add through the wizard".into(),
        )),
    }
}

/// Phase 32f — resolve a [`Backend`] into a live
/// [`crate::CopyTarget`] trait object. Unlike [`make_operator`],
/// this factory handles both OpenDAL-backed kinds AND the
/// SFTP-via-russh custom backend. The caller uses `CopyTarget`
/// for uniform dispatch (put / get / list / stat / delete).
///
/// `secret` semantics match [`make_operator`] for OpenDAL kinds;
/// for SFTP it's the keychain blob whose first line is either
/// `KEY\n<openssh-private-key>` or (default) the plain password.
pub fn make_target(
    backend: &Backend,
    secret: Option<&str>,
) -> Result<std::sync::Arc<dyn crate::target::CopyTarget>, crate::error::BackendError> {
    use crate::sftp::SftpTarget;
    use crate::target::OperatorTarget;
    use std::sync::Arc;

    match &backend.config {
        BackendConfig::Sftp(cfg) => Ok(Arc::new(SftpTarget::new(
            backend.name.clone(),
            cfg.clone(),
            secret.unwrap_or_default().to_owned(),
        ))),
        _ => {
            let op = make_operator(backend, secret)?;
            Ok(Arc::new(OperatorTarget::new(backend.name.clone(), op)))
        }
    }
}

/// The access token in a stored OAuth secret, as of `now_unix`: a bare
/// token (pasted), or the sign-in's `<access>\n<refresh>\n<expires_at>`
/// form, whose first line alone is the token. The whole form went into the
/// Authorization header, refresh token included (Gemini's review, B-40). An
/// empty token, or one past its expiry, is refused: signing in again (or a
/// refresh) is what renews it.
fn access_token_of(secret: &str, now_unix: i64) -> Result<&str, BackendError> {
    let mut lines = secret.lines();
    let token = lines.next().unwrap_or("").trim();
    if token.is_empty() {
        return Err(BackendError::InvalidConfig(
            "the stored OAuth secret has no access token".into(),
        ));
    }
    if let Some(expires_at) = lines.nth(1) {
        let expires_at: i64 = expires_at.trim().parse().map_err(|_| {
            BackendError::InvalidConfig("the stored OAuth expiry is unreadable".into())
        })?;
        if expires_at <= now_unix {
            return Err(BackendError::InvalidConfig(
                "the OAuth access token has expired: sign in to this backend again".into(),
            ));
        }
    }
    Ok(token)
}

fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B-40 (Gemini, 2026-12-01): the OAuth sign-in's keychain form is
    /// `<access>\n<refresh>\n<expires_at>`, and the whole of it went into
    /// the Authorization header (the refresh token with it).
    #[test]
    fn an_oauth_secret_yields_only_its_access_token() {
        assert_eq!(access_token_of("plain-token", 100).unwrap(), "plain-token");
        assert_eq!(access_token_of("acc\nref\n200", 100).unwrap(), "acc");
        assert!(access_token_of("acc\nref\n50", 100).is_err(), "expired");
        assert!(
            access_token_of("\nref\n200", 100).is_err(),
            "no access token"
        );
        assert!(
            access_token_of("acc\nref\nnot-a-time", 100).is_err(),
            "unreadable expiry"
        );
    }

    #[test]
    fn wire_string_roundtrip_matches_serde() {
        // We can't pull serde_json just for tests; round-trip through
        // a TOML-compatible single-field struct instead. The kebab-
        // case rename hits whichever serde format we use, so toml
        // catches the same drift.
        for kind in BackendKind::all() {
            #[derive(serde::Serialize, serde::Deserialize)]
            struct W {
                k: BackendKind,
            }
            let s = toml::to_string(&W { k: *kind }).expect("serialize");
            // toml writes `k = "kebab-case"`.
            assert!(
                s.contains(&format!("k = \"{}\"", kind.wire())),
                "wire helper drifted from serde rename: {s}"
            );
            let back: W = toml::from_str(&s).expect("roundtrip");
            assert_eq!(back.k, *kind);
        }
    }

    #[test]
    fn fluent_key_unique_per_kind() {
        let keys: Vec<_> = BackendKind::all().iter().map(|k| k.fluent_key()).collect();
        let mut sorted = keys.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(
            sorted.len(),
            keys.len(),
            "duplicate fluent key across kinds"
        );
    }

    #[test]
    fn make_operator_local_fs_round_trip() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let backend = Backend {
            name: "local-test".into(),
            kind: BackendKind::LocalFs,
            config: BackendConfig::LocalFs(LocalFsConfig {
                root: tmp.path().to_string_lossy().into_owned(),
            }),
        };
        let op = make_operator(&backend, None).expect("operator");
        // We don't `await` here — just confirm the operator built.
        // The async smoke test exercises put/get round-trip.
        let info = op.info();
        assert_eq!(info.scheme(), "fs");
    }

    #[test]
    fn make_operator_local_fs_rejects_empty_root() {
        let backend = Backend {
            name: "broken".into(),
            kind: BackendKind::LocalFs,
            config: BackendConfig::LocalFs(LocalFsConfig {
                root: String::new(),
            }),
        };
        let err = make_operator(&backend, None).expect_err("must reject");
        assert!(matches!(err, BackendError::InvalidConfig(_)));
    }

    #[test]
    fn make_operator_s3_rejects_bad_secret_shape() {
        let backend = Backend {
            name: "s3".into(),
            kind: BackendKind::S3,
            config: BackendConfig::S3(S3Config {
                bucket: "b".into(),
                region: "us-east-1".into(),
                endpoint: String::new(),
                root: String::new(),
            }),
        };
        // Single-line secret has no `\n` separator.
        let err = make_operator(&backend, Some("only-access-key"))
            .expect_err("must reject single-line secret");
        assert!(matches!(err, BackendError::InvalidConfig(_)));
    }

    #[test]
    fn make_operator_sftp_surfaces_backend_not_enabled() {
        let backend = Backend {
            name: "sftp".into(),
            kind: BackendKind::Sftp,
            config: BackendConfig::Sftp(SftpConfig {
                host: "example.com".into(),
                port: 22,
                username: "u".into(),
                root: String::new(),
                known_hosts_path: String::new(),
            }),
        };
        match make_operator(&backend, None) {
            Err(BackendError::BackendNotEnabled { kind }) => assert_eq!(kind, "sftp"),
            other => panic!("expected BackendNotEnabled, got {other:?}"),
        }
    }

    #[test]
    fn make_operator_azure_blob_refuses_an_account_name_that_is_not_one() {
        // S-60 (Gemini, 2026-12-01): the account name went into the
        // endpoint's host as typed, so `evil.example/x?` or `a@b` aimed the
        // requests, and the account key, somewhere else.
        for bad in [
            "evil.example/x?",
            "a@b",
            "UPPER",
            "ab",
            "a".repeat(25).as_str(),
            "x.y",
        ] {
            let backend = Backend {
                name: "azure".into(),
                kind: BackendKind::AzureBlob,
                config: BackendConfig::AzureBlob(AzureBlobConfig {
                    container: "c".into(),
                    account_name: bad.into(),
                    endpoint: String::new(),
                    root: String::new(),
                }),
            };
            assert!(
                matches!(
                    make_operator(&backend, None),
                    Err(BackendError::InvalidConfig(_))
                ),
                "{bad}"
            );
        }
    }

    #[test]
    fn make_operator_azure_blob_rejects_empty_container() {
        let backend = Backend {
            name: "azure".into(),
            kind: BackendKind::AzureBlob,
            config: BackendConfig::AzureBlob(AzureBlobConfig {
                container: String::new(),
                account_name: "a".into(),
                endpoint: String::new(),
                root: String::new(),
            }),
        };
        assert!(matches!(
            make_operator(&backend, None).unwrap_err(),
            BackendError::InvalidConfig(_)
        ));
    }

    #[test]
    fn make_operator_onedrive_requires_access_token() {
        let backend = Backend {
            name: "od".into(),
            kind: BackendKind::Onedrive,
            config: BackendConfig::Onedrive(OAuthConfig {
                client_id: "cid".into(),
                root: String::new(),
            }),
        };
        assert!(matches!(
            make_operator(&backend, None).unwrap_err(),
            BackendError::InvalidConfig(_)
        ));
    }

    #[test]
    fn make_operator_webdav_requires_endpoint() {
        let backend = Backend {
            name: "webdav".into(),
            kind: BackendKind::Webdav,
            config: BackendConfig::Webdav(WebdavConfig {
                endpoint: String::new(),
                username: "u".into(),
                root: String::new(),
            }),
        };
        assert!(matches!(
            make_operator(&backend, None).unwrap_err(),
            BackendError::InvalidConfig(_)
        ));
    }

    #[test]
    fn make_operator_empty_config_rejected() {
        let backend = Backend {
            name: "stub".into(),
            kind: BackendKind::S3,
            config: BackendConfig::Empty,
        };
        let err = make_operator(&backend, None).expect_err("empty rejected");
        assert!(matches!(err, BackendError::InvalidConfig(_)));
    }

    #[test]
    fn is_enabled_matches_phase_32f_scope() {
        // Phase 32f: every kind is supported. SFTP went from
        // config-only → first-class via the custom russh backend
        // (bypassing OpenDAL's GPL-blocked services-sftp driver).
        for kind in BackendKind::all() {
            assert!(kind.is_enabled(), "kind {kind:?} should be enabled in 32f");
        }
    }
}
