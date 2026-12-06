// The active theme: the person's choice in Settings (Auto, Light, Dark),
// Auto following the OS's `prefers-color-scheme`. Written as `data-theme`
// on `<html>` so the UI kit's tokens switch in one declaration block, and
// handed to the window's caption (roadmap 17.5f: dark in dark mode, in
// the theme's own ground, no title drawn).
//
// Before 2026-11-16 the Settings choice was saved and never applied: the
// page always followed the OS (found reading this file for 17.5f).

import { writable, type Readable } from "svelte/store";

import { setAccessibility } from "./accessibility";
import type { AccessibilitySettingsDto } from "./types";

export type ThemeName = "light" | "dark";
export type ThemePreference = "auto" | "light" | "dark";

let preference: ThemePreference = "auto";

const store = writable<ThemeName>(detect());
export const theme: Readable<ThemeName> = { subscribe: store.subscribe };

/** The theme the person chose in Settings; Auto follows the OS. Applies it now. */
export function setThemePreference(next: ThemePreference | string | undefined): ThemeName {
  preference = next === "light" || next === "dark" ? next : "auto";
  return applyTheme();
}

/// Write the theme on `<html>` now. Each window's entry calls this
/// before its first render: the Freally UI kit's tokens are dark on a
/// bare `:root` and light only under `data-theme="light"`, so a window
/// that rendered first and named its theme afterwards would open dark
/// for a frame on a light desktop.
export function applyTheme(): ThemeName {
  const next = preference === "auto" ? detect() : preference;
  store.set(next);
  if (typeof document !== "undefined") {
    document.documentElement.setAttribute("data-theme", next);
    paintCaption(next);
  }
  return next;
}

export function initTheme(): () => void {
  const media = window.matchMedia("(prefers-color-scheme: dark)");
  const handler = () => {
    applyTheme();
  };
  handler();
  media.addEventListener("change", handler);
  return () => media.removeEventListener("change", handler);
}

/** A window other than the main one: the theme chosen in Settings, read at
 *  its start and again whenever it comes forward, and the OS's changes
 *  while that is Auto. It took the OS's theme once and kept it: never the
 *  one chosen, never a change (Gemini's review, B-113). Settings ▸
 *  Accessibility with it: it reached the main window only (the closeout's
 *  review, 2026-12-05). */
export function followSavedTheme(
  read: () => Promise<{ general: { theme?: string }; accessibility?: AccessibilitySettingsDto }>,
): () => void {
  const stopOs = initTheme();
  const reread = () => {
    void read()
      .then((s) => {
        setThemePreference(s.general.theme);
        setAccessibility(s.accessibility);
      })
      .catch(() => {});
  };
  reread();
  window.addEventListener("focus", reread);
  return () => {
    stopOs();
    window.removeEventListener("focus", reread);
  };
}

/** The theme's ground as the page computed it, `rgb(r, g, b)`. */
export function groundColour(): string {
  const probe = document.createElement("span");
  probe.style.cssText = "position:absolute;width:0;height:0;background-color:var(--color-bg)";
  document.documentElement.append(probe);
  const ground = getComputedStyle(probe).backgroundColor;
  probe.remove();
  return ground;
}

/** The window's caption follows the theme (a no-op outside the app's own window). */
function paintCaption(next: ThemeName): void {
  const tauri = (globalThis as { __TAURI_INTERNALS__?: { invoke?: (c: string, a: unknown) => Promise<unknown> } })
    .__TAURI_INTERNALS__;
  if (!tauri?.invoke) return;
  void tauri.invoke("caption_set", { dark: next === "dark", ground: groundColour() }).catch(() => {
    // The caption is chrome: a refusal never gets in the way.
  });
}

function detect(): ThemeName {
  if (typeof window === "undefined" || typeof window.matchMedia !== "function") {
    return "light";
  }
  return window.matchMedia("(prefers-color-scheme: dark)").matches
    ? "dark"
    : "light";
}
