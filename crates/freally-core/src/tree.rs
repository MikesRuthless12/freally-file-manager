//! Tree-level copy and move.
//!
//! `copy_tree` runs a streaming walker + dispatcher: a background
//! task feeds `Entry` items into a bounded channel as `walkdir`
//! yields them, while a dispatcher pulls entries off the channel
//! and processes them — directories are created at the destination
//! inline, files are handed off to a concurrency-limited worker
//! pool. The two phases overlap: copies start as soon as the first
//! directory has been seen, and the engine never holds the whole
//! tree in memory. Tree size is bounded only by the destination
//! volume, not by RAM — a 100 M-file / 2 PB source is the same
//! workload as a 10-file one, just longer.
//!
//! `move_tree` tries an atomic `rename` first; on cross-device
//! failure it falls back to `copy_tree` + a streaming, bottom-up
//! source-deletion walk.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use filetime::FileTime;
use tokio::sync::{Semaphore, mpsc, oneshot};
use tokio::task::JoinSet;

use crate::collision::{self, Decision};
use crate::control::CopyControl;
use crate::engine::copy_file;
use crate::error::{CopyError, CopyErrorKind};
use crate::event::{CopyEvent, ErrorPrompt, TreeReport};
use crate::filter::CompiledFilters;
use crate::options::{ErrorAction, ErrorPolicy, MoveOptions, TreeOptions};
use crate::safety::validate_path_no_traversal;

/// Copy `src_dir` into `dst_dir`, preserving structure.
///
/// `src_dir` must be an existing directory. `dst_dir` is created if it
/// doesn't exist; existing files inside it follow `opts.collision`.
pub async fn copy_tree(
    src_dir: &Path,
    dst_dir: &Path,
    opts: TreeOptions,
    ctrl: CopyControl,
    events: mpsc::Sender<CopyEvent>,
) -> Result<TreeReport, CopyError> {
    copy_tree_inner(src_dir, dst_dir, opts, ctrl, events, false).await
}

/// One file copied as a tree copies each of its files: a file already at
/// `dst` is answered by `collision` first (skipped, kept beside, asked,
/// or replaced). `Ok(None)` when it was skipped. A single-file job used
/// `copy_file` straight, which replaced an existing file unasked (the RC
/// review, 2026-11-18).
pub async fn copy_file_resolving(
    src: &Path,
    dst: &Path,
    collision: &collision::CollisionPolicy,
    opts: crate::options::CopyOptions,
    ctrl: CopyControl,
    events: mpsc::Sender<CopyEvent>,
) -> Result<Option<crate::event::CopyReport>, CopyError> {
    let dst = &crate::engine::fit_destination(dst.to_path_buf(), &opts);
    match collision::resolve(collision, src, dst, &events, &ctrl).await {
        Decision::Skip => Ok(None),
        Decision::Abort => Err(CopyError::cancelled(src, dst)),
        Decision::Write(target) => copy_file(src, &target, opts, ctrl, events).await.map(Some),
    }
}

/// Move a single file. Tries `rename` first, falls back to
/// copy-then-delete on EXDEV (or any rename failure when
/// `opts.strict_rename == false`).
pub async fn move_file(
    src: &Path,
    dst: &Path,
    opts: MoveOptions,
    ctrl: CopyControl,
    events: mpsc::Sender<CopyEvent>,
) -> Result<crate::event::CopyReport, CopyError> {
    // Phase 17a — lexical path-safety guard. Rename is atomic, so
    // there's no partial state to unwind on rejection; we just
    // refuse up front.
    if let Err(e) = validate_path_no_traversal(src) {
        return Err(CopyError::path_escape(src, dst, e));
    }
    if let Err(e) = validate_path_no_traversal(dst) {
        return Err(CopyError::path_escape(src, dst, e));
    }
    // A file already there is answered by the job's clash policy first: a
    // rename replaces its target unasked (the RC review, 2026-11-18).
    let policy = opts
        .tree
        .as_ref()
        .map(|t| t.collision.clone())
        .unwrap_or_else(|| TreeOptions::default().collision);
    let dst = &crate::engine::fit_destination(dst.to_path_buf(), &opts.copy);
    let target = match collision::resolve(&policy, src, dst, &events, &ctrl).await {
        Decision::Write(target) => target,
        Decision::Abort => return Err(CopyError::cancelled(src, dst)),
        Decision::Skip => {
            // Skipped: nothing moved, the source stays where it is.
            return Ok(crate::event::CopyReport {
                src: src.to_path_buf(),
                dst: dst.to_path_buf(),
                bytes: 0,
                duration: Duration::ZERO,
                rate_bps: 0,
                source_changed: None,
            });
        }
    };
    let dst = target.as_path();
    // A destination the job refuses as too long is refused before
    // anything moves.
    if crate::engine::refuses_as_too_long(dst, &opts.copy) {
        let len = crate::translate::path_utf16_len(dst);
        return Err(CopyError::path_too_long(src, dst, len));
    }
    // Fast path: atomic rename, where the job allows one (`may_rename`).
    let renamed = if may_rename(dst, &opts.copy).await {
        Some(tokio::fs::rename(src, dst).await)
    } else {
        None
    };
    match renamed {
        None => {}
        Some(Ok(())) => {
            let meta = tokio::fs::metadata(dst).await.ok();
            let bytes = meta.as_ref().map(|m| m.len()).unwrap_or(0);
            let report = crate::event::CopyReport {
                src: src.to_path_buf(),
                dst: dst.to_path_buf(),
                bytes,
                duration: Duration::ZERO,
                rate_bps: 0,
                // An atomic rename never reads the source, so there is
                // no read window for it to change underneath.
                source_changed: None,
            };
            let _ = events
                .send(CopyEvent::Completed {
                    src: report.src.clone(),
                    bytes,
                    duration: Duration::ZERO,
                    rate_bps: 0,
                })
                .await;
            return Ok(report);
        }
        // Strict, or an error other than CrossesDevices (e.g. the
        // destination exists): propagate the IO error rather than
        // silently falling back.
        Some(Err(e)) if opts.strict_rename || !is_cross_device(&e) => {
            return Err(CopyError::from_io(src, dst, e));
        }
        // Across drives: the copy below.
        Some(Err(_)) => {}
    }

    // Slow path: copy + delete.
    let report = copy_file(src, dst, opts.copy.clone(), ctrl.clone(), events.clone()).await?;
    if ctrl.is_cancelled() {
        return Err(CopyError::cancelled(src, dst));
    }
    // FFM-M23 — the source-stability guard detected that something
    // rewrote the source while we were reading it, so the destination
    // is internally inconsistent: its head came from the old contents
    // and its tail from the new. Under the default `Warn` policy that
    // still returns `Ok`, and unlinking here would destroy the only
    // coherent copy of the file that exists. Degrade the move to a
    // copy and hand the verdict back to the caller, which reports it.
    if report.source_changed.is_some() {
        return Ok(report);
    }
    if let Err(e) = tokio::fs::remove_file(src).await {
        return Err(CopyError::from_io(src, dst, e));
    }
    Ok(report)
}

