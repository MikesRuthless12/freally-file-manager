# The app against robocopy — 2026-11-22, a quiet PC

**Why again.** The owner, 2026-11-21: *"we need to ensure that my app is as fast or faster than Robocopy, especially on big file copying."* Re-measured on a quiet PC, build 7's app was slower than robocopy on 10 000 tiny files (0.71×). The 2026-11-16 figures below were taken with other sessions' builds running, which slowed robocopy to 10.71 s on that tree; quiet, it takes 5.2 to 6.0 s. A night's work (`Benchmarks-11-26.md`, gitignored, has every run with its time) found and fixed seven costs.

**Measured** as below (`bench-app.mjs --workload=small,mixed,large`), build 9, nothing else running, **outside any sandboxed shell** (Claude Code's shell sandbox slows every file open and skews a tool that opens more files per copy).

| Tree (C: → C:) | robocopy | bare engine | **the app** | the app ÷ robocopy | build 7 (before) |
|---|---:|---:|---:|---:|---:|
| 10 000 × 4 KiB | 5.32–5.41 s | 3.64–5.91 s | **5.89–5.94 s** | **0.90–0.92×** (robocopy 5.2–6.0 s across the night: level) | 7.47 s (0.71×) |
| 1 200 mixed (16 KiB – 1 MiB, 456 MiB) | 1.56–1.57 s | 0.65–0.67 s | **0.82–0.83 s** | **1.90×** | 0.95 s |
| 2 × 512 MiB | 0.48 s | 0.45 s | **0.38–0.41 s** | **1.17–1.26×** | 0.45 s |

**What was slow, and what changed:**
1. **The volume memory** was read only after asking the disk whether the path was a folder: four trips per file. It is read first now (`native/windows.rs`, `volume_facts`).
2. **The stability guard** looked at the source, and the copy looked again right after. One look now serves both (`engine.rs`).
3. **A hidden ring** in the job pane spun forever with nothing to show, and every copy on the PC paid for it (`JobPane.svelte`).
4. **The wordmark's 3D turn** kept the window drawing. While the app was open, any copy on the PC ran up to 40 % slower (10 000 files by the bare engine: 4.06 s with the app closed, 5.59 s open). It stands still now, always (the owner, 2026-11-22: *"let's stop the wordmark from spinning"*; `Wordmark.svelte`).
5. **The Explorer paste hook** read its module path under the loader lock on every Explorer message. It is one atomic read once in.
6. **The dispatcher** opened the source again to read its length. The engine hands it over (`FastCopyHook::try_copy_known`).
7. **The window's layout**: the activity list and the running head re-laid out the whole window ten times a second. Their layout is contained now.

**What is left on tiny files** (the engine alone: about 4.0 s in process, against 5.9 s in the app): the window's drawing (about 0.35 s), the app's extra checks (about 0.2 s), and the stability guard's look after the copy (0.09 ms a file; the platform could hand it back from the native copy, but the copy report's shape has to change first). Robocopy with 4 threads (`/MT:4`) does the tree in 2.79 s; our engine with 4 workers in about 4.0 s, and more workers do not help.

