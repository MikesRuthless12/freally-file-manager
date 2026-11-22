// A job's progress with its verify pass counted (owner, 2026-11-21: "if
// verify is on, is copying half of the progressbar percentage and then
// verifying the other half, and does it keep a timer countdown for
// verifying … if not then it should"). With verify on (`bytesVerified` not
// null), a job's work is its bytes copied and its bytes verified: the two
// halves of one bar. The runner counts both and its time left covers both
// (`src-tauri/src/verify_progress.rs`).

import { progressRatio } from "./format";

/** What a job's progress is made of. */
export interface JobBytes {
  bytesDone: number;
  bytesTotal: number;
  /** Bytes verified so far when the job verifies its copies, else null. */
  bytesVerified?: number | null;
}

const verifies = (job: JobBytes) => job.bytesVerified !== null && job.bytesVerified !== undefined;

/** The job's work done and its whole: twice its bytes when it verifies. */
export function jobWork(job: JobBytes): { done: number; total: number } {
  const total = job.bytesTotal || 0;
  const copied = job.bytesDone || 0;
  return verifies(job) ? { done: copied + (job.bytesVerified || 0), total: total * 2 } : { done: copied, total };
}

/** The job's share done, 0 to 1. */
export function jobRatio(job: JobBytes): number {
  const work = jobWork(job);
  return progressRatio(work.done, work.total);
}

/** The copy's and the verify's own shares (0 to 1), when the job verifies. */
export function jobParts(job: JobBytes): { copied: number; verified: number } | null {
  if (!verifies(job)) return null;
  return {
    copied: progressRatio(job.bytesDone, job.bytesTotal),
    verified: progressRatio(job.bytesVerified || 0, job.bytesTotal),
  };
}

/** Every live job's work added up; in halves only when every one verifies. */
export function liveWork(jobs: JobBytes[]): {
  done: number;
  total: number;
  parts: { copied: number; verified: number } | null;
} {
  let done = 0;
  let total = 0;
  let copied = 0;
  let verified = 0;
  let bytes = 0;
  for (const job of jobs) {
    const work = jobWork(job);
    done += work.done;
    total += work.total;
    copied += job.bytesDone || 0;
    verified += job.bytesVerified || 0;
    bytes += job.bytesTotal || 0;
  }
  const halves = jobs.length > 0 && jobs.every(verifies);
  return {
    done,
    total,
    parts: halves ? { copied: progressRatio(copied, bytes), verified: progressRatio(verified, bytes) } : null,
  };
}
