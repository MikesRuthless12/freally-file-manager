/**
 * A checksum file dropped on the window is verified (FFM-M08): every file
 * it names re-hashed against it. The file is written here the way
 * `sha256sum` writes one (`<hex>  <path>`), so the app is held to the format
 * other tools make, not only its own. Then one file is corrupted (same
 * length) and one deleted, and the drop names both.
 */

import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type { Page } from "@playwright/test";

import { drop, expect, paths, test } from "./fixtures";

async function verifyByDrop(page: Page, sidecar: string) {
  await drop(page, [sidecar]);
  const dialog = page.getByRole("dialog").filter({ hasText: /All files verified|Checksum verification failed/ });
  await expect(dialog).toBeVisible({ timeout: 20_000 });
  return dialog;
}

test("checksums: a sha256sum file dropped on the window verifies, then names a mismatch and a missing file @copy.sidecar-verify", async ({
  page,
}) => {
  const root = join(paths("sidecar").dest, "Checked");
  rmSync(root, { recursive: true, force: true });
  mkdirSync(join(root, "sub"), { recursive: true });
  const files: Record<string, string> = {
    "one.txt": "first file\n",
    "two.bin": "x".repeat(4096),
    "sub/three.txt": "third, in a folder\n",
  };
  const lines: string[] = [];
  for (const [rel, body] of Object.entries(files)) {
    writeFileSync(join(root, rel), body);
    lines.push(`${createHash("sha256").update(body).digest("hex")}  ${rel}`);
  }
  const sidecar = join(root, "Checked.sha256");
  writeFileSync(sidecar, `${lines.join("\n")}\n`);

  let dialog = await verifyByDrop(page, sidecar);
  await expect(dialog.getByRole("heading")).toHaveText("All files verified");
  await expect(dialog).toContainText("3 OK, 0 failed, 0 missing");
  await dialog.getByRole("button", { name: "Close" }).click();
  await expect(dialog).toBeHidden();

  // One file changed in place (same length), one gone.
  const two = join(root, "two.bin");
  writeFileSync(two, `y${readFileSync(two, "utf8").slice(1)}`);
  rmSync(join(root, "sub", "three.txt"));
  dialog = await verifyByDrop(page, sidecar);
  await expect(dialog.getByRole("heading")).toHaveText("Checksum verification failed");
  await expect(dialog).toContainText("1 OK, 1 failed, 1 missing");
  await expect(dialog.getByText("two.bin")).toBeVisible();
  await expect(dialog.getByText("Mismatch")).toBeVisible();
  await expect(dialog.getByText("Missing", { exact: true })).toBeVisible();
  await dialog.getByRole("button", { name: "Close" }).click();
  await expect(dialog).toBeHidden();
});
