<!--
  A LADDER of cells lit from the foot, `height` tall at `x`: `share` (0 to 1) lights them, or
  `db` (a level, dBFS) where it is a level meter's. Its top `hot` cells warn.
  ⛔ The plot kit's Svelte layer: synced, never edited (`check-plot-kit.mjs`).
-->
<svelte:options namespace="svg" />

<script lang="ts">
  import { ladderCellY, ladderCells, meterCells } from '../core/plot.js';

  let {
    x,
    height,
    share,
    db,
    hot = 2,
    width = 6,
    testId = 'plot-ladder',
  }: {
    x: number;
    height: number;
    /** How much is lit, 0 to 1. */
    share?: number | null | undefined;
    /** A level, dBFS: a level meter's cells (in place of `share`). */
    db?: number | null | undefined;
    /** How many of its top cells warn. */
    hot?: number | undefined;
    width?: number | undefined;
    testId?: string | undefined;
  } = $props();

  const cells = $derived(db === undefined ? ladderCells(height, share ?? null) : meterCells(height, db));
</script>

<g data-lit={cells.lit} data-testid={testId}>
  {#each { length: cells.count }, at (at)}
    <rect
      {x}
      y={ladderCellY(height, at)}
      {width}
      height="4"
      rx="1"
      class="plot-cell"
      data-lit={at < cells.lit ? 'true' : 'false'}
      data-hot={at >= cells.count - hot ? 'true' : 'false'}
    />
  {/each}
</g>
