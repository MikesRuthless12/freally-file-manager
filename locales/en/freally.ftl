app-name = Freally File Manager v1.1.0
window-title = Freally File Manager v1.1.0
shred-ssd-advisory = Warning: this target lives on an SSD. Multi-pass overwrites do not reliably sanitize flash memory because wear-leveling and over-provisioning move data out from under the logical block address. For solid-state media, prefer ATA SECURE ERASE, NVMe Format with Secure Erase, or full-disk encryption with a discarded key.

# Global aggregate states (header pill)
state-idle = Idle
state-copying = Copying
state-verifying = Verifying
job-copying-percent = Copying { $percent }
job-verifying-percent = Verifying { $percent }
job-items-from = { $count } items from { $folder }
state-paused = Paused
state-error = Error

# Per-job states (row badge)
state-pending = Queued
state-running = Running
state-cancelled = Cancelled
state-succeeded = Done
state-failed = Failed

# Actions
action-pause = Pause
action-resume = Resume
action-cancel = Cancel
action-pause-all = Pause all jobs
action-resume-all = Resume all jobs
action-cancel-all = Cancel all jobs
action-close = Close
action-reveal = Show in folder
action-add-files = Add files
action-add-folders = Add folders

# Phase 13d — activity feed
activity-title = Activity
activity-follow = Auto-scroll
activity-show-label = Show
activity-show-all = All items
activity-follow-hint = Keep the file being copied in view
activity-clear = Clear activity list
activity-empty = No file activity yet.
activity-after-done = When done:
activity-keep-open = Keep app open
activity-close-app = Close app
activity-shutdown = Shut down PC
activity-logoff = Log off
activity-sleep = Sleep

# Phase 14 — preflight free-space dialog
preflight-block-title = Not enough space on the destination
preflight-warn-title = Low space on the destination
preflight-unknown-title = Couldn't determine free space
preflight-unknown-body = The source is too large to size up quickly or the destination volume didn't respond. You can continue; the engine's space guard will stop the copy cleanly if it runs out of room.
preflight-required = Required
preflight-free = Free
preflight-reserve = Reserve
preflight-shortfall = Shortfall
preflight-continue = Continue anyway
preflight-pick-subset = Pick which to copy…
collision-modal-overwrite-older = Overwrite older only

# Phase 14e — subset picker
subset-title = Pick which sources to copy
subset-subtitle = The full selection doesn't fit on the destination. Tick the items you want to copy; the rest stay behind.
subset-loading = Measuring sizes…
subset-too-large = too large to count
subset-budget = Available
subset-remaining = Remaining
subset-confirm = Copy selection
history-rerun-hint = Rerun this copy — re-scans every file in the source tree
history-clear-all = Clear all
history-clear-all-confirm = Click again to confirm
history-clear-all-hint = Delete every history row. Requires a second click to confirm.
toast-history-cleared = History cleared ({ $count } rows removed)

# Phase 15 — source-list ordering in the drop staging dialog
drop-dialog-sort-label = Order:
sort-custom = Custom
sort-name-asc = Name A → Z (files first)
sort-name-desc = Name Z → A (files first)
sort-size-asc = Size smallest first (files first)
sort-size-desc = Size largest first (files first)
sort-reorder = Reorder
sort-move-top = Move to top
sort-move-up = Move up
sort-move-down = Move down
sort-move-bottom = Move to bottom

# Phase 16 — sort preset names for the Activity list (shorter
# wording than the DropStagingDialog variants; the Activity list
# is files-only so the "(files first)" suffix isn't relevant).
sort-name-asc-simple = Name A → Z
sort-name-desc-simple = Name Z → A
sort-size-asc-simple = Size smallest first
sort-size-desc-simple = Size largest first
activity-sort-locked = Sorting is disabled while a copy is running. Pause or wait for it to finish, then change the order.

# Phase 17 — collision-policy picker in the DropStagingDialog
drop-dialog-collision-label = If a file already exists:
collision-policy-keep-both = Keep both (rename new copy to _2, _3, …)
collision-policy-skip = Skip the new copy
collision-policy-overwrite = Overwrite the existing file
collision-policy-overwrite-if-newer = Overwrite only if newer
collision-policy-prompt = Ask every time

# Phase 18 — progress labels on the DropStagingDialog Start button
drop-dialog-busy-checking = Checking free space…
drop-dialog-busy-enumerating = Counting files…
drop-dialog-busy-starting = Starting copy…
toast-enumeration-deferred = Source tree is large — skipping up-front file list; rows will appear as the engine works through them.

# Context menu (per-row right-click)
menu-pause = Pause
menu-resume = Resume
menu-cancel = Cancel
menu-remove = Remove from queue
menu-reveal-source = Show source in folder
menu-reveal-destination = Show destination in folder

# Header / toolbar
header-eta-label = Estimated time remaining
header-toolbar-label = Global controls

# Footer
footer-queued = active jobs
footer-total-bytes = in flight
footer-errors = errors
footer-history = History

# Empty state
empty-title = Drop files or folders to copy
empty-hint = Drag items onto the window. We'll ask for a destination, then queue one job per source.
empty-region-label = Job list

# Details drawer
details-drawer-label = Job details
details-source = Source
details-destination = Destination
details-state = State
details-bytes = Bytes
details-files = Files
details-speed = Speed
details-eta = ETA
details-error = Error

# Drop dialog
drop-dialog-title = Transfer dropped items
drop-dialog-subtitle = { $count } item(s) ready to transfer. Pick a destination folder to begin.
drop-dialog-mode = Operation
drop-dialog-copy = Copy
drop-dialog-move = Move
drop-dialog-pick-destination = Pick destination
drop-dialog-change-destination = Change destination
drop-dialog-start-copy = Start copying
drop-dialog-start-move = Start moving

# ETA placeholders
eta-calculating = calculating…
eta-unknown = unknown

# Toast messages
toast-job-done = Transfer completed
toast-copy-queued = Copy queued
toast-move-queued = Move queued
toast-error-resolved = Error resolved
toast-collision-resolved = Collision resolved
toast-elevated-unavailable = Elevated retry lands in Phase 17 — not available yet
toast-clipboard-files-detected = Files on clipboard — press your paste shortcut to copy via Freally File Manager
toast-clipboard-no-files = Clipboard has no files to paste
toast-error-log-exported = Error log exported

# Error modal (Phase 8)
error-modal-title = A transfer failed
error-modal-retry = Retry
error-modal-retry-elevated = Retry with elevated permissions
error-modal-skip = Skip
error-modal-skip-all-kind = Skip all errors of this kind
error-modal-abort = Abort all
error-modal-path-label = Path
error-modal-code-label = Code
error-drawer-pending-count = More errors waiting
error-drawer-toggle = Collapse or expand

# Error-kind labels (Phase 8). Source of truth — engine maps each
# `CopyErrorKind` to one of these keys via `localized_key()`.
err-not-found = File not found
err-permission-denied = Permission denied
err-disk-full = Destination disk is full
err-interrupted = Operation interrupted
err-verify-failed = Post-copy verification failed
err-path-escape = Path rejected — contains parent-directory (..) segments or illegal bytes
err-path-too-long = Path too long for Windows (over 259 characters)
err-path-invalid-encoding = Path rejected — string contains invalid UTF-8 / replacement characters
err-helper-invalid-json = Privileged helper received malformed JSON; ignoring this request
err-helper-grant-out-of-band = GrantCapabilities must be handled by the helper run-loop, not the stateless handler
err-helper-root-proof = The privileged helper could not prove it runs as root, so it was not used
err-randomness-unavailable = OS random-number generator failed; cannot mint a session id
err-sparseness-mismatch = Sparse layout could not be preserved on destination
err-io-other = Unknown I/O error

# Collision modal (Phase 8)
collision-modal-title = File already exists
collision-modal-overwrite = Overwrite
collision-modal-overwrite-if-newer = Overwrite if newer
collision-modal-skip = Skip
collision-modal-keep-both = Keep both
collision-modal-rename = Rename…
collision-modal-apply-to-all = Apply to all
collision-modal-source = Source
collision-modal-destination = Destination
collision-modal-size = Size
collision-modal-modified = Modified
collision-modal-hash-check = Quick hash (SHA-256)
collision-modal-hash-computing = Hashing…
collision-modal-hash-identical = Identical
collision-modal-hash-different = Different
collision-modal-rename-placeholder = New filename
collision-modal-confirm-rename = Rename

# Error log drawer (Phase 8)
error-log-title = Error log
error-log-empty = No errors logged
error-log-export-csv = Export CSV
error-log-export-txt = Export text
error-log-clear = Clear log
error-log-col-time = Time
error-log-col-job = Job
error-log-col-path = Path
error-log-col-code = Code
error-log-col-message = Message
error-log-col-resolution = Resolution

# History drawer (Phase 9)
history-title = History
history-empty = No jobs recorded yet
history-unavailable = Copy history isn't available. The app couldn't open the SQLite store at startup.
history-filter-any = any
history-filter-kind = Kind
history-filter-status = Status
history-filter-text = Search
history-refresh = Refresh
history-export-csv = Export CSV
history-purge-30 = Purge > 30 days
history-rerun = Re-run
history-detail-open = Details
history-detail-title = Job details
history-detail-empty = No items recorded
history-col-date = Date
history-col-kind = Kind
history-col-src = Source
history-col-dst = Destination
history-col-files = Files
history-col-size = Size
history-col-status = Status
history-col-duration = Duration
history-col-error = Error
toast-history-exported = History exported
toast-history-rerun-queued = Re-run queued

# Totals drawer (Phase 10)
footer-totals = Totals
totals-title = Totals
totals-loading = Loading totals…
totals-card-bytes = Total bytes copied
totals-card-files = Files
totals-card-jobs = Jobs
totals-card-avg-rate = Average throughput
totals-errors = errors
totals-spark-title = Last 30 days
totals-window-bytes = Copied
totals-window-busiest = Busiest day
totals-kinds-title = By kind
totals-saved-title = Time saved (estimated)
totals-saved-note = Estimated vs a baseline file-manager copy of the same workload.
totals-reset = Reset statistics
totals-reset-confirm = This deletes every stored job and item. Continue?
totals-reset-confirm-yes = Yes, reset
toast-totals-reset = Statistics reset

# Phase 11a — i18n core: surface remaining user-visible strings so
# every string on a main-window screen flows through Fluent.

# Header language switcher (temporary placement — folds into
# Settings → General in Phase 12).
header-language-label = Language
header-language-title = Change language

# Job-kind labels. History filter, Totals breakdown, and history
# rows all map wire-format `kind` strings to these labels.
kind-copy = Copy
kind-move = Move
kind-delete = Delete
kind-secure-delete = Secure delete
kind-verify = Verify

# History status labels. Distinct from `state-*` because the
# history wire format uses plain `running`/`succeeded`/... rather
# than the live `JobState` enum the queue exposes.
status-running = Running
status-succeeded = Succeeded
status-failed = Failed
status-cancelled = Cancelled
# Per-item status (not job-level): `ok` / `skipped` are only
# reachable from the history detail view.
status-ok = OK
status-skipped = Skipped

# History drawer: search field placeholder + purge toast.
history-search-placeholder = /path
toast-history-purged = Purged { $count } jobs older than 30 days

# User-facing command-layer validation errors. The Rust side
# returns these keys when input is missing; the toast layer looks
# them up rather than showing the raw English.
err-source-required = At least one source path is required.
err-destination-empty = Destination path is empty.
err-source-empty = Source path is empty.

# Localised duration formatting for the Totals drawer and ETA
# fields. `{ $ms }`, `{ $s }`, `{ $m }`, `{ $h }` are integer
# placeables — the formatter passes pre-computed values in.
duration-lt-1s = < 1s
duration-ms = { $ms } ms
duration-seconds = { $s }s
duration-minutes-seconds = { $m }m { $s }s
duration-hours-minutes = { $h }h { $m }m
duration-zero = 0s

# Rate unit. Appended to a formatted byte size. Some languages
# render this with a leading space ("Ko/s"); keep it translatable
# even though the SI-derived "/s" is near-universal.
rate-unit-per-second = { $size }/s

# Phase 11b — Settings modal skeleton. Phase 12 expanded this into a
# full six-tab preferences window; the `settings-phase-12-hint` key
# is retired in favour of `settings-tab-profiles` + concrete labels.
settings-title = Settings
settings-tab-general = General
settings-tab-appearance = Appearance
settings-section-language = Language
settings-phase-12-hint = More settings (theme, transfer defaults, verify algorithm, profiles) arrive in Phase 12.

