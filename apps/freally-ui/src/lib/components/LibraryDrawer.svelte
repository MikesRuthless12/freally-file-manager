<!--
  Phase 49 — Library drawer.

  A unified view over the content-addressed chunk Repository, behind the
  Footer's "Library" button. Additive: the History / Sync / Totals
  drawers are unchanged. Three sub-views plus a dedup "hero":

  - Live      — the repository at a glance (stored vs effective, chunks).
  - Snapshots — the unified snapshot timeline (copy / sync / version /
                backup), newest first.
  - Versions  — per-file rolling versions (Phase 42), looked up by path.

  Reads are advisory: a "repository-unavailable" error renders the
  empty/unavailable state rather than surfacing a toast.
-->
<script lang="ts">
  import { askConfirm } from "../ask";
  import { panelIn, panelOut } from "../fx/transitions";
  import GrowthChart from "./GrowthChart.svelte";
  import Icon from "../icons/Icon.svelte";
  import { escapeToClose } from "../a11y";
  import BackupSourcesView from "./BackupSourcesView.svelte";
  import RestoreModal from "./RestoreModal.svelte";
  import { save, open as openDialog } from "@tauri-apps/plugin-dialog";
  import { i18nVersion, t } from "../i18n";
  import { formatBytes } from "../format";
  import {
    mountBackendName,
    mountRepoSnapshot,
    unmountRepoSnapshot,
    listVersions,
    pruneVersions,
    selectVersionsToPrune,
    repositoryCompact,
    repositoryReplicate,
    repositoryRemoteGet,
    repositoryRemoteSet,
    listBackends,
    repositoryCompressionGet,
    repositoryCompressionSet,
    repositoryDiff,
    repositoryExportReport,
    repositoryForget,
    repositoryGc,
    repositoryPrunePolicy,
    repositoryReport,
    repositorySetPinned,
    repositorySetLabel,
    repositorySetDescription,
    repositorySetTags,
    repositoryRepair,
    repositorySnapshots,
    repositorySources,
    repositoryStats,
    repositoryVerify,
    type RepoCompressionSettings,
    type RepoReportDto,
    type RepoSourceDto,
    type RepositorySnapshotDto,
    type RepositoryStatsDto,
    type SnapshotDiffDto,
    type VersionRecordDto,
  } from "../ipc";
  import {
    closeLibraryDrawer,
    libraryDrawerOpen,
    openRepositoryWizard,
    openTaskCenter,
    pushToast,
    repos,
  } from "../stores";

  type SubView =
    | "overview"
    | "live"
    | "snapshots"
    | "compare"
    | "reports"
    | "versions"
    | "sources";
  const SUB_VIEWS: SubView[] = [
    "overview",
    "live",
    "snapshots",
    "compare",
    "reports",
    "versions",
    "sources",
  ];

  let subView = $state<SubView>("overview");
  let stats = $state<RepositoryStatsDto | null>(null);
  let sources = $state<RepoSourceDto[]>([]);
  let snapshots = $state<RepositorySnapshotDto[]>([]);
  let versions = $state<VersionRecordDto[]>([]);
  let versionPath = $state("");
  let unavailable = $state(false);
  let restoreSnapshotId = $state<number | null>(null);
  let compareFrom = $state<number | null>(null);
  let compareTo = $state<number | null>(null);
  let diffResult = $state<SnapshotDiffDto | null>(null);
  let report = $state<RepoReportDto | null>(null);
  let pruneKeepLast = $state(10);
  let compressionMode = $state("off");

  // Refresh stats + snapshots whenever the drawer opens, and whenever the
  // active repository changes under it. The wizard ("Repository") opens
  // over the drawer: a repository made, connected, switched to or forgotten
  // there left the drawer showing the old one ("Repository unavailable"
  // after the first was made) until it was closed and opened again. Found
  // by the app leg (2026-11-17, `@library.backup`).
  const activeRepo = $derived($repos.find((r) => r.active)?.id ?? null);
  $effect(() => {
    if ($libraryDrawerOpen) {
      void activeRepo;
      report = null;
      compareFrom = null;
      compareTo = null;
      diffResult = null;
      void refresh();
      void loadCompression();
      void loadSources();
    }
  });

  // Lazily compute the report the first time the Reports tab is opened.
  $effect(() => {
    if ($libraryDrawerOpen && subView === "reports" && report === null) {
      void loadReport();
    }
  });

  async function refresh() {
    unavailable = false;
    try {
      const [s, snaps] = await Promise.all([
        repositoryStats(),
        repositorySnapshots(),
      ]);
      stats = s;
      // Newest first for the timeline.
      snapshots = snaps.slice().reverse();
      // Default the compare pickers to "previous → newest".
      if (snapshots.length >= 2 && compareFrom === null) {
        compareFrom = snapshots[1].id;
        compareTo = snapshots[0].id;
      }
      // The Overview's cards come from the same snapshots: a backup just
      // made (the Sources tab calls this when one completes) shows there at
      // once, not only after the drawer is opened again (found by the app
      // leg, 2026-11-17, `@library.backup`).
      void loadSources();
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e);
      if (msg === "repository-unavailable") {
        unavailable = true;
      } else {
        pushToast("error", msg);
      }
    }
  }

  async function loadVersions() {
    const path = versionPath.trim();
    if (!path) {
      versions = [];
      return;
    }
    try {
      versions = await listVersions(path);
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  // Older versions of the file pruned, keeping the newest N: what would go
  // is counted first, and asked.
  let keepVersions = $state(3);
  async function pruneOldVersions() {
    const path = versionPath.trim();
    if (!path) return;
    const policy = { kind: "last-n" as const, n: Math.max(1, Math.floor(keepVersions)) };
    try {
      const doomed = await selectVersionsToPrune(path, policy, Date.now());
      if (doomed.length === 0) {
        pushToast("info", t("library-version-prune-none"));
        return;
      }
      if (!(await askConfirm(t("library-version-prune-confirm", { count: doomed.length })))) return;
      const removed = await pruneVersions(path, policy, Date.now());
      pushToast("success", t("library-version-pruned", { count: removed }));
      await loadVersions();
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  function fmtDate(ms: number): string {
    return new Date(ms).toLocaleString();
  }

  function savedPct(ratio: number): string {
    return `${Math.round(ratio * 100)}%`;
  }

  async function forget(id: number) {
    try {
      await repositoryForget(id);
      pushToast("info", t("snapshot-forget-toast"));
      await refresh();
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  async function reclaimSpace() {
    try {
      const r = await repositoryGc();
      pushToast(
        "success",
        t("repo-gc-done", {
          chunks: r.chunksSwept,
          bytes: formatBytes(r.bytesReclaimed),
        }),
      );
      await refresh();
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  // Phase 50g — which configured cloud remote holds the pack objects.
  // Applied at the next launch: the store's backend is fixed when the
  // store opens, and swapping it under a live repository would strand
  // the unsealed active pack.
  let packRemote = $state("");
  let remoteNames = $state<string[]>([]);

  async function loadRemoteChoice(): Promise<void> {
    try {
      packRemote = (await repositoryRemoteGet()).backend;
      remoteNames = (await listBackends()).map((b) => b.name);
    } catch (e) {
      console.error("[repository_remote_get]", e);
    }
  }

  async function saveRemoteChoice(name: string): Promise<void> {
    try {
      await repositoryRemoteSet({ backend: name, cacheDir: "" });
      packRemote = name;
      pushToast("info", t("repo-remote-restart"));
    } catch (e) {
      pushToast("error", t(typeof e === "string" ? e : String(e)));
    }
  }

  // Phase 50h — the 3-2-1 push. `replicate_to` shipped with 50h but was
  // reachable only from a smoke test; this is the affordance.
  async function doReplicate() {
    try {
      const dst = await openDialog({ directory: true, multiple: false });
      if (typeof dst !== "string") return;
      openTaskCenter();
      const r = await repositoryReplicate(dst);
      pushToast(
        "success",
        t("repo-replicate-done", {
          copied: r.snapshotsCopied,
          skipped: r.snapshotsSkipped,
        }),
      );
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  async function fullCompact() {
    try {
      await repositoryCompact();
      openTaskCenter();
      pushToast("info", t("library-compact-started"));
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  async function doVerify(deep: boolean) {
    try {
      const r = await repositoryVerify(null, deep);
      if (r.isClean) {
        pushToast("success", t("repo-verify-clean", { files: r.filesChecked, chunks: r.chunksChecked }));
      } else {
        pushToast("error", t("repo-verify-damaged", { missing: r.missing, corrupt: r.corrupt }));
      }
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  async function doRepair() {
    try {
      const dry = await repositoryRepair(true, false);
      if (dry.removedIds.length === 0) {
        pushToast("success", t("repo-repair-none"));
        return;
      }
      if (!(await askConfirm(t("repo-repair-confirm", { n: dry.removedIds.length })))) return;
      const done = await repositoryRepair(true, true);
      pushToast("success", t("repo-repair-removed", { n: done.removedIds.length }));
      await refresh();
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  async function doCompare() {
    if (compareFrom === null || compareTo === null) return;
    try {
      diffResult = await repositoryDiff(compareFrom, compareTo);
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  async function loadReport() {
    try {
      report = await repositoryReport(10);
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e);
      if (msg !== "repository-unavailable") pushToast("error", msg);
    }
  }

  async function exportReport() {
    const path = await save({
      filters: [
        { name: "Markdown", extensions: ["md"] },
        { name: "JSON", extensions: ["json"] },
      ],
    });
    if (typeof path !== "string") return;
    const format: "md" | "json" = path.toLowerCase().endsWith(".json") ? "json" : "md";
    try {
      await repositoryExportReport(path, 10, format);
      pushToast("success", t("report-exported", { path }));
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  // Phase 49p — inline snapshot metadata editing. The backend and IPC
  // have supported label / description / tags since 49p shipped; only
  // this surface was missing.
  let editingId = $state<number | null>(null);
  let editLabel = $state("");
  let editDescription = $state("");
  let editTags = $state("");
  let editBusy = $state(false);

  function startEdit(s: RepositorySnapshotDto) {
    editingId = s.id;
    editLabel = s.label;
    editDescription = s.description;
    editTags = s.tags.join(", ");
  }

  function cancelEdit() {
    editingId = null;
  }

  async function saveEdit(id: number) {
    editBusy = true;
    try {
      // `set_tags` replaces the whole list, so the input is the full
      // set. Blank segments are dropped: "a, ,b" must not create an
      // empty tag that can never be selected or removed again.
      const tags = editTags
        .split(",")
        .map((x) => x.trim())
        .filter((x) => x.length > 0);
      await repositorySetLabel(id, editLabel);
      await repositorySetDescription(id, editDescription);
      await repositorySetTags(id, tags);
      editingId = null;
      await refresh();
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    } finally {
      editBusy = false;
    }
  }

  // A snapshot mounts only where this build has a mount backend (as in
  // History): the default build has none, and offers no Mount.
  let mountBackend = $state<string | null>(null);
  let mountedSnaps = $state<Set<number>>(new Set());
  $effect(() => {
    if (mountBackend !== null) return;
    mountBackendName()
      .then((name) => (mountBackend = name))
      .catch((e) => console.error("[mount_backend_name]", e));
  });
  async function toggleMount(id: number) {
    try {
      if (mountedSnaps.has(id)) {
        await unmountRepoSnapshot(id);
        mountedSnaps = new Set([...mountedSnaps].filter((x) => x !== id));
        return;
      }
      const picked = await openDialog({ directory: true, multiple: false, title: t("mount-picker-title") });
      if (typeof picked !== "string") return;
      const dto = await mountRepoSnapshot(id, picked);
      mountedSnaps = new Set([...mountedSnaps, id]);
      pushToast("success", t("mount-toast-mounted", { path: dto.mountpoint }));
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  async function togglePin(id: number, pinned: boolean) {
    try {
      await repositorySetPinned(id, pinned);
      await refresh();
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  async function doPrune() {
    try {
      const removed = await repositoryPrunePolicy(pruneKeepLast, null, Date.now());
      if (removed.length === 0) {
        pushToast("info", t("repo-prune-none"));
      } else {
        await repositoryGc(); // reclaim the now-orphaned chunks
        pushToast("success", t("repo-prune-removed", { n: removed.length }));
      }
      await refresh();
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  async function loadCompression() {
    try {
      compressionMode = (await repositoryCompressionGet()).mode;
      await loadRemoteChoice();
    } catch {
      // advisory; ignore
    }
  }

  async function loadSources() {
    try {
      sources = await repositorySources();
    } catch {
      // advisory; ignore
    }
  }

  async function setCompression(mode: string) {
    const c: RepoCompressionSettings =
      mode === "auto"
        ? { mode: "auto", level: 3 }
        : mode === "always"
          ? { mode: "always", level: 3 }
          : { mode: "off" };
    try {
      await repositoryCompressionSet(c);
      compressionMode = mode;
      pushToast("info", t("storage-compression-restart"));
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }
</script>

{#if $libraryDrawerOpen}
  <aside class="drawer"
    in:panelIn
    out:panelOut aria-label={t("library-title")} use:escapeToClose={closeLibraryDrawer}>
    {#key $i18nVersion}
      <header>
        <h2>{t("library-title")}</h2>
        <button class="repo-switch" type="button" onclick={openRepositoryWizard}>
          {t("repo-switcher-label")}
        </button>
        <button
          class="close"
          type="button"
          aria-label={t("action-close")}
          onclick={closeLibraryDrawer}
        >
          <Icon name="x" size={16} />
        </button>
      </header>

      {#if unavailable}
        <p class="notice">{t("library-unavailable")}</p>
      {:else}
        {#if stats}
          <div class="hero">
            <span class="hero-num">💾 {formatBytes(stats.storedBytes)}</span>
            <span class="hero-sub">
              {#if stats.effectiveBytes > 0}
                {t("library-hero-savings", {
                  effective: formatBytes(stats.effectiveBytes),
                  pct: savedPct(stats.savedRatio),
                })}
              {:else}
                {t("library-hero-empty", { chunks: stats.chunkCount })}
              {/if}
            </span>
          </div>
        {/if}

        <div class="tabs" role="tablist">
          {#each SUB_VIEWS as id (id)}
            <button
              type="button"
              role="tab"
              class="tab"
              class:active={subView === id}
              aria-selected={subView === id}
              onclick={() => (subView = id)}
            >
              {t(`library-tab-${id}`)}
            </button>
          {/each}
        </div>

        {#if subView === "overview"}
          {#if sources.length === 0}
            <p class="empty">{t("library-source-empty")}</p>
          {:else}
            <ul class="source-cards">
              {#each sources as s (s.source)}
                <li>
                  <div class="src-head">
                    <span class="src-path">{s.source || t("library-source-unknown")}</span>
                    <span class="kind-chip">{t(`repo-kind-${s.latestKind}`)}</span>
                  </div>
                  <div class="src-meta">
                    <span>{t("library-source-snapshots", { n: s.snapshotCount })}</span>
                    <span>{formatBytes(s.latestSize)}</span>
                    <span
                      >{t("library-source-latest", {
                        when: new Date(s.latestMs).toLocaleDateString(),
                      })}</span
                    >
                  </div>
                </li>
              {/each}
            </ul>
          {/if}
        {:else if subView === "live"}
          {#if stats}
            <dl class="grid">
              <div>
                <dt>{t("library-stat-stored")}</dt>
                <dd>{formatBytes(stats.storedBytes)}</dd>
              </div>
              <div>
                <dt>{t("library-stat-effective")}</dt>
                <dd>{formatBytes(stats.effectiveBytes)}</dd>
              </div>
              <div>
                <dt>{t("library-stat-snapshots")}</dt>
                <dd>{stats.snapshotCount}</dd>
              </div>
              <div>
                <dt>{t("library-stat-chunks")}</dt>
                <dd>{stats.chunkCount}</dd>
              </div>
              {#if stats.compressionRatio > 0}
                <div>
                  <dt>{t("library-stat-compression")}</dt>
                  <dd>{savedPct(stats.compressionRatio)}</dd>
                </div>
              {/if}
            </dl>
            <div class="compression-ctl">
              <label class="ret-label">
                {t("storage-compression")}
                <select
                  value={compressionMode}
                  onchange={(e) => setCompression(e.currentTarget.value)}
                >
                  <option value="off">{t("storage-compression-off")}</option>
                  <option value="auto">{t("storage-compression-auto")}</option>
                  <option value="always">{t("storage-compression-always")}</option>
                </select>
              </label>
              <span class="meta">{t("storage-compression-restart")}</span>
            </div>
            <div class="reclaim">
              <button type="button" onclick={reclaimSpace}>
                {t("library-reclaim")}
              </button>
              <button type="button" onclick={fullCompact}>
                {t("library-compact")}
              </button>
              <button type="button" onclick={() => void doReplicate()}>
                {t("repo-action-replicate")}
              </button>
              <label class="pack-remote">
                {t("repo-remote-label")}
                <select
                  value={packRemote}
                  onchange={(e) => void saveRemoteChoice(e.currentTarget.value)}
                >
                  <option value="">{t("repo-remote-local")}</option>
                  {#each remoteNames as name (name)}
                    <option value={name}>{name}</option>
                  {/each}
                </select>
              </label>
              <button type="button" onclick={() => doVerify(false)}>
                {t("repo-action-verify")}
              </button>
              <button type="button" onclick={() => doVerify(true)}>
                {t("repo-action-verify-deep")}
              </button>
              <button type="button" onclick={doRepair}>
                {t("repo-action-repair")}
              </button>
            </div>
          {:else}
            <p class="empty">{t("library-loading")}</p>
          {/if}
        {:else if subView === "snapshots"}
          {#if snapshots.length === 0}
            <p class="empty">{t("library-snapshot-empty")}</p>
          {:else}
            <div class="prune-bar">
              <label class="ret-label">
                {t("repo-prune-keep-last")}
                <input type="number" min="1" bind:value={pruneKeepLast} />
              </label>
              <button type="button" onclick={doPrune}>{t("repo-prune-title")}</button>
            </div>
            <ul class="list">
              {#each snapshots as s (s.id)}
                <li>
                  <span class="snap-head">
                    <span class="kind kind-{s.kind}">{t(`repo-kind-${s.kind}`)}</span>
                    {#if s.pinned}
                      <span class="pin-badge">📌 {t("repo-pinned-badge")}</span>
                    {/if}
                  </span>
                  {#if editingId === s.id}
                    <span class="snap-edit">
                      <label>
                        {t("snapshot-field-label")}
                        <input bind:value={editLabel} disabled={editBusy} />
                      </label>
                      <label>
                        {t("snapshot-field-description")}
                        <input bind:value={editDescription} disabled={editBusy} />
                      </label>
                      <label>
                        {t("snapshot-field-tags")}
                        <input bind:value={editTags} disabled={editBusy} />
                      </label>
                    </span>
                  {:else}
                    <span class="label">{s.label}</span>
                    {#if s.description}
                      <span class="meta">{s.description}</span>
                    {/if}
                    {#if s.tags.length > 0}
                      <span class="meta snap-tags">{s.tags.join(", ")}</span>
                    {/if}
                  {/if}
                  <span class="meta">
                    {fmtDate(s.createdAtMs)} ·
                    {t("library-snapshot-files", { n: s.fileCount })} ·
                    {formatBytes(s.totalSize)}
                  </span>
                  <span class="snap-actions">
                    {#if editingId === s.id}
                      <button
                        type="button"
                        onclick={() => void saveEdit(s.id)}
                        disabled={editBusy}
                      >
                        {t("action-save")}
                      </button>
                      <button type="button" onclick={cancelEdit} disabled={editBusy}>
                        {t("action-cancel")}
                      </button>
                    {:else}
                      <button type="button" onclick={() => startEdit(s)}>
                        {t("action-edit")}
                      </button>
                    {/if}
                    <button type="button" onclick={() => togglePin(s.id, !s.pinned)}>
                      {s.pinned ? t("repo-unpin") : t("repo-pin")}
                    </button>
                    <button type="button" onclick={() => (restoreSnapshotId = s.id)}>
                      {t("restore-browse")}
                    </button>
                    {#if mountBackend && mountBackend !== "noop"}
                      <button type="button" onclick={() => void toggleMount(s.id)}>
                        {mountedSnaps.has(s.id) ? t("mount-action-unmount") : t("mount-action-mount")}
                      </button>
                    {/if}
                    <button type="button" class="danger" onclick={() => forget(s.id)}>
                      {t("snapshot-forget")}
                    </button>
                  </span>
                </li>
              {/each}
            </ul>
          {/if}
        {:else if subView === "compare"}
          {#if snapshots.length < 2}
            <p class="empty">{t("repo-diff-pick-two")}</p>
          {:else}
            <div class="compare-bar">
              <select bind:value={compareFrom}>
                {#each snapshots as s (s.id)}
                  <option value={s.id}>
                    {fmtDate(s.createdAtMs)} · {t(`repo-kind-${s.kind}`)}
                  </option>
                {/each}
              </select>
              <span aria-hidden="true">→</span>
              <select bind:value={compareTo}>
                {#each snapshots as s (s.id)}
                  <option value={s.id}>
                    {fmtDate(s.createdAtMs)} · {t(`repo-kind-${s.kind}`)}
                  </option>
                {/each}
              </select>
              <button type="button" onclick={doCompare}>{t("library-tab-compare")}</button>
            </div>
            {#if diffResult}
              <div class="diff-summary">
                <span>
                  {t("repo-diff-summary", {
                    added: diffResult.added,
                    removed: diffResult.removed,
                    modified: diffResult.modified,
                  })}
                </span>
                <span class="meta">
                  {t("repo-diff-bytes-added", {
                    bytes: formatBytes(diffResult.bytesAdded),
                  })}
                </span>
              </div>
              {@const changed = diffResult.files.filter((f) => f.change !== "unchanged")}
              {#if changed.length === 0}
                <p class="empty">{t("repo-change-unchanged")}</p>
              {:else}
                <ul class="list">
                  {#each changed as f (f.path)}
                    <li>
                      <span class="change change-{f.change}">{t(`repo-change-${f.change}`)}</span>
                      <span class="label" title={f.path}>{f.path}</span>
                    </li>
                  {/each}
                </ul>
              {/if}
            {/if}
          {/if}
        {:else if subView === "reports"}
          {#if report === null}
            <p class="empty">{t("library-loading")}</p>
          {:else}
            <div class="report">
              <p class="report-dedup">
                {t("report-dedup-ratio", { pct: Math.round(report.dedupRatio * 100) })}
              </p>
              {#if report.growth.length > 1}
                <div class="growth">
                  <GrowthChart growth={report.growth} />
                </div>
              {/if}
              <h3>{t("report-by-kind-title")}</h3>
              <ul class="list">
                {#each report.byKind as k (k.kind)}
                  <li class="report-row">
                    <span class="kind kind-{k.kind}">{t(`repo-kind-${k.kind}`)}</span>
                    <span class="meta">{k.count} · {formatBytes(k.effectiveBytes)}</span>
                  </li>
                {/each}
              </ul>
              {#if report.topFiles.length > 0}
                <h3>{t("report-top-files-title")}</h3>
                <ul class="list">
                  {#each report.topFiles as f (f.path)}
                    <li class="report-row">
                      <span class="label" title={f.path}>{f.path}</span>
                      <span class="meta">
                        {t("report-file-versions", { n: f.versions })} · {formatBytes(f.maxSize)}
                      </span>
                    </li>
                  {/each}
                </ul>
              {/if}
              <div class="reclaim">
                <button type="button" onclick={exportReport}>{t("report-export")}</button>
              </div>
            </div>
          {/if}
        {:else if subView === "sources"}
          <BackupSourcesView {refresh} />
        {:else}
          <div class="version-bar">
            <input
              type="text"
              placeholder={t("library-version-path-ph")}
              bind:value={versionPath}
              onkeydown={(e) => e.key === "Enter" && loadVersions()}
            />
            <button type="button" onclick={loadVersions}>
              {t("library-version-load")}
            </button>
          </div>
          {#if versions.length === 0}
            <p class="empty">{t("library-version-empty")}</p>
          {:else}
            <ul class="list">
              {#each versions as v (v.rowId)}
                <li>
                  <span class="label">{fmtDate(v.tsMs)}</span>
                  <span class="meta">{formatBytes(v.size)}</span>
                </li>
              {/each}
            </ul>
            <div class="version-bar">
              <label>
                {t("library-version-keep")}
                <input type="number" min="1" bind:value={keepVersions} />
              </label>
              <button type="button" onclick={() => void pruneOldVersions()}>{t("library-version-prune")}</button>
            </div>
          {/if}
        {/if}
      {/if}

      {#if restoreSnapshotId !== null}
        <RestoreModal
          snapshotId={restoreSnapshotId}
          onClose={() => (restoreSnapshotId = null)}
          {refresh}
        />
      {/if}
    {/key}
  </aside>
{/if}

<style>
  .drawer {
    position: fixed;
    inset: 0;
    background: var(--surface, #ffffff);
    color: var(--fg, #1f1f1f);
    display: flex;
    flex-direction: column;
    overflow-y: auto;
    z-index: 85;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 16px;
    border-bottom: 1px solid var(--border, rgba(128, 128, 128, 0.3));
  }
  h2 {
    margin: 0;
    font-size: 1.1rem;
  }
  .close {
    background: none;
    border: none;
    cursor: pointer;
    color: inherit;
    padding: 4px;
  }
  /* In the stylesheet, never inline: the fleet cursor takes a stylesheet's
     hand from the mount, and an inline one shows the system's for a frame. */
  .repo-switch {
    background: none;
    border: 1px solid var(--border, #444);
    color: inherit;
    border-radius: 4px;
    font-size: 0.75rem;
    padding: 2px 8px;
    cursor: pointer;
  }
  .hero {
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .hero-num {
    font-size: 1.5rem;
    font-weight: 700;
  }
  .hero-sub {
    color: var(--muted, #666666);
    font-size: 0.9rem;
  }
  .tabs {
    display: flex;
    gap: 4px;
    padding: 0 16px;
    border-bottom: 1px solid var(--border, rgba(128, 128, 128, 0.3));
  }
  .tab {
    background: none;
    border: none;
    padding: 8px 12px;
    cursor: pointer;
    /* Off: gray; under the pointer: white; on: Freally green (17.5j). */
    color: var(--color-text-3);
    border-bottom: 2px solid transparent;
  }
  .tab:hover {
    color: var(--color-text);
  }
  .tab.active,
  .tab.active:hover {
    color: var(--color-primary-ink);
    border-bottom-color: var(--color-primary-ink);
  }
  .grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 12px;
    padding: 16px;
    margin: 0;
  }
  .grid dt {
    color: var(--muted, #666666);
    font-size: 0.85rem;
  }
  .grid dd {
    margin: 0;
    font-size: 1.1rem;
    font-weight: 600;
  }
  .list {
    list-style: none;
    margin: 0;
    padding: 8px 16px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .list li {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 8px;
    border: 1px solid var(--border, rgba(128, 128, 128, 0.2));
    border-radius: 6px;
  }
  .kind {
    font-size: 0.7rem;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--accent, #3b82f6);
  }
  .meta {
    color: var(--muted, #666666);
    font-size: 0.8rem;
  }
  .empty,
  .notice {
    padding: 24px 16px;
    color: var(--muted, #666666);
    text-align: center;
  }
  .version-bar {
    display: flex;
    gap: 8px;
    padding: 12px 16px;
  }
  .version-bar input {
    flex: 1;
    padding: 6px 8px;
  }
  .compare-bar {
    display: flex;
    gap: 6px;
    align-items: center;
    padding: 12px 16px;
    flex-wrap: wrap;
  }
  .compare-bar select {
    flex: 1;
    min-width: 0;
    padding: 4px 6px;
  }
  .diff-summary {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    padding: 0 16px 8px;
    flex-wrap: wrap;
    font-size: 0.85rem;
  }
  .change {
    font-size: 0.7rem;
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }
  .change-added {
    color: #16a34a;
  }
  .change-removed {
    color: var(--danger, #dc2626);
  }
  .change-modified {
    color: #d97706;
  }
  .report {
    padding: 8px 16px;
  }
  .report h3 {
    font-size: 0.9rem;
    margin: 12px 0 6px;
  }
  .report-dedup {
    font-size: 1.1rem;
    font-weight: 600;
    margin: 8px 0;
  }
  .growth {
    margin: 8px 0 12px;
  }
  .list li.report-row {
    flex-direction: row;
    justify-content: space-between;
    align-items: center;
  }
  .snap-actions {
    display: flex;
    gap: 6px;
    margin-top: 4px;
  }
  .prune-bar {
    display: flex;
    gap: 8px;
    align-items: center;
    padding: 12px 16px;
    flex-wrap: wrap;
  }
  .prune-bar input {
    width: 64px;
    padding: 4px 6px;
  }
  .ret-label {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 0.85rem;
  }
  .snap-head {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .pin-badge {
    font-size: 0.7rem;
    color: #d97706;
  }
  .snap-actions button {
    font-size: 0.8rem;
    padding: 2px 8px;
    cursor: pointer;
  }
  .danger {
    color: var(--danger, #dc2626);
  }
  .source-cards {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .source-cards li {
    padding: 10px 16px;
    border-bottom: 1px solid var(--border, #2a2a2a);
  }
  .src-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .src-path {
    font-size: 0.9rem;
    word-break: break-all;
  }
  .kind-chip {
    font-size: 0.7rem;
    padding: 1px 6px;
    border-radius: 4px;
    background: var(--border, #2a2a2a);
    white-space: nowrap;
  }
  .src-meta {
    display: flex;
    gap: 12px;
    margin-top: 4px;
    font-size: 0.78rem;
    opacity: 0.7;
  }
  .compression-ctl {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 16px 8px;
    flex-wrap: wrap;
    font-size: 0.85rem;
  }
  .reclaim {
    padding: 0 16px 12px;
  }
  .reclaim button {
    cursor: pointer;
    padding: 6px 12px;
  }
</style>
