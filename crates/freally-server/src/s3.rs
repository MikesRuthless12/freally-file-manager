//! Phase 48 follow-up — an S3-compatible HTTP service.
//!
//! Path-style S3 over its own axum router on the bound listener (S3's
//! request/response semantics differ enough from WebDAV that it is a
//! distinct mode, like SFTP). A single implicit bucket maps onto
//! [`ServerConfig::root`]: the first path segment is the bucket name (any
//! name is accepted) and the rest of the path is the object key under the
//! served root.
//!
//! Like the SFTP transport — and unlike the WebDAV surface, which delegates
//! path safety to `dav-server` — this module is the *only* path jail in
//! front of the root. Every client key is funnelled through [`resolve_key`],
//! which URL-decodes it and then lexically normalises `.` / `..` against the
//! canonicalised root, refusing any escape (`..` above the root, an absolute
//! key, or a drive / UNC prefix). No component is resolved through the
//! filesystem, and directory listings skip symlinks, so a crafted key (or a
//! symlink under the root) can never climb out.
//!
//! Authentication maps [`AuthMode`] onto AWS Signature V4:
//! [`AuthMode::None`] serves open; [`AuthMode::Basic`] treats `user` as the
//! access-key-id and `password` as the secret and verifies the
//! `Authorization: AWS4-HMAC-SHA256 …` header (the canonical request →
//! string-to-sign → derived signing-key → HMAC chain, constant-time
//! compared to the header signature). S3 has no bearer concept, so an S3 +
//! [`AuthMode::Bearer`] config is rejected up-front in [`crate::serve`].

use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::Router;
use axum::extract::{Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use hmac::{Hmac, Mac};
use http_body_util::BodyExt;
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;
use tokio::io::AsyncWriteExt;

use crate::{AuthMode, MetricsRegistry, ServerConfig, ServerError};

type HmacSha256 = Hmac<Sha256>;

/// SHA-256 of the empty string — the SigV4 payload hash for a body-less
/// request whose `x-amz-content-sha256` header is absent.
const EMPTY_PAYLOAD_SHA256: &str =
    "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

/// Accepted `x-amz-date` drift, matching AWS's own 15-minute window.
const MAX_CLOCK_SKEW_SECS: i64 = 900;

/// Parse SigV4's fixed-width `YYYYMMDDTHHMMSSZ` into a Unix timestamp.
///
/// Hand-rolled rather than pulling a date crate into this crate's
/// dependency set (and therefore into cargo-deny / cargo-vet) for one
/// fixed-format field. Returns `None` for anything that is not exactly
/// that shape, so a malformed header fails closed.
fn parse_amz_date(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() != 16 || b[8] != b'T' || b[15] != b'Z' {
        return None;
    }
    if !b[..8].iter().chain(&b[9..15]).all(u8::is_ascii_digit) {
        return None;
    }
    let n = |r: std::ops::Range<usize>| s.get(r)?.parse::<i64>().ok();
    let (y, mo, d) = (n(0..4)?, n(4..6)?, n(6..8)?);
    let (h, mi, sec) = (n(9..11)?, n(11..13)?, n(13..15)?);
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || sec > 60 {
        return None;
    }
    // days_from_civil (Howard Hinnant's civil-calendar algorithm).
    let y = if mo <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (mo + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(days * 86_400 + h * 3_600 + mi * 60 + sec)
}

/// RFC 3986 *unreserved* set: percent-encode everything EXCEPT
/// `A-Za-z0-9-_.~`. Used to re-encode the SigV4 canonical query string.
const SIGV4_UNRESERVED: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'~');

/// State shared with every S3 request handler.
#[derive(Clone)]
struct S3State {
    /// Canonicalised served root; every resolved key must stay under it.
    root: Arc<PathBuf>,
    auth: Arc<AuthMode>,
    readonly: bool,
    metrics: Arc<MetricsRegistry>,
}

/// Build the axum router for the S3 surface. Canonicalising the root can
/// fail (a missing / unreadable directory), which surfaces as a bind error
/// rather than a silently-unjailed server — mirroring `sftp::spawn`.
pub(crate) fn build_router(
    config: &ServerConfig,
    metrics: Arc<MetricsRegistry>,
) -> Result<Router, ServerError> {
    let root = std::fs::canonicalize(&config.root).map_err(|e| ServerError::Bind {
        addr: config.bind_addr.clone(),
        message: format!("s3 served root {:?} is unusable: {e}", config.root),
    })?;

    let state = S3State {
        root: Arc::new(root),
        auth: Arc::new(config.auth.clone()),
        readonly: config.readonly,
        metrics,
    };

    // Path-style routes. `/` and `/{bucket}` list; `/{bucket}/{*key}` is the
    // object surface. No `/metrics` route here — it would shadow a bucket
    // literally named `metrics`, and (like SFTP) there is no scrape surface
    // on this transport; PUTs still bump the shared registry.
    Ok(Router::new()
        .route("/", get(list_objects))
        .route("/{bucket}", get(list_objects))
        .route(
            "/{bucket}/{*key}",
            get(get_object)
                .head(head_object)
                .put(put_object)
                .post(post_object)
                .delete(delete_object),
        )
        .with_state(state))
}

// ---------------------------------------------------------------------------
// Path jail
// ---------------------------------------------------------------------------

/// Confine a client-supplied (still URL-encoded) object key under the served
/// root.
///
/// The key is percent-decoded first, then walked lexically: `.` is skipped,
/// `..` pops one level (never above the root), a `Normal` segment is pushed,
/// and an absolute (`RootDir`) or drive / UNC (`Prefix`) component is a hard
/// reject. No component is resolved through the filesystem, so a symlink
/// under the root cannot be used to break out. Returns `None` on any escape.
fn resolve_key(root: &Path, raw_key: &str) -> Option<PathBuf> {
    let decoded = percent_decode_str(raw_key).decode_utf8_lossy();
    let mut out = root.to_path_buf();
    for component in Path::new(decoded.as_ref()).components() {
        match component {
            Component::Normal(part) => out.push(part),
            Component::CurDir => {}
            Component::ParentDir => {
                // Pop one level, but never climb above the served root.
                if !out.pop() || !out.starts_with(root) {
                    return None;
                }
            }
            // A rooted path (`/…`) or a drive / UNC prefix (`C:\…`) is an
            // absolute-escape attempt, not a key under the bucket.
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    // The multipart staging folder is the server's own, not an object: a
    // client could read, overwrite or delete another upload's parts
    // through it (Gemini's review, S-21). Case-blind, as NTFS and APFS are.
    let staging = out
        .strip_prefix(root)
        .ok()
        .and_then(|rel| rel.components().next())
        .is_some_and(|first| {
            first
                .as_os_str()
                .to_string_lossy()
                .eq_ignore_ascii_case(MULTIPART_DIR)
        });
    if staging {
        return None;
    }
    // Belt-and-suspenders: the lexical walk already guarantees this. A key
    // that comes back to the root itself names no object (a PUT would stage
    // it as a sibling of the root, outside the jail: Gemini's review, S-7).
    (out.starts_with(root) && out != root).then_some(out)
}

/// The payload hash a write's body is held to. A signed request without
/// `x-amz-content-sha256` was signed over the empty-body hash, yet its body
/// went unchecked, so a captured signature took any body; and a value that
/// is no hash and no known mode skipped the check too (Gemini's review,
/// S-21). Signed: absent means the empty body, and an unknown value is
/// refused. Unsigned (no auth configured): whatever the client says.
fn claimed_payload_hash(st: &S3State, req: &Request) -> Result<Option<String>, &'static str> {
    let signed = matches!(*st.auth, AuthMode::Basic { .. });
    let claimed = req
        .headers()
        .get("x-amz-content-sha256")
        .and_then(|v| v.to_str().ok())
        .map(str::to_ascii_lowercase);
    if !signed {
        return Ok(claimed);
    }
    let claimed = claimed.unwrap_or_else(|| EMPTY_PAYLOAD_SHA256.to_string());
    let is_hash = claimed.len() == 64 && claimed.bytes().all(|b| b.is_ascii_hexdigit());
    if is_hash || claimed == "unsigned-payload" || claimed.starts_with("streaming-") {
        Ok(Some(claimed))
    } else {
        Err("x-amz-content-sha256 is neither a SHA-256 nor a known payload mode")
    }
}

/// Split a request path into `(bucket, raw_key)`, where `raw_key` keeps its
/// percent-encoding (decoded later by [`resolve_key`]). `/` → `("", None)`;
/// `/bucket` → `("bucket", None)`; `/bucket/a/b` → `("bucket", "a/b")`.
fn split_bucket_key(path: &str) -> (String, Option<String>) {
    let trimmed = path.trim_start_matches('/');
    match trimmed.split_once('/') {
        Some((bucket, key)) => (bucket.to_string(), Some(key.to_string())),
        None => (trimmed.to_string(), None),
    }
}

// ---------------------------------------------------------------------------
// Handlers
// ---------------------------------------------------------------------------

/// `GET /` or `GET /{bucket}` (with or without `?list-type=2`) —
/// ListObjectsV2. Walks the served root recursively and renders the
/// `ListBucketResult` XML, honouring an optional `prefix` query parameter.
async fn list_objects(State(st): State<S3State>, req: Request) -> Response {
    if let Some(resp) = authorize(&st, &req) {
        return resp;
    }
    let uri = req.uri();
    let (bucket, _) = split_bucket_key(uri.path());
    let prefix = query_param(uri.query(), "prefix").unwrap_or_default();
    // A page at a time, as S3 answers, with the token for the next: every
    // key came at once, whatever `max-keys` asked (Gemini's review, O-4).
    let max_keys = query_param(uri.query(), "max-keys")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(LIST_MAX_KEYS)
        .clamp(1, LIST_MAX_KEYS);
    let after = query_param(uri.query(), "continuation-token")
        .and_then(|token| token_key(&token))
        .or_else(|| query_param(uri.query(), "start-after"));

    // The walk on the blocking pool: it read the whole tree on the async
    // worker, stalling every other connection on slow storage (O-4).
    let root = st.root.clone();
    let listed = tokio::task::spawn_blocking(move || {
        let mut entries = Vec::new();
        collect_entries(&root, &root, &mut entries).map(|()| entries)
    })
    .await
    .unwrap_or_else(|e| Err(std::io::Error::other(e)));
    let mut entries = match listed {
        Ok(entries) => entries,
        Err(e) => {
            st.metrics.record_error();
            return s3_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "InternalError",
                &e.to_string(),
            );
        }
    };
    entries.retain(|e| e.key.starts_with(&prefix));
    if let Some(after) = &after {
        entries.retain(|e| e.key.as_str() > after.as_str());
    }
    entries.sort_by(|a, b| a.key.cmp(&b.key));
    let truncated = entries.len() > max_keys;
    entries.truncate(max_keys);
    let next = if truncated {
        entries.last().map(|e| key_token(&e.key))
    } else {
        None
    };

    s3_xml_response(
        StatusCode::OK,
        render_list_xml(&bucket, &prefix, &entries, max_keys, next.as_deref()),
    )
}

/// The most keys one ListObjectsV2 page holds, as S3's.
const LIST_MAX_KEYS: usize = 1000;

/// A continuation token: the page's last key, hex, so it travels in a query
/// string whatever the key holds.
fn key_token(key: &str) -> String {
    key.bytes().map(|b| format!("{b:02x}")).collect()
}

/// The key a continuation token names, if it is one of ours.
fn token_key(token: &str) -> Option<String> {
    if !token.len().is_multiple_of(2) {
        return None;
    }
    let bytes = (0..token.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(token.get(i..i + 2)?, 16).ok())
        .collect::<Option<Vec<u8>>>()?;
    String::from_utf8(bytes).ok()
}

/// `GET /{bucket}/{*key}` — GetObject. Returns the file bytes (200) or a
/// `NoSuchKey` error (404).
async fn get_object(State(st): State<S3State>, req: Request) -> Response {
    if let Some(resp) = authorize(&st, &req) {
        return resp;
    }
    let (_, raw_key) = split_bucket_key(req.uri().path());
    let Some(raw_key) = raw_key else {
        return s3_error(StatusCode::NOT_FOUND, "NoSuchKey", "the key does not exist");
    };
    let Some(path) = resolve_key(&st.root, &raw_key) else {
        return access_denied();
    };

    // `resolve_key` is lexical only — it cannot see a symlink or Windows
    // junction *under* the root whose target is outside it.
    if crate::jail::ensure_within_root_async(path.clone(), st.root.to_path_buf())
        .await
        .is_err()
    {
        return access_denied();
    }

    // Stat first and refuse anything that is not a regular file.
    // `fs::read` on a directory errors with `PermissionDenied` on
    // Windows and `IsADirectory` on Linux — neither is `NotFound`, so
    // both fell through to the generic arm and a `GET` of a directory
    // key returned **500** plus an `errors_total` bump. `head_object`
    // gets this right, so GET and HEAD disagreed on the same key.
    match tokio::fs::metadata(&path).await {
        Ok(m) if !m.is_file() => {
            return s3_error(StatusCode::NOT_FOUND, "NoSuchKey", "the key does not exist");
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return s3_error(StatusCode::NOT_FOUND, "NoSuchKey", "the key does not exist");
        }
        _ => {}
    }

    // Streamed from the file, its length given: the whole object was read
    // into memory before a byte was sent, and a large one could exhaust it
    // (Gemini's review, O-4).
    let opened = match tokio::fs::File::open(&path).await {
        Ok(file) => file.metadata().await.map(|meta| (file, meta)),
        Err(e) => Err(e),
    };
    match opened {
        Ok((file, meta)) => {
            let modified = meta.modified().ok();
            let last_mod = modified.map(http_date).unwrap_or_default();
            let etag_val = content_etag(meta.len(), modified);
            (
                StatusCode::OK,
                [
                    (header::CONTENT_TYPE, "application/octet-stream".to_string()),
                    (header::CONTENT_LENGTH, meta.len().to_string()),
                    (header::LAST_MODIFIED, last_mod),
                    (header::ETAG, etag_val),
                ],
                axum::body::Body::from_stream(file_chunks(file)),
            )
                .into_response()
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            s3_error(StatusCode::NOT_FOUND, "NoSuchKey", "the key does not exist")
        }
        Err(e) => {
            st.metrics.record_error();
            s3_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "InternalError",
                &e.to_string(),
            )
        }
    }
}

