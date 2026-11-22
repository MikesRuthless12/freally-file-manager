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

test("the first start asks once who copies in Explorer; Ask me every time is kept @shell.copy-handler-first-run", async ({
  page,
}) => {
  const before = await invoke<{ shell: { copyHandlerAsked: boolean } }>(page, "get_settings");
  if (!before.shell.copyHandlerAsked) {
    const question = page.getByRole("dialog", { name: "Who copies files in Explorer?" });
    await expect(question).toBeVisible();
    await expect(question.getByRole("button")).toHaveCount(2);
    await question.getByRole("button", { name: /^\s*Ask me every time/ }).click();
    await expect(question).toBeHidden();
  }
  const after = await invoke<{ shell: { copyHandlerAsked: boolean; pasteEngine: string } }>(page, "get_settings");
  expect(after.shell).toMatchObject({ copyHandlerAsked: true, pasteEngine: "ask" });
  // Asked once: the window started again does not ask.
  await page.reload();
  await expect(page.getByText(/drop files or folders/i).first()).toBeVisible();
  await page.waitForTimeout(800);
  await expect(page.getByRole("dialog", { name: "Who copies files in Explorer?" })).toHaveCount(0);
});

test("the first start offers the phone companion once; Maybe later keeps it away @shell.mobile-onboarding", async ({ page }) => {
  type General = { general: { mobileOnboardingDismissed: boolean } };
  const modal = page.getByRole("dialog").filter({ hasText: "Get the Freally File Manager mobile companion" });
  // Unanswered, whatever an earlier start answered (build 7's leg: an
  // answered profile skipped the button, and with it its command).
  const settings = await invoke<General & Record<string, unknown>>(page, "get_settings");
  if (settings.general.mobileOnboardingDismissed) {
    await invoke(page, "update_settings", {
      dto: { ...settings, general: { ...settings.general, mobileOnboardingDismissed: false } },
    });
    await page.reload();
  }
  await expect(modal, "offered on a profile that has not answered it").toBeVisible();
  await modal.getByRole("button", { name: "Maybe later" }).click();
  await expect(modal).toBeHidden();
  expect((await invoke<General>(page, "get_settings")).general.mobileOnboardingDismissed).toBe(true);
  // Answered once: the window started again does not offer it.
  await page.reload();
  await expect(page.getByText(/drop files or folders/i).first()).toBeVisible();
  await page.waitForTimeout(800);
  await expect(modal).toHaveCount(0);
});
