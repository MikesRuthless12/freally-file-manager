/**
 * Explorer's entries (owner, 2026-11-17: copy in Explorer, paste on the
 * desktop or in a folder with the app's entry, and it copies — the app
 * open or closed — with the choice of Freally or Windows).
 *
 * The leg's app is a portable copy, which by design leaves the registry
 * alone; so the entries are written here by the release app itself
 * (`--register-shell`, as the installer does), read back, and the paste
 * command they hold is run exactly as Explorer runs it. The registry is
 * put back as it was found.
 *
 * ⛔ The right-drag menu ("Copy here / Move here with Freally File
 * Manager") is driven by `crates/freally-shellext/tests/right_drag.rs`
 * (a real drag data object, menu and click); a real right-drag in
 * Explorer is a `Live-To-Do-List.md` row (needs you). The closed-app
 * paste is `relaunch/05-paste-cold.spec.ts`. The chooser is a small window
 * of its own (owner, 2026-11-17): Windows Explorer or Freally File Manager.
 */

import { execFileSync, spawn } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

import type { Page } from "@playwright/test";

import { restoreOwnerRegistry, saveOwnerRegistry } from "../../scripts/lib/owner-registry.mjs";

import { BIG_COUNT, bigFolder, countIn } from "./big";
import { clearClipboard, setClipboardFiles } from "./clipboard";
import { chooserOpen, chooserWindow, ENV, expect, invoke, paths, test } from "./fixtures";
import { recordLoaderWindows } from "./loader-windows";

// The loaders these tests start are the leg's to stop; any other is the owner's.
recordLoaderWindows();

// Playwright runs from apps/freally-ui; the repository is two folders up.
const REPO = resolve(process.cwd(), "..", "..");
const RELEASE_EXE = join(REPO, "target", "x86_64-pc-windows-msvc", "release", "freally-file-manager.exe");
const PASTE_KEY = String.raw`HKCU\Software\Classes\Directory\Background\shell\Freally.Paste\command`;
const DROP_KEY = String.raw`HKCU\Software\Classes\Directory\shellex\DragDropHandlers\Freally.Drop`;
const DROP_CLASS = String.raw`HKCU\Software\Classes\CLSID\{A7D2C004-C097-4C96-8F7A-5C970C097004}\InprocServer32`;

/** A registry value, or null when the key or value is absent. */
function regValue(key: string, name: string | null = null): string | null {
  try {
    const out = execFileSync("reg.exe", ["query", key, ...(name ? ["/v", name] : ["/ve"])], {
      windowsHide: true,
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"],
    });
    const line = out.split(/\r?\n/).find((l) => /REG_(EXPAND_)?SZ/.test(l));
    return line ? line.replace(/^.*?REG_(EXPAND_)?SZ\s+/, "").trim() : null;
  } catch {
    return null;
  }
}

/** Run a registered command line as Explorer would, `%V` / `%1` filled in. */
function runAsExplorer(command: string, folder: string): void {
  const filled = command.replace(/%V|%1/g, folder);
  const exe = filled.match(/^"([^"]+)"/)![1];
  const args = [...filled.slice(exe.length + 2).matchAll(/"([^"]*)"|(\S+)/g)].map((m) => m[1] ?? m[2]);
  spawn(exe, args, { detached: true, stdio: "ignore", windowsHide: true }).unref();
}

function twoFiles(dir: string): string[] {
  mkdirSync(dir, { recursive: true });
  const files = [join(dir, "alpha.txt"), join(dir, "beta.txt")];
  writeFileSync(files[0], "alpha");
  writeFileSync(files[1], "beta beta");
  return files;
}

const toast = (page: Page, text: RegExp) => page.locator(".toast").filter({ hasText: text }).last();

type Saved = Record<string, unknown> & { shell: Record<string, unknown> };

/** Freally's queue holds a job into `dest`. */
async function freallyHasJobInto(page: Page, dest: string): Promise<boolean> {
  const jobs = await invoke<{ dst: string | null }[]>(page, "list_jobs");
  const norm = (p: string) => p.replace(/\\/g, "/").toLowerCase().replace(/\/$/, "");
  return jobs.some((j) => j.dst !== null && norm(j.dst).startsWith(norm(dest)));
}

/** A moment for the owner watching to see what happened. */
const forTheOwner = (page: Page) => page.waitForTimeout(2_500);

