> Rebuilt 2026-12-05 from the commit messages of `a0ed738`, `e70f6eb`, `9d5b9d9`, `ba36c3b`, `5789a02`, `23b8013` and `e28e236` (2026-04-26) and `7b3ef75` (2026-04-25), `docs/ROADMAP.md` (*Phase 38 follow-up — throughput / GUI / cross-volume performance series*), `docs/CHANGELOG.md` (*Phase 39 — Robocopy-tier engine throughput*), `README.md` (Performance), the surviving fragment of `docs/RESEARCH_PHASE_40.md`, `docs/RESEARCH_PHASE_42.md`, `COMPETITOR-TEST.md` and the code in `crates/freally-platform/src/native/`; the original was lost on 2026-11-26.

# Phase 39 — Windows file-copy internals and the user-mode ceiling (2026-04-26)

A **two-agent deep dive** across Windows file-copy internals, written on 26 April 2026 (commit `e70f6eb`, 02:44). It asked one question: how close is the engine to the fastest copy a normal, unprivileged Windows program can make on NTFS and NVMe, and what would close the gap? Its answers set the engine's defaults that night, and the defaults of the Phase 40 and 41 work that followed.

`RESEARCH_PHASE_40.md` (the UI bypass and the Win32-skip evaluation) built on it. `RESEARCH_PHASE_42.md` (a 270-source pass) replaced and supplemented both.

> **Which Phase 39.** This is the *performance series* Phase 39. The roadmap numbers these perf-only commits 39, 40 and 41 inside *Phase 38 follow-up*, "to avoid confusion with the feature-roadmap Phase 39+". The feature Phase 39 is a different thing: the browser-accessible recovery UI (`freally-recovery`, commit `10b92b6`, 2026-04-28). No research document for that one is known.

---

## TL;DR

- **Robocopy has no secret.** It is plain `CopyFileEx` per file, with `/MT` running several *files* at once. It never splits one file, never calls `SetFileValidData`, and never issues `FSCTL_DUPLICATE_EXTENTS`.
- **Block clone is the only ceiling-breaker.** `FSCTL_DUPLICATE_EXTENTS_TO_FILE` on ReFS and Windows 11 Dev Drive. The engine already had it, through the `reflink-copy` crate, tried first when source and destination share a volume.
- **No new API closes the gap.** IoRing is 2–3 % over IOCP. Scatter/gather, memory-mapped copies, kernel drivers and AVX-512 tricks all lose or don't apply.
- **The headroom is queue depth and zero-fill skipping**, not new calls.
- **The ceiling:** about 6 GiB/s in user mode on NTFS, with queue depth 16–32 and unbuffered I/O. At the time of writing the engine measured 1,657 MiB/s, about 25–30 % of it.
- **After the series** (Phase 39 to 41), the roadmap's verdict: the engine is at about 75–85 % of the *practical* user-mode ceiling for NTFS on NVMe. The rest needs kernel-mode work that breaks end-user setup (an EV certificate, WHQL signing, Secure Boot).

---

## The levers, one by one

| Lever | What the research found | Verdict |
|---|---|---|
| Robocopy's method | `CopyFileEx` per file; `/MT` is parallel across files, not within one | Nothing to copy from it beyond what the engine does |
| Block clone (`FSCTL_DUPLICATE_EXTENTS_TO_FILE`) | The only "ceiling-breaker", on ReFS / Dev Drive, same volume | Already shipped (`reflink-copy`, called first by the dispatcher) |
| IoRing | About 2–3 % over IOCP on Windows 11 builds of the time. Linux's io_uring wins come from SQPOLL, which Windows does not implement | Not worth the effort then |
| `ReadFileScatter` / `WriteFileGather` | Built for SQL Server's random I/O, not sequential copies | Out |
| Memory-mapped copy | Slower: a write fault reads the page first (per *The Old New Thing*) | Out |
| Kernel minifilter / driver | Needs WHQL signing (about $300–500 a year, ongoing) and a reboot to install | Not viable for an indie app; under the owner's rule of 2026-11-30 (nothing paid, ever) it stays out for good |
| AVX-512 non-temporal stores | Irrelevant: with `FILE_FLAG_NO_BUFFERING` the device's DMA moves the bytes, not the CPU | Out |
| Queue depth | NTFS on NVMe tops out near 6 GiB/s at QD 16–32 unbuffered | **The real headroom** → the overlapped path |
| NTFS lazy zero fill | Pre-sizing a file makes NTFS zero the new space as it is written; `SetFileValidData` skips that (admin only) | **Real headroom** → the opt-in skip |
| DirectStorage, the NT layer, raw volume access | Grouped as "Tier-2+" with IoRing, scatter/gather and kernel drivers: each yields under 5 % or breaks the end user's setup (`RESEARCH_PHASE_40.md`, quoting this document's verdict) | Skipped. The per-item reasoning for these three is not preserved |

