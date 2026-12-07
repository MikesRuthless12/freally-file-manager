# Freally File Manager: patent freedom-to-operate search, 17.5ak ULTRA-OPTIMIZE

Searched 2026-12-06. A search, not legal advice; the searcher is not a lawyer. Status lines are Google Patents' own (it calls them "an assumption, not a legal conclusion"). "Nothing found" means only that this search found nothing, never that the technique was never patented. Repo read-only apart from this file.

Method: as on 2026-12-05. WebSearch found the candidates; each candidate's Google Patents page was then read for its status line and its independent claims, where the page served them. Our side was read from the code where it exists (`engine.rs`, `tree.rs`, `collision.rs`, `options.rs`, `native/windows.rs`, `apps/freally-ui/src/lib/stores.ts`). Only what is NEW in 17.5ak was searched. What `patent-search-2026-12-05-copy-engine.md` already cleared is marked **cleared 2026-12-05** and not searched again.

Verdict key: **clear** (no independent claim reads; the missing element named), **expired** (free), **possible read** (claim, matching elements, workarounds).

---

## POSSIBLE READS (first)

### P-1. Technique 2, the slower redraw switched on during fast copies: the Skype/Microsoft "reducing processing resources incurred by a user interface" family

**This applies only if the slower rate is switched on by how fast events arrive or how fast the copy runs.** One fixed rate at all times does not read (see below).

| Patent | Owner | Status | Independent claims (brief) |
|---|---|---|---|
| US 8,345,600 B2 | Skype, now Microsoft Technology Licensing | Active, anticipated 2031-03-23 | event indications received at different times; refresh the UI to reflect them; **postpone** the refresh during set time periods; **the length of a later period set to an increased value relative to an earlier one** when events arrive within a time limit (claims read from the summary; the page did not serve the claim text) |
| US 9,514,627 B2 (continuation) | Microsoft Technology Licensing | Active, anticipated 2030-04-24 | Cl. 1/8/16: receive an event; check whether a delay period has elapsed; the delay **"configured to dynamically adjust based on a timing of receipt of one or more previous events"**, shorter when the event rate is low and **longer when it is high**; postpone the refresh until it elapses, then refresh to show the event |
| US 10,509,679 B2 (continuation) | Microsoft Technology Licensing | Active, anticipated 2029-12-17 | Cl. 1: a refresh timer whose **length is set from the rate of incoming events**: low rate, shorter timer and more refreshes; high rate, longer timer and fewer refreshes |
| EP 2,449,459 B1 (same family, priority GB 0912507, 2009-07-17) | Skype | Granted 2020-02-26, anticipated 2030-07-06 (validated countries not shown) | same idea as US 8,345,600 |

- **Ours today** (`stores.ts`): the file list is flushed on a **fixed 100 ms timer** (`ACTIVITY_FLUSH_MS = 100`), started by the first event of a batch. The engine's progress events come at a fixed 50 ms (`PROGRESS_MIN_INTERVAL`). Neither changes with the event rate, so the "dynamically adjust" element is absent: **clear today**.
- **17.5ak as written:** "a UI that redraws its file list at a fixed rate (four times a second) during very fast copies, whatever the speed".
  - **If the list always redraws at 4 per second (250 ms), at every speed:** the delay never adjusts, so this is **clear**, for the same reason as today.
  - **If the list redraws at 10 per second and drops to 4 per second when the copy runs fast** (a switch on the event rate, the files per second or the bytes per second): that is a delay lengthened when events come fast. It is the element every claim above recites, so it is a **possible read** on all four patents.
