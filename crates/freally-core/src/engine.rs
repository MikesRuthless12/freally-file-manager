//! The copy loop.
//!
//! Shape: `BufReader -> fill_buf/consume -> write_all -> BufWriter ->
//! destination File`. Between every buffer we check `CopyControl`,
//! throttle progress events, and accumulate the total. Metadata
//! (permissions + mtime/atime) is applied after the byte copy
//! succeeds; cleanup of the partial destination runs on any failure
//! unless `keep_partial` overrides it.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use filetime::FileTime;
use tokio::fs::{File, OpenOptions};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncSeekExt, AsyncWriteExt, BufReader, BufWriter};
use tokio::sync::mpsc;

use crate::control::CopyControl;
use crate::error::CopyError;
use crate::event::{CopyEvent, CopyReport, ResumeAbortReason};
use crate::options::{
    CopyOptions, CopyStrategy, FastCopyHookOutcome, LockedFilePolicy, ResumePlan, SnapshotLease,
};
use crate::safety::validate_path_no_traversal;
use crate::verify::Hasher;

const PROGRESS_MIN_BYTES: u64 = 16 * 1024;
const PROGRESS_MIN_INTERVAL: Duration = Duration::from_millis(50);
/// How often a journaled copy checkpoints, after its first. Each one
/// flushes, fdatasyncs the destination and commits a journal transaction:
/// on the progress event's 50 ms that was twenty a second per file, and it
/// cut a disk's sequential speed (Gemini's review, O-1). A crash loses at
/// most this much of the copy.
const CHECKPOINT_MIN_INTERVAL: Duration = Duration::from_secs(2);

/// Whether the job refuses `dst` as longer than a Windows program that
/// does not read long paths can open (`CopyOptions::long_paths`). Windows
/// only.
pub(crate) fn refuses_as_too_long(dst: &Path, opts: &CopyOptions) -> bool {
    cfg!(windows)
        && opts.long_paths == crate::translate::LongPathStrategy::Reject
        && crate::translate::too_long_for_windows(dst)
}

/// `dst` as the job wants it when it is too long for a Windows program
/// that does not read long paths: its file name shortened to fit
/// (`Truncate`, kept long when even the folder is too long), anything else
/// as it is (`copy_file` refuses it for `Reject`; `Win32LongPath` keeps it
/// long, written through its extended-length form). Windows only.
pub(crate) fn fit_destination(dst: PathBuf, opts: &CopyOptions) -> PathBuf {
    if cfg!(windows)
        && opts.long_paths == crate::translate::LongPathStrategy::Truncate
        && crate::translate::too_long_for_windows(&dst)
    {
        return crate::translate::shorten_for_windows(&dst).unwrap_or(dst);
    }
    dst
}

/// Copy a single regular file from `src` to `dst`.
///
/// See crate-level docs for the public contract; the loop is documented
/// inline here. Returns `Ok(CopyReport)` on success, `Err(CopyError)`
/// on I/O failure or caller-requested cancellation.
///
/// # FFM-M23 — source-stability guard
///
/// Wraps the copy in a before/after `stat` of the source. When they
/// disagree the source was rewritten mid-read and the destination may
/// be internally inconsistent — a tear that post-copy verify cannot
/// detect, because verify re-hashes the *current* source and so
/// compares the new contents against whatever bytes landed.
///
/// [`CopyOptions::source_stability`] chooses the response. `Off`
/// skips both stats entirely, so a caller that cannot afford them
/// keeps exactly the old behaviour and the old cost.
pub async fn copy_file(
    src: &Path,
    dst: &Path,
    opts: CopyOptions,
    ctrl: CopyControl,
    events: mpsc::Sender<CopyEvent>,
) -> Result<CopyReport, CopyError> {
    use crate::stability::{SourceStability, SourceStamp, StabilityVerdict, evaluate};

    if refuses_as_too_long(dst, &opts) {
        let len = crate::translate::path_utf16_len(dst);
        return Err(CopyError::path_too_long(src, dst, len));
    }
    let policy = opts.source_stability;
    // A small file: its looks, its copy and its access list in one
    // blocking call (17.5ak, 2026-12-07). A file it declines goes the
    // async way below with the look it already took.
    let mut known = None;
    if one_call_fits(&opts) {
        match copy_in_one_call(src, dst, &opts, &ctrl, &events).await {
            OneCall::Declined(look) => known = look,
            OneCall::Failed(err) => return Err(err),
            OneCall::Copied {
                report,
                before,
                after,
            } => {
                let verdict = if policy == SourceStability::Off {
                    StabilityVerdict::Stable
                } else {
                    evaluate(Some(before), after, policy)
                };
                let keep = opts.keep_partial || opts.cloud_sink.is_some();
                return settle(
                    verdict,
                    Some(before),
                    after,
                    report,
                    true,
                    keep,
                    dst,
                    &events,
                )
                .await;
            }
        }
    }
    if policy == SourceStability::Off {
        return copy_file_once(src, dst, opts, ctrl, events, None, known).await;
    }

    // Stamp the same file the copy will actually read: `copy_file_once`
    // uses `symlink_metadata` when `follow_symlinks` is false, so
    // following here would fingerprint a link's target instead of the
    // link (FFM-M23 fix §1.5).
    let follow = opts.follow_symlinks;
    let keep_partial = opts.keep_partial;
    // A cloud sink's destination is a remote key, not a local file: a
    // torn upload must not send `remove_file` to whatever local path
    // shares its name (Gemini's review, B-88).
    let local_dst = opts.cloud_sink.is_none();
    // One look at the source serves the stamp and the copy both: the copy
    // reads the same details next, before any byte moves (2026-11-21: a
    // look opens the file on Windows, and a small file had four).
    let looked = match known {
        Some(look) => Some(look),
        None => if follow {
            tokio::fs::metadata(src).await
        } else {
            tokio::fs::symlink_metadata(src).await
        }
        .ok(),
    };
    let before = looked.as_ref().map(SourceStamp::from_metadata);
    // Only `Recopy` can need the options a second time. `CopyOptions`
    // is ~40 fields with eight `Option<Arc<dyn …>>` hooks, so cloning
    // it unconditionally would add a per-file allocation and eight
    // atomic bumps to every tree copy — under the default `Warn`
    // policy, for a second attempt that never happens.
    // Set by whichever exit of `copy_file_once` held the terminal event
    // back; stays false on the fast-copy hook path, which never emits one.
    let mut withheld = false;
    let (report, opts) = if policy == SourceStability::Recopy {
        let report = copy_file_once(
            src,
            dst,
            opts.clone(),
            ctrl.clone(),
            events.clone(),
            Some(&mut withheld),
            looked,
        )
        .await?;
        (report, Some(opts))
    } else {
        (
            copy_file_once(
                src,
                dst,
                opts,
                ctrl.clone(),
                events.clone(),
                Some(&mut withheld),
                looked,
            )
            .await?,
            None,
        )
    };
    let after = SourceStamp::of(src, follow).await;

    match evaluate(before, after, policy) {
        verdict @ (StabilityVerdict::Stable | StabilityVerdict::Fail | StabilityVerdict::Warn) => {
            settle(
                verdict,
                before,
                after,
                report,
                withheld,
                keep_partial || !local_dst,
                dst,
                &events,
            )
            .await
        }
        StabilityVerdict::Recopy => {
            let _ = events
                .send(CopyEvent::SourceChanged {
                    src: src.to_path_buf(),
                    detail: describe(before, after),
                    recopying: true,
                })
                .await;
            // One retry only. A source under continuous write would
            // otherwise loop forever, and each pass rewrites the whole
            // destination — an unbounded retry on a busy log file is a
            // livelock, not a recovery.
            let mut opts = opts.expect("the Recopy branch always carries the options forward");
            // The first attempt already ran `journal.finish_file`, so
            // re-entering with the journal attached makes
            // `decide_resume` return `AlreadyComplete`: it confirms the
            // destination's length and hash against the record it just
            // wrote and hands back a synthetic report *without ever
            // opening the source*. The retry would copy nothing and
            // report the torn file as successfully recopied. Detaching
            // the journal forces `FreshStart`. `fail_if_exists` goes
            // with it: the destination we are deliberately overwriting
            // is the one the first attempt created.
            //
            // Known consequence: the retry therefore never checkpoints, so
            // the WAL row keeps attempt 1's byte count and hash while the
            // destination now holds attempt 2's bytes. Resuming that job
            // later is still correct — `decide_resume` sees the mismatch
            // and forces a `FreshStart` — but it re-copies a file it did
            // not have to. Re-finalising the row would need the retry's
            // hash, which `CopyReport` does not carry.
            opts.journal = None;
            opts.fail_if_exists = false;
            let retry_before = SourceStamp::of(src, follow).await;
            let mut retry_withheld = false;
            let retry = copy_file_once(
                src,
                dst,
                opts,
                ctrl,
                events.clone(),
                Some(&mut retry_withheld),
                None,
            )
            .await?;
            let retry_after = SourceStamp::of(src, follow).await;
            if evaluate(retry_before, retry_after, policy) == StabilityVerdict::Stable {
                emit_completed(retry_withheld, &events, &retry).await;
                Ok(retry)
            } else {
                // Still moving. Report and keep the second attempt's
                // bytes rather than failing — the caller asked to
                // re-copy, not to abort — but mark the report so a
                // move still refuses to unlink the source.
                let detail = describe(retry_before, retry_after);
                let _ = events
                    .send(CopyEvent::SourceChanged {
                        src: src.to_path_buf(),
                        detail: detail.clone(),
                        recopying: false,
                    })
                    .await;
                let retry = CopyReport {
                    source_changed: Some(detail),
                    ..retry
                };
                emit_completed(retry_withheld, &events, &retry).await;
                Ok(retry)
            }
        }
    }
}

/// Send the terminal [`CopyEvent::Completed`] that `copy_file_once` held
/// back, if it held one back at all.
///
/// Only reached on the FFM-M23 guarded paths, where `copy_file_once` stays
/// quiet so that any `SourceChanged` for the file is on the wire *before*
/// the `Completed` that closes it out. Consumers pair the two, so that
/// order is part of the contract rather than an accident of scheduling.
async fn emit_completed(withheld: bool, events: &mpsc::Sender<CopyEvent>, report: &CopyReport) {
    if !withheld {
        return;
    }
    let _ = events
        .send(CopyEvent::Completed {
            src: report.src.clone(),
            bytes: report.bytes,
            duration: report.duration,
            rate_bps: report.rate_bps,
        })
        .await;
}

/// The stability guard's verdict on a copied file, for every verdict but
/// `Recopy` (which copies again, in [`copy_file`]). `withheld`: the file's
/// `Completed` is still to send. `keep`: a torn file the verdict fails is
/// left where it is (the caller keeps partials, or the destination is not
/// a local file).
#[allow(clippy::too_many_arguments)]
async fn settle(
    verdict: crate::stability::StabilityVerdict,
    before: Option<crate::stability::SourceStamp>,
    after: Option<crate::stability::SourceStamp>,
    report: CopyReport,
    withheld: bool,
    keep: bool,
    dst: &Path,
    events: &mpsc::Sender<CopyEvent>,
) -> Result<CopyReport, CopyError> {
    use crate::stability::StabilityVerdict;
    match verdict {
        StabilityVerdict::Fail => {
            // Route through the same exit as every other engine
            // failure so the torn destination is removed (unless the
            // caller asked to keep partials) and `CopyEvent::Failed`
            // is delivered. Returning a bare `Err` left a full-size,
            // correctly-dated, internally-inconsistent file at the
            // destination — which the next run under skip-existing or
            // newer-only would treat as already copied — and the
            // single-file UI path never learned the job had failed,
            // because it only sees failures via that event.
            let detail = describe(before, after);
            finalize_error(
                keep,
                events,
                CopyError::source_changed(&report.src, dst, &detail),
                dst,
            )
            .await
        }
        StabilityVerdict::Warn | StabilityVerdict::Recopy => {
            let detail = describe(before, after);
            let _ = events
                .send(CopyEvent::SourceChanged {
                    src: report.src.clone(),
                    detail: detail.clone(),
                    recopying: false,
                })
                .await;
            // Carry the verdict out in the report. `Warn` keeps the
            // bytes, but a caller that is about to delete or trash the
            // source on the strength of this `Ok` — `move_file`'s slow
            // path, the runner's move-to-trash path — has to be able
            // to see that the destination is not a faithful copy.
            let report = CopyReport {
                source_changed: Some(detail),
                ..report
            };
            emit_completed(withheld, events, &report).await;
            Ok(report)
        }
        StabilityVerdict::Stable => {
            emit_completed(withheld, events, &report).await;
            Ok(report)
        }
    }
}

/// What a small file's one blocking call came back with.
enum OneCall {
    /// Not taken: not a file for it, or the hook has no such path. The
    /// before-look, when one was taken, is handed on so the async way does
    /// not look again.
    Declined(Option<std::fs::Metadata>),
    /// Copied, `Started` sent: the report, and the guard's two looks.
    Copied {
        report: CopyReport,
        before: crate::stability::SourceStamp,
        after: Option<crate::stability::SourceStamp>,
    },
    /// The copy failed: `Failed` sent, the partial removed unless kept.
    Failed(CopyError),
}

