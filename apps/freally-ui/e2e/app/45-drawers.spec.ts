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

test("more apps: the Freally apps panel opens and closes @footer.more-apps", async ({ page, guard }) => {
  // ⚠ The panel's live catalog (vendor/freally-central, catalog/loader.ts)
  // moved: github.io answers 301 to freallyproducts.com, which answers 503,
  // and the redirect carries no CORS header. The panel falls back to its
  // bundled catalog by design; the Central project fixes the address
  // (reported 2026-11-17).
  guard.allowConsole(/freally-central\.json.*CORS|CORS.*freally-central\.json|Failed to load resource/);
  await footer(page).getByRole("button", { name: "More Freally apps" }).click();
  const panel = page.getByRole("dialog").filter({ hasText: /Freally/ }).last();
  await expect(panel).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(panel).toBeHidden();
});
