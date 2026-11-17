/**
 * The golden path: a folder dropped on the window, a destination picked,
 * Copy, and every byte where it should be. The drop is the app's own
 * `drop-received` event and the destination the folder picker's answer
 * (`fixtures.ts`); the drag from Explorer and the picker itself are
 * `Live-To-Do-List.md` rows.
 */

import { join } from "node:path";

import { drop, expect, paths, test } from "./fixtures";
import { census, ended, folders } from "./tree";

test("copy: a dropped folder lands whole, byte for byte, its job and its rows shown @copy.drop", async ({
  page,
  pickers,
}) => {
  const { photos, dest } = paths("copy");
  await drop(page, [photos]);
  const dialog = page.getByRole("dialog").filter({ hasText: "Transfer dropped items" });
  await expect(dialog).toBeVisible();
  await expect(dialog.getByText(/1 item\(s\) ready to transfer/)).toBeVisible();
  // Copy is the default; the start waits for a destination.
  await expect(dialog.getByRole("radio", { name: "Copy" })).toBeChecked();
  const start = dialog.getByRole("button", { name: "Start copying" });
  await expect(start).toBeDisabled();

  await pickers.answer(dest);
  await dialog.getByRole("button", { name: "Pick destination" }).click();
  await expect(dialog.getByText(dest, { exact: true })).toBeVisible();
  await start.click();
  await expect(dialog).toBeHidden();

  const job = await ended(page, photos);
  expect(job.state, job.lastError ?? "").toBe("succeeded");

  // Every byte, every folder (the empty one too), nothing else.
  const landed = join(dest, "Photos");
  expect(census(landed)).toEqual(census(photos));
  expect(folders(landed)).toEqual(folders(photos));

  // The window says so: the job's row, its ring whole, the activity's rows.
  const row = page.locator(".job-row, [role=row]").filter({ hasText: "Photos" }).first();
  await expect(row).toBeVisible();
  await expect(page.getByRole("list").filter({ hasText: "IMG_0400.CR3" }).first()).toBeVisible();
});
