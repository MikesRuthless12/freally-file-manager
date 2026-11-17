/**
 * The header never lays one thing over another (found 2026-11-17, the
 * owner: "the "1.00 MB Active" badge was sitting over the "Add Files"
 * button"). The summary column shrank to its share of the row while its
 * badges kept their width and spilled over the toolbar beside it.
 *
 * At the window's narrowest (960, `minWidth`), its first size (1120) and a
 * wide one, with a job running, the speed cap's badge and the power
 * badge both showing: every toolbar button is whole and on top at its own
 * centre, and nothing of the summary reaches into the toolbar.
 */

import { expect, test } from "./fixtures/test";

const RUNNING_GLOBALS = {
  state: "copying",
  activeJobs: 1,
  queuedJobs: 2,
  pausedJobs: 0,
  bytesDone: 2_600_000_000,
  bytesTotal: 4_100_000_000,
  rateBps: 412 * 1024 * 1024,
  etaSeconds: 3725,
};

for (const width of [960, 1120, 1280])
  test(`the header at ${width} px wide, both speed badges showing, covers no button`, async ({ page, tauri }) => {
    await page.setViewportSize({ width, height: 640 });
    await page.goto("/");
    await page.getByText(/drop files or folders/i).first().waitFor();
    await tauri.emit("globals", RUNNING_GLOBALS);
    await tauri.emit("shape-rate-changed", { bytesPerSecond: 1024 * 1024, source: "schedule" });
    await tauri.emit("power-action-changed", { kind: "cap", reason: "on-battery", bytesPerSecond: 512 * 1024 });

    const header = page.locator("header.header");
    await expect(header.getByRole("button", { name: /Bandwidth limit active/ })).toBeVisible();

    const verdict = await header.evaluate((el) => {
      const toolbar = el.querySelector<HTMLElement>(".actions")!;
      const bar = toolbar.getBoundingClientRect();
      const problems: string[] = [];
      for (const b of toolbar.querySelectorAll<HTMLElement>("button")) {
        const r = b.getBoundingClientRect();
        const name = b.getAttribute("aria-label") ?? b.textContent?.trim();
        if (r.right > window.innerWidth + 0.5 || r.left < -0.5) problems.push(`${name}: off the window`);
        const hit = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2);
        if (!hit || !b.contains(hit)) problems.push(`${name}: covered by ${hit?.className || hit?.tagName}`);
      }
      for (const item of el.querySelectorAll<HTMLElement>(".summary *")) {
        const r = item.getBoundingClientRect();
        if (r.width === 0 || getComputedStyle(item).visibility === "hidden") continue;
        // Drawn past its clip, a box's own rectangle still reports its whole
        // size: only what is seen counts, so clip it to the summary first.
        const clip = el.querySelector<HTMLElement>(".summary")!.getBoundingClientRect();
        const seenRight = getComputedStyle(el.querySelector(".summary")!).overflow === "visible" ? r.right : Math.min(r.right, clip.right);
        if (seenRight > bar.left + 0.5 && r.left < bar.right)
          problems.push(`${item.className || item.tagName} reaches ${Math.round(seenRight - bar.left)} px into the toolbar`);
      }
      return problems;
    });
    if (process.env.HEADER_SHOTS)
      await header.screenshot({ path: `../../target/visual/header-${process.env.HEADER_SHOTS}-${width}.png` });
    expect(verdict, "the header lays nothing over its toolbar").toEqual([]);
  });
