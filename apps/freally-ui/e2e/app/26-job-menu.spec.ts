/**
 * A job's own menu (right-click on its row): pause, resume, prioritize and
 * cancel one running job; checksums written beside a finished copy; a job
 * removed from the queue. ⛔ Show in folder opens Explorer on the desktop,
 * Delete source to Trash fills the machine's own Recycle Bin, and Eject
 * needs a removable drive: each a `Live-To-Do-List.md` row.
 */

import { existsSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";

import type { Page } from "@playwright/test";

import { drop, expect, paths, test } from "./fixtures";
import { ended, jobs } from "./tree";

const norm = (p: string) => p.replace(/\\/g, "/").toLowerCase();

/** Click `item` in the row's menu if the job still offers it; else close the menu. */
async function chooseIfOffered(page: Page, name: string, item: string): Promise<boolean> {
  const entry = (await menuOn(page, name)).getByRole("menuitem", { name: item });
  if (await entry.isEnabled()) {
    await entry.click();
    return true;
  }
  await page.keyboard.press("Escape");
  return false;
}

/**
 * The newest job row whose own name is `name` (earlier specs leave jobs of
 * the same name). Matched on the name line, never the paths: the import
 * list's jobs run through `trees/Photos/…` and would answer to "Photos".
 */
function jobRow(page: Page, name: string) {
  const escaped = name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  return page
    .getByRole("row")
    .filter({ has: page.locator(".pri", { hasText: new RegExp(`^${escaped}$`) }) })
    .last();
}

async function menuOn(page: Page, name: string) {
  const row = jobRow(page, name);
  await row.click({ button: "right" });
  const menu = page.getByRole("menu");
  await expect(menu).toBeVisible();
  return menu;
}

test("job menu: one running job paused, resumed, prioritized and cancelled @job.menu", async ({ page, pickers }) => {
  const { slow, dest } = paths("job-menu");
  await drop(page, [slow]);
  const dialog = page.getByRole("dialog").filter({ hasText: "Transfer dropped items" });
  await pickers.answer(dest);
  await dialog.getByRole("button", { name: "Pick destination" }).click();
  await dialog.getByRole("button", { name: "Start copying" }).click();
  const mine = async () => (await jobs(page)).filter((j) => norm(j.src) === norm(slow)).at(-1);
  // Pause is offered only while a job runs, and a menu is built from what
  // the window knows when it opens: wait until the row itself says so.
  await expect.poll(async () => (await mine())?.state).toBe("running");
  const row = () => jobRow(page, "Slow");
  await expect(row()).toContainText(/running/i);

  await (await menuOn(page, "Slow")).getByRole("menuitem", { name: "Pause" }).click();
  await expect.poll(async () => (await mine())?.state).toBe("paused");
  await expect(row()).toContainText(/paused/i);
  await (await menuOn(page, "Slow")).getByRole("menuitem", { name: "Resume" }).click();
  await expect.poll(async () => (await mine())?.state).toMatch(/running|succeeded/);
  // Prioritize and Cancel are worked on the job paused again: paused, it
  // cannot finish under the menu (on an idle machine the whole tree copies
  // in a few seconds, and a menu built on a finished job offers neither).
  if ((await mine())?.state === "running" && (await chooseIfOffered(page, "Slow", "Pause"))) {
    await expect(row()).toContainText(/paused/i);
    await (await menuOn(page, "Slow")).getByRole("menuitem", { name: "Prioritize" }).click();
    const menu = await menuOn(page, "Slow");
    await expect(menu.getByRole("menuitem", { name: "Stop prioritizing" })).toBeVisible();
    await menu.getByRole("menuitem", { name: "Cancel" }).click();
    expect((await ended(page, slow)).state).toBe("cancelled");
    await expect(row()).toContainText(/cancelled/i);
  } else {
    test.info().annotations.push({ type: "note", description: "the copy finished before a second pause: Prioritize and Cancel not worked this run" });
    expect((await ended(page, slow)).state).toBe("succeeded");
  }
});

test("job menu: SHA-256 checksums written beside a finished copy, then the job removed @job.checksums", async ({
  page,
}) => {
  const copied = join(paths("copy").dest, "Photos");
  const menu = await menuOn(page, "Photos");
  await menu.getByRole("menuitem", { name: "Create checksums (SHA-256)" }).click();
  // A SHA-256 sidecar lands in the copied tree, naming its files.
  const sidecar = () =>
    readdirSync(copied).find((f) => /sha-?256|\.sha256$|SHA256SUMS/i.test(f));
  await expect.poll(sidecar, { timeout: 30_000 }).toBeTruthy();
  expect(readFileSync(join(copied, sidecar()!), "utf8")).toContain("readme.txt");
  // Put the copy back as it was, for the re-verify specs that compare it.
  rmSync(join(copied, sidecar()!));

  const before = (await jobs(page)).length;
  await (await menuOn(page, "Photos")).getByRole("menuitem", { name: "Remove from queue" }).click();
  await expect.poll(async () => (await jobs(page)).length).toBe(before - 1);
  expect(existsSync(copied), "removing a job never touches its files").toBe(true);
});
