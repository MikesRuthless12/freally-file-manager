/**
 * ⛔⛔ THE FREALLY INTRO on the release app (the fleet's staple, the owner,
 * 2026-11-17: *"every app opens with its own"*; *"the app leg photographs
 * it"*). The intro pass (`scripts/e2e-app.mjs`): the app closed, then opened
 * plainly on the profile the main pass left, as a person opens it. This
 * pass's worker starts it (`fixtures.ts`, `startPlain`), so the spec is there
 * from the intro's first second.
 *
 *  - `@look.intro`: the intro's own transparent window shows the app's icon
 *    with the website's scanner sweeping down it four times, silent (the owner,
 *    2026-12-04), the main window waits hidden behind it,
 *    the intro is photographed, and it hands over: its window
 *    gone, the main window shown, the intro recorded as played through
 *    (`splash_finished`, `splash_seen`);
 *  - `@look.intro-skip`: Settings ▸ General then offers *Skip the splash
 *    screen*; chosen and applied, the next start shows the main window at
 *    once and no intro.
 *
 * The scanner, its size and its schedule are pinned by the unit tests
 * (`splash_window.test.ts`, `splash_resume.test.ts`).
 */

import { chromium, type Page } from "@playwright/test";

import { expect, invoke, startPlain, test } from "../fixtures";

/** The intro's window, while it is open. */
function introWindow(page: Page): Page | undefined {
  return page
    .context()
    .browser()
    ?.contexts()
    .flatMap((c) => c.pages())
    .find((p) => /splash/.test(p.url()) && !p.isClosed());
}

const mainShown = (page: Page) => invoke<boolean>(page, "plugin:window|is_visible", { label: "main" });

test("the Freally intro: a plain start plays File Manager's own intro in its window, photographed, then hands over to the main window @look.intro", async ({
  page,
}, info) => {
  let intro: Page | undefined;
  await expect
    .poll(() => (intro = introWindow(page)) !== undefined, { timeout: 6_000, message: "the intro's window opened" })
    .toBe(true);
  const splash = intro as Page;
  const faults: string[] = [];
  splash.on("console", (m) => {
    if (m.type() === "error") faults.push(`a console error in the intro: ${m.text()}`);
  });
  splash.on("pageerror", (e) => faults.push(`an uncaught exception in the intro: ${e.message}`));

  // The app's window waits behind it, out of sight, until the hand-over.
  expect(await mainShown(page), "the main window, hidden while the intro plays").toBe(false);
  const stage = splash.locator(".splash-stage");
  await expect(stage, "the intro showing").toHaveAttribute("data-playing", "true", { timeout: 5_000 });
  // ⛔ The website's scanner over the icon (the owner, 2026-12-04): no scene, no sound, the logo at
  // 84 % of the 560 px window.
  const icon = splash.locator(".freally-scan img.freally-scan__logo");
  await expect(icon, "the app's icon").toBeVisible();
  expect(await icon.evaluate((el) => [el.clientWidth, el.clientHeight]), "470 px, 84 % of the window").toEqual([470, 470]);
  expect(await splash.locator("canvas").count(), "no scene").toBe(0);

  // Photographed through its play: the start, the middle, near the end.
  for (const at of ["start", "middle", "end"]) {
    if (splash.isClosed()) break;
    const shot = await splash.screenshot().catch(() => null);
    if (shot) await info.attach(`intro-${at}`, { body: shot, contentType: "image/png" });
    await page.waitForTimeout(2_200);
  }

  // The hand-over: the intro's window gone, the main window shown, the
  // intro recorded as played through (Settings offers its Skip from now).
  await expect.poll(() => introWindow(page) === undefined, { timeout: 15_000, message: "the intro's window closed" }).toBe(true);
  await expect.poll(() => mainShown(page), { message: "the main window, shown at the hand-over" }).toBe(true);
  expect(await invoke<boolean>(page, "splash_seen"), "recorded as played through").toBe(true);
  expect(faults).toEqual([]);
});

test("the Freally intro: Settings ▸ General offers Skip the splash screen, and the next start opens straight on the window @look.intro-skip", async ({
  app,
  page,
}) => {
  await page.locator("footer").getByRole("button", { name: /settings/i }).click();
  const modal = page.getByRole("dialog").filter({ hasText: "Settings" }).first();
  await expect(modal).toBeVisible();
  await modal.locator(".tabs button").filter({ hasText: /^\s*General\b/ }).click();
  const skip = modal.getByTestId("settings-skip-splash");
  await expect(skip, "offered once the intro has played through").toBeVisible();
  await skip.check();
  // Not saved before Apply (the fleet's Settings rule).
  expect((await invoke<{ general: { skipSplash?: boolean } }>(page, "get_settings")).general.skipSplash).toBe(false);
  await modal.getByRole("button", { name: "OK", exact: true }).click();
  await expect
    .poll(async () => (await invoke<{ general: { skipSplash?: boolean } }>(page, "get_settings")).general.skipSplash)
    .toBe(true);

  // Closed, and opened again: no intro, the main window at once.
  app.stop();
  const again = await startPlain();
  try {
    const browser = await chromium.connectOverCDP(again.endpoint, { timeout: 15_000 });
    const pages = () => browser.contexts().flatMap((c) => c.pages());
    let main: Page | undefined;
    await expect
      .poll(() => (main = pages().find((p) => /tauri\.localhost/.test(p.url()) && !/dropstack|paste-chooser|splash/.test(p.url()))) !== undefined, {
        timeout: 30_000,
      })
      .toBe(true);
    const shown = main as Page;
    await shown.waitForFunction(() => Boolean((globalThis as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__));
    await expect.poll(() => mainShown(shown), { timeout: 10_000, message: "the main window, shown at once" }).toBe(true);
    // Watched long enough for an intro to have opened, had it been going to.
    const until = Date.now() + 3_000;
    while (Date.now() < until) {
      expect(
        pages().some((p) => /splash/.test(p.url())),
        "no intro once Skip the splash screen is chosen",
      ).toBe(false);
      await shown.waitForTimeout(250);
    }
    await browser.close().catch(() => {});
  } finally {
    again.stop();
  }
});
