#!/usr/bin/env python3
"""The copy handler on Linux, end to end, on a virtual screen.

Owner, 2026-11-17: "let's code the nautilus stuff now"; "you being able to
test the linux version in docker". Run by docker/linux-e2e/run.sh with the
debug app it builds:

  1. Nautilus's right-click "Paste with Freally File Manager" (the
     nautilus-python extension, packaging/linux/nautilus): files copied in
     Nautilus land in the folder through Freally, Freally being the default.
  2. Ctrl+V in Nemo (full-path titles on): the copy handler's loader
     (`--copy-handler`, freally-paste-catch) catches the key; Freally copies;
     Nemo pastes nothing itself.
  3. Ctrl+V in Nautilus: caught too (Nautilus pastes nothing); its title
     shows no path, so Freally is handed the files to ask where.

Every step prints PASS or FAIL with why; the exit code is the failures.
"""

import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

APP = Path(sys.argv[1]).resolve()
HOME = Path("/tmp/e2e-home")
SRC = Path("/tmp/e2e-src")
FAILURES = []


def say(msg):
    print(msg, flush=True)


def check(name, ok, why=""):
    say(f"{'PASS' if ok else 'FAIL'}  {name}{'' if ok else '  -- ' + why}")
    if not ok:
        FAILURES.append(name)


def wait(pred, secs=30, step=0.25):
    end = time.time() + secs
    while time.time() < end:
        if pred():
            return True
        time.sleep(step)
    return False


def run(*cmd, **kw):
    return subprocess.run(cmd, capture_output=True, text=True, env=ENV, **kw)


def spawn(*cmd):
    return subprocess.Popen(cmd, env=ENV, stdout=subprocess.DEVNULL, stderr=LOG, start_new_session=True)


# ---------------------------------------------------------------- session
shutil.rmtree(HOME, ignore_errors=True)
HOME.mkdir(parents=True)
LOG = open("/tmp/e2e-apps.log", "w")
ENV = dict(os.environ)
ENV.update(
    HOME=str(HOME),
    XDG_CONFIG_HOME=str(HOME / ".config"),
    XDG_DATA_HOME=str(HOME / ".local/share"),
    XDG_RUNTIME_DIR="/tmp/e2e-run",
    DISPLAY=":99",
    GDK_BACKEND="x11",
    NO_AT_BRIDGE="0",
    # WebKitGTK in a container: no GPU, no namespaces for its sandbox.
    WEBKIT_DISABLE_COMPOSITING_MODE="1",
    WEBKIT_DISABLE_DMABUF_RENDERER="1",
    WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS="1",
    LIBGL_ALWAYS_SOFTWARE="1",
    PATH=f"/tmp/e2e-bin:{os.environ['PATH']}",
)
Path("/tmp/e2e-run").mkdir(mode=0o700, exist_ok=True)
Path("/tmp/e2e-bin").mkdir(exist_ok=True)
# The extension and the desktop entries start "freally": the app.
link = Path("/tmp/e2e-bin/freally")
link.unlink(missing_ok=True)
link.symlink_to(APP)

xvfb = spawn("Xvfb", ":99", "-screen", "0", "1600x1000x24", "-nolisten", "tcp")
wait(lambda: run("xdpyinfo").returncode == 0 if shutil.which("xdpyinfo") else Path("/tmp/.X11-unix/X99").exists(), 15)
bus = run("dbus-launch", "--sh-syntax").stdout
for line in bus.splitlines():
    if "=" in line and line.startswith("DBUS_"):
        key, value = line.split("=", 1)
        ENV[key] = value.rstrip(";").strip("'")
spawn("openbox")
time.sleep(1)

# Freally's settings: the default copy handler, the licence accepted, the
# first-start questions answered (they would wait for a click).
config = HOME / ".config" / "freally-file-manager"
config.mkdir(parents=True, exist_ok=True)
(config / "settings.toml").write_text(
    "[general]\nmobile-onboarding-dismissed = true\njobs-at-once = 1\n\n"
    "[shell]\npaste-engine = \"freally\"\ncopy-handler-asked = true\n\n"
    "[eula]\naccepted-version = \"2026-07-19\"\n"
)

# The nautilus-python extension, where Nautilus loads it.
ext = HOME / ".local/share/nautilus-python/extensions"
ext.mkdir(parents=True, exist_ok=True)
shutil.copy("/work/packaging/linux/nautilus/freally_nautilus.py", ext / "freally_nautilus.py")

# Two files to copy.
shutil.rmtree(SRC, ignore_errors=True)
SRC.mkdir()
for name, body in (("alpha.txt", "alpha"), ("beta.txt", "beta beta")):
    (SRC / name).write_text(body)


