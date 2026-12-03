import { readFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

import { boostOutlived } from "../../src/lib/boost";

/**
 * A boost pauses the boosted job's running siblings until it is cleared.
 * Its Clear Boost was offered only while the job was active, so a boosted
 * job that finished, failed, was cancelled or removed left its siblings
 * paused for good (Gemini's review, B-106).
 */
describe("a boost outlives its job", () => {
  const boost = { queueId: 1, jobId: 3, paused: [4, 5] };
  const job = (id: number, state: string) => ({ id, state });

  it("while the job runs, is paused or waits, the boost stands", () => {
    for (const state of ["running", "paused", "pending"]) {
      expect(boostOutlived(boost, [job(3, state)])).toBe(false);
    }
  });

  it("once the job ended or left the list, the boost has outlived it", () => {
    for (const state of ["succeeded", "failed", "cancelled"]) {
      expect(boostOutlived(boost, [job(3, state), job(4, "paused")])).toBe(true);
    }
    expect(boostOutlived(boost, [job(4, "paused")])).toBe(true);
  });

  it("no boost, nothing to clear", () => {
    expect(boostOutlived(null, [])).toBe(false);
  });

  it("App clears an outlived boost, and drops a cleared one before boosting again", () => {
    const src = readFileSync(join(__dirname, "..", "..", "src", "App.svelte"), "utf8");
    expect(src).toMatch(/boostOutlived\(boost, \$jobs\)/);
    expect(src).toMatch(
      /if \(boost !== null\) \{\s*await queueClearBoost\(boost\.queueId, boost\.paused\);(\s*\/\/[^\n]*)*\s*boost = null;/,
    );
  });
});