/// After a tree moved by one atomic rename: report every file it moved,
/// as a copy does (`TreeStarted` with the totals, then each file's
/// `Started` and `Completed`, from where it was to where it is now), so
/// the caller's history holds a row per file (what Undo moves back) and
/// the job's counts are true. Returns the files and bytes.
///
/// Found by the app leg (2026-11-17): the rename reported 0 files, so a
/// folder moved on one volume had no file rows in history and nothing to
/// undo. The walk reads metadata only, from the tree's new place; the
/// files themselves were never read and are not now.
async fn report_renamed_tree(
    src_dir: &Path,
    dst_dir: &Path,
    events: &mpsc::Sender<CopyEvent>,
) -> (u64, u64) {
    let root = dst_dir.to_path_buf();
    let moved: Vec<(PathBuf, u64)> = tokio::task::spawn_blocking(move || {
        walkdir::WalkDir::new(&root)
            .follow_links(false)
            .into_iter()
            .filter_map(Result::ok)
            .filter(|e| e.file_type().is_file())
            .filter_map(|e| {
                let size = e.metadata().ok()?.len();
                let rel = e.path().strip_prefix(&root).ok()?.to_path_buf();
                Some((rel, size))
            })
            .collect()
    })
    .await
    .unwrap_or_default();
    let files = moved.len() as u64;
    let bytes = moved.iter().map(|(_, size)| size).sum();
    let _ = events
        .send(CopyEvent::TreeStarted {
            root_src: src_dir.to_path_buf(),
            root_dst: dst_dir.to_path_buf(),
            total_files: files,
            total_bytes: bytes,
        })
        .await;
    for (rel, size) in moved {
        let src = src_dir.join(&rel);
        let _ = events
            .send(CopyEvent::Started {
                src: src.clone(),
                dst: dst_dir.join(&rel),
                total_bytes: size,
            })
            .await;
        let _ = events
            .send(CopyEvent::Completed {
                src,
                bytes: size,
                duration: Duration::ZERO,
                rate_bps: 0,
            })
            .await;
    }
    (files, bytes)
}

/// Move `src_dir` to `dst_dir`: one rename when nothing is at the
/// destination yet; otherwise (a folder already there, or another drive)
/// file by file, each answered by the job's [`MoveOptions::tree`] choices,
/// so only what was really moved leaves its source.
pub async fn move_tree(
    src_dir: &Path,
    dst_dir: &Path,
    opts: MoveOptions,
    ctrl: CopyControl,
    events: mpsc::Sender<CopyEvent>,
) -> Result<TreeReport, CopyError> {
    // Phase 17a — lexical path-safety guard; see `move_file` rationale.
    if let Err(e) = validate_path_no_traversal(src_dir) {
        return Err(CopyError::path_escape(src_dir, dst_dir, e));
    }
    if let Err(e) = validate_path_no_traversal(dst_dir) {
        return Err(CopyError::path_escape(src_dir, dst_dir, e));
    }
    refuse_into_itself(src_dir, dst_dir)?;
    // One rename moves the whole tree when nothing is at the destination
    // yet. A folder already there is merged file by file instead (a
    // folder rename refuses an existing target).
    let dst_taken = tokio::fs::symlink_metadata(dst_dir).await.is_ok();
    if dst_taken && opts.strict_rename {
        return Err(CopyError::from_io(
            src_dir,
            dst_dir,
            std::io::Error::from(std::io::ErrorKind::AlreadyExists),
        ));
    }
    if !dst_taken && may_rename(dst_dir, &opts.copy).await {
        let renamed_at = Instant::now();
        match tokio::fs::rename(src_dir, dst_dir).await {
            Ok(()) => {
                let (files, bytes) = report_renamed_tree(src_dir, dst_dir, &events).await;
                let duration = renamed_at.elapsed();
                let report = TreeReport {
                    root_src: src_dir.to_path_buf(),
                    root_dst: dst_dir.to_path_buf(),
                    files,
                    bytes,
                    duration,
                    rate_bps: rate_bps(bytes, duration),
                    skipped: 0,
                    errored: 0,
                    // An atomic rename never reads the sources, so there
                    // is no read window for them to change underneath.
                    source_changed: 0,
                };
                let _ = events
                    .send(CopyEvent::TreeCompleted {
                        files,
                        bytes,
                        duration,
                        rate_bps: report.rate_bps,
                    })
                    .await;
                return Ok(report);
            }
            Err(e) => {
                if opts.strict_rename || !is_cross_device(&e) {
                    return Err(CopyError::from_io(src_dir, dst_dir, e));
                }
            }
        }
    }

    // File by file (into a folder already there, or across drives): each
    // file is moved on its own (`move_one`), answered by the job's own
    // choices (clash, errors, filters, concurrency). Only a file really
    // moved leaves its source: a skipped clash, a failed file, a torn copy
    // or one the filters leave out keeps it (found 2026-11-18: this path
    // copied the tree and then deleted the whole source, by the default
    // clash policy).
    let tree_opts = match opts.tree.clone() {
        Some(tree) => TreeOptions {
            file: opts.copy.clone(),
            ..tree
        },
        None => TreeOptions {
            file: opts.copy.clone(),
            ..TreeOptions::default()
        },
    };
    let result = copy_tree_inner(
        src_dir,
        dst_dir,
        tree_opts,
        ctrl.clone(),
        events.clone(),
        true,
    )
    .await;
    let report = result?;
    if ctrl.is_cancelled() {
        return Err(CopyError::cancelled(src_dir, dst_dir));
    }
    // Only after a whole move: a failed or cancelled one never reached
    // some folders (empty from the start, never made at the destination),
    // and removing every empty source folder lost them (Gemini's review,
    // B-88). What a stopped move emptied stays, empty, and nothing is lost.
    if dst_taken {
        // A merge leaves the source folders it emptied, and says so:
        // Apple's US 8,694,550 (to about 2031-03-09) claims a merge that
        // ends by deleting the emptied source folder (the owner's choice,
        // 2026-12-07; `docs/legal/decisions-2026-12-06.md`, record 2).
        // ⚠ Nor may a merge ever rename a source subfolder missing at the
        // destination whole: that is the claim's other branch.
        let folders = folders_without_files(src_dir).await;
        if folders > 0 {
            let _ = events
                .send(CopyEvent::SourceFoldersKept {
                    root: src_dir.to_path_buf(),
                    folders,
                })
                .await;
        }
    } else {
        // The job made the destination: nothing was merged into.
        remove_emptied_dirs(src_dir).await;
    }
    Ok(report)
}

/// How many folders under `root`, itself included, hold no file at any
/// depth (links never followed).
async fn folders_without_files(root: &Path) -> u64 {
    let root = root.to_path_buf();
    tokio::task::spawn_blocking(move || {
        let mut folders = Vec::new();
        let mut holding = std::collections::HashSet::new();
        for entry in walkdir::WalkDir::new(&root)
            .follow_root_links(false)
            .into_iter()
            .flatten()
        {
            if entry.file_type().is_dir() {
                folders.push(entry.into_path());
            } else {
                let mut up = entry.path().parent();
                while let Some(folder) = up {
                    if !holding.insert(folder.to_path_buf()) || folder == root {
                        break;
                    }
                    up = folder.parent();
                }
            }
        }
        folders.iter().filter(|f| !holding.contains(*f)).count() as u64
    })
    .await
    .unwrap_or(0)
}

