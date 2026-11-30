# Build 3 (v0.22.0) — bug handoff

**Written 2026-07-31.** Everything below is open work. `main` is at
`0cd0900` ("feat: Build 3 (FFM-M17–M24)"), which contains all eight
features and **all fifteen bugs**.

> **Do not tag `v0.22.0` until §1 is fixed.** Finding #1 destroys user
> files on the default settings.

---

## 0. State of the tree when this was written

`main` = `0cd0900`, pushed. Four files are **modified but uncommitted**
— these are fixes made *after* the commit, so they are not in `0cd0900`
and the code review did not see them:

| File | Uncommitted change |
|---|---|
| `crates/freally-platform/src/scheduler.rs` | Task Scheduler XML staging hardened (private dir, `create_new`, nonce); `xml_escape_pub` / `win_quote_pub` aliases |
| `crates/freally-platform/src/autostart.rs` | dropped its duplicate `xml_escape`; Run-key value now uses `win_quote` |
| `crates/freally-core/src/queue.rs` | removed the redundant `group_name` binding |
| `apps/freally-ui/src-tauri/src/favorites_commands.rs` | `mint_id` loop bounded |

Verified green at that point: `cargo test` for `freally-core` (110),
`freally-platform` (103), `freally-ui --lib` (297). Commit or discard
these before starting; they are independent of everything below.

**Gates that were green on `0cd0900`:** full workspace `cargo test`,
`cargo fmt --check`, `clippy` (0 warnings), `i18n-lint` (18 × 1281),
`svelte-check` 0/0, `pnpm build`.

---

## 1. FFM-M23 source-stability guard — four bugs, one of them destroys data

All four are in the ~60 lines of `copy_file` added at
`crates/freally-core/src/engine.rs:36-127`. **Fix these as one change**,
not four — they interact.

The honest summary: the guard *detects* a torn copy correctly and then
fails to act on the detection in every single policy.

### 1.1 — `Warn` returns `Ok`, so `move` deletes the intact source ⛔

`engine.rs:93`

`SourceStability::Warn` is the **default** (`stability.rs:47`).
`tree.rs::move_file`'s slow path is `copy_file(...).await?` immediately
followed by `tokio::fs::remove_file(src)`, and `runner.rs`'s
move-to-trash path trashes the source on `Ok(())`.

So: user moves a file another process is rewriting → guard detects the
tear → emits `SourceChanged` → **returns `Ok`** → engine unlinks the
source. The only intact copy is gone; the survivor is internally
inconsistent. Nothing between the event and `remove_file` consults the
verdict.

**Fix direction:** the verdict has to reach `move_file`. Either
`CopyReport` carries a `source_changed: bool` that `move_file` checks
before unlinking, or `Warn` returns a distinct `Ok` variant the move
path must handle. A move whose source was detected as unstable must not
delete the source — at minimum it should degrade to a copy and report.

### 1.2 — `Recopy` copies nothing and reports success

`engine.rs:109`

The retry re-enters `copy_file_once` on a destination the journal has
**already finalised** (`journal.finish_file`, `engine.rs:835-838`; the
GUI runner attaches a journal to every job, `runner.rs:207-214`).
`decide_resume` therefore returns `ResumePlan::AlreadyComplete`,
confirms `dst_len == expected_total` and that hashing dst matches
`final_hash` (it is the file we just wrote), and returns a synthetic
`Completed` report **without opening the source**.

The second `evaluate()` then compares two stamps taken microseconds
apart, sees `Stable`, and returns `Ok`. The user asked to copy it again
and got the original torn file reported as successfully recopied.

Only a source whose *length* changed is actually recopied
(`DstLengthMismatch` forces `FreshStart`).

**Fix direction:** the retry must bypass the journal's completion
record — clear `journal_file_idx`, or force `FreshStart`, or delete the
destination first.

### 1.3 — `Fail` leaves the torn file on disk, emits no `Failed` event

`engine.rs:83`

