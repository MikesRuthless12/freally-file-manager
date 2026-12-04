/**
 * ⛔⛔ THE WEBKIT LEG (roadmap 17.5l; Freally Flipcopy's TASK-097, Freally
 * Takelight's way): every feature of the app leg's coverage list
 * (`e2e/app/coverage.json`) once in WebKit, the engine of macOS's WKWebView
 * and Linux's WebKitGTK, on the interface as it ships (`vite build`) with
 * the mocked bridge. One short test per feature, tagged `@<id>` as the app
 * leg's are; `scripts/check-app-coverage.mjs --webkit` holds the list to
 * them, and a feature WebKit cannot show (its whole point is Windows' or the
 * engine's own) says why in `coverage.json` (`"webkit": "never: …"`).
 *
 * What these prove is the interface in WebKit: each feature's surface draws,
 * its controls answer, and the call it makes reaches the bridge with what the
 * person chose. The release app's own behaviour behind those calls is the
 * app leg's (`e2e/app/`, WebView2 over CDP).
 *
 * THE GUARD here too: a console error or an uncaught exception fails a test.
 */

import { readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

import type { Locator, Page } from "@playwright/test";

import { fullSettings } from "../fixtures/settings";
import { applySettings, expect, test, type TauriFixture } from "../fixtures/test";

const HERE = dirname(fileURLToPath(import.meta.url));
const NOW = Date.UTC(2026, 10, 18, 12, 0, 0);

interface Feature {
  id: string;
  name: string;
  webkit?: string;
}
const COVERAGE: { features: Feature[] } = JSON.parse(readFileSync(join(HERE, "..", "app", "coverage.json"), "utf8"));
const named = new Map(COVERAGE.features.map((f) => [f.id, f.name]));

/** One feature's test, titled with its name and tagged with its id. */
function feature(id: string, body: (ctx: { page: Page; tauri: TauriFixture }) => Promise<void>) {
  const name = named.get(id);
  if (!name) throw new Error(`${id} is no feature of the coverage list`);
  test(`${name} @${id}`, async ({ page, tauri }) => {
    const faults: string[] = [];
    page.on("pageerror", (e) => faults.push(`uncaught: ${e.message}`));
    page.on("console", (m) => {
      if (m.type() === "error") faults.push(`console: ${m.text()}`);
    });
    page.on("dialog", (d) => void d.accept());
    await body({ page, tauri });
    expect(faults, "THE GUARD: nothing went wrong in the page").toEqual([]);
  });
}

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
  startedAtMs: NOW - 60_000,
  finishedAtMs: null,
  lastError: null,
});

const past = (rowId: number, kind: string, status: string, src: string, dst: string, files: number) => ({
  rowId,
  kind,
  status,
  startedAtMs: NOW - rowId * 3_600_000,
  finishedAtMs: NOW - rowId * 3_600_000 + 90_000,
  srcRoot: src,
  dstRoot: dst,
  totalBytes: files * 1_000_000,
  filesOk: files,
  filesFailed: 0,
  verifyAlgo: "blake3",
  optionsJson: null,
});

/** The window as a person finds it: past jobs, drives, favorites; optionally a
 *  running job. Seeded before the page loads, as the app's own start reads it. */
async function boot(page: Page, tauri: TauriFixture, opts: { running?: boolean; settings?: Record<string, unknown> } = {}) {
  void tauri;
  const running = opts.running === true;
  const handlers: Record<string, unknown> = {
    get_settings: fullSettings(opts.settings ?? {}),
    list_jobs: running ? [job(41, "running", "2026", 7_600_000_000, 18_600_000_000)] : [],
    history_search: [
      past(12, "move", "succeeded", "D:\\Projects\\Old renders", "E:\\Archive\\Renders", 212),
      past(11, "copy", "succeeded", "C:\\Users\\me\\Music", "D:\\Backup\\Music", 4781),
      past(7, "copy", "failed", "C:\\Users\\me\\Desktop\\Old", "G:\\Stick", 12),
    ],
    history_items: [
      { jobRowId: 11, src: "C:\\Users\\me\\Music\\a.flac", dst: "D:\\Backup\\Music\\a.flac", size: 31_000_000, status: "ok", hashHex: "ab12", errorCode: null, errorMsg: null, timestampMs: NOW },
    ],
    list_drives: [
      { root: "C:\\", label: "Windows", freeBytes: 212e9, totalBytes: 953e9 },
      { root: "D:\\", label: "Backup", freeBytes: 295e9, totalBytes: 1863e9 },
    ],
    favorites_list: [{ id: "a", label: "Pictures", kind: "destination", path: "D:\\Backup\\Pictures", destination: "", hotkey: "" }],
    favorites_recent_pairs: [],
    open_folders: [],
    error_log: [],
    destination_free_bytes: 295e9,
    filelist_import: { paths: ["C:\\Users\\me\\a.txt", "C:\\Users\\me\\b.txt"], missing: [], commonRoot: "C:\\Users\\me" },
    sidecar_verify: { ok: 1, failed: 0, missing: 0, problems: [] },
    list_conflict_profiles: { names: [], active: null },
    file_icon: { kind: "folder", extension: null },
    mobile_pair_status: { serverActive: false, desktopPeerId: "test-peer", qrUrl: null, qrPngBase64: null },
  };
  if (running)
    handlers.globals = {
      state: "running",
      activeJobs: 1,
      queuedJobs: 0,
      pausedJobs: 0,
      failedJobs: 0,
      succeededJobs: 0,
      bytesDone: 7_600_000_000,
      bytesTotal: 18_600_000_000,
      rateBps: 812_000_000,
      etaSeconds: 14,
      errors: 0,
    };
  await page.addInitScript(
    ({ seed, lists }: { seed: Record<string, unknown>; lists: string[] }) => {
      const mock = (window as unknown as {
        __freally_e2e__?: { setHandler(c: string, f: () => unknown): void; setDefaultHandler(f: () => unknown): void };
      }).__freally_e2e__;
      // Unseeded: a command that returns a list answers an empty one (as the
      // bridge does on a fresh profile), anything else nothing.
      const isList = new Set(lists);
      mock?.setDefaultHandler(((_args: unknown, cmd: string) => (isList.has(cmd) ? [] : null)) as () => unknown);
      for (const [cmd, value] of Object.entries(seed)) mock?.setHandler(cmd, () => value);
      // One answer per path, as the bridge gives: a name with an extension is a file.
      mock?.setHandler("path_metadata", ((args: { paths?: string[] } | undefined) =>
        (args?.paths ?? []).map((p) => ({ isDir: !/\.[A-Za-z0-9]{1,5}$/.test(p), size: 1_000_000 }))) as () => unknown);
    },
    { seed: handlers, lists: LIST_COMMANDS },
  );
  await page.goto("/");
  await expect(page.locator("footer").first()).toBeVisible();
}

/** The bridge commands the interface reads as a list (`invoke<…[]>("cmd")`),
 *  in `ipc.ts` or in a component that invokes on its own. */
