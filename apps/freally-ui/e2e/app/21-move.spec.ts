/** Move: a dropped folder arrives whole and leaves its source. */

import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { drop, expect, paths, test } from "./fixtures";
import { census, ended } from "./tree";

test("move: a dropped folder lands whole and its source is gone @copy.move", async ({ page, pickers }) => {
  const { moveMe, dest } = paths("move");
  const before = census(moveMe);
  expect(before.size).toBe(6);
  await drop(page, [moveMe]);
  const dialog = page.getByRole("dialog").filter({ hasText: "Transfer dropped items" });
  await expect(dialog).toBeVisible();
  await dialog.getByRole("radio", { name: "Move" }).check();
  await pickers.answer(dest);
  await dialog.getByRole("button", { name: "Pick destination" }).click();
  await dialog.getByRole("button", { name: "Start moving" }).click();
  await expect(dialog).toBeHidden();

  const job = await ended(page, moveMe);
  expect(job.state, job.lastError ?? "").toBe("succeeded");
  expect(census(join(dest, "MoveMe"))).toEqual(before);
  expect(existsSync(moveMe) ? census(moveMe).size : 0, "nothing is left at the source").toBe(0);
});

test("move: a folder moved into one already there merges; a clash skipped keeps its source, never deleted @copy.move-merge", async ({
  page,
  pickers,
}) => {
  const base = paths("move-merge").dest;
  rmSync(base, { recursive: true, force: true });
  const src = join(base, "Merge");
  const out = join(base, "out");
  mkdirSync(join(src, "sub"), { recursive: true });
  mkdirSync(join(src, "fresh"), { recursive: true });
  mkdirSync(join(out, "Merge", "sub"), { recursive: true });
  writeFileSync(join(src, "a.txt"), "new a\n");
  writeFileSync(join(src, "sub", "b.txt"), "new b\n");
  writeFileSync(join(src, "fresh", "c.txt"), "new c\n");
  writeFileSync(join(out, "Merge", "sub", "b.txt"), "old b\n");

  await drop(page, [src]);
  const dialog = page.getByRole("dialog").filter({ hasText: "Transfer dropped items" });
  await expect(dialog).toBeVisible();
  await dialog.getByRole("radio", { name: "Move" }).check();
  await dialog.getByLabel("If a file already exists:").selectOption("skip");
  await pickers.answer(out);
  await dialog.getByRole("button", { name: "Pick destination" }).click();
  await dialog.getByRole("button", { name: "Start moving" }).click();
  await expect(dialog).toBeHidden();

  const job = await ended(page, src);
  expect(job.state, job.lastError ?? "").toBe("succeeded");
  // The free file moved; the clash was skipped, so its source stays (found
  // 2026-11-18: a move that could not be one rename deleted every source,
  // the skipped ones too, and a folder already there failed the move).
  expect(readFileSync(join(out, "Merge", "a.txt"), "utf8")).toBe("new a\n");
  expect(existsSync(join(src, "a.txt"))).toBe(false);
  expect(readFileSync(join(out, "Merge", "sub", "b.txt"), "utf8")).toBe("old b\n");
  expect(readFileSync(join(src, "sub", "b.txt"), "utf8"), "the skipped file's only new copy").toBe("new b\n");
  // A merge leaves the source folders it emptied, and says so (the owner's
  // choice, 2026-12-07: Apple's US 8,694,550 claims a merge that deletes
  // them). The missing folder was made at the destination, never moved whole.
  expect(readFileSync(join(out, "Merge", "fresh", "c.txt"), "utf8")).toBe("new c\n");
  expect(readdirSync(join(src, "fresh")), "the emptied folder is left, empty").toEqual([]);
  await expect(
    page.locator(".toast").filter({ hasText: "Emptied source folders left in place: 1, in" }).last(),
  ).toBeVisible();
});

test("copy: one file dropped onto a folder that has it is asked about, never replaced unasked @copy.single-clash", async ({
  page,
  pickers,
}) => {
  const base = paths("single-clash").dest;
  rmSync(base, { recursive: true, force: true });
  const src = join(base, "note.txt");
  const out = join(base, "out");
  mkdirSync(out, { recursive: true });
  writeFileSync(src, "new note\n");
  writeFileSync(join(out, "note.txt"), "old note\n");

  await drop(page, [src]);
  const dialog = page.getByRole("dialog").filter({ hasText: "Transfer dropped items" });
  await expect(dialog).toBeVisible();
  await dialog.getByLabel("If a file already exists:").selectOption("keep-both");
  await pickers.answer(out);
  await dialog.getByRole("button", { name: "Pick destination" }).click();
  await dialog.getByRole("button", { name: "Start copying" }).click();
  await expect(dialog).toBeHidden();

  expect((await ended(page, src)).state).toBe("succeeded");
  expect(readFileSync(join(out, "note.txt"), "utf8"), "the file already there is kept").toBe("old note\n");
  expect(readFileSync(join(out, "note_2.txt"), "utf8"), "the new one beside it").toBe("new note\n");
});
