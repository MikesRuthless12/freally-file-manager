import { describe, expect, it } from "vitest";

import { inFlight, middlePath } from "../../src/lib/window-selection";

describe("middlePath: a path shortened in its middle", () => {
  it("keeps a short path whole", () => {
    expect(middlePath(String.raw`D:\Backup`, 34)).toBe(String.raw`D:\Backup`);
  });

  it("keeps the drive and the last folder, and as much between as fits", () => {
    const short = middlePath(String.raw`C:\Users\me\Pictures\2026\Holidays\Beach`, 30);
    expect(short.startsWith(String.raw`C:\Users`)).toBe(true);
    expect(short.endsWith(String.raw`\Beach`)).toBe(true);
    expect(short).toContain("…");
    expect(short.length).toBeLessThanOrEqual(30);
  });

  it("works with forward slashes (macOS, Linux)", () => {
    const short = middlePath("/Users/me/Pictures/2026/Holidays/Beach", 24);
    expect(short.startsWith("/Users/")).toBe(true);
    expect(short.endsWith("/Beach")).toBe(true);
    expect(short.length).toBeLessThanOrEqual(24);
  });
});


describe("the compact view's rings", () => {
  const row = (n: number, phase: string, isDir = false) => ({ phase, addedAtMs: n, isDir, key: String(n) });

  it("shows at most four files in flight, the oldest first, never a finished one or a folder", () => {
    const rows = [row(5, "progress"), row(1, "done"), row(2, "start"), row(3, "progress", true), row(4, "progress"), row(6, "progress"), row(7, "progress")];
    expect(inFlight(rows).map((r) => r.addedAtMs)).toEqual([2, 4, 5, 6]);
  });

  it("shows none when nothing is in flight", () => {
    expect(inFlight([row(1, "done"), row(2, "error")])).toEqual([]);
  });
});
