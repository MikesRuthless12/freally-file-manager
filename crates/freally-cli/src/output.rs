//! JSON-Lines event emission + the human progress fallback.
//!
//! Every line on `stdout` (in `--json` mode) is exactly one JSON
//! object terminated by `\n`. Schema is intentionally minimal so
//! downstream automation can consume it with `jq` /
//! `serde_json::Deserializer::from_reader`.

use std::io::{self, Write};
use std::sync::Mutex;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Whether the CLI emits machine-readable JSON-Lines or human text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputMode {
    /// Default. Friendly progress prints to `stdout`.
    Human,
    /// `--json`. One JSON object per line.
    Json,
    /// `--quiet`. No `stdout` output at all.
    Quiet,
}

impl OutputMode {
    pub fn from_global(json: bool, quiet: bool) -> Self {
        if quiet {
            Self::Quiet
        } else if json {
            Self::Json
        } else {
            Self::Human
        }
    }
}

/// Tagged event emitted on `stdout` when `--json` is set.
///
/// The `kind` discriminator is the canonical string (`job.started`,
/// `job.progress`, `job.completed`, `job.failed`, `plan.action`,
/// `version`, `config.value`, `verify.ok`, `verify.failed`,
/// `info`, `error`). Renaming the variants is allowed; the wire-string
/// derived via `#[serde(rename_all)]` is the contract.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum JsonEventKind {
    JobStarted {
        job_id: String,
        src: String,
        dst: String,
        /// `"copy"`, `"move"`, `"verify"`, ... — the engine action
        /// the job is performing. Renamed from `kind` to avoid
        /// colliding with the outer `tag = "kind"` discriminator.
        operation: String,
    },
    JobProgress {
        job_id: String,
        bytes_done: u64,
        bytes_total: u64,
        rate_bps: u64,
    },
    JobCompleted {
        job_id: String,
        bytes: u64,
        files: u64,
        duration_ms: u64,
    },
    JobFailed {
        job_id: String,
        reason: String,
    },
    PlanAction {
        action: String,
        src: Option<String>,
        dst: Option<String>,
        bytes: Option<u64>,
        note: Option<String>,
    },
    PlanSummary {
        actions: u64,
        bytes: u64,
        already_done: u64,
    },
    Version {
        version: String,
        crate_name: String,
        rustc_known_at_compile: bool,
    },
    ConfigValue {
        key: String,
        value: serde_json::Value,
    },
    VerifyOk {
        path: String,
        algo: String,
        digest: String,
    },
    VerifyFailed {
        path: String,
        algo: String,
        expected: Option<String>,
        actual: String,
    },
    /// Phase 43 post-review — typed failure event for `freally
    /// provenance verify`. Pre-fix the verify command emitted its
    /// failure summary as `Info` (free-text body), so JSON consumers
    /// had to parse the message to learn that the manifest didn't
    /// pass. With the typed kind, CI/CD pipelines can branch on
    /// `kind == "provenance_verify_failed"` directly.
    ProvenanceVerifyFailed {
        manifest: String,
        ok_count: u64,
        tampered_count: u64,
        missing_count: u64,
        merkle_root_ok: bool,
        /// `Some(true)`: signature present + valid.
        /// `Some(false)`: signature present + invalid.
        /// `None`: no signature attached to the manifest.
        signature_ok: Option<bool>,
        /// Same tri-state for RFC 3161 timestamps.
        timestamp_ok: Option<bool>,
        /// Up to 32 tampered paths (clamped so the JSON line stays
        /// pipe-friendly on huge trees; the count above is the
        /// authoritative total).
        tampered_paths: Vec<String>,
        /// Up to 32 missing paths (same clamp as `tampered_paths`).
        /// Phase 43 re-review (H-2) — pre-fix only `tampered_paths`
        /// was surfaced, so JSON consumers couldn't tell which
        /// files went missing without re-running verify.
        missing_paths: Vec<String>,
    },
    Info {
        message: String,
    },
    Error {
        message: String,
        code: u8,
    },
}

/// Wrapper that adds the timestamp + optional job identifier.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonEvent {
    pub ts: DateTime<Utc>,
    #[serde(flatten)]
    pub event: JsonEventKind,
}

impl JsonEvent {
    pub fn now(event: JsonEventKind) -> Self {
        Self {
            ts: Utc::now(),
            event,
        }
    }
}

/// Thread-safe writer guard so concurrent tasks don't interleave bytes
/// inside a single JSON object. The runtime hands every command its
/// own [`OutputWriter`] handle from [`OutputWriter::stdout`].
pub struct OutputWriter {
    mode: OutputMode,
    out: Mutex<Box<dyn Write + Send>>,
}

impl OutputWriter {
    pub fn stdout(mode: OutputMode) -> Self {
        Self {
            mode,
            out: Mutex::new(Box::new(io::stdout())),
        }
    }

    /// Test-only constructor for capturing output into a buffer.
    pub fn into_writer(mode: OutputMode, w: Box<dyn Write + Send>) -> Self {
        Self {
            mode,
            out: Mutex::new(w),
        }
    }

