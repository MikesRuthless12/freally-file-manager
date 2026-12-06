> Rebuilt 2026-12-05 from `.github/workflows/release.yml`, `ci.yml` and `visual-smoke.yml`, `scripts/ci-local.mjs`, `scripts/check-legal-flags.mjs`, `xtask/src/release.rs` and `sidecar.rs`, `apps/freally-ui/src-tauri/tauri.conf.json`, `packaging/`, `tests/smoke/phase_16_package.rs` and `phase_18_e2e.rs`, `docs/ROADMAP.md` (*BEFORE GOING PUBLIC*, *HOSTED CI*, *THE WEBKIT LEG*, *THE RC MARK*, *THE OWNER'S GUIDED PASS*, 17.5k, 17.5m), `Freally-File-Manager-Feature-Roadmap.md` (*THE PHASE CLOSEOUT*), `docs/legal-review.md` and the owner's standing rules in the global `CLAUDE.md`; the original was lost on 2026-11-26.

# Freally File Manager — Release Checklist

What a release is today, and the steps, in order. A release here is **a version built, tested and kept on the owner's PC**. Nothing built is published. The owner's current rules come first, and they override every older line in this repository: `release.yml`'s header, the README's *Installing* section, the roadmap's old *downloads on GitHub Releases* and Polar plans.

Tick each box only on evidence: the run's log, the spec, the commit. **Never claim a step you did not run.** A step not run says so, and why.

---

## 0. The rules that override everything older

- ⛔⛔ **No installer on GitHub, ever** (the owner, 2026-12-05: *"i don't want anyone to be able to download any installers right now from github, and never post them on github"*). No `.msi`, `.exe`, `.dmg`, `.app`, `.AppImage`, `.deb`, `.rpm`, updater bundle or archive of a build:
  - not as a release asset, published or draft;
  - not as an Actions artifact (anyone signed in to GitHub can download a public repository's artifacts);
  - not committed, and not a Pages file.

  Test screenshots and logs are not builds.
- ⛔ **The builds are the owner's alone, on his PC.** They are built there, tested there (the app leg runs on them, so he tests exactly what a user would get) and kept there through every clean of `target/`. They are never `git add -f`'d and never uploaded anywhere.
- **People build it themselves** from the source (`docs/DEVELOPER_GUIDE.md` § 3.5). freallyproducts.com offers no download; a Download page comes only when the owner says so, after his own complete testing.
- **Nothing paid, ever.** No paid certificate, no Apple Developer Program, no Azure Trusted Signing, no paid store or service (`docs/SIGNING_UPGRADE.md`).
- **Nothing flagged is released.** `node scripts/check-legal-flags.mjs` exits 1 while `docs/legal-review.md` has a row whose verdict is `flagged`.
- **The developer tools stay off** in what a user runs (`docs/DEVELOPER_GUIDE.md` § 14).

### ⚠ The state of `release.yml` today: never run it, never push a release tag

`.github/workflows/release.yml` was written for the old plan, and it **uploads installers to GitHub**:

| Where in `release.yml` | When | What it uploads |
|---|---|---|
| job `build`, step *Upload to GitHub Release* (`softprops/action-gh-release@v2`, `make_latest: true`) | a `v*.*.*` tag | every installer and signature in `release-staging/*`, as release assets |
| job `build`, step *Upload build artifacts (dry-run)* (`actions/upload-artifact@v4`, named `freally-<label>`) | a run by hand (`workflow_dispatch`), not a tag | the same files, as an Actions artifact |
| job `publish-updater-manifest` | a `v*.*.*` tag | the release notes, and `latest.json` (`gh release upload`) |

The roadmap's *BEFORE GOING PUBLIC* section records it as uploading the installers as an Actions artifact on a tag; the file itself does more on a tag, as above. Either way, it breaks the rule. So:
- ⛔ **No `v*.*.*` tag is pushed**, and `release.yml` is not run or dispatched, until it is changed to keep nothing (no artifact, no release upload, not even a draft).
- A `v*.*.*` tag also starts `visual-smoke.yml`. That workflow uploads only panel screenshots, which are allowed.
- The five draft releases already on GitHub (`docs/legal-review.md`: *"Releases: five, all drafts"*) stay drafts, visible only to the owner, until he says otherwise.

---

## 1. Before any release build

- [ ] **200 GB free on C:** (the owner, 2026-12-01). Read it first: `[math]::Round((Get-PSDrive C).Free/1GB,1)`. Under 200 GB, no release build starts. Say so, and offer what could be cleared. Nothing is deleted without his word.
- [ ] **Free memory stays over 4 GB** with every session's work running. Read it: `powershell -NoProfile -Command "[math]::Round((Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory/1MB,1)"`. A fat-LTO release link takes 4 to 6 GB. Wait if it would not fit.
- [ ] **At most two CI runs at once** on this PC: `powershell -NoProfile -File C:\Users\miken\.claude\ci-slots.ps1` (`-Wait` to wait for a slot).
- [ ] **The work is batched.** Many fixes, then one release build, never one per small fix.
- [ ] **No other File Manager is running** before the app leg (it refuses to start beside one, `162b8fd`). Close only what you started.

## 2. The version

The version is set in each of these, all at once (`node scripts/version.mjs` is not in the repository yet, so by hand):

| File | Field |
|---|---|
| `Cargo.toml` | `[workspace.package] version` (every crate inherits it) |
| `apps/freally-ui/src-tauri/tauri.conf.json` | `version` |
| `apps/freally-ui/package.json` | `version` (and its `description`) |
| `packaging/` | the display names (`freally.desktop`, the Flatpak and Chocolatey headers, the Finder Sync extension's `Info.plist`) |

⚠ The packaging channels' own version fields still say **1.0.0** while the app is 1.1.0: winget's `PackageVersion`, Chocolatey's `<version>` and its install script, the Homebrew cask's `version`, the AUR's `pkgver`, and the Flatpak appdata's `<release version>`. Every one of them also downloads from a GitHub Releases URL. They are not submitted anywhere (§ 8).

**And the docs, before the CI** (its gates read them):
- [ ] `docs/CHANGELOG.md` (Keep a Changelog);
- [ ] the public changelog `scripts/site/changelog.md` and its languages in `docs/i18n/changelog/`;
- [ ] `docs/ladder.json`;
- [ ] the roadmap's ticks, with the commit named;
- [ ] `README.md`, `docs/ARCHITECTURE.md`, `docs/SECURITY.md` when the threat model changed, `EULA.md` when behaviour changed;
- [ ] every new Fluent key in all 18 locales;
- [ ] `docs/documentation.html` current;
- [ ] the site rebuilt: `node scripts/build-docs-site.mjs`.

## 3. The gates, green

- [ ] **The local CI:** `node scripts/ci-local.mjs`, every gate (`docs/DEVELOPER_GUIDE.md` § 5). It includes the legal gate and its test, the notices gate, fmt, `xtask i18n-lint` and `overlay-lint`, clippy `-D warnings`, `cargo test --workspace`, the helper's spawn smoke, `cargo deny` and `cargo audit`, the Tauri debug build, the unit tests, the five kits and the family art, and the three site gates.
- [ ] **The window's other gates:** `pnpm --dir apps/freally-ui check` and `pnpm --dir apps/freally-ui test:e2e` (the browser leg).
- [ ] **`cargo vet --locked`**, clean: the tagged release requires it (`release.yml`'s first job), though it is non-blocking on a push. A version is vetted by an audit, never a blanket exemption.
- [ ] **The legal gate:** `node scripts/check-legal-flags.mjs` prints *no open flag*. ⚠ `cargo run -p xtask --release -- release` does **not** run it, so run it before every local release build.
- [ ] **The notices:** `node scripts/third-party-notices.mjs --check`.
- [ ] **The hosted runs** on the pushed commit (`ci.yml`: Linux and Windows while private, macOS too once public): read and reported. Never claim a macOS result that did not run on macOS.
- [ ] **Optional, in one pass:** `cargo run -p xtask -- qa-automate` (`QualityAssuranceChecklist.md`'s automatable items).
- [ ] **Every run reported gate by gate:**
  - each gate as it ends, with the next gate and its time on the last comparable run;
  - at the end, *N of M green* and the total against the last run;
  - each run logged to `C:\Users\miken\.claude\ci-logs\Freally File Manager\<leg>-<full|only>-YYYYMMDD-HHMM.log`, watched and reported with `node C:\Users\miken\.claude\ci-gates.mjs watch|report <log>`;
  - red gates fixed (each with a test watched failing first), then re-run alone (`--only=…`).

## 4. The closeout, step by step

Every phase closes with these steps, in order (the feature roadmap's *THE PHASE CLOSEOUT*, brought up to the owner's current rules):

1. [ ] **`/simplify`** over the phase's whole diff; fix everything it finds.
2. [ ] **`/code-review` + `/security-review`**; fix every bug, each with a test watched failing first.
   - The session does all three reviews itself, in slices, never handing them to agents.
   - Per slice: all three reviews, then every fix, then the next slice.
   - The Done block says how the slices were cut.
3. [ ] **The version and the docs** (§ 2).
4. [ ] **The local CI green** (§ 3).
5. [ ] **Linux:**
   - the hosted Linux run, read;
   - the local Linux runner (`docker/linux-parity`, `docs/DEVELOPER_GUIDE.md` § 6) runs when GitHub is down, and once at each RC mark;
   - never beside another Docker run when free memory is short.
6. [ ] **The release app, built and installed on the owner's PC.** Build it (§ 5). Install it from its own installer, once older copies are removed; the UAC click is the owner's. (`node scripts/install-app.mjs` is not in the repository yet, so this is done by hand, and the record says so.)
7. [ ] **The whole app leg on the release build** (§ 6), owner's word or not: every feature of the entire app, every benchmark within its threshold.
8. [ ] **Commit and push**, Conventional Commits; never `--force` or `--no-verify`. Whether a commit carries `[skip ci]` follows the roadmap's *HOSTED CI* section (TASK-CI1).
9. [ ] **No release tag pushed** while `release.yml` uploads anything (§ 0). A tag is pushed only once that file keeps nothing, and then `gh run list` shows what started.
10. [ ] **Keep the builds, clean the rest of `target/`.** `C:\Users\miken\.claude\target-prune.py plan <target>` first, then `prune`. It keeps each profile's programs, its `bundle/` installers and the bundled plugins, and drops only build intermediates and caches. A clean that can't tell them apart copies them out of `target/` first.
11. [ ] **Close on paper:**
    - the closeout record, every step with its evidence;
    - `docs/bug-fixes.md` written again from the history (Freally Bugs' `fixes/harvest.py`);
    - the handoff, the roadmap's ticks, `Live-To-Do-List.md`;
    - every doc committed and pushed (`git add -f` where `.gitignore` lists it).

    The docs site is published only on the owner's word (§ 8).

## 5. Building the release on the owner's PC

```sh
node scripts/check-legal-flags.mjs                                  # nothing flagged
cargo run -p xtask -- stage-helper --target x86_64-pc-windows-msvc  # the helper, the shell extension, the menu package
cargo run -p xtask --release -- release --target x86_64-pc-windows-msvc   # pnpm tauri build --bundles msi,nsis
```

- **What it makes:** with `--target`, the installers are under `target/x86_64-pc-windows-msvc/release/bundle/` and the program is `target/x86_64-pc-windows-msvc/release/freally-file-manager.exe`. `--dry-run` prints the command and does nothing.
- **The Windows SDK** is needed for the Windows 11 menu package (`makeappx`, `signtool`): it is packed and signed with the build machine's own key (`docs/SIGNING_UPGRADE.md`).
- **The updater's signature:** with `createUpdaterArtifacts: true`, `tauri build` signs the updater bundle with `TAURI_SIGNING_PRIVATE_KEY`. Without the key in the environment, the build ends with the updater-signing error after the installers are made.
- **Run it hidden, with its output in a log**, never in a window that pops up on the owner's screen.
- **Never stop cargo mid-run.**

## 6. Testing the build

- [ ] **The app leg:**
  - `pnpm --dir apps/freally-ui test:e2e:app` builds and drives the release app;
  - in `apps/freally-ui`, `node scripts/e2e-app.mjs --no-build` (or `--exe <path>`) drives one already built;
  - `--own-target` builds into `target/e2e-build`, beside a release the owner is running;
  - every feature in `e2e/app/coverage.json` must pass at least once, and the run takes under 15 minutes, measured every run;
  - it takes the screen and the mouse: ask the owner first when he is at the PC.
- [ ] **The install round trip, by hand, per OS:** install, copy 10 000 files with BLAKE3 verify, secure-delete the source, open the history, export the CSV, uninstall. What runs between install and uninstall is automated in `tests/smoke/phase_18_e2e.rs` (`tests/smoke/phase_18_e2e_win.ps1 --full`); install and uninstall are this manual step.
- [ ] **The elevated retry's consent prompt:** `docs/MANUAL-UAC-TEST.md`.
- [ ] **Explorer's copy handler on the real desktop:** in `apps/freally-ui`, `node scripts/explorer-pass.mjs --no-build` (it takes the screen).
- [ ] **macOS and Linux:**
  - rows in `Live-To-Do-List.md` unless they really ran there;
  - the WebKit leg covers the interface at the RC marks;
  - the owner has no Mac, so a macOS result exists only if a hosted macOS run produced it.

## 7. The RC mark: `v1.0.0-rc` and `v2.0.0-rc`

At the closeout of the phase whose rung is the RC (or, where the ladder names none, the phase that tags the `.0.0`, before its tag). The parts, in order; every finding fixed with a test watched failing first:

1. [ ] **`/simplify` over the whole tree**, every file, in slices.
2. [ ] **`/code-review` + `/security-review` over the whole tree**, together, in slices.
3. [ ] **The wiring check:**
   - every control, command, setting, menu item, shortcut and message traced from the interface to its handler and back (in `apps/freally-ui`, `node scripts/wiring-map.mjs`);
   - nothing dead, unwired, doing other than it says, or left on a mock;
   - the list goes in the Done block.
4. [ ] **The release app tested in full, on release builds only:**
   - the full CDP app leg on the owner's PC, every feature and every benchmark;
   - the WebKit leg in the Linux container (`RUN_WEBKIT=1`; `docs/DEVELOPER_GUIDE.md` §§ 4.4 and 6), a minute or two, never 30 to 45 minutes;
   - whatever neither leg reaches becomes a named `Live-To-Do-List.md` row, with why.

   The WebKit run goes through whole. At 50 %, its red tests are fixed and re-run by themselves, in parallel where the machine has the room. At the end, the second half's the same way. Then only what a re-run left red, until nothing is.
5. [ ] **`Live-To-Do-List.md` ticked from the runs**, each ticked row naming the spec and the run. The rows that need a person go at the top, labelled *needs you* or *needs you watching*, with why; *another OS* rows are listed apart, never counted as done.
6. [ ] **The owner's guided pass** (`pnpm --dir apps/freally-ui test:guided`), at the `v1.0.0` RC only, after parts 4 and 5:
   - the app sets each open row up and performs it on the release window, over and over, while a message box says what is shown and what is right;
   - **OK** moves on; *Something's wrong* keeps a note and a screenshot; *Let me try* hands him the controls;
   - every answer is written as it is given, so a pass resumes where it stopped, and the list's counts are updated after each one.

**The sweep and the guard, in every per-feature test of both legs:**
- **The sweep:** every option, radio, toggle (both ways), slider end, tab, menu item and button of a feature is worked, and each change read back.
- **The inventory:** any control or bridge command no test worked fails the run.
- **The guard:** any console error, exception, rejected promise, failed bridge call, error banner or crash report fails the test, and so does anything new in the app's own fault reports.
- **The limits:** debug assertions stay with the debug-build tests in `ci:local`; edge inputs stay with the edge-case suite; what no browser reaches stays a row.

## 8. Publishing: nothing built goes anywhere

- [ ] **No installer is uploaded**: not to GitHub (§ 0), not to freallyproducts.com, and not to winget, Chocolatey, Homebrew, Flathub or the AUR. The manifests in `packaging/` stay unsubmitted: they download from GitHub Releases, which hold no published release.
- [ ] **The in-app updater stays as built, and finds nothing.** Its endpoint is `…/releases/latest/download/latest.json` on GitHub (`tauri.conf.json`), and no update file is published until the owner decides where the files live. Only he points it elsewhere (`docs/SIGNING_UPGRADE.md`).
- [ ] **The docs site, on the owner's word only:**
  - from Freally Bugs, `.venv\Scripts\python publish.py --dry` first;
  - its exact file list checked: no private Markdown from `docs/` in it, and no download (`node scripts/check-no-downloads.mjs`);
  - then `.venv\Scripts\python publish.py`.
- [ ] **When downloads come back** (only on the owner's word, after his own complete testing of the release build: `Live-To-Do-List.md`, the CDP app leg at `v1.0.0` and his own passes, as many times as it takes):
  - he says where the files live, at the time;
  - the product's Download page on freallyproducts.com is the only door, and the app's updater reads from the same place;
  - `docs/legal-review.md` holds no open flag.
