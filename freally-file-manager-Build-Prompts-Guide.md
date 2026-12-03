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