/// Whether a file under these options may go in one blocking call: only
/// where the async way would take the fast hook too, with nothing it does
/// between the looks and the copy that the call would skip (a version
/// kept of the file replaced, a jail checked, bytes hashed or shaped).
fn one_call_fits(opts: &CopyOptions) -> bool {
    // `FREALLY_ONE_CALL=0` at launch: every file the async way, so one
    // build times the lever both ways (17.5ak, 2026-12-07).
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let off = *OFF.get_or_init(|| std::env::var("FREALLY_ONE_CALL").is_ok_and(|v| v == "0"));
    !off && opts.fast_copy_hook.is_some()
        && opts.source_stability != crate::stability::SourceStability::Recopy
        && opts.verify.is_none()
        && opts.provenance.is_none()
        && !opts.shape.as_ref().is_some_and(|s| s.is_limiting())
        && opts.strategy != CopyStrategy::AlwaysAsync
        && opts.cloud_sink.is_none()
        && opts.transform.is_none()
        && opts.dest_jail_root.is_none()
        && !opts.fail_if_exists
        && !(opts.versioning.enabled && opts.versioning_sink.is_some())
}

/// A small file in one trip off the async runtime: the before-look, the
/// hook's own blocking copy, the access list and the after-look, where
/// the async way takes a trip for each (17.5ak, tried at the owner's word,
/// 2026-12-07). Every step of the async way is kept, in the same order.
/// ⚠ One task does all of one file: a file's copy is never split into
/// separately queued work items (the 2026-12-06 check, US 10,089,185).
async fn copy_in_one_call(
    src: &Path,
    dst: &Path,
    opts: &CopyOptions,
    ctrl: &CopyControl,
    events: &mpsc::Sender<CopyEvent>,
) -> OneCall {
    use crate::stability::{SourceStability, SourceStamp};
    // A paused or stopped job, or a path the async way refuses, is
    // answered there, with its own events.
    if ctrl.is_paused()
        || ctrl.is_cancelled()
        || validate_path_no_traversal(src).is_err()
        || validate_path_no_traversal(dst).is_err()
    {
        return OneCall::Declined(None);
    }
    let Some(hook) = opts.fast_copy_hook.clone() else {
        return OneCall::Declined(None);
    };
    enum Blocking {
        Declined(Option<std::fs::Metadata>),
        Failed(std::io::Error),
        Copied {
            look: std::fs::Metadata,
            took: Duration,
            after: Option<SourceStamp>,
        },
    }
    let (src_owned, dst_owned) = (src.to_path_buf(), dst.to_path_buf());
    let follow = opts.follow_symlinks;
    let sparse = opts.preserve_sparseness && opts.sparse_ops.is_some();
    let access_list = opts
        .meta_ops
        .clone()
        .filter(|_| opts.meta_policy.preserve_nt_acls);
    let guarded = opts.source_stability != SourceStability::Off;
    let call = tokio::task::spawn_blocking(move || {
        let look_at = |path: &Path| {
            if follow {
                std::fs::metadata(path)
            } else {
                std::fs::symlink_metadata(path)
            }
        };
        let Ok(look) = look_at(&src_owned) else {
            return Blocking::Declined(None);
        };
        if !look.is_file()
            || look.len() > crate::options::ONE_CALL_LIMIT
            || (sparse && crate::sparse::may_have_holes(&look))
        {
            return Blocking::Declined(Some(look));
        }
        let started = Instant::now();
        match hook.copy_small_blocking(&src_owned, &dst_owned, &look) {
            None => Blocking::Declined(Some(look)),
            Some(Err(e)) => Blocking::Failed(e),
            Some(Ok(())) => {
                let took = started.elapsed();
                if let Some(ops) = access_list
                    && let Err(e) = crate::meta::transfer_blocking(
                        ops.as_ref(),
                        &src_owned,
                        &dst_owned,
                        &crate::meta::MetaPolicy::access_list_only(),
                    )
                {
                    tracing_log_meta_failure(&dst_owned, &e);
                }
                let after = guarded
                    .then(|| look_at(&src_owned).ok())
                    .flatten()
                    .map(|md| SourceStamp::from_metadata(&md));
                Blocking::Copied { look, took, after }
            }
        }
    })
    .await;
    match call {
        Err(_) | Ok(Blocking::Declined(None)) => OneCall::Declined(None),
        Ok(Blocking::Declined(look)) => OneCall::Declined(look),
        Ok(Blocking::Failed(e)) => {
            let err = CopyError::from_io(src, dst, e);
            if !opts.keep_partial {
                let _ = tokio::fs::remove_file(dst).await;
            }
            let _ = events.send(CopyEvent::Failed { err: err.clone() }).await;
            OneCall::Failed(err)
        }
        Ok(Blocking::Copied { look, took, after }) => {
            let bytes = look.len();
            let _ = events
                .send(CopyEvent::Started {
                    src: src.to_path_buf(),
                    dst: dst.to_path_buf(),
                    total_bytes: bytes,
                })
                .await;
            OneCall::Copied {
                report: CopyReport {
                    src: src.to_path_buf(),
                    dst: dst.to_path_buf(),
                    bytes,
                    duration: took,
                    rate_bps: rate_bps(bytes, took),
                    source_changed: None,
                },
                before: SourceStamp::from_metadata(&look),
                after,
            }
        }
    }
}

/// The terminal [`CopyEvent::Completed`] for `report`: sent now, or, when
/// the stability guard asked (`Some`), held for it to send after its
/// verdict. The transform, cloud, sparse and symlink paths sent theirs
/// whatever was asked, so a torn file ended with both `Completed` and
/// `Failed`, and under `Warn` its `Completed` came before the verdict
/// describing it (Gemini's review, B-88).
async fn complete(
    withhold: Option<&mut bool>,
    events: &mpsc::Sender<CopyEvent>,
    report: &CopyReport,
) {
    match withhold {
        Some(flag) => *flag = true,
        None => {
            let _ = events
                .send(CopyEvent::Completed {
                    src: report.src.clone(),
                    bytes: report.bytes,
                    duration: report.duration,
                    rate_bps: report.rate_bps,
                })
                .await;
        }
    }
}

/// A cloud or transform copy asked to stop or wait before it starts: the
/// sink runs the whole transfer in one call, so this is where its
/// `CopyControl` is heard (B-88). `Err` (with `Failed` sent) when cancelled.
async fn wait_to_start(
    src: &Path,
    dst: &Path,
    ctrl: &CopyControl,
    events: &mpsc::Sender<CopyEvent>,
) -> Result<(), CopyError> {
    if ctrl.is_paused() {
        let _ = events.send(CopyEvent::Paused).await;
        ctrl.wait_while_paused().await;
        if !ctrl.is_cancelled() {
            let _ = events.send(CopyEvent::Resumed).await;
        }
    }
    if ctrl.is_cancelled() {
        let err = CopyError::cancelled(src, dst);
        let _ = events.send(CopyEvent::Failed { err: err.clone() }).await;
        return Err(err);
    }
    Ok(())
}

/// Summarise the difference between two optional stamps for an event
/// payload. Both are `Some` on every path that calls this (a `None`
/// stamp yields `Stable`), so the fallback text is unreachable in
/// practice and exists only to keep this total.
fn describe(
    before: Option<crate::stability::SourceStamp>,
    after: Option<crate::stability::SourceStamp>,
) -> String {
    // A `None` on either side yields `Stable`, so this is only ever
    // called with two `Some`s. The empty-string fallback keeps the
    // function total without inventing an untranslated English
    // sentence for an event payload in an app that runs every
    // user-facing string through Fluent.
    before
        .zip(after)
        .map_or_else(String::new, |(b, a)| b.describe_change(&a))
}

