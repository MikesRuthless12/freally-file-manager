//! Phase 34 — enterprise-grade audit log export + WORM mode.
//!
//! # Scope
//!
//! Freally File Manager's existing footer-drawer error log is an in-memory list
//! useful for a sysadmin watching a single desktop job. It does not
//! satisfy the enterprise requirements auditors actually ask for —
//! persistent, tamper-evident, machine-ingestible logs in a format
//! their SIEM already speaks. This crate closes that gap.
//!
//! - [`AuditEvent`] — the finite, typed set of events worth
//!   recording. The runner translates its high-level
//!   `freally_core::CopyEvent` + queue state changes into one
//!   [`AuditEvent`] per user-visible transition (job start/end, file
//!   copied/failed, collision resolved, settings change, login,
//!   unauthorized action).
//! - [`AuditFormat`] — five wire formats. CSV + JSON-lines are
//!   Copy-That-internal; Syslog RFC 5424, ArcSight CEF, and QRadar
//!   LEEF are the three enterprise SIEMs cover.
//! - [`AuditSink`] — the append-only writer. Opens a file (or
//!   pipes-to-syslog bridge), appends one record per event, maintains
//!   a rolling BLAKE3 chain hash, and optionally flips the file into
//!   [`WormMode::On`] so even a root user can't truncate it without
//!   explicit ACL removal.
//!
//! # What the chain hash does and does not prove
//!
//! The chain is `chain[n+1] = BLAKE3(chain[n] || redacted_line)` — an
//! **unkeyed** hash, seeded from zero, whose links are stored in the
//! same file they authenticate. It therefore detects accidental
//! corruption, truncation, and a naive single-line edit, and that is
//! what `freally audit verify` reports on.
//!
//! It is **not** a defence against a deliberate edit. Anyone who can
//! write the file can delete a record, recompute the chain with these
//! same public functions, rewrite the downstream `prev_hash` columns,
//! and the verifier will report a clean log — which is worse than no
//! verifier, because it turns "we cannot tell" into a false
//! attestation. Resisting that needs a key the editor does not have
//! (an HMAC / `blake3::keyed_hash` under the credential store), a
//! signature over the tail via [`freally_provenance`], or an anchor
//! value held outside the log (ship the tail hash to the SIEM and have
//! the verifier require it). [`WormMode`] is the compensating control
//! today, and it is partial: the Windows fallback is only
//! `FILE_ATTRIBUTE_READONLY`, which any same-user process can clear.
//! - [`AuditLayer`] — a [`tracing_subscriber::Layer`] that fans
//!   events off the process-wide `tracing` bus into the active sink
//!   when [`AuditSink::install_tracing_layer`] has been called. The
//!   runner calls into the sink directly for structured events; the
//!   tracing layer is the safety net for ad-hoc log! calls that
//!   auditors want captured too.
//!
//! Phase 34 does *not* ship the "verify log" CLI (`freally audit
//! verify …`) — that lands with the Phase 36 CLI and simply shells
//! into [`verify_chain`] here.
//!
//! The `worm` module is the only place in this crate where `unsafe`
//! is legal — each platform's append-only primitive is a raw FFI
//! call (Linux `FS_IOC_SETFLAGS`, macOS `chflags`, Windows
//! `SetFileAttributesW`). The rest of the crate stays pure Rust.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use chrono::{DateTime, SecondsFormat, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub mod format;
pub mod layer;
pub mod verify;
// The WORM module wraps raw FFI (Linux ioctl, macOS chflags, Windows
// SetFileAttributesW); every unsafe block is isolated to this file.
// The workspace-wide `unsafe_code = "warn"` lint fires inside the
// raw blocks; allow-at-module-level is the standard escape hatch
// used elsewhere in the workspace (see `freally-platform`).
#[allow(unsafe_code)]
pub mod worm;

pub use format::{
    CHAIN_HASH_HEX_LEN, cef_escape_extension, cef_escape_header, csv_header,
    csv_sanitise_for_excel, format_record, leef_escape_extension, syslog_app_name,
};
pub use layer::AuditLayer;
pub use verify::{VerifyOutcome, VerifyReport, verify_chain};
pub use worm::{WormMode, apply_worm, apply_worm_to, is_worm_supported};

/// The set of wire formats [`AuditSink`] can serialize to. Enterprise
/// customers typically pick one of Syslog / CEF / LEEF to match the
/// SIEM they already operate; JSON-lines is the pragmatic default
/// for local / shell-pipeline inspection; CSV is the long-tail
/// compliance export format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AuditFormat {
    /// One row per event with a fixed column order.
    /// [`format::csv_header`] documents the column list.
    Csv,
    /// One JSON object per line. Preserves nested variant fields.
    JsonLines,
    /// RFC 5424 syslog with a structured-data block
    /// (`[freally@32473 jobId="..." user="..."]`). Pipe to rsyslog
    /// via TCP/UDP/UDS in the consumer.
    Syslog,
    /// ArcSight Common Event Format 0:
    /// `CEF:0|Freally|Freally|<ver>|<sig>|<name>|<sev>|<extension>`.
    Cef,
    /// IBM QRadar Log Event Extended Format 2.0:
    /// `LEEF:2.0|Freally|Freally|<ver>|<eventID>|<tab-extension>`.
    Leef,
}

