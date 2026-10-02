//! "Report this" (owner, 2026-10-01): a failure of the app's own, or a
//! crash, offered to the person as a report on Freally File Manager's
//! report page, `https://freallyproducts.com/freally-file-manager/report/`.
//!
//! `freally-report` (Freally MIDI Master's shared crate, tag `shared-v7`)
//! makes the report — the facts, signed, as the report page's address — and
//! keeps a panic for the next launch. This module decides **when** File
//! Manager offers one. It ports MIDI Master's `plugin/src/report.rs` (itself
//! Freally Flipcopy's, adapted to errors that are plain strings) onto a file
//! copier, and it replaces the old opt-in reporter (`bugreport.rs`, which
//! opened a GitHub issue, Gmail or the mail client).
//!
//! - ⛔ **Only for a failure of the app, never for the person's world.** A
//!   disk that is full, a file that is gone, a permission the OS refused, a
//!   copy the person cancelled, a path the safety layer refused: every one is
//!   an ordinary error with no Report button. A fault is made only by
//!   [`fault`], where the app's own data failed (its settings file, its
//!   history database), or by [`copy_fault`], for the copy errors that are
//!   the copier failing at its one job ([`copy_fault_type`]: a verify
//!   mismatch, a sparse layout that came out different, an I/O failure with
//!   no named cause). [`REPORTABLE`] is the one list of what those are,
//!   `the_reportable_faults_are_the_apps_failures` pins it by name, and
//!   `every_reportable_fault_is_made_somewhere` holds each to a call site.
//! - ⛔ **The page holds an id, never the facts.** [`fault`] and
//!   [`copy_fault`] are `#[track_caller]`: where the fault was made
//!   (`file:line:col`, always this crate's Rust) is kept here, in a bounded
//!   ledger of recent faults ([`MAX_FAULTS`]). A copy error reaches the page
//!   with its id already on it (`ErrorPromptDto::report`,
//!   `JobFailedDto::report`); for a command's `Err(String)` the page asks for
//!   the id of the words it is showing (`report_find`). Either way it opens
//!   the id (`report_open`), and this signs what the ledger holds. A page
//!   cannot forge where the app failed.
//! - ⛔ **Paths stay out.** An error in a file copier names the person's
//!   files. A fault's type is a stable key with no path in it; a copy fault's
//!   message has its own source and destination written `<source>` and
//!   `<destination>`; and every message has the home folder written `~`
//!   ([`without_home`], Flipcopy's). The report page shows all of it,
//!   read-only, before the person decides to send.
//! - ⛔ **A build without a key offers nothing** ([`Key::from_build`]): every
//!   development and CI build has none, so no fault is recorded, no Report
//!   button appears and no crash is kept. Only `xtask release` (and the
//!   release workflow, from its secret) builds with `FREALLY_REPORT_KEY`.
//! - ⛔ **Nothing before the agreement.** The report commands answer nothing
//!   until the EULA is accepted (`eula::accepted`); the main window, where
//!   every error and the crash notice are shown, is not even built before.
//! - ⛔ **Nothing is sent, and there is no network code here.** Reporting
//!   asks the operating system to open the report page in the person's
//!   browser ([`open_page`], which refuses every other address); the page
//!   shows the facts read-only and only the person presses Send.
//!
//! ⚠ **No panic is caught here, and that is this workspace's, not an
//! omission.** Flipcopy builds `panic = "unwind"` and turns a worker panic it
//! catches into a fault. This workspace builds release `panic = "abort"`
//! (root `Cargo.toml`, Phase 17g), and a keyed build is always a release
//! build — so in every build that can report, a panic is a crash: the hook
//! [`keep_crashes`] installs keeps it, and the next window offers it
//! (`report_pending`).

use std::collections::VecDeque;
use std::io;
use std::panic::Location;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use freally_core::{CopyError, CopyErrorKind};
use freally_report::{Facts, Key, Kind, crash};
use freally_settings::Settings;
use serde::Serialize;
use tauri::State;

use crate::state::AppState;

/// The product's slug on the report page and in the backend.
pub const SLUG: &str = "file-manager";

/// The most faults kept for `report_open`; the oldest goes first.
pub const MAX_FAULTS: usize = 16;

/// What a report says a fault was — the `type` on the report page. Stable
/// keys with no path in them: a file copier's errors name the person's files,
/// and the type is what the backend groups reports by.
pub mod faults {
    /// A copy whose verify pass found the destination's hash differs from
    /// the source's (`CopyErrorKind::VerifyFailed`): the copy the app made is
    /// not the file it was given.
    pub const VERIFY_FAILED: &str = "copy.verifyFailed";
    /// A sparse copy whose destination's extent layout came out different
    /// from the source's (`CopyErrorKind::SparsenessMismatch`). A destination
    /// that cannot hold sparse files is not this — the engine says so up
    /// front (`sparseness-not-supported`) and fills them.
    pub const SPARSENESS_MISMATCH: &str = "copy.sparsenessMismatch";
    /// A copy that failed with no named cause (`CopyErrorKind::IoOther`):
    /// the catch-all every unanticipated failure lands in, including the
    /// runner's own "a job with no destination".
    pub const COPY_FAILED: &str = "copy.failed";
    /// The app's own settings file it could not write — a save, a reset, a
    /// profile loaded as the live settings.
    pub const SETTINGS_NOT_SAVED: &str = "settings.notSaved";
    /// The app's own history database failed a query.
    pub const HISTORY_FAILED: &str = "history.failed";
}