- The same holds for the engine-side batching. A fixed batch (one event per file, per fixed N files, or per fixed time window) is clear. A batch window that grows with the event rate comes near these claims whenever the UI then refreshes once per batch.
- **Workarounds** (free first):
  1. **One fixed rate, always (recommended):** the list redraws 4 times a second whatever the copy is doing, never chosen from the event rate or the speed. Product change: on a slow copy a row can appear up to 250 ms after its event (today up to 100 ms). Cost: free. Speed: during a very fast copy this draws exactly as often as the switched design (4 times a second either way), so the copy's speed is the same by construction. Nothing else changes.
  2. **Keep today's fixed 100 ms:** no change at all. Cost: free. Speed: 10 redraws a second against 4, so 2.5× the redraw work during fast copies. No copy-speed figure can be given without a benchmark; the 2026-11-22 idle measurement shows that UI work on this machine can slow copies by up to 40 %, so it may matter.
  3. **A rate the person picks** (a Settings value, fixed for the session): clear on the same ground as 1. Cost: free. Speed: as 1 at the 4 per second setting.
  4. **A per-job rate fixed before the copy starts** from facts known in advance (for example, the planned file count above a set number gives 4 per second for that whole job). The claims key on the timing of events received, which this does not use. Still, it is a step closer to their idea than 1, so it is listed but not recommended. Cost: free. Speed: as 1 for the large jobs.
  5. **Wait:** the last US member ends about 2031-03-23 and the EP about 2030-07-06. Cost: free, but the switched design waits five years.
  6. **A licence from Microsoft:** fee unknown, to be negotiated. *For later, if money allows.*

### P-2. Existing code, found while searching item C (not part of 17.5ak): moving a folder into one that already exists. Apple US 8,694,550 B2, "Merging file directories"

- Apple Inc., Active, anticipated **2031-03-09**, priority 2008-06-06. No continuation was shown.
- **Claim 1 (full text read):** "A method for merging a source file directory with a destination file directory on a computer". For each source item:
  - **a file that conflicts** with one in the destination: delete the destination's file, then move the source file "without copying the file";
  - **a subdirectory with no counterpart** at the destination: move the subdirectory whole, without copying;
  - **a subdirectory with a counterpart:** carry out the merge method inside it;
  - **once the source items are gone:** delete the source directory.

  Claims 4 and 7 are the same as a storage medium and as a system. Nothing in claim 1 limits it to installers, sandboxes, a prompt or one volume.
- **Ours** (`tree.rs::move_tree`, `move_one`, `remove_emptied_dirs`): when nothing is at the destination, one rename moves the whole tree (that is not a merge). When a folder is already there, the move goes **file by file**:
  - each file goes through the job's clash choice; on the same volume it is **renamed** (moved without copying), and a rename replaces a clashing file when the choice is to replace;
  - a source subfolder missing at the destination is **created there and its files renamed one by one, never moved whole**;
  - at the end, the source folders the move emptied are removed, deepest first.
- **Reading:** we never perform the "subdirectory with no counterpart, moved whole" branch.
  - If the claim needs the method as a whole, every branch included, it does not read.
  - Each branch, though, starts with "when …". Courts have treated a method step that depends on a condition as not needing to be performed when the condition never arises. Read that way, one run could match: a same-volume move into an existing folder where every source subfolder already exists at the destination and clashing files are replaced (Overwrite, Overwrite-if-newer, or Skip-identical-else-overwrite). In that run every step whose condition arises is one we perform: replacing a clashing file in place stands in for "delete, then move", and we recurse and then remove the emptied source folders.
  - The outcome **turns on how far the claim reaches**, which is a lawyer's question. Product prior art may exist (Windows Explorer merged folders on a move well before 2008), but validity is also a lawyer's question. Under the owner's rules this goes to him with a recommendation, and the clean alternative comes first.