---

## Measured on the way (Windows 11, NVMe, 10 GiB, same volume C:→C:)

**The overlapped-I/O sweep** (`a0ed738`, 02:24):

| Path | MiB/s |
|---|---:|
| `CopyFileExW`, default | 1,510 |
| Overlapped, buffered, 1 MiB × 4 | 1,420 |
| Overlapped, unbuffered, 4 MiB × 4 | 1,636 (+8 %) |
| Overlapped, unbuffered, 1 MiB × 8 | 1,537 |
| Overlapped, buffered, 4 MiB × 8 | 1,630 (+8 %) |
| Overlapped, buffered, 4 MiB × 16 | 1,575 |
| Parallel chunks, 4 (then the default for files ≥ 1 GiB) | **1,657 (+10 %)** |

Parallel chunks beat the best overlapped setting by 1.3 %, so the overlapped path shipped opt-in only.

**After the fast-copy hook was wired** (`9d5b9d9`, 03:01):

| Layer | Before | After |
|---|---:|---:|
| Command line (engine) | 1,657 | **2,429** (+47 %) |
| The app | 591 | **893** (+51 %) |

The re-bench that flipped parallel chunks off: parallel-4 **1,128** MiB/s against raw `CopyFileExW` **2,429** (−54 %). One stream already fills a modern NVMe's queue; four streams add seeks and handle opens and fight over the same queue.

The two figures for `CopyFileExW` differ (1,510 at 02:24, 2,429 at 03:01). The 03:01 commit found the command line had been calling the engine without the platform's fast-copy hook. The sources do not say whether the 02:24 figure was affected.

**After Phase 40's named-pipe broker** (`ba36c3b`, 03:33): the app **2,198** MiB/s, 90 % of the engine. Pre-Phase-39 baseline: 600.

**The field that night** (engine layer): Robocopy 1,305, `cmd copy` 940–1,147, FastCopy 926–1,006, TeraCopy 855 MiB/s.

---

## What shipped from it

All on 2026-04-26, local time. Each commit also appears under a second id in `git log --all` (`858c4c5`, `4840999`, `5324e48`, `9c44a1d`, `0dd9436`, `50ef461`, `3b4ca6b`); the ids below are the ones on `main`.

