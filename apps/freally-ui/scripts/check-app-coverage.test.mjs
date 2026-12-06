// The coverage check's reading of a run's skips (node --test).
//
// A test skipped is a hole, and fails the run: except the one skip a leg
// built beside the owner's own copy must make (`--own-target`, 2026-12-05):
// Explorer's entries are his, and the Explorer-entries test would drive his
// registered build. That skip is printed with its reason and leaves the run
// green; every other skip still fails it.

import assert from 'node:assert/strict';
import { test } from 'node:test';

import { ownerSkips } from './check-app-coverage.mjs';

const spec = (title, status, why) => ({
  title,
  tests: [{ annotations: why ? [{ type: 'skip', description: why }] : [], results: [{ status }] }],
});
const report = (...specs) => ({ suites: [{ specs }] });
const OWN = "the leg built into its own target beside the owner's build: Explorer's entries are his, untouched";

test("a skip for the owner's build is set aside, with its reason", () => {
  const aside = ownerSkips([report(spec('Explorer: the entries @shell.explorer-entries', 'skipped', OWN))]);
  assert.deepEqual([...aside], [['shell.explorer-entries', OWN]]);
});

test('any other skip is not set aside: it stays a hole', () => {
  const aside = ownerSkips([
    report(
      spec('Explorer: Windows only @shell.paste-move', 'skipped', "Explorer's paste is Windows-only"),
      spec('no reason @look.toggles', 'skipped', ''),
    ),
  ]);
  assert.equal(aside.size, 0);
});

test('a test that ran is never set aside', () => {
  assert.equal(ownerSkips([report(spec('ran @shell.explorer-entries', 'passed', OWN))]).size, 0);
  assert.equal(ownerSkips(null).size, 0);
});
