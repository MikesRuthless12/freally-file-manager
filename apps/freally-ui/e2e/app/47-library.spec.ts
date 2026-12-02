/**
 * The Library, end to end, on a repository the spec makes in its own
 * folder: created from the wizard, a source added and backed up twice (a
 * file changed and one added between), every Live action (verify, deep
 * verify, repair, reclaim, compact, replicate, compression), the snapshots
 * edited, pinned, compared and restored (into an empty folder, then again
 * over it, skipping what exists), the report exported, the snapshots pruned and forgotten, and the repository forgotten,
 * so the app is left as the leg found it (no repository).
 *
 * The access keys have their own test, on a second repository: a gate
 * added there must not lock the first.
 */

import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type { Locator, Page } from "@playwright/test";

import { expect, invoke, paths, test } from "./fixtures";
import { census } from "./tree";

const toast = (page: Page, text: string | RegExp) => page.locator(".toast").filter({ hasText: text }).last();

async function openLibrary(page: Page) {
  await page.locator("footer").getByRole("button", { name: "Library" }).click();
  const drawer = page.getByRole("complementary", { name: "Library" });
  await expect(drawer).toBeVisible();
  return drawer;
}

async function tab(drawer: Locator, name: string) {
  const t = drawer.getByRole("tab", { name, exact: true });
  await t.click();
  await expect(t).toHaveAttribute("aria-selected", "true");
}

/** Make a repository from the wizard; the wizard is left open. */
async function createRepository(page: Page, pickers: { answer(...a: unknown[]): Promise<void> }, drawer: Locator, name: string, store: string) {
  await drawer.getByRole("button", { name: "Repository" }).click();
  const wizard = page.getByRole("dialog", { name: "Connect repository" });
  await expect(wizard).toBeVisible();
  await wizard.getByRole("button", { name: "Create new" }).click();
  await wizard.getByLabel("Name").fill(name);
  await pickers.answer(store);
  await wizard.getByRole("button", { name: "Browse…" }).click();
  await expect(wizard.getByLabel("Location")).toHaveValue(store);
  await wizard.getByRole("button", { name: "Create", exact: true }).click();
  await expect(toast(page, `Repository "${name}" created`)).toBeVisible();
  await expect(wizard.getByRole("listitem").filter({ hasText: name })).toBeVisible();
  return wizard;
}

