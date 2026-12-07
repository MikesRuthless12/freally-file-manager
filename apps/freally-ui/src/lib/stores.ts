// Svelte stores that mirror the Rust-side queue.
//
// The data flow is one-way: Rust is the source of truth, the UI
// receives events and rebuilds state. Commands that mutate state
// (pause/resume/cancel) fire over IPC and wait for the matching
// event to come back before updating; this keeps the UI and the
// engine in sync even when the engine rejects or ignores a request.

import { setInterfaceSounds } from "./fx/sound";
import { setThemePreference } from "./theme";
import { setAccessibility } from "./accessibility";
import { derived, get, writable, type Readable } from "svelte/store";

import { t } from "./i18n";
import { formatBytes, formatCount } from "./format";
import { completionNotice } from "./completion-notice";
import { liveWork } from "./job-progress";
import { CHAIN_CHANGED, chainExpand, chainOpen, chainState, type ChainDto, waitingToBeShown } from "./chain";
import { sortActivity, tallyActivity } from "./activity-tally";
import {
  enumerateTreeFiles,
  getSettings,
  showDesktopNotice,
  listJobs,
  globals as fetchGlobals,
  onEvent,
  queueList,
  queueSetF2Mode,
  repositoryList,
  sidecarVerify,
  SIDECAR_EXTENSIONS,
  shellTakePending,
  copyRivalsList,
  startCopy,
  startMove,
  systemPaste,
  tasksList,
  type FileListDto,
  type ReauditReport,
  type RepoEntryDto,
  type SidecarVerifyReport,
  type TaskDto,
} from "./ipc";
import {
  EVENTS,
  type ClipboardFilesDetectedDto,
  type CopyRivalDto,
  type CollisionAutoResolvedDto,
  type CollisionPromptDto,
  type CollisionResolvedDto,
  type DropReceivedDto,
  type ErrorDisplayModeWire,
  type ErrorPromptDto,
  type ErrorResolvedDto,
  type FileActivityDto,
  type FileActivityPhase,
  type GlobalsDto,
  type JobDto,
  type JobFailedDto,
  type ProvenanceManifestDto,
  type SourceFoldersKeptDto,
  type JobIdDto,
  type JobProgressDto,
  type PinnedDestinationDto,
  type QueueSnapshotDto,
  type ShellEnqueueDto,
  type ShellRequestDto,
  type ShellSettingsDto,
  type ToastKind,
  type ToastMessage,
  type UndoPlanDto,
} from "./types";

const jobsStore = writable<JobDto[]>([]);
const globalsStore = writable<GlobalsDto>({
  state: "idle",
  activeJobs: 0,
  queuedJobs: 0,
  pausedJobs: 0,
  failedJobs: 0,
  succeededJobs: 0,
  bytesDone: 0,
  bytesTotal: 0,
  rateBps: 0,
  etaSeconds: null,
  errors: 0,
});
const droppedStore = writable<string[]>([]);
const toastStore = writable<ToastMessage[]>([]);
// Phase 8: FIFO of pending prompts. Frontend renders the head;
// `resolve_error` / `resolve_collision` pops on response.
const errorQueueStore = writable<ErrorPromptDto[]>([]);
const collisionQueueStore = writable<CollisionPromptDto[]>([]);

// ---- Phase 22 aggregate conflict dialog state ----
//
// The aggregate dialog stays open for the lifetime of a job and
// shows every collision that occurs — pending, interactively
// resolved, and rule-auto-resolved. Each row carries enough state
// for the dialog to render its two-column view without another
// IPC round-trip:
//
// - `pending`: the oneshot is parked in the Rust registry; the UI
//   renders "action buttons" to let the user resolve.
// - `resolved`: the user picked an action OR a rule auto-resolved.
//   The row shows a checkmark + the chosen action.
//
// A single `batch` store is simpler than two queues because every
// list view the dialog needs (pending, resolved, by-extension)
// derives from the same row set. Cleared on job removal.
export type ConflictBatchRowState =
  | { phase: "pending" }
  | {
      phase: "resolved";
      action: string;
      matchedRulePattern: string | null;
    };

export interface ConflictBatchRow {
  /// The row's own number, its key in the dialog: `src|dst` repeats when
  /// the same file clashes twice, and Svelte 5 refuses a repeated key
  /// (Gemini's review, B-107).
  seq: number;
  jobId: number;
  /// Mirrors CollisionPromptDto.id. `null` when the row is a
  /// rule-auto-resolved event (no interactive prompt was
  /// registered, so there's no id to address later).
  id: number | null;
  src: string;
  dst: string;
  srcSize: number | null;
  srcModifiedMs: number | null;
  dstSize: number | null;
  dstModifiedMs: number | null;
  state: ConflictBatchRowState;
  createdAtMs: number;
}
const conflictBatchStore = writable<ConflictBatchRow[]>([]);
let nextConflictRow = 1;
const errorLogDrawerOpenStore = writable<boolean>(false);
// Phase 9: History drawer open/closed flag + selected detail row.
// The drawer fetches on open; no in-store cache of rows (Rust is
// source of truth).
const historyDrawerOpenStore = writable<boolean>(false);
const historyDetailRowStore = writable<number | null>(null);
// Phase 10: Totals drawer open flag. The drawer fetches fresh
// aggregates on open; no store cache.
const totalsDrawerOpenStore = writable<boolean>(false);
// Phase 11b: Settings modal open flag. Minimal today — General
// tab with Language only — Phase 12 extends to Transfer, Shell,
// Secure-delete, Advanced tabs.
const settingsOpenStore = writable<boolean>(false);
// Phase 25: Sync drawer open flag.
const syncDrawerOpenStore = writable<boolean>(false);
// Phase 49: Library drawer open flag.
const libraryDrawerOpenStore = writable<boolean>(false);
// How error prompts render — mirrors
// `general.error_display_mode` from the settings crate. Seeded by
// `initStores` via `getSettings()`; re-written whenever the user
// flips the toggle in SettingsModal. App.svelte picks between
// ErrorModal and ErrorPromptDrawer based on this value.
const errorDisplayModeStore = writable<ErrorDisplayModeWire>("modal");

// Phase 13d / 16 — the Activity panel doubles as the full file list
// for each queued job. When a new job lands, we recursively enumerate
// its source paths and pre-seed one row per file in a `pending` phase,
// so the user can see the total count + sort by name / size before
// the first byte moves. As the engine fires per-file Started /
// Progress / Completed events, matching rows flip through `start`,
// `progress`, `done` in place. Errors flip to `error`; rows that
// were never pre-seeded (e.g. huge trees past the enumerator's
// overflow cap) still append lazily via the old path.
//
// Cap picked to land under ~50 MB of reactive store memory on
// modest hardware (≈200 B per row × 250 k rows). Enough that most
// users' typical trees sit entirely inside the list; beyond that,
// older completed rows age out so the pending / in-flight rows
// always stay visible at the bottom.
const ACTIVITY_LIMIT = 250_000;
// Derived from the DTO's phase set rather than restated. This was a
// hand-maintained copy and the two drifted the moment FFM-M23 added
// "source-changed" to only one of them: the store kept accepting the
// DTO's phase field while three components compared against a variant
// the store's own type said could not occur.
//
// "pending" is the one genuine addition — a row the store synthesises
// for a file it knows about but the engine has not started yet, so it
// never arrives over IPC and has no place in the DTO type.
export type ActivityPhase = FileActivityPhase | "pending";
interface FileActivityRow {
  key: string;
  jobId: number;
  seq: number;
  src: string;
  dst: string;
  phase: ActivityPhase;
  bytesDone: number;
  bytesTotal: number;
  isDir: boolean;
  message: string | null;
  addedAtMs: number;
}
const fileActivityStore = writable<FileActivityRow[]>([]);
const activityOpenStore = writable<boolean>(
  typeof localStorage !== "undefined"
    ? localStorage.getItem("freally-activity-open") !== "false"
    : true,
);

export type ActivitySortMode =
  | "insertion"
  | "name-asc"
  | "name-desc"
  | "size-asc"
  | "size-desc";
const activitySortStore = writable<ActivitySortMode>(
  (typeof localStorage !== "undefined"
    ? (localStorage.getItem("freally-activity-sort") as ActivitySortMode | null)
    : null) ?? "insertion",
);

