/**
 * The footer's drawers on a clean profile: the Error log, Sync, the Library
 * and More Freally apps, each opened, read and closed. Their deeper flows
 * (a sync pair run, a repository made and backed up) are their own specs.
 */

import type { Page } from "@playwright/test";

import { expect, test } from "./fixtures";

const footer = (page: Page) => page.locator("footer");

test("error log: opens on the errors count, says none, closes @footer.error-log", async ({ page }) => {
  await footer(page).getByRole("button", { name: "Error log" }).click();
  const drawer = page.getByRole("complementary", { name: "Error log" }).or(page.getByRole("dialog", { name: "Error log" }));
  await expect(drawer.first()).toBeVisible();
  await expect(drawer.first()).toContainText(/No errors logged|Time/);
  await page.keyboard.press("Escape");
  await expect(drawer.first()).toBeHidden();
});

test("sync: the two-way sync drawer opens with its pairs and closes @footer.sync", async ({ page }) => {
  await footer(page).getByRole("button", { name: "Sync" }).click();
  const drawer = page.getByRole("dialog", { name: "Two-way sync" });
  await expect(drawer).toBeVisible();
  await expect(drawer.getByRole("button", { name: "Add pair" })).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(drawer).toBeHidden();
});

test("library: the Library drawer opens on its overview and every tab, and closes @footer.library", async ({
  page,
  guard,
}) => {
  // A fresh profile has no repository: the drawer asks, is told so, and
  // says "Repository unavailable". Those replies are meant.
  guard.expect(/repository-unavailable/);
  await footer(page).getByRole("button", { name: "Library" }).click();
  const drawer = page.getByRole("complementary").filter({ hasText: "Library" }).first();
  await expect(drawer).toBeVisible();
  const tabs = drawer.getByRole("tab");
  const count = await tabs.count();
  for (let i = 0; i < count; i += 1) {
    await tabs.nth(i).click();
    await expect(tabs.nth(i)).toHaveAttribute("aria-selected", "true");
  }
  await page.keyboard.press("Escape");
  await expect(drawer).toBeHidden();
});

test("the footer offers no catalog of other apps @footer.no-other-apps", async ({ page }) => {
  // Owner, 2026-11-17: "why in the heck did this app show the old icons from
  // other apps … i do not have the app that allows you to download all in
  // one place … it shouldn't be". The "More Freally apps" panel (another
  // product's catalog, its old icons) is gone, footer button and all.
  await expect(footer(page).getByRole("button")).not.toHaveCount(0);
  await expect(footer(page).getByRole("button", { name: /More Freally apps/i })).toHaveCount(0);
  expect(await page.locator("text=/Freally Central/i").count()).toBe(0);
});
