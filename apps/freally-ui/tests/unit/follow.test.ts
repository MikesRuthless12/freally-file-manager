import { describe, expect, it } from "vitest";

import { activeRowIndex, followPaused, scrollTopToCentre } from "../../src/lib/follow";

/**
 * Auto-scroll (owner, 2026-11-17: "the files should be copied and
 * scrolling with the file that's being copied, not just sitting at the
 * bottom of the list"): the activity list keeps the row being copied in
 * view, and a person's own scrolling pauses that for a moment.
 */
describe("following the copy", () => {
  it("follows the row being copied, not the last row", () => {
    const rows = [
      { phase: "done" },
      { phase: "done" },
      { phase: "progress" },
      { phase: "pending" },
      { phase: "pending" },
    ];
    expect(activeRowIndex(rows)).toBe(2);
    expect(activeRowIndex([{ phase: "done" }, { phase: "start" }, { phase: "pending" }])).toBe(1);
  });

  it("with several files at once, follows the furthest one along", () => {
    expect(activeRowIndex([{ phase: "progress" }, { phase: "done" }, { phase: "progress" }, { phase: "pending" }])).toBe(2);
  });

  it("with nothing being copied, follows nothing (the list stays at its end)", () => {
    expect(activeRowIndex([{ phase: "done" }, { phase: "error" }])).toBe(-1);
    expect(activeRowIndex([])).toBe(-1);
  });

  it("a person's own scrolling pauses it for a moment, then it follows again", () => {
    expect(followPaused(10_000, 12_000)).toBe(true);
    expect(followPaused(10_000, 14_100)).toBe(false);
    expect(followPaused(0, 1)).toBe(false, "never scrolled by hand");
  });

  it("puts the row in the middle of the list, never above its top", () => {
    expect(scrollTopToCentre({ rowTop: 1_000, rowHeight: 30, viewHeight: 300 })).toBe(865);
    expect(scrollTopToCentre({ rowTop: 20, rowHeight: 30, viewHeight: 300 })).toBe(0);
  });
});
