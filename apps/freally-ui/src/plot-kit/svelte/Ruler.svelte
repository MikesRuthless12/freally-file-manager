<!--
  THE RULER under a plot: its base line, a tick at each mark, and the words that fit
  (`mark.labelled`), the first and the last held inside the plot's ends.
  ⛔ The plot kit's Svelte layer: synced, never edited (`check-plot-kit.mjs`).
-->
<svelte:options namespace="svg" />

<script lang="ts" module>
  import type { HzMark, Mark, Spaced } from '../core/plot.js';

  /** A ruler's mark: where it stands, its value, its words, and whether it keeps them. */
  export type RulerMark = Spaced<Mark & { readonly text?: string | undefined }> | Spaced<HzMark>;
</script>

<script lang="ts">
  let {
    marks,
    x0,
    y,
    width,
    testId = 'plot-ruler',
  }: {
    marks: readonly RulerMark[];
    x0: number;
    y: number;
    width: number;
    testId?: string | undefined;
  } = $props();

  const anchor = (x: number): 'start' | 'end' | 'middle' =>
    x < 14 ? 'start' : x > width - 14 ? 'end' : 'middle';
</script>

<g data-testid={testId}>
  <line x1={x0} y1={y + 0.5} x2={x0 + width} y2={y + 0.5} class="plot-ruler-base" />
  {#each marks as mark (mark.value)}
    <g>
      <line x1={x0 + mark.x} y1={y} x2={x0 + mark.x} y2={y + 4} class="plot-ruler-tick" />
      {#if mark.labelled && mark.text !== undefined}
        <text x={x0 + mark.x} y={y + 17} text-anchor={anchor(mark.x)} class="plot-ruler-text"
          >{mark.text}</text
        >
      {/if}
    </g>
  {/each}
</g>
