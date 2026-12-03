import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

/**
 * The phone app's install manifest (Gemini's review, B-116): Chromium
 * installs a PWA that has a 192x192 icon, and there was none; the 512 icon
 * was declared "any maskable", but its art runs to the edge and a mask
 * would cut its border and its lock. And it asked the desktop for its
 * language on every connect, for translations no screen reads.
 */
const mobile = join(__dirname, "..", "..", "..", "freally-mobile");

function pngSize(path: string): [number, number] {
  const bytes = readFileSync(path);
  return [bytes.readUInt32BE(16), bytes.readUInt32BE(20)];
}

describe("the phone app's manifest", () => {
  const config = readFileSync(join(mobile, "vite.config.ts"), "utf8");

  it("has a 192 icon, and it is 192", () => {
    expect(config).toMatch(/src: "icons\/icon-192\.png",\s*sizes: "192x192"/);
    const icon = join(mobile, "public", "icons", "icon-192.png");
    expect(existsSync(icon)).toBe(true);
    expect(pngSize(icon)).toEqual([192, 192]);
  });

  it("declares no icon maskable whose art isn't", () => {
    expect(config).not.toMatch(/purpose: "[^"]*maskable/);
  });

  it("does not ask the desktop for a language nothing uses", () => {
    const dashboard = readFileSync(join(mobile, "src", "views", "Dashboard.svelte"), "utf8");
    expect(dashboard).not.toContain("get_locale");
  });
});
