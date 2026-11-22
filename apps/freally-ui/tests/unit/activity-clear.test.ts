import { get } from "svelte/store";
import { afterEach, describe, expect, it, vi } from "vitest";

/**
 * Clear empties the activity list for good. A job that has ended sends no
 * more rows, but a window behind on its messages can still be taking ones
 * sent before it ended: build 5's app leg (2026-11-21) saw a cancelled
 * copy's rows arrive for 15 s after the engine stopped, refilling the list
 * the person had just cleared. Rows of a job the app says is over are kept
 * out once Clear is pressed; a job still running keeps showing its files.
 */

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(async (cmd: string) =>
    cmd === "list_jobs"
      ? [
          { id: 11, state: "cancelled" },
          { id: 12, state: "running" },
        ]
      : null,
  ),
}));

const { acceptActivity, clearActivity, fileActivity } = await import("../../src/lib/stores");

const row = (jobId: number, src: string) => ({
  jobId,
  seq: 1,
  phase: "start" as const,
  src,
  dst: `D:/${src}`,
  bytesDone: 0,
  bytesTotal: 4096,
  isDir: false,
  message: null,
});

afterEach(() => {
  vi.useRealTimers();
});

describe("the activity list's Clear", () => {
  it("keeps out the rows a finished job's backlog still brings, never a running job's", async () => {
    vi.useFakeTimers();
    acceptActivity([row(11, "C:/a"), row(12, "C:/b")]);
    await vi.advanceTimersByTimeAsync(150);
    expect(get(fileActivity).map((r) => r.src)).toEqual(["C:/a", "C:/b"]);

    clearActivity();
    await vi.advanceTimersByTimeAsync(0);
    expect(get(fileActivity)).toEqual([]);

    acceptActivity([row(11, "C:/c"), row(12, "C:/d")]);
    await vi.advanceTimersByTimeAsync(150);
    expect(get(fileActivity).map((r) => r.src)).toEqual(["C:/d"]);
  });
});
