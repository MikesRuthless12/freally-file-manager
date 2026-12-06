//! Phase 17d — live privilege-escalation spawn + handshake (caller side).
//!
//! When the unprivileged in-process `ElevatedRetry` attempt fails with
//! `err-permission-denied`, [`crate::commands::retry_elevated`] calls
//! [`elevated_retry`]: it creates a DACL-restricted named pipe (Windows)
//! / a loopback listener whose peer must prove it runs as root (Linux and
//! macOS, Gemini's review S-17), spawns `freally-helper` ELEVATED through the
//! OS-native consent flow (UAC `Start-Process -Verb RunAs` / `pkexec` /
//! `osascript … with administrator privileges`), and drives the JSON-RPC
//! handshake the helper binary speaks: `Hello` → `GrantCapabilities` →
//! `ElevatedRetry` → `Shutdown`.
//!
//! Security: the pipe's name is per-launch random (256 bits), the loopback
//! port is the kernel's pick, and either is made BEFORE the spawn, so an
//! attacker can't pre-connect;
//! on Windows the pipe DACL (see `freally_platform::secure_pipe`) admits
//! only the current user + Administrators.
//!
//! This crate (freally-ui) is the spawner's home: it is already async +
//! depends on tokio + freally-platform. The elevated `freally-helper`
//! binary stays `#![forbid(unsafe_code)]` and tokio-free; the unsafe DACL
//! FFI lives in `freally-platform`. The real consent dialog can't be
//! auto-tested — the wire path is covered non-elevated by
//! `tests/smoke/phase_17d_spawn.rs`; the elevated path is verified by
//! hand (see docs/ROADMAP.md Phase 17d).

use std::path::Path;
use std::time::Duration;

use freally_helper::capability::Capability;
use freally_helper::rpc::{PROTOCOL_VERSION, Request, Response};
// Windows-only now: the Unix side rendezvouses on a loopback port, which
// has no name to generate.
#[cfg(windows)]
use freally_helper::rpc::generate_pipe_name;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader};

/// How long to wait for the elevated helper to connect back after the
/// consent prompt fires. Covers a human clicking through UAC; a cancel
/// or timeout maps to `retry-elevated-unavailable` so the UI can't hang.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);

/// The longest response line read. A response is a small JSON object; a
/// peer streaming bytes with no newline grew the line without end and
/// held the read forever (Gemini's review, S-17).
const MAX_RESPONSE_BYTES: u64 = 64 * 1024;

/// How long a peer gets for each step before anything is granted. The
/// copies after them take as long as their files do.
const HANDSHAKE_STEP_TIMEOUT: Duration = Duration::from_secs(10);

/// Failure modes of the elevated-retry spawn path. Both surface to the
/// frontend as the existing `retry-elevated-unavailable` key (the UI
/// shows one "couldn't elevate" affordance); the detail is for logs.
#[derive(Debug, thiserror::Error)]
pub enum ElevateError {
    /// Couldn't locate/spawn the helper, the user cancelled consent, or
    /// the connect timed out.
    #[error("elevation unavailable: {0}")]
    Unavailable(String),
    /// The pipe connected but the wire exchange failed (protocol
    /// mismatch, capability not granted, malformed/short line).
    #[error("handshake failed: {0}")]
    Handshake(String),
    /// A peer connected but never got as far as being granted
    /// anything — it spoke the wrong protocol, or said nothing at all.
    ///
    /// Separate from [`Self::Handshake`] because it is recoverable:
    /// nothing privileged has been asked for yet, so the listener can
    /// drop this connection and keep waiting for the real helper. That
    /// is what stops any local process from consuming the single
    /// accept the helper needs just by connecting first.
    #[error("peer failed to authenticate: {0}")]
    PeerRejected(String),
}

/// Spawn `freally-helper` elevated and run the `ElevatedRetry`
/// handshake for `src` → `dst`. Returns the helper's `Response`
/// (`ElevatedRetryOk` / `ElevatedRetryFailed` / `PathRejected` / …) so
/// the caller maps it exactly like the in-process path.
pub async fn elevated_retry(src: &Path, dst: &Path) -> Result<Response, ElevateError> {
    let pairs = [(src.to_path_buf(), dst.to_path_buf())];
    // One request in, one response out — `run_handshake` answers each
    // pair positionally, so this is *the* response, not merely the last.
    elevated_retry_batch(&pairs)
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| ElevateError::Handshake("helper returned no response".into()))
}

