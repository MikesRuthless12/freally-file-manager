import { describe, expect, it } from "vitest";

import { preflightStatus } from "../../src/lib/preflight";

/**
 * The free-space probe answered 0 both for a full disk and for "couldn't
 * tell", and the dialog read 0 as "couldn't tell": a copy onto a full disk
 * went ahead with a warning instead of being stopped (Gemini's review,
 * B-107). Unknown is `null` now; 0 is a full disk.
 */
describe("the preflight's answer", () => {
  it("a full disk blocks", () => {
    expect(preflightStatus(0, 10, 0)).toBe("block");
  });

  it("a probe that couldn't tell is unknown", () => {
    expect(preflightStatus(null, 10, 0)).toBe("unknown");
  });

  it("room, room into the reserve, and too little", () => {
    expect(preflightStatus(100, 10, 0)).toBe("ok");
    expect(preflightStatus(100, 95, 10)).toBe("warn");
    expect(preflightStatus(100, 101, 0)).toBe("block");
  });

  it("a source too big to count blocks only when the reserve is already gone", () => {
    expect(preflightStatus(5, -1, 10)).toBe("block");
    expect(preflightStatus(50, -1, 10)).toBe("unknown");
    expect(preflightStatus(null, -1, 10)).toBe("unknown");
  });
});
