/**
 * Settings' flows beyond the sweep: what its buttons do, each read back from
 * the real backend or the disk. Favorites and the recent pairs, profiles
 * (saved, exported, loaded, imported, deleted), the built-in server (started
 * on loopback, served from, stopped), the audit log (a test write and its
 * chain verified) and Reset to defaults.
 *
 * Every test puts the settings back as it found them (`update_settings`), so
 * the specs after it see the run's own (When done = Keep open above all).
 *
 * ⛔ Left out, by name: Settings → Schedules writes real tasks into the
 * machine's own Task Scheduler (`schedule_save`, a Live-To-Do row).
 */

import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type { Page } from "@playwright/test";

import { drop, expect, invoke, paths, test } from "./fixtures";
import { ended } from "./tree";

type Settings = Record<string, unknown> & { server: Record<string, unknown>; audit: Record<string, unknown> };

async function openTab(page: Page, name: string) {
  await page.locator("footer").getByRole("button", { name: /settings/i }).click();
  const modal = page.getByRole("dialog").filter({ hasText: "Settings" }).first();
  await expect(modal).toBeVisible();
  const tab = modal.locator(".tabs button").filter({ hasText: new RegExp(`^\\s*${name}\\s*$`) });
  await tab.click();
  await expect(tab).toHaveClass(/active/);
  return modal;
}

async function closeSettings(page: Page) {
  const modal = page.getByRole("dialog").filter({ hasText: "Settings" }).first();
  await page.keyboard.press("Escape");
  await expect(modal).toBeHidden();
}

const toast = (page: Page, text: string) => page.locator(".toast").filter({ hasText: text });

/** Run `body` and put every setting back as it was, whatever happened. */
async function keepingSettings(page: Page, body: (original: Settings) => Promise<void>) {
  const original = await invoke<Settings>(page, "get_settings");
  try {
    await body(original);
  } finally {
    await page.keyboard.press("Escape").catch(() => {});
    await invoke(page, "update_settings", { dto: original });
  }
}

test("settings: a copy's pair is remembered, made a favorite and removed @settings.favorites", async ({ page, pickers }) => {
  const base = paths("favorites").dest;
  const src = join(base, "FavMe");
  rmSync(src, { recursive: true, force: true });
  mkdirSync(src, { recursive: true });
  writeFileSync(join(src, "f.txt"), "favorite\n");
  const out = join(base, "out");
  mkdirSync(out, { recursive: true });
  await drop(page, [src]);
  const dialog = page.getByRole("dialog").filter({ hasText: "Transfer dropped items" });
  await expect(dialog).toBeVisible();
  await pickers.answer(out);
  await dialog.getByRole("button", { name: "Pick destination" }).click();
  await dialog.getByRole("button", { name: "Start copying" }).click();
  expect((await ended(page, src)).state).toBe("succeeded");

  // The pair just run is the newest of the recent pairs, in the app and on the page.
  const recent = await invoke<{ source: string; destination: string }[]>(page, "favorites_recent_pairs");
  expect(recent[0], "the newest recent pair").toMatchObject({ source: src, destination: out });

  await keepingSettings(page, async () => {
    const modal = await openTab(page, "Favorites");
    await expect(modal.getByRole("heading", { name: "Recent pairs" })).toBeVisible();
    const pairRow = modal.getByRole("listitem").filter({ hasText: src }).first();
    await expect(pairRow).toContainText(`→ ${out}`);
    // Made a favorite: the editor opens on the pair, named here, every kind offered.
    await pairRow.getByRole("button", { name: "Add favorite" }).click();
    const kind = modal.getByLabel("Type");
    for (const k of ["source", "destination", "pair"]) await kind.selectOption(k);
    await modal.getByLabel("Name").fill("Leg favorite");
    await modal.getByRole("button", { name: "Save", exact: true }).click();
    const fav = modal.getByRole("listitem").filter({ hasText: "Leg favorite" });
    await expect(fav).toContainText("Pair");
    const saved = await invoke<{ label: string; kind: string; path: string; destination: string }[]>(page, "favorites_list");
    expect(saved.find((f) => f.label === "Leg favorite")).toMatchObject({ kind: "pair", path: src, destination: out });

    await modal.getByRole("button", { name: "Remove: Leg favorite" }).click();
    await expect(fav).toBeHidden();
    expect((await invoke<{ label: string }[]>(page, "favorites_list")).some((f) => f.label === "Leg favorite")).toBe(false);
  });
});

