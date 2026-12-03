//! Phase 32f — SFTP via russh + russh-sftp.
//!
//! OpenDAL's `services-sftp` pulls in the `openssh` 0.11 crate,
//! which fails to compile on Windows (blanket `TryFrom` conflict
//! upstream). Phase 32f lights SFTP anyway via a custom
//! [`CopyTarget`] impl backed by [`russh`] (pure-Rust SSH client)
//! and [`russh_sftp`] (client-side SFTP subsystem). Both crates are
//! MIT-licensed and cross-compile cleanly on Windows/macOS/Linux.
//!
//! # Authentication
//!
//! Three modes supported, selected by the first line of the
//! keychain-stored secret blob:
//!
//! - **Password**: no prefix line OR first line is `PASS`. The
//!   remainder is the raw password.
//! - **Unencrypted private key**: first line is `KEY`. The
//!   remainder is the OpenSSH-format private key.
//! - **Encrypted private key** (Phase 32g): first line is `KEY_ENC`,
//!   second line is the passphrase, remaining lines are the
//!   OpenSSH-format private key body. The passphrase is used once
//!   at connect time and never written to disk — it lives in the
//!   keychain entry alongside the key material.
//!
//! # Host verification
//!
//! Phase 32h implements `known_hosts` pinning. When
//! [`SftpConfig::known_hosts_path`] is non-empty, the handshake
//! compares the server's public key against every entry matching the
//! configured `(host, port)` — one per key type — and a missing entry
//! or a mismatch rejects the connection.
//!
//! When the field is empty the handshake **fails closed**. It does
//! not fall back to trust-on-first-use, which is what this used to
//! say: accepting an unknown key is the MITM the check exists to
//! stop.
//!
//! # Scope
//!
//! Phase 32f ships:
//! - [`SftpTarget`] — `CopyTarget` impl with `put` / `get` /
//!   `list` / `stat` / `delete`.
//! - Connection-per-request model (opens a fresh SSH session for
//!   each call). Phase 32g adds pooling.
//! - Minimal config validation (host/user required; port defaults
//!   to 22).
//!
//! Deferred to Phase 32g:
//! - Connection pooling via `Arc<Mutex<Session>>` on the target.
//! - Encrypted-key passphrase handling.
//! - `known_hosts` pinning.
//! - Streaming writer (big-file uploads land in one buffer today).

use std::sync::Arc;

use async_trait::async_trait;
use bytes::Bytes;
use russh::client::{self, Handle};
use russh::keys::PrivateKeyWithHashAlg;
use russh_sftp::client::SftpSession;
use russh_sftp::protocol::OpenFlags;
use tokio::sync::Mutex as AsyncMutex;

use crate::backend::SftpConfig;
use crate::error::BackendError;
use crate::target::{CopyTarget, EntryMeta};

/// Phase 32h — host-key verifier. `expected_sha256_hex` holds the
/// hex-encoded SHA-256 fingerprint of *every* key pinned for this
/// host in `known_hosts`, one per key type. An empty set means the
/// host is not pinned, and the handshake fails closed.
///
/// This was a single `Option<String>` holding whichever entry came
/// first in the file. A `known_hosts` seeded normally by OpenSSH
/// carries three lines per host (ssh-rsa, ecdsa-sha2-nistp256,
/// ssh-ed25519), and the server picks the type during negotiation —
/// so a correctly-pinned host was refused whenever the negotiated
/// type was not the one listed first.
struct HostKeyVerifier {
    expected_sha256_hex: Vec<String>,
}

impl client::Handler for HostKeyVerifier {
    type Error = russh::Error;

    // russh uses an `impl Future`-returning method rather than
    // `async fn` for trait dispatch.
    #[allow(clippy::manual_async_fn)]
    fn check_server_key(
        &mut self,
        server_public_key: &russh::keys::PublicKeyOrCertificate,
    ) -> impl std::future::Future<Output = Result<bool, Self::Error>> + Send {
        // Capture the expected fingerprint by value for the
        // returned future; the trait's lifetime bound on
        // `server_public_key` means we compute eagerly here. A host that
        // presents a certificate (russh 0.65) is held to its own key: the
        // pin is on the key, never on a CA that signed it.
        let expected = self.expected_sha256_hex.clone();
        let actual_hex = sha256_fingerprint_hex(&server_public_key.public_key());
        async move {
            // Fail closed on an empty set. This used to `Ok(true)` —
            // accept any host key — whenever no expected fingerprint
            // was configured, which is exactly the MITM the host-key
            // check exists to stop.
            //
            // Any pinned key for the host is acceptable: every line the
            // user keeps for that host is one they already trust, and
            // the server chooses which type to present.
            Ok(expected
                .iter()
                .any(|exp| actual_hex.eq_ignore_ascii_case(exp)))
        }
    }
}

