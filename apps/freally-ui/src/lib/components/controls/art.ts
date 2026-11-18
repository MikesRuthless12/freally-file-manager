/**
 * ⛔⛔ **THE HARDWARE SET — THE SAME BLENDER-RENDERED CONTROLS IN EVERY FREALLY APP** (owner,
 * 2026-10-06: *"all my apps will have the same exact blender based controls"*).
 *
 * The Freally playbook's `blender/fader.py` renders every layer on the dark ground and on the light
 * one; `scripts/family-art.mjs` (roadmap 17.5b) copies the set into `public/ui/fader/` byte for byte
 * and its `--check` holds it there.
 *
 * ▶ Freally Sourcerer's `components/hardware/art.ts` (itself Freally Oscillate's, Build 5.9, TASK-027), the pieces
 * File Manager draws (the key and the switch; the lamp is `StateLamp.svelte`'s). The layers'
 * addresses are `--hw-art-*` tokens (`src/styles/controls.css`, by theme), so a
 * theme switch repaints every key with no re-render. ⚠ The anchors are read from the dark
 * variant: the two are the same render on two grounds (`tests/unit/controls.test.ts` holds them equal).
 */

/**
 * The key's anchors, as the set's `hardware.json` gives them (`button`). Written here rather than
 * imported from `public/` (Vite serves that folder as it is and does not bundle from it);
 * `tests/unit/controls.test.ts` holds them equal to the synced file, so a new render that moves
 * them fails the test, never the key.
 */
export const BUTTON = {
  atlas: "button_atlas.webp",
  frameW: 400,
  frameH: 180,
  frames: ["rest", "hover", "press0", "press1", "press2", "press3", "press4", "press5"],
  slice: { inline: 64, block: 40 },
  key: { w: 320, h: 100 },
} as const;

/** The token a layer's `url()` is held in: `--hw-art-button_atlas`. */
export const artProperty = (file: string): string =>
  `--hw-art-${file.replace(/\.[a-z0-9]+$/i, "").replace(/[^\w-]/g, "-")}`;

/** A layer of the set, as a CSS value: the active theme's render, picked by the stylesheet. */
export const art = (file: string): string => `var(${artProperty(file)})`;

/** Where a value sits in its range, 0..1. Safe on a degenerate range. */
export function share(value: number, min: number, max: number): number {
  if (!Number.isFinite(value) || max <= min) return 0;
  return Math.min(1, Math.max(0, (value - min) / (max - min)));
}

/** The command key's press, in order: down (the bloom swelling) to `press2`, then back. */
export const PRESS_DOWN: readonly string[] = ["press0", "press1", "press2"];
export const PRESS_UP: readonly string[] = ["press3", "press4", "press5"];

/** How long each frame of the press shows (ms): six frames, ~0.2 s down and back. */
export const FRAME_MS = 33;

/** Frame `name`'s row in the command key's one-column atlas. */
export function frameRow(name: string): number {
  const at = (BUTTON.frames as readonly string[]).indexOf(name);
  return at < 0 ? 0 : at;
}

/**
 * A row of the one-column atlas as a CSS `background-position-y`: the image is as tall as all its
 * frames, so row `r` of `n` sits at `r / (n − 1)`.
 */
export function rowPosition(row: number): string {
  return `${(row * 100) / (BUTTON.frames.length - 1)}%`;
}

/** Whether the person has asked for less motion (the OS's setting). */
export function reducedMotion(): boolean {
  return typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;
}
