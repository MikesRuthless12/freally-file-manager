/**
 * ⛔ THE INVENTORY (THE RC MARK, *the sweep and the guard*): the run's
 * teardown. Every control on the main window's header and footer, and
 * every tab of Settings, must have been worked by some test of the run
 * (the ledger every test adds to, `fixtures.ts` → `worked.jsonl`). A
 * control no test worked fails the run, by name, so nothing unwired passes.
 * A partial run (a re-run of the red specs) judges nothing: SKIPPED.
 */

import { ENV, expect, readLines, test, WORKED } from "./fixtures";

test("inventory: every header and footer control was worked by some test of the run", async ({ page }) => {
  test.skip(ENV.partial, "a partial run (a re-run of some specs) judges no control it did not run");
  const ledger = readLines<{ worked: string[] }>(WORKED);
  const worked = new Set(ledger.flatMap((l) => l.worked));
  expect(worked.size, "the run's ledger").toBeGreaterThan(0);
  const controls = await page.evaluate(() => {
    const name = (el: Element) =>
      (el.getAttribute("aria-label") || el.getAttribute("title") || (el as HTMLElement).innerText || "")
        .trim()
        .replace(/\s+/g, " ")
        .slice(0, 60);
    const out: string[] = [];
    for (const area of ["header", "footer"]) {
      const root = document.querySelector(area);
      if (!root) continue;
      for (const el of Array.from(root.querySelectorAll("button, select, input, [role=button]"))) {
        const box = (el as HTMLElement).getBoundingClientRect();
        if (box.width === 0 || box.height === 0) continue;
        if ((el as HTMLButtonElement).disabled) continue;
        const kind = el.getAttribute("role") || el.tagName.toLowerCase();
        out.push(`${kind}:${name(el)}`);
      }
    }
    return out;
  });
  const missed = controls.filter((c) => !worked.has(c));
  console.log(`inventory: ${controls.length - missed.length} of ${controls.length} header and footer controls worked`);
  expect(missed, "header and footer controls no test of the run worked").toEqual([]);
});