/** Settings → Shell → copy handler, saved as the Settings dialog's Apply does. */
async function setCopyHandler(page: Page, engine: "ask" | "freally" | "windows"): Promise<void> {
  const now = await invoke<Saved>(page, "get_settings");
  await invoke(page, "update_settings", { dto: { ...now, shell: { ...now.shell, pasteEngine: engine } } });
}

test("Explorer: the entries are written for the release app; its paste brings up the chooser alone @shell.explorer-entries", async ({
  page,
}) => {
  test.skip(process.platform !== "win32", "Explorer's entries are Windows-only");
  test.skip(!existsSync(RELEASE_EXE), `no release app at ${RELEASE_EXE}`);
  // ⛔ Explorer's entries are the owner's own while the leg runs beside his
  // build (`--own-target`, 2026-12-05): this test would drive his registered
  // copy, and pointing the entries at the leg's build would leave them there.
  test.skip(
    Boolean(process.env.FM_E2E_TARGET_DIR),
    "the leg built into its own target beside the owner's build: Explorer's entries are his, untouched",
  );
  // His entries as found (found 2026-12-07: judged by the paste command alone,
  // his right-drag entries were taken away), put back exactly after.
  const saved = saveOwnerRegistry(test.info().outputPath("registry"));
  try {
    execFileSync(RELEASE_EXE, ["--register-shell"], { windowsHide: true, stdio: "ignore" });

    // The paste entry runs this very app on the folder chosen; the
    // right-drag menu's class points at a DLL that exists.
    const command = regValue(PASTE_KEY);
    expect(command).toBe(`"${RELEASE_EXE}" --paste "%V"`);
    expect(regValue(DROP_KEY)).toBe("{A7D2C004-C097-4C96-8F7A-5C970C097004}");
    const dll = regValue(DROP_CLASS);
    expect(dll && existsSync(dll), `the right-drag DLL: ${dll}`).toBe(true);

    // Copy two files in Explorer, then "Paste with Freally File Manager"
    // on a folder's empty space: the chooser's own window, two choices
    // with their icons; Freally File Manager copies there.
    const { dest } = paths("explorer-entries");
    setClipboardFiles([bigFolder(ENV.trees, "ExplorerCopy")]);
    runAsExplorer(command!, dest);
    const chooser = await chooserWindow(page);
    await expect(chooser.getByRole("main")).toContainText(dest);
    const choices = chooser.getByRole("main").getByRole("button");
    await expect(choices).toHaveCount(2);
    await expect(choices.nth(0)).toContainText("Windows Explorer");
    await expect(choices.nth(1)).toContainText("Freally File Manager");
    await expect(chooser.locator("img")).toHaveCount(2);
    await choices.nth(1).click();
    await expect.poll(() => chooserOpen(page)).toBe(false);
    // Freally did the job: it is in Freally's queue, and every file landed.
    await expect.poll(() => freallyHasJobInto(page, dest), { timeout: 15_000 }).toBe(true);
    await expect.poll(() => countIn(join(dest, "ExplorerCopy")), { timeout: 60_000 }).toBe(BIG_COUNT);
    await forTheOwner(page);
  } finally {
    execFileSync(RELEASE_EXE, ["--unregister-shell"], { windowsHide: true, stdio: "ignore" });
    restoreOwnerRegistry(saved);
    expect(restoreOwnerRegistry(saved), "the registry as it was found").toEqual([]);
  }
});

test("Explorer: a Cut pastes as a move, with Windows' own copy when chosen @shell.paste-move", async ({ page }) => {
  test.skip(process.platform !== "win32", "Explorer's paste is Windows-only");
  const { dest } = paths("explorer-cut");
  const source = bigFolder(ENV.trees, "ExplorerCut");
  setClipboardFiles([source], { cut: true });
  spawnPaste(dest);
  const chooser = await chooserWindow(page);
  await expect(chooser.getByRole("main")).toContainText("Moving 1 item(s) into");
  // A move on one drive is a rename, done at once: Windows shows no
  // progress window for it. Windows did it: everything is there, the
  // source is gone, and nothing went into Freally's queue.
  await chooser.getByRole("button", { name: /Windows Explorer/ }).click();
  await expect.poll(() => countIn(join(dest, "ExplorerCut")), { timeout: 60_000 }).toBe(BIG_COUNT);
  expect(await freallyHasJobInto(page, dest), "not Freally's queue").toBe(false);
  await expect.poll(() => existsSync(source), { message: "a move leaves nothing behind" }).toBe(false);
  await forTheOwner(page);
});

