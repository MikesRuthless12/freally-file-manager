> Rebuilt 2026-12-05 from `docs/src/documentation.html` and `docs/i18n/en.json` (the site's user guide), `docs/USER_GUIDE.md`, `README.md`, `Live-To-Do-List.md`, `docs/ROADMAP.md` (17.5w–17.5ag and the fixes of 2026-12-02), `docs/legal-review.md`, `locales/en/freally.ftl`, the code (`bugreport.rs`, `splash.rs`, `updater.rs`, `crates/freally-core/src/engine.rs`, `crates/freally-mobile/src/settings.rs`, `crates/freally-settings/src/portable.rs`, `tauri.conf.json`) and the fleet's rules of 2026-11-30 to 2026-12-05; the original was lost on 2026-11-26.

# Freally File Manager — FAQ

Answers to the questions people ask, from what version 1.1.0 actually does. For the full manual see [`USER_GUIDE.md`](USER_GUIDE.md) and the site's documentation page. For speed, see [`PERFORMANCE_TUNING.md`](PERFORMANCE_TUNING.md).

---

## About the app

**What is it?**
A desktop file copier for Windows, macOS and Linux. It copies byte for byte, can check every copy against a checksum, resumes after a crash, syncs two folders, undoes the last copy or move, and can serve a folder as a file server.

**Which systems does it run on?**
Windows 11 (build 22000 or later), macOS 12 or later, and Linux (Ubuntu 22.04+, Fedora 38+, Arch and others). Windows 10 was dropped in Phase 42; Microsoft ended its support in October 2025.

**Which languages?**
18: Arabic, Chinese (Simplified), Dutch, English, French, German, Hindi, Indonesian, Italian, Japanese, Korean, Polish, Portuguese (Brazil), Russian, Spanish, Turkish, Ukrainian and Vietnamese. Arabic is laid out right to left. A change of language applies at once.

**Is it free?**
Yes, for everyone, forever. There is no paid tier, trial, subscription, licence key, account or ad.

**What is the licence?**
The GNU AGPL, version 3 only. You may use it, study it, change it and share it; if you share or host a changed version, you offer its source to your users. Anyone who wants to build it into a closed-source product can ask for a commercial licence at **freallyproducts@gmail.com**. That licence covers the author's own code only, never the Freally name or icons ([`TRADEMARKS.md`](../TRADEMARKS.md)). Third-party code keeps its own licence ([`THIRD-PARTY-NOTICES.md`](../THIRD-PARTY-NOTICES.md)).

**Can I contribute code?**
Not yet. Code from others can't be merged until a contributor licence agreement exists ([`CONTRIBUTING.md`](../CONTRIBUTING.md)).

**Does it use AI?**
No. Everything it decides comes from checksums, sizes and timestamps. No machine-learning library is part of it.

---

## Getting it

**Where do I download it?**
Nowhere. There is no installer, `.exe` or archive on GitHub, on freallyproducts.com or anywhere else. You build it from its source on your own machine. When that changes, the site will say so.

**Where is the source?**
On GitHub. Today the repository is still private; it opens when its turn comes, after its legal and security checks.

**How do I build it?**
You need Rust (stable, 1.85 or later, from rustup), Node.js 20+, pnpm 9+, and Tauri's prerequisites for your system. Then:

```sh
cd apps/freally-ui
pnpm install
pnpm tauri build --no-bundle     # the release app, no installer
```

`pnpm tauri build` without `--no-bundle` also makes installers for your own machine. The command-line tool is `cargo build --release --bin freally`. The README's *Building* section has the rest.

**Is it signed?**
Not with any paid certificate, on any system. Windows builds are unsigned. The macOS bundle is ad-hoc signed and not notarized, so Gatekeeper asks once: right-click the app, choose **Open**, then **Open**. Linux files carry a GPG signature only if a GPG key is set up.

**Does it update itself?**
It has an update check: Settings → **Updates**, at most once a day when it starts, with a button to check now. It reads only the list of releases and sends none of your files or paths. You can switch it off. No update is published anywhere today, so it finds nothing.

---

## The first start

**What does it show the first time?**
Its licence agreement. Scroll to the end, then choose **I Agree**, or **Decline & Quit**.

**What is the logo animation?**
The intro: the app's logo, still, with a scanner bar sweeping down over it twice, about 4 seconds, with no sound. It plays **once, on the very first start, and never again**. There is nothing to skip. It takes no clicks: they go through to whatever is under it. With *reduce motion* on, the logo shows briefly without the sweep. A start by Explorer's paste never shows it.

---

## Copying and moving

**How do I copy?**
Drag files or folders onto the window, or use **Add files** / **Add folders**. In the *Transfer dropped items* dialog, click **Pick destination**, choose what happens to files that already exist, and click **Start copying**.

**I copied several items. Why is it one job?**
On purpose. A copy or move of several items is one job from any route (Explorer, Add files, a drop, the Drop Stack, a re-run): one row, one history entry, one bar and one countdown over every byte. Its row reads, for example, *75 items from Downloads*.

**A file already exists. Does it ask?**
Yes, by default. A job started with no clash rule asks (until 2026-12-02 it skipped silently). The choices: keep both, skip, overwrite, overwrite only if newer, overwrite only if the content differs, skip if identical and ask otherwise, or ask every time.

**Why do my jobs run one at a time?**
Settings → General → **Jobs at once** is 1 by default; the others wait in order. 0 runs every job at once.

**How do I pause or stop a job?**
Focus its row and press **Space**, or right-click it. **Pause all**, **Resume all** and **Cancel all** are in the header.

**What if the destination is too small?**
You are warned before the first byte moves, and you can pick which items to copy. Names the destination cannot hold (reserved names, characters it refuses, paths too long) are flagged, with an offer to rename them.

**Is a move safe?**
Each file is copied first. The original is deleted only after its copy has succeeded. If anything fails, the original stays and the row is marked failed. With **Send moved source files to Trash** (Settings → Transfer) the originals go to the Recycle Bin or Trash instead.

**Can I undo?**
**Undo** or Ctrl+Z reverses the newest copy or move, after showing what it will touch. Copied files go to the Recycle Bin or Trash, only if they still match what was copied. Moved files go back.

**What happens after a crash or a power cut?**
A copy records how far it got, at most every 2 seconds. On the next start the app finds unfinished jobs and offers to resume them. A partial file whose start checks out (by BLAKE3) continues from there; otherwise that file starts again. Settings → General → **Auto-resume interrupted jobs without prompting** skips the question.

---

## Verifying

**Is every copy checked?**
Only when you switch it on: Settings → Transfer → **Verify after copy**. xxHash3 is the fastest, BLAKE3 is strong and still fast, SHA-256 matches most other tools. Eight checksums in all.

**The bar stopped at the halfway mark, or at 100 %.**
With verify on, the bar is two halves: the copy, then the check. The header says *Copying N% · Verifying M%*, and the time left counts both. A big file can sit at the end of the copy while the check runs.

**Does verify slow copies down?**
Yes. A verified copy is read back after it is written, and it runs on the app's own engine instead of the operating system's fast copy.

---

## Explorer, Finder and file managers

**Can Freally be Windows' default copier?**
Yes. The first start asks *Who copies files in Explorer?*: Freally File Manager, or ask every time. Later: Settings → Shell → **Register copy handler**, **Use Freally File Manager as the default copy handler**, and **Copy handler**: Ask every time, Freally File Manager, or Windows Explorer. Ctrl+V, the menu's Paste and a left-button drag then go to Freally, even with the app closed (it starts itself). It is per user and needs no administrator rights.

**What does it leave to Windows?**
Anything that isn't a plain copy or move between folders on disk: a phone, a zip folder, the Recycle Bin, a copy into its own folder, a mixed operation, links and right-button drags. If Freally can't be found, Windows copies.

**How do I get Windows' copy for one paste?**
Tick **Only when Scroll Lock is off**: with Scroll Lock on, Windows copies.

**Another copy tool still answers first.**
When Freally becomes the default, it names known copy handlers it finds (TeraCopy and others) and offers **Remove it, Freally File Manager copies**. Windows asks permission, and Explorer restarts. The other app stays installed; to make it the default again, turn its own option back on.

**How do I go back to Windows' copy?**
Settings → Shell → **Revert to Windows copy handler**.

**After a restart, Windows copies again.**
Freally starts with Windows so it can catch pastes. The registration names the installed app whenever one is installed. If it points at a program that was deleted (for example a build folder that was cleaned), Explorer falls back to Windows' copy: register again from the copy of the app you keep. (A check on a real restart is still on the to-do list.)

**Is there a right-click entry?**
**Copy / Move with Freally File Manager** on files, **Paste with Freally File Manager** on folders, drives and the desktop, and **Copy here / Move here** on a right-button drag. On Windows 11 they sit under *Show more options*; Settings → Shell → **Windows 11's first right-click menu** adds them to the first menu, with Windows' permission once.

**And on a Mac or Linux?**
The same takeover is written for both. On a Mac, ⌘V in Finder (macOS asks once for the Accessibility permission). On Linux X11, Ctrl+V in Nautilus, Nemo, Thunar, Dolphin and the desktop. On Wayland no app may watch another's keys, so use **Paste with Freally File Manager**. These are type-checked and tested in a Linux container, not yet on a real Mac or Linux desktop.

**Is there a shortcut from anywhere?**
Copy files as usual, then press **Ctrl+Shift+V** (Cmd+Shift+V on a Mac) anywhere: they open in Freally's dialog. Change or switch it off in Settings → General.

---

## When something goes wrong

**"Path too long for Windows."**
Freally copies paths of any length. Settings → Transfer → **Paths too long for Windows** decides what happens past 259 characters: **Keep them long** (default), **Shorten the file name to fit** (keeps the start of the name and its extension), or **Skip the file and say why**. Programs that don't read long paths, Explorer among them, can't open a long path unless **Windows long paths** is on; **Turn on…** sets it with one permission prompt.

**A file is in use.**
Files are opened so other programs can keep using them, and a refused open is retried a few times. If another program still holds it exclusively, close it, or set Settings → Transfer → **When a file is locked** to **Use a filesystem snapshot**.

**Permission denied.**
Freally can retry the refused files through one administrator prompt for the whole list, after showing which files it will touch. The app itself never runs elevated.

**"Source changed during copy."**
The file changed while it was read, so the copy may mix old and new. By default the file is flagged; Settings → Transfer can copy it once more or fail it instead.

**My copy is slow.**
While a copy runs below the speed it should reach, the header shows a badge naming the cause: the source disk, the destination disk, the network, an antivirus scanner, the processor or heat. Hover it. Antivirus scanning slows many small files most. [`PERFORMANCE_TUNING.md`](PERFORMANCE_TUNING.md) has the rest.

**How fast is it?**
On one fast laptop (2026-11-22, C: to C:, the app itself): about level with Robocopy on 10,000 tiny files, 1.90× faster on 1,200 mixed files, 1.26× faster on two 512 MB files. Your numbers will differ.

---

## Reporting a problem

**How do I report a bug?**
Press **Report** beside the error, or use Settings → **Report a bug**. After a crash, the next start offers the crash report. The dialog shows exactly what will be sent. You choose how to send it: **Open a GitHub issue**, **Open Gmail**, or **Open my email app** (to freallyproducts@gmail.com). You press Send yourself.

**Does anything send on its own?**
No. There is no server: a report is a GitHub issue or an email that you send. While this app's repository is private, issues go to the public `freally-bugs` repository.

**What is in a report?**
The app's version, your system, what you write, and, if you tick it, the crash report. Your home folder and user name are taken out. Never file contents or the paths you copied.

**Can I add a screenshot?**
When you press Report, a picture of the app's own window (never your screen) is put on your clipboard. Paste it into the issue or email.

---

## Privacy and the phone companion

**Does it collect data?**
No account and no telemetry. The telemetry switch is permanently off; a value written into the settings file by hand is ignored. Copying, moving and verifying on your own drives make no network requests. The app goes online only for what you set up (the file server, a cloud account, the phone companion) and the update check.

**What does the phone companion send, and where?**
The phone and the computer talk directly, over a private WebRTC link between your own devices. To find each other they use PeerJS's free public broker (`0.peerjs.com` by default). The broker sees two connection ids and network addresses, never a file. A broker you set must be under `peerjs.com`, because the phone app's security policy allows only that.

**How do I pair a phone?**
Settings → **Mobile** → **Start pairing**, scan the QR code with the phone's camera, and add the page to your home screen (no app store). Both screens show four emojis; tap **Match** if they agree.

---

## Other

**Can I run it from a USB stick?**
Yes: portable mode. Put `freally-portable.txt` beside the program (or start it with `--portable`). Settings, history, the journal and the rest are kept in `FreallyData` beside it. In portable mode the right-click entries and start at login are refused, since they would point at the stick after it is gone.

**Is there a command line?**
Yes, `freally`: it copies, moves and verifies, plans a job before running it, serves folders (`freally serve`) and imports restic, Borg and Kopia repositories (`freally migrate`).

**Where can I read more?**
[`USER_GUIDE.md`](USER_GUIDE.md), [`PERFORMANCE_TUNING.md`](PERFORMANCE_TUNING.md), [`SECURITY.md`](SECURITY.md), and the documentation page on freallyproducts.com.
