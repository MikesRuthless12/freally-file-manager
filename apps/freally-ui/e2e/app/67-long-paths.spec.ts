/**
 * A destination too long for Windows (owner, 2026-11-21: "what happens if
 * there is too long of a path from one place to another, is there an option
 * to shorten the path name before copying to Windows or the ability to
 * change the option for Windows to long paths? or both?"): every choice of
 * Settings ▸ Transfer ▸ "Paths too long for Windows", picked in Settings and
 * kept by Apply, then a copy whose one file lands past 259 characters:
 *   - Keep them long: the file is there under its own name;
 *   - Shorten the file name to fit: the name shortened, its start and its
 *     extension kept, the whole path within 259;
 *   - Skip the file and say why: the error prompt says the path is too long,
 *     the rest of the folder is copied.
 * And Windows' own long paths: Settings says whether they are on (turning
 * them on needs Windows' permission prompt: a Live-To-Do row).
 */

import { mkdirSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type { Page } from "@playwright/test";

import { drop, expect, invoke, paths, test } from "./fixtures";
import { ended } from "./tree";

type Settings = Record<string, unknown>;

const LONG_NAME = `${"a-very-long-file-name-".repeat(9)}.txt`;

async function openTransfer(page: Page) {
  await page.locator("footer").getByRole("button", { name: /settings/i }).click();
  const modal = page.getByRole("dialog").filter({ hasText: "Settings" }).first();
  await expect(modal).toBeVisible();
  const tab = modal.locator(".tabs button").filter({ hasText: /^\s*Transfer\s*$/ });
  await tab.click();
  await expect(tab).toHaveClass(/active/);
  return modal;
}

/** Drop `src` and copy it into `out`; the job, once it has ended. */
async function copyInto(page: Page, pickers: { answer: (p: string) => Promise<void> }, src: string, out: string) {
  await drop(page, [src]);
  const dialog = page.getByRole("dialog").filter({ hasText: "Transfer dropped items" });
  await expect(dialog).toBeVisible();
  await pickers.answer(out);
  await dialog.getByRole("button", { name: "Pick destination" }).click();
  await dialog.getByRole("button", { name: "Start copying" }).click();
  await expect(dialog).toBeHidden();
}

test("long paths: kept long, shortened to fit, or skipped with why, as Settings says @transfer.long-paths", async ({
  page,
  pickers,
}) => {
  test.setTimeout(120_000);
  const base = paths("long-paths").dest;
  rmSync(base, { recursive: true, force: true });
  const src = join(base, "Deep");
  mkdirSync(src, { recursive: true });
  writeFileSync(join(src, LONG_NAME), "long\n");
  writeFileSync(join(src, "short.txt"), "short\n");

  const original = await invoke<Settings>(page, "get_settings");
  try {
    for (const [choice, label] of [
      ["win32-long-path", "Keep them long"],
      ["truncate", "Shorten the file name to fit"],
      ["reject", "Skip the file and say why"],
    ] as const) {
      const modal = await openTransfer(page);
      const select = modal.getByTestId("settings-long-paths");
      await select.scrollIntoViewIfNeeded();
      await select.selectOption({ label });
      await modal.getByRole("button", { name: "OK", exact: true }).click();
      await expect(modal).toBeHidden();
      const saved = await invoke<{ pathTranslation: { longPathStrategy: string } }>(page, "get_settings");
      expect(saved.pathTranslation.longPathStrategy).toBe(choice);

      // `<out>\Deep\<the long name>` is past 259 characters.
      const out = join(base, "out", choice, "d".repeat(60));
      mkdirSync(out, { recursive: true });
      expect(join(out, "Deep", LONG_NAME).length).toBeGreaterThan(259);
      await copyInto(page, pickers, src, out);

      if (choice === "reject") {
        const prompt = page.getByRole("alertdialog").filter({ hasText: "A transfer failed" });
        await expect(prompt).toBeVisible({ timeout: 30_000 });
        await expect(prompt).toContainText("Path too long for Windows");
        await prompt.getByRole("button", { name: "Skip", exact: true }).click();
        await expect(prompt).toBeHidden();
      }
      await ended(page, src, 60_000, out);
      const names = readdirSync(join(out, "Deep")).sort();
      if (choice === "win32-long-path") {
        expect(names).toEqual([LONG_NAME, "short.txt"].sort());
      } else if (choice === "truncate") {
        expect(names).toHaveLength(2);
        const short = names.find((n) => n !== "short.txt")!;
        expect(short, "shortened").not.toBe(LONG_NAME);
        expect(short.startsWith("a-very-long-file-name-")).toBe(true);
        expect(short.endsWith(".txt")).toBe(true);
        expect(join(out, "Deep", short).length).toBeLessThanOrEqual(259);
      } else {
        expect(names, "only the file that fits").toEqual(["short.txt"]);
      }
    }

    // Windows' own long paths: Settings says whether they are on.
    const status = await invoke<{ supported: boolean; enabled: boolean }>(page, "long_paths_status");
    const modal = await openTransfer(page);
    const state = modal.getByTestId("settings-windows-long-paths-state");
    await state.scrollIntoViewIfNeeded();
    await expect(state).toHaveText(status.enabled ? "On" : "Off");
    await expect(modal.getByTestId("settings-windows-long-paths")).toHaveCount(status.enabled ? 0 : 1);
    await page.keyboard.press("Escape");
    await expect(modal).toBeHidden();
  } finally {
    await page.keyboard.press("Escape").catch(() => {});
    await invoke(page, "update_settings", { dto: original });
  }
});
