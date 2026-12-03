import { flushSync, mount, unmount } from "svelte";
import { afterEach, describe, expect, it, vi } from "vitest";

const errorLog = vi.fn(async () => []);
vi.mock("../../src/lib/ipc", async (original) => ({
  ...(await original<typeof import("../../src/lib/ipc")>()),
  errorLog: () => errorLog(),
  historyItems: vi.fn(async () => []),
}));

import LogTab from "../../src/lib/components/window/LogTab.svelte";
import type { JobDto } from "../../src/lib/types";
import { reactiveProps } from "./reactive-props.svelte";

/**
 * O-10's sibling, O-11 (Gemini, 2026-12-01): the Log tab's effect read the
 * job object, which is a new one on every progress tick, so every tick tore
 * its 3 s poll down, set it up again and asked for the error log: about ten
 * times a second through a whole copy.
 */
const job = (bytes: number, state = "running") =>
  ({ id: 7, state, bytesDone: bytes, bytesTotal: 100 }) as unknown as JobDto;

let mounted: ReturnType<typeof mount> | null = null;
afterEach(() => {
  if (mounted) unmount(mounted);
  mounted = null;
  errorLog.mockClear();
  vi.useRealTimers();
});

describe("the Log tab", () => {
  it("asks once for a running job, however often its progress moves", () => {
    vi.useFakeTimers();
    const props = reactiveProps<{ job: JobDto | null; row: null }>({ job: job(0), row: null });
    mounted = mount(LogTab, { target: document.body, props });
    flushSync();
    expect(errorLog).toHaveBeenCalledTimes(1);
    for (let n = 1; n <= 10; n++) {
      props.job = job(n * 10);
      flushSync();
    }
    expect(errorLog).toHaveBeenCalledTimes(1);
    vi.advanceTimersByTime(3000);
    expect(errorLog).toHaveBeenCalledTimes(2);
  });

  it("asks again when the job ends, and then stops asking", () => {
    vi.useFakeTimers();
    const props = reactiveProps<{ job: JobDto | null; row: null }>({ job: job(0), row: null });
    mounted = mount(LogTab, { target: document.body, props });
    flushSync();
    props.job = job(100, "succeeded");
    flushSync();
    expect(errorLog).toHaveBeenCalledTimes(2);
    vi.advanceTimersByTime(9000);
    expect(errorLog).toHaveBeenCalledTimes(2);
  });
});
