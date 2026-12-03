//! Phase 32i — OAuth 2.0 PKCE browser-redirect flow.
//!
//! Dropbox's device-code flow is limited (short-lived tokens, no
//! refresh token). The recommended pattern for desktop apps is
//! PKCE (RFC 7636) with a local-loopback redirect URI. This
//! module implements that flow generically so future providers
//! that don't support device-code (some corporate OAuth setups)
//! can reuse it.
//!
//! # Flow
//!
//! 1. Generate a random `code_verifier` (43–128 URL-safe chars).
//! 2. Derive `code_challenge = BASE64URL(SHA256(code_verifier))`
//!    (the "S256" method).
//! 3. Bind a `TcpListener` on `127.0.0.1:<auto-port>` (or a
//!    configured port).
//! 4. Build the authorize URL with
//!    `redirect_uri=http://127.0.0.1:<port>`, `code_challenge`,
//!    `code_challenge_method=S256`, `state=<random>`, `scope=...`.
//! 5. Open the URL in the user's default browser via
//!    `webbrowser::open`.
//! 6. Accept one connection on the listener, parse the auth code
//!    plus state from the redirect URI's query string, return a
//!    minimal HTML success page.
//! 7. POST to the token endpoint with `grant_type=authorization_code`,
//!    the received auth code, `code_verifier`, and
//!    `redirect_uri` — receive `access_token` + optional
//!    `refresh_token`.
//!
//! # Dropbox specifics
//!
//! - Authorize endpoint: `https://www.dropbox.com/oauth2/authorize`
//! - Token endpoint: `https://api.dropboxapi.com/oauth2/token`
//! - Default scope: `files.content.write files.content.read`
//!   (scope string is space-separated).
//! - Dropbox requires `token_access_type=offline` in the authorize
//!   URL to issue a refresh_token.
//!
//! # USER ACTION to validate end-to-end
//!
//! 1. Register a Dropbox App at <https://www.dropbox.com/developers/apps>
//!    (Scoped access, Full Dropbox or App folder).
//! 2. Add `http://127.0.0.1:<port>` to the app's Redirect URIs
//!    (Dropbox accepts wildcard ports via `http://127.0.0.1:*`).
//! 3. Pass the app's `client_id` to `run_pkce_flow(...)`.
//!
//! Without (1)+(2), the authorize URL opens but the provider
//! returns `access_denied` at step 6. The scaffolding itself
//! compiles + unit-tests cleanly with or without a real app.

use std::net::{SocketAddr, TcpListener};
use std::time::{Duration, Instant};

use base64::Engine;
use sha2::Digest;

use crate::oauth::{OAuthError, OAuthTokenResponse};

/// PKCE state returned by [`begin_pkce_flow`]. Passed back into
/// [`run_pkce_redirect_listener`] + [`exchange_pkce_code`].
#[derive(Clone)]
pub struct PkceFlow {
    pub code_verifier: String,
    pub code_challenge: String,
    pub state: String,
    pub redirect_uri: String,
    pub authorize_url: String,
    /// Port the local loopback HTTP receiver will listen on. Pass
    /// to `run_pkce_redirect_listener`.
    pub listen_port: u16,
}

// The verifier proves this app asked for the code, and the state ties the
// redirect to this flow: Debug printed both whole (Gemini's review, S-60).
impl std::fmt::Debug for PkceFlow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PkceFlow")
            .field("code_verifier", &"[redacted]")
            .field("code_challenge", &self.code_challenge)
            .field("state", &"[redacted]")
            .field("redirect_uri", &self.redirect_uri)
            .field("authorize_url", &"[redacted: carries the state]")
            .field("listen_port", &self.listen_port)
            .finish()
    }
}

/// Authorize-endpoint parameters per provider. Dropbox is the
/// anchor consumer today; the shape fits any RFC 6749 provider.
#[derive(Debug, Clone)]
pub struct PkceProvider {
    pub name: &'static str,
    pub authorize_endpoint: &'static str,
    pub token_endpoint: &'static str,
    pub default_scope: &'static str,
    /// Extra query params the provider needs on the authorize URL
    /// (e.g. `&token_access_type=offline` for Dropbox refresh
    /// tokens). Each tuple becomes `key=url_encoded_value`.
    pub extra_authorize_params: &'static [(&'static str, &'static str)],
}

