/**
 * Settings, every tab, and THE SWEEP over every checkbox and select in it:
 * each worked both ways (every option of a select) and the change read
 * back from the app's own store (`get_settings`), then put back as it was.
 * A control whose change never reaches the store is unwired: the test
 * names it.
 *
 * ⛔ Left out, by name, because they act on the machine outside the leg's
 * scratch profile (each a `Live-To-Do-List.md` row): Start at login (the
 * machine's login items), Explorer's own copy handler and the shell's
 * menus. The language has its own test (the words of every later spec are
 * English).
 */

import type { Locator, Page } from "@playwright/test";

import { expect, invoke, test } from "./fixtures";

const MACHINE = /at login|Explorer|context menu|copy handler|shell extension|takeover|default copy/i;

async function openSettings(page: Page) {
  await page.locator("footer").getByRole("button", { name: /settings/i }).click();
  const modal = page.getByRole("dialog").filter({ hasText: "Settings" }).first();
  await expect(modal).toBeVisible();
  await expect(modal.locator(".tabs button").first()).toBeVisible();
  return modal;
}

/** What the app keeps: its settings, and the ffmpeg preference it keeps beside them. */
const stored = async (page: Page) =>
  JSON.stringify([
    await invoke<Record<string, unknown>>(page, "get_settings"),
    await invoke<Record<string, unknown>>(page, "merge_ffmpeg_prefs_get").catch(() => null),
  ]);

/**
 * ⚠ Known holes, each named in the roadmap, printed on every run and never
 * a silent pass: a control that is not in this list and does not reach the
 * store fails the sweep.
 */
const KNOWN_UNWIRED: Record<string, string> = {
  "Forensic chain-of-custody › Sign every new job by default":
    "the forensic tab is a placeholder: its switches live in the component only (roadmap 17.5t)",
  "Forensic chain-of-custody › Show manifest after each completed job":
    "the forensic tab is a placeholder: its switches live in the component only (roadmap 17.5t)",
};

/** Tabs that are one-off actions, not settings: their controls are never stored. */
const ACTION_TABS = /sanitize/i;

async function labelOf(control: Locator): Promise<string> {
  return control.evaluate((el) => {
    const label = el.closest("label") ?? (el.id ? document.querySelector(`label[for="${el.id}"]`) : null);
    return (label?.textContent ?? el.getAttribute("aria-label") ?? el.getAttribute("name") ?? "").trim().replace(/\s+/g, " ");
  });
}

test("settings: every tab opens its own pane @settings.tabs", async ({ page }) => {
  const modal = await openSettings(page);
  const tabs = modal.locator(".tabs button");
  const count = await tabs.count();
  expect(count).toBeGreaterThan(15);
  for (let i = 0; i < count; i += 1) {
    const tab = tabs.nth(i);
    const name = (await tab.innerText()).trim();
    await tab.click();
    await expect(tab, name).toHaveClass(/active/);
    await expect(modal.locator(".tabpanel"), name).toBeVisible();
    await expect(modal.locator(".tabpanel"), name).not.toBeEmpty();
  }
  await page.keyboard.press("Escape");
  await expect(modal).toBeHidden();
});

test("settings: the sweep, every checkbox and select both ways, each read back from the store @settings.sweep", async ({
  page,
}) => {
  test.setTimeout(600_000);
  const modal = await openSettings(page);
  const tabs = modal.locator(".tabs button");
  const count = await tabs.count();
  const unwired: string[] = [];
  const worked: string[] = [];
  for (let i = 0; i < count; i += 1) {
    const tab = tabs.nth(i);
    const tabName = (await tab.innerText()).trim();
    if (ACTION_TABS.test(tabName)) continue;
    await tab.click();
    const panel = modal.locator(".tabpanel");
    await expect(panel).toBeVisible();

    const boxes = panel.locator("input[type='checkbox']");
    for (let b = 0; b < (await boxes.count()); b += 1) {
      const box = boxes.nth(b);
      if (!(await box.isVisible()) || (await box.isDisabled())) continue;
      const label = await labelOf(box);
      if (MACHINE.test(label)) continue;
      const before = await stored(page);
      const was = await box.isChecked();
      await box.setChecked(!was);
      const changed = await expect
        .poll(() => stored(page), { timeout: 3_000 })
        .not.toBe(before)
        .then(() => true)
        .catch(() => false);
      await box.setChecked(was);
      await expect.poll(() => stored(page), { message: `${tabName} › ${label}: put back` }).toBe(before);
      (changed ? worked : unwired).push(`${tabName} › ${label}`);
    }

    const selects = panel.locator("select");
    for (let s = 0; s < (await selects.count()); s += 1) {
      const select = selects.nth(s);
      if (!(await select.isVisible()) || (await select.isDisabled())) continue;
      const label = await labelOf(select);
      if (/language/i.test(label) || MACHINE.test(label)) continue;
      const original = await select.inputValue();
      const values = await select.locator("option").evaluateAll((os) =>
        os.map((o) => (o as HTMLOptionElement).value),
      );
      if (values.length < 2) continue;
      const before = await stored(page);
      let reached = false;
      for (const value of values) {
        if (value === original) continue;
        await select.selectOption(value);
        reached =
          reached ||
          (await expect
            .poll(() => stored(page), { timeout: 3_000 })
            .not.toBe(before)
            .then(() => true)
            .catch(() => false));
      }
      await select.selectOption(original);
      await expect.poll(() => stored(page), { message: `${tabName} › ${label}: put back` }).toBe(before);
      (reached ? worked : unwired).push(`${tabName} › ${label} (select)`);
    }
  }
  console.log(`settings sweep: ${worked.length} controls worked both ways and read back`);
  for (const known of unwired.filter((u) => u in KNOWN_UNWIRED))
    console.log(`settings sweep: KNOWN HOLE ${known} — ${KNOWN_UNWIRED[known]}`);
  expect(worked.length).toBeGreaterThan(10);
  expect(
    unwired.filter((u) => !(u in KNOWN_UNWIRED)),
    "controls whose change never reached the app's store",
  ).toEqual([]);
  await page.keyboard.press("Escape");
});

test("settings: the language changes every word, and back @settings.language", async ({ page }) => {
  const modal = await openSettings(page);
  // Found by its tab list, not its English title: the words change.
  const sheet = page.getByRole("dialog").filter({ has: page.locator(".tabs") }).first();
  await sheet.locator(".tabs button").first().click();
  // Found by what it offers, not by its label: the label changes language too.
  const language = sheet.locator("select:has(option[value='de']):has(option[value='en'])").first();
  try {
    await language.selectOption("de");
    await expect(sheet.locator(".tabs button").first()).not.toHaveText("General");
    await expect(page.locator("footer")).toContainText("Verlauf");
  } finally {
    // ⛔ English again whatever happened: every later spec reads English words.
    await language.selectOption("en").catch(() => {});
    await invoke(page, "get_settings").catch(() => {});
  }
  await expect(sheet.locator(".tabs button").first()).toHaveText("General");
  await expect(page.locator("footer")).toContainText("History");
  void modal;
  await page.keyboard.press("Escape");
});
