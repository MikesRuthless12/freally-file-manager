/**
 * The owner's own Freally entries in the registry: saved before the app leg
 * and put back after it exactly as they were found.
 *
 * Why (found 2026-12-07): the leg's tests write the Explorer entries
 * (`--register-shell`), the copy handler's choice and its program's path,
 * and the copy handler's loader in the Run key, all in his own registry. The
 * Explorer test judged "he has entries" by the paste command alone and took
 * his right-drag entries away; the rest stayed as the last test left them,
 * with no record of what they had been. Only what the leg changed is
 * touched: a key found as it is now is left alone.
 *
 * Windows only (`reg.exe`); elsewhere the leg has nothing of his to keep.
 */

import { execFileSync, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

/** Every key of his the leg can write, whole. */
export const OWNER_KEYS = [
  String.raw`HKCU\Software\Freally\FileManager`,
  String.raw`HKCU\Software\Classes\Directory\Background\shell\Freally.Paste`,
  String.raw`HKCU\Software\Classes\Directory\shellex\DragDropHandlers\Freally.Drop`,
  String.raw`HKCU\Software\Classes\CLSID\{A7D2C004-C097-4C96-8F7A-5C970C097004}`,
];
/** The copy handler's loader: one value in a key that holds other programs' too. */
export const RUN_KEY = String.raw`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`;
export const RUN_VALUE = 'FreallyCopyHandler';

const reg = (args) =>
  execFileSync('reg.exe', args, { windowsHide: true, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] });

/** A key's export as text, or null when it is absent. */
function exportKey(key, file, run) {
  try {
    run(['export', key, file, '/y']);
    return readFileSync(file, 'utf16le');
  } catch {
    return null;
  }
}

/** The Run value's text, or null when it is absent. */
function runValueNow(run) {
  try {
    const line = run(['query', RUN_KEY, '/v', RUN_VALUE])
      .split(/\r?\n/)
      .find((l) => l.includes(RUN_VALUE) && /REG_(EXPAND_)?SZ/.test(l));
    return line ? line.replace(/^.*?REG_(EXPAND_)?SZ\s{4}/, '').trimEnd() : null;
  } catch {
    return null;
  }
}

/** A `.reg` file that sets the Run value alone (an import adds to a key, it removes nothing). */
export function runValueReg(value) {
  const escaped = value.replace(/\\/g, '\\\\').replace(/"/g, '\\"');
  return (
    'Windows Registry Editor Version 5.00\r\n\r\n' +
    `[HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Run]\r\n` +
    `"${RUN_VALUE}"="${escaped}"\r\n`
  );
}

/** Everything of his as it is before the leg, its copies kept in `dir`. */
export function saveOwnerRegistry(dir, run = reg) {
  mkdirSync(dir, { recursive: true });
  const keys = OWNER_KEYS.map((key, i) => {
    const file = join(dir, `owner-key-${i}.reg`);
    const text = exportKey(key, file, run);
    return { key, file: text === null ? null : file, text };
  });
  const runValue = runValueNow(run);
  let runFile = null;
  if (runValue !== null) {
    runFile = join(dir, 'owner-run.reg');
    writeFileSync(runFile, `﻿${runValueReg(runValue)}`, 'utf16le');
  }
  return { dir, keys, runValue, runFile };
}

/**
 * The `reg.exe` calls that put back what the leg changed, in order: `now`
 * is the registry after the leg (each key's export text, the Run value).
 */
export function restoreSteps(saved, now) {
  const steps = [];
  saved.keys.forEach(({ key, file, text }, i) => {
    if (now.keys[i] === text) return;
    if (now.keys[i] !== null) steps.push({ args: ['delete', key, '/f'], mayFail: true });
    if (file) steps.push({ args: ['import', file] });
  });
  if (now.runValue !== saved.runValue) {
    steps.push(
      saved.runValue === null
        ? { args: ['delete', RUN_KEY, '/v', RUN_VALUE, '/f'], mayFail: true }
        : { args: ['import', saved.runFile] },
    );
  }
  return steps;
}

/** Put back what the leg changed; returns what it did, for the log. */
export function restoreOwnerRegistry(saved, run = reg) {
  const nowDir = join(saved.dir, 'after');
  mkdirSync(nowDir, { recursive: true });
  const now = {
    keys: OWNER_KEYS.map((key, i) => exportKey(key, join(nowDir, `owner-key-${i}.reg`), run)),
    runValue: runValueNow(run),
  };
  const steps = restoreSteps(saved, now);
  for (const step of steps) {
    try {
      run(step.args);
    } catch (error) {
      if (!step.mayFail) throw error;
    }
  }
  return steps;
}

/**
 * The file the leg's Explorer tests write their own run times to, one
 * `[from, to]` (milliseconds) a line, in the leg's scratch folder.
 */
export const LOADER_WINDOWS = 'loader-windows.jsonl';

/** The run times written to `file`, as dates; none when there is no file. */
export function readLoaderWindows(file) {
  if (!existsSync(file)) return [];
  return readFileSync(file, 'utf8')
    .split(/\r?\n/)
    .filter(Boolean)
    .map((line) => JSON.parse(line).map((ms) => new Date(ms)));
}

/**
 * Which of the loaders found are the leg's: started since it began, while
 * one of its own Explorer tests ran (the only tests that run the app outside
 * portable mode, which never starts one). Found 2026-12-07: a loader the
 * owner's own Explorer started while the leg ran its Library tests (his copy
 * handler is Freally) was taken for the leg's and stopped.
 */
export function loadersToStop(found, since, windows) {
  return found
    .filter(({ created }) => created >= since && windows.some(([from, to]) => created >= from && created <= to))
    .map(({ pid }) => pid);
}

/**
 * The copy handler's loaders (`--copy-handler`) the leg's tests started
 * (`loadersToStop`), stopped by their process ids; every other is left be.
 */
export function stopLeftoverLoaders(since, windows) {
  const script =
    "Get-CimInstance Win32_Process -Filter \"Name='freally-file-manager.exe'\" | " +
    "Where-Object { $_.CommandLine -like '*--copy-handler*' } | " +
    'ForEach-Object { "$($_.ProcessId) $($_.CreationDate.ToUniversalTime().ToString(\'o\'))" }';
  const out = spawnSync('powershell', ['-NoProfile', '-Command', script], { encoding: 'utf8', windowsHide: true }).stdout ?? '';
  const found = out
    .split(/\r?\n/)
    .filter(Boolean)
    .map((line) => {
      const [pid, created] = line.trim().split(' ');
      return { pid: Number(pid), created: new Date(created) };
    });
  const stopped = loadersToStop(found, since, windows);
  for (const pid of stopped) spawnSync('taskkill', ['/PID', String(pid), '/F'], { windowsHide: true });
  return stopped;
}
