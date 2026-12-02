import { flushSync, mount, tick, unmount } from "svelte";
import { afterEach, describe, expect, it, vi } from "vitest";

type Counts = { activeJobs: number; queuedJobs: number; pausedJobs: number };
const h = vi.hoisted(() => {
  // A store of the job counts; vi.mock is hoisted above any import.
  let value: Counts = { activeJobs: 0, queuedJobs: 0, pausedJobs: 0 };
  const subs = new Set<(v: Counts) => void>();
  return {
    postCompletionAction: vi.fn(async (_action: string) => {}),
    counts: {
      subscribe(fn: (v: Counts) => void) {
        fn(value);
        subs.add(fn);
        return () => subs.delete(fn);
      },
      set(v: Counts) {
        value = v;
        subs.forEach((fn) => fn(v));
      },
    },
  };
});
const counts = h.counts;

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn(async () => null) }));
vi.mock("../../src/lib/ipc", async (orig) => ({
  ...(await orig<typeof import("../../src/lib/ipc")>()),
  postCompletionAction: h.postCompletionAction,
}));
vi.mock("../../src/lib/stores", async (orig) => ({
  ...(await orig<typeof import("../../src/lib/stores")>()),
  globals: { subscribe: h.counts.subscribe },
}));

import WhenDoneWatcher from "../../src/lib/components/WhenDoneWatcher.svelte";
import { chooseAfterDone } from "../../src/lib/when-done";

let mounted: ReturnType<typeof mount> | null = null;

afterEach(() => {
  if (mounted) unmount(mounted);
  mounted = null;
  vi.clearAllMocks();
});

async function settle(): Promise<void> {
  for (let i = 0; i < 5; i += 1) {
    await tick();
    await Promise.resolve();
  }
  flushSync();
}

describe("WhenDoneWatcher", () => {
  // B-67: When done is watched outside the footer, so it fires in the
  // compact view too, with the footer's choice.
  it("fires the chosen action once the running work has all finished", async () => {
    chooseAfterDone("sleep");
    mounted = mount(WhenDoneWatcher, { target: document.body });
    counts.set({ activeJobs: 1, queuedJobs: 0, pausedJobs: 0 });
    await settle();
    expect(h.postCompletionAction).not.toHaveBeenCalled();
    counts.set({ activeJobs: 0, queuedJobs: 0, pausedJobs: 0 });
    await settle();
    expect(h.postCompletionAction).toHaveBeenCalledTimes(1);
    expect(h.postCompletionAction).toHaveBeenCalledWith("sleep");
  });

  it("does nothing when the choice is to keep the window open", async () => {
    chooseAfterDone("keep-open");
    mounted = mount(WhenDoneWatcher, { target: document.body });
    counts.set({ activeJobs: 1, queuedJobs: 0, pausedJobs: 0 });
    await settle();
    counts.set({ activeJobs: 0, queuedJobs: 0, pausedJobs: 0 });
    await settle();
    expect(h.postCompletionAction).not.toHaveBeenCalled();
  });
});