/// FFM-M16 — run `ElevatedRetry` for **many** pairs across a single
/// elevated spawn, so the user answers **one** consent prompt for the
/// whole batch instead of one per file.
///
/// The helper's protocol is a request loop that runs until `Shutdown`
/// or EOF, so batching is a property of the driver, not a new wire
/// contract. Responses come back positionally: `responses[i]` answers
/// `pairs[i]`.
pub async fn elevated_retry_batch(
    pairs: &[(std::path::PathBuf, std::path::PathBuf)],
) -> Result<Vec<Response>, ElevateError> {
    if pairs.is_empty() {
        return Ok(Vec::new());
    }
    #[cfg(windows)]
    {
        elevated_retry_windows(pairs).await
    }
    #[cfg(all(unix, not(windows)))]
    {
        elevated_retry_unix(pairs).await
    }
    #[cfg(not(any(windows, unix)))]
    {
        let _ = pairs;
        Err(ElevateError::Unavailable(
            "elevation unsupported on this platform".into(),
        ))
    }
}

#[cfg(windows)]
async fn elevated_retry_windows(
    pairs: &[(std::path::PathBuf, std::path::PathBuf)],
) -> Result<Vec<Response>, ElevateError> {
    use std::os::windows::process::CommandExt;

    // CREATE_NO_WINDOW: the relaunch shell shouldn't flash a console.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let pipe_name = generate_pipe_name(r"\\.\pipe\freally-helper-")
        .map_err(|e| ElevateError::Unavailable(format!("pipe name: {e}")))?;
    // Create the DACL-restricted server BEFORE spawning so the helper
    // can't connect before we listen and no other process can race in.
    let server = freally_platform::create_secure_named_pipe_server(&pipe_name)
        .map_err(|e| ElevateError::Unavailable(format!("pipe server: {e}")))?;

    let helper = sibling_helper()?;
    let (program, args) =
        freally_helper::build_spawn_command(&helper, &pipe_name, &[Capability::ElevatedRetry]);

    // `program` is PowerShell by its full system path.
    let mut cmd = std::process::Command::new(&program);
    cmd.args(&args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .creation_flags(CREATE_NO_WINDOW);
    cmd.spawn()
        .map_err(|e| ElevateError::Unavailable(format!("spawn: {e}")))?;

    // Wait for the elevated child to connect (covers the UAC dialog). A
    // cancelled prompt never connects → the timeout fires.
    tokio::time::timeout(CONNECT_TIMEOUT, server.connect())
        .await
        .map_err(|_| ElevateError::Unavailable("connect timed out (consent cancelled?)".into()))?
        .map_err(|e| ElevateError::Unavailable(format!("connect: {e}")))?;

    run_handshake(server, pairs, None).await
}

#[cfg(all(unix, not(windows)))]
async fn elevated_retry_unix(
    pairs: &[(std::path::PathBuf, std::path::PathBuf)],
) -> Result<Vec<Response>, ElevateError> {
    use std::net::{Ipv4Addr, SocketAddr};

    use tokio::net::TcpListener;

    // Bind the rendezvous BEFORE the spawn and hold it for the whole
    // consent window.
    //
    // This used to be a `UnixListener` at a random path under
    // $XDG_RUNTIME_DIR or /tmp, which is not defensible: a process
    // running as the same uid can `unlink` our node and `bind` its own
    // while the polkit / osascript dialog is on screen. The user then
    // authenticates, the now-root helper dials that path, reaches the
    // attacker, and does what it is told — `elevated_retry` with
    // `dst: /etc/sudoers.d/…` is a root write and `src: /etc/shadow` a
    // root read. Neither an unguessable name nor a shared secret helps,
    // because the child is handed both on an argv the attacker can read.
    //
    // A loopback listener has no filesystem node to unlink, and a bound
    // listening port cannot be taken over by a second `bind` unless
    // every holder opted into `SO_REUSEPORT`, which we never do. Port 0
    // lets the kernel pick, so the number is not predictable before we
    // hold it.
    let listener = TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, 0)))
        .await
        .map_err(|e| ElevateError::Unavailable(format!("bind loopback: {e}")))?;
    let port = listener
        .local_addr()
        .map_err(|e| ElevateError::Unavailable(format!("local_addr: {e}")))?
        .port();

    let helper = sibling_helper()?;
    let (program, args) = freally_helper::build_spawn_command(
        &helper,
        &port.to_string(),
        &[Capability::ElevatedRetry],
    );
    let child = std::process::Command::new(&program)
        .args(&args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| ElevateError::Unavailable(format!("spawn {program}: {e}")))?;
    // Reap it. `Child::drop` does not wait, so the pkexec / osascript
    // consent process stayed a zombie in our process table after every
    // elevation — one per batch, never harvested until the app exits.
    // A detached waiter costs one short-lived thread and keeps the
    // reap off this async task.
    std::thread::spawn(move || {
        let mut child = child;
        let _ = child.wait();
    });

    // Accept until someone completes the handshake, or the budget runs
    // out. Anything on the machine can connect to a loopback port, and
    // a single `accept` would let a process that connects first and
    // then says nothing starve the real helper. A peer that fails
    // before being granted anything is dropped and we keep waiting;
    // once capabilities are granted, the outcome is the outcome.
    let deadline = tokio::time::Instant::now() + CONNECT_TIMEOUT;
    loop {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            return Err(ElevateError::Unavailable(
                "accept timed out (consent cancelled?)".into(),
            ));
        }
        let accepted = tokio::time::timeout(remaining, listener.accept()).await;
        let (stream, peer) = match accepted {
            Err(_elapsed) => {
                return Err(ElevateError::Unavailable(
                    "accept timed out (consent cancelled?)".into(),
                ));
            }
            Ok(Ok(pair)) => pair,
            Ok(Err(e)) => return Err(ElevateError::Unavailable(format!("accept: {e}"))),
        };
        // Small newline-delimited frames, each one blocking someone.
        let _ = stream.set_nodelay(true);

        // A fresh proof directory and nonce for each peer: the peer must
        // show it runs as root before it hears a path or answers for one
        // (S-17).
        let proof = RootProofDir::new()?;
        let outcome = run_handshake(stream, pairs, Some((proof.dir(), proof.nonce()))).await;
        drop(proof);
        match outcome {
            Err(ElevateError::PeerRejected(why)) => {
                tracing::warn!(
                    target: "freally::elevate",
                    %peer,
                    reason = %why,
                    "a peer connected to the elevation port but did not authenticate; \
                     still waiting for the helper"
                );
            }
            outcome => return outcome,
        }
    }
}

