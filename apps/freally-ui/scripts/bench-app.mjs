#!/usr/bin/env node
/**
 * The app's own benchmark: the same tree of files copied three ways, timed
 * the same way, so the number reported is what the **app** does, not only
 * what the engine can do.
 *
 *   1. `robocopy`               the system's own copier, the yardstick;
 *   2. the bare engine          `freally copy`, what `xtask bench` and
 *                               `COMPETITOR-TEST.md` have always timed;
 *   3. the release app          the real window, its real bridge, its
 *                               history, journal and activity list, driven
 *                               over WebView2's DevTools on a scratch profile.
 *
 * Why it exists (the owner, 2026-11-16: *"the benchmarks are lying on my
 * machine where they once said that they were copying a lot of files fast,
 * they no longer are"*): the engine's benchmarks never went through the
 * app's runner, which wrote a history row and sent four events to the window
 * for every copied file. The engine's number said nothing about a folder of
 * small files copied in the app. This one does, and holds the two together:
 * `--min-ratio` fails the run when the app falls behind the engine.
 *
 * Usage: node scripts/bench-app.mjs [--workload=small|mixed|large|all]
 *          [--files=N] [--label=<name>] [--no-app] [--min-ratio=0.5]
 *          [--exe=<another build of the app>]
 *
 * Needs the release build: `pnpm tauri build --target x86_64-pc-windows-msvc
 * --no-bundle` and `cargo build --release --target x86_64-pc-windows-msvc -p
 * freally-cli`. Windows only (the app is driven over WebView2).
 */

import { spawnSync } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import {
  existsSync,
  mkdirSync,
  readdirSync,
  rmSync,
  statSync,
  writeFileSync,
} from 'node:fs';
import { basename, join } from 'node:path';
import { argv, exit, platform } from 'node:process';

import { emptied, invoke, mainWindow, releaseDir, scratchDir, startApp } from './lib/app.mjs';

if (platform !== 'win32') {
  console.log(
    `bench-app: SKIPPED — the app is driven over WebView2's DevTools, on Windows only (this is ${platform})`,
  );
  exit(0);
}

const flag = (name, fallback) => {
  const hit = argv.find((a) => a === `--${name}` || a.startsWith(`--${name}=`));
  if (!hit) return fallback;
  return hit.includes('=') ? hit.slice(hit.indexOf('=') + 1) : true;
};

const KIB = 1024;
const MIB = 1024 * KIB;

/** The trees. Each file's bytes are random and its own, so nothing compresses or dedups. */
const WORKLOADS = {
  // The owner's case: a lot of small files.
  small: { files: 10_000, sizes: [4 * KIB] },
  // A working folder: documents, pictures, a few larger files.
  mixed: { files: 1_200, sizes: [16 * KIB, 128 * KIB, 1 * MIB] },
  // What the old benchmarks timed: a few large files.
  large: { files: 2, sizes: [512 * MIB] },
};

const which = String(flag('workload', 'small'));
const names = which === 'all' ? Object.keys(WORKLOADS) : which.split(',');
const label = String(flag('label', 'run'));
const withApp = !flag('no-app', false);
const minRatio = Number(flag('min-ratio', 0));
const filesOverride = Number(flag('files', 0));
/** Another build of the app to time (a kept copy of an older one, for a before and after). */
const appBinary = flag('exe', null);

const ROOT = scratchDir('bench');
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

/** Every file under `dir`, counted, with their bytes. */
function census(dir) {
  let files = 0;
  let bytes = 0;
  if (!existsSync(dir)) return { files, bytes };
  const walk = (d) => {
    for (const entry of readdirSync(d, { withFileTypes: true })) {
      const p = join(d, entry.name);
      if (entry.isDirectory()) walk(p);
      else {
        files += 1;
        bytes += statSync(p).size;
      }
    }
  };
  walk(dir);
  return { files, bytes };
}

/** The source tree of a workload, made once and kept between runs. */
function fixture(name) {
  const spec = { ...WORKLOADS[name] };
  if (filesOverride > 0) spec.files = filesOverride;
  const dir = join(ROOT, `src-${name}-${spec.files}`);
  const have = census(dir);
  if (have.files === spec.files) return { dir, ...have };
  console.log(`▶ making ${spec.files} files in ${dir}`);
  rmSync(dir, { recursive: true, force: true });
  const blocks = spec.sizes.map((size) => randomBytes(size));
  for (let i = 0; i < spec.files; i++) {
    const folder = join(dir, `d${String(Math.floor(i / 100)).padStart(4, '0')}`);
    if (i % 100 === 0) mkdirSync(folder, { recursive: true });
    const block = blocks[i % blocks.length];
    // Its own first bytes, so no two files are the same file.
    block.writeUInt32LE(i, 0);
    block.writeUInt32LE(i ^ 0x5bd1e995, block.length - 4);
    writeFileSync(join(folder, `f${String(i).padStart(6, '0')}.bin`), block);
  }
  return { dir, ...census(dir) };
}

