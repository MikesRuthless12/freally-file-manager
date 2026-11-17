/**
 * The licence gate, on a first run (the leg's scratch profile has accepted
 * nothing): the agreement read to its end, I Agree, and the app opens.
 * Decline & Quit ends the app, so it is a `Live-To-Do-List.md` row.
 */

import { expect, invoke, test } from "./fixtures";

test("the licence: read to its end, I Agree, the app opens @shell.licence", async ({ page }) => {
  const before = await invoke<{ accepted: boolean }>(page, "eula_status");
  if (!before.accepted) {
    const agree = page.getByRole("button", { name: "I Agree" });
    await expect(agree).toBeVisible();
    await expect(agree, "Agree waits until the agreement is read").toBeDisabled();
    await expect(page.getByText(/Scroll to the end to enable/)).toBeVisible();
    // Read to the end the way a keyboard does.
    const text = page.getByLabel("End User License Agreement").last();
    await text.focus();
    await page.keyboard.press("End");
    await expect(agree).toBeEnabled();
    await expect(page.getByText("Thanks for reading.")).toBeVisible();
    await agree.click();
  }
  await expect(page.getByText(/drop files or folders/i).first()).toBeVisible();
  expect((await invoke<{ accepted: boolean }>(page, "eula_status")).accepted).toBe(true);
});
