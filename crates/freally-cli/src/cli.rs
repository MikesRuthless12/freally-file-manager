//! Clap-derived argument tree.
//!
//! Anything user-facing about the CLI surface lives here. The
//! subcommand variants are paired 1:1 with `commands::*` modules that
//! implement them.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};

/// `freally <SUBCOMMAND>` — top-level entry point.
///
/// Documented exit codes (stable across releases):
///
/// | Code | Meaning                                  |
/// | ---- | ---------------------------------------- |
/// | 0    | success / no-op                          |
/// | 1    | generic error (see `stderr`)             |
/// | 2    | pending actions (`plan` only)            |
/// | 3    | collisions unresolved                    |
/// | 4    | verify failed                            |
/// | 5    | network unreachable                      |
/// | 6    | permission denied                        |
/// | 7    | disk full                                |
/// | 8    | user canceled                            |
/// | 9    | config invalid                           |
#[derive(Parser, Debug)]
#[command(
    name = "freally",
    bin_name = "freally",
    about = "Freally File Manager CLI — byte-exact file copy, sync, verify and audit for CI/CD pipelines.",
    version,
    propagate_version = true,
    after_help = "Exit codes: 0 success, 1 error, 2 pending, 3 collision, 4 verify-fail, 5 net, 6 perm, 7 disk-full, 8 cancel, 9 config."
)]
pub struct Cli {
    #[command(flatten)]
    pub global: GlobalArgs,

    #[command(subcommand)]
    pub command: Cmd,
}

/// Global flags that apply to every subcommand. Threaded through
/// dispatch as a borrowed reference; nothing here mutates engine state
/// directly.
#[derive(Args, Debug, Clone)]
pub struct GlobalArgs {
    /// Emit JSON-Lines on `stdout` instead of human progress text.
    #[arg(long, global = true)]
    pub json: bool,

    /// Suppress progress; only the exit code is meaningful.
    #[arg(long, global = true, conflicts_with = "json")]
    pub quiet: bool,

    /// Disable ANSI colours regardless of `stdout` TTY detection.
    #[arg(long, global = true)]
    pub no_color: bool,

    /// Tracing verbosity for the bundled engine. `error` is quiet,
    /// `trace` is firehose-level.
    #[arg(long, global = true, value_enum, default_value_t = LogLevel::Warn)]
    pub log_level: LogLevel,

    /// Path to a `freally.toml` config override, for `freally config`
    /// (no other command reads it, so elsewhere it is refused). Falls
    /// back to `<config-dir>/Freally/freally.toml` when omitted.
    #[arg(long, global = true, value_name = "PATH")]
    pub config: Option<PathBuf>,

    /// Profile name for routing settings (per-machine vs per-user).
    /// Reserved for the Phase 12 settings router: nothing reads it yet,
    /// so giving it is refused rather than ignored.
    #[arg(long, global = true, value_name = "NAME")]
    pub profile: Option<String>,
}

/// Trace level passed via `--log-level`.
#[derive(Debug, Clone, Copy, ValueEnum, Default)]
pub enum LogLevel {
    Error,
    #[default]
    Warn,
    Info,
    Debug,
    Trace,
}