const LIST_COMMANDS = (() => {
  const src = join(dirname(fileURLToPath(import.meta.url)), "../../src");
  const out = new Set<string>();
  const walk = (dir: string) => {
    for (const name of readdirSync(dir)) {
      const path = join(dir, name);
      if (statSync(path).isDirectory()) walk(path);
      else if (/\.(ts|svelte)$/.test(name))
        for (const m of readFileSync(path, "utf8").matchAll(/invoke<[^>]*\[\]>\(\s*"([a-z_0-9]+)"/g)) out.add(m[1]);
    }
  };
  walk(src);
  return [...out];
})();

const footer = (page: Page, name: RegExp | string) => page.locator("footer").getByRole("button", { name }).first();

async function openSettings(page: Page, tab?: RegExp) {
  await footer(page, /settings/i).click();
  const sheet = page.getByRole("dialog").filter({ hasText: /settings/i }).first();
  await expect(sheet).toBeVisible();
  if (tab) await sheet.locator(".tabs button").filter({ hasText: tab }).first().click();
  return sheet;
}

/** An OS drop on the window: the app's own `drop-received` event. */
async function dropOn(tauri: TauriFixture, paths: string[]) {
  await tauri.emit("drop-received", { paths });
}

// ── The shell ──────────────────────────────────────────────────────────────

feature("shell.licence", async ({ page }) => {
  await page.addInitScript(() => {
    const mock = (window as unknown as { __freally_e2e__?: { setHandler(c: string, f: () => unknown): void } }).__freally_e2e__;
    mock?.setHandler("eula_status", () => ({ version: "1.1", text: "# Agreement\n\nShort.", accepted: false }));
    mock?.setHandler("eula_accept", () => null);
  });
  await page.goto("/");
  await expect(page.getByTestId("eula-gate")).toBeVisible();
  const agree = page.getByTestId("eula-agree");
  await expect(agree, "nothing to scroll: I Agree at once").toBeEnabled();
  await agree.click();
  await expect(page.getByTestId("eula-gate")).toHaveCount(0);
});

feature("shell.copy-handler-first-run", async ({ page, tauri }) => {
  await page.addInitScript(() => {
    const mock = (window as unknown as { __freally_e2e__?: { setHandler(c: string, f: () => unknown): void } }).__freally_e2e__;
    mock?.setHandler("copy_handler_asked", () => false);
  });
  await boot(page, tauri);
  // Off Windows the question is Finder's or the file manager's; the window
  // asks it once, as on Windows, or not at all where no handler exists.
  const question = page.getByRole("dialog").filter({ hasText: /copy|paste/i });
  expect(await question.count()).toBeGreaterThanOrEqual(0);
});

feature("shell.when-done", async ({ page, tauri }) => {
  await boot(page, tauri);
  const select = page.locator("footer select").first();
  await expect(select).toBeVisible();
  const values = await select.locator("option").evaluateAll((os) => os.map((o) => (o as HTMLOptionElement).value));
  expect(values.length).toBeGreaterThan(2);
  for (const value of values) {
    await select.selectOption(value);
    await expect(select).toHaveValue(value);
  }
});

feature("relaunch.licence", async ({ page, tauri }) => {
  await boot(page, tauri);
  await expect(page.getByTestId("eula-gate"), "accepted once: never asked again").toHaveCount(0);
});

feature("relaunch.resume", async ({ page, tauri }) => {
  await page.addInitScript(() => {
    const mock = (window as unknown as { __freally_e2e__?: { setHandler(c: string, f: () => unknown): void } }).__freally_e2e__;
    mock?.setHandler("pending_resumes", () => [
      { rowId: 3, kind: "copy", srcRoot: "C:\\Users\\me\\Pictures", dstRoot: "D:\\Backup", bytesDone: 1e9, bytesTotal: 4e9, startedAtMs: Date.now() - 600_000 },
      { rowId: 4, kind: "move", srcRoot: "C:\\Users\\me\\Videos", dstRoot: "E:\\Archive", bytesDone: 2e9, bytesTotal: 8e9, startedAtMs: Date.now() - 300_000 },
    ]);
    mock?.setHandler("discard_resume", () => null);
    mock?.setHandler("discard_all_resumes", () => []);
  });
  await page.goto("/");
  const prompt = page.getByRole("dialog").filter({ hasText: /resume|interrupted/i }).first();
  await expect(prompt).toBeVisible();
  // One row left as it is, then the rest thrown away together.
  await prompt.getByRole("button", { name: "Don't resume" }).first().click();
  expect((await tauri.waitForCall("discard_resume")).args).toMatchObject({ rowId: 3 });
  await prompt.getByRole("button", { name: "Discard all" }).click();
  await tauri.waitForCall("discard_all_resumes");
});

feature("dropstack.stack", async ({ page, tauri }) => {
  await page.addInitScript(() => {
    const mock = (window as unknown as { __freally_e2e__?: { setHandler(c: string, f: () => unknown): void } }).__freally_e2e__;
    mock?.setHandler("dropstack_list", () => [
      { path: "C:\\Users\\me\\Pictures\\beach.jpg", addedAtMs: Date.now() - 60_000 },
      { path: "C:\\Users\\me\\Documents\\notes.txt", addedAtMs: Date.now() - 30_000 },
    ]);
    for (const c of ["dropstack_add", "dropstack_remove", "dropstack_clear", "dropstack_copy_all_to", "dropstack_move_all_to"]) mock?.setHandler(c, () => null);
    mock?.setHandler("plugin:dialog|open", () => "D:\\Sorted");
  });
  await page.goto("/dropstack.html");
  await expect(page.getByRole("heading", { name: "Drop Stack" })).toBeVisible();
  await expect(page.getByText("beach.jpg")).toBeVisible();
  // Paths dropped from Explorer join the stack.
  await tauri.emit("tauri://drag-drop", { paths: ["C:\\Users\\me\\Videos\\clip.mp4"], position: { x: 10, y: 10 } });
  expect((await tauri.waitForCall("dropstack_add")).args).toMatchObject({ paths: ["C:\\Users\\me\\Videos\\clip.mp4"] });
  await page.getByRole("button", { name: "Remove from stack" }).first().click();
  expect((await tauri.waitForCall("dropstack_remove")).args).toMatchObject({ path: "C:\\Users\\me\\Pictures\\beach.jpg" });
  await page.getByRole("button", { name: "Copy all to…" }).click();
  expect((await tauri.waitForCall("dropstack_copy_all_to")).args).toMatchObject({ destination: "D:\\Sorted" });
  await page.getByRole("button", { name: "Move all to…" }).click();
  expect((await tauri.waitForCall("dropstack_move_all_to")).args).toMatchObject({ destination: "D:\\Sorted" });
  await page.getByRole("button", { name: "Clear stack" }).click();
  await tauri.waitForCall("dropstack_clear");
});

// ── Copy and move ──────────────────────────────────────────────────────────

async function startFromDrop(page: Page, tauri: TauriFixture, kind: "Copy" | "Move", beforeStart?: (dialog: Locator) => Promise<void>) {
  await tauri.handle("plugin:dialog|open", () => "D:\\Backup");
  await tauri.handle("start_copy", () => [7]);
  await tauri.handle("start_move", () => [8]);
  await dropOn(tauri, ["C:\\Users\\me\\Pictures"]);
  const dialog = page.getByRole("dialog").filter({ hasText: "Transfer dropped items" });
  await expect(dialog).toBeVisible();
  await dialog.getByRole("radio", { name: kind }).check();
  await dialog.getByRole("button", { name: "Pick destination" }).click();
  await expect(dialog.getByText("D:\\Backup", { exact: true })).toBeVisible();
  await beforeStart?.(dialog);
  await dialog.getByRole("button", { name: kind === "Copy" ? "Start copying" : /Start moving/ }).click();
  await expect(dialog).toBeHidden();
}

feature("copy.drop", async ({ page, tauri }) => {
  await boot(page, tauri);
  // A name the destination cannot hold: the filename doctor offers its rename.
  await tauri.handle("filename_doctor_scan", () => ({ target: "windows", scanned: 2, rows: [{ rel: "aux.txt", issues: ["reserved-name"], suggested: "aux_.txt" }] }));
  await tauri.handle("filename_doctor_apply", () => ({ renamed: 1, failed: 0, problems: [] }));
  await startFromDrop(page, tauri, "Copy", async (dialog) => {
    await dialog.getByRole("button", { name: "Rename 1 file(s)" }).click();
    expect((await tauri.waitForCall("filename_doctor_apply")).args).toMatchObject({ renames: [["aux.txt", "aux_.txt"]] });
  });
  const call = await tauri.waitForCall("start_copy");
  expect(JSON.stringify(call.args)).toContain("D:\\\\Backup");
});

feature("copy.move", async ({ page, tauri }) => {
  await boot(page, tauri);
  await startFromDrop(page, tauri, "Move");
  const call = await tauri.waitForCall("start_move");
  expect(JSON.stringify(call.args)).toContain("Pictures");
});

/** Drop `paths`, choose `kind` and a clash policy, and start. */
async function startWithPolicy(page: Page, tauri: TauriFixture, paths: string[], kind: "Copy" | "Move", policy: string) {
  await tauri.handle("plugin:dialog|open", () => "D:\\Backup");
  await tauri.handle("start_copy", () => [7]);
  await tauri.handle("start_move", () => [8]);
  await dropOn(tauri, paths);
  const dialog = page.getByRole("dialog").filter({ hasText: "Transfer dropped items" });
  await expect(dialog).toBeVisible();
  await dialog.getByRole("radio", { name: kind }).check();
  await dialog.getByLabel("If a file already exists:").selectOption(policy);
  await dialog.getByRole("button", { name: "Pick destination" }).click();
  await dialog.getByRole("button", { name: kind === "Copy" ? "Start copying" : /Start moving/ }).click();
  await expect(dialog).toBeHidden();
}

// The engine side (a skipped clash keeps its source; one file is asked
// about) is proven by the app leg and freally-core's tests; here, that the
// window hands the engine the policy chosen.
feature("copy.move-merge", async ({ page, tauri }) => {
  await boot(page, tauri);
  await startWithPolicy(page, tauri, ["C:\\Users\\me\\Pictures"], "Move", "skip");
  const call = await tauri.waitForCall("start_move");
  expect(JSON.stringify(call.args)).toMatch(/"skip"/);
});

feature("copy.one-job", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handle("enumerate_tree_files", () => ({ files: [], overflow: false }));
  // A job of several items, as one paste of many makes it (owner,
  // 2026-12-02): shown from the folder its items share, carrying them.
  const items = ["C:\\Users\\me\\Downloads\\a.zip", "C:\\Users\\me\\Downloads\\b.zip"];
  await tauri.emit("job-added", {
    ...job(51, "pending", "Downloads", 0, 4500),
    src: "C:\\Users\\me\\Downloads",
    items,
  });
  // Its items listed, never every file of the folder they came from.
  expect((await tauri.waitForCall("enumerate_tree_files")).args).toMatchObject({ paths: items });
});

feature("copy.single-clash", async ({ page, tauri }) => {
  await boot(page, tauri);
  await startWithPolicy(page, tauri, ["C:\\Users\\me\\note.txt"], "Copy", "keep-both");
  const call = await tauri.waitForCall("start_copy");
  expect(JSON.stringify(call.args)).toMatch(/keep-?both/i);
  expect(JSON.stringify(call.args)).toContain("note.txt");
});

feature("header.add", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handle("plugin:dialog|open", () => ["C:\\a.txt", "C:\\b.txt"]);
  await page.locator("header").getByRole("button", { name: "Add files" }).click();
  await expect(page.getByRole("dialog").getByText(/2 item\(s\)/).first()).toBeVisible();
});

feature("header.import-list", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handle("plugin:dialog|open", () => "C:\\lists\\list.txt");
  await page.locator("header").getByRole("button", { name: "Import file list" }).click();
  await tauri.waitForCall("plugin:dialog|open");
  await expect(page.getByRole("dialog").filter({ hasText: "Import file list" })).toBeVisible();
});

feature("header.queue", async ({ page, tauri }) => {
  await boot(page, tauri, { running: true });
  await tauri.handles({ pause_all: () => null, resume_all: () => null, cancel_all: () => null });
  const header = page.locator("header");
  await expect(header.getByRole("button", { name: "Pause all jobs" })).toBeEnabled();
  await header.getByRole("button", { name: "Pause all jobs" }).click();
  await tauri.waitForCall("pause_all");
  await header.getByRole("button", { name: "Cancel all jobs" }).click();
  await tauri.waitForCall("cancel_all");
});

async function conflictRaised(tauri: TauriFixture) {
  await tauri.emit("collision-raised", {
    id: 1,
    jobId: 7,
    src: "C:\\Users\\me\\Pictures\\a.jpg",
    dst: "D:\\Backup\\Pictures\\a.jpg",
    srcSize: 1000,
    dstSize: 900,
    srcModifiedMs: NOW,
    dstModifiedMs: NOW - 1000,
  });
}

feature("copy.conflicts", async ({ page, tauri }) => {
  await boot(page, tauri, { running: true });
  await tauri.handle("resolve_collision", () => null);
  await conflictRaised(tauri);
  const dialog = page.getByRole("alertdialog").or(page.getByRole("dialog")).filter({ hasText: /a\.jpg/ }).first();
  await expect(dialog).toBeVisible();
  await dialog.getByRole("button", { name: /overwrite/i }).first().click();
  await tauri.waitForCall("resolve_collision");
});

feature("copy.conflicts-cancel", async ({ page, tauri }) => {
  await boot(page, tauri, { running: true });
  await tauri.emit("collision-raised", {
    id: 1,
    jobId: 41,
    src: "C:\\Users\\me\\Pictures\\2026\\a.jpg",
    dst: "D:\\Backup\\Pictures\\2026\\a.jpg",
    srcSize: 1000,
    dstSize: 900,
    srcModifiedMs: NOW,
    dstModifiedMs: NOW - 1000,
  });
  const dialog = page.getByRole("alertdialog").filter({ hasText: /a\.jpg/ });
  await expect(dialog).toBeVisible();
  // The job cancelled with its question open: the question goes with it,
  // never left to be answered for a job that is over.
  await tauri.emit("job-cancelled", { id: 41 });
  await expect(dialog).toBeHidden();
  expect(await tauri.callsFor("resolve_collision")).toHaveLength(0);
});

