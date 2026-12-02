//! The GCRA token bucket. See the crate-level docs for the wiring
//! story.
//!
//! The external knobs are [`Shape::new`], [`Shape::set_rate`], and
//! [`Shape::permit`]. Everything else is internal plumbing: the live
//! `governor` limiter lives behind an `ArcSwap` so a tokio task
//! driving the schedule can replace the rate mid-copy without
//! pausing the hot-path `permit` awaits.

use std::num::NonZeroU32;
use std::sync::Arc;

use arc_swap::ArcSwap;
use governor::{
    Quota, RateLimiter,
    clock::DefaultClock,
    state::{InMemoryState, NotKeyed},
};

/// Bytes-per-second wrapper. Opaque on purpose so arithmetic with
/// raw `u64` rates doesn't silently confuse bits / bytes / bits-per-
/// second.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ByteRate(u64);

impl ByteRate {
    /// `n` bytes per second. `0` is a valid value and means
    /// "blocked" — a `Shape` with rate `0` never issues permits
    /// (the GCRA bucket is empty and refills at zero rate).
    pub const fn new(bytes_per_second: u64) -> Self {
        Self(bytes_per_second)
    }

    /// Convenience for SI-style rates. `512` = 512 B/s,
    /// `ByteRate::kibibytes_per_second(512)` = 512 KiB/s.
    pub const fn kibibytes_per_second(n: u64) -> Self {
        // Saturating: an absurd figure is "as fast as there is", not an
        // overflow (Gemini's review, B-59).
        Self(n.saturating_mul(1024))
    }

    /// `n` MiB/s. Used by the Settings mirror.
    pub const fn mebibytes_per_second(n: u64) -> Self {
        Self(n.saturating_mul(1024 * 1024))
    }

    /// Raw bytes-per-second.
    pub const fn bytes_per_second(self) -> u64 {
        self.0
    }

    /// True when the rate is `0` — `permit` will block forever.
    pub const fn is_off(self) -> bool {
        self.0 == 0
    }
}

/// The opaque governor type we end up with. Pinned through this
/// alias so the hot-path code isn't sprinkled with eight-parameter
/// generic bounds.
type Limiter = RateLimiter<NotKeyed, InMemoryState, DefaultClock>;

/// The live bucket + metadata swapped in on every [`Shape::set_rate`].
/// Kept as a plain struct (no `Default`) because construction always
/// goes through [`Shape::build_inner`].
struct ShapeInner {
    /// `None` = unlimited, skip the limiter entirely. `Some` =
    /// limited at `burst_bytes` per second with matching burst
    /// capacity.
    limiter: Option<Limiter>,
    /// Governor's burst capacity — at most this many bytes can be
    /// requested in a single `until_n_ready` call without splitting.
    /// For `Quota::per_second(n)` this equals `n`.
    burst_bytes: u32,
    /// Pulled out of `Limiter` once so hot-path `permit` doesn't have
    /// to consult the live Quota shape; also handy for tests.
    current_rate: Option<ByteRate>,
}

/// GCRA bandwidth-shaping token bucket.
///
/// Cheap to clone (one `ArcSwap` read), safe to call concurrently
/// from any tokio task. See crate-level docs for the engine-wiring
/// story and the `Schedule` companion.
pub struct Shape {
    inner: ArcSwap<ShapeInner>,
    /// Woken by every cap change, for reads parked on an off cap.
    changed: tokio::sync::Notify,
}

impl std::fmt::Debug for Shape {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let guard = self.inner.load();
        f.debug_struct("Shape")
            .field("rate", &guard.current_rate)
            .field("burst_bytes", &guard.burst_bytes)
            .finish()
    }
}

impl Shape {
    /// Build a shape with the given cap.
    ///
    /// `None` is unlimited (the GCRA bucket is skipped entirely;
    /// `permit` returns instantly). `Some(ByteRate(0))` blocks
    /// forever — [`ByteRate::is_off`] surfaces that case without
    /// having to inspect the inner u64.
    pub fn new(rate: Option<ByteRate>) -> Self {
        Self {
            inner: ArcSwap::from_pointee(Self::build_inner(rate)),
            changed: tokio::sync::Notify::new(),
        }
    }

    /// Hot-update the cap. Racing `permit` awaits continue on the
    /// pre-swap limiter; the next permit after the swap honours the
    /// new rate. `ArcSwap` means this never blocks the copy loop.
    pub fn set_rate(&self, rate: Option<ByteRate>) {
        // The same cap again changes nothing: rebuilt, it handed out a
        // fresh full burst each time the scheduler re-applied it, once a
        // minute (Gemini's review, B-59).
        if rate == self.current_rate() {
            return;
        }
        self.inner.store(Arc::new(Self::build_inner(rate)));
        self.changed.notify_waiters();
    }

