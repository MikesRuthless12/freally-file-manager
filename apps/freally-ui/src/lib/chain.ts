/**
 * Roadmap 17.5aj — THE COPY CHAIN (owner, 2026-11-22): every copy Freally
 * takes from Explorer gets a small panel of its own, chained top to bottom
 * (`src-tauri/src/copy_chain.rs`). What a panel shows and when it leaves, and
 * the app's commands for it.
 */

import { invoke } from "@tauri-apps/api/core";

import type { CollisionAction, JobState } from "./types";

/** What a panel says about its copy. */
export type PanelPhase = "waiting" | "running" | "paused" | "done" | "done-problems" | "failed" | "cancelled";

/** How long a clean copy's panel says Done before it leaves (owner: "about two seconds"). */
export const DONE_HOLD_MS = 2000;

/** The chain as the app tells it: its jobs top to bottom, and those shown in the main window. */
export interface ChainDto {
  members: number[];
  expanded: number[];
}

export const CHAIN_CHANGED = "chain-changed";
export const CHAIN_FOCUS = "chain-focus-job";

/** The job a panel's window label names (`chain-<id>`), or null. */
export function jobOfLabel(label: string): number | null {
  const m = /^chain-(\d+)$/.exec(label);
  return m ? Number(m[1]) : null;
}

/** The panel's phase: its job's state, and whether anything went wrong on the way. */
export function panelPhase(job: { state: JobState } | null, troubled: boolean): PanelPhase {
  switch (job?.state) {
    case undefined:
    case "pending":
      return "waiting";
    case "running":
      return "running";
    case "paused":
      return "paused";
    case "succeeded":
      return troubled ? "done-problems" : "done";
    case "failed":
      return "failed";
    case "cancelled":
      return "cancelled";
  }
}

/**
 * When the panel leaves the chain: Done, after its hold; cancelled, at once;
 * anything with something to see (errors, skipped files, conflicts, a failure)
 * stays until the person closes it. Null: it stays.
 */
export function leavesAfter(phase: PanelPhase): number | null {
  if (phase === "done") return DONE_HOLD_MS;
  if (phase === "cancelled") return 0;
  return null;
}

/**
 * Whether an event about the panel's job means the person has something to
 * see: an error or a clash it asked about, or a file a rule skipped (or a rule
 * that stopped the copy).
 */
export function troubles(kind: "error" | "collision" | "auto-resolved", resolution: CollisionAction | null): boolean {
  if (kind !== "auto-resolved") return true;
  return resolution === "skip" || resolution === "abort";
}

/**
 * The chained copy a question waits on, to show in the main window, where the
 * question is: the first one asked, while no copy is shown there already (one
 * at a time). Null when there is none. The main window decides it, because it
 * holds every question; a panel can open after its copy has asked (the app
 * leg, 2026-12-06: a copy whose first file failed at once).
 */
export function waitingToBeShown(chain: ChainDto, askedJobs: number[]): number | null {
  if (chain.expanded.length > 0) return null;
  return askedJobs.find((job) => chain.members.includes(job)) ?? null;
}

// ---------- the app's commands (`copy_chain.rs`) ----------

/** A panel for each of these jobs, at the foot of the chain. */
export function chainOpen(jobIds: number[]): Promise<void> {
  return invoke("chain_open", { jobIds });
}

export function chainState(): Promise<ChainDto> {
  return invoke<ChainDto>("chain_state");
}

/** The chain moved by `(dx, dy)` logical pixels (a panel's bar dragged, or the arrow keys). */
export function chainDrag(dx: number, dy: number): Promise<void> {
  return invoke("chain_drag", { dx, dy });
}

/** The job in the main window with its file list. */
export function chainExpand(job: number): Promise<void> {
  return invoke("chain_expand", { job });
}

/** The job's panel back in its place in the chain. */
export function chainRestore(job: number): Promise<void> {
  return invoke("chain_restore", { job });
}

/** The panel out of the chain, which closes up. */
export function chainLeave(job: number): Promise<void> {
  return invoke("chain_leave", { job });
}
