import { flushSync, mount, tick, unmount } from "svelte";
import { get } from "svelte/store";
import { afterEach, describe, expect, it, vi } from "vitest";

type Store<T> = {
  subscribe(fn: (v: T) => void): () => void;
  set(v: T): void;
};

const h = vi.hoisted(() => {
  function store<T>(initial: T): Store<T> {
    let value = initial;
    const subs = new Set<(v: T) => void>();
    return {
      subscribe(fn) {
        fn(value);
        subs.add(fn);
        return () => subs.delete(fn);
      },
      set(v) {
        value = v;
        subs.forEach((fn) => fn(v));
      },
    };
  }
  return {
    errorQueue: store<{ id: number; jobId: number }[]>([]),
    conflictBatch: store<{ jobId: number }[]>([]),
  };
});

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn(async () => null) }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn(async () => () => {}),
}));
vi.mock("../../src/lib/stores", async (orig) => ({
  ...(await orig<typeof import("../../src/lib/stores")>()),
  errorQueue: { subscribe: h.errorQueue.subscribe },
  conflictBatch: { subscribe: h.conflictBatch.subscribe },
}));

import CompactView from "../../src/lib/components/window/CompactView.svelte";
import { compactView } from "../../src/lib/window-selection";

let mounted: ReturnType<typeof mount> | null = null;

afterEach(() => {
  if (mounted) unmount(mounted);
  mounted = null;
  h.errorQueue.set([]);
  h.conflictBatch.set([]);
  document.body.replaceChildren();
});

async function settle(): Promise<void> {
  for (let i = 0; i < 10; i += 1) {
    await tick();
    await Promise.resolve();
  }
  flushSync();
}

describe("the compact view and a question", () => {
  // B-67: the compact window (680 x 220) cannot show a prompt, and a copy
  // waits on its answer, so a question brings the full window back.
  it("goes back to the full window when a copy asks about an error", async () => {
    compactView.set(true);
    mounted = mount(CompactView, { target: document.body });
    await settle();
    expect(get(compactView)).toBe(true);
    h.errorQueue.set([{ id: 1, jobId: 7 }]);
    await settle();
    expect(get(compactView)).toBe(false);
  });

  it("goes back to the full window when a copy asks about collisions", async () => {
    compactView.set(true);
    mounted = mount(CompactView, { target: document.body });
    await settle();
    h.conflictBatch.set([{ jobId: 7 }]);
    await settle();
    expect(get(compactView)).toBe(false);
  });
});