/// True when an SFTP error means "this path does not exist", as
/// opposed to "I could not tell you whether it does".
fn is_absent(e: &russh_sftp::client::error::Error) -> bool {
    use russh_sftp::protocol::StatusCode;
    matches!(
        e,
        russh_sftp::client::error::Error::Status(s)
            if s.status_code == StatusCode::NoSuchFile
    )
}

/// Phase 32h — pool state. `None` = never connected / torn down.
type PooledSession = Option<(Handle<HostKeyVerifier>, SftpSession)>;

/// Phase 32i — compare a hashed OpenSSH `|1|<salt>|<hmac>` entry
/// against each candidate host form (plain + bracketed-with-port).
/// OpenSSH's `HashKnownHosts yes` writes entries as
/// `|1|<base64-salt>|<base64-HMAC-SHA1(salt, hostname)>`. Matching
/// requires recomputing the HMAC for each candidate form and
/// base64-comparing the result.
fn hashed_hostfield_matches(hosts_field: &str, candidates: &[&str]) -> bool {
    use base64::Engine;
    use hmac::{Hmac, Mac};
    use sha1::Sha1;

    // Strip leading `|1|`; split the rest on `|`.
    let rest = &hosts_field[3..];
    let (salt_b64, hmac_b64) = match rest.split_once('|') {
        Some((s, h)) => (s, h),
        None => return false,
    };
    let Ok(salt) = base64::engine::general_purpose::STANDARD.decode(salt_b64) else {
        return false;
    };
    let Ok(expected_hmac) = base64::engine::general_purpose::STANDARD.decode(hmac_b64) else {
        return false;
    };

    for &candidate in candidates {
        let Ok(mut mac) = <Hmac<Sha1> as Mac>::new_from_slice(&salt) else {
            continue;
        };
        mac.update(candidate.as_bytes());
        let actual = mac.finalize().into_bytes();
        if actual.as_slice() == expected_hmac.as_slice() {
            return true;
        }
    }
    false
}

fn sha256_fingerprint_hex(key: &russh::keys::ssh_key::PublicKey) -> String {
    use sha2::Digest;
    let Ok(bytes) = key.to_bytes() else {
        return String::new();
    };
    let mut hasher = sha2::Sha256::new();
    hasher.update(&bytes);
    hex::encode(hasher.finalize())
}

