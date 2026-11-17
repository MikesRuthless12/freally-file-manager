<!--
  A PROGRESS RING: its unlit circle and its lit arc through `share` (0 to 1), `stroke` px thick,
  with what stands at its heart (its children: a figure).
  ⛔ The plot kit's Svelte layer: synced, never edited (`check-plot-kit.mjs`).
-->
<svelte:options namespace="svg" />

<script lang="ts">
  import type { Snippet } from 'svelte';

  import { ringArc } from '../core/plot.js';

  let {
    cx,
    cy,
    r,
    share,
    stroke = 6,
    testId,
    children,
  }: {
    cx: number;
    cy: number;
    r: number;
    share: number;
    stroke?: number | undefined;
    testId?: string | undefined;
    children?: Snippet | undefined;
  } = $props();

  const arc = $derived(ringArc(cx, cy, r, share));
</script>

<g data-testid={testId}>
  <circle {cx} {cy} {r} class="plot-ring-track" stroke-width={stroke} />
  {#if arc !== ''}
    <path d={arc} class="plot-ring" stroke-width={stroke} />
  {/if}
  {@render children?.()}
</g>
