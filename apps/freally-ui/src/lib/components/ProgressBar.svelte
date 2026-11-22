<!--
  Flat aggregate progress bar — thin 6 px strip directly above the
  footer. Sums across every active job via the globals store and
  ticks in the same 10 000-step model as each row's CircularProgress
  so the visible "%" readout matches the bar fill exactly. Drawn on the
  fleet's display (roadmap 17.5o): the plot kit's track and lit run.
-->
<script lang="ts">
  import ProgressRun from "./ProgressRun.svelte";
  import { globals, liveBytes } from "../stores";

  const PROGRESS_STEPS = 10_000;
  let g = $derived($globals);
  // Read aggregate bytes from the derived jobs-store snapshot instead
  // of `GlobalsDto` so the bottom bar can't disagree with the per-row
  // ring (they share the same source).
  let bytes = $derived($liveBytes);
  let steps = $derived(
    bytes.total > 0
      ? Math.min(
          PROGRESS_STEPS,
          Math.max(
            0,
            Math.round((bytes.done / bytes.total) * PROGRESS_STEPS),
          ),
        )
      : 0,
  );
  let ratio = $derived(steps / PROGRESS_STEPS);
  let percentLabel = $derived(
    bytes.total > 0 ? `${(steps / 100).toFixed(2)}%` : "",
  );
  let indeterminate = $derived(
    bytes.total === 0 && g.activeJobs + g.queuedJobs > 0,
  );
</script>

<div
  class="bar"
  role="progressbar"
  aria-valuemin="0"
  aria-valuemax="100"
  aria-valuenow={Math.round(ratio * 100)}
  aria-valuetext={percentLabel}
  data-state={g.state}
  class:indeterminate
>
  <!-- With verify on, two halves: the copy, then the verify (owner, 2026-11-21). -->
  <ProgressRun
    share={indeterminate ? null : g.state === "idle" ? 0 : (bytes.parts?.copied ?? ratio)}
    verified={indeterminate || g.state === "idle" ? null : (bytes.parts?.verified ?? null)}
    height={6}
    testId="progress-run"
  />
</div>

<style>
  .bar {
    position: relative;
    flex-shrink: 0;
  }

  /* Each state's ink, from the theme's own tokens (the UI kit's). */
  .bar[data-state="paused"] {
    --plot-accent: var(--color-warning);
  }
  .bar[data-state="error"] {
    --plot-accent: var(--color-error);
  }
</style>
