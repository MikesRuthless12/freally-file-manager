/**
 * The left rail's running jobs, newest first (owner, 2026-11-22: "open up
 * the history starting from the top so that the left side of my app at the
 * top shows the most recent"): the job being copied sits at the top, in
 * view, with its progress. A new array; the store's own list is untouched.
 */
export function newestFirst<T extends { id: number }>(jobs: readonly T[]): T[] {
  return [...jobs].sort((a, b) => b.id - a.id);
}
