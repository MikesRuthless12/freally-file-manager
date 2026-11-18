/**
 * The default copy handler on the real Windows Explorer, the owner's
 * scenario (2026-11-17), in order:
 *  1. the first start: Freally File Manager chosen as the default copy
 *     handler;
 *  2. Ctrl+V in a folder window, Ctrl+V on the desktop, a drag between
 *     folder windows: each goes to Freally, no question;
 *  3. Settings → Shell set to Ask every time: Ctrl+V brings up the chooser,
 *     Freally File Manager chosen: it still goes to the app;
 *  4. Ctrl+V again, Windows Explorer chosen: Windows' own copy does it;
 *  5. Windows' own right-click Paste asks too.
 * `explorer-driver.ps1` does what a person would (keyboard, mouse, menus).
 */

import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

import type { Page } from "@playwright/test";

import { BIG_COUNT, bigFolder, countIn, watchForWindowsProgress } from "../app/big";
import { setClipboardFiles } from "../app/clipboard";
import { chooserOpen, chooserWindow, ENV, expect, invoke, test } from "../app/fixtures";

test.describe.configure({ mode: "serial" });

const DRIVER = resolve(process.cwd(), "e2e", "explorer", "explorer-driver.ps1");

function drive(command: string, ...args: string[]): string {
  return execFileSync(
    "powershell.exe",
    ["-NoProfile", "-STA", "-ExecutionPolicy", "Bypass", "-File", DRIVER, command, ...args],
    { encoding: "utf8", windowsHide: true },
  ).trim();
}

/** Two small files in a fresh folder. */
function files(name: string): string[] {
  const dir = join(ENV.trees, name);
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(dir, { recursive: true });
  const made = [join(dir, `${name}-a.txt`), join(dir, `${name}-b.txt`)];
  made.forEach((f, i) => writeFileSync(f, `${name} ${i}`));
  return made;
}

function folder(name: string): string {
  const dir = join(ENV.dest, name);
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(dir, { recursive: true });
  return dir;
}

const names = (dir: string) => readdirSync(dir).sort();
/** A moment for the owner watching to see who did the job. */
const forTheOwner = (page: Page) => page.waitForTimeout(3_000);
const opened: string[] = [];

/** Whether Freally's handler is loaded in Explorer process `pid`. */
function handlerIn(pid: string): boolean {
  const out = execFileSync(
    "powershell.exe",
    ["-NoProfile", "-Command", `(Get-Process -Id ${Number(pid)}).Modules | Where-Object ModuleName -like 'freally_shellext*' | Measure-Object | Select-Object -ExpandProperty Count`],
    { encoding: "utf8", windowsHide: true },
  ).trim();
  return Number(out) > 0;
}

/**
 * A folder window, once Freally's handler is inside its Explorer process.
 * Found 2026-11-17: after Explorer restarts, a folder window can open in a
 * new Explorer process, which the app's watcher reaches a moment later; a
 * paste in that moment is Windows' own. The steps paste once it is there.
 */
async function openFolder(path: string): Promise<string> {
  const hwnd = drive("open", path);
  opened.push(hwnd);
  const pid = drive("pid", hwnd);
  await expect
    .poll(() => handlerIn(pid), { timeout: 30_000, message: "Freally's handler in this window's Explorer" })
    .toBe(true);
  return hwnd;
}

/** Freally's queue holds a job into `dest`. */
async function freallyHasJobInto(page: Page, dest: string): Promise<boolean> {
  const jobs = await invoke<{ dst: string | null }[]>(page, "list_jobs");
  const norm = (p: string) => p.replace(/\\/g, "/").toLowerCase().replace(/\/$/, "");
  return jobs.some((j) => j.dst !== null && norm(j.dst).startsWith(norm(dest)));
}

test.afterAll(() => {
  for (const hwnd of opened) drive("close", hwnd);
});

