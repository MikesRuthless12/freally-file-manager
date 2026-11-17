/**
 * The dialogs that painted their own colours (found 2026-11-17, the owner:
 * "there was one modal you went to where the text was light colored and it
 * didn't show all the options"): the Sync drawer with its Add pair form, the
 * repository wizard, and the Task center, photographed in both themes.
 *
 * Skipped unless `DIALOG_SHOTS=<label>` names the set (`before`, `after`):
 *
 *     DIALOG_SHOTS=before pnpm exec playwright test e2e/look-dialogs.spec.ts --project=chromium
 *
 * Pictures land in `target/visual/dialogs-<label>-<surface>-<theme>.png`.
 */

import { mkdirSync } from "node:fs";

import type { Page } from "@playwright/test";

import { fullSettings } from "./fixtures/settings";
import { NO_CURSOR, test } from "./fixtures/test";

const OUT = "../../target/visual";
const label = process.env.DIALOG_SHOTS ?? "";

async function shot(page: Page, name: string) {
  mkdirSync(OUT, { recursive: true });
  await page.waitForTimeout(450);
  await page.screenshot({ path: `${OUT}/dialogs-${label}-${name}.png`, style: NO_CURSOR });
}

for (const theme of ["dark", "light"] as const)
  test.describe(`the dialogs that painted their own colours, ${theme}`, () => {
    test.skip(!label, "set DIALOG_SHOTS=<label> to photograph the dialogs");
    test.use({ colorScheme: theme, viewport: { width: 1280, height: 800 } });

    test("Sync with its Add pair form, the repository wizard, the Task center", async ({ page, tauri }) => {
      await page.goto("/");
      await page.getByText(/drop files or folders/i).first().waitFor();
      await tauri.handleValue("get_settings", fullSettings());
      await tauri.handleValue("list_sync_pairs", [
        {
          id: "p1",
          label: "Documents ↔ NAS",
          left: "C:/Users/me/Documents",
          right: "N:/Backup/Documents",
          mode: "two-way",
          running: false,
          liveMirror: false,
          lastRunAt: null,
          lastRunSummary: "+12 / −0 / !0",
        },
      ]);
      await tauri.handleValue("tasks_list", [
        {
          id: 1,
          kind: "compact",
          label: "Compacting the repository",
          state: "running",
          progress: 0.42,
          detail: "pack 12 of 28",
          startedAtMs: Date.now() - 4000,
          finishedAtMs: null,
          error: null,
        },
      ]);

      // Sync, its Add pair form open, its mode menu showing.
      await page.locator("footer").getByRole("button", { name: /^Sync$/ }).first().click();
      const sync = page.getByRole("dialog", { name: "Two-way sync" });
      await sync.getByRole("button", { name: "Add pair" }).click();
      await shot(page, `sync-${theme}`);
      await page.keyboard.press("Escape");
      await page.waitForTimeout(350);

      // The repository wizard, over the Library.
      await page.locator("footer").getByRole("button", { name: /^Library$/ }).first().click();
      await page.locator(".repo-switch").first().click();
      // The mocked bridge opens the wizard only where the store answers; the
      // picture is taken either way, for the Library's own colours.
      const wizard = page.getByRole("dialog", { name: "Connect repository" });
      if (await wizard.isVisible({ timeout: 3_000 }).catch(() => false))
        await wizard.getByRole("button", { name: "Create new" }).click().catch(() => {});
      await shot(page, `repository-wizard-${theme}`);
      await page.keyboard.press("Escape");
      await page.keyboard.press("Escape");
      await page.waitForTimeout(350);

      // The Task center.
      await page.locator("footer").getByRole("button", { name: /^Tasks$/ }).first().click();
      await shot(page, `task-center-${theme}`);
      await page.keyboard.press("Escape");
    });
  });
