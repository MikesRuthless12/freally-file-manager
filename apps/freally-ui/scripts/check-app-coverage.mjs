#!/usr/bin/env node
/**
 * ⛔ The app leg covers every feature (roadmap 17.5k; the owner, 2026-10-24:
 * *"i want every single feature from phase 0 to whatever phase its on
 * tested and proven to work e2e"*). The coverage list
 * (`e2e/app/coverage.json`) held against the specs and the app's bridge.
 * Freally Flipcopy's gate, ported. It fails when
 *
 *  - a feature has no spec, or its spec carries no test tagged `@<id>`;
 *  - a spec carries a tag no feature has;
 *  - a bridge command (every one `src-tauri/src/lib.rs` registers) is driven
 *    by no feature and not named in `notDriven` with why, so a new command,
 *    which is a new feature, cannot join the app unseen; or `notDriven` names
 *    one that is not a command.
 *
 * After a whole run (`--report <report.json>`, `e2e-app.mjs`) it also fails
 * when a feature has no passed test (a skipped one is a hole), and, with the
 * run's ledger beside the report (`worked.jsonl`), when a feature claims a
 * command no test of the run called.
 *
 * `notDriven` is not a pass: every command in it is printed, counted, as a
 * hole the leg has not closed, unless its reason says why a browser never
 * can (`"never: …"`).
 *
 * Usage: node scripts/check-app-coverage.mjs [--report <file>] [--worked <file>]
 */

import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { argv, exit } from 'node:process';
import { fileURLToPath } from 'node:url';

const UI = join(dirname(fileURLToPath(import.meta.url)), '..');
const TOOL = 'check-app-coverage';

