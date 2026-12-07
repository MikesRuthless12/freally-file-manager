//! Tauri commands — the thin glue between the Svelte frontend and
//! the `freally-core` engine.
//!
//! Each command is kept as small as it can be: validate input,
//! translate to an engine call, spawn a runner task (for long-running
//! work), return an id or a DTO. Long-running work never blocks the
//! frontend: the `start_*` commands return the list of job ids as
//! soon as the queue knows about them, and progress flows back via
//! the Tauri event bus.

use std::path::{Path, PathBuf};
use std::str::FromStr;

use freally_core::{CopyOptions, JobKind};
use tauri::{AppHandle, Emitter, State};

use crate::ipc::{CopyOptionsDto, FileIconDto, JobDto};
use crate::ipc_safety::{err_string, validate_ipc_path, validate_ipc_paths};
use crate::shell::enqueue_jobs;
use crate::state::AppState;

/// Start one or more copy jobs. Each source path becomes its own
/// job; the destination is the same folder for all of them (the
/// frontend picks it via the dialog plugin).
///
/// Returns the list of newly-allocated job ids in the same order as
/// `sources`. The UI can cross-reference these with subsequent
/// `job-added` / `job-progress` events.
#[tauri::command]
pub async fn start_copy(
    sources: Vec<String>,
    destination: String,
    options: Option<CopyOptionsDto>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<u64>, String> {
    // Phase 17f — moved off `eprintln!` so production builds don't
    // surface user paths on stderr; opt in via `RUST_LOG=freally=debug`.
    tracing::debug!(
        target: "freally::ipc",
        source_count = sources.len(),
        "start_copy begin",
    );
    enqueue(
        JobKind::Copy,
        sources,
        destination,
        options.unwrap_or_default(),
        app,
        state,
    )
    .await
}

/// Start one or more move jobs. Same shape as `start_copy`.
#[tauri::command]
pub async fn start_move(
    sources: Vec<String>,
    destination: String,
    options: Option<CopyOptionsDto>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<u64>, String> {
    enqueue(
        JobKind::Move,
        sources,
        destination,
        options.unwrap_or_default(),
        app,
        state,
    )
    .await
}

async fn enqueue(
    kind: JobKind,
    sources: Vec<String>,
    destination: String,
    options: CopyOptionsDto,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<u64>, String> {
    if sources.is_empty() {
        return Err("err-source-required".to_string());
    }
    // Phase 17e — route the destination through the IPC gate so
    // U+FFFD-laden strings (lossy WTF-16 → UTF-8 coercion at the
    // Tauri serde boundary) are rejected before any history row.
    // The earlier shape did `PathBuf::from(destination.trim())` then
    // `validate_path_no_traversal`, which catches `..` + NUL but
    // skips the encoding check; an attacker who could land a
    // U+FFFD payload would slip past `start_copy` even though
    // `destination_free_bytes` (and every other path-typed command)
    // rejects it.
    let dst_root = match crate::ipc_safety::validate_ipc_path(&destination) {
        Ok(p) => p,
        Err(e) => {
            tracing::debug!(
                target: "freally::ipc",
                kind = ?kind,
                err_key = e.localized_key(),
                "destination rejected at IPC gate",
            );
            return Err(e.localized_key().to_string());
        }
    };
    // Pre-flight that the destination exists *and* is a directory.
    // Without this synchronous check the engine would later surface
    // a low-level NotFound / NotADirectory deep inside the runner,
    // by which point the caller has already received a job-id and
    // started rendering progress UI for a copy that's about to
    // fail-fast on the very first file. Reject at the IPC boundary
    // so the frontend can toast a typed error before the queue
    // accepts the job.
    if !dst_root.is_dir() {
        tracing::debug!(
            target: "freally::ipc",
            kind = ?kind,
            "destination not a directory",
        );
        return Err("err-destination-not-directory".to_string());
    }

    // Phase 12: per-enqueue `CopyOptionsDto` overrides come from the
    // frontend's drop-dialog and still win (highest precedence);
    // anything the UI didn't set falls back to the live Settings
    // snapshot so defaults hot-reload from Settings → General /
    // Transfer without a restart. `effective_buffer_size` clamps to
    // the engine's window.
    let settings = job_settings(&options, &state.settings_snapshot());
    let mut copy_opts = apply_options(&options, &settings)?;
    copy_opts.resume_since_ms = options.resume_since_ms;
    let verifier = resolve_verifier(&options, &settings)?;
    let collision_policy = parse_collision_policy(options.collision.as_deref())?;
    let error_policy = parse_error_policy(options.on_error.as_ref(), &settings);
    // FFM-M18 — the destination decides the worker count, so a
    // per-drive override actually reaches the engine.
    let tree_concurrency = job_concurrency(&options, &settings, &state.queues, dst_root.as_path());
    // Phase 14a: filters only make sense for Copy jobs (Move is
    // rename-with-copy-fallback; filtering the fallback copy while
    // the rename path ignored them would be a surprising split).
    let filters = if matches!(kind, JobKind::Copy) {
        resolve_filters(&settings)
    } else {
        None
    };

    // Phase 17e — same gate the destination went through. Filter
    // out fully-empty entries (a stray empty drag-drop payload
    // shouldn't take down the whole batch), then validate the
    // remainder through the IPC gate which adds the U+FFFD encoding
    // check on top of `..`/NUL. If every entry filtered out, surface
    // `err-source-empty`.
    let raw_srcs: Vec<&str> = sources
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if raw_srcs.is_empty() {
        return Err("err-source-empty".to_string());
    }
    let srcs: Vec<PathBuf> = match crate::ipc_safety::validate_ipc_paths(&raw_srcs) {
        Ok(v) => v,
        Err(e) => {
            tracing::debug!(
                target: "freally::ipc",
                kind = ?kind,
                err_key = e.localized_key(),
                "source rejected at IPC gate",
            );
            return Err(e.localized_key().to_string());
        }
    };
    Ok(enqueue_jobs(
        &app,
        state.inner(),
        kind,
        srcs,
        &dst_root,
        copy_opts,
        verifier,
        collision_policy,
        error_policy,
        tree_concurrency,
        filters,
    ))
}

/// Phase 13c — resolve `ConcurrencyChoice` from settings into a
/// concrete worker count. `Auto` asks `freally_platform` for a
/// storage-class-aware recommendation (SSD → up to 8; spinning → 1
/// to avoid seek thrash). `Manual(n)` clamps to `[1, 16]` via the
/// settings crate's own `resolved()`.
/// A job's options as Settings make them, with no per-job override: what a
/// drop on the main window gets.
pub(crate) struct SettingsJobOptions {
    pub copy_opts: CopyOptions,
    pub verifier: Option<freally_core::Verifier>,
    pub error_policy: freally_core::ErrorPolicy,
    pub tree_concurrency: Option<usize>,
    pub filters: Option<freally_core::FilterSet>,
}

/// [`SettingsJobOptions`] for a `kind` job into `dst_root`.
pub(crate) fn settings_job_options(
    settings: &freally_settings::Settings,
    queues: &freally_core::QueueRegistry,
    dst_root: &Path,
    kind: JobKind,
) -> Result<SettingsJobOptions, String> {
    let none = CopyOptionsDto::default();
    Ok(SettingsJobOptions {
        copy_opts: apply_options(&none, settings)?,
        verifier: resolve_verifier(&none, settings)?,
        error_policy: parse_error_policy(None, settings),
        tree_concurrency: resolve_concurrency_for(settings, Some(queues), Some(dst_root)),
        filters: if matches!(kind, JobKind::Copy) {
            resolve_filters(settings)
        } else {
            None
        },
    })
}

/// [`SettingsJobOptions`] for a scripted enqueue (`--enqueue
/// --destination`): verified and kept as Settings say, but with the
/// engine's fixed collision and error policies and no filter, so a script
/// gets the same result every run and its list is copied whole (Gemini's
/// review, B-74).
pub(crate) fn scripted_job_options(
    settings: &freally_settings::Settings,
    queues: &freally_core::QueueRegistry,
    dst_root: &Path,
    kind: JobKind,
) -> Result<SettingsJobOptions, String> {
    Ok(SettingsJobOptions {
        error_policy: freally_core::ErrorPolicy::default(),
        filters: None,
        ..settings_job_options(settings, queues, dst_root, kind)?
    })
}

/// What a History re-run enqueues: the row's kind, its source, the root it
/// copied into, and the options Settings make now.
pub(crate) struct RerunPlan {
    pub kind: JobKind,
    pub sources: Vec<PathBuf>,
    pub dst_root: PathBuf,
    pub options: SettingsJobOptions,
}

/// The re-run of a History row. Its stored paths pass the same checks as a
/// path from the window, its destination must still be a folder, and its
/// options come from Settings, as a new job's do (Gemini's review, B-74).
pub(crate) fn rerun_plan(
    kind: &str,
    src_root: &Path,
    job_dst: &Path,
    items: &[PathBuf],
    settings: &freally_settings::Settings,
    queues: &freally_core::QueueRegistry,
) -> Result<RerunPlan, String> {
    let kind = match kind {
        "copy" => JobKind::Copy,
        "move" => JobKind::Move,
        other => return Err(format!("history rerun: unsupported job kind `{other}`")),
    };
    if job_dst.as_os_str().is_empty() {
        return Err("err-destination-empty".to_string());
    }
    for path in [src_root, job_dst]
        .into_iter()
        .chain(items.iter().map(PathBuf::as_path))
    {
        freally_core::validate_path_no_traversal(path).map_err(|e| {
            crate::ipc_safety::IpcError::from(e)
                .localized_key()
                .to_string()
        })?;
    }
    // A job of several items: its items, into its destination as it is.
    // `src_root` is then only the folder they came from, and copying it
    // would take every file in it (owner, 2026-12-02).
    let dst_root = if items.is_empty() {
        rerun_destination_root(src_root, job_dst)
    } else {
        job_dst.to_path_buf()
    };
    if !dst_root.is_dir() {
        return Err("err-destination-not-directory".to_string());
    }
    let options = settings_job_options(settings, queues, &dst_root, kind)?;
    Ok(RerunPlan {
        kind,
        sources: if items.is_empty() {
            vec![src_root.to_path_buf()]
        } else {
            items.to_vec()
        },
        dst_root,
        options,
    })
}

#[cfg(test)]
mod settings_job_options_tests {
    use super::*;

    /// Owner, 2026-12-02: with Freally as the default copy handler, a
    /// shortcut dragged into a folder that already held one of its name was
    /// neither asked about nor moved: the hand-off starts its job with no
    /// clash rule, and none meant the engine's default, Skip. A job started
    /// from the window with no rule asks, as Windows does and as the
    /// window's own job options do.
    #[test]
    fn a_job_with_no_clash_rule_asks() {
        use freally_core::CollisionPolicy;
        assert_eq!(parse_collision_policy(None), Ok(CollisionPolicy::Prompt));
        assert_eq!(
            parse_collision_policy(Some("")),
            Ok(CollisionPolicy::Prompt)
        );
        assert_eq!(
            parse_collision_policy(Some("skip")),
            Ok(CollisionPolicy::Skip)
        );
    }

    /// B-34 (Gemini, 2026-12-01): the Drop Stack built its jobs' options by
    /// hand, so it verified nothing, kept no timestamps, used no fast-copy
    /// hook and ignored the error policy and concurrency Settings name.
    #[test]
    fn a_drop_stack_job_takes_the_settings() {
        let mut settings = freally_settings::Settings::default();
        settings.transfer.verify = freally_settings::VerifyChoice::Blake3;
        settings.transfer.preserve_timestamps = true;
        settings.advanced.error_policy = freally_settings::ErrorPolicyChoice::Skip;
        let queues = freally_core::QueueRegistry::new();
        let options =
            settings_job_options(&settings, &queues, Path::new("D:/to"), JobKind::Copy).unwrap();
        assert!(options.verifier.is_some(), "verify as Settings say");
        assert!(options.copy_opts.preserve_times, "timestamps kept");
        assert!(
            options.copy_opts.fast_copy_hook.is_some(),
            "the OS fast copy"
        );
        assert!(matches!(
            options.error_policy,
            freally_core::ErrorPolicy::Skip
        ));
        // Auto leaves it to each job's drives (17.5ak); a count Settings
        // name reaches the job.
        assert_eq!(options.tree_concurrency, None);
        settings.transfer.concurrency = freally_settings::ConcurrencyChoice::Manual(6);
        let options =
            settings_job_options(&settings, &queues, Path::new("D:/to"), JobKind::Copy).unwrap();
        assert_eq!(options.tree_concurrency, Some(6));
    }
}

/// Settings as one job sees them: the saved ones, with the job's own
/// choices from the Options tab laid over them. The tab showed ten choices
/// no job received (Gemini's review, B-68). They are laid over before
/// `apply_options` runs, since its sparse, security and snapshot hooks follow
/// the same flags.
pub(crate) fn job_settings(
    dto: &CopyOptionsDto,
    settings: &freally_settings::Settings,
) -> freally_settings::Settings {
    let mut s = settings.clone();
    let t = &mut s.transfer;
    for (choice, slot) in [
        (dto.preserve_sparseness, &mut t.preserve_sparseness),
        (dto.preserve_motw, &mut t.preserve_motw),
        (dto.preserve_resource_forks, &mut t.preserve_resource_forks),
        (dto.preserve_acls, &mut t.preserve_acls),
        (
            dto.preserve_security_metadata,
            &mut t.preserve_security_metadata,
        ),
        (dto.preserve_posix_acls, &mut t.preserve_posix_acls),
        (
            dto.preserve_selinux_contexts,
            &mut t.preserve_selinux_contexts,
        ),
    ] {
        if let Some(v) = choice {
            *slot = v;
        }
    }
    if let Some(bytes) = dto.buffer_size_bytes {
        // `effective_buffer_size` holds it to the engine's window.
        t.buffer_size_bytes = usize::try_from(bytes).unwrap_or(usize::MAX);
    }
    if let Some(c) = dto.concurrency.as_deref() {
        t.concurrency = crate::ipc::parse_concurrency(c);
    }
    if let Some(l) = dto.on_locked.as_deref() {
        t.on_locked = freally_settings::LockedFilePolicyChoice::from_wire(l);
    }
    s
}

/// The job's worker count: a count the job names itself wins over a drive's
/// own; "auto", or no choice, leaves it to the drive and Settings.
pub(crate) fn job_concurrency(
    dto: &CopyOptionsDto,
    settings: &freally_settings::Settings,
    queues: &freally_core::QueueRegistry,
    dst: &Path,
) -> Option<usize> {
    let own = dto
        .concurrency
        .as_deref()
        .is_some_and(|c| c.starts_with("manual-"));
    if own {
        resolve_concurrency_for(settings, None, None)
    } else {
        resolve_concurrency_for(settings, Some(queues), Some(dst))
    }
}

#[cfg(test)]
mod job_override_tests {
    use super::*;

    /// B-68 (Gemini, 2026-12-01): the Options tab showed ten choices no job
    /// received. Each is set against its default here, so none passes by
    /// accident.
    #[test]
    fn the_options_tabs_choices_reach_the_job() {
        let settings = freally_settings::Settings::default();
        let t = &settings.transfer;
        let locked = if matches!(t.on_locked, freally_settings::LockedFilePolicyChoice::Skip) {
            "retry"
        } else {
            "skip"
        };
        let buffer = if t.buffer_size_bytes == 1024 * 1024 {
            4 * 1024 * 1024
        } else {
            1024 * 1024
        };
        let dto = CopyOptionsDto {
            preserve_sparseness: Some(!t.preserve_sparseness),
            preserve_motw: Some(!t.preserve_motw),
            preserve_resource_forks: Some(!t.preserve_resource_forks),
            preserve_acls: Some(!t.preserve_acls),
            preserve_security_metadata: Some(!t.preserve_security_metadata),
            preserve_posix_acls: Some(!t.preserve_posix_acls),
            preserve_selinux_contexts: Some(!t.preserve_selinux_contexts),
            buffer_size_bytes: Some(buffer),
            on_locked: Some(locked.into()),
            ..CopyOptionsDto::default()
        };
        let job = job_settings(&dto, &settings);
        let opts = apply_options(&dto, &job).unwrap();
        assert_eq!(opts.preserve_sparseness, !t.preserve_sparseness);
        assert_eq!(
            opts.sparse_ops.is_some(),
            opts.preserve_sparseness,
            "the sparse hook follows the job"
        );
        assert_eq!(
            opts.preserve_security_metadata,
            !t.preserve_security_metadata
        );
        assert_eq!(opts.meta_policy.preserve_motw, !t.preserve_motw);
        assert_eq!(
            opts.meta_policy.preserve_resource_forks,
            !t.preserve_resource_forks
        );
        assert_eq!(opts.meta_policy.preserve_posix_acls, !t.preserve_posix_acls);
        assert_eq!(
            opts.meta_policy.preserve_selinux,
            !t.preserve_selinux_contexts
        );
        assert_eq!(
            opts.meta_policy.preserve_nt_acls,
            cfg!(windows) && !t.preserve_acls
        );
        assert_eq!(opts.buffer_size as u64, buffer);
        assert_eq!(
            format!("{:?}", opts.on_locked).to_lowercase(),
            locked,
            "the job's locked-file policy"
        );
    }

    /// A job's own thread count wins over a drive's; its "auto", or none,
    /// leaves the drive's.
    #[test]
    fn a_jobs_own_thread_count_wins_over_the_drives() {
        let settings = freally_settings::Settings::default();
        let queues = freally_core::QueueRegistry::new();
        queues.set_affinity_groups(vec![freally_core::AffinityGroup {
            name: "d".into(),
            prefixes: vec![std::path::PathBuf::from("D:/to")],
            workers: Some(3),
        }]);
        let dst = Path::new("D:/to/x");
        let manual = CopyOptionsDto {
            concurrency: Some("manual-8".into()),
            ..CopyOptionsDto::default()
        };
        assert_eq!(
            job_concurrency(&manual, &job_settings(&manual, &settings), &queues, dst),
            Some(8)
        );
        let auto = CopyOptionsDto {
            concurrency: Some("auto".into()),
            ..CopyOptionsDto::default()
        };
        assert_eq!(
            job_concurrency(&auto, &job_settings(&auto, &settings), &queues, dst),
            Some(3)
        );
        let none = CopyOptionsDto::default();
        assert_eq!(job_concurrency(&none, &settings, &queues, dst), Some(3));
    }
}

/// Worker count for a job landing at `dst`.
///
/// FFM-M18 — a queue-affinity group whose `workers` is non-zero
/// overrides the global `transfer.concurrency` for destinations it
/// claims, which is what makes "this one is really a spinning disk,
/// serialise it" (`workers = 1`) expressible per-drive rather than
/// only globally.
///
/// The override is read from the **live registry** rather than
/// re-derived from `settings.queue.affinity_groups`. `route()` already
/// resolves the same longest-prefix rule there, and
/// `set_affinity_groups` normalises the list on the way in (trimming
/// names, dropping duplicates) — so a second implementation reading
/// the raw TOML would silently disagree the moment normalisation
/// dropped a group that is still on disk.
pub fn resolve_concurrency_for(
    settings: &freally_settings::Settings,
    queues: Option<&freally_core::QueueRegistry>,
    dst: Option<&Path>,
) -> Option<usize> {
    use freally_settings::ConcurrencyChoice;
    if let (Some(queues), Some(dst)) = (queues, dst)
        && let Some((_, _, Some(workers))) = queues.affinity_match(dst)
    {
        return Some(workers as usize);
    }
    match settings.transfer.concurrency {
        // Auto: each job's own drives decide, where its source and its
        // destination are known (`runner::tree_workers`, 17.5ak).
        ConcurrencyChoice::Auto => None,
        ConcurrencyChoice::Manual(_) => Some(
            settings
                .transfer
                .concurrency
                .resolved(freally_platform::topology::DEFAULT_TREE_WORKERS as u8)
                as usize,
        ),
    }
}

/// Phase 14a — translate the persisted `FilterSettings` into the
/// engine's `FilterSet`, or `None` when filtering is disabled or
/// every field is at its default. Unix epoch seconds become
/// `SystemTime` via `UNIX_EPOCH ± abs(secs)` so negative (pre-1970)
/// values translate losslessly.
fn resolve_filters(settings: &freally_settings::Settings) -> Option<freally_core::FilterSet> {
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    let f = &settings.filters;
    if f.is_effectively_empty() {
        return None;
    }
    let to_system_time = |secs: i64| -> SystemTime {
        if secs >= 0 {
            UNIX_EPOCH + Duration::from_secs(secs as u64)
        } else {
            UNIX_EPOCH - Duration::from_secs(secs.unsigned_abs())
        }
    };
    Some(freally_core::FilterSet {
        include_globs: f.include_globs.clone(),
        exclude_globs: f.exclude_globs.clone(),
        min_size_bytes: f.min_size_bytes,
        max_size_bytes: f.max_size_bytes,
        min_mtime: f.min_mtime_unix_secs.map(to_system_time),
        max_mtime: f.max_mtime_unix_secs.map(to_system_time),
        skip_hidden: f.skip_hidden,
        skip_system: f.skip_system,
        skip_readonly: f.skip_readonly,
    })
}

fn parse_collision_policy(raw: Option<&str>) -> Result<freally_core::CollisionPolicy, String> {
    use freally_core::CollisionPolicy;
    // No rule asks, as Windows does and as the window's own job options
    // do. It meant the engine's default, Skip: with Freally as the copy
    // handler, a file dragged onto one of its name was silently skipped,
    // and a move left it where it was (owner, 2026-12-02).
    let Some(s) = raw else {
        return Ok(CollisionPolicy::Prompt);
    };
    match s {
        "" => Ok(CollisionPolicy::Prompt),
        "skip" => Ok(CollisionPolicy::Skip),
        "overwrite" => Ok(CollisionPolicy::Overwrite),
        "overwrite-if-newer" => Ok(CollisionPolicy::OverwriteIfNewer),
        "keep-both" => Ok(CollisionPolicy::KeepBoth),
        "prompt" => Ok(CollisionPolicy::Prompt),
        // FFM-M06 — content-aware auto-policies.
        "skip-identical-else-prompt" => Ok(CollisionPolicy::SkipIdenticalElsePrompt),
        "skip-identical-else-overwrite" => Ok(CollisionPolicy::SkipIdenticalElseOverwrite),
        other => Err(format!("unknown collision policy: {other}")),
    }
}

fn parse_error_policy(
    raw: Option<&crate::ipc::ErrorPolicyDto>,
    settings: &freally_settings::Settings,
) -> freally_core::ErrorPolicy {
    use crate::ipc::ErrorPolicyDto;
    use freally_core::ErrorPolicy;
    match raw {
        Some(ErrorPolicyDto::Ask) => ErrorPolicy::Ask,
        Some(ErrorPolicyDto::Skip) => ErrorPolicy::Skip,
        Some(ErrorPolicyDto::Abort) => ErrorPolicy::Abort,
        Some(ErrorPolicyDto::RetryN {
            max_attempts,
            backoff_ms,
        }) => ErrorPolicy::RetryN {
            max_attempts: *max_attempts,
            backoff_ms: *backoff_ms,
        },
        None => match settings.advanced.error_policy {
            freally_settings::ErrorPolicyChoice::Ask => ErrorPolicy::Ask,
            freally_settings::ErrorPolicyChoice::Skip => ErrorPolicy::Skip,
            freally_settings::ErrorPolicyChoice::Abort => ErrorPolicy::Abort,
            freally_settings::ErrorPolicyChoice::RetryN {
                max_attempts,
                backoff_ms,
            } => ErrorPolicy::RetryN {
                max_attempts,
                backoff_ms,
            },
        },
    }
}

fn apply_options(
    dto: &CopyOptionsDto,
    settings: &freally_settings::Settings,
) -> Result<CopyOptions, String> {
    // Start from the engine's `CopyOptions::default()`, then layer on
    // Settings (Phase 12 baseline), then the per-enqueue DTO (UI
    // override). DTO-level `Some(_)` always wins so individual copies
    // can still opt out of Settings on a case-by-case basis.
    let mut opts = CopyOptions {
        buffer_size: settings.transfer.effective_buffer_size(),
        fsync_on_close: settings.transfer.fsync_on_close,
        preserve_times: settings.transfer.preserve_timestamps,
        preserve_permissions: settings.transfer.preserve_permissions,
        preserve_sparseness: settings.transfer.preserve_sparseness,
        // A destination too long for Windows: kept long, shortened or
        // refused, as Settings ▸ Transfer says (owner, 2026-11-21).
        long_paths: match settings.path_translation.long_path_strategy {
            freally_settings::LongPathChoice::Win32LongPath => {
                freally_core::LongPathStrategy::Win32LongPath
            }
            freally_settings::LongPathChoice::Truncate => freally_core::LongPathStrategy::Truncate,
            freally_settings::LongPathChoice::Reject => freally_core::LongPathStrategy::Reject,
        },
        // Phase 42 — bridge the new transfer knobs into the engine.
        // Defaults match `CopyOptions::default()`; users can change
        // them via Settings.
        paranoid_verify: settings.transfer.paranoid_verify,
        sharing_violation_retries: settings.transfer.sharing_violation_retries,
        sharing_violation_base_delay_ms: settings.transfer.sharing_violation_base_delay_ms,
        // FFM-M23 — carry the source-stability policy into the engine.
        source_stability: match settings.transfer.source_stability {
            freally_settings::SourceStabilityChoice::Off => {
                freally_core::stability::SourceStability::Off
            }
            freally_settings::SourceStabilityChoice::Warn => {
                freally_core::stability::SourceStability::Warn
            }
            freally_settings::SourceStabilityChoice::Recopy => {
                freally_core::stability::SourceStability::Recopy
            }
            freally_settings::SourceStabilityChoice::Fail => {
                freally_core::stability::SourceStability::Fail
            }
        },
        preserve_security_metadata: settings.transfer.preserve_security_metadata,
        meta_policy: freally_core::MetaPolicy {
            preserve_motw: settings.transfer.preserve_motw,
            preserve_xattrs: settings.transfer.preserve_posix_acls,
            preserve_posix_acls: settings.transfer.preserve_posix_acls,
            preserve_selinux: settings.transfer.preserve_selinux_contexts,
            preserve_resource_forks: settings.transfer.preserve_resource_forks,
            appledouble_fallback: settings.transfer.appledouble_fallback,
            // Settings → Transfer → Preserve ACLs: a Windows file's own DACL.
            // Elsewhere the POSIX switch does it, and a pass per file for
            // nothing is not run.
            preserve_nt_acls: cfg!(windows) && settings.transfer.preserve_acls,
        },
        // Phase 13c — an explicit "parallel multi-chunk" opt-in
        // (Settings → Transfer) overrides the reflink-derived strategy
        // with the expert ParallelChunks path. Default off → the
        // reflink mapping stands.
        strategy: if settings.transfer.force_parallel_chunks {
            freally_core::CopyStrategy::ParallelChunks
        } else {
            match settings.transfer.reflink {
                freally_settings::ReflinkPreference::Prefer => freally_core::CopyStrategy::Auto,
                freally_settings::ReflinkPreference::Avoid => freally_core::CopyStrategy::NoReflink,
                freally_settings::ReflinkPreference::Disabled => {
                    freally_core::CopyStrategy::AlwaysAsync
                }
            }
        },
        on_locked: match settings.transfer.on_locked {
            freally_settings::LockedFilePolicyChoice::Ask => freally_core::LockedFilePolicy::Ask,
            freally_settings::LockedFilePolicyChoice::Retry => {
                freally_core::LockedFilePolicy::Retry
            }
            freally_settings::LockedFilePolicyChoice::Skip => freally_core::LockedFilePolicy::Skip,
            freally_settings::LockedFilePolicyChoice::Snapshot => {
                freally_core::LockedFilePolicy::Snapshot
            }
        },
        ..Default::default()
    };

    // Phase 39 — attach the platform fast-copy hook unconditionally.
    // Without this, the engine's reflink + `CopyFileExW` paths are
    // dark and every UI copy falls through to the pure-Rust async
    // loop. Phase 39 bench on Win 11 NVMe: with hook = 2429 MiB/s,
    // without = ~600 MiB/s on a 10 GiB same-volume copy. Stateless
    // unit struct; Arc is effectively free.
    opts.fast_copy_hook = Some(std::sync::Arc::new(freally_platform::PlatformFastCopyHook));

    // Phase 23 — attach the platform extent-introspection hook whenever
    // sparseness preservation is enabled. The hook is stateless (a
    // unit struct) so the Arc is effectively free; the engine skips
    // the sparse pathway at runtime if `detect_extents` reports a
    // fully-dense source.
    if opts.preserve_sparseness {
        opts.sparse_ops = Some(std::sync::Arc::new(freally_platform::PlatformSparseOps));
    }

    // Phase 24 — attach the platform security-metadata hook whenever
    // metadata preservation is enabled. Stateless unit struct, same
    // Arc-is-free pattern. The engine skips the apply pass at
    // runtime if `meta_ops.capture` returns an empty snapshot
    // (vanilla files with no out-of-band streams).
    // ...and for Preserve ACLs on its own: the access list is copied by the
    // same handler (found by the app leg, 2026-11-18: with the security
    // switch off, a copy kept only its folder's rights).
    if opts.preserve_security_metadata || opts.meta_policy.preserve_nt_acls {
        opts.meta_ops = Some(std::sync::Arc::new(freally_platform::PlatformMetaOps));
    }

    // Phase 19b — attach the snapshot bridge whenever the user opted
    // into `Snapshot` (and also eagerly when `Ask` is in effect, so
    // the runner has a hook ready the moment the user resolves the
    // prompt without a second IPC round-trip). The hook is stateless,
    // so the Arc costs nothing when `on_locked == Retry`.
    if matches!(
        opts.on_locked,
        freally_core::LockedFilePolicy::Snapshot | freally_core::LockedFilePolicy::Ask
    ) {
        opts.snapshot_hook = Some(std::sync::Arc::new(
            freally_snapshot::FreallySnapshotHook::new(),
        ));
    }

    if let Some(v) = dto.preserve_times {
        opts.preserve_times = v;
    }
    if let Some(v) = dto.preserve_permissions {
        opts.preserve_permissions = v;
    }
    if let Some(v) = dto.fsync_on_close {
        opts.fsync_on_close = v;
    }
    if let Some(v) = dto.follow_symlinks {
        opts.follow_symlinks = v;
    }
    Ok(opts)
}

fn resolve_verifier(
    dto: &CopyOptionsDto,
    settings: &freally_settings::Settings,
) -> Result<Option<freally_core::Verifier>, String> {
    // Per-enqueue override takes precedence; otherwise read from
    // Settings → Transfer → Verify.
    let name_override = dto
        .verify
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let name = match name_override {
        Some(n) => Some(n.to_string()),
        None => settings
            .transfer
            .verify
            .as_algorithm()
            .map(|s| s.to_string()),
    };
    let Some(name) = name else {
        return Ok(None);
    };
    let algo = freally_hash::HashAlgorithm::from_str(&name)
        .map_err(|e| format!("unknown verify algorithm: {e}"))?;
    Ok(Some(algo.verifier()))
}

#[tauri::command]
pub fn pause_job(id: u64, state: State<'_, AppState>) -> Result<(), String> {
    let (jid, q) =
        find_queue_for_job(id, state.inner()).ok_or_else(|| format!("unknown job id: {id}"))?;
    q.pause_job(jid);
    Ok(())
}

#[tauri::command]
pub fn resume_job(id: u64, state: State<'_, AppState>) -> Result<(), String> {
    let (jid, q) =
        find_queue_for_job(id, state.inner()).ok_or_else(|| format!("unknown job id: {id}"))?;
    q.resume_job(jid);
    Ok(())
}

#[tauri::command]
pub fn cancel_job(id: u64, state: State<'_, AppState>) -> Result<(), String> {
    let (jid, q) =
        find_queue_for_job(id, state.inner()).ok_or_else(|| format!("unknown job id: {id}"))?;
    q.cancel_job(jid);
    Ok(())
}

#[tauri::command]
pub fn remove_job(id: u64, state: State<'_, AppState>) -> Result<(), String> {
    let (jid, q) =
        find_queue_for_job(id, state.inner()).ok_or_else(|| format!("unknown job id: {id}"))?;
    q.remove(jid);
    // Phase 45.7 — if the removed job was the last in a registry
    // queue, drop the now-empty queue from the tab strip. The
    // legacy default queue (id=0) is never pruned.
    if q.id() != freally_core::QueueId::DEFAULT {
        state.queues.prune_empty();
    }
    Ok(())
}

#[tauri::command]
pub fn pause_all(state: State<'_, AppState>) -> Result<(), String> {
    for job in state.queue.snapshot() {
        state.queue.pause_job(job.id);
    }
    for q in state.queues.queues() {
        for job in q.snapshot() {
            q.pause_job(job.id);
        }
    }
    Ok(())
}

#[tauri::command]
pub fn resume_all(state: State<'_, AppState>) -> Result<(), String> {
    for job in state.queue.snapshot() {
        state.queue.resume_job(job.id);
    }
    for q in state.queues.queues() {
        for job in q.snapshot() {
            q.resume_job(job.id);
        }
    }
    Ok(())
}

#[tauri::command]
pub fn cancel_all(state: State<'_, AppState>) -> Result<(), String> {
    for job in state.queue.snapshot() {
        state.queue.cancel_job(job.id);
    }
    for q in state.queues.queues() {
        for job in q.snapshot() {
            q.cancel_job(job.id);
        }
    }
    Ok(())
}

#[tauri::command]
pub fn list_jobs(state: State<'_, AppState>) -> Vec<JobDto> {
    list_jobs_impl(state.inner())
}

/// Implementation of [`list_jobs`]. Public so integration tests can
/// exercise the legacy + registry merge without constructing a real
/// Tauri runtime.
pub fn list_jobs_impl(state: &AppState) -> Vec<JobDto> {
    // Legacy default queue first — every job here surfaces with
    // `queueId = QueueId::DEFAULT (0)`, matching the synthesised
    // default tab the JobListTabs strip renders on top.
    let mut out: Vec<JobDto> = state
        .queue
        .snapshot()
        .iter()
        .map(JobDto::from_job)
        .collect();
    // Phase 45.7 follow-up — also surface registry-routed jobs so
    // they're visible under their respective tabs in JobListTabs.
    // Each registry-queue job's DTO carries the originating queue's
    // id so the frontend's `visibleJobs` filter places it correctly.
    // Phase 45.4+ runner reconciliation will execute these jobs;
    // until then they stay `Pending` but the user can at least see
    // they exist (previously they were enqueued and then invisible).
    for queue in state.queues.queues() {
        let qid = queue.id();
        for job in queue.snapshot() {
            out.push(JobDto::from_job_in_queue(&job, qid));
        }
    }
    out
}

#[tauri::command]
pub fn globals(state: State<'_, AppState>) -> crate::ipc::GlobalsDto {
    crate::runner::build_globals_for_state(state.inner())
}

/// Classify a path for the frontend to pick a Lucide icon. Ships
/// without a native file-icon bridge — Phase 7 extends this with
/// SHGetFileInfo / NSWorkspace / GIO lookups.
///
/// Phase 17e — `path` is gated through [`validate_ipc_path`] before
/// classification. A traversal-laden or empty input renders as the
/// generic icon rather than touching disk; the gate keeps the
/// classifier from leaking enum variants based on a forged input.
#[tauri::command]
pub fn file_icon(path: String) -> FileIconDto {
    match validate_ipc_path(&path) {
        Ok(p) => crate::icon::classify(&p),
        // Stub icon for rejected input so the renderer doesn't crash
        // on a Result; the input path is bad enough that no
        // classification is meaningful.
        Err(_) => FileIconDto {
            kind: "unknown",
            extension: None,
        },
    }
}

/// Reveal a path in the platform's file manager. No-op + Err if
/// the path does not exist.
///
/// Phase 17e — gates `path` through [`validate_ipc_path`] before
/// the platform-specific reveal handler, so a `..`-laden input
/// can't escape the user's intended folder.
#[tauri::command]
pub async fn reveal_in_folder(path: String) -> Result<(), String> {
    let p = validate_ipc_path(&path).map_err(err_string)?;
    // Off the main thread: its look at the path blocks for seconds on a
    // share that's gone, and the window froze (Gemini's review, B-110).
    tokio::task::spawn_blocking(move || crate::reveal::reveal(&p))
        .await
        .map_err(|e| e.to_string())?
}

/// Return all translations for one locale. Falls back to `en` if
/// the requested locale is unknown.
#[tauri::command]
pub fn translations(locale: String) -> std::collections::HashMap<String, String> {
    crate::i18n::translations(&locale)
}

#[tauri::command]
pub fn available_locales() -> Vec<String> {
    crate::i18n::available_locales()
}

#[tauri::command]
pub fn system_locale() -> String {
    crate::i18n::system_locale()
}

/// Phase 45.7 — locate the queue that owns the job with the given
/// wire id. Walks `state.queue` (legacy default) first, then every
/// registry queue. Returns `None` when no queue holds the id.
///
/// Cheap — each `snapshot()` clones a `Vec<Job>` per queue, which is
/// bounded in practice (~thousands at most). Phase 45.4+ runner
/// reconciliation calls this on every `pause_job` / `resume_job` /
/// `cancel_job` / `remove_job` so registry-queue jobs are
/// addressable through the same IPC surface as legacy ones.
pub fn find_queue_for_job(
    id: u64,
    state: &AppState,
) -> Option<(freally_core::JobId, freally_core::Queue)> {
    if let Some(j) = state
        .queue
        .snapshot()
        .into_iter()
        .find(|j| j.id.as_u64() == id)
    {
        return Some((j.id, state.queue.clone()));
    }
    for q in state.queues.queues() {
        if let Some(j) = q.snapshot().into_iter().find(|j| j.id.as_u64() == id) {
            return Some((j.id, q));
        }
    }
    None
}

// ---------------------------------------------------------------------
// Phase 8 — error / collision / error-log commands
// ---------------------------------------------------------------------

/// Resolve an `error-raised` prompt. The Svelte modal calls this
/// with the user's choice; the registry fires the oneshot the
/// engine is awaiting on and logs the decision.
#[tauri::command]
pub fn resolve_error(
    id: u64,
    action: String,
    apply_to_all: Option<bool>,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let act = parse_error_action(&action)?;
    let resolved = state
        .errors
        .resolve(id, act, apply_to_all.unwrap_or(false))?;
    use tauri::Emitter;
    let _ = app.emit(
        crate::ipc::EVENT_ERROR_RESOLVED,
        crate::ipc::ErrorResolvedDto {
            id: resolved.id,
            job_id: resolved.job_id,
            action: crate::errors::action_name(resolved.action),
        },
    );
    Ok(())
}

/// Resolve a `collision-raised` prompt. `rename_to` is required
/// when `resolution == "rename"`; ignored otherwise.
#[tauri::command]
pub fn resolve_collision(
    id: u64,
    resolution: String,
    rename_to: Option<String>,
    apply_to_all: Option<bool>,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let res = parse_collision_resolution(&resolution, rename_to)?;
    let resolved = state
        .collisions
        .resolve(id, res, apply_to_all.unwrap_or(false))?;
    // Phase 34 — audit the user-driven resolution. No-op when audit
    // is disabled.
    let audit_job_id = format!("job-{}", resolved.job_id);
    crate::audit_commands::record_collision_resolved(
        &state.audit,
        &audit_job_id,
        &resolved.src,
        &resolved.dst,
        crate::collisions::resolution_name(&resolved.resolution),
    );
    use tauri::Emitter;
    let _ = app.emit(
        crate::ipc::EVENT_COLLISION_RESOLVED,
        crate::ipc::CollisionResolvedDto {
            id: resolved.id,
            job_id: resolved.job_id,
            resolution: crate::collisions::resolution_name(&resolved.resolution),
        },
    );
    Ok(())
}

/// Snapshot of the in-memory error log, oldest-first. The footer
/// "errors" link opens a drawer that calls this.
#[tauri::command]
pub fn error_log(state: State<'_, AppState>) -> Vec<crate::ipc::LoggedErrorDto> {
    state
        .errors
        .log()
        .into_iter()
        .map(|e| crate::ipc::LoggedErrorDto {
            id: e.id,
            job_id: e.job_id,
            timestamp_ms: e.timestamp_ms,
            src: path_to_string(&e.src),
            dst: path_to_string(&e.dst),
            kind: e.kind,
            localized_key: e.localized_key,
            message: e.message,
            raw_os_error: e.raw_os_error,
            resolution: e.resolution,
        })
        .collect()
}

/// Wipe the in-memory log. Phase 9's SQLite history is untouched.
#[tauri::command]
pub fn clear_error_log(state: State<'_, AppState>) -> Result<(), String> {
    state.errors.clear_log();
    Ok(())
}

/// Export the log to a file. Two formats today; a Phase 12 user-
/// preference switch can pick the default. Writes atomically via
/// `write_then_rename`.
#[tauri::command]
pub async fn error_log_export(
    format: String,
    path: String,
    state: State<'_, AppState>,
) -> Result<u64, String> {
    // Phase 17e — gate the destination path before opening it.
    let dst = validate_ipc_path(&path).map_err(err_string)?;
    let entries = state.errors.log();
    // Up to 10,000 entries formatted and written: off the main thread
    // (Gemini's review, O-21).
    crate::ipc_safety::off_main(move || {
        let body = match format.as_str() {
            "csv" => crate::errors::export_csv(&entries),
            "txt" => crate::errors::export_txt(&entries),
            other => return Err(format!("unknown export format: {other}")),
        };
        let bytes = body.len() as u64;
        std::fs::write(&dst, body).map_err(|e| format!("export write failed: {e}"))?;
        Ok(bytes)
    })
    .await
}

/// Phase 8 follow-up + Phase 17d wiring — "Retry with elevated
/// permissions" button.
///
/// The error registry holds a pending prompt at `id`; we look up
/// its `(src, dst)` and runs a two-tier retry: first the copy is
/// attempted in-process at the current (unprivileged) token via
/// `handle_request` — a transient lock or a since-relaxed ACL may
/// already let it through. If that is refused with a genuine
/// `err-permission-denied`, `elevate::elevated_retry` spawns the
/// `freally-helper` ELEVATED through the OS consent flow (UAC /
/// `pkexec` / `osascript`) and re-runs the copy over a DACL-
/// restricted pipe. Other failures (tainted path, missing source)
/// can't be fixed by elevation, so they surface as-is without a
/// consent prompt. The real UAC dialog is verified manually.
#[tauri::command]
pub async fn retry_elevated(
    id: u64,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<u64, String> {
    use freally_helper::capability::Capability;
    use freally_helper::handle_request;
    use freally_helper::rpc::{Request, Response};

    let (src, dst) = state
        .errors
        .pending_paths(id)
        .ok_or_else(|| "err-helper-unknown-prompt".to_string())?;

    // Tier 1 — try the copy in-process on the blocking pool at the
    // current (unprivileged) token. `handle_request` runs the Phase
    // 17a path-safety bar + capability gate + a synchronous
    // `copy_no_follow`; doing that on the Tauri runtime thread would
    // freeze every other IPC command pinned to the same worker.
    let (src_in, dst_in) = (src.clone(), dst.clone());
    let resp = tokio::task::spawn_blocking(move || {
        let granted = vec![Capability::ElevatedRetry];
        handle_request(
            &Request::ElevatedRetry {
                src: src_in,
                dst: dst_in,
            },
            &granted,
        )
    })
    .await
    .map_err(|e| format!("err-helper-join:{e}"))?;

    // Tier 2 — only a genuine permission denial is worth a consent
    // prompt; escalate via the elevated helper. Any spawn / handshake
    // failure (incl. a cancelled UAC dialog) maps to the existing
    // `retry-elevated-unavailable` key so the UI never hangs.
    let resp = if freally_helper::should_escalate(&resp) {
        crate::elevate::elevated_retry(&src, &dst)
            .await
            .map_err(|_| "retry-elevated-unavailable".to_string())?
    } else {
        resp
    };

    match resp {
        Response::ElevatedRetryOk { bytes } => {
            // The bytes are on disk, but the engine is still parked on
            // this prompt's oneshot: `pending_paths` only peeks, and
            // nothing else resolves it — not this command, and not
            // `ErrorModal.svelte`, which awaits `retryElevated` and
            // never calls `resolveError`. Without this the file's copy
            // task stays blocked and the modal stays open with no sign
            // anything happened; the job only moves again if the user
            // separately clicks Skip.
            //
            // `Skip` is the correct engine action precisely *because*
            // the retry succeeded — the helper already wrote the file,
            // so the engine must not copy it a second time.
            if let Ok(resolved) = state
                .errors
                .resolve(id, freally_core::ErrorAction::Skip, false)
            {
                use tauri::Emitter;
                let _ = app.emit(
                    crate::ipc::EVENT_ERROR_RESOLVED,
                    crate::ipc::ErrorResolvedDto {
                        id: resolved.id,
                        job_id: resolved.job_id,
                        action: crate::errors::action_name(resolved.action),
                    },
                );
            }
            Ok(bytes)
        }
        Response::ElevatedRetryFailed { localized_key, .. } => Err(localized_key),
        Response::PathRejected { localized_key, .. } => Err(localized_key),
        Response::CapabilityDenied { .. } => Err("retry-elevated-unavailable".to_string()),
        other => Err(format!("err-helper-unexpected:{other:?}")),
    }
}

/// Phase 8 follow-up — "Quick hash (SHA-256)" button on the
/// collision modal. Hashes the named path and returns the lowercase
/// hex digest. The Svelte modal calls this on demand for each side
/// of the collision and shows the two digests next to each other so
/// the user can decide overwrite-vs-skip with content evidence
/// rather than just metadata.
///
/// SHA-256 (not BLAKE3) for two reasons: (1) the existing
/// `collision-modal-hash-check` Fluent key promises SHA-256 in
/// every locale; (2) SHA-256 sidecars are the dominant on-disk
/// format users encounter, so showing the same digest the
/// `*.sha256` sidecar carries is what the user expects to compare
/// against.
#[tauri::command]
pub async fn quick_hash_for_collision(path: String) -> Result<String, String> {
    let p = validate_ipc_path(&path).map_err(err_string)?;
    let (events_tx, mut events_rx) = tokio::sync::mpsc::channel(8);
    // Drain the progress channel concurrently — if we kept the rx
    // alive without reading it, the bounded sender would block
    // indefinitely once the 9th progress event tried to enqueue,
    // and `hash_file_async` would never return on files large
    // enough to emit > 8 events.
    let drain = tokio::spawn(async move { while events_rx.recv().await.is_some() {} });
    let report = freally_hash::hash_file_async(
        &p,
        freally_hash::HashAlgorithm::Sha256,
        freally_core::CopyControl::new(),
        events_tx,
    )
    .await
    .map_err(|e| e.to_string())?;
    // Sender drops when `hash_file_async` returns, ending the
    // drain task; await it so we don't leak the join handle.
    let _ = drain.await;
    Ok(report.hex())
}

fn parse_error_action(action: &str) -> Result<freally_core::ErrorAction, String> {
    match action {
        "retry" => Ok(freally_core::ErrorAction::Retry),
        "skip" => Ok(freally_core::ErrorAction::Skip),
        "abort" => Ok(freally_core::ErrorAction::Abort),
        other => Err(format!("unknown error action: {other}")),
    }
}

fn parse_collision_resolution(
    resolution: &str,
    rename_to: Option<String>,
) -> Result<freally_core::CollisionResolution, String> {
    match resolution {
        "skip" => Ok(freally_core::CollisionResolution::Skip),
        "overwrite" => Ok(freally_core::CollisionResolution::Overwrite),
        "rename" => {
            let name =
                rename_to.ok_or_else(|| "rename resolution requires rename_to".to_string())?;
            if name.is_empty() {
                return Err("rename_to must not be empty".to_string());
            }
            // Reject any directory component — keeps the user inside
            // the same parent folder and matches the engine's
            // `CollisionResolution::Rename` contract.
            //
            // Checking only for separators was not enough: on Windows a
            // drive-relative name like `C:evil.dll` has a `Prefix` but no
            // `RootDir`, so it contains neither `/` nor `\` yet
            // `PathBuf::push` still replaces the base path with it. Require
            // the name to be exactly one ordinary component instead, which
            // rejects that, `..`, `.`, and rooted forms in one check.
            let mut comps = Path::new(&name).components();
            let single_normal = matches!(comps.next(), Some(std::path::Component::Normal(_)))
                && comps.next().is_none();
            if !single_normal {
                return Err("rename_to must be a single file name, not a path".to_string());
            }
            Ok(freally_core::CollisionResolution::Rename(name))
        }
        "abort" => Ok(freally_core::CollisionResolution::Abort),
        other => Err(format!("unknown collision resolution: {other}")),
    }
}

fn path_to_string(p: &Path) -> String {
    p.to_string_lossy().to_string()
}

// ---------------------------------------------------------------------
// Phase 9 — SQLite history commands
// ---------------------------------------------------------------------

/// Search the history. Frontend can refine with any subset of
/// filter fields; the handler forwards into
/// [`freally_history::History::search`].
#[tauri::command]
pub async fn history_search(
    filter: Option<crate::ipc::HistoryFilterDto>,
    state: tauri::State<'_, AppState>,
) -> Result<Vec<crate::ipc::HistoryJobDto>, String> {
    let history = require_history(&state)?;
    let filter = filter.unwrap_or_default();
    let f = freally_history::HistoryFilter {
        started_since_ms: filter.started_since_ms,
        started_until_ms: filter.started_until_ms,
        kind: filter.kind,
        status: filter.status,
        text: filter.text,
        limit: filter.limit,
    };
    let rows = history.search(f).await.map_err(|e| e.to_string())?;
    Ok(rows.into_iter().map(history_job_to_dto).collect())
}

/// Fetch the per-item rows attached to one history job. The
/// History drawer calls this when the user clicks a job.
#[tauri::command]
pub async fn history_items(
    row_id: i64,
    state: tauri::State<'_, AppState>,
) -> Result<Vec<crate::ipc::HistoryItemDto>, String> {
    let history = require_history(&state)?;
    let id = freally_history::JobRowId(row_id);
    let rows = history.items_for(id).await.map_err(|e| e.to_string())?;
    Ok(rows.into_iter().map(history_item_to_dto).collect())
}

/// Delete every job older than `days` days. Cascades to the
/// attached `items` rows via the FK rule.
#[tauri::command]
pub async fn history_purge(days: u32, state: tauri::State<'_, AppState>) -> Result<u64, String> {
    let history = require_history(&state)?;
    history
        .purge_older_than(days)
        .await
        .map_err(|e| e.to_string())
}

/// Export the entire history (or a filtered subset) as CSV. Writes
/// to `path` on disk; returns the byte count written.
#[tauri::command]
pub async fn history_export_csv(
    path: String,
    filter: Option<crate::ipc::HistoryFilterDto>,
    state: tauri::State<'_, AppState>,
) -> Result<u64, String> {
    // Phase 17e — gate the destination path before opening it.
    let dst = validate_ipc_path(&path).map_err(err_string)?;
    let history = require_history(&state)?;
    let filter = filter.unwrap_or_default();
    let f = freally_history::HistoryFilter {
        started_since_ms: filter.started_since_ms,
        started_until_ms: filter.started_until_ms,
        kind: filter.kind,
        status: filter.status,
        text: filter.text,
        limit: filter.limit,
    };
    let rows = history.search(f).await.map_err(|e| e.to_string())?;
    let body = freally_history::export_csv(&rows);
    let bytes = body.len() as u64;
    // Written on the blocking pool, not this async worker (Gemini's
    // review, O-21).
    crate::ipc_safety::off_main(move || {
        std::fs::write(&dst, body).map_err(|e| format!("history export write failed: {e}"))
    })
    .await?;
    Ok(bytes)
}

/// Re-run the enqueue described by a history row: its source back into
/// the runner, with the original `dst`'s parent as the destination root,
/// under the options Settings make now ([`rerun_plan`]).
#[tauri::command]
pub async fn history_rerun(
    row_id: i64,
    app: AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<Vec<u64>, String> {
    let history = require_history(&state)?;
    let id = freally_history::JobRowId(row_id);
    let summary = history
        .get(id)
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "history row not found".to_string())?;

    // History rows don't carry the original options; the live Settings
    // (filters included) stand in for them.
    let plan = rerun_plan(
        &summary.kind,
        &summary.src_root,
        &summary.dst_root,
        &crate::runner::items_of(summary.options_json.as_deref()),
        &state.settings_snapshot(),
        &state.queues,
    )?;
    Ok(crate::shell::enqueue_jobs(
        &app,
        state.inner(),
        plan.kind,
        plan.sources,
        &plan.dst_root,
        plan.options.copy_opts,
        plan.options.verifier,
        rerun_collision(&summary.status),
        plan.options.error_policy,
        plan.options.tree_concurrency,
        plan.options.filters,
    ))
}

/// What a re-run does with a file already at the destination. A job a crash
/// interrupted skips the files it already copied whole and redoes the rest
/// (the owner's choice, 2026-12-05: a copy onto the app's own drive keeps no
/// resume journal, so finishing it is a re-run); any other re-run asks, as a
/// new copy does.
pub(crate) fn rerun_collision(status: &str) -> freally_core::CollisionPolicy {
    if status == "interrupted" {
        freally_core::CollisionPolicy::SkipIdenticalElseOverwrite
    } else {
        freally_core::CollisionPolicy::default()
    }
}

/// The folder to hand `enqueue_jobs` so a re-run lands where the first
/// run did. History keeps a job's own destination, the source's name
/// already joined on (`shell::destination_for`); handed back as the
/// folder to copy into, the name was joined twice and the copy landed one
/// folder too deep (found by the app leg, 2026-11-17, `@history.rerun`).
/// A destination not composed that way is taken as it is.
pub fn rerun_destination_root(src_root: &Path, job_dst: &Path) -> PathBuf {
    match job_dst.parent() {
        Some(parent) if crate::shell::destination_for(src_root, parent) == job_dst => {
            parent.to_path_buf()
        }
        _ => job_dst.to_path_buf(),
    }
}

fn require_history(state: &tauri::State<'_, AppState>) -> Result<freally_history::History, String> {
    state
        .inner()
        .history
        .clone()
        .ok_or_else(|| "history-unavailable".to_string())
}

fn history_job_to_dto(s: freally_history::JobSummary) -> crate::ipc::HistoryJobDto {
    crate::ipc::HistoryJobDto {
        row_id: s.row_id,
        kind: s.kind,
        status: s.status,
        started_at_ms: s.started_at_ms,
        finished_at_ms: s.finished_at_ms,
        src_root: s.src_root.to_string_lossy().into_owned(),
        dst_root: s.dst_root.to_string_lossy().into_owned(),
        total_bytes: s.total_bytes,
        files_ok: s.files_ok,
        files_failed: s.files_failed,
        verify_algo: s.verify_algo,
        options_json: s.options_json,
    }
}

/// Phase 10 — lifetime aggregates for the Totals drawer.
#[tauri::command]
pub async fn history_totals(
    since_ms: Option<i64>,
    state: tauri::State<'_, AppState>,
) -> Result<crate::ipc::TotalsDto, String> {
    let history = require_history(&state)?;
    let t = history.totals(since_ms).await.map_err(|e| e.to_string())?;
    Ok(totals_to_dto(t))
}

/// Phase 10 — per-day buckets for the sparkline. `since_ms` should
/// be "30 days ago UTC-midnight" or similar; the handler forwards
/// verbatim.
#[tauri::command]
pub async fn history_daily(
    since_ms: i64,
    state: tauri::State<'_, AppState>,
) -> Result<Vec<crate::ipc::DayTotalDto>, String> {
    let history = require_history(&state)?;
    let rows = history
        .daily_totals(since_ms)
        .await
        .map_err(|e| e.to_string())?;
    Ok(rows
        .into_iter()
        .map(|d| crate::ipc::DayTotalDto {
            date_ms: d.date_ms,
            bytes: d.bytes,
            files: d.files,
            jobs: d.jobs,
        })
        .collect())
}

/// One job out of the history (the history column's Remove); `false`
/// when it was already gone.
#[tauri::command]
pub async fn history_delete(
    row_id: i64,
    state: tauri::State<'_, AppState>,
) -> Result<bool, String> {
    let history = require_history(&state)?;
    history
        .delete_job(freally_history::JobRowId(row_id))
        .await
        .map_err(|e| e.to_string())
}

/// Phase 10 — reset every stored job/item (Clear history, after asking).
/// Cascades to items. Returns the count of `jobs` rows that were deleted.
#[tauri::command]
pub async fn history_clear_all(state: tauri::State<'_, AppState>) -> Result<u64, String> {
    let history = require_history(&state)?;
    history.clear_all().await.map_err(|e| e.to_string())
}

fn totals_to_dto(t: freally_history::Totals) -> crate::ipc::TotalsDto {
    crate::ipc::TotalsDto {
        bytes: t.bytes,
        files: t.files,
        jobs: t.jobs,
        errors: t.errors,
        duration_ms: t.duration_ms,
        by_kind: t
            .by_kind
            .into_iter()
            .map(|(kind, v)| crate::ipc::KindBreakdownDto {
                kind,
                bytes: v.bytes,
                files: v.files,
                jobs: v.jobs,
            })
            .collect(),
    }
}

fn history_item_to_dto(r: freally_history::ItemRow) -> crate::ipc::HistoryItemDto {
    crate::ipc::HistoryItemDto {
        job_row_id: r.job_row_id,
        src: r.src.to_string_lossy().into_owned(),
        dst: r.dst.to_string_lossy().into_owned(),
        size: r.size,
        status: r.status,
        hash_hex: r.hash_hex,
        error_code: r.error_code,
        error_msg: r.error_msg,
        timestamp_ms: r.timestamp_ms,
    }
}

// ---------------------------------------------------------------------
// Phase 12 — Settings + Profile commands
// ---------------------------------------------------------------------

/// Snapshot the live settings. Never fails — missing backing file
/// means the store is holding defaults.
#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> crate::ipc::SettingsDto {
    let s = state.settings_snapshot();
    (&s).into()
}

/// The settings as a fresh install has them, saved nowhere. Settings'
/// Restore Defaults fills the open tab from it as unsaved changes, which
/// Apply or OK saves and Cancel drops (the fleet's Settings bar, the owner
/// 2026-11-17).
#[tauri::command]
pub fn default_settings() -> crate::ipc::SettingsDto {
    (&freally_settings::Settings::default()).into()
}

/// Replace the live settings with a frontend-authored blob. Persists
/// to `settings_path` atomically; subsequent enqueues read the new
/// values from the in-memory `RwLock` without a restart. Returns the
/// resulting DTO so the frontend can re-bind controls in one step
/// (avoids a racy round-trip through a follow-up `get_settings`).
#[tauri::command]
pub fn update_settings(
    dto: crate::ipc::SettingsDto,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<crate::ipc::SettingsDto, String> {
    // The DTO models only the groups the Settings modal renders, and
    // `into_settings` rebuilds everything else from `Default`. Carry
    // the backend-owned groups across so a wholesale replace can't
    // clear a recorded EULA acceptance — or silently discard the
    // user's pinned destinations, repositories, remotes, sync pairs,
    // conflict profiles, schedules, and favorites, none of which the
    // modal can see. See `Settings::carry_backend_owned_from`. Carried
    // from the settings as they are under the lock, not a snapshot taken
    // before it, which lost a save made in between (B-72).
    apply_settings_with(&app, &state, move |current| {
        let mut next = dto.into_settings();
        next.carry_backend_owned_from(current);
        next
    })
}

/// Make `next` the settings: check it, save it, publish it, and apply what
/// each change does at once (the paste hotkey, the clipboard watcher, the
/// shell integration, the bandwidth shape, the audit sink, the tray's
/// language), then audit the change. Settings, Reset and Load Profile all
/// come here: Reset and Load Profile only saved and published, so none of
/// that happened, and a profile's broker went unchecked (Gemini's review,
/// B-32).
fn apply_settings(
    app: &tauri::AppHandle,
    state: &AppState,
    next: freally_settings::Settings,
) -> Result<crate::ipc::SettingsDto, String> {
    apply_settings_with(app, state, move |_| next)
}

/// [`apply_settings`], with the new settings made by `make` from the
/// settings as they are under the lock (B-72).
fn apply_settings_with(
    app: &tauri::AppHandle,
    state: &AppState,
    make: impl FnOnce(&freally_settings::Settings) -> freally_settings::Settings,
) -> Result<crate::ipc::SettingsDto, String> {
    // Persist first — we'd rather keep the old in-memory value if disk
    // write fails than lie to the user that the save succeeded — and under
    // the lock from read to swap, so no other save lands in between (B-72).
    let (prev_snapshot, next, ()) = state.update_settings_with(|current| {
        let next = make(current);
        // Reject a broker address that cannot be dialled, before anything is
        // written. `validate_peerjs_broker` existed, was exported, and was
        // called by nothing — so Settings → Mobile accepted `99999` and
        // handed it to the PeerJS adapter, which fails to connect with
        // nothing on screen saying why.
        //
        // The check belongs here rather than in the panel because this is
        // the one path every save funnels through: the modal, a profile
        // load, and a settings import all end up in `update_settings`, so
        // none of them can smuggle a bad broker past the UI.
        freally_mobile::validate_peerjs_broker(&next.mobile.peerjs_broker)?;
        *current = next;
        Ok(())
    })?;
    // Phase 34 — fingerprint both the prior and next settings for a
    // SettingsChanged audit record. The record call is a no-op when the
    // sink is idle.
    // The tray speaks the chosen language: rebuilt when it changes.
    let language_changed = prev_snapshot.general.language != next.general.language;
    let before_hash = crate::audit_commands::settings_fingerprint(&prev_snapshot);
    let after_hash = crate::audit_commands::settings_fingerprint(&next);
    // The prior shortcut state, to decide whether to rebind.
    let (prev_enabled, prev_combo, prev_watcher_enabled, prev_intercept_copy, prev_context_menu) = (
        prev_snapshot.general.paste_shortcut_enabled,
        prev_snapshot.general.paste_shortcut.clone(),
        prev_snapshot.general.clipboard_watcher_enabled,
        prev_snapshot.shell.intercept_default_copy,
        prev_snapshot.shell.context_menu_enabled,
    );
    // Rebind the paste hotkey only when its state actually changed —
    // re-registering the same combo can fail on some platforms and
    // we'd rather the whole `update_settings` call stay green if the
    // user flipped an unrelated field.
    let next_enabled = next.general.paste_shortcut_enabled;
    let next_combo = next.general.paste_shortcut.clone();
    if (prev_enabled != next_enabled || prev_combo != next_combo)
        && let Err(e) =
            crate::global_paste::rebind_paste_shortcut(app, &prev_combo, &next_combo, next_enabled)
    {
        // Don't fail `update_settings` — the new combo is on disk;
        // the user just can't use it until they fix the conflict.
        // A toast through `toast-shortcut-rebind-failed` would be
        // nice but the DTO doesn't carry toasts back.
        eprintln!("[paste-hotkey] rebind failed: {e}");
    }
    // Start / stop the clipboard watcher to match the toggle. Drop
    // semantics on `WatcherHandle` stop the prior task within one
    // poll interval; storing a fresh handle leaves the old one
    // owned by `slot` briefly, which is fine.
    let next_watcher_enabled = next.general.clipboard_watcher_enabled;
    if prev_watcher_enabled != next_watcher_enabled
        && let Ok(mut slot) = state.clipboard_watcher.lock()
    {
        if next_watcher_enabled {
            *slot = Some(crate::clipboard_watcher::spawn(app.clone()));
        } else {
            *slot = None;
        }
    }
    // FFM-M01 — register / unregister the Explorer context-menu handler
    // when its toggle flips, before the interceptor (which references
    // the class this registers). Windows-only; failures are logged, not
    // fatal — the setting is already persisted.
    if prev_context_menu != next.shell.context_menu_enabled
        && let Err(e) =
            crate::shell_commands::sync_context_menu_registration(next.shell.context_menu_enabled)
    {
        eprintln!("[shell-context-menu] {e}");
    }
    // Who copies Explorer's pastes and drops: written where the copy
    // handler inside Explorer reads it, at each paste.
    crate::explorer_hook::write_engine(
        next.shell.paste_engine,
        next.shell.copy_handler_scroll_lock,
    );
    // Apply / revert the copy-verb interceptor when its toggle flips.
    // A failure (e.g. the copy handler DLL isn't registered) is logged;
    // it must not abort the save — the rest of the settings are on disk,
    // and the Settings status line re-probes the true state.
    if prev_intercept_copy != next.shell.intercept_default_copy
        && let Err(e) =
            crate::shell_commands::sync_copy_interceptor(next.shell.intercept_default_copy)
    {
        eprintln!("[shell-intercept] {e}");
    }

    // Phase 21 — re-apply the network settings to the live Shape and
    // emit `shape-rate-changed` so the header badge re-renders. The
    // schedule poller in `lib.rs` covers the minute-tick path; this
    // covers the "user dragged a slider in Settings" path.
    crate::state::apply_network_settings_to_shape(&state.shape, &next.network);
    let _ = app.emit(
        crate::ipc::EVENT_SHAPE_RATE_CHANGED,
        build_shape_rate_dto(state),
    );

    // Phase 34 — hot-swap the audit sink when the audit block
    // changed. Rebuilds with the new config (format / path / WORM)
    // even if only a subset changed — the brief's "seamless toggle"
    // expectation.
    //
    // Drain pending writes before swapping. `AuditSink::record` takes
    // a private mutex, calls `file.flush()` after each write, and
    // releases the mutex before returning — every observed record is
    // already on the kernel by the time the snapshot returns. But a
    // concurrent `record_*` from the runner may have just cloned an
    // `Arc<AuditSink>` via `snapshot()` and is about to call into it
    // *right now*; if we drop the registry slot's reference to the
    // old sink while that call is in flight, the file handle stays
    // alive (the Arc the runner holds keeps it pinned) — but a
    // *new* event after the swap could race with the close on the
    // old handle and land in the new sink with a chained hash that
    // points at content from the previous file, breaking the chain
    // for replay. `AuditRegistry::flush` re-acquires the sink's
    // writer mutex (so it blocks until any in-flight `record()`
    // clears the post-snapshot critical section) and then calls
    // `file.flush()`. That is the correct synchronization primitive
    // here — no wall-clock guess required.
    if prev_snapshot.audit != next.audit {
        state.audit.flush();
        match crate::audit_commands::build_sink(&next.audit) {
            Ok(new_sink) => state.audit.set(new_sink),
            Err(e) => eprintln!("[audit] rebuild sink failed: {e}"),
        }
    }
    if prev_snapshot != next {
        // Record the delta regardless of which group changed. The
        // field name lists the top-level group name(s) affected so a
        // compliance reviewer sees "network.mode flipped" at a glance
        // without round-tripping the full TOML blob.
        let field = diff_setting_groups(&prev_snapshot, &next);
        crate::audit_commands::record_settings_changed(
            &state.audit,
            &field,
            &before_hash,
            &after_hash,
        );
    }

    if language_changed && let Err(e) = crate::rebuild_tray_menu(app) {
        tracing::warn!(error = %e, "the tray menu kept its old language");
    }
    Ok((&next).into())
}

/// Name the top-level settings groups whose sub-fields differ
/// between `before` and `after`. Output is a comma-separated string
/// (`general`, `transfer`, …, `audit`) used as
/// `SettingsChanged.field`.
fn diff_setting_groups(
    before: &freally_settings::Settings,
    after: &freally_settings::Settings,
) -> String {
    let mut groups: Vec<&'static str> = Vec::new();
    if before.general != after.general {
        groups.push("general");
    }
    if before.transfer != after.transfer {
        groups.push("transfer");
    }
    if before.shell != after.shell {
        groups.push("shell");
    }
    if before.secure_delete != after.secure_delete {
        groups.push("secure_delete");
    }
    if before.advanced != after.advanced {
        groups.push("advanced");
    }
    if before.filters != after.filters {
        groups.push("filters");
    }
    if before.updater != after.updater {
        groups.push("updater");
    }
    if before.scan != after.scan {
        groups.push("scan");
    }
    if before.network != after.network {
        groups.push("network");
    }
    if before.conflict_profiles != after.conflict_profiles {
        groups.push("conflict_profiles");
    }
    if before.sync != after.sync {
        groups.push("sync");
    }
    if before.chunk_store != after.chunk_store {
        groups.push("chunk_store");
    }
    if before.drop_stack != after.drop_stack {
        groups.push("drop_stack");
    }
    if before.dnd != after.dnd {
        groups.push("dnd");
    }
    if before.path_translation != after.path_translation {
        groups.push("path_translation");
    }
    if before.power != after.power {
        groups.push("power");
    }
    if before.remotes != after.remotes {
        groups.push("remotes");
    }
    if before.mount != after.mount {
        groups.push("mount");
    }
    if before.audit != after.audit {
        groups.push("audit");
    }
    if before.server != after.server {
        groups.push("server");
    }
    // The twelve below were missing, so a change to any of them wrote a
    // `SettingsChanged` audit record whose `field` read "unchanged" —
    // the caller only emits when `prev != next`, so the record fired but
    // named nothing. A compliance reviewer replaying the log saw an
    // encryption toggle or a "move source to trash" flip recorded as a
    // no-op change, which is worse than no record.
    if before.safety != after.safety {
        groups.push("safety");
    }
    if before.crypt != after.crypt {
        groups.push("crypt");
    }
    if before.merge != after.merge {
        groups.push("merge");
    }
    if before.backup != after.backup {
        groups.push("backup");
    }
    if before.notifications != after.notifications {
        groups.push("notifications");
    }
    if before.mobile != after.mobile {
        groups.push("mobile");
    }
    if before.recovery != after.recovery {
        groups.push("recovery");
    }
    if before.queue != after.queue {
        groups.push("queue");
    }
    if before.repository != after.repository {
        groups.push("repository");
    }
    if before.schedules != after.schedules {
        groups.push("schedules");
    }
    if before.favorites != after.favorites {
        groups.push("favorites");
    }
    if before.eula != after.eula {
        groups.push("eula");
    }
    if groups.is_empty() {
        "unchanged".to_string()
    } else {
        groups.join(",")
    }
}

/// Replace the live settings with `Settings::default()` and persist.
#[tauri::command]
pub fn reset_settings(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<crate::ipc::SettingsDto, String> {
    // "Reset to defaults" resets *preferences*. It must not clear the
    // recorded EULA acceptance (a legal record owned by `eula_accept`)
    // and it must not unregister the user's repositories, remotes, or
    // schedules — orphaning an installed OS schedule the app has
    // forgotten would leave it firing forever with nothing to manage it.
    //
    // The *narrow* carry, not `carry_backend_owned_from`: the wide one
    // also preserves conflict profiles, chunk-store, notification and
    // drop-stack settings, which are ordinary preferences the modal's
    // DTO merely doesn't model. Carrying those here made this command
    // report success while leaving them byte-identical — so a user
    // resetting *because* their webhooks or drop-stack geometry were
    // broken got nothing.
    let mut next = freally_settings::Settings::default();
    next.carry_install_records_from(&state.settings_snapshot());
    apply_settings(&app, &state, next)
}

/// Phase 15 — hit the configured updater endpoint for the current
/// channel, parse the manifest, and report back whether the advertised
/// version is strictly newer than the running binary.
///
/// When `force` is `false`, the 24 h throttle gates the network hit —
/// the reply in that case carries `skippedByThrottle = true` so the UI
/// can render "last checked: X h ago" without lying about having just
/// hit the server. Independent of `force`, a successful fetch bumps
/// the persisted `last_check_unix_secs` timestamp so the next launch
/// check honours the throttle.
///
/// The `endpoint_override` argument lets a debug build point at a local HTTP
/// fixture without mutating `settings.toml`. Production calls pass
/// `None` and the handler composes the endpoint from the first entry
/// of `tauri.conf.json` → `plugins.updater.endpoints` after placeholder
/// substitution.
/// The test fixture's endpoint, honoured in a debug build only: in a shipped
/// one the webview could point the update check at any URL, loopback and
/// the local network included (Gemini's review, S-18).
fn update_endpoint_override(asked: Option<String>, debug_build: bool) -> Option<String> {
    asked.filter(|_| debug_build)
}

#[tauri::command]
pub async fn updater_check_now(
    force: bool,
    endpoint_override: Option<String>,
    state: State<'_, AppState>,
) -> Result<crate::updater::UpdateCheckDto, String> {
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);

    // Snapshot throttle state + channel without holding the lock
    // across the network call.
    let (due, channel, current_ver) = {
        let snap = state.settings_snapshot();
        let due = force || snap.updater.due_for_check(now_secs);
        (
            due,
            snap.updater.channel.as_str().to_string(),
            env!("CARGO_PKG_VERSION").to_string(),
        )
    };

    if !due {
        // Throttle the auto-check path; the UI can still call with
        // `force: true` from the "check now" button.
        return Ok(crate::updater::UpdateCheckDto {
            available_version: String::new(),
            notes: String::new(),
            pub_date: String::new(),
            is_newer: false,
            checked_at_unix_secs: {
                // Echo the stored last-check timestamp so the UI can
                // render "last checked: …".
                state.settings_snapshot().updater.last_check_unix_secs
            },
            skipped_by_throttle: true,
        });
    }

    let endpoint = match update_endpoint_override(endpoint_override, cfg!(debug_assertions)) {
        Some(u) => u,
        None => {
            // Compose from the first configured endpoint. Placeholder
            // substitution matches the format Tauri's plugin expects.
            let tmpl = DEFAULT_UPDATER_ENDPOINT_TEMPLATE.to_string();
            crate::updater::format_endpoint(
                &tmpl,
                &channel,
                crate::updater::current_target_platform()
                    .split('-')
                    .next()
                    .unwrap_or("windows"),
                crate::updater::current_target_platform()
                    .split('-')
                    .nth(1)
                    .unwrap_or("x86_64"),
                &current_ver,
            )
        }
    };

    // The fetch is async and bounded by its own 10 s timeout, so it
    // runs on the runtime directly. It used to be bounced through
    // `spawn_blocking` because the helper was a blocking socket client.
    let manifest = crate::updater::fetch_manifest(&endpoint, Duration::from_secs(10))
        .await
        .map_err(|e| e.to_string())?;

    let is_newer = crate::updater::is_strictly_newer(&manifest.version, &current_ver);

    // Persist the successful check. Only writes if a settings_path
    // was resolved (production launch); tests pass an empty path and
    // the write step is a no-op.
    {
        let path = state.settings_path.as_ref();
        let mut live = state
            .settings
            .write()
            .map_err(|_| "settings-lock-poisoned".to_string())?;
        live.updater.last_check_unix_secs = now_secs;
        if !path.as_os_str().is_empty() {
            let _ = live.save_to(path);
        }
    }

    Ok(crate::updater::UpdateCheckDto {
        available_version: manifest.version,
        notes: manifest.notes,
        pub_date: manifest.pub_date,
        is_newer,
        checked_at_unix_secs: now_secs,
        skipped_by_throttle: false,
    })
}

/// Phase 15 — persist that the user actively dismissed the named
/// version ("skip this release"). The updater UI suppresses banners
/// for exactly that version until a newer one is announced. Passing
/// an empty string clears the dismissal.
#[tauri::command]
pub fn updater_dismiss_version(version: String, state: State<'_, AppState>) -> Result<(), String> {
    let path = state.settings_path.as_ref().clone();
    let mut live = state
        .settings
        .write()
        .map_err(|_| "settings-lock-poisoned".to_string())?;
    live.updater.dismissed_version = version;
    if !path.as_os_str().is_empty() {
        live.save_to(&path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Default manifest endpoint template. Encoded as a constant here
/// (rather than hard-coded in `tauri.conf.json`) so tests that stand
/// up a local HTTP server can override via `endpoint_override` without
/// mutating shipped config. Placeholder grammar:
/// - `{{channel}}` — `"stable"` / `"beta"` from `UpdaterSettings`.
/// - `{{target}}` / `{{arch}}` — OS / CPU from `current_target_platform`.
/// - `{{current_version}}` — `CARGO_PKG_VERSION`.
///
/// Defaults to the `latest.json` the release pipeline already publishes
/// with every tag. It was `https://releases.freally.app/...`, a host
/// that serves nothing — so even once the client could speak TLS there
/// was no manifest at the other end. The published file has exactly the
/// shape [`crate::updater::UpdateManifest`] expects, including platform
/// keys that match `current_target_platform` (`windows-x86_64`,
/// `darwin-aarch64`, `darwin-x86_64`, `linux-x86_64`), so it needs no
/// per-platform placeholders — `format_endpoint` leaves a template with
/// no placeholders alone.
const DEFAULT_UPDATER_ENDPOINT_TEMPLATE: &str =
    "https://github.com/MikesRuthless12/freally-file-manager/releases/latest/download/latest.json";

/// Phase 14 — free bytes available on the volume backing `path`.
/// Powers the preflight check in the UI. Returns `0` when the probe
/// can't resolve the volume (unmounted, permission denied, UNC host
/// offline) so the UI falls through to "unknown — proceed".
#[tauri::command]
pub async fn destination_free_bytes(path: String) -> Result<Option<u64>, String> {
    // Phase 17e — gate the IPC arg before any FS probe.
    let p = validate_ipc_path(&path).map_err(err_string)?;
    let moved = p.clone();
    // `None` when the volume can't be read: answered as 0, it was the same
    // as a full disk, and the preflight let a copy onto one through with a
    // warning (Gemini's review, B-107).
    tokio::task::spawn_blocking(move || freally_platform::free_space_bytes(&moved))
        .await
        .map_err(|e| e.to_string())
}

/// Phase 14 — recursive total size of `paths`. Files are stat'd
/// directly; directories are walked depth-first. The walk bails with
/// `Err("too-large")` once it's counted past `HARD_LIMIT_ENTRIES`
/// entries so a 10 M-file tree doesn't stall the preflight dialog.
/// The UI falls through to "unknown — proceed with warning" on
/// `too-large`; the engine-side reserve check is still the final
/// safety net.
#[tauri::command]
pub async fn path_total_bytes(paths: Vec<String>) -> Result<u64, String> {
    // Phase 17e — gate every IPC arg before the walk. Empty list →
    // typed `EmptyList` Fluent key.
    let validated = validate_ipc_paths(&paths).map_err(err_string)?;
    // Whole-drive walks were spending 30+ seconds in here before
    // the preflight dialog ever appeared, which left the Start
    // button looking frozen. Cap at a small entry count + a hard
    // 2-second wall-clock budget; past either, bail with
    // `too-large` and let the UI fall through to "size unknown,
    // proceed with warning".
    const HARD_LIMIT_ENTRIES: u64 = 20_000;
    const HARD_LIMIT: std::time::Duration = std::time::Duration::from_secs(2);
    tokio::task::spawn_blocking(move || {
        // One deadline for every root, checked inside each walk too
        // (Gemini's review, B-73); the UI knows only "too-large".
        let deadline = std::time::Instant::now() + HARD_LIMIT;
        let mut total: u64 = 0;
        let mut entries: u64 = 0;
        for root in validated {
            let size = walk_size_until(&root, &mut entries, HARD_LIMIT_ENTRIES, Some(deadline))
                .map_err(|e| {
                    if e == "time-budget" {
                        "too-large".to_string()
                    } else {
                        e
                    }
                })?;
            total = total.saturating_add(size);
        }
        Ok(total)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Phase 16 — recursive file enumerator for the pre-seeded activity
/// list. Walks every source path depth-first and returns one
/// `{ path, size }` entry per *file* (directories are skipped; the
/// engine creates them as a side-effect of its per-file copies).
/// Capped at `HARD_LIMIT` entries so a 10 M-file tree doesn't seize
/// up the UI. On overflow, returns whatever had been collected
/// before the cap + an `overflow: true` marker so the frontend can
/// fall back to the old lazy-append mode for truly huge trees.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeFileDto {
    pub path: String,
    pub size: u64,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeEnumerationDto {
    pub files: Vec<TreeFileDto>,
    pub overflow: bool,
}

/// Phase 19 — streaming enumerator. Emits `enumeration-progress`
/// Tauri events every ~200 ms with the current file count so the
/// DropStagingDialog can show a live counter next to the Start
/// button ("Counting files… 47,312") instead of a silent spinner.
/// Same 10 000-entry cap as before — beyond that we stop walking
/// and set `overflow: true`.
pub const EVENT_ENUMERATION_PROGRESS: &str = "enumeration-progress";

#[derive(serde::Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct EnumerationProgressDto {
    pub count: u64,
    pub done: bool,
    pub overflow: bool,
}

#[tauri::command]
pub async fn enumerate_tree_files(
    paths: Vec<String>,
    app: AppHandle,
) -> Result<TreeEnumerationDto, String> {
    // Phase 17f — moved off `eprintln!`. Path bodies stay out of
    // stderr; the count is enough for the diagnostic.
    tracing::debug!(
        target: "freally::ipc",
        path_count = paths.len(),
        "enumerate_tree_files start",
    );
    // Phase 17e — gate every IPC arg before any traversal.
    let validated = validate_ipc_paths(&paths).map_err(err_string)?;
    // Matches the frontend ACTIVITY_LIMIT. Past this the `overflow`
    // flag tells the UI to skip pre-seed; the engine's own walker
    // keeps copying every file regardless of this cap.
    const HARD_LIMIT: usize = 250_000;
    // Emit progress in count-based batches so the IPC bus + the UI
    // renderer don't get slammed. 500 files is big enough that a
    // typical SSD walk fires ~20 ticks in the 10 k cap range — fast
    // enough to feel live, slow enough to stay invisible on the
    // event queue.
    const PROGRESS_EMIT_EVERY: usize = 500;

    tokio::task::spawn_blocking(move || -> Result<TreeEnumerationDto, String> {
        let mut files: Vec<TreeFileDto> = Vec::with_capacity(2_048);
        let mut overflow = false;
        let mut last_emitted_count: usize = 0;
        let mut ctx = StreamingCtx {
            app: &app,
            last_emitted_count: &mut last_emitted_count,
            emit_every: PROGRESS_EMIT_EVERY,
        };
        for root in validated {
            if overflow {
                break;
            }
            walk_files_streaming(&root, &mut files, HARD_LIMIT, &mut overflow, &mut ctx);
        }
        // Final tick so the UI's counter reflects the complete total
        // even if the last incremental tick got suppressed by the
        // rate limiter.
        let _ = app.emit(
            EVENT_ENUMERATION_PROGRESS,
            EnumerationProgressDto {
                count: files.len() as u64,
                done: true,
                overflow,
            },
        );
        // Phase 17f — counts only; user paths stay out of stderr.
        tracing::debug!(
            target: "freally::ipc",
            count = files.len(),
            overflow,
            "enumerate_tree_files done",
        );
        Ok(TreeEnumerationDto { files, overflow })
    })
    .await
    .map_err(|e| e.to_string())?
}

struct StreamingCtx<'a> {
    app: &'a AppHandle,
    last_emitted_count: &'a mut usize,
    emit_every: usize,
}

impl StreamingCtx<'_> {
    fn tick(&mut self, count: usize, overflow: bool) {
        // Count-based batching — only fire when we've added at
        // least `emit_every` files since the last emit. The final
        // emit at the end of the walk closes the gap so the UI's
        // counter lands on the real total.
        if count < *self.last_emitted_count + self.emit_every {
            return;
        }
        let _ = self.app.emit(
            EVENT_ENUMERATION_PROGRESS,
            EnumerationProgressDto {
                count: count as u64,
                done: false,
                overflow,
            },
        );
        *self.last_emitted_count = count;
    }
}

fn walk_files_streaming(
    path: &std::path::Path,
    out: &mut Vec<TreeFileDto>,
    limit: usize,
    overflow: &mut bool,
    ctx: &mut StreamingCtx,
) {
    if *overflow || out.len() >= limit {
        *overflow = true;
        return;
    }
    let meta = match std::fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(_) => return,
    };
    if meta.file_type().is_symlink() {
        return;
    }
    if meta.is_file() {
        out.push(TreeFileDto {
            path: path.to_string_lossy().into_owned(),
            size: meta.len(),
        });
        ctx.tick(out.len(), *overflow);
        return;
    }
    if !meta.is_dir() {
        return;
    }
    walk_dir_entries_streaming(path, out, limit, overflow, ctx);
}

fn walk_dir_entries_streaming(
    path: &std::path::Path,
    out: &mut Vec<TreeFileDto>,
    limit: usize,
    overflow: &mut bool,
    ctx: &mut StreamingCtx,
) {
    // A stack of open folders, not recursion, so a deep tree can't
    // overflow the walking thread's stack; the order stays depth-first
    // (Gemini's review, B-73).
    let Ok(rd) = std::fs::read_dir(path) else {
        return;
    };
    let mut open = vec![rd];
    while let Some(rd) = open.last_mut() {
        let Some(entry) = rd.next() else {
            open.pop();
            continue;
        };
        let Ok(entry) = entry else {
            continue;
        };
        if *overflow || out.len() >= limit {
            *overflow = true;
            return;
        }
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_symlink() {
            continue;
        }
        if ft.is_file() {
            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            out.push(TreeFileDto {
                path: entry.path().to_string_lossy().into_owned(),
                size,
            });
            ctx.tick(out.len(), *overflow);
        } else if ft.is_dir()
            && let Ok(sub) = std::fs::read_dir(entry.path())
        {
            open.push(sub);
        }
    }
}

/// Phase 15 — lightweight per-path metadata for the source-list
/// ordering UI. Returns one `{ is_dir, size }` per input path, in
/// input order. `size` is the file size for files and the recursive
/// tree size for directories (using the same HARD_LIMIT walk as
/// `path_sizes_individual`). `is_dir` is false for files, true for
/// directories, and false for anything we can't classify (broken
/// symlinks, stale UNC shares).
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PathMetaDto {
    pub is_dir: bool,
    pub size: u64,
}

#[tauri::command]
pub async fn path_metadata(paths: Vec<String>) -> Result<Vec<PathMetaDto>, String> {
    // Phase 17f — count-only diagnostic; path bodies stay off stderr.
    tracing::debug!(
        target: "freally::ipc",
        path_count = paths.len(),
        "path_metadata start",
    );
    // Phase 17e — gate the IPC arg list before any FS probe.
    let validated = validate_ipc_paths(&paths).map_err(err_string)?;
    // The DropStagingDialog fires this command as part of the
    // file-order UI, so it has to return within ~2 s even when a
    // user dropped `D:\` with millions of files. A small entry cap
    // + a per-source wall-clock budget keeps the modal responsive;
    // any directory too big to measure lands as `size: u64::MAX`
    // and the UI renders "too large to count".
    const HARD_LIMIT_ENTRIES: u64 = 20_000;
    const HARD_LIMIT: std::time::Duration = std::time::Duration::from_secs(2);
    tokio::task::spawn_blocking(move || {
        let mut out = Vec::with_capacity(validated.len());
        for root in validated {
            let md = std::fs::symlink_metadata(&root).ok();
            let is_dir = md.as_ref().is_some_and(|m| m.is_dir());
            let size = if let Some(m) = md.as_ref() {
                if m.is_file() {
                    m.len()
                } else if m.is_dir() {
                    let mut entries: u64 = 0;
                    let deadline = std::time::Instant::now() + HARD_LIMIT;
                    match walk_size_until(&root, &mut entries, HARD_LIMIT_ENTRIES, Some(deadline)) {
                        Ok(n) => n,
                        Err(e) if e == "too-large" || e == "time-budget" => u64::MAX,
                        Err(_) => 0,
                    }
                } else {
                    0
                }
            } else {
                0
            };
            out.push(PathMetaDto { is_dir, size });
        }
        tracing::debug!(target: "freally::ipc", "path_metadata done");
        Ok(out)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Phase 14e — per-path size probe for the subset picker. Returns
/// one `u64` per input path, in input order. Individual entries
/// that fail to stat (permission denied, stale UNC share) land as
/// `0` rather than aborting the whole batch. Uses the same
/// `HARD_LIMIT_ENTRIES` cap per entry as `path_total_bytes`; any
/// entry that blows it becomes `u64::MAX` so the UI can render
/// "too large to count" for that row.
#[tauri::command]
pub async fn path_sizes_individual(paths: Vec<String>) -> Result<Vec<u64>, String> {
    // Phase 17e — gate every IPC arg before walking.
    let validated = validate_ipc_paths(&paths).map_err(err_string)?;
    const HARD_LIMIT_ENTRIES: u64 = 200_000;
    tokio::task::spawn_blocking(move || {
        let mut out = Vec::with_capacity(validated.len());
        for root in validated {
            let mut entries: u64 = 0;
            let sz = match walk_size_until(&root, &mut entries, HARD_LIMIT_ENTRIES, None) {
                Ok(n) => n,
                Err(e) if e == "too-large" => u64::MAX,
                Err(_) => 0,
            };
            out.push(sz);
        }
        Ok(out)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// The bytes under `root`: every entry counted against `limit`
/// (`"too-large"` past it) and, when a `deadline` is given, the walk
/// stopped there (`"time-budget"`). A stack, not recursion, so a deep
/// tree can't overflow the walking thread's stack; the deadline is
/// checked at every entry, not only between roots (Gemini's review,
/// B-73).
fn walk_size_until(
    root: &std::path::Path,
    entries: &mut u64,
    limit: u64,
    deadline: Option<std::time::Instant>,
) -> Result<u64, String> {
    let mut sum: u64 = 0;
    let mut stack = vec![root.to_path_buf()];
    while let Some(path) = stack.pop() {
        if deadline.is_some_and(|d| std::time::Instant::now() >= d) {
            return Err("time-budget".to_string());
        }
        *entries = entries.saturating_add(1);
        if *entries > limit {
            return Err("too-large".to_string());
        }
        let meta = std::fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
        if meta.is_file() {
            sum = sum.saturating_add(meta.len());
            continue;
        }
        if meta.file_type().is_symlink() || !meta.is_dir() {
            continue;
        }
        // Permission-denied on a sub-tree is non-fatal for preflight
        // — the engine will surface it as a per-file error. Count
        // what we can see.
        let Ok(rd) = std::fs::read_dir(&path) else {
            continue;
        };
        stack.extend(rd.flatten().map(|entry| entry.path()));
    }
    Ok(sum)
}

#[tauri::command]
pub fn list_profiles(
    state: State<'_, AppState>,
) -> Result<Vec<crate::ipc::ProfileInfoDto>, String> {
    let entries = state.profiles.list().map_err(|e| e.to_string())?;
    Ok(entries.iter().map(|p| p.into()).collect())
}

#[tauri::command]
pub fn save_profile(
    name: String,
    state: State<'_, AppState>,
) -> Result<crate::ipc::ProfileInfoDto, String> {
    let mut settings = state.settings_snapshot();
    // Profiles are shareable preference snapshots. Per-install records
    // are machine-specific — the EULA acceptance is a legal record, and
    // repositories / remotes / schedules / favorites / sync pairs /
    // backup sources name paths and OS artifacts that do not exist on
    // whoever opens the profile next. Strip those; the preference
    // groups the modal cannot round-trip (conflict profiles, chunk
    // store, notifications, drop stack, sync defaults) are exactly what
    // a shared profile *should* carry, so they stay.
    settings.carry_install_records_from(&freally_settings::Settings::default());
    let info = state
        .profiles
        .save_replacing(&name, &settings)
        .map_err(|e| e.to_string())?;
    Ok((&info).into())
}

/// A stored profile made ready to apply on this install.
fn prepare_profile(
    mut profile: freally_settings::Settings,
    current: &freally_settings::Settings,
) -> Result<freally_settings::Settings, String> {
    profile.carry_install_records_from(current);
    // An exported profile carries no secret: keep this machine's (S-12).
    profile.keep_secrets_from(current);
    freally_mobile::validate_peerjs_broker(&profile.mobile.peerjs_broker)?;
    Ok(profile)
}

#[cfg(test)]
mod apply_settings_tests {
    use super::*;

    /// B-32 (Gemini, 2026-12-01): loading a profile skipped the checks
    /// saving settings makes; a profile naming a broker the app refuses
    /// (not https, say) was applied as it was.
    #[test]
    fn a_profile_with_a_refused_broker_is_not_applied() {
        let current = freally_settings::Settings::default();
        let mut profile = freally_settings::Settings::default();
        profile.mobile.peerjs_broker = "http://broker.invalid".to_string();
        assert!(freally_mobile::validate_peerjs_broker(&profile.mobile.peerjs_broker).is_err());
        assert!(prepare_profile(profile, &current).is_err());
        assert!(prepare_profile(freally_settings::Settings::default(), &current).is_ok());
    }
}

#[tauri::command]
pub fn load_profile(
    name: String,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<crate::ipc::SettingsDto, String> {
    let profile = state.profiles.load(&name).map_err(|e| e.to_string())?;
    // Symmetric with `save_profile`: a profile carries preferences
    // only. The EULA acceptance is a per-install legal record owned by
    // `eula_accept` — a profile (possibly saved pre-acceptance or on
    // another machine) neither clears nor grants it — and applying a
    // profile must not deregister this install's repositories,
    // remotes, or scheduled runs.
    //
    // Narrow carry: the wide one also re-imposed *this* install's
    // conflict profiles, chunk-store, notification, drop-stack and sync
    // defaults over the profile's, so loading a shared profile silently
    // discarded exactly the settings it was shared to convey.
    let profile = prepare_profile(profile, &state.settings_snapshot())?;
    // Loading a profile also activates it, as Settings' own Apply does.
    apply_settings(&app, &state, profile)
}

#[tauri::command]
pub fn delete_profile(name: String, state: State<'_, AppState>) -> Result<(), String> {
    state.profiles.delete(&name).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn export_profile(
    name: String,
    dest: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    // Phase 17e — gate the destination path before opening it.
    let dst = validate_ipc_path(&dest).map_err(err_string)?;
    state
        .profiles
        .export(&name, &dst)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn import_profile(
    name: String,
    src: String,
    state: State<'_, AppState>,
) -> Result<crate::ipc::ProfileInfoDto, String> {
    // Phase 17e — gate the source path before reading it.
    let src_path = validate_ipc_path(&src).map_err(err_string)?;
    let info = state
        .profiles
        .import(&name, &src_path)
        .map_err(|e| e.to_string())?;
    Ok((&info).into())
}

/// Post-completion action. The frontend calls this once the globals
/// tick shows every job has finished. `action` is one of
/// `keep-open | exit | shutdown | logoff | sleep`. Anything else is
/// a no-op (keeps the app open) so a typo can't nuke a user's work.
///
/// `shutdown` schedules a 30-second delayed shutdown so the user has
/// a moment to cancel (`shutdown /a` in a terminal) if they change
/// their mind; `logoff` and `sleep` fire immediately.
#[tauri::command]
pub fn post_completion_action(action: String, app: AppHandle) -> Result<(), String> {
    use std::process::Command;
    match action.as_str() {
        "keep-open" => Ok(()),
        "exit" => {
            app.exit(0);
            Ok(())
        }
        #[cfg(target_os = "windows")]
        "shutdown" => freally_platform::hide_console(&mut Command::new(
            freally_platform::system_tool("shutdown.exe"),
        ))
        .args(["/s", "/t", "30"])
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string()),
        #[cfg(target_os = "windows")]
        "logoff" => freally_platform::hide_console(&mut Command::new(
            freally_platform::system_tool("shutdown.exe"),
        ))
        .args(["/l"])
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string()),
        #[cfg(target_os = "windows")]
        "sleep" => Command::new(freally_platform::system_tool("rundll32.exe"))
            .args(["powrprof.dll,SetSuspendState", "0,1,0"])
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string()),
        #[cfg(target_os = "macos")]
        "shutdown" => Command::new("osascript")
            .args(["-e", "tell app \"System Events\" to shut down"])
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string()),
        #[cfg(target_os = "macos")]
        "logoff" => Command::new("osascript")
            .args(["-e", "tell app \"System Events\" to log out"])
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string()),
        #[cfg(target_os = "macos")]
        "sleep" => Command::new("osascript")
            .args(["-e", "tell app \"System Events\" to sleep"])
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string()),
        #[cfg(all(unix, not(target_os = "macos")))]
        "shutdown" => Command::new("systemctl")
            .args(["poweroff"])
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string()),
        #[cfg(all(unix, not(target_os = "macos")))]
        "logoff" => Command::new("loginctl")
            .args([
                "terminate-user",
                &freally_platform::current_uid().to_string(),
            ])
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string()),
        #[cfg(all(unix, not(target_os = "macos")))]
        "sleep" => Command::new("systemctl")
            .args(["suspend"])
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string()),
        _ => Ok(()),
    }
}

// ---------------------------------------------------------------------
// Phase 20 — resume journal
// ---------------------------------------------------------------------

/// Snapshot of jobs the journal flagged as unfinished at app start.
/// Returns an empty list when journaling is disabled or the boot
/// sweep found nothing — both are perfectly valid "no work to
/// resume" states.
#[tauri::command]
pub fn pending_resumes(state: State<'_, AppState>) -> Vec<crate::ipc::PendingResumeDto> {
    let guard = state.startup_unfinished.lock().expect("lock poisoned");
    guard
        .iter()
        .map(|u| {
            let last = u
                .files
                .iter()
                .map(|f| f.last_checkpoint_at_ms)
                .max()
                .unwrap_or(0);
            crate::ipc::PendingResumeDto {
                row_id: u.row_id.as_u64(),
                kind: u.record.kind.clone(),
                src_root: u.record.src_root.to_string_lossy().into_owned(),
                dst_root: u
                    .record
                    .dst_root
                    .as_ref()
                    .map(|p| p.to_string_lossy().into_owned()),
                // A job of several items resumes into its destination as it
                // is, with its items (owner, 2026-12-02).
                destination: u.record.dst_root.as_ref().map(|dst| {
                    let into = if u.record.items.is_empty() {
                        rerun_destination_root(&u.record.src_root, dst)
                    } else {
                        dst.clone()
                    };
                    into.to_string_lossy().into_owned()
                }),
                items: u
                    .record
                    .items
                    .iter()
                    .map(|p| p.to_string_lossy().into_owned())
                    .collect(),
                status: u.record.status.as_str().to_string(),
                started_at_ms: u.record.started_at_ms,
                bytes_done: u.record.bytes_done,
                bytes_total: u.record.bytes_total,
                files_done: u.record.files_done,
                files_total: u.record.files_total,
                last_checkpoint_at_ms: last,
            }
        })
        .collect()
}

/// Discard a pending resume — the user picked "Don't resume" on the
/// modal. Removes the journal row + its file checkpoints so the next
/// launch's `pending_resumes()` is empty for this id.
///
/// `row_id` is the `JobRowId` returned by `pending_resumes()`.
#[tauri::command]
pub fn discard_resume(row_id: u64, state: State<'_, AppState>) -> Result<(), String> {
    if let Some(j) = state.journal.as_ref() {
        j.delete_job(freally_journal::JobRowId(row_id))
            .map_err(|e| e.to_string())?;
    }
    state
        .startup_unfinished
        .lock()
        .expect("lock poisoned")
        .retain(|u| u.row_id.as_u64() != row_id);
    Ok(())
}

// ---------------------------------------------------------------------
// Phase 21 — bandwidth shape introspection
// ---------------------------------------------------------------------

/// Snapshot the active bandwidth-shaping rate for the header badge.
///
/// Returns the live `Shape::current_rate` plus a short `source`
/// label so the UI can render "🔻 30 MB/s · scheduled" vs.
/// "🔻 paused · battery". The source is derived from the persisted
/// NetworkSettings, not the OS probes (Phase 21 stubs them); when the
/// per-OS bridges land in Phase 31 the runner-side schedule poller
/// can stamp the live source onto the EVENT_SHAPE_RATE_CHANGED
/// payload directly.
#[tauri::command]
pub fn current_shape_rate(state: State<'_, AppState>) -> crate::ipc::ShapeRateDto {
    build_shape_rate_dto(state.inner())
}

/// Helper used by both the IPC command and the post-`update_settings`
/// emit path. Takes `&AppState` so it doesn't need the `State<'_>`
/// wrapper from Tauri's command surface.
pub(crate) fn build_shape_rate_dto(state: &AppState) -> crate::ipc::ShapeRateDto {
    let snap = state.settings_snapshot();
    let live_rate = state.shape.current_rate().map(|r| r.bytes_per_second());
    // A rule is named only while its condition holds (Gemini's review, B-75).
    let (_, source) = crate::state::shape_rate_and_source(&snap.network);
    crate::ipc::ShapeRateDto {
        bytes_per_second: live_rate,
        source,
    }
}

/// Validate a schedule string from the Settings UI without saving
/// it. Returns the parsed rule count on success, an error message
/// on failure. Lets the textarea show inline feedback as the user
/// types.
#[tauri::command]
pub fn validate_schedule_spec(spec: String) -> Result<usize, String> {
    freally_shape::Schedule::parse(&spec)
        .map(|s| s.rules().len())
        .map_err(|e| e.to_string())
}

// ---------------------------------------------------------------------
// Phase 22 — aggregate conflict dialog v2
// ---------------------------------------------------------------------

/// Render a thumbnail for `path` — a 240×240-ish PNG data URL for
/// images, a file-kind icon descriptor for everything else. Result
/// is cached under `<cache-dir>/thumb-cache/` keyed on
/// `(path, mtime, size, max_dim)` so repeat-opens of the same
/// conflict don't re-decode.
#[tauri::command]
pub async fn thumbnail_for(
    path: String,
    max_dim: Option<u32>,
) -> Result<crate::ipc::ThumbnailDto, String> {
    // Phase 17e — gate the IPC arg before reading the file.
    let p = validate_ipc_path(&path).map_err(err_string)?;
    let dim = max_dim.unwrap_or(crate::thumbnail::DEFAULT_MAX_DIM);
    tokio::task::spawn_blocking(move || crate::thumbnail::thumbnail_for(&p, dim))
        .await
        .map_err(|e| e.to_string())
}

/// Append one rule to a running job's live conflict-resolution
/// set. Returns the current rule count after the append. The UI
/// calls this from the aggregate dialog's bulk-action bar (`Apply
/// to all of this extension`, `Apply to glob…`, `Apply to all
/// remaining`); the runner consults the list before raising any
/// further collision prompts for this job.
#[tauri::command]
pub fn add_conflict_rule(
    job_id: u64,
    pattern: String,
    resolution: String,
    state: State<'_, AppState>,
) -> Result<usize, String> {
    if pattern.trim().is_empty() {
        return Err("err-conflict-rule-empty-pattern".to_string());
    }
    // Compile-check the glob up-front so a malformed pattern can't
    // wedge the running job. The match helper on `ConflictProfile`
    // also refuses malformed patterns silently, but we'd rather
    // surface the error at insertion time.
    globset::Glob::new(&pattern).map_err(|e| format!("err-conflict-rule-invalid-glob: {e}"))?;
    let rule = freally_settings::ConflictRule {
        pattern,
        resolution: freally_settings::ConflictRuleResolution::from_wire(&resolution),
    };
    state.collisions.append_rule(job_id, rule);
    Ok(state
        .collisions
        .rules_for(job_id)
        .map(|p| p.rules.len())
        .unwrap_or(0))
}

/// Snapshot of a running job's live rule list. The profile-save
/// dialog renders this so the user sees what's about to be
/// persisted before clicking Save. Returns an empty
/// `ConflictProfile` when the job has no rules (not an error).
#[tauri::command]
pub fn current_conflict_rules(
    job_id: u64,
    state: State<'_, AppState>,
) -> freally_settings::ConflictProfile {
    state.collisions.rules_for(job_id).unwrap_or_default()
}

/// The saved conflict profiles as Settings lists them: their names
/// (alphabetical) and the one every new job starts with, if any.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConflictProfilesDto {
    pub names: Vec<String>,
    pub active: Option<String>,
}

fn conflict_profiles_listing(
    cp: &freally_settings::ConflictProfileSettings,
) -> ConflictProfilesDto {
    ConflictProfilesDto {
        names: cp.profiles.keys().cloned().collect(),
        active: cp.active.clone(),
    }
}

/// List saved conflict profiles and the active one. Reads from the
/// live settings — same source of truth the runner consults at job
/// start.
#[tauri::command]
pub fn list_conflict_profiles(state: State<'_, AppState>) -> ConflictProfilesDto {
    conflict_profiles_listing(&state.settings_snapshot().conflict_profiles)
}

/// Save `profile` under `name`. Overwrites an existing entry — the
/// UI's save dialog surfaces a "replace existing?" confirmation
/// up-front, so this handler is the force-path. Returns the
/// updated list of profile names.
#[tauri::command]
pub fn save_conflict_profile(
    name: String,
    profile: freally_settings::ConflictProfile,
    state: State<'_, AppState>,
) -> Result<Vec<String>, String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err("err-conflict-profile-empty-name".to_string());
    }
    let path = state.settings_path.as_ref().clone();
    let mut live = state
        .settings
        .write()
        .map_err(|_| "settings-lock-poisoned".to_string())?;
    live.conflict_profiles
        .profiles
        .insert(trimmed.to_string(), profile);
    if !path.as_os_str().is_empty() {
        live.save_to(&path).map_err(|e| e.to_string())?;
    }
    Ok(live.conflict_profiles.profiles.keys().cloned().collect())
}

/// Delete a saved conflict profile. Clears the `active` pointer if
/// it happened to name the profile being deleted.
#[tauri::command]
pub fn delete_conflict_profile(
    name: String,
    state: State<'_, AppState>,
) -> Result<Vec<String>, String> {
    let path = state.settings_path.as_ref().clone();
    let mut live = state
        .settings
        .write()
        .map_err(|_| "settings-lock-poisoned".to_string())?;
    live.conflict_profiles.profiles.remove(&name);
    if live.conflict_profiles.active.as_deref() == Some(&name) {
        live.conflict_profiles.active = None;
    }
    if !path.as_os_str().is_empty() {
        live.save_to(&path).map_err(|e| e.to_string())?;
    }
    Ok(live.conflict_profiles.profiles.keys().cloned().collect())
}

/// Set the currently-active profile. Pass an empty string to clear
/// the active selection (revert to "always prompt").
#[tauri::command]
pub fn set_active_conflict_profile(
    name: String,
    state: State<'_, AppState>,
) -> Result<Option<String>, String> {
    let path = state.settings_path.as_ref().clone();
    let mut live = state
        .settings
        .write()
        .map_err(|_| "settings-lock-poisoned".to_string())?;
    let active = if name.trim().is_empty() {
        None
    } else if live.conflict_profiles.profiles.contains_key(&name) {
        Some(name)
    } else {
        return Err("err-conflict-profile-not-found".to_string());
    };
    live.conflict_profiles.active = active.clone();
    if !path.as_os_str().is_empty() {
        live.save_to(&path).map_err(|e| e.to_string())?;
    }
    Ok(active)
}

/// "Discard all" header button. Clears every unfinished journal row
/// + the in-memory list. Best-effort: a per-row delete failure is
/// surfaced via the returned `Vec<String>` of error messages so the
/// UI can show "discarded N, kept M (errors: …)".
#[tauri::command]
pub fn discard_all_resumes(state: State<'_, AppState>) -> Vec<String> {
    let mut errors = Vec::new();
    let ids: Vec<u64> = state
        .startup_unfinished
        .lock()
        .expect("lock poisoned")
        .iter()
        .map(|u| u.row_id.as_u64())
        .collect();
    if let Some(j) = state.journal.as_ref() {
        for id in &ids {
            if let Err(e) = j.delete_job(freally_journal::JobRowId(*id)) {
                errors.push(format!("row {id}: {e}"));
            }
        }
    }
    state
        .startup_unfinished
        .lock()
        .expect("lock poisoned")
        .clear();
    errors
}

// ---------------------------------------------------------------------
// Phase 29 — destination picker support: list immediate children of a
// directory so the Svelte picker can render one level at a time and
// spring-load its way deeper. Returns only directory entries; files
// are not relevant for a *destination* picker. Hidden entries are
// included — the UI decides whether to filter them.
// ---------------------------------------------------------------------

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirChildDto {
    pub name: String,
    pub path: String,
    /// Readable + writable = valid destination. Surfaces as the
    /// `invalid` flag on the DropTarget so the UI can paint the error
    /// border + tooltip without a second round-trip.
    pub writable: bool,
}

#[tauri::command]
pub async fn list_directory(path: String) -> Result<Vec<DirChildDto>, String> {
    // Phase 17e — gate the IPC arg before traversing the dir.
    let root = validate_ipc_path(&path).map_err(err_string)?;
    tokio::task::spawn_blocking(move || {
        if !root.is_dir() {
            return Err(format!("not a directory: {}", root.display()));
        }
        let mut out: Vec<DirChildDto> = Vec::new();
        let rd = std::fs::read_dir(&root).map_err(|e| e.to_string())?;
        for entry in rd.flatten() {
            let ft = match entry.file_type() {
                Ok(ft) => ft,
                Err(_) => continue,
            };
            if !ft.is_dir() {
                continue;
            }
            let child_path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            // "Writable" probe: on Unix check the mode; on Windows we
            // can't cheaply know without attempting a create, so fall
            // back to `true` and let the actual copy surface the
            // permission error. Read-only dir detection on Windows
            // uses the FILE_ATTRIBUTE_READONLY bit, which is advisory
            // anyway.
            let writable = is_dir_writable(&child_path);
            out.push(DirChildDto {
                name,
                path: child_path.to_string_lossy().into_owned(),
                writable,
            });
        }
        out.sort_by_key(|e| e.name.to_lowercase());
        Ok(out)
    })
    .await
    .map_err(|e| e.to_string())?
}

fn is_dir_writable(p: &std::path::Path) -> bool {
    // Cheap advisory probe. Real permission is only knowable by a
    // create attempt; we defer that to the actual enqueue so the
    // picker stays snappy.
    match std::fs::metadata(p) {
        Ok(md) => !md.permissions().readonly(),
        Err(_) => false,
    }
}

/// Phase 29 — root list for the destination picker. On Windows the
/// "root" is the list of drive letters; on Unix it's just `/`. The
/// picker calls this once on open and then walks children via
/// `list_directory`.
#[tauri::command]
pub async fn list_roots() -> Result<Vec<DirChildDto>, String> {
    tokio::task::spawn_blocking(|| {
        #[cfg(windows)]
        {
            let mut out = Vec::new();
            for letter in b'A'..=b'Z' {
                let p = format!("{}:\\", letter as char);
                let path = std::path::PathBuf::from(&p);
                if path.exists() {
                    out.push(DirChildDto {
                        name: p.clone(),
                        path: p,
                        writable: is_dir_writable(&path),
                    });
                }
            }
            Ok(out)
        }
        #[cfg(not(windows))]
        {
            Ok(vec![DirChildDto {
                name: "/".to_string(),
                path: "/".to_string(),
                writable: is_dir_writable(std::path::Path::new("/")),
            }])
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod access_list_tests {
    use super::*;

    /// S-18 (Gemini, 2026-12-01): the webview could point the update check at
    /// any URL (an override meant for test fixtures). A shipped build ignores it.
    #[test]
    fn a_shipped_build_ignores_the_update_endpoint_override() {
        let asked = Some("http://127.0.0.1:9/x".to_string());
        assert_eq!(update_endpoint_override(asked.clone(), false), None);
        assert_eq!(update_endpoint_override(asked.clone(), true), asked);
    }

    /// The app leg, 2026-11-18 (`@settings.preserve-acls`, red since it was
    /// written): with Preserve ACLs on and the security-metadata switch off
    /// (its default), a copy kept only its folder's rights. The engine had
    /// the policy but no metadata handler: one was attached only for the
    /// security-metadata switch.
    #[test]
    fn preserve_acls_alone_gives_the_engine_what_it_copies_the_access_list_with() {
        let mut settings = freally_settings::Settings::default();
        settings.transfer.preserve_security_metadata = false;
        settings.transfer.preserve_acls = true;
        let opts = apply_options(&CopyOptionsDto::default(), &settings).unwrap();
        assert_eq!(opts.meta_policy.preserve_nt_acls, cfg!(windows));
        assert_eq!(
            opts.meta_ops.is_some(),
            cfg!(windows),
            "the handler that copies it"
        );

        settings.transfer.preserve_acls = false;
        let off = apply_options(&CopyOptionsDto::default(), &settings).unwrap();
        assert!(!off.meta_policy.preserve_nt_acls);
        assert!(off.meta_ops.is_none(), "nothing to copy, no pass per file");
    }
}

#[cfg(test)]
mod conflict_profiles_tests {
    use super::*;

    #[test]
    fn the_listing_names_every_profile_and_the_active_one() {
        let mut cp = freally_settings::ConflictProfileSettings::default();
        assert_eq!(
            conflict_profiles_listing(&cp),
            ConflictProfilesDto {
                names: vec![],
                active: None
            }
        );
        cp.profiles.insert(
            "photos".into(),
            freally_settings::ConflictProfile::default(),
        );
        cp.profiles.insert(
            "archive".into(),
            freally_settings::ConflictProfile::default(),
        );
        cp.active = Some("photos".into());
        assert_eq!(
            conflict_profiles_listing(&cp),
            ConflictProfilesDto {
                names: vec!["archive".into(), "photos".into()],
                active: Some("photos".into()),
            }
        );
    }
}

#[cfg(test)]
mod rerun_plan_tests {
    use super::*;

    fn verifying_settings() -> freally_settings::Settings {
        let mut settings = freally_settings::Settings::default();
        settings.transfer.verify = freally_settings::VerifyChoice::Blake3;
        settings.transfer.preserve_timestamps = true;
        settings.advanced.error_policy = freally_settings::ErrorPolicyChoice::Skip;
        settings.filters.enabled = true;
        settings.filters.skip_hidden = true;
        settings
    }

    /// B-74 (Gemini, 2026-12-01): a re-run from History took the engine's
    /// bare defaults (no verify, no timestamps, no metadata) and enqueued
    /// the stored paths unchecked.
    #[test]
    fn a_rerun_takes_the_settings_and_checks_its_paths() {
        let tmp = tempfile::tempdir().unwrap();
        let out = tmp.path().join("out");
        std::fs::create_dir(&out).unwrap();
        let src = tmp.path().join("src").join("photos");
        let settings = verifying_settings();
        let queues = freally_core::QueueRegistry::new();

        let plan = rerun_plan("copy", &src, &out.join("photos"), &[], &settings, &queues).unwrap();
        assert!(matches!(plan.kind, JobKind::Copy));
        assert_eq!(plan.sources, vec![src.clone()]);
        assert_eq!(plan.dst_root, out);
        assert!(plan.options.verifier.is_some(), "verify as Settings say");
        assert!(plan.options.copy_opts.preserve_times, "timestamps kept");
        assert!(matches!(
            plan.options.error_policy,
            freally_core::ErrorPolicy::Skip
        ));

        let climbing = tmp.path().join("..").join("elsewhere");
        assert!(
            rerun_plan(
                "copy",
                &climbing,
                &out.join("photos"),
                &[],
                &settings,
                &queues
            )
            .is_err()
        );
        assert!(
            rerun_plan(
                "copy",
                &src,
                &climbing.join("photos"),
                &[],
                &settings,
                &queues
            )
            .is_err()
        );
        assert_eq!(
            rerun_plan(
                "copy",
                &src,
                &tmp.path().join("gone").join("photos"),
                &[],
                &settings,
                &queues
            )
            .err()
            .as_deref(),
            Some("err-destination-not-directory")
        );
        assert!(rerun_plan("sync", &src, &out.join("photos"), &[], &settings, &queues).is_err());
    }

    /// Owner, 2026-12-02: a job of several items is shown from the folder
    /// they share. A re-run of it copies its items into its destination,
    /// never that whole folder, and never one folder up.
    #[test]
    fn a_rerun_of_several_items_takes_its_items_not_their_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let out = tmp.path().join("from");
        std::fs::create_dir(&out).unwrap();
        let from = tmp.path().join("elsewhere").join("from");
        let items = vec![from.join("a.zip"), from.join("b.zip")];
        let settings = verifying_settings();
        let queues = freally_core::QueueRegistry::new();
        let plan = rerun_plan("move", &from, &out, &items, &settings, &queues).unwrap();
        assert!(matches!(plan.kind, JobKind::Move));
        assert_eq!(plan.sources, items);
        assert_eq!(
            plan.dst_root, out,
            "the destination as it is, same name or not"
        );
        let climbing = vec![tmp.path().join("..").join("x")];
        assert!(rerun_plan("move", &from, &out, &climbing, &settings, &queues).is_err());
    }

    /// The scripted enqueue (`--enqueue --destination`) keeps its fixed
    /// collision and error policies and applies no filter, but verifies and
    /// keeps metadata as Settings say (B-74).
    #[test]
    fn a_scripted_enqueue_verifies_as_settings_say_and_filters_nothing() {
        let settings = verifying_settings();
        let queues = freally_core::QueueRegistry::new();
        let options =
            scripted_job_options(&settings, &queues, Path::new("D:/to"), JobKind::Copy).unwrap();
        assert!(options.verifier.is_some());
        assert!(options.copy_opts.preserve_times);
        assert!(options.filters.is_none(), "a scripted list is copied whole");
        assert!(matches!(
            options.error_policy,
            freally_core::ErrorPolicy::Abort
        ));
    }
}

#[cfg(test)]
mod reveal_tests {
    use super::*;

    /// B-110 (Gemini, 2026-12-01): "Show in folder" ran on the main thread,
    /// and its look at the path blocks for seconds on a share that's gone.
    #[tokio::test]
    async fn reveal_runs_off_the_main_thread() {
        assert!(
            reveal_in_folder("no-such-file-freally-b110".into())
                .await
                .is_err()
        );
    }
}

#[cfg(test)]
mod free_space_tests {
    use super::*;

    /// B-107 (Gemini, 2026-12-01): the probe answered 0 when it couldn't
    /// tell, the same as a full disk, so the preflight let a copy onto a
    /// full disk through with a warning. "Couldn't tell" is `None`.
    #[tokio::test]
    async fn a_volume_that_cant_be_read_is_unknown_not_full() {
        let here = destination_free_bytes(std::env::temp_dir().to_string_lossy().into_owned())
            .await
            .unwrap();
        assert!(here.is_some_and(|n| n > 0), "{here:?}");
        let nowhere = if cfg!(windows) {
            r"\\no-such-host-freally\share".to_string()
        } else {
            "/no/such/volume/freally".to_string()
        };
        assert_eq!(destination_free_bytes(nowhere).await.unwrap(), None);
    }
}

#[cfg(test)]
mod walk_size_tests {
    use super::*;

    fn tree() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let deep = dir.path().join("a").join("b").join("c");
        std::fs::create_dir_all(&deep).unwrap();
        std::fs::write(dir.path().join("top.bin"), [0u8; 10]).unwrap();
        std::fs::write(dir.path().join("a").join("mid.bin"), [0u8; 20]).unwrap();
        std::fs::write(deep.join("low.bin"), [0u8; 30]).unwrap();
        dir
    }

    /// B-73 (Gemini, 2026-12-01): `path_total_bytes` checked its 2-second
    /// budget only between roots, never inside a walk, and the walkers
    /// recursed once per folder level.
    #[test]
    fn a_walk_counts_every_file_keeps_its_limits_and_its_deadline() {
        let dir = tree();
        let mut entries = 0;
        assert_eq!(
            walk_size_until(dir.path(), &mut entries, 1_000, None),
            Ok(60)
        );
        assert_eq!(entries, 7, "the root, three folders, three files");
        let mut entries = 0;
        assert_eq!(
            walk_size_until(dir.path(), &mut entries, 3, None),
            Err("too-large".to_string())
        );
        // A deadline already gone stops the walk inside it.
        let mut entries = 0;
        let gone = std::time::Instant::now();
        assert_eq!(
            walk_size_until(dir.path(), &mut entries, 1_000, Some(gone)),
            Err("time-budget".to_string())
        );
    }
}

#[cfg(test)]
mod rerun_tests {
    use super::rerun_collision;
    use freally_core::CollisionPolicy;

    /// The owner's choice (2026-12-05): an interrupted copy's re-run finishes
    /// it, skipping the files already copied whole; any other re-run asks.
    #[test]
    fn an_interrupted_job_reruns_skipping_identical_files() {
        assert_eq!(
            rerun_collision("interrupted"),
            CollisionPolicy::SkipIdenticalElseOverwrite
        );
        for status in ["succeeded", "failed", "cancelled"] {
            assert_eq!(
                rerun_collision(status),
                CollisionPolicy::default(),
                "{status}"
            );
        }
    }
}
