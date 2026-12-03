//! In-memory job queue.
//!
//! The queue is a tracked collection with pub/sub — **it does not
//! itself run jobs**. Callers (e.g. the Tauri bridge or a future
//! `Runner` service) are responsible for pulling Pending jobs,
//! invoking `copy_file` / `copy_tree` / `move_*` / verify / shred,
//! and reporting progress back through
//! `Queue::{start, set_progress, mark_completed, mark_failed}`.
//!
//! Each job has its own `CopyControl`. The queue's
//! `pause_job` / `resume_job` / `cancel_job` drive that control so the
//! UI doesn't need to track them separately; the running worker only
//! has to hold the `CopyControl` clone returned by `add`.
//!
//! Persistence is out of scope for Phase 2 and lands in Phase 10
//! (SQLite history). Queue state lives in memory for the process
//! lifetime.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use tokio::sync::broadcast;

// Phase 45.7 follow-up — lock-poisoning policy.
//
// Both `Queue::inner` and `QueueRegistry::inner` previously used
// `.expect("…poisoned")` inside every accessor. A single panic
// holding either lock would poison it, and the next IPC call would
// then panic the whole Tauri runtime — turning a transient mid-
// operation crash into a hard app kill for every subsequent user
// action.
//
// The data these mutexes guard is small, append-friendly Vecs of
// plain structs (`Entry`, `RegistryEntry`); a panic mid-mutation is
// extremely unlikely (allocator OOM aborts the process anyway in
// every realistic config) and the worst-case cost of a recovered-
// inconsistent snapshot is one stale `JobListTabs` paint that the
// next event reconciles. That trade-off is favourable: keeping the
// app responsive after an unrelated panic is more valuable than
// fail-fast on a class of incidents that should never reach
// production. So every accessor now recovers the inner data via
// `.unwrap_or_else(|p| p.into_inner())`.

use crate::control::CopyControl;
use crate::error::CopyError;

/// Opaque identifier for a queued job.
///
/// IDs are monotonically increasing within a process and never
/// reused, even after a job is removed. Serialising them is safe —
/// they're just `u64`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct JobId(u64);

impl JobId {
    /// Return the inner `u64` value (e.g. for IPC serialisation).
    pub fn as_u64(self) -> u64 {
        self.0
    }

    /// Construct a [`JobId`] from a raw `u64`. Primarily for IPC
    /// callers that round-trip a job's wire id back to a typed
    /// handle (Phase 45.7+ runner reconciliation does this when the
    /// routed `start_copy` IPC needs to look the just-added job's
    /// `CopyControl` back up from the registry queue).
    pub const fn from_u64(value: u64) -> Self {
        Self(value)
    }
}

impl std::fmt::Display for JobId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "#{}", self.0)
    }
}

/// Opaque identifier for a named [`Queue`].
///
/// A single process can host multiple queues — typically one per
/// physical destination drive — managed by a [`QueueRegistry`]. The
/// registry assigns ids sequentially starting at `1`; the well-known
/// id `0` is reserved for the default queue created by
/// [`Queue::new`] when a registry isn't in play.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct QueueId(u64);

impl QueueId {
    /// Reserved id for the default queue. Matches the value used by
    /// [`Queue::new`] so existing single-queue callers can omit the
    /// registry entirely and still report a stable id over IPC.
    pub const DEFAULT: QueueId = QueueId(0);

    /// Construct a [`QueueId`] from a raw `u64`. Primarily for IPC
    /// deserialisation; in-process code should use the id returned by
    /// [`QueueRegistry::route`] or [`Queue::id`].
    pub const fn from_u64(value: u64) -> Self {
        Self(value)
    }

    /// Return the inner `u64` (e.g. for IPC serialisation).
    pub fn as_u64(self) -> u64 {
        self.0
    }
}

impl std::fmt::Display for QueueId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Q{}", self.0)
    }
}

/// Classification of queued work. Matches the engines we'll wire up
/// in later phases (Verify = Phase 3, SecureDelete = Phase 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobKind {
    /// File / tree copy.
    Copy,
    /// File / tree move (copy + remove source).
    Move,
    /// Plain delete (single recycle-bin trip).
    Delete,
    /// Multi-pass shred via `freally-secure-delete`.
    SecureDelete,
    /// Re-hash an existing destination against a recorded sidecar.
    Verify,
}

/// Lifecycle state of a single job.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobState {
    /// Queued, not yet started.
    Pending,
    /// Engine task is currently running this job.
    Running,
    /// User requested pause; engine is parked at a buffer boundary.
    Paused,
    /// User cancelled; terminal.
    Cancelled,
    /// Completed without error; terminal.
    Succeeded,
    /// Completed with error; terminal.
    Failed,
}

impl JobState {
    /// Whether the job has ended: cancelled, succeeded or failed.
    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Cancelled | Self::Succeeded | Self::Failed)
    }
}

/// Snapshot of a job. Mutable fields (`state`, `bytes_done`,
/// `bytes_total`, `started_at`, `finished_at`) are refreshed every
/// time `Queue::snapshot` or `Queue::get` is called.
#[derive(Debug, Clone)]
pub struct Job {
    /// Process-unique identifier for this job.
    pub id: JobId,
    /// What kind of work the engine plans to do.
    pub kind: JobKind,
    /// Source root the engine reads from.
    pub src: PathBuf,
    /// Destination root the engine writes to. `None` for delete jobs.
    pub dst: Option<PathBuf>,
    /// Lifecycle state at the time the snapshot was taken.
    pub state: JobState,
    /// Bytes copied so far.
    pub bytes_done: u64,
    /// Total bytes the engine plans to copy (or 0 before walk completes).
    pub bytes_total: u64,
    /// Files completed (success + skip + error).
    pub files_done: u64,
    /// Files in the planned set.
    pub files_total: u64,
    /// Bytes verified so far, when the job verifies its copies (`None`
    /// when it does not): its progress is then the copy and the verify
    /// together (2026-11-21).
    pub bytes_verified: Option<u64>,
    /// Wall-clock instant the job entered `Running`.
    pub started_at: Option<Instant>,
    /// Wall-clock instant the job entered a terminal state.
    pub finished_at: Option<Instant>,
    /// Most recent typed error, when the job is in `Failed`.
    pub last_error: Option<CopyError>,
    /// A job of several items (a paste or a drop of many): each copied or
    /// moved into `dst` under its own name, as one job. `src` is then only
    /// the folder they came from. Empty for a job of one item (owner,
    /// 2026-12-02).
    pub items: Vec<PathBuf>,
}