/// The copy proper. [`copy_file`] wraps this with the FFM-M23
/// stability guard; everything else about the contract is documented
/// there.
async fn copy_file_once(
    src: &Path,
    dst: &Path,
    opts: CopyOptions,
    ctrl: CopyControl,
    events: mpsc::Sender<CopyEvent>,
    // `Some` when the caller runs the FFM-M23 stability guard. The guard's
    // verdict is only known *after* this function returns, so a terminal
    // `Completed` sent from in here would always precede the
    // `SourceChanged` describing the very same file. A consumer reading the
    // verdict as it handles `Completed` would then attribute it to the
    // *next* file to finish, and never to the one that actually tore.
    //
    // The flag is set by whichever exit would have sent the event, so the
    // caller emits exactly one and only when there was one to emit — the
    // fast-copy hook path returns without a `Completed` at all, and
    // synthesising one there would change behaviour that has nothing to do
    // with the guard.
    mut withhold_completed: Option<&mut bool>,
    // The source as the stability guard just read it, so it is not read
    // twice; `None` reads it here.
    known: Option<std::fs::Metadata>,
) -> Result<CopyReport, CopyError> {
    let src_path = src.to_path_buf();
    let dst_path = dst.to_path_buf();

    // Phase 17a — reject traversal / NUL-byte paths up front. The
    // check is lexical and filesystem-free; see
    // `freally_core::safety` for the threat model.
    if let Err(e) = validate_path_no_traversal(&src_path) {
        return Err(CopyError::path_escape(&src_path, &dst_path, e));
    }
    if let Err(e) = validate_path_no_traversal(&dst_path) {
        return Err(CopyError::path_escape(&src_path, &dst_path, e));
    }
    // Phase 17 follow-up — when the caller configured a
    // destination jail, refuse any dst that escapes it. The lexical
    // guard above catches `..`/control/NUL but not absolute paths
    // outside the jail (e.g. `/etc/passwd`); the jail check is the
    // closing brace.
    if let Some(jail) = opts.dest_jail_root.as_deref() {
        // The dst may not exist yet (we're about to create it), so
        // canonicalise its parent and append the leaf manually.
        let parent = dst_path.parent().unwrap_or(std::path::Path::new(""));
        let canon_parent = parent
            .canonicalize()
            .unwrap_or_else(|_| parent.to_path_buf());
        let canon_jail = jail.canonicalize().unwrap_or_else(|_| jail.to_path_buf());
        if !canon_parent.starts_with(&canon_jail) {
            return Err(CopyError::path_escape(
                &src_path,
                &dst_path,
                crate::safety::PathSafetyError::ParentTraversal {
                    offending: dst_path.clone(),
                },
            ));
        }
    }

    let metadata_result = match known {
        Some(md) => Ok(md),
        None if opts.follow_symlinks => tokio::fs::metadata(&src_path).await,
        None => tokio::fs::symlink_metadata(&src_path).await,
    };
    let src_metadata = metadata_result.map_err(|e| CopyError::from_io(&src_path, &dst_path, e))?;

    if !opts.follow_symlinks && src_metadata.file_type().is_symlink() {
        return copy_symlink(&src_path, &dst_path, &opts, &events, withhold_completed).await;
    }

    // Phase 42-43 hardening regression fix (re-review C-1) — the
    // first hardening pass lifted the snapshot helper to a single
    // pre-dispatch call site, but lost the FreshStart guard the
    // dense-path block had. That meant a resumed copy (journal +
    // versioning enabled) snapshotted the partial dst before
    // appending the resume tail, creating a phantom version row.
    //
    // The corrected pattern fires the snapshot per-branch:
    //   - cloud_sink: skipped (dst is a remote key, no local file).
    //   - transform: fires (overwrite-from-byte-0; encrypted bytes
    //     replace the prior plaintext).
    //   - sparse-aware: fires (truncate(true) before extent walk).
    //   - fast_copy_hook: fires (CopyFileExW / reflink overwrite).
    //   - dense path: fires only on FreshStart (resume reuses the
    //     existing prefix; snapshotting a partial-resume dst would
    //     misrepresent an in-flight transfer as a "previous
    //     version").
    // The `fail_if_exists` guard belongs at every fire site since
    // the create_new(true) is about to fail with AlreadyExists and
    // never overwrite.

    // Phase 43 post-review — provenance forces the async source-read
    // loop so the encoder sees every byte. Mirrors the existing
    // `verify` gate that already forces fallthrough.
    let force_async_loop = opts.verify.is_some() || opts.provenance.is_some();

    // Phase 32d — cloud-sink early branch. When the caller has wired
    // `CopyOptions::cloud_sink`, route the write path straight to the
    // remote backend instead of opening a local destination file.
    // Bypasses sparse / fast-copy / verify / chunk-store / journal
    // pathways by design: those all assume a local dst handle, and
    // porting them to a `CloudSink` is the Phase 32e follow-up.
    // Symlinks + sparsity + verify on remote destinations land there.
    // Provenance is also bypassed (no local dst → manifest paths
    // would point at non-existent local files; the verify command
    // can't re-hash a remote object) — documented limitation.
    if let Some(sink) = opts.cloud_sink.clone() {
        return copy_file_to_cloud_sink(
            src_path,
            dst_path,
            opts,
            ctrl,
            events,
            src_metadata,
            sink,
            withhold_completed,
        )
        .await;
    }

    // Phase 35 — transform sink early branch. When encryption /
    // compression is configured, the transform sink owns the read +
    // write path end-to-end. Fast paths + verify + sparseness are
    // all bypassed by design (the destination bytes differ from
    // the source by construction; byte-exact verification would
    // always fail). Provenance is bypassed too: the manifest would
    // hash transformed (encrypted) bytes, not source bytes — that
    // breaks the "verify rehashes against the source" contract.
    if let Some(sink) = opts.transform.clone() {
        // Phase 42-43 hardening: snapshot the about-to-be-overwritten
        // plaintext dst before the transform sink replaces it with
        // encrypted/compressed bytes. Transform doesn't resume.
        if !opts.fail_if_exists {
            maybe_snapshot_before_overwrite(&dst_path, &opts).await;
        }
        return copy_file_to_transform(
            src_path,
            dst_path,
            ctrl,
            events,
            src_metadata,
            sink,
            withhold_completed,
        )
        .await;
    }

    // Phase 23 — sparse-file pre-flight. When the caller has wired a
    // `sparse_ops` hook and `preserve_sparseness` is on, detect the
    // source's extent layout up front. If the source actually contains
    // holes (allocated_bytes < logical_len), divert into the sparse
    // copy path, which preserves the hole layout on the destination.
    // If the destination filesystem doesn't support sparse files, emit
    // `SparsenessNotSupported` once and fall through to the dense
    // path. Bypassing `fast_copy_hook` is intentional: the sparse
    // path owns its own read/write strategy.
    //
    // Phase 43 post-review — also bypassed when `force_async_loop` is
    // set (verify or provenance enabled). The sparse-aware path
    // doesn't feed the verify hasher / provenance encoder; rather
    // than thread that through here, fall through to the dense
    // async loop where both already work. The cost is densification
    // for sparse sources whose owner enabled verify+provenance —
    // documented limitation, follow-up phase to feed encoders inline.
    if !force_async_loop
        && opts.preserve_sparseness
        && crate::sparse::may_have_holes(&src_metadata)
        && let Some(sparse_ops) = opts.sparse_ops.clone()
    {
        let total_len = src_metadata.len();
        let src_for_detect = src_path.clone();
        let detect_ops = sparse_ops.clone();
        let extents_result =
            tokio::task::spawn_blocking(move || detect_ops.detect_extents(&src_for_detect))
                .await
                .map_err(|e| {
                    CopyError::from_io(
                        &src_path,
                        &dst_path,
                        std::io::Error::other(format!("sparse detect join: {e}")),
                    )
                })?;

        match extents_result {
            Ok(extents) => {
                let allocated = crate::sparse::allocated_bytes(&extents);
                let is_sparse = allocated < total_len && !extents.is_empty()
                    || (total_len > 0 && extents.is_empty());
                if is_sparse {
                    // Probe the *destination parent* for FS support — the
                    // dst doesn't exist yet so `supports_sparse(dst)` would
                    // walk up to the parent anyway.
                    let dst_probe = dst_path.parent().unwrap_or(&dst_path).to_path_buf();
                    let probe_ops = sparse_ops.clone();
                    let dst_supports =
                        tokio::task::spawn_blocking(move || probe_ops.supports_sparse(&dst_probe))
                            .await
                            .unwrap_or(false);

                    if !dst_supports {
                        let _ = events
                            .send(CopyEvent::SparsenessNotSupported {
                                dst_fs: detect_dst_fs_label(&dst_path),
                            })
                            .await;
                        // Fall through to the classic dense path below.
                    } else {
                        // Phase 42-43 hardening: snapshot before the
                        // sparse-aware path opens dst with truncate(true).
                        // Sparse path doesn't resume.
                        if !opts.fail_if_exists {
                            maybe_snapshot_before_overwrite(&dst_path, &opts).await;
                        }
                        return copy_file_sparse_aware(
                            src_path,
                            dst_path,
                            opts,
                            ctrl,
                            events,
                            src_metadata,
                            total_len,
                            extents,
                            sparse_ops,
                            withhold_completed,
                        )
                        .await;
                    }
                }
            }
            Err(detect_err) => {
                // `detect_extents` errored — fall through to the dense
                // path. The extent hook is an optimisation; a failure
                // shouldn't abort the copy. Emit one stderr line so a
                // user wondering "why didn't sparseness apply on this
                // run?" sees the underlying reason. Tracing isn't wired
                // workspace-wide yet (Phase 38 audit), so this is the
                // pragmatic surface — replace with `tracing::warn!`
                // when the tracing dep lands.
                eprintln!(
                    "freally-core: sparse extent detection failed for {}: {detect_err}; \
                     continuing as dense copy",
                    src_path.display()
                );
            }
        }
    }

    // Phase 6: consult the fast-copy hook before opening files for the
    // standard async loop. Bypassed entirely when verify or
    // provenance is enabled — both pipelines rely on hashing source
    // bytes during the write loop, which the hook can't do without a
    // separate read pass that defeats the integration's perf win.
    // Bypassed too while a bandwidth cap is limiting: reflink and
    // `CopyFileExW` move bytes the shaping bucket never sees, so a cap
    // held nothing (the app leg, 2026-11-17: 8 000 files under a 2 MiB/s
    // cap copied in a second). With no cap the fast path is untouched.
    let shaped = opts.shape.as_ref().is_some_and(|s| s.is_limiting());
    if !force_async_loop
        && !shaped
        && opts.strategy != CopyStrategy::AlwaysAsync
        && let Some(hook) = opts.fast_copy_hook.clone()
    {
        // Phase 42-43 hardening: snapshot before reflink/CopyFileExW
        // overwrite. The fast hook doesn't resume from a partial dst —
        // it always overwrites byte-zero — so the FreshStart guard the
        // dense path uses doesn't apply here.
        if !opts.fail_if_exists {
            maybe_snapshot_before_overwrite(&dst_path, &opts).await;
        }
        match hook
            .try_copy_known(
                src_path.clone(),
                dst_path.clone(),
                src_metadata.len(),
                opts.clone(),
                ctrl.clone(),
                events.clone(),
            )
            .await
        {
            Ok(FastCopyHookOutcome::Done(report)) => {
                // The native copier carries the bytes, the times and the
                // streams, but not the file's own access list (RC mark,
                // 2026-11-18: `@settings.preserve-acls` on build 4).
                copy_access_list_after_fast_copy(&src_path, &dst_path, &opts).await;
                return Ok(report);
            }
            Ok(FastCopyHookOutcome::NotSupported) => {
                if opts.strategy == CopyStrategy::AlwaysFast {
                    let err = CopyError {
                        kind: crate::error::CopyErrorKind::IoOther,
                        src: src_path.clone(),
                        dst: dst_path.clone(),
                        raw_os_error: None,
                        message: "no fast path available (CopyStrategy::AlwaysFast)".to_string(),
                    };
                    let _ = events.send(CopyEvent::Failed { err: err.clone() }).await;
                    return Err(err);
                }
                // Auto / NoReflink: fall through to the async engine below.
            }
            Err(err) => {
                if !opts.keep_partial {
                    let _ = tokio::fs::remove_file(&dst_path).await;
                }
                let _ = events.send(CopyEvent::Failed { err: err.clone() }).await;
                return Err(err);
            }
        }
    }

    let total = src_metadata.len();
    // Phase 13c — pick a buffer size that matches the file:
    // - Small files shrink the buffer so we don't overallocate
    // - Mid-size files use the configured value verbatim
    // - Multi-GiB files bump up to 4 MiB for better memory pipelining
    let buf_size = opts.buffer_size_for_file(total);

    // Phase 20 — decide the resume strategy *before* opening dst, so
    // the open mode (truncate vs. seek-and-append) and the initial
    // copy offset are baked in from the start. `decide_resume`
    // emits `CopyEvent::ResumeAborted` on a mismatch and falls
    // through to a fresh start; it never produces a partial
    // destination of its own.
    let resume_decision = decide_resume(&src_path, &dst_path, total, &opts, &events).await?;

    if let ResumeDecision::AlreadyComplete { final_hash } = resume_decision {
        // dst already matches the journal's final hash — emit the
        // lifecycle events the caller expects, mark the journal
        // file as finished (idempotent), and return without
        // re-opening any handles. Calling `finish_file` here is
        // load-bearing: a prior run that crashed between the last
        // `checkpoint` and `finish_file` leaves the row with
        // `final_hash=None`, which would make the *next* resume
        // probe miss the AlreadyComplete fast-path and re-hash the
        // whole dst again. Re-finalising on this branch closes
        // that loop.
        if let Some(journal) = opts.journal.as_ref() {
            journal.finish_file(opts.journal_file_idx, &dst_path, total, final_hash);
        }
        let _ = events
            .send(CopyEvent::Started {
                src: src_path.clone(),
                dst: dst_path.clone(),
                total_bytes: total,
            })
            .await;
        if let Some(flag) = withhold_completed.as_mut() {
            **flag = true;
        } else {
            let _ = events
                .send(CopyEvent::Completed {
                    src: src.to_path_buf(),
                    bytes: total,
                    duration: Duration::ZERO,
                    rate_bps: 0,
                })
                .await;
        }
        return Ok(CopyReport {
            src: src_path,
            dst: dst_path,
            bytes: total,
            duration: Duration::ZERO,
            rate_bps: 0,
            source_changed: None,
        });
    }

    let resume_offset = match &resume_decision {
        ResumeDecision::Resume { offset, .. } => *offset,
        _ => 0,
    };

    // Phase 19b — open the source, falling through to a snapshot if
    // the sharing-violation / busy retry is exhausted and the caller
    // opted into `LockedFilePolicy::Snapshot`. `snapshot_lease` is
    // held across the whole copy *and* the post-copy metadata apply,
    // since some backends (VSS especially) need the snapshot mount
    // alive while we re-read source xattrs / ACLs in
    // `preserve_metadata_with_events`. The explicit `drop(...)`
    // below is what releases the underlying snapshot.
    let (mut src_file, snapshot_lease) =
        open_src_with_snapshot_fallback(&src_path, &dst_path, &opts, &events).await?;

    // Phase 42 Part B (re-review fix) — snapshot the about-to-be-
    // overwritten dst before the dense path opens it with
    // truncate(true). Fires only on FreshStart: a Resume reuses the
    // existing prefix bytes intact, so there's no overwrite-from-
    // byte-0 to capture, and snapshotting the partial dst would
    // record an in-flight resume as a "previous version" — a UX
    // regression from the first hardening pass that lifted this
    // call to pre-dispatch and lost the FreshStart guard.
    //
    // The other fast paths (transform / sparse-aware / fast_copy_hook)
    // each fire `maybe_snapshot_before_overwrite` from their own
    // pre-dispatch sites because they don't have a resume concept;
    // see the comment block at the top of this function.
    if matches!(resume_decision, ResumeDecision::FreshStart) && !opts.fail_if_exists {
        maybe_snapshot_before_overwrite(&dst_path, &opts).await;
    }

    let mut open = OpenOptions::new();
    open.write(true);
    // On a fresh start we truncate; on a resume we keep the prefix
    // bytes intact and seek past them. `fail_if_exists` is honoured
    // only on fresh start — a resumed copy by definition expects
    // the dst to exist.
    if matches!(resume_decision, ResumeDecision::FreshStart) {
        open.truncate(true);
        if opts.fail_if_exists {
            open.create_new(true);
        } else {
            open.create(true);
        }
    } else {
        // Resume — dst must already exist.
        open.create(false);
    }
    // Phase 17c — refuse to follow a symlink at `dst`. Without this,
    // an attacker who can place a symlink at the destination path
    // before the engine opens it (planted by an earlier-arriving
    // process with write access to dst's parent) redirects the
    // engine's `truncate(true).create(true)` write to whatever the
    // link targets — `/etc/shadow`, `C:\Windows\System32\drivers\etc\hosts`
    // — clobbering files the engine had no business writing. The
    // src-side flag is set inside `open_src_with_retry`; this is
    // the dst-side parity.
    //
    // Resume hardening: the flag is *also* applied on resume re-opens.
    // A resumed copy expects to find the regular file the engine
    // itself created on the prior run; if a symlink has appeared at
    // `dst` between `decide_resume`'s metadata stat and this open,
    // that's an attack (or at minimum a stale-state race), not a
    // legitimate scenario the engine should silently follow.
    let no_follow = crate::safety::no_follow_open_flags();
    if no_follow != 0 {
        // tokio::fs::OpenOptions exposes `custom_flags` as an
        // inherent method on Unix (i32) and Windows (u32); no
        // OpenOptionsExt import needed.
        #[cfg(unix)]
        open.custom_flags(no_follow as i32);
        #[cfg(windows)]
        open.custom_flags(no_follow);
    }
    let mut dst_file = open
        .open(&dst_path)
        .await
        .map_err(|e| CopyError::from_io(&src_path, &dst_path, e))?;

    // Seek both ends past the resumed prefix. Truncate dst to
    // exactly `resume_offset` first: if the prior run left bytes
    // past `offset` durable on disk (the journal checkpoint fired
    // before the next sync), the BufWriter would otherwise pass
    // those stale bytes through unchanged and produce a corrupt
    // dst that the verify pass would only catch after the full
    // copy. Truncate-then-seek ensures the resumed write starts
    // from a known-clean tail.
    if resume_offset > 0 {
        dst_file
            .set_len(resume_offset)
            .await
            .map_err(|e| CopyError::from_io(&src_path, &dst_path, e))?;
        src_file
            .seek(std::io::SeekFrom::Start(resume_offset))
            .await
            .map_err(|e| CopyError::from_io(&src_path, &dst_path, e))?;
        dst_file
            .seek(std::io::SeekFrom::Start(resume_offset))
            .await
            .map_err(|e| CopyError::from_io(&src_path, &dst_path, e))?;
    }

    let _ = events
        .send(CopyEvent::Started {
            src: src_path.clone(),
            dst: dst_path.clone(),
            total_bytes: total,
        })
        .await;

    let mut reader = BufReader::with_capacity(buf_size, src_file);
    let mut writer = BufWriter::with_capacity(buf_size, dst_file);

    // Source-side hasher: when verify is enabled we reuse the bytes the
    // copy loop is already reading. Dst-side hashing is a separate
    // post-pass below.
    //
    // With BLAKE3 verify and a journal, the journal's hasher serves both:
    // every byte was hashed twice (Gemini's review, O-14).
    let shared_blake3 =
        opts.journal.is_some() && opts.verify.as_ref().is_some_and(|v| v.name() == "blake3");
    let mut src_hasher: Option<Box<dyn Hasher>> = if shared_blake3 {
        None
    } else {
        opts.verify.as_ref().map(|v| v.make())
    };

    // Phase 20 — running BLAKE3 of the source bytes already
    // consumed. Independent of the verify hasher (which may be a
    // different algorithm or off entirely). The journal needs a
    // BLAKE3-shaped digest at every checkpoint so resume can
    // verify the prefix on the next launch.
    let mut journal_hasher: Option<blake3::Hasher> =
        opts.journal.as_ref().map(|_| blake3::Hasher::new());

    // Phase 43 — provenance outboard encoder. Lives alongside the
    // verify hasher and consumes the same bytes from the same
    // `fill_buf` loop. Finalized after the copy succeeds and handed
    // to the sink via `record_file`.
    let mut provenance_encoder: Option<Box<dyn crate::OutboardEncoder>> =
        opts.provenance.as_ref().map(|p| p.sink.make_encoder());

    // On a successful resume, prime the journal hasher and the
    // provenance encoder with the destination's prefix, in one read:
    // those bytes are the source's first `resume_offset` bytes (the
    // BLAKE3 match in `decide_resume`), and without them both would
    // describe only `[resume_offset..end)`, never the whole file.
    if let ResumeDecision::Resume { prefix, .. } = resume_decision {
        // The journal goes on from the prefix `decide_resume` hashed; the
        // destination is read again only for the provenance encoder (O-14).
        if journal_hasher.is_some() {
            journal_hasher = Some(*prefix);
        }
        if provenance_encoder.is_some() {
            prime_from_dst_prefix(&dst_path, resume_offset, None, provenance_encoder.as_mut())
                .await
                .map_err(|e| CopyError::from_io(&src_path, &dst_path, e))?;
        }
    }

    let started_at = Instant::now();
    let mut copied: u64 = resume_offset;
    let mut last_emit_at = started_at;
    let mut last_emit_bytes: u64 = resume_offset;
    let mut was_paused = false;
    // Phase 20 — guarantee the first checkpoint after the
    // PROGRESS_MIN_BYTES boundary, regardless of wall time. Without
    // this, a copy that finishes faster than `PROGRESS_MIN_INTERVAL`
    // (e.g. 64 MiB on a fast NVMe) would never emit a checkpoint and
    // the journal would believe the file never started — the
    // resume probe on the next launch would fall back to a full
    // restart for no reason.
    let mut first_progress_emitted = false;
    // The first checkpoint goes with the first progress event; the rest
    // every `CHECKPOINT_MIN_INTERVAL` (O-1).
    let mut last_checkpoint_at: Option<Instant> = None;

    let loop_result: Result<(), CopyError> = loop {
        if ctrl.is_cancelled() {
            break Err(CopyError::cancelled(&src_path, &dst_path));
        }
        if ctrl.is_paused() {
            if !was_paused {
                let _ = events.send(CopyEvent::Paused).await;
                was_paused = true;
            }
            ctrl.wait_while_paused().await;
            if ctrl.is_cancelled() {
                break Err(CopyError::cancelled(&src_path, &dst_path));
            }
            if was_paused {
                let _ = events.send(CopyEvent::Resumed).await;
                was_paused = false;
            }
            continue;
        }

        let buf = match reader.fill_buf().await {
            Ok(b) => b,
            Err(e) => break Err(CopyError::from_io(&src_path, &dst_path, e)),
        };
        if buf.is_empty() {
            break Ok(());
        }
        let n = buf.len();
        if let Err(e) = writer.write_all(buf).await {
            break Err(CopyError::from_io(&src_path, &dst_path, e));
        }
        if let Some(h) = src_hasher.as_mut() {
            h.update(buf);
        }
        if let Some(h) = journal_hasher.as_mut() {
            h.update(buf);
        }
        if let Some(enc) = provenance_encoder.as_mut() {
            enc.update(buf);
        }
        reader.consume(n);
        copied += n as u64;

        // Phase 21 — bandwidth shaping. Awaiting after the consume +
        // copied increment means a SIGKILL between the write and the
        // permit can leave the journal slightly behind durable bytes
        // (which is the safer direction — the next checkpoint
        // catches up). The sink itself decides how long to block;
        // an unlimited shape returns instantly.
        if let Some(shape) = opts.shape.as_ref() {
            shape.permit(n as u64).await;
        }

        let now = Instant::now();
        if copied.saturating_sub(last_emit_bytes) >= PROGRESS_MIN_BYTES
            && (!first_progress_emitted
                || now.duration_since(last_emit_at) >= PROGRESS_MIN_INTERVAL)
        {
            first_progress_emitted = true;
            let elapsed = now.duration_since(started_at);
            let rate = rate_bps(copied, elapsed);
            let _ = events
                .send(CopyEvent::Progress {
                    bytes: copied,
                    total,
                    rate_bps: rate,
                })
                .await;
            last_emit_at = now;
            last_emit_bytes = copied;

            // Phase 20 — checkpoint to the journal with the first
            // progress event, then every `CHECKPOINT_MIN_INTERVAL` (O-1:
            // it was every progress event). Best-effort: a journal
            // write failure is logged inside the sink but never
            // aborts the copy. fdatasync the dst first so the
            // bytes_done we report is bounded above by what's
            // actually durable on disk — a SIGKILL after the
            // checkpoint can lose unwritten dst bytes but never
            // record bytes that were never written.
            let checkpoint_due = last_checkpoint_at
                .is_none_or(|at| now.duration_since(at) >= CHECKPOINT_MIN_INTERVAL);
            if let (true, Some(journal), Some(h)) = (
                checkpoint_due,
                opts.journal.as_ref(),
                journal_hasher.as_ref(),
            ) {
                last_checkpoint_at = Some(now);
                let _ = writer.flush().await;
                if let Err(e) = writer.get_mut().sync_data().await {
                    // Sync failure is informational — journal will
                    // still record but the next resume will defensively
                    // restart if dst's actual length lags.
                    tracing_log_sync_failure(&dst_path, &e);
                }
                let hash_so_far: [u8; 32] = *h.finalize().as_bytes();
                journal.checkpoint(opts.journal_file_idx, &dst_path, copied, total, hash_so_far);
            }
        }
    };

    match loop_result {
        Ok(()) => {
            if let Err(e) = writer.flush().await {
                return fail(
                    &src_path,
                    &dst_path,
                    &opts,
                    &events,
                    CopyError::from_io(&src_path, &dst_path, e),
                    writer,
                    reader,
                )
                .await;
            }
            // Fsync semantics:
            //   - If the caller set `fsync_on_close`, always sync.
            //   - Otherwise, when verify is enabled and
            //     `fsync_before_verify` is on (default), sync so the
            //     post-pass reads the freshly-written bytes without
            //     racing the page cache.
            let should_fsync =
                opts.fsync_on_close || (opts.verify.is_some() && opts.fsync_before_verify);
            if should_fsync && let Err(e) = writer.get_mut().sync_all().await {
                return fail(
                    &src_path,
                    &dst_path,
                    &opts,
                    &events,
                    CopyError::from_io(&src_path, &dst_path, e),
                    writer,
                    reader,
                )
                .await;
            }
            drop(writer);
            drop(reader);

            if let Err(e) = preserve_metadata_with_events(
                src_path.clone(),
                dst_path.clone(),
                &src_metadata,
                &opts,
                Some(&events),
            )
            .await
            {
                return finalize_error(opts.keep_partial, &events, e, &dst_path).await;
            }
            // Snapshot lease can drop here — every metadata read
            // that needed the snapshot mount has now finished. We
            // release explicitly (rather than letting the function
            // exit drop it) so a future refactor that splits the
            // success path cannot accidentally release the lease
            // before the metadata reads finish.
            drop(snapshot_lease);

            let elapsed = started_at.elapsed();
            let rate = rate_bps(copied, elapsed);
            let _ = events
                .send(CopyEvent::Progress {
                    bytes: copied,
                    total,
                    rate_bps: rate,
                })
                .await;

            // Verify pass: re-hash the destination and compare against
            // the source-side hash we built during the write loop.
            let src_digest = match src_hasher.take() {
                Some(h) => Some(h.finalize()),
                None if shared_blake3 => journal_hasher
                    .as_ref()
                    .map(|h| h.finalize().as_bytes().to_vec()),
                None => None,
            };
            if let (Some(verifier), Some(src_digest)) = (opts.verify.as_ref(), src_digest) {
                match run_verify_pass(
                    &src_path, &dst_path, &opts, verifier, src_digest, &ctrl, &events,
                )
                .await
                {
                    Ok(()) => {}
                    Err(err) => {
                        return finalize_error(opts.keep_partial, &events, err, &dst_path).await;
                    }
                }
            }

            // Phase 20 — finalize the journal entry for this file.
            // Captures the final BLAKE3 so a future resume probe sees
            // `AlreadyComplete` and can skip the copy entirely.
            if let (Some(journal), Some(h)) = (opts.journal.as_ref(), journal_hasher.take()) {
                let final_hash: [u8; 32] = *h.finalize().as_bytes();
                journal.finish_file(opts.journal_file_idx, &dst_path, total, final_hash);
            }

            // Phase 43 — finalize the provenance encoder and hand the
            // (root, outboard) pair to the sink. The sink derives the
            // manifest's rel_path against the job-level src_root it
            // was constructed with; we just feed it the absolutes.
            if let (Some(policy), Some(enc)) = (opts.provenance.as_ref(), provenance_encoder.take())
            {
                let (root, outboard) = enc.finalize();
                policy
                    .sink
                    .record_file(&src_path, &dst_path, copied, root, outboard);
            }

            if let Some(flag) = withhold_completed.as_mut() {
                **flag = true;
            } else {
                let _ = events
                    .send(CopyEvent::Completed {
                        src: src.to_path_buf(),
                        bytes: copied,
                        duration: elapsed,
                        rate_bps: rate,
                    })
                    .await;
            }
            Ok(CopyReport {
                src: src_path,
                dst: dst_path,
                bytes: copied,
                duration: elapsed,
                rate_bps: rate,
                source_changed: None,
            })
        }
        Err(err) => fail(&src_path, &dst_path, &opts, &events, err, writer, reader).await,
    }
}

