//! Phase 48 follow-up — the SFTP transport.
//!
//! Unlike the WebDAV/HTTP surface (which delegates path safety to
//! `dav-server`'s `LocalFs`), the SFTP server is the *only* path jail in
//! front of the served root: every client-supplied path is funnelled
//! through [`SftpHandler::resolve`], which lexically normalises `.` / `..`
//! against the canonicalised root and refuses anything that would escape
//! it. There is no symlink-following in the resolver — the jail is purely
//! lexical over a canonical root, so a crafted path can never climb out.
//!
//! Transport: [`russh`] provides the SSH layer (one ephemeral ed25519 host
//! key per [`crate::serve`] call); [`russh_sftp`] drives the SFTP packet
//! loop over each opened `sftp` subsystem channel. Auth maps the server's
//! [`AuthMode`] onto SSH `none` / `password` methods; `readonly` rejects
//! every mutating operation with `SSH_FX_PERMISSION_DENIED`.

use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use russh::keys::{Algorithm, PrivateKey};
use russh::server::{Auth, Config as SshServerConfig, Handler as SshHandler, Msg, Server, Session};
use russh::{Channel, ChannelId};
use russh_sftp::protocol::{
    Attrs, Data, File as SftpFile, FileAttributes, Handle, Name, OpenFlags, Status, StatusCode,
};
use tokio::net::TcpListener;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

use crate::{AuthMode, ServerConfig, ServerError};

/// Upper bound on a single `SSH_FXP_READ` allocation. Returning fewer bytes
/// than the client asked for is protocol-legal (the client re-reads at the
/// new offset), so capping here turns a hostile `len = u32::MAX` request
/// into a bounded allocation instead of a 4 GiB one.
const MAX_READ_LEN: usize = 256 * 1024;

/// Bind the SFTP transport: generate an ephemeral host key, build the russh
/// server, and spawn its accept loop on the already-bound `listener`.
/// Returns the serving task; `shutdown_rx` firing drives a graceful stop.
pub(crate) fn spawn(
    config: &ServerConfig,
    listener: TcpListener,
    shutdown_rx: oneshot::Receiver<()>,
) -> Result<JoinHandle<()>, ServerError> {
    // The jail compares normalised paths against the *canonical* root, so a
    // served root that doesn't exist (or can't be canonicalised) is a hard
    // error rather than a silently-unjailed server.
    let root = std::fs::canonicalize(&config.root).map_err(|e| ServerError::Bind {
        addr: config.bind_addr.clone(),
        message: format!("sftp served root {:?} is unusable: {e}", config.root),
    })?;

    // One fresh ed25519 host key per serve() — these servers are loopback /
    // homelab endpoints fronted by `known_hosts` pinning on the client, not
    // long-lived public hosts, so an ephemeral key keeps key management out
    // of scope. `rand::rng()` is the version-correct RNG for ssh-key 0.6.
    let host_key = PrivateKey::random(&mut rand::rng(), Algorithm::Ed25519).map_err(|e| {
        ServerError::Bind {
            addr: config.bind_addr.clone(),
            message: format!("sftp host key generation failed: {e}"),
        }
    })?;

    let ssh_config = Arc::new(SshServerConfig {
        keys: vec![host_key],
        ..Default::default()
    });

    let server = SftpServer {
        root: Arc::new(root),
        auth: Arc::new(config.auth.clone()),
        readonly: config.readonly,
    };

    Ok(tokio::spawn(run_server(
        server,
        ssh_config,
        listener,
        shutdown_rx,
    )))
}

