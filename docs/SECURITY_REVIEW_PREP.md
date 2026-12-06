> Rebuilt 2026-12-05 from `docs/SECURITY.md`, `docs/SECURITY_BACKLOG.md`, `docs/reviews/gemini-2026-12-01.md`, `docs/MANUAL-UAC-TEST.md`, `docs/legal-review.md`, `docs/ROADMAP.md`, `QualityAssuranceChecklist.md`, `.semgrep/freally.yml`, `.github/workflows/`, the code under `apps/` and `crates/`, and `git log`; the original was lost on 2026-11-26.

# Security review prep: Freally File Manager

This is what an outside security reviewer needs before reviewing the app: what ships, every place it listens or crosses a process boundary, the threat model the code and the docs state, how secrets are kept, what was already reviewed and fixed, and what is still open.

It says what was checked and fixed. It does not say the app is secure.

**State of the tree:** `main` at `5195974` (2026-12-05), version 1.1.0 (tag `v1.1.0`). The repository is private (`docs/legal-review.md`). The project's own code is AGPL-3.0-only since 2026-12-04.

**History of this file:** it was first written in Phase 38-followup-3 as the prep for an `/ultrareview` run (`QualityAssuranceChecklist.md` § 3: *"read it before kicking off the run so the agents focus on the right sub-phases"*). It was taken out of git tracking on 2026-05-11 (`0e442f5`, with eight other docs) and lost from the disk on 2026-11-26. Its original text is gone; this is a new document.

## 1. Read these first

| File | What it holds |
|---|---|
| `docs/SECURITY.md` | The provenance threat model, the file server's trust boundary (Phase 48), build hardening (17g), the supply-chain gates (17b), "What we will not do". Its first part was lost in the November recovery and is not in git either. |
| `docs/SECURITY_BACKLOG.md` | Phase 17's workstreams (17a–17j), the Phase 42 advisory triage and the `rsa` (Marvin) acceptance. |
| `docs/reviews/gemini-2026-12-01.md` | Gemini's review of 2026-12-01: 72 security findings (S-), 116 bugs (B-), 29 optimizations (O-), each with Claude's verdict and commit. |
| `docs/MANUAL-UAC-TEST.md` | How to watch the elevated retry's consent prompt by hand (`ct_elevate_probe`). |
| `docs/legal-review.md` | The feature register and the history check (no key or secret ever committed). |
| `docs/dependency-audit.md` | `deny.toml`, `cargo audit`, `cargo vet`, the npm side, `THIRD-PARTY-NOTICES.md`. |
| `docs/ROADMAP.md` § 17.5m | The RC mark: part 2 (`/code-review` + `/security-review` over the whole tree) and its slices. |

## 2. What ships

`scripts/third-party-notices.mjs` names the programs a person installs: the app (`freally-ui`), its privileged helper (`freally-helper`) and Explorer's copy handler (`freally-shellext`).

| Program | Source | How it runs |
|---|---|---|
| The app | `apps/freally-ui/` (Tauri 2, Svelte 5 window, Rust back end) | Unprivileged. A release build is a Windows GUI program (`#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` in `src-tauri/src/main.rs`). |
| `freally-helper` | `crates/freally-helper/` | Elevated, only when the user accepts the OS prompt. Bundled as `externalBin` (`binaries/freally-helper`). `#![forbid(unsafe_code)]`. |
| `freally_shellext.dll` | `crates/freally-shellext/` | Loaded inside `explorer.exe`. Windows only. Bundled as a resource with `freally-shell.msix` and `freally-shell.cer` (`tauri.windows.conf.json`). |
| `freally-helper-vss` | `crates/freally-snapshot/src/bin/helper_vss.rs` | Elevated, Windows only. `backends/vss.rs` looks for `freally-helper-vss.exe` beside the app's own exe. Whether the installer bundles it is not stated in `tauri.conf.json` (its `externalBin` names only `freally-helper`). |
| The phone companion | `apps/freally-mobile/` (Vite + Svelte 5 PWA, `peerjs`) | In the phone's browser. Published as a static page under `docs/mobile/`. |
| The `freally` CLI | `crates/freally-cli/` | Not in the installer (`docs/ROADMAP.md` 17.5m) and not in the notices' program list. Its `serve` subcommand is the headless file server. |

**Build hardening** (`docs/SECURITY.md` § 17g, pinned by `tests/smoke/phase_17g_hardening.rs`):
- `[profile.release]`: `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`.
- Linux: full RELRO (`-Wl,-z,relro`, `-Wl,-z,now`) and `-Wl,-z,noexecstack`.
- Windows: the MSVC defaults, ASLR with high entropy and DEP. **Control Flow Guard is not on** (no build sets `-C control-flow-guard`).
- macOS: a position-independent executable and a non-executable stack. **Pointer authentication is not on** (`aarch64-apple-darwin` is plain arm64).
- The Windows installer refuses a downgrade (`"allowDowngrades": false`, S-70).

**Unsafe code:** 21 of the 32 crates under `crates/` carry `#![forbid(unsafe_code)]` at `src/lib.rs`. The 11 that do not: `freally-audit`, `freally-chunk-remote`, `freally-collab`, `freally-history`, `freally-i18n`, `freally-mergeview`, `freally-paste-catch`, `freally-platform`, `freally-settings`, `freally-shellext`, `freally-snapshot`. The Windows FFI (pipe DACLs, final paths, NT ACLs) lives in `freally-platform`.