/// A file's bytes, a chunk at a time, ending at its end or its first error.
fn file_chunks(
    file: tokio::fs::File,
) -> impl futures_util::Stream<Item = std::io::Result<bytes::Bytes>> + Send + 'static {
    use tokio::io::AsyncReadExt;
    futures_util::stream::unfold(Some(file), |file| async move {
        let mut file = file?;
        let mut buf = vec![0u8; 256 * 1024];
        match file.read(&mut buf).await {
            Ok(0) => None,
            Ok(n) => {
                buf.truncate(n);
                Some((Ok(bytes::Bytes::from(buf)), Some(file)))
            }
            Err(e) => Some((Err(e), None)),
        }
    })
}

/// `HEAD /{bucket}/{*key}` — object metadata (Content-Length, Last-Modified,
/// ETag) or 404. A HEAD response never carries a body, even on error.
async fn head_object(State(st): State<S3State>, req: Request) -> Response {
    if let Some(resp) = authorize(&st, &req) {
        return resp;
    }
    let (_, raw_key) = split_bucket_key(req.uri().path());
    let Some(raw_key) = raw_key else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Some(path) = resolve_key(&st.root, &raw_key) else {
        return StatusCode::FORBIDDEN.into_response();
    };
    // Same post-resolution containment re-check the GET path does.
    if crate::jail::ensure_within_root_async(path.clone(), st.root.to_path_buf())
        .await
        .is_err()
    {
        return StatusCode::FORBIDDEN.into_response();
    }

    match tokio::fs::metadata(&path).await {
        Ok(meta) if meta.is_file() => {
            let modified = meta.modified().ok();
            (
                StatusCode::OK,
                [
                    (header::CONTENT_LENGTH, meta.len().to_string()),
                    (header::CONTENT_TYPE, "application/octet-stream".to_string()),
                    (
                        header::LAST_MODIFIED,
                        modified.map(http_date).unwrap_or_default(),
                    ),
                    (header::ETAG, content_etag(meta.len(), modified)),
                ],
            )
                .into_response()
        }
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

/// `PUT /{bucket}/{*key}` — PutObject. Streams the body to `root/key`
/// (creating parent directories), returning 200 with an `ETag` header.
/// Longest `<hex-size>;chunk-signature=<sig>` line accepted. A real one
/// is well under 100 bytes; the cap stops a body that never sends a
/// newline from growing the header buffer without bound.
const MAX_CHUNK_HEADER: usize = 1024;

/// Where the decoder is within one `aws-chunked` frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ChunkState {
    /// Accumulating a `<hex-size>[;chunk-signature=...]` line.
    Header,
    /// Emitting payload; this many bytes of the current chunk remain.
    Data(u64),
    /// Consuming the CRLF that terminates chunk data.
    DataCrlf,
    /// The zero-length chunk arrived; the rest is trailer headers.
    Trailer,
}

/// Incremental decoder for the `aws-chunked` content encoding that the
/// AWS SDKs and `aws-cli` use whenever `x-amz-content-sha256` is one of
/// the `STREAMING-...` values — which is their default over plain HTTP.
///
/// The body on the wire is not the object. It is a sequence of
/// `<hex-size>;chunk-signature=<sig>\r\n<data>\r\n` frames terminated by a
/// zero-length chunk. Writing that verbatim — which is what happened
/// before this existed — stores the framing *inside* the object, so
/// every upload from a default-configured `aws-cli` landed corrupt.
///
/// On a signed upload (`STREAMING-AWS4-HMAC-SHA256-PAYLOAD`, with or
/// without a trailer) every chunk's signature is checked, chained from the
/// request's own, as AWS computes it ([`ChunkSigner`]); a chunk without one,
/// or with a wrong one, ends the upload (Gemini's review, S-21: they were
/// never checked, so a signed body could be changed on the way). The
/// unsigned forms carry none. `x-amz-decoded-content-length` is enforced by
/// the caller, so a truncated or padded body is rejected either way.
struct AwsChunkedDecoder {
    state: ChunkState,
    header: Vec<u8>,
    /// Present on a signed upload: the chain every chunk is checked against.
    signer: Option<ChunkSigner>,
}

/// The signature chain of a signed `aws-chunked` upload (S-21). Each chunk
/// signs `AWS4-HMAC-SHA256-PAYLOAD`, the request's date and scope, the
/// previous signature (the request's own, for the first chunk), the empty
/// hash and the chunk's own SHA-256, with the request's signing key.
struct ChunkSigner {
    signing_key: Vec<u8>,
    amz_date: String,
    scope: String,
    previous: String,
    /// The SHA-256 of the chunk being read, and the signature it claimed.
    chunk: Sha256,
    claimed: Option<String>,
}

impl ChunkSigner {
    fn new(
        secret: &str,
        amz_date: &str,
        date: &str,
        region: &str,
        service: &str,
        seed_signature: &str,
    ) -> Self {
        Self {
            signing_key: derive_signing_key(secret, date, region, service),
            amz_date: amz_date.to_string(),
            scope: format!("{date}/{region}/{service}/aws4_request"),
            previous: seed_signature.to_ascii_lowercase(),
            chunk: Sha256::new(),
            claimed: None,
        }
    }

    /// A chunk begins, claiming `signature`.
    fn begin(&mut self, signature: Option<&str>) -> Result<(), &'static str> {
        let signature = signature.ok_or("a signed upload's chunk carries no signature")?;
        self.claimed = Some(signature.to_ascii_lowercase());
        self.chunk = Sha256::new();
        Ok(())
    }

    /// The chunk is whole: its signature must be the one the chain gives.
    fn end(&mut self) -> Result<(), &'static str> {
        let digest = hex::encode(std::mem::take(&mut self.chunk).finalize());
        let string_to_sign = format!(
            "AWS4-HMAC-SHA256-PAYLOAD\n{}\n{}\n{}\n{EMPTY_PAYLOAD_SHA256}\n{digest}",
            self.amz_date, self.scope, self.previous
        );
        let signature = hex::encode(hmac_sha256(&self.signing_key, string_to_sign.as_bytes()));
        let claimed = self.claimed.take().unwrap_or_default();
        if !ct_eq(&signature, &claimed) {
            return Err("a chunk's signature does not match");
        }
        self.previous = signature;
        Ok(())
    }
}

impl AwsChunkedDecoder {
    fn new() -> Self {
        Self {
            state: ChunkState::Header,
            header: Vec::new(),
            signer: None,
        }
    }

    /// A decoder for a signed upload: every chunk is checked by `signer`.
    fn signed(signer: ChunkSigner) -> Self {
        Self {
            signer: Some(signer),
            ..Self::new()
        }
    }