/// One file of a move: renamed where it can be (the same drive: nothing is
/// read), else copied and then its own source removed, only once the copy
/// is whole and its source did not change under the read (a torn copy
/// keeps its source).
async fn move_one(
    src: &Path,
    dst: &Path,
    opts_file: &crate::options::CopyOptions,
    ctrl: &CopyControl,
    events: &mpsc::Sender<CopyEvent>,
    policy: ErrorPolicy,
    tallies: TreeTallies<'_>,
) -> Result<FileOutcome, CopyError> {
    let size = tokio::fs::metadata(src).await.map(|m| m.len()).unwrap_or(0);
    // A destination the job refuses as too long is never renamed into:
    // the copy below refuses it, through the job's error choice.
    if !crate::engine::refuses_as_too_long(dst, opts_file)
        && may_rename(dst, opts_file).await
        && tokio::fs::rename(src, dst).await.is_ok()
    {
        let _ = events
            .send(CopyEvent::Started {
                src: src.to_path_buf(),
                dst: dst.to_path_buf(),
                total_bytes: size,
            })
            .await;
        let _ = events
            .send(CopyEvent::Completed {
                src: src.to_path_buf(),
                bytes: size,
                duration: Duration::ZERO,
                rate_bps: 0,
            })
            .await;
        return Ok(FileOutcome::Done(size));
    }
    let outcome =
        attempt_copy_with_policy(src, dst, opts_file, ctrl, events, policy, tallies).await?;
    if let FileOutcome::Done(_) = outcome
        && let Err(e) = tokio::fs::remove_file(src).await
    {
        // Copied, but the source could not go: said, and it stays.
        record_file_error(CopyError::from_io(src, dst, e), events, tallies.errored).await;
    }
    Ok(outcome)
}

/// Whether a move may take the fast rename onto `dst`. A rename reads
/// nothing and replaces in place, so it skipped what a copy does: the job's
/// provenance manifest never heard of the file, and a file it replaced was
/// never versioned. Those moves go the copy's way, which does both
/// (Gemini's review, B-88).
async fn may_rename(dst: &Path, opts: &crate::options::CopyOptions) -> bool {
    if opts.provenance.is_some() {
        return false;
    }
    let versioned = opts.versioning.enabled && opts.versioning_sink.is_some();
    !(versioned && tokio::fs::symlink_metadata(dst).await.is_ok())
}

/// The source's folders a move emptied, deepest first. A folder still
/// holding anything (a kept file, one the filters left out) stays; links
/// are never followed.
async fn remove_emptied_dirs(root: &Path) {
    let root = root.to_path_buf();
    let _ = tokio::task::spawn_blocking(move || {
        for entry in walkdir::WalkDir::new(&root)
            .follow_root_links(false)
            .contents_first(true)
            .into_iter()
            .flatten()
        {
            if entry.file_type().is_dir() {
                let _ = std::fs::remove_dir(entry.path());
            }
        }
    })
    .await;
}

#[cfg(unix)]
fn is_cross_device(e: &std::io::Error) -> bool {
    // EXDEV = 18 on Linux, macOS, BSD. Also expose CrossesDevices on
    // recent Rust.
    matches!(e.raw_os_error(), Some(18))
        || e.kind().to_string().eq_ignore_ascii_case("crosses devices")
}

#[cfg(windows)]
fn is_cross_device(e: &std::io::Error) -> bool {
    // ERROR_NOT_SAME_DEVICE = 17. Rust's CrossesDevices kind is also
    // mapped on recent toolchains.
    matches!(e.raw_os_error(), Some(17))
        || e.kind().to_string().eq_ignore_ascii_case("crosses devices")
}

#[cfg(not(any(unix, windows)))]
fn is_cross_device(e: &std::io::Error) -> bool {
    e.kind().to_string().eq_ignore_ascii_case("crosses devices")
}

// ---------- internals ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EntryKind {
    Dir,
    File,
    Symlink,
}

#[derive(Debug, Clone)]
struct Entry {
    src: PathBuf,
    /// Path relative to `src_dir`.
    rel: PathBuf,
    kind: EntryKind,
}

#[derive(Debug, Default)]
struct Plan {
    entries: Vec<Entry>,
    total_files: u64,
    total_bytes: u64,
}

/// `path` as the file system knows it (case, links and `.` settled), when
/// it does not exist yet: its nearest existing folder settled, the rest
/// joined on as written.
fn settled(path: &Path) -> Option<PathBuf> {
    let mut existing = path;
    let mut rest = Vec::new();
    loop {
        if let Ok(real) = std::fs::canonicalize(existing) {
            return Some(rest.iter().rev().fold(real, |p, part| p.join(part)));
        }
        rest.push(existing.file_name()?);
        existing = existing.parent()?;
    }
}

/// A folder is never copied or moved into itself: the destination the
/// source itself, or inside it, is refused before anything is written
/// (the RC review, 2026-11-18). Explorer refuses that drop; with Freally
/// as the copy handler it came here, and the tree walk, which reads each
/// folder as it reaches it, copied into the copy it was making.
fn refuse_into_itself(src: &Path, dst: &Path) -> Result<(), CopyError> {
    let (Some(src_real), Some(dst_real)) = (settled(src), settled(dst)) else {
        return Ok(());
    };
    if dst_real.starts_with(&src_real) {
        return Err(CopyError {
            kind: CopyErrorKind::IoOther,
            src: src.to_path_buf(),
            dst: dst.to_path_buf(),
            raw_os_error: None,
            message: "the destination is inside the folder being copied: a folder \
                      cannot be copied or moved into itself"
                .to_string(),
        });
    }
    Ok(())
}