- **17.5ak caution:** an "ultra" optimisation that, inside a merge-move, **renames a whole subfolder missing at the destination in one step** would add the one branch we lack, and every merge-move with replace would then match claim 1 in full. **Do not add it** while this patent is in force.
- **Workarounds** (free first):
  1. **Keep file by file, never a whole-subfolder rename inside a merge (recommended, and what the code does now):** no change. Cost: free. Speed: unchanged. It leaves only the narrow conditional reading above. It goes to the owner because it turns on claim reach.
  2. **Leave the emptied source folders after a merge-move** (the root and every nested one): the "delete the source directory" step is then missing in every run, so neither reading applies. Product change: after moving into an existing folder, the emptied folders stay, and the app says so (Explorer removes them). Cost: free. Speed: the same renames with no folder removals, about 0 % change. A later button that removes them for the person is weaker (the app would still do the deleting) and is not recommended as the clean form.
  3. **Clashing files on a merge-move replaced by copy-then-delete instead of rename:** the conflict branch's "without copying" is then missing, but only in runs that have a clash. Product change: none visible. Cost: free. Speed: only the clashing files are copied. At 2 GB/s (NVMe) that is about 5 s per 10 GB of clashing files against milliseconds for a rename; at about 150 MB/s (hard disk) about 70 s per 10 GB. **Not enough alone** (a run with no clash is untouched), so it would be paired with 2.
  4. **Wait:** about 2031-03-09. Cost: free.
  5. **A licence from Apple:** fee unknown. *For later, if money allows.*
- This existing feature was not in the 2026-12-05 searches. It should get its own entry in the register (`docs/legal-review.md`) once the owner decides.

No other possible read was found.

---

## 1. One blocking call per small file (open, copy, times and attributes together), handing back the after-look

**Ours (planned):** per small file, one `spawn_blocking` call opens, copies and sets times and attributes. It returns the destination's size and times it already holds, so the runner does not stat the file again.

| Patent | Owner | Status | Independent claims (brief) | Reading |
|---|---|---|---|---|
| US 10,089,185 B2 "Multi-threaded smart copy" | Google (originally Actifio) | Active, anticipated 2036-05-07 | Cl. 1/7/13: copy file systems from a first storage to a second with **at least three threads**. A first thread selects files and adds to a work queue those that **differ from the version previously backed up**. **Backup work items are created, each associated with one of a plurality of backup operations that together complete one file's backup** (dep. cl. 3: create file, copy bytes, update metadata, and others). A second and a third thread, each able to do any operation, process items **concurrently** | **clear**: we never split one file's copy into separate queued work items per operation. One task does all of a file, and technique 1 makes that a single call, which keeps the element absent. **Caution:** do not split a file's copy into create / copy-bytes / set-metadata items taken from a shared queue by any free worker, least of all in the "only what changed" choices (`SkipIdenticalElseOverwrite`, `OverwriteIfNewer`) |
| US 12,260,102 B2 (small files merged into one file through a thread service) | not opened | not checked | storage-side merging of small files | **clear** on its face: we write each file as itself |

Nothing found claiming "do a small file's open, copy and metadata in one call" or "return the destination's attributes from the copy so it need not be stat'ed again". Prior art in the open: NFS version 3's post-operation attributes (RFC 1813, 1995), SMB2's CLOSE with the post-query-attributes flag (MS-SMB2), and the OS calls that copy data and metadata in one call (Windows `CopyFile2`, macOS `copyfile(3)`). Verdict: **clear** (Actifio caution).

## 2. Progress events coalesced; the list redrawn at a fixed rate

See **P-1** (the Skype/Microsoft family: clear when the rate is fixed, a possible read when it is switched by the event rate). Also:

| Patent | Owner | Status | Claims (brief) | Reading |
|---|---|---|---|---|
| US 10,048,985 B2 (ETA family, from 2026-12-05) | Microsoft | Active, 2034-09-01 | Cl. 15: an **update timer whose length depends on the time remaining** | **clear**: a fixed 250 ms (or 100 ms) does not depend on the time left. The ETA caution stands |

Verdict: **clear for one fixed rate; possible read (P-1) if the rate is switched by speed or event rate.**

## 3. More than 4 copy workers: sharded counters, per-worker channels, a lock-free queue, a bigger blocking pool; static worker counts

**Ours today:** `DEFAULT_TREE_CONCURRENCY = 4`, clamped 1–64, from a setting; per-queue concurrency from the user's queue settings; a `Semaphore` over a `JoinSet`. Nothing is measured to set it.

**Static worker counts (a setting, or a fixed rule from file count, sizes or device type):**

