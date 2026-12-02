//! The processors' speed ceiling as Windows holds it, for the power
//! probe's "is the CPU throttled?" (Gemini's review, B-57).

use windows_sys::Win32::System::Power::{CallNtPowerInformation, ProcessorInformation};
use windows_sys::Win32::System::SystemInformation::{GetSystemInfo, SYSTEM_INFO};

/// `PROCESSOR_POWER_INFORMATION`: documented, but in no SDK header.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct ProcessorPower {
    number: u32,
    max_mhz: u32,
    current_mhz: u32,
    /// The maximum times the current thermal throttle limit.
    mhz_limit: u32,
    max_idle_state: u32,
    current_idle_state: u32,
}

/// `(max MHz, limit MHz)` for each processor, or `None` when Windows does
/// not say.
pub fn processor_limits() -> Option<Vec<(u64, u64)>> {
    // SAFETY: GetSystemInfo fills the struct it is given.
    let info = unsafe {
        let mut info: SYSTEM_INFO = std::mem::zeroed();
        GetSystemInfo(&mut info);
        info
    };
    let count = (info.dwNumberOfProcessors as usize).max(1);
    let mut out = vec![ProcessorPower::default(); count];
    let bytes = u32::try_from(count * std::mem::size_of::<ProcessorPower>()).ok()?;
    // SAFETY: `out` holds `count` entries of the documented layout, `bytes`
    // long; no input buffer.
    let status = unsafe {
        CallNtPowerInformation(
            ProcessorInformation,
            std::ptr::null(),
            0,
            out.as_mut_ptr().cast(),
            bytes,
        )
    };
    if status != 0 {
        return None;
    }
    Some(
        out.iter()
            .map(|p| (u64::from(p.max_mhz), u64::from(p.mhz_limit)))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn windows_reports_every_processors_limit() {
        let limits = super::processor_limits().expect("CallNtPowerInformation answers");
        assert!(!limits.is_empty());
        assert!(limits.iter().all(|&(max, limit)| max > 0 && limit > 0));
    }
}
