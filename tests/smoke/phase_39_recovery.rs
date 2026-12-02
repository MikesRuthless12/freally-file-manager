//! Phase 39 smoke — browser-accessible recovery UI.
//!
//! Three cases mirroring the prompt's contract:
//!
//! 1. `GET /` with a valid token → 200 + the brand string
//!    "Freally Recovery" appears in the rendered HTML.
//! 2. `GET /` without a token → 401 (loopback gate alone is not
//!    enough — every request must present the bearer token).
//! 3. The page is read-only: no Restore, no per-file download (the
//!    owner's word, 2026-11-18).
//!
//! Plus a fourth case asserting all eight Phase 39 Fluent keys exist
//! in every one of the 18 locales (Standing Per-Phase Rule #3).

use std::fs;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use freally_history::{History, JobSummary};
use freally_recovery::{generate_token, serve};
use secrecy::SecretString;

const PHASE_39_KEYS: &[&str] = &[
    "settings-recovery-heading",
    "settings-recovery-enable",
    "settings-recovery-bind-address",
    "settings-recovery-port",
    "settings-recovery-show-url",
    "settings-recovery-rotate-token",
    "settings-recovery-allow-non-loopback",
    "settings-recovery-non-loopback-warning",
];

const LOCALES: &[&str] = &[
    "en", "es", "zh-CN", "hi", "ar", "pt-BR", "ru", "ja", "de", "fr", "ko", "it", "tr", "vi", "pl",
    "nl", "id", "uk",
];

struct Harness {
    handle: freally_recovery::JoinHandle,
    token: String,
    seed_job_id: i64,
}

async fn boot() -> Harness {
    let history = History::open_in_memory().await.expect("history");
    // Seed one job so `GET /` has something to render and
    // `POST /restore` has a valid `job_id` to reference.
    let id = history
        .record_start(&JobSummary {
            row_id: 0,
            kind: "copy".into(),
            status: "succeeded".into(),
            started_at_ms: 1_777_473_000_000,
            finished_at_ms: Some(1_777_473_010_000),
            src_root: PathBuf::from("/src"),
            dst_root: PathBuf::from("/dst"),
            total_bytes: 1024,
            files_ok: 1,
            files_failed: 0,
            verify_algo: None,
            options_json: None,
        })
        .await
        .expect("seed job");

    let token = generate_token();
    let secret: SecretString = token.clone().into();
    let addr: SocketAddr = "127.0.0.1:0".parse().unwrap();
    let handle = serve(addr, Arc::new(history), secret).expect("serve");

    Harness {
        handle,
        token,
        seed_job_id: id.0,
    }
}

fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()
        .unwrap()
}

#[tokio::test]
async fn case01_landing_returns_200_with_valid_token() {
    let h = boot().await;
    let url = format!("http://{}/", h.handle.local_addr());
    let resp = client()
        .get(&url)
        .header("Authorization", format!("Bearer {}", h.token))
        .send()
        .await
        .expect("send");
    assert_eq!(resp.status(), reqwest::StatusCode::OK, "GET / with token");
    let body = resp.text().await.unwrap();
    assert!(
        body.contains("Freally Recovery"),
        "landing must contain the brand string; got: {body}"
    );
    h.handle.shutdown().await;
}

#[tokio::test]
async fn case02_landing_returns_401_without_token() {
    let h = boot().await;
    let url = format!("http://{}/", h.handle.local_addr());
    let resp = client().get(&url).send().await.expect("send");
    assert_eq!(
        resp.status(),
        reqwest::StatusCode::UNAUTHORIZED,
        "GET / without token"
    );
    let www_authenticate = resp
        .headers()
        .get("www-authenticate")
        .map(|v| v.to_str().unwrap_or("").to_string())
        .unwrap_or_default();
    assert!(
        www_authenticate.contains("Bearer"),
        "401 must include WWW-Authenticate: Bearer challenge, got `{www_authenticate}`"
    );
    h.handle.shutdown().await;
}

