/**
 * THE FLEET DISPLAY (roadmap 17.5o): every surface that draws from data,
 * photographed with data in both themes, so the owner can judge each
 * against Freally Oscillate's approved pictures
 * (`Desktop\Freally Oscillate - look samples\display-AFTER-*.png`).
 *
 * Skipped unless `DISPLAY_SHOTS=<label>` names the set (`before`, `after`):
 *
 *     DISPLAY_SHOTS=before pnpm exec playwright test e2e/look-display.spec.ts --project=chromium
 *
 * Pictures land in `target/visual/display-<label>-<surface>-<theme>.png`.
 * The fleet cursor is left out of every picture (`NO_CURSOR`).
 *
 * Harness convention: handlers are registered AFTER `page.goto("/")`,
 * because navigating rebuilds the mock registry with defaults only.
 */

import { mkdirSync } from "node:fs";

import type { Page } from "@playwright/test";

import { NO_CURSOR, test, type TauriFixture } from "./fixtures/test";

const OUT = "../../target/visual";
const label = process.env.DISPLAY_SHOTS ?? "";
const MIB = 1024 * 1024;
const GIB = 1024 * MIB;
const DAY_MS = 24 * 60 * 60 * 1000;

/** A job half way through a folder of files: the ring, the bar, the activity rows. */
const RUNNING = {
  id: 7,
  queueId: 0,
  kind: "copy",
  state: "running",
  src: "D:/Photos/2026",
  dst: "E:/Backup",
  name: "2026",
  subpath: null,
  bytesDone: Math.round(2.6 * GIB),
  bytesTotal: Math.round(4.1 * GIB),
  filesDone: 812,
  filesTotal: 1290,
  rateBps: 412 * MIB,
  etaSeconds: 4,
  startedAtMs: Date.now() - 7000,
  finishedAtMs: null,
  lastError: null,
};

/** Thirty days of copying, uneven as a real month is: quiet days, a few big ones. */
function month(): { dateMs: number; bytes: number; files: number; jobs: number }[] {
  const today = Math.floor(Date.now() / DAY_MS) * DAY_MS;
  const shape = [
    0.2, 0.0, 1.4, 2.1, 0.6, 0.0, 0.0, 3.8, 5.2, 2.4, 0.9, 0.0, 1.1, 1.8, 0.4, 0.0, 6.1, 7.4, 3.3,
    1.2, 0.0, 0.7, 2.9, 4.4, 1.6, 0.0, 0.3, 2.2, 3.1, 1.9,
  ];
  return shape.map((g, i) => ({
    dateMs: today - (29 - i) * DAY_MS,
    bytes: Math.round(g * GIB),
    files: Math.round(g * 900),
    jobs: g > 0 ? 1 + Math.round(g) : 0,
  }));
}

async function shot(page: Page, name: string, theme: string, clip?: string) {
  mkdirSync(OUT, { recursive: true });
  const path = `${OUT}/display-${label}-${name}-${theme}.png`;
  if (clip) {
    await page.locator(clip).first().screenshot({ path, style: NO_CURSOR });
  } else {
    await page.screenshot({ path, style: NO_CURSOR });
  }
}

