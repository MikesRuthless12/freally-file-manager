/**
 * The release app on a scratch profile, with its window's DevTools endpoint
 * open: what the app leg (`e2e-app.mjs`) and the app's own benchmark
 * (`bench-app.mjs`) both start.
 *
 * ⛔ Never the owner's data. The binary is copied into a folder of its own
 * under `target/e2e-app/<tool>/` and started with `--portable`, the app's
 * shipped portable mode: settings, history, the resume journal and every
 * other store resolve to `FreallyData` beside that copy. The WebView2 profile
 * (the page's own storage) is sent there too, with WebView2's documented
 * `WEBVIEW2_USER_DATA_FOLDER`, which outranks the folder the app names.
 *
 * The DevTools port is WebView2's documented
 * `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`, set in that one process's
 * environment. The shipped app sets neither variable.
 *
 * Windows only: WebView2 speaks the DevTools protocol; WKWebView and
 * WebKitGTK do not.
 */

import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, rmSync } from 'node:fs';
import { createServer } from 'node:net';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

/** `apps/freally-ui`. */
export const UI_ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
/** The repository's root. */
export const REPO_ROOT = join(UI_ROOT, '..', '..');

/** The triple every local release build passes, as the release workflow does. */
export const TRIPLE = 'x86_64-pc-windows-msvc';

/**
 * Where cargo builds. `FM_E2E_TARGET_DIR` (the leg's `--own-target`) keeps the leg's
 * build apart from a release the owner is running: on 2026-12-05 his File Manager held
 * `target/<triple>/release/freally-file-manager.exe` and the leg's build could not
 * replace it ("Access is denied").
 */
export const targetRoot = () => process.env.FM_E2E_TARGET_DIR || join(REPO_ROOT, 'target');

/** Where `pnpm tauri build --target <triple>` leaves the release binaries. */
export const releaseDir = () => join(targetRoot(), TRIPLE, 'release');

/** The release app's program (roadmap 17.5s: never Sourcerer's `freally-ui.exe`). */
export const APP_EXE = 'freally-file-manager.exe';

/** The release app, as built. */
export const appExe = () => join(releaseDir(), APP_EXE);

/** The scratch folder of one tool's runs. */
export const scratchDir = (tool) => join(REPO_ROOT, 'target', 'e2e-app', tool);

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

/** A port nothing is listening on, drawn by the system. */
function freePort() {
  return new Promise((resolve, reject) => {
    const server = createServer();
    server.unref();
    server.on('error', reject);
    server.listen(0, '127.0.0.1', () => {
      const { port } = server.address();
      server.close(() => resolve(port));
    });
  });
}

/**
 * A scratch folder emptied, retried: a killed app lets go of its WebView2
 * profile a moment after it ends.
 */
export function emptied(dir) {
  rmSync(dir, { recursive: true, force: true, maxRetries: 20, retryDelay: 250 });
  mkdirSync(dir, { recursive: true });
  return dir;
}

/**
 * What a missing endpoint leaves to look at: whether WebView2's browser
 * processes started at all, and with which arguments.
 */
/** The WebView2 processes still holding a profile under `home`, counted. */
function webviewsIn(home) {
  const ps = spawnSync(
    'powershell',
    [
      '-NoProfile',
      '-Command',
      `@(Get-CimInstance Win32_Process -Filter "name='msedgewebview2.exe'" | Where-Object { $_.CommandLine -like '*${home.replace(/'/g, "''")}*' }).Count`,
    ],
    { encoding: 'utf8', windowsHide: true },
  );
  return Number.parseInt((ps.stdout ?? '').trim(), 10) || 0;
}

/** Wait (up to 30 s) until no WebView2 process has `home`'s profile open. */
async function webviewLetGo(home) {
  const until = Date.now() + 30_000;
  let held = webviewsIn(home);
  if (held) console.log(`▶ waiting for ${held} WebView2 process(es) to let go of ${home}`);
  while (held && Date.now() < until) {
    await sleep(1000);
    held = webviewsIn(home);
  }
}

function diagnose() {
  const ps = spawnSync(
    'powershell',
    [
      '-NoProfile',
      '-Command',
      'Get-CimInstance Win32_Process -Filter "name=\'msedgewebview2.exe\'" | ForEach-Object { $_.CommandLine.Substring(0, [Math]::Min(400, $_.CommandLine.Length)) }',
    ],
    { encoding: 'utf8', windowsHide: true },
  );
  const lines = (ps.stdout ?? '').trim().split(/\r?\n/).filter(Boolean);
  console.error(`app: ${lines.length} msedgewebview2.exe process(es) running`);
  for (const line of lines.slice(0, 4)) console.error(`  ${line}`);
}

