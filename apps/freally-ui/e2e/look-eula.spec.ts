/**
 * The first-run EULA form, photographed in both themes, for the owner
 * (2026-11-17: "ensure that my EULA form for this app has the same green
 * buttons as the "Freally Bugs" kit does for the eula forms").
 *
 *     EULA_SHOTS=before pnpm exec playwright test e2e/look-eula.spec.ts --project=chromium
 *
 * Pictures land in `target/visual/eula-<label>-<theme>.png`.
 */

import { mkdirSync } from "node:fs";

import { NO_CURSOR, test } from "./fixtures/test";

const OUT = "../../target/visual";
const label = process.env.EULA_SHOTS ?? "";

const AGREEMENT = [
  "# Freally File Manager — End User License Agreement",
  "",
  "**Please read this agreement.** By pressing *I Agree* you accept it.",
  "",
  "## 1. The licence",
  "",
  ...Array.from({ length: 40 }, (_, i) => `- Clause ${i + 1}: the software is provided as is, without warranty of any kind.`),
].join("\n");

for (const theme of ["dark", "light"] as const)
  test.describe(`the EULA form, ${theme}`, () => {
    test.skip(!label, "set EULA_SHOTS=<label> to photograph the EULA form");
    test.use({ colorScheme: theme, viewport: { width: 1120, height: 720 } });

    test("unread, then read to its end", async ({ page, tauri }) => {
      void tauri; // the mocked bridge, installed before the page loads
      await page.addInitScript((text) => {
        const mock = (window as unknown as { __freally_e2e__?: { setHandler(c: string, f: () => unknown): void } })
          .__freally_e2e__;
        mock?.setHandler("eula_status", () => ({ version: "1.0", text, accepted: false }));
      }, AGREEMENT);
      await page.goto("/");
      const agree = page.getByRole("button", { name: "I Agree" });
      await agree.waitFor();
      mkdirSync(OUT, { recursive: true });
      await page.waitForTimeout(400);
      await page.screenshot({ path: `${OUT}/eula-${label}-${theme}-unread.png`, style: NO_CURSOR });
      await page.getByLabel("End User License Agreement").last().focus();
      await page.keyboard.press("End");
      await page.waitForTimeout(400);
      await page.screenshot({ path: `${OUT}/eula-${label}-${theme}-read.png`, style: NO_CURSOR });
    });
  });
