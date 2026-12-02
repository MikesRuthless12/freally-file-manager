<!--
  Phase 13d — collapsible live file-activity feed. Every file the
  engine touches appears as one row, with an icon reflecting its
  current phase (copying / done / error / folder) and an inline
  progress bar for the file that is actively mid-copy. Auto-scroll (a
  checkbox, on and remembered) keeps the row being copied in the middle
  of the list; a person's own scrolling pauses it for a moment
  (owner, 2026-11-17).

  Collapsible via the header caret so users who want a minimal UI
  can hide the feed entirely; the state survives a restart via
  localStorage (wired in `stores.ts::toggleActivity`).
-->
<script lang="ts">
  import CircularProgress from "./CircularProgress.svelte";
  import Icon from "../icons/Icon.svelte";
  import { i18nVersion, t } from "../i18n";
  import { activeRowIndex, followPaused, oncePerFrame, scrollTopToCentre } from "../follow";
  import {
    activityFollow,
    activityOpen,
    activitySort,
    setActivityFollow,
    clearActivity,
    globals,
    setActivitySort,
    sortedFileActivity,
    toggleActivity,
    type ActivitySortMode,
  } from "../stores";
  import { formatBytes, truncatePath } from "../format";

  /** In the job pane's File list tab: the list fills the tab. */
  let { fill = false }: { fill?: boolean } = $props();

  let rows = $derived($sortedFileActivity);

  // In the File list tab, TeraCopy's way (owner, 2026-11-17, "to look
  // like this"): which rows show. All of them, the files in flight, the
  // files copied, or the ones that failed or changed under the copy.
  type Show = "all" | "flight" | "done" | "failed";
  let show = $state<Show>("all");
  const shown = $derived(
    show === "all"
      ? rows
      : rows.filter((r) =>
          show === "flight"
            ? r.phase === "start" || r.phase === "progress"
            : show === "done"
              ? r.phase === "done"
              : r.phase === "error" || r.phase === "source-changed",
        ),
  );
  let open = $derived($activityOpen);
  let sortMode = $derived($activitySort);
  // Sort is only valid before a copy begins or after it ends.
  // While a job is actively running / paused / queued the dropdown
  // freezes so the row order can't churn mid-copy.
  let g = $derived($globals);
  let sortLocked = $derived(
    g.activeJobs + g.queuedJobs + g.pausedJobs > 0,
  );

  function onSortChange(e: Event) {
    const target = e.target as HTMLSelectElement;
    setActivitySort(target.value as ActivitySortMode);
  }

  // Auto-scroll: keep the row being copied in the middle of the list
  // (with nothing being copied, the list's end). The rows of a copy are
  // laid down up front, so following the newest row left the file being
  // copied out of sight (owner, 2026-11-17). A person's own scrolling
  // (wheel, a drag of the bar, keys) pauses following for a moment.
  let listEl: HTMLDivElement | null = $state(null);
  let scrolledByHandAt = 0;

  // ⛔ A VIRTUAL LIST: only the rows in view (and a margin) are drawn, at a
  // fixed height, spacers standing in for the rest (found 2026-11-17: every
  // row drawn, a run of copies left 218,533 nodes after 3,000 files and the
  // app leg's page at 7.5 GB, frozen). `e2e/memory-stream.spec.ts` holds it.
  const ROW = $derived(fill ? 30 : 24);
  const MARGIN = 12;
  let scrollTop = $state(0);
  let viewHeight = $state(0);
  // The window is drawn from the scroll position as the browser holds it:
  // never past the end of the list as it is now. A filter that shortened
  // the list left the last reported position past its end, the browser
  // clamping without a scroll event, and nothing was drawn until the list
  // was scrolled back up (Gemini's review, B-70).
  const top = $derived(Math.min(scrollTop, Math.max(0, shown.length * ROW - (viewHeight || 600))));
  const firstRow = $derived(Math.max(0, Math.floor(top / ROW) - MARGIN));
  const lastRow = $derived(Math.min(shown.length, Math.ceil((top + (viewHeight || 600)) / ROW) + MARGIN));

  // Another filter is another list: it starts at its top.
  let lastShow: Show = "all";
  $effect(() => {
    if (show === lastShow) return;
    lastShow = show;
    scrollTop = 0;
    if (listEl) listEl.scrollTop = 0;
  });
  const drawn = $derived(shown.slice(firstRow, lastRow));

  // On the next frame, so the scroll lands after the rows have rendered;
  // once per frame however many changes came, reading the newest rows.
  const follow = oncePerFrame(() => {
    const list = listEl;
    if (!list || !open || !$activityFollow) return;
    const idx = activeRowIndex(shown);
    if (idx < 0) {
      list.scrollTop = list.scrollHeight;
      return;
    }
    // Every row is ROW high: where a row is needs no drawn row to measure.
    list.scrollTop = scrollTopToCentre({ rowTop: idx * ROW, rowHeight: ROW, viewHeight: list.clientHeight });
  });

  $effect(() => {
    // Every change to the rows (a new row, a file's progress) reruns this.
    void shown;
    if (!open || !listEl || !$activityFollow) return;
    if (followPaused(scrolledByHandAt, Date.now())) return;
    follow();
  });

  // A person's own scrolling: the wheel, a drag of the bar, the keys.
  $effect(() => {
    const el = listEl;
    if (!el) return;
    const byHand = () => (scrolledByHandAt = Date.now());
    const kinds = ["wheel", "pointerdown", "keydown", "touchstart"] as const;
    for (const kind of kinds) el.addEventListener(kind, byHand, { passive: true });
    return () => {
      for (const kind of kinds) el.removeEventListener(kind, byHand);
    };
  });

  function ratioFor(r: (typeof rows)[number]): number {
    if (r.phase === "done" || r.phase === "source-changed") return 1;
    if (r.phase === "error") return 0;
    if (r.bytesTotal <= 0) return 0;
    const v = r.bytesDone / r.bytesTotal;
    return Math.max(0, Math.min(1, v));
  }

  function rowStatus(
    r: (typeof rows)[number],
  ): "running" | "succeeded" | "failed" | "pending" {
    if (r.phase === "done") return "succeeded";
    if (r.phase === "error") return "failed";
    if (r.phase === "progress" || r.phase === "start") return "running";
    return "pending";
  }
