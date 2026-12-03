//! Probe traits + concrete implementations that the tokio poller
//! reads each tick.
//!
//! Keeping each dimension behind its own tiny trait makes the poller
//! trivial (sample each probe, compare to last-known, emit on
//! transition) and the test harness free ([`SyntheticProbes`] lets
//! the smoke inject any reading).

use std::sync::{Arc, Mutex};

use crate::event::{NetworkClass, ThermalKind};

// ---------------------------------------------------------------------
// Traits — the surface the poller consumes
// ---------------------------------------------------------------------

/// Battery probe — returns a snapshot or a "no battery" signal.
pub trait BatteryProbe: Send + Sync + 'static {
    fn snapshot(&self) -> Option<BatterySnapshot>;
}

/// Snapshot returned by [`BatteryProbe::snapshot`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BatterySnapshot {
    /// `true` if the system is discharging (i.e. unplugged).
    pub on_battery: bool,
    /// Charge percentage `0.0..=100.0`. `f32::NAN` if the OS didn't
    /// report one.
    pub percent: f32,
}

impl BatterySnapshot {
    pub fn plugged_in(percent: f32) -> Self {
        Self {
            on_battery: false,
            percent,
        }
    }

    pub fn on_battery(percent: f32) -> Self {
        Self {
            on_battery: true,
            percent,
        }
    }
}

pub trait PresentationProbe: Send + Sync + 'static {
    fn is_presenting(&self) -> bool;
}

pub trait FullscreenProbe: Send + Sync + 'static {
    fn is_fullscreen(&self) -> bool;
}

pub trait ThermalProbe: Send + Sync + 'static {
    fn is_throttling(&self) -> (bool, ThermalKind);
}

pub trait NetworkProbe: Send + Sync + 'static {
    fn class(&self) -> NetworkClass;
}

// ---------------------------------------------------------------------
// Real cross-platform battery probe via the `battery` crate
// ---------------------------------------------------------------------

/// Cross-platform battery snapshot using the `battery` crate. Returns
/// `None` on hosts without a battery (desktops, VMs, CI runners).
pub fn battery_snapshot() -> Option<BatterySnapshot> {
    thread_local! {
        // Kept per thread: the crate's `Manager` holds an `Rc`, so it can't
        // be shared, and one was opened for every read (Gemini's review, O-6).
        static MANAGER: std::cell::OnceCell<Option<battery::Manager>> =
            const { std::cell::OnceCell::new() };
    }
    MANAGER.with(|cell| {
        let manager = cell.get_or_init(|| battery::Manager::new().ok()).as_ref()?;
        first_battery(manager)
    })
}

fn first_battery(manager: &battery::Manager) -> Option<BatterySnapshot> {
    let mut best: Option<BatterySnapshot> = None;
    for result in manager.batteries().ok()? {
        let Ok(bat) = result else {
            continue;
        };
        // Phase 31: report the first battery the manager yields.
        // Multi-battery laptops (ThinkPad, ROG) expose the internal
        // + external pack separately — treating the first as
        // authoritative matches what Windows' own power indicator
        // does in practice.
        let state = bat.state();
        let on_battery = matches!(state, battery::State::Discharging | battery::State::Empty);
        // `state_of_charge()` returns a unitless ratio; convert to
        // percent. `value()` accesses the inner `f32` ratio.
        let percent = bat.state_of_charge().value * 100.0;
        best = Some(BatterySnapshot {
            on_battery,
            percent,
        });
        break;
    }
    best
}

/// Real-battery probe that polls the `battery` crate every call, with a
/// manager kept per thread (the crate's `Manager` isn't `Sync`). Returns
/// `None` when no battery is found.
pub struct RealBatteryProbe;

impl BatteryProbe for RealBatteryProbe {
    fn snapshot(&self) -> Option<BatterySnapshot> {
        battery_snapshot()
    }
}

// ---------------------------------------------------------------------
// Stub probes — return the "nothing adverse" reading by default
// ---------------------------------------------------------------------