    /// Feed raw wire bytes; append any decoded payload to `out`.
    fn push(&mut self, input: &[u8], out: &mut Vec<u8>) -> Result<(), &'static str> {
        let mut rest = input;
        loop {
            match self.state {
                ChunkState::Trailer => return Ok(()),
                ChunkState::Header => {
                    let Some(nl) = rest.iter().position(|&b| b == b'\n') else {
                        self.header.extend_from_slice(rest);
                        if self.header.len() > MAX_CHUNK_HEADER {
                            return Err("aws-chunked header line too long");
                        }
                        return Ok(());
                    };
                    self.header.extend_from_slice(&rest[..nl]);
                    rest = &rest[nl + 1..];
                    if self.header.len() > MAX_CHUNK_HEADER {
                        return Err("aws-chunked header line too long");
                    }
                    let line = std::mem::take(&mut self.header);
                    let line = line.strip_suffix(b"\r").unwrap_or(&line);
                    // An empty line between frames is tolerated; a size of
                    // zero ends the payload.
                    if line.is_empty() {
                        continue;
                    }
                    // `<hex-size>` optionally followed by `;chunk-signature=...`.
                    let (size_part, extension) = match line.iter().position(|&b| b == b';') {
                        Some(i) => (&line[..i], &line[i + 1..]),
                        None => (line, &[][..]),
                    };
                    let size_str = std::str::from_utf8(size_part)
                        .map_err(|_| "aws-chunked size is not valid utf-8")?;
                    let size = u64::from_str_radix(size_str.trim(), 16)
                        .map_err(|_| "aws-chunked size is not valid hex")?;
                    if let Some(signer) = self.signer.as_mut() {
                        let signature = std::str::from_utf8(extension)
                            .ok()
                            .and_then(|ext| ext.trim().strip_prefix("chunk-signature="));
                        signer.begin(signature)?;
                        // The final, empty chunk is signed too.
                        if size == 0 {
                            signer.end()?;
                        }
                    }
                    self.state = if size == 0 {
                        ChunkState::Trailer
                    } else {
                        ChunkState::Data(size)
                    };
                }
                ChunkState::Data(remaining) => {
                    if rest.is_empty() {
                        return Ok(());
                    }
                    let take = std::cmp::min(remaining, rest.len() as u64);
                    let take_usize = usize::try_from(take).unwrap_or(usize::MAX);
                    if let Some(signer) = self.signer.as_mut() {
                        signer.chunk.update(&rest[..take_usize]);
                    }
                    out.extend_from_slice(&rest[..take_usize]);
                    rest = &rest[take_usize..];
                    self.state = if remaining == take {
                        if let Some(signer) = self.signer.as_mut() {
                            signer.end()?;
                        }
                        ChunkState::DataCrlf
                    } else {
                        ChunkState::Data(remaining - take)
                    };
                }
                ChunkState::DataCrlf => {
                    // Skip the CR and/or LF closing the chunk data.
                    let Some(nl) = rest.iter().position(|&b| b == b'\n') else {
                        return Ok(());
                    };
                    rest = &rest[nl + 1..];
                    self.state = ChunkState::Header;
                }
            }
        }
    }

    /// True once the terminating zero-length chunk has been seen.
    fn finished(&self) -> bool {
        self.state == ChunkState::Trailer
    }
}

/// Rejected with 403 when the server is read-only.
async fn put_object(State(st): State<S3State>, req: Request) -> Response {
    if let Some(resp) = authorize(&st, &req) {
        return resp;
    }
    // The SigV4 canonical request folds in whatever the client *claims*
    // the body hashes to. Capture that claim now so the streaming write
    // below can check it — otherwise a captured signature replays with
    // an arbitrary body, because nothing else binds the two.
    let claimed_sha256 = match claimed_payload_hash(&st, &req) {
        Ok(claimed) => claimed,
        Err(why) => return s3_error(StatusCode::BAD_REQUEST, "InvalidArgument", why),
    };
    if st.readonly {
        return s3_error(StatusCode::FORBIDDEN, "AccessDenied", "server is read-only");
    }

    // `PUT ?partNumber=&uploadId=` is UploadPart, not PutObject. The
    // AWS SDKs and `aws-cli` switch to multipart above 8 MB without
    // being asked, so without this branch every large upload from a
    // default-configured client got a 405 and no explanation.
    let query = req.uri().query().map(str::to_owned);
    if let (Some(part), Some(upload)) = (
        query_param(query.as_deref(), "partNumber"),
        query_param(query.as_deref(), "uploadId"),
    ) {
        return upload_part(st, req, &part, &upload).await;
    }

    let (_, raw_key) = split_bucket_key(req.uri().path());
    let Some(raw_key) = raw_key else {
        return s3_error(
            StatusCode::BAD_REQUEST,
            "InvalidRequest",
            "missing object key",
        );
    };
    let Some(path) = resolve_key(&st.root, &raw_key) else {
        return access_denied();
    };

    // Jail check BEFORE create_dir_all: creating the parent first meant
    // `PUT /bucket/link/evil/x.txt`, where `link` escapes the root, made
    // `<target>/evil` on disk before the 403 was returned.
    if crate::jail::ensure_within_root_async(path.clone(), st.root.to_path_buf())
        .await
        .is_err()
    {
        return access_denied();
    }
    if let Some(parent) = path.parent() {
        if let Err(e) = tokio::fs::create_dir_all(parent).await {
            st.metrics.record_error();
            return s3_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "InternalError",
                &e.to_string(),
            );
        }
        // Re-check: create_dir_all may have materialised a path that
        // now resolves differently.
        if crate::jail::ensure_within_root_async(path.clone(), st.root.to_path_buf())
            .await
            .is_err()
        {
            return access_denied();
        }
    }

    // Stage to a temp file and rename only once the body is complete and
    // its digest verified. Writing straight to `path` meant a failed PUT
    // destroyed the object that was already there: `File::create`
    // truncates, and a digest mismatch then deleted it outright. Real S3
    // leaves the previous object intact.
    let staging = staging_path(&path);
    let file = match create_staging(&staging).await {
        Ok(f) => f,
        Err(e) => {
            st.metrics.record_error();
            return s3_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "InternalError",
                &e.to_string(),
            );
        }
    };

    let (file, outcome) =
        match stream_body_into(&st, req, file, &staging, claimed_sha256.as_deref()).await {
            Ok(v) => v,
            Err(resp) => return resp,
        };

    // Body is complete and its digest checked — publish atomically. Only
    // now does the previously-stored object get replaced.
    drop(file);
    if let Err(e) = tokio::fs::rename(&staging, &path).await {
        let _ = tokio::fs::remove_file(&staging).await;
        st.metrics.record_error();
        return s3_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "InternalError",
            &e.to_string(),
        );
    }

    st.metrics.record_copy(outcome.bytes);
    // `file` was dropped by the rename above; stat the published path.
    let modified = tokio::fs::metadata(&path)
        .await
        .ok()
        .and_then(|m| m.modified().ok());
    (
        StatusCode::OK,
        [(header::ETAG, content_etag(outcome.bytes, modified))],
    )
        .into_response()
}

/// A staging name for an upload to `path` that no other upload uses: the
/// key's whole file name, this process and a counter. The name replaced the
/// extension and used only the process id, so two uploads to one key, or to
/// `foo.txt` and `foo.png`, truncated, interleaved and deleted each other's
/// staging file (Gemini's review, B-36).
fn staging_path(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    path.with_file_name(format!("{name}.freally-part-{}", unique_suffix()))
}

/// `<pid>-<n>`, never the same twice in this process.
fn unique_suffix() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    format!(
        "{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )
}

/// Create a staging file that must not exist yet: never someone else's.
async fn create_staging(path: &Path) -> std::io::Result<tokio::fs::File> {
    tokio::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .await
}

/// `DELETE /{bucket}/{*key}` — DeleteObject. Removes the file and returns
/// 204; like S3, a delete of an absent key is idempotent (still 204).
/// Rejected with 403 when the server is read-only.
async fn delete_object(State(st): State<S3State>, req: Request) -> Response {
    if let Some(resp) = authorize(&st, &req) {
        return resp;
    }
    if st.readonly {
        return s3_error(StatusCode::FORBIDDEN, "AccessDenied", "server is read-only");
    }

    // `DELETE ?uploadId=` is AbortMultipartUpload. Clients send it when
    // a transfer is cancelled or a part fails permanently; without it,
    // the staging directory stays on disk forever.
    if let Some(upload_id) = query_param(req.uri().query(), "uploadId") {
        return abort_multipart(&st, &upload_id).await;
    }
    let (_, raw_key) = split_bucket_key(req.uri().path());
    let Some(raw_key) = raw_key else {
        return s3_error(
            StatusCode::BAD_REQUEST,
            "InvalidRequest",
            "missing object key",
        );
    };
    let Some(path) = resolve_key(&st.root, &raw_key) else {
        return access_denied();
    };
    // A delete must not follow a link out of the served root either.
    if crate::jail::ensure_within_root_async(path.clone(), st.root.to_path_buf())
        .await
        .is_err()
    {
        return access_denied();
    }

    match tokio::fs::remove_file(&path).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        // Idempotent: deleting a missing key is success in S3.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            StatusCode::NO_CONTENT.into_response()
        }
        Err(e) => {
            st.metrics.record_error();
            s3_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "InternalError",
                &e.to_string(),
            )
        }
    }
}

// ---------------------------------------------------------------------------
// AWS Signature V4 verification
// ---------------------------------------------------------------------------

/// Gate a request against the configured auth mode. Returns `Some(403)` when
/// it should be rejected, `None` when it passes.
fn authorize(st: &S3State, req: &Request) -> Option<Response> {
    match &*st.auth {
        AuthMode::None => None,
        // a blank secret key lets anyone compute the signature (S-20)
        AuthMode::Basic { .. } if st.auth.secret_missing() => Some(s3_error(
            StatusCode::FORBIDDEN,
            "AccessDenied",
            "the server has no secret key set",
        )),
        AuthMode::Basic { user, password } => verify_sigv4(req, user, password),
        // `serve()` rejects an S3 + Bearer config up-front, so this arm is
        // unreachable in practice; deny defensively (rather than panic, or
        // silently serve open) so a caller bypassing `serve()` can't run
        // an authenticated config wide open.
        AuthMode::Bearer { .. } => Some(s3_error(
            StatusCode::FORBIDDEN,
            "AccessDenied",
            "bearer auth is not supported for S3",
        )),
    }
}

/// Parsed fields of an `Authorization: AWS4-HMAC-SHA256 …` header.
struct ParsedAuth {
    akid: String,
    date: String,
    region: String,
    service: String,
    signed_headers: Vec<String>,
    signature: String,
}

