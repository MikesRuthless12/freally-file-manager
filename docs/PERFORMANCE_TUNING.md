> Rebuilt 2026-12-05 from the code (`crates/freally-core/src/options.rs`, `engine.rs`, `tree.rs`, `stability.rs`; `crates/freally-platform/src/dispatcher.rs`, `topology.rs`, `helpers.rs`, `reflink_path.rs`, `native/windows.rs`, `linux.rs`, `macos.rs`, `parallel.rs`, `windows_overlapped.rs`, `windows_ioring.rs`; `crates/freally-shape`; `crates/freally-journal/src/sink.rs`; `apps/freally-ui/src-tauri/src/runner.rs`, `commands.rs`; `xtask/src/bench.rs`; `apps/freally-ui/scripts/bench-app.mjs`; `scripts/bench-phase42.ps1`), `docs/BENCHMARKS.md`, `docs/BENCHMARKS_PHASE_42.md`, `COMPETITOR-TEST.md`, `Benchmarks-11-26.md`, `README.md`, `docs/ROADMAP.md` (the Phase 39–41 series, 17.5ah, 17.5ai, 17.5ak), `docs/RESEARCH_PHASE_42.md`, `docs/reviews/gemini-2026-12-01.md` and the commits named below; the original was lost on 2026-11-26.

# Performance tuning

Freally File Manager picks its own fast path for every file. Most people never need anything on this page. It is here for two kinds of reader: someone whose copies are slower than they expect, and someone who wants to measure the engine against other copiers.

Every default below was chosen from a measurement. Every measurement was taken on **one machine**: an HP OMEN Transcend 16 laptop (Intel Core i9-13900HX, 32 GB DDR5-5600, KIOXIA XG8 1 TB PCIe 4.0 NVMe as C:, NTFS, Windows 11). Your numbers will differ.

---

## 1. What limits a copy

A copy is never faster than the slower of its two drives. From `docs/BENCHMARKS.md`:

- **The drives, most of all.** NVMe is several times faster than SATA, and many times faster than a hard drive. A USB drive is held to its port and cable.
- **The number and size of files.** Many small files are bound by the file system and the processor (each costs an open, a create and a close). A few big files are bound by the drives.
- **The file system.** exFAT handles many small files more slowly than NTFS.
- **Antivirus.** Real-time scanning reads each new file as it lands (section 16).
- **A laptop's power and heat**, and **whatever else is running**.

While a copy runs below its expected rate, the header shows a badge naming the cause: source disk, destination disk, network, antivirus, processor or heat (Phase 47, `freally-diag`). A sampler classifies it once a second. Since Gemini's review (O-12) it runs on its own thread and rests while no job runs.

---

## 2. The settings that change speed

| Where | Setting | Default | Effect on speed |
|---|---|---|---|
| Settings → Transfer | Buffer size | 1 MiB | Used by the byte-by-byte engine only (section 4). |
| Settings → Transfer | Concurrency | Auto (4 workers) | Files copied at once inside one job. Manual: 1 to 16. |
| Settings → General | Jobs at once | 1 | Other jobs wait in order. 0 runs every job at once. |
| Settings → Transfer | Reflink / fast paths | Prefer | *Prefer* = clone, then OS copy, then engine. *Avoid reflink* skips the clone. *Always use async engine* skips every fast path (slowest). |
| Settings → Transfer | Sync to disk on close | off | Slower, safer: waits for the bytes to reach the disk. |
| Settings → Transfer | Parallel multi-chunk copy (RAID / arrays only) | off | Section 8. Slows a single SSD or NVMe by 25 % to 76 %. |
| Settings → Transfer | Verify after copy | off | Turns off the OS fast path for that job (section 3). xxHash3 is the fastest check. |
| Settings → Transfer | Source stability | Warn | Section 14. |
| Settings → Network | Speed limit | none | While a limit is active, the fast path is off (section 15). |
| Settings → Drive queues | Workers | inherit | Per destination group. Set 1 for a spinning disk. |

---

## 3. How one file is copied

