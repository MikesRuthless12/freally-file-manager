use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread;
use std::time::Duration;

use crate::{CapabilityGrant, PluginConfig, PluginError, PluginHandle, PluginManifest};

/// Owns the `wasmtime::Engine` shared across plugin instances, the
/// [`PluginConfig`] applied to every `call_hook` dispatch, and the
/// engine-tied epoch ticker that drives wall-clock budget
/// enforcement.
///
/// 46.2 introduced the engine; 46.3 layered the per-call sandbox
/// (`async_support` + `consume_fuel` flipped on in `Config`, fuel
/// and memory budgets dialed via [`PluginConfig`]). 46.4 added
/// `epoch_interruption` + a 1ms ticker thread that calls
/// `Engine::increment_epoch()`. The ticker is owned by the host and
/// stops when the host drops, so loaded handles cannot outlive the
/// host that minted them (handles clone the engine, not the
/// ticker, but a stale handle running after the host drops will
/// still trap on its first epoch check because nothing is
/// advancing the epoch — the deadline never resets).
pub struct PluginHost {
    engine: wasmtime::Engine,
    config: PluginConfig,
    // The clock behind every wall-time budget, shared with each handle
    // this host loads: it stops only when the last of them is dropped. A
    // handle that outlived its host never timed out (Gemini's review, S-33).
    ticker: Arc<EpochTicker>,
}

impl std::fmt::Debug for PluginHost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PluginHost")
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

/// Background thread that drives `Engine::increment_epoch()` on a
/// 1ms cadence so per-call `Store::set_epoch_deadline(N)` deadlines
/// fire after N milliseconds, while a hook call is in flight.
///
/// It waits, parked, while none is: it woke a thousand times a second for
/// as long as a host lived, plugins running or not (Gemini's review, O-3).
/// A deadline is set from the epoch at the call's start, so an epoch that
/// stood still between calls changes no budget.
pub(crate) struct EpochTicker {
    shared: Arc<TickerShared>,
    handle: Option<thread::JoinHandle<()>>,
}

struct TickerShared {
    state: Mutex<TickerState>,
    wake: Condvar,
    /// Epochs advanced, for the tests.
    ticks: AtomicU64,
}

#[derive(Default)]
struct TickerState {
    stop: bool,
    /// Hook calls in flight.
    calls: usize,
}

impl TickerShared {
    fn state(&self) -> MutexGuard<'_, TickerState> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// A hook call in flight: the ticker ticks while one is held.
pub(crate) struct Ticking<'a>(&'a TickerShared);

impl Drop for Ticking<'_> {
    fn drop(&mut self) {
        self.0.state().calls -= 1;
    }
}

impl EpochTicker {
    fn spawn(engine: wasmtime::Engine) -> Self {
        let shared = Arc::new(TickerShared {
            state: Mutex::new(TickerState::default()),
            wake: Condvar::new(),
            ticks: AtomicU64::new(0),
        });
        let ticker = Arc::clone(&shared);
        let handle = thread::Builder::new()
            .name("freally-plugin-epoch-ticker".to_owned())
            .spawn(move || {
                // 1ms tick: tight enough for 50ms wall budgets to
                // fire within ±1ms, loose enough that the syscall
                // overhead on Windows + Linux + macOS stays
                // negligible.
                let tick = Duration::from_millis(1);
                loop {
                    {
                        let mut state = ticker.state();
                        while state.calls == 0 && !state.stop {
                            state = ticker
                                .wake
                                .wait(state)
                                .unwrap_or_else(|poisoned| poisoned.into_inner());
                        }
                        if state.stop {
                            return;
                        }
                    }
                    thread::sleep(tick);
                    engine.increment_epoch();
                    ticker.ticks.fetch_add(1, Ordering::Relaxed);
                }
            })
            .expect("OS must allow spawning a daemon thread");
        EpochTicker {
            shared,
            handle: Some(handle),
        }
    }

