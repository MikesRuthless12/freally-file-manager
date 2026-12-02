import { flushSync, mount, tick, unmount } from "svelte";
import { get } from "svelte/store";
import { afterEach, describe, expect, it, vi } from "vitest";

const h = vi.hoisted(() => {
  const transfer = () => ({
    bufferSizeBytes: 8 * 1024 * 1024,
    verify: "blake3",
    concurrency: "manual-4",
    reflink: "prefer",
    fsyncOnClose: false,
    preserveTimestamps: true,
    preservePermissions: true,
    preserveAcls: true,
    onLocked: "ask",
    preserveSparseness: true,
    forceParallelChunks: false,
    preserveSecurityMetadata: true,
    preserveMotw: true,
    preservePosixAcls: true,
    preserveSelinuxContexts: false,
    preserveResourceForks: true,
    appledoubleFallback: true,
  });
  return {
    transfer,
    getSettings: vi.fn(async () => ({
      general: { language: "en" },
      transfer: transfer(),
    })),
    updateSettings: vi.fn(async (s: unknown) => s),
  };
});

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn(async () => null) }));
vi.mock("../../src/lib/ipc", async (orig) => ({
  ...(await orig<typeof import("../../src/lib/ipc")>()),
  getSettings: h.getSettings,
  updateSettings: h.updateSettings,
}));

import OptionsTab from "../../src/lib/components/window/OptionsTab.svelte";
import { jobOptions } from "../../src/lib/window-selection";

let mounted: ReturnType<typeof mount> | null = null;

afterEach(() => {
  if (mounted) unmount(mounted);
  mounted = null;
  vi.clearAllMocks();
  document.body.replaceChildren();
});

async function settle(): Promise<void> {
  for (let i = 0; i < 10; i += 1) {
    await tick();
    await Promise.resolve();
  }
  flushSync();
}

async function open(): Promise<void> {
  mounted = mount(OptionsTab, { target: document.body });
  await settle();
}

function select(testid: string): HTMLSelectElement {
  return document.querySelector(
    `[data-testid="${testid}"]`,
  ) as HTMLSelectElement;
}

function choose(testid: string, value: string): void {
  const el = select(testid);
  el.value = value;
  el.dispatchEvent(new Event("change", { bubbles: true }));
}

// B-68 (Gemini, 2026-12-01).
describe("the Options tab", () => {
  it("shows the saved thread count and buffer, and offers only what the engine takes", async () => {
    await open();
    expect(select("opt-threads").value).toBe("manual-4");
    expect(select("opt-buffer").value).toBe(String(8 * 1024 * 1024));
    const threads = [...select("opt-threads").options].map((o) => o.value);
    expect(threads.every((v) => v === "auto" || /^manual-\d+$/.test(v))).toBe(
      true,
    );
    const buffers = [...select("opt-buffer").options].map((o) =>
      Number(o.value),
    );
    expect(Math.max(...buffers)).toBeLessThanOrEqual(16 * 1024 * 1024);
  });

  it("hands every choice it shows to the next job", async () => {
    await open();
    const sparse = document.querySelector(
      '[data-testid="opt-sparse"]',
    ) as HTMLInputElement;
    sparse.click();
    choose("opt-buffer", String(1024 * 1024));
    choose("opt-locked", "skip");
    choose("opt-threads", "manual-8");
    await settle();
    const o = get(jobOptions);
    expect(o.preserveSparseness).toBe(false);
    expect(o.bufferSizeBytes).toBe(1024 * 1024);
    expect(o.onLocked).toBe("skip");
    expect(o.concurrency).toBe("manual-8");
    expect(o.preserveMotw).toBe(true);
  });

  it("leaves the thread count to Settings and the drive until it is changed here", async () => {
    await open();
    expect(get(jobOptions).concurrency).toBeUndefined();
  });

  it("saves over the settings as they are now, not as they were when it opened", async () => {
    await open();
    h.getSettings.mockResolvedValueOnce({
      general: { language: "fr" },
      transfer: h.transfer(),
    });
    choose("opt-verify", "sha256");
    await settle();
    (
      document.querySelector(
        '[data-testid="opt-save-default"]',
      ) as HTMLButtonElement
    ).click();
    await settle();
    const sent = h.updateSettings.mock.calls[0][0] as {
      general: { language: string };
      transfer: { verify: string };
    };
    expect(sent.general.language).toBe("fr");
    expect(sent.transfer.verify).toBe("sha256");
  });
});
