# Bug fixes: Freally File Manager

Every bug fixed in Freally File Manager, newest first: what broke, why, and how it was fixed, in the
words of the commit that fixed it, with its hash and date. Part of the changelog.

Gathered from the history by Freally Bugs' `fixes/harvest.py` (the owner, 2026-12-03:
*"i need all my repos/apps bug fixes to be somewhere and how i fixed them, like the
cause and everything as a part of my changelogs"*). It is run again after each fix;
a fix's commit says what broke, why, and how it was fixed.

395 fixes, the newest on 2026-12-07.

## 2026-12

### Fix: the app leg stopped the owner's own copy-handler loader, and the follow test checked a row the list does not follow

`5cd397e8`, 2026-12-07

Found 2026-12-07 in the whole app leg on the day's release build, the owner
at his PC.

(the rest: `git show 5cd397e8`)

### Fix: the drive probe of the system drive needed an administrator, so Auto never gave an NVMe C: its eight workers

`d9675b88`, 2026-12-07

Found 2026-12-07 in the owner's race against Robocopy and Windows: the
topology probe of the owner's C: (a KIOXIA NVMe, which Windows reports as
NVMe) came back "Other, unknown", while his two USB drives probed right.
The probe opened the volume (\\.\C:) for reading, and Windows grants that on
the system drive only to an administrator; the open failed, the probe fell
back to its conservative default, and Auto's worker count (17.5ak lever 3,
eight NVMe to NVMe, measured 3 % on tiny files and 15 % on a mixed tree)
never took effect on his PC. Also every per-drive table keyed on the
system drive (buffer sizes, queue depth) read the fallback.

Fix: the volume is opened with no access at all; IOCTL_STORAGE_QUERY_PROPERTY
needs none. After it, C: probes as NVMe/SSD and Auto gives C: to C: eight
workers; the USB drives are unchanged (the T7 USB/SSD, the easystore
USB/hard disk).

Test watched failing first, without an administrator's rights:
topology::tests::the_system_drive_is_probed_without_an_administrators_rights
(the temp folder's volume must answer the storage query). The platform's
151 library tests pass; clippy and fmt clean.

### fix: a job asked its drives for a worker count on the async runtime, and for a single file too (the night's review)

`0cc56ed7`, 2026-12-07

What broke: since ba512ce2 (Auto's worker count from each job's own
drives), run_one called freally_platform::topology::tree_workers_for for
every job, directly on the async runtime. Its probe opens the folder and
the volume and asks the driver: blocking calls, cached per volume only
after the first answer. A share that doesn't answer (a sleeping NAS, an
unreachable server) holds a runtime thread for the whole SMB timeout, and
it did so even for a single file, which has no tree workers at all.

Found by the session's own review of the night's code, in slices
(/simplify, /code-review, /security-review), slice 2.

The fix: tree_workers_by asks the drives only for a folder with no count
named, and on a blocking thread (spawn_blocking); a single file takes the
default without asking; a named count wins without asking.

Test: runner::preflight_tests::
the_drives_are_asked_only_for_a_folder_and_never_on_the_runtime, a
current-thread runtime that records the thread the drives are asked on and
panics if asked for a single file or a named count. Watched failing first
(asked on ThreadId(4), the runtime's own), then green; the crate's 511
library tests pass, clippy -D warnings clean.

### fix: cargo-audit and cargo-deny red on GitHub (serde_json 1.0.149 under two RustSec advisories published 2026-12-06)

`97a20b08`, 2026-12-07

What broke: GitHub's run 47793817022 on b803453a went red on cargo-audit
and cargo-deny; the run before it (ed24e328, 08:06 UTC) had both green.

Why: two advisories against serde_json 1.0.149 were published on
2026-12-06: RUSTSEC-2026-0649 (deserializing a RawValue from a Map skips
JSON validation) and RUSTSEC-2026-0650 (parsing a Value from untrusted
input can overflow the stack). Both are patched in 1.0.157.

The fix: serde_json 1.0.149 -> 1.0.157 in the workspace's Cargo.lock and
in the four plugins' own locks (dedup-warning, notify-discord, notify-ntfy,
organize-by-exif); nothing else moved. cargo-vet's exemption moved with it
(supply-chain/config.toml), and THIRD-PARTY-NOTICES.md regenerated (the
new release's manifest lists no authors, so that column is empty; its
licence, MIT OR Apache-2.0, is unchanged).

(the rest: `git show 97a20b08`)

### fix: the app leg took the owner's right-drag entries away (its Explorer test judged his entries by the paste command alone)

`81f049be`, 2026-12-07

What broke: tonight's full app leg (2026-12-07 03:25) left the owner's
Explorer entries gone: his right-drag handler (Freally.Drop and its CLSID,
pointing at his own shell DLL) and his Freally.Paste key. Found by saving
them with reg export before the leg and comparing after: all three gone.
Put back from that copy the same night, checked identical.

Why: @shell.explorer-entries decided "the owner had entries" from the paste
command alone. His paste command was missing but his right-drag entries
were not, so it treated him as having none, and its --unregister-shell
afterwards removed everything. When he did have a paste command it left the
leg's registration pointing at the leg's build instead. The copy handler's
choice, its program's path and its loader in the Run key were never saved
at all, and a --copy-handler loader started by the leg's tests outlived it
(it blocked the next leg from starting until stopped by its PID).

(the rest: `git show 81f049be`)

### fix: the small-files speed floor timed its one-at-a-time copy once, last, after 3,600 new files (red on GitHub's Windows runner)

`b34db2b4`, 2026-12-07

What broke: run 47761041966 on GitHub's Windows runner failed
phase_17_5q_small_files: the engine's single-file copy, one file at a
time, took 1.32 s for 400 files against the system's 180 ms (past the
test's 4x allowance), while both tree copies beat the system's copy
(2,396 and 2,077 files/s against 2,226).

The cause: the test times its other three paths in rotation, best of
three, because the virus scan still reading the files just written slows
whatever comes next (2026-12-05). The one-at-a-time step was left out of
it: timed once, last, straight after 3,600 new files. On this PC it is 1.6
to 1.8 times the system's copy; nothing in the night's changes touches a
single file's copy per file (the volume memory is asked once a folder).

The fix: the one-at-a-time copy joins the rotation (four steps, four
rounds, each path in each place once) and keeps its best round, as the
others do. Green here: one at a time 704 ms against the system's 400 ms.
It could not be watched failing here: the slow round is the runner's.

Also: the night's log (two per-file looks kept, and why) and the
overnight block's GitHub line.

### fix: clippy red on the full-speed test helper (bool::then with a closure)

`2cbb3cba`, 2026-12-06

What broke: clippy -D warnings (GitHub's clippy + test gate) refused
full_speed.rs's test helper, `(ok != 0).then(|| …)` on a cheap value
(unnecessary_lazy_evaluations).
The cause: c72a07e7 was committed before clippy ran on it.
The fix: then_some. Clippy with GitHub's settings is clean on
freally-platform, freally-cli and freally-ui (all targets); rustfmt clean.

### fix: rustfmt red on the volume test and the full-speed module (lines too long)

`611e3b14`, 2026-12-06

What broke: 0f1269f7's new test and c72a07e7's new module each had a line
past rustfmt's width, so GitHub's rustfmt gate goes red on 56ece3f8.
The cause: both were written without running cargo fmt before the commit.
The fix: rustfmt on both files; cargo fmt --all -- --check is clean.

### fix: more copy workers made a copy of small files slower (a folder's volume asked by walking its path)

`0f1269f7`, 2026-12-06

What broke: on 10,000 files of 4 KB the engine took 6.3 s with 4 workers,
6.6 s with 8 and 9.0 s with 16. More workers were slower.

The cause: before each file the engine asks which volume its folders are
on. The answer is remembered for each folder, but asking meant
GetVolumePathNameW, which opens every folder up to the drive's root looking
for a mount point: 2.45 ms an ask on a folder ten deep. Every worker that
reached a new folder at the same moment asked it. Sampled call stacks of a
16-worker copy put about 280 samples in that walk against about 520 in the
copy itself.

The fix: ask_volume reads the serial and the file system from the folder's
own handle (GetVolumeInformationByHandleW, 0.064 ms) and walks the path
only when the folder can't be opened (not made yet). The handle also
answers for where a junction's files really land.

The test, watched failing first: a folder that exists is answered with no
walk up its path, and with the walk's own answer; a folder not made yet is
still answered by its path.

Measured (median of three, the same run): 16 workers 9.20 s to 6.08 s
(34 % faster), 8 workers 7.36 to 6.28 s, 4 workers 8.11 to 7.78 s.

### Bug-fix log harvested: the WebDAV/HTTP DNS-rebinding fix

`2bc9411a`, 2026-12-06

### fix: WebDAV and plain HTTP with no password on loopback answer only this computer's name (DNS rebinding)

`82083a0d`, 2026-12-06

Cause: found by the closeout's review (2026-12-05): loopback alone doesn't
keep a page out; a page open in the person's browser can give a name of its
own that resolves to 127.0.0.1 (DNS rebinding) and read the answers. The S3
server got its guard that night; these two hadn't.
Fix: with no password on a loopback address, dav_fallback refuses a request
whose Host isn't localhost or a loopback address
(addressed_to_this_computer, sharing S3's names_this_computer). A browser is
a rightful client here, so Origin isn't refused as on S3. A server with a
password, or one put on the network (warned at its start), is unchanged.
Test: host_tests::a_page_giving_its_own_name_is_refused_with_no_password,
watched failing first (200 for attacker.example), and
a_server_on_the_network_or_with_a_password_keeps_its_names; the crate's 44
unit and 15 end-to-end tests pass, clippy -D warnings clean.

### fix: the ticker test waits for its ticks instead of a fixed 40 ms (GitHub's macOS runner)

`c0a85636`, 2026-12-06

Cause: the test slept a fixed 40 ms during a call and wanted more than 5
ticks of a 1 ms ticker; on a busy macOS runner a 1 ms sleep runs long,
and it saw 4. Timing, not the ticker.
Fix: during the call it waits up to 2 s for more than 5 ticks; the idle
checks before and after are unchanged, so it still proves the ticker
runs only while a call is in flight. Verified by GitHub's three runners
(not built here: another session's heavy build holds this PC).

### fix: GitHub's macOS and Windows runners go green: a deep tree that fits macOS's paths, the right-drag test in the long folder name

`969a08a9`, 2026-12-06

- macOS: a_deep_tree_is_walked_without_the_call_stack built 1,000 levels
  of d/, a 2,000-byte path; macOS refuses any over 1,024 (PATH_MAX:
  "File name too long"). There it is 400 levels on a 64 KiB stack, as
  strict as 1,000 on 128 KiB (about 160 bytes a level; the old recursive
  walk's frame held two metadata records, a directory handle and four
  paths). Elsewhere unchanged.
- Windows: the runner's temp folder is named by its short name
  (C:\Users\RUNNER~1\...), and the right-drag test expected that name
  while the shell hands the extension each item's long name, which the
  app passes on, rightly. The test now works in the long name. Watched
  failing here first with the temp folder under a short name (HAVOCS~1),
  then passing with the short and the long one.

### fix: cargo-vet goes green: the exemptions follow the dependencies as they are now

`62d57ee6`, 2026-12-06

Cause: the dependencies moved on (updates since the exemptions were last
written) and supply-chain/config.toml still exempted the old versions.
Fix: cargo vet regenerate exemptions, the project's existing policy brought
up to date; imports.lock refreshed from the audits it already imports.
Test: cargo vet --locked: Vetting Succeeded (219 fully audited, 84 partially
audited, 808 exempted); the owner's addresses checked absent from supply-chain/.
GitHub's runners now go fully green (the owner, 2026-12-06).

### Public: bug reports file in this repository's own issues, and the roadmap records the day it went public

`d85bad37`, 2026-12-06

Freally File Manager went public on 2026-12-06 at the owner's word. A public
app's issues go to its own repository (the owner's rule of 2026-12-03): the
Report dialog's GitHub issue now opens freally-file-manager/issues/new, not
the fleet's shared inbox (bugreport.rs ISSUES, GITHUB_NEW_ISSUE; the test
a_report_goes_to_an_inbox_anyone_can_file_in changed first to the new
address, which the old constant fails). The roadmap's next-session block says
what was done and what is left: GitHub's three free runners made green, and
his Support request for the 37 old pull-request refs. The fleet-wide CI rule
(GitHub's free public runners first, every repository) with his words.

### fix: the local Linux runner goes green on a Windows host: the helper staged, inode flags read on ext4, a container's / said for what it is

`3828ba68`, 2026-12-06

What broke (the local Linux runner, GitHub's minutes being used up, 08:15):
1. stage-helper: "could not copy helper ... Operation not permitted": the
   Windows folder mounted at /work refuses the permission bits
   std::fs::copy sets, leaving a 0-byte file.
2. worm::tests::linux_reads_a_files_inode_flags: "FS_IOC_GETFLAGS: ENOTTY":
   its temp file was made in the crate's folder, the Windows mount, which has
   no Linux inode flags.
3. sanitize_commands::tests::the_linux_system_disk_is_never_wiped: in a
   container / is an overlay with no disk behind it, so the disks behind /
   came back empty and the test asserted some.
Fix: stage_copy writes the bytes alone when the copy is refused for
permission (any other error stays one); the inode test takes the temp folder,
which run-parity.sh points at the target volume (the container's own ext4);
with no disk behind / the test checks the guard's fail-closed answer (no disk
is wiped) instead. GitHub's Linux runner, a real ext4 machine, still checks
the disk path.
Test: a_refused_copy_writes_the_bytes_alone (xtask 37 passed, clippy clean);
ci:linux again: 6 of 6 gates green (test 483 s); ci:local --only stage
helper and fmt green.

### fix: a chained copy that asks before its panel listens is shown in the main window, and its panel stays marked

`8f3a3e45`, 2026-12-06

What broke (the app leg, 2026-12-06 04:20 and 04:37, @window.copy-chain's
second test): the question appeared, but the chain never showed the copy in
the main window (expanded [] where [58] was meant), and after Skip the panel
read "done", not "done-problems".
Cause: the copy failed on its first file before its panel had loaded; the
panel's own ask (expand on error-raised) and its trouble mark both listened
for events that had already gone, and its end ("completed") was dropped
while it did not yet know its copy. After a cold paste the main window is
hidden, so the question would have waited where no one could see it.
Fix: the main window, which holds every question, shows the chained copy a
question waits on (waitingToBeShown, on a question and on every chain
change, one copy at a time); the panel marks its copy troubled when a
question about it is answered (error-resolved, collision-resolved), which
comes after it listens; "completed" goes through update(), which looks a
not-yet-known copy up first.
Test: copy-chain.test.ts "a question waiting on a chained copy" and
chain-panel-words.test.ts "marks a copy whose question it missed", both
watched failing first; vitest 391, …

(the rest: `git show 8f3a3e45`)

### fix: a copy-chain panel says its status in words, and learns of a copy it looked for too early

`1b9264c8`, 2026-12-06

What broke (the app leg's re-run, 2026-12-06): @window.copy-chain read the
third panel's status as " {chain-waiting}", its translation key; the next
test found three panels left where it expected one.
Cause: the status line is a $derived of the copy's phase, and t() reads the
translations unwatched; they load a moment after the panel, so a copy whose
phase never changed (waiting its turn) kept the key, a running one hid it
behind its progress. And a panel's update() did nothing until it knew its
copy: one whose first look came before the copy was in a queue passed over
every event about it, its cancel included.
Fix: the status reads $i18nVersion, so it is said again once the
translations arrive; update() looks an unknown copy up again, then applies
the event.
Test: chain-panel-words.test.ts, both cases watched failing first (the
panel mounted against a mocked bridge: "Waiting its turn", not the key; a
cancel heard after a too-early look leaves the chain).

(the rest: `git show 1b9264c8`)

### fix: the app leg never takes a copy-chain panel for the main window, names a test that leaves Explorer's copier changed, and slows the chain's copies enough to watch

`8537fba0`, 2026-12-06

What broke and why:
1. "no panel for job 55": at 512 KiB/s each 2 MiB copy ended in four
   seconds, so the first said Done and left before the test looked at it.
2. Then "Target page ... closed" and a History button never found: the
   worker Playwright restarts after a failed test picked "the main window" as
   any tauri.localhost page not the drop stack, chooser or intro, and the
   chain's panels (chain.html) are such pages: it took a panel, which then
   closed.
3. The restart pass's cold paste found Explorer's copier set to "freally"
   in the profile and rightly showed no chooser: some main-pass test left it
   changed (not yet named).
Fix: the three main-window pickers (fixtures.ts, scripts/lib/app.mjs,
intro spec) skip chain.html; the chain spec's cap is 64 KiB/s (half a minute
a copy); the guard reads the copier before and after every test and fails
one that leaves it changed, naming both values; the restart pass sets the
profile's copier to "ask" before its cold paste, as the intro pass resets its
record. Proved by the re-run of the red specs.

### fix: the site no longer writes the old name inside "a copy that ends cleanly", and every language's changelog keys follow the English order

`a6d94972`, 2026-12-05

What broke (ci:local 2026-12-05 22:30): tonight's copy-chain paragraph and
changelog line said "A copy that ends cleanly", which the site's
never-written-words test (case-insensitive, the app's former name) rightly
caught; and the interrupted-job block recovered earlier tonight was inserted
after the Settings block, not where en.json has it.
Fix: "A clean copy says Done ..." in the documentation, both changelogs and
their 17 translations (re-keyed, never lost: saved first); every language's
changelog keys put in en.json's order.
Test: node --test scripts/site.test.mjs 40 of 40; ci:local --only="site: tests"
green; build-docs-site --check current.

### fix: the copy handler's drop test compares paths as the same file, so GitHub's 8.3 temp name passes

`80c808c1`, 2026-12-05

What broke (run 47600714212, 2026-12-05): the hand-off's arguments came back
as C:\Users\runneradmin\AppData\Local\Temp\... while the test expected
C:\Users\RUNNER~1\AppData\Local\Temp\...: the same folders.
Cause: tempfile's path on the runner carries the 8.3 short name; the shell
hands over the long form. The test compared the paths as text. Never the
app: the next of the runner's temp-folder reds the handoff named.
Fix: the four fixed arguments compared exactly, the destination and the file
compared as the same file (canonicalized), as phase_07b_shellext_invoke.rs
already does. Watched failing on the runner; compiled and clippy-clean here;
the next Windows run proves it.

### fix: the copy chain shows one copy in the main window at a time, and a panel that can't open shows its copy there

`942de245`, 2026-12-05

What broke (the closeout's review, 2026-12-05): copy A expanded (the hidden
main window brought up for it), then copy B; sending A back to the chain hid
the main window while B was still out of the chain, so B could be seen
nowhere. And a panel whose window couldn't be made left its copy running
with nothing on screen, the error in a hidden window.
Cause: expanding added to a set of expanded copies without sending the first
back, and the window was hidden for whichever copy had brought it up; the
failed window build only forgot the copy.
Fix: expand() and restore(), pure steps over the chain: expanding a copy
sends any other back, and a window the chain brought up stays up for the copy
it now shows; a failed panel shows its copy in the main window, as before the
chain (show_in_main, shared with Expand). Also relayout always tells the
windows, so forget no longer told them twice.
Test: expanding_a_second_copy_sends_the_first_back_and_the_window_stays_for_it
(watched failing on the old rule), a_window_the_person_had_open_stays_open,
only_a_chained_copy_expands; clippy -D warnings clean.

### fix: the S3 server refuses a web page's request, now that it has no password

`9c464e78`, 2026-12-05

What broke: the closeout's review (2026-12-05) of the owner's choice of the
same night ("S3 server open on this PC only"): with the SigV4 check removed,
loopback alone kept nothing out. A page could post a form at 127.0.0.1 (a
DeleteObjects POST needs no preflight), or give a name of its own that
resolves here (DNS rebinding) and read and write as if same-origin.
Cause: the signature had been the only thing a page couldn't forge; nothing
looked at who was asking.
Fix: authorize() refuses a request a browser made (an Origin or a
Sec-Fetch-Site header; the AWS command line, rclone and S3 libraries send
neither) and one whose Host is not this computer's own (localhost or a
loopback address, with or without a port).
Test: a_request_from_a_web_page_is_refused,
a_request_addressed_to_another_name_is_refused (both watched failing on the
old code), this_computers_own_programs_are_served; the server's 42 lib tests
and phase_48_server's 15 pass.

### Site and changelog: the copy chain, the night's fixes, and the S3 server refusing web pages, in 18 languages

`dcfb7421`, 2026-12-05

The copy chain (17.5aj) was in no changelog: [Unreleased] gains it under
Added, and the documentation's Right-click menus section a paragraph on it
(docs.shell.p4). Fixed: Settings losing a change made as it opens, a cut-short
job left Running in History, Settings ▸ Accessibility reaching every window.
The S3 line says it refuses any request a web page makes. The site's Markdown
can't nest italics in bold, so "Running" in that bold line is plain. All 17
other languages translated (1 key, 5 changelog blocks); node
scripts/build-docs-site.mjs --check: current, 275 keys in 18 languages, 143
changelog blocks.

Also the roadmap's LEGAL REVIEW mirrors the record rule's reach (relayed by
Freally OS, his words: "especially the apps on the freallyproducts.com website
and the website itself"; "and any public repos of mine that are agpl-3.0
licensed"; "and dual-licensed").

### fix: Settings ▸ Accessibility reaches every window, the copy chain's panels, the paste chooser and the drop stack too

`b6c9329a`, 2026-12-05

What broke: the closeout's review (2026-12-05) found the windows other than
the main one followed the saved theme but never the person's Accessibility
settings: the copy chain's panels, the paste chooser and the drop stack kept
100 % text, full colour and every motion whatever was chosen (the fleet's
rule: really good accessibility, every screen).
Cause: Settings ▸ Accessibility (20b41c5) applied itself through the main
window's stores; followSavedTheme, which the other windows use, read the
theme only.
Fix: followSavedTheme applies the saved accessibility too, at the window's
start and whenever it comes forward.
Test: secondary-theme.test.ts "takes Settings ▸ Accessibility too" (watched
failing first), and every window's entry, the chain's included, follows it.

### fix: the app leg's intro pass opens on a first run again, and its coverage reads what it ran

`4a5aeccf`, 2026-12-05

What broke (the leg of 2026-12-05 19:52, the first since the intro plays on
the first run only):
1. @look.intro: "the intro's window opened" false. The main pass's own first
   start was the profile's first run: the intro played there, unwatched, and
   was recorded (FreallyData/splash.json "seen": true), so the intro pass,
   reopening that profile, rightly showed none.
2. 31 coverage claims of splash_seen / splash_finished no test called: Settings
   called splash_seen only for the Skip setting, removed on 2026-12-04.
3. The intro pass's ledger was empty (calls: [] for both its tests), while
   every other test's had its calls. Tauri's bridge goes over postMessage for
   good once one request of a window fails, and the intro pass attaches in
   the app's first second; postMessage sends no request a test can hear.
4. shell.explorer-entries "no test of it passed": under --own-target it skips
   by design, saying the entries are the owner's, and the check counted every
   skip as a hole.
Fix: e2e-app.mjs sets the record back to "not yet seen" (overwritten, never
removed) before the intro pass; the stale claims are gone from coverage.json;
fixtures.ts's invoke() notes its command in …

(the rest: `git show 4a5aeccf`)

### fix: Settings no longer loses a change made just as it opens

`22aba714`, 2026-12-05

What broke: the release app's leg (2026-12-05 19:52, @settings.forensic):
after the second opening's OK, provenance.enableByDefault was still true,
and every later copy of the run wrote a manifest.
Cause: the dialog stays mounted while closed and kept its last copy of the
settings, so it showed that copy at once on the next opening; the fresh read
(one per opening, since 2026-11-17) landed a moment later and put the switch
back; OK, finding nothing changed, saved nothing. A person quick enough loses
a change the same way.
Fix: the copy and what is saved are forgotten when Settings closes, so the
next opening shows Loading until its read lands; an action's save that lands
after the close no longer rebuilds a partial copy.
Test: settings-fresh-on-open.test.ts (watched failing first); the app leg's
@settings.forensic proves it on the release build.

### 17.5aj the copy chain, and the owner's four patent decisions built (2026-12-05)

`1ce4fda6`, 2026-12-05

THE COPY CHAIN (roadmap 17.5aj; the owner, 2026-11-22): every copy Freally
takes from Explorer (a paste, a drag handed over, the chooser answered
"Freally") gets a small panel of its own (chain.html, ChainPanel.svelte,
copy_chain.rs), never the full window. The panels hang edge to edge from the
work area's top right at one width; dragging any panel's bar (or its arrow
keys) moves the whole chain; Expand shows the copy in the main window with its
files (the chain closes up) and Back to the chain puts it in its place; a
clean copy says Done for two seconds and leaves, one with errors, skipped
files or conflicts stays, marked, until closed; a question brings the main
window. No intro for a copy, cold or warm (splash::launch_may_play, tested).
Tests: copy_chain's layout/drag/anchor tests, copy-chain.test.ts, the app-leg
spec 73-copy-chain.spec.ts (@window.copy-chain) and the cold-paste restart
spec; 18 languages.

(the rest: `git show 1ce4fda6`)

### fix: xtask bench-vs clears only the bench folder under the destination it was named, never C:, D: and E:

`7da520a9`, 2026-12-05

C:, D: and E:, whatever destination was named.
Cause: purge_bench_residue walked a fixed list of drives; D: is often another
project's own drive (the Freally OS boot stick, which no other project
touches), found by the TASK-DOCS1 rebuild of PERFORMANCE_TUNING.md.
Fix: bench_residue() names only <FREALLY_BENCH_DST>/freally-bench-vs, and
nothing when no destination was named (the temp folder cleans itself); test
a_bench_clears_only_the_destination_it_was_named.

### fix: the small-files speed test times its three copies in a rotated order, so none always follows the system copy's burst

`9781eba0`, 2026-12-05

quiet tree copy 658 ms against the system's 265 ms; the floor is 2x).
Cause: each round ran the system copy, then the quiet tree copy, then the
progress tree copy, so the quiet copy always came straight after 400 new
files the virus scan was still reading: it lost every round, here (331 ms
against the progress copy's 266) and on the runner, though for a 4 KiB file
the two differ only in whether CopyFileExW gets its progress callback. It
failed here once too (ci-local 2026-11-22).
Fix: each round takes the three in another order, so each path takes each
place once, and the best of three is kept. Passes locally (2 tests, 2.5 s);
the hosted run confirms it.

### Legal check: the owner's rules and choices in the roadmap and the guide, the patent searches, and a gate that no longer lets a flag through

`e8af9f9f`, 2026-12-05

The owner's words of 2026-12-05 night, word for word, as THE LEGAL REVIEW
in docs/ROADMAP.md (and its handoff block), and in the build-prompts guide
where they change how every task list starts: the whole plan checked for
patents, copyright and trademarks before its first task; a background agent
for the code and plan, another for the patents; nothing built until he
chooses; royalty-free-to-all patents allowed.

His choices (dated, his words), each with its patent:
- the resume journal: "Design around now" (Apple US 2022/0365906, allowed);
- three-tree sync: "Keep it off by default" (Phase 52's plan now stays
  outside the sync-engine family of US 10,949,445);
- S3: "S3 server open on this PC only; hold S3 backends" (Amazon US
  11,356,457, SigV4);
- pairing: "Direct only, no relay" (Microsoft US 9,265,079).
The three that change code stay flagged in docs/legal-review.md until their
code lands. The three patent searches are kept in docs/legal/.

(the rest: `git show e8af9f9f`)

### Legal check (the owner's word, 2026-12-05 night): no one's brand in the pitch, every published test value and the site's fonts credited, a real producer's name out of the roadmap

`7b9acc38`, 2026-12-05

The first part of the whole-codebase check for patents, copyright and
trademarks (the patents follow). The owner's section goes first in the
handoff (docs/ROADMAP.md), word for word.

Cause: the README's first line, the installer's description (tauri.conf.json)
and the Flatpak, Chocolatey and winget manifests said the app "matches every
TeraCopy feature": another's name in this one's pitch, and a claim no one can
prove. Fix: each now describes the app in its own words. The README's MSRV is
1.97, as the workspace says.

Cause: the notices listed only shipped code. Fix: THIRD-PARTY-NOTICES.md
gains the test data (RFC 1321, FIPS 180-2, BLAKE3's vectors, xxHash, RFC 7636,
AWS's SigV4 examples) and the site's fonts (Inter, JetBrains Mono, OFL 1.1),
each with its source and terms; the notices' tests pin both (watched red).

Also: docs/ROADMAP.md described the retired intro's beat by a real producer's
name; removed at the tip. The same name and the old intro's sample-made files
remain in history (2026-11-17..30): recorded as open in docs/legal-review.md
and added to the scrub step of "Before going public", on the owner's yes.

### Third-party notices: every shipped crate and package credited, the .claude files with them, and a gate; the README's licence lines made true

`b78fe555`, 2026-12-05

Before going public (the owner's steps, 2026-12-05). THIRD-PARTY-NOTICES.md is
written from the lock files by scripts/third-party-notices.mjs (Freally
Sourcerer's xtask generator, ported to Node so no compile is needed): 1,008
crates the app, the privileged helper and Explorer's copy handler link (normal
dependencies only), the 28 packages the window and the phone companion run
(with what a build compiles in: Svelte, Vite, Workbox), their NOTICE files,
and what the repository holds from others that never ships: .claude/CLAUDE.md
(andrej-karpathy-skills, MIT, with its text) and the three skills
(Anthropic's frontend-design, Apache-2.0; Cloudflare's security-audit and
Next Level Builder's ui-ux-pro-max, MIT), each checked against its public
source. `--check` and its tests run in ci:local (watched red without the file).

Cause: the AGPL switch of 2026-12-04 left the README's "All Rights Reserved"
badge and a paragraph saying no permission is granted to use or copy the code.
Fix: the badge says AGPL-3.0-only, and the paragraph now points to the
third-party notices; the legal register records the notices and CLAUDE.md.

### fix: the window-picture pin names freally-bugs' rewritten commit, so a fresh checkout can fetch it

`b4d18707`, 2026-12-05

Cause: on 2026-12-05 freally-bugs' public history was rewritten (the address
scrub), so its tag window-picture-v1 moved from 8953980 to c8a888c; Cargo.lock
still named 8953980, which no branch or tag holds any more.
Fix: Cargo.lock names c8a888c0eb24a6c8ef82dcc008b28c544122a978. The crate's files
are byte for byte the same (diff -r of both checkouts); cargo fetch --locked passes.

### fix: the two ACL-count tests make their files in an ordinary folder

`a9baad72`, 2026-12-05

What broke: hosted run on e5cef90, clippy + test (windows-latest), the first
run to reach freally-platform: nt_acl's
a_files_own_entries_reach_its_copy_and_inherited_ones_stay_the_folders
("the two entries set above", left 5, right 2) and meta's
preserve_acls_reaches_a_copy_even_with_the_metadata_switch_off (left 4,
right 1).

Cause: each count is the set entries plus three, the runner's temp folder's
own entries, which a file made there took as its own once icacls touched it.
The same unusual folder as the OS error 1920 fixes before it.

Fix: these two tests take their folder under the workspace's
target/acl-test-tmp; their counts stay strict. The two ACL tests that passed
on the runner are unchanged.

Test: both pass here; clippy clean. The hosted Windows run proves the runner.

### fix: the last two smoke tests with an elevated copy use a plain folder too

`666a6b41`, 2026-12-05

What broke: hosted run on 622f994, clippy + test (windows-latest), once every
test of the helper crate itself passed: tests/smoke/phase_08_partials.rs:50,
"expected ElevatedRetryOk, got ElevatedRetryFailed { ... os error 1920 }".

Cause: as in 3dcbcc6 and 2b9863a, an elevated copy built under the system's
temp folder (here via TempDir::new), which on the runner has a component S-4's
no-link walk refuses; phase_17d_helper.rs's elevated_retry_copies_a_real_file
made its files the same way. Missed by the earlier sweep, which looked for
tempdir() only.

Fix: both take their folder under the workspace's target/helper-test-tmp.
Every test that runs an elevated copy now does; the others (a hash test, the
Unix root-proof tests) keep the system temp folder.

Test: phase_08_partials 6/6, phase_17d_helper 11/11 here; clippy clean for
Windows and x86_64-unknown-linux-gnu.

### fix: the helper program's and spawn tests' elevated copies use a plain folder too

`2b9863ab`, 2026-12-05

What broke: hosted run on 3dcbcc6, clippy + test (windows-latest), once the
library's two tests passed: crates/freally-helper/src/bin/helper.rs:333,
"expected ElevatedRetryOk after grant, got ElevatedRetryFailed { ... os
error 1920 }".

Cause: as in 3dcbcc6, an elevated copy built under the system's temp folder,
which on the runner has a component S-4's no-link walk refuses. The two spawn
tests (phase_17d_spawn.rs), which run for real on the elevated runner, made
their files the same way.

Fix: each takes its folder under the workspace's target/helper-test-tmp, as
the library's tests do (a small helper per file: the library's test helper is
not visible from a program's or an integration test).

Test: freally-helper's tests here (29, 7, 6, 11, 2 passed); clippy clean for
Windows and for x86_64-unknown-linux-gnu.

### fix: the junction test is Windows-only again, and its folder helper is on every OS

`a978f1fc`, 2026-12-05

What broke: hosted run on 3dcbcc6, clippy + test (ubuntu-latest): two E0425
errors; clippy stopped.

Cause: 3dcbcc6 inserted plain_tempdir() between the junction test's S-4 doc
comment and `#[cfg(windows)]` and the test itself, so the attribute gated the
helper (Windows-only) and the junction test, which runs `mklink`, lost its
Windows-only gate and its doc comment. Windows compiled; Linux did not.

Fix: the helper above the test's own header, ungated; the S-4 doc comment,
`#[cfg(windows)]` and `#[test]` back together on the junction test. The diff
against the version before 3dcbcc6 is now only the helper and the two
tempdir lines.

Test: freally-helper's tests 29/29 here; `cargo clippy -p freally-helper
--tests --target x86_64-unknown-linux-gnu -- -D warnings` clean.

### fix: the elevated helper's two copy tests make their folders where no link sits above them

`3dcbcc68`, 2026-12-05

What broke: hosted runs on 18535a2 and 53da13c, clippy + test (windows-latest):
"ElevatedRetryFailed { localized_key: \"err-path-escape\", message: \"The file
cannot be accessed by the system. (os error 1920)\" }"; they pass here.

Cause: S-4 (fc6c2e0) makes the elevated copy refuse a link or junction
anywhere on either path; these tests built their files under the system's
temp folder, and the runner's has a component the no-follow walk cannot open.
The rule is right; the tests' base was not plain.

Fix: the two tests take their folders under the workspace's own
target/helper-test-tmp (named without `..`, which the helper also refuses).
The rule itself is unchanged. Whether real users' redirected folders meet the
same refusal is a question for File Manager's session (the fleet handoff).

Test: freally-helper's tests 29/29 here, clippy clean; the hosted Windows run
proves the runner.

### fix: the installer's licence is the AGPL in paragraphs again, as the MSI dialog needs

`94eb5725`, 2026-12-05

What broke: phase_16_package (hosted Linux run on 53da13c, and ci:local):
"installer-license.txt paragraph 0 differs from LICENSE".

Cause: the licence switch (aee87c2, 2026-12-04) copied the new AGPL LICENSE
into installer-license.txt verbatim, hard-wrapped at 72 columns; WiX turns
every line into its own spaced paragraph (6301a6c), so the installer would
have shown a gap after every line. Not seen sooner: cargo stops at the first
failing test program, and no hosted Linux run had happened since.

Fix: installer-license.txt is LICENSE unwrapped by the test's own rules, one
line per paragraph, no blank lines (118 paragraphs).

Test: phase_16_package 11/11.

### fix: the instance-lock test says SKIP when a File Manager is already open on the desktop

`96e1887f`, 2026-12-05

What broke: ci:local (2026-12-05), rust: test: the only failure of the
workspace's tests, "first call should report first instance".

Cause: the instance lock (Local\freally-file-manager-instance-mutex-v1) is
per session; the owner's own File Manager held it, so this test process could
never be the first claimant.

Fix: when the first claim already finds the lock held, the test prints SKIP
and why, and stops; with no File Manager open it proves both claims as before.

Test: run beside the owner's File Manager: SKIP with its reason; the rest of
the gate: 496 of 497 in the crate and every other crate's tests passed.

### fix: the helper spawn tests say SKIP outside an elevated run, as S-17 made the pipe admin-only

`53da13c2`, 2026-12-05

What broke: ci:local (2026-12-05), `cargo test -p freally-helper --features
spawn-tests --test phase_17d_spawn`: elevated_retry_handshake_copies_file_non_elevated
and elevated_retry_denied_before_grant timed out waiting for the helper.

Cause: since fa8fb02 (Gemini's review, S-17) a Windows helper pipe admits
elevated processes only, with its own test that an unelevated one cannot
connect; these two tests start an unelevated helper, so outside an elevated
run the connection can never come.

Fix: on Windows each test first asks whether it runs elevated (`net session`
succeeds only then); if not it prints SKIP and why, and stops. An elevated
run (the hosted Windows runner, an admin shell) still proves the handshake.

Test: here, not elevated: both print "SKIP: the helper's pipe admits
elevated processes only (S-17)" and pass; the hosted Windows run proves them.

### fix: the unit tests stand in for Web Animations once, so a dialog's transition no longer fails the run

`97b2bbdd`, 2026-12-05

What broke: `pnpm test:unit` (2026-12-05): 70 files, 375 tests passed, 2
errors, exit 1, both while drop-staging-cancel.test.ts ran ("does not start
the cancelled transfer").

Cause: that test (B-66, 5e1d530) mounts DropStagingDialog, whose Svelte
transition calls element.animate(), and jsdom has no Web Animations; only two
other test files carried their own stand-in.

Fix: one stand-in that finishes at once, in tests/unit/setup.ts, for every
test file.

Test: `pnpm test:unit`, watched failing first (2 errors, exit 1), now exit 0.

### fix: the local-folder root's path-guard test uses a traversal as each OS spells one

`923fddd4`, 2026-12-05

What broke: hosted run on 18535a2, clippy + test (ubuntu-latest):
`validate_local_root(&dto(r"C:\backups\..\Windows")).is_err()` was false.

Cause: on Linux and macOS `\` is no path separator, so that string is one
odd file name there, not a way out of anything, and the guard rightly lets it
through; the test (S-49) used only the Windows spelling.

Fix: the test uses `/backups/../etc` off Windows and the Windows form on it.

Test: the test itself; it passes here, and the hosted Linux run proves the
other spelling.

### fix: the cross-volume test writes only to a volume the person names, never the owner's drives

`57778306`, 2026-12-05

What broke: ci:local (2026-12-05, 03:26): scenario_03_cross_volume_auto_overlapped
created D:\phase42-xvol-MEkXOr\phase42-xvol.dst (256 MB) on D:, which on the
owner's PC is FREALLYBOOT, Freally OS's own test stick (no other project
writes to it); it ran for half an hour on the slow stick until the run was
stopped. E:, next in its list, is a drive no session touches.

Cause: alt_volume_root() probed D:, E:, F: and G: in turn and took the first
that accepted a write.

Fix: only FREALLY_PHASE42_ALT_VOL, a volume the person names; otherwise the
scenario skips, saying how to give one.

Test: the scenario run alone: "SKIP: no second mounted volume found (set
FREALLY_PHASE42_ALT_VOL=<path> to override)"; nothing new on D:. The folder
the stopped run left on the stick is left there for the owner.

### fix: Rust sources check out with LF everywhere, so the tests that read their own source pass on Windows runners

`18535a2c`, 2026-12-05

What broke: hosted run on c8d8445, clippy + test (windows-latest):
crates/freally-chunk-remote/src/lib.rs:387, Option::unwrap on None.

Cause: GitHub's Windows checkout writes text files with CRLF, and about a
dozen tests read their own source with include_str! and find a function's
end by a newline-then-brace that a CRLF file never holds. c8d8445 fixed one
such test; the rest were waiting.

Fix: `*.rs text eol=lf` in .gitattributes. Every one of the 542 .rs files is
committed LF already, so nothing in the repository changes; only a checkout
that would have turned them CRLF now keeps them LF.

Test: the hosted Windows run (`git ls-files --eol '*.rs'`: 542 i/lf).

### fix: the Linux schedule smoke test asks for systemd's quoting, not the shell's

`fa36981c`, 2026-12-05

What broke: hosted run on c8d8445, clippy + test (ubuntu-latest):
tests/smoke/phase_14d_schedule.rs:194, `render.body.contains("'/path with space/spec.toml'")`.

Cause: 02f349f (Gemini's review, S-38) made the systemd unit quote its path
as one `ExecStart=` word in systemd's own double quotes (`ExecStart=` is not a
shell; bash single quotes could split or merge arguments), with a unit test of
its own; this smoke test, which runs off Windows only, still asked for the old
single quotes, and no hosted Linux run had happened since.

Fix: the smoke test asks for "/path with space/spec.toml" in double quotes.

Test: the smoke test itself on the hosted Linux run; the renderer's own S-38
unit test already holds the same form.

### fix: SECURITY.md says the supply-chain gates again, and drops two stale "follow-ups"

`1032d1fc`, 2026-12-05

What broke: phase_17b_supply_chain (2026-12-05): "docs/SECURITY.md must call
out the cargo audit gate as live".

Cause: the file came back from the November recovery without its Phase 17b
section (the sentences were never in the tracked history: the file was
gitignored then), so the test, which runs only where the file is on disk,
has been red since. Two remarks in the hardening section ("the build.rs
comment says otherwise; a follow-up") were made stale tonight, when those
comments were corrected.

Fix: a Phase 17b section saying what is true today: cargo audit on every push
(and ci:local), its exceptions in three places held together by a test;
cargo vet on every push, non-blocking there, blocking at a tagged release,
audits never blanket exemptions. The two remarks say "each build.rs says so".

Test: phase_17b_supply_chain 5/5, phase_17g_hardening 5/5.

### fix: ci:local's cargo-audit ignores what deny.toml and the hosted job ignore, and a test holds all three

`8bc3483c`, 2026-12-05

What broke: ci:local (2026-12-05): cargo-audit red on curve25519-dalek 4.1.3's
RUSTSEC-2026-0620.

Cause: the exception (eaa7845) went into deny.toml and ci.yml but not into the
third copy, scripts/ci-local.mjs's `auditIgnores` ("update all three
atomically"); the lockstep test checked only deny.toml against ci.yml.

Fix: the id in auditIgnores; deny_toml_ignore_block_matches_audit_ignore_flags
now holds scripts/ci-local.mjs to deny.toml too.

Test: the extended lockstep test (the committed runner lacked the id: the
check would have failed); phase_17b 5/5.

### fix: the restore-index test reads its own source whatever the line endings

`c8d84459`, 2026-12-05

What broke: hosted run 47499861602 (ac0e0fe), clippy + test (windows-latest):
repository.rs:2212, `called Option::unwrap() on a None value`.

Cause: the test (O-17, 2026-12-04) reads repository.rs with include_str! and
finds each function's end by "\n    }\n"; GitHub's Windows checkout holds the
file with CRLF endings, so the end was never found. It passed here, where the
checkout is LF.

Fix: the source is read with its line endings made "\n" first.

Test: the test itself; its search shown failing on a CRLF copy and passing
once normalised.

### fix: a Windows snapshot restored on Linux or macOS no longer makes a folder called "C:"

`c8ddd5b8`, 2026-12-05

What broke: hosted run 47499861602 (ac0e0fe), clippy + test (ubuntu-latest):
rel_dst(r"C:\Users\mike\Docs2\c.txt", Some("C:/Users/mike/Docs")) gave
"C:/Users/mike/Docs2/c.txt" on Linux, where Windows gives
"Users/mike/Docs2/c.txt".

Cause: the restore keeps only a path's Normal components to de-root it; on
Windows `C:` is a Prefix component and goes, but on Linux and macOS `Path`
reads `C:` as an ordinary name, so a Windows snapshot restored there wrote
its files under a folder named `C:`.

Fix: a leading drive (`X:` then `/` or nothing) is taken off on every OS,
before the components are read.

Test: the existing B-33 test (watched failing on the hosted Linux run); the
repository tests pass here (15).

### fix: after a passphrase change, the repository's key actions no longer send the old passphrase

`70e129f9`, 2026-12-05

What broke: the app leg (2026-12-05), @library.keys: the passphrase changed
from pw-one to pw-two, then Revoke on the recovery key: the guard caught
"repository_remove_key: incorrect repository passphrase".

Cause: since e9f3c14 (Gemini's review, S-34) every key action (add, revoke,
generate a recovery key) sends the wizard's "Existing password". A passphrase
change cleared its own two fields but left the old passphrase there, a
credential that no longer opens the repository.

Fix: when "Existing password" held the passphrase just replaced, it holds the
new one (still cleared when the wizard closes, S-67).

Test: tests/unit/key-auth-after-passphrase-change.test.ts (watched failing
first: the revoke sent pw-one); the wizard's secrets test still passes.

### fix: clippy: the accessibility test's struct update that changed nothing

`b009243f`, 2026-12-05

What broke: hosted run 47498403945 (824f990), clippy + test (ubuntu-latest and
windows-latest): `-D clippy::needless-update` at crates/freally-settings/src/lib.rs,
`..AccessibilitySettings::default()` after all four fields were named.

Cause: tonight's accessibility test (20b41c5) named every field and still
spread the default.

Fix: the spread is gone. `cargo clippy -p freally-ui -p freally-settings
-p freally-mergeview --all-targets -- -D warnings` is clean; the test passes.

### fix: the cursor kit synced to ae6e8fc4d6f8 (Gemini's kit findings), so check-cursor-kit passes

`88020e40`, 2026-12-05

What broke: the local CI gate `check-cursor-kit` (2026-12-05): "src/cursor-kit is
035d0c667378, the kit's source is ae6e8fc4d6f8".

Cause: Freally Bugs 006ea31 fixed Gemini's findings in the cursor kit (held
for the Freally OS soak), and the fleet sync that follows a kit change never
reached this app.

Fix: `node "Freally Bugs/cursor-kit/sync-kit.mjs"`, the kit and its checker,
byte for byte; never edited here.

Test: check-cursor-kit passes; the app's cursor unit tests pass on the new kit.

### fix: GNOME Files: the background menu with no folder offers nothing instead of raising

`824f9907`, 2026-12-05

What broke: hosted run 47497435140, "nautilus runtime load (GNOME Files
extension)": get_background_items(None, None) raised
`'NoneType' object has no attribute 'get_uri'`.

Cause: 127df3f gave the background menu "Paste with Freally File Manager"
into the folder shown, reading `args[-1].get_uri()` with no check; the runtime
check still expected the background menu to contribute nothing.

Fix: with no folder there is nowhere to paste, so nothing is offered; with a
folder, Paste into it. The check now asserts both.

Test: tests/smoke/nautilus/nautilus_runtime_check.py (watched failing on the
hosted run), against the real Nautilus 3.0 typelib on the hosted job.

### fix: security updates: wasmtime 50.0.4, cookie 0.18.3, curve25519-dalek 5.1, off a yanked pin-project-lite

`eaa78459`, 2026-12-05

What broke: hosted run 47497435140 (693cd0e): cargo-audit (RustSec advisories)
and cargo-deny (licenses + advisories) red. File Manager's hosted CI had not
run green since 2026-09-28; advisories published since then were in its
lockfile.

Cause and fix, each a compatible update in Cargo.lock:
- wasmtime 50.0.2 (the plugin sandbox): RUSTSEC-2026-0633, -0634, -0635
  (memory corruption instantiating a non-exported component module, Cranelift
  spillslot offsets, a host-side panic on partial writes) -> 50.0.4, with its
  cranelift and pulley family;
- cookie 0.18.1: RUSTSEC-2026-0594 (nonces can repeat across a fork) -> 0.18.3;
- curve25519-dalek 5.0.0: RUSTSEC-2026-0620 -> 5.1.0;
- pin-project-lite 0.2.17, yanked -> 0.2.19.

One exception, written into deny.toml and the audit job together (the Phase
17b lockstep): curve25519-dalek 4.1.3's RUSTSEC-2026-0620 is in its AVX-512
IFMA backend, which its build script compiles only on a nightly compiler
(`cfg(all(curve25519_dalek_backend = "simd", nightly))`); this workspace
builds on the pinned stable toolchain. 4.x comes with age 0.11 and has no fix
below 5.1; drop it when age moves.

(the rest: `git show eaa78459`)

### fix: rustfmt: the no-AAC test is formatted

`b35ffe98`, 2026-12-05

What broke: hosted run 47497435140 (693cd0e), rustfmt: `cargo fmt --all --
--check` wanted the assertion in no_aac_decoder_is_built_in (083992a,
2026-12-05) split across lines.

Cause: the test was written by hand and never put through cargo fmt.

Fix: cargo fmt -p freally-mergeview; `cargo fmt --all -- --check` is clean.

### fix: the app leg never reaches the owner's own File Manager

`693cd0ea`, 2026-12-05

What broke: 2026-12-05, the owner's File Manager open (pid 20728, started from
target/x86_64-pc-windows-msvc/release) while the leg ran:
1. the build could not replace that exe ("Access is denied");
2. @shell.explorer-entries registered and drove Explorer's paste for that same
   path, his registered build: Explorer started his copy (`--paste` into the
   leg's scratch folder, pid 13152, left running);
3. the restart pass's app exited at once, four times (code 0): every File
   Manager here shares the one-instance lock and the paste pipe.

Cause: the leg assumed no other File Manager runs, and the Explorer spec
writes and drives the entries of the repository's default release path, which
is also where the owner's build lives.

Fix: `--own-target` builds into target/e2e-build (FM_E2E_TARGET_DIR,
`targetRoot()`); the leg starts its app only when no other File Manager runs,
and says which pid to close; under `--own-target` the Explorer-entries spec
skips, saying the entries are the owner's.

Test: run against tonight's state, the leg now stops before starting its app,
naming the running File Manager (exit 1).

### fix: the privileged helper's root-proof error has its words in every language

`ca06aca3`, 2026-12-05

What broke: `cargo run -p xtask -- i18n-lint` (2026-12-05): "keys referenced in
source but missing from `en`: [err-helper-root-proof]".

Cause: 0d3e2df (Gemini's review, S-17, 2026-12-04) made the helper prove it
runs as root on Linux and macOS, and its failure names the key
err-helper-root-proof (crates/freally-helper/src/handler.rs), which no locale
file held; a person would have read the key instead of a sentence.

Fix: the sentence in all 18 languages, beside the helper's other errors.

Test: the i18n-lint gate (watched failing first), now OK: 18 locales, 1624
keys each.

### SECURITY.md: the build-hardening section restored, and what isn't on said plainly

`c43357c4`, 2026-12-05

phase_17g_hardening was red: docs/SECURITY.md lost its Phase 17g section in the November recovery,
and the test requires it to name RELRO. Written back from what the builds do (fat LTO, one codegen
unit, panic=abort; Linux full RELRO, BIND_NOW, noexecstack). Writing it found two claims in the build
scripts' comments that aren't true: Windows Control Flow Guard is not automatic (rustc needs
-C control-flow-guard) and aarch64-apple-darwin has no pointer authentication (it is arm64, not
arm64e). The comments and the doc now say so; turning them on is a follow-up.

### cargo-deny: the window-picture git pin carries its version, so bans no longer fails on a wildcard

`f02c21bd`, 2026-12-05

`cargo deny check bans` was red before tonight: deny.toml denies wildcards, and a git dependency
without a version counts as one. The pin now says version 1.0.0 (what the tag builds).

### Repository keys: removing a key, migrating, exporting, replicating and reusing an open repository all ask for its passphrase (Gemini's review, S-34; the owner: "ask for it", 2026-12-04)

`e9f3c14a`, 2026-12-04

What broke: the repository's passphrase gate guarded opening and adding
a key, but not removing one (Repository::remove_key, the app command,
the CLI), not migrate/export (they opened a keyed CDR repository with
Repository::open), not replication's destination, and not
open_or_reuse, which handed back an already-open handle (the default
or the active repository) without asking.

(the rest: `git show e9f3c14a`)

### Licence: AGPL-3.0-only from 2026-12-04, with a closed-source commercial licence on request; the site's "free today / may be sold" lines say free, forever (the owner, 2026-12-04)

`aee87c23`, 2026-12-04

The owner chose AGPL-3.0-only with dual licensing for every repository,
public and private ("i want all my repos, public and private to adopt
this dual-licensing"), and nothing of his to say All Rights Reserved or
proprietary ("i am going to make mine free!!"). File Manager stays free
for everyone; its repository stays private until its turn to go public.
Nothing was ever released under the old licence.

(the rest: `git show aee87c23`)

### Elevation on Linux and macOS: the peer on the loopback port proves it runs as root before it hears a path (Gemini's review, S-17)

`0d3e2dfc`, 2026-12-04

What broke: on Linux and macOS the app waits for the root helper on a
127.0.0.1 port, and anything on the machine can connect to it. A peer
that connected first and answered the handshake was sent the paths and
its answers were believed: "ElevatedRetryOk { bytes: 0 }" dropped files
silently. A secret on the helper's command line proves nothing, since
any account can read another process's arguments.

The fix: protocol version 2 adds ProveRoot { dir, nonce } / RootProven.
For each peer that connects, the app makes a fresh 0700 directory of its
own and a random nonce; right after Hello the peer must write the nonce
into a new file there (freally_helper::root_proof::write_proof: only a
real, non-root, owner-only directory; create_new, so no name already
there and no link), and the app accepts only a regular file root owns
holding that nonce, checked on the file it opened (verify_proof). Another
account can't write in the directory; a process of the app's own account
can't make a file root owns. The directory and the proof are removed
afterwards. Windows is unchanged: its pipe admits administrators only.

(the rest: `git show 0d3e2dfc`)

### Sanitize: the disk Linux or macOS runs from is never wiped, and a disk that can't be asked is refused (Gemini's review, S-50)

`4b1374f7`, 2026-12-04

What broke: refuse_system_disk checked Windows only (905ebed); on Linux
and macOS a whole-drive sanitize of the system disk went ahead.

The fix:
- Linux: the devices mounted at /, /boot and /boot/efi, read from
  /proc/self/mountinfo (not the root's device number, which on btrfs
  names no block device), taken back to whole disks through sysfs: a
  partition's disk is the directory above it; a device-mapper volume's
  (LVM, LUKS) are those under its slaves/. The device asked for is taken
  to its whole disks the same way and refused if it shares one.
- macOS: the disks / is on, from `diskutil info -plist` (the volume's
  ParentWholeDisk, and the disk of each APFSPhysicalStore under it, the
  drive itself); /dev/rdiskN is compared as diskN.
- Both fail closed: no system disk found, or a device that can't be
  traced, and nothing is wiped. Free-space TRIM stays allowed on the
  system disk: it erases no file.

(the rest: `git show 4b1374f7`)

### Linux sanitize: an NVMe sanitize is waited for until the drive says it ended, and the log is read while nvme-cli runs (Gemini's review, S-43)

`f5b4ef4b`, 2026-12-04

What broke: `nvme sanitize -a 1|2` returns as soon as the drive accepts
the command; the erase runs on inside the drive for seconds or hours.
The helper reported the job done at that point, and the progress poller
stopped with it, while the drive was still erasing. And the sanitize-log
reader waited for nvme-cli to exit before reading its pipe, so a child
that filled the pipe could never exit.

The fix: parse_sanitize_log reads SSTAT (bits 2:0: never, done, in
progress, failed) beside SPROG; after a sanitize, wait_for_sanitize asks
the drive's log once a second until it says done (Ok) or failed (Err),
asking again when the busy controller refuses the log, for at most 24
hours. nvme_sanitize_log reads stdout on its own thread while it waits
(stderr discarded), and the 1 Hz progress poller now runs for the whole
erase.

Tests, watched failing first (they did not build without the new code),
run on Linux in WSL: the_sanitize_log_gives_progress_and_status;
a_sanitize_is_waited_for_until_the_drive_says_it_ended (in progress, a
refused read, done; failed; never ending). The helper's 10 Linux tests
pass; clippy clean for Linux. Not run on a real NVMe drive.

### Phone app: a scanned pairing link waits for Continue, Cancel hangs up, the token leaves the address on every start, and the page has a CSP (Gemini's review, S-24)

`82c6d1b6`, 2026-12-04

What broke:
- A pairing link opened on the phone was parsed and dialled at once, so
  a crafted link reached the peer it named, with the phone's permanent
  key and its network addresses, before the person had done anything.
- Cancel reset the screen and left the connection open.
- Only the pairing screen took the #cthat-pair:// token out of the
  address, so a phone already paired kept it in the address bar and its
  history.
- The web page had no Content-Security-Policy and sent its address as a
  referrer; the app's own CSP had no base-uri.

(the rest: `git show 82c6d1b6`)

### Phone pairing: each connection keeps its own identity, and a key that is not hex is refused without a panic (Gemini's review, S-23)

`5e5c3c70`, 2026-12-04

What broke: the desktop's pairing server kept one phonePubkeyHex for
every PeerJS connection. A second peer that never said hello had its
commands run with the identity of the phone that had, and its connection
closing wiped that phone's key. In Rust, decode_pubkey_hex checked the
byte length (64) and then sliced two bytes at a time, so a 64-byte
string of multi-byte characters in a phone's hello panicked.

The fix: the key is kept per DataConnection (identities), and the phone
the panel shows for confirming is the connection that said hello
(pairing); another peer closing leaves it alone. decode_pubkey_hex
refuses a key that is not ASCII before slicing.

Tests, watched failing first: mobile-transport-per-connection.test.ts
(a stranger's command carried the phone's key; a stranger's close wiped
it); a_key_that_is_not_hex_is_refused_without_a_panic (panicked with the
guard lifted). 371 UI tests and 496 backend tests pass; svelte-check and
clippy clean. Not yet run with a real phone.

### Filename doctor and undo: no rename through a linked folder out of the scanned root, and a dangling link counts as something there (Gemini's review, S-47)

`8b2ce3a8`, 2026-12-04

What broke:
- the filename doctor's "both ends under the scanned root" check was
  lexical, so a folder inside the root that links (a symlink or a
  junction) to another folder had files outside the root renamed
  through it;
- its "already exists" check, and undo's "missing" and "original path
  now occupied" checks, used exists(), which follows links: a dangling
  link was nothing, and undo would move a file back onto it.

The fix: apply_renames also requires the rename's parent folder, once
its links are resolved, to sit under the resolved root, and checks the
target with symlink_metadata. move_back checks both ends with
symlink_metadata: the moved file must be there and not a link, and
anything at the original path, a dangling link included, is "occupied".

Left as it was (the earlier verdict): filelist_plan only computes, and
its sub-folder command already refuses rel_dirs leaving the destination;
its manifest is one the user picks.

Tests, watched failing first: a_rename_through_a_linked_folder_is_refused
(a junction on Windows: the outside file was renamed), a_dangling_link_
at_the_original_path_counts_as_occupied (red with exists()).

### Cloud and audit settings: a backend's secret is stored before its settings, an edit keeps its pins, and the audit log path takes the path guard (Gemini's review, S-49)

`d7505dbf`, 2026-12-04

What broke, the rest of S-49 (0b5844f validated the sync, mount,
LocalFs, cache and object-key paths):
- add_backend and update_backend saved settings first and stored the
  secret after, so a refused or locked credential store left a backend
  in settings with no secret;
- the wizard carries no pinning fields, so editing a backend wiped an
  SFTP known_hosts file or an FTPS CA bundle set by hand in
  settings.toml;
- the audit log's path in settings skipped the IPC path guard every
  other path takes.

The fix: the secret is stored first (add checks the name is free before,
so it never overwrites another backend's secret), then the settings.
keep_pins carries known_hosts_path and ca_bundle_path into an edit that
left them empty, and the live backend is built from the entry as kept.
audit_path() runs the settings' path through validate_ipc_path and falls
back to the default if it is refused; a network share stays allowed (a
central audit log on one is a real use).

Not changed, by the owner's rule of 2026-12-04 (only plugin URLs refuse
local addresses): cloud endpoints and the TSA URL may name the local
network (a self-hosted MinIO, a local TSA).

(the rest: `git show d7505dbf`)

### Compare view and thumbnails: pictures, audio and PDFs are read within limits (Gemini's review, S-42)

`cace1810`, 2026-12-04

What broke, the rest of S-42 (d77b20e bounded the MP4 sample loop):
- pictures (the compare view, perceptual hashing, thumbnails) were
  decoded with image's defaults, which cap allocation at 512 MiB but not
  the size a header claims;
- decoded audio was held whole whatever its length, and the waveform
  allocated as many buckets as the caller asked (usize::MAX overflowed);
- a PDF of any size was walked to its last page.

The fix: image::Limits at all three decode sites: 16384 pixels a side
and 512 MiB decoded, refused before a pixel is read. Audio decodes to at
most an hour at 48 kHz mono (decode_within), and the envelope draws at
most 16,384 buckets. A PDF over 256 MiB or 20,000 pages is not compared
(info_within).

Left: a PSD layer with no red channel still panics inside the psd crate
(get_channel(Red).unwrap(); its channels are private), recorded in
docs/SECURITY_BACKLOG.md; PSD positions are already bounds-checked.

(the rest: `git show cace1810`)

### Backup importers: walks and objects within a node budget, Kopia's blob scan follows no links and resolves IZ objects, and Borg chunks are checked against their ids (Gemini's review, S-36)

`4fc9c481`, 2026-12-04

What broke, the rest of S-36 (4f4d49f capped decompression and KDF work):
- the Kopia and restic tree walks, and Kopia's indirect objects, walked a
  DAG as a tree: subtrees or objects referenced twice at every level are
  2^depth visits, and an import ran for ever;
- Kopia's BlobStore::build followed symlinks, out of the repository or
  round in a loop;
- Kopia's IZ objects (compressed indirect) dropped their Z when looking
  for their seek-table, so they never resolved;
- Borg never checked that a chunk's data is what its id says
  (id = HMAC-SHA256(id_key, data)), so a repository could serve one
  chunk under another's id.

The fix: migrate::Budget, 100 million visits per import, spent per tree
entry (Kopia and restic) and per object piece (Kopia's resolve_object).
BlobStore::build reads each entry's own type and skips links.
indirect_inner_id keeps everything after the first I. BorgKey reads
id_key; read_chunk checks each chunk's HMAC against its id (the
manifest's fixed all-zero id excepted).

(the rest: `git show 4fc9c481`)

### S3 server: a signed streaming upload has every chunk's signature checked, and a Complete body is held to its payload hash (Gemini's review, S-21)

`8557ef3d`, 2026-12-04

What broke, the rest of S-21 (07b3674 fixed the absent and unknown
payload hashes and the staging folder):
- STREAMING-AWS4-HMAC-SHA256-PAYLOAD uploads were de-framed but their
  chunk signatures never checked, so on this plain-HTTP surface a signed
  upload's body could be changed on the way;
- a CompleteMultipartUpload body was never hashed against the
  x-amz-content-sha256 the request was signed over, so a captured,
  signed Complete could carry another part list.

Why: the decoder's note judged the chain not worth checking; the Complete
handler read its body without the payload-hash step PutObject has.

The fix: ChunkSigner, the chain AWS defines: each chunk signs
AWS4-HMAC-SHA256-PAYLOAD, the request's date and scope, the previous
signature (the Authorization signature for the first), the empty hash
and the chunk's SHA-256, with the request's signing key; the final empty
chunk is signed too. A signed streaming upload (with or without a
trailer) gets a decoder that checks every chunk and refuses a chunk
without a signature or with a wrong one; the unsigned forms carry none.
complete_multipart compares the body's SHA-256 with a claimed hash.

(the rest: `git show 8557ef3d`)

### Collaboration: revocations name their roster and the removed key, the SAS ignores Bech32 case, and the admin seed is wiped (Gemini's review, S-32)

`61bc6d9f`, 2026-12-04

What broke, the rest of S-32 (the admin check, duplicate recipients and
strict verification were fixed in e2d3eb6):
- a RevocationToken signed only (label, epoch), so one admin key's
  removal of "bob" in one roster was accepted in another roster sharing
  that admin key, where "bob" may be someone else;
- sas() hashed the age keys' letters as given, but Bech32 is the same
  key in either case: the same two keys could give two codes;
- AdminKey::generate left its 32-byte seed on the stack.

The fix: a roster gets a random id (Roster::id; one from before gets one
when loaded or on its next removal). A new token (version 2, its own
domain) signs the roster id, the label, the removed member's key and the
epoch, and carries the id and key; verify_revocations accepts it only in
the roster it names (verify_in). A token from before still verifies as
it was signed: it cannot be bound after the fact. sas() lower-cases each
key before hashing. generate zeroizes the seed (zeroize, already in the
tree through ed25519-dalek).

(the rest: `git show 61bc6d9f`)

### Provenance verify: strict signatures, file sizes checked, manifests read through a cap, the stamp time bound to its token, and no TSA redirects (Gemini's review, S-30)

`6c561ccc`, 2026-12-04

What broke, the rest of S-30 (the failed-signature oracle was fixed in
ee7d526):
- signatures were checked with ed25519's lax verify: a small-order
  public key with the identity as R and zero as s "verifies" any message,
  so a forged manifest could pass as signed;
- a file's byte count was never compared with its record's size;
- a manifest was read whole whatever its size;
- the time kept beside an RFC 3161 token (stamped_at) was never compared
  with the token's own genTime, so it could be backdated;
- the TSA request followed redirects.

The fix: verify_strict in check_signature and sign::verify_detached;
verify_one counts the bytes it hashes and calls a file tampered unless
both its root and its size match; read_manifest_bytes reads through
take(512 MiB + 1) and refuses past it; timestamp::verify refuses a token
whose genTime is not the recorded stamped_at; the TSA client follows no
redirect.

(the rest: `git show 6c561ccc`)

### Plugins: a name differing only in case from an installed plugin is refused (Gemini's review, S-19)

`a6977881`, 2026-12-04

What broke: on Windows and macOS (case-insensitive file systems) a plugin
named EXIF-Rename installed into exif-rename's folder, replacing its code
while keeping its enable bit and, with the same capabilities, its grants.

Why: install_from_bytes compared nothing but the exact name.

The fix: before writing, the store is read, and a name that equals an
installed plugin's only when case is ignored is refused, on every system
alike. The same name exactly is an update, as before.

Left as it was, for the owner: an update with the same capabilities keeps
its grants and enable bit (pinned by install_from_bytes_preserves_grants_
when_capabilities_unchanged, a deliberate auto-update choice); the review
asked for grants to be revoked whenever the code changes.

Test, watched failing first: a_name_differing_only_in_case_from_an_
installed_plugin_is_refused.

### Plugins: an install URL never reaches this machine or the local network, by its address, its resolved name, or a redirect (Gemini's review, S-19)

`e24df38f`, 2026-12-04

What broke: plugin_install_from_url took any https:// URL, so it would
fetch from 127.0.0.1, the local network, or the cloud metadata address
(169.254.169.254), directly or through any of its 5 redirects, or through
a host name that resolves there (localhost, an intranet name).

Why: validate_install_url checked the scheme only, and the client used
the system resolver and a plain redirect limit.

The fix (the owner, 2026-12-04: "Plugins only"; webhooks keep local
addresses, as a local ntfy server is a real use): is_public_ip refuses
loopback, private, link-local, shared (100.64/10), unspecified,
broadcast, multicast and reserved addresses, IPv4 inside IPv6 (mapped
and NAT64) included. validate_install_url refuses an IP-literal URL that
is not public; the redirect policy does the same at every hop and keeps
the limit; and the client's resolver (PublicOnlyResolver) gives the
connection only a name's public addresses, refusing a name with none.

Tests, watched failing first: only_public_addresses_count_as_public,
an_install_url_naming_a_local_address_is_refused,
a_name_resolving_only_to_local_addresses_is_refused.

### Provenance: a portable install's signing key lives in the stick's credential vault, and the plain key file is wiped (Gemini's review, S-48)

`931b2cea`, 2026-12-04

What broke: the forensic signing key (ed25519) was a plain PEM file
beside settings.toml, so on a portable install it sat unencrypted on the
USB stick: anyone holding the stick could sign manifests as its owner.

Why: the key had one store, the file, on every kind of install; the
portable credential vault (credentials.age, the user's passphrase) that
cloud secrets already use was never used for it.

(the rest: `git show 931b2cea`)

### Report a bug: issues where anyone can file them, a picture of the window on send, the crash simulator for the developer only (the owner, 2026-12-03)

`ee868a4f`, 2026-12-03

The owner, 2026-12-03: reports with no server, the issue and the email the same,
"the same image on both", the picture copied automatically; developer tools and
test doors "only ... me using it myself for testing purposes".

(the rest: `git show ee868a4f`)

### Tree copy: the walk runs ahead of the copy again, so a job's totals are whole early (the app leg's copy.verify-progress red)

`bf9c0497`, 2026-12-03

Since Gemini's O-2 (9c064e3: a copy permit before each file's task) the
dispatcher held the walker's two-chunk channel for a chunk's whole copy,
so the totals grew with the copy: the job's percent read 96 % of the
first chunk (256 files, 8 MB), then fell to 34 % when the rest was found
(measured on the release app: bytesTotal went 8 MB → 49 MB mid-job).

A forwarder now takes each chunk off the walker's channel the moment it
comes, counts its totals, and queues its entries for the dispatcher:
entries are small, with no task each, so O-2's saving stands. It stops
when the dispatcher lets go of the queue (an Abort), and the walker at
its next send. Test (3,000 files, one copy at a time) watched failing
first: the totals were whole only after 1,792 files (256 + 512 + 1,024,
the walker's first three chunks); now within the first few. Every
freally-core test passes but the SECURITY.md doc test (red since
2026-12-01, left for the owner).

### Elevated helper: no link anywhere on either path, not only at its end (Gemini's review, S-4, critical)

`fc6c2e04`, 2026-12-03

The elevated copy opened src and dst with the no-follow flag, which
guards only a path's last part: a junction or directory symlink above
it redirected an elevated read or write anywhere on the disk (watched
in the new test: a write through a junction overwrote the "victim").

(the rest: `git show fc6c2e04`)

### Thumbnails: the cache's own month-old entries swept once a start (Gemini's review, O-24; the owner's yes, 2026-12-03: "thumbnail sweep only")

`d2547441`, 2026-12-03

sweep_cache existed but nothing called it, held for the owner's word
because the app would delete files of its own. Now it runs once a start,
off the window's thread, over the thumbnail cache only, and takes only
the files the cache itself names (sixteen hex digits, .png) unused for a
month (made again when next shown): never another file, never a folder,
never below. Test watched failing first. The bench tool's purge stays
held, as he said.

### One paste, drop or start of several items is ONE job: one row, one history row, one bar, one count, one countdown (owner's bug, 2026-12-02)

`3c47f366`, 2026-12-02

A paste of 75 files from Explorer (the copy hook's hand-off) became 75
jobs: 75 rows in the rail and 75 history rows, each file its own bar
and countdown, and the main view's done count stuck at 0 while files
landed. The window's own Add files, Add folders and drops went the same
way: every route ends in shell::enqueue_jobs, which made a job per
source.

(the rest: `git show 3c47f366`)

### Resume after a crash skips the finished files by name, now that no rule asks (follows 00e061a)

`6f9b7b90`, 2026-12-02

00e061a made a job started with no clash rule ask before replacing.
Resuming after a crash started its job with no rule and relied on the
old default, Skip: the files finished before the crash are left as they
are, and only those the crash left half-made are copied again
(resumeSinceMs). It names "skip" now, so a resume never asks about
every finished file. The only other window start without a rule is the
paste chooser's, which should ask.

### A job started with no clash rule asks before replacing, never skips silently (owner's bug, 2026-12-02)

`00e061a5`, 2026-12-02

With Freally as the default copy handler, a shortcut dragged on the
Desktop into a folder that already held one of its name was neither
asked about nor moved: the dragged one stayed where it was. Explorer's
hand-off (and the paste chooser, and a drop on a favourite folder)
starts its job with no clash rule, and parse_collision_policy turned
"none" into the engine's default, Skip: the clash was skipped without a
word, and a move left its source behind.

No rule now asks (the job's "already exists" question: replace, keep
both or skip, for one or for all), as Windows does and as the window's
own job options already did. An explicit rule is still honoured. No
setting changed: there is none for this, and the active conflict
profile (none by default) is still consulted first.

### Line endings: CRLF translation in one pass (Gemini's review, O-29)

`cbf39b97`, 2026-12-02

to_crlf normalized the file to LF into a whole copy, then expanded that
into a second: two passes and two full-size buffers. One pass turns
CRLF, a lone CR and a lone LF each into CRLF, the same result; a test
holds it to the two-pass form over the awkward inputs (CR CR LF, a
trailing CR, LF CR, mixed runs).

### Onboarding QR made only when its modal opens; the staging dialog finds its groups in one pass (Gemini's review, O-28)

`604c04f6`, 2026-12-02

- The phone-onboarding modal made its QR code over IPC at every
  launch, open or not. It is made the first time the modal opens (and
  a load in flight is not started twice).
- The drop staging dialog worked out each row's group bounds by
  scanning the whole list twice, for every row: quadratic in the rows
  dropped. Each group's first and last row are derived in one pass when
  the order changes.

Declined: folding the per-root Filename Doctor panels into one. Each
dropped root is its own scan either way; one panel would change how
many run at once, not how much work there is.

### Bench: the synthetic source written a mebibyte at a time, its size checked (Gemini's review, O-27)

`88dc9b0a`, 2026-12-02

xtask bench-vs wrote its synthetic source 256 bytes per call to an
unbuffered file: about a million write calls for the default 256 MiB,
42 million for 10 GiB, so the setup took longer than some of the runs
it measured. It writes a mebibyte of the same 0..=255 pattern per call
(a whole number of patterns, so the bytes are unchanged). The size from
FREALLY_BENCH_VS_SIZE_MB was multiplied unchecked; past what a usize
holds it is refused with a message.

### Phone dashboard polls only while it is seen, one wave at a time (Gemini's review, O-26)

`02674248`, 2026-12-02

The phone's dashboard asked the desktop for its jobs, history and
totals every 5 s for good, with the app in the background too,
draining the battery; and on a slow link a new wave of three requests
started before the last had answered. It polls only while the page is
seen (stopped on visibilitychange to hidden, a refresh at once and
polling again when it comes back), and a refresh still answering makes
the next one wait its turn.

The phone app has no unit suite of its own: the desktop UI's suite
reads its page (tests/unit/mobile-dashboard-polling.test.ts), and the
page compiles with Svelte 5's compiler with no warnings.

### UI: React and Fluent packages the Svelte app never imports are no longer listed (Gemini's review, O-25)

`81c27711`, 2026-12-02

The app is Svelte; nothing in it imports React or Fluent (i18n.ts only
names Fluent in a comment, and the kits' React layers aren't synced
into this app). Yet react, react-dom and @fluent/bundle were production
dependencies, with @testing-library/react, @types/react and
@types/react-dom beside them: installed, locked and audited for
nothing. All six are gone from package.json, and the lockfile was
refreshed with --lockfile-only (node_modules untouched). The unit suite
(355) and svelte-check (244 files, 0 errors) pass; a unit test keeps
them out.

### Hash panel's walk stops at its 2,000 rows; a cached thumbnail is written whole (Gemini's review, O-24, in part)

`8629ce44`, 2026-12-02

- The hash panel shows 2,000 rows, but expand_targets had
  collect_files list and sort a whole tree first: millions of paths on
  a big one. collect_files_upto stops once it has the rows there is room
  for and says whether more were left (collect_files is it with no
  limit, unchanged for its other callers).
- A thumbnail was written straight into the cache, so two renders of
  one picture at once, or a reader meanwhile, could meet a half-written
  PNG. It is written to a file of its own and renamed into place.

Not done here, each for a reason in the verdicts:
- the thumbnail cache sweep: switching it on makes the app delete files
  on its own (its own cache); that is the owner's call;
- moving the cache to the app's other ProjectDirs name would orphan the
  thumbnails already cached;
- the preflight report's filename scan: an unreadable folder (a drive
  root's System Volume Information, say) ends its walk and the report
  says zero findings. Surfacing the error would fail every drive-root
  report, and walking past it would part the report from the on-screen
  Filename Doctor, which errors there: a fix for both, with a line in
  the report, is its own task.

### Push notifications: one dispatcher per provider kept between jobs, every device at once (Gemini's review, O-23)

`aa55ef0a`, 2026-12-02

Every finished job built a new signer and HTTP client for each paired
device: FCM fetched a fresh OAuth token and every push opened a new
TLS connection, one device after another. A dispatcher is kept per
provider and the credentials it was built from (a fingerprint, so a
changed key builds a new one; a handful at most), its signer's token
and its client's connections live on, and a job's pushes go out
together.

### Drop Stack: a dispatch removes its entries in one save, each save its own temp file; a mount asks for its one history row (Gemini's review, O-22)

`bd892ac0`, 2026-12-02

- Dispatching the Drop Stack removed its entries one at a time, and
  each removal rewrote and renamed the whole dropstack.json: 2,000
  rewrites for a full stack, on the async worker. remove_many takes them
  all out and saves once, on the blocking pool.
- Every save wrote through one fixed "dropstack.json.tmp": two saves at
  once could rename the other's half-written file into place. Each save
  has a temporary file of its own.
- mount_snapshot read every row of the history to learn whether one
  existed; it asks for that row.

### Blocking work leaves the async workers: undo's move back, the history export, credential loads, the OTel flush (Gemini's review, O-21, part 4)

`ae6343f9`, 2026-12-02

Async commands that did blocking work on their Tokio worker, stalling
every task scheduled there:
- undo_apply moved a file back by rename or, across drives, by copying
  it back and removing the original: many GB, perhaps. move_back runs
  on the blocking pool.
- history_export_csv wrote its file on the worker.
- test_backend_connection and the two cloud copies loaded the
  backend's secret inline: a portable install opens its credential file
  with scrypt, slow by design. load_secret reads it on the blocking
  pool.
- server_start and server_stop dropped the old OTel guard on the
  worker, and its drop flushes the spans it holds over HTTP.
  drop_off_thread drops it on the blocking pool.

Declined, with reasons, in the verdicts: schedule_save holds the
settings lock across the OS scheduler on purpose (concurrent saves
would pass MAX_SCHEDULES) and already runs off the main thread; the
preflight report's single-file plan is two metadata reads; the enqueue
gate's is_dir is one stat. Not changed either: the unlock prompt's
passphrase probe, and saving a backend's secret, both rare and under a
second.

### Commands that read, seal, verify or write whole files run off the main thread (Gemini's review, O-21, part 3)

`38df1c45`, 2026-12-02

A Tauri command without `async` runs on the main thread, and the
window froze until it was done. Async now, their work on the blocking
pool through one shared helper (ipc_safety::off_main, the merge view's
moved there):
- collab_encrypt and collab_decrypt: up to 256 MiB read, sealed or
  opened, and written;
- error_log_export: up to 10,000 entries formatted and written;
- audit_verify and audit_verify_file: the whole log read and its chain
  re-hashed (one verify_dto for both);
- sync_resolve_conflict: renames, copies or moves on disk;
- sanitize_list_devices and sanitize_capabilities_cmd: a helper
  process each.

### Error log as a ring; a "keep both" rule finds its free name off the async worker (Gemini's review, O-21, part 1)

`8780b5b0`, 2026-12-02

- A full error log (10,000 entries) made room with Vec::remove(0),
  moving every entry for each error logged past the cap. The log is a
  VecDeque: the oldest goes from the front.
- A "keep both" conflict rule looks for a free name, up to 10,000
  exists() calls, and the runner did it on its Tokio worker, stalling
  every other task scheduled there. It runs on the blocking pool.

### Conflict rules: each pattern compiled once and kept (Gemini's review, O-19)

`1452dbcc`, 2026-12-02

Every collision compiled each rule's glob into a regex twice, once to
match the file's name and once its path: 2 x rules regex builds per
collision, thousands of them on a big copy into a full folder. A
pattern is compiled once and kept by its text (rules are typed by
people, so the set is small; it empties itself past 256), and one
matcher serves both the name and the path. Rules a job adds while it
runs are compiled when first met, so nothing needs invalidating.

### Sync and watch: history read from its end, a pass reads its baselines once, an idle watcher sleeps (Gemini's review, O-18)

`2151f611`, 2026-12-02

- recent_history parsed and sorted the whole history table, which only
  grows, to return its last few rows. Its keys sort as (timestamp,
  seq), the order it wanted: it reads from the end and stops at limit.
- A sync pass read every baseline row three times: all of them for
  their keys, then each again to decide and again to apply. They are
  read once into a map; a path's row is written only by its own action,
  after that action has read it, so each read finds what it did.
- The watcher's pump woke every 50 ms for good, twenty times a second
  with nothing to do. With nothing waiting to ripen it sleeps until an
  event comes; the watcher holds a sender on the raw channel and its
  drop sends a wake-up, so a drop still returns at once.
- Every raw event canonicalised the watch root again; the pump
  resolves it once.

### Backups: a restore looks its paths up in one index, the Borg export fetches each chunk by its hash, an S3 range read is one request (Gemini's review, O-17)

`b42953e2`, 2026-12-02

- restore_paths and restore_preview scanned every file of the
  snapshot for each path asked for: a 10,000-path restore from a
  million-file snapshot was ten billion comparisons. The snapshot's
  files are indexed by path once (the first of a path kept, as the scan
  found it).
- The Borg exporter read each chunk through materialise_range, which
  walks the file's whole manifest for every chunk: quadratic in a
  file's chunks. It fetches the chunk by its hash (chunk_bytes, shared
  with materialise_range, with the same missing and length checks).
- OpendalBackend::get_range asked the object's size before every range
  read: a HEAD before each GET, two round trips and two billed requests
  per chunk read from S3. The range is read at once; only a window the
  store refuses (past the end) asks the size and is clamped to it, so
  the contract with LocalFsBackend holds.

Deferred: the whole-file buffering (ingest_file, the exporters' and
importers' per-file reads, a pack sealed from one read). Streaming them
needs a streaming chunker and a streaming BlobBackend::put; a task of
its own.

### Journal: a flush is one transaction, a job begins in one, a finished file is forgotten (Gemini's review, O-16)

`6180b8a7`, 2026-12-02

- The sink's flush wrote each drained file in its own redb transaction,
  an fsync per file: a flush of 200 in-flight small files was 200
  fsyncs. Journal::checkpoint_many writes them in one, each as
  checkpoint would (a finished file still stays finished, B-58).
- begin_job committed the row id and then the job: two fsyncs for one
  job. One transaction does both.
- seen_on_disk kept every file of the job, a million entries on a
  million-file copy. finish_file forgets the file.

### Hash: a side of verify_pair that fails stops the other, and its error is the one returned (Gemini's review, O-15)

`33f7774b`, 2026-12-02

verify_pair joined both hashes before looking at either: a source that
was missing came back only once the destination had been hashed to its
end, 100 GiB perhaps. Each side now holds a guard that cancels the
shared control when it ends without a digest, an error or a panic, so
the sibling stops at its next chunk. The error returned is the side
that failed, never its sibling's "cancelled".

### Copy engine: a resume's prefix read once, one BLAKE3 for verify and the journal, the verify buffer sized to the file, buffers in whole blocks (Gemini's review, O-14)

`ea0d7c12`, 2026-12-02

- A resume hashed the destination's first bytes to decide, threw the
  hasher away, then read and hashed them all again to prime the
  journal. The journal goes on from the hasher the decision built; the
  destination is read again only when a provenance encoder needs it.
- With BLAKE3 verify and a journal, every byte was hashed twice, once
  for each. The journal's hasher gives the verify its source digest.
  (A resume never runs with verify on: decide_resume starts fresh, so
  the shared hasher always covers the whole file.)
- The verify pass read with the configured buffer, up to 16 MiB, for
  every file however small; it is sized to the file as the copy is.
- buffer_size_for_file added the 64 KiB alignment and never masked: a
  100 KiB file got a 167,935-byte buffer. It is a whole number of
  blocks now.

Declined: dropping the BufWriter. Full-buffer writes pass through it,
but it batches the short reads network drives return.

### Secure delete: a tree's drive probed once off the async worker, one buffer for every pass, no randomness thrown away (Gemini's review, O-13)

`2dd80592`, 2026-12-02

- Every file of a tree probed its drive for the SSD advisory: on
  Windows a PowerShell run of up to two seconds, synchronously on the
  async worker, and the advisory said again for each file. The tree
  probes its drive once on the blocking pool and says it at most once;
  a single file is as before, its probe on the blocking pool too. A
  five-file tree took 8.5 s and said it five times; now well under one.
- Each pass allocated its own 1 MiB buffer (35 times for Gutmann); one
  is kept for the file.
- A random pass filled its whole buffer from the OS's randomness and
  then refilled each chunk before writing it; the first fill is gone.
- A random pass's verify allocated a 1 MiB reference it never read.

### Diagnostics sampler: its own thread, at rest while no runner lives, rate over the time that went by (Gemini's review, O-12)

`9353a62f`, 2026-12-02

The 1 Hz sampler ran on a Tokio worker for good: its PDH, /proc and
sysinfo reads blocked the worker, and while nothing ran it still
refreshed the disk counters and cloned every queue each second to learn
so. It runs on a thread of its own now; while no runner lives it does
nothing but read one counter; the first round of a new copy takes only
the disk baseline, so its first sample differences ~1 s as before. The
rate divided the bytes moved by a fixed second, which overstated it
whenever a round ran late; it divides by the time measured.

### Log tab: asks for the error log every 3 s while a job runs, not on every progress tick (Gemini's review, O-11)

`bb9c1c8b`, 2026-12-02

The Log tab's effect read the job object, which is a new one on every
progress tick, so each tick tore its 3 s poll down, set it up again and
asked for the error log: about ten times a second through a whole copy.
It depends on plain values now (the job's id, the row's id, whether the
job is running or paused), and only the newest read's answer is shown.

The test mounts the tab and moves the job's progress ten times: eleven
asks before, one now, then one every 3 s; when the job ends, one more
and no poll. tests/unit/reactive-props.svelte.ts lets a test change
props as a parent would.

### Activity list at scale: one shared pass, no re-sort mid-copy, a cached flush index, a faster pre-seed, capped long lists (Gemini's review, O-10)

`3eae9acb`, 2026-12-02

With up to 250,000 rows in the activity list:
- Each component scanned every row on every 100 ms flush: the running
  head per job, the compact view three times, and the folders each job
  is in. activityTally does it in one pass (activity-tally.ts), and they
  read it; the test checks it against each old computation.
- sortedFileActivity re-sorted every row (a collator over 250,000 names)
  on every flush. While a copy runs the rows keep the order they came
  in, as the locked sort control already implies; the chosen order is
  applied once the copy is over.
- The flush rebuilt a key index over every row each time. It reuses the
  last one while the rows are the ones it left.
- A pre-seed rebuilt a set of every key and copied the list for each
  256 rows, a frame apart: 16 s for 250,000 files. The key set is built
  once and the batches are 4,096 rows: 10,000 files took 39 frames,
  now 3.
- The history drawer's items and the restore list drew every row. They
  draw 2,000 and say so (the key the job pane's file list uses); Select
  all still takes every file.

### Clipboard watcher: on its own thread, one handle and one read a look on Linux (Gemini's review, O-9)

`6027063b`, 2026-12-02

The watcher looked at the clipboard on a Tokio worker every half
second. On Linux each look opened a new clipboard and read and hashed
its whole text (megabytes, if that's what was copied), and a change
opened another and read it all again. It looks on a thread of its own
now, through one ClipboardWatch: on Linux one handle, kept while it
answers, and one read of the text a look, the same text parsed for
files; on Windows and macOS the cheap sequence counter as before.

The half-second look stays rather than OS listeners: on Windows and
macOS it's a counter read, and Linux has no change signal short of
XFixes. Tests pin the shape (no test touches the real clipboard).
Linux build and clippy run in WSL.

### Explorer hook: the handler's DLL loaded once, not every half second (Gemini's review, O-8)

`4c7b1e15`, 2026-12-02

The watcher loaded the copy handler's DLL into the app again every
round: a LoadLibraryW with no FreeLibrary (172,800 references a day),
the loader lock taken twice a second, and the DLL and its copy looked
up on disk each time. The module and its hook procedure are loaded once
(LoadOnce: tried again only while loading fails) and stay loaded for
the life of the process, as they always did.

The half-second round stays: it's the owner's fix of 2026-11-17 (at
5 s, a paste into a newly opened Explorer process went to Windows' own
copy), and a WinEvent hook on window creation would fire for every
object created system-wide, which isn't clearly cheaper than listing
the top-level windows.

### Repository commands do their scrypt, redb and disk work off the main thread (Gemini's review, O-7)

`4281a869`, 2026-12-02

repository_create, _connect, _set_active, _change_password (scrypt,
3 s and more), _remote_set (repo.stats), _list_keys and _remove_key
were synchronous Tauri commands: they ran on the main thread and the
window froze while they worked. Each is async now and runs its
unchanged body on the blocking pool through on_blocking_pool, with a
clone of the app's state. The report export writes with tokio::fs.

repository_list stays as it was: it only reads the settings in memory.

### Power poller: probes read on the blocking pool, only while the rules are on; battery manager and X11 session kept (Gemini's review, O-6)

`52c39bc0`, 2026-12-02

- The poller ran its probes (COM calls, the battery driver, a socket)
  on the async worker every five seconds. They run on the blocking
  pool; a read that panicked reports nothing new.
- It read them for good, power rules on or off. spawn_poller_while
  reads only while `wanted` says so, and the app passes the power
  rules' switch; the first read after a stretch off reports the
  machine whole, so the rules start from it as it is. It isn't gated
  on idle: a job started on battery must see the battery at once
  (B-79).
- A battery::Manager was opened for every read; one is kept per thread
  (the crate's Manager holds an Rc).
- Linux's fullscreen thread opened an X11 connection and interned three
  atoms every five seconds; one session is kept while it answers and
  opened afresh when it doesn't.

Tests: on a one-thread runtime a 60 ms probe held the runtime 63 ms at
a stretch, now a millisecond or so; a poller not wanted reads nothing,
then reads once wanted. Linux build and tests run in WSL.

### Linux kernel copies run on the blocking pool, retry EINTR, and bound a chunk before narrowing it (Gemini's review, O-5)

`2ea72f06`, 2026-12-02

- Each 16 MiB copy_file_range or sendfile call ran on the async worker,
  so on a slow USB disk or NFS mount nothing else on it ran for the
  whole copy. Each call runs on the blocking pool; the files are shared
  with it through an Arc, so they stay open until the call returns even
  if the copy is dropped.
- A signal interrupting a call (EINTR) failed the copy. It's retried.
- The chunk was `remaining as usize`, which on a 32-bit target turns
  exactly 4 GiB left into 0 and ended the copy there. next_chunk bounds
  it by COPY_CHUNK first.

Test (Linux, run in WSL): on a one-thread runtime the task beside a
256 MiB copy waited 207 ms at a stretch, the whole copy; now a chunk's
time. The chunk math is tested with 4 GiB left.

### File server: S3 GETs stream, S3 lists page and walk off the async worker, SFTP's file calls leave it too (Gemini's review, O-4)

`d30297a8`, 2026-12-02

- S3 GetObject read the whole object into memory before sending a byte;
  a large one could exhaust it. It streams from the file in 256 KiB
  chunks, its Content-Length given from the open handle's metadata.
- ListObjectsV2 walked the whole tree on the async worker and returned
  every key, whatever max-keys asked. The walk runs on the blocking
  pool, and the answer is a page of max-keys (1000 at most) with
  IsTruncated and a NextContinuationToken (the last key, hex); a
  continuation-token or start-after picks up after it.
- Every SFTP handler called std::fs on the async worker, so a slow or
  network disk stalled every other connection. Path calls are tokio::fs;
  a handle's reads, writes, fstat and directory pages run on the
  blocking pool with the handle moved there and put back.

Tests: paging through five keys two at a time takes three pages (one
page with all five before); a 6 MiB GET arrives whole with its length;
source pins keep the handler and the two S3 paths off the worker.

### Plugin host: the epoch ticker parks between hook calls, and a hook yields to the runtime (Gemini's review, O-3)

`2516c26f`, 2026-12-02

- The epoch ticker woke a thousand times a second for as long as a host
  lived, plugins running or not. It waits on a condvar while no hook
  call is in flight; call_hook holds a Ticking guard for the call. A
  deadline is set from the epoch at the call's start, so an epoch that
  stood still between calls changes no budget.
- A hook ran on the async worker without yielding: for its whole wall
  budget nothing else on that worker ran. The store yields every 10,000
  units of fuel (fuel_async_yield_interval).

Tests: an idle ticker doesn't tick, ticks during a call, and stops after
it; on a one-thread runtime, a task beside an endless hook ran 0 times
before and runs now. The app reads plugin manifests only and makes no
host yet, so today this ran in the crate's tests alone.

### Tree copy: a file's task spawned once a permit is free, finished ones reaped as it goes (Gemini's review, O-2)

`9c064e32`, 2026-12-02

copy_tree_inner spawned a task for every file the walk found before
taking a concurrency permit, and reaped none until the walk ended: a
million-file tree held a million live tasks waiting on the semaphore,
and an Abort waited for the whole walk. The dispatcher now takes the
permit first, which holds the walker back through its two-chunk
channel, and reaps finished tasks before each spawn (absorb, shared
with the final drain), so an error or an Abort stops the walk at once.

The test copies 400 files at concurrency 2 while watching the
runtime's live tasks: 402 at once before, a handful now.

### Journaled copies checkpoint every 2 s, not every 50 ms (Gemini's review, O-1)

`70cb56b8`, 2026-12-02

A journaled copy checkpointed with every progress event: each time a
flush, an fdatasync of the destination and a journal transaction,
twenty a second per file, cutting a disk's sequential speed. The first
checkpoint still goes with the first progress event, so a short copy
is on record; the rest come every CHECKPOINT_MIN_INTERVAL (2 s). A
crash loses at most that much of the copy, and the resume probe already
handles a destination ahead of its checkpoint.

The test paces a 4 MiB journaled copy to about two thirds of a second:
16 checkpoints before, 1 now.

### Phone app: a 192 icon for install, no maskable claim its art can't keep, no language asked for nothing (Gemini's review, B-116)

`7b634c7a`, 2026-12-02

- Chromium installs a PWA that has a 192x192 icon, and the manifest had
  none. icon-192.png is resized from the 512 art.
- The 512 icon was declared "any maskable", but its art runs to the
  edge: a mask's safe circle would cut its border and its lock badge.
  It's "any". A maskable icon needs padded art, which is the owner's to
  make or approve.
- The dashboard asked the desktop for its language on every connect,
  for translations no screen reads (every bundle but English is empty,
  and nothing uses the translator). The ask is gone; i18n.ts stays for
  when they're written.

### CLI: --log-level used, flags nothing reads refused, a refused path exits 9, no nameless match in verify, an empty folder is 0 files (Gemini's review, B-115)

`6cbb943f`, 2026-12-02

- --log-level was taken and nothing used it: no tracing subscriber was
  installed. The engine's tracing goes to stderr at that level (stdout
  stays the output's). tracing and tracing-subscriber were already in
  the workspace; the lockfile gains only the two edges.
- --profile was read by nothing, and --config only by `freally config`;
  both were taken and ignored. Where nothing reads them they're
  refused with ConfigInvalid, and their help says so.
- `schedule` exited 2 when the path guard refused a path, the code for
  "a plan has actions pending"; a spec's bad path is a bad config, 9,
  as a path that isn't absolute already was. Its doc follows.
- `verify` looked a non-UTF-8 name up as "", which matched a sidecar
  line with a digest and no name. Such a name matches nothing, and
  nameless lines are skipped.
- `copy` reported an empty folder's copy as one file (.max(1)); a
  single file's Completed event already counts it.

Each smoke case and the verify test failed against the old code first.

### A button's failed IPC call is shown as a toast, not dropped (Gemini's review, B-114)

`6702e1cf`, 2026-12-02

Buttons and menu items started an IPC call and dropped the promise it
returned: a failure was an unhandled rejection, and the person saw
nothing. orToast (lib/or-toast.ts) shows it as an error toast, through
errorText so a Fluent key reads as words. It's used at every call
Gemini named: the job menu's pause, resume, cancel, remove and the two
reveals (App); pause, resume and cancel all (Header, CompactView);
compact's expand; the details drawer's reveal; the resume prompt's
resume, discard and their all-buttons (a failed resume also went to the
console only); the scheduler's two pickers; the affinity panel's add
folder. The test pinning Don't resume's ask accepts the wrapper.

### Drop stack and paste chooser wear the theme chosen in Settings; the intro's fade timer cleared (Gemini's review, B-113)

`e9f40f3f`, 2026-12-02

The two secondary windows applied the OS's theme once at their start:
never the one chosen in Settings, never a change. followSavedTheme
reads the chosen theme at the start and again whenever the window comes
forward, and follows the OS while it's Auto. DropStack's dark rules
asked the OS (prefers-color-scheme) rather than the app's data-theme,
so on a light app over a dark desktop the stack was dark; they ask the
app now. The intro cleared its hold timer but not its fade's.

### File server: running means running, plain HTTP answers only HTTP's verbs, a missing root refused, repeated signed headers signed whole (Gemini's review, B-112)

`ae146f62`, 2026-12-02

- server_status said running for a server whose task had ended (an
  error, a panic). ServerHandle::is_running asks the task.
- Plain HTTP alone answered every WebDAV verb (PROPFIND, MKCOL, MOVE,
  LOCK...). dav_methods gives WebDAV's set only when WebDAV is chosen,
  HTTP's (GET, HEAD, OPTIONS, PUT unless read-only) otherwise.
- A served root that isn't a folder started a server answering
  "not found" to everything. It's refused at the start, as S3's is.
- SigV4 signs every value of a repeated header, comma-joined, with runs
  of spaces made one; only the first was taken, so such requests never
  matched their signature.

### Intro: its record written on a fresh install, one hand-over; a failed task keeps its progress (Gemini's review, B-111)

`20bce0ff`, 2026-12-02

- record_seen wrote beside the settings file without making its folder,
  which on a fresh install isn't there yet: the write failed, and the
  intro's Skip was never offered. It makes the folder.
- The page and the 12 s watchdog both hand over to the app, and the
  watchdog's showed again, and focused, a window hidden to the tray
  since. The first hand-over wins (a one-shot flag), as its comment
  always said.
- TaskRegistry::finish drew a failed task full, as if it had finished.
  Only a completed task goes to 1.0.

### Show in folder: a trailing backslash no longer escapes the quote, relative paths made whole, off the main thread (Gemini's review, B-110)

`4016cecb`, 2026-12-02

- Explorer's /select,"C:\dir\" read the trailing backslash as escaping
  the closing quote and opened the wrong folder. Trailing separators go;
  a drive root keeps its one and is written unquoted (it holds no space).
- A bare relative name's parent is "", which xdg-open can't open, and a
  name starting with '-' read to macOS's `open` as an option. The path
  is made absolute first (std::path::absolute, no disk access).
- reveal_in_folder ran on the main thread, and its exists() blocks for
  seconds on a share that's gone. It's async, on spawn_blocking.

`--` isn't added: xdg-open refuses it as an unknown option, and an
absolute path can't be read as one.

### Phone: stays connected when only the broker drops, old peers can't end new ones, hello first and under its own name, live files keyed by number (Gemini's review, B-109)

`217efa65`, 2026-12-02

- PeerJS's "disconnected" is the broker going, not the data channel,
  which keeps working; the phone read it as the session's end and
  showed "unreachable". With the channel open it stays connected and
  finds the broker again.
- An old peer's events, fired by the teardown of a new connect(), set
  the new attempt to disconnected or error. Each handler acts only
  while its peer and channel are the current ones, and teardown lets
  go of them before closing them.
- An answered send() left its 10 s timer running, and so did a
  settled wait for the connection (15 s). Both are cleared.
- The dashboard sent hello and its first refresh at the same moment,
  so the refresh could reach the desktop first. Hello goes first now,
  and under the name the phone was paired with: it said "phone", and
  the desktop showed that in place of the user's name.
- Live files were keyed by seenAt + idx + src, which adds the numbers
  first and repeats for two ticks a millisecond apart; Svelte 5
  refuses a repeated key. Each has its own number.

(the rest: `git show 217efa65`)

### Only the newest answer shown, one UAC prompt per click, folders to the group that asked (Gemini's review, B-108)

`01839dbc`, 2026-12-02

Six components asked the backend again before an earlier ask had
answered, and showed whichever answered last, even the older. Newest
(lib/newest.ts) hands each ask a ticket, and only the newest one's
answer is used:
- the history drawer: its search, which also waits now for the typing
  to stop instead of searching on every letter, and the open row's
  items;
- a past job's files: a late answer for an earlier job emptied the
  list or ended the loading;
- the hash inspector: files handed over while it hashed were refused,
  and listed beside the old files' digests. They're hashed, and the
  older report is dropped;
- the merge compare's blend: a slow earlier blend showed for the
  slider's new place. Each wave also gets its own inks; one prefix for
  both put two sets of the same gradient ids in the page.

The error modal and drawer let a second click on "retry elevated" open
a second UAC prompt while the first was up. The affinity panel added
picked folders to the group at the old index, which after a removal
was another group, or none.

### Preflight stops a copy onto a full disk; arrow keys move in the job list; start-with-OS waits for Apply; conflict dialog closes once (Gemini's review, B-107)

`4107dde0`, 2026-12-02

- destination_free_bytes answered 0 when it couldn't read the volume,
  the same as a full disk, and the preflight read 0 as "couldn't tell":
  a copy onto a full disk went ahead with a warning. It answers None
  now, and preflightStatus blocks on 0.
- The job list moved focus to the row's own sibling, and each row sits
  alone in its holder, so Up and Down did nothing. neighbourRow steps
  between holders.
- Start with the OS changed the OS the moment the box was clicked, so
  Cancel left it changed. Like every other setting, it waits for Apply
  or OK, and Cancel drops it.
- The conflict batch dialog: a second Close while the first was still
  skipping answered every waiting file again; Close cleared only the
  first job's rows and stayed open on the rest; a pattern rule went on
  the first job only; rows were keyed by src|dst, which repeats. Close
  runs once and drops exactly the rows it showed, rules go on every job
  shown, and each row has its own number.

### Job boost: cleared once its job ends, and a cleared boost not kept when the next fails (Gemini's review, B-106)

`19f9f85c`, 2026-12-02

A boost pauses the boosted job's running siblings until it's cleared,
and Clear Boost was offered only while the job was active: a boosted
job that finished, failed, was cancelled or was removed left its
siblings paused for good. An effect now clears a boost whose job ended
or left the list (boostOutlived). Boosting another job cleared the old
boost first but kept it when the new boost then failed, so its clear
was tried again; it's dropped as soon as it's cleared.

### Window: no listener or timer outlives its component, and toasts keyed by their own number (Gemini's review, B-105)

`4f338223`, 2026-12-02

Components awaited listen(...)/onEvent(...) and kept the stop it
returned. One that unmounted (a Settings tab switched away from, a
drawer closed) or whose effect re-ran before the await resolved had
already run its cleanup, so the listener, and its handler, stayed for
good. lib/held.ts holds them instead: held(start) for one (an effect
returns its stop), a Holder for a component's set; a stop that arrives
after the component went is used at once. DropStack, BackupSourcesView,
SyncDrawer, SanitizeTab, Header (five), PasteChooserWindow, RemotesTab
and DropStagingDialog use it, and a test scans every component for the
old shapes.

MobilePanel began its 2 s status poll, its waiting clock and its
transport subscription after awaits, so one begun after the panel went
ran for good; a gone flag stops each. App's bootMain does the same for
its stores' and tasks' listeners.

DropStack keyed its toasts by their text: two of the same words within
their 4.5 s shared a key, which Svelte 5 refuses. They have numbers.

### xtask release: pnpm run by the path that was found (Gemini's review, B-104)

`60b1b065`, 2026-12-02

On Windows Command::new("pnpm") looks only for pnpm.exe, while pnpm
installs a pnpm.cmd shim: which() found it, the path was thrown away,
and the release failed to start. The release runs the resolved path
(tool_command). The test runs npm's shim both ways: the bare name fails
to start, the resolved path runs.

### freally-i18n: its docs say what it is, a placeholder (Gemini's review, B-103)

`d9bd9d8e`, 2026-12-02

The crate's docs described a Fluent loader, a t!() macro family and
loader/bundle/macros modules, none of which exists here or anywhere; its
Cargo description promised the same. Both now say it is a placeholder
and point to where translation really lives: locales/<code>/freally.ftl,
the web UI's own loading, the shell's src-tauri/src/i18n.rs, and
xtask i18n-lint. Writing a loader nothing calls would be speculative.

### CLI: config keys checked and typed, reset keeps this machine's records, and every command tells a person and a script alike (Gemini's review, B-101)

`18494d1e`, 2026-12-02

- config set wrote a key that isn't there (a typo, or the snake_case
  of --help's own example transfer.buffer_size) and the round trip
  dropped it, while "set" was printed. Only an existing key is taken,
  and its value takes the setting's type (digits meant for a text
  setting stayed text; a word for a number is refused). The help's
  example is the real key, transfer.buffer-size-bytes.
- config reset --all wrote bare defaults, losing this machine's records
  (paired folders, schedules, repositories, the EULA's acceptance); it
  keeps them through carry_install_records_from, as the window's reset
  does.
- provenance verify said nothing at all in the terminal (only JSON
  records), and migrate, export, replicate, serve and repo repair said
  nothing under --json. OutputWriter::say writes a line in Human mode
  and an Info record in JSON mode; failures go through writer.error,
  which reaches both.

### Settings: saves at once each land whole, and portable bookmarks in any case and never climbing out (Gemini's review, B-100)

`733c4838`, 2026-12-02

- Settings::save_to and ProfileStore::write_profile staged through one
  fixed .tmp name, so two writers at once (the window and the CLI)
  wrote over each other's half, renamed it into place, or found it
  already moved (the test's eight writers hit NotFound). Both go through
  write_atomically: a staging name of the write's own (process, time, a
  counter), owner-only on Unix, renamed into place.
- portable::relativize compared the root case-sensitively, so on
  Windows a bookmark under it in another case stayed absolute and broke
  when the drive's letter changed; it compares whole components, in any
  case there. absolutize joined a stored bookmark that climbs (..) onto
  the root; such a path is returned as it is.

Not changed: load-time bounds. The fields named are clamped where
they're used (the sounds volume in sound.ts, the compression level by
CompressionLevel::clamp).

### Decrypt: a locked SSH key opens with its passphrase, and a folder import passes over what isn't an identity (Gemini's review, B-99)

`0bc2354b`, 2026-12-02

- add_ssh took a passphrase and threw it away, so an SSH key locked
  with one could never be used. The key is now given to age with the
  passphrase (Identity::with_callbacks), which unlocks it when it is
  first used. The test makes a locked key with ssh-keygen at run time
  (none is kept in the repository) and decrypts a message to it.
- load_identities_from read each file with read_to_string(...)?, so one
  encrypted .age file in the folder (binary, not an identity) failed the
  whole import. Each file is read to the size cap and passed over when
  it isn't text.

Not changed: "txt" stays an identity extension. age-keygen -o key.txt
is how age's own documentation writes a key, and a file there is only
ever parsed as an identity, at most 64 KiB of it; the comment that said
otherwise now says so.

### Cloud: no remote file deleted for a local failure, SFTP folders made, a missing upload caught, and OAuth answered after its check (Gemini's review, B-98)

`e729068b`, 2026-12-02

- A streamed upload whose local file wouldn't open, before any writer
  existed, still ran the failed upload's cleanup and deleted the remote
  path: an earlier good copy under the same name (the test saw it
  gone). The cleanup runs only once the remote writer was opened.
- SFTP made only the upload's own folder, so an upload two folders deep
  failed; every folder on the way is made, shallowest first.
- verify_upload answered an object that wasn't there at all as
  Unverified ("no comparable checksum") when round trips were off; it's
  VerifyError::Missing. A round trip reads the object in 8 MiB windows
  where the target is an OpenDAL operator, instead of holding it whole.
- The OAuth loopback told the browser "authorization complete" before
  the redirect's state was checked, so a forged or stale redirect was
  answered as a success. redirect_outcome decides first; a failure is
  answered 400 with the failure page.

### Mobile push: one APNs token for its pushes, error bodies bounded, and the QR's scale checked (Gemini's review, B-97)

`af038acd`, 2026-12-02

- APNs refuses a provider that mints a new token more often than every
  20 minutes (429, TooManyProviderTokenUpdates), and ApnsSigner signed
  a new one for every push. It keeps the token for 45 minutes (within
  Apple's 20 to 60), shared by its clones, as FcmSigner already keeps
  Google's.
- An error status's body was read whole, however large a server made
  it; 16 KiB of it is kept for the message.
- generate_qr_png's size * scale and dim * dim * 4 were unchecked, so a
  large scale overflowed or asked for a vast buffer; a scale past 16
  (the callers use 4 to 8) is refused.

### Audit log WORM: the log reopens on Windows, and the flag is set on the sink's own file (Gemini's review, B-96)

`a1642fd9`, 2026-12-02

- Windows' write-once guard was the read-only attribute, which also
  refuses the append open that reopens the log: from the second start
  on, the audit sink failed with access denied (the test saw it). The
  guard is now the deny entry the module's own notes describe: everyone
  is denied writing over the log's bytes (FILE_WRITE_DATA), while
  appending and the rename rotation needs stay allowed. A truncation is
  refused; an attribute an earlier version set is cleared; applying it
  again at each start adds no entry (tested).
- On Linux and macOS the flag was set by reopening the path (on macOS a
  lossy UTF-8 copy of it), so a path swapped for a link between the
  sink's open and the flag could send it elsewhere. apply_worm_to sets
  it through the sink's own descriptor (FS_IOC_SETFLAGS; fstat and
  fchflags), at open and at rotation.

Checked: Windows tests and clippy; Linux (WSL) tests and clippy; the
macOS module compiled and linted alone for aarch64-apple-darwin.

### Bottleneck: a reading that isn't a number can't hide a busy disk (Gemini's review, B-95)

`c588ac63`, 2026-12-02

classify_snapshot picked the most saturated resource with total_cmp,
which orders NaN above 100: a NaN reading (a CPU counter's first
sample) won the pick, failed the 85 % threshold, and a 99 %-busy
destination disk came out Unknown. A reading that isn't finite counts
as 0 there.

### VSS: COM left as found, and a shadow that can't be described isn't left on the volume (Gemini's review, B-94)

`34b18a98`, 2026-12-02

- Every CoInitializeEx, S_FALSE included, adds to the thread's count
  and wants its CoUninitialize; none was ever made. ensure_com_initialised
  returns a guard (ComInit), held before the COM objects it serves so
  it drops after them, and only a call that counted is undone. The
  test, on a thread of its own, saw S_FALSE (a count still held) before.
- A failure at GetSnapshotProperties, after DoSnapshotSet had made a
  persistent shadow (VSS_CTX_APP_ROLLBACK), returned the error and left
  the shadow on the volume for good. It is deleted first, through the
  instance that made it. (VSS needs Administrator, so this path can't
  run in the suite here; the two VSS round-trip tests stay ignored.)

### Shell extension: a copy's items read without using them up, failures never S_OK, and the DLL's whole path (Gemini's review, B-93)

`e88c5c8e`, 2026-12-02

- Reading a copy's items ran the caller's IEnumShellItems to its end.
  The operation keeps that enumerator to perform from, so when the
  handler then left the copy to Windows, Windows found nothing to copy
  (the test saw 0 items left). items_paths reads a Clone(), or reads
  and Reset()s one that can't clone.
- An io::Error with no OS code became HRESULT::from_win32(0), which is
  S_OK: a failed spawn told the shell it had worked. io_error_hresult
  gives E_FAIL then (com.rs, drop.rs).
- The DLL's path was read into a MAX_PATH buffer, so an install deeper
  than 260 units registered, and searched beside, a cut-off path. The
  buffer grows until the whole path fits, read as UTF-16.

Not changed: register_server runs only from DllRegisterServer, inside
the loaded DLL, so the "registers the calling .exe" case doesn't arise;
the rlib fallback to the exe's own folder is what spawn.rs and the
in-process tests rely on.

### Windows native copy: one Started for a sparse file, empty files copied, and the real volume's sector size (Gemini's review, B-92)

`ae52b6b3`, 2026-12-02

- A sparse source on Windows 11 22H2+ goes through CopyFile2, which
  sends its own Started and runs its own progress watch, after the
  caller had sent one and started one: every sparse file started twice
  (the test saw 2). The sparse dispatch now comes first.
- debug_assert!(total > 0) panicked a debug build on an empty file,
  which CopyFileExW copies like any other.
- sector_size_for asked the drive root (ancestors().last()): a volume
  mounted in a folder answered for the drive it sits on, and a relative
  path for nothing. GetVolumePathNameW finds the volume.
- The AppleDouble sidecar counted its entries with streams.len() as
  u16, which wrapped past 65,535; more than fit is refused. The NTFS
  stream search closes its handle on every way out (a guard).

(the rest: `git show ae52b6b3`)

### Hourly backups: due through a repeated fall-back hour (Gemini's review, B-91)

`a6191295`, 2026-12-02

The hourly schedule found the top of the hour with with_minute(0),
which re-resolves the local time and gives up (single() -> None) in the
hour a DST fall-back repeats: next_after was None and is_due false for
that whole hour. It takes the minutes, seconds and nanoseconds off the
instant instead. The test walks every repeated hour of 2026 in the
machine's own zone (Central time here; a zone without DST has none)
and failed at the first one before the change.

### History: deletes whole or not at all, a panic doesn't end it, hashes exact, and search folds case past ASCII (Gemini's review, B-90)

`9915e4a3`, 2026-12-02

- delete_job and clear_all ran their two DELETEs outside a transaction,
  so a failure between them left a job without its items; each runs in
  one transaction now (the test makes the second delete fail).
- Every call locked the connection with .expect(): one panic while it
  was held poisoned the lock and every later call failed for good
  (WorkerPanicked). lock_conn recovers it; SQLite is sound, since a
  transaction the panic left is rolled back as its guard unwinds.
- versions_for_path padded or cut a hash of the wrong length to 32
  bytes and returned it as the real one; it's an error now.
- The search lowercased its words with Rust's rules but the paths with
  SQLite's ASCII-only LOWER(), so "É" never found "Élan". Both sides go
  through freally_lower, Rust's lowercasing registered on each
  connection (rusqlite's "functions" feature, the same crate).

Not changed: the busy timeout. rusqlite already gives every connection
a 5-second one, so a second writer is waited for (a test now pins it:
a write waits out another program's exclusive lock).

### Dry run and path rules: a deep tree walked on the heap, and three Windows edge cases (Gemini's review, B-89)

`bd49dcee`, 2026-12-02

- compute_tree_diff's walk recursed once per folder level, so a deep
  enough tree overflowed the walking thread's stack (the test, on a
  128 KiB stack over 1,000 levels, overflowed). It keeps a stack of
  folders now. A folder or entry it can't read is reported Ambiguous,
  as the function's own doc said, instead of dropped.
- "CON .txt" is the console on Windows (a stem's trailing spaces don't
  count) but wasn't caught as reserved.
- apply_long_path_prefix refused any path containing "..", so a name
  like report..v2.pdf never got the long-path prefix; only a ".."
  segment climbs (split on both separators, the same on any host).
- translate_path let a 260-unit path through while
  too_long_for_windows (and Windows) allow 259.

Not changed: the walk doesn't follow links or junctions (DirEntry::metadata
doesn't traverse them, and a link to a folder reports as a link), so the
junction-cycle part doesn't hold.

### Engine: every copy path ends once, cleans up after itself, and a move skips nothing a copy does (Gemini's review, B-88)

`d1034d96`, 2026-12-02

- The transform, cloud, sparse and symlink paths sent their own
  Completed whatever the source-stability guard asked, so a torn file
  under Fail ended with both Completed and Failed, and under Warn its
  Completed came before the verdict. They now hold it for the guard
  (complete()), as the dense path does.
- A link copied over an existing destination failed with AlreadyExists
  though overwriting was allowed; the file or link there is versioned
  and replaced, as the dense path's truncate replaces it.
- Under Fail, a cloud upload's "destination" (a remote key) was
  removed as a local path; it no longer is.
- The cloud and transform paths dropped their CopyControl unread: a
  pause or cancel is heard before the sink starts (the sink runs the
  whole transfer in one call). Cloud progress ticks use try_send, so a
  reader that stopped reading can't hold the upload.
- The sparse path's failures after the destination existed (pre-size,
  source open, flush, metadata, verify) left a full-size file of zeros
  and sent no Failed; they now go through finalize_error. Its progress
  counted only data written, so a sparse file's bar (and the tree's
  totals) stopped short; it reports …

(the rest: `git show d1034d96`)

### Queues: a job's first end stands, and no job routed into a pruned queue (Gemini's review, B-87)

`c880f0c8`, 2026-12-02

- mark_completed and mark_failed overwrote any other end, so a cancel
  that raced the last write was reported as a success, and a failure
  after a success replaced it. Both now leave a job that has ended
  (JobState::is_terminal) as it is.
- QueueRegistry::route let go of the registry between finding the queue
  and adding the job; a prune in between saw the queue empty and dropped
  it, and the job went into a queue nothing listed (the power rules, the
  tab strip and every other reader lost it). The find and the add are
  now one critical section; move_job_to_queue holds the registry through
  its transfer the same way, and prune_empty judges each queue once.
  The stress test lost 24 to 28 of 20,000 jobs on the old code, every
  run; none now.

### Clipboard: a paste read in one session, local file URIs only, and the Mac's pools drained (Gemini's review, B-86)

`4d1c40a5`, 2026-12-02

- Windows: a paste opened the clipboard twice, once for the files and
  once for Explorer's cut/copy flag; another app holding it at the
  second open turned a Cut into a Copy, and the clipboard could change
  between the two. read_paste now reads both in one session; the module
  opens the clipboard in one place (open_session), pinned by a test on
  its text (a real one would overwrite the user's clipboard).
- Linux: file://localhost/home/a kept "localhost/home/a", a relative
  path. macOS: a remote host (file://server/a) became a local folder.
  Both now go through file_uri_bytes: file:///a or file://localhost/a
  in any case, and a remote host names nothing.
- macOS: the pasteboard calls run on Tokio's threads, which have no
  autorelease pool, so what they autoreleased stayed until the thread
  ended, and a polling watcher's threads never do. Each call now runs
  in a pool of its own.

Checked: Windows tests and clippy; Linux (WSL) the clipboard tests and
clippy; the macOS module compiled and linted alone for
aarch64-apple-darwin with the same objc2 crates (the whole app needs
Apple's SDK for its C dependencies).

### Backup sources: filters editable, and a failed run always said so (Gemini's review, B-85)

`d0cdd568`, 2026-12-02

- A source's include filter and its skip-hidden switch, saved by an
  add, were never sent back (SourceConfigDto) and an edit couldn't
  change them (sources_update). Both now travel, the edit form offers
  them (reusing the add form's words), and an update that doesn't name
  them keeps them.
- run_backup returned before backup-failed was sent when the task died
  (a JoinError through ?) or the last-run save failed (persist()?), so
  the window showed the source running for good. A dead task is a
  failure like any other (join_backup), and a failed save is logged:
  the in-memory settings still hold the attempt, so the schedule
  doesn't re-fire.

### File list import: a root holds whole folders only, in any case on Windows (Gemini's review, B-84)

`f3a45a05`, 2026-12-02

common_root's Windows fallback compared lowercased strings, so a
Photos folder "contained" Photos2026 and the suggested root came out
one level too shallow; plan_import used a case-sensitive strip_prefix,
so on Windows a differently cased path fell into the flat group. Both
now use strip_root: whole components, compared in any case on Windows.

### Filename doctor: names cut by UTF-16 units, and the folders on the way judged too (Gemini's review, B-83)

`a06c5b94`, 2026-12-02

- An over-long name was cut to 255 characters, while the limit (and the
  doctor's own check) counts UTF-16 units: a name of emoji stayed too
  long after the fix. It's cut by units now, whole characters only, and
  an extension that leaves no room for the stem is cut with it.
- Only each file's own name was judged, so CON/a.txt passed though it
  can't land on Windows however the file is named. Each folder on the
  way whose name the target can't hold is now one row of its own, with
  the existing issue codes and a suggested name, renamed as a file is;
  apply takes renames deepest first, so the files inside a folder are
  renamed before it.

### Trash and undo: every outcome counted, Ctrl+Z past an undone job, and the undo's record right (Gemini's review, B-82)

`dc13f564`, 2026-12-02

- trash_delete counted the batch only inside the history branches, so
  with history on and its start record failing it reported 0 trashed
  after trashing the files; tally() counts first, history or none. A
  trash thread that died read as an empty batch (unwrap_or_default);
  it's an error now.
- Ctrl+Z took the newest succeeded copy or move, and offered it again
  once it was undone, with nothing left ready, so no older job could be
  reached. An undo job now records the job it undid (options_json
  {"undoes": id}), and undo_last_candidate takes the newest of the last
  50 copies and 50 moves that no succeeded undo names.
- An undone copy's item row named the original file as where the copy
  went; it went to the trash, and the row says "(trash)".

### Shell translations: a regional or cased tag gets its language (Gemini's review, B-81)

`1d8cc1d5`, 2026-12-02

translations() looked the tag up exactly, so es-MX, pt-br or FR fell to
English (the tray and the shell's own words), and normalise() matched
the language fallback's case exactly. translations() now goes through
normalise(), whose fallback ignores case and takes a language shipped
only with a region (zh -> zh-CN, pt-PT -> pt-BR).

### Collaboration roster: no stray admin key minted, and changes one at a time (Gemini's review, B-80)

`91621fdb`, 2026-12-02

collab_add_member fetched the admin key before reading the roster, and
fetching minted and stored a fresh key when the store had none. On an
install whose store lacked an existing roster's key (a restored config,
a new machine, portable mode toggled), an add stored a key that could
never match the roster. A roster that exists now takes a change only
from its own stored key (admin_key_for, which no longer mints); a key
is minted only for a new roster, and only when none is stored.

Two changes at once each read the roster and the later save dropped the
earlier's member, both staging through one collab-roster.json.tmp. A
lock holds each change from its read to its save, and each save stages
under a name of its own. The test, run with the lock taken out, kept 2
members of 9.

The roster logic takes an AdminKeyStore (the credential store in the
app, memory in the tests: the store's file form costs seconds a read in
a debug build).

### Power rules: new jobs and saved Settings seen, and a thermal percent made a real cap (Gemini's review, B-79)

`27a83f19`, 2026-12-02

- The rules heard only the hardware: a job enqueued while on battery,
  metered or too hot ran on, and a changed rule waited for the next
  transition. enqueue_jobs and update_settings_with now nudge the
  subscriber (AppState::power_nudge), which applies the answer even
  when unchanged, so the new jobs are paused by it too.
- The observed power state advanced only while the rules were on, so
  turning them on acted on a stale state. It advances on every event.
- A thermal CapPercent went into combine() as a Cap { 0 } sentinel,
  which beat any stricter finite cap (a battery cap of 300 lost to
  "half speed"). compute_scoped_actions_at resolves the percent to a
  real cap first; the smoke test that pinned the sentinel now pins
  the new contract.
- The percent was taken of the live shape rate: u64::MAX with no limit
  set (a cap that held nothing back), and the power cap itself once one
  held (each pass shrank it again). It takes the user's own limit, else
  what the running copies measure ("percent of current rate", as
  Settings says); with nothing moving yet the rules look again every
  3 s.

### Live mirror: one per pair, both sides watched, Settings' engine, and stopped with its pair (Gemini's review, B-78)

`ee2170c5`, 2026-12-02

- Two starts could both pass `contains` before either inserted:
  try_claim checks and inserts under one lock.
- A stopped mirror's loop, ending late, removed the mirror started
  after it, and told the window the pair was no longer live: release
  forgets the pair only while it's still that loop's (Arc::ptr_eq on
  its stop flag), and only then sends live-mirror-stopped.
- Only the left side was watched, so a two-way pair missed every edit
  on the right, and a right-to-left mirror watched the wrong side:
  watched_sides opens a watcher on each side its changes come from.
- A round ran beside a manual sync of the same pair, both over its one
  database, and ignored Settings' tri-tree engine: each round claims
  the pair in the sync registry (waiting its turn; Stop ends the wait)
  and takes tri_tree from Settings, as start_sync does.
- remove_sync_pair left the pair's mirror running: it stops it.

### Explorer's icon: its size checked before a buffer is made for it (Gemini's review, B-77)

`38b43769`, 2026-12-02

explorer_icon_png sized its pixel buffer as (w * h * 4) as usize from
the bitmap Windows reported, unchecked: a zero or negative side, or a
huge one, overflowed or asked for a vast allocation. icon_buffer_len
takes only 1 to 1024 a side, and the icon is skipped otherwise.

### Exit with running jobs: the cancelled runners finish their writes first (Gemini's review, B-76)

`d5f97b14`, 2026-12-02

On "Exit and cancel the running jobs?", app.exit(0) came straight after
the cancel, before each runner wrote its cancelled status to the journal
and history. The next launch then offered to resume the jobs the user
had just cancelled.

Each run_job holds a LiveRunner, counted in AppState::live_runners until
it returns; the exit waits, up to 2 s, for the count to reach zero. The
queue's own Cancelled state can't serve: it flips at the cancel, before
the runner's last writes.

### Bandwidth source: a rule named only while its condition holds (Gemini's review, B-75)

`aa931eef`, 2026-12-02

build_shape_rate_dto reported "auto-cellular", "auto-metered" or
"auto-battery" whenever such a rule was set, on any network and any
power state, while effective_shape_rate applied the rule only when its
condition held. The rate and its source now come from one function,
shape_rate_and_source, so they can't disagree.

Not changed: Gemini's first half, TreeStarted resetting progress copied
during the streaming walk. The engine sends TreeStarted before the walk
and before any copy (tree.rs, both the copy and the rename path), so
there is no progress yet for it to reset.

### History re-runs and scripted enqueues: Settings' options, and checked paths (Gemini's review, B-74)

`bec6ace8`, 2026-12-02

A re-run from History built bare engine defaults: no verification, no
timestamps, ACLs, sparseness or source-stability policy, and the
drive's worker count ignored. Its stored paths were enqueued unchecked,
and a destination folder since removed failed deep in the runner.

rerun_plan now runs the stored paths through the traversal check,
refuses a destination that's no longer a folder (the same key the
window's enqueue uses), and takes its options from settings_job_options,
as a Drop Stack job does.

The scripted enqueue (--enqueue --destination) verifies and keeps
metadata as Settings say too (scripted_job_options), while keeping its
fixed collision and error policies and applying no filter, so a script's
list is still copied whole, the same way every run.

### Size walks: the deadline checked at every entry, and no recursion (Gemini's review, B-73)

`2af98a1c`, 2026-12-02

path_total_bytes checked its 2-second budget only between roots, so one
big root ran past it; every size walk and the streaming file walk
recursed once per folder level, so a deep enough tree could overflow
the walking thread's stack.

One walker, walk_size_until, now serves path_total_bytes,
path_metadata and path_sizes_individual: a stack instead of recursion,
the entry limit and an optional deadline checked at every entry.
walk_dir_entries_streaming keeps a stack of open folders, in the same
depth-first order.

### Settings saves: the lock held from the read to the swap, so no save is lost (Gemini's review, B-72)

`4e07c880`, 2026-12-02

update_settings carried the backend-owned groups (pins, remotes,
repositories, the EULA acceptance...) from a snapshot taken before the
write lock, saved, and only then swapped; eula_accept saved a whole
snapshot the same way. A command that saved settings in between (a
remote added, a pin, the EULA accepted) was overwritten on disk and in
the app.

The new AppState::update_settings_with holds the write lock from the
read of the current settings to the swap: the change is made on a copy,
the copy is saved, and only then is it live, so a refused change or a
failed save leaves both as they were. eula_accept and apply_settings
(every Settings save, Reset and Load Profile) go through it;
update_settings carries the backend-owned groups from the settings as
they are under the lock.

Tests (both watched failing first: there was no such update): another
writer cannot get the lock while a change is being made, and the change
is what is live after; a refused change leaves the settings as they
were. App library 425 pass, command layer pass; clippy -D warnings
clean. Reviewed by Claude (simplify, code review, security review)
before this push.

### OPAL encoders: their bounds checked in every build (Gemini's review, S-72)

`3f1772fc`, 2026-12-02

tiny_uint, short_bytes and medium_bytes checked their ranges with
debug_assert! only. A release build folded an out-of-range value or
length into the tag's bits and sent the surplus bytes as tokens of
their own. They are assert! now, with the panics documented. Every
caller today passes constants inside the ranges, and the module sits
behind the off-by-default experimental-tcg-opal feature; this keeps a
future caller from smuggling tokens.

Tests: one #[should_panic] per encoder. Watched failing first in a
--release run (in a debug build the old debug_assert! already
panicked), and passing in release after. freally-secure-delete with
the feature: every test target passes; clippy -D warnings clean with
and without the feature. Reviewed by Claude (simplify, code review,
security review) before this push.

### Elevated helpers: request lines read to a limit (Gemini's review, S-71)

`b2a10f99`, 2026-12-02

Both elevated helpers read each request line whole, as long as the
peer liked, into memory.
- freally-helper: transport::read_line reads no further than
  MAX_LINE_BYTES (1 MiB, room for two of Windows' longest paths) and
  returns the new TransportError::LineTooLong past it; the helper's
  loop ends on that error. The line is now parsed from bytes
  (serde_json::from_slice), so invalid UTF-8 is a malformed request the
  helper answers, as other malformed JSON already was, rather than an
  I/O error that ended it.
- freally-helper-vss: the loop reads through read_request, capped at
  64 KiB (a request names a volume or a shadow id); a longer line ends
  the loop, which releases the shadows it owns, as EOF does.

Tests (both watched failing first): a line past each cap is refused,
and the transport one leaves at most cap + 1 bytes read; an ordinary
line and EOF still read as before. freally-helper and freally-snapshot
pass every test target on Windows, freally-helper on Linux (WSL) too;
clippy -D warnings clean; the app checks. Reviewed by Claude (simplify,
code review, security review) before this push.

### Windows installer: no downgrade over a newer version (Gemini's review, S-70)

`7f9331e3`, 2026-12-02

bundle.windows.allowDowngrades was true, so an older build, with
whatever it had not yet fixed, could install over a newer one. It is
false now: going back to an older version means uninstalling first (the
settings and history stay in the profile).

Test: phase_16_package's new the_windows_installer_refuses_a_downgrade
reads tauri.conf.json and pins it false, watched failing first. The
package smoke tests all pass.

The rest of the fleet sets nothing here, and Tauri's default is true:
whether they follow is noted for the owner.

### Elevation: the grant recorded only once consent is given, and retried files written back to the job (Gemini's review, S-69)

`385d228b`, 2026-12-02

- elevate_batch_apply recorded ElevationGranted before the UAC/polkit
  prompt, so a cancelled consent read in the audit log as a grant. Tier
  2 now lives in escalate(), which records the grant only after the
  elevated retry runs. A declined or unavailable consent stays on the
  record through each file's failure ("elevation unavailable or consent
  declined"), as before. No new audit event type was added: that would
  change the log's schema, and the per-file records already say what
  happened.
- The files a retry copied were never written back to history, so the
  job kept listing them as failed: the ledger offered them for
  elevation again, and the failed-items export listed them. New
  History::mark_retried_ok turns each failed row of a retried
  (src, dst) into ok with its size, clearing the error, and moves the
  job's files_ok / files_failed with them, in one transaction. A row
  that was not failed is left alone.

(the rest: `git show 385d228b`)

### Ask before an action that cannot be undone (Gemini's review, S-68)

`a2ade060`, 2026-12-02

Nine actions ran on a single click with no way back. Each now asks
first, through askConfirm (which waits for the answer), before the call
that does it:
- Library: forget a snapshot; prune to the newest N;
- repository wizard: revoke an access key;
- Remotes: remove a backend, which also deletes its saved credentials
  (the prompt says so);
- backup sources: remove a source (its snapshots stay);
- Scheduler: remove a schedule (it leaves the system scheduler too);
- Settings: delete a profile;
- resume prompt: Don't resume, and Discard all. The prompt sits in the
  button's handler (confirmDiscard): `discard` itself stays quiet,
  because the automatic path that drops a job with nothing to resume
  calls it.

Nine new messages in all 18 locales, each in that locale's existing
words for snapshot, repository, profile and so on (written by Claude;
a native speaker's read is welcome).

(the rest: `git show a2ade060`)

### Settings and the repository wizard: secrets cleared on close, the Pushover token hidden (Gemini's review, S-67)

`d4fc2c2b`, 2026-12-02

Both dialogs stay mounted while closed, so what they held was there
again on the next open:
- the repository wizard: the passphrase, the old and new passphrase,
  the new key's passphrase, the authorising passphrase, and a recovery
  code shown once;
- Settings: a new identity secret, the secret typed to open a team
  file, and the recovery page's address (it carries the token) left
  shown.

Each dialog now clears them, with its open panels, when it closes. The
authorising passphrase is also cleared after a key is added, as the new
key's fields already were. The Pushover token is a password field
(autocomplete off), not plain text.

Tests (tests/unit/secrets-cleared-on-close.test.ts, both watched
failing first): the wizard mounted, every passphrase field typed in and
a recovery code minted, closed and reopened, shows five empty fields
and no code; Settings' source has the token as a password field and an
on-close effect clearing the three. jsdom has no Web Animations, so the
test gives the dialog's transition one that finishes at once. Unit
suite 44 files / 189 tests pass; svelte-check 0 errors, 0 warnings.
Reviewed by Claude (simplify, code review, security review) before this
push.

### Mobile: the install QR always encodes the published phone app; a broker address takes no path (Gemini's review, S-66)

`47a08238`, 2026-12-02

- mobile_onboarding_qr took an address from the page and encoded
  whatever came into the install QR: a javascript: URL or a look-alike
  site, scanned by a phone trusting this app. No caller ever sent one
  (both passed null), so the parameter is gone and the QR encodes
  PWA_BASE_URL, always. The two callers no longer pass it.
- validate_peerjs_broker dropped everything after the first `/` of an
  `https://` address unread, so `https://0.peerjs.com/../../evil` was
  accepted. A trailing `/` is the only path allowed now.

Tests (both watched failing first): three https addresses with a path
are refused, and the existing accepted forms (a trailing `/` included)
still pass; the install QR's address is the published phone app.
freally-mobile 53 + 8 pass; app library 421 pass; clippy -D warnings
clean on both; svelte-check 0 errors, 0 warnings; unit suite 187 pass.
Reviewed by Claude (simplify, code review, security review) before this
push.

### Prune by the engine's clock, never the page's (Gemini's review, S-65)

`c017769b`, 2026-12-02

repository_prune_policy, repository_prune and repository_prune_preview
took `now_ms` over IPC and measured snapshot ages against it. A page
with a wrong clock, or a forged call carrying a far-future time
(i64::MAX), made every unpinned snapshot look old enough to remove.

The three commands now read the time themselves
(chrono::Utc::now().timestamp_millis(), as the scheduler already does),
the preview by the same clock as the prune it previews. The IPC
wrappers and their two callers (the Library drawer, the backup sources
view) send no clock.

Test: tests/unit/prune-clock.test.ts pins what each wrapper sends, with
toStrictEqual (toHaveBeenCalledWith ignores a property that is present
but undefined), watched failing first (nowMs was sent). Unit suite 43
files / 187 tests pass; svelte-check 0 errors, 0 warnings; app library
420 pass; clippy -D warnings clean. The WebKit spec's prune mock
matches by id and is unaffected. Reviewed by Claude (simplify, code
review, security review) before this push.

### CSV exports: a cell that reads as a formula is made text; the certificate's signing key read first and capped (Gemini's review, S-64)

`4438dd29`, 2026-12-02

- CSV: the failed-items, preflight, certificate, error-log and history
  exports wrote file names and error messages as they were, so a name
  starting with `=`, `+`, `-`, `@`, a tab or a CR ran as a formula when
  the file was opened in a spreadsheet. One guard,
  freally_history::csv_formula_safe, now gives such a cell a leading
  `'` (text) in all three escapers; a plain number (`-1`) is left as it
  is.
- The failed-items CSV is also read back as a file list. Its reader
  takes the guard's `'` off again (csv_formula_restore, the exact
  inverse), so a path like `-draft.txt` or `@eaDir/x.bin` round-trips.
  Found while checking the guard: without it, the guard would have
  broken that round trip.
- Certificate export: the signing key file was read whole, whatever its
  size, on the async thread, and only after the certificate was
  written, so a bad key left a certificate with no signature. The key
  is now read first, off the async thread (spawn_blocking), refused
  unread past 16 KiB; only then is anything written.

(the rest: `git show 4438dd29`)

### Autostart: the Linux entry escaped by the Desktop Entry rules, and no control characters (Gemini's review, S-63)

`377d8aa3`, 2026-12-02

render_desktop_entry escaped only `"` in the program path, and with a
single backslash where the string rule needs it doubled. An install
folder holding `$`, a backtick, `\` or `%` gave an Exec line that ran
something else or nothing, and a newline in the path or the app's name
wrote extra keys into the entry.

Now, inside the quotes, `"`, `` ` ``, `$` and `\` take a backslash and
the string rule doubles every backslash (`\$` is written `\$`, a
backslash `\\`); a literal `%` is `%%`; Name and Comment double a
backslash; and a control character in the path or the name is refused
(AutostartError::ControlCharacter). It returns a Result now; its one
caller passes the error on.

Tests (both watched failing first): a path with each special character
renders the exact escaped Exec line; a newline or CR in the path or the
name is refused. freally-platform: every test passes on Windows and
Linux (WSL); clippy -D warnings clean on both. Reviewed by Claude
(simplify, code review, security review) before this push.

### Watcher: every path of an event checked against the root, and no `..` in an unresolved one (Gemini's review, S-62)

`987f9cab`, 2026-12-02

- Only an event's first path was checked against the watched root. A
  rename out of the root came through as Renamed(inside, outside),
  handing a sync consumer an outside path as the file's new name; a
  rename into the root was dropped whole. Every path is now checked.
  A rename across the root's edge keeps the half inside (moved out is
  Removed, moved in is Created, both through the usual filter), and any
  other event reaching outside is dropped.
- A path that no longer resolves (already deleted) was judged by its
  prefix alone, so root/gone/../../x counted as inside. Such a path
  must now hold no `..`.

Tests (all three watched failing first): a rename out of the root gives
Removed(from); a rename in gives Created(to); a climbing path that
can't be resolved is outside, with the root given plainly and in its
canonical form. freally-watch: every test passes (33 + 4) on Windows and
Linux (WSL); clippy -D warnings clean on both. Reviewed by Claude
(simplify, code review, security review) before this push.

### Mount: no placeholder chunk store at a fixed temp path (Gemini's review, S-61)

`e71e8b53`, 2026-12-02

With no chunk store given, the FUSE and WinFsp backends each opened a
placeholder store at <temp>/freally-mount-empty-<pid> (and
freally-winfsp-empty-<pid>) with .expect(): a second mount in the same
process found the first one's database locked and panicked, and another
user on the machine could create that path first. The placeholder only
ever went to MountTree::build, which never read it; the filesystems
themselves already take the real store, or none.

MountTree::build now takes the job list and the layout only, and both
placeholders are gone. Docs updated to match.

Tests: the mount smoke tests and the FUSE read test now build their
trees with no store (watched failing first: build took three
arguments). freally-mount: every test passes (37 + 11 + 3) on Windows
and, with --features fuse, on Linux (WSL), where the FUSE-only read test
runs; clippy -D warnings clean on both; the app checks. The WinFsp body
was not compiled here (the WinFsp driver is not installed on this PC);
its change mirrors the FUSE one line for line. Reviewed by Claude
(simplify, code review, security review) before this push.

### Cloud: a real Azure account name, no SFTP path above the root, owner-only credential temp files, redacted OAuth Debug, provider-only device pages (Gemini's review, S-60)

`c704c742`, 2026-12-02

- Azure: the account name went into the endpoint's host as typed, so
  `evil.example/x?` or `a@b` sent the requests, and the account key,
  somewhere else. It must now be an Azure storage account name: 3 to 24
  lowercase letters and digits.
- SFTP: a key with a `..` segment resolved above the configured root,
  and a NUL went through. resolve() now refuses both; `..` inside a name
  (`a..b`) is a name.
- Credentials: the encrypted file was written under a fixed
  `.age.tmp` name with the default permissions, then narrowed, and it
  wrote through whatever already sat at that name. The temp file now has
  a name of its own (pid and time), is created new (never opened over
  something there) and owner-only from creation on Unix, is synced
  before the rename, and is removed if the write fails. The decrypted
  and the serialised plaintext buffers are wiped on drop (zeroize,
  already in the tree through secrecy, now a direct dependency).
- OAuth: Debug printed the device code, and PKCE's verifier and state
  (the authorize URL carries the state), whole. Both structs now print
  them as [redacted].
- OAuth device flow: any HTTPS page the response named was opened in
  the browser. …

(the rest: `git show c704c742`)

### Plugins: bounded reads, no WAT parser in shipped builds, safe capability scopes, and only declared hooks run (Gemini's review, S-59)

`ff36821d`, 2026-12-02

- The plugin module and its plugin.toml were read whole, whatever their
  size. read_capped() refuses past 64 MB (the module) and 64 KB (the
  manifest) unread, and reads through the cap.
- wasmtime's `wat` feature (the text format, for the smoke tests) was on
  in shipped builds, so the WAT parser was reachable from any plugin
  file. It moves to [dev-dependencies]; resolver 2 keeps it out of
  normal builds, and the app loads only compiled plugin.wasm.
  `cargo tree -e features` for the app now lists no "wat".
- A capability scope could climb out with a `..` segment or carry
  control characters; both are refused (`..` inside a name, `sub..dir`,
  is only a name).
- call_hook dispatched any hook, whatever the manifest declared. A hook
  the manifest does not declare is now refused before anything runs, as
  PluginError::HookNotDeclared.

Kept as it was: the compile-before-manifest order, which the existing
tests pin for their diagnostics. With both reads capped, the order no
longer decides how much work a bad plugin can cause.

(the rest: `git show ff36821d`)

### Recovery UI: security headers on every response, no empty token, and bounded queries (Gemini's review, S-58)

`b689347d`, 2026-12-02

- The recovery pages carried no security headers, though tower-http's
  set-header layer was already a dependency. Every response, the 401
  included, now has a CSP (default-src 'none', the pages' own inline
  style, forms to themselves, no base, no framing), X-Frame-Options
  DENY, nosniff, Referrer-Policy no-referrer (the address can hold the
  token) and Cache-Control no-store.
- serve() accepted an empty token, and an empty presented token then
  matched it. It now refuses one (ServeError::EmptyToken). The app
  already mints a token on first enable, so a real start never meets it.
- The jobs list read every job ever run; it now shows the newest 500. A
  job's detail page read every item row the job recorded, however many;
  it now reads the first 2,000 (plus one, to know) through the new
  History::items_for_page (LIMIT), and says "Showing the first 2000
  items" when the list is cut.

(the rest: `git show b689347d`)

### SFTP and HTTP servers: bounded handles, channels and writes, the root protected, secrets compared by digest (Gemini's review, S-57)

`38238660`, 2026-12-02

File Manager's homelab server (freally-server):
- Open SFTP handles were unbounded, so a client could hold file
  descriptors without limit. A session now holds at most 1,024
  (MAX_OPEN_HANDLES); opendir and open refuse past that.
- opendir read a directory's whole listing into memory, however large.
  The handle now keeps the ReadDir and readdir reads a batch at a time.
- write accepted any offset, so a tiny write far past the end grew the
  file by that much at once. A write may now start at most 64 MB
  (MAX_WRITE_GAP) past the current end: room for a client's parallel
  writes arriving out of order, not for a hole of any size.
- rmdir("/") and rename("/", …) acted on the served root itself; so did
  renaming something onto "/". All three are refused.
- Channels opened and waiting for their subsystem request were kept
  without limit, and a closed one was never let go. At most 8 wait at
  once (past that the channel is refused), and channel_close now frees
  its slot.
- The HTTP and SFTP password and token checks used subtle's slice
  compare, which returns at once when the lengths differ and so told a
  prober the secret's length. Both now go through secret_eq(), which
  …

(the rest: `git show 38238660`)

### System paste and CLI enqueue: links are never followed, the verb is checked, and the manifest is bounded (Gemini's review, S-56)

`badf0712`, 2026-12-02

- plain_transfer (the "System copy / move" paste on Linux and macOS)
  followed symlinks as it recursed. A link to its own folder recursed
  until the path was too long, and a link out of the tree copied whatever
  it pointed at. It now looks at each entry as itself (symlink_metadata)
  and copies a link as a link (on Windows, where this path is not used,
  a link is refused).
- Its self-paste check compared paths as written, so a destination
  reached through a link inside the source passed it. It now compares
  real paths (canonicalize), and falls back to the written ones only
  when a path cannot be resolved.
- system_paste took any verb that was not "move" as a copy. Only "copy"
  and "move" are accepted; the UI's own type already allows only those.
- `--files-from` was read whole, whatever its size: it is now refused
  past 64 MB and read through the cap. The paths it lists already went
  through the same traversal check as the argv paths. `--relative-to`,
  which shapes where each file lands, gets that check too.

(the rest: `git show badf0712`)

### Bug reports: the home path and username are scrubbed in every spelling, and crash files are capped and owner-only (Gemini's review, S-55)

`5e81627a`, 2026-12-02

- scrub() replaced the home path only in the exact spelling the OS gave
  it, case and separators included. A Windows backtrace or log spells
  the same path `c:/users/name/…` or `C:\USERS\NAME\…`, and those kept
  the username in a report meant to carry none. scrub_with() now redacts
  the home path with either separator and in any ASCII case, and the
  username likewise. The username is taken after the last separator of
  either kind, so the scrub behaves the same on every OS. Over-redaction
  is the safe side; the user reads the report before anything is sent.
- Crash files had no cap and the default permissions. write_crash_in()
  writes at most 20 unsent reports (past that, a new one is not written:
  none is deleted to make room, and sending or dismissing clears them).
  Each file is created owner-only (0600) on Unix, and with create_new
  and a nanosecond stamp, so two crashes in one millisecond no longer
  share a name.

(the rest: `git show 5e81627a`)

### Windows tools are started from Windows' own folders, never by bare name; logoff uses the real uid (Gemini's review, S-54)

`3c778bda`, 2026-12-02

shutdown, rundll32, reg, explorer and powershell were started by bare
name. Rust's Command looks in the app's own folder before System32, so a
tool of the same name there ran instead. For a portable copy in a
user-writable folder that matters most where the app runs elevated: the
reg.exe calls in the long-paths and explorer-hook jobs run with admin
rights.

freally_platform::system_tool(name) gives the full path in Windows'
own folders, taken from GetSystemDirectoryW / GetWindowsDirectoryW (not
%SystemRoot%, which the environment can change): explorer.exe in the
Windows folder, powershell.exe in System32\WindowsPowerShell\v1.0,
every other tool in System32. All eight listed launches use it, the
platform crate's own powershell call included. Elsewhere it is the bare
name, as before.

On Linux, Log off ran `loginctl terminate-user $USER`, and $USER is
whatever the environment says. It now passes the process's real uid
(getuid, via freally_platform::current_uid).

Not changed: the two `cmd /C mklink` launches in freally-sync are in
tests.

(the rest: `git show 3c778bda`)

### Elevated runs: each argument is quoted so Windows reads it back whole (Gemini's review, S-53)

`aa02ec99`, 2026-12-02

run_self_elevated passed its arguments to ShellExecuteEx's
lpParameters joined by spaces, as given. An argument holding a space, a
quote or a trailing backslash would be split or merged on the elevated
side of the UAC boundary. Today's callers pass fixed flags and CLSIDs
that is_clsid has already checked, so it was not reachable, but the
function was only safe by the callers' care.

command_line() now quotes each argument the way CommandLineToArgvW, the
parser the elevated process splits its line with, reads it back: quoted
when it holds a space or a quote or is empty, backslashes doubled only
before a quote, quotes escaped. An argument holding a control character
is refused.

Tests: the expected lines for a flag, a space, an inner quote, a
trailing backslash inside quotes, a bare path, an empty argument and a
control character (watched failing first against the old join: "a b"
went through bare); and, on Windows, a round trip through the real
CommandLineToArgvW returns every argument exactly, including
backslash-before-quote. App lib tests pass; clippy -D warnings clean;
rustfmt clean. Reviewed by Claude (simplify, code review, security
review) before this push.

### macOS Finder copy: only absolute paths reach osascript, so none can be read as an option (Gemini's review, S-52)

`fc44df1e`, 2026-12-02

The Finder copy ran `osascript -e <script> <destination> <sources…>`.
osascript reads its options up to the first non-option, so a
destination starting with `-` (`-e`) was read as a second `-e`, and the
path after it was run as AppleScript.

finder_args() now builds the list and refuses any path, destination or
source, that is not absolute. An absolute POSIX path starts with `/`,
never `-`, so no path can be taken for an option.

Adjusted from Gemini's fix: `--` before the paths was considered and
left out. Whether osascript passes `--` on into the script's argv cannot
be checked here (the owner has no Mac), and if it did, `item 1 of argv`
would no longer be the destination and every Finder copy would break.
The absolute-path rule closes the hole on its own.

(the rest: `git show fc44df1e`)

### Power: the thermal probe asks the OS, so a throttled CPU is seen at all (Gemini's review, B-57)

`3f8fbeca`, 2026-12-02

RealThermalProbe read CPUID leaf 0x16 and compared its base frequency with
its maximum turbo. Both are fixed spec numbers, not live readings, and the
maximum is never below the base, so the probe never reported a throttle.
The "When the CPU is thermal-throttling" rule (Pause by default) and the
diagnostics' thermal bottleneck could never fire.

It now asks the OS (ThermalKind::OsReported):
- Windows: CallNtPowerInformation(ProcessorInformation). Windows defines
  each processor's MhzLimit as its maximum times the current thermal
  throttle limit. The CPU is throttled when the average ceiling is under
  95 % of the maximum (freally_platform::thermal::processor_limits, and
  the pure `limited` decision). This PC reads MhzLimit = MaxMhz on all 32
  processors at rest: no throttle, as it should be.
- Linux: the thermal framework's CPU cooling devices under
  /sys/class/thermal (Processor, intel_powerclamp, cpufreq-*) with
  cur_state above 0. A cpufreq ceiling alone was not used: battery tools set
  it too, and that is no heat, and with Pause as the default that would
  pause copies on a cool laptop.
- Elsewhere, or when the OS does not say: not throttling, kind Unknown.

(the rest: `git show 3f8fbeca`)

### Remote cache: each write its own temp file, a failed refresh evicts; listing by prefix pinned (Gemini's review, B-47)

`03d7d6f0`, 2026-12-02

Gemini's B-47 had three parts.

1. Agreed, fixed. Every write_cached for one name used the same
   `<name>.partial` file. Two fetches of the same pack at once (a parallel
   restore) wrote into it together, and the rename then cached their mixed
   bytes for every later read to trust. Each write now has a temp file of
   its own (pid and a counter), and the rename is part of the success test.
2. Agreed, fixed. put() ignored a failed cache write, so a replaced object
   could keep serving its old cached body. write_cached now says whether it
   succeeded, and put() evicts the entry when it did not, so reads go to
   the backend. No test forces that failure: on Windows Rust opens files
   with delete-sharing, so replacing an open cached file succeeds, and
   there is no portable way to fail the write while the old file stays
   removable.
3. Disagreed. OpendalBackend::list("pack-") does list by name prefix:
   OpenDAL 0.59 treats a path without a trailing slash as a prefix. A test
   now pins it (pack-1 and pack-2 listed, index-1 not), so a future OpenDAL
   that changes this fails here, not in the chunk store's accounting.

(the rest: `git show 03d7d6f0`)

### Chunker: streaming cuts what the whole file cuts, at file offsets, through short and interrupted reads (Gemini's review, B-45)

`7ef8e147`, 2026-12-02

chunk_reader, the path every repository ingest takes, had four faults:

- A short read could stop the buffer filling at exactly `max` bytes before
  EOF. FastCDC then cut a chunk at the edge of that window, where the whole
  file has no cut, so streamed files lost dedup parity with chunk_bytes.
- Every read zero-filled up to 8 MiB of buffer first, again for each short
  read.
- An interrupted read (EINTR) failed the whole ingest.
- Chunk offsets were the window's, not the file's. The one caller keeps its
  own running offset, so no manifest was wrong, but the API said otherwise.

The loop now keeps one 2 x max buffer, fills it to the brim (retrying
Interrupted) before every cut until EOF, slides the leftover bytes down
instead of re-zeroing, and gives every chunk its file offset. The caller's
comment about window-relative offsets is corrected.

Existing repositories stay readable (manifests hold their chunk refs); a
file streamed before this may dedup a little less against the same file
streamed after.

(the rest: `git show 7ef8e147`)

### File list: a filter applied while scrolled down draws its rows (Gemini's review, B-70)

`11d2bf60`, 2026-12-02

The File list draws only the rows around the scroll position it was last
told. Switching the Show filter (all, in flight, done, failed) while
scrolled far down shortened the list; the browser clamps the real scroll
position without necessarily sending a scroll event, so the list kept
drawing from the old position, past the end of the shorter list, and the
viewport stayed blank until scrolled back up.

- The drawn window comes from the scroll position clamped to the list as it
  is now (as the browser holds it), so it is never past the end.
- Another filter is another list: it starts at its top. Following the
  active file still re-centres after it.

Test (watched failing first: 0 rows drawn): 2000 rows, scrolled to 40,000
px, filtered to the 5 failed ones, draws all 5. UI suite 42 files, 185
tests; svelte-check 0/0; the new test prettier-clean. Reviewed by Claude
(simplify, code review, security review) before this push.

### Settings: long paths and provenance get their dot and their defaults; Import asks no browser prompt (Gemini's review, B-69)

`994abcdd`, 2026-12-02

Gemini's B-69 had three parts.

1. "OK/Apply after pairing a phone erases the pairing": already fixed.
   update_settings runs carry_backend_owned_from, which calls
   carry_install_records_from, and that has carried mobile.pairings and
   the desktop's peer id from the live settings since 2026-11-16. A modal
   saved from a copy taken before the pairing cannot drop it. No change.

2. TAB_GROUPS left out two groups the dialog edits: pathTranslation (the
   long-path setting, on Transfer) and provenance (its own tab). A change
   there got no unsaved dot, and Restore Defaults left it as it was. Both
   are mapped now. The test "every tab with settings of its own is mapped"
   pinned the incomplete list and now includes provenance.

3. Import profile asked for the name with window.prompt(). macOS's web view
   shows no prompt unless the host implements it, so Import did nothing
   there, and a native box shows the system's arrow, which the fleet cursor
   rule forbids. The name now comes from the tab's own name field, as Save
   does, or else from the imported file's name. The
   settings-profile-import-prompt string is no longer used and is left in
   the locales.

(the rest: `git show 994abcdd`)

### Options tab: every choice it shows reaches the job, in the engine's own words (Gemini's review, B-68)

`2b3dc13a`, 2026-12-02

The main window's Options tab said its choices apply to the next job
started there. Gemini found, and I confirmed:

- Threads offered "1".."16", but the engine reads "manual-N": a pick saved
  as Auto, and a saved "manual-4" showed blank.
- Buffers offered 64 MB, which saving clamped to 16.
- Only five of the fifteen controls reached the job: sparse files, MOTW,
  resource forks, ACLs, owner, POSIX ACLs, SELinux, buffer, threads and
  locked files were shown, changeable, and ignored.
- Save as default merged into the settings read when the tab opened,
  putting back whatever had been changed in Settings since.

Interface: Settings' own lists (threads auto or manual-1..16, buffers 64 KB to
16 MB); every choice goes into the job's options; threads go only once
changed here, so a drive's own count still applies until then; Save as
default reads the settings fresh and lays the tab's transfer section over
them.

(the rest: `git show 2b3dc13a`)

### Compact view: the prompts stay, a question brings the window back, When done fires (Gemini's review, B-67)

`8c1f98be`, 2026-12-02

The compact view replaced the whole main view, prompts included: the error
prompt or drawer, the collision batch, the drop and paste dialogs, the resume
prompt, settings, the toasts, and the footer, which held the When done
watcher. A collision or an error raised in compact mode had no prompt to
answer it, so the paused copy waited for good, and a run that finished there
never fired its When done action.

- App.svelte: compact and full are one inner block; every prompt, dialog,
  drawer and the toasts are mounted after it, in both views. The header,
  workspace, progress bar, footer, details drawer and context menu stay with
  the full view.
- WhenDoneWatcher (new, draws nothing) runs the When done watch in both
  views; the footer keeps only the picker. The pick is a store in
  when-done.ts (chooseAfterDone), persisted under the same key as before.
- CompactView: a question a copy waits on (an error or collisions not
  answered unattended, the paste chooser, a drop to place) brings the full
  window back, since 680 x 220 cannot show its prompt.

(the rest: `git show 8c1f98be`)

### Drop dialog: closing it during the preflight starts nothing and leaks nothing (Gemini's review, B-66)

`5e1d5304`, 2026-12-02

The Cancel button is disabled while the dialog is busy, but Escape, the
backdrop and the close button still cleared the drop, which unmounted the
dialog and its preflight modal while confirm() waited on the free-space
probe. The probe then either answered "go", and confirm() started the
transfer the user had just closed, or answered warn/block and waited for a
click that could no longer come, so confirm() never ended and its
enumeration-progress listener stayed registered. The listener was also
registered outside the try, so a failure there left the dialog busy.

- DropStagingDialog: on unmount, an open preflight resolves "don't go", and
  confirm() stops after each wait (after the listener is registered, and
  after the list is seeded, when it discards the seeded rows nothing will
  adopt). The listener is registered inside the try and removed in finally.
- PreflightModal: a probe that answers after the modal has gone reports
  nothing.

(the rest: `git show 5e1d5304`)

### Resume prompt: auto-resume starts each interrupted job once (Gemini's review, B-65)

`2d821526`, 2026-12-02

With "resume interrupted jobs automatically" on, the prompt's $effect started
resumeAll() whenever rows were left. Each resume removed its row, which ran
the effect again and started another resumeAll() over the rows still there,
alongside the first. The interrupted jobs were enqueued again and again,
concurrently: four jobs were started 13 times.

Auto-resume now runs once (autoStarted), and resumeAll() does not start a
second pass while one is running, including a press of Resume all during the
automatic pass.

Test: resumes each interrupted job exactly once (four rows; watched failing
first: 13 starts). UI suite 36 files, 170 tests passing; svelte-check 0 errors;
the new test prettier-clean (the project has no prettier for .svelte files).
Reviewed by Claude (simplify, code review, security review) before this push.

### CLI apply: a move moves, and the spec's options reach the engine (Gemini's review, B-60)

`0712455c`, 2026-12-02

`freally apply` ran every planned action through copy_file with
CopyOptions::default(). A `kind = "move"` spec copied and left every source in
place. The spec's verify, shape, preserve.timestamps, collisions and retry
blocks were silently dropped, and failures went only to the JSON stream, so a
terminal user saw nothing.

apply_actions now takes its options from the spec (apply_options):
- move_file for a move;
- the verify algorithm, the shape (parsed as `freally copy` parses it), the OS
  fast-copy hook, and preserve.timestamps;
- collisions.policy: overwrite (the default), skip (a differing destination is
  left), or fail (fail_if_exists);
- retry.attempts and retry.backoff ("30s", "500ms", "2m"; none means no wait).

What it cannot honour is refused with ConfigInvalid instead of being ignored:
an unknown policy, a collision profile, an unknown verify algorithm or shape,
an unreadable backoff. preserve.sparseness and preserve.security_metadata are
kept on as the engine's default; as plain booleans they cannot tell "absent"
from "no". Completions, retries and failures are said in human mode too.

(the rest: `git show 0712455c`)

### CLI: a single file plans into the folder, and several sources need a folder (Gemini's review, B-61)

`f63bf749`, 2026-12-02

- plan_jobspec joined each entry's path relative to its source onto the
  destination. For a single-file source that relative path is empty, so the
  plan aimed at the destination folder itself and called it a replace. A
  single file into a folder now lands inside it by its own name, as
  `freally copy` places it.
- dst_root_ok accepted any existing destination, so a regular file passed as
  the destination of several sources took each in turn, over the last, and a
  move lost all but one. Several sources now need a folder.

Tests (both watched failing first): a single file into a folder lands inside
it; several sources need a folder (and one source may still name a file).
freally-cli 48 of 49. The one failure, security_md_documents_phase_17g_as_shipped,
is the SECURITY.md wording test that failed before. clippy -D warnings clean;
rustfmt clean. Reviewed by Claude (simplify, code review, security review)
before this push.

### Salvage: manifest gaps held to the file, a full destination stops the run, a folder is refused (Gemini's review, B-64)

`26e32451`, 2026-12-02

Salvage copies a failing file block by block, zero-filling what will not read
and mapping those gaps in a manifest so a later run retries only them.

- A resume reads the gaps back from the manifest file on disk.
  `gap.offset + gap.len` was unchecked: a gap reaching past u64's end
  overflowed, and one past the file's end was zero-filled there, growing the
  destination. Each gap is now held to the file's size (salvage_gaps takes
  it).
- A destination write that failed (a full disk) was mapped as a source gap, and
  the run went on calling the whole rest of the file unreadable. The ladder now
  returns io::Result, and a destination error stops the salvage with that
  error.
- On Linux a folder opens like a file and was "salvaged" into a file of failed
  reads. The source must be a file.

(the rest: `git show 26e32451`)

### Perceptual: similarity is measured over the hash's own 40 bits (Gemini's review, B-63)

`b7a7c63f`, 2026-12-02

The image fingerprint is the default 8x8 DoubleGradient hash: 5 bytes, 40 bits,
folded into a u64. similarity() divided the Hamming distance by 64. Two hashes
differing in every bit scored 0.625, a random pair about 0.31 instead of 0.5,
and the 0.10 "looks identical" threshold let 15% of the bits differ, so far more
pairs than meant were flagged as duplicates.

HASH_BITS (40) is now the divisor, capped at 1.0, and a test holds it to what
the shared hasher() really produces. The test that pinned 1/64 for one flipped
bit now pins 1/40.

Tests: similarity is measured over the hash's own bits (watched failing first:
0.625); hash bits match the hasher. freally-perceptual 16 of 16; clippy -D
warnings clean; rustfmt clean. Reviewed by Claude (simplify, code review,
security review) before this push.

### Bandwidth shape: off lets nothing through, the same cap grants no fresh burst, and the unit helpers saturate (Gemini's review, B-59)

`23fa7256`, 2026-12-02

- A cap of 0 ("off", as a bandwidth schedule sets it) was built as 1 byte a
  second with a burst of 1, so bytes still went through during an off window.
  permit() now parks on a Notify while the cap is off and resumes the moment
  set_rate changes it. It listens before it looks, so no change is missed.
- set_rate rebuilt the limiter even when the rate had not changed. The
  scheduler re-applies the cap once a minute, so each time a fresh full burst
  went out. The same cap again is now a no-op.
- ByteRate::kibibytes_per_second and mebibytes_per_second overflowed on large
  inputs; they saturate.

Left as it is: governor's quota tops out at u32::MAX bytes a second, about 4 GiB/s,
which is unlimited in practice.

Tests (all watched failing first): an off cap lets nothing through until it
changes (nothing in 1.5 s, then lifted, the read goes on); re-applying the same
cap grants no fresh burst; the unit helpers saturate. freally-shape 35 of 35;
clippy -D warnings clean; rustfmt clean; the app builds. Reviewed by Claude
(simplify, code review, security review) before this push.

### Journal: a late checkpoint never turns a finished file back to in-flight (Gemini's review, B-58)

`38ec2685`, 2026-12-02

The journal sink drains its pending checkpoints while holding its lock, but
commits them to redb after releasing it. A finish_file on another thread could
commit "finished" in between, and the late checkpoint then overwrote it with
"in flight". After a crash, that finished file would be resumed or recopied.

Journal::checkpoint now leaves a finished file as it is. It deliberately does not
refuse a smaller bytes_done: a file retried from zero legitimately goes back, and
keeping the higher figure would pair it with the wrong hash.

Test: a late checkpoint never unfinishes a file (watched failing first: the
resume plan was "resume at 512"). freally-journal 23 of 23; clippy -D warnings
clean; rustfmt clean. Reviewed by Claude (simplify, code review, security
review) before this push.

### restic export: the MAC key's r is stored clamped, as restic's own keys are (Gemini's review, B-46)

`a12e615f`, 2026-12-02

random_master_key stored `mac.r` as 16 raw random bytes. Gemini reports restic
rejects such keys. I believe that overstates it: as far as I know restic's
MACKey.Valid() checks only that K and R are non-zero, and both restic and the
RustCrypto poly1305 used here clamp r before computing, so the MACs match. But
restic's own key generation stores R already masked. An exported key now looks
the same: the Poly1305 clamp applied (r[3,7,11,15] &= 0x0f, r[4,8,12] &= 0xfc)
and never all-zero. That removes the doubt either way, at no cost.

Not verified against a restic binary, which this PC does not have.

Test: an exported mac.r is clamped like restic's own (64 keys; watched failing
first). freally-chunk all tests passing, including the round-trips through the
importer; clippy -D warnings clean; rustfmt clean. Reviewed by Claude (simplify,
code review, security review) before this push.

### Watch: dropping a watcher whose output is full returns instead of hanging (Gemini's review, B-52)

`50daeb4a`, 2026-12-02

Watcher::drop set the stop flag and joined the pump thread while its own
receiver was still open. With the 1,024-event output channel full (a burst of
changes nobody read yet), the pump was blocked in blocking_send waiting for
room. Only the receiver could make room, and it was inside the drop that was
waiting for the pump, so the drop never returned and froze whoever dropped it.

The receiver is now closed before the join: the blocked send fails, and the pump
ends.

Test: dropping a watcher with a full channel returns (1,500 files written, none
read, the drop bounded at 10 s; watched failing first: it hung). freally-watch
all tests passing; clippy -D warnings clean; rustfmt clean. Reviewed by Claude
(simplify, code review, security review) before this push.

### Watch: a file removed and written again in one window is reported changed, not gone (Gemini's review, B-51)

`5286398d`, 2026-12-02

The debouncer collapses a path's events by priority, and Removed outranked
everything. A file deleted and then created and written within one debounce
window, as `git checkout` and most builds do, was flushed as Removed. Consumers
(sync, the activity list) treated a live file as deleted.

A create, write or rename arriving for a path whose pending event is Removed now
replaces it: a rename keeps the rename, anything else becomes Modified. Events
arrive in order, so a write after a remove means the file is there again. The
rest of the priority rule is unchanged.

Tests: a file removed and written again is reported changed (watched failing
first: Removed). lower_priority_doesnt_replace_higher used Removed then
Modified, which pinned exactly this bug. It now checks the same rule on a pair
the fix does not touch (a rename, then a write).
freally-watch all tests passing; clippy -D warnings clean; rustfmt clean.
Reviewed by Claude (simplify, code review, security review) before this push.

### Sync delete: an edit made after the scan is kept, links are refused on both sides, and the right side wins (Gemini's review, B-49)

`e337e555`, 2026-12-02

apply_delete propagates a delete the scan planned: the source side lost the
file, so the destination's copy goes.

- The destination was removed without checking it still held the last-synced
  content. An edit made there after the scan was destroyed. It is now compared
  with the baseline first. Changed, the delete becomes a delete-edit conflict
  that the edit wins, and the file is left as it is.
- The source was stat'ed (and hashed, if it had reappeared) without
  refuse_links. A linked folder on the way had it read from outside the pair.
  It now goes through refuse_links like the destination.
- When the source reappears with new content, the conflict named the other
  side the winner. In this engine a conflict's winner is the direction the
  winning content flows. The source holds the new content, so the winner is the
  delete's own direction. The existing test pinned the inverted pair and now
  pins the corrected one.

(the rest: `git show e337e555`)

### Sync: a delete on one side and an edit on the other never writes onto a one-way mode's source (Gemini's review, B-48)

`ab4c5124`, 2026-12-02

decide_action turned a delete-edit (one side deleted a file the other edited
since the last sync) into a two-sided KeepConflict whatever the mode. Under the
one-way modes that copied the replica's edit back onto the authoritative side:
a mirror's source, or a contribution's sender, was written to by its replica.

Both arms now follow the mode. Two-way keeps the conflict as before. Otherwise
the source's side stands:
- left deleted, right edited: mirror left-to-right deletes on the right,
  contribute leaves the receiver alone (it never removes), mirror right-to-left
  copies the right's edit to the left;
- left edited, right deleted: mirror and contribute left-to-right copy the edit
  across, mirror right-to-left deletes on the left.

That matches what the non-conflict arms already do for each mode. The
three-way planner only ever runs two-way syncs.

Test: a delete-edit in a one-way mode never writes to the source (all six
cases; watched failing first: KeepConflict). freally-sync 102 of 102; clippy -D
warnings clean; rustfmt clean. Reviewed by Claude (simplify, code review,
security review) before this push.

### Sync: a resume or cancel during a pause is never lost (Gemini's review, B-50)

`87ea9f7f`, 2026-12-02

SyncControl::wait_while_paused read the state and only then created the
`unpause.notified()` future. A resume() or cancel() that landed in between
called notify_waiters() with nobody listening yet, and the pass stayed parked
for good.

The future is now created before the state is read. A Tokio `Notified`
receives notify_waiters() from the moment it exists, even before it is
polled, so the wakeup can no longer fall in a gap.

No unit test: the window is a race between two instructions, which no test can
hit on demand. freally-sync all tests passing; clippy -D warnings clean; rustfmt
clean. Reviewed by Claude (simplify, code review, security review) before this
push.

### Audit verify: an injected line fails the chain instead of being skipped (Gemini's review, B-42, part)

`9f23b06d`, 2026-12-02

verify_chain skipped every CSV line starting with `event,` (meant for the header
row) and every blank line. A line injected into a CSV audit log that begins
`event,`, or a blank one, passed unchecked, and the log still verified.

The header is now skipped only as the file's first line, and only when it is
exactly csv_header(). A blank line, which the sink never writes, is reported as
a failed line; the chain does not move for it. A forged record is caught where
it was put; like any malformed record it also throws the chain off for the
records after it, as the verifier already documents.

Not changed, and recorded: chain_hash_redacted redacts the last occurrence of
the previous hash, which for Syslog, CEF and LEEF is not always the chain slot.
Writer and verifier redact the same way, so it causes no false mismatch, and
exploiting it means predicting the previous chain hash. An empty log still
verifies, since a fresh log is empty; detecting truncation needs an anchor
kept outside the file.

(the rest: `git show 9f23b06d`)

### Audit WORM (Linux): the inode-flag ioctls use the kernel's numbers, so append-only is really set (Gemini's review, B-41)

`a03eeaaa`, 2026-12-02

FS_IOC_GETFLAGS and FS_IOC_SETFLAGS are `_IOR('f', 1, long)` and
`_IOW('f', 2, long)` in linux/fs.h. Their numbers encode the argument size,
sizeof(long), which is 8 on 64-bit Linux (0x80086601 and 0x40086602). The nix
macros were given i32, so they encoded 4 (0x80046601, the 32-bit compat number),
which the kernel refuses to a 64-bit process with ENOTTY. Every attempt to make
an audit log append-only failed, and the WORM protection was never applied.

Both ioctls and FS_APPEND_FL now use libc::c_long. The kernel reads and writes an
int inside the zeroed long. The read moves into flags_of so it can be tested
without leaving behind an append-only file that nothing could delete.

Test (Linux): reads a file's inode flags on the crate's own ext4 file system
(watched failing first in WSL: "FS_IOC_GETFLAGS: ENOTTY"). freally-audit lib 30
of 30 on Linux; clippy -D warnings clean on Linux and Windows; rustfmt clean.
Reviewed by Claude (simplify, code review, security review) before this push.

### Cloud backends: an OAuth secret gives only its access token to the Authorization header (Gemini's review, B-40)

`22a5e610`, 2026-12-02

The OAuth sign-in's keychain form is `<access>\n<refresh>\n<expires_at>`
(OAuthTokenResponse::as_keychain_blob). make_operator handed the whole secret
to OneDrive's, Google Drive's and Dropbox's `.access_token()`: a malformed
Authorization header with the refresh token in it.

Latent today: the app stores the token the user pastes, and the device-code
flow that writes the three-line form is not wired into it yet. It would bite
the day it is.

access_token_of now reads either form: a bare token as is, or the first line of
the sign-in's. It refuses an empty token, and a stored expiry that has passed
or cannot be read, with "sign in to this backend again". A refresh needs the
network and an async path that make_operator does not have; it is left to the
sign-in flow.

Test: an OAuth secret yields only its access token (bare, three-line, expired,
empty, unreadable expiry; watched failing first). freally-cloud lib passing;
clippy -D warnings clean; rustfmt clean. Reviewed by Claude (simplify, code
review, security review) before this push.

### Provenance: a retried finalize still has every recorded file (Gemini's review, B-43)

`9adb3772`, 2026-12-02

signed_manifest took the recorded files out of the sink with mem::take. A
finalize that failed after that (a timestamp authority that did not answer, a
manifest that could not be written) and was retried wrote a manifest of no
files at all. The doc's own promise, that a second call gives the same Merkle
root, did not hold either. The records are now cloned, not drained.

Test: a retried finalize still has every file (the first write fails on a folder
in the manifest's place; watched failing first: 0 files). freally-provenance all
tests passing; clippy -D warnings clean; rustfmt clean. Reviewed by Claude
(simplify, code review, security review) before this push.

### Recovery UI: the token link signs the browser in, so every page after it works (Gemini's review, B-37)

`c54c14d7`, 2026-12-02

The recovery page is opened at the documented http://127.0.0.1:<port>/?t=<token>.
That loaded the landing page, but the token rode along on no page link and no
form, and no cookie was set, so every next click was a 401. The token also
stayed in the address bar, the browser history and any Referer.

A GET signed in with `?t=` is now answered with a 303 to the same page minus
`t=`, other query parameters kept. It sets `freally_recovery=<token>; HttpOnly;
SameSite=Strict; Path=/` and `Cache-Control: no-store`. The middleware accepts
that cookie, compared in constant time like the other two forms. The
Authorization header still works as before. No Secure flag: the server is
plain HTTP on loopback.

(the rest: `git show c54c14d7`)

### Recovery server: a failed settings save stops the server, and an IPv6 bind works (Gemini's review, B-35)

`ef41deca`, 2026-12-02

- With an auto-picked port, the recovery server was started and then the chosen
  port saved to settings. If that save failed, the `?` returned and dropped the
  server's handle unstored. Dropping a Tokio JoinHandle does not stop the task,
  so the server kept serving with nothing able to stop it. It is now aborted
  before the error returns.
- The bind address was built as "{ip}:{port}", which for an IPv6 address
  (`::1:0`) is no socket address, so an IPv6 bind always failed.
  recovery_addr parses the IP (brackets allowed) and builds the SocketAddr from
  it.

Test: an IPv6 bind address makes a socket address (`::1`, `[::1]`, IPv4, and
nonsense refused; watched failing first). The aborted server needs a live app
with a failing settings path, so that part is reviewed by reading. freally-ui
lib 404 of 404; clippy -D warnings clean; rustfmt clean. Reviewed by Claude
(simplify, code review, security review) before this push.

### S3 server: every upload stages under its own name (Gemini's review, B-36)

`ba9225bc`, 2026-12-02

PutObject staged its body at `path.with_extension("freally-part-<pid>")` before
renaming it into place. That replaced the key's extension and used only the
process id. Two concurrent PUTs to one key, or to `foo.txt` and `foo.png`,
truncated, interleaved and deleted each other's staging file. Assembling a
multipart upload used one fixed `assembled` file per upload, so a
CompleteMultipartUpload sent twice wrote both into it.

Staging names now keep the key's whole file name and add the process id and a
counter (`foo.txt.freally-part-<pid>-<n>`, `assembled-<pid>-<n>`). They are
created with create_new, so an upload never opens a file that is already
someone else's.

Test: every upload stages under its own name (keys sharing a stem, two uploads
to one key, the full name kept; watched failing first). freally-server all
tests passing; clippy -D warnings clean; rustfmt clean. Reviewed by Claude
(simplify, code review, security review) before this push.

### Chunk store: a read past the end of a file is clamped, not overflowed (Gemini's review, B-44)

`f7e4d011`, 2026-12-02

materialise_range (the mount read callback and the exporters' reader) computed
`offset + len` unchecked. A read asking for more than u64 holds past `offset`
overflowed: a debug build panicked, and a release build wrapped below `offset`,
so `(end - offset) as usize` became a near-usize::MAX capacity and the
allocation aborted the process. Each chunk's `offset + len`, read back from
storage, was unchecked too.

Both are saturating now, and the read is clamped to the file as the doc
already said.

Test: a read asking for everything is clamped to the file (offset 99,000 of
100,000 with len usize::MAX returns the last 1,000 bytes; watched failing first:
"attempt to add with overflow"). freally-chunk lib 62 of 62; clippy -D warnings
clean; rustfmt clean. Reviewed by Claude (simplify, code review, security
review) before this push.

### Crypt hook: with compression before encryption refused, files are named .age, not .zst.age (Gemini's review, B-39)

`b66a510d`, 2026-12-02

When EncryptionPolicy::allow_compression_before_encrypt is false (the CRIME
side-channel guard), the transform writes no zstd stream. will_transform, the
plan the runner uses to name the destination, did not check the flag. It
promised compression, the file was named `.zst.age`, and a restore tried to
decompress plain ciphertext.

compression_for now makes the one decision both ask: the plan and the
transform cannot disagree.

Test: the plan promises no zstd when compression before encryption is refused
(suffix `.age`; watched failing first: Some(3)). freally-crypt 31 of 31; clippy
-D warnings clean; rustfmt clean. Reviewed by Claude (simplify, code review,
security review) before this push.

### Encrypt transform: an I/O error is reported, not turned into a panic, and leaves no partial file (Gemini's review, B-38)

`858469d3`, 2026-12-02

EncryptionSink panics when dropped unfinished, on purpose and pinned by two
tests. The panic stops a `?`-using caller from treating a stream with no MAC as
finished. The file transform passes errors up with `?`, so a read or write
error mid-copy dropped the unfinished sink and panicked the spawn_blocking
worker. The real I/O error came back as "task panicked", and the truncated
ciphertext stayed on disk.

- EncryptionSink::disarm() lets a caller that handles a failed stream itself
  drop it unfinished. The guard stays on by default; both pinning tests still
  pass.
- The transform disarms its sink, finishes it explicitly on every success
  path as before, and, once it has created the destination, removes the
  partial file when anything fails. A failure to open the source leaves an
  existing destination untouched.

(the rest: `git show 858469d3`)

### Drop Stack jobs take their options from Settings, as a main-window drop does (Gemini's review, B-34)

`e5d995e6`, 2026-12-02

dispatch_all built its jobs' options by hand: the buffer size only, no
verifier, the default error policy, no concurrency and no filters. A copy sent
from the Drop Stack skipped the verification Settings ask for. It kept no
timestamps or permissions, never used the OS fast-copy hook, and ignored
Settings' error policy, the drive's concurrency and the copy filters.

settings_job_options now builds them through the same helpers the main enqueue
uses (apply_options, resolve_verifier, the Settings error policy,
resolve_concurrency_for for the destination's drive, resolve_filters for a
copy), with no per-job override. The Drop Stack keeps its deliberate Prompt for
collisions.

Test: a Drop Stack job takes the Settings (verifier, kept timestamps, fast-copy
hook, error policy, concurrency; watched failing first). freally-ui lib 403 of
403; clippy -D warnings clean; rustfmt clean. Reviewed by Claude (simplify, code
review, security review) before this push.

### Settings: Reset and Load Profile apply like Save does, checks, side effects and audit included (Gemini's review, B-32)

`c4cac3e9`, 2026-12-02

update_settings did everything a settings change needs: it checked the PeerJS
broker address, saved, published, applied each change at once (paste hotkey,
clipboard watcher, Explorer context menu, copy interceptor, paste engine,
bandwidth shape, audit sink, tray language) and wrote a SettingsChanged audit
record. reset_settings and load_profile only saved and published. After a Reset
or a profile load none of that happened until the next restart, nothing was
audited, and a profile's broker address went unchecked.

update_settings's body is now apply_settings, and all three commands go through
it. Each only prepares its settings first with its own carry rule: the wide
carry for the Settings modal's partial DTO, the narrow install-records carry
for Reset, and for Load Profile the narrow carry, this machine's secrets, and
now the broker check (prepare_profile). The two commands gain an AppHandle
parameter, which Tauri injects; the frontend's calls are unchanged.

(the rest: `git show c4cac3e9`)

### Repository restore: a Windows snapshot's prefix is stripped, not its whole tree recreated (Gemini's review, B-33)

`3cc006a3`, 2026-12-02

restore_strip_prefix builds the common prefix with `/` separators
("C:/Users/mike/Docs"). rel_dst stripped it from the snapshot path before
turning `\` into `/`, so the keys of a Windows copy, sync or version snapshot
(C:\Users\mike\Docs\a.txt) never matched it. Every restore recreated the whole
original hierarchy (Users\mike\Docs\...) under the chosen folder instead of the
folder's own contents.

rel_dst now normalises both the path and the prefix to `/` before stripping;
the strip still happens only on a component boundary.

Test: a Windows path loses its restore prefix (a file, a file in a subfolder,
and a sibling folder sharing the prefix's spelling that must not be stripped;
watched failing first: Users\mike\Docs\a.txt). freally-chunk 61 of 61 lib, all
integration tests passing; clippy -D warnings clean; rustfmt clean. Reviewed by
Claude (simplify, code review, security review) before this push.

### Global paste hotkey: compared as a shortcut, so the default one fires (Gemini's review, B-31)

`11eb0b7d`, 2026-12-02

The global-shortcut handler turned the pressed shortcut into text,
`shift+control+KeyV` (the plugin's own canonical form), and compared it, case
aside, with the setting, `CmdOrCtrl+Shift+V`. The two never match on any OS,
so the default paste hotkey (and any user-set one written the usual way) never
fired.

combo_is now parses the setting as a Shortcut and compares the two by id: the
same modifiers and the same key. CmdOrCtrl resolves to Ctrl, or Cmd on macOS,
as the plugin resolves it when registering.

Test: the default paste hotkey matches its setting (any case; another key and
nonsense do not; watched failing first). freally-ui lib 401 of 401; clippy -D
warnings clean; rustfmt clean. Reviewed by Claude (simplify, code review,
security review) before this push.

### Mounts use the backend the build has, the one the UI names (Gemini's review, B-30, part)

`fab47b0b`, 2026-12-02

mount_snapshot, mount_repo_snapshot, mount-on-launch and the CLI's mount all
hard-wired NoopBackend, while the UI badge and the CLI message reported
default_backend_name(). In today's builds both are the no-op, since neither the
app nor the CLI turns on freally-mount's `fuse` or `winfsp` feature. A build
that did would have said FUSE or WinFsp and still mounted nothing. Every entry
point now takes freally_mount::default_backend(), so backend and label always
agree. The job mounts (mount_snapshot, mount-on-launch) are handed the chunk
store too, as the repository mount already was.

Left in the handoff: scoping the CLI's `mount --snapshot` to that one snapshot.
ArchiveRefs carries no snapshot id, so it needs a design, not a wiring fix.

No unit test: in a default build the old and new code pick the same no-op
backend, and a feature build cannot be made here (no WinFsp SDK). clippy -D
warnings clean for freally-ui and freally-cli; freally-ui's mount tests 4 of 4;
freally-cli 46 of 47. The one failure, security_md_documents_phase_17g_as_shipped,
is the SECURITY.md wording test that failed before this change. Reviewed by
Claude (simplify, code review, security review) before this push.

### Keep-awake (Windows): a power request owned by its handle, not by whichever thread took it (Gemini's review, B-29)

`636efc9a`, 2026-12-02

The wake lock used SetThreadExecutionState, which sets the calling thread's
execution state. The keep-awake guard is taken and dropped by async jobs, so
it was routinely taken on one Tokio worker and dropped on another. The drop
reset the dropping thread, and the taking thread kept asking for "system and
display required" for the life of the process: the PC never slept again until
File Manager quit. Two locks on one thread also cleared each other.

The lock is now a power request (PowerCreateRequest, PowerSetRequest for
system- and display-required, PowerClearRequest and CloseHandle on drop). It
belongs to its handle, so any thread may drop it, and each lock is its own. The
reason Windows shows for it is "Freally File Manager is working on your files".
macOS and Linux are unchanged.

Test: a lock dropped on another thread leaves no thread holding the PC awake
(watched failing first: the taking thread was left at 0x80000003). freally-
platform lib 137 of 137; clippy -D warnings clean; rustfmt clean; the app
builds. Reviewed by Claude (simplify, code review, security review) before this
push.

### Phone bridge: fold an orphaned doc comment into find_job's (fixes clippy after 497b5b1)

`9be7e159`, 2026-12-02

497b5b1 (B-28) was pushed with clippy failing: moving the shared every_queue
import left lookup_job_id's old doc comment orphaned above find_job's, and
clippy -D warnings refused the empty line after it. The chained command
committed despite the failed clippy, and the commit message said clippy was
clean. That was wrong. The two comments are now one, on find_job.

freally-ui lib 400 of 400; clippy -D warnings clean (checked before this
commit); rustfmt clean.

### Power rules pause and release routed jobs too (Gemini's review, B-28)

`497b5b15`, 2026-12-02

The power subscriber (battery, metered network, presentation, full screen, heat)
paused and resumed only the legacy default queue's jobs. Every copy and move the
router places lives in one of the registry's queues, so with those rules on, the
jobs that matter ran on.

reconcile_pauses now works across every queue: the legacy one and each routed
one. It pauses the jobs the rules want paused, and resumes, wherever they are,
only the ones this policy paused that the rules no longer want; a job the user
paused is never in that set. Turning the policy off resumes them the same way.
every_queue moves to state.rs (AppState::every_queue) and is shared with the
phone bridge (B-27).

Test: a power pause reaches a routed job and lets it go (watched failing first:
not paused). freally-ui lib 400 of 400; clippy -D warnings clean; rustfmt clean.
Reviewed by Claude (simplify, code review, security review) before this push.

### Phone remote: it sees and steers routed jobs, and its collision answers reach the desktop (Gemini's review, B-27)

`d37800f4`, 2026-12-02

The paired phone's remote-control bridge (AppStateRemoteControl) read and
steered only the legacy default queue. Every copy and move the router places
lives in one of the registry's queues (state.queues), so the phone listed no
jobs, its totals stayed at zero, and pause, resume and cancel found nothing.
Its collision answer was dropped with an Ok, and the desktop prompt waited on.

- The proxy now carries the queue registry, and list_jobs, globals and pause,
  resume and cancel work across every queue: the legacy one and each routed one.
  Job ids share one counter across all of them, so an id names one job.
- resolve_collision goes through the desktop's own command, with its audit and
  its events. Overwrite and Skip, plain or for all, map to the desktop prompt's
  answers. Rename (the phone sends no name) and Keep both (a policy, not a
  prompt answer) are refused with err-mobile-unsupported-resolution, not
  swallowed.

(the rest: `git show d37800f4`)

### Runner: a job that cannot start fails before it writes history, and every exit drops its rules (Gemini's review, B-26)

`12e7cd2a`, 2026-12-02

- A copy or a move with no destination failed only inside the engine match,
  after run_job had written its "running" history row, begun its journal entry
  and audited its start. All three were left "running" for good: a phantom
  resume offered at every launch. preflight() now refuses it right after the
  job gets its turn, before any of them are written, as the crypt-hook check
  already does for the same reason.
- The job's collision and error state (its rules, its cached "apply to all"
  answers) was dropped only by the finish tail. The early returns kept it: a
  job cancelled while it waited for its turn, a crypt hook that would not
  build, and now the preflight. forget_job() drops it on all of them.

The two in-match "no destination" returns stay as a defensive net; preflight
makes them unreachable.

Test: a copy or move without a destination fails before it starts (a delete or
a verify needs none; watched failing first). run_job itself needs a live Tauri
app, so its wiring is reviewed by reading. freally-ui lib 397 of 397; clippy -D
warnings clean; rustfmt clean. Reviewed by Claude (simplify, code review,
security review) before this push.

### Second-instance fast path: a normal launch claims the instance mutex (Gemini's review, B-23)

`c1ba6875`, 2026-12-02

The named-pipe broker lets a shell-extension launch (--enqueue, --hash, --paste,
handoff) hand its arguments to the running app in milliseconds instead of a full
Tauri boot. It decides "is there a running app?" by whether the instance mutex
already exists. Only those shell launches ever created it: an app started
normally never did. Every shell launch after a normal start took itself for the
first instance, skipped the broker, paid the 5 to 7 s boot, and only then was
caught by tauri-plugin-single-instance.

Every launch that reaches the GUI boot now claims the mutex; only the shell
launches forward through the broker when another instance holds it. (Launches
that exit earlier, the elevated helpers and the resident copy handler, still
never touch it.)

No unit test: it is the order of steps in run(), and a test asking for the
session-wide mutex would collide with a File Manager the owner has open.
freally-ui lib 396 of 396; clippy -D warnings clean; rustfmt clean. Reviewed by
Claude (simplify, code review, security review) before this push.

### Drops on the Drop Stack stay on the Drop Stack (Gemini's review, B-24)

`c6801418`, 2026-12-02

The app's window-event handler turned every window's file drop into an
app-wide `drop-received` event. The Drop Stack window takes its own drops
(onDragDropEvent, then dropstack_add). The main window, listening for
`drop-received`, also opened its staging dialog for the same files, or started
a copy straight away when a tray destination was armed.

The handler now forwards only the main window's drops
(drop_is_the_main_windows); the Drop Stack, the paste chooser and the intro keep
theirs.

Test: only the main window's drops reach the main window (watched failing
first). freally-ui lib 396 of 396; clippy -D warnings clean; rustfmt clean.
Reviewed by Claude (simplify, code review, security review) before this push.

### Job gate: a dropped wait leaves the line instead of blocking every job after it (Gemini's review, B-25)

`35b4304e`, 2026-12-02

JobGate::wait put a job's id in the line and took it out only on its own two
paths (it started, or it saw its cancel flag). A wait whose future was dropped
(its task aborted, a select! that went the other way) or that unwound from a
panic left the id at the head of the line. may_start lets only the head start,
so every later job waited for good.

The place in line is now an InLine guard. Dropped without being taken, it removes
the id and wakes the next in line. The cancel path leaves through the same
guard; starting takes it.

Test: a dropped wait leaves the line (a waiting task aborted; the next job then
starts within 2 s, and the line is empty; watched failing first: stuck). The
gate's tests 5 of 5; clippy -D warnings clean; rustfmt clean. Reviewed by Claude
(simplify, code review, security review) before this push.

### Clipboard (macOS, Linux): file names decode to their own bytes, and a stray % no longer panics (Gemini's review, B-22)

`be228bcd`, 2026-12-02

The file:// percent-decoder that reads files copied from Finder, Nautilus or
Dolphin pushed each decoded byte as a char. Every non-ASCII name came back as
mojibake (café as cafÃ©), so a paste pointed at a file that does not exist. It
also sliced the string by byte index after a `%`, which panicked when the next
character was multi-byte (/tmp/%é).

percent_decode_bytes now decodes byte by byte: %XX is one byte, anything else
is kept as it is, including a stray, short or non-hex escape. The Unix callers
turn the bytes into a path with OsString::from_vec, so a name that is not
UTF-8 survives too. The decoder has no platform gate, so it is tested on
Windows as well.

Tests (watched failing first): UTF-8 escapes decode to their bytes; a stray
percent is kept as it is. freally-ui lib 394 of 394 and clippy clean on Windows.
On Linux (WSL with the CI's GTK/WebKitGTK packages): the clipboard tests, 9 of 9,
the URI-list parser's included, and clippy -D warnings clean. Reviewed by Claude
(simplify, code review, security review) before this push.

### Reflink and dedup: the clone or link is made beside the destination, never after unlinking it (Gemini's review, B-21)

`9b3d9061`, 2026-12-02

reflink_inner, dedup's try_reflink and dedup's hard-link leg all unlinked the
destination first and then made the clone or the link in its place:

- pointed at itself (the same path, a case alias on Windows, another hard link
  to the same file), the unlink deleted the source for good, and nothing was
  left to clone or link from;
- when the clone or link then failed (a file system that cannot, a permission),
  the old destination was already gone.

replace_with now makes the file at a sibling temporary name and renames it over
the destination. A failure leaves the destination as it was. A file made onto
itself is the same file again. The temporary name is always cleared, including
after POSIX's do-nothing rename of one hard link over another link to the same
file.

Tests (the two that pin the bug watched failing first): a link onto itself keeps
the file; a failed link keeps the old destination; a made file replaces the
destination. None leaves a temporary name behind. freally-platform 179 of 179
(lib and integration); clippy -D warnings clean; rustfmt clean. Reviewed by
Claude (simplify, code review, security review) before this push.

### Sanitize: an NVMe drive's SANICAP is read from its own bytes, and the device descriptor unaligned (Gemini's review, B-20)

`5b4d1ef9`, 2026-12-02

win_query_nvme_sanicap asks Windows for the drive's NVMe Identify Controller
data. Two offsets were wrong, and together they read the thermal-management
fields as the drive's sanitize capabilities:

- The identify data was taken to start at byte 40 of the answer. It starts after
  the STORAGE_PROTOCOL_DATA_DESCRIPTOR's 8-byte header plus its
  ProtocolDataOffset (40), at byte 48. The output buffer is sized for 48 too.
- SANICAP was read at identify byte 331. It is bytes 328..332.

sanicap_from_response now finds the data where the returned descriptor says it
is, requires its length to cover SANICAP, and reads only the bytes the call
returned.

The StorageDeviceProperty descriptor was cast in place from a byte array, which
is not aligned for it (undefined behaviour), and its vendor, model and serial
strings were read to the end of the 1 KiB buffer rather than the bytes returned.
It is now copied out with read_unaligned, and the strings come from the
returned bytes only.

(the rest: `git show 5b4d1ef9`)

### Parallel copy: a worker's I/O error ends the copy instead of hanging it (Gemini's review, B-19)

`2be44357`, 2026-12-02

parallel_chunk_copy's progress task looped until the byte count reached the
total or a cancel was flagged. A worker that failed with an I/O error (a short
source, a disk error, a panic) left the count short and the cancel flag clear.
After the workers were joined, progress_task.await waited forever, and the job
with it.

A separate workers_done flag is now set once every worker has finished, however
it finished, and the progress loop ends on it too, paused or not. It is kept
apart from `cancelled`, so an I/O error is still reported as an error, not as a
cancel. On success the loop's last tick still emits its progress before it ends.

Test: a worker error ends the copy instead of hanging (a 1 MiB file copied as
if it were 4 MiB; watched failing first: it hung past the test's 10 s bound).
freally-platform lib 131 of 131; clippy -D warnings clean; rustfmt clean.
Reviewed by Claude (simplify, code review, security review) before this push.

### Shell extension: method slots are swapped with atomic stores, not writes through &mut (Gemini's review, B-18)

`945ea506`, 2026-12-02

The copy interceptor (IFileOperation) and the drop hook (IShellFolder,
IDropTarget) replace method pointers in tables that other Explorer threads are
calling through at the same moment. They did it with plain assignments through
a &mut to the table. Each happened to be one aligned pointer store, but in Rust's
model that is a data race, and the &mut claimed exclusive access to memory
other threads were reading.

store_slot now makes each swap one release-ordered AtomicUsize store through a
raw slot pointer, with a compile-time check that the slot is pointer-sized. The
tables are read through shared references only. On the half-patched case
Gemini raised: if the drop target's table fails after the folder's, the
folder's hooks only note targets and every drop falls back to Explorer's own.
That is safe, so the order is kept and the doc says why.

No unit test: the race is between Explorer's threads in a live shell. freally-
shellext 57 of 57; clippy -D warnings clean; rustfmt clean. Reviewed by Claude
(simplify, code review, security review) before this push.

### Shell extension: a drop target at a reused address no longer inherits the old folder (Gemini's review, B-17)

`73c0cb78`, 2026-12-02

The drop hook keeps a map from drop-target address to the folder it drops into.
An entry is removed when the object's IDropTarget Release takes it to zero. An
object released through another interface leaves its entry behind. A new drop
target that then reuses the address, and drops into no folder on disk (the
Recycle Bin, a library), returned early from remember() without touching the
map. Its drops were redirected to the old folder.

record() now drops whatever was noted at the address before noting the new
target, or noting nothing. The release hook's remove-after-release order is
kept and documented. Holding the map's lock across Release could deadlock, since
a Release runs destructors that re-enter the hook. The worst that order allows
is a fresh entry being removed, and that drop falls back to Explorer's own.

Left in the handoff: the copy interceptor's PENDING queue has the same "released
through another interface" gap, but no creation hook to evict at. Fixing it
needs a design, not a timeout guess.

(the rest: `git show 73c0cb78`)

### Shell extension: a drag's medium is checked before Explorer reads it (Gemini's review, B-16)

`6cbcdb31`, 2026-12-02

Two readers inside explorer.exe took a drag source's STGMEDIUM on trust:

- dropped_paths (the CF_HDROP file list) and preferred_effect (the "Preferred
  DropEffect" DWORD) read the medium's union as an HGLOBAL because an HGLOBAL
  had been asked for. A source may answer with another kind of medium, or a
  null one. medium_hglobal now returns the HGLOBAL only when tymed is
  TYMED_HGLOBAL and the handle is not null.
- preferred_effect read 4 bytes whatever the block's size, and unlocked the
  block even when the lock had failed. read_dword checks GlobalSize >= 4 first,
  and unlocks only a block it locked.

Tests (each watched failing first): only an HGLOBAL medium is read as one (a
stream medium and a null HGLOBAL are refused); a DWORD is read only from a block
that holds one (a 2-byte block gives nothing, a 4-byte block its value; the test
allocates and frees its own blocks). freally-shellext 56 of 56; clippy -D
warnings clean; rustfmt clean. Reviewed by Claude (simplify, code review,
security review) before this push.

### Shell extension: a registry string read can't write past its buffer in Explorer (Gemini's review, B-15)

`eaf97e01`, 2026-12-02

read_sz sized its buffer as byte_len / 2 UTF-16 units but told RegGetValueW the
full byte_len. For a REG_SZ of odd byte length (e.g. 5 bytes, a 4-byte buffer),
Windows could write a byte past the buffer, inside explorer.exe, where the shell
extension runs. sz_buffer now rounds the buffer up and hands the read the
buffer's own size.

Test: a string buffer is never smaller than the read (odd and even lengths;
watched failing first). freally-shellext 54 of 54; clippy -D warnings clean;
rustfmt clean. Reviewed by Claude (simplify, code review, security review) before
this push.

### Archive importers: decompression and KDF work bounded (Gemini's review, S-36, part)

`4f4d49f8`, 2026-12-02

The Borg, restic and Kopia importers read archives Freally did not write.

- Decompression had no output cap: a few hundred bytes of crafted zstd (or
  gzip, deflate, Borg's LZ4) expanded without bound. Each decompressed chunk, blob
  or metadata file is now held to 256 MiB (read_bounded, and a check in the
  hand-rolled LZ4 loop).
- The scrypt cost (restic: N, r, p) and the PBKDF2 count (Borg) came from the key
  file, unauthenticated, so a crafted repository could ask for any memory and time
  before the passphrase was checked. A restic key file asking N = 2^30 made the
  import try to allocate 1 TiB and abort. They are capped before the KDF runs,
  at 32 and 100 times what restic and Borg write.

Left in the handoff, the rest of S-36: Kopia's BlobStore following symlinks, the
2^depth blow-up and IZ objects in the DAG walkers, and verifying Borg's chunk-id
HMAC over the plaintext.

(the rest: `git show 4f4d49f8`)

### Provenance verify: a failed signature hashes nothing (Gemini's review, S-30, part)

`ee7d5264`, 2026-12-02

verify_manifest hashed every file the manifest listed under its dst_root even when
the manifest's signature failed, and the report gave each file's actual hash back
(Tampered { actual }). A forged manifest pointed at any folder therefore read out
the hashes of its files. When the signature is present and fails, the file list is
no longer followed: the report says the signature failed and lists no files.

Left in the handoff, the rest of S-30: verifying the timestamp authority's CMS
signature and gen_time (needs a CMS verifier and a trust store), refusing http://
TSA URLs and redirects, strict Ed25519 in the sign/verify paths, checking
record.size, and capping the manifest read.

Test: a failed signature hashes nothing (watched failing first: both files were
hashed). freally-provenance green; clippy -D warnings clean (provenance, app);
rustfmt clean. Reviewed by Claude (simplify, code review, security review) before
this push.

### Collab roster: only its admin removes a member; a recipient joins once; strict signatures (Gemini's review, S-32, part)

`e2d3eb6f`, 2026-12-02

- remove_member took any admin key. It removed the member and signed a revocation
  the roster's own admin never made, so the roster no longer verified. Now it
  refuses a key that is not the roster's (WrongAdmin).
- add_member checked labels only, so one recipient key could join twice under two
  labels: removing one left that person able to read on. A recipient already on
  the roster is refused (DuplicateRecipient).
- RevocationToken::verify used ed25519 verify; it now uses verify_strict, so no
  weak or mixed-order key or signature passes.

Left in the handoff, the rest of S-32: binding a roster id and the revoked
recipient into the token (a format change for existing rosters), Bech32 case in
sas(), and zeroizing the admin seed.

Test: only the roster's admin removes a member; a recipient joins once (both
watched failing first; the first draft of the admin test passed for the wrong
reason, a label that was really the member's secret, and was corrected).
freally-collab 13 of 13; clippy -D warnings clean (collab, app); rustfmt clean.
Reviewed by Claude (simplify, code review, security review) before this push.

### Linux autostart entry: a readable Exec line, quoted as the spec reads it (Gemini's review, S-15, part)

`b475afe6`, 2026-12-02

The copy handler's ~/.config/autostart entry was written with its Exec= line
indented: an earlier edit had turned the string's line continuations into real
newlines and indentation. Autostart never found its command. And the program path
went in as it came, so a " $ ` \ or % in it broke the line. The entry is now
written plainly, and its argument is quoted by desktop_exec_arg as the Desktop
Entry spec reads it: inside double quotes " ` $ \ take a backslash, the
string-value escapes then double every backslash, and % becomes %%. A path with a
control character is refused.

Not changed, after checking: Gemini's DLL half. The copy handler DLL cached in
%LOCALAPPDATA% is the user's own folder, and anything that can write there runs as
that user and can hook Explorer itself, so a hash check adds no boundary.

(the rest: `git show b475afe6`)

### Sanitize helpers (root): tools by full path, device nodes only, sedutil-cli without "--" (Gemini's review, S-43, part)

`6fddc192`, 2026-12-02

The Linux and macOS sanitize helpers run as root.

- They spawned nvme, hdparm, sedutil-cli and diskutil by bare name, through
  whatever PATH they were given. Linux now takes each from the first of the
  system's own folders that holds it (/usr/sbin, /sbin, /usr/bin, /bin,
  /usr/local/sbin, /usr/local/bin), never PATH; macOS runs /usr/sbin/diskutil.
- validate_device_path was lexical only, so a /dev/ path that was a symlink (in
  /dev/shm, to any file) or a plain file was handed to the wipe. The path must now
  be a block or character device node itself (symlink_metadata), on both systems.
- sedutil-cli's own parser is not getopt and refuses "--", so the PSID revert
  failed. It is dropped there; the device path cannot pass for an option, since it
  must begin /dev/. nvme and hdparm keep it.
- Also: two collapsible ifs in macos_helper.rs (pre-existing), so the macOS target
  is clippy-clean.

Left in the handoff: nvme sanitize returns while the drive still erases. Polling
the sanitize log to completion needs a drive to prove it.

(the rest: `git show 6fddc192`)

### Plugin installer: downloads and disk reads held to their caps; no state ahead of an install (Gemini's review, S-19, part)

`af672f42`, 2026-12-02

- fetch_with_cap checked Content-Length, then took the whole body with bytes()
  before looking at the cap, so a chunked response (no length) of any size went
  into memory. The body is now streamed chunk by chunk and refused the moment it
  passes the cap.
- install_from_disk read the manifest and the wasm whole, however large. They are
  now read with the download caps (64 KiB, 64 MiB) via take(cap + 1).
- set_enabled and revoke wrote a state file for a plugin that was not installed,
  so a later install under that name arrived already enabled. Both now require the
  plugin's manifest to be there.

Not changed, and noted for the owner: blocking private and loopback addresses for
plugin URLs (it would also block plugins hosted on a company's own network: his
call). And treating plugin names case-blind, with grants revoked whenever the wasm
changes: that would make every update re-ask for permissions, against the upgrade
path the installer is built around.

(the rest: `git show af672f42`)

### FFmpeg: local files only, a sane seek time, and only an ffmpeg is run (Gemini's review, S-41)

`184955c9`, 2026-12-02

- thumbnail_args gave ffmpeg its input with every protocol open, so a "file" named
  http://..., concat:... or lavfi:... made it fetch from the network (a
  metadata service, say) or read other files. The input now carries
  -protocol_whitelist file (an input option, before -i).
- A seek time that was not a finite, non-negative number went through as written
  (NaN, -5.000); it is now the start.
- probe ran whatever program the setting named (merge_ffmpeg_prefs_set sets it),
  and took any program that exited 0 as ffmpeg. A configured path is now run only
  if it is absolute and names ffmpeg / ffmpeg.exe, and only one whose -version
  output begins "ffmpeg version" counts as found.

Not changed, after checking: handoff::write_set (Gemini's third part) has no caller
in the app.

Test: the input is opened as a local file only; a seek time is a finite,
non-negative number (both watched failing first); only an absolute ffmpeg is run.
freally-mergeview 39 of 39; clippy -D warnings clean (mergeview, app); rustfmt
clean. Reviewed by Claude (simplify, code review, security review) before this
push.

### S3 server: signed writes held to their payload hash; the staging folder is not an object (Gemini's review, S-21, part)

`07b36748`, 2026-12-02

- A SigV4-signed PUT or UploadPart without x-amz-content-sha256 was signed over the
  empty-body hash, yet its body went unchecked, so a captured signature carried any
  body. A value that was neither a hash nor a known mode skipped the check too.
  With sign-in on, an absent header now means the empty body (and is checked as
  such), and an unknown value is refused. UNSIGNED-PAYLOAD and the STREAMING- modes
  are as before. Without sign-in nothing was signed, so nothing changes.
- resolve_key let a client name the multipart staging folder (.freally-uploads)
  as an object key and read, overwrite or delete another upload's parts. A key
  under it is refused, case-blind as NTFS and APFS are.

Not changed, after checking: an upload already stores its destination key at
creation, and completion uses that one (Gemini's "bind uploadId to its key"). Left
in the handoff: CompleteMultipartUpload's XML body is not hashed, and aws-chunked
chunk signatures are not verified (documented as UNSIGNED-PAYLOAD-equivalent
trust). Verifying them is the remaining work.

(the rest: `git show 07b36748`)

### Repository key file with no slots stays locked (Gemini's review, S-34, part)

`4670403e`, 2026-12-02

verify treated a repo-key.json whose slot list was empty as an unlocked repository.
The app never writes one: removing the last slot is refused, and a v1 file migrates
into one slot. So an empty list is damage or tampering, and the gate now stays
shut (Locked) instead of opening.

Not changed, after checking, and noted: the rest of S-34 (remove_key with no
passphrase; migrate, export and replicate opening the repository without the key
file; an already-open repository reused without asking again). The key file is
documented as an access gate in the app, not at-rest encryption: chunk bytes are
plaintext on disk, so these paths reveal nothing a file browser can't. Requiring
the passphrase on them means changing those commands and their dialogs. That is UX
work for the owner's call, not a security boundary.

Test: a key file with no slots stays locked (watched failing first);
freally-chunk 121 of 121; clippy -D warnings clean; rustfmt clean. Reviewed by
Claude (simplify, code review, security review) before this push.

### Drive wipe never touches the disk Windows runs from (Gemini's review, S-50)

`905ebed8`, 2026-12-02

Nothing stopped sanitize_run (an NVMe sanitize, ATA secure erase or Opal crypto
erase) from wiping the disk the system runs from. Before the helper's destructive
step, the target device and %SystemDrive% are each asked their physical disk number
(IOCTL_STORAGE_GET_DEVICE_NUMBER, opened for no access). The same number is refused.
So is any device whose number can't be read, since an irreversible wipe fails
closed. This works for every device path form the helper accepts.

Windows only for now; Linux and macOS need their own system-disk lookup (left in
the handoff). sanitize_free_space_trim is not gated: trimming a volume's free space
erases nothing in use, and is what Windows' own Optimize Drives does on the system
disk.

Test: the system disk is never wiped (on this PC's real system disk, watched
failing first with the check absent; a device that can't be asked is refused too).
freally-ui 389 of 389; clippy -D warnings clean; rustfmt clean. Reviewed by Claude
(simplify, code review, security review) before this push.

### Drive wipe: confirmations belong to one drive; a drive with no model can't be confirmed (Gemini's review, S-50, part)

`ac458240`, 2026-12-02

- The Sanitize tab kept both confirmation ticks, the typed model and the probe when
  another drive was chosen, so an irreversible hardware wipe stood ready against a
  drive nobody had confirmed (two identical SSDs, say). Choosing a drive now clears
  all of it. A probe's answer is applied only if the drive it asked about is still
  the one chosen, and a drive reporting "(unknown)" can't be confirmed by typing
  that placeholder.
- sanitize_run's model check (now confirm_model) accepted an empty model typed
  against a drive that reports none. A drive with no model name, or "unknown", is
  refused: there is nothing for the user to confirm.

Left in the handoff, the rest of S-50: refusing the system or boot disk in
sanitize_run and sanitize_free_space_trim. That needs the system disk's number on
each platform.

Test: the wipe's confirmations start over when another drive is chosen (vitest,
watched failing first); a drive with no model cannot be confirmed (watched failing
first). freally-ui Rust 388 of 388; vitest 169 of 169; svelte-check clean; clippy
-D warnings clean; rustfmt clean. Reviewed by Claude (simplify, code review,
security review) before this push.

### SFTP: a key is never sent as a password; known_hosts honours ports and @revoked (Gemini's review, S-28)

`b705f82c`, 2026-12-02

- The secret's KEY / KEY_ENC frame was matched before line endings were
  normalised, so a secret saved with CRLF fell through to the password branch: the
  user's private key (and its passphrase) went to the server as a password. The
  secret is now normalised first (parse_secret), and a private key with no frame is
  refused instead of being tried as a password.
- known_hosts took a plain host entry, OpenSSH's form for port 22, as a pin for
  every port, so a key pinned for host:22 was trusted on host:2222. Other ports
  match only [host]:port, hashed entries included.
- An @revoked line was skipped as an unknown host, so a key revoked there and still
  pinned on another line was trusted. Revoked fingerprints are now removed from the
  trusted set (@cert-authority and other markers are still not supported, and are
  skipped).
- With no known_hosts file the connection was opened and then failed in the
  verifier; it is now refused before connecting. Never trust on first use, as
  before.

(the rest: `git show b705f82c`)

### Tree copies open their files following links only when the tree does (Gemini's review, S-27, part)

`e5a9ff5c`, 2026-12-02

copy_tree handed every file of the tree the caller's per-file options, where
follow_symlinks is on by default, even when the tree is walked without following
links (follow_symlinks_in_tree, off by default). A file swapped for a link between
the walk and its open was then read through the link, from outside the tree. A
tree's files now follow links exactly when the tree does; links the walk finds are
still recreated as links by their own path.

Not changed, after checking: dest_jail_root (Gemini's other half) is never set by
any caller in the app or the CLI, so its gaps (moves, tree folders, a missing
parent) guard nothing today. They are noted for whoever first turns it on.

No red test: the swap is a race between the walk and the open. freally-core green
on Windows except the known docs/SECURITY.md wording test; on Linux (WSL) the
symlink tests pass. The one other Linux red,
readonly_destination_directory_yields_permission_denied, is WSL running as root,
which ignores the read-only bits, not this change. rustfmt clean. Reviewed by
Claude (simplify, code review, security review) before this push.

### IPC paths through the guard in sync, mount, cloud and repository commands (Gemini's review, S-49, paths)

`0b5844f2`, 2026-12-02

Several commands took a path from the window without the IPC path guard (no ..,
no control characters, not empty) that the rest of the app's commands use:

- add_sync_pair's two sides,
- mount_snapshot's and mount_repo_snapshot's mount points,
- a local-folder cloud backend's root (add_backend, update_backend),
- repository_remote_set's cache folder.

Each now goes through validate_ipc_path, and the path it returns is the one used and
stored. Also: an object key refuses any control character, not only NUL (a line
break or an escape reached logs, listings and remote names), and U+FFFD. And the
encryption recipients file is read with a 1 MiB cap instead of whole, however large
the file the setting names.

Left in the handoff, the rest of S-49: SSRF limits on cloud and TSA endpoints,
saving cloud settings only after the credential step succeeds, keeping the
known_hosts and CA-bundle pins on update, and the audit log's file_path (read from
settings, not IPC).

(the rest: `git show 0b5844f2`)

### Instance broker: this account's own pipe, local clients only, reads with deadlines (Gemini's review, S-16)

`6ead0580`, 2026-12-02

The pipe a second instance hands its files to was named machine-wide and made with
the default security: any local account could open it, read-only, and remote clients
were not refused. A client that connected and said nothing held the broker's
synchronous read, and so every later hand-over, for good. And the second instance
timed out its ack read by closing the handle from another thread while a worker sat
in ReadFile on it, which could leave that read on a closed and reused handle.

- The pipe's name ends with this account's SID, and its DACL grants this account
  alone (protected). It is made with PIPE_REJECT_REMOTE_CLIENTS and
  FILE_FLAG_FIRST_PIPE_INSTANCE, one instance at a time, so nothing else shares the
  name.
- Every blocking pipe read runs under an IoDeadline, which calls
  CancelSynchronousIo on the reading thread when its time runs out: the request
  read gets 5 s, and the ack read 5 s in its own thread (no worker, no close from
  another thread).
- The HMAC on each request already stopped another account forging one; unchanged.

(the rest: `git show 6ead0580`)

### Elevation: consent tools by full path, bounded handshake reads, a failed peer no longer ends it (Gemini's review, S-17)

`9173ac67`, 2026-12-02

- The consent tools were named bare: pkexec on Linux and osascript on macOS through
  the user's PATH, and PowerShell on Windows (the caller patched that one, but fell
  back to the bare name without %SystemRoot%). Whoever controls the PATH, or the
  app's folder on Windows, could stand in for the password prompt.
  build_spawn_command now names /usr/bin/pkexec, /usr/bin/osascript and
  %SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe (C:\Windows without
  it), and elevate.rs uses the program it is given.
- A response line had no length cap and no time limit: a peer streaming bytes with
  no newline grew memory without end and held the read for good. Lines are capped
  at 64 KiB, and the two handshake steps before anything is granted get 10 s each.
  The copies after them take as long as their files do.
- On Linux and macOS, any local process can reach the loopback listener. One that
  connected and hung up ended the whole elevation. Before anything is granted, any
  failure is now the peer's (PeerRejected): the listener drops it and keeps waiting
  for the real helper.

(the rest: `git show 9173ac67`)

### Elevation pipes admit elevated processes only (Gemini's review, S-17, Windows pipe)

`fa8fb02a`, 2026-12-02

The pipe the app opens for its elevated helper (and the VSS helper's pair) granted
read+write to BUILTIN\Administrators and to the user's own SID. Any unelevated
process of the same user (malware in the session) held that SID, so it could connect
first and play the elevated helper. The server needs no ACE: its end is the handle
CreateNamedPipeW returns. The DACL now grants Administrators only, which an
unelevated token holds deny-only. That also removes the TOKEN_USER read (Gemini
flagged its cast from a byte buffer), and the ACL buffer is now u32s, so it is
DWORD-aligned as Windows requires.

Test: an unelevated process cannot connect (watched failing first: it connected;
skips itself when the test runs elevated, which it did not here). freally-platform
and freally-snapshot 197 of 197; clippy -D warnings clean (platform, snapshot, app);
rustfmt clean. Reviewed by Claude (simplify, code review, security review) before
this push.

### Elevated self-runs do their one job before anything else (Gemini's review, S-14)

`980f226f`, 2026-12-02

The runs the app starts elevated (--remove-copy-handlers, --trust-shell-package,
--enable-long-paths) were dispatched only after run() had installed the panic hook
(which writes crash reports into the user's folders), made the portable data folder,
and read the user's settings.toml, all as Administrator. A junction planted in a
user-writable folder could redirect what an elevated process writes there. The three
are now parsed and dispatched first, before any of it.

No red test: this is run()'s start-up order in the real process. freally-ui 380 of
380; clippy -D warnings clean; rustfmt clean. Reviewed by Claude (simplify, code
review, security review) before this push.

### Elevated handler removal trusts only the machine's classes (Gemini's review, S-13)

`3fed65c4`, 2026-12-02

The elevated --remove-copy-handlers run identified each machine-wide shell handler
by reading its class's DLL from HKCU first, as Explorer does for the account. HKCU
is the user's to write: a class planted there pointing at a known copy-takeover DLL
made the elevated run delete that handler's HKLM entry for every account, whatever
it really was (an antivirus's, say). A machine-wide entry's class is now read from
HKLM only. And a handler entry whose class id is not exactly {8-4-4-4-12} hex is
skipped before it goes into a key path.

Test: a machine-wide entry is identified by the machine class only (watched failing
first); freally-ui 380 of 380; clippy -D warnings clean; rustfmt clean. Reviewed by
Claude (simplify, code review, security review) before this push.

### Scheduled jobs: no cmd.exe injection in the .bat, systemd's own quoting for ExecStart (Gemini's review, S-38)

`02f349f1`, 2026-12-02

- freally-cli's Windows stanza put the spec path inside /TR with \" for its inner
  quotes. cmd.exe does not read \" as an escape: each quote flips its quoting, so
  the path ended up outside quotes and an & in it ran as a second command when the
  .bat ran. A spec path holding any of " % & | < > ^ is now refused (UnsafePath).
- ExecStart= is not a shell. systemd expands $NAME and % specifiers and reads \
  escapes inside quotes, so the bash-style '...'\''...' quoting of freally-cli's
  stanza and freally-platform's installed units could change or split an argument.
  Both now double-quote each word with \, \" and $$ (and %%; the platform already
  doubled % over the whole line).

Not changed, after checking: a line break in a path is already refused by the
Phase 17a guard (pinned now by a test); and win_quote is right for its reader,
freally.exe, whose argument parser reads "" inside quotes as a literal quote (and a
Windows path cannot hold " anyway).

(the rest: `git show 02f349f1`)

### Chunk reads survive a compaction that moved the chunk (Gemini's review, B-11, part)

`0303cfa0`, 2026-12-02

ChunkStore::get looked a chunk up, then read its pack. A mounted snapshot reads the
repository's shared store while maintenance may compact it: compaction could move
the chunk and remove its old pack in between, and the read failed with
MissingChunk. When the pack is gone, get now looks the chunk up once more and reads
it where it now is.

Not changed, after checking: Gemini's other half (a GC sweeping chunks that an ingest
outside the repository's lease wrote but has not yet put in a manifest) has no
caller in production. The engine's chunk sink stores only manifests, never chunks,
and ingest_bytes / ingest_file run only in tests and inside the repository's own
leased record paths.

Test: a read finds a chunk compaction moved after it was located (watched failing
first, MissingChunk); freally-chunk and freally-mount 171 of 171; clippy -D
warnings clean; rustfmt clean. Reviewed by Claude (simplify, code review, security
review) before this push.

### Journal: each tree file its own row, every file counted once and whole (Gemini's review, B-9)

`8891db22`, 2026-12-02

Three faults in the copy journal:

- copy_tree cloned the file options for every file without setting
  journal_file_idx, so every file of a tree checkpointed and finished as file 0,
  each overwriting the last one's row. Each file now gets its own index (a per-job
  counter, as the option's doc already promised).
- A file that copies before its first checkpoint is due (any small one) had no row,
  so finish_file failed with NotFound and the file was never counted. finish_file
  now makes the row, so the JournalSink trait's finish_file carries the destination
  and the size.
- Checkpoints never add to the job's bytes, yet finish_file added only the stretch
  since the last checkpoint: a file checkpointed at 600 of 1,024 bytes counted 424.
  It now counts the whole file, and only the first time: the engine finishes a file
  again when a resume finds it complete, which counted it twice.

The engine's resume checks every plan by hash, so the shared row defeated resumes
but could not corrupt a copy.

(the rest: `git show 8891db22`)

### Sync: no stale baseline on case-sensitive pairs, the right spelling on mixed ones (Gemini's review, B-12)

`2103cbd3`, 2026-12-02

Two ways the case-folding in the sync planner could lose a file:

- Both sides case-sensitive: readme.md and README.md are two files, but a baseline
  row was always folded away when a live file shared its fold. A row for a file gone
  from both sides was then never pruned; recreated later, the file met that stale
  row, was taken for deleted on the other side, and was deleted. The fold now applies
  only when a side is case-insensitive, and every row is planned otherwise.
- One side case-sensitive, the other not: the key is the spelling every action opens
  on both sides, but the baseline's or the left's spelling won, which the
  case-sensitive side might not have (a failed copy or delete, or a duplicate
  created). A case-sensitive side's own spelling now outranks the others.

Left in the handoff: two spellings on a case-sensitive side of a mixed pair still keep
one in the plan (the other is not touched, never deleted); an explicit conflict
would be better.

(the rest: `git show 2103cbd3`)

### Chunk packs: right offsets after a failed write, durable before indexing, begun again if missing (Gemini's review, B-10)

`9d515415`, 2026-12-02

ActivePack::append wrote at its own byte count. A write that failed part-way (a full
disk) grew the pack without the count, and every later chunk was indexed at the
stale offset: unreadable for good, and dedup then never wrote it again. It now writes
where the file really ends and trims a failed write back off (a write handle, since
Windows will not trim an append-only one). It calls sync_data before returning, so
the bytes are on disk before put_chunk commits the index that points at them: a power
cut could otherwise leave a durable index over lost bytes. And it opens with create,
so an active pack deleted while the store was closed is begun again instead of every
later put failing with NotFound.

Cost: one more fsync per new chunk (the index commit already did one); batching index
commits is noted as an optimization.

Test: a chunk written after uncounted pack bytes reads back (watched failing first,
CorruptChunk); a missing active pack is begun again (watched failing first,
NotFound); freally-chunk 119 of 119; clippy -D warnings clean; rustfmt clean. The
power-cut ordering has no test. Reviewed by Claude (simplify, code review, security
review) before this push.

### Mounted job files show their real size; the FUSE body compiles again (Gemini's review, B-14)

`c7378c85`, 2026-12-02

Both mount backends built every job file's attributes with synthesize_attr, which
reports 0 bytes, so the OS never asked to read one. A shared JobSizes now works out
each job's size once (the bytes the reads assemble: every item's manifest chunks, in
order) and both backends report it.

Found while testing it: the FUSE body (--features fuse, Linux/macOS) had not
compiled since Phase 42 moved fuser from 0.15 to 0.17. It used tokio without
declaring it, and the old trait API (&mut self, u64 inodes, i32 errnos, a plain
options slice). It is ported to 0.17: &self callbacks, INodeNo, FileHandle, Errno,
Config, u64 offsets. Its unmount now calls umount_and_join, since 0.17's join waits
for someone else to unmount. tokio is a plain dependency of the crate (freally-history
already brings it in). Also: blocks use div_ceil (the old sum could overflow).

(the rest: `git show c7378c85`)

### Cloud uploads keep one runtime, so pooled connections live (Gemini's review, B-13)

`3bf70e52`, 2026-12-02

FreallyCloudSink built a current-thread runtime on a fresh thread for every upload and
dropped it after. A target that keeps state on the runtime that first used it (SFTP
keeps its pooled connection in a background task there) lost that state with the
runtime, so the second file through the same target failed ("the connection is
gone"). The sink now owns one runtime for its life and hands each upload to it
(spawn plus a channel, since block_on would panic on the engine's blocking-pool
threads), and shuts it down in the background on drop (allowed inside async code,
where a plain drop panics).

Test: a mock target that, like SFTP, keeps a connection task from its first put
serves three files (watched failing first on the second); freally-cloud green; clippy
-D warnings clean (cloud, app); rustfmt clean. Reviewed by Claude (simplify, code
review, security review) before this push.

### Live mirror keeps mirroring after its first burst (Gemini's review, B-7)

`70ffe71a`, 2026-12-02

The live mirror waited for events with a blocking watcher.next() on a spawn_blocking
thread, holding Arc<Mutex<Watcher>>; to coalesce a burst it drained with another
blocking loop under a 300 ms timeout. The timeout let go of the future, not the
thread: once the burst ended, that thread blocked forever inside next() holding the
mutex, and the next round waited on the mutex for good. The mirror synced one burst
and then never again, and Stop left the watcher and threads behind.

run_loop now owns the watcher and awaits next_async(): it waits with a 500 ms timeout
so Stop is seen within half a second, and drains a burst against a deadline. No
mutex and no blocking thread are left anywhere.

No red test: the loop emits through a running app, which the unit tests do not have;
the app crate's lib tests and clippy -D warnings clean; rustfmt clean. Reviewed by
Claude (simplify, code review, security review) before this push.

### Overlapped copies take their tuning as a value, not the process environment (Gemini's review, B-3)

`c425f21e`, 2026-12-02

try_overlapped_copy_with_config handed each copy's per-device tuning (queue depth,
buffer size, unbuffered or not) down by writing process-wide environment variables
with set_var, from Tokio worker threads that may be running other copies. Two copies
at once read each other's settings (an HDD copy turning unbuffered I/O off under an
NVMe copy), every setting outlived its copy, and writing the environment while
other threads read it is unsound. A Tuning value now carries them: the plain path
reads the environment once, the config path overrides it as arguments, and the
handles are opened by it. Nothing writes the environment any more.

Test: a tuned copy leaves the environment alone (watched failing first);
freally-platform all green; clippy -D warnings clean; rustfmt clean. Reviewed by
Claude (simplify, code review, security review) before this push.

### Unbuffered Windows copies of any size (Gemini's review, B-4)

`fcb5aaed`, 2026-12-02

A cross-volume copy of 1 GiB or more onto an NVMe or SATA drive takes the overlapped
path with FILE_FLAG_NO_BUFFERING on the destination. Its last read of a file whose
size is no sector multiple returns an unaligned count, and the unbuffered WriteFile
refused it with ERROR_INVALID_PARAMETER (87): every such copy failed. The last write
is now rounded up to a whole sector (the buffer always holds it, since the read asked
for the rounded size), and the existing final truncate trims the file to its exact
length. Progress still counts real bytes.

Left in the handoff: the I/O-ring path has the same shape but runs only when
FREALLY_IORING_IO is set.

Test: an unbuffered copy of 4 MiB + 1,234 bytes is byte-exact (watched failing first
with OS error 87); freally-platform 170 of 170; clippy -D warnings clean; rustfmt
clean. Reviewed by Claude (simplify, code review, security review) before this push.

### macOS copy progress: pass copyfile the callback, not a stack address (Gemini's review, B-2)

`309ccc3c`, 2026-12-02

copyfile_state_set(state, COPYFILE_STATE_STATUS_CB, value) stores `value` as the
function to call (as the context pointer just below is passed). The code passed
`&cb_ptr`, the address of a stack local, so the first progress callback inside
copyfile() would jump into the stack and crash with EXC_BAD_ACCESS. It now passes the
callback itself.

Checked: freally-platform compiles and passes clippy -D warnings for x86_64 macOS
here. Not run: there is no Mac on this PC (nor the owner's); the fix follows Apple's
copyfile source and the code's own handling of the context pointer. Reviewed by Claude
(simplify, code review, security review) before this push.

### Audit log rotation keeps the log it rotates (Gemini's review, B-6)

`fdd56f31`, 2026-12-02

AuditSink::rotate swapped its append handle for File::create(&self.path) before
renaming the log to `.1`, to let the rename through on Windows. File::create
truncates: every rotation moved an empty file and threw the whole audit log away.
The open log is now renamed as it is (Rust opens files on Windows with
FILE_SHARE_DELETE, so the rename succeeds with the handle open; on Unix it always
did), and the fresh log is opened after.

Test: a sink with a one-byte threshold rotates on its first record, and `.1` holds
that record (watched failing first: it was empty); freally-audit green on Windows;
clippy -D warnings clean; rustfmt clean. Reviewed by Claude (simplify, code review,
security review) before this push.

### "When done" never fires on a change of choice (Gemini's review, B-1)

`5c909a86`, 2026-12-02

Picking a "When done" action in the footer after a run had finished reset the
fire-once latch, and the footer's effect (which tracked the choice as well as the job
counts) re-ran at once with nothing queued: the new action fired immediately. Picking
"Shut down" after a copy had finished shut the PC down then and there (as did exit,
sleep and log off).

The decision is now when-done.ts: fire once, only when work that was running has all
finished. A pick never resets the latch and never re-runs the effect (the choice is
read untracked); it applies from the next run that finishes.

Tests: tests/unit/when-done.test.ts (watched failing first), the UI's unit tests 168 of
168, svelte-check 0 errors. Reviewed by Claude (simplify, code review, security review)
before this push.

### Audit logs: no field can forge another entry or field (Gemini's review, S-31, partly)

`5841f42e`, 2026-12-02

- Syslog: a newline in a structured-data parameter (a job id, a user, a value) ended
  the line, and a forged entry could follow; \n and \r are escaped now.
- LEEF: a tab is its field delimiter, and the escape let one through, splitting a value
  into a forged field; tabs are escaped now.
- CSV: a cell starting with a tab or a carriage return reached a spreadsheet as a
  formula (both are on OWASP's list beside = + - @); they are quoted now.

Left in the handoff: the WORM step treats EPERM / "Access is denied" as "already
protected" (re-applying the flag fails that way); telling the two apart needs reading
the flag back on each platform.

Tests: the forged-field test watched failing first; freally-audit green; clippy -D
warnings clean; rustfmt clean. Reviewed by Claude (simplify, code review, security
review) before this push.

### CLI: a provenance private key is written new and private (Gemini's review, S-39, partly)

`e8221264`, 2026-12-02

`freally provenance keygen` wrote the Ed25519 private key with std::fs::write: the
default umask (0644, readable by every account on a Unix machine) and a silent
overwrite of whatever was at that path. It now creates the file new only (refusing an
existing one) and, on Unix, with mode 0600.

Left in the handoff: secrets given on the command line (migrate, export, key, serve)
need an environment-variable or file alternative; that changes the CLI's interface.

Tests: the key-file test watched failing first; freally-cli's own tests green except
security_md_documents_phase_17g_as_shipped, which fails before and after this change
(docs/SECURITY.md, tracked since 2026-11-30, lacks the RELRO sentence it looks for;
left for the owner, like freally-core's). clippy -D warnings clean; rustfmt clean.
Reviewed by Claude (simplify, code review, security review) before this push.

### Repository restore: never through a link, and "keep both" never overwrites (Gemini's review, S-35)

`7211a266`, 2026-12-02

- A restore checked only that each path was lexically inside the destination, then
  followed any link or junction under it, so a link there sent restored files (with
  Overwrite) outside the folder the user chose. A path with a link anywhere under the
  destination now counts as failed and is not written.
- "Keep both" names a copy `a (1).txt`, `a (2).txt`, …; when all 9,999 were taken it
  fell back to the original name and overwrote it. It now counts that file as failed.

Tests: keep-both exhaustion watched failing first; the link test runs on Unix (this
Windows account cannot make a symlink, and zstd's C build stops a Linux cross-check
here); freally-chunk green; clippy -D warnings clean; rustfmt clean. Reviewed by Claude
(simplify, code review, security review) before this push.

### Sync's links and conflict names, and eject's system drive (Gemini's review, S-37, S-46)

`0ef733d9`, 2026-12-02

- S-37: a sync conflict copy's name took the host label verbatim, so `../../evil`
  landed it outside the sync root; the label now keeps letters, digits, `-`, `_` and
  `.` only. refuse_links ended its walk on any error as if the path were clear (a
  permission error passed); only "not found" ends it now, anything else is an error.
  And a copy checks the source side for links too, not only the destination: a link
  there copied a file from outside the pair (its test runs on Unix; compile-checked for
  Linux here).
- S-46: eject never takes the system drive offline (`mountvol X: /p` took any drive),
  and Linux's `eject` gets `--` before the path.

Tests: the label and system-drive tests watched failing first; freally-sync 86 green;
the app's eject tests green; clippy -D warnings clean; rustfmt clean. Reviewed by Claude
(simplify, code review, security review) before this push.

### Webhooks: no secret in an error or a log, no redirect, a timeout (Gemini's review, S-22, partly)

`355e3555`, 2026-12-02

- An error named a webhook's "host" as everything between :// and the first /, so
  `user:pass@host` and a `?token=` (when the URL had no path) reached the message;
  url_host now keeps the host and port alone.
- WebhookSink and PushoverCreds derived Debug, so a stray {:?} printed a Slack or
  Discord URL (the URL is the secret) and Pushover's token and user key; their Debug is
  now written by hand and shows none of them.
- The app's webhook client had no timeout and followed redirects (a POST carrying
  Pushover's keys could be steered to an internal address); it now gives up after
  15 s and follows none.

Left in the handoff: refusing loopback and private addresses as webhook targets (a
local ntfy server is a real use; it needs the owner's call).

Tests: the host and Debug test watched failing first; freally-server green; the app
crate's lib green; clippy -D warnings clean (server, app, CLI); rustfmt clean. Reviewed
by Claude (simplify, code review, security review) before this push.

### Push notifications: a stub endpoint never receives the live token (Gemini's review, S-25, partly)

`baea95a4`, 2026-12-02

The push dispatcher attached the signer's live APNs/FCM bearer token to every send,
the stub endpoint's included, and a stub endpoint is a URL from settings: whoever set
that URL received the token. The token now goes to APNs and FCM alone.

Left in the handoff: the stub target still exists in shipped builds (it is how the
pairing smoke test reaches a local mock), APNs token and GCP project-ID validation,
and zeroized, redacted signer keys.

Test: a local server stands in for the stub and sees no token (watched failing first);
freally-mobile green; clippy -D warnings clean; rustfmt clean. Reviewed by Claude
(simplify, code review, security review) before this push.

### Plugins: a handle keeps its wall-time limit after its host is gone (Gemini's review, S-33)

`51347003`, 2026-12-02

The clock that advances wasmtime's epoch (behind every plugin's wall-time budget)
lived in PluginHost and stopped when the host was dropped, so a handle that outlived
its host never timed out: an endless plugin ran until its fuel ran out (17 s in the
test). The ticker is now shared through an Arc by the host and every handle it loads,
and stops when the last of them goes.

Also: a plugin's reply must lie inside its own memory before the host allocates for
it; a reply claiming most of the 64 MiB cap past the memory's end cost the host that
allocation first.

Tests: the outlived-host test watched failing first (FuelExhausted after 17 s; now
WallTimeExceeded at once); freally-plugin all green; clippy -D warnings clean; rustfmt
clean. Reviewed by Claude (simplify, code review, security review) before this push.

### File server: a blank secret admits no one, and an unknown sign-in mode fails closed (Gemini's review, S-20, partly)

`f877cdc6`, 2026-12-02

Choosing bearer or basic sign-in and leaving the token or password blank let anyone in:
the blank secret was matched by a blank credential over HTTP and SFTP, and over S3 a
blank secret key lets anyone compute the request signature. AuthMode::secret_missing
names that case, and all three protocols refuse it. An auth mode the app does not know
(a hand-edited settings file) mapped to no sign-in at all; it now maps to a sign-in
with no secret, which admits no one. "none" (the default) is unchanged.

Not changed: /metrics stays open by design (Prometheus counters only, no paths or
names); a blank root still means the working directory, and a non-loopback bind
without a sign-in still starts with its existing warning. Those need UI wording in
eighteen languages; left in the handoff.

Tests: a blank secret refused, an unknown mode fails closed (both watched failing
first); freally-server green; the app crate's lib green; clippy -D warnings clean;
rustfmt clean. Reviewed by Claude (simplify, code review, security review) before this
push.

### Cloud offload: the release is a tag, never a path (Gemini's review, S-10, partly)

`93723327`, 2026-12-02

The offload script downloads the freally AppImage from this repository's release named
by the wizard, then runs it as root. The release went through sanitize_label, which
keeps `.` and `/`, and curl folds `../` segments, so a release of
`../../../someone/repo/releases/download/v1` fetched another repository's binary. It is
now a plain tag (letters, digits, `.`, `-`, `+`, `_`; no `..`; at most 64), and
anything else falls back to this build's own release.

Not done here, left in the handoff: context-specific escaping of the backend fields in
the shell, YAML, HCL and ARM templates (they come from the user's own backends).

Test: a path-shaped release falls back to this build's and a plain rc tag still pins
(watched failing first); freally-cloud all green; clippy -D warnings clean; rustfmt
clean. Reviewed by Claude (simplify, code review, security review) before this push.

### An exported profile carries no secret (Gemini's review, S-12, partly)

`3bdaab3b`, 2026-12-02

A profile export (made to be shared) wrote the settings verbatim: the APNs .p8 key,
the FCM service account, the recovery and server bearer tokens, the server's basic-auth
password, and each webhook's URL and Pushover keys. Settings::strip_secrets blanks them
on export; loading a profile keeps this machine's own wherever the profile's is blank
(keep_secrets_from, only on load, so clearing a secret in Settings still clears it), and
a webhook takes back only its own: same place, same target.

Not done here, left in the handoff: moving the secrets out of settings.toml into the OS
keychain, and settings.toml's file mode on Unix.

Test: an exported profile carries none of eight planted secrets, and loading it keeps
this machine's (watched failing first); freally-settings 63 of 63 green; clippy -D
warnings clean for freally-settings and freally-ui; rustfmt clean. Reviewed by Claude
(simplify, code review, security review) before this push.

### Security fixes from Gemini's review, each checked in the code first (2026-12-02)

`a04fb461`, 2026-12-02

- S-5 (Linux part): the no-follow open flag is libc's own per architecture. It was
  x86's 0x20000 on every Linux; on arm and aarch64 O_NOFOLLOW is 0x8000 (0x20000 is
  O_LARGEFILE there, not O_DIRECT as the review said), so ARM Linux followed symlinks
  where the engine meant not to. Disagreed (Windows part): opening a reparse point
  unfollowed is the protection itself, not a hole.
- S-6: shred_file overwrites only a regular file (FIFOs, devices and sockets passed),
  opens it without following a link, and checks the opened handle is the file it
  checked (device and inode on Unix; creation time and no reparse point on Windows). A
  path swapped between check and open was overwritten and truncated in its place.
- S-8: a plugin's store has one instance, one linear memory and at most four tables,
  each table at most 100,000 entries. Tables grew without limit (a million entries in
  one instruction once fuel allowed it), and the memory cap was per memory with 10,000
  memories allowed.

(the rest: `git show a04fb461`)

### Security fixes from Gemini's review, each checked in the code first (2026-12-01 night)

`119768bc`, 2026-12-01

Critical:
- S-9: with a pinned key, a manifest whose signature was stripped fails verification
  (it passed as "unsigned": edit the files, recompute the roots, drop the signature).
- S-2: the elevated helper opens only the exact local pipe \.\pipe\freally-helper-<64 hex>
  the app made; a bare name (a file in its working folder), another machine's pipe over
  SMB, or a Unix path is refused.
- S-3: the elevated VSS helper opens only the app's own \.\pipe\freally-vss-<id>-in/-out
  pair (one id in both), and releases only shadow copies it made itself, never an
  arbitrary System Restore point.
- S-1: the elevated certutil and reg steps run System32's tools by full path (Windows
  searches a per-user install's own, writable folder first for a bare name), and the
  PowerShell quoting doubles the curly single quotes too.
- S-7: an S3 key that comes back to the served root (".", "a/..") is refused; a PUT
  staged it as a sibling of the root, outside the jail.
- S-11: an all-zero shared secret never authenticates a phone; a malformed stored phone
  key drops that pairing instead of becoming all zeros; the always-authenticated
  dispatch() is test-only now (nothing else called it).

(the rest: `git show 119768bc`)

### Oscillate is now Freally Wavelyne: every mention renamed, the shared kits re-synced from Freally Bugs, the docs site rebuilt with its translations re-keyed (owner, 2026-12-01)

`c202be80`, 2026-12-01

## 2026-11

### Fixes from the app leg: only the main window asks before closing; a chosen New job keeps the pane; the column's own name

`dd5034a1`, 2026-11-17

The app leg on the new build: 59 passed, 14 red, memory never near the
floor (the virtual list holds), Pause all green again. The reds:
- Closing any window with a copy running asked "Cancel running jobs?":
  the paste chooser (and the intro, the Drop Stack) stayed open behind it
  after a crash-resume (relaunch/05-paste-cold). Only the main window's
  close is held now; the cold-paste test says a refused answer.
- A job starting took the pane even from a New job chosen to set one up
  (28-window @window.target): it switches only from the app's own first
  view (startTakesPane, unit-tested).
- The left column was a landmark named "History", as the History drawer
  is: it is named as its head reads, "Jobs: N" (9 history specs).
- 27-activity picks the Order drop-down (the File list has Show too); the
  two Explorer specs tell the guard about the refusals they mean.

### The copy handler proven on Linux in Docker: four Linux bugs found by it and fixed

`cbf4c26a`, 2026-11-17

Owner, 2026-11-17: "ensure that you get the Copy Handler done and tested
for both Windows and for Linux with Docker before i get back". The Linux
end to end (docker/linux-e2e, Ubuntu 24.04, Xvfb, Nautilus 46, Nemo):
9 passed, 1 skipped with why, nothing failed:
- the Nautilus extension loads with Nautilus 4.0 and offers Paste with
  Freally File Manager, which copies both files through Freally;
- the copy handler's loader runs; Ctrl+V in Nemo is caught and copied by
  Freally, Nemo pasting nothing itself; Ctrl+V in Nautilus is caught,
  Nautilus pasting nothing, the files handed to Freally;
- skipped: Nautilus's own right-click menu, which GTK 4 does not open on
  the virtual screen (a Live-To-Do row for a real desktop).

(the rest: `git show cbf4c26a`)

### Fixes from the app leg: auto-scroll's frame callbacks piled up to 8 GB; a job paused while queued starts paused; the File list fills its tab; the Linux catch proven under Xvfb

`1fb4d160`, 2026-11-17

- The app leg on the new build saw the window's page grow to 8 GB and
  stop answering: auto-scroll queued a frame callback on every change to
  the rows (hundreds a second in an 11,000-file copy), each holding its
  own rows; with frames not running they piled up. Now one waits at a
  time and reads the newest rows (follow.ts oncePerFrame, its test).
- One job at a time: a job paused while it waited its turn started
  running anyway; it now starts paused.
- The activity list fills the File list tab (it kept the old 30% strip).
- App-leg specs: Pause all is tried under the app's speed cap (an
  uncapped 24 MB copy ended before the click); the job menu and
  auto-scroll wait for their own job by destination (the queue keeps a
  fixed number of finished jobs, so a count stayed the same).
- The Explorer pass says NEEDS YOU before each Windows permission prompt.
- cli: the elevated runs' flags parsed (test).
- freally-paste-catch: tests/x11_catch.rs, run on Linux under Xvfb in a
  container: Ctrl+V in a "Nautilus" window caught with its title's folder;
  in a terminal passed on and received.

### Crash-resume: the files a crashed run left half made are recopied, never skipped as already there

`1a222974`, 2026-11-17

Found by the app leg's restart pass: a resumed job skipped the file the
crash cut short, because it existed at the destination. The resume now
carries the interrupted job's start (CopyOptions.resume_since_ms): a
destination changed after it, and not identical to its source, is
recopied whatever the collision rule (collision::left_by_crashed_run);
everything else keeps its rule. Test:
a_resume_recopies_what_the_crashed_run_left_half_made_and_keeps_everything_else.

### The EULA form from the Freally Bugs eula-kit: the fleet's one form, its green I Agree

`9378355c`, 2026-11-17

The owner (2026-11-17): "ensure that my EULA form for this app has the
same green buttons as the Freally Bugs kit does". The kit (66667429fbd8,
core + css + svelte) synced into src/eula-kit, held byte for byte by
scripts/check-eula-kit.mjs (a ci-local step). EulaGate keeps File
Manager's words, accept and decline-and-quit, and gains a focus trap.
Before and after pictures (look-eula.spec.ts, both themes);
e2e/eula-form.spec.ts holds the kit's markup, I Agree held until read and
in Freally green.

### Settings: Restore Defaults, OK, Cancel, Apply; light-theme dialogs; the header's badges; stacking fixes

`6a817da6`, 2026-11-17

- Settings stages every change: nothing is saved until Apply or OK;
  Cancel, Escape, the close button and a click outside put it all back
  (theme, sound and language previews too). Restore Defaults fills the
  open tab from the defaults, unsaved; a tab with changes shows a dot.
  Actions inside Settings save only their own group. (Fleet rule.)
- The badges open Settings on their own tab (power, network, mobile).
- Dialogs that asked the theme for colours it never defined (Sync, the
  repository wizard, the Task center, the resume prompt) painted light
  text on light in the light theme: every name is defined in both themes.
- The header's speed badges no longer spill over Add files: the summary
  keeps to its column, the pills fold to icons in a narrow window.
- Toasts, the repository wizard and the Task center stack above panels;
  the Library refreshes after a repository is made or a backup ends;
  closing the conflict dialog skips what is left instead of stranding it.
Tests (each watched red): settings-draft, settings-open-tab, stacking,
theme-variables, e2e/header-layout.spec.ts; pictures: look-dialogs.

### Backend fixes found by the app leg: recent pairs, Re-run and resume land where the first run did

`80ab28e1`, 2026-11-17

- A started batch records its source/destination pairs (newest first,
  four at most); the recent-pairs list was never filled.
- Re-run and resume after a crash nested the copy one folder too deep:
  rerun_destination_root gives back the root the first run was given.
- default_settings: the defaults, for Settings' Restore Defaults.
- The shutdown calls run hidden (no console window).
Tests: a_started_batch_records_its_pairs_newest_first_and_only_a_few,
a_rerun_lands_where_the_first_run_did (each watched red).

### App leg: fixes from its runs; 33 of 36 green on the installer build

`d19f3b02`, 2026-11-17

Roadmap 17.5k. From the runs of 01:10 and 01:53:
- Settings → language: the select is found by the locales it offers, not
  by its label, which changes language too. The old way left the window
  in German and failed every later spec.
- The guard closes everything a test left open before the next one,
  waiting out each exit move. A History drawer left open covered the
  footer.
- The job menu works on the newest row of a name, on a tree of its own
  (Slow/, 8 000 files). The speed work made the queue tree a 3-second
  job, which ended before Pause landed.
- More apps: the Central panel's live catalog URL answers 301 then 503
  without a CORS header (reported to the Central side). That console
  error is named as expected; the panel falls back to its bundled
  catalog by design.
- Each feature's commands are filled from the run's ledger
  (app-coverage-from-run.mjs): 62 of 281 claimed, the rest named.
  central_* download, install, cancel and launch are "never:" rows
  (they install another app on the machine).

(the rest: `git show d19f3b02`)

### Security: the locked crates' patch-level fixes (rustls, tokio, zstd, wasmtime and others)

`216858dd`, 2026-11-17

Roadmap 17.5u. `cargo deny check advisories` flagged crates locked before
today. The fixes inside each crate's current version line are now in:

- rustls 0.23.38 -> 0.23.46: TLS 1.3 handshake messages accepted across
  encryption levels, and TLS secrets in Debug output, among others. The
  resolver honours rust-version 1.85, so this needed --precise; aws-lc-sys
  0.40 -> 0.47 comes with it;
- rustls-webpki 0.103.13 -> 0.103.17;
- tokio 1.52.1 -> 1.54.1 (unsound);
- zstd 0.13.3 -> 0.13.5, zstd-safe 7.2.4 -> 7.4.1,
  zstd-sys 2.0.16 -> 2.1.3;
- webpki-roots and webpki-root-certs 1.0.7 -> 1.0.12;
- ctutils 0.4.2 -> 0.4.8 (non-constant-time masks);
- wasmtime 47.0.3 -> 47.0.4.

The whole workspace passes on the new lock: 1998 tests in 195 binaries, 0
failed (cargo test --workspace).

Still open, each a major upgrade with its own tests (recorded in the
roadmap): wasmtime 48/49 (21 advisories, the plugin host), russh 0.65,
libsqlite3-sys 0.39 via rusqlite, zip 9, suppaftp 10, and the
pre-release crypto-bigint.

## 2026-08

### fix(bundle): give the installers a licence that reads as paragraphs

`6301a6cf`, 2026-08-23

The MSI's licence dialog put a blank gap after every single line.

Tauri builds the WiX licence by replacing each newline with `\par`, and
the RTF it generates sets `\sa200` — ten points of space after every
paragraph. `LICENSE` is hard-wrapped at 72 columns, so all 38 of its
lines became separate spaced paragraphs, 8 of them empty. What should
have read as prose read as a column of fragments. NSIS had the milder
version of the same thing: 72-column lines stranded in a much wider box.

`bundle.licenseFile` now points at an installer copy carrying one
unwrapped line per paragraph, so the dialog does its own wrapping: 14
paragraphs, none empty. `LICENSE` itself is unchanged — it stays wrapped
for reading in the repo, where long lines would force horizontal
scrolling instead.

(the rest: `git show 6301a6cf`)

### fix(mobile): stop dropping the phone, and show the wait while it connects

`d976db58`, 2026-08-23

A paired phone disconnected during ordinary desktop use and could never
get back. "Retry connection" reported connecting and then sat there.

Three things were tearing down the desktop's side of the link, none of
them meaning to.

The PeerJS registration was owned by MobilePanel. That component lives
behind `{:else if activeTab === "mobile"}`, so it unmounts the moment you
click any other Settings tab, and its `onDestroy` destroyed the peer.
Looking at the General tab was enough to hang up on the phone. The
registration belongs to the app, not to a tab, so it now lives in a
process-wide singleton that only an explicit Stop pairing or the window
closing takes down; the panel subscribes and unsubscribes.

Confirming the SAS called `stopPairing`, which stopped the pairing token
*and* the channel. So the reward for a successful pairing was an
immediately dead link — the phone reached its dashboard over a
connection the desktop had just closed. Those two lifetimes are now
separate: committing retires the token and keeps the channel.

(the rest: `git show d976db58`)

### fix(mobile): break the deadlock where each side waited for the other

`cebec9f8`, 2026-08-23

Pairing could not be completed. The phone showed its four glyphs, the
desktop showed none, and its forty-second timeout correctly reported
that nobody had dialled.

The phone's glyphs never meant it had connected. It derives them from
the link alone — seed, desktop key, its own identity — so they appear
the moment the URL parses. The desktop cannot compute its half until it
receives the phone's public key, and that arrives with `hello`.

`hello` was sent from the Dashboard, which the phone only reaches after
tapping Match. And the pairing screen says "Only tap Match when the four
glyphs are identical on both screens". So the desktop was waiting for a
key the phone would not send until the user acted on a comparison the
desktop could not display. Neither instruction was wrong on its own;
together they described a sequence that cannot happen.

The phone now connects and says hello as soon as the token parses,
before anything is confirmed. Both screens then show glyphs at the same
time, which is what the comparison was always meant to be.

(the rest: `git show cebec9f8`)

### fix(mobile): the phone app's own logo 404'd once served from a subpath

`8cc76973`, 2026-08-22

`App.svelte` carried `src="/icons/icon-128.png"`. Vite rewrites a
root-absolute asset path inside `index.html` — the published HTML does
correctly say `/freally-file-manager/mobile/icons/…` — but it does not
touch one inside a Svelte template, so the literal survived into the
bundle and the deployed app fetched it from the site root. Caught by
loading the live page and watching for failed requests: a single 404 for
`https://mikesruthless12.github.io/icons/icon-128.png`.

`import.meta.env.BASE_URL` is `/` for the Tauri build and the Pages
subpath for the web build, so one expression is right for both.

That needed `src/vite-env.d.ts`, which the phone app lacked while the
desktop has had one all along — without it `svelte-check` rejects
`import.meta.env` outright.

Same failure as the desktop's mobile-onboarding logo in f72e762: an
icon path that was never resolvable from where the page is actually
served.

### fix(mobile): stop telling people to scan a QR their phone cannot open

`d7c22497`, 2026-08-22

Scanning the pairing QR with a phone camera produces
`net::ERR_UNKNOWN_URL_SCHEME`. `cthat-pair://` is a custom scheme, no
app registers it, and a PWA cannot — the web platform only allows
`web+`-prefixed handlers. The camera hands the URL to the browser, which
has nowhere to send it.

The QR is meant to be pasted. The phone app's Pairing screen has a text
field for exactly that, with the URL as its placeholder. Both sets of
instructions pointed the other way:

- The phone said "scan the QR with your camera. Then paste **or scan**
  the resulting URL here." There is no scanner in the app — no
  `BarcodeDetector`, no `getUserMedia`, no `<video>` — so half that
  sentence describes a feature that does not exist, and the other half
  is the action that fails.
- The desktop's `settings-mobile-pair-active` said "scan the QR with the
  Freally File Manager mobile app", which has the same problem.

Both now say to copy the URL printed under the QR, and the phone screen
names the error so someone who has already hit it recognises why.

(the rest: `git show d7c22497`)

### fix(mobile): offer both public brokers, from a list

`ee36b765`, 2026-08-22

The previous commit made the broker read-only on the grounds that there
was only one value it could hold. Probing says otherwise: there are two.

`*.peerjs.com` is a wildcard DNS record, so every `<n>.peerjs.com`
resolves and the validator — which checks policy, not liveness — accepts
all of them. Over HTTPS in Aug 2026, `0` and `1` answer with
`{"name":"PeerJS Server",…,"location":"EU"}`; `2` through `100` accept no
connection at all. So `88394.peerjs.com` looks valid, passes the CSP
rule, resolves, and reaches nothing.

That gap is the argument against a text box or a numeric stepper here:
the space of addresses that pass every check available offline is
enormous, and two of them work. A two-item list cannot express the
difference wrongly. Typing is not possible, so an unusable broker is
impossible to enter rather than caught after the fact, and the second
entry is a real failover if the first is down.

(the rest: `git show ee36b765`)

### fix(mobile): show the broker instead of asking for it

`efb791e0`, 2026-08-22

The previous commit validated the broker field, which was the wrong
shape of answer. The phone app ships
`connect-src 'self' wss://*.peerjs.com https://*.peerjs.com`, and the
only broker on that domain is the PeerJS project's public one — so
every value the control could legitimately hold is the value already in
use. A text box existed solely to make it possible to enter something
that cannot work, and swapping it for a one-option dropdown would have
been a control that can only do what it already does.

It is now a read-only line next to the desktop peer-id. Nothing is lost:
`peerjs_broker` is still a real setting, and a self-hosted deployment
sets it in the settings file, where `update_settings` validates it on
the way in exactly as before. It is just not something to type by hand
from a pane where every valid answer is already the default.

The tab-block goes with it. Refusing to leave the pane made sense while
there was a field to correct; with nothing editable it would trap
someone whose settings file already held a bad value, with no way to fix
it from the UI. The same value now renders as an advisory line beneath
the broker, which is reachable only by hand-editing the file.

(the rest: `git show efb791e0`)

### fix(mobile): stop Settings → Mobile accepting a broker that cannot work

`6fa46965`, 2026-08-22

Typing `99999` or `dddddd` into the PeerJS broker field was accepted.
Three separate failures stacked up to allow it.

`validate_peerjs_broker` was written, exported, and called by nothing.
The only reference to it outside its own file was the `pub use`
re-export. `update_settings` now calls it — that is the single path
every save funnels through, so the modal, a profile load and a settings
import are all covered rather than just the panel.

It would not have caught these anyway. The bare-hostname branch checked
a character class, and `99999` is entirely alphanumeric with no scheme
and no `..`. It now requires a real host shape: non-empty labels, no
leading or trailing `-`, a valid `:port` range.

And the pane never saved. Every other pane in the modal wires
`onchange={pushSettings}` per control — 72 of them; this one wired none,
and there is no save-on-close. The two toggles and the broker address
were edited in memory and dropped when the modal closed, which is also
why the value never reached the backend for anything to validate.

(the rest: `git show 6fa46965`)

### fix(mobile): point the onboarding QR at a README anchor that exists

`c6a0e829`, 2026-08-22

The QR's fallback URL ended `#mobile-companion`, but the heading is
`### Mobile companion (Phase 37)`, which GitHub slugifies to
`mobile-companion-phase-37`. An unmatched anchor is not an error — the
page loads and the browser stays at the top — so every scan dropped the
reader at the start of a 500-line README instead of the section
explaining how to install the phone app.

Anchors are derived from heading text, so this breaks again the next
time that heading is edited, silently and with nothing to compile
against. `case07` now slugifies every README heading the way GitHub
does and asserts the URL's anchor is one of them; reverting the fix
fails it with the list of headings that do exist.

### fix(mobile): show the install QR the pairing instructions point at

`a62743d2`, 2026-08-22

Settings → Mobile told the reader to "scan the QR below with your
camera" and then rendered no QR. The only code in the pane is the
pairing QR, which lives behind `status.serverActive` — so it does not
exist until after "Start pairing", the step the instructions say to do
*after* scanning. Following them in order was impossible.

The install QR was never missing, only unrendered: `mobile_onboarding_qr`
has always returned one, and the first-run modal shows it. The pane now
fetches it on mount and renders it above the peer-id.

Gated on `pairEnabled`, not on the warning above it. The warning needs
`autoConnect` as well, but with only "Allow new pairings" ticked the
phone still needs the app — which is the case that was reported.

Hidden once the pair-server is up. These are two different codes: this
one carries the URL for getting the app onto the phone, the other
carries `cthat-pair://<peer-id>?sas=…` for connecting it. Showing both
at once would put two unlabelled 200px codes on one screen, which is
worse than showing none.

(the rest: `git show a62743d2`)

### fix(ui): the first-run pairing prompt filled the whole window

`fa01f326`, 2026-08-22

The mobile-companion modal came to roughly 600px tall against the 640px
default window, so it ran edge to edge and read as a page rather than as
a dialog you dismiss. It had no height cap at all, so nothing stopped it.

Two parts. A cap — `max-height: calc(100vh - 2rem)` with `overflow-y`
— so no locale's longer strings can bring the overflow back. And the
height itself: a 400px column wrapped the title onto two lines and the
body onto five, so widening it to 460px and easing the type down took
more out than shrinking the QR did. The QR still lost 220px → 150px,
which scans fine from a phone at arm's length.

505px in a 640px window now, centred with room above and below.

### fix(bundle): stop the installers doubling the version in their names

`f0816643`, 2026-08-22

`productName` was "Freally File Manager v1.0.0" and Tauri appends
`_{version}_{arch}_{lang}` of its own, so every artifact came out as
`Freally File Manager v1.0.0_1.0.0_x64_en-US.msi`. The version does not
belong in the product name.

The filename was the visible half. The install directory is named from
`productName` too, so each release installed into its own
`C:\Program Files\Freally File Manager v1.0.0\` folder instead of
replacing the last one — every version accumulating side by side, with
an in-place update having nowhere to land. It is now a stable
`Freally File Manager`.

The cloud-offload templates download the Linux artifact by name, so that
URL has to follow the rename or the rendered cloud-init pulls a 404. Its
test asserted the doubled form deliberately, with a comment explaining
why; both now describe the single-version name.

Verified by building and extracting the MSI: `freally-ui.exe` and
`freally-helper.exe` land in `PFiles/Freally File Manager/`, and the
10 `freally-cloud` offload tests pass.

### fix(updates): one set of release notes, with a link you can click

`8c8cf9a4`, 2026-08-22

Two things wrong with the Updates pane, both visible in v1.0.0.

The notes listed "**Full Changelog**: …" four times. The release body
itself held four copies: the build step passes
`generate_release_notes`, it runs once per build target, and each run
appended another copy to the same release — so the GitHub release page
was wrong too, not just the app. The body is now written exactly once,
by the job that already runs once after all four builds and already
copies the body into `latest.json`, so the page and the in-app notes
cannot drift. It only fills an empty body, leaving a hand-edited
description alone.

(the rest: `git show 8c8cf9a4`)

### fix(updater): make "Check for updates" able to reach its endpoint

`097bddd5`, 2026-08-21

Clicking the button produced "manifest url is malformed: unsupported
scheme: https://releases.freally.app/stable/windows-x86_64.json", every
time, on every platform. Two independent reasons, either of which alone
was fatal.

The fetch was a hand-rolled plain-TCP HTTP client that accepted only
`http://`. Its own doc explained the choice — the smoke test would not
need `reqwest` in dev-deps, and "production code paths call through the
Tauri plugin's own fetch, which uses reqwest with full TLS". That was
not true: `check_for_update` calls straight into this helper, so the
only path a user can trigger was the one that could not do TLS. There
was even a unit test named `parse_http_url_rejects_https` pinning the
behaviour in place.

It now uses `reqwest`, already a dependency of this crate with rustls,
and is async — so the caller drops the `spawn_blocking` hop it needed
only because the old client blocked. The scheme guard stays, as a guard
rather than a limitation: the endpoint is user-settable, so `file://`
and friends are still refused.

(the rest: `git show 097bddd5`)

### fix(bundle): ship the privileged helper with the app

`14cc006b`, 2026-08-21

The installers contained exactly one file, `freally-ui`. `freally-helper`
— which holds every elevated path the UI process must never touch —
was built by nothing and packaged by nothing, so
`elevate::sibling_helper` found no helper beside the executable and
every elevated operation failed in the field with "helper binary not
found": elevated-retry on a permission-denied copy, shell-extension
install/uninstall, and hardware secure-erase.

It went unnoticed because it only breaks the shipped artifact. The crate
compiled, its own tests passed, and elevation works from a dev checkout,
where both binaries land in the same `target/` directory by accident.
Only someone downloading an installer would ever hit it.

(the rest: `git show 14cc006b`)

### fix(ui): the mobile-onboarding logo pointed at a path that never existed

`f72e7620`, 2026-08-21

`/icons/icon-128.png` is not a real asset. Nothing under `public/` is
called `icons`, and no file named `icon-128.png` exists anywhere in the
repo — the app icons that actually reach the webview live in
`public/app-icons/`, while `src-tauri/icons/` is the bundler's input and
is never served. So the modal opened with a broken-image glyph and its
alt text sitting where the logo should be, every time.

Points it at `public/app-icons/freally-file-manager.png`, which ships in
the build output, and drops the alt text: the heading directly below
already names the product, so the image is decorative and an empty alt
keeps a screen reader from reading the name twice.

It was the only absolute image reference in the frontend, so there is
nothing else of this shape to fix.

### fix(test): the port assertion assumed the Linux argv shape

`2a914f7e`, 2026-08-20

macOS POSIX-quotes every field before the AppleScript layer — that is
the escaping fix from Operation_Optimization doing its job — so the
port arrives as `--port='49871'` there and bare as `--port=49871` on
Linux. Both are correct; the assertion only allowed the second, so it
failed on the one platform that cannot be run from this machine.

The behaviour under test is unchanged: a port on the argv, and no
`--socket=` filesystem rendezvous.

### fix(offload): point cloud-VM templates at an artifact that exists

`a1ea6cf7`, 2026-08-19

The generated deployment templates ran:

  curl -fsSL "https://github.com/havoc-software/freally/releases/download/\
    <release>/freally-x86_64-linux" -o /usr/local/bin/freally

Both halves were wrong. `havoc-software/freally` is not this project's
repository, and `freally-x86_64-linux` is an asset no release has ever
produced — the Linux bundles are .deb, .rpm and .AppImage. Anyone who
followed the Phase 40 offload wizard and deployed the result got a 404
from `curl -f` and a VM that never installed anything.

Now pulls the AppImage, the only Linux artifact that is a single
executable file, from the real repository. Its name embeds the version
twice (`productName` carries the `v` prefix and Tauri appends its own
version field), so the tag and the bare version are both interpolated.

`APPIMAGE_EXTRACT_AND_RUN=1` is set because an AppImage mounts itself
through FUSE by default and a minimal cloud image has no libfuse2;
that variable makes the runtime unpack to a temp dir instead, needing
no kernel module and no extra package.

(the rest: `git show a1ea6cf7`)

### fix(ci): strike Azure from the apt MIRRORLIST, not sources.list

`62430a65`, 2026-08-19

The previous attempt edited /etc/apt/sources.list and sources.list.d.
That was a no-op: GitHub's ubuntu runners resolve apt through
`mirror+file:/etc/apt/apt-mirrors.txt`, and the Azure URL lives only in
that mirrorlist.

The job log settles what actually happened:

  Get:1 file:/etc/apt/apt-mirrors.txt Mirrorlist [144 B]
  Ign:  http://azure.archive.ubuntu.com/ubuntu noble InRelease
  Hit:  https://archive.ubuntu.com/ubuntu      noble InRelease

`apt-get update` succeeded in ~40 s by falling back on its own. The
hour went to `apt-get install`, where the mirrorlist makes apt try Azure
first for every one of the hundreds of packages libwebkit2gtk-4.1-dev
pulls in, paying a timeout on each. A dead mirror in a mirrorlist is not
skipped, it is retried — per package.

So the fix deletes the Azure line from the mirrorlist, guards against
leaving it empty, and prints the result. That last part is the actual
lesson: two fixes here were guesses that one echoed line would have
disproved in seconds.

No shipped code changes.

### fix(ci): stop trusting a single Ubuntu mirror

`d104a140`, 2026-08-19

`azure.archive.ubuntu.com` — the mirror GitHub's runner images list
first — went dark this afternoon. Because "Install Linux Tauri
prerequisites" runs before the toolchain, the outage burned an entire
60-minute release job without compiling a line, and v0.22.0 published
with no deb/rpm/AppImage and no updater manifest. It looked like a slow
build; it was apt retrying against a dead host.

The canonical archive was healthy throughout — the same job pulled from
`archive.ubuntu.com` successfully in the same breath — so this repoints
apt there instead. Both layouts are handled: legacy `sources.list`
(22.04) and deb822 `ubuntu.sources` (24.04).

Retries are now bounded (`Acquire::Retries=2`, `Timeout=15`, three
attempts). Unbounded retries against a dead mirror are what turned a
fast, legible failure into an hour-long hang — the point is not to
retry harder but to fail readably when a mirror is genuinely gone.

Applied to both workflows; ci.yml has two such steps. No shipped code
changes.

### fix(release): raise the build timeout past what Build 4 needs

`75189d35`, 2026-08-19

The v0.22.0 attempt published without any Linux artifacts. macOS
finished in 17-20 min and Windows in 26, but ubuntu-latest ran 60m25s
against a 60-minute cap and was killed — so deb/rpm/AppImage never
uploaded and "Publish updater manifest" was skipped, leaving auto-update
broken on every platform.

The Linux leg alone pays for the apt webkit2gtk toolchain on top of a
release-profile build, and Phases 51-53 added ~40 crates to a profile
with `lto = "fat"` + `codegen-units = 1`, where link time scales badly
with crate count.

Retrying would not have helped: a timed-out job never saves its
`Swatinem/rust-cache` entry, so a re-run starts cold and hits the same
wall. 120 leaves ~2x headroom over the observed 60m25s.

### fix(supply-chain): re-vet after the wasmtime 47 bump

`a0aa8265`, 2026-08-18

My own regression from a85d7ee: I re-ran `cargo deny` and `cargo audit`
after bumping wasmtime but not `cargo vet`, and the bump swapped in 37
crate versions whose exemptions were still pinned to the 44.x /
cranelift-0.131 set. CI caught it — 37 unvetted dependencies.

`cargo vet regenerate exemptions` refreshes imports.lock as well, and
the Bytecode Alliance audits its own crates, so the new versions come
back **audited** rather than blanket-exempted: fully-audited moves
217 -> 223 and exemptions drop 772 -> 765. The config diff is six stale
exemptions removed (now covered upstream) and two version pins
corrected to match the lockfile.

Green: vet succeeds (223 audited / 91 partial / 765 exempt), cargo deny
all four sections ok, phase_17b parity 5/5.

### fix: clear RUSTSEC-2026-0222 via wasmtime 47, deflake the volume watcher

`a85d7eed`, 2026-08-18

wasmtime 44 -> 47.0.3 with **zero code changes** — all 12 plugin
sandbox tests pass untouched. That removes the last documented
advisory exception, so RUSTSEC-2026-0222 comes out of all three ignore
lists together (deny.toml, ci.yml, scripts/ci-local.mjs), which
`phase_17b_supply_chain` asserts must stay in step and which ci-local
had silently drifted from once before.

Verified without the ignore: `cargo audit` exits 0, `cargo deny check`
reports advisories/bans/licenses/sources all ok, and the parity smoke
passes 5/5. ci.yml and ci-local.mjs now carry an identical 29-id list.

(the rest: `git show a85d7eed`)

### fix(e2e): unstick 50 specs — 15 passing becomes 65, 0 failing

`b9ed9c08`, 2026-08-18

The suite was reporting 15 passed / 52 skipped and was being read as
"0 failed". A real run had 50 failures underneath, from three causes,
none of which was the suite's own logic.

1. The hand-assembled browser dir at PLAYWRIGHT_BROWSERS_PATH only ever
   got the two chromium packages. `video: "retain-on-failure"` starts a
   recording for every test, so every single test errored at context
   close on a missing ffmpeg. (Environment, no code change — the
   extracted binary was also 31 KB short and had to be replaced.)

2. Build 3 added commands to the boot and settings-open paths that the
   mock never learned: portable_status, autostart_status, tasks_list,
   queue_list, queue_get_pinned, current_shape_rate,
   active_cloud_transfer_count, mobile_onboarding_qr. The shim answers
   an unregistered command with `undefined`, so the Settings modal sat
   at "Loading settings…" forever and the Footer threw on
   `$tasks.filter`.

(the rest: `git show b9ed9c08`)

### fix(ci): unbreak the Linux/macOS clippy legs, clear cargo-vet

`69ca221d`, 2026-08-18

Three fixes, all surfaced by the first CI run that got past checkout.

clippy -D warnings failed identically on ubuntu and macos with two
dead-code errors in freally-platform. Both are cfg gates that were
wider than every call site:

  * `windows_task_name` had no gate at all but is only ever called
    from `windows_impl`.
  * `os_tool_pub` was `cfg(any(windows, unix))`, and its one caller is
    autostart's `#[cfg(target_os = "windows")] mod windows_impl`.

Neither could be seen from the Windows box, which is exactly the leg
the closeout notes warned had never been proven.

cargo vet failed on an unvetted `webbrowser:1.2.4`: the dependency was
bumped but its exemption still pinned 1.2.1. Vet now passes clean —
217 fully audited, 90 partially, 772 exempted.

Also adds the release-gate vet job that `ci.yml:142-145` already
claimed existed ("Enforced on tagged releases via release.yml") but
which release.yml never had, and makes `build` depend on it so an
un-vetted dependency cannot reach an artifact.

### fix(ci): vendor freally-central in-tree — its repo no longer exists

`45689e67`, 2026-08-18

Every CI job that checked out submodules died at `actions/checkout`:

    remote: Repository not found.
    fatal: clone of '.../MikesRuthless12/freally-central' failed

The upstream repo is gone from the account, so the gitlink at 97b4a66
was unresolvable. That took out all six clippy-test / tauri-build legs
plus the Pages deploy before a line compiled — CI has been red on this
since 1e61abf (2026-08-01), and it is not optional: the frontend imports
the panel and its 18 locales straight out of vendor/freally-central.

Commits the submodule's 193 tracked files at 97b4a66 directly into the
superproject and drops .gitmodules and the three `submodules: recursive`
checkout blocks. The submodule's own history survives untouched in
.git/modules/vendor/freally-central — the only copy left anywhere.

Also pins cargo-vet to 0.10.2 in CI. install-action resolves `@latest`
to 0.10.0, which cannot parse the `trusted-publisher` keys in
supply-chain/imports.lock and exits 255 on a toml parse error; 0.10.2 is
what generated the file locally.

### fix: Build 3 closeout — 15 handoff defects, review findings, CI speed

`fea03f1d`, 2026-08-18

Lands the fifteen defects a post-merge review found in Build 3, plus
everything a /code-review + /security-review pass turned up on top of
them. Local CI is green end to end.

Data loss (FFM-M23 source-stability guard). The guard detected a source
being rewritten mid-copy correctly and then acted on it in none of its
policies. Under the default Warn it returned plain success, so move_file
unlinked the source it had just failed to copy faithfully. The verdict
now travels out in CopyReport::source_changed, and move_file/move_tree
refuse to unlink when it is set. Recopy detaches the journal so the
retry cannot short-circuit to "already complete" without reopening the
source. Fail routes through finalize_error so the torn destination is
removed and a Failed event is delivered. SourceStamp::of takes
follow_symlinks so the guard fingerprints the file the copy actually
reads.

(the rest: `git show fea03f1d`)

## 2026-07

### fix(ci-local): drop the invalid --all-features flag from cargo-deny

`abedd123`, 2026-07-26

`cargo deny check` has no `--all-features` option, so the local advisory
step died with a usage error before it checked anything:

    error: unexpected argument '--all-features' found

It failed in ~0.1 s and reported FAIL regardless of the real dependency
state, which means this gate has never actually told the truth about this
repo's advisories, licences or bans — it just reported red.

Found while bumping the Rust toolchain across the suite. The same bug was
in Freally AV and Freally Sourcerer (these scripts were copied between
repos); both are fixed. In Sourcerer, running the gate for real immediately
surfaced a genuine finding the broken flag had been masking — a yanked
`aes 0.9.0` — so it is worth re-running here and acting on whatever it
reports.

CI is unaffected: it runs cargo-deny through EmbarkStudios/cargo-deny-action,
which never saw this flag. Local-only divergence.

### fix: Build 2 — 15 correctness bugs found by the xhigh code review

`5e2e9679`, 2026-07-25

All 15 were independently verified by the review's verify pass. Two are
silent-data-loss shaped and are the reason this landed before the
release rather than after.

salvage (FFM-M15):
- Nothing checked `dst != src`. A fresh run truncates the destination
  BEFORE reading the source, so salvaging a file onto itself zeroed the
  only copy on the dying media — and every later read then succeeded
  against those zeros, so it reported a clean, complete recovery of the
  file it had just erased. Refused up front, comparing canonicalized
  paths so an indirect route to the same file is caught too.
- The resume guard matched a prior manifest on byte size alone while
  ignoring the source/destination it already stores, so a second disc
  of identical length re-read only the first run's gap ranges and
  produced a silently spliced image certified byte-complete.
- `record_finish` hard-coded files_ok = 1 next to files_failed = 1, so
  a gapped one-file salvage claimed the same file both succeeded and
  failed — and the FFM-M10 certificate printed that to a client.

(the rest: `git show 5e2e9679`)

### fix(deny): pin freally-shellext dep version so cargo-deny bans passes

`1733c689`, 2026-07-20

The FFM-M01 shellext dependency was added path-only; cargo-deny's `bans`
check flags a version-less path dep as a wildcard and fails (blocking CI).
Add `version = "0.20"` to match every other internal-crate dependency.

### Fix flatpak app-id filename + stale doc product-name refs

`330b0d9c`, 2026-07-01

- packaging/linux/flatpak com.freally.desktop.yml -> com.freally.filemanager.yml
  so the flatpak app-id files match the bundle identifier (phase_16_package test).
- Filesystem-wide fix of 'Copy That 2026' / copythat refs in gitignored local docs
  the git-based rebrand sweep had skipped, plus the dangling 'Freally File Manager
  2026' artifact.

### fix(release): make the tauri bundle work (default-run + probe as example)

`64f79ff5`, 2026-07-01

Two multi-binary bundling failures surfaced now that the release cuts the first
build since the ct_elevate_probe [[bin]] was added post-v0.19.84:

- Without default-run the tauri v2 bundler picked ct_elevate_probe as the app
  binary and failed to rename it. Pinned `default-run = "copythat-ui"`.
- The bundler then still enumerated ct_elevate_probe as a bin target (ignoring
  its required-features gate) and failed getting its size. Moved the manual UAC
  probe harness from a [[bin]] to an [[example]] so it is no longer a bin target
  the bundler packages; it still builds via `cargo build -p copythat-ui
  --example ct_elevate_probe --features elevate-probe` (docs/MANUAL-UAC-TEST.md
  updated).

Confirmed locally: `tauri build --bundles nsis` now produces
"Freally File Manager v0.19.85_0.19.85_x64-setup.exe"; the only remaining local
error is updater signing, which needs the CI-only TAURI_SIGNING_PRIVATE_KEY.

### fix(release): set mainBinaryName so the tauri bundler finds the app binary

`e2b88909`, 2026-07-01

The copythat-ui crate gained a second binary (ct_elevate_probe, the Phase 17d UAC
probe) after v0.19.84, making it a multi-binary crate. tauri v2 needs
`mainBinaryName` to know which binary is the app when bundling — without it,
`tauri build --no-bundle` (what CI runs) still compiles, but the release bundle
step fails with `failed to bundle project 'No such file or directory'` on every
target because the bundler can't resolve the main binary. Pin it to `copythat-ui`.

### fix(clippy): sort_by_key(Reverse) in Repository::sources for rust 1.96

`315a1ce3`, 2026-07-01

CI's stable toolchain rolled to rust 1.96, whose unnecessary_sort_by lint now
flags the descending sort_by in Repository::sources() under -D warnings (the
local clippy that gated the prior commit was on 1.94, which did not). The
sort_by_key(Reverse(..)) form is behavior-identical and unblocks the clippy+test
CI job on all three OS.

### Phase 49h-50i + code-review fixes: backup engine, exporters, backend, replication, keys

`56f8ccd5`, 2026-07-01

Ships the Kopia-class backup + interop expansion on copythat-chunk::Repository
and the Library UI, all reviewed and validated:

  49h chunk compression (zstd) . 49i GC/compaction maintenance . 49j task &
  progress center . 49k repository setup/connect wizard . 49l sources dashboard .
  49m mount a snapshot as a filesystem . 49n verify + repair . 49o snapshot diff .
  49p pin/label/protect . 49q notifications . 49r statistics & reports .
  50e export to restic/Borg/Kopia . 50f cdr-py reference reader + CDR-0
  conformance corpus . 50g BlobBackend storage abstraction . 50h repository
  replication (dedup-aware sync-to) . 50i multi-slot key management + recovery key.

Fixes all 15 findings from a max-effort multi-agent code review; a parallel
security review came back clean:

(the rest: `git show 56f8ccd5`)

## 2026-06

### fix(phase-50): address Borg + Kopia code-review findings

`b7dbe84d`, 2026-06-30

/code-review (high) on the new Borg + Kopia importers + /security-review
(clean, no >=8). Fixes:

Borg (migrate/borg.rs):
- Stream chunks on demand: scan_segments records each chunk's LOCATION
  (segment + offset + len) and read_chunk seeks/reads per blob, instead of
  loading every chunk's bytes into a HashMap (was OOM on real multi-GB
  repos; now memory-bounded like restic).
- Bound the hand-rolled msgpack recursion (MAX_MP_DEPTH) — it runs on the
  UNAUTHENTICATED config key blob, so a deeply-nested blob could overflow
  the stack pre-passphrase-check.
- Parse PUT2 (tag 3) segment entries correctly (skip the 8-byte xxh64
  before the key) rather than assuming the PUT layout.

Kopia (migrate/kopia.rs):
- Byte-safe hex/salt slicing (no &str char-boundary panic on multibyte
  ids) + checked v2-index offset arithmetic [security-review hardening].
- Error on an out-of-range index formatID instead of silently treating
  the content as uncompressed (silent corruption).
- Also scan the legacy non-epoch `n...` index layout.
- Dedup manifest entries by parsed timestamp, not string compare (mixed
  RFC3339 fractional precision misorders).

(the rest: `git show b7dbe84d`)

### fix(phase-49,50): address code-review + security-review findings

`4b360559`, 2026-06-29

Code review (10 verified findings) + security review (clean, no >=8) on
b7cd5a3..HEAD. Fixes:

(the rest: `git show 4b360559`)

### style(phase-49,50): rustfmt + clippy doc-continuation fix

`9565b6ea`, 2026-06-29

- `cargo fmt --all` normalization of state.rs (phase 49) + migrate.rs.
- migrate.rs: flatten a nested doc list to prose to satisfy
  clippy::doc_lazy_continuation under -D warnings.

Validation green: fmt --check · clippy --workspace --all-targets
-D warnings · cargo test -p copythat-chunk -p copythat-cli · i18n-lint
(18 locales / 921 keys) · cargo-deny · svelte-check 0/0.

### fix(provenance): silence --all-features clippy (conditional import + ? operator)

`1f343693`, 2026-06-29

Two pre-existing clippy warnings that only surface under `--features tsa`
(CI runs clippy without --all-features, so they never blocked it; a local
stable-1.94 --all-features run flags them):
- sink.rs: `ProvenanceErrorKind` is only used by the cfg(not(tsa)) stub
  `request_timestamp` + its test, so make that import cfg(not(tsa)) and
  full-path the doc link so it still resolves under tsa.
- verify.rs: rewrite the let-else-return-None as the `?` operator.

clippy -p copythat-provenance --all-targets [--all-features] -- -D warnings:
clean both ways.

### fix(phase-48): give the OTel reqwest exporter a rustls crypto provider

`9c59c6c6`, 2026-06-29

The OTLP/HTTP exporter's reqwest 0.13 client panicked "No provider set" under
the workspace feature union — `cargo test -p` and clippy passed, but
`cargo test --workspace` (and a real `copythat serve --otel-endpoint`) hit it:
the unified reqwest 0.13 had `__rustls` on with no crypto provider. Add otlp's
`reqwest-rustls` feature alongside `reqwest-client`. Both are required:
`reqwest-client` registers reqwest as the exporter's HTTP client (alone it
panics for lack of a provider); `reqwest-rustls` pulls reqwest's `default-tls`
= rustls + the in-tree aws-lc-rs provider (alone it wires no client ->
"no http client specified"). No new crates (aws-lc-rs already resolved).

Validated: otel tests pass under `cargo test --workspace` (the reproducing
context) + Docker Linux; cargo-deny clean.

### fix(phase-48): scheme-aware `copythat serve` banner

`170ad198`, 2026-06-29

`copythat serve --sftp` printed an `http://` URL with a `/metrics` hint;
print `sftp://<addr>` (no metrics) for SFTP, `http://` + metrics otherwise.

### fix(phase-47/48): resolve code-review + security-review findings

`6d92ffff`, 2026-06-28

Code-review (10 confirmed):
- webhook: a transport error now reports host + category only — the full
  URL (the secret token lives in its path) no longer reaches the error/log.
- http: RAII ActiveGuard so the `active_jobs` gauge can't leak when a
  request future is dropped (client disconnect); a CountingBody tallies the
  bytes actually streamed, so chunked PUTs are counted (not just
  Content-Length).
- http/lib: S3 + SFTP are rejected with NotImplemented rather than
  advertised but silently served as WebDAV; only WebDAV + plain HTTP serve.
- lib: AuthMode gets a redacting Debug (token/password never print); the
  dead `secrecy` dependency is dropped; `ct_eq` now uses the workspace's
  shared `subtle::ConstantTimeEq`.
- platform/disk (Linux): decode `/proc/self/mountinfo` octal escapes so a
  mount point containing a space still matches; `whole_disk` handles
  nvme/mmcblk/loop `pN` partitions and stays idempotent on whole-disk names.
- diag_sampler: tick the disk sampler even while idle so the rate-counter
  baseline doesn't go stale; attribute per-volume disk busy% only when a
  single job runs (otherwise the global throughput and one job's disk
  readings refer to different …

(the rest: `git show 6d92ffff`)

### fix(phase-47): register diag-aria/diag-tooltip placeables in the i18n substitution test

`183e725c`, 2026-06-28

The Phase 47 bottleneck-badge keys introduced `{ $cause }` / `{ $rate }`
placeables; phase_11c_substitute's round-trip leaves any placeable without
a canned arg unresolved and fails on all platforms. Add cause/rate args for
the two new keys. (A full `cargo test --workspace` would have caught this
before the push.)

### fix(phase-31b): make non-Windows presence probes unit structs (CI E0423)

`f489940b`, 2026-06-28

The non-Windows RealPresentationProbe / RealFullscreenProbe were `type`
aliases to the stub, but ProbeSet::production() uses them as values
(`Arc::new(RealPresentationProbe)`). A type alias names only a type, so
Linux + macOS failed to compile with `error[E0423]: expected value, found
type alias` (CI run 28338081490; Windows passed — it has real unit
structs). Define them as unit structs that delegate to the stub, mirroring
RealThermalProbe / RealNetworkProbe so they're usable as value
constructors uniformly across targets. (Latent in the original macOS
aliasing; never CI'd until the push.)

Note: the non-Windows path can't be compiled on this Windows box (no Linux
C cross-compiler for the dep build scripts), so this is CI-validated.

Phase: 31b

### fix(phase-48): drop dead ServerHandle shape-check in serve()

`709a9272`, 2026-06-28

Code-review finding #8: serve() constructed `let _ = ServerHandle { config };`
purely as a "shape check" then immediately dropped it — dead code
(.claude/CLAUDE.md §2 Simplicity First). Return the NotImplemented error
directly; `config` is still read for the protocol. clippy::needless_pass_by_value
is not enabled (workspace lints = clippy::all only), so the by-value param stands.

Smoke-Test: cargo test -p copythat-server (phase_48 smoke 5/5) + clippy -D warnings -- PASS.

Phase: 48

### fix(phase-31b): drop the cap power-rule option; add server error locale keys

`e78d0d9d`, 2026-06-28

Code-review fixes (findings #2/#9):

- #2 (Mike's directive "do not do a cap"): the cap option hardcoded a
  10 MB/s rate, exposed no UI input, and clobbered any configured value
  on reselect. Remove "cap"/"capPercent" from the Power Settings selects,
  the PowerRuleDto/ThermalRuleDto unions, and the two cap locale keys.
  Flip the thermal default CapPercent(50) -> Pause (so the default has a
  matching UI option; protective — pause copies while thermal-throttling).
  The settings + IPC enums keep their Cap variants for settings.toml
  back-compat and the engine retains its Cap/PowerAction throttling
  capability; only the UI no longer offers cap.
- #9 localized_key: ServerError::localized_key returned
  err-server-not-implemented / err-webhook-not-implemented, present in no
  locale. Add both to all 18 locales with native translations (net key
  count unchanged: -2 cap keys, +2 error keys = 859 each).

Smoke-Test: pnpm check (0 errors) + pnpm build + cargo test -p copythat-settings + xtask i18n-lint (18 locales, 859 keys) -- all PASS.

Phase: 31b

### fix(phase-31b): defer Linux/macOS presence probes to stub; split Windows presentation vs fullscreen

`23ea8b99`, 2026-06-28

Code-review fixes (findings #1/#3/#4/#5/#7/#10):

- #1 Linux nested-runtime panic: the GNOME IsInhibited zbus *blocking*
  call ran inside the tokio poller task (bus::sample), panicking
  ("cannot start a runtime from within a runtime") and taking the whole
  poller down — disabling ALL power throttling on Linux. Remove the DBus
  probe; Linux/macOS/other now defer presentation+fullscreen to the stub
  via a single cfg(not(windows)) alias, mirroring macOS. Battery +
  thermal keep working on Linux now (the poller no longer panics).
- #4 pause-on-video, #5 fullscreen/presentation conflation, #7 two DBus
  connections per 5s tick: all resolved by the deferral above.
- #3 Windows: is_in_presentation_mode() now matches ONLY
  QUNS_PRESENTATION_MODE (slideshow / focus-assist), not
  QUNS_RUNNING_D3D_FULL_SCREEN, so a fullscreen game/video trips the
  fullscreen rule (default Continue), not presentation (default Pause).
- #10 trim the StubNetworkProbe doc noise.
- Drop the now-unused zbus dep from copythat-power; update the phase_31b
  smoke (Linux path is the stub now). Non-blocking Linux probe = 31c.

(the rest: `git show 23ea8b99`)

### fix(xtask): register copythat-diag + copythat-server in WORKSPACE_CRATES

`644bc8dc`, 2026-06-28

The phase-47/48 scaffolds added crates/copythat-diag + crates/copythat-server
to Cargo.toml [workspace] members but not to the WORKSPACE_CRATES tripwire
const in xtask/src/qa.rs, so qa::tests::workspace_crates_match_cargo_toml
failed under `cargo test --workspace` (CI) while `cargo check --workspace`
(what the scaffolds ran) never executes it. Add both names + sync the
Cargo.lock package entries for the two new members.

- xtask/src/qa.rs: WORKSPACE_CRATES += copythat-diag, copythat-server
- Cargo.lock: copythat-diag + copythat-server entries

Smoke-Test: cargo test -p xtask -- PASS (25/25, incl. workspace_crates_match_cargo_toml); cargo fmt --all --check clean.

Phase: 47

### fix(phase-17d): keep the unix elevation socket path under macOS SUN_LEN

`00afcee7`, 2026-06-28

The non-elevated handshake smoke failed on the macOS CI runner with
"path must be shorter than SUN_LEN": macOS $TMPDIR is a long
/var/folders/... path, so a socket under tempfile::tempdir() (test) or
the $XDG_RUNTIME_DIR-fallback std::env::temp_dir() (production elevate.rs)
plus the 64-hex basename overflows the ~104-byte sun_path. (Linux passed
because $TMPDIR is /tmp.) The production path was worse — its dir name
embedded the 80-char socket name, overflowing on Linux too (never hit in
CI since the elevated path is manual-UAC only).

Bind under a short base instead: $XDG_RUNTIME_DIR when set (already a
0700 per-user dir on Linux) else /tmp (short on both OSes), with NO
intermediate dir. The 64-hex random basename is the moat (an attacker
can't discover the path to race the listener, and a winning race yields
no privilege — the racer can't perform the elevated copy); the socket
node is tightened to 0600. This drops the prior 0700 private subdir
(couldn't fit the macOS limit) for the random-name + 0600 model; the
earlier /security-review's model already tolerated same-user processes.

(the rest: `git show 00afcee7`)

### fix(ci): de-flake volume_watch arrival test (bounded wait, not fixed sleep)

`35ba1110`, 2026-06-28

`detects_arrival_then_departure` used fixed 120ms sleeps against a 20ms
poll, and a contended macOS runner starved the watcher thread past that
window → intermittent "no Arrival event observed: []" reds (it passed on
the immediately-prior commit with identical code). Replace the fixed
sleeps with a bounded poll (up to ~5s) that waits for the Arrival, then
the Departure, and raise max_run_time to 15s to cover the worst case.
Normal runs still finish in ~0.1s (events fire in ~40ms).

- crates/copythat-cli/src/volume_watch.rs

Smoke-Test: cargo test -p copythat-cli --lib volume_watch -- PASS (4/4); fmt + clippy clean.

### fix(ci): make phase_07b Invoke test path-compare host-stable

`9635f6cb`, 2026-06-28

collect_paths_extracts_filesystem_path_from_a_real_shell_item_array
failed on the windows-latest runner: tempfile's path carried an 8.3
short component (RUNNER~1) while the shell's SIGDN_FILESYSPATH returned
the long form (runneradmin), so the lowercased-string compare differed.
Canonicalize both sides instead (resolves 8.3 short names + casing) so
the check is stable across hosts. Passes locally before and after.

- tests/smoke/phase_07b_shellext_invoke.rs: canonicalize both paths

### fix(ci): re-pin phase_16 updater pubkey to the regenerated key

`8f403775`, 2026-06-28

`tauri_conf_uses_ad_hoc_codesign` pinned the old minisign pubkey
(keyid 590185311DBC5E0). Commit 083530d regenerated the updater
keypair and updated apps/copythat-ui/src-tauri/tauri.conf.json to the
new key (keyid C05A1979353327ED) but left the test's pinned constant on
the old value, so `cargo test` failed on every OS and main went red.
Re-align the pin to the current configured pubkey, restoring the
guard's purpose (catch a stray pubkey edit / placeholder regression).

- tests/smoke/phase_16_package.rs: UPDATER_PUBKEY -> current key

Smoke-Test: cargo test -p copythat-ui --test phase_16_package -- PASS (7/7).

### fix(release): per-arch macOS updater bundle + generate latest.json from signed assets

`0f92cf6f`, 2026-06-27

Two fixes so the signed auto-updater actually works end-to-end:

1. Both mac legs emitted an arch-agnostic *.app.tar.gz (the updater artifact), colliding on upload so only one arch survived. Rename each to include the runner label (macos-aarch64 / macos-x86_64) so both arches' updater bundles + sigs are preserved.

2. tauri build emits the bundle + a detached .sig but NOT a latest.json (only tauri-action does), so the manifest job had nothing to merge and failed. Rewrite it to GENERATE latest.json from the signed assets already on the release: pull every .sig, pick each platform's updater artifact (windows nsis setup.exe / linux AppImage / per-arch macos app.tar.gz), read its signature, and record the real download URL. Generator logic validated locally against the live release (windows+linux resolve correctly).

Also drop the bare *.tar.gz from the Linux collect glob so the .deb internals (control.tar.gz/data.tar.gz) stop landing on the release.

### fix(release): collect bundles from workspace-root target/, not src-tauri/target/

`cc58bffb`, 2026-06-27

The build legs succeeded and SIGNED correctly, but every Collect step searched apps/copythat-ui/src-tauri/target/<triple>/release/bundle and found nothing -> 'Pattern release-staging/* does not match any files', so the release published 0 assets. CopyThat is a Cargo workspace, so the Tauri app's bundles land in the workspace-root target/<triple>/release/bundle. Point all three Collect steps there.

### fix(release): regenerate updater signing keypair, update pubkey

`083530db`, 2026-06-27

The TAURI_SIGNING_PRIVATE_KEY secret was malformed (started with '-', not valid base64), failing the v0.19.84 release build at the signing step: 'failed to decode base64 secret key: Invalid symbol 45, offset 0'. Generated a fresh free ed25519/minisign keypair, updated both repo secrets, and point tauri.conf.json updater.pubkey at the new public key. Safe for a first release - no installed clients depend on the old key.

### fix(watch): suppress *.tmp leak in FSEvents Any/Other rename branch (macOS)

`ca1ba08b`, 2026-06-26

phase_26_atomic_save_collapses_to_modified leaked Modified(save-N.tmp) on macOS: the RenameMode::Other|Any branch (FSEvents uses it for ambiguous single-path renames) pushed Modified for every path checking only is_dropped, never KnownTemp. Linux uses RenameMode::Both and Windows From/To, so only macOS hit it. Route KnownTemp paths through note_temp_removed (suppress + record for split-rename pairing) and try_claim_create the canonical target, mirroring the dedicated branches. Local: fmt + clippy -D warnings clean, cargo test -p copythat-watch green.

### fix(mount,watch): cross-OS job label + suppress *.tmp leaks in rescan

`c4ae8c44`, 2026-06-26

Two cross-OS test divergences --no-fail-fast surfaced on unix/macOS: (1) mount job_label_from_summary used Path::file_name(), which on a unix host doesn't split Windows-style C:\dst\archive history paths -> mislabeled by-date/by-job-id nodes; split on both separators like escape_path. Fixes build_from_rows_emits_three_views + phase_33_mount case1 on unix. (2) the macOS FSEvents directory-coalesce / overflow rescan pushed Modified for every child without the KnownTemp filter the per-event Modify handler applies -> leaked Modified(*.tmp) atomic-save staging events; apply the same suppression in both rescan paths. Fixes phase_26_atomic_save_collapses_to_modified on macOS. Local: fmt + clippy -D warnings clean, cargo test -p copythat-mount green.

### ci: fix macOS phase_17c dst placeholder assertion + free ubuntu disk

`a5d86975`, 2026-06-26

Two newly-surfaced CI reds (were masked behind the now-fixed cross-OS clippy): (1) macOS - copy_file leaves an empty dst placeholder when the O_NOFOLLOW source open fails (Linux leaves none); the ELOOP protection works + zero bytes are copied, so assert no-bytes-written on both OSes and keep the strict no-placeholder check Linux-only. (2) ubuntu - clippy+test debug compiles exhaust runner disk (os error 28); free ~25GB of unused preinstalled SDKs before building.

### ci: fix phase_31b_real_probes compile on Linux/macOS clippy

`4f999104`, 2026-06-26

The phase_31b smoke (registered under copythat-power) only compiled on
Windows; the Linux/macOS clippy jobs hit hard compile errors that were
masked behind the now-fixed apfs/phase_17c lints:

- E0433: `copythat_platform::presence::*` was called unconditionally,
  but `copythat-platform` is a `cfg(target_os = "windows")`-only dep of
  copythat-power, so the path is unresolved on Linux/macOS. Gate the
  direct platform calls to Windows; on other hosts exercise the same
  callable surface through the public `Real*Probe` trait methods.
- E0423 (macOS): `Box::new(RealPresentationProbe)` /
  `RealFullscreenProbe` — on macOS/other these names are type aliases
  to the stub unit structs, which can't be used as value literals.
  Construct the trait objects through small cfg-selected helpers that
  name the concrete unit struct in scope on the host (Real* on
  win/linux, Stub* on mac/other). Imports are cfg-split to match, so
  `-D warnings` stays clean (no unused imports/functions) on every OS.

No production code changed; test names and intent preserved. Verified
locally on Windows: clippy -D warnings clean + all 4 tests pass.

### ci: fix clippy -D warnings + cargo-vet parse error (free/local)

`1a07a526`, 2026-06-26

clippy (copythat-platform):
- topology.rs: move `PathBuf` import into the cfg(windows) `win_probe`
  fn (its only use); drops the unused-import warning on Linux/macOS.
- reflink_path.rs: gate the test-only `should_warn` helper with
  `#[cfg(test)]` (production `check_once` inlines the same condition),
  fixing the dead_code warning in the non-test Linux lib build.

cargo-vet:
- audits.toml now has the required `[audits]` table (was comments
  only -> "missing field `audits`" parse error).
- Regenerated the exemption backlog (`cargo vet regenerate
  exemptions`) + imports.lock cache so `cargo vet --locked` passes
  for free/local (no paid imports, no new audits). Files are in
  cargo-vet canonical format (its formatter rejects extra comments).

Validated locally: `cargo clippy --workspace --all-targets -- -D
warnings`, `cargo fmt --all -- --check`, and `cargo vet --locked`
all pass.

### i18n: regenerate 17 locales via Claude + native-name picker; also includes pre-existing CI fixes (nix/forbid-unsafe, clippy, perceptual/power, smoke-test guards)

`898adcc8`, 2026-06-21

### fix(ci): clippy needless_range_loop + derivable_impls + yanked aes->0.9.1

`32405d65`, 2026-06-21

Locally validated: cargo clippy --workspace --all-targets -D warnings = clean,
cargo deny check = advisories/bans/licenses/sources ok, cargo test = all pass except
a locale key-parity smoke test failing on in-progress (uncommitted) localization WIP,
which is unrelated to these changes and not included here.

### fix(ci): update russh->0.60.3 (RUSTSEC-2026-0154/CryptoVec) + ignore unmaintained proc-macro-error2 (RUSTSEC-2026-0173)

`85265f95`, 2026-06-21

russh-cryptovec vulns are fixed in russh 0.60.3 (keeps the SFTP feature, no removal).
proc-macro-error2 is unmaintained with no safe upgrade (transitive: age -> i18n-embed-fl,
build-time proc-macro) -> documented ignore in deny.toml + the lockstepped cargo-audit
--ignore list in ci.yml.

### fix(ci): add libc dep to copythat-core (E0433) + rustfmt drift

`764bcf57`, 2026-06-21

copythat-core/src/engine.rs uses libc::posix_fadvise in the Linux paranoid-verify
path but the crate didn't declare libc -> E0433 broke clippy/tauri/i18n/test on unix.
Declared under [target.'cfg(unix)'.dependencies] like the sibling crates. Also ran
cargo fmt --all to clear the rustfmt CI drift.

## 2026-04

### fix(phase-47): revert size-thresholded hybrid for 24H2+ ReFS reflink

`0a4900fd`, 2026-04-30

Tried routing small files (< 1 GiB) on 24H2+ ReFS through CopyFileExW
on the hypothesis that the explicit FSCTL had per-call overhead that
hurt at small sizes. Bench falsified that:

  Dev Drive cold MiB/s — explicit-reflink (v1) vs hybrid (v2):
    256 MB:    12 190  →   9 846  (-19%)
    512 MB:    19 692  →  16 516  (-16%)
    mixed-100: 12 020  →   9 712  (-19%)
    10 GB:     68 267  →  66 064  (no change, both >1 GiB)

The reflink-copy crate's call path is genuinely simpler and faster
than CopyFileExW for small files too — it skips the attribute
probe (`attrs::probe`), event-channel spawn (`emit_started`), and
progress callback machinery (CallbackCtx + polling task) that the
windows.rs CopyFileExW wrapper carries. So always-explicit-reflink
on ReFS is the right routing for both small and large files.

The 10 GB Dev Drive WARM regression (44 ms via CopyFileExW's in-
cache fast path → 163 ms via explicit FSCTL's fixed overhead)
remains the one acknowledged trade-off; cold dominates real
workflows so this is still net positive.

### fix(phase-46): revert NVMe-specific overlapped/NO_BUFFERING regressions

`b6034722`, 2026-04-30

Phase 46 routed same-volume NVMe ≥256 MiB through the hand-rolled
IOCP overlapped pipeline and dropped the NVMe NO_BUFFERING floor to
1 GiB. A head-to-head bench (KIOXIA KXG80ZNV1T02 PCIe 4.0,
elevated, same-volume C:→C:) showed this regressed CopyThat by
~63% on 256 MB / 512 MB single-file copies (Phase 43: 4064 MiB/s
tied for #1; Phase 46: 1399 MiB/s, mid-pack) — CopyFileExW's
kernel-side streaming path beats user-space IOCP for same-volume
bulk copy on NVMe.

Restored:
- topology.rs::auto_overlapped_threshold — NVMe respects the
  cross-volume gate again, matching SATA / USB / HDD.
- windows.rs::no_buffering_threshold — single Phase 43 default
  (max(free_phys_ram, 16 GiB)) for all bus types; dropped the
  NVMe-specific 1 GiB floor and the NO_BUFFERING_THRESHOLD_NVME
  const. Renamed the test from no_buffering_threshold_nvme_is_1_gib
  → no_buffering_threshold_nvme_uses_phase43_floor.

Kept Phase 46's elevated lazy-zero default (SetFileValidData when
SE_MANAGE_VOLUME_NAME is held); it contributes to warm-cache wins
on mixed-tree workloads with no measured regression.

(the rest: `git show b6034722`)

### fix(phase-45.7): post-review hardening — IPC validation, tray race, shared JobId counter

`bf4baea7`, 2026-04-30

Post-review pass over Phase 45 (fd58583..f15f1b0) addressing 14
findings from /review + /security-review (7 bugs + 7 security,
overlapping):

* IPC validation: gate queue_route_job src/dst through the standing
  Phase 17e validate_ipc_path (rejects ../traversal/NUL/U+FFFD/
  empty); harden queue_pin_destination_impl with control-char +
  length + list-cap (50) validation.

* Tray menu race: replaced index-based menu ids with content-hash
  ids. Concurrent pin removal/reorder between tray-build and click
  can no longer misroute the drop to the wrong destination.

* Shared JobId counter: AppState now constructs the registry first
  and hands its next_job_id counter to the legacy default queue via
  Queue::with_shared_counter, eliminating cross-surface JobId
  collisions ahead of Phase 45.4+ runner reconciliation.

* Empty-queue cleanup: QueueRegistry::prune_empty() API + tests for
  Phase 45.4+ to call when terminal jobs leave registry queues
  empty.

* JobDto.queue_id wiring: list_jobs now also walks state.queues and
  attributes each registry-routed job with its originating queue
  id, so they're visible under the right JobListTabs tab.

(the rest: `git show bf4baea7`)

### feat(phase-45.1): QueueRegistry backend data model + CI audit drift fix

`8844376c`, 2026-04-30

Phase 45.1 — pure Rust backend, no UI yet — for the named-queues UX
scaffold (Phase 45 ships drag-progress-merge / F2 / tray destinations
on top of this).

copythat-core::queue:
- New `QueueId(u64)` newtype next to `JobId`. `QueueId::DEFAULT` (id 0)
  is reserved for the backwards-compat default queue produced by
  `Queue::new()` so every existing single-queue caller (state.rs,
  progress_channel.rs, the Tauri command layer, the CLI smoke tests)
  keeps working without modification.
- `Queue` gains immutable `id` / `name` fields plus `with_id_name_capacity`
  and `with_shared_counter` constructors. The shared-counter form lets
  a `QueueRegistry` allocate `JobId`s from a single workspace-wide
  atomic so merged queues never collide on id.
- `Queue::absorb(other)` drains every entry from another queue and
  emits `JobRemoved` on the source + `JobAdded` on the destination.
  `Arc::ptr_eq` guard makes self-merge a no-op.

(the rest: `git show 8844376c`)

### feat(phase-44): SSD-aware whole-drive sanitize + version regression to 0.19.84

`32a7177a`, 2026-04-29

Phase 44 first cut ships the Rust API surface for honest secure
delete on flash media. Per-file overwrite is meaningless on SSDs
and CoW filesystems (Btrfs / ZFS / APFS) — the right answer is
the drive's own firmware (NVMe Sanitize Crypto Erase, OPAL Crypto
Erase, ATA Secure Erase) plus a refusal-with-explanation when
the user asks for per-file shred on CoW.

The release version regresses from 1.0.0 to 0.19.84 because the
project is not yet feature-complete (a lot more roadmap remains;
shipping at 0.x for the pre-launch window keeps semver compat
flexible). Every workspace crate, Tauri config, package.json,
locale brand string, and embedded "Copy That v..." reference is
updated.

(the rest: `git show 32a7177a`)

### fix(phase-42-43): re-review regression + 4 hardening follow-ups

`59962bb9`, 2026-04-29

Second post-review hardening pass — re-running /review and
/security-review on the prior commit (9d88cbd) surfaced one
critical regression and four lower-severity follow-ups. Security
review found no regressions; this is correctness-only.

## Critical regression (re-review C-1)

The first hardening commit lifted the versioning snapshot helper
to a single pre-dispatch call site, but lost the `FreshStart`
guard the dense-path block had. With versioning + journal both
enabled, a resumed copy snapshotted the partial dst (containing
only the prefix bytes) before appending the resume tail —
creating a phantom version row that misrepresented an in-flight
transfer as a "previous version."

Fix: replaced the single pre-dispatch call with four per-branch
sites:
  - cloud_sink: skipped (no local dst).
  - transform: fires (overwrite-from-byte-0; encrypted bytes
    replace prior plaintext).
  - sparse-aware: fires (truncate(true) before extent walk).
  - fast_copy_hook: fires (CopyFileExW / reflink overwrite).
  - dense path: fires only on FreshStart (resume reuses the
    existing prefix; no overwrite-from-byte-0 to capture).

(the rest: `git show 59962bb9`)

### fix(phase-42-43): post-review hardening pass

`60485f26`, 2026-04-29

Consolidated /review + /security-review for Phase 42 (rolling
versions + perceptual dedup) and Phase 43 (forensic chain-of-
custody). 10 findings addressed across one commit.

## Phase 42 + 43 — engine fast-path bypass (Critical)

Both phases shipped sinks that the engine fed only inside the
dense async-loop branch; every fast path (cloud_sink, transform,
sparse-aware, fast_copy_hook) silently bypassed them. Net effect:

- Versioning + fast_copy_hook = zero snapshots taken, every
  reflink/CopyFileExW overwrite destroyed prior content.
- Versioning + sparse-aware path on a sparse VM disk = zero
  snapshots.
- Provenance + fast_copy_hook = zero FileRecords in the manifest.
- Provenance + sparse path = zero FileRecords for sparse files.

Fix: lifted the snapshot helper (`maybe_snapshot_before_overwrite`)
to pre-dispatch — fires for every local-dst path before the engine
chooses a write strategy. Skipped when `cloud_sink.is_some()` (no
local dst to snapshot) or `fail_if_exists` (no overwrite happens).
Added a `force_async_loop` gate that's `verify.is_some() ||
provenance.is_some()` and forced the sparse-aware + fast_copy_hook
branches through it (mirrors the existing verify gate).

(the rest: `git show 60485f26`)

### fix(phase-38-40): post-review hardening pass

`43b9731b`, 2026-04-29

Bundle of code-review follow-ups across phases 38, 39, and 40 from a
two-agent review pass. Security-review agent found zero exploitable
vulnerabilities at >=0.8 confidence; code-review agent found real
correctness + UX bugs that this commit closes.

(the rest: `git show 43b9731b`)

### fix(phase-42): close 4 wave-1 MEDIUM deferrals - IPC DTO bridge, AuditSink::flush, FTPS CA bundle, hardlink-set hook

`bb33a11c`, 2026-04-26

Wave-2 follow-ups for the four MEDIUM items wave-1 left open:

1. IPC DTO bridge (paranoid_verify + sharing_violation knobs).
   TransferSettingsDto in apps/copythat-ui/src-tauri/src/ipc.rs now
   carries paranoid_verify (bool), sharing_violation_retries (u32),
   and sharing_violation_base_delay_ms (u64) on both legs of the
   bridge - from_settings (engine -> DTO) AND apply_to_settings
   (DTO -> engine). Snake_case JSON keys + serde defaults that
   reuse copythat_settings::defaults so older frontends silently
   inherit engine defaults.

2. AuditSink::flush() replaces the 50 ms sleep stop-gap.
   Added pub fn flush(&self) -> Result<()> on AuditSink that
   re-acquires the writer mutex (so it blocks on any in-flight
   record() critical section) then flushes the underlying file.
   Exposed AuditRegistry::flush() that delegates. The
   update_settings hot-swap site replaces std::thread::sleep with
   state.audit.flush() - correct synchronization primitive, no
   wall-clock guess required. Test added to confirm behaviour.

(the rest: `git show bb33a11c`)

### test(phase-42): panic-recovery + edge-case coverage for new unsafe paths

`53bef2aa`, 2026-04-26

Lock in the wave-1 hardening with regression tests across
copythat-platform, copythat-crypt, and copythat-audit:

(the rest: `git show 53bef2aa`)

### fix(ipc): wire Phase 42 TransferSettings fields into CopyOptions + handle ChallengeResponse variant in path-validation gate

`8070b135`, 2026-04-26

Two integration follow-ups from the fix-swarm cherry-picks:

1. apply_options now wires settings.transfer.{paranoid_verify,
   sharing_violation_retries, sharing_violation_base_delay_ms} into
   the engine's CopyOptions. Agent #3 added these fields to
   TransferSettings but worked from a worktree base that didn't
   yet have the matching CopyOptions fields and didn't update the
   conversion site; this patches that gap.

2. preflight_validate_command_paths exhaustive match now handles
   RemoteCommand::ChallengeResponse (added by agent #7 for the
   pairing replay-protection handshake). It carries an HMAC-hex
   string + counter — no paths to validate, falls through Ok(())
   with the other no-path variants.

### fix(phase-42): bridge paranoid_verify + sharing_violation knobs into TransferSettings + dedupe test fixture

`43aa9821`, 2026-04-26

Add three Phase 42 engine fields to TransferSettings so the settings
layer can carry user customisation across the IPC boundary into
CopyOptions:

* paranoid_verify (default false)
* sharing_violation_retries (default 3)
* sharing_violation_base_delay_ms (default 50)

Each field uses #[serde(default)] (or #[serde(default = "...")] for
the non-bool defaults) so older settings.toml files keep loading.
Default-fn helpers live in defaults.rs alongside the existing
buffer-size mirrors.

Refactor tests/smoke/phase_12_settings.rs to use a single
make_phase_12_fixture() helper backed by ..Default::default(), so
adding new TransferSettings fields no longer requires updating two
parallel struct literals.

Documentation-only:

* Clarify that AdvancedSettings::history_retention_days = 0 is the
  "user has not customised" sentinel (not "never purge"); the IPC
  layer interprets 0 as 30-day default.
* Add doc comments to VerifyChoice::Off explaining why verification
  defaults to off while LockedFilePolicyChoice defaults to Ask, so
  future contributors don't "fix" the asymmetry.

(the rest: `git show 43aa9821`)

### fix(topology+dropstack): Mutex poison recovery + dropstack TOCTOU + case-insensitive dedup + load validation

`b26fc899`, 2026-04-26

- topology.rs: replace `if let Ok(guard) = cache.lock()` silent
  bypass with `unwrap_or_else(|e| e.into_inner())` + eprintln
  on first poison-recovery for both read and write paths.
- hardlink_set.rs: same Mutex poisoning fix in `get` and
  `record`; add explicit `prior_dst.exists()` pre-check in
  `dispatch` so the caller falls back to byte copy without an
  io::Error round-trip when a recorded destination has been
  deleted between record() and dispatch().
- dropstack.rs:
  * `load()` now retries `exists()` 3x with 50 ms backoff to
    ride out transient stat races between JSON read and the
    in-memory rebuild (TOCTOU window between e.path.exists()
    and kept.push() is closed).
  * `load()` re-gates every stored path through
    `ipc_safety::validate_ipc_path` so a hand-edited
    dropstack.json with `..\..\windows\system32` paths is
    dropped with a log instead of being re-blessed by the
    persistent registry.
  * Case-insensitive duplicate detection on Windows / macOS
    via new `paths_match` helper (cfg-gated lowercase compare;
    byte-exact on Linux). Both `add` (duplicate skip) and
    `remove` (retain filter) now go through it so
    `C:\File.txt` and …

(the rest: `git show b26fc899`)

### fix(meta): ADS colon parsing + FinderInfo name+len classifier + foreign-xattr policy routing + FNV collision

`f0a65b8c`, 2026-04-26

- parse_ads_name: strip ":$DATA" by exact suffix instead of rfind(':')
  so a stream name containing a colon is not truncated; also reject
  embedded colons as malformed.
- foreign_xattr_permitted: per-toggle policy gate replacing the AND
  expression that let security.selinux / security.capability slip
  into the AppleDouble sidecar even with their dedicated bits off.
  Routes Windows + unknown-host foreign xattrs through the same gate.
- AppleDouble entry-IDs: linear-probe via HashSet<u32> on FNV-1a
  collision so duplicate hashes don't overwrite earlier entries.
- AppleDouble offset arithmetic: u64 internally with checked u32
  narrowing at write time; payloads >4 GiB now surface an error
  rather than silently truncating.
- ext_lower: treat dotfiles (".bashrc", ".gitignore") as "none"
  instead of returning the bare stem.
- capture_xattrs: replace hardcoded errno 61 with libc::ENODATA so
  the race-skip clause is portable to macOS (96).
- transfer fast-path: bail before spawn_blocking when every
  individual policy toggle is off, skipping the wasted capture pass.
- New unit tests cover collision probe, dotfile ext, $DATA-suffix
  parsing, and the empty-policy short-circuit.

### fix(shred+sparse+wakelock): surface sync_all failures + SsdAdvisory::Unknown + range-entries cap + IOPMAssertion log

`447fcf6d`, 2026-04-26

- secure-delete engine: per-pass sync_all errors now emit
  PassFlushFailed advisory before returning the hard failure, so the
  UI can distinguish "drive firmware refused fsync" from a generic
  write error and never sees a "pass complete" event for a flush that
  never confirmed durable.
- secure-delete engine: ssd::is_ssd returning None now emits a new
  SsdAdvisoryUnknown event (with localized key
  shred-ssd-advisory-unknown) instead of being silently treated as
  "no advisory". The UI can render "could not determine media type"
  rather than letting silence imply "definitely HDD".
- platform sparse (windows): cap FSCTL_QUERY_ALLOCATED_RANGES growth
  at MAX_RANGE_ENTRIES (100 000 entries / ~1.5 MiB) and warn-log +
  fall back to a single dense extent when exceeded, so extreme NTFS
  fragmentation can't allocate gigabytes of buffer.
- platform sparse (unix): when SEEK_HOLE <= SEEK_DATA the unreliable-
  extent-map fallback now warn-logs the path before densifying the
  remainder, so operators investigating slow sparse copies can
  correlate.
- platform wake_lock (macos): Drop now captures
  IOPMAssertionRelease's return code and eprintln!s on non-success.
  A leaked wake-lock …

(the rest: `git show 447fcf6d`)

### fix(sync+watch): vector-clock recheck before delete + overflow-rescan canon cache + conflict-file dedup suffix

`c34dba79`, 2026-04-26

Three correctness gaps in sync + watcher subsystems:

- HIGH (sync engine.rs): apply_delete now re-stats the source path
  before propagating a delete. If the source was re-created between
  the walk pass and the apply pass with content that doesn't match
  the last-seen baseline, the delete is aborted and a delete-edit
  conflict is surfaced via SyncEvent::Conflict + report.conflicts.
  Previously a race window between scan + apply could silently delete
  legitimately-newer destination content.
- HIGH (watcher.rs): rescan_into now caches canonicalized paths in a
  per-pass HashMap and caps the walk at RESCAN_MAX_DEPTH = 64. An
  attacker-induced ReadDirectoryChangesW overflow against a
  symlink-heavy / deeply-nested tree would otherwise issue an
  O(entries) burst of kernel canonicalisations per overflow recovery.
- LOW (sync engine.rs): conflict preservation filenames now check for
  on-disk collisions and bump a 6-digit -NNNNNN sequence suffix when
  same-second conflicts on the same relpath occur. Prior behavior
  silently overwrote earlier preservation files via the rename.

(the rest: `git show c34dba79`)

### fix(ipc): mobile path-validation gate + enqueue dst-isdir + empty-secret reject + audit-flush-drain

`fe456529`, 2026-04-26

- mobile_handle_remote_command: pre-emptively validate every
  RemoteCommand variant carrying paths (StartCopy.sources/destination,
  SecureDelete.paths) through validate_ipc_path before dispatch, so
  that even after the engine wiring lands, phone-originated paths
  hit the same lexical bar (.. / NUL / U+FFFD) every desktop command
  goes through. Returns RemoteResponse::Error{message: 'err-invalid-path'}
  when any path fails. Compile-time exhaustive match guards against a
  future variant silently bypassing the gate.

- enqueue: synchronously verify the destination is an existing
  directory (dst_root.is_dir()) right after validate_ipc_path, so a
  missing or file-typed destination surfaces 'err-destination-not-directory'
  before the queue accepts the job rather than after job-id allocation
  and a deep runner failure.

- update_settings: insert a 50 ms grace period before swapping the
  audit sink so any in-flight runner record_*() that just cloned the
  Arc via snapshot() completes its critical section (record() flushes
  per write, but the post-snapshot window is the race we actually
  care about closing).

(the rest: `git show fe456529`)

### fix(broker): per-message HMAC auth + heap-Vec 64 KiB cap + ack timeout + MUTEX_HANDLE doc

`d9d1502e`, 2026-04-26

Hardens the Phase 40 second-instance broker pipe against four
findings from the Tauri-IPC security review.

- CRITICAL: per-message HMAC-SHA256 auth. First instance generates
  a 32-byte secret at startup, writes it to
  %LOCALAPPDATA%\CopyThat\session.token, and verifies the tag
  before parsing argv. New `broker_auth.rs` module owns secret +
  HMAC compute/verify (constant-time via Mac::verify_slice).
- HIGH: replace 65 536-byte stack buffer with heap Vec capped at
  MAX_WIRE_BYTES (64 KiB). Eliminates the off-by-one truncation +
  full-buffer race on the bounds check; oversize payloads are
  rejected with a clear error before parsing.
- MEDIUM: enforce 5-second ack timeout via worker thread +
  mpsc::recv_timeout (synchronous ReadFile on a named pipe doesn't
  honour SetCommTimeouts). On timeout we drop the pipe handle,
  cancelling the parked read.
- LOW DOC: doc-comment MUTEX_HANDLE explaining the OnceLock<usize>
  pattern (HANDLE not Send), the deliberate non-close (process
  exit releases it), and the Local\ namespace session-locality.

(the rest: `git show d9d1502e`)

### fix(mobile): pairing nonce challenge + identity-swap invalidation + dup-param reject + stub error responses

`03fd45c7`, 2026-04-26

Hardens the mobile pairing + remote-command surface against the
findings the cloud/mobile/sync security review flagged:

- CRITICAL: Add per-session challenge-response handshake. Paired
  `Hello` now triggers a fresh 32-byte nonce + HMAC-SHA-256 over
  the X25519 ECDH shared secret, plus a monotonic counter floor
  installed by the phone's `ChallengeResponse`.
- HIGH: Re-Hello with a different pubkey wipes the entire
  `SessionAuth` so a hostile browser tab on the same data channel
  can't hijack the active phone's privileges.
- MEDIUM: `PairingToken::parse` rejects any duplicate query
  parameter (known or unknown) instead of silently keeping the
  last value.
- LOW: `SetKeepAwake` rate-limited to one toggle per 10 s + every
  honoured / rate-limited toggle calls into a new
  `RemoteControl::audit_command` hook.
- MINOR: 4 mobile-command stubs (`recent_history`, `rerun_history`,
  `secure_delete`, `start_copy`) return `err-mobile-feature-not-ready`
  instead of silent `Ok(())` so the PWA surfaces a real error.

### fix(cloud): PUT atomicity + OAuth URL + keyring TOCTOU + empty-secret reject

`4aa0e4c2`, 2026-04-26

- sink.rs: streaming put validates bytes_uploaded == announced_total
  before returning Ok; on mismatch or worker error, best-effort delete
  the truncated remote object so the engine cannot mistake a partial
  upload for a successful copy.
- oauth.rs: gate webbrowser::open against authority obfuscation
  (https://login.microsoft.com@attacker.com/...) by parsing via
  url::Url and rejecting non-empty username, present password, or
  missing host. Same helper applied to oauth_pkce.rs.
- oauth.rs: redact reqwest body-decode error in poll_device_code_flow
  so a malformed-but-200 response can't echo token bytes into logs.
- credentials.rs: serialise keychain access through a process-wide
  Mutex so concurrent store/load can't race between entry() build
  and the read; reject store("", "") with EmptySecret variant;
  tighten backend-name allowlist to [A-Za-z0-9_-] (rejects ., .., :,
  spaces, unicode).
- backend.rs: document FtpConfig's system-trust-only TLS limitation
  (OpenDAL 0.54 services-ftp doesn't expose a CA bundle hook;
  Phase 32i tracked to either swap to a custom FTPS target or
  upstream the rustls hook).

### fix(crypto+audit): explicit finish + chain-hash non-circular + CSV-injection sanitizer + constant-time compare

`d2bce8e9`, 2026-04-26

Critical correctness + security fixes across the crypto and audit
subsystems:

1. EncryptionSink now requires explicit `.finish()` — Drop panics
   when the sink is released without it (the on-disk MAC would
   otherwise be truncated, silently corrupting verify-then-delete-
   source workflows). Earlier code stashed the finalize error in
   an `Option<String>` callers were expected to poll, but `?`-using
   sites never did.

2. CryptError::AgeEncrypt now wraps a bounded `CryptFinishError`
   enum (WrapOutput / Finalise(io::ErrorKind) / DropWithoutFinish)
   so the verbatim io::Error::Display string can never include
   adapter-side payload buffers in telemetry / audit trails.

3. Audit chain hash is no longer self-referential. Each chain
   step now hashes the formatted line with its own prev-hash
   column redacted to all-zero hex (`chain_hash_redacted`),
   rather than the line containing prev_hash twice. Verify and
   tail-resume mirror the same redaction.

4. CSV records sanitise leading `=`, `+`, `@`, `-` cells with a
   leading single-quote so Excel / LibreOffice / Numbers do not
   auto-evaluate planted formulas in exported audit reports.

(the rest: `git show d2bce8e9`)

### fix(engine): resume + retry hardening — AlreadyComplete journal finalize, no_follow on resume, real errno preserved

`a5b97064`, 2026-04-26

Cherry-picked from worktree-agent-a2c763356b674a80a (commit 209ae16) with
conflict resolution merging the agent's "preserve real errno" fix on top
of HEAD's Phase 42 configurable retry knobs.

(cherry picked from commit 209ae16)

### fix(phase-42): CopyFile2 ABI safety — HRESULT facility check, extern system, offset asserts, threshold 1 GiB cap

`276bc843`, 2026-04-26

Hardens the Phase 42 CopyFile2 hand-rolled FFI surface in
`copythat-platform::native::windows` against five reviewer-flagged
issues uncovered by the cross-confirmed swarm review:

1. HRESULT decode now branches on facility before calling
   `io::Error::from_raw_os_error`. The previous code mask-extracted the
   low-16 bits unconditionally, which produces garbage Win32 codes for
   non-Win32-facility HRESULTs (FACILITY_RPC=4, FACILITY_HTTP=12,
   FACILITY_SECURITY=9, etc.). When facility != 7 we now synthesise a
   descriptive `io::Error::other("CopyFile2 HRESULT 0x... (facility N)")`.

2. The inline `CopyFile2` import switches from `unsafe extern "C"` to
   `unsafe extern "system"` — the canonical ABI for Win32 APIs. On x64
   the two coincide, but `extern "system"` insulates the surface from
   any future 32-bit Windows port (where it resolves to `stdcall`).

(the rest: `git show 276bc843`)

### fix(phase-42): IOCP loop hardening — inline_queue cancel drain, SetFileCompletionNotificationModes guard, OpCtx generation

`4deb224b`, 2026-04-26

Hardens the Phase 42 overlapped-IOCP pipeline against five edge cases
identified by a 10-agent swarm review of windows_overlapped.rs:

1. HIGH — inline_queue not drained on cancellation
   (windows_overlapped.rs:524-552). The new VecDeque<...> sat between
   sync-completed I/Os and the IOCP; on cancel the loop relied on
   GQCS to deliver ERROR_OPERATION_ABORTED for every in_flight unit,
   but inline_queue entries had already bypassed IOCP. Added an
   explicit cancel-drain at the top of every iteration that pops each
   entry and decrements in_flight, plus an early outer-loop break if
   the drain takes in_flight to zero. debug_assert on
   inline_queue.is_empty() before the truncate seals the contract.

(the rest: `git show 4deb224b`)

### fix(ui): tauri async_runtime context for setup-hook spawns

`bafda572`, 2026-04-26

Two related panics on `cargo run -p copythat-ui` cold start, both
"there is no reactor running, must be called from the context of a
Tokio 1.x runtime":

1. `lib.rs:463` — Phase 21 minute-tick schedule poller used a bare
   `tokio::spawn`. Switched to `tauri::async_runtime::spawn` which
   resolves to Tauri's managed tokio runtime, matching the working
   pattern at line 409 (tray icon) and line 531 (mount on launch).

2. `lib.rs:518` → `copythat-power::bus::spawn_poller` (also bare
   `tokio::spawn` inside) — the setup-hook path doesn't enter a
   tokio context, so the bus's internal spawn panicked before the
   first event could land. Wrapped the call in
   `tauri::async_runtime::block_on(async { ... })` so the bus's
   internal spawn finds the runtime. Same pattern applied to
   `apps/copythat-ui/src-tauri/src/power.rs:165`
   (`spawn_power_subscriber`), which has the same issue.

The shell.rs:89 comment already documented this gotcha; these
sites just hadn't been migrated yet. Both fixes are
shape-preserving (return types unchanged, no API changes).

Verified by relaunching `target/debug/copythat-ui.exe` — main
window opens cleanly, no panic, copy queue and shape poller both
fire.

### fix(ci): clippy 1.95 + env-var override for NO_BUFFERING threshold

`7cac9d5b`, 2026-04-26

Two unrelated changes bundled because they both touch
copythat-platform / copythat-ui src-tauri:

1. clippy 1.95 added `unnecessary_sort_by` lint that fires on
   `out.sort_by(|a, b| a.foo.cmp(&b.foo))` when a key projection
   would suffice. Local toolchain is 1.94.0 (passes); CI's
   `dtolnay/rust-toolchain@stable` pulls 1.95.0 (fails). One-line
   sort_by → sort_by_key fix in commands.rs.

2. `COPYTHAT_NO_BUFFERING_THRESHOLD_MB=<N>` env var now overrides
   the hardcoded 256 MiB threshold for `COPY_FILE_NO_BUFFERING`
   in `crates/copythat-platform/src/native/windows.rs`. Used by
   `xtask bench-vs` runs to A/B test on Dev Drive / NVMe-equipped
   machines where Phase 13b's "buffered wins below 256 MiB" verdict
   may not hold. Cached via OnceLock so cost is one env-var read
   per process. Defaults unchanged.

### fix(ci): unblock macOS clippy + Linux Tauri build (drag_and_drop + dead code)

`fb6107f4`, 2026-04-26

Two more cross-OS-only failures the previous fix didn't catch:

1. `WebviewWindowBuilder::drag_and_drop` is `#[cfg(windows)]`-only
   in tauri 2.10 — Linux/macOS have no such method. Split the
   builder chain in `dropstack.rs` so non-Windows skips the call.
   Linux/macOS get drag-drop wiring through `tauri.conf.json`.

2. `meta::trim_trailing_nul` was gated `cfg(any(linux, macos))`
   but the only call site lives inside `decompose_linux_xattrs`
   (Linux-only). On macOS the helper compiled-but-unused →
   `-D warnings` flagged it. Tightened cfg to `cfg(target_os
   = "linux")`.

Also includes the §5 line 546 tick for `xtask bench-vs` based on
today's 10 GiB · C→C run (CopyThat 932 MiB/s, +6.6% vs the 874
baseline; beat TeraCopy 854).

### fix(ci): unblock Linux + macOS builds (zbus + extern + cfg gates)

`02d52db1`, 2026-04-26

CI surfaced three pre-existing bugs that the Windows-only local
qa-automate ran past:

1. zbus 5.x splits its `blocking-api` out of the default features.
   `wake_lock.rs` (Linux) and `copythat-power::source` (Linux) both
   reach for `zbus::blocking::Connection` / `zbus::blocking::Proxy`
   so the feature has to be enabled explicitly. Added `blocking-api`
   to the zbus feature list in both crates' Cargo.toml.

2. Rust 2024 requires `unsafe extern "C" { … }` for FFI link blocks.
   The macOS `IOPMAssertionCreateWithName` / `IOPMAssertionRelease`
   block in wake_lock.rs was still bare `extern "C" { … }`. Added
   the `unsafe` keyword.

3. `meta.rs` imported `PathBuf` and `NtfsStream` unconditionally,
   but PathBuf is only used in macOS / Windows code paths and
   NtfsStream only in Windows. With `-D warnings` the Linux build
   tripped the unused-import lint. Gated both behind cfg blocks.

Local Windows qa-automate still passes (no regression). The CI
matrix will validate Linux + macOS on the next push.

### fix(qa-automate): clear baseline failures from xtask qa-automate

`7a900657`, 2026-04-26

- xtask qa.rs: spawn pnpm.cmd on Windows (Rust's Command::new doesn't
  resolve .cmd extensions, so bare `pnpm` failed with "program not found"
  even when pnpm was on PATH)
- crates/copythat-platform/src/helpers.rs: GetVolumeInformationW needs
  a volume root path, not an arbitrary directory; resolve via
  GetVolumePathNameW first. Fixes dedup hardlink_aggressive test that
  was getting Copy fallback because volume_id returned None.
- locales/*/copythat.ftl: add err-helper-grant-out-of-band and
  err-randomness-unavailable to all 18 locales (fluent keys referenced
  by copythat-helper but missing from the en bundle)
- crates/copythat-snapshot/src/backends/win_pipe_security.rs: drop
  unnecessary u32 casts on PIPE_* constants (they're already u32 in
  current windows-sys), drop unused mut on SECURITY_ATTRIBUTES, drop
  &mut on CreateNamedPipeW arg (function takes *const), move dead-code
  marker fn before the test module
- crates/copythat-snapshot/src/backends/vss_com.rs: replace
  .err().expect() with .expect_err() (clippy::err_expect)
- apps/copythat-ui/src-tauri/src/cloud_commands.rs: drop useless .into()
  on `&'static str` literals
- cargo fmt sweep across the crates touched …

(the rest: `git show 7a900657`)

### fix(phase-38-followup-8): VSS_CTX_APP_ROLLBACK so shadow survives create call

`79aa0a34`, 2026-04-25

The COM port's first end-to-end run on a real Windows admin machine
surfaced VSS_E_OBJECT_NOT_FOUND (HRESULT 0x80042308) on
release_shadow_via_com:

  shadow_id   = {49B49B2C-6F2E-4B48-BC04-AB75D12C2DCB}
  device_path = \?\GLOBALROOT\Device\HarddiskVolumeShadowCopy20
  release_shadow_via_com: "DeleteSnapshots hr=0x80042308 deleted=0"

Root cause: VSS_CTX_BACKUP shadows are non-persistent. They auto-
release the moment the IVssBackupComponents instance that minted
them goes out of scope. The shadow lived only inside the
create_shadow_via_com call; by the time release_shadow_via_com
opened a fresh IVssBackupComponents and asked DeleteSnapshots to
tear it down, the shadow was already gone.

Switch to VSS_CTX_APP_ROLLBACK (PERSISTENT | NO_AUTO_RELEASE).
The shadow now outlives the create-side instance teardown and
persists until release_shadow_via_com calls DeleteSnapshots.
This is the context Microsoft documents for app-level rollback
backups and matches what `vssadmin list shadows` shows for the
existing system shadows on the test machine.

Build: `cargo check -p copythat-snapshot --features vss-com --tests`
clean.

### fix(phase-38-followup-8): strip em-dashes from VSS test fixtures

`3446482f`, 2026-04-25

Windows PowerShell 5.1 reads .ps1 files as Windows-1252 unless
they have a UTF-8 BOM. The em-dashes I'd written in comments and
the 'Reinstall Windows. Just kidding - but VSS is missing.' error
string were UTF-8 multi-byte sequences that misparsed as broken
tokens, cascading into 'unexpected token' / 'missing terminator'
errors throughout each script.

Replace with ASCII hyphens. Both fixtures now parse + run cleanly
under PowerShell 5.1's default encoding.

### fix(phase-38-followup-8): PowerShell 5.1 parser quirk on subexpression-inside-paren-string

`17e94c11`, 2026-04-25

PowerShell 5.1 mis-tokenises double-quoted strings of the form
`"... ($($x.Foo) bytes) ..."` — the literal '(' before the
subexpression confuses the parser, which then sees 'bytes'
outside any string and cascades into 'missing terminator' errors
on every subsequent apostrophe (e.g. 'shadow's' inside another
double-quoted Write-Host).

Use the format-operator pattern instead:
    ("... ({0} bytes) ..." -f $len)
and drop the contraction 'shadow's' to avoid future apostrophe
parser regressions.

### fix(phase-38-followup-8): $PSScriptRoot fallback for PowerShell 5.1

`23306ce5`, 2026-04-25

`$PSScriptRoot` is empty when PowerShell 5.1 evaluates the
param-block default for a script invoked via
`powershell -ExecutionPolicy Bypass -File <relpath>.ps1`. The
`tests/lock_file.ps1` and `tests/vss_com_smoke.ps1` fixtures
broke on first invocation with:

    Join-Path : Cannot bind argument to parameter 'Path' because
    it is an empty string.

Move the script-relative path resolution into the script body
where `$PSScriptRoot` is populated reliably, with fallback to
`$MyInvocation.MyCommand.Path` and finally `(Get-Location).Path`.

### fix(a11y): add tabindex + Escape handler to dialog-role elements

`bff493b5`, 2026-04-24

Clears the four pre-existing svelte-check warnings on
`ResumePromptModal.svelte` and `SyncDrawer.svelte`:

- `aria/interactive_supports_focus` — elements with
  `role="dialog"` need a tabindex so screen readers and keyboard
  users can focus them.
- `aria/click_events_have_key_events` — an element with a click
  handler needs a paired keyboard handler for parity.

Both files now carry `tabindex={-1}` on the dialog div plus an
`onkeydown` handler that calls the component's `onClose` prop
when `Escape` is pressed — mirrors the click-outside
behaviour so keyboard users have the same escape path as mouse
users.

svelte-check now reports 0 errors / 0 warnings / 0
files_with_problems across the whole frontend (138 files).

### feat(phase-20): crash/reboot resume via redb-backed WAL journal

`6a2c93de`, 2026-04-22

A power-cut at 96% of a 2 TB transfer no longer means starting over.
Every 50 ms the engine fsync's the destination and writes a checkpoint
carrying the running BLAKE3 of source bytes consumed. On the next
launch a resume modal lists every unfinished job; the user chooses
resume / discard per row, and the engine BLAKE3-verifies the partial
destination's prefix before seeking past it.

(the rest: `git show 6a2c93de`)

### fix(phase-18-ci): skip rpm bundle on ubuntu debug CI build

`d4299f45`, 2026-04-22

The ubuntu-latest Tauri debug build step on PR #3 CI run 24799604751
hung silently inside `rpmbuild` for ~27 minutes after the appimage +
deb bundles completed in ~3 minutes each. Cause: Tauri's rpm bundler
shells out to `rpmbuild` on hosted runners and the GPG / host-key
resolution can stall indefinitely without writing to stdout. That
was enough to cancel the job at the 45-min timeout even though every
other step in the matrix finished in under 15 minutes.

Gate the ubuntu-latest debug build to `--bundles deb,appimage` only;
the release.yml workflow still produces rpm artifacts on tagged
releases with its own higher timeout + fresh cache.

### fix(phase-18-ci): raise tauri-build timeout to 45 min for cold-cache ubuntu

`3690a91b`, 2026-04-22

PR #3 CI run 24798029145 passed 8 of 9 jobs but "Tauri debug build
(ubuntu-latest)" hit the 30-min cap with the cache cold. The job needs
apt-get + webkit2gtk headers + ~350 Rust crates + pnpm install + the
frontend bundle on a fresh runner, which routinely runs 25-35 min
before Swatinem/rust-cache warms up. Bump the cap to 45 so the cold
path has room without losing the runner-glitch tripwire that prompted
the original 30-min cap.

### fix(phase-18-ci): silence macOS unused_unsafe on objc2-app-kit calls

`67db644c`, 2026-04-22

CI clippy on macos-latest rejects the `unsafe` blocks around
`NSPasteboard::generalPasteboard` + `changeCount` + `pasteboardItems`
etc. because newer `objc2-app-kit` marks those calls safe. Older
versions required `unsafe`, and the SAFETY: comments document the
reasoning for both eras, so add `#[allow(unused_unsafe)]` instead of
dropping the wrapper — works on any objc2 version.

Discovered by PR #3 CI run 24797789296.

### fix(phase-18-ci): POSIX backslash test, updater sigs, CDLA allowlist

`0ca5fb4f`, 2026-04-22

CI on PR #3 surfaced three issues the local Windows run missed:

1. crates/copythat-core/src/safety.rs::rejects_windows_backslash_traversal
   was running unconditionally — on Linux / macOS Path::components does
   not treat backslash as a separator, so C:\a\..\b parses as one
   component and the  never surfaces as a ParentDir. Gated to
   #[cfg(windows)]; POSIX paths use forward-slash, which the other
   (unconditional) tests already cover.

2. apps/copythat-ui/src-tauri/tauri.conf.json had
   bundle.createUpdaterArtifacts = true alongside a placeholder
   plugins.updater.pubkey, which makes the Tauri bundler refuse to
   complete without TAURI_SIGNING_PRIVATE_KEY. Flipped to false until
   a MiniSign key pair is provisioned (tracked in docs/SIGNING_UPGRADE.md
   + the still-gated publish-updater-manifest job in release.yml). The
   primary MSI / NSIS / dmg / AppImage / deb / rpm artifacts continue
   to build; only the .sig sidecars + updater auto-install flow are
   deferred, which is consistent with the rest of the Phase 15 / 16
   posture.

(the rest: `git show 0ca5fb4f`)

### fix(phase-08-smoke): expect 4 log entries, not 3

`fe82b854`, 2026-04-20

The `skip_all_of_kind_lets_tree_finish_and_logs_three_errors`
smoke test's expected-count was off-by-one, but the miscount only
surfaced when the test actually ran on Linux / macOS (the early
`if cfg!(windows) { return; }` guard skipped it on every prior
Windows-only local run). The Phase 8–12 stack's first CI run on
ubuntu-latest and macos-latest caught it.

Actual engine behaviour — confirmed by reading
`copythat_core::tree::record_file_error` at tree.rs:621:

1. `ErrorPolicy::Ask` → engine emits `CopyEvent::ErrorPrompt` and
   parks on the oneshot.
2. The UI resolves with `ErrorAction::Skip` (+ apply-to-all to
   cache the decision). `ErrorRegistry::resolve` appends a log
   entry with `resolution = "skip"`.
3. The engine receives the Skip, calls `record_file_error`, and
   emits a matching `CopyEvent::FileError`.
4. The test's UI simulator handles `FileError` by calling
   `ErrorRegistry::log_auto`, which appends another log entry
   (`resolution = "auto-skip"`).

(the rest: `git show fe82b854`)

### fix(secure-delete): loop0 regression in ssd::strip_partition_suffix

`0b9c3a7c`, 2026-04-19

CI caught that copythat-secure-delete's copy of strip_partition_suffix
had the same bug as the copythat-platform copy that landed 730a72c
(origin main HEAD before this branch). The secure-delete copy was
missed by the earlier fix because the two modules share no code --
both ports of the logic exist separately.

Symptom: on the Linux CI runner, `ssd::tests::partition_suffix_stripping`
asserted `strip_partition_suffix("loop0") == "loop0"` but got "loo".
Root cause: `rfind('p')` in "loop0" hits the `p` inside the device
name itself (the `o p 0` sequence), not a partition suffix; the old
guard only checked that the tail was digits, not that the char
before the `p` was a digit.

Fix (mirrors the 730a72c patch): require `head_ends_in_digit` before
stripping. Real partition suffixes always have a digit immediately
before the `p` (e.g. `nvme0n1 p 3`, `mmcblk0 p 2`); `loop0` does not,
so the match falls through and the device name is returned as-is.

(the rest: `git show 0b9c3a7c`)

### fix(platform): strip_partition_suffix must require digit before 'p' (loop0 regression)

`730a72c5`, 2026-04-17

CI Linux clippy+test caught a real bug: strip_partition_suffix("loop0")
returned "loo" because rfind('p') matched the 'p' inside the device
name itself, then treated "p0" as a partition suffix. Real partition
suffixes (nvme0n1p3, mmcblk0p2) always have a digit immediately before
the 'p' — that's the device index. Add the head-ends-in-digit check
before stripping. All four assertions in the existing test now pass:
sda1->sda, nvme0n1p3->nvme0n1, mmcblk0p2->mmcblk0, loop0->loop0.

Also drop the broken Roadmap section from README. The strategic build
docs (ROADMAP.md, build-prompts guide, ARCHITECTURE.md, I18N_TODO.md)
are about to be purged from history per project IP-protection policy;
their links would dangle. License section continues unchanged.

Phase: meta/18+

### fix(tests): drop event receivers to prevent deadlock on slow CI disks

`b2eb2cdb`, 2026-04-17

Root cause of the 6-hour clippy+test hang on macOS / Linux / Windows
runners (Phase 3+4 era and Phase 5+6 today): every helper that doesn't
care about engine events was creating a bounded mpsc channel and binding
the receiver to `_rx`. The leading underscore only suppresses the
unused-variable lint — the receiver still lives until end of scope, so
the channel stays open. When the engine's `let _ = events.send(evt).await`
filled the bounded buffer (default 64 events), the send blocked forever
waiting for a consumer that never read.

Locally on a fast NVMe the engines complete before the buffer ever fills
(phase_03 verifies 500 MiB at 1100 MiB/s in <1 s — only ~9 progress
events fire under the 16 KiB / 50 ms throttle, well under 64). On a
GitHub-hosted runner with slower disk I/O the same workload generates
100+ events and pegs the buffer immediately.

(the rest: `git show b2eb2cdb`)

### fix(ci): macOS unsafe blocks, Linux unused import, cargo-deny wildcards + ARR

`4a2a8d9a`, 2026-04-17

Three CI failures from the Phase 5+6 run, fixed forward in one commit:

1. macOS clippy `error[E0133]: unsafe-op-in-unsafe-fn` in
   `crates/copythat-platform/src/native/macos.rs`. Rust 2024 requires
   explicit `unsafe { ... }` blocks even inside `unsafe extern fn`
   bodies. Wrapped both the raw-pointer dereference of the callback
   context and the call to `copyfile_state_get` in scoped unsafe
   blocks with inline SAFETY notes. Same fix already applied to the
   Windows callback last commit; the macOS path was missed because I
   couldn't compile-test it on the Windows host.

2. Linux clippy `error: unused import: std::os::unix::fs::MetadataExt`
   in `crates/copythat-platform/src/native/linux.rs`. The import only
   existed to keep a `cfg(test)` "verify .dev() compiles" test alive;
   removing the test removes the need for the import. Production code
   does not use `MetadataExt`.

(the rest: `git show 4a2a8d9a`)

### fix(phase-01): bump rand dev-dep to 0.9 to clear RUSTSEC-2026-0097

`bde63e23`, 2026-04-16

cargo-deny failed the Phase 1 CI run on an [unsound] advisory against
`rand 0.8.5` (the library is unsound when `log` + `thread_rng` are both
enabled and a custom logger calls `rand::rng()`). The policy in
deny.toml is explicit: only `unmaintained` advisories may be ignored;
real advisories must be fixed. Bumping to `rand = "0.9"` (resolves to
0.9.4) picks up a version outside the affected range
(`>=0.9.3 && <0.10.0` or `>=0.10.1`). My usage — `StdRng::seed_from_u64`
+ `RngCore::fill_bytes` — is unchanged between 0.8 and 0.9, so no test
edits are needed.

Local green: cargo fmt --check, cargo clippy --workspace --all-targets
--all-features -- -D warnings, cargo test -p copythat-core (16/16), and
the Phase 1 smoke test still pass.

Phase: 01/18+