/// Events fired on the queue's broadcast channel.
///
/// Clone semantics: `JobFailed` carries a `CopyError` — cheap to
/// clone (it's already `Clone`). Reordered carries just the id and
/// the new index.
#[derive(Debug, Clone)]
pub enum QueueEvent {
    /// A new job has been added to the queue.
    JobAdded(JobId),
    /// A pending job entered the `Running` state.
    JobStarted(JobId),
    /// Streaming progress for a running job.
    JobProgress {
        /// Identifies which job this event belongs to.
        id: JobId,
        /// Bytes copied so far.
        bytes_done: u64,
        /// Total bytes the engine plans to copy.
        bytes_total: u64,
        /// Files completed.
        files_done: u64,
        /// Files in the planned set.
        files_total: u64,
    },
    /// A running job entered `Paused`.
    JobPaused(JobId),
    /// A paused job re-entered `Running`.
    JobResumed(JobId),
    /// A job entered the terminal `Cancelled` state.
    JobCancelled(JobId),
    /// A job entered the terminal `Succeeded` state.
    JobCompleted(JobId),
    /// A job entered the terminal `Failed` state.
    JobFailed {
        /// Identifies which job failed.
        id: JobId,
        /// Typed error detail.
        err: CopyError,
    },
    /// A job was removed from the queue.
    JobRemoved(JobId),
}

const DEFAULT_BROADCAST_CAPACITY: usize = 1024;

struct Entry {
    job: Job,
    control: CopyControl,
}

struct Inner {
    entries: Vec<Entry>,
}

/// The queue itself. Cheap to `clone` — internals are `Arc`.
pub struct Queue {
    id: QueueId,
    name: Arc<str>,
    inner: Arc<Mutex<Inner>>,
    tx: broadcast::Sender<QueueEvent>,
    next_id: Arc<AtomicU64>,
}

impl Default for Queue {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for Queue {
    fn clone(&self) -> Self {
        Self {
            id: self.id,
            name: Arc::clone(&self.name),
            inner: Arc::clone(&self.inner),
            tx: self.tx.clone(),
            next_id: Arc::clone(&self.next_id),
        }
    }
}

impl std::fmt::Debug for Queue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let guard = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        f.debug_struct("Queue")
            .field("id", &self.id)
            .field("name", &&*self.name)
            .field("jobs", &guard.entries.len())
            .finish()
    }
}

impl Queue {
    /// Build an empty queue with the default broadcast channel capacity.
    ///
    /// The id and name default to [`QueueId::DEFAULT`] / `"default"`
    /// so single-queue callers can keep using `Queue::new()` without
    /// touching a [`QueueRegistry`].
    pub fn new() -> Self {
        Self::with_capacity(DEFAULT_BROADCAST_CAPACITY)
    }

    /// Construct a queue with a custom broadcast channel capacity.
    /// Subscribers that fall behind by more than `capacity` events
    /// start receiving `Lagged` errors and must reconcile via
    /// `snapshot`. 1024 is a generous default for GUI use.
    pub fn with_capacity(capacity: usize) -> Self {
        Self::with_id_name_capacity(QueueId::DEFAULT, "default", capacity)
    }

    /// Construct a named queue with an explicit id and capacity. The
    /// id and name are immutable for the lifetime of the queue.
    pub fn with_id_name_capacity(id: QueueId, name: impl Into<Arc<str>>, capacity: usize) -> Self {
        let next_id = Arc::new(AtomicU64::new(1));
        Self::with_shared_counter(id, name, capacity, next_id)
    }

    /// Construct a queue that shares its job-id counter with sibling
    /// queues. [`QueueRegistry`] uses this so [`JobId`]s remain unique
    /// across every queue it owns — a property [`QueueRegistry::merge_into`]
    /// relies on when transferring jobs between queues.
    pub fn with_shared_counter(
        id: QueueId,
        name: impl Into<Arc<str>>,
        capacity: usize,
        next_id: Arc<AtomicU64>,
    ) -> Self {
        let (tx, _rx) = broadcast::channel(capacity);
        Self {
            id,
            name: name.into(),
            inner: Arc::new(Mutex::new(Inner {
                entries: Vec::new(),
            })),
            tx,
            next_id,
        }
    }

    /// Return this queue's stable id.
    pub fn id(&self) -> QueueId {
        self.id
    }

    /// Return this queue's human-readable name (e.g. `"D: queue"`).
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Enqueue a new job. Returns its id and a `CopyControl` clone the
    /// runner should pass to the engine call. Queue-driven pause /
    /// resume / cancel flow through the same control.
    pub fn add(&self, kind: JobKind, src: PathBuf, dst: Option<PathBuf>) -> (JobId, CopyControl) {
        let id = JobId(self.next_id.fetch_add(1, Ordering::Relaxed));
        let control = CopyControl::new();
        let job = Job {
            id,
            kind,
            src,
            dst,
            state: JobState::Pending,
            bytes_done: 0,
            bytes_total: 0,
            files_done: 0,
            files_total: 0,
            bytes_verified: None,
            started_at: None,
            finished_at: None,
            last_error: None,
            items: Vec::new(),
        };
        {
            let mut guard = self.inner.lock().unwrap_or_else(|p| p.into_inner());
            guard.entries.push(Entry {
                job,
                control: control.clone(),
            });
        }
        let _ = self.tx.send(QueueEvent::JobAdded(id));
        (id, control)
    }