/// Presentation probe stub — always reports "not presenting".
/// Used as the cross-platform fallback when the per-OS probe
/// can't initialise (no DBus session on Linux headless, etc.).
pub struct StubPresentationProbe;

impl PresentationProbe for StubPresentationProbe {
    fn is_presenting(&self) -> bool {
        false
    }
}

/// Fullscreen probe stub — always reports "not fullscreen".
pub struct StubFullscreenProbe;

impl FullscreenProbe for StubFullscreenProbe {
    fn is_fullscreen(&self) -> bool {
        false
    }
}

// ---------------------------------------------------------------------
// Phase 31b — real OS-specific presentation / fullscreen probes.
// ---------------------------------------------------------------------

/// Windows presentation probe — routes through
/// [`freally_platform::presence::is_in_presentation_mode`] so the
/// raw `SHQueryUserNotificationState` FFI call lives in the only
/// crate where unsafe is allowed. Returns `true` only when the OS
/// reports `QUNS_PRESENTATION_MODE` (slideshow / focus-assist /
/// Do-Not-Disturb) — the state the Phase 31 `PresentationPolicy::Pause`
/// default acts on. Fullscreen Direct3D (games / fullscreen video) is
/// the separate [`RealFullscreenProbe`] signal and no longer trips the
/// presentation rule.
#[cfg(target_os = "windows")]
pub struct RealPresentationProbe;

#[cfg(target_os = "windows")]
impl PresentationProbe for RealPresentationProbe {
    fn is_presenting(&self) -> bool {
        freally_platform::presence::is_in_presentation_mode()
    }
}

/// Windows fullscreen probe — strict subset of presentation mode;
/// only fires on `QUNS_RUNNING_D3D_FULL_SCREEN`.
#[cfg(target_os = "windows")]
pub struct RealFullscreenProbe;

#[cfg(target_os = "windows")]
impl FullscreenProbe for RealFullscreenProbe {
    fn is_fullscreen(&self) -> bool {
        freally_platform::presence::is_in_fullscreen_mode()
    }
}

