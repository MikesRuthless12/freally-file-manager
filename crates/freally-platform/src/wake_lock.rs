//! Phase 37 follow-up #2 — OS wake-lock primitives.
//!
//! [`WakeLock`] is a cross-platform RAII handle that, while alive,
//! asks the OS to inhibit screensaver / display sleep. The mobile
//! companion's "Keep desktop awake" toggle (`set_keep_awake`)
//! holds one of these for the duration of an active phone session.
//!
//! Per-platform backing:
//!
//! - **Windows** — `SetThreadExecutionState(ES_CONTINUOUS |
//!   ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED)` on acquire,
//!   `SetThreadExecutionState(ES_CONTINUOUS)` on release. The flags
//!   are session-wide, not thread-bound, despite the name; modern
//!   Windows applies them to the calling process.
//! - **macOS** — `IOPMAssertionCreateWithName` with
//!   `kIOPMAssertionTypePreventUserIdleDisplaySleep`, released via
//!   `IOPMAssertionRelease`.
//! - **Linux** — `org.freedesktop.ScreenSaver.Inhibit` over dbus
//!   (zbus 5). The cookie returned by Inhibit is passed back to
//!   UnInhibit on release.

use std::fmt;

/// RAII guard. Releasing the lock is automatic on drop; calling
/// [`Self::release`] explicitly is fine and idempotent.
pub struct WakeLock {
    #[allow(dead_code)] // Drop impl on `Inner` does the release work.
    inner: Inner,
}

/// Cross-platform error surface.
#[derive(Debug)]
pub enum WakeLockError {
    /// The platform syscall returned a non-success code.
    Platform(String),
    /// The platform's wake-lock primitive isn't available on this
    /// build (e.g. dbus is offline on Linux). Callers can ignore
    /// this — the wake-lock contract is best-effort.
    Unavailable(String),
}

impl fmt::Display for WakeLockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Platform(s) => write!(f, "wake-lock platform: {s}"),
            Self::Unavailable(s) => write!(f, "wake-lock unavailable: {s}"),
        }
    }
}

impl std::error::Error for WakeLockError {}

/// Acquire a wake-lock that prevents the system from going to sleep
/// or starting the screensaver. Drop the returned [`WakeLock`] to
/// release it.
pub fn acquire_keep_awake() -> Result<WakeLock, WakeLockError> {
    Inner::acquire().map(|inner| WakeLock { inner })
}

impl WakeLock {
    /// Release the lock immediately. Idempotent — calling more than
    /// once is a no-op. Drop also releases.
    pub fn release(self) {
        drop(self);
    }
}

impl fmt::Debug for WakeLock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WakeLock").finish()
    }
}

// ---------------------------------------------------------------------
// Per-platform backing
// ---------------------------------------------------------------------

#[cfg(target_os = "windows")]
mod backend_windows {
    use super::WakeLockError;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Power::{
        PowerClearRequest, PowerCreateRequest, PowerRequestDisplayRequired,
        PowerRequestSystemRequired, PowerSetRequest,
    };
    use windows_sys::Win32::System::Threading::{
        POWER_REQUEST_CONTEXT_SIMPLE_STRING, REASON_CONTEXT, REASON_CONTEXT_0,
    };

    /// A power request: it belongs to its handle, not to a thread. The lock
    /// used SetThreadExecutionState, which sets the *calling thread's*
    /// state; taken on one Tokio worker and dropped on another, it reset the
    /// wrong thread and left the first keeping the PC awake for the life of
    /// the process (Gemini's review, B-29).
    pub(super) struct Inner {
        /// The request's HANDLE, as an integer so the lock stays `Send`.
        request: usize,
        display: bool,
        /// The reason Windows shows (`powercfg /requests`), kept for the
        /// request's lifetime.
        _reason: Vec<u16>,
    }

    impl Inner {
        pub fn acquire() -> Result<Self, WakeLockError> {
            let mut reason: Vec<u16> = "Freally File Manager is working on your files"
                .encode_utf16()
                .chain(Some(0))
                .collect();
            let context = REASON_CONTEXT {
                Version: 0, // POWER_REQUEST_CONTEXT_VERSION
                Flags: POWER_REQUEST_CONTEXT_SIMPLE_STRING,
                Reason: REASON_CONTEXT_0 {
                    SimpleReasonString: reason.as_mut_ptr(),
                },
            };
            // SAFETY: `context` and the string it points at are live for
            // the call (and the string for the request's lifetime).
            let request: HANDLE = unsafe { PowerCreateRequest(&context) };
            if request.is_null() || request == INVALID_HANDLE_VALUE {
                return Err(WakeLockError::Platform("PowerCreateRequest failed".into()));
            }
            // SAFETY: `request` is the live request created above.
            let system = unsafe { PowerSetRequest(request, PowerRequestSystemRequired) } != 0;
            if !system {
                // SAFETY: closes the request created above, once.
                unsafe { CloseHandle(request) };
                return Err(WakeLockError::Platform(
                    "PowerSetRequest(SystemRequired) failed".into(),
                ));
            }
            // SAFETY: as above; the display is kept on as before, best-effort.
            let display = unsafe { PowerSetRequest(request, PowerRequestDisplayRequired) } != 0;
            Ok(Self {
                request: request as usize,
                display,
                _reason: reason,
            })
        }
    }

