//! `freally-recovery` — Phase 39 browser-accessible recovery UI.
//!
//! A loopback HTTP server, served by `axum` and rendered with
//! `askama` templates, that shows the Phase 9 history archive through
//! a small, authenticated, read-only browser UI: the recent jobs and
//! each job's files, for when the app's own window cannot open.
//!
//! # Threat model
//!
//! - **Default bind:** `127.0.0.1`. Loopback-only — every byte the
//!   recovery surface emits is on the user's own machine and the
//!   token check is belt-and-suspenders for "another user account
//!   on the same machine".
//! - **Non-loopback bind:** opt-in via Settings → Advanced →
//!   "Recovery web UI" → "Allow non-loopback bind", with an
//!   acknowledged warning. The token then becomes the only
//!   authentication factor; the deployer is responsible for fronting
//!   the bind with TLS or a reverse-proxy if the LAN is untrusted.
//! - **Bearer token.** 20 random bytes (`getrandom`) rendered as 32-
//!   character Crockford base32. Compared in constant time. Rotation
//!   is a Settings button — clicking it generates a fresh token,
//!   persists it, and restarts the server.
//!
//! # Public surface
//!
//! ```no_run
//! use std::net::SocketAddr;
//! use std::sync::Arc;
//! use freally_recovery::{serve, generate_token};
//! use secrecy::SecretString;
//!
//! # async fn demo() -> Result<(), Box<dyn std::error::Error>> {
//! let history = Arc::new(freally_history::History::open_in_memory().await?);
//! let token: SecretString = generate_token().into();
//! let addr: SocketAddr = "127.0.0.1:0".parse()?;
//! let handle = serve(addr, history, token)?;
//! println!("listening on http://{}", handle.local_addr());
//! handle.shutdown().await;
//! # Ok(()) }
//! ```

#![forbid(unsafe_code)]

mod auth;
mod error;
mod handlers;
mod server;
mod templates;

/// The most item rows a job's detail page shows.
pub const MAX_DETAIL_ITEMS: usize = 2000;

pub use auth::generate_token;
pub use error::ServeError;
pub use server::{JoinHandle, serve};
