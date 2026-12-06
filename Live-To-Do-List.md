# Freally File Manager — Live To-Do List

What has to be proven before `v1.0.0`, and who proves it. Local only
(gitignored, `/Live-To-Do*.md`).

- **§1, at the top: what needs you.** Each row says why: your hands, a
  device, a system dialog, your eyes or your ears. These are what the
  **guided pass** walks before `v1.0.0` (roadmap 17.5m, part 6, the same
  loop as Freally Wavelyne's TASK-533A). A mode of the release app, opened
  only by a launch flag, sets up each step and performs it on the real
  window while a message box says what you should see. You watch and
  press **OK**; *Something's wrong* keeps a note and a screenshot; only a
  step a machine cannot do (a device plugged in, a system dialog, your
  hands on the keyboard) waits for you, and says so before it starts.
- **§2: what a machine can prove and has not yet.** Each becomes an app-leg
  spec. Where the leg has already found a bug, the row says so.
- **§3: what the release app has proven over CDP.** Ticked only from a real
  run of the release build (`pnpm test:e2e:app`, roadmap 17.5k), each row
  naming the spec that proved it. Nothing is ticked on a guess.

**Counts (2026-11-17, 09:05):** 84 rows. 40 need you (§1), 11 a machine can
still prove (§2), 33 proven over CDP (§3). The rows of §2 and §3 are re-ticked
after every run of the leg.

---

## ☐ §1. Needs you — the guided pass before v1.0.0

### 1a. Needs your hands: a device, a system dialog, or the machine itself

- [ ] **needs you** (2026-11-18): **the update from 1.0.x**: install 1.1.0
      over the installed app (one UAC Yes). Afterwards `C:\Program Files\Freally
      File Manager\freally-ui.exe` is gone, `freally-file-manager.exe` is there,
      the Explorer entries and Ctrl+V still reach Freally, and Freally Sourcerer's
      windows stayed open through the install (17.5s). *Why:* a real install,
      Windows' permission prompt, and your other app.
- [x] **needs you** (2026-11-17): Freally made the default copy handler
      with TeraCopy's handler registered: the question names TeraCopy and
      its DLL; **Remove it** → Windows' permission prompt (**Yes**) →
      Explorer restarts → `TeraCopy.dll` is out of Explorer and Ctrl+V goes
      to Freally. ✅ 2026-11-17: the owner clicked Yes; Explorer pass step
      1b green (`e2e/explorer/10-copy-handler.spec.ts`), and then every
      Explorer path to Freally on the drop layer: Ctrl+V in a folder and on
      the desktop, a drag, Ask with Freally and with Windows chosen, the
      right-click Paste, Ctrl+V with the app closed (8 passed, unattended).
- [ ] **needs you** (2026-11-17): Settings ▸ Shell ▸ **Windows 11's first
      right-click menu → Add**: Windows' permission prompt (**Yes**) once;
      then right-click a folder's empty space: **Paste with Freally File
      Manager** is in the first menu, not under "Show more options".
      *Why:* the same permission prompt. (Explorer pass step 5b.)
- [ ] **needs you, on a Mac** (2026-11-17): with Freally the default,
      ⌘V in Finder (a window, and the desktop) after a Finder Copy: macOS
      asks once for the Accessibility permission for "Freally File
      Manager"; after allowing it, the paste goes to Freally (asked, or at
      once as default); ⌥⌘V moves; "Finder" chosen, Finder's own copy
      shows its progress. Right-click a folder's empty space → **Paste with
      Freally File Manager**. *Why:* macOS is not on this PC; the code is
      written and type-checked for macOS (`freally-paste-catch`).
