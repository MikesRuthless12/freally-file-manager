/**
 * Settings ▸ Accessibility (the owner, 2026-12-04; 2026-12-05): a tab of its
 * own over a group of its own, so its dot and its Restore Defaults touch only
 * the four choices; and the choices land on the window from the UI kit's logic.
 */
import { afterEach, describe, expect, it } from "vitest";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { setAccessibility } from "../../src/lib/accessibility";
import { TAB_GROUPS, dirtyTabs, withDefaults } from "../../src/lib/settings-draft";
import type { SettingsDto } from "../../src/lib/types";

const root = () => document.documentElement;
const standard = { colorVision: "none", contrast: "normal", reduceMotion: "off", textSize: 100 } as const;

afterEach(() => setAccessibility(standard));

describe("Settings ▸ Accessibility", () => {
  it("is its own tab over its own group", () => {
    expect(TAB_GROUPS.accessibility).toEqual(["accessibility"]);
    const saved = {
      general: { theme: "dark" },
      accessibility: { ...standard, contrast: "system", reduceMotion: "system" },
    } as unknown as SettingsDto;
    const draft = { ...saved, accessibility: { ...saved.accessibility, colorVision: "mono" } } as SettingsDto;
    expect([...dirtyTabs(draft, saved)]).toEqual(["accessibility"]);
    const changedTheme = { ...draft, general: { theme: "light" } } as unknown as SettingsDto;
    const restored = withDefaults(changedTheme, saved, "accessibility");
    expect(restored.accessibility?.colorVision).toBe("none");
    expect((restored.general as { theme: string }).theme, "the theme is not Accessibility's").toBe("light");
  });

  it("puts the colour vision, the contrast, the motion and the zoom on the window", () => {
    setAccessibility({ colorVision: "red-green", contrast: "high", reduceMotion: "on", textSize: 150 });
    expect(root().getAttribute("data-color-vision")).toBe("red-green");
    expect(root().getAttribute("data-contrast")).toBe("high");
    expect(root().getAttribute("data-reduce-motion")).toBe("true");
    expect(root().style.zoom).toBe("1.5");
    setAccessibility(standard);
    expect(root().hasAttribute("data-color-vision")).toBe(false);
    expect(root().style.zoom).toBe("");
  });

  it("every language names the tab and its choices", () => {
    for (const lang of ["ar", "de", "en", "es", "fr", "hi", "id", "it", "ja", "ko", "nl", "pl", "pt-BR", "ru", "tr", "uk", "vi", "zh-CN"]) {
      const ftl = readFileSync(resolve(__dirname, `../../../../locales/${lang}/freally.ftl`), "utf8");
      for (const key of ["settings-tab-accessibility", "settings-color-vision", "settings-contrast", "settings-motion", "settings-text-size"]) {
        expect(ftl, `${lang}: ${key}`).toMatch(new RegExp(`^${key} = [^ ]`, "m"));
      }
    }
  });
});
