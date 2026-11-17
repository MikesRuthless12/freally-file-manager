// Lightweight theme tracker. Reads `prefers-color-scheme` from the
// webview and updates a `data-theme` attribute on `<html>` so CSS
// variables can switch in a single declaration block.

import { writable, type Readable } from "svelte/store";

export type ThemeName = "light" | "dark";

const store = writable<ThemeName>(detect());
export const theme: Readable<ThemeName> = { subscribe: store.subscribe };

/// Write the theme on `<html>` now. Each window's entry calls this
/// before its first render: the Freally UI kit's tokens are dark on a
/// bare `:root` and light only under `data-theme="light"`, so a window
/// that rendered first and named its theme afterwards would open dark
/// for a frame on a light desktop.
export function applyTheme(): ThemeName {
  const next = detect();
  store.set(next);
  if (typeof document !== "undefined") {
    document.documentElement.setAttribute("data-theme", next);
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

function detect(): ThemeName {
  if (typeof window === "undefined" || typeof window.matchMedia !== "function") {
    return "light";
  }
  return window.matchMedia("(prefers-color-scheme: dark)").matches
    ? "dark"
    : "light";
}