export const jobs: Readable<JobDto[]> = { subscribe: jobsStore.subscribe };
export const globals: Readable<GlobalsDto> = {
  subscribe: globalsStore.subscribe,
};
export const dropped: Readable<string[]> = {
  subscribe: droppedStore.subscribe,
};

// FFM-M01 — the paste chooser. Non-null while files that arrived via
// the paste hotkey / intercepted OS copy verb / destination-less CLI
// enqueue await the user's engine choice (System vs Freally).
const pasteChooserStore = writable<ShellEnqueueDto | null>(null);
export const pasteChooser: Readable<ShellEnqueueDto | null> = {
  subscribe: pasteChooserStore.subscribe,
};

/**
 * Other apps' takeovers of Explorer's copies, found when Freally is made
 * the default copy handler: non-null while the question to remove them is
 * open (owner, 2026-11-17: Freally the default "needs to override
 * teracopy's or any other copy app's copying process").
 */
const copyRivalsStore = writable<CopyRivalDto[] | null>(null);
export const copyRivals: Readable<CopyRivalDto[] | null> = {
  subscribe: copyRivalsStore.subscribe,
};

/** Freally was just made the default copy handler: any rival? Ask. */
export async function checkCopyRivals(): Promise<void> {
  try {
    const found = await copyRivalsList();
    copyRivalsStore.set(found.length > 0 ? found : null);
  } catch {
    copyRivalsStore.set(null);
  }
}

export function closeCopyRivals(): void {
  copyRivalsStore.set(null);
}

/**
 * Explorer's requests, taken from where the app keeps them until the
 * window is ready (found 2026-11-17: with the app closed, "Copy with
 * Freally" and "Hash with Freally" did nothing; the request was sent
 * before the page listened).
 */
export async function takeShellRequests(): Promise<void> {
  let requests: ShellRequestDto[];
  try {
    requests = await shellTakePending();
  } catch {
    return;
  }
  // An answer that is not a list (an older app) is no request.
  for (const request of Array.isArray(requests) ? requests : []) {
    if (request.paths.length === 0) continue;
    if (request.kind === "hash") openHashInspector(request.paths);
    else await routeShellEnqueue(request);
  }
}

/**
 * Where a request goes: one with no folder opens the chooser (it asks
 * where). A paste from Explorer names its folder; Settings decides who
 * copies it: ask (the chooser), Freally, or the system's own copy.
 */
async function routeShellEnqueue(dto: ShellEnqueueDto): Promise<void> {
  const destination = dto.destination;
  if (!destination) {
    pasteChooserStore.set(dto);
    return;
  }
  // The chooser window (or Settings) already chose Freally.
  if (dto.engine === "freally") {
    try {
      await copyIntoTheChain(dto, destination);
    } catch (e) {
      pushToast("error", e instanceof Error ? e.message : String(e));
    }
    return;
  }
  let engine: ShellSettingsDto["pasteEngine"] = "ask";
  try {
    engine = (await getSettings()).shell.pasteEngine ?? "ask";
  } catch {
    engine = "ask";
  }
  try {
    if (engine === "freally") {
      await copyIntoTheChain(dto, destination);
    } else if (engine === "windows") {
      const report = await systemPaste(dto.verb, dto.paths, destination);
      pushToast("success", t("toast-system-paste-done", { items: report.items }));
    } else {
      pasteChooserStore.set(dto);
    }
  } catch (e) {
    pushToast("error", e instanceof Error ? e.message : String(e));
  }
}

/**
 * Roadmap 17.5aj — THE COPY CHAIN: a copy Freally takes from Explorer runs in
 * a small panel of its own, chained under the others, never the full window
 * (owner, 2026-11-22). The job is the same job: the main window's rail and
 * history keep it too.
 */
async function copyIntoTheChain(dto: ShellEnqueueDto, destination: string): Promise<void> {
  const ids = dto.verb === "move" ? await startMove(dto.paths, destination) : await startCopy(dto.paths, destination);
  if (ids.length > 0) await chainOpen(ids);
}

/**
 * A question waits on a copy of the chain: that copy is shown here, where the
 * question is (`waitingToBeShown`). Its panel asks too, but one that opened
 * after its copy had asked never heard it (the app leg, 2026-12-06).
 */
function showAskedInChain(): void {
  const asked = [...get(errorQueueStore).map((e) => e.jobId), ...get(collisionQueueStore).map((c) => c.jobId)];
  const job = waitingToBeShown(get(chainStore), asked);
  if (job !== null) void chainExpand(job).catch(() => {});
}

// Roadmap 17.5aj — the copy chain as the app tells it: its jobs, and those
// expanded into this window (Back to the chain shows for them).
const chainStore = writable<ChainDto>({ members: [], expanded: [] });
export const chain: Readable<ChainDto> = { subscribe: chainStore.subscribe };

export function closePasteChooser(): void {
  pasteChooserStore.set(null);
}

// FFM-M08 — checksum sidecar verify result modal.
const sidecarVerifyStore = writable<SidecarVerifyReport | null>(null);
export const sidecarVerifyResult: Readable<SidecarVerifyReport | null> = {
  subscribe: sidecarVerifyStore.subscribe,
};
export function closeSidecarVerify(): void {
  sidecarVerifyStore.set(null);
}

// FFM-M13 — file-list import. Non-null while the import modal is open.
type FileListImportRequest = { list: FileListDto; manifest: string };
const fileListImportStore = writable<FileListImportRequest | null>(null);
export const fileListImport: Readable<FileListImportRequest | null> = {
  subscribe: fileListImportStore.subscribe,
};
export function openFileListImport(list: FileListDto, manifest: string): void {
  fileListImportStore.set({ list, manifest });
}
export function closeFileListImport(): void {
  fileListImportStore.set(null);
}

// FFM-M11 — verify-only re-audit result. Non-null while the report
// modal is open.
const reauditResultStore = writable<ReauditReport | null>(null);
export const reauditResult: Readable<ReauditReport | null> = {
  subscribe: reauditResultStore.subscribe,
};
export function openReauditResult(report: ReauditReport): void {
  reauditResultStore.set(report);
}
export function closeReauditResult(): void {
  reauditResultStore.set(null);
}

// FFM-M09 — hash inspector. Non-null while the panel is open; the
// array is the seed selection (empty when opened from the footer).
const hashInspectorStore = writable<string[] | null>(null);
export const hashInspectorPaths: Readable<string[] | null> = {
  subscribe: hashInspectorStore.subscribe,
};
export function openHashInspector(paths: string[] = []): void {
  hashInspectorStore.set(paths);
}
export function closeHashInspector(): void {
  hashInspectorStore.set(null);
}

/** True when a path's extension is a recognized checksum sidecar. */
export function isSidecarPath(path: string): boolean {
  const dot = path.lastIndexOf(".");
  if (dot < 0) return false;
  const ext = path.slice(dot + 1).toLowerCase();
  return (SIDECAR_EXTENSIONS as readonly string[]).includes(ext);
}

async function runSidecarVerify(sidecar: string): Promise<void> {
  try {
    const report = await sidecarVerify(sidecar);
    sidecarVerifyStore.set(report);
  } catch (err) {
    pushToast("error", err instanceof Error ? err.message : String(err));
  }
}

// FFM-M02 — the undo preview modal. Non-null while a plan awaits the
// user's confirm; opened from Ctrl+Z (App) or a history row.
const undoPreviewStore = writable<UndoPlanDto | null>(null);
export const undoPreview: Readable<UndoPlanDto | null> = {
  subscribe: undoPreviewStore.subscribe,
};

export function openUndoPreview(plan: UndoPlanDto): void {
  undoPreviewStore.set(plan);
}

export function closeUndoPreview(): void {
  undoPreviewStore.set(null);
}
export const toasts: Readable<ToastMessage[]> = {
  subscribe: toastStore.subscribe,
};
export const errorQueue: Readable<ErrorPromptDto[]> = {
  subscribe: errorQueueStore.subscribe,
};
export const collisionQueue: Readable<CollisionPromptDto[]> = {
  subscribe: collisionQueueStore.subscribe,
};