    /// The currently-active cap. Returns the `None` / `Some(ByteRate)`
    /// value passed to the most recent `new` / `set_rate`; useful for
    /// rendering the "🔻 30 MB/s" header badge.
    pub fn current_rate(&self) -> Option<ByteRate> {
        self.inner.load().current_rate
    }

    /// Consume `bytes` worth of cells, awaiting if the bucket is
    /// currently empty. A `None`-rate shape short-circuits and
    /// returns instantly.
    ///
    /// Requests larger than the bucket's burst capacity are split
    /// into burst-sized chunks internally; the total wall time is
    /// `bytes / rate` plus whatever replenishment jitter the GCRA
    /// introduces. Governor is accurate to within a few
    /// microseconds on a real-time clock.
    pub async fn permit(&self, bytes: u64) {
        if bytes == 0 {
            return;
        }
        let mut remaining = bytes;
        while remaining > 0 {
            // Snapshot the live Arc<ShapeInner> for each chunk, not once
            // per request: a cap changed or lifted while this read waits
            // applies from its next chunk (RC mark, 2026-11-18: a lifted
            // cap left a waiting read crawling at the old rate to its
            // end). Dropping the guard before the await means `set_rate`
            // never stalls on this task's continuation.
            // Listening before looking, so a change between the two is not
            // missed.
            let changed = self.changed.notified();
            let inner = self.inner.load_full();
            // Off lets nothing through until the cap changes: it was 1 byte
            // a second with a burst of 1, so bytes still went (B-59).
            if inner.current_rate.is_some_and(ByteRate::is_off) {
                drop(inner);
                changed.await;
                continue;
            }
            let Some(limiter) = inner.limiter.as_ref() else {
                // Unlimited — no-op hot path, matches pre-Phase-21
                // engine behaviour.
                return;
            };
            let burst = inner.burst_bytes.max(1);
            let chunk = remaining.min(u64::from(burst)).max(1);
            // Safe: `chunk` is clamped to `burst <= u32::MAX` and
            // `max(1)` guarantees non-zero.
            let nz = NonZeroU32::new(chunk as u32)
                .unwrap_or_else(|| NonZeroU32::new(1).expect("1 is non-zero"));
            // `until_n_ready` only errors when `n > burst`; we
            // clamped above, so this is unreachable in practice.
            // Treat a pathological error as "unlimited for this
            // chunk" to avoid stalling a copy on a governor edge
            // case no user can hit.
            let _ = limiter.until_n_ready(nz).await;
            remaining = remaining.saturating_sub(chunk);
        }
    }

    /// Internal constructor used by both `new` and `set_rate`.
    fn build_inner(rate: Option<ByteRate>) -> ShapeInner {
        match rate {
            None => ShapeInner {
                limiter: None,
                burst_bytes: 0,
                current_rate: None,
            },
            Some(r) => {
                let bps_u64 = r.bytes_per_second();
                // Governor's NonZeroU32 quota caps at 4 GiB/s. A
                // rate of 0 is modelled by "smallest possible"
                // quota (1 byte/s) plus a burst of 1 — `permit`
                // then effectively sleeps one second per byte,
                // which is the closest "paused" approximation a
                // GCRA token bucket can express. Genuinely-zero
                // rates should not hit this constructor: callers
                // use `None` for unlimited and the settings UI
                // doesn't expose a 0-bps knob.
                let effective = bps_u64.clamp(1, u32::MAX as u64) as u32;
                let nz = NonZeroU32::new(effective).expect("clamped to >= 1");
                let quota = Quota::per_second(nz);
                // `allow_burst` defaults to `replenish_interval *
                // rate` which for `per_second(n)` is exactly `n` —
                // one second's worth of bytes. That matches the
                // usual "let the copy land a full second's budget
                // in one gulp, then smooth out" behaviour users
                // expect from a bandwidth cap.
                let limiter = RateLimiter::direct(quota);
                ShapeInner {
                    limiter: Some(limiter),
                    burst_bytes: effective,
                    current_rate: Some(r),
                }
            }
        }
    }
}

