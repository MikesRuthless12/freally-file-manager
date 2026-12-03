/**
 * Owner, 2026-12-02: one paste of many items (Explorer's copy-hook hand-off)
 * made a job per item: 75 jobs, 75 history rows, each file its own bar and
 * countdown, and the window counting none done. A file dragged onto one of
 * its name was skipped unasked, and a move left it behind. The window's
 * own Add files, Add folders and drops start the same way the hand-off
 * does (`start_copy` / `start_move`, the whole list at once).
 *
 * Each run works in a folder of its own (a timestamp), so nothing is
 * cleared between runs.
 */

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { expect, invoke, paths, test } from "./fixtures";
import { ended, jobs } from "./tree";

test("one job: several items started together are one job, one history row, every item landed @copy.one-job", async ({
  page,
}) => {
  const base = join(paths("one-job").dest, `${Date.now()}`);
  const from = join(base, "from");
  const out = join(base, "out");
  mkdirSync(join(from, "folder"), { recursive: true });
  mkdirSync(out, { recursive: true });
  writeFileSync(join(from, "a.bin"), "a".repeat(1000));
  writeFileSync(join(from, "b.bin"), "b".repeat(3000));
  writeFileSync(join(from, "folder", "c.bin"), "c".repeat(500));
  const items = [join(from, "a.bin"), join(from, "b.bin"), join(from, "folder")];
  const before = (await jobs(page)).length;

  const ids = await invoke<number[]>(page, "start_move", { sources: items, destination: out });
  expect(ids, "one job for the whole list").toHaveLength(1);
  const job = await ended(page, from);
  expect(job.state, job.lastError ?? "").toBe("succeeded");
  expect((await jobs(page)).length - before, "one job in the list").toBe(1);
  expect(job.items ?? [], "the job carries its items").toHaveLength(3);
  // The rail names it by its items (owner, 2026-12-02), not only the folder they share.
  const title = page.locator(`.pri[title="${job.src.replace(/\\/g, "\\\\")}"]`).first();
  await expect(title, "the rail's title").toHaveText("3 items from from");
  expect([job.filesDone, job.filesTotal], "one count over every file").toEqual([3, 3]);
  expect([job.bytesDone, job.bytesTotal], "one bar over every byte").toEqual([4500, 4500]);
  expect(readFileSync(join(out, "a.bin"), "utf8")).toHaveLength(1000);
  expect(readFileSync(join(out, "b.bin"), "utf8")).toHaveLength(3000);
  expect(readFileSync(join(out, "folder", "c.bin"), "utf8")).toHaveLength(500);

  const rows = await invoke<unknown[]>(page, "history_search", { filter: { text: base, limit: 50 } });
  expect(rows, "one history row").toHaveLength(1);
});

test("one job: a file started onto one of its name with no rule asks, never skips unasked @copy.ask-by-default", async ({
  page,
}) => {
  const base = join(paths("ask-by-default").dest, `${Date.now()}`);
  const src = join(base, "shortcut.lnk");
  const out = join(base, "out");
  mkdirSync(out, { recursive: true });
  writeFileSync(src, "new\n");
  writeFileSync(join(out, "shortcut.lnk"), "old\n");

  // No rule, as Explorer's hand-off starts it.
  await invoke(page, "start_move", { sources: [src], destination: out });
  const clash = page.getByRole("alertdialog").filter({ hasText: "file conflicts in" });
  await expect(clash, "it asks").toBeVisible({ timeout: 30_000 });
  // Closed unanswered: the safe answer, Skip.
  await clash.getByRole("button", { name: "Close" }).click();
  const job = await ended(page, src, 30_000);
  expect(job.state, job.lastError ?? "").toBe("succeeded");
  expect(readFileSync(join(out, "shortcut.lnk"), "utf8"), "kept, as answered").toBe("old\n");
});