</script>

<section class="activity" class:collapsed={!open} class:fill>
  {#key $i18nVersion}
    <header aria-label={t("activity-title")}>
      <button
        class="toggle"
        type="button"
        onclick={toggleActivity}
        aria-expanded={open}
        aria-label={t("activity-title")}
      >
        <Icon name={open ? "chevron-down" : "chevron-up"} size={14} />
        <span class="title">{t("activity-title")}</span>
        <span class="count">{rows.length}</span>
      </button>
      {#if open}
        <label
          class="sort"
          class:locked={sortLocked}
          title={sortLocked ? t("activity-sort-locked") : ""}
        >
          <span>{t("drop-dialog-sort-label")}</span>
          <select
            value={sortMode}
            onchange={onSortChange}
            disabled={sortLocked}
          >
            <option value="insertion">{t("sort-custom")}</option>
            <option value="name-asc">{t("sort-name-asc-simple")}</option>
            <option value="name-desc">{t("sort-name-desc-simple")}</option>
            <option value="size-asc">{t("sort-size-asc-simple")}</option>
            <option value="size-desc">{t("sort-size-desc-simple")}</option>
          </select>
        </label>
      {/if}
      {#if open}
        <label class="follow" title={t("activity-follow-hint")}>
          <input
            type="checkbox"
            checked={$activityFollow}
            onchange={(e) => setActivityFollow(e.currentTarget.checked)}
          />
          <span>{t("activity-follow")}</span>
        </label>
      {/if}
      {#if open && fill}
        <label class="sort show">
          <span>{t("activity-show-label")}</span>
          <select value={show} onchange={(e) => (show = e.currentTarget.value as Show)} data-testid="activity-show">
            <option value="all">{t("activity-show-all")}</option>
            <option value="flight">{t("window-compact-in-flight")}</option>
            <option value="done">{t("window-files-done")}</option>
            <option value="failed">{t("window-files-failed")}</option>
          </select>
        </label>
      {/if}
      {#if open && rows.length > 0}
        <button
          class="clear"
          type="button"
          onclick={clearActivity}
          aria-label={t("activity-clear")}
          title={t("activity-clear")}
        >
          <Icon name="trash" size={12} />
        </button>
      {/if}
    </header>
  {/key}

  {#if open}
    <div
      class="rows"
      bind:this={listEl}
      bind:clientHeight={viewHeight}
      onscroll={(e) => (scrollTop = e.currentTarget.scrollTop)}
      role="list"
    >
      {#if rows.length === 0}
        <div class="empty">{#key $i18nVersion}{t("activity-empty")}{/key}</div>
      {:else}
        <div class="spacer" style:height={`${firstRow * ROW}px`} aria-hidden="true"></div>
        {#each drawn as r, at (r.key)}
          <div
            class="row"
            role="listitem"
            data-phase={r.phase}
            aria-setsize={shown.length}
            aria-posinset={firstRow + at + 1}
            style:height={`${ROW}px`}
          >
            <span class="ring" aria-hidden="true">
              {#if r.phase === "error"}
                <span class="glyph err"><Icon name="x" size={12} /></span>
              {:else if r.phase === "source-changed"}
                <span class="glyph warn"><Icon name="alert-triangle" size={12} /></span>
              {:else if r.phase === "dir" || r.isDir}
                <span class="glyph folder"><Icon name="folder" size={12} /></span>
              {:else}
                <CircularProgress
                  ratio={ratioFor(r)}
                  status={rowStatus(r)}
                  size={18}
                  stroke={2.5}
                  showLabel={false}
                />
              {/if}
            </span>
            <span class="paths">
              <span class="path src" title={r.dst ? `${r.src} → ${r.dst}` : r.src}>
                {fill ? r.src : truncatePath(r.src, 48)}
              </span>
              {#if r.dst && !fill}
                <span class="arrow" aria-hidden="true">→</span>
                <span class="path dst" title={r.dst}>
                  {truncatePath(r.dst, 48)}
                </span>
              {/if}
            </span>
            <span class="meta tabular">
              {#if r.phase === "error"}
                <span class="pct err" title={r.message ?? ""}>error</span>
              {:else if r.phase === "source-changed"}
                {#key $i18nVersion}
                  <span class="pct warn" title={r.message ?? ""}>
                    {t("job-source-changed")}
                  </span>
                {/key}
              {:else if r.phase === "dir"}
                <span class="pct muted">dir</span>
              {:else if r.phase === "done"}
                <span class="pct done" aria-label="done">
                  <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>
                </span>
                {#if r.bytesTotal > 0}
                  <span class="pct muted size-readout">
                    {#if fill}{formatBytes(r.bytesTotal)}{:else}{formatBytes(r.bytesTotal)} / {formatBytes(r.bytesTotal)}{/if}
                  </span>
                {/if}
              {:else if r.bytesTotal > 0}
                <span class="pct muted size-readout">
                  {formatBytes(r.bytesDone)} / {formatBytes(r.bytesTotal)}
                </span>
              {/if}
            </span>
          </div>
        {/each}
        <div class="spacer" style:height={`${(shown.length - lastRow) * ROW}px`} aria-hidden="true"></div>
      {/if}
    </div>
  {/if}
</section>

<style>
  .activity {
    display: flex;
    flex-direction: column;
    min-height: 0;
    background: var(--surface, #ffffff);
    border-top: 1px solid var(--border, rgba(128, 128, 128, 0.18));
  }

  .activity.collapsed {
    flex: 0 0 auto;
  }

  /* The File list tab: the whole tab, not a strip of it. */
  .activity.fill:not(.collapsed) {
    flex: 1 1 auto;
    max-height: none;
  }

  .activity:not(.collapsed) {
    flex: 0 0 30%;
    min-height: 120px;
    max-height: 50%;
  }

  header {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0 10px;
    height: 26px;
    background: var(--footer-bg, var(--surface-alt, rgba(0, 0, 0, 0.04)));
    border-bottom: 1px solid var(--border, rgba(128, 128, 128, 0.18));
    font-size: 11px;
    color: var(--fg-dim, #5f5f5f);
  }

  .toggle {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    background: transparent;
    border: 1px solid transparent;
    /* The fold, a toggle: folded gray; under the pointer white; open
       Freally green (17.5j). */
    color: var(--color-text-3);
    font: inherit;
    cursor: pointer;
    padding: 2px 6px;
    border-radius: 4px;
  }

  .toggle:hover {
    background: var(--hover, rgba(128, 128, 128, 0.14));
    color: var(--color-text);
  }

  .toggle[aria-expanded="true"],
  .toggle[aria-expanded="true"]:hover {
    color: var(--color-primary-ink);
  }

  .title {
    font-weight: 600;
    color: inherit;
    letter-spacing: 0.02em;
    text-transform: uppercase;
    font-size: 10.5px;
  }

  .count {
    padding: 0 6px;
    background: var(--border, rgba(128, 128, 128, 0.18));
    border-radius: 8px;
    font-variant-numeric: tabular-nums;
    min-width: 18px;
    text-align: center;
  }

  .sort {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: 10.5px;
    color: var(--fg-dim, #6a6a6a);
  }

  .follow {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: 10.5px;
    color: var(--fg-dim, #6a6a6a);
    cursor: pointer;
  }

  .sort select {
    font: inherit;
    font-size: 10.5px;
    padding: 1px 4px;
    background: var(--surface, #ffffff);
    color: var(--fg, #1f1f1f);
    border: 1px solid var(--border, rgba(128, 128, 128, 0.3));
    border-radius: 3px;
    cursor: pointer;
  }

  .sort select:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }

  .sort.locked {
    opacity: 0.85;
  }

  .clear {
    margin-left: auto;
    background: transparent;
    border: 1px solid transparent;
    color: inherit;
    cursor: pointer;
    padding: 2px 4px;
    border-radius: 4px;
    display: inline-flex;
    align-items: center;
  }

  .clear:hover {
    background: var(--hover, rgba(128, 128, 128, 0.14));
  }

  .rows {
    flex: 1;
    min-height: 0;
    overflow: auto;
    font-size: 11.5px;
    /* Rows changing ten times a second lay out only in here, never the
       window around them (2026-11-21: drawing the window during a copy
       of 10,000 small files cost the copy a third of a second). */
    contain: layout paint;
  }

  .empty {
    padding: 10px 12px;
    color: var(--fg-dim, #7a7a7a);
    font-style: italic;
    font-size: 11.5px;
  }

  .row {
    contain: layout style;
    display: grid;
    grid-template-columns: 22px 1fr minmax(140px, 220px);
    align-items: center;
    gap: 8px;
    padding: 0 10px;
    /* ⛔ Every row exactly ROW high (set on the row): the virtual list
       places rows by their index (box-sizing keeps the border inside it). */
    box-sizing: border-box;
    overflow: hidden;
    border-bottom: 1px solid var(--border, rgba(128, 128, 128, 0.07));
  }

  .spacer {
    flex: none;
  }

  /* Highlight every row that's currently in flight. A tree copy
     with concurrency=4 lights up four rows at once — each in its
     own active state with its own spinning ring. Completed /
     errored / folder-creation rows sit quietly behind. */
  .row[data-phase="progress"],
  .row[data-phase="start"] {
    background: var(--row-selected, rgba(79, 140, 255, 0.14));
    border-left: 3px solid var(--accent, #4f8cff);
    padding-left: 7px;
  }

  .row[data-phase="progress"] .path,
  .row[data-phase="start"] .path {
    color: var(--fg-strong, #1f1f1f);
    font-weight: 600;
  }

  .ring {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 18px;
    height: 18px;
  }

  .glyph {
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .glyph.err {
    color: var(--error, #c24141);
  }

  .glyph.warn {
    color: var(--warn, #c98a2b);
  }

  .glyph.folder {
    color: var(--fg-dim, #6a6a6a);
  }

  .paths {
    display: flex;
    align-items: center;
    gap: 5px;
    min-width: 0;
  }

  .path {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    color: var(--fg, #1f1f1f);
    max-width: 50%;
  }

  .path.dst {
    color: var(--fg-dim, #6a6a6a);
  }

  .arrow {
    flex-shrink: 0;
    color: var(--fg-dim, #8a8a8a);
  }

  .meta {
    display: flex;
    align-items: center;
    gap: 6px;
    justify-content: flex-end;
    font-variant-numeric: tabular-nums;
    font-size: 10.5px;
    color: var(--fg-dim, #6a6a6a);
  }

  /* Size readout sits next to the checkmark / ring so users always
     see `<bytes> / <total>` — completed rows included. Keeps a
     min-width so rows stay column-aligned even when the number
     formatting yanks the string length around. */
  .size-readout {
    min-width: 120px;
    text-align: right;
  }

  .pct {
    min-width: 56px;
    text-align: right;
    display: inline-flex;
    align-items: center;
    justify-content: flex-end;
  }

  .pct.done {
    color: var(--ok, #3faf6a);
    font-weight: 600;
  }

  .pct.err {
    color: var(--error, #c24141);
    font-weight: 600;
  }

  .pct.warn {
    color: var(--warn, #c98a2b);
    font-weight: 600;
  }

  .pct.muted {
    color: var(--fg-dim, #8a8a8a);
  }

  .tabular {
    font-variant-numeric: tabular-nums;
  }

  /* The File list tab: TeraCopy's airy list, a whole path to a row. */
  .fill header {
    height: 34px;
    font-size: 12px;
  }

  .fill .title,
  .fill .sort,
  .fill .follow,
  .fill .sort select {
    font-size: 12px;
  }

  .fill .show {
    margin-inline-start: auto;
  }

  .fill .rows {
    font-size: 13px;
  }

  .fill .row {
    grid-template-columns: 22px minmax(0, 1fr) auto;
    padding: 0 14px;
  }

  .fill .row[data-phase="progress"],
  .fill .row[data-phase="start"] {
    padding-left: 11px;
  }

  .fill .path {
    max-width: none;
  }

  .fill .meta {
    font-family: var(--plot-mono, var(--mono));
    font-size: 12px;
  }

  .fill .size-readout {
    min-width: 96px;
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
