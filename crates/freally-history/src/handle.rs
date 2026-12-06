//! `History` — the crate's single entry point.
//!
//! Wraps a `rusqlite::Connection` behind a Mutex + an Arc so every
//! Tauri command can clone a cheap handle out of `AppState`. All
//! public methods are `async fn` and hop to `spawn_blocking`
//! internally — SQLite is a synchronous library, and we refuse to
//! let a disk stall wedge the tokio runtime.
//!
//! Concurrency model: SQLite enforces a single writer per database,
//! so we serialise writes behind a Mutex rather than taking the cost
//! of a connection pool. The UI workload is bounded (handful of
//! writes per tree, ad-hoc reads when the drawer opens) — a pool
//! is worth it only for server-class traffic, which this never
//! sees.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use directories::ProjectDirs;
use rusqlite::{Connection, params};
use tokio::task;

use crate::error::HistoryError;
use crate::migrations;
use crate::types::{
    DEFAULT_SEARCH_LIMIT, DayTotal, HistoryFilter, ItemRow, JobRowId, JobSummary, KindBreakdown,
    Totals, VersionRecord, VersionRowId,
};

/// Cheap clonable handle. Every `tauri::command` takes one out of
/// `AppState`; cloning is `Arc::clone`.
#[derive(Clone)]
pub struct History {
    inner: Arc<Inner>,
}

struct Inner {
    /// Path on disk. Kept around for the Tauri layer's "show in
    /// folder" affordance and for `Display` on errors.
    path: PathBuf,
    /// Single writer-locked connection. We could use a `ReentrantMutex`
    /// to allow recursive reads, but the public surface is flat — a
    /// plain `Mutex` covers it.
    conn: Mutex<Connection>,
}

impl History {
    /// Open (or create) the default on-disk history at the OS user-
    /// data directory. On Windows:
    /// `%LOCALAPPDATA%\Freally 2026\history.db`. On macOS:
    /// `~/Library/Application Support/com.freally.filemanager/history.db`.
    /// On Linux: `$XDG_DATA_HOME/freally-2026/history.db`
    /// (default `~/.local/share/freally-2026/`).
    pub async fn open_default() -> Result<Self, HistoryError> {
        let path = default_db_path()?;
        Self::open_at(path).await
    }

    /// Open a history at an explicit path. Used by tests + the
    /// Phase 12 Settings "custom database path" knob.
    pub async fn open_at(path: PathBuf) -> Result<Self, HistoryError> {
        let path_for_worker = path.clone();
        let conn = task::spawn_blocking(move || -> Result<Connection, HistoryError> {
            // Ensure the parent directory exists — first run on a
            // fresh user profile may land here.
            if let Some(parent) = path_for_worker.parent()
                && !parent.as_os_str().is_empty()
            {
                std::fs::create_dir_all(parent)?;
            }
            let mut conn = Connection::open(&path_for_worker)?;
            log_ahead_synced_at_checkpoints(&conn);
            register_unicode_lower(&conn)?;
            migrations::apply_pending(&mut conn)?;
            Ok(conn)
        })
        .await
        .map_err(|_| HistoryError::WorkerPanicked)??;

        Ok(Self {
            inner: Arc::new(Inner {
                path,
                conn: Mutex::new(conn),
            }),
        })
    }

    /// In-memory database — isolated per call, never persists. Used
    /// by tests and by the Tauri harness when the app is launched
    /// with `--no-history`. Each in-memory DB is independent: two
    /// calls produce two separate stores.
    pub async fn open_in_memory() -> Result<Self, HistoryError> {
        let conn = task::spawn_blocking(|| -> Result<Connection, HistoryError> {
            let mut conn = Connection::open_in_memory()?;
            register_unicode_lower(&conn)?;
            migrations::apply_pending(&mut conn)?;
            Ok(conn)
        })
        .await
        .map_err(|_| HistoryError::WorkerPanicked)??;

        Ok(Self {
            inner: Arc::new(Inner {
                path: PathBuf::from(":memory:"),
                conn: Mutex::new(conn),
            }),
        })
    }

    /// On-disk location. Returns `":memory:"` for an in-memory DB.
    pub fn db_path(&self) -> &Path {
        &self.inner.path
    }

    // ---------- writes ----------