/// Parse an OpenSSH `known_hosts` file and return the server key's
/// SHA-256 hex fingerprint of every key pinned for the given
/// `(host, port)` — one per key type present. Returns an empty `Vec`
/// when no entry matches. Errors on unreadable / malformed content.
///
/// All matching lines are returned, not just the first: OpenSSH seeds
/// a host with one line per key type, and which one the server
/// presents is decided during negotiation.
///
/// Supports three entry forms:
/// - Plain `host key-type base64-key` (default port 22).
/// - `[host]:port key-type base64-key` for non-22 ports.
/// - Hashed `|1|salt|hmac key-type base64-key` entries match the
///   plaintext `host:port` after HMAC-SHA1 (OpenSSH's
///   `HashKnownHosts yes` format). Phase 32h treats hashed
///   entries as "unknown" and falls through — matching hashes
///   requires HMAC-SHA1 and the live host string, which we'd
///   need to accept on the callback's `&mut self` side.
pub(crate) fn expected_host_key_fingerprints(
    known_hosts_path: &std::path::Path,
    host: &str,
    port: u16,
) -> std::io::Result<Vec<String>> {
    use std::io::{BufRead, BufReader};
    let file = std::fs::File::open(known_hosts_path)?;
    let reader = BufReader::new(file);
    // OpenSSH writes a plain `host` for port 22 and `[host]:port` for any
    // other; the plain form pinned the host on every port (Gemini's
    // review, S-28).
    let search_bracketed = format!("[{}]:{port}", host.to_ascii_lowercase());
    let candidates: Vec<String> = if port == 22 {
        vec![host.to_ascii_lowercase(), search_bracketed]
    } else {
        vec![search_bracketed]
    };
    let candidates: Vec<&str> = candidates.iter().map(String::as_str).collect();
    let mut found: Vec<String> = Vec::new();
    // Keys an `@revoked` line names are never trusted, whatever else
    // pins them; the line was skipped as an unknown host (S-28).
    let mut revoked: Vec<String> = Vec::new();
    for line in reader.lines() {
        let line = line?;
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (line, is_revoked) = match line.strip_prefix("@revoked") {
            Some(rest) => (rest.trim_start(), true),
            // `@cert-authority` and any other marker: not supported here.
            None if line.starts_with('@') => continue,
            None => (line, false),
        };
        let mut parts = line.split_whitespace();
        let Some(hosts_field) = parts.next() else {
            continue;
        };
        let Some(_key_type) = parts.next() else {
            continue;
        };
        let Some(key_b64) = parts.next() else {
            continue;
        };
        // Phase 32i — hashed entries: `|1|<base64-salt>|<base64-hmac>`.
        // OpenSSH computes hmac = HMAC-SHA1(salt, hostname).
        // Match by recomputing the hmac for each candidate form
        // of the target host (plain + bracketed-port).
        let matches = if hosts_field.starts_with("|1|") {
            hashed_hostfield_matches(hosts_field, &candidates)
        } else {
            hosts_field.split(',').any(|h| {
                let h = h.to_ascii_lowercase();
                candidates.contains(&h.as_str())
            })
        };
        if !matches {
            continue;
        }
        // Decode the base64-encoded SSH wire key + hash it.
        use base64::Engine;
        let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(key_b64) else {
            continue;
        };
        use sha2::Digest;
        let mut hasher = sha2::Sha256::new();
        hasher.update(&bytes);
        let fingerprint = hex::encode(hasher.finalize());
        if is_revoked {
            revoked.push(fingerprint);
        } else {
            found.push(fingerprint);
        }
    }
    found.retain(|fp| !revoked.contains(fp));
    Ok(found)
}

/// How an SFTP secret authenticates.
#[derive(Debug)]
pub(crate) enum SftpSecret {
    /// `KEY_ENC\n<passphrase>\n<OpenSSH key>`.
    KeyEnc { passphrase: String, key: String },
    /// `KEY\n<OpenSSH key>`.
    Key(String),
    /// `PASS\n<password>`, or a bare password.
    Password(String),
}

/// Read a stored SFTP secret. Line endings are normalised before the
/// frame is read: matched first, a secret saved with CRLF fell through to
/// the password branch and the private key went to the server as a
/// password. A key with no frame is refused for the same reason (Gemini's
/// review, S-28).
pub(crate) fn parse_secret(secret: &str) -> Result<SftpSecret, BackendError> {
    let secret = secret.replace("\r\n", "\n").replace('\r', "\n");
    if let Some(body) = secret.strip_prefix("KEY_ENC\n") {
        let mut lines = body.splitn(2, '\n');
        let passphrase = lines
            .next()
            .ok_or_else(|| BackendError::InvalidConfig("sftp KEY_ENC missing passphrase".into()))?;
        let key = lines
            .next()
            .ok_or_else(|| BackendError::InvalidConfig("sftp KEY_ENC missing key body".into()))?;
        return Ok(SftpSecret::KeyEnc {
            passphrase: passphrase.to_string(),
            key: key.to_string(),
        });
    }
    if let Some(body) = secret.strip_prefix("KEY\n") {
        return Ok(SftpSecret::Key(body.to_string()));
    }
    if secret.starts_with("KEY") || secret.contains("PRIVATE KEY-----") {
        return Err(BackendError::InvalidConfig(
            "sftp secret holds a private key without its KEY / KEY_ENC line".into(),
        ));
    }
    let pw_owned = secret
        .strip_prefix("PASS\n")
        .map(|s| s.to_string())
        .unwrap_or(secret);
    Ok(SftpSecret::Password(
        pw_owned
            .trim_end_matches(['\n', '\r', ' ', '\t'])
            .to_string(),
    ))
}

