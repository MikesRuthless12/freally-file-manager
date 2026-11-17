<!--
  The job pane's head while a job runs (owner, 2026-11-17: "this part
  should switch as soon as the copying starts", "to look like this", with
  TeraCopy's running view; "but with commas for the numbers"): the verb's
  icon, the folders being copied from and into, the jobs in line; round
  Pause and Stop, Verify and Unattended; and at the right, over the copy's
  speed drawn on the plot kit's pen, the time left and the percent, the
  speed, the files failed and copied, the bytes, and two rings (the file
  in flight, the whole job).
-->
<script lang="ts">
  import CircularProgress from "../CircularProgress.svelte";
  import Icon from "./Icon.svelte";
  import { areaTo, countScale, inkUrl, lineThrough } from "../../../plot-kit/core/plot.js";
  import { Inks, nextInkPrefix, Now, Plot, Screen, Shape } from "../../../plot-kit/svelte/index.js";
  import { formatBytes, formatCount, formatEta, formatPercent, formatRate, progressRatio } from "../../format";
  import { t } from "../../i18n";
  import { cancelJob, pauseJob, resumeJob } from "../../ipc";
  import {
    folderOf,
    setUnattended,
    setVerifyWhenDone,
    speedSamples,
    unattended,
    verifyWhenDone,
  } from "../../job-extras";
  import { fileActivity, globals, pushToast } from "../../stores";
  import type { JobDto } from "../../types";

  let { job }: { job: JobDto } = $props();

  // One pass over the file list: the file in flight (the newest started)
  // and the files that failed or changed under the copy.
  const files = $derived.by(() => {
    let current: (typeof $fileActivity)[number] | null = null;
    let failed = 0;
    for (const r of $fileActivity) {
      if (r.jobId !== job.id) continue;
      if (r.phase === "error" || r.phase === "source-changed") failed += 1;
      else if (!r.isDir && (r.phase === "start" || r.phase === "progress")) current = r;
    }
    return { current, failed };
  });

  const from = $derived(files.current ? folderOf(files.current.src) : job.src);
  const into = $derived(files.current?.dst ? folderOf(files.current.dst) : (job.dst ?? ""));
  const fileRatio = $derived(files.current ? progressRatio(files.current.bytesDone, files.current.bytesTotal) : 0);
  const totalRatio = $derived(progressRatio(job.bytesDone, job.bytesTotal));
  const paused = $derived(job.state === "paused");
  const inLine = $derived($globals.activeJobs + $globals.queuedJobs + $globals.pausedJobs);

  // The speed graph: nothing is drawn before there are two samples.
  const W = 480;
  const H = 120;
  const PAD = 10;
  const DOT = 3;
  const inks = nextInkPrefix();
  const points = $derived.by(() => {
    const samples = $speedSamples[job.id] ?? [];
    if (samples.length < 2) return [];
    const most = samples.reduce((m, v) => Math.max(m, v), 0);
    const scale = countScale(most, H, PAD, 1);
    const step = (W - DOT - 1) / (samples.length - 1);
    return samples.map((v, at) => ({ x: at * step, y: scale.y(v) }));
  });
  const last = $derived(points.at(-1));

  async function act(run: () => Promise<void>) {
    try {
      await run();
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }
</script>

<section class="live" aria-label={t("window-running")} data-testid="running-head">
  {#if points.length >= 2 && last}
    <div class="graph">
      <Screen title={t("window-speed-graph")} label={t("window-speed-graph")} size="small" testId="running-speed">
        <Plot width={W} height={H}>
          <Inks {inks} top={PAD} foot={H} />
          <Shape
            {points}
            fills={[{ d: areaTo(points, H), ink: inkUrl(inks, "body") }]}
            line={lineThrough(points)}
            weight="fine"
          />
          <Now x={last.x} y={last.y} r={DOT} />
        </Plot>
      </Screen>
    </div>
  {/if}

  <span class="verb" aria-hidden="true"><Icon name={job.kind === "move" ? "move" : "copy"} size={40} /></span>

  <div class="where">
    <p class="path" title={from}><span class="sr">{t("window-source")}: </span><bdi>{from}</bdi></p>
    <p class="path" title={into}><span class="sr">{t("window-target")}: </span><bdi>{into}</bdi></p>
    <p class="in-line" title={t("window-jobs-in-line")}>
      <Icon name="queue" size={15} />
      <span class="sr">{t("window-jobs-in-line")}: </span>{formatCount(inLine)}
    </p>
    <div class="controls">
      <button
        type="button"
        class="round"
        onclick={() => act(() => (paused ? resumeJob(job.id) : pauseJob(job.id)))}
        aria-label={paused ? t("action-resume") : t("action-pause")}
        title={paused ? t("action-resume") : t("action-pause")}
        data-testid="running-pause"
      >
        <Icon name={paused ? "play" : "pause"} size={17} />
      </button>
      <button
        type="button"
        class="round"
        onclick={() => act(() => cancelJob(job.id))}
        aria-label={t("window-stop")}
        title={t("window-stop")}
        data-testid="running-stop"
      >
        <Icon name="stop" size={15} />
      </button>
      <label class="check" title={t("window-verify-when-done-hint")}>
        <input
          type="checkbox"
          checked={$verifyWhenDone.has(job.id)}
          onchange={(e) => setVerifyWhenDone(job.id, e.currentTarget.checked)}
          data-testid="running-verify"
        />
        <span>{t("window-verify")}</span>
      </label>
      <label class="check" title={t("window-unattended-hint")}>
        <input
          type="checkbox"
          checked={$unattended.has(job.id)}
          onchange={(e) => setUnattended(job.id, e.currentTarget.checked)}
          data-testid="running-unattended"
        />
        <span>{t("window-unattended")}</span>
      </label>
    </div>
  </div>

  <div class="figures" data-testid="running-figures">
    <p class="big">
      {#if paused}{t("state-paused")}{:else}{formatEta(job.etaSeconds, t)}{/if}
      <span class="dot" aria-hidden="true">•</span>
      {formatPercent(job.bytesDone, job.bytesTotal)}
    </p>
    <p>{formatRate(job.rateBps)}</p>
    <p class="counts">
      <span class="bad" title={t("window-files-failed")}>
        <Icon name="warn" size={15} />
        <span class="sr">{t("window-files-failed")}: </span>{formatCount(files.failed)}
      </span>
      <span class="good" title={t("window-files-done")}>
        <Icon name="ok" size={15} />
        <span class="sr">{t("window-files-done")}: </span>{formatCount(job.filesDone)}
      </span>
    </p>
    <p class="bytes">
      <span>{formatBytes(job.bytesDone)} / {formatBytes(job.bytesTotal)}</span>
      <span class="ring" title={t("window-file-progress")}>
        <CircularProgress ratio={fileRatio} status={paused ? "paused" : "running"} size={30} stroke={3} showLabel={false} />
      </span>
      <span class="ring" title={t("window-total-progress")}>
        <CircularProgress ratio={totalRatio} status={paused ? "paused" : "running"} size={30} stroke={3} showLabel={false} />
      </span>
    </p>
  </div>
</section>

<style>
  .live {
    position: relative;
    isolation: isolate;
    display: grid;
    grid-template-columns: 48px minmax(0, 1fr) auto;
    column-gap: 14px;
    padding: 14px 16px 12px;
    border-bottom: 1px solid var(--color-border, var(--border));
    background: var(--color-bg, var(--bg));
  }

  /* The speed, behind the figures, on the right half of the head. */
  .graph {
    position: absolute;
    z-index: -1;
    inset-block: 8px;
    inset-inline-end: 10px;
    inline-size: min(46%, 520px);
    display: flex;
    align-items: flex-end;
    pointer-events: none;
  }

  .graph :global(.plot-screen) {
    inline-size: 100%;
  }

  .verb {
    color: var(--fg-dim);
    padding-top: 2px;
  }

  .where {
    display: grid;
    gap: 4px;
    min-width: 0;
    align-content: start;
  }

  p {
    margin: 0;
  }

  .path {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 14px;
    color: var(--color-text, var(--fg));
  }

  .in-line {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    margin-top: 4px;
    font-size: 13px;
    color: var(--fg-dim);
    font-variant-numeric: tabular-nums;
  }

  .controls {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px 14px;
    margin-top: 8px;
  }

  .round {
    display: grid;
    place-items: center;
    inline-size: 38px;
    block-size: 38px;
    padding: 0;
    border: 2px solid var(--color-primary);
    border-radius: 50%;
    background: var(--color-surface, var(--surface));
    color: var(--color-primary-ink);
    transition: background-color 150ms ease;
  }

  .round:hover:not(:disabled) {
    background: color-mix(in srgb, var(--color-primary) 14%, var(--color-surface, var(--surface)));
  }

  .check {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    font-size: 14px;
    color: var(--color-text, var(--fg));
  }

  .check input {
    inline-size: 17px;
    block-size: 17px;
    margin: 0;
    accent-color: var(--color-primary);
  }

  .figures {
    display: grid;
    justify-items: end;
    align-content: space-between;
    gap: 6px;
    min-width: 220px;
    font-family: var(--plot-mono, var(--mono));
    font-variant-numeric: tabular-nums;
    font-size: 14px;
    color: var(--color-text, var(--fg));
    /* Read over the lit graph: a halo of the ground behind each figure. */
    text-shadow:
      0 0 3px var(--color-bg, var(--bg)),
      0 0 6px var(--color-bg, var(--bg)),
      0 0 10px var(--color-bg, var(--bg));
  }

  .big {
    font-size: 15px;
    font-weight: 600;
  }

  .dot {
    margin-inline: 4px;
    color: var(--fg-dim);
  }

  .counts {
    display: inline-flex;
    gap: 14px;
  }

  .counts > span {
    display: inline-flex;
    align-items: center;
    gap: 5px;
  }

  .bad {
    color: var(--color-warning, #c98a00);
  }

  .good {
    color: var(--color-primary-ink);
  }

  .bytes {
    display: inline-flex;
    align-items: center;
    gap: 10px;
  }

  .ring {
    display: inline-flex;
  }

  .sr {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  @media (prefers-reduced-motion: reduce) {
    .round {
      transition: none;
    }
  }
</style>