# Phase 12 — full Settings window keys. Grouped by tab so the
# human-review pass can pick one section at a time. Every field
# label and every option label that the user will actually read
# has its own key; dynamic wire values (enum discriminants like
# "auto" / "prefer") stay untranslated on the wire.

settings-loading = Loading settings…
settings-tab-transfer = Transfer
settings-tab-filters = Filters
settings-tab-shell = Shell
settings-tab-advanced = Advanced
settings-tab-updater = Updates
settings-tab-profiles = Profiles

# Opt-in anonymous bug reporting (Havoc standard)
settings-tab-bugreport = Report a bug

# Phase 51 — end-to-end encrypted collaboration
settings-tab-collab = Collaboration
collab-intro = Files you share are encrypted so only the people listed here can open them. Each person keeps their own key; there is no shared password.
collab-forward-only = Removing someone changes who can open files encrypted from then on. It cannot take back files they could already read.
collab-members = People
collab-none = No one has been added yet.
collab-label = Name
collab-recipient = Their public key
collab-add = Add
collab-remove = Remove
collab-remove-confirm = Remove { $name }? They keep any file they could already open; files sealed from now on leave them out.
collab-generate = Generate a key for someone
collab-identity-once = Copy this now — it is shown only once, and is the only way to open shared files:
collab-files-heading = Team files
collab-files-hint = Seal a file so every member can open it, or open one sealed for you with the secret you were given.
collab-encrypt-file = Encrypt a file for the team…
collab-your-secret = Your identity secret
collab-decrypt-file = Decrypt a file…
toast-collab-encrypted = File encrypted for the team
toast-collab-decrypted = File decrypted
collab-sas-label = Verification code
collab-sas-hint = Read this code aloud to the other person. If your codes match, you each hold the other's real key.

# Phase 53 — optional decoded video frames (user-supplied ffmpeg)
merge-heading = Video previews
merge-compare-title = Compare the two versions
merge-compare-open = Compare
merge-compare-reading = Reading both versions…
merge-compare-none = There is no preview for this kind of file.
merge-compare-existing = Already there
merge-compare-incoming = Arriving
merge-compare-file = The file now
merge-compare-kept = The copy kept beside it
merge-image-blend = Blend
merge-image-changes = Changes
merge-image-stats = { $changed } of the pixels changed ({ $width } × { $height }).
merge-psd-same = No layer changed.
merge-psd-added = Added
merge-psd-removed = Removed
merge-psd-repainted = Repainted
merge-psd-visibility-changed = Shown or hidden
merge-psd-undecodable = Could not be compared
merge-audio-wave = { $side }: its waveform, { $seconds } long
merge-audio-same = The samples are identical.
merge-audio-differs = They differ: { $delta } apart in length, { $loudness } apart in loudness on average.
merge-video-reencode = Same length and size, different bytes: most likely re-encoded.
merge-video-differs = Their lengths differ by { $delta }.
merge-video-ffmpeg-off = Turn on video previews in Settings → Collaboration to see their frames.
merge-pdf-pages = Pages: { $delta }
merge-pdf-resized = Pages resized: { $pages }
merge-pdf-rotated = Pages rotated: { $pages }
merge-ffmpeg-hint = Freally can show frames from a video when comparing versions. That needs ffmpeg, which is not included — install it yourself and Freally will use it. Everything else works without it.
merge-ffmpeg-enable = Use ffmpeg for video frames
merge-ffmpeg-path = ffmpeg location (leave empty to search PATH)
merge-ffmpeg-found = Found
merge-ffmpeg-missing = ffmpeg was not found. Video comparison still works, it just shows length, size and track details instead of pictures.
merge-ffmpeg-disabled = Video frames are turned off. Turn on ffmpeg in Settings to compare pictures.

collab-revoked = Removed
collab-no-roster = There is no list of people yet. Add someone before sharing files.
collab-admin-key-corrupt = The stored administrator key could not be read. It may be damaged.

bugreport-intro = Reports are anonymous and never sent automatically. You choose what to send and press Send yourself — there is no server we run.
bugreport-picture-ready = A picture of this window is on your clipboard. Once the issue or the email is open, press Ctrl+V (Cmd+V on a Mac) in its text to add it.
bugreport-pending = A crash report from a previous run is waiting.
bugreport-description-label = What happened?
bugreport-include-crash = Include the crash report
bugreport-preview-label = Show exactly what will be sent
bugreport-send-github = Open a GitHub issue
bugreport-send-gmail = Open Gmail
bugreport-send-email = Open my email app
bugreport-dismiss-crash = Discard the crash report
bugreport-simulate = Simulate a crash report


# General tab additions
settings-section-theme = Theme
settings-interface-sounds = Interface sounds
settings-interface-sounds-volume = Interface sound volume
settings-theme-auto = Auto
settings-theme-light = Light
settings-theme-dark = Dark
settings-start-with-os = Launch on system startup
settings-single-instance = Single running instance
settings-minimize-to-tray = Minimize to tray on close
settings-error-display-mode = Error prompt style
settings-error-display-modal = Modal (blocks the app)
settings-error-display-drawer = Drawer (non-blocking)
settings-error-display-mode-hint = Modal stops the queue until you decide. Drawer keeps the queue moving and lets you triage errors in the corner.
settings-paste-shortcut = Paste files via global shortcut
settings-paste-shortcut-combo = Shortcut combo
settings-paste-shortcut-hint = Press this combo anywhere on your system to paste files copied from Explorer / Finder / Files via Freally File Manager. CmdOrCtrl resolves to Cmd on macOS, Ctrl on Windows / Linux.
settings-clipboard-watcher = Watch clipboard for copied files
settings-clipboard-watcher-hint = Show a toast when file URLs appear on the clipboard, hinting you can paste via Freally File Manager. Polls every 500 ms while enabled.

# Transfer tab
settings-buffer-size = Buffer size
settings-verify = Verify after copy
settings-verify-off = Off
settings-concurrency = Concurrency
settings-concurrency-auto = Auto
settings-reflink = Reflink / fast paths
settings-reflink-prefer = Prefer
settings-reflink-avoid = Avoid reflink
settings-reflink-disabled = Always use async engine
settings-fsync-on-close = Sync to disk on close (slower, safer)
settings-preserve-timestamps = Preserve timestamps
settings-preserve-permissions = Preserve permissions
settings-preserve-acls = Preserve ACLs
settings-preserve-sparseness = Preserve sparse files
settings-preserve-sparseness-hint = Copy only the allocated extents of sparse files (VM disks, database files) so the destination stays the same on-disk size as the source.
settings-force-parallel-chunks = Parallel multi-chunk copy (RAID / arrays only)
settings-force-parallel-chunks-hint = Splits each large copy into concurrent chunks. Helps only striped/RAID/network destinations; it SLOWS a single SSD/NVMe (-25% to -76%). Leave off unless your destination is a multi-disk array.

# Shell tab
settings-context-menu = Enable shell context menu entries
settings-intercept-copy = Intercept default copy handler (Windows)
settings-intercept-copy-hint = When on, Explorer's Ctrl+C / Ctrl+V and drag-copy route through Freally File Manager.
settings-intercept-copy-unsupported = Copy interception is only available on Windows.
settings-intercept-copy-needs-menu = Enable context-menu integration first — the copy handler must be registered before interception can take over.
settings-revert-copy-handler = Revert to Windows copy handler
settings-notify-completion = Notify on job completion
notice-job-done-title = Transfer completed
notice-job-done-body = { $name }: { $files } file(s), { $size }
notice-job-failed-title = Transfer failed
notice-job-failed-body = { $name }: { $error }


# Advanced tab
settings-log-level = Log level
settings-applies-next-start = Takes effect the next time the app starts.
settings-log-off = Off
settings-telemetry = Telemetry
settings-telemetry-never = Never — no phone-home at any log level
settings-error-policy = Default error policy
settings-error-policy-ask = Ask
settings-error-policy-skip = Skip
settings-error-policy-retry = Retry with backoff
settings-error-policy-abort = Abort on first failure
settings-history-retention = History retention (days)
settings-history-retention-hint = 0 = keep forever. Any other value auto-purges older jobs on startup.
settings-database-path = Database path
settings-database-path-default = (default — OS data directory)
settings-reset-all = Reset to defaults
settings-ok = OK
settings-apply = Apply
settings-restore-defaults = Restore Defaults
settings-unsaved-changes = unsaved changes
settings-reset-confirm = Reset every preference to its default? Profiles are unaffected.

# Profiles tab
settings-profiles-hint = Save the current settings under a name; load it later to flip back without touching individual knobs.
settings-profile-name-placeholder = Profile name
settings-profile-save = Save
settings-profile-import = Import…
settings-profile-load = Load
settings-profile-export = Export…
settings-profile-delete = Delete
settings-profile-empty = No profiles saved yet.
settings-profile-import-prompt = Name for the imported profile:

# Toasts driven by Phase 12 profile actions
toast-settings-reset = Settings reset
toast-profile-saved = Profile saved
toast-profile-loaded = Profile loaded
toast-profile-exported = Profile exported
toast-profile-imported = Profile imported

# Phase 14a — enumeration-time filters
settings-filters-hint = Skip files at enumeration time so the engine never even opens them. Includes apply to files only; excludes also prune matching directories.
settings-filters-enabled = Enable filters for tree copies
settings-filters-include-globs = Include globs
settings-filters-include-globs-placeholder = **/*.txt
settings-filters-include-globs-hint = One glob per line. When non-empty, a file must match at least one include to survive. Directories are always descended into.
settings-filters-exclude-globs = Exclude globs
settings-filters-exclude-globs-placeholder = **/node_modules
settings-filters-exclude-globs-hint = One glob per line. Matches prune the whole subtree for directories; matching files are skipped.
settings-filters-size-range = File size range
settings-filters-min-size-bytes = Minimum size (bytes, blank = no floor)
settings-filters-max-size-bytes = Maximum size (bytes, blank = no ceiling)
settings-filters-date-range = Modification time range
settings-filters-min-mtime = Modified on or after
settings-filters-max-mtime = Modified on or before
settings-filters-attributes = Attribute bits
settings-filters-skip-hidden = Skip hidden files / folders
settings-filters-skip-system = Skip system files (Windows only)
settings-filters-skip-readonly = Skip read-only files

# Phase 15 — auto-update
settings-updater-hint = Freally File Manager checks for signed updates at most once a day. Updates install on the next app quit.
settings-updater-auto-check = Check for updates on launch
settings-updater-channel = Release channel
settings-updater-channel-stable = Stable
settings-updater-channel-beta = Beta (pre-release)
settings-updater-last-check = Last checked
settings-updater-last-never = Never
settings-updater-check-now = Check for updates now
settings-updater-checking = Checking…
settings-updater-available = Update available
settings-updater-up-to-date = You're running the latest release.
settings-updater-dismiss = Skip this version
settings-updater-dismissed = Skipped
toast-update-available = A newer version is available
toast-update-up-to-date = You're already on the latest version

# Phase 19a — disk-backed file enumeration (a scan database on disk)
scan-progress-title = Scanning…
scan-progress-stats = { $files } files · { $bytes } so far
scan-pause-button = Pause scan
scan-resume-button = Resume scan
scan-cancel-button = Cancel scan
scan-cancel-confirm = Cancel scan and discard progress?
scan-db-header = Scan database
scan-db-hint = On-disk scan database for multi-million-file jobs.
advanced-scan-hash-during = Compute checksums during scan
advanced-scan-db-path = Scan database location
advanced-scan-retention-days = Auto-delete completed scans after (days)
advanced-scan-max-keep = Maximum scan databases to keep

