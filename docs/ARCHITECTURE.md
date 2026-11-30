# Architecture

Freally File Manager is a cross-platform Rust workspace that pairs a pure-Rust async copy
engine with a thin Tauri 2.x shell. This document tracks the current shape of the
tree; module-level docs live next to the code.

## Workspace layout

```
freally-file-manager/
├── Cargo.toml                       # workspace
├── deny.toml                        # cargo-deny: permissive-licenses-only gate
├── crates/
│   ├── freally-core/               # async engine: copy / move / queue
│   ├── freally-hash/               # CRC32 / MD5 / SHA-* / xxHash3 / BLAKE3
│   ├── freally-secure-delete/      # multi-pass shredding
│   ├── freally-history/            # SQLite job/item history
│   ├── freally-platform/           # OS fast paths + shell hooks
│   ├── freally-audit/              # Phase 34 — audit log + WORM
│   ├── freally-crypt/              # Phase 35 — age + zstd transform
│   ├── freally-provenance/         # Phase 43 — chain-of-custody manifests
│   └── freally-i18n/               # Fluent loader
├── apps/
│   └── freally-ui/                 # Tauri 2.x + Svelte 5 shell
├── xtask/                           # workspace automation (i18n-lint, ...)
├── locales/<code>/freally.ftl      # 18 Fluent locale files
├── tests/smoke/                     # per-phase smoke tests
└── .github/workflows/ci.yml
```

## Phase 0 — what exists today

- A Cargo workspace whose six engine crates are empty stubs (`//!` docs only).
- `xtask i18n-lint` parses each locale's `freally.ftl` and refuses to ship if the
  18 files disagree on which keys exist.
- `apps/freally-ui/` contains a Tauri 2.x app with a Svelte 5 + TypeScript +
  Vite frontend. The window is 900×600, titled "Freally File Manager", and renders a
  placeholder `<h1>Freally File Manager</h1>`. No engine is wired up yet.
- `deny.toml` enforces a permissive-licenses-only allowlist (MIT, Apache-2.0,
  BSD-2/3-Clause, ISC, CC0, Unlicense, Unicode-DFS-2016, Zlib, MPL-2.0). The CI
  build fails if any transitive dependency is GPL / AGPL / SSPL / BUSL / etc.
- CI runs `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`,
  `xtask i18n-lint`, `cargo deny check`, and a Tauri debug build across the
  ubuntu-latest / macos-latest / windows-latest runners.

## Phase 1 — what exists today

`crates/freally-core` is the first crate with real code. Its public
surface is a single async entry point plus the types needed to drive
and observe it:

| Type                              | Role                                             |
| --------------------------------- | ------------------------------------------------ |
| `copy_file(src, dst, opts, ctrl, events) -> Result<CopyReport, CopyError>` | async primitive: copy one regular file |
| `CopyOptions`                     | buffer size, fsync, follow_symlinks, preserve_times / permissions, keep_partial, fail_if_exists |
| `CopyControl` (Clone + Send + Sync) | `pause()` / `resume()` / `cancel()` — cooperative |
| `CopyEvent`                       | `Started`, `Progress`, `Paused`, `Resumed`, `Completed`, `Failed` |
| `CopyReport` / `CopyError` / `CopyErrorKind` | final record; typed failure with src/dst/errno/kind |

Implementation sketch:

- `BufReader::fill_buf` → `BufWriter::write_all` over `tokio::fs::File`.
- Buffer default 1 MiB, clamped to `[64 KiB, 16 MiB]` by the engine.
- Between buffers the loop reads an `AtomicU8` state (Running / Paused /
  Cancelled). When Paused, the task parks on a `tokio::sync::Notify`
  until `resume()` or `cancel()` wakes it.
- Progress events are throttled: emitted when *both* the last emission
  was ≥16 KiB ago *and* ≥50 ms ago. This prevents a small fast copy
  from flooding the channel and a huge slow copy from starving it.
- Metadata preservation uses the `filetime` crate via
  `spawn_blocking` so the async runtime stays responsive. Timestamps
  are applied *before* permissions so Windows readonly doesn't block
  the subsequent `SetFileTime` call.
