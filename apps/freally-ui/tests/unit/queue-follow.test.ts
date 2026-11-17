import { describe, expect, it } from "vitest";

import { queueToShow } from "../../src/lib/stores";
import type { JobDto } from "../../src/lib/types";

/**
 * A new job is shown where it went (found 2026-11-16 by the app leg: every
 * copy is routed to its drive's queue, "C: queue", and the window stayed on
 * an empty Default tab, as if nothing had happened).
 */

const job = (id: number, queueId: number, state: JobDto["state"]): JobDto =>
  ({ id, queueId, state, kind: "copy", src: `C:/s${id}`, dst: "D:/d", name: `s${id}` }) as unknown as JobDto;

describe("the queue tab a new job is shown in", () => {
  it("follows a new job to its queue when the tab in view holds nothing under way", () => {
    const added = job(1, 1, "pending");
    expect(queueToShow([added], 0, added)).toBe(1);
    const done = job(2, 1, "pending");
    expect(queueToShow([job(1, 0, "succeeded"), done], 0, done)).toBe(1);
  });

  it("never takes a tab with work under way away from the person watching it", () => {
    const added = job(2, 1, "pending");
    expect(queueToShow([job(1, 0, "running"), added], 0, added)).toBe(0);
    expect(queueToShow([job(1, 0, "paused"), added], 0, added)).toBe(0);
  });

  it("stays where it is when the job joins the tab in view", () => {
    const added = job(3, 1, "pending");
    expect(queueToShow([added], 1, added)).toBe(1);
  });
});