/// Phase 22 — the full per-job conflict feed. Each incoming
/// `collision-raised` appends a `pending` row; each
/// `collision-resolved` flips the matching row to `resolved`;
/// each `collision-auto-resolved` appends a brand-new `resolved`
/// row (no prior prompt existed). The aggregate modal reads this;
/// `collisionQueue` holds the open prompts for the job's own answers
/// (Unattended, `job-extras.ts`).
export const conflictBatch: Readable<ConflictBatchRow[]> = {
  subscribe: conflictBatchStore.subscribe,
};

/// Reset the aggregate feed — called by the modal's "Close"
/// button once every row is resolved, and by job removal.
export function clearConflictBatch(jobId?: number): void {
  if (jobId === undefined) {
    conflictBatchStore.set([]);
    return;
  }
  conflictBatchStore.update(($rows) => $rows.filter((r) => r.jobId !== jobId));
}

/// Drop the rows `gone` names, keeping any that came since (B-107).
export function dropConflictRows(gone: (row: ConflictBatchRow) => boolean): void {
  conflictBatchStore.update(($rows) => $rows.filter((r) => !gone(r)));
}
export const errorLogDrawerOpen: Readable<boolean> = {
  subscribe: errorLogDrawerOpenStore.subscribe,
};
export function openErrorLogDrawer(): void {
  errorLogDrawerOpenStore.set(true);
}
export function closeErrorLogDrawer(): void {
  errorLogDrawerOpenStore.set(false);
}

// Phase 9 history drawer readables + mutators.
export const historyDrawerOpen: Readable<boolean> = {
  subscribe: historyDrawerOpenStore.subscribe,
};
export const historyDetailRow: Readable<number | null> = {
  subscribe: historyDetailRowStore.subscribe,
};
export function openHistoryDrawer(): void {
  historyDrawerOpenStore.set(true);
}
export function closeHistoryDrawer(): void {
  historyDrawerOpenStore.set(false);
  historyDetailRowStore.set(null);
}
export function openHistoryDetail(rowId: number): void {
  historyDetailRowStore.set(rowId);
}
export function closeHistoryDetail(): void {
  historyDetailRowStore.set(null);
}

// Phase 10 Totals drawer.
export const totalsDrawerOpen: Readable<boolean> = {
  subscribe: totalsDrawerOpenStore.subscribe,
};
export function openTotalsDrawer(): void {
  totalsDrawerOpenStore.set(true);
}
export function closeTotalsDrawer(): void {
  totalsDrawerOpenStore.set(false);
}

// Phase 11b Settings modal.
export const settingsOpen: Readable<boolean> = {
  subscribe: settingsOpenStore.subscribe,
};
// The tab Settings should open on, when the opener names one (the header's
// bandwidth badge opens it on Network, as its tooltip says). `null` keeps
// whichever tab was open last.
const settingsTabRequestStore = writable<string | null>(null);
export const settingsTabRequest: Readable<string | null> = { subscribe: settingsTabRequestStore.subscribe };
export function openSettings(tab?: string): void {
  settingsTabRequestStore.set(tab ?? null);
  settingsOpenStore.set(true);
}
export function closeSettings(): void {
  settingsOpenStore.set(false);
}

// More Freally apps — embedded Central panel (view-only).

// Phase 25 — Sync drawer.
export const syncDrawerOpen: Readable<boolean> = {
  subscribe: syncDrawerOpenStore.subscribe,
};
export function openSyncDrawer(): void {
  syncDrawerOpenStore.set(true);
}
export function closeSyncDrawer(): void {
  syncDrawerOpenStore.set(false);
}

// Phase 49 — Library drawer.
export const libraryDrawerOpen: Readable<boolean> = {
  subscribe: libraryDrawerOpenStore.subscribe,
};
export function openLibraryDrawer(): void {
  libraryDrawerOpenStore.set(true);
}
export function closeLibraryDrawer(): void {
  libraryDrawerOpenStore.set(false);
}

// Phase 49k — Repository wizard + registered-repo list.
const repositoryWizardOpenStore = writable<boolean>(false);
export const repositoryWizardOpen: Readable<boolean> = {
  subscribe: repositoryWizardOpenStore.subscribe,
};
export function openRepositoryWizard(): void {
  repositoryWizardOpenStore.set(true);
}
export function closeRepositoryWizard(): void {
  repositoryWizardOpenStore.set(false);
}

const reposStore = writable<RepoEntryDto[]>([]);
export const repos: Readable<RepoEntryDto[]> = { subscribe: reposStore.subscribe };
export async function refreshRepos(): Promise<void> {
  try {
    reposStore.set(await repositoryList());
  } catch {
    // advisory; ignore
  }
}

// Phase 49j — Tasks & progress center.
const taskCenterOpenStore = writable<boolean>(false);
export const taskCenterOpen: Readable<boolean> = {
  subscribe: taskCenterOpenStore.subscribe,
};
export function openTaskCenter(): void {
  taskCenterOpenStore.set(true);
}
export function closeTaskCenter(): void {
  taskCenterOpenStore.set(false);
}

const tasksStore = writable<TaskDto[]>([]);
export const tasks: Readable<TaskDto[]> = { subscribe: tasksStore.subscribe };

export async function refreshTasks(): Promise<void> {
  try {
    tasksStore.set(await tasksList());
  } catch {
    // advisory; ignore
  }
}

let taskListenersStarted = false;
/** Subscribe once at startup to task lifecycle events, upserting each
 * emitted `TaskDto` into the store so the Footer badge + center stay live. */
export async function initTaskListeners(): Promise<() => void> {
  if (taskListenersStarted) return () => {};
  taskListenersStarted = true;
  await refreshTasks();
  const upsert = (dto: TaskDto) =>
    tasksStore.update((list) => {
      const i = list.findIndex((entry) => entry.id === dto.id);
      if (i >= 0) {
        const copy = list.slice();
        copy[i] = dto;
        return copy;
      }
      return [dto, ...list];
    });
  // Keep every unlisten fn. These were all discarded, and
  // `taskListenersStarted` never reset, so each remount of the
  // main UI (the EULA gate re-runs `bootMain`) stacked another
  // five live Tauri listeners on the same five events with no way
  // to detach them.
  const unlisten: Array<() => void> = [];
  for (const ev of [
    "task-started",
    "task-progress",
    "task-completed",
    "task-failed",
    "task-cancelled",
  ]) {
    unlisten.push(await onEvent<TaskDto>(ev, upsert));
  }
  return () => {
    for (const un of unlisten) un();
    taskListenersStarted = false;
  };
}

// Error display mode — readable + write-through setter. SettingsModal
// calls the setter after a successful `updateSettings` round-trip so
// the rest of the UI picks up the change without a reload.
export const errorDisplayMode: Readable<ErrorDisplayModeWire> = {
  subscribe: errorDisplayModeStore.subscribe,
};
export function setErrorDisplayMode(mode: ErrorDisplayModeWire): void {
  errorDisplayModeStore.set(mode);
}

// Phase 13d — file-activity feed exports.
export const fileActivity: Readable<FileActivityRow[]> = {
  subscribe: fileActivityStore.subscribe,
};
export const activityOpen: Readable<boolean> = {
  subscribe: activityOpenStore.subscribe,
};
export const activitySort: Readable<ActivitySortMode> = {
  subscribe: activitySortStore.subscribe,
};

/**
 * Auto-scroll (owner, 2026-11-17): the activity list follows the file
 * being copied and the job list scrolls to each new job. On unless turned
 * off; remembered.
 */
const activityFollowStore = writable<boolean>(
  typeof localStorage !== "undefined"
    ? localStorage.getItem("freally-activity-follow") !== "false"
    : true,
);
export const activityFollow: Readable<boolean> = {
  subscribe: activityFollowStore.subscribe,
};
export function setActivityFollow(on: boolean): void {
  activityFollowStore.set(on);
  try {
    localStorage.setItem("freally-activity-follow", String(on));
  } catch {
    // Private mode / storage full: the choice lasts this session.
  }
}
export function setActivitySort(mode: ActivitySortMode): void {
  activitySortStore.set(mode);
  try {
    localStorage.setItem("freally-activity-sort", mode);
  } catch {
    // Best-effort — non-fatal if storage rejects.
  }
}
export interface CurrentCopyDirs {
  src: string;
  dst: string;
}