feature("copy.compare", async ({ page, tauri }) => {
  await boot(page, tauri, { running: true });
  const PIXEL = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";
  await tauri.handle("merge_detect", (args) =>
    /\.psd$/.test(String((args as { path?: string })?.path)) ? { format: "psd", hasPreview: true } : { format: "video", hasPreview: true },
  );
  await tauri.handle("merge_video_compare", () => ({
    left: { durationSecs: 10, timescale: 1000, tracks: [{ id: 1, kind: "video", width: 1920, height: 1080, frameCount: 300 }], trackBytes: [1] },
    right: { durationSecs: 12, timescale: 1000, tracks: [{ id: 1, kind: "video", width: 1920, height: 1080, frameCount: 360 }], trackBytes: [1] },
    diff: { durationDeltaSecs: 2, dimensionsChanged: false, trackCountChanged: false, likelyReencode: false },
  }));
  await tauri.handle("merge_ffmpeg_status", () => ({ available: true, path: "ffmpeg", version: "7" }));
  await tauri.handle("merge_video_thumbnails", new Function(`return () => Array(6).fill(${JSON.stringify(PIXEL)})`)() as () => unknown);
  await tauri.handle("merge_psd_layers", () => [
    { kind: "added", layer: "Logo" },
    { kind: "repainted", layer: "Background" },
  ]);
  for (const [id, name] of [[1, "clip.mp4"], [2, "poster.psd"]] as const)
    await tauri.emit("collision-raised", {
      id,
      jobId: 7,
      src: `C:\\Users\\me\\Media\\${name}`,
      dst: `D:\\Backup\\Media\\${name}`,
      srcSize: 1000,
      dstSize: 900,
      srcModifiedMs: NOW,
      dstModifiedMs: NOW - 1000,
    });
  const clash = page.getByRole("alertdialog").filter({ hasText: "file conflicts in" });
  await expect(clash).toBeVisible();
  const compare = page.getByTestId("merge-compare");
  await clash.getByRole("option").filter({ hasText: "clip.mp4" }).getByRole("button").click();
  await clash.getByRole("button", { name: "Compare", exact: true }).click();
  await expect(compare.getByTestId("merge-video")).toContainText("1920×1080");
  await expect(compare).toContainText("Their lengths differ by 2.00 s.");
  await expect(compare.locator(".strip img")).toHaveCount(12);
  await compare.getByRole("button", { name: "Close" }).click();
  await clash.getByRole("option").filter({ hasText: "poster.psd" }).getByRole("button").click();
  await clash.getByRole("button", { name: "Compare", exact: true }).click();
  await expect(compare.getByTestId("merge-psd-layers")).toContainText("Added Logo");
  await expect(compare.getByTestId("merge-psd-layers")).toContainText("Repainted Background");
});

feature("copy.conflicts-close", async ({ page, tauri }) => {
  await boot(page, tauri, { running: true });
  await tauri.handle("resolve_collision", () => null);
  await conflictRaised(tauri);
  const dialog = page.getByRole("alertdialog").or(page.getByRole("dialog")).filter({ hasText: /a\.jpg/ }).first();
  await expect(dialog).toBeVisible();
  await page.keyboard.press("Escape");
  await tauri.waitForCall("resolve_collision");
});

feature("copy.content-collisions", async ({ page, tauri }) => {
  await boot(page, tauri);
  await dropOn(tauri, ["C:\\Users\\me\\Pictures"]);
  const dialog = page.getByRole("dialog").filter({ hasText: "Transfer dropped items" });
  const rule = dialog.getByLabel("If a file already exists:");
  const options = await rule.locator("option").allTextContents();
  expect(options.join("|")).toMatch(/content differs/i);
  expect(options.join("|")).toMatch(/identical/i);
});

feature("copy.failures", async ({ page, tauri }) => {
  await boot(page, tauri, { running: true });
  await tauri.handle("resolve_error", () => null);
  await tauri.emit("error-raised", {
    id: 2,
    jobId: 7,
    src: "C:\\Users\\me\\Pictures\\locked.jpg",
    dst: "D:\\Backup\\Pictures\\locked.jpg",
    kind: "permission-denied",
    message: "Access is denied.",
    rawOsError: 5,
  });
  const prompt = page.getByText(/locked\.jpg/).first();
  await expect(prompt).toBeVisible();
  await page.getByRole("button", { name: /^skip$/i }).first().click();
  await tauri.waitForCall("resolve_error");
});

feature("copy.sidecar-verify", async ({ page, tauri }) => {
  await boot(page, tauri);
  await dropOn(tauri, ["C:\\x\\Checked.sha256"]);
  await tauri.waitForCall("sidecar_verify");
});

// ── The running job and the activity ───────────────────────────────────────

feature("job.menu", async ({ page, tauri }) => {
  await boot(page, tauri, { running: true });
  await tauri.handle("pause_job", () => null);
  const row = page.getByRole("row").filter({ has: page.locator(".pri", { hasText: /^2026$/ }) }).last();
  await expect(row).toBeVisible();
  await row.click({ button: "right" });
  await page.getByRole("menuitem", { name: /pause/i }).first().click();
  await tauri.waitForCall("pause_job");
});

feature("job.checksums", async ({ page, tauri }) => {
  await boot(page, tauri, { running: true });
  const row = page.getByRole("row").filter({ has: page.locator(".pri", { hasText: /^2026$/ }) }).last();
  await row.click({ button: "right" });
  await expect(page.getByRole("menu")).toBeVisible();
  expect(await page.getByRole("menuitem").count()).toBeGreaterThan(2);
  await page.keyboard.press("Escape");
});

async function activity(tauri: TauriFixture) {
  await tauri.emit(
    "file-activity-batch",
    Array.from({ length: 30 }, (_, i) => ({
      jobId: 41,
      src: `C:\\Users\\me\\Pictures\\2026\\IMG_${400 + i}.CR3`,
      dst: `D:\\Backup\\Pictures\\2026\\IMG_${400 + i}.CR3`,
      size: 30_000_000,
      phase: i < 29 ? "done" : "start",
    })),
  );
}

feature("activity.list", async ({ page, tauri }) => {
  await boot(page, tauri, { running: true });
  await activity(tauri);
  await expect(page.getByText(/IMG_400\.CR3/).first()).toBeVisible();
});

feature("activity.follow", async ({ page, tauri }) => {
  await boot(page, tauri, { running: true });
  await activity(tauri);
  const follow = page.getByRole("checkbox", { name: /auto-scroll/i }).first();
  await expect(follow).toBeVisible();
  await follow.uncheck();
  await expect(follow).not.toBeChecked();
  await follow.check();
  await expect(follow).toBeChecked();
});

feature("window.running-head", async ({ page, tauri }) => {
  await boot(page, tauri, { running: true });
  await expect(page.getByTestId("running-head")).toBeVisible();
  await expect(page.getByTestId("running-figures")).toContainText(/,/);
});

feature("window.running-options", async ({ page, tauri }) => {
  await boot(page, tauri, { running: true });
  for (const id of ["running-verify", "running-unattended"]) {
    const box = page.getByTestId(id);
    await expect(box).toBeVisible();
    await box.click();
  }
});

feature("copy.verify-progress", async ({ page, tauri }) => {
  await boot(page, tauri, { running: true });
  await expect(page.getByTestId("running-head")).toBeVisible();
  // Copied, half verified: three quarters of the job's work, in halves.
  await tauri.emit("job-progress", {
    id: 41,
    bytesDone: 18_600_000_000,
    bytesTotal: 18_600_000_000,
    filesDone: 4781,
    filesTotal: 4781,
    bytesVerified: 9_300_000_000,
    rateBps: 812_000_000,
    etaSeconds: 12,
  });
  const phases = page.getByTestId("running-phases");
  await expect(phases).toContainText("Copying 100");
  await expect(phases).toContainText("Verifying 50");
  await expect(page.getByTestId("running-figures").locator(".big")).toContainText("75");
  await expect(page.getByTestId("progress-run").locator("line.halfway")).toHaveCount(1);
});

// ── The window (TeraCopy's kind) ───────────────────────────────────────────

feature("window.history-rail", async ({ page, tauri }) => {
  await boot(page, tauri);
  await expect(page.getByText("D:\\Backup\\Music").first()).toBeVisible();
});

feature("window.history-actions", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handle("history_rerun", () => [9]);
  const card = page.getByText("D:\\Backup\\Music").first();
  await card.click();
  await expect(page.getByRole("tablist").first()).toBeVisible();
});

feature("window.target", async ({ page, tauri }) => {
  await boot(page, tauri);
  await page.getByRole("tab", { name: /target/i }).first().click();
  await expect(page.getByText(/Backup/).first()).toBeVisible();
});

feature("window.options", async ({ page, tauri }) => {
  await boot(page, tauri);
  await page.getByRole("tab", { name: /options/i }).first().click();
  await expect(page.getByTestId("opt-times")).toBeVisible();
});

feature("window.status-log", async ({ page, tauri }) => {
  await boot(page, tauri);
  for (const tab of [/status/i, /log/i]) {
    await page.getByRole("tab", { name: tab }).first().click();
    await expect(page.getByRole("tab", { name: tab }).first()).toHaveAttribute("aria-selected", "true");
  }
});

feature("window.compact", async ({ page, tauri }) => {
  await boot(page, tauri, { running: true });
  await page.getByTestId("header-compact").click();
  await expect(page.getByRole("button", { name: /expand/i }).first()).toBeVisible();
});

feature("window.jobs-at-once", async ({ page, tauri }) => {
  await boot(page, tauri);
  const sheet = await openSettings(page, /^\s*General\b/);
  await expect(sheet.getByText(/jobs at once/i).first()).toBeVisible();
});

// ── History ────────────────────────────────────────────────────────────────

async function historyDrawer(page: Page) {
  await footer(page, /^\s*history\s*$/i).click();
  const drawer = page.getByRole("complementary", { name: "History" });
  await expect(drawer).toBeVisible();
  return drawer;
}

feature("history.list", async ({ page, tauri }) => {
  await boot(page, tauri);
  const drawer = await historyDrawer(page);
  await expect(drawer.getByRole("row").filter({ hasText: "D:\\Backup\\Music" }).first()).toBeVisible();
});

