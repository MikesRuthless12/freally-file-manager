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

  /**
   * Found by the closeout's review (2026-12-05): Settings ▸ Accessibility
   * reached the main window only. The copy chain's panels, the paste chooser
   * and the drop stack kept 100 % text, full colour and every motion,
   * whatever the person had chosen (the fleet's accessibility rule).
   */
  it("takes Settings ▸ Accessibility too, read again when the window comes forward", async () => {
    osPrefersDark(false);
    let accessibility = { colorVision: "red-green", contrast: "high", reduceMotion: "on", textSize: 150 };
    const stop = followSavedTheme(async () => ({ general: { theme: "light" }, accessibility }));
    const root = document.documentElement;
    await vi.waitFor(() => expect(root.getAttribute("data-color-vision")).toBe("red-green"));
    expect(root.getAttribute("data-contrast")).toBe("high");
    expect(root.getAttribute("data-reduce-motion")).toBe("true");
    expect(root.style.zoom).toBe("1.5");
    accessibility = { colorVision: "none", contrast: "normal", reduceMotion: "off", textSize: 100 };
    window.dispatchEvent(new Event("focus"));
    await vi.waitFor(() => expect(root.hasAttribute("data-color-vision")).toBe(false));
    expect(root.style.zoom).toBe("");
    stop();
  });

  it("every window follows it, and the drop stack's dark is the app's, not the OS's", () => {
    const src = join(__dirname, "..", "..", "src");
    for (const entry of ["dropstack-main.ts", "paste-chooser-main.ts", "chain-main.ts"]) {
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
