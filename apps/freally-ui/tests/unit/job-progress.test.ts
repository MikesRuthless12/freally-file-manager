import { describe, expect, it } from "vitest";

import { jobParts, jobRatio, jobWork, liveWork } from "../../src/lib/job-progress";

/**
 * With verify on, a job's work is its copy and its verify: the two halves of
 * one bar (owner, 2026-11-21: "if verify is on, is copying half of the
 * progressbar percentage and then verifying the other half … if not then it
 * should"). Until then a single file's verify restarted the bar at 0 %.
 */
describe("a job's progress with its verify pass", () => {
  const copying = { bytesDone: 500, bytesTotal: 1000, bytesVerified: 0 };
  const verifying = { bytesDone: 1000, bytesTotal: 1000, bytesVerified: 500 };
  const plain = { bytesDone: 500, bytesTotal: 1000, bytesVerified: null };

  it("is the copy and the verify as one whole", () => {
    expect(jobWork(copying)).toEqual({ done: 500, total: 2000 });
    expect(jobRatio(copying)).toBe(0.25);
    expect(jobRatio(verifying)).toBe(0.75);
    expect(jobRatio({ ...verifying, bytesVerified: 1000 })).toBe(1);
  });

  it("is the copy alone for a job that does not verify", () => {
    expect(jobWork(plain)).toEqual({ done: 500, total: 1000 });
    expect(jobRatio(plain)).toBe(0.5);
    expect(jobParts(plain)).toBeNull();
  });

  it("gives the bar its two halves", () => {
    expect(jobParts(copying)).toEqual({ copied: 0.5, verified: 0 });
    expect(jobParts(verifying)).toEqual({ copied: 1, verified: 0.5 });
  });

  it("adds up every live job, in halves only when every one verifies", () => {
    expect(liveWork([copying, verifying])).toEqual({ done: 2000, total: 4000, parts: { copied: 0.75, verified: 0.25 } });
    expect(liveWork([copying, plain])).toEqual({ done: 1000, total: 3000, parts: null });
    expect(liveWork([])).toEqual({ done: 0, total: 0, parts: null });
  });
});