# Phase 19b — filesystem-snapshot source for locked files.
# A destination too long for Windows, and Windows' own long paths (2026-11-21).
settings-long-paths = Paths too long for Windows
settings-long-paths-keep = Keep them long
settings-long-paths-shorten = Shorten the file name to fit
settings-long-paths-skip = Skip the file and say why
settings-long-paths-hint = Over 259 characters. Freally copies a path of any length; programs that don't read long paths (Explorer among them, unless Windows' long paths are on) can't open one. Shortening keeps the start of the name and its extension.
settings-windows-long-paths = Windows long paths
settings-windows-long-paths-on = On
settings-windows-long-paths-off = Off
settings-windows-long-paths-turn-on = Turn on…
settings-windows-long-paths-hint = One setting for the whole computer: with it on, programs that read long paths can open them. Windows asks your permission once.
settings-windows-long-paths-failed = Windows' long paths were not turned on: { $error }
settings-on-locked = When a file is locked
settings-on-locked-ask = Ask the first time
settings-on-locked-retry = Retry briefly, then surface the error
settings-on-locked-skip = Skip the locked file
settings-on-locked-snapshot = Use a filesystem snapshot
settings-on-locked-hint = Eliminate "file in use by another process" errors. Freally File Manager snapshots the source volume (VSS on Windows, ZFS/Btrfs on Linux, APFS on macOS) and reads from the snapshot copy.
settings-conflict-profiles-heading = Conflict profiles
settings-conflict-profiles-hint = A profile saved from the conflict dialog answers clashes by its rules. The one chosen here applies to every new job.
settings-conflict-profiles-none = None: ask about every clash
settings-conflict-profiles-empty = No profile saved yet. Save one from the conflict dialog.
settings-conflict-profiles-delete = Delete the profile { $name }
settings-conflict-profiles-delete-confirm = Delete the conflict profile “{ $name }”?
snapshot-prompt-title = This file is in use by another process
snapshot-prompt-body = Another program has { $path } open for exclusive write. Choose how Freally File Manager should handle this and similar files on the same volume.
snapshot-source-active = 📷 Reading from { $kind } snapshot of { $volume }
snapshot-create-failed = Could not create a snapshot of the source volume
snapshot-vss-needs-elevation = Reading from a VSS snapshot requires Administrator permission. Freally File Manager will ask you to allow it.
snapshot-cleanup-failed = The snapshot helper reported a cleanup failure — a leftover shadow copy may remain on the volume.

# Phase 20 — durable resume journal.
resume-prompt-title = Resume previous transfers?
resume-prompt-body = Freally File Manager detected { $count } unfinished transfer(s) from a previous session. Choose what to do with each.
resume-prompt-resume = Resume
resume-prompt-resume-all = Resume all
resume-discard-one = Don't resume
resume-discard-all = Discard all
resume-aborted-hash-mismatch = The destination's first { $offset } bytes don't match the source — restarting from the beginning.
settings-auto-resume = Auto-resume interrupted jobs without prompting
settings-auto-resume-hint = Skip the resume prompt at startup and silently re-enqueue every unfinished job. Off by default.

# Phase 21 — bandwidth shaping (GCRA token bucket + schedule + auto-throttle).
settings-tab-network = Network
settings-network-hint = Cap your transfer rate to keep the rest of the network usable. Apply globally, follow a daily schedule, or react automatically to metered Wi-Fi / battery / cellular connections.
settings-network-mode = Bandwidth limit
settings-network-mode-off = Off (no limit)
settings-network-mode-fixed = Fixed value
settings-network-mode-schedule = Use schedule
settings-network-cap-mbps = Cap (MB/s)
settings-network-schedule = Schedule (rclone format)
settings-network-schedule-hint = Whitespace-separated HH:MM,rate boundaries plus optional Mon-Fri,rate day rules. Rates: 512k, 10M, 2G, off, unlimited. Example: 08:00,512k 18:00,10M Sat-Sun,unlimited.
settings-network-schedule-valid = { $count } rule(s) read.
settings-network-schedule-invalid = Not a schedule yet: { $error }
settings-network-auto-header = Auto-throttle
settings-network-auto-metered = On metered Wi-Fi
settings-network-auto-battery = On battery
settings-network-auto-cellular = On cellular
settings-network-auto-unchanged = Don't override
settings-network-auto-pause = Pause transfers
settings-network-auto-cap = Cap to fixed value
shape-badge-paused = paused
shape-badge-tooltip = Bandwidth limit active — click to open Settings → Network
shape-badge-source-schedule = scheduled
shape-badge-source-metered = metered
shape-badge-source-battery = on battery
shape-badge-source-cellular = cellular
shape-badge-source-settings = active
shape-error-schedule-invalid = Schedule format is not valid: { $message }