/// Verify an AWS SigV4 signature. `akid_want` / `secret` are the configured
/// access-key-id and secret (`AuthMode::Basic`'s `user` / `password`).
/// Returns `Some(403)` on any failure (missing / malformed header, wrong
/// access key, or signature mismatch) and `None` when the signature is valid.
fn verify_sigv4(req: &Request, akid_want: &str, secret: &str) -> Option<Response> {
    let headers = req.headers();
    let Some(auth_header) = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
    else {
        return Some(s3_error(
            StatusCode::FORBIDDEN,
            "AccessDenied",
            "missing Authorization header",
        ));
    };
    let Some(parsed) = parse_auth_header(auth_header) else {
        return Some(s3_error(
            StatusCode::FORBIDDEN,
            "AccessDenied",
            "malformed Authorization header",
        ));
    };

    // Wrong / unknown access key id is reported distinctly from a signature
    // mismatch, matching real S3.
    if !ct_eq(&parsed.akid, akid_want) {
        return Some(s3_error(
            StatusCode::FORBIDDEN,
            "InvalidAccessKeyId",
            "the access key id does not exist",
        ));
    }

    let Some(amz_date) = headers.get("x-amz-date").and_then(|v| v.to_str().ok()) else {
        return Some(s3_error(
            StatusCode::FORBIDDEN,
            "AccessDenied",
            "missing x-amz-date header",
        ));
    };

    // `x-amz-date` went into the string-to-sign but was never compared
    // against the clock, so a signature stayed valid forever. This
    // surface speaks plaintext HTTP, so one observed request could be
    // replayed indefinitely — with a different body, since the payload
    // hash is also client-asserted (see `put_object`). AWS enforces a
    // 15-minute window; do the same, and require the header's date half
    // to agree with the credential scope's.
    match parse_amz_date(amz_date) {
        Some(ts) => {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            if (now - ts).abs() > MAX_CLOCK_SKEW_SECS {
                return Some(s3_error(
                    StatusCode::FORBIDDEN,
                    "RequestTimeTooSkewed",
                    "the request date is outside the accepted window",
                ));
            }
        }
        None => {
            return Some(s3_error(
                StatusCode::FORBIDDEN,
                "AccessDenied",
                "malformed x-amz-date header",
            ));
        }
    }
    if !amz_date.starts_with(&parsed.date) {
        return Some(s3_error(
            StatusCode::FORBIDDEN,
            "AccessDenied",
            "x-amz-date disagrees with the credential scope date",
        ));
    }

    // Payload hash is taken verbatim from the header (`UNSIGNED-PAYLOAD` or
    // the hex SHA-256 of the body); absent → the empty-body hash.
    // `put_object` re-hashes the streamed body and rejects a mismatch, so
    // this value cannot be asserted freely on a write.
    let payload_hash = headers
        .get("x-amz-content-sha256")
        .and_then(|v| v.to_str().ok())
        .unwrap_or(EMPTY_PAYLOAD_SHA256);

    let sig_mismatch = || {
        s3_error(
            StatusCode::FORBIDDEN,
            "SignatureDoesNotMatch",
            "the request signature does not match",
        )
    };

    // Canonical request. The canonical URI is the path exactly as received
    // (S3 single-encodes, and the client signed the same on-the-wire form).
    let path = req.uri().path();
    let canonical_uri = if path.is_empty() { "/" } else { path };
    let canonical_query = canonical_query_string(req.uri().query().unwrap_or(""));
    let Some((canonical_headers, signed_headers)) =
        canonical_headers(headers, &parsed.signed_headers)
    else {
        return Some(sig_mismatch());
    };
    let canonical_request = format!(
        "{}\n{canonical_uri}\n{canonical_query}\n{canonical_headers}\n{signed_headers}\n{payload_hash}",
        req.method().as_str(),
    );

    // String to sign.
    let scope = format!(
        "{}/{}/{}/aws4_request",
        parsed.date, parsed.region, parsed.service
    );
    let hashed_request = hex::encode(Sha256::digest(canonical_request.as_bytes()));
    let string_to_sign = format!("AWS4-HMAC-SHA256\n{amz_date}\n{scope}\n{hashed_request}");

    // Derived signing key → signature → constant-time compare.
    let signing_key = derive_signing_key(secret, &parsed.date, &parsed.region, &parsed.service);
    let signature = hex::encode(hmac_sha256(&signing_key, string_to_sign.as_bytes()));
    if ct_eq(&signature, &parsed.signature) {
        None
    } else {
        Some(sig_mismatch())
    }
}

/// Parse `AWS4-HMAC-SHA256 Credential=<akid>/<date>/<region>/<service>/aws4_request,
/// SignedHeaders=<a;b;c>, Signature=<hex>` into its fields.
fn parse_auth_header(header: &str) -> Option<ParsedAuth> {
    let rest = header.strip_prefix("AWS4-HMAC-SHA256")?.trim_start();
    let (mut credential, mut signed, mut signature) = (None, None, None);
    for part in rest.split(',') {
        let part = part.trim();
        if let Some(v) = part.strip_prefix("Credential=") {
            credential = Some(v);
        } else if let Some(v) = part.strip_prefix("SignedHeaders=") {
            signed = Some(v);
        } else if let Some(v) = part.strip_prefix("Signature=") {
            signature = Some(v);
        }
    }

    let mut cred = credential?.split('/');
    let akid = cred.next()?.to_string();
    let date = cred.next()?.to_string();
    let region = cred.next()?.to_string();
    let service = cred.next()?.to_string();
    cred.next()?; // the `aws4_request` terminator must be present.

    Some(ParsedAuth {
        akid,
        date,
        region,
        service,
        signed_headers: signed?.split(';').map(str::to_string).collect(),
        signature: signature?.to_string(),
    })
}

/// Build the canonical-headers block and the `;`-joined signed-header list
/// from the request, for the header names the signature claims to cover.
/// Returns `None` if a signed header is absent or non-ASCII.
fn canonical_headers(headers: &HeaderMap, signed: &[String]) -> Option<(String, String)> {
    let mut names: Vec<String> = signed.iter().map(|s| s.to_ascii_lowercase()).collect();
    names.sort();
    names.dedup();

    let mut block = String::new();
    for name in &names {
        // Every value of a repeated header, comma-joined, each trimmed and
        // its runs of spaces made one, as SigV4 signs them: only the first
        // was taken, and such a request never matched (Gemini's review, B-112).
        let mut values = Vec::new();
        for value in headers.get_all(name.as_str()) {
            let value = value.to_str().ok()?;
            values.push(value.split_whitespace().collect::<Vec<_>>().join(" "));
        }
        if values.is_empty() {
            return None;
        }
        block.push_str(name);
        block.push(':');
        block.push_str(&values.join(","));
        block.push('\n');
    }
    Some((block, names.join(";")))
}

/// Build the SigV4 canonical query string: each parameter decoded then
/// RFC 3986-re-encoded, sorted by encoded name (then value), `&`-joined.
fn canonical_query_string(query: &str) -> String {
    if query.is_empty() {
        return String::new();
    }
    let mut pairs: Vec<(String, String)> = query
        .split('&')
        .filter(|s| !s.is_empty())
        .map(|kv| {
            let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
            (uri_encode(&decode(k)), uri_encode(&decode(v)))
        })
        .collect();
    pairs.sort();
    pairs
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("&")
}

/// `HMAC-SHA256(key, data)`. HMAC accepts a key of any length, so the keying
/// step never fails.
fn hmac_sha256(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut mac = HmacSha256::new_from_slice(key).expect("HMAC accepts keys of any length");
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

/// Derive the SigV4 signing key:
/// `HMAC(HMAC(HMAC(HMAC("AWS4"+secret, date), region), service), "aws4_request")`.
fn derive_signing_key(secret: &str, date: &str, region: &str, service: &str) -> Vec<u8> {
    let k_date = hmac_sha256(format!("AWS4{secret}").as_bytes(), date.as_bytes());
    let k_region = hmac_sha256(&k_date, region.as_bytes());
    let k_service = hmac_sha256(&k_region, service.as_bytes());
    hmac_sha256(&k_service, b"aws4_request")
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// One file discovered while walking the served root for a listing.
struct Entry {
    key: String,
    size: u64,
    modified: Option<SystemTime>,
    etag: String,
}

/// Recursively collect every regular file under `dir` as a key relative to
/// `root` (with `/` separators). `DirEntry::file_type` does not follow
/// symlinks, so a symlink (neither a plain file nor a real dir here) is
/// skipped — the listing never escapes the jail through one.
/// Deepest directory nesting the listing will descend.
///
/// Bounds both stack depth and the cost of a single listing; a
/// pathological tree (or one containing a directory cycle reached some
/// other way) cannot take the process down.
const LIST_MAX_DEPTH: usize = 64;

// ---------------------------------------------------------------------------
// Multipart upload
// ---------------------------------------------------------------------------

/// Staging directory for in-flight multipart uploads, relative to the
/// served root.
///
/// Under the root rather than in the system temp dir so that assembling
/// the finished object is a same-filesystem operation, and so a large
/// upload is bounded by the space the user actually gave us rather than
/// by whatever `/tmp` happens to have. `list_objects` filters it out —
/// a half-finished upload is not an object.
const MULTIPART_DIR: &str = ".freally-uploads";

/// S3 allows part numbers 1..=10000.
const MAX_PART_NUMBER: u32 = 10_000;

/// Mint an upload id: 16 random bytes, hex.
///
/// It names a directory, so it is generated here and validated on the
/// way back in — never taken from the client on trust.
fn new_upload_id() -> String {
    use rand::RngExt;
    let raw: [u8; 16] = rand::rng().random();
    hex::encode(raw)
}

/// Resolve the staging directory for `upload_id`, or `None` if the id is
/// not one we could have issued.
///
/// The id arrives on a query string and is used as a path component, so
/// the shape check is the jail: exactly 32 lowercase hex characters
/// cannot contain a separator, a `..`, a drive prefix or a NUL.
fn upload_dir(root: &Path, upload_id: &str) -> Option<PathBuf> {
    let valid = upload_id.len() == 32
        && upload_id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    if !valid {
        return None;
    }
    Some(root.join(MULTIPART_DIR).join(upload_id))
}

/// Remove one upload staging directory, and the parent that holds them
/// if this was the last one.
///
/// Without the second step an empty `.freally-uploads` accumulates
/// under the served root and never goes away. `remove_dir` fails
/// harmlessly when another upload is still in flight, which is exactly
/// the behaviour wanted — no locking, no racing a concurrent create.
async fn discard_upload_dir(root: &Path, dir: &Path) {
    let _ = tokio::fs::remove_dir_all(dir).await;
    let _ = tokio::fs::remove_dir(root.join(MULTIPART_DIR)).await;
}

/// Part file name. Zero-padded so a plain lexical sort is ascending by
/// part number, which is the order S3 requires the parts be joined in.
fn part_file(dir: &Path, part_number: u32) -> PathBuf {
    dir.join(format!("{part_number:05}.part"))
}

/// Sidecar holding the ETag we returned for a part, so CompleteMultipart
/// can check the client is completing the upload it actually made.
fn part_etag_file(dir: &Path, part_number: u32) -> PathBuf {
    dir.join(format!("{part_number:05}.etag"))
}

/// `POST /{bucket}/{*key}` — CreateMultipartUpload (`?uploads`) or
/// CompleteMultipartUpload (`?uploadId=`).
async fn post_object(State(st): State<S3State>, req: Request) -> Response {
    if let Some(resp) = authorize(&st, &req) {
        return resp;
    }
    if st.readonly {
        return s3_error(StatusCode::FORBIDDEN, "AccessDenied", "server is read-only");
    }
    let query = req.uri().query().map(str::to_owned);
    if let Some(upload_id) = query_param(query.as_deref(), "uploadId") {
        return complete_multipart(st, req, &upload_id).await;
    }
    if query.as_deref().is_some_and(|q| {
        q.split('&')
            .any(|kv| kv == "uploads" || kv.starts_with("uploads="))
    }) {
        return create_multipart(st, req).await;
    }
    s3_error(
        StatusCode::BAD_REQUEST,
        "InvalidRequest",
        "POST on an object requires ?uploads or ?uploadId=",
    )
}

/// CreateMultipartUpload. Allocates the staging directory and hands back
/// the id every later part must carry.
async fn create_multipart(st: S3State, req: Request) -> Response {
    let (bucket, raw_key) = split_bucket_key(req.uri().path());
    let Some(raw_key) = raw_key else {
        return s3_error(
            StatusCode::BAD_REQUEST,
            "InvalidRequest",
            "missing object key",
        );
    };
    // Validate the destination NOW, not at completion. Discovering the
    // key is out of bounds only after the client has uploaded gigabytes
    // wastes their time and our disk.
    let Some(dest) = resolve_key(&st.root, &raw_key) else {
        return access_denied();
    };
    if crate::jail::ensure_within_root_async(dest.clone(), st.root.to_path_buf())
        .await
        .is_err()
    {
        return access_denied();
    }

    let upload_id = new_upload_id();
    let Some(dir) = upload_dir(&st.root, &upload_id) else {
        st.metrics.record_error();
        return s3_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "InternalError",
            "could not allocate an upload id",
        );
    };
    if let Err(e) = tokio::fs::create_dir_all(&dir).await {
        st.metrics.record_error();
        return s3_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "InternalError",
            &e.to_string(),
        );
    }
    // Remember where this upload is destined, so CompleteMultipartUpload
    // does not have to trust the key on that request to match this one.
    if let Err(e) = tokio::fs::write(dir.join("key"), raw_key.as_bytes()).await {
        st.metrics.record_error();
        let _ = tokio::fs::remove_dir_all(&dir).await;
        return s3_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "InternalError",
            &e.to_string(),
        );
    }

    s3_xml_response(
        StatusCode::OK,
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
             <InitiateMultipartUploadResult>\
             <Bucket>{}</Bucket><Key>{}</Key><UploadId>{}</UploadId>\
             </InitiateMultipartUploadResult>",
            xml_escape(&bucket),
            xml_escape(&raw_key),
            xml_escape(&upload_id),
        ),
    )
}

