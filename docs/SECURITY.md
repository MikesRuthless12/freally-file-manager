
⟦RECOVERY: 36864 bytes of this file could not be recovered here⟧
kle_root` = BLAKE3 over the per-file roots after
  sorting by `rel_path`). Editing the manifest (renaming a file,
  swapping a digest) re-computes to a different root and
  invalidates the ed25519 signature.
- **Authorship via ed25519.** When a signing key is configured, the
  manifest carries a 64-byte detached signature over the
  signing-bytes view (CBOR re-encode with `signature` + `timestamp`
  cleared). Verifiers either pin the public key
  (`--trusted-key <PEM>` on the CLI) or trust on first use against
  the embedded `public_key`.

### What the manifest does NOT authenticate

- **Source-side authenticity.** The manifest proves the destination
  bytes match what was hashed; it does NOT prove the source bytes
  were genuine. A signing key the user controls can stamp anything
  the engine copies.
- **Time of copy** (without an RFC 3161 timestamp). The `started_at`
  / `finished_at` fields on the manifest come from the host's
  wall-clock and are trivially forgeable. Combined with a TSA
  timestamp (deferred — see below), the manifest establishes "this
  content existed in this form at this point in time"; without one,
  the temporal claim is system-clock-only and unverifiable.

### Key-handling rules

- **Private keys never leave the caller's keyring.** The engine sees
  only an `ed25519_dalek::SigningKey` instance the caller threaded
  through `SinkConfig::signing_key`. The sink's
  `signing_key_to_pem` / `_from_pem` helpers exist so the UI's
  Settings → Provenance panel can hand keys to the OS keyring
  without the caller learning curve25519 — the keyring is the
  durable store of record.
- **Public keys are out-of-band.** Distribution is the user's
  responsibility (publish on a key server, hand-share, embed in a
  build, etc.). The manifest carries the public key inline so a
  verifier without out-of-band trust can still confirm the manifest
  is internally consistent (TOFU mode); pinning a `--trusted-key`
  promotes that to authenticated mode.
- **`freally provenance keygen --out <PATH>` writes a PKCS#8 PEM
  private key** with no passphrase by default. Users running on
  shared machines should chmod the file to user-only or store it
  in a passphrase-protected keyring instead. The keygen command
  does not enforce any access mode; that's deferred to a future
  hardening pass.

### Deferred RFC 3161 timestamping

The Phase 43 spec referenced an `rfc3161-client` crate that does
not exist on crates.io. Rather than introduce a half-working
bespoke ASN.1 encoder this build wires the manifest schema for
timestamps (`Rfc3161Token { tsa_url, token_der, stamped_at }`) but
classifies the request path as `TsaFeatureDisabled` even with the
opt-in `tsa` Cargo feature enabled. Manifests carry
`timestamp = None` until a follow-up phase wires the actual TSA
HTTP client; the verify pass treats absent timestamps as a clean
state and reports `signature` integrity alone.

When the TSA path lands:

- `https://freetsa.org/tsr` is the documented default (free,
  publicly trusted, opt-in via the Settings → Provenance "Default
  TSA URL" field). Other RFC 3161 services work unchanged.
- The TSA call is the only non-loopback network operation Copy
  That makes during a provenance-enabled copy. It must be opt-in
  per `SinkConfig::tsa_url` — never on by default for jobs whose
  user has not explicitly typed a URL.
- The TSA receives a hash of the manifest's signing-bytes view
  (BLAKE3 of the same bytes ed25519 signs). The TSA learns nothing
  about the file paths, sizes, or contents.

### Threat model — what attacks are out of scope

- **Compromised signing host.** If the attacker gets root on the
  signing machine they can stamp anything; the manifest proves
  bytes matched the digest, not authenticity of those bytes against
  an external truth. Use a hardware-backed key (YubiKey, TPM-bound)
  if the threat surface includes signing-host compromise.
