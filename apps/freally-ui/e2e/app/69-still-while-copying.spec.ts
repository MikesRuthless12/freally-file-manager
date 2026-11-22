/**
 * The window draws nothing it doesn't need to (found 2026-11-21): a
 * waiting ring left spinning behind the job pane's hidden totals, and the
 * wordmark's turn, kept the window drawing forever, and every copy on the
 * PC ran slower while the app was open (10,000 small files: 5.59 s with
 * them turning, 4.35 s with them still). Idle, the only endless animation is
 * the wordmark's turn; while a copy runs, the wordmark rests too.
 */

import type { Page } from "@playwright/test";

import { bigFolder } from "./big";
import { drop, ENV, expect, invoke, paths, test } from "./fixtures";
import { ended, jobs } from "./tree";

type Settings = { network: Record<string, unknown> } & Record<string, unknown>;

/** Every animation in the window that would run forever: its name, and whether anyone can see it. */
const endless = (page: Page) =>
  page.evaluate(() =>
    document
      .getAnimations()
      .filter((a) => a.playState === "running" && a.effect?.getTiming().iterations === Infinity)
      .map((a) => {
        const target = (a.effect as KeyframeEffect | null)?.target as Element | null;
        const seen = !!target?.checkVisibility?.({ visibilityProperty: true, opacityProperty: true });
        return { name: String((a as CSSAnimation).animationName ?? a.id), seen };
      }),
  );

test("the window turns nothing forever out of sight, and the wordmark never turns @look.still-while-copying", async ({
  page,
  pickers,
}) => {
  test.setTimeout(120_000);
  type Running = { name: string; seen: boolean };
  const turning = (all: Running[]) => all.filter((a) => a.name.includes("wordmark-turn"));
  // A queued job's ring may spin (the leg shares one app with every spec
  // before this one); nothing may spin where no one can see it.
  const hidden = (await endless(page)).filter((a) => !a.seen).map((a) => a.name);
  expect(hidden, "nothing turns forever where no one can see it").toEqual([]);

  const original = await invoke<Settings>(page, "get_settings");
  const src = bigFolder(ENV.trees, "StillWhileCopying");
  const { dest } = paths("still-while-copying");
  try {
    // The app's own speed cap, so the copy lasts long enough to look.
    await invoke(page, "update_settings", {
      dto: { ...original, network: { ...original.network, mode: "fixed", fixedBytesPerSecond: 4 * 1024 * 1024 } },
    });
    await drop(page, [src]);
    const sheet = page.getByRole("dialog").filter({ hasText: "Transfer dropped items" });
    await expect(sheet).toBeVisible();
    await pickers.answer(dest);
    await sheet.getByRole("button", { name: "Pick destination" }).click();
    await sheet.getByRole("button", { name: "Start copying" }).click();

    const into = (p: string) => p.replace(/\\/g, "/").toLowerCase();
    let looked = false;
    for (let i = 0; i < 400 && !looked; i++) {
      const own = (await jobs(page)).find((j) => !!j.dst && into(j.dst).startsWith(into(dest)));
      if (own?.state === "running") {
        await page.waitForTimeout(300);
        expect(turning(await endless(page)), "the wordmark stands still while a copy runs").toEqual([]);
        looked = true;
      }
      await page.waitForTimeout(50);
    }
    expect(looked, "the copy was seen running").toBe(true);
    const job = await ended(page, src, 90_000, dest);
    expect(job.state).toBe("succeeded");
    // Done: it still stands still (owner, 2026-11-22: it never turns).
    expect(turning(await endless(page)), "the wordmark never turns").toEqual([]);
  } finally {
    await invoke(page, "update_settings", { dto: original });
  }
});