    /// Subscribe to queue events. Capacity is fixed at construction
    /// time; callers must consume quickly or catch up via `snapshot`.
    pub fn subscribe(&self) -> broadcast::Receiver<QueueEvent> {
        self.tx.subscribe()
    }

    /// Snapshot every queued job. Cloned data — modifications by the
    /// caller don't reach back into the queue.
    pub fn snapshot(&self) -> Vec<Job> {
        let guard = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        guard.entries.iter().map(|e| e.job.clone()).collect()
    }

    /// Look up a single queued job by id.
    pub fn get(&self, id: JobId) -> Option<Job> {
        let guard = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        guard
            .entries
            .iter()
            .find(|e| e.job.id == id)
            .map(|e| e.job.clone())
    }

    /// Return a clone of the [`CopyControl`] handle the engine task
    /// is steering through.
    pub fn control(&self, id: JobId) -> Option<CopyControl> {
        let guard = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        guard
            .entries
            .iter()
            .find(|e| e.job.id == id)
            .map(|e| e.control.clone())
    }

    /// Pause the job's running engine (no-op if not running).
    pub fn pause_job(&self, id: JobId) {
        let control = {
            let mut guard = self.inner.lock().unwrap_or_else(|p| p.into_inner());
            let Some(entry) = guard.entries.iter_mut().find(|e| e.job.id == id) else {
                return;
            };
            if matches!(entry.job.state, JobState::Running | JobState::Pending) {
                entry.job.state = JobState::Paused;
                Some(entry.control.clone())
            } else {
                None
            }
        };
        if let Some(c) = control {
            c.pause();
            let _ = self.tx.send(QueueEvent::JobPaused(id));
        }
    }

    /// Resume a paused job. No-op for jobs in any other state.
    pub fn resume_job(&self, id: JobId) {
        let control = {
            let mut guard = self.inner.lock().unwrap_or_else(|p| p.into_inner());
            let Some(entry) = guard.entries.iter_mut().find(|e| e.job.id == id) else {
                return;
            };
            if entry.job.state == JobState::Paused {
                entry.job.state = if entry.job.started_at.is_some() {
                    JobState::Running
                } else {
                    JobState::Pending
                };
                Some(entry.control.clone())
            } else {
                None
            }
        };
        if let Some(c) = control {
            c.resume();
            let _ = self.tx.send(QueueEvent::JobResumed(id));
        }
    }

    /// Cancel the job. Terminal — `cancel` wins over `resume`.
    pub fn cancel_job(&self, id: JobId) {
        let control = {
            let mut guard = self.inner.lock().unwrap_or_else(|p| p.into_inner());
            let Some(entry) = guard.entries.iter_mut().find(|e| e.job.id == id) else {
                return;
            };
            if !matches!(
                entry.job.state,
                JobState::Cancelled | JobState::Succeeded | JobState::Failed
            ) {
                entry.job.state = JobState::Cancelled;
                entry.job.finished_at = Some(Instant::now());
                Some(entry.control.clone())
            } else {
                None
            }
        };
        if let Some(c) = control {
            c.cancel();
            let _ = self.tx.send(QueueEvent::JobCancelled(id));
        }
    }

    // There is deliberately no `reorder` or `run_next` here. Both
    // reordered a queue whose order nothing reads: the UI spawns a
    // runner per source at enqueue time and every runner calls
    // `start()` immediately, so no entry is ever `Pending` and the
    // order is display-only. They are worth restoring alongside a
    // per-queue permit pool that actually starts jobs in queue order.

    /// FFM-M19 — temporary priority boost: pause every *other* Running
    /// job in this queue so `id` gets the bandwidth to itself.
    ///
    /// Returns the ids actually paused, so [`clear_boost`](Self::clear_boost)
    /// can resume exactly those. Resuming "everything" instead would
    /// restart jobs the user had paused by hand before the boost.
    pub fn boost_job(&self, id: JobId) -> Vec<JobId> {
        let siblings: Vec<JobId> = {
            let guard = self.inner.lock().unwrap_or_else(|p| p.into_inner());
            guard
                .entries
                .iter()
                .filter(|e| e.job.id != id && e.job.state == JobState::Running)
                .map(|e| e.job.id)
                .collect()
        };
        for sibling in &siblings {
            self.pause_job(*sibling);
        }
        siblings
    }

    /// FFM-M19 — undo a [`boost_job`](Self::boost_job) by resuming the
    /// exact set it paused.
    pub fn clear_boost(&self, paused: &[JobId]) {
        for id in paused {
            self.resume_job(*id);
        }
    }

    /// FFM-M19 — move one job into `dst`, preserving its id, control
    /// handle, and state.
    ///
    /// Refuses any job a runner task currently owns — `Running` **or**
    /// `Paused`. The runner holds its `CopyControl` and sizes its
    /// worker pool from the owning queue, so re-parenting mid-copy
    /// would silently change the concurrency of a transfer already in
    /// flight.
    ///
    /// `Paused` matters just as much as `Running`: a paused job is
    /// still owned by a live runner task holding *this* queue's handle.
    /// Moving it removed the entry here, and when the copy eventually
    /// finished the runner's `finish_ok` / `finish_fail` found no
    /// matching entry and returned early — leaving the job sitting in
    /// the destination queue in a non-terminal state that nothing would
    /// ever complete.
    ///
    /// Returns `false` when the job is unknown here, is owned by a
    /// runner, or `dst` is this same queue.
    pub fn transfer_job_to(&self, id: JobId, dst: &Queue) -> bool {
        if Arc::ptr_eq(&self.inner, &dst.inner) {
            return false;
        }
        let entry = {
            let mut guard = self.inner.lock().unwrap_or_else(|p| p.into_inner());
            let Some(pos) = guard.entries.iter().position(|e| e.job.id == id) else {
                return false;
            };
            if matches!(
                guard.entries[pos].job.state,
                JobState::Running | JobState::Paused
            ) {
                return false;
            }
            guard.entries.remove(pos)
        };
        {
            let mut dst_guard = dst.inner.lock().unwrap_or_else(|p| p.into_inner());
            dst_guard.entries.push(entry);
        }
        let _ = self.tx.send(QueueEvent::JobRemoved(id));
        let _ = dst.tx.send(QueueEvent::JobAdded(id));
        true
    }

