<!--
  The main window's job pane (owner, 2026-11-17: TeraCopy's kind of
  window, "on par or better"): what the history column has picked (the
  new job, a job in the queue, a past job) with its source and target,
  its progress, the actions (Copy…, Move…, Test, Verify, Restart) and the
  tabs File list, Target, Options, Status and Log.
-->
<script lang="ts">
  import CircularProgress from "../CircularProgress.svelte";
  import FileActivityList from "../FileActivityList.svelte";
  import EmptyState from "../EmptyState.svelte";
  import Icon from "./Icon.svelte";
  import TargetTab from "./TargetTab.svelte";
  import OptionsTab from "./OptionsTab.svelte";
  import StatusTab from "./StatusTab.svelte";
  import LogTab from "./LogTab.svelte";
  import HistoryFiles from "./HistoryFiles.svelte";
  import RunningHead from "./RunningHead.svelte";
  import { formatBytes, formatCount } from "../../format";
  import { jobRatio } from "../../job-progress";
  import { copiedTo } from "../../job-extras";
  import { t } from "../../i18n";
  import { historyRerun, pickFiles, reauditRun, startCopy, startMove } from "../../ipc";
  import { chain, fileActivity, jobs, openHashInspector, openReauditResult, pushToast, setDropped } from "../../stores";
  import { chainRestore } from "../../chain";
  import { jobOptions, newTarget, selection } from "../../window-selection";

  type Tab = "files" | "target" | "options" | "status" | "log";
  const TABS: [Tab, string][] = [
    ["files", "window-tab-files"],
    ["target", "window-tab-target"],
    ["options", "window-tab-options"],
    ["status", "window-tab-status"],
    ["log", "window-tab-log"],
  ];
  let tab = $state<Tab>("files");
  let tabEls: HTMLButtonElement[] = [];

  // A job that starts copying is the one shown, at once (owner,
  // 2026-11-17: "this part should switch as soon as the copying starts").
  const started = new Set<number>();
  $effect(() => {
    for (const j of $jobs) {
      if (j.state === "running" && !started.has(j.id)) {
        started.add(j.id);
        selection.set({ kind: "job", id: j.id });
      }
    }
  });

  const job = $derived($selection.kind === "job" ? ($jobs.find((j) => j.id === ($selection as { id: number }).id) ?? null) : null);
  const row = $derived($selection.kind === "history" ? $selection.row : null);

  const source = $derived(job?.src ?? row?.srcRoot ?? "");
  const target = $derived(job?.dst ?? row?.dstRoot ?? $newTarget);
  const ratio = $derived(
    job ? jobRatio(job) : row ? (row.status === "succeeded" ? 1 : 0) : 0,
  );
  const percent = $derived(Math.round(ratio * 100));
  const filesLine = $derived(
    job
      ? `${formatCount(job.filesDone)} / ${formatCount(job.filesTotal)} · ${formatBytes(job.bytesDone)} / ${formatBytes(job.bytesTotal)}`
      : row
        ? `${formatCount(row.filesOk + row.filesFailed)} · ${formatBytes(row.totalBytes)}`
        : "",
  );
  const status = $derived(job?.state ?? row?.status ?? "pending");
  // While the job runs (or waits its turn, or is paused), its live head
  // takes the place of the source, the target and the actions (owner,
  // 2026-11-17: "this part should switch as soon as the copying starts").
  const live = $derived(job !== null && (job.state === "running" || job.state === "paused" || job.state === "pending"));

  async function copyOrMove(move: boolean) {
    try {
      const files = await pickFiles();
      if (files.length === 0) return;
      if ($newTarget) {
        await (move ? startMove(files, $newTarget, $jobOptions) : startCopy(files, $newTarget, $jobOptions));
      } else {
        // No target picked yet: the drop sheet asks where.
        setDropped(files);
      }
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  function test() {
    openHashInspector(target && source ? [copiedTo(source, target)] : []);
  }

  async function verify() {
    if (!source || !target) return;
    try {
      openReauditResult(await reauditRun(source, copiedTo(source, target), "blake3"));
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  async function restart() {
    if (!row) return;
    try {
      await historyRerun(row.rowId);
      pushToast("success", t("window-restarted"));
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  /** Arrow keys move along the tabs (the skill's keyboard rule). */
  function tabKeys(e: KeyboardEvent, i: number) {
    const step = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : 0;
    if (!step) return;
    e.preventDefault();
    const next = (i + step + TABS.length) % TABS.length;
    tab = TABS[next][0];
    tabEls[next]?.focus();
  }
</script>

<section class="pane" aria-label={t("window-job")} data-testid="job-pane">
  <!-- Roadmap 17.5aj: a copy from the chain, expanded here; Back puts its
       small panel in its place in the chain again. -->
  {#if job && $chain.expanded.includes(job.id)}
    <div class="chained" role="status">
      <span>{t("chain-in-window")}</span>
      <button
        type="button"
        class="act"
        onclick={() => chainRestore(job.id).catch((e) => pushToast("error", e instanceof Error ? e.message : String(e)))}
        data-testid="chain-restore"
      >
        <Icon name="compact" /> {t("chain-restore")}
      </button>
    </div>
  {/if}
  {#if live && job}
    <RunningHead {job} />
  {:else}
  <div class="route">
    <div class="places">
      <div class="place">
        <span class="tag">{t("window-source")}</span>
        <div class="path" title={source}>
          <span class="text">{source || t("window-no-files")}</span>
        </div>
      </div>
      <div class="place">
        <span class="tag">{t("window-target")}</span>
        <button type="button" class="path pick" title={target} onclick={() => (tab = "target")}>
          <span class="text">{target || t("window-no-target")}</span>
        </button>
      </div>
    </div>
    <div class="totals" class:none={!job && !row}>
      <div class="ring">
        <!-- No ring with nothing to show: hidden, a waiting ring still spun
             forever, and every copy on the PC paid for it (2026-11-21). -->
        {#if job || row}
          <CircularProgress {ratio} status={status as never} size={72} stroke={6} showLabel={false} />
        {/if}
        <span class="pct">{percent}%</span>
      </div>
      {#if filesLine}<span class="mono">{filesLine}</span>{/if}
    </div>
  </div>

  <div class="actions" role="toolbar" aria-label={t("window-actions")}>
    <button type="button" class="act primary" onclick={() => copyOrMove(false)} data-testid="pane-copy">
      <Icon name="copy" /> {t("window-copy")}
    </button>
    <button type="button" class="act" onclick={() => copyOrMove(true)} data-testid="pane-move">
      <Icon name="move" /> {t("window-move")}
    </button>
    <button type="button" class="act" onclick={test} data-testid="pane-test"><Icon name="test" /> {t("window-test")}</button>
    <button type="button" class="act" onclick={verify} disabled={!source || !target || job !== null} data-testid="pane-verify">
      <Icon name="verify" /> {t("window-verify")}
    </button>
    {#if row}
      <button type="button" class="act" onclick={restart} data-testid="pane-restart">
        <Icon name="restart" /> {t("history-rerun")}
      </button>
    {/if}
  </div>
  {/if}

  <div class="tabs" role="tablist" aria-label={t("window-tabs")}>
    {#each TABS as [id, key], i (id)}
      <button
        type="button"
        role="tab"
        id={`tab-${id}`}
        class="tab"
        aria-selected={tab === id}
        aria-controls={`panel-${id}`}
        tabindex={tab === id ? 0 : -1}
        bind:this={tabEls[i]}
        onclick={() => (tab = id)}
        onkeydown={(e) => tabKeys(e, i)}
      >
        {t(key)}
      </button>
    {/each}
  </div>

  <div class="panel" role="tabpanel" id={`panel-${tab}`} aria-labelledby={`tab-${tab}`}>
    {#if tab === "files"}
      {#if row}
        <HistoryFiles {row} />
      {:else if $fileActivity.length === 0 && $jobs.length === 0}
        <EmptyState />
      {:else}
        <FileActivityList fill />
      {/if}
    {:else if tab === "target"}
      <TargetTab />
    {:else if tab === "options"}
      <OptionsTab />
    {:else if tab === "status"}
      <StatusTab {job} {row} />
    {:else}
      <LogTab {job} {row} />
    {/if}
  </div>
</section>

<style>
  .pane {
    position: relative;
    display: grid;
    grid-template-rows: auto auto auto 1fr;
    min-height: 0;
    min-width: 0;
    background: var(--color-bg, var(--bg));
  }

  /* Out of the pane's rows, so the head and tabs keep their places. */
  .chained {
    position: absolute;
    top: 8px;
    inset-inline-end: 12px;
    z-index: 2;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 4px 4px 4px 10px;
    border: 1px solid var(--color-border, var(--border));
    border-radius: 8px;
    background: var(--color-surface, var(--surface));
    font-size: 12px;
  }

  .route {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 14px;
    padding: 14px 16px 10px;
  }

  .places {
    display: grid;
    gap: 8px;
    align-content: center;
  }

  .place {
    display: grid;
    grid-template-columns: 70px minmax(0, 1fr);
    align-items: center;
    gap: 10px;
  }

  .tag {
    font-size: 11px;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--fg-dim);
    text-align: end;
  }

  .path {
    display: flex;
    min-width: 0;
    padding: 7px 10px;
    border: 1px solid var(--color-border, var(--border));
    border-radius: 8px;
    background: var(--color-surface, var(--surface));
    color: var(--color-text, var(--fg));
    font: inherit;
    text-align: start;
  }

  .path.pick:hover {
    border-color: var(--color-primary);
  }

  .text {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .totals {
    display: grid;
    justify-items: end;
    align-content: center;
    gap: 4px;
  }

  .totals.none {
    visibility: hidden;
  }

  .ring {
    position: relative;
    width: 72px;
    height: 72px;
  }

  .pct {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    font-family: var(--plot-mono, var(--mono));
    font-size: 15px;
    font-weight: 700;
    color: var(--fg-strong, var(--fg));
  }

  .mono {
    font-family: var(--plot-mono, var(--mono));
    font-variant-numeric: tabular-nums;
    font-size: 11.5px;
    color: var(--fg-dim);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    padding: 0 16px 12px;
  }

  .act {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    padding: 7px 14px;
    border: 1px solid var(--color-border, var(--border));
    border-radius: 8px;
    background: var(--color-surface, var(--surface));
    color: var(--color-text, var(--fg));
    font: inherit;
    transition: border-color 150ms ease, background-color 150ms ease;
  }

  .act:hover:not(:disabled) {
    border-color: var(--color-primary);
  }

  .act.primary {
    background: var(--color-primary);
    border-color: var(--color-primary);
    color: var(--color-on-primary);
    font-weight: 600;
  }

  .act.primary:hover:not(:disabled) {
    background: var(--color-primary-hot, var(--color-primary));
  }

  .act:disabled {
    opacity: 0.45;
  }

  .tabs {
    display: flex;
    gap: 2px;
    padding: 0 12px;
    border-bottom: 1px solid var(--color-border, var(--border));
  }

  .tab {
    padding: 9px 14px;
    border: 0;
    border-bottom: 2px solid transparent;
    background: transparent;
    color: var(--fg-dim);
    font: inherit;
  }

  .tab:hover {
    color: var(--color-text, var(--fg));
  }

  .tab[aria-selected="true"] {
    border-bottom-color: var(--color-primary);
    color: var(--color-primary-ink);
    font-weight: 600;
  }

  .panel {
    display: flex;
    flex-direction: column;
    min-height: 0;
    overflow: auto;
  }

  @media (prefers-reduced-motion: reduce) {
    .act {
      transition: none;
    }
  }
</style>