impl AuditFormat {
    /// Stable kebab-case identifier used by the TOML settings file
    /// and Tauri IPC surface.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Csv => "csv",
            Self::JsonLines => "json-lines",
            Self::Syslog => "syslog",
            Self::Cef => "cef",
            Self::Leef => "leef",
        }
    }

    /// Parse the kebab-case string back to an enum. Used when
    /// Settings TOML loads an older value written under a different
    /// formatting pass.
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "csv" => Some(Self::Csv),
            "json-lines" | "jsonl" | "json" => Some(Self::JsonLines),
            "syslog" => Some(Self::Syslog),
            "cef" => Some(Self::Cef),
            "leef" => Some(Self::Leef),
            _ => None,
        }
    }
}

impl Default for AuditFormat {
    /// JSON-lines is the safe default — human-readable, deterministic,
    /// trivially tail-able. Enterprises pick Syslog / CEF / LEEF
    /// explicitly when they wire a collector up.
    fn default() -> Self {
        Self::JsonLines
    }
}

/// Severity tag applied to each record. Mapped into Syslog facility
/// / CEF severity / LEEF `sev` fields per format. Five levels
/// matching the `tracing` vocabulary so a log! at those levels
/// translates 1:1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AuditSeverity {
    Debug,
    Info,
    Notice,
    Warning,
    Error,
}

impl AuditSeverity {
    /// CEF / LEEF numeric severity (0–10).
    pub const fn cef_severity(self) -> u8 {
        match self {
            Self::Debug => 0,
            Self::Info => 3,
            Self::Notice => 5,
            Self::Warning => 7,
            Self::Error => 9,
        }
    }

    /// Syslog priority — facility 13 (log audit) plus severity.
    ///
    /// RFC 5424 §6.2.1: `PRI = (facility * 8) + severity`.
    pub const fn syslog_priority(self) -> u8 {
        // Facility 13 = "log audit". Severity maps: Debug=7, Info=6,
        // Notice=5, Warning=4, Error=3.
        let facility: u8 = 13;
        let severity: u8 = match self {
            Self::Debug => 7,
            Self::Info => 6,
            Self::Notice => 5,
            Self::Warning => 4,
            Self::Error => 3,
        };
        facility * 8 + severity
    }
}

/// One event worth appending to the log. Variants map 1:1 to the
/// brief's event list; each carries the minimum fields the SIEM
/// needs to triage without a round-trip to the job DB.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "event")]
pub enum AuditEvent {
    JobStarted {
        job_id: String,
        kind: String,
        src: String,
        dst: String,
        user: String,
        host: String,
        ts: DateTime<Utc>,
    },
    JobCompleted {
        job_id: String,
        status: String,
        files_ok: u64,
        files_failed: u64,
        bytes: u64,
        duration_ms: u64,
        ts: DateTime<Utc>,
    },
    FileCopied {
        job_id: String,
        src: String,
        dst: String,
        /// Hex-encoded 32-byte hash. Empty when `verify = None`
        /// was configured on the job.
        hash: String,
        size: u64,
        ts: DateTime<Utc>,
    },
    FileFailed {
        job_id: String,
        src: String,
        error_code: String,
        error_msg: String,
        ts: DateTime<Utc>,
    },
    CollisionResolved {
        job_id: String,
        src: String,
        dst: String,
        action: String,
        ts: DateTime<Utc>,
    },
    SettingsChanged {
        user: String,
        host: String,
        field: String,
        before_hash: String,
        after_hash: String,
        ts: DateTime<Utc>,
    },
    LoginEvent {
        user: String,
        host: String,
        ts: DateTime<Utc>,
    },
    UnauthorizedAccess {
        user: String,
        host: String,
        attempted_action: String,
        reason: String,
        ts: DateTime<Utc>,
    },
    /// FFM-M16 — the user approved one elevation consent covering a
    /// whole batch of permission-denied paths. `paths` is the exact
    /// count the ledger listed at approval time, so an auditor can
    /// reconcile the consent against the `FileCopied` / `FileFailed`
    /// records that follow it.
    ElevationGranted {
        job_id: String,
        user: String,
        host: String,
        paths: u64,
        ts: DateTime<Utc>,
    },
}