/// SFTP backend. Construct with [`SftpTarget::new`]; call through
/// the [`CopyTarget`] trait for uniform dispatch.
///
/// Phase 32h adds connection pooling: the target caches at most
/// one live `(Handle, SftpSession)` pair behind an async mutex;
/// concurrent `put` / `get` calls serialize through it but avoid
/// re-handshaking per request. A session becomes stale when its
/// underlying SSH channel drops — the next call detects the error
/// and transparently re-handshakes.
pub struct SftpTarget {
    name: String,
    config: SftpConfig,
    /// Bundled auth blob from the keychain. First line is either
    /// `PASS`, `KEY`, or `KEY_ENC`; rest is the password or
    /// OpenSSH-format private key body.
    secret: String,
    /// Phase 32h — pooled session. `None` until the first `put` /
    /// `get`. The mutex ensures only one handshake runs at a time;
    /// the `Option` distinguishes "never connected" from
    /// "connection known-broken" (clear on error + re-handshake
    /// lazily).
    pool: Arc<AsyncMutex<PooledSession>>,
}

impl std::fmt::Debug for SftpTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SftpTarget")
            .field("name", &self.name)
            .field("host", &self.config.host)
            .field("port", &self.config.port)
            .field("username", &self.config.username)
            .field(
                "known_hosts_pinned",
                &(!self.config.known_hosts_path.is_empty()),
            )
            .finish()
    }
}

impl SftpTarget {
    pub fn new(name: impl Into<String>, config: SftpConfig, secret: String) -> Self {
        Self {
            name: name.into(),
            config,
            secret,
            pool: Arc::new(AsyncMutex::new(None)),
        }
    }

    /// Phase 32h — obtain the live SFTP session, (re)handshaking
    /// transparently when it's been dropped. Callers hold the
    /// returned mutex guard for the duration of their SFTP
    /// operation so Rust's borrow checker enforces single-use.
    async fn with_session<F, Fut, T>(&self, op: F) -> Result<T, BackendError>
    where
        F: FnOnce(SftpSession) -> Fut,
        Fut: std::future::Future<Output = Result<(T, SftpSession), BackendError>>,
    {
        let mut guard = self.pool.lock().await;
        if guard.is_none() {
            *guard = Some(self.open_session().await?);
        }
        // Detach the session from the guard so the closure owns it
        // during the operation; we re-insert at the end.
        let (handle, sftp) = guard.take().expect("session just inserted");
        match op(sftp).await {
            Ok((value, sftp)) => {
                *guard = Some((handle, sftp));
                Ok(value)
            }
            Err(e) => {
                // Drop the handle on error so the next call
                // re-handshakes. Keep `handle` alive until here so
                // the session's cleanup runs.
                drop(handle);
                Err(e)
            }
        }
    }

