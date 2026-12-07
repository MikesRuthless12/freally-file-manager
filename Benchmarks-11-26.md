# Benchmarks, the night of 21 to 22 November 2026

The goal (owner, 2026-11-21): **the app at least as fast as Robocopy, big files
above all, and the app as fast as its own engine.** Every benchmark of the
night is here, in the order it was run, with what changed before it.

## Summary (written 22 Nov, 02:05; kept up to date as the night goes on)

**Where it stands (build 9, every fix of the night in it), against Robocopy:**

| What was copied | Robocopy | the app | app vs Robocopy | Before tonight (build 7) |
|---|---|---|---|---|
| 1,200 files of 16 KB to 1 MB | 1.56 s | 0.82 s | **1.90× faster** | 2.20× (Robocopy was slower that run) |
| 2 files of 512 MB (the big files) | 0.48 s | 0.38 s | **1.26× faster** | 1.02× |
| 10,000 files of 4 KB | 5.3 to 6.0 s | 5.9 s | **0.90 to 1.00×** (level) | 0.71× |

- **Big files and everyday folders: the app is faster than Robocopy.**
- **Tiny files: from 0.71× to level.** The app's copy of 10,000 tiny files went from 7.47 s to 5.9 s, 21 % faster. Robocopy's time on that tree moves between 5.2 and 6.0 s from run to run, so on any given run the app is a little ahead or a little behind. It is not yet clearly faster there. The next step that would make it so is in section 9.
- **The app against its own engine:** the engine alone does the tiny files in about 4 s now (5.2 s before tonight). The app adds what its window and its extra checks cost (section 9).

**What was wrong, and what was fixed (7 fixes, each measured):**

1. The engine asked the disk four times per file before reading its own memory of each folder's volume.
2. The engine looked at each source file twice in a row before copying it.
3. A hidden progress ring in the job pane spun forever, even with nothing copying.
4. The 3D wordmark's turn kept the window drawing. While the app was open, every copy on the PC (not only the app's) ran up to 40 % slower. **It now rests, facing front, while a copy runs. That's a change to the look, so it's your call** (section 6).
5. The Explorer paste hook did needless work on every message Explorer handled.
6. The platform opened each source file again just to read its size, which the engine already knew.
7. The window's file list and running head re-laid out the whole window ten times a second. Their layout is now confined to themselves (no change to the look).

**Also found:** my own shell runs commands in a sandbox that slows file opens, so tonight's first three benchmarks were skewed. Everything from 23:20 on was timed outside it.

---

**The machine:** the same HP OMEN Transcend 16 laptop (Intel Core i9-13900HX,
32 GB, KIOXIA XG8 NVMe), copying from C: to C:. No other build or test was
running during a timed run unless the entry says so.

**How each tool is timed:**
- **Robocopy**: `robocopy <src> <dst> /E /NFL /NDL /NJH /NJS /NP /R:0 /W:0`,
  its process's wall clock, start-up included.
- **engine**: the command-line app (`freally copy --quiet`), same engine, no
  window, its process's wall clock, start-up included.
