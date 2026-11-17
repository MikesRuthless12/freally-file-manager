/**
 * The footer's tools over the run's own trees and jobs: Totals, the Hash
 * inspector, the standalone Re-verify, Salvage and the Task Center. The
 * pickers each opens are answered (`fixtures.ts`); the pickers themselves
 * are `Live-To-Do-List.md` rows.
 */

import { createHash } from "node:crypto";
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { expect, paths, test } from "./fixtures";
import { census } from "./tree";

const footer = (page: import("@playwright/test").Page) => page.locator("footer");

test("totals: the run's jobs counted, the 30 days and the kinds drawn @footer.totals", async ({ page }) => {
  await footer(page).getByRole("button", { name: "Totals" }).click();
  const drawer = page.getByRole("complementary", { name: "Totals" });
  await expect(drawer).toBeVisible();
  // The copy (24 files) and the move (6), at least: other specs may add more.
  const files = drawer.locator(".card, [class*=card]").filter({ hasText: "Files" }).first();
  await expect(files).toBeVisible();
  const count = Number((await files.innerText()).replace(/[^\d]/g, ""));
  expect(count).toBeGreaterThanOrEqual(30);
  // The fleet display: the 30 days lit, today's bar standing; the kinds.
  const days = drawer.getByTestId("totals-chart");
  await expect(days).toBeVisible();
  await expect(days.locator("rect, path").first()).toBeVisible();
  const kinds = drawer.getByTestId("totals-kinds");
  await expect(kinds).toContainText("Copy");
  await expect(kinds).toContainText("Move");
  await drawer.getByRole("button", { name: "Close" }).click();
  await expect(drawer).toBeHidden();
});

test("hash inspector: a file's digest, matched against the same file's @footer.hash", async ({ page, pickers }) => {
  const file = join(paths("hash").photos, "readme.txt");
  await footer(page).getByRole("button", { name: "Hash inspector" }).click();
  const dialog = page.getByRole("dialog").filter({ hasText: "Hash inspector" });
  await expect(dialog).toBeVisible();
  const run = dialog.getByRole("button", { name: "Hash", exact: true });
  await expect(run, "nothing to hash before a file is picked").toBeDisabled();
  await pickers.answer([file]);
  await dialog.getByRole("button", { name: "Add files…" }).click();
  await expect(run).toBeEnabled();
  const algo = dialog.locator("select").first();
  const options = await algo.locator("option").evaluateAll((os) => os.map((o) => (o as HTMLOptionElement).value));
  expect(options.length).toBeGreaterThan(1);
  if (options.includes("sha256")) await algo.selectOption("sha256");
  await run.click();
  await expect(dialog).toContainText("readme.txt", { timeout: 20_000 });
  const sha = createHash("sha256").update(readFileSync(file)).digest("hex");
  if (options.includes("sha256")) await expect(dialog).toContainText(sha, { timeout: 20_000 });
  // The digest pasted back matches.
  const compare = dialog.getByPlaceholder(/Paste a digest/);
  await compare.fill("not-a-digest");
  await expect(dialog).toContainText("That does not look like a digest.");
  await compare.fill(sha);
  await expect(dialog).not.toContainText("That does not look like a digest.");
  if (options.includes("sha256")) {
    await expect(dialog.locator(".hash-verdict")).toHaveText("Identical");
    // One character off: the same file no longer matches it.
    await compare.fill(`${sha.slice(0, -1)}${sha.endsWith("0") ? "1" : "0"}`);
    await expect(dialog.locator(".hash-verdict")).toHaveText("Different");
  }
  await compare.fill("");
  await dialog.getByRole("button", { name: "Clear" }).click();
  await expect(dialog).toContainText("Pick files or folders, then hash them.");

  // Two files: a copy of it is identical, another file differs (FFM-M09).
  const copy = join(paths("copy").dest, "Photos", "readme.txt");
  const other = join(paths("hash").photos, "2026", "Edits", "日本語メモ.txt");
  for (const [pair, verdict] of [
    [[file, copy], "The two files are identical"],
    [[file, other], "The two files differ"],
  ] as const) {
    await pickers.answer([...pair]);
    await dialog.getByRole("button", { name: "Add files…" }).click();
    await run.click();
    await expect(dialog.locator(".pair-verdict")).toHaveText(verdict, { timeout: 20_000 });
    await dialog.getByRole("button", { name: "Clear" }).click();
  }
  // A folder: one row per file under it.
  const folder = join(paths("hash").photos, "2026", "Edits");
  await pickers.answer([folder]);
  await dialog.getByRole("button", { name: "Add folders…" }).click();
  await run.click();
  await expect(dialog.getByRole("listitem")).toHaveCount(readdirSync(folder).length, { timeout: 20_000 });
  await dialog.getByRole("button", { name: "Clear" }).click();
  await expect(dialog).toContainText("Pick files or folders, then hash them.");
  await dialog.getByRole("button", { name: "Close" }).click();
  await expect(dialog).toBeHidden();
});

