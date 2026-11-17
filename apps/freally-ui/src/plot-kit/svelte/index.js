/**
 * ⛔⛔ THE FREALLY PLOT KIT — ITS SVELTE LAYER. The kit's pieces as Svelte 5 components, drawn
 * from `../core/plot.js` (the geometry and the inks) in `../css/plot.css`'s classes. It mirrors
 * the React layer (`../react/plot-react.js`) piece for piece: the same names, the same props,
 * the same markup, held equal by the kit's test.
 *
 * A plot's ink prefix is `nextInkPrefix()`, called once in the component that draws the plot
 * (where React calls `usePlotInks()`):
 *
 *   <script>
 *     import { Inks, Plot, Screen, Shape, areaTo, inkUrl, nextInkPrefix } from './plot-kit/svelte';
 *     const inks = nextInkPrefix();
 *   </script>
 *   <Screen title="Decay" label="The tail's decay over two seconds">
 *     <Plot width={800} height={138}>
 *       <Inks {inks} top={10} foot={116} />
 *       <Shape {points} fills={[{ d: areaTo(points, 116), ink: inkUrl(inks, 'body') }]} />
 *     </Plot>
 *   </Screen>
 *
 * Every piece draws only what it is given: no value, nothing drawn. The components carry no
 * styles of their own, set no cursor and style no toggle: `plot.css` has the look.
 * ⛔ Synced, never edited (`check-plot-kit.mjs`).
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

export { barsAcrossHeight, inkId, inkUrl, nextInkPrefix } from '../core/plot.js';
