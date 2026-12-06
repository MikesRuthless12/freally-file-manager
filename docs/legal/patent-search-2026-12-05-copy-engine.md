# Freally File Manager: patent freedom-to-operate search, part A (techniques 1-13)

Searched 2026-12-05. A search, not legal advice; the searcher is not a lawyer. Status lines are Google Patents' own (it calls them "an assumption, not a legal conclusion"). "Nothing found" means only that this search found nothing, never that the technique was never patented. Repo read-only: nothing changed.

Method: WebSearch to find candidates, then each candidate's Google Patents page read for its status line and independent claims (where the page served them). Our implementation read from the code first, for each technique.

Verdict key: **clear** (no independent claim reads; the missing element named), **expired** (free), **possible read** (claim, matching elements, design-around).

---

## POSSIBLE READS (first)

### P-1. Technique 6, crash/reboot resume journal: Apple US 2022/0365906 A1, "Resumable copy operation"

- Application 17/518,487, Apple Inc. (inventors Cisler, Vandereyken), priority 2021-05-17, filed 2021-11-03. **Pending; Google's legal events show a Notice of Allowance mailed 2026-07-17**, not yet shown as issued. Term if granted: about 2041-11-03 (estimate). This is the feature behind Finder's "Resume Copy" (macOS 12+).
- **Published** independent claims (the allowed claims may have been amended; they were not visible to this search):
  - Claim 1: start a copy of a set of files from a source location on a first storage device to a destination location on a second storage device; **store metadata on the second storage device, linked to the destination location**, recording the source location and that the copy started; update it with which files were copied successfully; after an interruption, resume based on that metadata (source location + files already copied).
  - Claim 11: start the copy; an interruption stops it; receive an input asking to resume; resume based on metadata **stored on the second storage device linked to the destination location**.
  - Claim 15: data blocks copied in chronological order of access timestamps, metadata records the latest block's access timestamp (we don't do this: claim 15 clear).
