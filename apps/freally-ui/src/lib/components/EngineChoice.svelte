<!--
  Who copies a paste: Windows Explorer or Freally File Manager, each with
  its own icon (owner, 2026-11-17). Explorer's icon is read from Windows
  (`explorer_icon`); Freally's is the app's own.
-->
<script lang="ts">
  import { onMount } from "svelte";

  import freallyIcon from "../../assets/freally-icon.png";
  import { t } from "../i18n";
  import { explorerIcon } from "../ipc";
  import { systemCopyKeys } from "../os";

  interface Props {
    isMove: boolean;
    busy?: boolean;
    onchoose: (engine: "windows" | "freally") => void;
  }

  let { isMove, busy = false, onchoose }: Props = $props();
  let windowsIcon = $state<string | null>(null);

  onMount(() => {
    explorerIcon()
      .then((url) => (windowsIcon = url))
      .catch(() => (windowsIcon = null));
  });
</script>

<div class="choices" role="group" aria-label={t("paste-chooser-title")}>
  <button type="button" class="choice" disabled={busy} onclick={() => onchoose("windows")}>
    {#if windowsIcon}
      <img class="icon" src={windowsIcon} alt="" />
    {:else}
      <span class="icon blank" aria-hidden="true"></span>
    {/if}
    <span class="text">
      <span class="title">{systemCopyKeys().name === "paste-chooser-system-copy" ? (isMove ? t("paste-chooser-system-move") : t("paste-chooser-system-copy")) : t(systemCopyKeys().name)}</span>
      <span class="sub">{t(systemCopyKeys().hint)}</span>
    </span>
  </button>
  <button type="button" class="choice" disabled={busy} onclick={() => onchoose("freally")}>
    <img class="icon" src={freallyIcon} alt="" />
    <span class="text">
      <span class="title">{isMove ? t("paste-chooser-freally-move") : t("paste-chooser-freally-copy")}</span>
      <span class="sub">{t("paste-chooser-freally-hint")}</span>
    </span>
  </button>
</div>

<style>
  .choices {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .choice {
    display: flex;
    align-items: center;
    gap: 14px;
    width: 100%;
    padding: 10px 12px;
    text-align: start;
    background: var(--surface, #ffffff);
    color: var(--fg, #1f1f1f);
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

  .choice:disabled {
    opacity: 0.55;
    cursor: default;
  }

  .icon {
    width: 40px;
    height: 40px;
    flex: none;
    object-fit: contain;
  }

  .icon.blank {
    display: inline-block;
  }

  .text {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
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