    /// Ticks until the returned guard drops: hold it for a hook call.
    pub(crate) fn ticking(&self) -> Ticking<'_> {
        self.shared.state().calls += 1;
        self.shared.wake.notify_one();
        Ticking(&self.shared)
    }

    #[cfg(test)]
    fn ticks(&self) -> u64 {
        self.shared.ticks.load(Ordering::Relaxed)
    }
}

impl Drop for EpochTicker {
    fn drop(&mut self) {
        self.shared.state().stop = true;
        self.shared.wake.notify_one();
        if let Some(handle) = self.handle.take() {
            // Best-effort join. If the ticker thread has already
            // exited (e.g. panic'd) join returns Err — we don't
            // care; the host is dropping anyway.
            let _ = handle.join();
        }
    }
}

impl PluginHost {
    /// Build a fresh host with [`PluginConfig::default`] budgets.
    /// See [`PluginHost::with_config`] for the configurable
    /// constructor.
    pub fn new() -> Self {
        Self::with_config(PluginConfig::default())
    }

    /// Build a fresh host with the given [`PluginConfig`].
    ///
    /// `wasmtime::Config` is built with `consume_fuel(true)` (CPU
    /// budget) and `epoch_interruption(true)` (wall-clock budget,
    /// driven by [`EpochTicker`]). Async support is always-on in
    /// wasmtime 44+ — the explicit `async_support` toggle was
    /// deprecated as a no-op, so we don't call it.
    pub fn with_config(config: PluginConfig) -> Self {
        let mut wt_config = wasmtime::Config::new();
        wt_config.consume_fuel(true);
        wt_config.epoch_interruption(true);
        let engine = wasmtime::Engine::new(&wt_config)
            .expect("default wasmtime config + consume_fuel + epoch_interruption must construct");
        let ticker = Arc::new(EpochTicker::spawn(engine.clone()));
        Self {
            engine,
            config,
            ticker,
        }
    }

    /// Borrow the underlying `wasmtime::Engine`.
    ///
    /// Surfaced so the rest of the runtime (and 46.5's WASI wiring)
    /// can layer a `Linker` against the same engine without forcing
    /// every helper to thread a `&PluginHost` around.
    pub fn engine(&self) -> &wasmtime::Engine {
        &self.engine
    }

    /// Borrow the [`PluginConfig`] in effect for new plugins
    /// loaded from this host.
    pub fn config(&self) -> &PluginConfig {
        &self.config
    }

    /// Compile a plugin from a `.wasm` (or `.wat`) file on disk and
    /// load the adjacent `plugin.toml` manifest with an
    /// **empty** [`CapabilityGrant`].
    ///
    /// Equivalent to [`PluginHost::load_plugin_with_grant`] with
    /// `CapabilityGrant::empty()`. Useful for plugins that declare
    /// no capabilities (so an empty grant trivially covers them);
    /// any plugin that *does* declare capabilities will fail every
    /// `call_hook` with [`PluginError::CapabilityDenied`] until the
    /// caller swaps in a populated grant via
    /// [`PluginHost::load_plugin_with_grant`].
    pub fn load_plugin(&self, wasm_path: &Path) -> Result<PluginHandle, PluginError> {
        self.load_plugin_with_grant(wasm_path, CapabilityGrant::empty())
    }

