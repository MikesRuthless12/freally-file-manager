// The intro, the icon alone (the owner, 2026-11-30), never waits on anything that may not come: no
// sound, no WebGL, no decoding to wait for. Pinned: the icon shows at once, and the page tells Rust
// it is done after the still and the fade, recorded as played through (Settings then offers Skip).

import { flushSync, mount, unmount } from "svelte";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

import { HOLD_MS, LEAVE_MS } from "../../src/intro-kit/core/intro.js";

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn(async () => null) }));
vi.mock("@tauri-apps/api/core", () => ({ invoke }));

beforeEach(() => {
  invoke.mockClear();
  vi.useFakeTimers();
});

afterEach(() => vi.useRealTimers());

it("shows the icon at once, and hands over after the still and the fade", async () => {
  const { default: Splash } = await import("../../src/splash/Splash.svelte");
  const target = document.createElement("div");
  document.body.append(target);
  const app = mount(Splash, { target });
  flushSync();
  expect(target.querySelector("img.splash-icon")).not.toBeNull();
  expect(target.querySelector(".splash-stage")?.getAttribute("data-playing")).toBe("true");
  expect(invoke).not.toHaveBeenCalled();
  // Held for the old intro's length: nothing handed over a moment before its end.
  await vi.advanceTimersByTimeAsync(HOLD_MS["file-manager"] + LEAVE_MS - 50);
  expect(invoke).not.toHaveBeenCalled();
  await vi.advanceTimersByTimeAsync(50);
  expect(invoke).toHaveBeenCalledWith("splash_finished", { playedThrough: true });
  unmount(app);
});
