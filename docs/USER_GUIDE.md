# Freally File Manager — User Guide

Everything an end user needs to know — install, copy, verify, secure
delete, and live with the app across Windows, macOS, and Linux.

> **Status** — Phase 18 (1.0 polish). Screenshots and the 60-second
> demo GIF are captured during the release checklist run (see
> [`RELEASE_CHECKLIST.md`](RELEASE_CHECKLIST.md)).

---

## 1. Installing

| Platform | Recommended channel            | One-liner                                        |
| -------- | ------------------------------ | ------------------------------------------------ |
| Windows  | winget                         | `winget install Freally.Freally`               |
| macOS    | Homebrew cask                  | `brew tap freally/freally && brew install --cask freally` |
| Linux    | AppImage (universal)           | Download from [Releases](https://github.com/MikesRuthless12/freally-file-manager/releases) |
| Linux    | deb (Ubuntu / Debian)          | `sudo apt install ./freally-ui_<ver>_amd64.deb` |
| Linux    | rpm (Fedora / openSUSE)        | `sudo dnf install ./freally-ui-<ver>.x86_64.rpm` |
| Arch     | AUR                            | `yay -S freally-bin`                            |
| Flatpak  | Flathub                        | `flatpak install flathub com.freally.filemanager`  |

All installers are **unsigned** at the current Phase 16 release
cadence. That means:

- **Windows.** SmartScreen will show a "Windows protected your PC"
  dialog on first launch. Click **More info → Run anyway**. After
  ~100 downloads Microsoft's reputation service will clear the
  binary and the warning disappears. (Signing upgrade path:
  [`SIGNING_UPGRADE.md`](SIGNING_UPGRADE.md).)
- **macOS.** Gatekeeper refuses double-click launch the first time.
  **Right-click → Open → Open** to whitelist the bundle; subsequent
  launches are silent. Homebrew cask auto-clears the quarantine
  flag so `brew install --cask freally` is friction-free.
- **Linux.** Distros trust signed artifacts via the GPG key the
  project publishes; unsigned AppImages just run. On SELinux-enforcing
  systems make the AppImage executable with `chmod +x`.

---

## 2. Your first copy

1. Launch Freally File Manager. The window is 1120 × 640 by default;
   resize to taste (minimum 960 × 420).
2. **Drag and drop** one or more files / folders onto the window,
   *or* click **Add files** / **Add folders** in the header.
3. The drop-staging dialog appears:
   - **Destination.** Pick any folder via the native picker. You can
     change the destination later; it's cached per drop.
   - **Operation.** Copy (default) or Move.
   - **Collision.** What to do if a file already exists at the
     destination: *Keep both*, *Skip*, *Overwrite*,
     *Overwrite if newer*, *Ask every time*.
   - **Order.** Rearrange the source list by name / size asc / desc,
     or drag manually. Files come before folders (files-first
     grouping is enforced even across manual drags).
4. Hit **Start copying** / **Start moving**.

The queue view takes over. One row per source. Each row shows:

- A 36 px circular progress ring — filled as bytes land at the
  destination.
- The file's system icon.
- `source path → destination path` (truncated middle).
- `bytes copied / total`, live speed (MiB/s), and ETA.
- A state badge: `Queued` / `Running` / `Paused` / `Done` /
  `Failed` / `Cancelled`.

Right-click any row for the context menu (pause, resume, cancel,
remove, reveal source, reveal destination, open details drawer).
Double-click opens the details drawer directly.

---

## 3. Activity panel

The bottom half of the main window is the **Activity panel** — one
row per file the engine touches. Rows appear as the walker
enumerates. On trees over 250 000 files the activity panel stops
adding rows (to stay responsive on 4 GB systems) but the queue
progress keeps counting — the limit is cosmetic only.

Each activity row carries its own state badge:

| Badge       | Meaning                                                   |
| ----------- | --------------------------------------------------------
⟦RECOVERY: 16384 bytes of this file could not be recovered here⟧
  and is hard-coded off (a hand-edited `settings.toml` cannot
  enable it — the field is `#[serde(skip_deserializing)]`).
- **No network calls** during copy / move / verify / shred.
- **Opt-in update check.** Disabled via a single toggle; manifest
  fetch on launch only, throttled to 24 h.
- **Logs never include file contents.** Paths and hashes may
  appear in log lines; hash sidecars use job-root-relative paths
  only.

---

## 15. Where to next

- Troubleshooting specifics → [`FAQ.md`](FAQ.md)
- Building from source → [`DEVELOPER_GUIDE.md`](DEVELOPER_GUIDE.md)
- Security posture → [`SECURITY.md`](SECURITY.md)
- Signing upgrade path → [`SIGNING_UPGRADE.md`](SIGNING_UPGRADE.md)
- File an issue → https://github.com/MikesRuthless12/freally-file-manager/issues
