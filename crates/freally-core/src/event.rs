//! Events emitted during a copy / move, plus the final reports.
//!
//! `CopyEvent` covers both single-file (Phase 1) and tree / collision
//! (Phase 2) flows. Per-file `Started` / `Progress` / `Completed`
//! events continue to fire inside a tree copy; tree-level aggregates
//! are layered on top so a UI can paint both an overall progress bar
//! and a "current item" row without doing its own accounting.

use std::path::PathBuf;
use std::time::Duration;

use tokio::sync::oneshot;

use crate::error::CopyError;
use crate::options::ErrorAction;

/// A single event emitted on the `events` channel during a copy or
/// move. Dropped sends are tolerated: if the receiver disappears the
/// engine keeps working and stops reporting. Progress is advisory,
/// not load-bearing.
///
/// Marked `#[non_exhaustive]` so future phases can add variants
/// without breaking downstream `match` arms.
#[derive(Debug)]
#[non_exhaustive]
pub enum CopyEvent {
    // ---------- single file (Phase 1) ----------
    /// Per-file copy has started. Fires once per file before any
    /// `Progress` events.
    Started {
        /// Source path the engine is copying from.
        src: PathBuf,
        /// Destination path the engine is writing to.
        dst: PathBuf,
        /// Source size in bytes (denominator for `Progress`).
        total_bytes: u64,
    },
    /// Streaming per-file progress. Throttled to ~50 ms so the UI
    /// has time to render between updates.
    Progress {
        /// Bytes copied to date.
        bytes: u64,
        /// Total bytes the engine plans to copy (== source size).
        total: u64,
        /// Instantaneous throughput in bytes per second.
        rate_bps: u64,
    },
    /// The active [`crate::CopyControl::pause`] request was honoured.
    Paused,
    /// The active [`crate::CopyControl::resume`] request was honoured.
    Resumed,
    /// Per-file copy succeeded.
    Completed {
        /// Source path this completion belongs to.
        ///
        /// Carried explicitly because consumers cannot infer it: with
        /// `tree_concurrency > 1` several files are in flight at once,
        /// so "the most recent `Started`" is usually a *different*
        /// file. The runner used that as its key for the FFM-M23
        /// stability verdict, which meant a torn source could be
        /// recorded against whichever file happened to complete next —
        /// or dropped entirely and written to history as `ok`.
        src: PathBuf,
        /// Total bytes copied (== source size on success).
        bytes: u64,
        /// Wall-clock duration end-to-end including verify (if any).
        duration: Duration,
        /// Average throughput across the entire copy, bytes per second.
        rate_bps: u64,
    },
    /// Per-file copy terminated with an error.
    Failed {
        /// Typed error detail; see [`CopyError`].
        err: CopyError,
    },
    /// FFM-M23 — the source file changed while the engine was reading
    /// it, so the destination may be internally inconsistent (head from
    /// the old contents, tail from the new).
    ///
    /// Fires under the `Warn` and `Recopy` policies; `Fail` surfaces a
    /// [`crate::CopyErrorKind::SourceChanged`] error instead. A
    /// destination flagged this way is deliberately **not** deleted —
    /// when the source is a file something else is actively writing,
    /// the partial copy is often the only rescued bytes there are.
    SourceChanged {
        /// The source whose size / mtime / identity moved.
        src: PathBuf,
        /// Human-readable summary of what differed, e.g.
        /// `"size 100 → 200, mtime changed"`.
        detail: String,
        /// Whether the engine is about to copy the file again
        /// (`Recopy` policy). `false` under `Warn`.
        recopying: bool,
    },
    // ---------- verify pipeline (Phase 3) ----------
    /// Post-copy verify pass started.
    VerifyStarted {
        /// The source this verify pass is for: in a tree several files
        /// verify at once on one channel (2026-11-21, a job's progress
        /// counts its verify pass file by file).
        src: PathBuf,
        /// Algorithm short name (e.g. `sha256`, `blake3`).
        algorithm: &'static str,
        /// Destination total byte count the verify pass will re-read.
        total_bytes: u64,
    },
    /// Streaming verify-pass progress.
    VerifyProgress {
        /// The source this verify pass is for (see `VerifyStarted`).
        src: PathBuf,
        /// Bytes hashed to date.
        bytes: u64,
        /// Total bytes to hash (== destination size).
        total: u64,
        /// Instantaneous hash throughput in bytes per second.
        rate_bps: u64,
    },
    /// Verify pass completed. The two hex strings are identical for
    /// the byte-exact path; differing strings imply mismatch.
    VerifyCompleted {
        /// The source this verify pass was for. Carried explicitly for
        /// the same reason `Completed` carries it: in a tree several
        /// files are in flight on one channel, so the digest cannot be
        /// paired with "the last file started".
        src: PathBuf,
        /// Algorithm short name (e.g. `sha256`, `blake3`).
        algorithm: &'static str,
        /// Source hash, hex-encoded.
        src_hex: String,
        /// Destination hash, hex-encoded.
        dst_hex: String,
        /// Wall-clock duration of the verify pass.
        duration: Duration,
    },
    /// Verify pass detected a mismatch.
    VerifyFailed {
        /// Algorithm short name (e.g. `sha256`, `blake3`).
        algorithm: &'static str,
        /// Source hash, hex-encoded.
        src_hex: String,
        /// Destination hash that didn't match, hex-encoded.
        dst_hex: String,
    },
    // ---------- tree-level aggregates (Phase 2) ----------
    //
    // Phase 16: emit once the tree walk has started but *before*
    // the walker has returned. Fires periodically with running
    // totals so a whole-drive enumeration shows live progress
    // instead of a silent several-minute wait. `TreeStarted` still
    // fires afterwards with the final counts.
    /// Streaming counts emitted while the source tree is being walked.
    TreeEnumerating {
        /// Files visited so far during the walk.
        files_so_far: u64,
        /// Bytes summed so far during the walk.
        bytes_so_far: u64,
    },
    /// Tree walk finished; final counts are now known.
    TreeStarted {
        /// Source tree root.
        root_src: PathBuf,
        /// Destination tree root.
        root_dst: PathBuf,
        /// Total files the engine plans to copy.
        total_files: u64,
        /// Total bytes the engine plans to copy.
        total_bytes: u64,
    },
    /// Streaming tree-level aggregate progress (sum across all files).
    TreeProgress {
        /// Files completed (success or skipped).
        files_done: u64,
        /// Total files the engine plans to copy.
        files_total: u64,
        /// Bytes copied to date across all files.
        bytes_done: u64,
        /// Total bytes the engine plans to copy.
        bytes_total: u64,
        /// Instantaneous throughput in bytes per second.
        rate_bps: u64,
    },
    /// Tree-level copy succeeded.
    TreeCompleted {
        /// Total files copied.
        files: u64,
        /// Total bytes copied.
        bytes: u64,
        /// Wall-clock duration of the whole tree copy.
        duration: Duration,
        /// Average throughput across the whole tree, bytes per second.
        rate_bps: u64,
    },
    // ---------- collision (Phase 2) ----------
    /// Destination already exists; engine is asking the caller how to
    /// resolve. The engine will park until `oneshot` resolves.
    Collision(Collision),
    // ---------- error UX (Phase 8) ----------
    /// A non-fatal per-file error inside a tree copy. Emitted when
    /// `TreeOptions::on_error` is `Skip` or when `RetryN` exhausts
    /// its attempts; the tree continues. The `errored` counter on
    /// `TreeReport` ticks for each of these.
    FileError {
        /// Typed error detail for the failed file.
        err: CopyError,
    },
    /// Interactive error prompt. Emitted when `TreeOptions::on_error`
    /// is `Ask`. Consumers reply on the enclosed oneshot with
    /// `Retry` / `Skip` / `Abort`. If the channel drops without a
    /// reply the engine treats it as `Skip` (mirrors the Collision
    /// fallback).
    ErrorPrompt(ErrorPrompt),
    /// Phase 19b — the engine hit an `ERROR_SHARING_VIOLATION` /
    /// `EBUSY` / `NSFileLockingError` reading `original`, the
    /// `on_locked` policy was `Snapshot`, and the hook minted a
    /// filesystem snapshot. The UI renders a "📷 Reading from `<kind>`
    /// snapshot of `<original_root>`" badge on the active row until
    /// the file finishes.
    SnapshotCreated {
        /// Wire string: `"vss"` / `"zfs"` / `"btrfs"` / `"apfs"`.
        kind: &'static str,
        /// The original live-source path the engine was trying to
        /// open before it fell through to the snapshot.
        original: PathBuf,
        /// Root of the snapshot mount — e.g.
        /// `\\?\GLOBALROOT\Device\HarddiskVolumeShadowCopy5` for VSS
        /// or `/mnt/pool/.zfs/snapshot/<name>` for ZFS.
        snap_mount: PathBuf,
    },
    /// Phase 20 — the engine asked the journal for a `ResumePlan`,
    /// the journal said `Resume { offset, src_hash_at_offset }`, but
    /// the prefix re-hash of the existing destination did not match.
    /// Engine falls back to a full restart (truncate + rewrite from
    /// byte 0); the UI surfaces the reason in a row toast so the
    /// user knows why a "resumable" copy went all the way back.
    ResumeAborted {
        /// Typed reason — see [`ResumeAbortReason`]. Use
        /// `reason.as_str()` to recover the stable wire string the
        /// pre-Phase-38 shape exposed (`"prefix-hash-mismatch"` /
        /// `"verify-incompatible"` / etc.); the typed enum lets a
        /// UI render an explanatory string per variant without a
        /// stringly-typed `match`.
        reason: ResumeAbortReason,
        /// Best-effort offset where the mismatch was first observed.
        /// `0` if the mismatch was outside a per-byte compare (e.g.
        /// the dst length was already shorter than the journal
        /// expected).
        offset: u64,
    },
    /// Phase 23 — the destination filesystem doesn't support sparse
    /// files. Engine emits this once per sparse source and falls back
    /// to a dense copy (every hole is written out as zeros). `dst_fs`
    /// is the short name returned by
    /// `freally-platform::filesystem_name` (`"exFAT"`, `"FAT32"`,
    /// `"HFS+"`, `"unknown"`). The UI surfaces a one-shot toast so
    /// the user knows the destination will be larger than the source.
    SparsenessNotSupported {
        /// Short filesystem name (`"exFAT"`, `"FAT32"`, `"HFS+"`,
        /// `"unknown"`).
        dst_fs: &'static str,
    },
    /// A move into a folder that was already there (a merge) left the
    /// source folders it emptied where they were, the root and every
    /// nested one, rather than deleting them: Apple's US 8,694,550
    /// claims a merge that ends by deleting the emptied source folder
    /// (the owner's choice, 2026-12-07; `docs/legal/decisions-2026-12-06.md`,
    /// record 2). Sent once, at the end of a whole move, so the person is
    /// told the folders are left for them.
    SourceFoldersKept {
        /// The move's source folder.
        root: PathBuf,
        /// How many folders under it, itself included, hold no file.
        folders: u64,
    },
    /// Phase 24 — the destination filesystem couldn't accept some of
    /// the source's foreign metadata streams (e.g. macOS resource
    /// fork landing on a Linux ext4 share, Windows ADS landing on a
    /// FAT32 USB stick). The engine fell through to an
    /// `._<filename>` AppleDouble sidecar so the data survives the
    /// trip and can be re-applied when the file lands back on a
    /// capable FS. `ext` is the source file's extension
    /// (lowercase, no leading dot — `"docx"`, `"jpg"`) so the UI
    /// can render a per-row info badge.
    MetaTranslatedToAppleDouble {
        /// Source file extension, lowercase, no leading dot
        /// (e.g. `"docx"`, `"jpg"`).
        ext: String,
    },
    /// Phase 27 — content-defined chunk store reported dedup savings
    /// for this copy.
    ///
    /// Emitted once after the copy's chunk-ingest pass completes.
    /// `savings_bytes` is the byte count that dedup'd against chunks
    /// the store already had (either from an earlier file in the
    /// same job or from a prior job). The UI / history sums these
    /// into the "Saved N.NN GiB via chunk dedup" badge.
    ChunkStoreSavings {
        /// Bytes deduplicated against chunks already in the store.
        savings_bytes: u64,
    },
    /// Phase 30 — the cross-platform path translator applied Unicode
    /// NFC/NFD normalization and the destination filename byte
    /// sequence differs from the source's. `from` is the
    /// pre-normalization filename (as an absolute path with the
    /// source root intact); `to` is the post-normalization
    /// destination path. UI surfaces a one-shot toast so the user
    /// understands why a round-trip re-copy may show a different
    /// byte sequence.
    UnicodeRenormalized {
        /// Pre-normalization source path (as an absolute path with
        /// the source root intact).
        from: PathBuf,
        /// Post-normalization destination path.
        to: PathBuf,
    },
    /// Phase 35 — the on-the-fly compression stage reported how many
    /// bytes it saved for this file.
    ///
    /// Emitted once per transformed file immediately after the
    /// transform sink's epilogue flush. `ratio` is
    /// `output_bytes / input_bytes` (lower = better; typical text
    /// workloads land at 0.1–0.3); `bytes_saved` is
    /// `input_bytes.saturating_sub(output_bytes)`. The UI sums these
    /// into the footer "💾 256 MiB → 84 MiB (67% saved)" badge.
    CompressionSavings {
        /// `output_bytes / input_bytes` (lower = better; typical
        /// text workloads land at 0.1–0.3).
        ratio: f64,
        /// `input_bytes.saturating_sub(output_bytes)`.
        bytes_saved: u64,
    },
    /// Phase 40 — the engine *requested* SMB 3.1.1 traffic compression
    /// on a UNC destination via `CopyFileExW`'s
    /// `COPY_FILE_REQUEST_COMPRESSED_TRAFFIC` flag.
    ///
    /// Emitted once per file at the start of the per-file copy when
    /// the destination is a UNC path on Windows. **The flag is a
    /// request, not a confirmation**: the SMB 3.1.1 server
    /// independently decides per-share whether to compress the
    /// session, and the kernel does not surface the negotiation
    /// outcome to user mode. So this event indicates that the
    /// optimistic flag-pass happened, not that the wire is actually
    /// compressed. UIs should label the badge accordingly (e.g.
    /// "🗜 SMB compression requested" — the localized
    /// `smb-compress-badge` Fluent string captures this nuance).
    ///
    /// `algo` is the stable wire string for the negotiated chained-
    /// compression algorithm (`"xpress-lz77"` / `"xpress-huffman"` /
    /// `"lznt1"`), or `"unknown"` when the kernel did not surface
    /// the negotiated algorithm — `"unknown"` is the shipping value
    /// on every host today.
    SmbCompressionActive {
        /// Stable wire string for the algorithm — see the variant
        /// docstring.
        algo: &'static str,
    },
}

