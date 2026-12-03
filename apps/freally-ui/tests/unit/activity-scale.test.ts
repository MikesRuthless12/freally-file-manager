import { readFileSync } from "node:fs";
import { join } from "node:path";

import { get } from "svelte/store";
import { afterEach, describe, expect, it, vi } from "vitest";

vi.mock("../../src/lib/ipc", async (original) => ({
  ...(await original<typeof import("../../src/lib/ipc")>()),
  enumerateTreeFiles: vi.fn(async () => ({
    files: Array.from({ length: 10_000 }, (_, i) => ({ path: `C:/src/f${i}.bin`, size: i })),
    overflow: false,
  })),
}));

import { sortActivity, tallyActivity } from "../../src/lib/activity-tally";
import { discardPreseededFor, fileActivity, preseedBeforeEnqueue } from "../../src/lib/stores";

/**
 * Gemini's review, O-10: with up to 250,000 rows in the activity list,
 * every 100 ms flush was rescanned by each component on its own and
 * re-sorted whole, and a pre-seed rebuilt a set of every key and copied
 * the list for each 256 rows, a frame apart (16 s for 250,000 files).
 */
type Row = {
  key: string;
  jobId: number;
  src: string;
  dst: string;
  phase: string;
  isDir: boolean;
  bytesTotal: number;
  addedAtMs: number;
};

const row = (i: number, jobId: number, phase: string, isDir = false): Row => ({
  key: `${jobId}:/a/d${i % 3}/f${i}`,
  jobId,
  src: `/a/d${i % 3}/f${i}`,
  dst: `/b/d${i % 3}/f${i}`,
  phase,
  isDir,
  bytesTotal: (i * 37) % 101,
  addedAtMs: 1000 + ((i * 7) % 50),
});

const PHASES = ["pending", "start", "progress", "done", "error", "source-changed", "dir"];
const rows: Row[] = Array.from({ length: 300 }, (_, i) =>
  row(i, i % 4, PHASES[(i * 5) % PHASES.length], i % 11 === 0),
);

describe("one pass tells every component what it showed", () => {
  const tally = tallyActivity(rows);

  it("the running head's file in flight and failures, per job", () => {
    for (const jobId of [0, 1, 2, 3]) {
      let current: Row | null = null;
      let failed = 0;
      for (const r of rows) {
        if (r.jobId !== jobId) continue;
        if (r.phase === "error" || r.phase === "source-changed") failed += 1;
        else if (!r.isDir && (r.phase === "start" || r.phase === "progress")) current = r;
      }
      expect(tally.byJob.get(jobId)?.current ?? null).toBe(current);
      expect(tally.byJob.get(jobId)?.failed ?? 0).toBe(failed);
    }
  });

  it("the folders each job is copying from and to", () => {
    for (const jobId of [0, 1, 2, 3]) {
      let newest: Row | undefined;
      for (let i = rows.length - 1; i >= 0; i--) {
        const r = rows[i];
        if (r.jobId === jobId && (r.phase === "start" || r.phase === "progress" || r.phase === "dir")) {
          newest = r;
          break;
        }
      }
      expect(tally.byJob.get(jobId)?.dirs?.src).toBe(newest ? newest.src.slice(0, newest.src.lastIndexOf("/")) : undefined);
    }
  });

  it("the compact view's counts and the files in flight", () => {
    expect(tally.done).toBe(rows.filter((r) => r.phase === "done").length);
    expect(tally.failed).toBe(rows.filter((r) => r.phase === "error" || r.phase === "source-changed").length);
    expect(tally.inFlight).toEqual(rows.filter((r) => !r.isDir && (r.phase === "start" || r.phase === "progress")));
  });

  it("the components read it instead of scanning the rows themselves", () => {
    const ui = join(__dirname, "..", "..", "src", "lib", "components", "window");
    const head = readFileSync(join(ui, "RunningHead.svelte"), "utf8");
    const compact = readFileSync(join(ui, "CompactView.svelte"), "utf8");
    expect(head).toContain("$activityTally");
    expect(head).not.toContain("for (const r of $fileActivity)");
    expect(compact).toContain("$activityTally");
    expect(compact).not.toContain("$fileActivity.filter(");
  });
});

describe("the activity list's order", () => {
  it("while a copy runs, the rows keep the order they came in", () => {
    expect(sortActivity(rows, "name-asc", true)).toBe(rows);
    expect(sortActivity(rows, "size-desc", true)).toBe(rows);
  });

  it("with nothing running, the chosen order", () => {
    const bySize = sortActivity(rows, "size-asc", false);
    for (let i = 1; i < bySize.length; i++) expect(bySize[i - 1].bytesTotal).toBeLessThanOrEqual(bySize[i].bytesTotal);
    expect(sortActivity(rows, "insertion", false)).toBe(rows);
  });
});

describe("a pre-seed", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
    discardPreseededFor(["C:/src"]);
  });

  it("adds 10,000 files in a few frames, each once", async () => {
    let frames = 0;
    vi.stubGlobal("requestAnimationFrame", (cb: () => void) => {
      frames += 1;
      setTimeout(cb, 0);
      return frames;
    });
    const first = await preseedBeforeEnqueue(["C:/src"]);
    expect(first).toEqual({ completed: true, fileCount: 10_000 });
    expect(frames).toBeLessThanOrEqual(3);
    await preseedBeforeEnqueue(["C:/src"]);
    const keys = get(fileActivity).map((r) => r.key);
    expect(keys.length).toBe(10_000);
    expect(new Set(keys).size).toBe(10_000);
  });
});

describe("the long lists Gemini named", () => {
  it("draw at most a few thousand rows", () => {
    const ui = join(__dirname, "..", "..", "src", "lib", "components");
    const history = readFileSync(join(ui, "HistoryDrawer.svelte"), "utf8");
    const restore = readFileSync(join(ui, "RestoreModal.svelte"), "utf8");
    expect(history).toMatch(/\{#each items\.slice\(0, SHOWN\) as it\}/);
    expect(restore).toMatch(/\{#each files\.slice\(0, SHOWN\) as f \(f\.path\)\}/);
    expect(history).toContain('t("window-files-more"');
    expect(restore).toContain('t("window-files-more"');
  });
});
