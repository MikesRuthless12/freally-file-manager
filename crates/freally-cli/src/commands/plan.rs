//! `freally plan --spec <jobspec.toml>` and `freally apply ...`.
//!
//! `plan` reads the spec, computes the action list via `jobspec::plan_jobspec`,
//! prints each action as a JSON event, and exits **2** if any actions
//! are pending — exit **0** if everything is already done.
//!
//! `apply` runs the same plan; pending actions are routed through
//! `commands::copy::run` so the wiring is identical to `freally copy`.
//! Re-running on a finished tree exits **0** (idempotency).

use std::sync::Arc;

use freally_core::{CopyControl, CopyEvent, CopyOptions, MoveOptions, copy_file, move_file};
use tokio::sync::mpsc;

use crate::ExitCode;
use crate::cli::{GlobalArgs, PlanArgs};
use crate::jobspec::{JobKind, JobSpec, PlannedActionKind, plan_jobspec};
use crate::output::{JsonEventKind, OutputWriter};

pub(crate) async fn run(
    _global: &GlobalArgs,
    args: PlanArgs,
    writer: Arc<OutputWriter>,
    apply: bool,
) -> ExitCode {
    let spec = match JobSpec::load(&args.spec) {
        Ok(s) => s,
        Err(e) => {
            let _ = writer.emit(JsonEventKind::Error {
                message: e.to_string(),
                code: ExitCode::ConfigInvalid.as_u8(),
            });
            return ExitCode::ConfigInvalid;
        }
    };

    let report = plan_jobspec(&spec);

    for action in &report.actions {
        let _ = writer.emit(JsonEventKind::PlanAction {
            action: serde_plain(action.action),
            src: Some(action.src.display().to_string()),
            dst: Some(action.dst.display().to_string()),
            bytes: action.bytes,
            note: action.note.clone(),
        });
        let _ = writer.human(&format!(
            "{:>8}  {} -> {}",
            serde_plain(action.action),
            action.src.display(),
            action.dst.display()
        ));
    }
    let _ = writer.emit(JsonEventKind::PlanSummary {
        actions: report.pending_count(),
        bytes: report.bytes,
        already_done: report.already_done,
    });
    let _ = writer.human(&format!(
        "summary: {} action(s), {} byte(s); {} already in place",
        report.pending_count(),
        report.bytes,
        report.already_done,
    ));

    if !apply {
        return if report.actions.is_empty() {
            ExitCode::Success
        } else {
            ExitCode::PendingActions
        };
    }

    if report.actions.is_empty() {
        return ExitCode::Success;
    }

    if !matches!(spec.job.kind, JobKind::Copy | JobKind::Move | JobKind::Sync) {
        let _ = writer.emit(JsonEventKind::Error {
            message: format!(
                "apply currently runs copy/move/sync jobspecs only — `{}` is staged for a follow-up phase",
                spec.job.kind.as_str()
            ),
            code: ExitCode::GenericError.as_u8(),
        });
        return ExitCode::GenericError;
    }

    apply_actions(&spec, report.actions, &writer).await
}

/// What a jobspec asks of each file `apply` runs. `apply` ran every action
/// as a plain copy with default options, so a move left its source and
/// verification, the bandwidth shape, timestamps, collision rules and
/// retries were all ignored (Gemini's review, B-60).
#[derive(Clone)]
struct ApplyOptions {
    copy: CopyOptions,
    is_move: bool,
    /// `collisions.policy = "skip"`: a destination that differs is left.
    skip_existing: bool,
    attempts: u32,
    backoff: std::time::Duration,
}

