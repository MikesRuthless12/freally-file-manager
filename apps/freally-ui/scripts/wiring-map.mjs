#!/usr/bin/env node
/**
 * THE RC MARK, part 3, the wiring check (roadmap 17.5m): every command the
 * bridge registers (`src-tauri/src/lib.rs`) traced from the interface to its
 * handler. For each command: the `ipc.ts` wrapper(s) that invoke it, and the
 * places in the interface (components, stores, windows) that call those
 * wrappers, or invoke the command directly. A command nothing in the
 * interface reaches is printed as UNWIRED: dead, or wired only from the CLI,
 * the shell or the mobile companion (said beside it in
 * `e2e/app/wiring.json`, each with why).
 *
 * Usage: node scripts/wiring-map.mjs [--json]
 */

import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { dirname, join, relative } from 'node:path';
import { argv, exit } from 'node:process';
import { fileURLToPath } from 'node:url';

import { bridgeCommands } from './check-app-coverage.mjs';

const UI = join(dirname(fileURLToPath(import.meta.url)), '..');
const SRC = join(UI, 'src');

function files(dir) {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) return /-kit$/.test(name) ? [] : files(path);
    return /\.(svelte|ts|js)$/.test(name) && !/\.d\.ts$/.test(name) ? [path] : [];
  });
}

const sources = files(SRC).map((path) => ({ path, rel: relative(UI, path), text: readFileSync(path, 'utf8') }));
const ipc = sources.find((s) => s.rel.replace(/\\/g, '/') === 'src/lib/ipc.ts');
if (!ipc) throw new Error('src/lib/ipc.ts not found');

/** The exported functions of ipc.ts and the commands each invokes. */
const wrappers = new Map();
// A function ends at a `}` alone on its line (an argument type's `})` doesn't).
for (const m of ipc.text.matchAll(/export\s+(?:async\s+)?function\s+(\w+)\s*(?:<[^>]*>)?\(([\s\S]*?)\r?\n\}(?=\r?\n|$)/g)) {
  const [, name, body] = m;
  // Generic arguments may nest (`invoke<Record<string, string>>(`).
  const commands = [...body.matchAll(/invoke(?:<.*?>)?\(\s*["'`]([a-z_0-9:|]+)["'`]/g)].map((x) => x[1]);
  wrappers.set(name, { body, commands });
}
// A wrapper that calls another wrapper reaches its commands too.
for (const [name, w] of wrappers)
  w.reaches = [...wrappers.keys()].filter((other) => other !== name && new RegExp(`\\b${other}\\(`).test(w.body));
const reached = (name, seen = new Set()) => {
  if (seen.has(name)) return [];
  seen.add(name);
  const w = wrappers.get(name);
  return [...w.commands, ...w.reaches.flatMap((o) => reached(o, seen))];
};
for (const [name, w] of wrappers) w.all = reached(name);

const commands = bridgeCommands(UI);
const wiring = existsSync(join(UI, 'e2e', 'app', 'wiring.json'))
  ? JSON.parse(readFileSync(join(UI, 'e2e', 'app', 'wiring.json'), 'utf8'))
  : {};

const rows = [];
for (const command of [...commands].sort()) {
  const via = [...wrappers].filter(([, w]) => w.all.includes(command)).map(([name]) => name);
  const callers = new Set();
  for (const s of sources) {
    if (s === ipc) {
      // ipc.ts itself: a wrapper that calls another wrapper counts once its caller is found.
      continue;
    }
    if (new RegExp(`["'\`]${command}["'\`]`).test(s.text)) callers.add(s.rel);
    for (const name of via) if (new RegExp(`\\b${name}\\b`).test(s.text)) callers.add(s.rel);
  }
  rows.push({ command, via, callers: [...callers].sort(), why: wiring[command] ?? null });
}

const unwired = rows.filter((r) => r.callers.length === 0);
if (argv.includes('--json')) {
  console.log(JSON.stringify(rows, null, 2));
} else {
  console.log(`wiring-map: ${rows.length} commands; ${rows.length - unwired.length} reached from the interface; ${unwired.length} not`);
  for (const r of unwired) console.log(`  UNWIRED ${r.command}${r.via.length ? ` (ipc.ts: ${r.via.join(', ')})` : ' (no ipc.ts wrapper)'}${r.why ? ` — ${r.why}` : ''}`);
}
const unexplained = unwired.filter((r) => !r.why);
exit(argv.includes('--strict') && unexplained.length ? 1 : 0);