/// Phase 31b — Linux fullscreen detection via EWMH.
///
/// Reads `_NET_WM_STATE` on the window named by the root's
/// `_NET_ACTIVE_WINDOW` and looks for `_NET_WM_STATE_FULLSCREEN`. That
/// is the same property a compositor sets for a fullscreen video player
/// or a presentation in full-screen mode, and it is what the roadmap
/// names for this platform.
///
/// **Never blocks the caller.** The probe is sampled from inside the
/// tokio poller, and the X11 round trip is a blocking socket exchange.
/// An earlier Linux probe called a blocking DBus API straight from that
/// task, which panics with "cannot start a runtime from within a
/// runtime" and took the whole poller down — disabling *every* power
/// policy on Linux. Here the round trip happens on a dedicated OS
/// thread and the poller only loads an `AtomicBool`, which structurally
/// cannot do that.
///
/// Degrades to `false` — "not fullscreen", the answer that lets
/// transfers continue — whenever the display cannot be read at all:
/// a headless host, a Wayland session without XWayland, or a
/// compositor that does not implement EWMH.
#[cfg(target_os = "linux")]
mod linux_fullscreen {
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicBool, Ordering};

    static FULLSCREEN: AtomicBool = AtomicBool::new(false);
    static POLLER: OnceLock<()> = OnceLock::new();

    /// How often the background thread re-reads the display. The power
    /// poller ticks far faster; a fullscreen transition that takes a
    /// few seconds to register is not worth a busier X11 client.
    const SAMPLE_EVERY: std::time::Duration = std::time::Duration::from_secs(5);

    pub fn is_fullscreen() -> bool {
        POLLER.get_or_init(|| {
            // A failed spawn just means the flag stays false forever,
            // which is the same graceful degradation as no display.
            let _ = std::thread::Builder::new()
                .name("freally-fullscreen".to_owned())
                .spawn(|| {
                    // One connection, its atoms interned once, kept while it
                    // answers: a new one was opened, and three atoms
                    // interned, every five seconds (Gemini's review, O-6).
                    let mut session: Option<Session> = None;
                    loop {
                        if session.is_none() {
                            session = Session::open();
                        }
                        let reading = session.as_ref().and_then(Session::sample);
                        if reading.is_none() {
                            // Dropped, and opened afresh next time: the
                            // display went, or a window vanished mid-query.
                            session = None;
                        }
                        FULLSCREEN.store(reading.unwrap_or(false), Ordering::Relaxed);
                        std::thread::sleep(SAMPLE_EVERY);
                    }
                });
        });
        FULLSCREEN.load(Ordering::Relaxed)
    }

    /// A connection to the display, with the three EWMH atoms interned.
    struct Session {
        conn: x11rb::rust_connection::RustConnection,
        root: u32,
        active_atom: u32,
        state_atom: u32,
        fullscreen_atom: u32,
    }

    impl Session {
        /// `None` with no display or no EWMH support.
        fn open() -> Option<Self> {
            use x11rb::connection::Connection;
            use x11rb::protocol::xproto::ConnectionExt;

            let (conn, screen_num) = x11rb::connect(None).ok()?;
            let root = conn.setup().roots.get(screen_num)?.root;
            let atom = |name: &[u8]| -> Option<u32> {
                Some(conn.intern_atom(false, name).ok()?.reply().ok()?.atom)
            };
            let active_atom = atom(b"_NET_ACTIVE_WINDOW")?;
            let state_atom = atom(b"_NET_WM_STATE")?;
            let fullscreen_atom = atom(b"_NET_WM_STATE_FULLSCREEN")?;
            Some(Self {
                conn,
                root,
                active_atom,
                state_atom,
                fullscreen_atom,
            })
        }

        /// One X11 round trip. `None` for any failure — the display gone,
        /// or a window that vanished mid-query.
        fn sample(&self) -> Option<bool> {
            use x11rb::protocol::xproto::{AtomEnum, ConnectionExt};

            let active = self
                .conn
                .get_property(false, self.root, self.active_atom, AtomEnum::WINDOW, 0, 1)
                .ok()?
                .reply()
                .ok()?;
            let window = active.value32()?.next()?;
            // A root with no active window reports 0 — e.g. the desktop
            // itself has focus. Querying window 0 is an X error, not a
            // fullscreen app.
            if window == 0 {
                return Some(false);
            }

            let state = self
                .conn
                .get_property(false, window, self.state_atom, AtomEnum::ATOM, 0, 32)
                .ok()?
                .reply()
                .ok()?;
            Some(state.value32()?.any(|a| a == self.fullscreen_atom))
        }
    }
}

/// Linux fullscreen probe — real EWMH detection, see
/// [`linux_fullscreen`].
#[cfg(target_os = "linux")]
pub struct RealFullscreenProbe;

#[cfg(target_os = "linux")]
impl FullscreenProbe for RealFullscreenProbe {
    fn is_fullscreen(&self) -> bool {
        linux_fullscreen::is_fullscreen()
    }
}

/// Linux presentation probe — **deliberately still the stub.**
///
/// Windows has a first-class answer (`QUNS_PRESENTATION_MODE`). Linux
/// does not: GNOME's `org.gnome.SessionManager.IsInhibited` exposes
/// logout / switch-user / suspend / idle / auto-mount, and the only bit
/// that a presentation sets is *idle-inhibit* — which a playing video,
/// a long download, and a compiling IDE all set too. The probe that was
/// removed used exactly that bit and over-fired on all of them, pausing
/// transfers for people who were only watching something.
///
/// Reporting "not presenting" is the honest answer until a signal
/// exists that means what the setting says. Fullscreen is detected
/// separately and faithfully above, which covers the common case of a
/// full-screen slide deck.
#[cfg(target_os = "linux")]
pub struct RealPresentationProbe;

