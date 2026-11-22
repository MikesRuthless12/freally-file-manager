//! Best-effort detection of SSD-backed paths.
//!
//! The public [`is_ssd`] is a synchronous probe: it reads sysfs on
//! Linux, shells out to `diskutil` on macOS, and runs a PowerShell
//! one-liner on Windows. All three paths are strictly
//! information-only — the shredder emits a
//! [`ShredEvent::SsdAdvisory`](crate::event::ShredEvent::SsdAdvisory)
//! and proceeds regardless of the answer.
//!
//! Returns:
//! - `Some(true)` — device is an SSD / NVMe (or the platform's
//!   best-guess equivalent).
//! - `Some(false)` — device is spinning media.
//! - `None` — probe failed or the answer is unknown. Callers should
//!   treat this as "no advisory".
//!
//! The probe is `freally_platform::is_ssd`, the copy engine's own: this
//! crate carried a line-for-line copy of it until the RC mark
//! (2026-11-21), so the two could drift apart unseen.

use std::path::Path;

/// Probe whether `path` lives on an SSD. See module-level docs for the
/// exact semantics of `None`.
#[cfg(any(unix, windows))]
pub fn is_ssd(path: &Path) -> Option<bool> {
    freally_platform::is_ssd(path)
}

/// No probe on other platforms: never an advisory.
#[cfg(not(any(unix, windows)))]
pub fn is_ssd(_path: &Path) -> Option<bool> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_returns_option() {
        // Not asserting a value — the host CI runners vary. Just verify
        // the function doesn't panic on a real path.
        let _ = is_ssd(Path::new("."));
    }
}