Every other error path goes through `finalize_error`
(`engine.rs:1061-1072`), which removes the destination unless
`keep_partial` **and** sends `CopyEvent::Failed`. The `Fail` arm does
neither — the destination is already closed, timestamp-stamped, and
journal-finished.

Consequences: a full-size, correctly-dated, torn file stays at the
destination, so the next run under skip-existing or newer-only treats
it as already copied and never replaces it. And on the single-file UI
path (`runner.rs:339` calls `copy_file` directly) **no
`CopyEvent::Failed` is ever delivered**, unlike every other engine
failure.

**Fix direction:** route the `Fail` arm through `finalize_error`.

### 1.4 — `CopyEvent::SourceChanged` has no consumer

`engine.rs:86`

`apps/freally-ui/src-tauri/src/runner.rs` matches every other variant
and swallows this one in its `_ => {}` catch-all. The
`job-source-changed` string added to all 18 locales is referenced by no
Rust or Svelte code.

So under the default `Warn`, the job reports **Succeeded with a green
tick** and the corrupted file is indistinguishable from a good one —
the exact opposite of what the FFM-M23 doc comment promises.

**Fix direction:** handle the variant in `runner.rs`, mark the history
item, and surface it in the report. The locale key already exists.

### 1.5 — the guard stamps the wrong file for symlinks

`engine.rs:62`

`SourceStamp::of` uses `tokio::fs::metadata` (always follows), but
`copy_file_once` uses `symlink_metadata` when `follow_symlinks` is
false. Copying a tree of symlinks with `follow_symlinks = false`: the
engine copies the *link*, the guard fingerprints the *target*. A target
being written during the copy yields a false "source changed" on a
perfect copy — and under `Fail`, a failed item plus (per 1.3) a leftover
destination. A dangling link yields `None` and silently disables the
guard.

**Fix direction:** `copy_file_once` already reads the correct metadata
at `engine.rs:177-182`; hand it back as `SourceStamp::from_metadata`
(that constructor exists and is currently only reachable from
`SourceStamp::of`). This also removes one redundant `stat` per file.

### 1.6 — why the tests missed all of this

`crates/freally-core/tests/source_stability.rs` uses
`CopyOptions::default()` (no journal) and never exercises `move_file`.
**Any fix needs a test that moves a file under `Warn` with a journal
attached.** The absence of that test is why this shipped.

---

## 2. Scheduler (FFM-M17) — install/remove correctness

### 2.1 — systemd `%` is a specifier; unescaped paths silently break

`crates/freally-platform/src/scheduler.rs:468`

`render_systemd_service` interpolates program, args, and label into
`ExecStart=` / `Description=` without escaping `%`. `shell_quote` wraps
in single quotes, but **a systemd unit is not a shell** — a literal `%`
must be `%%`.

Schedule a copy to `/mnt/backup 50% full` (or a manifest at
`100%.txt`): the `.service` fails to load, the `.timer` parses fine and
enables, both `systemctl` calls exit 0, install reports success — and
every firing silently does nothing, forever.

**Fix:** escape `%` → `%%` in every value interpolated into a unit file.

### 2.2 — Windows `remove` conflates query failure with "not installed"

`crates/freally-platform/src/scheduler.rs:810` (also `:763`, `:767`)

`is_installed` collapses `schtasks /Query` to `out.status.success()`,
and `remove` short-circuits to `Ok(())` on `false`. If the query fails
because the Task Scheduler service is stopped, or the task belongs to
another session and access is denied, `remove` reports success without
ever running `/Delete`. `schedule_remove_impl` then drops the settings
row — **the app has permanently forgotten a task that is still
installed and still firing nightly.**

**Fix:** distinguish "query says absent" from "query failed". Only the
first justifies `Ok(())`.

### 2.3 — macOS partial install leaves a live orphan

`crates/freally-platform/src/scheduler.rs:809` (also `:819`, `:878`)

