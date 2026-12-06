<!--
  One past job in the history column: what it was (copy, move, verify…),
  when, how it ended, from where to where, how many files and how much.
  Click opens it in the job pane; Restart runs it again; Remove takes it
  out of the history (owner, 2026-11-17: "you can click and restart each
  one"; "you can clear the history and remove each one, one at a time").
  Restart and Remove are buttons of their own beside the card's, so a
  keyboard and a screen reader reach each.
-->
<script lang="ts">
  import Icon from "./Icon.svelte";
  import { formatBytes, formatCount } from "../../format";
  import { locale, t } from "../../i18n";
  import { middlePath } from "../../window-selection";
  import type { HistoryJobDto } from "../../types";

  type Props = {
    row: HistoryJobDto;
    selected: boolean;
    onOpen: () => void;
    onRestart: () => void;
    onRemove: () => void;
  };
  let { row, selected, onOpen, onRestart, onRemove }: Props = $props();

  const verb = $derived(row.kind === "move" ? "move" : row.kind === "verify" ? "verify" : row.kind === "test" ? "test" : "copy");
  const ended = $derived(
    row.status === "succeeded"
      ? row.filesFailed > 0
        ? "warn"
        : "ok"
      : row.status === "failed"
        ? "error"
        : row.status === "cancelled"
          ? "stopped"
          : // A copy a crash cut short (the owner's choice, 2026-12-05):
            // re-running it finishes it.
            row.status === "interrupted"
            ? "warn"
            : "running",
  );
  const when = $derived(
    new Date(row.startedAtMs).toLocaleString($locale.code || undefined, {
      month: "short",
      day: "numeric",
      hour: "2-digit",
      minute: "2-digit",
    }),
  );
  const files = $derived(row.filesOk + row.filesFailed);
</script>

<div class="card" class:selected data-testid="history-card" data-row={row.rowId}>
  <button type="button" class="open" onclick={onOpen} aria-current={selected ? "true" : undefined}>
    <span class="top">
      <span class="verb"><Icon name={verb} size={15} /></span>
      <span class="when">{when}</span>
      <span class="ended {ended}"><Icon name={ended} size={15} label={t(`history-status-${row.status}`)} /></span>
    </span>
    <span class="line">
      <span class="path" title={row.srcRoot}>{middlePath(row.srcRoot)}</span>
      <span class="num">{formatCount(files)}</span>
    </span>
    <span class="line dim">
      <span class="path" title={row.dstRoot}>{middlePath(row.dstRoot)}</span>
      <span class="num">{formatBytes(row.totalBytes)}</span>
    </span>
  </button>
  <span class="tools">
    <button type="button" class="tool" onclick={onRestart} title={t("history-rerun")} aria-label={t("history-rerun")}>
      <Icon name="restart" size={14} />
    </button>
    <button type="button" class="tool" onclick={onRemove} title={t("history-remove")} aria-label={t("history-remove")}>
      <Icon name="remove" size={14} />
    </button>
  </span>
</div>

<style>
  .card {
    position: relative;
    border: 1px solid var(--color-border, var(--border));
    border-radius: 10px;
    background: var(--color-surface, var(--surface));
    transition: border-color 150ms ease, box-shadow 150ms ease;
  }

  .card:hover {
    border-color: color-mix(in srgb, var(--color-primary) 45%, var(--color-border, var(--border)));
  }

  .card.selected {
    border-color: var(--color-primary);
    box-shadow: inset 3px 0 0 var(--color-primary);
  }

  .open {
    display: grid;
    gap: 3px;
    width: 100%;
    padding: 8px 10px 8px 12px;
    background: transparent;
    border: 0;
    border-radius: inherit;
    color: var(--color-text, var(--fg));
    font: inherit;
    text-align: start;
  }

  .top {
    display: flex;
    align-items: center;
    gap: 7px;
    font-size: 12px;
    padding-inline-end: 44px;
  }

  .verb {
    color: var(--fg-dim);
  }

  .when {
    flex: 1;
    color: var(--fg-dim);
  }

  .ended.ok {
    color: var(--color-success, var(--ok));
  }
  .ended.warn {
    color: var(--color-warning, var(--warn));
  }
  .ended.error {
    color: var(--color-error, var(--error));
  }
  .ended.stopped {
    color: var(--fg-dim);
  }
  .ended.running {
    color: var(--color-primary-ink);
  }

  .line {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    font-size: 12px;
  }

  .line.dim {
    color: var(--fg-dim);
  }

  .path {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .num {
    flex: none;
    font-family: var(--plot-mono, var(--mono));
    font-variant-numeric: tabular-nums;
    font-size: 11.5px;
  }

  .tools {
    position: absolute;
    top: 5px;
    inset-inline-end: 5px;
    display: flex;
    gap: 2px;
    opacity: 0;
    transition: opacity 120ms ease;
  }

  .card:hover .tools,
  .card:focus-within .tools,
  .card.selected .tools {
    opacity: 1;
  }

  .tool {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    padding: 0;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--fg-dim);
  }

  .tool:hover {
    background: color-mix(in srgb, var(--color-text, var(--fg)) 10%, transparent);
    color: var(--color-text, var(--fg));
  }

  @media (prefers-reduced-motion: reduce) {
    .card,
    .tools {
      transition: none;
    }
  }
</style>
