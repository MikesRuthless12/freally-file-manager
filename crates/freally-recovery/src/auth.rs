//! Bearer-token authentication.
//!
//! Two accepted forms, in this order:
//!
//! 1. `Authorization: Bearer <token>` — the canonical, terminal-
//!    friendly form a desktop browser sends after the user pasted the
//!    token into a "Token" prompt.
//! 2. `?t=<token>` query parameter — the form the Tauri "Open
//!    recovery UI" button uses so a single click opens the browser
//!    already logged in. Only accepted because the recovery surface
//!    is loopback-by-default; opening it to a non-loopback bind
//!    forces the user to acknowledge the same warning that gates the
//!    setting.
//!
//! Both forms are compared in constant time via `subtle::ConstantTimeEq`
//! so a 401-loop attacker cannot recover the token byte-by-byte by
//! timing the response.

use axum::extract::Request;
use axum::http::{StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use secrecy::ExposeSecret;
use subtle::ConstantTimeEq;

use crate::server::ServerState;

/// The cookie a browser keeps the token in after signing in with `?t=`.
const COOKIE: &str = "freally_recovery";

/// Where a request's token came from.
#[derive(Debug, PartialEq)]
enum From {
    Header,
    Cookie,
    Query,
}

/// Parsed credential. The token bytes are borrowed from the request
/// so the parser is allocation-free on the hot path.
#[derive(Debug)]
struct Presented<'a> {
    bytes: &'a [u8],
    from: From,
}

impl<'a> Presented<'a> {
    fn from_request(req: &'a Request) -> Option<Self> {
        if let Some(value) = req.headers().get(header::AUTHORIZATION)
            && let Ok(s) = value.to_str()
            && let Some(rest) = s.strip_prefix("Bearer ")
        {
            return Some(Self {
                bytes: rest.as_bytes(),
                from: From::Header,
            });
        }
        // The cookie set when the browser signed in with `?t=`: no page
        // link carries the token, so without it every click after the
        // landing page was a 401 (Gemini's review, B-37).
        for value in req.headers().get_all(header::COOKIE) {
            let Ok(cookies) = value.to_str() else {
                continue;
            };
            for pair in cookies.split(';') {
                if let Some(v) = pair
                    .trim()
                    .strip_prefix(COOKIE)
                    .and_then(|v| v.strip_prefix('='))
                {
                    return Some(Self {
                        bytes: v.as_bytes(),
                        from: From::Cookie,
                    });
                }
            }
        }
        // Query string: scan for `t=` without pulling in a percent-
        // decode dep. Token bytes are ASCII (`base32` Crockford), no
        // decoding needed.
        if let Some(q) = req.uri().query() {
            for kv in q.split('&') {
                if let Some(v) = kv.strip_prefix("t=") {
                    return Some(Self {
                        bytes: v.as_bytes(),
                        from: From::Query,
                    });
                }
            }
        }
        None
    }
}

/// Tower middleware enforcing the bearer-token check. Any request that
/// doesn't present the right token gets a 401 + `WWW-Authenticate`
/// challenge. Static assets share the same gate so an unauthenticated
/// browser can't probe the route surface.
pub(crate) async fn require_token(
    axum::extract::State(state): axum::extract::State<ServerState>,
    req: Request,
    next: Next,
) -> Response {
    let presented = Presented::from_request(&req);
    let expected = state.token.expose_secret().as_bytes();
    let (ok, from_query) = match &presented {
        Some(p) => (bool::from(p.bytes.ct_eq(expected)), p.from == From::Query),
        None => (false, false),
    };
    if !ok {
        return unauthorized();
    }
    // Signed in with the link's `?t=`: answer with the same page without
    // it, and keep the token in an HttpOnly, SameSite=Strict cookie, so
    // every later page works and the token leaves the address bar, the
    // history and any Referer (B-37).
    if from_query && req.method() == axum::http::Method::GET {
        return signed_in(&req, state.token.expose_secret());
    }
    next.run(req).await
}