/// Per-job "currently copying from / to" parent-folder paths,
/// derived from the most recent in-flight FileActivity row. The
/// JobRow's second line uses these instead of the static job-root
/// src/dst while a copy is actively running, so the user sees the
/// real subfolder the engine is walking through right now.
/// One pass over the activity rows for everything the window shows of
/// them: each component scanned all of them on every flush (Gemini's
/// review, O-10). See `activity-tally.ts`.
export const activityTally = derived(fileActivityStore, ($rows) => tallyActivity($rows));

export const currentCopyDirs: Readable<Map<number, CurrentCopyDirs>> = derived(
  activityTally,
  ($tally) => {
    // The newest in-flight row (`start`/`progress`/`dir`) of each job.
    // Done/error rows are ignored so a finished file doesn't pin the
    // label after the engine has already moved on to the next folder.
    const out = new Map<number, CurrentCopyDirs>();
    for (const [jobId, job] of $tally.byJob) {
      if (job.dirs) out.set(jobId, job.dirs);
    }
    return out;
  },
);
// One reused collator, pinned at module scope. `localeCompare` goes
// through a cached-collator lookup on every call; hoisting skips that
// and fixes the locale. `.compare` is an accessor (not a method), so
// the sorts read it once into `activityCompare` rather than per
// comparison — ~4.5M times over a full ACTIVITY_LIMIT list.
const activityCollator = new Intl.Collator();
const activityCompare = activityCollator.compare;

/// Whether a copy is under way: the sort control is locked then.
const copyingStore = derived(
  globalsStore,
  ($g) => $g.activeJobs + $g.queuedJobs + $g.pausedJobs > 0,
);

/// The activity list in the chosen order, but not re-sorted while a copy
/// runs: every row was sorted again on every 100 ms flush (O-10). The
/// order is applied once the copy is over.
export const sortedFileActivity: Readable<FileActivityRow[]> = derived(
  [fileActivityStore, activitySortStore, copyingStore],
  ([$rows, $mode, $copying]) => sortActivity($rows, $mode, $copying, activityCompare),
);

export function toggleActivity(): void {
  activityOpenStore.update((v) => {
    const next = !v;
    try {
      localStorage.setItem("freally-activity-open", next ? "true" : "false");
    } catch {
      // Best-effort — non-fatal if storage rejects.
    }
    return next;
  });
}
/// Jobs whose rows were cleared once they had ended: whatever of theirs
/// still arrives is a backlog the window was behind on, never new work.
const clearedEndedJobs = new Set<number>();

/// Empty the activity list. A job that has ended sends no more rows, but
/// a window behind on its messages can still be taking ones sent before
/// it ended (build 5's app leg, 2026-11-21: a cancelled copy's rows for
/// 15 s after its engine stopped, refilling a cleared list): rows of the
/// jobs the app says are over are kept out from now on. A job still
/// running keeps showing its files.
export function clearActivity(): void {
  activityQueue = [];
  fileActivityStore.set([]);
  void listJobs()
    .then((list) => {
      for (const j of list) {
        if (j.state !== "running" && j.state !== "pending" && j.state !== "paused") {
          clearedEndedJobs.add(j.id);
        }
      }
      fileActivityStore.update(($rows) => {
        const next = $rows.filter((r) => !clearedEndedJobs.has(r.jobId));
        return next.length === $rows.length ? $rows : next;
      });
    })
    .catch(() => {});
}

/// Pre-seed the Activity store with every file inside this job's
/// source tree. The enumerator is recursive on the Rust side +
/// capped at 500 000 entries; past that the flag flips to
/// `overflow: true` and we silently fall back to lazy-append mode
/// (the `file-activity` event handler takes over as engine fires
/// per-file Started events).
async function preseedJobFiles(jobId: number, srcs: string[]): Promise<void> {
  try {
    const res = await enumerateTreeFiles(srcs);
    if (res.files.length === 0) return;
    const now = Date.now();
    fileActivityStore.update(($rows) => {
      const existingKeys = new Set($rows.map((r) => r.key));
      const toAdd: FileActivityRow[] = [];
      for (const f of res.files) {
        const key = `${jobId}:${f.path}`;
        if (existingKeys.has(key)) continue;
        toAdd.push({
          key,
          jobId,
          seq: 0,
          src: f.path,
          dst: "",
          phase: "pending",
          bytesDone: 0,
          bytesTotal: f.size,
          isDir: false,
          message: null,
          addedAtMs: now,
        });
      }
      const appended = [...$rows, ...toAdd];
      if (appended.length > ACTIVITY_LIMIT) {
        return appended.slice(appended.length - ACTIVITY_LIMIT);
      }
      return appended;
    });
  } catch {
    // Non-fatal — lazy-append via the file-activity event stream
    // will still populate the list as the engine starts files.
  }
}

/// Eager pre-seed used by DropStagingDialog *before* calling
/// `startCopy`. We don't know the job id yet (startCopy returns it
/// asynchronously), so rows land under a temporary key
/// `pending-<src>:<path>` and get promoted to the real
/// `<jobId>:<path>` by `adoptPreseededForJob` when the `job-added`
/// event fires. That two-step dance guarantees the full file list
/// is visible the moment the engine starts — no race between
/// per-file Started events and the enumerator.
const pendingPreseedPaths = new Set<string>();

export async function preseedBeforeEnqueue(
  sources: string[],
  opts: { timeoutMs?: number } = {},
): Promise<{ completed: boolean; fileCount: number }> {
  // Hard wall-clock budget — if the walk is still running after
  // this, skip the pre-seed and let the lazy-append path handle
  // it. Protects the "whole drive" case where the recursive walk
  // would block the Start Copy button for minutes.
  const timeoutMs = opts.timeoutMs ?? 8_000;
  const enumPromise = enumerateTreeFiles(sources);
  const timeoutPromise = new Promise<null>((resolve) =>
    setTimeout(() => resolve(null), timeoutMs),
  );
  let res: Awaited<ReturnType<typeof enumerateTreeFiles>> | null = null;
  try {
    const outcome = await Promise.race([enumPromise, timeoutPromise]);
    if (outcome === null) {
      // Timed out — walk keeps running in the background but the
      // UI has already bailed. The engine's own pre-walk is the
      // fallback source of truth for TreeStarted totals.
      for (const s of sources) pendingPreseedPaths.add(s);
      return { completed: false, fileCount: 0 };
    }
    res = outcome;
  } catch {
    return { completed: false, fileCount: 0 };
  }
  try {
    if (res.files.length === 0) return { completed: true, fileCount: 0 };
    // Defensive cap — if the enumerator hit its HARD_LIMIT the
    // earlier D:\ attempt showed the webview renderer can't
    // stomach that many reactive rows in one atomic append
    // (crashed `Chrome_WidgetWin_0`). Skip pre-seed entirely on
    // overflow; lazy append via the file-activity event stream
    // keeps the app alive.
    if (res.overflow) {
      for (const s of sources) pendingPreseedPaths.add(s);
      return { completed: false, fileCount: 0 };
    }
    const now = Date.now();
    const files = res.files;
    // Chunk the append so a 2 000-row drop doesn't land in a
    // single store update — that forces Svelte to create and
    // track 2 000 reactive rows atomically, which on a loaded
    // webview renderer is the kind of spike that triggers the
    // OOM we already saw. 256 rows per batch with a rAF yield
    // between batches keeps the UI thread responsive.
    //
    // 4,096 a frame, the keys already listed gathered once: each 256-row
    // batch rebuilt a set of every key and copied the whole list, a frame
    // apart, 16 s for 250,000 files (Gemini's review, O-10).
    const CHUNK = 4096;
    const existingKeys = new Set(get(fileActivityStore).map((r) => r.key));
    for (let off = 0; off < files.length; off += CHUNK) {
      const slice = files.slice(off, off + CHUNK);
      fileActivityStore.update(($rows) => {
        const toAdd: FileActivityRow[] = [];
        for (const f of slice) {
          // Longest match, and only on a directory boundary. A bare
          // `startsWith` with first-match-wins meant dropping
          // `D:\Photos` and `D:\Photos2` together keyed every file of
          // the second folder under the first: `adoptPreseededForJob`
          // then re-keyed them onto the wrong job, and the second job
          // took the adopt branch, matched nothing, and skipped its
          // fallback pre-seed — so every one of its files appeared
          // twice, one row stuck at `pending` forever.
          let rootSrc = "";
          for (const s of sources) {
            const isUnder =
              f.path === s ||
              f.path.startsWith(s.endsWith("/") || s.endsWith("\\") ? s : `${s}/`) ||
              f.path.startsWith(s.endsWith("/") || s.endsWith("\\") ? s : `${s}\\`);
            if (isUnder && s.length > rootSrc.length) rootSrc = s;
          }
          const key = `pending-${rootSrc}:${f.path}`;
          if (existingKeys.has(key)) continue;
          existingKeys.add(key);
          toAdd.push({
            key,
            jobId: -1,
            seq: 0,
            src: f.path,
            dst: "",
            phase: "pending",
            bytesDone: 0,
            bytesTotal: f.size,
            isDir: false,
            message: null,
            addedAtMs: now,
          });
        }
        // Enforce ACTIVITY_LIMIT here too. The sibling lazy-append
        // path tail-slices; this one did not, and its `res.overflow`
        // guard only fires at the Rust enumerator's 500 000 HARD_LIMIT.
        // So a 400 000-file tree — under that limit, so `overflow` is
        // false — committed all 400 000 reactive rows, 150 000 past the
        // cap, reproducing the renderer OOM the comment above was
        // written to prevent.
        const appended = [...$rows, ...toAdd];
        return appended.length > ACTIVITY_LIMIT
          ? appended.slice(appended.length - ACTIVITY_LIMIT)
          : appended;
      });
      // Yield to the renderer between batches so it can paint
      // the partial list and avoid a blocking mega-update.
      if (off + CHUNK < files.length) {
        await new Promise<void>((r) => {
          if (typeof requestAnimationFrame === "function") {
            requestAnimationFrame(() => r());
          } else {
            setTimeout(r, 0);
          }
        });
      }
    }
    for (const s of sources) pendingPreseedPaths.add(s);
    return { completed: true, fileCount: files.length };
  } catch {
    // Silent fallback — lazy append will still work.
    return { completed: false, fileCount: 0 };
  }
}