/// Run the verify post-pass: stream the destination through a fresh
/// hasher, compare against the source-side digest we accumulated during
/// the write loop, and emit verify events.
async fn run_verify_pass(
    src_path: &Path,
    dst_path: &Path,
    opts: &CopyOptions,
    verifier: &crate::verify::Verifier,
    src_digest: Vec<u8>,
    ctrl: &CopyControl,
    events: &mpsc::Sender<CopyEvent>,
) -> Result<(), CopyError> {
    let src_hex = hex_encode(&src_digest);
    let algorithm_name = verifier.name();

    // Dest size may have shifted (zero-byte files have no page cache
    // surprises, but we still metadata() so our VerifyStarted total is
    // accurate).
    let dst_meta = tokio::fs::metadata(dst_path)
        .await
        .map_err(|e| CopyError::from_io(src_path, dst_path, e))?;
    let total = dst_meta.len();

    let _ = events
        .send(CopyEvent::VerifyStarted {
            src: src_path.to_path_buf(),
            algorithm: algorithm_name,
            total_bytes: total,
        })
        .await;

    // Phase 42 — paranoid verify mode: drop the destination's
    // page-cache pages before the re-read so we measure what
    // actually landed on disk, not what's still parked in RAM.
    // This catches:
    //   1. Drives that ack writes before flush (write-cache lying).
    //   2. Silent destination bit-flips (the cached read sees the
    //      original buffer, not the on-disk bytes).
    //   3. Rare FS / driver bugs in the write path.
    // The pre-verify `fsync_before_verify` already forces the
    // kernel to drain dirty pages; here we additionally hint the
    // page cache to evict, so the next read is a real disk read.
    if opts.paranoid_verify {
        #[cfg(target_os = "linux")]
        {
            // POSIX_FADV_DONTNEED — best-effort cache hint. Routed
            // through `nix`'s safe wrapper so this crate stays
            // `#![forbid(unsafe_code)]`-clean. `len = 0` advises from
            // `offset` to end-of-file. The `File` closes its fd on
            // drop, so there's no manual close. Any error is ignored:
            // the hint is purely advisory and the verify re-read below
            // is correct with or without it.
            use std::os::unix::io::AsRawFd;
            if let Ok(f) = std::fs::File::open(dst_path) {
                let _ = nix::fcntl::posix_fadvise(
                    f.as_raw_fd(),
                    0,
                    0,
                    nix::fcntl::PosixFadviseAdvice::POSIX_FADV_DONTNEED,
                );
            }
        }
        // On Windows the kernel's cache manager already returns to
        // disk after `FlushFileBuffers` (issued by the prior
        // fsync_before_verify pass). The full NO_BUFFERING re-read
        // path is tracked as a Phase 43 follow-up because it
        // requires sector-aligned buffer setup throughout the verify
        // pipeline; the fsync alone catches the dominant write-cache
        // failure mode.
    }

    let dst_file = File::open(dst_path)
        .await
        .map_err(|e| CopyError::from_io(src_path, dst_path, e))?;
    // Sized to the file: the configured size, up to 16 MiB, was taken for
    // every file however small (O-14).
    let buf_size = opts.buffer_size_for_file(total);
    let mut reader = BufReader::with_capacity(buf_size, dst_file);
    let mut dst_hasher = verifier.make();
    let started_at = Instant::now();
    let mut processed: u64 = 0;
    let mut last_emit_at = started_at;
    let mut last_emit_bytes: u64 = 0;

    loop {
        if ctrl.is_cancelled() {
            return Err(CopyError::cancelled(src_path, dst_path));
        }
        if ctrl.is_paused() {
            ctrl.wait_while_paused().await;
            if ctrl.is_cancelled() {
                return Err(CopyError::cancelled(src_path, dst_path));
            }
            continue;
        }

        let buf = reader
            .fill_buf()
            .await
            .map_err(|e| CopyError::from_io(src_path, dst_path, e))?;
        if buf.is_empty() {
            break;
        }
        let n = buf.len();
        dst_hasher.update(buf);
        reader.consume(n);
        processed += n as u64;

        let now = Instant::now();
        if processed.saturating_sub(last_emit_bytes) >= PROGRESS_MIN_BYTES
            && now.duration_since(last_emit_at) >= PROGRESS_MIN_INTERVAL
        {
            let elapsed = now.duration_since(started_at);
            let rate = rate_bps(processed, elapsed);
            let _ = events
                .send(CopyEvent::VerifyProgress {
                    src: src_path.to_path_buf(),
                    bytes: processed,
                    total,
                    rate_bps: rate,
                })
                .await;
            last_emit_at = now;
            last_emit_bytes = processed;
        }
    }

    let dst_digest = dst_hasher.finalize();
    let dst_hex = hex_encode(&dst_digest);
    let elapsed = started_at.elapsed();

    if src_digest == dst_digest {
        let _ = events
            .send(CopyEvent::VerifyCompleted {
                src: src_path.to_path_buf(),
                algorithm: algorithm_name,
                src_hex,
                dst_hex,
                duration: elapsed,
            })
            .await;
        Ok(())
    } else {
        let _ = events
            .send(CopyEvent::VerifyFailed {
                algorithm: algorithm_name,
                src_hex: src_hex.clone(),
                dst_hex: dst_hex.clone(),
            })
            .await;
        Err(CopyError::verify_failed(
            src_path,
            dst_path,
            algorithm_name,
            &src_hex,
            &dst_hex,
        ))
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    // Minimal lowercase hex encoder — keeps `freally-core` free of a
    // `hex` crate dependency. The happy path is small, error messages
    // don't warrant pulling in another crate.
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push(nibble(b >> 4));
        s.push(nibble(b & 0x0f));
    }
    s
}

