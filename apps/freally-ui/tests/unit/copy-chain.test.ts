import { describe, expect, it } from "vitest";

import { DONE_HOLD_MS, jobOfLabel, leavesAfter, panelPhase, troubles } from "../../src/lib/chain";

/**
 * Roadmap 17.5aj — the copy chain (owner, 2026-11-22: "when one ends it
 * should remove that part of the chain"). A copy that ends cleanly says Done
 * for about two seconds and leaves; one with errors, skipped files or
 * conflicts stays, marked, until the person closes it; a cancelled one leaves
 * at once.
 */

describe("a copy chain panel", () => {
  it("knows its job from its window's label, and nothing else is a panel", () => {
    expect(jobOfLabel("chain-42")).toBe(42);
    expect(jobOfLabel("chain-")).toBeNull();
    expect(jobOfLabel("chain-4x")).toBeNull();
    expect(jobOfLabel("main")).toBeNull();
  });

  it("says what its copy is doing", () => {
    expect(panelPhase(null, false)).toBe("waiting");
    expect(panelPhase({ state: "pending" }, false)).toBe("waiting");
    expect(panelPhase({ state: "running" }, false)).toBe("running");
    expect(panelPhase({ state: "paused" }, true)).toBe("paused");
    expect(panelPhase({ state: "succeeded" }, false)).toBe("done");
    expect(panelPhase({ state: "succeeded" }, true)).toBe("done-problems");
    expect(panelPhase({ state: "failed" }, false)).toBe("failed");
    expect(panelPhase({ state: "cancelled" }, false)).toBe("cancelled");
  });

  it("leaves after Done, at once when cancelled, and stays with anything to see", () => {
    expect(leavesAfter("done")).toBe(DONE_HOLD_MS);
    expect(DONE_HOLD_MS).toBe(2000);
    expect(leavesAfter("cancelled")).toBe(0);
    for (const stays of ["waiting", "running", "paused", "done-problems", "failed"] as const) {
      expect(leavesAfter(stays), stays).toBeNull();
    }
  });

  it("counts an error or a clash its copy asked about, and a file a rule skipped", () => {
    expect(troubles("error", null)).toBe(true);
    expect(troubles("collision", null)).toBe(true);
    expect(troubles("auto-resolved", "skip")).toBe(true);
    expect(troubles("auto-resolved", "abort")).toBe(true);
    expect(troubles("auto-resolved", "overwrite")).toBe(false);
    expect(troubles("auto-resolved", "rename")).toBe(false);
  });
});
