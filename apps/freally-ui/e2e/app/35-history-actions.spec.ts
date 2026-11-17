/**
 * What a History row does to a job already run: Undo (from the row, and
 * Ctrl+Z for the newest), and Re-run. Each test makes its own small tree
 * and its own job, so it never changes what another spec reads.
 *
 * ⛔ Undo is driven on a move only: undoing a move moves the files back,
 * while undoing a copy sends the copies to the machine's own Recycle Bin
 * (`trash_delete`'s Live-To-Do row).
 */

import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type { Page } from "@playwright/test";

import { drop, expect, paths, test } from "./fixtures";
import { census, ended } from "./tree";

/** A small tree of its own: `files` names and sizes, a seeded pattern each. */
function seed(root: string, files: Record<string, number>) {
  rmSync(root, { recursive: true, force: true });
  let n = 1;
  for (const [rel, size] of Object.entries(files)) {
    const path = join(root, rel);
    mkdirSync(join(path, ".."), { recursive: true });
    const buf = Buffer.alloc(size);
    for (let i = 0; i < size; i += 1) buf[i] = (i * 31 + n * 17) & 0xff;
    writeFileSync(path, buf);
    n += 1;
  }
}

/** Drop `src` on the window and run it as `verb` into `dest`, to its end. */
async function transfer(page: Page, pickers: { answer(...a: unknown[]): Promise<void> }, src: string, dest: string, verb: "Copy" | "Move") {
  mkdirSync(dest, { recursive: true });
  await drop(page, [src]);
  const dialog = page.getByRole("dialog").filter({ hasText: "Transfer dropped items" });
  await expect(dialog).toBeVisible();
  await dialog.getByRole("radio", { name: verb }).check();
  await pickers.answer(dest);
  await dialog.getByRole("button", { name: "Pick destination" }).click();
  await dialog.getByRole("button", { name: verb === "Copy" ? "Start copying" : "Start moving" }).click();
  await expect(dialog).toBeHidden();
  const job = await ended(page, src);
  expect(job.state, job.lastError ?? "").toBe("succeeded");
}

async function historyRow(page: Page, name: string, kind: "Copy" | "Move") {
  await page.locator("footer").getByRole("button", { name: "History" }).click();
  const drawer = page.getByRole("complementary", { name: "History" });
  await expect(drawer).toBeVisible();
  const row = drawer
    .getByRole("row")
    .filter({ hasText: name })
    .filter({ has: page.getByRole("cell", { name: kind, exact: true }) })
    .first();
  await expect(row).toBeVisible();
  return row;
}

test("history: Undo of a move puts every file back, Ctrl+Z first offering the newest job @history.undo", async ({
  page,
  pickers,
}) => {
  const base = paths("undo").dest;
  const src = join(base, "UndoMe");
  seed(src, { "a.txt": 1_024, "b.bin": 8_192, "deep/c.txt": 512 });
  const before = census(src);
  const out = join(base, "out");
  await transfer(page, pickers, src, out, "Move");
  expect(census(join(out, "UndoMe"))).toEqual(before);

  // Ctrl+Z, on the window itself: the preview of the newest job, this move.
  await page.locator("main, body").first().click({ position: { x: 5, y: 5 } }).catch(() => {});
  await page.keyboard.press("Control+z");
  let preview = page.getByRole("dialog").filter({ hasText: /Undo move/ });
  await expect(preview).toBeVisible();
  await expect(preview).toContainText("3 of 3 item(s) can be undone");
  await preview.getByRole("button", { name: "Cancel" }).click();
  await expect(preview).toBeHidden();
  expect(census(join(out, "UndoMe")), "Cancel touches nothing").toEqual(before);

  // From the row: the same preview, and Undo puts every file back.
  const row = await historyRow(page, "UndoMe", "Move");
  await row.getByRole("button", { name: "Undo", exact: true }).click();
  preview = page.getByRole("dialog").filter({ hasText: /Undo move/ });
  await expect(preview).toBeVisible();
  await preview.getByRole("button", { name: "Undo 3 item(s)" }).click();
  await expect(page.locator(".toast").filter({ hasText: "Undo finished: 3 done, 0 skipped, 0 failed" })).toBeVisible();
  await expect.poll(() => census(src).size).toBe(3);
  expect(census(src)).toEqual(before);
  expect(census(join(out, "UndoMe")).size, "nothing is left where it was moved").toBe(0);
});

test("history: Re-run of a copy copies its source again, whole @history.rerun", async ({ page, pickers }) => {
  const base = paths("rerun").dest;
  const src = join(base, "RerunMe");
  seed(src, { "x.bin": 4_096, "sub/y.bin": 2_048 });
  const out = join(base, "out");
  await transfer(page, pickers, src, out, "Copy");
  const landed = join(out, "RerunMe");
  expect(census(landed)).toEqual(census(src));

  // The copy taken away: Re-run brings it back, byte for byte.
  rmSync(landed, { recursive: true, force: true });
  const row = await historyRow(page, "RerunMe", "Copy");
  await row.getByRole("button", { name: "Re-run", exact: true }).click();
  await expect(page.locator(".toast").filter({ hasText: "Re-run queued" })).toBeVisible();
  await expect.poll(() => census(landed).size, { timeout: 30_000 }).toBe(2);
  expect(census(landed)).toEqual(census(src));
});
