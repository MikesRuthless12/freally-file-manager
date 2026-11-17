/**
 * Content-aware collisions (FFM-M06), over a copy that already exists:
 * "Overwrite only if content differs" leaves identical files alone and
 * replaces only the one that changed; "Skip if identical, else ask" asks
 * only about the one that changed. A file left alone keeps its old
 * timestamp, so the spec can tell "skipped" from "rewritten the same".
 */

import { mkdirSync, readFileSync, rmSync, statSync, utimesSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type { Page } from "@playwright/test";

import { drop, expect, paths, test } from "./fixtures";
import { ended } from "./tree";

const NAMES = ["a.txt", "b.txt", "c.txt"];
const OLD = new Date("2020-01-02T03:04:05Z").getTime() / 1000;

async function copyWith(page: Page, pickers: { answer(...a: unknown[]): Promise<void> }, src: string, out: string, policy: string) {
  await drop(page, [src]);
  const dialog = page.getByRole("dialog").filter({ hasText: "Transfer dropped items" });
  await expect(dialog).toBeVisible();
  await dialog.getByLabel("If a file already exists:").selectOption(policy);
  await pickers.answer(out);
  await dialog.getByRole("button", { name: "Pick destination" }).click();
  await dialog.getByRole("button", { name: "Start copying" }).click();
  await expect(dialog).toBeHidden();
}

test("collisions by content: identical files left alone, only a changed one replaced or asked about @copy.content-collisions", async ({
  page,
  pickers,
}) => {
  test.setTimeout(90_000);
  const base = paths("content-collisions").dest;
  rmSync(base, { recursive: true, force: true });
  const src = join(base, "Same");
  const out = join(base, "out");
  const old = join(out, "Same");
  mkdirSync(src, { recursive: true });
  mkdirSync(old, { recursive: true });
  for (const name of NAMES) {
    writeFileSync(join(src, name), `the same ${name}\n`);
    writeFileSync(join(old, name), `the same ${name}\n`);
    utimesSync(join(old, name), OLD, OLD);
  }
  const untouched = (name: string) => Math.abs(statSync(join(old, name)).mtimeMs / 1000 - OLD) < 2;

  // Every file identical: nothing is rewritten.
  await copyWith(page, pickers, src, out, "skip-identical-else-overwrite");
  expect((await ended(page, src)).state).toBe("succeeded");
  for (const name of NAMES) expect(untouched(name), `${name} left alone`).toBe(true);

  // One file changed at the destination: only it is replaced.
  writeFileSync(join(old, "b.txt"), "changed since\n");
  utimesSync(join(old, "b.txt"), OLD, OLD);
  await copyWith(page, pickers, src, out, "skip-identical-else-overwrite");
  await expect.poll(() => readFileSync(join(old, "b.txt"), "utf8"), { timeout: 30_000 }).toBe("the same b.txt\n");
  expect(untouched("a.txt") && untouched("c.txt"), "the identical ones left alone").toBe(true);

  // "Skip if identical, else ask": asked about the changed one only.
  writeFileSync(join(old, "c.txt"), "changed again\n");
  await copyWith(page, pickers, src, out, "skip-identical-else-prompt");
  const clash = page.getByRole("alertdialog").filter({ hasText: "file conflicts in" });
  // The dialog's own list of clashing files (its bulk-action menus hold
  // options too, which are not files).
  const rows = clash.locator(".rail-list > li");
  try {
    await expect(clash).toBeVisible({ timeout: 30_000 });
    await expect(clash.getByRole("heading", { level: 2 })).toHaveText("1 file conflicts in c.txt");
    await expect(rows).toHaveCount(1);
    await expect(rows).toContainText("c.txt");
    await clash.locator(".row-actions").getByRole("button", { name: "Skip", exact: true }).click();
    await expect(rows).toContainText("✓");
    await expect.poll(async () => (await ended(page, src)).state, { timeout: 30_000 }).toBe("succeeded");
  } finally {
    // Whatever happened, no question is left open over the window for the
    // specs after this one: anything still pending is skipped.
    const remaining = clash.getByLabel("Apply to all remaining");
    if ((await clash.isVisible()) && (await remaining.isEnabled().catch(() => false))) await remaining.selectOption("skip");
    if (await clash.isVisible()) await clash.getByRole("button", { name: "Close" }).click();
  }
  expect(readFileSync(join(old, "c.txt"), "utf8"), "skipped as answered").toBe("changed again\n");
  expect(untouched("a.txt"), "the identical one left alone").toBe(true);
});
