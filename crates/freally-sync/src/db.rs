//! redb-backed per-pair state store.
//!
//! The sync engine's correctness depends on a durable baseline — the
//! "last-seen-synced" vector clock + content digest for every
//! relpath. We keep that in a single redb file per pair at
//! `<left>/.freally-sync.db` by default. Each pair is independent,
//! which makes parallel syncs of unrelated pairs trivially safe (no
//! cross-pair locks) and keeps a deleted pair's state cleanly
//! removable by a single `rm` of the file.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use redb::{Database, Durability, ReadableTable, TableDefinition, WriteTransaction};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::clock::{DeviceId, VersionVector};
use crate::error::{Result, SyncError};
use crate::types::Direction;

const DEVICE: TableDefinition<&str, &[u8]> = TableDefinition::new("device");
const FILES: TableDefinition<&str, &str> = TableDefinition::new("files");
const HISTORY: TableDefinition<(u64, u64), &str> = TableDefinition::new("history");

const DEVICE_SELF_KEY: &str = "self";

/// A row's commit waits for the disk once in this many. A pass writes two
/// rows per file, and each wait costs a millisecond or more on Windows; a
/// crash loses at most the rows since the last wait, and the next pass
/// rebuilds those from the two sides, which then agree.
const DURABLE_EVERY: usize = 256;

/// Default DB path for a left-root: `<left>/.freally-sync.db`. The
/// engine also accepts an override path via
/// [`crate::SyncPair::with_db_path`] for tests and network-storage
/// deployments that want the DB out-of-tree.
pub fn default_pair_db_path(left_root: &Path) -> PathBuf {
    left_root.join(".freally-sync.db")
}

/// Baseline row: the last-seen-synced state of one relpath.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileRecord {
    pub vv: VersionVector,
    pub mtime_ms: i64,
    pub size: u64,
    pub blake3: [u8; 32],
}

/// What happened during a sync round, per-relpath.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HistoryKind {
    Propagated,
    Deleted,
    Conflict,
    Corrupt,
    Noop,
}

/// One row in the `history` audit log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub timestamp_ms: u64,
    pub seq: u64,
    pub relpath: String,
    pub kind: HistoryKind,
    pub direction: Option<Direction>,
    /// Vector clock before the sync round's decision.
    pub vv_before: Option<VersionVector>,
    /// Vector clock after the sync round's decision.
    pub vv_after: Option<VersionVector>,
}

/// Per-pair state store.
///
/// Cheap to clone — the inner redb `Database` is wrapped in `Arc`.
/// Concurrent reads + a single writer is the supported access
/// pattern; sync is serial by construction, so we never hit the
/// single-writer limit outside user error.
#[derive(Debug, Clone)]
pub struct SyncDb {
    inner: Arc<Database>,
    device_id: DeviceId,
    path: PathBuf,
    /// Row commits since the last one that waited for the disk.
    unsynced: Arc<AtomicUsize>,
    /// Commits that waited for the disk, for the tests.
    durable_commits: Arc<AtomicUsize>,
}

