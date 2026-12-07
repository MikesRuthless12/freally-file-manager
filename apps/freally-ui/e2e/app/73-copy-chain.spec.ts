/**
 * Roadmap 17.5aj — THE COPY CHAIN (owner, 2026-11-22: "when you do multiple
 * copying processes and it opens my app with it being the default copying
 * process, can we chain multiple small versions of the app one after the
 * other from top to bottom so that they are all 3 connected"; "maximize each
 * individual one to see the entire file list or restore it to go back to the
 * 3 chained together"; "when one ends it should remove that part of the
 * chain").
 *
 * Three pastes from Explorer, Freally the copier, each its own small panel,
 * chained top to bottom at one width; the arrow keys on one panel's bar move
 * the whole chain; Expand shows a copy in the main window (the chain closes
 * up), Back to the chain puts it in its place again; clean copies say Done and
 * leave, the chain closing up to nothing; a copy with a file it could not
 * read asks in the main window, and its panel stays, marked, until closed.
 *
 * The pastes are run as Explorer runs the registered paste command: a second
 * launch of the leg's own app with `--paste <folder>`, which hands the request
 * to the running one. ⛔ WebKit: never (several real windows); a real
 * three-paste run in Explorer is a `Live-To-Do-List.md` row (needs you watching).
 */

import { execFileSync, spawn } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

import type { Page } from "@playwright/test";

import { setClipboardFiles } from "./clipboard";
import { ENV, expect, invoke, paths, test } from "./fixtures";
import { recordLoaderWindows } from "./loader-windows";

// The loaders these tests start are the leg's to stop; any other is the owner's.
recordLoaderWindows();

const REPO = resolve(process.cwd(), "..", "..");
const RELEASE_EXE = join(REPO, "target", "x86_64-pc-windows-msvc", "release", "freally-file-manager.exe");
const user = process.env.USERNAME ?? "";

type Saved = Record<string, unknown> & { shell: Record<string, unknown>; network: Record<string, unknown> };
type Chain = { members: number[]; expanded: number[] };
type Place = { x: number; y: number; h: number };

/** The paste as the registered command runs it, against the running app. */
function spawnPaste(folder: string): void {
  const exe = join(ENV.home, "freally-file-manager.exe");
  spawn(existsSync(exe) ? exe : RELEASE_EXE, ["--portable", "--paste", folder], {
    detached: true,
    stdio: "ignore",
    windowsHide: true,
    cwd: ENV.home || undefined,
  }).unref();
}

/** A folder of `count` files of `size` bytes, each its own bytes. */
function tree(dir: string, count: number, size: number): string {
  mkdirSync(dir, { recursive: true });
  for (let i = 0; i < count; i += 1) {
    const bytes = Buffer.alloc(size, (i * 37 + 11) % 251);
    writeFileSync(join(dir, `part-${i}.bin`), bytes);
  }
  return dir;
}

/** Every open panel of the chain: the app's `chain.html` pages over CDP. */
function panels(page: Page): Page[] {
  return (
    page
      .context()
      .browser()
      ?.contexts()
      .flatMap((c) => c.pages())
      .filter((p) => /chain\.html/.test(p.url()) && !p.isClosed()) ?? []
  );
}

/** The panel of `job`. */
async function panelOf(page: Page, job: number): Promise<Page> {
  for (const p of panels(page)) {
    const id = await p.getByTestId("chain-panel").getAttribute("data-job", { timeout: 10_000 }).catch(() => null);
    if (Number(id) === job) return p;
  }
  throw new Error(`no panel for job ${job}`);
}

/** Where a panel's window is, in the screen's logical pixels. */
const place = (p: Page): Promise<Place> =>
  p.evaluate(() => ({ x: window.screenX, y: window.screenY, h: window.outerHeight }));

const chainState = (page: Page) => invoke<Chain>(page, "chain_state");

/** The visible panels top to bottom, each one panel's height under the last, at one x. */
async function expectChained(page: Page, jobs: number[]): Promise<Place[]> {
  const at: Place[] = [];
  for (const job of jobs) at.push(await place(await panelOf(page, job)));
  for (let i = 1; i < at.length; i += 1) {
    expect(at[i].x, "one width, one column").toBe(at[0].x);
    expect(Math.abs(at[i].y - at[i - 1].y - at[i - 1].h), `panel ${i + 1} hangs from panel ${i}`).toBeLessThanOrEqual(2);
  }
  return at;
}

