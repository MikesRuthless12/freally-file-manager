#!/usr/bin/env node
/**
 * ⛔ THE RELEASE APP, END TO END (roadmap 17.5k; `pnpm test:e2e:app`): the
 * release app a user runs, its WebView2 window and its real bridge, driven
 * by Playwright over the Chrome DevTools Protocol, one spec per feature
 * (`e2e/app/`, held by `e2e/app/coverage.json` and
 * `scripts/check-app-coverage.mjs`).
 *
 *  1. builds the release app (`pnpm tauri build --target <triple>
 *     --no-bundle`, the real bridge, never the mock), unless `--no-build`
 *     names one already built;
 *  2. lays out fixture trees in a scratch folder (never the user's files);
 *  3. starts the app with `--portable` from a copy of its own, so every
 *     store (settings, history, the resume journal) and the WebView2
 *     profile live in that scratch folder (`scripts/lib/app.mjs`), with
 *     WebView2's DevTools port in that one process's environment;
 *  4. runs `playwright.app.config.ts` against it, then checks the coverage
 *     list against the run's report (every feature passed at least once);
 *  5. closes the app whatever happened, and exits with the run's status.
 *
 * It takes over the window, so it runs alone, never inside `ci:local`.
 * Windows only: WebView2 speaks CDP; WKWebView and WebKitGTK do not (their
 * windows are `Live-To-Do-List.md` rows, and the WebKit leg runs the
 * interface in the Linux container). Elsewhere it prints SKIPPED, with why.
 *
 * Usage: node scripts/e2e-app.mjs [--no-build] [--own-target] [--exe <path>] [--guided-test] [-- playwright args]
 *
 * `--guided-test` runs the owner's guided pass instead of the specs (roadmap
 * 17.5m part 6; `pnpm test:guided`): his `Live-To-Do-List.md` walked on the
 * release window, his answers kept in the git-ignored `private/`.
 *
 * Playwright's arguments come after `--`: a re-run of the red specs only is
 * `-- 26-job-menu.spec.ts` (file names, matched against the path) or
 * `-- --grep "@job\.menu"`. Without the `--` they are ignored and the whole
 * leg runs.
 */

import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { argv, env, exit, platform } from 'node:process';

import { appExe, emptied, REPO_ROOT, scratchDir, startApp, targetRoot, TRIPLE, UI_ROOT } from './lib/app.mjs';
import {
  LOADER_WINDOWS,
  readLoaderWindows,
  restoreOwnerRegistry,
  saveOwnerRegistry,
  stopLeftoverLoaders,
} from './lib/owner-registry.mjs';

// Playwright's own entry, run with this Node: `npx.cmd playwright` went
// through the `.bin` shim, whose `%~dp0` cmd.exe reads as the current
// folder when the shim is found on PATH by a quoted name, so it looked for
// `apps\@playwright	est\cli.js` and the leg never started (2026-12-02).
const PLAYWRIGHT = join(UI_ROOT, 'node_modules', '@playwright', 'test', 'cli.js');
import { setClipboardFiles } from './lib/clipboard.mjs';

// Another turn holds the screen (a peer session, or this repo's Explorer
// pass): wait until it is over (the hold file is removed then).
{
  const hold = join(REPO_ROOT, 'target', 'screen-hold-leg');
  if (existsSync(hold)) {
    console.log('e2e-app: waiting for the screen (held)');
    while (existsSync(hold)) await new Promise((r) => setTimeout(r, 5000));
  }
}

if (platform !== 'win32') {
  console.log(
    `e2e-app: SKIPPED — the app leg drives the release app over WebView2's DevTools, on Windows only (this is ${platform}); ` +
      'the macOS and Linux windows are Live-To-Do-List.md rows, and the WebKit leg covers the interface there',
  );
  exit(0);
}

