/**
 * The History drawer over the run's own jobs (the copy and the move before
 * it): its rows, its filters and search, a job's details, the CSV export,
 * the certificate, and a verify-only re-audit of a job just copied.
 */

import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

import type { Page } from "@playwright/test";

import { expect, invoke, paths, test } from "./fixtures";

async function openHistory(page: Page) {
  await page.locator("footer").getByRole("button", { name: "History" }).click();
  const drawer = page.getByRole("complementary", { name: "History" });
  await expect(drawer).toBeVisible();
  return drawer;
}

/**
 * The golden path's copy: the row of kind Copy whose destination is the
 * copy spec's. Its kind as well as its path: the checksums the job menu
 * writes into that copy are a history row of their own (kind Checksum,
 * source `dest/copy/Photos`), newer, so first.
 */
const copyRow = (drawer: ReturnType<Page["getByRole"]>) =>
  drawer
    .getByRole("row")
    .filter({ hasText: /dest[\\/]copy/ })
    .filter({ has: drawer.page().getByRole("cell", { name: "Copy", exact: true }) })
    .first();

test("history: every job of the run is a row, newest first, its numbers right @history.list", async ({ page }) => {
  const drawer = await openHistory(page);
  await expect(copyRow(drawer)).toBeVisible();
  await expect(drawer.getByRole("row").filter({ hasText: "MoveMe" }).first()).toBeVisible();
  // The copy's row: 24 files, succeeded.
  const row = copyRow(drawer);
  await expect(row).toContainText("24");
  await expect(row).toContainText(/Succeeded/i);
});

test("history: the kind and status filters and the search narrow the rows @history.search", async ({ page }) => {
  const drawer = await openHistory(page);
  const kind = drawer.locator("select").first();
  const status = drawer.locator("select").nth(1);
  await kind.selectOption("move");
  await expect(drawer.getByRole("row").filter({ hasText: "MoveMe" }).first()).toBeVisible();
  await expect(copyRow(drawer)).toBeHidden();
  await kind.selectOption("copy");
  await expect(copyRow(drawer)).toBeVisible();
  await status.selectOption("failed");
  await expect(copyRow(drawer)).toBeHidden();
  for (const s of ["running", "cancelled", "succeeded", ""]) await status.selectOption(s);
  await kind.selectOption("");
  const search = drawer.getByPlaceholder("/path");
  await search.fill("MoveMe");
  await search.press("Enter");
  await expect(copyRow(drawer)).toBeHidden();
  await search.fill("");
  await drawer.getByRole("button", { name: "Refresh" }).click();
  await expect(copyRow(drawer)).toBeVisible();
});

test("history: a job's details list every file it copied @history.details", async ({ page }) => {
  const drawer = await openHistory(page);
  await copyRow(drawer).getByRole("button", { name: "Details" }).click();
  const details = page.getByRole("complementary", { name: "Job details" });
  await expect(details).toBeVisible();
  await expect(details).toContainText("IMG_0400.CR3");
  await expect(details).toContainText("日本語メモ.txt");
  await details.getByRole("button", { name: "Close" }).first().click();
  await expect(details).toBeHidden();
});

test("history: Export CSV writes every row to the file picked @history.export", async ({ page, pickers }) => {
  const file = join(paths("history").dest, "history.csv");
  const drawer = await openHistory(page);
  await pickers.answer(file);
  await drawer.getByRole("button", { name: "Export CSV" }).click();
  await expect(page.locator(".toast").filter({ hasText: "History exported" })).toBeVisible();
  await expect.poll(() => existsSync(file)).toBe(true);
  const csv = readFileSync(file, "utf8");
  expect(csv).toContain("Photos");
  expect(csv).toContain("MoveMe");
});

test("history: a copy's certificate is written where it was asked @history.certificate", async ({ page, pickers }) => {
  const file = join(paths("history").dest, "certificate.html");
  const drawer = await openHistory(page);
  // The file, then "Sign it?": no, unsigned (the app's own dialog, answered).
  await pickers.answer(file, false);
  await copyRow(drawer).getByRole("button", { name: "Certificate" }).click();
  await expect.poll(() => existsSync(file), { timeout: 15_000 }).toBe(true);
  expect(readFileSync(file, "utf8")).toContain("IMG_0400.CR3");
});

test("history: Re-verify of a job just copied finds no drift @history.reverify", async ({ page }) => {
  const drawer = await openHistory(page);
  await copyRow(drawer).getByRole("button", { name: "Re-verify" }).click();
  const result = page.getByRole("dialog").filter({ hasText: /drift|trees match/i });
  await expect(result).toBeVisible({ timeout: 30_000 });
  await expect(result.getByRole("heading")).toHaveText("No drift — the trees match");
  await result.getByRole("button", { name: "Close" }).click();
});

test("history: a snapshot is offered to mount only where the build can mount; this build says it cannot, and offers none @history.mount", async ({
  page,
}) => {
  // The shipped build has no mount backend (WinFsp / FUSE are not compiled
  // in). It used to offer Mount anyway and say "mounted" while nothing
  // appeared on disk (found by the RC wiring check, 2026-11-18).
  const backend = await invoke<string>(page, "mount_backend_name");
  const drawer = await openHistory(page);
  const row = copyRow(drawer);
  await expect(row.getByRole("button", { name: "Re-verify" })).toBeVisible();
  if (backend === "noop") {
    await expect(row.getByRole("button", { name: "Mount snapshot" })).toHaveCount(0);
  } else {
    await expect(row.getByRole("button", { name: "Mount snapshot" })).toBeVisible();
    expect(await invoke<unknown[]>(page, "list_mounts")).toEqual([]);
  }
});