    /// Build an authenticated SSH session + SFTP subsystem handle.
    async fn open_session(&self) -> Result<(Handle<HostKeyVerifier>, SftpSession), BackendError> {
        if self.config.host.is_empty() || self.config.username.is_empty() {
            return Err(BackendError::InvalidConfig(
                "sftp requires host + username".into(),
            ));
        }
        let addr = format!(
            "{}:{}",
            self.config.host,
            if self.config.port == 0 {
                22
            } else {
                self.config.port
            }
        );
        // Phase 32h — build the verifier. If `known_hosts_path` is
        // set, lift every pinned fingerprint for this (host, port).
        // An unset path yields an empty set, which fails closed.
        let expected_fp = if !self.config.known_hosts_path.is_empty() {
            expected_host_key_fingerprints(
                std::path::Path::new(&self.config.known_hosts_path),
                &self.config.host,
                if self.config.port == 0 {
                    22
                } else {
                    self.config.port
                },
            )
            .map_err(|e| BackendError::InvalidConfig(format!("known_hosts read: {e}")))?
        } else {
            Vec::new()
        };
        if self.config.known_hosts_path.is_empty() {
            // No pin: refused before connecting, rather than connecting to
            // a host the verifier will reject anyway (Gemini's review,
            // S-28). Fail closed; never trust on first use.
            return Err(BackendError::InvalidConfig(
                "sftp needs a known_hosts file to pin the host key".into(),
            ));
        } else if expected_fp.is_empty() {
            return Err(BackendError::InvalidConfig(format!(
                "sftp known_hosts has no entry for {}:{}",
                self.config.host, self.config.port
            )));
        }
        let verifier = HostKeyVerifier {
            expected_sha256_hex: expected_fp,
        };

        let client_config = Arc::new(client::Config::default());
        let mut session = client::connect(client_config, addr.as_str(), verifier)
            .await
            .map_err(|e| BackendError::InvalidConfig(format!("sftp connect: {e}")))?;

        let auth_ok = match parse_secret(&self.secret)? {
            SftpSecret::KeyEnc { passphrase, key } => {
                // Phase 32g — encrypted private key.
                let key = russh::keys::decode_secret_key(&key, Some(&passphrase))
                    .map_err(|e| BackendError::InvalidConfig(format!("sftp key decrypt: {e}")))?;
                let key_with_hash = PrivateKeyWithHashAlg::new(Arc::new(key), None);
                session
                    .authenticate_publickey(&self.config.username, key_with_hash)
                    .await
                    .map_err(|e| BackendError::InvalidConfig(format!("sftp auth: {e}")))?
                    .success()
            }
            SftpSecret::Key(body) => {
                // Unencrypted private-key auth.
                let key = russh::keys::decode_secret_key(&body, None)
                    .map_err(|e| BackendError::InvalidConfig(format!("sftp key parse: {e}")))?;
                let key_with_hash = PrivateKeyWithHashAlg::new(Arc::new(key), None);
                session
                    .authenticate_publickey(&self.config.username, key_with_hash)
                    .await
                    .map_err(|e| BackendError::InvalidConfig(format!("sftp auth: {e}")))?
                    .success()
            }
            SftpSecret::Password(pw) => session
                .authenticate_password(&self.config.username, pw)
                .await
                .map_err(|e| BackendError::InvalidConfig(format!("sftp auth: {e}")))?
                .success(),
        };
        if !auth_ok {
            return Err(BackendError::InvalidConfig(
                "sftp authentication failed".into(),
            ));
        }

        // Open the SFTP subsystem.
        let channel = session
            .channel_open_session()
            .await
            .map_err(|e| BackendError::InvalidConfig(format!("sftp channel: {e}")))?;
        channel
            .request_subsystem(true, "sftp")
            .await
            .map_err(|e| BackendError::InvalidConfig(format!("sftp subsystem: {e}")))?;
        let sftp = SftpSession::new(channel.into_stream())
            .await
            .map_err(|e| BackendError::InvalidConfig(format!("sftp handshake: {e}")))?;

        Ok((session, sftp))
    }

    /// Resolve a per-target key into the full remote path, honoring
    /// `SftpConfig::root` as a prefix. Returned paths always start
    /// with `/` — SFTP is a chroot-like protocol in practice.
    ///
    /// A key with a `..` segment, or a NUL, is refused: it resolved above
    /// the root (Gemini's review, S-60). `..` inside a name (`a..b`) is a
    /// name.
    fn resolve(&self, key: &str) -> Result<String, BackendError> {
        if key.contains('\0') || key.split(['/', '\\']).any(|segment| segment == "..") {
            return Err(BackendError::InvalidConfig(format!(
                "path `{}` climbs out of the target's root",
                key.escape_debug()
            )));
        }
        let trimmed = key.trim_start_matches('/');
        if self.config.root.is_empty() {
            Ok(format!("/{trimmed}"))
        } else {
            let root = self.config.root.trim_end_matches('/');
            Ok(format!("{root}/{trimmed}"))
        }
    }
}

#[async_trait]
impl CopyTarget for SftpTarget {
    fn name(&self) -> &str {
        &self.name
    }

    // No OpenDAL operator here — falls through to the `CopyTarget`
    // default `None`, which keeps the streaming-writer fast-path
    // in `FreallyCloudSink` off until Phase 32g adds an
    // SFTP-native streaming writer.

    async fn put(&self, path: &str, data: Bytes) -> Result<(), BackendError> {
        use tokio::io::AsyncWriteExt;
        let remote = self.resolve(path)?;
        self.with_session(|sftp| async move {
            // Every folder on the way, shallowest first: only the file's
            // own was made, so an upload two folders deep failed (Gemini's
            // review, B-98). A folder already there answers with an error,
            // which is fine.
            for dir in parent_dirs(&remote) {
                let _ = sftp.create_dir(dir).await;
            }
            let mut file = sftp
                .open_with_flags(
                    &remote,
                    OpenFlags::CREATE | OpenFlags::TRUNCATE | OpenFlags::WRITE,
                )
                .await
                .map_err(|e| BackendError::InvalidConfig(format!("sftp open write: {e}")))?;
            file.write_all(&data)
                .await
                .map_err(|e| BackendError::InvalidConfig(format!("sftp write: {e}")))?;
            file.shutdown()
                .await
                .map_err(|e| BackendError::InvalidConfig(format!("sftp close: {e}")))?;
            Ok(((), sftp))
        })
        .await
    }