const args = argv.slice(2);
const flag = (name) => args.includes(name);
const value = (name) => {
  const at = args.indexOf(name);
  return at >= 0 ? args[at + 1] : undefined;
};
const dashdash = args.indexOf('--');
const extra = dashdash >= 0 ? args.slice(dashdash + 1) : [];
// A partial run keeps the run's precondition: the footer's "When done" set
// to Keep open (`10-when-done`, first in file order). A fresh profile's
// default is Exit (the owner's), and the app would close itself the moment
// the run's first copy ended, failing every spec after it.
const WHEN_DONE = { file: '10-when-done.spec.ts', tag: '@shell\\.when-done' };
{
  const files = extra.filter((a) => /\.spec\.ts/.test(a));
  if (files.length && !files.some((a) => a.includes('when-done'))) extra.push(WHEN_DONE.file);
  const at = extra.findIndex((a) => a === '-g' || a === '--grep' || a.startsWith('--grep='));
  if (at >= 0) {
    if (extra[at].startsWith('--grep=')) {
      if (!extra[at].includes('when-done')) extra[at] = `${extra[at]}|${WHEN_DONE.tag}`;
    } else if (extra[at + 1] && !extra[at + 1].includes('when-done')) {
      extra[at + 1] = `${extra[at + 1]}|${WHEN_DONE.tag}`;
    }
  }
}
const pnpm = platform === 'win32' ? 'pnpm.cmd' : 'pnpm';
// Through the Windows shell (`shell: true`), an argument with a space or a
// `|` would be split or piped by cmd: a partial run's `--grep=a|b` was
// (found 2026-11-17). Such an argument goes in quotes.

function run(label, cmd, cmdArgs, opts = {}) {
  console.log(`▶ ${label}: ${cmd} ${cmdArgs.join(' ')}`);
  const out = spawnSync(cmd, cmdArgs, { stdio: 'inherit', shell: platform === 'win32', windowsHide: true, ...opts });
  if (out.status !== 0) {
    console.error(`e2e-app: ${label} failed (${out.status ?? out.signal})`);
    exit(out.status ?? 1);
  }
}

// `--own-target`: the leg builds into `target/e2e-build`, never over a release the
// owner has running (its exe can't be replaced while it runs).
if (flag('--own-target')) process.env.FM_E2E_TARGET_DIR = join(REPO_ROOT, 'target', 'e2e-build');
const exe = value('--exe') ?? appExe();
if (!flag('--no-build')) {
  run('the release app', pnpm, ['tauri', 'build', '--target', TRIPLE, '--no-bundle'], {
    cwd: UI_ROOT,
    env: { ...process.env, CARGO_TARGET_DIR: targetRoot() },
  });
}
if (!existsSync(exe)) {
  console.error(`e2e-app: no release app at ${exe}`);
  exit(1);
}

// ⛔ Never the owner's own app (found 2026-12-05, with his File Manager open):
// every File Manager on this desktop shares Windows' one-instance lock, the
// paste pipe and Explorer's entries, so a leg beside a running one handed his
// copy a paste and its restart pass to him. The leg builds beside a running one
// (`--own-target`), and starts its app only once none runs.
const running = spawnSync('tasklist', ['/FI', 'IMAGENAME eq freally-file-manager.exe', '/FO', 'CSV', '/NH'], {
  encoding: 'utf8',
  windowsHide: true,
}).stdout;
const others = (running ?? '').split(/\r?\n/).filter((line) => line.toLowerCase().includes('freally-file-manager.exe'));
if (others.length > 0) {
  const pids = others.map((line) => line.split('","')[1]).join(', ');
  console.error(
    `e2e-app: another Freally File Manager is running (pid ${pids}): it shares the one-instance lock, the paste pipe ` +
      `and Explorer's entries with the leg's app. Close it, then run the leg again.`,
  );
  exit(1);
}

