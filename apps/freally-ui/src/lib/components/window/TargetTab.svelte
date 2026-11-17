<!--
  The Target tab (owner, 2026-11-17: "it needs to have the "Target" …
  "Options" and stuff that Teracopy has"): where the new job goes. Type or
  browse a folder, star it as a favorite, or pick one: favorites and the
  recent ones, the folders open in Explorer (Finder) now, and the drives
  with how much room each has left.
-->
<script lang="ts">
  import { onMount } from "svelte";
  import { open as openDialog } from "@tauri-apps/plugin-dialog";

  import Icon from "./Icon.svelte";
  import { formatBytes } from "../../format";
  import { t } from "../../i18n";
  import {
    destinationFreeBytes,
    favoritesList,
    favoritesRecentPairs,
    favoritesRemove,
    favoritesSave,
    listDrives,
    openFolders,
  } from "../../ipc";
  import { pushToast } from "../../stores";
  import { newTarget } from "../../window-selection";
  import type { DriveDto, FavoriteDto } from "../../types";

  let favorites = $state<FavoriteDto[]>([]);
  let recent = $state<{ path: string; usedAtMs: number }[]>([]);
  let folders = $state<string[]>([]);
  let drives = $state<DriveDto[]>([]);
  let free = $state<number | null>(null);

  /** A bookmark's destination folder (a pair's, or the bookmark's own). */
  const placeOf = (f: FavoriteDto) => (f.kind === "pair" ? f.destination : f.path);
  const starred = $derived(favorites.filter((f) => f.kind !== "source" && placeOf(f)));
  const same = (a: string, b: string) => a.replace(/[\\/]+$/, "").toLowerCase() === b.replace(/[\\/]+$/, "").toLowerCase();
  const isStarred = $derived(!!$newTarget && starred.some((f) => same(placeOf(f), $newTarget)));

  async function load() {
    const [fav, pairs, open, disks] = await Promise.allSettled([favoritesList(), favoritesRecentPairs(), openFolders(), listDrives()]);
    if (fav.status === "fulfilled") favorites = fav.value;
    if (pairs.status === "fulfilled") {
      const seen: { path: string; usedAtMs: number }[] = [];
      for (const p of pairs.value) if (!seen.some((s) => same(s.path, p.destination))) seen.push({ path: p.destination, usedAtMs: p.usedAtMs });
      recent = seen.slice(0, 12);
    }
    if (open.status === "fulfilled") folders = open.value;
    if (disks.status === "fulfilled") drives = disks.value;
  }

  onMount(() => {
    void load();
  });

  // How much room the picked target has.
  $effect(() => {
    const path = $newTarget;
    free = null;
    if (!path) return;
    void destinationFreeBytes(path)
      .then((n) => {
        if ($newTarget === path) free = n;
      })
      .catch(() => {});
  });

  async function browse() {
    const picked = await openDialog({ directory: true, multiple: false, title: t("window-target-browse") });
    if (typeof picked === "string") newTarget.set(picked);
  }

  async function toggleStar() {
    const path = $newTarget;
    if (!path) return;
    try {
      const existing = starred.find((f) => same(placeOf(f), path));
      favorites = existing
        ? await favoritesRemove(existing.id)
        : await favoritesSave({
            id: "",
            label: path.split(/[\\/]/).filter(Boolean).at(-1) ?? path,
            kind: "destination",
            path,
            destination: "",
            hotkey: "",
          });
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  const used = (d: DriveDto) => (d.totalBytes > 0 ? 1 - d.freeBytes / d.totalBytes : 0);
  const day = (ms: number) => new Date(ms).toLocaleDateString(undefined, { month: "short", day: "numeric" });
</script>

<div class="target" data-testid="target-tab">
  <div class="pathrow">
    <label class="field">
      <span class="sr-only">{t("window-target")}</span>
      <input type="text" bind:value={$newTarget} placeholder={t("window-target-placeholder")} spellcheck="false" data-testid="target-path" />
      {#if free !== null}<span class="free">{t("window-free", { size: formatBytes(free) })}</span>{/if}
    </label>
    <button
      type="button"
      class="btn star"
      aria-pressed={isStarred}
      onclick={toggleStar}
      disabled={!$newTarget}
      title={t("window-target-star")}
      aria-label={t("window-target-star")}
      data-testid="target-star"
    >
      <Icon name="star" />
    </button>
    <button type="button" class="btn" onclick={browse} data-testid="target-browse">{t("window-target-browse")}</button>
  </div>

  <div class="cols">
    <section>
      <h3>{t("window-target-favorites")}</h3>
      {#each starred as f (f.id)}
        <button type="button" class="place" class:on={same(placeOf(f), $newTarget)} onclick={() => newTarget.set(placeOf(f))} title={placeOf(f)}>
          <Icon name="folder" /><span class="p">{placeOf(f)}</span><span class="starred"><Icon name="star" size={14} /></span>
        </button>
      {/each}
      {#each recent.filter((r) => !starred.some((f) => same(placeOf(f), r.path))) as r (r.path)}
        <button type="button" class="place" class:on={same(r.path, $newTarget)} onclick={() => newTarget.set(r.path)} title={r.path}>
          <Icon name="folder" /><span class="p">{r.path}</span><span class="dim">{day(r.usedAtMs)}</span>
        </button>
      {/each}
      {#if starred.length === 0 && recent.length === 0}<p class="none">{t("window-target-none")}</p>{/if}
    </section>
    <section>
      <h3>{t("window-target-open")}</h3>
      {#each folders as path (path)}
        <button type="button" class="place" class:on={same(path, $newTarget)} onclick={() => newTarget.set(path)} title={path}>
          <Icon name="folder" /><span class="p">{path}</span>
        </button>
      {/each}
      {#if folders.length === 0}<p class="none">{t("window-target-open-none")}</p>{/if}
    </section>
    <section>
      <h3>{t("window-target-drives")}</h3>
      {#each drives as d (d.root)}
        <button type="button" class="drive" class:full={used(d) > 0.9} onclick={() => newTarget.set(d.root)} title={d.root}>
          <span class="dtop">
            <span class="p">{d.root.replace(/[\\/]+$/, "") || "/"}{d.label ? ` ${d.label}` : ""}</span>
            <span class="mono">{t("window-drive-free", { free: formatBytes(d.freeBytes), total: formatBytes(d.totalBytes) })}</span>
          </span>
          <span class="bar" role="meter" aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.round(used(d) * 100)} aria-label={t("window-drive-used")}>
            <i style:width={`${Math.round(used(d) * 100)}%`}></i>
          </span>
        </button>
      {/each}
    </section>
  </div>
</div>

<style>
  .target {
    display: grid;
    gap: 14px;
    padding: 14px 16px 16px;
    align-content: start;
  }

  .pathrow {
    display: flex;
    gap: 8px;
  }

  .field {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 10px;
    border: 1px solid var(--color-border, var(--border));
    border-radius: 8px;
    background: var(--color-surface, var(--surface));
  }

  .field:focus-within {
    border-color: var(--color-primary);
  }

  .field input {
    flex: 1;
    min-width: 0;
    padding: 7px 0;
    border: 0;
    outline: none;
    background: transparent;
    color: var(--color-text, var(--fg));
    font: inherit;
  }

  .free {
    flex: none;
    font-size: 12px;
    color: var(--fg-dim);
  }

  .btn {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 6px 12px;
    border: 1px solid var(--color-border, var(--border));
    border-radius: 8px;
    background: var(--color-surface, var(--surface));
    color: var(--color-text, var(--fg));
    font: inherit;
  }

  /* The star is a toggle: gray off, white under the pointer, green on. */
  .star {
    color: var(--fg-dim);
  }
  .star:hover:not(:disabled) {
    color: var(--color-text, var(--fg));
  }
  .star[aria-pressed="true"],
  .star[aria-pressed="true"]:hover:not(:disabled) {
    color: var(--color-primary-ink);
  }

  .cols {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
    gap: 22px;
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

  .place,
  .drive {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 5px 6px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--color-text, var(--fg));
    font: inherit;
    font-size: 12.5px;
    text-align: start;
  }

  .place:hover,
  .drive:hover {
    background: color-mix(in srgb, var(--color-text, var(--fg)) 6%, transparent);
  }

  .place.on {
    background: color-mix(in srgb, var(--color-primary) 14%, transparent);
  }

  .place > :global(.icon:first-child) {
    color: var(--color-warning, var(--warn));
  }

  .p {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .starred {
    color: var(--color-primary-ink);
  }

  .dim,
  .none {
    color: var(--fg-dim);
    font-size: 12px;
  }

  .none {
    margin: 4px 6px;
  }

  .drive {
    display: grid;
    gap: 4px;
  }

  .dtop {
    display: flex;
    justify-content: space-between;
    gap: 8px;
  }

  .mono {
    flex: none;
    font-family: var(--plot-mono, var(--mono));
    font-size: 11px;
    color: var(--fg-dim);
  }

  .bar {
    display: block;
    height: 5px;
    border-radius: 3px;
    background: color-mix(in srgb, var(--color-text, var(--fg)) 12%, transparent);
    overflow: hidden;
  }

  .bar i {
    display: block;
    height: 100%;
    background: var(--color-primary);
  }

  .drive.full .bar i {
    background: var(--color-warning, var(--warn));
  }
</style>