#[cfg(target_os = "linux")]
impl PresentationProbe for RealPresentationProbe {
    fn is_presenting(&self) -> bool {
        StubPresentationProbe.is_presenting()
    }
}

/// macOS and every other non-Windows, non-Linux target defer both
/// signals to the stub.
///
/// The earlier Linux GNOME `org.gnome.SessionManager.IsInhibited` DBus
/// probe was removed: it called the **blocking** zbus API from inside
/// the tokio poller task ([`crate::bus`]'s `sample`), which panics with
/// "cannot start a runtime from within a runtime" and took the whole
/// poller down — disabling *all* power throttling on Linux — and it
/// reported `true` on *any* idle-inhibit (e.g. a playing video), which
/// is not "presenting". A non-blocking probe that distinguishes
/// presentation from fullscreen, validated on a real Linux/GNOME
/// session, is a Phase 31c follow-up; the macOS `IOPMAssertion` reads
/// land the same way. Until then battery + thermal still drive
/// throttling on these targets (the poller no longer panics).
///
/// Defined as unit structs that delegate to the stub (NOT `type`
/// aliases) so `RealPresentationProbe` / `RealFullscreenProbe` are
/// usable as value constructors in [`ProbeSet::production`] uniformly
/// across targets (mirrors [`RealThermalProbe`] / [`RealNetworkProbe`]).
/// A type alias names only a type, so `Arc::new(RealPresentationProbe)`
/// would be `error[E0423]: expected value, found type alias`.
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub struct RealPresentationProbe;

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
impl PresentationProbe for RealPresentationProbe {
    fn is_presenting(&self) -> bool {
        StubPresentationProbe.is_presenting()
    }
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub struct RealFullscreenProbe;

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
impl FullscreenProbe for RealFullscreenProbe {
    fn is_fullscreen(&self) -> bool {
        StubFullscreenProbe.is_fullscreen()
    }
}

/// Thermal probe stub — always reports "not throttling, unknown
/// kind". [`RealThermalProbe`] asks the OS.
pub struct StubThermalProbe;

impl ThermalProbe for StubThermalProbe {
    fn is_throttling(&self) -> (bool, ThermalKind) {
        (false, ThermalKind::Unknown)
    }
}

/// Network probe stub — returns `freally_shape::current_network_class()`
/// (a Phase 21 stub that always reports `Unmetered`). Used on targets
/// without a real per-OS metering probe.
pub struct StubNetworkProbe;

impl NetworkProbe for StubNetworkProbe {
    fn class(&self) -> NetworkClass {
        freally_shape::current_network_class()
    }
}

/// Windows network probe — real metering / cellular detection via
/// [`freally_platform::network`] (WinRT `NetworkInformation`). Maps the
/// platform cost class onto the engine's [`NetworkClass`] so the
/// "on metered" / "on cellular" power rules fire on real connections.
#[cfg(target_os = "windows")]
pub struct RealNetworkProbe;

#[cfg(target_os = "windows")]
impl NetworkProbe for RealNetworkProbe {
    fn class(&self) -> NetworkClass {
        use freally_platform::network::NetworkCostClass;
        match freally_platform::network::current_cost_class() {
            NetworkCostClass::Unmetered => NetworkClass::Unmetered,
            NetworkCostClass::Metered => NetworkClass::Metered,
            NetworkCostClass::Cellular => NetworkClass::Cellular,
        }
    }
}

/// Non-Windows network probe — the per-OS metering bridges
/// (`NWPathMonitor` on macOS, NetworkManager DBus on Linux) are
/// deferred, so reuse the stub's `Unmetered` answer. Defined as a unit
/// struct (not a type alias) so `RealNetworkProbe` is usable as a value
/// constructor in [`ProbeSet::production`] uniformly across targets
/// (mirrors [`RealThermalProbe`]).
#[cfg(not(target_os = "windows"))]
pub struct RealNetworkProbe;

#[cfg(not(target_os = "windows"))]
impl NetworkProbe for RealNetworkProbe {
    fn class(&self) -> NetworkClass {
        StubNetworkProbe.class()
    }
}

// ---------------------------------------------------------------------
// Thermal: what the OS says
// ---------------------------------------------------------------------

/// Held below top speed: the processors' ceiling, on average, under 95 % of
/// their maximum. `(max, ceiling)` per processor; a processor reporting zero
/// is skipped. `None` when none reported.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) fn limited(pairs: impl IntoIterator<Item = (u64, u64)>) -> Option<bool> {
    let (mut top, mut ceiling) = (0u64, 0u64);
    for (max, limit) in pairs {
        if max == 0 || limit == 0 {
            continue;
        }
        top = top.saturating_add(max);
        ceiling = ceiling.saturating_add(limit.min(max));
    }
    if top == 0 {
        return None;
    }
    Some(ceiling.saturating_mul(20) < top.saturating_mul(19))
}