test("1. the first start: the licence, then Freally File Manager as the default copy handler", async ({ page }) => {
  // A fresh profile's "When done" is Exit (Phase 42): the app would close
  // after the first paste's copy (found 2026-11-17). The pass keeps it
  // open, as the benchmark does; the footer reads it as the page loads.
  await page.evaluate(() => localStorage.setItem("freally-after-done", "keep-open"));
  await page.reload();
  const agree = page.getByRole("button", { name: "I Agree" });
  const question = page.getByRole("dialog", { name: "Who copies files in Explorer?" });
  // The page draws one of them first: the licence (a fresh profile), or the question.
  await expect(agree.or(question)).toBeVisible({ timeout: 30_000 });
  if (await agree.isVisible()) {
    await page.getByLabel("End User License Agreement").last().focus();
    await page.keyboard.press("End");
    await agree.click();
  }
  await expect(question).toBeVisible();
  await question.getByRole("button", { name: /^\s*Freally File Manager/ }).click();
  await expect(question).toBeHidden();
  expect((await invoke<{ shell: { pasteEngine: string } }>(page, "get_settings")).shell.pasteEngine).toBe("freally");

  // The copy handler is loaded into Explorer by the app (a few seconds).
  await expect
    .poll(
      () =>
        execFileSync(
          "powershell.exe",
          ["-NoProfile", "-Command", "(Get-Process explorer).Modules | Where-Object ModuleName -like 'freally_shellext*' | Measure-Object | Select-Object -ExpandProperty Count"],
          { encoding: "utf8", windowsHide: true },
        ).trim(),
      { timeout: 30_000, message: "the copy handler in Explorer" },
    )
    .not.toBe("0");
});

/** Explorer's loaded modules whose names match (every explorer.exe). */
function explorerModules(like: string): number {
  const out = execFileSync(
    "powershell.exe",
    ["-NoProfile", "-Command", `(Get-Process explorer).Modules | Where-Object ModuleName -like '${like}' | Measure-Object | Select-Object -ExpandProperty Count`],
    { encoding: "utf8", windowsHide: true },
  ).trim();
  return Number(out) || 0;
}

test("1b. made the default, another app's copy handler (TeraCopy) is asked about and removed", async ({ page }) => {
  // Found 2026-11-17: TeraCopy's copy handler answers Explorer's Ctrl+V
  // before Freally's. Freally made the default asks to remove it.
  const question = page.getByTestId("copy-rivals");
  const asked = await question.waitFor({ timeout: 10_000 }).then(
    () => true,
    () => false,
  );
  test.skip(!asked, "no other app's copy handler is registered on this PC");
  await expect(question).toContainText("TeraCopy");
  // Needs you: Windows asks for permission (TeraCopy's entries are for
  // every account). Click Yes; Explorer then restarts.
  console.log("▶ NEEDS YOU: click Yes on Windows' permission prompt (removing TeraCopy's copy hook)");
  await page.getByTestId("copy-rivals-remove").click();
  await expect(question).toBeHidden({ timeout: 180_000 });
  await expect.poll(() => explorerModules("TeraCopy*"), { timeout: 60_000, message: "TeraCopy's hook out of Explorer" }).toBe(0);
  await expect
    .poll(() => explorerModules("freally_shellext*"), { timeout: 30_000, message: "Freally's handler back in the new Explorer" })
    .not.toBe(0);
});

test("2a. Ctrl+V in a folder window goes to Freally, no question", async ({ page }) => {
  const dest = folder("ctrlv");
  setClipboardFiles([bigFolder(ENV.trees, "CtrlV")]);
  const hwnd = await openFolder(dest);
  drive("paste", hwnd);
  // Freally did the job: in its queue, every file landed, no question.
  await expect.poll(() => freallyHasJobInto(page, dest), { timeout: 20_000 }).toBe(true);
  await expect.poll(() => countIn(join(dest, "CtrlV")), { timeout: 60_000 }).toBe(BIG_COUNT);
  expect(chooserOpen(page), "no question: Freally is the default").toBe(false);
  await forTheOwner(page);
});

