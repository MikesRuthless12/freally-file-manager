#!/usr/bin/env node
// THE EXPLORER PASS: the default copy handler proved on the real Windows
// Explorer (owner, 2026-11-17: "click to set my copier as default, then try
// to copy a file in Windows Explorer or the desktop using ctrl+v or
// dragging, and then set it to not be default in the settings and then
// pick mine and ensure that it still goes to my app, and then try it again
// and use Windows Explorer and ensure that it routes to using Windows
// Explorer for the file copy operation").
//
// The release app runs as an installed copy (no `--portable`): it writes
// the Explorer entries and loads its copy handler into this user's
// Explorer. So, first, everything it touches is set aside, and put back
// afterwards whatever happens:
//   - the app's profile (%APPDATA%\freally\freally-file-manager and
//     %LOCALAPPDATA%\freally\freally-file-manager): moved aside, restored;
//   - HKCU\Software\Freally (the copy handler's choice): exported, restored;
//   - the Explorer entries: removed again if they were not there before;
//   - start with Windows (HKCU\...\Run\FreallyFileManager): put back.
// The copy handler stays loaded in Explorer until Explorer restarts; with
// its choice gone it passes every paste to Windows, as before.
//
// It takes the screen and the real mouse and keyboard (a few minutes):
// tell the other sessions first. Usage:
//   node scripts/explorer-pass.mjs [--no-build]
import { execFileSync, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, renameSync, rmSync, statSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { argv, env, exit, platform } from 'node:process';

import { appExe, REPO_ROOT, scratchDir, startApp, TRIPLE, UI_ROOT } from './lib/app.mjs';

if (platform !== 'win32') {
  console.log('explorer pass: SKIPPED — Explorer is Windows-only');
  exit(0);
}
const exe = appExe();
if (!existsSync(exe)) {
  console.error(`explorer pass: no release app at ${exe} (pnpm tauri build --target ${TRIPLE} --no-bundle)`);
  exit(1);
}
void argv;

// A peer session holds the screen: wait until its turn is over (the hold
// file is removed when it says done).
const hold = join(REPO_ROOT, 'target', 'screen-hold');
if (existsSync(hold)) {
  console.log('explorer pass: waiting for the screen (a peer holds it)');
  while (existsSync(hold)) await new Promise((r) => setTimeout(r, 5000));
}

const home = scratchDir('explorer-pass');
const backup = join(home, 'backup');
mkdirSync(backup, { recursive: true });
const PROFILE = [
  join(env.APPDATA ?? '', 'freally', 'freally-file-manager'),
  join(env.LOCALAPPDATA ?? '', 'freally', 'freally-file-manager'),
];
const RUN = String.raw`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`;
const PASTE_KEY = String.raw`HKCU\Software\Classes\Directory\Background\shell\Freally.Paste`;
const reg = (...args) => spawnSync('reg.exe', args, { encoding: 'utf8', windowsHide: true });
const exists = (key, value) => reg('query', key, ...(value ? ['/v', value] : [])).status === 0;

// Set aside.
const moved = [];
for (const [i, dir] of PROFILE.entries()) {
  if (existsSync(dir)) {
    const to = join(backup, `profile-${i}`);
    rmSync(to, { recursive: true, force: true });
    renameSync(dir, to);
    moved.push([dir, to]);
  }
}
const regBackup = join(backup, 'freally.reg');
rmSync(regBackup, { force: true });
const hadFreallyKey = reg('export', String.raw`HKCU\Software\Freally`, regBackup, '/y').status === 0;
const hadEntries = exists(PASTE_KEY);
const runBefore = reg('query', RUN, '/v', 'FreallyFileManager');
const hadRun = runBefore.status === 0;
const runValue = hadRun ? (runBefore.stdout.match(/REG_SZ\s+(.*)/)?.[1] ?? '').trim() : '';
// The copy handler's loader at sign-in: put back as it was, never deleted
// (until 2026-11-21 the pass deleted it, and after the owner's next restart
// nothing loaded the handler: Windows copied).
const loaderBefore = reg('query', RUN, '/v', 'FreallyCopyHandler');
const hadLoader = loaderBefore.status === 0;
const loaderValue = hadLoader ? (loaderBefore.stdout.match(/REG_SZ\s+(.*)/)?.[1] ?? '').trim() : '';
// Windows 11's menu package: installed by the pass from this build's
// folder, so taken out again unless it was there before.
const packageQuery = "[bool](Get-AppxPackage -Name 'Freally.FileManager.Shell')";
const hadPackage =
  spawnSync('powershell.exe', ['-NoProfile', '-Command', packageQuery], { encoding: 'utf8', windowsHide: true }).stdout.trim() === 'True';
console.log(`▶ set aside: ${moved.length} profile folder(s), HKCU\\Software\\Freally ${hadFreallyKey ? 'exported' : 'absent'}, Explorer entries ${hadEntries ? 'present' : 'absent'}, start with Windows ${hadRun ? 'on' : 'off'}`);

// Explorer holds the copy handler until it restarts, so one loaded from an
// earlier build would answer for this one (found 2026-11-17): Explorer is
// restarted first whenever it holds a handler that is not this build's.
const dll = join(dirname(exe), 'freally_shellext.dll');
if (existsSync(dll)) {
  const st = statSync(dll);
  const current = `freally_shellext-${st.size}-${Math.floor(st.mtimeMs / 1000)}.dll`;
  const held = spawnSync(
    'powershell.exe',
    ['-NoProfile', '-Command', "Get-Process explorer | ForEach-Object { $_.Modules } | Where-Object ModuleName -like 'freally_shellext-*' | ForEach-Object ModuleName"],
    { encoding: 'utf8', windowsHide: true },
  ).stdout.split(/\r?\n/).map((s) => s.trim()).filter(Boolean);
  const stale = [...new Set(held.filter((m) => m.toLowerCase() !== current.toLowerCase()))];
  if (stale.length > 0) {
    const driver = join(UI_ROOT, 'e2e', 'explorer', 'explorer-driver.ps1');
    const said = spawnSync('powershell.exe', ['-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', driver, 'restart-explorer'], {
      encoding: 'utf8',
      windowsHide: true,
    });
    console.log(`▶ Explorer held an earlier handler (${stale.join(', ')}): ${(said.stdout || said.stderr).trim()}`);
    await new Promise((r) => setTimeout(r, 4000));
  }
}

const passStarted = new Date();
// The handler's own log inside Explorer (what it saw and chose), shown
// after the run; HKCU\Software\Freally is set aside and put back around it.
const handlerLog = join(env.LOCALAPPDATA ?? '', 'Freally', 'FileManager', 'handler', 'handler.log');
rmSync(handlerLog, { force: true });
reg('add', String.raw`HKCU\Software\Freally\FileManager`, '/v', 'HandlerLog', '/t', 'REG_SZ', '/d', '1', '/f');
// This build registers itself, not an installed copy (`explorer_hook::
// registered_exe`), however it starts: the key is put back afterwards.
reg('add', String.raw`HKCU\Software\Freally\FileManager`, '/v', 'RegisterThisExe', '/t', 'REG_SZ', '/d', exe, '/f');
let status = 1;
let app;
try {
  app = await startApp({ tool: 'explorer-pass', exe, installed: true });
  const run = spawnSync(
    'npx.cmd',
    ['playwright', 'test', '-c', 'playwright.explorer.config.ts'],
    {
      cwd: UI_ROOT,
      stdio: 'inherit',
      shell: true,
      windowsHide: true,
      env: {
        ...env,
        FREALLY_APP_CDP: app.endpoint,
        FREALLY_APP_PID: String(app.pid),
        FREALLY_APP_HOME: app.home,
        FREALLY_APP_TREES: join(home, 'trees'),
        FREALLY_APP_DEST: join(home, 'dest'),
        FREALLY_APP_REPORT: join(REPO_ROOT, 'target', 'e2e-app', 'report-explorer.json'),
      },
    },
  );
  status = run.status ?? 1;
} finally {
  app?.stop();
  // The processes this pass started (the app a paste launched with the app
  // closed, the copy handler's loader): only those, by path and start time.
  const since = passStarted.toISOString();
  spawnSync(
    'powershell.exe',
    [
      '-NoProfile',
      '-Command',
      `Get-CimInstance Win32_Process -Filter "Name = 'freally-file-manager.exe'" | Where-Object { $_.ExecutablePath -eq '${exe.replace(/'/g, "''")}' -and $_.CreationDate -ge [datetime]'${since}' } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force }`,
    ],
    { windowsHide: true, stdio: 'ignore' },
  );
  if (hadLoader) reg('add', RUN, '/v', 'FreallyCopyHandler', '/t', 'REG_SZ', '/d', loaderValue, '/f');
  else reg('delete', RUN, '/v', 'FreallyCopyHandler', '/f');
  // Put back, in reverse.
  if (!hadEntries) execFileSync(exe, ['--unregister-shell'], { windowsHide: true, stdio: 'ignore' });
  reg('delete', String.raw`HKCU\Software\Freally\FileManager`, '/f');
  if (hadFreallyKey) reg('import', regBackup);
  if (hadRun) reg('add', RUN, '/v', 'FreallyFileManager', '/t', 'REG_SZ', '/d', runValue, '/f');
  else reg('delete', RUN, '/v', 'FreallyFileManager', '/f');
  if (!hadPackage)
    spawnSync('powershell.exe', ['-NoProfile', '-Command', "Get-AppxPackage -Name 'Freally.FileManager.Shell' | Remove-AppxPackage"], {
      windowsHide: true,
      stdio: 'ignore',
    });
  for (const [dir, from] of moved.reverse()) {
    rmSync(dir, { recursive: true, force: true });
    renameSync(from, dir);
  }
  for (const dir of PROFILE) {
    if (!moved.some(([d]) => d === dir)) rmSync(dir, { recursive: true, force: true });
  }
  if (existsSync(handlerLog)) {
    console.log('▶ the handler inside Explorer said:');
    console.log(readFileSync(handlerLog, 'utf8').trim().split(/\r?\n/).slice(-40).join('\n'));
  } else {
    console.log('▶ the handler inside Explorer wrote nothing');
  }
  console.log('▶ put back: the profile, HKCU\\Software\\Freally, the Explorer entries, start with Windows, the Windows 11 menu');
}
console.log(`explorer pass: ${status === 0 ? 'passed' : 'FAILED'}`);
exit(status);