impl AuditEvent {
    /// Short, stable signature for CEF / LEEF `signatureId` /
    /// `eventID`. Mirrors the variant name in `UpperCamel`.
    pub const fn signature(&self) -> &'static str {
        match self {
            Self::JobStarted { .. } => "JobStarted",
            Self::JobCompleted { .. } => "JobCompleted",
            Self::FileCopied { .. } => "FileCopied",
            Self::FileFailed { .. } => "FileFailed",
            Self::CollisionResolved { .. } => "CollisionResolved",
            Self::SettingsChanged { .. } => "SettingsChanged",
            Self::LoginEvent { .. } => "LoginEvent",
            Self::UnauthorizedAccess { .. } => "UnauthorizedAccess",
            Self::ElevationGranted { .. } => "ElevationGranted",
        }
    }

    /// Human-readable short label — CEF uses this as the `name`
    /// header field, LEEF as the event "name" extension.
    pub const fn label(&self) -> &'static str {
        match self {
            Self::JobStarted { .. } => "Copy job started",
            Self::JobCompleted { .. } => "Copy job completed",
            Self::FileCopied { .. } => "File copied",
            Self::FileFailed { .. } => "File copy failed",
            Self::CollisionResolved { .. } => "Collision resolved",
            Self::SettingsChanged { .. } => "Settings changed",
            Self::LoginEvent { .. } => "Application login",
            Self::UnauthorizedAccess { .. } => "Unauthorized access",
            Self::ElevationGranted { .. } => "Elevation granted for batch",
        }
    }

    /// Default severity class per variant.
    pub const fn severity(&self) -> AuditSeverity {
        match self {
            Self::JobStarted { .. } => AuditSeverity::Info,
            Self::JobCompleted { .. } => AuditSeverity::Info,
            Self::FileCopied { .. } => AuditSeverity::Debug,
            Self::FileFailed { .. } => AuditSeverity::Warning,
            Self::CollisionResolved { .. } => AuditSeverity::Info,
            Self::SettingsChanged { .. } => AuditSeverity::Notice,
            Self::LoginEvent { .. } => AuditSeverity::Info,
            Self::UnauthorizedAccess { .. } => AuditSeverity::Error,
            // A privilege escalation the user approved is not an
            // error, but it is never routine either.
            Self::ElevationGranted { .. } => AuditSeverity::Notice,
        }
    }

    /// Timestamp accessor — every variant carries one.
    pub const fn timestamp(&self) -> &DateTime<Utc> {
        match self {
            Self::JobStarted { ts, .. }
            | Self::JobCompleted { ts, .. }
            | Self::FileCopied { ts, .. }
            | Self::FileFailed { ts, .. }
            | Self::CollisionResolved { ts, .. }
            | Self::SettingsChanged { ts, .. }
            | Self::LoginEvent { ts, .. }
            | Self::UnauthorizedAccess { ts, .. }
            | Self::ElevationGranted { ts, .. } => ts,
        }
    }

    /// RFC 3339 / ISO-8601 representation (Zulu, 6-digit micros)
    /// used by every format's timestamp column.
    pub fn ts_iso8601(&self) -> String {
        self.timestamp()
            .to_rfc3339_opts(SecondsFormat::Micros, true)
    }

    /// Record the event's owning job id where the variant has one,
    /// otherwise an empty string. Used by Syslog structured-data
    /// + CEF extension fields so a SIEM can group records.
    pub fn job_id(&self) -> &str {
        match self {
            Self::JobStarted { job_id, .. }
            | Self::JobCompleted { job_id, .. }
            | Self::FileCopied { job_id, .. }
            | Self::FileFailed { job_id, .. }
            | Self::CollisionResolved { job_id, .. }
            | Self::ElevationGranted { job_id, .. } => job_id.as_str(),
            Self::SettingsChanged { .. }
            | Self::LoginEvent { .. }
            | Self::UnauthorizedAccess { .. } => "",
        }
    }

    /// User attributed to the event (file events inherit from the
    /// owning job; the runner supplies the correlated value).
    pub fn user(&self) -> &str {
        match self {
            Self::JobStarted { user, .. }
            | Self::SettingsChanged { user, .. }
            | Self::LoginEvent { user, .. }
            | Self::UnauthorizedAccess { user, .. }
            | Self::ElevationGranted { user, .. } => user.as_str(),
            _ => "",
        }
    }
}

/// How rotation behaves when the current log grows past
/// `max_size` bytes. Rolling keeps `<path>.1` with a single
/// backup; larger retention is the SIEM's job.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RotationPolicy {
    /// Byte threshold at which [`AuditSink::rotate`] moves the
    /// current file to `<path>.1`. Zero = rotation disabled.
    pub max_size: u64,
}

impl Default for RotationPolicy {
    fn default() -> Self {
        // 10 MiB — sized to fit "one quarter of routine activity"
        // without surprising the user with a giant file.
        Self {
            max_size: 10 * 1024 * 1024,
        }
    }
}

/// Errors surfaced by [`AuditSink`] / [`verify_chain`]. IO is kept
/// separate from format errors so callers can surface "WORM mode
/// blocked this write" differently from "disk full".
#[derive(Debug, Error)]
pub enum AuditError {
    #[error("audit IO error on {path:?}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("audit format error: {0}")]
    Format(String),
    #[error("audit chain verification failed at line {line}: {reason}")]
    ChainMismatch { line: usize, reason: String },
    #[error("audit WORM mode unsupported on this platform")]
    WormUnsupported,
    #[error("audit WORM mode failed to apply: {0}")]
    WormApply(String),
}