/// Drive the russh accept loop until either it ends or `shutdown_rx` fires.
async fn run_server(
    mut server: SftpServer,
    ssh_config: Arc<SshServerConfig>,
    listener: TcpListener,
    shutdown_rx: oneshot::Receiver<()>,
) {
    // `run_on_socket` borrows `server` + `listener` for the lifetime of the
    // returned future; both are owned locals here, so the whole task stays
    // `'static` and self-contained.
    let mut running = server.run_on_socket(ssh_config, &listener);
    let handle = running.handle();
    tokio::select! {
        _ = shutdown_rx => {
            handle.shutdown("freally sftp server shutting down".to_string());
            let _ = (&mut running).await;
        }
        result = &mut running => {
            if let Err(e) = result {
                tracing::warn!(error = ?e, "freally sftp server task ended with error");
            }
        }
    }
}

/// The russh [`Server`]: holds the shared, immutable serving parameters and
/// mints one [`SshConn`] per inbound connection.
struct SftpServer {
    root: Arc<PathBuf>,
    auth: Arc<AuthMode>,
    readonly: bool,
}

impl Server for SftpServer {
    type Handler = SshConn;

    fn new_client(&mut self, _peer: Option<std::net::SocketAddr>) -> SshConn {
        SshConn {
            root: self.root.clone(),
            auth: self.auth.clone(),
            readonly: self.readonly,
            channels: HashMap::new(),
        }
    }
}

/// Per-connection SSH handler. Authenticates the peer, then hands each
/// `sftp` subsystem request off to a fresh [`SftpHandler`].
struct SshConn {
    root: Arc<PathBuf>,
    auth: Arc<AuthMode>,
    readonly: bool,
    /// Session channels opened by the client, keyed by id, awaiting a
    /// subsystem request that turns them into an SFTP stream.
    channels: HashMap<ChannelId, Channel<Msg>>,
}

impl SshHandler for SshConn {
    // Reuse russh's own error as our handler error: it satisfies the trait's
    // `From<russh::Error>` bound reflexively and is `Send`, so the `?` on
    // `session.channel_success(..)` works without a bespoke error type.
    type Error = russh::Error;

    async fn auth_none(&mut self, _user: &str) -> Result<Auth, Self::Error> {
        // Only an explicitly unauthenticated server accepts the `none`
        // method; otherwise reject so the client falls back to password.
        Ok(match &*self.auth {
            AuthMode::None => Auth::Accept,
            _ => Auth::reject(),
        })
    }

    async fn auth_password(&mut self, user: &str, password: &str) -> Result<Auth, Self::Error> {
        let ok = !self.auth.secret_missing()
            && match &*self.auth {
                AuthMode::None => true,
                // Bearer: the token travels as the SSH password, any username.
                AuthMode::Bearer { token } => ct_eq(password, token),
                // Basic: both username and password must match (constant-time,
                // non-short-circuiting `&`, mirroring the HTTP path).
                AuthMode::Basic {
                    user: want_user,
                    password: want_pw,
                } => ct_eq(user, want_user) & ct_eq(password, want_pw),
            };
        Ok(if ok { Auth::Accept } else { Auth::reject() })
    }

    // russh 0.65: the channel is accepted through its handle (dropped
    // unanswered, it is refused).
    async fn channel_open_session(
        &mut self,
        channel: Channel<Msg>,
        reply: russh::server::ChannelOpenHandle,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        // A few at a time: opened channels waiting for their subsystem
        // request were kept without limit, and a closed one was never let
        // go (Gemini's review, S-57). Past the cap the reply is dropped
        // unanswered, which refuses the channel.
        if self.channels.len() >= MAX_WAITING_CHANNELS {
            return Ok(());
        }
        self.channels.insert(channel.id(), channel);
        reply.accept().await;
        Ok(())
    }

    async fn channel_close(
        &mut self,
        channel: ChannelId,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        self.channels.remove(&channel);
        Ok(())
    }