/// Batched activity-event handler. High-concurrency tree copies
/// fire hundreds of `file-activity` events per second; doing one
/// Svelte store update per event would force a full list-diff +
/// derived-store re-sort on every tick, which is what crashed the
/// webview on the whole-drive enqueue. We queue events and flush
/// once per 100 ms — one store update, one diff, one sort per
/// batch regardless of how many events landed in between.
let activityQueue: FileActivityDto[] = [];
/// The flush's key index, kept with the rows it indexes: rebuilt only when
/// something else changed them. It was rebuilt over every row on every
/// flush (O-10).
let activityIndex: { rows: FileActivityRow[]; byKey: Map<string, number> } | null = null;
let activityFlushScheduled = false;
let activityFlushTimer: ReturnType<typeof setTimeout> | null = null;
const ACTIVITY_FLUSH_MS = 100;

function scheduleActivityFlush(): void {
  activityFlushScheduled = true;
  activityFlushTimer = setTimeout(flushActivityQueue, ACTIVITY_FLUSH_MS);
}

function queueActivityEvent(p: FileActivityDto): void {
  if (clearedEndedJobs.has(p.jobId)) return;
  activityQueue.push(p);
  if (!activityFlushScheduled) scheduleActivityFlush();
}

/// One `file-activity-batch` message from the runner: its rows, in order.
export function acceptActivity(batch: FileActivityDto[]): void {
  for (const p of batch) queueActivityEvent(p);
}

function flushActivityQueue(): void {
  activityFlushScheduled = false;
  activityFlushTimer = null;
  const batch = activityQueue;
  if (batch.length === 0) return;
  activityQueue = [];
  fileActivityStore.update(($rows) => {
    // An index so each event in the batch gets an O(1) lookup instead of
    // $rows.findIndex (O(n) per event, quadratic over a batch); the last
    // flush's, when these are the rows it left.
    let byKey: Map<string, number>;
    if (activityIndex !== null && activityIndex.rows === $rows) {
      byKey = activityIndex.byKey;
    } else {
      byKey = new Map<string, number>();
      for (let i = 0; i < $rows.length; i++) byKey.set($rows[i].key, i);
    }
    let next = $rows;
    let mutated = false;
    const cloneIfNeeded = () => {
      if (!mutated) {
        next = $rows.slice();
        mutated = true;
      }
    };
    for (const p of batch) {
      const key = `${p.jobId}:${p.src}`;
      const idx = byKey.get(key);
      if (idx !== undefined) {
        const existing = next[idx];
        // Keep the pre-seeded bytesTotal (engine's Progress
        // events only ship bytesDone) so the size column stays
        // stable across the row's whole lifetime.
        const bytesTotal =
          p.bytesTotal > 0 ? p.bytesTotal : existing.bytesTotal;
        const dst = p.dst || existing.dst;
        // Monotonic: a stale Progress arriving after Done/Error
        // must not re-open the row.
        if (
          (existing.phase === "done" || existing.phase === "error") &&
          p.phase === "progress"
        ) {
          continue;
        }
        cloneIfNeeded();
        next[idx] = {
          ...existing,
          seq: p.seq,
          dst,
          phase: p.phase,
          bytesDone: p.bytesDone,
          bytesTotal,
          isDir: p.isDir || existing.isDir,
          message: p.message ?? existing.message,
        };
      } else {
        cloneIfNeeded();
        const row: FileActivityRow = {
          key,
          jobId: p.jobId,
          seq: p.seq,
          src: p.src,
          dst: p.dst,
          phase: p.phase,
          bytesDone: p.bytesDone,
          bytesTotal: p.bytesTotal,
          isDir: p.isDir,
          message: p.message,
          addedAtMs: Date.now(),
        };
        byKey.set(key, next.length);
        next.push(row);
      }
    }
    if (!mutated) {
      activityIndex = { rows: $rows, byKey };
      return $rows;
    }
    if (next.length > ACTIVITY_LIMIT) {
      // Trimmed from the front: the positions moved, so the next flush
      // indexes afresh.
      next = next.slice(next.length - ACTIVITY_LIMIT);
      activityIndex = null;
    } else {
      activityIndex = { rows: next, byKey };
    }
    return next;
  });
  // If more events arrived during the flush, schedule another.
  if (activityQueue.length > 0 && !activityFlushScheduled) {
    scheduleActivityFlush();
  }
}

/// Drop rows seeded by `preseedBeforeEnqueue` when the enqueue that
/// was supposed to adopt them never happened. `preseed` commits
/// optimistically so the Activity list is populated the instant the
/// copy starts; without this, a `start_copy` that throws (bad
/// destination, queue locked, denied elevation) strands one
/// `pending` row per file — thousands of them — with no job to ever
/// move them off `pending`.
export function discardPreseededFor(sources: string[]): void {
  const prefixes = sources.map((s) => `pending-${s}:`);
  if (prefixes.length === 0) return;
  fileActivityStore.update(($rows) => {
    const next = $rows.filter(
      (r) => !prefixes.some((p) => r.key.startsWith(p)),
    );
    return next.length === $rows.length ? $rows : next;
  });
  for (const s of sources) pendingPreseedPaths.delete(s);
}

function adoptPreseededForJob(jobId: number, src: string): void {
  const prefix = `pending-${src}:`;
  fileActivityStore.update(($rows) => {
    let changed = false;
    const next = $rows.map((r) => {
      if (r.key.startsWith(prefix)) {
        changed = true;
        const filePath = r.key.slice(prefix.length);
        return { ...r, jobId, key: `${jobId}:${filePath}` };
      }
      return r;
    });
    return changed ? next : $rows;
  });
  pendingPreseedPaths.delete(src);
}

/// The sum of live per-job rates. `GlobalsDto.rateBps` from Rust is
/// intentionally 0 — derivating it in the UI keeps the numbers tied
/// to the store we already trust.
export const liveRateBps: Readable<number> = derived(jobsStore, ($jobs) =>
  $jobs
    .filter((j) => j.state === "running")
    .reduce((acc, j) => acc + (j.rateBps || 0), 0),
);