    /// Remove the job from the queue. No-op if unknown. Cancels first
    /// if still active so the running engine stops before the record
    /// disappears.
    pub fn remove(&self, id: JobId) {
        self.cancel_job(id);
        let removed = {
            let mut guard = self.inner.lock().unwrap_or_else(|p| p.into_inner());
            if let Some(pos) = guard.entries.iter().position(|e| e.job.id == id) {
                guard.entries.remove(pos);
                true
            } else {
                false
            }
        };
        if removed {
            let _ = self.tx.send(QueueEvent::JobRemoved(id));
        }
    }

    // ---------- runner-driven state transitions ----------

    /// Mark the job Running and stamp `started_at`. Idempotent.
    pub fn start(&self, id: JobId) {
        let changed = {
            let mut guard = self.inner.lock().unwrap_or_else(|p| p.into_inner());
            let Some(entry) = guard.entries.iter_mut().find(|e| e.job.id == id) else {
                return;
            };
            if matches!(entry.job.state, JobState::Pending | JobState::Paused) {
                entry.job.state = JobState::Running;
                if entry.job.started_at.is_none() {
                    entry.job.started_at = Some(Instant::now());
                }
                true
            } else {
                false
            }
        };
        if changed {
            let _ = self.tx.send(QueueEvent::JobStarted(id));
        }
    }

    /// Update live progress. Emits `QueueEvent::JobProgress` every
    /// call — callers should throttle upstream if they're hot.
    pub fn set_progress(
        &self,
        id: JobId,
        bytes_done: u64,
        bytes_total: u64,
        files_done: u64,
        files_total: u64,
    ) {
        {
            let mut guard = self.inner.lock().unwrap_or_else(|p| p.into_inner());
            let Some(entry) = guard.entries.iter_mut().find(|e| e.job.id == id) else {
                return;
            };
            entry.job.bytes_done = bytes_done;
            entry.job.bytes_total = bytes_total;
            entry.job.files_done = files_done;
            entry.job.files_total = files_total;
        }
        let _ = self.tx.send(QueueEvent::JobProgress {
            id,
            bytes_done,
            bytes_total,
            files_done,
            files_total,
        });
    }

    /// Name the items of a job of several (see [`Job::items`]).
    pub fn set_items(&self, id: JobId, items: Vec<PathBuf>) {
        let mut guard = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(entry) = guard.entries.iter_mut().find(|e| e.job.id == id) {
            entry.job.items = items;
        }
    }

    /// A verifying job's bytes copied and bytes verified, as its progress
    /// says them (the app's runner counts the verify pass file by file).
    pub fn set_verified(&self, id: JobId, bytes_copied: u64, bytes_verified: u64) {
        let mut guard = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(entry) = guard.entries.iter_mut().find(|e| e.job.id == id) {
            entry.job.bytes_done = bytes_copied;
            entry.job.bytes_verified = Some(bytes_verified);
        }
    }

    /// Move the job to terminal `Succeeded`, unless it has already ended:
    /// the first end stands, so a cancel that raced the last write is not
    /// reported as a success (Gemini's review, B-87).
    pub fn mark_completed(&self, id: JobId) {
        let changed = {
            let mut guard = self.inner.lock().unwrap_or_else(|p| p.into_inner());
            let Some(entry) = guard.entries.iter_mut().find(|e| e.job.id == id) else {
                return;
            };
            if !entry.job.state.is_terminal() {
                entry.job.state = JobState::Succeeded;
                entry.job.finished_at = Some(Instant::now());
                if entry.job.bytes_total > 0 {
                    entry.job.bytes_done = entry.job.bytes_total;
                }
                true
            } else {
                false
            }
        };
        if changed {
            let _ = self.tx.send(QueueEvent::JobCompleted(id));
        }
    }

    /// Move the job to terminal `Failed`, unless it has already ended (as
    /// `mark_completed`): only the first end records; later calls are
    /// no-ops (B-87).
    pub fn mark_failed(&self, id: JobId, err: CopyError) {
        let emit = {
            let mut guard = self.inner.lock().unwrap_or_else(|p| p.into_inner());
            let Some(entry) = guard.entries.iter_mut().find(|e| e.job.id == id) else {
                return;
            };
            if !entry.job.state.is_terminal() {
                entry.job.state = JobState::Failed;
                entry.job.finished_at = Some(Instant::now());
                entry.job.last_error = Some(err.clone());
                true
            } else {
                false
            }
        };
        if emit {
            let _ = self.tx.send(QueueEvent::JobFailed { id, err });
        }
    }

    /// Elapsed wall-clock for a completed/running job, `None` if it
    /// hasn't started. Handy for UI callers.
    pub fn elapsed(&self, id: JobId) -> Option<Duration> {
        let guard = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        let entry = guard.entries.iter().find(|e| e.job.id == id)?;
        let start = entry.job.started_at?;
        Some(entry.job.finished_at.unwrap_or_else(Instant::now) - start)
    }

    /// Number of jobs currently in the queue (any state).
    pub fn len(&self) -> usize {
        self.inner
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .entries
            .len()
    }

