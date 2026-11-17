/**
 * The Freally plot kit's Svelte layer, typed. See `index.js` and each component for what it
 * draws. ⛔ Synced, never edited (`check-plot-kit.mjs`).
 */

export { default as BarsAcross } from './BarsAcross.svelte';
export { default as BarsUp } from './BarsUp.svelte';
export { default as Inks } from './Inks.svelte';
export { default as Ladder } from './Ladder.svelte';
export { default as Now } from './Now.svelte';
export { default as Plot } from './Plot.svelte';
export { default as Ring } from './Ring.svelte';
export { default as Rows } from './Rows.svelte';
export { default as Ruler } from './Ruler.svelte';
export { default as Screen } from './Screen.svelte';
export { default as Shape } from './Shape.svelte';
export { default as Uprights } from './Uprights.svelte';
export { default as Waiting } from './Waiting.svelte';
export { default as Wave } from './Wave.svelte';

export type { RulerMark } from './Ruler.svelte';
export type { PlotReadout } from './Screen.svelte';
export type { PlotFill } from './Shape.svelte';

export { barsAcrossHeight, inkId, inkUrl, nextInkPrefix } from '../core/plot.js';