/// Why the engine refused to resume a partial copy and fell back to
/// a fresh-start truncate+rewrite. Carried by
/// [`CopyEvent::ResumeAborted`]. Each variant has a stable
/// wire-string surface via [`Self::as_str`] — older log scrapers
/// that compared the previous `&'static str` field continue to work
/// on the string the variant returns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ResumeAbortReason {
    /// Journal said `AlreadyComplete` but `dst.len()` no longer
    /// matched the recorded total. Wire string:
    /// `"dst-length-mismatch"`.
    DstLengthMismatch,
    /// Read-back of the existing destination prefix failed at the
    /// OS level (permission, sharing violation, transient EIO).
    /// Wire string: `"dst-read-failed"`.
    DstReadFailed,
    /// Journal said `AlreadyComplete` *and* dst.len() matched, but
    /// the full-file re-hash did not match the recorded final
    /// digest. Wire string: `"complete-hash-mismatch"`.
    CompleteHashMismatch,
    /// Journal said `Resume { offset, .. }` but the on-disk
    /// destination was shorter than the journal believed.
    /// Wire string: `"dst-shrunk"`.
    DstShrunk,
    /// Journal said `Resume { offset, src_hash_at_offset }` but the
    /// re-hash of the existing destination's first `offset` bytes
    /// did not match. Wire string: `"prefix-hash-mismatch"`.
    PrefixHashMismatch,
    /// The user asked for post-copy verify with a non-BLAKE3
    /// algorithm; the partial source-side hasher state would not
    /// match the journal's BLAKE3 prefix. Wire string:
    /// `"verify-incompatible"`. The UI explanation: "the active
    /// verify algorithm cannot resume from the journal — the partial
    /// transfer was discarded and the file is being re-copied from
    /// the start".
    VerifyIncompatible,
    /// The source is not the file the crashed run was copying: its bytes
    /// no longer hash to what the journal recorded (edited since the
    /// crash). Wire string: `"source-changed"`.
    SourceChanged,
}

