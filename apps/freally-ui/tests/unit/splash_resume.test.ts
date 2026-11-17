// The intro never waits on a sound that cannot start (intro-kit 55afac61ccbe, 2026-11-17, from
// Freally Oscillate: no output device, a device held exclusively, a context left suspended). A
// splash that asked the context to resume and waited with no end never began its picture, and the
// window stayed on its first frame. Pinned: the resume is given 400 ms (Oscillate's), then the
// intro plays, its picture on the page's clock.

import { flushSync, mount, unmount } from "svelte";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn(async () => null) }));

const play = vi.fn(async () => {});
vi.mock("../../src/intro-kit/core/intro.js", () => ({
  loadImage: vi.fn(async () => ({})),
  createIntro: vi.fn(() => ({ draw: vi.fn(), play, still: vi.fn(), destroy: vi.fn() })),
}));
vi.mock("../../src/intro-kit/scene-file-manager/scene.js", () => ({ fileManagerScene: vi.fn(() => ({})) }));

/** A context that never resumes, as one with no output device. */
class StuckContext {
  state = "suspended";
  resume = vi.fn(() => new Promise<void>(() => {}));
  decodeAudioData = vi.fn(async () => ({}));
  close = vi.fn(async () => {});
}

beforeEach(() => {
  play.mockClear();
  vi.stubGlobal("AudioContext", StuckContext);
  vi.stubGlobal("fetch", vi.fn(async () => ({ arrayBuffer: async () => new ArrayBuffer(8) })));
});

afterEach(() => vi.unstubAllGlobals());

it("plays when the sound's context never resumes, within a moment", async () => {
  const { default: Splash } = await import("../../src/splash/Splash.svelte");
  const target = document.createElement("div");
  document.body.append(target);
  const app = mount(Splash, { target });
  flushSync();
  await vi.waitFor(() => expect(play).toHaveBeenCalledTimes(1), { timeout: 1500, interval: 25 });
  unmount(app);
});