    impl Drop for Inner {
        fn drop(&mut self) {
            let request = self.request as HANDLE;
            // SAFETY: the request this lock created; cleared and closed
            // once, from whichever thread drops it.
            unsafe {
                PowerClearRequest(request, PowerRequestSystemRequired);
                if self.display {
                    PowerClearRequest(request, PowerRequestDisplayRequired);
                }
                CloseHandle(request);
            }
        }
    }
}

#[cfg(target_os = "macos")]
mod backend_macos {
    use super::WakeLockError;
    use core_foundation_sys::base::{CFAllocatorRef, CFRelease, CFTypeRef, kCFAllocatorDefault};
    use core_foundation_sys::string::{
        CFStringCreateWithCString, CFStringRef, kCFStringEncodingUTF8,
    };
    use std::ffi::CString;
    use std::os::raw::{c_int, c_void};

    type IOPMAssertionID = u32;
    type IOPMAssertionLevel = u32;

    const K_IOPM_ASSERTION_LEVEL_ON: IOPMAssertionLevel = 255;
    const K_IO_RETURN_SUCCESS: c_int = 0;

    #[link(name = "IOKit", kind = "framework")]
    unsafe extern "C" {
        fn IOPMAssertionCreateWithName(
            assertion_type: CFStringRef,
            assertion_level: IOPMAssertionLevel,
            assertion_name: CFStringRef,
            assertion_id: *mut IOPMAssertionID,
        ) -> c_int;

        fn IOPMAssertionRelease(assertion_id: IOPMAssertionID) -> c_int;
    }

    pub(super) struct Inner {
        id: IOPMAssertionID,
    }

    impl Inner {
        pub fn acquire() -> Result<Self, WakeLockError> {
            let assertion_type = make_cfstring("PreventUserIdleDisplaySleep")
                .ok_or_else(|| WakeLockError::Platform("CFString assertion-type".into()))?;
            let assertion_name = make_cfstring("Freally File Manager mobile companion")
                .ok_or_else(|| WakeLockError::Platform("CFString name".into()))?;
            let mut id: IOPMAssertionID = 0;
            // SAFETY: IOPMAssertionCreateWithName is documented to
            // accept any thread. The CFStringRefs are owned by us;
            // we release them after the call.
            let rc = unsafe {
                IOPMAssertionCreateWithName(
                    assertion_type,
                    K_IOPM_ASSERTION_LEVEL_ON,
                    assertion_name,
                    &mut id,
                )
            };
            unsafe {
                CFRelease(assertion_type as CFTypeRef);
                CFRelease(assertion_name as CFTypeRef);
            }
            if rc != K_IO_RETURN_SUCCESS {
                return Err(WakeLockError::Platform(format!(
                    "IOPMAssertionCreateWithName returned {rc}"
                )));
            }
            Ok(Self { id })
        }
    }

    impl Drop for Inner {
        fn drop(&mut self) {
            // Capture the return code: if IOKit refuses to release the
            // assertion the wake-lock persists silently, which on macOS
            // means the laptop stays awake until reboot. Not a security
            // risk, but a UX one — surface it loudly so someone can
            // notice. Drop must not panic, so log + drop the error.
            // SAFETY: `self.id` was returned by a successful
            // `IOPMAssertionCreateWithName`; the only way it would be
            // invalid is if a previous Drop already ran, which can't
            // happen because Drop runs at most once per value.
            let rc = unsafe { IOPMAssertionRelease(self.id) };
            if rc != K_IO_RETURN_SUCCESS {
                eprintln!(
                    "freally-platform: IOPMAssertionRelease returned {rc} for assertion id {} \
                     — wake-lock may persist; the system could stay awake until reboot",
                    self.id
                );
            }
        }
    }

    fn make_cfstring(s: &str) -> Option<CFStringRef> {
        let cstr = CString::new(s).ok()?;
        let alloc: CFAllocatorRef = unsafe { kCFAllocatorDefault };
        let ptr = unsafe { CFStringCreateWithCString(alloc, cstr.as_ptr(), kCFStringEncodingUTF8) };
        if ptr.is_null() { None } else { Some(ptr) }
    }

    #[allow(dead_code)]
    fn _unused(p: *mut c_void) {
        let _ = p;
    }
}

#[cfg(target_os = "linux")]
mod backend_linux {
    use super::WakeLockError;
    use zbus::{Connection, blocking};

    pub(super) struct Inner {
        conn: blocking::Connection,
        cookie: u32,
    }

