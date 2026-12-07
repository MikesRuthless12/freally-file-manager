# Changelog

All notable changes to Freally File Manager, newest first. Every version here is built and tagged; there are no downloads on this site yet.


## [Unreleased]

### Changed: a move into a folder that's already there (the owner's choice, 2026-12-07)

- **Moving a folder into one that's already there leaves the source folders it emptied.** Every file still moves, and a notice tells you where the emptied folders are, so you can delete them when you no longer need them. A method that also deletes them is patented (US 8,694,550). Moving a folder anywhere else is unchanged.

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

- **Settings no longer loses a change made just as it opens.** Settings showed its last copy of your settings at once when reopened, and its fresh read, landing a moment later, put back anything changed meanwhile. It now shows *Loading* until the read lands.
- **A job cut short by a crash or a reboot no longer stays Running in History for good.** At the next start it is marked *Interrupted*, and running it again from History skips the files already copied whole.
- **Settings ▸ Accessibility reaches every window.** Text size, colour vision, high contrast and reduced motion applied to the main window only; the copy chain's panels, the paste chooser and the drop stack now follow them too.

### Licence

- **AGPL-3.0-only from 2026-12-04, with a closed-source commercial licence on request**
  (freallyproducts@gmail.com). It stays free for everyone, forever. Versions published before
  this keep the licence they were published with.
- The licence agreement is shown once more at the next start, since its wording changed.

## [1.1.0] — 2026-11-18 — The new window, and Explorer's copies

Freally File Manager has a new main window, takes over Explorer's copies when you ask it to, and every setting and button in it now does what it says. Before this release, every part of the app was traced from its button to the code behind it, and what was missing was finished or taken out.

### Added

- **A new main window.** Past jobs in a column on the left; the job in hand on the right, with its files, its destination, its options, its figures and its log, each in a tab. A compact view shows a job and the files in flight, and the window can run one job at a time, the next waiting its turn.
- **Explorer's copies.** Freally File Manager can answer Explorer's paste and drag: ask each time, or always copy with Freally. It has its own entries in the right-click menu, Windows 11's first menu included, and can be set up the same way on macOS and Linux.
- **Its own intro.** A short animated opening with its own music. It can be skipped in Settings → General once it has played.
- **Chain of custody.** A copy can write a signed list of every file and its checksum beside the destination, with your own signing key and, if you like, a timestamp from a timestamping service, so anyone can check later that nothing changed.
- **Compare two versions.** When a copy or a sync finds a clash between two images, sound files, videos, PDFs or Photoshop files, Compare shows them side by side: an image blended or its changes lit, two waveforms, a clip's length and frames, a document's pages, a Photoshop file's layers.
- **Conflict profiles.** Rules saved from the conflict dialog can now be chosen in Settings → Transfer, so every new job answers clashes by them, and deleted there.
- **Sync.** A running pass shows how many of its files are done, and can be paused and resumed. A conflict can be settled from its list: keep the left, keep the right, or keep both. The three-tree conflict engine can be chosen.
- **Team files.** Seal a file so everyone on your team can open it, or open one sealed for you, from Settings → Collaboration.
- **The recovery page.** The page that shows your copy history in a browser, for when the window cannot open, can now be turned on in Settings → Server, with its address and a new token on request.
- **Cloud files.** Send a file to a cloud remote, or fetch one from it, by its name there, from Settings → Remotes.
- **Library.** A backup source can be edited.
- **Settings.** Restore Defaults, OK, Apply and Cancel: nothing is saved until Apply or OK, and Cancel or Escape puts everything back.
- **A notice when a job ends.** With the window behind others, Windows shows when a copy finishes or fails (Settings → Shell → Notify on job completion).
- **Access lists.** Preserve ACLs (Settings → Transfer) now gives a copy its file's own Windows permissions.
- **The family look.** Keys and switches drawn from the Freally hardware set, the Freally cursor, interface sounds, and charts drawn with one pen across the app.

### Changed

- **The program's name.** It is now `freally-file-manager.exe`. An update from 1.0 replaces the old program.
- **Speed.** Measured against Robocopy, it copies about 1.6 times as fast on every tree we tried.
- **The folder scan** that nothing in the window could start was taken out.
- **Taken out, because they did nothing:** Settings → Secure delete (no file was ever shredded; its two safety switches moved to Transfer), Library → Versions (no version was ever recorded), a favorite's Shortcut (never registered as a key), and the recovery page's Download and Restore (they could not find or restore anything; the page shows your copy history).

