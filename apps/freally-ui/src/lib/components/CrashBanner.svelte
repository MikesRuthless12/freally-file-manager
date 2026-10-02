<!--
  The crash kept from the last run (owner, 2026-10-01). A crashing app is
  no place to open a browser, so the panic hook only kept it
  (`freally_report::crash`, installed by `report::keep_crashes`), and the
  next window says so — once the agreement is accepted: this renders
  inside the main window, which is never built before — with **Report**
  (`report_crash` with `send`: the backend opens the signed report page)
  and **Dismiss** (forgotten). Nothing is shown in a build that cannot
  report: `report_pending` answers `null`.
-->
<script lang="ts">
  import { onMount } from "svelte";

  import { t } from "../i18n";
  import { reportCrash, reportPending, type PendingCrashDto } from "../ipc";

  let crash = $state<PendingCrashDto | null>(null);
  let unavailable = $state(false);

  onMount(() => {
    let live = true;
    reportPending().then(
      (pending) => {
        if (live) crash = pending;
      },
      () => undefined,
    );
    return () => {
      live = false;
    };
  });

  function report(): void {
    reportCrash(true).then(
      () => {
        crash = null;
      },
      () => {
        unavailable = true;
      },
    );
  }

  // Dismissed is dismissed, whether or not the backend heard.
  function dismiss(): void {
    crash = null;
    reportCrash(false).catch(() => undefined);
  }
</script>

{#if crash}
  <div class="crash-banner" role="alert" data-testid="crash-banner">
    <p class="text">
      {#if unavailable}
        {t("report-unavailable")}
      {:else}
        {t("report-crashed")}
      {/if}
    </p>
    <button type="button" class="report" data-testid="crash-report" onclick={report}>
      {t("report-button")}
    </button>
    <button type="button" class="dismiss" data-testid="crash-dismiss" onclick={dismiss}>
      {t("report-dismiss")}
    </button>
  </div>
{/if}

<style>
  .crash-banner {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px 14px;
    font-size: 12px;
    color: var(--fg, #1f1f1f);
    background: color-mix(in srgb, var(--warn, #e4a040) 16%, var(--surface, #ffffff));
    border-bottom: 1px solid color-mix(in srgb, var(--warn, #e4a040) 50%, transparent);
  }

  .text {
    flex: 1;
    margin: 0;
  }

  button {
    flex: none;
    padding: 3px 10px;
    font: inherit;
    border-radius: 6px;
    cursor: pointer;
  }

  .report {
    font-weight: 600;
    color: var(--error, #c24141);
    background: transparent;
    border: 1px solid currentColor;
  }

  .dismiss {
    color: var(--fg, #1f1f1f);
    background: transparent;
    border: 1px solid var(--border, rgba(128, 128, 128, 0.3));
  }
</style>
