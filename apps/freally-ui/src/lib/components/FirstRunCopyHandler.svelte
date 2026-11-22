<!--
  Asked once, at the very first start (after the licence): who copies what
  is pasted or dragged in Explorer. Freally File Manager as the default
  copy handler, or ask every time (owner, 2026-11-17: "you should be able
  to select if you want my app to be the default file copy handler or ask
  every time when the app first starts for the very first time only";
  "then after that they should have to go to the "Settings" modal to
  change it"). Not dismissable: one of the two is the answer.
-->
<script lang="ts">
  import { onMount } from "svelte";

  import { modalIn, modalOut } from "../fx/transitions";
  import freallyIcon from "../../assets/freally-icon.png";
  import { escapeToClose } from "../a11y";
  import { t } from "../i18n";
  import { getSettings, updateSettings } from "../ipc";
  import { checkCopyRivals, pushToast } from "../stores";

  let open = $state(false);
  let busy = $state(false);

  onMount(async () => {
    try {
      open = (await getSettings()).shell.copyHandlerAsked === false;
    } catch {
      open = false;
    }
  });

  async function answer(engine: "freally" | "ask") {
    busy = true;
    try {
      const saved = await getSettings();
      saved.shell.pasteEngine = engine;
      saved.shell.copyHandlerAsked = true;
      await updateSettings(saved);
      // The copy handler then works with the app closed: the app's small
      // loader (no window) starts with Windows and keeps it in Explorer.
      open = false;
      // Another app's copy handler (TeraCopy…) would still answer first.
      if (engine === "freally") void checkCopyRivals();
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    } finally {
      busy = false;
    }
  }
</script>

{#if open}
  <!-- Escape answers Ask me every time: the choice that commits to nothing. -->
  <div class="backdrop" use:escapeToClose={() => { if (!busy) void answer("ask"); }}>
    <div
      in:modalIn
      out:modalOut
      class="panel"
      role="dialog"
      aria-modal="true"
      aria-labelledby="first-run-copy-title"
    >
      <h2 id="first-run-copy-title">{t("first-run-copy-title")}</h2>
      <p class="lead">{t("first-run-copy-lead")}</p>
      <button type="button" class="choice" disabled={busy} onclick={() => answer("freally")}>
        <img class="icon" src={freallyIcon} alt="" />
        <span class="text">
          <span class="title">{t("first-run-copy-freally")}</span>
          <span class="sub">{t("first-run-copy-freally-hint")}</span>
        </span>
      </button>
      <button type="button" class="choice" disabled={busy} onclick={() => answer("ask")}>
        <span class="icon ask" aria-hidden="true">?</span>
        <span class="text">
          <span class="title">{t("first-run-copy-ask")}</span>
          <span class="sub">{t("first-run-copy-ask-hint")}</span>
        </span>
      </button>
      <p class="later">{t("first-run-copy-later")}</p>
    </div>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 130;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 16px;
    background: rgba(0, 0, 0, 0.4);
  }

  .panel {
    display: flex;
    flex-direction: column;
    gap: 10px;
    width: 100%;
    max-width: 440px;
    padding: 18px;
    background: var(--surface, #ffffff);
    color: var(--fg, #1f1f1f);
    border: 1px solid var(--border, rgba(0, 0, 0, 0.1));
    border-radius: 10px;
    box-shadow: 0 16px 48px rgba(0, 0, 0, 0.3);
  }

  h2 {
    margin: 0;
    font-size: 16px;
  }

  .lead,
  .later {
    margin: 0;
    color: var(--fg-dim, #6a6a6a);
  }

  .later {
    font-size: 12px;
  }

  .choice {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 10px 12px;
    text-align: start;
    background: var(--surface, #ffffff);
    color: inherit;
    border: 1px solid var(--border, rgba(0, 0, 0, 0.12));
    border-radius: 8px;
    font: inherit;
    cursor: pointer;
  }

  .choice:hover:not(:disabled) {
    border-color: var(--color-primary, var(--accent, #4f8cff));
    background: var(--hover, rgba(0, 0, 0, 0.04));
  }

  .choice:focus-visible {
    outline: 2px solid var(--color-primary, var(--accent, #4f8cff));
    outline-offset: 2px;
  }

  .icon {
    width: 40px;
    height: 40px;
    flex: none;
    object-fit: contain;
  }

  .icon.ask {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: 50%;
    font-size: 22px;
    font-weight: 700;
    color: var(--color-primary-ink, var(--accent, #4f8cff));
    border: 2px solid currentColor;
    box-sizing: border-box;
  }

  .text {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .title {
    font-size: 14px;
    font-weight: 600;
  }

  .sub {
    font-size: 12px;
    color: var(--fg-dim, #6a6a6a);
  }
</style>