test("re-verify: the copied tree against its source, no drift @footer.reaudit", async ({ page, pickers }) => {
  const { photos } = paths("reaudit");
  await pickers.answer(photos, join(paths("copy").dest, "Photos"));
  await footer(page).getByRole("button", { name: "Verify-only re-audit" }).click();
  const result = page.getByRole("dialog").filter({ hasText: /drift|trees match/i });
  await expect(result).toBeVisible({ timeout: 30_000 });
  await expect(result.getByRole("heading")).toHaveText("No drift — the trees match");
  await expect(result).toContainText(/24 match, 0 differ, 0 missing, 0 extra/);
  await result.getByRole("button", { name: "Close" }).click();
});

test("re-verify: drift named file by file, the destination untouched @footer.reaudit-drift", async ({ page, pickers }) => {
  const base = paths("reaudit-drift").dest;
  rmSync(base, { recursive: true, force: true });
  const src = join(base, "src");
  const dst = join(base, "dst");
  mkdirSync(src, { recursive: true });
  for (const [name, body] of [
    ["same.txt", "unchanged\n"],
    ["edited.txt", "abcdefghij\n"],
    ["truncated.txt", "a longer body that will be cut\n"],
    ["deleted.txt", "gone from the copy\n"],
  ])
    writeFileSync(join(src, name), body);
  cpSync(src, dst, { recursive: true });
  writeFileSync(join(dst, "edited.txt"), "abcdefghiX\n"); // same length, other bytes
  writeFileSync(join(dst, "truncated.txt"), "a longer");
  rmSync(join(dst, "deleted.txt"));
  writeFileSync(join(dst, "stray.txt"), "only here\n");
  const before = census(dst);

  await pickers.answer(src, dst);
  await footer(page).getByRole("button", { name: "Verify-only re-audit" }).click();
  const result = page.getByRole("dialog").filter({ hasText: /drift|trees match/i });
  await expect(result).toBeVisible({ timeout: 30_000 });
  await expect(result.getByRole("heading")).toHaveText("Drift detected");
  await expect(result).toContainText(/1 match, 2 differ, 1 missing, 1 extra, 0 unreadable/);
  const row = (name: string) => result.getByRole("listitem").filter({ hasText: name });
  await expect(row("edited.txt")).toContainText("Differs");
  await expect(row("truncated.txt")).toContainText("Differs");
  await expect(row("deleted.txt")).toContainText("Missing at destination");
  await expect(row("stray.txt")).toContainText("Only at destination");
  await result.getByRole("button", { name: "Close" }).click();
  expect(census(dst), "re-verify writes nothing").toEqual(before);
});

test("salvage: a readable file salvaged whole, no gaps @footer.salvage", async ({ page, pickers }) => {
  const src = join(paths("salvage").photos, "2026", "IMG_0401.CR3");
  const out = join(paths("salvage").dest, "IMG_0401.CR3");
  await pickers.answer(src, out);
  await footer(page).getByRole("button", { name: "Salvage from damaged media" }).click();
  await expect(page.locator(".toast").filter({ hasText: /Salvage complete/ })).toBeVisible({ timeout: 30_000 });
  await expect.poll(() => existsSync(out)).toBe(true);
  expect(readFileSync(out).equals(readFileSync(src))).toBe(true);
});

test("tasks: the Task Center opens, says what runs, and closes @footer.tasks", async ({ page }) => {
  await footer(page).getByRole("button", { name: "Tasks" }).click();
  const drawer = page.getByRole("complementary", { name: "Tasks" });
  await expect(drawer).toBeVisible();
  await expect(drawer.getByRole("heading", { name: "Tasks" })).toBeVisible();
  await drawer.getByRole("button", { name: /close/i }).click();
  await expect(drawer).toBeHidden();
});