    async fn subsystem_request(
        &mut self,
        channel_id: ChannelId,
        name: &str,
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        if name == "sftp" {
            if let Some(channel) = self.channels.remove(&channel_id) {
                let handler = SftpHandler::new(self.root.clone(), self.readonly);
                session.channel_success(channel_id)?;
                // `run` spawns the packet loop on its own task and returns
                // promptly, so the SSH session loop keeps servicing the
                // connection.
                russh_sftp::server::run(channel.into_stream(), handler).await;
            } else {
                session.channel_failure(channel_id)?;
            }
        } else {
            session.channel_failure(channel_id)?;
        }
        Ok(())
    }
}

/// An open handle returned to the client: either a file (for read/write at
/// an offset) or a directory whose entries are sent in one `readdir` batch.
/// SFTP protocol limit to respect when answering `readdir`.
///
/// `russh_sftp` fills in a `longname` (an `ls -l` line) beside each
/// filename and attrs, so an entry costs roughly 110-160 bytes.
/// OpenSSH caps a single message at `SFTP_MAX_MSG_LENGTH` (256 KiB),
/// so returning a whole directory in one `SSH_FXP_NAME` made `ls` on a
/// folder of more than roughly 2,000 files abort the client with
/// "Received message too long". Batching is the protocol's intended
/// shape anyway: the client re-issues `readdir` until it gets `Eof`.
const READDIR_BATCH: usize = 100;

enum OpenHandle {
    File(std::fs::File),
    /// Read a batch at a time: the whole listing was read into memory at
    /// opendir, however large the directory (Gemini's review, S-57).
    Dir(Box<std::fs::ReadDir>),
}

/// The most channels one connection may have open and waiting for their
/// subsystem request.
const MAX_WAITING_CHANNELS: usize = 8;
/// The most handles (files and directories) one SFTP session holds open.
const MAX_OPEN_HANDLES: usize = 1024;
/// How far past a file's end a write may start: room for a client's
/// parallel writes landing out of order, not for a hole of any size.
const MAX_WRITE_GAP: u64 = 64 * 1024 * 1024;

/// The SFTP subsystem handler for one channel — the path jail lives here.
struct SftpHandler {
    /// Canonicalised served root; every resolved path must stay under it.
    root: Arc<PathBuf>,
    readonly: bool,
    handles: HashMap<String, OpenHandle>,
    next_handle: u64,
}

/// Run blocking file work on the blocking pool: every handler ran its
/// `std::fs` call on the async worker, and a slow or network disk stalled
/// every other connection with it (Gemini's review, O-4).
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, StatusCode> + Send + 'static,
) -> Result<T, StatusCode> {
    tokio::task::spawn_blocking(work)
        .await
        .unwrap_or(Err(StatusCode::Failure))
}

