//! Phase 26 — live-mirror runner + registry.
//!
//! One [`LiveMirrorHandle`] per active sync pair in live mode.
//! Each instance owns:
//!
//! - A [`freally_watch::Watcher`] on each side the pair's changes come
//!   from ([`watched_sides`]), whose debounced events act as "something
//!   changed" pulses.
//! - A tokio task that loops: (1) run a full `freally_sync::sync`
//!   on the pair, (2) park on the watchers until an event arrives,
//!   (3) coalesce any further events that arrive in the next short
//!   window, (4) go back to step 1.
//! - A stop flag (`AtomicBool`) the frontend flips via
//!   `stop_live_mirror` to terminate the loop cleanly between
//!   iterations.
//!
//! Events after the first sync but before the second are NOT
//! dropped — the watcher's internal debounce queue buffers them.
//! The runner just re-enters `sync()` when any pending pulse is
//! available.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;

use freally_sync::{SyncControl, SyncEvent, SyncMode, SyncOptions, SyncPair, sync};
use freally_watch::{FsEvent, Watcher, WatcherOptions};
use tauri::{AppHandle, Emitter};
use tokio::sync::mpsc;

use crate::ipc::{
    EVENT_LIVE_MIRROR_EVENT, EVENT_LIVE_MIRROR_STARTED, EVENT_LIVE_MIRROR_STOPPED, LiveMirrorDto,
    LiveMirrorEventDto,
};
use crate::state::AppState;

/// Coalescing window: after the watcher emits one debounced event,
/// wait this long for additional events before kicking off a re-sync.
/// Keeps a burst of N files from triggering N syncs.
const COALESCE_WINDOW: Duration = Duration::from_millis(300);

/// How often a waiting mirror looks at its stop flag.
const STOP_POLL: Duration = Duration::from_millis(500);

/// How often a round waiting for a manual sync of its pair looks again.
const CLAIM_POLL: Duration = Duration::from_millis(100);

/// One running live-mirror.
#[derive(Clone)]
pub struct LiveMirrorHandle {
    pub stop: Arc<AtomicBool>,
}

/// Registry of active live mirrors, keyed by pair id.
#[derive(Clone, Default)]
pub struct LiveMirrorRegistry {
    inner: Arc<RwLock<HashMap<String, LiveMirrorHandle>>>,
}

impl LiveMirrorRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Claim `pair_id` for a new mirror stopped by `stop`, or report that
    /// one runs already, under one lock: a check and an insert apart let
    /// two starts through (Gemini's review, B-78).
    fn try_claim(&self, pair_id: String, stop: Arc<AtomicBool>) -> bool {
        let mut guard = self.inner.write().expect("live mirror registry poisoned");
        if guard.contains_key(&pair_id) {
            return false;
        }
        guard.insert(pair_id, LiveMirrorHandle { stop });
        true
    }

    /// Stop the pair's mirror and forget it; false when none ran.
    pub(crate) fn stop(&self, pair_id: &str) -> bool {
        let handle = self
            .inner
            .write()
            .expect("live mirror registry poisoned")
            .remove(pair_id);
        handle.is_some_and(|h| {
            h.stop.store(true, Ordering::Release);
            true
        })
    }

    /// A loop's exit: forget the pair only while it's still the mirror
    /// `stop` belongs to, so a loop ending late can't remove the mirror
    /// started after it (B-78). False when a newer mirror holds the pair.
    fn release(&self, pair_id: &str, stop: &Arc<AtomicBool>) -> bool {
        let mut guard = self.inner.write().expect("live mirror registry poisoned");
        match guard.get(pair_id) {
            Some(h) if Arc::ptr_eq(&h.stop, stop) => {
                guard.remove(pair_id);
                true
            }
            Some(_) => false,
            None => true,
        }
    }

    pub fn active_ids(&self) -> Vec<String> {
        self.inner
            .read()
            .expect("live mirror registry poisoned")
            .keys()
            .cloned()
            .collect()
    }
}