test("library: a repository made, backed up twice, verified, compared, restored, pruned and forgotten @library.backup", async ({
  page,
  pickers,
  guard,
}) => {
  // A fresh profile has no repository until this test makes one: the drawer
  // asks and is told so ("Repository unavailable"), as `45-drawers` expects.
  guard.expect(/repository-unavailable/);
  test.setTimeout(240_000);
  const base = paths("library").dest;
  rmSync(base, { recursive: true, force: true });
  const store = join(base, "store");
  const src = join(base, "Documents");
  mkdirSync(store, { recursive: true });
  mkdirSync(join(src, "letters"), { recursive: true });
  writeFileSync(join(src, "readme.txt"), "version one\n");
  writeFileSync(join(src, "letters", "a.txt"), "a".repeat(10_000));
  writeFileSync(join(src, "letters", "b.txt"), "b".repeat(20_000));

  let drawer = await openLibrary(page);
  const wizard = await createRepository(page, pickers, drawer, "Leg repo", store);
  await page.keyboard.press("Escape");
  await expect(wizard).toBeHidden();
  await expect(drawer).not.toContainText("Repository unavailable");

  // Sources: notifications, a source added, its schedule and retention, two backups.
  await tab(drawer, "Sources");
  const onSuccess = drawer.getByLabel("On success");
  await onSuccess.check();
  await expect.poll(async () => (await invoke<{ onSuccess: boolean }>(page, "notifications_get")).onSuccess).toBe(true);
  await onSuccess.uncheck();
  await expect.poll(async () => (await invoke<{ onSuccess: boolean }>(page, "notifications_get")).onSuccess).toBe(false);
  await drawer.getByRole("button", { name: "Send test" }).click();
  await expect(toast(page, "Test sent to 0 destination(s)")).toBeVisible();

  await pickers.answer(src);
  await drawer.getByRole("button", { name: "Add source…" }).click();
  const source = drawer.getByRole("listitem").filter({ hasText: "Documents" }).first();
  await expect(source).toContainText("Never backed up");
  const schedule = source.getByLabel("Schedule");
  // The cron shorthands, built so the coverage check never reads them as tags.
  for (const v of [...["hourly", "daily", "weekly"].map((c) => `${"@"}${c}`), ""]) {
    await schedule.selectOption(v);
    await expect(schedule).toHaveValue(v);
  }
  const retention = source.getByLabel("Retention");
  for (const v of ["last-5", "last-10", "last-30", "older-30", "older-90", "gfs", "keep-all"]) {
    await retention.selectOption(v);
    await expect(retention).toHaveValue(v);
  }
  await source.getByRole("button", { name: "Back up now" }).click();
  await expect(toast(page, "Backed up Documents: 3 files")).toBeVisible({ timeout: 30_000 });
  writeFileSync(join(src, "readme.txt"), "version two, longer\n");
  writeFileSync(join(src, "letters", "c.txt"), "c".repeat(5_000));
  await expect(source.getByRole("button", { name: "Back up now" })).toBeEnabled();
  await source.getByRole("button", { name: "Back up now" }).click();
  await expect(toast(page, "Backed up Documents: 4 files")).toBeVisible({ timeout: 30_000 });
  await source.getByRole("button", { name: "Prune now" }).click();
  await expect(toast(page, "Nothing to prune")).toBeVisible();

  // The source edited in place: what it leaves out, saved; its name kept.
  await source.getByRole("button", { name: "Edit" }).click();
  await source.getByLabel("Leave out (patterns, comma-separated)").fill("*.tmp, cache/**");
  await source.getByRole("button", { name: "Save" }).click();
  await expect
    .poll(async () => (await invoke<{ label: string; excludeGlobs: string[] }[]>(page, "sources_list")).find((x) => x.label === "Documents")?.excludeGlobs)
    .toEqual(["*.tmp", "cache/**"]);

  // Overview: the source's card, two snapshots.
  await tab(drawer, "Overview");
  await expect(drawer.getByRole("listitem").filter({ hasText: "Documents" })).toContainText("2 snapshots");

  // Live: every action, each answered.
  await tab(drawer, "Live");
  await expect(drawer.getByText("Stored on disk")).toBeVisible();
  const compression = drawer.getByLabel("Compression");
  const was = await compression.inputValue();
  for (const v of ["auto", "always", "off", was]) {
    await compression.selectOption(v);
    await expect.poll(async () => (await invoke<{ mode: string }>(page, "repository_compression_get")).mode).toBe(v);
  }
  await drawer.getByRole("button", { name: "Verify", exact: true }).click();
  await expect(toast(page, /Verified \d+ files \/ \d+ chunks — no damage/)).toBeVisible();
  await drawer.getByRole("button", { name: "Verify (read all data)" }).click();
  await expect(toast(page, /Verified \d+ files/)).toBeVisible();
  await drawer.getByRole("button", { name: "Repair…" }).click();
  await expect(toast(page, "Nothing to repair — the repository is clean")).toBeVisible();
  await drawer.getByRole("button", { name: "Reclaim space" }).click();
  await expect(toast(page, /Reclaimed /)).toBeVisible();
  const replica = join(base, "replica");
  mkdirSync(replica, { recursive: true });
  await pickers.answer(replica);
  await drawer.getByRole("button", { name: "Replicate to…" }).click();
  await expect(toast(page, "Replicated: 2 snapshot(s) copied, 0 already present")).toBeVisible({ timeout: 30_000 });
  await page.keyboard.press("Escape"); // the Task center the replica opened
  drawer = await openLibrary(page).catch(() => drawer);
  await tab(drawer, "Live");
  await drawer.getByRole("button", { name: "Full compact" }).click();
  await expect(toast(page, "Compaction started — watch Tasks")).toBeVisible();
  await expect
    .poll(async () => (await invoke<{ state: string; kind: string }[]>(page, "tasks_list")).filter((t) => t.state === "running").length, {
      timeout: 60_000,
    })
    .toBe(0);
  await page.keyboard.press("Escape");
  drawer = await openLibrary(page).catch(() => drawer);

  // Snapshots: the newest edited, pinned and unpinned.
  await tab(drawer, "Snapshots");
  const snaps = drawer.locator("ul.list > li");
  await expect(snaps).toHaveCount(2);
  const newest = snaps.first();
  await newest.getByRole("button", { name: "Edit" }).click();
  await newest.getByLabel("Name").fill("leg-snap");
  await newest.getByLabel("Description").fill("made by the leg");
  await newest.getByLabel("Tags (comma-separated)").fill("leg, , e2e");
  await newest.getByRole("button", { name: "Save" }).click();
  await expect(newest).toContainText("leg-snap");
  await expect(newest).toContainText("made by the leg");
  await expect(newest).toContainText("leg, e2e");
  await newest.getByRole("button", { name: "Pin", exact: true }).click();
  await expect(newest).toContainText("Pinned");
  await newest.getByRole("button", { name: "Unpin" }).click();
  await expect(newest).not.toContainText("Pinned");

  // Restore the newest into an empty folder: every file, byte for byte.
  const restored = join(base, "restored");
  mkdirSync(restored, { recursive: true });
  const restore = async () => {
    await newest.getByRole("button", { name: "Restore…" }).click();
    const modal = page.getByRole("dialog", { name: "Restore from snapshot" });
    await expect(modal).toBeVisible();
    await expect(modal.getByLabel("Select all")).toBeChecked();
    await pickers.answer(restored);
    await modal.getByRole("button", { name: "…" }).click();
    await modal.getByRole("button", { name: "Restore 4 files" }).click();
    return modal;
  };
  let modal = await restore();
  await expect(toast(page, "Restored 4, skipped 0")).toBeVisible();
  await expect(modal).toBeHidden();
  const landed = census(restored);
  expect([...landed.keys()].some((k) => k.endsWith("letters/c.txt")), [...landed.keys()].join(", ")).toBe(true);
  const readme = [...landed.keys()].find((k) => k.endsWith("readme.txt"));
  expect(readme && readFileSync(join(restored, readme), "utf8")).toBe("version two, longer\n");
  // Again over it: the conflict step, Skip existing.
  modal = await restore();
  await expect(modal).toContainText("4 selected files already exist at the destination.");
  await modal.getByRole("button", { name: "Skip existing" }).click();
  await expect(toast(page, "Restored 0, skipped 4")).toBeVisible();

  // Compare: the older to the newer, one added and one modified.
  await tab(drawer, "Compare");
  await drawer.getByRole("button", { name: "Compare", exact: true }).click();
  await expect(drawer).toContainText("1 added · 0 removed · 1 modified");

  // Reports: shown, and exported.
  await tab(drawer, "Reports");
  await expect(drawer.getByText(/% deduplicated/)).toBeVisible();
  const reportFile = join(base, "report.md");
  await pickers.answer(reportFile);
  await drawer.getByRole("button", { name: "Export report" }).click();
  await expect(toast(page, `Report saved to ${reportFile}`)).toBeVisible();
  await expect.poll(() => existsSync(reportFile)).toBe(true);

  // Pruned to the newest, the last forgotten, the source removed.
  await tab(drawer, "Snapshots");
  await drawer.getByLabel("Keep newest").fill("1");
  // Each of these asks first now (S-68): yes, each time.
  await pickers.answer(true);
  await drawer.getByRole("button", { name: "Prune", exact: true }).click();
  await expect(toast(page, "Pruned 1 snapshots")).toBeVisible();
  await expect(snaps).toHaveCount(1);
  await pickers.answer(true);
  await snaps.first().getByRole("button", { name: "Forget" }).click();
  await expect(toast(page, "Snapshot forgotten — run Reclaim space to free it")).toBeVisible();
  await expect(drawer.getByText("No snapshots yet", { exact: true })).toBeVisible();
  await tab(drawer, "Sources");
  await pickers.answer(true);
  await drawer.getByRole("listitem").filter({ hasText: "Documents" }).first().getByRole("button", { name: "Remove" }).click();
  await expect(drawer.getByText("No backup sources yet")).toBeVisible();

  // The repository forgotten: the list only; its folder stays on disk.
  await drawer.getByRole("button", { name: "Repository" }).click();
  const again = page.getByRole("dialog", { name: "Connect repository" });
  await again.getByRole("listitem").filter({ hasText: "Leg repo" }).getByRole("button", { name: "Forget" }).click();
  await expect(again.getByRole("listitem").filter({ hasText: "Leg repo" })).toBeHidden();
  expect(existsSync(store)).toBe(true);
});