impl PkceProvider {
    pub const DROPBOX: PkceProvider = PkceProvider {
        name: "dropbox",
        authorize_endpoint: "https://www.dropbox.com/oauth2/authorize",
        token_endpoint: "https://api.dropboxapi.com/oauth2/token",
        default_scope: "files.content.write files.content.read",
        extra_authorize_params: &[("token_access_type", "offline")],
    };
}

/// Step 1+2+3+4 — kick off the PKCE flow. Generates the code
/// verifier/challenge, binds a loopback listener, composes the
/// authorize URL. Caller is expected to open `authorize_url` in
/// the browser (or use [`run_pkce_flow`] which does that +
/// awaits the redirect + exchanges).
pub fn begin_pkce_flow(
    provider: &PkceProvider,
    client_id: &str,
    scope_override: Option<&str>,
    preferred_port: Option<u16>,
) -> Result<(PkceFlow, TcpListener), OAuthError> {
    let code_verifier = generate_code_verifier();
    let code_challenge = derive_code_challenge_s256(&code_verifier);
    let state = generate_opaque_state();

    // Bind the loopback receiver. Port 0 lets the OS pick; we
    // read back the actual port for the redirect_uri.
    let addr: SocketAddr = format!("127.0.0.1:{}", preferred_port.unwrap_or(0))
        .parse()
        .map_err(|e: std::net::AddrParseError| OAuthError::Parse(e.to_string()))?;
    let listener =
        TcpListener::bind(addr).map_err(|e| OAuthError::Http(format!("bind loopback: {e}")))?;
    let listen_port = listener
        .local_addr()
        .map_err(|e| OAuthError::Http(format!("local_addr: {e}")))?
        .port();
    let redirect_uri = format!("http://127.0.0.1:{listen_port}");

    let scope = scope_override.unwrap_or(provider.default_scope);
    let mut url = format!(
        "{ep}?response_type=code&client_id={cid}&redirect_uri={ru}&code_challenge={cc}&code_challenge_method=S256&state={s}&scope={sc}",
        ep = provider.authorize_endpoint,
        cid = url_encode(client_id),
        ru = url_encode(&redirect_uri),
        cc = url_encode(&code_challenge),
        s = url_encode(&state),
        sc = url_encode(scope),
    );
    for (k, v) in provider.extra_authorize_params {
        url.push('&');
        url.push_str(k);
        url.push('=');
        url.push_str(&url_encode(v));
    }

    Ok((
        PkceFlow {
            code_verifier,
            code_challenge,
            state,
            redirect_uri,
            authorize_url: url,
            listen_port,
        },
        listener,
    ))
}

