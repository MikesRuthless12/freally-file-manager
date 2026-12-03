<!--
  A past job's files, from the history: each with how it ended, its size
  and its checksum. Filter chips count each kind (All, Copied, Skipped,
  Failed), TeraCopy's way.
-->
<script lang="ts">
  import Icon from "./Icon.svelte";
  import { formatBytes, formatCount } from "../../format";
  import { t } from "../../i18n";
  import { historyItems } from "../../ipc";
  import { Newest } from "../../newest";
  import type { HistoryItemDto, HistoryJobDto } from "../../types";

  type Props = { row: HistoryJobDto };
  let { row }: Props = $props();

  type Filter = "all" | "ok" | "skipped" | "failed";
  let items = $state<HistoryItemDto[]>([]);
  let filter = $state<Filter>("all");
  let loading = $state(true);

  /** Shown at most; the counts above stay exact. */
  const SHOWN = 2000;

  // An earlier job's ask that answers late neither empties this one's files
  // nor ends its loading (Gemini's review, B-108).
  const asks = new Newest();
  $effect(() => {
    const id = row.rowId;
    const ticket = asks.ask();
    loading = true;
    void historyItems(id)
      .then((list) => {
        if (asks.isNewest(ticket)) items = list;
      })
      .catch(() => {
        if (asks.isNewest(ticket)) items = [];
      })
      .finally(() => {
        if (asks.isNewest(ticket)) loading = false;
      });
  });

  const kindOf = (i: HistoryItemDto): Filter => (i.status === "ok" ? "ok" : i.status === "skipped" ? "skipped" : "failed");
  const counts = $derived({
    all: items.length,
    ok: items.filter((i) => kindOf(i) === "ok").length,
    skipped: items.filter((i) => kindOf(i) === "skipped").length,
    failed: items.filter((i) => kindOf(i) === "failed").length,
  });
  const shown = $derived((filter === "all" ? items : items.filter((i) => kindOf(i) === filter)).slice(0, SHOWN));
  const CHIPS: [Filter, string][] = [
    ["all", "window-files-all"],
    ["ok", "window-files-copied"],
    ["skipped", "window-files-skipped"],
    ["failed", "window-files-failed"],
  ];
</script>

<div class="files" data-testid="history-files">
  <div class="chips" role="group" aria-label={t("window-files-filter")}>
    {#each CHIPS as [id, key] (id)}
      <button type="button" class="chip" aria-pressed={filter === id} onclick={() => (filter = id)}>
        {t(key)} <span class="n">{formatCount(counts[id])}</span>
      </button>
    {/each}
  </div>
  {#if loading}
    <p class="none">…</p>
  {:else if shown.length === 0}
    <p class="none">{t("window-files-none")}</p>
  {:else}
    <div class="list" role="list">
      {#each shown as item, n (`${item.src}|${n}`)}
        <div class="f" role="listitem" title={item.errorMsg ?? item.dst}>
          <span class="state {kindOf(item)}">
            <Icon name={kindOf(item) === "ok" ? "ok" : kindOf(item) === "skipped" ? "stopped" : "error"} size={14} />
          </span>
          <span class="p">{item.src}</span>
          <span class="size">{formatBytes(item.size)}</span>
          <span class="hash">{item.hashHex ? item.hashHex.slice(0, 12) : ""}</span>
        </div>
      {/each}
    </div>
    {#if (filter === "all" ? counts.all : counts[filter]) > SHOWN}
      <p class="none">{t("window-files-more", { shown: formatCount(SHOWN) })}</p>
    {/if}
  {/if}
</div>

<style>
  .files {
    display: flex;
    flex-direction: column;
    min-height: 0;
    padding: 8px 8px 0;
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    padding: 2px 6px 8px;
  }

  /* Filter chips are toggles: gray off, white under the pointer, green on. */
  .chip {
    padding: 4px 12px;
    border: 1px solid var(--color-border, var(--border));
    border-radius: 999px;
    background: var(--color-surface, var(--surface));
    color: var(--fg-dim);
    font: inherit;
    font-size: 12px;
  }
  .chip:hover:not(:disabled) {
    color: var(--color-text, var(--fg));
  }
  .chip[aria-pressed="true"],
  .chip[aria-pressed="true"]:hover:not(:disabled) {
    border-color: var(--color-primary);
    color: var(--color-primary-ink);
  }

  .n {
    font-variant-numeric: tabular-nums;
  }

  .list {
    overflow: auto;
    min-height: 0;
  }

  .f {
    display: grid;
    grid-template-columns: 22px minmax(0, 1fr) 80px 100px;
    align-items: center;
    gap: 8px;
    padding: 5px 8px;
    border-radius: 6px;
    font-size: 12px;
    content-visibility: auto;
    contain-intrinsic-size: 26px;
  }

  .f:nth-child(odd) {
    background: color-mix(in srgb, var(--color-text, var(--fg)) 3%, transparent);
  }

  .p {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .size,
  .hash {
    font-family: var(--plot-mono, var(--mono));
    font-size: 11.5px;
    text-align: end;
    color: var(--fg-dim);
  }

  .state.ok {
    color: var(--color-success, var(--ok));
  }
  .state.skipped {
    color: var(--fg-dim);
  }
  .state.failed {
    color: var(--color-error, var(--error));
  }

  .none {
    margin: 14px 8px;
    color: var(--fg-dim);
    font-size: 12px;
  }
</style>
