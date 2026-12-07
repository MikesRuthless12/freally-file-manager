//! `FastCopyHook` adapter — the bridge into [`freally_core`].
//!
//! Drop a [`PlatformFastCopyHook`] into [`freally_core::CopyOptions::fast_copy_hook`]
//! and every per-file `copy_file` (and therefore every per-file leaf
//! of `copy_tree`) routes through [`crate::fast_copy`] before the
//! engine's own async loop runs.

use std::path::PathBuf;
use std::pin::Pin;

use freally_core::{
    CopyControl, CopyError, CopyEvent, CopyOptions, CopyReport, FastCopyHook, FastCopyHookOutcome,
};
use tokio::sync::mpsc;

use crate::dispatcher::{fast_copy, fast_copy_sized};

/// `FastCopyHook` implementation backed by [`crate::fast_copy`].
///
/// Stateless and cheap to clone — wrap once in `Arc::new` at app
/// startup and reuse forever.
#[derive(Debug, Default, Clone, Copy)]
pub struct PlatformFastCopyHook;

impl FastCopyHook for PlatformFastCopyHook {
    fn try_copy<'a>(
        &'a self,
        src: PathBuf,
        dst: PathBuf,
        opts: CopyOptions,
        ctrl: CopyControl,
        events: mpsc::Sender<CopyEvent>,
    ) -> Pin<
        Box<dyn std::future::Future<Output = Result<FastCopyHookOutcome, CopyError>> + Send + 'a>,
    > {
        Box::pin(async move {
            // The dispatcher runs its own async fallback when both
            // reflink and the OS-native path decline. Whichever path
            // wins, the bytes are already moved — we always report
            // Done back to the engine so it doesn't run its own loop
            // and double-copy.
            let outcome = fast_copy(&src, &dst, opts, ctrl, events).await?;
            Ok(done(src, dst, outcome))
        })
    }

    fn try_copy_known<'a>(
        &'a self,
        src: PathBuf,
        dst: PathBuf,
        len: u64,
        opts: CopyOptions,
        ctrl: CopyControl,
        events: mpsc::Sender<CopyEvent>,
    ) -> Pin<
        Box<dyn std::future::Future<Output = Result<FastCopyHookOutcome, CopyError>> + Send + 'a>,
    > {
        Box::pin(async move {
            // The engine read the source already: not read again here.
            let outcome = fast_copy_sized(&src, &dst, len, opts, ctrl, events).await?;
            Ok(done(src, dst, outcome))
        })
    }

    /// A small file in the engine's one blocking call (17.5ak,
    /// 2026-12-07): Windows' `CopyFileExW` right here. Elsewhere the async
    /// path keeps it (a block clone is tried first on those systems).
    fn copy_small_blocking(
        &self,
        src: &std::path::Path,
        dst: &std::path::Path,
        source: &std::fs::Metadata,
    ) -> Option<std::io::Result<()>> {
        #[cfg(target_os = "windows")]
        {
            crate::native::copy_small_blocking(src, dst, source)
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = (src, dst, source);
            None
        }
    }
}

fn done(src: PathBuf, dst: PathBuf, outcome: crate::FastCopyOutcome) -> FastCopyHookOutcome {
    FastCopyHookOutcome::Done(CopyReport {
        src,
        dst,
        bytes: outcome.bytes,
        duration: outcome.duration,
        rate_bps: outcome.rate_bps,
        // `copy_file` owns the stability verdict and stamps it
        // onto whatever report the hook hands back.
        source_changed: None,
    })
}