/// Aggregate bytes across all live (running / paused / pending)
/// jobs. Derived from the jobsStore rather than `GlobalsDto` so the
/// bottom ProgressBar can't drift out of sync with each row's ring
/// — they both read from the same source-of-truth. Completed and
/// failed jobs are excluded from both numerator and denominator so
/// the "current batch" bar reflects what's still in flight, not
/// lifetime history.
/// Every live job's work, a verifying job's copy and verify both counted
/// (`job-progress.ts`), with the bar's two halves when every one verifies.
export const liveBytes: Readable<ReturnType<typeof liveWork>> = derived(jobsStore, ($jobs) =>
  liveWork($jobs.filter((j) => j.state === "running" || j.state === "paused" || j.state === "pending")),
);

// ----------------------------------------------------------------------
// Phase 45.3 — named-queue tab strip
//
// `queuesStore` mirrors the Rust-side `QueueRegistry` snapshot via
// `queue_list()`; it's reseeded on `queue-added` / `queue-removed` /
// `queue-merged` events. The legacy single `state.queue` is NOT in
// this list — its jobs carry `queueId === 0` and surface under the
// synthesised "default" tab the JobListTabs component renders on top.
//
// `selectedQueueIdStore` defaults to 0 (default tab) so first-launch
// users see the same JobList they always have. Switching tabs filters
// `visibleJobs` to that queue.
// ----------------------------------------------------------------------

const queuesStore = writable<QueueSnapshotDto[]>([]);
const selectedQueueIdStore = writable<number>(0);
// Phase 45.5 — `auto_enqueue_next` mirror. Defaults to `false`
// (matches the Rust-side default); flipped via `setF2Mode` on every
// F2 keypress + Settings toggle. Transient — Rust never persists it
// either, so a relaunch always starts in the OFF state.
const f2ModeStore = writable<boolean>(false);

export const queues: Readable<QueueSnapshotDto[]> = {
  subscribe: queuesStore.subscribe,
};
export const selectedQueueId: Readable<number> = {
  subscribe: selectedQueueIdStore.subscribe,
};
export const f2Mode: Readable<boolean> = {
  subscribe: f2ModeStore.subscribe,
};

export function setSelectedQueue(id: number): void {
  selectedQueueIdStore.set(id);
}

/**
 * The queue tab to show when a new job arrives. A job goes to its drive's
 * queue ("C: queue"), so when the tab in view holds nothing still under
 * way, the view follows the new job to its tab; a tab with work under way
 * is never taken away from the person watching it. Found 2026-11-16 by
 * the app leg: every copy went to "C: queue" and the window stayed on an
 * empty Default tab, as if nothing had happened.
 */
export function queueToShow(jobs: readonly JobDto[], selected: number, added: JobDto): number {
  const queue = added.queueId ?? 0;
  if (queue === selected) return selected;
  const underWay = jobs.some(
    (j) => j.id !== added.id && (j.queueId ?? 0) === selected && ["pending", "running", "paused"].includes(j.state),
  );
  return underWay ? selected : queue;
}

/// Phase 45.5 — toggle F2 (auto-enqueue-next) mode. Updates the store
/// optimistically and round-trips to Rust; on IPC failure the store
/// is rolled back so the visual state never lies about the runtime
/// flag. Returns the new effective value.
export async function setF2Mode(enabled: boolean): Promise<boolean> {
  const previous = currentF2Mode();
  if (previous === enabled) return previous;
  f2ModeStore.set(enabled);
  try {
    await queueSetF2Mode(enabled);
    return enabled;
  } catch {
    f2ModeStore.set(previous);
    return previous;
  }
}

/// Synchronous read of the current F2-mode flag — used by the F2
/// keydown handler so toggling doesn't depend on a `derived` rerun.
export function currentF2Mode(): boolean {
  let value = false;
  f2ModeStore.subscribe((v) => {
    value = v;
  })();
  return value;
}

// ----------------------------------------------------------------------
// Phase 45.6 — tray-pinned destinations + active drop target
//
// `activeTrayTargetStore` is transient frontend state — it's set when
// the user clicks a pinned destination in the OS tray menu (the Rust
// side fires `tray-target-clicked`) and cleared after one drop or by
// explicit dismissal. While set, the next `drop-received` event is
// fast-pathed straight into `start_copy(paths, target.path)` instead
// of opening the staging dialog.
// ----------------------------------------------------------------------

const activeTrayTargetStore = writable<PinnedDestinationDto | null>(null);

export const activeTrayTarget: Readable<PinnedDestinationDto | null> = {
  subscribe: activeTrayTargetStore.subscribe,
};

/// Stash a tray destination as the active drop target. Pass `null`
/// to clear. Used by the `tray-target-clicked` listener (set) and
/// by the Footer pill's clear button (clear).
export function setActiveTrayTarget(
  target: PinnedDestinationDto | null,
): void {
  activeTrayTargetStore.set(target);
}

function currentActiveTrayTarget(): PinnedDestinationDto | null {
  let value: PinnedDestinationDto | null = null;
  activeTrayTargetStore.subscribe((v) => {
    value = v;
  })();
  return value;
}

/// Re-fetch the registry snapshot. Cheap (Rust-side iteration of a
/// `Vec<Queue>`); called after every queue-* event so the badge
/// counts stay current without polling.
export async function refreshQueues(): Promise<void> {
  try {
    const list = await queueList();
    queuesStore.set(list);
    // If the previously-selected queue disappeared (merged/removed),
    // fall back to the default tab so the JobList isn't pinned to a
    // dead id.
    const sel = currentSelectedQueueId();
    if (sel !== 0 && !list.some((q) => q.id === sel)) {
      selectedQueueIdStore.set(0);
    }
  } catch {
    // Tauri may not be ready in test harnesses; keep the current
    // snapshot rather than blanking the tab strip.
  }
}

// Phase 45.7 follow-up — coalesce `queue-job-routed` into one
// trailing IPC per ~100 ms window. A bulk shell-enqueue (CLI
// `--enqueue` of a thousand-file selection) otherwise fires one
// `queue-job-routed` per file and a refreshQueues IPC + store
// update per file, which thrashes the renderer for no UX gain —
// the badge counts only need to land on the next paint, not after
// every single routing decision.
let queueRouteRefreshTimer: ReturnType<typeof setTimeout> | null = null;
function scheduleQueuesRefresh(): void {
  if (queueRouteRefreshTimer !== null) return;
  queueRouteRefreshTimer = setTimeout(() => {
    queueRouteRefreshTimer = null;
    void refreshQueues();
  }, 100);
}

function currentSelectedQueueId(): number {
  let value = 0;
  selectedQueueIdStore.subscribe((v) => {
    value = v;
  })();
  return value;
}

/// Convenience: jobs visible in the list, filtered to the active
/// queue tab and sorted by id. The default tab (id=0) shows every
/// job whose `queueId` is 0 — i.e. the legacy single-queue surface
/// that today produces 100% of running work. Registry-routed jobs
/// (Phase 45.4+) appear under their respective tabs.
export const visibleJobs: Readable<JobDto[]> = derived(
  [jobsStore, selectedQueueIdStore],
  ([$jobs, $selected]) =>
    $jobs
      .filter((j) => (j.queueId ?? 0) === $selected)
      .sort((a, b) => a.id - b.id),
);

