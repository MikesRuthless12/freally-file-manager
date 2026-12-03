//! `Journal` — open the redb file, allocate row ids, write
//! checkpoints, surface unfinished jobs at boot, decide a resume
//! plan when the engine sees a partial destination.
//!
//! Every public method that mutates state opens its own
//! `WriteTransaction` and commits before returning. redb gives us
//! ACID + fsync per commit; the engine's 50 ms checkpoint cadence
//! becomes one fsync per 50 ms in the worst case, which the journal
//! deliberately accepts as the cost of "no work lost on power-cut".

use std::path::{Path, PathBuf};
use std::sync::Arc;

use directories::ProjectDirs;
use redb::{Database, ReadableTable};

use crate::error::{JournalError, Result};
use crate::schema::{
    FILES, JOBS, JOURNAL_SCHEMA_VERSION, SEQ, SEQ_KEY_NEXT_ROW_ID, SEQ_KEY_SCHEMA_VERSION,
};
use crate::types::{
    CheckpointId, FileCheckpoint, FileStatus, JobRecord, JobRowId, JobStatus, ResumePlan,
    UnfinishedJob, now_ms,
};

/// Default path: `<data-dir>/freally-journal.redb`. Sits next to
/// `history.db` so a backup script that already grabs the data dir
/// gets resume info for free.
pub fn default_journal_path() -> Result<PathBuf> {
    let dirs = ProjectDirs::from("com", "Freally", "freally-file-manager")
        .ok_or(JournalError::NoDataDir)?;
    let dir = dirs.data_dir().to_path_buf();
    Ok(dir.join("freally-journal.redb"))
}

/// Resume journal handle.
///
/// Cheap to clone — the inner redb `Database` is wrapped in an
/// `Arc` so multiple runner tasks share one open file. redb is
/// internally synchronised, so concurrent reads + a single writer
/// is the supported access pattern.
#[derive(Debug, Clone)]
pub struct Journal {
    inner: Arc<Database>,
}