impl ResumeAbortReason {
    /// Stable wire string, matching the strings the pre-Phase-38
    /// `&'static str` shape returned. Useful for log lines, JSON
    /// emit, and UI fluent keys.
    pub const fn as_str(&self) -> &'static str {
        match self {
            ResumeAbortReason::DstLengthMismatch => "dst-length-mismatch",
            ResumeAbortReason::DstReadFailed => "dst-read-failed",
            ResumeAbortReason::CompleteHashMismatch => "complete-hash-mismatch",
            ResumeAbortReason::DstShrunk => "dst-shrunk",
            ResumeAbortReason::PrefixHashMismatch => "prefix-hash-mismatch",
            ResumeAbortReason::VerifyIncompatible => "verify-incompatible",
            ResumeAbortReason::SourceChanged => "source-changed",
        }
    }
}

impl Clone for CopyEvent {
    fn clone(&self) -> Self {
        match self {
            CopyEvent::Started {
                src,
                dst,
                total_bytes,
            } => CopyEvent::Started {
                src: src.clone(),
                dst: dst.clone(),
                total_bytes: *total_bytes,
            },
            CopyEvent::Progress {
                bytes,
                total,
                rate_bps,
            } => CopyEvent::Progress {
                bytes: *bytes,
                total: *total,
                rate_bps: *rate_bps,
            },
            CopyEvent::Paused => CopyEvent::Paused,
            CopyEvent::Resumed => CopyEvent::Resumed,
            CopyEvent::Completed {
                src,
                bytes,
                duration,
                rate_bps,
            } => CopyEvent::Completed {
                src: src.clone(),
                bytes: *bytes,
                duration: *duration,
                rate_bps: *rate_bps,
            },
            CopyEvent::Failed { err } => CopyEvent::Failed { err: err.clone() },
            CopyEvent::SourceChanged {
                src,
                detail,
                recopying,
            } => CopyEvent::SourceChanged {
                src: src.clone(),
                detail: detail.clone(),
                recopying: *recopying,
            },
            CopyEvent::VerifyStarted {
                src,
                algorithm,
                total_bytes,
            } => CopyEvent::VerifyStarted {
                src: src.clone(),
                algorithm,
                total_bytes: *total_bytes,
            },
            CopyEvent::VerifyProgress {
                src,
                bytes,
                total,
                rate_bps,
            } => CopyEvent::VerifyProgress {
                src: src.clone(),
                bytes: *bytes,
                total: *total,
                rate_bps: *rate_bps,
            },
            CopyEvent::VerifyCompleted {
                src,
                algorithm,
                src_hex,
                dst_hex,
                duration,
            } => CopyEvent::VerifyCompleted {
                src: src.clone(),
                algorithm,
                src_hex: src_hex.clone(),
                dst_hex: dst_hex.clone(),
                duration: *duration,
            },
            CopyEvent::VerifyFailed {
                algorithm,
                src_hex,
                dst_hex,
            } => CopyEvent::VerifyFailed {
                algorithm,
                src_hex: src_hex.clone(),
                dst_hex: dst_hex.clone(),
            },
            CopyEvent::TreeEnumerating {
                files_so_far,
                bytes_so_far,
            } => CopyEvent::TreeEnumerating {
                files_so_far: *files_so_far,
                bytes_so_far: *bytes_so_far,
            },
            CopyEvent::TreeStarted {
                root_src,
                root_dst,
                total_files,
                total_bytes,
            } => CopyEvent::TreeStarted {
                root_src: root_src.clone(),
                root_dst: root_dst.clone(),
                total_files: *total_files,
                total_bytes: *total_bytes,
            },
            CopyEvent::TreeProgress {
                files_done,
                files_total,
                bytes_done,
                bytes_total,
                rate_bps,
            } => CopyEvent::TreeProgress {
                files_done: *files_done,
                files_total: *files_total,
                bytes_done: *bytes_done,
                bytes_total: *bytes_total,
                rate_bps: *rate_bps,
            },
            CopyEvent::TreeCompleted {
                files,
                bytes,
                duration,
                rate_bps,
            } => CopyEvent::TreeCompleted {
                files: *files,
                bytes: *bytes,
                duration: *duration,
                rate_bps: *rate_bps,
            },
            // Collision carries a oneshot sender; it can't be cloned.
            // Broadcast subscribers only see a placeholder.
            CopyEvent::Collision(_) => CopyEvent::Collision(Collision::placeholder_for_clone()),
            CopyEvent::FileError { err } => CopyEvent::FileError { err: err.clone() },
            // ErrorPrompt carries a oneshot sender; same pattern as
            // Collision — broadcast subscribers see a placeholder.
            CopyEvent::ErrorPrompt(_) => {
                CopyEvent::ErrorPrompt(ErrorPrompt::placeholder_for_clone())
            }
            CopyEvent::SnapshotCreated {
                kind,
                original,
                snap_mount,
            } => CopyEvent::SnapshotCreated {
                kind,
                original: original.clone(),
                snap_mount: snap_mount.clone(),
            },
            CopyEvent::ResumeAborted { reason, offset } => CopyEvent::ResumeAborted {
                reason: *reason,
                offset: *offset,
            },
            CopyEvent::SparsenessNotSupported { dst_fs } => {
                CopyEvent::SparsenessNotSupported { dst_fs }
            }
            CopyEvent::SourceFoldersKept { root, folders } => CopyEvent::SourceFoldersKept {
                root: root.clone(),
                folders: *folders,
            },
            CopyEvent::MetaTranslatedToAppleDouble { ext } => {
                CopyEvent::MetaTranslatedToAppleDouble { ext: ext.clone() }
            }
            CopyEvent::ChunkStoreSavings { savings_bytes } => CopyEvent::ChunkStoreSavings {
                savings_bytes: *savings_bytes,
            },
            CopyEvent::UnicodeRenormalized { from, to } => CopyEvent::UnicodeRenormalized {
                from: from.clone(),
                to: to.clone(),
            },
            CopyEvent::CompressionSavings { ratio, bytes_saved } => CopyEvent::CompressionSavings {
                ratio: *ratio,
                bytes_saved: *bytes_saved,
            },
            CopyEvent::SmbCompressionActive { algo } => CopyEvent::SmbCompressionActive { algo },
        }
    }
}

