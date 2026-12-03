//! Phase 44.2a — Tauri IPC bridge for whole-drive sanitize.
//!
//! Four commands:
//!
//! - `sanitize_list_devices()` — returns common block-device path
//!   candidates the user might pick. On Linux, scans `/sys/block`
//!   for `nvme*` / `sd*` entries. On macOS, parses `diskutil list`.
//!   On Windows, returns the empty list (the user types
//!   `\\.\\PhysicalDriveN` manually until Phase 44.3 wires
//!   `IOCTL_STORAGE_QUERY_PROPERTY` enumeration).
//! - `sanitize_capabilities(device)` — read-only probe via the
//!   platform helper. No elevation required.
//! - `sanitize_run(device, mode, model_typed)` — runs the sanitize
//!   through `whole_drive_sanitize`. Validates the typed
//!   drive-model matches the helper's reported model (third
//!   confirmation contract). Streams `sanitize-started` /
//!   `sanitize-progress` / `sanitize-completed` Tauri events to the
//!   frontend; returns the final `SanitizeReportDto` on success.
//! - `sanitize_free_space_trim(device)` — runs free-space TRIM via
//!   the platform helper. macOS only in Phase 44.2; Linux + Windows
//!   surface "not implemented" through the typed error.
//!
//! The platform helper itself is constructed once at startup
//! (`sanitize_helper()` factory below) and held inside an
//! `Arc<dyn SanitizeHelper>` per command invocation.

use std::path::PathBuf;
use std::sync::Arc;

use freally_core::CopyControl;
use freally_secure_delete::{
    SanitizeCapabilities, SanitizeHelper, SanitizeReport, ShredEvent, SsdSanitizeMode,
    free_space_trim, sanitize_capabilities, whole_drive_sanitize,
};
use serde::Serialize;
use tauri::{AppHandle, Emitter};
use tokio::sync::mpsc;

#[cfg(target_os = "linux")]
use freally_secure_delete::LinuxSanitizeHelper;
#[cfg(target_os = "macos")]
use freally_secure_delete::MacosSanitizeHelper;
#[cfg(target_os = "windows")]
use freally_secure_delete::WindowsSanitizeHelper;

/// Build the platform's concrete [`SanitizeHelper`] impl. Phase
/// 44.2 picks the right one at compile time per `target_os`. A
/// future phase that wants pluggable helpers (e.g. a network-mode
/// sanitize broker) replaces this with a factory function on
/// `AppState`.
fn sanitize_helper() -> Arc<dyn SanitizeHelper> {
    #[cfg(target_os = "linux")]
    {
        Arc::new(LinuxSanitizeHelper::new())
    }
    #[cfg(target_os = "macos")]
    {
        Arc::new(MacosSanitizeHelper::new())
    }
    #[cfg(target_os = "windows")]
    {
        Arc::new(WindowsSanitizeHelper::new())
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        Arc::new(freally_secure_delete::NoopSanitizeHelper::new())
    }
}

/// Wire shape for [`SanitizeCapabilities`]. `modes` is rendered as
/// the stable wire-name strings (`nvme-format`, `opal-crypto-erase`,
/// etc.) so JSON consumers don't need to track the Rust enum's
/// discriminant order.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SanitizeCapabilitiesDto {
    pub trim: bool,
    pub modes: Vec<&'static str>,
    pub bus: String,
    pub model: String,
    /// Phase 44.2 — derived predicate so the UI can branch on
    /// "is this a guaranteed instant op?" without rebuilding the
    /// match logic in JS.
    pub has_guaranteed_crypto_erase: bool,
}

impl From<SanitizeCapabilities> for SanitizeCapabilitiesDto {
    fn from(c: SanitizeCapabilities) -> Self {
        let has = c.has_guaranteed_crypto_erase();
        Self {
            trim: c.trim,
            modes: c.modes.iter().map(|m| m.name()).collect(),
            bus: c.bus,
            model: c.model,
            has_guaranteed_crypto_erase: has,
        }
    }
}

/// Wire shape for [`SanitizeReport`].
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SanitizeReportDto {
    pub device: String,
    pub mode: &'static str,
    pub duration_ms: u64,
}

impl From<SanitizeReport> for SanitizeReportDto {
    fn from(r: SanitizeReport) -> Self {
        Self {
            device: r.device.display().to_string(),
            mode: r.mode.name(),
            duration_ms: r.duration.as_millis() as u64,
        }
    }
}

/// Wire shape for the per-progress event the frontend listens for.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SanitizeProgressEvent {
    pub device: String,
    pub mode: &'static str,
    pub percent: u8,
}