/// ⛔ **The faults that are the app's failures** — the only errors that offer
/// a Report button. `the_reportable_faults_are_the_apps_failures` pins this
/// list by name, and `every_reportable_fault_is_made_somewhere` holds each
/// one to a real call site.
pub const REPORTABLE: [&str; 5] = [
    faults::VERIFY_FAILED,
    faults::SPARSENESS_MISMATCH,
    faults::COPY_FAILED,
    faults::SETTINGS_NOT_SAVED,
    faults::HISTORY_FAILED,
];

/// Whether `error_type` is one of the app's failures.
pub fn reportable(error_type: &str) -> bool {
    REPORTABLE.contains(&error_type)
}

/// ⛔ **Which copy errors are the copier's own failure** — the fault type, or
/// `None` for an error that is the person's world or choice.
///
/// No wildcard arm, on purpose: a new `CopyErrorKind` does not compile until
/// someone decides here which side of the line it is on.
pub fn copy_fault_type(kind: CopyErrorKind) -> Option<&'static str> {
    match kind {
        CopyErrorKind::VerifyFailed => Some(faults::VERIFY_FAILED),
        CopyErrorKind::SparsenessMismatch => Some(faults::SPARSENESS_MISMATCH),
        CopyErrorKind::IoOther => Some(faults::COPY_FAILED),
        // a file that is gone, a permission the OS refused, a full disk, a
        // copy cancelled (or interrupted under it), a path the safety layer
        // refused, a source someone was still writing — said plainly on
        // screen, and none of them a bug
        CopyErrorKind::NotFound
        | CopyErrorKind::PermissionDenied
        | CopyErrorKind::DiskFull
        | CopyErrorKind::Interrupted
        | CopyErrorKind::PathEscape
        | CopyErrorKind::SourceChanged => None,
    }
}

/// The key this build was made with — `FREALLY_REPORT_KEY` at compile time,
/// which only the release paths set — read once.
pub fn build_key() -> Option<Key> {
    static KEY: OnceLock<Option<Key>> = OnceLock::new();
    KEY.get_or_init(|| Key::from_build(option_env!("FREALLY_REPORT_KEY")))
        .clone()
}

/// `debug` or `release`: what a report says this build is.
pub const BUILD: &str = if cfg!(debug_assertions) {
    "debug"
} else {
    "release"
};

/// What a report says File Manager was running as: a portable install
/// (FFM-M21) or an installed one.
fn host() -> &'static str {
    if freally_settings::portable::is_portable() {
        "portable"
    } else {
        "desktop"
    }
}

/// The facts every report from this build shares.
fn facts() -> Facts {
    Facts::new(SLUG, env!("CARGO_PKG_VERSION"), BUILD, host())
}

/// Where a crash is kept for the next launch (`crash-pending.json`): the
/// folder the old reporter kept its crash files in. ⛔ Portable-aware
/// (FFM-M21): a portable install keeps it beside the binary, so nothing of a
/// crash outlives the stick on the host.
fn crash_dir() -> Option<PathBuf> {
    if let Some(root) = freally_settings::portable::portable_root() {
        return Some(root.join("crash-reports"));
    }
    directories::ProjectDirs::from("com", "Freally", "freally-file-manager")
        .map(|dirs| dirs.data_dir().join("crash-reports"))
}

/// ⛔ **Keep every panic for the next launch** — in a build that can report
/// one, with a folder to keep it in. `freally_report::crash::install` chains
/// whatever hook is already set, so the panic's normal output is unchanged.
///
/// ⚠ **Call it after `freally_settings::portable::init`.** The folder is
/// resolved here, once, and portable mode is settled by the first thing that
/// asks: called earlier, a portable install would keep its crash on the host
/// and also be pinned to non-portable paths for the whole run.
pub fn keep_crashes() {
    keep_crashes_with(build_key().as_ref(), crash_dir().as_deref());
}

/// [`keep_crashes`] with this key and folder — the seam the tests drive.
fn keep_crashes_with(key: Option<&Key>, dir: Option<&Path>) {
    if key.is_none() {
        return;
    }
    if let Some(dir) = dir {
        crash::install(dir, facts());
    }
}

/// A crash kept from an earlier run (`report_pending`), for the banner that
/// offers to report it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PendingCrash {
    pub message: String,
    /// Where it panicked, `file:line:col`, with no local path in it.
    pub location: String,
    /// Unix seconds.
    pub time: u64,
}

/// A fault the page was shown, kept so `report_open` can sign it.
#[derive(Debug, Clone, PartialEq)]
pub struct Fault {
    pub id: u32,
    /// The words the page was given — what `report_find` matches.
    pub shown: String,
    pub facts: Facts,
}

/// How a report page is opened: the OS's browser, or a test's recorder.
pub type Opener = Arc<dyn Fn(&str) -> io::Result<()> + Send + Sync>;

/// The faults this process made, and the key that signs them.
///
/// ⚠ **One ledger for the process ([`global`]).** A fault is made deep in
/// the runner or a command, none of which hold anything of the window's, and
/// nothing in a fault belongs to one window: ids are unique across the
/// process.
pub struct Reports {
    key: Option<Key>,
    /// Where a crash is kept (`crash-pending.json`).
    crash_dir: Option<PathBuf>,
    faults: Mutex<VecDeque<Fault>>,
    next: AtomicU32,
    open: Opener,
}

/// ⛔ Never the key: a `Debug` must not print the secret.
impl std::fmt::Debug for Reports {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Reports")
            .field("offered", &self.offered())
            .finish_non_exhaustive()
    }
}