/// UploadPart. Stores one numbered part and returns its ETag.
async fn upload_part(st: S3State, req: Request, part: &str, upload_id: &str) -> Response {
    let Ok(part_number) = part.parse::<u32>() else {
        return s3_error(
            StatusCode::BAD_REQUEST,
            "InvalidArgument",
            "partNumber must be a number",
        );
    };
    if part_number == 0 || part_number > MAX_PART_NUMBER {
        return s3_error(
            StatusCode::BAD_REQUEST,
            "InvalidArgument",
            "partNumber must be between 1 and 10000",
        );
    }
    let Some(dir) = upload_dir(&st.root, upload_id) else {
        return s3_error(
            StatusCode::NOT_FOUND,
            "NoSuchUpload",
            "the upload id is not valid",
        );
    };
    if !tokio::fs::try_exists(&dir).await.unwrap_or(false) {
        return s3_error(
            StatusCode::NOT_FOUND,
            "NoSuchUpload",
            "no such upload, or it has already been completed or aborted",
        );
    }

    let claimed_sha256 = match claimed_payload_hash(&st, &req) {
        Ok(claimed) => claimed,
        Err(why) => return s3_error(StatusCode::BAD_REQUEST, "InvalidArgument", why),
    };

    let dest = part_file(&dir, part_number);
    let file = match tokio::fs::File::create(&dest).await {
        Ok(f) => f,
        Err(e) => {
            st.metrics.record_error();
            return s3_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "InternalError",
                &e.to_string(),
            );
        }
    };
    // Same body handling as PutObject: a part arrives `aws-chunked` too,
    // and its digest is covered by the same signature.
    let (file, outcome) =
        match stream_body_into(&st, req, file, &dest, claimed_sha256.as_deref()).await {
            Ok(v) => v,
            Err(resp) => return resp,
        };
    drop(file);

    let etag = outcome.sha256_hex;
    if let Err(e) = tokio::fs::write(part_etag_file(&dir, part_number), etag.as_bytes()).await {
        st.metrics.record_error();
        let _ = tokio::fs::remove_file(&dest).await;
        return s3_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "InternalError",
            &e.to_string(),
        );
    }

    (
        StatusCode::OK,
        [(header::ETAG, format!("\"{etag}\""))],
        axum::body::Body::empty(),
    )
        .into_response()
}

/// CompleteMultipartUpload. Joins the named parts, in ascending part
/// order, into the object the upload was created for.
async fn complete_multipart(st: S3State, req: Request, upload_id: &str) -> Response {
    let Some(dir) = upload_dir(&st.root, upload_id) else {
        return s3_error(
            StatusCode::NOT_FOUND,
            "NoSuchUpload",
            "the upload id is not valid",
        );
    };
    let Ok(raw_key) = tokio::fs::read_to_string(dir.join("key")).await else {
        return s3_error(
            StatusCode::NOT_FOUND,
            "NoSuchUpload",
            "no such upload, or it has already been completed or aborted",
        );
    };

    // The body's hash, as the signature covered it (S-21: it was never
    // checked, so a captured Complete could carry another part list).
    let claimed_sha256 = match claimed_payload_hash(&st, &req) {
        Ok(claimed) => claimed,
        Err(msg) => {
            return s3_error(StatusCode::BAD_REQUEST, "InvalidArgument", msg);
        }
    };
    // Read the part list the client is asking us to assemble.
    let body = match axum::body::to_bytes(req.into_body(), 1 << 20).await {
        Ok(b) => b,
        Err(_) => {
            return s3_error(
                StatusCode::BAD_REQUEST,
                "MalformedXML",
                "could not read the CompleteMultipartUpload body",
            );
        }
    };
    if let Some(want) = claimed_sha256
        .as_deref()
        .filter(|c| c.len() == 64 && c.bytes().all(|b| b.is_ascii_hexdigit()))
        && !ct_eq(&hex::encode(Sha256::digest(&body)), want)
    {
        return s3_error(
            StatusCode::BAD_REQUEST,
            "XAmzContentSHA256Mismatch",
            "the provided x-amz-content-sha256 does not match the body",
        );
    }
    let requested = parse_complete_parts(&String::from_utf8_lossy(&body));
    if requested.is_empty() {
        return s3_error(
            StatusCode::BAD_REQUEST,
            "MalformedXML",
            "the CompleteMultipartUpload body named no parts",
        );
    }
    // S3 requires ascending part numbers, and joining them in any other
    // order would silently produce a corrupt object.
    if requested.windows(2).any(|w| w[0].0 >= w[1].0) {
        return s3_error(
            StatusCode::BAD_REQUEST,
            "InvalidPartOrder",
            "parts must be listed in ascending partNumber order",
        );
    }

    // Every named part must exist and carry the ETag we handed out.
    // Without this a client could complete an upload with parts it never
    // sent, or with a stale part from a retry it thought had failed.
    for (number, want_etag) in &requested {
        let stored = tokio::fs::read_to_string(part_etag_file(&dir, *number))
            .await
            .unwrap_or_default();
        if stored.is_empty() {
            return s3_error(
                StatusCode::BAD_REQUEST,
                "InvalidPart",
                &format!("part {number} was never uploaded"),
            );
        }
        if let Some(want) = want_etag
            && !ct_eq(&stored, want)
        {
            return s3_error(
                StatusCode::BAD_REQUEST,
                "InvalidPart",
                &format!("the ETag given for part {number} is not the one we returned"),
            );
        }
    }

    let Some(dest) = resolve_key(&st.root, raw_key.trim()) else {
        return access_denied();
    };
    if crate::jail::ensure_within_root_async(dest.clone(), st.root.to_path_buf())
        .await
        .is_err()
    {
        return access_denied();
    }
    if let Some(parent) = dest.parent() {
        if let Err(e) = tokio::fs::create_dir_all(parent).await {
            st.metrics.record_error();
            return s3_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "InternalError",
                &e.to_string(),
            );
        }
        if crate::jail::ensure_within_root_async(dest.clone(), st.root.to_path_buf())
            .await
            .is_err()
        {
            return access_denied();
        }
    }

    // Assemble into a staging file and rename, so a failure part-way
    // through never replaces a good object with a truncated one.
    // Its own name: a CompleteMultipartUpload sent twice assembled both
    // into one `assembled` file (B-36).
    let staging = dir.join(format!("assembled-{}", unique_suffix()));
    let mut out = match create_staging(&staging).await {
        Ok(f) => f,
        Err(e) => {
            st.metrics.record_error();
            return s3_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "InternalError",
                &e.to_string(),
            );
        }
    };
    let mut total: u64 = 0;
    let mut etag_input = Vec::new();
    for (number, _) in &requested {
        let src = part_file(&dir, *number);
        let mut part = match tokio::fs::File::open(&src).await {
            Ok(f) => f,
            Err(e) => {
                st.metrics.record_error();
                drop(out);
                let _ = tokio::fs::remove_file(&staging).await;
                return s3_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "InternalError",
                    &e.to_string(),
                );
            }
        };
        match tokio::io::copy(&mut part, &mut out).await {
            Ok(n) => total += n,
            Err(e) => {
                st.metrics.record_error();
                drop(out);
                let _ = tokio::fs::remove_file(&staging).await;
                return s3_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "InternalError",
                    &e.to_string(),
                );
            }
        }
        etag_input.extend_from_slice(
            tokio::fs::read_to_string(part_etag_file(&dir, *number))
                .await
                .unwrap_or_default()
                .as_bytes(),
        );
    }
    if let Err(e) = out.flush().await {
        st.metrics.record_error();
        drop(out);
        let _ = tokio::fs::remove_file(&staging).await;
        return s3_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "InternalError",
            &e.to_string(),
        );
    }
    drop(out);

    if let Err(e) = tokio::fs::rename(&staging, &dest).await {
        st.metrics.record_error();
        let _ = tokio::fs::remove_file(&staging).await;
        return s3_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "InternalError",
            &e.to_string(),
        );
    }
    // The upload is finished either way now; leaving the staging
    // directory behind would show up as disk the user cannot account for.
    discard_upload_dir(&st.root, &dir).await;
    st.metrics.record_copy(total);

    // S3 renders a multipart ETag as `<digest>-<part count>`; clients use
    // the suffix to tell a multipart object from a plain one.
    let mut h = Sha256::new();
    h.update(&etag_input);
    let digest = hex::encode(h.finalize());
    let etag = format!("{}-{}", &digest[..32], requested.len());

    let (bucket, _) = split_bucket_key("/");
    let _ = bucket;
    s3_xml_response(
        StatusCode::OK,
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
             <CompleteMultipartUploadResult>\
             <Key>{}</Key><ETag>&quot;{}&quot;</ETag>\
             </CompleteMultipartUploadResult>",
            xml_escape(raw_key.trim()),
            xml_escape(&etag),
        ),
    )
}

