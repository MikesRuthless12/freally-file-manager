// The running job's head (owner, 2026-11-17, TeraCopy's running view
// "but with commas for the numbers"): its counts, its speed samples, the
// folders it shows, and where a job's copy lands for "Verify".
import { describe, expect, it } from "vitest";

import { formatCount } from "../../src/lib/format";
import { copiedTo, folderOf, SPEED_SAMPLES, withSample } from "../../src/lib/job-extras";

describe("formatCount", () => {
  it("groups thousands with commas, whatever the language", () => {
    expect(formatCount(1201562)).toBe("1,201,562");
    expect(formatCount(672)).toBe("672");
    expect(formatCount(0)).toBe("0");
    expect(formatCount(1558.4)).toBe("1,558");
  });

  it("says a dash for what is not a number", () => {
    expect(formatCount(Number.NaN)).toBe("—");
  });
});

describe("withSample", () => {
  it("appends the speed now, never a negative or broken one", () => {
    expect(withSample(undefined, 5)).toEqual([5]);
    expect(withSample([1, 2], -3)).toEqual([1, 2, 0]);
    expect(withSample([1], Number.NaN)).toEqual([1, 0]);
  });

  it("keeps two minutes of samples, dropping the oldest", () => {
    const full = Array.from({ length: SPEED_SAMPLES }, (_, i) => i);
    const next = withSample(full, 999);
    expect(next).toHaveLength(SPEED_SAMPLES);
    expect(next[0]).toBe(1);
    expect(next.at(-1)).toBe(999);
  });
});

describe("folderOf", () => {
  it("is the folder a file is in", () => {
    expect(folderOf(String.raw`C:\Users\a\Freally Bugs\.git\objects\2f\x`)).toBe(String.raw`C:\Users\a\Freally Bugs\.git\objects\2f`);
    expect(folderOf("/home/a/b.txt")).toBe("/home/a");
  });

  it("keeps a drive's or the root's own separator", () => {
    expect(folderOf("C:\\x.txt")).toBe("C:\\");
    expect(folderOf("/x.txt")).toBe("/x.txt");
  });
});

describe("copiedTo", () => {
  it("is the target with the source's name, unless the target already ends in it", () => {
    expect(copiedTo(String.raw`C:\a\Photos`, String.raw`D:\Backup`)).toBe(String.raw`D:\Backup\Photos`);
    expect(copiedTo(String.raw`C:\a\Photos`, String.raw`D:\Backup\Photos`)).toBe(String.raw`D:\Backup\Photos`);
    expect(copiedTo("/a/x", "/b/")).toBe("/b/x");
  });
});

describe("a job that starts takes the pane", () => {
  it("only from the new job's view the person did not choose", async () => {
    const { startTakesPane } = await import("../../src/lib/window-selection");
    expect(startTakesPane("new", false), "the app's first view: it switches").toBe(true);
    expect(startTakesPane("new", true), "New job chosen to set one up: it stays").toBe(false);
    expect(startTakesPane("job", false), "another job looked at: it stays").toBe(false);
    expect(startTakesPane("history", false), "a past job looked at: it stays").toBe(false);
  });
});
