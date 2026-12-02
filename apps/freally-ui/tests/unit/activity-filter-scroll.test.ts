import { flushSync, mount, tick, unmount } from "svelte";
import { afterEach, describe, expect, it, vi } from "vitest";

type Row = Record<string, unknown>;

const h = vi.hoisted(() => {
  function store<T>(initial: T) {
    let value = initial;
    const subs = new Set<(v: T) => void>();
    return {
      subscribe(fn: (v: T) => void) {
        fn(value);
        subs.add(fn);
        return () => subs.delete(fn);
      },
      set(v: T) {
        value = v;
        subs.forEach((fn) => fn(v));
      },
    };
  }
  return {
    rows: store<Row[]>([]),
    open: store(true),
    follow: store(false),
  };
});

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn(async () => null) }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn(async () => () => {}),
}));
vi.mock("../../src/lib/stores", async (orig) => ({
  ...(await orig<typeof import("../../src/lib/stores")>()),
  sortedFileActivity: { subscribe: h.rows.subscribe },
  activityOpen: { subscribe: h.open.subscribe },
  activityFollow: { subscribe: h.follow.subscribe },
}));

import FileActivityList from "../../src/lib/components/FileActivityList.svelte";

// jsdom has no ResizeObserver, which bind:clientHeight uses; the height
// stays 0 and the list falls back to its default.
globalThis.ResizeObserver ??= class {
  observe(): void {}
  unobserve(): void {}
  disconnect(): void {}
} as unknown as typeof ResizeObserver;

let mounted: ReturnType<typeof mount> | null = null;

afterEach(() => {
  if (mounted) unmount(mounted);
  mounted = null;
  document.body.replaceChildren();
});

async function settle(): Promise<void> {
  for (let i = 0; i < 10; i += 1) {
    await tick();
    await Promise.resolve();
  }
  flushSync();
}

const row = (i: number, phase: string): Row => ({
  key: `k${i}`,
  jobId: 1,
  seq: i,
  phase,
  src: `C:/f${i}`,
  dst: `D:/f${i}`,
  bytesDone: 1,
  bytesTotal: 1,
  isDir: false,
  message: null,
  addedAtMs: i,
});

describe("the activity list's filter", () => {
  // B-70 (Gemini, 2026-12-01): filtered while scrolled far down, the list
  // kept drawing from the old scroll position, past the end of the shorter
  // list: the viewport stayed blank until scrolled back up.
  it("draws the filtered rows wherever the list was scrolled", async () => {
    const rows = Array.from({ length: 2000 }, (_, i) =>
      row(i, i % 400 === 7 ? "error" : "done"),
    );
    h.rows.set(rows);
    // The filter is the File list tab's (the list filling the tab).
    mounted = mount(FileActivityList, {
      target: document.body,
      props: { fill: true },
    });
    await settle();
    const list = document.querySelector(".rows") as HTMLDivElement;
    list.scrollTop = 40_000;
    list.dispatchEvent(new Event("scroll"));
    await settle();

    const show = document.querySelector(
      '[data-testid="activity-show"]',
    ) as HTMLSelectElement;
    show.value = "failed";
    show.dispatchEvent(new Event("change", { bubbles: true }));
    await settle();
    expect(document.querySelectorAll(".rows .row")).toHaveLength(5);
  });
});