test("settings: a profile saved, exported, loaded, imported and deleted @settings.profiles", async ({ page, pickers }) => {
  const file = join(paths("profiles").dest, "leg-profile.json");
  rmSync(file, { force: true });
  await keepingSettings(page, async () => {
    const modal = await openTab(page, "Profiles");
    await modal.getByPlaceholder("Profile name").fill("leg-profile");
    await modal.getByRole("button", { name: "Save", exact: true }).click();
    await expect(toast(page, "Profile saved")).toBeVisible();
    const row = modal.getByRole("listitem").filter({ hasText: "leg-profile" });
    await expect(row).toBeVisible();

    await pickers.answer(file);
    await row.getByRole("button", { name: "Export…" }).click();
    await expect(toast(page, "Profile exported")).toBeVisible();
    await expect.poll(() => existsSync(file)).toBe(true);
    expect(readFileSync(file, "utf8").length).toBeGreaterThan(10);

    await row.getByRole("button", { name: "Load" }).click();
    await expect(toast(page, "Profile loaded")).toBeVisible();

    // Import: the file from the picker, its name asked by the page.
    page.once("dialog", (d) => void d.accept("leg-imported"));
    await pickers.answer(file);
    await modal.getByRole("button", { name: "Import…" }).click();
    await expect(toast(page, "Profile imported")).toBeVisible();
    const imported = modal.getByRole("listitem").filter({ hasText: "leg-imported" });
    await expect(imported).toBeVisible();
    const names = (await invoke<{ name: string }[]>(page, "list_profiles")).map((p) => p.name);
    expect(names).toEqual(expect.arrayContaining(["leg-profile", "leg-imported"]));

    await imported.getByRole("button", { name: "Delete" }).click();
    await row.getByRole("button", { name: "Delete" }).click();
    await expect(modal).toContainText("No profiles saved yet.");
    expect(await invoke<unknown[]>(page, "list_profiles")).toEqual([]);
  });
});

test("settings: the server starts on loopback, serves its folder and /metrics, and stops @settings.server", async ({ page }) => {
  const root = join(paths("server").dest, "served");
  mkdirSync(root, { recursive: true });
  writeFileSync(join(root, "hello.txt"), "served by Freally\n");
  await keepingSettings(page, async (original) => {
    // Loopback only, an OS-given port, read-only, plain HTTP: nothing the
    // machine's firewall would ask about.
    const server = {
      ...original.server,
      http: true,
      webdav: false,
      s3: false,
      sftp: false,
      bindAddr: "127.0.0.1:0",
      root,
      readonly: true,
      auth: { mode: "none", token: "", user: "", password: "" },
    };
    await invoke(page, "update_settings", { dto: { ...original, server } });

    const modal = await openTab(page, "Server");
    await expect(modal).toContainText("Stopped");
    await modal.getByRole("button", { name: "Start server" }).click();
    const running = modal.getByText(/Running on 127\.0\.0\.1:\d+/);
    await expect(running).toBeVisible();
    const addr = (await running.innerText()).match(/127\.0\.0\.1:\d+/)?.[0];
    expect(addr).toBeTruthy();

    const file = await fetch(`http://${addr}/hello.txt`);
    expect(file.status).toBe(200);
    expect(await file.text()).toBe("served by Freally\n");
    const metrics = await fetch(`http://${addr}/metrics`);
    expect(metrics.status).toBe(200);
    // Read-only: a write is refused and nothing lands.
    const put = await fetch(`http://${addr}/written.txt`, { method: "PUT", body: "no" });
    expect(put.status).toBeGreaterThanOrEqual(400);
    expect(existsSync(join(root, "written.txt"))).toBe(false);

    await modal.getByRole("button", { name: "Stop server" }).click();
    await expect(modal).toContainText("Stopped");
    expect((await invoke<{ running: boolean }>(page, "server_status")).running).toBe(false);
    await expect(fetch(`http://${addr}/hello.txt`)).rejects.toThrow();
  });
});

