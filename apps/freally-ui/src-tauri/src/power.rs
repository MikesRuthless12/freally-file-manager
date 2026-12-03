//! Phase 31 — runner-level power subscriber.
//!
//! Maps `freally_power::PowerEvent`s received on the AppState's
//! `PowerBus` into `pause_all` / `resume_all` / `shape.set_rate`
//! directives, using the user's `PowerPoliciesSettings` as the
//! policy layer.
//!
//! The subscriber maintains just enough bookkeeping to unpause / un-
//! cap cleanly: it remembers whether the current pause/cap was
//! *power-owned* so a later `Continue` doesn't step on a user-
//! initiated pause. If the user manually paused via `pause_all`
//! while the bus was also pausing, the manual pause wins on resume.

use std::collections::HashSet;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use freally_core::{Job, JobId};
use freally_power::{
    PowerAction, PowerPolicies, PowerState, ScopedActions, apply_event, compute_scoped_actions_at,
};
use freally_settings::{PowerPoliciesSettings, PowerRuleChoice, ThermalRuleChoice};
use freally_shape::{ByteRate, Shape};
use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::state::AppState;

/// Tauri event emitted when the power subscriber changes its
/// directive. The frontend listens and renders the header "⏸ Paused
/// — Zoom call detected" badge.
pub const EVENT_POWER_ACTION: &str = "power-action-changed";

/// Tauri-wire form of a [`PowerAction`] announcement. `kind` is
/// `"continue" | "pause" | "cap"`; `reason` is the Fluent-key suffix
/// (e.g. `"on-battery"`) the UI concatenates with `power-reason-`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PowerActionDto {
    pub kind: &'static str,
    pub reason: Option<&'static str>,
    #[serde(rename = "bytesPerSecond")]
    pub bytes_per_second: Option<u64>,
}

impl From<&PowerAction> for PowerActionDto {
    fn from(a: &PowerAction) -> Self {
        match a {
            PowerAction::Continue => Self {
                kind: "continue",
                reason: None,
                bytes_per_second: None,
            },
            PowerAction::Pause { reason } => Self {
                kind: "pause",
                reason: Some(reason.fluent_suffix()),
                bytes_per_second: None,
            },
            PowerAction::Cap {
                bytes_per_second,
                reason,
            } => Self {
                kind: "cap",
                reason: Some(reason.fluent_suffix()),
                bytes_per_second: Some(*bytes_per_second),
            },
        }
    }
}

/// Convert the persisted settings group into the pure-library policy.
fn policies_from_settings(s: &PowerPoliciesSettings) -> PowerPolicies {
    PowerPolicies {
        battery: rule_to_power_battery(s.battery),
        metered: rule_to_power_network(s.metered),
        cellular: rule_to_power_network(s.cellular),
        presentation: rule_to_presentation(s.presentation),
        fullscreen: rule_to_fullscreen(s.fullscreen),
        thermal: rule_to_thermal(s.thermal),
    }
}

fn rule_to_power_battery(r: PowerRuleChoice) -> freally_power::BatteryPolicy {
    match r {
        PowerRuleChoice::Continue => freally_power::BatteryPolicy::Continue,
        PowerRuleChoice::Pause => freally_power::BatteryPolicy::Pause,
        PowerRuleChoice::Cap { bytes_per_second } => {
            freally_power::BatteryPolicy::Cap { bytes_per_second }
        }
    }
}

fn rule_to_power_network(r: PowerRuleChoice) -> freally_power::NetworkPolicy {
    match r {
        PowerRuleChoice::Continue => freally_power::NetworkPolicy::Continue,
        PowerRuleChoice::Pause => freally_power::NetworkPolicy::Pause,
        PowerRuleChoice::Cap { bytes_per_second } => {
            freally_power::NetworkPolicy::Cap { bytes_per_second }
        }
    }
}

fn rule_to_presentation(r: PowerRuleChoice) -> freally_power::PresentationPolicy {
    match r {
        PowerRuleChoice::Continue => freally_power::PresentationPolicy::Continue,
        PowerRuleChoice::Pause => freally_power::PresentationPolicy::Pause,
        PowerRuleChoice::Cap { bytes_per_second } => {
            freally_power::PresentationPolicy::Cap { bytes_per_second }
        }
    }
}

fn rule_to_fullscreen(r: PowerRuleChoice) -> freally_power::FullscreenPolicy {
    match r {
        PowerRuleChoice::Continue => freally_power::FullscreenPolicy::Continue,
        PowerRuleChoice::Pause => freally_power::FullscreenPolicy::Pause,
        PowerRuleChoice::Cap { bytes_per_second } => {
            freally_power::FullscreenPolicy::Cap { bytes_per_second }
        }
    }
}

