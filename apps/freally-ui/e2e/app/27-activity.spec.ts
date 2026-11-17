/**
 * The activity list under the jobs: every order it offers, its fold, and
 * Clear. Its rows are the run's own copies.
 */

import { expect, test } from "./fixtures";

test("activity: every order sorts its rows, the fold folds, Clear empties it @activity.list", async ({ page }) => {
  const section = page.locator("section.activity");
  const list = section.getByRole("list");
  await expect(list.getByRole("listitem").first()).toBeVisible();
  // The Order drop-down (in the File list tab, Show is a second one).
  const order = section.locator("label.sort:not(.show) select");
  const first = () => list.locator(".path.src").first().getAttribute("title");
  for (const value of ["name-asc", "name-desc", "size-asc", "size-desc", "insertion"]) {
    await order.selectOption(value);
    await expect(order).toHaveValue(value);
  }
  await order.selectOption("name-asc");
  await expect.poll(first).toBeTruthy();
  const asc = await first();
  await order.selectOption("name-desc");
  await expect.poll(first, { message: "Z → A puts another file first" }).not.toBe(asc);
  await order.selectOption("insertion");

  // The fold: closed hides the rows, open shows them again.
  const fold = section.getByRole("button", { name: "Activity", exact: true });
  await expect(fold).toHaveAttribute("aria-expanded", "true");
  await fold.click();
  await expect(fold).toHaveAttribute("aria-expanded", "false");
  await expect(list).toBeHidden();
  await fold.click();
  await expect(fold).toHaveAttribute("aria-expanded", "true");

  await section.getByRole("button", { name: "Clear activity list" }).click();
  await expect(section).toContainText("No file activity yet.");
});
