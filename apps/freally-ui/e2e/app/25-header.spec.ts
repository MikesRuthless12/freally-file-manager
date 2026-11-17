/**
 * The header's ways in and its queue controls: Add files, Add folders and
 * Import list (each through its picker's answer), and Pause all, Resume
 * all and Cancel all on a job that is running.
 */

import { writeFileSync } from "node:fs";
import { join } from "node:path";

import { drop, expect, invoke, paths, test } from "./fixtures";
import { census, ended, jobs } from "./tree";

const header = (page: import("@playwright/test").Page) => page.locator("header").first();
const staging = (page: import("@playwright/test").Page) =>
  page.getByRole("dialog").filter({ hasText: "Transfer dropped items" });

test("add files and add folders: what was picked is staged, and Cancel stages nothing @header.add", async ({
  page,
  pickers,
}) => {
  const { photos } = paths("add");
  await pickers.answer([join(photos, "readme.txt"), join(photos, "2026", "IMG_0400.CR3")]);
  await header(page).getByRole("button", { name: "Add files" }).click();
  await expect(staging(page)).toBeVisible();
  await expect(staging(page).getByText(/2 item\(s\) ready to transfer/)).toBeVisible();
  await staging(page).getByRole("button", { name: "Cancel" }).click();
  await expect(staging(page)).toBeHidden();

  await pickers.answer([join(photos, "2026"), join(photos, "Empty")]);
  await header(page).getByRole("button", { name: "Add folders" }).click();
  await expect(staging(page).getByText(/2 item\(s\) ready to transfer/)).toBeVisible();
  await staging(page).getByRole("button", { name: "Cancel" }).click();
  await expect(staging(page)).toBeHidden();

  // A picker cancelled stages nothing.
  await pickers.answer(null);
  await header(page).getByRole("button", { name: "Add files" }).click();
  await expect(staging(page)).toBeHidden();
});

test("import list: a TXT list's files copied, keeping their folders, a missing one said @header.import-list", async ({
  page,
  pickers,
}) => {
  const { photos, dest } = paths("import-list");
  const list = join(paths("import-list").dest, "..", "list.txt");
  const wanted = ["2026/IMG_0402.CR3", "2026/Edits/edit-1.tif", "readme.txt"];
  writeFileSync(list, [...wanted.map((w) => join(photos, w)), join(photos, "gone.txt")].join("\r\n"));
  await pickers.answer(list);
  await header(page).getByRole("button", { name: "Import file list" }).click();
  const modal = page.getByRole("dialog").filter({ hasText: "Import file list" });
  await expect(modal).toBeVisible();
  await expect(modal).toContainText("3 file(s) found, 1 missing");
  await expect(modal).toContainText("1 listed path(s) no longer exist");
  await pickers.answer([dest]);
  await modal.getByRole("button", { name: "Pick destination" }).click();
  await modal.getByRole("button", { name: "Start copying" }).click();
  // Fluent isolates each placeable (U+2068 … U+2069), so the figure is matched loosely.
  await expect(page.locator(".toast").filter({ hasText: /Queued\W*3\W*file\(s\) from the list/ })).toBeVisible();
  await expect.poll(() => census(dest).size, { timeout: 30_000 }).toBe(3);
  const landed = [...census(dest).keys()].sort();
  expect(landed).toEqual(wanted.slice().sort());
});

test("pause all, resume all, cancel all: a running job held, moved on, and stopped @header.queue", async ({
  page,
  pickers,
}) => {
  const { queue, dest } = paths("queue");
  // The app's own speed cap, 2 MiB/s while this test runs, so the job is
  // still running when Pause all is pressed (uncapped, its 24 MB copy can
  // end in a second; found 2026-11-17). Put back after.
  const settings = await invoke<{ network: Record<string, unknown> }>(page, "get_settings");
  await invoke(page, "update_settings", {
    dto: { ...settings, network: { ...settings.network, mode: "fixed", fixedBytesPerSecond: 2 * 1024 * 1024 } },
  });
  try {
    await drop(page, [queue]);
    await expect(staging(page)).toBeVisible();
    await pickers.answer(dest);
    await staging(page).getByRole("button", { name: "Pick destination" }).click();
    await staging(page).getByRole("button", { name: "Start copying" }).click();
    const norm = (p: string) => p.replace(/\\/g, "/").toLowerCase();
    const mine = async () => (await jobs(page)).filter((j) => norm(j.src) === norm(queue)).at(-1);
    await expect.poll(async () => (await mine())?.state).toMatch(/running|pending/);

    await header(page).getByRole("button", { name: "Pause all jobs" }).click();
    await expect.poll(async () => (await mine())?.state).toBe("paused");
    const held = (await mine())!.filesDone;
    await page.waitForTimeout(600);
    expect((await mine())!.filesDone, "nothing copies while paused").toBe(held);

    await header(page).getByRole("button", { name: "Resume all jobs" }).click();
    await expect.poll(async () => (await mine())?.state).toMatch(/running|succeeded/);

    await header(page).getByRole("button", { name: "Cancel all jobs" }).click();
    const job = await ended(page, queue);
    expect(["cancelled", "succeeded"]).toContain(job.state);
  } finally {
    await invoke(page, "update_settings", { dto: settings });
  }
});