// ⛔ His own registry (found 2026-12-07: the Explorer test took his right-drag
// entries away, and the copy handler's choice, path and Run-key loader stayed
// as the last test left them): saved as found before the leg, and what the
// leg changed put back after it; the loaders its tests started are stopped.
const legStarted = new Date();
const owners = platform === 'win32' ? saveOwnerRegistry(scratchDir('owner-registry')) : null;
function putBackOwnersRegistry() {
  if (!owners) return;
  // Only those started while the leg's own Explorer tests ran: one his
  // Explorer starts between them is his (found 2026-12-07).
  const stopped = stopLeftoverLoaders(legStarted, readLoaderWindows(join(scratchDir('e2e-app'), LOADER_WINDOWS)));
  if (stopped.length > 0) console.log(`▶ the copy handler's loaders the leg started, stopped: pid ${stopped.join(', ')}`);
  const steps = restoreOwnerRegistry(owners);
  console.log(
    steps.length > 0
      ? `▶ his registry put back as found: ${steps.map((s) => `${s.args[0]} ${s.args[1]}`).join('; ')}`
      : '▶ his registry: as found',
  );
}

// ⛔⛔ THE OWNER'S GUIDED PASS (roadmap 17.5m part 6; `pnpm test:guided`):
// the same release app on a scratch profile of its own, and instead of the
// specs the pass (`e2e/guided/guided.spec.ts`), as long as he takes. Heard:
// nothing here mutes the app (never WebView2's shared runtime).
if (flag('--guided-test')) {
  let guidedStatus = 1;
  const guidedApp = await startApp({ tool: 'guided', exe });
  try {
    guidedStatus =
      spawnSync(process.execPath, [PLAYWRIGHT, 'test', '-c', 'playwright.guided.config.ts'], {
        cwd: UI_ROOT,
        stdio: 'inherit',
        windowsHide: true,
        env: {
          ...env,
          FREALLY_APP_CDP: guidedApp.endpoint,
          FREALLY_APP_PID: String(guidedApp.pid),
          FREALLY_APP_HOME: guidedApp.home,
          FREALLY_APP_DATA: guidedApp.data,
        },
      }).status ?? 1;
  } finally {
    guidedApp.stop();
    putBackOwnersRegistry();
  }
  exit(guidedStatus);
}

/**
 * The fixture trees every spec copies from: nested folders, small and
 * larger files, a name in another script, an empty folder. Written fresh
 * each run, byte for byte the same (a seeded pattern), so a spec can
 * compare what landed against what it wrote.
 */
function layTrees(root) {
  emptied(root);
  const write = (rel, bytes, seed) => {
    const path = join(root, rel);
    mkdirSync(join(path, '..'), { recursive: true });
    const buf = Buffer.alloc(bytes);
    let x = seed >>> 0 || 1;
    for (let i = 0; i < bytes; i += 1) {
      x ^= x << 13;
      x ^= x >>> 17;
      x ^= x << 5;
      buf[i] = x & 0xff;
    }
    writeFileSync(path, buf);
  };
  // The photo folder the golden path copies: 24 files, three folders.
  for (let i = 0; i < 12; i += 1) write(`Photos/2026/IMG_${String(400 + i).padStart(4, '0')}.CR3`, 48 * 1024 + i * 512, 11 + i);
  for (let i = 0; i < 8; i += 1) write(`Photos/2026/Edits/edit-${i}.tif`, 96 * 1024, 101 + i);
  write('Photos/2026/Edits/Ελληνικά-σημειώσεις.txt', 2_048, 7);
  write('Photos/2026/Edits/日本語メモ.txt', 1_024, 8);
  write('Photos/readme.txt', 512, 9);
  write('Photos/2026/big-scan.tif', 24 * 1024 * 1024, 31);
  mkdirSync(join(root, 'Photos', 'Empty'), { recursive: true });
  // The move tree: moved away by its spec, so a tree of its own.
  for (let i = 0; i < 6; i += 1) write(`MoveMe/part-${i}.bin`, 32 * 1024, 201 + i);
  // The delete tree: secure-deleted by its spec.
  for (let i = 0; i < 4; i += 1) write(`ShredMe/secret-${i}.txt`, 4 * 1024, 301 + i);
  // A tree of many small files, for the many-file benchmark.
  for (let i = 0; i < 2_000; i += 1) write(`Many/d${Math.floor(i / 100)}/f${i}.txt`, 1_024, 1_000 + i);
  // The queue's tree: long enough to pause, resume and cancel while it runs.
  for (let i = 0; i < 3_000; i += 1) write(`Queue/d${Math.floor(i / 100)}/q${i}.bin`, 8_192, 5_000 + i);
  // The job menu's tree: long enough that one job is still running when its
  // menu's Pause lands (the copy speed work made 3 000 files a 3 s job).
  for (let i = 0; i < 8_000; i += 1) write(`Slow/d${Math.floor(i / 200)}/s${i}.bin`, 4_096, 20_000 + i);
}

