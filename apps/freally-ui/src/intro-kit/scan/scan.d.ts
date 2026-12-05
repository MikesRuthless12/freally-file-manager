/**
 * The Freally intro from 2026-12-04, typed: the app's logo with the website's scanner sweeping
 * down over it four times, silent. See `scan.js`. ⛔ Synced, never edited (`check-intro-kit.mjs`).
 */

/** How many times the band sweeps down over the logo (4). */
export const SWEEPS: number;
/** One sweep, ms (1500). */
export const SWEEP_MS: number;
/** The whole scan, ms (6000): then the window leaves. */
export const SCAN_MS: number;
/** Reduced motion: the still logo, this long, ms. */
export const STILL_MS: number;
/** The fade on the way out, ms. */
export const LEAVE_MS: number;

/** How long the intro shows before it leaves, ms. */
export function scanLength(options: { reducedMotion: boolean }): number;

/** Puts the logo and its scanner into `root` and returns the element. `accent` is `"r g b"`. */
export function mountScan(
  root: HTMLElement,
  options: { logo: string; alt?: string; accent?: string },
): HTMLElement;