impl Default for Shape {
    fn default() -> Self {
        Self::new(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    /// B-59 (Gemini, 2026-12-01): rate 0 ("off", as a schedule sets it)
    /// became 1 byte a second with a burst of 1, so bytes still went through.
    /// Off lets nothing through until the cap changes.
    #[tokio::test(flavor = "multi_thread")]
    async fn an_off_cap_lets_nothing_through_until_it_changes() {
        let shape = std::sync::Arc::new(Shape::new(Some(ByteRate::new(0))));
        let waiting = tokio::time::timeout(Duration::from_millis(1500), shape.permit(1)).await;
        assert!(waiting.is_err(), "a byte went through an off cap");
        let lifted = std::sync::Arc::clone(&shape);
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(100)).await;
            lifted.set_rate(None);
        });
        let resumed = tokio::time::timeout(Duration::from_secs(2), shape.permit(1)).await;
        assert!(resumed.is_ok(), "lifting the cap did not let the read on");
    }

    /// B-59: setting the same cap again built a fresh limiter, with a fresh
    /// full burst, every time the scheduler re-applied it (once a minute).
    #[tokio::test(flavor = "multi_thread")]
    async fn reapplying_the_same_cap_grants_no_fresh_burst() {
        let shape = Shape::new(Some(ByteRate::new(1000)));
        shape.permit(1000).await; // the first second's burst
        shape.set_rate(Some(ByteRate::new(1000)));
        let next = tokio::time::timeout(Duration::from_millis(300), shape.permit(1000)).await;
        assert!(next.is_err(), "the same cap handed out a fresh burst");
    }

    /// B-59: the KiB and MiB helpers overflowed.
    #[test]
    fn the_unit_helpers_saturate() {
        assert_eq!(
            ByteRate::kibibytes_per_second(u64::MAX).bytes_per_second(),
            u64::MAX
        );
        assert_eq!(
            ByteRate::mebibytes_per_second(u64::MAX).bytes_per_second(),
            u64::MAX
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn unlimited_permit_is_instant() {
        let shape = Shape::new(None);
        let started = Instant::now();
        shape.permit(16 * 1024 * 1024).await;
        // Under the unlimited path we don't even touch governor —
        // the call should return in well under 1 ms on any machine.
        assert!(
            started.elapsed().as_millis() < 50,
            "unlimited permit took {:?}",
            started.elapsed()
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn set_rate_updates_current_rate() {
        let shape = Shape::new(None);
        assert!(shape.current_rate().is_none());
        shape.set_rate(Some(ByteRate::mebibytes_per_second(32)));
        assert_eq!(
            shape.current_rate(),
            Some(ByteRate::mebibytes_per_second(32))
        );
        shape.set_rate(None);
        assert!(shape.current_rate().is_none());
    }

    /// RC mark, 2026-11-18: a cap lifted while a read waits for its share
    /// must free that read within about a second, not leave it crawling
    /// at the old rate for the rest of its bytes.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_cap_lifted_mid_request_frees_it_from_the_next_chunk() {
        let shape = std::sync::Arc::new(Shape::new(Some(ByteRate::new(1_000))));
        let started = Instant::now();
        // 6 000 bytes at 1 000 B/s: the first second's burst at once,
        // then about 5 s more at the old rate.
        let waiting = {
            let shape = shape.clone();
            tokio::spawn(async move { shape.permit(6_000).await })
        };
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        shape.set_rate(None);
        waiting.await.expect("the permit task");
        let elapsed = started.elapsed().as_millis();
        assert!(
            elapsed < 2_500,
            "the lifted cap held the request for {elapsed} ms"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn permit_respects_rate_ballpark() {
        // A fresh GCRA bucket starts with a full burst's worth of
        // cells (one second at the configured rate). We drain the
        // burst first so the second permit pays the "actually
        // bandwidth-limited" cost. At 8 MiB/s, draining the
        // 8 MiB burst then asking for another 4 MiB should take
        // roughly 500 ms (the bucket has to refill 4 MiB of cells
        // at 8 MiB/s). Upper bound is generous for slow CI
        // runners; the tight-band assertion lives in the smoke
        // test.
        let shape = Shape::new(Some(ByteRate::mebibytes_per_second(8)));
        // Drain the initial 8 MiB burst (two 4 MiB permits keep
        // each call inside the burst ceiling).
        shape.permit(4 * 1024 * 1024).await;
        shape.permit(4 * 1024 * 1024).await;
        let started = Instant::now();
        shape.permit(4 * 1024 * 1024).await;
        let elapsed = started.elapsed().as_millis();
        assert!(
            (300..=2000).contains(&elapsed),
            "post-burst permit of 4 MiB @ 8 MiB/s took {elapsed} ms (expected 300..=2000)"
        );
    }
}
