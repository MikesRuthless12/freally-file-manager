import { readFileSync } from "node:fs";
import { join } from "node:path";

import { flushSync, mount, unmount } from "svelte";
import { afterEach, describe, expect, it } from "vitest";

import ProgressRun from "../../src/lib/components/ProgressRun.svelte";

/**
 * THE FLEET DISPLAY (roadmap 17.5o): every progress bar on the plot kit's
 * pen: its unlit track and its lit run, as long as the share done.
 */

const COMPONENTS = join(__dirname, "..", "..", "src", "lib", "components");

let mounted: ReturnType<typeof mount> | null = null;
function draw(share: number | null): HTMLElement {
  const target = document.createElement("div");
  document.body.append(target);
  mounted = mount(ProgressRun, { target, props: { share } });
  flushSync();
  return target;
}

afterEach(() => {
  if (mounted) unmount(mounted);
  mounted = null;
  document.body.replaceChildren();
});

describe("a progress bar, on the kit's pen", () => {
  it("lights a run as long as the share done, over the kit's track", () => {
    const at = draw(0.634);
    expect(at.querySelector("rect.plot-track")?.getAttribute("width")).toBe("100%");
    expect(at.querySelector("rect.plot-run")?.getAttribute("width")).toBe("63.400%");
  });

  it("holds the share inside the track", () => {
    expect(draw(1.7).querySelector("rect.plot-run")?.getAttribute("width")).toBe("100.000%");
  });

  it("lights nothing for nothing done, and sweeps while nothing is measured", () => {
    expect(draw(0).querySelector("rect.plot-run")).toBeNull();
    unmount(mounted!);
    mounted = null;
    const waiting = draw(null);
    expect(waiting.querySelector("rect.plot-run.sweep")).not.toBeNull();
    expect(waiting.querySelector("svg")?.getAttribute("data-share")).toBe("waiting");
  });

  it("is the bar of the bottom strip, the Task Center, the backup sources and the sanitizer", () => {
    for (const file of ["ProgressBar.svelte", "TaskCenter.svelte", "BackupSourcesView.svelte", "SanitizeTab.svelte"]) {
      const source = readFileSync(join(COMPONENTS, file), "utf8");
      expect(source, file).toContain("<ProgressRun");
      // no hand-made bar left beside it
      expect(source, file).not.toMatch(/<progress\b|class="fill"|style:width=\{p/);
    }
  });
});
