#!/usr/bin/env bash
# The platform crate's wake-lock tests on Linux, with a session bus.
cd /work
eval "$(dbus-launch --sh-syntax)"
cargo test -q -p freally-platform --lib wake_lock 2>&1 | grep -E "test |panicked|test result|error" | head -20
