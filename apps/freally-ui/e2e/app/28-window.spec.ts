/**
 * The main window, TeraCopy's way (owner, 2026-11-17): the history column
 * (the queue's jobs as cards, the past jobs; open, restart, remove one),
 * the job pane's tabs (File list of a past job, Target, Options, Status,
 * Log), the compact view, and one job at a time.
 *
 * Its own small jobs only: the history the later specs read (the copy and
 * the move) is left as it is.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type { Page } from "@playwright/test";

import { bigFolder } from "./big";
import { ENV, expect, invoke, paths, test } from "./fixtures";
import { ended, jobs } from "./tree";

type Row = { rowId: number; srcRoot: string; dstRoot: string; status: string };

function smallTree(name: string): string {
  const dir = join(ENV.trees, name);
  mkdirSync(dir, { recursive: true });
  for (let i = 0; i < 6; i++) writeFileSync(join(dir, `n${i}.txt`), `window ${name} ${i}`);
  return dir;
}

const card = (page: Page, src: string) =>
  page.getByTestId("history-card").filter({ has: page.locator(`[title="${src.replace(/"/g, '\\"')}"]`) });

test("window: a finished job is a card in the history column; opened, its files show in the pane @window.history-rail", async ({ page }) => {
  const src = smallTree("WindowCard");
  const { dest } = paths("window-card");
  await invoke(page, "start_copy", { sources: [src], destination: dest });
  expect((await ended(page, src)).state).toBe("succeeded");
  const mine = card(page, src);
  await expect(mine).toBeVisible({ timeout: 15_000 });
  await mine.getByRole("button").first().click();
  const pane = page.getByTestId("job-pane");
  await expect(pane).toContainText(src);
  await expect(page.getByTestId("history-files")).toContainText("n0.txt");
  await expect(page.getByTestId("history-files").getByRole("button", { name: /^Copied/ })).toContainText("6");
});

test("window: a past job restarts from its card, and each card is removed on its own @window.history-actions", async ({ page }) => {
  const src = smallTree("WindowRestart");
  const { dest } = paths("window-restart");
  await invoke(page, "start_copy", { sources: [src], destination: dest });
  await ended(page, src);
  const before = (await jobs(page)).filter((j) => j.src === src).length;
  const mine = card(page, src);
  await expect(mine.first()).toBeVisible({ timeout: 15_000 });
  await mine.first().hover();
  await mine.first().getByRole("button", { name: "Re-run" }).click();
  await expect.poll(async () => (await jobs(page)).filter((j) => j.src === src).length, { timeout: 15_000 }).toBeGreaterThan(before);
  await ended(page, src);
  // Both runs are cards now; remove them one at a time.
  await expect.poll(() => mine.count(), { timeout: 15_000 }).toBeGreaterThanOrEqual(2);
  const count = await mine.count();
  await mine.first().hover();
  await mine.first().getByRole("button", { name: "Remove from history" }).click();
  await expect.poll(() => mine.count()).toBe(count - 1);
  const rows = await invoke<Row[]>(page, "history_search", { filter: { text: "WindowRestart", limit: 50 } });
  expect(rows.length).toBe(count - 1);
  expect(await invoke(page, "history_delete", { rowId: rows[0].rowId })).toBe(true);
  expect(await invoke(page, "history_delete", { rowId: rows[0].rowId }), "already gone").toBe(false);
});

test("window: the Target tab lists this PC's drives and the open folders, and keeps a favorite @window.target", async ({ page }) => {
  await page.getByTestId("rail-new-job").click();
  await page.getByRole("tab", { name: "Target", exact: true }).click();
  const tab = page.getByTestId("target-tab");
  const drives = await invoke<{ root: string; freeBytes: number; totalBytes: number }[]>(page, "list_drives");
  expect(drives.length).toBeGreaterThan(0);
  for (const d of drives) expect(d.totalBytes).toBeGreaterThanOrEqual(d.freeBytes);
  await expect(tab.getByRole("meter").first()).toBeVisible();
  expect(Array.isArray(await invoke<string[]>(page, "open_folders"))).toBe(true);

  const { dest } = paths("window-target");
  await tab.getByTestId("target-path").fill(dest);
  await expect(tab).toContainText("free");
  const star = tab.getByTestId("target-star");
  await expect(star).toHaveAttribute("aria-pressed", "false");
  await star.click();
  await expect(star).toHaveAttribute("aria-pressed", "true");
  const favs = await invoke<{ path: string }[]>(page, "favorites_list");
  expect(favs.some((f) => f.path === dest)).toBe(true);
  await star.click();
  await expect(star).toHaveAttribute("aria-pressed", "false");
  expect((await invoke<{ path: string }[]>(page, "favorites_list")).some((f) => f.path === dest)).toBe(false);
  // A drive picked becomes the target.
  await tab.getByRole("button", { name: new RegExp(drives[0].root.replace(/\\/g, "\\\\")) }).first().click();
  await expect(tab.getByTestId("target-path")).toHaveValue(drives[0].root);
  await tab.getByTestId("target-path").fill("");
});

test("window: the Options tab saves its choices as the default and resets them @window.options", async ({ page }) => {
  type S = { transfer: { preserveTimestamps: boolean; verify: string } };
  const before = await invoke<S>(page, "get_settings");
  try {
    await page.getByTestId("rail-new-job").click();
    await page.getByRole("tab", { name: "Options", exact: true }).click();
    const tab = page.getByTestId("options-tab");
    const save = tab.getByTestId("opt-save-default");
    await expect(save).toBeDisabled();
    await tab.getByTestId("opt-times").setChecked(!before.transfer.preserveTimestamps);
    await tab.getByTestId("opt-verify").selectOption("blake3");
    await expect(save).toBeEnabled();
    await save.click();
    await expect.poll(async () => (await invoke<S>(page, "get_settings")).transfer.verify).toBe("blake3");
    expect((await invoke<S>(page, "get_settings")).transfer.preserveTimestamps).toBe(!before.transfer.preserveTimestamps);
    await tab.getByTestId("opt-reset-default").click();
    const defaults = await invoke<S>(page, "default_settings");
    await expect(tab.getByTestId("opt-verify")).toHaveValue(defaults.transfer.verify);
    await expect(tab.getByTestId("opt-times")).toBeChecked({ checked: defaults.transfer.preserveTimestamps });
    // Every collision rule a job can carry.
    for (const rule of ["skip", "overwrite", "overwrite-if-newer", "keep-both", "skip-identical-else-prompt", "prompt"])
      await tab.getByTestId("opt-collision").selectOption(rule);
  } finally {
    const now = await invoke<Record<string, unknown>>(page, "get_settings");
    await invoke(page, "update_settings", { dto: { ...now, transfer: before.transfer } });
  }
});

test("window: the Status and Log tabs show a past job in figures and its failures @window.status-log", async ({ page }) => {
  const src = smallTree("WindowStatus");
  const { dest } = paths("window-status");
  await invoke(page, "start_copy", { sources: [src], destination: dest });
  await ended(page, src);
  const mine = card(page, src);
  await expect(mine).toBeVisible({ timeout: 15_000 });
  await mine.getByRole("button").first().click();
  await page.getByRole("tab", { name: "Status", exact: true }).click();
  await expect(page.getByTestId("status-tab")).toContainText("Done");
  await expect(page.getByTestId("status-tab")).toContainText("6");
  await page.getByRole("tab", { name: "Log", exact: true }).click();
  await expect(page.getByTestId("log-tab")).toContainText("Nothing went wrong.");
  // The tabs move with the arrow keys.
  await page.getByRole("tab", { name: "Log", exact: true }).press("ArrowRight");
  await expect(page.getByRole("tab", { name: "File list", exact: true })).toHaveAttribute("aria-selected", "true");
});

test("window: the compact view shows the job and at most four files in flight; Expand brings the window back @window.compact", async ({ page }) => {
  const src = bigFolder(ENV.trees, "WindowCompact");
  const { dest } = paths("window-compact");
  await page.getByTestId("header-compact").click();
  const compact = page.getByTestId("compact-view");
  await expect(compact).toBeVisible();
  await invoke(page, "start_copy", { sources: [src], destination: dest });
  await expect(compact).toContainText("WindowCompact", { timeout: 15_000 });
  const rings = compact.getByRole("listitem");
  await expect.poll(() => rings.count(), { timeout: 15_000 }).toBeGreaterThan(0);
  expect(await rings.count()).toBeLessThanOrEqual(4);
  await ended(page, src, 120_000);
  await compact.getByTestId("compact-expand").click();
  await expect(page.getByTestId("job-pane")).toBeVisible();
  await expect(page.getByTestId("header-rail")).toHaveAttribute("aria-pressed", "true");
  await page.getByTestId("header-rail").click();
  await expect(page.getByTestId("history-rail")).toBeHidden();
  await page.getByTestId("header-rail").click();
  await expect(page.getByTestId("history-rail")).toBeVisible();
});

test("window: one job at a time; the next waits, queued, and starts when the first ends @window.jobs-at-once", async ({ page }) => {
  type G = { general: { jobsAtOnce: number } };
  expect((await invoke<G>(page, "get_settings")).general.jobsAtOnce, "one at a time by default").toBe(1);
  const first = bigFolder(ENV.trees, "WindowFirst");
  const second = smallTree("WindowSecond");
  const { dest } = paths("window-once");
  await invoke(page, "start_copy", { sources: [first], destination: dest });
  await invoke(page, "start_copy", { sources: [second], destination: dest });
  // While the first runs, the second waits.
  await expect
    .poll(async () => (await jobs(page)).find((j) => j.src === second)?.state, { timeout: 10_000 })
    .toBe("pending");
  expect((await jobs(page)).find((j) => j.src === first)?.state).toBe("running");
  expect((await ended(page, first, 120_000)).state).toBe("succeeded");
  expect((await ended(page, second, 60_000)).state).toBe("succeeded");
});
