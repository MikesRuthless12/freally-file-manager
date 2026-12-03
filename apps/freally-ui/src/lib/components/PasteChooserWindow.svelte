<!--
  The paste chooser's own small window (`paste-chooser.html`): a paste
  from Explorer brings up only this, never the app's main window. It
  shows what is pasted where, and two choices: Windows Explorer (Windows'
  own copy; the app is never seen) or Freally File Manager (the app opens
  with the copy). Closing it pastes nothing.
-->
<script lang="ts">
  import { onMount } from "svelte";

  import { i18nVersion, initI18n, t } from "../i18n";
  import { onEvent, pasteChoiceRequest, pasteChoose } from "../ipc";
  import { held } from "../held";
  import type { ShellEnqueueDto } from "../types";
  import EngineChoice from "./EngineChoice.svelte";

  let paste = $state<ShellEnqueueDto | null>(null);
  let busy = $state(false);
  let failed = $state<string | null>(null);

  async function load() {
    paste = await pasteChoiceRequest();
  }

  async function choose(engine: "windows" | "freally") {
    busy = true;
    try {
      await pasteChoose(engine);
    } catch (e) {
      failed = e instanceof Error ? e.message : String(e);
      busy = false;
    }
  }

  // Held until the window goes, even when that comes before the
  // listener is in place (Gemini's review, B-105).
  onMount(() =>
    held(async () => {
      await initI18n();
      await load();
      return onEvent<unknown>("paste-choice-changed", () => void load());
    }),
  );

  const folder = $derived(paste?.destination ?? "");
  const count = $derived(paste?.paths.length ?? 0);
</script>

{#key $i18nVersion}
  <main class="sheet" aria-labelledby="paste-chooser-title">
    <h1 id="paste-chooser-title">{t("paste-chooser-title")}</h1>
    {#if paste}
      <p class="what">
        {paste.verb === "move"
          ? t("paste-chooser-moving", { count })
          : t("paste-chooser-copying", { count })}
        <span class="folder" title={folder}>{folder}</span>
      </p>
      <EngineChoice isMove={paste.verb === "move"} {busy} onchoose={choose} />
      {#if failed}
        <p class="failed" role="alert">{failed}</p>
      {/if}
    {/if}
  </main>
{/key}

<style>
  :global(html),
  :global(body) {
    margin: 0;
    height: 100%;
  }

  :global(body) {
    font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
    font-size: 13px;
    background: var(--surface, #ffffff);
    color: var(--fg, #1f1f1f);
  }

  .sheet {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 16px 18px;
  }

  h1 {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
  }

  .what {
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
    color: var(--fg-dim, #6a6a6a);
  }

  .folder {
    font-family: var(--mono, ui-monospace, Consolas, monospace);
    font-size: 12px;
    color: var(--fg, #1f1f1f);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .failed {
    margin: 0;
    color: var(--error, #d95757);
  }
</style>
