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

test("restart: the copy the kill cut short resumes on its own and lands whole @relaunch.resume", async ({ page }) => {
  test.setTimeout(150_000);
  const { slow, dest } = paths("relaunch");
  // The cap the first part set is still saved: lifted, so the rest copies at speed.
  const settings = await invoke<{ network: Record<string, unknown> }>(page, "get_settings");
  await invoke(page, "update_settings", { dto: { ...settings, network: { ...settings.network, mode: "off" } } });

  // Settings → General's "resume interrupted copies" is on by default: the
  // app picks the copy up again with no question asked.
  const job = await ended(page, slow, 120_000);
  expect(job.state, job.lastError ?? "").toBe("succeeded");
  expect(census(join(dest, "Slow")), "every file, byte for byte, where the first run was putting it").toEqual(census(slow));
  expect(existsSync(join(dest, "Slow", "Slow")), "not one folder too deep").toBe(false);
});