/// `sanitize_list_devices()` — best-effort enumeration. Returns
/// candidate block-device paths the user might pick. Empty list
/// when enumeration isn't implemented for the platform.
#[tauri::command]
pub async fn sanitize_list_devices() -> Result<Vec<String>, String> {
    // The helper is a process: off the main thread (Gemini's review, O-21).
    crate::ipc_safety::off_main(|| {
        let helper = sanitize_helper();
        list_devices_via_helper(&*helper)
    })
    .await
}

#[cfg(target_os = "linux")]
fn list_devices_via_helper(_helper: &dyn SanitizeHelper) -> Result<Vec<String>, String> {
    let entries = std::fs::read_dir("/sys/block").map_err(|e| format!("read /sys/block: {e}"))?;
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let s = name.to_string_lossy();
        if s.starts_with("nvme") || s.starts_with("sd") || s.starts_with("vd") {
            out.push(format!("/dev/{s}"));
        }
    }
    out.sort();
    Ok(out)
}

#[cfg(target_os = "macos")]
fn list_devices_via_helper(_helper: &dyn SanitizeHelper) -> Result<Vec<String>, String> {
    // `diskutil list -plist` returns an XML plist with
    // `AllDisksAndPartitions`. We hand-parse the top-level
    // `<key>DeviceIdentifier</key><string>diskN</string>` entries
    // for the user-pickable disks. Free of any XML/plist crate
    // dep — narrow grep on the line shape.
    let output = std::process::Command::new("diskutil")
        .arg("list")
        .output()
        .map_err(|e| format!("spawn diskutil list: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "diskutil list failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    // The `diskutil list` text output starts each volume header
    // with `/dev/diskN (...)` or similar. Pull the leading token
    // from any line that matches. Phase 44.2 post-review (M2): the
    // id must be digits-only so partition/slice identifiers like
    // `disk0s1` (whole-disk-identifier with a partition suffix)
    // don't pollute the picker — sanitize is for whole drives,
    // not partitions.
    let mut out = Vec::new();
    for line in stdout.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("/dev/disk") {
            let id: String = rest.split_whitespace().next().unwrap_or("").to_string();
            if !id.is_empty() && id.chars().all(|c| c.is_ascii_digit()) {
                out.push(format!("/dev/disk{id}"));
            }
        }
    }
    out.sort();
    out.dedup();
    Ok(out)
}

#[cfg(target_os = "windows")]
fn list_devices_via_helper(_helper: &dyn SanitizeHelper) -> Result<Vec<String>, String> {
    // Phase 44.3c — enumerate physical drives via freally-platform's
    // safe IOCTL_STORAGE_QUERY_PROPERTY wrapper. Probes
    // \\.\PhysicalDrive0..31 and returns those that opened
    // successfully. Empty list when the user has no drives or
    // when CreateFileW denies access on every probe (rare —
    // GENERIC_READ on physical-drive paths works for standard
    // users).
    Ok(freally_platform::windows_enumerate_physical_drives())
}

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
fn list_devices_via_helper(_helper: &dyn SanitizeHelper) -> Result<Vec<String>, String> {
    Ok(Vec::new())
}

/// `sanitize_capabilities(device)` — read-only probe. Wraps
/// [`freally_secure_delete::sanitize_capabilities`] and translates
/// to the JSON-friendly DTO.
#[tauri::command]
pub async fn sanitize_capabilities_cmd(device: String) -> Result<SanitizeCapabilitiesDto, String> {
    // The helper is a process: off the main thread (O-21).
    crate::ipc_safety::off_main(move || {
        let path = PathBuf::from(&device);
        let helper = sanitize_helper();
        let caps = sanitize_capabilities(&*helper, &path)
            .map_err(|e| format!("sanitize_capabilities: {e}"))?;
        Ok(SanitizeCapabilitiesDto::from(caps))
    })
    .await
}

/// Parse a wire-name string back into [`SsdSanitizeMode`].
fn mode_from_wire(s: &str) -> Result<SsdSanitizeMode, String> {
    Ok(match s {
        "nvme-format" => SsdSanitizeMode::NvmeFormat,
        "nvme-sanitize-block" => SsdSanitizeMode::NvmeSanitizeBlock,
        "nvme-sanitize-crypto" => SsdSanitizeMode::NvmeSanitizeCrypto,
        "ata-secure-erase" => SsdSanitizeMode::AtaSecureErase,
        "opal-crypto-erase" => SsdSanitizeMode::OpalCryptoErase,
        "apfs-crypto-erase" => SsdSanitizeMode::ApfsCryptoErase,
        other => return Err(format!("unknown sanitize mode: {other:?}")),
    })
}

/// `sanitize_run(device, mode, model_typed)` — run the sanitize
/// through `whole_drive_sanitize`. The third-confirmation contract
/// is enforced HERE in the Tauri command, in addition to the UI
/// gate, so a malicious frontend (compromised webview, hostile
/// IPC caller) cannot bypass it just by skipping the UI checkboxes.
///
/// `model_typed` must equal the helper-reported model exactly. On
/// mismatch, the command returns an error WITHOUT invoking the
/// helper's destructive path.
/// The number of the physical disk a device or volume path sits on
/// (`\\.\PhysicalDrive2` → 2, `\\.\C:` → the disk holding C:), or `None`
/// if it can't be asked.
#[cfg(windows)]
#[allow(unsafe_code)]
fn disk_number(path: &str) -> Option<u32> {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows_sys::Win32::System::IO::DeviceIoControl;
    use windows_sys::Win32::System::Ioctl::{
        IOCTL_STORAGE_GET_DEVICE_NUMBER, STORAGE_DEVICE_NUMBER,
    };
    let wide: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();
    // SAFETY: a NUL-terminated path opened for no access (a query only),
    // asked one fixed-size question, and closed.
    unsafe {
        let handle = CreateFileW(
            wide.as_ptr(),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            std::ptr::null(),
            OPEN_EXISTING,
            0,
            std::ptr::null_mut(),
        );
        if handle == INVALID_HANDLE_VALUE {
            return None;
        }
        let mut number: STORAGE_DEVICE_NUMBER = std::mem::zeroed();
        let mut returned = 0u32;
        let ok = DeviceIoControl(
            handle,
            IOCTL_STORAGE_GET_DEVICE_NUMBER,
            std::ptr::null(),
            0,
            (&mut number as *mut STORAGE_DEVICE_NUMBER).cast(),
            std::mem::size_of::<STORAGE_DEVICE_NUMBER>() as u32,
            &mut returned,
            std::ptr::null_mut(),
        );
        CloseHandle(handle);
        (ok != 0).then_some(number.DeviceNumber)
    }
}

/// Refuse the disk the system runs from: nothing stopped a wipe of it
/// (Gemini's review, S-50). A device whose disk can't be asked is refused
/// too; an irreversible wipe fails closed. On Windows only for now: the
/// check is a disk number, and Linux and macOS need their own.
fn refuse_system_disk(device: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        let system = std::env::var("SystemDrive")
            .ok()
            .filter(|d| !d.is_empty())
            .unwrap_or_else(|| "C:".to_string());
        let Some(system_disk) = disk_number(&format!(r"\\.\{system}")) else {
            return Err(
                "could not tell which disk Windows runs from, so no disk is wiped".to_string(),
            );
        };
        match disk_number(device) {
            Some(n) if n == system_disk => Err(format!(
                "{device} is the disk Windows runs from; it is never wiped"
            )),
            Some(_) => Ok(()),
            None => Err(format!(
                "could not tell whether {device} is the disk Windows runs from, so it is not wiped"
            )),
        }
    }
    #[cfg(not(windows))]
    {
        let _ = device;
        Ok(())
    }
}

