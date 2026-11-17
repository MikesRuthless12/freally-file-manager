#!/usr/bin/env bash
# A quick look inside the Linux test desktop when the Nautilus step fails:
# the versions, whether Nautilus loads the extension, what AT-SPI sees.
#   docker run … freally-linux-e2e:latest bash /work/docker/linux-e2e/probe.sh
set -u
export HOME=/tmp/probe-home XDG_DATA_HOME=/tmp/probe-home/.local/share XDG_CONFIG_HOME=/tmp/probe-home/.config
export XDG_RUNTIME_DIR=/tmp/probe-run DISPLAY=:98 GDK_BACKEND=x11 NO_AT_BRIDGE=0
mkdir -p "$XDG_RUNTIME_DIR" "$XDG_DATA_HOME/nautilus-python/extensions" /tmp/probe-dir
chmod 700 "$XDG_RUNTIME_DIR"
cp /work/packaging/linux/nautilus/freally_nautilus.py "$XDG_DATA_HOME/nautilus-python/extensions/"
echo "== versions"
nautilus --version 2>&1 | head -1
dpkg -l python3-nautilus nautilus 2>/dev/null | awk '/^ii/ {print $2, $3}'
ls /usr/lib/x86_64-linux-gnu/nautilus/extensions-4/ 2>&1 | head
echo "== the extension imports"
python3 - <<'PY'
import sys
sys.path.insert(0, "/tmp/probe-home/.local/share/nautilus-python/extensions")
try:
    import gi
    gi.require_version("Nautilus", "4.0")  # as Nautilus 46 has it before the extensions
    from gi.repository import Nautilus
    print("Nautilus typelib:", Nautilus._version)
    import freally_nautilus as m
    names = [n for n in dir(m) if not n.startswith("_")]
    print("module names:", names)
    for n in names:
        obj = getattr(m, n)
        if isinstance(obj, type) and issubclass(obj, Nautilus.MenuProvider):
            print("menu provider:", n)
except Exception as e:
    import traceback; traceback.print_exc()
PY
Xvfb :98 -screen 0 1400x900x24 -nolisten tcp >/dev/null 2>&1 &
sleep 1
eval "$(dbus-launch --sh-syntax)"
/usr/libexec/at-spi-bus-launcher --launch-immediately >/dev/null 2>&1 &
sleep 1
dbus-send --session --print-reply --dest=org.a11y.Bus /org/a11y/bus org.freedesktop.DBus.Properties.Set string:org.a11y.Status string:IsEnabled variant:boolean:true >/dev/null 2>&1 && echo "a11y enabled"
export GTK_A11Y=atspi
openbox >/dev/null 2>&1 &
sleep 1
echo "== nautilus, with nautilus-python's debug output"
NAUTILUS_PYTHON_DEBUG=misc nautilus --new-window /tmp/probe-dir >/tmp/probe-nautilus.log 2>&1 &
sleep 6
grep -iE "freally|python|extension|error|warn" /tmp/probe-nautilus.log | head -20
echo "== what AT-SPI sees"
python3 - <<'PY'
import pyatspi
desk = pyatspi.Registry.getDesktop(0)
print("apps:", [a.name for a in desk if a is not None])
PY
echo "== the window"
xdotool search --onlyvisible --name probe-dir 2>&1 | head -3
sleep 6
echo "== processes"
ps -eo comm,args | grep -E "at-spi|nautilus|registryd|dbus" | grep -v grep | cut -c1-120
echo "== windows"
xdotool search --name '.' 2>/dev/null | while read -r w; do xdotool getwindowname "$w" 2>/dev/null; done | sort -u | head -12
echo "== AT-SPI again"
python3 -c "import pyatspi; d=pyatspi.Registry.getDesktop(0); print('apps:', [a.name for a in d if a is not None])"
echo "== nautilus log"
head -20 /tmp/probe-nautilus.log
echo "== the folder's menu (Shift+F10), its labels"
W=$(xdotool search --onlyvisible --name probe-dir 2>/dev/null | tail -1)
xdotool windowactivate --sync "$W"; sleep 0.5
eval "$(xdotool getwindowgeometry --shell "$W")"
xdotool mousemove --window "$W" $((WIDTH / 2)) $((HEIGHT - 120)) click 1; sleep 0.4
xdotool key --clearmodifiers shift+F10; sleep 2
python3 - <<'PY'
import pyatspi
for app in pyatspi.Registry.getDesktop(0):
    if app is None or "autilus" not in (app.name or ""):
        continue
    names = sorted({n.name for n in pyatspi.findAllDescendants(app, lambda n: n is not None and n.getRoleName() in ("label", "menu item")) if n.name})
    print("labels:", " | ".join(names[:80]))
PY
echo "== nautilus-python said"
grep -i "python\|freally" /tmp/probe-nautilus.log | head -10
