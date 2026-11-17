/**
 * The running job's extras in the job pane (owner, 2026-11-17, TeraCopy's
 * running view, "to look like this"):
 * - its copy speed over time, for the graph behind the job's figures;
 * - "Verify": once the job ends, every copied file compared with its
 *   source (the re-audit, its report shown);
 * - "Unattended": nothing asked while it runs. A file already there, or
 *   one that fails, is skipped; each question is answered on its own, so
 *   turning it off brings the questions back, and the dialogs leave the
 *   job's questions out while it is on.
 *
 * `watchJobExtras()` runs it, once, from the app's root.
 */
import { get, writable, type Readable } from "svelte/store";

import { reauditRun, resolveCollision, resolveError } from "./ipc";
import { collisionQueue, errorQueue, jobs, openReauditResult, pushToast } from "./stores";
import type { JobDto } from "./types";

/** One speed sample per half second; two minutes of them kept. */
export const SAMPLE_EVERY_MS = 500;
export const SPEED_SAMPLES = 240;

const speedStore = writable<Record<number, number[]>>({});
const verifyStore = writable<ReadonlySet<number>>(new Set());
const unattendedStore = writable<ReadonlySet<number>>(new Set());

/** Each running job's copy speed, oldest first (bytes a second). */
export const speedSamples: Readable<Record<number, number[]>> = { subscribe: speedStore.subscribe };
/** The jobs to verify when they end. */
export const verifyWhenDone: Readable<ReadonlySet<number>> = { subscribe: verifyStore.subscribe };
/** The jobs that ask nothing while they run. */
export const unattended: Readable<ReadonlySet<number>> = { subscribe: unattendedStore.subscribe };

function toggled(set: ReadonlySet<number>, id: number, on: boolean): ReadonlySet<number> {
  const next = new Set(set);
  if (on) next.add(id);
  else next.delete(id);
  return next;
}

export function setVerifyWhenDone(id: number, on: boolean): void {
  verifyStore.update((s) => toggled(s, id, on));
}

export function setUnattended(id: number, on: boolean): void {
  unattendedStore.update((s) => toggled(s, id, on));
}

/** A job's samples with the speed now appended, the oldest dropped past `SPEED_SAMPLES`. Pure. */
export function withSample(samples: readonly number[] | undefined, rate: number): number[] {
  const next = [...(samples ?? []), Number.isFinite(rate) && rate > 0 ? rate : 0];
  return next.length > SPEED_SAMPLES ? next.slice(next.length - SPEED_SAMPLES) : next;
}

/** Where a copy of `src` into `dst` put it: `dst\<name of src>`. Pure. */
export function copiedTo(src: string, dst: string): string {
  const sep = dst.includes("\\") ? "\\" : "/";
  const name = src.split(/[\\/]/).filter(Boolean).at(-1) ?? "";
  const last = dst.split(/[\\/]/).filter(Boolean).at(-1) ?? "";
  return name && last.toLowerCase() !== name.toLowerCase() ? `${dst.replace(/[\\/]+$/, "")}${sep}${name}` : dst;
}

/** The folder a path is in (the path itself when it has none). Pure. */
export function folderOf(path: string): string {
  const at = Math.max(path.lastIndexOf("\\"), path.lastIndexOf("/"));
  if (at <= 0) return path;
  // `C:\x` → `C:\`, `/x` → `/`.
  const head = path.slice(0, at);
  return /^[A-Za-z]:$/.test(head) ? `${head}\\` : head;
}

async function verify(job: JobDto): Promise<void> {
  if (!job.dst) return;
  try {
    openReauditResult(await reauditRun(job.src, copiedTo(job.src, job.dst), "blake3"));
  } catch (e) {
    pushToast("error", e instanceof Error ? e.message : String(e));
  }
}

/** Start the extras: speed samples, verify when done, unattended answers. */
export function watchJobExtras(): () => void {
  const sampledAt = new Map<number, number>();
  const stops: (() => void)[] = [];

  stops.push(
    jobs.subscribe(($jobs) => {
      const now = Date.now();
      const samples = get(speedStore);
      let next: Record<number, number[]> | null = null;
      for (const j of $jobs) {
        if (j.state !== "running" || now - (sampledAt.get(j.id) ?? 0) < SAMPLE_EVERY_MS) continue;
        sampledAt.set(j.id, now);
        next ??= { ...samples };
        next[j.id] = withSample(samples[j.id], j.rateBps);
      }
      // A job gone from the queue takes its samples with it.
      const live = new Set($jobs.map((j) => j.id));
      for (const id of Object.keys(samples).map(Number)) {
        if (!live.has(id)) {
          next ??= { ...samples };
          delete next[id];
          sampledAt.delete(id);
        }
      }
      if (next) speedStore.set(next);

      const wanted = get(verifyStore);
      for (const j of $jobs) {
        if (!wanted.has(j.id)) continue;
        if (j.state === "succeeded") {
          setVerifyWhenDone(j.id, false);
          void verify(j);
        } else if (j.state === "failed" || j.state === "cancelled") {
          setVerifyWhenDone(j.id, false);
        }
      }
    }),
  );

  // Unattended: each question its job raises is answered Skip, one by one
  // (never "for all", so turning it off asks again); the ones already
  // waiting when it is turned on, too.
  const answeredErrors = new Set<number>();
  const answeredCollisions = new Set<number>();
  const answer = () => {
    const quiet = get(unattendedStore);
    if (quiet.size === 0) return;
    for (const p of get(errorQueue)) {
      if (!quiet.has(p.jobId) || answeredErrors.has(p.id)) continue;
      answeredErrors.add(p.id);
      resolveError(p.id, "skip", false).catch((e) => pushToast("error", e instanceof Error ? e.message : String(e)));
    }
    for (const p of get(collisionQueue)) {
      if (!quiet.has(p.jobId) || answeredCollisions.has(p.id)) continue;
      answeredCollisions.add(p.id);
      resolveCollision(p.id, "skip", null, false).catch((e) =>
        pushToast("error", e instanceof Error ? e.message : String(e)),
      );
    }
  };
  stops.push(errorQueue.subscribe(answer), collisionQueue.subscribe(answer), unattendedStore.subscribe(answer));

  return () => {
    for (const stop of stops) stop();
  };
}