test("2b. Ctrl+V on the desktop goes to Freally", async ({ page }) => {
  const desktop = execFileSync("powershell.exe", ["-NoProfile", "-Command", "[Environment]::GetFolderPath('Desktop')"], {
    encoding: "utf8",
    windowsHide: true,
  }).trim();
  const [one] = files("Freally explorer pass");
  const landed = join(desktop, "Freally explorer pass-a.txt");
  rmSync(landed, { force: true });
  setClipboardFiles([one]);
  const hwnd = await openFolder(desktop);
  try {
    drive("paste", hwnd);
    await expect.poll(() => existsSync(landed), { timeout: 30_000 }).toBe(true);
    expect(await freallyHasJobInto(page, desktop), "Freally did the copy").toBe(true);
  } finally {
    rmSync(landed, { force: true });
  }
});

test("2c. a drag between folder windows goes to Freally", async ({ page }) => {
  const [first] = files("drag");
  const dest = folder("drag");
  const from = await openFolder(join(ENV.trees, "drag"));
  const into = await openFolder(dest);
  drive("place", from, "40");
  drive("place", into, "720");
  drive("drag", from, "drag-a.txt", into);
  await expect.poll(() => names(dest), { timeout: 30_000 }).toContain("drag-a.txt");
  expect(await freallyHasJobInto(page, dest), "Freally did it").toBe(true);
  void first;
});

test("3. Settings: Ask every time; Ctrl+V asks, and Freally File Manager chosen goes to the app", async ({ page }) => {
  await page.locator("footer").getByRole("button", { name: /settings/i }).click();
  const sheet = page.getByRole("dialog").filter({ has: page.locator(".tabs") }).first();
  await sheet.locator(".tabs button").filter({ hasText: /^\s*Shell/ }).click();
  // TeraCopy's way (owner, 2026-11-17): the copy handler registered, not
  // the default: each paste asks.
  await expect(sheet.getByTestId("settings-register-copy-handler")).toBeChecked();
  await sheet.getByTestId("settings-default-copy-handler").uncheck();
  await sheet.getByRole("button", { name: "OK" }).click();
  await expect(sheet).toBeHidden();
  expect((await invoke<{ shell: { pasteEngine: string } }>(page, "get_settings")).shell.pasteEngine).toBe("ask");

  const dest = folder("ask-freally");
  setClipboardFiles([bigFolder(ENV.trees, "AskFreally")]);
  const hwnd = await openFolder(dest);
  drive("paste", hwnd);
  const chooser = await chooserWindow(page);
  await page.waitForTimeout(1_500); // the owner sees the question
  await chooser.getByRole("button", { name: /Freally File Manager/ }).click();
  await expect.poll(() => freallyHasJobInto(page, dest), { timeout: 20_000 }).toBe(true);
  await expect.poll(() => countIn(join(dest, "AskFreally")), { timeout: 60_000 }).toBe(BIG_COUNT);
  await forTheOwner(page);
});

test("4. Ctrl+V again, Windows Explorer chosen: Windows' own copy does it", async ({ page }) => {
  const dest = folder("ask-windows");
  setClipboardFiles([bigFolder(ENV.trees, "AskWindows")]);
  const hwnd = await openFolder(dest);
  drive("paste", hwnd);
  const chooser = await chooserWindow(page);
  await page.waitForTimeout(1_500); // the owner sees the question
  const windowsShowed = watchForWindowsProgress();
  await chooser.getByRole("button", { name: /Windows Explorer/ }).click();
  await expect.poll(() => countIn(join(dest, "AskWindows")), { timeout: 60_000 }).toBe(BIG_COUNT);
  expect(await windowsShowed, "Windows' own copy progress window").toBe(true);
  expect(await freallyHasJobInto(page, dest), "not Freally: Windows copied it").toBe(false);
  await forTheOwner(page);
});

test("5. Windows' own right-click Paste asks too", async ({ page }) => {
  const dest = folder("menu-paste");
  setClipboardFiles([bigFolder(ENV.trees, "MenuPaste")]);
  const hwnd = await openFolder(dest);
  drive("menupaste", hwnd);
  const chooser = await chooserWindow(page);
  await page.waitForTimeout(1_500); // the owner sees the question
  const windowsShowed = watchForWindowsProgress();
  await chooser.getByRole("button", { name: /Windows Explorer/ }).click();
  await expect.poll(() => countIn(join(dest, "MenuPaste")), { timeout: 60_000 }).toBe(BIG_COUNT);
  expect(await windowsShowed, "Windows' own copy progress window").toBe(true);
  await forTheOwner(page);
});