/// The kernel's thermal framework cooling a CPU: a CPU cooling device under
/// `root` (`/sys/class/thermal`) whose `cur_state` is above 0. `None` when
/// there is no CPU cooling device to ask.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) fn cooling_active(root: &std::path::Path) -> Option<bool> {
    let read = |path: std::path::PathBuf| std::fs::read_to_string(path).ok();
    let mut seen = false;
    for entry in std::fs::read_dir(root).ok()?.flatten() {
        if !entry
            .file_name()
            .to_string_lossy()
            .starts_with("cooling_device")
        {
            continue;
        }
        let Some(kind) = read(entry.path().join("type")) else {
            continue;
        };
        let kind = kind.trim();
        // ACPI processor throttling, Intel's idle injection, and cpufreq
        // cooling (per CPU or cluster): the CPU's own cooling devices.
        let cpu = kind == "Processor" || kind == "intel_powerclamp" || kind.contains("cpufreq");
        if !cpu {
            continue;
        }
        seen = true;
        let state = read(entry.path().join("cur_state"))
            .and_then(|s| s.trim().parse::<u64>().ok())
            .unwrap_or(0);
        if state > 0 {
            return Some(true);
        }
    }
    seen.then_some(false)
}

/// Is the OS holding the CPU back right now? Windows: the processors' speed
/// limit, which Windows defines as the maximum times the current thermal
/// throttle. Linux: the thermal framework's CPU cooling devices (a cpufreq
/// ceiling alone is also what battery tools set, which is no heat).
#[cfg(target_os = "windows")]
fn os_throttled() -> Option<bool> {
    limited(freally_platform::thermal::processor_limits()?)
}

