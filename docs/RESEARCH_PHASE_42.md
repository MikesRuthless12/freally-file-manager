# Phase 42 — File-copy state-of-the-art deep dive (2026-04-26)

A **swarm-research deep dive** spanning ~270 sources across 10 specialist
agents, plus a codebase audit cross-referencing every research finding
against the shipping engine. Replaces / supplements
`RESEARCH_PHASE_39.md` and `RESEARCH_PHASE_40.md`.

The full per-agent findings (with sources cited) live at
`target/research-phase-42-scratch.md`. This document is the synthesis +
gap list.

---

## TL;DR

Phase 13c-final + Phase 38–41 puts the engine **at parity or ahead of
TeraCopy / FastCopy / RoboCopy / cmd copy on every disk-bound scenario
we measured**. The 2026 research pass found **no architectural change**
that would meaningfully move that needle on consumer single-NVMe — the
Phase 38 "single-stream `CopyFileExW` is the optimum default" verdict is
research-confirmed for a **second** independent pass.

What the new research *does* surface is a **gap list of narrow
features** competitors ship that we don't. They are not throughput
deltas on our current bench matrix — they are correctness, fidelity,
edge-case, and topology-detection wins that matter on real-world user
hardware (RAID, SMB, OneDrive, Dev Drive, hardlink-heavy trees, etc.).

**Audit result:** of 21 items checked against the codebase,
**6 DONE, 6 PARTIAL, 9 MISSING**. Most MISSING items are scope-bounded
and shippable individually; none are blocking the "we beat them all"
claim on the disk-bound benches.

---

## What's already optimal — research-confirmed-CONFIRM (do not change)

The following 2026 swarm pass independently re-confirms each of these:

- **Allocation-free `CopyFileExW` callback writing an atomic** + Tokio
  polling task. Per-event cost: 1-3 ns vs ~200 ns for `mpsc::send`. At
  ~110 k callbacks/sec on Gen5 NVMe, the difference is ~22 ms wasted per
  10 GB copy avoided.
- **256 MiB `NO_BUFFERING_THRESHOLD` default** matches Microsoft's xcopy
  /J empirical guidance and our own Phase 13b regression test.
- **`reflink-copy` ladder + cross-volume short-circuit** via `volume_id`
  — the right shape on every platform we surveyed (Linux
  `copy_file_range` + FICLONE; macOS `clonefile` + `copyfile(3)`;
  Windows `FSCTL_DUPLICATE_EXTENTS_TO_FILE`).
- **4-stage dispatcher** (try_reflink → OS-native → AlwaysFast →
  async byte-pump) is correct.
- **Default `FREALLY_PARALLEL_CHUNKS=off`** for consumer single-NVMe.
  Phase 13c regression measurements (-25% C→C, -76% C→E) are the
  predictable outcome — Windows NT cache manager already pipelines at
  QD≈8 via `CcReadAhead`/`CcLazyWrite`.
- **USB → force N=1 / serial** path. Confirmed by FastCopy's same-disk
  serial mode + our -76% measurement.
- **Don't Unicode-normalize paths** — NTFS treats names as opaque
  WCHARs. Normalization breaks roundtripping.
- **`SetFileValidData` behind a feature flag, default OFF** (Phase 39
  design). The function leaks raw cluster contents and Microsoft now
  documents it as a security footgun.
- **Sharing-violation retry/backoff** mirrors Robocopy `/R:n /W:s` —
  `engine.rs:1739-1821` already implements 3-retry exponential backoff
  on `ERROR_SHARING_VIOLATION`.

## Confirmed dead-ends — do not pursue

Each of these was explicitly evaluated and ruled out by at least one
research agent, often two:

| Dead-end | Why |
|---|---|
| Memory-mapped I/O for sequential copy | Page-fault overhead; can't combine with `NO_BUFFERING`; modern `CopyFile2` uses overlapped IOCP, not MMF |
| `tokio::fs::copy` for the copy path | It's just `spawn_blocking` internally — strictly worse than calling `std::fs::copy` once |
| `compio` wrapping `CopyFileExW` | `compio` is a runtime, not a copy primitive — adds nothing on the syscall path |
| `CopyFileTransacted*` | TxF deprecated since Win10 |
| `TransmitFile` for LAN | Superseded by SMB compression + `CopyFile2` offload |
| `ReadFileScatter` / `WriteFileGather` | Only wins on many small page-aligned buffers; for sequential whole-file copy with one big preallocated buffer it's a wash |
| DirectStorage / GDeflate / GPU memcpy | Read-only, NVMe→GPU game-asset path. Not a copy primitive |
| WOF-compressed-file preservation across copy | No public API copies `WofCompressedData` ADS atomically |
| Preserving NTFS dedup across copy | Microsoft KB explicitly warns Robocopy can corrupt the Chunk Store |
| `MEM_LARGE_PAGES` for copy buffers | No measurable benefit; requires `SeLockMemoryPrivilege` |
| Disabling SysMain to "speed up copies" | Modern memory manager handles cache pressure; disabling hurts app launch |
| `FILE_FLAG_RANDOM_ACCESS` for any copy | Disables prefetch with no upside |
| `SetSystemFileCacheSize` to clear cache between copies | Microsoft KB explicitly warns against |
| `IORING_OP_COPY_FILE` / IORING-based copy | Op doesn't exist; IORING is read-optimized; ~2-3% over IOCP for read-heavy workloads only |
| Smart App Control concerns | Doesn't affect file-copy syscalls |
| Cross-volume reflink | Physically impossible (extents live in one allocation pool) |
| Chunking single file across parallel readers on same physical device | Contends on per-device queue; Phase 13c -25% / -76% measured regressions confirm |
| Always-on verify-after-copy | Doubles destination IO; unacceptable as default |
| SHA-1 / MD5 / SHA-512 as default verify | Cripple Gen5 NVMe throughput at 2-3 GB/s |
| Windows 11 24H2 same-volume ReFS explicit clone code | OS already does it inside `CopyFileExW` natively (KB5034848+) |