| Patent | Owner | Status | Independent claims (brief) | Reading |
|---|---|---|---|---|
| US 10,102,211 B2 "Multi-threaded shadow migration" | Oracle | Active, anticipated 2036-09-14 | Cl. 1/13/23: migrating a directory; **comparison value = directory size ÷ a size threshold**; split into **serialized and parallelized portions**; compute the **degree of parallelism**; a first thread count from that and **a performance-gain slope**; a second count by comparing the first with the comparison value; migrate with it | **clear**: no size ÷ threshold value combined with an Amdahl-style serial/parallel split and a gain slope. **Caution:** a "fixed rule from sizes" must not take this shape (size ÷ threshold, capped by available parallelism scaled by a gain curve) |
| US 10,102,210 B2 (same family) | Oracle | Active, anticipated 2036-12-12 | Cl. 1/12/16: a **read request** for an unmigrated file in a **partially migrated directory** triggers a multi-thread migration of that file, split into serialized and parallelized portions | **clear**: no shadow migration and no read-triggered copy |
| US 12,153,544 B2 "Temporal difference learning … optimal number of threads to use for file copying" | Micro Focus | Active, anticipated 2042-10-09 | Cl. 1/11/18: per **file type**, a continuous function giving a thread count for any file size, fitted to optimal counts found by **reinforcement learning (Q-learning) with copy time as the reward** | **clear**: nothing learned. **Caution:** never learn or fit worker counts from measured copy times |
| US 9,197,702 B2 (chunked HTTP upload) | Verizon (Cellco) | Active, anticipated 2034-05-26 | Cl. 1/11: max chunk size, max threads and **HTTP connections**; chunks uploaded with checksums; **content tokens** stored with chunk numbers and sent in order for consolidation | **clear**: no HTTP chunk upload, no content tokens |
| US 8,280,895 B2 (size-sorted interlaced streams) | Barracuda | Active, anticipated 2030-07-19 | Cl. 1/4/7: file list **sorted by size**; threads take files from the **top, bottom and midpoint**; files split into name / hash / shard pieces; dedup against frequent hashes | **clear**: no size sorting, no pieces. Adds to the Citigroup caution: never order by size |
| US 11,010,400 B1 (from 2026-12-05) | Citigroup | Active, 2038-03-11 | size-sorted, memory-batched, per-thread buffers | **clear** (cleared 2026-12-05). A fixed rule from file count or sizes stays clear while nothing is sorted by size or batched by memory |

Choosing the worker count from the device type by a fixed table: nothing found claiming it. The per-bus table for buffers and queue depth was **cleared 2026-12-05**. Product prior art in the open: fclones (MIT) keeps a thread-pool size per drive kind (SSD, HDD, unknown).

**Removing the contention point:**

| Patent | Owner | Status | Claims (brief) | Reading |
|---|---|---|---|---|
| US 9,038,087 B2 "Fence elision for work stealing" | Microsoft | Active, anticipated 2031-05-04 | Cl. 1/10/15: a **barrier pointer** splits a work-stealing structure into a **public** part (thieves) and a **private** part (owner); when a second thief finds the public part empty, an **advertising flag** is set and the barrier moves to publish a private item | **clear** for per-worker channels or a plain lock-free queue, which have no private/public barrier and no advertising flag |
| US 10,289,454 B2 (continuation of US 9,317,339) | Oracle | Active, anticipated 2033-03-13 (parent not opened) | (abstract; claims not served) a per-thread deque split into **stealable and non-stealable** items at a position index; the owner converts items between them | **clear** on its face: no stealable/non-stealable split |
| EP 2,936,311 B1 "Scalable contention-adaptive statistics counters" | Oracle | Active (EP), anticipated 2033-12-19; no US member found by this search | (description; claims not served) a counter that **switches from a plain increment to a scalable or probabilistic scheme when contention is detected**, and back | **clear** for fixed per-worker (sharded) counters summed on read. **Caution:** do not make counters switch scheme on detected contention |

