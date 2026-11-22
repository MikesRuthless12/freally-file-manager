//! Argv composition + detached spawn helpers for the shell extension.
//!
//! Each Explorer entry wraps this module: take the selected shell
//! paths, build `freally-file-manager.exe --enqueue <verb> [--destination <dst>]
//! -- <paths…>`, and start the app in a new process group so Explorer
//! does not wait on its window.
//!
//! The app is found beside this DLL, never on PATH (found 2026-11-17:
//! the entries started `freally`, a name nothing installs, so a click
//! did nothing at all). An install puts the DLL and the app in one
//! folder; a cargo build leaves the DLL in `deps\`, one level below.
//!
//! The argv composition and the lookup are pure Rust and host-tested;
//! the `CreateProcessW` call sits behind `#[cfg(windows)]`.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::consts::HOST_EXE;

/// Shell verb being invoked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verb {
    Copy,
    Move,
    /// FFM-M09 — open the hash inspector. Queues no job, so it takes
    /// the `--hash` flag rather than an `--enqueue` verb.
    Hash,
}

impl Verb {
    /// The argv flags this verb prefixes its paths with.
    pub fn argv_flags(self) -> &'static [&'static str] {
        match self {
            Verb::Copy => &["--enqueue", "copy"],
            Verb::Move => &["--enqueue", "move"],
            Verb::Hash => &["--hash"],
        }
    }
}

/// The app's arguments (not the program) for one invocation:
///
/// ```text
/// --enqueue copy|move [--destination <dst>] -- <paths…>
/// --hash -- <paths…>
/// ```
///
/// A destination (the folder a right-drag ended on) makes the copy
/// start at once; without one the app asks where. `--` ends the flags,
/// so an item named `--help.txt` stays a path.
pub fn build_args(verb: Verb, destination: Option<&OsStr>, paths: &[OsString]) -> Vec<OsString> {
    let mut argv = Vec::with_capacity(paths.len() + 5);
    argv.extend(verb.argv_flags().iter().map(OsString::from));
    if let (Some(dst), Verb::Copy | Verb::Move) = (destination, verb) {
        argv.push(OsString::from("--destination"));
        argv.push(dst.to_os_string());
    }
    argv.push(OsString::from("--"));
    argv.extend(paths.iter().cloned());
    argv
}

/// Where the app may sit, given the folder this DLL was loaded from:
/// beside it (an install), then one folder up (a cargo build's `deps\`).
pub fn host_exe_candidates(dll_dir: &Path) -> [PathBuf; 2] {
    let up = dll_dir.parent().unwrap_or(dll_dir);
    [dll_dir.join(HOST_EXE), up.join(HOST_EXE)]
}

/// Where the app last said it is (`AppPath`, written by the app at each
/// start), taken only when it names this app's own program and the file is
/// there: a value left by the old `freally-ui.exe` (roadmap 17.5s), or one
/// another program wrote, never starts anything.
#[cfg(windows)]
fn recorded_app() -> Option<PathBuf> {
    crate::registry::read_sz(
        crate::consts::COPY_HANDLER_KEY,
        crate::consts::APP_PATH_VALUE,
    )
    .map(PathBuf::from)
    .filter(|p| is_this_app(p, Path::is_file))
}

/// Whether `path` is this app's program (by its file name, any case) and is there.
pub fn is_this_app(path: &Path, exists: impl Fn(&Path) -> bool) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.eq_ignore_ascii_case(HOST_EXE))
        && exists(path)
}

/// The first candidate that exists.
pub fn pick_host(dll_dir: &Path, exists: impl Fn(&Path) -> bool) -> Option<PathBuf> {
    host_exe_candidates(dll_dir).into_iter().find(|p| exists(p))
}

/// Test door: while `Some`, [`spawn_detached`] records each launch
/// (program, then arguments) here instead of starting anything, so a
/// test can drive an entry end to end without opening the app.
#[doc(hidden)]
pub static CAPTURE: Mutex<Option<Vec<Vec<OsString>>>> = Mutex::new(None);

