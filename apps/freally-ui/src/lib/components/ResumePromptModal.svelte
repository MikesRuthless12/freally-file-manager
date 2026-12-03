<!--
  Phase 20 — resume prompt for unfinished jobs.

  Shown once per app launch when `pending_resumes()` returns a
  non-empty list and the user has not turned on
  `general.autoResumeInterrupted` in Settings → General. One row per
  unfinished job; the user can resume / discard each individually or
  use the header's bulk actions.

  Resume re-enqueues the job through the existing `start_copy` /
  `start_move` IPC commands; the runner's journal-sink wiring picks
  up the existing redb row by way of the engine's `decide_resume`
  probe (the prefix bytes already on disk are kept, only the tail
  gets copied).

  Discard calls `discard_resume(rowId)` which drops the row +
  per-file checkpoints from the journal; the prompt won't re-appear
  on the next launch.
-->
<script lang="ts">
  import { modalIn, modalOut } from "../fx/transitions";
  import { invoke } from "@tauri-apps/api/core";

  import type { PendingResumeDto } from "../types";
  import { escapeToClose } from "../a11y";
  import { t } from "../i18n";
  import { askConfirm } from "../ask";
  import { errorText } from "../errors";
  import { orToast } from "../or-toast";
  import { pushToast } from "../stores";

  let { rows, autoResume = false, onClose }: {
    rows: PendingResumeDto[];
    autoResume?: boolean;
    onClose: () => void;
  } = $props();

  // When the user has flipped "Auto-resume" on, the modal short-
  // circuits: silently re-enqueue every row and never paint the
  // prompt. The caller (`+page.svelte`) checks the setting before
  // showing the modal at all, but we double-check here so a future
  // direct-mount case can't bypass the preference.
  // Auto-resume runs once. Each resume shrinks `rows`, which re-ran this
  // effect over what was left, so the same jobs were started again and
  // again, concurrently (Gemini's review, B-65).
  let autoStarted = false;
  $effect(() => {
    if (autoResume && rows.length > 0 && !autoStarted) {
      autoStarted = true;
      orToast(resumeAll());
    }
  });

  function fmtBytes(n: number): string {
    if (n < 1024) return `${n} B`;
    if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KiB`;
    if (n < 1024 * 1024 * 1024) return `${(n / 1024 / 1024).toFixed(1)} MiB`;
    return `${(n / 1024 / 1024 / 1024).toFixed(2)} GiB`;
  }

  function fmtAge(ms: number): string {
    if (ms === 0) return "—";
    const elapsed = Date.now() - ms;
    if (elapsed < 60_000) return `${Math.floor(elapsed / 1000)}s ago`;
    if (elapsed < 3_600_000) return `${Math.floor(elapsed / 60_000)}m ago`;
    if (elapsed < 86_400_000) return `${Math.floor(elapsed / 3_600_000)}h ago`;
    return `${Math.floor(elapsed / 86_400_000)}d ago`;
  }

  function pct(row: PendingResumeDto): number {
    if (row.bytesTotal === 0) return 0;
    return Math.round((row.bytesDone / row.bytesTotal) * 100);
  }

  async function resume(row: PendingResumeDto) {
    if (!row.dstRoot) {
      // Delete / shred jobs have no resume strategy in Phase 20.
      // Discard them so the modal stops surfacing them.
      await discard(row);
      return;
    }
    const cmd = row.kind === "move" ? "start_move" : "start_copy";
    try {
      // `destination`, not `dstRoot`: the job's own destination already has
      // the source's name on it, and copying into it landed the resumed
      // files one folder too deep (found by the app leg's restart pass,
      // 2026-11-17).
      await invoke<number[]>(cmd, {
        // A job of several items resumes its items, never the folder they
        // came from (owner, 2026-12-02).
        sources: row.items?.length ? row.items : [row.srcRoot],
        destination: row.destination ?? row.dstRoot,
        // The files the crash left half-made are recopied, not skipped
        // as "already there" (found by the restart pass, 2026-11-17); the
        // ones it finished are skipped, by name: a job with no rule now
        // asks before replacing (2026-12-02).
        options: { resumeSinceMs: row.startedAtMs, collision: "skip" },
      });
      // Drop the row from the modal once re-enqueued; the journal
      // entry stays alive so the new copy_file invocation's
      // `decide_resume` finds the existing checkpoint.
      rows = rows.filter((r) => r.rowId !== row.rowId);
      if (rows.length === 0) onClose();
    } catch (err) {
      console.error("[resume]", err);
      // Shown too: in the console alone, a resume that failed looked like
      // one that did nothing (B-114).
      pushToast("error", errorText(err));
    }
  }

  // The button's way in: Don't resume asks first. `discard` itself stays
  // quiet, for the automatic path that drops a job with nothing to resume.
  async function confirmDiscard(row: PendingResumeDto) {
    if (!(await askConfirm(t("resume-discard-one-confirm")))) return;
    await discard(row);
  }

  async function discard(row: PendingResumeDto) {
    await invoke("discard_resume", { rowId: row.rowId });
    rows = rows.filter((r) => r.rowId !== row.rowId);
    if (rows.length === 0) onClose();
  }

  // One pass at a time: Resume all pressed during the automatic one is not
  // a second pass over the same rows.
  let resuming = false;
  async function resumeAll() {
    if (resuming) return;
    resuming = true;
    try {
      for (const r of [...rows]) await resume(r);
    } finally {
      resuming = false;
    }
  }

  async function discardAll() {
    if (!(await askConfirm(t("resume-discard-all-confirm")))) return;
    await invoke<string[]>("discard_all_resumes");
    rows = [];
    onClose();
  }
</script>

{#if rows.length > 0 && !autoResume}
  <div
    class="backdrop"
    role="presentation"
    onclick={(e) => {
      if (e.target === e.currentTarget) onClose();
    }}
  >
    <div in:modalIn out:modalOut
      class="modal"
      role="dialog"
      aria-labelledby="resume-title"
      tabindex={-1}
      use:escapeToClose={onClose}
    >
      <header>
        <h2 id="resume-title">{t("resume-prompt-title")}</h2>
        <p class="hint">{t("resume-prompt-body", { count: rows.length })}</p>
        <div class="bulk">
          <button type="button" onclick={() => orToast(resumeAll())}>
            {t("resume-prompt-resume-all")}
          </button>
          <button type="button" class="danger" onclick={() => orToast(discardAll())}>
            {t("resume-discard-all")}
          </button>
        </div>
      </header>

      <ul class="rows">
        {#each rows as row (row.rowId)}
          <li>
            <div class="path">
              <strong>{row.srcRoot}</strong>
              {#if row.dstRoot}
                <span class="arrow">→</span>
                <span class="dst">{row.dstRoot}</span>
              {/if}
            </div>
            <div class="meta">
              <span class="kind">{row.kind}</span>
              <span class="progress">
                {fmtBytes(row.bytesDone)} / {fmtBytes(row.bytesTotal)} ({pct(row)}%)
              </span>
              <span class="age">{fmtAge(row.lastCheckpointAtMs)}</span>
            </div>
            <div class="actions">
              <button type="button" onclick={() => orToast(resume(row))}>
                {t("resume-prompt-resume")}
              </button>
              <button type="button" class="danger" onclick={() => orToast(confirmDiscard(row))}>
                {t("resume-discard-one")}
              </button>
            </div>
          </li>
        {/each}
      </ul>

      <footer>
        <button type="button" onclick={onClose}>{t("action-close")}</button>
      </footer>
    </div>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.5);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 1000;
  }
  .modal {
    background: var(--surface, #1a1a1a);
    color: var(--text, #fff);
    border-radius: 8px;
    padding: 1.5rem;
    max-width: 720px;
    width: 90%;
    max-height: 80vh;
    display: flex;
    flex-direction: column;
    gap: 1rem;
    box-shadow: 0 8px 32px rgba(0, 0, 0, 0.5);
  }
  header h2 {
    margin: 0 0 0.5rem 0;
  }
  .hint {
    margin: 0 0 0.75rem 0;
    color: var(--text-muted, #aaa);
    font-size: 0.9rem;
  }
  .bulk {
    display: flex;
    gap: 0.5rem;
  }
  .rows {
    list-style: none;
    padding: 0;
    margin: 0;
    overflow-y: auto;
    flex: 1;
  }
  .rows li {
    padding: 0.75rem 0;
    border-top: 1px solid var(--border, #333);
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
  }
  .rows li:first-child {
    border-top: none;
  }
  .path {
    font-family: var(--font-mono, monospace);
    font-size: 0.9rem;
    word-break: break-all;
  }
  .arrow {
    margin: 0 0.5em;
    color: var(--text-muted, #aaa);
  }
  .dst {
    color: var(--text-muted, #aaa);
  }
  .meta {
    display: flex;
    gap: 1em;
    font-size: 0.85rem;
    color: var(--text-muted, #aaa);
  }
  .kind {
    text-transform: uppercase;
    font-weight: 600;
  }
  .actions {
    display: flex;
    gap: 0.5rem;
    margin-top: 0.25rem;
  }
  button {
    padding: 0.4rem 0.8rem;
    border-radius: 4px;
    border: 1px solid var(--border, #444);
    background: var(--button-bg, #2a2a2a);
    color: var(--text, #fff);
    cursor: pointer;
    font-size: 0.85rem;
  }
  button:hover {
    background: var(--button-bg-hover, #353535);
  }
  button.danger {
    border-color: var(--danger, #c33);
    color: var(--danger, #c33);
  }
  button.danger:hover {
    background: var(--danger, #c33);
    color: var(--text-on-danger, #fff);
  }
  footer {
    display: flex;
    justify-content: flex-end;
  }
</style>