/// All `freally <…>` subcommands.
#[derive(Subcommand, Debug)]
pub enum Cmd {
    /// Copy one or more sources to a destination.
    Copy(CopyArgs),
    /// Move (rename across volumes) one or more sources to a destination.
    Move(CopyArgs),
    /// Sync two trees (default mode = two-way conflict-aware merge).
    Sync(SyncArgs),
    /// Securely erase a file or tree.
    Shred(ShredArgs),
    /// Hash a file with the chosen algorithm; optionally compare against a sidecar.
    Verify(VerifyArgs),
    /// Print prior-job history from the local SQLite store.
    History(HistoryArgs),
    /// Drop-Stack management (Phase 28).
    Stack(StackArgs),
    /// Cloud-remote management (Phase 32).
    Remote(RemoteArgs),
    /// Mount a virtual filesystem view of an in-flight job (Phase 33).
    Mount(MountArgs),
    /// Audit-log inspection (Phase 34).
    Audit(AuditArgs),
    /// Read a TOML jobspec and report the actions a matching `apply` would take.
    Plan(PlanArgs),
    /// Read a TOML jobspec and execute it. Idempotent — re-runs are no-ops.
    Apply(PlanArgs),
    /// Phase 14d — render a per-OS scheduler stanza from a jobspec
    /// containing a `[schedule]` block. Prints the stanza + the
    /// suggested install path; the user pastes it into their
    /// schtasks / launchd / systemd config.
    Schedule(ScheduleArgs),
    /// Print version metadata.
    Version(VersionArgs),
    /// Get / set / reset values in the persistent settings file.
    Config(ConfigArgs),
    /// Phase 43 — forensic chain-of-custody manifest tooling.
    Provenance(ProvenanceArgs),
    /// Phase 48 — run Freally headless as a WebDAV / HTTP file server
    /// with a Prometheus `/metrics` endpoint.
    Serve(ServeArgs),
    /// Phase 50 — migrate another tool's repository INTO a CDR-0 repo.
    Migrate(MigrateArgs),
    /// Phase 50 — export a CDR-0 repository OUT to another tool's format.
    Export(ExportArgs),
    /// Phase 49n — verify or repair the local chunk repository.
    Repo(RepoArgs),
    /// Phase 50i — manage the repository's access key slots.
    Key(KeyArgs),
    /// Phase 50h — push every snapshot into another repository.
    Replicate(ReplicateArgs),
    /// Emit a shell-completion script for bash / zsh / fish / pwsh.
    Completions(CompletionsArgs),
}

/// `freally migrate <from-tool> <from-repo> <to-cdr-repo>` — Phase 50
/// cross-tool import. Only `cdr` is implemented today; `restic` / `borg`
/// / `kopia` report exactly what a full importer needs.
#[derive(Args, Debug)]
pub struct MigrateArgs {
    /// Source tool / format: `cdr` | `restic` | `borg` | `kopia`.
    pub from: String,
    /// Source repository path.
    pub src: PathBuf,
    /// Destination CDR-0 repository path (created if absent).
    pub dst: PathBuf,
    /// Passphrase for an encrypted source repository (restic). Falls
    /// back to the `RESTIC_PASSWORD` environment variable.
    #[arg(long)]
    pub password: Option<String>,
    /// The CDR repository's own passphrase, when it has one (the
    /// destination of a migrate, the source of an export); falls back
    /// to `FREALLY_REPO_PASSWORD` (Gemini's review, S-34).
    #[arg(long)]
    pub repo_password: Option<String>,
}

/// `freally export <cdr-repo> <to-tool> <to-repo>` — Phase 50 inverse.
#[derive(Args, Debug)]
pub struct ExportArgs {
    /// Source CDR-0 repository path.
    pub src: PathBuf,
    /// Target tool / format: `restic` | `borg` | `kopia`.
    pub to: String,
    /// Destination repository path.
    pub dst: PathBuf,
    /// Passphrase to encrypt the exported repository (restic / borg). Falls
    /// back to the target tool's conventional env var (`RESTIC_PASSWORD` /
    /// `BORG_PASSPHRASE`).
    #[arg(long)]
    pub password: Option<String>,
    /// The CDR repository's own passphrase, when it has one (the
    /// destination of a migrate, the source of an export); falls back
    /// to `FREALLY_REPO_PASSWORD` (Gemini's review, S-34).
    #[arg(long)]
    pub repo_password: Option<String>,
}

/// `freally serve <…>` — Phase 48 headless server mode.
///
/// Example: `freally serve --webdav --bind 127.0.0.1:8080 --root /data
/// --auth bearer --token s3cr3t`.
#[derive(Args, Debug, Clone)]
pub struct ServeArgs {
    /// Expose the root over WebDAV (the default if no protocol is given).
    #[arg(long)]
    pub webdav: bool,
    /// Expose the root over plain HTTP (GET / PUT).
    #[arg(long)]
    pub http: bool,
    /// Expose an S3-compatible object endpoint over the same listener.
    #[arg(long)]
    pub s3: bool,
    /// Expose the root over SFTP (its SSH transport is a follow-up; a
    /// lone `--sftp` currently errors).
    #[arg(long)]
    pub sftp: bool,
    /// Address to bind, e.g. `127.0.0.1:8080`. Port `0` = OS-assigned.
    #[arg(long, default_value = "127.0.0.1:8080", value_name = "ADDR")]
    pub bind: String,
    /// Directory to serve.
    #[arg(long, default_value = ".", value_name = "PATH")]
    pub root: PathBuf,
    /// Refuse write methods — serve the tree read-only.
    #[arg(long)]
    pub readonly: bool,
    /// Require this bearer token on every request (except `/metrics`).
    #[arg(long, value_name = "TOKEN", conflicts_with_all = ["user", "password"])]
    pub token: Option<String>,
    /// HTTP Basic username (requires `--password`).
    #[arg(long, value_name = "USER", requires = "password")]
    pub user: Option<String>,
    /// HTTP Basic password (requires `--user`).
    #[arg(long, value_name = "PASSWORD", requires = "user")]
    pub password: Option<String>,
    /// Export traces to an OTLP HTTP/protobuf collector at this URL, e.g.
    /// `http://localhost:4318/v1/traces` (the full traces path is used
    /// verbatim). Omit to disable trace export.
    #[arg(long, value_name = "URL")]
    pub otel_endpoint: Option<String>,
}

