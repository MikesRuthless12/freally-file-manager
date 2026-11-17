#!/usr/bin/env bash
# The Nemo step alone: the copy handler's loader, files on the clipboard,
# Ctrl+V in Nemo; what is running after, what the loader said, what landed.
set -u
APP=/target/debug/freally-ui
export HOME=/tmp/pn-home XDG_CONFIG_HOME=/tmp/pn-home/.config XDG_DATA_HOME=/tmp/pn-home/.local/share
export XDG_RUNTIME_DIR=/tmp/pn-run DISPLAY=:96 GDK_BACKEND=x11 RUST_LOG=info
export WEBKIT_DISABLE_COMPOSITING_MODE=1 WEBKIT_DISABLE_DMABUF_RENDERER=1 WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS=1 LIBGL_ALWAYS_SOFTWARE=1
mkdir -p "$XDG_RUNTIME_DIR" "$XDG_CONFIG_HOME/freally-file-manager" /tmp/pn-src /tmp/pn-dst
chmod 700 "$XDG_RUNTIME_DIR"
printf 'alpha' > /tmp/pn-src/alpha.txt; printf 'beta' > /tmp/pn-src/beta.txt
cat > "$XDG_CONFIG_HOME/freally-file-manager/settings.toml" <<'TOML'
[general]
mobile-onboarding-dismissed = true
skip-splash = true

[shell]
paste-engine = "freally"
copy-handler-asked = true

[eula]
accepted-version = "2026-07-19"
TOML
Xvfb :96 -screen 0 1400x900x24 -nolisten tcp >/dev/null 2>&1 &
sleep 1
eval "$(dbus-launch --sh-syntax)"
openbox >/dev/null 2>&1 &
sleep 1
"$APP" --copy-handler >/tmp/pn-loader.log 2>&1 &
sleep 2
printf 'copy\nfile:///tmp/pn-src/alpha.txt\nfile:///tmp/pn-src/beta.txt' | xclip -selection clipboard -loops 0 &
sleep 0.5
gsettings set org.nemo.preferences show-full-path-titles true 2>/dev/null
nemo --no-desktop /tmp/pn-dst >/dev/null 2>&1 &
for i in $(seq 1 30); do W=$(xdotool search --onlyvisible --name pn-dst 2>/dev/null | tail -1); [ -n "$W" ] && break; sleep 1; done
echo "nemo window: ${W:-none}  title: $(xdotool getwindowname "$W" 2>/dev/null)"
echo "active before: $(xdotool getactivewindow getwindowname 2>/dev/null)"
xdotool windowactivate --sync "$W"
sleep 0.5
echo "active now: $(xdotool getactivewindow getwindowname 2>/dev/null)"
xdotool key --clearmodifiers ctrl+v
sleep 4
echo "== processes"
pgrep -af freally | cut -c1-160
sleep 12
echo "landed: $(ls /tmp/pn-dst | tr '\n' ' ')"
echo "== the loader said"
tail -20 /tmp/pn-loader.log | cut -c1-200
