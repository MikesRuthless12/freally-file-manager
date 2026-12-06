// The legal gate (the owner's rule *Always legal, always disclosed*, 2026-11-30;
// TASK-LEGAL1): nothing flagged is released. `check-legal-flags.mjs` reads the
// register in docs/legal-review.md and refuses while any row's verdict is
// `flagged`; the release workflow's preflight and `ci:local` both run it.
//
// Run: node --test scripts/check-legal-flags.test.mjs  (npm run scripts:test)

import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

import { openFlags } from "./check-legal-flags.mjs";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..");

const register = (rows) =>
  [
    "# Legal review",
    "",
    "## The register",
    "",
    "| What | Verdict | Why | Date |",
    "|---|---|---|---|",
    ...rows,
    "",
  ].join("\n");

test("a flagged row is an open flag", () => {
  const flags = openFlags(
    register([
      "| The engine | cleared | own code | 2026-12-05 |",
      "| The word tables | **flagged** | licence unclear | 2026-12-05 |",
    ]),
  );
  assert.deepEqual(flags, ["The word tables"]);
});

// Found 2026-12-05 night: a verdict cell with its reason after the word
// ("**flagged** (a question for the owner)") read as no flag at all, so the
// gate passed a real one.
test("a flagged row with its reason in the verdict cell is still an open flag", () => {
  const flags = openFlags(
    register([
      "| The journal | **flagged** (a question for the owner) | a pending patent | 2026-12-05 |",
      "| The engine | cleared (own code) | own code | 2026-12-05 |",
    ]),
  );
  assert.deepEqual(flags, ["The journal"]);
});

test("cleared, changed and held rows are not flags, and prose saying 'flagged' is not a row", () => {
  const text =
    register([
      "| The engine | cleared | own code | 2026-12-05 |",
      "| PDF import | changed | protected PDFs refused | 2026-12-05 |",
      "| Voice commands | held | removed in 1.1.0 | 2026-12-05 |",
    ]) + "\nNothing flagged is released.\n";
  assert.deepEqual(openFlags(text), []);
});

test("this repository's register has no open flag", () => {
  const text = readFileSync(join(ROOT, "docs/legal-review.md"), "utf8");
  assert.match(text, /\| *What *\| *Verdict *\|/, "the register table is missing");
  assert.deepEqual(openFlags(text), []);
});

test("the release workflow runs the gate", () => {
  const yml = readFileSync(join(ROOT, ".github/workflows/release.yml"), "utf8");
  assert.match(yml, /node scripts\/check-legal-flags\.mjs/);
});

test("ci:local runs the gate", () => {
  const ci = readFileSync(join(ROOT, "scripts/ci-local.mjs"), "utf8");
  assert.match(ci, /check-legal-flags/);
});