/// `freally provenance <…>` — Phase 43 forensic chain-of-custody.
#[derive(Args, Debug, Clone)]
pub struct ProvenanceArgs {
    #[command(subcommand)]
    pub action: ProvenanceAction,
}

/// Sub-actions for the `provenance` subcommand.
#[derive(Subcommand, Debug, Clone)]
pub enum ProvenanceAction {
    /// Verify a `.freally-provenance.cbor` manifest against the
    /// destination tree. Re-hashes each file at its claimed path,
    /// compares BLAKE3 roots, validates the Merkle root, validates
    /// the ed25519 signature when present, and reports any tampered
    /// or missing files.
    ///
    /// Exit codes:
    ///   - 0: manifest verified clean
    ///   - 4: at least one file tampered, missing, or signature
    ///     invalid (verify-failed bucket)
    ///   - 9: manifest itself unparseable (config-invalid bucket)
    Verify(ProvenanceVerifyArgs),
    /// Generate a fresh ed25519 signing key and write its PKCS#8
    /// PEM to `--out`. The matching public key is printed to
    /// `stdout` (or written next to the private key with a `.pub`
    /// suffix when `--write-public` is supplied).
    Keygen(ProvenanceKeygenArgs),
}

/// `freally provenance verify <MANIFEST>` arguments.
#[derive(Args, Debug, Clone)]
pub struct ProvenanceVerifyArgs {
    /// Path to a `.freally-provenance.cbor` manifest file.
    #[arg(value_name = "MANIFEST")]
    pub manifest: PathBuf,

    /// Optional pinned public key (PEM SPKI). When supplied, the
    /// verify pass treats a manifest signed with a different public
    /// key as a `bad-signature` failure even if the cryptographic
    /// check would otherwise pass.
    #[arg(long, value_name = "PEM")]
    pub trusted_key: Option<PathBuf>,
}

/// `freally provenance keygen --out <PATH>` arguments.
#[derive(Args, Debug, Clone)]
pub struct ProvenanceKeygenArgs {
    /// Where to write the PKCS#8 PEM private key.
    #[arg(long, value_name = "PATH")]
    pub out: PathBuf,

    /// Also write the matching SPKI PEM public key to
    /// `<out>.pub`. Default: print public key to stdout only.
    #[arg(long)]
    pub write_public: bool,
}

/// `copy` and `move` share a flag surface — same `CopyArgs` struct.
#[derive(Args, Debug, Clone)]
pub struct CopyArgs {
    /// One or more source paths. Last positional argument is the destination.
    #[arg(value_name = "PATHS", required = true, num_args = 2..)]
    pub paths: Vec<PathBuf>,

    /// Hash algorithm for post-copy verification. Off by default.
    #[arg(long, value_name = "ALGO")]
    pub verify: Option<String>,

    /// Bandwidth shape, e.g. `10MB/s`. Off by default.
    #[arg(long, value_name = "RATE")]
    pub shape: Option<String>,

    /// If true, refuse to overwrite an existing destination file.
    #[arg(long)]
    pub fail_if_exists: bool,

    /// Follow symlinks instead of cloning them.
    #[arg(long)]
    pub follow_symlinks: bool,
}

#[derive(Args, Debug, Clone)]
pub struct SyncArgs {
    pub left: PathBuf,
    pub right: PathBuf,
    /// Sync mode. Defaults to `two-way`.
    #[arg(long, value_name = "MODE", default_value = "two-way")]
    pub mode: String,
}

