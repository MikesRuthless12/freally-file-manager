/**
 * ⛔ The many-file benchmark (roadmap 17.5q; the owner, 2026-11-16: "the
 * benchmarks are lying on my machine"): the release app copying 2 000
 * small files, timed by its own history, held to a floor, and every file's
 * history row present. The full comparison with robocopy and the bare
 * engine is `pnpm bench:app` (COMPETITOR-TEST.md); this holds the app's
 * own path on every run so it can never slow down unseen again.
 */

import { drop, expect, invoke, paths, test } from "./fixtures";
import { census, ended } from "./tree";

/** Files a second the app must hold on this tree (measured 2026-11-16: ~1 500). */
const FLOOR_FILES_PER_SECOND = 400;

test("bench: 2 000 small files copied above the floor, every row in the history @bench.many-files", async ({
  page,
  pickers,
}) => {
  const { many, dest } = paths("bench");
  await drop(page, [many]);
  const dialog = page.getByRole("dialog").filter({ hasText: "Transfer dropped items" });
  await expect(dialog).toBeVisible();
  await pickers.answer(dest);
  await dialog.getByRole("button", { name: "Pick destination" }).click();
  await dialog.getByRole("button", { name: "Start copying" }).click();
  const job = await ended(page, many, 120_000);
  expect(job.state, job.lastError ?? "").toBe("succeeded");
  expect(census(`${dest}/Many`).size).toBe(2_000);

  const rows = await invoke<{ rowId: number; srcRoot: string; startedAtMs: number; finishedAtMs: number | null; filesOk?: number }[]>(
    page,
    "history_search",
    { filter: { text: "Many" } },
  );
  const row = rows.find((r) => /Many$/i.test(r.srcRoot));
  expect(row, "the job's history row").toBeTruthy();
  const seconds = ((row!.finishedAtMs ?? 0) - row!.startedAtMs) / 1000;
  const rate = 2_000 / seconds;
  console.log(`bench: 2 000 × 1 KiB in ${seconds.toFixed(2)} s (${rate.toFixed(0)} files/s; floor ${FLOOR_FILES_PER_SECOND})`);
  expect(rate).toBeGreaterThan(FLOOR_FILES_PER_SECOND);
  const items = await invoke<unknown[]>(page, "history_items", { rowId: row!.rowId });
  expect(items.length, "every file's history row").toBe(2_000);
});