/** Every command the app's bridge registers. */
export function bridgeCommands(root = UI) {
  const lib = readFileSync(join(root, 'src-tauri', 'src', 'lib.rs'), 'utf8');
  const start = lib.indexOf('generate_handler![');
  const end = lib.indexOf('\n        ])', start);
  const body = lib
    .slice(start + 'generate_handler!['.length, end)
    .replace(/\/\/[^\n]*/g, '')
    .replace(/#\[cfg\([^\]]*\)\]/g, '');
  return new Set(
    body
      .split(',')
      .map((c) => c.trim().split('::').pop())
      .filter((c) => /^[a-z_0-9]+$/.test(c ?? '')),
  );
}

const TAG = /(?:^|\s)@([a-z][a-z0-9.-]*[a-z0-9])(?=\s|$)/g;

/** Every problem, and the holes `notDriven` admits. */
/** The one skip a leg built beside the owner's own copy must make (`--own-target`). */
const OWN_TARGET_SKIP = /^the leg built into its own target/;

/**
 * The features a run skipped only because the leg was built beside the
 * owner's own copy (`--own-target`, 2026-12-05): Explorer's entries are his,
 * and the Explorer-entries test would drive his registered build. Each is
 * printed with its reason and leaves the run green; every other skip stays a
 * hole that fails it.
 *
 * @returns {Map<string, string>} feature id → the reason given
 */
export function ownerSkips(report) {
  const aside = new Map();
  const walk = (suite) => {
    for (const spec of suite.specs ?? [])
      for (const t of spec.tests ?? []) {
        const why = (t.annotations ?? []).find((a) => a.type === 'skip')?.description ?? '';
        const skipped = (t.results ?? []).length > 0 && t.results.every((r) => r.status === 'skipped');
        if (skipped && OWN_TARGET_SKIP.test(why))
          for (const [, tag] of `${spec.title} `.matchAll(TAG)) aside.set(tag, why);
      }
    for (const child of suite.suites ?? []) walk(child);
  };
  for (const one of report ? (Array.isArray(report) ? report : [report]) : []) for (const suite of one.suites ?? []) walk(suite);
  return aside;
}

export function problemsOf(root = UI, report = null, worked = null) {
  const coverage = JSON.parse(readFileSync(join(root, 'e2e', 'app', 'coverage.json'), 'utf8'));
  const problems = [];
  /** Skipped for the owner's build, said with why (see `ownerSkips`). */
  const asides = [];
  const ids = new Set(coverage.features.map((f) => f.id));
  if (ids.size !== coverage.features.length) problems.push('two features share an id');
  const specDir = join(root, 'e2e', 'app');
  // The main pass's specs, the restart pass's and the intro pass's
  // (`relaunch/`, `intro/`, named `relaunch/<file>`, `intro/<file>` in the
  // coverage list).
  const specsIn = (dir, prefix) =>
    existsSync(dir)
      ? readdirSync(dir)
          .filter((f) => f.endsWith('.spec.ts'))
          .map((f) => [`${prefix}${f}`, readFileSync(join(dir, f), 'utf8')])
      : [];
  const specs = Object.fromEntries([
    ...specsIn(specDir, ''),
    ...specsIn(join(specDir, 'relaunch'), 'relaunch/'),
    ...specsIn(join(specDir, 'intro'), 'intro/'),
  ]);
  const tagsIn = (text) => {
    const out = new Set();
    for (const [, , body] of text.matchAll(/(['`"])((?:(?!\1)[^\n])*)\1/g))
      for (const [, tag] of body.matchAll(TAG)) out.add(tag);
    return out;
  };

  for (const feature of coverage.features) {
    if (!feature.specs?.length) problems.push(`${feature.id}: no spec drives it`);
    for (const spec of feature.specs ?? []) {
      if (!specs[spec]) problems.push(`${feature.id}: its spec e2e/app/${spec} is missing`);
      else if (!tagsIn(specs[spec]).has(feature.id))
        problems.push(`${feature.id}: e2e/app/${spec} carries no @${feature.id} tag`);
    }
  }
  for (const [file, text] of Object.entries(specs))
    for (const tag of tagsIn(text)) if (!ids.has(tag)) problems.push(`e2e/app/${file}: @${tag} is no feature`);

  const commands = bridgeCommands(root);
  if (commands.size < 100) problems.push(`the bridge's commands were not read (${commands.size})`);
  const driven = new Set(coverage.features.flatMap((f) => f.commands ?? []));
  const notDriven = coverage.notDriven ?? {};
  for (const command of commands)
    if (!driven.has(command) && !(command in notDriven))
      problems.push(`the ${command} command is driven by no feature, and notDriven says not why`);
  for (const [command, why] of Object.entries(notDriven)) {
    if (!commands.has(command)) problems.push(`notDriven names ${command}, no command`);
    if (driven.has(command)) problems.push(`notDriven names ${command}, which a feature drives`);
    if (typeof why !== 'string' || why.length < 20) problems.push(`notDriven: ${command} needs its reason`);
  }
  for (const command of driven)
    if (!commands.has(command) && !command.startsWith('plugin:'))
      problems.push(`a feature drives ${command}, no command`);

  if (report) {
    const passed = new Set();
    const walk = (suite) => {
      for (const spec of suite.specs ?? [])
        if (spec.tests?.some((t) => t.results?.some((r) => r.status === 'passed')))
          for (const [, tag] of `${spec.title} `.matchAll(TAG)) passed.add(tag);
      for (const child of suite.suites ?? []) walk(child);
    };
    // One report, or every pass's together.
    for (const one of Array.isArray(report) ? report : [report])
      for (const suite of one.suites ?? []) walk(suite);
    const aside = ownerSkips(report);
    for (const id of ids) {
      if (passed.has(id)) continue;
      if (aside.has(id)) asides.push([id, aside.get(id)]);
      else problems.push(`${id}: no test of it passed`);
    }
  }
  if (worked) {
    const called = new Set(worked.flatMap((w) => w.calls ?? []));
    for (const feature of coverage.features)
      for (const command of feature.commands ?? [])
        if (!called.has(command)) problems.push(`${feature.id} claims ${command}, which no test of the run called`);
  }
  // THE WEBKIT LEG (17.5l): every feature once in WebKit (`e2e/webkit/`, a
  // `feature("<id>", …)` test), or why it cannot be (`webkit: "never: …"`).
  const webkitDir = join(root, 'e2e', 'webkit');
  const inWebkit = new Set(
    (existsSync(webkitDir) ? readdirSync(webkitDir).filter((f) => f.endsWith('.spec.ts')) : []).flatMap((f) =>
      [...readFileSync(join(webkitDir, f), 'utf8').matchAll(/\bfeature\("([a-z][\w.-]*)"/g)].map((m) => m[1]),
    ),
  );
  for (const feature of coverage.features) {
    const never = /^never:/.test(String(feature.webkit ?? ''));
    if (!inWebkit.has(feature.id) && !never) problems.push(`${feature.id}: no WebKit test (e2e/webkit/), and no reason it cannot have one`);
    if (inWebkit.has(feature.id) && never) problems.push(`${feature.id}: a WebKit test, yet marked never`);
  }
  for (const id of inWebkit) if (!ids.has(id)) problems.push(`e2e/webkit: ${id} is no feature`);

  const holes = Object.entries(notDriven).filter(([, why]) => !/^never:/.test(String(why)));
  return { problems, holes, asides, coverage, commands, driven };
}

const isMain = process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1];
if (isMain) {
  // `--report` once, or once per pass (the main pass's, the restart pass's).
  const reportPaths = argv.flatMap((a, i) => (a === '--report' && argv[i + 1] ? [argv[i + 1]] : []));
  const reportPath = reportPaths[0] ?? null;
  const report = reportPaths.length ? reportPaths.map((p) => JSON.parse(readFileSync(p, 'utf8'))) : null;
  const wAt = argv.indexOf('--worked');
  const workedPath = wAt >= 0 ? argv[wAt + 1] : reportPath ? join(dirname(reportPath), 'e2e-app', 'worked.jsonl') : null;
  const worked =
    workedPath && existsSync(workedPath)
      ? readFileSync(workedPath, 'utf8').split(/\r?\n/).filter(Boolean).map((l) => JSON.parse(l))
      : null;
  const { problems, holes, asides, coverage, commands, driven } = problemsOf(UI, report, worked);
  console.log(
    `${TOOL}: ${coverage.features.length} features; ${driven.size} of ${commands.size} bridge commands driven; ` +
      `${holes.length} not yet driven (holes the leg has not closed)`,
  );
  for (const [command, why] of holes.slice(0, 400)) console.log(`  hole: ${command} — ${why}`);
  for (const [id, why] of asides) console.log(`  SKIPPED: ${id} — ${why}`);
  if (problems.length) {
    console.error(`${TOOL}: the app leg does not cover the app (${problems.length}):`);
    for (const p of problems) console.error(`  - ${p}`);
    exit(1);
  }
  console.log(`${TOOL}: every feature has its spec${report ? ' and a passed test' : ''}; every command driven or said why not`);
}
