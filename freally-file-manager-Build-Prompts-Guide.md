> Rebuilt 2026-12-02/05 from the roadmaps, git history, tags, changelog and handoffs; the originals were lost on 2026-11-26.

# Freally File Manager — Build Prompts Guide

> **Started again 2026-12-02.** This app's guides (`CopyThat2026-Build-Prompts-Guide.md`, 86,733 bytes, and `…Guide2.md`, 305,053 bytes) were lost on Thanksgiving night 2026. They were never in git, the Nov 26 snapshot holds them as zeros, and no Claude session record on this PC has their text. `docs/ROADMAP.md` (*Docs lost on Thanksgiving night*) lists every file lost with them. This guide holds prompts from 2026-12-02 on. The roadmap and `CLAUDE.md` (the owner's global rules) stay the authority.

Every prompt runs under the owner's standing rules. The ones that bite most often:
- never delete anything without his word at the time;
- never touch E: unless he says so, live;
- docs committed and pushed;
- every CI run reported gate by gate;
- the app leg and any screen turn only with his OK;
- legal, disclosed and free;
- never write a sample pack's name.

---

## Prompt — prove the one-job and ask-by-default fixes (2026-12-02)

*Status, 2026-12-05 (from `docs/ROADMAP.md` › THEN — 2026-12-02 night): **done**, except the WebKit `copy.one-job` in the Linux leg. `72-one-job.spec.ts` passed on the release build 2026-12-02 23:54 (6 passed, 1 skipped, 8.9 s); the rail's "75 items from Downloads" in all 18 locales (`103b1f2`); the whole app leg 113 of 113 on 2026-12-03 02:28 in 591.4 s.*

```text
You are working on Freally File Manager. Read docs/ROADMAP.md › "THEN — 2026-12-02 night" first.
Two critical fixes are pushed and unproven on the release app: one job for a copy or move of several items (ccd325a) and a job with no clash rule asks (1786f8e, 54f7845).
1. Ask the owner before anything that takes the screen. With his OK: build the release (pnpm tauri build --no-bundle; check 200 GB free on C: and 4 GB of RAM first), then run e2e/app/72-one-job.spec.ts by itself, then the whole app leg, reported gate by gate against the last comparable run.
2. Fix anything red with a test watched failing first; re-run only what was red.
3. Name a job of several items in the rail as "N items from <folder>" in every locale, with a unit test and the app-leg check.
4. Tick the roadmap rows the runs proved, naming the spec; commit and push [skip ci].
Report: what each run proved, the times against the last run, anything still unproven.
```

---

## Prompt — TASK-DH1, the default delete handler (2026-12-02)

*Status, 2026-12-05: **open** (`docs/ROADMAP.md`, TASK-DH1 unticked; no commit yet). Still the prompt to use. Since it was written: the repository is AGPL-3.0-only (2026-12-04) and `docs/legal-review.md` exists (TASK-LEGAL1, `87667fd`): step 6 adds the feature's row to that register.*

```text
You are working on Freally File Manager. Read docs/ROADMAP.md › "TASK-DH1 — THE DEFAULT DELETE HANDLER" in full: the owner's words, what is reused, the safeguards, Verify.
Build it in this order, each step with its tests watched failing first:
1. The runner's delete jobs: JobKind::Delete (Recycle Bin or permanent) and JobKind::SecureDelete (crates/freally-secure-delete), one job for the whole selection through shell::job_plans, one history row, the count and the bar over every file, pause and cancel. They fail today ("not wired into the Phase 5 runner yet").
2. Settings ▸ Delete: secure delete (the default, the owner's word) with its method, to the Recycle Bin, or permanently; and Settings ▸ Shell's delete engine (Windows / Freally / Ask) beside the paste engine, with its first-run question.
3. The confirmation before every secure delete (how many, how big, cannot be recovered), the SSD advisory, and elevation for protected files through the existing elevate path, as Explorer asks. Never silently.
4. The DLL: wrap DeleteItems and DeleteItem and read SetOperationFlags in crates/freally-shellext/src/interceptor.rs; plan() hands a pure delete batch to Freally (a new "delete" verb in spawn_handoff); anything unknown goes to Windows untouched; no panic in Explorer.
5. Specs: the DLL's planning tests, the hand-off argv, the runner's jobs (a secure delete's bytes overwritten before the unlink, through a test hook), an app-leg spec on scratch files only, a WebKit test of the confirmation and settings, and docs/MANUAL-UAC-TEST.md for the owner's manual UAC pass.
6. docs/legal-review.md: the feature's verdict and its reason. USER_GUIDE and the site's pages say what the handler does, and that only the Recycle Bin can be undone.
Ask the owner: the default method (suggest NIST 800-88 Clear, one pass), and whether a drag to the Recycle Bin is caught too.
Commit and push [skip ci] at the end of each step. Report the steps done, the tests added (and which you watched fail), and anything left for the owner.
```

---

## Prompt — TASK-DOCS1, rebuild the lost docs (2026-12-02)

*Status, 2026-12-05: **open, in progress.** This guide is its step 2 (rebuilt 2026-12-05). The eight `docs/` files (step 3) and the partly recovered docs (step 4) are not yet written; none of the eight is in `docs/` today.*

```text
You are working on Freally File Manager. Read docs/ROADMAP.md › "TASK-DOCS1 — rebuild the lost docs" in full: what was lost, the sources in order, what to write.
Rebuild every lost doc IN FULL, never a summary, from what survived, and say so in each doc's first line (Rebuilt <date> from …; the original was lost on 2026-11-26). Invent nothing: a fact no source holds is left out or marked unknown.
1. Read the sources: the code; GitHub's own history (gh, read only: releases and notes, every remote branch and tag compared with git log --all, PRs, issues, Actions logs); git log and the tags v0.19.84 … v1.1.0; docs/CHANGELOG.md and the site's pages (changelog.html, features.html, documentation.html, ladder.json); the roadmap, the feature roadmap, README, the QA checklist, the handoffs and the surviving docs.
2. Write freally-file-manager-Build-Prompts-Guide.md in full: a prompt per phase (0–53) and per 17.5 step with its version and whether it is done (done ones as a record: what was asked, what was built, the commit), the closeout prompt, the future-ladder prompt, session hygiene and troubleshooting, in the form of the owner's other guides (Capture, Flipcopy, Handscore) and his uniform roadmaps (MIDI Master, Wavelyne, Flipcopy: docs/product-roadmap.md).
3. Write the eight docs (DEVELOPER_GUIDE, FAQ, PERFORMANCE_TUNING, RELEASE_CHECKLIST, RESEARCH_PHASE_39, SECURITY_REVIEW_PREP, SIGNING_UPGRADE, dependency-audit) from the sources the roadmap names for each, under the owner's rules (free, nothing paid, legal and disclosed).
4. Also fill the parts the partly recovered docs lost (their ⟦RECOVERY …⟧ marks: QualityAssuranceChecklist.md, ARCHITECTURE.md, BENCHMARKS_PHASE_42.md, PEERJS_REPLACEMENT_PLAN.md, RESEARCH_PHASE_40.md, RESEARCH_PHASE_42.md and the rest), marking what was rebuilt.
5. docs/documentation.html lists the public ones; planning docs stay off the site. Commit (git add -f where .gitignore names them) and push [skip ci]; tick TASK-DOCS1 naming the commit.
Report: each doc, its size, the sources it came from, and what stayed unknown.
```

⚠ Two lines in that prompt predate later rules: step 3's `RELEASE_CHECKLIST` row in the roadmap still says *downloads on GitHub Releases only*, and `SIGNING_UPGRADE` once described paid certificates. Both are overridden by *Current rules* below: no installer anywhere public, nothing paid.

---

## How this guide was rebuilt, and how to read it

**Sources, in the order they were trusted:** `docs/ROADMAP.md` (4,871 lines: its ticks, Done notes and next-session blocks); `git log` of `main` (720 commits on 2026-12-05) and the six tags; `docs/ladder.json`; `docs/CHANGELOG.md` and the site's changelog (`scripts/site/changelog.md`); `Freally-File-Manager-Feature-Roadmap.md`; `V1.1.0-HANDOFF.md`, `BUILD3-HANDOFF.md`; this project's session memory; the owner's global `CLAUDE.md`. GitHub itself (releases, Actions logs, issues) was **not** read for this rebuild. Facts no source holds are marked *unknown*.

**Done or open** is the roadmap's own tick: ✅ = `[x]`, ☐ = `[ ]`. Where git shows work the roadmap never ticked, the entry says *built, box open* and asks the next session to reconcile. It never ticks anything on its own.

**Versions** come from `git tag --contains <the phase's commit>`: the first tag that holds the work. *Unreleased* means no tag holds it yet.

### ⚠ Commit ids: the history was rewritten on 2026-12-01

