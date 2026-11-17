<!--
  THE UPRIGHTS behind a plot: a faint line up from each mark of the ruler that keeps its words.
  ⛔ The plot kit's Svelte layer: synced, never edited (`check-plot-kit.mjs`).
-->
<svelte:options namespace="svg" />

<script lang="ts">
  let {
    xs,
    x0,
    height,
    testId = 'plot-uprights',
  }: {
    xs: readonly number[];
    x0: number;
    height: number;
    testId?: string | undefined;
  } = $props();
</script>

<g class="plot-grid" data-axis="across" data-testid={testId}>
  {#each xs as x, at (`${x}-${at}`)}
    <line x1={x0 + x} y1="0" x2={x0 + x} y2={height} />
  {/each}
</g>