test("settings: the audit log takes a test write and verifies its chain @settings.audit", async ({ page, pickers }) => {
  const log = join(paths("audit").dest, "audit.jsonl");
  rmSync(log, { force: true });
  await keepingSettings(page, async () => {
    const modal = await openTab(page, "Advanced");
    const enable = modal.getByLabel("Enable audit logging");
    if (!(await enable.isChecked())) await enable.check();
    const path = modal.getByLabel("Log file path");
    await path.fill(log);
    await path.press("Tab");
    // Not saved by typing it (nothing is, before Apply): Test write saves
    // the audit settings on screen first, then writes through them.
    expect(((await invoke<Settings>(page, "get_settings")).audit as { filePath: string }).filePath).not.toBe(log);

    await modal.getByRole("button", { name: "Test write" }).click();
    await expect.poll(async () => ((await invoke<Settings>(page, "get_settings")).audit as { filePath: string }).filePath).toBe(log);
    await expect(toast(page, "Audit log test write succeeded")).toBeVisible();
    await expect.poll(() => existsSync(log)).toBe(true);
    await modal.getByRole("button", { name: "Verify chain" }).click();
    await expect(toast(page, "Audit chain verified intact")).toBeVisible();
    // The sink as saved: writing to that log, its size so far.
    const status = modal.getByTestId("audit-status");
    await expect(status).toContainText(log);
    await expect(status).toContainText(/Writing to/);
    // Another log verified: a copy of this one is intact; one with a line
    // changed is not.
    const copy = join(paths("settings-audit").dest, "copy.log");
    copyFileSync(log, copy);
    await pickers.answer(copy);
    await modal.getByRole("button", { name: "Verify another log…" }).click();
    await expect(toast(page, "Audit chain verified intact").last()).toBeVisible();
    // One record's content changed: its hash no longer chains.
    const lines = readFileSync(copy, "utf8").split("\n");
    lines[0] = lines[0].replace(/"/, '"x');
    writeFileSync(copy, lines.join("\n"));
    await pickers.answer(copy);
    await modal.getByRole("button", { name: "Verify another log…" }).click();
    await expect(toast(page, "Audit chain verification reported mismatches")).toBeVisible();
  });
});

test("settings: the bandwidth schedule is read as it is typed: its rules counted, or why not @settings.schedule-check", async ({ page }) => {
  await keepingSettings(page, async () => {
    const modal = await openTab(page, "Network");
    await modal.getByRole("combobox").filter({ has: page.locator("option[value=schedule]") }).first().selectOption("schedule");
    const box = modal.locator("textarea").first();
    await box.fill("08:00,512k 12:00,off 18:00,10M");
    await expect(modal.getByTestId("schedule-check")).toHaveText("3 rule(s) read.");
    await box.fill("25:99,fast");
    await expect(modal.getByTestId("schedule-check")).toContainText("Not a schedule yet");
    await modal.getByRole("button", { name: "Cancel", exact: true }).click();
  });
});

test("settings: Transfer says what new copies will do with encryption and compression, as saved @settings.crypt-status", async ({ page }) => {
  await keepingSettings(page, async (original) => {
    const crypt = { ...(original.crypt as Record<string, unknown>), encryptionMode: "off", compressionMode: "always", compressionLevel: 5 };
    await invoke(page, "update_settings", { dto: { ...original, crypt } });
    const modal = await openTab(page, "Transfer");
    const status = modal.getByTestId("crypt-status");
    await expect(status).toContainText("As saved: new copies are not encrypted.");
    await expect(status).toContainText(/Compressed at level 5/);
    await modal.getByRole("button", { name: "Cancel", exact: true }).click();
  });
});

test("settings: Reset to defaults asks first, then puts every preference back @settings.reset", async ({ page, pickers }) => {
  await keepingSettings(page, async (original) => {
    // One preference away from its default (off), so the reset is seen.
    const general = { ...(original.general as Record<string, unknown>), minimizeToTray: true };
    await invoke(page, "update_settings", { dto: { ...original, general } });
    const modal = await openTab(page, "Advanced");
    // Asked first: No leaves everything as it is.
    await pickers.answer(false);
    await modal.getByRole("button", { name: "Reset to defaults" }).click();
    await expect.poll(async () => JSON.stringify((await invoke<Settings>(page, "get_settings")).general)).toBe(JSON.stringify(general));
    await pickers.answer(true);
    await modal.getByRole("button", { name: "Reset to defaults" }).click();
    await expect(toast(page, "Settings reset")).toBeVisible();
    const after = await invoke<Settings>(page, "get_settings");
    expect((after.general as { minimizeToTray: boolean }).minimizeToTray).toBe(false);
    await closeSettings(page);
  });
});
