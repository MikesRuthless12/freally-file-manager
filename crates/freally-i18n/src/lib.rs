//! `freally-i18n` — a placeholder, with nothing in it yet.
//!
//! Its docs once described a Fluent loader, a `t!()` macro family and
//! `loader` / `bundle` / `macros` modules; none of them exists, here or
//! anywhere (Gemini's review, B-103). Where translation really lives:
//!
//! - the words: `locales/<code>/freally.ftl`, one file per language;
//! - the window: the web UI loads them itself;
//! - the shell's own words (the tray, the dialogs it raises): the app's
//!   `src-tauri/src/i18n.rs`, which embeds every file at build time;
//! - the check: `cargo run -p xtask -- i18n-lint`, which holds every
//!   language to the same keys.
//!
//! The crate stays so the workspace's crate list (and `xtask qa`) keeps
//! its place for a shared loader, should the shell and the CLI ever need
//! one.