- **app**: the release app, the copy started from its window over CDP and
  timed until the job has ended (the window's own list of jobs says so).

In the tables, a ratio over 1.00 means faster than the other tool.

---

## Timeline

Every test, every stop and start of coding, and every stretch of analysis,
in the order they happened (local time, the PC's clock). **Coding** means
changing the app or its engine; **analysis** means measuring and reading
code to find where the time goes, with no change to the app.

- **21 Nov 20:41** Test: benchmark 1 started, build 7, all three trees (ended 20:42:36).
- **21 Nov 20:42** Test: benchmark 2 started, the small tree again (ended 20:43:19).
- **21 Nov 20:43** Test: benchmark 3 started, the small tree again (ended 20:43:48).
- **21 Nov 20:44** Not benchmark work: `ci:local` ran (to 21:04); three gates red, none of them about speed.
- **21 Nov 20:45** Waiting: asked the owner what to do about the small tree; the answer was "as fast as Robocopy or faster, big files first".
- **21 Nov 22:58** Coding (not speed): fixed the three red CI gates (a stale exemption, a crate list, five dependency advisories). The last code change before the speed work was at 23:01.
- **21 Nov 23:01** Stopped coding. Re-ran only the three red CI gates in the background (still running; its load means no timed run starts until it ends).
- **21 Nov 23:03** Analysis started: where the app's time goes on tiny files. The app's own log shows the engine itself took the time; event handling took only 0.11 s.
- **21 Nov 23:04** Analysis: wrote a measuring tool (`crates/freally-platform/examples/tree_bench.rs`) that runs the engine's tree copy with each of the app's per-file passes turned on or off, one at a time. Built at 23:05. This tool doesn't change the app.
- **21 Nov 23:05** Analysis: read the per-file passes the app adds (metadata, sparse files, progress callback). The sparse check and the progress callback already skip small dense files; the metadata pass after a native copy copies only the access list, and only when that setting is on.
- **21 Nov 23:06** Analysis: the app's default 'source stability' check (Warn: the source looked at before and after each copy) is the engine's default too, so the CLI runs it as well. Both use 4 workers. No option difference found yet; the measuring tool decides it once the CI gate ends.
- **21 Nov 23:19** CI re-run of the three red gates ended: 3 of 3 green. Test: the measuring tool's runs started (engine only, no window), each pass on its own, small tree.
- **21 Nov 23:35** Test: the machine changed since 20:43. Explorer now spins one CPU core, and the CLI takes 45 s on the small tree (5 s at 20:43) while Robocopy still takes 5.2 s. Robocopy and plain Windows CopyFileW, one thread: 0.50 ms per file. Rust's own copy: 0.62 ms. The engine's single-file copy: 5.05 ms per file. So the engine itself adds about 4.4 ms to every file, more while Explorer is busy. Not the 15.6 ms timer (holding the timer at 1 ms changed nothing), not the metadata, sparse or progress passes (each measured on its own: no difference).
- **21 Nov 23:47** Finding: the slow runs were my own tool's fault. My shell runs commands inside a sandbox that slows every file open, so every timing taken through it (benchmarks 1 to 3 included) is skewed against tools that open more files per copy, which ours does. Re-measured outside the sandbox, small tree: Robocopy one thread 5.69 s, Robocopy 8 threads 2.89 s, the engine with 4 workers 4.82 s, 8 workers 5.37 s, 1 worker 10.92 s. Per file, one thread: a plain copy 0.61 ms, the engine 1.13 ms. From now on every timed run is outside the sandbox.
- **21 Nov 23:51** Test (outside the sandbox): the real app benchmark again on build 7: small tree Robocopy 5.28 s, engine 5.16 s, app 7.47 s (0.71x); mixed Robocopy 2.08 s, app 0.95 s (2.20x); 2 x 512 MB Robocopy 0.46 s, app 0.45 s (1.02x). Per file on one thread: plain copy 0.63 ms, the platform dispatcher 0.96 ms (+0.33), the engine's full file copy 1.13 ms (+0.17, of which the source-stability check is 0.13). The app's extra passes cost almost nothing in the engine (5.14 s with them, 4.82 s without). Analysis: reading the dispatcher's native path for its 0.33 ms.
- **21 Nov 23:53** Analysis ended: the cause found. Before reading its memory of each folder's volume, the engine asked the disk whether the path was a folder, four times for every copied file.
- **21 Nov 23:53** Coding started, fix 1: the volume memory is read first (the path itself, then its folder), and the disk is asked only when nothing is remembered. A test that counts trips to the disk was watched failing first (150 trips for 150 lookups), then passed with 0; the 24 volume tests pass.
- **21 Nov 23:53** Stopped coding. Test after fix 1 (engine only, small tree, outside the sandbox): per file, the dispatcher 0.96 to 0.81 ms and the engine's file copy 1.13 to 1.00 ms; the tree with 4 workers 4.82 to 4.26 s, with the app's options 5.14 to 4.48 s, with 8 workers 5.37 to 4.56 s. Robocopy one thread: 5.3 to 5.7 s.
- **21 Nov 23:53** Analysis started: the source-stability check (two more looks at the source for each file, 0.13 ms).
- **21 Nov 23:56** Coding, fix 2: the source-stability check's first look at a file is handed to the copy, which used to look again right after (one look fewer per file; each look opens the file on Windows). The 12 stability tests and the engine's 107 unit tests pass.
- **21 Nov 23:56** Stopped coding. Test after fix 2: per file 1.00 to 0.95 ms; the small tree with 4 workers 4.26 to 4.12 s, with the app's options 4.48 to 4.41 s.
- **21 Nov 23:56** Analysis started: why the same engine takes 2.3 s longer inside the app than in the command-line tool.
- **22 Nov 00:05** Test (build 7 app, small tree): with the app's extra settings off (security metadata, sparse files, locked-file snapshots, source stability), the app's copy went from 7.31 to 6.83 s: those settings cost 0.5 s.
- **22 Nov 00:05** Finding: the app's own copy is about as fast as the command-line engine. The difference is that while the app is open, every copy on the PC is slower: the command-line engine took 5.0 s before the app opened and 7.0 to 7.9 s once it was open (even idle, even 25 s after its last copy). Not the Explorer paste hook (same with Explorer integration off). Analysis continues: what the open app runs in the background.
- **22 Nov 00:09** Finding (the cause of the app's slowness): two CSS animations that never stop, even with the app idle: the 3D wordmark's turn (a stack of layers turning every 7 s) and a progress ring left spinning in its waiting state. With the app idle they keep a third of a core and the GPU busy. Test, the engine's copy of the small tree with the app open: animations running 5.59 s, the wordmark paused 4.62 s, every animation paused 4.35 s (the app closed: 4.06 s).
- **22 Nov 00:12** Coding, fix 3 and fix 4 (in the window): the job pane draws no ring when there is nothing to show (it was hidden but spinning forever); the wordmark rests, facing front, while a copy runs, and turns again when it ends. A unit test was watched failing first, now 7 of 7; a new app-leg spec (@look.still-while-copying) checks the release window: nothing endless but the wordmark when idle, the wordmark still during a copy. Type check: 0 errors.
- **22 Nov 00:12** Coding, fix 5: the Explorer paste hook does one atomic read per Explorer message once it is in (it read its own module path under the loader lock on every message). Shell extension tests: 52 pass. Stopped coding. Release build 8 started (the app and the command-line tool with fixes 1 to 5); the timed runs wait for it.
- **22 Nov 00:26** Release build 8 done (the app 00:23, the command-line tool 00:25; only the updater's signature needs your key). Test: benchmark on build 8, outside the sandbox, all three trees.
- **22 Nov 00:27** Test result, build 8: small tree Robocopy 5.99 s, engine 5.26 s, app 6.00 s (1.00x Robocopy, 88 % of the engine); mixed Robocopy 1.58 s, app 0.78 s (2.04x, 93 %); 2 x 512 MB Robocopy 0.50 s, app 0.46 s (1.10x, 93 %). The app now matches or beats Robocopy on every tree. Analysis started: why the engine gets no faster past 4 workers (Robocopy with 8 threads: 2.9 s).
- **22 Nov 00:30** Test: the engine at 2, 4, 8, 16 workers after fixes 1 and 2: 5.55, 4.06, 4.56, 4.99 s (more workers are slower). Two engine processes at once: 5.99 s each (20,000 files at 3,340 files/s, more than one process manages), so part of the limit is per file inside the engine. Robocopy with 4 threads: 2.79 s.
- **22 Nov 00:30** Coding, fix 6: the engine hands the platform the length it already read, so the platform no longer opens the source again to read it (a new hook method with a default, so other hooks are unchanged). Stopped coding. Test: per file 0.95 to 0.92 ms; the small tree with 4 workers 4.12 to 3.95 s, with the app's options 4.41 to 4.12 s.
- **22 Nov 00:36** Test (build 8 app, small tree): the window's animations paused during the copy: 6.06 and 5.97 s, against 6.10 and 6.01 s moving (no cost left). The app's settings one group at a time: source stability off 6.05 s, locked files 'retry' 6.08 s, security metadata/sparse/MOTW off 6.02 s, all of them off 5.83 s (about 0.2 s in all). Robocopy tonight: 5.2 to 6.0 s (5.55 s on average).
- **22 Nov 00:42** Analysis: what the window costs a copy. During the app's copy of the small tree the window used about 2 cores; Chromium's own counters: 4.1 s of main-thread work in 6 s, 1.24 s of it layout (about 600 layout passes). Test: the same copy with nothing drawn (the page's body hidden, scripts still running): 5.74 and 5.58 s, against about 6.0 s shown, so drawing costs about 0.35 s.
- **22 Nov 00:42** Coding, fix 7: CSS layout containment on the file activity list, its rows and the running head, so their ten-times-a-second changes lay out only inside them, never the window around them (no change to how they look). Type check: 0 errors. Stopped coding. Release build 9 started (fixes 1 to 7).
- **22 Nov 00:53** Release build 9 done (the app 00:51, the command-line tool 00:53). UI unit tests: 166 of 166 pass. Test: benchmark on build 9, all three trees, twice.
- **22 Nov 00:56** Test result, build 9 (two runs): small tree Robocopy 5.41 / 5.32 s, engine 5.91 / 3.64 s, app 5.89 / 5.94 s (0.92x / 0.90x); mixed Robocopy 1.56 / 1.57 s, app 0.82 / 0.83 s (1.90x); 2 x 512 MB Robocopy 0.48 / 1.10 s, app 0.38 / 0.41 s (1.26x / 2.68x). The app's runner: engine 5.9 s, event handling 0.24 s. Test: the app's floor (extra settings off, nothing drawn) 5.27 s; with Windows' power throttling turned off for it 5.14 s (Windows wasn't throttling it).
- **22 Nov 00:57** Test: the engine at 4, 6 and 8 workers after fix 6: 3.92 to 4.02 s, 4.04 s, 4.54 s (4 stays best). Speed work paused here: the full app leg on build 9 starts, to prove every feature still works with the night's changes.
- **22 Nov 01:19** Test: the full app leg on build 9: 109 of 110, the one red being the new spec (it assumed an idle app, but earlier specs leave queued jobs with their rings spinning, which is right). The spec now checks what the bug was, an endless animation nobody can see. The leg again: 110 of 110 green in 561 s, the coverage check clean. Next: ci:local in full.
- **22 Nov 01:21** Published figures corrected (still local until the push): COMPETITOR-TEST.md has a new top section for 22 November, README's Robocopy table carries tonight's figures, and the docs site's table carries build 9's run 1 (tiny files 0.92x, mixed 1.90x, big files 1.26x) with its title and note in all 18 languages, saying the 16 November figures were taken while other builds slowed Robocopy. Site tests 40 of 40. The changelog's two speed entries are written in 18 languages, applied after the legs.
- **22 Nov 01:23** Not benchmark work: ci:local in full started (01:20) and was stopped by Claude Code because the PC ran critically low on memory. Per the standing rule it is not restarted until you say so, so ci:linux, the WebKit leg and the v1.1.0 tag wait too. Free memory afterwards: 20 GB; nothing of the stopped run was left running.
- **22 Nov 01:23** Stopped for the night. Paperwork done: Live-To-Do (your call on the wordmark at the top; the new spec proven), roadmap step 17.5ah, two notes to memory (timings outside the sandbox; where the speed work stands).
- **22 Nov 08:46** Not benchmark work (22 Nov): ci:local 21 of 21 green (after the url advisory fix and a best-of-three timing test); ci:linux 7 of 7 green with the WebKit leg 106 of 106 (after Docker's update made old root-owned files read-only, and Linux-only lints and tests were fixed). The owner's call: the wordmark never turns. Release build 10 started.

---

## 1. Build 7, before any change (21 Nov, 20:41)

`node apps/freally-ui/scripts/bench-app.mjs --workload=small,mixed,large`

| What was copied | Robocopy | engine | app | app vs Robocopy | app vs engine |
|---|---|---|---|---|---|
| 10,000 files of 4 KB (39 MB) | 5.64 s | 6.90 s | 7.12 s | 0.79× | 97 % |
| 1,200 files of 16 KB to 1 MB (456 MB) | 1.40 s | 0.72 s | 0.94 s | 1.48× | 76 % |
| 2 files of 512 MB (1 GB) | 0.33 s | 0.31 s | 0.29 s | 1.13× | 106 % |

The window was never held more than 18 ms during a copy, and every file had
its row in the history.

## 2. The small tree again, twice more, build 7 (21 Nov, 20:44 and 20:46)

The first small-tree run's engine figure (6.90 s) was out of line with what
it usually measures, so the small tree was run twice more.

| Run | Robocopy | engine | app | app vs Robocopy | app vs engine |
|---|---|---|---|---|---|
| 2 | 5.18 s | 5.09 s | 7.15 s | 0.72× | 71 % |
| 3 | 5.51 s | 5.02 s | 7.20 s | 0.77× | 70 % |

**Where things stood:** on many tiny files the app is about 2 s slower than
both Robocopy and its own engine (about 0.2 ms more per file). On the mixed
tree and on big files it is already ahead of Robocopy.

**First finding:** the app's own log says the engine inside the app took
7.12 s of the 7.12 s, and handling the copy's 30,022 events took only 0.11 s.
So the time is lost inside the engine as the app sets it up, not in the
window.

## 3. Benchmarks 1 to 3 were skewed by my own shell (found 23:20)

My shell runs commands in a sandbox that slows every file open. Every
timing taken through it, benchmarks 1 to 3 included, was skewed against
tools that open more files per copy, which ours does. From 23:20 on, every
timed run is outside the sandbox.

## 4. Build 7 again, outside the sandbox (21 Nov, 23:35)

| What was copied | Robocopy | engine | app | app vs Robocopy | app vs engine |
|---|---|---|---|---|---|
| 10,000 files of 4 KB | 5.28 s | 5.16 s | 7.47 s | 0.71× | 69 % |
| 1,200 files of 16 KB to 1 MB | 2.08 s | 0.80 s | 0.95 s | 2.20× | 85 % |
| 2 files of 512 MB | 0.46 s | 0.45 s | 0.45 s | 1.02× | 100 % |

## 5. The engine, piece by piece (10,000 files of 4 KB, one thread)

| What | Per file |
|---|---|
| Robocopy, or Windows' own copy call | 0.50 ms |
| Rust's own copy | 0.61 to 0.63 ms |
| our platform dispatcher | 0.96 ms |
| our engine's whole file copy | 1.13 ms |
| after fix 1 (no trip to the disk before reading the volume memory) | 1.00 ms |
| after fix 2 (the stability check's look serves the copy) | 0.95 ms |

The same tree with 4 workers (the app's default): 4.82 s before the
fixes, 4.12 s after fixes 1 and 2. Robocopy (one thread): 5.3 to 5.7 s.
Robocopy with 8 threads: 2.89 s. Our engine with 8 workers: 4.56 s (no
better than 4).

## 6. Why the app was slower than its own engine

The app's own copy is as fast as the command-line engine's. What costs is
**the app being open**: while its window was open, every copy on the PC
slowed. Two animations never stopped:

- the wordmark's 3D turn;
- a waiting ring, spinning behind the job pane's hidden totals.

With the app idle, they kept a third of a core and the GPU busy.

| The engine copying 10,000 files of 4 KB | Time |
|---|---|
| the app closed | 4.06 s |
| the app open, animations running | 5.59 s |
| the app open, the wordmark paused | 4.62 s |
| the app open, every animation paused | 4.35 s |

The fixes: no ring is drawn with nothing to show, and the wordmark rests,
facing front, while a copy runs (it still turns when nothing is copying).
**This is a change to the look: it's your call.** If you'd rather it keep
turning during copies, it costs about 1 s per 10,000 small files.

## 7. Build 8: fixes 1 to 5 (22 Nov, 00:28)

Fixes in build 8: (1) the volume memory read before any trip to the disk;
(2) the stability check's first look serves the copy; (3) no hidden ring
spinning in the job pane; (4) the wordmark rests while a copy runs; (5) the
Explorer paste hook does nothing per message once it is in.

| What was copied | Robocopy | engine | app | app vs Robocopy | app vs engine |
|---|---|---|---|---|---|
| 10,000 files of 4 KB | 5.99 s | 5.26 s | 6.00 s | **1.00×** | 88 % |
| 1,200 files of 16 KB to 1 MB | 1.58 s | 0.72 s | 0.78 s | **2.04×** | 93 % |
| 2 files of 512 MB | 0.50 s | 0.43 s | 0.46 s | **1.10×** | 93 % |

Against build 7 (section 4): the app's small-tree copy went from 7.47 s to
6.00 s (20 % faster), the mixed tree from 0.95 s to 0.78 s.

## 8. More workers, and fix 6

The engine got slower with more workers (2: 5.55 s, 4: 4.06 s, 8: 4.56 s,
16: 4.99 s). Robocopy with 4 threads does the small tree in 2.79 s. Two of
our copies running at once each took 5.99 s (20,000 files at 3,340 a
second), so part of the limit is the work each file costs inside the
engine.

Fix 6: the engine hands the platform the file's length, which it already
has, so the platform no longer opens the file again to read it.

| The engine, small tree | Before fix 6 | After fix 6 |
|---|---|---|
| per file, one thread | 0.95 ms | 0.92 ms |
| 4 workers | 4.12 s | 3.95 s |
| 4 workers, with the app's options | 4.41 s | 4.12 s |

## 9. What is left between the app and its engine (build 8, small tree)

| The app's copy of 10,000 files of 4 KB | Time |
|---|---|
| as it ships | 6.0 s |
| the window's animations paused | 6.0 s (no cost left) |
| the app's extra settings off (stability, locked files, security metadata, sparse, MOTW) | 5.83 s |
| nothing drawn at all (the page hidden, its scripts running) | 5.58 to 5.74 s |
| the command-line engine, for comparison | 5.26 s |

While copying, the window used about 2 cores. Chromium's own counters
over the 6 s: 4.1 s of work on its main thread, 1.24 s of it layout
(about 600 layout passes), mostly from the file activity list (7,295
changes) and the running head. **Fix 7** confines those layouts to the
list, its rows and the running head, without changing how they look.

The engine's remaining extra cost per file (0.92 ms against 0.61 ms for
a plain copy) is in the native copy's plumbing. About 0.09 ms of it is the
source-stability check's look after the copy. That look could be read
without opening the file, if the platform hands it back from the native
copy; that needs a change to the copy report's shape. It's the next step,
worth about 10 % on tiny files.

## 10. Where everything stands this morning

**Proven on build 9:** the full app leg, 110 of 110 green in 561 s, with the
new spec `@look.still-while-copying`. The engine and platform tests pass,
clippy is clean on the changed crates, and the UI unit tests pass (166 of
166).

**Stopped, and waiting for your word:** `ci:local` was stopped at 01:2x by
Claude Code because the PC ran critically low on memory. By the standing rule
it isn't restarted until you say so. `ci:linux`, the WebKit leg (RC part 4),
the changelog (night, day, then the new `changelog-1.1.0-speed.mjs`), the
installer (your click on Windows' permission prompt), and the commit, push
and v1.1.0 tag all wait behind it. Nothing is committed; all of it is on
disk.

**Your calls:**
1. **The wordmark resting during copies** (section 6). Keep it, or keep it
   turning at about 1 s per 10,000 small files?
2. **Restart `ci:local`?** Then `ci:linux` and the WebKit leg, and the
   release steps after them.

**To be clearly faster than Robocopy on tiny files (next steps, in order):**
1. Have the platform hand back the source's after-look from its native copy:
   0.09 ms a file, about 10 %.
2. Make the app's extra checks cheaper (0.2 s on the small tree).
3. Cut what the window draws during a copy (0.35 s).

## 11. Build 12, the morning after (22 Nov, 10:19 and 10:20)

Build 12: every fix of the night, the wordmark that never turns, the intro
that lets clicks through, and the rail with the newest job at its top.
Docker Desktop and WSL closed, Antigravity closed, the installed app
closed, timed outside the sandbox. **Not as quiet as last night:**
Windows Update's worker (`TiWorker`) was running, Explorer was still
spinning one core (as last night), and an hour earlier Docker's disk file
had been compacted by 233 GB. Robocopy's own time on the tiny files rose
from 5.3–6.0 s last night to 8.3–9.0 s this morning, so this morning's
seconds can't be compared with last night's. Only the ratios within each
run can.

| What was copied | Run | Robocopy | engine | app | app vs Robocopy |
|---|---|---|---|---|---|
| 10,000 files of 4 KB | 1 | 8.99 s | 4.59 s | 7.57 s | **1.19×** |
| | 2 | 8.27 s | 4.59 s | 7.54 s | **1.10×** |
| 1,200 files of 16 KB to 1 MB | 1 | 1.13 s | 0.53 s | 0.71 s | **1.59×** |
| | 2 | 1.13 s | 0.56 s | 1.08 s | 1.05× |
| 2 files of 512 MB | 1 | 0.43 s | 0.38 s | 0.49 s | 0.88× |
| | 2 | 0.47 s | 0.36 s | 0.41 s | **1.15×** |

- **Tiny files:** the app was faster than Robocopy in both runs this morning (1.10–1.19×).
- **The engine on its own:** twice Robocopy's speed on tiny files (4.59 s against 8.27–8.99 s).
- **Big files:** a 0.4 s copy, where one run each way is within noise (0.88× and 1.15×).
- **The window keeps up:** a job's end was drawn 3–20 ms after the engine finished, and file rows stopped arriving within 0–73 ms.
- **The docs site is unchanged.** These runs aren't on the same quiet PC as last night, so they don't replace its figures (tiny files ≈ 1.0×, mixed 1.90×, big 1.26×). A rerun once Windows Update has finished would.

## 12. 17.5ak ULTRA-OPTIMIZE, the night of 6 to 7 December 2026

The roadmap's step 17.5ak: every lever tried, measured before and after
outside the sandbox (three runs each, the median), kept only if it wins.
Its legal check ran first (two agents at once, the night's record in
`docs/legal/`).

- **6 Dec 23:20** Analysis: **a quiet PC first.** Explorer was spinning one
  CPU core again (5.3 s of CPU in 5 s; 15.7 hours of CPU since it started),
  as it has since 20 November. One thread does it. Its start routine is in
  `IDMNetMon64.DLL` (Internet Download Manager 6.43.20, by Tonec, which loads
  its network monitor into Explorer), and twelve call stacks taken from that
  thread were all that module's own loop (`IDMNetMon64.DLL` → `KERNELBASE` →
  `ntdll`, and `IDMNetMon64.DLL` → `win32u`). **Our shell extension is loaded
  in Explorer but on none of those stacks: the spinning core is not ours.**
  It is the owner's to change if he wants it gone (close or update that
  download manager, or keep it out of Explorer); nothing in this app can fix
  it. A second process, `UninstallMonitor.exe` (protected, its path not
  readable), used about 16 % of a core. Both are on every run tonight, so
  tonight's seconds compare only within a run, as on 22 November.
- **6 Dec 23:30** Test: **the baseline**, the engine as it is on `5a956460`
  (`tree_bench`, release, the app's options: security metadata, sparse
  files, progress), 10,000 files of 4 KB, C: to C:, three runs each,
  interleaved, timed through PowerShell (outside the sandbox). Medians:

  | What | Time |
  |---|---|
  | Robocopy, one thread | 8.09 s |
  | Robocopy `/MT:4` | 4.06 s |
  | Robocopy `/MT:8` | 5.04 s |
  | the engine, 4 workers (the app's default) | 6.33 s |
  | the engine, 8 workers | 6.64 s |
  | the engine, 16 workers | 9.01 s |
  | the engine, 4 workers, Windows' power throttling off for it | **5.14 s** |

  More workers are still slower than four. And Windows' power throttling
  (EcoQoS) costs this copy 19 %: the benchmark runs in the background as a
  console program, as the app does whenever its window is not in front
  (every copy taken from Explorer). The app never opts out today.
- **6 Dec 23:35** Analysis: **where 16 workers wait.** Every thread of the
  engine sampled 200 times (its call stacks, through Windows' own stack
  walker) during a 16-worker copy of the small tree (6.88 s). Beside the
  copy's own work in `CopyFileExW` (about 520 samples), about 280 were in
  `GetVolumeNameForVolumeMountPointW`, which `GetVolumePathNameW` calls on
  every folder up a path, opening each. That is the engine's question
  "which volume is this folder on", asked once for each folder (and again
  after five seconds), but by all 16 workers at once when they reach a new
  folder together. Timed on its own: **2.45 ms an ask** on the bench's deep
  folder (0.70 ms on `C:\Users\miken`), against **0.064 ms** for the same
  answer read from the folder's own handle (`GetVolumeInformationByHandleW`:
  the same serial, the same file system), 38 times less.
- **6 Dec 23:45** Coding, **lever 1 (workers past 4): a folder's volume
  asked of the folder itself.** `ask_volume` (`native/windows.rs`) reads
  the serial and the file system from the folder's own handle
  (`GetVolumeInformationByHandleW`) and walks the path only when the folder
  can't be opened (not made yet). A test watched failing first (one walk for
  a folder that exists), then green; the platform's 20 Windows tests pass.
- **6 Dec 23:50** Test after lever 1, small tree, three runs each,
  interleaved (the PC busier than at 23:30: Robocopy's one thread took
  16.2 s, so only the ratios within this run count):

  | Workers | before | after | |
  |---|---|---|---|
  | 4 | 8.11 s | 7.78 s | 4 % faster |
  | 8 | 7.36 s | 6.28 s | 15 % faster |
  | 16 | 9.20 s | 6.08 s | **34 % faster** |

  Robocopy `/MT:4` in the same run: 7.07 s. **More workers now help instead
  of hurting** (16 workers beat 4 by 22 %). Kept.
- **7 Dec 00:00** Coding, **lever 2: the copier at full speed while a job
  runs.** `freally_platform::full_speed()` (a counted guard, `full_speed.rs`)
  tells Windows not to throttle this process's execution speed
  (`SetProcessInformation`, `ProcessPowerThrottling`) while any job runs,
  and the last job's end gives the choice back to Windows. Held by the app's
  job runner (beside keep-awake) and by the command line's copy and move.
  A test watched failing first (the process still throttled while a job
  held it), then green. Its measure is 23:30's: 6.33 s against 5.14 s, 19 %
  faster on the small tree (the benchmark tool's own `full` switch makes the
  same call). Kept; the app-level figure comes with the release build.
- **6 Dec 23:55** Test: **how many workers, now.** With lever 1 in, at full
  speed, three runs each, interleaved (Robocopy in the same rounds):

  | Workers | 10,000 × 4 KB | 1,200 mixed (456 MB) |
  |---|---|---|
  | 4 | 4.42 s | 0.65 s |
  | 8 | 4.28 s | **0.55 s** |
  | 12 | 4.29 s | 0.57 s |
  | 16 | **4.24 s** | 0.59 s |
  | Robocopy `/MT:4` | 7.08 s | 1.02 s |
  | Robocopy `/MT:8` | 6.07 s | 1.02 s |

  Past four the gain is small now that the choke point is gone (the disk
  and the system's own per-file work set the pace): eight is the best of
  both trees, 3 % on the tiny files and 15 % on the mixed tree. **The
  engine, at full speed with eight workers, copies the tiny files 1.42×
  as fast as Robocopy's best here, and the mixed tree 1.85×.** ⚠ Only
  for this round: Robocopy's own times moved a lot tonight (`/MT:4` took
  4.06 s at 23:32 and 7.08 s here), so the figure to keep is the app's,
  measured on a quiet PC, before anything is published.
- **7 Dec 00:05** Coding, **lever 3: the worker count from the drives.**
  The app's Auto (Settings ▸ Transfer ▸ Threads) was a fixed four, chosen
  before anything was measured. Now each job's own two drives decide, from
  a fixed table (`VolumeTopology::recommended_tree_workers`): eight from
  NVMe to NVMe, the measured case; four for every other drive, as before;
  and the slower side decides, so a hard disk is never read by eight
  workers. A count the job, a drive's group or Settings names still wins.
  Tests watched failing first (NVMe gave four), then green.
- **7 Dec 00:15** Analysis: **two per-file looks read again, and kept.**
  After lever 1 the call stacks leave little beside `CopyFileExW`'s own
  work but the engine's looks at each file. Two were candidates; both stay,
  for the copy's safety:
  - *The clash check skipped in a folder the job just made* (cleared by the
    legal check): two source names can land on one destination name inside
    a brand-new folder (a case-sensitive source with `A.txt` and `a.txt`
    copied to NTFS; two long names shortened alike), and only the per-file
    check lets the job's clash choice (ask, keep both, skip) see the second.
    Skipping it would overwrite one with the other silently. Not done.
  - *The stability guard's after-look handed back from the native copy*
    (`CopyFileExW` passes the source's open handle to our callback): an
    editor's atomic save replaces the source by rename while the copy reads
    the old file through that handle. The look by path sees the new file
    and a move keeps its source; a look through the handle would see the
    old one, and the move would delete the version that was never copied.
    The saving was about one open a file (about 3 % on the tiny files);
    not worth that risk. Not done.
- **7 Dec 03:20** Test: **the app itself, on tonight's release build**
  (built from `ed24e328`, all three levers in;
  `node apps/freally-ui/scripts/bench-app.mjs --workload=all`,
  three runs back to back, the release app driven over WebView2 on a
  scratch profile, its history, journal and activity list all running;
  Robocopy here is its default, one thread). Medians of three:

  | Tree | Robocopy | bare engine | **the app** | the app ÷ Robocopy | the app ÷ the engine |
  |---|---|---|---|---|---|
  | 10,000 × 4 KB | 16.75 s | 4.69 s | **5.94 s** | 2.82× | 79 % |
  | 1,200 mixed (456 MB) | 2.79 s | 0.69 s | **0.67 s** | 4.16× | 103 % |
  | 2 × 512 MB | 0.59 s | 0.38 s | **0.41 s** | 1.43× | 93 % |

  Every run succeeded, every history row written (10,000 of 10,000), the
  window never held longer than 35 ms. ⚠ **Not a quiet PC:** Robocopy's
  one thread took 16 to 18 s on the tiny files, three times its 5.3 s on
  the quiet night of 22 November (Internet Download Manager's thread in
  Explorer, the other session's one-core audit). The app's own time on
  that tree, 5.94 s, is the same as that quiet night's 5.89 to 5.94 s, on
  a PC that slowed Robocopy threefold; the ratios above are tonight's
  only. The site and README keep the 22 November figures until a quiet
  PC measures these again (the roadmap's rule).
- **7 Dec 03:23** Test: **the big-file paths**, each against Windows'
  own `CopyFileExW` (the engine's default), interleaved, three runs each,
  the app's passes and full speed on (`tree_bench app,full`; one variable
  set per run). Medians:

  | Path | 2 × 512 MB | one 4 GiB file |
  |---|---|---|
  | **`CopyFileExW`, buffered (today's default)** | **0.31 s** | **2.11 s** |
  | parallel chunks (`FREALLY_PARALLEL_CHUNKS=4`) | 0.46 s | 4.11 s |
  | IoRing (`FREALLY_IORING_IO=1`) | 0.63 s | 3.39 s |
  | unbuffered overlapped I/O (`FREALLY_OVERLAPPED_IO=1`) | 0.65 s | 3.88 s |
  | `COPY_FILE_NO_BUFFERING` from 256 MB (`FREALLY_NO_BUFFERING_THRESHOLD_MB=256`) | 0.65 s | 2.96 s |
  | Robocopy, one thread (its whole process, start-up included) | 1.03 s | 3.05 s |

  **None beats the default**, on either size: the system's buffered copy
  is 1.5 to 2.1 times as fast as every other path here, where the file
  fits in free memory (18 GB free). The default stays as it is; the four
  paths stay opt-in. (The unbuffered threshold stays where Phase 43 put
  it, at free memory or 16 GB, whichever is larger.)
- **7 Dec 03:25** Test: **the whole app leg on tonight's release build**
  (`node apps/freally-ui/scripts/e2e-app.mjs --no-build`, log
  `app-leg-full-20261207-0325.log`): **114 of 115 passed** in 662.5 s
  (the last full leg, 6 Dec 04:37: 113 of 115 in 584.7 s). The app's own
  floor held: `@bench.many-files` copied 2,000 small files at **2,012 files
  a second** (floor 400; 1,663 on 6 Dec, 1,394 on 21 Nov). The one red,
  `@look.caption`, failed again run by itself (03:39): the title bar
  photographed at `#050705` against the theme's `#090c09` (the test allows
  3 levels; these are 4 and 5 off). The photo shows why, most likely: a
  Windows Security prompt from the other session's test run (a firewall
  question for that app) sat in front and held the foreground, so this
  window was drawn as an inactive one. It passed on 6 Dec, and nothing
  tonight touched the title bar. To be run again by itself once that
  prompt is answered.
- **7 Dec 05:19** Test: **what today's row redraw costs a fast copy**
  (the figure owed by the legal record before the owner chooses:
  `docs/legal/decisions-2026-12-06.md`, record 1). The release app built
  twice from the same tree: today's file rows flushed every 100 ms, and a
  build with a fixed 250 ms (four a second, the cleared alternative; built
  only to measure, never committed). `bench-app.mjs --workload=small,mixed
  --exe=<each build>`, four rounds, the order swapped each round. Medians:

  | Tree | the app, 100 ms (today) | the app, 250 ms fixed | Robocopy, one thread |
  |---|---|---|---|
  | 10,000 × 4 KB | **4.976 s** (5.10, 4.98, 4.97, 4.85) | 4.981 s (5.02, 4.96, 5.00, 4.95) | 14.05 s / 13.80 s |
  | 1,200 mixed (456 MB) | **0.707 s** | 0.750 s | 2.26 s / 2.10 s |

  **No measurable cost:** the tiny files take the same time both ways
  (0.1 %), and the mixed tree is a little faster with today's 100 ms,
  within the run's noise. Whatever the 0.35 s of window work found on
  22 Nov was, the redraw rate no longer moves the copy's time (which change
  since then did it was not traced). So drawing the rows less often wins
  nothing: the item
  is dropped from 17.5ak, and the record recommends keeping 100 ms. The
  app against the bare engine in these rounds: 79 % on the tiny files,
  76–81 % on the mixed tree.


## 13. The race against Robocopy and Windows, 7 December 2026

The owner, back in the morning: *"I also want to ensure that our file
copier/mover is just as fast as Windows because i know that robocopy is
faster than Windows and i want to ensure that mine beats both, if at all
possible on as many tests as possible"*; and of the lever 17.5ak left
untried, *"go ahead and try it and then test it with our own benchmarks"*.
At his word, his two external drives were raced too (*"Both E: and D:"*):
the T7 (Samsung, USB, solid-state, exFAT) and the easystore (WD, USB, hard
disk, NTFS). Every run's folder was removed by the script that made it; both
drives' free space was read before and after (unchanged), and nothing was
left behind.

How it was timed (scratchpad `race.ps1`, through PowerShell, outside the
sandbox): each tree copied, or moved from a fresh untimed copy on C:, by
Robocopy (one thread, the default), Robocopy `/MT:8`, Windows' own copy
engine (`SHFileOperationW`, which runs Explorer's copy engine, here with no
window) and the engine with the app's passes and the app's own worker rule
(`tree_bench app,full,conc=auto`); the tools interleaved run by run, one
untimed warm-up read first, every file counted after each run. Freally
Wavelyne's session ran a read-only history audit on one core, at below-normal
priority, through most of the morning's race; it hit every tool alike.

- **7 Dec 08:00** Test: `@look.caption` on the overnight release build, the
  firewall prompt answered: **passed** (3.7 s; 5 passed, 1 skipped, 12.2 s).
- **7 Dec 08:43** Test: **one blocking call per small file**, the lever
  17.5ak left untried (a small file's before-look, `CopyFileExW`, access
  list and after-look in one trip off the async runtime instead of one
  each). The engine A/B, `45a925a0` against the change, the app's passes,
  eight workers, C: to C:, five runs each, medians: 10,000 files **4.090 s →
  4.040 s** (1 %, inside the runs' spread), 1,200 mixed files 0.520 s →
  0.530 s. The engine finds nothing to win; the release app is timed both
  ways from one build (`FREALLY_ONE_CALL=0`) before it is kept or dropped.
- **7 Dec 08:44–10:15** Test: **the race**, medians (three runs; the
  easystore's small trees one run, its others two), seconds:

  | To | Op | Tree | Freally | Robocopy /MT:8 | Robocopy | Windows |
  |---|---|---|---|---|---|---|
  | C: | copy | 10,000 × 4 KB | **4.15** | 5.87 | 13.48 | 62.91 |
  | C: | copy | 1,200 mixed | **0.58** | 0.74 | 2.10 | 7.51 |
  | C: | copy | 2 × 512 MB | **0.378** | 0.407 | 0.519 | 0.485 |
  | C: | move | 10,000 × 4 KB | **0.057** | 6.26 | 18.22 | 0.103 |
  | C: | move | 1,200 mixed | **0.028** | 0.87 | 2.14 | 0.063 |
  | C: | move | 2 × 512 MB | **0.026** | 0.56 | 0.66 | 0.066 |
  | T7 | copy | 10,000 × 4 KB | **38.05** | 54.06 | 59.17 | 128.61 |
  | T7 | copy | 1,200 mixed | **5.38** | 6.59 | 11.69 | 22.71 |
  | T7 | copy | 2 × 512 MB | **2.50** | 4.38 | 3.03 | 4.99 |
  | T7 | move | 10,000 × 4 KB | **39.78** | 58.57 | 78.25 | 198.65 |
  | T7 | move | 1,200 mixed | **7.42** | 9.43 | 13.45 | 34.41 |
  | T7 | move | 2 × 512 MB | **2.60** | 2.63 | 3.41 | 3.56 |
  | easystore | copy | 10,000 × 4 KB | **21.72** | 27.03 | 37.09 | 114.21 |
  | easystore | copy | 1,200 mixed | **8.04** | 8.65 | 11.88 | 22.06 |
  | easystore | copy | 2 × 512 MB | 18.66 | 18.77 | **14.99** | 16.50 |
  | easystore | move | 10,000 × 4 KB | **23.20** | 25.58 | 42.67 | 167.17 |
  | easystore | move | 1,200 mixed | **8.57** | 8.82 | 9.48 | 23.61 |
  | easystore | move | 2 × 512 MB | **15.39** | 15.94 | 18.78 | 19.81 |

  **Freally fastest in 17 of 18.** Windows' engine is the slowest on every
  tree of small files (15× ours on C:); a move on one drive is a rename for
  Freally and Windows alike, and a copy and delete for Robocopy. The one
  loss: big files to the hard disk.
- **7 Dec 10:17** Analysis, the hard disk: **found the drive probe failing on
  C:**. The probe printed the easystore as USB/hard disk and the T7 as
  USB/solid-state, but C: (a KIOXIA NVMe) as "Other, unknown": it opened
  the volume for reading, which Windows grants on the system drive only to
  an administrator. So the app never gave C: to C: the eight workers 17.5ak
  measured. Fixed (`d9675b88`: opened with no access; the storage query
  needs none), test watched failing without an administrator's rights.
- **7 Dec 10:17–10:24** Test: the worker count on the hard disk (C: to the
  easystore). 10,000 files: one worker 30.1 s, two 27.7 s, four **22.2 s**
  (Robocopy /MT:8 23.0). 1,200 mixed: 10.7 / 8.5 / 9.6 s (Robocopy 13.2).
  Fewer workers lose the small files, so four stay.
- **7 Dec 10:29** Test: the big files, **the disk settled between runs**
  (the script waits until the disk writes under 1 MB/s for three seconds: a
  hard disk is still writing a run's last data, held in Windows' cache, when
  the next run starts). Six runs, medians: Freally, one worker **12.69 s**,
  Windows 13.90, Freally (four) 14.24, Robocopy 14.80, `/MT:8` 15.32. Two
  big copies side by side seek the disk's head between them.
- **7 Dec 10:38** Test: past the cache (`FREALLY_NO_BUFFERING_THRESHOLD_MB=256`),
  four runs: 14.41 s against 15.95 s through it, faster in every round
  (Windows 16.13). Built as a rule, then re-raced on a quieter disk at
  10:46: Freally 12.35, Windows **10.52**, Robocopy 10.75, `/MT:8` 12.58.
  Still behind.
- **7 Dec 10:56 and 11:01** Test: **bigger writes**, through the overlapped
  copier, past the cache, three runs each: 1 MB × 4 in flight 13.57 s, 16 MB
  × 2 11.89 s, 64 MB × 2 10.78 s, 64 MB × 1 11.12 s, 256 MB × 1 10.43 s
  (one 12.77), **128 MB × 1 10.53 s** (10.46, 10.53, 10.74: ahead of
  Robocopy's 11.43 and Windows' 13.74 in every round). Taken: a hard disk,
  on any bus, takes files from 256 MB through the overlapped copier in
  128 MB writes, one in flight, past the cache; fixed entries of the
  per-drive table, never adapted while copying (the register's 17.5ak
  check), 128 MB of memory per big file in flight.
- **7 Dec 10:50** Test: C: to C: again with the probe fixed (eight
  workers): 10,000 files **4.00 s** (`/MT:8` 5.59, Robocopy 12.35, Windows
  57.24), 1,200 mixed **0.53 s** (0.73, 1.57, 6.58), 2 × 512 MB **0.368 s**
  (0.387, 0.480, 0.482).
- **7 Dec 11:08** Test: **the gap, closed**, the rule built in, no
  switches, settled. Copied, four runs: **Freally 10.79 s**, `/MT:8` 12.95,
  Robocopy 13.21, Windows 13.56 (ours fastest in three of four; 13.26 the
  other). Moved, three runs: **Freally 10.62 s**, `/MT:8` 14.20, Robocopy
  15.07, Windows 18.08 (ours fastest in all three).
- **7 Dec 11:17–11:44** Release build from `e7d938f5` (the app 21.5 min,
  the command line 5.1 min, the helper 0.6 min).
- **7 Dec 11:45** Test: **the one call in the release app**, timed both ways
  from the one build (`FREALLY_ONE_CALL=0` for every file the async way),
  `bench-app.mjs --workload=small,mixed --tools=app`, eight rounds,
  alternating on/off/off/on. 10,000 files: on 5.22, 5.01, 4.90, 4.96 s
  (median **4.99**), off 4.90, 4.94, 4.93, 5.11 (median **4.94**): level.
  1,200 mixed: on 0.59, 0.57, 0.58, 0.63 (median **0.585**), off 0.66, 0.63,
  0.63, 0.58 (median **0.63**): **7 % faster on**, ahead in three of the four
  pairs. In the app the async runtime also carries the window's events, so
  a trip less per file shows where the bare engine showed nothing. **Kept**
  (`FREALLY_ONE_CALL=0` stays, to time it again). The app against this
  morning's overnight build: 10,000 files about 4.9–5.0 s against 5.94 s
  (most of it the probe fix's eight workers).
- **7 Dec 11:47** Test: **the race live on the screen** (the owner: *"test
  this with a real command line window of robocopy and windows and with my
  release version of my app itself as well, right like cdp-style"*):
  `bench-app.mjs --workload=small,mixed,large --live`, C: to C., Robocopy in
  its own console window with its normal output, Windows' copy with its own
  dialog, the release app driven over CDP:

  | Tree | the app | Robocopy (its window) | Windows (its dialog) | the command line |
  |---|---|---|---|---|
  | 10,000 × 4 KB | **4.89 s** | 25.30 s | 31.31 s | 5.42 s |
  | 1,200 mixed | **0.72 s** | 3.04 s | 4.60 s | 0.51 s |
  | 2 × 512 MB | **0.43 s** | 0.86 s | 0.72 s | 0.45 s |

  The app 5.2×, 4.3× and 2.0× Robocopy, 6.4×, 6.4× and 1.7× Windows; every
  file and every history row there, the window never held more than 15 ms.
  A console that prints every file name costs Robocopy itself: its own
  summary said 24 s for the small tree, against about 12 s hidden.