impl SftpHandler {
    /// Do `work` with the open file of `handle` on the blocking pool, and
    /// put the file back (O-4). A directory's handle is left as it was.
    async fn with_file<T: Send + 'static>(
        &mut self,
        handle: &str,
        work: impl FnOnce(&mut std::fs::File) -> Result<T, StatusCode> + Send + 'static,
    ) -> Result<T, StatusCode> {
        let mut file = match self.handles.remove(handle) {
            Some(OpenHandle::File(file)) => file,
            Some(other) => {
                self.handles.insert(handle.to_string(), other);
                return Err(StatusCode::Failure);
            }
            None => return Err(StatusCode::Failure),
        };
        let (file, result) = tokio::task::spawn_blocking(move || {
            let result = work(&mut file);
            (file, result)
        })
        .await
        .map_err(|_| StatusCode::Failure)?;
        self.handles
            .insert(handle.to_string(), OpenHandle::File(file));
        result
    }

    fn new(root: Arc<PathBuf>, readonly: bool) -> Self {
        Self {
            root,
            readonly,
            handles: HashMap::new(),
            next_handle: 0,
        }
    }

    /// Confine a client-supplied path under the served root.
    ///
    /// SFTP clients treat the served root as `/` (so `/foo` means
    /// `<root>/foo`). We strip the leading separator, then walk the path
    /// components lexically — skipping `.`, popping on `..` (never above the
    /// root), and rejecting any absolute/`..` escape or drive prefix. No
    /// component is ever resolved through the filesystem, so symlinks under
    /// the root cannot be used to break out. The normalised result is
    /// finally re-checked to start with the canonical root.
    async fn resolve(&self, client_path: &str) -> Result<PathBuf, StatusCode> {
        let relative = client_path.trim_start_matches('/');
        let mut normalized = (*self.root).clone();
        for component in Path::new(relative).components() {
            match component {
                Component::Normal(part) => normalized.push(part),
                Component::CurDir => {}
                Component::ParentDir => {
                    // Pop one level, but never climb above the served root.
                    if !normalized.pop() || !normalized.starts_with(&*self.root) {
                        return Err(StatusCode::PermissionDenied);
                    }
                }
                // A rooted path (`/...` on unix) or a drive/UNC prefix
                // (`C:\...` on Windows) is an absolute escape attempt.
                Component::RootDir | Component::Prefix(_) => {
                    return Err(StatusCode::PermissionDenied);
                }
            }
        }
        // Belt-and-suspenders: the lexical walk should already guarantee
        // this, but re-verify the final path is genuinely under the root.
        if !normalized.starts_with(&*self.root) {
            return Err(StatusCode::PermissionDenied);
        }
        // The walk above is *lexical* — it stops `..` and absolute paths,
        // but it cannot see a symlink or Windows junction under the root
        // whose target is outside it. Every caller of `resolve` then opens
        // the path with ordinary filesystem calls, which follow links. Do
        // the containment re-check here so it covers every SFTP op rather
        // than only the ones someone remembered to guard.
        //
        // A path that does not exist yet is legitimate (create/mkdir), and
        // `ensure_within_root` judges those by their parent.
        if let Err(e) =
            crate::jail::ensure_within_root_async(normalized.clone(), self.root.to_path_buf()).await
        {
            // Preserve the distinction clients act on: a missing path is
            // NO_SUCH_FILE ("create it"), not PERMISSION_DENIED ("give
            // up"). Only a genuine containment failure is the latter.
            return Err(match e.kind() {
                std::io::ErrorKind::NotFound => StatusCode::NoSuchFile,
                _ => StatusCode::PermissionDenied,
            });
        }
        Ok(normalized)
    }

    /// Map a resolved real path back to the client's virtual `/`-rooted view.
    fn virtual_path(&self, resolved: &Path) -> String {
        let rel = resolved.strip_prefix(&*self.root).unwrap_or(Path::new(""));
        let rel = rel.to_string_lossy().replace('\\', "/");
        if rel.is_empty() {
            "/".to_string()
        } else {
            format!("/{rel}")
        }
    }

    /// Refuse a new handle once `MAX_OPEN_HANDLES` are open: they were
    /// unbounded, so a client could hold file descriptors without limit
    /// (Gemini's review, S-57).
    fn room_for_a_handle(&self) -> Result<(), StatusCode> {
        if self.handles.len() >= MAX_OPEN_HANDLES {
            Err(StatusCode::Failure)
        } else {
            Ok(())
        }
    }

    /// Refuse to remove or rename the served root itself: `rmdir("/")` and
    /// `rename("/", …)` acted on it (S-57).
    fn not_the_root(&self, resolved: &Path) -> Result<(), StatusCode> {
        if resolved == self.root.as_path() {
            Err(StatusCode::PermissionDenied)
        } else {
            Ok(())
        }
    }

    fn fresh_handle(&mut self) -> String {
        let key = self.next_handle.to_string();
        self.next_handle += 1;
        key
    }

    /// Reject mutating ops up-front on a read-only server.
    fn deny_if_readonly(&self) -> Result<(), StatusCode> {
        if self.readonly {
            Err(StatusCode::PermissionDenied)
        } else {
            Ok(())
        }
    }
}