/// Drive the handshake over a connected duplex stream and return one
/// `ElevatedRetry` response per requested pair, in order. Generic over
/// the stream type so the (Windows pipe) and (loopback TCP) paths share
/// one driver.
///
/// `Hello` and `GrantCapabilities` happen once; the `ElevatedRetry`
/// step then repeats for every pair before the single `Shutdown`. That
/// is what makes FFM-M16's one-consent-per-batch possible — the OS
/// consent dialog belongs to the *spawn*, not to the request.
async fn run_handshake<S>(
    stream: S,
    pairs: &[(std::path::PathBuf, std::path::PathBuf)],
    root_proof: Option<(&std::path::Path, &str)>,
) -> Result<Vec<Response>, ElevateError>
where
    S: AsyncRead + AsyncWrite,
{
    let (read_half, mut write_half) = tokio::io::split(stream);
    let mut reader = BufReader::new(read_half);

    // Steps 1 and 2 come before anything is granted: whatever goes wrong
    // there (a peer that hangs up, stalls or talks nonsense) is that
    // peer's, and the listener drops it and keeps waiting for the real
    // helper. It used to end the whole elevation, so anything connecting
    // first and closing stopped it (Gemini's review, S-17).
    let mut before_grant = async |req: Request| {
        let step = async {
            write_request(&mut write_half, &req).await?;
            read_response(&mut reader).await
        };
        match tokio::time::timeout(HANDSHAKE_STEP_TIMEOUT, step).await {
            Ok(Ok(resp)) => Ok(resp),
            Ok(Err(e)) => Err(ElevateError::PeerRejected(e.to_string())),
            Err(_) => Err(ElevateError::PeerRejected("no answer in time".into())),
        }
    };

    // 1. Hello → HelloOk (version must match).
    match before_grant(Request::Hello {
        version: PROTOCOL_VERSION,
    })
    .await?
    {
        Response::HelloOk { version, .. } if version == PROTOCOL_VERSION => {}
        other => {
            return Err(ElevateError::PeerRejected(format!(
                "expected HelloOk v{PROTOCOL_VERSION}, got {other:?}"
            )));
        }
    }

    // 1b. Unix: the peer proves it runs as root, before it hears a path.
    if let Some((dir, nonce)) = root_proof {
        match before_grant(Request::ProveRoot {
            dir: dir.to_path_buf(),
            nonce: nonce.to_string(),
        })
        .await?
        {
            Response::RootProven => {}
            other => {
                return Err(ElevateError::PeerRejected(format!(
                    "expected RootProven, got {other:?}"
                )));
            }
        }
        #[cfg(unix)]
        freally_helper::root_proof::verify_proof(dir, nonce).map_err(ElevateError::PeerRejected)?;
    }

    // 2. GrantCapabilities → CapabilitiesGranted (must include ElevatedRetry).
    match before_grant(Request::GrantCapabilities {
        capabilities: vec![Capability::ElevatedRetry],
    })
    .await?
    {
        Response::CapabilitiesGranted { granted }
            if granted.contains(&Capability::ElevatedRetry) => {}
        other => {
            return Err(ElevateError::PeerRejected(format!(
                "ElevatedRetry capability not granted: {other:?}"
            )));
        }
    }

    // 3. One ElevatedRetry per pair, over the same connection.
    //
    // A failure partway through must NOT discard the answers already
    // collected: the helper has really copied those files, with
    // elevation, and throwing the results away would report them as
    // failures and tell the user to redo work that is already done.
    // The remainder is filled with an unavailable marker so the vector
    // stays 1:1 with `pairs` and the caller can attribute every row.
    let mut results = Vec::with_capacity(pairs.len());
    for (src, dst) in pairs {
        let sent = write_request(
            &mut write_half,
            &Request::ElevatedRetry {
                src: src.clone(),
                dst: dst.clone(),
            },
        )
        .await;
        let outcome = match sent {
            Ok(()) => read_response(&mut reader).await,
            Err(e) => Err(e),
        };
        match outcome {
            Ok(resp) => results.push(resp),
            Err(e) => {
                let reason = format!("elevated helper stopped responding: {e}");
                while results.len() < pairs.len() {
                    results.push(Response::CapabilityDenied {
                        reason: reason.clone(),
                    });
                }
                return Ok(results);
            }
        }
    }

    // 4. Shutdown — best-effort; the helper exits on the reply or EOF.
    let _ = write_request(&mut write_half, &Request::Shutdown).await;

    Ok(results)
}