- Ours (`crates/freally-journal`): one redb file at `ProjectDirs(...).data_dir()/freally-journal.redb` (the user's app-data folder, on the system drive). `JobRecord` holds `src_root`, `dst_root`, status `Running`, totals; per-file checkpoints (offset, running BLAKE3) updated every 50 ms, finished files tagged `Finished`. At start the app lists unfinished jobs (`ResumePromptModal`); the person chooses Resume; the engine re-hashes the destination's prefix (and the source's) and continues mid-file only if they match the journalled hash.
- Reading: every element of published claims 1 and 11 is present **except** "stored on the second storage device, linked to the destination location". Our journal is the app's own store, not tied to the destination folder. Whenever the destination is on another device than the app-data folder, that element is missing. **When the destination is on the same device as the app-data folder (e.g. a copy from a USB stick to C:), the journal literally sits on the destination's device and names the destination**: under a broad reading of "linked to", the published claims could read there. Possible read, limited to that case, on published (not yet allowed) claims.
- Design-around (either):
  1. **Keep resume metadata off the destination's device:** when the destination's volume is the journal's volume, the job writes no journal; after a crash it is offered as "copy again", which skips files already identical (size + hash) and restarts partial files. Every journalled job then has its metadata on a device other than the destination's, so the "second storage device" element is absent.
  2. **Content-based resume instead of metadata-based** for every job (rsync `--partial`/`--append-verify`, robocopy `/Z` style): decide what is done by comparing destination with source, not from stored progress. Heavier change; loses the mid-file checkpoint.
- Action: when the patent issues, read its **allowed** claims (USPTO Patent Center, application 17/518,487: the notice of allowance and any examiner's amendment are in the file wrapper) and re-judge; the allowance may have added a limitation we lack (e.g. dependent claims 2-8: pending/complete display of the destination, a volume identifier check, access-time order).

No other possible read was found.

---

## 1. Async tree copy: streaming walker, bounded channel, parallel copy workers

**Ours** (`crates/freally-core/src/tree.rs`): a `spawn_blocking` walker (walkdir, sorted by file name) sends `Plan` chunks (first chunks small, doubling to `CHUNK_SIZE`) through `mpsc::channel(2)`; a forwarder counts totals; the dispatcher creates each chunk's directories inline and spawns file copies into a `JoinSet` limited by a `Semaphore` (concurrency setting). Directory times are set last, deepest first, in one pass after all files finish. No per-directory child counts, no barriers, no coordinator, no work splitting, no size sorting.

| Patent | Owner | Status | Independent claims (brief) | Reading |
|---|---|---|---|---|
| US 8,832,697 B2 "Parallel filesystem traversal for transparent mirroring" | Cisco | Active, exp. 2031-09-13 | Cl. 1/14: job queue of child-object sets; **count of children per parent** incremented; **barrier inserted in the job queue** blocking earlier objects until later ones finish; executors replicate/migrate; pre-processing vs post-processing per object depending on whether its children are done | **clear**: no per-parent child count, no queue barrier, no per-object pre/post processing (our directory-time pass is one global pass at the end) |
| US 10,311,152 B2 "System for queue based object cloning" | Hitachi Vantara | Active, exp. 2035-01-23 | Cl. 1/15: clone unmodified objects since the last **system checkpoint**; move modified objects (in NVRAM) to a second queue; create a new async checkpoint; move them back; clone again | **clear**: no file-system checkpoints, no NVRAM second queue |
| US 9,058,334 B2 "Parallel file system processing" | EMC/Isilon | Active, exp. 2031-10-21 | Cl. 1/7/14/23: workers **elect a coordinator**; work item tracked by a pointer in a directory key space; split test by look-ahead around the key-space midpoint | **clear**: no coordinator election, no key-space splitting |
| US 9,384,200 B1 "Parallelizing backup and restore for NAS" | EMC | Active, exp. 2033-01-14 | Cl. 1/11/18: split work items by **hash ranges** depending on idle worker and idle storage device; multiple backup streams with stream-id references | **clear**: no hash-range splits, no backup streams |
| US 11,010,400 B1 "Computer file copy systems and methods" | Citigroup | Active, exp. 2038-03-11 | Cl. 1: **sort files ascending by size**; select the smallest whose total fits the copy computer's memory; divide memory into per-thread buffers; split files larger than memory into max-unfragmented-packet parts; parallel copy and write | **clear**: we never sort by size (walk order by name), no memory-capacity batching, no packet-size splitting |
| US 6,256,704 B1 (per-disk task threads) | IBM | **Expired** (fee), anticipated 2018-07-03 | per-physical-disk task lists, one thread per disk | **expired** |

Verdict: **clear** (nothing in force reads).

## 2. Pause/resume; a copy queue per physical drive; priority boost

**Ours**: `CopyControl` (atomic RUNNING/PAUSED/CANCELLED, checked between buffers; `crates/freally-core/src/control.rs`); `QueueRegistry::route` buckets jobs by the destination's volume id (`VolumeProbe`), with user affinity groups overriding (`queue.rs`); `JobGate` (`job_gate.rs`): FIFO "Jobs at once" limit (default 1); `boost_job` pauses every other running job in the queue and `clear_boost` resumes the ones it paused.

| Patent | Owner | Status | Claims (brief) | Reading |
|---|---|---|---|---|
| US 6,564,229 B1 "Pausing and resuming move/copy operations" | IBM (later Uniloc 2017) | **Expired - Lifetime**, 2021-05-09 | read/write a portion; pause on user request, system free meanwhile; resume, copy the rest | **expired** |
| US 6,874,130 B1 "Copy/move GUI" | IBM | **Expired - Fee Related** (anticipated 2020-02-17) | copy instruction with order; display file attributes in copy order; copy in that order; per-file progress | **expired** |
| US 6,256,704 B1 "Task management ... partitions on physical disk drives" | IBM | **Expired - Fee Related** (anticipated 2018-07-03) | map partitions to physical disks; per-disk task lists; one thread per disk; finish a partition before the next | **expired** (closest to the per-drive queue) |
| US 6,772,177 B2 "Parallelizing file archival" | IBM | **Expired - Fee Related** (anticipated 2022-10-08) | copy queue, hash bins per copy agent | **expired** |
| US 8,639,772 B2 "Centralized application resource manager" | Iboard | **Expired - Fee Related** | prioritized download requests from independent apps | **expired** |
| US 6,639,687 B1 "Progress indicator for multiple actions" | IBM | **Expired - Lifetime** 2018-09-08 | one indicator for several concurrent actions | **expired** |

Nothing found in force for "pause other jobs while one is boosted" (Resilio, BITS are product prior art). Verdict: **expired / clear**.

## 3. One large file in concurrent chunks; overlapped pipeline tuned per bus type; unbuffered threshold; IoRing

**Ours**: `native/parallel.rs`: opt-in (`FREALLY_PARALLEL_CHUNKS`), files >= 1 GiB, destination pre-sized with `set_len`, N blocking tasks each with its own handles copying their slice in place. `windows_overlapped.rs`: IOCP pipeline, N slots x buffer, read completion -> write at the same offset -> next read; `FILE_FLAG_NO_BUFFERING` on by default in this path. `topology.rs`: `IOCTL_STORAGE_QUERY_PROPERTY` gives BusType + media class; a **static table** picks buffer size and queue depth (NVMe 8, SATA SSD 4, HDD 1, USB 4, ...); `auto_overlapped_threshold` engages the pipeline at 1 GiB (network/RAID/VHDX any pairing; other buses cross-volume only). No runtime measurement of service time, no adaptive depth. `windows_ioring.rs`: opt-in, Windows' own IoRing API.

| Patent | Owner | Status | Claims (brief) | Reading |
|---|---|---|---|---|
| US 9,305,014 B2 "Parallelizing data copy in a distributed file system" | VMware | Active, exp. 2031-08-04 | coordinating **server + other servers** in a shared clustered FS; regions copied to **temporary files**; temp files **merged** into the destination | **clear**: one machine, no temp files, no merge (each task writes its region of the one pre-sized destination) |
| US 9,325,583 B2 "Optimizing network I/O performance" | HPE | Active, exp. 2032-08-04 | **measure service time**, compare with expected time by device type and size, **decrease max queue depth** when slow | **clear**: our depth is a fixed lookup by bus type; nothing is measured or adapted |
| US 11,226,915 B2 "Data transfer system" | Hitachi | Active, exp. 2040-09-10 | DMA controller, transfer unit sizes (partial head/tail, N x cache line) to minimise read-modify-write | **clear**: hardware DMA, not ours |
| US 11,010,400 B1 (Citigroup, above) | | Active | memory-batched, size-sorted parallel copy | **clear** (see 1) |
| US 9,779,026 "Cache bypass utilizing a binary tree" | Seagate | not checked in depth | block-command cache bypass by size in a drive's binary tree | **clear** on its face: storage-device internals, not a file copy's open flag |

Size-threshold switching to unbuffered I/O: nothing found claiming it for a file copy (Microsoft documents XCOPY /J and unbuffered copy as practice). IoRing: we call the OS's documented API; the ring itself is Windows' code. Verdict: **clear**.

## 4. Reflink/clone with same-volume guard; sparse hole preservation; zero-fill skip

**Ours**: `dispatcher.rs` compares source and destination volume ids and tries the `reflink-copy` crate (FICLONE / clonefile / FSCTL_DUPLICATE_EXTENTS_TO_FILE) only when they may be the same volume, else the normal copy; `dedup.rs` ladder (reflink -> optional hardlink -> chunk share -> byte copy); `hardlink_set.rs` keeps hard-link sets; `freally-core/src/sparse.rs` + `freally-platform/src/sparse.rs`: SEEK_DATA/SEEK_HOLE or FSCTL_QUERY_ALLOCATED_RANGES, FSCTL_SET_SPARSE, copy allocated ranges only; zero-fill skip = `SetFileValidData` on the pre-sized destination when the process holds SE_MANAGE_VOLUME_NAME. No detection of clone relationships among source files.

| Patent | Owner | Status | Claims (brief) | Reading |
|---|---|---|---|---|
| US 9,916,112 B1 "Efficient file copy that avoids data duplication" | EMC | Active, exp. 2034-02-20 | storage processor builds a **second set of block pointers pointing at the source's pointer blocks**, stores them in the destination inode | **clear**: we do no inode/pointer work; the OS file system clones on our request |
| US 11,550,665 B2 "Preserving clone relationships between files" | Apple | Active, exp. ~2039-05-19 | request to copy two files **already in a clone relationship**; destination supports cloning; copy one, clone it to recreate the relationship | **clear**: we never detect or recreate clone relationships among source files |
| US 11,989,095 B2 (same family) | Apple | Active, exp. 2037-09-29 | backup of clone-related files, update destination metadata to reflect the relationship | **clear** (same missing element) |
| US 11,188,422 B2 (same family) | Apple | Active (maintenance paid 2025) | sort extent nodes by physical block offset to find overlaps = clone relationships | **clear**: no extent-overlap analysis |
| US 8,984,097 B1 "Efficient file replication preserving extent structure" | Symantec/Veritas | **Expired - Fee Related** | replicate per extent type (holes) | **expired** |
| US 8,290,911 B1 "Deduplication-aware copying" | (not opened) | not checked | remap metadata in a dedup store | **clear** on its face: needs a shared dedup storage area |

Zero-fill skip (SetFileValidData): nothing found. Caution: a future "preserve clones across devices" feature would walk into the Apple family. Verdict: **clear**.

## 5. Copying files in use from a VSS / ZFS / Btrfs / APFS snapshot

**Ours** (`crates/freally-snapshot`): on a sharing violation / busy error, create a snapshot of the source volume (VSS through an elevated helper over JSON-RPC; `zfs snapshot`; `btrfs subvolume snapshot -r`; `tmutil localsnapshot` + `mount_apfs`), translate the path into the snapshot, retry the read, release the snapshot on drop. The snapshot itself is made by the OS.

| Patent | Owner | Status | Claims (brief) | Reading |
|---|---|---|---|---|
| US 7,836,267 B1 "Open computer files snapshot" | Barracuda | Active, exp. 2028-12-16 | bypass the lock; **intercept and delay the owning application's writes**; log write ranges; copy; release delayed writes | **clear**: we intercept no writes; the OS snapshot does copy-on-write |
| US 7,783,850 B2 (pub. US 2008/0072003) "Master volume access during volume copy" | Dot Hill/Seagate | **Expired - Fee Related** | storage controller volume copy from a snapshot | **expired** |
| US 5,675,725 "Backup system operable with open files" | (not opened; 1990s filing) | expired by age (filed 1993-era) | | **expired** (by filing date; not opened) |
| US 6,484,186 "Backing up consistent versions of open files" | (not opened; 1990s-2000 filing) | expired by age | | **expired** (by filing date; not opened) |

Nothing found claiming "on a locked-file error, snapshot the volume and retry from the translated path". TeraCopy and FreeFileSync do it as product prior art. Verdict: **clear**.

## 6. Crash/reboot resume journal

See **P-1** above (Apple US 2022/0365906: possible read, pending with notice of allowance). Also:

| Patent | Owner | Status | Claims (brief) | Reading |
|---|---|---|---|---|
| US 9,697,215 B2 "Resumable replication" | Oracle | Active, exp. 2035-07-04 | **ZFS send stream** with table of contents; target's receive checkpoint with a bookmark byte offset; skip snapshots already on the target; chain of custody | **clear**: no send stream / TOC / snapshot skipping / chain of custody |

Verdict: **possible read (P-1)**.

## 7. Verify after copy; progress as two halves; one time-left estimate

**Ours**: the engine hashes the source while copying and re-reads the destination in a post-pass with a second hasher, compares (`freally-core/src/verify.rs`). `verify_progress.rs`: work = bytes copied + bytes verified out of 2 x total; `eta_seconds` = (2·total − done) / (done / elapsed) — a plain whole-job average rate; `runner.rs::eta_seconds` = remaining / rate. No state-dependent speed parameter, no weight function, no outlier filter, no update timer tied to the time left (progress events every 50 ms fixed). The page shows the figure as given (`format.ts`).

| Patent | Owner | Status | Claims (brief) | Reading |
|---|---|---|---|---|
| US 8,977,532 B2 "Estimating time remaining for an operation" | Microsoft | Active, exp. 2033-03-12 | Cl. 1: estimate from completed work units + **operation state** + **a weight function applied to the completed count**; Cl. 9/15: speed over an interval × **state-dependent speed parameter with a weight function** | **clear**: no state input, no weighting |
| US 10,048,985 B2 (same family) | Microsoft | Active, exp. 2034-09-01 | Cl. 1: completed count + **weight function**; Cl. 8: **discard speed samples off the average by a percentage**, average the rest; Cl. 15: **update timer whose length depends on the time remaining** | **clear**: none of these present. **Caution:** do not add weighted/EWMA ETA smoothing, outlier-filtered speed, or an ETA refresh rate that depends on the time left without re-checking this family |
| US 11,829,238 B2 "Data integrity verification" | Texas Instruments | Active, exp. 2041-11-15 | a **DMA component** copies to its buffer twice and compares checksums | **clear**: hardware DMA; we re-read the destination, not the source twice |
| US 8,375,064 B2 "Read back verification of stored data" | IBM | **Expired - Fee Related** | block CRCs summed to a file CRC | **expired** |
| US 6,927,770 B2 "Continuous feedback on task progress" | Apple | **Expired - Lifetime** 2022-06-10 | progress element + continuously varying pattern, two threads | **expired** |

Verdict: **clear** (with the ETA caution).

## 8. Explorer's copy handler (IFileOperation vtable wrap); paste catch in Finder/Linux

**Ours**: `freally-shellext/src/interceptor.rs`: a DLL in Explorer wraps the shared IFileOperation method table (CopyItems/MoveItems/PerformOperations); for a plain file copy/move between folders with Freally set as handler it hands the job to Freally, otherwise lets Windows perform it. `freally-paste-catch`: macOS event tap on Cmd+V/Opt+Cmd+V while Finder is front with files on the pasteboard; X11 key grab on Ctrl+V in known file managers (replays the key otherwise).

| Patent | Owner | Status | Claims (brief) | Reading |
|---|---|---|---|---|
| US 5,838,322 "Shell extensions for an operating system" (copy hook handlers) | Microsoft | **Expired - Lifetime** 2014-12-13 | shell calls a copy-hook handler that approves/vetoes | **expired** (whole 1994 family: US 5,831,606, 6,008,806, continuation 7,089,502: expired by the 1994 priority) |
| US 2025/0148106 A1 "Secure copy-paste" | OpenFin/Here | Pending | generate **alternative data** for the clipboard; paste only into apps on an approved list | **clear**: we put nothing on the clipboard and gate no app |
| US 12,348,580 B1 "Re-directed folder access on remote volumes" | Parallels | Active | metadata buffer for redirected remote drives | **clear** (unrelated) |

Nothing found claiming "intercept the shell's file-operation object and hand the copy to another program" or "catch the paste key in a file manager and perform the copy elsewhere"; product prior art: TeraCopy, Ultracopier, FastCopy shell extensions, MIT "proxy-copy-handler". Verdict: **clear**.

## 9. Long paths: shorten the name to start + `~` + six hex of a hash + extension

**Ours** (`freally-core/src/translate.rs::shorten_for_windows`): keep as much of the stem as fits, append `~` + first 6 hex of BLAKE3(whole name), keep the extension.

| Patent | Owner | Status | Claims (brief) | Reading |
|---|---|---|---|---|
| US 6,249,782 B1 "Reducing file name length ..." | Apple | **Expired - Lifetime** 2018-12-17 | Cl. 12: split primary/extension, encode a unique identifier short, truncate primary, concatenate primary + short id + extension (essentially our technique) | **expired** |
| US 5,758,352 "Common name space for long and short filenames" | Microsoft | **Expired - Lifetime** 2013-04-01 | short + long directory entries | **expired** (confirmed) |
| US 6,286,013 B1 (same VFAT family) | Microsoft | **Expired - Lifetime** 2013-04-01 | | **expired** (confirmed) |
| US 2013/0290383 A1 "Mapping long names in a filesystem" | HP/HPE | **Abandoned** 2017 (issue fee unpaid) | hash a long name, store under the hashed name | **not in force** |
| US 8,447,733 "Techniques for versioning file systems" | (not opened) | not checked | truncate + `_<id>_` suffix inside a versioning FS | not opened; its claims are about versioning file systems |

Verdict: **expired / clear**.

## 10. Bandwidth shaping: GCRA token bucket, time-of-day schedule, auto-throttle

**Ours** (`crates/freally-shape`): `governor` GCRA limiter, rate swapped live; rclone-style time-of-day schedule polled each minute; auto-throttle rules keyed on metered/unmetered network and battery/AC (OS probes partly stubbed). No latency or packet-transit measurement.

| Patent | Owner | Status | Claims (brief) | Reading |
|---|---|---|---|---|
| US 8,837,498 B2 "Managing bandwidth based on a time of day" | CenturyLink | Active, exp. 2028-07-07 | time-of-day profile selected by a customer, adjust bandwidth, **charge the customer per profile** | **clear**: no charging |
| US 8,966,110 B2 "Dynamic bandwidth throttling" | IBM | Active, exp. 2032-12-21 | **packet transit times**, baseline, lateness penalty, per-packet delay | **clear**: no transit-time measurement |
| US 9,860,317 B1 "Throughput throttling for distributed file storage" | Amazon | **Expired - Fee Related** | token buckets per customer/directory | **expired** |

GCRA itself is the ATM Forum's 1990s algorithm (no live patent found). Verdict: **clear**.

## 11. Power-aware copying (battery, metered, presentation/fullscreen, thermal)

**Ours** (`crates/freally-power`): probes emit `PowerEvent`s; a pure policy maps each dimension to Pause / Cap / Continue, strictest wins; the runner pauses/caps the app's own jobs. No data quota.

| Patent | Owner | Status | Claims (brief) | Reading |
|---|---|---|---|---|
| US 10,542,496 B2 "Background transfer service for applications on mobile devices" | Microsoft | Active, exp. 2031-06-20 | **platform-level service on a mobile device** managing transfers for many apps; policies incl. a **maximum data transfer limit**; pause when the limit is met; notifications on pause/resume (dep. cl. 6/17 add battery, charging, Wi-Fi) | **clear**: we are one app pausing its own copies on power/network state; no transfer quota, not a platform service for other apps |
| US 9,042,289 B2 "Power-aware data synchronization" | Google | not opened | terminate a communication whose predicted power cost exceeds a threshold | **clear** on its face: no power-cost prediction |

Nothing found for presentation/fullscreen- or thermal-triggered pausing of a copy. Verdict: **clear**.

## 12. "Why is this slow" diagnostics

**Ours** (`crates/freally-diag`): `classify` picks the dominant wait (read/write/net/cpu) with a majority rule, thermal and AV overrides; `annotate_dips` flags windows below a fraction of the best throughput so far; `classify_snapshot` uses CPU % and per-volume busy % sampled at 1 Hz (`diag_sampler.rs`).

| Patent | Owner | Status | Claims (brief) | Reading |
|---|---|---|---|---|
| US 7,221,649 B2 "Identifying delay causes in traffic traversing a network" | Lucent (RPX/Nokia) | **Expired - Lifetime** 2025-05-28 | split a transfer into segments/intervals from packets; assign time to delay causes by rules | **expired** |
| US 9,699,056 B2 (and family US 7,974,215, US 8,644,185) "Network diagnosis" | KIP CR P1 | **Expired - Fee Related** (9,699,056) | media library, infusion node, monitoring appliance | **expired** / **clear** (tape library hardware) |

Verdict: **clear**.

## 13. THE COPY CHAIN (uncommitted)

**Ours** (`apps/freally-ui/src-tauri/src/copy_chain.rs`, `ChainPanel.svelte`): each copy taken from Explorer gets a small panel window; panels hang edge to edge, one width, from the screen's top right; the page's own drag moves the whole chain; a clean finish leaves after "Done", errors stay until closed, a cancel leaves; the chain closes up; Expand shows the job in the main window, "Back to the chain" returns it.

| Patent | Owner | Status | Claims (brief) | Reading |
|---|---|---|---|---|
| US 9,400,659 B2 "GUI window attachment" | Verizon | **Expired - Fee Related** | attached windows move together | **expired** |
| US 10,180,862 B1 "Integrating multiple applications on a shared platform" (window groups that snap and move together) | ChartIQ/Finsemble | **Expired - Fee Related** | | **expired** |
| US 10,917,455 B2 "File transfer display control" (floating progress window, per-task pause/cancel) | Beijing Dajia | **Expired - Fee Related** | | **expired** |
| US 7,853,891 B2 / US 8,533,624 B2 (Apple, timed/translucent windows) | Apple | **Expired** (Lifetime 2023 / Fee 2024) | | **expired** |
| US 6,639,687 B1 / US 6,874,130 B1 | IBM | **Expired** | multi-action progress; copy order display | **expired** |
| US 5,808,610 (docking panels move as one unit) | Macromedia | 1996 filing: expired by age (not opened) | | **expired** |

Nothing found in force claiming stacked per-copy progress windows that move as one and close up as each ends. Windows 8's single copy dialog (2012) and GNOME's stacked banners are product prior art. Design patents (ornamental "display screen with GUI") protect only a specific look; the panels have their own look, not Windows' or TeraCopy's. Verdict: **clear**.

---

## Summary

| # | Technique | Verdict | Patents behind it |
|---|---|---|---|
| 6 | Resume journal | **possible read** (pending, allowed 2026-07-17) | US 2022/0365906 (Apple); clear: US 9,697,215 |
| 1 | Streaming tree copy | clear | US 8,832,697; 10,311,152; 9,058,334; 9,384,200; 11,010,400; expired 6,256,704 |
| 2 | Pause, per-drive queue, boost | expired/clear | expired 6,564,229; 6,874,130; 6,256,704; 6,772,177; 8,639,772 |
| 3 | Chunked file, bus tuning, unbuffered, IoRing | clear | 9,305,014; 9,325,583; 11,226,915; 11,010,400 |
| 4 | Reflink, sparse, zero-fill skip | clear | 9,916,112; 11,550,665; 11,989,095; 11,188,422; expired 8,984,097 |
| 5 | Snapshot of files in use | clear | 7,836,267; expired 7,783,850 |
| 7 | Verify, two halves, one ETA | clear (ETA caution) | 8,977,532; 10,048,985; 11,829,238; expired 8,375,064; 6,927,770 |
| 8 | Explorer copy handler, paste catch | clear | expired 5,838,322 family; 2025/0148106 |
| 9 | Long-name shortening | expired | expired 6,249,782; 5,758,352; 6,286,013; abandoned 2013/0290383 |
| 10 | GCRA + schedule + auto-throttle | clear | 8,837,498; 8,966,110; expired 9,860,317 |
| 11 | Power-aware | clear | 10,542,496 |
| 12 | Slow diagnostics | clear | expired 7,221,649; 9,699,056 |
| 13 | Copy chain | clear | expired 9,400,659; 10,180,862; 10,917,455; 7,853,891; 8,533,624 |

Limits of this search: Google Patents' search page could not be used (script-rendered), so candidates came from web search; some pages served no claims and were judged on status or filing date only (marked "not opened"); non-US offices were not searched separately. Allowed-but-unissued claims (P-1) were not visible.