/// The process's ledger: this build's key and this machine's crash folder.
///
/// ⚠ **Under `cfg(test)` it holds a test key and opens nothing**, so a unit
/// test can see a real call site record its fault, and no test ever starts a
/// browser or writes into the person's crash folder. (The integration tests
/// link the library built without `cfg(test)`, and without a key: there it
/// records nothing.)
pub fn global() -> &'static Reports {
    static GLOBAL: OnceLock<Reports> = OnceLock::new();
    GLOBAL.get_or_init(|| {
        #[cfg(not(test))]
        {
            Reports::new(build_key(), crash_dir())
        }
        #[cfg(test)]
        {
            Reports::opening_with(Some(tests::key()), None, Arc::new(|_: &str| Ok(())))
        }
    })
}

/// ⛔ **Make `message` a reportable fault of type `error_type`, here** — the
/// door a command's error becomes the app's failure through.
/// `#[track_caller]`: the report names the line that called this, so call it
/// inside the `map_err` closure, never pass it as a function (a function
/// passed to `map_err` would be called from `core`). The message comes back
/// unchanged, for the `Err` it goes on to be.
///
/// ⚠ **Call it where the final words are made.** The page finds a fault by
/// the exact text it was shown, so a fault whose message a caller then
/// rewords is a fault no page can find.
#[track_caller]
pub fn fault(error_type: &'static str, message: impl Into<String>) -> String {
    fault_at(error_type, message, Location::caller())
}

/// [`fault`], made at `at` — for a `#[track_caller]` helper that only builds
/// errors for its callers (`AppState::persist_settings`), so the report
/// names the caller's line rather than the helper's. ⚠ A closure inside
/// such a helper is not `#[track_caller]` itself: the helper takes
/// `Location::caller()` on entry and hands it here.
pub fn fault_at(
    error_type: &'static str,
    message: impl Into<String>,
    at: &'static Location<'static>,
) -> String {
    let message = message.into();
    global().record(Kind::Error, error_type, &message, &message, at);
    message
}

/// ⛔ **A copy error, made a fault if it is the copier's own failure**
/// ([`copy_fault_type`]) — its report id, for the DTO that carries it to the
/// page; `None` for every other copy error, and in a build without a key.
/// `#[track_caller]`: the report names the runner's line that heard it (the
/// engine's errors carry no place of their own).
#[track_caller]
pub fn copy_fault(err: &CopyError) -> Option<u32> {
    copy_fault_in(global(), err, Location::caller())
}

/// [`copy_fault`] into `reports` — the seam the tests drive.
fn copy_fault_in(reports: &Reports, err: &CopyError, at: &Location<'_>) -> Option<u32> {
    let error_type = copy_fault_type(err.kind)?;
    reports.record(Kind::Error, error_type, &err.message, &copy_message(err), at)
}

/// What a report says a copy error was: the engine's words with the error's
/// own source and destination written `<source>` and `<destination>` — the
/// person's file names stay on their machine.
fn copy_message(err: &CopyError) -> String {
    let mut named = [
        (err.src.as_path(), "<source>"),
        (err.dst.as_path(), "<destination>"),
    ];
    // the longer first: one path can sit inside the other
    named.sort_by_key(|(path, _)| std::cmp::Reverse(path.as_os_str().len()));
    named
        .into_iter()
        .fold(err.message.clone(), |text, (path, name)| {
            let path = path.to_string_lossy();
            replace_ignoring_case(&text, path.trim_end_matches(['\\', '/']), name)
        })
}

impl Reports {
    pub fn new(key: Option<Key>, crash_dir: Option<PathBuf>) -> Self {
        Self::opening_with(key, crash_dir, Arc::new(open_page))
    }

    /// No key and nowhere to keep a crash: nothing is ever offered.
    pub fn off() -> Self {
        Self::new(None, None)
    }

    /// As [`Reports::new`], opening report pages with `open` (a test's recorder).
    pub fn opening_with(key: Option<Key>, crash_dir: Option<PathBuf>, open: Opener) -> Self {
        Self {
            key,
            crash_dir,
            faults: Mutex::default(),
            next: AtomicU32::new(1),
            open,
        }
    }

    /// Whether this build can make a report at all.
    pub fn offered(&self) -> bool {
        self.key.is_some()
    }

    fn faults(&self) -> MutexGuard<'_, VecDeque<Fault>> {
        self.faults.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keep a fault the page was shown as `shown`, reported as `message`,
    /// made at `at`; its id. None in a build that cannot report, and for a
    /// type that is not one of the app's failures. The oldest goes past
    /// [`MAX_FAULTS`].
    pub fn record(
        &self,
        kind: Kind,
        error_type: &str,
        shown: &str,
        message: &str,
        at: &Location<'_>,
    ) -> Option<u32> {
        debug_assert!(reportable(error_type), "{error_type} is not in REPORTABLE");
        if !self.offered() || !reportable(error_type) {
            return None;
        }
        let location = freally_report::clean_location(at.file(), at.line(), at.column());
        let facts = facts().failure(kind, error_type, &without_home(message), &location);
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        let mut faults = self.faults();
        while faults.len() >= MAX_FAULTS {
            faults.pop_front();
        }
        faults.push_back(Fault {
            id,
            shown: shown.to_owned(),
            facts,
        });
        Some(id)
    }

    /// `report_find`: the newest fault the page was shown as `shown` — none
    /// for an ordinary error, or in a build that cannot report.
    pub fn find(&self, shown: &str) -> Option<u32> {
        if !self.offered() || shown.is_empty() {
            return None;
        }
        self.faults()
            .iter()
            .rev()
            .find(|fault| fault.shown == shown)
            .map(|fault| fault.id)
    }

    /// The fault kept under `id`.
    pub fn fault(&self, id: u32) -> Option<Fault> {
        self.faults().iter().find(|fault| fault.id == id).cloned()
    }

