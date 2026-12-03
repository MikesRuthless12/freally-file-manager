/** One boosted job, and the siblings its boost paused (FFM-M19). */
export type Boost = { queueId: number; jobId: number; paused: number[] };

const ACTIVE = new Set(["running", "paused", "pending"]);

/**
 * Whether `boost` has outlived its job: the job ended (succeeded, failed,
 * cancelled) or left the list. Clear Boost is offered only while the job
 * is active, so such a boost was never cleared and its siblings stayed
 * paused for good (Gemini's review, B-106).
 */
export function boostOutlived(
  boost: Boost | null,
  jobs: readonly { id: number; state: string }[],
): boolean {
  if (boost === null) return false;
  const job = jobs.find((j) => j.id === boost.jobId);
  return job === undefined || !ACTIVE.has(job.state);
}
