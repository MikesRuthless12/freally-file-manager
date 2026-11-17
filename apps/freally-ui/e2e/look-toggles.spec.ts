/**
 * TOGGLES UNDER THE POINTER (roadmap 17.5j): the four looks photographed
 * with a real pointer, both themes, so the owner can judge them: Settings'
 * tabs and checkboxes, off, off under the pointer, on, on under the pointer.
 *
 * Skipped unless `TOGGLE_SHOTS=<label>` names the set (`before`, `after`):
 *
 *     TOGGLE_SHOTS=after pnpm exec playwright test e2e/look-toggles.spec.ts --project=chromium
 *
 * Pictures land in `target/visual/toggles-<label>-<what>-<theme>.png`.
 */

import { mkdirSync } from "node:fs";

import type { Locator, Page } from "@playwright/test";

import { fullSettings } from "./fixtures/settings";
import { NO_CURSOR, test } from "./fixtures/test";

const OUT = "../../target/visual";
const label = process.env.TOGGLE_SHOTS ?? "";

async function shot(page: Page, what: string, theme: string, clip: Locator) {
  mkdirSync(OUT, { recursive: true });
  await clip.screenshot({ path: `${OUT}/toggles-${label}-${what}-${theme}.png`, style: NO_CURSOR });
}

for (const theme of ["dark", "light"] as const) {
  test.describe(`the toggles, ${theme}`, () => {
    test.skip(!label, "set TOGGLE_SHOTS=<label> to photograph the toggles");
    test.use({ colorScheme: theme, viewport: { width: 1280, height: 800 }, deviceScaleFactor: 2 });

    test("Settings: its tabs and its checkboxes, at rest and under the pointer", async ({ page, tauri }) => {
      await page.goto("/");
      await page.getByText(/drop files or folders/i).first().waitFor({ timeout: 15_000 });
      await tauri.handleValue("get_settings", fullSettings());
      await tauri.handleValue("list_profiles", []);
      await page.getByRole("button", { name: /settings/i }).first().click();
      const modal = page.getByRole("dialog").first();
      await modal.waitFor({ state: "visible", timeout: 10_000 });
      await page.waitForTimeout(400);
      await shot(page, "settings", theme, modal);

      // An inactive tab under the pointer: white.
      const tabs = modal.locator(".tabs button");
      const off = tabs.nth(1);
      await off.hover();
      await page.waitForTimeout(200);
      await shot(page, "tab-off-hover", theme, modal.locator(".tabs").first());

      // The active tab under the pointer: still green.
      await tabs.first().hover();
      await page.waitForTimeout(200);
      await shot(page, "tab-on-hover", theme, modal.locator(".tabs").first());

      // A checkbox off, then under the pointer, then on under the pointer.
      const boxes = modal.locator("input[type='checkbox']");
      const count = await boxes.count();
      for (let at = 0; at < count; at += 1) {
        const box = boxes.nth(at);
        if (!(await box.isVisible()) || (await box.isDisabled()) || (await box.isChecked())) continue;
        const row = box.locator("xpath=ancestor::label[1]");
        const frame = (await row.count()) ? row : box;
        await box.hover();
        await page.waitForTimeout(200);
        await shot(page, "checkbox-off-hover", theme, frame);
        await box.check();
        await page.waitForTimeout(200);
        await shot(page, "checkbox-on-hover", theme, frame);
        await page.mouse.move(2, 2);
        await page.waitForTimeout(200);
        await shot(page, "checkbox-on", theme, frame);
        await box.uncheck();
        await page.waitForTimeout(200);
        await shot(page, "checkbox-off", theme, frame);
        break;
      }
    });
  });
}