**The engine** (`freally-core/src/engine.rs`) first decides whether the OS fast path may run. It may not when:

- verification or provenance is on (both hash the bytes as they are written);
- a bandwidth limit is active (reflink and `CopyFileExW` move bytes the limiter never sees; found 2026-11-17, 8,000 files under a 2 MiB/s cap copied in a second);
- the strategy is *Always use async engine*.

Otherwise it hands the file to the platform's **dispatcher** (`freally-platform/src/dispatcher.rs`) with the length it already read. Since 2026-11-22 (`FastCopyHook::try_copy_known`) the platform no longer opens the file again to read its size.

**The dispatcher** tries, in order:

1. **Reflink (block clone)**, only when source and destination are on the same volume, and only under *Prefer*. On Windows it is skipped for NTFS destinations (NTFS has no clone call; Phase 43). It is tried on every other file system, ReFS and Dev Drive included (Phase 47 removed a skip there).
2. **The OS-native copy** (below).
3. **The async engine**, byte by byte.

### Windows (`native/windows.rs`)

`try_native_copy` takes the first branch that applies:

| # | Branch | When |
|---|---|---|
| 1 | IoRing | `FREALLY_IORING_IO=1` and the file ≥ 256 MiB. Falls through if the OS lacks IoRing. |
| 2 | Overlapped I/O, from the environment | `FREALLY_OVERLAPPED_IO=1` and the file ≥ 256 MiB. |
| 3 | Overlapped I/O, from the topology probe | Not disabled, and the file ≥ the topology's threshold (section 7). |
| 4 | Parallel chunks | The *Parallel multi-chunk* setting, `FREALLY_PARALLEL_CHUNKS`, or a RAID/SMB/iSCSI/VHDX destination, file ≥ 1 GiB. |
| 5 | `CopyFile2` with sparse copy | A sparse source on Windows 11 22H2 or later. |
| 6 | `CopyFileExW` | Everything else. |

The *Parallel multi-chunk* setting skips branches 1 to 3. Branch 3 catches RAID, SMB, iSCSI and VHDX destinations before branch 4 can, unless `FREALLY_DISABLE_AUTO_OVERLAPPED=1`.

Before branches 5 and 6 the source's attributes are read once (`GetFileAttributesExW`). A OneDrive placeholder, an EFS-encrypted file and an NTFS-compressed file each print a note. On a UNC destination `COPY_FILE_REQUEST_COMPRESSED_TRAFFIC` is added, which asks SMB 3.1.1 for traffic compression.

### Linux (`native/linux.rs`)

