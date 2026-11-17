<!--
  BARS STANDING on the foot: each the accent's light (`inks`' `body`), its top a lit line.
  `y` is the scale (`countScale(…).y`).
  ⛔ The plot kit's Svelte layer: synced, never edited (`check-plot-kit.mjs`).
-->
<svelte:options namespace="svg" />

<script lang="ts">
  import { barsUp, inkUrl } from '../core/plot.js';

  let {
    values,
    x0,
    width,
    foot,
    y,
    inks,
    gap,
    testId = 'plot-bars',
  }: {
    values: readonly number[];
    x0: number;
    width: number;
    foot: number;
    y: (value: number) => number;
    inks: string;
    gap?: number | undefined;
    testId?: string | undefined;
  } = $props();
</script>

<g data-testid={testId}>
  {#each barsUp(values, x0, width, foot, y, gap) as bar (bar.at)}
    <g data-at={bar.at}>
      <rect
        x={bar.x}
        y={bar.y}
        width={bar.width}
        height={bar.height}
        rx={Math.min(2, bar.width / 2)}
        class="plot-column"
        fill={inkUrl(inks, 'body')}
      />
      <line x1={bar.x + 1} y1={bar.y} x2={bar.x + bar.width - 1} y2={bar.y} class="plot-column-top" />
    </g>
  {/each}
</g>