#[derive(Args, Debug, Clone)]
pub struct ShredArgs {
    pub path: PathBuf,
    /// Pattern method. Defaults to a single random pass.
    #[arg(long, value_name = "METHOD", default_value = "random-1")]
    pub method: String,
}

#[derive(Args, Debug, Clone)]
pub struct VerifyArgs {
    pub path: PathBuf,
    /// Hash algorithm name (e.g. `blake3`, `sha256`).
    #[arg(long, value_name = "ALGO", default_value = "blake3")]
    pub algo: String,
    /// Optional sidecar file with the expected digest.
    #[arg(long, value_name = "SIDECAR")]
    pub against: Option<PathBuf>,
}

#[derive(Args, Debug, Clone)]
pub struct HistoryArgs {
    /// Substring filter on the job's source path.
    #[arg(long)]
    pub filter: Option<String>,
    /// Maximum rows to emit.
    #[arg(long, default_value_t = 50)]
    pub limit: u32,
}

#[derive(Subcommand, Debug, Clone)]
pub enum StackOp {
    /// Append a path to the current Drop Stack.
    Add { path: PathBuf },
    /// List the current Drop Stack contents.
    List,
    /// Empty the Drop Stack.
    Clear,
    /// Copy every Drop Stack entry to a destination root.
    CopyTo { dst: PathBuf },
}

#[derive(Args, Debug, Clone)]
pub struct StackArgs {
    #[command(subcommand)]
    pub op: StackOp,
}

#[derive(Subcommand, Debug, Clone)]
pub enum RemoteOp {
    /// Register a new remote.
    Add { name: String, url: String },
    /// List configured remotes.
    List,
    /// Remove a configured remote.
    Remove { name: String },
    /// Test connectivity to a remote.
    Test { name: String },
}

#[derive(Args, Debug, Clone)]
pub struct RemoteArgs {
    #[command(subcommand)]
    pub op: RemoteOp,
}

#[derive(Args, Debug, Clone)]
pub struct MountArgs {
    pub mountpoint: PathBuf,
    /// Optional job UUID to mount. Defaults to the most recent job.
    #[arg(long)]
    pub job: Option<String>,
    /// Phase 49m — mount this repository snapshot read-only instead
    /// of a job view. Content is served from the chunk store.
    #[arg(long, value_name = "ID")]
    pub snapshot: Option<u64>,
}

#[derive(Subcommand, Debug, Clone)]
pub enum AuditOp {
    /// Verify the BLAKE3 chain of an audit log file.
    Verify { log_file: PathBuf },
}

#[derive(Args, Debug, Clone)]
pub struct AuditArgs {
    #[command(subcommand)]
    pub op: AuditOp,
}

/// `freally repo verify [--deep] [--snapshot ID]`
/// `freally repo repair [--deep] [--apply]`
#[derive(Subcommand, Debug, Clone)]
pub enum RepoOp {
    /// Check every snapshot. Metadata-only by default.
    Verify {
        /// Re-read and re-hash every chunk, and check each file's
        /// whole-file hash. Much slower; catches silent corruption a
        /// metadata pass cannot see.
        #[arg(long)]
        deep: bool,
        /// Limit the pass to a single snapshot id.
        #[arg(long, value_name = "ID")]
        snapshot: Option<u64>,
    },
    /// Quarantine every damaged snapshot, then reclaim its chunks.
    ///
    /// Dry run unless `--apply`, so an unattended caller cannot delete
    /// snapshots by typo.
    Repair {
        /// Verify deeply before deciding what to quarantine.
        #[arg(long)]
        deep: bool,
        /// Actually remove the damaged snapshots.
        #[arg(long)]
        apply: bool,
    },
}

#[derive(Args, Debug, Clone)]
pub struct RepoArgs {
    #[command(subcommand)]
    pub op: RepoOp,
}

