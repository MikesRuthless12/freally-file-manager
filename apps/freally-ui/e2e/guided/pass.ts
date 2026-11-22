import { mkdirSync, readFileSync, writeFileSync } from "node:fs";

import { expect, type Page } from "@playwright/test";

import {
  answered,
  applyAnswer,
  countsLine,
  freshResults,
  nextStep,
  readResults,
  writeResults,
} from "../../scripts/guided/answers.mjs";
import { elsewhereOf, NEEDS, stepsOf } from "../../scripts/guided/steps.mjs";
import { invoke } from "../app/fixtures";
import { readPanel, showDone, showStep, type Pressed } from "./panel";
import { routineFor, type Routine } from "./routines";

/**
 * ⛔⛔ THE OWNER'S GUIDED PASS (roadmap 17.5m part 6; Freally MIDI Master's
 * TASK-228E is the reference), the loop: one step at a time, the app setting
 * it up and showing it on the real window over and over while the box says
 * what is shown and what is right. **OK** moves on; every answer is written
 * as it is given, `Live-To-Do-List.md` ticked and its counts said after each,
 * so a pass that stops resumes where it stopped.
 */

export interface PassOptions {
  /** `Live-To-Do-List.md`, read afresh before every answer is written into it. */
  liveToDo: string;
  /** `private/guided-results.json`. */
  results: string;
  /** Where the screenshots of *Something's wrong* go. */
  screens: string;
  /** How a step is shown; `setups.json`'s routines unless a test gives its own. */
  routineOf?: (text: string) => Routine | null;
  /** Stop after this many answers (a test's); the whole pass otherwise. */
  answers?: number;
  /** Between two showings of a step. */
  restMs?: number;
  /** Told each time a step's showing runs (a test counts them). */
  onShown?: (stepId: string) => void;
}

const pause = (ms: number) => new Promise((done) => setTimeout(done, ms));

/** What he pressed for the step now on screen: showing it over and over until he does. */
async function answerFor(page: Page, routine: Routine | null, id: string, { restMs = 1500, onShown }: PassOptions): Promise<Pressed> {
  for (;;) {
    const { pressed, mode } = await readPanel(page);
    if (pressed) return pressed;
    if (routine && mode === "watch") {
      await routine.show(page).catch((why) => console.log(`guided: the showing of ${id} stopped: ${why}`));
      onShown?.(id);
    }
    const until = Date.now() + (routine && mode === "watch" ? restMs : 250);
    while (Date.now() < until) {
      const now = await readPanel(page);
      if (now.pressed) return now.pressed;
      await pause(150);
    }
  }
}

/**
 * The window, ready for him on the pass's own scratch profile: the agreement
 * agreed and the first start's question answered (Ask me every time), so the
 * first thing he sees is the first step, never a form.
 */
export async function ready(page: Page): Promise<void> {
  if (!(await invoke<{ accepted: boolean }>(page, "eula_status")).accepted) {
    await invoke(page, "eula_accept");
    await page.reload();
  }
  const question = page.getByRole("dialog", { name: "Who copies files in Explorer?" });
  if (await question.isVisible({ timeout: 5000 }).catch(() => false)) {
    await question.getByRole("button", { name: /^\s*Ask me every time/ }).click();
  }
  await expect(page.locator("footer").getByRole("button", { name: "Settings", exact: true })).toBeVisible({ timeout: 60_000 });
}

/** Run the pass from the first step not answered; the number of answers given. */
export async function runPass(page: Page, options: PassOptions): Promise<number> {
  const routineOf = options.routineOf ?? routineFor;
  const list = readFileSync(options.liveToDo, "utf8");
  const steps = stepsOf(list);
  const elsewhere = elsewhereOf(list);
  let results = freshResults(steps, readResults(options.results));
  let at = nextStep(steps, results);
  let given = 0;
  const history: number[] = [];
  while (at >= 0 && (options.answers === undefined || given < options.answers)) {
    const step = steps[at]!;
    const routine = routineOf(step.text);
    await showStep(page, {
      index: at,
      total: steps.length,
      section: step.section,
      text: step.text,
      needs: NEEDS[step.needs as keyof typeof NEEDS],
      shows: routine?.says ?? "",
      canBack: history.length > 0,
    });
    if (routine?.setup) await routine.setup(page).catch(() => undefined);
    const pressed = await answerFor(page, routine, step.id, options);
    if (pressed.kind === "back") {
      at = history.pop() ?? at;
      continue;
    }
    const answer = pressed.kind === "skip" ? "skipped" : pressed.kind;
    const note = pressed.kind === "wrong" ? pressed.note : "";
    let screenshot = "";
    if (pressed.kind === "wrong") {
      mkdirSync(options.screens, { recursive: true });
      screenshot = `${options.screens}/${step.id}.png`;
      await page
        .screenshot({ path: screenshot, style: "#freally-guided { visibility: hidden !important; }" })
        .catch(() => (screenshot = ""));
    }
    results = answered(results, step.id, answer, { note, screenshot });
    writeResults(options.results, results);
    const now = readFileSync(options.liveToDo, "utf8");
    writeFileSync(options.liveToDo, applyAnswer(now, step, answer, note, countsLine(steps, results, { elsewhere })));
    given++;
    history.push(at);
    at = nextStep(steps, results, at + 1);
  }
  if (at < 0) await showDone(page, "Every step has its answer. Thank you.");
  return given;
}
