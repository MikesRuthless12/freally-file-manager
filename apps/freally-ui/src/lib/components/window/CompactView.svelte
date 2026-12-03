<!--
  The compact view (owner, 2026-11-17: "it shows up to 4 file transfers
  happening in the small window with the circular small progressbars and
  no more, but when you expand the view, then it shows them all in the
  file list"): the window shrinks to the job in progress — where from,
  where to, how far, how fast — and at most four files in flight, each
  with its own ring. Expand brings the full window back, its File list
  showing every file.
-->
<script lang="ts">
  import CircularProgress from "../CircularProgress.svelte";
  import Icon from "./Icon.svelte";
  import { formatBytes, formatEta, formatRate, progressRatio, formatCount } from "../../format";
  import { t } from "../../i18n";
  import { cancelAll, pauseAll, resumeAll } from "../../ipc";
  import { orToast } from "../../or-toast";
  import { activityTally, conflictBatch, dropped, errorQueue, globals, jobs, pasteChooser } from "../../stores";
  import { unattended } from "../../job-extras";
  import { compactView, inFlight, middlePath } from "../../window-selection";
  import { jobRatio } from "../../job-progress";

  const job = $derived($jobs.find((j) => j.state === "running") ?? $jobs.find((j) => j.state === "paused") ?? null);
  const ratio = $derived(job ? jobRatio(job) : 0);
  // From the one shared pass over the file list: these were three scans of
  // every row on every flush (Gemini's review, O-10).
  const rings = $derived(inFlight($activityTally.inFlight));
  const done = $derived($activityTally.done);
  const failed = $derived($activityTally.failed);
  const name = (path: string) => path.split(/[\\/]/).filter(Boolean).at(-1) ?? path;

  async function expand() {
    compactView.set(false);
    await leaveCompact();
  }

  // A question a copy waits on (an error, collisions, the paste chooser, a
  // drop to place) brings the full window back: its prompt cannot fit in
  // 680 x 220 (Gemini's review, B-67). An unattended job's questions are
  // answered without being shown, so they do not count.
  const asking = $derived(
    $errorQueue.some((p) => !$unattended.has(p.jobId)) ||
      $conflictBatch.some((r) => !$unattended.has(r.jobId)) ||
      $pasteChooser !== null ||
      $dropped.length > 0,
  );
  $effect(() => {
    if (asking) orToast(expand());
  });
</script>

<script lang="ts" module>
  import { getCurrentWindow as win, LogicalSize as Size } from "@tauri-apps/api/window";
  import { compactView as compact } from "../../window-selection";

  let before: { width: number; height: number } | null = null;

  /** Shrink the window to the compact view. */
  export async function enterCompact(): Promise<void> {
    try {
      const w = win();
      const scale = await w.scaleFactor();
      const size = await w.innerSize();
      before = { width: size.width / scale, height: size.height / scale };
      await w.setMinSize(new Size(520, 190));
      await w.setSize(new Size(680, 220));
    } catch {
      // A browser (the tests): the view changes, the window stays.
    }
    compact.set(true);
  }

  /** Give the window its size back. */
  export async function leaveCompact(): Promise<void> {
    try {
      const w = win();
      await w.setMinSize(new Size(960, 420));
      await w.setSize(new Size(before?.width ?? 1120, before?.height ?? 640));
    } catch {
      // A browser (the tests).
    }
  }
</script>

<section class="compact" aria-label={t("window-compact")} data-testid="compact-view">
  <div class="row">
    <span class="verb"><Icon name={job?.kind === "move" ? "move" : "copy"} size={26} /></span>
    <div class="paths">
      <div class="p" title={job?.src}>{job ? middlePath(job.src, 60) : t("window-compact-idle")}</div>
      {#if job?.dst}<div class="p dim" title={job.dst}>{middlePath(job.dst, 60)}</div>{/if}
    </div>
    <div class="big">
      <div class="pct">{Math.round(ratio * 100)}%</div>
      <div class="mono">
        {job && job.rateBps > 0 ? formatRate(job.rateBps) : "—"}{job?.etaSeconds != null ? ` · ${formatEta(job.etaSeconds, t)}` : ""}
      </div>
    </div>
  </div>

  <div class="row">
    <div class="rings" role="list" aria-label={t("window-compact-in-flight")}>
      {#each rings as r (r.key)}
        <figure role="listitem" title={r.src}>
          <CircularProgress ratio={progressRatio(r.bytesDone, r.bytesTotal)} status="running" size={30} stroke={3} showLabel={false} />
          <figcaption>{name(r.src)}</figcaption>
        </figure>
      {/each}
      {#if rings.length === 0}<span class="dim">{t("window-compact-none")}</span>{/if}
    </div>
    <span class="grow"></span>
    <span class="counts">
      <span class="ok"><Icon name="ok" size={13} /> {formatCount(done)}</span>
      {#if failed > 0}<span class="bad"><Icon name="error" size={13} /> {formatCount(failed)}</span>{/if}
    </span>
  </div>

  <div class="row">
    {#if $globals.pausedJobs > 0}
      <button type="button" class="round" onclick={() => orToast(resumeAll())} aria-label={t("action-resume-all")} title={t("action-resume-all")}>
        <Icon name="running" size={15} />
      </button>
    {:else}
      <button type="button" class="round" onclick={() => orToast(pauseAll())} disabled={!job} aria-label={t("action-pause-all")} title={t("action-pause-all")}>
        <Icon name="pause" size={15} />
      </button>
    {/if}
    <button type="button" class="round" onclick={() => orToast(cancelAll())} disabled={!job} aria-label={t("action-cancel-all")} title={t("action-cancel-all")}>
      <Icon name="stop" size={15} />
    </button>
    <span class="grow"></span>
    <span class="mono">{job ? `${formatBytes(job.bytesDone)} / ${formatBytes(job.bytesTotal)}` : ""}</span>
    <button type="button" class="round plain" onclick={() => orToast(expand())} aria-label={t("window-compact-expand")} title={t("window-compact-expand")} data-testid="compact-expand">
      <Icon name="expand" size={15} />
    </button>
  </div>
</section>

<style>
  .compact {
    flex: 1;
    display: grid;
    align-content: center;
    gap: 10px;
    padding: 12px 16px;
    background: var(--color-bg, var(--bg));
  }

  .row {
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 0;
  }

  .verb {
    color: var(--fg-dim);
  }

  .paths {
    flex: 1;
    min-width: 0;
  }

  .p {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .dim {
    color: var(--fg-dim);
    font-size: 12px;
  }

  .big {
    text-align: end;
  }

  .pct {
    font-size: 22px;
    font-weight: 700;
    font-family: var(--plot-mono, var(--mono));
  }

  .mono {
    font-family: var(--plot-mono, var(--mono));
    font-variant-numeric: tabular-nums;
    font-size: 11.5px;
    color: var(--fg-dim);
  }

  .rings {
    display: flex;
    gap: 10px;
    min-width: 0;
  }

  figure {
    margin: 0;
    width: 64px;
    display: grid;
    justify-items: center;
    gap: 3px;
  }

  figcaption {
    max-width: 64px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 10px;
    color: var(--fg-dim);
  }

  .grow {
    flex: 1;
  }

  .counts {
    display: flex;
    gap: 10px;
    font-size: 12px;
  }

  .counts span {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }

  .ok {
    color: var(--color-success, var(--ok));
  }

  .bad {
    color: var(--color-error, var(--error));
  }

  .round {
    display: grid;
    place-items: center;
    width: 34px;
    height: 34px;
    padding: 0;
    border: 1.5px solid var(--color-primary);
    border-radius: 50%;
    background: transparent;
    color: var(--color-primary-ink);
  }

  .round.plain {
    border-color: var(--color-border, var(--border));
    color: var(--fg-dim);
  }

  .round:disabled {
    opacity: 0.4;
  }
</style>