`install` writes the plist, then `launchctl load` is the return value.
If the load fails (stale label, non-Aqua session, SIP/TCC denial),
`install` returns `Err` and `schedule_save_impl` propagates it **before**
pushing the settings row — but the plist is still on disk, so launchd
loads it at next login. A live scheduled job with no settings row and no
UI way to remove it.

**Fix:** roll back — remove the plist when `load` fails.

### 2.4 — OS artifact installed before the settings persist

`apps/freally-ui/src-tauri/src/schedule_commands.rs:406` (also `:389`)

`schtasks /Create` succeeds → `entries.push(entry)` mutates live
settings → `save_to` fails (write-protected stick, disk full) → command
returns `Err`. The task keeps firing forever, but after restart the
settings no longer contain it: `schedule_list` never shows it, no UI
affordance removes it.

**Fix:** persist first, then install, and roll back the settings row if
the install fails. (Note the current ordering was chosen deliberately to
avoid the opposite orphan — a settings row for a task the OS rejected.
One of the two has to be transactional; the OS artifact is the one that
does damage unattended.)

### 2.5 — no portable gate on schedule install

`apps/freally-ui/src-tauri/src/schedule_commands.rs:397`

`portable::allows_os_integration()` exists precisely to refuse things
that write an absolute path into host-global state.
`shell_commands.rs:85` and `autostart.rs` honour it;
`schedule_save_impl` does not. A portable user saves a schedule and
`current_exe()` (`E:\freally.exe`) is baked into a host Task Scheduler
task. Unplug the stick → the host fires a task pointing at nothing, and
the app that could remove it left with the stick.

**Fix:** gate it, same as the other two.

### 2.6 — next-run preview is an hour off around DST

`apps/freally-ui/src-tauri/src/schedule_commands.rs:157`

`next_run_for` converts the computed local wall-clock firing back to
Unix seconds using **today's** UTC offset. On 2026-03-07 in
America/New_York, a "Sunday 03:00" job renders as "Next run: 04:00" —
the app contradicts the schedule it installed. Applies to the whole week
before every transition.

**Fix:** apply the offset in effect *at the target instant*, not now.
`chrono`'s `TimeZone::from_local_datetime` on `Local` does this.

---

## 3. Queue (FFM-M18 / M19)

### 3.1 — "Run next" cannot change what runs next

`apps/freally-ui/src-tauri/src/queue_commands.rs:615`, plus
`crates/freally-core/src/queue.rs:498`

`commands.rs::enqueue_jobs` calls `route(...)` then immediately
`spawn(run_job(run))` for **every** source, and `run_job` calls
`queue.start(id)` as its first act. There is no semaphore, no permit, no
head-of-queue check — **nothing anywhere scans for the first `Pending`
job.** Queue order is display-only.

So with ten transfers queued, they are all already `Running`;
`Queue::run_next` finds no `Pending` entry and does nothing. The same
applies to the drag-to-reorder path.

**This is a design gap, not a typo.** Either FFM-M19 needs a real
scheduler (a permit pool that starts jobs in queue order), or the menu
items should not claim to do something the architecture cannot do.
Worth deciding explicitly before patching.

### 3.2 — affinity prefix matching is case-sensitive on Windows

`crates/freally-core/src/queue.rs:1022` (also `:1017`)

`Path::starts_with` compares components byte-for-byte. Type `d:\media`
where the shell payload delivers `D:\Media\2026` and the match fails,
`route()` falls back to the volume probe, `resolve_concurrency_for`
falls back to global concurrency. The user's "this VHDX is really C:,
merge them" or "this is a spinning disk, 1 worker" override **silently
does nothing** — while the group still displays as configured.

**Fix:** case-insensitive comparison on Windows (and macOS default
config), component-wise. Keep it case-sensitive on Linux.

### 3.3 — moving a Paused job strands it

`crates/freally-core/src/queue.rs:558` (also `:549`)