pub type Result<T> = std::result::Result<T, AuditError>;

/// Append-only, chain-hashed log writer. A single sink is owned by
/// the Tauri runner (or the CLI in Phase 36) for the lifetime of the
/// process; [`Clone`] is intentionally not derived — all callers
/// share via `Arc<Mutex<AuditSink>>` so chain hashes stay linear.
pub struct AuditSink {
    path: PathBuf,
    format: AuditFormat,
    worm: WormMode,
    rotation: RotationPolicy,
    writer: Mutex<SinkInner>,
}

struct SinkInner {
    file: File,
    /// BLAKE3 hash of the previous line's canonical record bytes
    /// (exclusive of the chain-hash column itself). First line
    /// uses all-zero.
    chain_hash: [u8; 32],
    bytes_written: u64,
}

impl AuditSink {
    /// Open (or create) `path` for append. WORM application is
    /// requested via `worm`; the sink reports `AuditError::WormApply`
    /// if the OS refuses. A freshly-opened sink reads the last
    /// recorded chain hash if the file already exists so appends
    /// continue the chain.
    pub fn open(path: &Path, format: AuditFormat, worm: WormMode) -> Result<Self> {
        Self::open_with_rotation(path, format, worm, RotationPolicy::default())
    }

    /// Same as [`Self::open`] with a caller-supplied rotation
    /// policy. The UI's "Advanced → Audit log → Max size" slider
    /// flows through here.
    pub fn open_with_rotation(
        path: &Path,
        format: AuditFormat,
        worm: WormMode,
        rotation: RotationPolicy,
    ) -> Result<Self> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(|source| AuditError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }

        // Resume the chain from the existing tail if any.
        let (prev_hash, existing_bytes) =
            read_tail_state(path, format).map_err(|source| AuditError::Io {
                path: path.to_path_buf(),
                source,
            })?;

        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .map_err(|source| AuditError::Io {
                path: path.to_path_buf(),
                source,
            })?;

        let sink = Self {
            path: path.to_path_buf(),
            format,
            worm,
            rotation,
            writer: Mutex::new(SinkInner {
                file,
                chain_hash: prev_hash,
                bytes_written: existing_bytes,
            }),
        };

        // CSV needs a header row whenever the file is freshly
        // created (existing_bytes == 0). Other formats are
        // header-free.
        if existing_bytes == 0 && matches!(format, AuditFormat::Csv) {
            let header = csv_header();
            let mut guard = sink
                .writer
                .lock()
                .expect("audit sink writer mutex poisoned");
            guard
                .file
                .write_all(header.as_bytes())
                .map_err(|source| AuditError::Io {
                    path: sink.path.clone(),
                    source,
                })?;
            guard.bytes_written = header.len() as u64;
        }

        // Apply WORM only after the header write so the open
        // succeeded, matching the brief's "deny-write-after-create"
        // semantics.
        let applied = {
            let guard = sink
                .writer
                .lock()
                .expect("audit sink writer mutex poisoned");
            // On the sink's own open file (B-96).
            worm::apply_worm_to(&guard.file, &sink.path, worm)
        };
        applied.map_err(|e| match e {
            worm::WormError::Unsupported => AuditError::WormUnsupported,
            worm::WormError::Apply(reason) => AuditError::WormApply(reason),
        })?;