impl Journal {
    /// Open (or create) the journal at `path`. Creates the parent
    /// directory if missing — same opt-in convenience as
    /// `History::open_default`.
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(|e| JournalError::Io {
                path: parent.to_path_buf(),
                source: e,
            })?;
        }
        let db = Database::create(path)?;
        // Eagerly create the three tables so a fresh journal isn't
        // missing them on first read. `create_table` inside a write
        // txn is a no-op on existing tables. Then read/initialise
        // the schema-version row so a future-version file is
        // refused before the runner reads any payload.
        let txn = db.begin_write()?;
        let _ = txn.open_table(JOBS)?;
        let _ = txn.open_table(FILES)?;
        {
            let mut t = txn.open_table(SEQ)?;
            let existing = t.get(SEQ_KEY_SCHEMA_VERSION)?.map(|v| v.value());
            match existing {
                None => {
                    t.insert(SEQ_KEY_SCHEMA_VERSION, JOURNAL_SCHEMA_VERSION)?;
                }
                Some(v) if v > JOURNAL_SCHEMA_VERSION => {
                    return Err(JournalError::Schema(format!(
                        "journal at {} was written by a newer build (schema v{v}); refusing to load — upgrade the app",
                        path.display()
                    )));
                }
                Some(_) => {}
            }
        }
        txn.commit()?;
        Ok(Self {
            inner: Arc::new(db),
        })
    }

    /// Open the journal at [`default_journal_path`].
    pub fn open_default() -> Result<Self> {
        Self::open(&default_journal_path()?)
    }

    /// Allocate a fresh `JobRowId` and persist `record` against it.
    /// `record.status` is forced to `Running` regardless of what the
    /// caller passes — a freshly-begun job is always running by
    /// construction.
    pub fn begin_job(&self, mut record: JobRecord) -> Result<JobRowId> {
        record.status = JobStatus::Running;
        let json = serde_json::to_string(&record)?;
        // The row id and the job in one transaction: they were two, two
        // fsyncs for one job (Gemini's review, O-16).
        let txn = self.inner.begin_write()?;
        let id;
        {
            let mut seq = txn.open_table(SEQ)?;
            id = seq.get(SEQ_KEY_NEXT_ROW_ID)?.map_or(1, |v| v.value());
            seq.insert(SEQ_KEY_NEXT_ROW_ID, id + 1)?;
            let mut t = txn.open_table(JOBS)?;
            t.insert(id, json.as_str())?;
        }
        txn.commit()?;
        Ok(JobRowId(id))
    }

    /// Persist a per-file checkpoint. Returns the monotonic
    /// [`CheckpointId`] — callers can correlate UI progress events
    /// with on-disk durability ("checkpoint #423 landed at 50%").
    ///
    /// `dst_path` is required so resume can probe the right partial
    /// destination even when the original walk hasn't been replayed
    /// yet at boot.
    pub fn checkpoint(
        &self,
        job: JobRowId,
        file_idx: u64,
        dst_path: &Path,
        bytes_done: u64,
        expected_total: u64,
        hash_so_far: [u8; 32],
    ) -> Result<CheckpointId> {
        let txn = self.inner.begin_write()?;
        let id = {
            let mut t = txn.open_table(FILES)?;
            put_checkpoint(
                &mut t,
                job,
                file_idx,
                dst_path,
                bytes_done,
                expected_total,
                hash_so_far,
            )?
        };
        txn.commit()?;
        Ok(id)
    }

    /// Persist several files' checkpoints in one transaction, each as
    /// [`Self::checkpoint`] would: the sink's flush committed one per file,
    /// an fsync each (Gemini's review, O-16). Each entry is
    /// `(file_idx, dst_path, bytes_done, expected_total, hash_so_far)`.
    pub fn checkpoint_many(
        &self,
        job: JobRowId,
        checkpoints: &[(u64, &Path, u64, u64, [u8; 32])],
    ) -> Result<()> {
        if checkpoints.is_empty() {
            return Ok(());
        }
        let txn = self.inner.begin_write()?;
        {
            let mut t = txn.open_table(FILES)?;
            for &(file_idx, dst_path, bytes_done, expected_total, hash_so_far) in checkpoints {
                put_checkpoint(
                    &mut t,
                    job,
                    file_idx,
                    dst_path,
                    bytes_done,
                    expected_total,
                    hash_so_far,
                )?;
            }
        }
        txn.commit()?;
        Ok(())
    }

    /// Mark a file as finished and capture its `final_hash`. The
    /// per-job `bytes_done` / `files_done` counters update
    /// atomically in the same transaction.
    ///
    /// Gemini's review, B-9: checkpoints never add to the job's bytes, so
    /// the whole file is counted here, and only the first time (the
    /// engine finishes a file again when a resume finds it complete). A
    /// file finished before its first checkpoint was due has no row yet;
    /// one is made from `dst_path` and `expected_total`.
    pub fn finish_file(
        &self,
        job: JobRowId,
        file_idx: u64,
        dst_path: &Path,
        expected_total: u64,
        final_hash: [u8; 32],
    ) -> Result<()> {
        let key = (job.0, file_idx);
        let txn = self.inner.begin_write()?;
        {
            let mut files_t = txn.open_table(FILES)?;
            let prev: Option<FileCheckpoint> = match files_t.get(key)? {
                Some(v) => Some(serde_json::from_str(v.value())?),
                None => None,
            };
            let mut cp = match prev {
                Some(cp) => cp,
                None => FileCheckpoint {
                    file_idx,
                    bytes_done: 0,
                    expected_total,
                    hash_so_far: final_hash,
                    final_hash: None,
                    status: FileStatus::InFlight,
                    last_checkpoint: 0,
                    last_checkpoint_at_ms: 0,
                    dst_path: dst_path.to_path_buf(),
                },
            };
            let first_finish = cp.status != FileStatus::Finished;
            cp.bytes_done = cp.expected_total.max(cp.bytes_done);
            cp.final_hash = Some(final_hash);
            cp.status = FileStatus::Finished;
            cp.last_checkpoint += 1;
            cp.last_checkpoint_at_ms = now_ms();
            let json = serde_json::to_string(&cp)?;
            files_t.insert(key, json.as_str())?;

            // Update job-level totals so `unfinished()` carries the
            // running progress without a per-file scan.
            if first_finish {
                let mut jobs_t = txn.open_table(JOBS)?;
                let prev_job = jobs_t.get(job.0)?.ok_or(JournalError::NotFound(job.0))?;
                let mut rec: JobRecord = serde_json::from_str(prev_job.value())?;
                drop(prev_job);
                rec.files_done = rec.files_done.saturating_add(1);
                rec.bytes_done = rec.bytes_done.saturating_add(cp.bytes_done);
                let json = serde_json::to_string(&rec)?;
                jobs_t.insert(job.0, json.as_str())?;
            }
        }
        txn.commit()?;
        Ok(())
    }

    /// Mark a job as terminal — success / failure / cancellation.
    /// Terminal jobs no longer surface in [`Self::unfinished`].
    /// File checkpoints stay in the table so the UI can still render
    /// a "what got copied" detail view from history.
    pub fn finish_job(&self, job: JobRowId, status: JobStatus) -> Result<()> {
        let txn = self.inner.begin_write()?;
        {
            let mut t = txn.open_table(JOBS)?;
            let prev = t.get(job.0)?.ok_or(JournalError::NotFound(job.0))?;
            let mut rec: JobRecord = serde_json::from_str(prev.value())?;
            drop(prev);
            rec.status = status;
            let json = serde_json::to_string(&rec)?;
            t.insert(job.0, json.as_str())?;
        }
        txn.commit()?;
        Ok(())
    }

    /// Return every job whose status is still
    /// [`JobStatus::Running`] or [`JobStatus::Paused`], with the
    /// latest per-file checkpoints attached.
    ///
    /// Callers populate the boot-time `ResumePromptModal` from this
    /// list. The order is by ascending `JobRowId` — i.e. the order
    /// jobs were begun.
    pub fn unfinished(&self) -> Result<Vec<UnfinishedJob>> {
        let txn = self.inner.begin_read()?;
        let jobs_t = txn.open_table(JOBS)?;
        let files_t = txn.open_table(FILES)?;

        let mut out: Vec<UnfinishedJob> = Vec::new();
        for entry in jobs_t.iter()? {
            let (k, v) = entry?;
            let row_id = JobRowId(k.value());
            let rec: JobRecord = serde_json::from_str(v.value())?;
            if !rec.status.is_unfinished() {
                continue;
            }
            // Pull every checkpoint with the matching job prefix.
            // redb sorts the composite key by tuple semantics, so a
            // half-open range scan from (job, 0) → (job+1, 0) gives
            // us exactly that job's files.
            let files: Vec<FileCheckpoint> = files_t
                .range((row_id.0, 0)..(row_id.0 + 1, 0))?
                .filter_map(|r| {
                    r.ok()
                        .and_then(|(_, v)| serde_json::from_str(v.value()).ok())
                })
                .collect();
            out.push(UnfinishedJob {
                row_id,
                record: rec,
                files,
            });
        }
        Ok(out)
    }

    /// Decide what the engine should do with the existing partial
    /// destination at `dst_path`. The engine calls this after it
    /// sees `dst.exists() && dst.metadata().len() < expected_total`.
    ///
    /// Returns:
    /// - `ResumePlan::AlreadyComplete` when the latest checkpoint's
    ///   `final_hash` is `Some` and the dst is already at the expected
    ///   size. (The caller still hashes the dst to confirm before
    ///   skipping the copy entirely.)
    /// - `ResumePlan::Resume { offset, src_hash_at_offset }` when
    ///   we have a checkpoint with `bytes_done > 0` and the dst's
    ///   length is at least `bytes_done`. The engine re-hashes the
    ///   dst's first `offset` bytes and either continues or aborts.
    /// - `ResumePlan::Restart` otherwise.
    pub fn resume_plan(&self, job: JobRowId, file_idx: u64) -> Result<ResumePlan> {
        let txn = self.inner.begin_read()?;
        let files_t = txn.open_table(FILES)?;
        let key = (job.0, file_idx);
        let Some(v) = files_t.get(key)? else {
            return Ok(ResumePlan::Restart);
        };
        let cp: FileCheckpoint = serde_json::from_str(v.value())?;
        if let Some(final_hash) = cp.final_hash {
            return Ok(ResumePlan::AlreadyComplete { final_hash });
        }
        if cp.bytes_done == 0 {
            return Ok(ResumePlan::Restart);
        }
        Ok(ResumePlan::Resume {
            offset: cp.bytes_done,
            src_hash_at_offset: cp.hash_so_far,
        })
    }

    /// Look up a job by id. Used by the runner to render the
    /// resume modal row and by the smoke test for asserts.
    pub fn job(&self, job: JobRowId) -> Result<JobRecord> {
        let txn = self.inner.begin_read()?;
        let t = txn.open_table(JOBS)?;
        let v = t.get(job.0)?.ok_or(JournalError::NotFound(job.0))?;
        Ok(serde_json::from_str(v.value())?)
    }

    /// All file checkpoints for a job, sorted by `file_idx`.
    pub fn files(&self, job: JobRowId) -> Result<Vec<FileCheckpoint>> {
        let txn = self.inner.begin_read()?;
        let files_t = txn.open_table(FILES)?;
        let mut out: Vec<FileCheckpoint> = files_t
            .range((job.0, 0)..(job.0 + 1, 0))?
            .filter_map(|r| {
                r.ok()
                    .and_then(|(_, v)| serde_json::from_str(v.value()).ok())
            })
            .collect();
        out.sort_by_key(|f| f.file_idx);
        Ok(out)
    }

    /// Delete a job + its file checkpoints. The "Discard" button on
    /// the resume modal calls this; the smoke test exercises it
    /// after a successful resume.
    pub fn delete_job(&self, job: JobRowId) -> Result<()> {
        let txn = self.inner.begin_write()?;
        {
            let mut jobs_t = txn.open_table(JOBS)?;
            jobs_t.remove(job.0)?;

            let mut files_t = txn.open_table(FILES)?;
            // Collect keys first; redb's iterator borrows the table
            // across remove calls.
            let keys: Vec<(u64, u64)> = files_t
                .range((job.0, 0)..(job.0 + 1, 0))?
                .filter_map(|r| r.ok().map(|(k, _)| k.value()))
                .collect();
            for k in keys {
                files_t.remove(k)?;
            }
        }
        txn.commit()?;
        Ok(())
    }
}