fn nibble(n: u8) -> char {
    match n & 0x0f {
        0..=9 => (b'0' + n) as char,
        10..=15 => (b'a' + (n - 10)) as char,
        _ => unreachable!(),
    }
}

async fn fail(
    _src: &Path,
    dst: &Path,
    opts: &CopyOptions,
    events: &mpsc::Sender<CopyEvent>,
    err: CopyError,
    writer: BufWriter<File>,
    reader: BufReader<File>,
) -> Result<CopyReport, CopyError> {
    drop(writer);
    drop(reader);
    finalize_error(opts.keep_partial, events, err, dst).await
}

/// The single exit for every failed copy: drop the unusable
/// destination unless the caller asked to keep partials, tell the
/// consumer via `CopyEvent::Failed`, and return the error.
///
/// Takes `keep_partial` rather than the whole `CopyOptions` because
/// that is the only field it reads, and because `copy_file`'s
/// stability guard has already moved its options into the copy by the
/// time it needs to fail an item.
async fn finalize_error(
    keep_partial: bool,
    events: &mpsc::Sender<CopyEvent>,
    err: CopyError,
    dst: &Path,
) -> Result<CopyReport, CopyError> {
    if !keep_partial {
        let _ = tokio::fs::remove_file(dst).await;
    }
    let _ = events.send(CopyEvent::Failed { err: err.clone() }).await;
    Err(err)
}

fn rate_bps(bytes: u64, elapsed: Duration) -> u64 {
    let secs = elapsed.as_secs_f64();
    if secs <= 0.0 {
        return 0;
    }
    (bytes as f64 / secs) as u64
}

/// Apply timestamps + permissions + Phase 24 security metadata to
/// the destination, emitting `MetaTranslatedToAppleDouble` on the
/// optional events channel when the metadata apply pass falls
/// through to the `._<filename>` sidecar.
async fn preserve_metadata_with_events(
    src: std::path::PathBuf,
    dst: std::path::PathBuf,
    src_metadata: &std::fs::Metadata,
    opts: &CopyOptions,
    events: Option<&mpsc::Sender<CopyEvent>>,
) -> Result<(), CopyError> {
    // Apply timestamps BEFORE permissions. On Windows a readonly
    // attribute blocks subsequent `SetFileTime` calls; on Unix the
    // ordering is harmless either way.
    if opts.preserve_times {
        let atime = FileTime::from_last_access_time(src_metadata);
        let mtime = FileTime::from_last_modification_time(src_metadata);
        let dst_for_blocking = dst.clone();
        let join = tokio::task::spawn_blocking(move || {
            filetime::set_file_times(&dst_for_blocking, atime, mtime)
        })
        .await;
        let io_result = match join {
            Ok(inner) => inner,
            Err(_) => {
                return Err(CopyError {
                    kind: crate::error::CopyErrorKind::IoOther,
                    src: src.clone(),
                    dst: dst.clone(),
                    raw_os_error: None,
                    message: "spawn_blocking panicked while setting timestamps".to_string(),
                });
            }
        };
        if let Err(e) = io_result {
            return Err(CopyError::from_io(&src, &dst, e));
        }
    }
    if opts.preserve_permissions {
        let perms = src_metadata.permissions();
        if let Err(e) = tokio::fs::set_permissions(&dst, perms).await {
            return Err(CopyError::from_io(&src, &dst, e));
        }
    }
    // Phase 24 — security-metadata transfer. Runs after timestamps
    // and permissions because the apply side may want to write xattrs
    // that depend on the destination's mode bits being correct first
    // (POSIX ACLs in particular interact with the permission set).
    // Failures inside the apply pass are downgraded to `FileError`
    // events when the events channel is attached — losing a side-
    // band stream should not abort the byte copy that already
    // succeeded. The exception is a panic in the spawn_blocking
    // worker, which surfaces as `IoOther` so the test harness can
    // assert.
    // Preserve ACLs stands on its own: off, the security-metadata switch
    // leaves the streams alone but not the access list.
    if (opts.preserve_security_metadata || opts.meta_policy.preserve_nt_acls)
        && let Some(meta_ops) = opts.meta_ops.clone()
    {
        let policy = if opts.preserve_security_metadata {
            opts.meta_policy
        } else {
            crate::meta::MetaPolicy::access_list_only()
        };
        let outcome = crate::meta::transfer(meta_ops, src.clone(), dst.clone(), policy).await;
        match outcome {
            Ok(o) => {
                if o.translated_to_appledouble
                    && let Some(tx) = events
                {
                    let _ = tx
                        .send(CopyEvent::MetaTranslatedToAppleDouble {
                            ext: o.translated_extension,
                        })
                        .await;
                }
            }
            Err(e) => {
                // Down-grade to a non-fatal: the byte copy already
                // succeeded. The structured-log line lives in the
                // helper to keep the engine free of tracing deps.
                tracing_log_meta_failure(&dst, &e);
            }
        }
    }
    Ok(())
}

/// What a copy made by the fast hook still needs when Preserve ACLs is on:
/// the file's own access list. Its streams and times the native copier
/// already carried, so only the list is copied, never the streams again.
/// A failure is logged, never fatal: the bytes are already there.
async fn copy_access_list_after_fast_copy(
    src: &std::path::Path,
    dst: &std::path::Path,
    opts: &CopyOptions,
) {
    if !opts.meta_policy.preserve_nt_acls {
        return;
    }
    let Some(meta_ops) = opts.meta_ops.clone() else {
        return;
    };
    let policy = crate::meta::MetaPolicy::access_list_only();
    if let Err(e) =
        crate::meta::transfer(meta_ops, src.to_path_buf(), dst.to_path_buf(), policy).await
    {
        tracing_log_meta_failure(dst, &e);
    }
}

/// Phase 23 — sparse-preserving copy loop.
///
/// Called from `copy_file` after the pre-flight detected a sparse
/// source and a sparse-capable destination FS. Owns its own
/// read/write strategy: iterate the source's allocated extents,
/// seek-copy each one into the destination, and leave the gaps
/// untouched so the filesystem naturally preserves the hole layout.
///
/// Interactions:
/// - Honours `opts.shape` and `CopyControl` exactly like the dense
///   loop (pause / cancel / bandwidth permit per buffered read).
/// - Honours `opts.verify` via the standard byte-for-byte post-pass —
///   holes read back as zeros on both sides, so the hashes agree when
///   the layout was preserved.
/// - Bypasses `opts.fast_copy_hook`: the sparse path is the fast
///   path, and reflink preservation is a Phase 6 concern.
/// - Bypasses `opts.journal`: no sparse-aware resume in Phase 23.
/// - Enforces `allocated_bytes(dst) <= total_len` after the copy; a
///   fully-densified dst raises `CopyErrorKind::SparsenessMismatch`.
#[allow(clippy::too_many_arguments)]
async fn copy_file_sparse_aware(
    src_path: std::path::PathBuf,
    dst_path: std::path::PathBuf,
    opts: CopyOptions,
    ctrl: CopyControl,
    events: mpsc::Sender<CopyEvent>,
    src_metadata: std::fs::Metadata,
    total: u64,
    src_extents: Vec<crate::sparse::ByteRange>,
    sparse_ops: std::sync::Arc<dyn crate::sparse::SparseOps>,
    withhold_completed: Option<&mut bool>,
) -> Result<CopyReport, CopyError> {
    // Every failure after the destination exists goes through
    // `finalize_error`, as the dense path's do: a failed pre-size,
    // source open, flush, metadata apply or verify left a full-size
    // file of zeros and sent no `Failed` (Gemini's review, B-88).
    let created = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let keep_partial = opts.keep_partial;
    let finish_events = events.clone();
    let finish_dst = dst_path.clone();
    match sparse_copy_body(
        src_path,
        dst_path,
        opts,
        ctrl,
        events,
        src_metadata,
        total,
        src_extents,
        sparse_ops,
        created.clone(),
    )
    .await
    {
        Ok(report) => {
            complete(withhold_completed, &finish_events, &report).await;
            Ok(report)
        }
        Err(err) => {
            // A destination that already existed and was refused
            // (`fail_if_exists`) is not ours to remove.
            let ours = created.load(std::sync::atomic::Ordering::Acquire);
            finalize_error(keep_partial || !ours, &finish_events, err, &finish_dst).await
        }
    }
}