/// The page is read-only (the owner's word, 2026-11-18): it shows the
/// copy history and nothing else. Its Restore form only ever recorded a
/// "running" job nothing ran, and its per-file Download could never find a
/// file; both are gone, and asking for them records nothing.
#[tokio::test]
async fn case03_the_page_is_read_only_no_restore_no_file_download() {
    let h = boot().await;
    let base = format!("http://{}", h.handle.local_addr());
    let auth = format!("Bearer {}", h.token);
    let restore_form = client()
        .get(format!("{base}/restore"))
        .header("Authorization", &auth)
        .send()
        .await
        .unwrap();
    assert_eq!(
        restore_form.status(),
        reqwest::StatusCode::NOT_FOUND,
        "no Restore page"
    );
    let restore = client()
        .post(format!("{base}/restore"))
        .header("Authorization", &auth)
        .json(&serde_json::json!({ "job_id": h.seed_job_id, "path": "a.txt", "timestamp_ms": 0 }))
        .send()
        .await
        .unwrap();
    assert!(
        matches!(
            restore.status(),
            reqwest::StatusCode::NOT_FOUND | reqwest::StatusCode::METHOD_NOT_ALLOWED
        ),
        "no restore to start: {}",
        restore.status()
    );
    let download = client()
        .get(format!("{base}/jobs/{}/files/a.txt", h.seed_job_id))
        .header("Authorization", &auth)
        .send()
        .await
        .unwrap();
    assert_eq!(
        download.status(),
        reqwest::StatusCode::NOT_FOUND,
        "no per-file download"
    );
    let page = client()
        .get(format!("{base}/jobs/{}", h.seed_job_id))
        .header("Authorization", &auth)
        .send()
        .await
        .unwrap();
    assert_eq!(page.status(), reqwest::StatusCode::OK);
    let html = page.text().await.unwrap();
    assert!(
        !html.contains("/files/"),
        "the job page links no file to download"
    );
    let landing = client()
        .get(&base)
        .header("Authorization", &auth)
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(
        !landing.contains("href=\"/restore\""),
        "the menu offers no Restore"
    );
    h.handle.shutdown().await;
}

#[tokio::test]
async fn case04_token_in_query_param_also_authenticates() {
    // The `?t=` link signs the browser in: a 303 to the same page without
    // the token, which is kept in a cookie (Gemini's review, B-37: the
    // token rode along on no later link, so every next click was a 401).
    // This client keeps no cookies, so it presents the cookie itself, as a
    // browser would after the redirect.
    let h = boot().await;
    let no_redirects = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap();
    let url = format!("http://{}/?t={}", h.handle.local_addr(), h.token);
    let resp = no_redirects.get(&url).send().await.expect("send");
    assert_eq!(
        resp.status(),
        reqwest::StatusCode::SEE_OTHER,
        "?t= query param must authenticate"
    );
    let cookie = resp.headers()["set-cookie"].to_str().unwrap().to_string();
    let pair = cookie.split(';').next().unwrap().to_string();
    let landing = client()
        .get(format!("http://{}/", h.handle.local_addr()))
        .header("cookie", pair)
        .send()
        .await
        .expect("send");
    assert_eq!(landing.status(), reqwest::StatusCode::OK);
    h.handle.shutdown().await;
}

#[test]
fn case05_phase_39_fluent_keys_present_in_every_locale() {
    let root = locate_locales_dir().expect("locate locales/");
    for code in LOCALES {
        let path = root.join(code).join("freally.ftl");
        let content =
            fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        for key in PHASE_39_KEYS {
            let starts = content.starts_with(&format!("{key} ="));
            let inline = content.contains(&format!("\n{key} ="));
            assert!(
                starts || inline,
                "locale `{code}` missing key `{key}` at {}",
                path.display()
            );
        }
    }
}

