//! [`PowerBus`] — the broadcast channel + background poller.
//!
//! One bus owns one tokio broadcast sender; subscribers (the runner's
//! action task, debug tools, the smoke test) each hold a `Receiver`.
//! The bus also owns the tokio interval task that reads [`ProbeSet`]
//! each tick and emits events on transitions. Tests skip the poller
//! entirely and drive the bus with [`PowerBus::inject`].

use std::sync::Arc;
use std::time::Duration;

use thiserror::Error;
use tokio::sync::broadcast;
use tokio::task::JoinHandle;

use crate::event::{NetworkClass, PowerEvent, ThermalKind};
use crate::source::{BatterySnapshot, ProbeSet};

/// Default tokio-interval period between probe reads. 5 s matches
/// the brief's "poll every 5 s" spec for Windows presentation mode.
pub const DEFAULT_POLL_PERIOD: Duration = Duration::from_secs(5);

/// Broadcast-channel capacity. Subscribers that fall behind by more
/// than this many messages see `RecvError::Lagged` and can choose to
/// reconcile; the power-driven runner subscriber doesn't care about
/// missed intermediate events because the poller only fires on state
/// transitions and the runner re-queries [`crate::compute_action`]
/// on the new state.
pub const BROADCAST_CAPACITY: usize = 64;

/// Broadcast hub for [`PowerEvent`]s.
#[derive(Clone)]
pub struct PowerBus {
    tx: broadcast::Sender<PowerEvent>,
}

pub type PowerSubscriber = broadcast::Receiver<PowerEvent>;

#[derive(Debug, Error)]
pub enum PowerBusError {
    #[error("broadcast send failed — every subscriber has dropped")]
    AllReceiversGone,
}

impl PowerBus {
    /// Create an idle bus with no poller attached. Call
    /// [`Self::spawn_poller`] to begin observing the host.
    pub fn new() -> Self {
        let (tx, _rx) = broadcast::channel(BROADCAST_CAPACITY);
        Self { tx }
    }

    /// New subscriber. Receives every event emitted after this call;
    /// dropped subscribers don't block the bus.
    pub fn subscribe(&self) -> PowerSubscriber {
        self.tx.subscribe()
    }

    /// Fire an event on the bus. Never fails in production (the
    /// internal `_rx` keeps at least one receiver alive until the bus
    /// itself is dropped); `send` returning zero subscribers is fine.
    pub fn inject(&self, event: PowerEvent) {
        let _ = self.tx.send(event);
    }

    /// Spawn the tokio interval task that reads `probes` every
    /// `period` and emits [`PowerEvent`]s on detected transitions.
    /// Returns the `JoinHandle` so the caller can abort the task on
    /// shutdown. Dropping the handle lets the task run forever —
    /// typical for a long-lived runner.
    pub fn spawn_poller(&self, probes: ProbeSet, period: Duration) -> JoinHandle<()> {
        self.spawn_poller_while(probes, period, || true)
    }

    /// [`Self::spawn_poller`], reading the probes only while `wanted`
    /// says so: it read them every period for good, power rules on or off
    /// (Gemini's review, O-6). Once wanted again, the first read is
    /// reported whole, so a subscriber starts from the machine as it is.
    pub fn spawn_poller_while(
        &self,
        probes: ProbeSet,
        period: Duration,
        wanted: impl Fn() -> bool + Send + Sync + 'static,
    ) -> JoinHandle<()> {
        let tx = self.tx.clone();
        let probes = Arc::new(probes);
        tokio::spawn(async move {
            let mut ticker = tokio::time::interval(period);
            // Burn the immediate-fire tick; we want the first "real"
            // poll to happen one period from now so initial UI state
            // stays consistent with "we just started, no adverse
            // signal yet".
            ticker.tick().await;

            // `None` until a read: the first one after a start, or after a
            // stretch not wanted, reports every signal that isn't idle.
            let mut last: Option<Snapshot> = None;
            loop {
                if wanted() {
                    // On the blocking pool: the probes are COM calls, a
                    // battery driver, a socket, and they held up the async
                    // worker they ran on (O-6). A read that panicked reports
                    // nothing new.
                    let reading = Arc::clone(&probes);
                    let Ok(now) = tokio::task::spawn_blocking(move || sample(&reading)).await
                    else {
                        ticker.tick().await;
                        continue;
                    };
                    emit_delta(&tx, &last.unwrap_or_default(), &now);
                    last = Some(now);
                } else {
                    last = None;
                }
                ticker.tick().await;
            }
        })
    }
}

