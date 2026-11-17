<!--
  The Status tab: the picked job in figures (a job in the queue live, a
  past one as it ended), or the whole app's when the new job is picked.
-->
<script lang="ts">
  import { formatBytes, formatEta, formatRate } from "../../format";
  import { t } from "../../i18n";
  import { globals } from "../../stores";
  import type { HistoryJobDto, JobDto } from "../../types";

  type Props = { job: JobDto | null; row: HistoryJobDto | null };
  let { job, row }: Props = $props();

  const when = (ms: number | null | undefined) => (ms ? new Date(ms).toLocaleString() : "—");
  const span = (from: number | null | undefined, to: number | null | undefined) => {
    if (!from) return "—";
    const s = Math.max(0, Math.round(((to ?? Date.now()) - from) / 1000));
    return `${Math.floor(s / 3600)}:${String(Math.floor((s % 3600) / 60)).padStart(2, "0")}:${String(s % 60).padStart(2, "0")}`;
  };

  const rows = $derived.by((): [string, string][] => {
    if (job)
      return [
        ["window-status-state", t(`state-${job.state}`)],
        ["window-status-started", when(job.startedAtMs)],
        ["window-status-elapsed", span(job.startedAtMs, job.finishedAtMs)],
        ["window-status-files", `${job.filesDone.toLocaleString()} / ${job.filesTotal.toLocaleString()}`],
        ["window-status-bytes", `${formatBytes(job.bytesDone)} / ${formatBytes(job.bytesTotal)}`],
        ["window-status-speed", job.rateBps > 0 ? formatRate(job.rateBps) : "—"],
        ["window-status-left", job.etaSeconds !== null ? formatEta(job.etaSeconds, t) : "—"],
        ["window-status-error", job.lastError ?? "—"],
      ];
    if (row)
      return [
        ["window-status-state", t(`history-status-${row.status}`)],
        ["window-status-started", when(row.startedAtMs)],
        ["window-status-finished", when(row.finishedAtMs)],
        ["window-status-elapsed", span(row.startedAtMs, row.finishedAtMs)],
        ["window-status-files", row.filesOk.toLocaleString()],
        ["window-status-failed", row.filesFailed.toLocaleString()],
        ["window-status-bytes", formatBytes(row.totalBytes)],
        ["window-status-hash", row.verifyAlgo ?? "—"],
      ];
    const g = $globals;
    return [
      ["window-status-running", String(g.activeJobs ?? 0)],
      ["window-status-bytes", formatBytes(g.bytesDone ?? 0)],
      ["window-status-speed", (g.rateBps ?? 0) > 0 ? formatRate(g.rateBps ?? 0) : "—"],
      ["window-status-errors", String(g.errors ?? 0)],
    ];
  });
</script>

<dl class="status" data-testid="status-tab">
  {#each rows as [key, value] (key)}
    <div class="cell">
      <dt>{t(key)}</dt>
      <dd>{value}</dd>
    </div>
  {/each}
</dl>

<style>
  .status {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(190px, 1fr));
    gap: 10px;
    margin: 0;
    padding: 14px 16px;
  }

  .cell {
    padding: 10px 12px;
    border: 1px solid var(--color-border, var(--border));
    border-radius: 10px;
    background: var(--color-surface, var(--surface));
  }

  dt {
    font-size: 11px;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--fg-dim);
  }

  dd {
    margin: 4px 0 0;
    font-family: var(--plot-mono, var(--mono));
    font-variant-numeric: tabular-nums;
    font-size: 14px;
    overflow-wrap: anywhere;
  }
</style>