/// Launch a live-mirror loop for `pair_id`. Returns an error if the
/// pair is unknown, already in live mode, or if the watcher fails
/// to open. The returned future completes once the loop exits
/// (stop flag set or watcher channel closed).
#[tauri::command]
pub async fn start_live_mirror(
    pair_id: String,
    app: AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<String, String> {
    // Take a cheap snapshot of the pair config so the runner task
    // doesn't hold a lock across its lifetime.
    let (cfg, host_label_override) = {
        let snap = state.settings_snapshot();
        let cfg = snap
            .sync
            .pairs
            .iter()
            .find(|p| p.id == pair_id)
            .cloned()
            .ok_or_else(|| format!("unknown pair id: {pair_id}"))?;
        (cfg, snap.sync.host_label_override)
    };

    let stop = Arc::new(AtomicBool::new(false));
    if !state
        .live_mirrors
        .try_claim(pair_id.clone(), Arc::clone(&stop))
    {
        return Err(format!("pair {pair_id} is already in live mode"));
    }

    let _ = app.emit(
        EVENT_LIVE_MIRROR_STARTED,
        LiveMirrorDto {
            pair_id: pair_id.clone(),
            left: cfg.left.clone(),
        },
    );

    let state_for_task = state.inner().clone();
    let pair_id_for_task = pair_id.clone();
    let app_for_task = app;
    tokio::spawn(async move {
        run_loop(
            pair_id_for_task.clone(),
            cfg,
            host_label_override,
            Arc::clone(&stop),
            &state_for_task,
            app_for_task.clone(),
        )
        .await;
        // A newer mirror of the pair keeps its entry, and the window
        // keeps showing it live.
        if state_for_task
            .live_mirrors
            .release(&pair_id_for_task, &stop)
        {
            let _ = app_for_task.emit(
                EVENT_LIVE_MIRROR_STOPPED,
                LiveMirrorDto {
                    pair_id: pair_id_for_task,
                    left: String::new(),
                },
            );
        }
    });

    Ok(pair_id)
}

/// Signal a live-mirror loop to exit. Idempotent — stopping an
/// already-stopped or never-started pair is a no-op-ish Err.
#[tauri::command]
pub fn stop_live_mirror(pair_id: String, state: tauri::State<'_, AppState>) -> Result<(), String> {
    if state.live_mirrors.stop(&pair_id) {
        Ok(())
    } else {
        Err(format!("pair {pair_id} is not in live mode"))
    }
}

/// Which sides a mirror in `mode` watches, `(left, right)`: the sides its
/// changes come from. Only the left was watched, so a two-way pair missed
/// every edit on the right (Gemini's review, B-78).
fn watched_sides(mode: SyncMode) -> (bool, bool) {
    match mode {
        SyncMode::TwoWay => (true, true),
        SyncMode::MirrorRightToLeft => (false, true),
        SyncMode::MirrorLeftToRight | SyncMode::ContributeLeftToRight => (true, false),
    }
}

/// The next event from either watched side; `None` once a watcher closes.
async fn next_event(left: &mut Option<Watcher>, right: &mut Option<Watcher>) -> Option<FsEvent> {
    match (left.as_mut(), right.as_mut()) {
        (Some(l), Some(r)) => tokio::select! {
            evt = l.next_async() => evt,
            evt = r.next_async() => evt,
        },
        (Some(w), None) | (None, Some(w)) => w.next_async().await,
        (None, None) => None,
    }
}

async fn run_loop(
    pair_id: String,
    cfg: freally_settings::SyncPairConfig,
    host_label_override: String,
    stop: Arc<AtomicBool>,
    state: &AppState,
    app: AppHandle,
) {
    let left = PathBuf::from(&cfg.left);
    let right = PathBuf::from(&cfg.right);

    let mode = match cfg.mode {
        freally_settings::SyncModeChoice::TwoWay => SyncMode::TwoWay,
        freally_settings::SyncModeChoice::MirrorLeftToRight => SyncMode::MirrorLeftToRight,
        freally_settings::SyncModeChoice::MirrorRightToLeft => SyncMode::MirrorRightToLeft,
        freally_settings::SyncModeChoice::ContributeLeftToRight => SyncMode::ContributeLeftToRight,
    };

    // Open the watchers before the first sync so events that happen
    // during that sync are buffered rather than missed.
    let open = |side: &PathBuf| match Watcher::with_options(side, WatcherOptions::default()) {
        Ok(w) => Some(w),
        Err(e) => {
            eprintln!("[live-mirror] watcher open failed for pair {pair_id}: {e}");
            None
        }
    };
    let (watch_left, watch_right) = watched_sides(mode);
    let mut left_watcher = None;
    let mut right_watcher = None;
    if watch_left {
        let Some(w) = open(&left) else { return };
        left_watcher = Some(w);
    }
    if watch_right {
        let Some(w) = open(&right) else { return };
        right_watcher = Some(w);
    }

    let round = Round {
        pair_id: &pair_id,
        cfg: &cfg,
        host_label_override: &host_label_override,
        left: &left,
        right: &right,
        mode,
        state,
        stop: &stop,
    };

    // First sync: run once unconditionally so the pair starts from
    // a reconciled baseline. Subsequent syncs only fire when the
    // watcher pulses.
    round.run().await;

    loop {
        if stop.load(Ordering::Acquire) {
            break;
        }

        // Wait for a pulse from the watcher, looking at `stop` twice a
        // second. The loop owns the watcher and awaits it: a blocking drain
        // on a pool thread, holding a mutex the next round needed, blocked
        // forever once a burst ended, so the mirror handled one burst and
        // then nothing, and its threads and watcher outlived Stop (Gemini's
        // review, B-7).
        let next = next_event(&mut left_watcher, &mut right_watcher);
        let evt = match tokio::time::timeout(STOP_POLL, next).await {
            Err(_) => continue,
            Ok(None) => break, // the watcher closed
            Ok(Some(evt)) => evt,
        };

        if stop.load(Ordering::Acquire) {
            break;
        }

        let _ = app.emit(
            EVENT_LIVE_MIRROR_EVENT,
            LiveMirrorEventDto {
                pair_id: pair_id.clone(),
                subject: evt.subject().to_string_lossy().into_owned(),
            },
        );

        // Coalesce: drain any additional events that arrive within
        // `COALESCE_WINDOW` before kicking off the sync. Prevents a
        // burst of 100 files from triggering 100 back-to-back syncs.
        let deadline = tokio::time::Instant::now() + COALESCE_WINDOW;
        while let Ok(Some(_)) =
            tokio::time::timeout_at(deadline, next_event(&mut left_watcher, &mut right_watcher))
                .await
        {
            // every extra event coalesces into the upcoming sync round
        }

        if stop.load(Ordering::Acquire) {
            break;
        }

        round.run().await;
    }
}

/// Wait until `pair_id` can be claimed in the sync registry, so a round
/// never runs beside a manual sync of its pair; false once `stop` is set
/// (Gemini's review, B-78).
async fn claim_round(
    syncs: &crate::sync_commands::SyncRegistry,
    pair_id: &str,
    ctrl: &SyncControl,
    label: &str,
    stop: &AtomicBool,
) -> bool {
    loop {
        if stop.load(Ordering::Acquire) {
            return false;
        }
        if syncs.claim(pair_id, ctrl.clone(), label) {
            return true;
        }
        tokio::time::sleep(CLAIM_POLL).await;
    }
}

/// One mirror's sync round, as its loop runs it.
struct Round<'a> {
    pair_id: &'a str,
    cfg: &'a freally_settings::SyncPairConfig,
    host_label_override: &'a str,
    left: &'a PathBuf,
    right: &'a PathBuf,
    mode: SyncMode,
    state: &'a AppState,
    stop: &'a AtomicBool,
}

