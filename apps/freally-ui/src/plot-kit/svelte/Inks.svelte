<!--
  THE PLOT'S INKS: the gradients its shapes are filled from (`inkDefs`). `inks` is the plot's
  prefix (`nextInkPrefix()`, once for each plot); a shape names one with `inkUrl(inks, 'body')`.
  ⛔ The plot kit's Svelte layer: synced, never edited (`check-plot-kit.mjs`).
-->
<svelte:options namespace="svg" />

<script lang="ts">
  import { inkDefs } from '../core/plot.js';

  let {
    inks,
    top,
    foot,
    centre,
    zero,
    soft,
  }: {
    /** The plot's prefix: `nextInkPrefix()`. */
    inks: string;
    top: number;
    foot: number;
    centre?: number | undefined;
    zero?: number | undefined;
    soft?: boolean | undefined;
  } = $props();
</script>

<defs>
  {#each inkDefs(inks, { top, foot, centre, zero, soft }) as ink (ink.kind)}
    <linearGradient id={ink.id} gradientUnits="userSpaceOnUse" x1="0" y1={ink.y1} x2="0" y2={ink.y2}>
      {#each ink.stops as stop, at (at)}
        <stop offset={stop.offset} class="plot-fade" data-kind={stop.kind} data-at={stop.at} />
      {/each}
    </linearGradient>
  {/each}
</defs>
