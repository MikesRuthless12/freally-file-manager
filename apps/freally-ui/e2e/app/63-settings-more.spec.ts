/**
 * More of Settings on the release app, each read back from the real backend
 * (roadmap 17.5k: the bridge commands no spec drove, closed area by area).
 *
 *  - Whole-drive secure sanitize: the system drive's capabilities probed,
 *    read only (nothing is ever sanitized here: that is a `needs you` row);
 *  - General: a tray destination pinned, listed and removed;
 *  - Report a bug: a crash report simulated, previewed with the words typed
 *    and the crash, then discarded.
 */

import { mkdirSync } from "node:fs";

import type { Page } from "@playwright/test";

import { expect, invoke, paths, test } from "./fixtures";

async function openTab(page: Page, name: RegExp) {
  await page.locator("footer").getByRole("button", { name: /settings/i }).click();
  const modal = page.getByRole("dialog").filter({ hasText: "Settings" }).first();
  await expect(modal).toBeVisible();
  await modal.locator(".tabs button").filter({ hasText: name }).click();
  return modal;
}

test("settings: the system drive's sanitize capabilities probed, read only @settings.sanitize-probe", async ({ page, guard }) => {
  // Unelevated, Windows will not open the drive for its descriptor: the
  // app then says it cannot probe and offers no mode, rather than guess.
  guard.expect(/sanitize_capabilities/);
  guard.allowToast(/could not probe device descriptor/);
  const modal = await openTab(page, /^\s*Whole-drive secure sanitize\s*$/);
  const field = modal.locator("label.field").filter({ hasText: "Choose the drive to sanitize" });
  const pick = field.locator("select");
  if (await pick.count()) {
    // The drives the system lists: the first one.
    const first = await pick.locator("option").nth(1).getAttribute("value");
    await pick.selectOption(first ?? "");
  } else {
    await field.locator("input").fill("\\\\.\\PhysicalDrive0");
  }
  await field.getByRole("button", { name: "Probe capabilities" }).click();
  // The bus and the model, as the drive itself answers; or, unelevated, the refusal.
  await expect(
    field.locator("small.hint").filter({ hasText: /Bus: .+ · Model: .+/ })
      .or(page.locator(".toast").filter({ hasText: /could not probe device descriptor/ })),
  ).toBeVisible();
  // The refusal dismissed here, so the next test's guard never meets it.
  const refusals = page.locator(".toast").filter({ hasText: /could not probe device descriptor/ });
  while ((await refusals.count()) > 0) await refusals.first().click();
  await modal.locator(".settings-bar").getByRole("button", { name: "Cancel", exact: true }).click();
});

test("settings: a tray destination pinned under its label, listed, then removed @settings.tray-pins", async ({ page }) => {
  const folder = paths("tray-pins").dest;
  mkdirSync(folder, { recursive: true });
  const modal = await openTab(page, /^\s*General\s*$/);
  const pinned = async () => (await invoke<{ label: string; path: string }[]>(page, "queue_get_pinned")).some((p) => p.label === "Leg pin" && p.path === folder);
  const bar = (name: string) => modal.locator(".settings-bar").getByRole("button", { name, exact: true });
  await modal.getByPlaceholder("Label").fill("Leg pin");
  await modal.getByPlaceholder("Path or backend URI").fill(folder);
  await modal.locator(".tray-pin-add-btn").click();
  const row = modal.locator(".tray-pin-row").filter({ hasText: "Leg pin" });
  await expect(row).toBeVisible();
  // Nothing saved before Apply (the fleet's Settings rule).
  expect(await pinned(), "listed, not yet pinned").toBe(false);
  await bar("Apply").click();
  await expect.poll(pinned).toBe(true);
  await row.getByRole("button", { name: "Remove" }).click();
  await expect(row).toHaveCount(0);
  expect(await pinned(), "removed from the list, still pinned until OK").toBe(true);
  await bar("OK").click();
  await expect.poll(pinned).toBe(false);
});

test("settings: a drive queue group made with its folder, kept by the queue, then removed @settings.drive-queues", async ({ page, pickers }) => {
  const folder = paths("drive-queues").dest;
  mkdirSync(folder, { recursive: true });
  const groups = () => invoke<{ name: string; prefixes: string[] }[]>(page, "queue_get_affinity");
  const modal = await openTab(page, /^\s*Drive queues\s*$/);
  await modal.getByRole("button", { name: "Add group" }).click();
  const group = modal.locator("ul.groups > li").last();
  await group.getByLabel("Group name").fill("Leg group");
  await group.getByLabel("Group name").blur();
  await pickers.answer([folder]);
  await group.getByRole("button", { name: "Add folder…" }).click();
  await expect(group.getByText(folder)).toBeVisible();
  const bar = (name: string) => modal.locator(".settings-bar").getByRole("button", { name, exact: true });
  // Nothing saved before Apply (the fleet's Settings rule); Apply keeps it.
  expect((await groups()).some((g) => g.name === "Leg group"), "made, not yet saved").toBe(false);
  await bar("Apply").click();
  await expect.poll(async () => (await groups()).find((g) => g.name === "Leg group")?.prefixes ?? []).toContain(folder);
  // Removed, then Cancel: it stays; removed again, then OK: gone.
  await group.getByRole("button", { name: "Remove: Leg group" }).click();
  await bar("Cancel").click();
  expect((await groups()).some((g) => g.name === "Leg group"), "Cancel keeps what was saved").toBe(true);
  const again = await openTab(page, /^\s*Drive queues\s*$/);
  await again.getByRole("button", { name: "Remove: Leg group" }).click();
  await again.locator(".settings-bar").getByRole("button", { name: "OK", exact: true }).click();
  await expect.poll(async () => (await groups()).some((g) => g.name === "Leg group")).toBe(false);
});

test("settings: a crash report simulated, previewed with the words typed and the crash, then discarded @settings.bugreport", async ({
  page,
}) => {
  const modal = await openTab(page, /^\s*Report a bug\s*$/);
  await modal.getByRole("button", { name: "Simulate a crash report" }).click();
  await expect(modal.getByText("A crash report from a previous run is waiting.")).toBeVisible();
  expect((await invoke<{ pendingCrash: unknown }>(page, "bug_report_context")).pendingCrash).toBeTruthy();

  await modal.getByLabel("What happened?").fill("the leg's own report");
  const preview = modal.locator("pre.bug-preview");
  const include = modal.getByLabel("Include the crash report");
  // On by default: off first, for the report without it.
  await include.uncheck();
  await modal.getByRole("button", { name: "Show exactly what will be sent" }).click();
  await expect(preview).toContainText("the leg's own report");
  const without = (await preview.innerText()).length;
  await include.check();
  await modal.getByRole("button", { name: "Show exactly what will be sent" }).click();
  await expect.poll(async () => (await preview.innerText()).length, { message: "the crash report goes with it" }).toBeGreaterThan(without);

  // Discarded: nothing waits any more (and the guard's own look finds none).
  await modal.getByRole("button", { name: "Discard the crash report" }).click();
  await expect(modal.getByText("A crash report from a previous run is waiting.")).toBeHidden();
  expect((await invoke<{ pendingCrash: unknown }>(page, "bug_report_context")).pendingCrash).toBeFalsy();
  await modal.locator(".settings-bar").getByRole("button", { name: "Cancel", exact: true }).click();
});