    async fn get(&self, path: &str) -> Result<Bytes, BackendError> {
        use tokio::io::AsyncReadExt;
        let remote = self.resolve(path)?;
        self.with_session(|sftp| async move {
            let mut file = sftp
                .open(&remote)
                .await
                .map_err(|e| BackendError::InvalidConfig(format!("sftp open read: {e}")))?;
            let mut buf = Vec::new();
            file.read_to_end(&mut buf)
                .await
                .map_err(|e| BackendError::InvalidConfig(format!("sftp read: {e}")))?;
            Ok((Bytes::from(buf), sftp))
        })
        .await
    }

    async fn list(&self, prefix: &str) -> Result<Vec<EntryMeta>, BackendError> {
        let remote = self.resolve(prefix)?;
        let remote_owned = remote.clone();
        self.with_session(|sftp| async move {
            let entries = sftp
                .read_dir(&remote_owned)
                .await
                .map_err(|e| BackendError::InvalidConfig(format!("sftp list: {e}")))?;
            let mut out = Vec::new();
            for entry in entries {
                let fname = entry.file_name();
                let meta = entry.metadata();
                let path = if remote_owned.ends_with('/') {
                    format!("{remote_owned}{fname}")
                } else {
                    format!("{remote_owned}/{fname}")
                };
                out.push(EntryMeta {
                    path,
                    is_dir: meta.is_dir(),
                    size: Some(meta.size.unwrap_or(0)),
                    last_modified: meta.mtime.map(|t| t.to_string()),
                    // SFTP has no server-side checksum headers.
                    etag: None,
                    content_md5: None,
                });
            }
            Ok((out, sftp))
        })
        .await
    }

    async fn stat(&self, path: &str) -> Result<Option<EntryMeta>, BackendError> {
        let remote = self.resolve(path)?;
        let remote_for_meta = remote.clone();
        self.with_session(|sftp| async move {
            let result = match sftp.metadata(&remote_for_meta).await {
                Ok(meta) => Some(EntryMeta {
                    path: remote_for_meta,
                    is_dir: meta.is_dir(),
                    size: Some(meta.size.unwrap_or(0)),
                    last_modified: meta.mtime.map(|t| t.to_string()),
                    etag: None,
                    content_md5: None,
                }),
                // Only a genuine "not there" is `Ok(None)`. A blanket
                // `Err(_) => None` reported permission-denied, a dropped
                // connection, and a protocol error as "the object does
                // not exist" — so an overwrite guard built on `stat`
                // would sail straight past a file it simply could not
                // read.
                Err(e) if is_absent(&e) => None,
                Err(e) => return Err(BackendError::Transport(e.to_string())),
            };
            Ok((result, sftp))
        })
        .await
    }

    async fn delete(&self, path: &str) -> Result<(), BackendError> {
        let remote = self.resolve(path)?;
        self.with_session(|sftp| async move {
            // Idempotent delete — a missing file is success, anything
            // else is not. The discarded result meant a delete refused
            // for permissions reported success and the caller moved on
            // believing the object was gone.
            match sftp.remove_file(&remote).await {
                Ok(()) => {}
                Err(e) if is_absent(&e) => {}
                Err(e) => return Err(BackendError::Transport(e.to_string())),
            }
            Ok(((), sftp))
        })
        .await
    }
}

