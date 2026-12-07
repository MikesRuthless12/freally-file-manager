# Changelog

All notable changes to Freally File Manager are recorded here.

## [Unreleased]

### Changed: a move into a folder that's already there (the owner's choices, 2026-12-07)

- **Moving a folder into one that's already there leaves the source folders it emptied.** Every file still moves, and a notice tells you where the emptied folders are, so you can delete them when you no longer need them. A method that also deletes them is patented (Apple's US 8,694,550, in force to about 2031); the record is `docs/legal/decisions-2026-12-06.md`. Moving a folder anywhere else is unchanged.
- **Not added: the file list redrawn less often during very fast copies.** A redraw that slows down when events come fast is patented (a Skype/Microsoft family, to about 2031), and measured it would win nothing: the list keeps redrawing ten times a second, which costs a copy nothing.

### Changed: nothing of anyone else's (the owner's choices, 2026-12-05)

A check of the whole app for patents, copyright and trademarks (`docs/legal-review.md`) found four features that came near patents in force. The owner chose how each changes:
- **The S3 server serves only programs on this computer, without a password.** It no longer checks request signatures, whose method (AWS Signature V4) is patented, and it refuses any request a web page makes, so a site open in your browser can't reach it.
- **Amazon S3, Cloudflare R2, Backblaze B2 and Google Cloud Storage are held as destinations.** They stay listed in Settings, marked as not available, and sign nothing; Google Drive, OneDrive, Dropbox, Azure, WebDAV, FTP, SFTP and folders work as before.
- **The phone companion always connects the phone and the PC directly.** Its traffic is never relayed through a server; a network that blocks a direct connection says so.
- **A copy onto the drive the app keeps its data on keeps no resume record.** If the app stops mid-copy, re-running it from History skips the files already copied and redoes the rest; copies to other drives resume mid-file as before.

Also: every published test value and the website's fonts are credited in `THIRD-PARTY-NOTICES.md`, and the app's descriptions no longer name another product.

### Added

- **The copy chain.** Every copy Freally takes from Explorer (a paste, a drag handed over, or the paste chooser answered *Freally File Manager*) runs in a small panel of its own instead of the full window. The panels hang one under another from the top right of the screen, and dragging any panel's bar (or its arrow keys) moves them all. **Expand** shows the copy in the main window with its file list; **Back to the chain** puts it in its place again. A clean copy says Done for two seconds and leaves; one with errors, skipped files or conflicts stays, marked, until you close it. A copy never starts with the intro.

### Fixed

- **The WebDAV and plain-HTTP servers, run on this computer with no password, answer only this computer's own name.** A web page open in the browser could give a name of its own that leads to this computer (DNS rebinding) and read the served folder; such a request is now refused. A server with a password, or one put on the network, is unchanged.
- **Settings no longer loses a change made just as it opens.** Settings kept its last copy of your settings while closed and showed it at once on the next opening; its fresh read, landing a moment later, put back anything changed meanwhile, and OK then had nothing to save. Settings now shows *Loading* until its read lands. Found by the release-app test (unticking *Sign every new job*, then OK, left it on); every fix's cause is in [`docs/bug-fixes.md`](bug-fixes.md).
- **A job cut short by a crash or a reboot no longer stays Running in History for good.** At the next start it is marked *Interrupted*, and running it again from History skips the files already copied whole.
- **Settings ▸ Accessibility reaches every window.** Text size, colour vision, high contrast and reduced motion applied to the main window only; the copy chain's panels, the paste chooser and the drop stack now follow them too.

### Licence

- **AGPL-3.0-only from 2026-12-04, with a closed-source commercial licence on request**
  (freallyproducts@gmail.com). It stays free for everyone, forever. Before, it was All Rights
  Reserved and source-visible in a private repository; nothing was released under that licence.
- The licence agreement is shown once more at the next start, since its wording changed.

- **A copy cut short by a crash finishes whole.** After the app was
  killed mid-copy and resumed it, a few files the crash had left empty
  were skipped as "already there", and the copy said it had succeeded.
  Files the interrupted copy left half-made are now always copied again;
  files that were there before it keep your collision rule.
