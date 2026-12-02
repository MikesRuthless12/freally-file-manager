//! Route handlers.
//!
//! Each handler returns `Result<T, RouteError>` so a History
//! failure renders a stable HTML error page rather than tower's
//! default text "Internal Server Error". The pages are read-only (the
//! owner's word, 2026-11-18): the copy history, nothing to restore or
//! download.

use std::collections::HashMap;

use askama::Template;
use axum::extract::{Path as AxumPath, Query, State};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use freally_history::{HistoryFilter, ItemRow, JobRowId, JobSummary};

use crate::error::RouteError;
use crate::server::ServerState;
use crate::templates::{
    ErrorTemplate, ItemView, JobDetailTemplate, JobView, JobsTemplate, LandingTemplate,
    human_bytes, iso_from_ms,
};

const RECENT_JOBS_LIMIT: u32 = 25;

/// `GET /` — landing page. Renders the most recent
/// [`RECENT_JOBS_LIMIT`] jobs.
pub(crate) async fn landing(State(state): State<ServerState>) -> Result<Html<String>, RouteError> {
    let jobs = state
        .db
        .search(HistoryFilter {
            limit: Some(RECENT_JOBS_LIMIT),
            ..HistoryFilter::default()
        })
        .await?;
    let recent = jobs.into_iter().map(job_view).collect();
    Ok(render(&LandingTemplate { recent })?)
}

/// The most jobs the list shows, newest first.
const MAX_LISTED_JOBS: u32 = 500;

/// `GET /jobs` — paginated job list with kind/status/text filters.
pub(crate) async fn jobs_list(
    State(state): State<ServerState>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Html<String>, RouteError> {
    let kind = params.get("kind").cloned().filter(|s| !s.is_empty());
    let status = params.get("status").cloned().filter(|s| !s.is_empty());
    let text = params.get("text").cloned().filter(|s| !s.is_empty());

    let jobs = state
        .db
        .search(HistoryFilter {
            kind: kind.clone(),
            status: status.clone(),
            text: text.clone(),
            // The newest jobs, not every job ever run (S-58).
            limit: Some(MAX_LISTED_JOBS),
            ..HistoryFilter::default()
        })
        .await?;
    let view = jobs.into_iter().map(job_view).collect();
    Ok(render(&JobsTemplate {
        jobs: view,
        kind_filter: kind.unwrap_or_default(),
        status_filter: status.unwrap_or_default(),
        text_filter: text.unwrap_or_default(),
    })?)
}

/// `GET /jobs/:id` — per-job detail page.
pub(crate) async fn job_detail(
    State(state): State<ServerState>,
    AxumPath(id): AxumPath<i64>,
) -> Result<Html<String>, RouteError> {
    let row_id = JobRowId(id);
    let job = state.db.get(row_id).await?.ok_or(RouteError::NotFound)?;
    // The first items, one more than shown so a cut list can say so: every
    // row the job ever recorded was read, however many (Gemini's review,
    // S-58).
    let mut items = state
        .db
        .items_for_page(row_id, crate::MAX_DETAIL_ITEMS as u32 + 1)
        .await?;
    let truncated = items.len() > crate::MAX_DETAIL_ITEMS;
    items.truncate(crate::MAX_DETAIL_ITEMS);
    let job_view = job_view(job);
    let item_views = items.into_iter().map(item_view).collect();
    Ok(render(&JobDetailTemplate {
        job: job_view,
        items: item_views,
        truncated,
        shown: crate::MAX_DETAIL_ITEMS,
    })?)
}

/// `GET /sessions` — mobile-pairing dashboard. Wired by Phase 37 in
/// a follow-up; until then we surface 501 with a Link header so a
/// programmatic poller can detect the deferral.
pub(crate) async fn sessions_stub() -> Result<Response, RouteError> {
    Err(RouteError::NotImplemented)
}

/// `GET /metrics` — Prometheus exposition. Deferred to Phase 48.
pub(crate) async fn metrics_stub() -> Result<Response, RouteError> {
    Err(RouteError::NotImplemented)
}

// -------------------------------------------------------------------------
// Helpers + view-model conversion
// -------------------------------------------------------------------------

fn render(t: &impl Template) -> Result<Html<String>, askama::Error> {
    Ok(Html(t.render()?))
}

pub(crate) fn job_view(job: JobSummary) -> JobView {
    JobView {
        row_id: job.row_id,
        kind: job.kind,
        status: job.status,
        started_iso: iso_from_ms(job.started_at_ms),
        src_root: job.src_root.to_string_lossy().into_owned(),
        dst_root: job.dst_root.to_string_lossy().into_owned(),
        total_bytes_human: human_bytes(job.total_bytes),
        files_ok: job.files_ok,
        files_failed: job.files_failed,
    }
}

fn item_view(item: ItemRow) -> ItemView {
    ItemView {
        src: item.src.to_string_lossy().into_owned(),
        dst: item.dst.to_string_lossy().into_owned(),
        size_human: human_bytes(item.size),
        status: item.status,
        error_msg: item.error_msg,
    }
}

// -------------------------------------------------------------------------
// `RouteError` → `Response` glue
// -------------------------------------------------------------------------

impl IntoResponse for RouteError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            RouteError::NotFound => (StatusCode::NOT_FOUND, "Not found.".to_string()),
            RouteError::NotImplemented => (
                StatusCode::NOT_IMPLEMENTED,
                "This route is reserved for a future phase.".to_string(),
            ),
            RouteError::History(e) => {
                tracing::error!(error = ?e, "history error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "History store unavailable.".to_string(),
                )
            }
            RouteError::Render(e) => {
                tracing::error!(error = ?e, "template render error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Template render failure.".to_string(),
                )
            }
        };
        let body = ErrorTemplate {
            status_code: status.as_u16(),
            status_text: status.canonical_reason().unwrap_or("error").to_string(),
            message,
        };
        match body.render() {
            Ok(html) => (status, Html(html)).into_response(),
            // Last-ditch fallback if even the error template fails.
            Err(_) => (status, "error").into_response(),
        }
    }
}
