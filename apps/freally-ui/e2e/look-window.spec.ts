/**
 * The new main window (owner, 2026-11-17: TeraCopy's kind of window, "on
 * par or better"), photographed in both themes for the owner: the history
 * column with a running job, a queued one and past jobs; the job pane's
 * File list, Target, Options, Status and Log tabs; a past job opened.
 *
 *     WINDOW_SHOTS=v1 pnpm exec playwright test e2e/look-window.spec.ts --project=chromium
 */

import { mkdirSync } from "node:fs";

import type { Page } from "@playwright/test";

import { expect, NO_CURSOR, test } from "./fixtures/test";
import { fullSettings } from "./fixtures/settings";

const OUT = "../../target/visual";
const label = process.env.WINDOW_SHOTS ?? "";

function seed(settings: unknown) {
  const now = Date.now();
  const job = (id: number, state: string, name: string, done: number, total: number) => ({
    id,
    queueId: 0,
    kind: "copy",
    state,
    src: `C:\\Users\\me\\Pictures\\${name}`,
    dst: "D:\\Backup\\Pictures",
    name,
    subpath: null,
    bytesDone: done,
    bytesTotal: total,
    filesDone: Math.round((done / total) * 4781),
    filesTotal: 4781,
    rateBps: state === "running" ? 812_000_000 : 0,
    etaSeconds: state === "running" ? 14 : null,
    startedAtMs: now - 60_000,
    finishedAtMs: null,
    lastError: null,
  });
  const past = (rowId: number, kind: string, status: string, src: string, dst: string, files: number, bytes: number, ago: number, failed = 0) => ({
    rowId,
    kind,
    status,
    startedAtMs: now - ago,
    finishedAtMs: now - ago + 90_000,
    srcRoot: src,
    dstRoot: dst,
    totalBytes: bytes,
    filesOk: files,
    filesFailed: failed,
    verifyAlgo: "xxhash3-64",
    optionsJson: null,
  });
  const handlers: Record<string, unknown> = {
    get_settings: settings,
    list_jobs: [job(41, "running", "2026", 7_600_000_000, 18_600_000_000), job(42, "pending", "Holidays", 0, 9_200_000_000)],
    history_search: [
      past(12, "move", "succeeded", "D:\\Projects\\Old renders", "E:\\Archive\\Renders", 212, 3_900_000_000, 3_600_000),
      past(11, "copy", "succeeded", "C:\\Users\\me\\Music\\Collections", "D:\\Backup\\Music", 4781, 18_600_000_000, 7_200_000, 2),
      past(10, "copy", "succeeded", "C:\\Users\\me\\Documents\\Taxes", "D:\\Backup\\Documents", 5, 4_600_000_000, 86_400_000),
      past(9, "verify", "succeeded", "D:\\Backup\\Pictures", "D:\\Backup\\Pictures", 2140, 9_200_000_000, 90_000_000),
      past(8, "copy", "cancelled", "C:\\Users\\me\\Videos", "F:\\Videos", 573, 3_200_000_000, 172_800_000),
      past(7, "copy", "failed", "C:\\Users\\me\\Desktop\\Old", "G:\\Stick", 12, 120_000_000, 259_200_000, 3),
    ],
    history_items: Array.from({ length: 40 }, (_, i) => ({
      jobRowId: 11,
      src: `C:\\Users\\me\\Music\\Collections\\Album ${Math.floor(i / 10) + 1}\\Track ${String(i + 1).padStart(2, "0")}.flac`,
      dst: `D:\\Backup\\Music\\Collections\\Album ${Math.floor(i / 10) + 1}\\Track ${String(i + 1).padStart(2, "0")}.flac`,
      size: 31_000_000 + i * 1_000_000,
      status: i === 7 || i === 23 ? "skipped" : "ok",
      hashHex: (0x3671_08d0 + i * 7919).toString(16).padStart(16, "0"),
      errorCode: null,
      errorMsg: null,
      timestampMs: now - 7_000_000 + i * 1000,
    })),
    favorites_list: [
      { id: "a", label: "Pictures", kind: "destination", path: "D:\\Backup\\Pictures", destination: "", hotkey: "" },
      { id: "b", label: "Renders", kind: "destination", path: "E:\\Archive\\Renders", destination: "", hotkey: "" },
    ],
    favorites_recent_pairs: [
      { source: "C:\\x", destination: "D:\\Backup\\Music", usedAtMs: now - 7_200_000 },
      { source: "C:\\y", destination: "F:\\Videos", usedAtMs: now - 172_800_000 },
      { source: "C:\\z", destination: "D:\\Backup\\Documents", usedAtMs: now - 86_400_000 },
    ],
    open_folders: ["C:\\Users\\me\\Downloads", "D:\\Projects\\Site"],
    list_drives: [
      { root: "C:\\", label: "Windows", freeBytes: 212e9, totalBytes: 953e9 },
      { root: "D:\\", label: "Backup", freeBytes: 295e9, totalBytes: 1863e9 },
      { root: "E:\\", label: "Archive", freeBytes: 1.2e12, totalBytes: 3.6e12 },
      { root: "F:\\", label: "USB stick", freeBytes: 3.1e9, totalBytes: 58e9 },
    ],
    destination_free_bytes: 295.5e9,
    error_log: [],
  };
  const mock = (window as unknown as { __freally_e2e__?: { setHandler(c: string, f: () => unknown): void } }).__freally_e2e__;
  for (const [cmd, value] of Object.entries(handlers)) mock?.setHandler(cmd, () => value);
}

