/**
 * What the main window's job pane shows (owner, 2026-11-17: "my history is
 * on the left and you can click and restart each one", TeraCopy's way):
 * the new job (nothing picked), a job in the queue, or a past job from the
 * history.
 */

import { writable } from "svelte/store";

import type { CopyOptionsDto, HistoryJobDto } from "./types";

export type Selection = { kind: "new" } | { kind: "job"; id: number } | { kind: "history"; row: HistoryJobDto };

export const selection = writable<Selection>({ kind: "new" });

/**
 * The new job chosen on purpose (its button in the history column): a job
 * that starts then does not take the pane away from what is being set up
 * (found 2026-11-17 by the app leg). Anything else selected clears it.
 */
export const newChosen = writable(false);
selection.subscribe((s) => {
  if (s.kind !== "new") newChosen.set(false);
});

/** Whether a job that has just started takes the pane: only from the new
 *  job's view the person did not choose (the app's first view). Pure. */
export function startTakesPane(kind: Selection["kind"], chosen: boolean): boolean {
  return kind === "new" && !chosen;
}

/** The history column shown or folded away (the title bar's button). */
export const railOpen = writable(true);

/** The new job's target, picked in the Target tab ("" until picked). */
export const newTarget = writable("");

/** The Options tab's choices for the next job started from the pane (the
 *  ones a single job can carry); Save as default makes them every job's. */
export const jobOptions = writable<CopyOptionsDto>({ collision: "prompt" });

/** A path shortened in its middle, keeping the drive and the last folder:
 *  `C:\Users\me\…\Holidays`. Pure. */
export function middlePath(path: string, max = 34): string {
  if (path.length <= max) return path;
  const sep = path.includes("\\") ? "\\" : "/";
  const parts = path.split(sep).filter((p, i) => p !== "" || i === 0);
  const last = parts.at(-1) ?? "";
  const head = parts[0] === "" ? sep : parts[0] + sep;
  const room = max - head.length - last.length - 2;
  if (room < 4) return `${head}…${sep}${last}`.slice(0, Math.max(max, last.length + 3));
  let middle = "";
  for (const part of parts.slice(1, -1)) {
    if ((middle + part + sep).length > room) break;
    middle += part + sep;
  }
  return `${head}${middle}…${sep}${last}`;
}

/** The compact view: a small window with the job in progress and at most
 *  four files in flight (owner, 2026-11-17: "it shows up to 4 file
 *  transfers happening in the small window with the circular small
 *  progressbars and no more, but when you expand the view, then it shows
 *  them all in the file list"). */
export const compactView = writable(false);

/** The files shown in flight in the compact view, at most. */
export const COMPACT_RINGS = 4;

/** The files in flight, oldest first, at most `max` of them. Pure. */
export function inFlight<T extends { phase: string; addedAtMs: number; isDir: boolean }>(rows: T[], max = COMPACT_RINGS): T[] {
  return rows
    .filter((r) => !r.isDir && (r.phase === "start" || r.phase === "progress"))
    .sort((a, b) => a.addedAtMs - b.addedAtMs)
    .slice(0, max);
}