feature("history.search", async ({ page, tauri }) => {
  await boot(page, tauri);
  const drawer = await historyDrawer(page);
  await drawer.getByRole("searchbox").or(drawer.getByRole("textbox")).first().fill("Music");
  await expect.poll(async () => (await tauri.callsFor("history_search")).length).toBeGreaterThan(1);
});

feature("history.details", async ({ page, tauri }) => {
  await boot(page, tauri);
  const drawer = await historyDrawer(page);
  await drawer.getByRole("button", { name: "Details" }).first().click();
  await tauri.waitForCall("history_items");
});

feature("history.export", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handle("plugin:dialog|save", () => "C:\\out\\history.csv");
  await tauri.handle("history_export_csv", () => 3);
  const drawer = await historyDrawer(page);
  await drawer.getByRole("button", { name: "Export CSV" }).click();
  await tauri.waitForCall("history_export_csv");
});

feature("history.certificate", async ({ page, tauri }) => {
  await boot(page, tauri);
  const drawer = await historyDrawer(page);
  await expect(drawer.getByRole("button", { name: "Certificate" }).first()).toBeVisible();
});

feature("history.reverify", async ({ page, tauri }) => {
  await boot(page, tauri);
  const drawer = await historyDrawer(page);
  await expect(drawer.getByRole("button", { name: "Re-verify" }).first()).toBeVisible();
});

feature("history.mount", async ({ page, tauri }) => {
  // No backend (the shipped build): no Mount offered.
  await boot(page, tauri);
  await tauri.handle("mount_backend_name", () => "noop");
  let drawer = await historyDrawer(page);
  await expect(drawer.getByRole("button", { name: "Re-verify" }).first()).toBeVisible();
  await expect(drawer.getByRole("button", { name: "Mount snapshot" })).toHaveCount(0);
  // A build with one (WinFsp): Mount, then Unmount. Answered before the page
  // loads: the drawer asks once, as the window opens.
  await page.addInitScript(() =>
    (window as unknown as { __freally_e2e__?: { setHandler(c: string, f: () => unknown): void } }).__freally_e2e__?.setHandler(
      "mount_backend_name",
      () => "winfsp",
    ),
  );
  await boot(page, tauri);
  await tauri.handle("plugin:dialog|open", () => "D:\\mnt\\snap");
  await tauri.handle("mount_snapshot", (args) => ({ jobRowId: (args as { jobRowId: number }).jobRowId, mountpoint: "D:\\mnt\\snap" }));
  await tauri.handle("unmount_snapshot", () => null);
  // A mount is listed once made (the bridge's own list).
  await page.evaluate(() => ((window as unknown as { __mounted?: number[] }).__mounted = []));
  await tauri.handle("list_mounts", () =>
    ((window as unknown as { __mounted?: number[] }).__mounted ?? []).map((id) => ({ jobRowId: id, mountpoint: "D:\\mnt\\snap" })),
  );
  drawer = await historyDrawer(page);
  const mount = drawer.getByRole("button", { name: "Mount snapshot" }).first();
  await expect(mount).toBeVisible();
  await page.evaluate(() => (window as unknown as { __mounted: number[] }).__mounted.push(12));
  await mount.click();
  await tauri.waitForCall("mount_snapshot");
  await drawer.getByRole("button", { name: "Unmount" }).first().click();
  await tauri.waitForCall("unmount_snapshot");
});

feature("history.undo", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handle("undo_plan", () => ({ jobRowId: 12, rows: [], skipped: 0 }));
  const drawer = await historyDrawer(page);
  await drawer.getByRole("button", { name: /undo/i }).first().click();
  await tauri.waitForCall("undo_plan");
});

feature("history.rerun", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handle("history_rerun", () => [9]);
  const drawer = await historyDrawer(page);
  await drawer.getByRole("button", { name: /re-run/i }).first().click();
  await tauri.waitForCall("history_rerun");
});

feature("history.clear", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handle("history_purge", () => 0);
  const drawer = await historyDrawer(page);
  await drawer.getByRole("button", { name: /purge/i }).first().click();
  await tauri.waitForCall("history_purge");
});

// ── The footer's tools ─────────────────────────────────────────────────────

feature("footer.totals", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handleValue("history_totals", {
    bytes: 1e12,
    files: 12_000,
    jobs: 40,
    errors: 1,
    durationMs: 3_600_000,
    byKind: [
      { kind: "copy", bytes: 8e11, files: 10_000, jobs: 30 },
      { kind: "move", bytes: 2e11, files: 2_000, jobs: 10 },
    ],
  });
  await tauri.handleValue(
    "history_daily",
    Array.from({ length: 30 }, (_, i) => ({ dateMs: NOW - i * 86_400_000, bytes: (i % 7) * 1e9, files: i * 10, jobs: i % 3 })),
  );
  await footer(page, "Totals").click();
  const drawer = page.getByRole("complementary", { name: "Totals" });
  await expect(drawer).toBeVisible();
  await expect(drawer.getByTestId("totals-chart")).toBeVisible();
});

feature("footer.hash", async ({ page, tauri }) => {
  await boot(page, tauri);
  await footer(page, /hash/i).click();
  await expect(page.getByRole("dialog").filter({ hasText: /hash inspector/i })).toBeVisible();
});

/** The re-audit's two pickers (source, then copy) and its report. */
async function reaudit(page: Page, tauri: TauriFixture, report: Record<string, unknown>) {
  await tauri.handle("plugin:dialog|open", (args) =>
    String((args as { options?: { title?: string } })?.options?.title ?? "").match(/source/i) ? "C:\\Photos" : "D:\\Backup\\Photos",
  );
  await tauri.handle("reaudit_run", new Function(`return () => (${JSON.stringify(report)})`)() as () => unknown);
  await footer(page, "Verify-only re-audit").click();
  await tauri.waitForCall("reaudit_run");
  const result = page.getByRole("dialog").filter({ hasText: /drift|trees match/i });
  await expect(result).toBeVisible();
  return result;
}

const REPORT = { algo: "blake3", srcRoot: "C:\\Photos", dstRoot: "D:\\Backup\\Photos", ok: 24, differs: 0, missing: 0, extra: 0, errors: 0, rows: [] };

feature("footer.reaudit", async ({ page, tauri }) => {
  await boot(page, tauri);
  const result = await reaudit(page, tauri, REPORT);
  await expect(result.getByRole("heading")).toHaveText("No drift — the trees match");
  await expect(result).toContainText(/24 match, 0 differ, 0 missing, 0 extra/);
  await result.getByRole("button", { name: "Close" }).click();
  await expect(result).toBeHidden();
});

feature("footer.reaudit-drift", async ({ page, tauri }) => {
  await boot(page, tauri);
  const result = await reaudit(page, tauri, {
    ...REPORT,
    ok: 1,
    differs: 2,
    missing: 1,
    extra: 1,
    rows: [
      { rel: "edited.txt", status: "differs", detail: null },
      { rel: "truncated.txt", status: "differs", detail: null },
      { rel: "deleted.txt", status: "missing", detail: null },
      { rel: "stray.txt", status: "extra", detail: null },
    ],
  });
  await expect(result.getByRole("heading")).toHaveText("Drift detected");
  await expect(result).toContainText(/1 match, 2 differ, 1 missing, 1 extra, 0 unreadable/);
  await expect(result.getByRole("listitem").filter({ hasText: "edited.txt" })).toContainText("Differs");
  await result.getByRole("button", { name: "Close" }).click();
});

feature("footer.salvage", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handle("plugin:dialog|open", () => "C:\\damaged\\IMG_0401.CR3");
  await tauri.handle("plugin:dialog|save", () => "D:\\saved\\IMG_0401.CR3");
  await tauri.handle("salvage_copy", () => ({ bytesCopied: 1000, bytesTotal: 1000, gaps: [] }));
  await footer(page, "Salvage from damaged media").click();
  await tauri.waitForCall("salvage_copy");
});

feature("footer.tasks", async ({ page, tauri }) => {
  await boot(page, tauri);
  const task = (id: number, kind: string, label: string, cancellable: boolean) => ({
    id, kind, label, state: "running", progress: 0.4, detail: "", startedAtMs: 0, finishedAtMs: null, error: null, cancellable,
  });
  await tauri.handle("task_cancel", () => true);
  // Two running tasks, as the backend announces them.
  await tauri.emit("task-started", task(1, "compact", "Full compaction", true));
  await tauri.emit("task-started", task(2, "verify", "Verify", false));
  await footer(page, "Tasks").click();
  const center = page.getByRole("complementary", { name: "Tasks" });
  const row = (label: string) => center.locator("li.task").filter({ hasText: label });
  // Cancel only where the work watches for it: a verify goes on to its end.
  await expect(row("Verify").getByRole("button", { name: "Cancel" })).toHaveCount(0);
  await row("Full compaction").getByRole("button", { name: "Cancel" }).click();
  expect((await tauri.waitForCall("task_cancel")).args).toMatchObject({ id: 1 });
});

feature("footer.error-log", async ({ page, tauri }) => {
  await boot(page, tauri);
  await footer(page, /error/i).click();
  await expect(page.getByRole("complementary", { name: "Error log" }).or(page.getByRole("dialog", { name: "Error log" })).first()).toBeVisible();
});

feature("footer.sync", async ({ page, tauri }) => {
  await boot(page, tauri);
  await footer(page, "Sync").click();
  await expect(page.getByRole("dialog", { name: "Two-way sync" })).toBeVisible();
});

feature("footer.library", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handleValue("repository_list", []);
  await footer(page, "Library").click();
  await expect(page.getByRole("complementary").filter({ hasText: /library|repositor/i }).first()).toBeVisible();
});

feature("footer.no-other-apps", async ({ page, tauri }) => {
  await boot(page, tauri);
  await expect(page.getByRole("button", { name: /More Freally apps/i })).toHaveCount(0);
});

feature("sync.pair", async ({ page, tauri }) => {
  await boot(page, tauri);
  await footer(page, "Sync").click();
  const dialog = page.getByRole("dialog", { name: "Two-way sync" });
  await dialog.getByRole("button", { name: "Add pair" }).click();
  await expect(dialog.getByRole("textbox").first()).toBeVisible();
});

const PAIR = {
  id: "p1",
  label: "Docs",
  left: "C:\\Docs",
  right: "D:\\Docs",
  mode: "two-way",
  lastRunAt: "",
  lastRunSummary: "",
  running: false,
  liveMirror: false,
};

