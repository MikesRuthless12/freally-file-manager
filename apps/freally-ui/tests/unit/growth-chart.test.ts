import { readFileSync } from "node:fs";
import { join } from "node:path";

import { flushSync, mount, unmount } from "svelte";
import { afterEach, describe, expect, it } from "vitest";

import GrowthChart from "../../src/lib/components/GrowthChart.svelte";

/**
 * THE FLEET DISPLAY (roadmap 17.5o): the Library's storage growth on the
 * plot kit's pen: a glass screen, a calibrated grid, a smooth lit line
 * through every snapshot laid out by its time, its light filled to the foot.
 */

const GIB = 1024 ** 3;
const DAY = 86_400_000;
const T0 = Date.UTC(2026, 9, 1);
const GROWTH = [
  { tsMs: T0, cumulativeUniqueBytes: 2.0 * GIB, snapshotCount: 1 },
  { tsMs: T0 + 1 * DAY, cumulativeUniqueBytes: 2.4 * GIB, snapshotCount: 2 },
  { tsMs: T0 + 2 * DAY, cumulativeUniqueBytes: 2.5 * GIB, snapshotCount: 3 },
  // a quiet month, then a jump
  { tsMs: T0 + 32 * DAY, cumulativeUniqueBytes: 6.1 * GIB, snapshotCount: 4 },
];

let mounted: ReturnType<typeof mount> | null = null;
function draw(growth = GROWTH): HTMLElement {
  const target = document.createElement("div");
  document.body.append(target);
  mounted = mount(GrowthChart, { target, props: { growth } });
  flushSync();
  return target;
}

afterEach(() => {
  if (mounted) unmount(mounted);
  mounted = null;
  document.body.replaceChildren();
});

describe("the storage growth, on the kit's screen", () => {
  it("is a glass screen with a calibrated grid in the size's own unit", () => {
    const at = draw();
    expect(at.querySelector("figure.plot-screen")).not.toBeNull();
    const figures = [...at.querySelectorAll("[data-testid='plot-rows'] text")].map((t) => t.textContent);
    expect(figures.some((f) => /GiB$/.test(f ?? ""))).toBe(true);
  });

  it("lights a smooth line through every snapshot and fills its light from the plot's ink", () => {
    const at = draw();
    expect(at.querySelector("path.plot-line")!.getAttribute("d")).toMatch(/C/);
    expect(at.querySelector("path.plot-fill")?.getAttribute("fill")).toMatch(/^url\(#.+-body\)$/);
  });

  it("lays the snapshots out by their time: the quiet month is most of the width", () => {
    const at = draw();
    const now = at.querySelector("circle.plot-now")!;
    // the last snapshot is at the plot's right edge (70 + 720)
    expect(Number(now.getAttribute("cx"))).toBeCloseTo(790, 0);
  });

  it("draws nothing for fewer than two snapshots", () => {
    expect(draw(GROWTH.slice(0, 1)).querySelector("figure")).toBeNull();
  });

  it("is the Library's growth picture, and the hand-drawn polyline is gone", () => {
    const source = readFileSync(
      join(__dirname, "..", "..", "src", "lib", "components", "LibraryDrawer.svelte"),
      "utf8",
    );
    expect(source).toContain("<GrowthChart");
    expect(source).not.toMatch(/<polyline|growthPoints/);
  });
});
