#!/usr/bin/env node
/**
 * Fill `e2e/app/coverage.json`'s `commands` from what a whole app-leg run
 * actually called (its ledger, `target/e2e-app/e2e-app/worked.jsonl`): each
 * feature claims the bridge commands its own passing tests called, and a
 * command a feature now drives leaves `notDriven`. Never invents a claim:
 * `check-app-coverage.mjs --report` holds every claim to the next run.
 *
 * Usage: node scripts/app-coverage-from-run.mjs [--report <report.json>]
 */

import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { argv } from 'node:process';
import { fileURLToPath } from 'node:url';

const UI = join(dirname(fileURLToPath(import.meta.url)), '..');
const REPO = join(UI, '..', '..');
const at = argv.indexOf('--report');
const reportPath = at >= 0 ? argv[at + 1] : join(REPO, 'target', 'e2e-app', 'report.json');
const workedPath = join(dirname(reportPath), 'e2e-app', 'worked.jsonl');
const TAG = /(?:^|\s)@([a-z][a-z0-9.-]*[a-z0-9])(?=\s|$)/g;

const passed = new Set();
const walk = (suite) => {
  for (const spec of suite.specs ?? [])
    if (spec.tests?.some((t) => t.results?.some((r) => r.status === 'passed'))) passed.add(spec.title);
  for (const child of suite.suites ?? []) walk(child);
};
// The main pass's report, and the restart pass's beside it when it ran.
const restartPath = join(dirname(reportPath), 'report-restart.json');
for (const path of [reportPath, ...(existsSync(restartPath) ? [restartPath] : [])])
  for (const suite of JSON.parse(readFileSync(path, 'utf8')).suites ?? []) walk(suite);

const worked = readFileSync(workedPath, 'utf8').split(/\r?\n/).filter(Boolean).map((l) => JSON.parse(l));
const byFeature = new Map();
for (const w of worked) {
  if (!passed.has(w.test)) continue;
  for (const [, tag] of `${w.test} `.matchAll(TAG)) {
    const set = byFeature.get(tag) ?? new Set();
    for (const c of w.calls ?? []) if (!c.startsWith('plugin:')) set.add(c);
    byFeature.set(tag, set);
  }
}

const file = join(UI, 'e2e', 'app', 'coverage.json');
const coverage = JSON.parse(readFileSync(file, 'utf8'));
let claimed = 0;
for (const feature of coverage.features) {
  const calls = byFeature.get(feature.id);
  if (!calls) continue;
  feature.commands = [...new Set([...(feature.commands ?? []), ...calls])].sort();
  claimed += feature.commands.length;
}
const driven = new Set(coverage.features.flatMap((f) => f.commands ?? []));
for (const command of Object.keys(coverage.notDriven)) if (driven.has(command)) delete coverage.notDriven[command];
writeFileSync(file, `${JSON.stringify(coverage, null, 2)}\n`);
console.log(
  `app-coverage-from-run: ${byFeature.size} features' calls read from ${passed.size} passing tests; ` +
    `${driven.size} commands now driven, ${Object.keys(coverage.notDriven).length} left in notDriven`,
);