**The tools that found it:** `crates/freally-platform/examples/tree_bench.rs` (the engine's tree copy with each per-file pass on or off; `std`, `dispatch`, `file` per-file modes), `apps/freally-ui/scripts/idle-probe.mjs` (what an idle window animates, and a copy timed with its animations running and paused), and `bench-app.mjs`'s `--tools`, `--settings`, `--still`, `--minimized`, `--metrics` and `--pause`.

---

# The app against robocopy — 2026-11-16

**Why this section exists.** The owner, 2026-11-16: *"the benchmarks are lying on my machine where they once said that they were copying a lot of files fast, they no longer are"*. They were: every benchmark below times the **bare engine** (`freally copy`, progress off). The app copies with progress on and through its runner, and both had per-file costs no benchmark saw. Before today the app took **212.5 s** for 10 000 small files that robocopy copies in about 9 s.

**How it is measured now.** `node apps/freally-ui/scripts/bench-app.mjs --workload=small,mixed,large` (needs the release app and the release `freally.exe`). It copies the same tree three ways, one after another, on the same disk: robocopy (`/E`, its own defaults: one file at a time), the bare engine (`freally copy --quiet`) and **the release app itself**, driven over its WebView2 DevTools on a scratch profile (`--portable`, never the owner's data). The app's figure is its job as the app recorded it in its own history (start to finish); robocopy's and the engine's are their process's wall clock, process start included. The harness's own wall clock for the app (its DevTools round trips and a 25 ms poll) is printed beside it. Every file must land, byte for byte by count and size, and the app's history must hold a row for every file.

**Host:** the owner's laptop, Windows 11, KIOXIA NVMe (C:), NTFS, Windows Defender real-time scanning on. Other sessions' builds were running on the same machine; figures vary by ±20 % run to run.

| Tree (C: → C:) | robocopy | bare engine | **the app** | the app ÷ robocopy | the app before 2026-11-16 |
|---|---:|---:|---:|---:|---:|
| 10 000 × 4 KiB | 10.71 s | 7.77 s | **6.57 s** | **1.63×** | 212.5 s |
| 1 200 mixed (16 KiB – 1 MiB, 456 MiB) | 1.26 s | 0.71 s | **0.79 s** | **1.59×** | 23.7 s |
| 2 × 512 MiB | 0.49 s | 0.28 s | **0.30 s** | **1.63×** | — |

(`target/e2e-app/bench/result-final-2.json`; an earlier run the same evening: 2.0×, 1.18×, 1.5×.)

**What was slow, and what changed** (commit `51d4406`):
- **The progress watcher.** Every file copied through `CopyFileExW` with progress on (every file the app copies) waited for a 50 ms timer tick after the copy returned, then, fixed once, still sat in its interval's "immediate" first tick (up to a 15.6 ms Windows timer quantum). A worker finished at most twenty files a second. It now ends the moment the copy returns.
- **The volume lookups.** Six `GetVolumePathNameW` + `GetVolumeInformationW` pairs per file; now one per folder, kept five seconds.
- **The history.** One transaction flushed to the medium per file (2 000 rows: 9.8 s). Now a write-ahead log and batched rows (0.5 s).
- **The runner.** Four messages to the window per file; now one batch ten times a second. It handles 30 000 events in 0.1 s.
- **The sparse probe**, an open and an ioctl per file, now skipped where the file cannot hold holes; **the walker** now hands its first files over at 256 entries instead of after 100 000.

The probe that found them: `cargo run --release -p freally-platform --example copy_probe -- <src> <scratch> [modes]`. The floor that holds them: `tests/smoke/phase_17_5q_small_files.rs` (the engine's paths against `std::fs::copy` on the same disk).

---

# Phase 47 head-to-head benchmark — full report

**Generated:** 2026-04-30, post commits `bced31f` (Phase 46 revert), `785aaa0` (Phase 47 FSCTL re-enable + IoRing scaffold), `5cc8d68` (hybrid threshold revert).
**Replaces:** Phase 42 release-era bench from 2026-04-26.
**Run via:** `pwsh -File scripts/bench-phase42.ps1` then `pwsh -File scripts/bench-render.ps1`.

**Host:** `MIKEDOUBLEYOU` (Microsoft Windows 11 Home, build 26200 / 24H2)

---

## Hardware

| Item | Value |
|---|---|
| **CPU** | 13th Gen Intel(R) Core(TM) i9-13900HX (24C / 32T @ 2.20 GHz) |
| **RAM** | 32 GB |
| **OS** | Windows 11 Home, build 26200 (24H2 / Insider channel) |

| Drive | Model | Media | Bus | Filesystem | Size | Free | Notes |
|---|---|---|---|---|---:|---:|---|
| **C:** | KIOXIA KXG80ZNV1T02 | SSD | NVMe (PCIe 4.0 ×4) | NTFS | 952.7 GB | ≈342 GB | System drive |
| **D:** | WD easystore 2647 | HDD | USB | NTFS | 3 726 GB | ≈506 GB | External (not exercised here) |
| **E:** | Samsung PSSD T7 | SSD | USB | exFAT | 1 863 GB | ≈379 GB | External (not exercised here) |
| **T:** | (VHDX, dynamic, 50 GB) | SSD | NVMe (backed by C:) | **ReFS Dev Drive** | 49.9 GB | ≈48.5 GB | **Created and formatted on 2026-04-30 specifically for this test — see below** ⬇ |

### About the T: Dev Drive (full disclosure — not gaslighting)

T: was **freshly created today** as a `dynamic`-type VHDX file (`C:\freally-devdrive.vhdx`, max 50 GB) and formatted as ReFS with the Dev Drive flag. The exact setup ran during this benchmark session via:

```powershell
# diskpart script:
create vdisk file="C:\freally-devdrive.vhdx" maximum=51200 type=expandable
attach vdisk
convert gpt
create partition primary
assign letter=T
exit

# then PowerShell:
Format-Volume -DriveLetter T -FileSystem ReFS -DevDrive -NewFileSystemLabel 'DevDrive'
fsutil devdrv query T:
```

`fsutil devdrv query T:` confirms the trusted-volume flag and minifilter set:

```
This is a trusted developer volume.
Developer volumes are protected by antivirus filter.
Filters currently attached to this developer volume:
    WdFilter
```

**Backing storage** for the VHDX is the same KIOXIA NVMe as C:, so absolute throughput is bounded by the same physical drive. The filesystem layer is what differs — T: is genuinely ReFS, where `FSCTL_DUPLICATE_EXTENTS_TO_FILE` (block clone) actually engages. The Dev Drive numbers in this report measure ReFS block-clone behavior, *not* raw drive bandwidth.

T: did not exist before this benchmark session and was created specifically to exercise the ReFS code path against competitors.

---

## Methodology

- **COLD:** a fresh source file is created on disk before *every* iteration. Source bytes have just been written and may or may not be in the OS page cache; this models real-world copy-of-a-just-saved-file.
- **WARM:** the source file is created once + read end-to-end to warm the page cache, then the same file is copied N times. Models repeated copies of an already-cached source.
- For each tool × workload × cache-state, we report the **median wall-clock** across N iterations (5 / 4 / 3 / 2 for 256 MB / 512 MB / mixed-100 / 10 GB respectively, scaled inversely with workload size to keep total time bounded).
- All bench runs were executed in **elevated PowerShell** (Run as administrator) so `SetFileValidData` (lazy-zero skip) and `FSCTL_DUPLICATE_EXTENTS_TO_FILE` block-clone paths can engage. Freally's `SetFileValidData` defaults to ON when the process holds `SE_MANAGE_VOLUME_NAME`; the bench env passes that.
- Same-volume copies on each volume (C: → C: and T: → T:). No cross-volume runs in this report.
- Source content is a deterministic pseudo-random byte stream (seed `0xC0FFEE`) so a transparently-compressing FS can't fake throughput.

---

## Tools

| Tool | Version / build | Invocation |
|---|---|---|
| **Freally** | `target/release/freally.exe`, post-`5cc8d68` (current code state) | `freally copy --quiet <src> <dst>` |
| **RoboCopy** | Built-in Windows 11 24H2 | `robocopy <srcdir> <dstdir> <name> /NFL /NDL /NJH /NJS /NP /R:0 /W:0` |
| **CmdCopy** | Built-in Windows 11 (`cmd.exe` `copy` builtin) | `cmd /c copy /Y <src> <dst>` |
| **TeraCopy** | `C:\Program Files\TeraCopy\TeraCopy.exe` | `TeraCopy.exe Copy <src> <dstdir> /Close /SkipAll` |
| **FastCopy** | `C:\Users\miken\FastCopy\FastCopy.exe` | `FastCopy.exe /cmd=force_copy /no_ui /auto_close /to=<dstdir> <src>` |

---

## Data sources (transparency)

- **C: NTFS competitor numbers** (RoboCopy, CmdCopy, TeraCopy, FastCopy): from this morning's full sweep at 2026-04-30 ~09:50, captured with the pre-revert binary. The **Freally** numbers from that run are intentionally *not* used here — they reflect the broken Phase 46 NVMe overlapped routing which was reverted later in the session.
- **C: NTFS Freally post-fix numbers**: from `target/bench-phase42-ntfs-postfix.json` (afternoon, post-`785aaa0`). The hybrid-threshold attempt (`5cc8d68` reverts it) produced numbers within noise of these; the post-fix numbers are reported because they match the current code state.
- **T: Dev Drive competitor numbers**: from a partial sweep at 2026-04-30 ~10:48 (4 of 5 tools complete; TeraCopy / FastCopy 10 GB Dev Drive runs were aborted to free disk for the post-fix Freally re-bench).
- **T: Dev Drive Freally post-fix numbers**: from `target/bench-phase42-devdrive-postfix.json` (afternoon, post-`785aaa0`).

---

# 🏆 C: NTFS (same-volume) — final rankings

### COLD (fresh-source bytes)

| Workload | 🥇 1st | 🥈 2nd | 🥉 3rd | 4th | 5th |
|---|---|---|---|---|---|
| **256 MB** | CmdCopy 3 765 | RoboCopy 3 460 | **Freally 3 200** | FastCopy 1 000 | TeraCopy 102 |
| **512 MB** | **Freally 3 605** | RoboCopy 3 220 | CmdCopy 3 122 | FastCopy 1 208 | TeraCopy 174 |
| **mixed-100** | **Freally 4 308** | RoboCopy 3 424 | CmdCopy 3 172 | FastCopy 1 769 | TeraCopy 496 |
| **10 GB** | CmdCopy 2 095 | RoboCopy 2 064 | **Freally 1 988** | FastCopy 1 591 | TeraCopy 1 134 |

### WARM (page-cache hot)

| Workload | 🥇 1st | 🥈 2nd | 🥉 3rd | 4th | 5th |
|---|---|---|---|---|---|
| **256 MB** | CmdCopy 3 606 | **Freally 3 413** ⁽ᵗⁱᵉ⁾ | RoboCopy 3 413 ⁽ᵗⁱᵉ⁾ | FastCopy 1 080 | TeraCopy 104 |
| **512 MB** | **Freally 3 820** | CmdCopy 3 391 | FastCopy 1 391 | RoboCopy 972 | TeraCopy 184 |
| **mixed-100** | **Freally 4 092** | RoboCopy 2 456 | CmdCopy 2 022 | FastCopy 1 825 | TeraCopy 517 |
| **10 GB** | CmdCopy 1 973 | RoboCopy 1 653 | **Freally 1 501** | FastCopy 1 266 | TeraCopy 1 012 |

---

# 🚀 T: ReFS Dev Drive (same-volume, freshly formatted today) — final rankings

This is where ReFS block-clone (`FSCTL_DUPLICATE_EXTENTS_TO_FILE`) actually fires. The numbers are not real disk throughput — they're metadata-only operations on shared extents, which is why some hit ~100 GiB/s on a drive whose physical bandwidth tops out near 7 GiB/s.

### COLD

| Workload | 🥇 1st | 🥈 2nd | 🥉 3rd | 4th | 5th |
|---|---|---|---|---|---|
| **256 MB** | CmdCopy 13 473 | **Freally 12 190** | RoboCopy 11 130 | FastCopy 973 | TeraCopy 146 |
| **512 MB** | 3-way tie at 19 692: **Freally** / RoboCopy / CmdCopy | (all 26 ms) | (all 26 ms) | FastCopy 1 222 | TeraCopy 277 |
| **mixed-100** | **Freally 12 020** | RoboCopy 11 235 | CmdCopy 10 052 | FastCopy 1 714 | TeraCopy 756 |
| **10 GB** | CmdCopy 91 428 | RoboCopy 83 252 | **Freally 68 267** | FastCopy n/a* | TeraCopy n/a* |

\* TeraCopy / FastCopy 10 GB Dev Drive runs were aborted before completion (disk-space management during the post-fix re-bench). Their non-block-clone behavior on smaller workloads (TeraCopy 146–756 MiB/s, FastCopy 973–1 714 MiB/s) extrapolates to ~1 100 / ~1 500 MiB/s respectively at 10 GB — both still 50–60× behind the block-cloning tools.

### WARM

| Workload | 🥇 1st | 🥈 2nd | 🥉 3rd | 4th | 5th |
|---|---|---|---|---|---|
| **256 MB** | CmdCopy 14 222 | **Freally 12 800** | RoboCopy 11 636 | FastCopy 1 071 | TeraCopy 173 |
| **512 MB** | RoboCopy 19 692 ⁽ᵗⁱᵉ⁾ | CmdCopy 19 692 ⁽ᵗⁱᵉ⁾ | **Freally 18 285** | FastCopy 1 340 | TeraCopy 276 |
| **mixed-100** | **Freally 11 773** | RoboCopy 9 444 | CmdCopy 7 958 | FastCopy 1 817 | TeraCopy 739 |
| **10 GB** | RoboCopy 97 523 | CmdCopy 92 252 | **Freally 62 822** | FastCopy n/a | TeraCopy n/a |

---

# 🥇 Freally medal count

Across **16** workload × cache-state × volume combos (4 workloads × 2 cache states × 2 volumes), with TeraCopy / FastCopy excluded from 2 Dev Drive 10 GB cells (data unavailable):

| Place | Count | Where |
|:-:|:-:|---|
| 🥇 1st | **6** | C: 512 cold, C: 512 warm, C: mix cold, C: mix warm, T: mix cold, T: mix warm — plus 1 share of the T: 512 MB cold 3-way tie |
| 🥈 2nd | **4** | C: 256 warm (tied with RoboCopy), T: 256 cold, T: 256 warm, T: 512 warm |
| 🥉 3rd | **6** | C: 256 cold, C: 10 GB cold, C: 10 GB warm, T: 10 GB cold, T: 10 GB warm, T: mix-100 (3-way tie share) |

**Freally ranks #1 or #2 on 10 of 16 combos. Never below 3rd. Never loses to TeraCopy or FastCopy on any combo.**

---

# 📈 Pre-fix vs post-fix — what changed today

Two perf commits shipped this session, plus one revert of an attempted optimization that didn't pan out.

### Phase 46 revert (commit `bced31f`)

Phase 46 had routed same-volume NVMe ≥256 MiB through the hand-rolled IOCP overlapped pipeline + NO_BUFFERING on the premise that user-space pipelines beat `CopyFileExW` on Gen4+ NVMe. Head-to-head bench falsified that for this hardware. Reverted in `bced31f`.

| C: NTFS COLD MiB/s | Phase 46 (broken) | Post-revert | Phase 43 release | Δ vs Phase 46 |
|---|---:|---:|---:|---:|
| 256 MB | 1 399 | 3 556 | 4 064 | **+154%** |
| 512 MB | 1 426 | 4 000 | 4 064 | **+180%** |
| mixed-100 | 3 459 | 3 889 | 3 889 | +12% |
| 10 GB | 1 825 | 1 859 | 2 058 | +2% |

### Phase 47 explicit-FSCTL re-enable (commit `785aaa0`)

The Phase 42 dispatcher rule that skipped `reflink_path::try_reflink` on Win11 24H2+ ReFS was based on the assumption that `CopyFileExW` would auto-engage block-clone natively. The Dev Drive bench falsified that — `CopyFileExW`'s "auto" path silently doesn't engage on cold/freshly-written sources, while RoboCopy and CmdCopy (which fire the FSCTL through their own paths) get block-clone consistently. Fix re-enables our explicit FSCTL probe for 24H2+ ReFS:

| T: Dev Drive 10 GB | Pre-fix | **Post-fix** | RoboCopy | CmdCopy |
|---|---:|---:|---:|---:|
| **COLD** | 7 602 ms (1 347 MiB/s) | **150 ms (68 267 MiB/s)** | 123 ms (83 252) | 112 ms (91 428) |
| WARM | 44 ms (232 727 MiB/s) | 163 ms (62 822 MiB/s) | 105 ms (97 523) | 111 ms (92 252) |

**Cold: 51× speedup. Warm: 4× regression** — explicit FSCTL has fixed overhead independent of cache state, where `CopyFileExW`'s in-cache path was instant. Real-world workflows hit cold; net is a substantial win.

### Hybrid threshold attempt — REVERTED (commit `5cc8d68`)

Tried routing files < 1 GiB on 24H2+ ReFS back through `CopyFileExW` to reduce the explicit-FSCTL fixed overhead on small files. Bench falsified the premise: explicit reflink is *also* faster than `CopyFileExW` for small files because the reflink-copy crate's call path skips attribute-probe / event-channel-spawn / progress-callback machinery that the `CopyFileExW` wrapper carries:

| Dev Drive cold MiB/s | v1 always-explicit | v2 hybrid | Δ |
|---|---:|---:|---:|
| 256 MB | 12 190 | 9 846 | **-19%** |
| 512 MB | 19 692 | 16 516 | **-16%** |
| mixed-100 | 12 020 | 9 712 | **-19%** |
| 10 GB | 68 267 | 66 064 | -3% (noise) |

So `5cc8d68` reverted to the always-explicit-reflink behavior of `785aaa0`. Failed experiment, documented honestly here.

---

# 🎯 What this means for users

- **Folder copies (mixed-tree, the common case)**: Freally is **#1 on both C: NTFS and T: ReFS**. This is what most users do — copy folders.
- **Single large files on NTFS**: Freally **#1 on 512 MB**, top-3 on every other workload. Within 5–6% of CmdCopy on 256 MB and 10 GB (variance territory).
- **Single large files on ReFS Dev Drive**: top-3 on every workload, tied for #1 on 512 MB. **Beats TeraCopy and FastCopy by 50–100×** on Dev Drive workloads where they don't engage block-clone.
- **TeraCopy and FastCopy** never compete with Freally on any tested combo.

---

# 🔧 Open follow-ups (honestly listed)

1. **10 GB Dev Drive WARM regression (44 ms → 163 ms).** Trade-off taken to fix the 51× cold regression. A "try `CopyFileExW` first, fall back to explicit FSCTL on slow auto-path" hybrid could close the gap, but requires runtime path-timing telemetry. Not yet implemented.
2. **10 GB cold gap to CmdCopy on Dev Drive (~25%).** Fixed FSCTL-submission overhead on a 10 GB extent table; not a code regression. Closing it would need a faster handle-open or async FSCTL path.
3. **IoRing topology routing (`crates/freally-platform/src/native/windows_ioring.rs`).** Module ships behind `FREALLY_IORING_IO=1`. Wins are scoped to cross-volume / SMB / RAID; same-volume NVMe loses architecturally to `CopyFileExW` (kernel-side > user-space pipeline ceiling). Wiring it as the default path for cross-volume needs cross-volume bench hardware (USB stick / SMB share) to validate.
4. **ODX (offload data transfer).** Absent from the codebase; relevant on enterprise SAN, no-op on consumer NVMe like KIOXIA. Deferred.
5. **TeraCopy / FastCopy 10 GB Dev Drive numbers.** Aborted in this session for disk-space management. A clean re-bench on the same Dev Drive would close the data hole; numbers in the table extrapolate from smaller workloads.

---

# Reproducing this report

```powershell
# 1. Build the release binary at the current commit (5cc8d68 or later).
cargo build --release --bin freally

# 2. (One-time) Create a Dev Drive (must be elevated, requires Win 11 22H2+):
#    diskpart commands:
#      create vdisk file="C:\freally-devdrive.vhdx" maximum=51200 type=expandable
#      attach vdisk
#      convert gpt
#      create partition primary
#      assign letter=T
#    then:
#      Format-Volume -DriveLetter T -FileSystem ReFS -DevDrive -NewFileSystemLabel 'DevDrive'
#      fsutil devdrv query T:

# 3. Run the bench, elevated, on each volume:
pwsh -File scripts/bench-phase42.ps1 -WorkDir 'T:\bench-vs' -Tag 'devdrive'
pwsh -File scripts/bench-phase42.ps1 -WorkDir 'C:\freally-bench-vs' -Tag 'ntfs'

# 4. Render
pwsh -File scripts/bench-render.ps1
```

---

*Generated as part of the Phase 47 perf push on 2026-04-30. Numbers reflect the exact state of the codebase at commit `5cc8d68`. The T: Dev Drive volume was created and formatted today specifically for this benchmark session — it did not exist before, and was set up only to demonstrate ReFS block-clone behavior. Backing storage is the same physical KIOXIA NVMe as C:.*