/// Constant-time string compare via the workspace's shared `subtle`
/// primitive — same construction as the HTTP path's `ct_eq`.
fn ct_eq(a: &str, b: &str) -> bool {
    crate::secret_eq(a, b)
}

/// A successful `SSH_FXP_STATUS` for `id`.
fn ok_status(id: u32) -> Status {
    Status {
        id,
        status_code: StatusCode::Ok,
        error_message: "Ok".to_string(),
        language_tag: "en-US".to_string(),
    }
}

/// Translate a filesystem error into the closest SFTP status code.
fn io_status(err: &std::io::Error) -> StatusCode {
    match err.kind() {
        std::io::ErrorKind::NotFound => StatusCode::NoSuchFile,
        std::io::ErrorKind::PermissionDenied => StatusCode::PermissionDenied,
        _ => StatusCode::Failure,
    }
}

impl russh_sftp::server::Handler for SftpHandler {
    type Error = StatusCode;

    fn unimplemented(&self) -> Self::Error {
        StatusCode::OpUnsupported
    }

    async fn realpath(&mut self, id: u32, path: String) -> Result<Name, Self::Error> {
        let resolved = self.resolve(&path).await?;
        Ok(Name {
            id,
            files: vec![SftpFile::dummy(self.virtual_path(&resolved))],
        })
    }

    async fn opendir(&mut self, id: u32, path: String) -> Result<Handle, Self::Error> {
        self.room_for_a_handle()?;
        let dir = self.resolve(&path).await?;
        let read_dir = blocking(move || std::fs::read_dir(&dir).map_err(|e| io_status(&e))).await?;
        let handle = self.fresh_handle();
        self.handles
            .insert(handle.clone(), OpenHandle::Dir(Box::new(read_dir)));
        Ok(Handle { id, handle })
    }

    async fn readdir(&mut self, id: u32, handle: String) -> Result<Name, Self::Error> {
        // A page read on the blocking pool, the listing put back (O-4).
        let mut read_dir = match self.handles.remove(&handle) {
            Some(OpenHandle::Dir(read_dir)) => read_dir,
            Some(other) => {
                self.handles.insert(handle, other);
                return Err(StatusCode::Failure);
            }
            None => return Err(StatusCode::Failure),
        };
        let (read_dir, page) = tokio::task::spawn_blocking(move || {
            let mut files = Vec::new();
            for entry in read_dir.by_ref().take(READDIR_BATCH) {
                let entry = match entry {
                    Ok(entry) => entry,
                    Err(e) => return (read_dir, Err(io_status(&e))),
                };
                let name = entry.file_name().to_string_lossy().to_string();
                let attrs = match entry.metadata() {
                    Ok(meta) => FileAttributes::from(&meta),
                    Err(_) => FileAttributes::default(),
                };
                files.push(SftpFile::new(name, attrs));
            }
            (read_dir, Ok(files))
        })
        .await
        .map_err(|_| StatusCode::Failure)?;
        self.handles.insert(handle, OpenHandle::Dir(read_dir));
        let files = page?;
        if files.is_empty() {
            // Everything delivered - signal end-of-dir.
            Err(StatusCode::Eof)
        } else {
            Ok(Name { id, files })
        }
    }

    async fn open(
        &mut self,
        id: u32,
        filename: String,
        pflags: OpenFlags,
        _attrs: FileAttributes,
    ) -> Result<Handle, Self::Error> {
        let write_flags = OpenFlags::WRITE
            | OpenFlags::CREATE
            | OpenFlags::TRUNCATE
            | OpenFlags::APPEND
            | OpenFlags::EXCLUDE;
        if pflags.intersects(write_flags) {
            self.deny_if_readonly()?;
        }
        self.room_for_a_handle()?;
        let path = self.resolve(&filename).await?;
        let options: std::fs::OpenOptions = pflags.into();
        let file = blocking(move || options.open(&path).map_err(|e| io_status(&e))).await?;
        let handle = self.fresh_handle();
        self.handles.insert(handle.clone(), OpenHandle::File(file));
        Ok(Handle { id, handle })
    }

