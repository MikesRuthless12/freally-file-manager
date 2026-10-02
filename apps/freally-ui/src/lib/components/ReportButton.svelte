<!--
  "Report this" (owner, 2026-10-01): a small button beside an error that
  is the app's own failure — one the backend kept as a fault and gave a
  report id (`src-tauri/src/report.rs`) — and nothing at all beside an
  ordinary error: a full disk, a missing file, a refused permission, a
  cancelled copy.

  It asks the backend to open the report page (`report_open`); the page
  here holds only the id, and the backend signs the facts it kept for it.
  ⛔ The app sends nothing: the OS opens the page in the browser, where
  the person reads the facts and presses Send.
-->
<script lang="ts">
  import { t } from "../i18n";
  import { reportOpen } from "../ipc";

  interface Props {
    /** The error's report id; none: an ordinary error, and no button. */
    report: number | null | undefined;
    /** The page could not be opened (`report-unavailable`, or no answer). */
    onUnavailable: () => void;
    testId?: string;
  }

  let { report, onUnavailable, testId = "report" }: Props = $props();

  function open(event: MouseEvent): void {
    // A toast dismisses on a click; asking for the report page is not
    // a dismissal.
    event.stopPropagation();
    if (typeof report !== "number") return;
    reportOpen(report).catch(onUnavailable);
  }
</script>

{#if typeof report === "number"}
  <button type="button" class="report-button" data-testid={testId} onclick={open}>
    {t("report-button")}
  </button>
{/if}

<style>
  .report-button {
    flex: none;
    padding: 3px 10px;
    font: inherit;
    font-size: 12px;
    font-weight: 600;
    color: var(--error, #c24141);
    background: transparent;
    border: 1px solid currentColor;
    border-radius: 6px;
    cursor: pointer;
  }

  .report-button:hover {
    background: color-mix(in srgb, var(--error, #c24141) 10%, transparent);
  }
</style>
