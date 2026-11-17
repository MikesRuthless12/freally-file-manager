<!--
  A SHAPE, drawn: its light back to front (`fills`: each a path and the ink it is filled from),
  then its lit line through `points` over it. Nothing for fewer than two points.
  ⛔ The plot kit's Svelte layer: synced, never edited (`check-plot-kit.mjs`).
-->
<svelte:options namespace="svg" />

<script lang="ts" module>
  /** One filled part of a shape: its outline and the ink it is filled from (`inkUrl(inks, kind)`). */
  export interface PlotFill {
    readonly d: string;
    readonly ink: string;
    /** What the part is, as the app names it (`data-part`). */
    readonly part?: string | undefined;
  }
</script>

<script lang="ts">
  import { lineThrough, type Point } from '../core/plot.js';

  let {
    points,
    fills = [],
    line,
    weight,
    kind,
    testId,
  }: {
    points: readonly Point[];
    fills?: readonly PlotFill[] | undefined;
    /** The lit line, where it is not the smooth curve through `points`. */
    line?: string | undefined;
    weight?: 'fine' | undefined;
    kind?: 'dotted' | undefined;
    testId?: string | undefined;
  } = $props();

  const top = $derived(line ?? lineThrough(points));
  const drawn = $derived(fills.filter((fill) => fill.d !== ''));
</script>

{#if top !== ''}
  <g data-testid={testId}>
    {#each drawn as fill, at (fill.part ?? String(at))}
      <path d={fill.d} class="plot-fill" data-part={fill.part} fill={fill.ink} />
    {/each}
    <path d={top} class="plot-line" data-weight={weight} data-kind={kind} />
  </g>
{/if}