impl SyncDb {
    /// Open (or create) the DB at `path`. Creates the parent
    /// directory on demand. A freshly-created DB auto-generates a
    /// v4 device id + persists it.
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(|e| SyncError::Io {
                path: parent.to_path_buf(),
                source: e,
            })?;
        }
        let db = Database::create(path).map_err(|e| SyncError::Database(e.to_string()))?;

        // Eagerly create tables so first-run reads don't trip on
        // a missing-table error.
        {
            let txn = db.begin_write()?;
            let _ = txn.open_table(DEVICE)?;
            let _ = txn.open_table(FILES)?;
            let _ = txn.open_table(HISTORY)?;
            txn.commit()?;
        }

        // Load or generate device id. redb's `get()` return type
        // borrows the table, so we read + drop the guard before the
        // later `insert()` call.
        let device_id = {
            let txn = db.begin_write()?;
            let existing: Option<Uuid> = {
                let t = txn.open_table(DEVICE)?;
                if let Some(v) = t.get(DEVICE_SELF_KEY)? {
                    let bytes = v.value();
                    if bytes.len() == 16 {
                        let mut arr = [0u8; 16];
                        arr.copy_from_slice(bytes);
                        Some(Uuid::from_bytes(arr))
                    } else {
                        None
                    }
                } else {
                    None
                }
            };
            let id = if let Some(id) = existing {
                id
            } else {
                let id = Uuid::new_v4();
                let bytes = id.as_bytes().as_slice();
                let mut t = txn.open_table(DEVICE)?;
                t.insert(DEVICE_SELF_KEY, bytes)?;
                id
            };
            txn.commit()?;
            id
        };

        Ok(Self {
            inner: Arc::new(db),
            device_id,
            path: path.to_path_buf(),
            unsynced: Arc::new(AtomicUsize::new(0)),
            durable_commits: Arc::new(AtomicUsize::new(0)),
        })
    }

    /// This device's persisted UUID.
    pub fn device_id(&self) -> DeviceId {
        self.device_id
    }

    /// On-disk path the DB lives at.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Commit one row's write: without waiting for the disk, except
    /// every [`DURABLE_EVERY`]th, which makes every earlier one durable.
    fn commit(&self, mut txn: WriteTransaction) -> Result<()> {
        let waits = self.unsynced.fetch_add(1, Ordering::AcqRel) + 1 >= DURABLE_EVERY;
        if waits {
            self.unsynced.store(0, Ordering::Release);
        } else {
            txn.set_durability(Durability::None);
        }
        txn.commit()?;
        if waits {
            self.durable_commits.fetch_add(1, Ordering::Relaxed);
        }
        Ok(())
    }

    /// Make every row written so far durable (one commit that waits for
    /// the disk). Done when the last handle on the store closes.
    pub fn persist(&self) -> Result<()> {
        if self.unsynced.swap(0, Ordering::AcqRel) == 0 {
            return Ok(());
        }
        self.inner.begin_write()?.commit()?;
        self.durable_commits.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }

    /// How many commits have waited for the disk.
    #[cfg(test)]
    pub(crate) fn durable_commits(&self) -> usize {
        self.durable_commits.load(Ordering::Relaxed)
    }

    /// Lookup the last-seen baseline for one relpath.
    pub fn get_file(&self, relpath: &str) -> Result<Option<FileRecord>> {
        let txn = self.inner.begin_read()?;
        let t = txn.open_table(FILES)?;
        let Some(v) = t.get(relpath)? else {
            return Ok(None);
        };
        let rec: FileRecord = serde_json::from_str(v.value())?;
        Ok(Some(rec))
    }

    /// Upsert a baseline row.
    pub fn put_file(&self, relpath: &str, record: &FileRecord) -> Result<()> {
        let json = serde_json::to_string(record)?;
        let txn = self.inner.begin_write()?;
        {
            let mut t = txn.open_table(FILES)?;
            t.insert(relpath, json.as_str())?;
        }
        self.commit(txn)
    }

    /// Remove a baseline row (used after a `Delete` action is
    /// applied on both sides).
    pub fn delete_file(&self, relpath: &str) -> Result<()> {
        let txn = self.inner.begin_write()?;
        {
            let mut t = txn.open_table(FILES)?;
            t.remove(relpath)?;
        }
        self.commit(txn)
    }

    /// Enumerate every baseline row. Used by the engine's decision
    /// pass to spot files present in the baseline but absent from
    /// both sides (nothing to do, but we still advance history).
    pub fn all_files(&self) -> Result<Vec<(String, FileRecord)>> {
        let txn = self.inner.begin_read()?;
        let t = txn.open_table(FILES)?;
        let mut out = Vec::new();
        for entry in t.iter()? {
            let (k, v) = entry?;
            let key = k.value().to_string();
            let rec: FileRecord = serde_json::from_str(v.value())?;
            out.push((key, rec));
        }
        Ok(out)
    }

    /// Append one history row, keyed `(timestamp_ms, seq)`.
    ///
    /// **These keys are not unique across runs.** `seq` is a counter
    /// the engine restarts at 0 for every sync pass, so two passes
    /// inside the same millisecond collide and the later row silently
    /// replaces the earlier one. This used to claim uniqueness "by
    /// construction" and cite it as the reason no counter table is
    /// needed. In practice the collision window is narrow — a pass has
    /// to finish and another begin within one millisecond — so this is
    /// documented rather than restructured; a monotonic counter here
    /// would need a migration of every existing history table.
    pub fn append_history(&self, entry: &HistoryEntry) -> Result<()> {
        let json = serde_json::to_string(entry)?;
        let txn = self.inner.begin_write()?;
        {
            let mut t = txn.open_table(HISTORY)?;
            t.insert((entry.timestamp_ms, entry.seq), json.as_str())?;
        }
        self.commit(txn)
    }

    /// Read the most recent `limit` history rows, newest first. The keys
    /// sort as (timestamp, seq), newest last, so it reads from the end and
    /// stops at `limit`: it parsed and sorted the whole table, which only
    /// grows (Gemini's review, O-18).
    pub fn recent_history(&self, limit: usize) -> Result<Vec<HistoryEntry>> {
        let txn = self.inner.begin_read()?;
        let t = txn.open_table(HISTORY)?;
        let mut out: Vec<HistoryEntry> = Vec::with_capacity(limit.min(1024));
        for entry in t.iter()?.rev().take(limit) {
            let (_, v) = entry?;
            out.push(serde_json::from_str(v.value())?);
        }
        Ok(out)
    }
}