/// Serialise a `Request` to one newline-terminated JSON line and write
/// it, matching `freally_helper::transport::write_line`.
async fn write_request<W>(w: &mut W, req: &Request) -> Result<(), ElevateError>
where
    W: AsyncWrite + Unpin,
{
    let mut buf =
        serde_json::to_vec(req).map_err(|e| ElevateError::Handshake(format!("serialize: {e}")))?;
    buf.push(b'\n');
    w.write_all(&buf)
        .await
        .map_err(|e| ElevateError::Handshake(format!("write: {e}")))?;
    w.flush()
        .await
        .map_err(|e| ElevateError::Handshake(format!("flush: {e}")))?;
    Ok(())
}

/// Read one newline-delimited JSON line and decode it as a `Response`,
/// matching `freally_helper::transport::read_line`.
async fn read_response<R>(r: &mut R) -> Result<Response, ElevateError>
where
    R: AsyncBufReadExt + Unpin,
{
    let mut line = String::new();
    let n = (&mut *r)
        .take(MAX_RESPONSE_BYTES)
        .read_line(&mut line)
        .await
        .map_err(|e| ElevateError::Handshake(format!("read: {e}")))?;
    if n == 0 {
        return Err(ElevateError::Handshake("EOF before response".into()));
    }
    if !line.ends_with('\n') && n as u64 >= MAX_RESPONSE_BYTES {
        return Err(ElevateError::Handshake("response line too long".into()));
    }
    let trimmed = line.trim_end_matches(['\r', '\n']);
    serde_json::from_str(trimmed).map_err(|e| ElevateError::Handshake(format!("parse: {e}")))
}

/// Locate the `freally-helper` binary next to the running executable.
fn sibling_helper() -> Result<String, ElevateError> {
    let exe = std::env::current_exe()
        .map_err(|e| ElevateError::Unavailable(format!("current_exe: {e}")))?;
    let dir = exe
        .parent()
        .ok_or_else(|| ElevateError::Unavailable("executable has no parent dir".into()))?;
    #[cfg(windows)]
    let helper = dir.join("freally-helper.exe");
    #[cfg(not(windows))]
    let helper = dir.join("freally-helper");
    if !helper.exists() {
        return Err(ElevateError::Unavailable(format!(
            "helper binary not found at {}",
            helper.display()
        )));
    }
    Ok(helper.to_string_lossy().into_owned())
}

/// The full path of one of Windows' own tools in System32. An elevated step
/// must never run a tool by bare name: Windows searches the app's own folder
/// first, which a per-user install leaves writable (Gemini's review, S-1).
/// Without `%SystemRoot%`, the standard location, never the bare name.
#[cfg(windows)]
pub(crate) fn system32_tool(name: &str) -> std::path::PathBuf {
    let root = std::env::var("SystemRoot")
        .ok()
        .filter(|root| !root.is_empty())
        .unwrap_or_else(|| r"C:\Windows".to_string());
    std::path::Path::new(&root).join("System32").join(name)
}

