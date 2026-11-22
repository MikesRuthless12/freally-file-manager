// ⛔⛔ THE OWNER'S GUIDED PASS (roadmap 17.5m part 6): its steps are §1's open
// rows, each asked once; his answers are kept and written back into the list.
import { existsSync, mkdtempSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

import {
  answered,
  applyAnswer,
  countsLine,
  freshResults,
  nextStep,
  readResults,
  writeResults,
} from "../../scripts/guided/answers.mjs";
import { elsewhereOf, rowsOf, stepsOf } from "../../scripts/guided/steps.mjs";

const LIST = [
  "# Live To-Do",
  "",
  "## ☐ §1. Needs you — the guided pass",
  "",
  "### 1a. Needs your hands",
  "",
  "- [ ] **needs you**: drag a folder from Explorer onto the window; the",
  "      staging dialog opens with it. *Why:* a real drag.",
  "- [x] **needs you**: already done.",
  "- [ ] **needs you, on a Mac**: ⌘V in Finder.",
  "- [ ] **needs you, on Linux (X11)**: Ctrl+V in Nautilus.",
  "",
  "- [ ] **needs you, with a USB drive**: a real copy to the drive.",
  "",
  "### 1b. Needs you watching",
  "",
  "- [ ] **needs you watching**: the **title bar** is dark in the dark theme.",
  "- [ ] **needs you watching**: the **title bar** is dark in the dark theme.",
  "",
  "### 1c. Needs you listening",
  "",
  "- [ ] **needs you listening**: the interface sounds.",
  "",
  "---",
  "",
  "## ☐ §2. A machine can prove these",
  "",
  "### 2a",
  "",
  "- [ ] **needs you**: not in §1, never asked.",
  "",
].join("\r\n");

describe("the guided pass's steps", () => {
  it("are §1's open rows this PC can show, each a whole row read as one line", () => {
    const steps = stepsOf(LIST);
    expect(steps.map((s) => [s.section.slice(0, 2), s.needs])).toEqual([
      ["1a", "you"],
      ["1a", "you"],
      ["1b", "watching"],
      ["1b", "watching"],
      ["1c", "watching"],
    ]);
    expect(steps[0].text).toBe(
      "**needs you**: drag a folder from Explorer onto the window; the staging dialog opens with it. *Why:* a real drag.",
    );
  });

  it("leave another OS's rows out, counted apart", () => {
    expect(stepsOf(LIST).some((s) => /Mac|Linux/.test(s.text))).toBe(false);
    expect(elsewhereOf(LIST)).toBe(2);
  });

  it("give no two steps one id (a row repeated is asked twice)", () => {
    const ids = stepsOf(LIST).map((s) => s.id);
    expect(new Set(ids).size).toBe(ids.length);
    expect(ids[3]).toBe(`${ids[2]}-2`);
  });

  it("cover every open needs-you row of the real list once, and none twice", () => {
    const real = join(process.cwd(), "..", "..", "Live-To-Do-List.md");
    if (!existsSync(real)) return; // private: only on the owner's machine
    const text = readFileSync(real, "utf8");
    const steps = stepsOf(text);
    const open = rowsOf(text).rows.filter((r) => r.open && !r.marked);
    expect(steps.length + elsewhereOf(text)).toBe(open.length);
    expect(new Set(steps.map((s) => s.id)).size).toBe(steps.length);
  });
});

describe("the guided pass's answers", () => {
  const steps = stepsOf(LIST);
  const on = new Date("2026-11-18T20:00:00Z");

  it("an OK ticks the row and says when he tested it, at its end", () => {
    const results = answered({ version: 1, answers: {} }, steps[0].id, "ok", { at: on });
    const after = applyAnswer(LIST, steps[0], "ok", "", countsLine(steps, results, { elsewhere: 2, at: on }), on);
    expect(after).toContain(
      "- [x] **needs you**: drag a folder from Explorer onto the window; the\r\n" +
        "      staging dialog opens with it. *Why:* a real drag. ✅ Tested by the owner on Windows, 2026-11-18 (the guided pass).",
    );
    expect(after).toContain(
      "**The guided pass:** Windows: 1 of 5 rows tested (20.0 %) · passed 1 · failed 0. 2 more need another OS (not testable on this PC). Last answer 2026-11-18 20:00.",
    );
    expect(stepsOf(after)).toHaveLength(4);
    expect(after.split("\r\n").length).toBe(LIST.split("\r\n").length + 2);
  });

  it("something wrong marks the row with his note; it is not asked again until the mark is taken off", () => {
    const after = applyAnswer(LIST, steps[4], "wrong", "  far   too quiet ", "**The guided pass:** x", on);
    expect(after).toContain("- [ ] ❌ far too quiet (the guided pass) — **needs you listening**: the interface sounds.");
    expect(stepsOf(after).map((s) => s.id)).not.toContain(steps[4].id);
    const fixed = after.replace("❌ far too quiet (the guided pass) — ", "");
    expect(stepsOf(fixed).map((s) => s.id)).toContain(steps[4].id);
  });

  it("Back and a second answer rewrite the row from its words, never stacking marks", () => {
    const ok = applyAnswer(LIST, steps[0], "ok", "", "**The guided pass:** a", on);
    const wrong = applyAnswer(ok, steps[0], "wrong", "the dialog is empty", "**The guided pass:** b", on);
    expect(wrong).toContain(
      "- [ ] ❌ the dialog is empty (the guided pass) — **needs you**: drag a folder from Explorer onto the window; the\r\n" +
        "      staging dialog opens with it. *Why:* a real drag.\r\n",
    );
    expect(wrong).not.toContain("✅ Tested");
    const again = applyAnswer(wrong, steps[0], "ok", "", "**The guided pass:** c", on);
    expect(again).not.toContain("❌");
    expect(again.match(/✅ Tested/g)).toHaveLength(1);
    expect(again.match(/\*\*The guided pass:\*\*/g)).toHaveLength(1);
  });

  it("are kept on disk as given, resume at the first not answered, then the skipped", () => {
    const file = join(mkdtempSync(join(tmpdir(), "fmm-guided-")), "private", "guided-results.json");
    let results = readResults(file);
    results = answered(results, steps[0].id, "ok");
    results = answered(results, steps[1].id, "skipped");
    results = answered(results, steps[2].id, "wrong", { note: "dark", screenshot: "s.png" });
    writeResults(file, results);
    const back = readResults(file);
    expect(back.answers[steps[2].id]).toMatchObject({ answer: "wrong", note: "dark", screenshot: "s.png" });
    expect(nextStep(steps, back)).toBe(3);
    const done = steps.reduce((r, s) => (r.answers[s.id] ? r : answered(r, s.id, "ok")), back);
    expect(nextStep(steps, done)).toBe(1);
    // a wrong answer whose row is listed again (its mark taken off) is asked again
    expect(freshResults(steps, back).answers[steps[2].id]).toBeUndefined();
    expect(() => answered(results, "x", "maybe")).toThrow();
  });
});
