import { readFileSync } from "node:fs";
import { join } from "node:path";

import { flushSync, mount, unmount } from "svelte";
import { afterEach, describe, expect, it } from "vitest";

import Wordmark, { DEPTH, layerColour, NAME, versionLabel } from "../../src/lib/components/Wordmark.svelte";

/**
 * THE TURNING WORDMARK (roadmap 17.5f): Freally MIDI Master's, ported
 * number for number. The caption draws no title; this is the title.
 */

let mounted: ReturnType<typeof mount> | null = null;
afterEach(() => {
  if (mounted) unmount(mounted);
  mounted = null;
  document.body.replaceChildren();
});

function draw(): HTMLElement {
  const target = document.createElement("div");
  document.body.append(target);
  mounted = mount(Wordmark, { target });
  flushSync();
  return target;
}

describe("the wordmark", () => {
  // Its turn kept the window drawing forever, and every copy on the PC ran
  // slower while it turned (2026-11-21: 5.59 s against 4.62 s for 10,000
  // small files). The owner, 2026-11-22: *"let's stop the wordmark from
  // spinning"*. It stands still, facing front, always.
  it("stands still, facing front: it never turns", () => {
    const source = readFileSync(join(__dirname, "..", "..", "src", "lib", "components", "Wordmark.svelte"), "utf8");
    expect(source).not.toMatch(/animation:\s*wordmark-turn/);
    expect(source).not.toContain("@keyframes wordmark-turn");
    expect(draw().querySelector(".wordmark__spin")?.getAnimations?.() ?? []).toEqual([]);
  });

  it("is an extrusion: ten copies of the name, back to front, each a step deeper", () => {
    const layers = [...draw().querySelectorAll(".wordmark__layer")] as HTMLElement[];
    expect(layers).toHaveLength(DEPTH);
    expect(DEPTH).toBe(10);
    expect(layers.map((l) => Number(l.dataset.depth))).toEqual([9, 8, 7, 6, 5, 4, 3, 2, 1, 0]);
    expect(layers[9].style.transform).toBe("translateZ(0px)");
    expect(layers[0].style.transform).toBe("translateZ(-9px)");
    for (const l of layers) expect(l.textContent).toContain(NAME);
  });

  it("says its name and its build to a reader, once", () => {
    const mark = draw().querySelector("[role=img]")!;
    expect(mark.getAttribute("aria-label")).toMatch(/^Freally File Manager v\d+\.\d+\.\d+/);
    for (const l of mark.querySelectorAll(".wordmark__layer")) expect(l.getAttribute("aria-hidden")).toBe("true");
  });

  it("paints from the UI kit's wordmark tokens: face, green shoulder, body mixed toward the ground", () => {
    expect(layerColour(0)).toBe("var(--wordmark-face)");
    expect(layerColour(1)).toBe("var(--wordmark-shoulder)");
    expect(layerColour(5)).toBe("color-mix(in srgb, var(--wordmark-shoulder) 67%, var(--wordmark-depth))");
  });

  it("writes a version the family's way", () => {
    expect(versionLabel("1.0.0")).toBe("v1.0.0");
    expect(versionLabel("1.0.0-rc")).toBe("v1.0.0RC");
  });

  it("is the header's title", () => {
    const header = readFileSync(join(__dirname, "..", "..", "src", "lib", "components", "Header.svelte"), "utf8");
    expect(header).toContain("<Wordmark");
  });
});
