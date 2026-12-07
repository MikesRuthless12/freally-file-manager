//! Top-level dispatch — maps `Cli` → command module → `ExitCode`.
//!
//! Every subcommand runs inside a single tokio runtime built here. The
//! commands themselves use the shared [`crate::output::OutputWriter`]
//! to emit their human / JSON output.

use std::sync::Arc;

use crate::ExitCode;
use crate::cli::{Cli, Cmd, GlobalArgs, LogLevel};
use crate::commands;
use crate::output::{OutputMode, OutputWriter};

/// Build a single-threaded tokio runtime with the engine's default
/// IO + time features enabled.
///
/// Phase 43 — switched from `new_multi_thread().worker_threads(2)` to
/// `new_current_thread()`. The CLI is short-lived and copies a single
/// file (or one tree) per invocation; the engine's heavy work runs on
/// `spawn_blocking` threads from the dedicated blocking pool, which
/// is independent of the worker-thread count. Dropping the second
/// worker thread saves ~5–10 ms of startup per invocation — visible
/// on small-file copies where the CLI overhead dominates wall time.
/// `enable_all()` keeps `spawn_blocking`, timers, and async fs intact.
fn build_runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("tokio runtime build")
}

/// The engine's tracing level for `--log-level`.
fn tracing_level(level: LogLevel) -> tracing::Level {
    match level {
        LogLevel::Error => tracing::Level::ERROR,
        LogLevel::Warn => tracing::Level::WARN,
        LogLevel::Info => tracing::Level::INFO,
        LogLevel::Debug => tracing::Level::DEBUG,
        LogLevel::Trace => tracing::Level::TRACE,
    }
}

/// The engine's tracing on stderr, at `--log-level`: the flag was taken and
/// nothing used it (Gemini's review, B-115). Stdout stays the output's.
fn init_tracing(global: &GlobalArgs) {
    use std::io::IsTerminal;
    let _ = tracing_subscriber::fmt()
        .with_max_level(tracing_level(global.log_level))
        .with_writer(std::io::stderr)
        .with_ansi(!global.no_color && std::io::stderr().is_terminal())
        .try_init();
}

/// A global flag no part of this command reads, refused: `--profile` was
/// read by nothing, `--config` by `config` alone, and both were taken and
/// silently ignored (Gemini's review, B-115).
fn unread_flag(cli: &Cli) -> Option<&'static str> {
    if cli.global.profile.is_some() {
        return Some("--profile");
    }
    if cli.global.config.is_some() && !matches!(cli.command, Cmd::Config(_)) {
        return Some("--config");
    }
    None
}

pub(crate) fn dispatch(cli: Cli) -> ExitCode {
    let mode = OutputMode::from_global(cli.global.json, cli.global.quiet);
    let writer = Arc::new(OutputWriter::stdout(mode));
    if let Some(flag) = unread_flag(&cli) {
        let exit = ExitCode::ConfigInvalid;
        let _ = writer.emit(crate::output::JsonEventKind::Error {
            message: format!("{flag} is not read by this command"),
            code: exit.as_u8(),
        });
        return exit;
    }
    init_tracing(&cli.global);

    let rt = build_runtime();
    let _enter = rt.enter();
    rt.block_on(async move {
        match cli.command {
            // 17.5ak — at full speed while copying: Windows throttles a
            // console that isn't in front (19 % on small files, 2026-12-06).
            Cmd::Copy(args) => {
                let _full_speed = freally_platform::full_speed();
                commands::copy::run(&cli.global, args, writer.clone(), false).await
            }
            Cmd::Move(args) => {
                let _full_speed = freally_platform::full_speed();
                commands::copy::run(&cli.global, args, writer.clone(), true).await
            }
            Cmd::Sync(args) => commands::sync::run(&cli.global, args, writer.clone()).await,
            Cmd::Shred(args) => commands::shred::run(&cli.global, args, writer.clone()).await,
            Cmd::Verify(args) => commands::verify::run(&cli.global, args, writer.clone()).await,
            Cmd::History(args) => commands::history::run(&cli.global, args, writer.clone()).await,
            Cmd::Stack(args) => commands::stack::run(&cli.global, args, writer.clone()).await,
            Cmd::Remote(args) => commands::remote::run(&cli.global, args, writer.clone()).await,
            Cmd::Mount(args) => commands::mount::run(&cli.global, args, writer.clone()).await,
            Cmd::Audit(args) => commands::audit::run(&cli.global, args, writer.clone()).await,
            Cmd::Repo(args) => commands::repo::run(&cli.global, args, writer.clone()).await,
            Cmd::Key(args) => commands::key::run(&cli.global, args, writer.clone()).await,
            Cmd::Replicate(args) => {
                commands::replicate::run(&cli.global, args, writer.clone()).await
            }
            Cmd::Plan(args) => commands::plan::run(&cli.global, args, writer.clone(), false).await,
            Cmd::Apply(args) => commands::plan::run(&cli.global, args, writer.clone(), true).await,
            Cmd::Schedule(args) => commands::schedule::run(&cli.global, args, writer.clone()).await,
            Cmd::Version(_) => commands::version::run(&cli.global, writer.clone()).await,
            Cmd::Config(args) => commands::config::run(&cli.global, args, writer.clone()).await,
            Cmd::Provenance(args) => {
                commands::provenance::run(&cli.global, args, writer.clone()).await
            }
            Cmd::Serve(args) => commands::serve::run(&cli.global, args, writer.clone()).await,
            Cmd::Migrate(args) => commands::migrate::run(&cli.global, args, writer.clone()).await,
            Cmd::Export(args) => {
                commands::migrate::run_export(&cli.global, args, writer.clone()).await
            }
            Cmd::Completions(args) => commands::completions::run(args).await,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::LogLevel;

    /// B-115 (Gemini, 2026-12-01): --log-level was taken and nothing used
    /// it. Each level is the engine's tracing level.
    #[test]
    fn each_log_level_is_a_tracing_level() {
        assert_eq!(tracing_level(LogLevel::Error), tracing::Level::ERROR);
        assert_eq!(tracing_level(LogLevel::Warn), tracing::Level::WARN);
        assert_eq!(tracing_level(LogLevel::Info), tracing::Level::INFO);
        assert_eq!(tracing_level(LogLevel::Debug), tracing::Level::DEBUG);
        assert_eq!(tracing_level(LogLevel::Trace), tracing::Level::TRACE);
    }
}