async fn copy_tree_inner(
    src_dir: &Path,
    dst_dir: &Path,
    opts: TreeOptions,
    ctrl: CopyControl,
    events: mpsc::Sender<CopyEvent>,
    // A move, file by file: each file moved (see [`move_one`]) rather than
    // copied, so only what was really moved leaves its source.
    moving: bool,
) -> Result<TreeReport, CopyError> {
    let src_root = src_dir.to_path_buf();
    let dst_root = dst_dir.to_path_buf();

    // Phase 17a — lexical path-safety guard. `copy_file` runs the
    // same check per-file, but catching a traversal attempt at the
    // tree root short-circuits the walker before it can emit any
    // TreeStarted event on a rigged path.
    if let Err(e) = validate_path_no_traversal(&src_root) {
        return Err(CopyError::path_escape(&src_root, &dst_root, e));
    }
    if let Err(e) = validate_path_no_traversal(&dst_root) {
        return Err(CopyError::path_escape(&src_root, &dst_root, e));
    }
    refuse_into_itself(&src_root, &dst_root)?;

    // Validate source. `metadata` follows links, so a symlinked root
    // passes `is_dir()` — check the link itself separately below.
    let src_meta = tokio::fs::metadata(&src_root)
        .await
        .map_err(|e| CopyError::from_io(&src_root, &dst_root, e))?;
    if !src_meta.is_dir() {
        return Err(CopyError {
            kind: CopyErrorKind::IoOther,
            src: src_root.clone(),
            dst: dst_root.clone(),
            raw_os_error: None,
            message: "copy_tree source is not a directory".to_string(),
        });
    }
    // A symlinked / junctioned root with root-following disabled must be
    // refused *explicitly*, never walked.
    //
    // walkdir defaults `follow_root_links` to true, so `follow_links(false)`
    // alone let a junction root be descended into and its target copied
    // out-of-tree. Setting it to false stops that — but then the walk
    // yields only the root entry, which the enumerator discards, and the
    // job reports `files: 0` as a SUCCESS. Worse, `move_tree`'s delete
    // half would then run against a source the copy half never read.
    // A loud error is the only honest outcome here.
    if !opts.follow_symlinks_in_tree {
        let link_meta = tokio::fs::symlink_metadata(&src_root)
            .await
            .map_err(|e| CopyError::from_io(&src_root, &dst_root, e))?;
        if link_meta.file_type().is_symlink() {
            return Err(CopyError {
                kind: CopyErrorKind::IoOther,
                src: src_root.clone(),
                dst: dst_root.clone(),
                raw_os_error: None,
                message: "copy_tree source root is a symlink or junction; \
                          enable follow-symlinks to copy what it points at, \
                          or select the target directory itself"
                    .to_string(),
            });
        }
    }

    // Ensure destination root exists.
    if let Err(e) = tokio::fs::create_dir_all(&dst_root).await {
        let err = CopyError::from_io(&src_root, &dst_root, e);
        let _ = events.send(CopyEvent::Failed { err: err.clone() }).await;
        return Err(err);
    }

    // TreeStarted fires with zeros — with streaming enumeration we
    // don't know the final totals until the walker finishes. The
    // TreeEnumerating + TreeProgress events grow the UI's
    // denominator as discovery continues.
    let _ = events
        .send(CopyEvent::TreeStarted {
            root_src: src_root.clone(),
            root_dst: dst_root.clone(),
            total_files: 0,
            total_bytes: 0,
        })
        .await;

    let started = Instant::now();
    let bytes_done = Arc::new(AtomicU64::new(0));
    let files_done = Arc::new(AtomicU64::new(0));
    let skipped = Arc::new(AtomicU64::new(0));
    let errored = Arc::new(AtomicU64::new(0));
    let source_changed = Arc::new(AtomicU64::new(0));
    // Growing denominator. Each chunk received from the walker adds
    // its own `total_files` / `total_bytes` into these counters;
    // per-file TreeProgress events read them as the "total so far".
    let files_total_so_far = Arc::new(AtomicU64::new(0));
    let bytes_total_so_far = Arc::new(AtomicU64::new(0));

    let on_error = opts.clamped_on_error();
    let semaphore = Arc::new(Semaphore::new(opts.clamped_concurrency()));
    let mut set: JoinSet<Result<FileOutcome, CopyError>> = JoinSet::new();

    // Dir accumulator for preserve_directory_times — we only remember
    // (src, dst) pairs, not whole Entry objects. Cheap enough to
    // keep for any realistic tree (10 M dirs × ~200 B = 2 GB only
    // at the extreme end; default walks stay well under that).
    let mut all_dirs: Vec<(PathBuf, PathBuf)> = Vec::new();

    // Compile Phase 14a filters up-front. A bad glob becomes an
    // IoOther error before we spawn the walker — no point walking a
    // tree we can't filter.
    let compiled_filters: Option<Arc<CompiledFilters>> = match &opts.filters {
        Some(set) if !set.is_empty() => match set.compile() {
            Ok(c) => Some(Arc::new(c)),
            Err(e) => {
                let err = CopyError {
                    kind: CopyErrorKind::IoOther,
                    src: src_root.clone(),
                    dst: dst_root.clone(),
                    raw_os_error: None,
                    message: e.to_string(),
                };
                let _ = events.send(CopyEvent::Failed { err: err.clone() }).await;
                return Err(err);
            }
        },
        _ => None,
    };

    // Spawn walker. Channel capacity 2 = one chunk can be in flight
    // while the dispatcher processes the previous one, modest
    // backpressure when the dispatcher falls behind.
    let (chunk_tx, mut chunk_rx) = mpsc::channel::<Plan>(2);
    let events_for_walker = events.clone();
    let follow_symlinks = opts.follow_symlinks_in_tree;
    let src_for_walker = src_root.clone();
    let filters_for_walker = compiled_filters.clone();
    let walker_handle = tokio::task::spawn_blocking(move || {
        enumerate_streaming(
            src_for_walker,
            follow_symlinks,
            filters_for_walker,
            chunk_tx,
            events_for_walker,
        )
    });

    // ⛔ The walk runs ahead of the copy, so the job's totals are whole
    // early. The dispatcher below waits for a copy permit before each file's
    // task (O-2), and while it held the walker's two-chunk channel the
    // totals grew with the copy: a copy's percent read 96 % of the first
    // chunk, then fell to 34 % when the rest was found (the app leg's
    // copy.verify-progress, 2026-12-03). A forwarder takes each chunk the
    // moment the walker sends it, counts its totals, and queues its entries:
    // small, with no task each, so O-2's saving stands. It stops when the
    // dispatcher lets go of the queue (an Abort), and the walker at its next
    // send.
    let (plan_tx, mut plan_rx) = mpsc::unbounded_channel::<Plan>();
    let forwarder = {
        let files_total = files_total_so_far.clone();
        let bytes_total = bytes_total_so_far.clone();
        tokio::spawn(async move {
            loop {
                tokio::select! {
                    chunk = chunk_rx.recv() => {
                        let Some(chunk) = chunk else { break };
                        files_total.fetch_add(chunk.total_files, Ordering::Relaxed);
                        bytes_total.fetch_add(chunk.total_bytes, Ordering::Relaxed);
                        if plan_tx.send(chunk).is_err() {
                            break;
                        }
                    }
                    () = plan_tx.closed() => break,
                }
            }
        })
    };

    let mut aborted = false;
    let mut first_error: Option<CopyError> = None;

    // Consume chunks as the walker produces them (through the forwarder).
    // Each file's own journal row: every file of a tree reported itself
    // as file 0, so their rows overwrote one another (Gemini's review, B-9).
    // From the caller's number on: a job of several items gives each item
    // numbers of its own (owner, 2026-12-02). Zero for a tree on its own.
    let mut next_journal_idx: u64 = opts.file.journal_file_idx;
    while let Some(chunk) = plan_rx.recv().await {
        if ctrl.is_cancelled() {
            break;
        }

        // Recreate this chunk's directories. Walkdir yields dirs
        // shallow-first within each chunk, so create_dir_all
        // (which no-ops on existing) lands in order.
        for entry in chunk.entries.iter().filter(|e| e.kind == EntryKind::Dir) {
            if ctrl.is_cancelled() {
                break;
            }
            let dst_path = dst_root.join(&entry.rel);
            if let Err(e) = tokio::fs::create_dir_all(&dst_path).await {
                let err = CopyError::from_io(&entry.src, &dst_path, e);
                if first_error.is_none() {
                    first_error = Some(err);
                }
                ctrl.cancel();
                break;
            }
            if opts.preserve_directory_times {
                all_dirs.push((entry.src.clone(), dst_path));
            }
        }

        // Spawn copies for file / symlink entries in this chunk.
        for entry in chunk
            .entries
            .into_iter()
            .filter(|e| e.kind != EntryKind::Dir)
        {
            // Reap what has finished, so an error or an Abort stops the
            // walk now rather than after it (Gemini's review, O-2).
            while let Some(joined) = set.try_join_next() {
                absorb(
                    joined,
                    &mut aborted,
                    &mut first_error,
                    &ctrl,
                    &src_root,
                    &dst_root,
                );
            }
            if ctrl.is_cancelled() {
                break;
            }
            // A permit before the task, so no more tasks are alive than
            // run: every file the walk found got a task first, all of them
            // waiting, and a million-file tree held a million (O-2).
            let Ok(permit) = semaphore.clone().acquire_owned().await else {
                first_error.get_or_insert_with(|| CopyError {
                    kind: CopyErrorKind::IoOther,
                    src: entry.src.clone(),
                    dst: dst_root.join(&entry.rel),
                    raw_os_error: None,
                    message: "tree copy semaphore closed".to_string(),
                });
                ctrl.cancel();
                break;
            };
            if ctrl.is_cancelled() {
                break;
            }
            let ctrl_task = ctrl.clone();
            let events_task = events.clone();
            let mut opts_file = opts.file.clone();
            opts_file.journal_file_idx = next_journal_idx;
            next_journal_idx += 1;
            // A file of the tree is opened following links only when the
            // tree is walked following them: one swapped for a link after
            // the walk was read through it, from outside the tree (Gemini's
            // review, S-27). Links the walk finds are recreated as links.
            opts_file.follow_symlinks = opts.follow_symlinks_in_tree;
            let collision = opts.collision.clone();
            let resume_since = opts.file.resume_since_ms;
            let src_root_task = src_root.clone();
            let dst_root_task = dst_root.clone();
            let bytes_done_task = bytes_done.clone();
            let files_done_task = files_done.clone();
            let skipped_task = skipped.clone();
            let errored_task = errored.clone();
            let source_changed_task = source_changed.clone();
            let files_total_task = files_total_so_far.clone();
            let bytes_total_task = bytes_total_so_far.clone();
            let on_error_task = on_error;

            set.spawn(async move {
                let dst_initial =
                    crate::engine::fit_destination(dst_root_task.join(&entry.rel), &opts_file);
                let decision = match resume_since {
                    Some(since)
                        if collision::left_by_crashed_run(&entry.src, &dst_initial, since)
                            .await =>
                    {
                        collision::Decision::Write(dst_initial.clone())
                    }
                    _ => {
                        collision::resolve(
                            &collision,
                            &entry.src,
                            &dst_initial,
                            &events_task,
                            &ctrl_task,
                        )
                        .await
                    }
                };

                let outcome: Result<FileOutcome, CopyError> = match decision {
                    Decision::Skip => {
                        skipped_task.fetch_add(1, Ordering::Relaxed);
                        Ok(FileOutcome::Skipped)
                    }
                    Decision::Abort => Ok(FileOutcome::Aborted),
                    Decision::Write(dst_final) => match entry.kind {
                        EntryKind::Symlink => {
                            match copy_symlink_entry(&entry.src, &dst_final, &src_root_task).await {
                                Ok(()) => {
                                    if moving {
                                        // The link itself moved: its copy stands, so the source link goes.
                                        let _ = tokio::fs::remove_file(&entry.src).await;
                                    }
                                    Ok(FileOutcome::Done(0))
                                }
                                Err(err) => {
                                    handle_per_file_error(
                                        err,
                                        on_error_task,
                                        &events_task,
                                        &errored_task,
                                        &ctrl_task,
                                    )
                                    .await
                                }
                            }
                        }
                        EntryKind::File if moving => {
                            move_one(
                                &entry.src,
                                &dst_final,
                                &opts_file,
                                &ctrl_task,
                                &events_task,
                                on_error_task,
                                TreeTallies {
                                    errored: &errored_task,
                                    source_changed: &source_changed_task,
                                },
                            )
                            .await
                        }
                        EntryKind::File => {
                            attempt_copy_with_policy(
                                &entry.src,
                                &dst_final,
                                &opts_file,
                                &ctrl_task,
                                &events_task,
                                on_error_task,
                                TreeTallies {
                                    errored: &errored_task,
                                    source_changed: &source_changed_task,
                                },
                            )
                            .await
                        }
                        EntryKind::Dir => unreachable!("dirs filtered above"),
                    },
                };

                let outcome = outcome?;
                if let FileOutcome::Done(bytes) | FileOutcome::Torn(bytes) = &outcome {
                    let done_bytes = bytes_done_task.fetch_add(*bytes, Ordering::Relaxed) + *bytes;
                    let done_files = files_done_task.fetch_add(1, Ordering::Relaxed) + 1;
                    let tot_files = files_total_task.load(Ordering::Relaxed);
                    let tot_bytes = bytes_total_task.load(Ordering::Relaxed);
                    let elapsed = started.elapsed();
                    let rate = rate_bps(done_bytes, elapsed);
                    let _ = events_task
                        .send(CopyEvent::TreeProgress {
                            files_done: done_files,
                            files_total: tot_files,
                            bytes_done: done_bytes,
                            bytes_total: tot_bytes,
                            rate_bps: rate,
                        })
                        .await;
                }

                drop(permit);
                Ok(outcome)
            });
        }
    }

    // Walker has closed the channel (or dispatcher cancelled).
    // Drain the remaining copy tasks.
    while let Some(joined) = set.join_next().await {
        absorb(
            joined,
            &mut aborted,
            &mut first_error,
            &ctrl,
            &src_root,
            &dst_root,
        );
    }

    // Let go of the queue before joining: the forwarder then stops, and
    // drops the walker's channel, so a walker blocked in `blocking_send`
    // sees the disconnect and returns. Every `break` above left it blocked
    // on a receiver that still existed, and `walker_handle.await` waited
    // forever, which is what a cancelled tree copy once did.
    drop(plan_rx);
    let _ = forwarder.await;

    // Join the walker task itself so we can surface walker errors
    // (permission-denied on the root, non-dir source, etc.).
    match walker_handle.await {
        Ok(Ok(())) => {}
        Ok(Err(e)) => {
            let err = CopyError::from_io(&src_root, &dst_root, e);
            if first_error.is_none() {
                first_error = Some(err);
            }
        }
        Err(join_err) => {
            if first_error.is_none() {
                first_error = Some(CopyError {
                    kind: CopyErrorKind::IoOther,
                    src: src_root.clone(),
                    dst: dst_root.clone(),
                    raw_os_error: None,
                    message: format!("walker task panicked: {join_err}"),
                });
            }
        }
    }

    if let Some(err) = first_error {
        let _ = events.send(CopyEvent::Failed { err: err.clone() }).await;
        return Err(err);
    }
    if aborted || ctrl.is_cancelled() {
        let err = CopyError::cancelled(&src_root, &dst_root);
        let _ = events.send(CopyEvent::Failed { err: err.clone() }).await;
        return Err(err);
    }

    // Directory times last, deepest-first so setting a parent's
    // mtime doesn't get invalidated by a later file-copy into its
    // children. Each set_file_times runs on the blocking pool;
    // collect the join handles into a JoinSet so a single failure
    // (missing dir, EPERM, ENOTSUP on a sandbox FS) surfaces as a
    // FileError event rather than silently disappearing into a
    // discarded `let _`.
    if opts.preserve_directory_times {
        all_dirs.sort_by_key(|(_, dst)| std::cmp::Reverse(dst.components().count()));
        for (src, dst) in all_dirs {
            let src_md = match std::fs::metadata(&src) {
                Ok(m) => m,
                Err(_) => continue,
            };
            let atime = FileTime::from_last_access_time(&src_md);
            let mtime = FileTime::from_last_modification_time(&src_md);
            let dst_for_err = dst.clone();
            let src_for_err = src.clone();
            let result =
                tokio::task::spawn_blocking(move || filetime::set_file_times(&dst, atime, mtime))
                    .await;
            match result {
                Ok(Ok(())) => {}
                Ok(Err(e)) => {
                    let _ = events
                        .send(CopyEvent::FileError {
                            err: CopyError::from_io(&src_for_err, &dst_for_err, e),
                        })
                        .await;
                }
                Err(join_err) => {
                    let _ = events
                        .send(CopyEvent::FileError {
                            err: CopyError::from_io(
                                &src_for_err,
                                &dst_for_err,
                                std::io::Error::other(format!(
                                    "preserve-dir-times join: {join_err}"
                                )),
                            ),
                        })
                        .await;
                }
            }
        }
    }

    let elapsed = started.elapsed();
    let final_bytes = bytes_done.load(Ordering::Relaxed);
    let final_files = files_done.load(Ordering::Relaxed);
    let rate = rate_bps(final_bytes, elapsed);
    let _ = events
        .send(CopyEvent::TreeCompleted {
            files: final_files,
            bytes: final_bytes,
            duration: elapsed,
            rate_bps: rate,
        })
        .await;

    let report = TreeReport {
        root_src: src_root,
        root_dst: dst_root,
        files: final_files,
        bytes: final_bytes,
        duration: elapsed,
        rate_bps: rate,
        skipped: skipped.load(Ordering::Relaxed),
        errored: errored.load(Ordering::Relaxed),
        source_changed: source_changed.load(Ordering::Relaxed),
    };
    Ok(report)
}