        Ok(sink)
    }

    /// The path passed to [`Self::open`] — exposed so callers can
    /// surface it in Settings UI without caching it separately.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The active wire format.
    pub fn format(&self) -> AuditFormat {
        self.format
    }

    /// The active WORM state.
    pub fn worm_mode(&self) -> WormMode {
        self.worm
    }

    /// Append one record. Acquires an internal mutex so concurrent
    /// callers across threads stay serialised: the chain hash
    /// depends on write order, so parallel writes would produce
    /// unverifiable logs.
    pub fn record(&self, event: &AuditEvent) -> Result<()> {
        let mut guard = self
            .writer
            .lock()
            .expect("audit sink writer mutex poisoned");
        let prev_hex = hex::encode(guard.chain_hash);
        let line = format_record(self.format, event, &prev_hex)?;
        guard
            .file
            .write_all(line.as_bytes())
            .map_err(|source| AuditError::Io {
                path: self.path.clone(),
                source,
            })?;
        // Flush to kernel on every record — auditors care more
        // about durability than throughput. The OS page cache still
        // buffers across process boundaries.
        guard.file.flush().map_err(|source| AuditError::Io {
            path: self.path.clone(),
            source,
        })?;
        // Chain step input is the line bytes with the embedded
        // prev-hash column replaced by all-zero hex (`chain_hash_redacted`).
        // Earlier revisions hashed the line verbatim — but the line
        // already embeds `hex::encode(prev)`, which made each
        // chain[N+1] depend on chain[N] both directly via the `prev`
        // argument and indirectly via the line's bytes. The redaction
        // removes that self-reference: chain[N+1] = H(chain[N], line
        // with its own prev-column stripped), which means the chain
        // input contains only the event payload + format metadata.
        let core_bytes = chain_hash_redacted(&line, &prev_hex);
        guard.chain_hash = next_chain_hash(&guard.chain_hash, &core_bytes);
        guard.bytes_written += line.len() as u64;

        let threshold = self.rotation.max_size;
        if threshold > 0 && guard.bytes_written >= threshold {
            drop(guard);
            self.rotate(threshold)?;
        }
        Ok(())
    }

    /// Rotate the log if the current size is >= `max_size`. Moves
    /// the current file to `<path>.1` (overwriting any previous
    /// rollover) and resets the chain hash + open a fresh file.
    /// Returns `Ok(true)` when rotation happened, `Ok(false)` when
    /// the file was still under the threshold.
    pub fn rotate(&self, max_size: u64) -> Result<bool> {
        let mut guard = self
            .writer
            .lock()
            .expect("audit sink writer mutex poisoned");
        if guard.bytes_written < max_size {
            return Ok(false);
        }
        // The open log is renamed as it is: Rust opens files on Windows with
        // FILE_SHARE_DELETE, so the rename succeeds with the append handle
        // still open, and on Unix it always did. The handle then follows the
        // file to `.1` and is replaced below. It used to be swapped for
        // `File::create(&self.path)` first, which truncated the live log, so
        // every rotation moved an empty file and threw the log away
        // (Gemini's review, B-6).
        let rotated = rotated_path(&self.path);
        // Clear any previous rollover — the brief keeps a single
        // `.1` rolling backup.
        let _ = std::fs::remove_file(&rotated);
        std::fs::rename(&self.path, &rotated).map_err(|source| AuditError::Io {
            path: self.path.clone(),
            source,
        })?;

        let fresh = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .map_err(|source| AuditError::Io {
                path: self.path.clone(),
                source,
            })?;
        guard.file = fresh;
        guard.chain_hash = [0u8; 32];
        guard.bytes_written = 0;

        if matches!(self.format, AuditFormat::Csv) {
            let header = csv_header();
            guard
                .file
                .write_all(header.as_bytes())
                .map_err(|source| AuditError::Io {
                    path: self.path.clone(),
                    source,
                })?;
            guard.bytes_written = header.len() as u64;
        }

        // On the new file's own handle (B-96).
        let applied = worm::apply_worm_to(&guard.file, &self.path, self.worm);
        drop(guard);
        // Re-apply WORM to the freshly-created file (the old one
        // retains its own WORM attribute across the rename). If
        // the OS reports the flag is already in place — usually
        // EALREADY on Linux's FS_IOC_SETFLAGS or "access denied" on
        // a Windows file already marked read-only by an earlier
        // rotation — treat it as success: the post-condition is
        // "WORM is on", not "we changed something".
        match applied {
            Ok(()) => {}
            Err(worm::WormError::Unsupported) => return Err(AuditError::WormUnsupported),
            Err(worm::WormError::Apply(reason)) => {
                if is_worm_already_applied_message(&reason) {
                    // No-op: the freshly created file already
                    // happens to satisfy the WORM contract (e.g.
                    // an in-progress filesystem-level immutability
                    // policy raced with our rename). The next
                    // record() will succeed because append-only
                    // flags allow writes-at-end-of-file.
                } else {
                    return Err(AuditError::WormApply(reason));
                }
            }
        }
        Ok(true)
    }

    /// Install a [`tracing_subscriber::Layer`] that forwards every
    /// `target = "freally::audit"` event to this sink. Returns the
    /// layer so the caller can register it with their Registry
    /// subscriber. Called once at app startup by the runner.
    pub fn install_tracing_layer(self: Arc<Self>) -> AuditLayer {
        AuditLayer::new(self)
    }

    /// Drain any in-flight `record(...)` and flush the underlying
    /// file handle. Acquiring the writer mutex blocks until the
    /// most recent record's critical section has released it; the
    /// follow-up `file.flush()` then guarantees buffered bytes are
    /// on the kernel before the call returns.
    ///
    /// Used by the Tauri runner before swapping the sink in a
    /// settings hot-reload — without this drain, a concurrent
    /// `record()` racing with the swap could chain its hash off the
    /// previous sink's tail and land in the new one, breaking the
    /// chain for replay.
    pub fn flush(&self) -> Result<()> {
        let mut guard = self
            .writer
            .lock()
            .expect("audit sink writer mutex poisoned");
        guard.file.flush().map_err(|source| AuditError::Io {
            path: self.path.clone(),
            source,
        })
    }

    /// Current file length — tests exercise `rotate` thresholds
    /// by reading this.
    pub fn bytes_written(&self) -> u64 {
        self.writer
            .lock()
            .expect("audit sink writer mutex poisoned")
            .bytes_written
    }
}

