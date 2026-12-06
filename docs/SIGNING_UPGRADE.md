> Rebuilt 2026-12-05 from `.github/workflows/release.yml`, `apps/freally-ui/src-tauri/tauri.conf.json` and `tauri.windows.conf.json`, `scripts/build-updater-manifest.sh`, `xtask/src/release.rs` and `sidecar.rs`, `apps/freally-ui/src-tauri/src/updater.rs` and `shell_package.rs`, `tests/smoke/phase_16_package.rs`, `README.md` (*Installing*), `docs/bug-fixes.md` (commits `0b596db`, `6b0aa0c`), `docs/legal-review.md` and the owner's rule *Free to make, too* in the global `CLAUDE.md`; the original was lost on 2026-11-26.

# Signing: what is signed today, and the free path

This file kept its old name from when it planned paid signing upgrades. Those paid paths are retired: under the owner's rule, nothing is ever paid for. What follows is what is signed today, how, with which key, and the free path for each platform (Windows, macOS, Linux).

> The owner, 2026-11-30: *"i don't want to pay for Windows/macOS certificate signing ever"*; *"i want everything i get/anything to do with any project now and from this point forward to always be free to attain by me and everyone else"*.

No installer is published today (`docs/RELEASE_CHECKLIST.md` § 0). Signing matters for the builds on the owner's PC now, and for downloads only when he brings them back.

---

## 1. What is signed today

