import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import type { Page } from "@playwright/test";

import { readResults } from "../../scripts/guided/answers.mjs";
import { stepsOf } from "../../scripts/guided/steps.mjs";
import { runPass } from "../guided/pass";
import type { Routine } from "../guided/routines";
import { expect, test } from "./fixtures";

/**
 * ⛔⛔ THE OWNER'S GUIDED PASS (roadmap 17.5m part 6), proved in the release
 * window on a list of its own (never his `Live-To-Do-List.md`): the box over
 * the app, each step shown over and over until he answers, his answers kept
 * as they are given, and the list's counts said after each. The pass he runs
 * is `pnpm test:guided` (the leg's `--guided-test`).
 */

const LIST = [
  "# Live To-Do",
  "",
  "## ☐ §1. Needs you",
  "",
  "### 1a. Needs your hands",
  "",
  "- [ ] **needs you**: the **first** step, its words",
  "      going on to a second line.",
  "- [ ] **needs you, with a USB drive**: the second step, a `drive` plugged in.",
  "- [ ] **needs you, on a Mac**: never asked on this PC.",
  "",
  "### 1b. Needs you watching",
  "",
  "- [ ] **needs you watching**: the third step.",
  "",
  "---",
  "",
  "## ☐ §2. A machine can prove these",
  "",
].join("\n");

/** A list, its results and its screens, in a folder of the test's own. */
function scratchPass() {
  const dir = mkdtempSync(join(tmpdir(), "fmm-guided-"));
  const liveToDo = join(dir, "Live-To-Do-List.md");
  writeFileSync(liveToDo, LIST);
  return { liveToDo, results: join(dir, "private", "guided-results.json"), screens: join(dir, "screens") };
}

/** A showing that moves the pointer and counts itself, per step. */
function counting(): { routine: Routine; shown: Map<string, number> } {
  const shown = new Map<string, number>();
  return {
    shown,
    routine: {
      says: "The test moves the pointer across the window.",
      show: async (page: Page) => {
        await page.mouse.move(500, 300, { steps: 6 });
        await page.mouse.move(700, 360, { steps: 6 });
      },
    },
  };
}

const box = (page: Page) => page.locator("#freally-guided");
const pressIn = (page: Page, name: string) => box(page).locator(`[data-press="${name}"]`).first();

/**
 * A press while the test's showing moves the page's one pointer: as an event
 * on the button, so the showing cannot move the pointer between a click's
 * move and its press. The test with no showing presses with the pointer, as
 * he does.
 */
const tap = (page: Page, name: string) => pressIn(page, name).dispatchEvent("click");

// The box is the pass's, never the app's: gone after each test, so no later
// spec presses through it and the inventory counts none of its buttons.
test.afterEach(async ({ page }) => {
  await page.evaluate(() => {
    document.getElementById("freally-guided")?.remove();
    delete window.__guided;
  });
});

test("the guided pass in watch mode: the app shows a step over and over without him, and stops when he presses OK @shell.guided.watch", async ({
  page,
}) => {
  await page.keyboard.press("Escape");
  const paths = scratchPass();
  const { routine, shown } = counting();
  const [first] = stepsOf(LIST);
  const pass = runPass(page, {
    ...paths,
    routineOf: () => routine,
    answers: 1,
    restMs: 200,
    onShown: (id) => shown.set(id, (shown.get(id) ?? 0) + 1),
  });
  await expect(box(page)).toBeVisible();
  await expect(box(page)).toContainText("step 1 of 3");
  await expect(box(page)).toContainText("Needs you");
  await expect(box(page)).toContainText("going on to a second line");
  // twice, and nobody pressed anything
  await expect.poll(() => shown.get(first!.id) ?? 0, { timeout: 30_000 }).toBeGreaterThanOrEqual(2);
  await tap(page, "ok");
  expect(await pass).toBe(1);
  const after = shown.get(first!.id);
  await page.waitForTimeout(800);
  expect(shown.get(first!.id), "stopped on OK").toBe(after);
  expect(readResults(paths.results).answers[first!.id]?.answer).toBe("ok");
});

