//! The copier at full speed while it copies (roadmap 17.5ak, 2026-12-06).
//!
//! Windows' power throttling (EcoQoS) runs a process it judges to be in the
//! background on its efficient cores at a lower clock. A copy is that
//! process whenever its window is not in front: every copy taken from
//! Explorer, every copy of the command line in a background console. On
//! 10,000 files of 4 KB that cost 19 % (6.33 s against 5.14 s, median of
//! three, measured 2026-12-06).
//!
//! [`full_speed`] tells Windows not to throttle this process's execution
//! speed while a job runs (`SetProcessInformation`, `ProcessPowerThrottling`,
//! the documented opt-out), and the last job's guard gives the choice back
//! to Windows. Nothing is measured to decide it: on while any job runs, off
//! when none does (the legal register's *The 17.5ak check*: driven by no
//! reading of CPU, heat or power). Elsewhere a guard that does nothing.

use std::sync::Mutex;

/// How many jobs hold the process at full speed.
static HOLDERS: Mutex<u32> = Mutex::new(0);

/// One running job's hold on full speed: dropping the last one gives the
/// choice back to Windows.
#[must_use = "full speed lasts only while the guard is held"]
#[derive(Debug)]
pub struct FullSpeed(());

/// Hold this process at full speed until the guard drops.
pub fn full_speed() -> FullSpeed {
    let mut holders = HOLDERS.lock().unwrap_or_else(|p| p.into_inner());
    *holders += 1;
    if *holders == 1 {
        tell_windows(true);
    }
    FullSpeed(())
}

impl Drop for FullSpeed {
    fn drop(&mut self) {
        let mut holders = HOLDERS.lock().unwrap_or_else(|p| p.into_inner());
        *holders = holders.saturating_sub(1);
        if *holders == 0 {
            tell_windows(false);
        }
    }
}

/// `true`: don't throttle this process's execution speed; `false`: the
/// choice is Windows' own again. Best effort: a Windows that refuses it
/// copies as it did before.
#[cfg(windows)]
fn tell_windows(full: bool) {
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        PROCESS_POWER_THROTTLING_EXECUTION_SPEED, PROCESS_POWER_THROTTLING_STATE,
        ProcessPowerThrottling, SetProcessInformation,
    };
    // Control on with the state off: never throttled. Both off: the
    // system decides, as for any process that never asked.
    let state = PROCESS_POWER_THROTTLING_STATE {
        Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        ControlMask: if full {
            PROCESS_POWER_THROTTLING_EXECUTION_SPEED
        } else {
            0
        },
        StateMask: 0,
    };
    // SAFETY: a documented struct of the documented size, for the current
    // process's own pseudo-handle.
    let _ = unsafe {
        SetProcessInformation(
            GetCurrentProcess(),
            ProcessPowerThrottling,
            (&state as *const PROCESS_POWER_THROTTLING_STATE).cast(),
            std::mem::size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
        )
    };
}

#[cfg(not(windows))]
fn tell_windows(_full: bool) {}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tests share the process's one count: one at a time.
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

    /// What Windows says about this process's execution speed: `Some(true)`
    /// when this process has told it not to throttle, `Some(false)` when
    /// the choice is Windows' own, `None` when it can't be read.
    #[cfg(windows)]
    fn told_not_to_throttle() -> Option<bool> {
        use windows_sys::Win32::System::Threading::{
            GetCurrentProcess, GetProcessInformation, PROCESS_POWER_THROTTLING_CURRENT_VERSION,
            PROCESS_POWER_THROTTLING_EXECUTION_SPEED, PROCESS_POWER_THROTTLING_STATE,
            ProcessPowerThrottling,
        };
        let mut state = PROCESS_POWER_THROTTLING_STATE {
            Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
            ControlMask: 0,
            StateMask: 0,
        };
        // SAFETY: a documented struct of the documented size, for the
        // current process's own pseudo-handle.
        let ok = unsafe {
            GetProcessInformation(
                GetCurrentProcess(),
                ProcessPowerThrottling,
                (&mut state as *mut PROCESS_POWER_THROTTLING_STATE).cast(),
                std::mem::size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
            )
        };
        (ok != 0).then_some(
            state.ControlMask & PROCESS_POWER_THROTTLING_EXECUTION_SPEED != 0
                && state.StateMask & PROCESS_POWER_THROTTLING_EXECUTION_SPEED == 0,
        )
    }

    /// ⛔ Found 2026-12-06: Windows throttled a copy whose window was not
    /// in front (19 % on small files). While a job holds full speed the
    /// process has told Windows not to throttle it, and the last job's end
    /// gives the choice back.
    #[cfg(windows)]
    #[test]
    fn a_job_runs_at_full_speed_and_the_last_one_gives_the_choice_back() {
        let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|p| p.into_inner());
        let Some(before) = told_not_to_throttle() else {
            eprintln!("SKIPPED: this Windows can't report its power throttling");
            return;
        };
        assert!(!before, "nothing holds full speed yet");
        let first = full_speed();
        assert_eq!(told_not_to_throttle(), Some(true));
        let second = full_speed();
        drop(first);
        assert_eq!(told_not_to_throttle(), Some(true), "a job still runs");
        drop(second);
        assert_eq!(
            told_not_to_throttle(),
            Some(false),
            "the choice is Windows' again"
        );
    }

    #[test]
    fn every_guard_is_counted_and_let_go() {
        let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|p| p.into_inner());
        let base = *HOLDERS.lock().unwrap();
        let a = full_speed();
        let b = full_speed();
        assert_eq!(*HOLDERS.lock().unwrap(), base + 2);
        drop(a);
        drop(b);
        assert_eq!(*HOLDERS.lock().unwrap(), base);
    }
}
