<!--
  The saved conflict profiles (Settings → Transfer). A profile is saved
  from the conflict dialog ("Save as profile"); here it is listed, made
  the one every new job starts with, or deleted. Both are actions on a
  saved profile, so they act at once (the fleet's Settings rule: an
  action inside Settings acts at once, as loading a profile does).
-->
<script lang="ts">
  import { onMount } from "svelte";

  import { askConfirm } from "../ask";
  import { t } from "../i18n";
  import { deleteConflictProfile, listConflictProfiles, setActiveConflictProfile } from "../ipc";
  import { pushToast } from "../stores";

  let names = $state<string[]>([]);
  let active = $state<string | null>(null);
  let busy = $state(false);

  async function refresh() {
    const listing = await listConflictProfiles();
    names = listing.names;
    active = listing.active;
  }

  onMount(() => {
    refresh().catch((e) => pushToast("error", String(e)));
  });

  async function choose(name: string) {
    busy = true;
    try {
      active = await setActiveConflictProfile(name);
    } catch (e) {
      pushToast("error", String(e));
    } finally {
      busy = false;
    }
  }

  async function remove(name: string) {
    if (!(await askConfirm(t("settings-conflict-profiles-delete-confirm", { name })))) return;
    busy = true;
    try {
      await deleteConflictProfile(name);
      await refresh();
    } catch (e) {
      pushToast("error", String(e));
    } finally {
      busy = false;
    }
  }
</script>

<h4 class="subheading">{t("settings-conflict-profiles-heading")}</h4>
<p class="hint">{t("settings-conflict-profiles-hint")}</p>
<div class="conflict-profiles" role="radiogroup" aria-label={t("settings-conflict-profiles-heading")}>
  <label class="row">
    <input
      type="radio"
      name="conflict-profile"
      checked={active === null}
      disabled={busy}
      onchange={() => choose("")}
    />
    <span>{t("settings-conflict-profiles-none")}</span>
  </label>
  {#each names as name (name)}
    <div class="row">
      <label>
        <input
          type="radio"
          name="conflict-profile"
          value={name}
          checked={active === name}
          disabled={busy}
          onchange={() => choose(name)}
        />
        <span>{name}</span>
      </label>
      <button
        type="button"
        class="tiny danger"
        disabled={busy}
        aria-label={t("settings-conflict-profiles-delete", { name })}
        onclick={() => remove(name)}
      >
        {t("settings-profile-delete")}
      </button>
    </div>
  {/each}
  {#if names.length === 0}
    <p class="empty">{t("settings-conflict-profiles-empty")}</p>
  {/if}
</div>

<style>
  .conflict-profiles {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .conflict-profiles .row {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .conflict-profiles label {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
</style>