test("the guided pass: OK, Something's wrong with a note, Back, Let me try and Watch again, each answer kept and the list's counts said after each @shell.guided", async ({
  page,
}) => {
  await page.keyboard.press("Escape");
  const paths = scratchPass();
  const { routine, shown } = counting();
  const [first, second, third] = stepsOf(LIST);
  const pass = runPass(page, {
    ...paths,
    routineOf: () => routine,
    answers: 3,
    restMs: 200,
    onShown: (id) => shown.set(id, (shown.get(id) ?? 0) + 1),
  });

  // 1: OK
  await expect(box(page)).toContainText("step 1 of 3");
  await expect(pressIn(page, "back")).toBeDisabled();
  await tap(page, "ok");

  // 2: needs his hands, said before it starts; something's wrong, with a note
  await expect(box(page)).toContainText("step 2 of 3");
  await expect(box(page).locator("code")).toHaveText("drive");
  await tap(page, "wrong");
  await box(page).locator("textarea").fill("the drive is not seen");
  await tap(page, "save");

  // 3: Back to 2, then Let me try (the showing stops) and Watch again (it goes on)
  await expect(box(page)).toContainText("step 3 of 3");
  await expect(box(page)).toContainText("Needs you watching");
  await tap(page, "back");
  await expect(box(page)).toContainText("step 2 of 3");
  await tap(page, "try");
  await expect(box(page).locator(".pill")).toBeVisible();
  await page.waitForTimeout(600);
  const trying = shown.get(second!.id) ?? 0;
  await page.waitForTimeout(1200);
  expect(shown.get(second!.id) ?? 0, "nothing shown while he tries").toBe(trying);
  await box(page).locator(".pill").dispatchEvent("click");
  await expect.poll(() => shown.get(second!.id) ?? 0).toBeGreaterThan(trying);
  await tap(page, "ok");

  expect(await pass).toBe(3);
  const answers = readResults(paths.results).answers;
  expect(answers[first!.id]?.answer).toBe("ok");
  expect(answers[second!.id]?.answer, "changed after Back").toBe("ok");
  expect(answers[third!.id]).toBeUndefined();

  // the list: two rows ticked, never a mark left behind, the counts under §1
  const list = readFileSync(paths.liveToDo, "utf8");
  expect(list).toMatch(/- \[x\] \*\*needs you\*\*: the \*\*first\*\* step, its words\n {6}going on to a second line\. ✅ Tested by the owner on Windows, \d{4}-\d{2}-\d{2} \(the guided pass\)\./);
  expect(list).toMatch(/- \[x\] \*\*needs you, with a USB drive\*\*: the second step, a `drive` plugged in\. ✅ Tested/);
  expect(list).not.toContain("❌");
  expect(list).toContain("- [ ] **needs you watching**: the third step.");
  expect(list).toMatch(/\*\*The guided pass:\*\* Windows: 2 of 3 rows tested \(66\.7 %\) · passed 2 · failed 0\. 1 more need another OS/);
});

test("the guided pass keeps a wrong answer's note and screenshot, and resumes where it stopped @shell.guided", async ({ page }) => {
  await page.keyboard.press("Escape");
  const paths = scratchPass();
  const [first, second] = stepsOf(LIST);
  const quiet = () => null;
  const once = runPass(page, { ...paths, routineOf: quiet, answers: 1 });
  await expect(box(page)).toContainText("step 1 of 3");
  await pressIn(page, "wrong").click();
  await box(page).locator("textarea").fill("far too dark");
  await pressIn(page, "save").click();
  expect(await once).toBe(1);
  const wrong = readResults(paths.results).answers[first!.id]!;
  expect(wrong).toMatchObject({ answer: "wrong", note: "far too dark" });
  expect(readFileSync(wrong.screenshot!).subarray(1, 4).toString()).toBe("PNG");
  expect(readFileSync(paths.liveToDo, "utf8")).toContain("- [ ] ❌ far too dark (the guided pass) — **needs you**: the **first** step, its words");

  // a new pass begins at the first step not answered; Later keeps it for the end
  const again = runPass(page, { ...paths, routineOf: quiet, answers: 1 });
  await expect(box(page)).toContainText("step 1 of 2");
  await expect(box(page)).toContainText("the second step");
  await pressIn(page, "skip").click();
  expect(await again).toBe(1);
  expect(readResults(paths.results).answers[second!.id]?.answer).toBe("skipped");
});