    /// Insert a new `jobs` row in the `"running"` status and return
    /// the assigned primary key. Later calls (`record_item`,
    /// `record_finish`) use this id. A job given no start time
    /// (`started_at_ms <= 0`, as a summary built from
    /// `..Default::default()` is) is stamped with the clock, as
    /// `record_finish` stamps the end.
    pub async fn record_start(&self, job: &JobSummary) -> Result<JobRowId, HistoryError> {
        let job = job.clone();
        let inner = self.inner.clone();
        task::spawn_blocking(move || -> Result<JobRowId, HistoryError> {
            let conn = lock_conn(&inner.conn);
            let src = path_to_str(&job.src_root);
            let dst = path_to_str(&job.dst_root);
            let started_at_ms = if job.started_at_ms > 0 {
                job.started_at_ms
            } else {
                now_ms_sync()
            };
            conn.execute(
                "INSERT INTO jobs
                    (kind, status, started_at_ms, finished_at_ms,
                     src_root, dst_root, total_bytes, files_ok, files_failed,
                     verify_algo, options_json)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    job.kind,
                    job.status,
                    started_at_ms,
                    job.finished_at_ms,
                    src,
                    dst,
                    job.total_bytes as i64,
                    job.files_ok as i64,
                    job.files_failed as i64,
                    job.verify_algo,
                    job.options_json,
                ],
            )?;
            Ok(JobRowId(conn.last_insert_rowid()))
        })
        .await
        .map_err(|_| HistoryError::WorkerPanicked)?
    }

    /// Append one `items` row.
    pub async fn record_item(&self, row: &ItemRow) -> Result<(), HistoryError> {
        let row = row.clone();
        let inner = self.inner.clone();
        task::spawn_blocking(move || -> Result<(), HistoryError> {
            let conn = lock_conn(&inner.conn);
            insert_item(&conn, &row)?;
            Ok(())
        })
        .await
        .map_err(|_| HistoryError::WorkerPanicked)?
    }

    /// Append many `items` rows in one transaction, in the order given.
    ///
    /// This is what a running copy uses: the rows of the files that
    /// finished in the last moment, written together, so a folder of
    /// small files waits on one write instead of one per file. All of
    /// the batch lands or none of it.
    pub async fn record_items(&self, rows: Vec<ItemRow>) -> Result<(), HistoryError> {
        if rows.is_empty() {
            return Ok(());
        }
        let inner = self.inner.clone();
        task::spawn_blocking(move || -> Result<(), HistoryError> {
            let mut conn = lock_conn(&inner.conn);
            let tx = conn.transaction()?;
            for row in &rows {
                insert_item(&tx, row)?;
            }
            tx.commit()?;
            Ok(())
        })
        .await
        .map_err(|_| HistoryError::WorkerPanicked)?
    }

    /// Close out a job: flip status, stamp `finished_at_ms`, update
    /// the totals. Usually called once per job; idempotent — calling
    /// it twice for the same row will simply overwrite the totals
    /// with the latest values.
    pub async fn record_finish(
        &self,
        row_id: JobRowId,
        status: &str,
        total_bytes: u64,
        files_ok: u64,
        files_failed: u64,
    ) -> Result<(), HistoryError> {
        let status = status.to_string();
        let inner = self.inner.clone();
        task::spawn_blocking(move || -> Result<(), HistoryError> {
            let conn = lock_conn(&inner.conn);
            conn.execute(
                "UPDATE jobs
                    SET status = ?1,
                        finished_at_ms = ?2,
                        total_bytes = ?3,
                        files_ok = ?4,
                        files_failed = ?5
                  WHERE id = ?6",
                params![
                    status,
                    now_ms_sync(),
                    total_bytes as i64,
                    files_ok as i64,
                    files_failed as i64,
                    row_id.0,
                ],
            )?;
            Ok(())
        })
        .await
        .map_err(|_| HistoryError::WorkerPanicked)?
    }

    /// Every job still marked `"running"`, made `"interrupted"`: called
    /// once as the app starts, before any job runs, so a row a crash or a
    /// reboot left behind says what happened instead of running for good.
    /// Returns how many rows it closed.
    ///
    /// The owner's choice (2026-12-05, *"Design around now"*; Apple's
    /// application US 2022/0365906): a copy onto the drive the app keeps its
    /// data on keeps no resume journal, so after a crash it is this row that
    /// shows it, and its re-run skips the files already identical.
    pub async fn mark_running_interrupted(&self) -> Result<u64, HistoryError> {
        let inner = self.inner.clone();
        task::spawn_blocking(move || -> Result<u64, HistoryError> {
            let conn = lock_conn(&inner.conn);
            let changed = conn.execute(
                "UPDATE jobs SET status = 'interrupted', finished_at_ms = ?1
                  WHERE status = 'running'",
                params![now_ms_sync()],
            )?;
            Ok(changed as u64)
        })
        .await
        .map_err(|_| HistoryError::WorkerPanicked)?
    }

    // ---------- reads ----------

    /// Search jobs by filter. Results ordered newest-first (by
    /// `started_at_ms DESC`) with a hard cap at
    /// [`DEFAULT_SEARCH_LIMIT`] so one noisy user profile doesn't
    /// blow up the IPC payload.
    pub async fn search(&self, filter: HistoryFilter) -> Result<Vec<JobSummary>, HistoryError> {
        let inner = self.inner.clone();
        task::spawn_blocking(move || -> Result<Vec<JobSummary>, HistoryError> {
            let conn = lock_conn(&inner.conn);
            let limit = filter
                .limit
                .unwrap_or(DEFAULT_SEARCH_LIMIT)
                .min(DEFAULT_SEARCH_LIMIT);

            // Dynamic WHERE so each filter-None passes through
            // untouched. Named parameters would be cleaner but
            // rusqlite's `query_map` insists on consistent param
            // counts; building the vec here keeps it readable.
            let mut sql = String::from(
                "SELECT id, kind, status, started_at_ms, finished_at_ms,
                        src_root, dst_root, total_bytes, files_ok, files_failed,
                        verify_algo, options_json
                   FROM jobs",
            );
            let mut clauses: Vec<String> = Vec::new();
            let mut args: Vec<rusqlite::types::Value> = Vec::new();
            if let Some(since) = filter.started_since_ms {
                clauses.push(format!("started_at_ms >= ?{}", clauses.len() + 1));
                args.push(rusqlite::types::Value::Integer(since));
            }
            if let Some(until) = filter.started_until_ms {
                clauses.push(format!("started_at_ms <= ?{}", clauses.len() + 1));
                args.push(rusqlite::types::Value::Integer(until));
            }
            if let Some(kind) = filter.kind.as_deref() {
                clauses.push(format!("kind = ?{}", clauses.len() + 1));
                args.push(rusqlite::types::Value::Text(kind.to_string()));
            }
            if let Some(status) = filter.status.as_deref() {
                clauses.push(format!("status = ?{}", clauses.len() + 1));
                args.push(rusqlite::types::Value::Text(status.to_string()));
            }
            if let Some(text) = filter.text.as_deref()
                && !text.is_empty()
            {
                // The words are taken as written: `%` and `_` would be
                // wildcards in `LIKE`, so they (and the escape itself) are
                // escaped. `!`, not `\`, which every Windows path holds.
                let literal = text
                    .to_lowercase()
                    .replace('!', "!!")
                    .replace('%', "!%")
                    .replace('_', "!_");
                let needle = format!("%{literal}%");
                let idx = clauses.len() + 1;
                clauses.push(format!(
                    "(freally_lower(src_root) LIKE ?{idx} ESCAPE '!' \
                     OR freally_lower(dst_root) LIKE ?{idx} ESCAPE '!')"
                ));
                args.push(rusqlite::types::Value::Text(needle));
            }
            if !clauses.is_empty() {
                sql.push_str(" WHERE ");
                sql.push_str(&clauses.join(" AND "));
            }
            sql.push_str(" ORDER BY started_at_ms DESC LIMIT ?");
            sql.push_str(&(clauses.len() + 1).to_string());
            args.push(rusqlite::types::Value::Integer(i64::from(limit)));

            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(rusqlite::params_from_iter(args), row_to_summary)?;
            let mut out = Vec::new();
            for row in rows {
                out.push(row?);
            }
            Ok(out)
        })
        .await
        .map_err(|_| HistoryError::WorkerPanicked)?
    }

    /// The first `limit` `items` rows for the given `job_id`, oldest-first:
    /// for a page that shows a job, which `items_for` would read whole
    /// however many rows it has.
    pub async fn items_for_page(
        &self,
        job_id: JobRowId,
        limit: u32,
    ) -> Result<Vec<ItemRow>, HistoryError> {
        let inner = self.inner.clone();
        task::spawn_blocking(move || -> Result<Vec<ItemRow>, HistoryError> {
            let conn = lock_conn(&inner.conn);
            let mut stmt = conn.prepare(
                "SELECT job_id, src, dst, size, status, hash_hex,
                        error_code, error_msg, timestamp_ms
                   FROM items
                  WHERE job_id = ?1
               ORDER BY timestamp_ms ASC, id ASC
                  LIMIT ?2",
            )?;
            let rows = stmt.query_map(params![job_id.0, limit], row_to_item)?;
            let mut out = Vec::new();
            for row in rows {
                out.push(row?);
            }
            Ok(out)
        })
        .await
        .map_err(|_| HistoryError::WorkerPanicked)?
    }

    /// Mark items of `job_id` that a retry has since copied: each failed
    /// row for a `(src, dst)` in `done` becomes `ok` with its size, and the
    /// job's counts move with them, in one transaction. Returns how many
    /// rows changed. An elevated retry's successes were never written
    /// back, so the job kept listing them as failed, and offered them for
    /// elevation again (Gemini's review, S-69).
    pub async fn mark_retried_ok(
        &self,
        job_id: JobRowId,
        done: Vec<(PathBuf, PathBuf, u64)>,
    ) -> Result<u64, HistoryError> {
        if done.is_empty() {
            return Ok(0);
        }
        let inner = self.inner.clone();
        task::spawn_blocking(move || -> Result<u64, HistoryError> {
            let mut conn = lock_conn(&inner.conn);
            let tx = conn.transaction()?;
            let now = now_ms_sync();
            let mut changed = 0u64;
            for (src, dst, bytes) in &done {
                changed += tx.execute(
                    "UPDATE items
                        SET status = 'ok', size = ?1, error_code = NULL,
                            error_msg = NULL, timestamp_ms = ?2
                      WHERE job_id = ?3 AND src = ?4 AND dst = ?5 AND status = 'failed'",
                    params![
                        *bytes as i64,
                        now,
                        job_id.0,
                        path_to_str(src),
                        path_to_str(dst)
                    ],
                )? as u64;
            }
            tx.execute(
                "UPDATE jobs
                    SET files_ok = files_ok + ?1,
                        files_failed = MAX(files_failed - ?1, 0)
                  WHERE id = ?2",
                params![changed as i64, job_id.0],
            )?;
            tx.commit()?;
            Ok(changed)
        })
        .await
        .map_err(|_| HistoryError::WorkerPanicked)?
    }

    /// Every `items` row for the given `job_id`, oldest-first.
    pub async fn items_for(&self, job_id: JobRowId) -> Result<Vec<ItemRow>, HistoryError> {
        let inner = self.inner.clone();
        task::spawn_blocking(move || -> Result<Vec<ItemRow>, HistoryError> {
            let conn = lock_conn(&inner.conn);
            let mut stmt = conn.prepare(
                "SELECT job_id, src, dst, size, status, hash_hex,
                        error_code, error_msg, timestamp_ms
                   FROM items
                  WHERE job_id = ?1
               ORDER BY timestamp_ms ASC, id ASC",
            )?;
            let rows = stmt.query_map(params![job_id.0], row_to_item)?;
            let mut out = Vec::new();
            for row in rows {
                out.push(row?);
            }
            Ok(out)
        })
        .await
        .map_err(|_| HistoryError::WorkerPanicked)?
    }

    /// Fetch one job by rowid. Returns `None` if the row was purged.
    pub async fn get(&self, job_id: JobRowId) -> Result<Option<JobSummary>, HistoryError> {
        let inner = self.inner.clone();
        task::spawn_blocking(move || -> Result<Option<JobSummary>, HistoryError> {
            let conn = lock_conn(&inner.conn);
            let mut stmt = conn.prepare(
                "SELECT id, kind, status, started_at_ms, finished_at_ms,
                        src_root, dst_root, total_bytes, files_ok, files_failed,
                        verify_algo, options_json
                   FROM jobs
                  WHERE id = ?1",
            )?;
            let mut rows = stmt.query(params![job_id.0])?;
            if let Some(row) = rows.next()? {
                Ok(Some(row_to_summary(row)?))
            } else {
                Ok(None)
            }
        })
        .await
        .map_err(|_| HistoryError::WorkerPanicked)?
    }

    /// Delete every job whose `started_at_ms` is older than `days *
    /// 86_400_000 ms` ago. Items cascade via the foreign-key rule.
    /// Returns the number of rows deleted from `jobs`.
    pub async fn purge_older_than(&self, days: u32) -> Result<u64, HistoryError> {
        let inner = self.inner.clone();
        // Clamp `days` to ~100 years so the multiplication below
        // can't overflow `i64` and produce a future cutoff that
        // wipes every row. Without this an IPC caller passing
        // `u32::MAX` (or close to it) would blow past `i64::MAX`
        // when multiplied by 86_400_000, wrap, and surface as a
        // bogus future timestamp.
        const MAX_DAYS: u32 = 36_500;
        let clamped_days = days.min(MAX_DAYS);
        task::spawn_blocking(move || -> Result<u64, HistoryError> {
            let conn = lock_conn(&inner.conn);
            let cutoff =
                now_ms_sync().saturating_sub(i64::from(clamped_days).saturating_mul(86_400_000));
            let n = conn.execute("DELETE FROM jobs WHERE started_at_ms < ?1", params![cutoff])?;
            Ok(n as u64)
        })
        .await
        .map_err(|_| HistoryError::WorkerPanicked)?
    }

    /// Remove one job and its items (the history column's "Remove").
    /// `false` when there was no such job.
    pub async fn delete_job(&self, job_id: JobRowId) -> Result<bool, HistoryError> {
        let inner = self.inner.clone();
        task::spawn_blocking(move || -> Result<bool, HistoryError> {
            // One transaction: a failure between the two deletes left the
            // job without its items (Gemini's review, B-90).
            let mut conn = lock_conn(&inner.conn);
            let tx = conn.transaction()?;
            tx.execute("DELETE FROM items WHERE job_id = ?1", [job_id.0])?;
            let n = tx.execute("DELETE FROM jobs WHERE id = ?1", [job_id.0])?;
            tx.commit()?;
            Ok(n > 0)
        })
        .await
        .map_err(|_| HistoryError::WorkerPanicked)?
    }

    /// Wipe every row from both tables. Used by the Phase 10
    /// "Reset statistics" button. `VACUUM` is intentionally *not*
    /// run here — the file stays allocated so subsequent inserts
    /// don't re-grow from zero.
    pub async fn clear_all(&self) -> Result<u64, HistoryError> {
        let inner = self.inner.clone();
        task::spawn_blocking(move || -> Result<u64, HistoryError> {
            let mut conn = lock_conn(&inner.conn);
            // Items cascade via the FK rule, but an explicit delete
            // also covers pathological cases where the cascade was
            // disabled (some SQLite builds disable it by default). One
            // transaction, so both go or neither does (B-90).
            let tx = conn.transaction()?;
            tx.execute("DELETE FROM items", [])?;
            let n = tx.execute("DELETE FROM jobs", [])?;
            tx.commit()?;
            Ok(n as u64)
        })
        .await
        .map_err(|_| HistoryError::WorkerPanicked)?
    }

    // ---------- aggregates (Phase 10) ----------

    /// Lifetime aggregates. `since_ms` filters by
    /// `jobs.started_at_ms >= since_ms`; pass `None` for "all time".
    ///
    /// Computed in a single read-only transaction so the numbers
    /// are internally consistent even if the Tauri runner is
    /// writing a fresh row while this runs.
    pub async fn totals(&self, since_ms: Option<i64>) -> Result<Totals, HistoryError> {
        let inner = self.inner.clone();
        task::spawn_blocking(move || -> Result<Totals, HistoryError> {
            let conn = lock_conn(&inner.conn);
            let tx = conn.unchecked_transaction()?;
            let (where_clause, since_param) = since_clause(since_ms);

            // Overall counters.
            let mut totals = Totals::default();
            let overall_sql = format!(
                "SELECT COUNT(*) AS jobs,
                        COALESCE(SUM(total_bytes), 0) AS bytes,
                        COALESCE(SUM(files_ok), 0) AS files,
                        COALESCE(SUM(CASE WHEN status = 'failed' THEN 1 ELSE 0 END), 0) AS errors,
                        COALESCE(SUM(CASE
                            WHEN finished_at_ms IS NOT NULL AND finished_at_ms >= started_at_ms
                            THEN finished_at_ms - started_at_ms
                            ELSE 0
                        END), 0) AS duration_ms
                   FROM jobs{where_clause}"
            );
            let mut stmt = tx.prepare(&overall_sql)?;
            let rows = stmt.query_map(rusqlite::params_from_iter(since_param.clone()), |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, i64>(4)?,
                ))
            })?;
            for r in rows {
                let (j, b, f, e, d) = r?;
                totals.jobs = j as u64;
                totals.bytes = b as u64;
                totals.files = f as u64;
                totals.errors = e as u64;
                totals.duration_ms = d as u64;
            }
            drop(stmt);

            // Per-kind breakdown.
            let kind_sql = format!(
                "SELECT kind,
                        COALESCE(SUM(total_bytes), 0) AS bytes,
                        COALESCE(SUM(files_ok), 0) AS files,
                        COUNT(*) AS jobs
                   FROM jobs{where_clause}
                  GROUP BY kind
                  ORDER BY kind"
            );
            let mut stmt = tx.prepare(&kind_sql)?;
            let rows = stmt.query_map(rusqlite::params_from_iter(since_param), |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                ))
            })?;
            for r in rows {
                let (kind, b, f, j) = r?;
                totals.by_kind.insert(
                    kind,
                    KindBreakdown {
                        bytes: b as u64,
                        files: f as u64,
                        jobs: j as u64,
                    },
                );
            }

            Ok(totals)
        })
        .await
        .map_err(|_| HistoryError::WorkerPanicked)?
    }

    /// Per-day buckets for the sparkline. Results are oldest-first;
    /// callers fill gaps (days with zero jobs) client-side so the
    /// chart has a dense 30-point series.
    ///
    /// `since_ms` is typically "30 days ago at UTC midnight"; the
    /// UI computes that and hands it in.
    pub async fn daily_totals(&self, since_ms: i64) -> Result<Vec<DayTotal>, HistoryError> {
        let inner = self.inner.clone();
        task::spawn_blocking(move || -> Result<Vec<DayTotal>, HistoryError> {
            let conn = lock_conn(&inner.conn);
            // SQLite's `strftime('%s', ...)` works on seconds; our
            // `started_at_ms` is milliseconds. Divide inline; group
            // by the floored day-count. `86400000` ms / day.
            let sql = "
                SELECT (started_at_ms / 86400000) * 86400000 AS day_ms,
                       COALESCE(SUM(total_bytes), 0) AS bytes,
                       COALESCE(SUM(files_ok), 0)   AS files,
                       COUNT(*)                      AS jobs
                  FROM jobs
                 WHERE started_at_ms >= ?1
              GROUP BY day_ms
              ORDER BY day_ms ASC";
            let mut stmt = conn.prepare(sql)?;
            let rows = stmt.query_map(params![since_ms], |row| {
                Ok(DayTotal {
                    date_ms: row.get(0)?,
                    bytes: row.get::<_, i64>(1)? as u64,
                    files: row.get::<_, i64>(2)? as u64,
                    jobs: row.get::<_, i64>(3)? as u64,
                })
            })?;
            let mut out = Vec::new();
            for r in rows {
                out.push(r?);
            }
            Ok(out)
        })
        .await
        .map_err(|_| HistoryError::WorkerPanicked)?
    }

    // ---------- Phase 42 Part B — versions table ----------

    /// Insert a new `versions` row and return the assigned row id.
    /// `record.row_id` is ignored on input; the returned
    /// [`VersionRowId`] is the authoritative primary key.
    pub async fn record_version(
        &self,
        record: &VersionRecord,
    ) -> Result<VersionRowId, HistoryError> {
        let record = record.clone();
        let inner = self.inner.clone();
        task::spawn_blocking(move || -> Result<VersionRowId, HistoryError> {
            let conn = lock_conn(&inner.conn);
            conn.execute(
                "INSERT INTO versions
                    (dst_path, ts, manifest_blake3, size, retained_until,
                     triggered_by_job_id)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    path_to_str(&record.dst_path),
                    record.ts_ms,
                    record.manifest_blake3.as_slice(),
                    record.size as i64,
                    record.retained_until_ms,
                    record.triggered_by_job_id,
                ],
            )?;
            Ok(VersionRowId(conn.last_insert_rowid()))
        })
        .await
        .map_err(|_| HistoryError::WorkerPanicked)?
    }

    /// Pull every version recorded for `dst_path`, newest-first.
    /// Used by the Settings → Versions panel and the per-file
    /// "previous versions" context menu.
    pub async fn versions_for_path(
        &self,
        dst_path: PathBuf,
    ) -> Result<Vec<VersionRecord>, HistoryError> {
        let inner = self.inner.clone();
        task::spawn_blocking(move || -> Result<Vec<VersionRecord>, HistoryError> {
            let conn = lock_conn(&inner.conn);
            let mut stmt = conn.prepare(
                "SELECT id, dst_path, ts, manifest_blake3, size,
                        retained_until, triggered_by_job_id
                   FROM versions
                  WHERE dst_path = ?1
                  ORDER BY ts DESC",
            )?;
            let rows = stmt
                .query_map([path_to_str(&dst_path)], |row| {
                    // A hash of any other length is an error: padded or
                    // cut, it named a manifest that isn't there (Gemini's
                    // review, B-90).
                    let manifest_bytes: Vec<u8> = row.get(3)?;
                    let manifest_blake3: [u8; 32] =
                        manifest_bytes.as_slice().try_into().map_err(|_| {
                            rusqlite::Error::FromSqlConversionFailure(
                                3,
                                rusqlite::types::Type::Blob,
                                format!(
                                    "a version's hash is {} bytes, not 32",
                                    manifest_bytes.len()
                                )
                                .into(),
                            )
                        })?;
                    Ok(VersionRecord {
                        row_id: row.get(0)?,
                        dst_path: PathBuf::from(row.get::<_, String>(1)?),
                        ts_ms: row.get(2)?,
                        manifest_blake3,
                        size: row.get::<_, i64>(4)? as u64,
                        retained_until_ms: row.get(5)?,
                        triggered_by_job_id: row.get(6)?,
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?;
            Ok(rows)
        })
        .await
        .map_err(|_| HistoryError::WorkerPanicked)?
    }

    /// Delete the supplied version rows by id. Returns the number of
    /// rows actually removed (for sanity-checking pruning policies).
    /// Used by the Phase 42 retention pruner *after*
    /// `select_for_pruning` decides which ids to drop.
    pub async fn delete_versions(&self, ids: Vec<VersionRowId>) -> Result<u64, HistoryError> {
        if ids.is_empty() {
            return Ok(0);
        }
        let inner = self.inner.clone();
        task::spawn_blocking(move || -> Result<u64, HistoryError> {
            let mut conn = lock_conn(&inner.conn);
            let tx = conn.transaction()?;
            let mut total = 0u64;
            {
                let mut stmt = tx.prepare("DELETE FROM versions WHERE id = ?1")?;
                for id in ids {
                    total += stmt.execute(params![id.0])? as u64;
                }
            }
            tx.commit()?;
            Ok(total)
        })
        .await
        .map_err(|_| HistoryError::WorkerPanicked)?
    }
}

/// Build the `WHERE started_at_ms >= ?1` suffix + the param vector
/// that goes with it. Returns an empty suffix + empty params when
/// the caller asked for "all time".
fn since_clause(since_ms: Option<i64>) -> (&'static str, Vec<rusqlite::types::Value>) {
    match since_ms {
        Some(v) => (
            " WHERE started_at_ms >= ?1",
            vec![rusqlite::types::Value::Integer(v)],
        ),
        None => ("", Vec::new()),
    }
}

fn row_to_summary(row: &rusqlite::Row<'_>) -> rusqlite::Result<JobSummary> {
    Ok(JobSummary {
        row_id: row.get(0)?,
        kind: row.get(1)?,
        status: row.get(2)?,
        started_at_ms: row.get(3)?,
        finished_at_ms: row.get(4)?,
        src_root: PathBuf::from(row.get::<_, String>(5)?),
        dst_root: PathBuf::from(row.get::<_, String>(6)?),
        total_bytes: row.get::<_, i64>(7)? as u64,
        files_ok: row.get::<_, i64>(8)? as u64,
        files_failed: row.get::<_, i64>(9)? as u64,
        verify_algo: row.get(10)?,
        options_json: row.get(11)?,
    })
}

fn row_to_item(row: &rusqlite::Row<'_>) -> rusqlite::Result<ItemRow> {
    Ok(ItemRow {
        job_row_id: row.get(0)?,
        src: PathBuf::from(row.get::<_, String>(1)?),
        dst: PathBuf::from(row.get::<_, String>(2)?),
        size: row.get::<_, i64>(3)? as u64,
        status: row.get(4)?,
        hash_hex: row.get(5)?,
        error_code: row.get(6)?,
        error_msg: row.get(7)?,
        timestamp_ms: row.get(8)?,
    })
}

/// One `items` row. The statement is cached on the connection, so a
/// batch prepares it once.
fn insert_item(conn: &Connection, row: &ItemRow) -> rusqlite::Result<()> {
    conn.prepare_cached(
        "INSERT INTO items
            (job_id, src, dst, size, status, hash_hex,
             error_code, error_msg, timestamp_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
    )?
    .execute(params![
        row.job_row_id,
        path_to_str(&row.src),
        path_to_str(&row.dst),
        row.size as i64,
        row.status,
        row.hash_hex,
        row.error_code,
        row.error_msg,
        row.timestamp_ms,
    ])?;
    Ok(())
}

/// Put an on-disk history on a write-ahead log that is synced at its
/// checkpoints, never at every row.
///
/// The runner writes one row per copied file while the copy runs, and
/// the engine waits on it. SQLite's defaults (a rollback journal, every
/// transaction flushed to the medium) made each row cost several
/// milliseconds: measured on an NVMe drive, 2 000 rows took 9.8 s, so a
/// folder of small files copied at about 200 files a second in the app
/// however fast the engine was. The log keeps the database whole across
/// a crash or a power cut; what a power cut can cost is the last rows
/// of a history, which the resume journal does not depend on.
///
/// Best effort, in order: a filesystem that cannot hold the log's
/// shared memory (some network shares) answers with the mode it kept,
/// and then the flush-per-transaction default stays, because relaxing
/// it under a rollback journal is what risks the file.
/// The connection, even after a panic while it was held: one panic
/// poisoned the lock, and every later call failed for good (Gemini's
/// review, B-90). SQLite itself is sound: a transaction the panic left is
/// rolled back as its guard unwinds.
fn lock_conn(conn: &Mutex<Connection>) -> std::sync::MutexGuard<'_, Connection> {
    conn.lock().unwrap_or_else(|poisoned| {
        conn.clear_poison();
        poisoned.into_inner()
    })
}

/// `freally_lower(text)`: Rust's Unicode lowercasing, for the search. It
/// lowercased its words with Rust's rules and the paths with SQLite's
/// ASCII-only `LOWER()`, so `É` never found `Élan` (B-90).
fn register_unicode_lower(conn: &Connection) -> rusqlite::Result<()> {
    use rusqlite::functions::FunctionFlags;
    conn.create_scalar_function(
        "freally_lower",
        1,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
        |ctx| Ok(ctx.get::<Option<String>>(0)?.map(|s| s.to_lowercase())),
    )
}

fn log_ahead_synced_at_checkpoints(conn: &Connection) {
    let mode: rusqlite::Result<String> =
        conn.pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get(0));
    if mode.is_ok_and(|m| m.eq_ignore_ascii_case("wal")) {
        let _ = conn.pragma_update(None, "synchronous", "NORMAL");
    }
}

/// Lossy path-to-string conversion. SQLite `TEXT` is UTF-8; on the
/// handful of Windows filenames that aren't valid UTF-8 we take the
/// lossy transform rather than refuse to record the history row.
/// Phase 17 security review will revisit if this matters.
fn path_to_str(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

fn now_ms_sync() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Resolve the default on-disk path. Exposed as a free function so
/// the Tauri layer can show "database: `<path>`" in the About dialog
/// without opening the DB.
pub fn default_db_path() -> Result<PathBuf, HistoryError> {
    let dirs = ProjectDirs::from("com", "Freally", "freally-file-manager")
        .ok_or(HistoryError::NoDataDir)?;
    let dir = dirs.data_dir().to_path_buf();
    Ok(dir.join("history.db"))
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn fresh() -> History {
        History::open_in_memory().await.expect("open")
    }

    fn dummy_job() -> JobSummary {
        JobSummary {
            row_id: 0,
            kind: "copy".into(),
            status: "running".into(),
            started_at_ms: 1_000,
            finished_at_ms: None,
            src_root: PathBuf::from("/src"),
            dst_root: PathBuf::from("/dst"),
            total_bytes: 0,
            files_ok: 0,
            files_failed: 0,
            verify_algo: None,
            options_json: None,
        }
    }

    /// The owner's choice (2026-12-05): a job a crash left "running" is
    /// marked interrupted at the next start; a finished one keeps its status.
    #[tokio::test]
    async fn a_job_left_running_is_marked_interrupted_and_a_finished_one_is_not() {
        let h = fresh().await;
        let left = h.record_start(&dummy_job()).await.unwrap();
        let done = h.record_start(&dummy_job()).await.unwrap();
        h.record_finish(done, "succeeded", 1, 1, 0).await.unwrap();
        assert_eq!(h.mark_running_interrupted().await.unwrap(), 1);
        assert_eq!(h.get(left).await.unwrap().unwrap().status, "interrupted");
        assert_eq!(h.get(done).await.unwrap().unwrap().status, "succeeded");
        assert_eq!(h.mark_running_interrupted().await.unwrap(), 0, "once only");
    }

    #[tokio::test]
    async fn delete_job_removes_that_job_and_its_items_only() {
        let h = fresh().await;
        let keep = h.record_start(&dummy_job()).await.unwrap();
        let gone = h.record_start(&dummy_job()).await.unwrap();
        assert!(h.delete_job(gone).await.unwrap(), "one row removed");
        assert!(h.get(gone).await.unwrap().is_none());
        assert!(h.get(keep).await.unwrap().is_some(), "the other job stays");
        assert!(!h.delete_job(gone).await.unwrap(), "nothing left to remove");
    }

    /// B-90 (Gemini, 2026-12-01): a second program holding the database
    /// for a moment (the CLI beside the window) failed every write at once
    /// with SQLITE_BUSY; a write waits for it now.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_write_waits_for_another_writer_instead_of_failing() {
        let (dir, h) = on_disk().await;
        let other = rusqlite::Connection::open(dir.path().join("history.db")).unwrap();
        other.execute_batch("BEGIN EXCLUSIVE").unwrap();
        let release = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(300));
            other.execute_batch("COMMIT").unwrap();
        });
        h.record_start(&dummy_job())
            .await
            .expect("the write waits its turn");
        release.join().unwrap();
    }

    /// B-90: a job's two deletes ran outside a transaction, so a failure
    /// between them left the job without its items.
    #[tokio::test]
    async fn a_delete_takes_a_job_and_its_items_together_or_not_at_all() {
        let h = fresh().await;
        let job = h.record_start(&dummy_job()).await.unwrap();
        h.record_item(&ItemRow {
            job_row_id: job.0,
            src: PathBuf::from("/src/a"),
            dst: PathBuf::from("/dst/a"),
            size: 1,
            status: "ok".into(),
            hash_hex: None,
            error_code: None,
            error_msg: None,
            timestamp_ms: 1,
        })
        .await
        .unwrap();
        {
            let conn = h.inner.conn.lock().unwrap();
            conn.execute_batch(
                "CREATE TRIGGER refuse BEFORE DELETE ON jobs BEGIN SELECT RAISE(ABORT, 'no'); END;",
            )
            .unwrap();
        }
        assert!(h.delete_job(job).await.is_err());
        assert!(h.clear_all().await.is_err());
        let items: i64 = h
            .inner
            .conn
            .lock()
            .unwrap()
            .query_row("SELECT COUNT(*) FROM items", [], |r| r.get(0))
            .unwrap();
        assert_eq!(items, 1, "the job's item stays with it");
    }

    /// B-90: one panic while the connection was held poisoned its lock,
    /// and every later call failed for good.
    #[tokio::test]
    async fn one_panic_doesnt_end_the_history() {
        let h = fresh().await;
        let inner = h.inner.clone();
        let _ = std::thread::spawn(move || {
            let _held = inner.conn.lock().unwrap();
            panic!("a panic while the connection is held");
        })
        .join();
        assert!(h.inner.conn.is_poisoned());
        h.record_start(&dummy_job())
            .await
            .expect("history works on");
    }

    /// B-90: a version's hash of the wrong length was padded or cut to 32
    /// bytes and returned as if it were the real one.
    #[tokio::test]
    async fn a_versions_hash_of_the_wrong_length_is_an_error() {
        let h = fresh().await;
        {
            let conn = h.inner.conn.lock().unwrap();
            conn.execute(
                "INSERT INTO versions (dst_path, ts, manifest_blake3, size) VALUES (?1, 1, ?2, 1)",
                rusqlite::params!["/dst/a", vec![7u8; 16]],
            )
            .unwrap();
        }
        assert!(h.versions_for_path(PathBuf::from("/dst/a")).await.is_err());
    }

    /// B-90: the search lowercased its words with Rust's rules but the
    /// paths with SQLite's ASCII-only `LOWER()`, so `É` never found `Élan`.
    #[tokio::test]
    async fn a_search_folds_case_beyond_ascii() {
        let h = fresh().await;
        h.record_start(&JobSummary {
            src_root: PathBuf::from("/photos/Élan"),
            ..dummy_job()
        })
        .await
        .unwrap();
        let found = h
            .search(HistoryFilter {
                text: Some("élan".into()),
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(found.len(), 1);
    }

    #[tokio::test]
    async fn record_start_returns_monotonic_row_ids() {
        let h = fresh().await;
        let a = h.record_start(&dummy_job()).await.unwrap();
        let b = h.record_start(&dummy_job()).await.unwrap();
        assert!(b.0 > a.0);
    }

    #[tokio::test]
    async fn record_finish_updates_status_and_totals() {
        let h = fresh().await;
        let id = h.record_start(&dummy_job()).await.unwrap();
        h.record_finish(id, "succeeded", 100, 2, 0).await.unwrap();
        let got = h.get(id).await.unwrap().expect("row");
        assert_eq!(got.status, "succeeded");
        assert_eq!(got.total_bytes, 100);
        assert_eq!(got.files_ok, 2);
        assert!(got.finished_at_ms.is_some());
    }

    #[tokio::test]
    async fn search_filters_by_kind_and_status() {
        let h = fresh().await;
        let a = h.record_start(&dummy_job()).await.unwrap();
        let mut mv = dummy_job();
        mv.kind = "move".into();
        mv.started_at_ms = 2_000;
        h.record_start(&mv).await.unwrap();
        h.record_finish(a, "succeeded", 0, 0, 0).await.unwrap();

        let copy_done = h
            .search(HistoryFilter {
                kind: Some("copy".into()),
                status: Some("succeeded".into()),
                ..HistoryFilter::default()
            })
            .await
            .unwrap();
        assert_eq!(copy_done.len(), 1);
        assert_eq!(copy_done[0].kind, "copy");

        let moves = h
            .search(HistoryFilter {
                kind: Some("move".into()),
                ..HistoryFilter::default()
            })
            .await
            .unwrap();
        assert_eq!(moves.len(), 1);
        assert_eq!(moves[0].kind, "move");
    }

    #[tokio::test]
    async fn search_text_matches_both_roots() {
        let h = fresh().await;
        let mut j = dummy_job();
        j.src_root = PathBuf::from("/home/kevin/photos");
        j.dst_root = PathBuf::from("/mnt/backup");
        h.record_start(&j).await.unwrap();

        let hits = h
            .search(HistoryFilter {
                text: Some("photos".into()),
                ..HistoryFilter::default()
            })
            .await
            .unwrap();
        assert_eq!(hits.len(), 1);

        let hits2 = h
            .search(HistoryFilter {
                text: Some("backup".into()),
                ..HistoryFilter::default()
            })
            .await
            .unwrap();
        assert_eq!(hits2.len(), 1);

        let miss = h
            .search(HistoryFilter {
                text: Some("nonexistent".into()),
                ..HistoryFilter::default()
            })
            .await
            .unwrap();
        assert_eq!(miss.len(), 0);
    }

    /// The RC review, 2026-11-18: the words searched for went into `LIKE`
    /// as they were, so `_` and `%` in them matched any letter and any
    /// run of letters (searching `a_b` found `axb`; `%` found everything).
    #[tokio::test]
    async fn search_text_takes_underscore_percent_and_backslash_literally() {
        let h = fresh().await;
        for (src, at) in [
            (r"C:\work\a_b", 1_000),
            (r"C:\work\axb", 2_000),
            (r"C:\work\100% done", 3_000),
            (r"C:\work\100 done", 4_000),
        ] {
            let mut j = dummy_job();
            j.src_root = PathBuf::from(src);
            j.started_at_ms = at;
            h.record_start(&j).await.unwrap();
        }
        let found = |text: &str| {
            let h = h.clone();
            let text = text.to_string();
            async move {
                h.search(HistoryFilter {
                    text: Some(text),
                    ..HistoryFilter::default()
                })
                .await
                .unwrap()
                .into_iter()
                .map(|s| s.src_root.to_string_lossy().into_owned())
                .collect::<Vec<_>>()
            }
        };
        assert_eq!(found("a_b").await, vec![r"C:\work\a_b"]);
        assert_eq!(found("100%").await, vec![r"C:\work\100% done"]);
        assert_eq!(
            found(r"work\a_").await,
            vec![r"C:\work\a_b"],
            "a backslash and an underscore, both as written"
        );
        assert_eq!(
            found("!").await,
            Vec::<String>::new(),
            "the escape is no wildcard either"
        );
    }

    #[tokio::test]
    async fn items_for_returns_inserted_rows_oldest_first() {
        let h = fresh().await;
        let id = h.record_start(&dummy_job()).await.unwrap();
        for i in 0..3 {
            h.record_item(&ItemRow {
                job_row_id: id.0,
                src: PathBuf::from(format!("/s{i}")),
                dst: PathBuf::from(format!("/d{i}")),
                size: i * 100,
                status: "ok".into(),
                hash_hex: None,
                error_code: None,
                error_msg: None,
                timestamp_ms: (i as i64) * 10,
            })
            .await
            .unwrap();
        }
        let items = h.items_for(id).await.unwrap();
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].size, 0);
        assert_eq!(items[2].size, 200);
    }

    /// A job written without a start time (seven writers build their
    /// summary from `..Default::default()`) is stamped with the clock:
    /// a start of 0 dated the row 1970, sank it to the bottom of the
    /// list, put 56 years in the totals' busy time and let "Purge >
    /// 30 days" delete it the moment it was written (the app leg's
    /// `@history.clear`, 2026-11-17).
    #[tokio::test]
    async fn record_start_stamps_the_clock_when_no_start_is_given() {
        let h = fresh().await;
        let before = now_ms_sync();
        let id = h
            .record_start(&JobSummary {
                kind: "salvage".into(),
                status: "running".into(),
                ..Default::default()
            })
            .await
            .unwrap();
        let after = now_ms_sync();
        let row = h.get(id).await.unwrap().unwrap();
        assert!(
            (before..=after).contains(&row.started_at_ms),
            "started_at_ms {} not stamped between {before} and {after}",
            row.started_at_ms
        );
        assert_eq!(
            h.purge_older_than(30).await.unwrap(),
            0,
            "a job just written is not 30 days old"
        );
        assert!(h.get(id).await.unwrap().is_some());
    }

    #[tokio::test]
    async fn purge_older_than_drops_jobs_and_cascades_items() {
        let h = fresh().await;
        let id = h.record_start(&dummy_job()).await.unwrap(); // started_at_ms = 1_000
        h.record_item(&ItemRow {
            job_row_id: id.0,
            src: "/s".into(),
            dst: "/d".into(),
            size: 0,
            status: "ok".into(),
            hash_hex: None,
            error_code: None,
            error_msg: None,
            timestamp_ms: 0,
        })
        .await
        .unwrap();

        // Purging with days = 0 removes anything strictly before
        // "now"; the 1_000 ms timestamp we stamped is ancient.
        let dropped = h.purge_older_than(0).await.unwrap();
        assert_eq!(dropped, 1);
        assert!(h.get(id).await.unwrap().is_none());
        assert_eq!(h.items_for(id).await.unwrap().len(), 0);
    }

    #[tokio::test]
    async fn search_limit_is_capped() {
        let h = fresh().await;
        // From 1: a start of 0 means "not given" and takes the clock.
        for i in 1..=10 {
            let mut j = dummy_job();
            j.started_at_ms = i;
            h.record_start(&j).await.unwrap();
        }
        let rows = h
            .search(HistoryFilter {
                limit: Some(3),
                ..HistoryFilter::default()
            })
            .await
            .unwrap();
        assert_eq!(rows.len(), 3);
        // Newest-first ordering — started_at_ms = 10 first.
        assert_eq!(rows[0].started_at_ms, 10);
    }

    // ---------- many-file jobs: the writes must keep up ----------

    /// S-69 (Gemini, 2026-12-01): a retry's successes were never written
    /// back, so the job kept listing them as failed.
    #[tokio::test]
    async fn a_retried_item_is_marked_ok_and_the_counts_move() {
        let h = fresh().await;
        let id = h.record_start(&dummy_job()).await.unwrap();
        let failed = |i: u64| ItemRow {
            status: "failed".into(),
            size: 0,
            error_code: Some("permission-denied".into()),
            error_msg: Some("denied".into()),
            ..item(id, i)
        };
        h.record_items(vec![item(id, 1), failed(2), failed(3)])
            .await
            .unwrap();
        h.record_finish(id, "partial", 4096, 1, 2).await.unwrap();

        let two = item(id, 2);
        let changed = h
            .mark_retried_ok(id, vec![(two.src.clone(), two.dst.clone(), 777)])
            .await
            .unwrap();
        assert_eq!(changed, 1);
        let rows = h.items_for(id).await.unwrap();
        let row = rows.iter().find(|r| r.src == two.src).unwrap();
        assert_eq!((row.status.as_str(), row.size), ("ok", 777));
        assert!(row.error_code.is_none() && row.error_msg.is_none());
        let job = h.get(id).await.unwrap().unwrap();
        assert_eq!((job.files_ok, job.files_failed), (2, 1));

        // A path that was not failed changes nothing.
        let one = item(id, 1);
        assert_eq!(
            h.mark_retried_ok(id, vec![(one.src.clone(), one.dst.clone(), 1)])
                .await
                .unwrap(),
            0
        );
        let job = h.get(id).await.unwrap().unwrap();
        assert_eq!((job.files_ok, job.files_failed), (2, 1));
    }

    fn item(job: JobRowId, i: u64) -> ItemRow {
        ItemRow {
            job_row_id: job.0,
            src: PathBuf::from(format!("/src/dir/file-{i:05}.bin")),
            dst: PathBuf::from(format!("/dst/dir/file-{i:05}.bin")),
            size: 4096,
            status: "ok".into(),
            hash_hex: None,
            error_code: None,
            error_msg: None,
            timestamp_ms: i as i64,
        }
    }

    async fn on_disk() -> (tempfile::TempDir, History) {
        let dir = tempfile::tempdir().expect("tempdir");
        let h = History::open_at(dir.path().join("history.db"))
            .await
            .expect("open on disk");
        (dir, h)
    }

    fn pragma_text(h: &History, name: &str) -> String {
        let conn = h.inner.conn.lock().expect("history conn poisoned");
        conn.pragma_query_value(None, name, |row| row.get::<_, String>(0))
            .expect("pragma")
    }

    fn pragma_number(h: &History, name: &str) -> i64 {
        let conn = h.inner.conn.lock().expect("history conn poisoned");
        conn.pragma_query_value(None, name, |row| row.get::<_, i64>(0))
            .expect("pragma")
    }

    /// The app records one row per copied file **while the copy runs**,
    /// and the engine waits on that write (the runner's event channel is
    /// bounded). With SQLite's defaults every row is its own transaction
    /// flushed to the medium, so a folder of small files copied no faster
    /// than the history could flush: a few hundred files a second on an
    /// NVMe drive, far fewer on a spinning one, whatever the engine's own
    /// benchmark said. A write-ahead log that is synced at its
    /// checkpoints, not at every row, keeps the database whole after a
    /// power cut and costs only the last moments of a log nobody needs
    /// to the row.
    #[tokio::test]
    async fn an_on_disk_history_does_not_flush_every_row_to_the_medium() {
        let (_dir, h) = on_disk().await;
        assert_eq!(pragma_text(&h, "journal_mode"), "wal");
        // 1 = NORMAL: the log is synced at checkpoints, never per row.
        assert_eq!(pragma_number(&h, "synchronous"), 1);
        // The other per-connection rule must survive the change.
        assert_eq!(pragma_number(&h, "foreign_keys"), 1);
    }

    /// The floor the fix has to hold, measured the way the runner writes:
    /// one row per file, each awaited. 1 000 rows a second is a tenth of
    /// what the write-ahead log manages on a slow disk and three or more
    /// times what the old flush-per-row did on a fast one.
    #[tokio::test(flavor = "multi_thread")]
    async fn an_on_disk_history_keeps_up_with_a_many_file_copy() {
        let (_dir, h) = on_disk().await;
        let job = h.record_start(&dummy_job()).await.unwrap();
        const FILES: u64 = 2_000;
        let started = std::time::Instant::now();
        for i in 0..FILES {
            h.record_item(&item(job, i)).await.unwrap();
        }
        let took = started.elapsed();
        assert_eq!(h.items_for(job).await.unwrap().len() as u64, FILES);
        eprintln!("history: {FILES} rows, one at a time, in {took:?}");
        assert!(
            took < std::time::Duration::from_secs(2),
            "recording {FILES} rows one at a time took {took:?}: the history \
             is holding a many-file copy back"
        );
    }

    /// The runner gathers the rows of the files that finished in the
    /// last moment and writes them together, so the copy waits on one
    /// write, not on one per file.
    #[tokio::test]
    async fn a_batch_of_items_lands_whole_and_in_order() {
        let (_dir, h) = on_disk().await;
        let job = h.record_start(&dummy_job()).await.unwrap();
        let rows: Vec<ItemRow> = (0..500).map(|i| item(job, i)).collect();
        h.record_items(rows.clone()).await.unwrap();
        let got = h.items_for(job).await.unwrap();
        assert_eq!(got.len(), 500);
        assert_eq!(got[0].src, rows[0].src);
        assert_eq!(got[499].src, rows[499].src);
        assert_eq!(got[499].size, 4096);
    }

    /// One transaction: a row the database refuses takes the whole
    /// batch with it, so a history never holds half a batch.
    #[tokio::test]
    async fn a_batch_with_a_refused_row_writes_none_of_it() {
        let h = fresh().await;
        let job = h.record_start(&dummy_job()).await.unwrap();
        let mut rows: Vec<ItemRow> = (0..3).map(|i| item(job, i)).collect();
        // No such job: the foreign key refuses the row.
        rows[1].job_row_id = job.0 + 999;
        assert!(h.record_items(rows).await.is_err());
        assert_eq!(h.items_for(job).await.unwrap().len(), 0);
    }

    #[tokio::test]
    async fn an_empty_batch_is_nothing_to_write() {
        let h = fresh().await;
        h.record_items(Vec::new()).await.unwrap();
    }

    // ---------- Phase 10 aggregates ----------

    #[tokio::test]
    async fn totals_sums_bytes_files_jobs_errors_duration() {
        let h = fresh().await;
        // Three copy jobs: two succeed (1000 + 2000 bytes, 2 + 3
        // files, each 50 ms duration), one fails (no bytes / files,
        // but the duration_ms still includes the 25-ms window).
        for (bytes, files, status, dur) in [
            (1_000u64, 2u64, "succeeded", 50i64),
            (2_000u64, 3u64, "succeeded", 50i64),
            (0u64, 0u64, "failed", 25i64),
        ] {
            let mut j = dummy_job();
            j.started_at_ms = 10_000;
            j.finished_at_ms = Some(10_000 + dur);
            j.status = status.into();
            j.total_bytes = bytes;
            j.files_ok = files;
            let id = h.record_start(&j).await.unwrap();
            h.record_finish(id, status, bytes, files, 0).await.unwrap();
        }
        let t = h.totals(None).await.unwrap();
        // record_finish stamps `finished_at_ms = now()`, so the
        // duration calc in SQL is "now - 10_000" per job — at least
        // a few milliseconds. The test just asserts monotone > 0.
        assert_eq!(t.jobs, 3);
        assert_eq!(t.bytes, 3_000);
        assert_eq!(t.files, 5);
        assert_eq!(t.errors, 1);
        assert!(t.duration_ms > 0);

        let copy = t.by_kind.get("copy").expect("by_kind must include `copy`");
        assert_eq!(copy.jobs, 3);
        assert_eq!(copy.bytes, 3_000);
        assert_eq!(copy.files, 5);
    }

    #[tokio::test]
    async fn totals_by_kind_splits_copy_and_move() {
        let h = fresh().await;

        let mut copy = dummy_job();
        copy.started_at_ms = 10_000;
        copy.total_bytes = 500;
        copy.files_ok = 1;
        let id = h.record_start(&copy).await.unwrap();
        h.record_finish(id, "succeeded", 500, 1, 0).await.unwrap();

        let mut mv = dummy_job();
        mv.kind = "move".into();
        mv.started_at_ms = 20_000;
        mv.total_bytes = 2_000;
        mv.files_ok = 4;
        let id = h.record_start(&mv).await.unwrap();
        h.record_finish(id, "succeeded", 2_000, 4, 0).await.unwrap();

        let t = h.totals(None).await.unwrap();
        let c = t.by_kind.get("copy").unwrap();
        assert_eq!(c.bytes, 500);
        assert_eq!(c.files, 1);
        let m = t.by_kind.get("move").unwrap();
        assert_eq!(m.bytes, 2_000);
        assert_eq!(m.files, 4);
    }

    #[tokio::test]
    async fn totals_since_filter_excludes_older_rows() {
        let h = fresh().await;
        for ts in [1_000i64, 5_000, 9_000] {
            let mut j = dummy_job();
            j.started_at_ms = ts;
            j.total_bytes = 100;
            j.files_ok = 1;
            let id = h.record_start(&j).await.unwrap();
            h.record_finish(id, "succeeded", 100, 1, 0).await.unwrap();
        }
        let recent = h.totals(Some(5_000)).await.unwrap();
        assert_eq!(recent.jobs, 2);
        assert_eq!(recent.bytes, 200);
    }

    #[tokio::test]
    async fn daily_totals_buckets_by_utc_day() {
        let h = fresh().await;
        const DAY: i64 = 86_400_000;
        // Three jobs on the same UTC day, two on the next, one on
        // the day after that. SQL floors to day_ms via integer
        // division; we mirror that here when picking timestamps.
        for ts in [
            10 * DAY + 1_000,
            10 * DAY + 50_000,
            10 * DAY + 3_600_000,
            11 * DAY + 10_000,
            11 * DAY + 20_000,
            12 * DAY + 100,
        ] {
            let mut j = dummy_job();
            j.started_at_ms = ts;
            j.total_bytes = 100;
            j.files_ok = 1;
            let id = h.record_start(&j).await.unwrap();
            h.record_finish(id, "succeeded", 100, 1, 0).await.unwrap();
        }
        let buckets = h.daily_totals(0).await.unwrap();
        assert_eq!(buckets.len(), 3);
        assert_eq!(buckets[0].date_ms, 10 * DAY);
        assert_eq!(buckets[0].jobs, 3);
        assert_eq!(buckets[0].bytes, 300);
        assert_eq!(buckets[1].date_ms, 11 * DAY);
        assert_eq!(buckets[1].jobs, 2);
        assert_eq!(buckets[2].date_ms, 12 * DAY);
        assert_eq!(buckets[2].jobs, 1);
    }

    #[tokio::test]
    async fn clear_all_wipes_jobs_and_items() {
        let h = fresh().await;
        let id = h.record_start(&dummy_job()).await.unwrap();
        h.record_item(&ItemRow {
            job_row_id: id.as_i64(),
            src: "/s".into(),
            dst: "/d".into(),
            size: 1,
            status: "ok".into(),
            hash_hex: None,
            error_code: None,
            error_msg: None,
            timestamp_ms: 0,
        })
        .await
        .unwrap();
        assert_eq!(h.totals(None).await.unwrap().jobs, 1);

        let dropped = h.clear_all().await.unwrap();
        assert_eq!(dropped, 1);
        assert_eq!(h.totals(None).await.unwrap().jobs, 0);
        assert_eq!(h.items_for(id).await.unwrap().len(), 0);
    }
}