fn rule_to_thermal(r: ThermalRuleChoice) -> freally_power::ThermalPolicy {
    match r {
        ThermalRuleChoice::Continue => freally_power::ThermalPolicy::Continue,
        ThermalRuleChoice::Pause => freally_power::ThermalPolicy::Pause,
        ThermalRuleChoice::CapPercent { percent } => {
            freally_power::ThermalPolicy::CapPercent { percent }
        }
    }
}

/// Handle returned by [`spawn_power_subscriber`]. Dropping it does
/// nothing; abort the task explicitly via `handle.abort()` if the
/// runner ever needs to tear the subscriber down mid-lifetime.
pub struct PowerSubscriberHandle {
    pub join: tokio::task::JoinHandle<()>,
    /// Flip this to tell the subscriber to exit cleanly on the next
    /// event. Currently used only by tests; production relies on the
    /// tokio runtime dropping all tasks at shutdown.
    pub stop: Arc<AtomicBool>,
}

/// Bookkeeping that the subscriber keeps between events so it can
/// unpause / un-cap cleanly.
#[derive(Debug, Default)]
struct Bookkeeping {
    /// The set of jobs *we* (the power policy) paused. We resume
    /// exactly these on a later transition, so we never step on a job
    /// the user paused manually. Global rules (battery / presentation /
    /// fullscreen / thermal) add every job; the metered/cellular rule
    /// adds only network-bound jobs — a local disk-to-disk copy never
    /// crosses the metered link, so it keeps running.
    power_paused_jobs: HashSet<JobId>,
    /// Last applied bus-driven cap (in bytes/sec). `None` when the
    /// bus isn't capping; `Some(_)` stays set until we revert to the
    /// user's configured rate via `apply_network_settings_to_shape`.
    power_owned_cap: Option<u64>,
}

/// Spawn the power-subscriber task. Returns a handle whose
/// `JoinHandle` completes when the bus's last sender is dropped or
/// the `stop` flag is set.
pub fn spawn_power_subscriber(state: AppState, app: AppHandle) -> PowerSubscriberHandle {
    let mut rx = state.power_bus.subscribe();
    let stop = Arc::new(AtomicBool::new(false));
    let stop_for_task = stop.clone();

    // Enter Tauri's tokio runtime context so the bare `tokio::spawn`
    // below resolves to a `tokio::task::JoinHandle` (matches
    // `PowerSubscriberHandle.join`'s type) AND has a reactor to
    // attach to. From the setup-hook path the call site is OUTSIDE
    // any tokio context, so a bare `tokio::spawn` here would panic
    // with "no reactor running". See shell.rs:89.
    //
    // `clippy::async_yields_async`: yielding the `JoinHandle` is the
    // entire point — we store it in `PowerSubscriberHandle.join` so
    // the caller can `.abort()` or `.await` on shutdown. Awaiting it
    // here would block `block_on` until the subscriber loop exits,
    // which never happens during normal app run.
    #[allow(clippy::async_yields_async)]
    let join = tauri::async_runtime::block_on(async {
        tokio::spawn(async move {
            let power_state = Arc::new(Mutex::new(PowerState::default()));
            let book = Arc::new(Mutex::new(Bookkeeping::default()));
            let mut last_scoped = ScopedActions {
                global: PowerAction::Continue,
                network: PowerAction::Continue,
            };

            // Set while a thermal percent cap waits for a rate to take its
            // percent of: the rules look again every few seconds.
            let mut awaiting_rate = false;

            loop {
                if stop_for_task.load(Ordering::SeqCst) {
                    break;
                }
                // A bus event, or a nudge: a job enqueued or Settings
                // saved. The rules heard only the hardware, so a job
                // started on battery ran on, and a changed rule waited for
                // the next transition (Gemini's review, B-79).
                let ev = tokio::select! {
                    got = rx.recv() => match got {
                        Ok(ev) => Some(ev),
                        Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                        Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {
                            // Lost some intermediate events. No cheap way to
                            // reconcile without re-sampling the probes; the
                            // caller (the poller) re-emits on the next state
                            // change so we'll catch up within one tick.
                            continue;
                        }
                    },
                    () = state.power_nudge.notified() => None,
                    () = tokio::time::sleep(RATE_RETRY), if awaiting_rate => None,
                };

                // The observed state advances even while the rules are
                // off, so turning them on acts on the machine as it is.
                if let Some(ev) = &ev {
                    let mut ps = power_state.lock().expect("power_state lock");
                    apply_event(&mut ps, ev);
                }
                let snap = state.settings_snapshot();
                if !snap.power.enabled {
                    // Power policies disabled — release any power-owned
                    // pause/cap and stop processing.
                    release_power_owned(&state, &app, &book, &snap, &mut last_scoped);
                    awaiting_rate = false;
                    continue;
                }
                let policies = policies_from_settings(&snap.power);
                let current_state = *power_state.lock().expect("power_state lock");
                let rate = thermal_rate(&state.every_queue(), &snap, Instant::now());
                let scoped = compute_scoped_actions_at(&current_state, &policies, rate);
                awaiting_rate = current_state.throttling
                    && matches!(
                        policies.thermal,
                        freally_power::ThermalPolicy::CapPercent { .. }
                    )
                    && rate.is_none();

                // A nudge applies even an unchanged answer: the new jobs
                // are paused by it too.
                if ev.is_some() && scoped == last_scoped {
                    continue;
                }
                apply_scoped(&state, &app, &book, &snap, &scoped);
                last_scoped = scoped;
            }
        })
    });

    PowerSubscriberHandle { join, stop }
}