    /// `true` when the queue holds no jobs.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Move every entry from `other` into `self`. Emits
    /// [`QueueEvent::JobRemoved`] on `other` and
    /// [`QueueEvent::JobAdded`] on `self` for each transferred job.
    ///
    /// IDs are preserved. The caller is responsible for ensuring
    /// `self` and `other` share a job-id counter
    /// (see [`Queue::with_shared_counter`]); otherwise transferred
    /// ids may collide with future ids minted by `self`.
    ///
    /// No-op when `self` and `other` reference the same underlying
    /// queue (cloned from one another).
    pub fn absorb(&self, other: &Queue) {
        if Arc::ptr_eq(&self.inner, &other.inner) {
            return;
        }
        let drained = {
            let mut other_guard = other.inner.lock().unwrap_or_else(|p| p.into_inner());
            std::mem::take(&mut other_guard.entries)
        };
        let drained_ids: Vec<JobId> = drained.iter().map(|e| e.job.id).collect();
        {
            let mut self_guard = self.inner.lock().unwrap_or_else(|p| p.into_inner());
            self_guard.entries.extend(drained);
        }
        for id in drained_ids {
            let _ = other.tx.send(QueueEvent::JobRemoved(id));
            let _ = self.tx.send(QueueEvent::JobAdded(id));
        }
    }
}

// ============================================================
// QueueRegistry — Phase 45.1
// ============================================================

/// Platform hook for identifying which physical drive a path lives
/// on. Implemented by callers that have access to OS-specific volume
/// queries (`freally_platform::volume_id` is the canonical
/// implementation); tests can plug in a deterministic stub.
///
/// `freally-core` deliberately does not depend on `freally-platform`
/// (it would be a circular dep — the platform crate already depends
/// on this one), so the probe is injected at registry-construction
/// time.
pub trait VolumeProbe: Send + Sync + std::fmt::Debug + 'static {
    /// Return a stable identifier for the physical drive backing
    /// `path`. `None` indicates the probe couldn't classify the path
    /// (non-existent, network mount with no serial, etc.) — the
    /// registry treats those as a single anonymous bucket.
    fn volume_id(&self, path: &Path) -> Option<u64>;

    /// Return a human-readable label for the drive backing `path`
    /// (e.g. `"D:"` on Windows, `"/Volumes/Backup"` on macOS). Used
    /// only for naming newly-spawned queues; `None` falls back to a
    /// generic `"queue N"` name.
    fn drive_label(&self, path: &Path) -> Option<String> {
        let _ = path;
        None
    }
}

/// Events fired on the [`QueueRegistry`] broadcast channel.
#[derive(Debug, Clone)]
pub enum QueueRegistryEvent {
    /// A new queue was spawned (typically via [`QueueRegistry::route`]
    /// when a job targeted a previously-unseen drive).
    QueueAdded {
        /// Identifier assigned to the new queue.
        id: QueueId,
        /// Display name (e.g. `"D: queue"`).
        name: Arc<str>,
    },
    /// A queue was removed (the source side of a merge).
    QueueRemoved {
        /// Identifier of the removed queue.
        id: QueueId,
    },
    /// Two queues were merged via [`QueueRegistry::merge_into`].
    QueueMerged {
        /// Source queue (now removed).
        src: QueueId,
        /// Destination queue (absorbed `src`'s jobs).
        dst: QueueId,
    },
    /// A new job was routed to a queue. Tells the UI which tab to
    /// flash without re-snapshotting every queue.
    JobRouted {
        /// Queue the job ended up in.
        queue_id: QueueId,
        /// Identifier of the new job.
        job_id: JobId,
    },
}

/// Failure reason for [`QueueRegistry::merge_into`].
#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
pub enum QueueMergeError {
    /// `src` does not name a queue currently held by the registry.
    #[error("unknown source queue: {0}")]
    UnknownSrc(QueueId),
    /// No queue in the registry holds this job, so there is no source
    /// queue id to report. The lookup failure used to be reported as
    /// `UnknownSrc(dst)` — naming the *destination* queue, which was
    /// found perfectly well — so the message pointed at the wrong
    /// queue entirely.
    #[error("no queue holds job {0}")]
    UnknownJob(JobId),
    /// `dst` does not name a queue currently held by the registry.
    #[error("unknown destination queue: {0}")]
    UnknownDst(QueueId),
}

struct RegistryEntry {
    queue: Queue,
    /// Volume id the queue was spawned for; `None` for anonymous
    /// (no-probe) queues. Multiple queues may share `None` only via
    /// explicit insertion — [`QueueRegistry::route`] always picks the
    /// existing anonymous queue when probing yields `None`.
    drive_id: Option<u64>,
}

/// FFM-M18 — a user-declared queue affinity group.
///
/// Physical-drive detection is a heuristic and it is sometimes wrong:
/// a VHDX mounted as `T:` is backed by `C:`, so the registry spawns two
/// queues that then thrash one spindle against each other. Conversely
/// two directories that *do* share a volume id may sit on genuinely
/// independent hardware behind a storage controller, and deserve to run
/// in parallel.
///
/// One rule shape covers both corrections: a group is a **name plus a
/// set of path prefixes that share a single queue**. Listing two
/// prefixes in one group force-merges them; giving each its own group
/// force-splits them. The probe is bypassed entirely for a path a group
/// claims, so no amount of probe error can reintroduce the wrong
/// bucketing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AffinityGroup {
    /// Queue name to use when this group spawns a queue.
    pub name: String,
    /// Path prefixes claimed by the group. The longest matching prefix
    /// across all groups wins, so a nested override beats its parent.
    pub prefixes: Vec<PathBuf>,
    /// Per-queue worker count. `None` inherits the global setting;
    /// `Some(1)` is HDD-mode (serialize to avoid seek thrash).
    pub workers: Option<u32>,
}

/// Bucket ids minted for affinity groups are tagged with the high bit
/// so they can never collide with a real [`VolumeProbe::volume_id`],
/// which is a Windows volume serial (32-bit) or a Unix `st_dev`.
const AFFINITY_BUCKET_TAG: u64 = 1 << 63;

/// Derive a stable bucket id from a group's name.
///
/// Name-derived rather than index-derived so reordering the groups in
/// Settings doesn't silently re-bucket a queue the user is already
/// looking at. FNV-1a — not for security, just a spread of the name
/// across the 63 untagged bits.
fn affinity_bucket_id(name: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in name.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x1000_0000_01b3);
    }
    (hash >> 1) | AFFINITY_BUCKET_TAG
}

