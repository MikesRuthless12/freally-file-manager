import { readFileSync } from "node:fs";
import { join } from "node:path";

import { flushSync, mount, unmount } from "svelte";
import { afterEach, describe, expect, it } from "vitest";

import CircularProgress from "../../src/lib/components/CircularProgress.svelte";

/**
 * THE FLEET DISPLAY (roadmap 17.5o): a job's ring and each file's ring on
 * the plot kit's pen: an unlit track and a lit arc through the share done,
 * in the kit's ring classes, its ink the state's own theme token.
 */

let mounted: ReturnType<typeof mount> | null = null;
function draw(props: Record<string, unknown>): HTMLElement {
  const target = document.createElement("div");
  document.body.append(target);
  mounted = mount(CircularProgress, { target, props: { status: "running", ...props } });
  flushSync();
  return target;
}

afterEach(() => {
  if (mounted) unmount(mounted);
  mounted = null;
  document.body.replaceChildren();
});

describe("the ring, on the kit's pen", () => {
  it("draws the kit's track and its lit arc through the share done", () => {
    const at = draw({ ratio: 0.25, size: 48, stroke: 5 });
    expect(at.querySelector("circle.plot-ring-track")).not.toBeNull();
    const arc = at.querySelector("path.plot-ring")!.getAttribute("d")!;
    // a quarter from twelve o'clock: it ends at three o'clock (24 + r, 24)
    expect(arc).toMatch(/A[\d.]+ [\d.]+ 0 0 1 45\.5 24(\.0)?$/);
  });

  it("says its share to a reader", () => {
    const ring = draw({ ratio: 0.634 }).querySelector("[role='progressbar']")!;
    expect(ring.getAttribute("aria-valuenow")).toBe("63");
  });

  it("draws no arc for nothing done, and a whole ring when the job is done", () => {
    expect(draw({ ratio: 0, status: "paused" }).querySelector("path.plot-ring")).toBeNull();
    unmount(mounted!);
    mounted = null;
    const whole = draw({ ratio: 0.4, status: "succeeded" }).querySelector("path.plot-ring")!;
    expect(whole.getAttribute("d")).toMatch(/A.*A/);
  });

  it("takes each state's ink from the theme's tokens, never a written-out colour", () => {
    const source = readFileSync(
      join(__dirname, "..", "..", "src", "lib", "components", "CircularProgress.svelte"),
      "utf8",
    );
    expect(source).not.toMatch(/#[0-9a-f]{3,8}\b|rgba?\(|hsla?\(/i);
    for (const token of ["--color-warning", "--color-error", "--color-success"])
      expect(source).toContain(token);
  });
});
