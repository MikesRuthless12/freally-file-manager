<!--
  Roadmap 17.5aj — one panel of THE COPY CHAIN (owner, 2026-11-22: "chain
  multiple small versions of the app one after the other from top to bottom
  so that they are all 3 connected"; "maximize each individual one to see the
  entire file list or restore it to go back to the 3 chained together"; "when
  one ends it should remove that part of the chain").

  Its own small window (`chain.html`, `src-tauri/src/copy_chain.rs`), one per
  copy Freally took from Explorer: the copy's name, its bar (the copy, then
  the verify, a mark between), percent, speed, time left, files done of all,
  Pause and Cancel. Its bar is drawn by the panel itself, following the theme,
  and dragging it (or its arrow keys) moves the whole chain. Expand shows the
  copy in the main window with its file list. A clean end says Done for two
  seconds and leaves; errors, skipped files or conflicts keep it, marked,
  until it is closed. Nothing in it moves while nothing changes.
-->
<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";

  import Icon from "./window/Icon.svelte";
  import ProgressRun from "./ProgressRun.svelte";
  import { formatBytes, formatCount, formatEta, formatRate } from "../format";
  import { i18nVersion, initI18n, t } from "../i18n";
  import { cancelJob, listJobs, onEvent, pauseJob, resumeJob } from "../ipc";
  import { Holder } from "../held";
  import { jobParts, jobRatio } from "../job-progress";
  import { jobTitle } from "../job-title";
  import {
    chainDrag,
    chainExpand,
    chainLeave,
    jobOfLabel,
    leavesAfter,
    panelPhase,
    troubles,
    type PanelPhase,
  } from "../chain";
  import {
    EVENTS,
    type CollisionAutoResolvedDto,
    type CollisionPromptDto,
    type CollisionResolvedDto,
    type ErrorPromptDto,
    type ErrorResolvedDto,
    type JobDto,
    type JobFailedDto,
    type JobIdDto,
    type JobProgressDto,
  } from "../types";

  const id = jobOfLabel(getCurrentWindow().label);
  let job = $state<JobDto | null>(null);
  let troubled = $state(false);
  let failure = $state<string | null>(null);
  let refusal = $state<string | null>(null);

  const phase: PanelPhase = $derived(panelPhase(job, troubled));
  const ratio = $derived(job ? jobRatio(job) : 0);
  const parts = $derived(job ? jobParts(job) : null);
  const ended = $derived(phase === "done" || phase === "done-problems" || phase === "failed" || phase === "cancelled");

  // Every listener ended when the panel goes, even one not yet in place (B-105).
  const listeners = new Holder();
  let leaving: ReturnType<typeof setTimeout> | null = null;

  async function act(run: () => Promise<void>) {
    refusal = null;
    try {
      await run();
    } catch (e) {
      refusal = e instanceof Error ? e.message : String(e);
    }
  }

  const mine = (p: { id?: number; jobId?: number }) => (p.jobId ?? p.id) === id;
  /** What an event changes: fields, or fields worked out from the copy as it stands. */
  type Patch = Partial<JobDto> | ((j: JobDto) => Partial<JobDto>);
  const applied = (j: JobDto, patch: Patch): JobDto => ({ ...j, ...(typeof patch === "function" ? patch(j) : patch) });
  const update = (patch: Patch) => {
    if (job) {
      job = applied(job, patch);
      return;
    }
    // Not known yet: its first look came before the app had it in a queue, and
    // every event about it went by unheard, a cancelled copy's panel waiting
    // for good (the app leg, 2026-12-06). Looked up now, then the event.
    void listJobs()
      .then((all) => {
        const found = all.find((j) => j.id === id);
        if (found && !job) job = applied(found, patch);
        else if (job) job = applied(job, patch);
      })
      .catch(() => {});
  };
  /** A question waits on this copy: its prompt lives in the main window. */
  const ask = () => {
    troubled = true;
    if (id !== null) void act(() => chainExpand(id));
  };

  onMount(async () => {
    void initI18n();
    if (id === null) return;
    for (const start of [
      () => onEvent<JobDto>(EVENTS.jobAdded, (j) => {
        if (j.id === id) job = j;
      }),
      () => onEvent<JobIdDto>(EVENTS.jobStarted, (p) => mine(p) && update({ state: "running" })),
      () => onEvent<JobProgressDto>(EVENTS.jobProgress, (p) => {
        if (!mine(p)) return;
        update({
          bytesDone: p.bytesDone,
          bytesTotal: p.bytesTotal,
          filesDone: p.filesDone,
          filesTotal: p.filesTotal,
          bytesVerified: p.bytesVerified ?? null,
          rateBps: p.rateBps,
          etaSeconds: p.etaSeconds,
          state: job?.state === "paused" ? "paused" : "running",
        });
      }),
      () => onEvent<JobIdDto>(EVENTS.jobPaused, (p) => mine(p) && update({ state: "paused" })),
      () => onEvent<JobIdDto>(EVENTS.jobResumed, (p) => mine(p) && update({ state: "running" })),
      () => onEvent<JobIdDto>(EVENTS.jobCancelled, (p) => mine(p) && update({ state: "cancelled", rateBps: 0 })),
      // Through update, so a copy not known yet (its end came before the
      // panel's first look) still ends here (the app leg, 2026-12-06).
      () => onEvent<JobIdDto>(EVENTS.jobCompleted, (p) => {
        if (!mine(p)) return;
        update((j) => ({
          state: "succeeded",
          bytesDone: j.bytesTotal || j.bytesDone,
          filesDone: j.filesTotal || j.filesDone,
          bytesVerified: j.bytesVerified == null ? null : j.bytesTotal,
          rateBps: 0,
          etaSeconds: 0,
        }));
      }),
      () => onEvent<JobFailedDto>(EVENTS.jobFailed, (p) => {
        if (!mine(p)) return;
        failure = p.message;
        update({ state: "failed", lastError: p.message, rateBps: 0 });
      }),
      // The job removed from the app (its history cleared): nothing left to show.
      () => onEvent<JobIdDto>(EVENTS.jobRemoved, (p) => mine(p) && id !== null && void chainLeave(id)),
      () => onEvent<ErrorPromptDto>(EVENTS.errorRaised, (p) => mine(p) && troubles("error", null) && ask()),
      () => onEvent<CollisionPromptDto>(EVENTS.collisionRaised, (p) => mine(p) && troubles("collision", null) && ask()),
      () => onEvent<CollisionAutoResolvedDto>(EVENTS.collisionAutoResolved, (p) => {
        if (mine(p) && troubles("auto-resolved", p.resolution)) troubled = true;
      }),
      // A question answered about this copy: it had something to see, even
      // when its question came before this panel listened (a copy whose first
      // file failed at once; the main window asked it, the app leg 2026-12-06).
      () => onEvent<ErrorResolvedDto>(EVENTS.errorResolved, (p) => {
        if (mine(p)) troubled = true;
      }),
      () => onEvent<CollisionResolvedDto>(EVENTS.collisionResolved, (p) => {
        if (mine(p)) troubled = true;
      }),
    ])
      listeners.hold(start);
    // What the job already did before this page listened.
    try {
      job = (await listJobs()).find((j) => j.id === id) ?? job;
    } catch {
      // The app answers its own pages; nothing to do if it can't.
    }
  });

  // A clean end leaves after its Done; a cancelled one at once; anything with
  // something to see stays until closed (`leavesAfter`).
  $effect(() => {
    const after = leavesAfter(phase);
    if (after === null || leaving !== null || id === null) return;
    leaving = setTimeout(() => void chainLeave(id), after);
  });

  onDestroy(() => {
    listeners.release();
    if (leaving !== null) clearTimeout(leaving);
  });

  // The bar dragged moves the whole chain: the page's own drag, so no move
  // the app makes comes back as one the person made (`copy_chain.rs`).
  let from: { x: number; y: number } | null = null;
  let owed = { x: 0, y: 0 };
  let sending = false;
  async function flush() {
    if (sending || (owed.x === 0 && owed.y === 0)) return;
    sending = true;
    const { x, y } = owed;
    owed = { x: 0, y: 0 };
    try {
      await chainDrag(x, y);
    } finally {
      sending = false;
      void flush();
    }
  }
  function grab(e: PointerEvent) {
    if (e.button !== 0 || (e.target as HTMLElement).closest("button")) return;
    from = { x: e.screenX, y: e.screenY };
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }
  function drag(e: PointerEvent) {
    if (!from) return;
    owed = { x: owed.x + e.screenX - from.x, y: owed.y + e.screenY - from.y };
    from = { x: e.screenX, y: e.screenY };
    void flush();
  }
  function drop() {
    from = null;
  }
  // Every drag has a keyboard way: the arrow keys move the chain 10 px.
  function nudge(e: KeyboardEvent) {
    const step = e.shiftKey ? 40 : 10;
    const by: Record<string, [number, number]> = {
      ArrowLeft: [-step, 0],
      ArrowRight: [step, 0],
      ArrowUp: [0, -step],
      ArrowDown: [0, step],
    };
    const d = by[e.key];
    if (!d) return;
    e.preventDefault();
    void act(() => chainDrag(d[0], d[1]));
  }

  const status = $derived.by(() => {
    // Said again once the translations arrive: `t` reads them unwatched, and a
    // copy waiting its turn changes nothing else, so it kept its key,
    // "{chain-waiting}" (the app leg, 2026-12-06).
    void $i18nVersion;
    switch (phase) {
      case "waiting":
        return t("chain-waiting");
      case "paused":
        return t("chain-paused");
      case "done":
        return t("chain-done");
      case "done-problems":
        return t("chain-done-problems");
      case "failed":
        return t("chain-failed", { reason: failure ?? job?.lastError ?? "" });
      case "cancelled":
        return t("chain-cancelled");
      default:
        return parts
          ? t("chain-copying-verifying", {
              copied: Math.round(parts.copied * 100),
              verified: Math.round(parts.verified * 100),
            })
          : t(job?.kind === "move" ? "chain-moving" : "chain-copying");
    }
  });
