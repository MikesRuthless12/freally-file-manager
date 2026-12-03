<!--
  The Log tab: what went wrong, file by file — a job in the queue's from
  the error log (read again every few seconds while it runs), a past
  job's from its history.
-->
<script lang="ts">
  import { t } from "../../i18n";
  import { errorLog, historyItems } from "../../ipc";
  import { Newest } from "../../newest";
  import type { HistoryJobDto, JobDto } from "../../types";

  type Props = { job: JobDto | null; row: HistoryJobDto | null };
  let { job, row }: Props = $props();

  type Line = { at: number; file: string; message: string };
  let lines = $state<Line[]>([]);

  // What the reads depend on, as plain values: the job object is a new one
  // on every progress tick, and the effect that read it tore its poll down,
  // set it up again and asked for the log about ten times a second through
  // a whole copy (Gemini's review, O-11).
  const jobId = $derived(job?.id ?? null);
  const rowId = $derived(row?.rowId ?? null);
  const live = $derived(job !== null && (job.state === "running" || job.state === "paused"));

  // Only the newest read's answer is shown.
  const reads = new Newest();

  async function read(forJob: number | null, forRow: number | null) {
    const ticket = reads.ask();
    let next: Line[];
    try {
      if (forRow !== null) {
        next = (await historyItems(forRow))
          .filter((i) => i.status !== "ok" && i.status !== "skipped")
          .map((i) => ({ at: i.timestampMs, file: i.src, message: i.errorMsg ?? i.errorCode ?? i.status }));
      } else {
        next = (await errorLog())
          .filter((e) => forJob === null || e.jobId === forJob)
          .map((e) => ({ at: e.timestampMs, file: e.src, message: e.message }));
      }
    } catch {
      next = [];
    }
    if (reads.isNewest(ticket)) lines = next;
  }

  $effect(() => {
    const [forJob, forRow, polling] = [jobId, rowId, live];
    void read(forJob, forRow);
    if (!polling) return;
    const timer = setInterval(() => void read(forJob, forRow), 3000);
    return () => clearInterval(timer);
  });
</script>

<div class="log" data-testid="log-tab">
  {#if lines.length === 0}
    <p class="none">{t("window-log-none")}</p>
  {:else}
    <ol>
      {#each lines as line, n (`${line.at}|${n}`)}
        <li>
          <time>{new Date(line.at).toLocaleTimeString()}</time>
          <span class="file" title={line.file}>{line.file}</span>
          <span class="msg">{line.message}</span>
        </li>
      {/each}
    </ol>
  {/if}
</div>

<style>
  .log {
    padding: 10px 14px;
  }

  ol {
    margin: 0;
    padding: 0;
    list-style: none;
    display: grid;
    gap: 2px;
  }

  li {
    display: grid;
    grid-template-columns: 80px minmax(0, 1fr) minmax(0, 1.2fr);
    gap: 10px;
    padding: 5px 6px;
    border-radius: 6px;
    font-size: 12px;
  }

  li:nth-child(odd) {
    background: color-mix(in srgb, var(--color-text, var(--fg)) 3%, transparent);
  }

  time {
    font-family: var(--plot-mono, var(--mono));
    color: var(--fg-dim);
  }

  .file {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .msg {
    color: var(--color-error, var(--error));
  }

  .none {
    margin: 8px 2px;
    color: var(--fg-dim);
    font-size: 12px;
  }
</style>