test("5b. Windows 11's first menu: Freally's Paste is there, and asks who copies", async ({ page }) => {
  const status = await invoke<{ supported: boolean; installed: boolean; trusted: boolean }>(page, "shell_package_status");
  test.skip(!status.supported, "not Windows 11, or the menu package is not beside this build");
  // Unattended (the owner away): Windows' prompt to trust the package's
  // certificate would wait for a Yes no one can give. The step waits for
  // him (a Live-To-Do row), unless the certificate is trusted already.
  test.skip(
    !status.trusted && !status.installed && process.env.FREALLY_PASS_UNATTENDED === "1",
    "NEEDS YOU: Windows asks once to trust the menu's certificate; run again with the owner at the PC",
  );
  if (!status.installed) {
    // Needs you, once: Windows asks permission to trust the package's
    // certificate (Yes). The package then installs for this account.
    console.log("▶ NEEDS YOU: click Yes on Windows' permission prompt (Freally in Windows 11's first menu)");
    await invoke(page, "shell_package_set", { on: true });
  }
  await expect
    .poll(async () => (await invoke<{ installed: boolean }>(page, "shell_package_status")).installed, { timeout: 60_000 })
    .toBe(true);
  const dest = folder("win11-menu");
  setClipboardFiles([bigFolder(ENV.trees, "Win11Menu")]);
  const hwnd = await openFolder(dest);
  // In the first menu, not under "Show more options".
  drive("menuitem", hwnd, "Paste with Freally File Manager");
  const chooser = await chooserWindow(page);
  await page.waitForTimeout(1_500); // the owner sees the question
  await chooser.getByRole("button", { name: /Freally File Manager/ }).click();
  await expect.poll(() => freallyHasJobInto(page, dest), { timeout: 20_000 }).toBe(true);
  await expect.poll(() => countIn(join(dest, "Win11Menu")), { timeout: 60_000 }).toBe(BIG_COUNT);
  await forTheOwner(page);
});

test("6. the app closed, Freally the default: Ctrl+V still goes to Freally, which starts by itself", async ({ page }) => {
  const saved = await invoke<Record<string, unknown> & { shell: Record<string, unknown> }>(page, "get_settings");
  await invoke(page, "update_settings", { dto: { ...saved, shell: { ...saved.shell, pasteEngine: "freally" } } });
  // The small loader (no window) that keeps the handler in Explorer runs.
  await expect
    .poll(() => processCount("--copy-handler"), { timeout: 20_000, message: "the copy handler's loader" })
    .toBeGreaterThan(0);
  const dest = folder("app-closed");
  setClipboardFiles([bigFolder(ENV.trees, "AppClosed")]);
  const hwnd = await openFolder(dest);
  // Quit the app, as closing it from the tray does: only its own process.
  execFileSync("taskkill", ["/pid", String(process.env.FREALLY_APP_PID), "/f"], { windowsHide: true, stdio: "ignore" });
  await expect.poll(() => processCount("", Number(process.env.FREALLY_APP_PID)), { timeout: 15_000 }).toBe(0);
  drive("paste", hwnd);
  // Freally starts on its own from the paste and copies every file.
  await expect.poll(() => countIn(join(dest, "AppClosed")), { timeout: 90_000 }).toBe(BIG_COUNT);
});

/** freally-ui processes: whose command line holds `arg`, or the one `pid`. */
function processCount(arg: string, pid?: number): number {
  const filter = pid
    ? `ProcessId = ${pid}`
    : `Name = 'freally-file-manager.exe' AND CommandLine LIKE '%${arg}%'`;
  const out = execFileSync(
    "powershell.exe",
    ["-NoProfile", "-Command", `(Get-CimInstance Win32_Process -Filter "${filter}" | Measure-Object).Count`],
    { encoding: "utf8", windowsHide: true },
  );
  return Number(out.trim()) || 0;
}