/// Final success record returned by `copy_file` and `move_file`.
#[derive(Debug, Clone)]
pub struct CopyReport {
    /// Source path that was copied.
    pub src: PathBuf,
    /// Destination path the bytes landed at.
    pub dst: PathBuf,
    /// Total bytes copied (== source size on success).
    pub bytes: u64,
    /// Wall-clock duration end-to-end including verify (if any).
    pub duration: Duration,
    /// Average throughput across the copy, bytes per second.
    pub rate_bps: u64,
    /// FFM-M23 — `Some(detail)` when the source-stability guard saw
    /// the source rewritten during the read pass, carrying the
    /// human-readable summary of what differed. `None` means the
    /// source held still, or the guard was `Off`.
    ///
    /// A **move must never unlink a source this is set on**: the
    /// destination is internally inconsistent (head from the old
    /// contents, tail from the new), so the source is the only
    /// coherent copy of the file left. Callers that delete or trash a
    /// source after a successful copy have to consult this first.
    pub source_changed: Option<String>,
}

/// Final success record returned by `copy_tree` and `move_tree`.
#[derive(Debug, Clone)]
pub struct TreeReport {
    /// Source tree root.
    pub root_src: PathBuf,
    /// Destination tree root.
    pub root_dst: PathBuf,
    /// Total files successfully copied.
    pub files: u64,
    /// Total bytes copied across all files.
    pub bytes: u64,
    /// Wall-clock duration of the whole tree copy.
    pub duration: Duration,
    /// Average throughput across the whole tree, bytes per second.
    pub rate_bps: u64,
    /// Files the caller asked us to skip (via collision policy).
    pub skipped: u64,
    /// Files that failed their per-file copy and were recorded via
    /// `FileError` (policy = `Skip` / exhausted `RetryN`). Zero when
    /// `on_error` is `Abort` — that path bails before the counter
    /// can tick.
    pub errored: u64,
    /// FFM-M23 — how many files the source-stability guard saw change
    /// underneath the copy. Non-zero means at least one destination
    /// file is internally inconsistent.
    ///
    /// [`crate::tree::move_tree`] refuses to delete the source tree
    /// when this is non-zero: it cannot tell the deletion walker which
    /// individual files were torn, so it keeps all of them and
    /// degrades the move to a copy rather than destroy the only
    /// coherent copy of any one of them.
    pub source_changed: u64,
}