Per-worker counters summed on read, per-worker channels, and a lock-free queue (the Michael–Scott queue, 1996; the Chase–Lev deque, 2005) are old, published techniques. If they come from a library (tokio, crossbeam), that code is its authors', MIT/Apache-licensed, and was not analysed here. **Do not write our own work-stealing scheduler** with a public/private split, a "want work" flag that publishes private items, or a stealable/non-stealable split without a fresh search. A larger fixed blocking pool (`max_blocking_threads`) is a setting: nothing found. Verdict: **clear** (cautions above).

## 4. Skipping per-file checks a file cannot need

**Ours (planned):** skip the allocated-range (sparse) query for a file smaller than one cluster; skip alternate-data-stream enumeration where the volume reports no named streams (`GetVolumeInformation`'s `FILE_NAMED_STREAMS`).

| Patent | Owner | Status | Claims (brief) | Reading |
|---|---|---|---|---|
| US 2004/0268068 (sparse-file backup data structures) | IBM | 2004 publication, not opened | file-system structures for backing up sparse files | **clear** on its face: file-system internals; we only skip a query |
| US 8,825,685 B2 "Selective file system caching based upon a configurable cache map" | Arctera (originally Symantec) | Active, anticipated 2030-09-18 | Cl. 1/10/15: application metadata gives **I/O type and file type**; a cache map per (file type, I/O type) pair chooses cache / no-cache / read-ahead; database applications | **clear**: our skips key on the file's size and the volume's flags, with no cache map by file type |

Nothing found claiming either skip. Prior art in the open: Microsoft documents `FILE_NAMED_STREAMS` for exactly this test, and `CopyFileEx` copies only the main stream to FAT. GNU cp has long judged sparseness from allocated blocks against size before looking for holes. Verdict: **clear**.

## 5. Static size thresholds: unbuffered above a fixed size, larger fixed buffers, a buffer-size table for medium files

- The unbuffered threshold and the static per-bus buffer and queue-depth table were **cleared 2026-12-05** (Seagate US 9,779,026 does not read; HPE US 9,325,583 needs a measured, adaptive depth).
- Larger fixed buffers for unbuffered overlapped I/O are the same static table with other numbers: **cleared 2026-12-05**.
- A buffer size for medium files from a fixed size table: nothing found. US 8,903,877 (allocation unit chosen from a file's size) is file-system allocation, not a copy buffer, and was not opened: **clear** on its face.

**The adaptive versions, which are what must stay static:**

| Patent | Owner | Status | Independent claims (brief) | Reading |
|---|---|---|---|---|
| US 8,533,374 B2 "Techniques for adaptive data transfer" | Cohesity (originally Symantec) | Active, anticipated 2031-07-29 | Cl. 1/15: a write request buffered **at an application protocol layer**; transfer a portion with a setting value (dep. cl.: **buffer size**) and **measure its rate**; vary the setting, measure again, keep the better; a larger variation on a trigger (time, data, count, network condition) | **clear** (all static). A hill-climbing buffer size would come near |
| US 11,811,870 B1 "Dynamically adjusting data chunk sizes copied over a network" | Dell | Active, anticipated 2042-04-20 | Cl. 1/7/13: a source copy manager copies from a **source server to a destination server**; **resource statistics** (CPU / processor and memory use) set a first chunk size; after sending, new statistics set a **different second chunk size** | **clear**: no chunk size from resource statistics, no server-to-server read queue. **Caution:** never size buffers or chunks from CPU or memory readings during a copy |
| US 8,819,366 B2 (block size made smaller when a block's copy time nears a timeout) | Fujitsu | **Expired - Fee Related** | per-block copy time measured; block size shrunk on a threshold | **expired** |
| US 7,181,588 B2 "Autonomic adjustment of block transfer size" | IBM | **Expired - Fee Related** (lapsed 2011) | block transfer size per memory portion / file, adjusted from a compiled access history | **expired** |

Verdict: **clear / cleared 2026-12-05**, as long as every size stays a fixed number or a fixed table.

## 6. Why Explorer spins a CPU core with our shell extension loaded

A bug fix restores the extension's intended behaviour; it adds no technique, so there is nothing to search. The extension itself (wrapping `IFileOperation`) was **cleared 2026-12-05**. If the fix brings in something new (a cache, a hook of another interface, a timer), that piece gets its own check before it is built.

---

## Items added by the code inventory

### A. Existing: unbuffered when a file's size is at least max(free physical RAM, 16 GiB)

**Ours** (`crates/freally-platform/src/native/windows.rs::no_buffering_threshold`): `COPY_FILE_NO_BUFFERING` when `total >= max(ullAvailPhys from GlobalMemoryStatusEx, 16 GiB)`, read per file. An environment variable overrides it.

| Patent | Owner | Status | Claims (brief) | Reading |
|---|---|---|---|---|
| US 8,825,685 B2 (above) | Arctera | Active, 2030-09-18 | cache / no-cache from a map of **file type × I/O type** in application metadata. The description turns read-ahead off below about 20 % free memory, which is not in the independent claims | **clear**: our decision uses the file's size against free RAM, with no type map |
| US 10,783,085 B1 "Cache filtering" | Apple | Active, anticipated 2039-03-01 | Cl. 1/8/12: a **control unit** sets filter parameters defining an **address set** sized to the cacheable portion of a data set; accesses in the set use the cache, others bypass it; equal chunks from each contiguous group | **clear**: hardware address filtering, not a file-open flag |
| US 9,779,026 (from 2026-12-05) | Seagate | | per-command size threshold inside a drive | **clear** (cleared 2026-12-05) |
| US 7,240,177 (file cache shrunk using unused physical memory, for memory removal) | not opened | not checked | resizes the OS file cache | **clear** on its face: we size no cache |
| US 11,811,870 B1 (above) | Dell | Active, 2042-04-20 | chunk size from CPU and memory statistics | **clear**: free RAM picks a buffered or unbuffered mode, not a chunk size, and there are no servers |

Nothing found claiming "bypass the cache for a file at least as large as the free physical memory". Prior art in the open: Solaris UFS documentation advises direct I/O for files larger than physical memory. **Verdict: clear.** No workaround is needed. If the owner ever wants the rule fully fixed, a plain 16 GiB threshold gives the same choice wherever free RAM is at most 16 GiB (most machines). It differs only for files between 16 GiB and the free-RAM figure on hosts with more than 16 GiB free; those would go unbuffered sooner, and the code's own Phase 43 notes record buffered beating unbuffered by about 30 % on the bench clock at 10 GiB. That is the most such a change could cost, on those files only.

### B. Not to be built without a search: falling back from the OS copy call to a block-clone request when the copy takes longer than expected (runtime timing)

| Patent | Owner | Status | Claims (brief) | Reading |
|---|---|---|---|---|
| US 9,325,583 B2 (from 2026-12-05) | HPE | Active, 2032-08-04 | **measure service time, compare with an expected time by device type and size**, then decrease the max queue depth | the timed fallback would share the "measured time against an expected time" elements; its action (switching to a clone) differs from the claim's (lowering queue depth): **not a read as described, but close in shape** |
| US 8,819,366 B2 (above) | Fujitsu | **Expired** | per-block time against a threshold, then a smaller block | **expired** |
| US 8,819,363 B2 (scheduled copy, "enhanced copying" at schedule expiry) | Fujitsu | **Expired - Fee Related** | | **expired** |
| US 8,505,007 B2 (choosing between two duplication algorithms for IT machine images) | Cloudshare | Active, anticipated 2029-05-10 | Cl. 1: a management server, a **storage controller**, host machines; a selection algorithm picks one of two duplication algorithms per target disk element | **clear** on its face: disk-image duplication by a storage controller |

Nothing found claiming "start the OS copy, and if it runs slower than expected, switch to a block-clone request". Windows' documented ODX behaviour (falling back to a normal copy when an offload fails or times out) is prior art in the other direction. **Verdict: nothing found; keep it unbuilt.** The rule in place is static: the volume decides, and same-volume ReFS / Dev Drive tries `FSCTL_DUPLICATE_EXTENTS_TO_FILE` first. COMPETITOR-TEST.md records what that costs: the 10 GB Dev Drive warm case went from 44 ms to 163 ms (about +119 ms per 10 GB file, a metadata operation) in exchange for fixing a 51× cold regression. If the owner wants the timed hybrid, it gets a fuller search first, because measuring time against an expected time is the shape of the HPE claim and of the adaptive family in section 5.

### C. Skipping the destination-exists check for files written into a folder the same job just created

Nothing found claiming it. It is a static rule: the job made the folder, so nothing in it can clash. Library prior art in the open: Python's `shutil.copytree` requires a new destination and so never checks per file. **Verdict: clear.** The search did, however, turn up **Apple US 8,694,550**, which touches the existing merge-move; see **P-2**. That gives a caution for 17.5ak: no whole-subfolder renames inside a merge-move.

### D. The copier opting out of the OS's power throttling while a job runs

**Ours (planned; measured 19 % faster on 10,000 small files):**
- **Windows:** while any job runs, the process calls the documented `SetProcessInformation(ProcessPowerThrottling, …)` with `PROCESS_POWER_THROTTLING_EXECUTION_SPEED` in the control mask and a state mask of 0 (throttling off), and gives control back to the OS when no job runs.
- **macOS:** the counterpart is a QoS class or `NSProcessInfo beginActivity` (user-initiated), ended with the job.
- **Linux:** nothing.

Static: on while a job runs, off when none runs; nothing is measured.

| Patent | Owner | Status | Claims (brief) | Reading |
|---|---|---|---|---|
| US 11,940,860 B2 "Power budget management using quality of service (QoS)" | Microsoft | Active, anticipated 2042-06-20 | (claims not served; summary) the **system** designates each application with a QoS level (from focus, visibility, background), gives each a **throttling priority**, and when a **platform mitigation threshold** (temperature, power) is exceeded, throttles processing power by that priority | **clear** on its face: the claims describe the OS's power budget manager throttling apps. We neither rank apps nor watch a platform threshold; we make one documented call that tells Windows not to throttle our own process |

Nothing found claiming "an application turns off the OS's power throttling (or declares user-initiated work) for itself while a file transfer runs". The mechanism is the OS's own: Windows' power throttling and EcoQoS (documented by Microsoft for developers since 2017 and 2021, with the opt-out flag documented), and macOS's App Nap and activity API (documented by Apple, which tells apps doing lengthy user-initiated work to declare it). The throttling code is Microsoft's and Apple's, shipped and licensed with their OS; ours only asks through the published API. **Verdict: clear.** **Caution:** keep it static (on while a job runs). An opt-out that turns on and off from measured CPU, temperature or power readings would move toward the power-budget and adaptive families, and gets its own search first.

---

## What must stay static (the adaptive versions are claimed)

| Lever | In force (owner, anticipated end) | Expired (free) |
|---|---|---|
| Queue depth from measured latency or service time | HPE US 9,325,583 (2032-08-04); HPE US 7,917,903 (2030-04-08: per-workload prioritised queues, target depth adjusted from a latency statistic); EMC US 10,296,234 (2037-06-21: I/O delay set from measured/target throughput ratio) | VMware US 8,458,318 (fee); US 5,426,736 (1990s filing, not opened) |
| Worker / thread / stream count from measured speed | Adobe US 9,304,823 (2033-02-13: download threads varied by speed standard deviation and CPU/memory); Hitachi US 8,423,688 (2031-11-29; claims not opened, network transfer); Verizon US 10,069,897 (2036-08-06) and US 10,462,209 (2036-04-08) (connections by transfer rate between devices; claims not opened); Pixspan US 11,165,849 (2039-08-04: size thresholds from desired speed, cost and measured speed; parallel transport instances; small files aggregated); Micro Focus US 12,153,544 (2042-10-09: learned from copy time) | IBM US 7,047,309 (expired 2023-03-02: stream count from measured aggregate bandwidth) |
| Buffer / chunk / block size from measurement | Cohesity US 8,533,374 (2031-07-29); Dell US 11,811,870 (2042-04-20) | Fujitsu US 8,819,366; IBM US 7,181,588 |
| UI refresh delay from the event rate | Skype/Microsoft US 8,345,600 (2031-03-23), US 9,514,627 (2030-04-24), US 10,509,679 (2029-12-17), EP 2,449,459 (2030-07-06) | |
| Counters switching scheme on contention | Oracle EP 2,936,311 (2033-12-19) | |
| Time left: weighted, outlier-filtered, refresh tied to time left | Microsoft US 8,977,532 (2033-03-12), US 10,048,985 (2034-09-01) (2026-12-05) | |
| Ordering files by size, memory batches | Citigroup US 11,010,400 (2038-03-11); Barracuda US 8,280,895 (2030-07-19) (2026-12-05 and above) | |

IBM's US 7,047,309 being expired frees only its own form (stream sets tried in a benchmark sweep, kept by aggregate bandwidth); the later patents above cover other adaptive forms. Any adaptive buffer, depth, worker or refresh rule therefore gets its own search before it is built.

---

## Summary

| # | Technique | Verdict | Patents behind it |
|---|---|---|---|
| 2 | Coalesced events, fixed-rate redraw | **clear if one fixed rate; possible read (P-1) if switched by speed/event rate** | Skype/Microsoft US 8,345,600; 9,514,627; 10,509,679; EP 2,449,459; clear: 10,048,985 |
| P-2 | Existing merge-move (found under C) | **possible read, only under a broad reading of its "when" steps; goes to the owner** | Apple US 8,694,550 (to 2031-03-09) |
| 1 | One blocking call per small file, after-look handed back | clear (Actifio caution) | Google/Actifio 10,089,185; 12,260,102 |
| 3 | More workers, contention removed, static counts | clear (cautions) | Oracle 10,102,211; 10,102,210; Micro Focus 12,153,544; Verizon 9,197,702; Barracuda 8,280,895; Microsoft 9,038,087; Oracle 10,289,454; Oracle EP 2,936,311; Citigroup 11,010,400 (2026-12-05) |
| 4 | Skipping checks a file cannot need | clear | IBM 2004/0268068; Arctera 8,825,685 |
| 5 | Static thresholds and buffer tables | clear / cleared 2026-12-05 | adaptive ones in force: Cohesity 8,533,374; Dell 11,811,870; expired: Fujitsu 8,819,366, IBM 7,181,588 |
| 6 | Explorer CPU spin (bug fix) | nothing to search | extension cleared 2026-12-05 |
| A | Unbuffered at max(free RAM, 16 GiB) (existing) | clear | Arctera 8,825,685; Apple 10,783,085; Seagate 9,779,026; Dell 11,811,870 |
| B | Timed fallback to block clone (idea) | nothing found; keep unbuilt without a fuller search | close in shape: HPE 9,325,583; expired: Fujitsu 8,819,366, 8,819,363; clear: Cloudshare 8,505,007 |
| C | Skip the exists-check in a folder the job made | clear | (Apple 8,694,550 found: P-2) |
| D | Opting out of OS power throttling while a job runs | clear (keep it static) | Microsoft 11,940,860; the OS's documented APIs |

Limits of this search:
- Google Patents' search page could not be used (it is script-rendered), so candidates came from web search.
- Several pages served no claim text and were judged on their abstract, description or filing date. These are marked "not opened" or "claims not served": Hitachi 8,423,688, Verizon 10,069,897 / 10,462,209, Oracle 10,289,454 and its parent 9,317,339, Oracle EP 2,936,311, Skype 8,345,600 (read from its summary), Microsoft 11,940,860 (read from its summary).
- Non-US offices were not searched separately. EP members are noted only where found.
- Pending US applications were met only where web search surfaced them.
- How "when …" conditions in a method claim are read (P-2) is a legal question this search cannot settle.
