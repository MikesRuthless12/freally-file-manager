//! The settings a start honours before anything else runs (the RC wiring
//! check, 2026-11-18: Log level, History retention and the history's
//! Database path were saved and read by nothing). Each decision is a pure
//! function here, so a test holds it; `lib.rs::run` applies them.

use std::path::{Path, PathBuf};

use freally_settings::LogLevel;

/// The tracing filter: `FREALLY_LOG` when set (a developer's override),
/// else the level chosen in Settings → Advanced.
pub(crate) fn log_filter(env: Option<String>, level: LogLevel) -> String {
    if let Some(over) = env.filter(|v| !v.trim().is_empty()) {
        return over;
    }
    match level {
        LogLevel::Off => "off",
        LogLevel::Trace => "trace",
        LogLevel::Debug => "debug",
        LogLevel::Info => "info",
        LogLevel::Warn => "warn",
        LogLevel::Error => "error",
    }
    .to_string()
}

/// Where the history database lives: the path chosen in Settings →
/// Advanced, else the portable root's, else `None` (the OS data folder).
pub(crate) fn history_location(
    portable_root: Option<&Path>,
    database_path: Option<&Path>,
) -> Option<PathBuf> {
    match database_path.filter(|p| !p.as_os_str().is_empty()) {
        Some(chosen) => Some(chosen.to_path_buf()),
        None => portable_root.map(|r| r.join("history.db")),
    }
}

/// How many days of history a start keeps (`None`: keep it all).
pub(crate) fn retention_days(days: u32) -> Option<u32> {
    (days > 0).then_some(days)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_log_level_chosen_in_settings_is_the_filter_unless_freally_log_says_otherwise() {
        assert_eq!(log_filter(None, LogLevel::Debug), "debug");
        assert_eq!(log_filter(None, LogLevel::Warn), "warn");
        assert_eq!(log_filter(None, LogLevel::Off), "off");
        assert_eq!(
            log_filter(Some("freally_core=trace".into()), LogLevel::Warn),
            "freally_core=trace"
        );
        assert_eq!(
            log_filter(Some("  ".into()), LogLevel::Error),
            "error",
            "a blank override is no override"
        );
    }

    #[test]
    fn the_chosen_database_path_wins_then_the_portable_root() {
        let chosen = PathBuf::from(r"D:\data\freally.db");
        let root = PathBuf::from(r"E:\FreallyData");
        assert_eq!(
            history_location(Some(&root), Some(&chosen)),
            Some(chosen.clone())
        );
        assert_eq!(history_location(None, Some(&chosen)), Some(chosen));
        assert_eq!(
            history_location(Some(&root), None),
            Some(root.join("history.db"))
        );
        assert_eq!(history_location(None, None), None);
        assert_eq!(
            history_location(None, Some(Path::new(""))),
            None,
            "an empty path is no path"
        );
    }

    #[test]
    fn retention_purges_past_its_days_and_zero_keeps_everything() {
        assert_eq!(retention_days(30), Some(30));
        assert_eq!(retention_days(1), Some(1));
        assert_eq!(retention_days(0), None);
    }
}