### Fixed

- **After a crash.** Files a crashed run left half written are copied again, never skipped as already there.
- **Bandwidth cap.** A cap now holds for every copy, the fastest path included.
- **Moves.** A move on the same drive reports every file it moved, so Undo and History see them.
- **A move never deletes what it did not move.** A move to another drive used to delete the whole source after copying, including files skipped at a clash or that failed: they were lost. Now only files really moved leave their source, the job's own clash and error choices answer each file, and a folder can be moved into one that already exists (merged).
- **One file is asked about too.** Copying or moving a single file onto one already there replaced it without asking; now it follows your choice (skip, keep both, ask, replace).
- **The tray menu** speaks your language.
- **Console windows.** Nothing the app starts on Windows flashes a console window.
- **Mount.** Mount is offered only where it works. Before, it said "mounted" while nothing appeared.
- **Prune now** shows what it will remove and asks first. It used to prune on one press.
- **Large files.** Comparing, sealing or opening a very large file no longer tries to read it whole into memory; past 256 MB those actions say so instead.
- **Security.** A timestamp answer is read only up to its limit; a conflict's kept copy, if it is a link, is never put back in place; a path with a quote can no longer add its own arguments to Explorer; the elevated helper's start-up is safe from quotes PowerShell reads in names; the libraries with known advisories were updated.
- **Screen readers.** The window's name is read correctly from the first moment.
- **A cancelled job no longer holds the queue.** Cancelling a job while it was asking about a clash or an error left it waiting forever, and every copy after it waited behind it.
- **Sync never writes through a link.** A folder on one side that is a link or junction out of the pair is refused, never written or deleted through.
- **A sync of many small files** no longer waits for the disk after each one: a pass over 4,500 small files took 18 seconds instead of 30.
- **Settings that did nothing now work:** Log level, Single running instance, History retention and the history's database path.
- **A folder into itself.** Copying or moving a folder into one of its own folders is refused before anything is written; it used to copy into its own copy without end.
- **Resuming after a crash reads the source again.** A file changed since the crash is copied again whole, never finished from its old start and its new end.
- **Sync stops when asked.** A pass cancelled or paused while it reads its folders stops there; it used to read every file first.
- **A read or write error in a large copy** (a drive unplugged, a bad sector) ends the copy with that error; it could crash the app.
- **The bandwidth cap, changed during a copy,** reaches that copy within a second; a read already waiting kept the old rate to its end.
- **Backups.** Changing a repository’s passphrase or keys can no longer leave it unopenable if the app stops halfway, and importing another tool’s backup refuses a damaged index instead of running out of memory.
- **The cloud offload template** (Settings → Remotes) is made for your remotes; it showed an error instead.
- **The Drop Stack window** speaks your language; it showed its messages’ internal names.
- **Paths too long for Windows.** A copy into a folder past Windows’ old 260-character limit works; it failed with “The system cannot find the path specified”. Settings → Transfer chooses what happens to a path too long for Windows’ other programs (kept long, its file name shortened to fit, or the file skipped with why) and turns Windows’ own long paths on (Windows asks once).
- **Verify after copy shows in the progress.** With it on, the bar is the copy and the verify as two halves, the running job says each one’s percent, and the time left counts both; a verify used to start the bar again at 0 %, and in a folder it made the bar jump.
- **Freally stays your copier after a restart.** Windows’ start-up entry and Explorer’s link to the copy handler now name the installed app; a copy of Freally run from elsewhere could take them, and once it was gone Windows copied again.
- **Open and Save dialogs** no longer risk a crash after showing Freally’s right-click entries: the menu’s library stays loaded while the program runs.
- **Clear empties the activity list for good**; rows of a just-finished copy could keep arriving.
- **Settings’ switches line up**, one line per tab.
- **Faster with many small files.** A folder of 10,000 small files copies about a fifth faster: the copier asks Windows less about each file.
- **An open window no longer slows your copies.** The window kept drawing while idle, and every copy on the PC ran slower while it was open; it now draws only what changes, and the wordmark stands still.