---

## Gap list — 21 items audited, 9 MISSING / 6 PARTIAL / 6 DONE

Sorted by **research-impact × audit-status**. The expected wins on our
current bench matrix are mostly small (we already beat competitors on
disk-bound scenarios); the value here is **correctness, fidelity, and
real-world topology coverage** — not synthetic-bench numbers.

### MISSING (9)

| # | Gap | Source | Notes |
|---|---|---|---|
| 3 | **Paranoid verify mode** — re-open dest with `FILE_FLAG_NO_BUFFERING` after `FlushFileBuffers` and re-hash | Hash agent | Only mode that catches write-cache lying / silent dst corruption / FS bugs |
| 4 | **Pre-copy attribute probe** (`GetFileAttributesExW`) — fork on `RECALL_ON_DATA_ACCESS`, `REPARSE_POINT`, `SPARSE_FILE`, `COMPRESSED`, `ENCRYPTED` | Hardware/edge agent | Gates OneDrive cloud, sparse, encrypted handling. Currently pathways exist but aren't auto-engaged from attribute detection |
| 6 | **Hardlink set detection** during scan + `CreateHardLinkW` on dest (group by `(VolumeSerialNumber, FileIndex)`) | Hardware/edge + competitor agents | Multi-link sets currently become independent files. Robocopy `/COPYALL` preserves, FastCopy `/linkdest` preserves |
| 9 | **`COPY_FILE_REQUEST_COMPRESSED_TRAFFIC` flag** for SMB UNC dests | Win32 + NTFS agents | Win10 1903+; free win on slow links; incompatible with SMB Direct/RDMA (skip for those) |
| 10 | **`FILE_SKIP_COMPLETION_PORT_ON_SUCCESS`** on Phase-41 IOCP-bound handles in `windows_overlapped.rs` | Win32 + Async agents | Skips a syscall when I/O completes inline. Measurable on cached reads |
| 12 | **OpenZFS 2.2.0-2.2.6 detection** → emit warning / NoReflink hint | Reflink agent | `zfs_bclone_enabled=1` on these versions has data-corruption bug (#15526). Recommended ON only for 2.3+ |
| 13 | **`STORAGE_ACCESS_ALIGNMENT_DESCRIPTOR.BytesPerPhysicalSector`** per-volume probe | Cache + Buffer agents | `IOCTL_STORAGE_QUERY_PROPERTY`. Current code doesn't hardcode 4096 (overlapped uses 1 MiB which is naturally aligned), but doesn't probe either — fragile on 8 KiB-sector enterprise SSDs |
| 15 | **`compio` for Phase-41 manual overlapped path** | Async agent | Replace hand-rolled IOCP completion logic with maintained runtime. No perf change vs `CopyFileExW`; pure code-simplification win |
| 19 | **Defender exclusion guidance** in `docs/PERFORMANCE_TUNING.md` | Hardware/edge agent | Defender double-scans copies (read + write) — often dominant slowdown. Document the path-exclusion workflow as opt-in |

### PARTIAL (6)

| # | Gap | Status | Notes |
|---|---|---|---|
| 1 | **Migrate `CopyFileExW` → `CopyFile2`** | Engine still on `CopyFileExW` with one flag (`COPY_FILE_NO_BUFFERING`) — `windows
⟦RECOVERY: 16384 bytes of this file could not be recovered here⟧
:Done(0)),
            Ok(HookOutcome::Continue) => attempt_copy_with_policy(...).await,
            Err(e) => /* on_error_task routing */,
        }
    } else {
        attempt_copy_with_policy(...).await
    }
}
```

The runner (apps/freally-ui or `freally-cloud-runner`) constructs
an `Arc<HardlinkSetHook>` (a thin newtype around
`platform::HardlinkSet` implementing `TreeFileHook`) per tree-copy
job and threads it through `TreeOptions::file_hook`. This keeps
`core` free of the `platform` dep edge and lets future hooks (e.g.
"throttle on cloud-target backpressure", "consult dedup
catalogue") plug in without further engine changes.

#### Acceptance for Phase 43 landing

1. `freally-core` defines `TreeFileHook` + `HookOutcome` and adds
   `file_hook: Option<Arc<dyn TreeFileHook>>` to `TreeOptions`.
2. `tree.rs::copy_tree_inner` calls `hook.before_file` /
   `hook.after_copy` at the dispatch site.
3. `freally-platform` adds an `impl TreeFileHook for HardlinkSet`
   newtype (or directly on `HardlinkSet`).
4. Tauri runner wires `TreeOptions::file_hook = Some(hook)` when
   the user opts into hardlink preservation.
5. New regression test in `crates/freally-core/tests/` exercises
   the hook (using a stub impl) so the trait + dispatch site stay
   covered without pulling in `platform`.