/// The spec's options, or why they cannot be honoured.
fn apply_options(spec: &JobSpec) -> Result<ApplyOptions, String> {
    let job = &spec.job;
    let mut copy = CopyOptions {
        fast_copy_hook: Some(Arc::new(freally_platform::PlatformFastCopyHook)),
        ..CopyOptions::default()
    };
    if let Some(name) = &job.verify {
        let algo = name
            .parse::<freally_hash::HashAlgorithm>()
            .map_err(|_| format!("unknown verify algorithm `{name}`"))?;
        copy.verify = Some(algo.verifier());
    }
    if let Some(rate) = &job.shape {
        let bps = crate::commands::copy::parse_byte_rate(rate)
            .map_err(|e| format!("unknown shape rate `{rate}`: {e}"))?;
        let shape = Arc::new(freally_shape::Shape::new(Some(
            freally_shape::ByteRate::new(bps),
        )));
        copy.shape = Some(Arc::new(freally_shape::FreallyShapeSink::new(shape))
            as Arc<dyn freally_core::ShapeSink>);
    }
    // Times can be turned off. Sparseness and security metadata are kept by
    // default, and the spec's plain booleans cannot tell "absent" from "no",
    // so they leave the default as it is.
    if let Some(times) = job.preserve.timestamps {
        copy.preserve_times = times;
    }
    if job.collisions.profile.is_some() {
        return Err("a collision profile is not applied by `apply` yet: name a policy (overwrite, skip or fail)".into());
    }
    let mut skip_existing = false;
    match job.collisions.policy.as_deref() {
        None | Some("overwrite") => {}
        Some("skip") => skip_existing = true,
        Some("fail") => copy.fail_if_exists = true,
        Some(other) => {
            return Err(format!(
                "unknown collision policy `{other}` (apply takes overwrite, skip or fail)"
            ));
        }
    }
    Ok(ApplyOptions {
        copy,
        is_move: matches!(job.kind, JobKind::Move),
        skip_existing,
        attempts: spec.retry.attempts.max(1),
        backoff: parse_backoff(&spec.retry.backoff)?,
    })
}

/// `"30s"`, `"500ms"`, `"2m"`; a bare number is seconds, nothing is none.
fn parse_backoff(text: &str) -> Result<std::time::Duration, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(std::time::Duration::ZERO);
    }
    let digits = text
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len());
    let (number, unit) = text.split_at(digits);
    let n: u64 = number
        .parse()
        .map_err(|_| format!("unreadable retry backoff `{text}`"))?;
    match unit {
        "ms" => Ok(std::time::Duration::from_millis(n)),
        "" | "s" => Ok(std::time::Duration::from_secs(n)),
        "m" => Ok(std::time::Duration::from_secs(n.saturating_mul(60))),
        _ => Err(format!(
            "unreadable retry backoff `{text}` (use ms, s or m)"
        )),
    }
}

/// Run a plan's copy and replace actions as the spec asks.
async fn apply_actions(
    spec: &JobSpec,
    actions: Vec<crate::jobspec::PlannedAction>,
    writer: &Arc<OutputWriter>,
) -> ExitCode {
    let options = match apply_options(spec) {
        Ok(options) => options,
        Err(e) => {
            writer.error(&e, ExitCode::ConfigInvalid.as_u8());
            return ExitCode::ConfigInvalid;
        }
    };
    let mut last_status = ExitCode::Success;
    for action in actions {
        if !matches!(
            action.action,
            PlannedActionKind::Copy | PlannedActionKind::Replace
        ) {
            continue;
        }
        if action.action == PlannedActionKind::Replace && options.skip_existing {
            let _ = writer.human(&format!("skipped {} (it exists)", action.dst.display()));
            continue;
        }
        if let Some(parent) = action.dst.parent()
            && !parent.as_os_str().is_empty()
            && let Err(e) = std::fs::create_dir_all(parent)
        {
            writer.error(
                &format!("create_dir_all({}): {e}", parent.display()),
                ExitCode::GenericError.as_u8(),
            );
            last_status = ExitCode::GenericError;
            continue;
        }

        let started = std::time::Instant::now();
        let mut attempt = 1;
        let result = loop {
            let (tx, mut rx) = mpsc::channel::<CopyEvent>(64);
            let pump = tokio::spawn(async move { while rx.recv().await.is_some() {} });
            let ctrl = CopyControl::new();
            let done = if options.is_move {
                let mv = MoveOptions {
                    copy: options.copy.clone(),
                    ..MoveOptions::default()
                };
                move_file(&action.src, &action.dst, mv, ctrl, tx)
                    .await
                    .map(|_| ())
            } else {
                copy_file(&action.src, &action.dst, options.copy.clone(), ctrl, tx)
                    .await
                    .map(|_| ())
            };
            let _ = pump.await;
            match done {
                Err(e) if attempt < options.attempts => {
                    let _ = writer.human(&format!(
                        "retrying {} ({e}), attempt {} of {}",
                        action.src.display(),
                        attempt + 1,
                        options.attempts
                    ));
                    tokio::time::sleep(options.backoff).await;
                    attempt += 1;
                }
                other => break other,
            }
        };

        match result {
            Ok(()) => {
                let _ = writer.emit(JsonEventKind::JobCompleted {
                    job_id: format!(
                        "apply-{}",
                        action
                            .src
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("file")
                    ),
                    bytes: action.bytes.unwrap_or(0),
                    files: 1,
                    duration_ms: started.elapsed().as_millis() as u64,
                });
                let _ = writer.human(&format!(
                    "{} {} -> {}",
                    if options.is_move { "moved" } else { "copied" },
                    action.src.display(),
                    action.dst.display()
                ));
            }
            Err(e) => {
                let _ = writer.emit(JsonEventKind::JobFailed {
                    job_id: action.src.display().to_string(),
                    reason: e.to_string(),
                });
                let _ = writer.human(&format!("error: {}: {e}", action.src.display()));
                last_status = ExitCode::GenericError;
            }
        }
    }

    last_status
}

