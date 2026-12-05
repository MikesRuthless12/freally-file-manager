# Freally File Manager v1.1.0 — Nautilus extension.
#
# Adds "Copy with Freally File Manager" and "Move with Freally File Manager" entries to the
# right-click menu on selected files and folders in GNOME Files
# (Nautilus 3.30+). Phase 7a ships this as a skeleton resource; the
# packaging step (Phase 16, deb/rpm/AppImage postinst) drops it into
# /usr/share/nautilus-python/extensions/ (system-wide) or
# ~/.local/share/nautilus-python/extensions/ (per-user).
#
# Runtime requirements on the target system:
#   - python3-nautilus (>= 3.30, provides the `Nautilus` typelib)
#   - python3-gi (GObject bindings)
#   - `freally` binary in PATH (resolved lazily at click time)
#
# Licence: AGPL-3.0-only (same as the rest of this repo).

import gi

# Nautilus 43+ (GNOME 43 on, Ubuntu 24.04's 46) speaks the 4.0 API and has
# it loaded before the extensions; older ones speak 3.0. Asking for 3.0 on a
# 4.0 Nautilus raised, and the extension never loaded (found 2026-11-17 in
# the Linux end to end, on Nautilus 46).
for _version in ("4.0", "3.0"):
    try:
        gi.require_version("Nautilus", _version)
        break
    except ValueError:
        continue
from gi.repository import GObject, Nautilus  # noqa: E402
import shlex
import subprocess
from urllib.parse import unquote, urlparse


def _uri_to_path(uri: str) -> str:
    """Map a Nautilus `file:///…` URI to a POSIX path."""
    parsed = urlparse(uri)
    if parsed.scheme != "file":
        return ""
    return unquote(parsed.path)


def _spawn_freally(verb: str, paths: list) -> None:
    """Queue a copy or move of the selection with Freally File Manager."""
    _spawn(["freally", "--enqueue", verb, "--", *paths])


def _spawn(argv: list) -> None:
    """Run the `freally` CLI detached, so Nautilus doesn't wait on the GUI:
    stdin/stdout/stderr go to /dev/null, close_fds=True keeps Nautilus's
    fds private, and start_new_session puts Freally File Manager in its own
    process group so a later Nautilus restart does not take it down.
    """
    try:
        subprocess.Popen(
            argv,
            stdin=subprocess.DEVNULL,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            close_fds=True,
            start_new_session=True,
        )
    except FileNotFoundError:
        # `freally` not on PATH — silently fail: the menu item should
        # never have been installed without the app, but we would
        # rather no-op than raise into the Nautilus main loop.
        print("freally: binary not found on PATH; menu click ignored")
    except OSError as exc:
        print("freally: spawn failed: {}".format(shlex.quote(str(exc))))


def _paste_item(folder_path: str):
    """"Paste with Freally File Manager" (owner, 2026-11-17): what the file
    manager's Copy left on the clipboard, into `folder_path`. The app asks
    who copies, or copies at once when it is the default."""
    item = Nautilus.MenuItem(
        name="FreallyMenuProvider::Paste",
        label="Paste with Freally File Manager",
        tip="Paste the copied files with Freally File Manager",
    )
    item.connect("activate", lambda _menu: _spawn(["freally", "--paste", folder_path]))
    return item


class FreallyMenuProvider(GObject.GObject, Nautilus.MenuProvider):
    """Menu provider contributing "Copy with Freally File Manager" and
    "Move with Freally File Manager" to file/folder selections, and "Paste
    with Freally File Manager" to a folder's empty space or one folder.

    Nautilus 43+ (nautilus-python 4) calls these without `window`; older
    ones with it: the last argument is the files (or the folder) either
    way."""

    def get_file_items(self, *args):
        files = args[-1]
        paths = [_uri_to_path(f.get_uri()) for f in files]
        paths = [p for p in paths if p]
        if not paths:
            return []

        copy_item = Nautilus.MenuItem(
            name="FreallyMenuProvider::Copy",
            label="Copy with Freally File Manager",
            tip="Queue a copy job with Freally File Manager",
        )
        copy_item.connect("activate", self._on_copy, paths)

        move_item = Nautilus.MenuItem(
            name="FreallyMenuProvider::Move",
            label="Move with Freally File Manager",
            tip="Queue a move job with Freally File Manager",
        )
        move_item.connect("activate", self._on_move, paths)

        items = [copy_item, move_item]
        if len(files) == 1 and files[0].is_directory():
            items.append(_paste_item(paths[0]))
        return items

    def get_background_items(self, *args):
        # The folder shown is the last argument (Nautilus 3 passes the window
        # first, 4 does not); with none there is nowhere to paste.
        shown = args[-1] if args else None
        folder = _uri_to_path(shown.get_uri()) if shown is not None else None
        return [_paste_item(folder)] if folder else []

    def _on_copy(self, _menu, paths):
        _spawn_freally("copy", paths)

    def _on_move(self, _menu, paths):
        _spawn_freally("move", paths)