enum FileOutcome {
    Done(u64),
    /// Copied whole, but its source changed under the read (FFM-M23): the
    /// copy may be torn, so a move keeps this source.
    Torn(u64),
    Skipped,
    /// Per-file failure absorbed by the error policy (Skip or
    /// RetryN-exhausted). Separate from `Skipped` because the tree
    /// report tracks each count independently.
    Errored,
    Aborted,
}

/// The per-tree counters [`attempt_copy_with_policy`] reports into.
///
/// Grouped because they are always passed together and always come from
/// the same task closure. Threading them separately pushed the argument
/// list to eight, which is past the point clippy stops believing a
/// caller can keep them in the right order — and the two are easy to
/// transpose, since both are `&Arc<AtomicU64>`.
#[derive(Clone, Copy)]
struct TreeTallies<'a> {
    /// Files whose copy failed and whose error the policy absorbed.
    errored: &'a Arc<AtomicU64>,
    /// Files the FFM-M23 guard saw change underneath the copy.
    source_changed: &'a Arc<AtomicU64>,
}

/// What a finished file task means for the tree: an Abort, an error or a
/// panic cancels it, and the first error is the tree's.
fn absorb(
    joined: Result<Result<FileOutcome, CopyError>, tokio::task::JoinError>,
    aborted: &mut bool,
    first_error: &mut Option<CopyError>,
    ctrl: &CopyControl,
    src_root: &Path,
    dst_root: &Path,
) {
    match joined {
        Ok(Ok(FileOutcome::Aborted)) => {
            *aborted = true;
            ctrl.cancel();
        }
        Ok(Ok(_)) => {}
        Ok(Err(err)) => {
            first_error.get_or_insert(err);
            ctrl.cancel();
        }
        Err(_join_err) => {
            first_error.get_or_insert_with(|| CopyError {
                kind: CopyErrorKind::IoOther,
                src: src_root.to_path_buf(),
                dst: dst_root.to_path_buf(),
                raw_os_error: None,
                message: "tree copy task panicked".to_string(),
            });
            ctrl.cancel();
        }
    }
}

