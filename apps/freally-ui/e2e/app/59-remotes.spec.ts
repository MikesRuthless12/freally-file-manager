/**
 * Settings → Remotes on the release app: a file sent to a remote by its
 * object key and fetched back from it, byte for byte. The remote is a local
 * folder (the `local-fs` kind), the scratch profile's own; its credential
 * store is the leg's portable file, unlocked with a passphrase of its own.
 */

import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { expect, invoke, paths, test } from "./fixtures";

test("settings: a file sent to a remote by its key and fetched back from it, byte for byte @settings.remotes-transfer", async ({
  page,
  pickers,
}) => {
  const dir = paths("remotes").dest;
  const root = join(dir, "remote-root");
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(root, { recursive: true });
  const local = join(dir, "notes.txt");
  const back = join(dir, "notes-back.txt");
  writeFileSync(local, "sent and fetched\n".repeat(200));

  await invoke(page, "portable_credentials_unlock", { passphrase: "leg-collab-passphrase" });
  const config = {
    root,
    bucket: "",
    region: "",
    endpoint: "",
    container: "",
    accountName: "",
    serviceAccount: "",
    clientId: "",
    host: "",
    username: "",
    port: 0,
  };
  await invoke(page, "add_backend", { dto: { name: "leg-folder", kind: "local-fs", config, enabledInBuild: true }, secret: null });
  try {
    await page.locator("footer").getByRole("button", { name: /settings/i }).click();
    const modal = page.getByRole("dialog").filter({ hasText: "Settings" }).first();
    await modal.locator(".tabs button").filter({ hasText: /^\s*Remotes\s*$/ }).click();
    const row = modal.locator(".backend-row").filter({ hasText: "leg-folder" });
    await expect(row).toBeVisible();
    const key = row.getByLabel("Object key on leg-folder");
    const download = row.getByRole("button", { name: "Download…" });
    await expect(download, "asks for a key first").toBeDisabled();
    await key.fill("leg/notes.txt");

    await pickers.answer(local);
    await row.getByRole("button", { name: "Upload a file…" }).click();
    await expect(page.locator(".toast").filter({ hasText: "Sent leg/notes.txt" })).toBeVisible();
    await expect.poll(() => existsSync(join(root, "leg", "notes.txt"))).toBe(true);
    expect(readFileSync(join(root, "leg", "notes.txt")).equals(readFileSync(local))).toBe(true);

    await pickers.answer(back);
    await download.click();
    await expect(page.locator(".toast").filter({ hasText: "Fetched leg/notes.txt" })).toBeVisible();
    await expect.poll(() => existsSync(back)).toBe(true);
    expect(readFileSync(back).equals(readFileSync(local)), "byte for byte").toBe(true);
    await modal.getByRole("button", { name: "Cancel", exact: true }).click();
  } finally {
    await invoke(page, "remove_backend", { name: "leg-folder" }).catch(() => {});
  }
});
