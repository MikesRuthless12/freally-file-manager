/**
 * Explorer's pastes (owner, 2026-11-17): the chooser is a small window of
 * its own with two choices and their icons, Windows Explorer or Freally
 * File Manager; the first start asks once who copies (Freally as the
 * default copy handler, or ask every time); Settings changes it after.
 *
 * Handlers run in the page (the mock rebuilds them from their source), so
 * they keep their state on `window` and name their data inline.
 */

import { expect, test } from "./fixtures/test";
import { fullSettings } from "./fixtures/settings";

type Seen = { __chosen?: string[]; __handed?: boolean; __saved?: unknown[]; __started?: number };

/** Hands over one waiting paste, once. */
function pasteOnce() {
  const w = window as unknown as Seen;
  if (w.__handed) return [];
  w.__handed = true;
  return [
    {
      kind: "enqueue",
      verb: "copy",
      paths: ["C:/Users/me/Pictures/a.jpg", "C:/Users/me/Pictures/b.jpg"],
      destination: "D:/Backup",
      engine: "freally",
    },
  ];
}

test("the chooser window: what goes where, Windows Explorer or Freally File Manager with their icons", async ({
  page,
  tauri,
}) => {
  await page.goto("/paste-chooser.html");
  await tauri.handle("paste_choice_request", () => ({
    verb: "move",
    paths: ["C:/Users/me/Pictures/a.jpg", "C:/Users/me/Pictures/b.jpg"],
    destination: "D:/Backup",
    engine: null,
  }));
  await tauri.handleValue("explorer_icon", "data:image/png;base64,iVBORw0KGgo=");
  await tauri.handle("paste_choose", (args: unknown) => {
    const w = window as unknown as Seen;
    (w.__chosen ??= []).push((args as { engine: string }).engine);
    return null;
  });
  // The page asked before the handlers were in place: say the paste changed.
  await tauri.emit("paste-choice-changed", null);

  const sheet = page.getByRole("main");
  await expect(sheet).toContainText("Moving 2 item(s) into");
  await expect(sheet).toContainText("D:/Backup");
  const choices = sheet.getByRole("button");
  await expect(choices).toHaveCount(2);
  await expect(choices.nth(0)).toContainText("Windows Explorer");
  await expect(choices.nth(1)).toContainText("Freally File Manager");
  await expect(sheet.locator("img")).toHaveCount(2);

  await choices.nth(1).click();
  await expect
    .poll(() => page.evaluate(() => (window as unknown as Seen).__chosen ?? []))
    .toEqual(["freally"]);
});

test("a paste the chooser gave to Freally copies at once in the app's window", async ({ page, tauri }) => {
  await page.goto("/");
  await page.getByText(/drop files or folders/i).first().waitFor();
  await tauri.handle("start_copy", () => {
    const w = window as unknown as Seen;
    w.__started = (w.__started ?? 0) + 1;
    return [7];
  });
  await tauri.handle("shell_take_pending", pasteOnce);
  await tauri.emit("shell-enqueue", null);
  await expect.poll(() => page.evaluate(() => (window as unknown as Seen).__started ?? 0)).toBe(1);
  await expect(page.getByRole("dialog", { name: "Copy & Paste" })).toHaveCount(0);
});

test("the first start asks once who copies; the answer is saved", async ({ page, tauri }) => {
  const settings = fullSettings();
  const fresh = { ...settings, shell: { ...settings.shell, copyHandlerAsked: false } };
  // The question reads the settings as the window starts: they are in
  // place before the page's own scripts run (after the mock's).
  await page.addInitScript((s) => {
    const mock = (window as unknown as { __freally_e2e__?: { setHandler(c: string, f: () => unknown): void } })
      .__freally_e2e__;
    mock?.setHandler("get_settings", () => s);
  }, fresh);
  await page.goto("/");
  await tauri.handle("update_settings", (args: unknown) => {
    const w = window as unknown as Seen;
    (w.__saved ??= []).push((args as { dto: { shell: unknown } }).dto.shell);
    return (args as { dto: unknown }).dto;
  });
  const question = page.getByRole("dialog", { name: "Who copies files in Explorer?" });
  await expect(question).toBeVisible();
  await question.getByRole("button", { name: /^\s*Freally File Manager/ }).click();
  await expect(question).toBeHidden();
  const saved = await page.evaluate(() => (window as unknown as Seen).__saved ?? []);
  expect(saved.at(-1)).toMatchObject({ pasteEngine: "freally", copyHandlerAsked: true });
});

test("once answered, the first start's question is never asked again", async ({ page, tauri }) => {
  await page.goto("/");
  await page.getByText(/drop files or folders/i).first().waitFor();
  await tauri.handleValue("get_settings", fullSettings());
  await page.waitForTimeout(500);
  await expect(page.getByRole("dialog", { name: "Who copies files in Explorer?" })).toHaveCount(0);
});
