<!--
  Scrollable list of job rows. Uses `content-visibility: auto` for
  offscreen skipping instead of a full virtual list — sufficient
  through ~5000 rows, and a real virtual scroller can land later
  without touching the row component.

  Keyboard nav: Up/Down moves focus across rows, Enter/Space opens
  details for the focused row (handled on the row itself).
-->
<script lang="ts">
  import JobRow from "./JobRow.svelte";
  import EmptyState from "./EmptyState.svelte";
  import { activityFollow, visibleJobs } from "../stores";
  import { newestFirst } from "../rail-order";
  import type { JobDto } from "../types";

  interface Props {
    selectedId: number | null;
    onSelect: (id: number) => void;
    onContextMenu: (e: MouseEvent, job: JobDto) => void;
    onOpenDetails: (job: JobDto) => void;
    /** In the history column: no scroll of its own, no empty state, the
     *  rows drawn as cards. */
    embedded?: boolean;
  }

  let { selectedId, onSelect, onContextMenu, onOpenDetails, embedded = false }: Props = $props();

  // In the rail, the newest job first (owner, 2026-11-22: "the left side
  // of my app at the top shows the most recent"); elsewhere, in order.
  const rows = $derived(embedded ? newestFirst($visibleJobs) : $visibleJobs);

  // Auto-scroll (owner, 2026-11-17: "the history at the top should
  // scroll to the bottom when the next history item is added"): a new
  // job brings the list to it, while Auto-scroll is on. In the rail the
  // new job is the top row, and the rail's own scroll area (this list has
  // none there) is brought to it.
  let listEl: HTMLDivElement | null = $state(null);
  let seen = 0;
  $effect(() => {
    const count = $visibleJobs.length;
    if (count > seen && $activityFollow) {
      requestAnimationFrame(() => {
        if (!listEl) return;
        if (embedded) listEl.firstElementChild?.scrollIntoView({ block: "nearest" });
        else listEl.scrollTop = listEl.scrollHeight;
      });
    }
    seen = count;
  });

  function onKeydown(e: KeyboardEvent) {
    if (!(e.target instanceof HTMLElement)) return;
    if (!e.target.classList.contains("row")) return;
    if (e.key === "ArrowDown") {
      e.preventDefault();
      const next = e.target.nextElementSibling as HTMLElement | null;
      next?.focus();
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      const prev = e.target.previousElementSibling as HTMLElement | null;
      prev?.focus();
    }
  }
</script>

<div
  bind:this={listEl}
  class="list"
  class:embedded
  role="grid"
  tabindex="-1"
  aria-rowcount={$visibleJobs.length}
  onkeydown={onKeydown}
>
  {#if $visibleJobs.length === 0}
    {#if !embedded}<EmptyState />{/if}
  {:else}
    {#each rows as job (job.id)}
      <div class="holder">
        <JobRow
          {job}
          selected={selectedId === job.id}
          onSelect={() => onSelect(job.id)}
          onContextMenu={(e) => onContextMenu(e, job)}
          onOpenDetails={() => onOpenDetails(job)}
        />
      </div>
    {/each}
  {/if}
</div>

<style>
  .list {
    flex: 1;
    min-height: 0;
    overflow: auto;
    background: var(--list-bg, var(--bg, #ffffff));
  }

  /* In the history column: the rail scrolls, the rows become cards. */
  .list.embedded {
    flex: none;
    overflow: visible;
    background: transparent;
    display: grid;
    gap: 6px;
    container-type: inline-size;
  }

  .holder {
    /* Let the browser skip offscreen row layout — cheap "virtual
       list" for modest queue sizes. */
    content-visibility: auto;
    contain-intrinsic-size: 44px;
  }
</style>
