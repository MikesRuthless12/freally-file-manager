/**
 * Settings → Plugins on the release app (roadmap 17.5k, the plugin area):
 * a plugin installed from its file, switched off and on, and its capability
 * granted and taken back, each read back from the real plugin store. The
 * store is the scratch profile's (portable mode), never the person's.
 *
 * The module is the smallest valid WebAssembly one (its header alone): the
 * install copies it and its `plugin.toml`; nothing here runs it. Installing
 * from a URL fetches from the network: a `Live-To-Do-List.md` row.
 */

import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { expect, invoke, paths, test } from "./fixtures";

type Plugin = { name: string; enabled: boolean; grantedCapabilities: string[] };

test("settings: a plugin installed from its file, switched off and on, its capability granted and taken back @settings.plugins", async ({
  page,
  pickers,
}) => {
  const dir = join(paths("plugins").dest, "leg-plugin");
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(dir, { recursive: true });
  const wasm = join(dir, "plugin.wasm");
  writeFileSync(wasm, Buffer.from([0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00]));
  writeFileSync(
    join(dir, "plugin.toml"),
    ['name = "leg-plugin"', 'version = "0.1.0"', 'hooks = ["after_job"]', 'capabilities = ["read_fs:source"]', ""].join("\n"),
  );
  const mine = async () => (await invoke<Plugin[]>(page, "plugin_list")).find((p) => p.name === "leg-plugin");

  await page.locator("footer").getByRole("button", { name: /settings/i }).click();
  const modal = page.getByRole("dialog").filter({ hasText: "Settings" }).first();
  await modal.locator(".tabs button").filter({ hasText: /^\s*Plugins\s*$/ }).click();

  await pickers.answer(wasm);
  await modal.getByRole("button", { name: "Install from file…" }).click();
  const row = modal.locator(".plugin-row").filter({ hasText: "leg-plugin" });
  await expect(row).toBeVisible();
  await expect.poll(mine).toBeTruthy();

  // Switched one way and back: the store says so each time.
  const toggle = row.locator("input[role=switch]");
  const was = (await mine())!.enabled;
  await toggle.click();
  await expect.poll(async () => (await mine())?.enabled).toBe(!was);
  await toggle.click();
  await expect.poll(async () => (await mine())?.enabled).toBe(was);

  // The capability its manifest asks for: granted, then taken back.
  const cap = row.getByLabel("leg-plugin: read_fs:source");
  await cap.check();
  await expect.poll(async () => (await mine())?.grantedCapabilities).toContain("read_fs:source");
  await cap.uncheck();
  await expect.poll(async () => (await mine())?.grantedCapabilities).not.toContain("read_fs:source");
  await modal.locator(".settings-bar").getByRole("button", { name: "Cancel", exact: true }).click();
});
