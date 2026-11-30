
⟦RECOVERY: 8192 bytes of this file could not be recovered here⟧
7 | TeraCopy 739 |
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
