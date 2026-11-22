import { describe, expect, it } from "vitest";

import { newestFirst } from "../../src/lib/rail-order";

/**
 * The left rail's running jobs, newest first (owner, 2026-11-22: *"open up
 * the history starting from the top so that the left side of my app at the
 * top shows the most recent"*): the job being copied is at the top, in view,
 * with its progress.
 */
describe("the rail's running jobs", () => {
  it("are newest first, whatever order they come in", () => {
    const jobs = [{ id: 3 }, { id: 11 }, { id: 7 }];
    expect(newestFirst(jobs).map((j) => j.id)).toEqual([11, 7, 3]);
  });

  it("leave the store's own list as it was", () => {
    const jobs = [{ id: 1 }, { id: 2 }];
    newestFirst(jobs);
    expect(jobs.map((j) => j.id)).toEqual([1, 2]);
  });
});
