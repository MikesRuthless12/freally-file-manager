//! Phase 32b — `FreallyCloudSink` adapter.
//!
//! Implements [`freally_core::CloudSink`] on top of an
//! [`crate::OperatorTarget`] so `CopyOptions::cloud_sink` can be
//! populated without `freally-core` pulling in OpenDAL.
//!
//! The contract is synchronous / blocking ([`freally_core::CloudSink::put_blocking`]).
//! The adapter owns a dedicated single-thread tokio runtime so the
//! engine's copy task (itself running on a multi-thread tokio
//! runtime) can call the sink without re-entering its own executor.

use std::path::Path;
use std::sync::Arc;

use bytes::Bytes;
use freally_core::CloudSink;
use tokio::io::AsyncReadExt;
use tokio::runtime::Builder;

use crate::target::CopyTarget;

/// `CopyOptions::cloud_sink`-compatible adapter backed by a
/// [`crate::OperatorTarget`] (or any [`CopyTarget`] impl).
///
/// **Runtime model (Phase 32f rewrite):** the blocking methods run
/// each call on a fresh OS thread that owns a dedicated
/// `current_thread` tokio runtime. This sidesteps the tokio
/// "cannot block the current thread from within a runtime" error
/// that surfaces when the engine's `spawn_blocking` worker tries to
/// re-enter an outer runtime via a shared inner `block_on`. Each
/// transfer is a whole-file upload, so per-call thread spawn is
/// negligible overhead.
pub struct FreallyCloudSink {
    target: Arc<dyn CopyTarget>,
    /// One runtime for the sink's whole life, for its uploads. A target may
    /// keep state on the runtime that first used it (SFTP keeps its pooled
    /// connection in a background task there); a runtime built per upload
    /// and dropped after took that state with it, and the second file
    /// failed (Gemini's review, B-13). Shut down in the background on drop,
    /// which is allowed even inside async code.
    rt: Option<tokio::runtime::Runtime>,
}

impl std::fmt::Debug for FreallyCloudSink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FreallyCloudSink")
            .field("backend_name", &self.target.name())
            .finish()
    }
}

impl FreallyCloudSink {
    /// Wrap `target` in a sink. Always `Ok` — the per-call thread
    /// model needs no setup. Returns `std::io::Result` so callers
    /// keep the same construction shape across Phase 32b/f
    /// revisions.
    pub fn new(target: Arc<dyn CopyTarget>) -> std::io::Result<Self> {
        let rt = Builder::new_multi_thread()
            .worker_threads(1)
            .thread_name(format!("freally-cloud-sink-{}", target.name()))
            .enable_all()
            .build()?;
        Ok(Self {
            target,
            rt: Some(rt),
        })
    }

    /// Run `work` on a fresh OS thread with its own
    /// `current_thread` runtime. Work takes the live `Runtime` by
    /// reference so it can `block_on` its own async body. Keeps the
    /// caller's tokio context out of the way so a `spawn_blocking`-
    /// hosted call doesn't trip the "nested runtime" guard.
    fn run_on_dedicated_thread<F, T>(thread_name: String, work: F) -> Result<T, String>
    where
        F: FnOnce(&tokio::runtime::Runtime) -> Result<T, String> + Send + 'static,
        T: Send + 'static,
    {
        let builder = std::thread::Builder::new().name(thread_name);
        let handle = builder
            .spawn(move || -> Result<T, String> {
                let rt = Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .map_err(|e| format!("runtime build: {e}"))?;
                work(&rt)
            })
            .map_err(|e| format!("spawn runtime thread: {e}"))?;
        handle
            .join()
            .map_err(|_| "runtime thread panicked".to_owned())?
    }