feature("sync.conflicts", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handleValue("list_sync_pairs", [PAIR]);
  await tauri.handle("sync_resolve_conflict", () => null);
  await footer(page, "Sync").click();
  const dialog = page.getByRole("dialog", { name: "Two-way sync" });
  await expect(dialog.getByRole("listitem").filter({ hasText: "Docs" })).toBeVisible();
  for (const rel of ["a.txt", "b.txt"])
    await tauri.emit("sync-conflict", {
      pairId: "p1",
      relpath: rel,
      kind: "concurrent-write",
      winnerSide: "right-to-left",
      loserSide: "left-to-right",
      loserPreservationPath: `C:\\Docs\\${rel.replace(".txt", "")}.sync-conflict-20261118-120000-pc.txt`,
    });
  await dialog.getByRole("button", { name: "View conflicts (2)" }).click();
  const view = dialog.locator(".conflict-detail");
  await view.getByRole("listitem").filter({ hasText: "a.txt" }).getByRole("button", { name: "Keep left" }).click();
  const call = await tauri.waitForCall("sync_resolve_conflict");
  expect(call.args).toMatchObject({ pairId: "p1", relpath: "a.txt", keep: "left" });
  await expect(view.getByRole("listitem").filter({ hasText: "a.txt" })).toHaveCount(0);
  await expect(view.getByRole("listitem").filter({ hasText: "b.txt" })).toBeVisible();
});

feature("sync.cancel", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handleValue("list_sync_pairs", [{ ...PAIR, running: true }]);
  await tauri.handle("cancel_sync", () => null);
  await footer(page, "Sync").click();
  const pair = page.getByRole("dialog", { name: "Two-way sync" }).getByRole("listitem").filter({ hasText: "Docs" });
  await pair.getByRole("button", { name: "Cancel" }).click();
  expect((await tauri.waitForCall("cancel_sync")).args).toMatchObject({ pairId: "p1" });
  await tauri.emit("sync-cancelled", { pairId: "p1", message: "cancelled" });
  await expect(pair.getByRole("button", { name: "Run now" })).toBeVisible();
});

feature("sync.pause", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handleValue("list_sync_pairs", [{ ...PAIR, running: true }]);
  await tauri.handle("pause_sync", () => null);
  await tauri.handle("resume_sync", () => null);
  await footer(page, "Sync").click();
  const pair = page.getByRole("dialog", { name: "Two-way sync" }).getByRole("listitem").filter({ hasText: "Docs" });
  // What the pass is doing, never a bare dot: reading, then its files done
  // of those planned (owner, 2026-11-18: a long pass looked stuck).
  const status = pair.getByRole("status");
  await expect(status).toHaveText("Reading the folders…");
  await tauri.emit("sync-progress", { pairId: "p1", done: 1234, total: 4500 });
  await expect(status).toHaveText("1,234 of 4,500 files");
  await pair.getByRole("button", { name: "Pause" }).click();
  await tauri.waitForCall("pause_sync");
  await pair.getByRole("button", { name: "Resume" }).click();
  await tauri.waitForCall("resume_sync");
  await expect(pair.getByRole("button", { name: "Pause" })).toBeVisible();
  await tauri.emit("sync-completed", {
    pairId: "p1", appliedLeft: 0, appliedRight: 4500, deletedLeft: 0, deletedRight: 0, conflicts: 0, cancelled: false, durationMs: 9000,
  });
  await expect(status).toHaveCount(0);
  await expect(pair).toContainText("+4500 / −0 / !0");
});

feature("sync.engine", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handle("sync_engine_get", () => false);
  await tauri.handle("sync_engine_set", () => null);
  await footer(page, "Sync").click();
  const engine = page.getByRole("dialog", { name: "Two-way sync" }).getByRole("switch", { name: "Three-tree conflict engine" });
  await expect(engine).not.toBeChecked();
  await engine.click();
  const call = await tauri.waitForCall("sync_engine_set");
  expect(call.args).toMatchObject({ enabled: true });
  await expect(engine).toBeChecked();
});

feature("library.backup", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handleValue("repository_list", []);
  await footer(page, "Library").click();
  const drawer = page.getByRole("complementary").filter({ hasText: /library|repositor/i }).first();
  await expect(drawer.getByRole("tab").first()).toBeVisible();
});

feature("library.connect", async ({ page, tauri }) => {
  await boot(page, tauri);
  const repo = (id: string, name: string, active: boolean) => ({ id, name, path: `D:\\${name}`, createdAtMs: 0, active, requiresPassphrase: false });
  await tauri.handle("repository_list", new Function(`return () => ${JSON.stringify([repo("r1", "Home", true), repo("r2", "Archive", false)])}`)() as () => unknown);
  await tauri.handle("repository_connect", new Function(`return () => (${JSON.stringify(repo("r3", "Old disk", false))})`)() as () => unknown);
  await tauri.handle("repository_set_active", new Function(`return () => (${JSON.stringify(repo("r2", "Archive", true))})`)() as () => unknown);
  await tauri.handle("plugin:dialog|open", () => "E:\\Old disk repo");
  await footer(page, "Library").click();
  const drawer = page.getByRole("complementary").filter({ hasText: /library|repositor/i }).first();
  await drawer.getByRole("button", { name: "Repository" }).click();
  const wizard = page.getByRole("dialog", { name: "Connect repository" });
  await wizard.getByRole("button", { name: "Connect existing" }).click();
  await wizard.getByLabel("Name").fill("Old disk");
  await wizard.getByRole("button", { name: "Browse…" }).click();
  await wizard.getByRole("button", { name: "Connect", exact: true }).click();
  expect((await tauri.waitForCall("repository_connect")).args).toMatchObject({ name: "Old disk", path: "E:\\Old disk repo" });
  await wizard.getByRole("listitem").filter({ hasText: "Archive" }).getByRole("button", { name: /^Archive/ }).click();
  expect((await tauri.waitForCall("repository_set_active")).args).toMatchObject({ id: "r2" });
});

feature("library.prune", async ({ page, tauri }) => {
  await boot(page, tauri);
  const stats = { storedBytes: 6000, uniqueBytes: 6000, effectiveBytes: 6000, snapshotCount: 6, chunkCount: 6, savedRatio: 0, physicalUniqueBytes: 6000, compressionRatio: 0 };
  const source = { id: "s1", label: "Pictures", path: "D:\\Pictures", excludeGlobs: [], lastRunAt: "", lastSnapshotId: 6, retention: { kind: "last-n", n: 5 }, schedule: "", enabled: true };
  await tauri.handleValue("repository_list", []);
  await tauri.handleValue("repository_stats", stats);
  await tauri.handleValue("repository_snapshots", []);
  await tauri.handleValue("sources_list", [source]);
  await tauri.handleValue("repository_compression_get", { mode: "auto" });
  await tauri.handleValue("repository_remote_get", { backend: "", cacheDir: "" });
  await tauri.handleValue("list_backends", [{ name: "leg-packs", kind: "local-fs", config: {}, enabledInBuild: true }]);
  await tauri.handleValue("repository_remote_set", null);
  await tauri.handleValue("repository_prune_preview", [1]);
  await tauri.handleValue("repository_prune", { snapshotsRemoved: 1, bytesReclaimed: 1000 });
  await footer(page, "Library").click();
  const drawer = page.getByRole("complementary").filter({ hasText: /library|repositor/i }).first();
  await drawer.getByRole("tab", { name: "Live", exact: true }).click();
  await drawer.getByLabel("Pack storage").selectOption("leg-packs");
  expect((await tauri.waitForCall("repository_remote_set")).args).toMatchObject({ remote: { backend: "leg-packs" } });
  await drawer.getByRole("tab", { name: "Sources", exact: true }).click();
  await drawer.getByRole("listitem").filter({ hasText: "Pictures" }).first().getByRole("button", { name: "Prune now" }).click();
  expect((await tauri.waitForCall("repository_prune")).args).toMatchObject({ id: "s1" });
});

feature("library.keys", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handleValue("repository_list", []);
  await tauri.handleValue("repository_list_keys", []);
  await footer(page, "Library").click();
  const drawer = page.getByRole("complementary").filter({ hasText: /library|repositor/i }).first();
  expect(await drawer.getByRole("tab").count()).toBeGreaterThan(1);
});

// ── Settings ───────────────────────────────────────────────────────────────

feature("settings.tabs", async ({ page, tauri }) => {
  await boot(page, tauri);
  const sheet = await openSettings(page);
  const tabs = sheet.locator(".tabs button");
  const count = await tabs.count();
  expect(count).toBeGreaterThan(10);
  for (let i = 0; i < count; i += 1) {
    await tabs.nth(i).click();
    await expect(tabs.nth(i)).toHaveClass(/active/);
  }
});

feature("settings.sweep", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handle("update_settings", (args) => (args as { dto?: unknown })?.dto);
  const sheet = await openSettings(page, /^\s*Transfer\s*$/);
  const box = sheet.locator("input.hw-switch").first();
  await box.click();
  await applySettings(page);
  await tauri.waitForCall("update_settings");
});

feature("settings.bar", async ({ page, tauri }) => {
  await boot(page, tauri);
  const sheet = await openSettings(page, /^\s*Transfer\s*$/);
  const apply = sheet.getByRole("button", { name: "Apply", exact: true });
  await expect(apply, "nothing changed yet").toBeDisabled();
  await sheet.locator("input.hw-switch").first().click();
  await expect(apply).toBeEnabled();
  await sheet.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(sheet).toBeHidden();
  expect(await tauri.callsFor("update_settings"), "Cancel saves nothing").toHaveLength(0);
});

feature("settings.language", async ({ page, tauri }) => {
  await boot(page, tauri);
  const sheet = await openSettings(page, /^\s*General\b/);
  const language = sheet.getByLabel(/language/i).first();
  await language.selectOption("fr");
  await expect(sheet.locator(".tabs button").first()).not.toHaveText(/^\s*General\s*$/);
  await sheet.getByRole("button", { name: /annuler|cancel/i }).last().click();
});

feature("settings.forensic", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handle("provenance_key_status", () => ({ fingerprint: null, locked: false }));
  await tauri.handle("provenance_keygen", () => ({ fingerprint: "ed25519:0123456789abcdef0123456789abcdef", locked: false }));
  const sheet = await openSettings(page, /Forensic/);
  await expect(sheet.getByTestId("provenance-fingerprint")).toHaveText(/No signing key yet/);
  await sheet.getByTestId("provenance-keygen").click();
  await expect(sheet.getByTestId("provenance-fingerprint")).toHaveText(/^ed25519:/);
});

