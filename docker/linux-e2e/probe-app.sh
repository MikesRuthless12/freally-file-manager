#!/usr/bin/env bash
# Does the app's window come up in the test desktop, and does a hand-off
# reach it and copy? (Probe for the Linux end to end.)
#   docker run … -v ffm-linux-e2e-target:/target freally-linux-e2e:latest bash /work/docker/linux-e2e/probe-app.sh
set -u
APP=/target/debug/freally-ui
export HOME=/tmp/pa-home XDG_CONFIG_HOME=/tmp/pa-home/.config XDG_DATA_HOME=/tmp/pa-home/.local/share
export XDG_RUNTIME_DIR=/tmp/pa-run DISPLAY=:97 GDK_BACKEND=x11 RUST_LOG=info
export WEBKIT_DISABLE_COMPOSITING_MODE=1 WEBKIT_DISABLE_DMABUF_RENDERER=1 WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS=1 LIBGL_ALWAYS_SOFTWARE=1
mkdir -p "$XDG_RUNTIME_DIR" "$XDG_CONFIG_HOME/freally-file-manager" /tmp/pa-src /tmp/pa-dst
chmod 700 "$XDG_RUNTIME_DIR"
printf 'one' > /tmp/pa-src/one.txt; printf 'two' > /tmp/pa-src/two.txt
cat > "$XDG_CONFIG_HOME/freally-file-manager/settings.toml" <<'TOML'
[general]
mobile-onboarding-dismissed = true
jobs-at-once = 1
skip-splash = true

[shell]
paste-engine = "freally"
copy-handler-asked = true

[eula]
accepted-version = "2026-07-19"
TOML
Xvfb :97 -screen 0 1400x900x24 -nolisten tcp >/dev/null 2>&1 &
sleep 1
eval "$(dbus-launch --sh-syntax)"
openbox >/dev/null 2>&1 &
sleep 1
echo "== a cold start by a hand-off (no app running)"
"$APP" --handoff copy --destination /tmp/pa-dst -- /tmp/pa-src/one.txt /tmp/pa-src/two.txt >/tmp/pa-app.log 2>&1 &
APPPID=$!
sleep 25
echo "alive: $(kill -0 $APPPID 2>/dev/null && echo yes || echo no)"
echo "windows: $(xdotool search --name 'Freally' 2>/dev/null | while read -r w; do xdotool getwindowname "$w"; done | sort -u | tr '
' '|')"
echo "landed: $(ls /tmp/pa-dst | tr '
' ' ')"
echo "== the app's log (last 40)"
tail -40 /tmp/pa-app.log | cut -c1-220
