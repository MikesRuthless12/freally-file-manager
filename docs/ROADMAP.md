## ▶▶▶▶ THE DAY, 2026-12-07: the owner back; his three choices; today's task list (kept current after every task)

The owner, back at about 07:30 and here for a while (his words): *"as far as the leftover test for the title-bar, go ahead and redo that now, and ensure it is green. as far as the not tried speed improvement, go ahead and try it and then test it with our own benchmarks to see if there is any improvement whatsoever"*; *"the firewall prompt i allowed already for Wavelyne"*; *"if you need to do another release build then i don't mind, just do that last for now. after you do the improvements and do another release build, i will start a new session and we will start the next phase"*; *"as far as the github, apple patent, and the right build version for what is waiting for me, i trust your instincts on all 3, i just want to ensure that the patent is fully cleared of any wrongdoing on my side, and i want to ensure that dropping the idea for drawing rows and the 100 ms, is the right move!"*; *"I also want to ensure that our file copier/mover is just as fast as Windows because i know that robocopy is faster than Windows and i want to ensure that mine beats both, if at all possible on as many tests as possible"*; then *"ensure that you create a full tasklist and complete it fully before i start a new session"*.

**Today's task list** (each finished task ticked here, committed and pushed):
1. ✅ **The title bar's test, green** (08:00, `app-leg-only-20261207-0800.log`): `@look.caption` passed (3.7 s; 5 passed, 1 skipped, 12.2 s against last night's 4 passed and 1 red in 16.0 s). The prompt answered, the bar reads the theme's ground in dark and light.
2. ✅ **His three choices, recorded and built:**
   - **17.5ak-H2 (Apple US 8,694,550): changed, so no reading of the claim applies.** A move into a folder already there now leaves the source folders it emptied and says so (claim 1's last step, deleting the emptied source folder, is never performed; nor its whole-subfolder move). Record 2 in `docs/legal/decisions-2026-12-06.md`, the register (**changed**), 17.5ak-H2, the guide, the changelogs. The legal gate is green, so GitHub's three *clippy + test* jobs go green with it.
   - **17.5ak-H1: dropped.** Today's fixed 100 ms stays (it costs a copy nothing, and a fixed rate is outside every claim of the family).
   - **17.5l and 17.5m: in Phase 17.5, next, before its closeout and the next tag** (the v1 line's RC mark, owed since `v1.0.0`; the second WebKit run stays at `v2.0.0-rc`).
3. ✅ **One blocking call per small file** (`e7d938f5`), built test-first (7 tests watched failing). The engine alone: 10,000 files 4.09 → 4.04 s, the mixed tree 0.52 → 0.53 s (nothing). **The release app, timed both ways from one build** (`FREALLY_ONE_CALL=0`), eight alternating rounds: 10,000 files level (4.99 s on, 4.94 off), **the mixed tree 7 % faster** (0.585 s on, 0.63 off; ahead in three of four pairs): in the app the runtime also carries the window's events. **Kept**, the switch with it.
4. ✅ **The race against Robocopy and Windows** (`Benchmarks-11-26.md` § 13; at his word his T7 and easystore too, *"Both E: and D:"*, nothing left on either): copies and moves of three trees to three drives, **Freally fastest in 17 of 18**. Found and fixed on the way: **the drive probe of C: needed an administrator** (`d9675b88`), so Auto never gave his NVMe its eight workers.
5. ✅ **The one loss closed** (his word: *"fix the hard disk large-file gap, then do the release build"*, *"after new benchmarks for the large-file gap"*): 2 × 512 MB to the hard disk, two copies side by side seeking its head. A hard disk's files from 256 MB now go through the overlapped copier in 128 MB writes, one in flight, past the cache (`e7d938f5`, test watched failing; fixed table entries, the register's cleared kind). Re-raced, settled: copied **10.79 s** against Robocopy `/MT:8` 12.95, Robocopy 13.21, Windows 13.56; moved **10.62 s** against 14.20, 15.07, 18.08.
6. ✅ **The release build** (11:17–11:44, from `e7d938f5`: the app 21.5 min, the command line 5.1, the helper 0.6), and on it:
   - **the one call timed in the app**, both ways from the one build: kept (item 3);
   - ✅ **the race live on the screen** (11:47, `bench-app.mjs --live`: Robocopy in its own console window, Windows' copy with its own dialog, the app over CDP): 10,000 files **4.89 s** against 25.30 and 31.31 (5.2× Robocopy, 6.4× Windows), 1,200 mixed **0.72 s** against 3.04 and 4.60, 2 × 512 MB **0.43 s** against 0.86 and 0.72;
   - ✅ **the whole app leg: 120 of 120** (12:10, `app-leg-full-20261207-1210.log`: 115 main in 611.1 s against 662.5 s last night, 3 relaunch, 2 intro; `@bench.many-files` 1,984 files/s). The first run (11:49) went red from test 61 on: **his own Explorer started his copy-handler loader at 11:56** (his handler is Freally), it took the paste pipe, and every Explorer test after it timed out; the leg's end then stopped his loader as if it were the leg's. Fixed (`5cd397e8`, test watched failing): the leg stops only loaders started while its own Explorer tests ran. His loader started again as his Run key starts it (12:22, today's build). `@activity.follow`'s check fixed to the row the list follows (eight files in flight now);
   - ✅ **the target cleaned** (24.1 GB of intermediates; the release files kept, his loader's app among them; C: 286.9 GB free); Wavelyne told.

**Where the day stands (every task above done):** ✅ GitHub on `45a925a0` (his choices): **13 of 13 green**, the first since the flag opened (clippy + test Linux 16.8 min, Windows 22.7, macOS 22.2). ✅ On `e7d938f5` (the speed work): **13 of 13 green** (clippy + test Linux 18.8, Windows 18.6, macOS 16.5; the two macOS jobs re-run once GitHub had a runner, as on every run today: *"not acquired by Runner … capacity constraints"*). ✅ On `00715621` (the leg's fixes and the docs, run `47890176153`): **13 of 13 green on the first attempt** (rustfmt 0.3 min, cargo-audit 0.3, cargo-vet 0.5, i18n 0.5, GNOME Files 0.5, overlay 0.7, cargo-deny 1.1, Tauri Linux 2.6, macOS 3.6, Windows 5.0, clippy + test macOS 17.2, Linux 19.7, Windows 25.9). This block's own commit is docs only, the same code. Nothing heavy of this session runs; Wavelyne knows. The bug-fix log: 395 fixes.

**Next session (his word: *"after you do the improvements and do another release build, i will start a new session and we will start the next phase"*):** Phase 17.5's next tasks are **17.5l (the WebKit leg)** and **17.5m (the RC mark, parts 2–6)**, placed today as the v1 line's RC mark, before 17.5h and the next tag. Their legal check: both build tests and reviews only, cleared on 2026-12-06 (`docs/legal-review.md` › *The 17.5ak check*). ⚠ Run the app leg while he is away, or ask him not to use Explorer's copy and paste during it: his copy handler is Freally, and his Explorer starts its loader, which takes the leg's paste pipe.

## ▶▶▶▶ OVERNIGHT, 2026-12-06 from 10 PM CST to 2026-12-07 afternoon: a fresh File Manager session, unattended (the owner's word)

The owner, going to bed (2026-12-06, about 8:45 PM CST): *"i want you to work on anything you need to including the next phase if you can or next 2 phases if you think you can and keep going until around tomorrow morning early or maybe tomorrow afternoon before i get back"*. He opens a fresh session for it (this one had run since 2026-12-05). His usage resets at 10 PM CST.

### ☀ The morning report (2026-12-07, for him when he's back)

**Built and pushed** (22 commits, `2bc9411a`..`392d8158`, every one on GitHub):
- **17.5ak ULTRA-OPTIMIZE: done.** Its legal check first (two agents at once, 23:10–23:40). Three levers built, each test watched failing first: more copy workers no longer slower (a folder's volume asked of the folder itself, 16 workers 9.20 → 6.08 s, `0f1269f7`); full speed while a job runs (Windows' power throttling off for the copier, 19 % on small files, `c72a07e7`); Auto's workers from the job's own drives (eight NVMe to NVMe, `ba512ce2`). On tonight's release build the app beats Robocopy's one thread on every tree: tiny files 2.82×, mixed 4.16×, 2 × 512 MB 1.43× (medians of three; a noisy PC, so the site and README keep 22 Nov's figures until a quiet one). Measured and left as they are: the big-file paths (Windows' own buffered copy beats IoRing, overlapped, parallel chunks and unbuffered at 512 MB and 4 GiB) and the rows' redraw (100 ms costs a copy nothing). 17.5ah ticked with it.
- **The whole app leg on the release build:** 114 of 115 (662.5 s; last 584.7 s); `@bench.many-files` 2,012 files/s (floor 400). The one red, `@look.caption`, is most likely the screen's: a Windows Security firewall prompt from Wavelyne's test run held the foreground.
- **Fixes (7, each in `docs/bug-fixes.md`, now 393):** the volume walk behind slow workers; rustfmt and clippy slips of mine (caught before any gate ran them); the small-files speed floor flaking on GitHub's Windows runner; **the app leg took his Explorer right-drag entries away** (put back from a saved copy, identical; the leg now saves and restores every Freally registry key it can touch, and stops the loaders it started); `serde_json` under two RustSec advisories published 2026-12-06 (1.0.157 everywhere); and, from the night's own review in slices, a job asking its drives on the async runtime (now a blocking thread, folders only).

**GitHub, gate by gate, the last run** (`47815088923` on `9681c1e3`, every code change of the night in it): rustfmt 0.3 min ✅, cargo-audit 0.5 ✅, overlay Escape-to-close 0.6 ✅, i18n key parity 0.7 ✅, cargo-vet 0.6 ✅, the GNOME Files extension 0.5 ✅, cargo-deny 1.2 ✅, Tauri debug build Linux 2.9 ✅, Windows 3.2 ✅, macOS 3.8 ✅; clippy + test macOS 16.3 ❌, Linux 18.3 ❌, Windows 25.8 ❌, each **only** on the legal-gate test (176 test binaries passed first on each, the review's new runner test among them). **10 of 13.** The run before it (`5a99df7a`) the same, 10 of 13. Earlier runs in *Step 1* below; every run tonight from `5f01b9b1` on is **10 of 13**: rustfmt, cargo-audit, cargo-deny, cargo-vet, i18n key parity, the overlay, the GNOME Files extension and the three Tauri builds green; the three *clippy + test* (Linux, macOS, Windows) red **only** on `xtask`'s legal-gate test, by design while H2 waits (176 test binaries pass before it on each runner).

**Waiting for his choice** (✅ all three answered on 2026-12-07: *THE DAY*, above):
1. **17.5ak-H2, FLAGGED: the existing merge-move** (Apple US 8,694,550, to about 2031-03-09; record 2 in `docs/legal/decisions-2026-12-06.md`). Ours moves file by file and never moves a missing subfolder whole, so claim 1 as a whole is never performed; only a conditional reading of its "when…" steps could match one kind of run. Ways, free first: **no change (recommended)**; leave the emptied source folders after such a move (the claim's last step never done; speed the same; empty folders left behind); with that, clashing files copied then deleted (about 5 s per 10 GB on NVMe); wait until 2031; a licence, for later. **Until he chooses, GitHub's three clippy + test jobs stay red on that one test and nothing is released.**
2. **17.5ak-H1, HELD: the rows redrawn less often during fast copies** (the Skype/Microsoft family, to about 2031; record 1). Now measured: today's 100 ms costs a fast copy nothing (4.976 s against 4.981 s with a fixed 250 ms). **Recommended: keep 100 ms and drop the item.** The other ways (a fixed four a second; a rate in Settings; a rate fixed per job; wait; a licence) win nothing.
3. **17.5l and 17.5m** (the WebKit leg, the RC mark) say they belong at `v1.0.0-rc`, but the ladder has `v1.0.0` and `v1.1.0` done and no RC rung: which rung carries them is his.

**Also his:**
- Explorer's spinning core is **Internet Download Manager's** thread (`IDMNetMon64.DLL`), not ours: close or update it, or keep it out of Explorer.
- A **Windows Security prompt** ("allow public and private networks… Freally Wavelyne") is open on his screen, from Wavelyne's test run; both sessions left it for him. ✅ He allowed it (2026-12-07).
- Explorer's **copy handler is set to Freally** in his registry, pointing at this repository's release build, with its loader in `Run` (probably his own earlier choice, 17.5ag; left exactly as found).
- Re-run `@look.caption` alone once that prompt is answered: `node apps/freally-ui/scripts/e2e-app.mjs --no-build -- --grep=@look.caption`. ✅ Green on 2026-12-07 (*THE DAY*).
- Wavelyne's fleet question on public-domain composers' names (answered "unsure: his", both clean options written up in Wavelyne's session). ✅ Answered by him in Wavelyne's chat on 2026-12-07 (the global rule *Names that are free and legal to use stay*); nothing of File Manager's uses such a name.
- GitHub Support ticket #5109049 (from 6 Dec) is still his to watch.

**State when the night began (2026-12-06, 10 PM):** everything below this block was done. GitHub's three runners were 13 of 13 green on `5adf0739`; the last pushes (`82083a0d`, the WebDAV/HTTP DNS-rebinding fix, and `2bc9411a`, the bug-fix log) were running on GitHub. Support ticket #5109049 is open (his to watch). No heavy job of this repo is running.

**Where the night stands (kept current after every finished task):**
- ✅ **Step 2, the legal check, done 2026-12-06 23:10–23:40:** both agents at once; everything in 17.5ak clear but **one lever held** (the redraw slowed down during fast copies) and **one question about existing code** (the merge-move against Apple US 8,694,550: **flagged**; recommended: no change). ⚠ **The flag turns GitHub red by design:** `xtask`'s `release::tests::the_register_holds_no_open_flag` runs in `cargo test --workspace` on all three runners (and `ci:local`'s two legal gates), so every run's *clippy + test* fails on that one test until he chooses; every other test is read from the logs and reported apart. Not reworded and not switched off: the gate is his rule (*nothing flagged is released*). Both wait for him: `docs/legal/decisions-2026-12-06.md`.
- **Step 1, GitHub:** ✅ run `47755293335` on `82083a0d` (the last code before tonight): **13 of 13 green** (clippy + test macOS 17.9 min, Linux 19.0, Windows 25.5). From `5f01b9b1` on, every run's three *clippy + test* jobs fail on the one legal-gate test above and nothing else (macOS and Linux read: 178 test binaries passed, then `xtask`'s one red; the doc-tests after it don't run while the flag is open). Two slips of mine never reached a gate (rustfmt and clippy on tonight's code: their runs were replaced by the fixing push). Run `47761041966` on `5f430900` (all three levers): 10 of 13 green; Linux (15.1 min) and macOS (18.1) red only on the legal-gate test, tonight's new tests passing; **Windows red on a real flake** (`phase_17_5q_small_files`: the one-at-a-time step, timed once and last, right after 3,600 new files, took 7.3× the system's copy on the runner, 1.6× here): fixed by timing it in the rotation like the others, best of four (`b34db2b4`). ✅ **Run `47764452109` on `b34db2b4`: 10 of 13 green, the flake gone** (Windows passes `a_folder_of_small_files_copies_as_fast_as_the_system_can`); the three *clippy + test* jobs red only on the legal-gate test (Linux 19.2 min, macOS 19.5, Windows 22.6). That is the most GitHub can show until he decides on the flag. Run `47777320560` on `ed24e328`: the same, 10 of 13 (each red job: 176 test binaries passed, then only the legal-gate test). Run `47793817022` on `b803453a`: **cargo-audit and cargo-deny went red** on two RustSec advisories published 2026-12-06 against `serde_json` 1.0.149 (RUSTSEC-2026-0649, -0650): moved to 1.0.157 in every lock, the vet exemption and the notices with it (`97a20b08`; audit, deny, vet and the notices check all pass here as CI runs them). ✅ Run `47794439542` on `9749fecd` (the fix): **10 of 13**, cargo-audit, cargo-deny and cargo-vet green; the macOS Tauri build was cancelled without a runner (no step ran) and passed re-run alone (11.5 min); the three *clippy + test* red only on the legal-gate test (176 binaries passed in each; Linux 14.6 min, macOS 20.7, Windows 25.1). Run `47802369135` on `6f941cf8`: **10 of 13**, the same three only (Linux 19.4, macOS 19.6, Windows 25.0).
- **Step 3, building 17.5ak** (`Benchmarks-11-26.md` § 12, every figure the median of three, timed outside the sandbox):
  - ✅ **Lever 1, more workers no longer slower** (`0f1269f7`): a folder's volume read from the folder's own handle, not by walking its path (2.45 ms an ask against 0.064 ms). 16 workers 9.20 s → 6.08 s on 10,000 small files.
  - ✅ **Lever 2, full speed while a job runs** (`c72a07e7`): Windows' power throttling off for the copier while any job runs (6.33 s → 5.14 s, 19 %).
  - ✅ **Lever 3, Auto's worker count from the drives** (`ba512ce2`): eight NVMe to NVMe (3 % on tiny files, 15 % on the mixed tree), four elsewhere as before, the slower side deciding.
  - Where the engine stands tonight (one noisy round): tiny files 4.28 s against Robocopy `/MT:8`'s 6.07 s, the mixed tree 0.55 s against 1.02 s.
  - ✅ **The release build** (02:49–03:19, from `ed24e328`: the app 24 min, the CLI 5 min; the target cleaned after, 17.1 GB of intermediates, the release files kept).
  - ✅ **The app itself on it** (03:20, `bench-app.mjs`, medians of three): tiny files **5.94 s** (2.82× Robocopy's one thread, 79 % of the bare engine), mixed **0.67 s** (4.16×, 103 %), 2 × 512 MB **0.41 s** (1.43×, 93 %). ⚠ Not a quiet PC (Robocopy three times slower than on 22 Nov), so **the site and README keep the 22 Nov figures**; the app's tiny-file time equals that quiet night's.
  - ✅ **The big-file paths** (03:23): Windows' buffered `CopyFileExW`, today's default, beats every other path on 2 × 512 MB (0.31 s) and on 4 GiB (2.11 s; parallel chunks 4.11, IoRing 3.39, overlapped 3.88, unbuffered from 256 MB 2.96, Robocopy 3.05). Nothing changed: the four stay opt-in.
  - ✅ **The whole app leg** (03:25, `app-leg-full-20261207-0325.log`): **114 of 115** in 662.5 s (last full 584.7 s); `@bench.many-files` 2,012 files/s (floor 400). The one red, `@look.caption`, is most likely the screen's (a Windows Security prompt from Wavelyne's own test run held the foreground, so the window was drawn inactive; it failed the same way run alone at 03:39): run it again alone once he answers that prompt.
  - ⚠ **Found in the leg's harness, fixed** (`e2e/app/48-explorer.spec.ts`): the Explorer test judged "the owner has entries" by the paste command alone; his paste command was missing but his right-drag entries were not, so the leg took them away. Restored tonight from a copy saved before the leg (identical, checked). Fixed in `81f049be`: the leg itself now saves every key of his it can write (the Explorer keys, `HKCU\Software\Freally\FileManager`, the Run value) and puts back only what changed, and stops the copy-handler loaders its tests started (one had outlived the leg and blocked the next start). Proved alone at 03:47 (`app-leg-only-20261207-0347.log`): passed, one loader stopped, every key byte-identical to before.
  - ⚠ **For him:** his registry holds Explorer's copy handler set to Freally (`HKCU\Software\Freally\FileManager`: `CopyHandler` = `freally`, `AppPath` = this repository's `target\x86_64-pc-windows-msvc\release\freally-file-manager.exe`), and `HKCU\…\Run` starts that build's loader at login (`FreallyCopyHandler`, `--copy-handler`), which puts Freally's paste into Explorer. Whether that was his own choice before tonight or the app legs' (6 Dec and tonight) can't be told: nothing saved it before tonight's first leg. Left exactly as found; the leg now keeps it as found. His to keep, or to set back to Windows in Settings ▸ Shell.
  - ✅ **The redraw's cost, the figure record 1 owed** (05:19–05:26): the release app built twice (today's 100 ms; a fixed 250 ms built only to measure, never committed), four interleaved rounds: 10,000 small files **4.976 s against 4.981 s**, the mixed tree 0.707 s against 0.750 s. Today's redraw costs a fast copy nothing, so the held lever has nothing to win: recommended, keep 100 ms and drop it (record 1, the register, 17.5ak-H1). Then the release app rebuilt from HEAD (13.8 min; its bundle checked: `ACTIVITY_FLUSH_MS` 100) and the target cleaned (4.6 GB).
  - ✅ **17.5ak done** (its Done note in the roadmap): what was built, measured, not taken and not tried, each with its figure or reason. Its two items for him are tasks of their own: **17.5ak-H1** (held) and **17.5ak-H2** (flagged).
  - ✅ **The night's code reviewed, in slices, by this session** (`/simplify`, `/code-review`, `/security-review` each slice, 05:45–05:58): (1) the volume asked by handle and the full-speed guard: no finding but one reuse (`tree_bench` held its own copy of the throttling call: now the shared guard, `96318ce8`); (2) the worker count: **a finding, fixed** (`0cc56ed7`): every job asked its drives on the async runtime, a single file too, so a share that doesn't answer could hold a runtime thread for its whole timeout; now only a folder on Auto asks, on a blocking thread (test watched failing, then green; the app crate's 511 library tests pass, clippy clean); (3) the small-files test's rotation: none; (4) the leg's registry harness: none (no injection; only the user's own hive and processes).
  - ⚠ **Not ticked, his to place:** 17.5l (the WebKit leg) and 17.5m (the RC mark) say they belong at the `v1.0.0-rc` rung, but `docs/ladder.json` has `v1.0.0` and `v1.1.0` done and no RC or planned rung; which rung carries them is his choice, so neither was started. ✅ Placed 2026-12-07: next in Phase 17.5 (*THE DAY*).
  - Wavelyne's session is now `freally-wavelyne-5c` (it was `freally-wavelyne-db` when this block was written).
  - ✗ **Two per-file looks not taken, for safety** (§ 12, 00:15): skipping the clash check in a folder the job made itself (a case-folding or short-name clash would go unnoticed) and taking the after-look from the source's open handle (a move during an atomic save could delete the new version it never copied). Both stay as they are.
- The bug-fix log harvested after each fix: 393 fixes (tonight's seven: the volume walk, rustfmt, clippy, the Windows speed-floor flake, the app leg's registry, the `serde_json` advisories, the drives asked on the runtime).
- Explorer's spinning core is **not ours**: Internet Download Manager's `IDMNetMon64.DLL` thread (§ 12).

**The night, in order:**
1. **GitHub first:** `gh run list --limit 3`; any red on `2bc9411a` or later is fixed first (a test watched failing first where it can be built here), until 13 of 13 green on Linux, macOS and Windows.
2. **17.5ak ULTRA-OPTIMIZE, the legal check of its whole task list first** (global rule: *Before a new task list is started, every item on it is checked first*): two background agents **at the same time**, one listing what 17.5ak (and the phase after it) would build from the docs and code, one searching the patents in force against that list (Google Patents, every near hit's claims read), with copyright and trademarks. What the plan's own documents already show to be clean passes with that said. Every finding is recorded in `docs/legal-review.md` with **several workarounds, free ones first, each with its cost and a measured figure for how close it comes**, and its decision record in `docs/legal/`.
3. **Then build what the check finds clean**, task by task: each with its test watched failing first, its app-leg spec where it is a feature, the docs, and the bug-fix log; committed and pushed so GitHub's runners check it. **Anything a finding touches is held for his choice** (nothing near a live patent is built before he decides). If 17.5ak is done before morning, the phase after it the same way; 17.5l and 17.5m belong to the `v1.0.0-rc` rung (the WebKit leg and the RC mark), so check the ladder before starting either.
4. **Heavy local work** (release builds, benchmarks, the app leg): this repo is 272,509 lines (under 500,000), so at least 100 GB free on C:, at least 12 GB of RAM free before starting, and **only one heavy build at a time**: Wavelyne's session runs builds all night, so **message freally-wavelyne-db before and after each heavy job** and take turns. Benchmarks run through PowerShell, not the Bash sandbox. The screen may be used while he is away (the app leg). Kill only this session's own processes. Do **not** message the non-coding session (`miken-bc`).
5. **After every finished task:** this block's state updated (his word: *"keep the handoff updated after every task is completely finished and ensure that nothing in the handoff is stale"*), committed and pushed.
6. **By the time he is back:** a full report: what was built and pushed, GitHub's results gate by gate, and every finding waiting for his choice, with its workarounds and recommendation.

## ▶▶▶ NEXT SESSION, FIRST — 2026-12-06 (from this app's session): File Manager is PUBLIC; GitHub's three free runners made green, then the owner's Support request

✅ **Public since 2026-12-06, at the owner's word** (*"i want this to go public as soon as possible"*): the scrub pushed (51 refs, GitHub matching the rewritten copy), this PC's clone rewritten the same way (822 shared commits identical), the pre-public audit run twice, its findings fixed (`7efb1d0d`: `release.yml` keeps nothing, the Polar plan retired, a `NOTICE`), no artifacts and no releases on the repository. ⚠ **37 pull-request refs** (#1–#27) still point at the old history (his personal AOL address in 825 commits, his personal Gmail in 6 files): a push can't reach them; **he sends GitHub Support the request drafted in `freally-private-docs/Havoc Software/audits/file-manager-public-2026-12-06.md`**. Reports now file in this repository's own issues (`bugreport.rs`, Freally Bugs' `publish.py`).

✅ **GitHub's free runners: 13 of 13 green on Linux, macOS and Windows** (run `47685961638` on `969a08a9`, 2026-12-06; the first runs since going public). Three fixes got there: cargo-vet's exemptions brought up to date (`62d57ee6`); the deep-tree test fitted to macOS's 1,024-byte paths (400 levels on 64 KiB, as strict as 1,000 on 128 KiB); the right-drag test working in the long folder name, since GitHub's Windows runner names its temp folder `RUNNER~1` (`969a08a9`). Times: clippy + test Linux 18.6 min, macOS 19.6, Windows 21.9; the Tauri builds 2.7 / 3.5 / 3.7. The site is published (pages `6b0bd87`). This PC's old copies of the history are removed at his word, to the Recycle Bin, the record in `docs/legal-review.md`.

**Done for the owner, 2026-12-06 evening:** GitHub Support ticket **#5109049** sent at his word (the 37 old pull-request refs, the old history's root `d2bd222e53cc`; open, low priority); the 5 draft releases were already gone from GitHub (2026-12-05) and their downloaded installers, the v1.1.0 installers and the older release copies are in his Recycle Bin, with `scrubbed.git` (record in `docs/legal-review.md`). **Left for him:** watch for GitHub Support's reply on #5109049; empty the Recycle Bin. The last old copy (`target/release/freally-file-manager.exe`) went too, after File Manager was closed by its PID at his word. **Next for a session:** every push keeps GitHub's three runners green; the roadmap's next phase.

**This session's task list (2026-12-05 to 2026-12-06), saved at the owner's word** (*"ensure you have this task list saved"*). Where it stopped: every task below done; the last thing in flight was GitHub's run on `55b41e15` (docs only, the same code as the green `969a08a9`): a next session checks it with `gh run list --limit 3` and fixes any red.
- ✅ Handoff 1: the freally-bugs pin moved to the rewritten commit.
- ✅ Handoff 2: the hosted Windows red fixed (the small-files speed floor).
- ✅ Handoff 3: the full app test on a fresh release build.
- ✅ Handoff 4: `.claude/` files credited, `THIRD-PARTY-NOTICES.md` written.
- ✅ Handoff 5: TASK-DOCS1, the lost docs rebuilt.
- ✅ Handoff 6: the go-public steps (scrub, pre-public audit), done with the owner.
- ✅ Next phase 17.5aj THE COPY CHAIN.
- ✅ Closeout 1: the reviews in slices (simplify, code-review, security-review).
- ✅ Closeout 2: `ci:local` in full, gate by gate (24 of 25, cargo-vet's warning since fixed).
- ✅ Closeout 3 and 3b: the release build and the whole app leg, its reds re-run and fixed.
- ✅ Closeout 4 and 4b: the hosted runs read; the local Linux runner green as GitHub's fallback (6 of 6).
- ✅ Closeout 5: the docs and the site updated, the bug-fix log harvested.
- ✅ Closeout 6: the handoff written, the docs committed and pushed.
- ✅ Legal: the full patent, trademark and copyright check, the owner's choices recorded (`docs/legal/decisions-2026-12-05.md`).
- ✅ Go public: the pre-public checks on the rewritten history; the scrub pushed and this PC's clone rewritten; the repository made public (2026-12-06).
- ✅ Go public: GitHub's free runners 13 of 13 green on Linux, macOS and Windows (run `47685961638`).
- ✅ Go public: the site published (pages `6b0bd87`); reports file in this repository's own issues.
- ✅ The owner's word on the old local copies: removed to the Recycle Bin, the record kept (`docs/legal-review.md`).
- ✅ The handoffs (this block, the fleet's and the private copies) written and pushed.
- ✅ GitHub's run on `55b41e15` went red on macOS only: the old ticker test (`freally-plugin` `host.rs`) slept a fixed 40 ms and saw 4 ticks on a busy runner. Fixed in `c0a85636` (it waits up to 2 s for the ticks); **run `47707046006` on `dd4ff6b3`: 13 of 13 green** (clippy + test Linux 16.6 min, macOS 15.7, Windows 21.9; Tauri builds 2.4 / 3.6 / 4.6). The bug-fix log harvested (384 fixes). **Nothing open for a session** but keeping every push green; the owner's three items above are his. ✅ 2026-12-06 night: the review's last open finding fixed (WebDAV/HTTP with no password on loopback answer only this computer's name). **Next: 17.5ak ULTRA-OPTIMIZE**, after the plan's legal check and the owner's choices.


**Where it stands.** The legal check below is **done** (his four choices built and pushed, `0f6feba`; every record in `docs/legal/decisions-2026-12-05.md`, theirs then ours, items 1–10; `docs/legal-review.md` has no open flag, the gate passes). 17.5aj THE COPY CHAIN is built and reviewed (six slices, eight findings fixed, each test watched failing first: `f845ed7`, `14f441f`, `39a3fec`, `5d99c5e`, `94ec011`, `3e2f7a2`). The site, the changelogs (18 languages), the README and the security docs say what the app now does; `docs/bug-fixes.md` holds 374 fixes (`c009913`).

**Left, in order:**
1. ✅ **`ci:local`, full** (2026-12-05 22:30, the owner's word, the only heavy build): 23 of 25 green, then `site: tests` fixed (`56499a4`, the old name inside "a copy that ends cleanly") and re-run alone, green: **24 of 25, every required gate green**; cargo-vet red as before (warn only). The Rust tests took 19.4 min (the whole workspace).
2. **The release build and the whole app leg** (C: under 200 GB after the first ci:local: the owner chose *"Prune the target cache"*, 40.0 GB of intermediates, every built app kept; his File Manager closed by its PID for each leg, at his word, and started again after). Three legs that night:
   - **00:00:** 110 passed, 4 failed. Fixed in the harness (`9beeec1`, `f384cd8`): the main-window pickers skip `chain.html`; the chain's cap 64 KiB/s; the guard names a test that leaves Explorer's copier changed; the restart pass sets "ask" before its cold paste; a partial run's `--grep` reaches Playwright unquoted (the shell quotes reached it as part of the pattern). In the app (`f384cd8`): a waiting panel said its translation key, `{chain-waiting}`, for good; a panel that looked for its copy too early never ended.
   - **04:20 (after ci:local again, 24 of 25, every required gate green, and a new release build):** 113 passed, 1 failed; **every feature has its spec and a passed test** (the coverage check green for the first time that night); bench 1,663 files/s.
   - **04:37:** 113 passed, 1 failed (the chain's troubled copy), and `@look.intro-once` red once (its Settings button never visible; it passed at 04:20). Fixed in the app (`4a9dfe7`): a copy that asks before its panel listens is shown by the main window, and its panel marks it from the answer.
   - ✅ **05:55, the re-run on a new release build:** `@window.copy-chain` (both tests) and `@look.intro` (both) green. With the leg of 04:37, every feature has passed on the release build. **17.5aj is done** (its Done block below).
3. ✅ (done 2026-12-06: 13 of 13 green on GitHub's three runners) **GitHub's runs:** `47600714212` (`0f6feba`): Linux clippy + test green in 28.1 min; Windows red in 45.6 min on one test, `a_drop_on_a_folder_goes_to_freally_or_to_windows_as_the_copy_handler_says` (the runner's 8.3 temp name, `RUNNER~1` against `runneradmin`: the test's, never the app's), fixed in `30bcdc9`. The small-files speed test passed on that runner (`2a02a59` proved). The newest push's run is queued: read it, gate by gate; if Windows goes red again on another temp-name comparison, fix it the same way. ⚠ **Since about 03:41 (2026-12-06 UTC) every hosted job is refused at once:** *"The job was not started because recent account payments have failed or your spending limit needs to be increased"*. The repository is private, so its runs draw on the account's monthly allowance, which is used up; the budget stays $0 (the owner's rule: nothing is ever paid), so they stop until it renews or the repository goes public. The last full hosted result is `47600714212` (Linux green; Windows red only on the test fixed in `30bcdc9`, unproved there). The fallback is the local Linux runner (`docker/linux-parity`, 7.25 GB cap). ✅ **Run 2026-12-06 08:15:** 4 of 6, every red the container's (the helper's copy refused on the Windows mount, inode flags on the Windows mount, no disk behind a container's `/`); fixed (`7b8d407`), and again at 08:46: **6 of 6 gates green** (test 483 s). The image is built (`freally-linux-parity:latest`), its target volume warm. Read GitHub's runs again once the allowance renews or the repository goes public.
4. ✅ (done 2026-12-06: pushed, public) **Go public, step 3 (the address scrub):** `scrub.py prepare` waits for **his answer**: do the old intro's files (`--path apps/freally-ui/src/intro-kit/scene-file-manager --invert-paths`) and the real producer's name in four commit messages go into the **same** rewrite ("on his yes", below)? `prepare` won't overwrite a copy it made, so it runs once, after his answer, and after this closeout's last push. Push and `local` only with him. ✅ His answer came (*"yes scrub the old intro's files and producer's names"*), so `prepare` is run right after this push (2026-12-06), as written under *BEFORE GOING PUBLIC* below; its report is `_rewrite-backups\2026-12-05\address-scrub\freally-file-manager.scrub.json`, and the fleet handoff says what it found. **Push and `local` wait for him**; anything pushed to this repository before then means `prepare` again (its copies then need his word to be set aside).
5. ✅ (fixed 2026-12-06: `addressed_to_this_computer` in `freally-server`'s `http.rs`, its test watched failing first) **Found by the review, older than tonight:** the WebDAV and plain-HTTP servers, run with no password, have the same DNS-rebinding exposure the S3 server had (a page's own name resolving to 127.0.0.1). The HTTP server serves browsers, so only a `Host` check fits there, not the `Origin` refusal S3 got. A task, with its test watched failing first.
6. **Then the next phase: 17.5ak ULTRA-OPTIMIZE.**

## ✅ DONE 2026-12-05 night — the whole codebase and every branch, checked for patents, copyright and trademarks (the owner's word)

**Done the same night:** both agents ran at once; every finding went to him with its workarounds; his choices are built (`0f6feba`) and recorded (`docs/legal/decisions-2026-12-05.md`). What follows is the task as it was set.


The owner, 2026-12-05 (in Freally Wavelyne's chat): *"i also need to do it for "Takelight and Capture" in their handoff as the first task and for any future tasks to ensure that i am not copying anyone's exact work"*, *"or getting copyright claims/patent claims against me"*. The same night, through Freally OS's session: run a full patent, trademark and copyright check across the **entire codebase and its repository (every branch, public or private)**, and its website pages, under his global rule *Nothing of anyone else's*. Do it **before any other task**, *NOTHING MOVES WHILE IDLE* included.

1. **Patents: every feature and every technique,** not a sample.
   - List the app's features from its code, then search each one on Google Patents: granted and pending applications, US, EP and the other offices.
   - Read every near hit's independent claims, word for word, and by equivalent.
   - A live patent whose claim reads is never a question for him: change the feature until no claim reads, or take it out. Each change gets a test watched failing on the old code first, and he is told.
   - A reading that turns on how far a claim reaches (a construction question) goes to him in chat, with your recommendation.
   - Expired or lapsed patents are free: record the expiry.
2. **Copyright: every file that is not his own,** in every branch's history as well as the tip.
   - That means code, fonts, images, icons, audio, presets, data sets, word lists, test vectors and fixtures, documentation text, and any score or edition.
   - Each must carry a licence that allows the project's licence, and be credited in `THIRD-PARTY-NOTICES.md`; or it comes out.
   - Nothing copied from another product: code, text, art, names or sounds.
3. **Trademarks:** another's name only as a plain, factual mention ("loads VST3 plugins", "ASIO driver"). That rules out product, device, preset or style names built on a brand: no *"… -style"*, no model numbers used as names. Each of his own product names is checked on the USPTO's free search.
4. **The register:** every item goes into `docs/legal-review.md` as **cleared / changed / flagged**, with the patent numbers and their status (active to YYYY-MM-DD, expired, lapsed, pending), the licence of every outside file, and the date. Then tell him what was found, in plain words.

**⛔ The plan is checked too, before anything is built** (the owner, the same night: *"it needs to check the roadmap and the build-prompts-guide, and ensure that all 6 of those repos have them"*, for the six products on freallyproducts.com, *"including the OS"*). This project's roadmap and build-prompts-guide are part of this first task. Every task and prompt in them not yet done is checked the same way: what it will build, against patents, copyright and trademarks. An item that would read on a live patent, copy someone's work, or use a brand as a name is changed in the plan before any of it is built, and the register says so. ⚠ If this project's roadmap or its build-prompts-guide is missing or only a backup, tell the owner first: the check needs both.

**How (what worked in Freally Wavelyne and Freally OS that night):**
- Search in his Chrome on patents.google.com. A same-origin `fetch('/xhr/query?url=…&exp=')` returns the results as JSON.
- Each patent's own page, `https://patents.google.com/patent/<NUMBER>/en`, is plain HTML. It holds the status line and the claims (`div.claim`; the independent ones carry no `claim-ref`).
- Freally Wavelyne's `docs/legal-review.md` *Patents* row is a worked example. Four reads were changed there that night: Landr US 9,304,988, Ubisoft US 9,132,348, Sunhouse US 10,283,101 and Apple US 8,759,658.
- ⚠ **Sunhouse's US 10,283,101 B2** (in force to 2035-09-25) claims an audio event classified by comparing its features with stored ones. The owner read it strictly: no drum piece, chord or key is named from audio. Check every classifier against it.
- ⚠ **Microsoft's US 9,171,386** (to 2034) matters if the app renders sub-pixel text on the GPU itself; a browser engine's own text rendering is the engine's.

**⛔ Before any new task list is started, every item on it is checked first** (the owner, the same night: *"i want to do the checks before it starts the entire task list when you first create a task-list of new items because code is done by roadmap tasks, which are built by my build-prompts-guide tasks"*). When a session first makes a task list of new items (from the roadmap, whose tasks come from the build-prompts-guide), it checks every item before beginning any:
- what the item will add copies no one's exact work (code, text, art, sounds, data, names);
- its technique practises no live patent: searched and read, the result in the register;
- another's trademark appears only as a factual mention.

An item a live patent reads on is redesigned in the plan, or dropped, before code. Each task's *Verify* still names its check (the global rule *Nothing of anyone else's › Checked before every task list*).

## ⛔⛔ THE LEGAL REVIEW — nothing of anyone else's: his rules and his choices (the owner, 2026-12-05 night)

**His words, the rules every task list now follows** (global CLAUDE.md, *Nothing of anyone else's*):
1. *"ensure you check all patents/copyrights/trademarks before you even start the first task on the task list"*; *"that goes for fleet wide global and repo wide every project"*.
2. *"no, before you start the entire task list whatsoever, you do a check on the entire task list/build-prompts guide/roadmap etc., then start doing the task list"*; *"and if it's a feature update, even if it's in memory from the session before, then that needs checked"*.
3. *"start checking the patents/etc. before you start any coding/tasks on the task list altogether"*.
4. Asked whether a patent its owner licenses royalty-free to every implementer counts: *"Allowed if free to all"*. Royalty-free, irrevocable and open to every implementer is allowed, each in the register with its licence; anything needing a paid or negotiated licence stays out.
5. *"it can use a background agent to check the docs/code/repo, and then another background agent to check the patents that are in place, then once i okay everything and make my choices, then that goes in the roadmap as my choice and the build-prompts guides if they need to change whatsoever and in the changelog, to ensure nothing is ever infringed upon"*; *"that includes all repos"*; *"and that should be a global rule"*.

**So, before any task of a task list is worked on:** an agent lists what is built and what the task list, this roadmap and the build-prompts guide will build; another checks the patents in force against that list (each near hit's own page read for its status and claims); the findings go to him with recommendations, and nothing is built until he okays them and chooses; each choice is written here (dated, his words), in the build-prompts guide where it changes the plan, and in the changelog; every verdict is in `docs/legal-review.md`. What the plan's own documents already show to be clean passes without a new search.

**Added the same night (relayed by Freally OS, now in the global CLAUDE.md):** the two agents (the code and plan, and the patents) **run at the same time**, never one after the other, and every patent question goes to him together once both are back; and **a new project is checked before it exists**: its idea and plan get the same check, his decisions recorded, before its repository is made (his words: *"this should be the standing rule for the entire codebase check for the first check for before a project even starts, and even before the repo is made, to ensure that you have the very first decisions before you even create the project because that could be the whole reason why you cannot even start a project"*).

**And the record of every workaround** (his words: *"i need recorded reasons for my workarounds, what my code will do, does do and how it is different and not the same as any copyright, trademark, or patent in for next to every coding task, along with the original patent/copyright/trademarked "name/code/company/dates starting and ending for the claim" and my workaround after it on a separate paragraph/line telling my current app name, brand name, etc. the same and what i used, the code behind it"*; *"after my decisions have been made"*): each item, theirs first (name, number, owner, dates from priority to the claim's end, status, the claim that came near), then ours on its own lines (the app and brand, what the code will do and does, what it uses, the code behind it, how it differs, his decision): `docs/legal/decisions-2026-12-05.md`.

**Its reach** (relayed by Freally OS, now point 5 of the record rule in the global CLAUDE.md; his words: *"especially the apps on the freallyproducts.com website and the website itself"*; *"and any public repos of mine that are agpl-3.0 licensed"*; *"and dual-licensed"*): every repository and every future project, above all the apps on freallyproducts.com (this one among them), the website's own repository, and every public repository of his under the AGPL-3.0 or dual-licensed. In this repository the record sits next to its task: the roadmap task, the commit that does it, its entry in `docs/bug-fixes.md` where it is a fix, and `docs/legal/` (today `decisions-2026-12-05.md`), each with the app's name, the date, the other side's start and end dates, and how ours differs.

**⛔ THE LEGAL CHECK BEFORE DOWNLOADS** (relayed by Freally OS, now in the global CLAUDE.md, *Before any download is ever posted, the whole check runs again*; his words: *"before the downloads are ever posted by myself, we do another check against the patents again to see if any have expired or have changed, and if i need to i change my code and fix it, then post the first version that can be downloaded"*; *"make sure that is in the roadmap before posting any installers for each repo to do so around v1.0.0 and v2.0.0 in case i want to post the downloads later and after the downloads have gotten past the posted downloads stage"*). Each run: the two agents at the same time over the whole codebase; every patent in the register re-read (expired, newly granted, changed, lapsed); any code a live claim now reads on changed first, its test watched failing; his okay; `node scripts/check-legal-flags.mjs` green; the result recorded in `docs/legal/` like every check. Then he posts. Freally OS's TASK-169A and TASK-606A are the reference.
- [ ] **Before the first download of File Manager is ever posted.** `v1.0.0` and `v1.1.0` are tagged, but no installer has been posted anywhere (*No installer on GitHub, ever*), so this runs before whichever version he first offers.
- [ ] **Again at `v2.0.0`**, before its installers.
- [ ] **A step of every release after downloads have begun**, before its files are posted.

**⛔ Every workaround 100% free and battle-tested** (relayed by Freally OS, now in the global CLAUDE.md; his words: *"the workarounds have to be completely 100% free to me and my end users and have to be proven workarounds, every new feature/workaround for patents/copyrights has to be battle tested fully"*): a workaround is offered only when it costs nothing, for him or any user, and is **proven**: a method others already use in the open for the same job (named in the record), and **tested end to end in the app** before it is offered (its spec on the release build, against the real service where one is involved). Where it leans on a third party's terms, the record says those terms can change, and a fallback that depends on no one stays.
- [ ] **Tonight's workarounds proven and tested** (each record's *Proven and tested* line, `docs/legal/decisions-2026-12-05.md`): the journal's design-around by `@relaunch.resume` on the release build; the S3 server by `phase_48_server` and a real client (the AWS command line with `--no-sign-request`, rclone) against the release build's server, a Live-To-Do row until the app leg drives one; direct-only pairing by a real phone against the public PeerJS broker, a *needs you* Live-To-Do row.

**⛔ As good as theirs, or close, and measured** (relayed by Freally OS, now in the global CLAUDE.md; his words: *"what i want is to find workarounds the keep the same efficiency/quality as current modern/patent/copyright claims with my workarounds"*, *"or close to"*): every workaround is weighed against the patented or modern way it replaces, on that job's own measures (speed, memory, energy, latency, quality); the recommended one is the closest to equal; each one offered says how close it comes **as a measured figure**, never "about the same"; where none comes close, he is told the gap in numbers before he chooses. Once built, its head-to-head benchmark against what it replaced is part of its proof.
- [ ] **Tonight's workarounds measured, head to head** (each record in `docs/legal/decisions-2026-12-05.md` gains a *How close, measured* line):
  - **the resume design-around** against the journal it replaces: a large copy onto the app's own drive killed at 50 % and at 90 %, then finished by its re-run from History, against the same copy to another drive resumed by the journal: the time to finish, and the bytes copied again (the re-run redoes the file that was cut, whole);
  - **the S3 server** against its signed version: throughput and requests per second on loopback, `xtask bench` style; and the gap in reach, said plainly (this computer's programs only);
  - **direct-only pairing** against pairing with a relay: the connect time and the round trip on the same network and across two networks, and how many of the networks tried could not meet directly;
  - **the held backends:** the gap in numbers (4 of 11 cloud kinds unavailable), and what the person can use instead (Azure Blob, WebDAV, SFTP);
  - **three-tree sync off by default:** none in speed; the gap is a setting to switch on.

**⛔ No terms that can change for him: nothing signed with a platform** (relayed by Freally OS, now in the global CLAUDE.md; his words: *"i want to ensure of the terms and ensure that it is 100% free and that Microsoft cannot change/update or their terms that i sign to and it has to also be not only 100% free to me forever, but the same with my end users"*; *"nothing signed if i don't absolutely have to"*): no app registration is signed by him. Where a provider requires one, the app offers the person's own free registration (**bring your own app ID**, guided step by step) and the provider's website, says so **up front** before anyone tries, and explains why; each route is in `docs/FreallyFileManagerPaidOptions.md` as *free today, but its terms can change*.
- [x] **Checked 2026-12-05 night:** File Manager ships no app ID of his. OneDrive, Google Drive and Dropbox already take the person's own Client ID (Settings ▸ Remotes, `RemotesTab.svelte` `showsClientId`; `freally-cloud` `oauth.rs`, `oauth_pkce.rs`), and nothing is registered in his name.
- ✅ **His decision, 2026-12-05 night** (on this roadmap's plan): *"ensure that it is a global rule and repo-wide rule for all apps and the website for freallyproducts.com only"*; *"and a future rule for anything later on"*. Free registration as planned here (no app ID of his; the person's own, guided, explained up front; the provider's website as the way that needs none; each route in the paid-options file as *free today, but its terms can change*) is the rule for every app on freallyproducts.com, the website itself, and every future project, with this app as the reference (global CLAUDE.md, *No terms that can change for him*, its reach).
- [ ] **The Remotes tab says so up front and guides it:** for OneDrive, Google Drive and Dropbox, before the Client ID field, why the app asks for the person's own (no registration is signed by Freally, because a platform's terms can change), a step-by-step guide to each provider's free registration (its redirect address and the scopes to choose), and the provider's own website as the way that needs none. 18 languages; its app-leg spec; WebKit `settings.remotes-manage`.

**Several workarounds, his choice among them** (relayed by Freally OS, now in the global CLAUDE.md; his words: *"you need to also ensure that there are workarounds and offer your recommendation, plus multiple work arounds if they want to choose one of them, in case they only have one good one that is free/cheap (including mysself, but right now i don't have the money, but i might later in life)"*): every finding comes to him with the recommended workaround first, then the others, each saying what it changes and what it costs (free; a one-time or yearly fee; a licence to negotiate). Free ones first; a paid one is still listed, marked *for later, if money allows*. Where only one is good, it says so and why.

**His choices, 2026-12-05 night** (the whole-codebase check: `docs/legal-review.md` › *The whole-codebase check*; the searches in `docs/legal/`; **the record of every decision, why, and what changed: `docs/legal/decisions-2026-12-05.md`**):

- [x] **The crash and reboot resume journal: *"Design around now"*.** Apple's application US 2022/0365906 ("Resumable copy operation", allowed 2026-07-17, to about 2041) resumes a copy from progress records stored on the destination's own storage device. A copy whose destination is on the journal's own drive keeps no resume journal; after a crash it shows in History as interrupted, and re-running it skips files already identical and redoes the partial ones. Copies to other drives keep mid-file resume. Re-read the allowed claims when it issues. *Verify:* a unit test (no journal row for a same-drive destination, one for another drive), the app leg's restart pass.
- [x] **Three-tree sync: *"Keep it off by default"*.** Nothing built reads on the sync-engine family (US 10,949,445 and its kin, to about 2038); `tri_tree` stays off, and Phase 52's plan (below) now follows the design that stays outside it.
- [x] **S3: *"S3 server open on this PC only; hold S3 backends"*.** Amazon's US 11,356,457 (to 2032; with US 10,721,238 and US 11,146,541) claims the S3 signature method (SigV4); it read on the S3 server's password check and on the S3, R2 and B2 backends' request signing. The S3 server serves only programs on this computer, without a password, and its signature code comes out; the S3, Cloudflare R2 and Backblaze B2 backends stay listed but held, never signing anything; `deny.toml` bans the signing crates so they can't come back. *Verify:* the server's tests (S3 refused with a password or off loopback), the cloud crate's (the three kinds not enabled), the app leg's remotes and server specs, the site and docs in 18 languages.
- [x] **Google Cloud Storage: *"Hold GCS too"*** (his choice, 2026-12-05 about 20:40 Central, found while making the S3 change). OpenDAL's `services-gcs` always links the same patented SigV4 signer (`reqsign-aws-v4`, through `reqsign-google`) for one credential type (a Google workload identity from an AWS account). Ordinary keys never run it, but the code would ship inside the app, and US 11,356,457's claim 7 covers stored instructions that sign. So Google Cloud Storage is held like S3, R2 and B2: listed, not available, its driver not built, no SigV4 code shipped. *Why it is recorded* (his word: *"in case i ever get a subpoena or something"*): every decision of the night, with the patent, its claims, its status and his words, is in `docs/legal/decisions-2026-12-05.md`. *Verify:* `cargo tree -i reqsign-aws-v4` finds nothing; `cargo deny` bans it; the cloud crate's test holds the kind.
- [x] **The phone companion's pairing: *"Direct only, no relay"*.** Microsoft's US 9,265,079 (to 2034) claims pairing a phone from a code and then over a channel through a remote system; PeerJS's relay (TURN) made that true on some networks. Both sides now use STUN only: the broker only introduces them, the traffic never runs through it, and a strict network that can't connect directly is told so. *Verify:* the desktop's and the phone app's peer options pinned by tests; the phone app rebuilt and published at `docs/mobile/`.
- [ ] **In the history, on his yes at the address scrub** (asked there): the old intro's files made from purchased samples, and a real producer's name in four commit messages and old files (*Before going public*, step 3).

## ▶▶▶ BEFORE GOING PUBLIC — 2026-12-05 morning (from the Havoc Software session, the owner's word)

**Stays private until the owner does these steps himself, with this session, every CI run fully green first** (his words, 2026-12-05: *"do not make sourcerer or file manager public, i want to re-run their ci runners or whatever their handoff says to do first with theirs being fully green and i know that file manager's is not yet and i will do their last steps before being fully public in my next session with them"*). In order:

1. **First: the freally-bugs pin.** On 2026-12-05 the public freally-bugs history was rewritten (the address scrub below), so its tags have new commit ids. `Cargo.lock` pins `window-picture-v1` at the old commit `8953980`, which no branch or tag holds any more: a fresh checkout (GitHub's runners) can't find it. Replace `8953980c3926266964b8d3fdae9e35cc013d50d5` with `c8a888c0eb24a6c8ef82dcc008b28c544122a978` (the same files), run `cargo fetch --locked`, and commit with a `Bug-fix:` line. Capture (`d651075`) and Teleprompt (`cdbe978`) did exactly this.
2. **The CI runs, fully green** (his condition): `ci:local`, the hosted Linux and Windows runs, and the app leg on the release build, each reported gate by gate.
3. **His personal addresses out of the history, on GitHub and on this PC** (his decision of 2026-12-05 ~07:45, his yes given; only freallyproducts@gmail.com stays). The tools are in `Havoc Software\_rewrite-backups\2026-12-05\address-scrub\tools\` (`scrub.py prepare|push|local`, used that day on the eight public repos), the rules beside them (`mailmap.txt`, `messages.txt`: never committed, they hold the addresses).
   - `prepare`: a fresh bare copy from GitHub, a verified bundle first, then git-filter-repo with the mailmap and message rules. The checks: no address left in any branch's or tag's author, committer, tagger, messages or file contents, and every commit's files unchanged.
   - `push`: force-with-lease, with the workflows that run on push paused around it.
   - `local` (his word, 2026-12-05: *"ensure that what i have locally on my machine too … matches what's going to be on github so i don't commit anything locally to github that would put anything back"*): every local branch and tag rewritten the same way, so commits shared with GitHub come out identical (checked). The old local state is bundled first, the working tree is untouched, and the local backup refs (`refs/original-*`) stay as proof. Then every other copy of this repository on the PC (other clones, worktrees, WSL copies) gets the same.
   - `disk_scan.py <folder>`: every file on disk, untracked and ignored docs included, must show 0 addresses (a doc committed later with `git add -f` would put one back).
   - **In the same rewrite, on his yes (found by the legal check, 2026-12-05 night; `docs/legal-review.md`):** the old intro's files out of every commit (`--path apps/freally-ui/src/intro-kit/scene-file-manager --invert-paths`: `intro.wav` made from purchased sample packs, `music.json` a melody from a purchased loop), and a real producer's name (*"…-type beat"*) replaced in four commit messages (`c89207c`, `67606b7`, `3cc51ef`, `5e37cc6`) and in the old revisions of `scene.js`, `Splash.svelte` and `splash_window.test.ts`.
   - ✅ **His yes, 2026-12-05 night:** *"yes scrub the old intro's files and producer's names"*. Made ready the same night, run after this closeout's last push (`prepare` takes GitHub's copy and won't overwrite one it made): `scrub.py` (in `_rewrite-backups\2026-12-05\address-scrub\tools\`, its original kept beside it as `scrub.py.before-file-manager-2026-12-05`) gained two optional settings that change nothing when unset, `SCRUB_MESSAGES` and `SCRUB_PATHS_OUT`. The rules sit beside the shared ones, never committed: `file-manager-messages.txt` (the shared message rules plus the two wordings of the name, each to *"dark trap beat"*) and `file-manager-text.txt` (the same two for file contents). The name is in four commit messages and in old revisions of `Splash.svelte`, `splash_window.test.ts` **and `docs/ROADMAP.md`** (the last was missing from the note above); *metronome* is left alone. The intro's folder (`intro.wav`, `music.json`, `scene.js`, `scene.d.ts`) only ever lived at `apps/freally-ui/src/intro-kit/scene-file-manager`; the seven interface sounds are synthesised in code (cleared) and stay. The run:
     `SCRUB_MESSAGES=<BASE>\file-manager-messages.txt SCRUB_REPLACE_TEXT=<BASE>\file-manager-text.txt SCRUB_PATHS_OUT=apps/freally-ui/src/intro-kit/scene-file-manager py scrub.py prepare freally-file-manager MikesRuthless12/freally-file-manager`; its report's `paths_changed` must be only that folder's four files and those three; `push` with `SCRUB_ALLOWED_PATHS` set to exactly them, and `local` with the same three settings, **both with him**.
   - Then `docs/bug-fixes.md` gathered again (`fixes/harvest.py`) and pushed.
4. **The pre-public checks again** over the rewritten history (`public_audit.py <clone>`); then he makes it public himself in that session.
   - ⛔ **No installer for anyone but him** (the owner, 2026-12-05: *"no installers for me for right now to download or application .exe files anywhere for anyone but me"*). Its 5 draft releases stay drafts (visible only to him) (⛔ since then: deleted from GitHub on 2026-12-05, their downloaded installers to his Recycle Bin on 2026-12-06). ⚠ `.github/workflows/release.yml` uploads the installers as an Actions artifact on a `v*.*.*` tag, and once the repository is public **anyone signed in to GitHub can download an artifact**: so no release tag is pushed and `release.yml` is not run until it keeps nothing (no artifact, no release upload, not even a draft: the fleet's rule *No installer on GitHub, ever*, global CLAUDE.md). Installers are built on his PC only, kept through every clean.
   - **Credit what's under `.claude/`** (found 2026-12-05 in Freally OS, the same files here): `.claude/CLAUDE.md` is the `CLAUDE.md` of *andrej-karpathy-skills* by forrestchang, byte for byte, under **MIT** (its README and `.claude-plugin/plugin.json` say so; it has no `LICENSE` file): it stays, credited with the MIT text, as Freally OS's `THIRD-PARTY-NOTICES.md` does (`bfcd71b`). Every skill under `.claude/skills/` (`dark-luxury-design`, `frontend-design`, `ui-ux-pro-max`) gets the same check: its source and licence found and credited, or the owner asked. ⚠ File Manager has **no `THIRD-PARTY-NOTICES.md`** at its root yet: the open-source order needs one (Freally OS's set is the reference).

## ▶▶▶ NEXT SESSION, FIRST — 2026-12-05, overnight (from the Havoc Software session)

**⛔ First, before anything else (the owner, 2026-12-05 ~07:35, who runs it from this session's window):** run **the app test**, the whole release app over CDP: `npm run test:e2e:app`. Write its log to `C:\Users\miken\.claude\ci-logs\Freally File Manager\app-leg-full-YYYYMMDD-HHMM.log` and report it test by test against the last run, `app-leg-full-20261205-0146.log`.
- **Last night: 110/113.** Its three reds are fixed:
  - `162b8fd`: the leg drove the owner's own build; it now refuses to start beside any running File Manager.
  - `8805dfd`: the forensic spec's vault passphrase.
  - `544d7f9`: the repository wizard's key after a passphrase change.
- **Every File Manager is closed** (the owner's copy handler, pid 20728, was closed on his word around 07:33), so the test can start at once. It takes the screen and the mouse while it runs; he is at the PC and asked for it.
- **Then GitHub's run on `ea99430`** (below in the fleet handoff): its Windows clippy + test has gone red one test at a time, each time GitHub's temp folder, never the app; fix the next one the same way until it is green.

Read `Havoc Software\HANDOFF.md` › *HANDOFF 2026-12-05, overnight* first. **Held private for the owner's review** (`freally-private-docs\Havoc Software\audits\file-manager-and-sourcerer-before-public-2026-12-05.md`). This app's part:

- **Done:** TASK-LEGAL1 (`docs/legal-review.md` + the flag gate); AAC out of the merge preview and banned; **Settings ▸ Accessibility** (`3106247`: its own tab over its own `[accessibility]` group); fixed: the helper's root-proof error had no words (`379ce7b`), security updates (`4c79b6d`), GNOME Files' background menu with no folder (`40b8b4a`), key actions sending the old passphrase after a change (`544d7f9`, found by the app leg), rustfmt and clippy (`728930d`, `f061b97`), the cursor kit behind (`5547544`). The hosted CI had not run green since 2026-09-28; it does again (cargo-vet is non-blocking: its backlog of unaudited versions is to audit, never to rubber-stamp).
- **The app leg:** `--own-target` builds into `target/e2e-build` beside a running release; the leg now **refuses to start its app while any other File Manager runs** (`162b8fd`: they share the one-instance lock, the paste pipe and Explorer's entries; tonight a spec drove the owner's own build through Explorer). Last full run 110/113: `@library.keys` (the app, fixed), `@settings.forensic` (the spec, fixed `8805dfd`), `@look.caption` (a Windows Firewall prompt left the window inactive: environment). Re-run it when nothing else of File Manager is open.

## ▶▶▶ NEXT SESSION, FIRST — 2026-12-04, toward midnight (from the Havoc Software session): three new fleet rules

The owner set three fleet rules tonight; each is in the global CLAUDE.md with his words. Each is a task here, in this order, after the work in hand:

1. **THE NAME IN THE TITLE BAR.** The title bar follows the theme and carries the app's name as plain text, in the app's font and the theme's colours, like any desktop app (*"keep the titlebar that changes color with the app and keep the name inside the titlebar"*, *"Plain text"*, *"like Desktop apps"*). No wordmark anywhere: the family's 3D name is retired. A test pins it (File Manager's `apps/freally-ui/tests/unit/title-bar-name.test.ts`, `b2e971e`, is the reference). **Here:** **done 2026-12-04** (`b2e971e`): the caption draws "Freally File Manager" again (the no-draw-caption flag cleared, macOS `hiddenTitle` off), `Wordmark.svelte` removed, the specs and the idle probe updated; the release app's caption not yet looked at on screen.
2. **THE FREALLY INTRO, changed.** Silent: the app's own logo, still and at one size, with freallyproducts.com's scanner bar sweeping down over it four times (about 1.5 s each, about 6 s), then straight into the app (*"less "flashy" and more commercial looking"*; *"a Desktop app global rule for all future app intro's"*, *"no music, nothing else"*). It takes no mouse; the intro comes first, then the app; *Skip the splash screen* stays in Settings; reduced motion shows the still logo. It is cut once in `Freally Bugs/intro-kit` by the Havoc Software session; this app syncs it when the kit has it. **Here:** replaces the icon-hold intro (8,020 ms, `b45c27c`).
3. **ACCESSIBILITY, REALLY GOOD.** WCAG 2.2 AA, and **Settings ▸ Accessibility** following the OS by default:
   - screen readers: every control named, changes announced, keyboard-only throughout, canvas values exposed as text;
   - colour vision: red-green, blue-yellow and monochrome-safe modes (Okabe–Ito), and no meaning by colour alone;
   - low vision: text size 100–200 % for the whole UI, a high-contrast theme, `forced-colors` respected, 4.5:1 / 3:1 contrast in both themes;
   - nothing flashing; every sound with a visible counterpart, captions for speech; 24 px targets, no timed actions, a keyboard way for every drag.

   The palettes, high contrast and text scale come from `Freally Bugs/ui-kit` (cut there first); the tests follow Freally Wavelyne's TASK-143 (`e2e/a11y.spec.ts`, `src/test/axe.ts`). **Here:** screen-reader announcements exist in places; no panel yet.

---

## ▶▶▶ NEXT SESSION, FIRST — 2026-12-01 (from the Havoc Software session)

Read **`Havoc Software\HANDOFF.md` › *HANDOFF 2026-12-01*** first: the fleet-wide part (the intros, free forever, what was published and pushed). This app's part:

- [x] **Done 2026-12-03 (`b45c27c`, intro kit `ef1fd710ddb1`): it holds 8,020 ms from the kit's `HOLD_MS`, then fades, then the app; the app leg's intro pass green.** Was: **The intro:** the icon alone, silent, at the size the scene drew it. It held for 0.9 s; make it hold for **the old intro's length (8,020 ms)**, then fade, then open the app (the owner: *"stay there … as long as the intro was before … and then go to the app"*). The hold is a per-app value in Freally Bugs' intro-kit, never edited here.
  - The music and the Blender re-render come later, with him: from this project's own sounds only.
  - The old design is in git history (the fleet handoff, § 1).
- **Free forever on this app's pages:** its own pages still say *free today* / *future versions may be sold* (18 lines over 18 languages). Change them to free forever, with the licence facts kept true, then rebuild (site kit `c614a57bcfa3` is already synced and published).

## ▶▶ THEN — 2026-12-02 night (from the Havoc Software session)

**Tonight's two critical fixes are in the code and pushed, not yet proven on the release app** (the owner, 22:51 and after: *"this was supposed to be one job, not multiple jobs"*, *"that is a HUGE bug"*, *"the time should have counted down for one continuous job"*, *"you need to ensure that it doesn't do the same thing when i … just use the app"*; and *"when i drag stuff and something exists … it didn't ask me to replace it … another major bug"*).

- [x] **Prove them on the release app**: `72-one-job.spec.ts` passed on the release build, 2026-12-02 23:54 (`@copy.one-job`, `@copy.ask-by-default`: 6 passed, 1 skipped, 8.9 s; log `ci-logs/freally-file-manager/app-leg-only-20261202-2353.log`). Still to run: the whole app leg, and the WebKit `copy.one-job` in `ci:linux`. (Before: ask the owner, the app leg takes the screen and the mouse.) Run `e2e/app/72-one-job.spec.ts` (`@copy.one-job`, `@copy.ask-by-default`), then the whole app leg; the WebKit `copy.one-job` runs in `ci:linux`. What they prove:
  - **One job** (`ccd325a`): a copy or move of several items, from any route (Explorer's copy-hook hand-off, Add files, Add folders, a drop, the Drop Stack, a re-run), is one job. That means one rail row, one history row, one bar and one countdown over every byte, and the ✓ and ⚠ counts over every file. The items are kept in `Job::items`, `JobDto.items`, the history row's `options_json` and the journal's `JobRecord.items`, so a resume or a re-run copies the items, never the folder they share.
  - **Ask by default** (`1786f8e`): a job started with no clash rule asks (it was Skip: a shortcut dragged onto one of its name stayed where it was, unasked). A crash resume names `skip` (`54f7845`).
- [x] **A job of several items' name in the rail:** *75 items from Downloads*, in all 18 locales (`103b1f2`; the one-job spec checks it on the release app).
- [x] **The whole app leg on the release build, 2026-12-03 02:28: 113 passed, 0 failed, 0 skipped, in 591.4 s; the restart pass 3/3, the intro pass 2/2; every feature's spec passed** (log `ci-logs/Freally File Manager/app-leg-full-*`). The first full run that night (00:58) found four reds, each fixed and proven:
  - `copy.verify-progress` ("86 → 94 → 99 → 34"): Gemini's O-2 (`5ee850b`) had held the walk back to the copy's pace, so a job's total grew all through it; the walk runs ahead again (`079e118`, test of 3,000 files), and a verifying job's figures never dip (`058baf0`).
  - `look.intro`: the intro held 0.9 s, gone before the pass could see it (above).
  - `sync.conflicts`: the spec's row match ("a.txt") also matched every row's loser path when the device id ended in "a"; matched by name exactly now (`01c9674`).
  - `settings.profiles`: Import names the profile from the name field since Gemini's B-69; the spec still answered a browser prompt (`01c9674`).
- [x] **Also that night:** Gemini's S-4 (critical) fixed: the elevated helper refuses a link anywhere on either path, confirms each open handle's final path, and empties a destination only once confirmed (`c158edd`); Gemini's O-24: the thumbnail cache's own month-old entries swept once a start (`2b0bd8b`, the owner's yes; the bench tool's purge stays held).
- [ ] **TASK-DH1 — THE DEFAULT DELETE HANDLER** (below).
- [ ] **TASK-DOCS1 — rebuild the lost docs** (below). First in the next File Manager session, after the app-leg proof above.
- [x] **TASK-LEGAL1 — `docs/legal-review.md` rebuilt** (done 2026-12-05, the owner's *"yes, both tonight"*: the full register, third-party code, the history, the gate `scripts/check-legal-flags.mjs` in `release.yml` and `ci:local` with its test; changed: AAC out of the merge preview, the security doc's hardening section) (the owner, 2026-12-04: *"If you can rebuild File Manager's and Teleprompts, then go ahead and do both, but not right now, just make a new task in the roadmap"*). The global rule *Always legal, always disclosed* wants the file in every project; this one's was lost with the rest of `docs/` on 2026-11-26 (TASK-DOCS1's sources serve both). Written in the form of Freally Bugs' `docs/legal-review.md`:
  - **the register:** every feature's verdict (cleared, changed or flagged), its reason and date;
  - **the history:** everything from outside the project it has ever used, each with its licence or terms and its status. That means code, SDKs and fonts (from the lock files and `THIRD-PARTY-NOTICES`), images and sounds (the intro beat among them), research sources, names of products or companies, services and accounts. Read it from the whole history (`git log --all`, the releases, its pages on the site);
  - **anything found wrong,** with what was done about it and when (the intro beat built from purchased sample packs, removed under the 2026-11-30 rule; the PeerJS broker it relies on, free and account-less);
  - **the gate:** the release and publish scripts refuse while a flag is open, and a test pins it.

  Verify: the file committed and pushed (`git add -f` if `.gitignore` names it); the gate's test watched failing first; nothing in it names a real person or a pack.

### TASK-DH1 — THE DEFAULT DELETE HANDLER: Explorer's Delete handed to Freally, secure delete by default (owner, 2026-12-02)

The owner, verbatim:
- *"I know File Manager is a default copy handler app, but what about a default "Delete" handler app as well, so you can have it handle deleting stuff, and yes, i know it would maybe need a UAC, but can we do that or not just like the default copy handler part, and would the code be half-way similar"*
- *"i want to ensure it secure deletes if you choose our app"*
- *"if you have it set to secure delete, we can also have it as a non-secure delete if there could be an option for it"*

**It can be done, and most of it is already built.** Explorer's Delete key, its menu's Delete, Shift+Delete and a drag to the Recycle Bin all run through the same shell file-operation object (`IFileOperation`) the copy handler already catches. The DLL's interceptor (`crates/freally-shellext/src/interceptor.rs`) wraps six slots of its shared method table today: `CopyItems`, `MoveItems`, `CopyItem`, `MoveItem`, `PerformOperations` and `Release`. A delete handler wraps two more (`DeleteItems`, `DeleteItem`) and reads `SetOperationFlags`, which tells a recycle (`FOFX_RECYCLEONDELETE` / `FOF_ALLOWUNDO`) from Shift+Delete.

What is reused, and what is new:

| Part | State |
|---|---|
| The DLL, its loader into every Explorer (`--copy-handler`, the Run key), its pinning, its no-panic rules | Reused as is |
| `plan()` and the hand-off (`spawn_handoff`, `--handoff <verb> --destination … -- <paths>`) | A new verb, `delete` |
| The chooser (Windows or Freally) and Settings ▸ Shell | Reused, with a second choice beside the paste engine (`delete_engine`: Windows / Freally / Ask) and its own first-run question |
| The secure-delete engine (`crates/freally-secure-delete`: `shred_file`, `shred_tree`, the methods from one zero pass to Gutmann's 35, the SSD advisory, refusing copy-on-write volumes) | Reused |
| The Recycle Bin (`trash_commands.rs`) | Reused |
| Delete and secure-delete **jobs** in the runner | **New**: `JobKind::Delete` and `JobKind::SecureDelete` still fail today (*"not wired into the Phase 5 runner yet"*). One job for the whole selection (`job_plans`, as for a copy), one history row, the count and the bar over every file, pause and cancel |
| Elevation | **New use of what exists** (`elevate.rs`, `elevate_batch.rs`, the *Retry with elevated permissions* path) |

On the Explorer side most of the code is the copy handler's; on the app's side about half is new: the jobs, the confirmation, the settings.

**What happens when Freally deletes** (the owner's choice, default first):
1. **Secure delete** (the default, his word): each file overwritten by the chosen method, then removed. It never goes to the Recycle Bin and cannot be recovered. The method is chosen in Settings ▸ Delete; suggest NIST 800-88 Clear (one pass) as the default and ask him.
2. **To the Recycle Bin**, as Windows does.
3. **Permanently**, without overwriting (as Shift+Delete).

Explorer's Shift+Delete under option 2 is a permanent delete, as Windows does it.

**Safeguards, each with its test:**
- **Confirm before every secure delete:** how many items, how big, *permanently erased, not to the Recycle Bin, cannot be recovered*. Nothing is deleted before that answer; the hand-off itself deletes nothing.
- **SSDs:** an overwrite cannot reach every flash cell (wear levelling and spare blocks). Say so (the engine's `SsdAdvisory`), and point to full-disk encryption for a whole drive.
- **Copy-on-write and network volumes:** refused or said plainly, as the engine already does.
- **UAC:** setting the handler up needs no admin (it is per user, like the copy handler). Deleting files Windows protects (Program Files, another user's files) needs elevation, exactly as Explorer asks. It is never done silently.
- **Anything unknown goes to Windows' own delete, untouched:** the Recycle Bin's own items, libraries and other virtual folders, phones (MTP), zip folders, a mixed operation, Freally not found. A request is never lost, and never deleted twice.
- **The "too big for the Recycle Bin" question** (Windows asks before deleting permanently) is asked the same way.
- **Undo:** only option 2 can be undone (the Recycle Bin). The history says so.

**Windows only:** Finder and the Linux file managers offer no such hook; the setting says so on those systems.

**Legal (*docs/legal-review.md*):** Windows' documented shell interfaces, the app's own code, the methods' public standards (DoD 5220.22-M, Gutmann, NIST SP 800-88). No third-party code is added.

**Verify:**
- The DLL's planning tests: a pure delete batch is handed off with its flags; a mixed one goes to Windows.
- The hand-off's argv.
- The runner's delete jobs: one job, the count and the bar, cancel; a secure delete's bytes overwritten before the unlink, through a test hook.
- An app-leg spec, on scratch files only: never a real folder, never E:.
- A WebKit test of the confirmation and the settings.
- The manual UAC pass added to `docs/MANUAL-UAC-TEST.md`.

### Docs lost on Thanksgiving night, found blank (2026-12-02)

The owner pointed at the Nov 26 snapshot on E: (read only, his live permission). These File Manager files were never in git, are all zeros in the snapshot (the SSD trimmed them), and appear in no Claude session record on this PC. They cannot be recovered from anything here:
- `CopyThat2026-Build-Prompts-Guide.md` (86,733 bytes) and `CopyThat2026-Build-Prompts-Guide2.md` (305,053 bytes): this app's build-prompts guides. A new guide was started on 2026-12-02 at the path this roadmap links to.
- In `docs/`: `DEVELOPER_GUIDE.md` (14,712), `FAQ.md` (11,554), `PERFORMANCE_TUNING.md` (15,369), `RELEASE_CHECKLIST.md` (9,302), `RESEARCH_PHASE_39.md` (10,670), `SECURITY_REVIEW_PREP.md` (12,675), `SIGNING_UPGRADE.md` (5,537), `dependency-audit.md` (12,808).

If the owner's Google Drive held a copy of his Desktop from before 2026-11-26, that is the last place to look. Otherwise they are written again as each is needed.

### TASK-DOCS1 — rebuild the lost docs from everything that survived (owner, 2026-12-02)

The owner, verbatim: *"ensure that the "freallyproducts.com" site has all the roadmap/changelogs/ideas that you can get to create the new docs for the apps that are missing roadmaps/build-prompts-guides, and try, with the version numbers to recreate what we have already done and just try to piece the puzzles together from code from each app what exactly the missing pieces are from old changelogs/roadmaps/build-prompts-guides that should be there and rebuild all of them … start with file manager first"*.

**What was lost** (see *Docs lost on Thanksgiving night* above):
- the two build-prompts guides (86,733 + 305,053 bytes);
- `docs/DEVELOPER_GUIDE.md`, `FAQ.md`, `PERFORMANCE_TUNING.md`, `RELEASE_CHECKLIST.md`, `RESEARCH_PHASE_39.md`, `SECURITY_REVIEW_PREP.md`, `SIGNING_UPGRADE.md` and `dependency-audit.md`.

None of them can be read back from anything. They are written again from what survived, and each says so in its first line: *Rebuilt 2026-12-xx from …; the original was lost on 2026-11-26*. Nothing is invented: a fact the sources don't hold is left out or marked *unknown*.

The owner again, the same night: *"you can even look through each app's github history"*; *"just piece every piece of every app's puzzles and recreate the documents fully"*. Each doc is rebuilt **in full**, never a summary.

**The sources, in this order:**
1. **The code:** the crates, the app, `xtask`, the workflows, the CI scripts. This is what the app actually does today.
2. **GitHub's own history** (`gh` against `MikesRuthless12/<repo>`): every release and its notes, every branch and tag on the remote (some may hold commits this PC lost: compare with `git log --all`), pull requests, issues, and Actions run logs. Read only; nothing on GitHub is changed.
3. **`git log`:** 1,258 commits, tags `v0.19.84` … `v1.1.0`. Each phase's commits and its version, `git log --grep "Phase N"`, and the dates.
4. **`docs/CHANGELOG.md`** (80 KB) and the published site's pages: `docs/changelog.html`, `features.html`, `documentation.html`, `ladder.json` (the version ladder), as live on freallyproducts.com.
5. **`docs/ROADMAP.md`** (phases 0–53 and the 17.5 steps, their checkboxes and Done notes), `Freally-File-Manager-Feature-Roadmap.md` (150 KB), `README.md` (85 KB), `QualityAssuranceChecklist.md`, `COMPETITOR-TEST.md`, `V1.1.0-HANDOFF.md`, `BUILD3-HANDOFF.md`, and `docs/ARCHITECTURE.md`, `BENCHMARKS*.md`, `SECURITY*.md`, `USER_GUIDE.md`, `MANUAL-UAC-TEST.md`.
6. **The owner's other roadmaps and guides, the model for form.** His roadmaps are uniform across apps (the owner, the same night: *"you can even look at my other roadmaps, because i have all my roadmaps from other apps, like MIDI Master and Wavelyne, etc. all uniform as how they are similar"*):
   - roadmaps: `Freally MIDI Master/docs/product-roadmap.md`, `Freally Wavelyne/docs/product-roadmap.md`, `Freally Flipcopy/docs/product-roadmap.md`. Their phases, rungs, fleet sections (THE WEBKIT LEG, THE RC MARK, THE OWNER'S GUIDED PASS…), closeout steps and task form are what a rebuilt roadmap or guide follows;
   - guides: `Freally Capture/build-prompts-guide.md`, `Freally Flipcopy/docs/build-prompts-guide.md`, `Freally Handscore/docs/build-prompts-guide.md` (the per-phase prompt, the closeout prompt, session hygiene, troubleshooting).

**What to write:**
- **`freally-file-manager-Build-Prompts-Guide.md`** (started 2026-12-02):
  - a prompt per phase (0–53) and per 17.5 step, each stating its version and whether it is done (from the roadmap's ticks and the tags);
  - the closeout prompt;
  - the future-ladder prompt;
  - session hygiene and troubleshooting.

  The done phases' prompts are written as a record (what was asked, what was built, the commit); the open ones as the prompts the next sessions use.
- **The eight docs:**

  | Doc | Rebuilt from |
  |---|---|
  | `DEVELOPER_GUIDE.md` | the workspace layout, build, test and CI commands, the gates |
  | `FAQ.md` | the user guide, the features, the support questions in the issues and handoffs |
  | `PERFORMANCE_TUNING.md` | buffer sizing, concurrency, the fast paths, `BENCHMARKS*.md` and tonight's optimizations O-1…O-29 |
  | `RELEASE_CHECKLIST.md` | `release.yml`, the gates, and the owner's rules: free, nothing paid, the legal gate, downloads on GitHub Releases only |
  | `RESEARCH_PHASE_39.md` | Phase 39's roadmap section and its commits |
  | `SECURITY_REVIEW_PREP.md` | `SECURITY.md`, `SECURITY_BACKLOG.md`, `docs/reviews/gemini-2026-12-01.md` |
  | `SIGNING_UPGRADE.md` | the owner's free-signing rule: the SignPath Foundation route on Windows, ad-hoc on macOS, never a paid certificate |
  | `dependency-audit.md` | `deny.toml`, `cargo vet`, `cargo audit`, `pnpm audit`, `THIRD-PARTY-NOTICES` (still to write: the open-source step) |

  Then `docs/documentation.html` lists them; the planning ones stay off the site.
- **Commit** them (tracked with `-f` where `.gitignore` names them) and push; tick this task naming the commit.

**The same task for every other app:** each app's handoff carries its own TASK-DOCS1, with that app's list of missing docs. Havoc Software's fleet handoff lists which apps miss what.

## ⛔⛔ GITHUB'S FREE PUBLIC RUNNERS FIRST: WINDOWS, macOS AND LINUX ON EVERY PUSH (owner, 2026-12-06; supersedes "Windows stays local" below)

Relayed by Freally OS from the global CLAUDE.md, his words: *"github does the ci runners and only if githubs free public runners cannot be run, then do my own local runners"*; confirmed *"Yes, that's it"*. And to this session the same morning: *"if we can do the linux github runner for free and use no minutes by using the making my repo go public first, then there is no need to do the linux ci local runner, just push to github and fix through there, and ensure that is fully green because that is the one that truly matters, the same with the macOS runner"*.
- **Fleet-wide, every repository past, present and future** (relayed by Freally OS, his words: *"i meant to make those all fleet wide for all present past and future runs not just one repo, so ensure every repo gets the github global rule that is on freallyproducts.com"*): every repo on freallyproducts.com (Freally OS and its site, Wavelyne, Sourcerer, File Manager, Teleprompt, Capture, Freally Home), Freally Bugs and Freally. GitHub's runners are *"the most trusted"* and are made **fully green** there.
- **A public repository runs its CI on GitHub's standard runners, Windows, macOS and Linux, on every push** (free on public repositories). Never larger runners or anything billed; the Actions budget stays $0 (his account: no payment method, every budget $0 and blocked, checked 2026-12-06).
- **The local runners (`ci:local`, `docker/linux-parity`) are kept, complete and up to date, and run only when GitHub's free runners are down or a gate can't run there.** A private repository runs locally, then moves to GitHub the day it goes public.
- **His hands-on testing stays on his PC:** the guided pass and the app leg on his real desktop.
- **The 200 GB free before a release build applies to projects of 500,000+ lines** (his words: *"i meant 200GB free for bigger projects"*). This repository: 272,509 lines of code (442,139 tracked lines in all, 2026-12-06), so the rule does not hold it back; the memory floor and the one-heavy-build queue still do.

## ⛔⛔ HOSTED CI — LINUX AND macOS ON GITHUB ON EVERY PUSH, WINDOWS ON THE OWNER'S LAPTOP, THE LOCAL RUNNERS ALWAYS KEPT (owner, 2026-12-02/03; every Freally app)

The owner, verbatim:
- *"all the closeouts should be about the same with the reviewers, cdp, local ci runners, but i will keep all my local ci runner code and always up date it"*
- *"i just want to ensure that i keep the code for Linux/Winodws local runners in case github goes down again"*
- *"since i literally only have a Windows laptop now, that i use the Linux and macOS on github if you recommend that, and i can do all the cdp testing and my own testing for Windows 11 because that is what i use"* (recommended, so taken)
- *"i can always do my cdp/playwright on Windows no matter what"*
- *"ensure these rules go to all other roadmaps as well right now that exist"*

The rule in full is in `~/.claude/CLAUDE.md` › *The local CI runner stays, always*. Where an older section of this roadmap says otherwise (the WebKit leg only in the local container; `ci:linux` at every closeout), **this section governs**.

- **On every push, hosted on GitHub:**
  - **Linux** (`ubuntu-latest`): the build, the tests, the WebKit leg;
  - **macOS** (`macos-latest`): the build and every test macOS can run.

  These are real machines (a full Ubuntu machine, real Apple hardware). Never claim a pass that did not run there.
- **Windows stays on the owner's laptop:** `ci:local`, the CDP/Playwright app leg on the release build, and his own Windows 11 testing. A hosted Windows workflow runs only by hand (`workflow_dispatch`) or on a tag (a release's installers), never on push.
- **The local Linux runner (`ci:linux`, Docker) is kept, complete and up to date, as the fallback.** A gate added to the hosted Linux run is added to it the same day. It runs when GitHub is down, and once at each RC mark to prove it still works; *THE WEBKIT LEG*'s RC runs may use either, and say which.
- **`[skip ci]`** skips every workflow, the hosted ones included. A repo keeps it until it is switched over (below); then its commits stop carrying it, and its commit hook stops demanding it.
- **Closeouts are the same in every app:**
  - the reviews in slices;
  - `ci:local` and the CDP/Playwright app leg on the laptop;
  - the hosted Linux and macOS runs, read and reported;
  - every run reported gate by gate.
- **Free:** every repo goes public under AGPL-3.0-only (GPL-3.0 until 2026-12-04), and GitHub's standard runners cost nothing on public repositories. Until then, the runs use the account's monthly allowance with the budget at $0: never charged; the runs just stop when the allowance is used up.

- [ ] **TASK-CI1 — switch this repo over** (once this app has its repo). The steps are in `Havoc Software\HANDOFF.md` › *TASK-CI1*:
  1. the Linux and macOS workflow on push, proved with one push;
  2. hosted Windows by hand or on a tag only;
  3. the local `ci:linux` kept in step;
  4. then no more `[skip ci]`.

---

# Roadmap

> **Project created:** April 17th, 2026 · 7:37 AM CDT — the project's birth timestamp (earliest file in the repo, `LICENSE`; `CLAUDE.md` excluded as it predates the project). Schedule this into Freally's **Settings → About**.

Eighteen ordered phases plus the Phase 0 scaffold. Each phase ships under the
[Standing Per-Phase Rules](../freally-file-manager-Build-Prompts-Guide.md) — docs +
i18n + smoke test + green build + Conventional-Commits commit + push to
GitHub. Tick the box only when CI is green and the smoke test exits 0.

> **Definition of Done — Docs hub:** After every phase is completed, `docs/documentation.html` (the Documentation index) must be kept up to date — add any new documents created during the phase and remove any that were deleted, so the index always reflects every document in the repo.
> This applies to all phases going forward and is part of the per-phase checklist.

> **Definition of Done — the app leg** (owner, 2026-10-24; step 17.5k): from 17.5k on, every step that adds or changes a feature adds or updates that feature's app-leg spec (`pnpm --dir apps/freally-ui test:e2e:app`, the release app driven over CDP; its benchmark too, where speed matters) and its coverage-list entry in the same step, and is not ticked without them. Every phase closeout runs the **whole** app leg, every feature of the entire app, never only the phase's new ones.
>
> ⛔ **Every CI run reported gate by gate** (owner, 2026-10-24, verbatim: *"ensure that you are telling me which gates pass and are green out of how many total and the total minutes for the next test compared to last time's run"* · *"if any test is going to take under 30 seconds, then don't tell me how long it took last time"* · *"i want to know the time for each gate's comparison for each gate as well and if under 30 seconds then don't tell me"* · *"let me know when each gate passes and how long the next gate will take before you start it if it takes over 30 seconds"* · *"fix the format check and rerun just that check when the full local ci is done … or rerun any other red tests by themselves too"* · *"can you put this gate and report with what passes and the time from the last runs for each of my closeout's roadmaps to ensure that all closeouts are the same"*). Every `ci:local`, `ci:linux`, `--only` re-run and app leg of a closeout is reported to the owner the same way, in every Freally app:
> - **While it runs:** each gate as it finishes — passed or red, and its time; and, before each gate that took 30 s or more last run, that it is starting and how long it took then.
> - **When it ends:** *N of M gates green*, the red named and the skipped said; the run's total minutes against the last comparable run's (a full run against the last full run, an `--only` re-run against the last `--only`); and every gate that took 30 s or more this run, its time against last run's. Nothing under 30 s gets a comparison.
> - **Then:** every red gate fixed (a bug with a test watched failing first), and **only the red gates re-run, by themselves** (`--only=…`); the whole run again only when a fix changed the app's own code.
> - **How:** each run's output goes to `C:\Users\miken\.claude\ci-logs\<repo folder>\<leg>-<full|only>-YYYYMMDD-HHMM.log` (leg: `ci-local`, `ci-linux`, `app-leg`). `node C:\Users\miken\.claude\ci-gates.mjs watch <that log>`, under the Monitor tool beside the backgrounded run, gives the live lines, and `… report <that log>` the summary, each against the newest earlier log of the same kind. The runner prints every gate with its seconds and a last line with the count and the minutes; a runner that does not yet is given that at this app's next closeout.

## ⏭️ NEXT UP — do this first, before anything else

- [x] **Per-OS installers + signed auto-updater** — MSI + NSIS (Windows), ad-hoc-signed `.app` + `.dmg` (macOS x86_64 + aarch64), AppImage + `.deb` + `.rpm` (Linux), plus the signed minisign auto-updater (`createUpdaterArtifacts`, per-arch `latest.json` generated from the signed assets). Shipped in v0.19.84 via the tag-triggered `.github/workflows/release.yml` on free runners; download links wired into the docs site. (Reconciled 2026-06-28 — was already done-in-code; checkbox was stale.)

---

## ⛔ RETIRED — 2026-10-09's plan to sell File Manager through Polar (a trial, a paid version, licence keys)

**Superseded by the owner's rule of 2026-11-30, *Free, always*** (global CLAUDE.md: *"i just really want to ensure that everything that i could ever even want to create with AI is ALWAYS 100% free"*). Freally File Manager is free for everyone, for good: no ads, no paid tier, no trial, no licence key, no subscription, no checkout. It is **AGPL-3.0-only, with a closed-source commercial licence on request** (2026-12-04): only someone who wants to keep their changes closed pays. The plan's old text is in this file's git history (before 2026-12-06), kept as the record.

What still stands from that night: **no installer is posted anywhere** (since 2026-12-05, *No installer on GitHub, ever*: people build from the source), and **no download is ever posted before the owner has tested the app himself** and the legal check has run again (*THE LEGAL CHECK BEFORE DOWNLOADS*). Updates, when he says so, come through freallyproducts.com (*The updater*, global CLAUDE.md).
---

## ⛔⛔ THE OWNER'S FLEET-WIDE INSTRUCTIONS — 2026-10-06, verbatim (every Freally app; above everything below)

1. *"i changed my mind about skins, i only want light and dark mode like i have now..i don't think i need skins for the app, but if you could still make my dark/light mode across my app more modern/sleek/futuristic with the /frontend-deisgn skill, then that would be great for all apps, and you can put that in their roadmaps or build-prompts-guides"*, *"i want all my apps to be done in light and dark mode with the "Freally green" for all apps in my fleet"*, *"just like Flipcopy"* → **No skins.** Every Freally app has exactly two themes, **light and dark, on Freally green** (`#79d920`, Freally Flipcopy's `--color-primary`), as Flipcopy has them, both made **modern, sleek and futuristic with the `/frontend-design` skill**, from the shared Freally UI kit. Wherever this file plans skins (the five skins, "Plain", "per theme and skin", a skin picker, skin tokens, skin gates, skin screenshots), read **light and dark only**: those tasks shrink to the two modes, and everything about skins is dropped.
2. *"i want to use the sliders/on & off toggles/completely done mixers/knobs across all my apps, not just "Freally Flipcopy", but every single app in my fleet, including any of my new one's in the "Havoc Software" folder that have not been built yet or been started in their roadmaps, i want to use the exact same images, etc. for all of them"* → **One hardware set, the exact same images, in every app.** Every slider, on/off switch, knob, fader, mixer channel strip, meter and command key is the Freally playbook's Blender hardware set — `Freally/blender/fader.py`, rendered to `Freally/renders/hardware/{dark,light}`, copied in byte for byte by a sync script with a `--check` gate (Flipcopy's `npm run art:fader`, `scripts/sync-fader-art.mjs`) — drawn by the same components, ported exactly from Freally Flipcopy: `src/components/hardware` (`Range`, `Switch`), `src/components/knob`, `src/components/mixer` (`Fader`, `Meter`, the fader law), `src/components/button` (`HardButton`, `HardToggle`), with `slider.css`, `switch.css`, `knob.css`, `mixer.css`, `button.css` and their tokens. A mixer is Flipcopy's mixer. **Every button is a rendered key** — no flat button anywhere (*"can you also ensure that the buttons you created are used across the apps fleet as well … and can you ensure that the buttons have both a light and dark mode?"*) — in the light and the dark render, and keys that sit together, side by side or stacked, **share one width**, never under a generous minimum, so a good amount of text fits (*"match the width of the buttons to ensure that they are all about the same size … so that they are a big enough width to fit a good amount of text"*; Flipcopy's `.keys` and `.keys--stack`). A new control joins the set in the playbook first, never in one app alone.
3. *"put to contact "freallyproducts@gmail.com" for the actual email for the EULA and bug reports, etc."*, *"across all my apps"*, *"and my docs site"* → **freallyproducts@gmail.com** is the contact in every EULA, LICENSE, SECURITY and PRIVACY page, package author field, plugin vendor email, bug-report mailer and docs-site page — never a personal address.

---

## ⛔⛔ THE FREALLY UI KIT AND THE HARDWARE SET — adopt them from Freally Flipcopy (owner, 2026-10-06)

The owner said: *"ensure that this UI kit is in my entire fleet of apps across "Freally" in the entire "Havoc Software" folder for all roadmaps"*, then *"the same with the buttons/controls/etc./mixer/etc."*. Earlier the same day: *"i am copying this look across all my apps, not just this one"*, *"ensure that the "Freally UI kit" is done with the /frontend-design skill"* and *"that it is modern, sleek, and futuristic"*.

This app takes both, **as they are**, from Freally Flipcopy, where they were made and approved first (Flipcopy Phase 4.9, `v0.5.9`). It never designs its own variant. A change lands in the kit's source or in Flipcopy first, then every app copies it.

**1. The Freally UI kit: the two themes, light and dark, on Freally green.**
- **Source:** `Freally Bugs/ui-kit/`:
  - `kit/theme.css` and `kit/manifest.json`;
  - `sync-kit.mjs`;
  - a `README.md` with the rules.
- **Install:** `node "Freally Bugs/ui-kit/sync-kit.mjs" "<this repo>"` writes `src/ui-kit/{theme.css,manifest.json}`. Never edit that copy.
- **Gate:** Flipcopy's `scripts/check-ui-kit.mjs` refuses a copy that differs, byte for byte, or a manifest behind the source. Add `src/ui-kit/** -text` to `.gitattributes`.
- **Import:** `@import '../ui-kit/theme.css';` comes first in the app's token sheet.
- **The two blocks:** dark is `:root, :root[data-theme='dark']`; light is `:root[data-theme='light']`.
- **The producer chooses:** Settings → Appearance writes `html[data-theme]` through the app's preferences, using Flipcopy's `src/lib/theme.ts`. The OS changes nothing on its own: there is no `prefers-color-scheme` anywhere. An app that offers *System* resolves it and writes the attribute.
- **What the kit holds:**
  - the room: ground, dim, surfaces, border;
  - Freally green: `--color-primary` `#79d920` in **both** themes, plus `--color-primary-ink` and `--color-focus`, the icon's deep green in light;
  - signals and text;
  - the meters' LEDs;
  - the hardware chrome and sizes;
  - depth;
  - **the chassis:** a raised panel with a lime light seam along its top bevel, like the copier's light pipe, a top-edge highlight, layered shadow and grain (`--chassis-fill`, `--chassis-edge`, `--chassis-shadow`, `--chassis-flat`);
  - the well;
  - the glass for dialogs and menus (`--glass-bg`, `--glass-blur`, `--glass-edge`);
  - the turning wordmark's colours (`--wordmark-*`).
- ⛔ **Lime is light, never ink.** Green text, lines and borders are `--color-primary-ink`, and focus rings are `--color-focus`. `--color-primary` is for fills and glows only. On the light ground lime is 1.6:1.
- ⛔ **Every pair is measured in both themes:** text at 4.5:1 or better, graphics at 3:1 or better (Flipcopy's `tokens.contrast.test.ts`, per theme).
- **A rendered machine follows the theme.** Any Blender-rendered machine (Flipcopy's copier, for example) is rendered on each theme's ground, and its ground gates run per theme.
- **Canvases follow the theme too.** A canvas that paints a token re-reads it when the theme changes (Flipcopy's `src/fx/palette.ts` and `src/components/pianoroll/palette.ts`).
- **The turning wordmark** holds flat (`rotateY(0deg)`) under reduced motion, and takes half its time at *Quick*.
- **The docs sites stay dark only** (owner, 2026-10-01).

**2. The hardware set: every key, knob, fader, mixer channel strip, meter, slider and on/off switch.**
- **The art:** the Freally playbook's Blender renders, `Freally/renders/hardware/{dark,light}`. Flipcopy's `scripts/sync-fader-art.mjs` copies them byte for byte (VARIANTS dark and light) into `public/ui/fader/{dark,light}/` with one manifest. Add `public/ui/fader/** -text`.
- **The components, ported exactly from Flipcopy:**
  - `src/components/hardware/{Range,Switch}.tsx`;
  - `src/components/knob/*`, where `cap.ts`'s `art()` returns `var(--hw-art-<stem>)`, picked by `html[data-theme]` so a theme switch needs no re-render;
  - `src/components/mixer/*`: `Fader`, `Meter`, the fader law, the ballistics;
  - `src/components/button/*`: `HardButton`, `HardToggle`.
- **The stylesheets:** `src/styles/{slider,switch,knob,mixer,button}.css`.
- **Their helpers:** `lib/motion`, `lib/pointer`, `lib/useSteady`, `fx/useFrameLoop`, and the i18n strings `switch.on` and `switch.off`.
- **No flat buttons.** Every button is a rendered key in its light and dark render. Keys that sit together share one width, never under `--keys-min-w`, so a good amount of text fits.
- **A mixer is Flipcopy's mixer.** A new control joins the set in the playbook first, never in one app alone.

**How to apply:** this app's light/dark or GUI rung adopts both, in that rung's own session and under its own definition of done. Its screenshots are looked at in both themes, and its contrast gate runs for both. Where a task in this file plans skins, Blender GUI chrome or an app-designed theme, read it as *adopt the Freally UI kit and the hardware set from Flipcopy*.

---

## ⛔⛔ SETTINGS IN TWO PANES — port it from Freally Flipcopy (owner, 2026-10-17; every Freally app)

**Owner instruction, 2026-10-17, verbatim:** *"can you put the "Settings" modal into different sections like where you have the categories on the left and the options for each category on the right after you click its category, so that way you don't have to scroll down to see all the sections of the "Settings Modal""*; asked whether every Freally app's Settings gets the same layout: **"Every Freally app"**.

- **What:** Settings opens in two panes: its categories down the leading side, as a vertical tab list (↑ ↓ go round the list, Home and End go to its ends, one tab stop), and the chosen category's options beside them. Nothing sits below a scroll. The dialog keeps one size whichever category is open; only the panel scrolls, and only in a window smaller than the dialog. A failed save is said above the panel, whatever category is open. A category's own heading is its tab: a legend that only repeats it is read, not shown. Long texts opened from About (the licences, the agreement) fill the dialog, and Back returns to About. A category the surface doesn't have (a standalone-only audio output, in a DAW) is not listed.
- **The look:** the Freally UI kit's tokens only. The categories look like the browser's category rows (32 px, `--radius-control`, `--color-surface-2` on hover and when chosen). The dialog's green thread (`--color-primary-ink`, 2 px) runs along the chosen category's leading edge. `--color-border` separates the panes. Logical CSS (right to left mirrors it), all 18 languages.
- **Port it exactly** from Freally Flipcopy: `src/components/settings/Settings.tsx`, the `.settings__*` rules in `src/styles/app.css`, and the tests in `Settings.test.tsx` (*lists them on the leading side and shows the chosen one alone*, *offers Audio output in the standalone only*, *moves between them with the arrow keys, Home and End, one tab stop*). Map this app's own Settings sections onto categories. Its e2e specs and showcase tours open a category before its controls (Flipcopy's `settingsSection` and `openSection`).
- **When:** a task in this app's current or next phase, under its own phase closeout. An app with no Settings dialog yet builds it this way from the start.

---

## ⛔⛔ THE FLEET CURSOR — a ring and its dot, from the cursor kit (owner, 2026-10-23; every Freally app)

**Owner instructions, 2026-10-23, verbatim:** *"is there anyway to turn my mouse cursor into the circle with the dot in the middle where the dot moves to the bottom left of the circle if that's the direction your mouse is going or the top right if that's the direction your mouse is going for a cursor for all my projects for my "ENTIRE FLEET""*; *"then when you go to hover over a button the cursor gets a little bigger"*; *"then when you click somewhere with the dot, the circle gets a little smaller so it looks like you've clicked something and then goes back to its regular size"*; *"i only want it to do this where the regular cursor goes for all my apps, but for stuff like the "BPM" selector where it has the up and down arrow curosor or the "[" or "]" for the resizing of different notes for my midi features for different apps, i want those to stay like that"*; *"i want to ensure that all my apps adopt this behavior across every single app in the "Havoc Software" folder"*; and, for the roadmaps, *"i want to put it in all roadmaps for the next phase that isn't started yet across all my apps, if i haven't started an app yet, then i want it in the phase 1 section for the roadmap for those apps"*. Asked where it goes: **apps and docs sites**.

- **What:** the cursor in the app's window, and on its docs site, is a ring with a dot at its heart. The dot is the pointer's hotspot, drawn where the pointer is. The ring trails it and never lets it out, so moving down and left the dot rides in the ring's lower left, and moving up and right in its upper right. Over anything a press acts on (the hand, a button, a link, a tab, a switch) the ring grows a little; pressed, it shrinks a little, for at least 140 ms, then comes back. Mouse only; off in forced colours; reduced motion drops the trail. A still pointer costs no frames.
- ⛔ **Only the arrow and the hand.** The kit reads the cursor the page asks for under the pointer and stands in for `default`, `auto` and `pointer` alone. Every cursor that means something stays the system's, and the ring steps aside: a BPM field's or a knob's up and down (`ns-resize`), a note's `[` `]` resize edges (`ew-resize`), a splitter (`col-resize`), a crosshair, grab, the text cursor in a field, not-allowed, a drawn `url(…)` cursor. `data-cursor="native"` keeps a whole region the system's.
- ⛔ **Never the system's arrow or hand, not even for a frame** (owner, 2026-10-23, after trying it in Freally Flipcopy: *"can you redraw it faster on my app's screen, because you can see the actual regular mouse cursor for a brief second, and i want it to render the new mouse cursor as quick as possible"*; then *"ensure that every roadmap gets this fix as well so it knows exactly what it needs to do to stay consistent with this app's mouse cursor"*). The browser picks the cursor *before* the page hears the pointer move, so nothing may wait for the pointer. Cursor kit `035d0c667378` or later does all of it, and a sync brings it:
  - from `mountCursor` on, `<html>` carries `freally-cursor-on`, and keeps it when the pointer leaves the window, so its return shows the ring first, never the arrow;
  - the page's own rules that ask for `pointer` or `default` are taken over in place (`cursor: none` plus `--freally-cursor-asked: hand|arrow`, in the same place, at the same specificity and importance, so every cursor that means something still wins), and a stylesheet added later is taken before the pointer reads it;
  - the browser's own arrow and hand (buttons, form controls, labels, links) give way in `cursor.css`;
  - the ring is drawn at the pointer in the very frame it appears, and `pointerrawupdate` feeds the dot the newest position.

  What the app must do: mount it at the entry **before** the first render, as Flipcopy's `src/main.tsx` does, and ask for the arrow and the hand in a stylesheet, never an inline `style.cursor` (that one is caught a frame late). A touch or a pen hands every cursor back to the system. Flipcopy's `src/lib/cursor.test.ts` (*never the system's arrow or hand*) pins all of it.
- **Adopt it, never rebuild it:** `node "Freally Bugs/cursor-kit/sync-kit.mjs" "<web UI root>"` writes `src/cursor-kit/` and `scripts/check-cursor-kit.mjs`. The steps:
  - mount it once at the entry, outside anything scaled: `mountCursor({ reducedMotion })` and `cursor-kit/cursor.css`;
  - the gate runs in `ci:local` and `ci:linux`;
  - the copy stays byte for byte: `src/cursor-kit/** -text`, and the lint and format ignores;
  - screenshots hide it (Playwright's `stylePath`, and `NO_CURSOR` for raw ones);
  - the showcase's drawn arrow steps aside wherever the ring shows.

  `Freally Bugs/cursor-kit/README.md` has every step. Freally Flipcopy is the reference: `src/main.tsx`, `src/lib/cursor.test.ts`, `e2e/cursor.spec.ts`, `scripts/check-cursor-kit*.mjs`.
- **The docs site:** every site takes it together, in one fleet-wide site-kit sync (the kit's README, *The sites*), never one site on its own: `publish.py` refuses a site whose kit is not the source's.
- **When:** Phase 17.5 (*The Freally family look*), as its step 17.5i: the next phase not yet started, as the owner asked.

---

## ⛔⛔ TOGGLES UNDER THE POINTER — gray, white, green (owner, 2026-10-23; every Freally app)

**Owner instructions, 2026-10-23, verbatim** (after trying Freally Flipcopy's loop and autoplay toggles under the fleet cursor): *"can you ensure that these all turn green when toggled on underneath the mouse cursor, because it turns white when it is over it, but it doesn't toggle green so you can see it changing, and the same with any other app's labels that are toggled on and off"*; *"it should be white when it is off and the cursor is over it and green when it is toggled on when the cursor is over it and green when the cursor isn't over it and its toggled on and gray when its toggled off when the mouse cursor isn't over it like it normally is"*; *"ensure that is "Havoc Software" folder apps wide"*.

- **Every toggle has four looks:**

  | | pointer away | pointer over |
  |---|---|---|
  | **off** | gray, as it is (`--color-text-2` or `--color-text-3`) | white (`--color-text`) |
  | **on** | Freally green | Freally green |

- **A toggle** is anything a press switches on and off that says so (`aria-pressed`, `aria-checked`, or a `data-on` the app's CSS draws). That covers an icon toggle (loop, autoplay, a metronome), a word or chip (a tag filter, solo, mute, a fold), a segmented choice, and a star. Green is `--color-primary-ink` for a glyph, a word or a line, and `--color-primary` under `--color-on-primary` for a filled key. It is never the signal colour and never gold. The hardware set's art (the switch, the toggle key, a meter's light) draws its own lit state and stays as it is.
- ⛔ **The on rule outranks the hover rule.** That is the bug the owner saw: `.icon-button:hover:not(:disabled)` (specificity 0,3,0) beat `.icon-button--toggle[aria-pressed='true']` (0,2,0), so a toggle switched on under the pointer stayed white until the pointer left. Give every on rule its own `:hover` selector that outranks the hover, `.x[aria-pressed='true'], .x[aria-pressed='true']:hover:not(:disabled) { … }`, and give every off toggle a hover that turns it white.
- **Pinned by a test** over the app's own stylesheets, as Freally Flipcopy's `src/styles/toggles.test.ts` does. It checks that every on rule is green, and that each outranks every hover rule that can reach the same element through the classes the components put beside it. It was watched failing on the old stylesheets. Flipcopy is the reference: `src/styles/{app,copy-settings,explorer,preview,studio,pianoroll}.css`.
- **When:** Phase 17.5 (*The Freally family look*), as its step 17.5j: the next phase not yet started, as the owner asked. Beside the fleet cursor's task.

## ⛔⛔ THE NEW KNOBS — dark graphite, a green pointer, the same in both themes (owner, 2026-10-31; every Freally app)

**Owner instructions, 2026-10-31, verbatim** (showing a screenshot of a bass synth's knobs): *"i want to change all my knobs across "EVERY" project in my "Freally" fleet to the knobs like this from "Bassmaker" by: In The Mix from YouTUbe..."*; *"they have to be as good as these"*. Asked, he answered:

| Asked | Answered |
|---|---|
| The pointer's colour | **Freally green everywhere** (`--color-primary-ink`), so every app matches |
| The value arc | **Keep a thin arc**, in the pointer's green, quiet, so the value reads at a glance |
| The light theme | **The same dark knob in both themes**, like real hardware on a light panel |
| The rollout | **Render once and add a task to every roadmap** |

- **The knob:** an original design in that style, never In The Mix's artwork, shape or logo: a dark matte graphite body, a fine top bevel catching a soft rim light, a deep contact shadow, and one thin pointer line in Freally green. Around it the page draws a thin value arc in the same green. The light theme shows the same dark knob.
- **Where it comes from:** rendered once, in the shared hardware set: `Freally/blender/fader.py` → `Freally/renders/hardware/{dark,light}/` (Freally Wavelyne's TASK-387D, Phase M3). The set keeps its format (`knob_atlas.webp`, `knob_pointer.webp`, `knob_shadow.webp` and `hardware.json`'s `knob` entry, with the same frame layout), so an app's code reads it unchanged. ⛔ Never re-render or retouch it in an app: a change lands in `fader.py` first, and every app syncs it.
- **In each app:**
  - sync the set into the app's hardware folder with its own `art:fader` (or its stack's equivalent);
  - move every value arc, knob ring and knob focus ring drawn in another colour to the pointer's green;
  - inspect every place a knob draws, at its real size, in both themes;
  - pin the arc's colour with a test, and give the knob its spec in the app leg (*THE RELEASE APP, END TO END*), photographed in each theme.
- **An app with no knobs yet** takes this knob when its first one lands, from the set, never its own.
- **When:** the next phase not yet started (Phase 1 for an app not started), beside the fleet cursor's and the toggles' tasks where those are still open.

## ⛔⛔ THE FLEET DISPLAY — every drawing lit, smooth and crisp, from the plot kit (owner, 2026-11-16; every Freally app)

**Owner instructions, 2026-11-16, verbatim** (judging Freally Wavelyne's new plugin display from pictures): *"that looks 200% better!"*; *"can you have my whole app look that good, like the envelope with decay, attack, etc., and all my lines that crisp and clean for my entire UI?"*; *"can you ensure that all my apps (including Freally MIDI Master) have this look and feel, this is PHENOMENAL!"*; *"including "Freally Sourcerer", "Freally File Manager", etc."*. And to this app's own session, the same day: *"i need you to do the "Fleet Display" task in every roadmap task in the handoff for this app"*; *"ensure it looks as crisp and clean as this: C:\Users\miken\Desktop\Freally Wavelyne - look samples\display-AFTER-dark"*.

- **What:** every drawing the app makes from data (a curve, a waveform, a spectrum, a meter, a graph, a usage or progress chart) is drawn with one pen:
  - shapes filled with light: a gradient of the accent, strong where the value is high and gone by the foot, never a flat block;
  - curves smooth: a monotone curve through every measured point that never overshoots (the pen is smoothed, never the data);
  - lines lit and crisp: round joins, 1 px lines on whole device pixels, a soft glow in the dark theme and none in the light;
  - a calibrated grid behind it, its figures in the mono face, the drawing sunk in a glass screen;
  - only what the data says: nothing drawn before the data arrives (the screen says it is waiting); both themes.
- **The reference:** Freally Wavelyne, `src/components/devices/look/` (`geometry.ts`: `smoothThrough`, `steadied`; `Pictures.tsx`: `PlotInks`, `BandPaths`, `TimeGrid`; `look.css`), commit `437a20c3` on `integrate/m12-14`. The pictures the owner approved: `Desktop\Freally Wavelyne - look samples\display-AFTER-dark.png` and `display-AFTER-light.png`. Look at them before designing anything.
- ⛔ **Adopt it, never rebuild it:** the pen is `Freally Bugs/plot-kit`, synced into `apps/freally-ui/src/plot-kit/` and held there byte for byte by `apps/freally-ui/scripts/check-plot-kit.mjs`, as the cursor kit is. Never rebuilt and never edited in an app. ⚠ The kit was being cut on 2026-11-16 by the `Havoc Software` session (Wavelyne's TASK-679I): an app that reaches this task before the kit exists does not copy the pen by hand, it waits for the kit.
- **This app is Svelte, not React.** The kit is cut in layers: `core/` (framework-free TypeScript: the geometry, the axes, grids, bars, ladders and rings, the inks' gradient ids and stops as plain functions), `plot.css` (app-neutral classes and `--plot-*` custom properties), `react/` (left out here) and `svelte/`. The Svelte layer is written once, against the core, by this app's session and handed to the `Havoc Software` session to put in the kit; Freally Sourcerer syncs the same layer.
- **File Manager's drawings** (listed 2026-11-16; list them again before changing any):
  - the round progress ring (`CircularProgress.svelte`: a job's row, a file's row in the activity list);
  - the cumulative progress bar (`ProgressBar.svelte`) and the bars of the Task Center and the backup sources;
  - the Header's diagnostics sparkline (`.diag-spark`);
  - the Totals drawer's 30-day chart and its kinds bar;
  - the Library drawer's sparkline;
  - the Sanitize tab's progress.
  An app with few drawings takes the kit's screen and line styles wherever it draws anything at all.
- **The rules that stay:** the display's styles never set a cursor (*THE FLEET CURSOR*) and never style `aria-pressed` (*TOGGLES UNDER THE POINTER*). Colours come only from theme tokens; a test bans written-out colours.
- **Shown to the owner:** a before/after picture of each surface, both themes, in `Desktop\Freally File Manager - look samples\`.
- **When:** Phase 17.5 (*The Freally family look*), as its step 17.5o: the next phase not yet started, as the owner asked.

---

## ⛔⛔ THE REAL HARDWARE — meters, and every piece rendered art can make real (owner, 2026-11-16; every Freally app)

**Owner instruction, 2026-11-16, verbatim:** *"can you ensure that all my meters and anything else that can use blender to look and feel "ULTRA-REALISTIC" can do so within these apps, across the entire fleet?"*

- **It extends the fleet's one Blender hardware set, it never starts a second:** `Freally/blender/fader.py` → `Freally/renders/hardware/{dark,light}/` with `hardware.json` (keys, knobs, faders, sliders and switches today), synced into each app by its `art:fader` (Flipcopy's `scripts/sync-fader-art.mjs` is the reference; here `xtask family-art`, step 17.5b).
- **Meters first:** the LED ladder's lit and unlit layers, its bezel and its glass, green to yellow to red; then every piece an app still draws on the page that rendered art would make real (needle meters, lamps, screen glass and bezels, mixer strips).
- **The data stays the engine's:** the art is layers the page lights or moves, never a baked reading; both themes; a reader who cannot tell tints still reads the level (its figure beside it).
- ⛔ **Never rendered or retouched in an app:** a change lands in the set first, and every app syncs it. ⚠ **Not yet rendered (2026-11-16):** the `Havoc Software` session renders it (after the plot kit, Freally Wavelyne first). An app that reaches this task before the pieces are in the set does not draw its own, it waits for the set.
- **File Manager:** it has no audio meter. What rendered art can make real here is decided by the inventory and the owner's pictures: the screen glass and bezel around each drawing of *THE FLEET DISPLAY*, a lamp for a job's state, and a level ladder wherever the app shows a level (throughput in the Header's diagnostics, a drive's fill in the Sanitize tab and the Library).
- **Shown to the owner:** a before/after picture of each surface, both themes.
- **When:** Phase 17.5, as its step 17.5p, beside *THE FLEET DISPLAY*.

---

## ⛔⛔ THE APP COPIES AS FAST AS ITS BENCHMARK SAYS — and everything else works, proven over CDP (owner, 2026-11-16; this app)

**Owner instruction, 2026-11-16, verbatim:** *"ensure that you fix my release version for copying files because right now the benchmarks are lying on my machine where they once said that they were copying a lot of files fast, they no longer are and i need you to fix that and fix anything else that needs fixed in my app that is not working and do a cdp over anything and everything like my other apps..."Freally Wavelyne" and "Freally MIDI Master" and create a Live-To-Do for quality assurance and ensure that everything works the way it is supposed to and only things that need human touch should be my tasks..."*

- **Why the benchmarks lied.** `xtask bench`, `bench-ci`, `bench-vs` and `COMPETITOR-TEST.md` time the **bare engine** (`freally copy`, `CopyOptions::default()`): no history, no journal, no window. The app runs every job through `runner.rs`, which on top of the engine did, **per copied file**: one history row as its own transaction flushed to the medium (SQLite's defaults), four events to the window (`file-activity` twice, `job-progress`, `globals-tick`, the last with a snapshot of every queue), on a bounded channel the engine waits on. Measured 2026-11-16 on the owner's NVMe: 2 000 history rows, one at a time, took 9.8 s, so the app could not copy a folder of small files faster than about 200 files a second, whatever the engine did.
- **What to build:**
  - the history on a write-ahead log synced at checkpoints, and its rows written in batches (`History::record_items`);
  - the runner's per-file events gathered and sent a few times a second (`file-activity-batch`), progress and globals throttled, the last state always sent;
  - a benchmark of **the app's own path**, held to a threshold against the bare engine on the same tree, so the two can never drift apart again unseen: the app leg's many-file benchmark (17.5k) and a runner-level test;
  - `docs/BENCHMARKS.md` saying which number is the engine's and which the app's.
- **Everything else:** the CDP pass over every feature (17.5k) finds what does not work; each fault is fixed with a test watched failing first.
- **Live-To-Do for quality assurance:** `Live-To-Do-List.md` rebuilt from the QA checklist and the runs: every row a passing spec proves is ticked, naming the spec; what is left needs a person (an OS dialog, a UAC click, another OS, a sound by ear), each with why.
- **When:** Phase 17.5, as its steps 17.5q (the speed) and 17.5r (history and activity rows keyed by file), with 17.5k (the CDP pass); the Live-To-Do in the RC closeout (17.5m, part 5).

---

## ⛔⛔ THE OWNER'S GUIDED PASS — the app sets each check up, he watches, OK moves on (owner, 2026-11-16; as Freally Wavelyne's TASK-533A)

**Owner instructions, 2026-11-16, verbatim** (to this app's session): *"ensure that you mark off any tasks from the Live-To-Do that you can prove with the cdp and ensure that any that need human intervention or me watching are labeled as so and moved to the top, and that you create the same type of testing scenario as "Freally Wavelyne does in its roadmap where it sets up everything for me and all i have to do is watch and only do human intervention when i absolutely have to and moves on to the next step only after i press an ok button"*. His words for Wavelyne's, which this ports (2026-11-15): *"can we add a feature for the human live-to-do testing for you to do all testing and me just being at the screen and watching and listening and you doing each feature over and over until i press the OK button along with you doing all setup for every human testing feature for me, so that way we can move through the features faster?"*

- **`Live-To-Do-List.md` first:** every row a passing app-leg spec proves is ticked, naming the spec and the run. Every row left is labeled with what it needs of him, and those rows are **at the top**:
  - ***needs you*** — his hands are needed, with why: a UAC click, an OS dialog when the dialog is the test, a drive plugged in or pulled out, a phone paired, a second computer;
  - ***needs you watching*** — the app does it and he judges it with his eyes or ears, with why: a look, a sound, a motion;
  - ***another OS*** — only macOS or Linux can prove it: listed apart as *not testable on this PC*, never counted as done.

  (The fleet's labels, `C:\Users\miken\.claude\CLAUDE.md`, *The owner's guided pass*.)
- **The loop, every step the same:** the app sets the step up → a message box and an arrow point at the control → the check is done → he presses **OK** → the app sets the next step up the same way and points at it. Nothing waits on him but the judgement itself.
- ⛔ **WATCH MODE, the default:**
  - **The app does the test, not him:** each step is set up, then performed by the app on the real window, the clicks, drags and key presses a person would make, with the fleet cursor drawn moving to each control so he sees what is pressed;
  - **Over and over until he answers:** the step's demonstration loops (set up, do it, a short pause, again) while the message box says what is being shown and what is right (*"Watch: 2 000 files copy, the ring fills, the list ticks each file"*). **OK** moves on at once; **Something's wrong** stops the loop and keeps a note and a screenshot;
  - **Let me try:** stops the loop and hands him the controls, the arrow pointing at what to press; **Watch again** returns to the loop;
  - **What the app cannot do for him** stays his, with the arrow (the HUMAN rows). Those steps say so before they start.
- **Built on the app leg, never beside it:** a guided mode in the release app, opened only by a launch flag (`--guided-test`), never on a normal start. Its script is the rows the runs could not prove. Each step is one entry in `apps/freally-ui/e2e/guided/steps.json`: the row it proves, the `data-testid` it points at, what to do, what is right, and its setup. Each step is set up through the same commands the app leg drives: fixture trees made on a scratch drive folder, a job queued, a drawer opened.
- **On screen:** the screen dimmed except the target, the fleet cursor's ring pulsing round it with an arrow, and a message box beside it (*Step 12 of 96 · Secure delete · a shredded file is gone*), with the running count (*Tested 11 of 96 · 11.5 %*). Buttons: **OK** (the main one, under Enter), **Something's wrong** (a note, and a screenshot taken), **Skip** (with why) and **Back**.
- **Kept and resumed:** every answer is written as it is given (`guided-results.json` in the app's scratch test folder, copied to the repository's git-ignored `private/`), so a pass stopped half way picks up where it left off.
- **`Live-To-Do-List.md` updated after every row he tests**, not at the end: each passed row ticked *tested by the owner on Windows, <date>, <build>*; each failed row reopened as a bug with his note and screenshot, fixed with a test watched failing first, and its step walked again; the counts at its top (*Windows: N of M rows tested (x %) · passed P · failed F · skipped S*).
- **When:** in the `v1.0.0` RC closeout, never before it (owner, 2026-11-16: *"put them in their closeouts for now"*; *"in the closeouts for v1.0.0 RC for every app"*): Phase 17.5's *THE RC MARK* (17.5m), as its parts 5 (the Live-To-Do) and 6 (the pass), after part 4's CDP and WebKit runs.

---

## ⛔⛔ THE WEBKIT LEG — macOS's and Linux's engine, tested in `ci:linux`, and its red tests re-run by themselves (owner, 2026-10-24; every Freally app)

**The owner, verbatim:** *"can you add this beta webkit playwright leg to each one of my roadmaps in the entire "Freally Fleet"?"* · *"along with the way it does reruns on the failing tests"*. The leg is the one Freally Flipcopy's `v1.0.0-beta` closeout made green (its TASK-097); Flipcopy is the reference.

**Why.** The app leg drives the release build on Windows, where the webview is WebView2 — Chromium. On macOS (WKWebView) and Linux (WebKitGTK) the same interface runs in **WebKit**, which no Chromium test reaches, and WebKit has bugs of its own. In one run Flipcopy's WebKit leg found three that its 54 app-leg specs and 321 Chromium specs all passed over:
1. a CSS 3D plane (`matrix3d`) that WebKit, without 3D compositing, paints in the wrong place — a soft-key's focus ring drawn off its key (and, a phase earlier, the copier's sheets at the wrong size);
2. `:focus-visible` not yet set when the focus event runs, so a handler that asks for it is told no;
3. a perpetual 3D CSS animation (the turning title) holding the whole page at 11–14 frames a second instead of 60 — on any WebKit drawing without a GPU, and enough to freeze pages for seconds in the container's software rendering.

**What to build** (port Flipcopy's, exactly):
- a `webkit` Playwright project, Linux only, in the `ci:linux` container (the image installs WebKit with its system libraries): **one short test per feature, Freally Takelight's way** (*How it runs*, below), one worker, its screenshot baselines under `e2e/__screenshots__/linux/webkit/` (Flipcopy's `playwright.config.ts`);
- the gate *e2e (Playwright, WebKit)* on the Linux leg, run with the other Playwright gates (`--playwright`) **at the RC marks only, twice (`v1.0.0-rc`, `v2.0.0-rc`), against the release build of the interface** (*When*, below: at any other version it prints SKIP with why, unless `--only` names it), its waits stretched for software rendering — `slow()`, ×6 in WebKit, and the project's test budget with it (`e2e/support.ts`'s `WEBKIT_STRETCH`);
- the WebKit rules in the interface, each pinned by a test: where the engine cannot composite in 3D (`paints3d()` — every WebKit, which names every renderer "Apple GPU"), perspective planes are painted by the page (`src/fx/warp.ts`), no animation turns in 3D forever (it stands still, as reduced motion shows it), a focus ring the engine would paint off its element is drawn by the element's own canvas, and keyboard focus is told from a pointer's by the press, never by `:focus-visible` inside a focus handler;
- re-runs of the red tests alone: `ci:linux -- "--only=e2e (Playwright, WebKit)" --tests=<spec:line,…>`, or `--grep=<titles>` where tests made in a loop share a line (`scripts/lib/gates.mjs`'s `testsFrom`); a re-run keeps its traces in `target/ci-linux-results/`.

**How it runs — fast, feature by feature, on the release build: Freally Takelight's way** (the owner, 2026-10-24, verbatim: *"Freally Takelight did the Playwright test fast and tested 18 features of it's app with the release version in about 15-20 seconds total, i want to ensure that every app does it the same way that it did it without having to do a test that takes 30-45 minutes for each webkit test"*). The leg is not every browser-leg spec run again in WebKit. It is **one short test per feature** in the app's coverage list (`e2e/app/coverage.json`), each tagged `@<id>` in its title, as Takelight's app leg is: `e2e/app/*.spec.ts` and `scripts/check-app-coverage.mjs`, 23 tests over the features of its release app in 22 s. The tests run in Playwright's WebKit against the release build of the interface. The whole run, every feature with its sweep, takes a few minutes. ⛔ A WebKit run of 30–45 minutes is wrong, not slow. The whole browser leg stays in Chromium. A feature's red test is re-run by its tag (`--grep=@<id>`). Each test works every control of its feature and fails on any error (*The sweep and the guard*, in *THE RC MARK*).

**How a run goes, and its re-runs** (the owner, verbatim: *"can you let it go through all of it, then restart it by only doing the failed gates of the webkit run?"* · *"wait until it gets to 50% done over the entire test, then fix all broken tests and rerun just those tests in parallel, then when the other 50% is done we will rerun just those tests on the final 50% that are broken"* · *"rerun only the failed ones from the first rerun after you have them all fixed"*):
1. the whole leg runs through; it is never stopped for a red test;
2. at 50 % of its tests, every test red so far is fixed (a product bug with a test watched failing first) and re-run **by itself, in parallel**: a second container beside the running leg, when the machine has the room (over 13 GB free, and within the two-CI-run cap);
3. when the leg ends, the second half's red tests the same way;
4. then only what a re-run left red, again, until nothing is; every run and re-run is reported gate by gate (*Every CI run reported gate by gate*). Read a red test's trace before guessing at it: Flipcopy's freezes showed there as seconds with no frame painted.

**When — twice: once for `v1.0.0` and once for `v2.0.0`** (the owner, 2026-10-24, to Freally Handscore's session, verbatim: *"don't remove it i need to test for linux and mac"* · *"the webkit test should only be at v1.0.0RC and v2.0.0RC not every closeout after that because then it could last for 2-3 hours between builds just for my closeout, and i only want to have to test for macOS and Linux twice if i have to completely"* · *"or v1.0.0BETA and v2.0.0BETA"*). The WebKit leg runs at the app's **RC mark**, `v1.0.0-rc` and then `v2.0.0-rc`, as the WebKit half of *THE RC MARK*'s part 4. Its task, in the RC phase, builds it. Every app runs it there, at `v1.0.0-rc` and at `v2.0.0-rc`, whatever it ran before. All release testing is done in the RC phase (the owner, 2026-10-24, verbatim: *"ensure that the webkit is moved to the RC phase for all apps across the board for v1.0.0RC and v2.0.0RC"* · *"i want all release testing done in the rc phase, that includes midi master's next handoff and wavelyne's next handoff which are in the rc phase now"*). At every other closeout the gate prints SKIP and says why, unless `--only` names it. **Every closeout, though, runs the per-feature test of the release app over CDP** (*THE RELEASE APP, END TO END*; the owner: *"if testing every app feature can run in under 10 minutes … then let's do it in every closeout … and let's add tests for every new feature to the coverage.json for every closeout before it runs"*; *"i want every single feature from phase 0 to whatever phase its on tested and proven to work e2e"*). Its list (`e2e/app/coverage.json`) holds every feature from Phase 0 through the phase being closed, with the sweep and the guard, and the phase's new features join it before the run. The whole run takes under 15 minutes (the owner, 2026-10-25, verbatim: *"i think we can do this within 15 minutes and be safe"*), measured and reported every run. An app with no webview says so in its Done block, and the gate prints SKIPPED with why.

## ⛔⛔ THE RC MARK — every bug found and fixed: the whole tree, every wire, and the release app in full (owner, 2026-10-24; every Freally app)

**The owner, verbatim:** *"each RC mark should also have a full tree /simplify, /code-review + /security-review (all bug fixes), and a full app check wiring for v1.0.0RC and v2.0.0RC"* · *"they also should have a full cdp test of the full app for v1.0.0RC and v2.0.0RC, if the playwright webkit app leg does not cover something or cannot cover something, and they both should run on the release builds only"* · *"and it should mark off "Live-To-Do"'s with the one's that were complete because it will be running on my pc and within a Linux Docker container for every app"* · *"so if i can test and fix "EVERY" bug within the app, then i want to do so at those 2 checkpoints"*.

**When:** at the app's `v1.0.0-rc` closeout, and again at `v2.0.0-rc`'s: the phase whose rung is the RC, or, where the ladder names none, the phase that tags the `.0.0`, before its tag. Its task sits in that phase.

**What it is:** five parts, in order. Every finding is fixed: a bug gets a test watched failing first, under the standing permission to fix without asking.
1. **`/simplify` over the whole tree:** every file in the repository, not the phase's diff. Fix everything.
2. **`/code-review` + `/security-review` over the whole tree, together:** every file, every bug fixed.
3. **The wiring check:** trace everything in the app, from the interface to the code that acts on it and back, and keep the list in the Done block. That covers every control, command, setting, menu item, shortcut and message: the bridge or IPC command, its handler, and the result shown. Nothing may be dead, unwired, doing other than it says, or left on a mock. Every gap is fixed.
4. **The release app tested in full, on release builds only.** Never the dev server, a debug build, or a mock where the real thing can run.
   - On the owner's PC: the full app leg (*THE RELEASE APP, END TO END*) over CDP against the release build, every feature and every benchmark.
   - In the Linux Docker container: the WebKit leg (*THE WEBKIT LEG*) against the release build of the interface.
   - The CDP leg covers whatever the WebKit leg does not or cannot: the native window, the OS's drag and drop, files on disk, the audio device, the real backend. Whatever neither can reach goes into `Live-To-Do.md` as a row for a person, named, with why.
5. **`Live-To-Do.md` ticked from the runs:** every row a passing spec proves, on Windows or in the Linux container, is ticked, naming the spec and the run. A row the runs cannot prove stays open, with why.

**The sweep and the guard — in every per-feature test, in both legs, at every run** (the owner, 2026-10-24, verbatim: *"but the per-feature test on the release build should be able to catch all debugging type of errors and application errors right and tell if everything is wired as well, right?"* · *"and it should be able to switch through all comboboxes and listbox items and radio buttons and stuff too right and toggles?"*):
- **The sweep:** each feature's test works every control the feature has. That means every option of every combobox and listbox, every radio button, every toggle both ways, every slider, knob and fader to both ends, every tab, every menu item and every button. For each, it checks that the change reached the app: in the CDP leg, read back from the real backend; in WebKit, shown by the interface. A long list is walked in one pass, each item set and read back, so the run stays a few minutes at most.
- **The inventory:** after the run, the coverage check collects every interactive control the screens hold, by role (button, combobox, listbox, option, radio, checkbox, switch, slider, tab, menuitem). It fails on any control no test worked, and on any bridge command no test drove. So nothing unwired passes, and a new control cannot join unseen. This is how part 3's wiring check is proven, not only read.
- **The guard:** every test fails on any console error, uncaught exception, unhandled promise rejection, failed bridge call or request, error banner, or crash report that appears while it runs. ⛔ **And after every test it asks the app's own fault reports** (the owner, 2026-10-24: *"make sure the guard captures every error during tests—console errors, exceptions, failed bridge calls, crashes—and also have each test query the app's own fault reports so nothing slips through"*): whatever the app recorded as its own failure or a caught panic, read through a test-only door in the e2e build (never in a shipped one). Anything new fails the test, naming the fault and where it happened. It is one shared fixture, so an application error on any path a test drives is red. It runs in the coverage test at every closeout.
- ⚠ **What these cannot catch, and where it is caught instead:**
  - debug assertions and overflow checks, which a release build strips: the debug-build tests (`cargo test`, the unit tests) stay in every `ci:local`;
  - edge inputs beyond each control's own states (damaged files, odd devices): the edge-case suite;
  - what a browser can't reach (the OS's own dialogs, sound by ear): `Live-To-Do.md` rows.

Every run is reported gate by gate (*Every CI run reported gate by gate*), and its red tests are re-run by themselves as *THE WEBKIT LEG* says. The aim is the owner's: every bug the app has, tested and fixed at these two checkpoints. Where a roadmap already has whole-tree review tasks at this mark, they are parts 1 and 2.

---

## ⛔ FLEET-WIDE TASKS — 2026-10-06 (the owner's, for every Freally app; schedule them into the rung that builds motion or the title)

- [ ] **TASK-F01** — **Reduce lays the title flat** (owner, 2026-10-06: *"ensure that … when you click the "Reduce" button that it actually straightens the titlebar label so that it is flat, instead of kind of tilted"*; *"add those two tasks to all my apps' roadmaps too … for all apps in the freally fleet"*): with reduced motion — the app's own *Reduce* setting, or the system's — every turning wordmark (the title in the standalone's bar, the plugin's title, the docs-site-style mark) stops **square to the viewer** (`rotateY(0)`), flat and level, never held at an angle, in light and dark. A test reads its computed transform as the identity under the app's reduce flag and under `prefers-reduced-motion`. (Freally Flipcopy: TASK-083XA.)
  Files: the app's title/wordmark stylesheet, its motion test
  Notes: reduced motion removes the motion and the tilt both.

- [ ] **TASK-F02** — **Quick turns it quicker** (owner, 2026-10-06: *"ensure that when you press the "Quick" button that it actually goes quicker instead of the same pace as normal does for the rotations"*): the app's *Speed: Quick* reaches every motion the speed governs, **the turning title included** — the speed is written on the document (`data-speed`, beside the reduce flag) and every turning or spinning thing takes a shorter duration at *Quick* (half, unless the owner picks another), its holds and easing kept. Reduced motion still wins over both speeds. A test reads the turn's duration at *Normal* and at *Quick*. (Freally Flipcopy: TASK-083XB.)
  Files: the app's motion/preferences module, its title stylesheet, its motion test
  Notes: every motion the speed scales is listed in one place, so a new animation joins the speed by using it.

---

- [x] **Phase 0 — Scaffold the repository.** Cargo workspace, Tauri 2.x +
      Svelte 5 shell, 18 locale files, `xtask i18n-lint`, CI matrix,
      `cargo-deny` license gate, dual MIT/Apache-2.0 license.
- [x] **Phase 1 — Core async byte-by-byte copy engine.** `copy_file` with
      pause / resume / cancel, progress events, mtime + ACL preservation.
      Portable metadata (mtime, atime, permissions) via `filetime`;
      platform-native ACL preservation is deferred to Phase 6.
- [x] **Phase 2 — Move, rename, folder tree walker, queue.** `move_tree`,
      `copy_tree`, collision policies (Skip / Overwrite / OverwriteIfNewer /
      KeepBoth / Rename / Prompt), in-memory job queue with broadcast
      pub/sub and per-job CopyControl. Queue persistence still deferred
      to Phase 10.
- [x] **Phase 3 — Verification & checksums.** CRC32 / MD5 / SHA-1 / SHA-256 /
      SHA-512 / xxHash3-64 / xxHash3-128 / BLAKE3 in `freally-hash`, with a
      streaming `Hasher` trait, `hash_file_async`, parallel `verify_pair`, and
      TeraCopy-compatible `<hex>  <relpath>` sidecar files. `CopyOptions::verify`
      wires into the copy loop: source is hashed during the write pass
      (no re-read) and destination is re-hashed via a dedicated post-pass;
      mismatch surfaces `CopyEvent::VerifyFailed` and fails the copy with
      `CopyErrorKind::VerifyFailed`. Four new verify events
      (`VerifyStarted` / `VerifyProgress` / `VerifyCompleted` / `VerifyFailed`).
- [x] **Phase 4 — Secure deletion (multi-pass shredding).** `freally-secure-delete`
      provides `shred_file` / `shred_tree` with nine named methods
      (`Zero`, `Random`, `DoD3Pass`, `DoD7Pass`, `Gutmann35`, `Schneier7`,
      `Vsitr7`, `Nist80088Clear`, `Nist80088Purge`). Each pass writes 1 MiB
      chunks from `OsRng` or a fixed / tiled pattern, `sync_all`s to flush
      page cache to the medium, and the closing flow truncates, renames to a
      random hex name, then unlinks. `shred_tree` is depth-first — dirs only
      removed after their contents. `is_ssd(path)` probe (Linux sysfs,
      macOS `diskutil`, Windows `Get-PhysicalDisk`) emits a localized
      `SsdAdvisory` event before the first pass on flash media.
      `Nist80088Purge` refuses with a clear error pointing at Clear + FDE
      rotation until the Phase 17 privileged helper wires up hardware
      secure-erase.
- [x] **Phase 5 — GUI shell: main window, DataGrid, round progress.**
      Tauri ↔ engine IPC commands (`start_copy`, `start_move`,
      `pause_job`, `resume_job`, `cancel_job`, `pause_all`,
      `resume_all`, `cancel_all`, `remove_job`, `list_jobs`,
      `globals`, `file_icon`, `reveal_in_folder`, `translations`,
      `available_locales`, `system_locale`) plus the
      `job-added` / `job-started` / `job-progress` / `job-paused` /
      `job-resumed` / `job-cancelled` / `job-completed` /
      `job-failed` / `job-removed` / `globals-tick` /
      `drop-received` event bus. Svelte 5 + TypeScript + Vite
      frontend: 720×480 / 560×360 minimum window, header strip
      (state pill, live throughput, ETA, pause/resume/cancel-all),
      6 px cumulative bar, 44 px virtualized DataGrid rows (36 px
      SVG `CircularProgress`, Lucide file-kind icon, name +
      subpath, size/copied, speed, ETA, state badge),
      right-click → context menu (pause / resume / cancel /
      remove / reveal source / reveal destination), double-click
      → details drawer, drop-to-copy staging modal with Tauri
      dialog folder picker. Dark / light theme auto-follows OS,
      high-contrast mode respected. All user-visible strings
      flow through a Fluent-lite `t()` helper reading from 18
      locale files (parity enforced by `xtask i18n-lint`).
- [x] **Phase 6 — Platform-specific fast paths.** Reflink / clonefile,
      `CopyFileExW`, `copyfile(3)`, `copy_file_range(2)`, sendfile fallback.
      `crates/freally-platform` now exposes `fast_copy(src, dst, opts,
      ctrl, events) -> FastCopyOutcome`, the `PlatformFastCopyHook`
      adapter that plugs into `CopyOptions::fast_copy_hook`, the
      `is_ssd` / `filesystem_name` / `supports_reflink` storage probes,
      and the `recommend_concurrency` HDD heuristic. `CopyOptions::strategy`
      (`Auto` / `AlwaysAsync` / `AlwaysFast` / `NoReflink`) selects
      which paths the dispatcher attempts.
- [x] **Phase 7 — Shell integration.** Windows COM
      `IExplorerCommand` + macOS `.appex` Finder Sync + Linux Nautilus
      Python extension + Dolphin `.desktop` ServiceMenu + Thunar UCA
      XML + cross-platform `freally --enqueue` CLI dispatch via
      `tauri-plugin-single-instance` — all shipped. The three deferred
      verification gaps are now closed: the macOS `Services.plist`
      `NSServices` selectors are asserted by
      `tests/smoke/phase_07_partials.rs`; the Windows
      `IExplorerCommand::Invoke` copy-verb handoff is exercised in-process
      by `tests/smoke/phase_07b_shellext_invoke.rs` (builds a real
      `IShellItemArray`, runs the production `collect_paths`, then drives
      the real vtable `Invoke` through its `E_POINTER` guard); and the
      Linux Nautilus extension is loaded against the real
      `gi.repository.Nautilus` typelib by `tests/smoke/nautilus/` (new CI
      job `nautilus-runtime`, ubuntu:20.04 — which ships the Nautilus 3.0
      typelib the extension targets). The only remaining surface is the
      literal live-Explorer right-click / live-Nautilus host session,
      which needs a desktop session and stays a manual smoke for 0.x (CI
      runners are headless). (Reconciled 2026-06-28; in-process tests +
      Docker Nautilus CI added this session.)
- [x] **Phase 8 — Error handling, retry dialogs, collision UI.**
      Failed/collision modals with all standard actions, error-log
      drawer with CSV/TXT export, Settings global error policy
      (Ask/Skip/RetryN/Abort with backoff), typed `AppError` carrying
      `localized_key`, and the `phase_08_errors.rs` smoke test all
      shipped. The three originally-deferred items are now closed
      (smoke test `tests/smoke/phase_08_partials.rs`): (1) elevated
      retry routes through the Phase 17d `freally-helper`
      (`retry_elevated` → `Request::ElevatedRetry`); it runs in-process
      today and only `CapabilityDenied` falls back to
      `retry-elevated-unavailable` — the real UAC / `sudo` / `polkit`
      *boundary* is the remaining open part of Phase 17d (see its
      entry). (2) The Settings drawer-mode toggle ships via
      `GeneralSettings::error_display_mode` (`ErrorModal` ↔
      `ErrorPromptDrawer`). (3) Phase 8(b) — the on-demand SHA-256
      quick-hash button is wired into the active
      `ConflictBatchModal.svelte`: `quick_hash_for_collision` IPC,
      per-side digests, and an identical/different verdict, backed by
      `collision-modal-hash-{check,computing,identical,different}`
      across all 18 locales.
- [x] **Phase 9 — Copy history (SQLite).** `jobs` table (12 columns) +
      `items` table (9 columns) + both `idx_jobs_started` and
      `idx_items_job` indexes. All six API methods implemented
      (`record_start`, `record_item`, `record_finish`, `search`,
      `items_for`, `purge_older_than`). Hand-rolled migrations via
      `PRAGMA user_version`. `HistoryDrawer.svelte` renders the eight
      required columns (Date / Kind / Source / Destination / Files /
      Size / Status / Duration) with date-range / kind / status / text
      filters, row-click → detail view with per-item list, "Re-run"
      action, and CSV export with RFC-4180 escaping. Database lives at
      the OS-appropriate data dir via
      `directories::ProjectDirs::from("com", "Freally", "freally-file-manager")`
      (e.g., `%LOCALAPPDATA%\freally-file-manager\history.db` on Windows).
      Smoke test `phase_09_history.rs` runs 5 success + 1 failed job
      and verifies all six rows + items cascade + CSV round-trip + text
      and status filters + `purge_older_than(0)`.
- [x] **Phase 10 — Cumulative totals / statistics page.** `totals(since_ms)`
      aggregate query in `crates/freally-history/src/handle.rs` returns
      `Totals { bytes, files, jobs, errors, duration_ms, by_kind }`.
      Three IPC commands (`history_totals`, `history_daily`,
      `history_clear_all`). `TotalsDrawer.svelte` renders the four big
      humanized numbers (bytes / files / jobs / avg throughput) in a
      2×2 grid, a 30-day SVG sparkline (custom polyline, no Chart.js),
      a by-kind stacked-bar breakdown with a colored legend, a
      "time saved" estimate card with per-OS speedup constants
      (Windows 1.4× / macOS 1.05× / Linux 1.15×), and a two-step
      confirm "Reset statistics" button. Smoke test `phase_10_totals.rs`
      seeds 50 deterministic jobs across 30 days and validates `totals()`
      + `daily_totals()` + `clear_all()`.
- [x] **Phase 11a — i18n core + MT drafts + RTL + ICU formatting.** All
      user-visible strings route through Fluent (167 keys across 18
      locales). Every non-English locale now carries full MT drafts
      (Phase 4/5/8/9/10 translations plus 20 Phase 11a additions);
      each MT line is marked `# MT` for human review. `dir="rtl"`
      flip for Arabic is confirmed by the smoke test.
      `Intl.NumberFormat` pulls the active locale for byte / percent
      output; `formatEta` routes every unit word through Fluent.
      Temporary language dropdown lives in the header (Phase 12 Settings
      absorbs it). `xtask i18n-lint` gains literal-key coverage +
      Fluent syntax validation. Per-locale pixelmatch visual-regression
      is deferred to Phase 18 polish.
- [x] **Phase 11b — Settings modal + language switcher.** New
      `SettingsModal.svelte` with a General tab; gear icon in the
      Footer opens it. Temporary Phase 11a header dropdown removed.
      Language names use `Intl.DisplayNames` with the current UI
      locale so "Spanish" renders as "Español" / "espagnol" /
      "スペイン語" depending on the selected language; English is
      pinned first, everything else sorted alphabetically by display
      name. Phase 12 extends the modal with Transfer / Shell /
      Secure-delete / Advanced tabs plus TOML persistence.
- [x] **Phase 11c — runtime substitution smoke test.** Full
      `parse → substitute` pipeline runs for every key in every
      locale with canned args; asserts no `{$` leaks, balanced
      braces, and correct RTL direction flag. Complements Phase 11a's
      structural placeable-parity check. Per-locale pixelmatch
      visual-regression is deferred to Phase 18 polish.
- [x] **Phase 12 — Settings, preferences, profiles.** New
      `freally-settings` crate (Settings data model + TOML
      persistence + JSON profiles). Tauri IPC for get/update/reset
      + profile CRUD + debug `effective_buffer_size`. Six-tab
      Settings modal (General / Transfer / Shell / Secure delete
      / Advanced / Profiles) with hot-reload — every knob
      propagates into the next enqueue's `CopyOptions` without a
      restart. App icon swapped to the branded `CT26.ico`;
      multi-platform icon regeneration deferred to Phase 16
      packaging. 67 new Fluent keys across all 18 locales.
      Telemetry is `#[serde(skip_deserializing)]` — a hand-edited
      `telemetry = true` in `settings.toml` never flips the live
      flag. Deferred flags (`start-with-os`, `minimize-to-tray`,
      `intercept-default-copy`) persist today; Phase 14 / 16 wire
      the OS registration.
- [x] **Phase 13 — performance benchmarks & tuning.** Criterion
      bench suite at `crates/freally-core/benches/copy_bench.rs`.
      `xtask bench` / `bench-ci` / `bench-vs` subcommands; bench-vs
      auto-detects competitor CLIs with graceful skip. Head-to-head
      measured on Windows 11 against Robocopy / TeraCopy / cmd copy
      across C→C / C→D / C→E at both 256 MiB and 10 GiB
      (full report in `COMPETITOR-TEST.md`). Engine tuning: Windows
      `CopyFileExW` progress callback is now allocation-free
      (polling-task pattern instead of per-chunk mpsc send);
      `NO_BUFFERING_THRESHOLD` lowered to 64 MiB to match Robocopy;
      `DEFAULT_BUFFER_SIZE` confirmed at 1 MiB by the bench sweep.
      Results: **+23 % vs Robocopy on 10 GiB C→C**, 5 of 6 wins
      against TeraCopy. 10 GiB C→E gap vs Robocopy documented as
      Phase 13c parallel multi-chunk-copy follow-up.
- [x] **Phase 13c — parallel multi-chunk copy (selectable; auto-gated off single-spindle).**
      `freally_platform::native::parallel::parallel_chunk_copy` opens the
      source with N concurrent read handles at distinct offsets and
      pipelines reads+writes (plus a Windows overlapped-I/O path);
      dispatched from `native/windows.rs`, covered by
      `tests/smoke/phase_13c_parallel.rs`. Promoted 2026-06-28 to a
      first-class `CopyStrategy::ParallelChunks` variant + topology-gated
      auto-selection (`auto_parallel_chunks` → `parallel_chunk_friendly()`,
      RAID/SMB/iSCSI/file-backed only) + `ChosenStrategy::ParallelChunks`
      telemetry, and made USER-SELECTABLE via a Settings → Transfer toggle
      (`TransferSettings.force_parallel_chunks`, default off). An explicit
      selection now actually engages — a `force_parallel` guard bypasses the
      IoRing / opt-in-overlapped / auto-overlapped early returns so the
      forced path reaches the parallel block; **`Auto` is unchanged** (it
      keeps preferring the validated overlapped IOCP path on multi-queue
      topologies). Fail-safe default is confirmed + tested
      (`auto_parallel_chunks_off_for_unknown_or_probe_failure_topology`): a
      probe failure / unrecognized device → `BusType::Other` → `None` →
      default single-stream, so anything that isn't a *confirmed* array
      (single NVMe/SSD/SATA/USB and any undetectable disk) stays on the safe
      default. Off by default for single-spindle hardware by design
      (parallel regressed −25 % C→C / −76 % C→E on NVMe); `FREALLY_PARALLEL_CHUNKS`
      still force-engages it for benchmarking. Deferred tuning (needs RAID
      hardware to benchmark): whether `Auto` should prefer parallel over
      overlapped on a real array, and a default-on path.
- [x] **Phase 14 — Advanced features.** Filters, bandwidth limit, scheduled
      jobs, sync mirror, resume interrupted, queue-while-locked. Split into
      six sub-phases (14a–14f); 14a / 14b / 14c / 14e shipped under their own
      phases (see notes), 14d + 14f shipped in Phase 38 follow-up.
  - [x] **14a — Enumeration-time filters.** Include/exclude globs via
        `globset`, size + mtime range, attribute bits (hidden / system /
        readonly). Wired through `freally_core::FilterSet` → `TreeOptions` →
        `enumerate_streaming` (walkdir `skip_current_dir` for dir pruning);
        persisted via `freally_settings::FilterSettings` (TOML round-trip);
        surfaced in a new "Filters" tab in `SettingsModal`. 19 new i18n
        keys across all 18 locales. Smoke test
        `tests/smoke/phase_14a_filters.rs` (10 cases) covers glob include,
        glob exclude / subtree prune, size floor / ceiling, mtime floor /
        ceiling, readonly skip, invalid-glob error, and a combined-filter
        intersection.
  - [x] **14b — Bandwidth limit.** Subsumed by **Phase 21 — Bandwidth
        shaping with schedule + auto-throttle**. The Phase 21 GCRA token
        bucket via `governor` is live-adjustable through `Shape::set_rate`
        and reaches the engine via `CopyOptions::shape`.
  - [x] **14c — Sync mirror mode.** Subsumed by **Phase 25 — Two-way sync
        with vector-clock conflict detection** (one-way modes
        `MirrorLeftToRight` / `MirrorRightToLeft` cover delete-extra) and
        **Phase 26 — Real-time mirror watcher**. Dry-run runs through the
        `decide_action` matrix without executing the action queue.
  - [x] **14d — Scheduled jobs.** Phase 38 follow-up: `freally schedule`
        CLI subcommand renders an absolute `[job]` jobspec into a per-OS
        scheduler stanza — `schtasks /create` on Windows, a launchd plist
        on macOS, a systemd `--user` timer + service pair on Linux.
        Lexical safety bar (Phase 17a) gates source / destination /
        spec_path before the renderer sees them. Smoke test
        `tests/smoke/phase_14d_schedule.rs` round-trips all three render
        paths.
  - [x] **14e — Resume interrupted.** Subsumed by **Phase 20 — Crash /
        reboot resume with WAL journal**. The `freally-journal` redb
        store carries a per-50 ms checkpoint with the running BLAKE3 of
        consumed source bytes; mid-flight death + relaunch reads
        `unfinished()` + `resume_plan()` to skip already-durable bytes.
  - [x] **14f — Queue-while-locked.** Phase 38 follow-up: new
        `volume_watch` module in `freally-cli` polls
        `freally_platform` for the mount-state of every queued
        destination root and surfaces `VolumeArrival { root }` events
        when a previously-absent volume comes online. CLI side wires
        `freally queue --watch` so external schedulers can run jobs
        only when their drive is plugged in. Smoke test
        `tests/smoke/phase_14f_queue_locked.rs` covers the watcher's
        debounce + arrival detection on a tempdir-as-fake-volume.
- [x] **Phase 15 — Auto-update.** `tauri-plugin-updater` registered as a
      desktop-only plugin; `bundle.createUpdaterArtifacts = true` and a
      channel-aware `plugins.updater.endpoints` entry in `tauri.conf.json`
      (`https://releases.freally.app/{{channel}}/{{target}}-{{arch}}.json`).
      Public key is a placeholder in config and is expected to come from a
      CI secret at release-sign time; `updater:default` capability granted
      to the main window. `freally_ui_lib::updater` module layers a
      dependency-free manifest pre-fetch + semver-ish "strictly newer"
      comparison so the UI can surface "Update available" without
      booting the plugin install path; `updater_check_now(force,
      endpointOverride)` + `updater_dismiss_version` IPC commands expose
      it to the Svelte layer. `freally_settings::UpdaterSettings` persists
      `auto-check` (default on), `channel` (`stable` / `beta`),
      `last-check-unix-secs`, `dismissed-version`, and `check-interval-secs`
      (86 400 s = 24 h) with `due_for_check` gating the automatic
      launch-time fetch. Six-tab Settings modal gains a seventh
      "Updates" tab with the full surface. 16 new Fluent keys across
      all 18 locales (English source + 17 MT-flagged drafts). Smoke
      test `tests/smoke/phase_15_update.rs` (4 cases) spins up a
      loopback HTTP server serving a `99.0.0` manifest and confirms
      fetch + parse + strictly-newer + throttle; clears well under
      the 10 s bound (~60 ms observed). Artifact signing + install
      itself continues to delegate to the upstream plugin.
- [x] **Phase 16 — Packaging & distribution (free-first).** MSI + NSIS,
      ad-hoc-signed `.app` + `.dmg` (x86_64 + aarch64), AppImage + `.deb`
      + `.rpm` on Linux all built by a new tag-triggered
      `.github/workflows/release.yml` that runs exclusively on free
      GitHub-hosted runners. Zero paid services: macOS uses
      `APPLE_SIGNING_IDENTITY=-` for ad-hoc codesign, Windows ships
      unsigned (SmartScreen reputation + winget SHA-256 verification),
      Linux optionally GPG-signs when a `GPG_SIGNING_KEY` secret is
      present. Packaging manifests for winget, Chocolatey, Homebrew
      cask, Flathub (+ AppStream appdata), and AUR live under
      `packaging/`. `tauri.conf.json` gains explicit per-platform
      bundle metadata; `xtask release` mirrors the CI build locally.
      `docs/SIGNING_UPGRADE.md` documents the Azure Trusted Signing
      ($10/mo), Apple Developer ($99/yr), and MiniSign updater-key
      upgrade paths as secrets-only flips. Smoke test
      `tests/smoke/phase_16_package.rs` is a filesystem-only tripwire
      that asserts `release.yml` never references any of 14 paid-signing
      tokens outside commented-out upgrade blocks, pins `runs-on:` to
      free runners, keeps `signingIdentity: "-"`, and confirms all ten
      packaging manifest files are present.
- [x] **Phase 17 — Security review & hardening.** Phase 17a (path-
      traversal + NUL-byte safety bar) shipped as the load-bearing
      slice; sub-phases 17b / 17c / 17e / 17f / 17g shipped in the
      Phase 38 follow-up (cargo audit + cargo vet on every push,
      symlink-race O_NOFOLLOW + FILE_FLAG_OPEN_REPARSE_POINT bar,
      typed `IpcError` IPC gate, audit-layer field scrub + sidecar
      relpath enforcement, fat LTO + Linux RELRO/NOW). 17d
      (privilege separation `freally-helper` binary) and 17h
      (`/security-review` cloud pass) stay deferred — see
      `docs/SECURITY_BACKLOG.md`.
  - [x] **17a — Path-traversal + NUL-byte safety bar.**
        `freally_core::safety::validate_path_no_traversal` is a
        lexical (no FS calls, no TOCTOU window) guard that rejects
        any path with `Component::ParentDir`, embedded NUL bytes, or
        empty content. Wired through every trust boundary: engine
        (`copy_file` / `copy_tree` / `move_file` / `move_tree`),
        Tauri commands (`enqueue` in `start_copy` / `start_move`),
        and CLI (`dispatch_enqueue` for `--enqueue` from shell
        extensions and scripted callers). Typed
        `CopyErrorKind::PathEscape` with stable `err-path-escape`
        Fluent key in all 18 locales (English source + 17 MT-flagged
        drafts; total key count 348). Smoke test
        `tests/smoke/phase_17_security.rs` (6 cases) crafts the exact
        `foo/../../../etc/passwd` payload the Phase 17 prompt names
        and asserts rejection at the helper, engine entry, absolute-
        prefix variant, tree entry, source-side symmetry, and
        locale-key resolution. `docs/SECURITY.md` updated with the
        shipped guard's threat model.
  - [x] **17b — Dependency + supply-chain audit.** `cargo-audit`
        + `cargo-vet` jobs in `.github/workflows/ci.yml`; the
        audit step's `--ignore` list mirrors `deny.toml`'s
        `[advisories] ignore` block (smoke test
        `phase_17b_supply_chain` walks deny.toml and asserts the
        two stay in lockstep). `supply-chain/config.toml` carries
        the Mozilla / Google / Embark / Bytecode Alliance / Zcash
        trust imports.
  - [x] **17c — Symlink-race / TOCTOU hardening.** Engine source-
        side `open_src_with_retry` now sets `O_NOFOLLOW` on Unix
        and `FILE_FLAG_OPEN_REPARSE_POINT` on Windows via the new
        `safety::no_follow_open_flags` helper. New
        `safety::is_no_follow_rejection` classifier lets callers
        distinguish a TOCTOU rejection from an unrelated I/O
        failure. Smoke test `phase_17c_symlink_race` covers the
        per-OS flag values + the engine race regression on Unix.
  - [x] **17d — Privilege separation (`freally-helper` binary).**
        Real cross-platform escalation shipped (2026-06-28). New
        `freally-platform::secure_pipe` creates a DACL-restricted named
        pipe (current-user + `BUILTIN\Administrators` only); the
        `freally-helper` binary gained `--pipe` / `--socket` mode (still
        `#![forbid(unsafe_code)]` + tokio-free); the caller-side spawner
        lives in `apps/freally-ui/src-tauri/src/elevate.rs` —
        `elevated_retry` opens the pipe, spawns the helper via the OS
        consent flow (Windows `Start-Process -Verb RunAs` through an
        absolute powershell, Linux `pkexec`/`sudo`, macOS `osascript … with
        administrator privileges`), and drives the
        `Hello → GrantCapabilities([ElevatedRetry]) → ElevatedRetry →
        Shutdown` handshake. `retry_elevated` now runs two-tier: in-process
        at the unprivileged token first, escalate ONLY on
        `err-permission-denied`. Non-elevated handshake smoke
        `tests/smoke/phase_17d_spawn.rs` (`--features spawn-tests`, wired
        into CI) covers the wire path. The DACL + the parent-is-server /
        helper-is-client design were `/security-review`-cleared (no ≥8
        findings). **VERIFIED LIVE 2026-06-28** via a feature-gated
        `ct_elevate_probe` harness (`docs/MANUAL-UAC-TEST.md`) that drove
        the real Windows flow end-to-end: *Consent* → `ElevatedRetryOk`
        (SHA-256 byte-identical copy), *Cancel* → `retry-elevated-unavailable`
        (~30 s, no hang). macOS `SUN_LEN` socket-path fix landed — bind the
        unix socket under `$XDG_RUNTIME_DIR` (else `/tmp`) + 0600, no
        intermediate dir; the prior 0700 dir was dropped to fit macOS's
        ~104-byte `sun_path` limit (post-review — the 256-bit random
        basename is the moat). Remaining sub-threshold: the macOS
        `osascript` arg escaping could be hardened (trusted input only).
  - [x] **17e — IPC argument audit + canonicalisation.** New
        `apps/freally-ui/src-tauri/src/ipc_safety.rs` module ships
        the typed `IpcError` enum + `validate_ipc_path` /
        `validate_ipc_paths` / `validate_ipc_path_ref` helpers.
        Every path-typed `#[tauri::command]` in `commands.rs`
        routes through the gate; smoke test
        `phase_17e_ipc_audit` walks the file and trips the build
        if a new command lands without the gate. New Fluent key
        `err-path-invalid-encoding` across all 18 locales.
  - [x] **17f — Logging & content-scrubbing audit.**
        `freally-audit::AuditLayer` now drops fields named
        `body` / `bytes` / `chunk` / `password` / `passphrase` /
        `secret` / `token` / `api_key` before they reach the
        sink. `freally-hash::sidecar` validates every entry's
        relative path before write — absolute / `..`-laden paths
        fail with `InvalidInput`. `eprintln!` in `commands.rs`
        no longer prints user paths (`tracing::debug!` instead).
  - [x] **17g — Binary hardening flags.** Workspace
        `[profile.release]` upgraded `lto = "thin"` → `lto = "fat"`.
        New `crates/freally-cli/build.rs` and the existing
        `apps/freally-ui/src-tauri/build.rs` emit
        `-Wl,-z,relro -Wl,-z,now -Wl,-z,noexecstack` on Linux
        targets. Windows `/guard:cf` stays automatic on MSVC;
        macOS arm64 PAC + BTI stay automatic on the Apple linker.
  - [x] **17h — `/security-review` skill pass.** Run 2026-06-28 over
        the 17d+13c diff (the privilege-escalation core): **no findings
        at ≥8 confidence** — DACL, spawn, capability handshake, and the
        no-follow elevated copy all sound; the parent-is-server /
        helper-is-client design holds. A broader whole-workspace audit
        can be re-run on demand; this pass cleared the new privilege
        boundary before it shipped.
- [ ] **Phase 17.5 — The Freally family look: the Blender-rendered
      controls, five skins in light and dark, interface sounds and the
      dark title bar.** *Inserted 2026-10-01 at Mike's instruction,
      before the `v1.0.0` release work of Phase 18 — its own phase, not
      a sub-phase of Phase 17.* Mike, 2026-10-01: *"i want the
      buttons/skins/etc. to be universal to my apps, just like 'Freally
      MIDI Master', 'Freally Unloop', 'Freally Flipcopy' and 'Freally
      Wavelyne' will have so that way my products are all aligned
      properly"*, *"so put that in all the other roadmaps please"* and
      *"before v1.0.0"*. **Goal:** File Manager looks, presses and
      sounds like the rest of the Freally family. Its command buttons,
      switches and any slider or knob are the Blender-rendered hardware
      set; five skins sit beside the themes, each in light and dark,
      plus *Plain*; every modal and drawer makes the family's short
      interface sound, exactly as long as its animation; and the title
      bar is dark in dark mode, with no title.
      `Freally-File-Manager-Feature-Roadmap.md` tracks it as Phase 8.5,
      Build 11.5 · `v0.31.0` (FFM-L01–L08), the last rung before
      `v1.0.0`; the `git tag v1.0.0` that Phase 18 leaves to the owner
      waits for it.
      **One set, eight apps — made once, never forked.** The art and
      the sounds are made **once**, in the Freally playbook
      (`C:\Users\miken\Desktop\Havoc Software\Freally\`, the Blender
      scenes and their renders in its `blender/` folder), and **all
      eight Freally apps** — Flipcopy, MIDI Master, Wavelyne, Unloop,
      Sourcerer, Teleprompt, File Manager and Capture — ship **the same
      files to the same specs**, each app's copy held byte for byte to
      the playbook's manifests by a gate, so the products stay aligned.
      Freally Flipcopy specified the design (its TASK-082A sounds,
      TASK-083I hardware set, TASK-083S skins and TASK-083W title bar);
      Freally MIDI Master (Phase 6.5, TASK-222–229), Freally Wavelyne
      (Phase 10.5, TASK-203–210) and Freally Unloop (Phase 5.5,
      TASK-089A–G) carry the same phase, and **whoever reaches it first
      makes the shared files**. Freally Wavelyne's mixer is the style
      the hardware set is designed from. ⛔ Not here: the instrument
      library the audio apps share, and the mixer's meters — both
      audio-only. ⚠ Every skin and control is Freally's own design,
      never another product's trade dress. Playbook guides:
      `README.md`, `01`, `09` (sound effects), `10` (buttons and
      switches), `11` (faders and sliders), `18`.
  - [x] **17.5a — The rules, written first.** `docs/DEVELOPER_GUIDE.md`
        and the Build-Prompts Guide's standing rules gain themes ×
        skins: Theme — System (today's behaviour and the default:
        follow the OS), Dark, Light; Skin — *Plain* (no chassis) plus
        the five, each in both; the choice per machine; the tokens each
        skin sets (today's `App.svelte` token blocks become one per
        theme × skin); Windows high-contrast / `forced-colors` still
        wins over every skin (Phase 5's rule). Three questions go to
        Mike before 17.5c starts: the skin names (the family's working
        names: *Brushed Steel, Black Anodized, Copper, Carbon Fibre,
        Walnut & Brass*), the sound for each event, and whether the
        mobile companion (Phase 37) and the browser recovery UI
        (Phase 39) take the look too. His answers are quoted here when
        the phase closes.
        ⏳ **2026-11-16: the rules are written** (`docs/DEVELOPER_GUIDE.md`
        § 13: the kits, the shared sets, themes, the cursor, the toggles,
        the display, the moves and sounds, the title bar, the app leg).
        **The three questions are open, for the owner**; 17.5c and 17.5d
        wait for his answers and for the playbook's skins scene.
        ✅ **Answered 2026-11-18** (the owner, choosing in the session):
        the skins keep the working names (*"Keep working names"*:
        Brushed Steel, Black Anodized, Copper, Carbon Fibre, Walnut &
        Brass, plus *Plain*); the mobile companion and the browser
        recovery page take the family look too (*"Yes, both"*); the sound
        for each event stays the playbook's mapping (17.5e, the same in
        every app), judged by his ear in the guided pass (a *needs you
        listening* row). This closeout's version: **v1.1.0** (*"v1.1.0"*),
        the RC mark run before its tag. ✅ **Done 2026-11-18:** the rules in
        `docs/DEVELOPER_GUIDE.md` § 13, his three answers quoted here.
  - [ ] **17.5b — The shared scenes and sounds: adopted byte for byte,
        never a second set.** Check first: if the playbook's `blender/`
        already holds `fader.py` (the hardware set), `skins.py` and
        `ui_sfx.py`, with the one timing table
        (`Freally/ui-kit/src/fx/motion.json`), their renders and sounds
        and a `manifest.json` per set — made by Flipcopy's
        TASK-083I/083S/082A, MIDI Master's TASK-223 or Wavelyne's
        TASK-204 — tick this with the playbook commit named and adopt.
        ⛔ If none has when this phase starts, File Manager makes them
        first, **exactly** as MIDI Master's TASK-223 specifies, in the
        playbook, for all eight apps — never a File-Manager-only set.
        File Manager also needs a **switch** (playbook `10` § 2) and a
        **slider** (`11` § 1): if the set lacks either, it is added to
        the playbook's scene **once**, for every app, as a pure
        addition. `xtask family-art` copies the sets into
        `apps/freally-ui/public/ui/{fader,skins,sfx}/` (the same names
        as every other app's), and `xtask family-art --check` holds
        them to the manifests byte for byte — against the committed
        manifests on every machine, and against the playbook too on a
        machine that has it, saying so when it is absent rather than
        passing in silence. Watched red by changing one byte of one
        render. The renders are the owner's property; Blender is a
        build tool and never ships.
        ⏳ **2026-11-16, commit `73e61cb`: the hardware set and the sounds
        adopted.** The playbook already had `fader.py` (the hardware set,
        meters included) and `ui_sfx.py` with `motion.json`, so nothing
        was made here. `apps/freally-ui/scripts/family-art.mjs` (a Node
        script beside the kits' gates, in place of `xtask family-art`)
        copies them to `public/ui/fader/`, `public/ui/sfx/ui/` and
        `src/fx/motion.json`. `--check` runs in `ci-local` and was watched
        red on one byte of one sound. ⚠ Open: the playbook has no
        `skins.py`, so the skins set is not here, and 17.5d waits for it.
  - [ ] **17.5c — The hardware set in File Manager: one `Button`, one
        `Switch`, one `Slider`, one `Knob`.** New
        `apps/freally-ui/src/lib/components/controls/`, drawing the
        renders for the active theme and skin at 1× and 2× (crisp at
        every `devicePixelRatio`). **Command buttons** — Add files, Add
        folders, Import list, Pause all, Resume all, Cancel all, the
        drop-staging dialog's Copy and Move, every modal's actions —
        play the **pressed sequence** on press and release (the cap
        travels down, its shadow tightens, a short light ring blooms
        from where it was struck); reduced motion keeps the press and
        drops the bloom; every one stays a real `<button>` with its
        focus ring, keys and accessible name (FFM-M22 holds). **Every
        on/off setting** is the rendered switch over a native checkbox
        (`role="switch"`), its state still in the accessibility tree.
        **Sliders and knobs:** File Manager has none today; any that
        lands, in this phase or later, is the shared render through the
        one component (a knob keeps MIDI Master's behaviour: drag,
        fine-drag, wheel, double-click to default, keys), never a
        second style. Values, labels and progress are drawn live over
        the renders, never baked in; the progress ring and bars
        (Phase 5) keep their drawing and take the skin's tokens.
        ⏳ **2026-11-18: built.** Freally Sourcerer's Svelte port of the key
        (`controls/HardButton.svelte`, `controls/art.ts`: the three slices, the
        press down and back, reduced motion's cap without the bloom) and the
        switch drawn over a native checkbox (`input.hw-switch` with
        `role="switch"`, `src/styles/controls.css`: the rendered track on or
        off, the knob over its shadow), every layer `--hw-art-*` by theme from
        `public/ui/fader/`. On the keys: the header's Add files, Add folders,
        Import list (sized to their labels, icons only in a narrow window), the
        Settings bar (Restore Defaults, OK, Cancel, Apply) and the drop dialog's
        Cancel and Start. The switch: every on/off setting (Settings, Mobile,
        Forensic, a schedule's "run when available", a plugin's on/off; 54 in
        all); the job's Options tab stays TeraCopy's checklist. `toggles.css`
        leaves `.hw-switch` to its art. `tests/unit/controls.test.ts` (6: the
        layers in both themes, one render on two grounds, the press's rows, the
        toggles' rule, every on/off setting a switch, the keys); the app leg's
        `@look.controls`. Pictures: `look samples\hardware-*` (the before is
        `toggles-after-*` and `window-*-running` of 2026-11-17). ⚠ Open: the
        owner's look at them; the pause/resume/cancel icons stay round icons.
  - [ ] **17.5d — Five skins beside the themes; Settings →
        Appearance.** Each skin's raised chassis (bezel, panel
        material, edges catching the light) is nine-sliced to the
        window — the main window at every size from its 960 × 420
        minimum, and the tray Drop Stack (`dropstack.html`) — and never
        distorts; each skin sets its tokens (ground, surfaces, the
        accent only where its contrast holds), so components still
        style against the tokens alone, and the modal backdrop blur
        (2026-07-19) dims onto the active ground. `theme.ts` grows from
        following the OS to a choice. **Settings → Appearance** (a new
        tab): Theme (System, Dark, Light) and Skin (*Plain* plus the
        five), each previewed as a swatch from its own art, switched
        live with no reload and no flash of the other ground, kept per
        machine in `freally-settings` (`AppearanceSettings`; in
        portable mode, beside the binary with the rest — FFM-M21); an
        unknown value loads System and *Plain*. A test holds every
        text-on-surface pair to WCAG AA in every theme × skin. New
        Fluent keys in all 18 locales (EN authoritative, MT drafts
        flagged `# MT`); `xtask i18n-lint` passes.
  - [ ] **17.5e — Interface sounds** (the playbook's `ui_sfx.py` set,
        byte for byte): every modal opening and closing (Settings, the
        drop-staging dialog, the collision and conflict modals, the
        hash inspector, preflight, restore, the repository wizard and
        the rest) and every drawer shown and hidden (History, Totals,
        Library, Sync, the Task Center, the error log, the details
        drawer). File Manager has no pop-out panels, so the pop-out and
        pop-in sounds ship with the set and are not played. **Each is
        exactly as long as its animation:** the durations come from
        `apps/freally-ui/src/fx/motion.json` — the playbook's timing
        table, copied and held byte for byte — which the modals' and
        drawers' Svelte transitions read too, and a test holds every
        WAV to its move within 5 ms (watched red by changing one
        duration alone). Reduced motion has no move, so the short tick
        plays instead; only the switch silences them. **On by
        default**, with their own switch and volume in Settings →
        Appearance, kept per machine. Played through one Web Audio
        graph in the webview, decoded before they are needed, never an
        `<audio>` element; bundled with the app, so no network. The
        CLI, `freally serve`, the shell extensions and the helper have
        no window and play nothing; a sound never delays a job.
        ⏳ **2026-11-16, commit `7505af1`: built.** 21 dialogs and 8 drawers
        move by `motion.json` (`src/lib/fx/`). Each move plays its sound
        through one Web Audio graph, decoded at the first touch, each
        within 5 ms of its move (`tests/unit/sounds.test.ts`). Reduced
        motion plays the tick. The switch and volume are in Settings →
        General (Appearance waits for 17.5d), stored per machine in
        freally-settings. ⚠ Open: heard by the owner (a *needs you
        listening* row), and the app leg's `@look.sounds` spec.
  - [ ] **17.5f — The title bar: dark in dark mode, no title.** The
        main window keeps its native frame and follows the theme:
        Tauri's window theme is set from the active one (System follows
        the OS), and on Windows 11 the caption is painted the active
        skin's ground in dark mode (`DwmSetWindowAttribute`,
        `DWMWA_CAPTION_COLOR` — Flipcopy's TASK-083W design, built in
        File Manager's own Tauri shell, since the shared
        `nih-plug-webview` adapter serves only the plugin apps),
        re-applied live on any theme or skin change; light in light
        mode. **No title in the caption:** the window keeps its title
        for the taskbar and Alt-Tab but does not draw it (Windows:
        `SetWindowThemeAttribute` with `WTNCA_NODRAWCAPTION`; macOS:
        `hiddenTitle`), because in the family the **turning wordmark**
        is the title. File Manager has none yet, so the Header takes
        the family's: Freally MIDI Master's
        `src/components/layout/Wordmark.tsx`, ported to Svelte number
        for number as Wavelyne and Flipcopy ported it (the depth, the
        colours, the version in every layer, the turn, its timing and
        the reduced-motion pose), held by a test. The tray Drop Stack
        follows the same rule. Linux gets what GTK honours (the dark
        preference), with a `Live-To-Do-List.md` row for what cannot be
        forced. Verify: the caption sampled off the screen in dark and
        light on Windows.
        ⏳ **2026-11-16, commit `7505af1`: built.** `caption_set`
        (`src-tauri/src/caption.rs`) sets the window's theme and paints the
        caption in the ground (`DWMWA_CAPTION_COLOR`), with no title drawn
        (`WTNCA_NODRAWCAPTION`; macOS `hiddenTitle`). It is called whenever
        the theme applies. `Wordmark.svelte`, MIDI Master's ported number
        for number, is the header's title (`tests/unit/wordmark.test.ts`).
        Found on the way: Settings → Theme was never applied (fixed,
        `tests/unit/theme.test.ts`). ⚠ Open: the caption sampled off the
        screen in both themes (a *needs you watching* row until the app
        leg reads the screen).
  - [ ] **17.5g — Every theme × skin seen.** The Playwright visual
        smoke (`apps/freally-ui/e2e/`, the mocked IPC) screenshots the
        main window, every modal and drawer, Settings → Appearance and
        a pressed button in every theme × skin at DPR 1 and 2 —
        **looked at**; all 18 locales; reduced motion; RTL (Arabic);
        the docs site's screenshots retaken where the look changed
        (owner-made material only). `Live-To-Do-List.md` gains the rows
        Playwright cannot reach: the sounds listened to, the caption on
        each OS.
  - [x] **17.5i — The fleet cursor: a ring and its dot, from `Freally
        Bugs/cursor-kit`** (owner, 2026-10-23; *THE FLEET CURSOR* above,
        his words). `node "Freally Bugs/cursor-kit/sync-kit.mjs"
        apps/freally-ui` writes `apps/freally-ui/src/cursor-kit/` and
        `apps/freally-ui/scripts/check-cursor-kit.mjs`; it is mounted
        once at the UI's entry (`mountCursor({ reducedMotion })` and
        `cursor-kit/cursor.css`), outside anything scaled; the gate runs
        in `ci:local` and `ci:linux`; the copy is held byte for byte
        (`.gitattributes`, the lint and format ignores); screenshots and
        the showcase keep it out, as the kit's README says and exactly
        as Freally Flipcopy did. ⛔ Only the arrow and the hand are
        replaced: every cursor File Manager asks for that means
        something (a column or pane resize, a drag's grab, a crosshair,
        the text cursor in the rename field) stays the system's, pinned
        by a test over the UI's own stylesheets. ⛔ Kit `035d0c667378`
        or later, so the system's arrow and hand never show, not even
        for a frame (*Never the system's arrow or hand* above): mount it
        at the entry before the first render, and ask for the arrow and
        the hand in stylesheets, never in an inline style. Feature roadmap:
        FFM-L09.
        ✅ **Done 2026-11-16, commit `7089967`** (pushed, `[skip ci]`).
        Kit `035d0c667378` in `apps/freally-ui/src/cursor-kit/`, gate
        `scripts/check-cursor-kit.mjs`; mounted in both windows
        (`main.ts`, `dropstack-main.ts`) before the first render; its
        ink the UI kit's `--color-primary-ink`, so the UI kit's tokens
        (`69dbced86c7e`, `src/ui-kit/`, gate `scripts/check-ui-kit.mjs`)
        came in with it, loaded first and named by `data-theme` before
        anything is drawn (the app's own colours do not wear them yet:
        17.5d). The one inline hand (the Library drawer's repository
        switch) moved into its stylesheet. Tests:
        `tests/unit/cursor.test.ts` (18, watched failing first on the
        unmounted entries and the inline hand), `e2e/cursor.spec.ts`
        (a real pointer, dark and light, green). `ci-local.mjs` runs
        both gates and now the unit tests. Pictures:
        `Desktop\Freally File Manager - look samples\cursor-*.png`.
        ⚠ Open for 17.5k: the app leg's `@look.cursor` spec and its
        coverage-list entry, when the app leg exists.
  - [x] **17.5j — Toggles under the pointer: gray, white, green**
        (owner, 2026-10-23; *TOGGLES UNDER THE POINTER* above, his words). Off:
        gray. Off under the pointer: white. On: Freally green, under
        the pointer or not. Every on rule outranks every hover rule that
        reaches it (its own `:hover` selector), pinned by a test over
        the UI's own stylesheets, exactly as Freally Flipcopy's
        `src/styles/toggles.test.ts` does. Feature roadmap: FFM-L10.
        ✅ **Done 2026-11-16, commit `4d4eec0`** (pushed). Every checkbox
        and radio (`src/styles/toggles.css`, drawn by the page so the
        looks match in every webview), the queue tabs, the Library's and
        Settings' tabs, the repository wizard's segment and the activity
        fold. `tests/unit/toggles.test.ts` (6, watched red on all five
        looks). Pictures: `look samples\toggles-{before,after}-*.png`
        (`e2e/look-toggles.spec.ts`, `TOGGLE_SHOTS=<label>`). ⚠ Open for
        17.5k: the app leg's `@look.toggles` spec and its coverage entry.
  - [ ] **17.5k — THE RELEASE APP, END TO END: the release app driven
        through every feature, with benchmarks** (owner, 2026-10-24:
        *"ensure that all apps across the entire "Havoc Software"
        folder fleet have the same test where it runs the release
        version of the app and tests every single feature it can and
        does any benchmarks if it needs to e2e to ensure that the app
        works in every aspect"*; *"i want to ensure that the e2e test
        adds any and every new feature to its e2e tests and does the
        e2e tests in each closeout to test any and all features across
        the entire app workspace"*). `pnpm --dir apps/freally-ui
        test:e2e:app` (`scripts/e2e-app.mjs`), the app leg beside the
        mocked-IPC visual smoke: it builds the **release** app (`pnpm
        tauri build`, the real IPC, never the mock), starts it on a
        scratch profile over fixture trees (never the user's own files,
        history or settings), and drives the real window over WebView2's
        CDP, as Freally Flipcopy's `scripts/e2e-app.mjs` does (Freally
        Takelight's is the second). **Every feature, a spec each**
        (`apps/freally-ui/e2e/app/`): copy and move with every verify
        algorithm, the queue (pause, resume, cancel), drop staging and
        the tray Drop Stack, conflicts and collision policies, resume
        after a kill, undo, preflight, hashing and reports, history,
        search and CSV export, shred, sync and the live mirror,
        bandwidth shaping, scheduling, portable mode, every later
        build's features as they land, Settings and Settings →
        Appearance, the 18 locales and RTL, every theme × skin; a
        coverage list that fails on any feature with no spec.
        **Benchmarks, each against a threshold:** copy and verify
        throughput against `xtask bench-ci`'s committed baseline, a
        10 000-file job with the UI staying responsive, start-up to the
        first frame. ⛔ From this step on, every step that adds or
        changes a feature adds or updates that feature's app-leg spec
        (and its benchmark, where speed matters) and its coverage-list
        entry in the same step, and is not ticked without them. ⛔
        Every closeout runs the whole app leg as its own step, owner's
        word or not: every feature of the entire app, never only the
        phase's new ones. Off Windows it prints SKIPPED with why, never
        a silent pass. Feature roadmap: FFM-L11.
        ⏳ **2026-11-16: the leg runs.** `pnpm test:e2e:app`
        (`scripts/e2e-app.mjs`, `playwright.app.config.ts`, `e2e/app/`). It
        builds the release app (or `--no-build`) and lays out seeded
        fixture trees. It starts a `--portable` copy with WebView2's
        DevTools port and its profile in a scratch folder, then runs the
        specs one at a time and checks `coverage.json` against the run.
        **The fixture** (`e2e/app/fixtures.ts`) answers every OS dialog at
        the IPC level, `http://ipc.localhost/plugin:dialog|*`, over CDP and
        never lets one reach the desktop. The page's own
        `__TAURI_INTERNALS__.invoke` is read-only, so wrapping it let a real
        folder picker open in the first run. **The guard** reads every
        bridge call and every `Tauri-Response: error` off the network, plus
        console errors, uncaught exceptions, unhandled rejections, error
        toasts and the app's own recorded crash (`bug_report_context`).
        **The inventory** fails the run on any header or footer control no
        test worked. **37 features** (licence, when-done, copy, move, add,
        import list, queue controls, the job menu, activity, the History
        drawer's six flows and its clear, Totals, the hash inspector,
        re-verify, salvage, tasks, error log, sync, library, more apps,
        Settings' tabs, its sweep and its language, the cursor, the toggles,
        the display, the sounds, the caption, the many-file benchmark).
        `check-app-coverage.mjs` reads every command `lib.rs` registers
        (273). Each is driven by a feature, or named in `notDriven`: a
        reason starting `never:` (a Live-To-Do row), or a hole, counted on
        every run. **Found by the first runs and fixed** (`d6b893f`): seven
        unawaited confirmations, Settings wiping the mobile identity, new
        jobs hidden on an empty queue tab. Settings → Theme never applying
        was found and fixed too (`7505af1`). ✅ **2026-11-18: no holes
        left** — every bridge command driven by a spec on the release app
        (230 after build 4's leg) or carrying its reason in `notDriven` (41:
        what only the owner's hands, a second drive or elevation reach, each
        with its `Live-To-Do` row). ⏳ Left: a whole leg green on the final
        build. (Was open: the holes in
        `notDriven`, closed feature by feature; the drawers' deeper flows
        (a sync pair run, a repository made and backed up, mobile pairing,
        scheduling, plugins, the server, profiles, favourites, collab).)
        **Runs (2026-11-17):** best 33 of 36 green in 161 s on the
        installer build (01:53): inventory 15/15, benchmark 997 files/s
        (floor 400), sweep 68 controls with 2 known holes. Open reds:
        `@history.clear` (the purge toast never seen, twice; the leg now
        keeps a picture on failure), and `@job.menu` / `@job.checksums`
        (timing and reconnect fixes in `e35e74d`, not yet re-run).
        Run of 02:22 (28 of 36, beside another session's build): Pause
        landed, Resume needed the same wait (fixed in the commit after
        `e35e74d`); `@history.clear` still red. Its screenshot shows the
        drawer open and Purge enabled, but no toast: read
        `history_purge`'s reply in the next run.
        Run of 03:45 on the rebuilt installer build (32 of 37; the lamp
        and the sounds move green): the two reds were app bugs, both
        fixed with tests watched red first.
        - `@history.clear`: `history_purge(30)` answered 3, not 0. Seven
          writers recorded jobs with a start of 0 (1970), so the purge
          deleted fresh rows. Fixed in `0199d14` (`record_start` stamps
          the clock; old rows repaired on open).
        - `@job.menu`: the queue said paused, the row said Running. The
          page heard of a pause only from the engine's chunk loop. Fixed
          in `3503fb5` (each queue's own `JobPaused`/`JobResumed`
          forwarded for every queue).
        `@activity.list` and `@job.checksums` were the job.menu's
        cascade (a job left running locks the activity sort).
        Runs of 04:30 and 04:36 on the build with both fixes (35 of 37
        each, 2.9 min on an idle machine): `@history.clear` green, then
        `@job.menu` green once Cancel was worked on a paused job (the
        Slow tree copies whole in seconds when the machine is idle).
        `@job.checksums` was matching the import list's
        `trees/Photos/…` rows; rows are now found by their own name
        (`1b50fc4`). A partial re-run now keeps `10-when-done` (a fresh
        profile's Exit default closed the app after its first copy;
        `6e6226b`). Next: the re-run of 20-copy, 25-header and 26-job-menu.
        The re-runs of 04:49–05:02 found a third app bug: the bandwidth
        cap (Settings → bandwidth) held nothing for a local copy. Every
        file took the fast-copy hook (reflink / CopyFileExW), which never
        asks the shaping bucket. Fixed in `679af26`: `ShapeSink::is_limiting`,
        and the engine skips the fast path while a cap limits
        (`crates/freally-core/tests/shape_cap.rs`). `@job.menu` now runs
        under the app's own 2 MiB/s cap (`91d49b8`), so its menus never
        race the job's end.
        **State at 05:42 (2026-11-17), release build of 05:31 with all
        three fixes:** full run 05:33 34 of 37 in 190 s (the bench 1 415
        files/s, floor 400; the settings sweep 68 controls). Its three
        reds were History specs taking the job menu's new Checksum row
        for the copy's (`4365d71`). Re-run of copy, move, job menu and
        history: 12 of 12 in 84 s. So every one of the 36 features has
        passed on this build. Still open in 17.5k: the 202 bridge
        commands no spec drives yet (`check-app-coverage`'s holes).
        Commands: 62 of 281 driven; 202 holes named in `notDriven`.
        **The drawers' deeper flows (2026-11-17, morning).** Fifteen more
        features, 51 in all: `35-history-actions` (Undo of a move with
        Ctrl+Z and from the row; Re-run), `36-conflicts` (Export plan,
        then the conflict dialog: overwrite, skip, keep both, an
        extension rule, all remaining, the quick hash, a conflict profile
        saved), `37-failures` (an unreadable file via `icacls /deny`:
        Retry, Skip, the Error log exported and cleared, Export failed,
        Elevate all's ledger answered No, Retry failed), `38-content-
        collisions` (FFM-M06), `39-sidecar` (a `sha256sum` file dropped
        back: OK, then a mismatch and a missing file), `40-footer-tools`
        (the hash inspector's compare and pair verdicts, a folder; the
        re-verify's drift cases), `46-sync` (a pair added, run, live
        mirror, removed), `47-library` (a repository made, backed up
        twice, every Live action, snapshots edited, pinned, compared,
        restored, pruned, forgotten; the access keys), `55-settings-flows`
        (favorites and recent pairs, profiles, the server on loopback,
        the audit log, Reset to defaults). Eighteen commands no test can
        reach moved to `never:` (the PeerJS broker, the update server, the
        bug report's sending, WinFsp mounts, Task Scheduler, the
        clipboard, a drag into Explorer), each a Live-To-Do row.
        The first run of the new specs (07:21, the 05:31 build: 7 of 14)
        found six app bugs, each fixed with a test watched red first:
        - a folder moved within a drive is one rename, and the engine
          reported 0 files: no history rows, so Undo offered "0 of 0" and
          the row said 0 files (`move_ops.rs`
          `a_renamed_tree_reports_every_file_it_moved`);
        - Re-run joined the source's name twice and landed one folder too
          deep (`build3_commands.rs` `a_rerun_lands_where_the_first_run_did`);
        - nothing recorded a recent pair, so Settings → Favorites' Recent
          pairs was always empty (`a_started_batch_records_its_pairs_…`);
        - Settings kept its first copy and saved it back over changes
          made elsewhere (the leg's `@settings.server`);
        - the toasts (z-index 80) were drawn under every drawer and
          dialog, and the repository wizard and the Task center under the
          Library drawer that opens them (`tests/unit/stacking.test.ts`).
        **For the RC mark's wiring check (17.5m, part 3)**, found on the
        way: no control calls `pause_sync` / `resume_sync` (the Sync
        drawer has Run and Cancel only), `list_conflict_profiles` /
        `set_active_conflict_profile` / `delete_conflict_profile` (a
        conflict profile can be saved from the conflict dialog but never
        listed, made active or deleted, so a saved one never applies),
        `validate_schedule_spec`, the `scan_*` five, `recovery_*`,
        `audit_status` / `audit_verify_file`, `crypt_status`,
        `collab_encrypt` / `collab_decrypt`, `sync_engine_get` / `_set`,
        `prune_versions` / `select_versions_to_prune`, `merge_handoff`,
        `register_progress_channel`, `dropstack_toggle_window`; the sync
        conflict view's Keep left / right / both are disabled
        placeholders.
  - [ ] **17.5n — The new knobs: dark graphite with a green pointer,
        from the shared hardware set, when its first knob lands**
        (owner, 2026-10-31; ⛔ *THE NEW KNOBS* above, his words and
        answers). File Manager has no knob today (17.5c), so this knob
        comes in when its first knob lands, from the set, never its
        own. Files: `apps/freally-ui/public/ui/fader/` (the synced
        `knob_*` art and `hardware.json`), the one `Knob` in
        `apps/freally-ui/src/lib/components/controls/` and its
        stylesheet, a knob colour test, the app leg's knob spec in
        `apps/freally-ui/e2e/app/` and its coverage-list entry. Sync
        the knob rendered once in the shared hardware set (Freally
        Wavelyne's TASK-387D) with this app's `xtask family-art`
        (17.5b); never re-render or retouch it here. The value arc and
        every knob ring in Freally green (`--color-primary-ink`); the
        same dark knob in both themes. Verify: when its first knob
        lands, every knob inspected at its real size in both themes;
        the arc's colour pinned by a test; the app leg's knob spec in
        its coverage list.
        ⏳ **2026-11-18: not this phase's.** File Manager still has no knob
        (17.5c brought keys and switches, no slider or knob), so this waits
        for the phase that lands one; the 1.1.0 closeout does not wait on it.
  - [x] **17.5o — THE FLEET DISPLAY: every drawing lit, smooth and
        crisp, from `Freally Bugs/plot-kit`** (owner, 2026-11-16; ⛔ *THE
        FLEET DISPLAY* above, his words: *"ensure it looks as crisp and
        clean as this: …display-AFTER-dark"*). Sync the kit's `core/`,
        `plot.css` and `svelte/` into `apps/freally-ui/src/plot-kit/`
        with `apps/freally-ui/scripts/check-plot-kit.mjs` (the gate in
        `ci-local.mjs`; the copy held byte for byte: `.gitattributes`,
        the lint and format ignores). ⛔ Waits for the kit: never the pen
        copied by hand. Then one surface at a time, each with a
        red-first test, both themes, a before/after picture in
        `Desktop\Freally File Manager - look samples\`, one commit: the
        progress ring, the cumulative bar and the Task Center's and
        backup sources' bars, the Header's diagnostics sparkline, the
        Totals drawer's 30-day chart and kinds bar, the Library
        drawer's sparkline, the Sanitize tab's progress. Nothing drawn
        before the data arrives; colours from theme tokens only, a test
        bans written-out colours; the display's styles set no cursor
        and style no `aria-pressed`. Files:
        `apps/freally-ui/src/plot-kit/`, the components above,
        `apps/freally-ui/tests/unit/plot.test.ts`. Verify: the kit's
        gate green; each surface's unit test; the app leg's spec
        `@look.display` (every drawing photographed in each theme, on
        whole device pixels, nothing drawn with no data) and its
        coverage-list entry. Feature roadmap: FFM-L12.
        ✅ **Done 2026-11-16, commits `a280ab8` and `c4e0c98`** (pushed).
        Kit `fabe12902c5f` (core, css, svelte) in `src/plot-kit/`, gate
        `check-plot-kit.mjs` in `ci-local.mjs`. Every surface on the pen,
        each with its own red-first unit test: the Totals 30 days
        (`TotalsChart`, bars standing on a calibrated grid), the kinds
        (`KindsChart`, lying bars), the Header's throughput
        (`ThroughputSpark`, a small screen, a smooth line, the value now),
        the job and file rings (`CircularProgress` on `ringArc`, state
        inks from theme tokens), every progress bar (`ProgressRun`: the
        bottom strip, the Task Center, the backup sources, the sanitizer),
        the Library's growth (`GrowthChart`, laid out by time). Found on
        the way: no locale named the Verify kind (now in all 18), and the
        browser leg reused any dev server on 1420, so it could test
        another fleet app (now its own port, 1442). Pictures, both themes
        and 4× close-ups: `Desktop\Freally File Manager - look samples\`
        (`display-{before,after}-*.png`). ⚠ Open for 17.5k: the app leg's
        `@look.display` spec and its coverage entry.
  - [x] **17.5p — THE REAL HARDWARE: meters and every piece rendered
        art can make real, from the shared set** (owner, 2026-11-16; ⛔
        *THE REAL HARDWARE* above). ⛔ Waits for the pieces in
        `Freally/renders/hardware/`: never rendered or retouched here.
        Sync them with `xtask family-art` (17.5b); the screen glass and
        bezel round each drawing of 17.5o, a lamp for a job's state, a
        level ladder where the app shows a level; the data stays the
        engine's (layers the page lights, never a baked reading); a
        figure beside every level; both themes; a before/after picture
        of each surface. Verify: `xtask family-art --check`; the app
        leg's spec `@look.hardware` and its coverage-list entry. Feature
        roadmap: FFM-L13.
        ⏳ **2026-11-16: nothing in the set fits this app yet.** The
        set's meter pieces landed (`renders/hardware/*/meter_*`, the
        `meter` key of `hardware.json`: LED cells, bezel, glass), but
        they are a level ladder's, and File Manager shows no level or
        usage as a ladder (its drawings are rings, bars, a throughput
        line and charts, all on the plot kit since 17.5o; the Havoc
        Software session: "a progress bar stays the kit's"). The lamp in
        `renders/lamp/` is Freally Takelight's own booth lamp, a set
        apart. The Havoc Software session was told a general job-state
        lamp would fit here; this step waits for one in
        `renders/hardware/`. The switch, button and slider renders are
        17.5c's.
        ✅ **Done 2026-11-17, commit `e58ac49`.** The set gained a state
        lamp (`lamp_{off,on,warn,stop}.webp`, 8 px in a 10 px tile, 4×),
        synced by `family-art.mjs`. `StateLamp.svelte` lays the state's
        lit tile over the unlit lamp in each job row, beside the state's
        word: green while running or done, amber paused, red failed,
        unlit queued or cancelled. The state stays the engine's.
        `tests/unit/state-lamp.test.ts`; the app leg's `@look.hardware`.
        Pictures: `look samples\display-lamp-{before,after}-job-row-close-*`.
        The app shows no level as a ladder, so the meter pieces have no
        use here yet. The installers built 2026-11-17 01:3x predate the
        lamp; the next release build carries it.
  - [x] **17.5q — The app copies as fast as its benchmark says** (owner,
        2026-11-16; ⛔ *THE APP COPIES AS FAST AS ITS BENCHMARK SAYS*
        above: *"the benchmarks are lying on my machine"*). The history
        on a write-ahead log synced at checkpoints, its rows written in
        batches (`History::record_items`); the runner's per-file events
        gathered and sent a few times a second (`file-activity-batch`),
        progress and globals throttled, the last state always sent; the
        engine's own per-file cost in a tree measured and cut where it
        is waste. Each fix with a test or benchmark watched failing
        first. Files: `crates/freally-history/src/handle.rs`,
        `apps/freally-ui/src-tauri/src/runner.rs`,
        `apps/freally-ui/src/lib/stores.ts`, `docs/BENCHMARKS.md`.
        Verify: `cargo test -p freally-history`; the runner's
        many-file test; the app leg's benchmark `@bench.many-files`
        (the release app copying a tree of small files, held to a
        threshold against the bare engine on the same tree) and its
        coverage-list entry. Feature roadmap: FFM-L14.
        ✅ **Done 2026-11-16, commits `51d4406` and `33ff2a3`** (pushed).
        The app against robocopy on the owner's NVMe, the release app
        timed by its own history (`bench-app.mjs`, result
        `target/e2e-app/bench/result-final-2.json`): 10 000 × 4 KiB
        **6.57 s** (robocopy 10.71 s, 1.63×; before today 212.5 s);
        1 200 mixed **0.79 s** (robocopy 1.26 s, 1.59×; before 23.7 s);
        2 × 512 MiB **0.30 s** (robocopy 0.49 s, 1.63×). Found and fixed,
        each with a test watched failing first: the progress watcher's
        timer (twice), six volume lookups per file, the history's flush
        per row, four window messages per file, the sparse probe per
        file, the walker's 100 000-entry first chunk. Recorded in
        `COMPETITOR-TEST.md`. ⚠ Open for 17.5k: the app leg's
        `@bench.many-files` spec and its coverage entry, holding the
        app to a share of robocopy on every run (`bench-app.mjs
        --min-ratio`).
  - [x] **17.5r — History and activity rows keyed by file** (found
        2026-11-16 reading `runner.rs`). With several files copying at
        once the runner kept one "file in flight": a history row could
        be dropped, a verify digest written against another file (and
        printed on the copy certificate), the done tick flipped on the
        wrong row of the activity list, and a file's error cleared
        another file's slot. In-flight items keyed by source path;
        `CopyEvent::VerifyCompleted` carries its source. Verify: a
        runner test driving interleaved events, watched failing first;
        the app leg's `@copy.verify` reading each file's digest back
        from the history. Feature roadmap: FFM-L15.
        ✅ **Done 2026-11-16, commit `51d4406`.** `outbox::InFlight`
        keeps files by source path; `CopyEvent::VerifyCompleted` names
        its source; a progress tick goes on a row only when one file is
        in flight. Before: 3 874 history rows for 10 000 files; after:
        10 000 of 10 000 (the benchmark checks it every run). Tests:
        the in-flight ledger's four (`outbox.rs`). ⚠ The app leg's
        `@copy.verify` spec is 17.5k's.
  - [x] **17.5t — The forensic tab, wired (found 2026-11-16 by the app
        leg's settings sweep).** Settings → Forensic chain-of-custody is a
        Phase 43 placeholder in the shipped app. "Sign every new job by
        default" and "Show manifest after each completed job" live in the
        component and are forgotten on close. The TSA URL goes nowhere.
        Generate, Import and Export key only toast "staged". The
        `freally-provenance` crate exists, and the CLI signs
        (`freally provenance keygen`). Wire it: a `provenance` settings
        group (enable-by-default, show-after-job, tsa-url) through the
        DTO; `provenance_keygen` / `provenance_import_key` /
        `provenance_export_public_key` commands; the runner signing new
        jobs when enabled, and showing the manifest when asked; each with a
        test watched failing first, and the app leg's sweep then reading
        all three back (they are its `KNOWN_UNWIRED` until then). Feature
        roadmap: a new FFM-L entry.
        ⏳ **2026-11-18: wired.** `freally_settings::ProvenanceSettings`
        (enable-by-default, show-after-job, tsa-url) through the DTO and the
        Settings draft (OK / Apply / Cancel); `provenance_commands.rs`: the key
        kept beside the settings (`provenance-signing-key.pem`, owner-only),
        `provenance_key_status` / `_keygen` / `_import_key` /
        `_export_public_key`; the runner records every file of a copy or move
        (not under a transform) and writes the signed manifest beside the
        destination when it succeeds (`<dest>.freally-provenance.cbor`), shown
        by a toast when asked. The TSA URL is asked for real: the RFC 3161
        request (`freally-provenance/src/timestamp.rs`, a stub until now;
        SHA-256 of the signing bytes, a nonce, the answer's hash and nonce
        checked), and a TSA that fails costs the manifest its stamp, never the
        manifest (`finalize_to_path_unless_stamp_fails`). 7 keys × 18 locales;
        `provenance-action-staged` retired. Tests: `provenance_commands` (4),
        the sink's failed stamp, `timestamp` (5, and one by hand against
        freetsa.org); the app leg's `@settings.forensic` (56-forensic.spec.ts);
        the sweep's `KNOWN_UNWIRED` emptied. ✅ Proven on the release build:
        `@settings.forensic` green in build 4's app leg (2026-11-18 19:09).
  - [x] **17.5u — The locked crates' advisories (found 2026-11-17 by
        `cargo deny check advisories`).** The patch-level fixes are in:
        rustls 0.23.46, rustls-webpki 0.103.17, tokio 1.54.1, zstd
        0.13.5, zstd-safe 7.4.1, zstd-sys 2.1.3, webpki-roots and
        webpki-root-certs 1.0.12, ctutils 0.4.8, wasmtime 47.0.4. The
        resolver honours the workspace's `rust-version = 1.85`, so rustls
        needed `--precise`. Still open, each a major upgrade with its own
        tests: **wasmtime** (21 advisories; the plugin host) to 48.0.8 or
        49.0.5; **russh** (4) to 0.65; **libsqlite3-sys** (1, a C SQLite
        CVE) to 0.39, through rusqlite; **zip** (4) to 9; **suppaftp** (1)
        to 10; **crypto-bigint** (a pre-release 0.7 in the RustCrypto rc
        stack). Unmaintained, no safe upgrade: basic-toml, pin-utils,
        zbus_names, zvariant. Yanked: async-executor 1.14.0, chacha20
        0.10.0, clipboard-win 5.4.1, der 0.8.0. The RC mark's
        `/security-review` (17.5m part 2) takes these up if not done first.
        ⏳ **2026-11-18: upgraded.** The workspace's `rust-version` rose from
        1.85 to 1.97 (the pinned toolchain): held at 1.85, it kept the resolver
        on the old releases. wasmtime 50.0.2; russh 0.65.2 (the host-key check
        now takes a key or a certificate, held to the key; the server accepts a
        channel through its handle); rusqlite 0.43 → libsqlite3-sys 0.40;
        opendal 0.59.5 → suppaftp 10.0.2 (its HTTP transport and tokio executor
        named, the defaults off); Tauri 2.12.7 with the updater 2.14.1 → zip
        9.7.0 (the npm side 2.12 too, the CLI 2.12.5); crypto-bigint 0.7.11;
        the four yanked crates updated; pin-utils gone with opendal's old tree.
        ✅ **Done 2026-11-18:** `cargo deny check` clean (advisories, bans,
        licences, sources). 18 ignores the tree no longer needs removed (the GTK3
        bindings, async-std, fxhash, unic-*), five unmaintained crates with no
        safe upgrade recorded with why (basic-toml, chrono, zvariant, zbus_names,
        zvariant_derive), in `deny.toml`, `ci-local.mjs` and `ci.yml` alike. The
        ten upgraded crates' tests green (72 test binaries), the provenance
        crate's with `tsa` too. Found on the way and fixed: three launches of
        the copy handler's Unix side without the console hidden (the guard's
        `no_console_windows`), and the Explorer handler starting whatever
        program `AppPath` named (now only this app's own,
        `spawn::is_this_app`).
  - [x] **17.5s — The binary's own name (needs the owner's word).** Found
        2026-11-16 by the Freally Sourcerer session: both apps ship as
        `freally-ui.exe`. Tauri's NSIS installer finds and ends a running
        app by its binary name on install and upgrade, so installing
        either app ends the other's windows, and any tool that stops
        `freally-ui.exe` by name stops both. File Manager's own code
        kills only the PID it started. The fix is a distinct
        `mainBinaryName` (for example `freally-file-manager.exe`), but the
        name is in the installers, the shell extension's registration
        (`crates/freally-shellext/src/com.rs`, `consts.rs`), the autostart
        key and the broker's tests, and it changes what an upgrade
        replaces. So it waits for the owner's word, and lands with an
        upgrade test (the old binary removed, the shell verbs re-pointed).
        ✅ **The owner's word, 2026-11-18:** *"Rename it"*:
        `freally-file-manager.exe`. ✅ **Done 2026-11-18:** `mainBinaryName`,
        the Explorer handler's launcher, the installers' hooks (the NSIS hook
        ends and deletes the old `freally-ui.exe` by its install path, never
        by name), the Windows 11 package, the app leg and the scripts; held by
        `src-tauri/src/program_name_tests.rs` (not Sourcerer's name; the
        handler starts this program; the installers run it and remove the old
        one by path). The real update from 1.0.x over an installed copy (one
        UAC Yes) is a *needs you* row at the top of the Live-To-Do.
  - [x] **17.5v — SETTINGS: RESTORE DEFAULTS, OK, APPLY, CANCEL** (owner,
        2026-11-17: *"there should be an "OK", "Apply" and "Cancel" button
        for the settings just like Sourcerer, so it doesn't apply any
        settings unless you actually mean to change them"*; *"all my apps
        should have the "Restore Defaults" and "OK", "Apply" and "Cancel"
        buttons for their settings, so make that a fleet wide thing"*; the
        fleet rule in the global CLAUDE.md, Freally Sourcerer the
        reference). A bar at the foot of Settings: Restore Defaults on the
        left; OK, Cancel, Apply on the right. Nothing a control does is
        saved until Apply or OK; Apply is lit only while something changed;
        Escape, the ✕ and a click outside are Cancel; a theme or language
        shown while choosing goes back on Cancel; Restore Defaults fills the
        open tab as unsaved changes; a tab with unsaved changes has a dot.
        Actions (Start server, the audit log's test write and verify,
        pairing a phone) save only their own group; Reset to defaults and a
        profile loaded save at once and move what Cancel goes back to (the
        four holes Sourcerer's reference had, 2026-11-17, avoided).
        Files: `apps/freally-ui/src/lib/settings-draft.ts`,
        `src/lib/components/SettingsModal.svelte`, the `default_settings`
        command, `settings-ok` / `-apply` / `-restore-defaults` /
        `-unsaved-changes` in all 18 locales. Verify:
        `tests/unit/settings-draft.test.ts` (watched red first); the app
        leg's `@settings.bar` and its sweep, now holding every control to
        "not saved before Apply, saved by Apply". ✅ Proven 2026-11-21 on
        build 5's full app leg: `@settings.bar`, `@settings.tray-pins` and
        `@settings.drive-queues` green (`app-leg-full-20261121-1903.log`).
        The same day the owner found the switches out of line (a picture
        of Transfer): every switch of a tab now starts on one line, held
        by `@look.switch-column` (both legs), watched red on build 5 and
        green on build 6.
  - [x] **17.5w — EXPLORER'S ENTRIES WORK, THE APP OPEN OR CLOSED** (owner,
        2026-11-17: *"ensure that my list coming from "Windows Explorer"
        works right with the context menu on windows that it adds files
        when you copy and paste onto the desktop or in "Windows Explorer"
        using the context menu without my app being open with the registry
        entry that is needed for it"*; *"it should open up "Freally File
        Manager" and use it or use Windows to do the copying with an option
        to do so"*; never named after another product: *"i don't want my
        app to say "Teracopy Mode""*). Found broken four ways: no installer
        carried `freally_shellext.dll`; nothing registered the entries on
        install (only flipping the Settings switch did); the entries started
        `freally`, a name nothing installs; and a request made while the
        window loaded (every launch with the app closed) was sent before the
        page listened, so it was lost. Built:
        - the DLL staged by `xtask stage-helper` and shipped beside the app
          (`tauri.windows.conf.json`); the NSIS hooks write the entries after
          an install (`--register-shell`) and remove them before an
          uninstall (`--unregister-shell`), moving the DLL Explorer holds
          aside; the app re-checks them at every start (written only when
          something differs, Explorer told);
        - the entries find the app beside the DLL, never on PATH;
        - **Paste with Freally File Manager** on a folder, a drive, a
          folder's empty space and the desktop: a plain command verb, so
          Explorer starts the app itself; the app reads the clipboard's
          files and Explorer's Copy or Cut (a Cut pastes as a move);
        - the right-drag menu: **Copy here / Move here with Freally File
          Manager** beside Windows' own (`DropMenu`, `IShellExtInit` +
          `IContextMenu`);
        - requests wait in the app until the window takes them
          (`shell_take_pending`), at load and on each event: exactly once;
        - Settings → Shell → **Pastes from Explorer**: ask each time,
          Freally copy, system copy; the chooser's "Always do this" keeps it.
        Verify: `crates/freally-shellext` tests (the keys, the launcher, a
        real right-drag data object and menu), `cli::` and `clipboard`
        tests, `shell::` queue test; the app leg's `48-explorer.spec.ts`
        (`@shell.explorer-entries`, `@shell.paste-move`,
        `@shell.paste-always`, `@shell.paste-empty`) and the restart pass's
        `relaunch/05-paste-cold.spec.ts`. The MSI runs the same two flags
        (`windows/shell-entries.wxs`, deferred, as the user). A real
        install and right-drag in Explorer is a `Live-To-Do` row. ✅ Proven
        on the release build: `48-explorer.spec.ts` green in build 4's app
        leg (2026-11-18 19:09), `relaunch/05-paste-cold` green in its re-run
        (19:36); the shell extension's tests green the same day.
  - [x] **17.5x — THE DEFAULT COPY HANDLER: Freally takes over Explorer's own
        Ctrl+V and left-drag copies** (owner, 2026-11-17, choosing *"Also
        take over Ctrl+V and drag"*; *"or just use mine as the default
        copier/mover"*). Today's switch (`intercept_default_copy`) writes
        `HKCU\…\*\shell\copy\DelegateExecute`, which Explorer never reads for
        Ctrl+V or a drag: it does nothing useful and is replaced. Research
        the interception point on Windows 10/11, pick the least invasive one
        (per-user, reversible in one click, never able to crash or stall
        Explorer), build it behind the switch with Windows' own copy as the
        fallback, prove it on this machine. After 17.5w.
        ⏳ Built 2026-11-17 (owner: the chooser shows only *Windows Explorer*
        or *Freally File Manager* with their icons, in a small window of its
        own, never the app; the first start asks once, Freally as the
        default copy handler or ask every time; Settings after; Windows' own
        right-click Paste asks too):
        - **where:** Ctrl+V, the menu's Paste and a drop all end in the
          folder's drop target, which copies with the shell's
          `IFileOperation`; its method table is wrapped once per Explorer
          (`crates/freally-shellext/src/interceptor.rs`): a plain copy or
          move of files between folders on disk is handed to Freally
          (`--handoff`), everything else (a phone, a zip, the Recycle Bin,
          a copy into its own folder, a mixed operation, Freally not found)
          goes on to Windows. Panic-free (release aborts on panic); the DLL
          pins itself once the table points into it;
        - **in Explorer before the first paste:** the app's watcher
          (`explorer_hook.rs`) loads a stamped copy of the DLL into every
          Explorer process with a message hook, while the copy handler is
          Freally or ask; Explorer also loads it with our menus; the first
          start's answer turns on start-with-Windows;
        - **the choice:** written to `HKCU\Software\Freally\FileManager`
          (`CopyHandler`, `AppPath`), read by the handler at each paste;
        - **Windows Explorer chosen:** `windows_copy.rs` runs Windows' own
          `IFileOperation` (its progress window, its questions, its Undo).
        Verify: `crates/freally-shellext/tests/copy_handler.rs` (a real drop
        on a real folder, caught and handed over; left to Windows when the
        choice is Windows), `interceptor::tests` (the rule); the app leg's
        `48-explorer.spec.ts`, `licence.spec.ts` (`@shell.copy-handler-first-run`),
        `e2e/shell-requests.spec.ts` (the chooser window, the first start);
        **the Explorer pass** (`node scripts/explorer-pass.mjs`,
        `e2e/explorer/10-copy-handler.spec.ts`): the owner's scenario on the
        real Explorer, Ctrl+V, the desktop, a drag, Ask then Freally, Ask
        then Windows, the right-click Paste. Next: the Windows 11 top menu
        (a signed sparse package, as other copy tools ship).
        ✅ **Proven 2026-11-17:** the Explorer pass on the drop layer (17.5y)
        passed whole, 8 passed and 2 skipped in 2.3 min (*explorer pass:
        passed*; skipped: 1b, already done by the owner's Yes, and 5b, the
        first menu, 17.5z's), and the owner confirmed Ctrl+V in a folder and
        on the desktop (*"it worked!!!!"*).
  - [x] **17.5y — FREALLY WINS OVER OTHER COPY HANDLERS (TeraCopy…), and
        Settings the TeraCopy way** (owner, 2026-11-17: *"if my copy handler
        is used as the default then it needs to override teracopy's or any
        other copy app's copying process"*; *"get rid of Teracopy's hook
        handler and use ours"*; *"do not give them the option to give it
        back … they can reset it themselves with the other app"*; *"there
        needs to be a checkbox in the settings modal to set mine as the
        default"*, with TeraCopy's Preferences as the picture). Found: the
        Explorer pass's Ctrl+V brought up TeraCopy's own question, its hook
        (`TeraCopy.dll`, `{C2175ABC-…}`, registered machine-wide as a
        DragDropHandler on `*`, `Directory`, `Folder`) answering before
        Freally's. ⏳ Built: `rival_handlers.rs` finds known copy takeovers
        by name and DLL (TeraCopy, Ultracopier, SuperCopier, ExtremeCopy,
        KillCopy, Copy Handler, FastCopy; never 7-Zip or WinRAR), and, when
        Freally is made the default (first start or Settings), asks once in
        the chooser's style; *Remove it* deletes their handler-list entries
        (machine-wide ones by an elevated run of the app,
        `--remove-copy-handlers`, Windows asking once) and restarts
        Explorer; no way back in Freally. Settings ▸ Shell: *Register copy
        handler* → *Use Freally File Manager as the default copy handler* →
        *Only when Scroll Lock is off* (the hook reads it; Scroll Lock on,
        Windows copies). Verify: `rival_handlers` tests (and this PC's real
        lists), `e2e/copy-rivals.spec.ts`, app leg `@shell.copy-rivals`,
        the Explorer pass step 1b (needs the owner's Yes). ✅ 2026-11-17:
        the owner clicked Yes, TeraCopy's hook was removed and gone from
        Explorer after its restart (step 1b green).
        **The catch moved to the folder's drop** (owner: *"it didn't take
        over for my app being the default"*, then *"it worked!!!!"*). On
        Windows 11 build 26300 Explorer's Ctrl+V no longer passes through
        `IFileOperation`: the handler's log (`HandlerLog` = 1, printed by
        the pass) showed it installed and never called. `drop_hook.rs`
        wraps the file system folder's `CreateViewObject` / `GetUIObjectOf`
        and its drop target's `DragEnter` / `Drop` / `Release`; a paste or
        drag Freally takes is handed off and cancelled for Windows (links,
        right-button drags and unknown targets stay Windows'). Proven: the
        pass's Ctrl+V reached Freally (*drop into …\ctrlv, copy, handoff
        ok*). ✅ **The rest of the pass, 2026-11-17, on the next build:**
        8 passed, 2 skipped (2.3 min): Ctrl+V in a folder and on the
        desktop, a drag, Ask with Freally and with Windows chosen, the
        right-click Paste, Ctrl+V with the app closed (Freally starts by
        itself). The first menu (5b) is 17.5z's, with the owner's Yes.
  - [ ] **17.5z — WINDOWS 11'S FIRST MENU** (owner: *"fix the explorer
        context menu"*). ⏳ Built: a sparse package
        (`windows/shell-package/AppxManifest.xml`: Copy / Move with Freally
        on files and folders, Paste with Freally on a folder's empty space,
        served by `freally_shellext.dll`'s commands, Paste shown only while
        files are on the clipboard), packed and signed at build time
        (`cargo xtask stage-helper`; the key stays on the build machine);
        Settings ▸ Shell ▸ *Windows 11's first right-click menu → Add*
        trusts its certificate (Windows asks once) and installs it for the
        user; an update re-installs it; uninstall removes it. Verify: app
        leg `@shell.win11-menu`, Explorer pass step 5b.
  - [x] **17.5aa — THE MAIN WINDOW, TERACOPY'S KIND, BETTER** (owner,
        2026-11-17, with TeraCopy's window, Target and Options as pictures:
        *"my history is on the left and you can click and restart each
        one, and it only does one at a time"*; *"you can clear the history
        and remove each one"*; *"it needs to have the Target … Options and
        stuff"*; *"on par or better than Teracopy at everything"*; the
        ui-ux-pro-max skill). ⏳ Built: the history column (the new job, the
        queue's jobs as cards, the past jobs; open, restart, remove one,
        clear), the job pane (source, target, ring, Copy… / Move… / Test /
        Verify / Re-run) with tabs File list, Target (favorites, recent,
        open folders, drives with their space, Browse, star), Options (copy
        along, security, transfer; Save as default, Reset), Status, Log;
        the compact view (at most four files in flight as rings; Expand);
        one job at a time (Settings ▸ General ▸ Jobs at once, a FIFO gate
        before each job starts). Verify: `job_gate` tests, `drives` tests,
        `history::delete_job`, `window-selection` unit tests,
        `e2e/look-window.spec.ts` (pictures, both themes), app leg
        `28-window.spec.ts` (seven features).
        **The running job's view** (owner: *"this part should switch as
        soon as the copying starts"*; *"to look like this"*, TeraCopy's
        running view; *"but with commas for the numbers"*): built. The
        pane shows a job the moment it starts: the folders in flight, the
        jobs in line, round Pause and Stop, Verify (compared when it ends)
        and Unattended (questions answered Skip, one by one, kept out of
        the dialogs), the speed on the plot kit's pen behind the time
        left, percent, speed, failed and copied counts, bytes and two
        rings; the column's Running and History bands; every count
        comma-grouped (`formatCount`); the File list a whole path to a
        row with its size and mark, and Show (all, in flight, copied,
        failed). Verify: `job-extras` unit tests, look-window pictures,
        app leg `@window.running-head`, `@window.running-options`. ✅ Proven
        on the release build: `28-window.spec.ts` (9 tests) green in build
        4's app leg (2026-11-18 19:09); `job-extras` among vitest's 158.
  - [x] **17.5ab — THE COPY HANDLER ON macOS AND LINUX** (owner: *"ensure
        that this feature can work in macOS and Linux OS as well"*; *"we
        need to code that but not test it for macOS and Linux OS, because i
        need it to be able to be tested as soon as i switch"*). ⏳ Written:
        `crates/freally-paste-catch` (macOS: an event tap on ⌘V / ⌥⌘V in
        Finder, Accessibility asked once; Linux X11: a Ctrl+V grab when a
        file manager or the desktop is in front, the key passed on
        otherwise; Wayland: says it cannot), the app's `--copy-handler`
        loader for both with its login item, `system_copy.rs` (Finder's
        duplicate / move; Nautilus's D-Bus file operations, kioclient, cp),
        the chooser naming Finder / your file manager, *Paste with Freally*
        in Finder, Nautilus, Dolphin, Thunar and Nemo. Verify: type-checked
        for `aarch64-apple-darwin` and `x86_64-unknown-linux-gnu`, unit
        tests; the X11 catch under Xvfb in the Linux container; the rest
        are `Live-To-Do` rows for the owner's Mac and Linux.
        ✅ **Done 2026-11-17, as the owner asked (coded, not tested here):**
        type-checked for both targets; `crates/freally-paste-catch/tests/x11_catch.rs`
        green under Xvfb in a Linux container, and end to end on Ubuntu 24.04
        in Docker (`docker/linux-e2e/nautilus_e2e.py`, 9 passed): Nautilus's
        Paste with Freally, Ctrl+V caught in Nemo and Nautilus. A real Mac
        and a real Linux desktop are *another OS* rows in the Live-To-Do.
  - [x] **17.5ac — THE TITLE BAR FOLLOWS THE THEME** (owner, 2026-11-17, a
        fleet rule: *"the titlebar color needs to change with the light and
        dark … like my other apps do"*; *"if they don't do it, then they all
        must in my fleet of Freally apps"*). File Manager's bar is the
        system's, told the theme on every change, never a fixed `"theme"` in
        `tauri.conf.json`: `src/lib/theme.ts` calls `caption_set` whenever
        the theme is applied, and `src-tauri/src/caption.rs` sets the
        window's theme and, in dark, paints the caption the page's own
        ground (`--color-bg`). The fleet rule names it as the reference for
        apps on the system's bar. ✅ Pinned in both themes:
        `tests/unit/theme.test.ts` (the bar told dark, then light),
        `caption.rs`'s colour test, and on the release app the leg's
        `@look.caption` (`e2e/app/60-look.spec.ts`: the theme chosen dark
        then light, the bar told each time; green in the 2026-11-17 whole
        leg). ✅ Photographed: `@look.caption` captures the window itself as
        Windows composed it (`scripts/lib/window-shot.ps1`, by the app's
        process id, `b956047`) in dark and in light, and holds the bar's
        colour to the theme's ground; green in build 4's full app leg on
        the release build (2026-11-18 19:09). (The ring can't show on a bar
        Windows draws; a bar of File Manager's own is 17.5f's to decide.)
  - [x] **17.5ad — THE FREALLY INTRO** (the fleet's staple, owner,
        2026-11-17: *"for File Manager, files being copied in the icon with
        a progressbar"*; his own trap beat, under 12 s, no close-up; and,
        2026-11-18, having watched MIDI Master start: *"it should be the
        intro, then the app opens, not open the app and the intro at the
        same time"*, *"every app should do the same"*). Built (`c89207c`):
        its own transparent, frameless window (`splash.html`,
        `src/splash/`, the intro kit's engine synced into
        `src/intro-kit/`, its scene `scene-file-manager`: files copied in
        the icon with its progress bar, to its own trap beat, since retired
        with the samples it was made from). **The intro first, then the app:** the main window
        starts hidden (`"visible": false`) and is shown only at the
        hand-over, when the intro has ended, been skipped, or was never
        shown (a launch by Explorer's paste, a verb, the login item); a
        watchdog hands over if the page never does (`splash.rs`). *Skip the
        splash screen* lives in the app's own settings
        (`general.skip_splash`, beside `splash.json`, the record that it
        has played through), never in the intro page's storage, so a
        skipped start opens at once. Pinned: `tests/unit/splash_window.test.ts`
        (under 12 s, its sound covering it, starting and ending on the icon,
        the camera still: no close-up); the intro pass's `@look.intro` (the
        main window hidden while the intro plays, shown only once its
        window has gone; photographed) and `@look.intro-skip`, green in
        build 4's leg (2026-11-18). The owner watched and approved it,
        intro and beat (2026-11-18).
  - [ ] **17.5ae — PATHS TOO LONG FOR WINDOWS** (owner, 2026-11-21: *"what
        happens if there is too long of a path from one place to another, is
        there an option to shorten the path name before copying to Windows or
        the ability to change the option for Windows to long paths? or
        both?"*). Found: a copy into a folder past 260 characters failed
        ("The system cannot find the path specified"), even with Windows'
        long paths on: the platform's Win32 calls (`CopyFile2`,
        `CreateFileW`, the stream, ACL and hard-link calls) took the path
        raw. Both, as asked: (1) every raw Win32 path goes in its `\\?\`
        form when long (`freally-platform/src/win_path.rs`); (2) Settings →
        Transfer → *Paths too long for Windows*: keep them long (the
        default), shorten the file name to fit (its start, `~` and six hex
        of the whole name's hash, the extension: two long names never meet),
        or skip the file and say why (`CopyErrorKind::PathTooLong`, through
        the job's error choice); the Phase 30 `long_path_strategy`, saved
        and never read until now; (3) *Windows long paths*: On or Off, and
        Turn on… (one UAC prompt: `--enable-long-paths`,
        `long_paths.rs`). 18 locales. Verify: `tests/a_long_path_copies.rs`
        (platform, watched red), `tests/a_path_too_long_for_windows.rs`
        (core, 3), `win_path` (6), `long_paths` (the registry's answer);
        the app leg's `@transfer.long-paths` (every choice picked in
        Settings, a copy past 259 characters each; the Windows setting's
        state). ⚠ Turning Windows' long paths on needs the owner's UAC Yes
        (this PC has them on already): a Live-To-Do row.
  - [ ] **17.5af — VERIFY AFTER COPY IN THE PROGRESS** (owner, 2026-11-21:
        *"if verify is on, is copying half of the progressbar percentage and
        then verifying the other half, and does it keep a timer countdown
        for verifying, or does it even have the percentage in the
        progressbar for verifying the files after they have been copied, if
        not then it should"*). Found: a single file's verify restarted the
        bar at 0 %, a folder's verify events overwrote the job's progress
        with one file's, and the time left never counted the verify. Now
        the engine's verify events name their file; the runner counts the
        copy and the verify (`verify_progress.rs`): one whole, its time
        left at the job's own pace; `bytesVerified` on the job; the window
        draws the bar as two halves (the copy, then the verify, a mark
        between) and says "Copying N% · Verifying M%" (`job-progress.ts`).
        Verify: `verify_progress` (3), `tests/unit/job-progress.test.ts`
        (watched red), the app leg's `@copy.verify-progress` (the halves,
        both said, the percent never going back, every byte verified at the
        end) and WebKit's.
  - [ ] **17.5ag — FREALLY STAYS THE COPIER AFTER A RESTART** (owner,
        2026-11-21: *"when i restart or shutdown and turn back on my cpu, the
        copier doesn't takeover if you have it as a default, it goes back to
        using Windows for copying again"*). Found on this PC: the app was
        never installed; the copy handler's `AppPath` and its sign-in loader
        (`Run\FreallyCopyHandler`) named the build folder's exe, which a
        `cargo clean` deleted; any copy of Freally that started took the
        registration; and the Explorer pass deleted the loader's entry when
        it ended. Now the registration names the installed app whenever one
        is installed (`explorer_hook::registered_exe`, watched red), the
        Explorer pass names its build through a marker its restore removes,
        and it puts the loader's entry back as it found it. ⚠ The proof is a
        real restart with the installed app: a Live-To-Do row (needs you).
  - [x] **17.5ah — AS FAST AS ROBOCOPY, AND AS FAST AS ITS ENGINE** (owner, 2026-11-21:
        *"we need to ensure that my app is as fast or faster than Robocopy, especially on big
        file copying"*; *"we need to get the speed of the app to match the speed of the engine"*).
        The night of 21–22 November (`Benchmarks-11-26.md`, every run timed): seven fixes. The
        volume memory is read before any trip to the disk; one look at the source serves the
        stability guard and the copy; no hidden ring spins; the wordmark rests while a copy runs
        (**the owner's call**, Live-To-Do §1a); the Explorer hook is one atomic read per
        message; `FastCopyHook::try_copy_known` hands the platform the length; the activity list
        and the running head contain their layout. Build 9: mixed 1.90×, 2 × 512 MB 1.26×, 10 000
        × 4 KB level (5.9 s against 5.2–6.0 s). **Left:** the guard's after-look from the native
        copy (0.09 ms a file; the copy report changes shape; core forbids unsafe), the app's
        extra checks (0.2 s), the window's drawing (0.35 s), workers past 4 (no gain; Robocopy
        /MT:4 2.79 s). *Verify:* `@look.still-while-copying`, `@bench.many-files`,
        `bench-app.mjs --workload=small,mixed,large` outside the sandbox, at or under Robocopy.
        **✅ Done 2026-12-07, its Left list answered by 17.5ak:** workers past 4 now help (the volume
        asked of the folder itself; eight NVMe to NVMe), the window's drawing measured at no cost
        (100 ms against 250 ms: 4.976 s against 4.981 s), the after-look kept for safety, the extra
        checks kept (they are his safety settings). On the release build that night: the app 2.82×,
        4.16× and 1.43× Robocopy's one thread on the three trees (medians of three); 79 %, 103 % and
        93 % of its bare engine; `@look.still-while-copying` and `@bench.many-files` (2,012 files/s)
        green in the whole app leg.
  - [x] **17.5ai — NOTHING MOVES WHILE IDLE** (owner, 2026-11-22: a global rule for every app,
        *"if it costs that much of the cpu core plus some gpu, let's ensure we stop that as a global
        rule on all my apps"*). Done here first, and the fleet's reference: the wordmark stands still,
        the job pane draws no ring with nothing to show, the intro lets every click through.
        `@look.still-while-copying`, `scripts/idle-probe.mjs`; idle, nothing animates and nothing calls
        requestAnimationFrame (`ec74a0b`).
  - [x] **17.5aj — THE COPY CHAIN: each copy its own small window, chained top to bottom** (owner,
        2026-11-22: *"when you do multiple copying processes and it opens my app with it being the
        default copying process, can we chain multiple small versions of the app one after the other
        from top to bottom so that they are all 3 connected"*; *"maximize each individual one to see
        the entire file list or restore it to go back to the 3 chained together"*; *"when one ends it
        should remove that part of the chain"*; he pointed to TeraCopy's stacked panels as the
        behaviour he means, instead of three full-sized windows). **The next session's first task.**
        - **One panel per copy:** while a copy runs, each further paste or drag that Freally handles
          (the default copier) opens its own compact panel (the compact view, one job each), never
          another full window. The panels chain edge to edge, top to bottom, at one width; moving the
          chain moves them all.
        - **Each panel shows its copy:** its name, its bar (copy and verify halves), percent, speed,
          time left, files done of total, Pause and Cancel. **Expand** opens that job in the full
          window with its file list; **Restore** puts it back in its place in the chain.
        - **Ending:** a copy that ends cleanly says Done for about two seconds, then leaves the chain,
          which closes up (3, 2, 1, 0). One with errors, skipped files or conflicts **stays**, marked,
          its errors one click away, until the person closes it (the owner agreed). A cancelled one
          leaves.
        - **No intro for a copy** (owner, 2026-11-22: *"ensure that doing multiple copying processes
          doesn't open up the intro at all as well, it should only open it up if you double click the exe
          or open the exe another way"*): the intro plays only when the person starts the app (the exe,
          the Start menu, a shortcut); never when a paste or drag starts the closed app, and never for a
          further copy while it runs. A test pins it: a cold paste opens no intro window.
        - **Copies and drives:** copies on the same drive still queue (the panel says it waits);
          copies on different drives run together.
        - **The fleet rules hold:** nothing moves while idle (no endless animation in a panel), the
          fleet cursor, the panels draw their own title bars that follow the theme, the toggles.
        *Verify:* app-leg spec `@window.copy-chain` (three pastes, three chained panels, one expanded
        and restored, a clean one leaves and the chain closes up, an errored one stays); its coverage
        entry (WebKit: never, several real windows); a Live-To-Do row, *needs you watching* (three
        Explorer pastes at once).
        **Done 2026-12-05/06** (`0f6feba`, then the closeout's fixes `f845ed7`, `39a3fec`, `f384cd8`,
        `4a9dfe7`): `copy_chain.rs` (the chain's order, the expanded copy, one at a time, its anchor;
        `chain_open`, async; `chain_drag`, `chain_expand`, `chain_restore`, `chain_leave`; a panel
        that can't open shows its copy in the main window), `chain.html` + `ChainPanel.svelte` (the
        copy's name, its bar of two halves, percent, status, Pause, Cancel, Expand, the grip and its
        arrow keys; Done for two seconds, then it leaves; errors, skipped files or conflicts keep it,
        marked), the main window's *Back to the chain* chip, the paste chooser's Freally copying into
        the chain, and no intro for a copy (`splash::launch_may_play`). What the closeout found and
        fixed in it: a second expanded copy left with nowhere to be seen; Settings ▸ Accessibility
        never reaching the panels; a waiting panel saying its translation key; a panel that looked
        for its copy too early never ending; a copy that asked before its panel listened left
        unseen in the main window, its panel then leaving as if clean.
        *Proved:* `copy_chain` tests (12), `copy-chain.test.ts`, `chain-panel-words.test.ts` (3),
        `secondary-theme.test.ts`; on the release build, `@window.copy-chain` both tests green
        (2026-12-06 05:55, after the full leg of 04:37: 113 passed, every feature with a passed test
        but these); the cold paste (`@relaunch.paste-cold`) opens the chooser alone, then the copy's
        panel, no intro. Still open: the Live-To-Do row, *needs you watching* (three real Explorer
        pastes at once).
  - [x] **17.5ak — ULTRA-OPTIMIZE: try every lever, on all three trees** (owner, 2026-11-22: *"can we
        try to make my app have better benchmarks across the board for all of them in the next session
        and just try to see if we can ultra-optimize my app … if not it's fine, i just know that end
        users are going to LOVE this app!!"*). **The next session's second task, after 17.5aj.** An
        exploration: every idea measured before and after, outside the sandbox, three runs each (the
        median), logged with its time in `Benchmarks-11-26.md`; kept only if it wins, reverted if not.
        Small (10,000 × 4 KB), mixed (1,200, 456 MB) and large (2 × 512 MB), plus one 4 GB file.
        - **A quiet PC first:** Windows Update done, Docker and WSL off, Antigravity closed, the
          installed app closed. Explorer has spun one core since 2026-11-20: find why (our shell
          extension is loaded in it), and fix it if it is ours.
        - **Tiny files, the per-file cost** (engine 0.92 ms a file against 0.61 ms for a plain copy):
          the stability guard's after-look handed back from the native copy (0.09 ms a file; the copy
          report changes shape, core forbids unsafe); one blocking call per small file (look, copy,
          stamp) instead of several thread hops; events batched per file.
        - **Workers past 4:** today 8 and 16 are slower than 4, yet two processes beat one, and
          Robocopy /MT:4 does the small tree in 2.79 s. Find the shared choke point (the event
          channel, a global lock, the blocking pool) and remove it.
        - **The app around its engine:** draw the file rows four times a second during very fast
          copies (0.35 s of window work on the small tree); skip the extra checks a file cannot need
          (0.2 s).
        - **Big files:** COPY_FILE_NO_BUFFERING thresholds, unbuffered overlapped I/O with larger
          buffers, parallel chunks (FREALLY_PARALLEL_CHUNKS), IoRing, each against CopyFileExW on 512 MB
          and 4 GB.
        - **Mixed:** the medium files' buffer sizes and the small-file path above.
        *Verify:* the three trees at or past Robocopy in the median of three; `@bench.many-files` and
        the platform's floor tests still hold; the site and README updated with the new figures (all
        18 languages) if they beat the 2026-11-21 quiet-night ones.
        **⛔ Checked before any of it was built (2026-12-06 night, two agents at once; `docs/legal-review.md`
        › *The 17.5ak check*, `docs/legal/patent-search-2026-12-06-ultra-optimize.md`):** every lever above
        is clear **but one, held for the owner's choice:** the rows drawn four times a second **during very
        fast copies** (a redraw slowed down when events come fast reads near the Skype/Microsoft family
        US 8,345,600, 9,514,627, 10,509,679, EP 2,449,459, to about 2031); one fixed rate at every speed is
        clear, and today's fixed 100 ms stays until he chooses (`docs/legal/decisions-2026-12-06.md`, record
        1). Added and cleared the same night: the copier opting out of Windows' power throttling while a
        job runs (measured 19 % on the small tree), and a folder's volume asked of the folder itself instead
        of walking its path. ⚠ Kept static, never adapted at run time: worker counts, queue depths, buffer
        and chunk sizes, the redraw rate (the patents behind each are in the register). ⚠ Never rename a
        whole missing subfolder inside a merge-move (Apple US 8,694,550, record 2, a question for him about
        the existing merge-move). Not built without a fuller search: a fallback to a block clone timed
        against an expected time.
        **✅ Done 2026-12-07** (the unattended night; every figure in `Benchmarks-11-26.md` § 12):
        - *A quiet PC:* Explorer's spinning core is **not ours** (Internet Download Manager's
          `IDMNetMon64.DLL` thread; his to change), so tonight's seconds compare only within a run.
        - *Built and kept:* a folder's volume asked of the folder itself (`0f1269f7`: more workers no
          longer slower, 16 workers 9.20 → 6.08 s); full speed while a job runs, Windows' power
          throttling off (`c72a07e7`, 19 %); Auto's workers from the drives, eight NVMe to NVMe
          (`ba512ce2`, 3 % tiny, 15 % mixed).
        - *Measured, nothing to change:* the big-file paths (Windows' buffered `CopyFileExW` beats
          IoRing, overlapped I/O, parallel chunks and unbuffered copies on 2 × 512 MB and on 4 GiB);
          the rows' redraw (today's 100 ms costs a fast copy nothing: 17.5ak-H1 below).
        - *Not taken, for safety:* the after-look read through the copy's own handle (a move during an
          atomic save could delete the version never copied); the clash check skipped in a folder the job
          made (case-folding and short-name clashes). The "extra checks" are his safety settings (the
          stability guard, locked-file retry, security metadata, sparse files, Mark-of-the-Web): kept.
        - *Not tried:* one blocking call per small file, and events batched per file: the call stacks
          after the first lever show almost nothing outside `CopyFileExW` and the safety looks, and the
          change would rework the engine's whole per-file path (cancel, pause, error policy, events).
          **Tried 2026-12-07 at the owner's word** (*"go ahead and try it and then test it with our own
          benchmarks"*): one blocking call per small file (`e7d938f5`), every safety step kept; the
          engine alone level, **the release app 7 % faster on the mixed tree** and level on tiny files:
          kept (`Benchmarks-11-26.md` § 13). The same day: the drive probe of C: fixed (`d9675b88`:
          it needed an administrator, so Auto never gave an NVMe system drive its eight workers), and a
          hard disk's big files written in 128 MB writes, one in flight, past the cache (the one race
          of 18 Robocopy and Windows had won, now won by 17–20 %).
        - *Verify:* the release app past Robocopy on all three trees (medians of three, 2.82×, 4.16×,
          1.43× its one thread; a noisy PC); `@bench.many-files` 2,012 files/s; the whole app leg 114 of
          115 (`@look.caption`: a firewall prompt from another session's run held the foreground); the
          platform's tests green on GitHub's three runners (only the legal-gate test red, by design).
          The site and README keep 22 Nov's quiet-PC figures until a quiet PC measures again.
  - [x] **17.5ak-H1 — DROPPED, the owner's choice of 2026-12-07 (was held): the file rows redrawn less often during very fast
        copies** (the 2026-12-06 night's check; `docs/legal/decisions-2026-12-06.md`, record 1). A redraw
        that slows down when events come fast reads near Skype/Microsoft's US 8,345,600, 9,514,627,
        10,509,679 and EP 2,449,459 (in force to about 2031-03-23). Not built; today's fixed 100 ms
        (`ACTIVITY_FLUSH_MS`, `src/lib/stores.ts`) ships. His choices, free first: keep 100 ms
        (recommended); one fixed rate of four a second, always; a rate he picks in Settings; a rate fixed
        per job before it starts; wait until 2031; a licence, for later. **Measured 2026-12-07:** today's
        100 ms costs a fast copy nothing (10,000 small files 4.976 s against 4.981 s with a fixed 250 ms,
        medians of four, the release app both ways), so the lever has nothing to win; recommended: keep
        100 ms and drop the item.
        **✅ Decided 2026-12-07** (his words: *"i trust your instincts on all 3 … i want to ensure that
        dropping the idea for drawing rows and the 100 ms, is the right move!"*): **dropped; today's fixed
        100 ms stays.** It is the right move on three counts: it costs a copy nothing (measured above), a
        fixed rate is outside every claim of the family (their one element is a delay that adjusts with
        the events' timing), and a finished file shows within a tenth of a second. Nothing built, nothing
        in the app changes (record 1, the register).
  - [x] **17.5ak-H2 — CHANGED, the owner's choice of 2026-12-07 (was flagged): the existing merge-move** (record 2). Moving a
        folder into one that already exists, file by file, then removing the emptied source folders,
        meets Apple's US 8,694,550 (in force to about 2031-03-09) only on one conditional reading of
        claim 1. His choices, free first: no change (recommended); leave the emptied source folders
        after such a move; with that, clashing files replaced by copy-then-delete; wait until 2031; a
        licence, for later. ⚠ Until he chooses, the register holds it **flagged**: nothing is released,
        and GitHub's three *clippy + test* jobs fail on `xtask`'s legal-gate test by design.
        **✅ Decided and built 2026-12-07** (his words: *"i trust your instincts on all 3, i just want to
        ensure that the patent is fully cleared of any wrongdoing on my side"*): no change would have
        left the narrow reading open, so **the second way was taken: a move into a folder already there
        leaves the source folders it emptied (the root and every nested one), and the app says so.**
        Claim 1's last step (delete the source folder once its items are gone) is then never performed,
        and with the missing-subfolder branch never performed either, two of its steps are absent on any
        reading. `tree.rs::move_tree` (`folders_without_files`, `CopyEvent::SourceFoldersKept`), the
        window's notice (`move-folders-kept`, 18 languages), the command line's note; a move into a
        folder the job makes still tidies its source (not a merge). The third way is not needed with it.
        *Verify:* `move_keeps_what_it_did_not_move.rs` (the merge test watched failing first: the source
        folder was deleted), the app leg's `@copy.move-merge` on the release build, the legal gate green
        (`scripts/check-legal-flags.mjs`, `xtask`'s register test), GitHub's three *clippy + test* green.
        ⚠ Never, while the patent is in force: a whole missing subfolder renamed inside a merge, or the
        app removing a merge's emptied folders (a clean-up button included).
  - **17.5l and 17.5m placed, 2026-12-07** (the owner: *"the right build version for what is waiting for
        me, i trust your instincts"*): **both stay here, in Phase 17.5, as its next tasks, before its
        closeout (17.5h) and before the next tag.** They are the v1 line's RC mark, owed since `v1.0.0`
        and `v1.1.0` were tagged with only part 1 of 17.5m done (2026-11-21), and the first of the two
        WebKit runs his rule asks for (*"i need to test for linux and mac"*, twice); the second stays at
        `v2.0.0-rc`. Pushing them to `v2.0.0-rc` would leave the public v1 line without its whole-tree
        review, its wiring check and its WebKit run. `docs/ladder.json` lists released tags only, so no
        rung is added; the tag after 17.5h is named when it is cut.
  - [ ] **17.5l — THE WEBKIT LEG: every feature tested fast in WebKit (Takelight's way) in the Linux CI,
        the WebKit rules, and the red tests re-run by themselves** (owner,
        2026-10-24: *"can you add this beta webkit playwright leg to each one of
        my roadmaps in the entire "Freally Fleet"?"*; *"along with the way it
        does reruns on the failing tests"*). ⛔ *THE WEBKIT LEG* above. Port
        Freally Flipcopy's exactly (its TASK-097).
  - [ ] **17.5m — THE RC MARK: the whole tree simplified and reviewed (every
        bug fixed), every wire checked, the release app tested in full over
        CDP and in WebKit, `Live-To-Do-List.md` ticked from the runs** (owner,
        2026-10-24: *"so if i can test and fix "EVERY" bug within the app,
        then i want to do so at those 2 checkpoints"*). ⛔ *THE RC MARK* above:
        at the `v1.0.0` tag's closeout, and again at `v2.0.0-rc`. Its
        parts, in order, each ticked on its own:
    - [x] **part 1** `/simplify` over the whole tree, every file.
          **Done 2026-11-21, by the session itself, in ten slices.**
          Every file was swept by three finders first: names nothing
          else uses (`pub` Rust items, TS exports), runs of ten or more
          lines repeated across files, and the workspace under clippy's
          simplification lints (`redundant_clone`, `needless_collect`,
          `unnecessary_wraps`, `unused_self`, `unused_async`,
          `match_same_arms`, `needless_pass_by_value`, `or_fun_call`
          and the rest; 373 findings). Each hit was then read in place.
          Left as they are, with why: the Tauri commands' owned
          arguments and `async` (the macro needs the first; the second
          keeps them off the main thread), the CLI's uniform `.await`
          dispatch, decision tables written arm by arm with a comment
          each, the IPC and settings DTOs that mirror each other on
          purpose (camelCase on the wire, kebab-case on disk), each
          Svelte component's own scoped CSS, the synced kits' checkers,
          the sample plugins (each a standalone crate) and the smoke
          tests (each its own test crate).
          **The interface** (`src/lib`, the components, the e2e
          fixtures, the site scripts): removed `formatPercent2`,
          `themePreference`, the `CopyInterceptStatus` type, the drag
          thumbnail's test hook nothing used, the e2e shim's stale
          120-line copy of the installer `test.ts` inlines, the site's
          `NOT_THE_SITE`; the tray destinations' store nothing read (it
          was fetched at start and again after every Apply, beside the
          dialog's own read). **Found:** the error drawer's fold button
          was named "Close" in both states: now named for what it does
          (`tests/unit/error-drawer.test.ts`, watched red).
          **`freally-platform` + `freally-snapshot`:** the snapshot
          crate's 430-line copy of the DACL-restricted named pipe
          removed (the VSS handshake uses the platform's: one source
          for the DACL); the progress constants defined four times
          now once; two helpers that only silenced warnings, the task
          scheduler's always-`Ok` staging path, `short_label`. The
          overlapped engine's boxed contexts kept, said why (each
          OVERLAPPED's address must not move; clippy `vec_box` had
          broken `-D warnings` since the evening's fix).
          **`freally-core`:** **found:** on a resume, the journal's
          hasher and the provenance encoder each re-read the
          destination's prefix, and the journal's took a destination
          that had shrunk since `decide_resume` as a short prefix
          (provenance refused it, M-4): one read now serves both and
          refuses it for both
          (`a_resume_prime_refuses_a_destination_shorter_than_its_offset`,
          watched red); a field and two bindings nothing read, two
          extent counters nothing called.
          **`freally-chunk` / `-cloud` / `-crypt`:** the Borg exporter's
          copies of the importer's HMAC, PBKDF2 and AES-CTR removed (it
          uses the importer's: the round trip matches by construction);
          the exporters' stale `allow(dead_code)` (their dispatcher
          landed; nothing under them was dead); the pack store's twin
          append blocks one method; cloud verify's three identical read
          loops one; `new_chunks_relative_to`, `CompressionSinkStats`.
          **Sync, watch, history, settings, audit, provenance:** unused
          API removed (`load_default` / `save_default`, `with_fallback`,
          `current_chain_hash`, `live_merkle_root`,
          `report_to_classified_error`, `clear_pending`), test
          placeholders that only silenced warnings; a stale
          `allow(dead_code)` on a field that is read. **Found:** the
          provenance crate's `sample_manifest` is used only by the
          TSA-feature tests, so its default-feature test build failed
          clippy `-D warnings`: gated on the feature. For the owner:
          `freally_sync::SyncedTree` (the three-way tree's persisted
          agreement and journal) has no caller in the engine.
          **The smaller crates:** secure delete's line-for-line copy of
          the SSD probe removed (it calls the platform's); the power
          bus's `sample_once` and an alias; the merge view's
          `MergeSummary`; the phone pairing's `find_by_pubkey`; the
          recovery page's alias; two ProgID strings nothing registers;
          the shell extension's `register_` / `unregister_copy_interceptor`
          (retired with the superseded override). **Found:** the shell
          extension's `DllCanUnloadNow` answered `S_OK` whenever no
          `LockServer` lock was held, because its instance count was
          never raised: a host that unloads idle libraries (any program's
          Open or Save dialog shows our menu) could unload the DLL with
          one of its objects alive. It never asks to be unloaded now
          (`the_dll_never_asks_to_be_unloaded`, watched red); Explorer
          was safe (the copy handler pins the module).
          **The CLI, xtask, the smoke tests:** nothing to change.
          **The app's backend (`src-tauri`):** `parse_args_iter`,
          `validate_ipc_path_ref`, `with_history`,
          `compute_action_for_state`, two event names nothing sends or
          hears (`job-removed`, the single `file-activity`), a
          placeholder; three eager defaults and two clones. For the
          owner: the thumbnail cache's `sweep_cache` has no caller, so
          the conflict dialog's thumbnails are never swept.
          After it: the workspace clean under clippy `-D warnings`,
          `cargo fmt`; svelte-check 0 errors, 0 warnings; vitest 160 of
          160; every touched crate's whole suite green. Two smoke tests
          were red before any of it, found by the suites: the locales'
          substitution check fed sample values from a table that 35
          newer keys were missing from (630 leaks in 18 locales, none a
          translation's): every placeable English carries now gets one,
          and a translation naming one English lacks still fails
          (`phase_11c_substitute`); the IPC audit did not know the merge
          previews' `preview_format` gates its path
          (`phase_17e_ipc_audit`).
    - [ ] **part 2** `/code-review` + `/security-review` over the whole
          tree, together; every finding fixed with a test watched
          failing first.
          **Slices done so far (2026-11-18, by the session itself):**
          the elevated helper (`freally-helper`: the request gate, the
          no-follow copy, the spawn); the forensic chain (provenance
          verify, the TSA client); the IPC path gate itself; then
          whole-tree passes by pattern: every whole-file read a bridge
          command makes, every program the bridge starts, every
          PowerShell string built by formatting. Found and fixed, each
          with a test watched red: the TSA answer read without a limit
          (now through its 256 KiB cap); a sync conflict's kept copy
          could be a planted link (now a regular file only; the test
          skips on Windows without the right to make links, runs on
          Linux); the merge previews read a whole file to sniff 16
          bytes and compared any size (now the head only, 256 MiB a
          side, no Compare past it); team Encrypt / Decrypt held any
          size whole (256 MiB cap); Reveal in folder's raw explorer.exe
          argument took a quote (refused: no Windows name holds one);
          three PowerShell escapers doubled only `'`, not the curly
          quotes PowerShell also ends a string at (all four now, the
          elevated helper's spawn among them). **Afternoon slices:**
          sync (found: writes, deletes and settles through a link in the
          pair, now refused); the engine (found: a move deleted sources
          it never copied, ran on default choices, could not merge, and
          one file moved or copied onto another replaced it unasked; a
          job cancelled with a question open hung its queue; the folder
          scan's 2,090 lines of engine code, dead since the scan was
          retired, removed; an overwrite that fails midway loses the old
          file: for the owner, next phase); the server (constant-time
          tokens, a canonicalising jail: nothing found); the recovery
          page (escaping sound; its file download and Restore do nothing
          real: for the owner); cloud (OAuth state and PKCE sound; keys
          typed by the person, no boundary crossed: nothing found); the
          repository's restore (`..` refused, roots de-rooted: nothing
          found); the interface (no raw HTML anywhere, `{@html}` or
          `innerHTML`; links from remote text opened only as http(s),
          checked at the click; a strict CSP, scripts from the app
          alone: nothing found).
          **Evening slices (2026-11-18, the session itself, each fix with
          a test watched failing first):** today's new code (the access
          list copy, the start-up settings, the desktop notice, the
          completion notice, the sync progress, the guided pass): nothing
          found. **The shell extension** (the drop hook, the launcher, the
          interceptor): a folder dropped on itself or one of its own
          subfolders was taken by Freally, which Windows refuses: now left
          to Windows (`a_folder_dropped_on_itself_or_inside_itself_stays_windows`);
          for the owner, unproven: a drop target freed through another of
          its interfaces would leave its entry behind. **The engine:** a
          folder copied or moved into itself walked into the copy it was
          making: refused before anything is written
          (`tests/a_folder_never_copies_into_itself.rs`, 5). **History:**
          `_` and `%` in the words searched for were wildcards: taken as
          written (`ESCAPE '!'`). **The journal:** a resume trusted that the
          source stood still since the crash: a finished copy of a file
          edited since was kept as complete, and a half-made one got the old
          start joined to the new end; the source is read again now
          (`tests/resume_reads_the_source_again.rs`, 3). The phone companion
          (two inert protocol stubs, noted for part 3), the plugin sandbox
          (audited at 46.7), checksum files (confined), the VSS helper
          (random pipe names, a user-only DACL), `freally-crypt` and team
          files (`age`; the secret shown once, never stored), the audit
          chain (sound; an unanchored tail is inherent), the live mirror (no
          loop): nothing found. **From build 3's app leg:** a sync pass of
          4,500 small files took 129 s in the app against 17.6 s alone: the
          window was told of every file (`sync-action`, heard by nothing),
          and the engine waited on each: no longer (`the_window_hears_a_passs_progress_never_each_file`);
          Preserve ACLs did nothing unless the security-metadata switch was
          on too (the handler was attached only for that switch:
          `preserve_acls_alone_gives_the_engine_what_it_copies_the_access_list_with`);
          the Tasks center offered Cancel on a verify or a replication,
          which never stop (`only_a_task_whose_worker_watches_for_cancel_offers_it`);
          a remote's Edit was labelled "Save backend"; the tray destinations
          list folded to nothing when the Settings pane overflowed, its
          Remove out of reach (WebKit `settings.tray-pins`, `flex-shrink: 0`).
          **The command line (for the owner):** `freally sync`, `shred`,
          `stack`, `remote` and `audit verify` are stubs that say "staged"
          and exit with an error (the site does not promise them).
          **Late slices (2026-11-18, the session itself; each fix's test
          written first, the compile held for the machine's memory):**
          **`freally-platform`:** the overlapped copy engine (used on its
          own for big files: NVMe from 256 MiB, another drive from 1 GiB)
          returned on a failed read or write, or its stall timeout, with
          other slots' I/O still in the kernel, then freed their buffers and
          OVERLAPPEDs: the kernel completed into freed memory. Every op is
          now counted, and one owner cancels and reaps what is owed before
          freeing, leaking rather than freeing if a wedged driver never
          answers (`a_failed_write_reaps_every_op_in_the_kernel_before_freeing_its_memory`,
          a write failed by a test hook while reads are in flight). The
          I/O-ring engine has the same shape, opt-in only
          (`FREALLY_IORING_IO=1`): for the owner. The disk's descriptor was
          read through a misaligned reference: now unaligned
          (`the_bus_type_is_read_from_a_buffer_at_any_alignment`). The
          access-list copy, sparse ranges, `CopyFileExW`'s context: sound.
          **`freally-core`:** a copy the native fast path made never got
          its file's own access list (`a_fast_copy_keeps_its_access_list.rs`).
          **`freally-sync`:** a side's scan never asked about pause or
          cancel (`a_scan_asked_to_stop_stops_before_the_next_file`).
          **`freally-chunk-remote`:** cache files named after the object
          with `/` flattened, so `..` or `C:x` led out of the folder and two
          names shared a file: now `o-` and the name in hex
          (`every_object_name_keeps_its_own_file_inside_the_cache`).
          **`freally-shape`:** a read waiting for its share kept the rate it
          started with to its end, so a cap lifted or raised mid-copy did
          not reach it: the shape is read again for each chunk
          (`a_cap_lifted_mid_request_frees_it_from_the_next_chunk`). The
          schedules' parsing (ranges checked, the clock change handled):
          sound. **`freally-chunk`'s key file** (the repository's passphrase
          gate): written in place, so a save cut short while a passphrase
          was changed or a key added or revoked left half a file and the
          repository would not open: now written beside it and renamed over
          it (`a_save_cut_short_leaves_the_old_key_file_whole`); scrypt, a
          random salt per slot, the constant-time compare, the last slot
          never removable: sound. **The importers** (`freally migrate`,
          another tool's repository, its index not ours): the restic and
          kopia readers allocated whatever length the index claimed (a
          `u64` for restic) before reading; past the pack's end it is now
          refused first (`a_blob_longer_than_its_pack_is_refused_before_it_is_read`,
          `a_slice_past_its_pack_is_refused_before_it_is_read`); borg's
          lengths are bounded by the segment read; pack ids checked as hex
          before any path is made of them: sound. **The app:** the offload template refused every remote the
          window sent (`a_remote_as_the_window_sends_it_renders_a_template`).
          `freally-watch` (events only; deletes are the sync engine's),
          `freally-snapshot` (a snapshot releases itself on every path; a
          crash can leave a WMI-made shadow copy for Windows to clear: for
          the owner), settings saved by a temporary file and a rename,
          `freally-power` (no unsafe, starts nothing), `freally-diag` (no
          network): nothing found.
          **2026-11-19 slices (the session itself):** **`freally-mount`:**
          the WinFsp and FUSE bodies are not built (their feature is off)
          and History's Mount is hidden while the backend is `noop`;
          nothing reachable. For the owner, if it is ever built:
          `mount_commands.rs` still mounts with `NoopBackend`, and the
          WinFsp security descriptor `D:P(A;;GR;;;WD)` lets every account
          on the machine read the user's snapshots. **Sanitize:** on
          Windows, sanitize and TRIM are stubs that refuse; on Linux the
          device must be a `/dev/` path and `--` goes before it; the
          model-name gate is in the command itself: sound.
          **`freally-paste-catch`** (Linux and macOS only): nothing found.
          **The CLI's `serve`:** `--bind` is required and it warns when it
          serves without auth; the CLI is not in the installer: sound.
          **`freally-perceptual`:** nothing in the workspace depends on it:
          a dead crate, for the owner.
    - [ ] **part 3** the wiring check: every control, command, setting,
          menu item, shortcut and message traced from the interface to
          its handler and back; the list in the Done block.
          `scripts/wiring-map.mjs` lists every bridge command nothing in
          the interface reaches (55 on 2026-11-18). **The owner's word
          (2026-11-18, before lunch)** on the three that were features:
          the merge previews (Phase 53, 9 commands): *"Build it now"*: a
          Compare on media clashes in the conflict dialog and the Sync
          drawer's conflicts; the standalone folder scan (Phase 19a, 5
          commands): *"Remove it"*; team encryption (Phase 51):
          *"Add the buttons"*: Encrypt a file for the team… and Decrypt a
          file… in Settings → Collaboration. Wired so far: conflict
          profiles (Settings → Transfer), the Sync drawer's Pause/Resume,
          engine switch and Keep left / right / both (the 3-way
          placeholder gone), the bandwidth schedule's inline check, the
          audit status and Verify another log…, the crypt status;
          retired as dead: `list_live_mirrors` (the pair list carries
          it). **By 13:00 the map read 274 of 274 commands reached from
          the interface** (from 55 unwired). Wired besides: team files
          (Encrypt / Decrypt a file, and Remove now asks; its errors
          were only logged), the browser recovery page (Settings →
          Server: on by Apply, its address, a new token; nothing could
          turn it on before), cloud Upload / Download by object key in
          Remotes (with Cancel, now for every transfer in flight: the
          window never learns one transfer's id), the merge previews,
          Edit a backup source, Prune now (now previews and asks: it
          pruned on one press), older versions pruned (keep the newest
          N, counted and asked), History's Mount / Unmount. Retired:
          the folder scan (5, the owner's word), the debug hooks
          `effective_buffer_size` and `smb_compression_state`, the stub
          `drag_out_stage`, the test door `inject_power_event`, the
          never-registered progress channel, `task_get`,
          `favorites_record_pair` (Rust records the pairs), the
          superseded override's `shell_copy_intercept_status` /
          `shell_revert_os_copy_handler`, `repository_active`,
          `merge_handoff` (it needs a base version the app never has),
          `queue_move_job` (no job is ever waiting to move, as its
          siblings' note says); `dropstack_toggle_window` left the
          bridge (the tray calls it in Rust).
          **Two for the owner** (found 2026-11-18): (1) **the mount**:
          the shipped build has no mount backend (WinFsp / FUSE are
          not compiled in), so History's Mount said "mounted" while
          nothing appeared; it is now offered only where a backend
          exists. Ship the WinFsp backend (the build needs the WinFsp
          SDK; users install WinFsp), or leave Mount out? (2) **the
          Versions tab**: nothing records a file's versions
          (`record_version` has no caller), so it always says "No
          versions". Make an overwrite keep the old file as a version,
          or remove the tab? (3) **Secure delete**: Settings → Secure
          delete's method and "confirm twice" are saved and read back,
          and nothing shreds (no command calls `freally-secure-delete`;
          the site says so honestly). Wire a Shred action (pick files,
          asked once or twice, shredded by the chosen method), or remove
          the tab?
          **The list (2026-11-18, `wiring-map.mjs --strict`, 271 bridge
          commands):** each file a window loads, and what it calls.
          - `lib/components/SettingsModal.svelte`: `audit_status`, `audit_test_write`, `audit_verify`, `audit_verify_file`, `autostart_set`, `autostart_status`, `bug_report_clear_crash`, `bug_report_context`, `bug_report_preview`, `bug_report_simulate`, `bug_report_submit`, `collab_add_member`, `collab_decrypt`, `collab_encrypt`, `collab_generate_identity`, `collab_remove_member`, `collab_roster`, `collab_sas`, `crypt_status`, `delete_profile`, `export_profile`, `import_profile`, `list_profiles`, `load_profile`, `merge_ffmpeg_prefs_get`, `merge_ffmpeg_prefs_set`, `portable_status`, `queue_get_affinity`, `queue_pin_destination`, `queue_set_affinity`, `queue_unpin_destination`, `recovery_apply`, `recovery_rotate_token`, `recovery_status`, `reset_settings`, `save_profile`, `server_start`, `server_status`, `server_stop`, `shell_package_set`, `shell_package_status`, `splash_seen`, `updater_check_now`, `updater_dismiss_version`, `validate_schedule_spec`
          - `lib/components/LibraryDrawer.svelte`: `mount_repo_snapshot`, `repository_compact`, `repository_compression_get`, `repository_compression_set`, `repository_diff`, `repository_export_report`, `repository_forget`, `repository_gc`, `repository_prune_policy`, `repository_remote_get`, `repository_remote_set`, `repository_repair`, `repository_replicate`, `repository_report`, `repository_set_description`, `repository_set_label`, `repository_set_pinned`, `repository_set_tags`, `repository_snapshots`, `repository_sources`, `repository_stats`, `repository_verify`, `unmount_repo_snapshot`
          - `lib/components/BackupSourcesView.svelte`: `backup_now`, `backup_sources_status`, `notifications_get`, `notifications_set`, `notifications_test`, `repository_prune`, `repository_prune_preview`, `sources_add`, `sources_list`, `sources_remove`, `sources_set_retention`, `sources_set_schedule`, `sources_update`
          - `lib/components/SyncDrawer.svelte`: `add_sync_pair`, `cancel_sync`, `list_sync_pairs`, `pause_sync`, `remove_sync_pair`, `resume_sync`, `start_live_mirror`, `start_sync`, `stop_live_mirror`, `sync_engine_get`, `sync_engine_set`, `sync_resolve_conflict`
          - `lib/components/HistoryDrawer.svelte`: `elevate_batch_apply`, `elevate_batch_ledger`, `export_failed_items`, `export_job_certificate`, `history_export_csv`, `history_purge`, `job_failed_items`, `list_mounts`, `mount_snapshot`, `undo_plan`, `unmount_snapshot`
          - `lib/components/RemotesTab.svelte`: `add_backend`, `cancel_cloud_transfers`, `copy_backend_to_local`, `copy_local_to_backend`, `portable_credentials_lock`, `portable_credentials_status`, `portable_credentials_unlock`, `remove_backend`, `render_offload_template`, `test_backend_connection`, `update_backend`
          - `App.svelte`: `eject_volume`, `eula_status`, `pending_resumes`, `queue_boost_job`, `queue_clear_boost`, `remove_job`, `sidecar_create`, `trash_delete`, `undo_last_candidate`
          - `lib/components/RepositoryWizard.svelte`: `repository_add_key`, `repository_change_password`, `repository_connect`, `repository_create`, `repository_disconnect`, `repository_generate_recovery_key`, `repository_list_keys`, `repository_remove_key`, `repository_set_active`
          - `lib/stores.ts`: `copy_rivals_list`, `enumerate_tree_files`, `list_jobs`, `queue_set_f2_mode`, `repository_list`, `shell_take_pending`, `show_desktop_notice`, `sidecar_verify`, `tasks_list`
          - `lib/components/MergeCompare.svelte`: `merge_audio_compare`, `merge_image_blend`, `merge_image_compare`, `merge_pdf_compare`, `merge_psd_layers`, `merge_video_compare`, `merge_video_thumbnails`
          - `lib/components/PluginsTab.svelte`: `plugin_disable`, `plugin_enable`, `plugin_grant_capability`, `plugin_install_from_file`, `plugin_install_from_url`, `plugin_list`, `plugin_revoke_capability`
          - `lib/components/DropStack.svelte`: `dropstack_add`, `dropstack_clear`, `dropstack_copy_all_to`, `dropstack_list`, `dropstack_move_all_to`, `dropstack_remove`
          - `lib/components/MobilePanel.svelte`: `mobile_pair_start`, `mobile_pair_status`, `mobile_pair_stop`, `mobile_revoke`, `mobile_send_test_push`, `mobile_validate_broker`
          - `lib/components/ConflictBatchModal.svelte`: `add_conflict_rule`, `current_conflict_rules`, `quick_hash_for_collision`, `save_conflict_profile`, `thumbnail_for`
          - `lib/components/FavoritesPanel.svelte + lib/components/window/TargetTab.svelte`: `favorites_list`, `favorites_recent_pairs`, `favorites_remove`, `favorites_save`
          - `lib/components/ProvenanceTab.svelte`: `provenance_export_public_key`, `provenance_import_key`, `provenance_key_status`, `provenance_keygen`
          - `lib/components/SanitizeTab.svelte`: `sanitize_capabilities_cmd`, `sanitize_free_space_trim`, `sanitize_list_devices`, `sanitize_run`
          - `App.svelte + lib/components/window/RunningHead.svelte`: `cancel_job`, `pause_job`, `resume_job`
          - `lib/components/ConflictProfilesSection.svelte`: `delete_conflict_profile`, `list_conflict_profiles`, `set_active_conflict_profile`
          - `lib/components/RestoreModal.svelte`: `restore_paths`, `restore_preview`, `snapshot_tree`
          - `lib/components/SchedulerPanel.svelte`: `schedule_list`, `schedule_remove`, `schedule_save`
          - `lib/i18n.ts`: `available_locales`, `system_locale`, `translations`
          - `lib/mobile-transport.ts`: `mobile_handle_remote_command`, `mobile_pair_commit`, `mobile_pair_sas`
          - `lib/components/DropStagingDialog.svelte + lib/components/FileListImportModal.svelte + lib/components/HistoryDrawer.svelte + lib/components/PasteChooserModal.svelte + lib/components/ResumePromptModal.svelte + lib/components/window/JobPane.svelte + lib/stores.ts`: `start_copy`, `start_move`
          - `lib/components/ErrorLogDrawer.svelte`: `clear_error_log`, `error_log_export`
          - `lib/components/EulaGate.svelte`: `eula_accept`, `eula_decline_quit`
          - `lib/components/FileListImportModal.svelte`: `filelist_plan`, `filelist_prepare_dirs`
          - `lib/components/FilenameDoctorPanel.svelte`: `filename_doctor_apply`, `filename_doctor_scan`
          - `lib/components/Footer.svelte`: `post_completion_action`, `salvage_copy`
          - `lib/components/Header.svelte`: `current_shape_rate`, `filelist_import`
          - `lib/components/Header.svelte + lib/components/window/CompactView.svelte`: `cancel_all`, `pause_all`
          - `lib/components/PasteChooserWindow.svelte`: `paste_choice_request`, `paste_choose`
          - `lib/components/ResumePromptModal.svelte`: `discard_all_resumes`, `discard_resume`
          - `lib/components/TotalsDrawer.svelte`: `history_daily`, `history_totals`
          - `lib/components/window/TargetTab.svelte`: `list_drives`, `open_folders`
          - `App.svelte + lib/components/DetailsDrawer.svelte`: `reveal_in_folder`
          - `App.svelte + lib/components/FirstRunCopyHandler.svelte + lib/components/SettingsModal.svelte + lib/components/window/OptionsTab.svelte + lib/stores.ts`: `get_settings`
          - `lib/components/ConflictBatchModal.svelte + lib/components/MergeCompare.svelte + lib/components/SyncDrawer.svelte`: `merge_detect`
          - `lib/components/ConflictBatchModal.svelte + lib/job-extras.ts`: `resolve_collision`
          - `lib/components/CopyRivalsDialog.svelte`: `copy_rivals_remove`
          - `lib/components/DropStagingDialog.svelte`: `path_metadata`
          - `lib/components/EngineChoice.svelte`: `explorer_icon`
          - `lib/components/ErrorLogDrawer.svelte + lib/components/window/LogTab.svelte`: `error_log`
          - `lib/components/ErrorModal.svelte + lib/components/ErrorPromptDrawer.svelte`: `retry_elevated`
          - `lib/components/ErrorModal.svelte + lib/components/ErrorPromptDrawer.svelte + lib/job-extras.ts`: `resolve_error`
          - `lib/components/FileActivityList.svelte + lib/components/Footer.svelte + lib/components/Header.svelte + lib/components/ProgressBar.svelte + lib/components/window/CompactView.svelte + lib/components/window/RunningHead.svelte + lib/components/window/StatusTab.svelte + lib/stores.ts + lib/types.ts`: `globals`
          - `lib/components/FirstRunCopyHandler.svelte + lib/components/SettingsModal.svelte + lib/components/window/OptionsTab.svelte`: `update_settings`
          - `lib/components/Footer.svelte + lib/components/HistoryDrawer.svelte + lib/components/window/JobPane.svelte + lib/job-extras.ts`: `reaudit_run`
          - `lib/components/HashInspectorModal.svelte`: `hash_parse_digest`
          - `lib/components/HashInspectorModal.svelte + lib/stores.ts + lib/types.ts`: `hash_inspect`
          - `lib/components/Header.svelte + lib/components/RemotesTab.svelte`: `active_cloud_transfer_count`
          - `lib/components/Header.svelte + lib/components/ResumePromptModal.svelte + lib/components/window/CompactView.svelte`: `resume_all`
          - `lib/components/HistoryDrawer.svelte + lib/components/LibraryDrawer.svelte`: `mount_backend_name`
          - `lib/components/HistoryDrawer.svelte + lib/components/TotalsDrawer.svelte + lib/components/window/HistoryRail.svelte`: `history_clear_all`
          - `lib/components/HistoryDrawer.svelte + lib/components/window/HistoryFiles.svelte + lib/components/window/LogTab.svelte`: `history_items`
          - `lib/components/HistoryDrawer.svelte + lib/components/window/HistoryRail.svelte`: `history_search`
          - `lib/components/HistoryDrawer.svelte + lib/components/window/HistoryRail.svelte + lib/components/window/JobPane.svelte`: `history_rerun`
          - `lib/components/JobListTabs.svelte`: `queue_merge`
          - `lib/components/JobListTabs.svelte + lib/stores.ts`: `queue_list`
          - `lib/components/JobRow.svelte`: `file_icon`
          - `lib/components/LibraryDrawer.svelte + lib/components/RemotesTab.svelte`: `list_backends`
          - `lib/components/MergeCompare.svelte + lib/components/SettingsModal.svelte`: `merge_ffmpeg_status`
          - `lib/components/MobileOnboardingModal.svelte`: `mobile_onboarding_dismiss`
          - `lib/components/MobileOnboardingModal.svelte + lib/components/MobilePanel.svelte`: `mobile_onboarding_qr`
          - `lib/components/PasteChooserModal.svelte + lib/stores.ts`: `system_paste`
          - `lib/components/PreflightModal.svelte`: `path_total_bytes`
          - `lib/components/PreflightModal.svelte + lib/components/window/TargetTab.svelte`: `destination_free_bytes`
          - `lib/components/PreflightReportButton.svelte`: `export_preflight_report`
          - `lib/components/SettingsModal.svelte + lib/components/window/OptionsTab.svelte`: `default_settings`
          - `lib/components/SettingsModal.svelte + lib/stores.ts`: `queue_get_pinned`
          - `lib/components/SubsetPickerModal.svelte`: `path_sizes_individual`
          - `lib/components/TaskCenter.svelte`: `task_cancel`
          - `lib/components/UndoPreviewModal.svelte`: `undo_apply`
          - `lib/components/window/HistoryRail.svelte`: `history_delete`
          - `lib/theme.ts`: `caption_set`
          - `splash/Splash.svelte`: `splash_finished`
          - reached by no window (3), each said why:
            `compute_tree_diff`: for the owner: only TreeDiffPreview.svelte calls it, and no window loads that
            `list_directory`: for the owner: only DestinationPicker.svelte calls it, and no window loads that
            `list_roots`: for the owner: only DestinationPicker.svelte calls it, and no window loads that
          <!-- /wiring list -->
          **The map made strict (2026-11-18, evening):** `wiring-map.mjs`
          counted a command as reached when any file under `src/` named it,
          comments and unmounted components included. It now follows the
          imports from each window's entry script (`index.html`,
          `dropstack.html`, `paste-chooser.html`, `splash.html`) and reads
          code without its comments, and `--strict` fails on any unwired
          command or file no window loads unless `e2e/app/wiring.json`
          says why. It found: `CollisionModal.svelte`, superseded by the
          conflict batch dialog (removed); `queue_route_job`, named only in
          comments (retired from the bridge; `start_copy` routes every job
          through the same registry); and two features never mounted since
          they were written, for the owner: the Phase 29 spring-loaded
          folder browser (`DestinationPicker.svelte`, `list_roots`,
          `list_directory`) and the Phase 41 pre-copy preview
          (`TreeDiffPreview.svelte`, `compute_tree_diff`). Controls that
          said other than they did: a remote's Edit labelled "Save
          backend"; the Tasks center's Cancel on work that never stops;
          the phone onboarding promised starting copies and secure deletes
          from the phone, which it cannot (reworded in 18 languages: it
          follows, pauses, resumes, cancels and re-runs). **The Drop Stack
          window**, opened only from the tray, never loaded its
          translations: every message showed as its key
          (`{dropstack-window-title}`), found by the WebKit leg's new
          `dropstack.stack` and fixed (`initI18n` at mount); its empty hint
          promised a job row's right-click "Add to Drop Stack" that no menu
          has (reworded in 18 languages).
          The command line's five stubs are for the owner (part 2).
          **Two panels saved on the click** (found 2026-11-18): Settings →
          Drive queues saved each group as it was edited
          (`queue_set_affinity`), and General's tray destinations were pinned
          and unpinned on the click, against the fleet's *nothing saved
          before Apply or OK*. Both are now drafts of the dialog, as the
          ffmpeg preference is: shown while choosing, sent by Apply or OK
          through their own commands, put back by Cancel and Escape, emptied
          by Restore Defaults, marked by their tab's dot
          (`SettingsModal.svelte`, `QueueAffinityPanel.svelte`). Proven red
          then green in WebKit (`settings.tray-pins`, `settings.drive-queues`:
          no command before Apply); the app leg's `@settings.tray-pins` and
          `@settings.drive-queues` now hold it on the release build.
          **The settings sweep (2026-11-18, afternoon):** of the 54
          preferences the dialog saves, these were read by nothing, and
          are now honoured, each with a test watched failing first:
          Log level (the tracing filter; `FREALLY_LOG` still overrides),
          Single instance (the plugin only when on), History retention
          (rows past its days purged once a start), the history's
          Database path (`startup_settings.rs`); **Preserve ACLs** on
          Windows (a file's own DACL entries, and its inheritance block,
          copied onto the copy: `freally-platform/src/nt_acl.rs`, through
          the engine's metadata pass, and on its own even with the
          security-metadata switch off; shown on Windows only, the POSIX
          switch does it elsewhere; its "(Phase 14)" label tail gone);
          the Options tab's "Owner and audit" box, which only ever
          switched the metadata streams, now says "Security metadata";
          **Notify on job completion** (Settings → Shell, on by default):
          a job that ends while the window is not in front asks the
          system for its notice (`tauri-plugin-notification`,
          `completion-notice.ts`), none in front or with it off. Left as
          they are, with why: the dedup prescan / mode / hard-link
          policy and telemetry have no control and no reader (internal
          defaults, nothing a person can set).
          **A hang the app leg found (2026-11-18, 13:54 run):** a job
          cancelled while one of its questions (a clash, or an error to
          retry or skip) was still open waited on it forever, holding
          its queue: every copy after it hung (18 reds, all after the
          first). The engine's question now waits for its answer *or*
          the job's cancellation (`CopyControl::cancelled`), at all three
          places one is asked; the conflicts test answers each clash as
          it is asked (four are open at a time, in no set order).
          **The review's later finds (2026-11-18, afternoon),** each fixed
          with a test watched failing first unless said:
          (1) **moves:** a move that could not be one rename (another
          drive) copied the tree, then deleted the *whole* source, so a
          clash skipped (the destination kept its old file) or a file
          that failed lost its only copy; it also ran on the default
          choices, not the job's; a folder moved into one already there
          failed instead of merging; one file moved onto another replaced
          it unasked. Now a move goes file by file when it must, each
          answered by the job's clash, error and filter choices, and only
          a file really moved leaves its source (`move_one`); the trash
          move keeps its source when anything was skipped or failed;
          (2) **one file copied** onto a folder that has it replaced it
          unasked (`copy_file` never looked at the clash policy): now
          `copy_file_resolving`; (3) **sync** wrote, deleted and settled
          through a link or junction on the side being written, out of
          the pair: refused (`refuse_links`); (4) **the phone's** History
          panel and Re-run always answered "not ready": wired to the
          desktop's own; (5) **a cancelled job's questions** stayed in the
          window and in the error registry: let go; (6) **the tray menu**
          was English in every language: its words now follow Settings,
          rebuilt when the language changes. **For the owner:** the
          recovery page's per-file download can never find a file
          (nothing stores one by its destination path) and its Restore
          only records a "running" job nothing runs; a favorite's
          Shortcut is saved and never registered; an overwrite that fails
          midway loses the old file (the copy writes in place) — a
          write-to-temporary-then-rename for the next phase.
    - [ ] **part 4** the release app tested in full, on release builds
          only: the full CDP app leg (17.5k) on the owner's PC, the
          WebKit leg (17.5l) in the Linux container; what neither
          reaches becomes a named `Live-To-Do-List.md` row.
          **Build 4's leg (2026-11-18, 19:09, 108 features):** 32 of 39
          gates green; main pass 97 passed, 9 red in 12.9 min (build 3:
          88 and 6 in 9.6 min); every command now driven or said why not.
          Four of the reds were the app's: a sync pass cancelled while it
          reads its folders went on reading (the scan never asked);
          Preserve ACLs still did nothing on a copy the native fast path
          made (`copy_file` returned before the metadata step); the
          Remotes tab's offload template was refused for every remote (the
          command took the engine's `Backend`, not the window's form: the
          box then showed the error as if a template); the tray
          destinations' collapsed list (fixed already for build 5). The
          rest were the specs' own: a copy left running into the next spec,
          a toast left into the next guard, the credential file locked at a
          cleanup, the Settings bar's Cancel named twice, the sanitize
          probe unelevated, the crash box already on, and the restart's copy
          finishing before the kill. A sync pass of 4,500 files still takes
          100 s in the app (`@sync.pause`, 1.8 min) against 17.6 s alone:
          not the window's events; still open.
    - [ ] **part 5 — `Live-To-Do-List.md` for quality assurance, ticked
          from the runs** (owner, 2026-11-16: *"only things that need
          human touch should be my tasks"*; *"mark off any tasks from
          the Live-To-Do that you can prove with the cdp and ensure that
          any that need human intervention or me watching are labeled as
          so and moved to the top"*). Rebuilt from
          `QualityAssuranceChecklist.md` and part 4's runs: each row a
          passing spec proves ticked, naming the spec and the run;
          nothing ticked on a guess; the rows left labeled *needs you*,
          *needs you watching* or *another OS*, the first two at the
          top, each with why; the counts at its top. Verify: a check
          that every open row carries a label and every ticked row
          names a spec that exists in `e2e/app/coverage.json`. Feature
          roadmap: FFM-L16.
    - [ ] **part 6 — THE OWNER'S GUIDED PASS** (owner, 2026-11-16; ⛔
          *THE OWNER'S GUIDED PASS* above; Freally Wavelyne's TASK-533A
          is the reference). After part 5, on the installed release
          build. `--guided-test` on the release app; watch mode the
          default; `apps/freally-ui/e2e/guided/steps.json`, one step
          per open *needs you* or *needs you watching* row; OK /
          Something's wrong / Skip / Back, Let me try / Watch again;
          answers kept and resumed; `Live-To-Do-List.md` updated after
          every row. Verify: a unit test that the step list covers
          every open *needs you* and *needs you watching* row once and
          none twice; the app leg's `@shell.guided.watch` (each step's
          loop runs twice and stops on OK) and `@shell.guided` (three
          steps: OK, Something's wrong, Back; Let me try and Watch
          again; the results file and the Live-To-Do counts read back).
          Feature roadmap: FFM-L17.
          ⏳ **2026-11-18: built** (on Freally MIDI Master's TASK-228E, the
          fleet's first): `pnpm test:guided` (`scripts/e2e-app.mjs
          --guided-test`) starts the release app on a scratch profile of its
          own and runs `e2e/guided/guided.spec.ts` against it. The box is put
          over the window through the DevTools protocol (a shadow root; the
          shipped page carries none of it): where the step is, what it needs
          of him, its words, what the app shows; OK (Enter), Something's
          wrong (a note; a screenshot taken), Let me try / Watch again, Back,
          Later. The steps are §1's open rows read from the private list
          when the pass starts (`scripts/guided/steps.mjs`; a row's indented
          lines read as one; another OS's rows counted, never asked), so no
          row is copied into the repository. Five rows are shown by the app
          over and over (`e2e/guided/routines.ts`, matched on the row's words
          by `setups.json`: the title bar in both themes, the keys and
          switches, the sounds, the 18 locales, the dialog blur); the rest
          are asked. Nothing shown quits, deletes or opens a system dialog
          (a key is pressed and slid off; Settings left by Escape, its
          Cancel). Answers go to `private/guided-results.json` (git-ignored)
          as given; an OK ticks the row and ends it *Tested by the owner on
          Windows, <date> (the guided pass).*, something wrong marks it ❌
          with his note (asked again once the mark is taken off); §1's counts
          rewritten after each. Tests: `tests/unit/guided.test.ts` (8, with
          the real list's rows each a step once and none twice) and the app
          leg's `62-guided.spec.ts` (`@shell.guided.watch`, `@shell.guided`).
          ⚠ Open: he runs it (needs him).
        ⛔ **Parts 5 and 6 are closeout work, not built before it**
        (owner, 2026-11-16, relayed by the `Havoc Software` session:
        *"put them in their closeouts for now"*; *"in the closeouts for
        v1.0.0 RC for every app"*).
  - [ ] **17.5h — Phase closeout.** The Standing Per-Phase Rules in
        full — docs, 18-locale i18n, smoke test
        `tests/smoke/phase_17_5_family_look.rs` (every shared file
        against its manifest, every WAV's length against
        `motion.json`), a green build, the commit and the push — with
        the 2026-07-15 `/simplify` + `/code-review` +
        `/security-review` pass, `cargo deny` clean and
        `docs/documentation.html` current. Then the feature roadmap's
        Build 11.5 · `v0.31.0` ships.
- [x] **Phase 18 — 1.0 polish & launch scaffolding.** End-to-end
      smoke test `tests/smoke/phase_18_e2e.rs` + per-OS wrappers;
      50-file default / 10 000-file `FREALLY_PHASE18_FULL=1` mode
      (the literal phase brief). Engine-level round-trip: seed →
      `copy_tree` with BLAKE3 verify → in-memory history DB
      (`record_start` / `record_item` / `record_finish`) →
      `search` + `export_csv` → `shred_tree` source → assert
      final state. `install` / `uninstall` remain manual against
      the tagged release artifacts per
      `docs/RELEASE_CHECKLIST.md`. Maintainer-local planning docs
      shipped under `.gitignore`: `docs/USER_GUIDE.md`,
      `docs/DEVELOPER_GUIDE.md`, `docs/FAQ.md`,
      `docs/RELEASE_CHECKLIST.md`, `docs/blog/<date>-freally-1.0.md`
      (launch blog + HN / r/rust / r/software snippets),
      `docs/site/mkdocs.yml` + per-page scaffold for the public
      docs site. README polish joins the phase 18 smoke to the
      per-phase list.
      **Still owner-authored (deliberate):** icon design (user
      has these already), screenshots (captured via Claude Code
      Desktop during the release checklist run), the 60-second
      demo GIF, the actual `git tag v1.0.0`, release CI run, and
      the HN / r/rust / r/software posts. All tracked in
      `docs/RELEASE_CHECKLIST.md` as explicit tick boxes.
      ⚠ **Phase 17.5 (the Freally family look) was inserted before this
      phase on 2026-10-01** (Mike: *"before v1.0.0"*): the
      `git tag v1.0.0` above waits for it.

---

## Guide 2 — Beyond 1.0 (Phases 19–53)

Below is the roadmap for `freally-file-manager-Build-Prompts-Guide2.md`. Each phase
ships under the same Standing Per-Phase Rules: docs + 18-locale i18n + smoke
test + green build + Conventional-Commits commit + GitHub push + changelog.
Tick the box only when CI is green and the smoke test exits 0.

### MUST HAVE block (Phases 19–40)

- [x] **Phase 19a — Disk-backed file enumeration (TeraCopy-compatible scan
      database).** `freally_core::scan` module backed by per-job SQLite
      `scan-<uuid>.db` under `<config-dir>/scans/` plus a `main.db`
      index (`active_scans` table). Streaming enumerator pumps entries
      through a bounded mpsc (capacity 1024); DB-writer batches 1 000
      rows per `BEGIN … COMMIT` and updates `scan_progress` atomically
      with each batch. Optional BLAKE3 on-the-fly hashing via a pool of
      parallel hash workers gated by `ScanOptions::hash_during_scan`.
      Pause / resume / cancel mirror the engine's `CopyControl`
      pattern. New public `freally_core::copy_tree_from_scan` reads
      from the cursor with no second walk (smoke-test-verified: a
      marker file added after scan completion is excluded from the
      destination). New `ScanSettings` in `freally-settings`
      (`hash_during_scan` / `database_path` /
      `auto_delete_after_days` / `max_scans_to_keep`), IPC
      commands (`scan_start` / `scan_pause` / `scan_resume` /
      `scan_cancel` / `scan_list_unfinished`), eight `EVENT_SCAN_*`
      bus constants, and 12 new Fluent keys across all 18 locales
      (English source + 17 MT-flagged drafts; total key count 360).
      Smoke test `tests/smoke/phase_19a_scan_db.rs` (5 cases, ~1.4 s
      at the 2 000-file default; scale to 100 000 via
      `FREALLY_PHASE19A_FULL=1`) covers row-count + stats + RSS
      under 200 MiB, pause + cancel + resume to full row count with
      zero duplicates, cursor-driven copy, `rel_path ASC` cursor
      order, and `content_hash` population.
- [x] **Phase 19b — Snapshot-source for locked files.** `freally-snapshot`
      crate with VSS (Windows), ZFS, Btrfs, and APFS local-snapshot
      backends and a stable `SnapshotKind` / `SnapshotHandle` /
      `capabilities` / `create_snapshot` / `translate_path` API. The
      privileged Windows work runs in a sibling binary
      `freally-helper-vss` spawned via `Start-Process -Verb RunAs`
      (UAC); main ↔ helper speak newline-delimited JSON-RPC over two
      named pipes (`hello` / `create` / `release` / `shutdown`). When
      the parent is already elevated, an in-process PowerShell +
      `Win32_ShadowCopy::Create` fallback skips the helper. Engine
      wiring: `CopyOptions::on_locked: LockedFilePolicy
      { Retry, Skip, Snapshot, Ask }` (default `Retry` preserves the
      Phase 14 3-retry sharing-violation backoff),
      `CopyOptions::snapshot_hook: Option<Arc<dyn SnapshotHook>>`
      implemented by `freally_snapshot::FreallySnapshotHook`, and
      `CopyEvent::SnapshotCreated { kind, original, snap_mount }` so
      the UI can render a "📷 Reading from <kind> snapshot" badge.
      Settings: new "When a file is locked" select on the Transfer tab
      (Ask / Retry / Skip / Use snapshot) round-tripped via
      `TransferSettings::on_locked`. 12 new Fluent keys across all 18
      locales (English authoritative + 17 MT-flagged drafts). Smoke
      test `tests/smoke/phase_19_snapshot.rs` (6 cases,
      cross-platform hook-trait contract + engine plumbing; real VSS /
      Btrfs / APFS cases gated behind `FREALLY_PHASE19B_*` env vars).
      No new third-party crates — the `windows` crate (0.61.3) was
      already in the tree via Phase 6.
- [x] **Phase 20 — Crash/reboot resume with WAL journal.** New crate
      `freally-journal` (redb-backed, MIT/Apache-2.0). Public API:
      `Journal::open`/`open_default`, `begin_job`, `checkpoint`,
      `finish_file`, `finish_job`, `unfinished`, `resume_plan`,
      `delete_job`. Engine wiring: `CopyOptions::journal:
      Option<Arc<dyn JournalSink>>` + `CopyOptions::journal_file_idx`,
      a per-50ms checkpoint cadence carrying the running BLAKE3 of
      consumed source bytes, `sync_data` on the dst before each
      checkpoint commit so `bytes_done` is bounded above by what's
      durable on disk, and a new `decide_resume` probe that runs
      before `copy_file` opens dst — emitting
      `CopyEvent::ResumeAborted { reason, offset }` on every
      prefix-hash mismatch path. Tauri: journal opened at app start
      (best-effort), `AppState::startup_unfinished` populated, 3 new
      IPC commands (`pending_resumes`, `discard_resume`,
      `discard_all_resumes`), runner allocates a `JobRowId` per
      queued job + attaches `FreallyJournalSink`. UI: new
      `ResumePromptModal.svelte` (per-row resume / discard + bulk
      header) and Settings → General → "Auto-resume interrupted jobs
      without prompting". 8 new Fluent keys across all 18 locales
      (English authoritative + 17 MT-flagged drafts; total key count
      381). Smoke test `tests/smoke/phase_20_resume.rs` spawns the
      test binary as a child copying 256 MiB (2 GiB with
      `FREALLY_PHASE20_FULL=1`), kills at ~50%, reopens the journal
      in-process, asserts mid-copy progress + resume-to-completion +
      dest hash matches source. Third-party crate added: `redb`.
- [x] **Phase 21 — Bandwidth shaping with schedule + auto-throttle.**
      New crate `freally-shape` with a GCRA token bucket via `governor`
      (MIT), rclone-style time-of-day + day-range schedule parser, and
      `current_network_class` / `current_power_state` probes for the
      auto-throttle table (stubbed to Unmetered / PluggedIn in Phase 21
      — the per-OS bridges for `INetworkCostManager` /
      `NWPathMonitor` / NetworkManager DBus / `battery` land in Phase
      31). Engine wiring via `CopyOptions::shape: Option<Arc<dyn
      ShapeSink>>`; the engine calls `shape.permit(read_len).await`
      after every buffered read. `Shape::set_rate` hot-swaps the live
      bucket via `arc-swap` without blocking in-flight permits. Tauri
      shell owns a single `Arc<Shape>` in `AppState` + spawns a tokio
      minute-tick task that re-evaluates the effective rate from the
      user's `NetworkSettings` (mode: Off / Fixed / Schedule, plus
      auto-throttle rules keyed on metered / battery / cellular).
      Header strip gets a "🔻 30 MB/s · scheduled" badge fed by a new
      `shape-rate-changed` event; Settings grows a "Network" tab with
      mode selector, fixed-cap input, schedule textarea
      (live-validated via `validate_schedule_spec` IPC), and per-
      condition auto-throttle rows. 24 new Fluent keys across all 18
      locales (English authoritative + 17 MT-flagged drafts).
      `freally-shape` unit tests + smoke test
      `tests/smoke/phase_21_shape.rs` (256 MiB at 32 MiB/s landing in
      the spec's 7–9 s window, mid-copy swap to 8 MiB/s, rclone-
      canonical schedule parse). Third-party crates added: `governor`
      (MIT), `arc-swap` (MIT/Apache-2.0), `chrono` (MIT/Apache-2.0 —
      already transitive).
- [x] **Phase 22 — Aggregate conflict dialog v2.** New
      `freally-settings` module `conflict_profile` carrying the
      `ConflictRule` / `ConflictProfile` / `ConflictProfileSettings`
      types (five rule resolutions: Skip / Overwrite /
      OverwriteIfNewer / OverwriteIfLarger / KeepBoth) +
      glob-first + fallback matching via `globset`; new
      `ConflictProfileSettings` field on `Settings` round-trips
      through the existing TOML + ProfileStore paths. UI-layer
      `CollisionRegistry` gains `seed_rules` / `append_rule` /
      `consult_rules` / `rules_for` / `clear_job` methods + a
      runner translator that maps rule-level decisions into the
      engine's four-variant `CollisionResolution` (peeking
      metadata for the newer/larger branches, generating `_2`
      / `_3` names for KeepBoth). Runner consults the active
      profile before raising any `CopyEvent::Collision` and emits
      a new `collision-auto-resolved` IPC event with the matched
      pattern + chosen resolution so the aggregate dialog renders
      "✓ via rule '*.docx → newer'" rows without a prompt.
      New IPC surface: `thumbnail_for` (image decode → PNG
      base64 data URL via the `image` crate; PDF / video / office
      fall through to the Lucide icon the existing `FileKindIcon`
      already renders — pure-Rust video / PDF rasterization is
      out of scope, documented in the thumbnail module), plus
      `add_conflict_rule` / `current_conflict_rules` /
      `list_conflict_profiles` / `save_conflict_profile` /
      `delete_conflict_profile` / `set_active_conflict_profile`.
      New Svelte `ConflictBatchModal.svelte` — virtualized left
      rail with 36 px thumbnails + per-row state badge, 200×200
      detail pane with source/destination metadata, bulk bar for
      "Apply to selected / this extension / matching glob / all
      remaining" with per-action Skip / Overwrite / Newer wins /
      Larger wins / Keep both, "Save these rules as profile…"
      that round-trips through `ProfileStore`. 24 new Fluent
      keys across all 18 locales (English authoritative + 17
      MT-flagged drafts; total key count 453). Smoke test
      `tests/smoke/phase_22_conflict_batch.rs` seeds exactly the
      brief's 50-collision mix (20 `*.txt` / 15 `*.docx` /
      10 `*.jpg` / 5 `*.dat`), runs `copy_tree` with
      `CollisionPolicy::Prompt` + an in-test simulator mirroring
      the runner's rule translator, asserts 20 skipped + 15
      newer-wins overwrites + 15 keep-both siblings, round-trips
      the profile through both `settings.toml` and
      `settings-profiles/Imports.json`, and confirms zero prompts
      surface on the second run with the saved profile active.
      Third-party crates added: `image` (MIT) + `base64` (MIT OR
      Apache-2.0) — both already in the workspace Cargo.lock
      transitively. The Phase 8 `CollisionModal.svelte` is left
      in the tree as a legacy fallback; App.svelte now mounts
      `ConflictBatchModal` in its place.
- [x] **Phase 23 — Sparse file preservation everywhere.** New
      `freally_core::sparse` module (pure-safe surface: `ByteRange`,
      `SparseOps` trait, `DenseOnlySparseOps` fallback,
      `SparsenessMismatch`, `allocated_bytes`) with the platform-
      specific unsafe code isolated in `freally_platform::sparse`
      (`PlatformSparseOps`) behind the same hook pattern the
      fast-copy / shape / snapshot / journal slots already use.
      Linux / macOS implementation calls `lseek(2)` with `SEEK_DATA`
      / `SEEK_HOLE` via `libc`; Windows issues
      `FSCTL_QUERY_ALLOCATED_RANGES` + `FSCTL_SET_SPARSE` via
      `windows-sys`. Engine wiring in `freally_core::engine`: new
      `CopyOptions::preserve_sparseness: bool` (default `true`) +
      `CopyOptions::sparse_ops: Option<Arc<dyn SparseOps>>`; when
      both are set, the pre-flight detects source extents, probes
      destination FS support, and diverts to a sparse-aware copy
      path (`copy_file_sparse_aware`) that pre-sizes the dst via
      `set_len`, marks it sparse (NTFS FSCTL, no-op on Unix), and
      seeks-copies only the allocated extents so holes are preserved
      by omission. exFAT / FAT32 / HFS+ destinations emit
      `CopyEvent::SparsenessNotSupported { dst_fs }` once and fall
      through to the dense path. Post-copy sanity check asserts the
      dst's allocated footprint doesn't balloon past the source's
      plus a 1 MiB cluster slop; a regression raises typed
      `CopyErrorKind::SparsenessMismatch`. UI: new
      "Preserve sparse files" checkbox on the Transfer tab
      (default on, with explanatory tooltip) wired through
      `TransferSettings::preserve_sparseness`, the IPC `TransferDto`
      mirror, and the runner's `apply_options`. The runner attaches
      `PlatformSparseOps` at enqueue time so every copy inherits the
      platform hook without bespoke configuration. Tauri event
      forwarder surfaces `sparseness-not-supported` to the frontend.
      7 new Fluent keys across all 18 locales (English authoritative
      + 17 MT-flagged drafts, total key count 436):
      `err-sparseness-mismatch`, `settings-preserve-sparseness`,
      `settings-preserve-sparseness-hint`,
      `sparse-not-supported-title`, `sparse-not-supported-body`,
      `sparse-warning-densified`, `sparse-warning-mismatch`. Smoke
      test `tests/smoke/phase_23_sparse.rs` (2 cases, ~1.9 s):
      seeds a 100 MiB sparse file with 1 MiB @ 0 + 1 MiB @ 99 MiB,
      copies via `copy_file` with `PlatformSparseOps` attached,
      asserts byte-for-byte equality (BLAKE3 match covers the holes
      reading as zeros on both sides) + sparse dst allocation
      (≤ 8 MiB on hosts where the seed landed as sparse on disk) +
      a dense-disabled regression guard; runs on every host and
      relaxes the strict allocation check on filesystems that
      densified the seed. Reflink continues to preserve sparseness
      for free because `reflink-copy` shares extents — the sparse
      pathway is additive, not a replacement.
- [x] **Phase 24 — Security metadata preservation.** New
      `freally_core::meta` module with the pure-safe surface
      (`MetaSnapshot` / `NtfsStream` / `XattrEntry` / `PosixAclBlob` /
      `SeLinuxContext` / `FileCaps` / `ResourceForkBlob` /
      `FinderInfoBlob` / `MetaPolicy` / `MetaApplyOutcome` /
      `MetaOps` trait + `NoopMetaOps` stub) and the platform-specific
      unsafe code isolated in `freally_platform::meta::PlatformMetaOps`.
      Windows captures + replays NTFS Alternate Data Streams via
      `FindFirstStreamW` + the `:streamname` read/write surface
      (Mark-of-the-Web `Zone.Identifier` round-trips so SmartScreen
      and Office Protected View keep firing on copied downloads).
      Linux / macOS use the `xattr` crate (MIT/Apache-2.0) for
      `user.*` / `security.*` / `system.posix_acl_*` / `trusted.*` /
      `com.apple.*`; the macOS resource fork at
      `<file>/..namedfork/rsrc` is captured separately. Engine wiring
      via `CopyOptions::preserve_security_metadata` (default on),
      `CopyOptions::meta_policy` (per-toggle gate including MOTW),
      `CopyOptions::meta_ops`. Cross-FS destinations that can't hold
      the foreign metadata fall through to an `._<filename>`
      AppleDouble v2 sidecar (when
      `MetaPolicy::appledouble_fallback` is on) and the engine emits
      `CopyEvent::MetaTranslatedToAppleDouble { ext }`. Settings →
      Transfer subsection "Security metadata" carries five toggles
      (MOTW with explicit security-warning tooltip, POSIX ACLs /
      xattrs, SELinux, macOS resource forks, AppleDouble fallback)
      round-tripped through `TransferSettings`. 12 new Fluent keys
      across all 18 locales (English authoritative + 17 MT-flagged
      drafts; total key count 448). Smoke test
      `tests/smoke/phase_24_meta.rs` (3 cases) seeds the per-OS
      payload — Windows `Zone.Identifier` ADS, Linux user.* xattr,
      macOS `com.apple.metadata:kMDItemWhereFroms` — drives a
      `copy_file` with the platform hook attached, and asserts the
      destination carries the same stream.
- [x] **Phase 25 — Two-way sync with vector-clock conflict detection.**
      New `freally-sync` crate with a per-file vector-clock algorithm
      (`VersionVector` / `VvCompare` — `Equal` / `Descends` /
      `Ancestor` / `Concurrent`) persisted per pair in an
      `.freally-sync.db` redb state store. Public `sync()` entry
      point runs three passes: walk both sides (BLAKE3 + size +
      mtime captured per file), decide per-relpath action via the
      pure `decide_action` matrix (Noop / Copy / Delete /
      KeepConflict, branching on baseline presence + side
      present/absent + content-match vs. baseline), execute copies
      then deletes then conflicts. Concurrent-write /
      delete-edit / add-add / corrupt-equal conflicts preserve the
      loser's content on its own side as
      `name.sync-conflict-YYYYMMDD-HHMMSS-<host>.ext` and propagate
      the winner (by later-mtime, ties to left) to the loser's
      canonical path — both sides surface in the UI for per-file
      resolution. Four modes: `TwoWay` / `MirrorLeftToRight` /
      `MirrorRightToLeft` / `ContributeLeftToRight`.
      Tauri integration: new `syncs` `SyncRegistry` on `AppState`,
      six IPC commands (`list_sync_pairs` / `add_sync_pair` /
      `remove_sync_pair` / `start_sync` / `pause_sync` /
      `cancel_sync`), eight `EVENT_SYNC_*` bus constants
      (sync-started / sync-walk-started / sync-walk-completed /
      sync-action / sync-conflict / sync-completed / sync-cancelled
      / sync-failed). New `freally_settings::SyncSettings`
      (configured pairs list + default mode + host-label override)
      round-trips through the existing TOML persistence.
      `SyncDrawer.svelte` lists pairs with last-run summary
      (`+N / −N / !N`), Add-pair inline form with native folder
      picker, Run Now / Cancel per pair, and a conflict detail view
      with the Keep-left / Keep-right / Keep-both / 3-way-merge
      buttons (3-way is disabled until Phase 53 ships). 44 new
      Fluent keys across all 18 locales (English authoritative + 17
      MT-flagged drafts; total key count 492). Smoke test
      `tests/smoke/phase_25_sync.rs` (6 cases): identical inputs →
      zero actions / zero conflicts; left-edit propagates; edit-
      both → `ConflictKind::ConcurrentWrite` surfaces + loser's
      content preserved on losing side with `-<host>` suffix + next
      sync baselines the concurrent vectors; delete-edit →
      `ConflictKind::DeleteEdit` with editor as winner; move
      models as delete+add (spec-mandated until Phase 52); dry-run
      touches nothing. 45 unit tests cover the vector-clock
      algebra, walker relpath normalisation, db round-trips, and
      the conflict matrix. Third-party crates added: `walkdir`
      (MIT/Unlicense — already transitive); `chrono` (MIT/Apache —
      already in the workspace); `uuid` with `v4` feature
      (MIT/Apache-2.0 — previously a transitive dep, now direct on
      both `freally-sync` and the Tauri crate).
- [x] **Phase 26 — Real-time mirror watcher (edge-case hardened).**
      New `freally-watch` crate (`#![forbid(unsafe_code)]`) wrapping
      `notify::RecommendedWatcher` (ReadDirectoryChangesW on Windows,
      FSEvents on macOS, inotify on Linux) with a pure state-machine
      filter + atomic-save tracker + per-path debounce queue. Public
      API: `Watcher::new(root)` / `Watcher::with_options(root, opts)`,
      `FsEvent { Created / Modified / Removed / Renamed }`, blocking
      `next()` + tokio-native `next_async()`. 
      Edge cases handled: (1) atomic save via KnownTemp tracking +
      two rename shapes (unified `RenameMode::Both` on inotify/FSEvents,
      split `Remove(tmp) + Create(canonical)` on Windows); (2) vim
      swap files (`.foo.swp` / `.swpx` / `.swx`) — filtered; (3) emacs
      lock files (`.#foo`) — filtered; (4) Office owner-locks
      (`~$foo.docx`) — filtered; (5) Office save dance (temp + lock
      + rename) — collapsed via the same atomic-save path; (6) editor
      backups (`foo~` / `foo.bak`) — configurable filter, default
      off; (7) macOS FSEvents directory-coalesce — synchronous
      `read_dir` enumeration + synthetic `Modified` per child;
      (8) Windows ReadDirectoryChangesW overflow — root-wide
      rescan on `is_overflow_error` detection. Per-path debounce
      (default 500 ms) with priority ordering
      `Removed > Renamed > Modified > Created`.
      Sync integration: `SyncPairConfig::live_mirror` toggle +
      new `LiveMirrorRegistry` on `AppState` + three IPC commands
      (`start_live_mirror` / `stop_live_mirror` / `list_live_mirrors`)
      + three bus events (`live-mirror-started` / `live-mirror-stopped`
      / `live-mirror-event`). Runner loop:
      first sync → park on watcher → coalesce 300 ms → re-sync,
      stoppable via `AtomicBool` between iterations.
      UI: `SyncDrawer.svelte` gains a "Start live mirror" / "Stop
      live mirror" toggle per pair + a green pulsing dot +
      "Watching" label when the watcher is active.
      6 new Fluent keys across all 18 locales (English authoritative
      + 17 MT-flagged drafts; total key count 498). Smoke test
      `tests/smoke/phase_26_watch.rs` (4 cases): atomic-save collapses
      `.tmp` renames to `Modified(final)`; `~$test.docx` emits zero
      events; `.note.txt.swp` emits zero events; 200-file burst
      round-trips with < 5 % loss rate. 25 unit tests cover the
      filter classifier, debounce priority matrix, and atomic-save
      tracker's unified + split rename paths. Third-party crate
      added: `notify` 8.x (CC0-1.0 — already on the deny.toml
      allowlist, no gate change needed).
- [x] **Phase 27 — CDC chunk store (FastCDC) for delta-resume + dedup.**
      New `freally-chunk` crate (`#![forbid(unsafe_code)]`) wrapping
      `fastcdc::v2020::FastCDC` (min=512 KiB, avg=1 MiB, max=4 MiB —
      restic's tuning) + BLAKE3 content-addressed pack files under
      `<data-dir>/chunks/packs/pack-<uuid>.pack` with a redb index
      (`chunks` table → 28-byte fixed locator, `manifests` table →
      serde-JSON `Manifest`s, `stats` table for active-pack bookkeeping).
      Public API: `Chunker::{new, default, chunk_file, chunk_bytes,
      chunk_reader}`, `ChunkStore::{open, has, locate, get, put,
      put_manifest, get_manifest, disk_usage_bytes, chunk_count}`,
      `Manifest::{unique_chunks, new_chunks_relative_to}`, `delta_plan`,
      `ingest_file` / `ingest_bytes` / `materialise_file` with
      `IngestStats { chunks_total, chunks_new, chunks_dedup, bytes_new,
      bytes_dedup }`. 1 GiB pack rollover threshold (`PACK_ROLLOVER_BYTES`).
      Engine integration: new `ChunkStoreSink` trait in `freally-core`
      + `CopyOptions::chunk_store: Option<Arc<dyn ChunkStoreSink>>` +
      `CopyEvent::ChunkStoreSavings { savings_bytes }`;
      `freally_chunk::FreallyChunkSink` is the concrete adapter
      (error-swallowing by design — chunk store must never fail a
      copy). Settings: new `ChunkStoreSettings` (`enabled` default off,
      `location_override`, `max_size_bytes` default 20 GiB,
      `prune_older_than_days` default 60). 8 new Fluent keys across
      all 18 locales (English authoritative + 17 MT-flagged drafts;
      total key count 506). Smoke test `tests/smoke/phase_27_chunk.rs`
      (4 cases, ~1.5 s): 100 MiB manifest + materialise round-trip,
      1-byte mutation touches ≤2 new chunks out of ~80 total,
      10×(8 MiB file with 4 MiB shared template) store usage stays
      under 6× a single file's size, and the `Arc<dyn
      ChunkStoreSink>` trait surface works from core's vantage point.
      16 unit tests cover the FastCDC wrapper, pack store (put/get/dedup/
      corrupt-chunk detection/reopen), manifest round-trip, delta plan,
      and the sink. Third-party crates added: `fastcdc` (MIT) —
      already on the deny.toml MIT allowlist; `uuid`, `redb`, `blake3`,
      `directories` all already transitive from earlier phases.
      ROADMAP.md updated in this phase.
- [x] **Phase 28 — Tray-resident Drop Stack.** New
      `apps/freally-ui/src-tauri/src/dropstack.rs` module:
      `DropStackRegistry` with `Arc<RwLock<Inner>>` state + atomic JSON
      persistence at `<config-dir>/dropstack.json` + startup
      revalidation that drops missing paths and surfaces them as
      one-shot toasts. Seven IPC commands (`dropstack_add` /
      `dropstack_remove` / `dropstack_clear` / `dropstack_list` /
      `dropstack_toggle_window` / `dropstack_copy_all_to` /
      `dropstack_move_all_to`) and two bus events (`dropstack-changed`
      on every mutation, `dropstack-path-missing` one per dropped
      path). Tauri integration: `AppState.dropstack` auto-loaded after
      `.manage()`; existing Phase 16 tray menu extended with Show /
      Drop Stack / Quit (no second tray); dedicated `dropstack`
      Tauri window built on-demand via `WebviewWindowBuilder`,
      respects `DropStackSettings::always_on_top`, drag-and-drop
      enabled so Explorer drags land as IPC adds; window capability
      expanded to grant `core:default` + `dialog:default` on the
      `dropstack` label. Svelte layer: new `dropstack.html` +
      `src/dropstack-main.ts` multi-page Vite entry emits
      `dropstack.html` alongside `index.html`;
      `DropStack.svelte` renders empty-state, path list with per-row
      remove, Copy-all-to / Move-all-to buttons (destination picker
      via `@tauri-apps/plugin-dialog`), Clear, inline toasts for
      missing-path events, dark-mode styling, window-level
      `onDragDropEvent` listener to push Explorer-drop paths into the
      stack. New `DropStackSettings { show_tray_icon,
      always_on_top, open_on_start, window_bounds }` round-trips
      through TOML. 14 new Fluent keys (`dropstack-*`) across all 18
      locales (English authoritative + 17 MT-flagged drafts; total
      key count 520). Smoke test `tests/smoke/phase_28_dropstack.rs`
      (4 cases): add + persist + reload round-trip; revalidation
      drops missing paths and surfaces them via `load()`; trimmed
      JSON survives a second cold open; new paths appended after
      reload coexist with the earlier set. Plus 7 new unit tests in
      the dropstack module covering duplicate-skipping, remove +
      clear idempotency, cap trimming (oldest-first at
      `MAX_ENTRIES=2000`), and empty-file first-launch behaviour.
      Drag-out-to-another-app (OS-native drag source) deferred to
      Phase 29 along with the rest of the native DnD polish; Phase 28
      ships the dispatch verbs + drop-onto-folder-inside-main-window
      route as the complete out-path.
- [x] **Phase 29 — Spring-loaded folders + native DnD.** New
      `apps/freally-ui/src/lib/springLoad.ts` Svelte action (macOS-
      Finder-grade 650 ms cascade with descendant-bounce debounce +
      drop/destroy cancel paths), new `DropTarget.svelte` and
      `DestinationPicker.svelte` components, new
      `dragThumbnail.ts` canvas-compositor bound to
      `DataTransfer.setDragImage` (stacked tiles for multi-path
      drags, `+N` badge past 3 items). New
      `freally_settings::DndSettings` (`spring_load_enabled` on,
      `spring_load_delay_ms` 650 — clamped 50..5000 via
      `DND_MIN_SPRING_MS` / `DND_MAX_SPRING_MS` + `effective_spring_ms`,
      `show_drag_thumbnails` on, `highlight_invalid_targets` on)
      round-trips through the existing TOML persistence; new
      `DndDto` on the IPC `SettingsDto` with full from/into
      conversion. Settings → General gains a "Drag and drop"
      subsection with the four knobs. New IPC commands
      `list_directory` + `list_roots` feed the destination-picker
      cascade; `drag_out_stage` validates dropstack paths for the
      drag-out path. Drop Stack rows are now HTML5 draggable with
      themed thumbnails; the OS-native drag-source to external apps
      (IDataObject / NSPasteboardItem / GTK drag-source bridge)
      remains deferred to Phase 29b behind the `tauri-plugin-drag`
      add. Tauri 2's built-in `dragDropEnabled` already wires
      `IDropTarget` on Windows, `NSDraggingDestination` on macOS,
      and GTK DnD on Linux for every drop target in the app. 14 new
      Fluent keys (`settings-dnd-*` + `dropzone-*`) across all 18
      locales (English authoritative + 17 MT-flagged drafts; total
      key count 534). Smoke test `tests/smoke/phase_29_dnd.rs`
      (4 cases): `DndSettings` defaults + TOML round-trip;
      `effective_spring_ms` clamp on too-fast / too-slow /
      in-band; Fluent key presence in `en`; Fluent key parity
      across all 18 locales. The Playwright + tauri-driver e2e
      harness from the brief is explicitly deferred — the
      repository doesn't ship a Playwright setup yet and adding
      one would balloon the smoke-test runtime; the Rust smoke
      covers the DnD layer where the Phase 29 logic lives. No new
      Rust dependencies. Clippy clean (fixed two pre-existing
      Phase-28 warnings in `dropstack.rs` + `lib.rs` — the clippy
      gate hadn't run on the `[skip ci]` phase-28 commit).
- [x] **Phase 30 — Cross-platform path translation.** New
      `freally_core::translate` module (`#![forbid(unsafe_code)]`-clean)
      with `PathPolicy` (TargetOs + NormalizationMode + LineEndingMode +
      ReservedNameStrategy + LongPathStrategy + line-ending extension
      allowlist), `translate_path(src, dst_root, policy) -> Result<
      PathBuf, TranslateError>`, and `translate_content_line_endings`
      for the opt-in text-file CRLF/LF rewrite. Unicode normalization
      via `unicode-normalization` (MIT/Apache-2.0): NFD → NFC when the
      target is Windows or Linux; macOS left as-is (APFS handles both).
      Reserved-name handling covers `CON` / `PRN` / `AUX` / `NUL` /
      `COM0..9` / `LPT0..9` with-or-without extension; `Suffix` appends
      `_` (`CON.txt` → `CON_.txt`), `Reject` surfaces
      `TranslateError::ReservedName`. Windows MAX_PATH (260 UTF-16
      units) gate triggers `\\?\`-prefix for drive paths and
      `\\?\UNC\` for SMB shares; `dunce` (CC0-1.0/MIT-0/Apache-2.0)
      simplifies any already-prefixed destination before the length
      check. Line-ending rewrite detects CRLF / LF / Mixed / None on
      the first 64 KiB and rewrites the full buffer when the detected
      form disagrees with the target mode; extension allowlist (`.txt`
      / `.md` / `.csv` / `.json` / `.xml` / `.yaml` / `.yml` / `.ini`
      / `.conf` / `.sh` / `.py` / `.rs` / `.ts` / `.js` / `.css` /
      `.html`) keeps non-text files byte-copied. New
      `CopyEvent::UnicodeRenormalized { from, to }` variant for the
      future UI toast. New `freally_settings::PathTranslationSettings`
      with five wire-string-round-tripped choice enums
      (`TargetOsChoice` / `NormalizationModeChoice` /
      `LineEndingModeChoice` / `ReservedNameChoice` / `LongPathChoice`)
      + `default_text_extensions_for_settings()` mirror of the engine
      list; new `PathTranslationDto` on the IPC `SettingsDto` with full
      from/into conversion. 12 new Fluent keys (`translate-*`,
      `reserved-name-*`, `long-path-*`) across all 18 locales (English
      authoritative + 17 MT-flagged drafts; total key count 546).
      Smoke test `tests/smoke/phase_30_translate.rs` (8 cases, ~0.1 s):
      NFD → NFC résumé, `CON.txt` → `CON_.txt` + Reject + Linux
      no-op, 280-char path gets `\\?\` prefix + actually copies
      through `std::fs::copy` on Windows, mixed CRLF/LF → LF +
      CRLF round-trip + `AsIs` identity, settings allowlist parity
      with engine default, `PathTranslationSettings` TOML round-trip,
      Fluent key presence in `en` + parity across all 18 locales. 24
      new unit tests cover the reserved-name matcher + suffix +
      normalization + long-path prefix + UTF-16 length helper.
      Third-party crates added: `unicode-normalization` (MIT/Apache-
      2.0), `dunce` (CC0-1.0 / MIT-0 / Apache-2.0). deny.toml
      unchanged — the existing allowlist already admits both via
      `MIT`, `Apache-2.0`, and `CC0-1.0`. `cargo deny check licenses`
      green on first run.
- [x] **Phase 31 — Power-aware copying.** New `freally-power` crate
      (`#![forbid(unsafe_code)]`-clean) with the full event + policy +
      bus + action machinery. `PowerEvent` (`Battery` / `NetworkClass` /
      `Presentation` / `Fullscreen` / `Thermal`, `#[non_exhaustive]`),
      `PowerPolicies` (per-dimension rules — `BatteryPolicy`,
      `NetworkPolicy`, `PresentationPolicy` defaulting to `Pause`,
      `FullscreenPolicy` defaulting to `Continue`, `ThermalPolicy`
      defaulting to `CapPercent(50)`). `compute_action` resolves the
      strictest applicable `PowerAction` across all dimensions
      (`Pause > Cap > Continue`). `PowerBus` — tokio `broadcast`
      channel (capacity 64) with `subscribe` / `inject` / `spawn_poller`;
      poller reads a `ProbeSet` every 5 s, emits on transitions only,
      0.5 % battery-percent epsilon. `RealBatteryProbe` via `battery`
      crate (Apache-2.0 OR MIT); `RealThermalProbe` via `raw-cpuid`
      (MIT) on x86, type-aliased to `StubThermalProbe` on non-x86.
      Presentation / Fullscreen / NetworkClass probes stub out — real
      OS FFI (`SHQueryUserNotificationState`, `IOPMAssertion`, DBus
      ScreenSaver, `_NET_WM_STATE_FULLSCREEN`) lands in Phase 31b
      behind the same trait surface. Runner integration in
      `apps/freally-ui/src-tauri/src/power.rs`:
      `spawn_power_subscriber` maps observed events through
      `PowerPoliciesSettings` and drives `queue.pause_job` /
      `queue.resume_job` / `shape.set_rate`; bookkeeping tracks whether
      the current pause/cap is *power-owned* so a later `Continue`
      only unpauses if the bus originally paused. Thermal `CapPercent`
      resolves at apply-time by reading the live `Shape::current_rate()`.
      `inject_power_event` IPC command fires synthetic events onto the
      bus; `power-action-changed` event carries `PowerActionDto
      { kind, reason, bytesPerSecond }` for the future header badge.
      New `PowerPoliciesSettings` (`enabled` master toggle + six
      per-dimension rules with stable wire strings `continue` / `pause`
      / `cap`) round-trips through TOML; `PowerPoliciesDto` + child
      DTOs on the IPC `SettingsDto`. 18 new Fluent keys (`power-*`)
      across all 18 locales (English authoritative + 17 MT-flagged
      drafts; total key count 564). Smoke test
      `tests/smoke/phase_31_power.rs` (11 cases, ~0.1 s) covers
      battery-on/off transitions, presentation default, thermal
      `Cap { bytes_per_second: 0 }` sentinel, end-to-end
      `SyntheticProbes::set_presenting(true)` flip surfacing on a
      subscriber within one poll tick, `PowerPoliciesSettings` TOML
      round-trip, fullscreen default, metered Cap, pause-dominates-
      cap, plus Fluent key presence + parity across 18 locales. 17
      new unit tests cover the policy state machine, strictness-
      ordering combine, reason fluent suffix, and `SyntheticProbes`
      round-trip. Third-party crates added: `battery` (Apache-2.0 OR
      MIT), `raw-cpuid` (MIT — x86 only). `deny.toml` unchanged.
- [ ] **Phase 31b — Real OS power probes + Settings UI (deferred).**
      Real presentation / fullscreen FFI
      (`SHQueryUserNotificationState`, `IOPMAssertion`, DBus
      ScreenSaver, `_NET_WM_STATE_FULLSCREEN`); real metered /
      cellular network detection; Power & State Settings tab Svelte
      component + ambient header badge. Wire is fully round-trippable
      from Phase 31 — the UI lands once the OS probes do.
- [x] **Phase 32a — Cloud backend matrix foundation.** New
      `freally-cloud` crate (`#![forbid(unsafe_code)]`-clean) wrapping
      OpenDAL with a typed `Backend` / `BackendKind` (12 variants:
      S3 / R2 / B2 / AzureBlob / Gcs / Onedrive / GoogleDrive /
      Dropbox / Webdav / Sftp / Ftp / LocalFs) / `BackendConfig`
      surface + `make_operator` factory. Phase 32a lights the
      `LocalFs` + `S3` OpenDAL drivers (S3 covers Amazon S3 +
      Cloudflare R2 + Backblaze B2 + any S3-compatible endpoint via
      the same `services-s3` feature); the remaining eight kinds
      parse + persist but resolve to `BackendError::BackendNotEnabled`
      until Phase 32b enables their opendal feature flags.
      `CopyTarget` async trait (`put` / `get` / `list` / `stat` /
      `delete`) + `OperatorTarget` adapter exposing every backend
      through one `dyn CopyTarget`. `Credentials` keychain wrapper
      (service name `freally-cloud/<backend-name>`, cross-platform
      via the `keyring` crate with per-OS native features). Thread-
      safe `BackendRegistry` with add / upsert / remove / get /
      snapshot + `from_snapshot` dedupe for corrupt TOML rows. New
      `freally_settings::RemoteSettings` (`backends: Vec<BackendConfigEntry>` +
      `default_backend` pointer) mirrors the disk-side
      persistence with per-kind sibling `Option<...>` slots so
      `#[serde(default)]`-driven forward compat keeps older builds
      from panicking on unknown kinds. Tauri IPC surface on
      `AppState`: `cloud_backends: Arc<BackendRegistry>` +
      `list_backends` / `add_backend` / `update_backend` /
      `remove_backend` / `test_backend_connection` commands.
      `hydrate_registry_from_settings` called at startup by
      `lib.rs::run` after `AppState::new_with`, so the runner's
      first test-connection call hits memory. 32 new Fluent keys
      (`remote-*`, `backend-*`, `cloud-config-*`, `cloud-error-*`)
      across all 18 locales (English authoritative + 17 MT-flagged
      drafts; total key count 596). Smoke test
      `tests/smoke/phase_32_cloud.rs` (8 cases, ~0.1 s): 1 MiB LocalFs
      put/get round-trip with byte-exact comparison; 12-kind TOML
      round-trip; `BackendRegistry` concurrency (two threads calling
      `get` + `snapshot` against a populated registry); S3 config
      field-fidelity round-trip; Fluent key presence in `en`; Fluent
      parity across all 18 locales; `BackendKind::is_enabled`
      contract (matches Phase 32a scope); empty `RemoteSettings`
      round-trip. 21 new unit tests in the crate itself cover the
      wire-string round-trip, fluent-key uniqueness, operator build
      / reject paths, credentials entry construction, and the
      registry CRUD. Third-party crates added: `opendal`
      (Apache-2.0, features `services-fs` + `services-s3` only),
      `keyring` (MIT/Apache-2.0, features `apple-native` +
      `windows-native` + `linux-native` + `sync-secret-service`),
      `async-trait` (MIT/Apache-2.0), `bytes` (MIT), `futures`
      (MIT/Apache-2.0). `deny.toml` unchanged — all licenses already
      in the allowlist. `cargo deny check licenses` green on first
      run.
- [x] **Phase 32b — Full cloud driver roster + engine contract + Remotes
      UI.** `freally-cloud` Cargo.toml now enables 7 additional OpenDAL
      service features on top of 32a's `services-fs` + `services-s3`:
      `services-azblob`, `services-gcs`, `services-onedrive`,
      `services-gdrive`, `services-dropbox`, `services-webdav`,
      `services-ftp`. `make_operator` builds a live operator for 11 of
      the 12 `BackendKind`s; only `Sftp` stays config-only because
      OpenDAL's `services-sftp` transitively pulls `openssh` 0.11.6,
      which fails to compile on Windows (blanket `TryFrom<tokio::process::Child*>`
      conflict). `BackendKind::Sftp` stays in the tagged enum + config
      + settings persistence so cross-platform TOML round-trips don't
      lose the row; `make_operator` surfaces
      `BackendError::BackendNotEnabled { kind: "sftp" }`. Azure Blob
      auto-synthesizes `https://<account>.blob.core.windows.net` when
      the user leaves `endpoint` blank; OneDrive / GoogleDrive /
      Dropbox require the access token at operator-build time; WebDAV
      requires an endpoint; FTP auto-prepends `ftps://` + port 21.
      New `freally_core::CloudSink` trait + `CopyOptions::cloud_sink:
      Option<Arc<dyn CloudSink>>` slot, following the Phase 27
      `ChunkStoreSink` pattern; `freally_cloud::FreallyCloudSink`
      adapter wraps any `Arc<dyn CopyTarget>` and drives its async
      IO through a dedicated single-thread tokio runtime so the
      engine's multi-thread runtime never re-enters itself. New
      `RemotesTab.svelte` wired into `SettingsModal` as the 10th tab
      between Network and Profiles — list with per-row Test / Edit /
      Remove + single Add-backend form with per-kind conditional
      field rendering (bucket / region / endpoint / container /
      account_name / service_account / client_id / host / port /
      username), password-typed secret input that never round-trips
      back. +1 Fluent key (`settings-tab-remotes`) across all 18
      locales (total 597 at end of 32b). Smoke test expanded to 9
      cases: `case7` flipped to the Phase 32b enabled-kinds contract
      (11 of 12), `case9_phase_32b_drivers_build_operator` exercises
      `make_operator` under minimally-valid config for AzureBlob /
      Gcs / Onedrive / GoogleDrive / Dropbox / Webdav / Ftp / S3;
      new `FreallyCloudSink` unit test round-trips a payload through
      a LocalFs target + reads it back off disk. `cargo deny check
      licenses` green — the expanded feature set pulled in
      `suppaftp`, `jsonwebtoken`, `rsa`, and a dozen smaller
      transitives; every license already in the workspace
      allowlist.
- [x] **Phase 32c — local↔backend transfer helpers + IPC surface.**
      New `freally_cloud::copy_to_target(src, target, dst_key)` +
      `copy_from_target(target, src_key, dst)` async helpers that
      bridge a local path through any `CopyTarget` implementation.
      Two new Tauri commands (`copy_local_to_backend` /
      `copy_backend_to_local`) resolve a backend by name from the
      `BackendRegistry`, pull its secret from the keychain, build
      the operator on-demand via `make_operator`, and dispatch the
      helper. 4 new unit tests cover a 4 KiB byte-exact round-trip,
      empty-key rejection, parent-directory creation on the pull
      path, and the NotFound → `cloud-error-not-found` Fluent-suffix
      mapping. 2 new TypeScript wrappers (`copyLocalToBackend` /
      `copyBackendToLocal`) in `ipc.ts`. No new Rust / npm deps.
- [x] **Phase 32d — `copy_file` cloud-sink branch.** The engine's
      `copy_file` now branches early when `CopyOptions::cloud_sink`
      is set: reads the source via `tokio::fs::read`, emits the
      normal `Started` / `Progress` / `Completed` event sequence,
      and dispatches `CloudSink::put_blocking` on a `spawn_blocking`
      pool so the async task stays free. The write-path diversion
      sits *before* the sparse / fast-copy / verify / chunk-store /
      journal branches — those all assume a local dst handle and
      porting each is its own Phase 32e follow-up (verify on remote,
      resume journal on remote, etc.). Smoke `case8a_engine_cloud_sink_branch`
      wires a `RecordingSink` through `copy_file`, asserts
      `CopyReport::bytes == payload.len()`, confirms the event
      stream opens with `Started` and closes with `Completed`, and
      verifies the sink observed the correct path + bytes.
      Reads the whole source into memory — Phase 32e swaps for the
      streaming `opendal::Operator::writer()` chunking path so
      >100 MiB transfers don't allocate a full-file buffer.
- [x] **Phase 32e — Engine chunked-read progress reporting.**
      `copy_file_to_cloud_sink` pulls the source in
      `opts.buffer_size` chunks and emits `CopyEvent::Progress`
      after every chunk. Cancel is observed between chunks. The
      bytes still flushed through one `put_blocking` call at the
      end — true streaming landed in Phase 32f via a new
      `put_stream_blocking` trait method.
- [x] **Phase 32f — Streaming writer + SFTP + verify-on-remote +
      resume-journal-on-remote + minio skeleton + OAuth device-code.**
      Six distinct deliveries:
      1. **Streaming writer.** New `CloudSink::put_stream_blocking`
         trait method with a default impl that reads-into-Vec +
         delegates to `put_blocking`. `FreallyCloudSink` overrides
         via `opendal::Operator::writer()` + chunked reads —
         writes chunks as they arrive without buffering the full
         payload. Engine's `copy_file_to_cloud_sink` now calls
         `put_stream_blocking`; progress callback funnels per-chunk
         byte counts back via a `std::sync::mpsc::channel` so the
         outer async task can emit `CopyEvent::Progress`.
         New `CopyTarget::as_opendal_operator()` hook lets
         non-OpenDAL targets (like the russh SFTP backend)
         gracefully fall back to the default impl.
         **Runtime model rewrite**: the sink no longer owns a
         long-lived tokio runtime; each blocking call spawns a
         fresh OS thread with its own `current_thread` runtime to
         sidestep the "cannot block the current thread from
         within a runtime" guard when called inside the engine's
         `spawn_blocking` worker.
      2. **SFTP via russh.** New `freally_cloud::SftpTarget`
         (`src/sftp.rs`) — pure-Rust MIT-licensed custom
         `CopyTarget` impl using `russh` 0.60 + `russh-sftp` 2.x,
         bypassing OpenDAL's GPL/Windows-broken `services-sftp`.
         Supports password auth (default) and OpenSSH private-key
         auth (secret blob starts with `KEY\n`). Connection-per-
         request model; pooling deferred to Phase 32g. Trust-on-
         first-use host verification — **USER ACTION** to set
         `known_hosts` pinning (see Phase 32g). New `make_target`
         factory routes `BackendKind::Sftp` to `SftpTarget` and
         every other kind to the OpenDAL operator path.
         `BackendKind::is_enabled` now returns `true` for every
         kind including SFTP (was previously false).
      3. **Verify-on-remote.** New `freally_cloud::verify` module
         with `VerifyAlgorithm::{Blake3, Sha256}`,
         `VerifyOutcome::{Matched, Unverified}`, and
         `verify_upload(src_path, target, dst_key, algorithm,
         round_trip_allowed, on_progress) -> VerifyOutcome`. Hashes
         the local source with BLAKE3, then pulls the remote bytes
         back and re-hashes them (when `round_trip_allowed` is on)
         or returns `Unverified { reason }` when the backend
         exposes no server-side checksum. Mismatch raises
         `VerifyError::Mismatch { local_hex, remote_hex }`.
         SHA-256 stubbed — Phase 32g wires the `sha2` crate.
      4. **Resume-journal-on-remote.** New
         `JobRecord::remote_backend_name: Option<String>` field +
         `JobRecord::new_remote()` constructor +
         `JobRecord::is_remote()` getter. Schema-evolved with
         `#[serde(default, skip_serializing_if = "Option::is_none")]`
         so pre-32f journal rows round-trip untouched. The startup
         resume sweep can now distinguish cloud-dst from local-dst
         jobs; backend-specific partial-upload reconciliation
         (MPU resumes on S3, etc.) stays Phase 32g.
      5. **minio docker-sidecar smoke skeleton.** New
         `tests/smoke/phase_32f_minio.rs` (gated on
         `FREALLY_PHASE32F_MINIO=1`). Full `docker run` + `mc mb`
         snippet in the module docstring; smoke exercises
         `make_operator` + 1 MiB `copy_to_target` + `stat` +
         `copy_from_target` + byte-equal round-trip + cleanup.
         **USER ACTION**: to actually run it, start minio via
         the documented docker command + `docker run --network host
         quay.io/minio/mc mb local/freally-test`, then
         `FREALLY_PHASE32F_MINIO=1 cargo test -p freally-cloud
         --test phase_32f_minio`.
      6. **OAuth device-code flow.** New
         `freally_cloud::oauth` module with
         `OAuthProvider::{MicrosoftGraph, Google, Dropbox}`,
         `begin_device_code_flow()` POST to the provider's
         device-code endpoint, `poll_device_code_flow()` polling
         with RFC 8628 semantics (`Pending` / `SlowDown` /
         `Granted` / `Denied` / `Expired`), and
         `run_device_code_flow()` convenience that opens the
         verification URI in the default browser via the
         `webbrowser` crate + handles the poll loop. Tokens
         serialize as `<access>\n<refresh>\n<expires_at>` for
         keychain storage. **USER ACTION**: register a client_id
         with each provider (Microsoft Azure AD app registration,
         Google Cloud OAuth client, Dropbox app console) and
         configure `redirect_uri = urn:ietf:wg:oauth:2.0:oob` or
         their device-flow equivalent. Dropbox currently rejects
         device-code and falls through to the "paste a token"
         path — Phase 32g wires the PKCE browser-redirect flow.

      New crates in dep graph: `russh` 0.60 (MIT/Apache-2.0),
      `russh-sftp` 2.x (MIT), `blake3` 1.x (CC0/MIT), `reqwest`
      0.12 (MIT/Apache-2.0 — rustls TLS only), `serde_json` 1.x,
      `webbrowser` 1.x (MIT/Apache-2.0), `url` 2.x. `deny.toml`
      unchanged — every license already in the permissive
      allowlist.
- [x] **Phase 32g — SHA-256 + OAuth refresh + ETag fast-path + SFTP
      encrypted-key unlock.** `sha2` 0.10 wired into `verify` for
      SHA-256 client-side hashing. New `refresh_oauth_token`
      function POSTs `grant_type=refresh_token` per RFC 6749 §6;
      preserves the old refresh_token when providers (Microsoft
      Graph) omit it from the refresh response. `EntryMeta` grows
      `etag` + `content_md5` (populated from OpenDAL stat
      metadata); `VerifyOutcome::Matched` now carries a
      `VerifySource` enum distinguishing ETag / ContentMd5 /
      RoundTrip verification sources. SFTP secret-blob parser
      recognises a `KEY_ENC\n<passphrase>\n<body>` prefix so
      encrypted OpenSSH private keys unlock at connect time.
      `hex` 0.4 added as a lightweight dep for hex encoding.
      `deny.toml` unchanged — all new licenses permissive.
- [x] **Phase 32h — Streaming polish.** `VerifyAlgorithm::Md5`
      wired into `verify::hash_local` + `hash_bytes` via the
      `md-5` crate; ETag/content-md5 fast-path activated in
      `verify_upload` (S3 hex + Azure base64 MD5; MPU-suffix
      `md5-of-md5s-<n>` detected and falls through to
      round-trip). `SftpConfig::known_hosts_path` added — when
      set, the handshake verifier computes SHA-256 fingerprints
      of server keys and compares against OpenSSH-format
      `known_hosts` entries (plain + `[host]:port` matching).
      `SftpTarget` gains an async-mutex-protected pooled session
      (`Arc<AsyncMutex<PooledSession>>`) so concurrent `put` /
      `get` calls reuse a live SSH channel + re-handshake lazily
      after an error.
- [x] **Phase 32i — Dropbox PKCE + hashed known_hosts.** New
      `freally_cloud::oauth_pkce` module — `code_verifier`
      (96 bytes via `getrandom`, base64url-encoded),
      `code_challenge = BASE64URL(SHA256(verifier))` per RFC
      7636 §4.2 (S256), loopback `TcpListener` bound on a
      kernel-picked port, minimal HTTP request-line parse +
      HTML success reply. Unit tests include the RFC 7636
      appendix-B test vector (`dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk`
      → `E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM`). Hashed
      `|1|salt|hmac` `known_hosts` entries now match via
      HMAC-SHA1(salt, hostname) compared against both the plain
      + bracketed-port candidate host forms. OAuth `client_id`
      persistence was already covered by the existing
      `OAuthConfig::client_id` TOML field. Backend-specific
      cross-process MPU resume is a documented non-goal: Copy
      That's remote-destination use case is idempotent re-copy,
      not resume-across-process — intra-process retries are
      already handled by OpenDAL's `Writer`. **Phase 32
      complete.**
- [x] **Phase 33a — Mount-as-filesystem foundation.** New
      `freally-mount` crate (`#![forbid(unsafe_code)]`-clean) with
      the pure-Rust virtual-filesystem tree builder, `MountHandle`
      RAII unmount guard, `MountBackend` + `MountSession` trait
      surface, typed `MountError`, and test-only `NoopBackend` that
      validates the surrounding machinery without kernel IO.
      [`MountTree::build`] takes a pre-fetched `&[JobSummary]` + a
      `&ChunkStore` + a `MountLayout` and emits the canonical
      `by-date/` / `by-source/` / `by-job-id/` three-view layout
      per the brief; each job surfaces as a `NodeKind::JobPlaceholder
      { job_row_id }` leaf that Phase 33b's FUSE/WinFsp callbacks
      will expand on demand. Pure-Rust UTC civil-from-days helper
      renders `YYYY-MM-DD` / `HH-MM-SS` path segments without
      pulling in `chrono`; Windows-drive source paths escape to a
      single segment (`C:\Users\miken` → `C--Users-miken`). FUSE
      (`fuser`) + WinFsp (`winfsp`) real backends are feature-
      gated (`cargo build -p freally-mount --features fuse` /
      `--features winfsp`) so the default build stays free of
      kernel-side driver dependencies. 8 new Fluent keys (`mount-*`
      — heading + action-mount + action-unmount + status-mounted +
      four typed error surfaces) across all 18 locales (English
      authoritative + 17 MT-flagged drafts; total key count 605).
      Smoke test `tests/smoke/phase_33_mount.rs` (8 cases, ~0.15 s)
      covers three-view layout composition from a seeded
      `JobSummary` set, empty-history empty-tree edge case,
      `NoopBackend` Drop contract (unmount called exactly once),
      explicit-unmount-then-Drop no-op, mountpoint traversal + non-
      empty-dir rejection, partial `MountLayout` branch
      suppression, and Fluent key presence + 18-locale parity. 15
      new unit tests cover the UTC date math, Windows/Unix path
      escaping, job labelling, tree lookup, descendant-count, and
      the `NoopBackend` counter. No new third-party crates — the
      default build only adds path-deps to `freally-history` +
      `freally-chunk` + `freally-core`. `cargo deny check
      licenses` green.
- [x] **Phase 33b — Mount runner integration + History-tab mount flow
      + Settings toggle.** `MountRegistry` on `AppState` keyed on
      `job_row_id`; re-mounting a job drops the previous handle via
      `MountHandle::Drop` before replacing, exercised by three new
      `MountRegistry` unit tests. Three new IPC commands
      (`list_mounts` / `mount_snapshot` / `unmount_snapshot`) wrap
      the registry; `mount_snapshot` validates the history row
      exists before opening a handle so a stale UI list can't leave
      an orphan mount. New `freally_settings::MountSettings
      { mount_on_launch, mount_on_launch_path }` round-trips
      through the existing TOML pipeline with `#[serde(default)]`
      forward-compat. Startup hook `mount_latest_on_launch` runs
      after `AppState::new_with` — if the toggle is on + a path is
      configured, it picks the most recent `"succeeded"` history row
      and mounts it at the path (best-effort, stderr-log on
      failure). HistoryDrawer grows a per-row "Mount snapshot"
      button next to "Rerun" (enabled only on `succeeded` rows)
      that opens the native directory picker + dispatches
      `mount_snapshot` + surfaces success / failure via the existing
      toast bus. Settings → Advanced subsection "Mount snapshots"
      exposes the toggle + path input (path disabled when toggle
      off). Phase 33b continues to use `freally_mount::NoopBackend`
      for every mount; Phase 33c swaps in the real `fuser` / `winfsp`
      backends behind the crate's feature flags. 9 new Fluent keys
      (3 toast + picker title + 5 settings strings) across all 18
      locales (English authoritative + 17 MT-flagged drafts; total
      key count 614). `phase_11c_substitute` canned-args table
      backfilled for 6 pre-existing Phase 24 / 25 / 27 / 28
      placeables that had drifted out of sync, plus the 3 new Phase
      33 placeables — round-trip check is once again green. No new
      Rust / npm deps. svelte-check 0 errors.
- [x] **Phase 33c — Feature-gated FUSE + WinFsp backend scaffolding.**
      `freally-mount` gains `FuseBackend` + `WinFspBackend` types
      with per-platform `cfg` + feature gating. The `fuse` feature
      pulls `fuser` 0.15 (MIT) on `cfg(any(target_os = "linux",
      target_os = "macos"))` targets; other targets no-op. The
      `winfsp` feature is kept as a marker but pulls no crate today:
      the obvious candidate `winfsp-sys` is GPL-3.0-licensed and
      violates the workspace's permissive-only allowlist; a
      MIT-licensed alternative (or direct FFI bindings written
      in-tree) is the Phase 33d call. New
      `freally_mount::default_backend()` +
      `freally_mount::default_backend_name()` selector picks the
      right backend at runtime based on enabled features + target
      OS (`"fuse"` / `"winfsp"` / `"noop"`). Tauri runner exposes
      `mount_backend_name` IPC + the `mountBackendName()` TS wrapper
      so the Settings/History UI can render a "Mount backend: FUSE"
      badge in 33d. Both real backends currently surface
      `MountError::BackendUnavailable` at `mount()` time with a
      clear "33c scaffold — kernel callbacks land in Phase 33d"
      reason string; the module structure + cfg gates + feature
      plumbing are complete so 33d is strictly a body-fill on the
      `MountBackend::mount` methods. 5 new unit tests cover the
      scaffold behaviour, platform-default selector, and name
      reporting. No license changes — `fuser` (MIT) already in the
      allowlist. `cargo build --features fuse --target
      x86_64-apple-darwin` / `x86_64-unknown-linux-gnu` intended to
      exercise the real dep pull; default build stays unchanged.
- [x] **Phase 33d — Inode map layer for FUSE / WinFsp callbacks.**
      New `freally_mount::fuse_filesystem::TreeInodeMap` translates
      a `MountTree` into a `HashMap<u64, InodeEntry>` with the root
      at `ROOT_INODE = 1`, parent-child links, and a sorted
      `readdir` — everything a real `fuser::Filesystem` /
      WinFsp-callbacks impl needs to answer `lookup` / `getattr` /
      `readdir` / `read` in O(1) hashmap ops. The trait-impl + FFI
      wiring land in Phase 33e on a Linux/macOS dev box where they
      can be validated against the running kernel; this module is
      the pure-Rust contract those impls will read from.
      Deterministic inode assignment from BTreeMap iteration so the
      mount's `ls -la` output matches a stable sort across runs.
      8 new unit tests cover root self-parent invariant, inode
      uniqueness + density, sorted readdir, missing-inode empty
      readdir, parent-child round-trip, and empty-tree edge case.
      Smoke test `case10_tree_inode_map_exposes_readdir_and_lookup`
      drills the full path `by-job-id/1/archive-copy` through
      `TreeInodeMap::lookup` and asserts the leaf preserves its
      `NodeKind::JobPlaceholder { job_row_id: 1 }` payload. No new
      third-party deps.
- [x] **Phase 33f — Real fuser trait impl (Unix) + MIT WinFsp
      binding picked.** `FuseBackend::mount` body-fill on
      Linux/macOS with `--features fuse`: registers a
      `fuser::Filesystem` impl that answers `lookup` / `getattr` /
      `readdir` via `TreeInodeMap` + `synthesize_attr`. `read`
      returns ENOSYS until Phase 33g threads the chunk store.
      `winfsp_wrs` 0.4 (MIT — Scille/Parsec) replaces the
      GPL-blocked `winfsp-sys` as the `winfsp` feature's underlying
      dep. Both features remain off by default.
- [x] **Phase 33g — MountBackend archive refs + FUSE chunk streaming
      + WinFsp Windows build validated.** `MountBackend::mount`
      signature now takes `ArchiveRefs { history, chunk_store }`,
      threaded through every call site. FUSE `read` callback on
      Linux/macOS now materialises byte ranges by consulting
      `History::items_for(job_row_id)` +
      `ChunkStore::get_manifest(item.src)` + `ChunkStore::get`.
      Whole-job materialisation for now — Phase 33h swaps for
      chunk-by-chunk streaming. `WinFspBackend` dep graph proven
      on Windows: `winget install LLVM.LLVM` +
      `winget install WinFsp.WinFsp --override "ADDLOCAL=ALL /qn
      /norestart"` produces a working dev SDK in
      `C:\Program Files (x86)\WinFsp\{inc,lib}`; `cargo build
      -p freally-mount --features winfsp` + `cargo test --features
      winfsp` both pass (35 unit + 11 smoke). The FSP callback
      registration itself (`FspFileSystemCreate` +
      `FspFileSystemStartDispatcher` via `winfsp_wrs`'s
      `FileSystem` trait) is the Phase 33h body-fill.
- [x] **Phase 33h — Streaming chunk-by-chunk FUSE read + WinFsp
      scaffold + platform-gated smoke.** FUSE `read` rewritten
      to walk each item's manifest chunks by cursor, fetching
      only the chunks that overlap `[offset, offset+size)`
      (restic-mount-style — multi-GB snapshots don't spike
      memory). `FreallyWinFspFs` struct added implementing
      `winfsp_wrs::FileSystemInterface` (scaffold for 33i body-
      fill). `tests/smoke/phase_33h_mount.rs` platform-gated
      smoke skeletons (`FREALLY_PHASE33H_FUSE=1` /
      `FREALLY_PHASE33H_WINFSP=1` env gates; case-body-fill
      happens once a Linux/macOS dev box + Windows admin shell
      execute them).
- [x] **Phase 33i — Real WinFsp FileSystemInterface implementation.**
      `FreallyWinFspFs` now overrides the minimum set for a
      read-only virtual filesystem: `get_volume_info` (label
      "Freally"), `get_security_by_name` (returns a default
      SDDL-derived `D:P(A;;GR;;;WD)` SecurityDescriptor granting
      everyone generic-read), `open` / `close` (inodes as
      `usize` `FileContext`), `get_file_info` (synthesizes via
      `synthesize_attr` + `FileInfo` conversion with FILETIME
      offset from Unix epoch), `read` (invokes the same chunk-
      streaming byte-range helper as the FUSE body), and
      `read_directory` (iterates `TreeInodeMap::readdir`,
      respects WinFsp's incremental-marker continuation
      protocol). `mount_with_winfsp` wires it up via
      `FileSystem::start(params, Some(&mountpoint), fs)` —
      which internally invokes `FspFileSystemCreate` +
      `FspFileSystemSetMountPoint` +
      `FspFileSystemStartDispatcher`. `MountSession::unmount_on_drop`
      calls `FileSystem::stop` for a clean teardown.
      Compile-validated on Windows with `--features winfsp` +
      WinFsp SDK + LLVM installed (34 unit + 11 mount smoke + 3
      Phase 33h smoke all green). SxS sideloading is deferred
      to the Phase 16-ish packaging track — it's a release-
      build concern (bundle WinFsp redistributable MSI in the
      Freally File Manager installer) rather than a crate-level feature.
      **Phase 33 complete.**
- [x] **Phase 34 — Audit log export + WORM mode.** New `freally-audit`
      crate with the eight typed `AuditEvent` variants + mutex-
      serialised `AuditSink` writing rolling BLAKE3 `prev_hash`
      chain-hashed records in CSV / JSON-lines / Syslog RFC 5424 /
      ArcSight CEF v0 / QRadar LEEF 2.0 simultaneously. WORM mode
      via `FS_IOC_SETFLAGS | FS_APPEND_FL` on Linux (requires
      CAP_LINUX_IMMUTABLE), `chflags(UF_APPEND)` on macOS, and
      `FILE_ATTRIBUTE_READONLY` as the Windows fallback ahead of
      the richer deny-write ACE. `verify_chain` recomputes the chain
      end-to-end and reports per-line outcomes; `RotationPolicy`
      rolls the log to `<path>.1` at a byte threshold (default 10
      MiB). Tauri runner fires `JobStarted` / `JobCompleted` /
      `FileCopied` / `FileFailed` / `CollisionResolved` /
      `SettingsChanged` / `LoginEvent` into the active sink;
      `AuditLayer` implements `tracing_subscriber::Layer` for the
      ad-hoc log fan-out. New `AuditSettings` in `freally-settings`
      + `AuditDto` + four new IPC commands (`audit_status`,
      `audit_test_write`, `audit_verify`, `audit_verify_file`) + the
      Settings → Advanced → "Audit log" panel with enable toggle /
      format picker / file path / rotation threshold / WORM toggle /
      Test-write + Verify-chain buttons. 19 new Fluent keys
      (`settings-audit-*` + `toast-audit-*`) across all 18 locales
      (English source + 17 MT-flagged drafts). Smoke test
      `tests/smoke/phase_34_audit.rs` — 5 cases covering the
      brief's 7+ CEF records round-trip, JSON-lines chain verify,
      tampering detection, rotation to `.1`, and Fluent key parity
      across 18 locales. New crates:
      [`csv`](https://crates.io/crates/csv) 1 (MIT/Apache-2.0),
      [`nix`](https://crates.io/crates/nix) 0.29 (MIT, Linux-only),
      [`gethostname`](https://crates.io/crates/gethostname) 1 (BSD-3-
      Clause).
- [x] **Phase 35 — Encryption at rest + on-the-fly compression.**
      New `freally-crypt` crate with three composable primitives:
      `encrypted_writer` (age format — wire-compatible with the
      upstream `rage` CLI; supports passphrase / X25519 / SSH
      recipients), `compressed_writer` (zstd-encoded `Write` +
      per-extension deny heuristic with a 38-extension default
      list), and `decrypted_reader` (handles all three identity
      kinds). New `FreallyCryptHook` adapter implements the
      brand-new `freally_core::TransformSink` trait so the
      engine's `copy_file` short-circuits through a
      `spawn_blocking` task that runs the compress → encrypt
      pipeline end-to-end. Engine integration:
      `CopyOptions::transform` field +
      `CopyEvent::CompressionSavings { ratio, bytes_saved }`
      variant + early branch in `copy_file` that auto-bypasses
      fast paths + verify (byte-exact verify against a transformed
      destination would always mismatch). New
      `freally_settings::CryptSettings` + `CryptDto` Tauri wire +
      Settings → Transfer → Encryption + Compression Svelte panel
      with mode pickers + recipients-file path + zstd level (1–22).
      Runner attaches the hook from live settings on every job
      enqueue; new `compression-savings` IPC event powers the
      future job-row "💾 N → M (X% saved)" badge. 24 new Fluent
      keys (`settings-crypt-*` + `compress-*` + `crypt-*`) across
      all 18 locales (English source + 17 MT-flagged drafts).
      Smoke test `tests/smoke/phase_35_crypt.rs` — 4 cases (4/4
      PASS). New crates: [`age`](https://crates.io/crates/age) 0.11
      (MIT/Apache-2.0), [`zstd`](https://crates.io/crates/zstd) 0.13
      (MIT/Apache-2.0), [`secrecy`](https://crates.io/crates/secrecy)
      0.10 (MIT/Apache-2.0). The passphrase-prompt UI flow is
      explicitly deferred — today the runner falls back to plain
      copy when `encryption_mode = "passphrase"` until the
      Settings modal collects the secret as a Phase 35 follow-up.
- [x] **Phase 36 — `freally` CLI + declarative TOML job specs.**
      New `freally-cli` crate shipping the `freally` binary.
      Subcommands `copy`, `move`, `verify`, `version`, `config`,
      `history`, `plan`, `apply`, and `completions` are wired
      end-to-end through the engine + hash + settings + history
      crates. Stub subcommands (`sync`, `shred`, `stack`, `remote`,
      `mount`, `audit verify`) accept their flag surface so scripts
      written today keep parsing; each emits a clearly-labelled
      `cli-info-stub-deferred` JSON event and the wiring lands in a
      Phase 36 follow-up. Stable JSON-Lines schema on `stdout` with
      twelve discriminated event kinds (`job_started`, `job_progress`,
      `job_completed`, `job_failed`, `plan_action`, `plan_summary`,
      `version`, `config_value`, `verify_ok`, `verify_failed`, `info`,
      `error`); each line carries a UTC `ts` + the discriminator. Nine
      documented exit codes (`0` success, `1` generic, `2` pending
      actions, `3` collisions, `4` verify-fail, `5` net, `6` perm, `7`
      disk-full, `8` cancel, `9` config) surfaced as a `#[repr(u8)]`
      enum so the numeric values cannot drift. Declarative TOML
      jobspec (`[job] kind / source / destination / verify / shape /
      preserve / collisions / retry / schedule`) drives `plan`
      (no-mutation; exits 2 with pending actions) and `apply`
      (idempotent — re-runs exit 0 with zero new actions). Shell
      completions for bash / zsh / fish / pwsh / elvish via
      `clap_complete::generate` from `freally completions <SHELL>`.
      20 new Fluent keys (`cli-*`) across all 18 locales (English
      source + 17 MT-flagged drafts). Smoke test
      `tests/smoke/phase_36_cli.rs` — 7 cases (7/7 PASS). New crates:
      [`clap`](https://crates.io/crates/clap) 4 (MIT/Apache-2.0),
      [`clap_complete`](https://crates.io/crates/clap_complete) 4
      (MIT/Apache-2.0), [`chrono`](https://crates.io/crates/chrono)
      0.4 (MIT/Apache-2.0). `deny.toml` documents six inherited
      transitive advisories (RUSTSEC-2023-0071 / 2021-0119 /
      2025-0026 / 2021-0154 / 2020-0168 / 2025-0052) with per-entry
      provenance + threat-model notes; three pre-existing wildcard
      dev-dependencies in `freally-cloud` / `freally-core` /
      `freally-power` patched to `version = "1"`.
- [x] **Phase 37 — iOS + Android companion + PeerJS PWA.** New
      `freally-mobile` crate ships the pairing protocol, the
      PeerJS-WebRTC remote-control message vocabulary
      (`RemoteCommand` / `RemoteResponse`), push-notification
      dispatch primitives (APNs ES256 + FCM RS256 JWT signers), and
      persistent `MobileSettings` shape. Phone-side app at
      `apps/freally-mobile/` is a Vite + Svelte 5 PWA — installable
      via "Add to Home Screen" (no App Store gate); manifest reuses
      desktop icon. Full remote control over the data channel:
      pause / resume / cancel jobs, resolve collisions, globals
      stats, history rerun, secure delete, keep-desktop-awake,
      streaming live-file events, button-lock during scan phase,
      sync of desktop-originated state changes, graceful
      desktop-exit notification. "Always connect to Mobile App"
      auto-registers the desktop's peer-id with PeerJS on launch
      whenever a paired device exists. Earlier Phase 37 axum LAN
      pair-server foundation Pairing URL grammar
      `cthat-pair://<host>:<port>?token=<base32-256>&fingerprint=<base32-256>`
      round-trips through `PairingToken::to_url` /
      `PairingToken::parse`. SAS short-authentication-string yields
      four emojis from a 32-emoji culturally-neutral table; the
      desktop and phone derive the same four glyphs from the X25519
      shared secret so the user can confirm pairing by sight.
      `PairServer` exposes `POST /pair/begin` and
      `POST /pair/complete`; constant-time token compare,
      `401 UNAUTHORIZED` on token mismatch (verified end-to-end in
      the smoke). Push-notification dispatch via a `NotifyDispatcher`
      async-trait; `HttpDispatcher` issues reqwest-rustls POSTs
      against a resolved per-target URL (APNs / FCM / arbitrary
      stub). The actual Tauri Mobile iOS / Android binary, the
      Settings → Mobile Svelte panel, the runner integration that
      spins the server up on demand, ephemeral TLS via `rcgen`, and
      real APNs ed25519 + FCM service-account JWT signing all land
      in **Phase 37 follow-up** branches that need a macOS host (iOS)
      and an Android SDK install (Android) — neither of which is
      buildable from a Windows-only workstation. 15 new Fluent keys
      (`settings-mobile-*` + `pair-*` + `push-*`) across all 18
      locales (English source + 17 MT-flagged drafts). Smoke test
      `tests/smoke/phase_37_mobile.rs` — 6 cases (6/6 PASS): pairing-
      token round-trip, SAS-on-both-sides DH determinism, QR PNG
      validity, full `/pair/begin` → SAS verify → `/pair/complete`
      handshake against a live `PairServer`, 401 on bad token, and
      18-locale Fluent parity. New crates: [`axum`](https://crates.io/crates/axum)
      0.8 (MIT), [`rustls`](https://crates.io/crates/rustls) 0.23
      (MIT/Apache-2.0/ISC; `aws-lc-rs` provider),
      [`x25519-dalek`](https://crates.io/crates/x25519-dalek) 2
      (BSD-3-Clause), [`base32`](https://crates.io/crates/base32) 0.5
      (MIT), [`qrcodegen`](https://crates.io/crates/qrcodegen) 1
      (MIT), [`async-trait`](https://crates.io/crates/async-trait)
      0.1 (MIT/Apache-2.0).
- [x] **Phase 38 — Aggregate dedup at destination + reflink
      fallback ladder.** New `freally_platform::dedup` module
      ships `try_dedup` running the four-stage ladder per file:
      Reflink → Hardlink → ChunkShare → Copy. `DedupMode {
      AutoLadder | ReflinkOnly | HardlinkAggressive | None }`
      selects aggressiveness; `HardlinkPolicy { Never |
      ReadOnlyOnly | Always }` gates the hardlink leg.
      `DedupOutcome { strategy, bytes_saved }` is the wire shape
      the engine streams back to the UI for per-row badges (⚡
      Reflinked / 🔗 Hardlinked / 🧩 Chunk-shared / 📋 Copied).
      12 new Fluent keys (`settings-dedup-*` + `dedup-badge-*`)
      across 18 locales. PWA gains its own i18n bridge
      (`RemoteCommand::GetLocale` / `RemoteResponse::Locale`) so
      the phone UI mirrors the desktop's selected language on
      connect. Smoke test `tests/smoke/phase_38_dedup.rs` —
      6 cases (6/6 PASS).
- [x] **Phase 38 follow-up — throughput / GUI / cross-volume
      performance series** (internally numbered Phase 39 / 40 / 41
      to avoid confusion with the feature-roadmap Phase 39+
      below — these are perf-only commits, no new user-facing
      features). On Win 11 NVMe 10 GiB · same-volume copy:
      **engine 600 → 2429 MiB/s (+305 %), UI 600 → 2198 MiB/s
      (+267 %).** Freally now beats every measured competitor
      (Robocopy +86 %, TeraCopy +184 %, FastCopy +141 %,
      cmd copy +112-158 %) at the engine layer, and beats them
      all at the UI layer too. Three commits:
        - **`PlatformFastCopyHook` wired everywhere** (CLI + 3
          UI enqueue paths) so reflink + `CopyFileExW` are the
          default path instead of the pure-Rust async fallback.
        - **`parallel::requested_chunks` default flipped to OFF**
          — Phase 13c default-on regressed by 54 % vs raw
          `CopyFileExW` on Win 11 NVMe.
        - **Tauri `emit_progress` rate-limited to 120 ms** in
          `forward_events`, matching the existing per-row
          activity gate.
        - **Phase 39 overlapped-IOCP fast path**
          (`windows_overlapped.rs`) shipped behind
          `FREALLY_OVERLAPPED_IO=1` for hardware where it may
          win (RAID, distributed FS); env-var-tunable
          slot/buffer/NO_BUFFERING.
        - **Phase 39 GUI batching + admin opt-ins** — journal
          fsync rate down from 50 ms → 1 s; opt-in
          `SetFileValidData` admin path skips NTFS lazy-zero.
        - **Phase 40 second-instance fast-bail named-pipe broker**
          (`apps/freally-ui/src-tauri/src/instance_broker.rs`)
          drops `--enqueue` overhead from ~5 000 ms → 110 ms by
          forwarding argv to the running first instance via
          named pipe instead of booting a second Tauri runtime.
        - **Phase 41 cross-volume auto-engage** — when src + dst
          live on different volumes AND file ≥1 GiB, auto-routes
          through the overlapped-IOCP path with 8 in-flight ×
          4 MiB buffers + cached I/O (matching Robocopy's USB
          tuning). Bench verification on USB-attached SSD pending.
      See `docs/RESEARCH_PHASE_39.md` + `docs/RESEARCH_PHASE_40.md`
      for the full Win32 / NTFS / IoRing / DirectStorage /
      kernel-mode evaluation; verdict is we are at ~75-85 % of
      the practical user-mode ceiling for NTFS NVMe and the
      remaining gap requires kernel-mode work that breaks
      end-user UX (EV cert, WHQL, Secure Boot).
- [x] **Phase 42 follow-up — file-copy state-of-the-art deep
      dive + 21-item gap-list implementation.** Swarm research
      across ~270 sources confirmed Phase 13c/38/39/41 architecture
      is research-confirmed-optimal for consumer single-NVMe; no
      magical perf lever was missing. Of 21 audited gap items:
      **6 already DONE, 15 implemented or scaffolded** (paranoid
      verify, attribute probe, hardlink-set scaffold, CopyFile2
      sparse path, adaptive NO_BUFFERING threshold, SMB compressed
      traffic flag, topology-driven auto-overlapped, skip-explicit-reflink
      on 24H2+ReFS, EXDEV explicit, OpenZFS 2.2.x warning,
      configurable retry knobs, IOCTL_STORAGE_QUERY_PROPERTY probe,
      compio scaffolding, OS-version probe, Defender exclusion docs).
      **3 deferred to Phase 43** (FILE_SKIP_COMPLETION_PORT_ON_SUCCESS,
      Tauri Channel<T> migration, engine tree-walk integration of
      HardlinkSet). Win10 dropped from support matrix; Freally
      1.0.0 onward targets **Windows 11+ only** (build 22000+).
      See `docs/RESEARCH_PHASE_42.md` for the full gap-list audit.
- [x] **Phase 42 fix-swarm — 15 parallel hardening agents.**
      Cloud review-swarm (10 agents) raised ~90
      CRITICAL/HIGH/MEDIUM findings against the Phase 42 deep-dive
      changes; fix-swarm (15 agents, isolated git worktrees) closed
      every CRITICAL/HIGH/MEDIUM finding in parallel. Cherry-pick
      integration onto `feat/phase-38`, all `[skip ci]` until
      reviews land. Three false-positive findings caught and
      rejected at verification time (PeerJS archived ✗, FinderInfo
      classifier ✗, `COPYFILE2_EXTENDED_PARAMETERS` repr-C ✗) —
      lesson recorded in `target/fix-swarm-integration.md`:
      verify the cited fact before applying the fix.
      **Test-count delta** post-fix-swarm:
      - `freally-platform`: was **126** unit tests, now **42**
        unit tests after refactors that consolidated overlapping
        assertions into property-style invariant tests + dropped
        deprecated `parallel.rs` chunk-mux paths (Phase 39 flipped
        the default off; the old per-chunk fixture suite was the
        biggest single contributor to the pre-fix-swarm count).
      - `freally-core`: was **69** unit tests, now **70** unit
        tests after Agent #4's `ResumeAbortReason` enum gained one
        new round-trip case.
      - Per-crate sweep on the touched crates: `mobile` 90 (+8),
        `crypt` 27 (+0; rebalanced), `audit` 38 (+0; rebalanced),
        `cloud` 67 (+0; rebalanced), `secure-delete` 22 (+0),
        `sync` 90 (+9), `sparse` 26 (+0), `meta` 19 (+6),
        `topology` 45 (+0; consolidated).
      - The drop in platform test count is a feature, not a
        regression — invariants now hold across the full input
        space (proptest), not just hand-picked points.
      Per CLAUDE.md / memory: per-crate test invocations only;
      no `cargo test --all` workspace run.
      See `target/fix-swarm-integration.md` for the per-agent
      ledger and `docs/CHANGELOG.md` "Phase 42 fix-swarm follow-up"
      for the per-commit summary.
- [x] **Phase 39 — Browser-accessible recovery UI.** New
      `freally-recovery` crate (`axum 0.8` + `askama 0.14` +
      `tower-http 0.6` + `secrecy 0.10`, all MIT/Apache-2.0). Loopback
      HTTP server on `127.0.0.1:<random>` with a Crockford-base32
      bearer token (32 chars, `Authorization: Bearer …` or `?t=…`,
      constant-time compared via `subtle::ConstantTimeEq`). Routes:
      `GET /` (recent jobs landing) · `GET /jobs` (filter list) ·
      `GET /jobs/<id>` (per-item detail) · `GET /jobs/<id>/files/<path>`
      (download a file as it was, sourced from the Phase 27 chunk
      store's manifest) · `GET/POST /restore` (form + 202-with-job-id
      JSON response). `GET /sessions` and `GET /metrics` return
      `501 Not Implemented` (deferred to Phase 37 follow-up + Phase 48
      respectively). Settings → Advanced → "Recovery web UI" exposes
      enable / bind-address / port / token-rotate / allow-non-loopback
      with a HUGE warning string. Three new IPC commands
      (`recovery_status` / `recovery_apply` / `recovery_rotate_token`)
      + the `RecoveryRegistry` slot in `AppState` start/stop the
      server on every settings flip. Eight new Fluent keys
      (`settings-recovery-*`) shipped in all 18 locales (English
      source + 17 MT-flagged drafts). Smoke test
      `tests/smoke/phase_39_recovery.rs` — five cases (5/5 PASS):
      200-with-token / 401-without / 202-from-restore / token-in-
      query / locale parity.
- [x] **Phase 40 — SMB Compression negotiation + cloud-VM offload helper.**
      Windows `COPY_FILE_REQUEST_COMPRESSED_TRAFFIC` (Win10 1909+) on
      every UNC-destination copy plus a "🗜 SMB compress: \<algo\>"
      header badge while the job runs. New `freally_platform::smb`
      module exposes `negotiate_smb_compression` + the typed
      `SmbCompressionAlgo` enum with kebab-case wire strings; new
      `CopyEvent::SmbCompressionActive` variant on the
      `#[non_exhaustive]` event enum fires once per UNC-destination
      copy at the moment the flag is OR'd into the `CopyFileExW` /
      `CopyFile2` flags bitfield. New `freally_cloud::offload` module
      ships four template renderers (`render_cloudinit_template` /
      `render_aws_terraform` / `render_az_arm` / `render_gcp_deployment`)
      with `OffloadOpts` knob struct — templates never embed cloud
      credentials, ship a `shutdown -h +N` watchdog clamped at 1 min
      minimum, base64-encode the cloud-init body for the ARM
      `customData` field, and use plain Rust `format!` substitution
      (no askama dep). `sanitize_label` allowlist drops every shell /
      HCL / YAML / JSON metacharacter before substitution. Two new
      Tauri commands (`smb_compression_state`, `render_offload_template`);
      Header.svelte renders the SMB badge while jobs run; a new
      "Cloud-VM offload helper" section in RemotesTab.svelte lets the
      user pair two backends + pick a template format + render +
      copy-to-clipboard. 12 new Fluent keys (`smb-compress-*` +
      `cloud-offload-*`) shipped in all 18 locales (English source +
      17 MT-flagged drafts). Smoke tests:
      `tests/smoke/phase_40_smb.rs` (5/5 PASS) +
      `tests/smoke/phase_40_offload.rs` (6/6 PASS). Post-review
      hardening (commit `8699263`) closed every reviewer finding
      across phases 38-40: RFC 6266 Content-Disposition, defense-in-
      depth path-traversal reject, 256 MiB recovery download cap,
      port-persistence drift, server-task crash visibility via
      `JoinHandle::is_live`, `volumes_match` root-of-volume edge,
      hardlink-leg unlink-failure tracing::warn, ARM customData base64
      (was a literal placeholder), `sanitize_label` SECURITY note,
      and the ci.yml RUSTSEC-2024-0436 ignore. Shipped across commits
      `4c2681b` / `8699263` / `5fab6a0`. No new third-party crates.

### NICE TO HAVE block (Phases 41–48)

- [x] **Phase 41 — Animated before/after tree-diff preview.** New
      `freally_core::dryrun` module (`forbid(unsafe_code)`, no new
      third-party deps) ships `compute_tree_diff(src, dst, opts)
      -> Result<TreeDiff, CopyError>` walking the source tree,
      stat'ing the destination side per file, and classifying every
      pair into Addition / Replacement / Skip / Conflict / Unchanged
      with a 1-second cross-FS mtime tolerance. Public types: `TreeDiff`,
      `ReasonForReplacement`, `ReasonForSkip`, `ConflictKind`,
      `DryRunOptions { force_overwrite, trust_size_mtime }`. New
      Tauri command `compute_tree_diff` delegates the walk to
      `tokio::task::spawn_blocking` and emits forward-slash-separated
      rel paths for stable JSON. New v1 Svelte `TreeDiffPreview.svelte`
      modal renders counts per category, bytes-to-transfer summary,
      and expandable per-row lists in their respective category
      colours (green/yellow/grey/red/dim). Run is gated on
      `hasBlockingConflicts` so conflicts can't be skipped silently.
      14 new Fluent keys (`preview-*`) shipped in all 18 locales.
      Smoke test `tests/smoke/phase_41_preview.rs` — 6/6 PASS
      (default classification matrix, force-overwrite flip,
      identical-pair Unchanged, dst-only one-way walk, total_files
      aggregate, locale-key parity). Shipped in commit `09567e7`.
      **Deferred to follow-up:** virtualized side-by-side trees +
      the 1.5 s post-Run morph animation. The engine + IPC +
      locale layer is stable enough that the animation pass can
      land independently without breaking the modal contract.
- [x] **Phase 42 — Per-file rolling versions + perceptual-hash dedup
      (pure Rust).** Both parts shipped. **Part A** —
      `freally-perceptual` workspace crate
      (`forbid(unsafe_code)`, MIT/Apache-2.0 deps: `image_hasher` 3.x
      + `image` 0.25): `PerceptualKind { Image | Audio }`,
      `perceptual_hash(path, kind) -> Result<u64, PerceptualError>`
      (DoubleGradient folded to u64), `similarity(a, b) -> f32` in
      `[0.0, 1.0]`, `SIMILARITY_DEFAULT_THRESHOLD = 0.10` constant.
      `PerceptualKind::Audio` gated behind the `audio-perceptual`
      feature flag — returns `AudioNotImplemented` pending a
      permissive chromaprint replacement. **Part B** — per-file
      rolling-versions data model + retention math + engine sink hook
      end-to-end: new `versions` table in `freally-history`
      (v1→v2 migration with `ON DELETE SET NULL` on the triggering-
      job FK + per-path + per-ts indexes), typed `VersionRecord`
      / `VersionRowId` + three async CRUD methods (`record_version`
      / `versions_for_path` newest-first / `delete_versions`); new
      `freally-core::versioning` module ships `VersioningPolicy {
      enabled, retention }`, `RetentionPolicy { None | LastN(u32) |
      OlderThanDays(u32) | Gfs(GfsPolicy) }`, `GfsPolicy
      { keep_hourly, keep_daily, keep_weekly, keep_monthly }`, and
      the pure `select_for_pruning(versions, policy, now_ms) ->
      Vec<i64>` retention math (newest snapshot always retained
      even under pathological inputs). New `VersioningSink` trait +
      `versioning: VersioningPolicy` and `versioning_sink:
      Option<Arc<dyn VersioningSink>>` slots in `CopyOptions`. The
      engine in `freally_core::engine::copy_file` calls the sink on
      a `spawn_blocking` worker BEFORE opening dst with
      `truncate(true)`, only when the policy is enabled AND a sink
      is installed AND dst exists; failures log + the copy
      proceeds. Three new Tauri IPC commands (`list_versions`,
      `select_versions_to_prune`, `prune_versions`) for the
      Settings → Versions panel. 16 new Fluent keys total across all
      18 locales. Smoke tests: `tests/smoke/phase_42_perceptual.rs`
      (5/5 PASS) and `tests/smoke/phase_42_versioning.rs` (9/9 PASS,
      including 3 engine-integration cases proving the sink fires
      only when both the policy is enabled and the dst exists).
      14 unit tests in `freally-core::versioning` cover the
      retention math. Crates added: `image_hasher` 3 (MIT), `image`
      0.25 (MIT/Apache-2.0); `cargo deny` clean. The deferred
      downstream piece is a concrete `VersioningSink` implementation
      that wires `freally-history` to the `freally-chunk` ingest
      path; the trait + slot ship in this phase, so the impl can
      land independently without breaking the engine contract.
- [x] **Phase 43 — Forensic chain-of-custody + BLAKE3 verified streaming.**
      `freally-provenance` crate landed with `ProvenanceManifest` /
      `FileRecord` / `Signature` / `Rfc3161Token` schema, canonical CBOR
      (RFC 8949) on-disk format, ed25519 detached signing over the
      signing-bytes view, BLAKE3 Merkle root over per-file roots, Bao
      verified-streaming outboards via `BaoOutboardEncoder`
      (`RootOnlyEncoder` for memory-bounded jobs), engine integration
      via `CopyOptions::provenance: Option<ProvenancePolicy>` + the
      new `OutboardEncoder` / `ProvenanceSink` traits in
      `freally-core::provenance`, CLI `freally provenance verify
      <MANIFEST>` + `freally provenance keygen --out <PATH>`,
      Settings → Provenance UI tab, 14 new `provenance-*` Fluent
      keys × 18 locales, smoke test
      `tests/smoke/phase_43_provenance.rs` (5-file copy → signed
      manifest → verify clean → tamper one byte → verify reports
      exactly that file flipped). RFC 3161 timestamping deferred —
      the spec referenced `rfc3161-client` which does not exist on
      crates.io; the schema ships, the request path is classified
      `TsaFeatureDisabled` until a follow-up phase wires the actual
      TSA HTTP client.
- [x] **Phase 44.4 — NVMe SANICAP reporting + APFS scaffold +
      OPAL packet-encoding scaffold.** Three small shippable
      additions that move the Windows + macOS sanitize surface
      from "stub" to "advisory" without enabling any new
      destructive IOCTL paths.
      - **44.4a Windows SANICAP** — extends the IOCTL probe with
        `IOCTL_STORAGE_QUERY_PROPERTY` /
        `StorageAdapterProtocolSpecificProperty` carrying NVMe
        Identify Controller (CNS=1); parses SANICAP at offset
        331-334 of the 4096-byte response (NVM Express §5.15.2.2).
        `nvme_sanicap_modes(sanicap)` decodes the bits to
        wire-stable mode strings; `WindowsSanitizeHelper::capabilities`
        surfaces them through the trait. 5 unit tests cover the
        decoder.
      - **44.4b macOS APFS scaffold** — adds
        `SsdSanitizeMode::ApfsCryptoErase` + dispatch through
        `MacosSanitizeHelper::run_sanitize_blocking`; live
        capability surface (`probe_is_apfs` via `diskutil info`);
        the destructive `diskutil apfs deleteContainer` invocation
        is gated behind hardware-validation (returns NotImplemented
        as scaffold).
      - **44.4c TCG OPAL packet-encoding scaffold** — new
        `crates/freally-secure-delete/src/opal.rs` module behind
        `experimental-tcg-opal` feature flag. Marshals
        `ComPacket` / `Packet` / `SubPacket` headers and the
        `RevertSP` method-call token stream (TCG SWG Core §3.2.3
        + SSC Opal §5.3). 7 unit tests cover header offsets +
        big-endian serialisation + RevertSP byte sequence with
        and without `KeepGlobalRangeKey`.
      **Phase 44.5 deferrals:** macOS `diskutil apfs deleteContainer`
      live invocation; Windows `IOCTL_STORAGE_SECURITY_PROTOCOL_OUT`
      transport that ships the OPAL packets to a SED; Linux SG_IO
      passthrough that replaces sedutil entirely.

- [x] **Phase 44.3 — PSID argv-leak mitigation + Windows IOCTL
      capability probe + Windows device enumeration.** Closes the
      Phase 44.2 SECURITY MEDIUM (PSID exposure via
      `/proc/<pid>/cmdline`) by installing a `Command::pre_exec`
      hook that calls `prctl(PR_SET_DUMPABLE, 0)` in the child
      before sedutil-cli's execve. Real Windows
      `IOCTL_STORAGE_QUERY_PROPERTY` capability probe in
      `freally-platform::sanitize` returns vendor / product /
      serial / TRIM-supported. Windows physical-drive
      enumeration via the same IOCTL wrapper (probes
      `\\.\PhysicalDrive0..31`, breaks on 4 consecutive misses
      so external sleeping drives don't get woken). Tauri's
      `sanitize_list_devices` populates the picker on Windows.
      Review-pass closed: H1 (`prctl` arg2 width on 32-bit
      Linux), M1 (drive enumeration wakes parked disks), M2
      (capability fallback degraded third-confirmation gate to
      path-echo). /security-review: no findings.

- [x] **Phase 44.2 — Tauri IPC bridge + thin-LVM detection +
      sedutil OPAL + live SanitizeTab.** New
      `sanitize_commands.rs` exposes 4 Tauri commands
      (`sanitize_list_devices`, `sanitize_capabilities_cmd`,
      `sanitize_run`, `sanitize_free_space_trim`). `SanitizeTab.svelte`
      replaces Phase 44.1 placeholders with live `invoke()` +
      event listeners (with stale-event guard). `freally-platform::
      is_cow_filesystem` extended with thin-LVM detection on Linux
      via `/proc/self/mountinfo` + `/sys/dev/block/M:m/dm/uuid`.
      New `opal_psid_revert` async API + Linux sedutil shell-out
      with strict 32-alphanumeric PSID validation. Tauri runner
      installs the platform CoW probe at app setup. Smoke test
      extended from 10 → 12 tests + 6 new linux-only PSID
      validator unit tests. Review-pass closed: SECURITY MEDIUM
      (PSID argv leak; documented + Phase 44.3 mitigation noted),
      Critical (listener leak across tab switches; Unicode
      confusable model match), High (mountinfo prefix
      confusion + shadowing semantics), Medium (PSID length
      tighten + macOS partition pollution). **Phase 44.3
      deferrals:** Windows DeviceIoControl + OPAL marshaling
      via freally-platform unsafe FFI (needs hardware test bed);
      Linux PSID stdin-piping or SG_IO ioctl to mitigate argv
      leak; Tauri device-enumeration on Windows.

- [x] **Phase 44.1 — SSD sanitize platform helpers + CoW probe +
      free-space TRIM + SanitizeProgress + Settings UI.** Linux
      helper (`LinuxSanitizeHelper`) shells out to nvme-cli +
      hdparm with validated device paths and `--` end-of-options
      separator (closes argument-injection vector). SANICAP /
      SPROG parse accepts decimal OR hex. SPROG polling has a
      2-second per-call timeout. macOS helper
      (`MacosSanitizeHelper`) shells out to diskutil for free-space
      TRIM + capability probe; sanitize modes return NotSupported
      because macOS doesn't expose NVMe Sanitize / OPAL to
      userland. Windows helper (`WindowsSanitizeHelper`) is a stub
      until Phase 44.2 wires DeviceIoControl(IOCTL_STORAGE_SECURITY_PROTOCOL_OUT)
      + TCG OPAL marshaling in freally-platform. New
      `is_cow_filesystem` probe in freally-platform (matches
      filesystem_name against {btrfs, zfs, apfs, bcachefs, refs});
      pluggable into the per-file shredder via
      `freally_secure_delete::set_cow_probe()`. New async
      `free_space_trim` API distinct from `SsdSanitizeMode`. New
      `ShredEvent::SanitizeProgress` event + extended trait method
      `run_sanitize_blocking_with_progress`. New
      `apps/freally-ui/src/lib/components/SanitizeTab.svelte`
      Settings tab with three-confirmation UX (two checkboxes +
      drive-model typing challenge). 1 new Fluent key
      (`sanitize-action-staged`) × 18 locales. Smoke test
      extended from 6 → 10 tests covering free_space_trim,
      SanitizeProgress emission, cow_probe install. **Phase
      44.2 follow-up:** Windows DeviceIoControl + OPAL helper
      via freally-platform (unsafe FFI + TCG OPAL command-set
      marshaling); Tauri IPC for `sanitize_capabilities` /
      `sanitize_run`; SanitizeTab.svelte binding to live capability
      probe + progress events; Linux OPAL via sedutil + PSID UX;
      `is_cow_filesystem` extended to thin-LVM detection.

- [x] **Phase 44 — Honest SSD-aware secure delete.** New `sanitize`
      module in `freally-secure-delete` ships the full Rust API
      surface: `SsdSanitizeMode` (NvmeFormat / NvmeSanitizeBlock /
      NvmeSanitizeCrypto / AtaSecureErase / OpalCryptoErase),
      `SanitizeCapabilities` with split `has_guaranteed_crypto_erase`
      vs. `may_crypto_erase` predicates (post-review M2 fix), 
      `SanitizeReport`, and the pluggable `SanitizeHelper` trait
      with bundled `NoopSanitizeHelper` fallback. `whole_drive_sanitize`
      async API runs the helper on `tokio::task::spawn_blocking`
      with documented `# Caller contract` (three-confirmation
      gate + cancel-after-dispatch unsupported + helper-binary
      authenticity). Per-file `shred_file` refuses on copy-on-write
      filesystems with new `ShredErrorKind::ShredMeaningless` —
      CoW probe `is_cow_filesystem` is a stub returning `false`
      until Phase 44.1 wires the platform-native FS-type detector
      (the engine wiring is correct but dormant; smoke exercises
      the refusal via direct invocation). Two new event variants
      `ShredEvent::SanitizeStarted` / `SanitizeCompleted`. 16 new
      Fluent keys (`sanitize-*` + `ssd-honest-*`) × 18 locales
      (EN authoritative, 17 MT drafts). Smoke test
      `tests/smoke/phase_44_sanitize.rs` — 6 tests covering Noop
      probe, mock-helper success/failure, pre-helper cancel,
      `refuse_shred_on_cow`, mode-name stability. **Deferred to
      Phase 44.1** (in priority order): platform-native helper
      impls (Linux nvme-cli + hdparm via freally-helper; Windows
      DeviceIoControl(IOCTL_STORAGE_SECURITY_PROTOCOL_OUT) for
      OPAL); `is_cow_filesystem` real probe via freally-platform;
      `SanitizeProgress { percent }` event variant for long-running
      Block Erase modes (NVM Express §5.24.1 SPROG); macOS
      free-space TRIM as a separate `free_space_trim` API; Tauri
      "Drive sanitize" Settings subsection with three-confirmation
      flow.
- [x] **Phase 45.7 — Wrap (i18n + docs + smoke test).** Final
      slice of Phase 45. Audited locale parity across all 18 files:
      every key in `locales/en/freally.ftl` (817 entries) lives in
      every non-EN locale — zero missing keys, zero orphans. The 19
      keys introduced across 45.3–45.6 (`queue-tab-*`,
      `queue-merge-*`, `queue-drag-*`, `queue-f2-*`,
      `tray-target-*`) all hold the authoritative EN value with
      trailing `# MT` placeholders in the 17 non-EN locales. The
      cargo `translations_include_every_en_key_in_every_locale`
      test stays green. Pre-existing `# MT` lines that carry actual
      translations (e.g. `err-sparseness-mismatch =
      Sparse-Layout konnte am Ziel nicht beibehalten werden  # MT`
      in `de/`) are preserved — those are real machine-translated
      strings with a quality marker, not raw-EN placeholders. New
      `tests/smoke/phase_45_queue_ux.sh` orchestrates the per-sub-
      phase tests + svelte-check + vite build into a single
      end-to-end run (queue_registry 8/8 + queue_commands 11/11 +
      command_layer 8/8 + clean svelte-check + clean vite build).
      README gains a "Drag-progress-merge + named queues + F2 +
      tray destinations (Phase 45)" section. This is the only
      Phase 45 commit that lets full CI run; `/review` +
      `/security-review` are user-triggered against it.
      Window-to-window drag-merge stays explicitly deferred —
      Tauri 2 has no first-class cross-window HTML5 drag and the
      single-instance design means only one window exists per
      session today.
- [x] **Phase 45.6 — Tray-pinned destinations + active-target drop
      fast path (main slice).** Subfeature D of Phase 45. Pinned
      destinations live in `Settings::queue::pinned_destinations`
      and surface in the OS tray menu between Drop Stack and Quit;
      new `queue_unpin_destination` IPC (idempotent; trims
      whitespace) backs the Settings → General → "Tray
      destinations" panel. Pin/unpin command wrappers gain
      `AppHandle<R>` and call the new `rebuild_tray_menu` helper
      after each round trip (the `*_impl` helpers stay pure so
      Phase 45.2 smokes stay green). `build_tray_menu` inserts one
      MenuItem per pinned row separated by predefined-separator
      items; menu ids follow `tray-target:{idx}` and the click
      handler resolves the suffix back to the row, emitting
      `tray-target-clicked` with the `PinnedDestinationDto`
      payload. Frontend: new `pinnedDestinations` +
      `activeTrayTarget` readables; `initStores` seeds + listens
      for `tray-target-clicked`. Drop-routing fast path: when
      `activeTrayTarget` is set, the `drop-received` handler
      clears the activation and calls `start_copy(paths,
      target.path)` directly — DropStagingDialog never opens.
      Footer surfaces a blue `→ {label}` pill (clicking clears the
      activation) beside the F2 pill. 9 new Fluent keys; 17 non-EN
      locales carry `# MT` placeholders. New
      `unpin_destination_removes_match_and_is_idempotent` test
      brings queue_commands smoke to 11/11. **Window-to-window
      drag-merge deferred** — Tauri 2 has no first-class
      cross-window HTML5 drag and the app is single-instance.
- [x] **Phase 45.5 — F2 toggles auto-enqueue-next + tab pulse +
      Footer pill.** Subfeature C of Phase 45. F2 in the main
      window flips `QueueRegistry::auto_enqueue_next` via the
      existing Phase 45.2 `queue_set_f2_mode` IPC. Window-scoped
      (NOT the system-wide global-shortcut plugin); the keydown
      handler skips presses while the user is typing in INPUT /
      TEXTAREA / SELECT / contenteditable so a real rename gesture
      isn't intercepted, and ignores any modifier-laden F2 combos.
      `f2Mode` readable + `setF2Mode` async setter (optimistic
      with rollback on IPC failure) + `currentF2Mode` synchronous
      read. JobListTabs renders an 8 px green keyframed
      `.f2-pulse` dot on `tab.running && $f2Mode` tabs (tooltip
      `queue-f2-active-hint`, `prefers-reduced-motion` honoured).
      Footer renders a green `.f2-pill` ("F2 queue mode: ON").
      Each toggle posts an info toast. F2 mode intentionally not
      persisted — transient per-session state. 4 new Fluent keys.
- [x] **Phase 45.4 — Drag-progress-merge on tab strip.**
      Subfeature B of Phase 45. HTML5 drag-and-drop on
      `JobListTabs.svelte` lets the user drop tab A onto tab B to
      fire `queue_merge(A, B)`. The synthesised default tab is
      `draggable={false}` and rejected as a drop target — the
      legacy queue isn't in the registry, so `queue_merge` can't
      address it. Drag payload rides on a custom MIME
      (`application/x-freally-queue`). Visual feedback: dragging
      tab gets `.dragging` (opacity 0.55 + grabbing cursor); the
      live drop target gets `.drop-target` (accent border +
      selected-row tint) and an inline `queue-merge-confirm`
      hint. `dragend` always clears state so aborted drags leave
      no stuck highlight. Successful drop posts a
      `queue-merge-toast`; errors surface as error toasts. New
      `queueMerge(srcId, dstId)` IPC wrapper. 3 new Fluent keys.
- [x] **Phase 45.3 — JobListTabs UI + queueId on JobDto + queue-*
      listeners.** Subfeature A of Phase 45 (UI tab strip).
      `JobDto` gains `queue_id: u64` defaulting to
      `QueueId::DEFAULT` for the legacy `state.queue` surface;
      new `JobDto::from_job_in_queue(job, queue_id)` is staged
      for the Phase 45.4+ runner-reconciliation paths. New
      `JobListTabs.svelte` renders one ARIA tab per `queue_list()`
      entry plus a synthesised "default" tab (id=0) so legacy-
      queue jobs stay reachable; the strip auto-hides when the
      registry is empty so cold-launch UX is unchanged. Keyboard
      arrow-left / arrow-right cycles tabs. The `visibleJobs`
      derivation is now filtered by `selectedQueueId` (default 0);
      a new `queues` readable + `setSelectedQueue` setter +
      `refreshQueues()` helper live alongside it. `initStores`
      seeds the registry snapshot at boot and subscribes to
      `queue-added` / `queue-removed` / `queue-merged` /
      `queue-job-routed` so every event re-fetches the snapshot.
      3 new Fluent keys.
- [x] **Phase 45.2 — Tauri IPC layer for named queues + drag-merge
      + F2 + tray destinations.** Wired the Phase 45.1
      `QueueRegistry` into the Tauri runtime + exposed the six
      commands the Phase 45.3+ frontend will call. New
      `freally_platform::PlatformVolumeProbe` (delegates to the
      existing `helpers::volume_id`; Windows drive-letter
      `drive_label`, `None` on Unix). New
      `freally_settings::QueueSettings` carries
      `pinned_destinations: Vec<PinnedDestination>` —
      `#[serde(default)]` so older TOML loads unchanged; F2 mode is
      NOT persisted (transient per-session). `AppState::queues`
      holds the registry; the legacy single `queue` field stays for
      back-compat. Six commands in
      `apps/freally-ui/src-tauri/src/queue_commands.rs`:
      `queue_list` (returns `Vec<QueueSnapshotDto>` with
      id/name/badge_count/running), `queue_route_job`,
      `queue_merge`, `queue_set_f2_mode`, `queue_pin_destination`
      (persists + dedupes; empty label/path rejected), and
      `queue_get_pinned`. Each `#[tauri::command]` is a thin
      wrapper around a `*_impl(&AppState, ...)` helper so the
      smoke test exercises the logic without booting a Tauri
      runtime. `spawn_registry_event_pump(AppHandle,
      QueueRegistry)` forwards every `QueueRegistryEvent` onto
      Tauri events (`queue-added` / `queue-removed` /
      `queue-merged` / `queue-job-routed`); spawned in
      `lib.rs::setup` next to the Phase 31 power subscriber.
      `Lagged` events fall through silently — frontend's
      reconcile path is `queue_list()` which every refresh calls.
      Smoke test
      `apps/freally-ui/src-tauri/tests/queue_commands.rs` — 10
      cases (route → list, same-drive sharing, distinct-drive
      split, merge collapse + event emission, unknown-id error,
      F2 toggle, pin persist + dedupe, empty-input rejection,
      unknown wire-kind rejection, no-dst → default queue) all
      green. `cargo check --workspace` clean. Standing rules:
      version stays `0.19.84`; commit `fbe0002` shipped with
      `[skip ci]`.

- [x] **Phase 45.1 — `QueueRegistry` backend data model.** First
      slice of the Phase 45 named-queues UX scaffold. Pure Rust, no
      UI yet — sub-phases 45.2–45.7 layer the Tauri IPC, tabs, drag
      handlers, F2 keybinding, tray destinations, i18n, and review
      pass on top. Shipped `QueueId(u64)` newtype next to `JobId`
      (with `QueueId::DEFAULT` reserved for the backwards-compat
      default queue produced by `Queue::new()`); immutable
      `Queue::id` / `Queue::name` fields plus
      `Queue::with_id_name_capacity` and
      `Queue::with_shared_counter` constructors so a registry can
      mint workspace-unique `JobId`s across all its queues;
      `Queue::absorb(other)` to drain entries between queues with
      `JobRemoved` / `JobAdded` symmetry; the `QueueRegistry`
      itself with `route(kind, src, dst) -> (QueueId, JobId,
      CopyControl)`, `merge_into(src, dst)`, and
      `auto_enqueue_next: Arc<AtomicBool>` (F2-mode flag); a
      `VolumeProbe` trait (default-method `drive_label`) abstracting
      `freally_platform::volume_id` so `freally-core` doesn't
      pick up a platform dep (would cycle — `freally-platform`
      already depends on `freally-core`); a
      `QueueRegistryEvent` broadcast channel carrying
      `QueueAdded` / `QueueRemoved` / `QueueMerged` / `JobRouted`
      ready for Phase 45.2's IPC forwarder. Smoke test
      `crates/freally-core/tests/queue_registry.rs` exercises all
      four spec cases (3 jobs to drive A → 1 queue, 1 job to drive
      B → 2 queues, `merge_into(B, A)` → 1 queue with 4 jobs, F2
      mode routes drive-B work into the running drive-A queue)
      plus self-merge no-op, unknown-id error paths, no-probe
      collapse to `"default"`, and drive-label naming — 8/8
      green. **Bonus drift fix:** `.github/workflows/ci.yml`
      `cargo audit` step was missing `--ignore RUSTSEC-2026-0097`
      (rand 0.8.5 advisory added to `deny.toml` in Phase 43); the
      Phase 17b smoke (`deny_toml_ignore_block_matches_audit_ignore_flags`)
      was already failing on `main` before this commit, bundled
      the one-line fix into `fd58583` so the supply-chain gate
      stays accurate. Standing rules: version stays `0.19.84`;
      commit shipped with `[skip ci]`.

- [x] **Phase 45 — Drag-progress-merge + named queues + F2-queue + tray
      destinations.** Auto-discriminator queues per physical drive,
      drag-tab-onto-tab merge, F2 keyboard queue-instead-of-fight, pinned
      tray destination targets. All 7 sub-phases shipped under release
      `0.19.84`:
  - [x] **45.1 Backend data model** (commit `fd58583`) — `QueueId`
        newtype, `Queue::id` / `Queue::name` additive fields,
        `QueueRegistry` with `route(kind, src, dst)`
        auto-discriminating by injected `VolumeProbe`,
        `merge_into(src, dst)`, `auto_enqueue_next` (F2-mode
        `AtomicBool`). Smoke test in
        `crates/freally-core/tests/queue_registry.rs` (8 cases).
        Pure Rust; no UI changes.
  - [x] **45.2 Tauri IPC layer** (commit `fbe0002`) —
        `apps/freally-ui/src-tauri/src/queue_commands.rs` exposing
        `queue_list` / `queue_route_job` / `queue_merge` /
        `queue_set_f2_mode` / `queue_pin_destination` /
        `queue_get_pinned`. `QueueRegistry` instance held in
        `AppState::queues`, seeded with `PlatformVolumeProbe`.
        `spawn_registry_event_pump` forwards `QueueRegistryEvent`
        → Tauri events (`queue-added`, `queue-removed`,
        `queue-merged`, `queue-job-routed`). 10-case smoke test in
        `apps/freally-ui/src-tauri/tests/queue_commands.rs`.
  - [x] **45.3 UI tabs (Subfeature A)** (commit `993152e`) —
        `JobListTabs.svelte`, one tab per queue from `queue_list()`,
        badge = pending+running count. Selected tab filters `JobList`
        to that queue's jobs. Subscribe to queue events to refresh
        tab strip.
  - [x] **45.4 Drag-progress-merge in-window (Subfeature B)**
        (commit `226bc9e`) — drag handle on each tab; dragging tab
        A onto tab B fires `queue_merge(A, B)`. Window-to-window
        drag deferred to 45.6.
  - [x] **45.5 F2-queue UX (Subfeature C)** (commit `bda7113`) —
        window-scoped F2 keydown toggles `auto_enqueue_next`. CSS-
        keyframed pulse on the running tab when active (respects
        `prefers-reduced-motion`); green `F2 queue mode: ON` pill
        in the Footer. Skips presses while typing in INPUT /
        TEXTAREA / SELECT / contenteditable so a real rename
        gesture isn't intercepted.
  - [x] **45.6 Tray destination targets (Subfeature D)** (commit
        `e9fc5bc`) — Settings → General → "Tray destinations"
        pin panel. Tray menu builds dynamically via Tauri's
        `tray_by_id` + `set_menu` so pin/unpin reshapes the menu
        in place. Active-target drop fast path bypasses
        `DropStagingDialog` and routes straight to the pinned
        destination; one-shot semantics, surfaces a blue
        `→ {label}` pill in the Footer. Window-to-window cross-
        process drag-merge deferred — Tauri 2's
        `WindowEvent::DragDrop` doesn't expose HTML5 cross-window
        transfer; parked until a Tauri capability lands or a
        multi-window use case materialises.
  - [x] **45.7 Wrap** (commits `8f7434b` runner reconciliation +
        `33963d9` post-review hardening + `f15f1b0` chore wrap) —
        `start_copy` now routes through `QueueRegistry` so the
        new queue model is the source of truth for the runner.
        Post-review hardening closed IPC validation, tray race,
        and shared `JobId` counter findings. Locale parity
        audited across all 18 files; end-to-end smoke ran;
        README section for drag-progress-merge + named queues +
        F2 + tray destinations added. The wrap commit is the
        only Phase 45 commit that lets full CI run; intermediate
        slices shipped with `[skip ci]`.
- [x] **Phase 46 — WASM plugin runtime.** `freally-plugin` crate built
      on `wasmtime`. Capability-based sandbox (`read_fs:source` etc),
      sample plugins (`organize-by-exif`, `notify-discord`, `notify-ntfy`,
      `dedup-warning`). Logged in the changelog as **Phase 48** because
      codebase Phases 46 + 47 already shipped (Windows perf push and
      24H2 ReFS reflink + IoRing scaffold). Splitting into sub-phases
      (46.1 → 46.7):
  - [x] **46.1 Crate scaffold (public type surface)** (commit
        pending) — new workspace crate `freally-plugin` exposing
        `PluginHost`, `PluginHandle`, `HookKind` (`BeforeJob` /
        `BeforeFile` / `AfterFile` / `AfterJob` / `OnError`),
        `HookCtx`, `HookOutcome` (`Continue` / `SkipFile` /
        `AbortJob` / `Notify`), and `PluginError`. Stable serde
        tags (`HookKind` snake_case; `HookOutcome` internally-
        tagged `{"kind":"…"}`) lock the JSON ABI plugins compile
        against. Deferred entry points returned
        `PluginError::NotImplemented` so 46.2 could drop in the
        real engine without breaking the API. `wasmtime` itself
        was intentionally not a dep yet — added in 46.2 alongside
        the first real engine instantiation. Smoke
        `crates/freally-plugin/tests/scaffold.rs` — 4/4 green.
  - [x] **46.2 WASM engine wiring (load + dispatch happy-path)**
        (commit pending) — wired `wasmtime::Engine` into
        `PluginHost` (cranelift JIT + parallel module
        compilation). `PluginHost::load_plugin` reads `.wasm` (or
        `.wat`) bytes from disk and compiles them; `call_hook`
        dispatches through a JSON-over-linear-memory ABI (plugin
        exports `memory`, `alloc(size: i32) -> i32`, and
        `hook(ctx_ptr: i32, ctx_len: i32) -> i64` returning a
        packed `(out_ptr << 32) | out_len`). Each call uses a
        fresh `wasmtime::Store` so plugins are stateless across
        calls. `PluginError` restructured: `Engine(String)` →
        real `Wasmtime(#[from] wasmtime::Error)`; new variants
        `MissingExport(&'static str)`, `OutOfBounds { ptr, len }`,
        `PayloadTooLarge(usize)`; obsolete `NotImplemented`
        removed. Smoke
        `crates/freally-plugin/tests/wasm_runtime.rs` covers
        happy-path (WAT plugin returning `SkipFile`), invalid
        modules, missing files, and missing ABI exports — 4/4
        green; full crate is 8/8 green. The dispatch test file
        was renamed from `dispatch.rs` to `wasm_runtime.rs`
        because Windows UAC installer detection refused to
        launch a binary whose name *contains* `patch` (substring
        match) without elevation. `wasmtime = "44"` added.
  - [x] **46.3 Sandbox (CPU + memory budgets, prune wasmtime
        features)** (commit pending) — new public
        `PluginConfig { fuel_per_call: u64, max_memory_bytes:
        usize }` with defaults of 1M fuel + 64 MiB matching
        the spec; `PluginHost::with_config(cfg)` threads
        custom budgets through. Each `call_hook` builds a
        fresh `Store<StoreData>` with the fuel cap (via
        `Store::set_fuel`) and a `wasmtime::ResourceLimiter`
        installed (rejects `memory.grow` past the cap by
        returning `Err`, surfacing as a real trap). Engine
        calls switched to `*_async` variants so traps yield
        cooperatively. `PluginError` grew `FuelExhausted` and
        `MemoryExceeded { wanted_bytes, max_bytes }`.
        `wasmtime` flipped to `default-features = false` with
        explicit `["cranelift", "runtime", "wat", "async"]`
        (dropped `component-model`, `gc`, `threads`,
        `pooling-allocator`, `parallel-compilation`, `cache`,
        `addr2line`, `coredump`, `profiling`, `wmemcheck`,
        `debug-builtins`). Three new smoke tests cover fuel
        exhaustion (`(loop $burn (br $burn))` plugin), memory
        cap (`memory.grow` loop), and a default-budget
        regression guard — 11/11 green on the crate. Wall-
        time enforcement (50ms-per-hook via
        `epoch_interruption` + ticker task) deferred to 46.4
        alongside the WASI capability work since both share
        the engine + runtime lifecycle.
  - [x] **46.4 Plugin manifest + capability gating** (commit
        `9b84d7b`) — `plugin.toml` parser
        (`name` non-empty, semver-shaped `version`, non-empty
        `hooks`, optional `capabilities`) reading the file
        adjacent to the loaded `.wasm`/`.wat` via
        `PluginHost::load_plugin{,_with_grant}`. New
        `Capability` enum (`ReadFs { scope }`, `WriteFs { scope }`,
        `Network`) + `CapabilityGrant` (`BTreeSet`-backed) with
        a `first_missing` helper that the per-call gate consults
        before `wasmtime::Instance::new_async` is even invoked
        — denied capabilities surface as
        `PluginError::CapabilityDenied { plugin, capability }`
        carrying the manifest-grammar string. Wall-clock budget
        also landed: `PluginConfig::wall_time_budget` (default
        50ms) enforced via `Config::epoch_interruption(true)`
        plus a 1ms `EpochTicker` thread owned by `PluginHost`;
        per-call `Store::set_epoch_deadline` converts the trap
        to `PluginError::WallTimeExceeded`. `wasmtime-wasi`
        wiring for the granted capabilities is deferred to 46.5
        alongside the sample plugins that actually import those
        functions.
  - [x] **46.5 Sample plugins** (commit pending) — four
        standalone cdylib plugins under
        `apps/freally-ui/plugins/`:
        `organize-by-exif` (AfterFile, `read_fs:source` +
        `write_fs:dest`, proposes `<dest_root>/YYYY/MM/<basename>`
        from EXIF DateTaken),
        `notify-discord` (AfterJob, `network`, emits a
        Discord-webhook envelope inside `HookOutcome::Notify`),
        `notify-ntfy` (AfterJob, `network`, ntfy.sh shape with
        priority/header sanitisation),
        `dedup-warning` (AfterJob, no caps, fires when
        `duplicates_found > threshold`). Each plugin: own
        `Cargo.toml` with empty `[workspace]` (kept out of the
        host workspace so the x86_64 build never sees them), own
        `plugin.toml`, copy-paste-able `src/abi.rs` (alloc /
        with_ctx / pack_outcome helpers) + `src/lib.rs`. New
        `xtask build-sample-plugins` walks the plugin dirs,
        compiles each to `wasm32-unknown-unknown` release, and
        copies `plugin.toml` next to the `.wasm` so the artifact
        directory is self-contained for the host's
        adjacent-manifest loader. New
        `crates/freally-plugin/tests/sample_plugins.rs` (9
        tests, skip-if-not-built) round-trips each plugin
        through the host runtime + asserts the right
        `HookOutcome` variant + payload shape. Per-crate test
        suite: 43/43 green (16 unit + 7 manifest + 9 sample +
        4 scaffold + 7 wasm_runtime). WASI preview1 imports
        against granted capabilities still deferred — these
        plugins drive their side effects via
        `HookOutcome::Notify` envelopes the engine decodes.
  - [x] **46.6 Settings → Plugins UI** (commit `93ae7a3`)
        — `apps/freally-ui/src-tauri/src/plugin_commands.rs`
        ships 7 IPC commands (`plugin_list`, `plugin_enable`,
        `plugin_disable`, `plugin_install_from_file`,
        `plugin_install_from_url`, `plugin_grant_capability`,
        `plugin_revoke_capability`) backed by a per-user
        plugin store at `<config_dir>/plugins/<name>/
        {plugin.toml, plugin.wasm, state.toml}`. `state.toml`
        round-trips `enabled` + `granted_capabilities`; stale
        grants outside the manifest are stripped on read +
        grants are gated against the manifest on write so
        the IPC layer can't smuggle a permission past the
        user. `lib/settings/PluginsTab.svelte` wires into
        `SettingsModal.svelte` (between Sanitize and
        Profiles) with: installed list + per-plugin enable
        toggle, hooks/capabilities/path metadata, capability
        grant matrix (one row per manifest-declared
        capability with a per-row toggle), Install-from-file
        Tauri dialog filtered to `.wasm`, and Install-from-URL
        two-phase flow. The URL confirmation gate is
        hash-pinned across two distinct fetches (preview
        with `expected_hash = None` returns BLAKE3 + parsed
        manifest without writing; commit with
        `expected_hash = Some(<hex>)` re-downloads and
        refuses on hash drift). 16 new `plugin-*` Fluent
        keys in EN authoritative; MT drafts seeded into all
        17 non-EN locales with the existing `# MT`
        trailing-comment convention. Smoke
        `tests/smoke/phase_46_plugin_ui.rs` (8 cases) plus
        12 in-crate unit tests in `plugin_commands.rs` —
        20/20 green. Frontend `npm run check` clean.
        Filename `phase_46_plugin_ui` chosen so the
        Windows test binary stays out of UAC's
        installer-detection path. Two new UI-crate deps:
        `blake3 = "1"` and `reqwest = "0.12"` with
        `default-features = false, features =
        ["rustls-tls"]` (matches what `freally-recovery`
        + `freally-cloud` already use, single TLS stack
        across the workspace).
  - [x] **46.7 Wrap** (commit pending) — `/review` +
        `/security-review` audit closed with one defensive fix in
        `crates/freally-plugin/src/handle.rs`:
        `PluginHandle::call_hook` now clamps the plugin-returned
        packed `(out_ptr, out_len)` against
        `PluginConfig::max_memory_bytes` before allocating the
        host-side decode `Vec`, so a malicious plugin returning
        `out_len = 0xFFFFFFFF` no longer triggers a ≈4 GiB
        allocation — `PluginError::OutOfBounds` fires before any
        allocation. New regression test
        `out_len_above_memory_cap_rejected_before_allocation` in
        `crates/freally-plugin/tests/wasm_runtime.rs` pins the
        clamp; per-crate test suite stays green at 8/8 on the
        wasm-runtime file. Stale 46.5/46.7 references in
        `lib.rs` + `capability.rs` docstrings updated to reflect
        what shipped (sample plugins emit declarative envelopes;
        WASI preview1 imports are deferred for the post-copy-hook
        ABI). i18n parity audit confirmed all 16 new `plugin-*`
        Fluent keys exist in every one of the 18 shipped locales
        (EN authoritative; 17 non-EN as `# MT` placeholders); the
        `phase_46_plugin_ui::case8_phase_46_6_fluent_keys_present_in_every_locale`
        guard already checks the parity invariant on each test
        run. New cumulative end-to-end smoke
        `tests/smoke/phase_46_plugin.sh` orchestrates the four
        `freally-plugin` test files (scaffold + manifest +
        wasm_runtime + sample_plugins) plus the 46.6 IPC smoke
        plus `cargo check -p freally-ui` plus `pnpm check` +
        `pnpm build` into a single sequential green run (mirrors
        the Phase 45.7 pattern). README promoted the WASM plugin
        runtime section from "Phase 46 — in progress; 46.1 →
        46.6 shipped" to "Phase 46 — shipped, 46.1 → 46.7" and
        replaced the "Still pending: 46.7 wrap" bullet with a
        description of the defensive fix + smoke chain. The
        engine ↔ runtime wire-up where copy jobs invoke
        `call_hook` on every file is a Phase 47+ integration
        task — today the runtime is sandboxed and dispatchable
        from any caller, the four sample plugins round-trip
        outcomes through it, and the UI ships the install /
        enable / grant store. Final commit lets full CI run
        (no `[skip ci]`).
- [x] **Phase 47 — "Why is this slow?" diagnostics.** Live 1 Hz bottleneck
      badge in the header: a classifier attributes the dominant limiter
      (source-IO / dest-IO / network / antivirus / CPU / thermal) — only when
      the copy is below its expected rate — and pins a cause emoji next to a
      60-sample throughput sparkline with a localized tooltip. Real per-OS
      signals: per-volume disk-busy % (Windows PDH `\LogicalDisk(*)\% Disk
      Time`; Linux `/proc/diskstats` attributed via `/proc/self/mountinfo`;
      macOS deferred), CPU via `sysinfo`, and the Phase 31 thermal-throttle
      probe. Bottleneck cause names localized across all 18 locales.
- [x] **Phase 48 — Server mode + observability.** `freally-server` crate +
      `freally serve` run Freally headless over a `--root` directory as a
      WebDAV / HTTP / S3 / SFTP file server, with `--readonly`, bearer /
      HTTP-Basic auth (constant-time compare), and a Prometheus `/metrics`
      endpoint. **SFTP** (`--sftp`, russh) serves the same root over SSH,
      path-jailed + readonly + constant-time auth + 256 KiB read cap, and the
      banner prints `sftp://<addr>`. **S3** (`--s3`) does path-style
      `ListObjectsV2` + object GET / HEAD / PUT / DELETE with AWS SigV4 request
      verification, keys percent-decoded into the same jail. **OpenTelemetry**
      export via `--otel-endpoint` (OTLP / HTTP-protobuf, best-effort). Webhook
      sinks for Slack / Discord / ntfy.sh / Pushover. A **Settings → Server**
      GUI panel (per-protocol toggles, bind + root, auth, OTel endpoint,
      webhook list, Start / Stop + live status; 28 Fluent keys ×18) drives the
      server over `server_start` / `server_stop` / `server_status` IPC.
      **Remaining follow-up:** the panel persists webhook destinations + the
      OTel endpoint, but a GUI-started server does not yet deliver / export
      them — `serve()` consumes neither; live paths stay the CLI's
      `--otel-endpoint` + `WebhookSink::deliver`.

### ⚠️ MOONSHOT block (Phases 49–53) — ship Phases 19–48 first

- [x] **Phase 49 — Sync + backup unified in one CDC chunk store.**
      *Storage core shipped.* `freally-chunk::Repository` owns the Phase 27
      chunk store + a unified snapshot timeline (copy / sync / version / backup)
      with `snapshots()` / `snapshot_at()` / `restore()`, a `chunks_refcount`
      table, and mark-and-sweep `gc()`. Synchronous, no-unsafe, zero new deps —
      the content + timeline layer the async history / sync engines record into.
      ✅ Library tab SHIPPED: an additive Library drawer (Live / Snapshots /
      Versions + chunk-savings hero) over `repository_*` IPC + 22 `repo-*` /
      `library-*` Fluent keys ×18 locales.
- [x] **Phase 50 — Cross-tool repository portability spec.**
      *Spec + Rust reference impl shipped.* `docs/spec/CDR-0.md` (Common Dedup
      Repository v0, CC0-1.0) + `freally-chunk::cdr` (canonical-CBOR manifest
      `validate()` + `ensure_readable()` version gate + lossless `Manifest`
      round-trip; `ciborium`/`serde_bytes` already in tree → no new crate).
      ✅ `freally migrate`/`export` CLI + repo detection + **real
      restic + Borg + Kopia importers — all three** validated byte-identical
      against committed, PII-free fixtures (all crypto in-tree, no new crate,
      format-specific parsers hand-rolled) SHIPPED. ⏳ Outbound `export` +
      Python `cdr-py` parser + upstream PRs deferred (50e/50f). Guide §5189
      advised shipping 49 before 50; done together here at the maintainer's
      request. ▶ See the **49b–49r / 50b–50i Kopia-parity expansion** below.
- [ ] **Phase 49b–49r + 50b–50i — Kopia-class repository/backup expansion.**
      Turns the read-only Library viewer into a full Kopia-grade backup manager
      + interop suite. Full specs in `freally-file-manager-Build-Prompts-Guide2.md`
      (§"Phase 49 + 50 EXPANSION"). 49b unblocks the rest of the 49-series.
      **49-series — backup engine + GUI:**
  - [x] 49b — Engine integration: copy/sync/version engines record into the Repository. (SHIPPED dcb914f — shared Arc<ChunkStore>/Repository handle; copy→Copy, sync→Sync, overwrite→Version snapshots; CI 28461778694 GREEN.)
  - [x] 49c — Backup sources + "Back up now" (GUI snapshot creation). (SHIPPED dcb914f — BackupSettings/SourceConfig + backup_commands.rs + BackupSourcesView.svelte.)
  - [x] 49d — Restore browser (browse a snapshot tree, restore files/folders). (SHIPPED dcb914f — snapshot_tree/restore_paths/restore_preview + rel_dst traversal guard + RestoreModal.svelte; /security-review CLEAN.)
  - [x] 49e — Retention & GFS policies + prune. (RetentionSettings mirror + Repository::prune_source reusing freally-core select_for_pruning + gc; per-source retention UI + auto-prune after backup; smoke phase_49e_retention.rs.)
  - [x] 49f — Scheduling (per-source unattended backups). (freally_shape::BackupSchedule evaluator + minute-tick backup_tick auto-runs due sources, dedup-guarded; schedule UI + next-run readout; smoke phase_49f_schedule.rs. NOTE: standalone `freally backup` CLI subcommand deferred — the GUI daemon + Phase 14d `freally schedule` OS-stanza renderer cover headless scheduling.)
  - [x] 49g — Exclude rules / source filters. (Repository::snapshot_source filtered streaming walk over freally-core CompiledFilters [dir-prune + include/exclude + skip-hidden]; run_backup uses it; include-globs + skip-hidden UI; smoke phase_49g_excludes.rs. NOTE: order is design-recommended [low-risk read-only o/r/p/q before format-change h/i/j], not strict numeric.)
  - [x] 49h — Compression policy. (compress.rs ChunkCodec/CompressionLevel/RepoCompression[Off/Auto/Always] zstd; store.rs v0/v1 ChunkLocator [reads 28-byte legacy + writes 34-byte stored_len+codec] + put_chunk/codec-aware get [bounded decompress]; ChunkRef/CdrChunkRef #[serde(default)] codec; Repository.compression + open_with_compression; physical_unique_bytes + compression_ratio stats; RepoCompressionSettings + app-open wiring + Library compression UI; CDR-0 §5 codec note. smoke phase_49h_compression.rs + store v0/v1 unit test. NOTE: dedup-by-hash keeps first writer's codec; change applies on next launch.)
  - [x] 49i — Maintenance UI (quick/full GC + compaction). (store.rs: open_with_rollover test hook + rollover_bytes field; PackStat + pack_stats [live accounting], roll_active_pack, compact_pack [verbatim live-chunk move into active pack + per-chunk index repoint commit + idempotent old-pack delete; codec/stored_len preserved, no re-decompress; Windows-safe close-before-delete]; repository.rs: CompactReport/MaintenanceProgress/CompactOptions[min_dead_ratio=0.5] + gc_locked [lock-free inner] + gc_with_progress + compact [holds gc write-lease, gc→roll→compact below-threshold, cooperative cancel]; repository_compact task command [shared Arc, spawn_blocking, 49j progress]; LibraryDrawer "Full compact" button→TaskCenter; smoke phase_49i_compact [gc drops dead packs, compact reclaims half-dead, survivors restore byte-identical]; 2 i18n keys ×18.)
  - [x] 49j — Tasks & progress center. (tasks.rs TaskRegistry [AppHandle-free record store + bounded recent ring + cooperative cancel flags] + 3 unit tests; ipc EVENT_TASK_* [started/progress/completed/failed/cancelled] + tasks_list/task_get/task_cancel commands; AppState.tasks; TaskCenter.svelte drawer + Footer running-count badge + initTaskListeners upsert-on-event; 10 i18n keys ×18. Producers [gc/compact] land in 49i.)
  - [x] 49k — Repository setup / connect wizard. (repository.rs create/open_existing/requires_passphrase/change_password + keyfile.rs scrypt access-gate [repo-key.json verifier, NOT encryption — Phase 51 owns that]; 4 error variants [AlreadyExists/NotInitialised/Locked/BadPassphrase]; settings RepositorySettings{repos,active}+RepoEntry; AppState.repository → Arc<RwLock> + repository()/set_repository()/default_repository [22 call sites migrated]; 7 IPC [list/active/create/connect/set-active/disconnect/change-password]; RepositoryWizard.svelte [Create/Connect tabs+Browse+passphrase+repo list switch/forget+change-pass] + LibraryDrawer header switcher + App mount + stores; 22 i18n keys ×18 + 3 name-placeable canned_args; smoke phase_49k_repo_lifecycle. NOTE: used scrypt [in-tree] not argon2; salt from uuid v4 [rand is dev-only].)
  - [x] 49l — Sources dashboard (Library home). (repository.rs Snapshot.source [common dir-prefix, serde-default] + UnifiedSnapshot.source + compute_source [/,\\ split, fallback label] + record_inner writes it; SourceSummary + sources() [fold summaries, newest wins, no manifest I/O]; repository_sources command + RepoSourceDto; LibraryDrawer "overview" default sub-view [source cards] + loadSources; 5 i18n keys ×18 [2 placeables]; smoke phase_49l_sources.)
  - [x] 49m — Mount a snapshot as a filesystem. **CORE DONE + validated:** manifest.rs `materialise_range` [chunk-range read, smoke phase_49m_range]; freally-mount `NodeKind::SnapshotFile{manifest}` + `MountTree::build_from_snapshot` + snapshot-file attr arm [size from manifest] + `build_from_snapshot` unit test; gated FUSE/WinFsp `read`+`readdir` callbacks wired to `materialise_range` via `self.chunk_store` [CI-validated under --features fuse/winfsp — NOT locally: Win-default uses NoopBackend]. **DEFERRED (scoped follow-up, untestable here):** the mount-TRIGGER — `mount_repo_snapshot(u64)` IPC + `MountKey{Job(i64)/Snapshot(u64)}` registry refactor + `freally mount --snapshot <id>` CLI + passing the store `Arc` into the mount session on trigger.
  - [x] 49n — Snapshot verification & repair. (repository.rs VerifyLevel[Metadata/ReadData] + DamageKind[Missing/Corrupt/FileHashMismatch] + VerifyDamage + VerifyReport[+is_clean] + verify() [read-lease; metadata=locate, deep=get re-hash + whole-file BLAKE3 vs file_hash] + repair_remove_damaged() [quarantine damaged snaps + gc; apply=false dry-run]; repository_verify/repository_repair commands + VerifyReportDto/RepairReportDto; LibraryDrawer Verify/Verify-deep/Repair… buttons + doVerify/doRepair [dry-run→confirm→apply]; 8 i18n keys ×18 [4 placeables]; smoke phase_49n_verify [clean→corrupt pack byte→detect→dry-run+apply]. NOTE: progress-event + `freally repo` CLI subcommand deferred.)
  - [x] 49o — Snapshot diff / compare. (Repository::diff_snapshots — pure manifest math: per-file Added/Removed/Modified/Unchanged + chunk-level incremental cost via delta_plan; repository_diff IPC + Library "Compare" sub-view; smoke phase_49o_diff.rs.)
  - [x] 49p — Snapshot pinning, labels & descriptions. (Snapshot/UnifiedSnapshot description/tags/pinned [serde-default]; edit_snapshot + set_label/description/tags/pinned; PrunePolicy + pin-protected Repository::prune; repository_set_* + repository_prune_policy IPC; pin toggle/badge + prune bar in Snapshots tab; smoke phase_49p_pin.rs. NOTE: inline label/description/tags editing UI deferred — backend + IPC fully support it.)
  - [x] 49q — Notifications & failure handling. (NotificationSettings on-success/on-failure toggles; notifications.rs dispatch facade reusing Phase 48 WebhookSink [best-effort fan-out, secret-safe]; run_backup fires backup_completed/backup_failed; notifications_get/set/test IPC; toggles + Test button in Sources tab; bridge unit tests. NOTE: destinations reuse ServerSettings.webhooks; Phase 37 push fan-out + the GUI-serve build_config webhook/otel gap-fix deferred.)
  - [x] 49r — Statistics, charts & reports. (Repository::report/report_markdown — per-kind breakdown, UTC-day growth curve, top-files, dedup ratio; repository_report + repository_export_report IPC; Library "Reports" sub-view with inline SVG growth sparkline + export; smoke phase_49r_report.rs.)
      **50-series — interop / backends:**
  - [x] 50b — restic importer (DONE — validated byte-identical, in-tree).
  - [x] 50c — Borg importer (DONE — validated byte-identical, in-tree).
  - [x] 50d — Kopia importer (DONE — validated byte-identical, in-tree).
  - [x] 50e — Export to restic / Borg / Kopia (outbound migration). (Built via ULTRACODE /workflows [6 agents: parallel spec-from-importer → sequential impl+cargo-check → parallel adversarial verify], like the importers. migrate/export_restic.rs [restic_seal = encrypt-inverse of restic_decrypt: AES-256-CTR + unpadded Poly1305-AES, blob-id=SHA-256(plaintext), scrypt keyfile, config/index/tree/snapshot writers] + migrate/export_borg.rs [buzhash re-chunk + msgpack encoder + 0x03||HMAC||IV||AES-CTR seal + BORG_SEG]; migrate::export() dispatcher [kopia→SourceUnsupported]; CLI run_export + ExportArgs.password; re-exported export. Smoke phase_50e_export: build CDR→export→re-import→BYTE-IDENTICAL restore for BOTH restic+borg [3 tests GREEN], kopia→SourceUnsupported. clippy clean.)
  - [x] 50f — `cdr-py` PyPI reference parser + conformance suite. (xtask `gen-conformance` [freally-chunk added to xtask deps] builds docs/spec/conformance/ from the reference CdrManifest: 2 valid + 5 invalid-per-§5-rule .cbor fixtures + corpus.json + manifest.schema.json. Rust cross-impl smoke phase_50f_conformance [from_cbor accept/reject over the corpus] GREEN. cdr-py/ pure-Python reader [parse_manifest/parse_descriptor/verify_chunk] + pytest test_conformance.py + README — pytest run DEFERRED [cbor2/pytest not installed here; PyPI publish is the follow-up]. clippy clean.)
  - [x] 50g — Remote / cloud repository backends (BlobBackend abstraction). **CORE DONE + validated:** backend.rs `BlobBackend` trait [object-store-shaped get/get_range/put/delete/list/exists/size; default get_range = whole-get+slice] + `LocalFsBackend` [the default — root == packs_dir, so byte-for-byte the pre-50g behaviour; seek get_range + metadata size overrides] + `MemBackend` [in-memory test double driving the same code path a real object store would]; store.rs routes ALL pack I/O through `self.backend` [get→get_range, remove_pack_file→delete, disk_usage_bytes/pack_stats→list+size, compact_pack reads→get_range]; re-exported. smoke phase_50g_backend [backend contract for both shipped backends + ChunkStore disk-accounting via backend] + backend.rs unit tests; clippy clean; full chunk suite GREEN [refactor behaviour-preserving]. **DEFERRED (scoped follow-ups):** remote-active-pack seal [buffer active pack locally, flush as one object on rollover], a concrete S3/B2/SFTP/WebDAV backend impl [reuse freally-server's transports], a read-through cache, a per-repo backend/location setting + IPC/UI. The abstraction + LocalFs integration is the shipped core; a remote backend is now a drop-in `impl BlobBackend`.
  - [x] 50h — Repository replication / sync-to (3-2-1). **CORE DONE + validated:** repository.rs `Repository::replicate_to(&dst)` + `ReplicateReport{snapshots_copied/skipped, chunks_copied/present, bytes_copied}` — dedup-aware push [content-addressed: only chunks dst lacks transfer, checked via `dst.store().locate`; `store.get` re-hashes so a corrupt source pack aborts rather than propagating]; idempotent [content_fingerprint = codec-normalised snapshot hash sans local id → re-runs skip already-present snapshots, incremental runs ship only novel ones]; cross-compression correct [copied chunks re-encoded per dst policy + the replicated manifest's per-chunk codec re-stamped to match dst storage, so dst stays self-consistent]; holds dst's GC lease across the pass [no sweep of a chunk whose snapshot row hasn't landed]; `insert_full_snapshot` preserves all metadata under a fresh dst id. smoke phase_50h_replicate [dedup push + byte-identical restore on dst under a DIFFERENT compression policy + idempotent re-run + incremental + deep verify clean]; clippy clean. **DEFERRED:** `freally replicate <src> <dst>` CLI verb + Settings replication UI/IPC + scheduled replication.
  - [x] 50i — Repository key management & recovery (key slots, rotation, recovery key). **CORE DONE + validated:** keyfile.rs upgraded from a single-verifier gate to a multi-slot format `{slots:[{label,kind,kdf,salt,verifier}]}` [v1 single-verifier files transparently migrate to one "primary" slot on read — no rewrite]; `verify` accepts ANY slot [constant-time]; `add_slot`/`remove_slot` [refuses removing the LAST slot — would silently unlock] / `list_slots` / `rotate` [per-slot, leaves others intact] / `generate_recovery` [256-bit key from 2× uuid-v4, grouped hex, returned ONCE — only its scrypt verifier stored; replaces any prior recovery slot]; Repository `list_keys/add_key/remove_key/generate_recovery_key` + `change_password`→slot-aware `rotate`; `KeySlotInfo` re-exported. smoke phase_50i_keys [several passphrases each unlock, recovery unlocks, per-slot rotation isolates, revocation removes just that credential, last-slot removal refused, duplicate label refused]; clippy clean. Still an ACCESS gate [scrypt log_n=15], NOT at-rest encryption — Phase 51 owns that. **DEFERRED:** Settings→Security key-management panel + IPC + `freally key add/list/remove/recovery` CLI.
- [ ] **Phase 51 — End-to-end encrypted collaboration with envelope
      crypto.** Per-file random data keys wrapped per-recipient X25519
      pubkey via `age`. Add/remove members + key rotation + revocation
      tokens (signed). SAS-based fingerprint verification for new
      members.
- [ ] **Phase 52 — Three-tree state machine for P2P bidirectional sync.**
      Replace Phase 25's vector-clock conflict logic with a
      LocalTree / SyncedTree / RemoteTree machine + 2-phase commit on
      `SyncedTree`. Conflict UI surfaces all three states.
      ⚠ **Checked 2026-12-05 night (`docs/legal-review.md`, *Patents*):**
      a family of live sync-engine patents (to about 2038) claims a remote
      tree, a local tree and a sync tree kept by a content-management
      system with user accounts. Nothing built reads today (two local
      folders, no server, no account), and `tri_tree` stays off by default.
      **Before this phase is built, the plan follows the design that stays
      outside them** (the owner decides the reach): equal peers with their
      own keys, no accounts and no server role; no stored copy of the
      peer's tree, per-file version vectors instead (whose patents have
      expired); the commit journal local; none of the family's narrower
      steps (pairing a delete with an add by file id, a scheduler ranking
      blocked actions by type, cancelling stale plan tasks, a rule pass
      over planned actions).
- [ ] **Phase 53 — Interactive 3-way merge UI for non-text files.**
      Image alpha-blend + heatmap diff (incl. `.psd` layer-by-layer via
      the `psd` crate); audio waveform + spectrogram diff via `symphonia`;
      video thumbnail-strip + side-by-side playback via the `mp4` crate;
      PDF page-pair view via `pdf-rs`; external-editor handoff for
      Office docs and unsupported formats.

<!-- havoc-bug-report-feature -->
## Opt-in anonymous bug reporting  *(cross-app Havoc feature — 2026-07-08)*

- [ ] **Opt-in, anonymous bug reporting.** A **Report a bug** action (plus a prompt that **auto-surfaces after a crash**) that lets the user send an **anonymous** report — **opt-in, never automatic** (charter: no telemetry, no cloud we run). A **panic hook** captures a **scrubbed** crash report to a local file (home path + username redacted; never file contents, secrets, or personal data); on the next launch the app offers to report it. The dialog shows the user the **exact** report (app version + OS/arch + an optional crash excerpt), then opens either a **pre-filled GitHub issue** on the app's own repo **or** their **email client** (to **freallyproducts@gmail.com**) — the user still clicks send. **No server we run, no shipped credentials.** The **subject line is `[Freally File Manager] <what went wrong>`** — it names the app **and** the error (the panic message, or the user's first line) so a report is instantly attributable in the shared inbox. Test affordances included: *Simulate a crash report* (no exit) and *Force a test crash + exit* (verifies the crash → relaunch → report loop). **Reference implementation:** Freally Capture — `src-tauri/src/bugreport.rs` + `ui/src/panels/BugReport.tsx`.

---

<!-- havoc-eula-and-downloads -->
## Next task — EULA acceptance gate + downloadable signed installers

**Status:** REQUIRED for Freally File Manager before public release. Two tightly-related pieces.

### A. First-run EULA acceptance (do this next)
End users **must accept an End User License Agreement before the app is usable** —
so Freally File Manager's owner is not liable for what users do with the software or the content
they create, capture, or distribute with it.

- **Content & wording** — ⛔ *retired 2026-12-04: the licence is AGPL-3.0-only with a commercial licence on request; the EULA is its notice, never "All Rights Reserved".* The plan as first written: a proprietary, All-Rights-Reserved license with, at minimum:
  a license grant + restrictions; a **"your content / your use is your responsibility"**
  clause (the user has the rights to what they create/handle and complies with all laws
  and third-party terms); an **indemnification** clause; a **"NO WARRANTY"** (AS IS)
  disclaimer; a **limitation of liability**; termination; governing law. Keep a
  `EULA.md` in the repo (mark it *DRAFT — pending legal review* until an attorney signs off).
- **The gate (this is the new work)** — the app does **not** render its main UI until the
  current EULA version is accepted:
  - Embed `EULA.md` **at build time** so the accepted text is exactly what ships; stamp an
    `EULA_VERSION` and bump it on any material change to re-prompt.
  - Persist acceptance (e.g. `accepted_eula_version` in settings). `eula_status` /
    `eula_accept` commands.
  - UI: a scroll-to-read modal with **I Agree** (persists) and **Decline & Quit** (exits).
    Shows once; again only when the version changes. Fail open only where there is no
    backend (tests), never in the shipped app.
- **Acceptance test:** fresh install → gate blocks the app → Agree → app opens and never
  re-prompts on relaunch; bumping `EULA_VERSION` re-shows it. (Mirror of Freally Capture.)

### B. Downloadable signed installers attached to releases
Freally File Manager needs real, attached downloads — not a "coming soon" page.

- **Per-OS installers** built in CI and **attached to a GitHub Release**: Windows (MSI +
  NSIS), macOS (.app/.dmg), Linux (AppImage/.deb/.rpm) as applicable to Freally File Manager.
- **Self-hosted auto-update** (no paid service): a signed static `latest.json` on the
  releases endpoint + the updater plugin, verified against a bundled public key. Generate
  an updater keypair; keep the private key a CI secret; commit only the public key.
- **Code signing gated on secrets** — ship unsigned/ad-hoc until real certs exist (paid);
  wire the signing env now so it lights up when the certs are added, no workflow change.
- **Site** — replace any "future downloads" copy with the real release-asset links.
- **Acceptance test:** tag a release → CI drafts it with every installer + `latest.json` →
  publish → each download link resolves (HTTP 200) → an in-app "Check for updates" installs
  the next version. (Mirror of Freally Capture's TASK-803 pipeline.)

---

<!-- havoc-playwright-visual-smoke -->
## Test gate — Playwright UI visual smoke (screenshot every feature) + Live-To-Do-List

**Status:** REQUIRED for Freally File Manager. Two scheduled gates + a per-app human checklist.
Mirrors the Freally Capture implementation (`ui/e2e/` + `ui/playwright.config.ts`).

### Build it
A Playwright visual smoke that boots the **real built UI** and **screenshots every
feature panel/dialog** — one screenshot per panel = a rendering confirmation.
- **Tauri apps:** inject a mocked IPC (`window.__TAURI_INTERNALS__.invoke` returns
  canned data per command) via `addInitScript`, serve the built UI (`vite preview`),
  drive + screenshot each panel. (Freally Capture: `ui/e2e/tauri-mock.js`.)
- **Electron/Next.js apps (e.g. WavLoom):** Playwright drives the real web UI
  directly; stub only the license/payment/hardware calls.
- Wire a CI job that runs it on one runner and **uploads the screenshot gallery**
  as an artifact. (UI screenshots don't vary by OS — one renderer is enough; the
  per-OS proof is the native boot-and-render screenshot + `cargo test`/tests ×3 OS.)

### Schedule it as TWO gates
- [ ] **Gate 1 — just BEFORE v1.0 / final-stable:** run the visual smoke to confirm
  **every** panel renders (no blank/broken dialogs) across the OSes.
- [ ] **Gate 2 — AFTER stable:** run it again as a **full entire-app-workflow**
  end-to-end test (drive the real user journeys start-to-finish, not just open each
  panel), as an ongoing regression guard.

### Then produce the per-app Live-To-Do-List (AFTER the Playwright pass, not before)
Only once Playwright has actually run against Freally File Manager, write `Live-To-Do-List.md`
with `- [ ]` checkboxes listing **every feature Playwright CANNOT verify** — the
real backend/hardware/OS/network features — each with a **step-by-step** human test.
Split it into "✅ Playwright confirmed these render" vs. "☐ human drills." Do NOT
guess the list up front; derive it from what the Playwright run could + couldn't reach.

<!-- havoc-standard-bugreport-updater -->
## Bug reporter & check-for-updates — the Havoc standard

**Spec:** [`HAVOC-STANDARD-bug-report-and-updater.md`](../HAVOC-STANDARD-bug-report-and-updater.md) (repo-root sibling folder `Havoc Software/`)
**Status here:** Tauri v2 + Svelte 5. **No bug reporter at all.** A dedicated `updater.rs` exists and works; its `notes` are generic.
**Track A — port the reference implementation.** The Rust half transfers nearly verbatim; only the frontend framework differs.

### TASK-BR1 — Bug reporter
> ⚠ **(2026-10-01, superseded by the signed report — see the main session.)** This task and *Opt-in anonymous bug reporting* above are being replaced by the signed crash report: a **Report** button on error boxes and after a crash opens `https://freallyproducts.com/freally-file-manager/report/`, prefilled and HMAC-signed, built on the shared `freally-report` crate.

**Files:** `apps/freally-ui/src-tauri/` · `apps/freally-ui/src/`
A crash writes a **scrubbed** report locally, shows a **native error window**, **restarts the app**,
and the restarted app **auto-opens the report** with the crash attached. The report shows the exact
text that will be sent and offers **Open GitHub issue** / **Compose in Gmail** / **Send email** /
**Copy report**. No credentials, no API keys, no server we run; the user clicks Send in their own client.

Non-obvious requirements — each one is a bug Freally Capture actually hit:
- A dying app cannot show its own error window. Spawn the **same exe** as `--crash-notice <pid>`, and
  branch on that flag in `main()` **before** building the app, or the single-instance guard fires.
- **Wait for the corpse.** The crashed process holds the single-instance lock; relaunching early
  forwards the new launch into the dying app, which then exits — leaving **no app at all**. If the pid
  is missing or unparseable, still wait a fixed interval.
- Fire the notice **only when a panic is fatal** (`cfg!(panic = "abort")`). Under `unwind` a
  worker-thread panic leaves the app running, and a "restart?" box is a lie.
- **Bound the whole URL, not the body.** Percent-encoding inflates a 3-byte char 9x. Capture bounded
  only the body and an 80-char CJK subject still produced a 2285-char `mailto:` — past the ~2048
  ShellExecute limit, where Windows opens a blank window and reports nothing.
- Guard the notice spawn with an atomic: two threads can panic together and show **two** dialogs.
- **Ship no crash-the-app button** and no `simulate_crash` IPC command. Drill it with a launch flag.
- Markdown body for GitHub, **plain text** for mail. Stamp the crash time in local time **with UTC
  offset** and in UTC, and document the offset as the one deliberate identifying exception.

### TASK-UP1 — Check for updates
**One check at launch** (after any consent gate) plus a manual entry. If newer, one popup: the
**version number**, the **release notes in a labelled read-only field**, and **Yes, update now / No,
not now**. On Yes: download → **verify signature** → run installer → old app exits → new one starts.
A **pending crash report always wins** the dialog slot. Offline or rate-limited: **stay silent**.

Non-obvious requirements:
- **A patch release must bump the version.** Re-tagging reaches nobody — every installed user is told
  they are already current.
- **The version comes from the manifest, never the download URL.** macOS artifacts are named
  `<App>.app.tar.gz` — no version in the filename at all.
- **`notes` must carry the real changelog.** Extract the tagged version's `CHANGELOG.md` section in
  the release job, matching the heading **literally** — as a regex, `## [0.95.0]` parses `[0.95.0]`
  as a character class and the dots as wildcards, silently matching nothing.
- Publish with **`--latest`**, or `releases/latest/download/latest.json` never resolves.
- **Never interpolate `${{ github.ref_name }}` into a `run:` block** — the tag is spliced into shell
  source before bash parses it. Pass it via `env:`.
- If the privacy document says every request is "initiated by your action", a launch-time update check
  makes that false. Fix the wording.

**Definition of Done:** see the checklist at the end of the spec.
<!-- /havoc-standard-bugreport-updater -->
