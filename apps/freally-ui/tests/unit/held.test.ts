import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it, vi } from "vitest";

import { Holder, held } from "../../src/lib/held";

/**
 * A component awaited `listen(...)` and kept the stop it returned; one
 * unmounted before the await resolved had already run its cleanup, so the
 * listener (and its handler) stayed for good (Gemini's review, B-105).
 */

function later<T>(value: T): { promise: Promise<T>; resolve: () => void } {
  let resolve!: () => void;
  const promise = new Promise<T>((r) => {
    resolve = () => r(value);
  });
  return { promise, resolve };
}

describe("a listener held by a component", () => {
  it("is ended when it arrives after the component went", async () => {
    const un = vi.fn();
    const start = later(un);
    const stop = held(() => start.promise);
    stop();
    start.resolve();
    await start.promise;
    await Promise.resolve();
    expect(un).toHaveBeenCalledTimes(1);
  });

  it("is ended by the stop when it arrived first", async () => {
    const un = vi.fn();
    const stop = held(async () => un);
    await Promise.resolve();
    await Promise.resolve();
    expect(un).not.toHaveBeenCalled();
    stop();
    expect(un).toHaveBeenCalledTimes(1);
  });

  it("a holder ends everything it holds, and anything it's handed after", async () => {
    const holder = new Holder();
    const early = vi.fn();
    holder.hold(async () => early);
    const timer = vi.fn();
    holder.add(timer);
    await Promise.resolve();
    await Promise.resolve();
    holder.release();
    expect(early).toHaveBeenCalledTimes(1);
    expect(timer).toHaveBeenCalledTimes(1);
    const late = vi.fn();
    holder.add(late);
    expect(late).toHaveBeenCalledTimes(1);
    expect(holder.released).toBe(true);
  });
});

/** Every component, its listeners held, none kept by a bare await. */
describe("no component keeps a listener from a bare await", () => {
  const root = join(__dirname, "..", "..", "src");
  const files: string[] = [];
  const walk = (dir: string) => {
    for (const name of readdirSync(dir)) {
      const path = join(dir, name);
      if (statSync(path).isDirectory()) walk(path);
      else if (name.endsWith(".svelte")) files.push(path);
    }
  };
  walk(root);

  it.each(files.map((f) => [f.slice(root.length + 1)]))("%s", (rel) => {
    const src = readFileSync(join(root, rel), "utf8");
    expect(src).not.toMatch(/=\s*await\s+(onEvent|listen)\b/);
    expect(src).not.toMatch(/push\(\s*await\s/);
    expect(src).not.toMatch(/\.then\(\(un\)\s*=>\s*\(\w+\s*=\s*un\)\)/);
  });
});

/** B-105: the mobile pane's poll, clock and subscription began after an
 * await, so one begun after the pane went ran for good. */
describe("the mobile pane starts nothing after it goes", () => {
  const src = readFileSync(
    join(__dirname, "..", "..", "src", "lib", "components", "MobilePanel.svelte"),
    "utf8",
  );
  it("its poll, its clock and its pairing ask whether it is gone", () => {
    expect(src).toMatch(/onDestroy\(\(\) => \{\s*gone = true;/);
    expect(src).toMatch(/function ensurePolling\(\) \{\s*if \(gone \|\| pollHandle != null\) return;/);
    expect(src).toMatch(/function beginWaitClock\(\) \{\s*if \(gone\) return;/);
    expect(src).toMatch(/mobile_pair_start"\)\) as MobilePairStatus;\s*if \(gone\) return;/);
  });
});

/** B-105: the main UI awaited its stores' and tasks' listeners and kept
 * their stops; gone before they arrived, it never used them. */
describe("the main UI uses a stop that arrives after it went", () => {
  const src = readFileSync(join(__dirname, "..", "..", "src", "App.svelte"), "utf8");
  it("each await is followed by a look at whether it went", () => {
    expect(src).toMatch(/const stores = await initStores\(\);\s*if \(appGone\) \{\s*stores\(\);/);
    expect(src).toMatch(/const tasks = await initTaskListeners\(\);\s*if \(appGone\) \{\s*tasks\(\);/);
    expect(src).toMatch(/onDestroy\(\(\) => \{\s*appGone = true;/);
  });
});