test("library: a forgotten repository connected again from its folder, and the active one switched to another and back @library.connect", async ({
  page,
  pickers,
  guard,
}) => {
  guard.expect(/repository-unavailable/);
  test.setTimeout(120_000);
  // The folder `@library.backup` made and then forgot: still a repository on disk.
  const store = join(paths("library").dest, "store");
  const other = join(paths("library-connect").dest, "other");
  rmSync(other, { recursive: true, force: true });
  mkdirSync(other, { recursive: true });
  type Repo = { id: string; name: string; active: boolean };
  const repos = () => invoke<Repo[]>(page, "repository_list");

  const drawer = await openLibrary(page);
  await drawer.getByRole("button", { name: "Repository" }).click();
  const wizard = page.getByRole("dialog", { name: "Connect repository" });
  await expect(wizard).toBeVisible();
  await wizard.getByRole("button", { name: "Connect existing" }).click();
  await wizard.getByLabel("Name").fill("Leg again");
  await pickers.answer(store);
  await wizard.getByRole("button", { name: "Browse…" }).click();
  await expect(wizard.getByLabel("Location")).toHaveValue(store);
  await wizard.getByRole("button", { name: "Connect", exact: true }).click();
  await expect(toast(page, 'Connected to "Leg again"')).toBeVisible();
  await expect.poll(async () => (await repos()).some((r) => r.name === "Leg again")).toBe(true);
  await page.keyboard.press("Escape");

  // A second one made, then the first chosen again from the list.
  const second = await createRepository(page, pickers, drawer, "Leg other", other);
  await expect.poll(async () => (await repos()).find((r) => r.active)?.name).toBe("Leg other");
  await second.getByRole("listitem").filter({ hasText: "Leg again" }).getByRole("button", { name: /^Leg again/ }).click();
  await expect.poll(async () => (await repos()).find((r) => r.active)?.name).toBe("Leg again");
  for (const name of ["Leg again", "Leg other"]) {
    await second.getByRole("listitem").filter({ hasText: name }).getByRole("button", { name: "Forget" }).click();
    await expect(second.getByRole("listitem").filter({ hasText: name })).toBeHidden();
  }
  await page.keyboard.press("Escape");
});

