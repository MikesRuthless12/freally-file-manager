import { describe, expect, it } from "vitest";

import { DONE_HOLD_MS, jobOfLabel, leavesAfter, panelPhase, troubles, waitingToBeShown } from "../../src/lib/chain";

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

/**
 * Found by the app leg (2026-12-06, @window.copy-chain): a copy whose first
 * file failed at once raised its question before its panel had loaded; the
 * panel never heard it, so the copy was never shown in the main window, where
 * the question waited (hidden, after a cold paste). The main window, which
 * holds every question, shows the chained copy a question waits on.
 */
describe("a question waiting on a chained copy", () => {
  const chain = { members: [3, 4, 5], expanded: [] as number[] };
  it("shows that copy, the first one asked, and only a copy of the chain", () => {
    expect(waitingToBeShown(chain, [4])).toBe(4);
    expect(waitingToBeShown(chain, [9, 5, 4])).toBe(5);
    expect(waitingToBeShown(chain, [9])).toBeNull();
    expect(waitingToBeShown(chain, [])).toBeNull();
  });
  it("leaves it alone once it is shown", () => {
    expect(waitingToBeShown({ members: [3, 4], expanded: [4] }, [4])).toBeNull();
    // another copy is shown: the one asked waits its turn
    expect(waitingToBeShown({ members: [3, 4], expanded: [3] }, [4])).toBeNull();
  });
});
