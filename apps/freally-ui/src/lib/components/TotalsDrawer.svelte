<!--
  Phase 10 — Totals drawer.

  Lives behind the Footer's "Totals" button. Fetches lifetime
  aggregates via `history_totals` + a 30-day daily series via
  `history_daily`, then renders:

  - Four big-number cards: bytes, files, jobs, avg throughput.
  - The last 30 days on the fleet's display (`TotalsChart`, the plot
    kit's pen): a lit bar for each day that copied, a quiet day none.
  - The by-kind breakdown on the fleet's display (`KindsChart`): one
    lit run for each kind, as long as its share of everything copied.
  - A "time saved" estimate card. Applies a conservative per-OS
    speedup constant (baked in here; Phase 13 benchmarks can tune
    the ratio from measurement).
  - A "Reset statistics" action gated behind a confirm prompt.

  The component deliberately avoids Chart.js / svelte-chart — a
  30-point series on a single SVG path is cheaper than pulling a
  dependency that Phase 18 packaging will later fight to trim.
-->
<script lang="ts">
  import { panelIn, panelOut } from "../fx/transitions";
  import Icon from "../icons/Icon.svelte";
  import KindsChart from "./KindsChart.svelte";
  import TotalsChart from "./TotalsChart.svelte";
  import { escapeToClose } from "../a11y";
  import { i18nVersion, t } from "../i18n";
  import { formatBytes, formatCount } from "../format";
  import {
    historyClearAll,
    historyDaily,
    historyTotals,
  } from "../ipc";
  import {
    closeTotalsDrawer,
    pushToast,
    totalsDrawerOpen,
  } from "../stores";
  import type { DayTotalDto, TotalsDto } from "../types";

  const DAY_MS = 86_400_000;
  const SPARK_DAYS = 30;
  // Conservative per-OS speedup constants. Phase 13's head-to-head
  // benchmarks will dial these in with measured data; for now the
  // numbers are intentionally cautious so the "time saved" label
  // never over-promises.
  const SPEEDUP_BY_OS: Record<string, number> = {
    windows: 1.4,
    macos: 1.05,
    linux: 1.15,
    default: 1.15,
  };

  let totals = $state<TotalsDto | null>(null);
  let daily = $state<DayTotalDto[]>([]);
  let busy = $state(false);
  let loadError = $state<string | null>(null);
  let confirmingReset = $state(false);
  let osHint = $state<string>("default");

  $effect(() => {
    if ($totalsDrawerOpen) {
      void refresh();
      void detectOs();
    }
  });

  async function detectOs() {
    try {
      // Tauri's `@tauri-apps/plugin-os` would be cleaner, but the
      // user-agent heuristic is dependency-free and accurate
      // enough for a cosmetic speedup estimate.
      const ua = navigator.userAgent.toLowerCase();
      if (ua.includes("windows")) osHint = "windows";
      else if (ua.includes("mac")) osHint = "macos";
      else if (ua.includes("linux")) osHint = "linux";
      else osHint = "default";
    } catch {
      osHint = "default";
    }
  }

  async function refresh() {
    busy = true;
    loadError = null;
    try {
      const sinceMs =
        Math.floor(Date.now() / DAY_MS) * DAY_MS - (SPARK_DAYS - 1) * DAY_MS;
      const [t, d] = await Promise.all([
        historyTotals(undefined),
        historyDaily(sinceMs),
      ]);
      totals = t;
      daily = d;
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e);
      loadError = msg;
      if (msg !== "history-unavailable") {
        pushToast("error", msg);
      }
    } finally {
      busy = false;
    }
  }

  async function reset() {
    confirmingReset = false;
    try {
      await historyClearAll();
      await refresh();
      pushToast("success", "toast-totals-reset");
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  // ---------- derived ----------

  const avgRateBps = $derived.by(() => {
    if (!totals || !(totals.durationMs > 0)) return 0;
    const secs = totals.durationMs / 1000;
    return Math.floor(totals.bytes / secs);
  });

  const speedup = $derived(SPEEDUP_BY_OS[osHint] ?? SPEEDUP_BY_OS.default);

  // Milliseconds saved = actual_duration * (speedup - 1).
  const savedMs = $derived.by(() => {
    if (!totals || !(totals.durationMs > 0)) return 0;
    return Math.floor(totals.durationMs * (speedup - 1));
  });

  // Fill the sparse daily buckets into a dense SPARK_DAYS series so
  // the SVG polyline doesn't compress wide gaps into one line
  // segment.
  const denseDaily = $derived.by<DayTotalDto[]>(() => {
    const byDay = new Map<number, DayTotalDto>();
    for (const d of daily) byDay.set(d.dateMs, d);
    const today = Math.floor(Date.now() / DAY_MS) * DAY_MS;
    const out: DayTotalDto[] = [];
    for (let i = SPARK_DAYS - 1; i >= 0; i--) {
      const key = today - i * DAY_MS;
      out.push(
        byDay.get(key) ?? { dateMs: key, bytes: 0, files: 0, jobs: 0 },
      );
    }
    return out;
  });

  function fmtMs(ms: number): string {
    // Never "NaNh NaNm": anything that is not a duration is none.
    if (!(ms > 0)) return t("duration-zero");
    const s = Math.floor(ms / 1000);
    if (s < 60) return t("duration-seconds", { s });
    const m = Math.floor(s / 60);
    const rs = s % 60;
    if (m < 60) return t("duration-minutes-seconds", { m, s: rs });
    const h = Math.floor(m / 60);
    const rm = m % 60;
    return t("duration-hours-minutes", { h, m: rm });
  }

  function fmtRate(bps: number): string {
    return !(bps > 0) ? "—" : t("rate-unit-per-second", { size: formatBytes(bps) });
  }

  // Localize a wire-format kind name; fall back to the raw kind for
  // anything the bundle doesn't know about so the drawer still
  // renders when new engines land.
  function localizedKind(kind: string): string {
    const out = t(`kind-${kind}`);
    return out.startsWith("{") ? kind : out;
  }
</script>

{#if $totalsDrawerOpen}
  <aside class="drawer"
    in:panelIn
    out:panelOut aria-label={t("totals-title")} use:escapeToClose={closeTotalsDrawer}>
    {#key $i18nVersion}
    <header>
      <h2>{t("totals-title")}</h2>
      <button
        class="close"
        type="button"
        aria-label={t("action-close")}
        onclick={closeTotalsDrawer}
      >
        <Icon name="x" size={16} />
      </button>
    </header>

    {#if loadError === "history-unavailable"}
      <p class="notice">{t("history-unavailable")}</p>
    {:else if !totals}
      <p class="empty">{t("totals-loading")}</p>
    {:else}
      <!-- Big numbers -->
      <div class="cards">
        <section class="card">
          <h3>{t("totals-card-bytes")}</h3>
          <!-- <bdi>: a figure and its unit keep their order in a
               right-to-left language ("0 B", never "B 0"). -->
          <strong><bdi>{formatBytes(totals.bytes)}</bdi></strong>
        </section>
        <section class="card">
          <h3>{t("totals-card-files")}</h3>
          <strong><bdi>{formatCount(totals.files)}</bdi></strong>
        </section>
        <section class="card">
          <h3>{t("totals-card-jobs")}</h3>
          <strong><bdi>{formatCount(totals.jobs)}</bdi></strong>
          {#if totals.errors > 0}
            <span class="sub">
              {totals.errors}
              {t("totals-errors")}
            </span>
          {/if}
        </section>
        <section class="card">
          <h3>{t("totals-card-avg-rate")}</h3>
          <strong><bdi>{fmtRate(avgRateBps)}</bdi></strong>
        </section>
      </div>

      <!-- The last thirty days, on the fleet's display (TotalsChart). -->
      <section class="spark">
        <TotalsChart days={denseDaily} />
      </section>

      <!-- By kind, on the fleet's display (KindsChart). -->
      {#if totals.bytes > 0 && totals.byKind.length > 0}
        <section class="kinds">
          <KindsChart byKind={totals.byKind} name={localizedKind} />
        </section>
      {/if}

      <!-- Time saved -->
      <section class="saved">
        <h3>{t("totals-saved-title")}</h3>
        <strong><bdi>{fmtMs(savedMs)}</bdi></strong>
        <p class="note">
          {t("totals-saved-note")}
          <span class="speedup">
            ({osHint} / {speedup.toFixed(2)}×)
          </span>
        </p>
      </section>

      <!-- Reset -->
      <section class="reset">
        {#if !confirmingReset}
          <button
            class="danger"
            type="button"
            onclick={() => (confirmingReset = true)}
            disabled={busy}
          >
            {t("totals-reset")}
          </button>
        {:else}
          <div class="confirm">
            <p>{t("totals-reset-confirm")}</p>
            <button
              class="secondary"
              type="button"
              onclick={() => (confirmingReset = false)}
            >
              {t("action-cancel")}
            </button>
            <button class="danger" type="button" onclick={reset}>
              {t("totals-reset-confirm-yes")}
            </button>
          </div>
        {/if}
      </section>
    {/if}
    {/key}
  </aside>
{/if}

<style>
  .drawer {
    position: fixed;
    inset: 0;
    background: var(--surface, #ffffff);
    color: var(--fg, #1f1f1f);
    display: flex;
    flex-direction: column;
    overflow-y: auto;
    z-index: 85;
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 16px;
    border-bottom: 1px solid var(--border, rgba(128, 128, 128, 0.3));
  }

  h2 {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
  }

  h3 {
    margin: 0 0 4px;
    font-size: 11px;
    font-weight: 600;
    color: var(--muted, #6a6a6a);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }

  .close {
    background: transparent;
    border: 1px solid transparent;
    color: inherit;
    padding: 4px;
    border-radius: 4px;
    cursor: pointer;
  }

  .notice,
  .empty {
    padding: 24px 16px;
    color: var(--muted, #6a6a6a);
    font-size: 13px;
    text-align: center;
  }

  .cards {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 10px;
    padding: 14px 16px;
  }

  .card {
    padding: 10px 12px;
    border: 1px solid var(--border, rgba(128, 128, 128, 0.3));
    border-radius: 6px;
    background: var(--surface-alt, rgba(0, 0, 0, 0.03));
  }

  .card strong {
    font-size: 18px;
    font-variant-numeric: tabular-nums;
    display: block;
    margin-top: 2px;
  }

  .card .sub {
    display: block;
    margin-top: 4px;
    font-size: 10.5px;
    color: var(--error, #c24141);
  }

  .spark {
    padding: 10px 16px 14px;
    border-top: 1px solid var(--border, rgba(128, 128, 128, 0.15));
  }

  .kinds {
    padding: 10px 16px 14px;
    border-top: 1px solid var(--border, rgba(128, 128, 128, 0.15));
  }

  .saved {
    padding: 10px 16px 14px;
    border-top: 1px solid var(--border, rgba(128, 128, 128, 0.15));
  }

  .saved strong {
    font-size: 18px;
    font-variant-numeric: tabular-nums;
    display: block;
    margin-top: 2px;
  }

  .note {
    font-size: 11px;
    color: var(--muted, #6a6a6a);
    margin: 4px 0 0;
  }

  .speedup {
    font-family: var(--mono, ui-monospace, SFMono-Regular, Menlo, monospace);
    font-size: 10.5px;
  }

  .reset {
    padding: 10px 16px 16px;
    border-top: 1px solid var(--border, rgba(128, 128, 128, 0.15));
  }

  .reset .confirm {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .reset .confirm p {
    margin: 0;
    font-size: 12px;
    color: var(--muted, #6a6a6a);
    flex: 1;
  }

  button {
    font-size: 12px;
    padding: 5px 12px;
    border-radius: 4px;
    border: 1px solid var(--border, rgba(128, 128, 128, 0.3));
    background: var(--surface-alt, rgba(0, 0, 0, 0.04));
    color: inherit;
    cursor: pointer;
  }

  button:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  button.danger {
    border-color: var(--error, #d95757);
    color: var(--error, #c24141);
  }

  button.danger:hover:not(:disabled) {
    background: rgba(217, 87, 87, 0.08);
  }
</style>