**Developer-only doors** (the owner's rule: developer tools are his alone):
- The `tauri` dependency is built with the `tray-icon` feature only (no `devtools` feature).
- The crash simulator `bug_report_simulate` does nothing unless the build is a debug build or `FREALLY_DEVTOOLS` is set at launch (`src-tauri/src/bugreport.rs`, test `the_crash_simulator_is_only_for_the_developer`).
- `ct_elevate_probe` builds only with the `elevate-probe` feature (`docs/MANUAL-UAC-TEST.md`).
- The updater's endpoint override is honoured in debug builds only (S-18).

## 3. The attack surface

Paths below are short: `src-tauri/` is `apps/freally-ui/src-tauri/src/`; a bare crate name is under `crates/`.

### 3.1 The window and its IPC commands

- **274 commands.** `src-tauri/` has 274 `#[tauri::command]` functions in 52 files (counted at `5195974`). All 274 are registered in `lib.rs`'s `tauri::generate_handler!`. The largest files: `commands.rs` (64), `repository_commands.rs` (34), `cloud_commands.rs` (12), `mobile_commands.rs` (11), `mergeview_commands.rs` (11), `sync_commands.rs`, `queue_commands.rs` and `backup_commands.rs` (10 each). `apps/freally-ui/scripts/wiring-map.mjs` maps which commands the interface reaches (274 of 274 on 2026-11-18, `docs/ROADMAP.md` 17.5m part 3).
- **Commands to look at first:** `retry_elevated`, `elevate_batch_apply`, `copy_rivals_remove`, `shell_package_set`, `long_paths_enable` (these start elevated work); `sanitize_run`, `sanitize_free_space_trim`, `eject_volume`; `server_start`, `recovery_apply`, `recovery_rotate_token`; `plugin_install_from_url`, `plugin_grant_capability`; `updater_check_now`; `provenance_keygen`, `provenance_import_key`; `update_settings`, `reset_settings`, `load_profile`.
- **The path guard.** `src-tauri/ipc_safety.rs` (Phase 17e): `validate_ipc_path` / `validate_ipc_paths` reject `..`, NUL, empty and lossy (U+FFFD) paths before the engine sees them. It appears in 31 files of `src-tauri/`. `tests/smoke/phase_17e_ipc_audit.rs` walks `commands.rs` for drift. S-49 extended it to sync, mount, cloud, repository and audit commands.
- **Windows and their capabilities** (`src-tauri/../capabilities/`): `default.json` (main: `core:default`, `dialog:default`, `opener:default`, two window-size permissions), `dropstack.json`, `paste-chooser.json` and `splash.json` (each events, its own window and webview only). `build.rs` calls `tauri_build::build()` with no app manifest; the capability files list Tauri's core and plugin permissions only.
- **CSP** (`tauri.conf.json`): `default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data:; connect-src 'self' ipc: http://ipc.localhost`, the site's GitHub Pages origin, `https://api.github.com`, `wss://*.peerjs.com https://*.peerjs.com; frame-src 'none'; object-src 'none'; base-uri 'self'; form-action 'none'`. The RC mark's interface slice (2026-11-18) found no raw HTML (`{@html}`, `innerHTML`) and links from remote text opened only as http(s).

### 3.2 The privileged helper and the VSS helper

- **The one elevated worker.** The app never runs elevated. It spawns `freally-helper` through the OS consent flow (UAC `Start-Process -Verb RunAs`, `pkexec`, `osascript … with administrator privileges`) and speaks line-delimited JSON-RPC to it (`src-tauri/elevate.rs`, `freally-helper/src/rpc.rs`).
- **Requests:** `Hello`, `ProveRoot`, `GrantCapabilities`, `ElevatedRetry { src, dst }`, `InstallShellExtension`, `UninstallShellExtension`, `HardwareErase { device }`, `Shutdown`. **Capabilities:** `Lifecycle`, `ElevatedRetry`, `ShellExtension`, `HardwareErase`.
- **Capability grant (17j):** the effective set is `argv --capabilities= ∩ the GrantCapabilities sent over the pipe`. A capability-bearing request before a grant is `CapabilityDenied`.
- **Windows rendezvous:** a named pipe the app creates before the spawn, exactly `\\.\pipe\freally-helper-<64 hex>` (S-2). Its DACL admits Administrators only, which an unelevated token holds deny-only (S-17, `662fcfc`). The DACL code is `freally-platform/src/secure_pipe.rs`.
- **Linux and macOS rendezvous:** a `127.0.0.1` listener on a kernel-picked port (`elevate.rs`; it replaced a Unix socket that a same-uid process could unlink and rebind). Before it hears a path, the peer must prove it runs as root: protocol v2 `ProveRoot { dir, nonce }`, a nonce written into a fresh 0700 directory of the app's, accepted only as a root-owned regular file (`freally-helper/src/root_proof.rs`, `bfdc94c`).
- **Limits:** request lines capped at 1 MiB (`transport.rs`, S-71); consent tools by full path, 64 KiB handshake lines, 10 s pre-grant steps (S-17, `c351dc5`).
- **The copy itself** (`freally-helper/src/handler.rs`): no link anywhere above either path; each opened handle confirmed (on Windows its final path is the path asked for); the destination emptied only once confirmed; Unix copies made 0600 (S-4).
- **`freally-helper-vss`:** opens only the app's own `\\.\pipe\freally-vss-<id>-in` / `-out` pair, releases only shadow copies it made (S-3), reads requests to 64 KiB (S-71). The VSS work still shells out to PowerShell + WMI by absolute path, with the volume and shadow id validated before interpolation; a COM path is behind the `vss-com` feature, off by default (17i).
- **Manual test:** `docs/MANUAL-UAC-TEST.md`. The helper spawn tests say SKIP outside an elevated run, since the pipe became admin-only (`9ca410a`).

### 3.3 Explorer's copy handler and the instance broker

- `freally-shellext` is a COM in-proc DLL: `IExplorerCommand` verbs ("Copy with…", "Move with…"), a drop hook and a copy interceptor that patches a COM vtable inside `explorer.exe` (`interceptor.rs`, `drop_hook.rs`). Its verbs start the app with `--enqueue <verb> <paths…>`.
- Registration is per-user (HKCU) by default; a flag in the registration helper writes HKLM instead (for the MSI). The user's copy-handler choice is read at each paste from `HKCU\Software\Freally\FileManager\CopyHandler`.
- `src-tauri/explorer_hook.rs` loads the DLL into each Explorer before the first paste: a message hook on one Explorer thread, removed once the DLL pins itself. It runs only while the copy handler is Freally or "ask", and never for a portable copy.
- Memory-safety bugs fixed inside Explorer: B-15 (`read_sz` overflow, `f75c953`), B-16 (`STGMEDIUM` union and `GlobalSize` reads, `042d132`), B-17 (pointer-reuse race, partly: `45cf8bc`), B-18 (atomic vtable stores, `10ee517`).
- **Instance broker** (`src-tauri/instance_broker.rs`, Phase 40): a second `freally-file-manager.exe --enqueue …` finds the running app by a named mutex and hands it the argv over a named pipe, which the first instance re-parses with `cli::parse_args`. Per-user SID pipe name, owner-only DACL, remote clients rejected, first instance, read deadlines on both ends (S-16, `9a3d5a6`).
- `--files-from` and plain transfers (`src-tauri/shell.rs`): links copied as links, verb `copy`|`move` only, a 64 MB manifest cap (S-56).
- **Coming:** TASK-DH1 (open in `docs/ROADMAP.md`) would hand Explorer's Delete to the app as well, through the same DLL.

### 3.4 The file server (`freally-server`, `freally serve`)

- WebDAV, plain HTTP and S3 share one axum listener; SFTP is its own (`freally-server/src/`). Nothing binds until the user runs `freally serve` or starts it in Settings → Server (`server_start`).
- **CLI defaults** (`freally-cli/src/cli.rs`): `--bind 127.0.0.1:8080`, `--root .`. Auth: `--token` (bearer) or `--user`/`--password` (Basic). S3 takes neither: since 2026-12-05 it serves loopback only with no password, refusing a web page's request and any name but this computer's own (the owner's choice; SigV4 is patented). The bearer token is not required on `/metrics`. A lone `--sftp` errors in the CLI (its SSH transport is a follow-up).
- **Boundary** (`docs/SECURITY.md` § Phase 48): a non-loopback bind with no auth prints a warning; credentials compared in constant time; one lexical jail over a canonicalised root for S3 and SFTP (WebDAV uses `dav-server`'s `LocalFs`); `--readonly` enforced server-side; SFTP reads capped at 256 KiB.
- **Since the review:** a key resolving to the root refused (S-7); signed payload hashes and streaming chunk signatures checked (S-21; the signature check itself removed on 2026-12-05, the owner's choice, with the S3 server confined to this computer); a blank secret admits no one and an unknown mode fails closed (S-20); bounded SFTP handles, channels and writes, the root protected (S-57); staging file names unique (B-36).
- **Webhooks and OTLP** go out only where the operator points them (S-22: no redirects, 15 s timeout, redacted Debug).

### 3.5 The recovery web UI (`freally-recovery`)

- A read-only axum + askama page over the history archive, for when the window cannot open.
- Default bind `127.0.0.1`. A non-loopback bind is an opt-in with a warning; then the token is the only factor and the deployer must front it with TLS (`freally-recovery/src/lib.rs`).
- Token: 20 random bytes as 32 Crockford base32 characters, compared in constant time, rotated from Settings. `?t=<token>` answers 303 and sets an HttpOnly, SameSite=Strict cookie (B-37, `7b8cf18`).
- Every response carries CSP, X-Frame-Options, nosniff, no-referrer and no-store; an empty token is refused; pages are bounded (S-58).
- The RC mark's slice (2026-11-18) found its escaping sound, and its file download and Restore doing nothing real (for the owner).

### 3.6 Cloud targets (`freally-cloud`)

- Backends: Azure Blob, OneDrive, Google Drive, Dropbox, WebDAV, SFTP, FTP, local folder (`backend.rs`), mostly through `opendal`; SFTP through `russh`. S3, R2, B2 and GCS are held since 2026-12-05 (the owner's choice: SigV4 is patented): `services-s3` and `services-gcs` are not built, and `deny.toml` bans the signing crates.
- OAuth: device code, and PKCE with a one-connection loopback listener on `127.0.0.1:<auto-port>` (`oauth_pkce.rs`; 8 KiB request line, S-29).
- SFTP host keys: a pin is required before connecting; `known_hosts` port-scoped and `@revoked` honoured (S-28). A Semgrep rule bans an accept-anything host-key branch.
- Cloud offload templates (`offload.rs`): the release is a plain tag, never a path (S-10, partly).

### 3.7 Plugins (`freally-plugin`)

- WebAssembly in `wasmtime` 50 (`cranelift`, `runtime`, `async`; the `wat` parser only in development builds, S-59).
- Per call: CPU fuel, a linear-memory cap (`ResourceLimiter`), a wall-clock budget (default 50 ms, epoch interruption with a 1 ms ticker shared with every handle, S-33). One instance, one memory, at most 4 tables of at most 100,000 entries (S-8).
- A `plugin.toml` manifest and capability grants are checked before each dispatch; undeclared hooks are refused. WASI is not wired: the engine performs the gated I/O itself.
- Install from file or URL. A URL never reaches loopback, private or link-local addresses, by literal, resolved name or redirect (S-19). Downloads and disk reads are capped; a name differing only in case is refused.

### 3.8 The phone companion (`freally-mobile`, `apps/freally-mobile`)

- PeerJS over a WebRTC data channel (DTLS), signalling through PeerJS's free public broker or one the user sets. The broker sees two connection ids and addresses, never a file (`docs/legal-review.md`).
- Pairing: a `cthat-pair://<peer-id>?sas=<seed>` QR and a four-emoji SAS. Phase 38 added a challenge-response (`HMAC-SHA-256` over `phone_pub || nonce || counter` keyed by the X25519 shared secret), identity-swap invalidation and a keep-awake rate limit (`freally-mobile/src/lib.rs`).
- Since the review: a zero shared secret refused, `dispatch()` test-only (S-11); identity kept per connection, no remote panic on bad hex (S-23); a scanned link waits for Continue, Cancel hangs up, a CSP in the PWA (S-24); the live push token never sent to a stub endpoint (S-25, partly).
- **Open:** B-8 (deferred): pairing commit, reconnect and every authenticated command fail end to end; it fails closed. Neither S-23 nor S-24 has been run with a real phone.
- Push: APNs ES256 and FCM RS256 signers (`notify.rs`).

### 3.9 Encryption, provenance, collaboration and the repository

- **`freally-crypt`:** `age` 0.11 destination encryption, optional zstd before it. X25519 recipients by default; an RSA SSH-key recipient reaches the `rsa` crate (see `docs/dependency-audit.md`, RUSTSEC-2023-0071). A Semgrep rule bans falling through to a plaintext copy when the policy fails to build.
- **`freally-provenance`:** BLAKE3 Merkle roots, Bao outboards, Ed25519 signatures, optional RFC 3161 stamps. A stripped signature fails when a key is pinned (S-9); `verify_strict`, sizes checked, a 512 MiB manifest cap, the stamp time bound to the token (S-30). Not authenticated: the source's authenticity, and time without a TSA (`docs/SECURITY.md`).
- **`freally-collab`:** a roster with an admin key. Only the admin removes a member; v2 revocation tokens bind the roster id and the removed key; the admin seed is zeroized (S-32).
- **`freally-chunk`** (backup repository): the passphrase gate uses scrypt with a random salt per slot and a constant-time compare (17.5m). It is an in-app access gate, not encryption: the chunks are not encrypted by it (S-34's verdict). Remove key, migrate, export, replicate and reusing an open repository now ask for it (`97464a4`).
- **Importers** (Borg, restic, Kopia): decompression capped at 256 MiB, KDF work capped, a 100M-visit walk budget, Borg chunk ids checked (S-36).

### 3.10 Secure delete and drive sanitize (`freally-secure-delete`)

- Shredding opens regular files only, without following links, and checks the opened handle's identity (S-6). No app command calls the shredder today (17.5m part 3, question 3 for the owner); TASK-DH1 plans it.
- Sanitize (`sanitize_commands.rs`, helpers in `linux_helper.rs`, `macos_helper.rs`, `windows_helper.rs`, `opal.rs`): the system disk is refused on Windows, Linux and macOS, failing closed (S-50); tools from fixed system folders, device nodes only (S-43); an NVMe sanitize waited for until its log says it ended (24 h cap); OPAL encoder bounds are `assert!` in every build (S-72). The RC mark's slice of 2026-11-19 found sanitize and TRIM on Windows to be stubs that refuse; `windows_helper.rs`'s header still calls its body a stub.

### 3.11 Files from elsewhere that the app parses

| Input | Where | Bounds added |
|---|---|---|
| MP4, audio, images, PSD, PDF | `freally-mergeview` | S-42: MP4 samples held to the file size; `image::Limits` 16384 px / 512 MiB; audio ≤ 1 h at 48 kHz; PDF ≤ 256 MiB / 20,000 pages |
| Video thumbnails | a user-installed FFmpeg | S-41: `protocol_whitelist file`, clamped seek, the probe checks it is an ffmpeg |
| Other tools' backups | `freally-chunk/src/migrate/` | S-36 |
| Provenance manifests | `freally-provenance` | S-9, S-30 |
| Settings profiles, file lists, jobspecs | `freally-settings`, `src-tauri/` | S-40, S-56, S-64 |
| Audit logs (export) | `freally-audit` | S-31: Syslog, LEEF and CSV escaping |

### 3.12 Outbound network

`docs/SECURITY.md`: no telemetry, no network calls during a normal copy, no auto-update without consent. What can go out, each when the user sets it up: cloud backends, webhooks, OTLP traces (`--otel-endpoint`), APNs/FCM pushes, a TSA, plugin downloads, the PeerJS broker, and the updater (`tauri-plugin-updater`: `latest.json` from the project's GitHub releases, `dangerousInsecureTransportProtocol: false`, an update's signature checked against the public key in `tauri.conf.json`). No release is published (`docs/legal-review.md`: five drafts), so the updater finds nothing today.

## 4. The threat model, as the sources state it

**In scope:**
- **An unelevated process in the user's session** trying to ride the elevated helper: the reason the helper's pipe admits Administrators only (S-17) and the Unix peer must prove root.
- **A same-user process reading argv:** the reason capabilities are granted over the pipe, not trusted from argv (17j). Secrets on the CLI's argv are still open (S-39).
- **Another account on the same machine:** the recovery token (its stated purpose), the Unix root proof, the instance broker's per-user pipe.
- **Another machine:** an SMB pipe name passed to the helper (S-2), LAN clients of the file server and the recovery page.
- **Hostile content:** crafted media, archives, manifests, S3 keys, plugin modules, file lists (section 3.11).
- **Hostile or redirected endpoints:** plugin URLs (S-19), webhooks (S-22), the updater override (S-18).
- **Paths:** traversal, NUL, symlink and junction races at every boundary (17a, 17c, 17e, S-4, S-26, S-27, S-35, S-37, S-47, S-62).

**Accepted, with the reason recorded:**
- The same user's own folders are not a boundary: the shell-extension DLL cached in `%LOCALAPPDATA%` (S-15, DLL half disagreed).
- `rsa` timing (RUSTSEC-2023-0071): RSA runs only locally on the user's own keys (`docs/SECURITY_BACKLOG.md`).
- `/metrics` is open on the server: counters only (S-20, disagreed).
- Webhooks and cloud or TSA endpoints may name the local network; only plugin URLs refuse it (the owner's call, S-19, S-22, S-49).
- `xtask stage-helper` is a developer tool; its PFX is a per-machine self-signed key made outside the repository (S-51, disagreed).

**Out of scope** (`docs/SECURITY.md`): a compromised signing host; BLAKE3 collisions; the source's authenticity in provenance manifests.

## 5. How secrets are stored

| Secret | Where it lives | Source |
|---|---|---|
| Cloud backend secrets | The OS keychain (`keyring`), service `freally-cloud/<backend-name>`, account `freally-cloud`. A portable install uses `credentials.age` instead: `age`-encrypted under a user passphrase, 0600 on Unix; on Windows the portable folder's inherited ACL governs. | `freally-cloud/src/credentials.rs` |
| Provenance signing key (app) | Normal install: an owner-only file under `%APPDATA%` (the profile's ACL). Portable: inside `credentials.age`; the old plain file is overwritten and removed by the app; a locked vault means no key is used. | S-48, `fce86f7` |
| Provenance key from `freally provenance keygen` | A PKCS#8 PEM written `create_new`, 0600. | S-39, `b7ccdc4` |
| APNs `.p8` key, FCM service account, recovery token, server bearer token and Basic password, webhook URLs, Pushover token and user | **`settings.toml`, in plain text.** `Settings::strip_secrets` blanks them in an exported profile; loading a profile keeps this machine's. | S-12, `2239b61` |
| Recovery token | 20 random bytes, constant-time compare; also an HttpOnly, SameSite=Strict cookie. | `freally-recovery` |
| Repository passphrase | scrypt key file, a random salt per slot, the last slot never removable; written beside and renamed over. | 17.5m |
| Team (collab) secret | Shown once, never stored. | 17.5m |
| Collab admin seed | Zeroized. | S-32 |
| Server credentials on the CLI | On argv (`--token`, `--password`). | S-39, open |
| Secrets in logs | The audit layer drops fields named `body`, `bytes`, `chunk`, `password`, `passphrase`, `secret`, `token`, `api_key`, `api-key`. Bug reports scrub the home path and user name in every spelling. | 17f, S-55 |
| Secrets in the interface | Settings and the repository wizard clear secrets on close; the Pushover token is a password field. | S-67 |
| Keys in git | None ever committed: the history scan's seven hits are `BEGIN … PRIVATE KEY` strings in doc comments and a dummy test key. | `docs/legal-review.md` |

## 6. What was already reviewed

| When | What | Where it is recorded |
|---|---|---|
| Phase 17a, b, c, e, f, g | Path traversal and NUL at every boundary; `cargo audit` and `cargo vet`; no-follow opens; the IPC argument audit; log scrubbing; binary hardening. Each has a smoke test under `tests/smoke/phase_17*`. | `docs/SECURITY_BACKLOG.md` |
| Phase 17d / 17j (2026-04-25, `7b3ef75`) | The privileged helper and its capability grant. | `docs/SECURITY_BACKLOG.md`, `freally-helper` |
| Phase 38 | The phone's replay, identity-swap and keep-awake defences. | `freally-mobile/src/lib.rs` |
| Phase 42 (2026-04-26, `c84611c`) | Advisory triage; the `rsa` acceptance re-checked. | `docs/SECURITY_BACKLOG.md` |
| 2026-04-29 (`ac5e8d5`, `d822309`) | Post-review hardening passes, phases 38–40 and 42–43. | `git log` |
| Phase 46.7 | The plugin sandbox's security audit. | `freally-plugin/src/lib.rs` |
| 2026-11-18/19 | The RC mark's part 2, in slices by the session: the helper, the forensic chain, the IPC gate, every whole-file read, every program started, every PowerShell string; then sync, the engine, the server, the recovery page, cloud, restore, the interface, the shell extension, the platform engines, `freally-mount`, sanitize, `freally serve`. Part 2 is **not ticked**. | `docs/ROADMAP.md` 17.5m |
| 2026-12-01 | Gemini's review (read-only, through the Antigravity CLI), each finding checked in the code by Claude before acting. | `docs/reviews/gemini-2026-12-01.md` |
| Every push to `main`, weekly | CodeQL, `security-extended`, Rust and JavaScript/TypeScript, `build-mode: none` (cron `23 4 * * 1`). | `.github/workflows/codeql.yml` |

### 6.1 Gemini's security findings (S-1 … S-72)

12 critical, 39 high, 18 medium, 3 low. Verdicts: 55 marked fixed (some with a part left), 15 partly agreed and fixed, 1 partly agreed with the rest the owner's call (S-34, since done), 1 disagreed (S-51). Every fix landed with a test watched failing first, unless its line says why not. `git log --oneline --grep "Gemini's review, S-"` lists 74 commits; four batch commits (`b4ecf2d`, `d52c085`, `55e5638`, `9728fe6`) carry the rest.

Paths: `st/` = `apps/freally-ui/src-tauri/`, `ui/` = `apps/freally-ui/src/`; others under `crates/`.

| ID | Sev | Where | Commit(s) | Fix | Left open or noted |
|---|---|---|---|---|---|
| S-1 | crit | `st/src/shell_package.rs` | `b4ecf2d` | Elevated certutil and reg run from System32 by full path; PowerShell quoting doubles the curly quotes too | The shell package certificate's thumbprint is not pinned |
| S-2 | crit | `freally-helper/src/bin/helper.rs` | `b4ecf2d` | The helper opens only `\\.\pipe\freally-helper-<64 hex>`; a bare name, an SMB pipe or a Unix path is refused | |
| S-3 | crit | `freally-snapshot/src/bin/helper_vss.rs` | `b4ecf2d` | The VSS helper opens only the app's own pipe pair; releases only shadows it made | |
| S-4 | crit | `freally-helper/src/handler.rs` | `c158edd` | No link anywhere on either path; each handle confirmed; Unix copies 0600 | `openat2` / `O_NOFOLLOW_ANY` on Unix not done (no machine to test) |
| S-5 | crit | `freally-core/src/safety.rs` | `d52c085` | libc's `O_NOFOLLOW` on Linux (aarch64 0x8000) | Windows half disagreed: the unfollowed reparse open is the protection |
| S-6 | crit | `freally-secure-delete/src/engine.rs` | `d52c085` | Shred: regular files only, no-follow open, handle identity check | |
| S-7 | crit | `freally-server/src/s3.rs` | `b4ecf2d` | An S3 key resolving to the root is refused | |
| S-8 | crit | `freally-plugin/src/handle.rs` | `d52c085` | 1 instance, 1 memory, ≤ 4 tables of ≤ 100,000 entries | |
| S-9 | crit | `freally-provenance/src/verify.rs` | `b4ecf2d` | A stripped signature fails when a key is pinned | |
| S-10 | crit | `freally-cloud/src/offload.rs` | `43efe32` | The offload release is a plain tag or the build's own | Per-format escaping of backend fields |
| S-11 | crit | `freally-mobile/src/server.rs` | `b4ecf2d` | Zero secret refused; malformed stored key drops the pairing; `dispatch()` test-only | The PWA's identity and DTLS binding |
| S-12 | crit | `freally-settings/src/lib.rs` | `2239b61` | A profile export carries no secret | Keychain storage; `settings.toml` mode on Unix |
| S-13 | high | `st/src/rival_handlers.rs` | `60f7638` | Elevated handler removal trusts only HKLM's classes | |
| S-14 | high | `st/src/lib.rs` | `a5a2e6f` | Elevated self-runs dispatched first in `run()` | No red test (process start-up) |
| S-15 | high | `st/src/explorer_hook.rs` | `51077b5` | Linux autostart `Exec` quoted as the spec reads it | DLL half disagreed (same-user folder); Linux path not compiled here |
| S-16 | high | `st/src/instance_broker.rs` | `9a3d5a6` | Per-user pipe, owner-only DACL, remote rejected, read deadlines | No nonce or timestamp replay guard (per-session HMAC) |
| S-17 | high | `st/src/elevate.rs` | `662fcfc`, `c351dc5`, `bfdc94c` (+`379ce7b`, `9ca410a`) | Admin-only pipe; full-path consent tools; bounded handshake; root proof on Linux/macOS | Not run with pkexec or on a Mac |
| S-18 | high | `st/src/commands.rs` | `55e5638` | Updater endpoint override in debug builds only | |
| S-19 | high | `st/src/plugin_commands.rs` | `513b0b1`, `3a8abe3`, `133147e` | Capped downloads; no state before install; no private addresses; case-only names refused | Grants survive an update with the same capabilities (left for the owner) |
| S-20 | high | `st/src/server_commands.rs` | `693701a` | A blank secret admits no one; unknown mode fails closed | `/metrics` disagreed; blank root and LAN bind need UI strings |
| S-21 | high | `freally-server/src/s3.rs` | `718a452`, `62cb329` | Payload hashes held; staging folder not an object; chunk signatures verified | |
| S-22 | high | `freally-server/src/webhook.rs` | `19e74c2` | Host-only `url_host`, redacted Debug, 15 s timeout, no redirects | Local targets allowed (the owner's call) |
| S-23 | high | `ui/lib/mobile-transport.ts` | `d9f88a4` | Identity per connection; non-hex key refused without a panic | Not run with a real phone |
| S-24 | high | `apps/freally-mobile/src/views/Pairing.svelte` | `8522fe6` | No zero-click dial; Cancel hangs up; token leaves the address; PWA CSP | Not run with a real phone |
| S-25 | high | `freally-mobile/src/notify.rs` | `cf1d07c` | The live token never goes to a stub endpoint | Stub target in shipped builds; token validation; zeroized Debug |
| S-26 | high | `freally-core/src/collision.rs` | `9728fe6` | A rename name must be one plain file name | |
| S-27 | high | `freally-core/src/engine.rs` | `dcb94a0` | Tree files follow links only when the tree does | `dest_jail_root` has no caller |
| S-28 | high | `freally-cloud/src/sftp.rs` | `7118425` | A key never sent as a password; port-scoped `known_hosts`; `@revoked` | |
| S-29 | high | `freally-cloud/src/oauth_pkce.rs` | `55e5638` | 8 KiB request line; byte-wise URL decoding | |
| S-30 | high | `freally-provenance/src/verify.rs` | `b1f0740`, `1a85080` | A failed signature hashes nothing; strict signatures; size and read caps; stamp time bound | Declined: in-app CMS chain checks, refusing http TSAs |
| S-31 | high | `freally-audit/src/lib.rs` | `236c3c5` | No field can forge another entry or field | WORM `EPERM` read as success |
| S-32 | high | `freally-collab/src/lib.rs` | `25d4557`, `b60deca` | Admin-only removal; strict signatures; v2 revocation tokens; seed zeroized | |
| S-33 | high | `freally-plugin/src/host.rs` | `b9d6086` | Handles keep the wall-time ticker; bounds checked before allocation | |
| S-34 | high | `freally-chunk/src/keyfile.rs` | `60d2f5d`, `97464a4` (+`544d7f9`) | A zero-slot key file stays locked; key actions ask for the passphrase | The gate does not encrypt the chunks |
| S-35 | high | `freally-chunk/src/repository.rs` | `685799c` | Restore never through a link; keep-both never overwrites | |
| S-36 | high | `freally-chunk/src/migrate/borg.rs` | `231d65f`, `ff90d1d` | Decompression and KDF caps; walk budget; Kopia follows no links; Borg ids checked | |
| S-37 | high | `freally-sync/src/engine.rs` | `0e62f3c` | Host label cleaned; `refuse_links` fails closed | |
| S-38 | high | `freally-cli/src/schedule.rs` | `19cbe92` (+`872e5cf`) | `.bat` refuses cmd metacharacters; systemd's own quoting | Partly disagreed: newlines already refused |
| S-39 | high | `freally-cli/src/cli.rs` | `b7ccdc4` | The CLI's private key written new and 0600 | Secrets on argv |
| S-40 | high | `freally-settings/src/profiles.rs` | `55e5638` | `:` and invalid or control characters refused in profile names | |
| S-41 | high | `freally-mergeview/src/ffmpeg.rs` | `f26b16b` | Local files only, a sane seek, only an ffmpeg runs | `handoff::write_set` has no caller |
| S-42 | high | `freally-mergeview/src/video.rs` | `5578edd`, `78b6c4f` | MP4, image, audio and PDF bounds | The `psd` crate panics on a layer with no red channel (upstream) |
| S-43 | high | `freally-secure-delete/src/linux_helper.rs` | `30df609`, `c8c4236` | Tools by full path; device nodes only; NVMe sanitize waited for | Not tested on a real NVMe drive |
| S-44 | high | `freally-snapshot/src/backends/zfs.rs` | `9728fe6` | `/sbin/zfs` and `--` | |
| S-45 | high | `st/src/clipboard.rs` | `55e5638` | `GlobalSize >= 4` before the read | No red test (clipboard) |
| S-46 | high | `st/src/eject.rs` | `0e62f3c` | System drive refused; `--` for eject | `DRIVE_REMOVABLE` / `CM_Request_Device_Eject` not done |
| S-47 | high | `st/src/undo_commands.rs` | `0ad27df` | Filename doctor stays under the root; undo uses `symlink_metadata` | |
| S-48 | high | `st/src/provenance_commands.rs` | `fce86f7` (+`8805dfd`) | A portable key lives in the vault; the plain file is wiped | Normal install keeps the owner-only file |
| S-49 | high | `st/src/sync_commands.rs` | `0af3ccb`, `8e1b47d` | The path guard on sync, mount, cloud, repository and audit; secret stored first; pins kept | Cloud and TSA endpoints may name the LAN |
| S-50 | high | `ui/lib/components/SanitizeTab.svelte` | `c1dc866`, `f7593c9`, `e17cc84` | Confirmation per drive; empty model refused; system disk refused | macOS compiled only |
| S-51 | high | `xtask/src/sidecar.rs` | none | Disagreed: developer tool, no secret committed | |
| S-52 | med | `st/src/system_copy.rs` | `36ad5ad` | Only absolute paths reach osascript | `--` left out (no Mac to verify) |
| S-53 | med | `st/src/runas.rs` | `a188826` | `CommandLineToArgvW` quoting; control characters refused | |
| S-54 | med | `st/src/commands.rs` | `a2ad9e2` | Windows tools from Windows' own folders | |
| S-55 | med | `st/src/bugreport.rs` | `f856bad` | Home path and user name scrubbed in every spelling; crash files capped | |
| S-56 | med | `st/src/shell.rs` | `b2a52a3` | Links never followed; verb checked; manifest bounded | |
| S-57 | med | `freally-server/src/sftp.rs` | `e7e7d29` | Bounded handles, channels and writes; root protected; digest compare | |
| S-58 | med | `freally-recovery/src/server.rs` | `1d65250` | Security headers; no empty token; bounded queries | |
| S-59 | med | `freally-plugin/src/host.rs` | `537b0fe` | Bounded reads; no WAT parser shipped; safe scopes; declared hooks only | Manifest-before-compile order kept |
| S-60 | med | `freally-cloud/src/backend.rs` | `1126d93` | Azure name checked; no SFTP `..`; owner-only temp files; redacted Debug | |
| S-61 | med | `freally-mount/src/fuse_backend.rs` | `4fe1b8e` | No placeholder store at a fixed temp path | WinFsp body not compiled here |
| S-62 | med | `freally-watch/src/watcher.rs` | `eb57f25` | Every path of an event checked against the root | |
| S-63 | med | `freally-platform/src/autostart.rs` | `2dcac69` | XDG `Exec=` escaping; control characters refused | |
| S-64 | med | `st/src/failed_commands.rs` | `acfdd9d` | CSV formula guard; signing key read capped | |
| S-65 | med | `st/src/repository_commands.rs` | `1a41f72` | Prune by the engine's clock, never the page's | |
| S-66 | med | `st/src/mobile_commands.rs` | `d9a8343` | QR override removed; a broker address takes no path | |
| S-67 | med | `ui/lib/components/SettingsModal.svelte` | `02e876a` | Secrets cleared on close; Pushover token hidden | |
| S-68 | med | `ui/lib/components/LibraryDrawer.svelte` | `ec49a5b` | Ask before 9 actions that cannot be undone | |
| S-69 | med | `st/src/elevate_batch.rs` | `780944f` | Grant recorded only after consent; retries written back | No Requested/Denied event types |
| S-70 | low | `st/tauri.conf.json` | `0ccb409` | `allowDowngrades` false | |
| S-71 | low | `freally-helper/src/transport.rs` | `4871ec2` | Request lines capped (1 MiB, VSS 64 KiB) | |
| S-72 | low | `freally-secure-delete/src/opal.rs` | `9e98bdc` | OPAL bounds asserted in every build | |

## 7. Open items

From the review and the roadmap, as of 2026-12-05:

- **Phone authentication (B-8, deferred):** the authenticated path fails closed end to end; it needs the protocol built across the desktop's secret store, per-connection `SessionAuth` and the PWA, verified with a phone. S-11's PWA identity and DTLS binding wait with it.
- **Secrets in `settings.toml`** in plain text (S-12) and on the CLI's argv (S-39).
- **The shell package certificate** is trusted machine-wide without a pinned thumbprint (S-1).
- **WORM audit logs:** `EPERM` / "Access denied" still read as already applied (S-31).
- **Push:** a stub target in shipped builds, token and project-ID validation, zeroized redacted Debug (S-25).
- **Cloud offload:** per-format escaping of backend fields (S-10).
- **The server:** a blank root and an unauthenticated LAN bind need interface strings (S-20).
- **Untested on real hardware or systems:** a real phone (S-23, S-24), `pkexec` and macOS (S-17), a real NVMe drive (S-43), macOS sanitize (S-50, compiled only), `openat2` on Unix (S-4).
- **`freally-mount`:** the WinFsp and FUSE backends are not compiled into the shipped build. If WinFsp is ever built, its security descriptor `D:P(A;;GR;;;WD)` (`freally-mount/src/winfsp_backend.rs`) lets every account on the machine read the user's snapshots (17.5m, 2026-11-19).
- **The CLI's five stubs:** `freally sync`, `shred`, `stack`, `remote` and `audit verify` print "staged" and exit with an error; `mount --job` and non-copy `apply` kinds are staged too (`freally-cli/src/commands/`).
- **VSS:** still PowerShell + WMI; the COM path waits behind `vss-com` (17i).
- **Control Flow Guard and pointer authentication** are not on (17g).
- **B-17** (shell extension): the interceptor's `PENDING` has no creation hook to evict at.
- **The RC mark's part 2** (whole-tree `/code-review` + `/security-review`) is not ticked.
- **TASK-DH1** (Explorer's Delete handed to the app, secure delete by default) will widen the shell extension's reach when built.

## 8. Tools in the repository

- **CodeQL:** section 6.
- **Semgrep rules** (`.semgrep/freally.yml`), each a bug that once reached `main`: `freally-i18n-missing-args` (TS/JS), `freally-http-method-denylist` (`freally-server`), `freally-walkdir-root-links`, `freally-crypto-error-swallowed`, `freally-host-key-fail-open` (`freally-cloud`, `freally-server`). No workflow or script under `.github/` or `scripts/` runs them; `.mcp.json` configures a Semgrep server for Claude Code.
- **Smoke tests:** `tests/smoke/phase_17_security.rs`, `phase_17b_supply_chain.rs`, `phase_17c_symlink_race.rs`, `phase_17d_helper.rs`, `phase_17d_spawn.rs`, `phase_17e_ipc_audit.rs`, `phase_17f_logging_scrub.rs`, `phase_17g_hardening.rs`, `phase_39_recovery.rs`, `phase_48_server.rs`, `phase_16_package.rs`.
- **Supply chain:** `cargo deny`, `cargo audit`, `cargo vet`, the notices gate: see `docs/dependency-audit.md`.
- **The legal gate:** `scripts/check-legal-flags.mjs` refuses a release while the register holds a flag (`ci:local` and `release.yml`).

## 9. Where the docs and the code disagree

A reviewer should trust the code. Found while writing this file:

- `docs/MANUAL-UAC-TEST.md` and `elevate.rs`'s module comment describe a Unix socket and a pipe open to "the current user + Administrators". The code uses a loopback port with the root proof, and an Administrators-only pipe (S-17).
- `docs/SECURITY.md` calls RFC 3161 timestamping deferred (`TsaFeatureDisabled`). Commit `45436c8` (2026-11-18) says the request is real now.
- `docs/SECURITY.md` says `provenance keygen` enforces no access mode. Since `b7ccdc4` it writes the key `create_new` and 0600.
- `docs/SECURITY_BACKLOG.md` lists 17d (the helper) under "Deferred (open)", though the helper ships; its 17g entry says Control Flow Guard and PAC are automatic, which `docs/SECURITY.md` corrects (they are not on).
- S-42's verdict says the `psd` panic is recorded in `docs/SECURITY_BACKLOG.md`; it is not there.
- `docs/ROADMAP.md` (2026-11-19) says `freally serve`'s `--bind` is required; `cli.rs` defaults it to `127.0.0.1:8080`.
- `codeql.yml`'s comment calls the repository public; `docs/legal-review.md` says it is private.
