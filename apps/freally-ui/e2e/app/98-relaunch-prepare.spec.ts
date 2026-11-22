/**
 * THE RESTART, part one: the last spec of the main pass leaves a copy under
 * way (held to 1 MiB/s by the app's own cap), and the leg's runner then
 * kills the app outright, as a crash or a pulled plug would, and starts it
 * again on the same profile (`scripts/e2e-app.mjs`, the restart pass). Part
 * two is `relaunch/10-restart.spec.ts`: the copy resumes and lands whole,
 * and the licence once accepted is not asked again.
 */

import { drop, expect, invoke, paths, test } from "./fixtures";
import { jobs } from "./tree";

const norm = (p: string) => p.replace(/\\/g, "/").toLowerCase();

test("restart, before: a copy under way when the leg kills the app @relaunch.resume", async ({ page, pickers }) => {
  const { slow, dest } = paths("relaunch");
  const settings = await invoke<{ network: Record<string, unknown> }>(page, "get_settings");
  await invoke(page, "update_settings", {
    dto: { ...settings, network: { ...settings.network, mode: "fixed", fixedBytesPerSecond: 1024 * 1024 } },
  });
  await drop(page, [slow]);
  const dialog = page.getByRole("dialog").filter({ hasText: "Transfer dropped items" });
  await expect(dialog).toBeVisible();
  await pickers.answer(dest);
  await dialog.getByRole("button", { name: "Pick destination" }).click();
  await dialog.getByRole("button", { name: "Start copying" }).click();
  await expect(dialog).toBeHidden();

  const mine = async () => (await jobs(page)).filter((j) => norm(j.src) === norm(slow)).at(-1);
  await expect.poll(async () => (await mine())?.filesDone ?? 0, { timeout: 30_000 }).toBeGreaterThan(100);
  // Slowed right down now that it is under way: the leg's own steps before
  // the kill must not outlast the copy (build 4's leg: at 3,072 of 8,000
  // files here, it ended at 1 MiB/s before the kill, and nothing was left
  // to resume). The restart lifts the cap again.
  await invoke(page, "update_settings", {
    dto: { ...settings, network: { ...settings.network, mode: "fixed", fixedBytesPerSecond: 16 * 1024 } },
  });
  const job = await mine();
  expect(job?.state, "still copying when the app is killed").toBe("running");
  expect(job!.filesDone).toBeLessThan(job!.filesTotal);
  console.log(`restart: the copy is at ${job!.filesDone} of ${job!.filesTotal} files when the leg kills the app`);
});
