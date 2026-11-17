/**
 * The History drawer's two removals, last in the run because they empty
 * it: Purge > 30 days (nothing of this run is that old) and Clear all,
 * armed by a first click and done by the second.
 */

import { expect, invoke, test } from "./fixtures";

test("history: purge keeps this run's rows; clear all asks twice and empties it @history.clear", async ({ page }) => {
  await page.locator("footer").getByRole("button", { name: "History" }).click();
  const drawer = page.getByRole("complementary", { name: "History" });
  await expect(drawer).toBeVisible();
  const rows = () => invoke<unknown[]>(page, "history_search", { filter: {} }).then((r) => r.length);
  const before = await rows();
  expect(before).toBeGreaterThan(0);

  // The bridge's own answer first: nothing of this run is 30 days old.
  expect(await invoke<number>(page, "history_purge", { days: 30 }), "history_purge's reply").toBe(0);
  expect(await rows()).toBe(before);
  await drawer.getByRole("button", { name: "Purge > 30 days" }).click();
  await expect(page.locator(".toast").filter({ hasText: /Purged\W*0\W*jobs older than 30 days/ })).toBeVisible();
  expect(await rows()).toBe(before);

  const clear = drawer.getByRole("button", { name: "Clear all" });
  await clear.click();
  await expect(drawer.getByRole("button", { name: "Click again to confirm" })).toBeVisible();
  expect(await rows(), "the first click only arms it").toBe(before);
  await drawer.getByRole("button", { name: "Click again to confirm" }).click();
  await expect(page.locator(".toast").filter({ hasText: /History cleared/ })).toBeVisible();
  await expect.poll(rows).toBe(0);
  await expect(drawer).toContainText("No jobs recorded yet");
  await page.keyboard.press("Escape");
});
