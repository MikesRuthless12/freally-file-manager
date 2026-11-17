/**
 * The footer's "When done" choice, every option, read back from where the
 * app keeps it. ⛔ Shut down, log off and sleep are chosen and read back
 * only: the choice is set back to Keep open at once, so no job of this run
 * can finish with a power action armed. What each does when a job ends is
 * a `Live-To-Do-List.md` row (it acts on the machine).
 */

import { expect, test } from "./fixtures";

test("when done: every choice is kept, and the run goes on with Keep open @shell.when-done", async ({ page }) => {
  const select = page.locator("footer select").first();
  await expect(select).toBeVisible();
  const kept = () => page.evaluate(() => localStorage.getItem("freally-after-done"));
  for (const value of ["exit", "shutdown", "logoff", "sleep", "keep-open"]) {
    await select.selectOption(value);
    expect(await kept(), value).toBe(value);
    await expect(select).toHaveValue(value);
    // a power action is never left armed, not even between two choices
    if (value !== "keep-open" && value !== "exit") await select.selectOption("keep-open");
  }
  await expect(select).toHaveValue("keep-open");
  expect(await kept()).toBe("keep-open");
});