/// Step 6 — accept the browser's redirect connection on
/// `listener`, parse the auth code + state from its query string,
/// return both. Reply with a minimal HTML page so the user's
/// browser shows a success message.
///
/// `listener` must be the `TcpListener` returned from
/// [`begin_pkce_flow`]. `timeout` bounds the whole wait, accept
/// included; default 120 s.
///
/// Connections carrying neither `code` nor `state` are answered and
/// skipped rather than failing the flow. Browsers routinely open a
/// speculative TCP connection to a host before the real request, and
/// accepting exactly once meant that preconnect consumed the single
/// accept while the genuine redirect was never read.
pub fn run_pkce_redirect_listener(
    listener: TcpListener,
    flow: &PkceFlow,
    timeout: Option<Duration>,
) -> Result<String, OAuthError> {
    use std::io::{BufRead, BufReader, Read, Write};

    let budget = timeout.unwrap_or_else(|| Duration::from_secs(120));
    let deadline = Instant::now() + budget;

    // Poll for connections instead of blocking in `accept()`. A blocking
    // `accept` has no timeout of its own, so a login the user walked
    // away from parked this call forever — and with it the
    // `spawn_blocking` pool thread running it. That leaked one pool
    // thread per abandoned login, for the life of the process.
    listener
        .set_nonblocking(true)
        .map_err(|e| OAuthError::Http(format!("set nonblocking: {e}")))?;

    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(OAuthError::Http(
                "timed out waiting for the browser redirect".into(),
            ));
        }

        let (mut stream, _peer) = match listener.accept() {
            Ok(pair) => pair,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(POLL_INTERVAL.min(remaining));
                continue;
            }
            Err(e) => return Err(OAuthError::Http(format!("accept: {e}"))),
        };

        // An accepted socket inherits the non-blocking flag on some
        // platforms; the read below wants blocking-with-timeout.
        let _ = stream.set_nonblocking(false);
        // Bound the read per connection, NOT by the whole remaining
        // budget. A hostile local process can race-connect to the
        // loopback port (randomised but enumerable) and hold the socket
        // open without ever sending a request line — and so, more
        // mundanely, can a browser preconnect. Giving one silent
        // connection the full 120 s would stall the redirect behind it;
        // a few seconds is far more than a loopback client needs to put
        // a request line on the wire. Never zero: to the OS, a zero
        // timeout means *no* timeout.
        let read_budget = PER_CONNECTION_READ
            .min(remaining)
            .max(Duration::from_millis(1));
        let _ = stream.set_read_timeout(Some(read_budget));
        let _ = stream.set_write_timeout(Some(read_budget));

        // Parse the HTTP request line only: `GET /?code=...&state=... HTTP/1.1`.
        let Ok(clone) = stream.try_clone() else {
            continue;
        };
        // One request line, at most 8 KiB: an endless line from a local
        // process grew without bound until the read timed out (S-29).
        let mut reader = BufReader::new(clone.take(MAX_REQUEST_LINE));
        let mut request_line = String::new();
        if reader.read_line(&mut request_line).is_err() {
            // Timed out or reset before sending anything. Move on to the
            // next connection rather than failing the whole flow.
            continue;
        }

        let query = request_line
            .split_whitespace()
            .nth(1)
            .and_then(|p| p.split_once('?'))
            .map(|(_, q)| q)
            .unwrap_or("");
        let (code, state) = parse_code_and_state(query);

        // A connection carrying neither field is a browser preconnect or
        // a stray probe, not the redirect. Close it and keep waiting.
        if code.is_none() && state.is_none() {
            let _ = stream.write_all(EMPTY_RESPONSE.as_bytes());
            let _ = stream.flush();
            continue;
        }

        let (outcome, response) = redirect_outcome(code, state, &flow.state);
        let _ = stream.write_all(response.as_bytes());
        let _ = stream.flush();
        return outcome;
    }
}

/// What a redirect carrying `code` and `state` comes to, and the page the
/// browser is shown for it. Decided before anything is sent: the browser
/// was told "authorization complete" before `state` was checked, so a
/// forged or stale redirect was answered as a success (Gemini's review,
/// B-98).
fn redirect_outcome(
    code: Option<String>,
    state: Option<String>,
    expected_state: &str,
) -> (Result<String, OAuthError>, String) {
    let outcome = match code {
        None => Err(OAuthError::Provider("no `code` in redirect".into())),
        Some(_) if state.as_deref() != Some(expected_state) => Err(OAuthError::Provider(
            "redirect `state` mismatch — possible CSRF".into(),
        )),
        Some(code) => Ok(code),
    };
    let (status, body) = if outcome.is_ok() {
        (
            "200 OK",
            "<h1>Freally File Manager — authorization complete</h1><p>You can close this window.</p>",
        )
    } else {
        (
            "400 Bad Request",
            "<h1>Freally File Manager — authorization failed</h1><p>Please return to the app.</p>",
        )
    };
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    (outcome, response)
}

/// How long to sleep between `accept` polls while waiting for the
/// browser. Short enough that the redirect feels instant, long enough
/// that a 120 s wait costs ~2 400 cheap syscalls rather than a spin.
const POLL_INTERVAL: Duration = Duration::from_millis(50);

/// Longest a single connection may take to send its request line before
/// the listener gives up on it and accepts the next one.
const PER_CONNECTION_READ: Duration = Duration::from_secs(5);

/// Reply used to close out a connection that is not the redirect.
const EMPTY_RESPONSE: &str = "HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n";

