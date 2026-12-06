<!--
  Root component.

  Layout is a single-column flex: Header (56px) → ProgressBar (6px)
  → JobList (flex 1) → Footer (32px). The list container is also
  the drag-drop surface — actual paths arrive from the Rust side via
  the `drop-received` event, not from an HTML `drop` handler, because
  Tauri's webview intercepts drops at the window level.
-->
<script lang="ts">
  import { askConfirm } from "./lib/ask";
  import { onDestroy, onMount } from "svelte";
  import { watchJobExtras } from "./lib/job-extras";

  import { ensureMobileTransport, stopMobileTransport } from "./lib/mobile-transport";

  import Header from "./lib/components/Header.svelte";
  import Footer from "./lib/components/Footer.svelte";
  import ProgressBar from "./lib/components/ProgressBar.svelte";
  import HistoryRail from "./lib/components/window/HistoryRail.svelte";
  import JobPane from "./lib/components/window/JobPane.svelte";
  import CompactView, { leaveCompact } from "./lib/components/window/CompactView.svelte";
  import WhenDoneWatcher from "./lib/components/WhenDoneWatcher.svelte";
  import { compactView, railOpen, selection } from "./lib/window-selection";
  import { CHAIN_FOCUS } from "./lib/chain";
  import { held } from "./lib/held";
  import ContextMenu from "./lib/components/ContextMenu.svelte";
  import DetailsDrawer from "./lib/components/DetailsDrawer.svelte";
  import DropStagingDialog from "./lib/components/DropStagingDialog.svelte";
  import ErrorModal from "./lib/components/ErrorModal.svelte";
  import ErrorPromptDrawer from "./lib/components/ErrorPromptDrawer.svelte";
  import ConflictBatchModal from "./lib/components/ConflictBatchModal.svelte";
  import ErrorLogDrawer from "./lib/components/ErrorLogDrawer.svelte";
  import HistoryDrawer from "./lib/components/HistoryDrawer.svelte";
  import TotalsDrawer from "./lib/components/TotalsDrawer.svelte";
  import MobileOnboardingModal from "./lib/components/MobileOnboardingModal.svelte";
  import SettingsModal from "./lib/components/SettingsModal.svelte";
  import ResumePromptModal from "./lib/components/ResumePromptModal.svelte";
  import SyncDrawer from "./lib/components/SyncDrawer.svelte";
  import LibraryDrawer from "./lib/components/LibraryDrawer.svelte";
  import TaskCenter from "./lib/components/TaskCenter.svelte";
  import RepositoryWizard from "./lib/components/RepositoryWizard.svelte";
  import Toast from "./lib/components/Toast.svelte";
  import EulaGate from "./lib/components/EulaGate.svelte";
  import PasteChooserModal from "./lib/components/PasteChooserModal.svelte";
  import FirstRunCopyHandler from "./lib/components/FirstRunCopyHandler.svelte";
  import CopyRivalsDialog from "./lib/components/CopyRivalsDialog.svelte";
  import UndoPreviewModal from "./lib/components/UndoPreviewModal.svelte";
  import SidecarVerifyModal from "./lib/components/SidecarVerifyModal.svelte";
  import HashInspectorModal from "./lib/components/HashInspectorModal.svelte";
  import ReauditResultModal from "./lib/components/ReauditResultModal.svelte";
  import FileListImportModal from "./lib/components/FileListImportModal.svelte";

  import { invoke } from "@tauri-apps/api/core";

  import { i18nVersion, initI18n, t } from "./lib/i18n";
  import { initTheme } from "./lib/theme";
  import {
    closeSyncDrawer,
    currentF2Mode,
    dropped,
    errorDisplayMode,
    fileListImport,
    hashInspectorPaths,
    initStores,
    initTaskListeners,
    openUndoPreview,
    refreshRepos,
    jobs,
    openSettings,
    pasteChooser,
    copyRivals,
    pushToast,
    reauditResult,
    setF2Mode,
    sidecarVerifyResult,
    syncDrawerOpen,
    undoPreview,
  } from "./lib/stores";
  import {
    cancelJob,
    ejectVolume,
    eulaStatus,
    getSettings,
    pauseJob,
    removeJob,
    resumeJob,
    revealInFolder,
    // FFM-M19 — per-job priority actions on the job context menu.
    queueBoostJob,
    queueClearBoost,
    sidecarCreate,
    trashDelete,
    undoLastCandidate,
    onEvent,
  } from "./lib/ipc";
  import { type Boost, boostOutlived } from "./lib/boost";
  // A menu item's failure is shown, not dropped (B-114).
  import { orToast } from "./lib/or-toast";
  import type { ContextMenuItem, EulaStatus, JobDto, PendingResumeDto, SettingsDto } from "./lib/types";

  let detailsJob: JobDto | null = $state(null);
  let contextMenu:
    | { job: JobDto; x: number; y: number; items: ContextMenuItem[] }
    | null = $state(null);

  // Phase 20 — boot-time resume prompt state. `null` until the
  // initial `pending_resumes()` IPC returns; an empty array means
  // "no work to resume" and the modal stays hidden.
  let pendingResumes: PendingResumeDto[] = $state([]);
  // The window's name, read again once the translations land: read once,
  // before them, it stayed "{window-title}" (found by the app leg, 2026-11-18).
  const windowTitle = $derived.by(() => {
    void $i18nVersion;
    return t("window-title");
  });
  let autoResume: boolean = $state(false);

  // Phase 37 follow-up #2 — first-launch mobile-companion
  // onboarding modal. Decided once at mount; subsequent toggles are
  // driven by the modal's own dismiss / pair-now actions.
  let mobileOnboardingOpen = $state(false);

  let storesCleanup: (() => void) | null = null;
  let themeCleanup: (() => void) | null = null;
  let f2KeyCleanup: (() => void) | null = null;
  let taskListenersCleanup: (() => void) | null = null;

  // First-run EULA gate: `null` while the status loads, then the
  // backend's answer. Until the current EULA version is accepted the
  // main UI neither renders nor boots (no stores, no listeners, no
  // backend chatter beyond `eula_status` itself).
  let eula: EulaStatus | null = $state(null);

  // Phase 45.5 — F2 toggles `auto_enqueue_next` on the registry so
  // every subsequent enqueue piles into the running queue rather
  // than spawning a parallel one. Window-scoped (not the system-wide
  // `tauri-plugin-global-shortcut`) — F2 is too common a per-app
  // shortcut to grab globally. Skipped while the user is typing in
  // an input/textarea/contenteditable so a real rename gesture
  // isn't intercepted.
  function isTypingTarget(el: EventTarget | null): boolean {
    if (!(el instanceof HTMLElement)) return false;
    const tag = el.tagName;
    if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") return true;
    if (el.isContentEditable) return true;
    return false;
  }

  async function onF2Keydown(e: KeyboardEvent): Promise<void> {
    if (e.key !== "F2") return;
    if (e.altKey || e.ctrlKey || e.metaKey || e.shiftKey) return;
    if (isTypingTarget(e.target)) return;
    e.preventDefault();
    const next = !currentF2Mode();
    const applied = await setF2Mode(next);
    pushToast(
      "info",
      applied ? "queue-f2-toggled-on" : "queue-f2-toggled-off",
    );
  }

  // FFM-M02 — Ctrl+Z opens the undo preview for the newest succeeded
  // copy/move job. Window-scoped; skipped while typing so a text-field
  // undo is never hijacked.
  let undoFetching = false;
  async function onUndoKeydown(e: KeyboardEvent): Promise<void> {
    if (e.key.toLowerCase() !== "z" || !(e.ctrlKey || e.metaKey)) return;
    if (e.altKey || e.shiftKey) return;
    if (isTypingTarget(e.target)) return;
    e.preventDefault();
    if (undoFetching) return;
    undoFetching = true;
    try {
      const plan = await undoLastCandidate();
      if (plan) openUndoPreview(plan);
      else pushToast("info", "toast-undo-nothing");
    } catch (err) {
      pushToast("error", err instanceof Error ? err.message : String(err));
    } finally {
      undoFetching = false;
    }
  }

  let jobExtrasCleanup: (() => void) | null = null;

  onMount(async () => {
    themeCleanup = initTheme();
    // Fire the gate-status fetch alongside i18n init — independent
    // round-trips; the gate needs i18n only to *render*.
    const eulaPromise = eulaStatus().catch((err) => {
      console.error("[eula_status]", err);
      return null;
    });
    await initI18n();
    // The `??` fallback covers only a missing backend (plain-browser
    // dev). The e2e fixture mocks `eula_status` explicitly, and the
    // shipped app always has the command registered — an error there
    // is logged above rather than silently swallowed.
    eula = (await eulaPromise) ?? { version: "", text: "", accepted: true };
    if (eula.accepted) await bootMain();
  });

  function onEulaAccepted() {
    if (eula) eula = { ...eula, accepted: true };
    void bootMain();
  }

  // Everything that boots the main UI — stores, listeners, hotkeys,
  // resume prompts — runs only after the EULA gate clears.
  // Set when the main UI goes. A stop that arrives after an await from
  // then on is used at once: onDestroy had already run, so the stores'
  // and the tasks' listeners stayed for good (Gemini's review, B-105).
  let appGone = false;

  async function bootMain() {
    const stores = await initStores();
    if (appGone) {
      stores();
      return;
    }
    // Roadmap 17.5aj — a chain panel's Expand: its copy here, with its file
    // list, the compact view left for the full window.
    const chainFocus = held(() =>
      onEvent<{ id: number }>(CHAIN_FOCUS, ({ id }) => {
        selection.set({ kind: "job", id });
        if ($compactView) {
          compactView.set(false);
          void leaveCompact();
        }
      }),
    );
    storesCleanup = () => {
      stores();
      chainFocus();
    };
    jobExtrasCleanup = watchJobExtras();
    const tasks = await initTaskListeners();
    if (appGone) {
      tasks();
      return;
    }
    taskListenersCleanup = tasks;
    void refreshRepos();
    window.addEventListener("keydown", onF2Keydown);
    window.addEventListener("keydown", onUndoKeydown);
    f2KeyCleanup = () => {
      window.removeEventListener("keydown", onF2Keydown);
      window.removeEventListener("keydown", onUndoKeydown);
    };
    // Phase 20 — fetch the pending-resume list once at mount. The
    // Rust side populated `AppState::startup_unfinished` from the
    // journal during `lib.rs::run`. Failure surfaces an empty list
    // (the journal opens are best-effort).
    try {
      pendingResumes = await invoke<PendingResumeDto[]>("pending_resumes");
      const settings = await invoke<SettingsDto>("get_settings");
      autoResume = settings.general.autoResumeInterrupted;
      // Phase 37 follow-up #2 — show the mobile-companion
      // onboarding modal once. Skip if the user already paired a
      // phone or has explicitly dismissed.
      if (appGone) return;
      const dismissed = settings.general.mobileOnboardingDismissed === true;
      const hasPairings =
        Array.isArray(settings.mobile?.pairings) &&
        settings.mobile.pairings.length > 0;
      if (!dismissed && !hasPairings) {
        mobileOnboardingOpen = true;
      }

      // "Always connect to Mobile App", finally doing what it says.
      // Registering the persisted peer-id at launch is the whole point of
      // the setting — without it a paired phone can only reach this
      // desktop while Settings → Mobile happens to be the open tab, and
      // its "Retry connection" dials a peer-id nobody is registered
      // under. Requires a pairing: announcing an id no phone will call is
      // pointless traffic.
      if (settings.mobile?.autoConnect && hasPairings && settings.mobile.desktopPeerId) {
        ensureMobileTransport({
          peerId: settings.mobile.desktopPeerId,
          brokerHost: settings.mobile.peerjsBroker ?? "",
          onState: () => {},
        });
      }
    } catch (err) {
      console.error("[pending_resumes]", err);
    }
  }

  onDestroy(() => {
    appGone = true;
    stopMobileTransport();
    storesCleanup?.();
    jobExtrasCleanup?.();
    themeCleanup?.();
    f2KeyCleanup?.();
    taskListenersCleanup?.();
  });

  // FFM-M22 — the text a screen reader hears when the queue changes
  // shape. Counts, not percentages: the *announcement* only changes on
  // a state transition, so assistive tech doesn't talk over the user on
  // every progress tick. (The derivation itself still recomputes with
  // `$jobs`, which is why it is a single pass rather than three
  // `.filter().length` traversals.)
  const queueCounts = $derived.by(() => {
    let running = 0;
    let done = 0;
    let failed = 0;
    for (const j of $jobs) {
      if (j.state === "running") running++;
      else if (j.state === "succeeded") done++;
      else if (j.state === "failed") failed++;
    }
    return { running, done, failed };
  });
  // Keyed on the three numbers, so the Fluent lookup runs only when one
  // of them actually moves.
  const queueAnnouncement = $derived(
    queueCounts.running === 0 && queueCounts.done === 0 && queueCounts.failed === 0
      ? ""
      : t("a11y-queue-status", queueCounts),
  );

  // FFM-M19 — at most one job is boosted at a time, and we remember
  // exactly which siblings the boost paused. Resuming "everything"
  // instead would restart jobs the user had paused by hand before the
  // boost, which is the failure the backend's `clear_boost(ids)`
  // signature exists to prevent.
  // Held as one object so a boosted job id can never be recorded
  // without the sibling list that undoes it — or without the queue
  // that list belongs to. `clear_boost` resolves the ids inside the
  // queue it is handed, so clearing a boost taken in queue A against
  // queue B silently resumes nothing and strands A's siblings paused.
  let boost = $state<Boost | null>(null);

  // A boost whose job ended or left the list is cleared, its siblings let
  // go: Clear Boost is offered only while the job is active, so they stayed
  // paused for good (Gemini's review, B-106).
  $effect(() => {
    if (!boostOutlived(boost, $jobs) || boost === null) return;
    const done = boost;
    boost = null;
    queueClearBoost(done.queueId, done.paused).catch((e) =>
      pushToast("error", e instanceof Error ? e.message : String(e)),
    );
  });

  async function toggleBoost(job: JobDto): Promise<void> {
    try {
      if (boost?.jobId === job.id) {
        await queueClearBoost(boost.queueId, boost.paused);
        boost = null;
        return;
      }
      // Clear any prior boost first so its siblings don't stay paused
      // behind a second one.
      if (boost !== null) {
        await queueClearBoost(boost.queueId, boost.paused);
        // Cleared now, whatever the new boost does: kept, a failed boost
        // left it standing to be cleared again (B-106).
        boost = null;
      }
      boost = {
        queueId: job.queueId,
        jobId: job.id,
        paused: await queueBoostJob(job.queueId, job.id),
      };
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
  }

  function contextItemsFor(job: JobDto): ContextMenuItem[] {
    const items: ContextMenuItem[] = [];
    const isRunning = job.state === "running";
    const isPaused = job.state === "paused";
    const isActive = isRunning || isPaused || job.state === "pending";
    items.push({
      id: "pause",
      label: t("menu-pause"),
      icon: "pause",
      disabled: !isRunning,
      onClick: () => orToast(pauseJob(job.id)),
    });
    items.push({
      id: "resume",
      label: t("menu-resume"),
      icon: "play",
      disabled: !isPaused,
      onClick: () => orToast(resumeJob(job.id)),
    });
    items.push({
      id: "cancel",
      label: t("menu-cancel"),
      icon: "x",
      disabled: !isActive,
      onClick: () => orToast(cancelJob(job.id)),
      tone: "danger",
    });
    items.push({
      id: "remove",
      label: t("menu-remove"),
      icon: "trash",
      onClick: () => orToast(removeJob(job.id)),
      tone: "danger",
    });
    // FFM-M19 — per-job priority. The boost pauses running siblings so
    // this job gets the bandwidth; it is meaningless once a job has
    // finished, so it follows the same `isActive` gate as cancel.
    //
    // There is deliberately no "run next" here. `enqueue_jobs` spawns a
    // runner for every source immediately and `run_job` starts the job
    // as its first act, so no job is ever Pending and queue order is
    // display-only — the item could never change what runs next.
    // Re-shipping it needs a real permit pool first.
    items.push({
      id: "boost",
      label: boost?.jobId === job.id ? t("action-clear-boost") : t("action-boost"),
      icon: "refresh",
      disabled: !isActive,
      onClick: () => void toggleBoost(job),
    });
    items.push({
      id: "reveal-src",
      label: t("menu-reveal-source"),
      icon: "external-link",
      onClick: () => orToast(revealInFolder(job.src)),
    });
    items.push({
      id: "trash-src",
      label: t("menu-trash-source"),
      icon: "trash",
      onClick: () => void trashJobSource(job),
    });
    if (job.dst) {
      items.push({
        id: "reveal-dst",
        label: t("menu-reveal-destination"),
        icon: "external-link",
        onClick: () => orToast(revealInFolder(job.dst!)),
      });
      items.push({
        id: "eject-dst",
        label: t("menu-eject-destination"),
        icon: "upload",
        onClick: () => void ejectJobDestination(job),
      });
      items.push({
        id: "sidecar-dst",
        label: t("menu-create-checksums"),
        icon: "file-text",
        onClick: () => void createChecksums(job),
      });
    }
    return items;
  }

  // FFM-M03 — send a job's source to the OS trash (recoverable),
  // honoring the confirm-before-trash safety toggle.
  async function trashJobSource(job: JobDto): Promise<void> {
    try {
      const settings = await getSettings();
      if (
        settings.safety?.confirmTrashDelete !== false &&
        !(await askConfirm(t("trash-confirm", { path: job.src })))
      ) {
        return;
      }
      const report = await trashDelete([job.src]);
      pushToast(
        report.failed > 0 ? "error" : "success",
        t("toast-trash-done", { trashed: report.trashed, failed: report.failed }),
      );
    } catch (err) {
      pushToast("error", err instanceof Error ? err.message : String(err));
    }
  }

  // FFM-M08 — write a SHA-256 (GNU-style) checksum sidecar for a
  // completed job's destination tree.
  async function createChecksums(job: JobDto): Promise<void> {
    if (!job.dst) return;
    try {
      const report = await sidecarCreate(job.dst, "sha256", "gnu");
      pushToast(
        "success",
        t("toast-checksums-created", { files: report.files }),
      );
    } catch (err) {
      pushToast("error", err instanceof Error ? err.message : String(err));
    }
  }

  // FFM-M04 — flush + safely eject the volume a job's destination
  // lives on.
  async function ejectJobDestination(job: JobDto): Promise<void> {
    if (!job.dst) return;
    try {
      await ejectVolume(job.dst);
      pushToast("success", "toast-eject-done");
    } catch (err) {
      pushToast("error", t("toast-eject-failed", {
        error: err instanceof Error ? err.message : String(err),
      }));
    }
  }

  function openContextMenu(e: MouseEvent, job: JobDto) {
    const MENU_WIDTH = 180;
    const MENU_HEIGHT_ESTIMATE = 32 * 6;
    const x = Math.min(e.clientX, window.innerWidth - MENU_WIDTH - 8);
    const y = Math.min(e.clientY, window.innerHeight - MENU_HEIGHT_ESTIMATE - 8);
    contextMenu = { job, x, y, items: contextItemsFor(job) };
  }

  function closeContextMenu() {
    contextMenu = null;
  }

  // Re-emit the jobs store so TS knows it's used reactively.
  $effect(() => {
    void $jobs.length;
  });
</script>

<main class="app" aria-label={windowTitle}>
  {#if eula && !eula.accepted}
  <!-- First-run EULA gate: the main UI below stays unmounted until
       the current version is accepted (or the app quits). -->
  <EulaGate status={eula} onAccepted={onEulaAccepted} />
  {:else if eula}
  {#if $compactView}
  <!-- The compact view: the job in progress, at most four files in flight. -->
  <CompactView />
  {:else}
  <Header />
  <!-- The main window, TeraCopy's way and Freally's look (owner,
       2026-11-17): the history on the left (the new job, the queue's
       jobs as cards, the past jobs; click, restart, remove, clear), the
       picked job on the right with its tabs (File list, Target, Options,
       Status, Log). Dropping files anywhere on the window still works:
       Tauri delivers drops for the whole window. -->
  <div class="workspace" class:folded={!$railOpen}>
    {#if $railOpen}
      <HistoryRail
        onContextMenu={openContextMenu}
        onOpenDetails={(job) => {
          detailsJob = job;
        }}
      />
    {/if}
    <JobPane />
  </div>
  <!-- Thin aggregate bar across the bottom (TeraCopy-style),
       sitting directly above the Footer counters. -->
  <ProgressBar />
  <Footer />

  <!-- FFM-M22 — queue announcements for screen readers.

       `ProgressBar` already carries proper `role="progressbar"`
       semantics, but a live region on a continuously-changing
       percentage would announce over everything else the user is
       doing. This announces *discrete transitions* only — the counts
       of running / done / failed jobs — so a blind user hears "3
       running, 1 failed" when it changes and nothing in between. -->
  <div class="sr-only" role="status" aria-live="polite" aria-atomic="true">
    {queueAnnouncement}
  </div>

  {#if detailsJob}
    <DetailsDrawer
      job={detailsJob}
      onClose={() => {
        detailsJob = null;
      }}
    />
  {/if}

  {#if contextMenu}
    <ContextMenu
      items={contextMenu.items}
      x={contextMenu.x}
      y={contextMenu.y}
      onClose={closeContextMenu}
    />
  {/if}
  {/if}

  <!-- Everything below is mounted in both views. The compact view used to
       replace it all, so a collision or error raised there had no prompt to
       answer it (the paused copy waited for good) and When done never
       fired (Gemini's review, B-67). -->
  <WhenDoneWatcher />

  {#if $dropped.length > 0}
    <DropStagingDialog paths={$dropped} />
  {/if}

  <!-- FFM-M01: paste-time engine chooser (Windows Explorer or Freally). -->
  {#if $pasteChooser}
    <PasteChooserModal request={$pasteChooser} />
  {/if}

  <!-- Asked once at the first start: who copies Explorer's pastes. -->
  <FirstRunCopyHandler />

  <!-- Freally made the default: another app's copy handler answers first. -->
  {#if $copyRivals}
    <CopyRivalsDialog rivals={$copyRivals} />
  {/if}

  <!-- FFM-M02: undo preview (Ctrl+Z / history-row Undo). -->
  {#if $undoPreview}
    <UndoPreviewModal plan={$undoPreview} />
  {/if}

  <!-- FFM-M08: checksum sidecar verify result (drag a sidecar in). -->
  {#if $sidecarVerifyResult}
    <SidecarVerifyModal report={$sidecarVerifyResult} />
  {/if}

  <!-- FFM-M09: hash inspector (footer button / Explorer hash verb). -->
  {#if $hashInspectorPaths}
    <HashInspectorModal seedPaths={$hashInspectorPaths} />
  {/if}

  <!-- FFM-M11: verify-only re-audit result. -->
  {#if $reauditResult}
    <ReauditResultModal report={$reauditResult} />
  {/if}

  <!-- FFM-M13: file-list import (Header → Import list…). -->
  {#if $fileListImport}
    <FileListImportModal
      list={$fileListImport.list}
      manifest={$fileListImport.manifest}
    />
  {/if}

  <!-- Phase 8 error prompt (modal or drawer) + Phase 22 aggregate
       conflict dialog + historical error-log drawer. The aggregate
       conflict dialog supersedes the per-file modal: it opens once
       per job and stays open as collisions stream in, auto-resolves
       rows that match the active ConflictProfile, and persists the
       user's pattern rules as reusable profiles. -->
  {#if $errorDisplayMode === "drawer"}
    <ErrorPromptDrawer />
  {:else}
    <ErrorModal />
  {/if}
  <ConflictBatchModal />
  <ErrorLogDrawer />

  <!-- Phase 9: SQLite history drawer -->
  <HistoryDrawer />

  <!-- Phase 10: lifetime totals drawer -->
  <TotalsDrawer />

  <!-- Phase 11b: Settings modal (Phase 12 extends with more tabs) -->
  <SettingsModal />


  <!-- Phase 37 follow-up #2: first-launch mobile companion onboarding. -->
  <MobileOnboardingModal
    open={mobileOnboardingOpen}
    onClose={() => (mobileOnboardingOpen = false)}
    onOpenSettings={() => openSettings("mobile")}
  />

  <!-- Phase 20: resume prompt for unfinished jobs from a prior crash -->
  <ResumePromptModal
    rows={pendingResumes}
    {autoResume}
    onClose={() => (pendingResumes = [])}
  />

  <!-- Phase 25: two-way sync pair drawer -->
  {#if $syncDrawerOpen}
    <SyncDrawer onClose={closeSyncDrawer} />
  {/if}

  <!-- Phase 49: unified Library drawer (gates itself internally) -->
  <LibraryDrawer />
  <TaskCenter />
  <RepositoryWizard />

  <Toast />
  {/if}
</main>

<style>
  :root {
    --accent: #4f8cff;
    --ok: #3faf6a;
    --warn: #e4a040;
    --error: #d95757;
    --verify: #7a4fb3;
    /* The names components ask for under other spellings: each one defined
       here (or per theme below), so no component's own fallback, picked for
       one theme, paints the other (found 2026-11-17: white text on white in
       the Sync drawer, the repository wizard, the Task center).
       tests/unit/theme-variables.test.ts */
    --danger: var(--error);
    --text-on-danger: #ffffff;
    --color-accent: var(--accent);
    --accent-hover: #3b74e0;
    --mono: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
    --font-mono: var(--mono);
    --text: var(--fg);
    --text-muted: var(--fg-dim);
    --muted: var(--fg-dim);
    --color-fg: var(--fg);
    --color-muted: var(--fg-dim);
    --color-panel: var(--surface);
  }

  :global(html) {
    height: 100%;
  }

  :global(body) {
    margin: 0;
    height: 100%;
    font-family:
      system-ui,
      -apple-system,
      "Segoe UI",
      Roboto,
      "Helvetica Neue",
      Arial,
      sans-serif;
    font-size: 13px;
    background: var(--bg, #fafafa);
    color: var(--fg, #1f1f1f);
  }

  :global(#app) {
    height: 100%;
  }

  :global(html[data-theme="dark"]) {
    --bg: #18181a;
    --surface: #202024;
    --fg: #ececec;
    --fg-strong: #ffffff;
    --fg-dim: #a0a0a8;
    --border: rgba(255, 255, 255, 0.12);
    --hover: rgba(255, 255, 255, 0.06);
    --row-selected: rgba(79, 140, 255, 0.18);
    --muted-strong: #b4b4bc;
    --surface-alt: rgba(255, 255, 255, 0.05);
    --surface-2: rgba(255, 255, 255, 0.05);
    --input-bg: #151518;
    --button-bg: rgba(255, 255, 255, 0.07);
    --button-bg-hover: rgba(255, 255, 255, 0.12);
    --danger-bg: rgba(217, 87, 87, 0.12);
    --success: #5fce72;
    --warning: #e4a040;
    --color-ok: #5fce72;
    --color-warn: #e4a040;
  }

  :global(html:not([data-theme="dark"])) {
    --bg: #fafafa;
    --surface: #ffffff;
    --fg: #1f1f1f;
    --fg-strong: #1f1f1f;
    --fg-dim: #6a6a6a;
    --border: rgba(0, 0, 0, 0.1);
    --hover: rgba(0, 0, 0, 0.04);
    --row-selected: rgba(79, 140, 255, 0.1);
    --muted-strong: #4a4a4a;
    --surface-alt: rgba(0, 0, 0, 0.04);
    --surface-2: rgba(128, 128, 128, 0.05);
    --input-bg: #ffffff;
    --button-bg: rgba(0, 0, 0, 0.04);
    --button-bg-hover: rgba(0, 0, 0, 0.08);
    --danger-bg: rgba(192, 0, 0, 0.05);
    --success: #1e7d3a;
    --warning: #b45309;
    --color-ok: #1a6b1a;
    --color-warn: #9a6600;
  }

  @media (prefers-contrast: more) {
    :root {
      --accent: #1f5bc8;
      --error: #a52020;
      --ok: #1e6b3c;
    }

    /* FFM-M22 — a high-contrast user needs the focus ring to be the
       loudest thing on screen, not a 1px tint. */
    :global(:focus-visible) {
      outline: 3px solid var(--accent);
      outline-offset: 2px;
    }
  }

  /* FFM-M22 — accessibility stable-gate.

     Before this, only the F2 tab pulse honored `prefers-reduced-motion`;
     every other transition and animation ran regardless. Rather than
     auditing each component's transitions one at a time — and having
     the next one added quietly reintroduce the problem — kill motion
     globally for users who ask for it. `0.01ms` rather than `0` so
     `transitionend` / `animationend` handlers still fire and no
     component waits forever for an event that never comes. */
  @media (prefers-reduced-motion: reduce) {
    :global(*),
    :global(*::before),
    :global(*::after) {
      animation-duration: 0.01ms !important;
      animation-iteration-count: 1 !important;
      transition-duration: 0.01ms !important;
      scroll-behavior: auto !important;
    }
  }

  /* FFM-M22 — a visible focus indicator everywhere the keyboard can
     land. `:focus-visible` (not `:focus`) so a mouse click doesn't
     paint a ring the pointer user never asked for. */
  :global(:focus-visible) {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }

  /* FFM-M22 — screen-reader-only text: available to assistive tech,
     invisible on screen, and still focusable (no `display: none`). */
  :global(.sr-only) {
    position: absolute;
    width: 1px;
    height: 1px;
    padding: 0;
    margin: -1px;
    overflow: hidden;
    clip: rect(0, 0, 0, 0);
    white-space: nowrap;
    border: 0;
  }

  /* Modal background blur — the suite-wide Havoc standard, applied
     once here so every dialog backdrop inherits it (every modal's
     full-screen overlay carries the `backdrop` class). Each backdrop
     blurs only what is beneath it, so when dialogs stack the
     companion dialog above stays crisp while the app behind both is
     blurred. No transition is attached, so reduced-motion needs no
     special casing; browsers without backdrop-filter keep the plain
     dim overlay. */
  :global(.backdrop) {
    backdrop-filter: blur(6px);
    -webkit-backdrop-filter: blur(6px);
  }

  /* Respect reduced transparency: keep the dim, drop the blur. */
  @media (prefers-reduced-transparency: reduce) {
    :global(.backdrop) {
      backdrop-filter: none;
      -webkit-backdrop-filter: none;
    }
  }

  .app {
    display: flex;
    flex-direction: column;
    height: 100%;
    width: 100%;
    position: relative;
    overflow: hidden;
  }

  .workspace {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: clamp(240px, 26%, 320px) minmax(0, 1fr);
  }

  .workspace.folded {
    grid-template-columns: minmax(0, 1fr);
  }
</style>
