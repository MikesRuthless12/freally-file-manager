#!/usr/bin/env bash
# Linux parity run. Mirrors the gates in `.github/workflows/ci.yml`.
#
# Every step reports its own exit code and the script keeps going, so one
# failure does not hide the others — the same reasoning `scripts/ci-local.mjs`
# uses. The final EXITCODE line is what a watcher should assert on; never
# infer success from the absence of error lines.
set -uo pipefail

cd /work

# Temp files on a Linux file system: /work is the Windows host's folder, a
# mount without Linux's inode flags (a test of them read ENOTTY, 2026-12-06).
# The target volume is the container's own ext4.
if [ -n "${CARGO_TARGET_DIR:-}" ]; then
  export TMPDIR="${CARGO_TARGET_DIR}/tmp"
  mkdir -p "$TMPDIR"
fi

echo "=== rustc / cargo ==="
rustc --version
cargo --version
id
echo

# Root bypasses file permissions, so tests that assert a read-only target
# fails would instead pass silently and report a false failure. The image
# runs as uid 1000 for that reason; refuse to run as root rather than
# produce a result that disagrees with CI.
if [ "$(id -u)" = "0" ]; then
  echo "ERROR: running as root — permission-dependent tests will report"
  echo "false failures. Rebuild the image (it sets USER 1000:1000) or pass"
  echo "--user 1000:1000."
  echo "EXITCODE=1"
  exit 1
fi

FAILED=0
GATES=0
REDS=0
# Each gate ends with its fleet report line (`✓ pass  <name>  <secs>s`), which
# `C:\Users\miken\.claude\ci-gates.mjs` reads to report the run gate by gate
# against the last one (the owner, 2026-10-24).
step() {
  local name="$1"; shift
  # `-e ONLY="clippy,test"`: only those gates, so the red ones re-run by
  # themselves (the fleet's rule).
  if [ -n "${ONLY:-}" ] && [[ ",${ONLY}," != *",${name},"* ]]; then return 0; fi
  echo "=== ${name} ==="
  local t0=$SECONDS
  "$@"
  local code=$?
  local secs=$((SECONDS - t0))
  echo "--- ${name} exit=${code}"
  GATES=$((GATES + 1))
  if [ "${code}" -ne 0 ]; then
    FAILED=1
    REDS=$((REDS + 1))
    echo "✗ FAIL  ${name}  ${secs}s"
  else
    echo "✓ pass  ${name}  ${secs}s"
  fi
  echo
}

# `--locked` so a container run can never rewrite Cargo.lock for the host.
# First: Tauri validates bundle.externalBin inside the freally-ui build
# script, so clippy and test both fail with "resource path ... does not
# exist" until the privileged helper is staged beside it.
step "stage-helper" cargo run --locked -p xtask -- stage-helper --target x86_64-unknown-linux-gnu

step "fmt"          cargo fmt --all -- --check
step "clippy"       cargo clippy --locked --workspace --all-targets -- -D warnings
step "i18n-lint"    cargo run --locked -p xtask -- i18n-lint
step "overlay-lint" cargo run --locked -p xtask -- overlay-lint

# The point of this harness: the full suite, including the Unix-gated
# tests that never build on Windows.
step "test"         cargo test --locked --workspace --no-fail-fast

# THE WEBKIT LEG (roadmap 17.5l): every feature once in WebKit, on the
# interface as it ships. Only at the RC marks (v1.0.0-rc, v2.0.0-rc), the
# owner's word: RUN_WEBKIT=1. A red test is re-run by itself with
# WEBKIT_GREP="@copy.drop|@history.list".
if [ "${RUN_WEBKIT:-0}" = "1" ]; then
  webkit() {
    cd /work/apps/freally-ui || return 1
    # the pnpm the lockfile was made with (as docker/linux-e2e/run.sh does)
    corepack prepare pnpm@10.34.5 --activate || return 1
    # node_modules is the container's own volume (README), never the host's
    CI=true pnpm install --frozen-lockfile || return 1
    if [ -n "${WEBKIT_GREP:-}" ]; then
      pnpm exec playwright test -c playwright.webkit.config.ts --grep "${WEBKIT_GREP}"
    else
      pnpm exec playwright test -c playwright.webkit.config.ts
    fi
  }
  step "e2e (Playwright, WebKit)" webkit
  cd /work
else
  echo "=== e2e (Playwright, WebKit) ==="
  echo "SKIP: the WebKit leg runs at the RC marks only (RUN_WEBKIT=1), the owner's word"
  echo
fi

echo "ci:linux: $((GATES - REDS)) of ${GATES} gates green"
echo "EXITCODE=${FAILED}"