impl Round<'_> {
    async fn run(&self) {
        let ctrl = SyncControl::new();
        if !claim_round(
            &self.state.syncs,
            self.pair_id,
            &ctrl,
            &self.cfg.label,
            self.stop,
        )
        .await
        {
            return;
        }
        let mut pair = SyncPair::new(self.cfg.label.clone(), self.left, self.right);
        if !self.cfg.db_path_override.is_empty() {
            pair = pair.with_db_path(self.cfg.db_path_override.clone());
        }
        if !self.host_label_override.is_empty() {
            pair = pair.with_host_label(self.host_label_override);
        }
        let (tx, mut rx) = mpsc::channel::<SyncEvent>(256);

        // Drain sync events without forwarding — live mirror uses its
        // own event stream (`live-mirror-event`). The detailed sync-*
        // events would overwhelm the UI if fired on every watcher pulse.
        let drain = tokio::spawn(async move { while rx.recv().await.is_some() {} });

        // The decision engine Settings name, as a manual sync takes it
        // (B-78).
        let opts = SyncOptions {
            tri_tree: self.state.settings_snapshot().sync.tri_tree,
            ..SyncOptions::default()
        };
        if let Err(e) = sync(&pair, self.mode, opts, ctrl, tx).await {
            eprintln!(
                "[live-mirror] sync round failed for pair {}: {e}",
                self.pair_id
            );
        }
        let _ = drain.await;
        self.state.syncs.release(self.pair_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flag() -> Arc<AtomicBool> {
        Arc::new(AtomicBool::new(false))
    }

    /// B-78 (Gemini, 2026-12-01): two starts both passed `contains` before
    /// either inserted, and a stopped loop, ending late, removed the mirror
    /// started after it.
    #[test]
    fn a_pair_has_one_mirror_and_an_old_one_cant_remove_a_new_one() {
        let reg = LiveMirrorRegistry::new();
        let first = flag();
        assert!(reg.try_claim("p".into(), first.clone()));
        assert!(!reg.try_claim("p".into(), flag()), "one mirror a pair");
        assert!(reg.stop("p"));
        assert!(first.load(Ordering::Acquire));
        assert!(!reg.stop("p"), "stopped once");

        let second = flag();
        assert!(reg.try_claim("p".into(), second.clone()));
        // The first loop, ending late, leaves the second alone.
        assert!(!reg.release("p", &first));
        assert_eq!(reg.active_ids(), vec!["p".to_string()]);
        assert!(reg.release("p", &second));
        assert!(reg.active_ids().is_empty());
    }

    /// Only the left side was watched, so a two-way pair missed every edit
    /// on the right and a right-to-left mirror watched the wrong side (B-78).
    #[test]
    fn each_mode_watches_the_sides_its_changes_come_from() {
        assert_eq!(watched_sides(SyncMode::TwoWay), (true, true));
        assert_eq!(watched_sides(SyncMode::MirrorLeftToRight), (true, false));
        assert_eq!(
            watched_sides(SyncMode::ContributeLeftToRight),
            (true, false)
        );
        assert_eq!(watched_sides(SyncMode::MirrorRightToLeft), (false, true));
    }

    /// A live round ran beside a manual sync of the same pair, both over
    /// its one database; it now waits its turn, and Stop ends the wait (B-78).
    #[tokio::test]
    async fn a_round_waits_for_a_manual_sync_of_its_pair() {
        let syncs = crate::sync_commands::SyncRegistry::new();
        assert!(syncs.claim("p", SyncControl::new(), "manual"));
        let held = syncs.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(150)).await;
            held.release("p");
        });
        let stop = flag();
        let started = std::time::Instant::now();
        assert!(claim_round(&syncs, "p", &SyncControl::new(), "live", &stop).await);
        assert!(started.elapsed() >= Duration::from_millis(100), "it waited");

        stop.store(true, Ordering::Release);
        assert!(
            !claim_round(&syncs, "p", &SyncControl::new(), "live", &stop).await,
            "held by the round itself; Stop ends the wait"
        );
    }
}