/// Destination-already-exists prompt. Consumers reply on the enclosed
/// oneshot to resolve. If the sender is dropped without replying, the
/// engine treats the collision as a Skip.
#[derive(Debug)]
pub struct Collision {
    /// Source path the engine was about to copy.
    pub src: PathBuf,
    /// Destination path that already exists.
    pub dst: PathBuf,
    /// Reply channel. `None` only on cloned placeholders — cloned
    /// events can't drive the engine forward, so a subscriber that
    /// saw the clone must also be attached to the original mpsc to
    /// actually resolve the collision.
    pub resolver: Option<oneshot::Sender<CollisionResolution>>,
}

impl Collision {
    pub(crate) fn new(
        src: PathBuf,
        dst: PathBuf,
        resolver: oneshot::Sender<CollisionResolution>,
    ) -> Self {
        Self {
            src,
            dst,
            resolver: Some(resolver),
        }
    }

    fn placeholder_for_clone() -> Self {
        Self {
            src: PathBuf::new(),
            dst: PathBuf::new(),
            resolver: None,
        }
    }

    /// Resolve the collision. Consumes the oneshot. No-op on a cloned
    /// placeholder.
    pub fn resolve(mut self, resolution: CollisionResolution) {
        if let Some(tx) = self.resolver.take() {
            let _ = tx.send(resolution);
        }
    }
}

