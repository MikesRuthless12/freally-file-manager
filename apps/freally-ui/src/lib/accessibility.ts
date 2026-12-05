// Settings ▸ Accessibility, applied (the owner, 2026-12-04: really good
// accessibility in every app). The logic is the UI kit's (`ui-kit/a11y.js`,
// synced, never edited here): `data-color-vision`, `data-contrast` and
// `data-reduce-motion` on `<html>`, and the text size as the page's zoom. The
// kit's palettes repaint its own tokens, which this app paints with. Applied
// where the theme is: at the start, while choosing (Cancel puts it back), and
// once saved. "system" follows the OS, live.

import { applyAccessibility, resolveAccessibility, watchSystemAccessibility } from "../ui-kit/a11y.js";
import type { AccessibilitySettings } from "../ui-kit/a11y";
import type { AccessibilitySettingsDto } from "./types";

let current: Partial<AccessibilitySettings> = {};
let stopWatching: (() => void) | null = null;

export function setAccessibility(a: AccessibilitySettingsDto | undefined): void {
  if (typeof document === "undefined") return;
  current = {
    colorVision: a?.colorVision,
    contrast: a?.contrast,
    reduceMotion: a?.reduceMotion,
    textScale: (a?.textSize ?? 100) / 100,
  };
  applyAccessibility(resolveAccessibility(current));
  if (!stopWatching && typeof window !== "undefined" && typeof window.matchMedia === "function") {
    stopWatching = watchSystemAccessibility(() => applyAccessibility(resolveAccessibility(current)));
  }
}