    async fn read(
        &mut self,
        id: u32,
        handle: String,
        offset: u64,
        len: u32,
    ) -> Result<Data, Self::Error> {
        let data = self
            .with_file(&handle, move |file| {
                file.seek(SeekFrom::Start(offset))
                    .map_err(|e| io_status(&e))?;
                let want = (len as usize).min(MAX_READ_LEN);
                let mut buf = vec![0u8; want];
                let mut filled = 0;
                while filled < buf.len() {
                    match file.read(&mut buf[filled..]) {
                        Ok(0) => break,
                        Ok(n) => filled += n,
                        Err(e) => return Err(io_status(&e)),
                    }
                }
                if filled == 0 {
                    return Err(StatusCode::Eof);
                }
                buf.truncate(filled);
                Ok(buf)
            })
            .await?;
        Ok(Data { id, data })
    }

    async fn write(
        &mut self,
        id: u32,
        handle: String,
        offset: u64,
        data: Vec<u8>,
    ) -> Result<Status, Self::Error> {
        self.deny_if_readonly()?;
        self.with_file(&handle, move |file| {
            // Not far past the end: a tiny write at any offset grew the
            // file by that much at once (S-57). Parallel writes landing
            // out of order stay well within the gap.
            let len = file.metadata().map_err(|e| io_status(&e))?.len();
            if offset > len.saturating_add(MAX_WRITE_GAP) {
                return Err(StatusCode::Failure);
            }
            file.seek(SeekFrom::Start(offset))
                .map_err(|e| io_status(&e))?;
            file.write_all(&data).map_err(|e| io_status(&e))
        })
        .await?;
        Ok(ok_status(id))
    }

    async fn close(&mut self, id: u32, handle: String) -> Result<Status, Self::Error> {
        self.handles.remove(&handle);
        Ok(ok_status(id))
    }

    async fn lstat(&mut self, id: u32, path: String) -> Result<Attrs, Self::Error> {
        let resolved = self.resolve(&path).await?;
        let meta = tokio::fs::symlink_metadata(&resolved)
            .await
            .map_err(|e| io_status(&e))?;
        Ok(Attrs {
            id,
            attrs: FileAttributes::from(&meta),
        })
    }

    async fn stat(&mut self, id: u32, path: String) -> Result<Attrs, Self::Error> {
        let resolved = self.resolve(&path).await?;
        let meta = tokio::fs::metadata(&resolved)
            .await
            .map_err(|e| io_status(&e))?;
        Ok(Attrs {
            id,
            attrs: FileAttributes::from(&meta),
        })
    }

    async fn fstat(&mut self, id: u32, handle: String) -> Result<Attrs, Self::Error> {
        let meta = self
            .with_file(&handle, |file| file.metadata().map_err(|e| io_status(&e)))
            .await?;
        Ok(Attrs {
            id,
            attrs: FileAttributes::from(&meta),
        })
    }

    async fn mkdir(
        &mut self,
        id: u32,
        path: String,
        _attrs: FileAttributes,
    ) -> Result<Status, Self::Error> {
        self.deny_if_readonly()?;
        let resolved = self.resolve(&path).await?;
        tokio::fs::create_dir(&resolved)
            .await
            .map_err(|e| io_status(&e))?;
        Ok(ok_status(id))
    }

    async fn rmdir(&mut self, id: u32, path: String) -> Result<Status, Self::Error> {
        self.deny_if_readonly()?;
        let resolved = self.resolve(&path).await?;
        self.not_the_root(&resolved)?;
        tokio::fs::remove_dir(&resolved)
            .await
            .map_err(|e| io_status(&e))?;
        Ok(ok_status(id))
    }

