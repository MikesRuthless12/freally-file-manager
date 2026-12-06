> Rebuilt 2026-12-05 from the workspace (`Cargo.toml`, `rust-toolchain.toml`, every crate's `Cargo.toml`, `xtask/src/`, `apps/freally-ui/package.json`, its `scripts/` and `src/`), `scripts/ci-local.mjs`, `.github/workflows/*.yml`, `docker/`, `docs/ROADMAP.md` (step 17.5a and its fleet sections), `README.md`, `docs/ARCHITECTURE.md`, `docs/SECURITY.md`, `docs/legal-review.md` and the commits named below; the original was lost on 2026-11-26.

# Freally File Manager — Developer Guide

How the repository is laid out, how to build it, how to test it, which gates hold it, and the rules every change follows. The version is 1.1.0 (`[workspace.package]` in `Cargo.toml`). The licence is AGPL-3.0-only (`LICENSE`); code from others is not merged until a contributor licence agreement exists (`CONTRIBUTING.md`).

Where this guide and the code disagree, the code is right: fix this guide.

## Contents

1. The workspace
2. The toolchain
3. Building
4. Running the tests
5. The local CI (`ci:local`)
6. The local Linux runner (`ci:linux`)
7. The hosted CI
8. `xtask`
9. The kits synced from Freally Bugs
10. Languages
11. The docs site
12. The legal gate, the notices and the supply chain
13. The Freally family look
14. House rules

---

## 1. The workspace

A Cargo workspace (resolver 2, edition 2024) of 34 members: 32 crates under `crates/`, `xtask`, and the app shell `apps/freally-ui/src-tauri`. Every crate sets `publish = false`.

### 1.1 The crates

| Crate | What it is (from its `Cargo.toml`) |
|---|---|
| `freally-core` | The async byte-exact copy engine: copy, move, tree walk, queue |
| `freally-hash` | Verification hashes: CRC32, MD5, SHA-1, SHA-256, SHA-512, xxHash3, BLAKE3 |
| `freally-secure-delete` | Multi-pass secure deletion (DoD, Gutmann, Schneier, NIST 800-88) |
| `freally-history` | SQLite history of copies, moves and deletes |
| `freally-platform` | OS fast paths (`CopyFileExW`, `copyfile`, `copy_file_range`, reflink) and shell hooks |
| `freally-shellext` | The Windows COM in-process shell extension (`IExplorerCommand`); a `cdylib`, `freally_shellext.dll` |
| `freally-paste-catch` | Catches a paste in Finder (macOS) or an X11 Linux file manager, so Freally does the copy |
| `freally-i18n` | A placeholder for a shared Fluent loader; the translations live in `locales/` and the app shell |
| `freally-settings` | Preferences and named profiles |
| `freally-snapshot` | Snapshot source (VSS, ZFS, Btrfs, APFS) for reading locked files |
| `freally-journal` | The crash and reboot resume journal (redb) |
| `freally-shape` | Bandwidth shaping (GCRA token bucket, time-of-day schedule, auto-throttle) |
| `freally-sync` | Two-way folder sync with vector-clock conflict detection |
| `freally-watch` | The live mirror's watcher (atomic saves, lock files, debounce, FSEvents and `ReadDirectoryChangesW` edge cases) |
| `freally-chunk` | Content-defined chunk store (FastCDC, BLAKE3, redb index, pack files) |
| `freally-chunk-remote` | Remote and cached blob backends for the chunk store |
| `freally-power` | Battery, metered network, presentation, fullscreen and thermal probes, and their policy |
| `freally-cloud` | Cloud backends over OpenDAL, credentials in the OS keychain |
| `freally-mount` | The chunk store and history archive as a read-only filesystem (FUSE; WinFsp on Windows) |
| `freally-audit` | Audit log export (CSV, JSON Lines, Syslog RFC 5424, CEF, LEEF) with a rolling chain hash; WORM |
| `freally-crypt` | Destination encryption (`age`) and on-the-fly zstd compression |
| `freally-collab` | End-to-end encrypted collaboration |
| `freally-mergeview` | Three-way merge previews for non-text files |
| `freally-cli` | The `freally` command-line program (`[[bin]] freally`) |
| `freally-helper` | The privileged helper (`[[bin]] freally-helper`): the elevated paths the window never touches, over JSON-RPC on a per-launch pipe or socket |
| `freally-mobile` | The desktop side of the phone companion (PeerJS pairing, push signers, pairing records) |
| `freally-recovery` | The browser recovery page: a loopback HTTP server (axum) with bearer-token auth |
| `freally-perceptual` | Perceptual-hash visual dedup (pure Rust, no model weights) |
| `freally-provenance` | Chain-of-custody manifests, BLAKE3 streaming, Ed25519 signing |
| `freally-plugin` | The sandboxed WASM plugin runtime for post-copy hooks |
| `freally-diag` | "Why is this slow?" diagnostics: throughput sampling and a bottleneck classifier |
| `freally-server` | Server mode: WebDAV and the HTTP/S3 file surface, Prometheus `/metrics` |

### 1.2 Everything else

| Path | What it holds |
|---|---|
| `apps/freally-ui/` | The window: Svelte 5, TypeScript, Vite (`src/`); its other windows (`dropstack.html`, `paste-chooser.html`, `splash.html`); Playwright specs (`e2e/`); unit tests (`tests/unit/`); its scripts (`scripts/`); the sample plugins (`plugins/`) |
| `apps/freally-ui/src-tauri/` | The Tauri 2 shell: crate `freally-ui`, program `freally-file-manager` (`default-run`), library `freally_ui_lib`; `tauri.conf.json` and `tauri.windows.conf.json` |
| `apps/freally-mobile/` | The phone companion, a PWA (Vite and Svelte 5). Its built bundle is published at `docs/mobile/`. Its native shell, `src-tauri/` (crate `freally-mobile-app`), is deliberately not a workspace member: it needs Xcode or the Android SDK |
| `xtask/` | Workspace automation (§ 8) |
| `cdr-py/` | A pure-Python reader for the CDR-0 repository format (`docs/spec/CDR-0.md`), dual MIT/Apache-2.0 |
| `locales/<code>/freally.ftl` | The 18 Fluent locale files (§ 10) |
| `tests/smoke/` | The per-phase smoke tests (Rust, and `.sh` / `.ps1` wrappers); `tests/smoke/nautilus/` (the GNOME Files runtime check) |
| `tests/fixtures/` | Other backup tools' repositories (borg, kopia, restic) for the portability tests |
| `packaging/` | winget, Chocolatey, Homebrew cask, Flatpak, AUR, the Finder Sync extension, macOS Services, and the Linux file managers' hooks (KDE, Nautilus, Nemo, Thunar, `freally.desktop`) |
| `docker/linux-parity/` | The local Linux runner (§ 6) |
| `docker/linux-e2e/` | The Linux copy handler driven end to end in the container (§ 6.2) |
| `scripts/` | The root scripts: `ci-local.mjs`, the docs site's, the legal gate, the notices, `build-updater-manifest.sh`, the bench `.ps1` scripts, and older one-off locale-key scripts (`add_*.sh`, `phase2*_insert_*_keys.py`) |
| `docs/` | The docs site (§ 11), `spec/`, `legal-review.md`, `bug-fixes.md`, `SECURITY.md`, `ARCHITECTURE.md`, `BENCHMARKS*.md`, `MANUAL-UAC-TEST.md` and the planning docs |
| `supply-chain/` | `cargo vet`'s config, audits and imports |
| `deny.toml` | `cargo deny`'s licences, bans, sources and advisories |
| `.semgrep/freally.yml` | Semgrep rules |
| `mutants.toml` | `cargo-mutants`' configuration: run it against one module you changed, never the whole workspace |

---

## 2. The toolchain

- **Rust 1.97.1**, pinned exactly in `rust-toolchain.toml`, with `rustfmt` and `clippy` and four targets: `x86_64-pc-windows-msvc`, `x86_64-apple-darwin`, `aarch64-apple-darwin`, `x86_64-unknown-linux-gnu`. The workspace says `rust-version = "1.97"`. The file explains the pin: on `stable`, a new release swaps the compiler under every build and a new clippy turns `-D warnings` red with no change of yours. Bump it on purpose, as its own change. (The README's stack table still says MSRV 1.85; the workspace is right.)
- **Node 20 and pnpm 10**, as the workflows install them (`actions/setup-node` 20, `pnpm/action-setup` 10). The containers run `corepack prepare pnpm@10.34.5 --activate`: the pnpm the lockfile was made with. A newer Corepack pnpm refused the frozen lockfile (`docker/linux-e2e/run.sh`).
- **No root `package.json`.** The root scripts run with plain `node`; `pnpm` runs inside `apps/freally-ui` (and `apps/freally-mobile`).
- **Tauri's prerequisites for your OS.** On Linux the workflows install `libwebkit2gtk-4.1-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`, `libssl-dev`, `libxdo-dev` and `patchelf`.
- **Windows: the Windows SDK.** Staging the helper on Windows also packs and signs the Windows 11 menu package with `makeappx` and `signtool`; without the SDK, `xtask stage-helper` stops with *"the Windows SDK (makeappx, signtool) was not found"*.
- **Used when installed:** `cargo-deny`, `cargo-audit`, `cargo-vet` (the workflows pin 0.10.2), `cargo-mutants`. For `cdr-py`: Python 3 with `cbor2` and `pytest`.

---

## 3. Building

### 3.1 Stage the helper first

Tauri checks `bundle.externalBin` (`binaries/freally-helper`) inside the `freally-ui` build script. So every cargo command that builds the app crate (`build`, `clippy`, `test`, `tauri build`, even with `--no-bundle`) fails with *"resource path ... does not exist"* until the helper is staged:

```sh
cargo run -p xtask -- stage-helper --target <triple>
```

- `--target` is required, never guessed: the Intel macOS build is cross-compiled on an Apple Silicon runner, and a guess would stage the wrong binary there (`xtask/src/sidecar.rs`).
- Your host's triple is the `host:` line of `rustc -vV`.
- It builds `freally-helper` in release for that triple and puts it at `apps/freally-ui/src-tauri/binaries/freally-helper-<triple>[.exe]`. `binaries/` is git-ignored and made again on every build.
- On Windows it also stages `freally_shellext.dll` and the Windows 11 menu package, `freally-shell.msix`, with its certificate `freally-shell.cer`. `tauri.windows.conf.json` bundles all three. How the package is signed is in `docs/SIGNING_UPGRADE.md`.

### 3.2 The workspace

```sh
cargo build --all
```

The dev profile keeps line tables only (`debug = "line-tables-only"`) and gives third-party crates no debug info at all. The CI and `ci:local` set `CARGO_INCREMENTAL=0`.

### 3.3 The app, debug

```sh
cd apps/freally-ui
pnpm install --frozen-lockfile
pnpm tauri build --debug --no-bundle   # what the CI and ci:local compile
pnpm tauri build --debug               # a debug build with its installers
```

The window alone: `pnpm dev` (Vite; `tauri.conf.json`'s `devUrl` is `http://localhost:1420` and its `beforeDevCommand` is `pnpm dev`), `pnpm build`, and `pnpm check` (svelte-check).

### 3.4 The app, release

| Command (in `apps/freally-ui` unless said) | What it makes |
|---|---|
| `pnpm tauri build` | The release app and its installers for this OS (`bundle.targets`: msi, nsis, app, dmg, appimage, deb, rpm) |
| `pnpm tauri build --target x86_64-pc-windows-msvc --no-bundle` | The release program only: what the app leg builds |
| `cargo run -p xtask --release -- release [--bundles …] [--target …] [--dry-run]` (repo root) | The free-first packaging path on this machine. Bundles default to `msi,nsis` on Windows, `app,dmg` on macOS, `deb,rpm,appimage` on Linux; macOS gets the ad-hoc signature |

- **The release profile** (`Cargo.toml`): `lto = "fat"`, `codegen-units = 1`, `strip = "symbols"`, `panic = "abort"`. `docs/SECURITY.md` § *Phase 17g* has the linker flags each platform adds.
- **A release link is long and heavy.** Batch your fixes and build once. Before any release build, follow `docs/RELEASE_CHECKLIST.md` § 1: 200 GB free on C:, and the RAM floor.
- **Updater signing.** With `createUpdaterArtifacts: true`, `tauri build` signs the updater bundle with `TAURI_SIGNING_PRIVATE_KEY`. Without that key a local build ends with the updater-signing error after the installers are made (`docs/SIGNING_UPGRADE.md`).
- **Where it lands.** Cargo builds into the workspace's `target/`, never `src-tauri/target/`. With `--target <triple>`, the bundles are under `target/<triple>/release/bundle/` and the program is `target/<triple>/release/freally-file-manager.exe` (`apps/freally-ui/scripts/lib/app.mjs`).
- **`CARGO_TARGET_DIR`** moves all of it:
  - `xtask stage-helper` honours it (`resolve_target_dir` in `sidecar.rs`);
  - the app leg's `--own-target` builds into `target/e2e-build` (`FM_E2E_TARGET_DIR`, passed on as `CARGO_TARGET_DIR`), so it never overwrites a release the owner is running;
  - the Docker runners build into a `/target` named volume, so a Linux build never touches the Windows `target/`.
- **No console.** `src-tauri/src/main.rs` has `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`: the release program is a Windows GUI program.

### 3.5 Building it yourself

No installer is published anywhere (`docs/RELEASE_CHECKLIST.md`). Anyone who wants the app builds it from the source:

```sh
cargo run -p xtask -- stage-helper --target <your triple>
cd apps/freally-ui
pnpm install --frozen-lockfile
pnpm tauri build
```

### 3.6 The phone companion

```sh
cd apps/freally-mobile
pnpm install
pnpm dev      # http://localhost:5173
pnpm build    # svelte-check, then vite build into dist/
```

Its native shell (`apps/freally-mobile/src-tauri/README.md`) is built apart, with the mobile toolchains.

---

## 4. Running the tests

### 4.1 Rust

- **Everything:** `cargo test --workspace`. It runs every crate's tests, the doctests, and every smoke test registered as a `[[test]]`. It is deliberately not `cargo-nextest`: nextest cannot build the `freally-ui` test targets (*"can't find crate for `freally_ui_lib`"*) and skips doctests (`scripts/ci-local.mjs`).
- **One crate:** `cargo test -p freally-history`.
- **One smoke test:** `cargo test -p freally-core --test phase_01_core_copy -- --nocapture`. The README's *Building* section lists one command per phase.
- **The helper's handshake:** `cargo test -p freally-helper --features spawn-tests --test phase_17d_spawn`. It spawns the real helper, not elevated, over the pipe or socket. Since S-17 the pipe is admin-only, so outside an elevated run these tests say SKIP (`9ca410a`). The consent prompt itself is a manual test: `docs/MANUAL-UAC-TEST.md` (`cargo build -p freally-ui --example ct_elevate_probe --features elevate-probe`).
- **Phase 18, end to end:** `cargo test -p freally-ui --test phase_18_e2e -- --nocapture`. `FREALLY_PHASE18_FULL=1` (with `--release`) scales it to 10 000 files. Wrappers: `tests/smoke/phase_18_e2e_linux.sh`, `phase_18_e2e_mac.sh`, `phase_18_e2e_win.ps1`, each with `--full`.
- **Benchmarks:**
  - `cargo bench -p freally-core --bench copy_bench` (Criterion, full size);
  - `cargo run -p xtask --release -- bench-ci` (CI-scaled);
  - `cargo run -p xtask --release -- bench-vs [--secure-cleanup]` (against the copiers found on `PATH`);
  - `pnpm bench:app` in `apps/freally-ui` (`scripts/bench-app.mjs`): the same tree copied by Robocopy, the bare engine and the release app. `--min-ratio` fails the run when the app falls behind the engine. `docs/BENCHMARKS.md` says which figure is the engine's and which the app's.

**Adding a smoke test.** Put it in `tests/smoke/phase_<NN>_<name>.rs`. Register it in the crate that owns the code, with a path back to that folder:

```toml
# crates/freally-core/Cargo.toml
[[test]]
name = "phase_01_core_copy"
path = "../../tests/smoke/phase_01_core_copy.rs"
```

The app's own are registered in `apps/freally-ui/src-tauri/Cargo.toml` with `../../../tests/smoke/…`. A test that writes outside its temporary folder writes only where the person running it says (the cross-volume test, `3c26445`), never to the owner's own folders or drives.

### 4.2 The window: unit tests and the browser leg

In `apps/freally-ui`:

| Command | What it runs |
|---|---|
| `pnpm test:unit` | Vitest in jsdom, `tests/unit/*.test.ts` |
| `pnpm check` | svelte-check |
| `pnpm test:e2e` | Playwright against Vite with a mocked bridge (a `window.__TAURI_INTERNALS__` shim). It starts its own Vite on port 1442 (`FREALLY_E2E_PORT`), so it never tests another fleet app's dev server on 1420. It skips `e2e/app/`, `e2e/explorer/` and `e2e/webkit/` |
| `pnpm test:e2e:ui`, `pnpm test:e2e:list` | The same suite, interactive or listed |

### 4.3 The app leg: the release app, end to end

`pnpm test:e2e:app` (`scripts/e2e-app.mjs`, `playwright.app.config.ts`, specs in `e2e/app/`) drives the app a user runs: its WebView2 window and its real bridge, over the Chrome DevTools Protocol.

1. It builds the release app (`pnpm tauri build --target <triple> --no-bundle`), unless `--no-build` names one already built.
2. It lays out fixture trees in a scratch folder, never the user's files.
3. It starts the app with `--portable` from a copy of its own, so every store (settings, history, the resume journal) and the WebView2 profile live in the scratch folder. The DevTools port (`--remote-debugging-port` in `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`) and `FREALLY_DEVTOOLS=1` are set in that one process's environment only.
4. It runs the specs, then checks the coverage list against the run.
5. It closes the app whatever happened, and exits with the run's status.

Its flags: `node scripts/e2e-app.mjs [--no-build] [--own-target] [--exe <path>] [--guided-test] [-- playwright args]`.

| Flag | What it does |
|---|---|
| `--no-build` | Use the release app already built |
| `--own-target` | Build into `target/e2e-build`, beside a release the owner is running |
| `--exe <path>` | Drive that program |
| `--guided-test` | Run the owner's guided pass instead of the specs (§ 4.5) |
| `-- <playwright args>` | Re-run the red specs alone: `-- 26-job-menu.spec.ts` or `-- --grep "@job\.menu"`. A partial run keeps `10-when-done.spec.ts` (a fresh profile's *When done* is Exit, which would close the app after the first copy) |

**Its rules:**
- Windows only: WebView2 speaks CDP, WKWebView and WebKitGTK do not. Elsewhere it prints SKIPPED, with why.
- It takes the screen and the real mouse, so it runs alone, never inside `ci:local`.
- It refuses to start while any other File Manager runs: they share the one-instance lock, the paste pipe and Explorer's entries (`162b8fd`). It waits while `target/screen-hold-leg` exists.
- **The fixture** (`e2e/app/fixtures.ts`) answers every OS dialog at the IPC level, so none reaches the desktop.
- **The guard** fails a test on a console error, an uncaught exception, an unhandled rejection, a failed bridge call, an error toast or a recorded crash.
- **The sweep** works every control of a feature and reads each change back. **The inventory** fails the run on any control no test worked.
- **Coverage:** `e2e/app/coverage.json` lists every feature (its spec carries a test tagged `@<id>`) and, in `notDriven`, every bridge command no test drives, each with its reason. `pnpm check:app-coverage` (`scripts/check-app-coverage.mjs`, also `--report` and `--webkit`) holds it against the specs and against every command `src-tauri/src/lib.rs` registers. `scripts/app-coverage-from-run.mjs` fills each feature's commands from a whole run's ledger.
- ⛔ **Every change to a feature changes its spec in the same commit.** A task that adds or changes a feature adds or updates its app-leg spec (and its benchmark, where speed matters) and its coverage entry, and is not done without them (roadmap 17.5k, the Definition of Done).

**Other release-app tools** (in `apps/freally-ui/scripts/`):
- `node scripts/explorer-pass.mjs [--no-build]`: the default copy handler on the real Windows Explorer. It sets aside, and puts back, the app's profile, `HKCU\Software\Freally`, the Explorer entries and the start-with-Windows entry.
- `node scripts/idle-probe.mjs [--wait=<s>]`: every running animation and every `requestAnimationFrame` caller while the window sits idle.
- `node scripts/wiring-map.mjs [--json]`: every registered command traced to the interface that calls it (the RC mark's wiring check).

### 4.4 The WebKit leg

macOS (WKWebView) and Linux (WebKitGTK) run the window in WebKit, which the app leg never reaches. `playwright.webkit.config.ts` and `e2e/webkit/features.spec.ts` give every coverage feature one short test, tagged `@<id>`:
- on the release build of the interface (`vite build` into `target/e2e-webkit/dist`, served on port 1443, `FREALLY_WEBKIT_PORT`), with the mocked bridge;
- one worker, every wait ×6 (`FREALLY_WEBKIT_STRETCH`), because WebKit draws in software in the container;
- fast: the whole leg in a minute or two. A run of 30 to 45 minutes is wrong, not slow.

It runs in the Linux container at the RC marks (`RUN_WEBKIT=1`, § 6), or wherever Playwright's WebKit is installed: `pnpm exec playwright test -c playwright.webkit.config.ts`. A red test alone: `--grep "@copy\.drop"`.

### 4.5 The owner's guided pass

`pnpm test:guided` (`node scripts/e2e-app.mjs --no-build --guided-test`) walks the open rows of `Live-To-Do-List.md`'s §1 on the release window. The app sets each step up and shows it; the owner watches, and OK moves on.
- The steps are read from that private list when the pass starts (`scripts/guided/steps.mjs`), never copied into the repository.
- How a step is shown is in `e2e/guided/setups.json`.
- His answers go to `private/guided-results.json` (git-ignored), and the list is brought up to them after each answer (`scripts/guided/answers.mjs`). A pass that stops resumes where it stopped.

It runs at the `v1.0.0` RC closeout only (`docs/RELEASE_CHECKLIST.md` § 5).

### 4.6 Python

```sh
pip install cbor2 pytest
pytest cdr-py/
```

---

## 5. The local CI (`ci:local`)

`scripts/ci-local.mjs` runs on this machine the checks `.github/workflows/ci.yml` runs, and more.

```sh
node scripts/ci-local.mjs [--rust-only] [--ui-only] [--install] [--only=<gate>,…]
```

- `--rust-only` skips the window's and the site's gates; `--ui-only` skips the Rust and the site's gates. The legal and notices gates run in both.
- `--install` adds `pnpm install --frozen-lockfile` first.
- `--only=<gate>,…` runs only the gates whose name holds one of those words, so the red ones re-run by themselves.
- It never stops at the first red: every gate runs, one summary is printed, and it exits non-zero if a required gate failed.

### 5.1 The gates

Everything that compiles runs **one at a time**: two cargo builds against one `target/` only block on its lock, and stopping them is how the fingerprint cache gets poisoned. What takes no build lock runs **alongside**, its output captured and printed after the chain.

| # | Gate | Command | Lane |
|---|---|---|---|
| 1 | legal: no open flag | `node scripts/check-legal-flags.mjs` | chain |
| 2 | legal: gate test | `node --test scripts/check-legal-flags.test.mjs` | chain |
| 3 | notices: every dependency credited | `node scripts/third-party-notices.mjs --check` | chain |
| 4 | notices: tests | `node --test scripts/third-party-notices.test.mjs` | chain |
| 5 | rust: stage helper sidecar | `cargo run -p xtask -- stage-helper --target <host>` | chain |
| 6 | rust: fmt | `cargo fmt --all -- --check` | chain |
| 7 | rust: i18n-lint | `cargo run -p xtask -- i18n-lint` | chain |
| 8 | rust: overlay-lint | `cargo run -p xtask -- overlay-lint` | chain |
| 9 | rust: clippy | `cargo clippy --workspace --all-targets -- -D warnings` | chain |
| 10 | rust: test | `cargo test --workspace` | chain |
| 11 | rust: spawn smoke | `cargo test -p freally-helper --features spawn-tests --test phase_17d_spawn` | chain |
| 12 | ui: pnpm install | `pnpm install --frozen-lockfile` (only with `--install`) | chain |
| 13 | ui: tauri build | `pnpm tauri build --debug --no-bundle` | chain |
| 14 | rust: cargo-deny | `cargo deny check` (when installed) | alongside |
| 15 | rust: cargo-audit | `cargo audit --ignore …` (when installed) | alongside |
| 16 | rust: cargo-vet | `cargo vet --locked` (when installed; a red one only warns) | alongside |
| 17 | ui: unit tests | `pnpm test:unit` | alongside |
| 18 | ui: UI kit | `node scripts/check-ui-kit.mjs` | alongside |
| 19 | ui: cursor kit | `node scripts/check-cursor-kit.mjs` | alongside |
| 20 | ui: plot kit | `node scripts/check-plot-kit.mjs` | alongside |
| 21 | ui: eula kit | `node scripts/check-eula-kit.mjs` | alongside |
| 22 | ui: intro kit | `node scripts/check-intro-kit.mjs` | alongside |
| 23 | ui: family art | `node scripts/family-art.mjs --check` | alongside |
| 24 | site: generated parts | `node scripts/build-docs-site.mjs --check` | alongside |
| 25 | site: no downloads | `node scripts/check-no-downloads.mjs` | alongside |
| 26 | site: tests | `node --test scripts/site.test.mjs` | alongside |

**Not in `ci:local`:** the hosted `nautilus-runtime` job (it needs the Ubuntu 20.04 container's GNOME Files typelib); `pnpm check`; the browser leg (`pnpm test:e2e`); the app leg, which always runs alone.

### 5.2 Reporting a run, gate by gate

Every gate prints one line the moment it ends: `✓ pass  <name>  <secs>s` or `✗ FAIL  <name>  <secs>s` (in the summary, a red optional gate is `! warn`). In every Freally app, every run is reported this way:

1. Write the run's output to `C:\Users\miken\.claude\ci-logs\Freally File Manager\ci-local-<full|only>-YYYYMMDD-HHMM.log` (`app-leg-…` for the app leg, `ci-linux-…` for the Linux runner).
2. Beside the backgrounded run, `node C:\Users\miken\.claude\ci-gates.mjs watch <log>` gives each gate as it ends, and the next gate with its time on the last comparable run (full against full, `--only` against `--only`).
3. At the end, `node C:\Users\miken\.claude\ci-gates.mjs report <log>`: *N of M gates green*, the red named, the skipped said, and the total against the last comparable run.
4. Fix every red gate (a bug with a test watched failing first), then re-run **only the red gates**: `--only=clippy,test`. Run the whole thing again only when a fix changed the app's own code.

**Before starting a run on this PC:** at most two CI runs at once across every session (`powershell -NoProfile -File C:\Users\miken\.claude\ci-slots.ps1`, `-Wait` to wait for a slot), and never one that takes free memory under 4 GB (the global `CLAUDE.md`).

### 5.3 The audit's exceptions, kept in three places

`cargo audit`'s ignored advisories live in `deny.toml` (`[advisories] ignore`), in `ci.yml`'s `cargo-audit` job (`--ignore` flags) and in `ci-local.mjs` (`auditIgnores`). `tests/smoke/phase_17b_supply_chain.rs` holds all three together: change them in one commit.

---

## 6. The local Linux runner (`ci:linux`)

There is no `scripts/ci-linux.mjs` in this repository: the Linux runner is `docker/linux-parity/` (`Dockerfile`, `run-parity.sh`, `README.md`). It runs the gates and the full test suite on Linux from the Windows PC, so `cfg(unix)` code is compiled and run before a push. Ubuntu 24.04 (Tauri 2 needs `libwebkit2gtk-4.1`), the toolchain pinned at 1.97.1.

```powershell
docker build -t freally-linux-parity:latest docker/linux-parity

docker run --rm --name freally-parity --memory 7424m `
  -v "C:\Users\miken\Desktop\Havoc Software\Freally File Manager:/work" `
  -v freally-linux-target:/target `
  -v freally-cargo-registry:/usr/local/cargo/registry `
  -e CARGO_TARGET_DIR=/target `
  freally-linux-parity:latest bash /work/docker/linux-parity/run-parity.sh
```

- **Its gates:** `stage-helper`, `fmt`, `clippy`, `i18n-lint`, `overlay-lint`, `test` (`cargo test --locked --workspace --no-fail-fast`), and `e2e (Playwright, WebKit)` only with `-e RUN_WEBKIT=1`. For the WebKit leg add a volume over `node_modules` (`-v freally-linux-node:/work/apps/freally-ui/node_modules`), so the container's Linux install never reaches the Windows host's.
- **Re-runs:** `-e ONLY="clippy,test"`; one WebKit test, `-e WEBKIT_GREP="@copy\.drop"`.
- **Its result:** every gate prints `✓ pass` or `✗ FAIL` with its seconds, then `ci:linux: N of M gates green` and `EXITCODE=<0|1>`. Assert on `EXITCODE`, never on the absence of error lines: a run that never started prints none either.
- **Never as root.** Root bypasses file permissions, so a test that expects a read-only target to fail would pass wrongly. The image runs as uid 1000, and the script refuses uid 0.
- **`--memory 7424m`:** every Docker CI run is capped at 7.25 GB, so two runs can share the machine.
- **Its place** (the roadmap's *HOSTED CI* section): the fallback, kept complete and up to date. A gate added to the hosted Linux run is added here the same day. It runs when GitHub is down, and once at each RC mark to prove it still works.

### 6.2 The Linux copy handler, end to end

`docker/linux-e2e/` builds the Linux app in a container and drives the copy handler in GNOME Files on a virtual screen (`run.sh`, `nautilus_e2e.py`). Its header has the `docker run` line (`--memory 7424m`, image `freally-linux-e2e:latest`).

---

## 7. The hosted CI

| Workflow | When | What |
|---|---|---|
| `ci.yml` | A push to `main`, a pull request to `main`, or by hand (`workflow_dispatch`) | `rustfmt`; `i18n-lint`; `overlay-lint`; `cargo-deny` (`--all-features`); `cargo-audit`; `cargo-vet` (`continue-on-error`); `clippy + test` and the Tauri debug build (`--no-bundle`) on an OS matrix; `nautilus-runtime` in an `ubuntu:20.04` container |
| `codeql.yml` | Push and pull request to `main`, weekly (Mondays, 04:23 UTC), by hand | CodeQL over both halves of the app |
| `visual-smoke.yml` | By hand, or a `v*.*.*` tag | Every panel rendered in the engine each OS ships (Chromium on Windows, WebKit on macOS and Ubuntu); the PNGs uploaded as an artifact (pictures, not builds) |
| `release.yml` | A `v*.*.*` tag, or by hand | **Never run today.** See `docs/RELEASE_CHECKLIST.md` |

- **The OS matrix** of `clippy-test` and `tauri-build`: Ubuntu and Windows while the repository is private; macOS joins once it is public, where it is free (`c887fb5`, the owner, 2026-12-05).
- **A pull request's superseded run is cancelled**; runs on `main` are kept as the record.
- **`[skip ci]`** in a commit message skips every workflow.
- **The fleet's rule** (the roadmap's *HOSTED CI* section): Linux and macOS hosted on every push; Windows on the owner's laptop (`ci:local`, the app leg, his own testing); the local runners always kept. This repository's switch is TASK-CI1, still open: today's `ci.yml` runs Windows on push, adds macOS only once public, and has no WebKit job (the WebKit leg runs in the local container, § 6).
- **Never claim a macOS result that did not run on macOS.**

---

## 8. `xtask`

Run as `cargo run -p xtask -- <command>` (`--release` for the benches and `release`, as above).

| Command | What it does |
|---|---|
| `i18n-lint` | Key parity over the 18 locales, literal keys used in the source present in English, Fluent syntax and no duplicates (§ 10) |
| `overlay-lint` | Every dialog and drawer opts into Escape-to-close with `use:escapeToClose` (`src/lib/a11y.ts`) |
| `bench` | The Criterion suite at full size |
| `bench-ci` | The suite at CI-scaled sizes (`FREALLY_BENCH_CI=1`) |
| `bench-vs [--secure-cleanup]` | Our engine against the copiers on `PATH` (Robocopy, TeraCopy, FastCopy on Windows; `cp`, `rsync`, `ditto` on Unix), as a Markdown table; `--secure-cleanup` shreds what it copied |
| `release [--bundles …] [--target …] [--dry-run]` | The local packaging path (`pnpm tauri build --bundles …`) |
| `qa-automate` | Every automatable item of `QualityAssuranceChecklist.md` (pre-flight, static, per-crate tests, security, `bench-ci`) in one pass/fail report; `--skip-clippy`, `--skip-deny`, `--skip-frontend`, `--skip-audit`, `--skip-vet`, `--skip-tests`, `--skip-bench`, `--skip-git-check` |
| `stage-helper --target <triple>` | Stages the privileged helper (and, on Windows, the shell extension and menu package) for `tauri build` (§ 3.1) |
| `build-sample-plugins` | Compiles the sample plugins under `apps/freally-ui/plugins/` to `wasm32-unknown-unknown` |
| `gen-conformance` | Writes the CDR-0 conformance corpus |

---

## 9. The kits synced from Freally Bugs

⛔ **A kit is synced, never edited here.** A change lands in the kit's source first (`Freally Bugs/<kit>/`), and every app syncs it with that kit's own `sync-kit.mjs`; its `README.md` has the steps (for example `node "Freally Bugs/cursor-kit/sync-kit.mjs" apps/freally-ui`). Each copy is sealed by a manifest of SHA-256s, and its gate refuses:
- a file the manifest lists that is missing or not its bytes;
- a file in the kit's folder the manifest does not list (or one of a layer not taken);
- a manifest whose version is not the hash of its files;
- on a machine with the kit's source, a copy that is not the source's (behind, or the source moved on without a sync).

| Kit | In this app | Its gate | Source (override) | Version today |
|---|---|---|---|---|
| UI kit: the themes, accessibility | `apps/freally-ui/src/ui-kit/` (`theme.css`, `a11y.css`, `a11y.js`) | `scripts/check-ui-kit.mjs` | `Freally Bugs/ui-kit/kit` (`FREALLY_UI_KIT_DIR`) | `a9302e145704` |
| Cursor kit | `src/cursor-kit/` | `scripts/check-cursor-kit.mjs` | `Freally Bugs/cursor-kit/kit` (`FREALLY_CURSOR_KIT_DIR`) | `ae6e8fc4d6f8` |
| Plot kit: the display | `src/plot-kit/` (layers `core`, `css`, `svelte`) | `scripts/check-plot-kit.mjs` | `Freally Bugs/plot-kit/kit` (`FREALLY_PLOT_KIT_DIR`) | `d462d6af2039` |
| EULA kit | `src/eula-kit/` (layers `core`, `css`, `svelte`) | `scripts/check-eula-kit.mjs` | `Freally Bugs/eula-kit/kit` (`FREALLY_EULA_KIT_DIR`) | `8a6f5dc5d2e1` |
| Intro kit | `src/intro-kit/` (layer `scan`) | `scripts/check-intro-kit.mjs` | `Freally Bugs/intro-kit/kit` (`FREALLY_INTRO_KIT_DIR`) | `f1e814712e6c` |
| The family's shared sets | `public/ui/fader/`, `public/ui/sfx/ui/`, `src/fx/motion.json` | `node scripts/family-art.mjs --check` (with no flag it copies them in) | the Freally playbook (`FREALLY_PLAYBOOK_DIR`) | each set's `manifest.json` |
| Site kit | `docs/kit/` | `node scripts/build-docs-site.mjs --check` | `Freally Bugs/site-kit/kit` | `docs/kit/manifest.json` |

The app's gates live in `apps/freally-ui/scripts/` and run in `ci:local` (§ 5). `.gitattributes` marks `src/ui-kit/`, `src/cursor-kit/`, `src/plot-kit/`, `public/ui/`, `src/fx/motion.json`, the plot and cursor gates and `docs/kit/` as `-text`, so no checkout converts their line endings.

---

## 10. Languages

- **18 locales**, Fluent, in `locales/<code>/freally.ftl`: `en`, `es`, `zh-CN`, `hi`, `ar`, `pt-BR`, `ru`, `ja`, `de`, `fr`, `ko`, `it`, `tr`, `vi`, `pl`, `nl`, `id`, `uk`. Arabic is the right-to-left check.
- **English is authoritative.** The other 17 carry drafts marked `# MT`, listed for human review in `docs/I18N_TODO.md`.
- **Every new key goes into all 18 in the same change.**
- **`cargo run -p xtask -- i18n-lint`** checks:
  - key parity across the 18 files;
  - every literal key used in `apps/freally-ui/src`, `apps/freally-ui/src-tauri/src`, `crates`, `xtask/src` and `tests/smoke` exists in English;
  - Fluent syntax, and no duplicate keys.

  Keys built at run time are allowed by prefix: `state-`, `kind-`, `status-`, `err-`.
- ⚠ **Editing the `.ftl` files.** Git stores them as `-text` (`git ls-files --eol`): their line endings are kept exactly as committed. A stream editor that rewrites line endings changes every line of all 18 files, and a byte-range pattern can garble multibyte text. Edit them with an editor or a script that keeps the bytes, then check that `git diff --numstat` shows only the lines you meant.
- The docs site has its own catalogues (§ 11).

---

## 11. The docs site

The site is built by the Freally site kit: `docs/kit/build.mjs`, copied whole from `Freally Bugs/site-kit/kit` and never edited here. `node scripts/build-docs-site.mjs` runs it.

| The site supplies | The kit writes |
|---|---|
| `docs/site.json` (product, name, icon, pages, chips, strings) | `docs/index.html`, `features.html`, `documentation.html`, `changelog.html` |
| `docs/src/<page>.html` (each page's sections) | `docs/i18n/en.json`, `docs/i18n/changelog/en.json` |
| `docs/ladder.json` (the road to 1.0) | `docs/i18n/<code>.js` |
| `scripts/site/changelog.md` (the public changelog, never `docs/CHANGELOG.md`) | `docs/search-index.js` |
| `docs/i18n/<code>.json` and `docs/i18n/changelog/<code>.json` (17 languages) | |

```sh
node scripts/build-docs-site.mjs           # write
node scripts/build-docs-site.mjs --check   # write nothing; fail on drift (ci:local)
node scripts/check-no-downloads.mjs        # no download link, button, page or update manifest
node --test scripts/site.test.mjs          # links, the 18 catalogues, the owner's site rules
```

- **No download, ever, until the owner says so.** `check-no-downloads.mjs` reads every file the site publishes (the phone app's bundle in `docs/mobile/` too).
- **Planning docs never go on the site.** `docs/` also holds private Markdown; the site publishes only what its pages name.
- **Published only on the owner's word**, from Freally Bugs: `.venv\Scripts\python publish.py --dry` first, its file list checked, then `.venv\Scripts\python publish.py`.
- **`docs/documentation.html` lists every document** (the roadmap's *Definition of Done — Docs hub*).

---

## 12. The legal gate, the notices and the supply chain

- **The legal register** is `docs/legal-review.md`: every feature's verdict (cleared, changed or flagged), the project's history, and what was found wrong.
  - `node scripts/check-legal-flags.mjs` reads every table with a `Verdict` column and exits 1 while any row says `flagged`.
  - It runs in `ci:local`, and in `release.yml`'s first job before anything is built. Its test: `node --test scripts/check-legal-flags.test.mjs`.
  - ⚠ `xtask release` does not run it: run it yourself first (`docs/RELEASE_CHECKLIST.md`).
- **`THIRD-PARTY-NOTICES.md`** is written from the lock files by `node scripts/third-party-notices.mjs`:
  - the Rust side is every crate linked by the programs a person installs (`freally-ui`, `freally-helper`, `freally-shellext`), along normal dependencies only;
  - the JavaScript side is the window's and the phone companion's production packages (`pnpm licenses list --prod`), plus the development packages a build compiles in (Svelte, Vite, Workbox);
  - every `NOTICE` file is carried through whole.

  `--check` is the gate. After you add or remove a dependency, run it without `--check` and commit the file with the change.
- **`deny.toml`** allows only licences the AGPL-3.0 can include and a closed licence can ship (MIT, Apache-2.0, BSD, ISC, Zlib, MPL-2.0 and the rest of its list). It skips the workspace's own crates (`private = { ignore = true }`) and bans what must never come in (the AAC decoder, `34ce781`).
- **`cargo vet`** (`supply-chain/`): non-blocking on a push, blocking at a tagged release. A version is vetted by an audit, never by a blanket exemption.
- **A new dependency:** its licence on `deny.toml`'s list; credited by the notices script in the same commit; recorded in the legal register if it brings a feature.

---

## 13. The Freally family look

Phase 17.5 of `docs/ROADMAP.md`, inserted on 2026-10-01 before `v1.0.0` (the owner: *"i want the buttons/skins/etc. to be universal to my apps … so that way my products are all aligned properly"*; *"before v1.0.0"*). Step 17.5a asked for these rules to be written first: the kits, the shared sets, the themes, the cursor, the toggles, the display, the moves and sounds, the title bar, the app leg. They are kept current here; the fleet sections at the top of the roadmap quote the owner's words for each.

**One set, made once, never forked.** The art and the sounds are made once, in the Freally playbook (`Havoc Software\Freally\`, its Blender scenes in `blender/`) and in Freally Bugs' kits. Every Freally app ships the same files to the same specs, each copy held byte for byte by a gate. A new control or a change joins the set first, never one app alone. Every control and skin is Freally's own design, never another product's trade dress.

**The owner's three answers (2026-11-18, choosing in the session):**
1. **The skins keep their working names** (*"Keep working names"*): Brushed Steel, Black Anodized, Copper, Carbon Fibre, Walnut & Brass, plus *Plain*.
2. **The phone companion and the browser recovery page take the family look too** (*"Yes, both"*).
3. **The sound for each event stays the playbook's mapping** (17.5e, the same in every app), judged by his ear in the guided pass (a *needs you listening* row).

That closeout's version was **v1.1.0** (*"v1.1.0"*), with the RC mark run before its tag.

### 13.1 The kits and the shared sets

- The kits are in § 9. Their rule: synced, never edited.
- **The hardware set and the interface sounds** (17.5b, `73e61cb`) are the playbook's (`fader.py`, `ui_sfx.py`, and the one timing table `motion.json`). `apps/freally-ui/scripts/family-art.mjs` copies them to `public/ui/fader/{dark,light}/`, `public/ui/sfx/ui/` and `src/fx/motion.json`; `--check` holds them to their manifests. `tests/smoke/phase_17_5_family_look.rs` holds the same from Rust.
- **The skins wait.** The playbook has no skins scene (`skins.py`) yet, so 17.5d (five skins beside the themes, Settings ▸ Appearance) is open. The gate says so.

### 13.2 The themes

- **Two themes, light and dark, on Freally green**, from the UI kit (`src/ui-kit/theme.css`, imported first in `src/main.ts`). Dark is `:root, :root[data-theme='dark']`; light is `:root[data-theme='light']`.
- **Settings offers Auto, Light and Dark** (`src/lib/theme.ts`; Auto follows the OS's `prefers-color-scheme`). `applyTheme()` writes `data-theme` on `<html>` before each window's first render, so no window flashes the other ground, and tells the title bar (§ 13.9).
- ⛔ **Lime is light, never ink.** `--color-primary` (`#79d920`, both themes) is for fills and glows only. Green text, lines and borders use `--color-primary-ink`; focus rings use `--color-focus`.
- ⛔ **Every pair is measured in both themes:** text at 4.5:1 or better, graphics at 3:1 or better.
- **Colours come only from tokens.** Windows' high-contrast mode (`forced-colors`) still wins over everything.

### 13.3 Accessibility

**Settings ▸ Accessibility** (`3106247`) is a tab of its own, over its own `[accessibility]` group in `settings.toml` (`AccessibilityDto` over the bridge):

| Setting | Choices |
|---|---|
| Colour vision | none, red-green, blue-yellow, monochrome (Okabe–Ito palettes) |
| Contrast | follow the OS, normal, high |
| Reduce motion | follow the OS, on, off |
| Text size | 100 % to 200 %, the whole interface |

- The logic is the UI kit's (`src/ui-kit/a11y.js`, `a11y.css`). `src/lib/accessibility.ts` applies it as `data-color-vision`, `data-contrast` and `data-reduce-motion` on `<html>`, with the text size as the page's zoom.
- It follows the OS live, and is applied in every window's entry.
- Tests: `tests/unit/accessibility.test.ts`, `src-tauri/tests/accessibility_settings.rs`, and `freally-settings`' own test.
- The fleet's aim is WCAG 2.2 AA: every control named, changes announced, the whole app by keyboard, no meaning by colour alone, targets of at least 24 px.

### 13.4 The cursor

The cursor in every window is a ring with a dot at its heart (17.5i, `7089967`).
- The dot is the hotspot; the ring trails it, grows over anything pressable, and shrinks while pressed.
- ⛔ **Only the arrow and the hand are replaced.** Every cursor that means something stays the system's: a resize edge, a splitter, grab, a crosshair, the text cursor in a field. `data-cursor="native"` keeps a whole region the system's.
- ⛔ **Never the system's arrow or hand, not even for a frame.** `mountCursor({ reducedMotion })` and `cursor-kit/cursor.css` are mounted at each window's entry (`main.ts`, `dropstack-main.ts`, `paste-chooser-main.ts`) before the first render, outside anything scaled.
- Ask for the arrow and the hand in a stylesheet, never in an inline `style.cursor`.
- Reduced motion drops the trail; a still pointer costs no frames. Screenshots hide the cursor.
- The intro's window is the one exception: it takes no mouse and mounts no cursor kit (§ 13.10).
- Tests: `tests/unit/cursor.test.ts`, `e2e/cursor.spec.ts`, the app leg's `@look.cursor`.

### 13.5 The toggles

Every toggle (`aria-pressed`, `aria-checked`, a drawn `data-on`) has four looks (17.5j, `4d4eec0`):

| | pointer away | pointer over |
|---|---|---|
| **off** | gray (`--color-text-2` or `--color-text-3`) | white (`--color-text`) |
| **on** | Freally green | Freally green |

- Green is `--color-primary-ink` for a glyph, a word or a line, and `--color-primary` under `--color-on-primary` for a filled key. It is never the signal colour, and never gold.
- ⛔ **The on rule outranks the hover rule.** Give it its own `:hover` selector: `.x[aria-pressed='true'], .x[aria-pressed='true']:hover:not(:disabled) { … }`.
- Every checkbox and radio is drawn by `src/styles/toggles.css`, so the looks match in every webview.
- Tests: `tests/unit/toggles.test.ts`, `e2e/look-toggles.spec.ts`, the app leg's `@look.toggles`.

### 13.6 The controls

- **The keys and switches are the hardware set's renders** (17.5c):
  - `src/lib/components/controls/HardButton.svelte` and `art.ts`: the key's three slices, the press down and back, and reduced motion's cap without the bloom;
  - every on/off setting is `input.hw-switch` with `role="switch"` over a native checkbox (`src/styles/controls.css`), its state still in the accessibility tree;
  - every layer is `--hw-art-*` by theme, from `public/ui/fader/`.

  Each stays a real `<button>` or checkbox, with its focus ring, keys and accessible name. Keys that sit together share one width.
- **A slider or a knob** comes from the set when its first one lands, never drawn here: File Manager has none today (17.5n waits for one).
- Tests: `tests/unit/controls.test.ts`, the app leg's `@look.controls`.

### 13.7 The display

Every drawing made from data is drawn with the plot kit's pen (17.5o, `a280ab8`, `c4e0c98`):
- shapes filled with light, a gradient strong where the value is high and gone by the foot, never a flat block;
- curves smooth through every measured point, never overshooting (the pen is smoothed, never the data);
- lines crisp: round joins, 1 px on whole device pixels, a soft glow in dark and none in light;
- a calibrated grid with its figures in the mono face, the drawing sunk in a glass screen;
- nothing drawn before the data arrives: the screen says it is waiting.

**The surfaces:**
- `TotalsChart` and `KindsChart` (the Totals drawer);
- `ThroughputSpark` (the Header's throughput);
- `CircularProgress` (the job and file rings);
- `ProgressRun` (every progress bar: the bottom strip, the Task Center, the backup sources, the sanitizer);
- `GrowthChart` (the Library);
- `StateLamp` (a job's state as the set's rendered lamp: green running or done, amber paused, red failed, unlit queued or cancelled, always beside the state's word; 17.5p, `e58ac49`).

**The rules that stay:** colours from theme tokens only (a test bans written-out colours); the display's styles never set a cursor and never style `aria-pressed`. Tests: `tests/unit/{totals-chart,kinds-chart,throughput-spark,ring,progress-run,growth-chart,state-lamp}.test.ts`, the app leg's `@look.display` and `@look.hardware`.

### 13.8 The moves and sounds, and nothing moving while idle

- **The moves.** The dialogs and drawers move by `src/fx/motion.json`, the playbook's timing table (`src/lib/fx/motion.ts`, `transitions.ts`; 17.5e, `7505af1`).
- **The sounds.** Each move plays its sound from `public/ui/sfx/ui/` (synthesised in code by the playbook, no samples). They play through one Web Audio graph, decoded at the first touch (`src/lib/fx/sound.ts`), each within 5 ms of its move (`tests/unit/sounds.test.ts`). Reduced motion plays the short tick. Their switch and volume are in Settings ▸ General, kept per machine. A sound never delays a job.
- ⛔ **Nothing moves while idle** (17.5ai, `ec74a0b`; the reference for the fleet):
  - an idle window draws nothing: no endless animation, no `requestAnimationFrame` loop that never ends;
  - nothing animates out of sight (`visibility: hidden` and `opacity: 0` still animate in Chromium, so what isn't shown isn't drawn);
  - a spinner or a live figure runs only while its work runs, and only where it can be seen;
  - there is no motion Speed setting (the fleet rule of 2026-12-04).

  Held by the app leg's `@look.still-while-copying` (`e2e/app/69-still-while-copying.spec.ts`) and by `scripts/idle-probe.mjs`.

### 13.9 The title bar

- **The bar is the system's, painted the theme** (17.5f, 17.5ac).
  - `src/lib/theme.ts` calls `caption_set` whenever the theme applies. `src-tauri/src/caption.rs` sets the window's theme and, on Windows 11, paints the caption the page's ground (`DWMWA_CAPTION_COLOR`).
  - It is never a fixed `"theme"` in `tauri.conf.json`. On Linux it gets what GTK honours.
- ⛔⛔ **The app's name is plain text in the title bar, and nowhere else** (`b2e971e`, the owner, 2026-12-04: *"keep the titlebar that changes color with the app and keep the name inside the titlebar"*, *"Plain text"*):
  - the caption draws "Freally File Manager": `caption.rs`'s `paint()` clears the old no-draw flag (`WTNCA_NODRAWCAPTION`), and `tauri.conf.json` has `"hiddenTitle": false`;
  - the family's 3D wordmark is retired: `Wordmark.svelte` is gone, and the Header has no name block.
- Tests: `tests/unit/title-bar-name.test.ts`, `tests/unit/theme.test.ts`, the app leg's `@look.caption` (the window photographed as Windows composed it, in both themes).

### 13.10 The intro

⛔⛔ **Silent, the website's scanner over the app's logo, on the first run only** (`7bc770f`, `761419e`; the owner, 2026-12-04: *"no music, nothing else"*; *"it can just be literally a first run splash screen and literally never show again"*).

- **What it is.** `src/splash/Splash.svelte` mounts the intro kit's `scan` layer over the app's icon (`src-tauri/icons/freally_app_icon.png`): two sweeps of 2 s each (`SCAN_MS` 4000), then a 420 ms fade (`LEAVE_MS`), then the app. No sound, no scene, no close-up: the logo stays one size. Reduced motion shows the still logo.
- **First run only.** `src-tauri/src/splash.rs` keeps the record in `splash.json` beside `settings.toml`. Once the intro has played through, every later start opens straight onto the app. There is no *Skip the splash screen* setting any more.
- **Only on a plain launch.** A launch by Explorer's paste, a context-menu verb, the login item or the copy handler's loader opens straight onto its work.
- **The intro first, then the app.** The main window starts hidden (`"visible": false`) and is shown at the hand-over. A watchdog hands over at `SPLASH_MS` (4000 + 420 ms) plus a 4000 ms grace, so the app always appears.
- ⛔ **The intro takes no mouse.** Its window ignores the cursor from the start (`set_ignore_cursor_events(true)`), never takes focus, and mounts no cursor kit: every click goes through to what is beneath it.
- **Tests:** `tests/unit/splash_window.test.ts` (Rust, the kit and the stylesheet agree), `splash_resume.test.ts`, `splash-passthrough.test.ts`, `splash::tests::it_plays_on_the_first_run_only`, and the app leg's intro pass (`e2e/app/intro/05-intro.spec.ts`: `@look.intro`, `@look.intro-once`).

### 13.11 The EULA form and Settings

- **The EULA form is the EULA kit's** (`3ce1304`): one panel, the agreement in its own box, *Decline & Quit* and *I Agree* at its foot. I Agree is Freally green, and pressed only once the reader has reached the end. `src/lib/components/EulaGate.svelte` wires it (`EULA.md`, this app's locales); the kit's files are never edited here.
- **Settings has two panes** (categories on the leading side, the chosen one's options beside them) and **a bar at its foot** (17.5v):
  - **Restore Defaults** on the left; **OK**, **Cancel**, **Apply** on the right;
  - nothing a control does is saved until Apply or OK, and Apply is lit only while something has changed;
  - Escape, ✕ and a click outside are Cancel, and a theme or language shown while choosing goes back;
  - a tab with unsaved changes carries a dot;
  - actions (start the server, pair a phone, the audit log's test write) save only their own group.

  Files: `src/lib/settings-draft.ts`, `src/lib/components/SettingsModal.svelte`. Tests: `tests/unit/settings-draft.test.ts`, the app leg's `@settings.bar`.

### 13.12 The app leg holds every look

Every rule above has its unit test and its app-leg spec on the release build (§ 4.3). A look change is shown to the owner as a before-and-after picture in both themes (`Desktop\Freally File Manager - look samples\`).

---

## 14. House rules

- **Developer tools are the owner's alone.** A user's release build opens no way into the app's insides: no DevTools, no debug panel, no console window.
  - The test doors (the crash simulator) are on only in a debug build, or when the release app is started with `FREALLY_DEVTOOLS` set, as the app leg does (`bugreport.rs`'s `test_doors`, with its test).
  - A program the app starts goes through `freally_platform::hide_console` (for example `certutil` in `shell_package.rs`), so no console window opens.
- **Fix a bug with a test watched failing first.** The commit says what broke, the cause, the fix and its test, and carries `Bug-fix:` or says *fix* in its subject. `docs/bug-fixes.md` is written from the history by Freally Bugs' `fixes/harvest.py` and committed again after each fix.
- **Every doc is committed and pushed**, this one included. Where `.gitignore` still lists a doc, track it with `git add -f`.
- **No installer, `.exe`, bundle or archive of a build ever goes to GitHub:** not as a release asset, a draft, an Actions artifact, a commit or a Pages file. Builds are made and kept on the owner's PC (`docs/RELEASE_CHECKLIST.md`).
- **Nothing to pay for, renew or remember.** No paid service, certificate or subscription (`docs/SIGNING_UPGRADE.md`).
- **The contact is freallyproducts@gmail.com**, in every page, manifest and mailer.
- **The PC is shared:**
  - at most two CI runs at once;
  - never under 4 GB of free RAM;
  - every Docker CI run capped at 7.25 GB;
  - stop only the processes you started, by their PID.