/// Component-wise prefix test that respects the platform's filename
/// case rules.
///
/// [`Path::starts_with`] compares components byte-for-byte. On Windows
/// that means a group typed as `d:\media` never matches the
/// `D:\Media\2026` the shell payload actually delivers: `route()` then
/// falls back to the volume probe and `resolve_concurrency_for` falls
/// back to global concurrency, so the user's "this VHDX is really C:,
/// merge them" or "this is a spinning disk, 1 worker" override
/// silently does nothing — while the group still displays as
/// configured.
///
/// Case-insensitive on Windows and macOS (whose default volume format
/// is case-insensitive), byte-exact on Linux, where two names
/// differing only in case are genuinely two different files.
///
/// The folding is ASCII-only. Both platforms actually fold across the
/// whole of Unicode, so a prefix like `D:Müsik` still fails to match
/// `d:mÜsik` and the override stays silently inert for that path —
/// the same failure this function exists to fix, just narrowed to
/// non-ASCII names. Full folding needs a case-mapping table that
/// neither `std` nor the current dependency set provides.
fn path_starts_with(path: &Path, prefix: &Path) -> bool {
    if cfg!(any(target_os = "windows", target_os = "macos")) {
        let mut p = path.components();
        for want in prefix.components() {
            match p.next() {
                Some(have) if have.as_os_str().eq_ignore_ascii_case(want.as_os_str()) => {}
                _ => return false,
            }
        }
        true
    } else {
        path.starts_with(prefix)
    }
}

struct RegistryInner {
    entries: Vec<RegistryEntry>,
}

/// Owns multiple [`Queue`]s, one per physical destination drive.
///
/// [`route`](Self::route) is the single entry point a UI / IPC layer
/// uses to enqueue work: it picks an existing queue when the
/// destination lives on the same drive as one already running, or
/// spawns a new named queue when the destination is on a fresh drive.
///
/// Cheap to clone — internals are `Arc`-shared.
pub struct QueueRegistry {
    inner: Arc<Mutex<RegistryInner>>,
    probe: Option<Arc<dyn VolumeProbe>>,
    next_queue_id: Arc<AtomicU64>,
    next_job_id: Arc<AtomicU64>,
    /// F2-mode flag. When set, [`route`](Self::route) re-uses the
    /// queue that currently owns any [`JobState::Running`] job
    /// instead of spawning a new parallel queue. Public so the
    /// UI / Tauri command layer can flip it directly without going
    /// through a setter.
    pub auto_enqueue_next: Arc<AtomicBool>,
    /// FFM-M18 — user overrides that win over the volume probe. Empty
    /// by default, so detection behaves exactly as before until the
    /// user declares a group.
    affinity: Arc<Mutex<Vec<AffinityGroup>>>,
    tx: broadcast::Sender<QueueRegistryEvent>,
    capacity: usize,
}

impl Clone for QueueRegistry {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
            probe: self.probe.clone(),
            next_queue_id: Arc::clone(&self.next_queue_id),
            next_job_id: Arc::clone(&self.next_job_id),
            auto_enqueue_next: Arc::clone(&self.auto_enqueue_next),
            affinity: Arc::clone(&self.affinity),
            tx: self.tx.clone(),
            capacity: self.capacity,
        }
    }
}

impl std::fmt::Debug for QueueRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let guard = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        f.debug_struct("QueueRegistry")
            .field("queues", &guard.entries.len())
            .field(
                "auto_enqueue_next",
                &self.auto_enqueue_next.load(Ordering::Relaxed),
            )
            .finish()
    }
}

impl Default for QueueRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl QueueRegistry {
    /// Construct an empty registry with no volume probe — every dst
    /// hashes to a single anonymous queue. Equivalent to
    /// `QueueRegistry::new()` followed by no `with_probe` call.
    pub fn new() -> Self {
        Self::with_capacity(DEFAULT_BROADCAST_CAPACITY)
    }

    /// Construct an empty registry with a custom broadcast channel
    /// capacity for [`QueueRegistryEvent`]s.
    pub fn with_capacity(capacity: usize) -> Self {
        let (tx, _rx) = broadcast::channel(capacity);
        Self {
            inner: Arc::new(Mutex::new(RegistryInner {
                entries: Vec::new(),
            })),
            probe: None,
            // Queue ids start at 1; id 0 is reserved for the
            // backwards-compat default Queue (see QueueId::DEFAULT).
            next_queue_id: Arc::new(AtomicU64::new(1)),
            next_job_id: Arc::new(AtomicU64::new(1)),
            auto_enqueue_next: Arc::new(AtomicBool::new(false)),
            affinity: Arc::new(Mutex::new(Vec::new())),
            tx,
            capacity,
        }
    }

    /// Install a [`VolumeProbe`] used to classify destination paths
    /// onto physical drives. Without a probe, every dst falls into a
    /// single anonymous queue.
    pub fn with_probe(mut self, probe: Arc<dyn VolumeProbe>) -> Self {
        self.probe = Some(probe);
        self
    }

    /// FFM-M18 — replace the user's queue-affinity groups.
    ///
    /// Takes effect on the next [`route`](Self::route); jobs already
    /// sitting in a queue are not re-bucketed, because moving a
    /// running job's queue mid-copy would change its concurrency under
    /// it. Groups with an empty name or no prefixes are dropped, and
    /// the first group wins on a duplicate name (bucket ids are
    /// derived from the name, so two groups sharing one would silently
    /// merge).
    pub fn set_affinity_groups(&self, groups: Vec<AffinityGroup>) {
        let mut seen: Vec<String> = Vec::new();
        let cleaned: Vec<AffinityGroup> = groups
            .into_iter()
            .filter(|g| !g.name.trim().is_empty() && !g.prefixes.is_empty())
            .filter(|g| {
                let name = g.name.trim().to_string();
                if seen.contains(&name) {
                    false
                } else {
                    seen.push(name);
                    true
                }
            })
            .collect();
        let mut guard = self.affinity.lock().unwrap_or_else(|p| p.into_inner());
        *guard = cleaned;
    }