/// The arguments for a paste or drop the copy handler hands to Freally:
/// `--handoff copy|move --destination <folder> -- <paths…>`. The app then
/// asks (Windows Explorer or Freally) or copies, as its Settings say.
pub fn handoff_args(verb: Verb, destination: &OsStr, paths: &[OsString]) -> Vec<OsString> {
    let mut argv = Vec::with_capacity(paths.len() + 5);
    argv.push(OsString::from("--handoff"));
    argv.push(OsString::from(if verb == Verb::Move {
        "move"
    } else {
        "copy"
    }));
    argv.push(OsString::from("--destination"));
    argv.push(destination.to_os_string());
    argv.push(OsString::from("--"));
    argv.extend(paths.iter().cloned());
    argv
}

/// Start the app with `verb`'s arguments, detached and windowless.
#[cfg(windows)]
pub fn spawn_detached(
    verb: Verb,
    destination: Option<&OsStr>,
    paths: &[OsString],
) -> std::io::Result<()> {
    launch(build_args(verb, destination, paths))
}

/// Hand a paste or drop to Freally (the copy handler, inside Explorer).
#[cfg(windows)]
pub fn spawn_handoff(verb: Verb, destination: &OsStr, paths: &[OsString]) -> std::io::Result<()> {
    launch(handoff_args(verb, destination, paths))
}

#[cfg(not(windows))]
pub fn spawn_handoff(
    _verb: Verb,
    _destination: &OsStr,
    _paths: &[OsString],
) -> std::io::Result<()> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "Windows-only",
    ))
}

/// "Paste with Freally File Manager" from the Windows 11 menu: the app on
/// the folder (it reads what Explorer's Copy or Cut left on the clipboard).
#[cfg(windows)]
pub fn spawn_paste(folder: &OsStr) -> std::io::Result<()> {
    launch(vec![OsString::from("--paste"), folder.to_os_string()])
}

/// The app this DLL starts: beside it, one folder up, or where the app
/// last said it is. `None` when none of them is there.
#[cfg(windows)]
pub fn host_exe() -> Option<PathBuf> {
    let dll_dir = crate::dll::module_dir().ok()?;
    pick_host(&dll_dir, Path::exists).or_else(recorded_app)
}

/// Start the app with `args`, detached and windowless.
#[cfg(windows)]
fn launch(args: Vec<OsString>) -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};

    // CREATE_NO_WINDOW (no console flash), DETACHED_PROCESS and
    // CREATE_NEW_PROCESS_GROUP: the app outlives Explorer's call and
    // its Ctrl-C never reaches Explorer.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const DETACHED_PROCESS: u32 = 0x0000_0008;
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

    let dll_dir = crate::dll::module_dir()?;
    // Beside the DLL (an install), one folder up (a build), or where the
    // app last said it is (the copy handler's own copy of this DLL).
    let host = pick_host(&dll_dir, Path::exists).or_else(recorded_app);

    if let Ok(mut capture) = CAPTURE.lock()
        && let Some(log) = capture.as_mut()
    {
        let program = host.map_or_else(|| OsString::from(HOST_EXE), PathBuf::into_os_string);
        let mut call = vec![program];
        call.extend(args);
        log.push(call);
        return Ok(());
    }
    let host = host.ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("{HOST_EXE} was not found beside {}", dll_dir.display()),
        )
    })?;

    Command::new(host)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP)
        .spawn()?;
    Ok(())
}

/// Non-Windows stub — the shell extension is Windows-only.
#[cfg(not(windows))]
pub fn spawn_detached(
    _verb: Verb,
    _destination: Option<&OsStr>,
    _paths: &[OsString],
) -> std::io::Result<()> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "freally-shellext: spawn_detached is Windows-only",
    ))
}