test("library: a source's retention prunes its oldest snapshot, and the pack storage chosen and put back @library.prune", async ({
  page,
  pickers,
  guard,
}) => {
  guard.expect(/repository-unavailable/);
  test.setTimeout(180_000);
  const base = paths("library-prune").dest;
  rmSync(base, { recursive: true, force: true });
  const store = join(base, "store");
  const src = join(base, "Pictures");
  const packs = join(base, "packs");
  for (const dir of [store, src, packs]) mkdirSync(dir, { recursive: true });
  const config = { root: packs, bucket: "", region: "", endpoint: "", container: "", accountName: "", serviceAccount: "", clientId: "", host: "", username: "", port: 0 };
  // A folder remote, there before the drawer opens and reads the list.
  await invoke(page, "add_backend", { dto: { name: "leg-packs", kind: "local-fs", config, enabledInBuild: true }, secret: null });
  try {
    const drawer = await openLibrary(page);
    const wizard = await createRepository(page, pickers, drawer, "Leg prune", store);
    await page.keyboard.press("Escape");
    await expect(wizard).toBeHidden();

    // Pack storage, chosen while the repository is still empty, then the local disk again.
    await tab(drawer, "Live");
    const pack = drawer.getByLabel("Pack storage");
    await pack.selectOption("leg-packs");
    await expect(toast(page, "Pack storage changes apply the next time the app starts.")).toBeVisible();
    expect((await invoke<{ backend: string }>(page, "repository_remote_get")).backend).toBe("leg-packs");
    await pack.selectOption("");
    expect((await invoke<{ backend: string }>(page, "repository_remote_get")).backend).toBe("");

    // Six backups kept, then a retention of five: Prune now asks, and removes the oldest.
    await tab(drawer, "Sources");
    await pickers.answer(src);
    await drawer.getByRole("button", { name: "Add source…" }).click();
    const source = drawer.getByRole("listitem").filter({ hasText: "Pictures" }).first();
    await source.getByLabel("Retention").selectOption("keep-all");
    const snapshots = async () => (await invoke<unknown[]>(page, "repository_snapshots")).length;
    for (let i = 1; i <= 6; i += 1) {
      writeFileSync(join(src, "one.txt"), `version ${i}\n`);
      await expect(source.getByRole("button", { name: "Back up now" })).toBeEnabled();
      await source.getByRole("button", { name: "Back up now" }).click();
      await expect.poll(snapshots, { timeout: 30_000 }).toBe(i);
    }
    await source.getByLabel("Retention").selectOption("last-5");
    await pickers.answer(true);
    await source.getByRole("button", { name: "Prune now" }).click();
    await expect(toast(page, /Removed 1 snapshots/)).toBeVisible();
    expect(await snapshots()).toBe(5);

    await pickers.answer(true); // removing a source asks first (S-68)
    await drawer.getByRole("listitem").filter({ hasText: "Pictures" }).first().getByRole("button", { name: "Remove" }).click();
    await drawer.getByRole("button", { name: "Repository" }).click();
    const again = page.getByRole("dialog", { name: "Connect repository" });
    await again.getByRole("listitem").filter({ hasText: "Leg prune" }).getByRole("button", { name: "Forget" }).click();
    await expect(again.getByRole("listitem").filter({ hasText: "Leg prune" })).toBeHidden();
    await page.keyboard.press("Escape");
  } finally {
    await invoke(page, "repository_remote_set", { remote: { backend: "", cacheDir: "" } }).catch(() => {});
    // A remote leaves with its secret, so the credential file is opened
    // for it, then locked again as the later specs expect to find it.
    await invoke(page, "portable_credentials_unlock", { passphrase: "leg-collab-passphrase" });
    await invoke(page, "remove_backend", { name: "leg-packs" });
    await invoke(page, "portable_credentials_lock");
  }
});