/// Bootstrap: hydrate stores from a cold `list_jobs` call, then
/// subscribe to the live event stream. Returns a teardown that the
/// root component calls from `onDestroy`.
export async function initStores(): Promise<() => void> {
  const [initialJobs, initialGlobals] = await Promise.all([
    listJobs(),
    fetchGlobals(),
  ]);
  jobsStore.set(initialJobs);
  globalsStore.set(initialGlobals);

  // Pull the persisted error-display-mode preference once at startup
  // so the conditional render in App.svelte mounts the right
  // component from the first frame. Failures fall back to the
  // default ("modal") — a fresh install with no settings.toml is the
  // common case and that's exactly what Settings::default() returns.
  try {
    const s = await getSettings();
    errorDisplayModeStore.set(s.general.errorDisplayMode);
    // Roadmap 17.5e — the interface sounds' switch and volume.
    setInterfaceSounds(s.general.interfaceSounds ?? true, (s.general.interfaceSoundsVolume ?? 70) / 100);
    // The theme the person chose (Auto follows the OS).
    setThemePreference(s.general.theme);
    // Settings ▸ Accessibility: colour vision, contrast, motion, text size.
    setAccessibility(s.accessibility);
  } catch {
    // Non-fatal: Tauri may not be ready yet in test harnesses.
  }

  // Phase 45.3 — seed the queue tab strip from the registry. Empty
  // on a cold launch (registry queues are spawned on first
  // routed `start_copy` / `start_move`); the synthesised default tab covers
  // legacy-queue jobs in the meantime.
  await refreshQueues();
  // The chain as it stands when this window opens (a copy may have chained first).
  chainState()
    .then((c) => chainStore.set(c))
    .catch(() => {});

  const unlisten = await Promise.all([
    onEvent<JobDto>(EVENTS.jobAdded, (job) => {
      jobsStore.update(($jobs) => {
        if ($jobs.some((j) => j.id === job.id)) return $jobs;
        return [...$jobs, job];
      });
      selectedQueueIdStore.set(queueToShow(get(jobsStore), get(selectedQueueIdStore), job));
      // Phase 16 — pre-seed the Activity list for jobs that bypassed
      // the DropStagingDialog flow (shell enqueue, CLI --enqueue,
      // history re-run). DropStagingDialog enqueues pre-seed its
      // own rows *before* calling startCopy, so this path is only a
      // fallback for jobs whose IDs we don't know in advance.
      // A job of several items does each item, never `job.src`, the
      // folder they came from: that listed every file in it (owner,
      // 2026-12-02).
      const sources = job.items?.length ? job.items : [job.src];
      const fresh = sources.filter((s) => !pendingPreseedPaths.has(s));
      for (const s of sources) {
        // Promote the pre-seeded rows from `pending-<src>` to the
        // real `jobId:<path>` keys so incoming file-activity events
        // match them in place.
        if (pendingPreseedPaths.has(s)) adoptPreseededForJob(job.id, s);
      }
      if (fresh.length > 0) void preseedJobFiles(job.id, fresh);
    }),
    onEvent<JobIdDto>(EVENTS.jobStarted, (payload) => {
      updateJob(payload.id, (job) => ({ ...job, state: "running" }));
    }),
    onEvent<JobProgressDto>(EVENTS.jobProgress, (p) => {
      updateJob(p.id, (job) => ({
        ...job,
        bytesDone: p.bytesDone,
        bytesTotal: p.bytesTotal,
        filesDone: p.filesDone,
        filesTotal: p.filesTotal,
        bytesVerified: p.bytesVerified ?? null,
        rateBps: p.rateBps,
        etaSeconds: p.etaSeconds,
        state: job.state === "paused" ? "paused" : "running",
      }));
    }),
    onEvent<JobIdDto>(EVENTS.jobPaused, (p) =>
      updateJob(p.id, (job) => ({ ...job, state: "paused" })),
    ),
    onEvent<JobIdDto>(EVENTS.jobResumed, (p) =>
      updateJob(p.id, (job) => ({ ...job, state: "running" })),
    ),
    onEvent<JobIdDto>(EVENTS.jobCancelled, (p) => {
      updateJob(p.id, (job) => ({ ...job, state: "cancelled", rateBps: 0 }));
      forgetJobQuestions(p.id);
    }),
    onEvent<JobIdDto>(EVENTS.jobCompleted, (p) => {
      updateJob(p.id, (job) => ({
        ...job,
        state: "succeeded",
        bytesDone: job.bytesTotal || job.bytesDone,
        bytesVerified: job.bytesVerified == null ? job.bytesVerified : job.bytesTotal || job.bytesVerified,
        filesDone: job.filesTotal || job.filesDone,
        rateBps: 0,
        etaSeconds: 0,
      }));
      pushToast("success", "toast-job-done");
      // Clashes a profile answered with no one asked never open the
      // conflict dialog; once the job is done they go, so a later
      // question does not open on another job's rows.
      conflictBatchStore.update(($rows) =>
        $rows.some((r) => r.jobId === p.id && r.id !== null) ? $rows : $rows.filter((r) => r.jobId !== p.id),
      );
      void noticeJobEnd(p.id, "succeeded");
    }),
    // Roadmap 17.5t — Settings → Forensic's "Show manifest after each
    // completed job": where it was written, signed or not, and why it
    // carries no timestamp when one was asked for.
    onEvent<ProvenanceManifestDto>(EVENTS.provenanceManifest, (p) => {
      const body = t(p.signed ? "provenance-job-completed-body" : "provenance-job-completed-unsigned-body", {
        count: formatCount(p.files),
        path: p.path,
      });
      pushToast("success", `${t("provenance-job-completed-title")}: ${body}`, 8000);
      if (p.stampError) pushToast("info", t("provenance-stamp-failed", { reason: p.stampError }), 8000);
    }),
    // A move into a folder already there leaves the source folders it
    // emptied (the owner's choice, 2026-12-07: Apple's US 8,694,550 claims
    // a merge that deletes them), and says so, for the person to remove.
    onEvent<SourceFoldersKeptDto>(EVENTS.sourceFoldersKept, (p) => {
      pushToast("info", t("move-folders-kept", { count: formatCount(p.folders), path: p.root }), 10000);
    }),
    onEvent<JobFailedDto>(EVENTS.jobFailed, (p) => {
      updateJob(p.id, (job) => ({
        ...job,
        state: "failed",
        lastError: p.message,
        rateBps: 0,
      }));
      pushToast("error", p.message);
      forgetJobQuestions(p.id);
      void noticeJobEnd(p.id, "failed");
    }),
    onEvent<ChainDto>(CHAIN_CHANGED, (c) => {
      chainStore.set(c);
      showAskedInChain();
    }),
    onEvent<JobIdDto>(EVENTS.jobRemoved, (p) => {
      jobsStore.update(($jobs) => $jobs.filter((j) => j.id !== p.id));
      // Two comments in this file already say the conflict batch is
      // cleared on job removal; nothing did it. Removing a job that had
      // raised collisions left ConflictBatchModal on screen — it renders
      // on `rows.length > 0` — with `firstJobId` pointing at a dead job,
      // so `addConflictRule` and `currentConflictRules` both rejected
      // and the rows could never be resolved.
      clearConflictBatch(p.id);
    }),
    onEvent<GlobalsDto>(EVENTS.globalsTick, (g) => {
      globalsStore.set(g);
    }),
    onEvent<DropReceivedDto>(EVENTS.dropReceived, (p) => {
      const paths = p.paths ?? [];
      // Phase 45.6 — fast path: when the user has selected a tray
      // destination from the Drop-onto-tray menu, route the drop
      // straight into `start_copy` and clear the activation rather
      // than opening the staging dialog. Empty path lists fall
      // through unchanged.
      const target = currentActiveTrayTarget();
      if (target && paths.length > 0) {
        // Clear the activation before the IPC fires so a fresh drop
        // mid-flight doesn't double-route. Job-added events are the
        // implicit success signal — no extra toast needed.
        activeTrayTargetStore.set(null);
        startCopy(paths, target.path).catch((err) => {
          const message = err instanceof Error ? err.message : String(err);
          pushToast("error", message);
        });
        return;
      }
      // FFM-M08 — dragging a single checksum sidecar onto the window is
      // a verify job, not a copy. Route it to the verifier + result
      // modal instead of the staging dialog.
      if (paths.length === 1 && isSidecarPath(paths[0])) {
        void runSidecarVerify(paths[0]);
        return;
      }
      droppedStore.set(paths);
    }),
    // Phase 8: error / collision prompts + resolution echoes.
    onEvent<ErrorPromptDto>(EVENTS.errorRaised, (p) => {
      errorQueueStore.update(($q) => [...$q, p]);
      showAskedInChain();
    }),
    onEvent<ErrorResolvedDto>(EVENTS.errorResolved, (p) => {
      errorQueueStore.update(($q) => $q.filter((e) => e.id !== p.id));
      pushToast("info", "toast-error-resolved");
    }),
    onEvent<CollisionPromptDto>(EVENTS.collisionRaised, (p) => {
      collisionQueueStore.update(($q) => [...$q, p]);
      showAskedInChain();
      conflictBatchStore.update(($rows) => [
        ...$rows,
        {
          seq: nextConflictRow++,
          jobId: p.jobId,
          id: p.id,
          src: p.src,
          dst: p.dst,
          srcSize: p.srcSize,
          srcModifiedMs: p.srcModifiedMs,
          dstSize: p.dstSize,
          dstModifiedMs: p.dstModifiedMs,
          state: { phase: "pending" } satisfies ConflictBatchRowState,
          createdAtMs: Date.now(),
        },
      ]);
    }),
    onEvent<CollisionResolvedDto>(EVENTS.collisionResolved, (p) => {
      collisionQueueStore.update(($q) => $q.filter((c) => c.id !== p.id));
      conflictBatchStore.update(($rows) =>
        $rows.map((r) =>
          r.id === p.id
            ? {
                ...r,
                state: {
                  phase: "resolved",
                  action: p.resolution,
                  matchedRulePattern: null,
                } satisfies ConflictBatchRowState,
              }
            : r,
        ),
      );
      pushToast("info", "toast-collision-resolved");
    }),
    // Phase 22 — the runner auto-resolved a collision by matching
    // the job's active ConflictProfile. No prompt was registered,
    // so this appends a fresh `resolved` row rather than flipping
    // an existing one.
    onEvent<CollisionAutoResolvedDto>(EVENTS.collisionAutoResolved, (p) => {
      conflictBatchStore.update(($rows) => [
        ...$rows,
        {
          seq: nextConflictRow++,
          jobId: p.jobId,
          id: null,
          src: p.src,
          dst: p.dst,
          srcSize: null,
          srcModifiedMs: null,
          dstSize: null,
          dstModifiedMs: null,
          state: {
            phase: "resolved",
            action: p.resolution,
            matchedRulePattern: p.matchedRulePattern,
          } satisfies ConflictBatchRowState,
          createdAtMs: Date.now(),
        },
      ]);
    }),
    // Phase 13d — per-file live activity. `start`/`dir` append a new
    // row; `progress` patches the existing in-flight row; `done`/
    // `error` flip the phase + bytes. Rows are keyed by
    // `jobId + src` so rapid repeated events collapse onto one row.
    onEvent<FileActivityDto>(EVENTS.fileActivity, (p) => {
      queueActivityEvent(p);
    }),
    // The runner's own gathering of the same rows: a job's files of
    // the last moment in one message, in order. A folder of small
    // files used to cross the bridge twice per file, which held this
    // window's thread and, through the runner's channel, the copy.
    onEvent<FileActivityDto[]>(EVENTS.fileActivityBatch, acceptActivity),
    // Post-Phase-12 paste-hotkey + clipboard-watcher. `count > 0`
    // with `paths` is a live detection ("files appeared on the
    // clipboard"); `count = 0` is the "hotkey fired but nothing to
    // paste" ping. Both surface as toasts — the hotkey's empty case
    // tells the user why nothing happened; the non-empty case
    // hints at the combo.
    onEvent<ClipboardFilesDetectedDto>(
      EVENTS.clipboardFilesDetected,
      (p) => {
        if (p.count === 0) {
          pushToast("info", "toast-clipboard-no-files");
          return;
        }
        // Store last-seen combo so the toast key can interpolate
        // the user-configured shortcut. For now the toast message
        // is a fixed key; the count and combo flow via a future
        // Fluent argument, keeping parity rules simple.
        pushToast("info", "toast-clipboard-files-detected");
      },
    ),
    // Explorer's requests (Copy / Move / Hash / Paste with Freally File
    // Manager, the paste hotkey): the event says one is waiting; the
    // requests themselves are taken from the app, so one sent while the
    // window was still loading is not lost.
    onEvent<unknown>(EVENTS.shellEnqueue, () => {
      void takeShellRequests();
    }),
    onEvent<unknown>(EVENTS.hashInspect, () => {
      void takeShellRequests();
    }),
    // Phase 45.3 — registry events. `queue-added` / `queue-removed`
    // / `queue-merged` mutate the tab strip; `queue-job-routed` only
    // updates badge counts (the snapshot already captures who owns
    // which job). Cheap to re-fetch — the registry lives in-process
    // and the snapshot iterates a `Vec<Queue>`.
    onEvent<unknown>(EVENTS.queueAdded, () => {
      void refreshQueues();
    }),
    onEvent<unknown>(EVENTS.queueRemoved, () => {
      void refreshQueues();
    }),
    onEvent<unknown>(EVENTS.queueMerged, () => {
      void refreshQueues();
    }),
    onEvent<unknown>(EVENTS.queueJobRouted, () => {
      scheduleQueuesRefresh();
    }),
    // Phase 45.6 — user picked a pinned destination from the OS
    // tray menu. Stash it as the active drop target; the next
    // `drop-received` will fast-path into `start_copy` instead of
    // opening the staging dialog. The toast interpolates `$label`,
    // so we pre-format via `t(...)` rather than handing the key
    // straight to `pushToast` (Toast renders raw strings without
    // running them back through the locale table).
    onEvent<PinnedDestinationDto>(EVENTS.trayTargetClicked, (target) => {
      activeTrayTargetStore.set(target);
      pushToast(
        "info",
        t("tray-target-armed-toast", { label: target.label }),
      );
    }),
  ]);
  // A launch from Explorer with the app closed left its request waiting.
  void takeShellRequests();

  return () => {
    for (const un of unlisten) un();
    // Both of these outlived the component that started them: a
    // pending flush would fire into a torn-down store, and the
    // queue-refresh timer would issue an IPC after teardown.
    if (activityFlushTimer !== null) {
      clearTimeout(activityFlushTimer);
      activityFlushTimer = null;
      activityFlushScheduled = false;
    }
    if (queueRouteRefreshTimer !== null) {
      clearTimeout(queueRouteRefreshTimer);
      queueRouteRefreshTimer = null;
    }
  };
}

