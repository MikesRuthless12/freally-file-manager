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

import { drop, expect, invoke, paths, test } from "./fixtures";
import { ended, jobs } from "./tree";

const norm = (p: string) => p.replace(/\\/g, "/").toLowerCase();

/**
 * The newest job row whose own name is `name` (earlier specs leave jobs of
 * the same name): the first, since the rail lists the newest job at its top
 * (owner, 2026-11-22). Matched on the name line, never the paths: the import
 * list's jobs run through `trees/Photos/…` and would answer to "Photos".
 */
function jobRow(page: Page, name: string) {
  const escaped = name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  return page
    .getByRole("row")
    .filter({ has: page.locator(".pri", { hasText: new RegExp(`^${escaped}$`) }) })
    .first();
}

async function menuOn(page: Page, name: string) {
  const row = jobRow(page, name);
  await row.click({ button: "right" });
  const menu = page.getByRole("menu");
  await expect(menu).toBeVisible();
  return menu;
}

test("job menu: one running job paused and resumed; one held paused, prioritized and cancelled @job.menu", async ({
  page,
  pickers,
}) => {
  const { slow } = paths("job-menu");
  const mine = async () => (await jobs(page)).filter((j) => norm(j.src) === norm(slow)).at(-1);
  const row = () => jobRow(page, "Slow");
  /** Copy the Slow tree to `dest`, and wait until its row says it runs. */
  async function copySlowTo(dest: string) {
    await drop(page, [slow]);
    const dialog = page.getByRole("dialog").filter({ hasText: "Transfer dropped items" });
    await pickers.answer(dest);
    await dialog.getByRole("button", { name: "Pick destination" }).click();
    await dialog.getByRole("button", { name: "Start copying" }).click();
    // Its own job, by where it goes (the queue keeps a fixed number of
    // finished jobs, so a count can stay the same as one leaves).
    const into = (p: string) => p.replace(/\\/g, "/").toLowerCase();
    await expect
      .poll(async () => (await jobs(page)).some((j) => !!j.dst && into(j.dst).startsWith(into(dest))))
      .toBe(true);
    // Pause is offered only while a job runs, and a menu is built from what
    // the window knows when it opens: wait until the row itself says so.
    await expect.poll(async () => (await mine())?.state).toBe("running");
    await expect(row()).toContainText(/running/i);
  }
  async function pause() {
    await (await menuOn(page, "Slow")).getByRole("menuitem", { name: "Pause" }).click();
    await expect.poll(async () => (await mine())?.state).toBe("paused");
    await expect(row()).toContainText(/paused/i);
  }

  // The app's own speed cap (Settings → bandwidth, Fixed), 2 MiB/s while
  // this test runs: a job of the Slow tree then takes about 15 s, so its
  // menus act on a running job and never race its end (uncapped, on an
  // idle machine, the tree copies whole in a second or two). Put back after.
  const settings = await invoke<{ network: Record<string, unknown> }>(page, "get_settings");
  const capped = { ...settings, network: { ...settings.network, mode: "fixed", fixedBytesPerSecond: 2 * 1024 * 1024 } };
  await invoke(page, "update_settings", { dto: capped });
  try {
    // While a cap is on, the header says so; its badge opens Settings on Network.
    const badge = page.locator("header").getByRole("button", { name: /Bandwidth limit active/ });
    await expect(badge).toBeVisible();
    await badge.click();
    const sheet = page.getByRole("dialog").filter({ has: page.locator(".tabs") }).first();
    await expect(sheet.locator(".tabs button.active")).toHaveText(/Network/);
    await page.keyboard.press("Escape");
    await expect(sheet).toBeHidden();

    // One job paused, then resumed: it goes on and finishes whole.
    await copySlowTo(paths("job-menu").dest);
    await pause();
    await (await menuOn(page, "Slow")).getByRole("menuitem", { name: "Resume" }).click();
    await expect.poll(async () => (await mine())?.state).toMatch(/running|succeeded/);
    expect((await ended(page, slow)).state).toBe("succeeded");
    await expect(row()).toContainText(/done/i);

    // A second job held paused, so it cannot finish under its menu (on an
    // idle machine the whole tree copies in a few seconds): prioritized, then
    // cancelled.
    await copySlowTo(paths("job-menu-2").dest);
    await pause();
    await (await menuOn(page, "Slow")).getByRole("menuitem", { name: "Prioritize" }).click();
    const menu = await menuOn(page, "Slow");
    await expect(menu.getByRole("menuitem", { name: "Stop prioritizing" })).toBeVisible();
    // Stopped: the siblings it paused run again, and Prioritize is offered again.
    await menu.getByRole("menuitem", { name: "Stop prioritizing" }).click();
    const again = await menuOn(page, "Slow");
    await expect(again.getByRole("menuitem", { name: "Prioritize" })).toBeVisible();
    await again.getByRole("menuitem", { name: "Cancel" }).click();
    expect((await ended(page, slow)).state).toBe("cancelled");
    await expect(row()).toContainText(/cancelled/i);
  } finally {
    await invoke(page, "update_settings", { dto: settings });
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
