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
    await modal.locator(".settings-bar").getByRole("button", { name: "Cancel", exact: true }).click();
  } finally {
    await invoke(page, "remove_backend", { name: "leg-folder" }).catch(() => {});
  }
});

test("settings: a remote's connection tested, its folder edited and saved, the offload template rendered, the credential file locked @settings.remotes-manage", async ({
  page,
}) => {
  const dir = paths("remotes-manage").dest;
  const first = join(dir, "first-root");
  const moved = join(dir, "moved-root");
  rmSync(dir, { recursive: true, force: true });
  for (const d of [first, moved]) mkdirSync(d, { recursive: true });
  await invoke(page, "portable_credentials_unlock", { passphrase: "leg-collab-passphrase" });
  const config = {
    root: first,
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
  await invoke(page, "add_backend", { dto: { name: "leg-manage", kind: "local-fs", config, enabledInBuild: true }, secret: null });
  try {
    await page.locator("footer").getByRole("button", { name: /settings/i }).click();
    const modal = page.getByRole("dialog").filter({ hasText: "Settings" }).first();
    await modal.locator(".tabs button").filter({ hasText: /^\s*Remotes\s*$/ }).click();
    const row = modal.locator(".backend-row").filter({ hasText: "leg-manage" });
    await expect(row).toBeVisible();

    // Tested: the folder is there, so the connection is.
    await row.getByRole("button", { name: "Test connection" }).click();
    await expect(row).toContainText("Connection successful");

    // Edited: the row's Edit opens the form on it; its folder changed and saved.
    await row.getByRole("button", { name: "Edit" }).click();
    const form = modal.locator("form.add-form");
    await expect(form.getByLabel("Display name")).toHaveValue("leg-manage");
    await form.getByLabel("Root path").fill(moved);
    await form.getByRole("button", { name: "Save backend" }).click();
    await expect(form).toBeHidden();
    await expect
      .poll(async () => (await invoke<{ name: string; config: { root: string } }[]>(page, "list_backends")).find((b) => b.name === "leg-manage")?.config.root)
      .toBe(moved);

    // The offload helper: a template rendered for the remote.
    const offload = modal.locator(".offload-section");
    await offload.getByRole("button", { name: "Render template" }).click();
    await offload.locator(".offload-form").getByRole("button", { name: "Render template" }).click();
    // A template, never the error text the box also shows (build 4: "missing field `kind`").
    await expect(offload.locator("textarea.offload-output")).toHaveValue(/#cloud-config/);

    // Locked: the credential file asks for its passphrase again.
    await modal.locator(".cred-gate").getByRole("button", { name: "Lock" }).click();
    await expect(modal.locator(".cred-gate").getByRole("button", { name: "Unlock" })).toBeVisible();
    expect((await invoke<{ unlocked: boolean }>(page, "portable_credentials_status")).unlocked).toBe(false);
    await modal.locator(".settings-bar").getByRole("button", { name: "Cancel", exact: true }).click();
  } finally {
    await invoke(page, "portable_credentials_unlock", { passphrase: "leg-collab-passphrase" }).catch(() => {});
    await invoke(page, "remove_backend", { name: "leg-manage" }).catch(() => {});
  }
});