const home = scratchDir('e2e-app');
const trees = join(home, 'trees');
const dest = join(home, 'dest');
layTrees(trees);
emptied(dest);
// The run's ledger of worked commands and controls (`e2e/app/fixtures.ts`), read by the inventory.
rmSync(join(home, 'worked.jsonl'), { force: true });
// When the leg's Explorer tests ran (`e2e/app/loader-windows.ts`), read when its loaders are stopped.
rmSync(join(home, LOADER_WINDOWS), { force: true });
console.log(`▶ fixture trees in ${trees}`);

const report = join(REPO_ROOT, 'target', 'e2e-app', 'report.json');
const restartReport = join(REPO_ROOT, 'target', 'e2e-app', 'report-restart.json');
const introReport = join(REPO_ROOT, 'target', 'e2e-app', 'report-intro.json');
rmSync(restartReport, { force: true });
rmSync(introReport, { force: true });
// A run of some specs only (a re-run of the red ones): the inventory and
// the coverage report, which judge the whole leg, say SKIPPED and why.
const partial = extra.some((a) => /^(-g|--grep|--last-failed)/.test(a) || /\.spec\.ts/.test(a));

/**
 * One pass of Playwright over the app: the main pass (`phase` empty), the
 * restart pass or the intro pass. `app` is the app this launcher started;
 * the intro pass has none (its spec's worker starts the app itself).
 */
function pass({ phase = '', app = null, out, args = [] }) {
  return (
    spawnSync(process.execPath, [PLAYWRIGHT, 'test', '-c', 'playwright.app.config.ts', ...args], {
      cwd: UI_ROOT,
      stdio: 'inherit',
      // No console window flashing up on the desktop (the owner, 2026-11-17).
      windowsHide: true,
      env: {
        ...env,
        ...(phase ? { FREALLY_APP_PHASE: phase } : {}),
        ...(app ? { FREALLY_APP_CDP: app.endpoint, FREALLY_APP_PID: String(app.pid) } : { FREALLY_APP_EXE: exe }),
        FREALLY_APP_HOME: app?.home ?? join(home, 'app'),
        FREALLY_APP_DATA: app?.data ?? join(home, 'app', 'FreallyData'),
        FREALLY_APP_TREES: trees,
        FREALLY_APP_DEST: dest,
        FREALLY_APP_REPORT: out,
        ...(partial ? { FREALLY_APP_PARTIAL: '1' } : {}),
      },
    }).status ?? 1
  );
}

