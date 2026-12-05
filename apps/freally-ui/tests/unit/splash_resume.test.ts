// The intro, the website's scanner over the icon (the owner, 2026-12-04), never waits on anything
// that may not come: no sound, no WebGL, no decoding to wait for. Pinned: the logo and its scanner
// show at once, and the page tells Rust it is done after the four sweeps and the fade, recorded as
// played through (Settings then offers Skip).

import { flushSync, mount, unmount } from "svelte";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

import { LEAVE_MS, SCAN_MS } from "../../src/intro-kit/scan/scan.js";

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn(async () => null) }));
vi.mock("@tauri-apps/api/core", () => ({ invoke }));

beforeEach(() => {
  invoke.mockClear();
  vi.useFakeTimers();
});

afterEach(() => vi.useRealTimers());

it("shows the logo and its scanner at once, and hands over after the four sweeps and the fade", async () => {
  const { default: Splash } = await import("../../src/splash/Splash.svelte");
  const target = document.createElement("div");
  document.body.append(target);
  const app = mount(Splash, { target });
  flushSync();
  expect(target.querySelector(".freally-scan img.freally-scan__logo")).not.toBeNull();
  expect(target.querySelector(".splash-stage")?.getAttribute("data-playing")).toBe("true");
  expect(invoke).not.toHaveBeenCalled();
  // Four sweeps: nothing handed over a moment before their end and the fade.
  await vi.advanceTimersByTimeAsync(SCAN_MS + LEAVE_MS - 50);
  expect(invoke).not.toHaveBeenCalled();
  await vi.advanceTimersByTimeAsync(50);
  expect(invoke).toHaveBeenCalledWith("splash_finished", { playedThrough: true });
  unmount(app);
});
