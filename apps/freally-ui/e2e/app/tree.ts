/** What landed on disk, compared with what was written: the app leg's ground truth. */

import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";

import type { Page } from "@playwright/test";

import { invoke } from "./fixtures";

/** Every file under `root`, by its path inside it, with its size and digest. */
export function census(root: string): Map<string, { size: number; sha: string }> {
  const out = new Map<string, { size: number; sha: string }>();
  if (!existsSync(root)) return out;
  const walk = (dir: string) => {
    for (const name of readdirSync(dir)) {
      const path = join(dir, name);
      const st = statSync(path);
      if (st.isDirectory()) walk(path);
      else
        out.set(relative(root, path).replace(/\\/g, "/"), {
          size: st.size,
          sha: createHash("sha256").update(readFileSync(path)).digest("hex"),
        });
    }
  };
  walk(root);
  return out;
}

/** Every folder under `root`, empty ones too. */
export function folders(root: string): string[] {
  const out: string[] = [];
  const walk = (dir: string) => {
    for (const name of readdirSync(dir)) {
      const path = join(dir, name);
      if (statSync(path).isDirectory()) {
        out.push(relative(root, path).replace(/\\/g, "/"));
        walk(path);
      }
    }
  };
  if (existsSync(root)) walk(root);
  return out.sort();
}

interface JobDto {
  id: number;
  state: string;
  src: string;
  dst: string;
  kind: string;
  bytesDone: number;
  bytesTotal: number;
  filesDone: number;
  filesTotal: number;
  lastError: string | null;
  /** A job of several items: them (owner, 2026-12-02). */
  items?: string[];
}

/** The app's jobs, from its real bridge. */
export const jobs = (page: Page) => invoke<JobDto[]>(page, "list_jobs");

/**
 * Wait until the job whose source is `src` (and, given `dstUnder`, whose
 * destination is under it) has ended; its last state. The newest such job
 * by id: `list_jobs` is not in the order the jobs were made, and a spec
 * that copies one source twice must name the copy's destination, or the
 * first copy's end is taken for the second's (build 5's leg, 2026-11-21).
 */
export async function ended(page: Page, src: string, timeoutMs = 60_000, dstUnder?: string): Promise<JobDto> {
  const started = Date.now();
  const norm = (p: string) => p.replace(/\\/g, "/").toLowerCase();
  const wanted = (j: JobDto) =>
    norm(j.src) === norm(src) && (!dstUnder || (!!j.dst && norm(j.dst).startsWith(norm(dstUnder))));
  while (Date.now() - started < timeoutMs) {
    const job = (await jobs(page))
      .filter(wanted)
      .sort((a, b) => a.id - b.id)
      .at(-1);
    if (job && ["succeeded", "failed", "cancelled"].includes(job.state)) return job;
    await page.waitForTimeout(150);
  }
  throw new Error(`the job from ${src} did not end in ${timeoutMs / 1000} s`);
}