| Commit | What |
|---|---|
| `a0ed738` 02:24 | **Overlapped-I/O fast path** (`native/windows_overlapped.rs`): `FILE_FLAG_OVERLAPPED` and `FILE_FLAG_NO_BUFFERING` on both files, an I/O completion port with 4 × 1 MiB slots, the destination pre-sized to whole sectors and trimmed at the end, `CancelIoEx` with drained completions on cancel. Opt-in, files ≥ 256 MiB. Tunables: `…_OVERLAPPED_IO`, `…_BUFFER_KB`, `…_SLOTS` (1–64), `…_NO_BUFFERING`. Tests: `overlapped_copy_4mib_byte_exact`, `overlapped_copy_under_one_buffer_byte_exact`, `requested_gates_default_off`. |
| `e70f6eb` 02:44 | **Journal batching:** the journal had committed (and synced) every ~50 ms progress tick, about 320 syncs on a 10 GiB copy. Now the latest checkpoint per file is written at most once a second; the first checkpoint and every finish are written at once. A crash loses at most a second of detail. **`SetFileValidData` opt-in** (`…_SKIP_ZERO_FILL=1`) in the parallel and overlapped paths; projected +5–15 % on cold writes for admins who opt in. **This document and `PERFORMANCE_TUNING.md`** (the docs were never committed; see below). |
| `9d5b9d9` 03:01 | **The fast-copy hook attached everywhere:** the command line's `copy`, the app's start, re-run and shell-enqueue paths had all copied without it, so every copy fell to the pure-Rust loop. **Parallel chunks off by default** (opt in with `…_PARALLEL_CHUNKS=<N>`). **Progress to the window throttled to 120 ms** in `forward_events` (about 80 messages a second down to about 8); a Tauri discussion (#11915) reports 10–200 ms per `emit` on Windows 11. |
| `ba36c3b` 03:33 | Phase 40: the **named-pipe broker**. A second `--enqueue` launch forwarded its arguments in 110 ms instead of booting a whole second app (about 5,000 ms). |
| `5789a02` 03:44 | Phase 41: **cross-volume auto-engage** of the overlapped path for files ≥ 1 GiB (8 slots, 4 MiB, cached I/O, Robocopy's USB tuning), with `…_DISABLE_AUTO_OVERLAPPED` to opt out. Expected +30–50 % on a USB SSD; not measured that night. |
| `23b8013`, `e28e236` | The README's Performance section, and the merge of the whole series. |

At the time the variables were named `COPYTHAT_*`. Today they are `FREALLY_*` (`FREALLY_OVERLAPPED_IO` and so on). The commit `e70f6eb` names "two docs", this one and `PERFORMANCE_TUNING.md`, but changes only code files. The two docs were never committed (the roadmap: "never in git"), which is how they were lost.

---

## Confirmed dead ends

Phase 42's 270-source pass re-checked these and agreed:

- **Memory-mapped copies:** page faults; cannot combine with unbuffered I/O.
- **Scatter/gather:** only wins on many small page-aligned buffers.
- **DirectStorage:** a read-only, NVMe-to-GPU path for game assets, not a copy primitive.
- **IoRing:** read-optimised; 2–3 % over IOCP for read-heavy work only. There is no IoRing copy operation.
- **Parallel chunks on one physical device:** contend on the device's queue (−25 % / −76 % in Phase 13c, −54 % in Phase 39).
- **`SetFileValidData` on by default:** it exposes the old contents of the clusters until they are overwritten. Phase 39's design kept it behind a switch.

---

## What became of it

| Later | What changed |
|---|---|
| Phase 42 | A topology probe (`IOCTL_STORAGE_QUERY_PROPERTY`) chooses the overlapped path's buffer, depth and cache use per bus. Research re-confirmed single-stream `CopyFileExW` as the right default on consumer NVMe. |
| Phase 46 (2026-04-30) | `SetFileValidData` **on by default when elevated**. Same-volume NVMe was routed through the overlapped path, cut 256 MB and 512 MB copies from about 4,064 to about 1,400 MiB/s, and was **reverted** the same day (`870261d`). The zero-fill default stayed. |
| Phase 47 (2026-04-30) | An **IoRing** path (`windows_ioring.rs`), opt-in with `FREALLY_IORING_IO=1`, never benchmarked to a win. Explicit block clone on ReFS made a cold 10 GB Dev Drive copy 51× faster. |
| Gemini's review (2026-12-02) | B-3: the overlapped tuning passed as a value, never written into the process environment (`72bc347`). B-4: an unbuffered copy of an odd size no longer fails on its last write (`6783ef9`). |
| Settings | Parallel chunks became a Settings → Transfer switch, "RAID / arrays only", that warns it slows a single SSD or NVMe. The *Settings → Performance* panel proposed for a "Phase 39.5" was never built. |
| 17.5ak (open) | Tries the big-file levers again against `CopyFileExW` on 512 MB and 4 GB: the unbuffered threshold, larger overlapped buffers, parallel chunks, IoRing. |

Where the switches stand today is in [`PERFORMANCE_TUNING.md`](PERFORMANCE_TUNING.md).

---

## End-user impact summary

Everything Phase 39 shipped runs in user mode. No driver, no service, no admin install, no reboot. The overlapped path and parallel chunks were opt-in. The zero-fill skip needed both an opt-in and an elevated process; since Phase 46 it needs only the elevated process. Nothing paid was needed, and nothing kernel-mode was added.

---

## What this rebuild could not recover

- The original's list of sources and each agent's own findings. Only the conclusions quoted in the commits, the roadmap and `RESEARCH_PHASE_40.md` survive.
- The reasoning for DirectStorage, the NT layer and raw volume access beyond the "under 5 % or breaks the end user's setup" verdict.
- Whether the original had sections beyond these. Its size was 10,670 bytes.