## [1.0.0] — 2026-08-22 — The correctness release

Every feature from 0.22.0 is here. What changed is a full review of the code, section by section, and the fixes that came out of it. Several of them could lose data without ever showing an error.

### Fixed

- **Shortcut folders.** Copying a folder that is itself a shortcut (a symbolic link or a junction) copied nothing and reported success, and in sync the same flaw could empty the other side. Such a folder is now refused, with the reason.
- **Cancelling.** Cancelling a large folder copy could hang instead of stopping. A copy can now be cancelled at any point.
- **The S3 server.** Files uploaded by the AWS command line or an AWS library were stored damaged, and uploads larger than about 8 MB failed outright. Both now arrive byte for byte, and a cut-off upload is refused instead of stored.
- **Sync databases.** A sync pair whose database sat inside one of its own folders treated that database as a file to sync, and could delete it in the middle of a run.
- **SFTP.** SFTP remotes never connected: every connection test failed, whatever the settings. They connect now.
- **Encryption.** Encryption could fall back to writing plain files when its key could not be prepared. It now stops the job instead.
- **Read-only server.** One kind of request could still write to a server set to read-only. None can now.
- **Progress.** A resumed scan reported the wrong number of files, so progress bars were wrong in both directions.
- **Cloud sign-in.** Signing in to a cloud account could fail for no visible reason, and abandoning a sign-in leaked a thread each time.
- **Known hosts.** An SFTP server pinned in a `known_hosts` file was refused whenever it offered any key type but the first one listed, which is most of the time.
- **Notifications.** ntfy notifications arrived as raw code instead of the message.
- **Dialogs.** Escape closed the wrong dialog when two were open, and a few Settings panels were laid out wrongly.
- **The administrator prompt (security).** On Linux and macOS, another program running as you could swap in its own connection while the password prompt was open, and be the one running as administrator once you approved. The prompt can no longer be taken over that way.
- **Capital letters.** On Windows and macOS, `Photo.jpg` and `photo.jpg` are one file, but sync treated them as two, copied each over the other, and could then delete the survivor. They are one file again.
- **Network drives.** Serving a folder that lives on a network drive no longer lets one slow response hold up every other request.
- **The helper.** The installers left out the small helper that does anything needing administrator rights, so on an installed copy those actions failed, such as retrying a copy refused for permissions or changing the right-click menu. The helper now ships beside the app.
- **Check for updates.** It failed every time, on every system. It now reads the list of updates published with each release.
- **Release notes.** The Updates pane repeated the changelog link four times and showed it as dead text. The notes now appear once, with a link that opens in your browser.
- **Documentation** that promised behaviour the code did not have was corrected.

## [0.22.0] — 2026-08-19 — Hashing, reports, scheduling and portability

### Added

- **Hash inspector.** Hash any files or folders with any of the eight algorithms, paste a checksum to compare against, or compare two files. On Windows it is also in the right-click menu.
- **Copy reports.** Export any finished job as a printable HTML report, CSV or JSON, with every file's checksum, size and status, and sign it with your own key if you like, so anyone can check it without Freally File Manager.
- **Re-verify.** Compare a folder with its copy again, months later, without writing a byte: what matches, what differs, what is missing and what was added.
- **Filename doctor.** Before a copy, find names the destination cannot hold, such as reserved names, characters it does not allow, trailing dots and spaces, paths that are too long and names that differ only in capital letters, and rename them.
- **Copy from a list.** Import a list of paths from a TXT, CSV or JSON file as the files to copy, flat or keeping their folders.
- **Plan reports.** Export what a copy will add, replace, skip or find in conflict, before a single byte moves.
- **Salvage.** Copy what can still be read of a file on a failing drive, fill the unreadable spots with zeros, keep a map of the gaps, and retry only the gaps later.
- **One prompt for many files.** When many files were refused for permissions, approve one list and retry them all through a single administrator prompt.
- **Schedules.** Create, edit and remove entries in your system's own scheduler (Task Scheduler, launchd or systemd), with the next run time shown and no administrator rights needed.
- **Drive queues.** Correct the drive detection when it is wrong: make folders share one queue, or split them apart, with a number of workers for each.
- **Prioritize.** Pause the other running jobs while one finishes, then resume exactly those.
- **Favourites.** Bookmark sources, destinations and source-to-destination pairs, and keep a recent pair as a favourite in one click.
- **Portable mode.** `--portable`, or a marker file beside the app, keeps settings and profiles beside it. History, the resume journal and saved cloud passwords still stay on the computer, and Settings says so.
- **Accessibility.** Escape closes the topmost dialog from anywhere, reduced motion is honoured everywhere, focus is always visible, and a screen reader hears the running, done and failed counts.
- **Source-stability guard.** A file that changes while it is being copied is flagged, copied again once, or failed, as you choose.
- **Start at login.** Start minimized to the tray, so the right-click menu, the paste shortcut and schedules work from the moment you sign in.