    #[zbus::proxy(
        interface = "org.freedesktop.ScreenSaver",
        default_service = "org.freedesktop.ScreenSaver",
        default_path = "/org/freedesktop/ScreenSaver"
    )]
    trait ScreenSaver {
        fn inhibit(&self, application_name: &str, reason_for_inhibit: &str) -> zbus::Result<u32>;
        fn un_inhibit(&self, cookie: u32) -> zbus::Result<()>;
    }

    /// zbus's blocking calls start a runtime of their own and panic on a
    /// thread already driving one: the copy runner takes the lock on a tokio
    /// worker (found 2026-11-17 in the Linux end to end, every copy job
    /// died). So each call runs on a thread of its own, joined at once.
    fn off_runtime<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Option<T> {
        std::thread::Builder::new()
            .name("freally-wake-lock".into())
            .spawn(work)
            .ok()?
            .join()
            .ok()
    }

    impl Inner {
        pub fn acquire() -> Result<Self, WakeLockError> {
            off_runtime(|| {
                let conn = blocking::Connection::session()
                    .map_err(|e| WakeLockError::Unavailable(format!("dbus session: {e}")))?;
                let proxy = ScreenSaverProxyBlocking::new(&conn)
                    .map_err(|e| WakeLockError::Unavailable(format!("ScreenSaver proxy: {e}")))?;
                let cookie = proxy
                    .inhibit(
                        "Freally File Manager",
                        "Keeping the computer awake while files copy",
                    )
                    .map_err(|e| WakeLockError::Platform(format!("Inhibit: {e}")))?;
                Ok(Self { conn, cookie })
            })
            .unwrap_or_else(|| {
                Err(WakeLockError::Platform(
                    "the wake-lock thread failed".into(),
                ))
            })
        }
    }

    impl Drop for Inner {
        fn drop(&mut self) {
            let conn = self.conn.clone();
            let cookie = self.cookie;
            let _ = off_runtime(move || {
                if let Ok(proxy) = ScreenSaverProxyBlocking::new(&conn) {
                    let _ = proxy.un_inhibit(cookie);
                }
            });
        }
    }

    // Suppress the unused-import warning when zbus isn't pulled in
    // by another module on this target.
    #[allow(dead_code)]
    fn _unused(_: Connection) {}
}

#[cfg(target_os = "windows")]
use backend_windows::Inner;

#[cfg(target_os = "macos")]
use backend_macos::Inner;

#[cfg(target_os = "linux")]
use backend_linux::Inner;

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
mod backend_other {
    use super::WakeLockError;

    pub(super) struct Inner;

    impl Inner {
        pub fn acquire() -> Result<Self, WakeLockError> {
            Err(WakeLockError::Unavailable(
                "wake-lock not implemented for this platform".into(),
            ))
        }
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
use backend_other::Inner;

#[cfg(test)]
mod tests {
    use super::*;

    /// B-29 (Gemini, 2026-12-01): the lock set the calling thread's execution
    /// state; taken on one Tokio worker and dropped on another, it reset the
    /// wrong thread and left the first keeping the PC awake for good.
    #[cfg(target_os = "windows")]
    #[test]
    fn a_lock_dropped_on_another_thread_leaves_no_thread_holding_the_pc_awake() {
        use windows_sys::Win32::System::Power::{
            ES_CONTINUOUS, ES_SYSTEM_REQUIRED, SetThreadExecutionState,
        };
        let (to_dropper, at_dropper) = std::sync::mpsc::channel::<WakeLock>();
        let dropper = std::thread::spawn(move || drop(at_dropper.recv().unwrap()));
        let left = std::thread::spawn(move || {
            to_dropper
                .send(acquire_keep_awake().expect("a wake lock"))
                .unwrap();
            // Wait for the drop on the other thread, then read (and reset)
            // what this thread was left asking for.
            std::thread::sleep(std::time::Duration::from_millis(200));
            // SAFETY: sets and returns this thread's own execution state.
            unsafe { SetThreadExecutionState(ES_CONTINUOUS) }
        })
        .join()
        .unwrap();
        dropper.join().unwrap();
        assert_eq!(
            left & ES_SYSTEM_REQUIRED,
            0,
            "the taking thread still holds the PC awake: {left:#x}"
        );
    }

    /// The copy runner takes the lock on a tokio worker (found 2026-11-17 in
    /// the Linux end to end: zbus's blocking calls start a runtime of their
    /// own, panicked there, and every copy job died). Taken and released
    /// there, it must not panic, whatever the bus says.
    #[test]
    fn taken_and_released_inside_a_runtime() {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .build()
            .unwrap();
        rt.block_on(async {
            tokio::spawn(async {
                if let Ok(lock) = acquire_keep_awake() {
                    lock.release();
                }
            })
            .await
            .expect("the wake-lock panicked on a runtime worker");
        });
    }

    #[test]
    fn acquire_and_release_does_not_panic() {
        // Best-effort assertion: on a CI host without dbus / IOKit
        // / Win32 the call may surface `Unavailable`. Either
        // outcome is acceptable; what we're testing is that the
        // surface is callable at all.
        match acquire_keep_awake() {
            Ok(lock) => lock.release(),
            Err(WakeLockError::Unavailable(_)) => {}
            Err(WakeLockError::Platform(e)) => {
                // Some test environments (sandboxed CI) reject the
                // call; treat as soft-success since the lock is
                // best-effort by contract.
                eprintln!("wake-lock platform error (allowed): {e}");
            }
        }
    }
}
