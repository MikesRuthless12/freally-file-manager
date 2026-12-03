import type { JobDto } from "./types";

type Translate = (key: string, args?: Record<string, string | number>) => string;

/**
 * A job's title in the rail: its name, or, for a job of several items (one
 * paste, drop or start of many: one job since 2026-12-02), "75 items from
 * Downloads", the folder they share (owner, 2026-12-02).
 */
export function jobTitle(job: Pick<JobDto, "name"> & { items?: string[] }, t: Translate): string {
  const count = job.items?.length ?? 0;
  return count > 1 ? t("job-items-from", { count, folder: job.name }) : job.name;
}
