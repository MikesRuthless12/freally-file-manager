<!--
  THE PLOT: the SVG a picture is drawn in, `width` by `height` in its own units.
  ⛔ The plot kit's Svelte layer: synced, never edited (`check-plot-kit.mjs`).
-->
<script lang="ts">
  import type { Snippet } from 'svelte';

  let {
    width,
    height,
    testId,
    children,
  }: {
    width: number;
    height: number;
    testId?: string | undefined;
    children?: Snippet | undefined;
  } = $props();
</script>

<svg class="plot" viewBox="0 0 {width} {height}" aria-hidden="true" data-testid={testId}>
  {@render children?.()}
</svg>
