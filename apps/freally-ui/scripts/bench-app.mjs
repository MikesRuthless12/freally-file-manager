#!/usr/bin/env node
/**
 * The app's own benchmark: the same tree of files copied three ways, timed
 * the same way, so the number reported is what the **app** does, not only
 * what the engine can do.
 *
 *   1. `robocopy`               the system's own copier, the yardstick;
 *   1b. Windows' copy           the shell's copy engine, Explorer's own copy
 *                               and paste, with no window (`lib/shell-copy.ps1`;
 *                               the owner, 2026-12-07: *"mine beats both"*);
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
 *          [--exe=<another build of the app>] [--live]
 *
 * `--live` (the owner, 2026-12-07: *"test this with a real command line
 * window of robocopy and windows and with my release version of my app
 * itself"*, *"in real-time"*): every tool on the screen as a person sees
 * it. Robocopy in a console window of its own with its normal output, each
 * file as it goes (its own summary, read from its log, printed after);
 * Windows' copy with its own progress dialog; the release app in its window
 * as always. Each is timed the same way as without `--live`.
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
  readFileSync,
  readdirSync,
  rmSync,
  statSync,
  writeFileSync,
} from 'node:fs';
import { basename, dirname, join } from 'node:path';
import { argv, exit, platform } from 'node:process';
import { fileURLToPath } from 'node:url';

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
/** Every tool on the screen, in real time (see `--live` above). */
const live = Boolean(flag('live', false));

const ROOT = scratchDir('bench');
/** This script's own folder. */
const SCRIPTS = dirname(fileURLToPath(import.meta.url));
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
  if (live) return robocopyLive(src, dst);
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

/**
 * Robocopy in a console window of its own, its normal output scrolling as it
 * copies (`cmd /c start /wait`, so the window is Robocopy's own). Timed from
 * launch to exit, `start`'s few milliseconds included; Robocopy's own summary
 * comes from its log (`/TEE` writes the screen and the log alike).
 */
function robocopyLive(src, dst) {
  const log = join(dst, '..', `robocopy-${basename(dst)}.log`);
  const q = (p) => `"${p}"`;
  const line = [
    '/c start "Robocopy (the race)" /wait robocopy',
    q(src),
    q(join(dst, basename(src))),
    '/E /R:0 /W:0 /TEE',
    `/LOG:${q(log)}`,
  ].join(' ');
  const t0 = process.hrtime.bigint();
  const run = spawnSync('cmd', [line], { stdio: 'ignore', windowsHide: true, windowsVerbatimArguments: true });
  const took = seconds(t0);
  if (run.status !== 0) throw new Error(`robocopy's window failed (${run.status})`);
  // Robocopy's own figures: the totals table and its timing line.
  const said = existsSync(log)
    ? readFileSync(log, 'utf8')
        .split(/\r?\n/)
        .filter((l) => /^\s*(Dirs|Files|Bytes|Times|Speed)\s*:/.test(l))
    : [];
  for (const l of said) console.log(`    robocopy says: ${l.trim()}`);
  rmSync(log, { force: true });
  return { seconds: took };
}

/**
 * Windows' own copy, as Explorer makes it: the shell's file operation with
 * no window. Its time is the operation's own (PowerShell's start is not
 * waited on in Explorer), read from the helper's one line of JSON.
 */