fn serde_plain(kind: PlannedActionKind) -> String {
    match kind {
        PlannedActionKind::Copy => "copy".into(),
        PlannedActionKind::Replace => "replace".into(),
        PlannedActionKind::Skip => "skip".into(),
        PlannedActionKind::Verify => "verify".into(),
        PlannedActionKind::Shred => "shred".into(),
    }
}

#[cfg(test)]
mod apply_tests {
    use super::*;
    use crate::jobspec::{CollisionBlock, JobBlock, PreserveBlock, RetryBlock};
    use crate::output::OutputMode;

    fn spec(kind: JobKind, source: std::path::PathBuf, destination: std::path::PathBuf) -> JobSpec {
        JobSpec {
            job: JobBlock {
                kind,
                source: vec![source],
                destination,
                verify: None,
                shape: None,
                preserve: PreserveBlock::default(),
                collisions: CollisionBlock::default(),
            },
            retry: RetryBlock::default(),
            schedule: None,
        }
    }

    /// B-60: the spec's verification, shape, times, collisions and retries
    /// reach the engine; what `apply` cannot honour is refused, not dropped.
    #[test]
    fn the_specs_options_reach_the_engine() {
        let dir = std::path::PathBuf::from("x");
        let mut s = spec(JobKind::Copy, dir.clone(), dir.clone());
        s.job.verify = Some("blake3".into());
        s.job.shape = Some("10MB/s".into());
        s.job.preserve.timestamps = Some(false);
        s.job.collisions.policy = Some("fail".into());
        s.retry.attempts = 3;
        s.retry.backoff = "500ms".into();
        let o = apply_options(&s).unwrap();
        assert!(o.copy.verify.is_some());
        assert!(o.copy.shape.is_some());
        assert!(!o.copy.preserve_times);
        assert!(o.copy.fail_if_exists);
        assert_eq!(o.attempts, 3);
        assert_eq!(o.backoff, std::time::Duration::from_millis(500));
        assert!(!o.is_move);

        s.job.collisions.policy = Some("skip".into());
        assert!(apply_options(&s).unwrap().skip_existing);
        s.job.collisions.policy = Some("keep-both".into());
        assert!(apply_options(&s).is_err(), "an unknown policy is refused");
        s.job.collisions.policy = None;
        s.job.collisions.profile = Some("photos".into());
        assert!(
            apply_options(&s).is_err(),
            "a profile is refused, not ignored"
        );
        s.job.collisions.profile = None;
        s.job.verify = Some("nope".into());
        assert!(apply_options(&s).is_err());
    }

    /// B-60 (Gemini, 2026-12-01): `apply` ran every action as a copy, so a
    /// `kind = "move"` spec left every source where it was.
    #[tokio::test]
    async fn a_move_spec_moves() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src");
        std::fs::create_dir(&src).unwrap();
        std::fs::write(src.join("a.txt"), b"moved").unwrap();
        let dst = dir.path().join("dst");
        std::fs::create_dir(&dst).unwrap();
        let spec = spec(JobKind::Move, src.clone(), dst.clone());
        let report = plan_jobspec(&spec);
        let writer = Arc::new(OutputWriter::into_writer(
            OutputMode::Quiet,
            Box::new(std::io::sink()),
        ));
        let code = apply_actions(&spec, report.actions, &writer).await;
        assert!(matches!(code, ExitCode::Success));
        assert_eq!(std::fs::read(dst.join("a.txt")).unwrap(), b"moved");
        assert!(!src.join("a.txt").exists(), "a move left its source");
    }
}
