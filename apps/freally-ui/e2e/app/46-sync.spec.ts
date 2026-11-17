/**
 * Two-way sync, end to end: a pair added (its left folder from the picker,
 * its right typed), every mode offered, the pair run until both sides hold
 * the same files, the live mirror carrying a new file across on its own,
 * and the pair removed. Its folders are the spec's own.
 */

import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { expect, invoke, paths, test } from "./fixtures";

test("sync: a pair added, run, live-mirrored and removed @sync.pair", async ({ page, pickers }) => {
  test.setTimeout(120_000);
  const base = paths("sync").dest;
  const left = join(base, "left");
  const right = join(base, "right");
  rmSync(base, { recursive: true, force: true });
  mkdirSync(join(left, "notes"), { recursive: true });
  mkdirSync(right, { recursive: true });
  writeFileSync(join(left, "one.txt"), "one\n");
  writeFileSync(join(left, "two.txt"), "two\n".repeat(500));
  writeFileSync(join(left, "notes", "three.md"), "# three\n");

  await page.locator("footer").getByRole("button", { name: "Sync" }).click();
  const drawer = page.getByRole("dialog", { name: "Two-way sync" });
  await expect(drawer).toBeVisible();
  await expect(drawer).toContainText("No sync pairs configured yet");

  await drawer.getByRole("button", { name: "Add pair" }).click();
  await drawer.getByPlaceholder("e.g. Documents ↔ NAS").fill("Leg pair");
  await pickers.answer(left);
  await drawer.getByRole("button", { name: "…" }).first().click();
  await expect(drawer.getByPlaceholder("Pick or paste an absolute path").first()).toHaveValue(left);
  await drawer.getByPlaceholder("Pick or paste an absolute path").nth(1).fill(right);
  const mode = drawer.getByRole("combobox");
  for (const value of ["mirror-left-to-right", "mirror-right-to-left", "contribute-left-to-right", "two-way"])
    await mode.selectOption(value);
  await drawer.getByRole("button", { name: "Save pair" }).click();

  const pair = drawer.getByRole("listitem").filter({ hasText: "Leg pair" });
  await expect(pair).toBeVisible();
  await expect(pair).toContainText("Never run");
  await expect(pair).toContainText("Two-way");

  // Run: both sides hold the same three files.
  await pair.getByRole("button", { name: "Run now" }).click();
  await expect(pair).toContainText("+3 / −0 / !0", { timeout: 30_000 });
  for (const rel of ["one.txt", "two.txt", join("notes", "three.md")])
    expect(readFileSync(join(right, rel), "utf8"), rel).toBe(readFileSync(join(left, rel), "utf8"));

  // The live mirror: a file written on the left reaches the right unasked.
  await pair.getByRole("button", { name: "Start live mirror" }).click();
  await expect(pair.getByText("Watching", { exact: true })).toBeVisible();
  const live = await invoke<unknown[]>(page, "list_live_mirrors");
  expect(live.length, "the bridge lists the mirror running").toBe(1);
  writeFileSync(join(left, "four.txt"), "four\n");
  await expect.poll(() => existsSync(join(right, "four.txt")), { timeout: 30_000 }).toBe(true);
  expect(readFileSync(join(right, "four.txt"), "utf8")).toBe("four\n");
  await pair.getByRole("button", { name: "Stop live mirror" }).click();
  await expect(pair.getByRole("button", { name: "Start live mirror" })).toBeVisible();
  await expect(pair.getByText("Watching", { exact: true })).toBeHidden();

  // Removed, after the app's own question; the folders untouched.
  await pickers.answer(true);
  await pair.getByRole("button", { name: "Remove" }).click();
  await expect(drawer).toContainText("No sync pairs configured yet");
  expect(existsSync(join(right, "one.txt"))).toBe(true);
});