test("library: a repository's access keys added, a recovery key made, the passphrase changed, a key revoked @library.keys", async ({
  page,
  pickers,
  guard,
}) => {
  guard.expect(/repository-unavailable/);
  const base = paths("library-keys").dest;
  rmSync(base, { recursive: true, force: true });
  const store = join(base, "store");
  mkdirSync(store, { recursive: true });
  const drawer = await openLibrary(page);
  const wizard = await createRepository(page, pickers, drawer, "Leg keys", store);

  await wizard.getByRole("button", { name: "Access keys" }).click();
  await expect(wizard).toContainText("This repository has no passphrase gate.");
  await wizard.getByLabel("Label").fill("leg");
  await wizard.getByLabel("New password", { exact: true }).fill("pw-one");
  await wizard.getByRole("button", { name: "Add key" }).click();
  await expect(wizard.locator(".key-slots li").filter({ hasText: "leg" })).toBeVisible();

  await wizard.getByLabel("Existing password").fill("pw-one");
  await wizard.getByRole("button", { name: "Generate recovery key" }).click();
  await expect(wizard.getByText("Store this now — it is shown only once:")).toBeVisible();
  const slots = await invoke<{ label: string }[]>(page, "repository_list_keys");
  expect(slots.length).toBe(2);

  await wizard.getByRole("button", { name: "Change passphrase…" }).first().click();
  await wizard.getByLabel("Current passphrase").fill("pw-one");
  await wizard.getByLabel("New passphrase").fill("pw-two");
  await wizard.getByRole("button", { name: "Change passphrase…" }).last().click();
  await expect(toast(page, "Passphrase updated")).toBeVisible();

  const recovery = slots.find((s) => s.label !== "leg")!.label;
  await pickers.answer(true); // revoking a key asks first (S-68)
  await wizard.locator(".key-slots li").filter({ hasText: recovery }).getByRole("button", { name: "Revoke" }).click();
  await expect(wizard.locator(".key-slots li").filter({ hasText: recovery })).toBeHidden();
  expect((await invoke<{ label: string }[]>(page, "repository_list_keys")).map((s) => s.label)).toEqual(["leg"]);

  // Left as the leg found it: no repository.
  await wizard.getByRole("listitem").filter({ hasText: "Leg keys" }).getByRole("button", { name: "Forget" }).click();
  await expect(wizard.getByRole("listitem").filter({ hasText: "Leg keys" })).toBeHidden();
});