`copy_file_range(2)` in a loop, 16 MiB per call. On reflink-capable file systems the kernel turns it into a clone. If it returns `EXDEV` or `EINVAL` and the source is under 2 GiB, `sendfile(2)` takes over. Each call runs on the blocking pool and is retried on `EINTR` (Gemini's review, O-5). There is no parallel-chunk path on Linux.

### macOS (`native/macos.rs`)

`copyfile(3)` with `COPYFILE_ALL | COPYFILE_CLONE`: the same call Finder and `cp` use. On APFS it can become a `clonefile()` clone.

---

## 4. Buffer sizing

The byte-by-byte engine sizes its buffer per file with `CopyOptions::buffer_size_for_file`:

| File size | Buffer |
|---|---|
| 0 bytes | 64 KiB (the minimum) |
| Smaller than the configured buffer | The file's size, rounded up to whole 64 KiB blocks |
| Up to 4 GiB | The configured buffer (default 1 MiB) |
| 4 GiB or more | 4 MiB, if the configured buffer is smaller |

The window is 64 KiB to 16 MiB. Since Gemini's review (O-14, `ff14e4c`) the result is always whole 64 KiB blocks; before, a 100 KiB file got a 167,935-byte buffer.

Why 1 MiB: the Phase 13b sweep (Windows 11, NTFS C:, 50 MiB files) measured 64 KiB 1.56 GiB/s, 256 KiB 2.22, **1 MiB 2.41**, 4 MiB 1.51, 16 MiB 1.27. Below 256 KiB the per-call cost dominates. Above 1 MiB, cache locality falls and reads stop overlapping writes.

---

## 5. Concurrency and the hard-disk heuristic

- **Inside a job:** `TreeOptions::concurrency`, default 4 (`DEFAULT_TREE_CONCURRENCY`), clamped 1 to 64. The app's *Auto* is 4.
- **More workers did not help** (2026-11-22, 10,000 × 4 KiB): 2 workers 5.55 s, **4 workers 4.06 s**, 8 workers 4.56 s, 16 workers 4.99 s. Robocopy `/MT:4` did the same tree in 2.79 s. Why the engine stops gaining past 4 is open (section 20).
- **Spinning disks:** `freally_platform::recommend_concurrency` returns 1 when either side reports rotational storage. The app does not call it at enqueue time (it has a list of sources, not one pair). Use **Drive queues**: a group for the disk with *Workers* = 1 serialises it.
- **Tasks:** since Gemini's review (O-2, `5ee850b`) a file's task is spawned only once a worker slot is free. A 400-file copy went from 402 live tasks to 12 or fewer. The walk still runs ahead of the copy (`079e118`), so a job's totals are whole early.
- **The walk** hands over its first 256 entries at once, then chunks that double up to 100,000. Memory stays bounded whatever the tree's size.

---

## 6. When `CopyFileExW` skips the cache

`COPY_FILE_NO_BUFFERING` sends a file straight to the disk instead of through the page cache. Today's rule (`no_buffering_threshold`):

> **max(free physical RAM, 16 GiB)**, for every bus type. `FREALLY_NO_BUFFERING_THRESHOLD_MB` overrides it.

How it got there:

| When | Threshold | Why it changed |
|---|---|---|
| Phase 13b | 256 MiB (Explorer's) | 64 MiB was tried. It cut the 256 MiB C:→E: copy from 338 to 103 MiB/s, so 256 MiB came back. |
| Phase 38 follow-up | + env override | For A/B runs from `xtask bench-vs`. |
| Phase 42 | free RAM ÷ 4, clamped 256 MiB–1 GiB | To limit standby-list pollution. |
| Phase 43 | max(free RAM, 16 GiB) | Tools that leave writes buffered return before the bytes are on disk. Freally waited for durability and looked about 30 % slower. |
| Phase 46 | 1 GiB on NVMe | **Reverted 2026-04-30** (`870261d`): buffered `CopyFileExW` won by about 3× at 256 MiB. |

---

## 7. Overlapped I/O and the topology probe

`windows_overlapped.rs` opens both files with `FILE_FLAG_OVERLAPPED` (and `FILE_FLAG_NO_BUFFERING` when chosen). It keeps N reads and writes in flight on an I/O completion port, so the read of block n+1 overlaps the write of block n. The destination is pre-sized to whole sectors and trimmed to the exact length at the end. Cancel calls `CancelIoEx` and drains every completion.

**When it runs on its own** (`VolumeTopology::auto_overlapped_threshold`):

- SMB, iSCSI, RAID and VHDX destinations: files ≥ 1 GiB, same volume or not.
- Every other bus (NVMe, SATA, USB, SD, HDD): files ≥ 1 GiB, **cross-volume only**.

Same-volume NVMe stays on `CopyFileExW`. Phase 46 routed it through this pipeline. On the KIOXIA drive that cut 256 MB and 512 MB copies from about 4,064 to about 1,400 MiB/s, so it was reverted.

**How it is tuned** comes from `IOCTL_STORAGE_QUERY_PROPERTY`, cached per volume (`topology.rs`):

| Destination bus | Buffer per slot | In flight | Unbuffered |
|---|---|---|---|
| NVMe | 1 MiB | 8 | on |
| SATA SSD | 256 KiB | 4 | on |
| SATA HDD | 4 MiB | 1 | on |
| USB | 512 KiB | 4 | off |
| SD / MMC | 256 KiB | 2 | off |
| VHDX, iSCSI, RAID | 4 MiB | 8 | off |
| SMB | 1 MiB | 8 | off |
| Unknown | 1 MiB | 4 | off |

The topology's values are passed as a value, never through the process environment (Gemini's review, B-3, `72bc347`). The `FREALLY_OVERLAPPED_*` variables therefore tune only branch 2.

Gemini's review B-4 (`6783ef9`, 2026-12-02): an unbuffered copy whose size was not a whole number of sectors failed on its last write (`ERROR_INVALID_PARAMETER`). The last write is now rounded up and the file trimmed after.

---

## 8. Parallel chunks

`parallel.rs` splits one large file into N ranges, each with its own handles, on the blocking pool. Each chunk's buffer is the single-stream budget ÷ N, at least 64 KiB, so memory matches a single-stream copy.

It is **off** by default because it lost everywhere it was measured:

- Phase 13c, 10 GiB: C:→C: 1,080 → 809 MiB/s (−25 %); C:→E: (USB exFAT) 328 → 80 MiB/s (−76 %).
- Phase 39, 10 GiB C:→C: parallel-4 1,128 MiB/s against raw `CopyFileExW` 2,429 (−54 %).

It stays in the code for hardware where N streams reach N independent queues: striped arrays, network targets. The *Parallel multi-chunk copy* setting forces it at ≥ 1 GiB on any drive.

---

## 9. IoRing

`windows_ioring.rs` (Phase 47) submits batches of reads and writes through Windows 11's I/O ring, with pre-registered buffers and handles. Defaults: 8 slots of 1 MiB, files ≥ 256 MiB. It is **opt-in** (`FREALLY_IORING_IO=1`) and falls back on systems without IoRing. It has not been benchmarked to a win. Phase 39's research put IoRing at 2–3 % over IOCP for this work. Gemini's B-4 commit notes that the ring path has the same unaligned-last-write shape B-4 fixed; no later commit touches `windows_ioring.rs`.

---

## 10. Skipping NTFS's zero fill

When the parallel and overlapped paths pre-size a file, NTFS zero-fills the new space as it is written. `SetFileValidData` skips that pass. It needs `SE_MANAGE_VOLUME_NAME`, which only an elevated process holds.

- Phase 39: opt-in only (`FREALLY_SKIP_ZERO_FILL=1`).
- Phase 46: **on by default when elevated** (Run as administrator, an elevated shell, or the SYSTEM account). A normal double-click, even by an admin user, leaves it off.
- `FREALLY_SKIP_ZERO_FILL=0` forces the zero fill. `=1` tries anyway (harmless when not elevated).

The workers overwrite every byte before the copy ends. No other process reads the extent.

---

## 11. Clones

On a same-volume copy, a clone shares the data instead of copying it. On ReFS and Dev Drive, Phase 47 found `CopyFileExW` did **not** clone freshly written sources. The explicit `FSCTL_DUPLICATE_EXTENTS_TO_FILE` call took a cold 10 GB copy from 7,602 ms to 150 ms (51× faster). A warm 10 GB copy went from 44 ms to 163 ms: the one trade-off kept. Sending files under 1 GiB back to `CopyFileExW` was tried and was 16–19 % slower, so it was reverted (`5cc8d68`).

On Linux, OpenZFS 2.2.0–2.2.6 with `zfs_bclone_enabled=1` has a block-clone corruption bug (openzfs/zfs#15526). The app prints one warning and keeps cloning. `FREALLY_SUPPRESS_ZFS_WARNING=1` silences it.

---

## 12. Environment switches

Set them before the program starts. Several are read once per process.

| Variable | Values | Default | What it does |
|---|---|---|---|
| `FREALLY_DISABLE_AUTO_OVERLAPPED` | `1` / `true` / `on` | unset | Turns off branch 3; `CopyFileExW` again. |
| `FREALLY_OVERLAPPED_IO` | `1` / `true` / `on` | unset | Overlapped I/O for files ≥ 256 MiB (branch 2). |
| `FREALLY_OVERLAPPED_SLOTS` | 1–64 | 4 | Its I/Os in flight. |
| `FREALLY_OVERLAPPED_BUFFER_KB` | KiB | 1024 | Its buffer per slot; a multiple of the sector size when unbuffered. |
| `FREALLY_OVERLAPPED_NO_BUFFERING` | `0` / `false` / `off` | on | Its cache bypass. |
| `FREALLY_IORING_IO` | `1` / `true` / `on` | unset | The IoRing path (section 9). |
| `FREALLY_IORING_SLOTS` | 1–64 | 8 | Its depth. |
| `FREALLY_IORING_BUFFER_KB` | KiB | 1024 | Its buffer per slot. |
| `FREALLY_PARALLEL_CHUNKS` | 2–16 (clamped) | unset | Parallel chunks for files ≥ 1 GiB. |
| `FREALLY_PARALLEL_BUDGET_BYTES` | bytes | per file | Total buffer memory across the chunks. |
| `FREALLY_NO_BUFFERING_THRESHOLD_MB` | MiB | section 6 | When `CopyFileExW` skips the cache. Read once. |
| `FREALLY_SKIP_ZERO_FILL` | `0` / `1` (or `false` / `true`, `off` / `on`) | on iff elevated | Section 10. |
| `FREALLY_SUPPRESS_ZFS_WARNING` | `1` | unset | Section 11. |
| `FREALLY_LOG` | a tracing filter, e.g. `debug` or `freally_core=trace,info` | Settings → Advanced | Log detail. Logging costs time. |
| `FREALLY_PORTABLE` | not `0` / `false` / empty | unset | Portable mode. Not a speed switch. |
| `FREALLY_BENCH_CI`, `FREALLY_BENCH_DST`, `FREALLY_BENCH_VS_SIZE_MB` | | | Benchmarks (section 17). |

Variables named `FREALLY_PHASE…`, `FREALLY_VSS_…` and `FREALLY_MINIO_…` turn on optional tests. They change nothing in the app. A *Settings → Performance* panel for these switches was proposed in Phase 39 and never built.

---

## 13. Progress, the journal and the window

- **The progress watcher.** A native copy's callback only stores a byte count in an atomic (no allocation, no channel send). A watcher reads it every **50 ms** and reports once at least 16 KiB more has moved (`PROGRESS_MIN_INTERVAL`, `PROGRESS_MIN_BYTES`). Files under 16 KiB get no watcher. It ends the moment the copy returns: until 2026-11-16 it waited for its next tick, so a worker finished at most about twenty files a second (10,000 × 4 KiB took the app 212 s where Robocopy took 9). Its first tick is one interval away, never "now" (a parked first tick cost 7–11 ms a file).
- **`--quiet`** on the command line passes no callback to `CopyFileExW` or `CopyFile2` at all. It also means a copy cannot be cancelled mid-file (Ctrl+C still ends the process).
- **The window.** The runner sends aggregate progress at most every **120 ms** (Phase 39: from about 80 messages a second to about 8). File rows go to the window in one batch ten times a second (2026-11-16). The activity list and the running head are layout-contained (2026-11-22): their changes no longer re-lay out the whole window.
- **The journal** (crash resume). A journaled copy checkpoints at most every **2 s** (Gemini's review, O-1, `8324399`). Each checkpoint flushes, syncs the destination and commits a transaction; on every 50 ms progress event that was twenty a second per file. A crash loses at most 2 s of a copy. The journal's sink writes at most once a second, all pending files in one transaction (O-16).
- **History.** A write-ahead log and batched rows (2026-11-16): 2,000 rows went from 9.8 s to 0.5 s.
- **Nothing moves while idle** (17.5ai). On 2026-11-22 an endless wordmark turn and a hidden spinning ring made every copy on the PC slower while the app was open: the bare engine's 10,000 small files took 4.06 s with the app closed and 5.59 s with it open. Both are gone. `apps/freally-ui/scripts/idle-probe.mjs` and the app leg's `@look.still-while-copying` hold it.

---

## 14. The source-stability guard

A file rewritten while it is read gives a torn copy that a later verify can still pass. The guard stamps size, modification time and an identity before and after the read (`stability.rs`). Choices: *Off*, *Warn* (default), *Recopy* once, or *Fail*.

Cost, 2026-11-21: 0.13 ms a file. Since then the first look is shared with the copy, so the copy no longer looks again. The look after the copy still costs about 0.09 ms a file. Handing it back from the native copy would need a change to the copy report's shape (section 20).

---

## 15. Bandwidth shaping

`freally-shape` caps a transfer with a GCRA token bucket (the `governor` crate). It is accurate to a few milliseconds from 1 KB/s up. Settings → Network takes a fixed limit, an rclone-style schedule (`08:00,512k 18:00,10M Sat-Sun,unlimited`), or rules for metered networks, battery and cellular. A minute timer re-reads the schedule. The engine asks the bucket after every buffered read, so **a limited copy always runs on the byte-by-byte engine**.

---

## 16. Antivirus

Real-time scanning (Microsoft Defender included) reads each new file as it lands. On many small files that is often the biggest cost. Phase 42's research found Defender scans a copy twice, on the read and on the write. The rule from Phase 42 stands: excluding a folder from scanning is **your own opt-in choice**, and the app never turns antivirus off. The original's step-by-step for adding an exclusion was not preserved. Every figure in this file was measured with Defender's real-time scanning on.

---

## 17. Running the benchmarks

⚠ **Time benchmarks outside any sandbox.** On 2026-11-21 a sandboxed shell slowed every file open about ten times. It skewed results against tools that open more files per copy, Freally's engine among them. Run timed work from a normal PowerShell window.

| Tool | Command | Measures |
|---|---|---|
| Criterion, full size | `cargo bench -p freally-core --bench copy_bench` or `cargo run -p xtask --release -- bench` | `single_huge_file`, `buffer_size_sweep`, `many_small_files`, `mixed_tree`. Several minutes. |
| Criterion, CI size | `cargo run -p xtask --release -- bench-ci` | The same at small sizes (`FREALLY_BENCH_CI=1`); about 60 s. |
| Head to head | `cargo run -p xtask --release -- bench-vs` | The engine against Robocopy, TeraCopy and FastCopy (Windows) or `cp`, `rsync` and `ditto` (Unix) where installed. 256 MiB by default (`FREALLY_BENCH_VS_SIZE_MB`). Median of 5 runs after 3 warm-ups; from 1 GiB, 3 runs after 1; from 5 GiB, 2 runs after 1. Table in `target/bench-vs.md`. `FREALLY_BENCH_DST` puts the destination on another volume. |
| The app itself | `pnpm bench:app` in `apps/freally-ui` (`node scripts/bench-app.mjs --workload=small,mixed,large`) | Robocopy, the bare engine and the release app on 10,000 × 4 KiB, 1,200 mixed files (456 MiB) and 2 × 512 MiB. Windows only. Needs the release app and the release `freally`. Flags: `--files`, `--label`, `--no-app`, `--min-ratio`, `--exe`, `--tools`, `--settings`, `--still`, `--minimized`, `--metrics`, `--pause`. |
| Tree passes | `cargo run --release -p freally-platform --example tree_bench -- <src> <dst-root> [pass,…]` | The engine's tree copy with `meta`, `sparse`, `progress`, `conc=N`, `app` or `full` switched on one at a time. |
| Copy probe | `cargo run --release -p freally-platform --example copy_probe -- <src> <scratch> [modes]` | One folder copied several ways, each timed. Modes: `std1`, `stdN`, `tree`, `tree-async`, `tree-c1`, `tree-c8`, `tree-c16`, `tree-progress`, `tree-current`. |
| Five-tool sweep | `pwsh -File scripts/bench-phase42.ps1` (`-WorkDir`, `-OnlyTools`, `-Tag`), then `scripts/bench-render.ps1` | Cold and warm 256 MB, 512 MB, 10 GB and a 100-file tree against Robocopy, `cmd copy`, TeraCopy and FastCopy. The 2026-04-30 runs were elevated, so the zero-fill skip and block clone could engage. Writes `target/bench-phase42.json`, `target/bench-phase42.html` and `docs/BENCHMARKS_PHASE_42.md`. `bench-merge.ps1` merges a partial re-run. |

⚠ `bench-vs` **deletes** `C:\freally-bench-vs`, `D:\freally-bench-vs` and `E:\freally-bench-vs` (`/tmp/freally-bench-vs` on Unix) before and after each run. Do not keep anything there.

**Floors that run in tests:** `tests/smoke/phase_13_bench.rs` (100 MiB above 20 MiB/s), `tests/smoke/phase_17_5q_small_files.rs` (400 small files: each engine path held to a share of `std::fs::copy` on the same disk), and the app leg's `@bench.many-files` (2,000 files above 400 a second; 1,394 a second on 2026-11-21).

---

## 18. The figures, newest first

**2026-11-22, the release app against Robocopy, a quiet PC** (build 9, C:→C:, seconds, lower is faster):

| Tree | Robocopy | Bare engine | The app | App ÷ Robocopy |
|---|---:|---:|---:|---:|
| 10,000 × 4 KiB | 5.32–5.41 | 3.64–5.91 | 5.89–5.94 | about 1.0× (level; Robocopy 5.2–6.0 across the night) |
| 1,200 mixed, 456 MiB | 1.56–1.57 | 0.65–0.67 | 0.82–0.83 | 1.90× |
| 2 × 512 MiB | 0.48 | 0.45 | 0.38–0.41 | 1.17–1.26× |

The next morning (build 12) Windows Update was running, so only the ratios count: tiny files 1.10–1.19×, mixed 1.05–1.59×, big files 0.88–1.15×.

**2026-11-16** (other builds running; Robocopy slowed to 10.71 s): 1.63×, 1.59×, 1.63×. Before that day's fixes the app took 212.5 s on the tiny files.

**2026-04-30, Phase 47, five tools, MiB/s, median** (command-line engine, elevated, C: NTFS, cold):

| Workload | Freally | Robocopy | `cmd copy` | FastCopy | TeraCopy |
|---|---:|---:|---:|---:|---:|
| 100 files, 100 KB–150 MB | **4,308** | 3,424 | 3,172 | 1,769 | 496 |
| 512 MB | **3,605** | 3,220 | 3,122 | 1,208 | 174 |
| 256 MB | 3,200 | 3,460 | 3,765 | 1,000 | 102 |
| 10 GB | 1,988 | 2,064 | 2,095 | 1,591 | 1,134 |

First or second on 10 of 16 cells (C: and a ReFS Dev Drive, cold and warm), never below third, never behind TeraCopy or FastCopy. Full tables: `COMPETITOR-TEST.md`.

**2026-04-26, Phase 39–40, 10 GiB C:→C:**: engine 600 → 2,429 MiB/s; app 600 → 2,198 MiB/s. Robocopy 1,305, FastCopy 1,006, `cmd copy` 940–1,147, TeraCopy 855.

---

## 19. Gemini's review: the optimizations (O-1 to O-29)

The review of 2026-12-01 listed 29 costs. Each was fixed or answered on 2026-12-02 and 2026-12-03 (`docs/reviews/gemini-2026-12-01.md`).

| # | Was | Now | Commit |
|---|---|---|---|
| O-1 | Journal flush, sync and commit every 50 ms | Every 2 s | `8324399` |
| O-2 | A task per file before a free slot | Slot first, finished tasks reaped | `5ee850b`, `079e118` |
| O-3 | Plugin ticker woke 1,000 times a second | Parks between hook calls | `f29b561` |
| O-4 | S3 GET read whole files into RAM | Streams; listing and SFTP off the async workers | `7d5bbe1` |
| O-5 | Linux kernel copies on async workers | Blocking pool, `EINTR` retry, 4 GiB bound fixed | `f278a92` |
| O-6 | Power poller every 5 s, always | Blocking pool, only while its rules are on | `945a07a` |
| O-7 | scrypt and redb on the UI thread | Off the main thread | `802b2d1` |
| O-8 | Explorer hook reloaded its DLL twice a second | Loaded once | `d9a5099` |
| O-9 | Clipboard watcher on async workers | Own thread; one read per look on Linux | `5a918be` |
| O-10 | 250k-row scans and re-sorts per flush | One shared pass, no re-sort mid-copy, long lists capped | `cf408a6` |
| O-11 | Log tab asked for the error log 10 times a second | Every 3 s while a job runs | `0abda0c` |
| O-12 | Diagnostics sampler busy while idle | Own thread, rests with no job | `adf28ee` |
| O-13 | Secure delete probed the drive per file | Once per tree, one buffer for all passes | `ac303a0` |
| O-14 | Resume read the prefix twice; buffer misaligned | One read, one BLAKE3, whole blocks | `ff14e4c` |
| O-15 | A failed side of `verify_pair` let the other run on | Stops the other | `37a89d3` |
| O-16 | One journal transaction per file per flush | One per flush | `a0fa2c6` |
| O-17 | Quadratic restore and export scans | Indexed; one S3 request per range | `eae5752` |
| O-18 | Sync history full scan; watcher polled at 20 Hz | Read from the end; watcher sleeps | `50f2c82` |
| O-19 | Conflict globs compiled twice per rule per clash | Compiled once, kept | `a93625c` |
| O-20 | Merge view encoded and decoded twice | Once | `9bfd375` |
| O-21 | Blocking work on async and main threads | Moved off, in four parts | `44ab795`, `fc9af60`, `cdc0b1d`, `7bcb884` |
| O-22 | Drop Stack rewrote its file per item | One save | `36467f5` |
| O-23 | Push signers rebuilt per job and device | Kept; devices at once | `132c4e0` |
| O-24 | Hash panel walked whole trees for 2,000 rows | Stops at 2,000; thumbnail cache swept | `ca932f8`, `2b0bd8b` |
| O-25 | Unused React and Fluent packages | Removed | `dc1a186` |
| O-26 | Phone dashboard polled while hidden | Only while seen | `ebef8f2` |
| O-27 | `bench-vs` wrote its source 256 bytes at a time | 1 MiB at a time | `5c5c00e` |
| O-28 | Onboarding QR made at every start | Only when its window opens | `dad245d` |
| O-29 | CRLF translation in two passes | One pass | `7fa31ba` |

Parts declined, with reasons, are in the review file (for example O-8 keeps its 500 ms cadence; O-14 keeps `BufWriter`, which batches short network reads).

---

## 20. Still open

From 17.5ah and 17.5ak (`docs/ROADMAP.md`):

- **Tiny files:** the engine costs 0.92 ms a file against 0.61 ms for a plain copy. Ideas: hand back the stability guard's after-look from the native copy; one blocking call per small file (look, copy, stamp); events batched per file.
- **Workers past 4** get slower. Find the shared choke point (the event channel, a lock, the blocking pool).
- **The app around its engine:** the window's drawing (about 0.35 s on the tiny-file tree) and the app's extra checks (about 0.2 s).
- **Big files:** the unbuffered threshold, bigger overlapped buffers, parallel chunks and IoRing, each against `CopyFileExW` on 512 MB and 4 GB.
- **Method:** a quiet PC; every idea measured before and after, three runs, the median; kept only if it wins.

---

## Where older docs differ

- `README.md` says `COPY_FILE_NO_BUFFERING` starts at 256 MiB, and that NVMe auto-engages overlapped I/O at 256 MiB on any pairing. The code says max(free RAM, 16 GiB), and same-volume NVMe stays on `CopyFileExW` (section 6, section 7).
- `README.md` calls parallel chunks "default 4 chunks". Four is the count used when it runs; it is off by default.
- `README.md` says the journal checkpoints every 50 ms. It is every 2 s since O-1.
- `docs/BENCHMARKS.md` says Phase 13b dropped the threshold to 64 MiB. The code's history says 64 MiB regressed and 256 MiB came back.
