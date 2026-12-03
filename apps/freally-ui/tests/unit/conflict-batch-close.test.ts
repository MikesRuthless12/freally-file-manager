import { readFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

/**
 * The conflict batch dialog (Gemini's review, B-107):
 * - Close ran again while its first run was still skipping, and answered
 *   every waiting file twice;
 * - it cleared only the first job's rows, so with two jobs' questions the
 *   dialog stayed open on the other's;
 * - a pattern rule went on the first job only, so the other jobs' later
 *   clashes still asked;
 * - its rows were keyed by `src|dst`, which repeats when the same file
 *   clashes twice, and Svelte 5 refuses a repeated key.
 */
describe("the conflict batch dialog", () => {
  const ui = join(__dirname, "..", "..", "src", "lib");
  const modal = readFileSync(join(ui, "components", "ConflictBatchModal.svelte"), "utf8");
  const stores = readFileSync(join(ui, "stores.ts"), "utf8");
  const close = modal.slice(
    modal.indexOf("async function closeDialog("),
    modal.indexOf("\n  }\n", modal.indexOf("async function closeDialog(")),
  );
  const pattern = modal.slice(
    modal.indexOf("async function applyPattern("),
    modal.indexOf("\n  }\n", modal.indexOf("async function applyPattern(")),
  );

  it("closes once, and drops every row it showed", () => {
    expect(close).toMatch(/if \(busy\) return;\s*busy = true;/);
    expect(close).toContain("dropConflictRows(");
    expect(close).not.toContain("firstJobId");
  });

  it("puts a pattern rule on every job it shows", () => {
    expect(pattern).toMatch(/for \(const jobId of jobIds\)\s*await addConflictRule\(jobId, pattern, resolution\);/);
  });

  it("keys its rows by their own number", () => {
    expect(modal).toMatch(/\{#each rows as row, i \(row\.seq\)\}/);
    expect(stores).toMatch(/seq: nextConflictRow\+\+/g);
    expect(stores.match(/seq: nextConflictRow\+\+/g)?.length).toBe(2);
  });
});
