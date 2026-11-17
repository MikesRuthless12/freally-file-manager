/**
 * The page under a real copy's stream of events (found 2026-11-17: the app
 * leg's page grew to 7.5 GB while a 3,000-file copy ran, and froze). A job
 * runs; its files' events (start, progress, done) and the job's progress
 * arrive as the engine sends them; the page's JS heap and its DOM must stay
 * bounded. Headless, mocked: no screen.
 *
 *     pnpm exec playwright test e2e/memory-stream.spec.ts --project=chromium
 */

import { expect, test } from "./fixtures/test";
import { fullSettings } from "./fixtures/settings";

const FILES = 3_000;

function seed(settings: unknown) {
  const job = {
    id: 7,
    queueId: 1,
    kind: "copy",
    state: "running",
    src: "C:\\trees\\Queue",
    dst: "D:\\dest\\Queue",
    name: "Queue",
    subpath: null,
    bytesDone: 0,
    bytesTotal: 24e6,
    filesDone: 0,
    filesTotal: 3000,
    rateBps: 2e6,
    etaSeconds: 12,
    startedAtMs: Date.now(),
    finishedAtMs: null,
    lastError: null,
  };
  const mock = (window as unknown as { __freally_e2e__?: { setHandler(c: string, f: () => unknown): void } }).__freally_e2e__;
  for (const [cmd, value] of Object.entries({ get_settings: settings, list_jobs: [job], history_search: [], error_log: [] }))
    mock?.setHandler(cmd, () => value);
}

test("a 3,000-file copy's events: the page's heap and DOM stay bounded @memory", async ({ page, tauri }) => {
  test.setTimeout(240_000);
  await page.setViewportSize({ width: 1280, height: 780 });
  await page.addInitScript(seed, fullSettings());
  await page.goto("/");
  await expect(page.getByTestId("history-rail")).toBeVisible();
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("Performance.enable");
  const metric = async (name: string) =>
    ((await cdp.send("Performance.getMetrics")).metrics.find((m) => m.name === name)?.value ?? 0) as number;
  const heap = async () => {
    await cdp.send("HeapProfiler.collectGarbage");
    return metric("JSHeapUsedSize");
  };

  const before = { heap: await heap(), nodes: await metric("Nodes") };
  const samples: string[] = [];
  // As the engine sends them: ~105 file events a batch, ~10 batches a second.
  const PER = 35;
  let seq = 0;
  for (let first = 0; first < FILES; first += PER) {
    const batch = [];
    for (let i = first; i < Math.min(FILES, first + PER); i++) {
      const src = `C:\trees\Queue\d${Math.floor(i / 100)}\f${String(i).padStart(4, "0")}.bin`;
      const dst = src.replace("C:\trees", "D:\dest");
      for (const [phase, done] of [["start", 0], ["progress", 4000], ["done", 8000]] as const)
        batch.push({ jobId: 7, seq: seq++, phase, src, dst, bytesDone: done, bytesTotal: 8000, isDir: false, message: null });
    }
    const t0 = Date.now();
    await tauri.emit("file-activity-batch", batch);
    const last = Math.min(FILES, first + PER);
    await tauri.emit("job-progress", { id: 7, bytesDone: last * 8000, bytesTotal: 24e6, filesDone: last, filesTotal: 3000, rateBps: 2e6 + (last % 50) * 1e5, etaSeconds: (FILES - last) / 250 });
    // How long the page takes to answer: a frozen page is the leg's red.
    const answered = Date.now();
    await page.evaluate(() => 1);
    const lag = Date.now() - answered;
    if (lag > 500) samples.push(`${last} files: the page took ${lag} ms to answer`);
    if (last % 600 === 0 || last === FILES) {
      const h = await heap();
      samples.push(`${last} files: heap ${(h / 1e6).toFixed(1)} MB, nodes ${await metric("Nodes")}, batch ${answered - t0} ms`);
    }
    await page.waitForTimeout(Math.max(0, 100 - (Date.now() - t0)));
  }
  const after = { heap: await heap(), nodes: await metric("Nodes") };
  console.log(`before: heap ${(before.heap / 1e6).toFixed(1)} MB, nodes ${before.nodes}`);
  for (const line of samples) console.log(line);
  console.log(`after: heap ${(after.heap / 1e6).toFixed(1)} MB, nodes ${after.nodes}`);
  // 3,000 rows of a few hundred bytes each, and their DOM: tens of MB at most.
  expect(after.heap - before.heap, "the JS heap grows with the rows, never past 120 MB").toBeLessThan(120e6);
  // Only the rows in view are drawn (a virtual list): the DOM does not grow
  // with the copy (found 2026-11-17: 218,533 nodes after 3,000 files, every
  // row drawn, and the leg's page at 7.5 GB after a run of copies).
  expect(after.nodes, "the page's DOM stays bounded").toBeLessThan(20_000);
});