    /// The affinity groups currently in force.
    pub fn affinity_groups(&self) -> Vec<AffinityGroup> {
        self.affinity
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
    }

    /// Resolve `path` against the affinity groups.
    ///
    /// Returns the forced bucket id, the queue name, and the group's
    /// worker override. The **longest** matching prefix wins so a
    /// nested rule (`D:\fast\scratch`) beats the rule for its parent
    /// (`D:\`); ties keep the earlier group, making the result
    /// independent of iteration luck.
    pub fn affinity_match(&self, path: &Path) -> Option<(u64, String, Option<u32>)> {
        let guard = self.affinity.lock().unwrap_or_else(|p| p.into_inner());
        let mut best: Option<(usize, &AffinityGroup)> = None;
        for group in guard.iter() {
            for prefix in &group.prefixes {
                if !path_starts_with(path, prefix) {
                    continue;
                }
                let len = prefix.components().count();
                match best {
                    Some((best_len, _)) if best_len >= len => {}
                    _ => best = Some((len, group)),
                }
            }
        }
        best.map(|(_, g)| {
            (
                affinity_bucket_id(g.name.trim()),
                g.name.trim().to_string(),
                g.workers,
            )
        })
    }

    /// Clone the shared job-id counter the registry mints
    /// [`JobId`]s from. Wire this into a sibling [`Queue`] via
    /// [`Queue::with_shared_counter`] when the sibling lives outside
    /// the registry but should still draw from the same monotonic
    /// id space — Phase 45.7 uses this to keep the legacy default
    /// queue's ids unique with respect to every registry-spawned
    /// queue, so Phase 45.4+ runner reconciliation can move jobs
    /// between them without id collisions.
    pub fn shared_job_id_counter(&self) -> Arc<AtomicU64> {
        Arc::clone(&self.next_job_id)
    }

    /// Subscribe to registry-level events.
    pub fn subscribe(&self) -> broadcast::Receiver<QueueRegistryEvent> {
        self.tx.subscribe()
    }

    /// Snapshot of every queue currently held by the registry, in
    /// insertion order.
    pub fn queues(&self) -> Vec<Queue> {
        let guard = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        guard.entries.iter().map(|e| e.queue.clone()).collect()
    }

    /// Number of queues currently held.
    pub fn len(&self) -> usize {
        self.inner
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .entries
            .len()
    }

    /// `true` when no queues exist yet.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Look up a queue by id.
    pub fn get(&self, id: QueueId) -> Option<Queue> {
        let guard = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        guard
            .entries
            .iter()
            .find(|e| e.queue.id() == id)
            .map(|e| e.queue.clone())
    }

    /// Enqueue a new job. Picks an existing queue when `dst` lives on
    /// a drive already covered by one (probed via [`VolumeProbe`]), or
    /// spawns a new queue named from the drive label otherwise. When
    /// [`auto_enqueue_next`](Self::auto_enqueue_next) is set, routes
    /// into whichever queue currently holds a running job (F2 mode).
    pub fn route(
        &self,
        kind: JobKind,
        src: PathBuf,
        dst: Option<PathBuf>,
    ) -> (QueueId, JobId, CopyControl) {
        // 1. F2 mode short-circuit.
        if self.auto_enqueue_next.load(Ordering::Relaxed)
            && let Some(queue) = self.find_running_queue()
        {
            let qid = queue.id();
            let (job_id, control) = queue.add(kind, src, dst);
            let _ = self.tx.send(QueueRegistryEvent::JobRouted {
                queue_id: qid,
                job_id,
            });
            return (qid, job_id, control);
        }

        // 2. Probe the destination drive (and label) outside any lock —
        //    user-supplied probes may take their own locks / syscalls.
        // `probe_path` is `Option<&Path>` — `&Path` is `Copy`, so the
        // option is freely cloneable without `.as_deref()` (which
        // clippy::needless_option_as_deref flags as a no-op here).
        let probe_path = dst.as_deref().map(Self::probe_path);
        // FFM-M18 — a user affinity group replaces the probe outright
        // for any path it claims. The whole point of the override is
        // that detection got this path wrong, so consulting it again
        // would defeat the correction.
        let forced = probe_path.and_then(|p| self.affinity_match(p));
        let (dst_drive, dst_label) = match &forced {
            Some((bucket, name, _workers)) => (Some(*bucket), Some(name.clone())),
            None => (
                probe_path.and_then(|p| self.probe.as_ref().and_then(|pr| pr.volume_id(p))),
                probe_path.and_then(|p| self.probe.as_ref().and_then(|pr| pr.drive_label(p))),
            ),
        };

        // 3. Find or spawn the target queue, and add the job to it, under
        //    one critical section: racing routes don't double-create, and
        //    a prune can't drop the queue between the find and the add,
        //    which left the job in a queue nothing listed (Gemini's
        //    review, B-87). Registry → queue, the one lock order.
        let (queue, just_created, job_id, control) = {
            let mut inner = self.inner.lock().unwrap_or_else(|p| p.into_inner());
            let pos = inner.entries.iter().position(|e| e.drive_id == dst_drive);
            let (queue, just_created) = if let Some(idx) = pos {
                (inner.entries[idx].queue.clone(), false)
            } else {
                let new_qid_value = self.next_queue_id.fetch_add(1, Ordering::Relaxed);
                let new_qid = QueueId(new_qid_value);
                let name: Arc<str> = match (forced.is_some(), &dst_label, dst_drive) {
                    // A group name is the user's own words — render it
                    // verbatim rather than suffixing "queue" onto it.
                    // `dst_label` already holds it when `forced` matched.
                    (true, Some(group), _) => Arc::from(group.as_str()),
                    (false, Some(label), _) => Arc::from(format!("{label} queue")),
                    (_, None, Some(_)) => Arc::from(format!("queue {new_qid_value}")),
                    (_, None, None) => Arc::from("default"),
                };
                let queue = Queue::with_shared_counter(
                    new_qid,
                    Arc::clone(&name),
                    self.capacity,
                    Arc::clone(&self.next_job_id),
                );
                inner.entries.push(RegistryEntry {
                    queue: queue.clone(),
                    drive_id: dst_drive,
                });
                (queue, true)
            };
            let (job_id, control) = queue.add(kind, src, dst);
            (queue, just_created, job_id, control)
        };

        if just_created {
            let _ = self.tx.send(QueueRegistryEvent::QueueAdded {
                id: queue.id(),
                name: Arc::from(queue.name()),
            });
        }

        let qid = queue.id();
        let _ = self.tx.send(QueueRegistryEvent::JobRouted {
            queue_id: qid,
            job_id,
        });
        (qid, job_id, control)
    }