/// The third confirmation: the model typed must be the drive's own.
fn confirm_model(model_typed: &str, drive_model: &str) -> Result<(), String> {
    let typed = model_typed.trim();
    let model = drive_model.trim();
    // A drive that reports no model gives the user nothing to confirm:
    // typing nothing matched nothing (Gemini's review, S-50).
    if model.is_empty() || model.eq_ignore_ascii_case("unknown") {
        return Err(
            "this drive reports no model name, so its wipe cannot be confirmed".to_string(),
        );
    }
    if !typed.is_ascii() || !model.is_ascii() {
        return Err(
            "model-name confirmation requires ASCII-only inputs (defeats Unicode-confusable bypass)"
                .to_string(),
        );
    }
    if typed != model {
        return Err(format!(
            "model-name confirmation mismatch — typed {typed:?}, drive reports {model:?}"
        ));
    }
    Ok(())
}

#[tauri::command]
pub async fn sanitize_run(
    app: AppHandle,
    device: String,
    mode: String,
    model_typed: String,
) -> Result<SanitizeReportDto, String> {
    let path = PathBuf::from(&device);
    let mode = mode_from_wire(&mode)?;
    let helper = sanitize_helper();

    // Defense-in-depth third-confirmation gate. The UI also enforces
    // this; the IPC layer enforces it again because the UI is not
    // trusted. Phase 44.2 post-review (C2): both sides must be
    // ASCII before the byte-exact compare runs — defeats Unicode-
    // confusable attacks where a hostile JS payload submits a
    // model string with a Cyrillic 'а' that visually matches the
    // Latin 'a' the user thinks they typed. Real OEM model strings
    // (`SAMSUNG SSD 990 PRO`, `WD_BLACK SN850X`, etc.) are ASCII;
    // the false-refusal cost on edge-case non-ASCII model names
    // is acceptable for a destructive op.
    let caps = sanitize_capabilities(&*helper, &path)
        .map_err(|e| format!("sanitize_capabilities (pre-run): {e}"))?;
    confirm_model(&model_typed, &caps.model)?;
    refuse_system_disk(&device)?;
    if !caps.modes.contains(&mode) {
        return Err(format!(
            "device {device} does not support {} (reported modes: {:?})",
            mode.name(),
            caps.modes.iter().map(|m| m.name()).collect::<Vec<_>>()
        ));
    }

    // Forward ShredEvents to Tauri events so the SanitizeTab can
    // bind a progress bar without polling.
    let (tx, mut rx) = mpsc::channel::<ShredEvent>(32);
    let app_for_pump = app.clone();
    let pump = tokio::spawn(async move {
        while let Some(evt) = rx.recv().await {
            match evt {
                ShredEvent::SanitizeStarted { device, mode } => {
                    let _ = app_for_pump.emit(
                        "sanitize-started",
                        SanitizeReportDto {
                            device: device.display().to_string(),
                            mode: mode.name(),
                            duration_ms: 0,
                        },
                    );
                }
                ShredEvent::SanitizeProgress {
                    device,
                    mode,
                    percent,
                } => {
                    let _ = app_for_pump.emit(
                        "sanitize-progress",
                        SanitizeProgressEvent {
                            device: device.display().to_string(),
                            mode: mode.name(),
                            percent,
                        },
                    );
                }
                ShredEvent::SanitizeCompleted {
                    device,
                    mode,
                    duration,
                } => {
                    let _ = app_for_pump.emit(
                        "sanitize-completed",
                        SanitizeReportDto {
                            device: device.display().to_string(),
                            mode: mode.name(),
                            duration_ms: duration.as_millis() as u64,
                        },
                    );
                }
                ShredEvent::Failed { err } => {
                    let _ = app_for_pump.emit("sanitize-failed", err.message);
                }
                _ => {}
            }
        }
    });

    let ctrl = CopyControl::new();
    let report = whole_drive_sanitize(helper, &path, mode, ctrl, tx)
        .await
        .map_err(|e| format!("whole_drive_sanitize: {e}"))?;

    let _ = pump.await;
    Ok(SanitizeReportDto::from(report))
}

