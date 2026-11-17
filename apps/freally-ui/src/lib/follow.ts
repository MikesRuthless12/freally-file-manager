/**
 * Auto-scroll (owner, 2026-11-17: "the files should be copied and
 * scrolling with the file that's being copied, not just sitting at the
 * bottom of the list"): which activity row to keep in view, and when a
 * person's own scrolling pauses that. tests/unit/follow.test.ts
 */

/** How long a person's own scroll pauses following. */
export const FOLLOW_PAUSE_MS = 4_000;

/**
 * The row being copied: the furthest one along that is starting or in
 * progress. -1 when nothing is being copied.
 */
export function activeRowIndex(rows: readonly { phase: string }[]): number {
  for (let i = rows.length - 1; i >= 0; i--) {
    const phase = rows[i]?.phase;
    if (phase === "progress" || phase === "start") return i;
  }
  return -1;
}

/** Whether following waits: the person scrolled the list themselves just now. */
export function followPaused(lastScrolledByHandAt: number, now: number, pauseMs = FOLLOW_PAUSE_MS): boolean {
  return lastScrolledByHandAt > 0 && now - lastScrolledByHandAt < pauseMs;
}

/** The list's scroll position that puts a row in its middle. */
export function scrollTopToCentre(o: { rowTop: number; rowHeight: number; viewHeight: number }): number {
  return Math.max(0, Math.round(o.rowTop + o.rowHeight / 2 - o.viewHeight / 2));
}

/**
 * `work` run on the next frame, however many times it is asked for before
 * that frame: one waits at a time, and it reads what is newest when it
 * runs (found 2026-11-17: one callback per change, each holding its own
 * rows, piled up to gigabytes while frames did not run).
 */
export function oncePerFrame(work: () => void, frame: (cb: () => void) => void = requestAnimationFrame): () => void {
  let waiting = false;
  return () => {
    if (waiting) return;
    waiting = true;
    frame(() => {
      waiting = false;
      work();
    });
  };
}
