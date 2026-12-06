> Rebuilt 2026-12-05 from `deny.toml`, `supply-chain/config.toml`, `supply-chain/audits.toml`, `supply-chain/imports.lock`, `scripts/ci-local.mjs`, `.github/workflows/ci.yml` and `release.yml`, `tests/smoke/phase_17b_supply_chain.rs`, `THIRD-PARTY-NOTICES.md`, `scripts/third-party-notices.mjs`, `Cargo.lock`, the two `package.json` and `pnpm-lock.yaml` files, `rust-toolchain.toml`, `docs/SECURITY.md`, `docs/SECURITY_BACKLOG.md`, `docs/legal-review.md`, `docs/ROADMAP.md` and `git log`; the original was lost on 2026-11-26.

# Dependency audit: Freally File Manager

The supply-chain policy for the project's third-party code, and where it stands on 2026-12-05 (`main` at `5195974`, version 1.1.0).

Nothing was re-run to write this file: no `cargo deny`, `cargo audit`, `cargo vet` or `pnpm audit`. The state below is what the files say and what the last recorded runs (named by commit) found. Where no record holds a figure, it is marked *unknown*.

**History of this file:** it was taken out of git tracking on 2026-05-11 (`0e442f5`, with eight other docs) and lost from the disk on 2026-11-26. Its original text is gone; this is a new document.

## 1. The policy

- **Licences.** Third-party code only under a licence on `deny.toml`'s allow-list. The project's own crates are AGPL-3.0-only (since 2026-12-04) and are not checked against that list (`[licenses] private = { ignore = true }`). `docs/legal-review.md` explains why the list stays permissive: a closed commercial licence can then ship every dependency.
- **Sources.** crates.io, and one named git repository. Anything else fails.
- **Bans.** No wildcard version requirements. The AAC decoder `symphonia-codec-aac` is banned (its later patents may still run).
- **Advisories.** Any RustSec vulnerability in `Cargo.lock` fails the run; a yanked crate fails. Each exception is named in `deny.toml` with its reason, and the same ids are ignored by both `cargo audit` lists (`ci.yml`, `scripts/ci-local.mjs`). `deny.toml` asks for each to be re-audited and dropped once its crate leaves.
- **`cargo vet`.** Blocking at a tagged release; non-blocking on every push while the backlog of unaudited versions is audited. *"A version is vetted by an audit, never by a blanket exemption"* (`docs/SECURITY.md` § 17b). The backlog is *"to audit, never to rubber-stamp"* (`docs/ROADMAP.md`, 2026-12-05).
- **Credit.** Every crate and package that ships is credited in `THIRD-PARTY-NOTICES.md`, with its licence, authors and home; a gate fails when the file no longer matches.
- **Toolchain.** Rust is pinned to exactly 1.97.1 (`rust-toolchain.toml`; `rust-version = "1.97"` in `Cargo.toml`), and every `toolchain:` line in `ci.yml` and `release.yml` asks for 1.97.1.

## 2. What is in the tree

| Lockfile | Entries | Detail |
|---|---|---|
| `Cargo.lock` (format v4) | 1,156 packages | 34 workspace packages, 1,121 from crates.io, 1 from git. 985 distinct crate names, so 171 entries are second or later versions of a crate (`[bans] multiple-versions = "warn"`). |
| `apps/freally-ui/pnpm-lock.yaml` (lockfile 9.0) | 223 packages | Direct runtime dependencies: `@tauri-apps/api`, `@tauri-apps/plugin-dialog`, `@tauri-apps/plugin-opener`, `peerjs`. The rest are their dependencies and the development tools. |
| `apps/freally-mobile/pnpm-lock.yaml` (lockfile 9.0) | 421 packages | Direct runtime dependency: `peerjs`. The rest as above. |

