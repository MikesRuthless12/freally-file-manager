import { join } from "node:path";

import { test } from "../app/fixtures";
import { ready, runPass } from "./pass";

/**
 * ⛔⛔ THE OWNER'S GUIDED PASS (roadmap 17.5m part 6): he watches, the app
 * does the testing. Every open row of §1 of his `Live-To-Do-List.md`, one at a
 * time, on the release window: the app sets the step up and shows it over and
 * over, the box says what is shown and what is right, and **OK** moves on.
 * Run only by the leg's `--guided-test` (`pnpm test:guided`), never in a test
 * run.
 */
const REPO = join(process.cwd(), "..", "..");

test("the owner’s guided pass", async ({ page }) => {
  test.setTimeout(0);
  await ready(page);
  await runPass(page, {
    liveToDo: join(REPO, "Live-To-Do-List.md"),
    results: join(REPO, "private", "guided-results.json"),
    screens: join(REPO, "private", "guided-screens"),
  });
});
