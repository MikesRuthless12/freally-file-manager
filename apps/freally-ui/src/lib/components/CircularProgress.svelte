<!--
  A job's ring and each file's ring, on the fleet's display (roadmap 17.5o:
  the plot kit's `ringArc` and its ring classes, `src/plot-kit`).

  - An unlit track and a lit arc from twelve o'clock through the share
    done, its ink the state's own theme token: the fleet's green while it
    runs, the warning while paused, the error when it failed, the success
    when it is done, a quiet text tone when cancelled.
  - A whole ring when the job ended, however far its bytes got.
  - While nothing is measured yet (queued, or the first moment of a run) a
    short arc turns, so the row still looks alive; reduced motion holds it.
  - The percentage is drawn by the caller where it wants it (`showLabel`
    shows a plain one inside, from 10 % on, so short jobs don't strobe).
-->
<script lang="ts">
  import { ringArc } from "../../plot-kit/core/plot.js";
  import type { JobState } from "../types";

  interface Props {
    ratio: number;
    status: JobState;
    size?: number;
    stroke?: number;
    showLabel?: boolean;
  }

  let {
    ratio,
    status,
    size = 36,
    stroke = 4,
    showLabel = true,
  }: Props = $props();

  const centre = $derived(size / 2);
  const radius = $derived((size - stroke) / 2);
  const clamped = $derived(Math.max(0, Math.min(1, Number.isFinite(ratio) ? ratio : 0)));
  const percent = $derived(Math.round(clamped * 100));
  const showPercent = $derived(
    showLabel && clamped >= 0.1 && status !== "cancelled" && status !== "failed",
  );
  const indeterminate = $derived(
    status === "pending" || (status === "running" && clamped < 0.01),
  );
  const arc = $derived(
    status === "failed" || status === "succeeded"
      ? ringArc(centre, centre, radius, 1)
      : indeterminate
        ? ringArc(centre, centre, radius, 0.3)
        : ringArc(centre, centre, radius, clamped),
  );
</script>

<div
  class="ring"
  data-status={status}
  class:indeterminate
  style:--ring-size="{size}px"
  role="progressbar"
  aria-valuenow={percent}
  aria-valuemin="0"
  aria-valuemax="100"
>
  <svg width={size} height={size} viewBox="0 0 {size} {size}" aria-hidden="true">
    <circle cx={centre} cy={centre} r={radius} class="plot-ring-track" stroke-width={stroke} />
    {#if arc !== ""}
      <path d={arc} class="plot-ring" class:spinner={indeterminate} stroke-width={stroke} />
    {/if}
  </svg>
  {#if showPercent}
    <span class="label">{percent}</span>
  {/if}
</div>

<style>
  .ring {
    position: relative;
    width: var(--ring-size);
    height: var(--ring-size);
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  /* Each state's ink, from the theme's own tokens (the UI kit's). */
  .ring[data-status="paused"] {
    --plot-accent: var(--color-warning);
  }
  .ring[data-status="failed"] {
    --plot-accent: var(--color-error);
  }
  .ring[data-status="cancelled"] {
    --plot-accent: var(--color-text-3);
  }
  .ring[data-status="succeeded"] {
    --plot-accent: var(--color-success);
  }

  svg {
    overflow: visible;
  }

  .plot-ring {
    transition: stroke 160ms ease;
  }

  .spinner {
    transform-box: view-box;
    transform-origin: 50% 50%;
    animation: spin 1.1s linear infinite;
  }

  .label {
    position: absolute;
    font-family: var(--plot-mono);
    font-size: 10px;
    font-variant-numeric: tabular-nums;
    font-weight: 600;
    color: var(--plot-ink);
    line-height: 1;
    pointer-events: none;
  }

  @keyframes spin {
    from {
      transform: rotate(0);
    }
    to {
      transform: rotate(360deg);
    }
  }
</style>