**The git dependency:** `freally-window-picture` 1.0.0 from `https://github.com/MikesRuthless12/freally-bugs`, tag `window-picture-v1`, commit `c8a888c0eb24a6c8ef82dcc008b28c544122a978` (the fleet's own crate; `apps/freally-ui/src-tauri/Cargo.toml`). `a39f07d` (2026-12-05) re-pinned it after that repository's history was rewritten.

**What ships** (`THIRD-PARTY-NOTICES.md`): 1,008 Rust crates and 28 JavaScript packages.

**Across both languages** (`docs/legal-review.md`, read 2026-12-05 by `Havoc Software\tools\agpl\licence_compat.py`): 1,615 packages, 1,597 permissive and 18 under MPL-2.0 or GPL-3.0 that the AGPL-3.0 can include. That script counts differently from the lockfile totals above; how is not recorded here.

## 3. `deny.toml`

### 3.1 Graph and output

- `[graph] all-features = true`: every feature's dependencies are checked, not only the default build's.
- `[output] feature-depth = 1`.

### 3.2 Licences

`version = 2`, `confidence-threshold = 0.92`, `unused-allowed-license = "allow"` (entries are kept even when no crate uses them), `private = { ignore = true }`, `exceptions = []`.

The allow-list (15):

| Licence | Note in `deny.toml` |
|---|---|
| MIT | |
| Apache-2.0 | |
| Apache-2.0 WITH LLVM-exception | (`wasmtime`'s, per `docs/legal-review.md`) |
| BSD-2-Clause | |
| BSD-3-Clause | |
| BSL-1.0 | Boost; pulled in by `xxhash-rust` (Phase 3) |
| ISC | |
| CC0-1.0 | |
| 0BSD | |
| Unlicense | |
| Unicode-DFS-2016 | |
| Unicode-3.0 | |
| Zlib | |
| MPL-2.0 | File-scope copyleft |
| CDLA-Permissive-2.0 | A permissive data licence; used by `webpki-roots` and other TLS root bundles through Tauri's HTTP stack |

**Copyleft among what ships** (`THIRD-PARTY-NOTICES.md`'s Rust table):
- MPL-2.0 (15): `cssparser` 0.37.0 and 0.38.0, `cssparser-macros`, `dtoa-short`, `option-ext`, `selectors` 0.38.0 and 0.41.0, and eight `symphonia` crates (`symphonia`, `-bundle-flac`, `-bundle-mp3`, `-codec-pcm`, `-core`, `-format-riff`, `-metadata`, `-utils-xiph`).
- A choice that includes a permissive licence: `htmlescape` (Apache-2.0 / MIT / MPL-2.0), `self_cell` (Apache-2.0 OR GPL-2.0-only), `r-efi` 5.3.0 and 6.0.0 (MIT OR Apache-2.0 OR LGPL-2.1-or-later).
- GPL-3.0-only (1): `freally-window-picture`, the fleet's own crate. GPL-3.0 is not on the allow-list. Its manifest at the pinned commit declares `publish = false`. Whether `cargo deny check licenses` passes it through `private = { ignore = true }` or some other way is *unknown* from the sources; a reviewer should confirm.

**Comments older than the licence switch:** the `[licenses]` header still says GPL and AGPL are rejected and speaks of "a closed-source app". That describes third-party code only; the project's own crates have been AGPL-3.0-only since 2026-12-04 (the same file's `private` comment says so).

**Audit-pass notes kept in the file:** Phase 39 (the recovery UI's `axum`, `askama`, `tower`, `tower-http`, `matchit`, `httpdate`, `serde_path_to_error`, `axum-core`) and Phase 43 (`bao`, `ed25519-dalek`, `ciborium`, `serde_bytes`, `chrono`; `rfc3161-client` and `reqwest` behind the `tsa` feature) needed no new licence.

### 3.3 Bans

| Setting | Value |
|---|---|
| `multiple-versions` | `warn` |
| `wildcards` | `deny` |
| `highlight` | `all` |
| `deny` | `symphonia-codec-aac`: *"AAC patents: left out by construction"* (TASK-LEGAL1, 2026-12-05). The merge preview reads WAV, MP3 and FLAC. |
| `skip`, `skip-tree` | empty |

### 3.4 Sources

| Setting | Value |
|---|---|
| `unknown-registry` | `deny` |
| `unknown-git` | `deny` |
| `allow-registry` | `https://github.com/rust-lang/crates.io-index` |
| `allow-git` | `https://github.com/MikesRuthless12/freally-bugs` (the owner's public Freally Bugs repository, for `freally-window-picture`, 2026-12-03) |

### 3.5 Advisories

`version = 2`, `yanked = "deny"`. The ignore list, each with the reason `deny.toml` gives:

| Id | Crate (as found in `Cargo.lock` today) | Kind | Reason in `deny.toml` |
|---|---|---|---|
| RUSTSEC-2026-0194 | `quick-xml` 0.39.2 | DoS | No semver-compatible patch yet; transitive XML parsing with no untrusted-XML path in this app. |
| RUSTSEC-2026-0195 | `quick-xml` 0.39.2 | DoS | As above. |
| RUSTSEC-2023-0071 | `rsa` 0.9.10 | Vulnerability (Marvin Attack) | No constant-time upstream release. RSA is reached only for local signing or decryption with the user's own keys (an `age` RSA SSH-key recipient, cloud service-account JWTs, SFTP RSA keys); TLS, FCM's JWT and the SSH transport use `ring` / `aws-lc-rs`. The advisory itself says local use on a non-compromised computer is fine. Drop it when `rsa` ships a constant-time release. |
| RUSTSEC-2021-0119 | `nix` 0.19.1, via `battery` 0.7.8 | Vulnerability | Linux `getgrouplist` out-of-bounds when `/etc/group` lists more than 16 groups for the user; needs root to edit `/etc/group`. Re-audit when `battery` upgrades `nix`. |
| RUSTSEC-2025-0026 | `registry` 1.3.0, via `winfsp_wrs_sys`'s build script | Unmaintained | Archived upstream; no vulnerability. |
| RUSTSEC-2020-0168 | `mach` 0.3.2, via `battery` on macOS | Unmaintained | Replacement `mach2` waits on a `battery` bump. |
| RUSTSEC-2024-0370 | `proc-macro-error` 1.0.4 | Unmaintained | Superseded by `proc-macro-error2`; transitive. |
| RUSTSEC-2026-0173 | `proc-macro-error2` 2.0.1 | Unmaintained | No safe upgrade; build-time proc-macro via `age` → `i18n-embed-fl`. |
| RUSTSEC-2024-0436 | `paste` 1.0.15, via `compio` 0.13 | Unmaintained | Archived upstream; replacements need a `compio` bump. |
| RUSTSEC-2026-0097 | `rand` 0.8.5 | Unsound | `ThreadRng` aliasing under a custom `log()` logger during reseed. Every consumer uses `OsRng` or installs no such logger. Waits on the `rand` 0.9 migration upstream (`age` 0.12, `rsa` 0.10). |
| RUSTSEC-2026-0374 | `basic-toml` 0.1.10 | Unmaintained | Build-time, inside the `askama` and `i18n-embed` proc-macros. |
| RUSTSEC-2026-0543 | `chrono` 0.4.44 | Unmaintained | The workspace's dates; moving to `jiff` is a change of its own. |
| RUSTSEC-2026-0370 | `zvariant` 5.10.0 | Unmaintained | Merged into `zbus` 6; `zbus` 5 is what Tauri's opener and single-instance plugins (and the Linux wake lock) build against. |
| RUSTSEC-2026-0371 | `zbus_names` 4.3.1 | Unmaintained | As above. |
| RUSTSEC-2026-0372 | `zvariant_derive` 5.10.0 | Unmaintained | As above. |
| RUSTSEC-2026-0620 | `curve25519-dalek` 4.1.3 | Vulnerability | The bug is in its AVX-512 IFMA backend, compiled only on a nightly compiler; this workspace builds on the pinned stable toolchain. 4.x comes with `age` 0.11; the 5.x copy is on the fixed 5.1.0. Drop it when `age` moves. |
| `arrayref@0.3.9` (yanked) | `arrayref` 0.3.9 | Yanked | The whole 0.3.x line was yanked on 2026-08-20; the one unyanked release, 0.3.10, depends on `proc-macro1`, a name that does not exist on crates.io. `blake3` requires `^0.3.5`. The pinned 0.3.9 is checksum-verified on every fetch. Re-audit when `blake3` widens its requirement. |

Phase 42's disposition table is in `docs/SECURITY_BACKLOG.md` § "Phase 42 advisory triage". It still lists ignores that have since gone (the GTK3 `gtk-rs` family, `fxhash`, the `unic-*` family, `async-std`): `45436c8` (2026-11-18) removed the stale ignores after the major upgrades.

**Where `deny.toml`'s RSA comment is out of date:** it names `reqsign 0.16.5` via `opendal 0.54`, `russh 0.60` and `rsa 0.10.0-rc.17` via `internal-russh-forked-ssh-key`. Today's `Cargo.lock` holds `opendal` 0.59.5, `russh` 0.65.2 and only `rsa` 0.9.10, which `age` 0.11.3, `reqsign-core` 3.3.2, `reqsign-google` 3.2.0, `reqsign-azure-storage` 3.3.0 and `freally-mobile` (a test-only dev-dependency, per `deny.toml`) depend on. The acceptance's reasoning (local use only) is unchanged by this; the comment's names are what is stale.

## 4. `cargo deny`

| Where | How |
|---|---|
| Hosted (`ci.yml`, job `cargo-deny`) | `EmbarkStudios/cargo-deny-action@v2`, `command: check`, `arguments: --all-features`, `log-level: warn`. Runs on every push. |
| Local (`scripts/ci-local.mjs`) | `cargo deny check`, only when `cargo deny` is installed (`097671c` dropped an invalid `--all-features` flag here). |

The last recorded results: `cargo deny check advisories: ok` (`4c79b6d`, 2026-12-05); "cargo deny clean" after the major upgrades (`45436c8`, 2026-11-18).

## 5. `cargo audit`

| Where | How |
|---|---|
| Hosted (`ci.yml`, job `cargo-audit`) | `ubuntu-latest`, toolchain 1.97.1, the prebuilt binary from `taiki-e/install-action@v2`. `cargo audit` with 17 `--ignore` flags. `continue-on-error: false`. |
| Local (`scripts/ci-local.mjs`) | `cargo audit` with `auditIgnores` (17 ids), only when installed. |

**The three lists in lockstep.** `deny.toml`'s ignores, the hosted job's flags and `auditIgnores` must agree. `tests/smoke/phase_17b_supply_chain.rs` (`deny_toml_ignore_block_matches_audit_ignore_flags`) reads every `RUSTSEC-` id in `deny.toml` and fails when `ci.yml` or `scripts/ci-local.mjs` lacks it. `c1cf72f` (2026-12-05) added the local list to that test, after RUSTSEC-2026-0620 reached `deny.toml` and `ci.yml` only and `ci:local`'s audit went red.

The test checks one direction only. Both audit lists also carry **RUSTSEC-2021-0154**, which `deny.toml` does not: it covered `fuser` 0.15, bumped to 0.17 in Phase 42 (`Cargo.lock` holds `fuser` 0.17.0). It is harmless and a candidate to remove.

The 16 `RUSTSEC-` ids in `deny.toml` plus RUSTSEC-2021-0154 make the 17 in each audit list. In August the hosted list had 29 entries (`02dbfc4`).

## 6. `cargo vet`

### 6.1 The configuration (`supply-chain/`)

- **`config.toml`:** `[cargo-vet] version = "0.10"`.
  - Five trust imports: `bytecode-alliance` (wasmtime's `supply-chain/audits.toml`), `embark-studios`, `google`, `mozilla`, `zcash`. The phase 17b smoke test requires the first four.
  - `audit-as-crates-io = false` for `freally-cli`, `freally-core` and `freally-platform`.
  - 876 `[[exemptions.*]]` entries, each `criteria = "safe-to-deploy"`.
  - Last changed 2026-08-19 (`42cada7`, Build 4).
- **`audits.toml`:** an empty `[audits]` table. The project has recorded no audit of its own.
- **`imports.lock`:** 691 entries.

| Feed | Audits | Wildcard audits |
|---|---|---|
| bytecode-alliance | 110 | 45 |
| embark-studios | 14 | 1 |
| google | 88 | 0 |
| mozilla | 243 | 10 |
| zcash | 119 | 0 |
| Publisher records | 61 | |

### 6.2 Where it runs

| Where | How |
|---|---|
| Hosted, every push (`ci.yml`, job `cargo-vet`) | `cargo-vet@0.10.2` from `taiki-e/install-action@v2`; `cargo vet --locked`; `continue-on-error: true`. |
| Tagged release (`release.yml`, job `vet`) | The same command, **blocking**: the `build` job `needs: vet`. The same job then runs the legal gate (`node scripts/check-legal-flags.mjs`). Added by `8ebcc21` (2026-08-18). |
| Local (`scripts/ci-local.mjs`) | `cargo vet --locked`, optional, only when installed. |

### 6.3 Its state

- **Last green:** 2026-08-18. `8ebcc21` cleared an unvetted `webbrowser` 1.2.4, bumped while its exemption still named 1.2.1 (then 217 fully audited, 90 partly, 772 exempted). `a5a5a77` re-vetted after the wasmtime 47 bump with `cargo vet regenerate exemptions`; the Bytecode Alliance audits its own crates, so the new versions came back audited (223 fully audited, 91 partly, 765 exempted).
- **Since then** the lockfile moved a long way (the 2026-11-17/18 upgrades and `4c79b6d`) and `supply-chain/` did not. The exemptions still name the versions of August; for example `aead` is exempted at 0.4.3 and 0.6.0-rc.10 while `Cargo.lock` holds 0.5.2 and 0.6.1.
- **Today:** red on push by design, non-blocking, its backlog to be audited (`docs/ROADMAP.md`). How many versions are unvetted is *unknown* (not run for this file).
- **What a red vet blocks:** a tagged release. `release.yml`'s `build` cannot start until `cargo vet --locked` passes.

## 7. The npm side

| | `apps/freally-ui` (the window) | `apps/freally-mobile` (the phone page) |
|---|---|---|
| Runtime dependencies | `@tauri-apps/api` ^2.12.5, `@tauri-apps/plugin-dialog` ^2.8.4, `@tauri-apps/plugin-opener` ^2.7.3, `peerjs` ^1.5.5 | `peerjs` ^1.5.4 |
| `pnpm.overrides` | `postcss >=8.5.23`, `nanoid >=3.3.18` | `postcss >=8.5.23`, `nanoid >=3.3.18`, `serialize-javascript >=7.0.5` |
| Locked packages | 223 | 421 |
| Install in CI | `pnpm install --frozen-lockfile` (hosted `tauri-build` job, pnpm 10, Node 20; `ci:local` with `--install`) | None: no workflow and no `ci:local` step names `apps/freally-mobile` |

**`pnpm audit`:** no workflow or script runs it (searched `.github/workflows/` and `scripts/`). There is no gate.

**The last recorded sweep** (`02dbfc4`, 2026-08-22): 45 advisories to zero. 15 were in `freally-ui` (1 critical, 5 high) and 30 in `freally-mobile` (19 high), all in build tooling. The fixes:
- in range: `vite` 6.4.2 → 6.4.3, `svelte` 5.55.4 → 5.56.10 (both apps);
- a major: `vitest` ^2.1.8 → ^3.2.6 (the critical advisory had no fix inside 2.x);
- overrides for transitive-only advisories: `postcss`, `nanoid`, `serialize-javascript`, each minimum inside the range its parent declares.

**Since then:** `dc1a186` (2026-12-02, Gemini's O-25) removed `react`, `react-dom`, `@fluent/bundle`, `@testing-library/react`, `@types/react` and `@types/react-dom`, which the Svelte app never imports. Other lockfile changes: `9f909a8` (2026-11-22), `45436c8` (2026-11-18), `5e37cc6`, `3ce1304` (2026-11-17), `660d1f9`, `8b70f01`, `de318c3`, `3cd0a2e` (2026-11-16).

**Today's `pnpm audit` result for either app: *unknown*.**

## 8. `THIRD-PARTY-NOTICES.md`

- **Written by** `node scripts/third-party-notices.mjs` (2026-12-05, `5195974`; Freally Sourcerer's `xtask third-party-notices` was the model).
- **Rust side:** `cargo metadata`, walked from the programs a person installs (`PROGRAMS = ['freally-ui', 'freally-helper', 'freally-shellext']`) along normal dependencies only. A build script's or a test's crates are not listed. Every platform's crates are, so the file is the same on each OS. 1,008 crates.
- **JavaScript side:** `pnpm licenses list --prod` for both frontends, plus the development packages a build compiles into what ships (`COMPILED_IN`: `svelte`, `vite`, `workbox-*`). 28 packages.
- **NOTICE files:** carried through whole where Apache-2.0 asks. 20 today: `asyncband`, 13 `opendal` crates, 6 `reqsign` crates.
- **Authors** are named without their addresses.
- **In the repository, never in the app:** `.claude/CLAUDE.md` (MIT, *andrej-karpathy-skills*) and three skills under `.claude/skills/` (Anthropic's `frontend-design`, Apache-2.0; Cloudflare's `security-audit-skill-main`, MIT; Next Level Builder's `ui-ux-pro-max`, MIT).
- **The gate:** `node scripts/third-party-notices.mjs --check` writes nothing and fails when a dependency was added, removed or moved without its credit. It runs in `ci:local` with its test (`scripts/third-party-notices.test.mjs`). The hosted `ci.yml` does not run it.

## 9. Security updates, newest first

From `git log --grep "security update\|RUSTSEC\|advisor"` and the commits they point to.

| Date | Commit | What |
|---|---|---|
| 2026-12-05 | `c1cf72f` | `ci:local`'s `auditIgnores` got RUSTSEC-2026-0620; the lockstep test now holds `scripts/ci-local.mjs` too. |
| 2026-12-05 | `4c79b6d` | `wasmtime` 50.0.2 → 50.0.4 (RUSTSEC-2026-0633, -0634, -0635), `cookie` 0.18.1 → 0.18.3 (RUSTSEC-2026-0594), `curve25519-dalek` 5.0.0 → 5.1.0 (RUSTSEC-2026-0620), `pin-project-lite` off the yanked 0.2.17 to 0.2.19. One exception: 4.1.3's RUSTSEC-2026-0620. The hosted CI had not been green since 2026-09-28. |
| 2026-11-18 | `45436c8` | Roadmap 17.5u: `rust-version` 1.97; `wasmtime` 50, `russh` 0.65, `rusqlite` 0.43, `opendal` 0.59 (`suppaftp` 10), Tauri 2.12 with the updater 2.14 (`zip` 9.7); `cargo deny` clean, stale ignores removed, the unmaintained recorded. |
| 2026-11-17 | `9aced8c` | Patch-level fixes: `rustls` 0.23.38 → 0.23.46, `rustls-webpki` 0.103.13 → 0.103.17, `tokio` 1.52.1 → 1.54.1, `zstd` 0.13.3 → 0.13.5 (`zstd-safe` 7.4.1, `zstd-sys` 2.1.3), `webpki-roots` and `webpki-root-certs` 1.0.7 → 1.0.12, `ctutils` 0.4.2 → 0.4.8, `wasmtime` 47.0.3 → 47.0.4. |
| 2026-08-22 | `02dbfc4` | Every npm advisory in both frontends cleared (45 → 0). |
| 2026-08-18 | `8155b12` | RUSTSEC-2026-0222 cleared by `wasmtime` 44 → 47.0.3; its exception left all three lists. |
| 2026-08-18 | `a5a5a77`, `8ebcc21` | `cargo vet` green again; the release-gate `vet` job added. |
| 2026-07-26 | `12db3ca` | Rust pinned to 1.97.1; CI's toolchain action points at it. |
| 2026-07-01 | `4e5b913` | `anyhow` 1.0.103 (RUSTSEC-2026-0190). |
| 2026-06-28 | `252fbe3` | RUSTSEC-2024-0429 (`glib` 0.18) ignored; since removed. |
| 2026-06-21 | `449a0f2` | `russh` 0.60.3 (RUSTSEC-2026-0154); RUSTSEC-2026-0173 ignored. |
| 2026-06-21 | `83423f0` | Off a yanked `aes`, to 0.9.1. |
| 2026-04-30 | `403396a` | Drift fix: `ci.yml`'s `cargo audit` lacked `--ignore RUSTSEC-2026-0097`, which `deny.toml` had. |
| 2026-04-26 | `c84611c` | The Phase 42 triage: `fuser` 0.15 → 0.17 (RUSTSEC-2021-0154), the `rsa` acceptance re-checked (`docs/SECURITY_BACKLOG.md`). |
| 2026-04-16 | `012aaa4` | `rand` dev-dependency to 0.9 for RUSTSEC-2026-0097. |
| 2026-04-16 | `4ef4d35` | Tauri 2.x's transitive unmaintained advisories ignored (Phase 0). |

## 10. Open items

- **`cargo vet`'s backlog.** Red on every push; a tag cannot build until it is green. The project's own `audits.toml` is empty. The count is *unknown*.
- **No `pnpm audit` gate,** and no record of a run since 2026-08-22.
- **The notices gate runs only locally,** not in the hosted `ci.yml`.
- **RUSTSEC-2021-0154** sits in both audit lists though its crate left (section 5).
- **Stale comments in `deny.toml`:** the RSA call sites (section 3.5) and the `[licenses]` header (section 3.2).
- **How `freally-window-picture`'s GPL-3.0 passes the licence check** is *unknown* (section 3.2).
- **Exceptions waiting on others:** a constant-time `rsa`; `age` moving off `curve25519-dalek` 4.x and `rand` 0.8; `battery` (`nix`, `mach`); `compio` (`paste`); `winfsp_wrs` (`registry`); a `quick-xml` 0.39 patch; Tauri moving to `zbus` 6; `blake3` widening its `arrayref` requirement; `chrono` → `jiff` (a change of the project's own).