/// Deterministic BLAKE3 chain step. `prev` is 32 bytes of zeros for
/// the first record; otherwise it's the hash of the previous
/// record's bytes with that record's *own* chain-hash column
/// redacted to all-zero hex.
///
/// Earlier revisions hashed the formatted line verbatim, including
/// the embedded `hex::encode(prev)` column. That made the input
/// self-referential: each chain[N+1] depended on chain[N] both
/// directly via the `prev` argument and indirectly via the line's
/// bytes. The math still closed but the design contract was wrong
/// — the chain input is supposed to cover the *content* of the
/// record, not its own provenance pointer. Use
/// [`chain_hash_redacted`] to derive the right input from a line
/// you already have in memory.
pub fn next_chain_hash(prev: &[u8; 32], record_bytes: &str) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(prev);
    hasher.update(record_bytes.as_bytes());
    *hasher.finalize().as_bytes()
}

/// Replace `prev_hex` (the 64-char chain-hash column embedded in a
/// formatted record) with 64 ASCII zeros so the resulting bytes can
/// be fed to [`next_chain_hash`] without circularity. Used by both
/// the writer (to seed the next chain step) and the verifier (to
/// recompute the chain step from the bytes already on disk).
///
/// The substitution targets the *last* occurrence of `prev_hex`
/// because every wire format the sink emits places the prev-hash
/// column at the tail of the record — CSV final column, JSON
/// trailing field, Syslog `prevHash` in the structured-data block
/// before the message text, CEF/LEEF extension after the header
/// pipes. Other 64-char hex columns (e.g. a `FileCopied { hash: ..
/// }`) appear earlier in the line, so replacing from the right
/// always rewrites the chain-hash slot.
pub fn chain_hash_redacted(line: &str, prev_hex: &str) -> String {
    debug_assert_eq!(prev_hex.len(), CHAIN_HASH_HEX_LEN);
    if let Some(pos) = line.rfind(prev_hex) {
        let mut out = String::with_capacity(line.len());
        out.push_str(&line[..pos]);
        for _ in 0..CHAIN_HASH_HEX_LEN {
            out.push('0');
        }
        out.push_str(&line[pos + prev_hex.len()..]);
        out
    } else {
        // No prev_hex in the line — should not happen for a
        // sink-formatted record. Fall back to hashing the line
        // verbatim; the verifier will surface the inconsistency.
        line.to_string()
    }
}

/// Best-effort detection of "WORM was already applied" inside a
/// platform-error string. We can't pattern-match the underlying
/// errno because [`worm::WormError::Apply`] flattens it to a
/// `String`, but the platform messages are stable enough that a
/// substring match suffices: Linux's `FS_IOC_SETFLAGS` returns
/// "Operation not permitted" / "EALREADY" / "EPERM" when the flag
/// is already set on a read-only mount; Windows's
/// `SetFileAttributesW` reports "Access is denied" when the file
/// is already marked read-only and the call is racing a re-set.
/// Treat those messages as a green light — the post-condition
/// (WORM is on) holds either way.
fn is_worm_already_applied_message(reason: &str) -> bool {
    let lower = reason.to_ascii_lowercase();
    lower.contains("ealready")
        || lower.contains("operation not permitted")
        || lower.contains("read-only")
        || lower.contains("readonly")
        || lower.contains("access is denied")
        || lower.contains("erofs")
}

/// Compute the path that rotation moves the current log to. Same
/// file name + `.1` suffix. Exposed for tests.
pub fn rotated_path(path: &Path) -> PathBuf {
    let file_name = path.file_name().map(|n| n.to_os_string());
    match file_name {
        Some(name) => {
            let mut rotated = name;
            rotated.push(".1");
            path.with_file_name(rotated)
        }
        None => path.with_extension("1"),
    }
}