/// `sanitize_free_space_trim(device)` — run free-space TRIM. macOS
/// only in Phase 44.2; Linux + Windows return the helper's
/// "not implemented" error verbatim.
#[tauri::command]
pub async fn sanitize_free_space_trim(device: String) -> Result<SanitizeReportDto, String> {
    let path = PathBuf::from(&device);
    let helper = sanitize_helper();
    let ctrl = CopyControl::new();
    let report = free_space_trim(helper, &path, ctrl)
        .await
        .map_err(|e| format!("free_space_trim: {e}"))?;
    Ok(SanitizeReportDto {
        device: report.device.display().to_string(),
        mode: "free-space-trim",
        duration_ms: report.duration.as_millis() as u64,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// S-50 (Gemini, 2026-12-01): nothing stopped a wipe of the disk the
    /// system runs from.
    #[cfg(windows)]
    #[test]
    fn the_system_disk_is_never_wiped() {
        let system = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
        let n = disk_number(&format!(r"\\.\{system}")).expect("the system volume's disk");
        assert!(refuse_system_disk(&format!(r"\\.\PhysicalDrive{n}")).is_err());
        // A device that can't be asked is refused too: an irreversible
        // wipe fails closed.
        assert!(refuse_system_disk(r"\\.\PhysicalDrive97").is_err());
    }

    /// S-50 (Gemini, 2026-12-01): a drive that reported no model was
    /// "confirmed" by typing nothing, so the third confirmation of an
    /// irreversible wipe confirmed nothing.
    #[test]
    fn a_drive_with_no_model_cannot_be_confirmed() {
        assert!(confirm_model("", "").is_err());
        assert!(confirm_model("  ", " ").is_err());
        assert!(confirm_model("unknown", "Unknown").is_err());
        assert!(confirm_model("Disk A", "Disk A").is_ok());
        assert!(confirm_model("Disk A", "Disk B").is_err());
    }
}