/**
 * A job that ended (cancelled, or failed) took its open questions with it: the
 * engine no longer waits on them and the backend let them go, so the window
 * lets go too, never offering an answer for a job that is over (found
 * 2026-11-18, with the cancelled-job hang).
 */
function forgetJobQuestions(jobId: number) {
  clearConflictBatch(jobId);
  collisionQueueStore.update(($q) => $q.filter((c) => c.jobId !== jobId));
  errorQueueStore.update(($q) => $q.filter((e) => e.jobId !== jobId));
}

/**
 * Settings → Shell → Notify on job completion: the system's own notice for a
 * job that ended while the window was not in front. Best-effort: a notice
 * that cannot be shown never touches the job.
 */
async function noticeJobEnd(id: number, outcome: "succeeded" | "failed") {
  const job = get(jobsStore).find((j) => j.id === id);
  if (!job) return;
  const inFront = typeof document !== "undefined" && document.visibilityState === "visible" && document.hasFocus();
  if (inFront) return;
  const enabled = await getSettings()
    .then((s) => s.shell.notifyOnCompletion)
    .catch(() => false);
  const notice = completionNotice(job, outcome, enabled, inFront, t, formatBytes);
  if (notice) await showDesktopNotice(notice.title, notice.body).catch(() => {});
}

function updateJob(id: number, patch: (job: JobDto) => JobDto) {
  jobsStore.update(($jobs) => {
    let changed = false;
    const next = $jobs.map((job) => {
      if (job.id !== id) return job;
      changed = true;
      return patch(job);
    });
    return changed ? next : $jobs;
  });
}

export function clearDropped(): void {
  droppedStore.set([]);
}

/// Programmatic push into the staging queue. Used by the Header's
/// file/folder picker buttons — the DropStagingDialog subscribes to
/// `dropped`, so seeding it from anywhere in the UI makes the same
/// "pick destination → start copy" flow kick in.
export function setDropped(paths: string[]): void {
  droppedStore.set(paths);
}

let toastCounter = 0;

/// Schedule a toast. `message` may be either a Fluent key (short,
/// kebab-case) or an already-localised string — the view layer
/// decides which lookup to run.
export function pushToast(
  kind: ToastKind,
  message: string,
  timeoutMs = 4000,
): number {
  const id = ++toastCounter;
  const toast: ToastMessage = { id, kind, message, timeoutMs };
  toastStore.update(($t) => [...$t, toast]);
  if (timeoutMs > 0) {
    setTimeout(() => dismissToast(id), timeoutMs);
  }
  return id;
}

export function dismissToast(id: number): void {
  toastStore.update(($t) => $t.filter((t) => t.id !== id));
}