/// AbortMultipartUpload — drop the staging directory and everything in it.
async fn abort_multipart(st: &S3State, upload_id: &str) -> Response {
    let Some(dir) = upload_dir(&st.root, upload_id) else {
        return s3_error(
            StatusCode::NOT_FOUND,
            "NoSuchUpload",
            "the upload id is not valid",
        );
    };
    if !tokio::fs::try_exists(&dir).await.unwrap_or(false) {
        return s3_error(
            StatusCode::NOT_FOUND,
            "NoSuchUpload",
            "no such upload, or it has already been completed or aborted",
        );
    }
    discard_upload_dir(&st.root, &dir).await;
    StatusCode::NO_CONTENT.into_response()
}

/// Pull `(part number, ETag)` pairs out of a CompleteMultipartUpload body.
///
/// Deliberately a scan rather than a parser. The document is a flat list
/// of `<Part><PartNumber>N</PartNumber><ETag>"..."</ETag></Part>`, the
/// only fields that matter are those two, and adding an XML parser to
/// this crate to read them would be a larger attack surface than the
/// thing it parses. Anything unrecognised is ignored, and a body that
/// yields no parts is rejected by the caller.
fn parse_complete_parts(xml: &str) -> Vec<(u32, Option<String>)> {
    let mut out = Vec::new();
    for chunk in xml.split("<Part>").skip(1) {
        let Some(number) = tag_value(chunk, "PartNumber").and_then(|v| v.trim().parse().ok())
        else {
            continue;
        };
        let etag = tag_value(chunk, "ETag").map(|v| {
            // Clients quote the ETag, and some escape the quotes as
            // entities; we stored the bare hex.
            v.trim()
                .trim_start_matches("&quot;")
                .trim_end_matches("&quot;")
                .trim_matches('"')
                .to_string()
        });
        out.push((number, etag));
    }
    out
}

/// Text between `<tag>` and `</tag>`, first occurrence only.
fn tag_value(chunk: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = chunk.find(&open)? + open.len();
    let end = chunk[start..].find(&close)? + start;
    Some(chunk[start..end].to_string())
}

/// What a successfully-received body amounted to.
struct BodyOutcome {
    /// Bytes actually written, after any `aws-chunked` framing came off.
    bytes: u64,
    /// SHA-256 of those bytes, hex. Always computed: PutObject may not
    /// need it, but UploadPart uses it as the part ETag, and hashing a
    /// stream we are already writing to disk is not the expensive part.
    sha256_hex: String,
}

/// The chunk-signature chain for a signed streaming upload: the request's
/// signing key, date and scope, seeded with its Authorization signature.
/// `None` when the server has no signed access, or the request's headers do
/// not give the chain (they were already checked by `authorize`).
fn chunk_signer(st: &S3State, req: &Request) -> Option<ChunkSigner> {
    let AuthMode::Basic { password, .. } = &*st.auth else {
        return None;
    };
    let headers = req.headers();
    let auth = parse_auth_header(headers.get(header::AUTHORIZATION)?.to_str().ok()?)?;
    let amz_date = headers.get("x-amz-date")?.to_str().ok()?;
    Some(ChunkSigner::new(
        password,
        amz_date,
        &auth.date,
        &auth.region,
        &auth.service,
        &auth.signature,
    ))
}

/// Stream `req`'s body into `file`, undoing `aws-chunked` framing and
/// enforcing whatever the client claimed about the payload.
///
/// Shared by PutObject and UploadPart. They take the same body shapes
/// from the AWS SDKs, so the framing, the digest check and the
/// `x-amz-decoded-content-length` check have to behave identically —
/// otherwise starting a multipart upload becomes the way to bypass the
/// checks a plain PUT is subject to.
///
/// Takes `file` by value and hands it back on success: on Windows the
/// handle must be closed before the caller can rename or delete the
/// path, so ownership has to be explicit. On failure the partial file
/// is closed and removed here, and the caller is given the response to
/// return.
async fn stream_body_into(
    st: &S3State,
    req: Request,
    mut file: tokio::fs::File,
    staging: &Path,
    claimed_sha256: Option<&str>,
) -> Result<(tokio::fs::File, BodyOutcome), Response> {
    // Hash as we stream so the claimed payload digest can be checked
    // without buffering the upload.
    let verify_digest =
        claimed_sha256.filter(|c| c.len() == 64 && c.bytes().all(|b| b.is_ascii_hexdigit()));
    let mut hasher = Sha256::new();

    // `STREAMING-AWS4-HMAC-SHA256-PAYLOAD` and
    // `STREAMING-UNSIGNED-PAYLOAD-TRAILER` mean the body is
    // `aws-chunked`-framed rather than the raw object. Those values are
    // not 64 hex characters, so they fall out of `verify_digest` above —
    // but the framing still has to come back off before the bytes hit
    // the file, or the object is stored with chunk headers baked in.
    let mut chunked = claimed_sha256
        .is_some_and(|c| c.starts_with("streaming-"))
        .then(AwsChunkedDecoder::new);
    // A signed streaming upload has every chunk checked (S-21).
    if claimed_sha256.is_some_and(|c| c.starts_with("streaming-aws4-hmac-sha256-payload")) {
        match chunk_signer(st, &req) {
            Some(signer) => chunked = Some(AwsChunkedDecoder::signed(signer)),
            None => {
                st.metrics.record_error();
                drop(file);
                let _ = tokio::fs::remove_file(staging).await;
                return Err(s3_error(
                    StatusCode::FORBIDDEN,
                    "AccessDenied",
                    "a signed streaming upload needs the server's signed access",
                ));
            }
        }
    }
    // The object length the client promises, once the framing is off.
    let decoded_len: Option<u64> = req
        .headers()
        .get("x-amz-decoded-content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.trim().parse().ok());

    // Every failure below closes the handle and removes the partial
    // file before answering.
    macro_rules! fail {
        ($file:expr, $status:expr, $code:expr, $msg:expr) => {{
            st.metrics.record_error();
            drop($file);
            let _ = tokio::fs::remove_file(staging).await;
            return Err(s3_error($status, $code, $msg));
        }};
    }

    let mut body = req.into_body();
    let mut written: u64 = 0;
    let mut decoded = Vec::new();
    loop {
        match body.frame().await {
            Some(Ok(frame)) => {
                if let Ok(raw) = frame.into_data() {
                    let data: bytes::Bytes = if let Some(dec) = chunked.as_mut() {
                        decoded.clear();
                        if let Err(msg) = dec.push(&raw, &mut decoded) {
                            fail!(file, StatusCode::BAD_REQUEST, "IncompleteBody", msg);
                        }
                        bytes::Bytes::copy_from_slice(&decoded)
                    } else {
                        raw
                    };
                    if data.is_empty() {
                        continue;
                    }
                    hasher.update(&data);
                    if let Err(e) = file.write_all(&data).await {
                        let msg = e.to_string();
                        fail!(
                            file,
                            StatusCode::INTERNAL_SERVER_ERROR,
                            "InternalError",
                            &msg
                        );
                    }
                    written += data.len() as u64;
                }
            }
            Some(Err(_)) => {
                fail!(
                    file,
                    StatusCode::BAD_REQUEST,
                    "IncompleteBody",
                    "error reading request body"
                );
            }
            None => break,
        }
    }
    if let Err(e) = file.flush().await {
        let msg = e.to_string();
        fail!(
            file,
            StatusCode::INTERNAL_SERVER_ERROR,
            "InternalError",
            &msg
        );
    }

    // A framed upload must have ended on its zero-length chunk, and must
    // have produced exactly the number of bytes the client promised.
    // This is what binds body to signature on the streaming path, where
    // there is no whole-body digest to compare against.
    if let Some(dec) = chunked.as_ref() {
        let complete = dec.finished();
        let length_ok = decoded_len.is_none_or(|want| want == written);
        if !complete || !length_ok {
            fail!(
                file,
                StatusCode::BAD_REQUEST,
                "IncompleteBody",
                "aws-chunked body was truncated or did not match \
                 x-amz-decoded-content-length"
            );
        }
    }

    let sha256_hex = hex::encode(hasher.finalize());

    // Signature covered the *claimed* digest; make the body match it or
    // the write never happened. Without this, one observed authenticated
    // PUT could be replayed forever with attacker-chosen content.
    if let Some(want) = verify_digest
        && !ct_eq(&sha256_hex, want)
    {
        fail!(
            file,
            StatusCode::BAD_REQUEST,
            "XAmzContentSHA256Mismatch",
            "the provided x-amz-content-sha256 does not match the body"
        );
    }

    Ok((
        file,
        BodyOutcome {
            bytes: written,
            sha256_hex,
        },
    ))
}

fn collect_entries(root: &Path, dir: &Path, out: &mut Vec<Entry>) -> std::io::Result<()> {
    collect_entries_depth(root, dir, out, 0)
}

fn collect_entries_depth(
    root: &Path,
    dir: &Path,
    out: &mut Vec<Entry>,
    depth: usize,
) -> std::io::Result<()> {
    if depth >= LIST_MAX_DEPTH {
        return Ok(());
    }
    // A single unreadable entry must not fail the whole listing. This
    // used to `?` on `read_dir`, `file_type` and `metadata`, so one
    // permission-denied file or subfolder anywhere in the tree turned
    // the entire ListObjectsV2 into a 500 — the rest of the bucket
    // became invisible because of one file the operator could not read.
    let Ok(reader) = std::fs::read_dir(dir) else {
        return Ok(());
    };
    for entry in reader {
        let Ok(entry) = entry else { continue };
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        if file_type.is_dir() {
            // In-flight multipart uploads stage under the root so the
            // final assembly is a same-filesystem rename. They are not
            // objects, so they must not appear in a listing — a client
            // that saw them would try to GET a part that vanishes the
            // moment the upload completes.
            if depth == 0 && path.file_name().is_some_and(|n| n == MULTIPART_DIR) {
                continue;
            }
            collect_entries_depth(root, &path, out, depth + 1)?;
        } else if file_type.is_file() {
            let Ok(rel) = path.strip_prefix(root) else {
                continue;
            };
            let Ok(meta) = entry.metadata() else { continue };
            let modified = meta.modified().ok();
            out.push(Entry {
                key: rel.to_string_lossy().replace('\\', "/"),
                size: meta.len(),
                modified,
                etag: content_etag(meta.len(), modified),
            });
        }
    }
    Ok(())
}

/// Render the `ListBucketResult` XML for a ListObjectsV2 response.
fn render_list_xml(
    bucket: &str,
    prefix: &str,
    entries: &[Entry],
    max_keys: usize,
    next_token: Option<&str>,
) -> String {
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    out.push_str("<ListBucketResult xmlns=\"http://s3.amazonaws.com/doc/2006-03-01/\">");
    out.push_str(&format!("<Name>{}</Name>", xml_escape(bucket)));
    out.push_str(&format!("<Prefix>{}</Prefix>", xml_escape(prefix)));
    // `IsTruncated` says whether a page follows, and the token names it:
    // a client that trusts `IsTruncated` stops there, so it must never say
    // false over a partial bucket (O-4: pages, where every key came at once).
    out.push_str(&format!("<KeyCount>{}</KeyCount>", entries.len()));
    out.push_str(&format!(
        "<MaxKeys>{max_keys}</MaxKeys><IsTruncated>{}</IsTruncated>",
        next_token.is_some(),
    ));
    if let Some(token) = next_token {
        out.push_str(&format!(
            "<NextContinuationToken>{}</NextContinuationToken>",
            xml_escape(token)
        ));
    }
    for e in entries {
        let modified = e.modified.map(rfc3339).unwrap_or_default();
        out.push_str(&format!(
            "<Contents><Key>{}</Key><LastModified>{modified}</LastModified>\
             <ETag>{}</ETag><Size>{}</Size><StorageClass>STANDARD</StorageClass></Contents>",
            xml_escape(&e.key),
            xml_escape(&e.etag),
            e.size,
        ));
    }
    out.push_str("</ListBucketResult>");
    out
}

/// An opaque, content-derived ETag (quoted hex). Real S3 returns the MD5 of
/// the object; we derive a stable token from size + mtime instead, which is
/// cheap (no second read) and sufficient for an opaque cache validator.
fn content_etag(size: u64, modified: Option<SystemTime>) -> String {
    let nanos = modified
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let digest = Sha256::digest(format!("{size}-{nanos}").as_bytes());
    format!("\"{}\"", hex::encode(&digest[..16]))
}

/// Look up a query parameter by name, returning its percent-decoded value.
fn query_param(query: Option<&str>, key: &str) -> Option<String> {
    query?.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        (k == key).then(|| decode(v))
    })
}