let status = 1;
let app;
try {
  app = await startApp({ tool: 'e2e-app', exe });
  // As given: `pass` starts Playwright with no shell, so the shell quotes it used to add
  // reached it as part of the pattern, and a `--grep a|b` never matched its
  // first choice (2026-12-06: the copy-chain specs of a re-run never ran).
  status = pass({ app, out: report, args: extra });

  // THE RESTART PASS: the main pass's last spec (`98-relaunch-prepare`) left
  // a copy under way. The app is killed outright, as a crash or a pulled
  // plug would, started again on the same profile, and `e2e/app/relaunch/`
  // runs against it (the copy resumes and lands whole; the licence is not
  // asked again). Skipped by a partial run that names none of it.
  const restart = !partial || extra.some((a) => /relaunch/.test(a));
  if (restart && existsSync(join(UI_ROOT, 'e2e', 'app', 'relaunch'))) {
    console.log('▶ the restart pass: the app killed mid-copy, then started again on the same profile');
    app.stop();
    // ...started the way Explorer starts it when it is closed: by "Paste
    // with Freally File Manager", two files copied in Explorer waiting on
    // the clipboard. relaunch/05-paste-cold checks the paste reached the
    // window (a request sent while the page loads used to be lost).
    const coldSrc = join(trees, 'ExplorerCold');
    const coldDest = join(dest, 'explorer-cold');
    mkdirSync(coldSrc, { recursive: true });
    mkdirSync(coldDest, { recursive: true });
    writeFileSync(join(coldSrc, 'one.txt'), 'one');
    writeFileSync(join(coldSrc, 'two.txt'), 'two two');
    setClipboardFiles([join(coldSrc, 'one.txt'), join(coldSrc, 'two.txt')]);
    // The cold paste is the chooser's: Explorer's copier set to "ask" in the
    // profile, whatever the main pass left (2026-12-05: "freally", and no
    // chooser; the guard now names a test that leaves it changed).
    const toml = join(home, 'app', 'FreallyData', 'settings.toml');
    if (existsSync(toml))
      writeFileSync(toml, readFileSync(toml, 'utf8').replace(/^paste-engine = ".*"$/m, 'paste-engine = "ask"'));
    app = await startApp({ tool: 'e2e-app', exe, keep: true, args: ['--paste', coldDest] });
    // A partial run's filter reaches this pass too, so a re-run of one red
    // restart spec runs that one, not every spec of the pass.
    const again = pass({ phase: 'relaunch', app, out: restartReport, args: partial ? extra : [] });
    status = status || again;
  }

  // THE INTRO PASS: the app closed, then opened plainly on the same profile,
  // as a person opens it the first time: the Freally intro plays in its own
  // window and hands over to the main window; the next start shows none.
  // `e2e/app/intro/`'s worker starts the app itself (`fixtures.ts`), so the
  // seconds of the intro are not spent on Playwright's own start.
  const intro = !partial || extra.some((a) => /intro/.test(a));
  if (intro && existsSync(join(UI_ROOT, 'e2e', 'app', 'intro'))) {
    console.log('▶ the intro pass: the app opened plainly on its first run, its intro played once');
    app.stop();
    app = null;
    // ⛔ It plays on the first run only (the owner, 2026-12-04), and the main
    // pass's own first start was this profile's first run: it played there,
    // unwatched, and was recorded. The record is set back to "not yet seen"
    // (overwritten, never removed), so this pass opens as a first run does
    // (the run of 2026-12-05 19:52: "the intro's window opened" false).
    mkdirSync(join(home, 'app', 'FreallyData'), { recursive: true });
    writeFileSync(join(home, 'app', 'FreallyData', 'splash.json'), JSON.stringify({ seen: false }));
    const played = pass({ phase: 'intro', out: introReport });
    status = status || played;
  }

  if (!partial && existsSync(report)) {
    const reports = ['--report', report, ...[restartReport, introReport].filter(existsSync).flatMap((r) => ['--report', r])];
    const check = spawnSync(process.execPath, [join(UI_ROOT, 'scripts', 'check-app-coverage.mjs'), ...reports], {
      stdio: 'inherit',
      windowsHide: true,
    });
    if (check.status !== 0) status = status || 1;
  } else if (partial) {
    console.log('e2e-app: the coverage report: SKIPPED — a partial run judges no feature it did not run');
  }
} catch (error) {
  console.error(`e2e-app: ${error.message ?? error}`);
} finally {
  app?.stop();
  try {
    putBackOwnersRegistry();
  } catch (error) {
    console.error(`e2e-app: his registry could not be put back (${error.message ?? error}); the copies are in ${owners?.dir}`);
    status = status || 1;
  }
}
// What the last run left, for the closeout's report.
try {
  const json = JSON.parse(readFileSync(report, 'utf8'));
  const s = json.stats ?? {};
  console.log(
    `e2e-app: ${s.expected ?? 0} passed, ${s.unexpected ?? 0} failed, ${s.skipped ?? 0} skipped, ${s.flaky ?? 0} flaky in ${((s.duration ?? 0) / 1000).toFixed(1)} s`,
  );
} catch {
  // no report: the run never started
}
exit(status);
