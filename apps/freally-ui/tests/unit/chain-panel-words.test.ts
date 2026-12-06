import { flushSync, mount, tick, unmount } from "svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";

/**
 * A copy-chain panel against the app's bridge, mocked.
 *
 * Found by the app leg (2026-12-06, `@window.copy-chain`): a copy waiting its
 * turn in the chain said "{chain-waiting}", its translation key, for good.
 * The panel's status line is worked out from the copy's state, and the
 * translations load a moment after the panel does; nothing told the status
 * to say it again once they had, so a copy whose state never changed (one
 * waiting in line) kept the key. A running copy hid it: its progress worked
 * the status out again.
 *
 * And a panel that looked for its copy too early (before the app had it in
 * a queue) never learned of it, and passed over every event about it: a
 * cancelled copy's panel stayed, waiting, for good.
 */

const job = {
  id: 7,
  kind: "copy",
  state: "pending",
  src: "C:/a/Photos",
  dst: "D:/b",
  bytesDone: 0,
  bytesTotal: 100,
  filesDone: 0,
  filesTotal: 1,
  rateBps: 0,
  etaSeconds: null,
  bytesVerified: null,
  lastError: null,
  queueId: 0,
};
let jobsListed: unknown[][] = [];
const handlers = new Map<string, (e: { payload: unknown }) => void>();
const calls: string[] = [];

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(async (cmd: string) => {
    calls.push(cmd);
    switch (cmd) {
      case "available_locales":
        return ["en"];
      case "system_locale":
        return "en";
      case "translations":
        // A moment after the panel has drawn itself, as in the app.
        await new Promise((r) => setTimeout(r, 20));
        return { "chain-waiting": "Waiting its turn", "chain-cancelled": "Cancelled", "chain-panel": "Copy" };
      case "list_jobs":
        return jobsListed.shift() ?? [job];
      default:
        return null;
    }
  }),
}));
vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn(async (name: string, handler: (e: { payload: unknown }) => void) => {
    handlers.set(name, handler);
    return () => handlers.delete(name);
  }),
}));
vi.mock("@tauri-apps/api/window", () => ({ getCurrentWindow: () => ({ label: "chain-7" }) }));

const { default: ChainPanel } = await import("../../src/lib/components/ChainPanel.svelte");

const status = () => document.querySelector('[data-testid="chain-status"]')?.textContent?.trim() ?? "";
const phase = () => document.querySelector('[data-testid="chain-panel"]')?.getAttribute("data-phase");

beforeEach(() => {
  jobsListed = [];
  handlers.clear();
  calls.length = 0;
  document.body.innerHTML = "";
});

describe("a copy-chain panel", () => {
  it("says its status in words once the translations arrive, even while its copy waits", async () => {
    const panel = mount(ChainPanel, { target: document.body });
    flushSync();
    await vi.waitFor(() => expect(status()).toBe("Waiting its turn"), { timeout: 2_000 });
    expect(status()).not.toContain("{");
    await tick();
    unmount(panel);
  });

  /**
   * The app leg, 2026-12-06: a copy whose first file failed at once asked
   * before its panel listened; the main window showed the question, the
   * person skipped the file, and the panel, hearing nothing of it, said Done
   * and left, as for a clean copy. The answer comes after the panel listens:
   * that is enough to know the copy has something to see.
   */
  it("marks a copy whose question it missed but whose answer it heard, and stays", async () => {
    const panel = mount(ChainPanel, { target: document.body });
    flushSync();
    await vi.waitFor(() => expect(handlers.has("error-resolved")).toBe(true));
    await vi.waitFor(() => expect(phase()).toBe("waiting"));
    handlers.get("error-resolved")!({ payload: { id: 1, jobId: 7, action: "skip" } });
    handlers.get("job-completed")!({ payload: { id: 7 } });
    await vi.waitFor(() => expect(phase()).toBe("done-problems"), { timeout: 2_000 });
    unmount(panel);
  });

  it("learns of a copy it looked for too early, and leaves when it is cancelled", async () => {
    jobsListed = [[]]; // its first look finds nothing yet
    const panel = mount(ChainPanel, { target: document.body });
    flushSync();
    await vi.waitFor(() => expect(handlers.has("job-cancelled")).toBe(true));
    await vi.waitFor(() => expect(calls).toContain("list_jobs"));
    handlers.get("job-cancelled")!({ payload: { id: 7 } });
    await vi.waitFor(() => expect(phase()).toBe("cancelled"), { timeout: 2_000 });
    await vi.waitFor(() => expect(calls).toContain("chain_leave"), { timeout: 2_000 });
    unmount(panel);
  });
});
