/**
 * The left rail shows the newest job at its top (owner, 2026-11-22: "open
 * up the history starting from the top so that the left side of my app at
 * the top shows the most recent"): two copies queued one after the other,
 * the second is the rail's first running row, and it is in view with its
 * progress, never below the fold.
 */

import { bigFolder } from "./big";
import { ENV, expect, invoke, paths, test } from "./fixtures";
import { jobs } from "./tree";

type Settings = { network: Record<string, unknown> } & Record<string, unknown>;

test("the rail's running jobs are newest first, the newest in view @window.rail-newest-first", async ({ page }) => {
  test.setTimeout(90_000);
  const original = await invoke<Settings>(page, "get_settings");
  const first = bigFolder(ENV.trees, "RailFirst");
  const second = bigFolder(ENV.trees, "RailSecond");
  const { dest } = paths("rail-newest-first");
  const ids: number[] = [];
  try {
    // The app's own speed cap, so both jobs are still there to look at.
    await invoke(page, "update_settings", {
      dto: { ...original, network: { ...original.network, mode: "fixed", fixedBytesPerSecond: 2 * 1024 * 1024 } },
    });
    ids.push(...(await invoke<number[]>(page, "start_copy", { sources: [first], destination: dest })));
    ids.push(...(await invoke<number[]>(page, "start_copy", { sources: [second], destination: dest })));
    const newest = Math.max(...ids);

    const rail = page.getByTestId("history-rail");
    const live = rail.locator(".live [data-job-id]");
    await expect.poll(async () => (await live.count()) >= 2, { timeout: 15_000 }).toBe(true);
    await expect(live.first(), "the newest job is the rail's first running row").toHaveAttribute(
      "data-job-id",
      String(newest),
    );
    await expect(live.first(), "and it is in view").toBeInViewport();
  } finally {
    for (const id of ids) await invoke(page, "cancel_job", { id }).catch(() => undefined);
    await expect
      .poll(async () => (await jobs(page)).filter((j) => ids.includes(j.id) && ["running", "pending", "paused"].includes(j.state)).length, {
        timeout: 20_000,
      })
      .toBe(0);
    await invoke(page, "update_settings", { dto: original });
  }
});