/// The sparse copy proper: returns its report, or the error for
/// [`copy_file_sparse_aware`] to clean up after. Sends no terminal event.
#[allow(clippy::too_many_arguments)]
async fn sparse_copy_body(
    src_path: std::path::PathBuf,
    dst_path: std::path::PathBuf,
    opts: CopyOptions,
    ctrl: CopyControl,
    events: mpsc::Sender<CopyEvent>,
    src_metadata: std::fs::Metadata,
    total: u64,
    src_extents: Vec<crate::sparse::ByteRange>,
    sparse_ops: std::sync::Arc<dyn crate::sparse::SparseOps>,
    created: Arc<std::sync::atomic::AtomicBool>,
) -> Result<CopyReport, CopyError> {
    // Open an empty destination: honour fail_if_exists, but always
    // truncate on success (the sparse path never resumes).
    let mut open = OpenOptions::new();
    open.write(true).truncate(true);
    if opts.fail_if_exists {
        open.create_new(true);
    } else {
        open.create(true);
    }
    // Phase 17c — same dst-side no-follow defence as the dense
    // path (see `copy_file`). Sparse never resumes, so the flag is
    // unconditional here.
    {
        let no_follow = crate::safety::no_follow_open_flags();
        if no_follow != 0 {
            #[cfg(unix)]
            open.custom_flags(no_follow as i32);
            #[cfg(windows)]
            open.custom_flags(no_follow);
        }
    }
    let mut dst_file = open
        .open(&dst_path)
        .await
        .map_err(|e| CopyError::from_io(&src_path, &dst_path, e))?;
    created.store(true, std::sync::atomic::Ordering::Release);

    // Mark the destination sparse *before* any data write. On Windows
    // NTFS this is `FSCTL_SET_SPARSE`; on Linux/macOS it's a no-op.
    // Failure falls through with the event already emitted — a
    // best-effort sparse mark is the right policy (e.g. ReFS may
    // refuse on some builds).
    {
        let ops = sparse_ops.clone();
        let dst_clone = dst_path.clone();
        let _ = tokio::task::spawn_blocking(move || ops.make_destination_sparse(&dst_clone)).await;
    }

    // Pre-size the destination so writes at offsets > current EOF
    // don't fault the OS into allocating the intervening bytes.
    // Reuse the existing tokio handle (`dst_file` was opened above
    // with the no-follow flag); the previous shape opened a second
    // `std::fs::OpenOptions` write handle via `spawn_blocking`,
    // which on Windows can ERROR_SHARING_VIOLATION on certain
    // filesystems and racks up two extra syscalls per file.
    dst_file
        .set_len(total)
        .await
        .map_err(|e| CopyError::from_io(&src_path, &dst_path, e))?;

    // Source open with the same snapshot fallback the dense path uses.
    // `snapshot_lease` is held across the metadata apply below — see
    // the matching block in the dense path for the rationale.
    let (mut src_file, snapshot_lease) =
        open_src_with_snapshot_fallback(&src_path, &dst_path, &opts, &events).await?;

    let _ = events
        .send(CopyEvent::Started {
            src: src_path.clone(),
            dst: dst_path.clone(),
            total_bytes: total,
        })
        .await;

    let buf_size = opts.buffer_size_for_file(total);
    let mut buf = vec![0u8; buf_size];
    let started_at = Instant::now();
    let mut last_emit_at = started_at;
    let mut last_emit_bytes: u64 = 0;
    let mut was_paused = false;

    let loop_result: Result<(), CopyError> = async {
        for extent in src_extents.iter() {
            if extent.is_empty() {
                continue;
            }
            // Seek both sides to the extent's offset. Holes between
            // extents are left unwritten on the destination.
            src_file
                .seek(std::io::SeekFrom::Start(extent.offset))
                .await
                .map_err(|e| CopyError::from_io(&src_path, &dst_path, e))?;
            dst_file
                .seek(std::io::SeekFrom::Start(extent.offset))
                .await
                .map_err(|e| CopyError::from_io(&src_path, &dst_path, e))?;

            let mut remaining = extent.len;
            while remaining > 0 {
                if ctrl.is_cancelled() {
                    return Err(CopyError::cancelled(&src_path, &dst_path));
                }
                if ctrl.is_paused() {
                    if !was_paused {
                        let _ = events.send(CopyEvent::Paused).await;
                        was_paused = true;
                    }
                    ctrl.wait_while_paused().await;
                    if ctrl.is_cancelled() {
                        return Err(CopyError::cancelled(&src_path, &dst_path));
                    }
                    if was_paused {
                        let _ = events.send(CopyEvent::Resumed).await;
                        was_paused = false;
                    }
                }

                let want = remaining.min(buf.len() as u64) as usize;
                let slice = &mut buf[..want];
                src_file
                    .read_exact(slice)
                    .await
                    .map_err(|e| CopyError::from_io(&src_path, &dst_path, e))?;
                dst_file
                    .write_all(slice)
                    .await
                    .map_err(|e| CopyError::from_io(&src_path, &dst_path, e))?;

                if let Some(shape) = opts.shape.as_ref() {
                    shape.permit(want as u64).await;
                }

                remaining -= want as u64;

                // Progress is told in file length, as `total` is: the
                // holes before this point count as done. Counting only
                // the data written left a sparse file's bar short of
                // its end, and the tree's byte totals with it (B-88).
                let position = extent.offset + (extent.len - remaining);
                let now = Instant::now();
                if position.saturating_sub(last_emit_bytes) >= PROGRESS_MIN_BYTES
                    && now.duration_since(last_emit_at) >= PROGRESS_MIN_INTERVAL
                {
                    let elapsed = now.duration_since(started_at);
                    let rate = rate_bps(position, elapsed);
                    let _ = events
                        .send(CopyEvent::Progress {
                            bytes: position,
                            total,
                            rate_bps: rate,
                        })
                        .await;
                    last_emit_at = now;
                    last_emit_bytes = position;
                }
            }
        }
        Ok(())
    }
    .await;

    if let Err(err) = loop_result {
        let _ = dst_file.flush().await;
        return Err(err);
    }

    // Flush + optional fsync so the verify pass (or the post-copy
    // extent scan) reads bytes that are actually durable.
    dst_file
        .flush()
        .await
        .map_err(|e| CopyError::from_io(&src_path, &dst_path, e))?;
    let should_fsync = opts.fsync_on_close || (opts.verify.is_some() && opts.fsync_before_verify);
    if should_fsync && let Err(e) = dst_file.sync_all().await {
        return Err(CopyError::from_io(&src_path, &dst_path, e));
    }
    drop(dst_file);
    drop(src_file);

    preserve_metadata_with_events(
        src_path.clone(),
        dst_path.clone(),
        &src_metadata,
        &opts,
        Some(&events),
    )
    .await?;
    // Snapshot lease drops here, after the metadata apply has
    // finished re-reading source xattrs / ACLs — see the dense
    // path's matching drop for the rationale.
    drop(snapshot_lease);

    // Verify pass — full-file byte-for-byte hash. Holes read back as
    // zeros on both sides, so a successful hash compare confirms the
    // hole layout was preserved *and* the data matches. On top of
    // that we check the destination's allocated-byte count didn't
    // balloon (which would indicate the FS silently densified).
    if let Some(verifier) = opts.verify.as_ref() {
        // Rebuild a source-side hash by reading the full file
        // sequentially — simpler than weaving hole bytes into the
        // extent loop. This is still only one extra pass over the
        // source, matching the dense verify path's cost.
        let src_full = {
            let path = src_path.clone();
            let algo = verifier.clone();
            tokio::task::spawn_blocking(move || {
                let mut h = algo.make();
                let mut f = std::fs::File::open(&path)?;
                let mut buffer = vec![0u8; 1 << 20];
                use std::io::Read as _;
                loop {
                    let n = f.read(&mut buffer)?;
                    if n == 0 {
                        break;
                    }
                    h.update(&buffer[..n]);
                }
                Ok::<Box<dyn Hasher>, std::io::Error>(h)
            })
            .await
            .map_err(|e| {
                CopyError::from_io(
                    &src_path,
                    &dst_path,
                    std::io::Error::other(format!("verify-src join: {e}")),
                )
            })?
            .map_err(|e| CopyError::from_io(&src_path, &dst_path, e))?
        };
        run_verify_pass(
            &src_path,
            &dst_path,
            &opts,
            verifier,
            src_full.finalize(),
            &ctrl,
            &events,
        )
        .await?;
    }

    // Phase 23 — post-copy extent scan. Allocated bytes on the
    // destination must not exceed the source's allocated footprint
    // plus one filesystem cluster of slop. Past that and we densified.
    let src_allocated: u64 = crate::sparse::allocated_bytes(&src_extents);
    let dst_extents_result = {
        let ops = sparse_ops.clone();
        let dst_clone = dst_path.clone();
        tokio::task::spawn_blocking(move || ops.detect_extents(&dst_clone))
            .await
            .unwrap_or_else(|_| Ok(Vec::new()))
    };
    let dst_allocated: u64 = match &dst_extents_result {
        Ok(ex) => crate::sparse::allocated_bytes(ex),
        Err(_) => total, // if we can't probe, assume worst-case dense
    };
    // Cluster slop: 1 MiB covers the common NTFS/ext4/APFS allocation
    // units and leaves headroom for a 4 KiB cluster FS with up to 256
    // extents of rounding slop. A well-behaved FS reports equal or
    // smaller.
    const SPARSE_SLOP_BYTES: u64 = 1 << 20;
    if dst_allocated > src_allocated + SPARSE_SLOP_BYTES && dst_allocated >= total {
        let empty: Vec<crate::sparse::ByteRange> = Vec::new();
        let dst_ex = dst_extents_result.as_ref().unwrap_or(&empty);
        return Err(CopyError::sparseness_mismatch(
            &src_path,
            &dst_path,
            &src_extents,
            dst_ex,
        ));
    }

    // The whole file's length, holes included, as every other path
    // reports it (B-88).
    let elapsed = started_at.elapsed();
    let rate = rate_bps(total, elapsed);
    let _ = events
        .send(CopyEvent::Progress {
            bytes: total,
            total,
            rate_bps: rate,
        })
        .await;
    Ok(CopyReport {
        src: src_path,
        dst: dst_path,
        bytes: total,
        duration: elapsed,
        rate_bps: rate,
        source_changed: None,
    })
}

/// Phase 23 — lookup for the short-name filesystem label the
/// `SparsenessNotSupported` event reports. Returns a stable wire
/// string even when the probe fails (`"unknown"`).
fn detect_dst_fs_label(_dst: &Path) -> &'static str {
    // freally-core deliberately avoids the OS FFI; the platform
    // crate's `filesystem_name` gives the real answer. From core we
    // can only return "unknown" — the caller in Tauri can enrich the
    // event with the platform-probed label before forwarding it to
    // the UI.
    "unknown"
}

/// Derive bytes-per-second for `Progress` events. Zero when the
/// elapsed window is degenerate (< 1 ms).
fn rate_bps_from(bytes_done: u64, elapsed: std::time::Duration) -> u64 {
    if elapsed.as_secs_f64() > 0.0 {
        (bytes_done as f64 / elapsed.as_secs_f64()) as u64
    } else {
        0
    }
}

/// Phase 32d — push a local source file to a remote [`crate::CloudSink`]
/// destination. Called from `copy_file` when `opts.cloud_sink` is
/// set; keeps the complex local-to-local paths uncluttered.
///
/// Reads the full source into memory (tractable for the typical
/// snapshot-shaped workload; Phase 32e switches to a streaming
/// reader + `opendal::Operator::writer()` chunking when local
/// memory pressure matters). `put_blocking` runs on a
/// `spawn_blocking` pool so the async copy task stays free.
#[allow(clippy::too_many_arguments)]
async fn copy_file_to_cloud_sink(
    src_path: PathBuf,
    dst_path: PathBuf,
    opts: CopyOptions,
    ctrl: CopyControl,
    events: mpsc::Sender<CopyEvent>,
    src_metadata: std::fs::Metadata,
    sink: std::sync::Arc<dyn crate::options::CloudSink>,
    withhold_completed: Option<&mut bool>,
) -> Result<CopyReport, CopyError> {
    let total_bytes = src_metadata.len();
    let _ = events
        .send(CopyEvent::Started {
            src: src_path.clone(),
            dst: dst_path.clone(),
            total_bytes,
        })
        .await;

    // The sink streams the whole object in one call, so a pause or
    // cancel is heard before it starts (it was dropped unread, B-88).
    wait_to_start(&src_path, &dst_path, &ctrl, &events).await?;

    let start = Instant::now();

    // Phase 32f — route through `CloudSink::put_stream_blocking`.
    // `FreallyCloudSink` overrides this to open an
    // `opendal::Operator::writer()` and stream chunks without
    // buffering the full payload; non-OpenDAL sinks fall back to
    // the trait default (read-into-Vec then `put_blocking`).
    //
    // Progress events are funneled back to the async events channel
    // via `blocking_send` from the `spawn_blocking` worker — the
    // engine's tokio mpsc supports this cross-runtime handoff.
    let buffer_size = opts.buffer_size.clamp(
        crate::options::MIN_BUFFER_SIZE,
        crate::options::MAX_BUFFER_SIZE,
    );

    let dst_key = dst_path.to_string_lossy().into_owned();
    let sink_for_blocking = sink.clone();
    let src_for_blocking = src_path.clone();
    let events_for_blocking = events.clone();
    let start_copy = start;
    let total_copy = total_bytes;

    let put_result = tokio::task::spawn_blocking(move || {
        let progress = |bytes_done: u64| {
            let rate_bps = rate_bps_from(bytes_done, start_copy.elapsed());
            // `try_send`: a tick dropped while the channel is full costs
            // nothing (the next one carries the count), where a blocking
            // send held the upload hostage to a reader that had stopped
            // reading (B-88).
            let _ = events_for_blocking.try_send(CopyEvent::Progress {
                bytes: bytes_done,
                total: total_copy,
                rate_bps,
            });
        };
        sink_for_blocking.put_stream_blocking(&dst_key, &src_for_blocking, buffer_size, &progress)
    })
    .await;

    let written = match put_result {
        Ok(Ok(n)) => n,
        Ok(Err(msg)) => {
            let err = CopyError::from_io(
                &src_path,
                &dst_path,
                std::io::Error::other(format!("cloud-sink put failed: {msg}")),
            );
            let _ = events.send(CopyEvent::Failed { err: err.clone() }).await;
            return Err(err);
        }
        Err(join_err) => {
            let err = CopyError::from_io(
                &src_path,
                &dst_path,
                std::io::Error::other(format!("cloud-sink worker join: {join_err}")),
            );
            let _ = events.send(CopyEvent::Failed { err: err.clone() }).await;
            return Err(err);
        }
    };

    let elapsed = start.elapsed();
    let rate_bps = rate_bps_from(written, elapsed);
    let _ = events
        .send(CopyEvent::Progress {
            bytes: written,
            total: total_bytes,
            rate_bps,
        })
        .await;
    let report = CopyReport {
        src: src_path,
        dst: dst_path,
        bytes: written,
        duration: elapsed,
        rate_bps,
        source_changed: None,
    };
    complete(withhold_completed, &events, &report).await;
    Ok(report)
}

/// Phase 35 — route a local source file through a
/// [`crate::options::TransformSink`] destination. Called from
/// `copy_file` when `opts.transform` is set.
///
/// The sink owns the pipeline end-to-end: it reads from `src_path`,
/// optionally compresses + encrypts, and writes the result to
/// `dst_path`. Fast paths, verify, sparseness, chunk-store, and
/// journal hooks are all bypassed by design — the transformed
/// bytes are not byte-exact with the source, so byte-level
/// invariants don't hold.
async fn copy_file_to_transform(
    src_path: PathBuf,
    dst_path: PathBuf,
    ctrl: CopyControl,
    events: mpsc::Sender<CopyEvent>,
    src_metadata: std::fs::Metadata,
    sink: std::sync::Arc<dyn crate::options::TransformSink>,
    withhold_completed: Option<&mut bool>,
) -> Result<CopyReport, CopyError> {
    // The sink runs the whole pipeline in one call, so a pause or cancel
    // is heard before it starts (it was dropped unread, B-88).
    wait_to_start(&src_path, &dst_path, &ctrl, &events).await?;

    let total_bytes = src_metadata.len();
    let _ = events
        .send(CopyEvent::Started {
            src: src_path.clone(),
            dst: dst_path.clone(),
            total_bytes,
        })
        .await;

    let start = Instant::now();

    let outcome = match sink.transform(src_path.clone(), dst_path.clone()).await {
        Ok(outcome) => outcome,
        Err(err) => {
            let _ = events.send(CopyEvent::Failed { err: err.clone() }).await;
            return Err(err);
        }
    };

    let elapsed = start.elapsed();
    let rate_bps = rate_bps_from(outcome.input_bytes, elapsed);

    // Emit a final progress tick at 100% so UIs bound to the
    // running Progress stream settle on the authoritative byte
    // count before Completed fires.
    let _ = events
        .send(CopyEvent::Progress {
            bytes: outcome.input_bytes,
            total: outcome.input_bytes.max(total_bytes),
            rate_bps,
        })
        .await;

    // Phase 35 — compression-savings event if the sink ran
    // compression. `bytes_saved` is the input/output delta; the UI
    // renders it as a "💾 256 MiB → 84 MiB (67% saved)" footer
    // badge against the running tree totals.
    if let Some(ratio) = outcome.compression_ratio {
        let saved = outcome.input_bytes.saturating_sub(outcome.output_bytes);
        let _ = events
            .send(CopyEvent::CompressionSavings {
                ratio,
                bytes_saved: saved,
            })
            .await;
    }

    let report = CopyReport {
        src: src_path,
        dst: dst_path,
        bytes: outcome.input_bytes,
        duration: elapsed,
        rate_bps,
        source_changed: None,
    };
    complete(withhold_completed, &events, &report).await;
    Ok(report)
}