/// Drive per-file copy with retry / ask / skip / abort semantics.
///
/// Split out of the task closure for readability. Returns:
/// - `Ok(FileOutcome::Done(bytes))` on success.
/// - `Ok(FileOutcome::Errored)` when the policy absorbed the error
///   (tree continues).
/// - `Ok(FileOutcome::Aborted)` when the engine was cancelled via
///   `CopyControl` mid-attempt.
/// - `Err(CopyError)` only on `ErrorPolicy::Abort` (fatal) or an
///   `ErrorAction::Abort` response.
async fn attempt_copy_with_policy(
    src: &Path,
    dst: &Path,
    opts_file: &crate::options::CopyOptions,
    ctrl: &CopyControl,
    events: &mpsc::Sender<CopyEvent>,
    policy: ErrorPolicy,
    tallies: TreeTallies<'_>,
) -> Result<FileOutcome, CopyError> {
    let mut retries_left: u32 = match policy {
        ErrorPolicy::RetryN { max_attempts, .. } => max_attempts as u32,
        _ => 0,
    };
    let backoff = match policy {
        ErrorPolicy::RetryN { backoff_ms, .. } => Duration::from_millis(backoff_ms),
        _ => Duration::ZERO,
    };

    loop {
        let result = copy_file(src, dst, opts_file.clone(), ctrl.clone(), events.clone()).await;
        match result {
            Ok(report) => {
                // FFM-M23 — a torn file still counts as copied (the
                // bytes are there), but the tally has to reach
                // `move_tree` so it does not unlink the sources.
                if report.source_changed.is_some() {
                    tallies.source_changed.fetch_add(1, Ordering::Relaxed);
                    return Ok(FileOutcome::Torn(report.bytes));
                }
                return Ok(FileOutcome::Done(report.bytes));
            }
            Err(err) if err.is_cancelled() => return Ok(FileOutcome::Aborted),
            Err(err) => {
                match policy {
                    ErrorPolicy::Abort => return Err(err),
                    ErrorPolicy::Skip => {
                        record_file_error(err, events, tallies.errored).await;
                        return Ok(FileOutcome::Errored);
                    }
                    ErrorPolicy::RetryN { .. } => {
                        if retries_left == 0 {
                            record_file_error(err, events, tallies.errored).await;
                            return Ok(FileOutcome::Errored);
                        }
                        retries_left -= 1;
                        if !backoff.is_zero() {
                            tokio::time::sleep(backoff).await;
                        }
                        continue;
                    }
                    ErrorPolicy::Ask => {
                        let (tx, rx) = oneshot::channel();
                        let prompt = ErrorPrompt::new(err.clone(), tx);
                        // If the receiver is gone (event channel
                        // closed), treat as Skip — same pattern as
                        // Collision::resolve.
                        if events.send(CopyEvent::ErrorPrompt(prompt)).await.is_err() {
                            record_file_error(err, events, tallies.errored).await;
                            return Ok(FileOutcome::Errored);
                        }
                        // The answer, or the job's cancellation (a cancelled
                        // job's question is never answered).
                        let answer = tokio::select! {
                            answer = rx => answer,
                            () = ctrl.cancelled() => return Ok(FileOutcome::Aborted),
                        };
                        match answer {
                            Ok(ErrorAction::Retry) => continue,
                            Ok(ErrorAction::Skip) | Err(_) => {
                                record_file_error(err, events, tallies.errored).await;
                                return Ok(FileOutcome::Errored);
                            }
                            Ok(ErrorAction::Abort) => return Err(err),
                        }
                    }
                }
            }
        }
    }
}

