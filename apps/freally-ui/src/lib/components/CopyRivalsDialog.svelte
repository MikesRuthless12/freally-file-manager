<!--
  Freally was just made the default copy handler, and another app's copy
  handler (TeraCopy…) also takes over Explorer's copies, earlier in line
  than Freally's. Asked once, at that moment: remove theirs, so Freally
  does the copying (owner, 2026-11-17: "if my copy handler is used as the
  default then it needs to override teracopy's or any other copy app's
  copying process"). The other app stays installed; turning its own option
  on again makes it the default again. Freally offers no way back of its
  own (owner: "they can reset it themselves with the other app").

  The look is the paste chooser's: two icon cards (owner-approved).
-->
<script lang="ts">
  import { modalIn, modalOut } from "../fx/transitions";
  import freallyIcon from "../../assets/freally-icon.png";
  import { escapeToClose } from "../a11y";
  import { t } from "../i18n";
  import { copyRivalsRemove } from "../ipc";
  import { closeCopyRivals, pushToast } from "../stores";
  import type { CopyRivalDto } from "../types";

  type Props = { rivals: CopyRivalDto[] };
  let { rivals }: Props = $props();

  let busy = $state(false);
  const names = $derived(rivals.map((r) => r.name).join(", "));
  const machineWide = $derived(rivals.some((r) => r.machineWide));

  async function remove() {
    busy = true;
    try {
      await copyRivalsRemove(rivals.map((r) => r.clsid));
      pushToast("success", t("copy-rivals-done", { names }));
      closeCopyRivals();
    } catch (e) {
      pushToast("error", t("copy-rivals-failed", { error: e instanceof Error ? e.message : String(e) }));
    } finally {
      busy = false;
    }
  }
</script>

<!-- Escape keeps them: the choice that removes nothing. -->
<div class="backdrop" use:escapeToClose={() => { if (!busy) closeCopyRivals(); }}>
  <div
    in:modalIn
    out:modalOut
    class="panel"
    role="dialog"
    aria-modal="true"
    aria-labelledby="copy-rivals-title"
    data-testid="copy-rivals"
  >
    <h2 id="copy-rivals-title">{t("copy-rivals-title", { names, count: rivals.length })}</h2>
    <p class="lead">{t("copy-rivals-lead", { names, count: rivals.length })}</p>
    <ul class="rivals">
      {#each rivals as rival (rival.clsid)}
        <li>
          <span class="name">{rival.name}</span>
          <span class="dll" title={rival.dll}>{rival.dll}</span>
        </li>
      {/each}
    </ul>
    <button type="button" class="choice" disabled={busy} onclick={remove} data-testid="copy-rivals-remove">
      <img class="icon" src={freallyIcon} alt="" />
      <span class="text">
        <span class="title">{t("copy-rivals-remove", { names, count: rivals.length })}</span>
        <span class="sub">
          {t("copy-rivals-remove-hint", { names, count: rivals.length })}
          {#if machineWide}{" "}{t("copy-rivals-permission")}{/if}
        </span>
      </span>
    </button>
    <button type="button" class="choice" disabled={busy} onclick={closeCopyRivals} data-testid="copy-rivals-keep">
      <span class="icon keep" aria-hidden="true">&times;</span>
      <span class="text">
        <span class="title">{t("copy-rivals-keep")}</span>
        <span class="sub">{t("copy-rivals-keep-hint", { names, count: rivals.length })}</span>
      </span>
    </button>
    {#if busy}<p class="later" role="status">{t("copy-rivals-working")}</p>{/if}
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 131;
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
    max-width: 480px;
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

  .rivals {
    margin: 0;
    padding: 8px 10px;
    list-style: none;
    border: 1px solid var(--border, rgba(0, 0, 0, 0.12));
    border-radius: 8px;
    display: grid;
    gap: 4px;
  }

  .rivals li {
    display: grid;
    gap: 1px;
  }

  .name {
    font-weight: 600;
  }

  .dll {
    font-family: ui-monospace, Consolas, monospace;
    font-size: 11px;
    color: var(--fg-dim, #6a6a6a);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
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

  .icon.keep {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: 50%;
    font-size: 24px;
    color: var(--fg-dim, #6a6a6a);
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
