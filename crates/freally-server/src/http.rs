//! Phase 48 — the shared axum/hyper listener for the file-serving
//! protocols (WebDAV and plain HTTP GET/PUT) plus `/metrics`.
//!
//! File access is delegated to `dav-server`'s [`DavHandler`] over a
//! [`LocalFs`] rooted at [`ServerConfig::root`]. The handler is mounted as
//! the router *fallback* so every method/path (`PROPFIND`, `PUT`, `GET`,
//! `MKCOL`, …) reaches it, while `/metrics` keeps a dedicated `GET` route.
//! Writes bump the shared [`MetricsRegistry`]; `readonly` rejects write
//! methods before they touch the filesystem; `auth` gates everything
//! except `/metrics` (left open for scrapers). S3 (a distinct REST/XML
//! API) and SFTP are rejected by [`crate::serve`], not served here.

use std::path::Path;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::{Context, Poll};

use axum::Router;
use axum::extract::{Request, State};
use axum::http::{HeaderMap, Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use bytes::Bytes;
use dav_server::fakels::FakeLs;
use dav_server::localfs::LocalFs;
use dav_server::{DavHandler, DavMethodSet};
use http_body::{Body as HttpBody, Frame};

use crate::{AuthMode, MetricsRegistry, Protocol, ServerConfig, ServerError};

/// State shared with every request handler.
#[derive(Clone)]
struct HttpState {
    metrics: Arc<MetricsRegistry>,
    auth: Arc<AuthMode>,
    readonly: bool,
    /// `Some` when WebDAV or plain-HTTP file access is enabled.
    dav: Option<Arc<DavHandler>>,
    /// No password on a loopback address: answer only requests addressed to this computer.
    this_computer_only: bool,
}

/// Build the axum router for the file-serving protocols.
pub(crate) fn build_router(
    config: &ServerConfig,
    metrics: Arc<MetricsRegistry>,
) -> Result<Router, ServerError> {
    // WebDAV and plain HTTP expose the same local filesystem (HTTP GET/PUT
    // is a subset of WebDAV), so one dav-backed handler serves both. S3 and
    // SFTP are rejected earlier in `serve()`, never reaching here.
    let serves_files = config
        .protocols
        .iter()
        .any(|p| matches!(p, Protocol::WebDav | Protocol::Http));
    // A root that isn't a folder is refused at the start, as S3's is: it
    // started a server that answered every request "not found" (Gemini's
    // review, B-112).
    if serves_files && !config.root.is_dir() {
        return Err(ServerError::Bind {
            addr: config.bind_addr.clone(),
            message: format!("served root {:?} is not a folder", config.root),
        });
    }
    let dav = serves_files.then(|| {
        Arc::new(build_dav(
            &config.root,
            dav_methods(&config.protocols, config.readonly),
        ))
    });

    let this_computer_only = matches!(config.auth, AuthMode::None)
        && config
            .bind_addr
            .parse::<std::net::SocketAddr>()
            .is_ok_and(|a| a.ip().is_loopback());
    let state = HttpState {
        metrics,
        auth: Arc::new(config.auth.clone()),
        readonly: config.readonly,
        dav,
        this_computer_only,
    };

    Ok(Router::new()
        .route("/metrics", get(metrics_handler))
        .fallback(dav_fallback)
        .with_state(state))
}

/// The verbs the file handler answers. WebDAV's when it is chosen, plain
/// HTTP's (GET, HEAD, OPTIONS, and PUT unless read-only) when only HTTP
/// is: plain HTTP alone answered every WebDAV verb too, PROPFIND, MKCOL,
/// MOVE, LOCK and the rest (Gemini's review, B-112).
///
/// When `readonly`, the handler's own method set is read-only as well as
/// the caller-side check in `dav_fallback`: two independent gates, so one
/// of them missing a verb is no longer a write primitive.
fn dav_methods(protocols: &[Protocol], readonly: bool) -> DavMethodSet {
    match (protocols.contains(&Protocol::WebDav), readonly) {
        (true, false) => DavMethodSet::WEBDAV_RW,
        (true, true) => DavMethodSet::WEBDAV_RO,
        (false, false) => DavMethodSet::HTTP_RW,
        (false, true) => DavMethodSet::HTTP_RO,
    }
}

/// A `DavHandler` over the local filesystem rooted at `root`, with a fake
/// lock system so Windows / macOS WebDAV clients see locking support.
fn build_dav(root: &Path, methods: DavMethodSet) -> DavHandler {
    DavHandler::builder()
        .filesystem(LocalFs::new(root, false, false, cfg!(target_os = "macos")))
        .locksystem(FakeLs::new())
        .methods(methods)
        .build_handler()
}

/// `GET /metrics` — Prometheus text exposition. Intentionally unauthenticated
/// so a scraper can read it without the file-access credential.
async fn metrics_handler(State(state): State<HttpState>) -> Response {
    let body = state.metrics.snapshot().render_prometheus();
    (
        [(
            header::CONTENT_TYPE,
            "text/plain; version=0.0.4; charset=utf-8",
        )],
        body,
    )
        .into_response()
}

/// Fallback — every non-`/metrics` request. Authenticates, enforces
/// `readonly`, then delegates to the WebDAV handler, counting successful
/// writes (by bytes actually streamed) into the metrics registry.
async fn dav_fallback(State(state): State<HttpState>, req: Request) -> Response {
    if state.this_computer_only && !addressed_to_this_computer(&req) {
        return (
            StatusCode::FORBIDDEN,
            "with no password, this server answers only this computer's own name",
        )
            .into_response();
    }
    if let Some(resp) = check_auth(&state.auth, req.headers()) {
        return resp;
    }
    let Some(dav) = state.dav.clone() else {
        return (StatusCode::NOT_FOUND, "no file protocol enabled").into_response();
    };

    let method = req.method().clone();
    if state.readonly && is_write_method(&method) {
        return (StatusCode::FORBIDDEN, "server is read-only").into_response();
    }

    // Count the bytes dav-server actually reads from the request body — works
    // for both Content-Length and chunked-transfer uploads, unlike trusting
    // the header.
    let counter = Arc::new(AtomicU64::new(0));
    let (parts, body) = req.into_parts();
    let req = Request::from_parts(
        parts,
        CountingBody {
            inner: body,
            counter: counter.clone(),
        },
    );

    // RAII so `active_jobs` is balanced even if this future is dropped
    // (client disconnects) before `dav.handle` returns.
    let _active = ActiveGuard::new(state.metrics.clone());
    let dav_resp = dav.handle(req).await;

    let status = dav_resp.status();
    if status.is_success() && method == Method::PUT {
        state.metrics.record_copy(counter.load(Ordering::Relaxed));
    } else if status.is_server_error() {
        state.metrics.record_error();
    }

    // dav-server's `Body` is `http_body::Body<Data = Bytes, Error = io::Error>`,
    // which axum's `Body::new` wraps directly.
    let (parts, body) = dav_resp.into_parts();
    Response::from_parts(parts, axum::body::Body::new(body))
}

/// ⛔ Found by the closeout's review (2026-12-05): with no password on a loopback address,
/// loopback alone does not keep a web page out. A page open in the person's browser can give a
/// name of its own that resolves to 127.0.0.1 (DNS rebinding) and read the served folder; its
/// browser still names that page's host in `Host`. The person's own programs and browser tabs
/// address the server as `localhost` or a loopback address. Unlike S3, a browser is a rightful
/// client here, so only the name is checked, not `Origin`.
fn addressed_to_this_computer(req: &Request) -> bool {
    req.headers()
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .or_else(|| req.uri().authority().map(|a| a.as_str()))
        .is_some_and(crate::s3::names_this_computer)
}

/// RAII active-request guard: increments `active_jobs` on construction and
/// decrements on drop, so the gauge stays balanced even when the request
/// future is cancelled (client disconnect) before the handler completes.
struct ActiveGuard(Arc<MetricsRegistry>);

impl ActiveGuard {
    fn new(metrics: Arc<MetricsRegistry>) -> Self {
        metrics.inc_active();
        Self(metrics)
    }
}

impl Drop for ActiveGuard {
    fn drop(&mut self) {
        self.0.dec_active();
    }
}

/// An `http_body::Body` wrapper that tallies the bytes streamed through it
/// into a shared counter, so a PUT's recorded size is the bytes actually
/// written (no Content-Length required).
struct CountingBody<B> {
    inner: B,
    counter: Arc<AtomicU64>,
}

impl<B> HttpBody for CountingBody<B>
where
    B: HttpBody<Data = Bytes> + Unpin,
{
    type Data = Bytes;
    type Error = B::Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, Self::Error>>> {
        let this = &mut *self;
        match Pin::new(&mut this.inner).poll_frame(cx) {
            Poll::Ready(Some(Ok(frame))) => {
                if let Some(data) = frame.data_ref() {
                    this.counter.fetch_add(data.len() as u64, Ordering::Relaxed);
                }
                Poll::Ready(Some(Ok(frame)))
            }
            other => other,
        }
    }
}

/// WebDAV / HTTP methods that mutate the filesystem.
///
/// Deliberately an allow-list of the read-only verbs rather than a
/// deny-list of the mutating ones. The deny-list form omitted `PATCH`,
/// which dav-server routes to `handle_put` with `create = true` — so a
/// `--readonly` server accepted `PATCH` and let an unauthenticated LAN
/// client create files and write at arbitrary offsets. A deny-list is
/// wrong by construction here: every method dav-server gains in a future
/// release defaults to "permitted" until someone remembers to add it.
/// This way an unknown verb is refused instead.
fn is_write_method(method: &Method) -> bool {
    !matches!(method.as_str(), "GET" | "HEAD" | "OPTIONS" | "PROPFIND")
}

/// Enforce the configured auth mode against a request's headers. Returns
/// `Some(401)` when the request should be rejected, `None` when it passes.
pub(crate) fn check_auth(auth: &AuthMode, headers: &HeaderMap) -> Option<Response> {
    let authorized = !auth.secret_missing()
        && match auth {
            AuthMode::None => true,
            AuthMode::Bearer { token } => headers
                .get(header::AUTHORIZATION)
                .and_then(|h| h.to_str().ok())
                .and_then(|h| h.strip_prefix("Bearer "))
                .map(|t| ct_eq(t, token))
                .unwrap_or(false),
            AuthMode::Basic { user, password } => headers
                .get(header::AUTHORIZATION)
                .and_then(|h| h.to_str().ok())
                .and_then(|h| h.strip_prefix("Basic "))
                .and_then(|b64| BASE64.decode(b64.trim()).ok())
                .and_then(|bytes| String::from_utf8(bytes).ok())
                .and_then(|creds| {
                    creds
                        .split_once(':')
                        .map(|(u, p)| ct_eq(u, user) & ct_eq(p, password))
                })
                .unwrap_or(false),
        };
    let scheme = match auth {
        AuthMode::Basic { .. } => "Basic",
        _ => "Bearer",
    };
    (!authorized).then(|| unauthorized(scheme))
}

/// A `401` carrying the `WWW-Authenticate` challenge for `scheme`.
fn unauthorized(scheme: &str) -> Response {
    (
        StatusCode::UNAUTHORIZED,
        [(
            header::WWW_AUTHENTICATE,
            format!("{scheme} realm=\"Freally\""),
        )],
        "unauthorized",
    )
        .into_response()
}

/// Constant-time string compare via the workspace's `subtle` primitive
/// (also used by freally-audit / -recovery / -mobile). The byte length is
/// not secret; the contents are — `ct_eq` doesn't early-exit on the first
/// differing byte.
fn ct_eq(a: &str, b: &str) -> bool {
    crate::secret_eq(a, b)
}

#[cfg(test)]
mod method_tests {
    use super::*;
    use dav_server::DavMethod;

    /// B-112 (Gemini, 2026-12-01): plain HTTP alone answered every WebDAV
    /// verb (PROPFIND, MKCOL, MOVE, LOCK, ...). It answers HTTP's own.
    #[test]
    fn plain_http_answers_only_http_verbs() {
        let http = dav_methods(&[Protocol::Http], false);
        assert!(http.contains(DavMethod::Get) && http.contains(DavMethod::Put));
        for verb in [
            DavMethod::PropFind,
            DavMethod::MkCol,
            DavMethod::Move,
            DavMethod::Lock,
        ] {
            assert!(!http.contains(verb), "{verb:?}");
        }
        assert!(!dav_methods(&[Protocol::Http], true).contains(DavMethod::Put));
        let dav = dav_methods(&[Protocol::Http, Protocol::WebDav], false);
        assert!(dav.contains(DavMethod::PropFind) && dav.contains(DavMethod::MkCol));
        let dav_ro = dav_methods(&[Protocol::WebDav], true);
        assert!(dav_ro.contains(DavMethod::PropFind) && !dav_ro.contains(DavMethod::MkCol));
    }
}

#[cfg(test)]
mod host_tests {
    use super::*;
    use tower::Service;

    fn config(bind: &str, auth: AuthMode, root: &Path) -> ServerConfig {
        ServerConfig {
            bind_addr: bind.to_string(),
            protocols: vec![Protocol::WebDav],
            auth,
            root: root.to_path_buf(),
            readonly: false,
        }
    }

    async fn status(config: &ServerConfig, host: &str) -> StatusCode {
        let mut router = build_router(config, Arc::new(MetricsRegistry::default())).unwrap();
        let req = Request::builder()
            .uri("/")
            .header(header::HOST, host)
            .body(axum::body::Body::empty())
            .unwrap();
        std::future::poll_fn(|cx| <Router as Service<Request>>::poll_ready(&mut router, cx))
            .await
            .unwrap();
        router.call(req).await.unwrap().status()
    }

    /// Found by the closeout's review (2026-12-05): with no password on a loopback address, a
    /// web page open in the person's browser could give a name of its own that resolves to
    /// 127.0.0.1 (DNS rebinding) and read the served folder. A request addressed to any name but
    /// this computer's own is refused.
    #[tokio::test]
    async fn a_page_giving_its_own_name_is_refused_with_no_password() {
        let dir = tempfile::tempdir().unwrap();
        let open = config("127.0.0.1:8080", AuthMode::None, dir.path());
        for host in [
            "attacker.example:8080",
            "attacker.example",
            "10.0.0.5:8080",
            "localhost.example.com:8080",
        ] {
            assert_eq!(status(&open, host).await, StatusCode::FORBIDDEN, "{host}");
        }
        for host in ["127.0.0.1:8080", "localhost:8080", "[::1]:8080"] {
            assert_ne!(status(&open, host).await, StatusCode::FORBIDDEN, "{host}");
        }
    }

    /// The check is for a loopback server with no password only: one the person put on the
    /// network (warned at its start) answers any name, and one with a password asks for it.
    #[tokio::test]
    async fn a_server_on_the_network_or_with_a_password_keeps_its_names() {
        let dir = tempfile::tempdir().unwrap();
        let lan = config("0.0.0.0:8080", AuthMode::None, dir.path());
        assert_ne!(status(&lan, "my-pc.lan:8080").await, StatusCode::FORBIDDEN);
        let basic = AuthMode::Basic {
            user: "u".into(),
            password: "p".into(),
        };
        let guarded = config("127.0.0.1:8080", basic, dir.path());
        assert_eq!(
            status(&guarded, "attacker.example").await,
            StatusCode::UNAUTHORIZED
        );
    }
}