</script>

{#key $i18nVersion}
  <main
    class="panel"
    class:stays={phase === "done-problems" || phase === "failed"}
    aria-label={t("chain-panel")}
    data-testid="chain-panel"
    data-phase={phase}
    data-job={id}
  >
    <!-- The bar is dragged with the pointer; its grip button moves it from the keyboard. -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <header
      class="bar"
      onpointerdown={grab}
      onpointermove={drag}
      onpointerup={drop}
      onpointercancel={drop}
    >
      <button
        type="button"
        class="grip"
        onkeydown={nudge}
        aria-label={t("chain-move")}
        title={t("chain-move")}
        data-testid="chain-grip"
      >
        <Icon name={job?.kind === "move" ? "move" : "copy"} size={15} />
      </button>
      <span class="name" title={job?.src}>{job ? jobTitle(job, t) : t("chain-waiting")}</span>
      <button
        type="button"
        class="round plain"
        onclick={() => id !== null && act(() => chainExpand(id))}
        aria-label={t("chain-expand")}
        title={t("chain-expand")}
        data-testid="chain-expand"
      >
        <Icon name="expand" size={13} />
      </button>
      {#if ended}
        <button
          type="button"
          class="round plain"
          onclick={() => id !== null && act(() => chainLeave(id))}
          aria-label={t("chain-close")}
          title={t("chain-close")}
          data-testid="chain-close"
        >
          <Icon name="remove" size={13} />
        </button>
      {/if}
    </header>

    <div class="row">
      <span class="status" role="status" aria-live="polite" data-testid="chain-status">
        {#if phase === "done"}<Icon name="ok" size={13} />{:else if phase === "done-problems"}<Icon name="warn" size={13} />{:else if phase === "failed"}<Icon name="error" size={13} />{/if}
        {status}
      </span>
      <span class="pct" data-testid="chain-percent">{Math.round(ratio * 100)}%</span>
    </div>

    <!-- The fleet's display (the plot kit's track and lit run, 17.5o): the
         copy, then the verify, a mark between. Always measured, so it never
         sweeps (nothing moves while nothing changes). -->
    <div
      role="progressbar"
      aria-label={t("chain-progress")}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={Math.round(ratio * 100)}
    >
      <ProgressRun share={parts ? parts.copied : ratio} verified={parts ? parts.verified : null} height={8} testId="chain-bar" />
    </div>

    <div class="row foot">
      {#if !ended}
        <button
          type="button"
          class="round"
          onclick={() => id !== null && act(() => (phase === "paused" ? resumeJob(id) : pauseJob(id)))}
          disabled={phase === "waiting"}
          aria-label={phase === "paused" ? t("action-resume") : t("action-pause")}
          title={phase === "paused" ? t("action-resume") : t("action-pause")}
          data-testid="chain-pause"
        >
          <Icon name={phase === "paused" ? "play" : "pause"} size={13} />
        </button>
        <button
          type="button"
          class="round"
          onclick={() => id !== null && act(() => cancelJob(id))}
          aria-label={t("chain-cancel")}
          title={t("chain-cancel")}
          data-testid="chain-cancel"
        >
          <Icon name="stop" size={12} />
        </button>
      {:else if phase === "done-problems" || phase === "failed"}
        <button
          type="button"
          class="text"
          onclick={() => id !== null && act(() => chainExpand(id))}
          data-testid="chain-show-problems"
        >
          {t("chain-show-problems")}
        </button>
      {/if}
      <span class="grow"></span>
      <span class="mono" data-testid="chain-figures">
        {#if job}
          {t("chain-files", { done: formatCount(job.filesDone), total: formatCount(job.filesTotal) })}
          · {formatBytes(job.bytesDone)} / {formatBytes(job.bytesTotal)}
          {#if phase === "running" && job.rateBps > 0}
            · {formatRate(job.rateBps)} · {formatEta(job.etaSeconds, t)}
          {/if}
        {/if}
      </span>
    </div>
    {#if refusal}<p class="refusal" role="alert">{refusal}</p>{/if}
  </main>
{/key}

<style>
  :global(html),
  :global(body) {
    margin: 0;
    height: 100%;
    overflow: hidden;
    background: var(--color-bg, var(--bg));
    color: var(--color-fg, var(--fg));
  }

  .panel {
    box-sizing: border-box;
    height: 100vh;
    display: grid;
    grid-template-rows: auto auto auto auto;
    align-content: start;
    gap: 8px;
    padding: 0 12px 10px;
    border: 1px solid var(--color-border, var(--border));
    font-size: 13px;
  }

  .panel.stays {
    border-color: var(--color-warn, var(--warn));
  }

  .bar {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 32px;
    margin: 0 -12px;
    padding: 0 8px 0 6px;
    background: var(--color-surface, var(--surface));
    border-bottom: 1px solid var(--color-border, var(--border));
    user-select: none;
    touch-action: none;
  }

  .grip,
  .round {
    display: inline-grid;
    place-items: center;
    min-width: 24px;
    min-height: 24px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: inherit;
  }

  .round:not(.plain) {
    width: 28px;
    height: 28px;
    border-radius: 50%;
    border: 1px solid var(--color-border, var(--border));
  }

  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-weight: 600;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .status {
    flex: 1;
    min-width: 0;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .pct {
    font-family: var(--plot-mono, var(--mono));
    font-variant-numeric: tabular-nums;
    font-size: 18px;
    font-weight: 700;
  }

  .foot {
    gap: 6px;
  }

  .grow {
    flex: 1;
  }

  .mono {
    font-family: var(--plot-mono, var(--mono));
    font-variant-numeric: tabular-nums;
    font-size: 11.5px;
    color: var(--fg-dim);
    white-space: nowrap;
  }

  .text {
    min-height: 24px;
    padding: 0 10px;
    border: 1px solid var(--color-border, var(--border));
    border-radius: 6px;
    background: transparent;
    color: inherit;
  }

  .refusal {
    margin: 0;
    color: var(--color-danger, var(--danger));
    font-size: 12px;
  }

</style>