/// Decision returned by the collision prompter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CollisionResolution {
    /// Skip this file; the rest of the tree continues.
    Skip,
    /// Overwrite the existing destination with the source bytes.
    Overwrite,
    /// Use this final filename instead (no directory component; stays
    /// in the same parent as the original destination).
    Rename(String),
    /// Abort the whole tree operation.
    Abort,
}

/// Interactive error prompt (Phase 8). Emitted when
/// `TreeOptions::on_error == Ask` and a per-file copy fails.
/// Consumers reply on the `resolver` oneshot; dropping it without
/// a reply is equivalent to `ErrorAction::Skip`.
#[derive(Debug)]
pub struct ErrorPrompt {
    /// Typed detail for the file the engine just failed on.
    pub err: CopyError,
    /// Reply channel. `None` only on cloned placeholders — broadcast
    /// subscribers can't drive the engine forward.
    pub resolver: Option<oneshot::Sender<ErrorAction>>,
}

impl ErrorPrompt {
    pub(crate) fn new(err: CopyError, resolver: oneshot::Sender<ErrorAction>) -> Self {
        Self {
            err,
            resolver: Some(resolver),
        }
    }

    fn placeholder_for_clone() -> Self {
        // A placeholder carries a zeroed error; consumers that see a
        // cloned ErrorPrompt can't act on it anyway (no resolver).
        Self {
            err: CopyError {
                kind: crate::error::CopyErrorKind::IoOther,
                src: PathBuf::new(),
                dst: PathBuf::new(),
                raw_os_error: None,
                message: String::new(),
            },
            resolver: None,
        }
    }

    /// Resolve the prompt. Consumes the oneshot. No-op on a cloned
    /// placeholder.
    pub fn resolve(mut self, action: ErrorAction) {
        if let Some(tx) = self.resolver.take() {
            let _ = tx.send(action);
        }
    }
}