    async fn remove(&mut self, id: u32, filename: String) -> Result<Status, Self::Error> {
        self.deny_if_readonly()?;
        let resolved = self.resolve(&filename).await?;
        tokio::fs::remove_file(&resolved)
            .await
            .map_err(|e| io_status(&e))?;
        Ok(ok_status(id))
    }

    async fn rename(
        &mut self,
        id: u32,
        oldpath: String,
        newpath: String,
    ) -> Result<Status, Self::Error> {
        self.deny_if_readonly()?;
        let from = self.resolve(&oldpath).await?;
        let to = self.resolve(&newpath).await?;
        self.not_the_root(&from)?;
        self.not_the_root(&to)?;
        tokio::fs::rename(&from, &to)
            .await
            .map_err(|e| io_status(&e))?;
        Ok(ok_status(id))
    }

    async fn setstat(
        &mut self,
        id: u32,
        path: String,
        _attrs: FileAttributes,
    ) -> Result<Status, Self::Error> {
        self.deny_if_readonly()?;
        // Jail the path, then accept without applying attributes: chmod /
        // chown semantics are largely meaningless on the Windows hosts this
        // targets, and clients (`sftp put`) issue setstat after upload and
        // expect success. The bytes are already written; ignoring the mode
        // bits is the pragmatic, safe behaviour for a homelab file server.
        let _ = self.resolve(&path).await?;
        Ok(ok_status(id))
    }

    async fn fsetstat(
        &mut self,
        id: u32,
        handle: String,
        _attrs: FileAttributes,
    ) -> Result<Status, Self::Error> {
        self.deny_if_readonly()?;
        if self.handles.contains_key(&handle) {
            Ok(ok_status(id))
        } else {
            Err(StatusCode::Failure)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn handler_for(root: &Path) -> SftpHandler {
        let canonical = std::fs::canonicalize(root).unwrap();
        SftpHandler::new(Arc::new(canonical), false)
    }

    use russh_sftp::server::Handler as _;

    /// S-57 (Gemini, 2026-12-01): `rmdir("/")` and `rename("/", …)` acted
    /// on the served root itself.
    #[tokio::test]
    async fn the_served_root_itself_cannot_be_removed_or_renamed() {
        let dir = tempfile::tempdir().unwrap();
        let mut handler = handler_for(dir.path());
        assert!(handler.rmdir(1, "/".into()).await.is_err(), "rmdir /");
        assert!(
            handler
                .rename(2, "/".into(), "/moved".into())
                .await
                .is_err(),
            "rename / away"
        );
        std::fs::create_dir(dir.path().join("sub")).unwrap();
        assert!(
            handler.rename(3, "/sub".into(), "/".into()).await.is_err(),
            "rename onto /"
        );
        assert!(dir.path().is_dir(), "the root is still there");
    }

    /// S-57: open handles were unbounded, so a client could hold file
    /// descriptors without limit.
    #[tokio::test]
    async fn open_handles_are_capped() {
        let dir = tempfile::tempdir().unwrap();
        let mut handler = handler_for(dir.path());
        for n in 0..MAX_OPEN_HANDLES {
            handler
                .opendir(n as u32, "/".into())
                .await
                .expect("under the cap");
        }
        assert!(
            handler.opendir(0, "/".into()).await.is_err(),
            "over the cap"
        );
    }

    /// S-57: a write could land at any offset, so a tiny write far past the
    /// end grew the file by that much at once.
    #[tokio::test]
    async fn a_write_far_past_the_end_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let mut handler = handler_for(dir.path());
        let flags = OpenFlags::WRITE | OpenFlags::CREATE;
        let h = handler
            .open(1, "/f.bin".into(), flags, FileAttributes::default())
            .await
            .unwrap()
            .handle;
        assert!(handler.write(2, h.clone(), 0, vec![1; 8]).await.is_ok());
        assert!(
            handler.write(3, h.clone(), 4096, vec![2; 8]).await.is_ok(),
            "a small gap"
        );
        let far = 4104 + MAX_WRITE_GAP + 1;
        assert!(
            handler.write(4, h, far, vec![3; 8]).await.is_err(),
            "too far past the end"
        );
        assert!(std::fs::metadata(dir.path().join("f.bin")).unwrap().len() < 1 << 20);
    }

    /// S-57: a directory's whole listing was read into memory at opendir.
    #[tokio::test]
    async fn a_directory_is_listed_in_batches() {
        let dir = tempfile::tempdir().unwrap();
        for n in 0..(READDIR_BATCH + 3) {
            std::fs::write(dir.path().join(format!("f{n}")), b"").unwrap();
        }
        let mut handler = handler_for(dir.path());
        let h = handler.opendir(1, "/".into()).await.unwrap().handle;
        let mut seen = 0;
        while let Ok(name) = handler.readdir(2, h.clone()).await {
            assert!(name.files.len() <= READDIR_BATCH);
            seen += name.files.len();
        }
        assert_eq!(seen, READDIR_BATCH + 3);
    }

    // `resolve` runs its containment check on the blocking pool, so
    // the test needs a runtime.
    #[tokio::test]
    async fn jail_rejects_traversal() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("sub")).unwrap();
        std::fs::write(dir.path().join("sub").join("file.txt"), b"hi").unwrap();
        let handler = handler_for(dir.path());