/// A directory of this account's, open to it alone, for one peer's root
/// proof, and the nonce that proof must hold. Taken away when dropped.
#[cfg(all(unix, not(windows)))]
struct RootProofDir {
    dir: std::path::PathBuf,
    nonce: String,
}

#[cfg(all(unix, not(windows)))]
impl RootProofDir {
    fn new() -> Result<Self, ElevateError> {
        use std::os::unix::fs::DirBuilderExt;
        let nonce = uuid::Uuid::new_v4().simple().to_string();
        let dir = std::env::temp_dir().join(format!("freally-elevate-{nonce}"));
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(&dir)
            .map_err(|e| ElevateError::Unavailable(format!("proof directory: {e}")))?;
        Ok(Self { dir, nonce })
    }
    fn dir(&self) -> &std::path::Path {
        &self.dir
    }
    fn nonce(&self) -> &str {
        &self.nonce
    }
}

#[cfg(all(unix, not(windows)))]
impl Drop for RootProofDir {
    fn drop(&mut self) {
        // The app's own runtime files: the proof (root's, in our directory)
        // and the directory it made for it.
        let _ = std::fs::remove_file(self.dir.join(freally_helper::root_proof::PROOF_FILE));
        let _ = std::fs::remove_dir(&self.dir);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// S-17 (Gemini, 2026-12-01): a peer streaming bytes with no newline
    /// grew the line without end and held the read forever.
    #[tokio::test]
    async fn an_endless_response_line_is_cut_off() {
        let (ours, mut theirs) = tokio::io::duplex(1 << 20);
        let flood = tokio::spawn(async move {
            let chunk = vec![b'a'; 64 * 1024];
            while theirs.write_all(&chunk).await.is_ok() {}
        });
        let mut reader = BufReader::new(ours);
        let read = tokio::time::timeout(Duration::from_secs(5), read_response(&mut reader)).await;
        flood.abort();
        assert!(
            matches!(read, Ok(Err(ElevateError::Handshake(_)))),
            "{read:?}"
        );
    }

    /// S-17: a peer that hung up before answering ended the whole
    /// elevation, so anything connecting first and closing stopped it.
    /// Before anything is granted, any failure is the peer's: the listener
    /// drops it and keeps waiting for the real helper.
    #[tokio::test]
    async fn a_peer_that_hangs_up_before_answering_is_rejected() {
        let (ours, theirs) = tokio::io::duplex(1024);
        drop(theirs);
        let outcome = run_handshake(ours, &[], None).await;
        assert!(
            matches!(outcome, Err(ElevateError::PeerRejected(_))),
            "{outcome:?}"
        );
    }

    /// S-17 (Gemini, 2026-12-01): on Linux and macOS anything on the machine
    /// can connect to the elevation port. A peer that answers the handshake
    /// but can't write root's proof is refused before it hears a path.
    #[cfg(all(unix, not(windows)))]
    #[tokio::test]
    async fn a_peer_that_cannot_prove_root_is_refused() {
        let (ours, theirs) = tokio::io::duplex(1 << 16);
        let impostor = tokio::spawn(async move {
            let (read_half, mut write_half) = tokio::io::split(theirs);
            let mut lines = BufReader::new(read_half).lines();
            let mut heard = Vec::new();
            while let Ok(Some(line)) = lines.next_line().await {
                let answer = if line.contains("\"hello\"") {
                    "{\"kind\":\"hello_ok\",\"version\":2,\"session_id\":\"x\"}"
                } else if line.contains("\"prove_root\"") {
                    // Claims it, writes nothing.
                    "{\"kind\":\"root_proven\"}"
                } else {
                    heard.push(line);
                    "{\"kind\":\"capabilities_granted\",\"granted\":[\"elevated_retry\"]}"
                };
                if write_half
                    .write_all(format!("{answer}\n").as_bytes())
                    .await
                    .is_err()
                {
                    break;
                }
            }
            heard
        });
        let proof = RootProofDir::new().unwrap();
        let pairs = [(
            std::path::PathBuf::from("/etc/shadow"),
            std::path::PathBuf::from("/tmp/x"),
        )];
        let outcome = run_handshake(ours, &pairs, Some((proof.dir(), proof.nonce()))).await;
        assert!(
            matches!(outcome, Err(ElevateError::PeerRejected(_))),
            "{outcome:?}"
        );
        let heard = impostor.await.unwrap();
        assert!(heard.is_empty(), "the impostor heard {heard:?}");
    }
}