#[cfg(test)]
mod tests {
    /// Roadmap 17.5s: the recorded `AppPath` starts the app only when it is
    /// this app's program; the old `freally-ui.exe` it named before the
    /// rename (or anything else written there) is passed over. Windows
    /// paths, read the way only Windows reads them (drive letters,
    /// backslashes, names in any case).
    #[cfg(windows)]
    #[test]
    fn a_recorded_path_counts_only_when_it_is_this_apps_program() {
        use super::is_this_app;
        use std::path::Path;
        let there = |_: &Path| true;
        assert!(is_this_app(
            Path::new(r"C:\Program Files\Freally File Manager\freally-file-manager.exe"),
            there
        ));
        assert!(is_this_app(
            Path::new(r"C:\x\FREALLY-FILE-MANAGER.EXE"),
            there
        ));
        assert!(!is_this_app(
            Path::new(r"C:\Program Files\Freally File Manager\freally-ui.exe"),
            there
        ));
        assert!(!is_this_app(Path::new(r"C:\Users\x\evil.exe"), there));
        assert!(
            !is_this_app(Path::new(r"C:\x\freally-file-manager.exe"), |_: &Path| {
                false
            }),
            "not there"
        );
    }

    use super::*;

    fn os(s: &str) -> OsString {
        OsString::from(s)
    }

    #[test]
    fn copy_wraps_paths_after_double_dash() {
        let paths = vec![os(r"C:\a\b.txt"), os(r"C:\c\d.txt")];
        assert_eq!(
            build_args(Verb::Copy, None, &paths),
            vec![
                os("--enqueue"),
                os("copy"),
                os("--"),
                os(r"C:\a\b.txt"),
                os(r"C:\c\d.txt")
            ]
        );
    }

    #[test]
    fn move_uses_the_move_verb() {
        assert_eq!(
            build_args(Verb::Move, None, &[os(r"C:\tmp")])[1],
            os("move")
        );
    }

    #[test]
    fn a_right_drag_names_its_destination_before_the_paths() {
        let args = build_args(Verb::Move, Some(OsStr::new(r"D:\Backup")), &[os(r"C:\a")]);
        assert_eq!(
            args,
            vec![
                os("--enqueue"),
                os("move"),
                os("--destination"),
                os(r"D:\Backup"),
                os("--"),
                os(r"C:\a"),
            ]
        );
    }

    #[test]
    fn hashing_takes_no_destination() {
        let args = build_args(Verb::Hash, Some(OsStr::new(r"D:\x")), &[os(r"C:\a\b.iso")]);
        assert_eq!(args, vec![os("--hash"), os("--"), os(r"C:\a\b.iso")]);
    }

    #[test]
    fn weird_names_stay_paths_under_double_dash() {
        let args = build_args(Verb::Copy, None, &[os("--weird.txt")]);
        let dash = args.iter().position(|x| x == &os("--")).unwrap();
        let weird = args.iter().position(|x| x == &os("--weird.txt")).unwrap();
        assert!(dash < weird);
    }

    #[test]
    fn verb_argv_flags_round_trip() {
        assert_eq!(Verb::Copy.argv_flags(), &["--enqueue", "copy"]);
        assert_eq!(Verb::Move.argv_flags(), &["--enqueue", "move"]);
        assert_eq!(Verb::Hash.argv_flags(), &["--hash"]);
    }

    // Windows paths (an Explorer DLL beside its app), read the Windows way.
    #[cfg(windows)]
    #[test]
    fn the_app_is_found_beside_the_dll_then_one_folder_up_never_on_path() {
        let installed = Path::new(r"C:\Program Files\Freally File Manager");
        let [beside, up] = host_exe_candidates(installed);
        assert_eq!(beside, installed.join("freally-file-manager.exe"));
        assert_eq!(
            up,
            Path::new(r"C:\Program Files").join("freally-file-manager.exe")
        );

        let deps = Path::new(r"C:\repo\target\release\deps");
        let only_up = |p: &Path| p == Path::new(r"C:\repo\target\release\freally-file-manager.exe");
        assert_eq!(
            pick_host(deps, only_up),
            Some(PathBuf::from(
                r"C:\repo\target\release\freally-file-manager.exe"
            ))
        );
        assert_eq!(pick_host(deps, |_| false), None, "no PATH lookup");
    }
}
