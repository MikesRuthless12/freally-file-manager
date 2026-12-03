import { readFileSync } from "node:fs";
import { join } from "node:path";

import { afterEach, describe, expect, it, vi } from "vitest";

import { followSavedTheme, setThemePreference } from "../../src/lib/theme";

/**
 * The drop stack's and the paste chooser's windows took the OS's theme
 * once, at their start: never the one chosen in Settings, never a change
 * (Gemini's review, B-113).
 */
afterEach(() => {
  vi.unstubAllGlobals();
  setThemePreference("auto");
});

function osPrefersDark(dark: boolean, listeners: (() => void)[] = []) {
  vi.stubGlobal(
    "matchMedia",
    vi.fn(() => ({
      matches: dark,
      addEventListener: (_: string, l: () => void) => listeners.push(l),
      removeEventListener() {},
    })),
  );
}

describe("a secondary window's theme", () => {
  it("is the one chosen in Settings, read again when the window comes forward", async () => {
    osPrefersDark(true);
    let chosen = "light";
    const read = vi.fn(async () => ({ general: { theme: chosen } }));
    const stop = followSavedTheme(read);
    await vi.waitFor(() => expect(document.documentElement.dataset.theme).toBe("light"));
    chosen = "dark";
    window.dispatchEvent(new Event("focus"));
    await vi.waitFor(() => expect(document.documentElement.dataset.theme).toBe("dark"));
    stop();
  });

  it("follows the OS while Auto", async () => {
    const listeners: (() => void)[] = [];
    osPrefersDark(false, listeners);
    const stop = followSavedTheme(async () => ({ general: { theme: "auto" } }));
    await vi.waitFor(() => expect(document.documentElement.dataset.theme).toBe("light"));
    osPrefersDark(true);
    for (const l of listeners) l();
    expect(document.documentElement.dataset.theme).toBe("dark");
    stop();
  });

  it("both windows follow it, and the drop stack's dark is the app's, not the OS's", () => {
    const src = join(__dirname, "..", "..", "src");
    for (const entry of ["dropstack-main.ts", "paste-chooser-main.ts"]) {
      expect(readFileSync(join(src, entry), "utf8"), entry).toMatch(/followSavedTheme\(getSettings\)/);
    }
    const stack = readFileSync(join(src, "lib", "components", "DropStack.svelte"), "utf8");
    expect(stack).not.toContain("prefers-color-scheme");
    expect(stack).toContain(':global(html[data-theme="dark"]) .dropstack');
  });
});

describe("the intro's fade", () => {
  it("its timer is cleared when the intro goes", () => {
    const splash = readFileSync(join(__dirname, "..", "..", "src", "splash", "Splash.svelte"), "utf8");
    expect(splash).toMatch(/leave = setTimeout\(/);
    expect(splash).toMatch(/clearTimeout\(leave\)/);
  });
});