- **The activity list follows the copy.** With **Auto-scroll** (on by
  default, beside the list's title) the file being copied stays in the
  middle of the list as it goes; scroll yourself and it waits a moment.
  The job list scrolls to each new job.
- **Settings → Mobile waits for Apply** like every other tab: its two
  switches and the broker address are no longer saved the moment you
  touch them. Pairing a phone still acts at once.
- **No more catalog of other apps.** The "More Freally apps" panel, with
  its old icons and its links to an app hub you don't have, is gone.
- **Freally can be your copier in Explorer.** On the first start Freally
  asks once: make it the default copy handler, or ask every time. Then a
  Ctrl+V, Windows' own right-click Paste, or files dragged between folders
  in Explorer or on the desktop either copy with Freally straight away, or
  bring up a small window with two choices and their icons: **Windows
  Explorer** (Windows' own copy, its progress window and its questions) or
  **Freally File Manager** (the app opens with the copy). The app's main
  window never pops up just because you pasted. It works with the app
  closed: a small part of Freally with no window starts with Windows and
  keeps the handler in Explorer, and a paste starts the app when it's
  needed. Change it any time in
  Settings → Shell → Copy handler; "Windows Explorer" there leaves
  Explorer's copying entirely to Windows. Anything that isn't a plain copy
  or move of files between folders (a phone, a zip, the Recycle Bin, a copy
  into the same folder) is always left to Windows.
- **Explorer's menus work, with the app open or closed.** Right-click a
  folder, a drive, a folder's empty space or the desktop and choose
  **Paste with Freally File Manager**: what you copied in Explorer is
  pasted there (what you cut is moved). Freally asks whether to use its
  verified copy or the system's own copy; tick "Always do this", or choose
  in Settings → Shell → Pastes from Explorer, and it stops asking. Drag
  files with the right mouse button and **Copy here / Move here with
  Freally File Manager** sit beside Windows' own. Before this, none of the
  Explorer entries did anything on an installed copy: the installer left
  out the part Explorer loads, nothing wrote the entries until the
  Settings switch was flipped, and a request made while the app was
  starting was lost. The installer now writes the entries, and its
  uninstaller removes them.
- **Dialogs read right in the light theme.** The Sync drawer, the
  repository wizard, the Task center and the resume prompt drew light
  text on a light background, and black boxes for their fields.
- **The header's speed badges never cover Add files.** In a narrow window
  the toolbar shows its icons only, and a badge shortens its "· why".
- **Settings: Restore Defaults, OK, Apply, Cancel.** Nothing you change in
  Settings is saved until you press Apply or OK. Apply saves and keeps
  the dialog open (it lights up only when something has changed), OK
  saves and closes, Cancel throws the changes away. Closing the dialog any
  other way (Escape, the ✕, a click outside) is Cancel. A theme or
  language chosen and then cancelled goes back as it was. Restore Defaults
  sets the open tab back to how a fresh install has it, as unsaved
  changes. A tab with unsaved changes carries a dot. Start server, the
  audit log's test write and pairing a phone still act at once, saving
  only what they need.
- **A copy cut short by a crash resumes where it was going.** After the
  app was closed mid-copy (a crash, a power cut) and opened again, it
  picked the copy up on its own, but put it one folder too deep
  (`D:\Backup\Photos\Photos`). It now finishes in the folder the first run
  was filling.
- **The header's badges open the tab they name.** "Bandwidth limit active —
  click to open Settings → Network" and the power badge's "Open Settings →
  Power" opened Settings on whatever tab was open last; so did the phone
  onboarding's "I have the app, pair now". Each now opens its own tab.
- **The Library's Overview shows a backup just made**, not only after the
  Library is opened again.
- **No more console windows flashing up.** The app asks Windows things by
  starting small console programs (PowerShell, reg, schtasks, ffmpeg,
  mountvol, shutdown), and each one opened a console window for a moment:
  when Settings opened, when a copy started, when a snapshot was taken.
  They now all run hidden.
- **Closing the conflict dialog no longer leaves a copy stuck.** Closing it
  with files still waiting for an answer hid them, and the copy waited
  for ever on questions no one could see. Those files are now skipped,
  the safe answer, and the copy finishes.
- **The Library shows a new repository at once.** After a repository was
  made, connected or switched to from the Library's Repository button,
  the Library kept saying "Repository unavailable" until it was closed
  and opened again.
- **Undo of a move puts the files back.** A folder moved within one drive
  is a single rename, and the copy engine reported it as 0 files: the
  history kept no file rows, so Undo (Ctrl+Z or History → Undo) offered
  "0 of 0" to move back, and the job's row said 0 files. The engine now
  reports every file a rename moved, so Undo, the history, the activity
  list and the counts all see them. The rename itself is as instant as
  before.
- **Re-run lands where the first run did.** History → Re-run copied the
  source one folder too deep (`D:\Backup\Photos\Photos`).
- **Recent pairs are remembered.** Settings → Favorites' "Recent pairs"
  stayed empty whatever was copied: nothing recorded a pair. Every copy
  and move now records its source and destination (at most four from one
  batch, so a long file list doesn't fill the list).
- **Settings no longer undoes changes made elsewhere.** Settings kept the
  copy it first loaded and saved that whole copy back on the next change,
  so anything changed meanwhile outside it (the mobile onboarding's
  dismissal, a profile, the server set up elsewhere) was quietly put back.
  It now reads the settings each time it opens.
- **Messages show over every panel.** The small messages in the corner
  ("Plan exported", "Profile saved", "Backed up…") were drawn under every
  drawer and dialog, so the ones raised from inside one were never seen.
- **The Library's Repository button works.** The repository wizard and
  the Task center opened behind the Library drawer, so "Repository",
  "Full compact" and "Replicate to…" seemed to do nothing.
- **"Purge > 30 days" keeps today's jobs.** Salvage, re-verify, trash,
  undo, the filename doctor, the sidecar and the preflight report wrote
  their history rows with no start time, so those rows were dated 1970,
  sank to the bottom of the list, added decades to the totals' busy time,
  and were deleted by the first purge. They're now stamped when they
  start, and rows already written take their finish time when the
  history opens.
- **The bandwidth cap holds.** A cap set in Settings (fixed or on a
  schedule) slowed nothing on an ordinary local copy: the fast copy path
  moved the bytes without asking the cap. While a cap is on, every byte
  now passes through it; with no cap, copies are as fast as before.
- **A paused job says Paused.** Pausing a folder of small files, or a job
  not yet started, left its row saying Running and its menu offering
  Pause instead of Resume. Every pause and resume now reaches the window,
  whether it came from the menu, Pause all, the phone or power saving.
- **A job's state as a lamp**: each job row carries the fleet's rendered
  lamp beside its state, green while it runs or once it's done, amber
  paused, red failed.
- **Copies faster than robocopy again.** A folder of 10 000 small files
  copies in 6.6 s (robocopy: 10.7 s; this app before: 212 s); a mixed
  folder and large files at about 1.6× robocopy too. The copy no longer
  waits for its progress timer after each file, asks the drive about its
  volume once per folder instead of six times per file, keeps its history
  in a write-ahead log written in batches, and tells the window about
  the files of the last moment ten times a second instead of four times
  per file.
- **Every copied file has its own history row.** With several files
  copying at once, rows were written against the wrong file or not at
  all, and a verify digest could land on another file's row and its copy
  certificate.
- **The fleet's cursor**: a ring with a dot at its heart, in Freally
  green, in place of the arrow and the hand.
- **The Totals drawer's last thirty days** on the Freally display: a lit
  bar for each day, a grid round in its unit, the dates on a ruler.

## 0.22.0 — 2026-07-31

Build 3 (v0.22.0) — scheduling, queues, portability & accessibility.
**This build closes the stable gate.**

- **FFM-M17 — Scheduler UI.** Settings → Schedules creates, edits, and
  removes real entries in your own system scheduler: a Task Scheduler
  task under a **Freally** folder on Windows (built from Task Scheduler
  XML, so the "run a missed schedule" policy is actually expressible), a
  LaunchAgent on macOS, or a `systemd --user` timer on Linux. No
  administrator rights anywhere. Shows the next run time and flags any
  schedule that has gone missing from the system scheduler. A schedule
  always runs Freally's own `--enqueue` command over a saved file list —
  it can never be pointed at an arbitrary program. On macOS the panel
  states that launchd always runs a missed schedule at wake, rather than
  offering a choice the platform ignores.
- **FFM-M18 — Drive queues.** Settings → Drive queues lets you correct
  physical-drive detection when it guesses wrong: group folders together
  to make them share one transfer queue (the virtual-disk-backed-by-a-
  real-disk case), or split them apart when two paths look like one
  drive but are separate hardware. Per-group worker counts, including
  `1` for spinning disks.
- **FFM-M19 — Job priority.** Right-click a job for **Prioritize**
  (pauses the other running jobs) and **Stop prioritizing** — which
  resumes exactly the jobs the boost paused, not the ones you paused
  yourself. **"Run next" and drag-to-reorder are not in this release.**
  Every queued transfer starts as soon as it is added, so there is no
  waiting job for either of them to promote; shipping them would have
  meant a menu item that reported success and changed nothing. They
  need a per-drive scheduler that holds jobs back, which is future
  work.
- **FFM-M20 — Favorites & recent pairs.** Bookmark sources,
  destinations, or whole source→destination pairs with your own labels,
  plus an automatic list of recently-used pairs you can promote to a
  favorite in one click.
- **FFM-M21 — Portable mode.** `--portable`, or a `freally-portable.txt`
  marker next to the binary, keeps settings, profiles, history, and the
  journal in a `FreallyData` folder beside the app so the whole thing
  travels on a stick. Folder bookmarks inside it are stored relative, so
  a different drive letter doesn't break them. Shell integration,
  launch-at-login and saving a schedule are all refused in this mode —
  each would leave the host computer pointing at a drive that is no
  longer there.
  **Two limits worth knowing:** only settings and profiles move to the
  stick in this release — history, the resume journal, the audit log,
  the chunk store, and thumbnails still live in the host's user
  profile; and saved cloud credentials still go to the host's system
  keychain. Settings warns about the credentials explicitly so you can
  clean up before handing a borrowed machine back.
- **FFM-M22 — Accessibility stable-gate.** Nine dialogs and drawers had
  no Escape handling at all, and the ones that did stopped working as
  soon as focus left the dialog; Escape now closes the topmost overlay
  from anywhere. Motion is disabled globally when the OS asks for
  reduced motion (previously only one animation honoured it), focus
  rings are visible everywhere and thicken under high contrast, and a
  screen reader now hears the running / done / failed counts as they
  change.
- **FFM-M23 — Source-stability guard.** If something rewrites a file
  while Freally is reading it, the copy can mix old and new contents —
  and verification cannot detect that, because it re-reads the source
  afterwards. Freally now checks each file's size and timestamp across
  the read and lets you choose: warn and mark it, copy it again once, or
  fail it. Flagged copies are never deleted; when the source is
  something actively being written, those bytes may be all you get.
- **FFM-M24 — Start at login.** Now actually implemented — the setting
  existed since v0.12 but registered nothing. Freally starts minimized
  to the tray so shell hooks, the paste hotkey, the clipboard watcher,
  watchers, and schedules are live from sign-in. The switch reports what
  your OS actually holds, so removing the entry elsewhere is reflected
  honestly.

### Fixed

- **Settings could silently discard your data.** Saving anything in the
  Settings modal reset every group the modal doesn't itself render —
  pinned tray destinations, registered repositories, cloud remotes, sync
  pairs, backup sources, conflict profiles, chunk-store configuration,
  notification and drop-stack preferences. Pin a tray destination, then
  change your theme, and the pin was gone. "Reset to defaults" had the
  same flaw and would additionally have orphaned an installed schedule.
  Fixed, and covered by a test that populates every affected group and
  asserts each one survives a save. **"Reset to defaults" keeps a
  narrower set than a save does** — it holds on to the things that are
  records of what this machine has (your EULA acceptance, repositories,
  remotes, schedules, favorites, drive queues, sync pairs and backup
  sources, all of which name real paths and on-disk state), and it
  genuinely resets everything that is only a preference. Resetting
  because your drop-stack layout or notification settings are broken
  now actually fixes them.
- **`freally schedule` (CLI) suggested a misleading install path.** The
  Linux output carries two unit files, but the suggested path named only
  the `.timer`; pasting the whole body there produces a unit systemd
  refuses to load. It now names the directory, and the module docs no
  longer advertise an `--install` flag that does not exist.

## 0.20.0 — 2026-07-19

Build 1 (v0.20.0) — stable-gate Must-Haves, first batch:

- **FFM-M08 — Checksum sidecar jobs.** Create `.md5`/`.sha1`/`.sha256`/
  `.sha512`/`.b3`/`.sfv` sidecars over a whole tree (GNU / BSD / SFV style,
  coreutils-compatible) via a "Create checksums (SHA-256)" job action; verify a
  sidecar by dragging it onto the window — Freally re-hashes every referenced
  file and shows a pass/fail report. New `sidecar_create` / `sidecar_verify`
  commands. 8 new Fluent keys ×18.
- **FFM-M07 — Failed-file ledger + retry.** History rows with failures now
  offer "Retry failed" (re-copies only the files that failed, grouped so each
  returns to its exact destination, through the verified engine) and "Export
  failed" (TXT / CSV / JSON — the TXT is a ready `--files-from` manifest). New
  `job_failed_items` / `export_failed_items` commands. 7 new Fluent keys ×18.
- **FFM-M06 — Content-aware collision policies.** Two new collision options in
  the copy dialog: "Overwrite only if content differs" and "Skip if identical,
  else ask" — the engine compares source and destination by content (size
  short-circuit, then a streamed byte-compare) so a re-run over an existing
  tree only touches the files that actually changed. 2 new Fluent keys ×18.
- **FFM-M04 — Eject after job.** A "Eject destination volume" action on any
  completed job flushes and safely dismounts the volume it wrote to
  (`mountvol /p` / `diskutil eject` / `eject`), reporting the OS reason if an
  open handle blocks removal. New `eject_volume` command.
- **FFM-M05 — Sleep-inhibit while jobs run.** The desktop now holds a system
  wake-lock (no sleep, no screensaver) for as long as any job is copying, so a
  long transfer on an idle machine isn't interrupted. Reference-counted across
  concurrent jobs, released the instant the last one finishes; default on, with
  a Settings → Power toggle.
- **FFM-M03 — Trash-aware delete.** A plain "Delete source to Trash" action
  (job context menu) sends files to the OS Recycle Bin / Trash — recoverable,
  the safe counterpart to shred — recorded as a `delete` history job and
  confirm-gated. New Settings → Secure delete safety toggles: "Confirm before
  deleting to Trash" (on) and "Send moved source files to Trash" (off), the
  latter making a move a recoverable operation (verified copy, then source to
  trash). New `trash` crate dependency (MIT/Apache). 6 new Fluent keys ×18.
- **FFM-M02 — Transactional undo.** Ctrl+Z (and an Undo button on history
  rows) opens a preview of exactly what reversing the newest completed
  copy/move will touch: copied destinations are removed only when they still
  match the recorded size + verify hash — and go to the OS trash, never a
  permanent unlink; moved files are renamed back (cross-device fallback) and
  occupied original paths are refused as conflicts. Each undo is recorded as
  its own `undo-copy`/`undo-move` history job. 15 new Fluent keys ×18.

- **FFM-M01 — Explorer copy takeover.** The Settings → Shell toggles now drive
  the real registry state: the context-menu checkbox registers/unregisters the
  COM handler + verbs per-user, and "Intercept default copy handler" arms the
  `HKCU\…\*\shell\copy` override — refused (with a warning in Settings) until
  the handler class is registered, so Ctrl+C can never break; one-click
  "Revert to Windows copy handler" restores the OS verb. New paste-time
  **Copy & Paste chooser** on every Freally paste (hotkey, intercepted verb,
  or destination-less CLI enqueue): System copy/move (plain fast transfer, no
  verification — new `system_paste` command), Freally verified copy/move,
  Freally replace-older (`overwrite-if-newer`), or "More options…" into the
  full staging dialog. Also fixes the paste hotkey's `shell-enqueue` event
  having no frontend consumer. 20 new Fluent keys ×18 locales.

Public-release gate work (pre-Build-1 of the versioned build plan):

- **First-run EULA acceptance gate.** The app no longer renders its main UI
  until the current `EULA.md` (embedded at build time, `EULA_VERSION`-stamped)
  is accepted: scroll-to-read modal with **I Agree** (persisted in settings,
  survives every later settings save) and **Decline & Quit**. Re-prompts only
  when the EULA version changes. New `eula_status` / `eula_accept` /
  `eula_decline_quit` commands; 8 new `eula-*` Fluent keys ×18 locales;
  `EULA.md` added (DRAFT — pending legal review).
- **Modal background blur (suite-wide Havoc standard).** Every dialog backdrop
  now softly blurs and dims the app behind it while the topmost dialog stays
  crisp; honors reduced-transparency (plain dim) and stays transition-free.
  One shared `.backdrop` rule; RestoreModal + RepositoryWizard normalized onto
  the shared class.
- **Versioned build plan.** The Feature Roadmap's Must-Haves + Nice-to-Haves
  are now 12 builds of 8 features (v0.20.0 → v0.30.0, final build v1.0.0;
  stable gate closes at v0.22.0).
- **Live-To-Do-List.md** added (per-build human-verification tracker).

## 0.19.85 — 2026-07-01

Rebrand to **Freally File Manager** (display name, window title, docs site,
installers, and all 18 UI locales) plus the Phase 49h–50i backup/interop
expansion — reviewed and fixed. The bundle identifier (`com.freally.filemanager`)
and internal crate names are intentionally unchanged this release, so auto-update
continuity from 0.19.84 is preserved (the internal token rename is a separate,
scheme-pending follow-up).

### Phase 49h–50i — Kopia-class backup + interop (`freally_chunk::Repository`)

- **49h** chunk compression (zstd; Off / Auto / Always).
- **49i** GC + pack-compaction maintenance.
- **49j** task & progress center.
- **49k** repository setup/connect wizard (scrypt passphrase gate).
- **49l** sources dashboard. **49m** mount a snapshot as a filesystem.
- **49n** snapshot verify + repair. **49o** snapshot diff/compare.
- **49p** snapshot pin / label / prune-protect. **49q** notifications.
- **49r** statistics, charts & reports.
- **50e** export to restic / Borg / Kopia (outbound migration).
- **50f** `cdr-py` reference reader + CDR-0 conformance corpus.
- **50g** `BlobBackend` storage abstraction (LocalFs + in-memory double).
- **50h** repository replication / dedup-aware sync-to.
- **50i** multi-slot key management + recovery key.

### Fixes (max-effort multi-agent code review; parallel security review clean)

All 15 verified findings fixed — silent-data-loss guards (a backup subtree
metadata failure; restic degenerate/colliding paths), dedup + compression desync
after a runtime repository switch, the scheduler re-fire / failure-notification
storm, the recovery-key-revokes-a-password-slot bug, the `put_chunk` dedup race,
the diff incremental-cost baseline, the `get_range` out-of-range clamp, and the
switch to the OS CSPRNG (`getrandom`) for exporter key material. Local gates
green: fmt, clippy -D, 1548 workspace tests, i18n parity, cargo-deny, cargo-audit.

---

## 0.19.84 — 2026-05-01

First version. Every phase below rolls into this release. Phases are listed
newest first; sub-phases (for example 45.1 → 45.7) are grouped under their
parent. Each phase block bundles its own new features, improvements, and bug
fixes.

---

### Phase 50 (guide) — Cross-tool repository portability: CDR-0 spec + reference impl

*Shipped: specification + Rust manifest reference implementation. Migration
tooling deferred (needs third-party repo binaries + a published package).*

- **`docs/spec/CDR-0.md`** — Common Dedup Repository, version 0 (CC0-1.0):
  on-disk layout, FastCDC-2020 + BLAKE3-256 chunk algorithm, framed pack-file
  format (magic / version / chunks / CBOR index / hashed footer), canonical-CBOR
  manifest + snapshot schemas (CDDL), AES-256-GCM + scrypt encryption envelope,
  the mandatory version-refusal rule, and a conformance summary.
- **`freally_chunk::cdr`** — `CdrManifest` / `CdrChunkRef`; deterministic CBOR
  encode/decode via the already-in-tree `ciborium` + `serde_bytes` (no new
  third-party crate); `validate()` (algorithm tag, 32-byte digests, contiguous
  tiling, declared size); `ensure_readable()` spec-version gate; lossless
  conversion to/from the internal `Manifest`.
- **Smoke** `tests/smoke/phase_50_portability.rs` — manifest round-trip through
  canonical CBOR, deterministic encoding, chunk reuse (no duplication),
  newer-version refusal, and corruption rejection.
- **Deferred (documented):** `freally migrate <restic|borg|kopia>` /
  `freally export` CLI, the `cdr-py` PyPI parser, upstream adoption PRs, and the
  4 `migrate-*` / `spec-*` Fluent keys (UI-coupled — land with the migration UI).

### Phase 49 (guide) — Unified sync + backup repository (one CDC chunk store)

*Shipped: storage core + reference-counted GC. The "Library" tab UI is a scoped
follow-up.*

- **`freally_chunk::Repository`** — owns the Phase 27 `ChunkStore` as a
  sub-component and adds one **snapshot timeline**: every copy / sync / version /
  backup is a `Snapshot` over content-defined chunks. Query API: `snapshots()`
  (whole timeline), `snapshot_at(path, ts_ms)` (newest at-or-before a moment),
  `restore()` (materialise back from chunks), `stats()` (`RepoStats` for the
  "X stored / Y effective / Z% saved" hero number).
- **Reference-counted GC** — a `chunks_refcount` table; `gc()` rebuilds
  reachability from all snapshots (self-healing against crash drift), sweeps the
  index entries of unreferenced chunks, and deletes whole dead non-active pack
  files — never touching data reachable from a surviving snapshot.
  `remove_snapshot()` decrements refcounts; orphans reclaimed on the next `gc()`.
- **Lean by design:** synchronous, `#![forbid(unsafe_code)]`, **zero new
  dependencies** — the shared content + timeline layer the async history / sync
  engines record *into*, rather than a wrapper dragging their databases (or
  `freally-audit`'s platform `unsafe`) into the chunk crate.
- **Smoke** `tests/smoke/phase_49_repo.rs` — unified timeline of all three
  kinds; dedup keeps the store < 1.5× raw; `gc()` preserves live data and
  reclaims orphans.
- **Deferred (documented):** the unified "Library" tab (Live / Snapshots /
  Versions) replacing History / Sync / Totals, + 18 `repo-*` / `library-*`
  Fluent keys.

---

### Phase 49 — Server mode + observability (`freally serve`) (guide / README Phase 48)

*Shipped.* Headless server mode + the observability stack, spec'd in the
build guide and ROADMAP as **Phase 48**. Numbered 49 here only to follow
the changelog's ship-order sequence — the guide's Phase 46 WASM work
shipped as changelog Phase 48 (below), so the guide's actual Phase 48
lands after it. The core WebDAV / HTTP / `/metrics` / webhook surface
shipped first (commit `1cfc462`); the SFTP / S3 / OpenTelemetry /
Settings → Server follow-ups landed in commit `b6aa40e`.

**New features**

- **`freally serve`** runs Freally headless over a `--root` directory
  as a WebDAV / HTTP / S3 / SFTP file server, with `--readonly`, optional
  bearer / HTTP-Basic auth (constant-time compare), and a Prometheus
  `/metrics` endpoint exposing `freally_jobs_total` /
  `freally_files_copied_total` / `freally_bytes_copied_total` /
  `freally_errors_total` / `freally_active_jobs`. The startup banner
  prints `sftp://<addr>` for an SFTP server (SSH — no `/metrics`) and
  `http://<addr>` plus the metrics URL otherwise; a non-loopback bind with
  no auth prints a loud warning (`exposes_unauthenticated`).
- **SFTP transport** (`--sftp`, russh + russh-sftp) serves `--root` over
  SSH. The handler is path-jailed against the canonicalised root (lexical
  `.` / `..` normalisation; rejects `..` / absolute / drive-prefix
  escapes; never follows symlinks), enforces `--readonly` on every
  mutating op, compares credentials in constant time, and caps a single
  read at 256 KiB so a hostile `len = u32::MAX` can't force a giant
  allocation.
- **S3-compatible API** (`--s3`) — path-style `ListObjectsV2` (recursive,
  prefix-aware XML) plus GET / HEAD / PUT / DELETE on objects. **AWS
  SigV4** request verification: `AuthMode::None` is open; `AuthMode::Basic`
  maps `--user` → access-key-id and `--password` → secret-key and
  recomputes the `AWS4-HMAC-SHA256` canonical-request → string-to-sign →
  derived-signing-key → HMAC chain, comparing access-key-id and signature
  in constant time; bearer auth is rejected for S3 up front. Object keys
  are percent-decoded then confined under the canonicalised `--root` (the
  same lexical jail as SFTP); PUT / DELETE are refused under `--readonly`.
- **OpenTelemetry export** (`--otel-endpoint <URL>`) ships traces via OTLP
  over HTTP / protobuf (e.g. `http://localhost:4318/v1/traces`; no gRPC /
  tonic). Best-effort: a failed pipeline build is logged and the server
  still starts.
- **Webhook notifications** to Slack / Discord / ntfy.sh / Pushover —
  `WebhookSink::deliver` formats a job notification into each service's
  JSON shape and POSTs it over rustls TLS (Pushover token + user injected
  from config).
- **Settings → Server panel** — a new Server tab brings the surface into
  the GUI: per-protocol toggles (WebDAV / HTTP / S3 / SFTP), bind address +
  served root, read-only, auth mode (none / bearer / basic) + credentials,
  OpenTelemetry endpoint, webhook destinations, and a Start / Stop control
  with live status + the `/metrics` URL. Backed by `ServerSettings`
  persistence and the `server_start` / `server_stop` / `server_status`
  Tauri IPC commands. 28 new Fluent keys (`settings-tab-server`,
  `server-*`, `otel-endpoint`, `webhook-*`, `err-server-*`) across all 18
  locales.

**Known limitation**

- The Settings → Server panel **persists and edits** the webhook
  destinations and the OpenTelemetry endpoint, but a GUI-started server
  does not yet deliver those webhooks or export those traces —
  `serve()` consumes neither (its `ServerConfig` carries no webhook / OTel
  field). Live webhook delivery (`WebhookSink::deliver`) and trace export
  (`--otel-endpoint`) remain on the CLI path; wiring them into a
  GUI-started server is the remaining Phase 48 follow-up.

---

### Phase 48 — Plugin / Scriptable Post-Copy Hooks (WASM) (guide Phase 46; sub-phases 46.1 → 46.7)

*Shipped.* Tracks the WASM plugin runtime spec'd in the build
guide as Phase 46. Re-numbered to 48 in the changelog because Phase 46
shipped as the Windows perf push and Phase 47 as the 24H2 ReFS reflink
+ IoRing scaffold; this WASM plugin work sequences after both.
Sub-phase entries keep the guide's numbering (46.1 → 46.7) so
cross-referencing stays straightforward.

**New features**

- **46.1** — New workspace crate `freally-plugin` shipping the
  public type surface for the plugin runtime: `PluginHost`,
  `PluginHandle`, `HookKind` (`BeforeJob` / `BeforeFile` /
  `AfterFile` / `AfterJob` / `OnError`), `HookCtx`, and `HookOutcome`
  (`Continue` / `SkipFile` / `AbortJob` / `Notify`), plus a
  `PluginError` enum. `HookKind` serialises as snake_case;
  `HookOutcome` uses an internally-tagged `{"kind":"…"}` JSON shape
  so the WASM ABI plugins compile against is stable before the
  engine lands. Deferred entry points (`PluginHost::load_plugin`,
  `PluginHandle::call_hook`) return `PluginError::NotImplemented`
  so 46.2 can drop in the real `wasmtime` engine without breaking
  the API. `wasmtime` is intentionally not a dep yet — it lands in
  46.2 with the first real engine instantiation. Smoke test
  `crates/freally-plugin/tests/scaffold.rs` covers the serde
  round-trips and the deferred-entry-point contract — 6/6 green.
- **46.2** — WASM engine wiring (load + dispatch happy-path).
  `PluginHost` now holds a real `wasmtime::Engine` (cranelift JIT
  + parallel compilation, default config); `load_plugin` reads
  `.wasm` (or `.wat`) bytes from disk and compiles them into a
  `wasmtime::Module`; `call_hook` dispatches via a JSON-over-
  linear-memory ABI. Plugins must export `memory`, `alloc(size:
  i32) -> i32`, and `hook(ctx_ptr: i32, ctx_len: i32) -> i64` —
  the host stamps `HookCtx::kind`, JSON-encodes the context, calls
  `alloc` for a buffer, writes the JSON, calls `hook`, unpacks the
  returned `(out_ptr << 32) | out_len`, reads the response back
  out, and decodes it as `HookOutcome`. Each `call_hook` builds a
  fresh `Store` so plugins are stateless across calls (per-
  instance state lives until 46.4). `PluginError` restructured:
  scaffold-era `Engine(String)` swapped for
  `Wasmtime(#[from] wasmtime::Error)`; new variants
  `MissingExport(&'static str)`, `OutOfBounds { ptr, len }`, and
  `PayloadTooLarge(usize)`; obsolete `NotImplemented` removed.
  Smoke `crates/freally-plugin/tests/wasm_runtime.rs` covers the
  happy-path (a 9-line WAT plugin returning `SkipFile`), invalid-
  module errors, missing files, and missing ABI exports — 4/4
  green; full crate is 8/8 green. `wasmtime = "44"` added to
  `freally-plugin/Cargo.toml`, `tempfile = "3"` to its dev-deps.
- **46.3** — Per-call sandbox budgets (CPU fuel + linear-memory
  cap) + pruned `wasmtime` feature set. New public
  `PluginConfig { fuel_per_call: u64, max_memory_bytes: usize }`
  (defaults: 1,000,000 fuel, 64 MiB) carries the budgets;
  `PluginHost::with_config(cfg)` constructor threads them
  through, `PluginHost::new()` keeps using
  `PluginConfig::default()`. Each `call_hook` builds a fresh
  `wasmtime::Store<StoreData>` carrying a `PluginLimiter`,
  installs the fuel cap via `Store::set_fuel`, and installs the
  memory limiter via `Store::limiter`. Engine calls switched to
  `*_async` variants (`Instance::new_async`,
  `TypedFunc::call_async`) so fuel exhaustion and memory
  rejection trap cooperatively. `PluginError` grew
  `FuelExhausted` (no payload — fuel exhaustion is a cliff) and
  `MemoryExceeded { wanted_bytes, max_bytes }` (so the
  diagnostic tells the operator what the plugin tried to grow
  to). `wasmtime` flipped to `default-features = false` +
  explicit feature list `["cranelift", "runtime", "wat",
  "async"]`; dropped `component-model`, `gc`, `threads`,
  `pooling-allocator`, `parallel-compilation`, `cache`,
  `addr2line`, `coredump`, `profiling`, `wmemcheck`,
  `debug-builtins` — none are needed by the post-copy-hook
  ABI and they all add build time + binary weight. Smoke
  grew two new tests
  (`fuel_exhausted_when_plugin_burns_more_than_budget` against
  a `(loop $burn (br $burn))` plugin with `fuel_per_call:
  10_000`; `memory_exceeded_when_plugin_grows_past_cap` against
  a `memory.grow` loop with `max_memory_bytes: 128 KiB`) plus
  a regression guard
  (`happy_path_still_works_with_default_sandbox_budgets`) — 7/7
  on `wasm_runtime` and 4/4 on `scaffold` = 11/11 green for the
  crate. Wall-time enforcement (the spec's 50ms-per-hook target
  via `Config::epoch_interruption` + a ticker task) deferred to
  46.4 alongside the WASI capability work since both share the
  engine + runtime lifecycle.
- **46.4** — Plugin manifest + capability gating + wall-clock
  budget. New `src/manifest.rs` carries `PluginManifest` parsed
  from `plugin.toml` (`name` non-empty, semver-shaped `version`,
  non-empty `hooks` subset of `HookKind`, optional
  `capabilities`); `PluginHost::load_plugin{,_with_grant}` reads
  the file adjacent to the loaded `.wasm`/`.wat` and surfaces
  parse errors as `PluginError::Manifest`. New `src/capability.rs`
  carries `Capability` (`ReadFs { scope }`, `WriteFs { scope }`,
  `Network`) with manifest-grammar string parser/round-trip and
  `CapabilityGrant` (`BTreeSet`-backed for O(log n) membership
  checks + deterministic iteration order; `first_missing`
  fast-path for the per-call gate). The pre-call gate in
  `PluginHandle::call_hook` consults the grant against the
  manifest's required caps *before* `wasmtime::Instance::new_async`
  runs — denied capabilities surface as
  `PluginError::CapabilityDenied { plugin, capability }` carrying
  the manifest-grammar string so the diagnostic matches what the
  user wrote in the manifest. Wall-clock enforcement also
  landed: `PluginConfig::wall_time_budget` (default 50ms) is
  applied via `wasmtime::Config::epoch_interruption(true)` plus
  a 1ms `EpochTicker` thread owned by `PluginHost` (drops →
  joins → engine epoch stops advancing); per-call
  `Store::set_epoch_deadline(ticks)` clamps to ≥1; the
  resulting `wasmtime::Trap::Interrupt` surfaces as
  `PluginError::WallTimeExceeded`. `wasmtime-wasi` wiring for
  the granted capabilities is intentionally deferred to 46.5
  alongside the sample plugins that actually import those
  functions. Smoke `crates/freally-plugin/tests/manifest.rs`
  covers the manifest round-trip + every validation rule; the
  per-crate test suite stays green.
- **46.5** — Four shipped-in-the-tree sample plugins under
  `apps/freally-ui/plugins/`: `organize-by-exif` (AfterFile,
  `read_fs:source` + `write_fs:dest`, proposes
  `<dest_root>/YYYY/MM/<basename>` from EXIF DateTaken),
  `notify-discord` (AfterJob, `network`, emits a Discord-webhook
  envelope inside `HookOutcome::Notify`), `notify-ntfy`
  (AfterJob, `network`, ntfy.sh shape with priority/header
  sanitisation against header injection), `dedup-warning`
  (AfterJob, no caps, fires when `duplicates_found >
  threshold`). Each plugin is a standalone cdylib (own
  `Cargo.toml` with empty `[workspace]`, own `plugin.toml`,
  copy-paste-able `src/abi.rs` carrying alloc / with_ctx /
  pack_outcome helpers + `src/lib.rs`) so the host workspace's
  x86_64 build never tries to compile them. Side effects flow
  via `HookOutcome::Notify { message }` envelopes the engine
  decodes — WASI preview1 imports against granted capabilities
  remain deferred (the sample plugins do not yet import
  `fd_read` / `sock_connect`). New `xtask
  build-sample-plugins` walks the plugin dirs, compiles each
  to `wasm32-unknown-unknown` release, and copies `plugin.toml`
  next to the `.wasm` so the artifact directory is
  self-contained for the host's adjacent-manifest loader. New
  `crates/freally-plugin/tests/sample_plugins.rs` (9 tests,
  skip-if-not-built so machines without the wasm32 target
  stay green) round-trips each plugin through the host runtime
  + asserts the right `HookOutcome` variant + payload shape.
  Per-crate test suite: 43/43 green (16 unit + 7 manifest +
  9 sample + 4 scaffold + 7 wasm_runtime).
- **46.6** — Settings → Plugins UI + IPC layer. New
  `apps/freally-ui/src-tauri/src/plugin_commands.rs` ships 7
  IPC commands (`plugin_list`, `plugin_enable`, `plugin_disable`,
  `plugin_install_from_file`, `plugin_install_from_url`,
  `plugin_grant_capability`, `plugin_revoke_capability`)
  backed by a per-user store at `<config_dir>/plugins/<name>/
  {plugin.toml, plugin.wasm, state.toml}` (resolved via
  `directories::ProjectDirs`, sharing the `dropstack.json` /
  `settings.toml` config-dir convention). `state.toml`
  round-trips `enabled: bool` + `granted_capabilities:
  Vec<String>`; stale grants outside the manifest are stripped
  on every read so a manifest downgrade can't leave a phantom
  permission live, and grants are gated against the manifest
  on write so the IPC layer can't smuggle a permission past
  the user. New `apps/freally-ui/src/lib/settings/
  PluginsTab.svelte` wires into `SettingsModal.svelte`
  (between Sanitize and Profiles) with: installed list +
  per-plugin enable toggle, hooks/capabilities/path metadata,
  capability grant matrix (one row per manifest-declared
  capability with a per-row toggle), Install-from-file Tauri
  dialog filtered to `.wasm`, and Install-from-URL two-phase
  flow. The URL confirmation gate is hash-pinned across two
  distinct fetches: a preview call with `expected_hash =
  None` downloads, hashes (BLAKE3 hex), parses the manifest,
  and returns `{name, version, hash, hooks, capabilities,
  installed: false}` without writing to the plugin store; a
  commit call with `expected_hash = Some(<hex from preview>)`
  re-downloads, recomputes the hash, refuses on drift, and
  copies the staged files into the plugin store. 16 new
  `plugin-*` Fluent keys in EN authoritative; MT drafts
  seeded into all 17 non-EN locales (ar, de, es, fr, hi, id,
  it, ja, ko, nl, pl, pt-BR, ru, tr, uk, vi, zh-CN) with the
  existing `# MT` trailing-comment convention. Smoke
  `tests/smoke/phase_46_plugin_ui.rs` (8 cases — install
  defaults disabled, enable/disable round-trip, grant/revoke
  + manifest gate, list ordering, reinstall preserves state,
  BLAKE3 determinism, subdir constant drift guard, 18-locale
  Fluent parity) plus 12 in-crate unit tests in
  `plugin_commands.rs` — 20/20 green. Frontend `npm run
  check` clean (0 errors, 0 warnings); `npm run build`
  produces the bundle. Filename `phase_46_plugin_ui` (no
  `patch`/`setup`/`install`/`update` substring) keeps the
  Windows test binary clear of UAC's installer-detection
  heuristic. Two new direct deps on the UI Tauri crate:
  `blake3 = "1"` (already in the workspace tree
  transitively) and `reqwest = "0.12"` with
  `default-features = false, features = ["rustls-tls"]`
  (matching what `freally-recovery` and `freally-cloud`
  already use, so the workspace resolves to one TLS stack).
- **46.7** — Wrap pass: `/review` + `/security-review` audited
  the cumulative 46.1 → 46.6 diff and closed with one
  defensive fix in `crates/freally-plugin/src/handle.rs`:
  `PluginHandle::call_hook` now clamps the plugin-returned
  `(out_ptr, out_len)` packed pair to
  `PluginConfig::max_memory_bytes` *before* the host-side
  decode `Vec` is allocated. Pre-46.7 a malicious plugin
  could return `out_len = 0xFFFFFFFF` and force the host into
  a ≈4 GiB allocation; the subsequent `wasmtime::Memory::read`
  caught the out-of-bounds read, but the pre-read
  `vec![0u8; out_len]` had already OOM-panicked the host. With
  the clamp the runtime fails with `PluginError::OutOfBounds`
  before any allocation. New regression test
  `out_len_above_memory_cap_rejected_before_allocation` in
  `crates/freally-plugin/tests/wasm_runtime.rs` pins the
  behaviour against a WAT plugin returning the pathological
  packed value; per-crate suite stays green at 8/8 on
  `wasm_runtime`. Stale 46.5/46.7 references in
  `crates/freally-plugin/src/lib.rs` + `src/capability.rs`
  docstrings updated to reflect what actually shipped (sample
  plugins emit declarative envelopes the engine forwards;
  WASI preview1 imports against capabilities are deferred for
  the post-copy-hook ABI). i18n parity audit confirmed all 16
  `plugin-*` Fluent keys live in every one of the 18 shipped
  locales (EN authoritative; 17 non-EN as `# MT` placeholders),
  and `case8_phase_46_6_fluent_keys_present_in_every_locale`
  in the IPC smoke keeps the parity guard live across the
  full 17-key set (16 plugin-* keys + the
  `settings-tab-plugins` tab label). New cumulative end-to-end
  smoke `tests/smoke/phase_46_plugin.sh` orchestrates the
  per-sub-phase tests + the IPC smoke + Tauri shell check +
  svelte-check + vite build into a single sequential green run
  (mirrors the Phase 45.7 pattern). README promoted the WASM
  plugin runtime section from "Phase 46 — in progress; 46.1
  → 46.6 shipped" to "Phase 46 — shipped, 46.1 → 46.7" and
  replaced the "Still pending: 46.7 wrap" bullet with a
  description of the defensive fix + smoke chain. Final
  commit lets full CI run (no `[skip ci]`).

**Bug fixes**

- **46.2** — Renamed the dispatch smoke test file from
  `tests/dispatch.rs` to `tests/wasm_runtime.rs`. Windows UAC
  installer detection (`EnableInstallerDetection = 1` under
  `HKLM\Software\Microsoft\Windows\CurrentVersion\Policies\System`)
  treats any PE whose name *contains* `patch` / `setup` / `install`
  / `update` / etc. as an installer and refuses to launch it
  without elevation, returning `ERROR_ELEVATION_REQUIRED` (740).
  "dis**patch**.exe" hit that heuristic; the rename fixed it
  with no other change. Documented in the Phase 46.2 standing-
  rules of the build guide so future test files steer clear.

---

### Phase 47 — Explicit reflink on 24H2+ ReFS + IoRing scaffold

**New features**

- Re-enabled the explicit reflink path on 24H2+ ReFS so we skip
  `CopyFileExW`'s slow fallback when the OS already supports block cloning.
- Added IoRing scaffolding for future async I/O on Windows 11 24H2+.

**Bug fixes**

- Reverted the size-thresholded hybrid for 24H2+ ReFS reflink — it caused a
  regression on small files where the hybrid path was slower than the
  unconditional reflink call.

---

### Phase 46 — Windows perf push

**New features**

- Topology-driven overlapped IOCP for same-volume NVMe (256 MiB threshold).
- Default-on lazy-zero skip when running elevated (uses `SetFileValidData`).
- NVMe-aware `NO_BUFFERING` threshold for plain `CopyFileExW`.

**Bug fixes**

- Reverted the NVMe-specific overlapped + `NO_BUFFERING` regressions
  introduced earlier in the phase that hurt mixed-workload throughput.

---

### Phase 45 — Named queues + drag-merge UX (45.1 → 45.7)

**New features**

- **45.1** — `QueueRegistry` backend data model: named queues keyed by
  physical-drive id, an F2-mode shared atomic, and a `VolumeProbe` trait
  abstraction.
- **45.2** — Tauri IPC layer for named queues, drag-merge, F2 mode, and tray
  destinations, with a broadcast pump forwarding registry events onto the
  Tauri event bus.
- **45.3** — `JobListTabs` UI rendering one ARIA tab per named queue plus a
  synthesised default tab, with arrow-key cycling and queue-aware job
  filtering.
- **45.4** — Drag-and-drop tab merging on the queue strip via custom MIME
  payload with accent-bordered drop targets and `aria-live` confirm hints.
- **45.5** — `F2` toggles auto-enqueue-next mode with a green tab pulse and
  footer pill while active.
- **45.6** — Pinned tray destinations with active-target drop fast path that
  skips the staging dialog and routes directly to the chosen folder.
- **45.7** — Wired runner reconciliation: `start_copy` now routes through
  `QueueRegistry` so the new queue model is the source of truth for the
  runner.

**Improvements**

- **45.7 wrap** — Locale parity audit, end-to-end smoke test for the Phase 45
  queue UX, and README section for drag-progress-merge plus named queues
  plus F2 plus tray destinations.

**Bug fixes**

- **45.1** — CI `cargo audit` drift fix adding the missing
  `--ignore RUSTSEC-2026-0097` (rand 0.8.5 `ThreadRng` advisory) to
  `.github/workflows/ci.yml` so the supply-chain gate stays accurate.
- **45.7** — Post-review hardening: IPC validation, tray race, and shared
  `JobId` counter.

---

### Phase 44 — SSD-aware whole-drive sanitize (44 → 44.4)

**New features**

- **44** — Honest SSD-aware secure-delete API surface with `SsdSanitizeMode`
  (NVMe Sanitize / OPAL Crypto Erase / ATA Secure Erase),
  `whole_drive_sanitize` async entrypoint, and per-file shred refusal on
  copy-on-write filesystems. Workspace version regressed to 0.19.84.
- **44.1** — SSD sanitize platform helpers (Linux nvme-cli/hdparm, macOS
  diskutil), CoW filesystem probe, free-space TRIM API, `SanitizeProgress`
  event variant, and Settings → Drive sanitize tab with three-confirmation
  UX gate.
- **44.2** — Tauri IPC bridge for sanitize commands, thin-LVM detection on
  Linux, sedutil-cli OPAL PSID-revert helper, and live `SanitizeTab` with
  progress events.
- **44.3** — Windows `IOCTL_STORAGE_QUERY_PROPERTY` device-info probe and
  physical-drive enumeration; Linux PSID argv-leak mitigation via
  `prctl(PR_SET_DUMPABLE, 0)`.
- **44.4** — NVMe `SANICAP` reporting on Windows, APFS crypto-erase scaffold
  on macOS, and TCG OPAL packet-encoding scaffold (gated behind
  `experimental-tcg-opal`).

---

### Phase 42 + 43 — File-copy SOTA, per-file versions, provenance, perf push

**New features**

- **42 (deep dive)** — File-copy state-of-the-art deep dive shipping 21
  items: `RtlGetVersion` probe, full `IOCTL_STORAGE_QUERY_PROPERTY` topology
  cache, pre-copy attribute probe, hardlink-set scaffolding, `CopyFile2`
  sparse path, adaptive `NO_BUFFERING` threshold, SMB compressed-traffic
  flag, topology-driven auto-overlapped tuning, ReFS reflink skip on 24H2+,
  paranoid verify mode, configurable sharing-violation retry/backoff, and
  OpenZFS 2.2 corruption warning.
- **42 (Part A)** — Perceptual-hash visual-similarity dedup via the new
  `freally-perceptual` crate using DoubleGradient image hashing folded to
  `u64`.
- **42 (Part B)** — Per-file rolling versions with retention math
  (`LastN` / `OlderThanDays` / GFS), engine snapshot-on-overwrite hook, and
  `list_versions` / `select_versions_to_prune` / `prune_versions` Tauri
  commands.
- **42 (channels)** — Tauri 2.0 `Channel<T>` infrastructure for hot-path
  progress (gap #14).
- **43 (provenance)** — Forensic chain-of-custody manifests via the new
  `freally-provenance` crate with Bao verified-streaming outboards,
  ed25519 detached signatures, and `freally provenance verify` /
  `keygen` CLI subcommands.
- **bench** — Phase 42 head-to-head harness (`scripts/bench-phase42.ps1` +
  `scripts/bench-render.ps1`): cold + warm cache, 4 workloads, 5 tools,
  multi-format reports.

**Improvements**

- **43 perf push** — Closed the cmd / RoboCopy gap on four fronts: Tokio
  runtime → `current_thread`, opt-out progress callback (CLI `--quiet`),
  reflink-probe skip on NTFS, and `NO_BUFFERING` floor raised
  256 MiB → 16 GiB; plus `filesystem_name` rewritten from PowerShell
  shell-out to direct `GetVolumeInformationW`.
- **42 perf** — Closed the Phase 43 deferral by adding
  `FILE_SKIP_COMPLETION_PORT_ON_SUCCESS` in the overlapped IOCP loop.
- **42 observability** — Tracing rollout across `freally-platform` and
  `freally-core`.
- **42 docs** — Public-API doc completeness audit + `#[warn(missing_docs)]`
  on user-facing crates; README refresh for the 15-agent fix-swarm
  completion.
- **42 unsafe-FFI** — Tightened `unsafe`-FFI invariants: `debug_assert`
  audit, SAFETY comments, and a partial cherry-pick of the `windows.rs`
  deltas.
- **42 clippy** — Workspace-wide `clippy -D warnings` cleanup.
- **42 supply chain** — `cargo-audit` triage and RUSTSEC backlog refresh;
  `Cargo.lock` hygiene + duplicate audit + lockfile minimization.
- **42 tests** — Panic-recovery and edge-case coverage for new `unsafe`
  paths; combined-paths integration smoke for sparse + `CopyFile2` + UNC +
  auto-overlapped + paranoid-verify + retry; adversarial-input regressions
  for AppleDouble overflow + ADS embedded colons + `FinderInfo` classifier
  + FNV collisions.
- **42 i18n** — Proper translations for the 6 Phase 42 keys across 17
  locales.
- **42 research** — `RESEARCH_PHASE_42.md` 270-source swarm research report
  consolidating findings across 10 specialist agents with the 21-item gap
  audit; plus PeerJS replacement plan with candidate evaluation +
  migration roadmap.
- **42 residual** — ZFS warn opt-out + i18n doc + CSP doc + dedup intent +
  presence doc + helper hardening cleanup.
- **Windows 11+ baseline** — Freally File Manager now targets Windows 11+ only
  (build 22000+) so newer features like `COPY_FILE_ENABLE_SPARSE_COPY`
  (22H2+) and Win11 24H2 native block cloning auto-engagement are usable
  without runtime gates.
- **`open_src_with_retry`** — Signature gained `retries` and
  `base_delay_ms` parameters threading through from `CopyOptions` so the
  hard-coded 3-retry / 50 ms backoff is now a runtime default.

**Bug fixes**

- **42 IOCP loop hardening** — `inline_queue` cancel drain,
  `SetFileCompletionNotificationModes` guard, and `OpCtx` generation.
- **42 `CopyFile2` ABI safety** — `HRESULT` facility check, `extern system`,
  offset asserts, and 1 GiB threshold cap.
- **42 engine resume + retry** — `AlreadyComplete` journal finalize,
  `O_NOFOLLOW` on resume, and real `errno` preserved.
- **42 crypto + audit** — Explicit finish, chain-hash non-circular,
  CSV-injection sanitizer, and constant-time compare.
- **42 cloud** — `PUT` atomicity, OAuth URL fix, keyring TOCTOU close,
  empty-secret reject.
- **42 mobile** — Pairing nonce challenge, identity-swap invalidation,
  duplicate-param reject, and stub error responses.
- **42 broker** — Per-message HMAC auth, heap-`Vec` 64 KiB cap, ack
  timeout, and `MUTEX_HANDLE` doc.
- **42 IPC** — Mobile path-validation gate, enqueue dst-`isdir`,
  empty-secret reject, and audit-flush-drain.
- **42 sync + watch** — Vector-clock recheck before delete, overflow-rescan
  canon cache, and conflict-file dedup suffix.
- **42 shred + sparse + wakelock** — Surface `sync_all` failures,
  `SsdAdvisory::Unknown`, range-entries cap, and `IOPMAssertion` log.
- **42 metadata** — ADS colon parsing, `FinderInfo` name + len classifier,
  foreign-xattr policy routing, and FNV collision fix.
- **42 topology + dropstack** — `Mutex` poison recovery, dropstack TOCTOU,
  case-insensitive dedup, and load validation.
- **42 IPC bridge** — Wired Phase 42 `TransferSettings` fields into
  `CopyOptions` and handle `ChallengeResponse` variant in the
  path-validation gate.
- **42 transfer settings** — Bridge `paranoid_verify` and
  `sharing_violation` knobs into `TransferSettings`; dedupe test fixture.
- **42 wave-1 MEDIUM deferrals** — IPC DTO bridge, `AuditSink::flush`, FTPS
  CA bundle, and hardlink-set hook.
- **42-43 post-review hardening** — 14 findings addressed across engine
  fast-paths bypass of versioning + provenance, provenance encoder priming
  on resume, `fail_if_exists` phantom-snapshot guard, path-traversal
  rejection in `verify_manifest`, `select_for_pruning` retention-hold
  compliance, `bucket_floor_monthly` calendar coverage, typed
  `JsonEventKind::ProvenanceVerifyFailed`, and `derive_rel_path`
  out-of-tree fallback.
- **42-43 re-review** — Regression and 4 hardening follow-ups.
- **fix-swarm** — 15 parallel hardening agents addressing IOCP loop,
  `CopyFile2` ABI, engine resume, crypt + audit core, cloud + OAuth +
  keyring, mobile pairing replay defence, pipe broker auth, Tauri IPC
  validation, sync engine + watcher, secure-delete + sparse + wake-lock,
  metadata / ADS / xattr, topology + dropstack, and PeerJS replacement
  evaluation.

---

### Phase 41 — Tree-diff dry-run preview

**New features**

- Animated before/after tree-diff preview engine and modal scaffold via
  `compute_tree_diff` walking source against destination and classifying
  per-file `Addition` / `Replacement` / `Skip` / `Conflict` / `Unchanged`.

**Improvements**

- Auto-engage overlapped pipeline on cross-volume large copies (≥1 GiB) via
  `try_native_copy` routing through the Phase 39 overlapped-IOCP pipeline;
  opt-out via `FREALLY_DISABLE_AUTO_OVERLAPPED=1`.

---

### Phase 40 — SMB compression + cloud-VM offload

**New features**

- **Part A** — SMB compression negotiation module and cloud-VM offload
  helper templates (cloud-init / AWS Terraform / Azure ARM / GCP Deployment
  Manager).
- **Part B** — Tauri commands for SMB compression state and cloud-VM
  offload template rendering, plus header SMB-compress badge and
  `RemotesTab` "Cloud-VM offload helper" section.

**Improvements**

- Second-instance fast-bail named-pipe broker on Windows routing
  `--enqueue` invocations from shell extensions or CLI directly into the
  running first-instance app, dropping forward overhead from ~5000 ms to
  ~110 ms.

---

### Phase 38 + Phase 39 + Phase 40 — joint post-review

**Bug fixes**

- Phase 38 → Phase 40 post-review hardening pass.

---

### Phase 39 — Robocopy-tier engine throughput + recovery web UI

**New features**

- Browser-accessible recovery UI via the new `freally-recovery` loopback
  HTTP server with bearer-token auth, jobs/files/restore routes, and
  Settings → Advanced → "Recovery web UI" controls.
- Robocopy-style overlapped I/O fast path (env-gated).
- GUI overhead batching: journal sink batches checkpoint writes to redb at
  most once per second (was 1 fsync per 50 ms); `try_skip_zero_fill` adds
  `SetFileValidData` after `set_len` when admin holds
  `SE_MANAGE_VOLUME_NAME`.

**Improvements**

- Robocopy-tier engine throughput on Windows 11 NVMe: attached
  `PlatformFastCopyHook` everywhere it was missing (CLI + UI commands +
  shell dispatch), flipped `parallel::requested_chunks` default to OFF, and
  throttled Tauri progress emits in `forward_events` from ~80/sec to
  ~8/sec.
- Research docs: `RESEARCH_PHASE_39.md` / `RESEARCH_PHASE_40.md` /
  `PERFORMANCE_TUNING.md` covering Win32 + NTFS + IoRing + DirectStorage
  research and the named-pipe broker rationale.

**Bug fixes**

- UI: Tauri `async_runtime` context for setup-hook spawns.
- CI: clippy 1.95 + env-var override for the `NO_BUFFERING` threshold.
- CI: unblock macOS clippy + Linux Tauri build (drag_and_drop + dead code).
- CI: unblock Linux + macOS builds (zbus + extern + cfg gates).

---

### Phase 38 — Destination dedup + 9 follow-ups + QA harness

**New features**

- Aggregate destination dedup with reflink → hardlink → chunk-share → copy
  fallback ladder, `DedupMode` selector, and PWA i18n via
  `RemoteCommand::GetLocale`.
- **Follow-up #1** — Closed 7 deferred phase items.
- **Follow-up #3** — Closed 5 deferred phase items + research.
- **Follow-up #4** — Security audit + correctness pass.
- **Follow-up #5** — `qa-automate` harness + Playwright §4 scaffold.
- **Follow-up #6** — VSS pipe DACL via raw `CreateNamedPipeW`.
- **Follow-up #7** — Post-handshake capability grant + VSS validators.
- **Follow-up #8** — `IVssBackupComponents` COM port (feature-gated);
  vss-com default-on + locked-file copy probe; helper bin uses COM port +
  gitignored VSS test artefacts.
- **Follow-up #9** — Filled `QualityAssuranceChecklist` sections 4-1
  through 4-11 (Playwright stubs, verify spec, secure-delete spec, sync
  spec, cloud spec, mount spec, audit spec, encryption + compression,
  CLI spec, mobile companion, phase-37 follow-up, locale sync, dedup
  ladder, power probes deferred, schedule render filled, queue-locked
  deferred); plus QA marks for §3/§5/§7/§8/§10 proven by parallel-agent
  pass and `qa-automate` + new harness.
- Playwright specs for §5 → §10 of `QualityAssuranceChecklist`.

**Bug fixes**

- **Follow-up #8** — `VSS_CTX_APP_ROLLBACK` so shadow survives create call.
- **Follow-up #8** — Strip em-dashes from VSS test fixtures.
- **Follow-up #8** — PowerShell 5.1 parser quirk on
  subexpression-inside-paren-string.
- **Follow-up #8** — `$PSScriptRoot` fallback for PowerShell 5.1.
- **qa-automate** — Clear baseline failures from `xtask qa-automate`.

---

### Phase 37 — Mobile companion (PeerJS + WebRTC)

**New features**

- Desktop-side mobile companion foundation: `freally-mobile` crate with
  pairing protocol, axum LAN pair-server, push-notification dispatch
  primitives, and `MobileSettings`.
- **Follow-up** — PeerJS WebRTC mobile companion plus phone-side PWA with
  QR install, four-emoji SAS pairing, full remote-control surface
  (pause/resume/cancel/collision-resolve/start-copy), and live job-progress
  streaming.
- **Follow-up #2** — First-launch onboarding modal, real OS wake-lock
  syscalls (Windows / macOS / Linux), `Queue::all_jobs` enumeration wired
  to mobile remote control, and native Tauri Mobile target scaffold.

---

### Phase 36 — `freally` CLI + declarative TOML jobspecs

**New features**

- `freally` CLI binary with `copy` / `move` / `sync` / `shred` /
  `verify` / `history` / `plan` / `apply` subcommands, JSON-Lines output,
  declarative TOML jobspecs, and shell completions for bash / zsh / fish /
  pwsh / elvish.

**Improvements**

- Six inherited transitive advisory exceptions documented in `deny.toml`
  (Marvin Attack on rsa 0.9, nix 0.19 OOB, mach 0.3 deprecation, registry
  1.3 archival, fuser 0.15 uninitialized memory, async-std discontinuation)
  with per-entry threat-model notes.

---

### Phase 35 — Encryption (age) + compression (zstd)

**New features**

- Destination encryption via the `age` crate (passphrase / X25519 / SSH
  recipients) plus on-the-fly zstd compression with per-extension deny
  heuristic, exposed via Settings → Transfer → Encryption + Compression.

---

### Phase 34 — Enterprise audit log export + WORM tamper-evidence

**New features**

- Enterprise audit log export via the new `freally-audit` crate with five
  wire formats (Syslog / CEF / LEEF / CSV / JSON-lines), rolling BLAKE3
  chain hash for tamper-evidence, and platform-native WORM mode.

---

### Phase 32 + Phase 33 — Cloud backend matrix + mount-as-filesystem

**New features**

- **32a** — Cloud backend matrix foundation via the new `freally-cloud`
  crate wrapping OpenDAL with `Backend` / `BackendKind` (12 variants) and
  OS-keychain credential storage.
- **32b** — Full cloud driver roster: Azure Blob / GCS / OneDrive / Google
  Drive / Dropbox / WebDAV / FTP drivers on top of the LocalFs + S3 pair,
  with a `CloudSink` trait and Remotes UI.
- **32c** — Local ↔ backend async transfer helpers with two new Tauri
  commands (`copy_local_to_backend` / `copy_backend_to_local`) resolving
  backends from registry plus keychain.
- **32d** — Engine cloud-sink branch in `copy_file` dispatching
  `CloudSink::put_blocking` on `spawn_blocking` for direct local-to-remote
  copies.
- **32e** — Chunked progress reporting in the engine cloud-sink branch so
  the UI sees live per-chunk progress during large uploads.
- **32g** — SHA-256 in verify, OAuth refresh per RFC 6749 §6, ETag /
  content-md5 fast-path with `VerifySource` tag, and SFTP encrypted-key
  passphrase unlock.
- **32h** — `VerifyAlgorithm::Md5` with server-side ETag/content-md5
  fast-path for S3/Azure, SFTP host-key pinning via OpenSSH-format
  `known_hosts`, and pooled SFTP sessions across put / get / list / stat /
  delete.
- **32i** — Dropbox PKCE OAuth flow (RFC 7636) with loopback redirect plus
  hashed `|1|salt|hmac` `known_hosts` entries for SFTP.
- **33a** — Mount-as-filesystem foundation via the new `freally-mount`
  crate with `MountTree::build` composing the three-view layout
  (by-date / by-source / by-job-id), RAII `MountHandle`, and
  `MountBackend` / `MountSession` traits.
- **33b** — Mount runner integration with `MountRegistry` keyed on
  `job_row_id`, three new IPC commands, Settings → Advanced → "Mount
  snapshots" toggle, and per-row "Mount snapshot" button in
  `HistoryDrawer`.
- **33c** — Feature-gated FUSE + WinFsp backend scaffolding with
  `default_backend()` runtime selector and `mount_backend_name` Tauri IPC.
- **33d** — Inode map layer translating `MountTree` into
  `HashMap<u64, InodeEntry>` with deterministic inode assignment for
  `lookup` / `getattr` / `readdir` / `read` in O(1).
- **33e** — `MountFileAttr` synthesizer projecting `TreeInodeMap` entries
  into platform-neutral attributes for FUSE / WinFsp callbacks.
- **33g** — FUSE trait body answering `lookup` / `getattr` / `readdir` /
  `read` from the chunk store, plus validated WinFsp install + feature
  build on Windows.
- **33h** — Streaming chunk-by-chunk FUSE read that fetches only chunks
  intersecting the requested range, plus platform-gated smoke tests for
  real FUSE / WinFsp validation.
- **33i** — WinFsp `FileSystemInterface` implementation completing the
  Windows mount path with `get_volume_info` / `get_file_info` / `read` /
  `read_directory` answering from the chunk store.

---

### Phase 31 — Power-aware copying

**New features**

- Power-aware copying via the new `freally-power` crate with `PowerEvent`
  streaming over a tokio broadcast bus, configurable per-dimension policies
  (battery / network / presentation / fullscreen / thermal), and runner
  integration that pauses or rate-caps jobs.

---

### Phase 30 — Cross-platform path translation

**New features**

- Cross-platform path translation preserving filename intent across
  Windows / macOS / Linux (Unicode NFC normalization, reserved-name
  handling, `MAX_PATH` `\\?\` auto-prefix, opt-in CRLF↔LF rewrite).

---

### Phase 29 — Spring-loaded folders + DnD polish

**New features**

- Spring-loaded folders with configurable hover delay, themed canvas drag
  thumbnails via `setDragImage`, accent-border drop highlighting, and a new
  "Drag and drop" subsection in Settings → General.

---

### Phase 28 — Tray-resident Drop Stack

**New features**

- Tray-resident Drop Stack: persistent cross-session path stack accessible
  from the system tray.

---

### Phase 27 — CDC chunk store

**New features**

- CDC chunk store (FastCDC + BLAKE3 pack files) for delta-resume + dedup.

---

### Phase 26 — Real-time mirror watcher

**New features**

- Real-time mirror watcher with edge-case handling (rename storms,
  cross-volume moves, partial-write debounce).

---

### Phase 25 — Two-way sync (vector-clock conflict detection)

**New features**

- Two-way sync with vector-clock conflict detection.

---

### Phase 24 — Security metadata preservation

**New features**

- Security metadata preservation across NTFS ADS / Mark-of-the-Web /
  xattrs / resource forks / POSIX ACLs / SELinux / file capabilities, with
  AppleDouble fallback when the destination filesystem can't hold the
  foreign metadata.

---

### Phase 23 — Sparse-file preservation

**New features**

- Sparse-file preservation via Windows `FSCTL_QUERY_ALLOCATED_RANGES` /
  `FSCTL_SET_SPARSE` and Unix `lseek SEEK_DATA` / `SEEK_HOLE` so a 100 GB
  sparse VM disk with 1 MB allocated stays 1 MB allocated at the
  destination.

---

### Phase 22 — Aggregate conflict dialog v2

**New features**

- Aggregate conflict dialog v2 opening once per job and streaming
  collisions in, with virtualized rail, thumbnails, four bulk-reach levels
  (selected / extension / glob / all), and persisted `ConflictProfile`
  rule sets.

---

### Phase 21 — Bandwidth shaping

**New features**

- Bandwidth shaping with off / fixed / rclone-style schedule modes,
  auto-throttle rules per metered/battery/cellular, header rate badge, and
  the new `freally-shape` crate exposing `Shape` / `Schedule` /
  `FreallyShapeSink`.

---

### Phase 20 — Crash/reboot resume (WAL journal)

**New features**

- Crash / reboot resume via WAL journal in the new `freally-journal` crate
  backed by redb, with `decide_resume` probe, prefix-hash mismatch
  fallback, and `ResumePromptModal` at boot.

---

### Phase 19 — Locked-file snapshot source + disk-backed enumeration

**New features**

- **19a** — Disk-backed file enumeration (TeraCopy-compatible scan
  database) via the new `freally_core::scan` module with per-job SQLite,
  optional BLAKE3 on-the-fly hashing, and `copy_tree_from_scan` reading
  from cursor instead of re-walking.
- **19b** — Filesystem-snapshot source for locked files via VSS (Windows) /
  ZFS / Btrfs / APFS dispatch in the new `freally-snapshot` crate, with
  `LockedFilePolicy { Retry / Skip / Snapshot / Ask }` and
  `freally-helper-vss` UAC helper.

---

### Phase 18 — 1.0 polish + E2E smoke

**New features**

- End-to-end smoke test seeding a 50-file tree, running `copy_tree` with
  verify, round-tripping history, and shredding the source.
- Maintainer-local docs (`USER_GUIDE` / `DEVELOPER_GUIDE` / `FAQ` /
  `RELEASE_CHECKLIST` / launch blog draft / MkDocs site).

**Improvements**

- Added `workflow_dispatch` trigger to `ci.yml`.

**Bug fixes**

- POSIX backslash test, updater sigs, CDLA allowlist.
- Silenced macOS `unused_unsafe` on objc2-app-kit calls.
- Raised `tauri-build` timeout to 45 min for cold-cache ubuntu.
- Skipped rpm bundle on ubuntu debug CI build.

---

### Phase 17 — Path-safety bar + supply-chain hardening

**New features**

- **17d (2026-06-28)** — Real cross-platform privilege escalation:
  `freally-platform::secure_pipe` DACL-restricted named pipe
  (current-user + Administrators only), helper `--pipe`/`--socket` mode
  (still forbid-unsafe + tokio-free), and a caller-side
  `elevate::elevated_retry` that spawns the helper via UAC /
  `pkexec` / `osascript` and drives the capability-gated
  `Hello → GrantCapabilities → ElevatedRetry → Shutdown` handshake.
  `retry_elevated` now escalates only on `err-permission-denied`.
  Non-elevated handshake smoke `phase_17d_spawn` (`--features
  spawn-tests`, wired into CI). `/security-review`: no ≥8 findings.
  VERIFIED LIVE 2026-06-28 via `ct_elevate_probe` (`docs/MANUAL-UAC-TEST.md`):
  Consent → `ElevatedRetryOk` (SHA-256 byte-identical copy), Cancel →
  `retry-elevated-unavailable` (~30s, no hang). macOS SUN_LEN socket-path
  fix: bind under `$XDG_RUNTIME_DIR`/`/tmp` + 0600 (the 0700 dir was dropped
  to fit macOS's ~104-byte limit; the 256-bit random basename is the moat).
- **17h** — `/security-review` pass run over the 17d+13c diff: clean.
- **17a** — Path-safety bar at every trust boundary via
  `validate_path_no_traversal` rejecting `..` / NUL / empty paths at
  engine, IPC, and CLI entry points with typed
  `CopyErrorKind::PathEscape`.

**Improvements**

- **17b** — `cargo audit` and `cargo vet` jobs on every push with audit
  `--ignore` list mirroring `deny.toml`'s ignore block, plus
  `supply-chain/config.toml` declaring trust imports for Mozilla / Google /
  Embark / Bytecode Alliance / Zcash audit feeds.
- **17c** — Symlink-race / TOCTOU hardening via `O_NOFOLLOW` on Linux/macOS
  and `FILE_FLAG_OPEN_REPARSE_POINT` on Windows, plus
  `is_no_follow_rejection` classifier and `is_within_root` jail helper.
- **17e** — IPC argument audit and canonicalisation via the new
  `ipc_safety.rs` module routing every path-typed Tauri command through
  `validate_ipc_path` / `validate_ipc_paths`, with a smoke test that trips
  the build if a new command lands without the gate.
- **17f** — Logging and content-scrubbing audit dropping fields named
  `body` / `bytes` / `chunk` / `password` / `passphrase` / `secret` /
  `token` / `api_key` before they reach the audit sink, plus sidecar
  relpath validation and `eprintln!` → `tracing::debug!` migration.
- **17g** — Binary hardening flags with `lto = "fat"`, RELRO + BIND_NOW +
  non-executable stack on Linux via `build.rs`, and existing automatic
  `/guard:cf` on MSVC plus PAC/BTI on Apple linker.

---

### Phase 16 — Free-first packaging + distribution

**New features**

- Packaging and distribution via the free-first `release.yml` GitHub
  Actions workflow producing MSI / NSIS / dmg / AppImage / deb / rpm
  artifacts on tag, plus winget / Chocolatey / Homebrew / Flatpak / AUR
  manifests and `xtask release` local mirror.

---

### Phase 15 — Auto-update

**New features**

- Auto-update via `tauri-plugin-updater` with channel-aware endpoint
  template, dependency-free pre-fetch path, "Updates" Settings tab, and
  per-version skip dismissal.

---

### Phase 14 — Enumeration filters + scheduled jobs

**New features**

- **14a** — Enumeration-time filters via `freally_core::FilterSet`
  (include/exclude globs, size + mtime ranges, hidden/system/readonly
  attribute checks) wired into `tree.rs::enumerate_streaming` and
  persisted to settings.
- **14d / 14f** — Scheduled-job render via `freally schedule --spec
  <PATH>` (schtasks / launchd / systemd) and queue-while-locked
  volume-arrival watcher.

---

### Phase 13 — Performance benchmarks

**New features**

- **13c (2026-06-28)** — First-class `CopyStrategy::ParallelChunks`
  variant + topology-gated auto-selection (RAID / SMB / iSCSI only; off
  for single NVMe/SSD by design) + `ChosenStrategy::ParallelChunks`
  telemetry, and USER-SELECTABLE via a Settings → Transfer toggle
  (`TransferSettings.force_parallel_chunks`, default off). An explicit
  selection now engages (a `force_parallel` guard bypasses the
  IoRing/overlapped/auto-overlapped early returns; **Auto unchanged**).
  Unknown/probe-failure topology → `BusType::Other` → default single-stream
  (fail-safe, tested). Off for single NVMe/SSD by design; deferred tuning
  (needs RAID hardware): Auto preferring parallel over overlapped on an
  array + a default-on path. `FREALLY_PARALLEL_CHUNKS` still force-engages
  it for benchmarking.
- Performance benchmarks (Criterion suite + `xtask bench` / `bench-vs`
  head-to-head against Robocopy / TeraCopy / FastCopy / cmd / cp / rsync /
  ditto), `BENCHMARKS.md`, and `COMPETITOR-TEST.md`.
- Streaming engine, preflight, collision picker, and i18n reactivity
  (rolled in alongside Phases 13 → 27).

---

### Phase 12 — Settings/Profiles + branded icon

**New features**

- Settings, Preferences, Profiles full six-tab preferences window
  (General / Transfer / Shell / Secure delete / Advanced / Profiles), TOML
  persistence at the OS config dir, named profile management with JSON
  export/import, branded `CT26.ico` icon, and ten new IPC commands.
- **post-12** — Global paste hotkey, clipboard watcher, error drawer, and
  Linux shell smoke.

**Improvements**

- Tracked approved `/icon/` deliverables; ignored `/icon-previews/`.

---

### Phase 11 — i18n core

**New features**

- **11a** — i18n core with 20 new keys in `locales/en/freally.ftl`, MT
  drafts plus `# MT` markers in 17 non-English locales, RTL flip wiring,
  ICU-based duration / byte / percent formatting, and `xtask i18n-lint`
  upgrades for syntax / coverage / dynamic-prefix checks.
- **11b** — Settings modal with Footer gear icon, "General" tab hosting
  the permanent Language control, and `Intl.DisplayNames`-based language
  names sorted by current-locale collation.
- **11c** — Runtime substitution smoke test running the full parse →
  substitute pipeline for every key in every locale, with RTL-flip guard.

---

### Phase 10 — Cumulative totals + sparkline

**New features**

- Cumulative totals + 30-day sparkline + reset.

---

### Phase 9 — SQLite copy history

**New features**

- SQLite copy history + History drawer.

---

### Phase 8 — Error handling + collision UI

**New features**

- Error handling + collision UI + error log.
- **Phase 8(b) follow-up** — closed the three originally-deferred
  items. Elevated retry now routes through the Phase 17d
  `freally-helper` (`retry_elevated`); the error surface is
  user-switchable between modal and drawer
  (`GeneralSettings::error_display_mode`); and the on-demand SHA-256
  quick-hash button is wired into the active `ConflictBatchModal`
  (`quick_hash_for_collision` IPC + per-side digests + an
  identical/different verdict). Adds
  `collision-modal-hash-{computing,identical,different}` to all 18
  locales. Smoke: `tests/smoke/phase_08_partials.rs` (6/6).

**Bug fixes**

- Phase 8 smoke test expectation fixed: 4 log entries, not 3.

---

### Phase 7 — Shell integration

**New features**

- **7a** — Shell-integration cross-platform plumbing.
- **Phase 7 follow-up (2026-06-28)** — closed the deferred verification
  gaps. New in-process Windows `IExplorerCommand::Invoke` test
  (`tests/smoke/phase_07b_shellext_invoke.rs`: real `IShellItemArray` →
  production `collect_paths` → vtable `Invoke` E_POINTER guard) and a
  real-runtime Linux Nautilus extension load test (`tests/smoke/nautilus/`,
  new CI job `nautilus-runtime` on ubuntu:20.04). The macOS `Services.plist`
  selectors were already asserted by `phase_07_partials`. The literal
  live-Explorer / live-Nautilus GUI round-trip stays a manual smoke
  (headless CI has no desktop session).
- **7b** — Windows COM shell extension (`IExplorerCommand`).
- **7c** — macOS Finder Sync Extension + Services menu.

**Improvements**

- IP policy: untracked strategic `.md` docs and gitignored them
  (architecture / changelog / roadmap / I18N TODO).
- Restored `docs/SECURITY.md` after the doc-untrack pass.

**Bug fixes**

- `secure-delete`: loop0 regression in `ssd::strip_partition_suffix`.
- `platform`: `strip_partition_suffix` must require digit before `'p'`
  (loop0 regression).

---

### Phase 5 + Phase 6 — GUI shell + platform fast paths

**New features**

- **Phase 5** — GUI shell via Tauri 2.x + Svelte 5 with main window /
  DataGrid / round progress, full IPC command surface (start / pause /
  resume / cancel / globals / file_icon / reveal), kebab-case event bus,
  theming, accessibility, and 58 new Fluent keys.
- **Phase 6** — Platform-specific fast paths via the new `freally-platform`
  crate with `fast_copy` dispatcher attempting reflink → OS-native
  (`CopyFileExW` / `copyfile` / `copy_file_range`) → async fallback, plus
  `CopyStrategy { Auto / AlwaysAsync / AlwaysFast / NoReflink }` and
  storage probes (`is_ssd` / `filesystem_name` / `supports_reflink` /
  `recommend_concurrency`).

**Improvements**

- License changed from MIT OR Apache-2.0 to All Rights Reserved
  (proprietary, source-visible) with workspace dependencies kept under
  their permissive licenses; `LICENSE-MIT` and `LICENSE-APACHE` removed.
- Capped `clippy-test` and `tauri-build` jobs at 30-min CI timeout.
- `QualityAssuranceChecklist.md` head-to-toe pre-release QA walkthrough
  across 10 sections (pre-flight, static analysis, test suites, security
  review, manual UI golden path, performance, cross-platform matrix, edge
  cases, i18n, packaging, release prep).
- a11y: added `tabindex` + Escape handler to dialog-role elements.

**Bug fixes**

- Tests: drop event receivers to prevent deadlock on slow CI disks.
- CI: macOS unsafe blocks, Linux unused import, cargo-deny wildcards + ARR.

---

### Phase 3 + Phase 4 — Verify + secure delete

**New features**

- **Phase 3** — Verification and checksums via the new `freally-hash`
  crate plus `CopyOptions::verify` for byte-exact destination guarantee,
  eight algorithms (CRC32 / MD5 / SHA-1 / 256 / 512 / XxHash3 / BLAKE3),
  and TeraCopy-compatible sidecar files.
- **Phase 4** — Secure deletion via the new `freally-secure-delete` crate
  with nine named overwrite strategies (Zero / Random / DoD3Pass /
  DoD7Pass / Schneier7 / Vsitr7 / Gutmann35 / Nist80088Clear /
  Nist80088Purge), pause/resume/cancel parity, and SSD advisory.

---

### Phase 2 — Folder trees + job queue

**New features**

- Folder tree operations (`copy_tree` / `move_file` / `move_tree`) with
  bounded-concurrency per-file copies, six-variant `CollisionPolicy`,
  atomic same-volume move with copy + verify + delete fallback, and
  in-memory job queue with pub/sub.

---

### Phase 1 — Core async copy engine

**New features**

- Core async copy engine via `freally-core::copy_file`: pure-Rust async
  `BufReader` / `BufWriter` loop, throttled progress events, cooperative
  pause/resume/cancel via `CopyControl`, mtime/atime/permissions
  preservation on success, and partial-destination cleanup on failure.

**Bug fixes**

- Bumped rand dev-dep to 0.9 to clear RUSTSEC-2026-0097.

---

### Phase 0 — Workspace scaffold

**New features**

- Cargo workspace scaffold with stub crates, Tauri 2.x + Svelte 5 +
  TypeScript shell, `xtask i18n-lint` for Fluent key parity across 18
  locales, `deny.toml` blocking non-permissive licenses, and GitHub
  Actions CI matrix.

**Improvements**

- Ignored Tauri 2.x transitive unmaintained advisories.
