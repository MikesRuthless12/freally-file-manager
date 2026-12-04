<!--
  Settings → Forensic chain-of-custody (Phase 43), wired (roadmap 17.5t).

  Until 2026-11-18 a placeholder: its switches lived here and were
  forgotten on close, the TSA URL went nowhere, and Generate / Import /
  Export only said "staged". Now:

  - "Sign every new job", "Show manifest after each job" and the TSA URL
    are the settings draft's `provenance` group: saved by Apply or OK,
    put back by Cancel, like every other setting;
  - the key buttons act at once (an action inside Settings, the fleet's
    rule): Generate makes a signing key (asking first when one would be
    replaced), Import takes a PKCS#8 PEM ed25519 key from a file, Export
    writes its public half where the person chooses. The key itself never
    reaches this page; its fingerprint does.
-->
<script lang="ts">
  import { onMount } from "svelte";
  import { open as openDialog, save as saveDialog } from "@tauri-apps/plugin-dialog";

  import { askConfirm } from "../ask";
  import { t } from "../i18n";
  import {
    provenanceExportPublicKey,
    provenanceImportKey,
    provenanceKeygen,
    provenanceKeyStatus,
  } from "../ipc";
  import { pushToast } from "../stores";
  import type { ProvenanceSettingsDto, SettingsDto } from "../types";

  let {
    settings = $bindable(),
    save,
  }: {
    settings: SettingsDto;
    /** A control changed: the draft moved (nothing is saved here). */
    save: () => void;
  } = $props();

  const DEFAULTS: ProvenanceSettingsDto = { enableByDefault: false, showAfterJob: true, tsaUrl: "" };

  // An older backend sends no group: the defaults, written into the draft
  // the first time a control moves.
  const group = $derived(settings.provenance ?? DEFAULTS);

  function set(patch: Partial<ProvenanceSettingsDto>) {
    settings = { ...settings, provenance: { ...group, ...patch } };
    save();
  }

  let fingerprint = $state<string | null>(null);
  // A portable install's key is in the drive's credential vault (S-48).
  let locked = $state(false);
  let busy = $state(false);

  onMount(() => {
    provenanceKeyStatus()
      .then((k) => {
        fingerprint = k.fingerprint;
        locked = k.locked;
      })
      .catch(() => (fingerprint = null));
  });

  async function act(work: () => Promise<void>) {
    if (busy) return;
    busy = true;
    try {
      await work();
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    } finally {
      busy = false;
    }
  }

  const onGenerateKey = () =>
    act(async () => {
      if (fingerprint && !(await askConfirm(t("provenance-settings-keys-replace-confirm")))) return;
      fingerprint = (await provenanceKeygen()).fingerprint;
      pushToast("success", "provenance-settings-keys-made");
    });

  const onImportKey = () =>
    act(async () => {
      const picked = await openDialog({
        multiple: false,
        filters: [{ name: "PEM", extensions: ["pem", "key"] }],
      });
      if (typeof picked !== "string") return;
      fingerprint = (await provenanceImportKey(picked)).fingerprint;
      pushToast("success", "provenance-settings-keys-imported");
    });

  const onExportKey = () =>
    act(async () => {
      const dest = await saveDialog({
        defaultPath: "freally-provenance-public.pem",
        filters: [{ name: "PEM", extensions: ["pem"] }],
      });
      if (typeof dest !== "string") return;
      await provenanceExportPublicKey(dest);
      pushToast("success", "provenance-settings-keys-exported");
    });
</script>

<section class="tab-body">
  <h3>{t("provenance-settings-heading")}</h3>
  <p class="hint">{t("provenance-settings-hint")}</p>

  <label class="row">
    <input
      type="checkbox"
                    class="hw-switch"
                    role="switch"
      checked={group.enableByDefault}
      onchange={(e) => set({ enableByDefault: e.currentTarget.checked })}
      data-testid="provenance-enable"
    />
    <span>{t("provenance-settings-enable-default")}</span>
  </label>

  <label class="row">
    <input
      type="checkbox"
                    class="hw-switch"
                    role="switch"
      checked={group.showAfterJob}
      onchange={(e) => set({ showAfterJob: e.currentTarget.checked })}
      data-testid="provenance-show-after"
    />
    <span>{t("provenance-settings-show-after-job")}</span>
  </label>

  <label class="field">
    <span>{t("provenance-settings-tsa-url-label")}</span>
    <input
      type="url"
      placeholder="https://freetsa.org/tsr"
      value={group.tsaUrl}
      oninput={(e) => set({ tsaUrl: e.currentTarget.value })}
      data-testid="provenance-tsa-url"
    />
    <small class="hint">{t("provenance-settings-tsa-url-hint")}</small>
  </label>

  <h4>{t("provenance-settings-keys-heading")}</h4>
  <div class="key-actions">
    <button type="button" class="secondary" onclick={onGenerateKey} disabled={busy} data-testid="provenance-keygen">
      {t("provenance-settings-keys-generate")}
    </button>
    <button type="button" class="secondary" onclick={onImportKey} disabled={busy} data-testid="provenance-import">
      {t("provenance-settings-keys-import")}
    </button>
    <button
      type="button"
      class="secondary"
      onclick={onExportKey}
      disabled={busy || !fingerprint}
      data-testid="provenance-export"
    >
      {t("provenance-settings-keys-export")}
    </button>
  </div>
  <p class="fingerprint" data-testid="provenance-fingerprint">
    {fingerprint ??
      (locked ? t("provenance-settings-keys-locked") : t("provenance-settings-keys-none"))}
  </p>
</section>

<style>
  .tab-body {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }
  h3 {
    margin: 0 0 0.25rem 0;
  }
  h4 {
    margin: 1rem 0 0.25rem 0;
  }
  .hint {
    color: var(--color-text-2);
    font-size: 0.9em;
    margin: 0;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
  }
  .field input {
    padding: 0.4rem 0.5rem;
  }
  .key-actions {
    display: flex;
    gap: 0.5rem;
    flex-wrap: wrap;
  }
  .fingerprint {
    font-family: var(--font-mono, monospace);
    font-size: 0.85em;
    color: var(--color-text-2);
    margin: 0;
  }
</style>