impl Drop for SyncDb {
    fn drop(&mut self) {
        // The last handle on the store: every row it wrote is made durable.
        // A failure here loses only rows the next pass rebuilds.
        if Arc::strong_count(&self.inner) == 1 {
            let _ = self.persist();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::VersionVector;
    use tempfile::tempdir;

    fn sample_record() -> FileRecord {
        let mut vv = VersionVector::new();
        vv.0.insert(Uuid::nil(), 3);
        FileRecord {
            vv,
            mtime_ms: 1_700_000_000_000,
            size: 4096,
            blake3: [0xABu8; 32],
        }
    }

    /// A pass writes two rows per file it copies. Each commit that waits
    /// for the disk costs milliseconds on Windows: 4 500 files took two
    /// minutes and looked stuck to the owner (2026-11-18, the app leg's
    /// `@sync.pause`). Only now and then does a row wait for the disk.
    #[test]
    fn rows_written_one_by_one_wait_for_the_disk_only_now_and_then() {
        let d = tempdir().unwrap();
        let db = SyncDb::open(&d.path().join("s.db")).unwrap();
        for i in 0..1_000 {
            db.put_file(&format!("f{i}.txt"), &sample_record()).unwrap();
        }
        assert!(
            db.durable_commits() <= 1_000 / 256 + 1,
            "{} commits waited for the disk",
            db.durable_commits()
        );
    }

    /// Rows that did not wait for the disk are still kept once the store
    /// closes.
    #[test]
    fn rows_written_without_waiting_are_kept_when_the_store_closes() {
        let d = tempdir().unwrap();
        let path = d.path().join("s.db");
        {
            let db = SyncDb::open(&path).unwrap();
            for i in 0..300 {
                db.put_file(&format!("f{i}.txt"), &sample_record()).unwrap();
            }
        }
        let db = SyncDb::open(&path).unwrap();
        assert_eq!(db.all_files().unwrap().len(), 300);
    }

    #[test]
    fn open_creates_file_and_tables() {
        let d = tempdir().unwrap();
        let path = d.path().join("s.db");
        let db = SyncDb::open(&path).unwrap();
        assert!(path.exists());
        assert_eq!(db.all_files().unwrap().len(), 0);
    }

    #[test]
    fn device_id_is_persistent_across_reopen() {
        let d = tempdir().unwrap();
        let path = d.path().join("s.db");
        let id = {
            let db = SyncDb::open(&path).unwrap();
            db.device_id()
        };
        let id2 = {
            let db = SyncDb::open(&path).unwrap();
            db.device_id()
        };
        assert_eq!(id, id2);
    }

    #[test]
    fn put_then_get_roundtrips() {
        let d = tempdir().unwrap();
        let path = d.path().join("s.db");
        let db = SyncDb::open(&path).unwrap();
        let rec = sample_record();
        db.put_file("foo/bar.txt", &rec).unwrap();
        let got = db.get_file("foo/bar.txt").unwrap().unwrap();
        assert_eq!(got, rec);
    }

    #[test]
    fn delete_removes_row() {
        let d = tempdir().unwrap();
        let path = d.path().join("s.db");
        let db = SyncDb::open(&path).unwrap();
        db.put_file("a", &sample_record()).unwrap();
        db.delete_file("a").unwrap();
        assert!(db.get_file("a").unwrap().is_none());
    }

    #[test]
    fn history_records_sort_newest_first() {
        let d = tempdir().unwrap();
        let path = d.path().join("s.db");
        let db = SyncDb::open(&path).unwrap();
        for (ts, seq, label) in [(100, 1, "a"), (200, 2, "b"), (300, 3, "c")] {
            db.append_history(&HistoryEntry {
                timestamp_ms: ts,
                seq,
                relpath: label.to_string(),
                kind: HistoryKind::Noop,
                direction: None,
                vv_before: None,
                vv_after: None,
            })
            .unwrap();
        }
        let recent = db.recent_history(2).unwrap();
        assert_eq!(recent.len(), 2);
        assert_eq!(recent[0].relpath, "c");
        assert_eq!(recent[1].relpath, "b");
    }

    /// O-18 (Gemini, 2026-12-01): recent_history parsed and sorted the
    /// whole history table, which only grows, to return its last few rows.
    /// Its keys sort as (timestamp, seq), the order it wanted: it reads
    /// from the end and stops at `limit`.
    #[test]
    fn recent_history_reads_only_what_it_returns() {
        let src = include_str!("db.rs");
        let start = src.find("pub fn recent_history(").unwrap();
        let body = &src[start..start + src[start..].find("\n    }\n").unwrap()];
        assert!(body.contains(".rev()") && body.contains(".take(limit)"));
        assert!(!body.contains("sort_by"));

        // Within one millisecond, the later seq is the newer.
        let d = tempdir().unwrap();
        let db = SyncDb::open(&d.path().join("s.db")).unwrap();
        for (ts, seq, label) in [(100, 1, "a"), (100, 2, "b"), (90, 7, "c")] {
            db.append_history(&HistoryEntry {
                timestamp_ms: ts,
                seq,
                relpath: label.to_string(),
                kind: HistoryKind::Noop,
                direction: None,
                vv_before: None,
                vv_after: None,
            })
            .unwrap();
        }
        let order: Vec<String> = db
            .recent_history(10)
            .unwrap()
            .into_iter()
            .map(|h| h.relpath)
            .collect();
        assert_eq!(order, ["b", "a", "c"]);
    }

    #[test]
    fn all_files_iterates_every_row() {
        let d = tempdir().unwrap();
        let path = d.path().join("s.db");
        let db = SyncDb::open(&path).unwrap();
        let rec = sample_record();
        for name in ["alpha", "beta", "gamma"] {
            db.put_file(name, &rec).unwrap();
        }
        let all = db.all_files().unwrap();
        assert_eq!(all.len(), 3);
        let mut keys: Vec<_> = all.into_iter().map(|(k, _)| k).collect();
        keys.sort();
        assert_eq!(keys, vec!["alpha", "beta", "gamma"]);
    }

    #[test]
    fn device_id_is_unique_per_db() {
        let d1 = tempdir().unwrap();
        let d2 = tempdir().unwrap();
        let db1 = SyncDb::open(&d1.path().join("s.db")).unwrap();
        let db2 = SyncDb::open(&d2.path().join("s.db")).unwrap();
        assert_ne!(db1.device_id(), db2.device_id());
    }
}