    /// Compile a plugin and apply the given [`CapabilityGrant`] for
    /// the per-call gate.
    ///
    /// Order of operations:
    /// 1. Read the WASM/WAT bytes (`Io` errors propagate).
    /// 2. Compile via `wasmtime::Module::new` (`Wasmtime` errors
    ///    propagate).
    /// 3. Read and parse the adjacent `plugin.toml` (the file
    ///    named `plugin.toml` in the same directory as
    ///    `wasm_path`); `Manifest` errors propagate.
    ///
    /// The compile-before-manifest order means an invalid-WASM
    /// module surfaces as `Wasmtime`, not `Manifest` (preserves
    /// 46.2's diagnostic shape) — and a missing-WASM file
    /// surfaces as `Io` for the same reason.
    pub fn load_plugin_with_grant(
        &self,
        wasm_path: &Path,
        grant: CapabilityGrant,
    ) -> Result<PluginHandle, PluginError> {
        let bytes = read_capped(wasm_path, MAX_WASM_BYTES)?;
        let module = wasmtime::Module::new(&self.engine, &bytes)?;
        let manifest = read_adjacent_manifest(wasm_path)?;
        Ok(PluginHandle::from_parts(
            self.engine.clone(),
            module,
            self.config.clone(),
            manifest,
            grant,
            Arc::clone(&self.ticker),
        ))
    }
}

impl Default for PluginHost {
    fn default() -> Self {
        Self::new()
    }
}

/// Read the `plugin.toml` adjacent to `wasm_path` (same parent
/// directory). The file is required by the 46.4 contract; absence
/// surfaces as [`PluginError::Manifest`] so the caller gets a
/// uniform diagnostic regardless of whether the manifest was
/// missing or malformed.
fn read_adjacent_manifest(wasm_path: &Path) -> Result<PluginManifest, PluginError> {
    let manifest_path = wasm_path
        .parent()
        .map(|p| p.join("plugin.toml"))
        .ok_or_else(|| {
            PluginError::Manifest(format!(
                "wasm path {} has no parent directory to look for plugin.toml in",
                wasm_path.display()
            ))
        })?;
    let toml_bytes = read_capped(&manifest_path, MAX_MANIFEST_BYTES).map_err(|e| {
        PluginError::Manifest(format!("failed to read {}: {e}", manifest_path.display()))
    })?;
    let toml_src = String::from_utf8(toml_bytes).map_err(|e| {
        PluginError::Manifest(format!("{} is not UTF-8: {e}", manifest_path.display()))
    })?;
    PluginManifest::parse(&toml_src)
}

/// The largest plugin module read and compiled.
const MAX_WASM_BYTES: u64 = 64 * 1024 * 1024;
/// The largest `plugin.toml` read: a manifest is a few lines.
const MAX_MANIFEST_BYTES: u64 = 64 * 1024;

/// A file's bytes, refused unread past `cap` and read through the cap. The
/// module and the manifest were read whole, whatever their size (Gemini's
/// review, S-59).
fn read_capped(path: &Path, cap: u64) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    let too_big = || {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("{} is over the {cap}-byte limit", path.display()),
        )
    };
    if std::fs::metadata(path)?.len() > cap {
        return Err(too_big());
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(cap + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > cap {
        return Err(too_big());
    }
    Ok(bytes)
}

#[cfg(test)]
mod ticker_tests {
    use super::*;

    /// O-3 (Gemini, 2026-12-01): the ticker woke every millisecond for as
    /// long as a host lived. It ticks only while a hook call is in flight.
    #[test]
    fn the_ticker_ticks_only_while_a_call_is_in_flight() {
        let mut config = wasmtime::Config::new();
        config.epoch_interruption(true);
        let ticker = EpochTicker::spawn(wasmtime::Engine::new(&config).unwrap());
        thread::sleep(Duration::from_millis(40));
        assert_eq!(ticker.ticks(), 0, "idle");
        {
            // Waits for the ticks rather than a fixed 40 ms: on GitHub's busy
            // macOS runner a 1 ms sleep can take ten, and 40 ms gave 4 ticks.
            let _call = ticker.ticking();
            let deadline = std::time::Instant::now() + Duration::from_secs(2);
            while ticker.ticks() <= 5 && std::time::Instant::now() < deadline {
                thread::sleep(Duration::from_millis(5));
            }
        }
        let after_call = ticker.ticks();
        assert!(after_call > 5, "{after_call} ticks during a call");
        thread::sleep(Duration::from_millis(40));
        assert!(ticker.ticks() <= after_call + 1, "idle again");
    }
}
