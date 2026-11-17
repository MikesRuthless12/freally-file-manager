import { flushSync, mount, unmount } from "svelte";
import { afterEach, describe, expect, it } from "vitest";

import KindsChart from "../../src/lib/components/KindsChart.svelte";

/**
 * THE FLEET DISPLAY (roadmap 17.5o): the Totals drawer's "by kind" on the
 * plot kit's pen: one lying bar for each kind, its run as long as its share
 * of everything copied, its name and its size beside it.
 */

const GIB = 1024 ** 3;
const KINDS = [
  { kind: "copy", bytes: 41.5 * GIB, files: 33010, jobs: 150 },
  { kind: "move", bytes: 14.2 * GIB, files: 11020, jobs: 48 },
  { kind: "verify", bytes: 5.5 * GIB, files: 4181, jobs: 15 },
];

let mounted: ReturnType<typeof mount> | null = null;
function draw(byKind = KINDS): HTMLElement {
  const target = document.createElement("div");
  document.body.append(target);
  mounted = mount(KindsChart, {
    target,
    props: { byKind, name: (kind: string) => `kind:${kind}` },
  });
  flushSync();
  return target;
}

afterEach(() => {
  if (mounted) unmount(mounted);
  mounted = null;
  document.body.replaceChildren();
});

describe("the kinds, on the kit's screen", () => {
  it("is a glass screen with one lying bar for each kind", () => {
    const at = draw();
    expect(at.querySelector("figure.plot-screen")).not.toBeNull();
    expect(at.querySelectorAll("rect.plot-track")).toHaveLength(3);
    expect(at.querySelectorAll("rect.plot-run")).toHaveLength(3);
  });

  it("runs each bar as far as its share of everything copied", () => {
    const at = draw();
    const runs = [...at.querySelectorAll("rect.plot-run")].map((r) => Number(r.getAttribute("width")));
    const track = Number(at.querySelector("rect.plot-track")!.getAttribute("width"));
    const all = KINDS.reduce((s, k) => s + k.bytes, 0);
    expect(runs[0] / track).toBeCloseTo(KINDS[0].bytes / all, 2);
    expect(runs[0]).toBeGreaterThan(runs[1]);
    expect(runs[1]).toBeGreaterThan(runs[2]);
  });

  it("names each kind in the app's words and tells its size", () => {
    const at = draw();
    const words = [...at.querySelectorAll("text")].map((t) => t.textContent);
    expect(words).toContain("kind:copy");
    expect(words).toContain("kind:verify");
    expect(words.some((w) => /^41\.5 GiB$/.test(w ?? ""))).toBe(true);
  });

  it("draws no colour of its own", () => {
    expect(draw().innerHTML).not.toMatch(/#[0-9a-f]{3,8}\b|rgb\(|hsl\(/i);
  });

  it("draws no bar when nothing was copied", () => {
    const at = draw([]);
    expect(at.querySelectorAll("rect.plot-run")).toHaveLength(0);
  });
});
