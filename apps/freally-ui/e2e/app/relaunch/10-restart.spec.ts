/**
 * THE RESTART, part two (the restart pass, `FREALLY_APP_PHASE=relaunch`):
 * the app was killed outright mid-copy by the leg's runner and started
 * again on the same profile, as a person reopening it after a crash would.
 * Part one is `98-relaunch-prepare.spec.ts`.
 */

import { existsSync } from "node:fs";
import { join } from "node:path";

import { expect, invoke, paths, test } from "../fixtures";
import { census, ended } from "../tree";

test("restart: the licence once accepted is not asked again @relaunch.licence", async ({ page }) => {
  await expect(page.locator("footer")).toBeVisible();
  await expect(page.getByRole("dialog").filter({ hasText: /I Agree|Decline/ })).toHaveCount(0);
  expect((await invoke<{ accepted: boolean }>(page, "eula_status")).accepted).toBe(true);
});

/**
 * ⛔ The owner's choice (2026-12-05, *"Design around now"*,
 * `docs/legal/decisions-2026-12-05.md` item 1): a copy onto the drive the app
 * keeps its data on keeps no resume record, so it does not start again by
 * itself. History says it was interrupted, and its re-run from there skips
 * the files already copied whole and lands the rest. The leg's copy is such a
 * copy: its profile and its destination are both on this PC's one drive.
 */
test("restart: the copy the kill cut short is Interrupted in History, and its re-run lands whole @relaunch.resume", async ({
  page,
}) => {
  test.setTimeout(150_000);
  const { slow, dest } = paths("relaunch");
  // The cap the first part set is still saved: lifted, so the rest copies at speed.
  const settings = await invoke<{ network: Record<string, unknown> }>(page, "get_settings");
  await invoke(page, "update_settings", { dto: { ...settings, network: { ...settings.network, mode: "off" } } });

  type Row = { rowId: number; status: string; srcRoot: string };
  const rows = await invoke<Row[]>(page, "history_search", { filter: { text: "Slow", limit: 50 } });
  const row = rows.find((r) => r.srcRoot === slow);
  expect(row, "the cut-short copy's row in History").toBeDefined();
  expect(row!.status, "said to be interrupted, never left running").toBe("interrupted");
  expect(census(join(dest, "Slow")).size, "the kill left it part done").toBeLessThan(census(slow).size);

  await invoke(page, "history_rerun", { rowId: row!.rowId });
  const job = await ended(page, slow, 120_000);
  expect(job.state, job.lastError ?? "").toBe("succeeded");
  expect(census(join(dest, "Slow")), "every file, byte for byte, where the first run was putting it").toEqual(census(slow));
  expect(existsSync(join(dest, "Slow", "Slow")), "not one folder too deep").toBe(false);
});