const seconds = (t0) => Number(process.hrtime.bigint() - t0) / 1e9;

function robocopy(src, dst) {
  const t0 = process.hrtime.bigint();
  const run = spawnSync(
    'robocopy',
    [src, join(dst, basename(src)), '/E', '/NFL', '/NDL', '/NJH', '/NJS', '/NP', '/R:0', '/W:0'],
    // No console window flashing up on the desktop (the owner, 2026-11-17).
    { stdio: 'ignore', windowsHide: true },
  );
  const took = seconds(t0);
  // robocopy: 0–7 are successes, 8 and up are failures.
  if (run.status === null || run.status >= 8) throw new Error(`robocopy failed (${run.status})`);
  return { seconds: took };
}

function engine(src, dst) {
  const cli = join(releaseDir(), 'freally.exe');
  if (!existsSync(cli)) return null;
  const t0 = process.hrtime.bigint();
  const run = spawnSync(cli, ['copy', '--quiet', src, dst], { stdio: ['ignore', 'ignore', 'inherit'], windowsHide: true });
  const took = seconds(t0);
  if (run.status !== 0) throw new Error(`freally copy failed (${run.status})`);
  return { seconds: took };
}

/** The release app, started once for every workload of the run. */
let app = null;
let page = null;

async function appWindow() {
  if (page) return page;
  app = await startApp({ tool: 'bench', ...(appBinary ? { exe: String(appBinary) } : {}) });
  ({ page } = await mainWindow(app.endpoint));
  const eula = await invoke(page, 'eula_status');
  if (!eula?.accepted) await invoke(page, 'eula_accept');
  // ⚠ The app's own default for "when every job is done" is to close itself
  // (Footer's `freally-after-done`). The benchmark reads the history after
  // the copy, so it asks the window to stay, as a user can in the footer.
  await page.evaluate(() => localStorage.setItem('freally-after-done', 'keep-open'));
  await page.reload();
  await page.waitForFunction(() => Boolean(window.__TAURI_INTERNALS__?.invoke));
  // Let the first paint and the start-up work settle before any clock starts.
  await sleep(1500);
  return page;
}

async function viaApp(src, dst, expected) {
  const window_ = await appWindow();
  // How long the window's own thread was held between two ticks 50 ms apart:
  // a window that stops answering shows here.
  await window_.evaluate(() => {
    const probe = { gaps: [], last: performance.now() };
    clearInterval(window.__benchProbeTimer);
    window.__benchProbe = probe;
    window.__benchProbeTimer = setInterval(() => {
      const now = performance.now();
      probe.gaps.push(Math.max(0, now - probe.last - 50));
      probe.last = now;
    }, 50);
  });

  const t0 = process.hrtime.bigint();
  const ids = await invoke(window_, 'start_copy', { sources: [src], destination: dst });
  let state = 'running';
  const deadline = Date.now() + 30 * 60_000;
  while (Date.now() < deadline) {
    const jobs = await invoke(window_, 'list_jobs');
    const mine = jobs.filter((job) => ids.includes(job.id));
    if (mine.length > 0 && mine.every((job) => !['running', 'pending', 'paused'].includes(job.state))) {
      state = mine.map((job) => job.state).join(',');
      break;
    }
    await sleep(25);
  }
  const took = seconds(t0);

  const probe = await window_.evaluate(() => {
    clearInterval(window.__benchProbeTimer);
    const gaps = window.__benchProbe.gaps.slice().sort((a, b) => a - b);
    const at = (q) => (gaps.length ? gaps[Math.min(gaps.length - 1, Math.floor(gaps.length * q))] : 0);
    return { ticks: gaps.length, worstMs: at(1), p95Ms: at(0.95) };
  });

  // The history is part of the job: its row closed, and a row for every file.
  let row = null;
  for (let i = 0; i < 200 && !row; i++) {
    const rows = await invoke(window_, 'history_search', { filter: null });
    row = rows.find((r) => String(r.srcRoot ?? r.src_root).toLowerCase() === src.toLowerCase()
      && r.status !== 'running') ?? null;
    if (!row) await sleep(100);
  }
  let items = null;
  if (row) {
    const id = row.rowId ?? row.row_id;
    items = (await invoke(window_, 'history_items', { rowId: id })).length;
  }
  const recorded =
    row && row.finishedAtMs != null ? (row.finishedAtMs - row.startedAtMs) / 1000 : null;
  return {
    seconds: took,
    state,
    recordedSeconds: recorded,
    historyItems: items,
    historyItemsExpected: expected,
    window: probe,
  };
}

