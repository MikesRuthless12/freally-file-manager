<!--
  BARS LYING across the plot: each an unlit track with its lit run over it. `most` is the value
  a full bar stands for; `barsAcrossHeight(count, row, gap)` says how tall they stand.
  ⛔ The plot kit's Svelte layer: synced, never edited (`check-plot-kit.mjs`).
-->
<svelte:options namespace="svg" />

<script lang="ts">
  import { barsAcross } from '../core/plot.js';

  let {
    values,
    x0,
    width,
    top,
    most,
    row,
    gap,
    testId = 'plot-bars',
  }: {
    values: readonly number[];
    x0: number;
    width: number;
    top: number;
    most: number;
    row?: number | undefined;
    gap?: number | undefined;
    testId?: string | undefined;
  } = $props();
</script>

<g data-testid={testId}>
  {#each barsAcross(values, x0, width, top, most, row, gap) as bar (bar.at)}
    <g data-at={bar.at} data-share={bar.share}>
      <rect x={bar.x} y={bar.y} {width} height={bar.height} rx={bar.height / 2} class="plot-track" />
      {#if bar.width > 0}
        <rect
          x={bar.x}
          y={bar.y}
          width={Math.max(bar.height, bar.width)}
          height={bar.height}
          rx={bar.height / 2}
          class="plot-run"
        />
      {/if}
    </g>
  {/each}
</g>
