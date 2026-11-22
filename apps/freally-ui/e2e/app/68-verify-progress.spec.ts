/**
 * A copy with Verify after copy on (owner, 2026-11-21: "if verify is on, is
 * copying half of the progressbar percentage and then verifying the other
 * half, and does it keep a timer countdown for verifying, or does it even
 * have the percentage in the progressbar for verifying the files after they
 * have been copied, if not then it should"): the bar is two halves, the copy
 * then the verify; the running head says each half's percent; the job's
 * percent never goes back (a verify pass used to restart it at 0 %); the
 * job carries its bytes verified, all of them at its end.
 */

import type { Page } from "@playwright/test";

import { bigFolder } from "./big";
import { drop, ENV, expect, invoke, paths, test } from "./fixtures";
import { ended, jobs } from "./tree";

type Settings = { transfer: Record<string, unknown>; network: Record<string, unknown> } & Record<string, unknown>;

/** The running head's big figure as a number ("37.50%" → 37.5). */
const headPercent = (page: Page) =>
  page
    .getByTestId("running-figures")
    .locator(".big")
    .innerText()
    .then((t) => Number((/([\d.,]+)\s*%/.exec(t)?.[1] ?? "NaN").replace(",", ".")))
    .catch(() => Number.NaN);

test("verify: a verifying copy is one bar of two halves, each said, its percent never going back @copy.verify-progress", async ({
  page,
  pickers,
}) => {
  test.setTimeout(120_000);
  const original = await invoke<Settings>(page, "get_settings");
  const src = bigFolder(ENV.trees, "VerifyHalves");
  const { dest } = paths("verify-halves");
  try {
    // Verify after copy, and the app's own speed cap so the job lasts
    // long enough to watch.
    await invoke(page, "update_settings", {
      dto: {
        ...original,
        transfer: { ...original.transfer, verify: "blake3" },
        network: { ...original.network, mode: "fixed", fixedBytesPerSecond: 4 * 1024 * 1024 },
      },
    });
    await drop(page, [src]);
    const sheet = page.getByRole("dialog").filter({ hasText: "Transfer dropped items" });
    await expect(sheet).toBeVisible();
    await pickers.answer(dest);
    await sheet.getByRole("button", { name: "Pick destination" }).click();
    await sheet.getByRole("button", { name: "Start copying" }).click();

    // From the start until the job ends, in one pass (build 7's leg: a
    // copy over before a slower look was done): the job's percent, which
    // never goes back; both halves said; the bar's mark between them.
    const head = page.getByTestId("running-head");
    const phases = head.getByTestId("running-phases");
    const halfway = page.getByTestId("progress-run").locator("line.halfway");
    const seen: number[] = [];
    let said = false;
    let marked = false;
    const into = (p: string) => p.replace(/\\/g, "/").toLowerCase();
    for (let i = 0; i < 600; i++) {
      const own = (await jobs(page)).find((j) => !!j.dst && into(j.dst).startsWith(into(dest)));
      if (own && ["succeeded", "failed", "cancelled"].includes(own.state)) break;
      if (await head.isVisible().catch(() => false)) {
        const p = await headPercent(page);
        if (Number.isFinite(p)) seen.push(p);
        const text = await phases.innerText().catch(() => "");
        said ||= /Copying/.test(text) && /Verifying/.test(text);
        marked ||= (await halfway.count()) === 1;
      }
      await page.waitForTimeout(50);
    }
    expect(said, "the running head said both halves").toBe(true);
    expect(marked, "the bar was drawn as two halves").toBe(true);
    expect(seen.length, "the head's percent was read while the job ran").toBeGreaterThan(2);
    for (let i = 1; i < seen.length; i++) {
      expect(seen[i], `the percent went back: ${seen.slice(Math.max(0, i - 3), i + 1).join(" → ")}`).toBeGreaterThanOrEqual(
        seen[i - 1],
      );
    }

    const job = await ended(page, src, 90_000, dest);
    expect(job.state).toBe("succeeded");
    const listed = (await invoke<{ id: number; bytesTotal: number; bytesVerified: number | null }[]>(page, "list_jobs")).find(
      (j) => j.id === job.id,
    );
    expect(listed?.bytesVerified, "every byte verified at the end").toBe(listed?.bytesTotal);
  } finally {
    await invoke(page, "update_settings", { dto: original });
  }
});
