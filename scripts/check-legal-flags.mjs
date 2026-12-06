#!/usr/bin/env node
/**
 * ⛔ The legal gate: nothing flagged is released (the owner's rule *Always
 * legal, always disclosed*, 2026-11-30; TASK-LEGAL1).
 *
 * Reads the register in `docs/legal-review.md`: every table whose header has a
 * `Verdict` column. A row whose verdict is `flagged` (bold or not) is an open
 * flag, and while one is open this exits 1. The release workflow's preflight
 * runs it before anything is built, and `ci:local` runs it on every change. A
 * flag is closed by the clean alternative (change it, rebuild it from the
 * owner's own material, or leave it out), then its row says so.
 */

import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const cells = (line) =>
  line
    .trim()
    .replace(/^\|/, "")
    .replace(/\|$/, "")
    .split("|")
    .map((cell) => cell.trim());

const plain = (cell) => cell.replace(/[*_`]/g, "").trim().toLowerCase();

/** The first cell of every register row whose verdict is `flagged`. */
export function openFlags(markdown) {
  const flags = [];
  let verdictAt = -1;
  for (const line of markdown.split(/\r?\n/)) {
    if (!line.trim().startsWith("|")) {
      verdictAt = -1;
      continue;
    }
    const row = cells(line);
    if (verdictAt === -1) {
      verdictAt = row.findIndex((cell) => plain(cell) === "verdict");
      continue;
    }
    if (row.every((cell) => /^:?-+:?$/.test(cell))) continue;
    // The verdict's first word decides: "**flagged** (a question for the owner)" is a flag too
    // (found 2026-12-05 night: a reason after the word let a real flag through).
    if (/^flagged\b/.test(plain(row[verdictAt] ?? ""))) flags.push(row[0].replace(/[*`]/g, ""));
  }
  return flags;
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const root = join(dirname(fileURLToPath(import.meta.url)), "..");
  const flags = openFlags(readFileSync(join(root, "docs/legal-review.md"), "utf8"));
  if (flags.length) {
    console.error(
      `✗ legal gate: ${flags.length} open flag(s) in docs/legal-review.md; nothing is released while one is open:`,
    );
    for (const flag of flags) console.error(`  - ${flag}`);
    process.exit(1);
  }
  console.log("✓ legal gate: no open flag in docs/legal-review.md");
}