    /// `report_open`: the fault kept under `id`, signed, opened on the report
    /// page in `lang` (empty: the page follows the browser's language).
    pub fn open(&self, id: u32, lang: &str) -> Result<(), String> {
        let key = self.key.as_ref().ok_or_else(unavailable)?;
        let fault = self.fault(id).ok_or_else(unavailable)?;
        (self.open)(&freally_report::url(&fault.facts, key, lang)).map_err(|_| unavailable())
    }

    /// The crash kept from an earlier run, if this build keeps crashes.
    fn kept(&self) -> Option<Facts> {
        if !self.offered() {
            return None;
        }
        crash::pending(self.crash_dir.as_deref()?)
    }

    /// `report_pending`: the crash kept from an earlier run — none in a build
    /// that cannot report it.
    pub fn pending(&self) -> Option<PendingCrash> {
        let kept = self.kept()?;
        Some(PendingCrash {
            message: without_home(&kept.message),
            location: kept.location,
            time: kept.time,
        })
    }

    /// `report_crash`: report the kept crash (`send`) — then, or instead,
    /// forget it. A report the OS would not open is kept, to try again.
    pub fn kept_crash(&self, send: bool, lang: &str) -> Result<(), String> {
        if send {
            let key = self.key.as_ref().ok_or_else(unavailable)?;
            let mut kept = self.kept().ok_or_else(unavailable)?;
            kept.message = without_home(&kept.message);
            (self.open)(&freally_report::url(&kept, key, lang)).map_err(|_| unavailable())?;
        }
        if let Some(dir) = &self.crash_dir {
            crash::clear(dir);
        }
        Ok(())
    }
}

/// The report's own refusal: a Fluent key the page puts into words. ⚠ Never
/// a fault: a Report button that could not open is not itself a thing to
/// report.
fn unavailable() -> String {
    "report-unavailable".to_owned()
}

/// Asks the operating system to open a report page in the person's browser.
///
/// ⛔ `freally_report::open`'s own rule, narrowed to this product's page —
/// and on Windows the same opener, `rundll32`, at its **absolute** System32
/// path. A bare `rundll32.exe` is looked up in the application's own folder
/// before System32, and a portable install (FFM-M21) lives on a stick, a
/// share or a synced folder, where anyone can drop one beside the app — the
/// reasoning `elevate::absolute_powershell` and the old reporter's opener
/// gave. Elsewhere this is `freally_report::open` itself.
pub fn open_page(url: &str) -> io::Result<()> {
    if !is_report_page(url) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "not Freally File Manager's report page",
        ));
    }
    #[cfg(windows)]
    {
        let root = std::env::var("SystemRoot")
            .ok()
            .filter(|root| !root.is_empty())
            .unwrap_or_else(|| r"C:\Windows".to_owned());
        // ⚠ Not `cmd /c start`: the `&` in the fragment would split the line.
        std::process::Command::new(format!(r"{root}\System32\rundll32.exe"))
            .arg("url.dll,FileProtocolHandler")
            .arg(url)
            .spawn()
            .map(drop)
    }
    #[cfg(not(windows))]
    {
        freally_report::open(url)
    }
}

/// Whether `url` is this product's report page, with nothing in it that an
/// opener could read as a second argument.
fn is_report_page(url: &str) -> bool {
    url.starts_with(&format!("{}/freally-{SLUG}/report/", freally_report::SITE))
        && !url
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || c == '"')
}

/// `text` with the home folder written `~`: a path in an error, or a panic's
/// message, can name the person, and a report carries no local path
/// (`freally_report::clean_location` does the same for a location).
pub fn without_home(text: &str) -> String {
    ["USERPROFILE", "HOME"]
        .into_iter()
        .filter_map(std::env::var_os)
        .fold(text.to_owned(), |text, home| {
            replace_ignoring_case(
                &text,
                home.to_string_lossy().trim_end_matches(['\\', '/']),
                "~",
            )
        })
}

/// `text` with every `from` (ASCII case ignored, as Windows paths are) made `to`.
fn replace_ignoring_case(text: &str, from: &str, to: &str) -> String {
    if from.is_empty() {
        return text.to_owned();
    }
    // ⚠ ASCII lowering keeps every byte where it was, so an index into one is
    // an index into the other, on the same character boundary
    let (lower, from) = (text.to_ascii_lowercase(), from.to_ascii_lowercase());
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(found) = lower[at..].find(&from) {
        out.push_str(&text[at..at + found]);
        out.push_str(to);
        at += found + from.len();
    }
    out.push_str(&text[at..]);
    out
}

// ---------------------------------------------------------------------
// The commands. Each is its `*_for` twin over the process's ledger and
// the live settings; the twins are what the tests drive.
// ---------------------------------------------------------------------

/// `report_find(message)` — the id of the fault kept for the words the page
/// is showing (a command's rejected `Err` text), or `null`: an ordinary
/// error, a build that cannot report, or an agreement not yet accepted.
#[tauri::command]
pub fn report_find(message: String, state: State<'_, AppState>) -> Option<u32> {
    find_for(global(), &state.settings_snapshot(), &message)
}

/// `report_open(report)` — open the report page for the fault kept under
/// `report`, in the person's chosen language.
#[tauri::command]
pub fn report_open(report: u32, state: State<'_, AppState>) -> Result<(), String> {
    open_for(global(), &state.settings_snapshot(), report)
}

/// `report_pending()` — the crash kept from an earlier run, if this build
/// can report one.
#[tauri::command]
pub fn report_pending(state: State<'_, AppState>) -> Option<PendingCrash> {
    pending_for(global(), &state.settings_snapshot())
}

