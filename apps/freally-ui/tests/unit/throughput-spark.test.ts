import { flushSync, mount, unmount } from "svelte";
import { afterEach, describe, expect, it } from "vitest";

import ThroughputSpark from "../../src/lib/components/ThroughputSpark.svelte";

/**
 * THE FLEET DISPLAY (roadmap 17.5o): the Header's throughput sparkline on
 * the plot kit's pen: a small glass screen, the samples' light filled to
 * the foot, a smooth lit line through every sample, the value now a dot.
 */

const MIB = 1024 * 1024;

let mounted: ReturnType<typeof mount> | null = null;
function draw(samples: number[]): HTMLElement {
  const target = document.createElement("div");
  document.body.append(target);
  mounted = mount(ThroughputSpark, { target, props: { samples } });
  flushSync();
  return target;
}

afterEach(() => {
  if (mounted) unmount(mounted);
  mounted = null;
  document.body.replaceChildren();
});

describe("the throughput, on the kit's small screen", () => {
  const samples = [380, 402, 415, 398, 351, 220, 184, 240, 330, 401, 418, 412].map((m) => m * MIB);

  it("is a small glass screen, its words for a reader", () => {
    const at = draw(samples);
    const screen = at.querySelector("figure.plot-screen");
    expect(screen?.getAttribute("data-size")).toBe("small");
    expect(screen?.getAttribute("aria-label")).toBeTruthy();
  });

  it("fills the samples' light from the plot's own ink, and lights a smooth line over it", () => {
    const at = draw(samples);
    const fill = at.querySelector("path.plot-fill");
    expect(fill?.getAttribute("fill")).toMatch(/^url\(#.+-body\)$/);
    const line = at.querySelector("path.plot-line")!.getAttribute("d")!;
    // a curve, not straight segments: cubic pieces through the samples
    expect(line).toMatch(/C/);
  });

  it("marks the value now at the last sample, whole inside the screen", () => {
    const at = draw(samples);
    const now = at.querySelector("circle.plot-now")!;
    const cx = Number(now.getAttribute("cx"));
    const r = Number(now.getAttribute("r"));
    // the last sample stands at the plot's right, with room for its dot
    expect(cx + r).toBeLessThanOrEqual(112);
    expect(cx).toBeGreaterThan(105);
  });

  it("draws no colour of its own", () => {
    expect(draw(samples).innerHTML).not.toMatch(/#[0-9a-f]{3,8}\b|rgb\(|hsl\(/i);
  });

  it("draws nothing before there are two samples to join", () => {
    expect(draw([]).querySelector("figure")).toBeNull();
    expect(draw([400 * MIB]).querySelector("figure")).toBeNull();
  });
});