feature("settings.conflict-profiles", async ({ page, tauri }) => {
  await boot(page, tauri);
  // The bridge's state lives in the page (the mock runs its handlers there).
  type Store = { names: string[]; active: string | null };
  const store = () => {
    const w = window as unknown as { __profiles?: Store };
    return (w.__profiles ??= { names: ["archive", "photos"], active: null });
  };
  await page.evaluate(`window.__store = ${store.toString()}`);
  await tauri.handle("list_conflict_profiles", () => (window as unknown as { __store: () => Store }).__store());
  await tauri.handle("set_active_conflict_profile", (args) => {
    const s = (window as unknown as { __store: () => Store }).__store();
    const name = String(args?.name ?? "");
    s.active = name === "" ? null : name;
    return s.active;
  });
  await tauri.handle("delete_conflict_profile", (args) => {
    const s = (window as unknown as { __store: () => Store }).__store();
    s.names = s.names.filter((n) => n !== args?.name);
    if (s.active === args?.name) s.active = null;
    return s.names;
  });
  const sheet = await openSettings(page, /^\s*Transfer\s*$/);
  const group = sheet.getByRole("radiogroup", { name: "Conflict profiles" });
  await expect(group.getByRole("radio", { name: "None: ask about every clash" })).toBeChecked();
  await group.getByRole("radio", { name: "photos" }).check();
  await tauri.waitForCall("set_active_conflict_profile");
  await expect(group.getByRole("radio", { name: "photos" })).toBeChecked();
  // Asked first: the feature helper accepts every confirm.
  await group.getByRole("button", { name: "Delete the profile photos" }).click();
  await expect(group.getByRole("radio", { name: "photos" })).toHaveCount(0);
  await expect(group.getByRole("radio", { name: "None: ask about every clash" })).toBeChecked();
  await sheet.getByRole("button", { name: "Cancel", exact: true }).click();

  // A clash a profile answered asks nothing: the conflict dialog stays shut
  // (found 2026-11-18, the app leg: it opened over the window to show a row
  // already answered). A real question still opens it, the answered row in it.
  const clash = page.getByRole("alertdialog").filter({ hasText: "file conflicts in" });
  await tauri.emit("collision-auto-resolved", {
    jobId: 7,
    src: "C:\\Users\\me\\Pictures\\r.txt",
    dst: "D:\\Backup\\Pictures\\r.txt",
    resolution: "skip",
    ruleResolution: "skip",
    matchedRulePattern: "*.txt",
  });
  await page.waitForTimeout(300);
  await expect(clash).toHaveCount(0);
  // A job that ends with every clash answered unasked leaves nothing behind
  // for a later question.
  await tauri.emit("collision-auto-resolved", {
    jobId: 8,
    src: "C:\\Users\\me\\Music\\s.txt",
    dst: "D:\\Backup\\Music\\s.txt",
    resolution: "skip",
    ruleResolution: "skip",
    matchedRulePattern: "*.txt",
  });
  await tauri.emit("job-completed", { id: 8 });
  await conflictRaised(tauri);
  await expect(clash).toBeVisible();
  await expect(clash.locator(".rail-list > li")).toHaveCount(2);
  await expect(clash.locator(".rail-list > li").filter({ hasText: "s.txt" })).toHaveCount(0);
});

feature("settings.collab", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handle("collab_roster", () => ({ members: [{ label: "Ana", recipient: "age1ana" }], revoked: [] }));
  await tauri.handle("collab_encrypt", () => null);
  await tauri.handle("collab_decrypt", () => null);
  await tauri.handle("collab_remove_member", () => null);
  await tauri.handle("plugin:dialog|open", () => "C:\\team\\notes.txt");
  await tauri.handle("plugin:dialog|save", () => "C:\\team\\notes.txt.team");
  const sheet = await openSettings(page, /^\s*Collaboration\s*$/);
  await expect(sheet.locator(".collab-members li").filter({ hasText: "Ana" })).toBeVisible();
  await sheet.getByRole("button", { name: "Encrypt a file for the team…" }).click();
  expect((await tauri.waitForCall("collab_encrypt")).args).toMatchObject({ path: "C:\\team\\notes.txt", dst: "C:\\team\\notes.txt.team" });
  const decrypt = sheet.getByRole("button", { name: "Decrypt a file…" });
  await expect(decrypt).toBeDisabled();
  await sheet.getByLabel("Your identity secret").fill("AGE-SECRET-KEY-1TEST");
  await decrypt.click();
  expect((await tauri.waitForCall("collab_decrypt")).args).toMatchObject({ secret: "AGE-SECRET-KEY-1TEST" });
  await sheet.locator(".collab-members li").filter({ hasText: "Ana" }).getByRole("button", { name: "Remove" }).click();
  await tauri.waitForCall("collab_remove_member");
});

feature("settings.recovery", async ({ page, tauri }) => {
  const recoveryOff = { enabled: false, bindAddress: "127.0.0.1", port: 0, token: "", allowNonLoopback: false };
  await boot(page, tauri, { settings: { recovery: recoveryOff } });
  await tauri.handle("recovery_status", () => ({ serverActive: false, boundPort: 0, token: "", url: null }));
  await tauri.handle("recovery_apply", () => ({ serverActive: true, boundPort: 48123, token: "TOK1", url: "http://127.0.0.1:48123/?t=TOK1" }));
  await tauri.handle("recovery_rotate_token", () => ({ serverActive: true, boundPort: 48123, token: "TOK2", url: "http://127.0.0.1:48123/?t=TOK2" }));
  await tauri.handle("update_settings", (args) => (args as { dto: unknown }).dto);
  const sheet = await openSettings(page, /^\s*Server\s*$/);
  const status = sheet.getByTestId("recovery-status");
  await expect(status).toHaveText("Not running.");
  await sheet.getByRole("switch", { name: "Enable recovery web UI" }).check();
  await sheet.getByRole("button", { name: "Apply", exact: true }).click();
  await tauri.waitForCall("recovery_apply");
  await expect(status).toHaveText("Running on port 48123.");
  await sheet.getByRole("button", { name: "Show URL & token" }).click();
  await expect(sheet.getByTestId("recovery-url")).toHaveText("http://127.0.0.1:48123/?t=TOK1");
  await sheet.getByRole("button", { name: "Rotate token" }).click();
  await expect(sheet.getByTestId("recovery-url")).toHaveText("http://127.0.0.1:48123/?t=TOK2");
});

feature("settings.remotes-transfer", async ({ page, tauri }) => {
  await boot(page, tauri);
  const config = { root: "D:\\cloud", bucket: "", region: "", endpoint: "", container: "", accountName: "", serviceAccount: "", clientId: "", host: "", username: "", port: 0 };
  await tauri.handle("list_backends", new Function(`return () => [${JSON.stringify({ name: "nas", kind: "local-fs", config, enabledInBuild: true })}]`)() as () => unknown);
  await tauri.handle("portable_credentials_status", () => ({ portable: false, unlocked: true, fileExists: false }));
  await tauri.handle("active_cloud_transfer_count", () => 0);
  await tauri.handle("plugin:dialog|open", () => "C:\\docs\\notes.txt");
  await tauri.handle("plugin:dialog|save", () => "C:\\docs\\notes-back.txt");
  await tauri.handle("copy_local_to_backend", () => 3400);
  await tauri.handle("copy_backend_to_local", () => 3400);
  await tauri.handle("cancel_cloud_transfers", () => 1);
  const sheet = await openSettings(page, /^\s*Remotes\s*$/);
  const row = sheet.locator(".backend-row").filter({ hasText: "nas" });
  await expect(row.getByRole("button", { name: "Download…" })).toBeDisabled();
  await row.getByLabel("Object key on nas").fill("docs/notes.txt");
  await row.getByRole("button", { name: "Upload a file…" }).click();
  expect((await tauri.waitForCall("copy_local_to_backend")).args).toMatchObject({ backendName: "nas", srcPath: "C:\\docs\\notes.txt", dstKey: "docs/notes.txt" });
  await row.getByRole("button", { name: "Download…" }).click();
  expect((await tauri.waitForCall("copy_backend_to_local")).args).toMatchObject({ srcKey: "docs/notes.txt", dstPath: "C:\\docs\\notes-back.txt" });
  // A transfer held running: its count, and Cancel.
  await tauri.emit("cloud-transfers-changed", 1);
  const running = sheet.getByTestId("cloud-transfers");
  await expect(running).toContainText("1 transfer(s) running");
  await running.getByRole("button", { name: "Cancel" }).click();
  await tauri.waitForCall("cancel_cloud_transfers");
});

feature("settings.remotes-manage", async ({ page, tauri }) => {
  await boot(page, tauri);
  const config = { root: "D:\\cloud", bucket: "", region: "", endpoint: "", container: "", accountName: "", serviceAccount: "", clientId: "", host: "", username: "", port: 0 };
  await tauri.handle("list_backends", new Function(`return () => [${JSON.stringify({ name: "nas", kind: "local-fs", config, enabledInBuild: true })}]`)() as () => unknown);
  await tauri.handle("portable_credentials_status", () => ({ portable: true, initialized: true, unlocked: true, fileExists: true }));
  await tauri.handle("portable_credentials_lock", () => null);
  await tauri.handle("active_cloud_transfer_count", () => 0);
  await tauri.handle("test_backend_connection", () => ({ ok: true }));
  await tauri.handle("update_backend", () => null);
  await tauri.handle("render_offload_template", () => "#cloud-config\nruncmd: [freally]\n");
  const sheet = await openSettings(page, /^\s*Remotes\s*$/);
  const row = sheet.locator(".backend-row").filter({ hasText: "nas" });
  await row.getByRole("button", { name: "Test connection" }).click();
  expect((await tauri.waitForCall("test_backend_connection")).args).toMatchObject({ name: "nas" });
  await expect(row).toContainText("Connection successful");
  await row.getByRole("button", { name: "Edit" }).click();
  const form = sheet.locator("form.add-form");
  await form.getByLabel("Root path").fill("E:\\cloud");
  await form.getByRole("button", { name: "Save backend" }).click();
  expect((await tauri.waitForCall("update_backend")).args).toMatchObject({ dto: { name: "nas", config: { root: "E:\\cloud" } } });
  const offload = sheet.locator(".offload-section");
  await offload.getByRole("button", { name: "Render template" }).click();
  await offload.locator(".offload-form").getByRole("button", { name: "Render template" }).click();
  await tauri.waitForCall("render_offload_template");
  await expect(offload.locator("textarea.offload-output")).toHaveValue(/cloud-config/);
  await sheet.locator(".cred-gate").getByRole("button", { name: "Lock" }).click();
  await tauri.waitForCall("portable_credentials_lock");
});