        // `..` escapes — rejected on every platform.
        for bad in ["../etc/passwd", "/../../etc", "a/../../b"] {
            assert_eq!(
                handler.resolve(bad).await,
                Err(StatusCode::PermissionDenied),
                "traversal `{bad}` must be denied"
            );
        }

        // A Windows drive-absolute path parses as a `Prefix` component only
        // on Windows; gate the assertion so the suite stays green on Linux.
        #[cfg(windows)]
        assert_eq!(
            handler.resolve("C:\\Windows\\System32").await,
            Err(StatusCode::PermissionDenied),
            "absolute drive path must be denied"
        );

        // A legitimate, root-relative path resolves under the served root.
        let ok = handler
            .resolve("/sub/file.txt")
            .await
            .expect("legit path resolves");
        assert!(ok.starts_with(&*handler.root));
        assert!(ok.ends_with("file.txt"));
    }

    #[tokio::test]
    async fn jail_allows_dot_and_root() {
        let dir = tempfile::tempdir().unwrap();
        let handler = handler_for(dir.path());
        // "/" and "." both denote the served root itself.
        assert_eq!(handler.resolve("/").await.unwrap(), *handler.root);
        assert_eq!(handler.resolve(".").await.unwrap(), *handler.root);
        // An in-bounds `..` that stays under root is fine.
        let p = handler.resolve("/a/../b").await.unwrap();
        assert!(p.starts_with(&*handler.root));
        assert!(p.ends_with("b"));
    }
}

#[cfg(test)]
mod blocking_tests {
    /// O-4 (Gemini, 2026-12-01): the SFTP handler ran its file calls on the
    /// async worker. Its path calls are tokio::fs, and a handle's reads,
    /// writes and pages go through the blocking pool.
    #[test]
    fn the_handler_makes_no_blocking_call_on_the_async_worker() {
        let src = include_str!("sftp.rs");
        let start = src
            .find("impl russh_sftp::server::Handler for SftpHandler")
            .unwrap();
        let end = start + src[start..].find("\n}\n").unwrap();
        let handler = &src[start..end];
        for call in [
            "std::fs::metadata(",
            "std::fs::symlink_metadata(",
            "std::fs::create_dir(",
            "std::fs::remove_dir(",
            "std::fs::remove_file(",
            "std::fs::rename(",
            "self.handles.get_mut(",
        ] {
            assert!(!handler.contains(call), "{call}");
        }
    }
}
