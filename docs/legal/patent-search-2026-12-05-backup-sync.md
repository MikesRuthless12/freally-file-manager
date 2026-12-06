# Freally File Manager: patent search, part B (2026-12-05)

A freedom-to-operate **search**, not legal advice. Claude is not a lawyer. "Reads" means every
element of an independent claim appears in our implementation, literally or by an equivalent;
"clear" names the element that is missing. A search can only say *nothing found*, never
*never patented*. Status and dates are Google Patents' own (its status line is an assumption, not
a legal conclusion). Every patent below was read on `https://patents.google.com/patent/<NUMBER>/en`
(independent claims extracted from the page; the pages are kept in `scratchpad/legal/pat/`).

Repo read at `main` (55c3dd9 plus the working tree). Nothing in the repo was changed.

---

## Summary

| # | Technique | Verdict |
|---|---|---|
| 1 | FastCDC + BLAKE3 + redb + pack files | **Clear.** Foundational CDC/dedup patents all expired; the live CDC patents found claim variants we do not use. Nothing found on FastCDC/Gear itself. |
| 2 | Delta-resume | **Clear.** MS RDC US 7,555,531 (live to 2027-10-14) needs a two-device network signature-list protocol. |
| 3 | Two-way sync + vector clocks; live mirror watcher | **Clear as built.** Version-vector patents found are expired; vectors are not even consulted. Watcher patents need kernel doc-IDs / metadata swapping / a CMS-managed local tree. **Watch item: Dropbox Nucleus family (below).** |
| 4 | Phase 52 three-tree machine (built, off by default) | **Clear as built** (no content management system, no user account, no server state). **Borderline only under a broad construction** for a pair whose far side is a network file server; the planned P2P version must keep the design-around below. |
| 5 | Snapshots, point-in-time restore, read-only mount, loopback web UI | **Clear.** Time Machine patents expired; live ones (Apple 8,943,026; Cohesity 8,489,830; 10,719,486) need elements we lack. |
| 6 | restic / Borg / Kopia import + export | **Clear / nothing found.** |
| 7 | Merge previews (built) and Phase 53 merge UI | **Clear.** Closest (Apple audio, Kodak layered compare) expired; nothing live found. |
| 8 | dHash duplicate warning | **Clear / nothing found** (MS robust recognizer expired). Crate is unused. |
| 9 | Hash-chained audit log, WORM, CSV/JSONL/Syslog/CEF/LEEF | **Clear.** Schneier–Kelsey, Haber–Stornetta, NetApp WORM expired; Palantir 9,338,013 needs salts + summary hashes. |
| 10 | Apple US 8,849,876 | **Clear** (we implement no file system, no in-place update of snapshotted tree nodes). |

No claim found that reads on what is built today. One construction-dependent watch item
(Dropbox, technique 3/4) with a design-around for the P2P plan.

---

## 1. Content-defined chunking, BLAKE3 ids, redb index, pack files

**Ours** (`crates/freally-chunk/src/chunker.rs`, `store.rs`, `repository.rs`): the `fastcdc`
crate's `v2020::FastCDC` (Gear rolling hash, normalized chunking with two masks, min 512 KiB /
avg 1 MiB / max 4 MiB), read **sequentially** from one file in one thread; each chunk hashed with
BLAKE3; chunk bytes appended to rolling `pack-<uuid>.pack` files; a redb table maps
hash -> (pack id, offset, len); manifests (per file chunk lists) in redb; snapshots in
`repository.redb`; GC by reachability. `replicate_to` copies only chunks the destination lacks.

