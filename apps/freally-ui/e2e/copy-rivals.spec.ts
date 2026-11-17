/**
 * The copy handler, TeraCopy's way (owner, 2026-11-17): in Settings ▸
 * Shell, "Register copy handler" with "Use Freally File Manager as the
 * default copy handler" under it (and "Only when Scroll Lock is off"
 * under that); and when Freally is made the default while another app's
 * copy handler (TeraCopy) answers Explorer first, the question to remove
 * it, which calls the backend with that handler's class id.
 *
 * Handlers run in the page (the mock rebuilds them from their source), so
 * they keep their state on `window` and name their data inline.
 */

import { expect, test } from "./fixtures/test";
import { fullSettings } from "./fixtures/settings";

type Seen = { __saved?: { pasteEngine: string; copyHandlerScrollLock: boolean }[]; __removed?: string[][] };

function teraCopy() {
  return [
    {
      name: "TeraCopy",
      clsid: "{C2175ABC-D15D-4828-AA36-10C662E32999}",
      dll: "C:\\Program Files\\TeraCopy\\TeraCopy.dll",
      machineWide: true,
    },
  ];
}

function remember(args: unknown) {
  const w = window as unknown as Seen;
  const dto = (args as { dto: { shell: { pasteEngine: string; copyHandlerScrollLock: boolean } } }).dto;
  (w.__saved ??= []).push(dto.shell);
  return dto;
}

function removed(args: unknown) {
  const w = window as unknown as Seen;
  (w.__removed ??= []).push((args as { clsids: string[] }).clsids);
  return null;
}

async function openShellTab(page: import("@playwright/test").Page) {
  await page.locator("footer").getByRole("button", { name: /settings/i }).click();
  await page.getByRole("button", { name: "Shell", exact: true }).or(page.getByRole("tab", { name: "Shell", exact: true })).first().click();
}

test("Settings ▸ Shell: register, default, Scroll Lock; made the default, TeraCopy's handler is asked about and removed", async ({
  page,
  tauri,
}) => {
  const settings = fullSettings();
  await page.goto("/");
  await tauri.handleValue("get_settings", { ...settings, shell: { ...(settings.shell as object), pasteEngine: "windows" } });
  await tauri.handle("update_settings", remember);
  await tauri.handle("copy_rivals_list", teraCopy);
  await tauri.handle("copy_rivals_remove", removed);
  await openShellTab(page);

  const register = page.getByTestId("settings-register-copy-handler");
  const byDefault = page.getByTestId("settings-default-copy-handler");
  const scrollLock = page.getByTestId("settings-copy-handler-scroll-lock");
  await expect(register).not.toBeChecked();
  await expect(byDefault).toBeDisabled();
  await register.check();
  await expect(byDefault).toBeEnabled();
  await expect(scrollLock).toBeDisabled();
  await byDefault.check();
  await expect(scrollLock).toBeEnabled();
  await scrollLock.check();

  // Nothing saved, nothing asked, until Apply.
  expect(await page.evaluate(() => (window as unknown as Seen).__saved ?? [])).toHaveLength(0);
  await expect(page.getByTestId("copy-rivals")).toHaveCount(0);
  await page.getByRole("button", { name: "Apply", exact: true }).click();
  const saved = await page.evaluate(() => (window as unknown as Seen).__saved ?? []);
  expect(saved.at(-1)).toMatchObject({ pasteEngine: "freally", copyHandlerScrollLock: true });

  const question = page.getByTestId("copy-rivals");
  await expect(question).toBeVisible();
  await expect(question).toContainText("TeraCopy");
  await expect(question).toContainText("TeraCopy.dll");
  await expect(question).toContainText("Windows asks for permission first.");
  await page.getByTestId("copy-rivals-remove").click();
  await expect(question).toBeHidden();
  expect(await page.evaluate(() => (window as unknown as Seen).__removed ?? [])).toEqual([
    ["{C2175ABC-D15D-4828-AA36-10C662E32999}"],
  ]);
});

test("unticking Register: Windows copies; unticking only the default: each paste asks", async ({ page, tauri }) => {
  const settings = fullSettings();
  await page.goto("/");
  await tauri.handleValue("get_settings", { ...settings, shell: { ...(settings.shell as object), pasteEngine: "freally" } });
  await tauri.handle("update_settings", remember);
  await tauri.handle("copy_rivals_list", teraCopy);
  await openShellTab(page);

  await page.getByTestId("settings-default-copy-handler").uncheck();
  await page.getByRole("button", { name: "Apply", exact: true }).click();
  await page.getByTestId("settings-register-copy-handler").uncheck();
  await page.getByRole("button", { name: "Apply", exact: true }).click();
  const saved = await page.evaluate(() => (window as unknown as Seen).__saved ?? []);
  expect(saved.map((s) => s.pasteEngine)).toEqual(["ask", "windows"]);
  // Not made the default: no question about other copy handlers.
  await expect(page.getByTestId("copy-rivals")).toHaveCount(0);
});

test("Not now leaves the other copy handler alone", async ({ page, tauri }) => {
  const settings = fullSettings();
  await page.goto("/");
  await tauri.handleValue("get_settings", { ...settings, shell: { ...(settings.shell as object), pasteEngine: "ask" } });
  await tauri.handle("update_settings", remember);
  await tauri.handle("copy_rivals_list", teraCopy);
  await tauri.handle("copy_rivals_remove", removed);
  await openShellTab(page);
  await page.getByTestId("settings-default-copy-handler").check();
  await page.getByRole("button", { name: "Apply", exact: true }).click();
  await page.getByTestId("copy-rivals-keep").click();
  await expect(page.getByTestId("copy-rivals")).toHaveCount(0);
  expect(await page.evaluate(() => (window as unknown as Seen).__removed ?? [])).toEqual([]);
});
