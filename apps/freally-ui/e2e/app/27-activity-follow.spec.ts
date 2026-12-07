/**
 * Auto-scroll (owner, 2026-11-17: "the files should be copied and
 * scrolling with the file that's being copied, not just sitting at the
 * bottom of the list, it should have a checkbox for … "Auto-Scroll"";
 * "the history at the top should scroll to the bottom when the next
 * history item is added"). A slow copy of thousands of small files: the
 * row being copied stays in view; unticked, the list stays where it is;
 * the job list shows the newest job.
 */

import type { Page } from "@playwright/test";

import { drop, expect, invoke, paths, test } from "./fixtures";
import { jobs } from "./tree";

/**
 * Whether the row being copied is inside the activity list's view: the
 * furthest one along that is starting or in progress, the one the list
 * follows (`src/lib/follow.ts`, `activeRowIndex`). Found 2026-12-07: with
 * eight files in flight (the drive probe fixed, NVMe to NVMe), the first such
 * row could be one held back far above the newest, out of view by design.
 */
const activeRowInView = (page: Page) =>
  page.evaluate(() => {
    const list = document.querySelector<HTMLElement>("section.activity .rows");
    const row = [
      ...(list?.querySelectorAll<HTMLElement>('[data-phase="progress"], [data-phase="start"]') ?? []),
    ].at(-1);
    if (!list || !row) return null;
    const l = list.getBoundingClientRect();
    const r = row.getBoundingClientRect();
    return r.bottom > l.top && r.top < l.bottom;
  });

const activityScrollTop = (page: Page) =>
  page.evaluate(() => document.querySelector<HTMLElement>("section.activity .rows")?.scrollTop ?? -1);

test("auto-scroll: the activity list follows the file being copied; off, it stays put @activity.follow", async ({
  page,
  pickers,
}) => {
  test.setTimeout(120_000);
  const { slow, dest } = paths("activity-follow");
  // The app's own speed cap, so the copy lasts long enough to watch.
  const settings = await invoke<{ network: Record<string, unknown> }>(page, "get_settings");
  await invoke(page, "update_settings", {
    dto: { ...settings, network: { ...settings.network, mode: "fixed", fixedBytesPerSecond: 1024 * 1024 } },
  });
  try {
    // The activity list (and its Auto-scroll) shows once there is a job:
    // checked when this spec's own copy is under way, so it runs alone too.
    const follow = page.getByRole("checkbox", { name: "Auto-scroll" });

    await drop(page, [slow]);
    const dialog = page.getByRole("dialog").filter({ hasText: "Transfer dropped items" });
    await pickers.answer(dest);
    await dialog.getByRole("button", { name: "Pick destination" }).click();
    await dialog.getByRole("button", { name: "Start copying" }).click();
    // Its own job, by where it goes (the queue keeps a fixed number of
    // finished jobs, so a count can stay the same as one leaves).
    const into = (p: string) => p.replace(/\\/g, "/").toLowerCase();
    await expect
      .poll(async () => (await jobs(page)).some((j) => !!j.dst && into(j.dst).startsWith(into(dest))))
      .toBe(true);
    await expect(follow).toBeChecked();

    // The job list shows the newest job: scrolled to its end.
    await expect
      .poll(() =>
        page.evaluate(() => {
          const list = document.querySelector<HTMLElement>(".list[role='grid']");
          return !list || list.scrollHeight - list.scrollTop - list.clientHeight < 4;
        }),
      )
      .toBe(true);

    // Following: the row being copied is in view, again and again as it moves.
    for (let i = 0; i < 3; i++) {
      await expect.poll(() => activeRowInView(page), { timeout: 15_000 }).toBe(true);
      await page.waitForTimeout(1_000);
    }

    // Off: the list stays where it is while the copy moves on.
    await follow.uncheck();
    await page.waitForTimeout(500);
    const held = await activityScrollTop(page);
    await page.waitForTimeout(2_000);
    expect(await activityScrollTop(page), "unticked, the list does not move").toBe(held);

    // On again: it finds the file being copied.
    await follow.check();
    await expect.poll(() => activeRowInView(page), { timeout: 15_000 }).toBe(true);

    // Its own job, by where it goes. `list_jobs` is not in the order the
    // jobs were made, and the job menu's spec copied the same tree: build
    // 5's leg cancelled that one (`.at(-1)`), took its end for this one's
    // (`ended(page, slow)`), and left this copy running into the next spec.
    const own = (await jobs(page)).find((j) => !!j.dst && into(j.dst).startsWith(into(dest)))!;
    await invoke(page, "cancel_job", { id: own.id });
    await expect
      .poll(async () => (await jobs(page)).find((j) => j.id === own.id)?.state, { timeout: 60_000 })
      .toBe("cancelled");
    // The window takes a job's messages in order, its end after its last
    // rows: once it draws the job cancelled, none of its rows is still on
    // the way into the next spec's list (build 4's and build 5's legs:
    // rows arrived for 14 and 15 s after the engine stopped).
    await expect(page.locator(`[role='row'][data-job-id='${own.id}']`).first()).toHaveAttribute(
      "data-state",
      "cancelled",
      { timeout: 60_000 },
    );
  } finally {
    await invoke(page, "update_settings", { dto: settings });
  }
});