/// Percent-decode a string (lossily for invalid UTF-8).
fn decode(s: &str) -> String {
    percent_decode_str(s).decode_utf8_lossy().into_owned()
}

/// RFC 3986-encode a string, leaving only the unreserved set unescaped.
fn uri_encode(s: &str) -> String {
    utf8_percent_encode(s, SIGV4_UNRESERVED).to_string()
}

/// Minimal XML text escaping for keys / names embedded in the listing.
fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(c),
        }
    }
    out
}

/// An `application/xml` response with `body` and `status`.
fn s3_xml_response(status: StatusCode, body: String) -> Response {
    (
        status,
        [(header::CONTENT_TYPE, "application/xml".to_string())],
        body,
    )
        .into_response()
}

/// An S3 `<Error>` XML response.
fn s3_error(status: StatusCode, code: &str, message: &str) -> Response {
    let body = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Error><Code>{}</Code><Message>{}</Message></Error>",
        xml_escape(code),
        xml_escape(message),
    );
    s3_xml_response(status, body)
}

/// The 403 returned when a key escapes the served root.
fn access_denied() -> Response {
    s3_error(
        StatusCode::FORBIDDEN,
        "AccessDenied",
        "the key escapes the served root",
    )
}

/// Constant-time string compare via the workspace's shared `subtle`
/// primitive — same construction as the HTTP / SFTP paths.
fn ct_eq(a: &str, b: &str) -> bool {
    a.as_bytes().ct_eq(b.as_bytes()).into()
}