`transfer_job_to` refuses only `JobState::Running`, but a `Paused` job
is still owned by a live runner task holding the **source** queue
handle. Pause → drag to another queue → resume: the entry is removed
from the source queue, and when the copy finishes the runner's
`finish_ok`/`finish_fail` find no matching entry and return early. The
job sits in the destination queue in a non-terminal state that nothing
will ever complete.

**Fix:** refuse `Paused` as well as `Running` — any job a runner task
owns.

---

## 4. Settings

### 4.1 — `carry_backend_owned_from` is too broad for reset/load

`crates/freally-settings/src/lib.rs:200`

This was added to fix real silent data loss in `update_settings` (the
Settings modal was wiping tray pins, repos, remotes, sync pairs…), and
for `update_settings` it is correct. But `reset_settings` and
`load_profile` reuse it, and it carries **five user-facing preference
groups** they should not preserve: `chunk_store`, `notifications`,
`drop_stack`, `sync`, `conflict_profiles`.

Result: a user with a broken drop-stack config or bad notification
webhooks clicks **"Reset to defaults"**, the command reports success,
and those groups are byte-identical afterwards. Likewise `load_profile`
discards a shared profile's sync defaults and conflict profiles.

**Fix:** split the list. `update_settings` needs the wide carry (those
groups genuinely aren't in the DTO). `reset_settings` should preserve
only what is a per-install *record* rather than a preference — `eula`,
`repository`, `remotes`, `schedules`, `favorites`, `queue` — and reset
the rest. `load_profile` needs the same narrow set.

Note `backend_owned_groups_survive_a_wholesale_replace` will need
splitting too; it currently only proves the wide behaviour.

---

## 5. Suggested order

1. **§1 in full** (one change, plus the move-under-`Warn`-with-journal
   test). Nothing else on this list can destroy a file.
2. **§4.1** — second-most-likely to lose user state, and small.
3. **§2.2, §2.3, §2.4, §2.5** — the orphan-schedule cluster; they share
   a shape and are best done together.
4. **§2.1, §2.6, §3.2, §3.3** — independent, each small.
5. **§3.1** — decide the design before writing code.

---

## 6. Also outstanding (not from this review)

- **Portable mode relocates only settings + profiles.** History,
  journal, audit log, chunk store, scan index, thumbnails, drop-stack,
  and plugins still resolve `ProjectDirs` in their own crates.
  `data_root()` exists for those ~10 call sites. Documented honestly in
  `portable.rs`, the roadmap, and the changelog — but the FFM-M21
  roadmap line still promises more than the code does.
- **Cloud credentials still go to the host keychain in portable mode.**
  `allows_os_keychain()` is a reported capability with no enforcement;
  `freally_cloud::Credentials` writes unconditionally. All user-facing
  copy now says so plainly. Fixing it means building the encrypted-file
  fallback.
- **`/simplify` leftovers, all cosmetic:** the three `cfg` arms in
  `scheduler.rs` collapsing to a backend alias; a `queue_of` helper in
  `queue_commands.rs`; boost state as one object in `App.svelte`;
  `ScheduleDto::from`'s placeholder fields.
- **Release train not run:** no `v0.22.0` tag, no release,
  `docs/index.html` still points at `v0.20.0` assets.

## 7. Review provenance

- `/simplify` — 4 agents, findings applied.
- Security review — 7 findings; 6 fixed, 1 (keychain) documented.
- `/code-review xhigh` — 53 agents, 52 verified findings collapsing to
  the 15 above. Run against `0cd0900`, so it did **not** see the
  uncommitted changes in §0. Caveat: the safety classifier was
  unavailable for 15 of the verify agents, so those verdicts had less
  scrutiny than normal — worth a sanity check before acting on any
  finding that looks surprising.

Full raw output:
`C:\Users\miken\AppData\Local\Temp\claude\C--Users-miken-Desktop-Havoc-Software-Freally-File-Manager\f7abc1ad-8b15-402d-b006-8bfb88956d0e\tasks\woccp33yk.output`
(session-temp; copy it somewhere durable if you want it).
