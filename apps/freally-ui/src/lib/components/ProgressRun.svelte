<!--
  A progress bar on the fleet's display (roadmap 17.5o): the plot kit's
  unlit track and its lit run (`plot-track`, `plot-run`), the run as long as
  `share` (0 to 1, held inside; the kit's `progressWidth`), its ends round.
  Drawn at the box's own size in whole pixels (no stretched viewBox), so
  its edges stay crisp at any width.

  `share` left out (null) means not measured yet: a short run sweeps the
  track instead, and reduced motion holds it still. Colour: the plot's
  accent, which a caller may set (`--plot-accent`) from a theme token.
-->
<script lang="ts">
  let {
    share,
    height = 6,
    testId,
  }: {
    /** How much is done, 0 to 1; `null` while it is not measured. */
    share: number | null;
    height?: number;
    testId?: string | undefined;
  } = $props();

  const held = $derived(
    share === null || !Number.isFinite(share) ? null : Math.min(1, Math.max(0, share)),
  );
  const radius = $derived(height / 2);
</script>

<svg
  class="progress-run"
  width="100%"
  {height}
  aria-hidden="true"
  data-testid={testId}
  data-share={held ?? "waiting"}
>
  <rect x="0" y="0" width="100%" {height} rx={radius} class="plot-track" />
  {#if held === null}
    <rect x="0" y="0" width="30%" {height} rx={radius} class="plot-run sweep" />
  {:else if held > 0}
    <rect x="0" y="0" width={`${(held * 100).toFixed(3)}%`} {height} rx={radius} class="plot-run" />
  {/if}
</svg>

<style>
  .progress-run {
    display: block;
    overflow: visible;
  }

  .plot-run {
    transition: width 140ms linear;
  }

  .sweep {
    animation: sweep 1.6s ease-in-out infinite;
  }

  @keyframes sweep {
    from {
      transform: translateX(-30%);
    }
    to {
      transform: translateX(100%);
    }
  }
</style>