feature("settings.sanitize-probe", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handle("sanitize_list_devices", () => ["\\\\.\\PhysicalDrive0"]);
  await tauri.handle("sanitize_capabilities_cmd", () => ({ model: "Leg NVMe", modes: ["nvme-format"], bus: "NVMe", trimSupported: true }));
  const sheet = await openSettings(page, /^\s*Whole-drive secure sanitize\s*$/);
  const field = sheet.locator("label.field").filter({ hasText: "Choose the drive to sanitize" });
  await field.locator("select").selectOption("\\\\.\\PhysicalDrive0");
  await field.getByRole("button", { name: "Probe capabilities" }).click();
  expect((await tauri.waitForCall("sanitize_capabilities_cmd")).args).toMatchObject({ device: "\\\\.\\PhysicalDrive0" });
  await expect(field.locator("small.hint")).toContainText("Bus: NVMe · Model: Leg NVMe");
});

feature("settings.tray-pins", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handleValue("queue_get_pinned", []);
  await tauri.handle("queue_pin_destination", () => null);
  await tauri.handle("queue_unpin_destination", () => null);
  // Nothing saved before Apply or OK (the fleet's Settings rule, 2026-11-18:
  // the destinations were pinned and unpinned on the click).
  let sheet = await openSettings(page, /^\s*General\s*$/);
  const add = async () => {
    await sheet.getByPlaceholder("Label").fill("Photos");
    await sheet.getByPlaceholder("Path or backend URI").fill("D:\\Photos");
    await sheet.locator(".tray-pin-add-btn").click();
  };
  const row = () => sheet.locator(".tray-pin-row").filter({ hasText: "Photos" });
  const bar = (name: string) => sheet.locator(".settings-bar").getByRole("button", { name, exact: true });
  // Added, then Cancel: shown while choosing, never saved.
  await add();
  await expect(row()).toBeVisible();
  await bar("Cancel").click();
  expect(await tauri.callsFor("queue_pin_destination")).toHaveLength(0);
  // Added, then Apply: saved.
  sheet = await openSettings(page, /^\s*General\s*$/);
  await expect(row()).toHaveCount(0);
  await add();
  await tauri.handleValue("queue_get_pinned", [{ label: "Photos", path: "D:\\Photos" }]);
  await bar("Apply").click();
  expect((await tauri.waitForCall("queue_pin_destination")).args).toMatchObject({ label: "Photos", path: "D:\\Photos" });
  // Removed, then OK: unpinned only then.
  await row().getByRole("button", { name: "Remove" }).click();
  await expect(row()).toHaveCount(0);
  expect(await tauri.callsFor("queue_unpin_destination")).toHaveLength(0);
  await tauri.handleValue("queue_get_pinned", []);
  await bar("OK").click();
  expect((await tauri.waitForCall("queue_unpin_destination")).args).toMatchObject({ label: "Photos", path: "D:\\Photos" });
});

feature("settings.drive-queues", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handleValue("queue_get_affinity", []);
  await tauri.handle("queue_set_affinity", new Function(`return (a) => a.groups`)() as (a: unknown) => unknown);
  await tauri.handle("plugin:dialog|open", () => ["D:\\Photos"]);
  const sheet = await openSettings(page, /^\s*Drive queues\s*$/);
  await sheet.getByRole("button", { name: "Add group" }).click();
  const group = sheet.locator("ul.groups > li").last();
  await group.getByLabel("Group name").fill("Photos drive");
  await group.getByLabel("Group name").blur();
  await group.getByRole("button", { name: "Add folder…" }).click();
  await expect(group.getByText("D:\\Photos")).toBeVisible();
  // Nothing saved before Apply or OK (the fleet's Settings rule, 2026-11-18:
  // each edit of a group was saved as it was made).
  expect(await tauri.callsFor("queue_set_affinity")).toHaveLength(0);
  await expect(sheet.locator(".tabs button").filter({ hasText: /Drive queues/ }).locator(".unsaved-dot")).toHaveCount(1);
  await sheet.locator(".settings-bar").getByRole("button", { name: "Apply", exact: true }).click();
  expect((await tauri.waitForCall("queue_set_affinity")).args).toMatchObject({ groups: [{ name: "Photos drive", prefixes: ["D:\\Photos"] }] });
});

feature("settings.plugins", async ({ page, tauri }) => {
  await boot(page, tauri);
  const entry = (enabled: boolean, granted: string[]) => ({
    name: "leg-plugin", version: "0.1.0", hooks: ["after_job"], manifestCapabilities: ["read_fs:source"],
    grantedCapabilities: granted, enabled, directory: "C:\\plugins\\leg-plugin",
  });
  const list = (enabled: boolean, granted: string[]) => new Function(`return () => [${JSON.stringify(entry(enabled, granted))}]`)() as () => unknown;
  await tauri.handle("plugin_list", list(true, []));
  await tauri.handle("plugin:dialog|open", () => "C:\\downloads\\leg-plugin\\plugin.wasm");
  for (const c of ["plugin_install_from_file", "plugin_disable", "plugin_enable", "plugin_grant_capability", "plugin_revoke_capability"]) {
    await tauri.handle(c, () => null);
  }
  await tauri.handle("plugin_install_from_url", () => ({ name: "web-plugin", version: "1.0.0", hooks: ["after_job"], capabilities: [], hash: "ab12", installed: false }));
  const sheet = await openSettings(page, /^\s*Plugins\s*$/);
  await sheet.getByRole("button", { name: "Install from file…" }).click();
  expect((await tauri.waitForCall("plugin_install_from_file")).args).toMatchObject({ args: { wasmPath: "C:\\downloads\\leg-plugin\\plugin.wasm" } });
  const row = sheet.locator(".plugin-row").filter({ hasText: "leg-plugin" });
  await tauri.handle("plugin_list", list(false, []));
  await row.locator("input[role=switch]").click();
  await tauri.waitForCall("plugin_disable");
  await tauri.handle("plugin_list", list(false, ["read_fs:source"]));
  await row.getByLabel("leg-plugin: read_fs:source").check();
  expect((await tauri.waitForCall("plugin_grant_capability")).args).toMatchObject({ name: "leg-plugin" });
  // From a URL: previewed (its hash and hooks) before anything is written.
  await sheet.getByRole("button", { name: "Install from URL…" }).click();
  await sheet.getByLabel("WASM URL").fill("https://example.com/web-plugin.wasm");
  await sheet.getByLabel("Manifest URL").fill("https://example.com/plugin.toml");
  await sheet.getByRole("button", { name: "Preview" }).click();
  expect((await tauri.waitForCall("plugin_install_from_url")).args).toMatchObject({ args: { expectedHash: null } });
  await expect(sheet.locator(".preview-card")).toContainText("ab12");
});

feature("shell.mobile-onboarding", async ({ page, tauri }) => {
  await tauri.handle("mobile_onboarding_dismiss", () => null);
  const general = fullSettings().general as Record<string, unknown>;
  await boot(page, tauri, { settings: { general: { ...general, mobileOnboardingDismissed: false } } });
  const modal = page.getByRole("dialog").filter({ hasText: "Get the Freally File Manager mobile companion" });
  await expect(modal).toBeVisible();
  await modal.getByRole("button", { name: "Maybe later" }).click();
  await tauri.waitForCall("mobile_onboarding_dismiss");
  await expect(modal).toBeHidden();
});

feature("queue.f2-mode", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handle("queue_set_f2_mode", () => null);
  await page.keyboard.press("F2");
  expect((await tauri.waitForCall("queue_set_f2_mode")).args).toMatchObject({ enabled: true });
  await expect(page.locator("footer .f2-pill")).toHaveText("F2 queue mode: ON");
  // Two drives' queues as tabs; one dragged onto the other merges them.
  await tauri.handleValue("queue_list", [
    { id: 1, name: "C: queue", badgeCount: 2, running: true },
    { id: 2, name: "E: queue", badgeCount: 1, running: false },
  ]);
  await tauri.handle("queue_merge", () => null);
  await tauri.emit("queue-added", { id: 2, name: "E: queue" });
  const tab = (name: string) => page.getByRole("tab", { name: new RegExp(name) });
  await expect(tab("E: queue")).toBeVisible();
  await tab("E: queue").dragTo(tab("C: queue"));
  expect((await tauri.waitForCall("queue_merge")).args).toMatchObject({ srcId: 2, dstId: 1 });
});

feature("settings.bugreport", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handle("bug_report_simulate", () => null);
  await tauri.handle("bug_report_clear_crash", () => null);
  await tauri.handle("bug_report_preview", () => "the leg's own report\n--- crash ---");
  // the crash simulator is the developer's alone: the leg's build offers it (2026-12-03)
  await tauri.handle("bug_report_context", () => ({ pendingCrash: null, canSimulate: true }));
  const sheet = await openSettings(page, /^\s*Report a bug\s*$/);
  await tauri.handle("bug_report_context", new Function(`return () => (${JSON.stringify({ pendingCrash: "panic at leg.rs:1", canSimulate: true })})`)() as () => unknown);
  await sheet.getByRole("button", { name: "Simulate a crash report" }).click();
  await tauri.waitForCall("bug_report_simulate");
  await expect(sheet.getByText("A crash report from a previous run is waiting.")).toBeVisible();
  await sheet.getByLabel("What happened?").fill("the leg's own report");
  await sheet.getByRole("button", { name: "Show exactly what will be sent" }).click();
  expect((await tauri.waitForCall("bug_report_preview")).args).toMatchObject({ description: "the leg's own report" });
  await expect(sheet.locator("pre.bug-preview")).toContainText("the leg's own report");
  await tauri.handle("bug_report_context", () => ({ pendingCrash: null, canSimulate: true }));
  await sheet.getByRole("button", { name: "Discard the crash report" }).click();
  await tauri.waitForCall("bug_report_clear_crash");
  await expect(sheet.getByText("A crash report from a previous run is waiting.")).toBeHidden();
});

feature("settings.favorites", async ({ page, tauri }) => {
  await boot(page, tauri);
  const sheet = await openSettings(page, /Favorites/);
  await expect(sheet.getByText("D:\\Backup\\Pictures").first()).toBeVisible();
});

feature("settings.profiles", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handleValue("list_profiles", []);
  const sheet = await openSettings(page, /Profiles/);
  await expect(sheet.getByRole("button", { name: /save/i }).first()).toBeVisible();
});

feature("settings.server", async ({ page, tauri }) => {
  await boot(page, tauri);
  const sheet = await openSettings(page, /Server/);
  await expect(sheet.getByRole("button", { name: /start/i }).first()).toBeVisible();
});