#[cfg(target_os = "linux")]
fn os_throttled() -> Option<bool> {
    cooling_active(std::path::Path::new("/sys/class/thermal"))
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn os_throttled() -> Option<bool> {
    None
}

/// Thermal-throttling probe: the OS's own answer ([`os_throttled`]). It
/// read x86 CPUID leaf 0x16, whose base and maximum frequencies are fixed
/// spec numbers, not live ones, so it never saw a throttle (Gemini's
/// review, B-57). Where the OS cannot tell, "not throttling, unknown".
pub struct RealThermalProbe;

impl ThermalProbe for RealThermalProbe {
    fn is_throttling(&self) -> (bool, ThermalKind) {
        match os_throttled() {
            Some(throttling) => (throttling, ThermalKind::OsReported),
            None => (false, ThermalKind::Unknown),
        }
    }
}

// ---------------------------------------------------------------------
// Bundled probe set (what the poller owns)
// ---------------------------------------------------------------------

/// One bundle of every probe the poller consults. Held by the Tauri
/// `AppState` for real runs; the smoke test uses [`NullProbes`] or
/// [`SyntheticProbes`] instead.
pub struct ProbeSet {
    pub battery: Arc<dyn BatteryProbe>,
    pub presentation: Arc<dyn PresentationProbe>,
    pub fullscreen: Arc<dyn FullscreenProbe>,
    pub thermal: Arc<dyn ThermalProbe>,
    pub network: Arc<dyn NetworkProbe>,
}

impl ProbeSet {
    /// Default production probe set: real `battery` + `raw-cpuid`
    /// thermal (on x86) + the real **Windows** presentation/fullscreen
    /// probes (Phase 31b — `SHQueryUserNotificationState` FFI). Linux,
    /// macOS, and other targets defer presentation/fullscreen to the
    /// stub via the `RealPresentationProbe` / `RealFullscreenProbe`
    /// type aliases (see their definition for why the Linux DBus probe
    /// was pulled — a Phase 31c follow-up), so this is safe everywhere.
    /// Network metering is real on **Windows** (WinRT `NetworkInformation`
    /// via `freally_platform::network`); macOS / Linux / other targets
    /// defer to the stub (`NWPathMonitor` / NetworkManager DBus bridges
    /// are a follow-up).
    pub fn production() -> Self {
        Self {
            battery: Arc::new(RealBatteryProbe),
            presentation: Arc::new(RealPresentationProbe),
            fullscreen: Arc::new(RealFullscreenProbe),
            thermal: Arc::new(RealThermalProbe),
            network: Arc::new(RealNetworkProbe),
        }
    }
}

impl Default for ProbeSet {
    fn default() -> Self {
        Self::production()
    }
}

/// "Nothing connected" probe set — useful for CI runners and the
/// smoke test's baseline. Every probe returns its stub value.
pub struct NullProbes;

impl NullProbes {
    pub fn as_set() -> ProbeSet {
        ProbeSet {
            battery: Arc::new(NullBattery),
            presentation: Arc::new(StubPresentationProbe),
            fullscreen: Arc::new(StubFullscreenProbe),
            thermal: Arc::new(StubThermalProbe),
            network: Arc::new(StubNetworkProbe),
        }
    }
}

struct NullBattery;

impl BatteryProbe for NullBattery {
    fn snapshot(&self) -> Option<BatterySnapshot> {
        None
    }
}

// ---------------------------------------------------------------------
// Synthetic probes — the test-inject surface
// ---------------------------------------------------------------------

/// Thread-safe bundle of mutable "current readings" that the smoke
/// test mutates directly via the `set_*` helpers. Implements every
/// probe trait via `Arc<Mutex<Inner>>` so a single `Arc<SyntheticProbes>`
/// can be cloned into a `ProbeSet` for the poller *and* held by the
/// smoke test for mutation.
pub struct SyntheticProbes {
    inner: Mutex<Inner>,
}

#[derive(Clone, Copy)]
struct Inner {
    battery: Option<BatterySnapshot>,
    presenting: bool,
    fullscreen: bool,
    thermal: (bool, ThermalKind),
    network: NetworkClass,
}

impl SyntheticProbes {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            inner: Mutex::new(Inner {
                battery: None,
                presenting: false,
                fullscreen: false,
                thermal: (false, ThermalKind::Unknown),
                network: NetworkClass::Unmetered,
            }),
        })
    }

    pub fn set_battery(&self, snap: Option<BatterySnapshot>) {
        if let Ok(mut g) = self.inner.lock() {
            g.battery = snap;
        }
    }

    pub fn set_presenting(&self, presenting: bool) {
        if let Ok(mut g) = self.inner.lock() {
            g.presenting = presenting;
        }
    }

    pub fn set_fullscreen(&self, fullscreen: bool) {
        if let Ok(mut g) = self.inner.lock() {
            g.fullscreen = fullscreen;
        }
    }

    pub fn set_thermal(&self, throttling: bool, kind: ThermalKind) {
        if let Ok(mut g) = self.inner.lock() {
            g.thermal = (throttling, kind);
        }
    }

    pub fn set_network(&self, class: NetworkClass) {
        if let Ok(mut g) = self.inner.lock() {
            g.network = class;
        }
    }

    /// Wrap `self` in a [`ProbeSet`] that the poller can consume.
    /// Every trait-impl in the returned set is a `Clone` of the
    /// shared `Arc<Self>`, so mutations via `set_*` are visible to
    /// the poller on the very next tick.
    pub fn as_set(self: &Arc<Self>) -> ProbeSet {
        ProbeSet {
            battery: self.clone(),
            presentation: self.clone(),
            fullscreen: self.clone(),
            thermal: self.clone(),
            network: self.clone(),
        }
    }
}