- On error (including cancellation), the partial destination is
  unlinked unless `opts.keep_partial` is set. A `CopyEvent::Failed`
  is emitted and the typed error is returned.

Not yet implemented (deferred by design):

- **Platform fast paths** — Phase 6 adds `CopyFileExW`,
  `copyfile(3)`, `copy_file_range(2)`, `sendfile`, and reflink.
- **Native ACL preservation** — Phase 6 / 7. Today's preservation
  covers portable metadata only (mtime, atime, Unix mode bits,
  Windows readonly attribute).

## Phase 2 — what exists today

`freally-core` grew tree operations and an in-memory queue. Public
surface added this phase:

| Type                              | Role                                             |
| --------------------------------- | ------------------------------------------------ |
| `copy_tree(src, dst, opts, ctrl, events) -> Result<TreeReport, CopyError>` | BFS-walked, bounded-concurrency whole-directory copy |
| `move_file(src, dst, opts, ctrl, events) -> Result<CopyReport, CopyError>` | `rename` fast path + EXDEV copy-then-delete fallback |
| `move_tree(src, dst, opts, ctrl, events) -> Result<TreeReport, CopyError>` | Same pattern at the tree root |
| `CollisionPolicy` / `CollisionResolution` | `Skip`, `Overwrite`, `OverwriteIfNewer`, `KeepBoth`, `Rename(name)`, `Prompt` |
| `TreeOptions` / `MoveOptions`     | Per-call knobs (concurrency, follow-symlinks-in-tree, preserve-dir-times, strict_rename) |
| `Queue` / `Job` / `JobId` / `JobKind` / `JobState` / `QueueEvent` | In-memory tracked queue + broadcast pub/sub |

Implementation sketch:

- **`copy_tree` two-phase**: `spawn_blocking(walkdir)` to produce a
  full `Plan` of directories / files / symlinks with `total_files`
  and `total_bytes`, then `create_dir_all` the directory skeleton at
  the destination, then queue per-file tasks on a `JoinSet` gated by
  a `tokio::sync::Semaphore` of `TreeOptions::concurrency`
  (default 4, clamped to `[1, 64]`). Per-file progress fires as
  before; aggregate `TreeStarted` / `TreeProgress` / `TreeCompleted`
  events carry overall counters.
- **Collision resolution**: synchronous for `Skip` / `Overwrite` /
  `OverwriteIfNewer` / `KeepBoth` / `Rename`; `Prompt` emits a
  `CopyEvent::Collision` carrying a `oneshot::Sender<CollisionResolution>`
  and parks the per-file task until the caller replies. If the event
  channel is closed the engine treats the collision as `Skip` rather
  than hanging forever.
- **`move_tree` EXDEV fallback**: delete source bottom-up (files
  first, then directories in reverse-depth order), ignoring
  `NotFound` (entry already gone) and `DirectoryNotEmpty`
  (racing unrelated write). Fallback uses `CopyOptions::fsync_on_close
  = true` to make the "flush before unlink" contract durable.
- **Queue**: `Arc<Mutex<Inner>>` of `Vec<Entry>` where `Entry` pairs
  a `Job` snapshot with its per-job `CopyControl`.
  `broadcast::channel` with capacity 1024 for `QueueEvent`. Queue
  does **not** run jobs — it's a tracked collection; a future
  `Runner` (Phase 5 Tauri bridge) pulls `Pending` jobs and drives
  `start` → `set_progress` → `mark_completed` / `mark_failed`. The
  queue-level `pause_job` / `resume_job` / `cancel_job` mutate the
  per-job `CopyControl` so the running engine stops without the
  runner needing extra plumbing.

New workspace dependency: `walkdir = "2"` (MIT/Unlicense).

## Phase 3 — what exists today

`freally-hash` is the second crate with real code, and the copy
engine in `freally-core` grew a verify hook. Public surface added
this phase:

| Type                                                                            | Role                                                                  |
| ------------------------------------------------------------------------------- | --------------------------------------------------------------------- |
| `freally_core::verify::Hasher` (re-exported as `freally_core::Hasher`)        | Minimal streaming hash trait: `name() / update / finalize`            |
| `freally_core::verify::Verifier`                                 
⟦RECOVERY: 97938 bytes of this file could not be recovered here⟧