/// Format a `SystemTime` as RFC 3339 UTC (`YYYY-MM-DDThh:mm:ssZ`) for the
/// listing's `<LastModified>`.
fn rfc3339(t: SystemTime) -> String {
    let secs = t
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let (y, mo, d) = civil_from_days(secs.div_euclid(86_400));
    let tod = secs.rem_euclid(86_400);
    let (h, mi, s) = (tod / 3600, (tod % 3600) / 60, tod % 60);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

/// Format a `SystemTime` as an HTTP IMF-fixdate (`Last-Modified` header).
fn http_date(t: SystemTime) -> String {
    const WD: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const MO: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let secs = t
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let days = secs.div_euclid(86_400);
    let (y, mo, d) = civil_from_days(days);
    let tod = secs.rem_euclid(86_400);
    let (h, mi, s) = (tod / 3600, (tod % 3600) / 60, tod % 60);
    // 1970-01-01 was a Thursday (index 4).
    let wd = WD[(days.rem_euclid(7) + 4) as usize % 7];
    let mo = MO[(mo - 1) as usize];
    format!("{wd}, {d:02} {mo} {y:04} {h:02}:{mi:02}:{s:02} GMT")
}

/// Civil date `(year, month, day)` from a count of days since the Unix epoch
/// (Howard Hinnant's `civil_from_days`).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[cfg(test)]
mod tests {
    /// B-36 (Gemini, 2026-12-01): staging names replaced the extension and
    /// used only the process id, so two uploads to one key, or to `foo.txt`
    /// and `foo.png`, truncated, interleaved and deleted each other's file.
    /// B-112 (Gemini, 2026-12-01): SigV4 signs every value of a repeated
    /// header, comma-joined, with runs of spaces made one; only the first
    /// was taken, so such a request never matched its signature.
    #[test]
    fn a_repeated_signed_header_is_signed_whole() {
        use axum::http::{HeaderMap, HeaderValue};
        let mut headers = HeaderMap::new();
        headers.append("x-amz-meta-a", HeaderValue::from_static("one"));
        headers.append("x-amz-meta-a", HeaderValue::from_static("  two   words "));
        headers.append("host", HeaderValue::from_static("h"));
        let (block, signed) =
            super::canonical_headers(&headers, &["x-amz-meta-a".into(), "Host".into()]).unwrap();
        assert_eq!(block, "host:h\nx-amz-meta-a:one,two words\n");
        assert_eq!(signed, "host;x-amz-meta-a");
    }

    /// O-4 (Gemini, 2026-12-01): a GET read the whole object into memory,
    /// and a listing walked the tree on the async worker.
    #[test]
    fn a_get_streams_and_a_listing_walks_off_the_worker() {
        let src = include_str!("s3.rs");
        let body = |name: &str| {
            let start = src.find(&format!("async fn {name}(")).unwrap();
            &src[start..start + src[start..].find("\n}\n").unwrap()]
        };
        assert!(!body("get_object").contains("tokio::fs::read("));
        assert!(body("get_object").contains("Body::from_stream("));
        assert!(body("list_objects").contains("spawn_blocking("));
    }

    #[test]
    fn every_upload_stages_under_its_own_name() {
        let txt = super::staging_path(std::path::Path::new("bucket/foo.txt"));
        let png = super::staging_path(std::path::Path::new("bucket/foo.png"));
        let again = super::staging_path(std::path::Path::new("bucket/foo.txt"));
        assert_ne!(txt, png, "keys sharing a stem");
        assert_ne!(txt, again, "two uploads to one key");
        assert!(txt.to_string_lossy().contains("foo.txt"), "{txt:?}");
    }
    use super::*;

    /// Feed a body through the decoder in one shot.
    fn decode_all(input: &[u8]) -> Result<Vec<u8>, &'static str> {
        let mut d = AwsChunkedDecoder::new();
        let mut out = Vec::new();
        d.push(input, &mut out)?;
        assert!(d.finished(), "decoder should have seen the final chunk");
        Ok(out)
    }

    /// The shape `aws-cli` actually sends when
    /// `x-amz-content-sha256: STREAMING-AWS4-HMAC-SHA256-PAYLOAD`.
    /// Written to disk verbatim, the chunk headers ended up inside the
    /// stored object.
    #[test]
    fn aws_chunked_strips_framing() {
        let sig = "chunk-signature=0123456789abcdef0123456789abcdef\
0123456789abcdef0123456789abcdef";
        let body = format!("5;{sig}\r\nhello\r\n6;{sig}\r\n world\r\n0;{sig}\r\n\r\n");
        let out = decode_all(body.as_bytes()).expect("decode");
        assert_eq!(out, b"hello world");
    }

    /// AWS's own example of a signed streaming upload ("Signature
    /// Calculations for the Authorization Header: Transferring Payload in
    /// Multiple Chunks"): 64 KiB then 1 KiB of `a`, then the final chunk.
    fn aws_example() -> (ChunkSigner, Vec<u8>, Vec<u8>) {
        let signer = ChunkSigner::new(
            "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY",
            "20130524T000000Z",
            "20130524",
            "us-east-1",
            "s3",
            "4f232c4386841ef735655705268965c44a0e4690baa4adea153f7db9fa80a0a9",
        );
        let first = vec![b'a'; 65536];
        let second = vec![b'a'; 1024];
        let mut body = Vec::new();
        body.extend_from_slice(b"10000;chunk-signature=ad80c730a21e5b8d04586a2213dd63b9a0e99e0e2307b0ade35a65485a288648\r\n");
        body.extend_from_slice(&first);
        body.extend_from_slice(b"\r\n400;chunk-signature=0055627c9e194cb4542bae2aa5492e3c1575bbb81b612b7d234b86a503ef5497\r\n");
        body.extend_from_slice(&second);
        body.extend_from_slice(b"\r\n0;chunk-signature=b6c6ea8a5354eaf15b3cb7646744f4275b71ea724fed81ceb9323e279d449df9\r\n\r\n");
        let mut object = first;
        object.extend_from_slice(&second);
        (signer, body, object)
    }

    /// S-21 (Gemini, 2026-12-01): a signed streaming upload's chunk
    /// signatures were never checked, so its body could be changed on the
    /// way. Each chunk's signature now chains from the request's, as AWS
    /// computes it.
    #[test]
    fn signed_chunks_are_checked_against_aws_own_example() {
        let (signer, body, object) = aws_example();
        let mut d = AwsChunkedDecoder::signed(signer);
        let mut out = Vec::new();
        d.push(&body, &mut out).expect("AWS's example verifies");
        assert!(d.finished());
        assert_eq!(out, object);
    }

    #[test]
    fn a_changed_chunk_or_a_missing_signature_is_refused() {
        let (signer, mut body, _) = aws_example();
        let at = body.len() - 200;
        body[at] = b'b';
        let mut d = AwsChunkedDecoder::signed(signer);
        assert!(d.push(&body, &mut Vec::new()).is_err(), "a changed byte");

        let (signer, _, _) = aws_example();
        let mut d = AwsChunkedDecoder::signed(signer);
        assert!(
            d.push(b"5\r\nhello\r\n0\r\n\r\n", &mut Vec::new()).is_err(),
            "no signature"
        );
    }

    /// `STREAMING-UNSIGNED-PAYLOAD-TRAILER` omits the signature suffix
    /// and appends trailer headers after the zero chunk.
    #[test]
    fn aws_chunked_handles_unsigned_trailer_form() {
        let body = "b\r\nhello world\r\n0\r\nx-amz-checksum-crc32:abcd\r\n\r\n";
        let out = decode_all(body.as_bytes()).expect("decode");
        assert_eq!(out, b"hello world");
    }

    /// Real bodies arrive split across arbitrary frame boundaries — the
    /// decoder has to hold state across a header, a chunk, and a CRLF
    /// that each land in different reads.
    #[test]
    fn aws_chunked_survives_arbitrary_splits() {
        let body = b"5;chunk-signature=aa\r\nhello\r\n6;chunk-signature=bb\r\n world\r\n0;chunk-signature=cc\r\n\r\n";
        for split in 1..body.len() {
            let mut d = AwsChunkedDecoder::new();
            let mut out = Vec::new();
            d.push(&body[..split], &mut out).expect("first half");
            d.push(&body[split..], &mut out).expect("second half");
            assert_eq!(out, b"hello world", "split at {split}");
            assert!(d.finished(), "split at {split}");
        }
    }

    /// A body that stops before its terminating chunk must not read as
    /// complete — that is what the caller turns into an IncompleteBody.
    #[test]
    fn aws_chunked_truncated_body_is_not_finished() {
        let mut d = AwsChunkedDecoder::new();
        let mut out = Vec::new();
        d.push(b"5;chunk-signature=aa\r\nhel", &mut out)
            .expect("partial");
        assert!(!d.finished());
        assert_eq!(out, b"hel");
    }

    #[test]
    fn aws_chunked_rejects_a_bad_size_line() {
        let mut d = AwsChunkedDecoder::new();
        let mut out = Vec::new();
        assert!(
            d.push(b"zzz;chunk-signature=aa\r\nhi\r\n", &mut out)
                .is_err()
        );
    }

    fn canonical_root() -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(dir.path()).unwrap();
        (dir, root)
    }

    /// S-21 (Gemini, 2026-12-01): a CompleteMultipartUpload body was never
    /// hashed, so a captured, signed Complete could carry another part list.
    #[tokio::test]
    async fn a_complete_body_is_held_to_its_payload_hash() {
        let root = tempfile::tempdir().unwrap();
        let id = "0123456789abcdef0123456789abcdef";
        let dir = root.path().join(MULTIPART_DIR).join(id);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("key"), "object").unwrap();
        let state = S3State {
            root: Arc::new(root.path().to_path_buf()),
            auth: Arc::new(AuthMode::Basic {
                user: "u".into(),
                password: "p".into(),
            }),
            readonly: false,
            metrics: Arc::new(MetricsRegistry::default()),
        };
        let signed_for = hex::encode(Sha256::digest(b"<CompleteMultipartUpload/>"));
        let req = Request::builder()
            .method("POST")
            .uri(format!("/bucket/object?uploadId={id}"))
            .header("x-amz-content-sha256", signed_for)
            .body(axum::body::Body::from(
                "<CompleteMultipartUpload><Part><PartNumber>1</PartNumber></Part></CompleteMultipartUpload>",
            ))
            .unwrap();
        let resp = complete_multipart(state, req, id).await;
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
        let body = axum::body::to_bytes(resp.into_body(), 1 << 16)
            .await
            .unwrap();
        assert!(
            String::from_utf8_lossy(&body).contains("XAmzContentSHA256Mismatch"),
            "{}",
            String::from_utf8_lossy(&body)
        );
    }

    /// S-21 (Gemini, 2026-12-01): a signed write without
    /// `x-amz-content-sha256` was signed over the empty-body hash, but its
    /// body went unchecked, so a captured signature took any body; a value
    /// that was neither a hash nor a known mode skipped the check as well.
    #[test]
    fn a_signed_write_is_held_to_its_payload_hash() {
        let state = |auth: AuthMode| S3State {
            root: Arc::new(PathBuf::new()),
            auth: Arc::new(auth),
            readonly: false,
            metrics: Arc::new(MetricsRegistry::default()),
        };
        let request = |claim: Option<&str>| {
            let mut builder = Request::builder().method("PUT").uri("/bucket/key");
            if let Some(claim) = claim {
                builder = builder.header("x-amz-content-sha256", claim);
            }
            builder.body(axum::body::Body::empty()).unwrap()
        };
        let signed = state(AuthMode::Basic {
            user: "u".into(),
            password: "p".into(),
        });
        assert_eq!(
            claimed_payload_hash(&signed, &request(None))
                .ok()
                .flatten()
                .as_deref(),
            Some(EMPTY_PAYLOAD_SHA256),
            "absent: the empty body it was signed over"
        );
        assert!(claimed_payload_hash(&signed, &request(Some("anything"))).is_err());
        assert!(claimed_payload_hash(&signed, &request(Some("UNSIGNED-PAYLOAD"))).is_ok());
        let open = state(AuthMode::None);
        assert_eq!(
            claimed_payload_hash(&open, &request(None)).ok().flatten(),
            None,
            "no auth: nothing was signed"
        );
    }

    #[test]
    fn jail_rejects_traversal_absolute_and_encoded() {
        let (_dir, root) = canonical_root();

        // `..` traversal — literal and percent-encoded — plus an absolute
        // key all escape the jail and must be denied.
        for bad in [
            "../etc/passwd",
            "..%2f..%2fetc",
            "..%2F..%2Fetc%2Fpasswd",
            "/etc/passwd",
            "a/../../b",
        ] {
            assert!(
                resolve_key(&root, bad).is_none(),
                "escape `{bad}` must be denied"
            );
        }

        // A Windows drive-absolute key parses as a `Prefix` only on Windows.
        #[cfg(windows)]
        assert!(
            resolve_key(&root, "C:%5CWindows").is_none(),
            "drive-absolute key must be denied"
        );

        // S-7 (Gemini, 2026-12-01): a key that comes back to the root itself
        // names no object; a PUT staged it as a sibling of the root, outside
        // the jail.
        for root_itself in [".", "a/..", "a/b/../..", "./."] {
            assert!(
                resolve_key(&root, root_itself).is_none(),
                "`{root_itself}` is the root, not an object under it"
            );
        }

        // A legitimate nested key resolves under the served root.
        let ok = resolve_key(&root, "dir/obj.bin").expect("legit key resolves");
        assert!(ok.starts_with(&root));
        assert!(ok.ends_with("obj.bin"));

        // An in-bounds `..` that stays under the root is fine.
        let inbounds = resolve_key(&root, "a/../b").expect("in-bounds key resolves");
        assert!(inbounds.starts_with(&root));
        assert!(inbounds.ends_with("b"));

        // S-21: see `a_signed_write_is_held_to_its_payload_hash` for the
        // payload half. The multipart staging folder is the
        // server's own, not an object: a client could read, overwrite or
        // delete another upload's parts through it.
        for staging in [
            ".freally-uploads/abc/part-1",
            "a/../.freally-uploads/abc/key",
            ".FREALLY-UPLOADS/abc/key",
        ] {
            assert!(
                resolve_key(&root, staging).is_none(),
                "`{staging}` is the staging folder"
            );
        }
    }

    #[test]
    fn split_bucket_key_shapes() {
        assert_eq!(split_bucket_key("/"), (String::new(), None));
        assert_eq!(split_bucket_key("/bucket"), ("bucket".into(), None));
        assert_eq!(
            split_bucket_key("/bucket/a/b.bin"),
            ("bucket".into(), Some("a/b.bin".into()))
        );
    }

    #[test]
    fn sigv4_signing_key_matches_reference() {
        // Known-answer test pinning the full HMAC-SHA256 signing chain
        // (kDate → kRegion → kService → kSigning → signature) against an
        // independent reference computed with Python's `hmac`/`hashlib`
        // standard library for AWS's canonical example secret + scope
        // (`wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY`, 20150830 / us-east-1 /
        // iam) and the documented string-to-sign. Any divergence in the key
        // derivation or the `"AWS4"` prefix would change this digest.
        let key = derive_signing_key(
            "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY",
            "20150830",
            "us-east-1",
            "iam",
        );
        let string_to_sign = "AWS4-HMAC-SHA256\n20150830T123600Z\n20150830/us-east-1/iam/aws4_request\nf536975d06c0309214f805bb90ccff089219ecd68b2577efef23edd43b7e1a59";
        let signature = hex::encode(hmac_sha256(&key, string_to_sign.as_bytes()));
        assert_eq!(
            signature,
            "33f5dad2191de0cb4b7ab912f876876c2c4f72e2991a458f9499233c7b992438"
        );
    }

    #[test]
    fn parse_auth_header_extracts_fields() {
        let h = "AWS4-HMAC-SHA256 Credential=AKID/20240101/us-east-1/s3/aws4_request, \
                 SignedHeaders=host;x-amz-content-sha256;x-amz-date, Signature=abc123";
        let p = parse_auth_header(h).expect("parses");
        assert_eq!(p.akid, "AKID");
        assert_eq!(p.date, "20240101");
        assert_eq!(p.region, "us-east-1");
        assert_eq!(p.service, "s3");
        assert_eq!(
            p.signed_headers,
            vec!["host", "x-amz-content-sha256", "x-amz-date"]
        );
        assert_eq!(p.signature, "abc123");

        assert!(parse_auth_header("Basic dXNlcjpwdw==").is_none());
    }

    #[test]
    fn xml_escape_escapes_markup() {
        assert_eq!(xml_escape("a&b<c>\"'"), "a&amp;b&lt;c&gt;&quot;&apos;");
    }
}
