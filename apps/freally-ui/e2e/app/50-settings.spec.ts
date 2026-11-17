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

/** Apply, when there is anything to save, and whether the change then reached the store. */
async function applied(page: Page, modal: Locator, before: string): Promise<boolean> {
  const apply = modal.getByRole("button", { name: "Apply", exact: true });
  if (!(await apply.isEnabled())) return false;
  // It can settle disabled between the look and the click (the draft already
  // matches what is saved): a short wait, not the 15 s default.
  if (!(await apply.click({ timeout: 2_000 }).then(() => true).catch(() => false))) return false;
  return expect
    .poll(() => stored(page), { timeout: 3_000 })
    .not.toBe(before)
    .then(() => true)
    .catch(() => false);
}

/** Apply whatever is unsaved; nothing when nothing is. */
async function applyAny(modal: Locator) {
  const apply = modal.getByRole("button", { name: "Apply", exact: true });
  if (await apply.isEnabled()) await apply.click({ timeout: 2_000 }).catch(() => {});
}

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
  const early: string[] = [];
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
      // Nothing is saved until Apply (the fleet's Settings bar).
      await page.waitForTimeout(150);
      if ((await stored(page)) !== before) early.push(`${tabName} › ${label}`);
      const changed = await applied(page, modal, before);
      await box.setChecked(was);
      await applyAny(modal);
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
        // The store as the last Apply left it: each option is held to "not
        // saved until Apply" against that, not against the first.
        const prior = await stored(page);
        await select.selectOption(value);
        await page.waitForTimeout(100);
        if ((await stored(page)) !== prior) early.push(`${tabName} › ${label} = ${value}`);
        reached = (await applied(page, modal, prior)) || reached;
      }
      await select.selectOption(original);
      await applyAny(modal);
      await expect.poll(() => stored(page), { message: `${tabName} › ${label}: put back` }).toBe(before);
      (reached ? worked : unwired).push(`${tabName} › ${label} (select)`);
    }
  }
  console.log(`settings sweep: ${worked.length} controls worked both ways, each saved only by Apply`);
  expect(early, "controls whose change was saved before Apply").toEqual([]);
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
  // "General", with the unsaved-change dot when a language was chosen.
  await expect(sheet.locator(".tabs button").first()).toHaveText(/^\s*General\b/);
  await expect(page.locator("footer")).toContainText("History");
  void modal;
  await page.keyboard.press("Escape");
});

test("settings: nothing is saved until Apply or OK; Cancel, Escape and Restore Defaults @settings.bar", async ({ page }) => {
  type Stored = { general: { minimizeToTray: boolean; theme: string }; transfer: { verify: string } };
  const read = () => invoke<Stored>(page, "get_settings");
  const original = await read();
  const was = original.general.minimizeToTray;
  try {
    let modal = await openSettings(page);
    const bar = modal.locator(".settings-bar");
    const apply = bar.getByRole("button", { name: "Apply", exact: true });
    await expect(bar.getByRole("button", { name: "Restore Defaults" })).toBeVisible();
    await expect(bar.getByRole("button", { name: "OK", exact: true })).toBeVisible();
    await expect(bar.getByRole("button", { name: "Cancel", exact: true })).toBeVisible();
    await expect(apply, "nothing to apply yet").toBeDisabled();

    // A change: shown, marked on its tab, not saved; Cancel puts it back.
    const tray = modal.getByLabel("Minimize to tray on close");
    await tray.setChecked(!was);
    await expect(apply).toBeEnabled();
    await expect(modal.locator(".tabs button.active .unsaved-dot")).toBeVisible();
    expect((await read()).general.minimizeToTray, "not saved before Apply").toBe(was);
    await bar.getByRole("button", { name: "Cancel", exact: true }).click();
    await expect(modal).toBeHidden();
    expect((await read()).general.minimizeToTray, "Cancel saves nothing").toBe(was);
    modal = await openSettings(page);
    await expect(modal.getByLabel("Minimize to tray on close"), "and the dialog shows it as it was").toBeChecked({ checked: was });

    // Escape is Cancel, the theme shown while choosing going back too.
    const theme = modal.getByLabel("Theme").first();
    const shown = await page.locator("html").getAttribute("data-theme");
    await theme.selectOption(original.general.theme === "dark" ? "light" : "dark");
    await expect(page.locator("html")).not.toHaveAttribute("data-theme", shown ?? "");
    await page.keyboard.press("Escape");
    await expect(modal).toBeHidden();
    await expect(page.locator("html")).toHaveAttribute("data-theme", shown ?? "");
    expect((await read()).general.theme).toBe(original.general.theme);

    // Apply saves and stays open; OK saves and closes.
    modal = await openSettings(page);
    await modal.getByLabel("Minimize to tray on close").setChecked(!was);
    await modal.locator(".settings-bar").getByRole("button", { name: "Apply", exact: true }).click();
    await expect.poll(async () => (await read()).general.minimizeToTray).toBe(!was);
    await expect(modal).toBeVisible();
    await modal.getByLabel("Minimize to tray on close").setChecked(was);
    await modal.locator(".settings-bar").getByRole("button", { name: "OK", exact: true }).click();
    await expect(modal).toBeHidden();
    await expect.poll(async () => (await read()).general.minimizeToTray).toBe(was);

    // Restore Defaults: the open tab only, as an unsaved change.
    modal = await openSettings(page);
    await modal.locator(".tabs button").filter({ hasText: /^\s*Transfer\s*$/ }).click();
    const verify = modal.getByLabel("Verify after copy");
    const verifyWas = await verify.inputValue();
    const other = (await verify.locator("option").evaluateAll((os) => os.map((o) => (o as HTMLOptionElement).value))).find(
      (v) => v !== "off",
    )!;
    await verify.selectOption(other);
    await modal.locator(".settings-bar").getByRole("button", { name: "Apply", exact: true }).click();
    await expect.poll(async () => (await read()).transfer.verify).toBe(other);
    await modal.locator(".settings-bar").getByRole("button", { name: "Restore Defaults" }).click();
    await expect(verify).toHaveValue("off");
    expect((await read()).transfer.verify, "Restore Defaults saves nothing by itself").toBe(other);
    await modal.locator(".settings-bar").getByRole("button", { name: "OK", exact: true }).click();
    await expect.poll(async () => (await read()).transfer.verify).toBe("off");
    void verifyWas;
  } finally {
    await page.keyboard.press("Escape").catch(() => {});
    await invoke(page, "update_settings", { dto: original });
  }
});
