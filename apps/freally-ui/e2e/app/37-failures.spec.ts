/**
 * A copy with a file it cannot read: the error prompt (Retry, then Skip),
 * the rest of the tree still copied, the failure in the Error log (exported
 * as CSV and as text, then cleared), and the History row's own remedies:
 * Export failed, and Retry failed once the file can be read again.
 *
 * The file is made unreadable with Windows' own access list (`icacls /deny`,
 * on the spec's scratch file only) and given back in `finally`.
 */

import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type { Page } from "@playwright/test";

import { drop, expect, paths, test } from "./fixtures";
import { ended } from "./tree";

const user = process.env.USERNAME ?? "";
const deny = (file: string) => execFileSync("icacls", [file, "/deny", `${user}:(R)`], { stdio: "ignore", windowsHide: true });
const allow = (file: string) => execFileSync("icacls", [file, "/remove:d", user], { stdio: "ignore", windowsHide: true });
const toast = (page: Page, text: string | RegExp) => page.locator(".toast").filter({ hasText: text }).last();

test("failures: an unreadable file prompts, is skipped, logged, exported, and retried once readable @copy.failures", async ({
  page,
  pickers,
}) => {
  test.setTimeout(120_000);
  test.skip(process.platform !== "win32" || !user, "the access list is Windows' own");
  const base = paths("failures").dest;
  const src = join(base, "Locked");
  const out = join(base, "out");
  const locked = join(src, "locked.txt");
  if (existsSync(locked)) allow(locked);
  rmSync(base, { recursive: true, force: true });
  mkdirSync(src, { recursive: true });
  mkdirSync(out, { recursive: true });
  writeFileSync(join(src, "ok1.txt"), "one\n");
  writeFileSync(join(src, "ok2.txt"), "two\n");
  writeFileSync(locked, "locked away\n");
  deny(locked);
  try {
    await drop(page, [src]);
    const dialog = page.getByRole("dialog").filter({ hasText: "Transfer dropped items" });
    await expect(dialog).toBeVisible();
    await pickers.answer(out);
    await dialog.getByRole("button", { name: "Pick destination" }).click();
    await dialog.getByRole("button", { name: "Start copying" }).click();
    await expect(dialog).toBeHidden();

    // The prompt names the file; Retry asks again (still unreadable), Skip moves on.
    const prompt = page.getByRole("alertdialog").filter({ hasText: "A transfer failed" });
    await expect(prompt).toBeVisible({ timeout: 30_000 });
    await expect(prompt).toContainText("locked.txt");
    await prompt.getByRole("button", { name: "Retry", exact: true }).click();
    await expect(prompt).toBeVisible();
    await expect(prompt).toContainText("locked.txt");
    await prompt.getByRole("button", { name: "Skip", exact: true }).click();
    await expect(prompt).toBeHidden();

    const job = await ended(page, src);
    expect(["succeeded", "failed"]).toContain(job.state);
    expect(readFileSync(join(out, "Locked", "ok1.txt"), "utf8")).toBe("one\n");
    expect(readFileSync(join(out, "Locked", "ok2.txt"), "utf8")).toBe("two\n");
    expect(existsSync(join(out, "Locked", "locked.txt")), "the unreadable file never landed").toBe(false);

    // The Error log has it: exported both ways, then cleared.
    await page.locator("footer").getByRole("button", { name: "Error log" }).click();
    const log = page.getByRole("complementary", { name: "Error log" });
    await expect(log).toBeVisible();
    await expect(log).toContainText("locked.txt");
    for (const [label, ext] of [
      ["Export CSV", "csv"],
      ["Export text", "txt"],
    ] as const) {
      const file = join(base, `errors.${ext}`);
      await pickers.answer(file);
      await log.getByRole("button", { name: label }).click();
      await expect(toast(page, "Error log exported")).toBeVisible();
      await expect.poll(() => existsSync(file)).toBe(true);
      expect(readFileSync(file, "utf8")).toContain("locked.txt");
    }
    await log.getByRole("button", { name: "Clear log" }).click();
    await expect(log).toContainText("No errors logged");
    await page.keyboard.press("Escape");
    await expect(log).toBeHidden();

    // History: the failed list exported, then retried once readable.
    allow(locked);
    await page.locator("footer").getByRole("button", { name: "History" }).click();
    const history = page.getByRole("complementary", { name: "History" });
    await expect(history).toBeVisible();
    const row = history
      .getByRole("row")
      .filter({ hasText: "Locked" })
      .filter({ has: page.getByRole("cell", { name: "Copy", exact: true }) })
      .first();
    const failedList = join(base, "failed.csv");
    await pickers.answer(failedList);
    await row.getByRole("button", { name: "Export failed" }).click();
    await expect(toast(page, "Failed list exported")).toBeVisible();
    await expect.poll(() => existsSync(failedList)).toBe(true);
    expect(readFileSync(failedList, "utf8")).toContain("locked.txt");

    // Elevate all: the list of paths it would ask UAC for is read and shown
    // first; answered No here, so no UAC is ever raised (that is a
    // Live-To-Do row).
    await pickers.answer(false);
    await row.getByRole("button", { name: "Elevate all" }).click();
    await page.waitForTimeout(500);

    await row.getByRole("button", { name: "Retry failed" }).click();
    await expect(toast(page, "Re-queued 1 failed file(s)")).toBeVisible();
    await expect.poll(() => existsSync(join(out, "Locked", "locked.txt")), { timeout: 30_000 }).toBe(true);
    await expect.poll(() => readFileSync(join(out, "Locked", "locked.txt"), "utf8")).toBe("locked away\n");
  } finally {
    if (existsSync(locked)) allow(locked);
  }
});
