import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { flushSync, mount, unmount } from "svelte";
import { afterEach, describe, expect, it } from "vitest";

import StateLamp, { lampFor } from "../../src/lib/components/StateLamp.svelte";

/**
 * THE REAL HARDWARE (roadmap 17.5p): a job's state as the fleet's rendered
 * lamp, from the shared hardware set (`public/ui/fader/{dark,light}/lamp_*`,
 * synced by `scripts/family-art.mjs`, never drawn here). The state stays
 * the engine's: the page only chooses which lit layer shows.
 */

const UI = join(__dirname, "..", "..");
const SOURCE = readFileSync(join(UI, "src", "lib", "components", "StateLamp.svelte"), "utf8");
const SET = JSON.parse(readFileSync(join(UI, "public", "ui", "fader", "dark", "hardware.json"), "utf8"));

let mounted: ReturnType<typeof mount> | null = null;
afterEach(() => {
  if (mounted) unmount(mounted);
  mounted = null;
  document.body.replaceChildren();
});

describe("a job's lamp", () => {
  it("lights green while a job runs or once it is done, amber while paused, red when it failed", () => {
    expect(lampFor("running")).toBe("on");
    expect(lampFor("succeeded")).toBe("on");
    expect(lampFor("paused")).toBe("warn");
    expect(lampFor("failed")).toBe("stop");
    expect(lampFor("pending")).toBe("off");
    expect(lampFor("cancelled")).toBe("off");
  });

  it("says its state on the element, and leaves the words to the badge beside it", () => {
    const target = document.createElement("div");
    document.body.append(target);
    mounted = mount(StateLamp, { target, props: { state: "paused" } });
    flushSync();
    const lamp = target.querySelector(".lamp")!;
    expect(lamp.getAttribute("data-lamp")).toBe("warn");
    expect(lamp.getAttribute("aria-hidden")).toBe("true");
  });

  it("is the set's own lamp, every tile of it, in both themes", () => {
    for (const variant of ["dark", "light"])
      for (const tile of Object.values(SET.lamp.tiles) as string[]) {
        expect(existsSync(join(UI, "public", "ui", "fader", variant, tile)), `${variant}/${tile}`).toBe(true);
        expect(SOURCE, `${variant}/${tile}`).toContain(`/ui/fader/${variant}/${tile}`);
      }
  });

  it("stands at the set's tile size, and draws no colour of its own", () => {
    expect(SET.lamp.tile).toBe(10);
    expect(SOURCE).toMatch(/inline-size:\s*10px/);
    expect(SOURCE).not.toMatch(/#[0-9a-f]{3,8}\b|rgba?\(/i);
  });

  it("sits beside each job's state word", () => {
    const row = readFileSync(join(UI, "src", "lib", "components", "JobRow.svelte"), "utf8");
    expect(row).toMatch(/<StateLamp state=\{job\.state\}/);
  });
});