function windowsCopy(src, dst) {
  const run = spawnSync(
    'powershell',
    [
      '-NoProfile',
      '-ExecutionPolicy',
      'Bypass',
      '-File',
      join(SCRIPTS, 'lib', 'shell-copy.ps1'),
      src,
      join(dst, basename(src)),
      // With its own progress dialog, as Explorer shows it.
      ...(live ? ['-Ui'] : []),
    ],
    { encoding: 'utf8', windowsHide: true },
  );
  if (run.status !== 0) throw new Error(`Windows' copy failed: ${run.stderr || run.stdout}`);
  return { seconds: JSON.parse(run.stdout.trim().split(/\r?\n/).at(-1)).seconds };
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
  // `--settings=<file.json>`: settings laid over the app's own before any
  // copy, section by section (to measure what each one costs).
  const over = flag('settings', null);
  if (over) {
    const extra = JSON.parse(readFileSync(String(over), 'utf8'));
    const now = await invoke(page, 'get_settings');
    for (const [section, fields] of Object.entries(extra)) now[section] = { ...now[section], ...fields };
    await invoke(page, 'update_settings', { dto: now });
  }
  await page.reload();
  await page.waitForFunction(() => Boolean(window.__TAURI_INTERNALS__?.invoke));
  // `--still`: every animation in the window paused (to measure what
  // the window's animations cost a copy).
  if (flag('still', false)) {
    await page.addStyleTag({ content: '* { animation-play-state: paused !important; }' });
  }
  // The first start's two questions, answered as the owner answers them, so
  // the window is seen copying instead of blurred behind them (owner,
  // 2026-11-22: "click to accept Freally File Manager as the default copier
  // instead of blurring the background"). A portable run writes nothing to
  // Windows for the choice: the installed app stays Explorer's copier.
  const copier = page.getByRole('dialog', { name: 'Who copies files in Explorer?' });
  await copier
    .waitFor({ state: 'visible', timeout: 6000 })
    .then(() => copier.getByRole('button', { name: /^\s*Freally File Manager/ }).click())
    .catch(() => undefined);
  const phone = page.getByRole('dialog').filter({ hasText: 'Get the Freally File Manager mobile companion' });
  await phone
    .waitFor({ state: 'visible', timeout: 4000 })
    .then(() => phone.getByRole('button', { name: 'Maybe later' }).click())
    .catch(() => undefined);
  // `--minimized`: the window minimized, so it draws nothing (to measure
  // what drawing the window costs a copy).
  if (flag('minimized', false)) {
    // The app's ACL forbids minimizing from the page: nothing laid out
    // or painted comes to the same, with every script still running.
    await page.addStyleTag({ content: 'body { display: none !important; }' });
  }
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

  // `--metrics`: what the window's own engine spent over the copy.
  const cdp = flag('metrics', false) ? await window_.context().newCDPSession(window_) : null;
  const metrics = async () => {
    if (!cdp) return null;
    const { metrics: m } = await cdp.send('Performance.getMetrics');
    return Object.fromEntries(m.map((x) => [x.name, x.value]));
  };
  if (cdp) await cdp.send('Performance.enable');
  const before = await metrics();
  // ...and which parts of the window changed, counted by their test id.
  if (cdp) {
    await window_.evaluate(() => {
      const tally = new Map();
      const where = (n) => {
        const el = n.nodeType === 1 ? n : n.parentElement;
        const owner = el?.closest('[data-testid]');
        return owner ? owner.getAttribute('data-testid') : el?.tagName?.toLowerCase() ?? '?';
      };
      window.__benchTally = tally;
      window.__benchObserver = new MutationObserver((records) => {
        for (const r of records) tally.set(where(r.target), (tally.get(where(r.target)) ?? 0) + 1);
      });
      window.__benchObserver.observe(document.body, { subtree: true, childList: true, attributes: true, characterData: true });
      const frames = { n: 0 };
      window.__benchFrames = frames;
      const tick = () => {
        frames.n += 1;
        if (window.__benchObserver) requestAnimationFrame(tick);
      };
      requestAnimationFrame(tick);
    });
  }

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
  // How far the window trails the engine: from the job's end, as the app
  // says it, to the window drawing that end on the job's row (the window
  // lag, found 2026-11-19: 10 s on a 2,000-file copy).
  const ended = process.hrtime.bigint();
  const caughtUp = await window_
    .waitForFunction(
      (id) => {
        const row = document.querySelector(`[data-job-id="${id}"]`);
        return !!row && !['running', 'pending', 'paused'].includes(row.getAttribute('data-state') ?? '');
      },
      ids[0],
      { timeout: 120_000, polling: 50 },
    )
    .then(() => seconds(ended))
    .catch(() => null);
  console.log(`  the window drew the end ${caughtUp === null ? 'never (2 min)' : `${(caughtUp * 1000).toFixed(0)} ms`} after the job ended`);
  // ...and how long its file rows kept arriving after that: the job pane
  // watched until it has been still for a second.
  const settled = await window_.evaluate(async () => {
    const pane = document.querySelector('[data-testid="job-pane"]') ?? document.body;
    const start = performance.now();
    let last = start;
    let changes = 0;
    const seen = new MutationObserver((records) => {
      changes += records.length;
      last = performance.now();
    });
    seen.observe(pane, { subtree: true, childList: true, characterData: true, attributes: true });
    while (performance.now() - last < 1000 && performance.now() - start < 120_000) {
      await new Promise((r) => setTimeout(r, 100));
    }
    seen.disconnect();
    return { ms: last - start, changes };
  });
  console.log(`  the file rows kept arriving ${settled.ms.toFixed(0)} ms after that (${settled.changes} changes)`);
  const after = await metrics();
  if (before && after) {
    const spent = ['TaskDuration', 'ScriptDuration', 'LayoutDuration', 'RecalcStyleDuration']
      .map((k) => `${k.replace('Duration', '')} ${(after[k] - before[k]).toFixed(2)} s`)
      .join(' · ');
    const counts = ['LayoutCount', 'RecalcStyleCount'].map((k) => `${k} ${after[k] - before[k]}`).join(' · ');
    console.log(`  window over the copy: ${spent} · ${counts} · Nodes ${after.Nodes}`);
    const changed = await window_.evaluate(() => {
      window.__benchObserver.disconnect();
      window.__benchObserver = null;
      return {
        frames: window.__benchFrames.n,
        top: [...window.__benchTally.entries()].sort((a, b) => b[1] - a[1]).slice(0, 12),
      };
    });
    console.log(`  frames drawn: ${changed.frames}; changes by part of the window:`);
    for (const [part, n] of changed.top) console.log(`    ${String(n).padStart(7)}  ${part}`);
  }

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
    // `--tools=app,engine`: only those tools (all three by default).
    const onlyTools = flag('tools', null);
    const tools = [
      ['robocopy', (dst) => robocopy(src.dir, dst)],
      ['windows', (dst) => windowsCopy(src.dir, dst)],
      ['engine', (dst) => engine(src.dir, dst)],
      ...(withApp ? [['app', (dst) => viaApp(src.dir, dst, src.files)]] : []),
    ].filter(([tool]) => !onlyTools || String(onlyTools).split(',').includes(tool));
    const row = { workload: name, files: src.files, bytes: src.bytes, tools: {} };
    for (const [tool, run] of tools) {
      const dst = emptied(join(ROOT, `dst-${name}-${tool}`));
      // The deletes above are still settling in the file system's log.
      // `--pause=<s>` waits longer, for whatever the last tool left running.
      await sleep(500 + Number(flag('pause', 0)) * 1000);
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
    const { engine: e, app: a, robocopy: r, windows: w } = row.tools;
    if (r && a) {
      row.appOverRobocopy = a.filesPerSecond / r.filesPerSecond;
      console.log(`  the app copies at ${row.appOverRobocopy.toFixed(2)}× robocopy`);
    }
    if (w && a) {
      row.appOverWindows = a.filesPerSecond / w.filesPerSecond;
      console.log(`  the app copies at ${row.appOverWindows.toFixed(2)}× Windows' own copy`);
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