/**
 * Start the release app on a fresh scratch profile and wait for its
 * DevTools endpoint.
 *
 * @param {object} options
 * @param {string} options.tool which tool's scratch folder (`bench`, `e2e-app`)
 * @param {string} [options.exe] the binary to copy and run (the release app)
 * @param {string[]} [options.args] more arguments after `--portable`
 * @param {Record<string, string>} [options.env] more environment
 * @param {boolean} [options.keep] start again on the profile the last start
 *   left (its settings, history, journal and WebView2 storage), as a person
 *   reopening the app would: the leg's restart pass
 * @param {boolean} [options.installed] run the release app where it was
 *   built, as an installed copy (no `--portable`): it writes the Explorer
 *   entries and its copy handler into this user's registry and Explorer.
 *   Only the Explorer pass does this, on a profile it set aside first.
 * @returns {Promise<{ port: number, pid: number, endpoint: string, home: string, data: string, stop: () => void }>}
 */
export async function startApp({ tool, exe = appExe(), args = [], env = {}, keep = false, installed = false }) {
  if (process.platform !== 'win32') {
    throw new Error(`the release app is driven over WebView2's DevTools, on Windows only (this is ${process.platform})`);
  }
  if (!existsSync(exe)) {
    throw new Error(
      `no release app at ${exe}: build it first (pnpm tauri build --target ${TRIPLE} --no-bundle)`,
    );
  }
  const attempts = 4;
  for (let attempt = 1; ; attempt++) {
    const kept = join(scratchDir(tool), 'app');
    // The app last stopped on this profile may still have WebView2 winding
    // down in its folder: a start then fails with "the requested resource is
    // in use", four times in a row (the intro pass, 2026-11-18 17:47).
    await webviewLetGo(kept);
    const reopen = keep && existsSync(join(kept, APP_EXE));
    const home = reopen ? kept : emptied(kept);
    const copy = installed ? exe : join(home, APP_EXE);
    if (!reopen && !installed) {
      copyFileSync(exe, copy);
      // The privileged helper sits beside the app in an install.
      const helper = join(dirname(exe), 'freally-helper.exe');
      if (existsSync(helper)) copyFileSync(helper, join(home, 'freally-helper.exe'));
    }

    const port = await freePort();
    console.log(`▶ starting ${copy} (CDP port ${port}, attempt ${attempt} of ${attempts})`);
    let exited = false;
    const app = spawn(copy, installed ? args : ['--portable', ...args], {
      cwd: home,
      env: {
        ...process.env,
        ...env,
        WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}`,
        WEBVIEW2_USER_DATA_FOLDER: join(home, 'webview'),
        // the developer's test doors (the crash simulator), never a user's (2026-12-03)
        FREALLY_DEVTOOLS: '1',
      },
      stdio: ['ignore', 'inherit', 'inherit'],
    });
    app.on('exit', (code, signal) => {
      exited = true;
      // Said aloud: an app that leaves on its own mid-run is a finding.
      console.log(`▶ the app exited (${signal ?? `code ${String(code)}`})`);
    });
    const stop = () => {
      // `/t`: WebView2's browser processes with it, so the next start has its own.
      if (!exited) spawnSync('taskkill', ['/pid', String(app.pid), '/t', '/f'], { stdio: 'ignore', windowsHide: true });
    };

    const endpoint = `http://127.0.0.1:${port}`;
    const started = Date.now();
    let up = false;
    while (Date.now() - started < 45_000 && !exited) {
      try {
        const reply = await fetch(`${endpoint}/json/version`);
        if (reply.ok) {
          up = true;
          break;
        }
      } catch {
        // not listening yet
      }
      await sleep(250);
    }
    if (up) {
      return { port, pid: app.pid, endpoint, home, data: join(home, 'FreallyData'), stop };
    }
    console.error(
      exited
        ? `app: attempt ${attempt}: the app exited before its window opened`
        : `app: attempt ${attempt}: no DevTools endpoint on port ${port} after 45 s`,
    );
    diagnose();
    stop();
    if (attempt === attempts) throw new Error('the release app never opened its DevTools endpoint');
    await sleep(2000);
  }
}

/**
 * The app's main window as a Playwright page, over the endpoint.
 *
 * @returns {Promise<{ browser: import('@playwright/test').Browser, page: import('@playwright/test').Page }>}
 */
export async function mainWindow(endpoint) {
  const { chromium } = await import('@playwright/test');
  const browser = await chromium.connectOverCDP(endpoint);
  const started = Date.now();
  while (Date.now() - started < 30_000) {
    const pages = browser.contexts().flatMap((context) => context.pages());
    // Never the Drop Stack's, the paste chooser's or the intro's page: the main window's.
    const page = pages.find((p) => /tauri\.localhost/.test(p.url()) && !/dropstack|paste-chooser|splash|chain\.html/.test(p.url()));
    if (page) {
      await page.waitForFunction(() => Boolean(window.__TAURI_INTERNALS__?.invoke), null, {
        timeout: 30_000,
      });
      return { browser, page };
    }
    await sleep(200);
  }
  throw new Error('the app opened no main window');
}

/** One command of the app's real bridge, called from its own page. */
export function invoke(page, command, args = {}) {
  return page.evaluate(([c, a]) => window.__TAURI_INTERNALS__.invoke(c, a), [command, args]);
}