/// For paths that hit an error *before* `copy_file` ran (symlink
/// creation, etc.). Applies the same policy choice, minus the retry
/// loop (a symlink failure usually retries identically).
async fn handle_per_file_error(
    err: CopyError,
    policy: ErrorPolicy,
    events: &mpsc::Sender<CopyEvent>,
    errored: &Arc<AtomicU64>,
    ctrl: &CopyControl,
) -> Result<FileOutcome, CopyError> {
    match policy {
        ErrorPolicy::Abort => Err(err),
        ErrorPolicy::Skip | ErrorPolicy::RetryN { .. } => {
            record_file_error(err, events, errored).await;
            Ok(FileOutcome::Errored)
        }
        ErrorPolicy::Ask => {
            let (tx, rx) = oneshot::channel();
            let prompt = ErrorPrompt::new(err.clone(), tx);
            if events.send(CopyEvent::ErrorPrompt(prompt)).await.is_err() {
                record_file_error(err, events, errored).await;
                return Ok(FileOutcome::Errored);
            }
            let answer = tokio::select! {
                answer = rx => answer,
                () = ctrl.cancelled() => return Ok(FileOutcome::Aborted),
            };
            match answer {
                Ok(ErrorAction::Retry) | Ok(ErrorAction::Skip) | Err(_) => {
                    // Retry doesn't make sense for non-copy_file
                    // failures; honour the user's intent as best we
                    // can — skip and keep going.
                    record_file_error(err, events, errored).await;
                    Ok(FileOutcome::Errored)
                }
                Ok(ErrorAction::Abort) => Err(err),
            }
        }
    }
}

async fn record_file_error(
    err: CopyError,
    events: &mpsc::Sender<CopyEvent>,
    errored: &Arc<AtomicU64>,
) {
    errored.fetch_add(1, Ordering::Relaxed);
    let _ = events.send(CopyEvent::FileError { err }).await;
}

/// Streaming enumerator. Runs in a `spawn_blocking` task, pushes
/// `Plan` chunks of up to `CHUNK_SIZE` entries through the channel
/// as walkdir yields them, and emits `TreeEnumerating` progress
/// ticks every `PROGRESS_EMIT_EVERY` discovered files. No in-memory
/// cap on total tree size — memory is bounded to one chunk at a
/// time (~60 MB per 100 k-entry chunk on Windows paths).
///
/// When `filters` is `Some`, every yielded entry is gated: files
/// that fail are omitted from the plan, directories that fail have
/// their subtree pruned via `walkdir::IntoIter::skip_current_dir`.
fn enumerate_streaming(
    root: PathBuf,
    follow_symlinks: bool,
    filters: Option<Arc<CompiledFilters>>,
    chunk_tx: mpsc::Sender<Plan>,
    events: mpsc::Sender<CopyEvent>,
) -> std::io::Result<()> {
    // Chunk size picks a point where the dispatcher's per-chunk
    // overhead (mkdir inline pass, spawn loop) is amortized across
    // enough entries to matter, without holding a huge batch in
    // memory. 100 k entries × ~500 B per Entry ≈ 50 MB peak.
    const CHUNK_SIZE: usize = 100_000;
    // ⛔ The first chunks are small and grow: copies start while the walk
    // goes on. One 100 000-entry chunk meant a tree under that size was
    // walked whole (and every entry stat'ed) before its first file was
    // copied, the copy workers idle meanwhile. Each chunk doubles, so a
    // big tree reaches the full size within a few chunks and the
    // dispatcher's per-chunk cost stays amortised.
    const FIRST_CHUNK: usize = 256;
    let mut chunk_limit = FIRST_CHUNK;
    const PROGRESS_EMIT_EVERY: u64 = 500;

    tracing::debug!(root = %root.display(), "tree::enumerate_streaming begin");

    let mut current = Plan::default();
    let mut total_files: u64 = 0;
    let mut total_bytes: u64 = 0;
    let mut last_emitted: u64 = 0;
    let mut skipped_denied: u64 = 0;
    let mut skipped_by_filter: u64 = 0;
    let mut chunks_sent: u64 = 0;

    // `follow_links(false)` does NOT cover the root: walkdir defaults
    // `follow_root_links` to true, so a symlinked/junctioned tree root was
    // still descended into and its target copied out-of-tree, contradicting
    // "copy this folder, do not chase shortcuts".
    let mut it = walkdir::WalkDir::new(&root)
        .follow_links(follow_symlinks)
        .follow_root_links(follow_symlinks)
        .sort_by_file_name()
        .into_iter();
    while let Some(entry) = it.next() {
        if total_files >= last_emitted + PROGRESS_EMIT_EVERY {
            let _ = events.try_send(CopyEvent::TreeEnumerating {
                files_so_far: total_files,
                bytes_so_far: total_bytes,
            });
            last_emitted = total_files;
        }
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                let denied = e
                    .io_error()
                    .map(|io| io.kind() == std::io::ErrorKind::PermissionDenied)
                    .unwrap_or(false);
                if denied {
                    skipped_denied = skipped_denied.saturating_add(1);
                    continue;
                }
                return Err(std::io::Error::other(format!(
                    "walk error at {:?}: {e}",
                    e.path()
                )));
            }
        };
        let path = entry.path();
        let rel = path.strip_prefix(&root).unwrap_or(path).to_path_buf();
        if rel.as_os_str().is_empty() {
            continue;
        }
        let ft = entry.file_type();
        let kind = if ft.is_dir() {
            EntryKind::Dir
        } else if ft.is_symlink() {
            EntryKind::Symlink
        } else {
            EntryKind::File
        };

        // Metadata: cached here so the filter and the len calculation
        // share one stat call per entry instead of two.
        let meta = entry.metadata().ok();

        if let Some(f) = filters.as_deref() {
            match kind {
                EntryKind::Dir => {
                    if let Some(m) = meta.as_ref()
                        && !f.passes_dir(&rel, m)
                    {
                        it.skip_current_dir();
                        skipped_by_filter = skipped_by_filter.saturating_add(1);
                        continue;
                    }
                }
                EntryKind::File | EntryKind::Symlink => {
                    if let Some(m) = meta.as_ref()
                        && !f.passes_file(&rel, m)
                    {
                        skipped_by_filter = skipped_by_filter.saturating_add(1);
                        continue;
                    }
                }
            }
        }

        let len = if kind == EntryKind::File {
            meta.as_ref().map(|m| m.len()).unwrap_or(0)
        } else {
            0
        };
        // A link is copied, and counted done, as one item: it counts in the
        // total too, or "done" ran past "total" (Gemini's review, B-88).
        if matches!(kind, EntryKind::File | EntryKind::Symlink) {
            current.total_files += 1;
            current.total_bytes += len;
            total_files += 1;
            total_bytes += len;
        }
        current.entries.push(Entry {
            src: path.to_path_buf(),
            rel,
            kind,
        });

        if current.entries.len() >= chunk_limit {
            chunk_limit = (chunk_limit * 2).min(CHUNK_SIZE);
            let ready = std::mem::take(&mut current);
            if chunk_tx.blocking_send(ready).is_err() {
                // Receiver dropped — dispatcher cancelled mid-walk.
                // Stop walking; the dispatcher handles teardown.
                tracing::warn!(
                    chunks_sent,
                    "tree::enumerate_streaming receiver dropped; stopping walk"
                );
                return Ok(());
            }
            chunks_sent += 1;
        }
    }

    // Final emit so the UI counter lands on the real total.
    let _ = events.try_send(CopyEvent::TreeEnumerating {
        files_so_far: total_files,
        bytes_so_far: total_bytes,
    });

    // Send trailing partial chunk if any entries remain.
    if !current.entries.is_empty() {
        let _ = chunk_tx.blocking_send(current);
        chunks_sent += 1;
    }
    // Dropping chunk_tx here closes the channel — the dispatcher
    // will see `None` from `recv()` and exit its loop cleanly.
    drop(chunk_tx);

    tracing::debug!(
        total_files,
        total_bytes,
        chunks = chunks_sent,
        skipped_denied,
        skipped_by_filter,
        "tree::enumerate_streaming done"
    );
    Ok(())
}

