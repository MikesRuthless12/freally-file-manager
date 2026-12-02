import { flushSync, mount, tick, unmount } from "svelte";
import { afterEach, describe, expect, it, vi } from "vitest";

const h = vi.hoisted(() => {
  let freeBytes: (n: number) => void = () => {};
  return {
    unlisten: vi.fn(),
    startCopy: vi.fn(async () => [1]),
    startMove: vi.fn(async () => [1]),
    discard: vi.fn(),
    freeBytesNow: () =>
      new Promise<number>((resolve) => {
        freeBytes = resolve;
      }),
    answerFreeBytes: (n: number) => freeBytes(n),
  };
});

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn(async () => null) }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn(async () => () => {}),
}));
vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: vi.fn(async () => "D:/dst"),
}));
vi.mock("../../src/lib/ipc", async (orig) => ({
  ...(await orig<typeof import("../../src/lib/ipc")>()),
  onEvent: vi.fn(async () => h.unlisten),
  pathMetadata: vi.fn(async (paths: string[]) =>
    paths.map(() => ({ isDir: false, size: 10 })),
  ),
  startCopy: h.startCopy,
  startMove: h.startMove,
  destinationFreeBytes: vi.fn(() => h.freeBytesNow()),
  pathTotalBytes: vi.fn(async () => 10),
}));
vi.mock("../../src/lib/stores", async (orig) => ({
  ...(await orig<typeof import("../../src/lib/stores")>()),
  preseedBeforeEnqueue: vi.fn(async () => ({ completed: true })),
  discardPreseededFor: h.discard,
  pushToast: vi.fn(),
}));

import DropStagingDialog from "../../src/lib/components/DropStagingDialog.svelte";

let mounted: ReturnType<typeof mount> | null = null;

afterEach(() => {
  if (mounted) unmount(mounted);
  mounted = null;
  vi.clearAllMocks();
  document.body.replaceChildren();
});

async function settle(): Promise<void> {
  for (let i = 0; i < 20; i += 1) {
    await tick();
    await Promise.resolve();
  }
  flushSync();
}

/** Pick a destination, press Start, and leave the preflight probing. */
async function startAndProbe(): Promise<void> {
  mounted = mount(DropStagingDialog, {
    target: document.body,
    props: { paths: ["C:/src/a.txt"] },
  });
  await settle();
  (document.querySelector("button.pick") as HTMLButtonElement).click();
  await settle();
  const start = [...document.querySelectorAll(".actions button")].at(
    -1,
  ) as HTMLButtonElement;
  start.click();
  await settle();
}

describe("DropStagingDialog closed during the preflight", () => {
  // B-66 (Gemini, 2026-12-01): closing the dialog while the free-space probe
  // ran unmounted it, but the probe still resolved "go" and the cancelled
  // transfer was started.
  it("does not start the cancelled transfer", async () => {
    await startAndProbe();
    unmount(mounted!);
    mounted = null;
    h.answerFreeBytes(1e12);
    await settle();
    expect(h.startCopy).not.toHaveBeenCalled();
    expect(h.startMove).not.toHaveBeenCalled();
  });

  // ...and when the probe never resolves (a warn or block answer waits for a
  // click that can no longer come), the progress listener was never removed.
  it("removes its progress listener", async () => {
    await startAndProbe();
    unmount(mounted!);
    mounted = null;
    await settle();
    expect(h.unlisten).toHaveBeenCalled();
  });
});
