/**
 * Settings → Shell → Notify on job completion (the RC wiring check found it
 * saved and read by nothing, 2026-11-18): the desktop notice a finished job
 * gives. Only when the setting is on and the window is not in front; a person
 * watching the window sees the job end there. A cancelled job gives none: the
 * person cancelled it.
 */

import type { JobDto } from "./types";

export interface DesktopNotice {
  title: string;
  body: string;
}

type Translate = (key: string, args?: Record<string, string | number>) => string;

/** A job's name: the last part of its source, a drive root as itself ("D:"). */
function jobName(src: string): string {
  const parts = src.split(/[\\/]+/).filter(Boolean);
  return parts.at(-1) ?? src;
}

export function completionNotice(
  job: Pick<JobDto, "src" | "filesDone" | "filesTotal" | "bytesDone" | "bytesTotal" | "lastError">,
  outcome: "succeeded" | "failed",
  enabled: boolean,
  inFront: boolean,
  t: Translate,
  size: (bytes: number) => string,
): DesktopNotice | null {
  if (!enabled || inFront) return null;
  const name = jobName(job.src);
  if (outcome === "failed") {
    return {
      title: t("notice-job-failed-title"),
      body: t("notice-job-failed-body", { name, error: job.lastError ?? "" }),
    };
  }
  return {
    title: t("notice-job-done-title"),
    body: t("notice-job-done-body", {
      name,
      files: job.filesTotal || job.filesDone,
      size: size(job.bytesTotal || job.bytesDone),
    }),
  };
}