    /// FFM-M19 — move one job from whichever queue currently holds it
    /// into `dst`.
    ///
    /// The source queue is found by search rather than named by the
    /// caller: the frontend knows the job id it dragged, and making it
    /// also assert the source queue would let a stale tab index move a
    /// job the user never touched.
    pub fn move_job_to_queue(&self, job: JobId, dst: QueueId) -> Result<(), QueueMergeError> {
        // The registry held through the transfer, so a prune can't drop
        // the destination before the job lands in it (B-87).
        {
            let inner = self.inner.lock().unwrap_or_else(|p| p.into_inner());
            let dst_queue = inner
                .entries
                .iter()
                .find(|e| e.queue.id() == dst)
                .map(|e| e.queue.clone())
                .ok_or(QueueMergeError::UnknownDst(dst))?;
            let src_queue = inner
                .entries
                .iter()
                .find(|e| e.queue.get(job).is_some())
                .map(|e| e.queue.clone())
                .ok_or(QueueMergeError::UnknownJob(job))?;
            if src_queue.id() == dst {
                return Ok(());
            }
            if !src_queue.transfer_job_to(job, &dst_queue) {
                return Err(QueueMergeError::UnknownSrc(src_queue.id()));
            }
        }
        let _ = self.tx.send(QueueRegistryEvent::JobRouted {
            queue_id: dst,
            job_id: job,
        });
        Ok(())
    }

    /// Move every job from `src` queue into `dst` queue and remove
    /// `src`. No-op when `src == dst`.
    pub fn merge_into(&self, src: QueueId, dst: QueueId) -> Result<(), QueueMergeError> {
        if src == dst {
            return Ok(());
        }
        // Hold the registry lock through the whole operation so a
        // concurrent merge can't observe the half-merged state. The
        // ordering registry-mutex → queue-mutex is the same one
        // route() uses, so no deadlock.
        let mut inner = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        let src_queue = inner
            .entries
            .iter()
            .find(|e| e.queue.id() == src)
            .map(|e| e.queue.clone())
            .ok_or(QueueMergeError::UnknownSrc(src))?;
        let dst_queue = inner
            .entries
            .iter()
            .find(|e| e.queue.id() == dst)
            .map(|e| e.queue.clone())
            .ok_or(QueueMergeError::UnknownDst(dst))?;

        dst_queue.absorb(&src_queue);

        if let Some(pos) = inner.entries.iter().position(|e| e.queue.id() == src) {
            inner.entries.remove(pos);
        }
        drop(inner);

        let _ = self.tx.send(QueueRegistryEvent::QueueMerged { src, dst });
        let _ = self.tx.send(QueueRegistryEvent::QueueRemoved { id: src });
        Ok(())
    }

    /// Drop every queue that currently holds zero jobs and emit a
    /// [`QueueRegistryEvent::QueueRemoved`] for each. Returns the ids
    /// that were removed (empty `Vec` when nothing was prunable).
    ///
    /// Phase 45's runner reconciliation lands in 45.4+, after which a
    /// completed/cancelled job leaves its queue empty until the user
    /// merges or routes new work into it. The IPC layer calls
    /// `prune_empty()` after job-removal events so the tab strip
    /// doesn't accumulate an ever-growing graveyard of dead queues.
    /// Safe to call from any code path — the registry's lock-ordering
    /// invariant (registry → queue) is upheld.
    pub fn prune_empty(&self) -> Vec<QueueId> {
        let removed: Vec<QueueId> = {
            let mut inner = self.inner.lock().unwrap_or_else(|p| p.into_inner());
            // `Queue::is_empty` takes the queue's own mutex, which we
            // acquire while holding the registry mutex. Same ordering
            // route() / merge_into() already use; no deadlock.
            // One pass: each queue judged once, the one it's kept or
            // dropped by (B-87).
            let mut drained = Vec::new();
            inner.entries.retain(|e| {
                let empty = e.queue.is_empty();
                if empty {
                    drained.push(e.queue.id());
                }
                !empty
            });
            drained
        };
        for id in &removed {
            let _ = self.tx.send(QueueRegistryEvent::QueueRemoved { id: *id });
        }
        removed
    }

    fn find_running_queue(&self) -> Option<Queue> {
        let inner = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        for entry in &inner.entries {
            // snapshot() takes the queue's own mutex, which we acquire
            // while holding the registry mutex. The route/merge paths
            // use the same registry → queue order; no deadlock.
            if entry
                .queue
                .snapshot()
                .iter()
                .any(|j| j.state == JobState::Running)
            {
                return Some(entry.queue.clone());
            }
        }
        None
    }

    /// `volume_id` accepts existing files but rejects unborn paths on
    /// some platforms — probe the parent when the dst itself doesn't
    /// exist yet (matches the heuristic the dispatcher / dedup paths
    /// already use elsewhere).
    fn probe_path(dst: &Path) -> &Path {
        if dst.exists() {
            dst
        } else {
            dst.parent().unwrap_or(dst)
        }
    }
}
