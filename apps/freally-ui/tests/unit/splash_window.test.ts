// ⛔⛔ THE FREALLY INTRO, from 2026-12-04: the app's logo with freallyproducts.com's scanner
// sweeping down it twice (2 s each), silent, on the first run only, then the app (the owner: "the image for the actual intro
// using the same thing as the website does on the freallyproducts.com main page with the logo
// …, where that scanner type of bar goes down it and then starts back at the top, it can do that
// like 4 times and then go right into the app"; "no music, nothing else"). The intro kit's `scan`
// layer, synced, never edited here. Pinned: the page mounts the kit's scanner over the icon and
// nothing else; its timings agree with the kit, the stylesheet and Rust's `SPLASH_MS`, so the
// window never closes early or lingers; reduced motion takes the kit's still.

import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { describe, expect, it } from "vitest";

import { LEAVE_MS, SCAN_MS, SWEEPS } from "../../src/intro-kit/scan/scan.js";

const SRC = resolve("src");
const CSS = readFileSync(join(SRC, "splash", "window.css"), "utf8");
const SVELTE = readFileSync(join(SRC, "splash", "Splash.svelte"), "utf8");
const RUST = readFileSync(resolve("src-tauri", "src", "splash.rs"), "utf8");

const cssMs = (name: string) => Number(new RegExp(`--${name}:\\s*(\\d+)ms`).exec(CSS)?.[1] ?? NaN);

describe("the Freally intro is the website's scanner over the icon", () => {
  it("mounts the kit's scanner over the icon: no scene, no canvas, no sound", () => {
    expect(SVELTE).toMatch(/from "\.\.\/intro-kit\/scan\/scan\.js"/);
    expect(SVELTE).toMatch(/import "\.\.\/intro-kit\/scan\/scan\.css"/);
    expect(SVELTE).toMatch(/mountScan\(/);
    expect(SVELTE).not.toMatch(/<canvas|intro-kit\/core|intro-kit\/scene-|\.wav|AudioContext|createIntro|HOLD_MS/);
  });

  it("sweeps twice in four seconds, then hands over (the reduced-motion still from the kit)", () => {
    expect(SWEEPS).toBe(2);
    expect(SCAN_MS).toBe(4000);
    expect(SVELTE).toMatch(/scanLength\(\{\s*reducedMotion/);
  });

  it("keeps one schedule: the kit, the stylesheet and Rust's watchdog", () => {
    expect(cssMs("play-duration")).toBe(SCAN_MS);
    expect(cssMs("leave-duration")).toBe(LEAVE_MS);
    const rust = /SPLASH_MS: u64 = (\d+) \+ (\d+);/.exec(RUST);
    expect(rust, "splash.rs declares SPLASH_MS as play + leave").not.toBeNull();
    expect([Number(rust?.[1]), Number(rust?.[2])]).toEqual([SCAN_MS, LEAVE_MS]);
    expect(SCAN_MS + LEAVE_MS).toBeLessThan(12_000);
  });
});