- **Manifest collision attacks.** BLAKE3 is preimage-resistant at
  128-bit security; finding two different file sets whose Merkle
  roots collide is computationally infeasible. We don't claim
  256-bit collision resistance — that's the BLAKE3 spec's claim,
  not an engineering guarantee.
- **Bao verified-streaming proof tampering.** When a Bao outboard
  is present in a `FileRecord`, an attacker who modifies one chunk
  of the destination must also produce a forged outboard whose
  per-chunk hashes match the new bytes AND whose tree root matches
  the original `blake3_root`. This is equivalent to a BLAKE3
  collision. We don't gate verification on the outboard today —
  the verify pass re-hashes the full file rather than running a
  partial-byte-range proof, so the outboard is currently a future-
  proofing artefact for partial-content attestation use cases.

## Phase 48 — server mode + observability (`freally serve`)

Phase 48 turns Freally into an opt-in headless file server (WebDAV /
HTTP / S3 / SFTP) over a single `--root` directory. Every protocol is
off until the operator runs `freally serve` (or starts the server from
Settings → Server); nothing binds a socket by default. The trust-boundary
deltas:

- **Non-loopback + no-auth is loud.** `exposes_unauthenticated()` is the
  single shared predicate (`!addr.is_loopback() && AuthMode::None`), used
  by both the CLI and the library so they agree on the condition. A server
  bound to a non-loopback address with no authentication prints a startup
  WARNING naming the address and whether access is read-only or
  read/write, and telling the operator to pass `--token` or
  `--user`/`--password`. This mirrors the Phase 39 recovery-UI
  non-loopback warning.
- **Constant-time credential checks everywhere.** Bearer tokens and
  HTTP-Basic user/password are compared with `subtle::ConstantTimeEq`
  (`ct_eq`) on every request across the WebDAV/HTTP, SFTP, and S3 paths,
  so a 401-loop attacker cannot recover a credential byte-by-byte by
  timing.
- **S3: this computer's own programs only, no password** (since
  2026-12-05, the owner's choice: AWS Signature V4 request signing is
  patented, Amazon's US 11,356,457, so the SigV4 check was removed;
  `docs/legal-review.md`). `serve()` refuses S3 with any password or token,
  or on any address but loopback (`s3_refusal`, `ServerError::Bind`), and
  `authorize` refuses a request a web page made (`Origin` or
  `Sec-Fetch-Site`) or one addressed to a name other than this computer's
  own, so a site open in the browser can neither post at it nor read it
  through DNS rebinding. A client's signed chunk framing is read past,
  never checked. Every other process of the person's own on this PC can use
  it, as with any loopback server without a password.
