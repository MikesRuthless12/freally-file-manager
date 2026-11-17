/** Move: a dropped folder arrives whole and leaves its source. */

import { existsSync } from "node:fs";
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