/// Clone a symlink source as a symlink at `dst` (i.e. `opts.follow_symlinks
/// == false`). No byte copy happens; progress events reflect a 0-byte
/// transfer for consistency with the normal path.
async fn copy_symlink(
    src: &Path,
    dst: &Path,
    opts: &CopyOptions,
    events: &mpsc::Sender<CopyEvent>,
    withhold_completed: Option<&mut bool>,
) -> Result<CopyReport, CopyError> {
    let target = match tokio::fs::read_link(src).await {
        Ok(t) => t,
        Err(e) => return Err(CopyError::from_io(src, dst, e)),
    };
    let _ = events
        .send(CopyEvent::Started {
            src: src.to_path_buf(),
            dst: dst.to_path_buf(),
            total_bytes: 0,
        })
        .await;
    if opts.fail_if_exists && tokio::fs::symlink_metadata(dst).await.is_ok() {
        let err = CopyError {
            kind: crate::error::CopyErrorKind::PermissionDenied,
            src: src.to_path_buf(),
            dst: dst.to_path_buf(),
            raw_os_error: None,
            message: "destination already exists and fail_if_exists is set".to_string(),
        };
        let _ = events.send(CopyEvent::Failed { err: err.clone() }).await;
        return Err(err);
    }
    // Overwriting allowed: a file or link already there is replaced, as
    // the dense path's truncate replaces it; creating over it failed with
    // `AlreadyExists` (Gemini's review, B-88). A folder is left alone,
    // and the create below fails on it.
    if !opts.fail_if_exists
        && let Ok(existing) = tokio::fs::symlink_metadata(dst).await
        && !existing.is_dir()
    {
        maybe_snapshot_before_overwrite(dst, opts).await;
        if let Err(e) = remove_link_or_file(dst).await {
            let err = CopyError::from_io(src, dst, e);
            let _ = events.send(CopyEvent::Failed { err: err.clone() }).await;
            return Err(err);
        }
    }
    let start = Instant::now();
    let created = create_symlink(&target, dst, src).await;
    if let Err(e) = created {
        let err = CopyError::from_io(src, dst, e);
        let _ = events.send(CopyEvent::Failed { err: err.clone() }).await;
        return Err(err);
    }
    let elapsed = start.elapsed();
    let report = CopyReport {
        src: src.to_path_buf(),
        dst: dst.to_path_buf(),
        bytes: 0,
        duration: elapsed,
        rate_bps: 0,
        source_changed: None,
    };
    complete(withhold_completed, events, &report).await;
    Ok(report)
}

/// Remove a file or a link (on Windows a link to a folder is removed as a
/// folder is, without touching what it points to).
async fn remove_link_or_file(path: &Path) -> std::io::Result<()> {
    match tokio::fs::remove_file(path).await {
        #[cfg(windows)]
        Err(_) if tokio::fs::symlink_metadata(path).await.is_ok() => {
            tokio::fs::remove_dir(path).await
        }
        other => other,
    }
}

/// Phase 20 — what the resume probe decided. Drives the dst open mode
/// (truncate vs. append-and-seek), the initial value of `copied`, and
/// whether the engine should skip the copy loop entirely.
#[derive(Debug)]
enum ResumeDecision {
    /// No journal, or journal said `Restart`, or any prefix
    /// verification failed. Open dst with truncate, copy from byte 0.
    FreshStart,
    /// Journal said `Resume` *and* the prefix re-hash matched. Open
    /// dst without truncate, seek both ends to `offset`, continue
    /// from there. `prefix` is the BLAKE3 of those first `offset`
    /// bytes, for the journal to go on from: they were read and hashed
    /// a second time to prime it (Gemini's review, O-14).
    Resume {
        offset: u64,
        prefix: Box<blake3::Hasher>,
    },
    /// Journal said `AlreadyComplete` *and* the destination's full-
    /// file hash matched. Skip the copy loop; the caller short-
    /// circuits to a synthetic `Completed` event. `final_hash` is
    /// the journal's recorded final BLAKE3 — kept so the engine can
    /// re-call `finish_file` on the early-return path (idempotent
    /// for already-finalised rows; fixes a row stuck with
    /// `final_hash=None` if the prior run never hit the success
    /// path).
    AlreadyComplete { final_hash: [u8; 32] },
}

/// Probe the journal + the existing destination and decide whether
/// to resume, restart, or skip-as-already-done.
///
/// Emits `CopyEvent::ResumeAborted` on every fall-through-to-restart
/// path so the UI can surface "we tried to resume but had to start
/// over" instead of silently rewriting the prefix bytes.
async fn decide_resume(
    src_path: &Path,
    dst_path: &Path,
    expected_total: u64,
    opts: &CopyOptions,
    events: &mpsc::Sender<CopyEvent>,
) -> Result<ResumeDecision, CopyError> {
    let Some(journal) = opts.journal.as_ref() else {
        return Ok(ResumeDecision::FreshStart);
    };
    let dst_meta = match tokio::fs::metadata(dst_path).await {
        Ok(m) => m,
        // dst doesn't exist (or stat failed) — fresh start, no event.
        Err(_) => return Ok(ResumeDecision::FreshStart),
    };
    let dst_len = dst_meta.len();
    if dst_len == 0 {
        return Ok(ResumeDecision::FreshStart);
    }

    let plan = journal.resume_plan(opts.journal_file_idx);
    match plan {
        ResumePlan::Restart => Ok(ResumeDecision::FreshStart),
        ResumePlan::AlreadyComplete { final_hash } => {
            if dst_len != expected_total {
                let _ = events
                    .send(CopyEvent::ResumeAborted {
                        reason: ResumeAbortReason::DstLengthMismatch,
                        offset: 0,
                    })
                    .await;
                return Ok(ResumeDecision::FreshStart);
            }
            let computed = match hash_dst_prefix(dst_path, dst_len).await {
                Ok(h) => h,
                Err(_) => {
                    let _ = events
                        .send(CopyEvent::ResumeAborted {
                            reason: ResumeAbortReason::DstReadFailed,
                            offset: 0,
                        })
                        .await;
                    return Ok(ResumeDecision::FreshStart);
                }
            };
            if computed == final_hash {
                // The source must still be the file that was finished: one
                // edited since the crash (same length) is copied again.
                if hash_dst_prefix(src_path, expected_total).await.ok() != Some(final_hash) {
                    let _ = events
                        .send(CopyEvent::ResumeAborted {
                            reason: ResumeAbortReason::SourceChanged,
                            offset: 0,
                        })
                        .await;
                    return Ok(ResumeDecision::FreshStart);
                }
                Ok(ResumeDecision::AlreadyComplete { final_hash })
            } else {
                let _ = events
                    .send(CopyEvent::ResumeAborted {
                        reason: ResumeAbortReason::CompleteHashMismatch,
                        offset: 0,
                    })
                    .await;
                Ok(ResumeDecision::FreshStart)
            }
        }
        ResumePlan::Resume {
            offset,
            src_hash_at_offset,
        } => {
            // Conservative: when the user opted into post-copy
            // verify with a non-BLAKE3 algorithm, the partial
            // source-side hasher state would mismatch the journal's
            // BLAKE3. Restart from scratch in that case rather than
            // ship a verify mismatch on resume.
            if opts.verify.is_some() {
                let _ = events
                    .send(CopyEvent::ResumeAborted {
                        reason: ResumeAbortReason::VerifyIncompatible,
                        offset,
                    })
                    .await;
                return Ok(ResumeDecision::FreshStart);
            }
            if dst_len < offset {
                // The journal optimistically counted bytes that
                // didn't actually hit the disk before SIGKILL.
                // Safer to restart than to chase an offset that
                // isn't there.
                let _ = events
                    .send(CopyEvent::ResumeAborted {
                        reason: ResumeAbortReason::DstShrunk,
                        offset,
                    })
                    .await;
                return Ok(ResumeDecision::FreshStart);
            }
            let dst_prefix = match hash_prefix(dst_path, offset).await {
                Ok(h) => h,
                Err(_) => {
                    let _ = events
                        .send(CopyEvent::ResumeAborted {
                            reason: ResumeAbortReason::DstReadFailed,
                            offset,
                        })
                        .await;
                    return Ok(ResumeDecision::FreshStart);
                }
            };
            let computed = *dst_prefix.finalize().as_bytes();
            if computed == src_hash_at_offset
                && hash_dst_prefix(src_path, offset).await.ok() != Some(src_hash_at_offset)
            {
                // The destination is what the crashed run wrote, but the
                // source's beginning changed since: never join the old
                // start to the new end.
                let _ = events
                    .send(CopyEvent::ResumeAborted {
                        reason: ResumeAbortReason::SourceChanged,
                        offset,
                    })
                    .await;
                Ok(ResumeDecision::FreshStart)
            } else if computed == src_hash_at_offset {
                Ok(ResumeDecision::Resume {
                    offset,
                    prefix: Box::new(dst_prefix),
                })
            } else {
                let _ = events
                    .send(CopyEvent::ResumeAborted {
                        reason: ResumeAbortReason::PrefixHashMismatch,
                        offset,
                    })
                    .await;
                Ok(ResumeDecision::FreshStart)
            }
        }
    }
}

/// Stream-hash the first `n` bytes of `path` with BLAKE3. Used by
/// both branches of `decide_resume`, for the destination and the source. 64 KiB read buffer matches
/// the `BufReader` default and is a safe lower bound on every
/// supported filesystem.
async fn hash_dst_prefix(path: &Path, n: u64) -> std::io::Result<[u8; 32]> {
    Ok(*hash_prefix(path, n).await?.finalize().as_bytes())
}

/// The BLAKE3 hasher of `path`'s first `n` bytes, to go on from.
async fn hash_prefix(path: &Path, n: u64) -> std::io::Result<blake3::Hasher> {
    let mut f = tokio::fs::File::open(path).await?;
    let mut hasher = blake3::Hasher::new();
    let mut remaining = n;
    let mut buf = vec![0u8; 64 * 1024];
    while remaining > 0 {
        let to_read = std::cmp::min(buf.len() as u64, remaining) as usize;
        let read = f.read(&mut buf[..to_read]).await?;
        if read == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "dst shorter than requested prefix",
            ));
        }
        hasher.update(&buf[..read]);
        remaining -= read as u64;
    }
    Ok(hasher)
}

/// Feed the destination's first `n` bytes to the journal hasher and the
/// provenance encoder after a successful resume, so each describes the
/// whole file (the prefix plus the bytes the engine is about to copy),
/// not only the post-resume tail. One read serves both.
///
/// Phase 43 re-review (M-4), now for both: a destination shorter than
/// `n` (it shrank between `decide_resume`'s read and this open, e.g. an
/// external process or a concurrent rename) is refused with
/// `UnexpectedEof`, never primed with a too-short prefix.
async fn prime_from_dst_prefix(
    dst_path: &Path,
    n: u64,
    mut journal: Option<&mut blake3::Hasher>,
    mut provenance: Option<&mut Box<dyn crate::OutboardEncoder>>,
) -> std::io::Result<()> {
    if journal.is_none() && provenance.is_none() {
        return Ok(());
    }
    let mut f = tokio::fs::File::open(dst_path).await?;
    let mut remaining = n;
    let mut buf = vec![0u8; 64 * 1024];
    while remaining > 0 {
        let to_read = std::cmp::min(buf.len() as u64, remaining) as usize;
        let read = f.read(&mut buf[..to_read]).await?;
        if read == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                format!(
                    "resume prime: dst shrank below resume_offset \
                     ({remaining} bytes still expected)"
                ),
            ));
        }
        if let Some(h) = journal.as_mut() {
            h.update(&buf[..read]);
        }
        if let Some(enc) = provenance.as_mut() {
            enc.update(&buf[..read]);
        }
        remaining -= read as u64;
    }
    Ok(())
}