impl Default for PowerBus {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------
// Internal delta tracking
// ---------------------------------------------------------------------

#[derive(Clone, Copy, Default, PartialEq)]
struct Snapshot {
    battery: Option<BatterySnapshot>,
    presenting: bool,
    fullscreen: bool,
    thermal: (bool, ThermalKind),
    network: NetworkClass,
}

fn sample(probes: &ProbeSet) -> Snapshot {
    Snapshot {
        battery: probes.battery.snapshot(),
        presenting: probes.presentation.is_presenting(),
        fullscreen: probes.fullscreen.is_fullscreen(),
        thermal: probes.thermal.is_throttling(),
        network: probes.network.class(),
    }
}

/// Smallest-percent delta that still emits a new BatteryStateChanged.
/// `0.5 %` matches what the Windows power indicator renders at
/// (half-ticks on the fine-grained display); finer resolutions spam
/// subscribers without helping the UI.
const BATTERY_PERCENT_EPSILON: f32 = 0.5;

fn emit_delta(tx: &broadcast::Sender<PowerEvent>, prev: &Snapshot, now: &Snapshot) {
    if battery_changed(prev.battery, now.battery)
        && let Some(snap) = now.battery
    {
        let _ = tx.send(PowerEvent::BatteryStateChanged {
            on_battery: snap.on_battery,
            percent: snap.percent,
        });
    }
    if prev.network != now.network {
        let _ = tx.send(PowerEvent::NetworkClassChanged { class: now.network });
    }
    if prev.presenting != now.presenting {
        let _ = tx.send(PowerEvent::PresentationStateChanged {
            presenting: now.presenting,
        });
    }
    if prev.fullscreen != now.fullscreen {
        let _ = tx.send(PowerEvent::FullscreenChanged {
            fullscreen: now.fullscreen,
        });
    }
    if prev.thermal != now.thermal {
        let (throttling, kind) = now.thermal;
        let _ = tx.send(PowerEvent::ThermalChanged { throttling, kind });
    }
}

fn battery_changed(prev: Option<BatterySnapshot>, now: Option<BatterySnapshot>) -> bool {
    match (prev, now) {
        (None, None) => false,
        (None, Some(_)) | (Some(_), None) => true,
        (Some(a), Some(b)) => {
            a.on_battery != b.on_battery || (a.percent - b.percent).abs() >= BATTERY_PERCENT_EPSILON
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::NetworkClass;
    use crate::source::SyntheticProbes;

    #[tokio::test]
    async fn inject_then_receive() {
        let bus = PowerBus::new();
        let mut rx = bus.subscribe();
        bus.inject(PowerEvent::PresentationStateChanged { presenting: true });
        let ev = rx.recv().await.expect("recv");
        assert!(matches!(
            ev,
            PowerEvent::PresentationStateChanged { presenting: true }
        ));
    }

    #[tokio::test]
    async fn poller_emits_on_synthetic_change() {
        let bus = PowerBus::new();
        let mut rx = bus.subscribe();
        let probes = SyntheticProbes::new();
        let handle = bus.spawn_poller(probes.as_set(), Duration::from_millis(20));
        // Give the poller the bootstrap tick, then flip presenting.
        tokio::time::sleep(Duration::from_millis(40)).await;
        probes.set_presenting(true);
        // Next tick emits; allow up to ~60 ms for it.
        let ev = tokio::time::timeout(Duration::from_millis(200), rx.recv())
            .await
            .expect("poller tick")
            .expect("recv");
        assert!(matches!(
            ev,
            PowerEvent::PresentationStateChanged { presenting: true }
        ));
        handle.abort();
    }

    #[tokio::test]
    async fn network_class_transition_emits() {
        let bus = PowerBus::new();
        let mut rx = bus.subscribe();
        let probes = SyntheticProbes::new();
        let handle = bus.spawn_poller(probes.as_set(), Duration::from_millis(15));
        tokio::time::sleep(Duration::from_millis(30)).await;
        probes.set_network(NetworkClass::Metered);
        let ev = tokio::time::timeout(Duration::from_millis(200), rx.recv())
            .await
            .expect("poller tick")
            .expect("recv");
        assert!(matches!(
            ev,
            PowerEvent::NetworkClassChanged {
                class: NetworkClass::Metered
            }
        ));
        handle.abort();
    }

    /// A presentation probe that blocks its caller, like a COM call can,
    /// and counts its reads.
    struct SlowProbe(std::sync::atomic::AtomicUsize);

    impl crate::source::PresentationProbe for SlowProbe {
        fn is_presenting(&self) -> bool {
            self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(60));
            false
        }
    }

    /// O-6 (Gemini, 2026-12-01): the probes ran on the async worker, and a
    /// slow one (a COM call, a battery driver) held up everything on it.
    /// They run on the blocking pool now: on a one-thread runtime, the task
    /// beside the poller never waits a whole read.
    #[tokio::test]
    async fn a_slow_probe_does_not_hold_up_the_runtime() {
        use std::sync::atomic::{AtomicU64, Ordering};
        let bus = PowerBus::new();
        let slow = Arc::new(SlowProbe(Default::default()));
        let mut probes = SyntheticProbes::new().as_set();
        probes.presentation = slow.clone();
        let handle = bus.spawn_poller(probes, Duration::from_millis(10));
        let longest = Arc::new(AtomicU64::new(0));
        let watcher = {
            let longest = longest.clone();
            tokio::spawn(async move {
                let mut last = std::time::Instant::now();
                loop {
                    tokio::time::sleep(Duration::from_millis(1)).await;
                    let now = std::time::Instant::now();
                    longest.fetch_max(
                        now.duration_since(last).as_millis() as u64,
                        Ordering::SeqCst,
                    );
                    last = now;
                }
            })
        };
        tokio::time::sleep(Duration::from_millis(400)).await;
        handle.abort();
        watcher.abort();
        assert!(slow.0.load(Ordering::SeqCst) >= 2, "the probe was read");
        let longest = longest.load(Ordering::SeqCst);
        assert!(longest < 40, "the runtime waited {longest} ms at a stretch");
    }

    /// O-6: the poller read the probes every period for good, power rules
    /// on or off. While its `wanted` says no, it reads nothing.
    #[tokio::test]
    async fn a_poller_not_wanted_reads_nothing() {
        use std::sync::atomic::{AtomicBool, Ordering};
        let bus = PowerBus::new();
        let slow = Arc::new(SlowProbe(Default::default()));
        let mut probes = SyntheticProbes::new().as_set();
        probes.presentation = slow.clone();
        let wanted = Arc::new(AtomicBool::new(false));
        let gate = wanted.clone();
        let handle = bus.spawn_poller_while(probes, Duration::from_millis(10), move || {
            gate.load(Ordering::SeqCst)
        });
        tokio::time::sleep(Duration::from_millis(150)).await;
        assert_eq!(slow.0.load(Ordering::SeqCst), 0, "read while not wanted");
        wanted.store(true, Ordering::SeqCst);
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert!(slow.0.load(Ordering::SeqCst) >= 1, "read once wanted");
        handle.abort();
    }
}