| What | Signed? | How | Key |
|---|---|---|---|
| The updater bundles (NSIS `-setup.exe`, `.AppImage`, macOS `.app.tar.gz`) | **Yes** | **MiniSign** (Ed25519), by `tauri build` with `bundle.createUpdaterArtifacts: true`; a detached `.sig` beside each | The updater key (§ 2) |
| macOS `.app` and `.dmg` | **Ad hoc only** | `APPLE_SIGNING_IDENTITY: "-"` in `release.yml`; `bundle.macOS.signingIdentity: "-"` and `hardenedRuntime: true` in `tauri.conf.json`; `xtask release` sets `APPLE_SIGNING_IDENTITY=-` on a macOS host or a darwin target | None: a self-contained signature, no identity |
| The Windows 11 menu package (`freally-shell.msix`) | **Yes, self-signed** | `makeappx` then `signtool sign /fd SHA256`, in `xtask stage-helper` | The build machine's own key (§ 3) |
| Linux `.AppImage`, `.deb`, `.rpm` | **Only if a key is set** | `release.yml` step *Linux GPG sign*: detached, armoured `gpg` signatures when the `GPG_SIGNING_KEY` secret exists; otherwise skipped (*"this is the free-first default"*) | Whether that secret exists: *unknown* |
| Windows `.msi` and NSIS installer, `freally-file-manager.exe`, `freally-helper.exe`, `freally_shellext.dll` | **No** | Unsigned | None |
| Git tags | **No** | Annotated, not GPG-signed (the feature roadmap's closeout, step 8) | None |

**What a person sees** (the README's *Installing* section):
- **Windows:** the installers are unsigned, so SmartScreen warns on first run.
- **macOS:** ad-hoc signed and not notarized, so Gatekeeper asks for right-click ▸ Open on the first launch; later launches are silent.
- **Linux:** packages are unsigned unless the GPG step ran.

---

## 2. The updater's MiniSign key

- **The public key** is `plugins.updater.pubkey` in `apps/freally-ui/src-tauri/tauri.conf.json`: base64 of a minisign public key, key id `C05A1979353327ED`. `tests/smoke/phase_16_package.rs` pins it (`UPDATER_PUBKEY`), so a stray edit or a placeholder fails the build.
- **Its history:**
  - Before the key existed, `createUpdaterArtifacts` was turned off until a MiniSign key pair was provisioned.
  - On 2026-06-27 the first private-key secret proved malformed: not valid base64, and the v0.19.84 release build failed at its signing step. A fresh free Ed25519/minisign pair was generated, and both repository secrets and the public key were replaced (`0b596db`).
  - The test's pin followed the next day (`6b0aa0c`).
- **The private key** is two GitHub Actions secrets, `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`, which `release.yml` passes to `tauri build`.
  - It is **never committed**: `docs/legal-review.md` records that no key file was ever committed.
  - Whether a copy is kept off GitHub, and where: *unknown*.
  - Without the key in the environment, a local `tauri build` makes the installers and then stops at the updater-signing step (`docs/bug-fixes.md`, 2026-07-01: *"the only remaining local error is updater signing, which needs the CI-only TAURI_SIGNING_PRIVATE_KEY"*).
- **How a client checks it.** `tauri-plugin-updater` installs only an artifact whose signature matches the public key (`updater.rs`: each platform's entry carries its *"Minisign signature of the artifact, base64-encoded"*). Plain HTTP is refused (`dangerousInsecureTransportProtocol: false`), and Windows installs in `passive` mode. The app's own layer (`updater.rs`) parses the manifest, compares versions, and throttles the automatic check to once in 24 hours.
- ⛔ **Kept, never removed** (the owner's rule for every app's updater): the updater's code and its signing stay, and its keys are never committed.

### 2.1 Where the update files would come from

- **The endpoint today** is `https://github.com/MikesRuthless12/freally-file-manager/releases/latest/download/latest.json`.
- `release.yml`'s `publish-updater-manifest` job builds that `latest.json` from the signed assets on the release (Windows' `-setup.exe`, Linux's `.AppImage`, the two macOS `app.tar.gz`), and uploads it to the release.
- `scripts/build-updater-manifest.sh` assembles an alternative per-channel layout (`stable`, `beta`) for a Pages-hosted endpoint (its comment names `https://releases.freally.app/…`). The live job does not call it.
- ⛔ **No update file is published today.** No release exists beyond five drafts, so the updater stays as built and finds nothing.
- Under the owner's rule, updates will come through freallyproducts.com, when he decides where the files live. **Only he points the updater at a new address**; no session moves it on its own.

---

## 3. The Windows 11 menu package's own key

Windows 11 lists only packaged commands in its first right-click menu. File Manager's package (`windows/shell-package/AppxManifest.xml`, identity `Freally.FileManager.Shell`) is a sparse one: identity only, its commands served by `freally_shellext.dll`.

1. **Making the key.** `xtask stage-helper` (`xtask/src/sidecar.rs`) packs the package with `makeappx` and signs it with the build machine's own key.
   - The key is a self-signed certificate, subject `CN=Freally File Manager` (the package's `Publisher` must match), code-signing usage, valid for 20 years.
   - It is made once, on first use, by `New-SelfSignedCertificate`.
   - It lives **outside the repository**: `FREALLY_SHELL_PFX`, else `%LOCALAPPDATA%\Freally\signing\freally-shell.pfx`.
   - Its PFX password is a fixed string in `sidecar.rs`, so the file's place on the build machine is its only protection.
2. **What ships.** The certificate (`freally-shell.cer`) is exported beside the package into `src-tauri/binaries/` (git-ignored), and `tauri.windows.conf.json` bundles both with the app.
3. **Trusting it.** When the person turns the first menu on, one elevated run (`--trust-shell-package`, Windows asks) adds that certificate, the one beside the app and nothing else, to Trusted People for every account (`certutil -f -addstore TrustedPeople`). The package itself is then installed for the user, and an update re-installs it without asking (`src-tauri/src/shell_package.rs`).

This costs nothing, and it is a trust the person grants on their own machine; it is not a publisher's certificate.

---

## 4. The free path, platform by platform

| Platform | Today | The free path (the owner's rule) |
|---|---|---|
| **Windows** | Installers and programs unsigned; the menu package self-signed | **The SignPath Foundation's free signing for open-source projects, to be verified.** Its terms are read and the application made by the owner himself: a session never signs up or accepts terms. The repository is still private (the roadmap's *BEFORE GOING PUBLIC*), and the route is for open-source projects. **Until then, or if it does not fit: unsigned, with instructions** for getting past SmartScreen, beside the download |
| **macOS** | Ad hoc (`APPLE_SIGNING_IDENTITY: "-"`), not notarized | **Stays ad hoc and not notarized.** Notarization needs Apple's paid Apple Developer Program. The steps to open it (right-click ▸ Open on first launch) go beside the download |
| **Linux** | GPG signatures only when `GPG_SIGNING_KEY` is set | **Its own GPG key, free.** `release.yml` already signs when the secret exists. ⚠ That step runs only in the hosted workflow, which is not run today (`docs/RELEASE_CHECKLIST.md` § 0); a local build has no GPG step |
| **The updater** (all three) | MiniSign, Ed25519 | **Stays as it is**, free, its keys never committed |

Wherever something would cost money, the session says so and offers the free way. It never pays, signs up, or accepts terms itself.

---

## 5. The paid paths, retired

The bottom of `release.yml` keeps two commented-out jobs, as a record:

| Job | Service | Its stated cost |
|---|---|---|
| `windows-sign` | **Azure Trusted Signing** (`Azure/trusted-signing-action@v0.4.0`) | ~$10 a month |
| `macos-notarize` | Apple notarization (`xcrun notarytool submit`), which needs the **Apple Developer** Program | $99 a year |

- Their comments (*"Keep commented until revenue justifies the subscription"*, *"TODO: enable when …"*) and `release.yml`'s header (*"Enabling them is a secret-management change"*) date from the old plan.
- ⛔ Under the owner's rule they are **never enabled**.
- The README's *Installing* section and `packaging/README.md` still call them "upgrade paths": read them as retired.
- **A tripwire holds it.** `release_workflow_has_no_live_paid_tokens` in `tests/smoke/phase_16_package.rs` fails the build if any uncommented line of `release.yml` names a paid-signing token. Those tokens are Apple's certificate, team and ID secrets, `DEVELOPER_ID_APPLICATION`, `notarytool submit`, Azure's tenant and client secrets, `Azure/trusted-signing-action`, a Windows PFX secret, and `signtool.exe sign`.

---

## 6. The checks that hold all this

`cargo test -p freally-ui --test phase_16_package -- --nocapture`:

| Test | It holds |
|---|---|
| `release_workflow_has_no_live_paid_tokens` | No paid signing outside comments |
| `release_workflow_runs_on_free_runners` | Only GitHub's free hosted runners |
| `release_workflow_triggers_only_on_tags_or_manual` | Never a blanket `on: push` |
| `tauri_conf_uses_ad_hoc_codesign` | `signingIdentity: "-"`, and the pinned MiniSign public key |
| `tauri_conf_bundles_the_privileged_helper`, `every_build_workflow_stages_the_sidecar` | The helper ships, staged before every build |
| `the_windows_installer_refuses_a_downgrade` | `allowDowngrades: false` |
| `packaging_manifests_exist_and_are_non_empty` | Every packaging manifest is present |
| `signing_upgrade_doc_covers_each_platform` | This file names Azure Trusted Signing, Apple Developer, `GPG_SIGNING_KEY`, MiniSign and `APPLE_SIGNING_IDENTITY` (skipped where the file is absent) |
| `xtask_release_subcommand_wired_up` | `xtask release` exists |
| `installer_license_matches_the_repo_license` | The installer's licence is the repository's |