/// Step 7 — POST the auth code + verifier + redirect_uri to the
/// token endpoint. Returns the full token response.
pub async fn exchange_pkce_code(
    provider: &PkceProvider,
    client_id: &str,
    code: &str,
    flow: &PkceFlow,
) -> Result<OAuthTokenResponse, OAuthError> {
    let client = reqwest::Client::new();
    let form = [
        ("grant_type", "authorization_code"),
        ("client_id", client_id),
        ("code", code),
        ("redirect_uri", flow.redirect_uri.as_str()),
        ("code_verifier", flow.code_verifier.as_str()),
    ];
    let resp = client
        .post(provider.token_endpoint)
        .form(&form)
        .send()
        .await?;
    if !resp.status().is_success() {
        // The full provider response body could echo the
        // client_id, code_verifier, or — on misconfigured providers
        // — the access_token itself. Surface only the status code
        // so the rendered error never includes secret-bearing
        // bytes.
        let status_code = resp.status().as_u16();
        return Err(OAuthError::Provider(format!(
            "token endpoint returned status {status_code}"
        )));
    }
    let tokens: OAuthTokenResponse = resp
        .json()
        .await
        .map_err(|_| OAuthError::Parse("token-response decode failed".into()))?;
    Ok(tokens)
}

/// Convenience — end-to-end PKCE flow with browser launch + single
/// accept + token exchange. Blocks on the redirect. Matches the
/// shape of `freally_cloud::run_device_code_flow`.
pub async fn run_pkce_flow(
    provider: &PkceProvider,
    client_id: &str,
    scope_override: Option<&str>,
) -> Result<OAuthTokenResponse, OAuthError> {
    let (flow, listener) = begin_pkce_flow(provider, client_id, scope_override, None)?;
    // Same scheme allow-list as the device-code flow — refuse
    // anything other than https:// before handing to the OS shell.
    // Also reject authority-obfuscation via userinfo (e.g.,
    // `https://www.dropbox.com@attacker.com/...`) — see
    // `oauth::is_safe_https_for_browser` for the threat model.
    if crate::oauth::is_safe_https_for_browser(&flow.authorize_url) {
        let _ = webbrowser::open(&flow.authorize_url);
    }
    // Accept the redirect on the calling thread — the dedicated
    // tokio runtime in `FreallyCloudSink::run_on_dedicated_thread`
    // isn't needed here because `run_pkce_redirect_listener` is
    // blocking, not async.
    let code = tokio::task::spawn_blocking({
        let flow = flow.clone();
        move || run_pkce_redirect_listener(listener, &flow, Some(Duration::from_secs(300)))
    })
    .await
    .map_err(|e| OAuthError::Http(format!("redirect worker join: {e}")))??;
    exchange_pkce_code(provider, client_id, &code, &flow).await
}

// ---------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------

fn generate_code_verifier() -> String {
    // RFC 7636 §4.1 — verifier is 43..128 unreserved chars
    // `ALPHA / DIGIT / "-" / "." / "_" / "~"`. 96 random bytes →
    // 128 base64url chars after encoding.
    let mut buf = [0u8; 96];
    getrandom::fill(&mut buf).expect("OS RNG");
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(buf)
}

fn derive_code_challenge_s256(verifier: &str) -> String {
    let mut hasher = sha2::Sha256::new();
    hasher.update(verifier.as_bytes());
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(hasher.finalize())
}

fn generate_opaque_state() -> String {
    let mut buf = [0u8; 16];
    getrandom::fill(&mut buf).expect("OS RNG");
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(buf)
}

fn url_encode(s: &str) -> String {
    // Minimal percent-encoding — enough for authorize-URL
    // composition. Covers `+`, `/`, `=`, `&`, `?`, `#`, space, and
    // anything non-ASCII.
    let mut out = String::with_capacity(s.len());
    for byte in s.as_bytes() {
        match *byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*byte as char);
            }
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

/// The longest request line the loopback listener reads.
const MAX_REQUEST_LINE: u64 = 8 * 1024;