/// Apply the scoped power actions: `global` (battery / presentation /
/// fullscreen / thermal) to every job, `network` (metered / cellular)
/// to network-bound jobs only. Reconciles the set of jobs *we* paused
/// so a transition resumes exactly those — never a job the user paused
/// manually.
fn apply_scoped(
    state: &AppState,
    app: &AppHandle,
    book: &Arc<Mutex<Bookkeeping>>,
    snap: &freally_settings::Settings,
    scoped: &ScopedActions,
) {
    let mut b = book.lock().expect("bookkeeping lock");

    // The shape (rate cap) is a single global limiter, so a network
    // *Cap* can't be applied per-job — fold a (rare, hand-edited)
    // network cap into the global action for the shape. A network
    // *Pause* stays scoped to network-bound jobs in the loop below.
    let global = match scoped.network {
        PowerAction::Cap { .. } => scoped.global.stricter(scoped.network),
        _ => scoped.global,
    };
    let global_pauses = global.is_pause();
    let network_pauses = scoped.network.is_pause();

    // Per-job pause reconciliation: a job is power-paused when a global
    // rule pauses, OR a network rule pauses and the job is network-bound.
    reconcile_pauses(
        &state.every_queue(),
        &mut b.power_paused_jobs,
        global_pauses,
        network_pauses,
    );

    // Global shape cap (driven by the global/folded action only).
    match global {
        PowerAction::Cap {
            bytes_per_second, ..
        } => {
            apply_shape_cap(&state.shape, bytes_per_second);
            b.power_owned_cap = Some(bytes_per_second);
        }
        PowerAction::Continue | PowerAction::Pause { .. } => {
            if b.power_owned_cap.take().is_some() {
                crate::state::apply_network_settings_to_shape(&state.shape, &snap.network);
            }
        }
    }
    drop(b);

    // Cloud transfers can't pause mid-stream — they cancel. Mirror the
    // network rule onto the cloud registry: while metered/cellular
    // pauses, the start-gate refuses new cloud transfers and any already
    // in flight are aborted (cancel is the cloud equivalent of pausing a
    // local job).
    let cloud_paused = scoped.network.is_pause();
    state.cloud_transfers.set_paused(cloud_paused);
    if cloud_paused {
        state.cloud_transfers.cancel_all();
    }

    // UI badge: the single most-restrictive action across both scopes.
    let badge = scoped.global.stricter(scoped.network);
    let dto = PowerActionDto::from(&badge);
    let _ = app.emit(EVENT_POWER_ACTION, dto);
}

/// How often the rules look again while a thermal percent cap waits for
/// a rate to take its percent of.
const RATE_RETRY: std::time::Duration = std::time::Duration::from_secs(3);

/// The rate a thermal percent cap takes its percent of: the user's own
/// limit, else what the running copies measure now; `None` while nothing
/// has moved yet. The live shape rate served before: `u64::MAX` with no
/// limit set, so the cap held nothing back, and the power cap itself once
/// one held, so each pass shrank it again (Gemini's review, B-79).
fn thermal_rate(
    queues: &[freally_core::Queue],
    snap: &freally_settings::Settings,
    now: Instant,
) -> Option<u64> {
    crate::state::effective_shape_rate(&snap.network)
        .map(|r| r.bytes_per_second())
        .or_else(|| measured_rate(queues, now))
}

