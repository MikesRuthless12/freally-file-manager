<!--
  Fixed 56 px strip along the top. Carries the global state pill,
  throughput, ETA, and Pause-all / Resume-all / Cancel-all controls.

  Binds directly to the `globals` store so the rate is always the
  sum of live per-job rates (see `stores.ts::liveRateBps`).
-->
<script lang="ts">
  import ThroughputSpark from "./ThroughputSpark.svelte";
  import Wordmark from "./Wordmark.svelte";
  import Icon from "../icons/Icon.svelte";
  import WindowIcon from "./window/Icon.svelte";
  import { enterCompact } from "./window/CompactView.svelte";
  import { railOpen } from "../window-selection";
  import StateBadge from "./StateBadge.svelte";
  import { i18nVersion, t } from "../i18n";
  import {
    globals,
    liveRateBps,
    openFileListImport,
    openSettings,
    pushToast,
    setDropped,
  } from "../stores";
  import { open as openDialog } from "@tauri-apps/plugin-dialog";

  // Bind `$locale.code` to the root's `data-locale` attribute below
  // so the template re-evaluates every `t(...)` call on language
  // switch or initial hydration.
  import {
    pauseAll,
    resumeAll,
    cancelAll,
    activeCloudTransferCount,
    currentShapeRate,
    filelistImport,
    onEvent,
    pickFiles,
    pickFolders,
  } from "../ipc";
  import { formatEta, formatRate } from "../format";
  import type { DiagDto, PowerActionDto, ShapeRateDto } from "../types";

  let g = $derived($globals);
  let rate = $derived($liveRateBps);
  let hasWork = $derived(
    g.state !== "idle" && g.activeJobs + g.queuedJobs + g.pausedJobs > 0,
  );

  // Phase 31b — cloud transfers can't pause (only cancel), so while any
  // cloud transfer is in flight BOTH Pause-all and Resume-all are
  // disabled (you can't have a resume control with no pausable work).
  // Count is pulled on mount + kept live via `cloud-transfers-changed`.
  let cloudActive = $state(0);

  // Phase 21 — bandwidth shape badge. `null` rate = unlimited (no
  // badge); 0 = paused; positive = active cap. Initial value pulled
  // on mount; subsequent changes ride on the `shape-rate-changed`
  // event from the runner / Settings update / minute-tick poller.
  let shapeRate = $state<ShapeRateDto | null>(null);

  // Phase 40 Part B — SMB compression badge. The runner fires
  // `smb-compression-active` once per UNC-destination copy with the
  // wire-stable algo string. Holds the most recently observed algo
  // for as long as the global state isn't idle; resets to `null`
  // when the state goes idle so the badge clears between runs.
  let smbAlgo = $state<string | null>(null);
  let smbAlgoLabel = $derived.by(() => {
    if (!smbAlgo) return "";
    if (smbAlgo === "unknown") return t("smb-compress-algo-unknown");
    return smbAlgo.toUpperCase();
  });
  // Phase 31b — ambient power badge. The subscriber has emitted
  // `power-action-changed` since Phase 31; nothing rendered it, so a
  // policy that paused or capped a transfer was invisible. `continue`
  // is the resting state and shows nothing.
  let powerAction = $state<PowerActionDto | null>(null);
  let powerBadgeLabel = $derived.by(() => {
    if (!powerAction || powerAction.kind === "continue") return "";
    if (powerAction.kind === "pause") return t("power-badge-paused");
    return powerAction.bytesPerSecond !== null
      ? formatRate(powerAction.bytesPerSecond)
      : t("power-badge-capped");
  });
  let powerReasonLabel = $derived.by(() => {
    // The six `power-reason-*` keys already ship; the suffix comes
    // straight off the wire so a new backend reason needs only a key.
    if (!powerAction?.reason) return "";
    return t(`power-reason-${powerAction.reason}`);
  });

  let badgeLabel = $derived.by(() => {
    if (!shapeRate || shapeRate.bytesPerSecond === null) return "";
    if (shapeRate.bytesPerSecond === 0) return t("shape-badge-paused");
    return formatRate(shapeRate.bytesPerSecond);
  });
  let badgeSourceLabel = $derived.by(() => {
    if (!shapeRate || shapeRate.bytesPerSecond === null) return "";
    switch (shapeRate.source) {
      case "schedule":
        return t("shape-badge-source-schedule");
      case "auto-metered":
        return t("shape-badge-source-metered");
      case "auto-battery":
        return t("shape-badge-source-battery");
      case "auto-cellular":
        return t("shape-badge-source-cellular");
      default:
        return t("shape-badge-source-settings");
    }
  });

  $effect(() => {
    let unlistenFn: (() => void) | undefined;
    void (async () => {
      try {
        shapeRate = await currentShapeRate();
      } catch {
        shapeRate = null;
      }
      try {
        unlistenFn = await onEvent<ShapeRateDto>(
          "shape-rate-changed",
          (payload) => {
            shapeRate = payload;
          },
        );
      } catch {
        // Listener registration is best-effort; the badge stays on the
        // last-known value if the event bus rejects us.
      }
    })();
    return () => {
      if (unlistenFn) unlistenFn();
    };
  });

  // Phase 31b — render the power directive the subscriber announces.
  $effect(() => {
    let unlistenFn: (() => void) | undefined;
    void (async () => {
      try {
        unlistenFn = await onEvent<PowerActionDto>(
          "power-action-changed",
          (payload) => {
            powerAction = payload;
          },
        );
      } catch {
        // Best-effort, same as the shape badge: without the listener
        // the badge simply never appears.
      }
    })();
    return () => {
      if (unlistenFn) unlistenFn();
    };
  });

  // Phase 31b — track in-flight cloud transfers so Pause-all / Resume-all
  // disable while one runs (cloud streams cancel, they don't pause).
  $effect(() => {
    let unlistenFn: (() => void) | undefined;
    void (async () => {
      try {
        cloudActive = await activeCloudTransferCount();
      } catch {
        cloudActive = 0;
      }
      try {
        unlistenFn = await onEvent<number>(
          "cloud-transfers-changed",
          (count) => {
            cloudActive = count;
          },
        );
      } catch {
        // Best-effort; the buttons fall back to the last-known count.
      }
    })();
    return () => {
      if (unlistenFn) unlistenFn();
    };
  });

  // Phase 40 Part B — listen for `smb-compression-active`. Updates
  // `smbAlgo` so the badge appears while a UNC-destination copy is
  // running. The runner fires this event per-file at the start of
  // the copy; we hold the value for the lifetime of the global run.
  $effect(() => {
    let unlistenFn: (() => void) | undefined;
    void (async () => {
      try {
        unlistenFn = await onEvent<{ jobId: number; algo: string }>(
          "smb-compression-active",
          (payload) => {
            smbAlgo = payload.algo;
          },
        );
      } catch {
        // Best-effort — same pattern as the shape-rate listener.
      }
    })();
    return () => {
      if (unlistenFn) unlistenFn();
    };
  });

  // Reset the SMB badge when the global state returns to idle so
  // the badge clears between runs. `g.state` updates whenever the
  // runner emits a fresh `state` rollup; tracking it as a derived
  // dependency keeps the reset event-driven (no polling).
  $effect(() => {
    if (g.state === "idle") {
      smbAlgo = null;
    }
  });
  // Only show a live ETA when there's real work in flight. When the
  // app is idle (no queued / running / paused job) we hide the ETA
  // entirely — otherwise the header sits on a permanent
  // "calculating…" that confuses users into thinking the app is
  // doing something. `formatEta` itself already handles the inside-
  // a-copy transitions (null etaSeconds with state=running → the
  // "calculating" string while bytes < 1 %; live numbers after).
  let etaDisplay = $derived(hasWork ? formatEta(g.etaSeconds, t) : "");
  let rateDisplay = $derived(hasWork ? formatRate(rate) : "");

  // Phase 47 — live diagnostics. The runner's 1 Hz diag sampler emits
  // `job-diag` while a copy runs; hold the latest sample + a rolling
  // throughput history for the inline sparkline. Cleared when idle.
  let diag = $state<DiagDto | null>(null);
  const DIAG_HISTORY = 60;
  let diagHistory = $state<number[]>([]);

  $effect(() => {
    let unlistenFn: (() => void) | undefined;
    void (async () => {
      try {
        unlistenFn = await onEvent<DiagDto>("job-diag", (payload) => {
          diag = payload;
          diagHistory = [
            ...diagHistory,
            payload.snapshot.instant_throughput,
          ].slice(-DIAG_HISTORY);
        });
      } catch {
        // Best-effort — same pattern as the other header listeners.
      }
    })();
    return () => {
      if (unlistenFn) unlistenFn();
    };
  });

  // Clear the diagnostics readout when the queue goes idle.
  $effect(() => {
    if (g.state === "idle") {
      diag = null;
      diagHistory = [];
    }
  });

  // Only surface a cause when one is actually identified (not "unknown").
  let diagCause = $derived(diag && diag.bottleneck !== "unknown" ? diag : null);

  // Map a serialized `Bottleneck` (snake_case) to its Fluent cause-name
  // key. A pure helper so the `t()` calls stay in the template and
  // re-localize with the rest of the header on a language switch.
  function causeKey(b: string): string {
    switch (b) {
      case "source_io":
        return "bottleneck-source-io";
      case "dest_io":
        return "bottleneck-dest-io";
      case "network":
        return "bottleneck-network";
      case "antivirus":
        return "bottleneck-antivirus";
      case "cpu":
        return "bottleneck-cpu";
      case "thermal":
        return "bottleneck-thermal";
      default:
        return "bottleneck-unknown";
    }
  }

  async function onAddFiles() {
    try {
      const paths = await pickFiles();
      if (paths.length > 0) setDropped(paths);
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  async function onAddFolders() {
    try {
      const paths = await pickFolders();
      if (paths.length > 0) setDropped(paths);
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  // FFM-M13 — take a job's source set from a TXT / CSV / JSON manifest
  // (an FFM-M07 failed-list export included) instead of a picker.
  async function onImportList() {
    try {
      const picked = await openDialog({
        multiple: false,
        directory: false,
        title: t("filelist-picker-title"),
        filters: [
          { name: "File lists", extensions: ["txt", "csv", "json"] },
        ],
      });
      if (typeof picked !== "string") return;
      const list = await filelistImport(picked);
      if (list.paths.length === 0 && list.missing.length === 0) {
        pushToast("info", "filelist-toast-empty");
        return;
      }
      openFileListImport(list, picked);
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }
</script>

<header class="header">
  {#key $i18nVersion}
    <div class="brand" aria-hidden="true" aria-label={t("window-title")}>
      <Icon name="rocket" size={22} />
    </div>
    <!-- The family's turning wordmark is the window's title (17.5f). -->
    <Wordmark />
    <div class="summary">
      <StateBadge state={g.state} size="md" />
      <div class="metrics">
        {#if rateDisplay}
          <span class="metric rate">{rateDisplay}</span>
        {/if}
        {#if diagCause}
          <span
            class="metric diag"
            title={t("diag-tooltip", {
              cause: t(causeKey(diagCause.bottleneck)),
              rate: formatRate(diagCause.snapshot.instant_throughput),
            })}
            aria-label={t("diag-aria", {
              cause: t(causeKey(diagCause.bottleneck)),
            })}
          >
            <span class="diag-emoji" aria-hidden="true">{diagCause.causeEmoji}</span>
            <ThroughputSpark samples={diagHistory} />
          </span>
        {/if}
        {#if etaDisplay}
          <span class="metric eta" aria-label={t("header-eta-label")}>
            {etaDisplay}
          </span>
        {/if}
        {#if powerBadgeLabel}
          <button
            type="button"
            class="shape-badge power-badge"
            title={t("power-badge-tooltip")}
            aria-label={t("power-badge-tooltip")}
            onclick={() => openSettings("power")}
          >
            <span class="shape-icon" aria-hidden="true"
              >{powerAction?.kind === "pause" ? "⏸" : "▼"}</span
            >
            <span class="shape-rate">{powerBadgeLabel}</span>
            {#if powerReasonLabel}
              <span class="shape-source">· {powerReasonLabel}</span>
            {/if}
          </button>
        {/if}
        {#if badgeLabel}
          <button
            type="button"
            class="shape-badge"
            title={t("shape-badge-tooltip")}
            aria-label={t("shape-badge-tooltip")}
            onclick={() => openSettings("network")}
          >
            <span class="shape-icon" aria-hidden="true">▼</span>
            <span class="shape-rate">{badgeLabel}</span>
            {#if badgeSourceLabel}
              <span class="shape-source">· {badgeSourceLabel}</span>
            {/if}
          </button>
        {/if}
        {#if smbAlgoLabel}
          <span
            class="smb-badge"
            title={t("smb-compress-badge-tooltip")}
            aria-label={t("smb-compress-badge-tooltip")}
          >
            {t("smb-compress-badge", { algo: smbAlgoLabel })}
          </span>
        {/if}
      </div>
    </div>
    <div class="actions" role="toolbar" aria-label={t("header-toolbar-label")}>
      <button
        type="button"
        class="pill-btn"
        aria-label={t("action-add-files")}
        title={t("action-add-files")}
        onclick={onAddFiles}
      >
        <Icon name="file" size={16} />
        <span>{t("action-add-files")}</span>
      </button>
      <button
        type="button"
        class="pill-btn"
        aria-label={t("action-add-folders")}
        title={t("action-add-folders")}
        onclick={onAddFolders}
      >
        <Icon name="folder" size={16} />
        <span>{t("action-add-folders")}</span>
      </button>
      <!-- FFM-M13 — source set from a TXT / CSV / JSON manifest. -->
      <button
        type="button"
        class="pill-btn"
        aria-label={t("filelist-title")}
        title={t("filelist-hint")}
        onclick={onImportList}
      >
        <Icon name="file-text" size={16} />
        <span>{t("action-import-list")}</span>
      </button>
      <span class="divider" aria-hidden="true"></span>
      <button
        type="button"
        class="icon-btn"
        aria-label={t("action-pause-all")}
        title={t("action-pause-all")}
        disabled={!hasWork || cloudActive > 0}
        onclick={() => pauseAll()}
      >
        <Icon name="pause" size={18} />
      </button>
      <button
        type="button"
        class="icon-btn"
        aria-label={t("action-resume-all")}
        title={t("action-resume-all")}
        disabled={g.pausedJobs === 0 || cloudActive > 0}
        onclick={() => resumeAll()}
      >
        <Icon name="play" size={18} />
      </button>
      <button
        type="button"
        class="icon-btn danger"
        aria-label={t("action-cancel-all")}
        title={t("action-cancel-all")}
        disabled={!hasWork}
        onclick={() => cancelAll()}
      >
        <Icon name="x" size={18} />
      </button>
      <span class="divider" aria-hidden="true"></span>
      <!-- The history column, shown or folded away (a toggle). -->
      <button
        type="button"
        class="icon-btn toggle"
        aria-label={t("window-history-column")}
        title={t("window-history-column")}
        aria-pressed={$railOpen}
        onclick={() => railOpen.update((v) => !v)}
        data-testid="header-rail"
      >
        <WindowIcon name="sidebar" size={18} />
      </button>
      <!-- The compact view: up to four files in flight, the rest hidden. -->
      <button
        type="button"
        class="icon-btn"
        aria-label={t("window-compact")}
        title={t("window-compact")}
        onclick={() => enterCompact()}
        data-testid="header-compact"
      >
        <WindowIcon name="compact" size={18} />
      </button>
    </div>
  {/key}
</header>

<style>
  .header {
    height: 56px;
    min-height: 56px;
    display: grid;
    /* The icon, the turning wordmark (17.5f), the summary, the actions. */
    grid-template-columns: 28px auto 1fr auto;
    align-items: center;
    gap: 12px;
    padding: 0 14px;
    background: var(--header-bg, var(--surface, #fafafa));
    border-bottom: 1px solid var(--border, rgba(128, 128, 128, 0.18));
    box-sizing: border-box;
    /* The toolbar folds its labels by the header's own width (below). */
    container-type: inline-size;
  }

  .brand {
    color: var(--accent, #4f8cff);
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  /* The summary keeps to its own column: what doesn't fit is cut there,
     never drawn over the toolbar (found 2026-11-17: a speed badge across
     Add files). e2e/header-layout.spec.ts. The 3 px padding keeps a
     badge's focus ring inside the cut. */
  .summary {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
    overflow: hidden;
    padding: 3px;
  }

  .metrics {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
    overflow: hidden;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .metrics > * {
    flex-shrink: 0;
  }

  /* A badge gives up its "· why" first, cut with an ellipsis; its title
     and its name still say all of it. */
  .metrics > .shape-badge,
  .metrics > .smb-badge {
    flex-shrink: 1;
    min-width: 0;
    overflow: hidden;
  }

  .shape-rate {
    flex-shrink: 0;
  }

  .shape-source {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* A narrow window: the toolbar's pills show their icons only (each
     keeps its name and its tooltip), so the summary has room. */
  @container (max-width: 1080px) {
    .pill-btn > span {
      display: none;
    }

    .pill-btn {
      padding: 6px 8px;
    }
  }

  .metric {
    font-size: 13px;
    line-height: 1.2;
    color: var(--fg-strong, #1f1f1f);
  }

  .metric.rate {
    font-weight: 600;
  }

  .metric.eta {
    color: var(--fg-dim, #5f5f5f);
  }

  /* Phase 47 — live bottleneck indicator: cause emoji + throughput sparkline. */
  .metric.diag {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    color: var(--fg-dim, #5f5f5f);
  }

  .actions {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }

  .icon-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 32px;
    height: 32px;
    background: transparent;
    border: 1px solid transparent;
    border-radius: 6px;
    color: var(--fg, #1f1f1f);
    cursor: pointer;
    padding: 0;
    transition:
      background 120ms,
      color 120ms,
      border-color 120ms;
  }

  .icon-btn:hover:not(:disabled) {
    background: var(--hover, rgba(128, 128, 128, 0.14));
  }

  .icon-btn:focus-visible {
    outline: 2px solid var(--accent, #4f8cff);
    outline-offset: 2px;
  }

  .icon-btn.danger:hover:not(:disabled) {
    color: var(--error, #c24141);
  }

  /* A toggle's four looks (fleet rule): gray off, white under the
     pointer, Freally green on, with or without the pointer. */
  .icon-btn.toggle {
    color: var(--fg-dim);
  }
  .icon-btn.toggle:hover:not(:disabled) {
    color: var(--color-text, var(--fg));
  }
  .icon-btn.toggle[aria-pressed="true"],
  .icon-btn.toggle[aria-pressed="true"]:hover:not(:disabled) {
    color: var(--color-primary-ink);
  }

  .icon-btn:disabled {
    opacity: 0.35;
    cursor: not-allowed;
  }

  .pill-btn {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 6px 10px;
    background: var(--hover, rgba(128, 128, 128, 0.12));
    border: 1px solid var(--border, rgba(128, 128, 128, 0.3));
    border-radius: 6px;
    color: inherit;
    font: inherit;
    font-size: 12px;
    cursor: pointer;
  }

  .pill-btn:hover {
    background: var(--row-selected, rgba(79, 140, 255, 0.14));
    border-color: var(--accent, #4f8cff);
  }

  .pill-btn:focus-visible {
    outline: 2px solid var(--accent, #4f8cff);
    outline-offset: 2px;
  }

  .divider {
    width: 1px;
    height: 20px;
    background: var(--border, rgba(128, 128, 128, 0.3));
    margin: 0 4px;
  }

  .shape-badge {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 3px 8px;
    background: var(--row-selected, rgba(79, 140, 255, 0.14));
    border: 1px solid var(--accent, #4f8cff);
    border-radius: 999px;
    color: var(--fg, #1f1f1f);
    font: inherit;
    font-size: 12px;
    line-height: 1.2;
    cursor: pointer;
  }

  .shape-badge:hover {
    background: var(--accent, #4f8cff);
    color: #ffffff;
  }

  .shape-icon {
    font-size: 10px;
    color: var(--accent, #4f8cff);
  }

  .shape-badge:hover .shape-icon {
    color: #ffffff;
  }

  .shape-rate {
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  .shape-source {
    color: var(--fg-dim, #5f5f5f);
  }

  .shape-badge:hover .shape-source {
    color: rgba(255, 255, 255, 0.85);
  }

  /* Phase 40 Part B — SMB compression badge. Mirrors the shape-badge
     pill geometry but in a teal/cyan accent so the two badges read
     as distinct categories (network shaping vs SMB transit). */
  .smb-badge {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 3px 8px;
    background: rgba(34, 158, 188, 0.14);
    border: 1px solid #229ebc;
    border-radius: 999px;
    color: var(--fg, #1f1f1f);
    font-size: 12px;
    line-height: 1.2;
    font-variant-numeric: tabular-nums;
  }
</style>