# Phase 22 — aggregate conflict dialog v2 (thumbnails, per-pattern
# rules, and reusable conflict profiles). Every key below is user-
# visible text in the `ConflictBatchModal.svelte` component.
conflict-batch-title = { $count } file conflicts in { $jobname }
conflict-batch-state-pending = Pending
conflict-batch-state-resolved = Resolved
conflict-batch-action-overwrite = Overwrite
conflict-batch-action-skip = Skip
conflict-batch-action-keep-both = Keep both
conflict-batch-action-newer-wins = Newer wins
conflict-batch-action-larger-wins = Larger wins
conflict-batch-bulk-apply-selected = Apply to selected
conflict-batch-bulk-apply-extension = Apply to all of this extension
conflict-batch-bulk-apply-glob = Apply to matching glob…
conflict-batch-bulk-apply-remaining = Apply to all remaining
conflict-batch-bulk-glob-placeholder = e.g. **/*.tmp
conflict-batch-save-profile = Save these rules as profile…
conflict-batch-profile-placeholder = Profile name
conflict-batch-matched-rule = via rule '{ $rule }' → { $action }
conflict-batch-empty = All conflicts resolved
conflict-batch-source-vs-destination = Source vs. destination
conflict-batch-source-label = Source
conflict-batch-destination-label = Destination
conflict-batch-size-label = Size
conflict-batch-modified-label = Modified
conflict-batch-close = Close
conflict-batch-profile-saved = Conflict profile saved

# Phase 23 — sparse-file preservation. The toast fires once per
# destination volume when the filesystem can't preserve holes; the
# warning line is surfaced in the job detail drawer so the user knows
# the dst is larger on disk than the source was.
sparse-not-supported-title = Destination fills sparse files
sparse-not-supported-body = { $dst_fs } does not support sparse files. Holes in the source were written out as zeros, so the destination is larger on disk.
# A move into a folder already there leaves the source folders it emptied (Apple's US 8,694,550; the owner's choice, 2026-12-07).
move-folders-kept = Emptied source folders left in place: { $count }, in { $path }. Remove them when you no longer need them.
sparse-warning-densified = Sparse layout preserved: only allocated extents were copied.
sparse-warning-mismatch = Sparse layout mismatch — destination may be larger than expected.

# Phase 24 — security-metadata preservation. The Mark-of-the-Web
# (Zone.Identifier ADS) toggle is security-sensitive: turning it off
# lets a downloaded executable shed its SmartScreen / Office Protected
# View flag on copy, which is why the tooltip carries an explicit
# warning. AppleDouble fallback emits `._<filename>` sidecars on
# destination filesystems that can't hold the foreign metadata.
settings-preserve-security-metadata = Preserve security metadata
settings-preserve-security-metadata-hint = Capture and re-apply out-of-band metadata streams (NTFS ADS / xattrs / POSIX ACLs / SELinux contexts / Linux file capabilities / macOS resource forks) on every copy.
settings-preserve-motw = Preserve Mark-of-the-Web (downloaded-from-internet flag)
settings-preserve-motw-hint = Critical for security. SmartScreen and Office Protected View use this stream to warn about files downloaded from the internet. Disabling lets a downloaded executable shed its origin marker on copy and bypass operating-system safeguards.
settings-preserve-posix-acls = Preserve POSIX ACLs and extended attributes
settings-preserve-posix-acls-hint = Carry user.* / system.* / trusted.* xattrs and POSIX access-control lists across the copy.
settings-preserve-selinux = Preserve SELinux contexts
settings-preserve-selinux-hint = Carry the security.selinux label across the copy so daemons running under MAC policies can still access the file.
settings-preserve-resource-forks = Preserve macOS resource forks and Finder info
settings-preserve-resource-forks-hint = Carry the legacy resource fork and FinderInfo (color tags, Carbon metadata) across the copy.
settings-appledouble-fallback = Use AppleDouble sidecar on incompatible filesystems
meta-translated-to-appledouble = Foreign metadata stored in AppleDouble sidecar (._{ $ext })

# Phase 25 — two-way sync with vector-clock conflict detection.
# The drawer lists configured sync pairs; each pair runs an
# independent reconciliation round against a per-pair `.freally-sync.db`
# state store. Concurrent edits from a common ancestor surface as
# conflicts rather than silent overwrites; the losing side's content
# is preserved as `name.sync-conflict-YYYYMMDD-HHMMSS-<host>.ext`.
footer-sync = Sync
sync-drawer-title = Two-way sync
sync-drawer-hint = Keep two folders in sync without silent overwrites. Concurrent edits surface as conflicts you can resolve.
sync-add-pair = Add pair
sync-add-cancel = Cancel
sync-refresh = Refresh
sync-add-save = Save pair
sync-add-saving = Saving…
sync-add-missing-fields = Label, left path, and right path are all required.
sync-remove-confirm = Remove this sync pair? The state database is preserved; the folders are untouched.
sync-field-label = Label
sync-field-label-placeholder = e.g. Documents ↔ NAS
sync-field-left = Left folder
sync-field-left-placeholder = Pick or paste an absolute path
sync-field-right = Right folder
sync-field-right-placeholder = Pick or paste an absolute path
sync-field-mode = Mode
sync-mode-two-way = Two-way
sync-mode-mirror-left-to-right = Mirror (left → right)
sync-mode-mirror-right-to-left = Mirror (right → left)
sync-mode-contribute-left-to-right = Contribute (left → right, no deletes)
sync-no-pairs = No sync pairs configured yet. Click "Add pair" to start.
sync-loading = Loading configured pairs…
sync-never-run = Never run
sync-running = Running
sync-reading = Reading the folders…
sync-progress = { $done } of { $total } files
sync-run-now = Run now
sync-cancel = Cancel
sync-remove-pair = Remove
sync-view-conflicts = View conflicts ({ $count })
sync-conflicts-heading = Conflicts
sync-no-conflicts = No conflicts from the last run.
sync-winner = Winner
sync-side-left-to-right = left
sync-side-right-to-left = right
sync-conflict-kind-concurrent-write = Concurrent edit
sync-conflict-kind-delete-edit = Delete ↔ edit
sync-conflict-kind-add-add = Both sides added
sync-conflict-kind-corrupt-equal = Content diverged without a new write
sync-resolve-keep-left = Keep left
sync-resolve-keep-right = Keep right
sync-resolve-keep-both = Keep both
sync-pause = Pause
sync-resume = Resume
sync-engine-tri-tree = Three-tree conflict engine
sync-engine-tri-tree-hint = Decides each conflict from both sides and their last common state. Applies from each pair’s next run.
sync-error-prefix = Sync error

# Phase 26 — real-time mirror watcher. "Live mirror" starts a
# filesystem watcher on the pair's left side; every debounced event
# triggers a re-sync. The watcher filters vim swap files / Office
# lock files / atomic-save temp names so one logical save becomes
# exactly one sync round.
live-mirror-start = Start live mirror
live-mirror-stop = Stop live mirror
live-mirror-watching = Watching
live-mirror-toggle-hint = Re-sync automatically on every detected filesystem change. One background thread per active pair.
watch-event-prefix = File change
watch-overflow-recovered = Watcher buffer overflowed; re-enumerating to recover

# Phase 27 — content-defined chunk store. Enables delta-resume (a
# retry only re-writes chunks that actually changed) and same-job
# dedup (files sharing content blocks store those blocks once). The
# store is disk-backed under `<data-dir>/chunks/` by default and is
# the foundation for the Phase 49–51 moonshot repository phases.
chunk-store-section = Chunk store
chunk-store-enable = Enable chunk store (delta-resume and dedup)
chunk-store-enable-hint = Splits every copied file by content (FastCDC) and stores chunks content-addressed. Retries only re-write changed chunks; files with shared content dedup automatically.
chunk-store-location = Chunk store location
chunk-store-max-size = Maximum chunk store size
chunk-store-prune = Prune chunks older than (days)
chunk-store-savings = Saved { $gib } GiB via chunk dedup
chunk-store-disk-usage = Using { $size } across { $chunks } chunks

# Phase 28 — tray-resident Drop Stack. The stack is a persistent list
# of paths gathered from multiple sources (Explorer drag, main-window
# context menu, CLI, drag onto the Drop Stack window) that the user
# can dispatch to a destination in one go.
dropstack-window-title = Drop Stack
dropstack-tray-open = Drop Stack
tray-show = Show
tray-quit = Quit
dropstack-empty-title = Drop Stack is empty
dropstack-empty-hint = Drag files here from Explorer to add them.
dropstack-add-to-stack = Add to Drop Stack
dropstack-copy-all-to = Copy all to…
dropstack-move-all-to = Move all to…
dropstack-clear = Clear stack
dropstack-remove-row = Remove from stack
dropstack-path-missing-toast = Dropped { $path } — the file no longer exists.
dropstack-always-on-top = Keep Drop Stack always on top
dropstack-show-tray-icon = Show the Freally File Manager tray icon
dropstack-open-on-start = Open Drop Stack automatically on app start
dropstack-count = { $count } path

# Phase 29 — spring-loaded folders + native DnD polish. The Settings
# → General tab carries the knobs; DropTarget / DestinationPicker
# Svelte components use the dropzone-* keys at runtime.
settings-dnd-heading = Drag and drop
settings-dnd-spring-load = Spring-load folders while dragging
settings-dnd-spring-delay = Spring-load delay (ms)
settings-dnd-thumbnails = Show drag thumbnails
settings-dnd-invalid-highlight = Highlight invalid drop targets
dropzone-invalid-title = Not a valid drop target
dropzone-invalid-readonly = Destination is read-only
dropzone-picker-title = Choose a destination
dropzone-picker-up = Up
dropzone-picker-path = Current path
dropzone-picker-root = Roots
dropzone-picker-use-this = Use this folder
dropzone-picker-empty = No subfolders
dropzone-picker-cancel = Cancel

# Phase 30 — cross-platform path translation. Settings → Transfer
# exposes these under a "Cross-platform compatibility" subsection.
translate-heading = Cross-platform compatibility
translate-unicode-label = Unicode normalization
translate-unicode-auto = Auto-detect destination
translate-unicode-windows = NFC (Windows / Linux)
translate-unicode-macos = Leave as-is (macOS / APFS)
translate-line-endings-label = Translate line endings for text files
translate-line-endings-allowlist = Text file extensions
reserved-name-label = Windows reserved-name handling
reserved-name-suffix = Append "_" (CON.txt → CON_.txt)
reserved-name-reject = Reject and warn
long-path-label = Use Windows long-path prefix (\\?\) when over 260 chars
long-path-hint = Some network shares and legacy tools don't honor the \\?\ namespace.

# Phase 31 — power-aware copying. Settings → Power & State tab + the
# header badge that renders "⏸ Paused — Zoom call detected" when the
# runner's power subscriber has paused or capped due to a policy match.
power-heading = Power & State
power-enabled = Enable power-aware rules
power-battery-label = On battery
power-metered-label = On metered Wi-Fi
power-cellular-label = On cellular
power-presentation-label = When presenting (Zoom / Teams / Keynote)
power-fullscreen-label = When an app is fullscreen
power-thermal-label = When CPU is thermal-throttling
power-rule-continue = Continue at full speed
power-rule-pause = Pause all jobs
power-rule-cap = Cap bandwidth
power-rule-cap-percent = Cap to a percent of current rate
power-reason-on-battery = on battery
power-reason-metered-network = metered network
power-reason-cellular-network = cellular network
power-reason-presenting = presentation mode
power-reason-fullscreen = fullscreen app
power-reason-thermal-throttling = CPU is throttling

# Phase 31b — ambient power badge
power-badge-paused = Paused
power-badge-capped = Limited
power-badge-tooltip = A power policy is limiting transfers. Open Settings → Power.


# Phase 32 — cloud backend matrix via OpenDAL. Settings → Remotes
# tab + the Add-backend wizard that writes one entry per remote into
# the keychain-backed credential store.
remote-heading = Remote backends
remote-add = Add backend
remote-list-empty = No remote backends configured
remote-test = Test connection
remote-test-success = Connection successful
remote-test-failed = Connection failed
remote-remove = Remove backend
remote-key = Object key on { $name }
remote-key-placeholder = Object key (folder/name.ext)
remote-upload = Upload a file…
remote-download = Download…
remote-uploaded = Sent { $key } ({ $size })
remote-downloaded = Fetched { $key } ({ $size })
remote-transfers-running = { $count } transfer(s) running
remote-name-label = Display name
remote-kind-label = Backend type
remote-save = Save backend
remote-cancel = Cancel
backend-s3 = Amazon S3
backend-r2 = Cloudflare R2
backend-b2 = Backblaze B2
backend-azure-blob = Azure Blob Storage
backend-gcs = Google Cloud Storage
backend-onedrive = OneDrive
backend-google-drive = Google Drive
backend-dropbox = Dropbox
backend-webdav = WebDAV
backend-sftp = SFTP
backend-ftp = FTP
backend-local-fs = Local filesystem
cloud-config-bucket = Bucket
cloud-config-region = Region
cloud-config-endpoint = Endpoint URL
cloud-config-root = Root path
cloud-error-invalid-config = Backend configuration is invalid
cloud-error-network = Network error contacting backend
cloud-error-not-found = Object not found at the requested path
cloud-error-permission = Permission denied by remote backend
cloud-error-keychain = OS keychain access failed
settings-tab-remotes = Remotes
settings-tab-mobile = Mobile

# Phase 33 — mount Freally File Manager's chunk store + history archive as a
# read-only filesystem (FUSE / WinFsp). Surfaced by the History tab
# context menu's "Mount snapshot" action + the Settings → Advanced
# "Mount latest on launch" toggle.
mount-heading = Mount snapshot
mount-action-mount = Mount snapshot
mount-action-unmount = Unmount
mount-status-mounted = Mounted at { $path }
mount-error-unsafe-mountpoint = Mountpoint path is unsafe
mount-error-mountpoint-not-empty = Mountpoint must be an empty directory
mount-error-backend-unavailable = Mount backend is not available on this system
mount-error-archive-read = Archive read failed
mount-picker-title = Pick mountpoint directory
mount-toast-mounted = Snapshot mounted at { $path }
mount-toast-unmounted = Snapshot unmounted
mount-toast-failed = Mount failed: { $reason }
settings-mount-heading = Mount snapshots
settings-mount-hint = Expose the history archive as a read-only filesystem. Phase 33b wires the runner flow; the kernel FUSE/WinFsp backends land in Phase 33c.
settings-mount-on-launch = Mount the latest snapshot on launch
settings-mount-on-launch-path = Mountpoint path
settings-mount-on-launch-path-placeholder = e.g. C:\Mounts\freally

# Phase 34 — enterprise-grade audit log export + WORM (write-once-read-
# many) tamper-resistance. Settings → Advanced → Audit log collects the
# format + destination + rotation + WORM toggle; runtime records job and
# file events into the tamper-evident chain-hashed sink.
settings-audit-heading = Audit log
settings-audit-hint = Append-only tamper-evident log of every job and file event. Formats include CSV, JSON-lines, RFC 5424 Syslog, ArcSight CEF, and QRadar LEEF.
settings-audit-enable = Enable audit logging
settings-audit-format = Log format
settings-audit-format-json-lines = JSON lines (recommended default)
settings-audit-format-csv = CSV (spreadsheet-friendly)
settings-audit-format-syslog = Syslog (RFC 5424)
settings-audit-format-cef = CEF (ArcSight)
settings-audit-format-leef = LEEF 2.0 (IBM QRadar)
settings-audit-file-path = Log file path
settings-audit-file-path-placeholder = e.g. C:\ProgramData\Freally\audit.log
settings-audit-max-size = Rotate after (bytes, 0 = never)
settings-audit-worm = Enable WORM mode (write-once-read-many)
settings-audit-worm-hint = Applies the platform's append-only flag (Linux chattr +a, macOS chflags uappnd, Windows read-only attribute) after every create or rotation. Even an administrator must explicitly clear the flag to truncate the log.
settings-audit-test-write = Test write
settings-audit-verify-chain = Verify chain
settings-audit-verify-file = Verify another log…
settings-audit-status-writing = Writing to { $path } ({ $bytes } so far).
settings-audit-status-closed = The log could not be opened, so nothing is being written. Check its path.
toast-audit-test-write-ok = Audit log test write succeeded
toast-audit-verify-ok = Audit chain verified intact
toast-audit-verify-failed = Audit chain verification reported mismatches

# Phase 35 — destination encryption via age (X25519 / passphrase /
# SSH) + on-the-fly zstd compression with a per-extension deny
# heuristic. Surfaced through Settings → Transfer → Encryption +
# Compression; engine short-circuits to the crypt pipeline when
# either stage is active.
settings-crypt-heading = Encryption & compression
settings-crypt-status-encrypting = As saved: new copies are encrypted for { $count } recipient(s) ({ $kinds }).
settings-crypt-status-not-encrypting = As saved: new copies are not encrypted.
settings-crypt-status-compressing = Compressed at level { $level }, leaving { $skipped } already-compressed file types as they are.
settings-crypt-status-not-compressing = Not compressed.
settings-crypt-hint = Transform file contents before they land at the destination. Encryption uses the age format; compression uses zstd and can skip already-compressed media by extension.
settings-crypt-encryption-mode = Encryption
settings-crypt-encryption-off = Off
settings-crypt-encryption-passphrase = Passphrase (prompt at copy start)
settings-crypt-encryption-recipients = Recipient keys from file
settings-crypt-encryption-hint = Passphrases are held only in memory for the duration of the copy. Recipient files list one age1… or ssh- public key per line.
settings-crypt-recipients-file = Recipients file path
settings-crypt-recipients-file-placeholder = e.g. C:\Users\me\recipients.txt
settings-crypt-compression-mode = Compression
settings-crypt-compression-off = Off
settings-crypt-compression-always = Always
settings-crypt-compression-smart = Smart (skip already-compressed media)
settings-crypt-compression-hint = Smart mode skips jpg, mp4, zip, 7z and similar formats that don't benefit from zstd. Always mode compresses every file at the chosen level.
settings-crypt-compression-level = zstd level (1-22)
settings-crypt-compression-level-hint = Lower numbers are faster; higher numbers compress harder. Level 3 matches zstd's CLI default.
compress-footer-savings = 💾 { $original } → { $compressed } ({ $percent }% saved)
compress-savings-toast = Compressed { $percent }% ({ $bytes } saved)
crypt-toast-recipients-loaded = Loaded { $count } encryption recipients
crypt-toast-recipients-error = Failed to load recipients: { $reason }
crypt-toast-passphrase-required = Encryption needs a passphrase before the copy starts
crypt-toast-passphrase-set = Encryption passphrase captured
crypt-footer-encrypted-badge = 🔒 Encrypted (age)
crypt-footer-compressed-badge = 📦 Compressed (zstd)

# Phase 36 — freally CLI surface. Documented exit codes + the
# user-facing strings for plan/apply/verify/config. Help text stays
# in English (engineering accessibility) but error / info / status
# strings are localized so a localized desktop installation surfaces
# CLI errors in the same language as the GUI.
cli-help-tagline = Freally File Manager CLI — byte-exact file copy, sync, verify and audit for CI/CD pipelines.
cli-help-exit-codes = Exit codes: 0 success, 1 error, 2 pending, 3 collision, 4 verify-fail, 5 net, 6 perm, 7 disk-full, 8 cancel, 9 config.
cli-error-bad-args = copy/move requires at least one source and a destination
cli-error-unknown-algo = Unknown verify algorithm: { $algo }
cli-error-missing-spec = --spec is required for plan/apply
cli-error-spec-parse = Failed to parse jobspec { $path }: { $reason }
cli-error-spec-empty-sources = Jobspec source list is empty
cli-info-shape-recorded = Bandwidth shape "{ $rate }" recorded; enforcement is plumbed via freally-shape
cli-info-stub-deferred = { $command } is staged for the Phase 36 follow-up wiring
cli-plan-summary = Plan: { $actions } action(s), { $bytes } byte(s); { $already_done } already in place
cli-plan-pending = Plan reports pending actions; rerun with `apply` to execute
cli-plan-already-done = Plan reports nothing to do (idempotent)
cli-apply-success = Apply finished without errors
cli-apply-failed = Apply finished with one or more errors
cli-verify-ok = Verify ok: { $algo } { $digest }
cli-verify-failed = Verify FAILED for { $path } ({ $algo })
cli-config-set = Set { $key } = { $value }
cli-config-reset = Reset { $key } to default
cli-config-unknown-key = Unknown config key: { $key }
cli-completions-emitted = Shell completions for { $shell } printed to stdout

# Phase 37 — desktop-side mobile companion. Settings → Mobile panel
# strings + the SAS-confirmation modal + push-notification toasts.
# The actual mobile UI lives in the Phase 37 follow-up Tauri Mobile
# target; the phone displays its own localized SAS prompt.
settings-mobile-heading = Mobile companion
settings-mobile-hint = Pair an iPhone or Android phone to browse history, kick off saved profiles and Phase 36 jobspecs, and receive completion notifications.
settings-mobile-pair-toggle = Allow new pairings
settings-mobile-pair-active = Pair-server active — scan this with your phone’s camera. It opens the app with the pairing URL already filled in.
settings-mobile-pair-connecting = A phone is connecting — comparing codes in a moment…
settings-mobile-pair-button = Start pairing
settings-mobile-revoke-button = Revoke
settings-mobile-no-pairings = No paired devices yet
settings-mobile-pair-port = Bind port (0 = pick a free one)
pair-sas-prompt = Both screens should show the same four emojis. Tap Match if they agree.
pair-sas-confirm = Match
pair-sas-reject = Mismatch — cancel
pair-toast-success = Paired with { $device }
pair-toast-failed = Pairing failed: { $reason }
push-toast-sent = Push sent to { $device }
push-toast-failed = Push to { $device } failed: { $reason }

# Phase 38 — aggregate destination dedup + reflink fallback ladder.
# Settings → Transfer → Dedup panel + per-job-row badges (⚡
# Reflinked / 🔗 Hardlinked / 🧩 Chunk-shared / 📋 Copied) +
# pre-pass dedup-scan modal.
settings-dedup-heading = Destination dedup
settings-dedup-hint = When the source and destination share a volume, Freally File Manager can clone files at the filesystem level instead of copying bytes. Reflink is instant + safe; hardlink is faster but both names share state.
settings-dedup-mode-auto = Auto ladder (reflink → hardlink → chunk → copy)
settings-dedup-mode-reflink-only = Reflink only
settings-dedup-mode-hardlink-aggressive = Aggressive (reflink + hardlink even on writable files)
settings-dedup-mode-off = Disabled (always byte-copy)
settings-dedup-hardlink-policy = Hardlink policy
settings-dedup-prescan = Pre-scan destination tree for duplicate content
dedup-badge-reflinked = ⚡ Reflinked
dedup-badge-hardlinked = 🔗 Hardlinked
dedup-badge-chunk-shared = 🧩 Chunk-shared
dedup-badge-copied = 📋 Copied
phase42-paranoid-verify-label = Paranoid verify
phase42-paranoid-verify-hint = Drops the destination's cached pages and re-reads from disk to catch write-cache lies and silent corruption. About 50% slower than the default verify; off by default.
phase42-sharing-violation-retries-label = Retry attempts on locked source files
phase42-sharing-violation-retries-hint = How many times to retry when another process is holding the source file open with an exclusive lock. Backoff doubles each attempt (50 ms / 100 ms / 200 ms by default). Default 3, matching Robocopy /R:3.
phase42-cloud-placeholder-warning = { $name } is a cloud-only OneDrive file. Copying it will trigger a download — up to { $size } over your network connection.
phase42-defender-exclusion-hint = For maximum copy throughput, add the destination folder to Microsoft Defender exclusions before bulk transfers. See docs/PERFORMANCE_TUNING.md.

# Phase 39 — Browser-accessible recovery UI. Settings → Advanced
# exposes these strings; the recovery server itself renders askama
# templates that always read English — these eight keys are the
# Settings prose the user actually reads in their preferred locale.
settings-recovery-heading = Recovery web UI
settings-recovery-hint = A page in your browser to see your copy history when this window cannot open. It asks for its token.
settings-recovery-running = Running on port { $port }.
settings-recovery-stopped = Not running.
settings-recovery-rotate-confirm = Make a new token? Links and bookmarks with the old one stop working.
settings-recovery-enable = Enable recovery web UI
settings-recovery-bind-address = Bind address
settings-recovery-port = Port (0 = pick a free one)
settings-recovery-show-url = Show URL & token
settings-recovery-rotate-token = Rotate token
settings-recovery-allow-non-loopback = Allow non-loopback bind
settings-recovery-non-loopback-warning = WARNING: enabling a non-loopback bind exposes the recovery UI to your local network. Anyone who learns the token can browse your copy history. Front it with TLS or a reverse proxy if the LAN is untrusted.

# Phase 40 — SMB compression negotiation + cloud-VM offload helper.
# 6 SMB keys (header badge + Settings prose) + 6 cloud-offload keys
# (Remotes tab wizard for cross-cloud copy templates).
smb-compress-badge = 🗜 SMB compress: { $algo }
smb-compress-badge-tooltip = Network traffic to this destination is being compressed in transit (SMB 3.1.1).
smb-compress-toast-saved = Saved { $bytes } over the network
smb-compress-algo-unknown = unknown algorithm
settings-smb-compress-heading = SMB network compression
settings-smb-compress-hint = Automatically negotiate SMB 3.1.1 traffic compression on UNC destinations. Free win on slow links; ignored on local destinations.
cloud-offload-heading = Cloud-VM offload helper
cloud-offload-hint = When copying directly between two clouds, render a deployment template that runs the copy from a tiny ephemeral VM in the cloud — bytes never touch your laptop's network.
cloud-offload-render-button = Render template
cloud-offload-copy-clipboard = Copy to clipboard
cloud-offload-template-format = Template format
cloud-offload-self-destruct-warning = The VM auto-shuts down after { $minutes } minutes — confirm IAM role + region before deploying.

# Phase 41 — animated before/after tree-diff preview. The `Preview
# changes` modal renders the rolled-up plan before the engine starts
# work; 14 keys cover the title, the summary header / counts, the
# row-reason labels, and the two action buttons.
preview-modal-title = Preview changes
preview-summary-header = What will happen
preview-category-additions = { $count } additions
preview-category-replacements = { $count } replacements
preview-category-skips = { $count } skipped
preview-category-conflicts = { $count } conflicts
preview-category-unchanged = { $count } unchanged
preview-bytes-to-transfer = { $bytes } to transfer
preview-reason-source-newer = Source is newer
preview-reason-dest-newer = Destination is newer — will skip
preview-reason-content-different = Content differs
preview-reason-identical = Identical to source
preview-button-run = Run plan
preview-button-reduce = Reduce my plan…

# Phase 42 — perceptual-hash visual-similarity dedup. Eight keys cover
# the pre-copy "looks visually identical" warning + the Settings panel.
perceptual-warn-title = Looks visually identical
perceptual-warn-body = { $name } at the destination appears to match the source picture. Continue copying anyway?
perceptual-warn-keep-both = Keep both
perceptual-warn-skip = Skip this file
perceptual-warn-overwrite = Overwrite anyway
perceptual-settings-heading = Visual-similarity dedup
perceptual-settings-hint = Detect visually identical images at the destination before they're overwritten. Hash is perceptual (recognises the same picture re-saved as a different format), not byte-exact.
perceptual-settings-threshold-label = Warn threshold (lower = stricter match)

# Phase 42 Part B — per-file rolling versions (Time Machine for any
# destination). 8 keys cover the version-list panel + retention picker.
version-list-heading = Previous versions
version-list-empty = No prior versions of this file
version-list-restore = Restore this version
version-retention-heading = Keep previous versions on overwrite
version-retention-none = Keep every version forever
version-retention-last-n = Keep last { $n } versions
version-retention-older-than-days = Drop versions older than { $days } days
version-retention-gfs = Hourly { $h } · daily { $d } · weekly { $w } · monthly { $m }

# Phase 43 — forensic chain-of-custody manifests + BLAKE3 verified
# streaming. 14 keys cover the Settings → Provenance panel
# (heading, hint, toggles, TSA URL, signing-key management) plus
# the post-job manifest notification + the verify command's two
# headline result lines.
provenance-settings-heading = Forensic chain-of-custody
provenance-settings-hint = Sign every copy job with a BLAKE3 + ed25519 manifest. Reviewers can re-hash the destination tree later and prove no byte changed since the copy.
provenance-settings-enable-default = Sign every new job by default
provenance-settings-show-after-job = Show manifest after each completed job
provenance-settings-tsa-url-label = Default RFC 3161 timestamp authority URL
provenance-settings-tsa-url-hint = Optional. When set, manifests carry a free TSA timestamp proving the bytes existed at this point in time. Leave empty to skip.
provenance-settings-keys-heading = Signing keys
provenance-settings-keys-generate = Generate new key
provenance-settings-keys-import = Import key…
provenance-settings-keys-export = Export public key…
provenance-job-completed-title = Provenance manifest saved
provenance-job-completed-body = { $count } files signed → { $path }
provenance-verify-clean = Manifest valid for { $count } files; signature { $sig }; merkle root OK.
provenance-verify-tampered = Manifest INVALID — { $tampered } tampered, { $missing } missing.
# Roadmap 17.5t — the forensic tab, wired: its key, its manifests.
provenance-job-completed-unsigned-body = { $count } files recorded, unsigned → { $path }
provenance-stamp-failed = The manifest was written without a timestamp: { $reason }
provenance-settings-keys-none = No signing key yet: manifests are written unsigned.
provenance-settings-keys-locked = This drive's signing key is kept in its credential file: unlock it in the Cloud pane to sign manifests.
provenance-settings-keys-replace-confirm = Replace the signing key? Manifests signed with the old key stay verifiable only with its public key.
provenance-settings-keys-made = A new signing key was made.
provenance-settings-keys-imported = The signing key was imported.
provenance-settings-keys-exported = The public key was saved.

# Phase 44 — SSD-aware whole-drive sanitize (NVMe Sanitize / OPAL
# Crypto Erase) + the per-file shred refusal on copy-on-write
# filesystems. 16 keys cover the new "Drive sanitize" Settings
# subsection and the localized error messages.
sanitize-heading = Whole-drive secure sanitize
sanitize-hint = NVMe Sanitize, OPAL Crypto Erase, and ATA Secure Erase wipe a flash drive at the firmware layer in milliseconds. Per-file overwrite is meaningless on flash — multi-pass shred only burns NAND. Use this for actual purge.
sanitize-pick-device = Choose the drive to sanitize
sanitize-mode-label = Sanitization method
sanitize-mode-nvme-format = NVMe Format (with secure erase)
sanitize-mode-nvme-sanitize-block = NVMe Sanitize — Block Erase (slow, every cell)
sanitize-mode-nvme-sanitize-crypto = NVMe Sanitize — Crypto Erase (instant)
sanitize-mode-ata-secure-erase = ATA Secure Erase (legacy SATA SSDs)
sanitize-mode-opal-crypto-erase = TCG OPAL Crypto Erase (Self-Encrypting Drives)
sanitize-mode-apfs-crypto-erase = APFS Crypto Erase (rotate FileVault key, macOS only)
sanitize-confirm-1 = This destroys EVERY byte on { $device }. There is no undo.
sanitize-confirm-2 = I understand that all partitions, all files, and all snapshots on { $device } will be permanently unreadable.
sanitize-confirm-3 = Type the drive's model name to proceed: { $model }
sanitize-running = Sanitizing { $device } ({ $mode }) — this can take from milliseconds (crypto erase) to tens of minutes (block erase). Do not power down.
sanitize-completed = Sanitize complete — { $device } is now blank.
ssd-honest-shred-meaningless = Per-file shred on a copy-on-write filesystem (Btrfs / ZFS / APFS) cannot reach the underlying blocks. Use whole-drive sanitize plus full-disk-encryption key rotation instead.
ssd-honest-advisory = This file lives on flash. Per-file overwrite costs NAND wear and does NOT guarantee the original cells are unrecoverable. For sensitive data, sanitize the whole drive.

# Phase 44.1f post-review — placeholder toast for SanitizeTab
# buttons whose Tauri IPC has not yet landed.
sanitize-action-staged = Phase 44.1 — wiring the IPC for this action lands in a follow-up commit.

# Phase 45.3 — named-queue tab strip (Subfeature A). Tabs surface
# once the QueueRegistry holds at least one queue; the synthesised
# default tab keeps legacy single-queue jobs reachable.
queue-tab-default = Default
queue-tab-empty-state = Job queues
queue-badge-tooltip = Pending and running jobs in this queue

# Phase 45.4 — drag-progress-merge (Subfeature B). Drag a queue tab
# onto another to merge their job lists. The default tab is neither
# draggable nor a drop target; only registry queues participate.
queue-drag-hint = Drag onto another queue to merge
queue-merge-confirm = Drop to merge
queue-merge-toast = Queues merged

# Phase 45.5 — F2-queue UX (Subfeature C). F2 toggles
# `auto_enqueue_next` so every fresh enqueue piles into the running
# queue rather than spawning a parallel one. Status pill renders in
# the Footer; pulsing dot renders on the running tab.
queue-f2-active-hint = F2 mode: every new enqueue lands in this queue
queue-f2-toggled-on = F2 queue mode ON — new enqueues join the running queue
queue-f2-toggled-off = F2 queue mode OFF — new enqueues spawn parallel queues
queue-f2-status-bar = F2 queue mode: ON

# Phase 45.6 — tray destination targets (Subfeature D). Pinned
# destinations appear in the OS tray menu; clicking one arms it as
# the active drop target so the next file drop bypasses the
# DropStagingDialog. Settings → General hosts the list editor.
tray-target-section-title = Tray destinations
tray-target-section-hint = Pinned destinations appear in the tray menu. Click one to arm it as the next drop target.
tray-target-empty = No tray destinations pinned yet.
tray-target-remove = Remove
tray-target-add-label = Label
tray-target-add-path = Path or backend URI
tray-target-add = Add
tray-target-armed-toast = Drop your next file to send it to { $label }
tray-target-active-pill = → { $label }

# Phase 45.7 follow-up — pinned-destination validation errors. The
# `queue_pin_destination` IPC returns these Fluent keys verbatim
# when input fails the IPC-boundary checks; the toast layer renders
# them via `t(...)` (Toast.svelte detects kebab-case-lowercase and
# routes through the locale table). Phase 17e's `err-path-escape` /
# `err-destination-empty` cover the path-traversal + empty cases for
# a routed job (`start_copy`); the keys below are pin-specific.
err-pinned-destination-label-empty = Tray destination label can't be empty.
err-pinned-destination-path-empty = Tray destination path can't be empty.
err-pinned-destination-label-too-long = Tray destination label is too long (max 64 characters).
err-pinned-destination-path-too-long = Tray destination path is too long (max 1024 characters).
err-pinned-destination-label-invalid = Tray destination label contains characters that aren't allowed (newline, return, or NUL).
err-pinned-destination-path-invalid = Tray destination path contains characters that aren't allowed (newline, return, or NUL).
err-pinned-destination-too-many = You've reached the limit of 50 tray destinations. Remove one to add another.

# Phase 46.6 — Settings → Plugins tab. The IPC layer in
# `apps/freally-ui/src-tauri/src/plugin_commands.rs` enumerates the
# per-user plugin store under `<config_dir>/plugins/`; the
# `PluginsTab.svelte` component renders these strings against the
# returned manifest + grant state.
settings-tab-plugins = Plugins
plugin-heading = Plugins
plugin-hint = Sandboxed WASM plugins extend Freally File Manager with custom hooks. Each plugin runs under per-call CPU and memory limits and only sees the host capabilities you grant it.
plugin-list-empty = No plugins installed yet.
plugin-enabled = Enabled
plugin-disabled = Disabled
plugin-hooks = Hooks
plugin-capabilities = Capabilities
plugin-no-capabilities = (none)
plugin-directory = Location
plugin-install-from-file = Install from file…
plugin-install-from-url = Install from URL…
plugin-url-wasm = WASM URL
plugin-url-manifest = Manifest URL
plugin-url-hash = BLAKE3 hash
plugin-url-preview = Preview
plugin-url-confirm = Confirm install

# Phase 31b — power-policy settings (Power tab).
settings-tab-power = Power
settings-power-hint = Throttle or pause copies based on power state — battery, metered/cellular network, presentation/fullscreen, or CPU thermal-throttling.
settings-power-enabled = Enable power-aware throttling
settings-power-battery = On battery
settings-power-metered = On a metered network
settings-power-cellular = On cellular
settings-power-presentation = While presenting
settings-power-fullscreen = While fullscreen
settings-power-thermal = When thermal-throttling
settings-power-continue = Continue
settings-power-pause = Pause
err-server-not-implemented = Server mode is not available yet.
err-webhook-not-implemented = Webhook delivery is not available yet.

# Phase 47 — "why is this slow?" diagnostics. The header bottleneck badge
# uses `diag-aria` + `diag-tooltip` with a `bottleneck-*` cause name; the
# `bottleneck-*` keys are also the cause labels for the planned per-row
# diagnostics expander, which additionally uses `diag-label`,
# `diag-keeping-up`, and `diag-spark-aria`.
bottleneck-source-io = Source I/O
bottleneck-dest-io = Destination I/O
bottleneck-network = Network
bottleneck-antivirus = Antivirus
bottleneck-cpu = CPU
bottleneck-thermal = Thermal
bottleneck-unknown = Unknown
diag-aria = Bottleneck: { $cause }
diag-tooltip = Bottlenecked by { $cause } · { $rate }
diag-spark-aria = Throughput over the last minute
diag-keeping-up = Keeping up
diag-label = Diagnostics

# Phase 48 — server mode + observability (Settings → Server). The panel
# edits `settings.server.*` through the standard update path; the
# Start / Stop control drives the live server via the `server_*` IPC
# commands. `server-status-running` carries the bound `{ $addr }`.
settings-tab-server = Server
server-hint = Run Freally File Manager as a headless file server. Pick the protocols to expose, set the address and the folder to serve, and optionally require authentication.
server-protocols = Protocols
server-bind-addr = Bind address
server-root = Served folder
server-readonly = Read-only (refuse uploads and deletions)
server-auth-mode = Authentication
server-auth-none = None
server-auth-bearer = Bearer token
server-auth-basic = Basic (username + password)
server-auth-token = Token
server-auth-user = Username
server-auth-password = Password
otel-endpoint = OpenTelemetry endpoint
webhook-section = Webhooks
webhook-url = Webhook URL
webhook-add = Add webhook
webhook-remove = Remove
webhook-empty = No webhooks configured.
webhook-pushover-token = Pushover token
webhook-pushover-user = Pushover user
server-start = Start server
server-stop = Stop server
server-status-running = Running on { $addr }
server-status-stopped = Stopped
server-metrics-url = Metrics
err-server-no-protocols = Select at least one protocol before starting the server.
err-server-bind = Could not bind the server address. It may already be in use.

# Library drawer (Phase 49) — unified content-addressed repository view.
footer-library = Library
library-title = Library
library-loading = Loading repository…
library-unavailable = Repository unavailable
library-tab-live = Live
library-tab-snapshots = Snapshots
library-tab-compare = Compare
library-tab-reports = Reports
library-hero-savings = serving { $effective } effective · { $pct } saved
library-hero-empty = { $chunks } chunks stored — no snapshots yet
library-stat-stored = Stored on disk
library-stat-effective = Effective data
library-stat-snapshots = Snapshots
library-stat-chunks = Distinct chunks
library-snapshot-empty = No snapshots yet
library-snapshot-files = { $n } files
repo-kind-copy = Copy
repo-kind-sync = Sync
repo-kind-version = Version
repo-kind-backup = Backup
# Phase 49o — snapshot diff / compare.
repo-change-added = Added
repo-change-removed = Removed
repo-change-modified = Modified
repo-change-unchanged = No changes
repo-diff-summary = { $added } added · { $removed } removed · { $modified } modified
repo-diff-bytes-added = { $bytes } new
repo-diff-pick-two = Pick two snapshots to compare
# Phase 49r — statistics / reports.
report-growth-title = Storage growth
report-by-kind-title = By kind
report-top-files-title = Top files
report-dedup-ratio = { $pct }% deduplicated
report-export = Export report
report-exported = Report saved to { $path }
report-file-versions = { $n } versions
# Phase 49p — pinning / prune.
repo-pin = Pin
repo-unpin = Unpin
repo-pinned-badge = Pinned
repo-prune-title = Prune
repo-prune-keep-last = Keep newest
repo-prune-removed = Pruned { $n } snapshots
repo-prune-none = Nothing to prune

# Phase 49c — backup sources.
library-tab-sources = Sources
backup-add-source = Add source…
backup-source-path-ph = Folder to back up…
backup-exclude-ph = Exclude globs (comma-separated)
backup-now = Back up now
backup-remove = Remove
backup-edit-name = Source name
backup-edit-excludes = Leave out (patterns, comma-separated)
backup-empty = No backup sources yet
backup-never-run = Never backed up
backup-last-run = Last backup { $when }
backup-running = Backing up… { $files } files
backup-toast-started = Backing up { $label }…
backup-toast-completed = Backed up { $label }: { $files } files
backup-toast-failed = Backup of { $label } failed: { $reason }
# Phase 49e — per-source retention + prune.
backup-retention = Retention
backup-retention-keep-all = Keep all
backup-retention-last = Keep last { $n }
backup-retention-days = Older than { $days } days
backup-retention-gfs = GFS rolling
backup-prune-now = Prune now
backup-prune-none = Nothing to prune
backup-prune-confirm = Prune { $count } snapshot(s) of this source, as its retention says? Their space is freed by Reclaim space.
backup-prune-result = Removed { $removed } snapshots · reclaimed { $bytes }
# Phase 49f — per-source scheduling.
backup-schedule = Schedule
backup-schedule-manual = Manual
backup-schedule-hourly = Hourly
backup-schedule-daily = Daily
backup-schedule-weekly = Weekly
backup-next-run = Next run { $when }
backup-not-scheduled = Not scheduled
# Phase 49g — source filters.
backup-include-ph = Include globs (comma-separated)
backup-skip-hidden = Skip hidden
# Phase 49q — notifications.
notify-title = Notifications
notify-on-success = On success
notify-on-failure = On failure
notify-test = Send test
notify-test-sent = Test sent to { $n } destination(s)

# Phase 49d — restore browser.
restore-browse = Restore…
restore-title = Restore from snapshot
restore-select-all = Select all
restore-dest = Restore to
restore-confirm = Restore { $n } files
restore-empty = This snapshot has no files
restore-conflict-body = { $count } selected files already exist at the destination.
restore-conflict-overwrite = Overwrite
restore-conflict-skip = Skip existing
restore-conflict-keep-both = Keep both
restore-toast-done = Restored { $restored }, skipped { $skipped }
restore-toast-failed = Restore failed: { $reason }
snapshot-forget = Forget

# Phase 49p — inline snapshot metadata editing
snapshot-field-label = Name
snapshot-field-description = Description
snapshot-field-tags = Tags (comma-separated)

snapshot-forget-toast = Snapshot forgotten — run Reclaim space to free it
library-reclaim = Reclaim space
# Phase 49i — full compaction.
library-compact = Full compact
library-compact-started = Compaction started — watch Tasks
# Phase 49h — compression.
library-stat-compression = Compression saved
storage-compression = Compression
storage-compression-off = Off
storage-compression-auto = Auto (skip incompressible)
storage-compression-always = Always
storage-compression-restart = Applies on next launch
# Phase 49j — tasks & progress center.
footer-tasks = Tasks
tasks-title = Tasks
tasks-empty = No tasks yet
tasks-running = Running
tasks-recent = Recent
tasks-cancel = Cancel
task-state-running = Running
task-state-completed = Completed
task-state-failed = Failed
task-state-cancelled = Cancelled
# Phase 49k — repository setup/connect wizard.
repo-wizard-title = Connect repository
repo-wizard-create-tab = Create new
repo-wizard-connect-tab = Connect existing
repo-field-name = Name
repo-field-path = Location
repo-field-password = Passphrase (optional)
repo-action-create = Create
repo-action-connect = Connect
repo-action-browse = Browse…
repo-switcher-label = Repository
repo-action-forget = Forget
repo-action-change-pass = Change passphrase…

# Phase 50i — repository access key slots
repo-keys-title = Access keys
repo-keys-empty = This repository has no passphrase gate.
repo-key-label = Label
repo-key-password = New password
repo-key-auth = Existing password
repo-action-add-key = Add key
repo-action-remove-key = Revoke
repo-action-recovery = Generate recovery key

# Phase 50h — repository replication (3-2-1)
repo-action-replicate = Replicate to…

# Phase 50g — per-repository pack storage backend
repo-remote-label = Pack storage
repo-remote-local = Local disk
repo-remote-restart = Pack storage changes apply the next time the app starts.
repo-remote-unknown = That remote is not configured.
repo-remote-not-empty = This repository already holds data. Pack storage can only be chosen while it is still empty — use Replicate to copy into a new repository instead.

repo-replicate-done = Replicated: { $copied } snapshot(s) copied, { $skipped } already present
repo-replicate-same-path = The destination is the same repository as the source.
repo-replicate-password = Destination's passphrase (if it has one)

repo-recovery-once = Store this now — it is shown only once:

repo-password-old = Current passphrase
repo-password-new = New passphrase
repo-error-exists = A repository already exists at this location
repo-error-not-found = No repository found at this location
repo-error-bad-pass = Incorrect passphrase
repo-note-no-encryption = Passphrase gates access only; at-rest encryption arrives in a later release
repo-confirm-forget = Remove "{ $name }" from the list? Your data stays on disk.
repo-toast-created = Repository "{ $name }" created
repo-toast-connected = Connected to "{ $name }"
repo-toast-pass-changed = Passphrase updated
# Phase 49l — Sources dashboard.
library-tab-overview = Overview
library-source-empty = No sources yet
library-source-unknown = (unspecified source)
library-source-snapshots = { $n } snapshots
library-source-latest = Latest { $when }
# Phase 49n — verify & repair.
repo-action-verify = Verify
repo-action-verify-deep = Verify (read all data)
repo-action-repair = Repair…
repo-verify-clean = Verified { $files } files / { $chunks } chunks — no damage
repo-verify-damaged = { $missing } missing, { $corrupt } corrupt chunk(s)
repo-repair-confirm = Remove { $n } snapshot(s) that can no longer restore?
repo-repair-removed = Removed { $n } damaged snapshot(s)
repo-repair-none = Nothing to repair — the repository is clean
repo-gc-done = Reclaimed { $bytes } ({ $chunks } chunks)
restore-toast-partial = Restored { $restored }, skipped { $skipped }, failed { $failed }

# More Freally apps (embedded Central panel) — host chrome
# First-run EULA acceptance gate.
eula-title = End User License Agreement
eula-version = Version { $version }
eula-intro = Please review the agreement below. You must accept it before using Freally File Manager.
eula-scroll-hint = Scroll to the end to enable "I Agree".
eula-thanks = Thanks for reading.
eula-agree = I Agree
eula-decline = Decline & Quit
eula-error = Could not record acceptance: { $error }
# FFM-M01 — Explorer copy-verb takeover.
toast-copy-handler-reverted = Reverted to the Windows copy handler
settings-context-menu-hint = Registers or removes Freally's right-click menu and copy handler in the OS (per-user, no admin).
paste-chooser-title = Copy & Paste
first-run-copy-later = Freally starts with Windows so it can catch them. You can change this later in Settings → Shell.
first-run-copy-ask-hint = Choose Windows Explorer or Freally File Manager for each paste
first-run-copy-ask = Ask me every time
first-run-copy-freally-hint = Make it the default copy handler: every paste and drag copies with Freally
first-run-copy-freally = Freally File Manager
first-run-copy-lead = When you paste or drag files in Windows Explorer:
first-run-copy-title = Who copies files in Explorer?
paste-chooser-moving = Moving { $count } item(s) into
paste-chooser-copying = Copying { $count } item(s) into
paste-chooser-close = Close
paste-chooser-files = { $count } file(s) — choose a destination
paste-chooser-system-copy = Windows Explorer
paste-chooser-system-move = Windows Explorer
paste-chooser-system-hint = Windows' own copy
paste-chooser-freally-copy = Freally File Manager
paste-chooser-freally-move = Freally File Manager
paste-chooser-freally-hint = Verified byte-exact transfer
settings-paste-engine = Copy handler (pastes and drags in Explorer)
settings-paste-engine-ask = Ask every time
settings-paste-engine-freally = Freally File Manager (default copy handler)
settings-paste-engine-windows = Windows Explorer
settings-paste-engine-hint = Who copies what you paste or drag in Windows Explorer.
toast-system-paste-done = Pasted { $items } item(s)

# FFM-M02 — transactional undo.
undo-title-copy = Undo copy — remove the copied files?
undo-title-move = Undo move — move the files back?
undo-summary = { $ready } of { $total } item(s) can be undone; the rest changed, vanished, or conflict.
undo-action-trash = To trash
undo-action-move-back = Move back
undo-status-ready = Ready
undo-status-skip-missing = Missing — skipped
undo-status-skip-changed = Changed — skipped
undo-status-conflict = Original path occupied
undo-cancel = Cancel
undo-confirm = Undo { $count } item(s)
toast-undo-done = Undo finished: { $done } done, { $skipped } skipped, { $failed } failed
toast-undo-nothing = Nothing to undo
history-undo = Undo
history-undo-hint = Reverse this job: copied files go to the trash, moved files return to their original location

# FFM-M03 — trash-aware delete.
menu-trash-source = Delete source to Trash
trash-confirm = Send to the Recycle Bin / Trash?
{ $path }
toast-trash-done = Moved to trash: { $trashed } item(s), { $failed } failed
settings-safety-confirm-trash = Confirm before deleting to Trash
settings-safety-move-to-trash = Send moved source files to Trash
settings-safety-move-to-trash-hint = On a move, send the source to the Recycle Bin / Trash instead of deleting it — a recoverable move.

# FFM-M04/M05 — eject + keep-awake.
menu-eject-destination = Eject destination volume
toast-eject-done = Volume ejected — safe to remove
toast-eject-failed = Could not eject: { $error }
settings-power-keep-awake = Keep the computer awake while jobs run
settings-power-keep-awake-hint = Hold a system wake-lock (no sleep, no screensaver) for as long as any job is copying.

# FFM-M06 — content-aware collision policies.
collision-policy-skip-identical-else-overwrite = Overwrite only if content differs
collision-policy-skip-identical-else-prompt = Skip if identical, else ask

# FFM-M07 — failed-file ledger + retry.
history-retry-failed = Retry failed
history-retry-failed-hint = Re-copy only the files that failed in this job
history-export-failed = Export failed
history-export-failed-hint = Save the failed file list as CSV / TXT / JSON
toast-retry-failed-none = No failed files to retry
toast-retry-failed-queued = Re-queued { $count } failed file(s)
toast-failed-exported = Failed list exported

# FFM-M08 — checksum sidecars.
menu-create-checksums = Create checksums (SHA-256)
toast-checksums-created = Checksums written for { $files } file(s)
sidecar-verify-clean-title = All files verified
sidecar-verify-bad-title = Checksum verification failed
sidecar-verify-summary = { $ok } OK, { $failed } failed, { $missing } missing
sidecar-verify-failed = Mismatch
sidecar-verify-missing = Missing
sidecar-verify-close = Close

# FFM-M09 — hash inspector + clipboard compare.
footer-hash = Hash
hash-inspector-title = Hash inspector
hash-inspector-algo-label = Algorithm
hash-inspector-add-files = Add files…
hash-inspector-add-folders = Add folders…
hash-inspector-run = Hash
hash-inspector-hashing = Hashing…
hash-inspector-clear = Clear
hash-inspector-close = Close
hash-inspector-empty = Pick files or folders, then hash them.
hash-inspector-compare-label = Compare against a digest
hash-inspector-compare-placeholder = Paste a digest, a checksum line, or an SFV row
hash-inspector-compare-invalid = That does not look like a digest.
hash-inspector-pair-identical = The two files are identical
hash-inspector-pair-different = The two files differ
hash-inspector-truncated = Showing the first { $rows } files; the rest of the selection was skipped.

# FFM-M10 — copy-verification certificate export.
history-export-certificate = Certificate
history-export-certificate-hint = Export this job as a printable HTML / CSV / JSON verification certificate
certificate-sign-prompt = Sign the certificate with an ed25519 private key? Cancel exports it unsigned.
certificate-key-picker-title = Choose the ed25519 signing key (PKCS#8 PEM)
toast-certificate-exported = Certificate exported ({ $files } file(s))
toast-certificate-exported-signed = Signed certificate exported ({ $files } file(s))

# FFM-M11 — verify-only re-audit.
footer-reaudit = Re-verify
history-reverify = Re-verify
history-reverify-hint = Re-hash this job's source and destination and report any drift (writes nothing)
reaudit-title = Verify-only re-audit
reaudit-hint = Re-hash a source and destination pair and report drift — writes nothing
reaudit-pick-source = Choose the source folder to re-verify
reaudit-pick-destination = Choose the destination folder to compare against
reaudit-clean-title = No drift — the trees match
reaudit-drift-title = Drift detected
reaudit-summary = { $ok } match, { $differs } differ, { $missing } missing, { $extra } extra, { $errors } unreadable ({ $algo })
reaudit-status-differs = Differs
reaudit-status-missing = Missing at destination
reaudit-status-extra = Only at destination
reaudit-status-error = Unreadable
reaudit-close = Close

# FFM-M12 — cross-filesystem filename doctor.
doctor-title = Filename doctor
doctor-summary = { $flagged } of { $scanned } name(s) the { $target } destination cannot hold
doctor-issue-reserved-name = Reserved device name
doctor-issue-illegal-char = Illegal character
doctor-issue-trailing-dot-space = Trailing dot or space
doctor-issue-component-too-long = Name too long
doctor-issue-path-too-long = Path too long
doctor-issue-case-collision = Case-fold collision
doctor-no-rename = No safe rename
doctor-apply = Rename { $count } file(s)
doctor-toast-applied = Renamed { $renamed }, failed { $failed }

# FFM-M13 — file-list import as a copy source.
action-import-list = Import list…
filelist-title = Import file list
filelist-hint = Use a TXT / CSV / JSON list of paths as the job's source set
filelist-picker-title = Choose a file list (TXT / CSV / JSON)
filelist-summary = { $found } file(s) found, { $missing } missing
filelist-missing-header = { $count } listed path(s) no longer exist
filelist-preserve-structure = Preserve folder structure relative to a root
filelist-relative-root-placeholder = Relative root
filelist-toast-queued = Queued { $files } file(s) from the list
filelist-toast-empty = That list contained no paths

# FFM-M14 — preflight / dry-run report export.
preflight-report-action = Export plan
preflight-report-hint = Write this dry-run plan to HTML / CSV / JSON before anything is copied
preflight-report-toast = Plan exported — { $files } file(s), { $findings } filename finding(s)

# FFM-M15 — damaged-media salvage.
footer-salvage = Salvage
salvage-title = Salvage from damaged media
salvage-hint = Recover everything readable from a failing file, map what it cannot read, and re-attempt only the gaps next time
salvage-pick-source = Choose the file to salvage
salvage-pick-destination = Where to write the salvaged copy
salvage-toast-complete = Salvage complete — { $bytes } byte(s), no gaps
salvage-toast-gaps = Salvaged { $bytes } byte(s); { $missing } byte(s) unreadable across { $gaps } gap(s)

# FFM-M16 — whole-job elevated batch with a consent ledger.
history-elevate-batch = Elevate all
history-elevate-batch-hint = Retry every permission-denied path of this job with one elevation consent
elevate-batch-none = No permission-denied paths to elevate
elevate-batch-confirm = Grant one elevation for { $count } path(s)? ({ $skipped } other failure(s) cannot be fixed by elevating.) These paths will be copied by the helper:
elevate-batch-toast = Elevated batch — { $copied } copied, { $failed } failed

# ===== Build 3 (FFM-M17..M24) =====

# FFM-M23 — source-stability guard
err-source-changed = Source file changed while it was being read
job-source-changed = Source changed during copy
settings-source-stability-label = If a source file changes while copying
settings-source-stability-description = Re-checks each source's size and timestamp after reading it. Verification alone cannot detect this.
settings-source-stability-off = Don't check
settings-source-stability-warn = Warn and mark the file
settings-source-stability-recopy = Copy the file again
settings-source-stability-fail = Fail the file

# FFM-M17 — scheduled runs
err-schedule-id-invalid = Invalid schedule identifier
err-schedule-label-invalid = Invalid schedule name
err-schedule-verb-invalid = A schedule can only copy or move
err-schedule-trigger-invalid = Invalid schedule time
err-schedule-too-many = Too many scheduled runs
err-schedule-install-failed = The system scheduler rejected this schedule
err-schedule-remove-failed = The system scheduler could not remove this schedule
err-schedule-no-program = Could not determine this application's location
err-schedule-portable = Scheduling is unavailable in portable mode
settings-schedules-title = Scheduled runs
settings-schedules-empty = No scheduled runs yet.
settings-schedule-add = Add schedule
settings-schedule-trigger-hourly = Every hour
settings-schedule-trigger-daily = Every day
settings-schedule-trigger-weekly = Every week
settings-schedule-next-run = Next run
settings-schedule-missed = Run a missed schedule as soon as possible
settings-schedule-missed-unsupported = This system always runs a missed schedule when it wakes.
settings-schedule-not-installed = Missing from the system scheduler

# FFM-M18 — queue affinity
err-affinity-too-many = Too many drive-queue groups
err-affinity-name-invalid = Invalid group name
err-affinity-name-duplicate = Another group already uses this name
err-affinity-prefixes-invalid = A group needs at least one folder
err-affinity-workers-invalid = Invalid worker count
settings-affinity-title = Drive queues
settings-affinity-description = Override which destinations share a transfer queue when drive detection gets it wrong.
settings-affinity-add = Add group
settings-affinity-workers = Workers
settings-affinity-workers-auto = Automatic

# FFM-M19 — job priority
err-queue-unknown = Unknown queue
action-boost = Prioritize
action-clear-boost = Stop prioritizing
action-move-to-queue = Move to queue

# FFM-M20 — favorites
err-favorite-label-invalid = Invalid favorite name
err-favorite-kind-invalid = Invalid favorite type
err-favorite-hotkey-invalid = Invalid shortcut
err-favorite-too-many = Too many favorites
settings-favorites-title = Favorites
settings-favorites-empty = No favorites yet.
settings-favorites-add = Add favorite
favorites-recent-title = Recent pairs
favorites-kind-source = Source
favorites-kind-destination = Destination
favorites-kind-pair = Pair

# FFM-M21 — portable mode
err-shell-portable = Shell integration is unavailable in portable mode
settings-portable-title = Portable mode
settings-portable-active = Portable mode is active. Settings, history, and journals are stored in { $path }.
settings-portable-keychain-warning = Cloud credentials are kept in an encrypted file on the portable drive, unlocked by a passphrase you choose — they are not written to this computer. If you forget the passphrase, the saved credentials cannot be recovered.

# FFM-M21 — portable credential store (age-encrypted file)
cloud-error-credentials-locked = Cloud credentials are locked. Unlock the credential file on this drive to use this backend.
cloud-error-credentials-bad-passphrase = That passphrase does not open the credential file.
cloud-error-credentials-empty-passphrase = Enter a passphrase.
cloud-error-credentials-not-portable = This install keeps credentials in the system keychain, so there is nothing to unlock.
portable-credentials-title = Portable cloud credentials
portable-credentials-unlock-body = Enter the passphrase that protects the credential file on this drive.
portable-credentials-create-body = Choose a passphrase to protect cloud credentials on this drive. It cannot be recovered if you forget it.
portable-credentials-passphrase-label = Passphrase
portable-credentials-unlock-action = Unlock
portable-credentials-lock-action = Lock


# FFM-M24 — launch at login
err-autostart-portable = Launch at login is unavailable in portable mode
err-autostart-failed = Could not change the launch-at-login setting
settings-autostart-label = Start Freally at login
settings-autostart-description = Starts minimized to the tray so shell hooks, shortcuts, watchers, and schedules are active from login.
settings-autostart-unavailable-portable = Unavailable in portable mode — a login entry would point at this removable drive.
settings-autostart-unavailable-platform = Launch at login is not available on this system.

# ===== Build 3 panel labels =====

action-edit = Edit
action-remove = Remove
action-save = Save
action-browse = Browse…
settings-tab-schedules = Schedules
settings-tab-queues = Drive queues
settings-tab-favorites = Favorites
settings-schedule-name = Name
settings-schedule-verb = Action
settings-schedule-verb-copy = Copy
settings-schedule-verb-move = Move
settings-schedule-manifest = File list
settings-schedule-destination = Destination
settings-schedule-when = Runs
settings-schedule-weekday = Day of week (0 = Sunday)
settings-schedule-hour = Hour
settings-schedule-minute = Minute
settings-affinity-name = Group name
settings-affinity-paths = Folders
settings-affinity-path-add = Add folder…
settings-favorites-name = Name
settings-favorites-kind = Type
settings-favorites-path = Folder
settings-favorites-destination = Destination

# FFM-M22 — screen-reader queue announcement
a11y-queue-status = { $running } running, { $done } done, { $failed } failed

err-favorite-id-invalid = Invalid favorite identifier

# Previously hard-coded in the Svelte markup, so they stayed English
# in every locale. Product names (Freally File Manager, PeerJS) and
# the IAM / TRIM / QR / ID initialisms are intentionally untranslated.
remote-account-name = Account name
remote-service-account = Service account
remote-client-id = Client ID
remote-secret = Secret (access key / password / token)
remote-job-name = Job name
remote-instance-size = Instance size
remote-iam-role = IAM role / identity
pair-always-connect = Always connect to Mobile App
pair-broker-url = PeerJS broker URL (blank = public default)
pair-devices-heading = Paired devices
pair-onboarding-title = Get the Freally File Manager mobile companion
pair-onboarding-loading-qr = Loading QR…
sanitize-confirm-backup = I confirm I have a backup of any data I want to keep
sanitize-model-mismatch = Drive model name does not match.
sanitize-trim-heading = Free-space TRIM
details-avg-speed = Avg speed
pair-onboarding-body = Follow your desktop's copy and move jobs from your phone over a private WebRTC link: pause, resume or cancel them, and run past ones again. Scan the QR below with your phone's camera to open the install URL in your browser, then tap "Add to Home Screen" — no App Store needed.
pair-onboarding-have-app = I have the app, pair now
pair-onboarding-later = Maybe later
pair-no-device-warning = Auto-connect is on, but no phone is paired yet. Install the Freally File Manager mobile PWA on your phone (scan the QR below with your camera), then click "Start pairing" so the desktop knows where to dial.
pair-desktop-peer-id = Desktop peer-id:
sanitize-probe = Probe capabilities
sanitize-run = Run sanitize
sanitize-run-trim = Run free-space TRIM

## The copy handler (2026-11-17)
settings-shell-integration = Shell integration
settings-register-copy-handler = Register copy handler
settings-register-copy-handler-hint = Handle drag and drop with the left mouse button, and Copy and Paste in Explorer.
settings-default-copy-handler = Use Freally File Manager as the default copy handler
settings-copy-handler-scroll-lock = Only when Scroll Lock is off
copy-rivals-title = Another copy handler answers first: { $names }
copy-rivals-lead = Freally File Manager is now your default copy handler, but this one takes Explorer's copies before it can.
copy-rivals-remove = Remove it, Freally File Manager copies
copy-rivals-remove-hint = { $names } stays installed. To make it the default again, turn its own option back on. Explorer restarts to finish.
copy-rivals-permission = Windows asks for permission first.
copy-rivals-keep = Not now
copy-rivals-keep-hint = { $names } may still take Explorer's copies first.
copy-rivals-working = Removing it. Windows may ask for permission, then Explorer restarts.
copy-rivals-done = Removed. Freally File Manager does Explorer's copies now.
copy-rivals-failed = Could not remove it: { $error }
settings-win11-menu = Windows 11's first right-click menu
settings-win11-menu-hint = Without it, Freally's entries are under “Show more options”. Adding it asks Windows' permission once.
settings-win11-menu-on = In the first menu
settings-win11-menu-off = Under “Show more options”
settings-win11-menu-add = Add
settings-win11-menu-remove = Remove
settings-win11-menu-failed = Could not change Windows 11's menu: { $error }
settings-jobs-at-once = Jobs at once
settings-jobs-at-once-hint = The others wait, queued, and start in order. 0 runs every job at once.

## The main window (2026-11-17)
history-status-succeeded = Done
history-status-failed = Failed
history-status-cancelled = Stopped
history-status-running = Running
history-remove = Remove from history
window-jobs-count = Jobs: { $count }
window-running = Running
window-jobs-in-line = Jobs in line
window-stop = Stop
window-unattended = Unattended
window-unattended-hint = Ask nothing while this job runs: a file already there, or one that fails, is skipped
window-verify-when-done-hint = When this job ends, compare every copied file with its source
window-speed-graph = Copy speed over time
window-files-done = Copied
window-file-progress = The file being copied
window-total-progress = The whole job
window-new-job = New job
window-restarted = Started again
window-clear-history = Clear history…
window-clear-history-confirm = Remove every job from the history? The files themselves stay.
window-tab-files = File list
window-tab-target = Target
window-tab-options = Options
window-tab-status = Status
window-tab-log = Log
window-job = The job
window-source = Source
window-target = Target
window-no-files = No files added
window-no-target = No target
window-actions = Job actions
window-copy = Copy…
window-move = Move…
window-test = Test
window-verify = Verify
window-tabs = The job’s views
window-target-browse = Browse…
window-target-placeholder = Type or paste a folder
window-free = { $size } free
window-target-star = Keep as a favorite
window-target-favorites = Favorites & recent
window-target-none = Favorites and recent targets show here.
window-target-open = Open in the file manager
window-target-open-none = No folder window open.
window-target-drives = Drives
window-drive-free = { $free } / { $total } free
window-drive-used = Space used
window-options-along = Copy along
window-options-data = Data
window-options-times = Timestamps
window-options-attributes = Attributes and permissions
window-options-sparse = Sparse files stay sparse
window-options-motw = Downloaded-from mark
window-options-forks = Resource forks
window-options-security = Security
window-options-acl = Access lists (ACL)
window-options-owner = Security metadata
window-options-selinux = SELinux labels
window-options-transfer = Transfer
window-options-exists = If a file exists
window-options-exists-ask = Ask me
window-options-exists-skip = Skip it
window-options-exists-overwrite = Overwrite it
window-options-exists-newer = Overwrite if older
window-options-exists-both = Keep both
window-options-exists-identical = Skip if identical, else ask
window-options-hash = Check with
window-options-hash-off = No check
window-options-buffer = Buffer
window-options-threads = Threads
window-options-auto = Auto
window-options-locked = Locked files
window-options-locked-retry = Try again
window-options-locked-snapshot = Copy from a shadow copy
window-options-flush = Write to the disk before finishing
window-options-hint = These apply to the next job you start here. Save as default makes them every job’s.
window-options-save-default = Save as default
window-options-reset-default = Reset to default
window-options-saved = Saved as the default for every job.
window-files-all = All
window-files-copied = Copied
window-files-skipped = Skipped
window-files-failed = Failed
window-files-filter = Show
window-files-none = No files to show.
window-files-more = Showing the first { $shown }.
window-status-state = State
window-status-started = Started
window-status-elapsed = Took
window-status-files = Files
window-status-bytes = Size
window-status-speed = Speed
window-status-left = Time left
window-status-error = Last error
window-status-finished = Finished
window-status-failed = Failed files
window-status-hash = Checked with
window-status-running = Jobs running
window-status-errors = Errors
window-log-none = Nothing went wrong.
window-history-column = History column
window-compact = Compact view
window-compact-idle = Nothing copying
window-compact-in-flight = Files in flight
window-compact-none = No file in flight
window-compact-expand = Expand
paste-chooser-system-mac = Finder
paste-chooser-system-mac-hint = Finder’s own copy
paste-chooser-system-linux = Your file manager
paste-chooser-system-linux-hint = The file manager’s own copy

# Asked before an action that cannot be undone (S-68)
snapshot-forget-confirm = Forget this snapshot? It can no longer be restored.
repo-prune-confirm = Keep the newest { $n } snapshot(s) and forget the rest? Pinned snapshots are kept.
repo-key-remove-confirm = Revoke the access key “{ $name }”? It can no longer open this repository.
remote-remove-confirm = Remove the backend “{ $name }” and its saved credentials? The files stored there are not touched.
backup-source-remove-confirm = Remove this backup source? The snapshots it already made stay in the repository.
schedule-remove-confirm = Remove this schedule? It is taken off the system's task scheduler too.
settings-profile-delete-confirm = Delete the profile “{ $name }”?
resume-discard-one-confirm = Don't resume this transfer? Its progress is discarded, and it cannot be resumed later.
resume-discard-all-confirm = Discard every interrupted transfer? None of them can be resumed later.

# Settings ▸ Accessibility (2026-12-05)
settings-tab-accessibility = Accessibility
settings-accessibility-hint = Colours that carry a meaning are repainted for the mode you choose; every meaning also has a word or a mark.
settings-color-vision = Colour vision
settings-color-vision-none = Standard
settings-color-vision-red-green = Red-green
settings-color-vision-blue-yellow = Blue-yellow
settings-color-vision-mono = Monochrome
settings-contrast = Contrast
settings-contrast-system = Follow the system
settings-contrast-normal = Normal
settings-contrast-high = High
settings-motion = Motion
settings-motion-system = Follow the system
settings-motion-on = Reduced
settings-motion-off = Full
settings-text-size = Text size

# Roadmap 17.5aj — the copy chain: each copy from Explorer its own small panel.
chain-panel = A copy in the copy chain
chain-waiting = Waiting for its turn on this drive
chain-copying = Copying
chain-moving = Moving
chain-copying-verifying = Copying { $copied }% · Verifying { $verified }%
chain-paused = Paused
chain-done = Done
chain-done-problems = Done, with problems to look at
chain-failed = Failed: { $reason }
chain-cancelled = Cancelled
chain-files = { $done } of { $total } files
chain-progress = Progress
chain-move = Move the chain (drag, or use the arrow keys)
chain-expand = Show in the full window
chain-close = Close
chain-cancel = Cancel the copy
chain-show-problems = Show what went wrong
chain-in-window = This copy is shown here from the copy chain.
chain-restore = Back to the chain

# The owner's choices, 2026-12-05: S3, R2, B2 and Google Cloud Storage held (docs/legal-review.md).
remote-kind-held = Not available: this service signs its requests with a patented method

# A copy a crash cut short (the owner's choice, 2026-12-05: its re-run finishes it).
status-interrupted = Interrupted
history-status-interrupted = Interrupted: run it again to finish