fn parse_code_and_state(query: &str) -> (Option<String>, Option<String>) {
    let mut code = None;
    let mut state = None;
    for pair in query.split('&') {
        let Some((k, v)) = pair.split_once('=') else {
            continue;
        };
        let decoded = url_decode(v);
        match k {
            "code" => code = Some(decoded),
            "state" => state = Some(decoded),
            _ => {}
        }
    }
    (code, state)
}

/// Percent-decode a query value, byte by byte: `%` and two hex digits make a
/// byte, and the bytes are read as UTF-8 at the end (so `%C3%A9` is `é`). It
/// sliced the `&str` after a `%`, and a multi-byte character there panicked
/// (Gemini's review, S-29).
fn url_decode(s: &str) -> String {
    fn hex(b: u8) -> Option<u8> {
        (b as char).to_digit(16).map(|d| d as u8)
    }
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' => match (
                bytes.get(i + 1).and_then(|&b| hex(b)),
                bytes.get(i + 2).and_then(|&b| hex(b)),
            ) {
                (Some(high), Some(low)) => {
                    out.push(high << 4 | low);
                    i += 3;
                }
                _ => {
                    out.push(b'%');
                    i += 1;
                }
            },
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B-98 (Gemini, 2026-12-01): the browser was told "authorization
    /// complete" before the redirect's `state` was checked, so a forged
    /// or stale one was answered as a success. The answer follows the
    /// check.
    #[test]
    fn a_redirect_is_answered_only_after_its_state_is_checked() {
        let (ok, page) = redirect_outcome(Some("abc".into()), Some("expected".into()), "expected");
        assert_eq!(ok.unwrap(), "abc");
        assert!(page.starts_with("HTTP/1.1 200 ") && page.contains("complete"));

        let (forged, page) = redirect_outcome(Some("abc".into()), Some("wrong".into()), "expected");
        assert!(forged.is_err());
        assert!(
            page.starts_with("HTTP/1.1 400 ") && page.contains("failed"),
            "{page}"
        );

        let (no_code, page) = redirect_outcome(None, Some("expected".into()), "expected");
        assert!(no_code.is_err());
        assert!(page.starts_with("HTTP/1.1 400 "));
    }

    /// Browsers commonly open a speculative connection before issuing
    /// the real request. The listener accepted exactly once, so that
    /// preconnect consumed the accept and the genuine redirect — which
    /// carries the auth code — was never read. Both connection styles
    /// are covered: one that closes immediately, and one that is opened
    /// and simply held.
    /// S-60 (Gemini, 2026-12-01): Debug printed the PKCE verifier and the
    /// state whole.
    #[test]
    fn a_pkce_flow_debug_hides_its_verifier_and_state() {
        let flow = PkceFlow {
            code_verifier: "VERIFIER-SECRET".into(),
            code_challenge: "challenge".into(),
            state: "STATE-SECRET".into(),
            redirect_uri: "http://127.0.0.1:1/cb".into(),
            authorize_url: "https://example.com/auth".into(),
            listen_port: 1,
        };
        let printed = format!("{flow:?}");
        assert!(!printed.contains("VERIFIER-SECRET"), "{printed}");
        assert!(!printed.contains("STATE-SECRET"), "{printed}");
    }

    #[test]
    fn preconnect_does_not_consume_the_redirect() {
        use std::io::{Read, Write};
        use std::net::TcpStream;

        let (flow, listener) =
            begin_pkce_flow(&PkceProvider::DROPBOX, "test-client-id", None, None).expect("begin");
        let port = flow.listen_port;
        let state = flow.state.clone();

        let client = std::thread::spawn(move || {
            let addr = format!("127.0.0.1:{port}");
            // 1. Preconnect that closes without sending anything.
            drop(TcpStream::connect(&addr).expect("preconnect"));
            // 2. Preconnect that stays open and silent for the whole
            //    test. Held in scope so it is not closed early.
            let _held = TcpStream::connect(&addr).expect("held preconnect");
            // 3. The real redirect.
            let mut real = TcpStream::connect(&addr).expect("redirect");
            let req = format!(
                "GET /?code=the-auth-code&state={state} HTTP/1.1\r\nHost: localhost\r\n\r\n"
            );
            real.write_all(req.as_bytes()).expect("write redirect");
            real.flush().ok();
            let mut sink = Vec::new();
            let _ = real.read_to_end(&mut sink);
        });

        // Generous enough to absorb the 5 s per-connection read cap the
        // held preconnect burns, without ever reaching the outer budget.
        let code = run_pkce_redirect_listener(listener, &flow, Some(Duration::from_secs(30)))
            .expect("the redirect must survive both preconnects");
        assert_eq!(code, "the-auth-code");
        client.join().expect("client thread");
    }

    /// An abandoned login must give the thread back rather than parking
    /// on `accept()` forever.
    #[test]
    fn listener_gives_up_when_no_redirect_arrives() {
        let (flow, listener) =
            begin_pkce_flow(&PkceProvider::DROPBOX, "test-client-id", None, None).expect("begin");
        let started = Instant::now();
        let err = run_pkce_redirect_listener(listener, &flow, Some(Duration::from_millis(300)))
            .expect_err("no redirect should time out");
        assert!(matches!(err, OAuthError::Http(_)), "got {err:?}");
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "must return promptly, took {:?}",
            started.elapsed(),
        );
    }

    #[test]
    fn code_verifier_is_long_and_url_safe() {
        let v = generate_code_verifier();
        assert!(v.len() >= 43 && v.len() <= 128, "len = {}", v.len());
        assert!(
            v.chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_".contains(c))
        );
    }

    #[test]
    fn s256_challenge_matches_rfc_vector() {
        // RFC 7636 appendix B test vector:
        //   code_verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"
        //   code_challenge = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        let challenge = derive_code_challenge_s256(verifier);
        assert_eq!(challenge, "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
    }

    #[test]
    fn url_encode_handles_special_chars() {
        assert_eq!(url_encode("abc 123"), "abc%20123");
        assert_eq!(url_encode("a+b/c"), "a%2Bb%2Fc");
        assert_eq!(url_encode("plain.path-ok_~"), "plain.path-ok_~");
    }

    #[test]
    fn url_decode_never_panics_on_a_split_character() {
        // S-29 (Gemini, 2026-12-01): `%` followed by one ASCII byte and a
        // multi-byte character sliced the string mid-character and panicked.
        assert_eq!(url_decode("%aé"), "%aé");
        assert_eq!(
            url_decode("%C3%A9"),
            "é",
            "percent-encoded UTF-8 decodes whole"
        );
        assert_eq!(url_decode("100%"), "100%");
    }

    #[test]
    fn url_decode_round_trips_simple_values() {
        assert_eq!(url_decode("abc%20123"), "abc 123");
        assert_eq!(url_decode("a%2Bb%2Fc"), "a+b/c");
        assert_eq!(url_decode("plain.path"), "plain.path");
    }

    #[test]
    fn parse_code_and_state_extracts_both() {
        let (code, state) = parse_code_and_state("code=ABC%20def&state=xyz123");
        assert_eq!(code.as_deref(), Some("ABC def"));
        assert_eq!(state.as_deref(), Some("xyz123"));
    }

    #[test]
    fn begin_pkce_flow_composes_authorize_url_with_pkce_params() {
        let (flow, _listener) =
            begin_pkce_flow(&PkceProvider::DROPBOX, "test-client-id", None, None).expect("begin");
        assert!(flow.authorize_url.contains("client_id=test-client-id"));
        assert!(flow.authorize_url.contains("code_challenge_method=S256"));
        assert!(flow.authorize_url.contains("token_access_type=offline"));
        assert!(flow.redirect_uri.starts_with("http://127.0.0.1:"));
        assert!(flow.listen_port > 0);
    }

    #[test]
    fn state_mismatch_rejects_redirect() {
        // Simulate the redirect-listener's state check.
        let flow = PkceFlow {
            code_verifier: "v".into(),
            code_challenge: "c".into(),
            state: "expected".into(),
            redirect_uri: "http://127.0.0.1:1234".into(),
            authorize_url: String::new(),
            listen_port: 1234,
        };
        let (code, state) = parse_code_and_state("code=abc&state=wrong");
        assert_eq!(code.as_deref(), Some("abc"));
        assert_ne!(state.as_deref(), Some(flow.state.as_str()));
    }
}
