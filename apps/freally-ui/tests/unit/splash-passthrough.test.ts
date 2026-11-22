import { readFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

/**
 * The intro's window covers the whole monitor (transparent, on top), so it
 * must never stand between the person and their desktop. The owner,
 * 2026-11-22: *"ensure that it doesn't turn my cursor into a circle with a
 * dot in the middle and still lets me click my desktop or other
 * applications even when the intro is going on"*. The window lets every
 * click and every move through, and the page draws no cursor of its own.
 */
const APP = join(__dirname, "..", "..");

describe("the intro's window", () => {
  it("lets the mouse through to whatever is under it", () => {
    const rust = readFileSync(join(APP, "src-tauri", "src", "splash.rs"), "utf8");
    expect(rust).toMatch(/set_ignore_cursor_events\(\s*true\s*\)/);
  });

  it("draws no cursor of its own: the pointer stays the person's", () => {
    const entry = readFileSync(join(APP, "src", "splash", "entry.ts"), "utf8");
    expect(entry).not.toMatch(/mountCursor\s*\(/);
    expect(entry).not.toContain("cursor-kit/cursor.css");
  });
});
