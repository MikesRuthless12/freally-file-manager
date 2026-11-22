/**
 * Settings → Server → the browser recovery page, on the release app: turned
 * on (saved by Apply, which starts it), its address shown and answering over
 * HTTP with its token, a new token made (asked first) and the old link
 * refused, then turned off again (the page stops). The scratch profile's own.
 */

import type { Page } from "@playwright/test";

import { expect, invoke, test } from "./fixtures";

type Settings = Record<string, unknown> & { recovery?: { enabled: boolean } };

async function serverTab(page: Page) {
  await page.locator("footer").getByRole("button", { name: /settings/i }).click();
  const modal = page.getByRole("dialog").filter({ hasText: "Settings" }).first();
  await expect(modal).toBeVisible();
  await modal.locator(".tabs button").filter({ hasText: /^\s*Server\s*$/ }).click();
  await expect(modal.getByRole("heading", { name: "Recovery web UI" })).toBeVisible();
  return modal;
}

const answers = async (url: string) => (await fetch(url, { redirect: "manual" })).status;

test("settings: the browser recovery page turned on by Apply, answering with its token, a new token refusing the old link, turned off @settings.recovery", async ({
  page,
  pickers,
}) => {
  const original = await invoke<Settings>(page, "get_settings");
  try {
    let modal = await serverTab(page);
    const status = modal.getByTestId("recovery-status");
    await expect(status).toHaveText("Not running.");
    await modal.getByRole("switch", { name: "Enable recovery web UI" }).check();
    await expect(status, "nothing starts before Apply").toHaveText("Not running.");
    await modal.getByRole("button", { name: "Apply", exact: true }).click();
    await expect(status).toContainText(/Running on port \d+/);

    await modal.getByRole("button", { name: "Show URL & token" }).click();
    const oldUrl = (await modal.getByTestId("recovery-url").innerText()).trim();
    expect(oldUrl).toMatch(/^https?:\/\/127\.0\.0\.1:\d+\/.*t=/);
    expect(await answers(oldUrl), "the page answers its own link").toBeLessThan(400);
    expect(await answers(oldUrl.replace(/t=[^&]+/, "t=WRONG")), "a wrong token is refused").toBeGreaterThanOrEqual(400);

    await pickers.answer(true);
    await modal.getByRole("button", { name: "Rotate token" }).click();
    await expect(modal.getByTestId("recovery-url")).not.toHaveText(oldUrl);
    const newUrl = (await modal.getByTestId("recovery-url").innerText()).trim();
    expect(await answers(newUrl), "the new link answers").toBeLessThan(400);
    expect(await answers(oldUrl), "the old link is refused").toBeGreaterThanOrEqual(400);

    await modal.getByRole("switch", { name: "Enable recovery web UI" }).uncheck();
    await modal.getByRole("button", { name: "OK", exact: true }).click();
    await expect(modal).toBeHidden();
    await expect.poll(() => invoke<{ serverActive: boolean }>(page, "recovery_status").then((s) => s.serverActive)).toBe(false);
    modal = await serverTab(page);
    await expect(modal.getByTestId("recovery-status")).toHaveText("Not running.");
    await modal.getByRole("button", { name: "Cancel", exact: true }).click();
  } finally {
    await invoke(page, "update_settings", { dto: original });
    await invoke(page, "recovery_apply");
  }
});
