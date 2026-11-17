<!--
  FFM-M01 — the paste-time "Copy & Paste" chooser inside the app's window,
  for files that arrive without a folder: the paste hotkey, and "Copy /
  Move with Freally File Manager" from Explorer (a destination-less
  enqueue). A paste from Explorer that names its folder uses the small
  window of its own instead (`PasteChooserWindow.svelte`).

  Two choices, each with its icon (owner, 2026-11-17): Windows Explorer
  (Windows' own copy) or Freally File Manager (the verified byte-exact
  engine). The folder is picked with the native folder dialog first.
-->
<script lang="ts">
  import { modalIn, modalOut } from "../fx/transitions";
  import { open as openDialog } from "@tauri-apps/plugin-dialog";

  import Icon from "../icons/Icon.svelte";
  import { escapeToClose } from "../a11y";
  import { t } from "../i18n";
  import { startCopy, startMove, systemPaste } from "../ipc";
  import { closePasteChooser, pushToast } from "../stores";
  import type { ShellEnqueueDto } from "../types";
  import EngineChoice from "./EngineChoice.svelte";

  interface Props {
    request: ShellEnqueueDto;
  }

  let { request }: Props = $props();

  // svelte-ignore state_referenced_locally
  let destination = $state<string | null>(request.destination ?? null);
  let busy = $state(false);

  const isMove = $derived(request.verb === "move");
  const sourceDir = $derived.by(() => {
    const first = request.paths[0] ?? "";
    const cut = Math.max(first.lastIndexOf("\\"), first.lastIndexOf("/"));
    return cut > 0 ? first.slice(0, cut) : first;
  });

  async function pickDestination(): Promise<string | null> {
    if (destination) return destination;
    const picked = await openDialog({ directory: true, multiple: false });
    if (typeof picked === "string" && picked.length > 0) {
      destination = picked;
      return picked;
    }
    return null;
  }

  async function run(engine: "windows" | "freally") {
    if (busy) return;
    busy = true;
    try {
      const dest = await pickDestination();
      if (!dest) return;
      if (engine === "windows") {
        const report = await systemPaste(request.verb, request.paths, dest);
        pushToast("success", t("toast-system-paste-done", { items: report.items }));
      } else if (isMove) {
        await startMove(request.paths, dest);
      } else {
        await startCopy(request.paths, dest);
      }
      closePasteChooser();
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    } finally {
      busy = false;
    }
  }
</script>

<div in:modalIn out:modalOut
  class="backdrop"
  role="dialog"
  aria-modal="true"
  aria-labelledby="paste-chooser-title"
  tabindex="-1"
  use:escapeToClose={closePasteChooser}
>
  <div class="panel">
    <div class="head">
      <h2 id="paste-chooser-title">{t("paste-chooser-title")}</h2>
      <button
        type="button"
        class="icon-btn"
        aria-label={t("paste-chooser-close")}
        onclick={closePasteChooser}
      >
        <Icon name="x" size={14} />
      </button>
    </div>

    <div class="route">
      <span class="arrow" aria-hidden="true">↓</span>
      <div class="paths">
        <span class="path" title={sourceDir}>{sourceDir}</span>
        <span class="path dest" title={destination ?? ""}>
          {destination ?? t("paste-chooser-files", { count: request.paths.length })}
        </span>
      </div>
    </div>

    <div class="body">
      <EngineChoice {isMove} {busy} onchoose={run} />
    </div>
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.35);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 120;
    padding: 16px;
  }
  .panel {
    display: flex;
    flex-direction: column;
    width: 100%;
    max-width: 400px;
    background: var(--surface, #ffffff);
    border: 1px solid var(--border, rgba(0, 0, 0, 0.1));
    border-radius: 8px;
    box-shadow: 0 16px 48px rgba(0, 0, 0, 0.3);
    overflow: hidden;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 10px 12px 6px;
  }
  h2 {
    margin: 0;
    font-size: 14px;
    color: var(--fg-strong, #1f1f1f);
  }
  .icon-btn {
    background: none;
    border: none;
    padding: 4px;
    cursor: pointer;
    color: var(--fg-dim, #6a6a6a);
    border-radius: 4px;
  }
  .icon-btn:hover {
    background: var(--hover, rgba(0, 0, 0, 0.04));
    color: var(--fg, #1f1f1f);
  }
  .route {
    display: flex;
    gap: 8px;
    align-items: center;
    padding: 0 12px 10px;
  }
  .arrow {
    color: var(--fg-dim, #6a6a6a);
    font-size: 14px;
  }
  .paths {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .path {
    font-size: 11px;
    color: var(--fg-dim, #6a6a6a);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .path.dest {
    color: var(--fg, #1f1f1f);
  }
  .body {
    padding: 0 12px 12px;
  }
</style>