async fn copy_symlink_entry(src: &Path, dst: &Path, src_root: &Path) -> Result<(), CopyError> {
    // Best effort: remove dst if present, then re-create the symlink.
    let _ = tokio::fs::remove_file(dst).await;
    let target = tokio::fs::read_link(src)
        .await
        .map_err(|e| CopyError::from_io(src, dst, e))?;
    create_symlink(&target, dst, src, src_root)
        .await
        .map_err(|e| CopyError::from_io(src, dst, e))
}

#[cfg(unix)]
async fn create_symlink(
    target: &Path,
    link: &Path,
    _probe: &Path,
    _src_root: &Path,
) -> std::io::Result<()> {
    tokio::fs::symlink(target, link).await
}

#[cfg(windows)]
async fn create_symlink(
    target: &Path,
    link: &Path,
    probe: &Path,
    src_root: &Path,
) -> std::io::Result<()> {
    // Probe the *source-side* target to decide file vs. dir symlink.
    let src_target = probe
        .parent()
        .map(|p| p.join(target))
        .unwrap_or_else(|| target.to_path_buf());
    let md = tokio::fs::metadata(&src_target).await;
    let is_dir = matches!(md, Ok(ref m) if m.is_dir());

    let first = if is_dir {
        tokio::fs::symlink_dir(target, link).await
    } else {
        tokio::fs::symlink_file(target, link).await
    };
    match first {
        Ok(()) => return Ok(()),
        // ERROR_PRIVILEGE_NOT_HELD — process lacks SeCreateSymbolicLink
        // privilege *and* Developer Mode isn't on. Fall back to
        // copying the *target* contents into the destination, so the
        // tree still lands usable data even when the symlink can't
        // be recreated. Directories can't be flattened this way —
        // surface the original error for the tree engine's
        // per-file policy to handle.
        Err(e) if e.raw_os_error() == Some(1314) => {
            if is_dir {
                return Err(e);
            }
        }
        Err(e) => return Err(e),
    }
    // Unprivileged fallback: copy the resolved target as a regular
    // file. User ends up with a plain file where the source had a
    // symlink, but no data is lost.
    //
    // The target comes from `read_link`, so on untrusted media it is
    // attacker-controlled: `Path::join` absorbs an absolute target
    // outright, and a relative `..\..\..` climbs out just as well.
    // Without this gate, copying a folder containing a link named
    // `resume.pdf` -> `%APPDATA%\...\key4.db` read the victim's file
    // and wrote its bytes into the destination — and on stock Windows
    // this branch is the *default*, since creating a symlink needs
    // SeCreateSymbolicLink or Developer Mode. Refuse anything that
    // resolves outside the tree being copied and let the per-file
    // error policy surface it.
    match crate::safety::is_within_root(&src_target, src_root) {
        Ok(true) => {}
        Ok(false) => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                format!(
                    "symlink target {} resolves outside the source tree {}; \
                     refusing to copy its contents",
                    src_target.display(),
                    src_root.display()
                ),
            ));
        }
        // Canonicalization failed (dangling link, permission denied).
        // Fail closed: we cannot prove containment.
        Err(e) => return Err(e),
    }
    tokio::fs::copy(&src_target, link).await.map(|_| ())
}

fn rate_bps(bytes: u64, elapsed: Duration) -> u64 {
    let secs = elapsed.as_secs_f64();
    if secs <= 0.0 {
        return 0;
    }
    (bytes as f64 / secs) as u64
}

#[cfg(test)]
mod question_tests {
    use super::*;

    /// The window took every event and holds them, its questions unanswered.
    fn holding_window() -> (mpsc::Sender<CopyEvent>, tokio::task::JoinHandle<()>) {
        let (tx, mut rx) = mpsc::channel(16);
        let held = tokio::spawn(async move {
            let mut kept = Vec::new();
            while let Some(event) = rx.recv().await {
                kept.push(event);
            }
        });
        (tx, held)
    }

    fn cancel_soon(ctrl: &CopyControl) {
        let cancel = ctrl.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(50)).await;
            cancel.cancel();
        });
    }

    /// An error nobody answers ends when its copy is cancelled, at both
    /// of the places one is asked (found 2026-11-18, with the clash: a
    /// cancelled job waited forever and held its queue).
    #[tokio::test]
    async fn an_error_nobody_answers_ends_when_the_copy_is_cancelled() {
        let dir = tempfile::tempdir().unwrap();
        // A source that is not there: the copy fails at once, and asks.
        let src = dir.path().join("missing.txt");
        let dst = dir.path().join("dst.txt");
        let errored = Arc::new(AtomicU64::new(0));
        let changed = Arc::new(AtomicU64::new(0));

        let (tx, held) = holding_window();
        let ctrl = CopyControl::new();
        cancel_soon(&ctrl);
        let outcome = tokio::time::timeout(
            Duration::from_secs(5),
            attempt_copy_with_policy(
                &src,
                &dst,
                &crate::options::CopyOptions::default(),
                &ctrl,
                &tx,
                ErrorPolicy::Ask,
                TreeTallies {
                    errored: &errored,
                    source_changed: &changed,
                },
            ),
        )
        .await
        .expect("the copy's question ends with it");
        assert!(
            matches!(outcome, Ok(FileOutcome::Aborted)),
            "a cancelled copy is aborted, not errored"
        );
        held.abort();

        let (tx, held) = holding_window();
        let ctrl = CopyControl::new();
        cancel_soon(&ctrl);
        let err = CopyError::from_io(
            &src,
            &dst,
            std::io::Error::from(std::io::ErrorKind::NotFound),
        );
        let outcome = tokio::time::timeout(
            Duration::from_secs(5),
            handle_per_file_error(err, ErrorPolicy::Ask, &tx, &errored, &ctrl),
        )
        .await
        .expect("a link's question ends with its copy");
        assert!(matches!(outcome, Ok(FileOutcome::Aborted)));
        held.abort();
    }
}
