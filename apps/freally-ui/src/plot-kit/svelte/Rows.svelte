<!--
  THE ROWS across a plot and their figures in the gutter: one line a row, the line at 0 solid.
  ⛔ The plot kit's Svelte layer: synced, never edited (`check-plot-kit.mjs`).
-->
<svelte:options namespace="svg" />

<script lang="ts">
  import type { Row } from '../core/plot.js';

  let {
    rows,
    x0,
    width,
    gutter = 0,
    testId = 'plot-rows',
  }: {
    rows: readonly Row[];
    x0: number;
    width: number;
    gutter?: number | undefined;
    testId?: string | undefined;
  } = $props();
</script>

<g class="plot-grid" data-testid={testId}>
  {#each rows as row (row.text)}
    <g>
      <line x1={x0} y1={row.y} x2={x0 + width} y2={row.y} data-zero={row.zero ? 'true' : 'false'} />
      {#if gutter > 0}
        <text x={gutter - 6} y={row.y + 4} text-anchor="end" class="plot-grid-text">{row.text}</text>
      {/if}
    </g>
  {/each}
</g>