test("copy chain: three pastes, three chained panels; the chain moves as one; expand and back; clean ones leave, a troubled one stays @window.copy-chain", async ({
  page,
}) => {
  test.setTimeout(240_000);
  test.skip(process.platform !== "win32", "Explorer's paste is Windows-only");
  const before = await invoke<Saved>(page, "get_settings");
  const { dest } = paths("copy-chain");
  const sources = [0, 1, 2].map((i) => tree(join(ENV.trees, `Chain-${i}`), 4, 512 * 1024));
  const intos = [0, 1, 2].map((i) => join(dest, `into-${i}`));
  try {
    // Freally copies Explorer's pastes, slowly enough to see three at once:
    // copies on one drive queue, so the second and third wait their turn.
    await invoke(page, "update_settings", {
      dto: {
        ...before,
        shell: { ...before.shell, pasteEngine: "freally" },
        // 64 KiB/s: each 2 MiB copy takes half a minute, so none can say Done
        // and leave while the test still looks at it (at 512 KiB/s the first
        // ended in four seconds: "no panel for job 55", 2026-12-05).
        network: { ...before.network, mode: "fixed", fixedBytesPerSecond: 64 * 1024 },
      },
    });

    // Three pastes, three panels, chained in the order they came.
    for (const [i, src] of sources.entries()) {
      mkdirSync(intos[i], { recursive: true });
      setClipboardFiles([src]);
      spawnPaste(intos[i]);
      await expect.poll(() => panels(page).length, { timeout: 20_000, message: `paste ${i + 1}'s panel` }).toBe(i + 1);
      await expect.poll(async () => (await chainState(page)).members.length).toBe(i + 1);
    }
    const jobs = (await chainState(page)).members;
    expect(jobs).toHaveLength(3);
    const first = await expectChained(page, jobs);
    // Each says what its copy does: the first copies, the others wait.
    await expect((await panelOf(page, jobs[2])).getByTestId("chain-status")).toHaveText(/Waiting|Copying/);

    // The arrow keys on one panel's bar move the whole chain.
    const grip = (await panelOf(page, jobs[0])).getByTestId("chain-grip");
    await grip.focus();
    await grip.press("ArrowDown");
    await grip.press("ArrowDown");
    await expect.poll(async () => (await place(await panelOf(page, jobs[2]))).y).toBe(first[2].y + 20);
    await expectChained(page, jobs);
    await grip.press("ArrowUp");
    await grip.press("ArrowUp");

    // Expand: the second copy in the main window with its files; the chain
    // closes up around it. Back to the chain: in its place again.
    await (await panelOf(page, jobs[1])).getByTestId("chain-expand").click();
    await expect.poll(async () => (await chainState(page)).expanded).toEqual([jobs[1]]);
    await expect(page.getByTestId("chain-restore")).toBeVisible();
    await expect.poll(async () => (await place(await panelOf(page, jobs[2]))).y).toBe(first[1].y);
    await page.getByTestId("chain-restore").click();
    await expect.poll(async () => (await chainState(page)).expanded).toEqual([]);
    await expectChained(page, jobs);

    // The cap lifted: each clean copy says Done and leaves; the chain closes
    // up to nothing, and every byte landed.
    await invoke(page, "update_settings", { dto: { ...before, shell: { ...before.shell, pasteEngine: "freally" } } });
    await expect.poll(() => panels(page).length, { timeout: 60_000, message: "3, 2, 1, 0" }).toBe(0);
    for (const into of intos) {
      const landed = readdirSync(into);
      expect(landed).toHaveLength(1);
      expect(readdirSync(join(into, landed[0])).sort()).toEqual(["part-0.bin", "part-1.bin", "part-2.bin", "part-3.bin"]);
    }
    expect((await chainState(page)).members).toEqual([]);
  } finally {
    await invoke(page, "update_settings", { dto: before });
  }
});

test("copy chain: a copy with a file it can't read asks in the main window, and its panel stays, marked, until closed @window.copy-chain", async ({
  page,
}) => {
  test.setTimeout(120_000);
  test.skip(process.platform !== "win32" || !user, "the access list is Windows' own");
  const before = await invoke<Saved>(page, "get_settings");
  const base = paths("copy-chain-trouble").dest;
  const src = join(base, "Locked");
  const into = join(base, "into");
  const locked = join(src, "locked.txt");
  const allow = () => execFileSync("icacls", [locked, "/remove:d", user], { stdio: "ignore", windowsHide: true });
  if (existsSync(locked)) allow();
  mkdirSync(src, { recursive: true });
  mkdirSync(into, { recursive: true });
  writeFileSync(join(src, "ok.txt"), "fine\n");
  writeFileSync(locked, "locked away\n");
  execFileSync("icacls", [locked, "/deny", `${user}:(R)`], { stdio: "ignore", windowsHide: true });
  try {
    await invoke(page, "update_settings", { dto: { ...before, shell: { ...before.shell, pasteEngine: "freally" } } });
    setClipboardFiles([src]);
    spawnPaste(into);
    await expect.poll(() => panels(page).length, { timeout: 20_000 }).toBe(1);
    const [job] = (await chainState(page)).members;

    // The question needs the full window: the copy is shown there, its panel
    // out of the chain while it is.
    const prompt = page.getByRole("alertdialog").filter({ hasText: "A transfer failed" });
    await expect(prompt).toBeVisible({ timeout: 30_000 });
    await expect.poll(async () => (await chainState(page)).expanded).toEqual([job]);
    await prompt.getByRole("button", { name: "Skip", exact: true }).click();
    await expect(prompt).toBeHidden();

    // Back in the chain, it says it ended with something to look at, and stays.
    await page.getByTestId("chain-restore").click();
    const panel = await panelOf(page, job);
    await expect(panel.getByTestId("chain-panel")).toHaveAttribute("data-phase", "done-problems", { timeout: 30_000 });
    await page.waitForTimeout(3_000);
    expect(panels(page), "a troubled copy's panel stays past Done's two seconds").toHaveLength(1);
    await expect(panel.getByTestId("chain-show-problems")).toBeVisible();
    // Closed by the person, it leaves; the chain is empty.
    await panel.getByTestId("chain-close").click();
    await expect.poll(() => panels(page).length).toBe(0);
    expect((await chainState(page)).members).toEqual([]);
    expect(readdirSync(join(into, "Locked"))).toEqual(["ok.txt"]);
  } finally {
    allow();
    await invoke(page, "update_settings", { dto: before });
  }
});
