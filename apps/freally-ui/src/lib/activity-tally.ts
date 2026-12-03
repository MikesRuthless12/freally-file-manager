/**
 * One pass over the activity rows for everything the window shows of them.
 *
 * With up to 250,000 rows, every 100 ms flush was scanned whole by each
 * component on its own (the running head, the compact view three times, the
 * folders each job is in), and re-sorted whole (Gemini's review, O-10).
 */

type Row = { jobId: number; src: string; dst: string; phase: string; isDir: boolean };

export interface JobTally<R> {
  /** The newest file in flight: the running head's. */
  current: R | null;
  /** The folders of the newest row in flight, a folder's included. */
  dirs: { src: string; dst: string } | null;
  /** Files that failed or changed under the copy. */
  failed: number;
}

export interface ActivityTally<R> {
  byJob: Map<number, JobTally<R>>;
  done: number;
  failed: number;
  /** Files in flight, in the rows' order. */
  inFlight: R[];
}

function parentOf(p: string): string {
  if (!p) return "";
  const i = Math.max(p.lastIndexOf("/"), p.lastIndexOf("\\"));
  if (i <= 0) return p;
  return p.slice(0, i);
}

export function tallyActivity<R extends Row>(rows: readonly R[]): ActivityTally<R> {
  const byJob = new Map<number, JobTally<R>>();
  // The newest in-flight row of each job, its folders worked out once.
  const newest = new Map<number, R>();
  let done = 0;
  let failed = 0;
  const inFlight: R[] = [];
  for (const r of rows) {
    let job = byJob.get(r.jobId);
    if (!job) {
      job = { current: null, dirs: null, failed: 0 };
      byJob.set(r.jobId, job);
    }
    const moving = r.phase === "start" || r.phase === "progress";
    if (r.phase === "done") done += 1;
    else if (r.phase === "error" || r.phase === "source-changed") {
      failed += 1;
      job.failed += 1;
    } else if (moving && !r.isDir) {
      job.current = r;
      inFlight.push(r);
    }
    if (moving || r.phase === "dir") newest.set(r.jobId, r);
  }
  for (const [jobId, r] of newest) {
    const job = byJob.get(jobId);
    if (job) job.dirs = { src: parentOf(r.src), dst: parentOf(r.dst) };
  }
  return { byJob, done, failed, inFlight };
}

/** The activity list in the chosen order. While a copy runs, the rows keep
 *  the order they came in: the order can't be changed then (the control is
 *  locked), and sorting every row on every 100 ms flush was the heaviest
 *  thing the window did (O-10). It sorts once the copy is over. */
export function sortActivity<R extends { src: string; bytesTotal: number }>(
  rows: R[],
  mode: string,
  copying: boolean,
  compare: (a: string, b: string) => number = new Intl.Collator().compare,
): R[] {
  if (copying || mode === "insertion") return rows;
  if (mode === "size-asc" || mode === "size-desc") {
    const dir = mode === "size-asc" ? 1 : -1;
    return rows.slice().sort((a, b) => dir * ((a.bytesTotal || 0) - (b.bytesTotal || 0)));
  }
  if (mode === "name-asc" || mode === "name-desc") {
    // Decorate-sort-undecorate: the name worked out once a row.
    const dir = mode === "name-asc" ? 1 : -1;
    const decorated = rows.map((row) => {
      const i = Math.max(row.src.lastIndexOf("/"), row.src.lastIndexOf("\\"));
      return { row, key: i >= 0 ? row.src.slice(i + 1) : row.src };
    });
    decorated.sort((a, b) => dir * compare(a.key, b.key));
    return decorated.map((d) => d.row);
  }
  // A stale mode from storage: the rows as they are.
  return rows;
}
