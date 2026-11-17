// Freally File Manager v1.0.0 — Finder Sync Extension.
//
// Registers "Copy with Freally File Manager" and "Move with Freally File Manager" in the
// Finder context menu (right-click on a selection) and in the Finder
// toolbar. Every action spawns the app binary with the same argv the
// Phase 7a CLI parser expects:
//
//     freally --enqueue <copy|move> -- <paths…>
//
// The extension lives in a .appex bundle embedded inside the main
// `Freally File Manager v1.0.0.app` (see packaging/macos/scripts/bundle-appex.sh).
// macOS loads the bundle in a sandboxed XPC process; the spawned
// `freally` child runs in the user's session, and the Phase 7a
// single-instance plumbing hands its argv to the live app instance.

import Cocoa
import FinderSync

// MARK: - Constants

/// Where the Finder Sync extension looks for the app binary.
/// Packaging symlinks `/usr/local/bin/freally` → the app's
/// Contents/MacOS/freally binary on install (also via Homebrew cask).
/// Falls back to the PATH resolution inside Process via /usr/bin/env.
private let FreallyBinaryCandidates: [String] = [
    "/usr/local/bin/freally",
    "/opt/homebrew/bin/freally",
    "/Applications/Freally File Manager v1.0.0.app/Contents/MacOS/freally",
]

/// Root the sync watches. `/` covers every local volume; macOS scopes
/// the extension to the user's own session regardless.
private let syncRootURL = URL(fileURLWithPath: "/")

// MARK: - Principal class

@objc(FreallyFinderSync)
final class FreallyFinderSync: FIFinderSync {
    override init() {
        super.init()

        // Tell Finder we want to hear about every local directory —
        // otherwise our menu builder is never called for items
        // outside a registered root. The badge registration is
        // intentionally empty; we add no badges in 0.x.
        FIFinderSyncController.default().directoryURLs = [syncRootURL]
    }

    // MARK: - Menu builder

    override func menu(for menuKind: FIMenuKind) -> NSMenu {
        let menu = NSMenu(title: "Freally File Manager")
        switch menuKind {
        case .contextualMenuForItems, .contextualMenuForContainer, .toolbarItemMenu:
            let copyItem = NSMenuItem(
                title: "Copy with Freally File Manager",
                action: #selector(copyAction(_:)),
                keyEquivalent: ""
            )
            copyItem.image = NSImage(
                systemSymbolName: "doc.on.doc",
                accessibilityDescription: "Copy"
            )

            let moveItem = NSMenuItem(
                title: "Move with Freally File Manager",
                action: #selector(moveAction(_:)),
                keyEquivalent: ""
            )
            moveItem.image = NSImage(
                systemSymbolName: "arrow.right.doc.on.clipboard",
                accessibilityDescription: "Move"
            )

            menu.addItem(copyItem)
            menu.addItem(moveItem)

            // "Paste with Freally File Manager" (owner, 2026-11-17): what
            // Finder's Copy left on the pasteboard, into the folder the
            // menu is on (its empty space, or one folder picked). The app
            // asks who copies, or copies at once when it is the default.
            if menuKind == .contextualMenuForContainer || pasteFolder() != nil {
                let pasteItem = NSMenuItem(
                    title: "Paste with Freally File Manager",
                    action: #selector(pasteAction(_:)),
                    keyEquivalent: ""
                )
                pasteItem.image = NSImage(
                    systemSymbolName: "doc.on.clipboard",
                    accessibilityDescription: "Paste"
                )
                menu.addItem(pasteItem)
            }

        case .contextualMenuForSidebar:
            // Sidebar right-click doesn't surface our entries today —
            // users treat sidebar items as mount-points, not transfer
            // sources. Return an empty menu so macOS's default menu
            // still shows.
            break
        @unknown default:
            break
        }
        return menu
    }

    // MARK: - Actions

    @objc func copyAction(_ sender: AnyObject?) {
        spawn(verb: "copy")
    }

    @objc func moveAction(_ sender: AnyObject?) {
        spawn(verb: "move")
    }

    @objc func pasteAction(_ sender: AnyObject?) {
        guard let folder = pasteFolder(), let binary = resolveBinary() else {
            NSLog("freally-finder-sync: no folder or no freally binary; ignoring paste")
            return
        }
        let process = Process()
        process.executableURL = URL(fileURLWithPath: binary)
        process.arguments = ["--paste", folder.path]
        process.standardInput = FileHandle.nullDevice
        process.standardOutput = FileHandle.nullDevice
        process.standardError = FileHandle.nullDevice
        do {
            try process.run()
        } catch {
            NSLog("freally-finder-sync: failed to spawn \(binary): \(error)")
        }
    }

    /// The folder a paste goes into: the one picked, when exactly one
    /// folder is; otherwise the window's own (its empty space).
    private func pasteFolder() -> URL? {
        let controller = FIFinderSyncController.default()
        if let picked = controller.selectedItemURLs(), picked.count == 1,
           (try? picked[0].resourceValues(forKeys: [.isDirectoryKey]).isDirectory) == true {
            return picked[0]
        }
        return controller.targetedURL()
    }

    // MARK: - Private

    /// Resolve the Freally File Manager binary and launch it detached with the
    /// current selection.
    private func spawn(verb: String) {
        let controller = FIFinderSyncController.default()
        guard let urls = controller.selectedItemURLs(), !urls.isEmpty else {
            NSLog("freally-finder-sync: no selection; ignoring \(verb)")
            return
        }
        guard let binary = resolveBinary() else {
            NSLog("freally-finder-sync: no freally binary on PATH or in known locations")
            return
        }

        let process = Process()
        process.executableURL = URL(fileURLWithPath: binary)
        var args = ["--enqueue", verb, "--"]
        args.append(contentsOf: urls.map { $0.path })
        process.arguments = args
        process.standardInput = FileHandle.nullDevice
        process.standardOutput = FileHandle.nullDevice
        process.standardError = FileHandle.nullDevice

        do {
            try process.run()
        } catch {
            NSLog("freally-finder-sync: failed to spawn \(binary): \(error)")
        }
    }

    /// Pick the first existing binary from the candidate list.
    /// Returns nil if none are found; callers log and abort.
    private func resolveBinary() -> String? {
        let fm = FileManager.default
        for candidate in FreallyBinaryCandidates {
            if fm.isExecutableFile(atPath: candidate) {
                return candidate
            }
        }
        return nil
    }
}