    /// Upload an already-owned buffer.
    ///
    /// The `CloudSink::put_blocking` trait method takes `&[u8]`, so it
    /// has to copy. Callers that already own their bytes go through
    /// here instead and hand the allocation straight over.
    fn put_owned_blocking(&self, path: &str, owned: Bytes) -> Result<u64, String> {
        let target = self.target.clone();
        let path = path.to_owned();
        let len = owned.len() as u64;
        // Spawned onto the sink's own runtime and awaited through a channel:
        // `block_on` would panic on a thread already inside a runtime (the
        // engine calls from its blocking pool).
        let (done_tx, done_rx) = std::sync::mpsc::channel();
        self.rt
            .as_ref()
            .ok_or("the sink is shut down")?
            .spawn(async move {
                let _ = done_tx.send(target.put(&path, owned).await.map_err(|e| e.to_string()));
            });
        done_rx
            .recv()
            .map_err(|_| "the upload task ended without a result".to_owned())??;
        Ok(len)
    }
}

impl Drop for FreallyCloudSink {
    fn drop(&mut self) {
        if let Some(rt) = self.rt.take() {
            rt.shutdown_background();
        }
    }
}

impl CloudSink for FreallyCloudSink {
    fn backend_name(&self) -> &str {
        self.target.name()
    }

    fn put_blocking(&self, path: &str, bytes: &[u8]) -> Result<u64, String> {
        self.put_owned_blocking(path, Bytes::copy_from_slice(bytes))
    }

