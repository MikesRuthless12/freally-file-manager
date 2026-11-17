<!--
  THE VALUE NOW, as a lit dot at (`x`, `y`).
  ⛔ The plot kit's Svelte layer: synced, never edited (`check-plot-kit.mjs`).
-->
<svelte:options namespace="svg" />

<script lang="ts">
  let {
    x,
    y,
    r = 4,
    testId,
  }: {
    x: number;
    y: number;
    r?: number | undefined;
    testId?: string | undefined;
  } = $props();
</script>

<circle class="plot-now" cx={x} cy={y} {r} data-testid={testId} />
