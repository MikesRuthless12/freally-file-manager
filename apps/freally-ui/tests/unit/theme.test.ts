import { readFileSync } from "node:fs";
import { join } from "node:path";

import { afterEach, describe, expect, it, vi } from "vitest";

import { applyTheme, setThemePreference } from "../../src/lib/theme";

/**
 * The Settings theme is applied (found 2026-11-16: it was saved and never
 * used, the page always followed the OS), and the window's caption follows
 * it (roadmap 17.5f: dark in dark mode, in the theme's ground, no title).
 */

function osPrefersDark(dark: boolean) {
  vi.stubGlobal(
    "matchMedia",
    vi.fn((q: string) => ({
      matches: q.includes("dark") ? dark : false,
      addEventListener() {},
      removeEventListener() {},
    })),
  );
}

afterEach(() => {
  vi.unstubAllGlobals();
  delete (globalThis as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__;
  setThemePreference("auto");
});

describe("the theme the person chose", () => {
  it("Dark is dark on a light desktop, Light is light on a dark one", () => {
    osPrefersDark(false);
    expect(setThemePreference("dark")).toBe("dark");
    expect(document.documentElement.dataset.theme).toBe("dark");
    osPrefersDark(true);
    expect(setThemePreference("light")).toBe("light");
    expect(document.documentElement.dataset.theme).toBe("light");
  });

  it("Auto follows the OS", () => {
    osPrefersDark(true);
    expect(setThemePreference("auto")).toBe("dark");
    osPrefersDark(false);
    expect(applyTheme()).toBe("light");
  });

  it("is applied when the settings load and whenever they change", () => {
    const stores = readFileSync(join(__dirname, "..", "..", "src", "lib", "stores.ts"), "utf8");
    const modal = readFileSync(join(__dirname, "..", "..", "src", "lib", "components", "SettingsModal.svelte"), "utf8");
    expect(stores).toMatch(/setThemePreference\(s\.general\.theme\)/);
    expect(modal).toMatch(/setThemePreference\(next\.general\.theme\)/);
  });
});

describe("the caption follows the theme", () => {
  it("asks the window for a dark caption in the ground, and a light one", () => {
    const invoke = vi.fn(() => Promise.resolve());
    (globalThis as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__ = { invoke };
    osPrefersDark(false);
    setThemePreference("dark");
    expect(invoke).toHaveBeenLastCalledWith("caption_set", expect.objectContaining({ dark: true }));
    const [, args] = invoke.mock.calls.at(-1) as unknown as [string, { ground: string }];
    expect(typeof args.ground).toBe("string");
    setThemePreference("light");
    expect(invoke).toHaveBeenLastCalledWith("caption_set", expect.objectContaining({ dark: false }));
  });
});