fn locate_locales_dir() -> Option<PathBuf> {
    let mut cur = std::env::current_dir().ok()?;
    for _ in 0..6 {
        let candidate = cur.join("locales");
        if candidate.join("en").join("freally.ftl").exists() {
            return Some(candidate);
        }
        if !cur.pop() {
            break;
        }
    }
    None
}

/// S-58 (Gemini, 2026-12-01): the recovery pages carried no security
/// headers: no CSP, framing allowed, sniffing allowed, cacheable, and the
/// address (which can hold the token) sent on as a Referer.
#[tokio::test]
async fn case08_every_response_carries_the_security_headers() {
    let h = boot().await;
    let url = format!("http://{}/", h.handle.local_addr());
    for authorised in [true, false] {
        let mut req = client().get(&url);
        if authorised {
            req = req.header("Authorization", format!("Bearer {}", h.token));
        }
        let resp = req.send().await.expect("send");
        let header = |name: &str| {
            resp.headers()
                .get(name)
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .to_string()
        };
        let csp = header("content-security-policy");
        for part in [
            "default-src 'none'",
            "frame-ancestors 'none'",
            "base-uri 'none'",
        ] {
            assert!(csp.contains(part), "CSP {csp:?} (authorised: {authorised})");
        }
        assert_eq!(header("x-frame-options"), "DENY");
        assert_eq!(header("x-content-type-options"), "nosniff");
        assert_eq!(header("referrer-policy"), "no-referrer");
        assert_eq!(header("cache-control"), "no-store");
    }
    h.handle.shutdown().await;
}

/// S-58: an empty token was accepted, and an empty presented token then
/// matched it.
#[tokio::test]
async fn case09_an_empty_token_is_refused_at_start() {
    let history = History::open_in_memory().await.expect("history");
    let addr: SocketAddr = "127.0.0.1:0".parse().unwrap();
    let empty: SecretString = String::new().into();
    assert!(serve(addr, Arc::new(history), empty).is_err());
}

/// S-58: a job's detail page read every item row the job ever recorded,
/// however many. It now shows the first ones and says so.
#[tokio::test]
async fn case10_a_long_job_lists_its_first_items_and_says_so() {
    let h = boot().await;
    let history = History::open_in_memory().await.expect("history");
    let id = history
        .record_start(&JobSummary {
            row_id: 0,
            kind: "copy".into(),
            status: "succeeded".into(),
            started_at_ms: 1_777_473_000_000,
            finished_at_ms: Some(1_777_473_010_000),
            src_root: PathBuf::from("/src"),
            dst_root: PathBuf::from("/dst"),
            total_bytes: 0,
            files_ok: 0,
            files_failed: 0,
            verify_algo: None,
            options_json: None,
        })
        .await
        .expect("job");
    let rows: Vec<freally_history::ItemRow> = (0..freally_recovery::MAX_DETAIL_ITEMS + 5)
        .map(|n| freally_history::ItemRow {
            job_row_id: id.0,
            src: PathBuf::from(format!("/src/f{n}")),
            dst: PathBuf::from(format!("/dst/f{n}")),
            size: 1,
            status: "succeeded".into(),
            hash_hex: None,
            error_code: None,
            error_msg: None,
            timestamp_ms: 1_777_473_000_000 + n as i64,
        })
        .collect();
    history.record_items(rows).await.expect("items");
    h.handle.shutdown().await;

    let token = generate_token();
    let secret: SecretString = token.clone().into();
    let addr: SocketAddr = "127.0.0.1:0".parse().unwrap();
    let handle = serve(addr, Arc::new(history), secret).expect("serve");
    let url = format!("http://{}/jobs/{}", handle.local_addr(), id.0);
    let body = client()
        .get(&url)
        .header("Authorization", format!("Bearer {token}"))
        .send()
        .await
        .expect("send")
        .text()
        .await
        .unwrap();
    let shown = body.matches("<td>/src/f").count();
    assert_eq!(shown, freally_recovery::MAX_DETAIL_ITEMS, "rows shown");
    assert!(body.contains("first"), "says the list is cut: {body}");
    handle.shutdown().await;
}