/// The bytes a second every running job has averaged since it started;
/// `None` when none has moved.
fn measured_rate(queues: &[freally_core::Queue], now: Instant) -> Option<u64> {
    let total: f64 = queues
        .iter()
        .flat_map(|queue| queue.snapshot())
        .filter(|job| job.state == freally_core::JobState::Running)
        .filter_map(|job| {
            let secs = now.checked_duration_since(job.started_at?)?.as_secs_f64();
            (secs > 0.0).then(|| job.bytes_done as f64 / secs)
        })
        .sum();
    (total >= 1.0).then_some(total as u64)
}

/// A queue job is "network-bound" when its source or destination is a
/// network share (UNC path). The metered/cellular power rule pauses
/// these; a local disk-to-disk copy is left running since it never
/// crosses the metered link. Cloud transfers (S3 / SFTP / WebDAV) run
/// on a separate path — see `cloud_commands` — and are handled there.
/// Pause the jobs `queues` hold that the power rules want paused, and
/// resume the ones this policy paused that they no longer do. `paused` is
/// the set this policy holds; a job the user paused is never in it.
fn reconcile_pauses(
    queues: &[freally_core::Queue],
    paused: &mut HashSet<JobId>,
    global_pauses: bool,
    network_pauses: bool,
) {
    // Every queue: the rules looked only at the legacy one, and every
    // routed copy or move lives in another (Gemini's review, B-28). Job ids
    // share one counter across them, so an id names one job.
    let mut desired: Vec<(freally_core::Queue, JobId)> = Vec::new();
    for queue in queues {
        for job in queue.snapshot() {
            if global_pauses || (network_pauses && is_network_bound(&job)) {
                desired.push((queue.clone(), job.id));
            }
        }
    }
    for (queue, id) in &desired {
        if paused.insert(*id) {
            queue.pause_job(*id);
        }
    }
    let stale: Vec<JobId> = paused
        .iter()
        .copied()
        .filter(|id| !desired.iter().any(|(_, wanted)| wanted == id))
        .collect();
    for id in stale {
        resume_anywhere(queues, id);
        paused.remove(&id);
    }
}

/// Resume job `id` in whichever queue holds it (none, if it has ended).
fn resume_anywhere(queues: &[freally_core::Queue], id: JobId) {
    if let Some(queue) = queues
        .iter()
        .find(|queue| queue.snapshot().iter().any(|job| job.id == id))
    {
        queue.resume_job(id);
    }
}

fn is_network_bound(job: &Job) -> bool {
    is_network_path(&job.src) || job.dst.as_deref().is_some_and(is_network_path)
}

/// `true` when `p` is a UNC network-share path (`\\server\share` or
/// the verbatim `\\?\UNC\…` form). Local drive paths (`C:\…`,
/// `\\?\C:\…`) and relative paths are not network shares. On non-
/// Windows hosts no path carries a UNC prefix, so this is always
/// `false` there (network mounts live at arbitrary paths the runner
/// can't classify; cloud transfers are handled separately).
fn is_network_path(p: &Path) -> bool {
    use std::path::{Component, Prefix};
    matches!(
        p.components().next(),
        Some(Component::Prefix(pre))
            if matches!(pre.kind(), Prefix::UNC(..) | Prefix::VerbatimUNC(..))
    )
}

fn release_power_owned(
    state: &AppState,
    app: &AppHandle,
    book: &Arc<Mutex<Bookkeeping>>,
    snap: &freally_settings::Settings,
    last_scoped: &mut ScopedActions,
) {
    let mut b = book.lock().expect("bookkeeping lock");
    let paused: Vec<JobId> = b.power_paused_jobs.drain().collect();
    let queues = state.every_queue();
    for id in paused {
        resume_anywhere(&queues, id);
    }
    if b.power_owned_cap.take().is_some() {
        crate::state::apply_network_settings_to_shape(&state.shape, &snap.network);
    }
    drop(b);
    // Power policy disabled — let cloud transfers run again.
    state.cloud_transfers.set_paused(false);
    *last_scoped = ScopedActions {
        global: PowerAction::Continue,
        network: PowerAction::Continue,
    };
    let dto = PowerActionDto::from(&PowerAction::Continue);
    let _ = app.emit(EVENT_POWER_ACTION, dto);
}