### Fixed

- **Settings could discard your data.** Saving Settings reset pinned tray destinations, repositories, cloud accounts, sync pairs and more to their defaults. Every group now survives a save, and a test makes sure of it.

## [0.20.0] — 2026-07-20 — Safety nets

### Added

- **Undo.** Ctrl+Z, or Undo on a history row, shows what reversing the newest copy or move will touch, then does it. Copied files go to the Recycle Bin or Trash, and only if they still match what was copied.
- **Delete to the Recycle Bin or Trash**, and an option to send a moved file's original there instead of deleting it.
- **Retry failed.** Copy again only the files that failed in a job, or export their list.
- **Two new choices for existing files.** Overwrite only if the content differs, or skip if identical and ask otherwise.
- **Eject.** Safely remove the drive a job wrote to.
- **No sleep while copying.** The computer stays awake while any job runs.
- **Checksum files.** Make `.md5`, `.sha1`, `.sha256`, `.sha512`, `.b3` or `.sfv` files for a whole folder, and drop one on the window to check every file it lists.
- **Take over Windows' copy.** Optionally route Explorer's own copy and paste through Freally File Manager, with a one-click way back. Every paste offers a plain system copy or a verified one.
- **Licence agreement.** It is shown the first time the app opens.

## [0.19.85] — 2026-07-01 — The Library and backup tools

### Added

- **The Library.** One timeline of every snapshot, with how much is stored against how much it represents: back up chosen folders, and restore any snapshot to wherever you choose.
- **Compressed, compacted storage.** Snapshots can be compressed, and maintenance reclaims and compacts the space nothing uses any more, with every long task shown in Tasks.
- **Compare and reports.** Compare two snapshots, and see statistics and charts of the repository.
- **Repository keys.** Several passwords for one repository, and a recovery key.
- **Replicate.** Copy a repository to a second place, sending only what the other side lacks.
- **Other backup tools.** Bring in a restic, Borg or Kopia repository with `freally migrate`, and write one back out with `freally export`.

### Fixed

- Fifteen problems found in a full review, including ways a backup could lose data without saying so.

## [0.19.84] — 2026-06-27 — The first release

- **Byte-exact copy and move** through each system's fastest path, with instant clones on file systems that support them, and folders of any size streamed without filling memory.
- **Verify after copy** with eight checksums, from CRC32 and xxHash3 to SHA-256 and BLAKE3.
- **Pause, resume and cancel** any job, choose what happens to files that already exist, and retry a file refused for permissions with administrator rights.
- **Resume after a crash or a reboot** from a journal of each copy's progress.
- **History and totals**: every job recorded, filtered, exported as CSV and run again with one click.
- **Filters**: include and exclude patterns, sizes, dates and file attributes.
- **Two-way sync** with conflict detection, mirror and contribute modes, and a live mirror that syncs every saved change.
- **Speed limits**, fixed or on a schedule.
- **Nothing quietly lost**: sparse files, alternate data streams, extended attributes and the downloaded-from-the-internet mark are kept, and a locked file on Windows can be copied from a snapshot.
- **Your desktop**: right-click menus on Windows, macOS and Linux, a paste shortcut that works from anywhere, and a tray icon.
- **A file server** over WebDAV, HTTP, an S3-compatible API or SFTP, with `freally serve` for computers without a screen.
- **The `freally` command line**, with JSON-lines output, documented exit codes, and jobs you can plan before running them.
- **Why is it slow?** A badge names what is holding a copy back.
- **18 languages**, Arabic right to left.