| Patent | Assignee | Status | Reading |
|---|---|---|---|
| US 5,990,810 (Williams, subblocks at positions satisfying a hash constraint) | Rocksoft | **Expired - Lifetime**, 2016-02-15 | expired |
| US 6,810,398 (sticky byte factoring) | Avamar/EMC | **Expired - Lifetime**, adj. 2022-04-24 | expired |
| US 6,928,526; 7,065,619; 7,305,532; 8,612,696; 9,454,318 (Data Domain "Efficient data storage system": segment seen-before check via low-latency summary) | Data Domain/EMC | all **Expired** (2022-12-20 / 2023-04-04 / 2023-07-10) | expired |
| US 7,116,249 (content-based segmentation, hierarchical segments) | Riverbed | **Expired - Lifetime**, 2022-10-30 | expired |
| US 8,117,173 (MS RDC chunking, local-maximum cut points) | Microsoft | **Expired - Lifetime**, adj. 2025-01-16 | expired |
| US 7,269,689 (TTTD: two divisors D1/D2 with a backup breakpoint; the closest to FastCDC's two masks) | HP | **Expired - Lifetime**, adj. 2025-09-24 | expired |
| US 10,866,928 (two-stage CDC: hash windows **in parallel per segment**, bit array parsed in parallel by min/max) | NetApp | Active, adj. 2039-07-28 | **clear**: no parallel segments, no bit array; one sequential FastCDC pass |
| US 9,477,677 (parallel CDC over **interleaved byte sub-streams**) | Cohesity (ex-Veritas) | Active, adj. 2035-04-05 | **clear**: no sub-streams |
| US 10,496,313 (out-of-order portions, remainder merged with an earlier portion, backup system over a network interface) | HPE | Active, adj. 2035-07-04 | **clear**: we read each file in order; no out-of-order acquisition or remainder merge |
| US 12,517,869 (jump-based CDC: primary + secondary windows, min/max values) | Acronis | Active, adj. 2044-03-07 | **clear**: Gear-hash mask test, no extremum windows, no jump on window minima |
| US 12,585,618 (sequence-based CDC: increasing/decreasing byte runs, throughput target) | Acronis | Active, 2043-12-20 | **clear**: no byte-order runs, no throughput target |
| FastCDC / Gear hash itself (Xia et al., HUST/Sangfor, USENIX ATC 2016, TPDS 2020) | - | **nothing found** (English and Chinese searches) | - |

Keep: no parallel/segmented chunking, no out-of-order merging, no extremum/sequence-based cut points.

## 2. Delta-resume

**Ours**: `freally_chunk::delta_plan(old, new)` returns the chunks of `new` whose hashes are not
in `old` (a set difference of two manifests on one machine). `freally_core::ChunkStoreSink`
(`get_manifest` / `put_manifest` / `has_chunk`) is the bridge; `repository.rs::replicate_to`
pushes only chunks the destination store lacks (`dst.store().locate`).
*Side note (not patent):* `crates/freally-core/src` never calls `CopyOptions::chunk_store` (grep:
only `options.rs` defines/defaults it), so the engine does not yet use delta-resume, although
`runner.rs`' comment says the sink "writes chunks during the copy".

| Patent | Assignee | Status | Reading |
|---|---|---|---|
| US 7,555,531 (RDC protocol) | Microsoft | **Active**, adj. **2027-10-14** | **clear**: claim 1 is a two-device networked system; the remote device chunks its object and transmits a signature + chunk-length list, the list itself sent by a **negotiated chunked transmission** to minimise bandwidth, the local device compares lists and requests chunks. We have no remote device computing signatures of its copy, no signature-list exchange or negotiation. |
| US 7,613,787 (RDC candidate objects by traits/shingles) | Microsoft | Active, adj. 2027-03-13 | **clear**: no shingles, traits, image sets or similar-object search |
| US 9,509,747 (Dropbox block sync before all blocks uploaded) | Dropbox | Active, 2034-01-23 | **clear**: needs an online content management system relaying a blocklist to another client |

Keep (until 2027-10-14): never add an RDC-style exchange where a far device chunks its own copy and
ships a (recursively chunked) signature list for the near device to diff.

## 3. Two-way sync with vector clocks; live mirror watcher

**Ours** (`crates/freally-sync`): a pair is two **local paths** (`SyncPair{left,right: PathBuf}`,
both walked by `scan_side` through the OS); a per-pair redb baseline (`files`: relpath -> vv,
mtime, size, BLAKE3). `decide_action` decides from presence, hash and mtime against the baseline;
the lib doc says plainly that `VersionVector::compare` is **never called**: vectors are recorded,
not consulted. Actions run serially in planned (path) order; no dependency scheduler, no
re-planning mid-run. Conflicts keep the loser as `name.sync-conflict-<date>-<host>.ext`.
Watcher (`crates/freally-watch`): `notify` + path filters (vim/emacs/Office locks), atomic-save
collapse (tmp create + rename -> one `Modified(final)`), per-path debounce with priority, overflow
rescan, FSEvents directory enumeration. It emits events only; it keeps no tree and changes no
file's metadata. The live mirror (`live_mirror.rs`) runs a full `sync()` to completion, then
waits for events.

| Patent | Assignee | Status | Reading |
|---|---|---|---|
| US 6,317,754 (summarizing version vectors) | MERL | **Expired - Lifetime**, 2018-07-03 | expired |
| US 8,635,209 (P2P sync, version-vector "atoms" table) | Apple | **Expired - Fee Related** | expired |
| US 10,198,452 (safe-save tracking, **kernel** monitoring, persistent document id) | Apple | Active, adj. 2035-12-24 | **clear**: user-space watcher, no document identifier persisted across the save |
| US 10,289,692 (identify an atomic save in an operation log, then **swap the new version's GUID/permissions with the old's**) | Google | Active, adj. 2030-04-09 | **clear**: we only collapse the events; we never replace or swap metadata. Keep it that way. |
| US 10,877,993 / 12,169,505 (Dropbox: pair a delete with an add, via OS file id, into a **unitary update of a local tree**; location managed by a content management system) | Dropbox | Active, 2038-12-08 / 2037-12-29 | **clear**: no local tree is kept or updated; no content management system |
| US 10,866,964 (local tree vs file system -> events, local-tree **constraints + remediation**) | Dropbox | Active, adj. 2038-06-09 | **clear**: no local tree, no constraint check/remediation |
| US 10,922,333 / 11,500,899 (cancel tasks of an old plan absent from a new plan; server of a CMS) | Dropbox | Active, 2038-07-29 / 2038-03-10 | **clear**: no re-planning or cancellation mid-run; no CMS server |
| Watcher overflow -> rescan | - | **nothing found** | - |

## 4. Phase 52 three-tree state machine (built, behind `sync.tri_tree`, default off, TwoWay only)

**Roadmap** (`docs/ROADMAP.md` 4723): "Replace Phase 25's vector-clock conflict logic with a
Dropbox-Nucleus-quality LocalTree / SyncedTree / RemoteTree machine + 2-phase commit on
SyncedTree. Conflict UI surfaces all three states." Title says "for P2P bidirectional sync".
**Built** (`crates/freally-sync/src/tri_tree.rs`, `engine.rs::decide_action_tri`): flat
`BTreeMap<relpath, NodeState{hash,size}>` for local (left scan), synced (the baseline rows) and
remote (right scan); `decide` is a per-path 3-way matrix; `SyncedTree::prepare/commit/rollback`
is a local journal. Both "remote" and "local" are local paths; no server, account, namespace,
cursor or revision journal.

Dropbox filed ~40 US patents on 2017-12-28 priority for Nucleus. Read:

| Patent | Status | Independent claim in brief | Reading |
|---|---|---|---|
| US 10,324,903 | Active, 2038-01-11 | remote tree (server state of a **user account on a content management system**), local tree, sync tree; compare remote vs sync and sync vs local (cl.1); one side only (cl.11, 16) | clear as built: no CMS, no user account, no server state |
| US 10,949,445 | Active, adj. 2038-08-15 | diff remote tree (server state for an **account on a CMS**) vs sync tree -> ops converging client to server | same |
| US 10,776,386 | Active, adj. 2038-07-04 | diff local tree vs sync tree -> ops updating the CMS | same |
| US 11,423,048 | Active, adj. 2038-01-20 | sync tree of items of a user account; decide from it which side has unsynced changes | same |
| US 10,691,720 | Active, adj. 2038-12-01 | receive server state **from the CMS**, build local + remote trees, sync tree of matching nodes, **store all three** | clear: no CMS; we store only the baseline, never the two scans |
| US 11,080,297 | Active, adj. 2039-12-07 | sync/remote/local trees (server state on a remote memory location) + select **unblocked** modifications by dependency + **rank by modification type** + run first subset | clear: no dependency blocking, no type ranking (actions run in path order) |
| US 10,733,205 | Active, adj. 2038-08-07 | out of sync via trees + detect **rule violations** in planned ops + apply resolution actions | clear: no rule-violation pass; and needs a CMS |
| US 11,003,685 | Active, adj. 2039-01-04 | intent-to-commit against the CMS's **journal of revisions** with a cursor + FSAuth token, status query | clear: our 2-phase journal is local; no server journal, cursor or token |
| US 11,120,039 | Active, 2038-01-05 | mount a namespace subtree into the remote tree from a server op log | clear |

**Watch item (construction-dependent, not a read as built).** The core of US 10,949,445 cl.10/15,
10,776,386 cl.11/16, 10,324,903 cl.11/16 and 11,423,048 cl.8 is "diff one side against the last
known synced state, then converge". Both of our engines (Phase 25 default and tri_tree) do that.
What keeps them outside is **"content management system", "(user) account", "server state"**
(and, more weakly, "tree data structure": ours are flat path-keyed maps). As built, both sides
are folders read through the local file system, so these are missing. The only stretch is a
pair whose far side is a network share on a file server with accounts (e.g. a NAS): a broad
reading could call that a CMS. Read in light of the specification (the CMS is the hosted service
the client application talks to), it does not read, and 3-way-with-archive sync between two
folders (Unison, 1998) long predates the family; but invalidity is not our test, so it is noted.

**Design for Phase 52 / P2P that stays outside the family:**
1. Peers are symmetric devices identified by their own keys: no user account, no server/CMS
   role, no namespaces, no hosted service; never sync against an online account (cloud-drive API,
   freally-server) in two-way mode.
2. Do **not** keep a mirrored "remote tree" of the peer; exchange each file's **version vector**
   with its hash (Syncthing-style index) and decide by vector dominance/concurrency (the
   version-vector patents found are expired: 6,317,754; 8,635,209). Keep the baseline only as a
   per-file record, never three stored trees (10,691,720).
3. No intent-to-commit against a peer's revision journal/cursor (11,003,685); keep the
   prepare/commit journal local.
4. No delete+add pairing by OS file id into a tree update (10,877,993 / 12,169,505); keep
   "rescan on event".
5. No dependency-blocked, type-ranked scheduler (11,080,297), no cancel-of-stale-plan-tasks
   (10,922,333 / 11,500,899), no rule-violation pass over planned ops (10,733,205), no local-tree
   constraint remediation (10,866,964).
6. No LAN broadcast of folder announcements keyed by a server-issued shared secret
   (US 9,641,488, Dropbox, Active to 2034-02-28: needs CMS-issued keys; clear today).
7. Drop "Dropbox-Nucleus-quality" from the roadmap wording (a trademark and a pointer to the
   family); describe the design by its own terms.

## 5. Snapshots, point-in-time restore, mount, loopback web UI

**Ours**: the repository keeps **full** snapshots (each a complete list of files with manifests),
`snapshot_at(path, ts)`, `snapshot_tree`, `restore_paths`, `restore_preview`, and a manifest diff
(`diff.rs`). `freally-mount` builds a read-only virtual tree (`by-date/`, `by-source/`,
`by-job-id/`) from the history archive + chunk store for FUSE/WinFsp, same host. The loopback
web UI (`freally-recovery`) lists the copy history only (jobs and their files; no restore, no
download: `handlers.rs`).

| Patent | Assignee | Status | Reading |
|---|---|---|---|
| US 8,311,988 (consistent backup of related items) | Apple | **Expired - Lifetime**, adj. 2026-08-04 | expired |
| US 7,856,424 (UI for backup management) | Apple | **Expired - Lifetime**, adj. 2026-10-03 | expired |
| US 7,809,687 (searching a backup archive) | Apple | **Expired - Fee Related** | expired |
| US 8,447,733 (versioning directories in a virtual mount) | Apple (ex-Novell) | **Expired - Fee Related** | expired |
| US 7,284,016 (snapshot directory access protocol) | EMC | **Expired - Lifetime**, 2025-05-14 | expired |
| US 9,633,022 (backup of a deduplicated file system) | Commvault | **Expired - Fee Related** | expired |
| US 8,943,026 (visual representation of a local backup: prior state built by **comparing the live file system with a virtual file system of changes made after the time point**, chained for the next state) | Apple | **Active**, adj. 2032-11-01 | **clear**: our past states are read straight from full snapshots, never reconstructed from the live file system plus change records. Keep it so. |
| US 8,489,830 (read/write multi-versioned FS on backup data: second host over a network, **new data object created on open**) | Cohesity | Active, adj. 2029-03-27 | **clear**: read-only, same host, nothing created on open |
| US 10,719,486 (image-level VM backup, VHD mounted for file recovery) | EMC | Active, adj. 2034-01-09 | **clear**: no VM, no virtual disk |

## 6. restic / Borg / Kopia import and export

**Ours** (`freally-chunk/src/migrate/*`): reads each source format (restic scrypt + AES-CTR +
Poly1305; Borg repokey PBKDF2 + AES-CTR + HMAC; Kopia scrypt + AES-GCM), **reconstructs file
bytes** and re-chunks them with FastCDC + BLAKE3; exporters write restic/Borg layouts.
Searched for format-conversion / foreign-catalog import patents: **nothing found** that claims
it. The closest hits (IBM 10,545,832 / 10,437,684 similarity dedup; 10,956,273 / 10,956,382
object-store tiering; Symantec EP1975798 export) claim other things (migrating in the dedup
format, tiering, export to a non-dedup store). restic (BSD-2), Borg (BSD-3) and Kopia (Apache-2.0)
are open source; interoperability reads only the user's own repository with the user's key.

## 7. Merge previews for non-text files (built) and Phase 53 merge UI

**Ours** (`crates/freally-mergeview`): **pairwise** compares: image alpha blend, per-pixel
heatmap and stats; PSD layer added/removed/changed; audio decoded waveform peak/RMS, coarse band
spectrum, RMS difference; MP4 demux metadata diff; PDF structure diff; ffmpeg thumbnail strip
(user's own ffmpeg); `handoff::write_set` writes base/local/remote copies for an external editor.
Roadmap Phase 53 adds the interactive 3-way view, PSD layers, spectrogram, video side by side,
PDF page pairs, external-editor handoff.

| Patent | Assignee | Status | Reading |
|---|---|---|---|
| US 7,698,008 / 8,467,892 (content-based audio comparison: spectral characteristics + **user match criteria** -> "substantially identical" / "includes") | Apple | **Expired - Fee Related** (both) | expired |
| US 7,925,969 family (compare graphic-element documents, merge versions into a layered document) | Kodak | **Expired - Lifetime**, adj. 2025-06-22 | expired |
| US 11,334,644 (3-way merge of web-page object attributes) | individual | **Expired - Fee Related** | expired |
| Image blend/heatmap/onion-skin diff; video side-by-side; PDF page pair | - | **nothing found** | - |

## 8. Perceptual hash duplicate warning

**Ours** (`crates/freally-perceptual`): `image_hasher` with `HashAlg::DoubleGradient` (a
difference/gradient hash: adjacent-pixel brightness comparisons on a downscaled grayscale image),
folded to u64, normalised Hamming distance vs a threshold, for a "visually identical" warning
before a copy overwrites. No transform to a frequency domain. The crate is not used by anything
in the workspace (roadmap notes it as dead).

| Patent | Assignee | Status | Reading |
|---|---|---|---|
| US 6,996,273 / 7,406,195 / 7,266,244 (robust recognizer of perceptually similar content) | Microsoft | **Expired** (2022-10-25 / 2021-04-24 / 2022-07-15) | expired |
| dHash / gradient hash; pre-copy similarity warning | - | **nothing found** | - |

## 9. Tamper-evident audit log, WORM, SIEM formats

**Ours** (`crates/freally-audit`): `chain[n+1] = BLAKE3(chain[n] || redacted_line)`, unkeyed, no
salts, stored in the same file; `verify_chain` recomputes. WORM = the OS's own flags (Linux
`FS_APPEND_FL`, macOS `UF_APPEND`, Windows deny-write ACL / read-only attribute). Formats: CSV,
JSONL, Syslog RFC 5424, CEF, LEEF (published formats).

| Patent | Assignee | Status | Reading |
|---|---|---|---|
| US 5,978,475 (Schneier–Kelsey event auditing, keyed hash chain) | Counterpane/BT | **Expired - Lifetime**, 2017-07-18 | expired |
| Haber–Stornetta US 5,136,646 / 5,136,647 (linked timestamps) | Bellcore | expired (1991-92 filings; not re-fetched) | expired |
| US 7,155,460 (WORM volume / file commit) | NetApp | **Expired - Lifetime**, adj. 2023-12-04 | expired |
| US 9,338,013 (verifiable redactable audit log: **per-entry pseudo-random salts**, entry hash + **log summary hash** over metadata) | Palantir | Active, 2034-03-24 | **clear**: no salts, one chain value per line. Do not add salted/redactable entries. |
| US 8,447,989 / 8,977,860 (camera media logs) | Ricoh | Active, 2031 / 2028 | **clear**: no sensor, no media file metadata |

If the log is ever hardened (the module doc suggests an HMAC / keyed BLAKE3 or an external anchor),
re-search before building: a keyed chain whose key evolves per entry is Schneier–Kelsey (expired),
but newer variants exist.

## 10. Apple US 8,849,876

"Methods and apparatuses to optimize updates in a file system based on birth time"; Apple;
priority/filed 2009-12-28; **Active**, adjusted expiration **2031-07-07**.
All three independent claims (1, 6, 7) are a **file system** that maintains snapshots referencing
tree nodes with creation time stamps and reference counts, keeps a birth time updated per
snapshot, and on an update to a snapshotted leaf compares the birth time with the node's time
stamp to update **in place** without reading the reference-count structure, else copy-on-write.
**Clear**: we implement no file system; our repository is immutable content-addressed chunks
(nothing is updated in place; GC recomputes reachability); copies set timestamps through OS
calls; `freally-snapshot`'s APFS backend calls Apple's own `tmutil` / `mount_apfs`, so any
birth-time logic runs inside Apple's own file system, not our code.

---

## Sources

- Google Patents pages: https://patents.google.com/patent/<number>/en for every number above.
- Dropbox family list taken from US 10,324,903's page; FastCDC: https://www.usenix.org/conference/atc16/technical-sessions/presentation/xia
- Searches with no patent found: FastCDC/Gear (English and Chinese), watcher overflow rescan,
  backup-format conversion, image diff overlay, dHash.