const results = [];
let failed = false;

try {
  mkdirSync(ROOT, { recursive: true });
  for (const name of names) {
    if (!WORKLOADS[name]) throw new Error(`no workload "${name}" (small, mixed, large, all)`);
    const src = fixture(name);
    console.log(
      `\n═ ${name}: ${src.files} files, ${(src.bytes / MIB).toFixed(1)} MiB ═══════════════════════`,
    );
    const tools = [
      ['robocopy', (dst) => robocopy(src.dir, dst)],
      ['engine', (dst) => engine(src.dir, dst)],
      ...(withApp ? [['app', (dst) => viaApp(src.dir, dst, src.files)]] : []),
    ];
    const row = { workload: name, files: src.files, bytes: src.bytes, tools: {} };
    for (const [tool, run] of tools) {
      const dst = emptied(join(ROOT, `dst-${name}-${tool}`));
      // The deletes above are still settling in the file system's log.
      await sleep(500);
      const out = await run(dst);
      if (out === null) {
        console.log(`  ${tool.padEnd(9)} SKIPPED — no release binary (cargo build --release -p freally-cli)`);
        continue;
      }
      const landed = census(dst);
      out.filesLanded = landed.files;
      // The app's figure is its job as the app itself recorded it (the
      // history's start and finish): the harness's own wall clock adds
      // its CDP round trips and a 25 ms poll, which no user waits on.
      // robocopy's and the engine's are their process's wall clock, start
      // included. Both are kept in the result.
      out.timed = tool === 'app' && out.recordedSeconds ? out.recordedSeconds : out.seconds;
      out.filesPerSecond = src.files / out.timed;
      out.mibPerSecond = src.bytes / MIB / out.timed;
      row.tools[tool] = out;
      const extra =
        tool === 'app'
          ? `  (harness wall ${out.seconds.toFixed(2)} s) · history ${out.historyItems}/${out.historyItemsExpected} rows · window held ${out.window.worstMs.toFixed(0)} ms worst, ${out.window.p95Ms.toFixed(0)} ms p95 · ${out.state}`
          : '';
      console.log(
        `  ${tool.padEnd(9)} ${out.timed.toFixed(2).padStart(8)} s  ${out.filesPerSecond.toFixed(0).padStart(7)} files/s  ${out.mibPerSecond.toFixed(1).padStart(8)} MiB/s${extra}`,
      );
      if (landed.files !== src.files || landed.bytes !== src.bytes) {
        console.error(
          `  ✗ ${tool}: ${landed.files} files / ${landed.bytes} bytes landed, ${src.files} / ${src.bytes} expected`,
        );
        failed = true;
      }
      rmSync(dst, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
    }
    const { engine: e, app: a, robocopy: r } = row.tools;
    if (r && a) {
      row.appOverRobocopy = a.filesPerSecond / r.filesPerSecond;
      console.log(`  the app copies at ${row.appOverRobocopy.toFixed(2)}× robocopy`);
    }
    if (e && a) {
      row.appOverEngine = a.filesPerSecond / e.filesPerSecond;
      console.log(`  the app runs at ${(row.appOverEngine * 100).toFixed(0)} % of the bare engine`);
      if (minRatio > 0 && row.appOverEngine < minRatio) {
        console.error(
          `  ✗ under the floor: the app must hold ${(minRatio * 100).toFixed(0)} % of the engine`,
        );
        failed = true;
      }
      if (a.historyItems !== null && a.historyItems !== a.historyItemsExpected) {
        console.error(
          `  ✗ the history holds ${a.historyItems} rows for ${a.historyItemsExpected} files`,
        );
        failed = true;
      }
    }
    results.push(row);
  }
} catch (error) {
  console.error(`bench-app: ${error.stack ?? error}`);
  failed = true;
} finally {
  app?.stop();
}

const out = join(ROOT, `result-${label}.json`);
writeFileSync(out, JSON.stringify({ label, at: new Date().toISOString(), results }, null, 2));
console.log(`\nwritten: ${out}`);
exit(failed ? 1 : 0);
