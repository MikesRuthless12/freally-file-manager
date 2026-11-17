<!--
  What the screen says in place of a drawing: `words`, in the middle of a `width` by `height`
  plot. Nothing else is drawn.
  ⛔ The plot kit's Svelte layer: synced, never edited (`check-plot-kit.mjs`).
-->
<script lang="ts">
  let {
    width,
    height,
    words,
    testId,
  }: {
    width: number;
    height: number;
    words: string;
    testId?: string | undefined;
  } = $props();
</script>

<svg class="plot" viewBox="0 0 {width} {height}" aria-hidden="true" data-testid={testId}>
  <text x={width / 2} y={height / 2} text-anchor="middle" class="plot-waiting">{words}</text>
</svg>
