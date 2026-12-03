// @vitest-environment jsdom
import { describe, expect, it } from "vitest";

import { neighbourRow } from "../../src/lib/row-nav";

/**
 * The job list moved the arrow keys' focus to the row's own sibling, and
 * each row sits alone in its holder: there was never one, and the keys
 * did nothing (Gemini's review, B-107).
 */
describe("the job list's arrow keys", () => {
  function list(n: number): HTMLElement[] {
    const root = document.createElement("div");
    const rows: HTMLElement[] = [];
    for (let i = 0; i < n; i++) {
      const holder = document.createElement("div");
      holder.className = "holder";
      const row = document.createElement("div");
      row.className = "row";
      row.tabIndex = 0;
      holder.appendChild(row);
      root.appendChild(holder);
      rows.push(row);
    }
    return rows;
  }

  it("move to the next and the previous row across holders", () => {
    const rows = list(3);
    expect(neighbourRow(rows[0], 1)).toBe(rows[1]);
    expect(neighbourRow(rows[1], 1)).toBe(rows[2]);
    expect(neighbourRow(rows[2], -1)).toBe(rows[1]);
  });

  it("stop at the ends", () => {
    const rows = list(2);
    expect(neighbourRow(rows[0], -1)).toBeNull();
    expect(neighbourRow(rows[1], 1)).toBeNull();
  });
});
