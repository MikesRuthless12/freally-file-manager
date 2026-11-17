/**
 * EVERY THEME SEEN (roadmap 17.5g): the main window, every footer drawer
 * and Settings photographed in both themes at DPR 1 and 2, in Arabic
 * (right to left) and under reduced motion, to be looked at. The skins'
 * columns join when the playbook's skins scene lands (17.5d).
 *
 * Skipped unless `THEME_SHOTS=<label>` names the set:
 *
 *     THEME_SHOTS=after pnpm exec playwright test e2e/look-themes.spec.ts --project=chromium
 *
 * Pictures land in `target/visual/themes-<label>-<surface>-<theme>-<dpr>x.png`.
 */

import { mkdirSync } from "node:fs";

import type { Page } from "@playwright/test";

import { fullSettings } from "./fixtures/settings";
import { NO_CURSOR, test } from "./fixtures/test";

const OUT = "../../target/visual";
const label = process.env.THEME_SHOTS ?? "";

async function shot(page: Page, name: string) {
  mkdirSync(OUT, { recursive: true });
  // Let each drawer's or modal's move finish (the longest, a panel, is 320 ms).
  await page.waitForTimeout(450);
  await page.screenshot({ path: `${OUT}/themes-${label}-${name}.png`, style: NO_CURSOR });
}

const DRAWERS = [
  ["totals", /^Totals$/],
  ["history", /^History$/],
  ["sync", /^Sync$/],
  ["library", /^Library$/],
  ["tasks", /^Tasks$/],
] as const;

for (const theme of ["dark", "light"] as const)
  for (const dpr of [1, 2] as const)
    test.describe(`every surface, ${theme}, ${dpr}x`, () => {
      test.skip(!label, "set THEME_SHOTS=<label> to photograph every theme");
      test.use({ colorScheme: theme, viewport: { width: 1280, height: 800 }, deviceScaleFactor: dpr });

      test("the main window, the drawers and Settings", async ({ page, tauri }) => {
        await page.goto("/");
        await page.getByText(/drop files or folders/i).first().waitFor();
        await tauri.handleValue("get_settings", fullSettings());
        await tauri.handleValue("list_profiles", []);
        const suffix = `${theme}-${dpr}x`;
        await shot(page, `main-${suffix}`);
        for (const [name, button] of DRAWERS) {
          await page.locator("footer").getByRole("button", { name: button }).first().click();
          await shot(page, `${name}-${suffix}`);
          await page.keyboard.press("Escape");
          await page.waitForTimeout(350);
        }
        await page.locator("footer").getByRole("button", { name: /settings/i }).click();
        await shot(page, `settings-${suffix}`);
        await page.keyboard.press("Escape");
      });
    });

test.describe("right to left and reduced motion", () => {
  test.skip(!label, "set THEME_SHOTS=<label> to photograph every theme");
  test.use({ colorScheme: "dark", viewport: { width: 1280, height: 800 }, reducedMotion: "reduce" });

  test("Arabic, with no moves", async ({ page, tauri }) => {
    await page.goto("/");
    await page.getByText(/drop files or folders/i).first().waitFor();
    await tauri.handleValue("get_settings", fullSettings());
    await tauri.handleValue("list_profiles", []);
    await page.locator("footer").getByRole("button", { name: /settings/i }).click();
    const language = page.getByRole("dialog").getByLabel("Language").first();
    const codes = await language.locator("option").evaluateAll((os) => os.map((o) => (o as HTMLOptionElement).value));
    test.skip(!codes.includes("ar"), "the mocked bridge offers no Arabic table");
    await language.selectOption("ar");
    await page.waitForTimeout(400);
    await shot(page, "settings-ar-rtl-reduced");
    await page.keyboard.press("Escape");
    await shot(page, "main-ar-rtl-reduced");
    await page.locator("footer").getByRole("button").nth(1).click();
    await shot(page, "drawer-ar-rtl-reduced");
  });
});
