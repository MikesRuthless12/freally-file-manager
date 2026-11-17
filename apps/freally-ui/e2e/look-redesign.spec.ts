/**
 * The redesign mockup (`mockups/redesign.html`), photographed in both
 * themes for the owner before the real window is rebuilt.
 *
 *     REDESIGN_SHOTS=v1 pnpm exec playwright test e2e/look-redesign.spec.ts --project=chromium
 */

import { mkdirSync } from "node:fs";

import { test } from "@playwright/test";

const OUT = "../../target/visual";
const label = process.env.REDESIGN_SHOTS ?? "";

for (const theme of ["dark", "light"] as const)
  test(`the redesign mockup, ${theme}`, async ({ page }) => {
    test.skip(!label, "set REDESIGN_SHOTS=<label>");
    await page.setViewportSize({ width: 1240, height: 1900 });
    await page.goto("/mockups/redesign.html");
    await page.evaluate((t) => document.documentElement.setAttribute("data-theme", t), theme);
    await page.waitForTimeout(300);
    mkdirSync(OUT, { recursive: true });
    await page.screenshot({ path: `${OUT}/redesign-${label}-${theme}.png`, fullPage: true });
  });