/// Phase 42 Part B + Phase 43 post-review — pre-dispatch versioning
/// snapshot helper. Best-effort: snapshot failures are logged via
/// `tracing::warn!` and swallowed so a sink outage cannot abort a
/// copy. The caller is responsible for the gate (skip on cloud_sink,
/// skip on `fail_if_exists`); this helper just runs the sink.
async fn maybe_snapshot_before_overwrite(dst_path: &Path, opts: &CopyOptions) {
    if !opts.versioning.enabled {
        return;
    }
    let Some(sink) = opts.versioning_sink.as_ref() else {
        return;
    };
    // Confirm dst exists before bothering the sink — saves a round
    // trip when the destination is brand-new.
    if tokio::fs::metadata(dst_path).await.is_err() {
        return;
    }
    let sink = Arc::clone(sink);
    let dst_for_sink = dst_path.to_path_buf();
    let snapshot_outcome: Result<bool, String> =
        tokio::task::spawn_blocking(move || sink.snapshot_before_overwrite(&dst_for_sink, None))
            .await
            .unwrap_or_else(|join_err| Err(format!("versioning sink panicked: {join_err}")));
    if let Err(e) = snapshot_outcome {
        tracing::warn!(
            dst = %dst_path.display(),
            error = %e,
            "Phase 42 versioning snapshot failed; copy proceeds without snapshot",
        );
    }
}

/// Best-effort sync-failure logger. Kept as a thin wrapper so the
/// tracing dep stays internal — the engine itself does not panic
/// or surface the error; it's informational.
fn tracing_log_sync_failure(dst: &Path, err: &std::io::Error) {
    tracing::warn!(
        dst = %dst.display(),
        code = err.raw_os_error(),
        error = %err,
        "post-copy fsync failed (non-fatal)",
    );
}

/// Best-effort meta-apply failure logger. Phase 24's apply pass is
/// strictly post-byte-copy — losing xattrs / ADS / ACLs should not
/// abort the operation that already succeeded.
fn tracing_log_meta_failure(dst: &Path, err: &std::io::Error) {
    tracing::warn!(
        dst = %dst.display(),
        code = err.raw_os_error(),
        error = %err,
        "post-copy meta-apply failed (non-fatal)",
    );
}

/// Phase 19b — open the source, then fall through to a snapshot if
/// the short retry loop exhausts and the caller requested it.
///
/// The returned `Option<SnapshotLease>` is held by the caller for the
/// full duration of the copy; its `Drop` releases the backend
/// snapshot. On the happy path (no lock) the Option is `None`.
async fn open_src_with_snapshot_fallback(
    src: &Path,
    dst: &Path,
    opts: &CopyOptions,
    events: &mpsc::Sender<CopyEvent>,
) -> Result<(File, Option<SnapshotLease>), CopyError> {
    match open_src_with_retry(
        src,
        opts.follow_symlinks,
        opts.sharing_violation_retries,
        opts.sharing_violation_base_delay_ms,
    )
    .await
    {
        Ok(f) => Ok((f, None)),
        Err(e) if is_sharing_violation(&e) => {
            match opts.on_locked {
                LockedFilePolicy::Snapshot => {
                    let Some(hook) = opts.snapshot_hook.clone() else {
                        return Err(CopyError::from_io(src, dst, e));
                    };
                    let lease = hook.open_for_read(src.to_path_buf()).await?;
                    let _ = events
                        .send(CopyEvent::SnapshotCreated {
                            kind: lease.kind_wire,
                            original: src.to_path_buf(),
                            snap_mount: lease.mount_root.clone(),
                        })
                        .await;
                    let translated = lease.translated.clone();
                    match open_src_with_retry(
                        &translated,
                        opts.follow_symlinks,
                        opts.sharing_violation_retries,
                        opts.sharing_violation_base_delay_ms,
                    )
                    .await
                    {
                        Ok(f) => Ok((f, Some(lease))),
                        Err(open_err) => Err(CopyError::from_io(src, dst, open_err)),
                    }
                }
                // Retry / Skip / Ask all fall through to the
                // sharing-violation error unchanged — Retry already
                // ran inside open_src_with_retry, Skip is applied by
                // the tree layer, Ask gets upgraded to one of the
                // others by the runner before the engine is entered.
                LockedFilePolicy::Retry | LockedFilePolicy::Skip | LockedFilePolicy::Ask => {
                    Err(CopyError::from_io(src, dst, e))
                }
            }
        }
        Err(e) => Err(CopyError::from_io(src, dst, e)),
    }
}

/// True when `err` indicates the source file is exclusively locked by
/// another process. The rules are per-OS:
///
/// - Windows: `ERROR_SHARING_VIOLATION` (32) or `ERROR_LOCK_VIOLATION` (33).
/// - Unix: `EBUSY` (16 on Linux) — triggered by certain FUSE mounts
///   (fuse-overlayfs holding the underlying inode) and by kernel
///   modules that refuse open-for-read on live files.
fn is_sharing_violation(err: &std::io::Error) -> bool {
    match err.raw_os_error() {
        #[cfg(windows)]
        Some(32) | Some(33) => true,
        #[cfg(unix)]
        Some(code) => code == libc_ebusy(),
        _ => false,
    }
}

#[cfg(unix)]
#[inline]
#[allow(non_snake_case)]
fn libc_ebusy() -> i32 {
    // EBUSY is 16 on Linux / macOS / BSD. We avoid pulling in the
    // `libc` crate here — freally-core is unsafe-code-free — so
    // hardcode the well-known value.
    16
}

/// Phase 14 — open the source file with the widest possible share
/// mode and retry on sharing violations. Lets us copy a file that
/// another process has open for read/write/delete (common on Windows
/// — log files being written, loaded DLLs, Office documents with an
/// exclusive lock). Unix kernels don't block reads on open files,
/// so this compiles down to a plain `File::open` there.
///
/// Phase 17c — when `follow_symlinks=false` the open call adds
/// `O_NOFOLLOW` (Unix) / `FILE_FLAG_OPEN_REPARSE_POINT` (Windows) via
/// [`crate::safety::no_follow_open_flags`] so a symlink-swap race
/// between the engine's metadata pre-flight and this open can't
/// silently redirect the read to a victim file. When the caller
/// explicitly opted into following symlinks the flag is omitted —
/// otherwise an absolute symlink at `src` (the common case for
/// `follow_symlinks=true`) would fail with `ELOOP`/`ERROR_*` and
/// break the default copy path.
// `retries` / `base_delay_ms` drive the sharing-violation backoff loop,
// which only exists on Windows (Unix kernels don't block reads on open
// files). They're genuinely unused on the unix / fallback paths, so
// silence the lint there instead of forcing every caller through a
// cfg-split signature.
#[cfg_attr(not(windows), allow(unused_variables))]
async fn open_src_with_retry(
    src: &Path,
    follow_symlinks: bool,
    retries: u32,
    base_delay_ms: u64,
) -> std::io::Result<File> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE.
        // Tells the OS we are OK with others writing / deleting
        // while we read — matches what `robocopy /B` would use in
        // backup semantics mode.
        const SHARE_ALL: u32 = 0x1 | 0x2 | 0x4;
        // Phase 17c — only refuse to follow when the caller did not
        // opt into symlink-following. With the default
        // `follow_symlinks=true`, Windows opens the link target the
        // user explicitly asked for; with `follow_symlinks=false`,
        // the symlink-copy path takes the call before reaching this
        // helper, so any reparse point we see here is unexpected
        // and the no-follow flag turns it into a typed error.
        let no_follow = if follow_symlinks {
            0
        } else {
            crate::safety::no_follow_open_flags()
        };
        // Phase 42 — guard against zero-retry config: at least one
        // attempt is always made. `last_err` is non-Option and
        // initialised to a `WouldBlock` sentinel; every retry
        // overwrites it with the real OS error so the
        // snapshot-fallback path can still detect
        // `ERROR_SHARING_VIOLATION (32)` / `ERROR_LOCK_VIOLATION (33)`
        // via `is_sharing_violation` even when retries exhaust.
        let total_attempts = retries.max(1);
        let mut last_err: std::io::Error = std::io::Error::new(
            std::io::ErrorKind::WouldBlock,
            "sharing-violation-retries-exhausted",
        );
        for attempt in 0..total_attempts {
            let mut opts = std::fs::OpenOptions::new();
            opts.read(true)
                .share_mode(SHARE_ALL)
                .custom_flags(no_follow);
            let res = {
                let path = src.to_path_buf();
                tokio::task::spawn_blocking(move || opts.open(&path)).await
            };
            match res {
                Ok(Ok(std_file)) => return Ok(File::from_std(std_file)),
                Ok(Err(e)) => {
                    // ERROR_SHARING_VIOLATION = 32 / ERROR_LOCK_VIOLATION = 33.
                    // Retry with caller-tuned exponential backoff
                    // (Phase 42 — was hard-coded to 50 ms × 3).
                    if matches!(e.raw_os_error(), Some(32) | Some(33))
                        && attempt + 1 < total_attempts
                    {
                        // Exponential backoff: base × 2^attempt, saturating.
                        let ms = base_delay_ms
                            .saturating_mul(1u64.checked_shl(attempt).unwrap_or(u64::MAX));
                        last_err = e;
                        tokio::time::sleep(std::time::Duration::from_millis(ms)).await;
                        continue;
                    }
                    return Err(e);
                }
                Err(join_err) => return Err(std::io::Error::other(format!("join: {join_err}"))),
            }
        }
        Err(last_err)
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // Phase 17c — only set O_NOFOLLOW when the caller did NOT
        // opt into symlink-following. With `follow_symlinks=true` an
        // absolute symlink at `src` is a normal target; with
        // `follow_symlinks=false` the symlink-copy path takes the
        // call before reaching this helper, so a symlink here means
        // a TOCTOU swap and the kernel returns ELOOP via
        // `is_no_follow_rejection`.
        let no_follow = if follow_symlinks {
            0
        } else {
            crate::safety::no_follow_open_flags() as i32
        };
        let mut opts = std::fs::OpenOptions::new();
        opts.read(true).custom_flags(no_follow);
        let path = src.to_path_buf();
        let std_file = tokio::task::spawn_blocking(move || opts.open(&path))
            .await
            .map_err(|e| std::io::Error::other(format!("join: {e}")))??;
        Ok(File::from_std(std_file))
    }
    #[cfg(not(any(unix, windows)))]
    {
        File::open(src).await
    }
}

#[cfg(unix)]
async fn create_symlink(target: &Path, link: &Path, _probe: &Path) -> std::io::Result<()> {
    tokio::fs::symlink(target, link).await
}

#[cfg(windows)]
async fn create_symlink(target: &Path, link: &Path, probe: &Path) -> std::io::Result<()> {
    // Windows distinguishes file vs. directory symlinks. Probe the
    // target; if it's a directory, use the directory variant so the
    // resulting link actually points to something traversable.
    //
    // `target` comes from `read_link`, so for a relative link it only
    // means anything relative to the *source symlink's* directory.
    // Probing it bare resolved it against the process CWD instead, so
    // `metadata` answered about whatever happened to sit next to the
    // working directory — and a directory link created as a file link
    // is not traversable. `tree.rs::create_symlink` already resolves
    // it this way.
    let src_target = probe
        .parent()
        .map(|p| p.join(target))
        .unwrap_or_else(|| target.to_path_buf());
    let md = tokio::fs::metadata(&src_target).await;
    match md {
        Ok(m) if m.is_dir() => tokio::fs::symlink_dir(target, link).await,
        _ => tokio::fs::symlink_file(target, link).await,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rate_bps_sane() {
        assert_eq!(rate_bps(0, Duration::from_secs(1)), 0);
        assert_eq!(rate_bps(100, Duration::ZERO), 0);
        assert_eq!(rate_bps(1000, Duration::from_secs(2)), 500);
    }

    #[test]
    fn buffer_size_is_clamped() {
        let tiny = CopyOptions {
            buffer_size: 1,
            ..Default::default()
        };
        assert_eq!(tiny.clamped_buffer_size(), crate::options::MIN_BUFFER_SIZE);
        let huge = CopyOptions {
            buffer_size: usize::MAX,
            ..Default::default()
        };
        assert_eq!(huge.clamped_buffer_size(), crate::options::MAX_BUFFER_SIZE);
        let ok = CopyOptions {
            buffer_size: 256 * 1024,
            ..Default::default()
        };
        assert_eq!(ok.clamped_buffer_size(), 256 * 1024);
    }

    /// A resume primes the journal's hasher with the destination's
    /// prefix. A destination that shrank below the resume offset since
    /// `decide_resume` read it is refused, as the provenance prime always
    /// refused it, never hashed short (RC mark, 2026-11-21).
    #[tokio::test]
    async fn a_resume_prime_refuses_a_destination_shorter_than_its_offset() {
        let dir = tempfile::tempdir().unwrap();
        let dst = dir.path().join("dst.bin");
        std::fs::write(&dst, [7u8; 10]).unwrap();
        let mut hasher = blake3::Hasher::new();
        let err = prime_from_dst_prefix(&dst, 20, Some(&mut hasher), None)
            .await
            .expect_err("a 10-byte destination cannot prime a 20-byte prefix");
        assert_eq!(err.kind(), std::io::ErrorKind::UnexpectedEof);
    }

    /// O-14 (Gemini, 2026-12-01): a resume hashed the destination's
    /// beginning to decide, threw that away, and read it all again to prime
    /// the journal; with BLAKE3 verify and a journal, every byte was hashed
    /// twice; the verify pass read with the configured buffer, however
    /// small the file.
    #[test]
    fn the_copy_hashes_each_byte_once_and_reads_the_prefix_once() {
        let src = include_str!("engine.rs");
        let body = |name: &str| {
            let start = src.find(&format!("fn {name}(")).unwrap();
            &src[start..start + src[start..].find("\n}\n").unwrap()]
        };
        let resume = body("decide_resume");
        assert!(resume.contains("prefix: Box::new(dst_prefix)"));
        let copy = body("copy_file_once");
        assert!(copy.contains("let shared_blake3 ="));
        assert!(copy.contains("prime_from_dst_prefix(&dst_path, resume_offset, None"));
        assert!(body("run_verify_pass").contains("buffer_size_for_file("));
    }
}
