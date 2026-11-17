<!--
  The main window's left column, TeraCopy's way and Freally's look (owner,
  2026-11-17): the new job on top, then the jobs in the queue (the job
  rows, drawn as cards in this narrow column), then the past jobs from the
  history, newest first. Click one to see it in the job pane; restart or
  remove each; clear them all.
-->
<script lang="ts">
  import { onMount } from "svelte";

  import HistoryCard from "./HistoryCard.svelte";
  import Icon from "./Icon.svelte";
  import JobList from "../JobList.svelte";
  import JobListTabs from "../JobListTabs.svelte";
  import { askConfirm } from "../../ask";
  import { formatCount } from "../../format";
  import { t } from "../../i18n";
  import { historyClearAll, historyDelete, historyRerun, historySearch } from "../../ipc";
  import { jobs, pushToast } from "../../stores";
  import { newChosen, selection } from "../../window-selection";
  import type { HistoryJobDto, JobDto } from "../../types";

  type Props = {
    onContextMenu: (e: MouseEvent, job: JobDto) => void;
    onOpenDetails: (job: JobDto) => void;
  };
  let { onContextMenu, onOpenDetails }: Props = $props();

  let past = $state<HistoryJobDto[]>([]);

  async function load() {
    try {
      // The queue shows the jobs still running; the history, the rest.
      past = (await historySearch({ limit: 300 })).filter((r) => r.status !== "running");
    } catch {
      past = [];
    }
  }

  onMount(load);

  // A job that ends joins the history: read it again then.
  let ended = -1;
  $effect(() => {
    const now = $jobs.filter((j) => j.state === "succeeded" || j.state === "failed" || j.state === "cancelled").length;
    if (now !== ended) {
      ended = now;
      void load();
    }
  });

  async function restart(row: HistoryJobDto) {
    try {
      await historyRerun(row.rowId);
      pushToast("success", t("window-restarted"));
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  async function remove(row: HistoryJobDto) {
    try {
      await historyDelete(row.rowId);
      if ($selection.kind === "history" && $selection.row.rowId === row.rowId) selection.set({ kind: "new" });
      await load();
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  async function clearAll() {
    if (!(await askConfirm(t("window-clear-history-confirm")))) return;
    try {
      await historyClearAll();
      if ($selection.kind === "history") selection.set({ kind: "new" });
      await load();
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  const count = $derived($jobs.length + past.length);
</script>

<!-- Named as its head reads ("Jobs: 12"), never "History": the History
     drawer is that (found 2026-11-17, two landmarks of one name). -->
<aside class="rail" aria-label={t("window-jobs-count", { count: formatCount(count) })} data-testid="history-rail">
  <div class="head">
    <h2>{t("window-jobs-count", { count: formatCount(count) })}</h2>
    <button
      type="button"
      class="new"
      class:on={$selection.kind === "new"}
      onclick={() => {
        selection.set({ kind: "new" });
        newChosen.set(true);
      }}
      title={t("window-new-job")}
      aria-label={t("window-new-job")}
      data-testid="rail-new-job"
    >
      <Icon name="plus" size={15} />
    </button>
  </div>

  <div class="scroll">
    <JobListTabs />
    {#if $jobs.length > 0}
      <h3 class="section" data-testid="rail-running">{t("window-running")}</h3>
    {/if}
    <div class="live">
      <JobList
        selectedId={$selection.kind === "job" ? $selection.id : null}
        onSelect={(id) => selection.set({ kind: "job", id })}
        {onContextMenu}
        {onOpenDetails}
        embedded
      />
    </div>
    {#if past.length > 0}
      <h3 class="section" data-testid="rail-history">{t("history-title")}</h3>
    {/if}
    <div class="past">
      {#each past as row (row.rowId)}
        <HistoryCard
          {row}
          selected={$selection.kind === "history" && $selection.row.rowId === row.rowId}
          onOpen={() => selection.set({ kind: "history", row })}
          onRestart={() => restart(row)}
          onRemove={() => remove(row)}
        />
      {/each}
      {#if past.length === 0 && $jobs.length === 0}
        <p class="empty">{t("history-empty")}</p>
      {/if}
    </div>
  </div>

  <div class="foot">
    <button type="button" class="clear" onclick={clearAll} disabled={past.length === 0} data-testid="rail-clear-history">
      {t("window-clear-history")}
    </button>
  </div>
</aside>

<style>
  .rail {
    display: grid;
    grid-template-rows: auto 1fr auto;
    min-height: 0;
    min-width: 0;
    border-inline-end: 1px solid var(--color-border, var(--border));
    background: var(--color-bg-dim, var(--bg));
  }

  .head {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 10px 6px 14px;
  }

  h2 {
    margin: 0;
    flex: 1;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--fg-dim);
  }

  /* TeraCopy's bands: Running, then History. */
  .section {
    margin: 4px -8px 0;
    padding: 6px 14px;
    background: color-mix(in srgb, var(--fg-dim) 12%, transparent);
    color: var(--fg-dim);
    font-size: 12.5px;
    font-weight: 600;
  }

  .new {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    padding: 0;
    border: 1px solid var(--color-border, var(--border));
    border-radius: 7px;
    background: var(--color-surface, var(--surface));
    color: var(--fg-dim);
  }

  .new:hover:not(:disabled) {
    color: var(--color-text, var(--fg));
  }

  .new.on,
  .new.on:hover:not(:disabled) {
    color: var(--color-primary-ink);
    border-color: var(--color-primary);
  }

  .scroll {
    min-height: 0;
    overflow: auto;
    padding: 4px 8px 8px;
    display: grid;
    gap: 6px;
    align-content: start;
  }

  .live,
  .past {
    display: grid;
    gap: 6px;
  }

  .empty {
    margin: 16px 6px;
    color: var(--fg-dim);
    font-size: 12px;
    text-align: center;
  }

  .foot {
    padding: 8px;
    border-top: 1px solid var(--color-border, var(--border));
  }

  .clear {
    padding: 5px 12px;
    border: 1px solid var(--color-border, var(--border));
    border-radius: 7px;
    background: transparent;
    color: var(--color-text, var(--fg));
    font: inherit;
    font-size: 12px;
  }

  .clear:disabled {
    opacity: 0.5;
  }
</style>