/// The folders above `remote`, shallowest first: `/data/a/f` gives
/// `/data` and `/data/a`.
fn parent_dirs(remote: &str) -> Vec<String> {
    let Some((parent, _)) = remote.rsplit_once('/') else {
        return Vec::new();
    };
    let mut dirs = Vec::new();
    for (at, ch) in parent.char_indices() {
        if ch == '/' && at > 0 {
            dirs.push(parent[..at].to_string());
        }
    }
    if !parent.is_empty() {
        dirs.push(parent.to_string());
    }
    dirs
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B-98 (Gemini, 2026-12-01): an upload made only the file's own
    /// folder, so one into a folder two levels new failed. Every folder
    /// on the way is made, shallowest first.
    #[test]
    fn every_folder_above_an_upload_is_made() {
        assert_eq!(
            parent_dirs("/data/a/b/f.bin"),
            vec!["/data", "/data/a", "/data/a/b"]
        );
        assert_eq!(parent_dirs("rel/x/f.bin"), vec!["rel", "rel/x"]);
        assert!(parent_dirs("f.bin").is_empty());
        assert!(parent_dirs("/f.bin").is_empty());
    }

    /// A `known_hosts` seeded by OpenSSH holds one line per key type
    /// for the same host. All of them must be honoured: the server
    /// decides which type it presents during negotiation, so returning
    /// only the first line refused hosts that were correctly pinned.
    #[test]
    fn known_hosts_returns_every_key_type_for_a_host() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("known_hosts");
        // Three distinct (valid-base64) key blobs for one host, plus a
        // line for an unrelated host that must not be picked up.
        std::fs::write(
            &path,
            concat!(
                "# comment line
",
                "example.com ssh-rsa AAAAB3NzaC1yc2EAAAA=
",
                "example.com ecdsa-sha2-nistp256 AAAAE2VjZHNhLXNoYTI=
",
                "example.com ssh-ed25519 AAAAC3NzaC1lZDI1NTE5
",
                "other.example ssh-ed25519 AAAAC3NzaC1lZDI1NTE6
",
            ),
        )
        .expect("write known_hosts");

        let fps =
            expected_host_key_fingerprints(&path, "example.com", 22).expect("read known_hosts");
        assert_eq!(fps.len(), 3, "one fingerprint per key type: {fps:?}");
        // Distinct key blobs must hash to distinct fingerprints, so a
        // server presenting any of the three verifies.
        let unique: std::collections::HashSet<&String> = fps.iter().collect();
        assert_eq!(unique.len(), 3, "fingerprints must be distinct");

        // An unpinned host yields an empty set, which fails closed.
        let none =
            expected_host_key_fingerprints(&path, "nobody.example", 22).expect("read known_hosts");
        assert!(none.is_empty());
    }

    /// Non-default ports are pinned under the bracketed form, and must
    /// not match the plain hostname line.
    #[test]
    fn known_hosts_matches_bracketed_port_form() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("known_hosts");
        std::fs::write(
            &path,
            concat!(
                "[example.com]:2222 ssh-ed25519 AAAAC3NzaC1lZDI1NTE5
",
                "[example.com]:2222 ssh-rsa AAAAB3NzaC1yc2EAAAA=
",
            ),
        )
        .expect("write known_hosts");

        assert_eq!(
            expected_host_key_fingerprints(&path, "example.com", 2222)
                .expect("read")
                .len(),
            2,
        );
        assert!(
            expected_host_key_fingerprints(&path, "example.com", 22)
                .expect("read")
                .is_empty(),
            "port 22 must not match a :2222 pin",
        );
    }

    /// S-28 (Gemini, 2026-12-01): a plain `host` line is OpenSSH's form
    /// for port 22 only; it pinned the host on every port.
    #[test]
    fn a_port_22_pin_does_not_cover_another_port() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("known_hosts");
        std::fs::write(&path, "example.com ssh-ed25519 AAAAC3NzaC1lZDI1NTE5\n").unwrap();
        assert!(
            expected_host_key_fingerprints(&path, "example.com", 2222)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            expected_host_key_fingerprints(&path, "example.com", 22)
                .unwrap()
                .len(),
            1
        );
    }

    /// S-28: an `@revoked` line was skipped as an unknown host, so a key
    /// revoked there and still pinned on another line was trusted.
    #[test]
    fn a_revoked_key_is_never_trusted() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("known_hosts");
        std::fs::write(
            &path,
            "example.com ssh-ed25519 AAAAC3NzaC1lZDI1NTE5\n\
             example.com ssh-rsa AAAAB3NzaC1yc2EAAAA=\n\
             @revoked example.com ssh-ed25519 AAAAC3NzaC1lZDI1NTE5\n",
        )
        .unwrap();
        let fps = expected_host_key_fingerprints(&path, "example.com", 22).unwrap();
        assert_eq!(fps.len(), 1, "only the RSA key is still trusted: {fps:?}");
    }

    /// S-28: the `KEY`/`KEY_ENC` frames were matched before line endings
    /// were normalised, so a secret saved with CRLF fell through to the
    /// password branch and the private key was sent to the server as a
    /// password.
    #[test]
    fn a_crlf_key_secret_is_a_key_never_a_password() {
        let key = "KEY\r\n-----BEGIN OPENSSH PRIVATE KEY-----\r\nAAAA\r\n-----END OPENSSH PRIVATE KEY-----\r\n";
        assert!(matches!(parse_secret(key), Ok(SftpSecret::Key(_))));
        let enc = "KEY_ENC\r\nhunter2\r\n-----BEGIN OPENSSH PRIVATE KEY-----\r\nAAAA\r\n";
        assert!(matches!(
            parse_secret(enc),
            Ok(SftpSecret::KeyEnc { passphrase, .. }) if passphrase == "hunter2"
        ));
        // A bare key with no frame is refused, not sent as a password.
        assert!(parse_secret("-----BEGIN OPENSSH PRIVATE KEY-----\nAAAA\n").is_err());
        assert!(matches!(
            parse_secret("PASS\r\nhunter2\r\n"),
            Ok(SftpSecret::Password(p)) if p == "hunter2"
        ));
    }

    #[test]
    fn resolve_refuses_climbing_out_of_the_root() {
        // S-60 (Gemini, 2026-12-01): a key with `..` resolved above the
        // configured root.
        let target = SftpTarget::new(
            "x",
            SftpConfig {
                host: "h".into(),
                port: 22,
                username: "u".into(),
                root: "/srv/files".into(),
                known_hosts_path: String::new(),
            },
            "pw".into(),
        );
        for bad in ["../etc/passwd", "a/../../b", "..", "a\u{0}b"] {
            assert!(target.resolve(bad).is_err(), "{bad:?}");
        }
        assert_eq!(target.resolve("a/b.txt").unwrap(), "/srv/files/a/b.txt");
        assert_eq!(target.resolve("a..b").unwrap(), "/srv/files/a..b");
    }

    #[test]
    fn resolve_handles_empty_root_and_leading_slash() {
        let target = SftpTarget::new(
            "x",
            SftpConfig {
                host: "h".into(),
                port: 22,
                username: "u".into(),
                root: String::new(),
                known_hosts_path: String::new(),
            },
            "pw".into(),
        );
        assert_eq!(target.resolve("a/b.txt").unwrap(), "/a/b.txt");
        assert_eq!(target.resolve("/a/b.txt").unwrap(), "/a/b.txt");
    }

    #[test]
    fn resolve_honors_configured_root() {
        let target = SftpTarget::new(
            "x",
            SftpConfig {
                host: "h".into(),
                port: 22,
                username: "u".into(),
                root: "/home/freally".into(),
                known_hosts_path: String::new(),
            },
            "pw".into(),
        );
        assert_eq!(target.resolve("a/b.txt").unwrap(), "/home/freally/a/b.txt");
        assert_eq!(target.resolve("/a/b.txt").unwrap(), "/home/freally/a/b.txt");
    }

    #[test]
    fn hashed_known_hosts_field_matches_hmac_sha1_of_hostname() {
        use base64::Engine;
        use hmac::{Hmac, Mac};
        use sha1::Sha1;

        // Synthesize a hashed entry for `example.com`: salt is
        // 20 random bytes, hmac is HMAC-SHA1(salt, "example.com").
        let salt: [u8; 20] = *b"some-fixed-20-bytes!";
        let hostname = "example.com";
        let mut mac = <Hmac<Sha1> as Mac>::new_from_slice(&salt).unwrap();
        mac.update(hostname.as_bytes());
        let hmac_bytes = mac.finalize().into_bytes();

        let salt_b64 = base64::engine::general_purpose::STANDARD.encode(salt);
        let hmac_b64 = base64::engine::general_purpose::STANDARD.encode(hmac_bytes);
        let hosts_field = format!("|1|{salt_b64}|{hmac_b64}");

        assert!(hashed_hostfield_matches(
            &hosts_field,
            &[hostname, "[example.com]:22"]
        ));
        assert!(!hashed_hostfield_matches(
            &hosts_field,
            &["other.com", "[other.com]:22"]
        ));
    }

    #[test]
    fn debug_redacts_secret() {
        let target = SftpTarget::new(
            "sftp-test",
            SftpConfig {
                host: "h".into(),
                port: 22,
                username: "u".into(),
                root: String::new(),
                known_hosts_path: String::new(),
            },
            "super-secret-pw".into(),
        );
        let s = format!("{target:?}");
        assert!(
            !s.contains("super-secret-pw"),
            "Debug leaked the secret: {s}"
        );
    }
}