/// `report_crash(send)` — report the kept crash (`send`), or dismiss it; it
/// is forgotten either way.
#[tauri::command]
pub fn report_crash(send: bool, state: State<'_, AppState>) -> Result<(), String> {
    crash_for(global(), &state.settings_snapshot(), send)
}

fn find_for(reports: &Reports, settings: &Settings, message: &str) -> Option<u32> {
    if !crate::eula::accepted(settings) {
        return None;
    }
    reports.find(message)
}

fn open_for(reports: &Reports, settings: &Settings, id: u32) -> Result<(), String> {
    if !crate::eula::accepted(settings) {
        return Err(unavailable());
    }
    reports.open(id, &settings.general.language)
}

fn pending_for(reports: &Reports, settings: &Settings) -> Option<PendingCrash> {
    if !crate::eula::accepted(settings) {
        return None;
    }
    reports.pending()
}

fn crash_for(reports: &Reports, settings: &Settings, send: bool) -> Result<(), String> {
    if !crate::eula::accepted(settings) {
        return Err(unavailable());
    }
    reports.kept_crash(send, &settings.general.language)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A key for tests (never a product's).
    pub(crate) fn key() -> Key {
        Key::from_hex("k1", &"11".repeat(32)).unwrap()
    }

    /// Every report page asked for, in order.
    type Opened = Arc<Mutex<Vec<String>>>;

    /// Reports with a key, keeping crashes in `dir`, opening into a list.
    fn recording(dir: Option<&Path>) -> (Reports, Opened) {
        let opened = Opened::default();
        let into = opened.clone();
        let reports = Reports::opening_with(
            Some(key()),
            dir.map(Path::to_path_buf),
            Arc::new(move |url: &str| {
                into.lock().unwrap().push(url.to_owned());
                Ok(())
            }),
        );
        (reports, opened)
    }

    #[track_caller]
    fn record(reports: &Reports, error_type: &str, shown: &str) -> Option<u32> {
        reports.record(Kind::Error, error_type, shown, shown, Location::caller())
    }

    /// The facts a report page was opened with: its `p`, decoded.
    fn facts_in(url: &str) -> serde_json::Value {
        const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
        let p = url
            .split_once("#p=")
            .and_then(|(_, rest)| rest.split_once("&s="))
            .map(|(p, _)| p)
            .unwrap_or_else(|| panic!("no payload in {url}"));
        let (mut bits, mut count, mut bytes) = (0u32, 0, Vec::new());
        for c in p.bytes() {
            bits = (bits << 6) | ALPHABET.iter().position(|&a| a == c).unwrap() as u32;
            count += 6;
            if count >= 8 {
                count -= 8;
                bytes.push(((bits >> count) & 0xff) as u8);
            }
        }
        serde_json::from_slice(&bytes).unwrap()
    }

    /// Settings whose agreement is (or is not) accepted.
    fn settings(accepted: bool) -> Settings {
        let mut settings = Settings::default();
        if accepted {
            settings.eula.accepted_version = Some(crate::eula::EULA_VERSION.to_owned());
        }
        settings
    }

    /// A copy error of `kind`, from `src` to `dst`, saying `message`.
    fn copy_error(kind: CopyErrorKind, src: &str, dst: &str, message: &str) -> CopyError {
        CopyError {
            kind,
            src: PathBuf::from(src),
            dst: PathBuf::from(dst),
            raw_os_error: None,
            message: message.to_owned(),
        }
    }

    /// The home folder, as the OS spells it.
    fn home() -> String {
        std::env::var("USERPROFILE")
            .or_else(|_| std::env::var("HOME"))
            .unwrap()
    }

    /// Where this file's own lines are reported from.
    const HERE: &str = "apps/freally-ui/src-tauri/src/report.rs";

    /// ⛔ Owner, 2026-10-01: a report is offered for the app's own failures,
    /// never for an ordinary error — pinned by name, so a type cannot join
    /// (or leave) the list without this test changing with it.
    #[test]
    fn the_reportable_faults_are_the_apps_failures() {
        assert_eq!(
            REPORTABLE,
            [
                "copy.verifyFailed",
                "copy.sparsenessMismatch",
                "copy.failed",
                "settings.notSaved",
                "history.failed",
            ]
        );
        assert!(!reportable("report-unavailable"));
        assert!(!reportable(""));
    }

    /// ⛔ The copier failing at its job is a fault; the person's world — a
    /// file gone, a permission refused, a full disk, a cancel, a refused
    /// path, a source still being written — never is.
    #[test]
    fn copy_errors_split_into_the_copiers_failures_and_the_persons_world() {
        for (kind, fault) in [
            (CopyErrorKind::VerifyFailed, Some("copy.verifyFailed")),
            (
                CopyErrorKind::SparsenessMismatch,
                Some("copy.sparsenessMismatch"),
            ),
            (CopyErrorKind::IoOther, Some("copy.failed")),
            (CopyErrorKind::NotFound, None),
            (CopyErrorKind::PermissionDenied, None),
            (CopyErrorKind::DiskFull, None),
            (CopyErrorKind::Interrupted, None),
            (CopyErrorKind::PathEscape, None),
            (CopyErrorKind::SourceChanged, None),
        ] {
            assert_eq!(copy_fault_type(kind), fault, "{kind:?}");
        }
    }

    /// ⛔ **No dead entries.** Each type in [`REPORTABLE`] is made by at
    /// least one real call site, so the list says what the app actually
    /// reports, and a type whose last call site was deleted cannot linger.
    #[test]
    fn every_reportable_fault_is_made_somewhere() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut source = String::new();
        let mut stack = vec![dir];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().is_some_and(|ext| ext == "rs")
                    && path.file_name().is_some_and(|name| name != "report.rs")
                {
                    source.push_str(&std::fs::read_to_string(&path).unwrap());
                }
            }
        }
        // what a call site that makes each type looks like
        let made_by = [
            (faults::VERIFY_FAILED, "report::copy_fault("),
            (faults::SPARSENESS_MISMATCH, "report::copy_fault("),
            (faults::COPY_FAILED, "report::copy_fault("),
            (faults::SETTINGS_NOT_SAVED, "faults::SETTINGS_NOT_SAVED"),
            (faults::HISTORY_FAILED, "faults::HISTORY_FAILED"),
        ];
        assert_eq!(
            made_by.map(|(error_type, _)| error_type),
            REPORTABLE,
            "every reportable type, in order"
        );
        for (error_type, call) in made_by {
            assert!(source.contains(call), "nothing makes a {error_type} fault");
        }
    }

    #[test]
    fn a_fault_gets_an_id_only_where_a_key_exists() {
        let (keyed, _) = recording(None);
        let id = record(&keyed, faults::HISTORY_FAILED, "database is locked").expect("an id");
        let fault = keyed.fault(id).unwrap();
        assert_eq!(fault.facts.kind, Kind::Error);
        assert_eq!(fault.facts.error_type, "history.failed");
        assert_eq!(fault.facts.product, "file-manager");
        assert!(
            fault.facts.location.starts_with(&format!("{HERE}:")),
            "where it was made: {}",
            fault.facts.location
        );
        assert_eq!(keyed.find("database is locked"), Some(id));
        assert_eq!(keyed.find("an ordinary error nobody recorded"), None);
        assert_eq!(keyed.find(""), None);

        let off = Reports::off();
        assert_eq!(record(&off, faults::HISTORY_FAILED, "database is locked"), None);
        assert_eq!(
            off.find("database is locked"),
            None,
            "a build without a key offers nothing"
        );
    }

    #[test]
    fn the_newest_fault_with_the_words_is_the_one_found() {
        let (reports, _) = recording(None);
        let first = record(&reports, faults::HISTORY_FAILED, "same words").unwrap();
        let second = record(&reports, faults::SETTINGS_NOT_SAVED, "same words").unwrap();
        assert_ne!(first, second);
        assert_eq!(reports.find("same words"), Some(second));
    }

    #[test]
    fn the_ledger_keeps_the_newest_sixteen() {
        let (reports, _) = recording(None);
        let ids: Vec<u32> = (0..MAX_FAULTS + 4)
            .map(|n| record(&reports, faults::HISTORY_FAILED, &format!("fault {n}")).unwrap())
            .collect();
        assert_eq!(reports.faults().len(), MAX_FAULTS);
        assert!(ids[..4].iter().all(|id| reports.fault(*id).is_none()));
        assert!(ids[4..].iter().all(|id| reports.fault(*id).is_some()));
        assert_eq!(reports.find("fault 0"), None, "dropped with its fault");
    }

    /// The report says what the error said, with no home folder in it —
    /// while the page goes on matching the words it was actually shown.
    #[test]
    fn a_fault_carries_its_words_with_no_home_folder() {
        let shown = format!(
            "could not write {}{}AppData{}settings.toml: denied",
            home().to_uppercase(),
            std::path::MAIN_SEPARATOR,
            std::path::MAIN_SEPARATOR
        );
        let (reports, _) = recording(None);
        let id = record(&reports, faults::SETTINGS_NOT_SAVED, &shown).unwrap();
        let fault = reports.fault(id).unwrap();
        assert_eq!(fault.shown, shown);
        assert_eq!(
            fault.facts.message.to_lowercase(),
            format!(
                "could not write ~{0}appdata{0}settings.toml: denied",
                std::path::MAIN_SEPARATOR
            )
        );
        assert_eq!(replace_ignoring_case("aXbxc", "x", "~"), "a~b~c");
        assert_eq!(replace_ignoring_case("é/X/é", "x", "~"), "é/~/é");
    }

    /// ⛔ A copy fault reports the copier's words with **none of the
    /// person's paths** — its own source and destination are named by role,
    /// the home folder is `~` — and its type is a stable key; an ordinary
    /// copy error is never made a fault.
    #[test]
    fn a_copy_fault_names_no_path_of_the_persons() {
        let sep = std::path::MAIN_SEPARATOR;
        let src = format!("{sep}clients{sep}Acme Holdings{sep}contract.pdf");
        let dst = format!("{}{sep}Backup{sep}contract.pdf", home());
        let err = copy_error(
            CopyErrorKind::VerifyFailed,
            &src,
            &dst,
            &format!(
                "verify mismatch (blake3) copying {} to {}: src=ab dst=cd",
                src.to_uppercase(),
                dst
            ),
        );
        let (reports, _) = recording(None);
        let line = line!() + 1;
        let id = copy_fault_in(&reports, &err, Location::caller()).expect("a fault");
        let fault = reports.fault(id).unwrap();
        assert_eq!(fault.facts.error_type, "copy.verifyFailed");
        assert_eq!(
            fault.facts.message,
            "verify mismatch (blake3) copying <source> to <destination>: src=ab dst=cd"
        );
        assert!(!fault.facts.message.contains("Acme"));
        assert_eq!(fault.shown, err.message, "found by the words shown");
        assert!(
            fault
                .facts
                .location
                .starts_with(&format!("{HERE}:{line}:")),
            "{}",
            fault.facts.location
        );

        // one path inside the other: the longer is named first
        let nested = copy_error(
            CopyErrorKind::IoOther,
            &format!("{sep}data"),
            &format!("{sep}data{sep}out"),
            &format!("cannot copy {sep}data into {sep}data{sep}out{sep}x"),
        );
        let id = copy_fault_in(&reports, &nested, Location::caller()).unwrap();
        assert_eq!(
            reports.fault(id).unwrap().facts.message,
            format!("cannot copy <source> into <destination>{sep}x")
        );

        for kind in [
            CopyErrorKind::DiskFull,
            CopyErrorKind::NotFound,
            CopyErrorKind::PermissionDenied,
            CopyErrorKind::Interrupted,
        ] {
            let err = copy_error(kind, &src, &dst, "no");
            assert_eq!(copy_fault_in(&reports, &err, Location::caller()), None, "{kind:?}");
        }
        assert_eq!(
            copy_fault_in(&Reports::off(), &err, Location::caller()),
            None,
            "a build without a key offers nothing"
        );
    }

    /// ⛔ Through the doors the call sites use: a fault made inside a
    /// `map_err` closure names the closure's own line, and a copy fault the
    /// line that asked.
    #[test]
    fn the_doors_name_the_line_that_called_them() {
        let words = format!("history test {}", freally_report::crash_id());
        let mut line = 0;
        let failed: Result<(), String> = Err(words.clone()).map_err(|e: String| {
            line = line!() + 1;
            fault(faults::HISTORY_FAILED, e)
        });
        assert_eq!(failed, Err(words.clone()), "the words come back unchanged");
        let id = global().find(&words).expect("a fault");
        let made = global().fault(id).unwrap();
        assert!(
            made.facts.location.starts_with(&format!("{HERE}:{line}:")),
            "{}",
            made.facts.location
        );

        let err = copy_error(CopyErrorKind::IoOther, "a", "b", "the device is not ready");
        let line = line!() + 1;
        let id = copy_fault(&err).expect("a fault");
        assert!(
            global()
                .fault(id)
                .unwrap()
                .facts
                .location
                .starts_with(&format!("{HERE}:{line}:"))
        );
    }

    #[test]
    fn a_fault_opens_signed_in_the_persons_language() {
        let (reports, opened) = recording(None);
        let id = record(&reports, faults::HISTORY_FAILED, "database disk image is malformed")
            .unwrap();
        reports.open(id, "pt-BR").unwrap();
        let url = opened.lock().unwrap().pop().unwrap();
        assert!(url.starts_with("https://freallyproducts.com/freally-file-manager/report/#p="));
        assert!(url.ends_with("&l=pt-BR"), "{url}");
        assert!(is_report_page(&url), "the page the opener accepts");
        let facts = facts_in(&url);
        assert_eq!(
            (facts["type"].as_str(), facts["kid"].as_str()),
            (Some("history.failed"), Some("k1"))
        );
        assert_eq!(facts["message"], "database disk image is malformed");

        assert_eq!(reports.open(999, "en"), Err(unavailable()), "no such fault");
        assert_eq!(Reports::off().open(id, "en"), Err(unavailable()), "no key");
        let refusing = Reports::opening_with(
            Some(key()),
            None,
            Arc::new(|_: &str| Err(io::Error::other("no browser"))),
        );
        let id = record(&refusing, faults::HISTORY_FAILED, "x").unwrap();
        assert_eq!(
            refusing.open(id, "en"),
            Err(unavailable()),
            "the OS would not open it"
        );
    }

    /// ⛔ The opener opens this product's report page and nothing else —
    /// never another address, never something an opener could split.
    #[test]
    fn only_this_products_report_page_is_opened() {
        for url in [
            "https://example.com/",
            "https://freallyproducts.com.evil.example/freally-file-manager/report/#p=x",
            "https://freallyproducts.com/freally-flipcopy/report/#p=x",
            "https://freallyproducts.com/",
            "file:///C:/Windows/System32/calc.exe",
            "https://freallyproducts.com/freally-file-manager/report/#p=x y",
            "https://freallyproducts.com/freally-file-manager/report/#p=x\"",
            "https://freallyproducts.com/freally-file-manager/report/#p=x\n",
        ] {
            assert!(!is_report_page(url), "{url:?}");
            // ⚠ Only refusals are opened here: a page this accepts would
            // start a browser.
            assert!(open_page(url).is_err(), "{url:?}");
        }
        assert!(is_report_page(
            "https://freallyproducts.com/freally-file-manager/report/#p=abc&s=def&l=en"
        ));
    }

    /// The crash kept from an earlier run: offered, then reported or
    /// dismissed — and forgotten either way; in a build without a key, never
    /// offered.
    #[test]
    fn a_kept_crash_is_offered_then_reported_or_dismissed() {
        let dir = tempfile::tempdir().unwrap();
        let kept = facts().failure(
            Kind::Panic,
            "panic in thread 'tokio-runtime-worker'",
            "the len is 3 but the index is 7",
            "crates/freally-core/src/engine.rs:212:17",
        );
        let (reports, opened) = recording(Some(dir.path()));
        assert_eq!(reports.pending(), None, "nothing kept");
        assert_eq!(reports.kept_crash(true, "en"), Err(unavailable()));

        crash::write(dir.path(), &kept).unwrap();
        let off = Reports::new(None, Some(dir.path().to_path_buf()));
        assert_eq!(off.pending(), None, "a build without a key offers nothing");
        assert_eq!(
            reports.pending(),
            Some(PendingCrash {
                message: kept.message.clone(),
                location: kept.location.clone(),
                time: kept.time,
            })
        );
        reports.kept_crash(false, "en").unwrap();
        assert_eq!(reports.pending(), None, "dismissed");
        assert!(opened.lock().unwrap().is_empty(), "and not opened");

        crash::write(dir.path(), &kept).unwrap();
        reports.kept_crash(true, "de").unwrap();
        let url = opened.lock().unwrap().pop().unwrap();
        let facts = facts_in(&url);
        assert_eq!(
            facts["crash_id"],
            kept.crash_id.as_str(),
            "the crash as it was kept"
        );
        assert_eq!(facts["kind"], "panic");
        assert_eq!(facts["product"], "file-manager");
        assert!(url.ends_with("&l=de"));
        assert_eq!(reports.pending(), None, "reported, then forgotten");

        // a report the OS would not open is kept, to try again
        crash::write(dir.path(), &kept).unwrap();
        let refusing = Reports::opening_with(
            Some(key()),
            Some(dir.path().to_path_buf()),
            Arc::new(|_: &str| Err(io::Error::other("no browser"))),
        );
        assert_eq!(refusing.kept_crash(true, "en"), Err(unavailable()));
        assert!(refusing.pending().is_some(), "still kept");
    }

    /// ⛔ Nothing before the agreement: no fault is found, none opened, no
    /// crash offered or reported until the EULA is accepted — and then each
    /// answers, the page opening in the person's chosen language.
    #[test]
    fn nothing_is_offered_before_the_agreement() {
        let dir = tempfile::tempdir().unwrap();
        let (reports, opened) = recording(Some(dir.path()));
        let id = record(&reports, faults::SETTINGS_NOT_SAVED, "settings write failed").unwrap();
        crash::write(dir.path(), &facts()).unwrap();

        let before = settings(false);
        assert_eq!(find_for(&reports, &before, "settings write failed"), None);
        assert_eq!(open_for(&reports, &before, id), Err(unavailable()));
        assert_eq!(pending_for(&reports, &before), None);
        assert_eq!(crash_for(&reports, &before, true), Err(unavailable()));
        assert_eq!(crash_for(&reports, &before, false), Err(unavailable()));
        assert!(opened.lock().unwrap().is_empty());
        assert!(reports.pending().is_some(), "the crash is still kept");

        let mut after = settings(true);
        after.general.language = "ja".to_owned();
        assert_eq!(find_for(&reports, &after, "settings write failed"), Some(id));
        open_for(&reports, &after, id).unwrap();
        assert!(opened.lock().unwrap().pop().unwrap().ends_with("&l=ja"));
        assert!(pending_for(&reports, &after).is_some());
        crash_for(&reports, &after, false).unwrap();
        assert_eq!(pending_for(&reports, &after), None);
    }

    /// ⚠ **The panic hook is the process's.** The two tests that panic on
    /// purpose hold this, so one's panic is never kept as the other's.
    fn panicking() -> MutexGuard<'static, ()> {
        static LOCK: Mutex<()> = Mutex::new(());
        LOCK.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Panic on a thread named `name`, with `panics`, and wait for it.
    fn panic_on(name: &str, panics: impl FnOnce() + Send + 'static) {
        let result = std::thread::Builder::new()
            .name(name.to_owned())
            .spawn(panics)
            .unwrap()
            .join();
        assert!(result.is_err(), "the thread panicked");
    }

    /// ⛔ A build without a key keeps no crash: no hook is installed, and a
    /// panic leaves nothing for the next launch.
    #[test]
    fn a_build_without_a_key_keeps_no_crash() {
        let _hook = panicking();
        let dir = tempfile::tempdir().unwrap();
        keep_crashes_with(None, Some(dir.path()));
        panic_on("report-keyless", || panic!("a panic in a build without a key"));
        assert!(crash::pending(dir.path()).is_none());
    }

    /// A keyed build keeps a panic for the next launch, as File Manager's,
    /// at the panic's own line — offered by the next window, then forgotten.
    ///
    /// ⚠ This installs the process's panic hook (chained, so panics still
    /// print); every later panic in this test binary is kept in a temp dir.
    #[test]
    fn a_keyed_build_keeps_a_panic_for_the_next_launch() {
        let _hook = panicking();
        let dir = std::env::temp_dir().join(format!("ffm-report-{}", freally_report::crash_id()));
        keep_crashes_with(Some(&key()), Some(dir.as_path()));
        // ⚠ the closure is written in the call, so its type is `FnOnce()`
        let line = line!() + 1;
        panic_on("report-keyed", || panic!("the len is 3 but the index is 7"));

        let kept = crash::pending(&dir).expect("the panic was kept");
        assert_eq!(kept.product, "file-manager");
        assert_eq!(kept.kind, Kind::Panic);
        assert_eq!(kept.error_type, "panic in thread 'report-keyed'");
        assert!(
            kept.location.starts_with(&format!("{HERE}:{line}:")),
            "{}",
            kept.location
        );
        let reports =
            Reports::opening_with(Some(key()), Some(dir.clone()), Arc::new(|_: &str| Ok(())));
        assert_eq!(
            reports.pending().map(|crash| crash.message),
            Some("the len is 3 but the index is 7".to_owned())
        );
        reports.kept_crash(false, "en").unwrap();
        assert!(crash::pending(&dir).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// ⛔ **Never the key**, however the ledger is printed.
    #[test]
    fn a_debug_print_never_shows_the_key() {
        let (reports, _) = recording(None);
        let printed = format!("{reports:?}");
        assert!(!printed.contains(&"11".repeat(32)), "{printed}");
        assert!(printed.contains("offered: true"), "{printed}");
    }
}