/// `freally key list|add|remove|recovery` — Phase 50i access slots.
///
/// Passphrase arguments fall back to `FREALLY_REPO_PASSWORD` (existing
/// credential) and `FREALLY_NEW_PASSWORD` (slot being created). Prefer
/// the env vars: an argv passphrase is readable by any local process.
#[derive(Subcommand, Debug, Clone)]
pub enum KeyOp {
    /// List key slots (labels + kinds; never secrets).
    List,
    /// Add a password slot so another person or device can open the repo.
    Add {
        /// Label for the new slot ("laptop", "backup-host", …).
        #[arg(long, value_name = "LABEL")]
        label: String,
        /// Password the new slot will unlock with.
        #[arg(long)]
        password: Option<String>,
        /// An existing credential that already grants access.
        #[arg(long)]
        auth: Option<String>,
    },
    /// Revoke one slot. Refused for the last remaining slot, which
    /// would leave the repository permanently unopenable.
    Remove {
        #[arg(long, value_name = "LABEL")]
        label: String,
        /// An existing credential that already grants access (Gemini's
        /// review, S-34: removing a key asked for none).
        #[arg(long)]
        auth: Option<String>,
    },
    /// Mint a recovery key. Printed once — only its verifier is stored,
    /// so it cannot be shown again. Replaces any prior recovery slot.
    Recovery {
        /// An existing credential that already grants access.
        #[arg(long)]
        auth: Option<String>,
    },
}

#[derive(Args, Debug, Clone)]
pub struct KeyArgs {
    #[command(subcommand)]
    pub op: KeyOp,
}

/// `freally replicate <dst> [--src <path>]` — Phase 50h 3-2-1 push.
///
/// Dedup-aware and idempotent: only chunks the destination lacks are
/// transferred, and a re-run copies nothing because snapshots match on
/// a content fingerprint rather than a local id.
#[derive(Args, Debug, Clone)]
pub struct ReplicateArgs {
    /// Destination repository path. Created if it does not exist.
    pub dst: PathBuf,
    /// Source repository. Defaults to this install's own repository
    /// (portable-aware, like `freally repo`).
    #[arg(long, value_name = "PATH")]
    pub src: Option<PathBuf>,
}

#[derive(Args, Debug, Clone)]
pub struct PlanArgs {
    /// Path to the jobspec TOML file.
    #[arg(long, value_name = "PATH", required = true)]
    pub spec: PathBuf,
}

/// `freally schedule --spec <PATH> [--host <linux|macos|windows>]`.
///
/// Defaults `--host` to the current host; the override exists so a
/// user on Linux can still render a Windows schtasks stanza for an
/// offline NAS, etc.
#[derive(Args, Debug, Clone)]
pub struct ScheduleArgs {
    /// Path to the jobspec TOML file. Must declare a `[schedule]`
    /// block; sources + destination must be absolute.
    #[arg(long, value_name = "PATH", required = true)]
    pub spec: PathBuf,

    /// Override the host OS the stanza is rendered for. Defaults to
    /// the current platform.
    #[arg(long, value_enum, value_name = "OS")]
    pub host: Option<ScheduleHostKind>,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum ScheduleHostKind {
    Windows,
    MacOs,
    Linux,
}

#[derive(Args, Debug, Clone)]
pub struct VersionArgs {}

#[derive(Subcommand, Debug, Clone)]
pub enum ConfigOp {
    /// Print a single config key (dotted path, e.g. `transfer.buffer-size-bytes`).
    Get { key: String },
    /// Set a config key. Value is parsed as TOML scalar.
    Set { key: String, value: String },
    /// Reset a key to its default. Pass `--all` to reset everything.
    Reset {
        #[arg(long)]
        all: bool,
        key: Option<String>,
    },
}

#[derive(Args, Debug, Clone)]
pub struct ConfigArgs {
    #[command(subcommand)]
    pub op: ConfigOp,
}

#[derive(Args, Debug, Clone)]
pub struct CompletionsArgs {
    /// Target shell.
    #[arg(value_enum)]
    pub shell: ShellKind,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum ShellKind {
    Bash,
    Zsh,
    Fish,
    /// PowerShell (Windows + cross-platform pwsh).
    PowerShell,
    /// Elvish — included because clap_complete supports it.
    Elvish,
}

impl ShellKind {
    pub(crate) fn as_clap(self) -> clap_complete::Shell {
        match self {
            ShellKind::Bash => clap_complete::Shell::Bash,
            ShellKind::Zsh => clap_complete::Shell::Zsh,
            ShellKind::Fish => clap_complete::Shell::Fish,
            ShellKind::PowerShell => clap_complete::Shell::PowerShell,
            ShellKind::Elvish => clap_complete::Shell::Elvish,
        }
    }
}