fn apply_shape_cap(shape: &Shape, bytes_per_second: u64) {
    if bytes_per_second == 0 {
        // Zero means "paused via shape" — treat as pause-equivalent
        // on the shape layer.
        shape.set_rate(Some(ByteRate::new(0)));
    } else {
        shape.set_rate(Some(ByteRate::new(bytes_per_second)));
    }
}

#[cfg(test)]
mod reconcile_tests {
    use super::*;
    use freally_core::{JobKind, JobState, Queue, QueueId, QueueRegistry};

    fn state_of(queues: &[Queue], id: JobId) -> Option<JobState> {
        queues
            .iter()
            .flat_map(|queue| queue.snapshot())
            .find(|job| job.id == id)
            .map(|job| job.state)
    }

    /// B-28 (Gemini, 2026-12-01): the power rules paused and resumed only
    /// the legacy queue's jobs, and every routed copy or move lives in
    /// another queue: on battery, metered or too hot, they ran on.
    #[test]
    fn a_power_pause_reaches_a_routed_job_and_lets_it_go() {
        let routed = QueueRegistry::new();
        let legacy = Queue::with_shared_counter(
            QueueId::DEFAULT,
            "default",
            64,
            routed.shared_job_id_counter(),
        );
        let (_, job, _) = routed.route(JobKind::Copy, "C:/a".into(), Some("D:/b".into()));
        let queues = crate::state::every_queue(&legacy, &routed);
        let mut paused = HashSet::new();
        reconcile_pauses(&queues, &mut paused, true, false);
        assert_eq!(
            state_of(&queues, job),
            Some(JobState::Paused),
            "paused by the rule"
        );
        reconcile_pauses(&queues, &mut paused, false, false);
        assert_ne!(
            state_of(&queues, job),
            Some(JobState::Paused),
            "let go with the rule"
        );
        assert!(paused.is_empty());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn unc_shares_are_network_bound() {
        // A UNC share — and its verbatim form — is a network path, so
        // the metered/cellular rule pauses copies to/from it.
        assert!(is_network_path(Path::new(r"\\server\share\file.bin")));
        assert!(is_network_path(Path::new(r"\\?\UNC\server\share\file.bin")));
    }

    #[test]
    fn local_and_relative_paths_are_not_network_bound() {
        // Local drives + relative paths are never a network share, so a
        // local disk-to-disk copy keeps running on a metered connection.
        // (On non-Windows these parse as non-prefixed paths — also
        // correctly `false`.)
        assert!(!is_network_path(Path::new("relative/file.bin")));
        assert!(!is_network_path(Path::new(r"C:\Users\me\file.bin")));
        assert!(!is_network_path(Path::new(r"\\?\C:\Users\me\file.bin")));
    }
}

#[cfg(test)]
mod thermal_rate_tests {
    use super::*;
    use freally_core::{JobKind, Queue};
    use std::time::{Duration, Instant};

    /// B-79 (Gemini, 2026-12-01): a thermal percent took its percent of the
    /// live shape rate: `u64::MAX` with no limit set, a cap of nothing at
    /// all, and the power cap itself once one held, so each pass shrank it
    /// again. It takes the user's limit, else what the running copies measure.
    #[test]
    fn a_thermal_percent_scales_the_limit_or_the_measured_rate() {
        let queue = Queue::new();
        let (id, _) = queue.add(JobKind::Copy, "C:/a".into(), Some("D:/b".into()));
        let queues = [queue.clone()];
        assert_eq!(measured_rate(&queues, Instant::now()), None, "nothing runs");
        queue.start(id);
        queue.set_progress(id, 4_000, 10_000, 1, 2);
        let later = Instant::now() + Duration::from_secs(2);
        let rate = measured_rate(&queues, later).expect("a running copy");
        assert!((1_900..=2_000).contains(&rate), "{rate}");

        let mut snap = freally_settings::Settings::default();
        snap.network.mode = freally_settings::BandwidthMode::Fixed;
        snap.network.fixed_bytes_per_second = 8_000;
        assert_eq!(
            thermal_rate(&queues, &snap, later),
            Some(8_000),
            "the user's limit first"
        );
        snap.network.mode = freally_settings::BandwidthMode::Off;
        assert_eq!(thermal_rate(&queues, &snap, later), Some(rate));
    }

    /// A saved setting wakes the rules, which only heard the hardware (B-79).
    #[tokio::test]
    async fn a_settings_save_wakes_the_power_rules() {
        let state = AppState::new();
        state.update_settings_with(|_| Ok(())).unwrap();
        let woke =
            tokio::time::timeout(Duration::from_millis(100), state.power_nudge.notified()).await;
        assert!(woke.is_ok());
    }
}