- [ ] **needs you, on Linux (X11)** (2026-11-17): with Freally the
      default, Ctrl+V in Nautilus / Nemo / Thunar / Dolphin / the desktop
      after a Copy there: the paste goes to Freally (the chooser asks where
      when the window shows no path); Ctrl+V anywhere else (a terminal, an
      editor) works as before; "your file manager" chosen, Nautilus's own
      progress shows (KDE: kioclient's). Right-click a folder's empty space
      → **Paste with Freally File Manager** in Nautilus, Dolphin, Thunar,
      Nemo. *Why:* no Linux desktop on this PC. ✅ Proven headless
      (2026-11-17, Xvfb in a Linux container,
      `crates/freally-paste-catch/tests/x11_catch.rs`): Ctrl+V in a window
      named like Nautilus is caught with its title's folder as the
      destination; in a terminal it passes on and the terminal gets it.
      ✅ And end to end on Ubuntu 24.04 in Docker (2026-11-17,
      `docker/linux-e2e/nautilus_e2e.py`, 9 passed): the Nautilus
      extension loads with Nautilus 46's 4.0 API and its Paste with Freally
      copies through Freally; Ctrl+V in Nemo is caught and copied by
      Freally, Nemo pasting nothing; Ctrl+V in Nautilus is caught and handed
      to Freally. **Still yours on a real desktop:** Nautilus's own
      right-click menu shows the entry (GTK 4's menu does not open on the
      virtual screen), and Thunar / Dolphin.
- [ ] **needs you, on Linux (Wayland)** (2026-11-17): the Paste with
      Freally entries work; Ctrl+V stays the file manager's (Wayland lets
      no app watch another's keys). *Why:* no Wayland desktop here.

- [ ] **needs you**: drag a folder from Explorer onto the window; the
      staging dialog opens with it. *Why:* a real drag from Explorer (the
      leg sends the app's own `drop-received` event instead).
- [ ] **needs you**: Add files, Add folders, Import list, Pick destination,
      Export CSV, Certificate, Salvage and Re-verify each open Windows' own
      picker, and what you pick is what the app uses. *Why:* Windows'
      picker is a system dialog (the leg answers the picker's request
      instead of showing it).
- [ ] **needs you**: on a fresh profile, **Decline & Quit** closes the app
      without writing acceptance, and the next start asks again. *Why:* it
      ends the app the leg drives.
- [ ] **needs you**: a job's menu → **Delete source to Trash** moves the
      source to the Recycle Bin after the confirmation, and a `delete`
      history row appears; with "Send moved source files to Trash" on, a
      move's source goes to the trash only after the copy verifies
      (FFM-M03). *Why:* it fills your Recycle Bin.
- [ ] **needs you**: **Undo of a copy** (Ctrl+Z after a verified copy):
      the preview lists every file as Ready, confirm, and the copies land
      in the Recycle Bin, restorable, with an `undo-copy` history row; a
      file changed first reads "Changed — skipped" and survives (FFM-M02).
      *Why:* it fills your Recycle Bin. (Undo of a move is §2.)
- [ ] **needs you, with a USB drive**: a real multi-GB copy and verify to
      the drive, then remove it safely.
- [ ] **needs you, with a USB drive**: a job's menu → **Eject destination
      volume** ejects it; with a file open on the drive, the toast says
      "still in use" (FFM-M04).
- [ ] **needs you, with a USB stick**: portable mode. Copy the app folder
      to the stick with `freally-portable.txt` beside the exe, launch:
      Settings → General shows the portable banner naming
      `<stick>\FreallyData`, which holds `settings.toml`,
      `settings-profiles/`, the history and the journal; launch at login is
      disabled with the portable reason; Shell → context menu is refused.
      Re-plug as another drive letter: settings and favorites still load
      (FFM-M21).
- [ ] **needs you, with a spare drive**: Settings → **Whole-drive secure
      sanitize**, and the free-space **TRIM**. *Why:* it overwrites a real
      drive.
- [ ] **needs you, with a scratched disc or a failing drive**: Footer →
      **Salvage** recovers the readable majority instead of aborting; the
      destination is the source's length; `<dest>.freally-salvage.json`
      lists the bad ranges; the history row reads **salvaged**; a re-run
      re-reads only the gaps (FFM-M15). (A healthy file is §3.)
- [ ] **needs you**: History → **Elevate all** on a job with several
      unreadable files: the confirmation lists those exact paths, **one**
      UAC prompt for the whole batch, the files land; with audit logging
      on, one `ElevationGranted` record then the per-file records; cancel
      the prompt and every row reports `retry-elevated-unavailable`
      (FFM-M16). *Why:* UAC is yours to answer.
- [ ] **needs you**: the error prompt's **Retry with elevated
      permissions**, and the steps of `docs/MANUAL-UAC-TEST.md`. *Why:* UAC.
- [ ] **needs you**: copy a file another program holds open (an Outlook
      PST or similar): the snapshot (VSS) path engages. *Why:* VSS asks for
      Administrator (UAC).
- [ ] **needs you**: Settings → **Start Freally at login**: the Run entry
      ends `--start-minimized`; sign out and back in, and the app is in the
      tray with no window; turn it off and the entry is gone; delete the
      entry by hand and the toggle reads OFF (FFM-M24). *Why:* it writes
      your machine's login items and needs a sign-in.
- [ ] **needs you**: Settings → **Schedules** on Windows: a task under
      the **Freally** folder in `taskschd.msc` with the `--enqueue` action
      and "run as soon as possible after a missed start"; at its time the
      app launches and queues the job; delete it behind the app's back and
      the row reads "Missing from the system scheduler"; remove it in the
      app and it is gone (FFM-M17). *Why:* a real task in your machine's
      Task Scheduler, and a wait for its trigger.
- [ ] **needs you, on a Mac and on Linux**: the same schedule as a
      LaunchAgent (with the "always runs a missed schedule at wake" note)
      and as a `systemd --user` timer with `Persistent=true` (FFM-M17).
- [ ] **needs you**: **install** the NSIS build, then with the app
      **closed**: right-click a file in Explorer → "Copy with Freally File
      Manager" opens the app and asks where; copy two files in Explorer,
      right-click the **desktop** (and a folder's empty space, and a folder)
      → "Paste with Freally File Manager" opens the app with the chooser on
      that folder (Freally or System copy; "Always do this" remembered in
      Settings → Shell → Pastes from Explorer); a **Cut** pastes as a move.
      Then **right-drag** files onto a folder: "Copy here / Move here with
      Freally File Manager" beside Windows' own; uninstall removes every
      entry. *Why:* Explorer's own menus, a real install. (The paste
      command run as Explorer runs it, the cut, "always", the empty
      clipboard and the closed-app start are proven over CDP:
      `48-explorer.spec.ts`, `relaunch/05-paste-cold.spec.ts`; the
      right-drag menu by `crates/freally-shellext/tests/right_drag.rs`.)
- [ ] **needs you**: the **default copy handler** (Freally takes over
      Explorer's own Ctrl+V and left-drag copies): not built yet, roadmap
      17.5x. *Why:* Explorer's own keys.
- [ ] **needs you**: the **paste chooser** from the global hotkey: System
      copy, Freally copy, replace older, More options…, and once with a cut
      (FFM-M01). *Why:* a global hotkey pressed outside the app.
- [ ] **needs you**: Explorer → **Hash with Freally File Manager** opens the
      inspector on that file's SHA-256; with the context menu off the entry
      is gone (FFM-M09). *Why:* Explorer's own menu.
- [ ] **needs you**: the **tray** menu, the **clipboard watcher** (copy
      files in Explorer and the app offers them), and the pinned tray
      destinations. *Why:* the tray and your clipboard.
- [ ] **needs you, with a second machine**: two-way sync on a real **SMB**
      pair, a conflict made on both sides and resolved.
- [ ] **needs you, with a second device**: the **server** (WebDAV, SFTP)
      reached from another device, with auth. (Loopback is §2.) ⚠ Since
      2026-12-05 S3 serves this computer only, with no password (the
      owner's choice): its row is below.
- [ ] **needs you**: the **S3 server** from a real client on this PC: the
      AWS command line with `--no-sign-request`, or rclone, lists, puts,
      gets and deletes against the release build's server; a request with
      an `Origin` header is refused. *Why:* a real S3 client installed
      (the owner's rule *Every workaround battle-tested*).
- [ ] **needs you**: one real **cloud** round trip with verify, on a
      backend that is offered (OneDrive, Google Drive, Dropbox or Azure
      Blob), with your own app ID or key. *Why:* an account and its keys.
      S3, R2, B2 and Google Cloud Storage are held (the owner's choice,
      2026-12-05): Settings ▸ Remotes shows them as not available.
- [ ] **needs your decision** (2026-11-18): **mount** the latest snapshot
      (WinFsp), read files, unmount cleanly. *Why:* the shipped build has
      no mount backend compiled in (installing WinFsp alone would not
      help), so Mount is now offered only where one exists
      (`@history.mount`). Ship the WinFsp backend, or leave Mount out?
      Roadmap 17.5m part 3.
- [ ] **needs you, with your phone**: **mobile pairing**: the QR pairs,
      a job is driven from the phone, the wake-lock holds. *Why:* your
      phone, and the pairing goes through the public PeerJS broker. Since
      2026-12-05 it is direct only (the owner's choice): also try the phone
      on its mobile data, off the PC's Wi-Fi: it connects directly, or says
      the network blocks a direct connection; never relayed.
- [ ] **needs you**: **auto-update**: install the previous release, publish
      `latest.json`, update in the app, the new version launches with its
      signature verified. *Why:* a published release.
- [ ] **needs you**: **drive queues** on the repo's `T:` VHDX: copies to
      `C:` and `T:` make two tabs; a group holding both makes one tab, run
      one after the other; removing it gives two again (FFM-M18). *Why:*
      the VHDX mounted.
- [ ] **needs you**: the **filename doctor** on a real cross-filesystem
      copy: a folder made on Linux or WSL holding `CON.txt`, `a?b.txt`,
      `report.`, `Readme.md` + `README.md` and a 300-character name, copied
      to an NTFS/exFAT stick; the doctor lists all five, renames on Apply,
      and the copy then runs clean (FFM-M12). *Why:* names Windows cannot
      make, and a stick.
- [ ] **needs you, on Linux**: a checksum sidecar from the job menu passes
      `sha256sum -c` (FFM-M08). (The sidecar itself is §3.)
- [ ] **needs you**: the **accessibility** sweep. Tab through the whole
      window with no mouse; Escape closes every drawer and modal from a
      control outside its body; OS reduce motion stops every transition;
      high contrast thickens the focus rings; a screen reader hears the
      running, done and failed counts once per change; the Tab pass again
      in Arabic (FFM-M22). *Why:* OS settings and a screen reader.
- [ ] **needs you**: the **CSP in the installed app**, from the installer
      (MSI and NSIS) on a clean profile: no Content-Security-Policy line in
      the console of a first run. (The leg proves the built exe, §3.)

### 1b. Needs you watching

- [ ] **needs you watching** (2026-12-05): **the copy chain** (17.5aj): with
      Freally the copier, copy three folders in Explorer and paste each into
      a different folder, quickly. Three small panels hang edge to edge from
      the top right, one width; dragging any panel's bar moves all three;
      Expand on one shows it in the full window with its files, and Back to
      the chain puts it in its place; each clean copy says Done and leaves,
      the chain closing up (3, 2, 1, 0); a copy with a problem stays, marked,
      until you close it. No intro plays for any of them. The leg's
      `@window.copy-chain` drives the same with `--paste` launches; *Why:*
      Explorer's own three pastes, and how it looks and feels, are yours to judge.
- [ ] **needs you watching** (2026-11-18): **the rendered keys and switches**
      (17.5c): the header's Add files / Add folders / Import list, the Settings
      bar and the drop dialog's Start are the hardware set's key, pressing down
      and back; every on/off setting is the rendered switch, its knob sliding
      to the right when on. Pictures: `look samples\hardware-*`. *Why:* a look,
      yours to keep or change.
- [ ] **needs you watching** (2026-11-18): **the intro** on a plain start: the
      copy inside the icon, the beat, the hand-over to the window; then
      Settings ▸ General ▸ Skip the splash screen keeps it away. *Why:* a look
      and a sound. (The leg's intro pass photographs it and proves the skip.)
- [ ] **needs you watching**: When done → **Shut down PC / Log off /
      Sleep** acts when a job ends. *Why:* it acts on the machine (the leg
      only picks each choice and reads it back, §3).
- [ ] **needs you watching**: a job's menu → **Show source / destination
      in folder** opens Explorer on the right folder. *Why:* it opens a
      window on your desktop.
- [ ] **needs you watching**: the **title bar** is dark in the dark theme,
      in the app's own ground, drawing no title; light in the light theme
      (17.5f). *Why:* a look.
- [ ] **needs you watching**: **sleep is held** through a long copy on a
      machine set to sleep after a minute, and released after; off in
      Settings → Power, the copy no longer holds it; two copies hold it
      until both end (FFM-M05). *Why:* the machine sleeping.
- [ ] **needs you watching**: **dialog blur**: with OS "reduce
      transparency" on, dialogs dim with no blur; off, the background
      blurs and the top dialog stays crisp (also the Restore browser over
      the Library). *Why:* an OS setting and a look.
- [ ] **needs you watching**: the **18 locales** on the installed app:
      Arabic lays out right to left, Chinese, Japanese and Korean wrap
      cleanly in the licence gate. *Why:* a look.
- [ ] **needs you watching**: a **certificate** saved as HTML opens with
      the network off, fully styled, and prints to PDF cleanly (FFM-M10).
      *Why:* a look and the print dialog.

### 1c. Needs you listening

- [ ] **needs you listening**: the **interface sounds**: a modal opening
      and closing, a drawer showing and hiding, each as long as its move;
      Settings → Interface sounds turns them off (17.5e). *Why:* only ears
      judge a sound. (The leg proves the sounds load and the timing, §3.)

---

## ☐ §2. A machine can prove these — not yet driven over CDP

Found by the leg and fixed in the source, waiting for the next release build
(runs of 08:03 and 08:47):

- [ ] **Resume after a crash**: the app killed outright mid-copy, started
      again on the same profile, picks the copy up on its own and lands it
      whole. ⚠ **Bug found** by the leg's new restart pass: the resumed copy
      landed one folder too deep (`dest\Slow\Slow`). Fixed in the source
      (the resume list now carries the folder to copy into).
      `98-relaunch-prepare.spec.ts`, `relaunch/10-restart.spec.ts`
      `@relaunch.resume`
      ⚠ **Changed 2026-12-05, the owner's choice (*"Design around now"*):** a
      copy onto the drive the app keeps its data on keeps no resume record, so
      it no longer starts again by itself: History says *Interrupted*, and its
      re-run from there skips what landed and finishes it. The spec proves
      that now; a copy onto another drive still resumes by itself.
- [ ] **The Library**: a repository made, backed up twice, every Live
      action, snapshots edited, pinned, compared, restored, replicated,
      pruned, forgotten. ⚠ **Bugs found:** the Library didn't show a
      repository just made (fixed), and its Overview didn't show a backup
      just made (fixed in the source). `47-library.spec.ts`
      `@library.backup`
- [ ] **The bandwidth badge opens Settings on Network**, the power badge
      on Power, the phone onboarding's "pair now" on Mobile. ⚠ **Bug
      found:** each opened Settings on whatever tab was open last. Fixed in
      the source. `26-job-menu.spec.ts` `@job.menu`
- [ ] **The settings sweep under the new bar**: every control, not saved
      before Apply, saved by Apply. A race in the spec's own Apply step, fixed.
      `50-settings.spec.ts` `@settings.sweep`, `@settings.language`

No spec yet:

- [ ] **Certificate** as CSV and JSON, and **signed**: a key from
      `freally provenance keygen`, the `.sig` verifies, and fails once one
      byte of the report changes (FFM-M10).
- [ ] **Failed list** as TXT and JSON (FFM-M07), and that list imported
      back with Import list (its header row not taken for a path), with
      and without "Preserve folder structure" (FFM-M13).
- [ ] **Headless file list**: `freally --enqueue copy --files-from list.txt
      --destination … --relative-to …` (FFM-M13).
- [ ] **Prioritize on a live queue** (FFM-M19): sibling running jobs pause,
      a job paused by hand stays paused, Stop prioritizing resumes only the
      boost-paused ones, and there is no "Run next" item.
- [ ] **The source-stability guard** (FFM-M23): a file being appended to
      while it copies is marked "Source changed during copy" with Warn,
      fails with Fail, copies once more with Recopy.
- [ ] **Drive queues** (FFM-M18) on two folders of this machine: a group
      made in Settings → Drive queues puts them in one tab.
- [ ] **The bridge commands no spec drives yet** (`check-app-coverage`'s
      holes, about 185): the Drop Stack window, plugins, collaboration,
      the merge tools, queue merge/move/pin, remotes, scanning, recovery,
      and the rest, closed feature by feature (roadmap 17.5k).

---

## ✅ §3. Proven over CDP on the release app

Release builds of 2026-11-17: 05:31 (the full leg at 05:33 and the re-run at
05:41 passed all 36 features then on the list), then 08:03 and 08:47 (rows
marked *08:47*, the run of 08:47: 52 of 57 green, the rest in §2). Specs are
in `apps/freally-ui/e2e/app/`; every test ran under THE GUARD (any console
error, uncaught exception, unhandled rejection, failed bridge call, error
toast, unanswered OS dialog or recorded crash fails it).

- [x] **The licence gate on a first run**: read to the end, I Agree, the
      app opens. `licence.spec.ts` `@shell.licence`
- [x] **The licence, once accepted, is not asked again** after the app is
      killed and started again. *08:47.* `relaunch/10-restart.spec.ts`
      `@relaunch.licence`
- [x] **No CSP violation** in the release window, in any test of the leg
      (a blocked resource is a console error, and the guard fails on one);
      every Settings tab renders; a copy runs end to end. The guard
      (`fixtures.ts`), `50-settings.spec.ts` `@settings.tabs`,
      `20-copy.spec.ts` `@copy.drop`
- [x] **When done**: every choice kept, and the run goes on with Keep
      open. `10-when-done.spec.ts` `@shell.when-done`
- [x] **Copy**: a dropped folder, a picked destination, every byte and
      every folder (the empty one too) where it should be.
      `20-copy.spec.ts` `@copy.drop`
- [x] **Move**: a dropped folder lands whole and leaves its source.
      `21-move.spec.ts` `@copy.move`
- [x] **Add files / Add folders** stage what was picked; Cancel stages
      nothing. `25-header.spec.ts` `@header.add`
- [x] **Import list** (FFM-M13): a TXT list's files copied with their
      folders, "3 file(s) found, 1 missing", the missing one named.
      `25-header.spec.ts` `@header.import-list`
- [x] **Pause all, Resume all, Cancel all** on a running job; nothing
      copies while paused. `25-header.spec.ts` `@header.queue`
- [x] **A job's menu**: Pause, Resume to the end, Prioritize and Stop
      prioritizing, Cancel a paused job (FFM-M19, in part).
      `26-job-menu.spec.ts` `@job.menu`
- [x] **Checksums** beside a finished copy (FFM-M08, the sidecar made),
      and Remove from queue. `26-job-menu.spec.ts` `@job.checksums`
- [x] **A checksum file dropped back on the window** (FFM-M08): written as
      `sha256sum` writes one, it verifies "3 OK"; one file changed in place
      and one deleted, it names "Mismatch" and "Missing". *08:47.*
      `39-sidecar.spec.ts` `@copy.sidecar-verify`
- [x] **The activity list**: every order sorts, the fold folds, Clear
      empties it. `27-activity.spec.ts` `@activity.list`
- [x] **History**: every job a row with its numbers; the kind and status
      filters and the search; a job's details list its files; Export CSV;
      a copy's certificate as HTML (FFM-M10, unsigned); Re-verify finds no
      drift (FFM-M11). `30-history.spec.ts` `@history.list`
      `@history.search` `@history.details` `@history.export`
      `@history.certificate` `@history.reverify`
- [x] **Undo of a move** (FFM-M02): Ctrl+Z offers the newest job first
      ("3 of 3"), Cancel touches nothing, History → Undo puts every file
      back. *08:47.* `35-history-actions.spec.ts` `@history.undo`
- [x] **History → Re-run** copies the source again where it went the first
      time. *08:47.* `35-history-actions.spec.ts` `@history.rerun`
- [x] **History → Purge > 30 days** keeps today's jobs, and **Clear all**
      asks twice. `90-history-clear.spec.ts` `@history.clear`
- [x] **Export plan** before a copy (FFM-M14), then **the conflict
      dialog**: overwrite, skip, keep both, a rule for an extension, all
      remaining, the quick hash ("Different"), the rules saved as a conflict
      profile; and closing it with files still pending skips them and the
      copy ends. *08:47.* `36-conflicts.spec.ts` `@copy.conflicts`
      `@copy.conflicts-close`
- [x] **A file it cannot read** (FFM-M07): the prompt (Retry asks again,
      Skip moves on), the rest of the tree copied, the Error log exported
      as CSV and text then cleared, History's Export failed (CSV) names the
      file, Elevate all's list read (answered No, no UAC), and Retry failed
      puts it at its exact path once readable. `37-failures.spec.ts`
      `@copy.failures`
- [x] **Collisions by content** (FFM-M06): "Overwrite only if content
      differs" leaves identical files untouched (their old times kept) and
      replaces only the changed one; "Skip if identical, else ask" asks
      about the changed one only. *08:47.* `38-content-collisions.spec.ts`
      `@copy.content-collisions`
- [x] **Totals**: the run's jobs counted, the 30 days and the kinds drawn.
      `40-footer-tools.spec.ts` `@footer.totals`
- [x] **The hash inspector** (FFM-M09): a file's digest; a pasted digest
      "Identical", one character off "Different"; two copies of a file "The
      two files are identical", two different files "differ"; a folder, a
      row per file; an invalid digest refused. *08:47.*
      `40-footer-tools.spec.ts` `@footer.hash`
- [x] **Re-verify** from the footer: 24 match, 0 differ, 0 missing, 0 extra;
      and **drift named** (FFM-M11): edited and truncated files "Differs",
      a deleted one "Missing at destination", a stray "Only at
      destination", the destination untouched. *08:47.*
      `40-footer-tools.spec.ts` `@footer.reaudit` `@footer.reaudit-drift`
- [x] **Salvage** of a healthy file: complete, byte for byte (FFM-M15).
      `40-footer-tools.spec.ts` `@footer.salvage`
- [x] **The drawers**: the Error log, Sync, the Library and its tabs, More
      Freally apps, the Task center, each opened and closed.
      `45-drawers.spec.ts` `@footer.error-log` `@footer.sync`
      `@footer.library` `@footer.more-apps`, `40-footer-tools.spec.ts`
      `@footer.tasks`
- [x] **Two-way sync**: a pair added (its left folder picked, every mode
      offered), run until both sides hold the same files, the **live
      mirror** carrying a new file across on its own, stopped, the pair
      removed with the folders untouched. `46-sync.spec.ts` `@sync.pair`
- [x] **A repository's access keys**: a key added, a recovery key made, the
      passphrase changed, a key revoked. *08:47.* `47-library.spec.ts`
      `@library.keys`
- [x] **Settings: Restore Defaults, OK, Cancel, Apply**: nothing saved until
      Apply or OK; Cancel and Escape put a change back (the theme shown
      while choosing too); Apply saves and stays open, OK saves and closes;
      Restore Defaults fills the open tab as an unsaved change. *08:47.*
      `50-settings.spec.ts` `@settings.bar`
- [x] **Settings → Favorites** (FFM-M20): a copy's pair remembered under
      Recent pairs, made a favorite (every kind offered), removed. *08:47.*
      `55-settings-flows.spec.ts` `@settings.favorites`
- [x] **Settings → Server** on loopback: started, serves its folder and
      `/metrics`, refuses a write when read-only, stopped. *08:47.*
      `55-settings-flows.spec.ts` `@settings.server`
- [x] **Settings → Profiles** saved, exported, loaded, imported (named at
      the page's prompt) and deleted; **the audit log** takes a test write
      and verifies its chain; **Reset to defaults** asks first (No changes
      nothing) and then resets. `55-settings-flows.spec.ts`
      `@settings.profiles` `@settings.audit` `@settings.reset`
- [x] **The look in the release window**: the fleet cursor, the toggles'
      four looks, the fleet display's drawings, a drawer's timing and its
      sounds loading, the caption following the theme, a job's rendered
      lamp. `60-look.spec.ts` `@look.cursor` `@look.toggles`
      `@look.display` `@look.sounds` `@look.caption` `@look.hardware`
- [x] **Many files**: 2 000 small files above the floor of 400 files/s
      (1 415 on the 05:31 build; 1 006 at 08:47, beside two other sessions'
      builds), every one a history row. `70-bench.spec.ts`
      `@bench.many-files`

---

## Earlier: the mocked browser suite (2026-08-02), for the record

Before the app leg existed, the browser suite (`apps/freally-ui/e2e/`, the
interface over a mocked bridge in system Chrome) ran once: 117 tests, 47
passed, 18 failed, 52 skipped. It proves what the interface renders, not
what the release app does, so none of its rows tick anything above. Its 18
failures shared one cause: Settings stuck on "Loading settings…" when one of
`SettingsModal.refresh()`'s three probes rejected (`Promise.all`). The
release app's Settings opens on every run of the leg (`@settings.tabs`); the
`Promise.all` fragility itself is a §2-style question for the RC mark's
review.