impl BatteryProbe for SyntheticProbes {
    fn snapshot(&self) -> Option<BatterySnapshot> {
        self.inner.lock().ok().and_then(|g| g.battery)
    }
}

impl PresentationProbe for SyntheticProbes {
    fn is_presenting(&self) -> bool {
        self.inner
            .lock()
            .ok()
            .map(|g| g.presenting)
            .unwrap_or(false)
    }
}

impl FullscreenProbe for SyntheticProbes {
    fn is_fullscreen(&self) -> bool {
        self.inner
            .lock()
            .ok()
            .map(|g| g.fullscreen)
            .unwrap_or(false)
    }
}

impl ThermalProbe for SyntheticProbes {
    fn is_throttling(&self) -> (bool, ThermalKind) {
        self.inner
            .lock()
            .ok()
            .map(|g| g.thermal)
            .unwrap_or((false, ThermalKind::Unknown))
    }
}

impl NetworkProbe for SyntheticProbes {
    fn class(&self) -> NetworkClass {
        self.inner
            .lock()
            .ok()
            .map(|g| g.network)
            .unwrap_or(NetworkClass::Unmetered)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthetic_probes_round_trip() {
        let probes = SyntheticProbes::new();
        assert_eq!(probes.snapshot(), None);
        assert!(!probes.is_presenting());
        assert!(!probes.is_fullscreen());

        probes.set_battery(Some(BatterySnapshot::on_battery(42.0)));
        probes.set_presenting(true);

        let snap = probes.snapshot().expect("battery set");
        assert!(snap.on_battery);
        assert!((snap.percent - 42.0).abs() < f32::EPSILON);
        assert!(probes.is_presenting());
        assert!(!probes.is_fullscreen());
    }

    #[test]
    fn as_set_gives_live_view() {
        let probes = SyntheticProbes::new();
        let set = probes.as_set();
        probes.set_presenting(true);
        assert!(set.presentation.is_presenting());
    }

    #[test]
    fn null_battery_reports_none() {
        let set = NullProbes::as_set();
        assert!(set.battery.snapshot().is_none());
    }

    /// B-57 (Gemini, 2026-12-01): the probe compared two fixed CPUID
    /// numbers (base and maximum turbo), so it never saw a throttle.
    #[test]
    fn a_ceiling_under_95_percent_of_top_speed_is_a_throttle() {
        assert_eq!(limited([(2200, 2200), (2200, 2200)]), Some(false));
        assert_eq!(limited([(3000, 2100), (3000, 2100)]), Some(true));
        assert_eq!(limited([(3000, 2900)]), Some(false), "within 5 %");
        assert_eq!(limited([(0, 0)]), None, "nothing reported");
        assert_eq!(limited(std::iter::empty()), None);
    }

    #[test]
    fn a_cpu_cooling_device_at_work_is_a_throttle() {
        let dir = tempfile::tempdir().unwrap();
        let device = |n: u32, kind: &str, state: u32| {
            let d = dir.path().join(format!("cooling_device{n}"));
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join("type"), format!("{kind}\n")).unwrap();
            std::fs::write(d.join("cur_state"), format!("{state}\n")).unwrap();
        };
        assert_eq!(cooling_active(dir.path()), None, "no device: cannot tell");
        device(0, "Fan", 3);
        assert_eq!(cooling_active(dir.path()), None, "a fan is not the CPU");
        device(1, "Processor", 0);
        assert_eq!(cooling_active(dir.path()), Some(false));
        device(2, "cpufreq-cpu0", 2);
        assert_eq!(cooling_active(dir.path()), Some(true));
    }
}