test("Explorer: Settings' copy handler skips the question, Freally or Windows @shell.paste-settings", async ({ page }) => {
  test.skip(process.platform !== "win32", "Explorer's paste is Windows-only");
  const before = (await invoke<Saved>(page, "get_settings")).shell.pasteEngine as "ask";
  try {
    for (const engine of ["freally", "windows"] as const) {
      await setCopyHandler(page, engine);
      const into = paths(`explorer-${engine}`).dest;
      setClipboardFiles(twoFiles(join(ENV.trees, `Explorer-${engine}`)));
      spawnPaste(into);
      await expect.poll(() => readdirSync(into).sort(), { timeout: 30_000 }).toEqual(["alpha.txt", "beta.txt"]);
      expect(chooserOpen(page), `${engine}: no question asked`).toBe(false);
    }
  } finally {
    await setCopyHandler(page, before);
  }
});

test("Explorer: a paste with nothing copied says so and opens nothing @shell.paste-empty", async ({ page }) => {
  test.skip(process.platform !== "win32", "Explorer's paste is Windows-only");
  clearClipboard();
  spawnPaste(paths("explorer-empty").dest);
  await expect(toast(page, /Clipboard has no files to paste/)).toBeVisible({ timeout: 20_000 });
  expect(chooserOpen(page)).toBe(false);
});

/**
 * The paste as the registered command runs it, against the running
 * app: a second launch of the leg's own app with `--paste <folder>`,
 * which hands the request to the first.
 */
function spawnPaste(folder: string): void {
  const exe = join(ENV.home, "freally-file-manager.exe");
  spawn(existsSync(exe) ? exe : RELEASE_EXE, ["--portable", "--paste", folder], {
    detached: true,
    stdio: "ignore",
    windowsHide: true,
    cwd: ENV.home || undefined,
  }).unref();
}

test("Explorer: other apps' copy handlers are found by name and DLL, and left alone unless Freally is the default @shell.copy-rivals", async ({
  page,
  guard,
}) => {
  // Read-only: what this PC has registered (TeraCopy on the owner's).
  const rivals = await invoke<{ name: string; clsid: string; dll: string; machineWide: boolean }[]>(page, "copy_rivals_list");
  for (const r of rivals) {
    expect(r.clsid).toMatch(/^\{[0-9A-F-]{36}\}$/i);
    expect(r.name.length).toBeGreaterThan(0);
    expect(r.clsid.toLowerCase().startsWith("{a7d2c0"), "Freally is never its own rival").toBe(false);
  }
  // Removing is refused while Freally is not the default copy handler:
  // nothing of another app's is touched by a stray call.
  const settings = await invoke<{ shell: { pasteEngine: string } }>(page, "get_settings");
  if (settings.shell.pasteEngine !== "freally") {
    // The refusal is the point: said to the guard first.
    guard.expect("copy_rivals_remove");
    const refused = await invoke(page, "copy_rivals_remove", { clsids: rivals.map((r) => r.clsid) }).then(
      () => null,
      (e: unknown) => String(e),
    );
    expect(refused).toContain("not the default copy handler");
    expect(await invoke(page, "copy_rivals_list")).toEqual(rivals);
  }
});

test("Explorer: a paste the window hands to Windows is copied by Windows' own copy @shell.system-paste", async ({ page }) => {
  test.skip(process.platform !== "win32", "Windows' own copy is Windows-only");
  const into = paths("system-paste").dest;
  const files = twoFiles(join(ENV.trees, "SystemPaste"));
  const report = await invoke<{ items: number }>(page, "system_paste", { verb: "copy", sources: files, destination: into });
  expect(report.items).toBe(2);
  await expect.poll(() => readdirSync(into).sort(), { timeout: 30_000 }).toEqual(["alpha.txt", "beta.txt"]);
});

test("Explorer: Windows 11's first menu is offered only to an installed copy on Windows 11 @shell.win11-menu", async ({ page, guard }) => {
  const status = await invoke<{ supported: boolean; installed: boolean; trusted: boolean }>(page, "shell_package_status");
  // The app leg runs a portable copy: it never writes Windows' menus.
  expect(status.supported, "a portable copy is never offered the package").toBe(false);
  // The refusal is the point: said to the guard first.
  guard.expect("shell_package_set");
  const refused = await invoke(page, "shell_package_set", { on: true }).then(
    () => null,
    (e: unknown) => String(e),
  );
  expect(refused).toContain("installed copy");
  expect(await invoke(page, "shell_package_status")).toEqual(status);
});