    /// Phase 32f — streaming override. When the wrapped `CopyTarget`
    /// exposes an `opendal::Operator`, open a streaming `Writer`
    /// and pipe source-file chunks through it without buffering the
    /// full payload. Non-OpenDAL targets fall through to the trait
    /// default which reads-into-Vec then delegates to
    /// `put_blocking`.
    ///
    /// **Atomicity (HIGH bug fix):** the streaming path measures the
    /// source's announced byte count up-front (via `metadata().len()`
    /// before opening the writer) and compares it against the
    /// `total` byte counter the chunked write loop accumulates. If
    /// the worker crashes mid-upload — panic, OS-level error after
    /// some chunks land, or any path that bypasses `writer.close()`
    /// — the trait contract requires we surface a hard error to the
    /// engine and best-effort delete the truncated remote object so
    /// the engine cannot mistakenly mark the file "complete" while
    /// the destination is partial. Without this guard, a panic
    /// inside the runtime would surface as `worker thread panicked`
    /// but the in-flight chunks may already have been flushed by
    /// the OpenDAL multipart-upload helpers.
    fn put_stream_blocking(
        &self,
        path: &str,
        source_path: &Path,
        buffer_size: usize,
        on_progress: &dyn Fn(u64),
    ) -> Result<u64, String> {
        let Some(operator) = self.target.as_opendal_operator().cloned() else {
            // No operator → read the file in. `Bytes::from` takes the
            // Vec by value; passing `&bytes` made `put_blocking` do a
            // `copy_from_slice`, so this path — reached for every
            // non-OpenDAL target — held two full copies of the file in
            // memory at once, on the path whose whole point was to
            // avoid buffering.
            let bytes = std::fs::read(source_path).map_err(|e| e.to_string())?;
            let n = bytes.len() as u64;
            on_progress(n);
            return self.put_owned_blocking(path, Bytes::from(bytes));
        };

        // Pre-measure the source file size so the worker thread can
        // validate `bytes_uploaded == total_bytes` before declaring
        // success. Failing this check (or losing the worker before
        // it reports a total) means we hit the "partial bytes
        // uploaded with crash mid-stream" path — return Err and
        // attempt to delete the truncated remote object.
        let announced_total = std::fs::metadata(source_path)
            .map_err(|e| format!("stat {}: {e}", source_path.display()))?
            .len();

        let path_owned = path.to_owned();
        let source_owned = source_path.to_path_buf();
        let buffer_size = buffer_size.clamp(64 * 1024, 16 * 1024 * 1024);
        let thread_name = format!("freally-cloud-stream-{}", self.target.name());

        // Cross-thread progress via a channel; the async worker
        // sends byte totals back to the caller's thread, which
        // invokes the callback. Avoids Send-bounding the closure.
        let (progress_tx, progress_rx) = std::sync::mpsc::channel::<u64>();

        // Clone the operator + path for the cleanup path that runs
        // on a fresh runtime thread when validation fails.
        let cleanup_operator = operator.clone();
        let cleanup_path = path_owned.clone();
        // Set once the remote writer is open: before that nothing remote
        // was touched, and a failure (the local file wouldn't open) must
        // not delete what's there, an earlier good copy under the same
        // name (Gemini's review, B-98).
        let began = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let began_in_worker = began.clone();

        // Spawn the worker in a thread, then drain progress on this
        // thread until the worker joins.
        let worker_handle = std::thread::Builder::new()
            .name(thread_name)
            .spawn(move || -> Result<u64, String> {
                let rt = Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .map_err(|e| format!("runtime build: {e}"))?;
                rt.block_on(async move {
                    let mut file = tokio::fs::File::open(&source_owned)
                        .await
                        .map_err(|e| format!("open {}: {e}", source_owned.display()))?;
                    began_in_worker.store(true, std::sync::atomic::Ordering::Release);
                    let mut writer = operator
                        .writer(&path_owned)
                        .await
                        .map_err(|e| format!("open writer: {e}"))?;
                    let mut buf = vec![0u8; buffer_size];
                    let mut total: u64 = 0;
                    loop {
                        let n = file
                            .read(&mut buf)
                            .await
                            .map_err(|e| format!("read chunk: {e}"))?;
                        if n == 0 {
                            break;
                        }
                        let chunk = Bytes::copy_from_slice(&buf[..n]);
                        writer
                            .write(chunk)
                            .await
                            .map_err(|e| format!("write chunk: {e}"))?;
                        total += n as u64;
                        let _ = progress_tx.send(total);
                    }
                    writer
                        .close()
                        .await
                        .map_err(|e| format!("close writer: {e}"))?;
                    Ok::<u64, String>(total)
                })
            })
            .map_err(|e| format!("spawn worker: {e}"))?;

        // Drain progress until the worker finishes.
        while let Ok(bytes_done) = progress_rx.recv() {
            on_progress(bytes_done);
        }
        let join_outcome = worker_handle.join();
        let result = match join_outcome {
            Ok(inner) => inner,
            Err(_) => Err("worker thread panicked".to_owned()),
        };

        match result {
            Ok(total) if total == announced_total => Ok(total),
            Ok(total) => {
                // Worker reported success but byte count diverged
                // from the source's announced length. Attempt to
                // clean the truncated remote object so the engine
                // cannot mistake a partial upload for a successful
                // copy. Cleanup is best-effort — if it fails we
                // still surface the original mismatch error.
                let _ = Self::run_on_dedicated_thread(
                    format!("freally-cloud-stream-cleanup-{}", self.target.name()),
                    move |rt| {
                        rt.block_on(async move {
                            let _ = cleanup_operator.delete(&cleanup_path).await;
                            Ok::<(), String>(())
                        })
                    },
                );
                Err(format!(
                    "cloud upload truncated: {total}/{announced_total} bytes — \
                     remote object best-effort deleted"
                ))
            }
            Err(e) if !began.load(std::sync::atomic::Ordering::Acquire) => Err(e),
            Err(e) => {
                // Worker errored or panicked — same cleanup as the
                // mismatch path: the writer may have flushed some
                // multipart parts before failing.
                let _ = Self::run_on_dedicated_thread(
                    format!("freally-cloud-stream-cleanup-{}", self.target.name()),
                    move |rt| {
                        rt.block_on(async move {
                            let _ = cleanup_operator.delete(&cleanup_path).await;
                            Ok::<(), String>(())
                        })
                    },
                );
                Err(e)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::{Backend, BackendConfig, BackendKind, LocalFsConfig, make_operator};
    use crate::error::BackendError;
    use crate::target::OperatorTarget;

    /// A target that, like the SFTP one, opens a connection on its first put
    /// and keeps it in a background task on the runtime that made it.
    struct PooledTarget {
        conn: std::sync::Mutex<
            Option<tokio::sync::mpsc::UnboundedSender<tokio::sync::oneshot::Sender<()>>>,
        >,
    }

    #[async_trait::async_trait]
    impl CopyTarget for PooledTarget {
        fn name(&self) -> &str {
            "pooled"
        }
        async fn put(&self, _path: &str, _data: Bytes) -> Result<(), BackendError> {
            let conn = {
                let mut conn = self.conn.lock().unwrap();
                conn.get_or_insert_with(|| {
                    let (tx, mut rx) =
                        tokio::sync::mpsc::unbounded_channel::<tokio::sync::oneshot::Sender<()>>();
                    tokio::spawn(async move {
                        while let Some(reply) = rx.recv().await {
                            let _ = reply.send(());
                        }
                    });
                    tx
                })
                .clone()
            };
            let (reply, answer) = tokio::sync::oneshot::channel();
            conn.send(reply)
                .map_err(|_| BackendError::Transport("the connection is gone".into()))?;
            answer
                .await
                .map_err(|_| BackendError::Transport("the connection is gone".into()))
        }
        async fn get(&self, _path: &str) -> Result<Bytes, BackendError> {
            unimplemented!()
        }
        async fn list(&self, _prefix: &str) -> Result<Vec<crate::target::EntryMeta>, BackendError> {
            unimplemented!()
        }
        async fn stat(
            &self,
            _path: &str,
        ) -> Result<Option<crate::target::EntryMeta>, BackendError> {
            unimplemented!()
        }
        async fn delete(&self, _path: &str) -> Result<(), BackendError> {
            unimplemented!()
        }
    }

    /// B-13 (Gemini, 2026-12-01): each upload built a runtime and dropped it,
    /// taking a pooled connection's background task with it, so the second
    /// file through the same SFTP target failed.
    #[test]
    fn a_pooled_target_serves_more_than_one_file() {
        let target = Arc::new(PooledTarget {
            conn: std::sync::Mutex::new(None),
        });
        let sink = FreallyCloudSink::new(target).expect("sink");
        for name in ["one.bin", "two.bin", "three.bin"] {
            sink.put_blocking(name, b"x").expect(name);
        }
    }

    /// B-98 (Gemini, 2026-12-01): when the local file couldn't be opened,
    /// before anything was written, the failed upload's cleanup deleted
    /// the remote path anyway: an earlier good copy under the same name.
    /// (A folder is measured but not opened on Windows.)
    #[cfg(windows)]
    #[test]
    fn a_failed_open_leaves_the_remote_file_alone() {
        let remote = tempfile::tempdir().expect("tempdir");
        std::fs::write(remote.path().join("kept.bin"), b"an earlier good copy").unwrap();
        let backend = Backend {
            name: "cloud-sink-test".into(),
            kind: BackendKind::LocalFs,
            config: BackendConfig::LocalFs(LocalFsConfig {
                root: remote.path().to_string_lossy().into_owned(),
            }),
        };
        let target = Arc::new(OperatorTarget::new(
            "cloud-sink-test",
            make_operator(&backend, None).expect("operator"),
        ));
        let sink = FreallyCloudSink::new(target).expect("sink");
        let local = tempfile::tempdir().expect("tempdir");
        let refused = sink.put_stream_blocking("kept.bin", local.path(), 64 * 1024, &|_| {});
        assert!(refused.is_err());
        assert_eq!(
            std::fs::read(remote.path().join("kept.bin")).unwrap(),
            b"an earlier good copy"
        );
    }

    #[test]
    fn sink_puts_bytes_through_local_fs_target() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let backend = Backend {
            name: "cloud-sink-test".into(),
            kind: BackendKind::LocalFs,
            config: BackendConfig::LocalFs(LocalFsConfig {
                root: tmp.path().to_string_lossy().into_owned(),
            }),
        };
        let target = Arc::new(OperatorTarget::new(
            "cloud-sink-test",
            make_operator(&backend, None).expect("operator"),
        ));

        let sink = FreallyCloudSink::new(target).expect("sink");
        assert_eq!(sink.backend_name(), "cloud-sink-test");

        let payload = b"phase-32b sink payload";
        let written = sink.put_blocking("relpath/file.bin", payload).expect("put");
        assert_eq!(written, payload.len() as u64);

        // Readback through std::fs to confirm the local FS saw the
        // bytes the sink wrote.
        let disk = std::fs::read(tmp.path().join("relpath/file.bin")).expect("disk read");
        assert_eq!(disk, payload);
    }
}
