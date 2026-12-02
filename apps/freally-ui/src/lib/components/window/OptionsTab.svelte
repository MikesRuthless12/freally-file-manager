<!--
  The Options tab (owner, 2026-11-17: TeraCopy's "Options", "on par or
  better"): what a copy carries along, its security, and how it runs.
  The choices apply to the next job started here; "Save as default" makes
  them every job's (Settings), "Reset to default" brings back the
  defaults. A choice only one system has is shown on that system.
-->
<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";

  import { t } from "../../i18n";
  import { getSettings, updateSettings } from "../../ipc";
  import { pushToast } from "../../stores";
  import { jobOptions } from "../../window-selection";
  import type { CollisionPolicyWire, SettingsDto, TransferSettingsDto } from "../../types";

  let saved = $state<SettingsDto | null>(null);
  let draft = $state<TransferSettingsDto | null>(null);
  let collision = $state<CollisionPolicyWire>($jobOptions.collision ?? "prompt");
  let busy = $state(false);

  const ua = typeof navigator === "undefined" ? "" : navigator.userAgent.toLowerCase();
  const os = ua.includes("windows") ? "windows" : ua.includes("mac") ? "macos" : "linux";

  onMount(async () => {
    try {
      const loaded = await getSettings();
      saved = loaded;
      draft = structuredClone(loaded.transfer);
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  });

  // What one job can carry follows the draft at once.
  // Every choice the tab shows goes to the next job started here. Only five
  // did; the rest were shown, changeable, and ignored (Gemini's review,
  // B-68). The thread count goes only once changed here, so until then a
  // drive's own count still applies.
  $effect(() => {
    if (!draft) return;
    jobOptions.set({
      verify: draft.verify,
      preserveTimes: draft.preserveTimestamps,
      preservePermissions: draft.preservePermissions,
      fsyncOnClose: draft.fsyncOnClose,
      preserveSparseness: draft.preserveSparseness,
      preserveMotw: draft.preserveMotw,
      preserveResourceForks: draft.preserveResourceForks,
      preserveAcls: draft.preserveAcls,
      preserveSecurityMetadata: draft.preserveSecurityMetadata,
      preservePosixAcls: draft.preservePosixAcls,
      preserveSelinuxContexts: draft.preserveSelinuxContexts,
      bufferSizeBytes: draft.bufferSizeBytes,
      onLocked: draft.onLocked,
      concurrency:
        draft.concurrency !== saved?.transfer.concurrency ? draft.concurrency : undefined,
      collision,
    });
  });

  const dirty = $derived(!!saved && !!draft && JSON.stringify(saved.transfer) !== JSON.stringify(draft));

  async function saveAsDefault() {
    if (!saved || !draft) return;
    busy = true;
    try {
      // Over the settings as they are now: the copy read when the tab opened
      // put back whatever had been changed in Settings since (B-68).
      const current = await getSettings();
      const next = await updateSettings({ ...current, transfer: $state.snapshot(draft) });
      saved = next;
      draft = structuredClone(next.transfer);
      pushToast("success", t("window-options-saved"));
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    } finally {
      busy = false;
    }
  }

  async function resetToDefault() {
    try {
      const defaults = await invoke<SettingsDto>("default_settings");
      draft = structuredClone(defaults.transfer);
      collision = "prompt";
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  // Settings' own lists: the engine takes "manual-N" (a bare "4" was read as
  // Auto, and a saved "manual-4" showed blank), and buffers up to 16 MB (64
  // was cut to 16 on saving) (B-68).
  const BUFFERS = [64 * 1024, 256 * 1024, 1024 * 1024, 4 * 1024 * 1024, 8 * 1024 * 1024, 16 * 1024 * 1024];
  const bufferLabel = (n: number) => (n >= 1024 * 1024 ? `${n / (1024 * 1024)} MB` : `${n / 1024} KB`);
  const THREADS = ["auto", "manual-1", "manual-2", "manual-4", "manual-8", "manual-12", "manual-16"];
</script>

{#if draft}
  <div class="options" data-testid="options-tab">
    <section>
      <h3>{t("window-options-along")}</h3>
      <label class="chk"><input type="checkbox" checked disabled /> {t("window-options-data")}</label>
      <label class="chk"><input type="checkbox" bind:checked={draft.preserveTimestamps} data-testid="opt-times" /> {t("window-options-times")}</label>
      <label class="chk"><input type="checkbox" bind:checked={draft.preservePermissions} /> {t("window-options-attributes")}</label>
      <label class="chk"><input type="checkbox" bind:checked={draft.preserveSparseness} data-testid="opt-sparse" /> {t("window-options-sparse")}</label>
      {#if os === "windows"}
        <label class="chk"><input type="checkbox" bind:checked={draft.preserveMotw} /> {t("window-options-motw")}</label>
      {/if}
      {#if os === "macos"}
        <label class="chk"><input type="checkbox" bind:checked={draft.preserveResourceForks} /> {t("window-options-forks")}</label>
      {/if}

      <h3 class="gap">{t("window-options-security")}</h3>
      {#if os === "windows"}
        <label class="chk"><input type="checkbox" bind:checked={draft.preserveAcls} /> {t("window-options-acl")}</label>
        <label class="chk"><input type="checkbox" bind:checked={draft.preserveSecurityMetadata} /> {t("window-options-owner")}</label>
      {:else}
        <label class="chk"><input type="checkbox" bind:checked={draft.preservePosixAcls} /> {t("window-options-acl")}</label>
        {#if os === "linux"}
          <label class="chk"><input type="checkbox" bind:checked={draft.preserveSelinuxContexts} /> {t("window-options-selinux")}</label>
        {/if}
      {/if}
    </section>

    <section>
      <h3>{t("window-options-transfer")}</h3>
      <label class="field">
        <span>{t("window-options-exists")}</span>
        <select bind:value={collision} data-testid="opt-collision">
          <option value="prompt">{t("window-options-exists-ask")}</option>
          <option value="skip">{t("window-options-exists-skip")}</option>
          <option value="overwrite">{t("window-options-exists-overwrite")}</option>
          <option value="overwrite-if-newer">{t("window-options-exists-newer")}</option>
          <option value="keep-both">{t("window-options-exists-both")}</option>
          <option value="skip-identical-else-prompt">{t("window-options-exists-identical")}</option>
        </select>
      </label>
      <label class="field">
        <span>{t("window-options-hash")}</span>
        <select bind:value={draft.verify} data-testid="opt-verify">
          <option value="off">{t("window-options-hash-off")}</option>
          <option value="xxhash3-64">xxHash3-64</option>
          <option value="xxhash3-128">xxHash3-128</option>
          <option value="blake3">BLAKE3</option>
          <option value="sha256">SHA-256</option>
          <option value="sha512">SHA-512</option>
          <option value="sha1">SHA-1</option>
          <option value="md5">MD5</option>
          <option value="crc32">CRC32</option>
        </select>
      </label>
      <label class="field">
        <span>{t("window-options-buffer")}</span>
        <select bind:value={draft.bufferSizeBytes} data-testid="opt-buffer">
          {#each BUFFERS as n (n)}<option value={n}>{bufferLabel(n)}</option>{/each}
        </select>
      </label>
      <label class="field">
        <span>{t("window-options-threads")}</span>
        <select bind:value={draft.concurrency} data-testid="opt-threads">
          {#each THREADS as n (n)}<option value={n}>{n === "auto" ? t("window-options-auto") : n.slice("manual-".length)}</option>{/each}
        </select>
      </label>
      <label class="field">
        <span>{t("window-options-locked")}</span>
        <select bind:value={draft.onLocked} data-testid="opt-locked">
          <option value="ask">{t("window-options-exists-ask")}</option>
          <option value="retry">{t("window-options-locked-retry")}</option>
          <option value="skip">{t("window-options-exists-skip")}</option>
          {#if os === "windows"}<option value="snapshot">{t("window-options-locked-snapshot")}</option>{/if}
        </select>
      </label>
      <label class="chk"><input type="checkbox" bind:checked={draft.fsyncOnClose} /> {t("window-options-flush")}</label>
    </section>

    <section class="foot">
      <p class="hint">{t("window-options-hint")}</p>
      <div class="buttons">
        <button type="button" class="btn primary" onclick={saveAsDefault} disabled={busy || !dirty} data-testid="opt-save-default">
          {t("window-options-save-default")}
        </button>
        <button type="button" class="btn" onclick={resetToDefault} disabled={busy} data-testid="opt-reset-default">
          {t("window-options-reset-default")}
        </button>
      </div>
    </section>
  </div>
{/if}

<style>
  .options {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(230px, 1fr));
    gap: 22px;
    padding: 14px 16px 16px;
    align-items: start;
  }

  h3 {
    margin: 0 0 8px;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--fg-dim);
  }

  h3.gap {
    margin-top: 14px;
  }

  .chk {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 4px 0;
    font-size: 12.5px;
  }

  .chk input {
    accent-color: var(--color-primary);
  }

  .field {
    display: grid;
    grid-template-columns: 110px minmax(0, 1fr);
    align-items: center;
    gap: 8px;
    padding: 3px 0;
    font-size: 12.5px;
  }

  .field select {
    min-width: 0;
    padding: 5px 8px;
    border: 1px solid var(--color-border, var(--border));
    border-radius: 7px;
    background: var(--color-surface, var(--surface));
    color: var(--color-text, var(--fg));
    font: inherit;
  }

  .hint {
    margin: 0 0 10px;
    font-size: 12px;
    color: var(--fg-dim);
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .btn {
    padding: 7px 14px;
    border: 1px solid var(--color-border, var(--border));
    border-radius: 8px;
    background: var(--color-surface, var(--surface));
    color: var(--color-text, var(--fg));
    font: inherit;
  }

  .btn.primary {
    background: var(--color-primary);
    border-color: var(--color-primary);
    color: var(--color-on-primary);
    font-weight: 600;
  }

  .btn:disabled {
    opacity: 0.45;
  }
</style>