async function running(page: Page, tauri: TauriFixture) {
  await tauri.handleValue("list_jobs", [RUNNING]);
  await tauri.handleValue("globals", {
    state: "copying",
    activeJobs: 1,
    queuedJobs: 0,
    pausedJobs: 0,
    failedJobs: 0,
    succeededJobs: 0,
    bytesDone: RUNNING.bytesDone,
    bytesTotal: RUNNING.bytesTotal,
    rateBps: RUNNING.rateBps,
    etaSeconds: 4,
    errors: 0,
  });
  await tauri.emit("job-added", RUNNING);
  await tauri.emit("job-started", { id: RUNNING.id });
  await tauri.emit("job-progress", {
    id: RUNNING.id,
    bytesDone: RUNNING.bytesDone,
    bytesTotal: RUNNING.bytesTotal,
    filesDone: RUNNING.filesDone,
    filesTotal: RUNNING.filesTotal,
    rateBps: RUNNING.rateBps,
    etaSeconds: 4,
  });
  await tauri.emit("globals-tick", {
    state: "copying",
    activeJobs: 1,
    queuedJobs: 0,
    pausedJobs: 0,
    failedJobs: 0,
    succeededJobs: 0,
    bytesDone: RUNNING.bytesDone,
    bytesTotal: RUNNING.bytesTotal,
    rateBps: 0,
    etaSeconds: null,
    errors: 0,
  });
  // The activity list: files done, one under way, one waiting.
  const rows = [
    ["IMG_0412.CR3", "done", 1.0],
    ["IMG_0413.CR3", "done", 1.0],
    ["IMG_0414.CR3", "progress", 0.62],
    ["IMG_0415.CR3", "progress", 0.18],
  ] as const;
  await tauri.emit(
    "file-activity-batch",
    rows.map(([name, phase, share], i) => ({
      jobId: RUNNING.id,
      seq: i + 1,
      phase,
      src: `D:/Photos/2026/${name}`,
      dst: `E:/Backup/2026/${name}`,
      bytesDone: Math.round(share * 28 * MIB),
      bytesTotal: 28 * MIB,
      isDir: false,
      message: null,
    })),
  );
  // The Header's throughput sparkline: a minute of samples, a dip in the middle.
  const samples = [380, 402, 415, 398, 351, 220, 184, 240, 330, 401, 418, 412];
  for (const mib of samples) {
    await tauri.emit("job-diag", {
      snapshot: { instant_throughput: mib * MIB, cpu_pct: 18, thermal_throttling: false },
      bottleneck: "dest_io",
      causeEmoji: "💾",
      causeLabel: "Destination disk",
    });
  }
}

for (const theme of ["dark", "light"] as const) {
  test.describe(`the display's surfaces, ${theme}`, () => {
    test.skip(!label, "set DISPLAY_SHOTS=<label> to photograph the display's surfaces");
    test.use({ colorScheme: theme, viewport: { width: 1280, height: 800 } });

    test("a job under way: the ring, the bar, the activity list, the throughput", async ({
      page,
      tauri,
    }) => {
      await page.goto("/");
      await running(page, tauri);
      await page.waitForTimeout(900);
      await shot(page, "main-window", theme);
      await shot(page, "header", theme, "header");
    });

    test("the Totals drawer: thirty days and the kinds", async ({ page, tauri }) => {
      await page.goto("/");
      await tauri.handleValue("history_totals", {
        bytes: Math.round(61.2 * GIB),
        files: 48211,
        jobs: 213,
        errors: 3,
        durationMs: 3 * 60 * 60 * 1000,
        byKind: [
          { kind: "copy", bytes: Math.round(41.5 * GIB), files: 33010, jobs: 150 },
          { kind: "move", bytes: Math.round(14.2 * GIB), files: 11020, jobs: 48 },
          { kind: "verify", bytes: Math.round(5.5 * GIB), files: 4181, jobs: 15 },
        ],
      });
      await tauri.handleValue("history_daily", month());
      await page.getByRole("button", { name: /totals/i }).first().click();
      const drawer = page.getByRole("complementary").filter({ hasText: /totals/i }).first();
      await drawer.waitFor({ state: "visible", timeout: 10_000 });
      await page.waitForTimeout(600);
      await shot(page, "totals", theme);
    });

    test("the Task Center: tasks under way", async ({ page, tauri }) => {
      await page.goto("/");
      const now = Date.now();
      await tauri.handleValue("tasks_list", [
        { id: 1, kind: "scan", label: "Scanning D:/Photos", state: "running", progress: 0.42, detail: "18 220 files", startedAtMs: now - 9000, finishedAtMs: null, error: null },
        { id: 2, kind: "hash", label: "Hashing E:/Backup", state: "running", progress: 0.81, detail: "3.1 GiB", startedAtMs: now - 20000, finishedAtMs: null, error: null },
        { id: 3, kind: "verify", label: "Re-verify 2026", state: "completed", progress: 1, detail: "", startedAtMs: now - 60000, finishedAtMs: now - 5000, error: null },
      ]);
      await page.getByRole("button", { name: /tasks/i }).first().click();
      await page.waitForTimeout(800);
      await shot(page, "tasks", theme);
    });
  });
}