/// Write one file's checkpoint into `t`, the per-file `last_checkpoint`
/// counter one past the last. A finished file stays finished: the sink
/// commits a drained checkpoint after releasing its lock, so one can land
/// after the file's finish, and it turned the file back to "in flight": a
/// finished file resumed or recopied (Gemini's review, B-58).
fn put_checkpoint(
    t: &mut redb::Table<'_, (u64, u64), &'static str>,
    job: JobRowId,
    file_idx: u64,
    dst_path: &Path,
    bytes_done: u64,
    expected_total: u64,
    hash_so_far: [u8; 32],
) -> Result<CheckpointId> {
    let key = (job.0, file_idx);
    let prev: Option<FileCheckpoint> = match t.get(key)? {
        Some(v) => Some(serde_json::from_str(v.value())?),
        None => None,
    };
    if let Some(prev) = &prev
        && prev.status == FileStatus::Finished
    {
        return Ok(CheckpointId(prev.last_checkpoint));
    }
    let next_seq = prev.map_or(0, |prev| prev.last_checkpoint) + 1;
    let cp = FileCheckpoint {
        file_idx,
        bytes_done,
        expected_total,
        hash_so_far,
        final_hash: None,
        status: FileStatus::InFlight,
        last_checkpoint: next_seq,
        last_checkpoint_at_ms: now_ms(),
        dst_path: dst_path.to_path_buf(),
    };
    let json = serde_json::to_string(&cp)?;
    t.insert(key, json.as_str())?;
    Ok(CheckpointId(next_seq))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn fresh_journal() -> (Journal, tempfile::TempDir) {
        let d = tempdir().unwrap();
        let path = d.path().join("j.redb");
        let j = Journal::open(&path).unwrap();
        (j, d)
    }

    fn dummy_record() -> JobRecord {
        JobRecord::new("copy", "/src", Some(PathBuf::from("/dst")))
    }

    #[test]
    fn open_then_reopen_persists_jobs() {
        let d = tempdir().unwrap();
        let path = d.path().join("j.redb");
        {
            let j = Journal::open(&path).unwrap();
            let id = j.begin_job(dummy_record()).unwrap();
            assert_eq!(id.as_u64(), 1);
        }
        let j2 = Journal::open(&path).unwrap();
        let unfinished = j2.unfinished().unwrap();
        assert_eq!(unfinished.len(), 1);
        assert_eq!(unfinished[0].row_id.as_u64(), 1);
    }

    /// O-16 (Gemini, 2026-12-01): `begin_job` committed twice, the row
    /// id and then the job, two fsyncs for one job.
    #[test]
    fn begin_job_is_one_transaction() {
        let src = include_str!("journal.rs");
        let start = src.find("pub fn begin_job(").unwrap();
        let body = &src[start..start + src[start..].find("\n    }\n").unwrap()];
        assert_eq!(body.matches("begin_write()").count(), 1);
        assert_eq!(body.matches(".commit()").count(), 1);
    }

    /// O-16: several files' checkpoints land in one call, each as
    /// `checkpoint` would have written it, and a finished file stays
    /// finished.
    #[test]
    fn checkpoint_many_writes_each_file() {
        let (j, _d) = fresh_journal();
        let id = j.begin_job(dummy_record()).unwrap();
        let (a, b) = (Path::new("/dst/a"), Path::new("/dst/b"));
        j.checkpoint(id, 0, a, 5, 100, [1; 32]).unwrap();
        j.finish_file(id, 1, b, 50, [3; 32]).unwrap();
        j.checkpoint_many(id, &[(0, a, 20, 100, [4; 32]), (1, b, 10, 50, [5; 32])])
            .unwrap();
        match j.resume_plan(id, 0).unwrap() {
            ResumePlan::Resume {
                offset,
                src_hash_at_offset,
            } => {
                assert_eq!(offset, 20);
                assert_eq!(src_hash_at_offset, [4; 32]);
            }
            other => panic!("expected Resume, got {other:?}"),
        }
        assert!(matches!(
            j.resume_plan(id, 1).unwrap(),
            ResumePlan::AlreadyComplete { .. }
        ));
    }

    /// Owner, 2026-12-02: a job of several items is recorded with them, so
    /// a resume after a crash copies them, never the folder they came
    /// from. A record written before has none.
    #[test]
    fn a_job_record_keeps_its_items() {
        let rec = JobRecord::new("move", "/from", Some(PathBuf::from("/to")))
            .with_items(vec![PathBuf::from("/from/a"), PathBuf::from("/from/b")]);
        let json = serde_json::to_string(&rec).unwrap();
        let back: JobRecord = serde_json::from_str(&json).unwrap();
        assert_eq!(back.items, rec.items);
        let mut older: serde_json::Value = serde_json::from_str(&json).unwrap();
        older.as_object_mut().unwrap().remove("items");
        let older: JobRecord = serde_json::from_value(older).unwrap();
        assert!(older.items.is_empty());
        let (j, _d) = fresh_journal();
        let id = j.begin_job(rec.clone()).unwrap();
        let stored = j.unfinished().unwrap();
        assert_eq!(
            stored.iter().find(|u| u.row_id == id).unwrap().record.items,
            rec.items
        );
    }

    #[test]
    fn allocate_row_id_is_monotonic_across_open_calls() {
        let d = tempdir().unwrap();
        let path = d.path().join("j.redb");
        let id_a = {
            let j = Journal::open(&path).unwrap();
            j.begin_job(dummy_record()).unwrap()
        };
        let id_b = {
            let j = Journal::open(&path).unwrap();
            j.begin_job(dummy_record()).unwrap()
        };
        assert_eq!(id_a.as_u64(), 1);
        assert_eq!(id_b.as_u64(), 2);
    }

    #[test]
    fn checkpoint_then_resume_plan_returns_resume() {
        let (j, _d) = fresh_journal();
        let id = j.begin_job(dummy_record()).unwrap();
        let dst = std::path::Path::new("/dst/f0");
        j.checkpoint(id, 0, dst, 1024, 4096, [9u8; 32]).unwrap();
        let plan = j.resume_plan(id, 0).unwrap();
        match plan {
            ResumePlan::Resume {
                offset,
                src_hash_at_offset,
            } => {
                assert_eq!(offset, 1024);
                assert_eq!(src_hash_at_offset, [9u8; 32]);
            }
            other => panic!("expected Resume, got {other:?}"),
        }
    }

    #[test]
    fn finish_file_then_resume_plan_returns_already_complete() {
        let (j, _d) = fresh_journal();
        let id = j.begin_job(dummy_record()).unwrap();
        let dst = std::path::Path::new("/dst/f0");
        j.checkpoint(id, 0, dst, 4096, 4096, [9u8; 32]).unwrap();
        j.finish_file(id, 0, Path::new("/dst/0"), 1024, [42u8; 32])
            .unwrap();
        let plan = j.resume_plan(id, 0).unwrap();
        match plan {
            ResumePlan::AlreadyComplete { final_hash } => assert_eq!(final_hash, [42u8; 32]),
            other => panic!("expected AlreadyComplete, got {other:?}"),
        }
    }

    /// B-58 (Gemini, 2026-12-01): the sink drains its pending checkpoints
    /// under its lock but commits them after releasing it, so an in-flight
    /// checkpoint could land after the file's finish and turn it back into
    /// "in flight" (a finished file resumed or recopied).
    #[test]
    fn a_late_checkpoint_never_unfinishes_a_file() {
        let (j, _d) = fresh_journal();
        let id = j.begin_job(dummy_record()).unwrap();
        let dst = Path::new("/dst/0");
        j.finish_file(id, 0, dst, 1024, [42u8; 32]).unwrap();
        j.checkpoint(id, 0, dst, 512, 1024, [9u8; 32]).unwrap();
        match j.resume_plan(id, 0).unwrap() {
            ResumePlan::AlreadyComplete { final_hash } => assert_eq!(final_hash, [42u8; 32]),
            other => panic!("the finish was overwritten: {other:?}"),
        }
    }

    #[test]
    fn missing_checkpoint_returns_restart() {
        let (j, _d) = fresh_journal();
        let id = j.begin_job(dummy_record()).unwrap();
        assert_eq!(j.resume_plan(id, 99).unwrap(), ResumePlan::Restart);
    }

    #[test]
    fn finish_job_removes_from_unfinished() {
        let (j, _d) = fresh_journal();
        let id = j.begin_job(dummy_record()).unwrap();
        assert_eq!(j.unfinished().unwrap().len(), 1);
        j.finish_job(id, JobStatus::Succeeded).unwrap();
        assert_eq!(j.unfinished().unwrap().len(), 0);
    }

    #[test]
    fn delete_job_removes_files_too() {
        let (j, _d) = fresh_journal();
        let id = j.begin_job(dummy_record()).unwrap();
        j.checkpoint(id, 0, Path::new("/dst/0"), 1, 1, [0u8; 32])
            .unwrap();
        j.checkpoint(id, 1, Path::new("/dst/1"), 1, 1, [0u8; 32])
            .unwrap();
        assert_eq!(j.files(id).unwrap().len(), 2);
        j.delete_job(id).unwrap();
        assert_eq!(j.files(id).unwrap().len(), 0);
        assert_eq!(j.unfinished().unwrap().len(), 0);
    }

    #[test]
    fn finish_file_increments_job_totals() {
        let (j, _d) = fresh_journal();
        let id = j.begin_job(dummy_record()).unwrap();
        j.checkpoint(id, 0, Path::new("/dst/0"), 0, 1024, [0u8; 32])
            .unwrap();
        j.finish_file(id, 0, Path::new("/dst/0"), 1024, [1u8; 32])
            .unwrap();
        let rec = j.job(id).unwrap();
        assert_eq!(rec.files_done, 1);
        assert_eq!(rec.bytes_done, 1024);
    }

    /// B-9 (Gemini, 2026-12-01): checkpoints never add to the job's
    /// bytes, so a file checkpointed part-way was counted only for its
    /// last stretch.
    #[test]
    fn a_file_checkpointed_part_way_counts_whole() {
        let (j, _d) = fresh_journal();
        let id = j.begin_job(dummy_record()).unwrap();
        j.checkpoint(id, 0, Path::new("/dst/0"), 600, 1024, [0u8; 32])
            .unwrap();
        j.finish_file(id, 0, Path::new("/dst/0"), 1024, [1u8; 32])
            .unwrap();
        assert_eq!(j.job(id).unwrap().bytes_done, 1024);
    }

    /// B-9: the engine finishes a file again when a resume finds it
    /// already complete; that must not count it twice.
    #[test]
    fn finishing_a_file_twice_counts_it_once() {
        let (j, _d) = fresh_journal();
        let id = j.begin_job(dummy_record()).unwrap();
        j.checkpoint(id, 0, Path::new("/dst/0"), 0, 1024, [0u8; 32])
            .unwrap();
        j.finish_file(id, 0, Path::new("/dst/0"), 1024, [1u8; 32])
            .unwrap();
        j.finish_file(id, 0, Path::new("/dst/0"), 1024, [1u8; 32])
            .unwrap();
        let rec = j.job(id).unwrap();
        assert_eq!((rec.files_done, rec.bytes_done), (1, 1024));
    }

    /// B-9: a small file copies before the first checkpoint is due, so
    /// finishing it found no row and failed with NotFound, uncounted.
    #[test]
    fn a_file_never_checkpointed_is_still_finished() {
        let (j, _d) = fresh_journal();
        let id = j.begin_job(dummy_record()).unwrap();
        j.finish_file(id, 0, Path::new("/dst/0"), 1024, [1u8; 32])
            .unwrap();
        assert_eq!(j.job(id).unwrap().files_done, 1);
    }

    #[test]
    fn checkpoint_increments_per_file_seq() {
        let (j, _d) = fresh_journal();
        let id = j.begin_job(dummy_record()).unwrap();
        let cp1 = j
            .checkpoint(id, 0, Path::new("/dst/0"), 100, 1000, [0u8; 32])
            .unwrap();
        let cp2 = j
            .checkpoint(id, 0, Path::new("/dst/0"), 200, 1000, [0u8; 32])
            .unwrap();
        assert_eq!(cp1.0 + 1, cp2.0);
    }
}
