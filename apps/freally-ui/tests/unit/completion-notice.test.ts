import { describe, expect, it } from "vitest";

import { completionNotice } from "../../src/lib/completion-notice";

/**
 * Settings → Shell → Notify on job completion was saved and read by nothing
 * (the RC wiring check, 2026-11-18). A finished job now gives a desktop
 * notice, but only when it is on and the window is not in front.
 */

const t = (key: string, args?: Record<string, string | number>) => `${key}${args ? JSON.stringify(args) : ""}`;
const size = (bytes: number) => `${bytes} B`;
const job = {
  src: "C:\\Users\\me\\Pictures\\Holiday",
  filesDone: 12,
  filesTotal: 12,
  bytesDone: 4096,
  bytesTotal: 4096,
  lastError: null,
};

describe("the notice a finished job gives", () => {
  it("names the job, its files and size when it succeeded behind the window's back", () => {
    expect(completionNotice(job, "succeeded", true, false, t, size)).toEqual({
      title: "notice-job-done-title",
      body: 'notice-job-done-body{"name":"Holiday","files":12,"size":"4096 B"}',
    });
  });

  it("says why when it failed", () => {
    const failed = { ...job, lastError: "the disk is full" };
    expect(completionNotice(failed, "failed", true, false, t, size)).toEqual({
      title: "notice-job-failed-title",
      body: 'notice-job-failed-body{"name":"Holiday","error":"the disk is full"}',
    });
  });

  it("gives none while the window is in front, or with the setting off", () => {
    expect(completionNotice(job, "succeeded", true, true, t, size)).toBeNull();
    expect(completionNotice(job, "succeeded", false, false, t, size)).toBeNull();
    expect(completionNotice(job, "failed", false, false, t, size)).toBeNull();
  });

  it("names a job from a path with a trailing slash or a drive root", () => {
    expect(completionNotice({ ...job, src: "/home/me/Music/" }, "succeeded", true, false, t, size)?.body).toContain('"name":"Music"');
    expect(completionNotice({ ...job, src: "D:\\" }, "succeeded", true, false, t, size)?.body).toContain('"name":"D:"');
  });
});
