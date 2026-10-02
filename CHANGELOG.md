# Changelog

All notable changes to **Freally File Manager** are documented here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow semantic versioning. This file was first written on 2 October 2026 from the five tagged releases and the project's commit history; the website's changelog page is rendered from it by `scripts/build-docs-site.mjs` — one history, never a second copy kept by hand.

## [Unreleased]

### Fixed

- **Pairing a phone completes.** In every release so far the desktop never connected to the broker that introduces the two devices, so pairing could not finish. The desktop now registers and accepts the phone, the pairing QR is a link a phone's camera opens directly, and the phone app is published where the install QR points.
- **Pairing no longer deadlocks.** The phone now says hello as soon as it reads the pairing link, so both screens show the four symbols to compare at the same time.
- **A paired phone stays connected.** Opening another Settings tab, or confirming the pairing itself, no longer drops the link; **Always connect to Mobile App** now announces the desktop when it starts; and a stalled attempt on the phone gives up after twenty seconds and says so.
- **The licence page in the Windows installers reads as paragraphs** instead of a column of short, widely spaced lines.

### Security

- Every npm advisory in the desktop and phone front ends is cleared — 45 in all, in build tooling rather than shipped code.

### Documentation

- **The website is rebuilt** in the Freally family's design, and it speaks all 18 of the app's languages — this changelog included. It offers no downloads.

## [1.0.0] — 2026-08-22

1.0 is a correctness release. Every feature from 0.22 is here; what changed is a review of the whole codebase, section by section, and the fixes that came out of it. Several of them could lose data without showing an error.

### Fixed

- **Copying a folder that is itself a shortcut** (a symlink or junction) copied nothing and reported success, and on the sync side it could empty the other folder. Such a folder is now refused, with the reason.
- **Cancelling a large folder copy** could hang instead of stopping.
- **Uploads to the built-in S3 server from the AWS CLI or an AWS SDK were stored damaged**, and anything over about 8 MB failed outright. Both now arrive byte for byte, multipart uploads included, and a truncated upload is refused.
- **SFTP remotes never worked**: every connection test and transfer failed with a configuration error.
- **Encryption could fall back to writing plaintext** when its key could not be prepared. The job now stops instead.
- **Read-only server mode was not fully read-only** — one kind of request could still write.
- **Two names that differ only in capitals**, such as `Photo.jpg` and `photo.jpg`, were two files to sync on Windows and macOS, where they are one, so each was copied over the other and a mirror could delete the survivor.
- **A sync pair whose database sat inside one of its own folders** treated the database as a file to sync, and could delete it mid-run.
- **The installers left out the helper** that does anything needing administrator rights, so on an installed copy every such action failed with "helper binary not found".
- **Check for updates failed every time** with "manifest url is malformed". It now reads the manifest published with each release.
- **The Updates pane showed the release notes four times**, with a link you could not click. They now appear once, and the link opens in your browser.
- **Each version installed into its own folder**, because the version was part of the product name. It now installs into one `Freally File Manager` folder, and the installer names carry the version once.
- **A resumed scan reported the wrong file total**, so progress bars were wrong.
- Signing in to a cloud provider could fail for no visible reason, a server pinned in `known_hosts` was refused whenever it offered a key type other than the first one listed, ntfy notifications arrived as raw code, phone push notifications could never be delivered, and Escape closed the wrong dialog when two were open.

### Security

- **On Linux and macOS, another program running as you could hijack the administrator prompt** and be the thing that ran as administrator once you approved it. The prompt no longer works in a way that can be swapped.
- The WebDAV server's read-only mode is now a list of what is allowed rather than of what is refused, and S3 requests are checked against a 15-minute clock window.

### Known limitations

- **Pairing a phone cannot complete** in this release; the fix is listed under Unreleased.
- **The installers carry only the app and its helper.** The right-click entries for Explorer, Finder and Linux file managers, and the `freally` command-line tool, are not included.
- **No button starts a secure delete or a copy to cloud storage yet.** The engine has both, and Settings keeps their options, but nothing in the app runs them.
- **The installers are not code-signed**, so Windows and macOS warn the first time the app is opened.

## [0.22.0] — 2026-08-19

This release covers two builds of work; 0.21.0 was never released.

### Added