The history was rewritten on 2026-12-01 (the owner's personal address scrubbed; backups in `refs/original-2026-12-01/` and `refs/original-gmail-2026-12-01/`). So **the commit ids `docs/ROADMAP.md` quotes for work before 2026-12-01 are the old ids**. They still resolve in this clone (through the backup refs), but they are not on `main`. This guide gives **`main`'s id first**, and the old id beside it: marked *roadmap* where the roadmap quotes it, `3cd0a2e` (roadmap `7089967`), and *pre-rewrite* where only the backup refs hold it. The two were matched by author date and subject: all 424 commits of the old `main` matched one-to-one.

Two more cautions:
- Some ids the roadmap gives for Phase 45 and 46 sub-phases (`fd58583`, `fbe0002`, `993152e`, `bda7113`, `8f7434b`, `93ae7a3`) exist in no ref of this clone. They are from an older rewrite; `main`'s ids are given instead.
- *BEFORE GOING PUBLIC* step 3 (the address scrub on GitHub and on this PC) will rewrite the history again. After it, match commits by subject and date, never by these ids.

### The old name

The project was **Copy That** (crates `copythat-*`, the CLI `copythat`) until **`b6275b4`** (2026-07-01, the rebrand and `v0.19.85`) and **`074e504`** (2026-07-01, every crate, folder, binary, bundle id and URL renamed to `freally`). The guides lost on 2026-11-26 were named after it (`CopyThat2026-…`). Before the first tag, the commits used other version numbers, none of them tagged:
- `2a25849` (2026-04-22) renamed the app "Copy That v1.0.0";
- `c276ac3` (2026-04-23) bumped it to "v1.25.0";
- `b687901` and `73a9861` (2026-04-26) were "release(v1.0.0)";
- `35f13d8` (2026-04-29) set it back to **0.19.84**.

Whether anything was published under those numbers is *unknown* from git.

### Three numberings, one map

The roadmap, the commits and the feature roadmap number the same work differently. Use this table before trusting a phase number:

| `docs/ROADMAP.md` | Commits and `docs/CHANGELOG.md` | `Freally-File-Manager-Feature-Roadmap.md` |
|---|---|---|
| Phases 0–38 | the same numbers (`feat(phase-NN)`) | — (before it) |
| Phase 38 follow-up: the perf series | `phase-39`, `phase-40`, `phase-41` (2026-04-26: `a0ed738`, `e70f6eb`, `9d5c65b`, `ba36c3b`, `5789a02`); the roadmap calls them "internally numbered Phase 39 / 40 / 41" | — |
| Phases 39–45 | the same numbers (2026-04-28 to 04-30) | — |
| (no roadmap phase) | `phase-46` Windows perf push (`e5ed40b`, `870261d`), `phase-47` ReFS reflink on 24H2 + IoRing scaffold (`1358f20`, `bf7ad3c`, `0433b5c`), all 2026-04-30; CHANGELOG "Phase 46", "Phase 47" | — |
| Phase 46, WASM plugins (46.1–46.7) | `phase-48` (`1287b82` … `088fe67`, 2026-05-01 to 05-07); CHANGELOG "Phase 48 (guide Phase 46)" | — |
| Phase 47, diagnostics | `phase-47` (2026-06-28) | — |
| Phase 48, server mode | `phase-48` (2026-06-28/29); CHANGELOG "Phase 49 — Server mode (guide / README Phase 48)" | — |
| Phases 49, 50, 49b–50i | `phase-49,50`, `db77163`, `300ee35`; CHANGELOG "Phase 49 (guide)", "Phase 50 (guide)", "Phase 49h–50i" | — |
| — | `b52b2a1` "Build 1" | Build 1 · FFM-M01–M08 · v0.20.0 |
| — | `c553f86` "Build 2" | Build 2 · FFM-M09–M16 · v0.21.0 (never tagged) |
| — | `ebeb6d2` "Build 3" | Build 3 · FFM-M17–M24 · v0.22.0, "the stable gate" |
| Phases 51–53 | `42cada7` "Build 4 (Phases 51-53)" | ⚠ the feature roadmap's Build 4 is something else: post-stable Phase 1, FFM-N01–N08, v0.23.0, never built. It also suggests numbering its post-stable phases 53–61, which collides with the roadmap's 51–53. |
| — | `17296f5` "Operation_Optimization", `4244b71` "Release 1.0.0" | planned v1.0.0 = Build 12 (FFM-N65–N72): overtaken; v1.0.0 shipped as the correctness release |
| Phase 17.5 (17.5a–17.5ak) | 2026-11-16 to 11-22 commits; tag v1.1.0 | Phase 8.5 · Build 11.5 · v0.31.0 (FFM-L01–L17): overtaken by v1.0.0 and v1.1.0 |

FFM-L to 17.5:

| FFM-L | 17.5 step | FFM-L | 17.5 step |
|---|---|---|---|
| L01 the command buttons | 17.5c | L10 toggles | 17.5j |
| L02 switches, sliders, knobs | 17.5c, 17.5n | L11 the app leg | 17.5k |
| L03 five skins | 17.5d | L12 the fleet display | 17.5o |
| L04 theme choice | 17.5d | L13 the real hardware | 17.5p |
| L05 Settings → Appearance | 17.5d | L14 as fast as its benchmark | 17.5q |
| L06 interface sounds | 17.5e | L15 rows keyed by file | 17.5r |
| L07 the title bar | 17.5f | L16 the Live-To-Do | 17.5m part 5 |
| L08 one set, byte for byte | 17.5b | L17 the guided pass | 17.5m part 6 |
| L09 the fleet cursor | 17.5i | | |

---

## The version ladder

| Tag | Tag date | Tag's commit (`main`) | What it is (`docs/ladder.json`) | Work first in it |
|---|---|---|---|---|
| `v0.19.84` | 2026-06-27 | `113c81c` | The first release: byte-exact copies with optional verification, resume after a crash, history, two-way sync and live mirror, the file server and the command line, in 18 languages. | Phases 0–46 and 38's, 42's follow-ups. `docs/CHANGELOG.md` dates 0.19.84 2026-05-01; the site and the tag say 2026-06-27. |
| `v0.19.85` | 2026-07-01 | `6a038cf` | The Library: deduplicated snapshots you can back up, compare and restore, and repositories you can bring in from or export to restic, Borg and Kopia. | 13c promoted, 17d, 17h, 7's in-process tests, 8(b), 31b's work, 47, 48, 49, 50, 49b–50i; the rebrand. ⚠ The server mode (48) the ladder lists under v0.19.84 is, by git, first in v0.19.85. |
| `v0.20.0` | 2026-07-20 | `69337b5` | Safety nets: undo, delete to the Recycle Bin or Trash, retry only the files that failed, checksum files, eject a drive when a job is done. | Build 1 (`b52b2a1`, 2026-07-19) and the first-run EULA gate. |
| (`v0.21.0`) | never tagged | — | — | Build 2 was planned here; it shipped inside v0.22.0. |
| `v0.22.0` | 2026-08-19 | `4a60130` | Hashing, reports and scheduling: a hash inspector, signed copy reports, re-verify, damaged-media salvage, schedules, favourites, portable mode and accessibility. | Build 2 (`c553f86`), Build 3 (`ebeb6d2`, its closeout `ffe1a92`), Build 4 = Phases 51–53 (`42cada7`). `docs/CHANGELOG.md` dates 0.22.0 2026-07-31 and has no Build 2 section. |
| `v1.0.0` | 2026-08-22 | `2369125` | The correctness release: a full review of the code, section by section, and every fix that came out of it. | `17296f5` Operation_Optimization, `4244b71` Release 1.0.0 (both 2026-08-20), `98ced34` the last review-backlog items. The tag was re-cut several times on 2026-08-22 (session memory). |
| `v1.1.0` | 2026-11-22 | `1485953` | The new window and Explorer's copies: a main window built around the job in hand, Freally answering Explorer's paste and drag, and every setting and button traced to the code behind it. | Phase 17.5's built steps (2026-11-16 to 11-22), `9f909a8`. The site's changelog dates 1.1.0 2026-11-18. |
| *Unreleased* | — | after `1485953` | — | The silent intro, the one-job and ask-by-default fixes, Gemini's review fixes (2026-12-01 to 12-04), the AGPL licence, TASK-LEGAL1, Settings ▸ Accessibility, the third-party notices. |

**The next rung is unknown.** `docs/ladder.json` names no rung after v1.1.0; the owner names it.

---

## Current rules that override old text

The roadmap, the feature roadmap and the records below hold text these rules replace. Where they disagree, **these govern** (the owner's global `CLAUDE.md` has his words for each):

- **No installer on GitHub, ever** (2026-12-05). No installer, `.exe`, `.msi`, bundle or archive of a build goes to GitHub: not a release asset (published or draft), not an Actions artifact, not a commit, not a Pages file. People build from the source. Builds are made and kept on the owner's PC only, through every clean (`C:\Users\miken\.claude\target-prune.py plan` first).
  - This replaces: the roadmap's *NEXT UP* (installers "shipped in v0.19.84 via the tag-triggered release.yml"); *Next task — EULA acceptance gate + downloadable signed installers* § B; TASK-UP1's "publish with `--latest`"; the feature roadmap's closeout step 9 ("downloads come only through Polar").
  - ⚠ `.github/workflows/release.yml` still uses `softprops/action-gh-release` and `actions/upload-artifact` on a `v*.*.*` tag. **No `v*` tag is pushed until it keeps nothing.**
- **Nothing paid, ever.** The owner pays only for his AI subscriptions and the domain. Retired:
  - the Polar store (the roadmap's 2026-10-09 section, the feature roadmap's sales lines);
  - `SIGNING_UPGRADE.md`'s Azure Trusted Signing ($10/mo) and Apple Developer ($99/yr) paths (Phase 16's record).

  Signing is free: the SignPath Foundation route on Windows (to be verified), else unsigned with instructions; ad-hoc on macOS; free keys on Linux.
- **The licence:** AGPL-3.0-only from 2026-12-04 (`0ba7b58`), with a closed-source commercial licence on request (freallyproducts@gmail.com).
  - Before: dual MIT/Apache-2.0 at Phase 0, then All Rights Reserved from `78df072` (2026-04-17).
  - The EULA's "proprietary, All-Rights-Reserved" wording in the roadmap's *Next task* § A is retired.
  - `THIRD-PARTY-NOTICES.md` and its gate: `5195974` (2026-12-05).
- **The intro** is silent: the app's logo, still, with freallyproducts.com's scanner sweeping down over it **twice, 2 s each, 4 s in all**, on the **first run only**, never again. There is no *Skip the splash screen* setting.
  - Commits: `7bc770f`, then `761419e` and `b8ae3c2` (2026-12-04).
  - This replaces the roadmap's 2026-12-04 block (*four times … about 6 s*, *Skip … stays in Settings*), 17.5ad's beat and scene, and the 8,020 ms hold (`b45c27c`).
  - The beat, made from purchased sample packs, was removed on 2026-11-30 (`cbd9e8b`).
- **The wordmark is retired.** The title bar carries "Freally File Manager" as plain text (`b2e971e`, 2026-12-04).
  - This replaces 17.5f's "no title in the caption" and the ported turning `Wordmark.svelte`.
  - TASK-F01 (Reduce lays the title flat) and TASK-F02 (Quick turns it quicker) are void: there is no wordmark, and **no motion Speed setting** in any app.
- **Bug reports have no server.** The Report button opens freallyproducts.com's report page or the app's Report dialog, which fills a GitHub issue and an email to freallyproducts@gmail.com that the person sends. This replaces TASK-BR1's signed HMAC report and *Opt-in anonymous bug reporting*. Here: `47221d8` (2026-12-03).
- **The updater is kept, never deleted.** It checks for updates automatically and on request, and finds nothing while no update file is published anywhere. Where its files will live is the owner's choice, at the time.
- **Every doc on GitHub.** The roadmap, the handoffs, `Live-To-Do-List.md` and this guide are tracked (`706af71`, 2026-11-30); a doc `.gitignore` names is added with `git add -f`. Old lines saying *gitignored* or *do not commit this file* (the feature roadmap's step 11, `V1.1.0-HANDOFF.md`'s first line) are overridden.
- **Hosted CI.** `.github/workflows/ci.yml` runs on every push to `main`: Linux and Windows while the repository is private, and macOS too once it is public (`c887fb5`, the owner's word of 2026-12-05).
  - Commits since 2026-12-05 carry no `[skip ci]`. TASK-CI1's box is still open.
  - The local runners (`node scripts/ci-local.mjs`, the `docker/linux-parity` harness) are kept, complete and current, always.
- **Every bug fix in `docs/bug-fixes.md`,** written from the history by Freally Bugs' `fixes/harvest.py` (`27a33bf`, 2026-12-03).
- **Legal, disclosed, free:** `docs/legal-review.md` (TASK-LEGAL1, `87667fd`) holds the register. `scripts/check-legal-flags.mjs` refuses a release while a flag is open. No live patent, no one's copyright or trademark.

---

## ⛔ Before the first task of any task list: the legal check (the owner, 2026-12-05 night)

The owner's words: *"before you start the entire task list whatsoever, you do a check on the entire task list/build-prompts guide/roadmap etc., then start doing the task list"*; *"and if it's a feature update, even if it's in memory from the session before, then that needs checked"*; *"it can use a background agent to check the docs/code/repo, and then another background agent to check the patents that are in place, then once i okay everything and make my choices, then that goes in the roadmap as my choice and the build-prompts guides if they need to change whatsoever and in the changelog"*; a patent licensed royalty-free to everyone: *"Allowed if free to all"*. The full section is `docs/ROADMAP.md` › *THE LEGAL REVIEW*.

Every session's first prompt therefore starts: *"Before any task: list what is built and what this task list, the roadmap and this guide will build; check the patents in force against it (each near hit's own page: status, claims), every outside file's licence and every name; bring me the findings with your recommendations; build nothing until I choose; write my choices in the roadmap, this guide and the changelog, and every verdict in docs/legal-review.md."* What the plan already shows clean passes without a new search.

**His choices of 2026-12-05 night that change the plan** (each phase's prompt below reads with them):
- **Phase 20 (resume after a crash):** a copy whose destination is on the journal's own drive keeps no resume journal; after a crash, History's re-run skips identical files and redoes partial ones (Apple's application US 2022/0365906).
- **Phases 32 and 50g (cloud backends):** the S3, Cloudflare R2 and Backblaze B2 backends are held, never signing a request; OpenDAL's `services-s3` is not built, and `deny.toml` bans the signing crates (Amazon's US 11,356,457). Google Cloud Storage is held too (*"Hold GCS too"*): its driver links the same signer. The record: `docs/legal/decisions-2026-12-05.md`.
- **Phase 48 (server mode):** the S3 surface serves only programs on this computer, with no password; no signature is checked (the same patent).
- **Phase 37 (the phone companion):** both peers use STUN only, so nothing is relayed through a remote server (Microsoft's US 9,265,079).
- **Phase 52 (three-tree sync):** `tri_tree` stays off by default, and the phase is built only as equal peers with no accounts or server role, per-file version vectors and a local journal (the sync-engine family of US 10,949,445).

## The Standing Per-Phase Rules

`docs/ROADMAP.md` (line 227) links here for these. The original text was lost; this is rebuilt from the roadmap, the feature roadmap and the commits. Each phase ships under seven rules, numbered as the feature roadmap's *THE PHASE CLOSEOUT* gives them:
1. **Docs** — the phase's docs updated: README, `docs/ARCHITECTURE.md`, `docs/SECURITY.md` when the threat model changed, `docs/USER_GUIDE.md`, `EULA.md` when behaviour changed.
2. **CHANGELOG** — `docs/CHANGELOG.md` (Keep-a-Changelog, `[Unreleased]`), and the site's `scripts/site/changelog.md` for a shipped rung.
3. **18 languages** — every new string a Fluent key in all 18 locales: `ar de en es fr hi id it ja ko nl pl pt-BR ru tr uk vi zh-CN`, in `locales/<code>/freally.ftl`. English is the source; machine drafts are flagged `# MT`. `cargo run -p xtask -- i18n-lint` passes.
4. **Smoke test** — `tests/smoke/phase_NN_<name>.rs` (113 files and the `nautilus/` folder today), exiting 0.
5. **Green build** — CI green. The box is ticked only when CI is green and the smoke test exits 0.
6. **Commit** — Conventional Commits: `feat(phase-NN): <title>`, with a `Smoke-Test:` line (as `d48fae0`'s body has). A fix says *fix* in its subject or carries a `Bug-fix: <what broke>` line.
0. **The legal check first** — before the phase's first task, its items checked for patents, copyright and trademarks, his choices made (the section above).
7. **Push** to GitHub (`git pull --rebase origin main`, then `git push origin main`; never `--force` or `--no-verify`).

**The 2026-07-15 amendment:** every phase also passes `/simplify` + `/code-review` + `/security-review`. Since 2026-11-17 these reviews are done **in slices, by the session itself, never by agents**: all three for one slice and all their fixes, then the next slice.

**Definition of Done blocks** (the top of `docs/ROADMAP.md`'s `# Roadmap` section, lines 231–240):
- **The docs hub** — after every phase, `docs/documentation.html` lists every public document: new ones added, deleted ones removed. Planning docs stay off the site.
- **The app leg** (owner, 2026-10-24; step 17.5k) — every step that adds or changes a feature adds or updates that feature's app-leg spec (`apps/freally-ui/e2e/app/`, the release app driven over CDP), its benchmark where speed matters, and its entry in `apps/freally-ui/e2e/app/coverage.json`, in the same step. It is not ticked without them. Every closeout runs **the whole** app leg, never only the phase's new specs.
- **Every CI run reported gate by gate** — while it runs, each gate as it finishes (passed or red, its time) and the next gate with its time last run. At the end, *N of M gates green*, the red named, and the total against the last comparable run. Then only the red gates re-run, by themselves (`--only=…`). Logs go to `C:\Users\miken\.claude\ci-logs\Freally File Manager\<leg>-<full|only>-YYYYMMDD-HHMM.log`; `node C:\Users\miken\.claude\ci-gates.mjs watch|report <log>` does the comparing.

**A feature isn't done without its app-leg spec.** On 2026-12-05 the leg has 40 numbered specs plus `licence`, `inventory`, the `intro` and `relaunch` passes. `coverage.json` lists 116 features, and 43 bridge commands in `notDriven`, each with its reason. `check-app-coverage.mjs` counts, on every run, any bridge command that no spec drives and no reason explains.

### Prompt template — any phase or task

```text
You are working on Freally File Manager (Rust + Tauri 2 + Svelte 5), C:\Users\miken\Desktop\Havoc Software\Freally File Manager, branch main. Read .claude/CLAUDE.md and the owner's global CLAUDE.md, then this guide's "Current rules" and "Standing Per-Phase Rules", then ONLY your entry in docs/ROADMAP.md (it is 400 KB: grep for its heading and read that section). Run git status first: another session may be working in this repo; never touch files you did not change.
Work the entry in order. Every bug fixed gets a test watched failing first. Every feature added or changed gets its app-leg spec and coverage.json entry in the same step. Every new string goes into all 18 locales (edit the .ftl files with node, never sed). Reviews in slices, by you, never by agents.
Before any heavy step (a CI run, a release build, a big compile, Docker): read free RAM, run C:\Users\miken\.claude\ci-slots.ps1, and keep to two heavy jobs at once, a second only while 11–12 GB stays free; message the peer sessions. Before anything that takes the screen (the app leg, the Explorer pass), ask the owner.
Tick a box only when its Verify line is met, naming the commit and the spec. Commit (Conventional Commits, Bug-fix: lines), push, regenerate docs/bug-fixes.md with Freally Bugs' fixes/harvest.py.
Report: what was done, the tests added (and which you watched fail), every CI run gate by gate, anything unproven, anything that needs the owner. Never claim a step you did not run.
```

---

## Guide 1 — the phase records, Phases 0–18

Every phase here is ✅ done by the roadmap's ticks except Phase 17.5, which has its own section below. Dates are the commits' author dates.

### Phase 0 — Scaffold the repository · `v0.19.84` · ✅ done 2026-04-16
- **Asked:** a Cargo workspace, a Tauri 2 + Svelte 5 shell, 18 locale files, `xtask i18n-lint`, a CI matrix, a `cargo-deny` licence gate, and a dual MIT/Apache-2.0 licence.
- **Built:** all of it, in `d2bd222` and `4ef4d35` (2026-04-16). Smoke test: `tests/smoke/phase_00_scaffold.sh`.
- **Since:** the licence became All Rights Reserved (`78df072`, 2026-04-17), then AGPL-3.0-only (`0ba7b58`, 2026-12-04). The roadmap dates the project's birth to 2026-04-17 07:37 CDT (its earliest file, `LICENSE`); the first commit is dated 2026-04-16 20:19 -0500.

### Phase 1 — Core async byte-by-byte copy engine · `v0.19.84` · ✅ done 2026-04-16
- **Asked:** `copy_file` with pause, resume and cancel, progress events, mtime and ACL preservation.
- **Built:** portable metadata (mtime, atime, permissions) through `filetime`; native ACLs deferred to Phase 6. Commits `5dedbb8`, `012aaa4`. Smoke test: `phase_01_core_copy.rs`.

### Phase 2 — Move, rename, folder tree walker, queue · `v0.19.84` · ✅ done 2026-04-16
- **Asked:** `move_tree`, `copy_tree`, collision policies, a job queue.
- **Built:** Skip, Overwrite, OverwriteIfNewer, KeepBoth, Rename and Prompt; an in-memory queue with broadcast pub/sub and a per-job `CopyControl`. Queue persistence was deferred to Phase 10. Commit `05e3bc4`. Smoke test: `phase_02_tree_queue.rs`.

### Phase 3 — Verification & checksums · `v0.19.84` · ✅ done 2026-04-16
- **Asked:** hashing and verify-after-copy.
- **Built:** CRC32, MD5, SHA-1, SHA-256, SHA-512, xxHash3-64/128 and BLAKE3 in `freally-hash`; a streaming `Hasher`; TeraCopy-compatible sidecars. The source is hashed during the write pass and the destination re-hashed after; four verify events. Commit `694e6e5` (with Phase 4). Smoke test: `phase_03_verify.rs`.

### Phase 4 — Secure deletion (multi-pass shredding) · `v0.19.84` · ✅ done 2026-04-16
- **Asked:** multi-pass shredding.
- **Built:** `freally-secure-delete` with `shred_file` and `shred_tree` and nine methods, from one zero pass to Gutmann's 35 and NIST 800-88 Clear and Purge. Each pass is flushed with `sync_all`, then the file is truncated, renamed and unlinked. An SSD probe raises a localized advisory. Purge refused until a privileged helper existed. Commit `694e6e5`. Smoke test: `phase_04_shred.rs`.

### Phase 5 — GUI shell: main window, DataGrid, round progress · `v0.19.84` · ✅ done 2026-04-17
- **Asked:** the main window, a data grid and round progress.
- **Built:** the Tauri IPC commands and the job event bus; Svelte 5 + Vite; the header strip, the cumulative bar, virtualized 44 px rows with a 36 px circular progress, the context menu, the details drawer and drop staging. Dark and light follow the OS, and high contrast is respected. Every string goes through `t()` over the 18 locales. Commit `754e5cc` (with Phase 6). Smoke tests: `phase_05_ui.ps1`, `.sh`.

### Phase 6 — Platform-specific fast paths · `v0.19.84` · ✅ done 2026-04-17
- **Asked:** reflink and clonefile, `CopyFileExW`, `copyfile(3)`, `copy_file_range(2)`, a sendfile fallback.
- **Built:** `freally-platform`'s `fast_copy` and the `PlatformFastCopyHook`, storage probes, the HDD concurrency heuristic, and `CopyOptions::strategy`. Commit `754e5cc`. Smoke test: `phase_06_fast_paths.rs`.

### Phase 7 — Shell integration · `v0.19.84` (its in-process tests in `v0.19.85`) · ✅ done
- **Asked:** shell integration on all three systems.
- **Built:** Windows `IExplorerCommand` (`1e86694`, 7b), a macOS Finder Sync extension and Services (`b5a5cd6`, 7c), the cross-platform plumbing and `--enqueue` dispatch (`a32d614`, 7a; all 2026-04-19), and the Linux shell smoke (`4a84f17`, 2026-04-21).
- **Closed 2026-06-28:** the three verification gaps — `phase_07_partials.rs`, the in-process `Invoke` test (`f96bf81`), and the real Nautilus-runtime load test (`76b2c90`, CI job `nautilus-runtime`).
- **Still manual:** a live Explorer or Nautilus session.
- ⚠ Superseded in part by 17.5w–17.5ab: the copy handler, the drop hook, Windows 11's first menu.

### Phase 8 — Error handling, retry dialogs, collision UI · `v0.19.84` (8(b) in `v0.19.85`) · ✅ done
- **Asked:** failure and collision dialogs, an error log, an error policy.
- **Built:** the modals, the error-log drawer with CSV and TXT export, the global error policy (Ask, Skip, RetryN, Abort with backoff), and the typed `AppError` (`02b3f1c`, 2026-04-19; `c040bcc`).
- **Closed later:** elevated retry through the 17d helper; the drawer-mode setting; the quick-hash button in the conflict modal (`abf6593`, 2026-06-28).
- Smoke tests: `phase_08_errors.rs`, `phase_08_partials.rs`.

### Phase 9 — Copy history (SQLite) · `v0.19.84` · ✅ done 2026-04-19
- **Asked:** a history database and a History view.
- **Built:** the `jobs` and `items` tables with their indexes, six API methods, migrations by `user_version`, and `HistoryDrawer.svelte` with filters, detail, Re-run and CSV export. The database lives under the data dir (`ProjectDirs` `com`/`Freally`/`freally-file-manager`). Commit `8ae341b`. Smoke test: `phase_09_history.rs`.

### Phase 10 — Cumulative totals / statistics page · `v0.19.84` · ✅ done 2026-04-19
- **Asked:** totals and a statistics page.
- **Built:** `totals(since_ms)`, `history_totals`, `history_daily` and `history_clear_all`; `TotalsDrawer.svelte` with four big numbers, a 30-day sparkline, a by-kind bar, a "time saved" card and a two-step reset. Commit `453ea60`. Smoke test: `phase_10_totals.rs`. (Its charts moved onto the plot kit in 17.5o.)

### Phase 11 — i18n (11a, 11b, 11c) · `v0.19.84` · ✅ done 2026-04-20
- **11a, i18n core, machine drafts, RTL and ICU formatting** (`307fb7f`): Fluent everywhere (167 keys × 18), `# MT` drafts, `dir="rtl"` for Arabic, `Intl.NumberFormat`.
- **11b, the Settings modal and language switcher**, and **11c, the runtime substitution smoke test** (`19dd69b`).
- Smoke tests: `phase_11a_i18n.rs`, `phase_11c_substitute.rs`.
- Per-locale pixel diffs were deferred to Phase 18. The locales were regenerated in `ff3e784` (2026-06-21).

### Phase 12 — Settings, preferences, profiles · `v0.19.84` · ✅ done 2026-04-20
- **Asked:** settings, preferences and profiles.
- **Built:** the `freally-settings` crate (TOML, JSON profiles), the six-tab Settings modal with hot reload, 67 keys × 18, and telemetry never loaded from disk. The app icon was swapped. Commit `5afb5f5`. Smoke test: `phase_12_settings.rs`.

### Phase 13 — Performance benchmarks & tuning; 13c parallel chunks · `v0.19.84` (13c promoted in `v0.19.85`) · ✅ done
- **13, the Criterion suite** (`crates/freally-core/benches/copy_bench.rs`):
  - `xtask bench`, `bench-ci` and `bench-vs`;
  - the head-to-head on Windows 11 in `COMPETITOR-TEST.md`;
  - an allocation-free `CopyFileExW` callback, `NO_BUFFERING_THRESHOLD` at 64 MiB, a 1 MiB buffer.

  Commit `8552e0d` (2026-04-21, `phase-13-to-27`). Smoke test: `phase_13_bench.rs`.
- **13c, parallel multi-chunk copy:**
  - first in `7b3ef75` (2026-04-25);
  - made a `CopyStrategy::ParallelChunks` variant, gated by topology, and selectable in Settings → Transfer, off by default (`8ae471c`, `00f8232`, `16c5aec`, `ea8315e`, `6326ebb`, 2026-06-28).

  Smoke test: `phase_13c_parallel.rs`.

### Phase 14 — Advanced features (14a–14f) · `v0.19.84` · ✅ done
- **14a, enumeration-time filters** (`03a9ead`, 2026-04-22; smoke `phase_14a_filters.rs`).
- **14b** (subsumed by Phase 21), **14c** (by 25 and 26) and **14e** (by 20).
- **14d, scheduled jobs:** `freally schedule` renders an OS scheduler stanza (smoke `phase_14d_schedule.rs`). The real installer came in Build 3, FFM-M17.
- **14f, queue-while-locked** (smoke `phase_14f_queue_locked.rs`).
- 14d and 14f landed in the Phase 38 follow-up `d397819` (2026-04-25).

### Phase 15 — Auto-update · `v0.19.84` · ✅ done 2026-04-22
- **Asked:** auto-update.
- **Built:** `tauri-plugin-updater` with a manifest pre-fetch and a strictly-newer compare, `UpdaterSettings`, and a seventh "Updates" Settings tab (16 keys × 18). Commit `2a13274`. Smoke test: `phase_15_update.rs`.
- **Later:** the endpoint fixed (`3e2e5f6`, 2026-08-21). Under the current rules the updater stays and finds nothing until the owner says where update files live.

### Phase 16 — Packaging & distribution (free-first) · `v0.19.84` · ✅ done 2026-04-22
- **Asked:** installers for every system, free.
- **Built:**
  - MSI + NSIS, ad-hoc-signed `.app`/`.dmg`, AppImage, `.deb` and `.rpm`, from a tag-triggered `release.yml` on free runners;
  - manifests for winget, Chocolatey, Homebrew, Flathub and AUR under `packaging/`; `xtask release`;
  - `phase_16_package.rs`, which fails on any paid-signing token.

  Commit `b23a60e`.
- ⚠ **Overridden:** `docs/SIGNING_UPGRADE.md` (lost 2026-11-26) described paid upgrade paths, now retired. No installer goes to GitHub or any store (*Current rules*).

### Phase 17 — Security review & hardening (17a–17h) · `v0.19.84` (17d, 17h in `v0.19.85`) · ✅ done
- **17a, the path-traversal and NUL-byte bar** (`57a52af`, 2026-04-22; `phase_17_security.rs`).
- **17b supply chain, 17c symlink race, 17e IPC gate, 17f log scrub, 17g hardening flags** (`d397819`, 2026-04-25; smoke tests `phase_17b`/`17c`/`17e`/`17f`/`17g`).
- **17d, privilege separation, `freally-helper`:** `9b213c1` … `3afc52b` and `4b764c1`, 2026-06-28. Verified live with UAC that day (`docs/MANUAL-UAC-TEST.md`). Smoke tests: `phase_17d_helper.rs`, `phase_17d_spawn.rs`.
- **17h, a `/security-review` pass** over 17d and 13c (2026-06-28): no finding at ≥ 8 confidence.

### Phase 17.5 — see its own section below

### Phase 18 — 1.0 polish & launch scaffolding · `v0.19.84` · ✅ done 2026-04-22
- **Asked:** the "literal phase brief": an end-to-end smoke of 50 files by default, or 10,000 with `FREALLY_PHASE18_FULL=1`.
- **Built:** seed, then `copy_tree` with BLAKE3 verify, history, search and CSV, `shred_tree`, and asserts. Commit `63a04cf`, then `31be78b`, `be7b120`, `b5c4e7c`, `8b45fd4` and `d000ec9` (CI). Smoke tests: `phase_18_e2e.rs` and its per-OS wrappers.
- The planning docs written then (`USER_GUIDE`, `DEVELOPER_GUIDE`, `FAQ`, `RELEASE_CHECKLIST`, a launch blog, `docs/site/`) were local-only; four of them were among those lost on 2026-11-26.
- Owner-authored by design: the icon, screenshots, a demo GIF, the tag, the posts.
- ⚠ The roadmap's "`git tag v1.0.0` waits for Phase 17.5" did not hold: v1.0.0 was tagged on 2026-08-22, with 17.5 still open.

---

## Phase 17.5 — The Freally family look, step by step

**The umbrella** · ☐ open · inserted 2026-10-01 (the owner: *"before v1.0.0"*). The feature roadmap's Phase 8.5 · Build 11.5 · v0.31.0, a version overtaken.
- **Asked:** the Blender-rendered controls, five skins in light and dark, interface sounds, the dark title bar, and every fleet rule since: cursor, toggles, the app leg, the display, the hardware, the RC mark.
- **The closeout's version:** the owner answered **v1.1.0** (2026-11-18); v1.1.0 was tagged 2026-11-22 with the RC mark's parts 2–6 still open.

Steps ✅ done: a, i, j, o, p, q, r, s, t, u, v, w, x, y, aa, ab, ac, ad, ai (19). Steps ☐ open: b, c, d, e, f, g, h, k, l, m, n, z, ae, af, ag, ah, aj, ak (18). Every done step is in `v1.1.0` unless it says otherwise.

### 17.5a — The rules, written first · ✅ done 2026-11-18
- **Asked:** themes × skins written into `docs/DEVELOPER_GUIDE.md` and this guide's standing rules, and three questions put to the owner.
- **His answers (2026-11-18):** the skins keep the working names (*Brushed Steel, Black Anodized, Copper, Carbon Fibre, Walnut & Brass*, plus *Plain*); the mobile companion and the recovery page take the look too; the sounds stay the playbook's mapping; the closeout's version is v1.1.0.
- ⚠ The rules went into `docs/DEVELOPER_GUIDE.md` § 13. That file was never in git and was lost on 2026-11-26: TASK-DOCS1 rewrites it.

### 17.5b — The shared scenes and sounds, byte for byte · ☐ open (`660d1f9`, roadmap `73e61cb`, 2026-11-16)
State: the hardware set and the sounds are adopted (`apps/freally-ui/scripts/family-art.mjs`, `--check` in `ci-local`, watched red on one byte). Open: the playbook has no `skins.py`, so there is no skins set.
```text
You are working on Freally File Manager, docs/ROADMAP.md › 17.5b. Check first whether the playbook (C:\Users\miken\Desktop\Havoc Software\Freally\blender\) now holds skins.py with its renders and a manifest.json. If it does: extend apps/freally-ui/scripts/family-art.mjs to copy the skins set to apps/freally-ui/public/ui/skins/ and hold it byte for byte with --check (against the committed manifests everywhere, against the playbook where present, saying so when it is absent); watch it go red on one changed byte. If it does not: change nothing here (never a File-Manager-only set) and report that 17.5b and 17.5d still wait for it. Verify (roadmap): family-art --check green and watched red; tick naming the playbook commit.
```

### 17.5c — The hardware set: one Button, one Switch, one Slider, one Knob · ☐ open (built 2026-11-18, `45436c8`, pre-rewrite `b956047`)
State: `controls/HardButton.svelte` on the header's keys, the Settings bar and the drop dialog; `input.hw-switch` on every on/off setting (54). Tests: `tests/unit/controls.test.ts` and the app leg's `@look.controls`. Open: the owner's look at the pictures (`look samples\hardware-*`); the pause, resume and cancel icons stay round icons.
```text
Freally File Manager, docs/ROADMAP.md › 17.5c. The build is done; what is open is the owner's look. When he is at the PC and says so, show him the hardware pictures (Desktop\Freally File Manager - look samples\hardware-*, before: toggles-after-* and window-*-running of 2026-11-17) on the current release build, retaking them with e2e/look-window.spec.ts if the look has changed since. Record his verdict in the roadmap in his words. Change anything he asks for with a test watched failing first; tick 17.5c only on his yes.
```

### 17.5d — Five skins beside the themes; Settings → Appearance · ☐ open, blocked on 17.5b
```text
Freally File Manager, docs/ROADMAP.md › 17.5d. Only once 17.5b has the skins set. Asked (roadmap): each skin's chassis nine-sliced to the main window at every size from 960 × 420 and to the Drop Stack, never distorted; each skin sets its tokens; theme.ts becomes a choice; Settings → Appearance (Theme System/Dark/Light, Skin Plain + the five, swatches from their own art, switched live with no flash, kept per machine in freally-settings, portable mode beside the binary; an unknown value loads System and Plain). Settings → Accessibility's high contrast and forced-colors win over every skin. New keys in all 18 locales; i18n-lint passes. Verify (roadmap): a test holding every text-on-surface pair to WCAG AA in every theme × skin; the app leg's sweep over Appearance; pictures of each skin in both themes for the owner.
```

### 17.5e — Interface sounds · ☐ open (built `1794cca`, roadmap `7505af1`, 2026-11-16)
State: 21 dialogs and 8 drawers move by `motion.json`; each move's sound is within 5 ms (`tests/unit/sounds.test.ts`); the switch and volume are in Settings → General. Open: heard by the owner (*needs you listening*); the app leg's `@look.sounds` spec (on 2026-11-17 the app leg reported "the sounds move green", but the roadmap never closed the row).
```text
Freally File Manager, docs/ROADMAP.md › 17.5e. Confirm @look.sounds exists in e2e/app/ and coverage.json and passes on the release build; if not, write it (each dialog's sound starts with its move, the switch silences them, reduced motion plays the tick). Then the owner's ear: a guided-pass step (pnpm test:guided) that plays each sound while he listens, his answer recorded. Tick only with both.
```

### 17.5f — The title bar · ☐ open (built `1794cca`, 2026-11-16; changed by `b2e971e`, 2026-12-04)
- **Asked then:** dark in dark mode, **no title**, the turning wordmark as the title.
- **The current rule:** the title bar follows the theme and draws "Freally File Manager" as plain text; no wordmark.
- **Done:** `caption_set` (`src-tauri/src/caption.rs`) is told every theme change (17.5ac); `b2e971e` cleared the no-draw flag and macOS `hiddenTitle`, and removed `Wordmark.svelte`, pinned by `apps/freally-ui/tests/unit/title-bar-name.test.ts`.
- **Open:** the release app's caption looked at on screen in both themes.
```text
Freally File Manager, docs/ROADMAP.md › 17.5f and the 2026-12-04 block's item 1. On the release build, with the owner's OK for the screen: photograph the window as Windows composes it (scripts/lib/window-shot.ps1, by the app's pid) in dark and in light; check the caption reads "Freally File Manager" in the app's font and the theme's colours and that no wordmark is drawn anywhere. Extend @look.caption to assert the name, if it does not. Linux: what GTK honours, with a Live-To-Do row for the rest. Tick with the pictures and the spec named.
```

### 17.5g — Every theme × skin seen · ☐ open, blocked on 17.5d
```text
Freally File Manager, docs/ROADMAP.md › 17.5g. After 17.5d. The Playwright visual smoke (apps/freally-ui/e2e/, mocked IPC) screenshots the main window, every modal and drawer, Settings → Appearance and a pressed button in every theme × skin at DPR 1 and 2, and the pictures are LOOKED AT; all 18 locales; reduced motion; RTL (Arabic). The docs site's screenshots retaken where the look changed (owner-made material only). Live-To-Do-List.md gains the rows Playwright cannot reach (the sounds listened to, the caption on each OS).
```

### 17.5h — Phase closeout · ☐ open
State: the smoke test `tests/smoke/phase_17_5_family_look.rs` exists (`d79b368`, 2026-11-16). The roadmap's "then Build 11.5 · v0.31.0 ships" is void (v1.1.0 is already tagged): the rung it closes is the owner's to name. Use **the closeout prompt** below, after 17.5m.

### 17.5i — The fleet cursor · ✅ done 2026-11-16 (`3cd0a2e`, roadmap `7089967`)
- **Asked:** the ring and its dot from `Freally Bugs/cursor-kit` (kit `035d0c667378` or later), mounted before the first render; only the arrow and the hand replaced.
- **Built:** the kit in `apps/freally-ui/src/cursor-kit/` with its gate `check-cursor-kit.mjs`, mounted in both windows; the UI kit's tokens came with it. Tests: `tests/unit/cursor.test.ts` (18) and `e2e/cursor.spec.ts`. The kit was resynced on 2026-12-05 (`5547544`).

### 17.5j — Toggles under the pointer: gray, white, green · ✅ done 2026-11-16 (`551555e`, roadmap `4d4eec0`)
- Every checkbox and radio, the tabs, the wizard's segment and the fold, in `src/styles/toggles.css`. Test: `tests/unit/toggles.test.ts`, watched red on all five looks.

### 17.5k — THE RELEASE APP, END TO END · ☐ open (the leg runs since 2026-11-17, `5f5c255`)
- **Built:**
  - `pnpm --dir apps/freally-ui test:e2e:app` (`scripts/e2e-app.mjs`, `playwright.app.config.ts`, `e2e/app/`) builds the release app, or takes `--no-build`;
  - it starts a `--portable` copy on a scratch profile and drives it over WebView2's CDP;
  - the fixture answers every OS dialog at the IPC level;
  - the guard reads every failed bridge call, console error and crash; the inventory checks every control; `check-app-coverage.mjs` checks every command.
- **2026-11-18:** no holes (every command driven, or `never:` with its Live-To-Do row).
- **Since:** `--own-target` builds into `target/e2e-build`; the leg refuses to start beside any running File Manager (`162b8fd`, 2026-12-05).
- **Runs:**
  - 2026-12-03 02:28: 113 of 113 in 591.4 s (restart 3/3, intro 2/2);
  - 2026-12-05 01:46: 110 of 113. Its reds `@library.keys` (fixed `544d7f9`) and `@settings.forensic` (fixed `8805dfd`) are fixed; `@look.caption` was the environment.
- **Open (roadmap):** "a whole leg green on the final build".
```text
Freally File Manager, docs/ROADMAP.md › "NEXT SESSION, FIRST — 2026-12-05, overnight" and 17.5k. With the owner's word (he asked for it on 2026-12-05 ~07:35) and every File Manager closed: run the whole app leg, npm run test:e2e:app in apps/freally-ui, log to C:\Users\miken\.claude\ci-logs\Freally File Manager\app-leg-full-YYYYMMDD-HHMM.log, and report it test by test against app-leg-full-20261205-0146.log (and the last green full run, 2026-12-03 02:28, 113/113 in 591.4 s). Fix every red with a test watched failing first; re-run only the reds. Then read GitHub's run on the newest push (gh run list / gh run view) and fix its next red the same way (each so far was GitHub's temp folder, never the app). Tick 17.5k only on a whole green leg on the final release build, naming the log.
```

### 17.5l — THE WEBKIT LEG · ☐ open
State: `2b419dd` (2026-11-18) says "the WebKit leg green"; the run's build and log are not named in the roadmap (*unknown*). By the fleet rule it runs twice: at the RC mark (`v1.0.0-rc`, here the 17.5m mark) and at `v2.0.0-rc`. The 2026-12-02 night block still owes the WebKit `copy.one-job`. **Placed 2026-12-07** (the owner: *"the right build version for what is waiting for me, i trust your instincts"*): 17.5l and 17.5m stay in Phase 17.5 as its next tasks, before 17.5h and before the next tag: the v1 line's RC mark (owed since `v1.0.0` and `v1.1.0` were tagged with only part 1 done), the first of the two WebKit runs; the second stays at `v2.0.0-rc`. `docs/ladder.json` gains no rung (released tags only).
```text
Freally File Manager, docs/ROADMAP.md › 17.5l and THE WEBKIT LEG. Port Freally Flipcopy's leg exactly (its TASK-097) where anything is missing: a webkit Playwright project, Linux only, one short test per feature of e2e/app/coverage.json tagged @<id> (Takelight's way: a few minutes, never 30–45), WEBKIT_STRETCH ×6, the WebKit rules pinned by tests. Run it against the release build of the interface: on GitHub's hosted Linux leg, or in the local docker/linux-parity container (say which), within the RAM rules. Let it run through; at 50 % fix the reds and re-run them by themselves (--grep=@<id>), then the second half's, then what is left. Report gate by gate. Tick with the run named.
```

### 17.5m — THE RC MARK · ☐ open (part 1 ✅; parts 2–6 open)
Use **the RC-mark prompt** below. The state of each part is given there. **Placed 2026-12-07** (the owner: *"the right build version for what is waiting for me, i trust your instincts"*): 17.5l and 17.5m stay in Phase 17.5 as its next tasks, before 17.5h and before the next tag: the v1 line's RC mark (owed since `v1.0.0` and `v1.1.0` were tagged with only part 1 done), the first of the two WebKit runs; the second stays at `v2.0.0-rc`. `docs/ladder.json` gains no rung (released tags only).

### 17.5n — The new knobs · ☐ open, not this phase's
File Manager has no knob (17.5c brought keys and switches). It waits for the phase that lands one. Verify (roadmap): every knob inspected at its real size in both themes; the arc's colour pinned by a test; the app leg's knob spec in its coverage list.

### 17.5o — THE FLEET DISPLAY · ✅ done 2026-11-16 (`8b70f01`, `23a6009`; roadmap `a280ab8`, `c4e0c98`)
- Kit `fabe12902c5f` in `src/plot-kit/`, gated in `ci-local`. On it: the Totals chart, the kinds bar, the throughput spark, the rings (`ringArc`), every progress bar (`ProgressRun`) and the Library's growth, each with a red-first unit test. Pictures: `look samples\display-{before,after}-*`.

### 17.5p — THE REAL HARDWARE · ✅ done 2026-11-17 (`11e887f`, roadmap `e58ac49`)
- A state lamp (`lamp_{off,on,warn,stop}.webp`) synced by `family-art.mjs`; `StateLamp.svelte` in each job row beside the state's word. Tests: `tests/unit/state-lamp.test.ts` and `@look.hardware`. The meter ladder has no use here: the app shows no level.

### 17.5q — The app copies as fast as its benchmark says · ✅ done 2026-11-16 (`de318c3`, `a17636d`; roadmap `51d4406`, `33ff2a3`)
- **Fixed:** the history on a write-ahead log with batched rows, and the runner's events batched and throttled.
- **Measured against robocopy, by `bench-app.mjs`:** 10,000 × 4 KiB 6.57 s (robocopy 10.71 s, 1.63×); 1,200 mixed 0.79 s (1.59×); 2 × 512 MiB 0.30 s (1.63×).
- Recorded in `COMPETITOR-TEST.md`. Benchmark spec: `@bench.many-files` (`70-bench.spec.ts`).

### 17.5r — History and activity rows keyed by file · ✅ done 2026-11-16 (`de318c3`, roadmap `51d4406`)
- `outbox::InFlight` keys files by source path, and `VerifyCompleted` names its source. Before: 3,874 history rows for 10,000 files; after: 10,000.

### 17.5s — The binary's own name · ✅ done 2026-11-18 (`45436c8`, pre-rewrite `b956047`)
- The owner's word: *"Rename it"*. `mainBinaryName` is now `freally-file-manager.exe` (it was `freally-ui.exe`, shared with Freally Sourcerer). The NSIS hook removes the old exe by its path, never by name. Held by `program_name_tests.rs`. The real update over an installed 1.0.x is a *needs you* row.

### 17.5t — The forensic tab, wired · ✅ done 2026-11-18 (`45436c8`)
- `ProvenanceSettings` and `provenance_commands.rs`; the runner signs a manifest beside the destination; an RFC 3161 request to the TSA, where a failed stamp costs the stamp only. Spec: `@settings.forensic` (`56-forensic.spec.ts`).

### 17.5u — The locked crates' advisories · ✅ done 2026-11-18 (`9aced8c` 2026-11-17, `45436c8`)
- `rust-version` 1.85 → 1.97; wasmtime 50.0.2, russh 0.65.2, rusqlite 0.43, suppaftp 10.0.2, Tauri 2.12.7, zip 9.7.0, crypto-bigint 0.7.11. `cargo deny check` clean. Later updates: `4c79b6d` (2026-12-05).

### 17.5v — SETTINGS: RESTORE DEFAULTS, OK, APPLY, CANCEL · ✅ done (`055f470`, 2026-11-17)
- `src/lib/settings-draft.ts` and `SettingsModal.svelte`; `tests/unit/settings-draft.test.ts`. Proven on build 5's full app leg on 2026-11-21 (`@settings.bar`, `@settings.tray-pins`, `@settings.drive-queues`); `@look.switch-column` added.

### 17.5w — Explorer's entries work, the app open or closed · ✅ done (`e0647eb`, 2026-11-17)
- The DLL is shipped and registered by the installers' hooks (`--register-shell` / `--unregister-shell`, and the MSI's `shell-entries.wxs`). The entries find the app beside the DLL. *Paste with Freally File Manager*; right-drag *Copy here* / *Move here*; `shell_take_pending`; Settings → Shell → *Pastes from Explorer*.
- Proven: `48-explorer.spec.ts` and `relaunch/05-paste-cold` on build 4 (2026-11-18). A real install is a Live-To-Do row.

### 17.5x — The default copy handler · ✅ done (`e0647eb`, `ce6c3e8`, 2026-11-17)
- The interceptor wraps `IFileOperation` (`interceptor.rs`); the watcher loads the DLL into Explorer (`explorer_hook.rs`); the chooser (Windows Explorer or Freally File Manager); `windows_copy.rs`.
- Proven 2026-11-17 by the Explorer pass (8 passed, 2 skipped, 2.3 min) and by the owner (*"it worked!!!!"*).

### 17.5y — Freally wins over other copy handlers; Settings the TeraCopy way · ✅ done (`e0647eb`, `ce6c3e8`, `0553344`, 2026-11-17)
- `rival_handlers.rs` and `--remove-copy-handlers`. The catch moved to the folder's drop (`drop_hook.rs`): on Windows 11 build 26300, Ctrl+V no longer passes through `IFileOperation`. Settings ▸ Shell's three-line check, with *Only when Scroll Lock is off*. Step 1b went green on the owner's Yes.

### 17.5z — Windows 11's first menu · ☐ open (built in `e0647eb`)
State: a sparse package (`windows/shell-package/AppxManifest.xml`) packed and signed at build time by `cargo xtask stage-helper`, its key kept on the build machine. Settings ▸ Shell ▸ *Add* trusts the certificate (Windows asks once).
```text
Freally File Manager, docs/ROADMAP.md › 17.5z. Needs the owner's yes or no first (V1.1.0-HANDOFF: "17.5z (a yes or no)"). Before asking, check the legal register and the free rule: the package is self-signed on his machine (no paid certificate); say plainly what "Windows asks once" means (a certificate trusted for his user). With his yes: run the Explorer pass's step 5b and the app leg's @shell.win11-menu on the release build (Verify, roadmap). With his no: the setting says so and the step is closed as declined.
```

### 17.5aa — The main window, TeraCopy's kind, better · ✅ done (`fc6e8bb`, `ce6c3e8`, `8910919`, 2026-11-17)
- The history column; the job pane with File list, Target, Options, Status and Log; the compact view; one job at a time (`job_gate`); the running job's view with comma-grouped counts.
- Proven: `28-window.spec.ts` (9 tests) on build 4.

### 17.5ab — The copy handler on macOS and Linux · ✅ done 2026-11-17 (`e0647eb`, `25a0850`), coded, not tested on real machines, as asked
- `crates/freally-paste-catch` (an event tap on macOS; an X11 grab; Wayland says it cannot) and `system_copy.rs`. `x11_catch.rs` is green under Xvfb, and `docker/linux-e2e/nautilus_e2e.py` passed 9. A real Mac and a real Linux desktop are *another OS* rows.

### 17.5ac — The title bar follows the theme · ✅ done (`1794cca` 2026-11-16, `45436c8` 2026-11-18)
- `theme.ts` calls `caption_set` at every theme change. `@look.caption` photographs the window (`scripts/lib/window-shot.ps1`, roadmap `b956047`) in both themes.

### 17.5ad — The Freally intro · ✅ done (`5e37cc6`, roadmap `c89207c`, 2026-11-17; changed since)
- **Built then:** its own transparent frameless window (`splash.html`, `src/splash/`, the intro kit); the intro first, then the app (the main window starts hidden, with a watchdog in `splash.rs`). The owner approved it on 2026-11-18.
- **Since:**
  - `cbd9e8b` (2026-11-30): the scene and its beat removed (made from purchased sample packs);
  - `b45c27c` (2026-12-03): the 8,020 ms hold;
  - `7bc770f`, `761419e` (2026-12-04): the scanner over the logo, two sweeps of 2 s, first run only, Skip removed.
- ⚠ 17.5aj adds: no intro when a paste or drag starts the app.

### 17.5ae — Paths too long for Windows · ☐ open (built in `9f909a8`, 2026-11-22)
State: every raw Win32 path takes the `\\?\` form when long (`freally-platform/src/win_path.rs`); Settings → Transfer → *Paths too long for Windows*; *Windows long paths* with *Turn on…* (`long_paths.rs`). Open (roadmap): turning Windows' long paths on needs the owner's UAC Yes (this PC has them on already): a Live-To-Do row.
```text
Freally File Manager, docs/ROADMAP.md › 17.5ae. Confirm on the release build that @transfer.long-paths (67-long-paths.spec.ts) is green: every choice picked in Settings, a copy past 259 characters each, the Windows setting's state read. Leave the UAC "Turn on…" as the owner's Live-To-Do row (needs you), with the exact steps. Tick when the spec is green and the row is written, naming both.
```

### 17.5af — Verify after copy in the progress · ☐ open (built in `9f909a8`)
State: `verify_progress.rs`, `bytesVerified`, the bar drawn in two halves (`job-progress.ts`). `@copy.verify-progress` went red on 2026-12-03 (86 → 94 → 99 → 34), was fixed by `079e118` and `058baf0`, and is green in the 113/113 leg. Open: WebKit's test (roadmap Verify: "and WebKit's").
```text
Freally File Manager, docs/ROADMAP.md › 17.5af. The CDP half is proven (113/113, 2026-12-03). Run WebKit's copy.verify-progress test in the Linux leg (17.5l's rules), fix any red with a test watched failing first, and tick naming both runs.
```

### 17.5ag — Freally stays the copier after a restart · ☐ open (built in `9f909a8`)
State: the registration names the installed app (`explorer_hook::registered_exe`); the Explorer pass restores the loader's entry. Open: the proof is a real restart with the installed app (needs you).
```text
Freally File Manager, docs/ROADMAP.md › 17.5ag. Prepare the owner's step as a guided-pass row: with the installed release app set as the default copy handler, restart Windows, then Ctrl+V a file in a folder; Freally must take it. Write the exact steps into Live-To-Do-List.md (needs you), ask him when he chooses to restart, and record his dated result. Tick only on his pass.
```

### 17.5ah — As fast as Robocopy, and as fast as its engine · ☐ open (seven fixes in `9f909a8`)
State, build 9: mixed 1.90×, 2 × 512 MB 1.26×, 10,000 × 4 KB level (5.9 s against 5.2–6.0 s). Left (roadmap): the guard's after-look from the native copy (0.09 ms a file); the app's extra checks (0.2 s); the window's drawing (0.35 s); workers past 4.
```text
Freally File Manager, docs/ROADMAP.md › 17.5ah (and 17.5ak, which takes over its "Left" list). Verify (roadmap): @look.still-while-copying, @bench.many-files, and node scripts/bench-app.mjs --workload=small,mixed,large run through the PowerShell tool (never Bash: its sandbox slows file opens ~10×), with no app window open, at or under Robocopy. Log every run with its time in Benchmarks-11-26.md.
```

### 17.5ai — Nothing moves while idle · ✅ done 2026-11-22 (roadmap `ec74a0b` = `1485953`; the work in `9f909a8`/`1485953`)
- The wordmark stands still (since retired), the job pane draws no ring with nothing to show, and the intro lets every click through. `@look.still-while-copying` (`69-still-while-copying.spec.ts`) and `scripts/idle-probe.mjs`. The fleet's reference.

### 17.5aj — The copy chain · ☐ open ("the next session's first task", 2026-11-22; not started)
```text
Freally File Manager, docs/ROADMAP.md › 17.5aj in full (the owner's words of 2026-11-22). Build: while a copy runs, each further paste or drag Freally handles opens its own compact panel (the compact view, one job each), never another full window; the panels chain edge to edge, top to bottom, one width, moved together. Each shows its name, its bar (copy and verify halves), percent, speed, time left, files done of total, Pause and Cancel; Expand opens the job in the full window with its file list; Restore puts it back in its place. A clean end says Done ~2 s and leaves (the chain closes up); one with errors, skips or conflicts stays, marked, errors one click away, until closed; a cancelled one leaves. No intro for a copy: the intro plays only when the person starts the app (a test pins that a cold paste opens no intro window). Same-drive copies still queue (the panel says it waits); different drives run together. Fleet rules hold: nothing moves while idle, the fleet cursor, panels with their own title bars following the theme, the toggles, Settings ▸ Accessibility. Verify (roadmap): app-leg @window.copy-chain (three pastes, three chained panels, one expanded and restored, a clean one leaves and the chain closes up, an errored one stays) and its coverage entry (WebKit: never, several real windows); a Live-To-Do row, needs you watching (three Explorer pastes at once). Note: 2026-12-02's one-job fix (ccd325a) makes a paste of several items ONE job; the chain is for separate pastes.
```

### 17.5ak — Ultra-optimize: try every lever, on all three trees · ✅ done 2026-12-07 (its two held items decided the same day)
The owner's choices of 2026-12-07 (`docs/legal/decisions-2026-12-06.md`): **the rows' slowed redraw is dropped** (today's fixed 100 ms stays; it costs a copy nothing, measured); **the merge-move is changed** (Apple US 8,694,550): a move into a folder already there leaves the source folders it emptied and says so. ⚠ So no prompt here or after may rename a whole missing subfolder inside a merge, or have the app remove a merge's emptied folders, while that patent is in force (to about 2031-03-09). The lever left untried overnight, one blocking call per small file, is tried and measured on 2026-12-07 at his word (*"go ahead and try it and then test it with our own benchmarks"*).
```text
Freally File Manager, docs/ROADMAP.md › 17.5ak in full. An exploration: every idea measured before and after, outside the sandbox (the PowerShell tool), three runs each (the median), logged with its time in Benchmarks-11-26.md; kept only if it wins, reverted if not. Trees: small (10,000 × 4 KB), mixed (1,200, 456 MB), large (2 × 512 MB), plus one 4 GB file. A quiet PC first (Windows Update done, Docker and WSL off, the installed app closed; ask the owner before closing anything of his); find why Explorer has spun one core since 2026-11-20 (our shell extension is loaded in it) and fix it if it is ours. Levers (roadmap): the per-file cost (the guard's after-look from the native copy; one blocking call per small file; events batched per file); the choke point past 4 workers; the window's drawing and the extra checks; big-file NO_BUFFERING thresholds, unbuffered overlapped I/O, parallel chunks, IoRing against CopyFileExW on 512 MB and 4 GB; the medium files' buffer sizes. Verify (roadmap): the three trees at or past Robocopy in the median of three; @bench.many-files and the platform's floor tests still hold; the site and README updated with new figures (all 18 languages) only if they beat the 2026-11-21 quiet-night ones.
```

---

## Guide 2 — the phase records, Phases 19–53

The roadmap's *Guide 2 — Beyond 1.0* (it says *"the roadmap for `freally-file-manager-Build-Prompts-Guide2.md`"*, the second lost guide). The same Standing Per-Phase Rules apply, plus the changelog. The roadmap's *MUST HAVE* block is Phases 19–40, *NICE TO HAVE* 41–48, *MOONSHOT* 49–53.

### Phase 19 — 19a disk-backed enumeration; 19b snapshot source for locked files · `v0.19.84` · ✅ done 2026-04-22
- **19a:** a `freally_core::scan` backed by per-job SQLite (`e74e048`). Its standalone scan was retired on the owner's word, *"Remove it"*, at the RC mark's part 3 (2026-11-18).
- **19b:** `freally-snapshot` with VSS, ZFS, Btrfs and APFS (`83d19d1`). The VSS COM port came in the 38 follow-up 8.
- Smoke test: `phase_19_snapshot.rs`.

### Phase 20 — Crash/reboot resume with WAL journal · `v0.19.84` · ✅ done 2026-04-22
- `freally-journal` (redb): checkpoints with a running BLAKE3, and `resume_plan` (`b6405a9`). Smoke test: `phase_20_resume.rs`.
- **Fixed later:** a resume re-reads the source (RC part 2, 2026-11-18); half-made files are recopied (`24759da`, 2026-11-17).

### Phase 21 — Bandwidth shaping with schedule + auto-throttle · `v0.19.84` · ✅ done 2026-04-22
- `freally-shape`: a GCRA token bucket via `governor`, rclone-style schedules (`d4674b9`). Smoke test: `phase_21_shape.rs`.
- **Fixed later:** a cap held nothing on the fast path (`5331e21`, roadmap `679af26`, 2026-11-17).

### Phase 22 — Aggregate conflict dialog v2 · `v0.19.84` · ✅ done 2026-04-22
- Conflict profiles and rules (`0bedc2b`). Smoke test: `phase_22_conflict_batch.rs`. Listing and making a profile active were wired only at RC part 3 (2026-11-18).

### Phase 23 — Sparse file preservation everywhere · `v0.19.84` · ✅ done 2026-04-22
- `freally_core::sparse` and `freally_platform::sparse` (`f226b8c`). Smoke test: `phase_23_sparse.rs`.

### Phase 24 — Security metadata preservation · `v0.19.84` · ✅ done 2026-04-22
- `freally_core::meta`: ADS, MOTW, xattrs, POSIX ACLs, SELinux, capabilities, resource forks (`8b207b4`). Smoke test: `phase_24_meta.rs`.
- **Fixed later:** Preserve ACLs did nothing alone (RC part 2, 2026-11-18); a fast copy lost its access list.

### Phase 25 — Two-way sync with vector-clock conflict detection · `v0.19.84` · ✅ done 2026-04-22
- `freally-sync` with a per-pair redb state (`b337662`). Smoke test: `phase_25_sync.rs`.
- **Fixed later:**
  - a one-way mirror could delete its source (`42cada7`);
  - writes through a link refused (RC part 2);
  - a sync pass told the window every file (RC part 2).

### Phase 26 — Real-time mirror watcher (edge-case hardened) · `v0.19.84` · ✅ done 2026-04-23
- `freally-watch` over `notify` (`f486c54`). Smoke test: `phase_26_watch.rs`.

### Phase 27 — CDC chunk store (FastCDC) for delta-resume + dedup · `v0.19.84` · ✅ done 2026-04-23
- `freally-chunk`: FastCDC with restic's tuning, BLAKE3 packs and a redb index (`554c4e4`). Smoke test: `phase_27_chunk.rs`.

### Phase 28 — Tray-resident Drop Stack · `v0.19.84` · ✅ done 2026-04-23
- `dropstack.rs` with atomic JSON persistence (`85fd959`). Smoke test: `phase_28_dropstack.rs`.

### Phase 29 — Spring-loaded folders + native DnD · `v0.19.84` · ✅ done 2026-04-23
- `springLoad.ts`, `DropTarget.svelte` and `DestinationPicker.svelte` (`7043689`). Smoke test: `phase_29_dnd.rs`.

### Phase 30 — Cross-platform path translation · `v0.19.84` · ✅ done 2026-04-23
- `freally_core::translate` with `PathPolicy` (`6c21ee9`). Smoke test: `phase_30_translate.rs`. Its `long_path_strategy` was saved and never read until 17.5ae.

### Phase 31 — Power-aware copying · `v0.19.84` · ✅ done 2026-04-23
- `freally-power`: events, policies, a bus, actions (`58ae89b`). Smoke test: `phase_31_power.rs`.

### Phase 31b — Real OS power probes + Settings UI · ☐ box open ("deferred") — partly built (`v0.19.85`)
- **Asked:** real presentation and fullscreen probes on every system, real metered and cellular detection, a Power & State Settings tab and a header badge.
- **Git shows:**
  - `7b3ef75` (2026-04-25, `phase_31b_real_probes.rs`);
  - on 2026-06-28: `ac3455b` (real presentation and fullscreen probes), `3e3691c` (a power-policy Settings tab, 18 locales), `ad6d214` (Linux and macOS presence probes deferred to a stub), `b793e2a` (real Windows metered and cellular detection), `a900c0a`, `83b5023` and `f657acb`.
  - Gemini's review: the thermal probe (`2cb2bef`), power rules (`60e8a35`, `006dc35`).
```text
Freally File Manager, docs/ROADMAP.md › Phase 31b. Reconcile the box with the code: list what the entry asks (presentation/fullscreen FFI on Windows, macOS, Linux X11; metered/cellular detection; the Power & State tab; the ambient header badge) against what is built (the commits above; read crates/freally-power and the Settings tab). Ask the owner whether the Linux/macOS probes stay stubs. Build what is missing with tests watched failing first and an app-leg spec; tick only when every asked item is built or the owner has dropped it in his words.
```

### Phase 32 — The cloud backend matrix (32a–32i) · `v0.19.84` · ✅ done 2026-04-24
- **32a:** `freally-cloud` over OpenDAL with 12 backend kinds (`832b028`).
- **32b:** the full driver roster, the engine contract and the Remotes UI (`d6dfccc`).
- **32c–e:** transfer helpers, a cloud sink, chunked progress (`3063345`, with 33c–e).
- **32f–i:** a streaming writer, SFTP, verify on the remote, OAuth device code, SHA-256, refresh, ETag, Dropbox PKCE and hashed `known_hosts` (`044ffc8`, with 33f–i).
- Smoke tests: `phase_32_cloud.rs`, `phase_32f_minio.rs`.

### Phase 33 — Mount as a filesystem (33a–33i) · `v0.19.84` · ✅ done 2026-04-24
- **33a:** the foundation (`2dc2954`).
- **33b:** the runner, History's Mount and the setting (`3f13143`).
- **33c–e:** FUSE and WinFsp scaffolding and the inode map (`3063345`).
- **33f–i:** a real `fuser` impl and the WinFsp `FileSystemInterface` (`044ffc8`).
- Smoke tests: `phase_33_mount.rs`, `phase_33h_mount.rs`.
- ⚠ RC part 2 (2026-11-19): the WinFsp and FUSE bodies are not built (the feature is off); Mount is hidden while the backend is `noop`. Two notes for the owner if it is ever built: `mount_commands.rs` still mounts `NoopBackend`, and the WinFsp security descriptor `D:P(A;;GR;;;WD)` lets every account read the user's snapshots.

### Phase 34 — Audit log export + WORM mode · `v0.19.84` · ✅ done 2026-04-24
- `freally-audit`: a chain-hashed sink in five formats, and WORM (`01fde3b`). Smoke test: `phase_34_audit.rs`.

### Phase 35 — Encryption at rest + on-the-fly compression · `v0.19.84` · ✅ done 2026-04-24
- `freally-crypt`: age and zstd (`e2e540c`). Smoke test: `phase_35_crypt.rs`.

### Phase 36 — The CLI + declarative TOML job specs · `v0.19.84` · ✅ done 2026-04-25
- `freally-cli` (`ff9ca6b`, merged as PR #20 `3fd8d3e`). Smoke test: `phase_36_cli.rs`.
- ⚠ RC part 2: `freally sync`, `shred`, `stack`, `remote` and `audit verify` are stubs that say "staged" and exit with an error.

### Phase 37 — iOS + Android companion + PeerJS PWA · `v0.19.84` · ✅ done 2026-04-25
- `freally-mobile` (`57a4e92`, PR #21), the PWA (`646046e`, PR #22) and four deferred items (`78ff1a3`, PR #23). Smoke test: `phase_37_mobile.rs`.
- **Later:** the desktop half of pairing first joined the broker on 2026-08-22 (`928ba77`, `c073c88`, `bcf768e`). No phone has completed a handshake yet (session memory).

### Phase 38 — Aggregate dedup + the reflink ladder, and its follow-ups · `v0.19.84` · ✅ done 2026-04-25/26
- **38:** `try_dedup` (Reflink → Hardlink → ChunkShare → Copy) (`541ca72`). Smoke test: `phase_38_dedup.rs`.
- **The follow-ups:**
  - `d397819`: 14d, 14f, 17b, 17c, 17e, 17f, 17g;
  - `7b3ef75`: follow-up 3;
  - `fbe9454`: 4, the security audit;
  - `36fc7b2`: 5, the QA harness;
  - `092a25e`, `dda6547`: 6 and 7, the VSS pipe;
  - `14c276b` … `13f4bba`: 8, the VSS COM port;
  - `4e69f87` … `191ae93`: 9, the QA Playwright sections.
- **The perf series** (commits `phase-39/40/41`, 2026-04-26), merged in `e28e236`.

### Phase 42 follow-up and fix-swarm · `v0.19.84` · ✅ done 2026-04-26
- A state-of-the-art deep dive and a 21-item gap list (`55ce473`, then `6663a36`, `117e648`, `c5c3e57`).
- A 15-agent fix-swarm (`99b9a56` … `926d8bf`, `24961a0`, `c1bb5cd`), `Channel<T>` progress (`3d30250`) and a head-to-head bench harness (`9c44dea`).
- These predate the owner's 2026-11-17 rule that reviews are done by the session itself, never agents.

### Phase 39 — Browser-accessible recovery UI · `v0.19.84` · ✅ done 2026-04-28
- `freally-recovery`: axum and askama on loopback, with a bearer token (`10b92b6`). Smoke test: `phase_39_recovery.rs`.
- **Later:**
  - nothing could turn it on until RC part 3 (Settings → Server, 2026-11-18);
  - for the owner: the per-file download never finds a file, and Restore only records a "running" job;
  - Gemini's B-37, S-58 (`7b8cf18`, `1d65250`).
- ⚠ `docs/RESEARCH_PHASE_39.md` was lost on 2026-11-26 (TASK-DOCS1).

### Phase 40 — SMB compression + cloud-VM offload helper · `v0.19.84` · ✅ done 2026-04-29
- Part A (`6fe02cb`), the UI (`86599dc`), hardening (`ac5e8d5`). Smoke tests: `phase_40_smb.rs`, `phase_40_offload.rs`.
- The offload template refused every remote until RC part 2 (2026-11-18). Gemini's S-10: the release is a tag, never a path (`43efe32`).

### Phase 41 — Animated before/after tree-diff preview · `v0.19.84` · ✅ done 2026-04-29
- `freally_core::dryrun` (`7de8169`). Smoke test: `phase_41_preview.rs`.

### Phase 42 — Per-file rolling versions + perceptual-hash dedup · `v0.19.84` · ✅ done 2026-04-29
- Part A, `freally-perceptual` (`d962864`); Part B, versions (`ef1f556`). Smoke tests: `phase_42_perceptual.rs`, `phase_42_versioning.rs`, `phase_42_integration.rs`.
- ⚠ RC part 2 found that nothing in the workspace depends on `freally-perceptual`: a dead crate, for the owner.

### Phase 43 — Forensic chain-of-custody + BLAKE3 verified streaming · `v0.19.84` · ✅ done 2026-04-29
- `freally-provenance` (`d0bc971`; hardening `d822309`, `affb6f3`). Smoke test: `phase_43_provenance.rs`. Wired into the app by 17.5t.

### Phase 44 — Honest SSD-aware secure delete (44, 44.1–44.4) · `v0.19.84` · ✅ done 2026-04-29
- **44:** the sanitize API (`35f13d8`, the same commit set the version back to 0.19.84).
- **44.1:** helpers, a CoW probe, TRIM, the UI (`cef4bf1`).
- **44.2:** the IPC, thin LVM, OPAL, `SanitizeTab` (`8851ac6`).
- **44.3:** the PSID argv-leak fix and the IOCTL probe (`0926587`).
- **44.4:** SANICAP and the APFS and OPAL scaffolds (`07b3df9`).
- Smoke test: `phase_44_sanitize.rs`.
- Gemini's S-50 (`f7593c9`: never the disk Windows runs from), B-20.

### Phase 45 — Named queues, drag-merge, F2, tray destinations (45.1–45.7) · `v0.19.84` · ✅ done 2026-04-30
- 45.1 `403396a`, 45.2 `d2a40f3`, 45.3 `87280be`, 45.4 `e453ac6`, 45.5 `c47d8aa`, 45.6 `e4c311d`, 45.7 `42d8f08`, `cc624e5`, `72efae8`. The roadmap's sub-phase ids are not in this clone.
- Smoke test: `phase_45_queue_ux.sh`.
- ⚠ Build 3's handoff found queue order display-only, so "Run next" did nothing; FFM-M19's reorder and "Run next" were withdrawn on 2026-08-02.

### Phase 46 — WASM plugin runtime (46.1–46.7) · `v0.19.84` · ✅ done 2026-05-02 (commits named `phase-48`)
- `freally-plugin` on wasmtime, with capability sandboxing and four sample plugins. Commits: `1287b82` (46.1, 46.2), `b58a272` (46.3, 46.4), `935d4b5` (46.5), `b3d5550` (46.6), `1196290` (46.7), `088fe67` (2026-05-07).
- Smoke tests: `phase_46_plugin.sh`, `phase_46_plugin_ui.rs`. Spec: `64-plugins.spec.ts`.
- Gemini's S-19, S-33 and others (2026-12-02/04).

### Phase 47 — "Why is this slow?" diagnostics · `v0.19.85` · ✅ done 2026-06-28
- A live 1 Hz bottleneck badge and a 60-sample sparkline. Commits: `0636304`, `3ff9993`, `638d4ed`, `cf2210e`, `7a55e0f`, `19cb1a7`, `210957a`, `46aaa9a`, `a14b4eb`. Smoke test: `phase_47_diag.rs`.

### Phase 48 — Server mode + observability · `v0.19.85` · ✅ done 2026-06-28/29
- `freally-server` and `freally serve`: WebDAV, HTTP, S3 (SigV4), SFTP and `/metrics`; OTel; webhooks; Settings → Server. Commits: `d567bf9` … `db13db0`, `a0b3819`, `e28ec73`. Smoke test: `phase_48_server.rs`.
- Left (roadmap): a GUI-started server delivers no webhooks and exports no OTel. Gemini's S-20, S-21, S-22 (2026-12-02/04).

### Phase 49 — Sync + backup unified in one CDC chunk store · `v0.19.85` · ✅ done 2026-06-29
- `Repository` with a unified timeline, refcounts and GC (`d48fae0`); the Library drawer (`4391d19`). Smoke test: `phase_49_repo.rs`.

### Phase 50 — Cross-tool repository portability spec · `v0.19.85` · ✅ done 2026-06-29/30
- `docs/spec/CDR-0.md` (CC0-1.0) and `freally-chunk::cdr` (`d48fae0`). `freally migrate`/`export` (`36f22dd`). Importers: restic (`19325a4`), Borg (`ddcbc2a`), Kopia (`8244ae2`); review fixes `0d8a5cf`, `e04c906`. Smoke test: `phase_50_portability.rs`.

### Phase 49b–49r + 50b–50i — Kopia-class repository/backup expansion · ☐ parent box open — every child ✅ (`v0.19.85`)
- 49b–49d: `db77163` (roadmap `dcb914f`), 2026-06-30.
- 49e–50i: `300ee35`, 2026-07-01, with smoke tests `phase_49e` … `phase_50i`.
- Build 4 (`42cada7`) added `freally repo` / `key` / `replicate`, `mount --snapshot` and the `cdr-py` packaging.
```text
Freally File Manager, docs/ROADMAP.md › "Phase 49b–49r + 50b–50i". Every child is ticked; the parent is not. List each child's DEFERRED follow-ups (49f's standalone backup CLI, 49m's mount trigger, 49n's progress event and repo CLI, 49p's inline label editing, 49q's push fan-out, 50f's pytest run and PyPI publish, 50g's concrete remote backends, 50h's CLI and UI, 50i's key-management panel) and check each against the code: Build 4 (42cada7) and the RC part 3 wiring (2b419dd) closed some. Ask the owner whether the rest stay deferred; tick the parent only on his word, naming what was left. Note: a PyPI publish is an outward step: his yes first.
```

### Phase 51 — End-to-end encrypted collaboration with envelope crypto · ☐ box open — **built** (`42cada7`, 2026-08-19, in `v0.22.0`)
- **Asked:** per-file random data keys wrapped to each recipient's X25519 key via age; adding and removing members, key rotation, signed revocation tokens; SAS fingerprint checks for new members.
- **Built (`42cada7`):** `freally-collab`, with signed removals and SAS confirmation. Revocation is forward-only by design. Smoke test: `phase_51_collab.rs`.
- **Later:** the buttons (Settings → Collaboration: Encrypt a file for the team…, Decrypt a file…) at RC part 3 (`2b419dd`, 2026-11-18), on the owner's *"Add the buttons"*. Gemini's S-32 (`25d4557`), B-80 (`04dcbf6`), `b60deca`. Spec: `57-collab.spec.ts`.
```text
Freally File Manager, docs/ROADMAP.md › Phase 51. The work shipped in Build 4 (42cada7) but the box was never ticked. Check each asked item against crates/freally-collab and the app (age-wrapped per-file keys, add/remove members, key rotation, signed revocation tokens, SAS verification), and that 57-collab.spec.ts is green on the release build. Tick naming 42cada7 and the spec, or list what is missing for the owner. Record the feature's verdict in docs/legal-review.md if it is not there.
```

### Phase 52 — Three-tree state machine for P2P bidirectional sync · ☐ box open — **partly built** (`42cada7`)
- **Asked:** replace Phase 25's vector-clock logic with a LocalTree / SyncedTree / RemoteTree machine and a two-phase commit on `SyncedTree`; the conflict UI shows all three states.
- **Built (`42cada7`):** `freally-sync::tri_tree`, a three-tree decision matrix, opt-in, off by default, for `SyncMode::TwoWay` only.
- **Later:** the engine switch in the Sync drawer (RC part 3, 2026-11-18). RC part 1 (2026-11-21): `freally_sync::SyncedTree` has no caller in the engine, for the owner.
```text
Freally File Manager, docs/ROADMAP.md › Phase 52. Built in part (42cada7): the tri_tree matrix, opt-in, TwoWay only; SyncedTree has no engine caller (RC part 1). Ask the owner whether Phase 52 means the full replacement (the machine plus the two-phase commit on SyncedTree, the conflict UI showing three states) or the opt-in matrix as shipped. Then either build the rest (tests watched failing first, an app-leg spec in 46-sync.spec.ts, WebKit's) or tick it with his scope quoted.
```

### Phase 53 — Interactive 3-way merge UI for non-text files · ☐ box open — **partly built** (`42cada7`; wired `2b419dd`)
- **Asked:** image alpha-blend and heatmap diff, PSD layer by layer; audio waveform and spectrogram; a video thumbnail strip with side-by-side playback; PDF page pairs; an external-editor hand-off.
- **Built (`42cada7`):** `freally-mergeview`. Images and PSD decode fully, audio yields a waveform, video and PDF get a structural diff only. ffmpeg is user-supplied and opt-in.
- **Later:**
  - wired on the owner's *"Build it now"* (RC part 3, `2b419dd`): Compare in the conflict dialog and the Sync drawer (image blend and heatmap, waveforms on the plot kit, video, PDF, PSD);
  - the AAC decoder removed and banned (`34ce781`, TASK-LEGAL1);
  - Gemini's S-41 (`f26b16b`), S-42, B-62.
```text
Freally File Manager, docs/ROADMAP.md › Phase 53. Built in part. Check each asked item (spectrogram, video side-by-side playback, PDF page pairs, external-editor hand-off) against crates/freally-mergeview and the Compare view; for each missing one, first a free patent search (Google Patents) and a licence check of any crate (no AAC: banned in deny.toml since 34ce781), recorded in docs/legal-review.md; then build it with tests watched failing first and an app-leg spec, or ask the owner to drop it. Tick only when every asked item is built or dropped in his words.
```

---

## The feature roadmap's builds (FFM-M01–M24, and Build 4)

### Build 1 · `v0.20.0` · FFM-M01–M08 · ✅ shipped 2026-07-19 (`b52b2a1`, pre-rewrite `0224813`)
- **Built:** the Explorer copy takeover (FFM-M01, later rebuilt by 17.5x/y), transactional undo, Delete to the Recycle Bin, eject after a job, sleep-inhibit, content-aware collision policies, the failed-file ledger with Retry failed, checksum sidecar jobs, and the first-run EULA gate.
- **Since:** the EULA moved onto the fleet's eula-kit (`3ce1304`, 2026-11-17), and `EULA.md` now grants the AGPL-3.0-only (effective 2026-12-04).

### Build 2 · planned `v0.21.0`, shipped in `v0.22.0` · FFM-M09–M16 · ✅ 2026-07-25 (`c553f86`, pre-rewrite `ad00a49`; fixes `b58d865`)
- **Built:** the hash inspector, the verification certificate, verify-only re-audits, the filename doctor, file-list import, preflight report export, damaged-media salvage, and the whole-job elevated batch. `b58d865` fixed 15 bugs.

### Build 3 · `v0.22.0` · FFM-M17–M24 · ✅ 2026-07-31 (`ebeb6d2`, pre-rewrite `0cd0900`, the id `BUILD3-HANDOFF.md` names); closeout `ffe1a92` 2026-08-18
- **Built:** the scheduler UI, queue affinity, per-job priority (reorder and Run next withdrawn on 2026-08-02), favourites and recent pairs, portable mode, the accessibility stable gate, the source-stability guard, and launch at login.
- **Its handoff** (`BUILD3-HANDOFF.md`) listed 15 bugs. Four were in the FFM-M23 guard, one of which deleted the intact source on a move under the default `Warn`. `ffe1a92` closed them before the tag.

### Build 4 · `v0.22.0` · ROADMAP Phases 51–53 · 2026-08-19 (`42cada7`, pre-rewrite `309006b`)
See Phases 51–53 above. This is not the feature roadmap's Build 4.

### v1.0.0 · the correctness release · 2026-08-20/22
- `17296f5` (pre-rewrite `2ea3380`), *Operation_Optimization*: a pass over the whole codebase (performance, simplification, security review and code review, section by section, every finding fixed).
- `4244b71` (pre-rewrite `812aab1`), *Release 1.0.0*: every version surface bumped.
- `98ced34`: the last five review-backlog items.
- 2026-08-21/22: the helper shipped with the app (`50f0dd9`), "Check for updates" reached its endpoint (`3e2e5f6`), the installers stopped doubling the version (`163583c`), mobile pairing.

### Never built: the post-stable Phases 1–9 (FFM-N01–N72)
None of the 72 Nice-to-Haves has a Shipped note. Their planned versions (v0.23.0 to v1.0.0) were overtaken. They are the future ladder's material (below).

---

## Tasks outside the phase list

| Task | State | Where |
|---|---|---|
| TASK-DH1, the default delete handler | ☐ open | prompt above (2026-12-02) |
| TASK-DOCS1, the lost docs | ☐ open (this guide done 2026-12-05) | prompt above |
| TASK-LEGAL1, `docs/legal-review.md` | ✅ done 2026-12-05 (`87667fd`, `34ce781`, `10e1bf1`) | roadmap line 73 |
| TASK-CI1, switch to hosted CI | ☐ box open; `ci.yml` runs on push, its matrix set by `c887fb5`; commits since 2026-12-05 carry no `[skip ci]` | roadmap line 214 |
| THE NAME IN THE TITLE BAR | ✅ 2026-12-04 (`b2e971e`); the caption not yet looked at on screen | 17.5f |
| THE FREALLY INTRO, changed | ✅ 2026-12-04 (`7bc770f`, `761419e`) | 17.5ad |
| ACCESSIBILITY, REALLY GOOD | ☐ in part: Settings ▸ Accessibility (`3106247`, 2026-12-05) | below |
| BEFORE GOING PUBLIC | step 1 ✅ (`a39f07d`); steps 2–4 with the owner | below |
| TASK-F01, TASK-F02 | void under the current rules | *Current rules* |

### Prompt — ACCESSIBILITY, REALLY GOOD (open)
```text
Freally File Manager, docs/ROADMAP.md › "NEXT SESSION, FIRST — 2026-12-04", item 3, and the global rule "Accessibility, really good". Done: Settings ▸ Accessibility (3106247: colour vision, contrast, motion, text size, its own [accessibility] group). Do the rest to WCAG 2.2 AA: every control named and changes announced (aria-live); the whole app by keyboard in a logical order with a visible focus; every canvas drawing's values as text; red-green, blue-yellow and monochrome-safe modes from Okabe–Ito with no meaning by colour alone; text 100–200 % over the whole UI; high contrast and forced-colors; 4.5:1 and 3:1 in both themes; nothing flashing over 3 a second; 24 px targets, no timed action, a keyboard way for every drag; shortcuts listed in Settings. Palettes, high contrast and text scale come from Freally Bugs/ui-kit (cut there first, synced, never built here). Tests: @axe-core/playwright over every screen in both themes and every colour mode, keyboard-only runs of the main tasks (Freally Wavelyne's e2e/a11y.spec.ts and src/test/axe.ts are the reference), an app-leg spec; Narrator and NVDA as rows in the owner's guided pass.
```

### Prompt — BEFORE GOING PUBLIC (with the owner, in his session)
```text
Freally File Manager, docs/ROADMAP.md › "BEFORE GOING PUBLIC — 2026-12-05 morning". The repository stays PRIVATE until the owner does these himself, with you, every CI run fully green first. Step 1 (the freally-bugs pin) is done (a39f07d); the third-party notices and the .claude credits are done (5195974). Step 2: ci:local, the hosted Linux and Windows runs and the whole app leg on the release build, each green and reported gate by gate. Step 3: his personal addresses out of the history on GitHub and on this PC with Havoc Software\_rewrite-backups\2026-12-05\address-scrub\tools\ (scrub.py prepare|push|local, disk_scan.py; verified bundles first; the rules files are never committed), then docs/bug-fixes.md harvested again and pushed. Step 4: public_audit.py over the rewritten history; he makes it public himself. No release tag is pushed and release.yml is not run until it keeps nothing (no artifact, no release upload, not even a draft). Show him the audit summary first; ask only what needs his choice.
```

---

## Prompt for the closeout

Use this on its own when a phase's or a rung's tasks are finished but it is not yet closed. It is the feature roadmap's *THE PHASE CLOSEOUT* (its eleven steps, 2026-10-17), brought up to the current rules:

```text
All tasks of <phase/rung> in docs/ROADMAP.md are ticked. Run the closeout for Freally File Manager, in order, reporting each step as run or not run (never claim a step you did not run):
1. /simplify over the whole phase diff, IN SLICES, BY YOU (never agents, a fork or a workflow): cut the change into slices one reading holds (a crate, a module, a group of components).
2. With step 1, per slice: /code-review + /security-review (its false-positive filter kept). For each slice: all three reviews, then every fix (each bug with a test watched failing first), then the next slice. The Done block says how the slices were cut and what each found.
3. Version and docs, BEFORE CI (its gates read them): the version in Cargo.toml (workspace), apps/freally-ui/src-tauri/tauri.conf.json, apps/freally-ui/package.json and the packaging manifests; docs/CHANGELOG.md ([Unreleased] → the version) and scripts/site/changelog.md; docs/ladder.json (a done rung's summary written for the site: no task ids, no planned work); README, docs/ARCHITECTURE.md, docs/SECURITY.md if the threat model changed, docs/USER_GUIDE.md, EULA.md if behaviour changed; docs/legal-review.md (every new feature's verdict, every new dependency, a free patent search per new technique); new strings in all 18 locales (node, never sed); docs/documentation.html current; Live-To-Do-List.md.
4. ci:local: node scripts/ci-local.mjs on the owner's laptop, logged to C:\Users\miken\.claude\ci-logs\Freally File Manager\ci-local-full-YYYYMMDD-HHMM.log, watched with node C:\Users\miken\.claude\ci-gates.mjs watch <log> under Monitor: each gate as it finishes and the next gate with its time last run; at the end N of M green and the total against the last full run. Then the UI gates it does not run: pnpm --dir apps/freally-ui check, test:e2e. Fix every red; re-run ONLY the red gates (--only=…).
5. The app leg, the whole of it: pnpm --dir apps/freally-ui test:e2e:app on the release build (every feature from Phase 0 on, every benchmark against its threshold, under 15 minutes), the phase's new features in e2e/app/coverage.json first. It takes the screen and the mouse: ask the owner first; it refuses to start while any other File Manager runs. Reported test by test against the last full app-leg log.
6. The hosted runs, read and reported: gh run list / gh run view for the push (ci.yml: Linux and Windows while private; macOS too once public). Never claim a macOS pass that did not run on macOS. The local Linux runner (docker/linux-parity) is the fallback when GitHub is down, and runs once at each RC mark.
7. The release app on the owner's PC: 200 GB free on C: and the RAM rules first; pnpm tauri build in apps/freally-ui, hidden, logged; installed from its own installer (his UAC click). Kept locally, never uploaded anywhere (no release asset, no draft, no artifact).
8. Commit and push: Conventional Commits, Bug-fix: lines for fixes, the Smoke-Test: line; git pull --rebase origin main, git push origin main; never --force or --no-verify. Confirm gh repo view --json visibility still says what the owner set.
9. A tag only on the owner's word, and no v*.*.* tag while release.yml would upload anything.
10. target/: only with C:\Users\miken\.claude\target-prune.py plan first, then prune; the release binaries, installers and the files to run them always kept. Delete nothing else without his word.
11. On paper: the Done block (every step with its evidence), the roadmap's ticks, the feature roadmap's Shipped notes, docs/ladder.json; docs/bug-fixes.md regenerated with Freally Bugs' fixes/harvest.py and committed; the handoff for the next session (in docs/ROADMAP.md's next-session block, and Havoc Software\HANDOFF.md's part for this app), committed with git add -f where .gitignore names it; git status --ignored shows no doc ignored and untracked; the session memory. The docs site is published only on his word (Freally Bugs' publish.py --dry first; it refuses any download link).
Nothing is closed until step 11. Report: each step, every run gate by gate, the tests added (and which you watched fail), anything unproven, anything that needs the owner.
```

---

## Prompt for the RC mark (Phase 17.5m)

THE RC MARK runs at `v1.0.0-rc` and again at `v2.0.0-rc`. Here it is 17.5m. The roadmap tied it to the v1.1.0 closeout (*the RC mark run before its tag*), but v1.1.0 was tagged on 2026-11-22 with parts 2–6 open. ✅ **Answered 2026-12-07:** it is the v1 line's RC mark, done now in Phase 17.5 before 17.5h and the next tag (the owner left the choice to Claude: *"i trust your instincts"*).

State of each part (`docs/ROADMAP.md` › 17.5m):
- **Part 1, `/simplify` over the whole tree** — ✅ done 2026-11-21, by the session, in ten slices (373 clippy findings read in place). Committed in `9f909a8`/`1485953`: `main` has no other commits between `2b419dd` (2026-11-18) and them.
- **Part 2, `/code-review` + `/security-review`** — ☐ open. Slices done 2026-11-18 and 11-19: the elevated helper, the forensic chain, the IPC gate, sync, the engine, the server, recovery, cloud, restore, the interface, the shell extension, the journal, `freally-platform`'s overlapped engine, `freally-core`, `freally-sync`, `-chunk-remote`, `-shape`, `-chunk`'s key file, the importers, mount, sanitize, `paste-catch`, `serve` and `perceptual`. Since then, Gemini's external review (2026-12-01/04, `docs/reviews/gemini-2026-12-01.md`) and its fixes (numbered S- and B-, up to S-72 and B-84 in the commit subjects). The roadmap does not list which slices are left (*unknown*).
- **Part 3, the wiring check** — ☐ open. 274 of 274 bridge commands reached from the interface by 13:00 on 2026-11-18 (`scripts/wiring-map.mjs`, `2b419dd`).
  - Left for the owner: the recovery page's per-file download and Restore; a favourite's Shortcut never registered; an overwrite that fails midway loses the old file (write to a temporary file, then rename).
  - The Done block's full list is not yet written.
- **Part 4, the release app in full** — ☐ open.
  - Build 4's leg (2026-11-18): 32 of 39 gates.
  - The whole CDP leg: 113 of 113 on 2026-12-03, 110 of 113 on 2026-12-05.
  - The WebKit leg: green per `2b419dd`, its build *unknown*.
  - Still open: a sync of 4,500 files takes 100 s in the app against 17.6 s alone.
- **Part 5, `Live-To-Do-List.md` ticked from the runs** — ☐ open.
- **Part 6, THE OWNER'S GUIDED PASS** — ☐ open. Built on 2026-11-18 (`pnpm test:guided`, `e2e/guided/guided.spec.ts`, `tests/unit/guided.test.ts`, `62-guided.spec.ts`); the owner runs it.

```text
Freally File Manager, docs/ROADMAP.md › 17.5m and THE RC MARK. It closes the v1 line's RC mark (placed 2026-12-07), before 17.5h and the next tag. In order, every finding fixed with a test watched failing first:
Part 2: /code-review + /security-review over the WHOLE tree, together, in slices by you (never agents). First list the tree's slices (every crate, the app's backend, the interface, the scripts) against the slices the roadmap's part 2 already records, and against Gemini's review verdicts (docs/reviews/), so nothing is reviewed twice and nothing is missed; then the rest, slice by slice.
Part 3: the wiring check: every control, command, setting, menu item, shortcut and message traced from the interface to its handler and back (scripts/wiring-map.mjs --strict, check-app-coverage.mjs), the list written into the Done block; nothing dead, unwired, doing other than it says, or on a mock. Take the owner's open items (recovery download and Restore, favourite Shortcut, the overwrite that loses the old file) to him with a fix proposed for each.
Part 4: the release app in full, on release builds only: the whole CDP app leg on his PC (every feature, every benchmark), the WebKit leg (hosted Linux or the local container; say which); whatever neither reaches becomes a named Live-To-Do-List.md row. In every per-feature test of both legs, THE SWEEP (every option of every combobox and listbox, every radio, every toggle both ways, every slider to both ends, every tab, menu item and button, each change read back from the backend or shown by the interface), THE INVENTORY (any interactive control by role or bridge command no test worked fails the run), THE GUARD (any console error, uncaught exception, unhandled rejection, failed bridge call or request, error banner or crash report fails the test, and after every test the app's own fault reports are asked through the e2e build's test-only door). Their limits: debug assertions stay with the debug-build tests in ci:local; edge inputs with the edge-case suite; what no browser reaches with Live-To-Do rows.
Part 5: Live-To-Do-List.md ticked from the runs, each ticked row naming its spec and run; the rows left labelled needs you / needs you watching (at the top, each with why) or another OS; the counts at its top.
Part 6: the owner's guided pass (pnpm test:guided, watch mode), after part 5, on the installed release build, only when he is at the PC and says so; Live-To-Do-List.md updated after every row he answers.
Every run reported gate by gate; red tests re-run by themselves. Then the closeout.
```

---

## The future-ladder prompt

`docs/ladder.json` names no rung after `v1.1.0`. The open work is:
- the roadmap's open 17.5 steps (with the RC mark);
- TASK-DH1;
- Phases 31b, 52 and 53 (and 51's box);
- the feature roadmap's unbuilt FFM-N01–N72, its nine post-stable phases: rename and metadata; duplicates and disk insight; compare, merge and sync power; archives, images and devices; resilience and media health; links, permissions and filesystem depth; automation and desktop integration; LAN and device-to-device; cloud and repository power.

The owner names each rung and its version. A WebKit leg and an RC mark come again at `v2.0.0-rc`.

```text
You are working on Freally File Manager, rung vX.Y.Z, which the owner has named and scoped (quote his words in the roadmap). Read only the entries the rung takes: docs/ROADMAP.md's sections, and for feature-roadmap items Freally-File-Manager-Feature-Roadmap.md's FFM-N entries and that phase's Definition of Done. First expand each item into a roadmap task with Files, Notes and a Verify line (its app-leg spec named), and write them under a new rung heading; add the rung to docs/ladder.json as planned only when the owner says. Before building each technique: a free patent search (Google Patents), its result in docs/legal-review.md ("nothing found", never "never patented"); a live patent found means the feature is changed until no claim reads on it, or it comes out. The feature roadmap's constraints still hold: no AI/ML; $0 to the owner and his users (no paid API, service, certificate or infrastructure); local-only (LAN features off by default, never the internet); no kernel drivers; every dependency allowed by deny.toml and credited in THIRD-PARTY-NOTICES.md. Work the Must-Haves in order, then the Nice-to-Haves as time allows; say in the Done block what moved up a rung. Every item: tests watched failing first, its app-leg spec and coverage entry, 18 locales. Finish with the closeout prompt; at v2.0.0-rc also the RC mark and the WebKit leg. No tag and no release without his word; no installer anywhere public.
```

---

## Session hygiene

- **Two heavy jobs at most, across every terminal** (the owner, 2026-12-05 19:10, through this repository's session; recorded in Freally Sourcerer's `HANDOFF.md` and Freally OS's roadmap). Heavy means CI runs, release builds, big test compiles, Docker or WSL soaks. A second starts only while **11–12 GB stays free** with the first running.
  - Before each: `powershell -NoProfile -File C:\Users\miken\.claude\ci-slots.ps1` (two CI runs at most) and the free RAM.
  - The global floors still hold: never under 4 GB free; 200 GB free on C: before any release build; every Docker run capped at 7.25 GB (`docker/linux-parity/README.md` runs it with `--memory 7424m`; V1.1.0-HANDOFF passed `FMM_CI_LINUX_MEM=7424m`), with the 15 s cache-drop loop.
- **Message the peer sessions before each heavy step** (V1.1.0-HANDOFF: *"message Wavelyne and Sourcerer"*), and say when your heavy queue is off.
- **Compile gently:** `--jobs=2` at below-normal priority, set on your own build's PIDs (V1.1.0-HANDOFF's `lowprio.ps1`). Never seven crates' tests at full parallelism beside other sessions' legs.
- **Never take the screen while the owner works.** The app leg, the Explorer pass, a release window and the intro take his window and mouse. Run them while he is away or once he says OK, and tell the peers.
- **Kill only your own PIDs.** Keep the PID a run prints and stop its tree (`taskkill /pid <pid> /t /f`). Never by image name or command-line pattern: every fleet app has a `scripts/e2e-app.mjs`, and Freally Sourcerer's binary was once named `freally-ui.exe` too.
- **Build without a window.** Never `cmd /c start …`: it opens a console on his screen, and closing it kills the build. Use `run_in_background` with plain redirection, or `Start-Process -WindowStyle Hidden -RedirectStandardOutput`.
- **Never `sed` the `.ftl` locale files.** They are CRLF with stray lone CRs (git keeps them as `-text`); sed rewrites all ~2,000 lines of all 18 files and garbles Arabic. Edit them with node (`split(/(\r?\n)/)`, change the line, `join("")`) and check with `git diff --numstat` that only the intended lines changed.
- **Time through PowerShell, never Bash.** The Bash tool's sandbox slows every file open about tenfold (10,000 small files: 45–50 s from Bash against 5 s from PowerShell). Close any app window before timing: the open window slows every copy on the PC.
- **If Claude Code stops a background shell for low memory,** do not restart it on your own. Put back anything the job had swapped (a red/green swap leaves the tree red), end its orphaned `rustc` by PID, tell the peers, and wait for the owner's word.
- **Batch, then build.** Many fixes, proven by `cargo test` (debug), vitest, svelte-check and the mocked Playwright suite, then one release build: a fat-LTO link is about 12–17 minutes.
- **Re-run only the gate that failed,** unless the fix changed behaviour. Never skip the hosted CI, though: macOS can't be exercised locally.
- **The clone lives on NTFS at the Desktop path.** Drive letters on this PC are not stable. `E:\Havoc Software\Freally File Manager` is an old exFAT clone: never edit it, and never touch E: unless he says so, live.
- **Read the big files by section.** `docs/ROADMAP.md` is about 400 KB (grep its headings), the feature roadmap 150 KB, `docs/CHANGELOG.md` 80 KB.
- **Another session may be in this repo:** `git status` first, and never commit or revert changes you did not make. Restoring never overwrites a file (`<name>.recovered-<source>` beside it).
- **Delete nothing without the owner's word at the time:** not a branch, a worktree, a draft release, a log or a scratch file in the project.

---

## Troubleshooting

1. **A fresh checkout can't fetch `window-picture-v1`.** The public freally-bugs history was rewritten on 2026-12-05, so the old pin `8953980c3926266964b8d3fdae9e35cc013d50d5` exists nowhere. `Cargo.lock` must name `c8a888c0eb24a6c8ef82dcc008b28c544122a978` (done in `a39f07d`); run `cargo fetch --locked`. If a newer freally-bugs rewrite strands another pin, do the same with a `Bug-fix:` line.
2. **The app leg refuses to start, or drove the owner's own File Manager.** Since `162b8fd` it refuses while any other File Manager runs: they share the one-instance lock, the paste pipe and Explorer's entries. Close them; his copy only on his word. To build beside a running release, use `--own-target` (`target/e2e-build`).
3. **`@look.caption` red after a Windows Firewall prompt.** The prompt left the window inactive. This is the environment, not the app: re-run it by itself.
4. **A hosted Windows test red on GitHub's temp folder** (ACL counts, OS error 1920, links). The runner's temp folder has its own entries and links. The tests make their folders in an ordinary folder under the workspace (`1a1588b`, `6bec401`, `7335156`): fix the next one the same way.
5. **A paste of several items made several jobs, or a clash went unasked.** These are regressions of `ccd325a` (one job) and `1786f8e` (ask by default). `72-one-job.spec.ts` (`@copy.one-job`, `@copy.ask-by-default`) catches both.
6. **A job's percent goes back while it verifies** ("86 → 94 → 99 → 34"). The walk was held back to the copy's pace, so the total grew. Fixed by `079e118` (the walk runs ahead) and `058baf0` (the figures never dip).
7. **A partial app-leg re-run closes the app after its first copy.** A fresh profile's When done is Exit. The partial run keeps `10-when-done`'s precondition, When done = Keep open (`f772bad`, roadmap `6e6226b`).
8. **History's purge deletes fresh rows.** Writers once recorded a start of 0 (1970). `record_start` stamps the clock, and old rows are repaired on open (`2d83e07`, roadmap `0199d14`).
9. **Explorer's Ctrl+V isn't caught on Windows 11.** On build 26300 it no longer passes through `IFileOperation`. The catch is at the folder's drop (`drop_hook.rs`). Set `HandlerLog` = 1 to see whether the handler is installed and called.
10. **After a restart Freally is no longer the copier.** The registration named a build folder's exe that `cargo clean` deleted. Install the app: the registration names the installed one (`explorer_hook::registered_exe`, 17.5ag).
11. **Another copier's question appears on Ctrl+V.** That is a rival copy handler answering first. Make Freally the default in Settings ▸ Shell; `rival_handlers.rs` offers to remove it (17.5y).
12. **Installing one Freally app ends another's windows.** NSIS ends a running app by its binary name. The binary is `freally-file-manager.exe` since 17.5s; never stop anything by name.
13. **A locale file shows a 36,000-line diff.** Someone used sed. Rebuild from `git show HEAD:<file>`'s bytes plus the intended lines (with node), and check `--numstat`.
14. **The app leg's page grows to gigabytes.** That is an endless frame callback or an undrawn list: auto-scroll piled up to 8 GB (`03a5f77`); the File list drew every row (`f999222`, now only the rows in view). Look with `scripts/idle-probe.mjs`.
15. **Mobile pairing never connects.** Only `0.peerjs.com` and `1.peerjs.com` serve. `*.peerjs.com` is a wildcard DNS record, so resolving proves nothing, and the phone app's CSP blocks every other host. No phone has completed a handshake yet.
16. **The Docker parity container can't write the repo.** Docker Desktop 29.9.3 mounts with Linux metadata on: files an old container made as root are read-only to uid 1000. `chown -R 1000:1000` from a `--user 0` container. From Git Bash, pass `MSYS_NO_PATHCONV=1` with `-e CARGO_TARGET_DIR=…`.
17. **A tag push started a GitHub run.** `release.yml` triggers on `v*.*.*` and uploads assets and artifacts. Cancel the run (`gh run cancel <id>`), say so, and change `release.yml` to keep nothing before any tag is pushed.
18. **Checking a release build.** The installer must hold `freally-helper.exe` beside `freally-file-manager.exe`. "Check for updates" finds nothing by design while no update file is published; it must fail quietly.
19. **`check-*-kit` fails.** A kit (cursor, plot, ui, eula, intro) differs from its source: sync it from Freally Bugs with the kit's `sync-kit.mjs`, never edit it here (`5547544` synced the cursor kit to `ae6e8fc4d6f8`).
20. **`check-no-downloads` or `publish.py` refuses the site.** A download link, installer link or Download button is on a page. Remove it; never weaken the gate.
21. **The docs site's two pages and line endings.** `docs/index.html` is LF and `docs/documentation.html` CRLF: a script that edits both matches line endings per file.
22. **Sync is slow in the app** (4,500 files: about 100 s against 17.6 s for the engine alone). Known and open, not the window's events (17.5m part 4). Measure before guessing.
23. **A test that touches the source-stability guard.** Build 3 shipped a guard that let a move delete the intact source under the default `Warn` because no test moved a file with a journal attached (`BUILD3-HANDOFF.md` § 1.6). Any guard or resume change needs that test.