- **WebDAV/HTTP with no password on loopback: this computer's name only**
  (since 2026-12-06, found by the closeout's review of 2026-12-05). A
  request addressed to any name but `localhost` or a loopback address is
  refused (`addressed_to_this_computer`, shared `names_this_computer`), so
  a web page can't read the served folder through DNS rebinding. A browser
  is a rightful client here, so `Origin` is not refused as on S3. A server
  with a password, or one put on the network (warned at its start), keeps
  every name.
- **One lexical path jail, shared by S3 and SFTP.** WebDAV/HTTP inherit
  `dav-server`'s own `LocalFs` jail; S3 and SFTP each implement their own.
  Both canonicalise `--root` at startup — a root that cannot be
  canonicalised is a hard bind error, never a silently-unjailed server —
  then resolve every request path *lexically* against that canonical root:
  `.` is skipped, `..` pops a level but never above the root, and an
  absolute path, a `..` escape, or a Windows drive/UNC prefix is refused.
  No request path is resolved through the filesystem and the resolver
  never follows symlinks, so neither a crafted key nor a symlink planted
  under the root can climb out. The S3 object key is percent-decoded
  *before* it enters this jail.
- **Read-only is enforced server-side.** `--readonly` (or the GUI toggle)
  makes every mutating method fail before touching disk: WebDAV write
  verbs return `403`, S3 PUT/DELETE are refused, and the SFTP handler's
  `deny_if_readonly()` gate rejects open-for-write / setstat / remove /
  rename / mkdir / rmdir.
- **Bounded SFTP reads.** A single SFTP read is capped at 256 KiB
  (`MAX_READ_LEN`), so a hostile `len = u32::MAX` request cannot force a
  multi-gigabyte buffer allocation.
- **The GUI server has no extra reach.** The Settings → Server panel
  persists its config through the normal `settings.toml` path and drives
  the same `serve()` over `server_start` / `server_stop` / `server_status`
  IPC — it opens no socket the CLI wouldn't and runs unprivileged like the
  rest of the UI. The panel also persists webhook destinations and an
  OpenTelemetry endpoint, but a GUI-started server does not yet deliver
  those webhooks or export those traces (`serve()`'s `ServerConfig`
  carries neither field); live delivery/export remains the CLI's
  `--otel-endpoint` + `WebhookSink::deliver` path.
- **OpenTelemetry export is opt-in and outbound-only-on-demand.** Traces
  ship only when the operator passes `--otel-endpoint`, over OTLP/HTTP to
  exactly that URL; a failed exporter build is logged and the server still
  starts. No telemetry is emitted otherwise — consistent with the "we do
  not phone home" rule below.

## Phase 17g — build hardening (shipped)

Every release binary (the app, the `freally` CLI and the elevated helper) is built with:

- **`[profile.release]`** (workspace `Cargo.toml`): `lto = "fat"` and `codegen-units = 1`, so the optimizer prunes unreachable code paths across crates (fewer gadgets), and `panic = "abort"`, so a panic inside an `unsafe` block can't be caught and resumed: no `_Unwind_*` frames in a release build.
- **Linux linker flags** (each crate's `build.rs`): full RELRO (`-Wl,-z,relro` with `-Wl,-z,now`, so the GOT is read-only after start-up and every symbol is bound before `main`) and a non-executable stack (`-Wl,-z,noexecstack`).
- **Windows:** the MSVC linker's defaults, ASLR with high entropy (`/DYNAMICBASE`, `/HIGHENTROPYVA`) and DEP (`/NXCOMPAT`). Control Flow Guard is **not** on: rustc emits it only with `-C control-flow-guard`, which no build sets yet (each `build.rs` says so).
- **macOS:** Apple's linker defaults, a position-independent executable and a non-executable stack. Pointer authentication is not on: `aarch64-apple-darwin` is plain arm64, not arm64e (each `build.rs` says so).

`tests/smoke/phase_17g_hardening.rs` pins the profile, the three build scripts' flags and this section.

## Phase 17b — supply chain (live)

- **`cargo audit` runs on every push** (the hosted `cargo-audit` job, and `ci:local` where it is installed): any RustSec vulnerability in `Cargo.lock` fails the run. The few exceptions, each with its reason, are kept in three places that must agree: `deny.toml`'s `[advisories] ignore`, the job's `--ignore` flags in `.github/workflows/ci.yml`, and `auditIgnores` in `scripts/ci-local.mjs` (`tests/smoke/phase_17b_supply_chain.rs` holds all three together). cargo-deny's advisories, licences, bans and sources run beside it.
- **`cargo vet` runs on every push**, non-blocking there (`continue-on-error`) while the backlog of unaudited versions is audited, and **blocking at a tagged release** (`release.yml`'s cargo-vet gate). The trust imports are in `supply-chain/config.toml`. A version is vetted by an audit, never by a blanket exemption.

## What we will not do

- Telemetry. The app does not phone home. Any future opt-in telemetry will
  be disabled by default and clearly disclosed in Settings.
- Network calls during normal copy operations.
- Auto-update without explicit user consent (Phase 15 will be opt-in by
  default for the install action; checking is on by default but throttled
  to once per 24 h).