async function shot(page: Page, name: string, theme: string) {
  mkdirSync(OUT, { recursive: true });
  await page.waitForTimeout(400);
  // The fleet cursor stays out of the picture (it is where the click was).
  await page.screenshot({ path: `${OUT}/window-${label}-${theme}-${name}.png`, style: NO_CURSOR });
}

for (const theme of ["dark", "light"] as const)
  test(`the main window, ${theme}`, async ({ page, tauri }) => {
    test.skip(!label, "set WINDOW_SHOTS=<label>");
    void tauri;
    await page.setViewportSize({ width: 1280, height: 780 });
    const settings = fullSettings() as { general: Record<string, unknown> };
    settings.general = { ...settings.general, theme };
    await page.addInitScript(seed, settings);
    await page.goto("/");
    await expect(page.getByTestId("history-rail")).toBeVisible();
    await expect(page.getByTestId("history-card").first()).toBeVisible();

    await page.getByRole("row").first().click();
    // The running head (owner, 2026-11-17: TeraCopy's running view, "with
    // commas for the numbers"): some seconds of speed, the files in flight
    // and two that failed, sent as the engine sends them.
    // Paths as long as the owner's, so one that runs under the graph shows.
    const dir = "C:\\Users\\me\\Desktop\\Havoc Software (2)\\Havoc Software\\Freally\\renders\\hardware\\dark\\frames";
    const into = "C:\\Users\\me\\Downloads\\Havoc Software (2)\\Havoc Software\\Freally\\renders\\hardware\\dark\\frames";
    const file = (seq: number, name: string, phase: string, done: number, total: number, message: string | null = null) =>
      tauri.emit("file-activity", { jobId: 41, seq, phase, src: `${dir}\\${name}`, dst: `${into}\\${name}`, bytesDone: done, bytesTotal: total, isDir: false, message });
    await file(1, "IMG_0398.CR3", "done", 31e6, 31e6);
    await file(2, "IMG_0399.CR3", "error", 0, 29e6, "Access is denied.");
    await file(3, "IMG_0400.CR3", "error", 0, 30e6, "The file is in use.");
    await file(4, "IMG_0401.CR3", "start", 0, 32e6);
    for (let i = 0; i < 14; i++) {
      const rateBps = 560e6 + Math.round(Math.sin(i / 2.2) * 170e6) + i * 8e6;
      await tauri.emit("job-progress", {
        id: 41,
        bytesDone: 7.6e9 + i * 3e8,
        bytesTotal: 18.6e9,
        filesDone: 1_201_562 + i * 37,
        filesTotal: 2_450_118,
        rateBps,
        etaSeconds: 5_760 - i,
      });
      await file(4, "IMG_0401.CR3", "progress", Math.min(32e6, (i + 1) * 2.4e6), 32e6);
      await page.waitForTimeout(540);
    }
    await expect(page.getByTestId("running-head")).toBeVisible();
    await expect(page.getByTestId("running-figures")).toContainText(/1,20\d,\d{3}/);
    // The speed is drawn faintly across the whole head, behind its labels,
    // with no box around it (owner, 2026-11-17, on the release app: "the
    // green is overlapping my labels"; "can it go with a transparent
    // background … like Teracopy's does in the background of the labels?"),
    // at the window's usual width and a narrow one.
    const head = page.getByTestId("running-head");
    for (const width of [1280, 1000]) {
      await page.setViewportSize({ width, height: 780 });
      await page.waitForTimeout(200);
      const graph = await head.getByTestId("running-speed").boundingBox();
      const whole = await head.boundingBox();
      expect(graph!.width, `at ${width} px, the graph spans the head`).toBeGreaterThanOrEqual(whole!.width - 2);
      expect(graph!.height, `at ${width} px, the graph spans the head`).toBeGreaterThanOrEqual(whole!.height - 2);
      expect(await head.locator(".plot-screen").count(), "no box around the graph").toBe(0);
      const fill = await head.locator(".plot-fill").first().evaluate((el) => Number(getComputedStyle(el).fillOpacity));
      expect(fill, "the fill is faint: the labels read over it").toBeLessThanOrEqual(0.35);
    }
    await page.setViewportSize({ width: 1280, height: 780 });
    await shot(page, "1-running", theme);

    await page.getByTestId("history-card").nth(1).getByRole("button").first().click();
    await shot(page, "2-past-job-files", theme);

    await page.getByTestId("rail-new-job").click();
    for (const [n, name] of [["3", "Target"], ["4", "Options"], ["5", "Status"], ["6", "Log"]] as const) {
      await page.getByRole("tab", { name, exact: true }).click();
      await shot(page, `${n}-${name.toLowerCase()}`, theme);
    }
  });