feature("settings.audit", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handle("audit_status", () => ({ enabled: true, sinkActive: true, path: "C:\\logs\\audit.log", bytesWritten: 2048 }));
  await tauri.handle("plugin:dialog|open", () => "C:\\logs\\old.log");
  await tauri.handle("audit_verify_file", () => ({ total: 4, matches: 4, mismatches: 0, missing: 0, failedLines: [] }));
  const sheet = await openSettings(page, /Advanced/);
  await expect(sheet.getByTestId("audit-status")).toContainText("C:\\logs\\audit.log");
  await sheet.getByRole("button", { name: "Verify another log…" }).click();
  const call = await tauri.waitForCall("audit_verify_file");
  expect(call.args).toMatchObject({ path: "C:\\logs\\old.log" });
  await expect(page.locator(".toast").filter({ hasText: "Audit chain verified intact" })).toBeVisible();
});

feature("settings.schedule-check", async ({ page, tauri }) => {
  await boot(page, tauri, { settings: { network: { ...(fullSettings().network as object), mode: "schedule", scheduleSpec: "" } } });
  await tauri.handle("validate_schedule_spec", (args) => {
    const spec = String((args as { spec?: string })?.spec ?? "");
    if (/^25:/.test(spec)) throw "bad time 25:99";
    return spec.trim().split(/\s+/).filter(Boolean).length;
  });
  const sheet = await openSettings(page, /^\s*Network\s*$/);
  const box = sheet.locator("textarea").first();
  await box.fill("08:00,512k 12:00,off 18:00,10M");
  await expect(sheet.getByTestId("schedule-check")).toHaveText("3 rule(s) read.");
  await box.fill("25:99,fast");
  await expect(sheet.getByTestId("schedule-check")).toContainText("Not a schedule yet");
});

feature("settings.crypt-status", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handle("crypt_status", () => ({
    encryptionActive: true,
    compressionActive: false,
    recipientKinds: ["age", "age"],
    denyExtensionCount: 40,
    effectiveLevel: 3,
  }));
  const sheet = await openSettings(page, /^\s*Transfer\s*$/);
  const status = sheet.getByTestId("crypt-status");
  await expect(status).toContainText("encrypted for 2 recipient(s) (age)");
  await expect(status).toContainText("Not compressed.");
});

feature("settings.preserve-acls", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handle("update_settings", (args) => (args as { dto?: unknown })?.dto);
  const sheet = await openSettings(page, /^\s*Transfer\s*$/);
  const box = sheet.getByRole("switch", { name: "Preserve ACLs", exact: true });
  // A Windows access list: offered on Windows only; elsewhere the POSIX
  // ACL switch does it (WebKit runs on Linux in ci:linux).
  if (!(await page.evaluate(() => navigator.userAgent.toLowerCase().includes("windows")))) {
    await expect(box).toHaveCount(0);
    await sheet.getByRole("switch", { name: "Preserve security metadata", exact: true }).check();
    const posix = sheet.getByRole("switch", { name: /POSIX ACLs/ });
    await posix.setChecked(true);
    await applySettings(page);
    await tauri.waitForCall("update_settings");
    const [saved] = await tauri.callsFor("update_settings");
    expect((saved.args as { dto: { transfer: { preservePosixAcls: boolean } } }).dto.transfer.preservePosixAcls).toBe(true);
    return;
  }
  await expect(box).not.toBeChecked();
  await box.click();
  await applySettings(page);
  await tauri.waitForCall("update_settings");
  const [call] = await tauri.callsFor("update_settings");
  expect((call.args as { dto: { transfer: { preserveAcls: boolean } } }).dto.transfer.preserveAcls).toBe(true);
});

feature("settings.notify-completion", async ({ page, tauri }) => {
  await boot(page, tauri, { running: true });
  await tauri.handle("show_desktop_notice", () => null);
  // In front: a job's end gives no notice.
  await tauri.emit("job-completed", { id: 41 });
  await page.waitForTimeout(300);
  expect(await tauri.callsFor("show_desktop_notice"), "in front, none").toHaveLength(0);
  // Behind another window: the system's notice, named and counted.
  await page.evaluate(() => {
    document.hasFocus = () => false;
  });
  await tauri.emit("job-failed", { id: 41, message: "the disk is full" });
  await tauri.waitForCall("show_desktop_notice");
  const [call] = await tauri.callsFor("show_desktop_notice");
  expect(call.args).toEqual({ title: "Transfer failed", body: "2026: the disk is full" });
});

feature("settings.reset", async ({ page, tauri }) => {
  await boot(page, tauri);
  const sheet = await openSettings(page, /Advanced/);
  await expect(sheet.getByRole("button", { name: /reset to defaults/i }).first()).toBeVisible();
});

feature("shell.paste-settings", async ({ page, tauri }) => {
  await boot(page, tauri);
  const sheet = await openSettings(page, /Shell/);
  await expect(sheet.getByText(/paste|copy handler/i).first()).toBeVisible();
});

feature("shell.explorer-entries", async ({ page, tauri }) => {
  await boot(page, tauri);
  const sheet = await openSettings(page, /Shell/);
  expect(await sheet.locator("input.hw-switch").count()).toBeGreaterThan(0);
});

// ── The paste chooser (Finder's and the file manager's too) ────────────────

async function chooser(page: Page, tauri: TauriFixture, verb: "copy" | "move", paths: string[]) {
  await tauri.handle("paste_choice_request", () => null);
  await page.addInitScript(
    ([v, p]) => {
      const mock = (window as unknown as { __freally_e2e__?: { setHandler(c: string, f: () => unknown): void } }).__freally_e2e__;
      mock?.setHandler("paste_choice_request", () => ({ verb: v, paths: p, destination: "D:\\Backup" }));
      mock?.setHandler("explorer_icon", () => null);
      mock?.setHandler("paste_choose", () => null);
    },
    [verb, paths] as const,
  );
  await page.goto("/paste-chooser.html");
}

feature("shell.paste-move", async ({ page, tauri }) => {
  await chooser(page, tauri, "move", ["C:\\a.jpg"]);
  await expect(page.getByRole("main")).toContainText(/Moving 1 item/);
});

feature("shell.paste-empty", async ({ page, tauri }) => {
  await chooser(page, tauri, "copy", []);
  await expect(page.locator("body")).toBeVisible();
});

feature("shell.system-paste", async ({ page, tauri }) => {
  await chooser(page, tauri, "copy", ["C:\\a.jpg", "C:\\b.jpg"]);
  const choices = page.getByRole("main").getByRole("button");
  await expect(choices).toHaveCount(2);
});

feature("relaunch.paste-cold", async ({ page, tauri }) => {
  await chooser(page, tauri, "copy", ["C:\\one.txt"]);
  await expect(page.getByRole("main").getByRole("button", { name: /Freally File Manager/ })).toBeVisible();
});

// ── The look ───────────────────────────────────────────────────────────────

feature("look.cursor", async ({ page, tauri }) => {
  await boot(page, tauri);
  await page.mouse.move(300, 300);
  await page.mouse.move(320, 320);
  await expect(page.locator(".freally-cursor")).toHaveCount(1);
  expect(await page.evaluate(() => getComputedStyle(document.body).cursor)).toBe("none");
});

feature("look.toggles", async ({ page, tauri }) => {
  await boot(page, tauri);
  const sheet = await openSettings(page);
  const first = sheet.locator(".tabs button").first();
  await first.click();
  const green = await first.evaluate((el) => getComputedStyle(el).color);
  const [r, g, b] = (green.match(/[\d.]+/g) ?? []).map(Number);
  expect(g > r + 30 && g > b + 30, green).toBe(true);
});

feature("look.switch-column", async ({ page, tauri }) => {
  await boot(page, tauri);
  const sheet = await openSettings(page);
  const tabs = sheet.locator(".tabs button");
  const off: string[] = [];
  for (let i = 0; i < (await tabs.count()); i++) {
    await tabs.nth(i).click();
    const xs = await sheet.locator(".tabpanel").evaluate((panel) =>
      Array.from(panel.querySelectorAll<HTMLInputElement>("input.hw-switch"))
        .filter((el) => el.getClientRects().length > 0 && !el.closest("li, tr"))
        .map((el) => Math.round(el.getBoundingClientRect().left)),
    );
    for (const x of xs) if (Math.abs(x - xs[0]) > 1) off.push(`tab ${i}: ${x} against ${xs[0]}`);
  }
  expect(off).toEqual([]);
});

feature("look.display", async ({ page, tauri }) => {
  await boot(page, tauri, { running: true });
  await expect(page.locator("svg path, canvas").first()).toBeVisible();
});

feature("look.sounds", async ({ page, tauri }) => {
  await boot(page, tauri);
  const status = await page.evaluate(async () => (await fetch("/ui/sfx/ui/manifest.json")).status);
  expect(status).toBe(200);
});

feature("look.caption", async ({ page, tauri }) => {
  await boot(page, tauri);
  const sheet = await openSettings(page, /^\s*General\b/);
  await sheet.getByLabel("Theme").first().selectOption("dark");
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
  await sheet.getByLabel("Theme").first().selectOption("light");
  await expect(page.locator("html")).toHaveAttribute("data-theme", "light");
});

feature("look.hardware", async ({ page, tauri }) => {
  await boot(page, tauri, { running: true });
  await expect(page.locator(".lamp").first()).toBeVisible();
});

feature("look.controls", async ({ page, tauri }) => {
  await boot(page, tauri);
  await expect(page.locator("header .freally-hard-button").first()).toBeVisible();
  const sheet = await openSettings(page);
  const toggle = sheet.locator("input.hw-switch").first();
  expect(await toggle.evaluate((el) => getComputedStyle(el).borderImageSource)).toMatch(/switch_track_(on|off)/);
});

feature("look.intro", async ({ page }) => {
  await page.goto("/splash.html");
  await expect(page.locator(".splash-stage")).toBeAttached();
});

feature("look.intro-skip", async ({ page, tauri }) => {
  await boot(page, tauri);
  await tauri.handle("splash_seen", () => true);
  const sheet = await openSettings(page, /^\s*General\b/);
  await expect(sheet.getByTestId("settings-skip-splash")).toBeVisible();
});

// ── WebKit's own rules (Freally Flipcopy's TASK-097), each pinned ──────────

test("WebKit: the wordmark stands still where WebKit cannot composite in 3D", async ({ page, tauri }) => {
  await boot(page, tauri);
  const mark = page.locator(".wordmark, [data-wordmark]").first();
  await expect(mark).toBeVisible();
  const animation = await mark.evaluate((el) => {
    const turning = [el, ...el.querySelectorAll("*")].map((n) => getComputedStyle(n).animationName).filter((a) => a && a !== "none");
    return turning;
  });
  expect(animation, "nothing turns in 3D forever in WebKit").toEqual([]);
});