- **Hash inspector**: hash any files or folders with any of the eight algorithms, check them against a pasted digest, checksum line or SFV row, or compare two files.
- **Copy-verification certificate**: any finished job as a printable HTML page, CSV or JSON, optionally signed.
- **Re-verify**: hash a source and a destination again later and report what differs, is missing, is extra or cannot be read — writing nothing.
- **Filename doctor**: finds names the destination cannot hold — reserved names, illegal characters, a trailing dot or space, names and paths too long, names that differ only in capitals — and offers safe renames.
- **File-list import**: a TXT, CSV or JSON list of paths becomes a job's sources.
- **Preflight report**: the plan as HTML, CSV or JSON before anything is written.
- **Salvage**: recover everything readable from a failing file, map the parts that cannot be read, and re-read only those parts next time.
- **One consent for a whole job's permission-refused files**, instead of one prompt per file.
- **Schedules**: run a copy on a timetable through the system's own scheduler — Task Scheduler, launchd or systemd.
- **Queue rules** that keep jobs for chosen folders together or apart, and **job priority**.
- **Favourites and recent folder pairs.**
- **Portable mode**: run from a removable drive, with settings and profiles kept beside the app.
- **Accessibility**: Escape closes every overlay, focus is always visible, motion follows the system setting, and queue changes are announced.
- **Source-stability guard**: a file rewritten while it is being copied is caught, and you choose whether to warn, copy it again or fail.
- **Launch at login** now really registers with the system.
- **End-to-end encrypted sharing**: each person keeps their own key, removals are signed, and a short code read aloud confirms that nobody substituted a key.
- **Comparisons for files that are not text**: images, Photoshop files, audio, video and PDF, with a hand-off to the program that edits them.
- **The Library can keep its repository on remote storage**, and an opt-in decision engine for two-way sync.

### Fixed

- **A one-way mirror could delete its own source** when a file was removed at the destination. Both mirror directions now restore it instead.
- **Saving anything in Settings reset the groups the dialog does not show**: pinned tray destinations, repositories, remotes, sync pairs, backup sources and conflict profiles.
- **A move could delete a source that changed while it was being copied.** It now keeps the source.
- **Salvaging a file onto itself erased it.** That is now refused.
- The title of a bug report could carry your user name and home folder, although its body was cleaned.
- Version strings in the title bar, the tray and every language still said 0.19.85.

## [0.20.0] — 2026-07-20

### Added

- **Undo**, with Ctrl+Z or from a History row: a copy is undone by sending only the files that still match to the trash, and a move is moved back. Each undo is shown before it runs.
- **Delete to Trash**, and a move that sends its source to the trash rather than deleting it.
- **Eject after a job**: flush the drive and remove it safely.
- **Keeps the computer awake** while jobs run, on by default.
- **Collision choices that look at content**: overwrite only if the content differs, or skip if identical and ask otherwise.
- **Failed-file ledger**: retry only the files that failed, or export the list as TXT, CSV or JSON.
- **Checksum files**: create `.md5`, `.sha1`, `.sha256`, `.sha512`, `.b3` and `.sfv` files, and drag one in to verify a folder.
- **A paste-time choice** between the system's copy and Freally's verified copy, and a setting to take over Explorer's copy on Windows — which needs the right-click integration the installers do not include.
- **More Freally apps**: a view-only panel of the other Freally apps.
- **A licence agreement on first launch**, which must be accepted before the app can be used.

## [0.19.85] — 2026-07-01

### Added

- **Library**: one repository for copies, syncs, versions and backups, every byte stored once, with restore, forget and reclaim space, and folders you can back up on demand.
- **CDR-0**, an open, public-domain format for the repository, and importers for restic, Borg and Kopia repositories in the `freally` command-line tool.
- **Server mode**: serve a folder over WebDAV, HTTP, S3 or SFTP from Settings → Server, read-only if you like, with sign-in and a Prometheus `/metrics` endpoint.
- **"Why is this slow?"**: a live badge names what is holding a copy back — source disk, destination disk, network, antivirus, CPU or heat — beside a throughput sparkline.
- **Retry with administrator rights**: one click re-runs a file refused for permissions through a short-lived helper, after the system's own consent prompt.
- **Power settings**: pause or limit copies on battery, on a metered or cellular network, while you present, while an app is full screen, or when the processor is throttling.
- **Quick hash** in the conflict dialog, to see whether the two files are identical.
- Parallel-chunk copying for large files can be chosen in Settings → Transfer.
- Closing the window or quitting from the tray asks before it cancels running jobs.

### Changed

- **The app is called Freally File Manager everywhere** — the window, the installers, the settings folders and the `FREALLY_` environment variables — with a new icon.

## [0.19.84] — 2026-06-27

The first public release, with installers for Windows (MSI and NSIS), macOS (DMG, Apple Silicon and Intel) and Linux (deb, rpm and AppImage), and a signed automatic updater.

### Added

- **A byte-exact, asynchronous copy engine** that uses each system's fast path and makes reflink clones where the file system can.
- **Verification** with CRC32, MD5, SHA-1, SHA-256, SHA-512, xxHash3-64, xxHash3-128 or BLAKE3.
- **Pause, resume and cancel** any job, and **resume after a crash or reboot** from a journal that checks what was already written.
- **Collision and error policies** chosen before the copy starts, and a free-space check that lets you pick what to copy when everything will not fit.
- **Two-way sync** that keeps both versions of a conflicting edit, and a live mirror that follows changes as they happen.
- **History and totals**, filters, profiles, bandwidth limits, named queues and tray destinations.
- **Sparse files, alternate data streams, extended attributes and ACLs** preserved across a copy.
- **A global paste hotkey** and an optional clipboard watcher.
- **Remotes** for cloud and network storage, an audit log in five formats, encryption and compression, chain-of-custody manifests, per-file versions, look-alike image warnings and sandboxed plugins.
- **18 languages**, with Arabic right to left.