    pub fn mode(&self) -> OutputMode {
        self.mode
    }

    /// Emit one JSON-Lines record. A no-op outside `Json` mode.
    pub fn emit(&self, event: JsonEventKind) -> io::Result<()> {
        if self.mode != OutputMode::Json {
            return Ok(());
        }
        let wrapped = JsonEvent::now(event);
        let mut line = serde_json::to_vec(&wrapped)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        line.push(b'\n');
        let mut guard = self.out.lock().expect("output mutex poisoned");
        guard.write_all(&line)?;
        guard.flush()
    }

    /// Report a fatal error on whichever channel the caller is watching.
    ///
    /// [`Self::emit`] is a no-op outside JSON mode, so an error reported
    /// only that way leaves a terminal user staring at a blank screen
    /// with nothing but an exit code. This writes the JSON record *and*
    /// a human line, so neither audience is left guessing.
    pub fn error(&self, message: &str, code: u8) {
        let _ = self.emit(JsonEventKind::Error {
            message: message.to_string(),
            code,
        });
        let _ = self.human(&format!("error: {message}"));
    }

    /// A line for whoever is watching: printed in Human mode, an `Info`
    /// record in JSON mode, nothing in Quiet. A command that only printed
    /// was silent under `--json`, and one that only emitted was silent for
    /// a person (Gemini's review, B-101).
    pub fn say(&self, line: &str) {
        let _ = self.emit(JsonEventKind::Info {
            message: line.to_string(),
        });
        let _ = self.human(line);
    }

    /// Print human-readable progress. A no-op in JSON or Quiet mode.
    pub fn human(&self, line: &str) -> io::Result<()> {
        if self.mode != OutputMode::Human {
            return Ok(());
        }
        let mut guard = self.out.lock().expect("output mutex poisoned");
        writeln!(guard, "{line}")?;
        guard.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B-101 (Gemini, 2026-12-01): a command that only printed was silent
    /// under `--json`, and one that only emitted was silent for a person
    /// (`provenance verify` said nothing at all in the terminal). `say`
    /// tells whichever is watching.
    #[test]
    fn say_reaches_a_person_and_a_script_alike() {
        #[derive(Clone)]
        struct Shared(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);
        impl std::io::Write for Shared {
            fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
                self.0.lock().unwrap().extend_from_slice(b);
                Ok(b.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        for (mode, expect) in [
            (OutputMode::Human, "the line\n"),
            (OutputMode::Json, "\"message\":\"the line\""),
        ] {
            let buf = Shared(Default::default());
            let writer = OutputWriter::into_writer(mode, Box::new(buf.clone()));
            writer.say("the line");
            let text = String::from_utf8(buf.0.lock().unwrap().clone()).unwrap();
            assert!(text.contains(expect), "{mode:?}: {text}");
        }
        let buf = Shared(Default::default());
        OutputWriter::into_writer(OutputMode::Quiet, Box::new(buf.clone())).say("the line");
        assert!(buf.0.lock().unwrap().is_empty(), "quiet stays quiet");
    }

    #[test]
    fn json_mode_round_trips_version_event() {
        let event = JsonEventKind::Version {
            version: "1.0.0".into(),
            crate_name: "freally-cli".into(),
            rustc_known_at_compile: true,
        };
        let buf = std::sync::Arc::new(std::sync::Mutex::new(Vec::<u8>::new()));
        struct ArcWriter(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);
        impl Write for ArcWriter {
            fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
                self.0.lock().unwrap().extend_from_slice(b);
                Ok(b.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let writer = OutputWriter::into_writer(
            OutputMode::Json,
            Box::new(ArcWriter(std::sync::Arc::clone(&buf))),
        );
        writer.emit(event).unwrap();
        let bytes = buf.lock().unwrap().clone();
        let text = String::from_utf8(bytes).unwrap();
        assert!(text.ends_with('\n'));
        let parsed: JsonEvent = serde_json::from_str(text.trim()).unwrap();
        match parsed.event {
            JsonEventKind::Version {
                version,
                crate_name,
                ..
            } => {
                assert_eq!(version, "1.0.0");
                assert_eq!(crate_name, "freally-cli");
            }
            _ => panic!("unexpected variant"),
        }
    }

    #[test]
    fn human_mode_writes_plain_text() {
        let buf = std::sync::Arc::new(std::sync::Mutex::new(Vec::<u8>::new()));
        struct ArcWriter(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);
        impl Write for ArcWriter {
            fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
                self.0.lock().unwrap().extend_from_slice(b);
                Ok(b.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let writer = OutputWriter::into_writer(
            OutputMode::Human,
            Box::new(ArcWriter(std::sync::Arc::clone(&buf))),
        );
        writer.human("copy: foo -> bar (1.2 GiB)").unwrap();
        let text = String::from_utf8(buf.lock().unwrap().clone()).unwrap();
        assert_eq!(text, "copy: foo -> bar (1.2 GiB)\n");
    }
}
