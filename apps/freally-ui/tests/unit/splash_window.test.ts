// ⛔⛔ THE FREALLY INTRO IS THE ICON ALONE (the owner, 2026-11-30: "i just want the icon for the
// intro of the app, and i want it the same size as the intro picture/blender render is even now,
// just remove everything accept for the image"). Its beat was made from purchased sample packs and
// its melody from a purchased loop, which no sample licence allows inside an app, so the scene and
// its sound are gone (the global rule *No purchased sample, ever*). Pinned: the page shows only the
// icon, still and silent, at the size the scene drew it; and its timings agree with the stylesheet
// and Rust's `SPLASH_MS`, so the window never closes early or lingers.

import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { describe, expect, it } from "vitest";

import { HOLD_MS, LEAVE_MS as KIT_LEAVE_MS } from "../../src/intro-kit/core/intro.js";

const SRC = resolve("src");
const CSS = readFileSync(join(SRC, "splash", "window.css"), "utf8");
const SVELTE = readFileSync(join(SRC, "splash", "Splash.svelte"), "utf8");
const RUST = readFileSync(resolve("src-tauri", "src", "splash.rs"), "utf8");

const cssMs = (name: string) => Number(new RegExp(`--${name}:\\s*(\\d+)ms`).exec(CSS)?.[1] ?? NaN);
const constant = (name: string) => Number(new RegExp(`const ${name} = (\\d+);`).exec(SVELTE)?.[1] ?? NaN);

describe("the Freally intro is the icon alone", () => {
  it("shows only the icon: no scene, no canvas, no sound", () => {
    expect(SVELTE).toMatch(/<img src=\{face\}[^>]*class="splash-icon"/);
    expect(SVELTE).not.toMatch(/<canvas/);
    expect(SVELTE).not.toMatch(/intro-kit\/scene-|\.wav|AudioContext|createIntro/);
  });

  it("is the size the scene drew it: 84 % of the 560 px window", () => {
    const rule = /\.splash-icon\s*\{([^}]*)\}/.exec(CSS)?.[1] ?? "";
    expect(rule).toMatch(/width:\s*470px/);
    expect(rule).toMatch(/height:\s*470px/);
    expect(Math.round(560 * 0.84)).toBe(470);
  });

  it("keeps one schedule: the still, the fade, the stylesheet and Rust's watchdog", () => {
    const play = constant("PLAY_MS");
    expect(play).toBeLessThan(12_000);
    expect(cssMs("play-duration")).toBe(play);
    expect(constant("LEAVE_MS")).toBe(KIT_LEAVE_MS);
    expect(cssMs("leave-duration")).toBe(KIT_LEAVE_MS);
    // The icon holds for the old intro's length, this app's value in the kit (the owner,
    // 2026-12-01: "stay there … as long as the intro was before … and then go to the app"):
    // the page hands over at PLAY_MS + LEAVE_MS, Rust's SPLASH_MS, before the watchdog's grace.
    expect(SVELTE).toMatch(/const STILL_MS = HOLD_MS\["file-manager"\];/);
    expect(play).toBe(HOLD_MS["file-manager"]);
    const rust = /SPLASH_MS: u64 = (\d+) \+ (\d+);/.exec(RUST);
    expect(rust, "splash.rs declares SPLASH_MS as play + leave").not.toBeNull();
    expect([Number(rust?.[1]), Number(rust?.[2])]).toEqual([play, KIT_LEAVE_MS]);
  });
});
