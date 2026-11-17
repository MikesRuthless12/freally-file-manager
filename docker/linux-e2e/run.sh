#!/usr/bin/env bash
# Build the Linux app in the container and drive the copy handler end to
# end on a virtual screen (docker/linux-e2e/nautilus_e2e.py).
#
#   MSYS_NO_PATHCONV=1 docker run --rm --memory 7424m --name ffm-linux-e2e \
#     -v "<repo>:/work" -v ffm-linux-e2e-target:/target \
#     -v ffm-linux-e2e-cargo:/usr/local/cargo/registry \
#     -v ffm-linux-e2e-node:/work/apps/freally-ui/node_modules \
#     -v ffm-linux-e2e-pnpm:/root/.local/share/pnpm \
#     -e CARGO_TARGET_DIR=/target freally-linux-e2e:latest bash /work/docker/linux-e2e/run.sh
set -uo pipefail
cd /work

step() {
  local name="$1"; shift
  local started=$SECONDS
  echo "::: $name"
  "$@"
  local code=$?
  echo "::: $name -> exit $code ($((SECONDS - started)) s)"
  return $code
}

export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}"
# Tauri's CLI reads CI as its --ci flag: true or false, never 1.
export CI=true
# The pnpm the lockfile was made with (Windows' own, 10.34.5): Corepack's
# latest (12) no longer reads package.json's pnpm.overrides and refuses the
# frozen lockfile (found 2026-11-17).
step "pnpm 10.34.5" corepack prepare pnpm@10.34.5 --activate || exit 1
step "front-end deps" bash -c "cd apps/freally-ui && pnpm install --frozen-lockfile" || exit 1
step "stage-helper" cargo run --locked -q -p xtask -- stage-helper --target x86_64-unknown-linux-gnu || exit 1
step "build the app (debug, its front end embedded)" bash -c "cd apps/freally-ui && pnpm tauri build --debug --no-bundle" || exit 1
step "the copy handler, end to end" python3 docker/linux-e2e/nautilus_e2e.py "$CARGO_TARGET_DIR/debug/freally-ui"