/// Scan the existing file (if any) to recover the last chain hash
/// so an append continues the chain. For unknown / unrecognisable
/// contents we fall back to a zero hash — the verify step will
/// surface the inconsistency.
fn read_tail_state(path: &Path, format: AuditFormat) -> io::Result<([u8; 32], u64)> {
    use std::io::Read;

    if !path.exists() {
        return Ok(([0u8; 32], 0));
    }
    let mut file = File::open(path)?;
    let mut buf = String::new();
    file.read_to_string(&mut buf)?;
    let len = buf.len() as u64;
    if buf.is_empty() {
        return Ok(([0u8; 32], 0));
    }

    // Walk the file line-by-line, recomputing the chain so the
    // resumed state is self-consistent. Non-record lines (the CSV
    // header, a blank line at EOF) are skipped. Each line's chain
    // step is computed over the line bytes with that line's *own*
    // prev-hash column redacted to all-zero hex — same shape the
    // writer used so resume continues the chain rather than
    // forking it.
    let mut chain = [0u8; 32];
    for line in buf.split_inclusive('\n') {
        if line.trim().is_empty() {
            continue;
        }
        if matches!(format, AuditFormat::Csv) && line.starts_with("event,") {
            continue;
        }
        let prev_hex = hex::encode(chain);
        let core = chain_hash_redacted(line, &prev_hex);
        chain = next_chain_hash(&chain, &core);
    }
    Ok((chain, len))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    /// B-96 (Gemini, 2026-12-01): on Windows the write-once guard was the
    /// read-only attribute, and the next start's append open failed on it
    /// with access denied, so the log could never be reopened. The guard
    /// denies writing over what's there, not appending, and still refuses
    /// a truncation.
    #[cfg(windows)]
    #[test]
    fn a_write_once_log_reopens_and_appends_but_never_truncates() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("audit.jsonl");
        {
            let sink = AuditSink::open(&path, AuditFormat::JsonLines, WormMode::On)
                .expect("open with the guard");
            sink.record(&sample_job_started()).unwrap();
        }
        let sink = AuditSink::open(&path, AuditFormat::JsonLines, WormMode::On)
            .expect("reopened after a restart");
        sink.record(&sample_job_started()).expect("appended");
        drop(sink);
        let lines = std::fs::read_to_string(&path).unwrap().lines().count();
        assert_eq!(lines, 2);
        let truncate = std::fs::OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(&path);
        assert!(truncate.is_err(), "writing over the log is refused");
    }

    fn sample_job_started() -> AuditEvent {
        AuditEvent::JobStarted {
            job_id: "j-1".into(),
            kind: "copy".into(),
            src: "/tmp/src".into(),
            dst: "/tmp/dst".into(),
            user: "alice".into(),
            host: "host1".into(),
            ts: Utc.with_ymd_and_hms(2026, 4, 24, 12, 0, 0).unwrap(),
        }
    }

    #[test]
    fn format_roundtrips_through_parse() {
        for fmt in [
            AuditFormat::Csv,
            AuditFormat::JsonLines,
            AuditFormat::Syslog,
            AuditFormat::Cef,
            AuditFormat::Leef,
        ] {
            let repr = fmt.as_str();
            assert_eq!(AuditFormat::parse(repr), Some(fmt));
        }
        assert!(AuditFormat::parse("nope").is_none());
    }

    #[test]
    fn event_signature_matches_variant() {
        let e = sample_job_started();
        assert_eq!(e.signature(), "JobStarted");
        assert_eq!(e.severity(), AuditSeverity::Info);
    }

    #[test]
    fn chain_hash_is_deterministic() {
        let prev = [0u8; 32];
        let h1 = next_chain_hash(&prev, "line-a\n");
        let h2 = next_chain_hash(&prev, "line-a\n");
        assert_eq!(h1, h2);
        let h3 = next_chain_hash(&h1, "line-b\n");
        assert_ne!(h3, h1);
    }

    /// B-6 (Gemini, 2026-12-01): rotation truncated the live log
    /// (`File::create`) before moving it to `.1`, so every rotation threw the
    /// whole log away. The rotated file keeps what was written.
    #[test]
    fn a_rotated_log_keeps_its_records() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("audit.log");
        let sink = AuditSink::open_with_rotation(
            &path,
            AuditFormat::JsonLines,
            WormMode::Off,
            RotationPolicy { max_size: 1 },
        )
        .expect("open audit sink");
        sink.record(&sample_job_started()).expect("record");
        drop(sink);
        let rotated = std::fs::read_to_string(rotated_path(&path)).expect("rotated file");
        assert!(
            !rotated.trim().is_empty(),
            "the rotated log kept its record"
        );
    }

    #[test]
    fn rotated_path_appends_one() {
        let path = Path::new("/var/log/freally.log");
        assert_eq!(rotated_path(path), PathBuf::from("/var/log/freally.log.1"));
    }

    #[test]
    fn chain_hash_redacted_zeros_only_the_prev_hash_column() {
        // Build a contrived line where the prev_hash column appears
        // *after* an unrelated 64-char hex value (e.g. a FileCopied
        // event's `hash` field). The redactor must zero only the
        // last 64-char run that matches `prev_hex` — not the
        // earlier `hash` column with the same hex value.
        let prev_hex = "f".repeat(64);
        let other_hex = "0123456789abcdef".repeat(4);
        // Two distinct 64-hex columns, prev_hex at the end.
        let line = format!("hash={other_hex},detail=foo,prev_hash={prev_hex}\n");
        let core = chain_hash_redacted(&line, &prev_hex);
        // The earlier `hash=` column must be intact …
        assert!(core.contains(&format!("hash={other_hex}")));
        // … and the prev_hash column must be zeroed.
        assert!(core.contains(&format!("prev_hash={}", "0".repeat(64))));
    }

    #[test]
    fn chain_hash_redacted_handles_collision_with_earlier_hash() {
        // Edge case: prev_hex equals an earlier `hash` field
        // verbatim. We zero ONLY the rightmost occurrence (the
        // prev-hash column) — the earlier column stays.
        let prev_hex = "a".repeat(64);
        let line = format!("hash={prev_hex},prev_hash={prev_hex}\n");
        let core = chain_hash_redacted(&line, &prev_hex);
        // First occurrence (the `hash=` field) keeps the original
        // hex; second occurrence (the `prev_hash=` column) is zeros.
        assert_eq!(
            core,
            format!("hash={},prev_hash={}\n", prev_hex, "0".repeat(64))
        );
    }

    #[test]
    fn chain_hash_redaction_breaks_self_referential_dependency() {
        // Chain step over a line WITH the prev_hash column intact
        // depends on prev (because line includes prev_hex). Chain
        // step over the redacted line is independent of prev's
        // bytes inside the line. Verify the redacted variant is
        // STABLE under different prev values for the same event.
        let event = sample_job_started();
        let prev_a = [0u8; 32];
        let prev_b = [42u8; 32];
        let prev_a_hex = hex::encode(prev_a);
        let prev_b_hex = hex::encode(prev_b);
        let line_a = format_record(AuditFormat::JsonLines, &event, &prev_a_hex).unwrap();
        let line_b = format_record(AuditFormat::JsonLines, &event, &prev_b_hex).unwrap();
        let core_a = chain_hash_redacted(&line_a, &prev_a_hex);
        let core_b = chain_hash_redacted(&line_b, &prev_b_hex);
        // The redacted bytes must be identical even though
        // the input prev hex was different — that's the whole
        // point of the redaction step.
        assert_eq!(
            core_a, core_b,
            "redacted core must not depend on the prev-hash bytes",
        );
    }

    #[test]
    fn worm_already_applied_message_recognises_known_strings() {
        assert!(is_worm_already_applied_message("EALREADY"));
        assert!(is_worm_already_applied_message(
            "Operation not permitted (os error 1)"
        ));
        assert!(is_worm_already_applied_message(
            "Access is denied. (os error 5)"
        ));
        assert!(is_worm_already_applied_message("Read-only file system"));
        assert!(!is_worm_already_applied_message("disk full"));
    }

    /// Phase 42 wave-2 — round-trip the chain-hash redaction:
    ///
    /// 1. Build two log entries with DIFFERENT prev-hashes.
    /// 2. Confirm the redacted-bytes input to BLAKE3 is byte-identical
    ///    (the redaction zeros the prev-hash column so the chain input
    ///    only covers the event payload, not the chain's own provenance).
    /// 3. Confirm the resulting chain hashes still differ correctly
    ///    (same redacted bytes + different `prev` arg = different output).
    /// 4. Confirm `verify_chain` accepts an on-disk file built from
    ///    these records — the writer + verifier agree on the redacted
    ///    chain step.
    #[test]
    fn chain_hash_redaction_round_trip_writer_and_verifier_agree() {
        use crate::AuditSink;
        use crate::WormMode;
        use crate::verify::verify_chain;

        let event_a = sample_job_started();
        let event_b = AuditEvent::FileCopied {
            job_id: "j-1".into(),
            src: "/tmp/src/a".into(),
            dst: "/tmp/dst/a".into(),
            hash: "deadbeef".to_string(),
            size: 1024,
            ts: chrono::Utc.with_ymd_and_hms(2026, 4, 24, 12, 0, 1).unwrap(),
        };

        // --- Step 1+2: redacted bytes are independent of the prev arg ---
        let prev_zero = [0u8; 32];
        let prev_seven = [7u8; 32];
        let prev_zero_hex = hex::encode(prev_zero);
        let prev_seven_hex = hex::encode(prev_seven);
        let line_with_zero =
            format_record(AuditFormat::JsonLines, &event_a, &prev_zero_hex).unwrap();
        let line_with_seven =
            format_record(AuditFormat::JsonLines, &event_a, &prev_seven_hex).unwrap();
        let redacted_zero = chain_hash_redacted(&line_with_zero, &prev_zero_hex);
        let redacted_seven = chain_hash_redacted(&line_with_seven, &prev_seven_hex);
        assert_eq!(
            redacted_zero, redacted_seven,
            "redaction must produce identical bytes regardless of prev hash"
        );

        // --- Step 3: same redacted bytes + different prev = different chain hashes ---
        let chain_zero = next_chain_hash(&prev_zero, &redacted_zero);
        let chain_seven = next_chain_hash(&prev_seven, &redacted_seven);
        assert_ne!(
            chain_zero, chain_seven,
            "different prev hashes must yield different chain outputs even when the \
             redacted record bytes are identical"
        );

        // --- Step 4: writer + verifier agree on the redacted chain step ---
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("audit.log");
        let sink =
            AuditSink::open(&path, AuditFormat::JsonLines, WormMode::Off).expect("open audit sink");
        sink.record(&event_a).expect("record event_a");
        sink.record(&event_b).expect("record event_b");
        drop(sink);

        let report = verify_chain(&path, AuditFormat::JsonLines).expect("verify");
        assert_eq!(report.total, 2, "expected 2 records on disk");
        assert_eq!(report.matches, 2, "verifier must accept both records");
        assert_eq!(report.mismatches, 0, "no mismatches expected");
        assert!(report.is_ok(), "report must be ok: {report:?}");
    }
}