def files_on_clipboard(paths):
    """What a file manager's Copy leaves: GNOME's list, served as text too
    (the app reads either)."""
    body = "copy\n" + "\n".join(f"file://{p}" for p in paths)
    proc = subprocess.Popen(["xclip", "-selection", "clipboard", "-loops", "0"], stdin=subprocess.PIPE, env=ENV,
                            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
    proc.stdin.write(body.encode())
    proc.stdin.close()
    time.sleep(0.5)
    return proc


def window_of(name_part, secs=30):
    found = []

    def look():
        out = run("xdotool", "search", "--onlyvisible", "--name", name_part).stdout.split()
        if out:
            found.append(out[-1])
            return True
        return False

    return found[0] if wait(look, secs) else None


def landed(dest):
    return sorted(p.name for p in dest.iterdir()) if dest.exists() else []


# ------------------------------------------- 1. Nautilus's Paste with Freally
def atspi_click_menu_item(label, secs=15):
    """Click a context-menu entry by its name over AT-SPI (GTK 4's menus)."""
    code = f"""
import sys, time, pyatspi
end = time.time() + {secs}
while time.time() < end:
    for app in pyatspi.Registry.getDesktop(0):
        if app is None:
            continue
        hit = pyatspi.findDescendant(app, lambda n: n is not None and n.name == {label!r})
        if hit is not None:
            action = hit.queryAction()
            action.doAction(0)
            sys.exit(0)
    time.sleep(0.3)
sys.exit(1)
"""
    return run("python3", "-c", code).returncode == 0


dest1 = Path("/tmp/e2e-dest/menu")
dest1.mkdir(parents=True, exist_ok=True)
clip = files_on_clipboard([SRC / "alpha.txt", SRC / "beta.txt"])
nautilus = spawn("nautilus", "--new-window", str(dest1))
win = window_of("menu")
check("Nautilus opens on the folder", win is not None, "no Nautilus window")
if win:
    run("xdotool", "windowactivate", "--sync", win)
    geo = run("xdotool", "getwindowgeometry", "--shell", win).stdout
    g = dict(line.split("=") for line in geo.split() if "=" in line)
    # Its empty space: low in the middle of the window.
    run("xdotool", "mousemove", "--window", win, str(int(g["WIDTH"]) // 2), str(int(g["HEIGHT"]) - 120))
    run("xdotool", "click", "3")
    clicked = atspi_click_menu_item("Paste with Freally File Manager")
    check("Nautilus's right-click menu offers Paste with Freally File Manager", clicked, "no such entry (is nautilus-python loaded?)")
    if clicked:
        ok = wait(lambda: landed(dest1) == ["alpha.txt", "beta.txt"], 60)
        check("Paste with Freally: Freally copies both files into the folder", ok, f"landed: {landed(dest1)}")
clip.terminate()
run("pkill", "-f", "nautilus")
time.sleep(1)

# ------------------------------------------ 2. Ctrl+V in Nemo, caught
loader = spawn(str(APP), "--copy-handler")
time.sleep(2)
check("the copy handler's loader runs", loader.poll() is None, "it ended at once (see /tmp/e2e-apps.log)")

dest2 = Path("/tmp/e2e-dest/nemo")
dest2.mkdir(parents=True, exist_ok=True)
run("gsettings", "set", "org.nemo.preferences", "show-full-path-titles", "true")
clip = files_on_clipboard([SRC / "alpha.txt", SRC / "beta.txt"])
nemo = spawn("nemo", "--no-desktop", str(dest2))
win = window_of(str(dest2))
check("Nemo opens, its title the full path", win is not None, "no Nemo window titled with the path")
if win:
    run("xdotool", "windowactivate", "--sync", win)
    time.sleep(0.5)
    run("xdotool", "key", "--clearmodifiers", "ctrl+v")
    ok = wait(lambda: landed(dest2) == ["alpha.txt", "beta.txt"], 60)
    check("Ctrl+V in Nemo: caught and copied by Freally", ok, f"landed: {landed(dest2)}")
    time.sleep(3)
    check("Nemo pasted nothing itself (no second copies)", landed(dest2) == ["alpha.txt", "beta.txt"], f"landed: {landed(dest2)}")
clip.terminate()
run("pkill", "-f", "nemo")

# ---------------------------------------- 3. Ctrl+V in Nautilus, caught
dest3 = Path("/tmp/e2e-dest/caught")
dest3.mkdir(parents=True, exist_ok=True)
clip = files_on_clipboard([SRC / "alpha.txt"])
before = run("pgrep", "-af", "freally").stdout
nautilus = spawn("nautilus", "--new-window", str(dest3))
win = window_of("caught")
if win:
    run("xdotool", "windowactivate", "--sync", win)
    time.sleep(0.5)
    run("xdotool", "key", "--clearmodifiers", "ctrl+v")
    handed = wait(lambda: "--enqueue copy" in run("pgrep", "-af", "freally").stdout
                  or "--handoff copy" in run("pgrep", "-af", "freally").stdout, 15, 0.1)
    time.sleep(3)
    check("Ctrl+V in Nautilus: Nautilus pastes nothing itself", landed(dest3) == [], f"landed: {landed(dest3)}")
    check("Ctrl+V in Nautilus: the files are handed to Freally", handed or before != run("pgrep", "-af", "freally").stdout,
          "no hand-off seen")
clip.terminate()

for proc in (loader,):
    proc.terminate()
run("pkill", "-f", "freally-ui")
run("pkill", "-f", "nautilus")
xvfb.terminate()
say(f"\n{len(FAILURES)} failed" if FAILURES else "\nall passed")
if FAILURES:
    say(open("/tmp/e2e-apps.log").read()[-4000:])
sys.exit(len(FAILURES))