/// 303 to the requested page minus its `t=`, setting the token cookie.
fn signed_in(req: &Request, token: &str) -> Response {
    let rest: Vec<&str> = req
        .uri()
        .query()
        .unwrap_or("")
        .split('&')
        .filter(|kv| !kv.is_empty() && !kv.starts_with("t="))
        .collect();
    let mut location = req.uri().path().to_string();
    if !rest.is_empty() {
        location.push('?');
        location.push_str(&rest.join("&"));
    }
    let cookie = format!("{COOKIE}={token}; HttpOnly; SameSite=Strict; Path=/");
    (
        StatusCode::SEE_OTHER,
        [
            (header::LOCATION, location),
            (header::SET_COOKIE, cookie),
            (header::CACHE_CONTROL, "no-store".to_string()),
        ],
    )
        .into_response()
}

fn unauthorized() -> Response {
    let body = "401 — recovery token required";
    (
        StatusCode::UNAUTHORIZED,
        [
            (
                header::WWW_AUTHENTICATE,
                "Bearer realm=\"freally-recovery\"",
            ),
            (header::CONTENT_TYPE, "text/plain; charset=utf-8"),
        ],
        body,
    )
        .into_response()
}

/// Generate a 20-byte random token, render as Crockford-base32 (32
/// chars). Same alphabet as the mobile pairing token (Phase 37) so the
/// token reads cleanly when typed by hand.
pub fn generate_token() -> String {
    let mut bytes = [0u8; 20];
    // getrandom is the same crate Phase 37 uses for the SAS seed; on
    // Windows it backs onto BCryptGenRandom, on Linux getrandom(2),
    // on macOS arc4random_buf.
    getrandom::fill(&mut bytes).expect("system RNG must be available");
    base32::encode(base32::Alphabet::Crockford, &bytes)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use secrecy::SecretString;

    const TOKEN: &str = "TESTTOKEN0123456789ABCDEFGHJKMNP";

    /// B-37 (Gemini, 2026-12-01): the documented `/?t=<token>` link opened
    /// the landing page, but no page link carries the token and no cookie
    /// was set, so every next click got 401; and the token stayed in the
    /// address bar, the history and any Referer. Opened with `?t=`, the page
    /// now answers 303 to itself without it and sets an HttpOnly,
    /// SameSite=Strict cookie that every later request presents.
    #[tokio::test(flavor = "multi_thread")]
    async fn the_token_link_signs_in_and_every_page_after_it_works() {
        let dir = tempfile::tempdir().unwrap();
        let history = freally_history::History::open_at(dir.path().join("h.db"))
            .await
            .unwrap();
        let server = crate::serve(
            "127.0.0.1:0".parse().unwrap(),
            Arc::new(history),
            SecretString::from(TOKEN.to_string()),
        )
        .unwrap();
        let base = format!("http://{}", server.local_addr());
        let client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap();

        let signed_in = client
            .get(format!("{base}/?t={TOKEN}"))
            .send()
            .await
            .unwrap();
        assert_eq!(signed_in.status(), reqwest::StatusCode::SEE_OTHER);
        assert_eq!(signed_in.headers()["location"], "/");
        let cookie = signed_in.headers()["set-cookie"]
            .to_str()
            .unwrap()
            .to_string();
        assert!(
            cookie.starts_with(&format!("freally_recovery={TOKEN}")),
            "{cookie}"
        );
        assert!(
            cookie.contains("HttpOnly") && cookie.contains("SameSite=Strict"),
            "{cookie}"
        );

        let jobs = client
            .get(format!("{base}/jobs"))
            .header("cookie", format!("freally_recovery={TOKEN}"))
            .send()
            .await
            .unwrap();
        assert_eq!(
            jobs.status(),
            reqwest::StatusCode::OK,
            "a page after the link"
        );
        let refused = client.get(format!("{base}/jobs")).send().await.unwrap();
        assert_eq!(refused.status(), reqwest::StatusCode::UNAUTHORIZED);
        let wrong = client
            .get(format!("{base}/jobs"))
            .header("cookie", "freally_recovery=WRONG")
            .send()
            .await
            .unwrap();
        assert_eq!(wrong.status(), reqwest::StatusCode::UNAUTHORIZED);
        server.abort();
    }
}
