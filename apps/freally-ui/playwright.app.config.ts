import { defineConfig } from "@playwright/test";

/** Which pass of the leg: the main one (empty), `relaunch` or `intro`. */
const PHASE = process.env.FREALLY_APP_PHASE ?? "";

/**
 * ⛔ THE RELEASE APP, END TO END (roadmap 17.5k; `pnpm test:e2e:app`): the
 * release app's own window, driven over WebView2's DevTools.
 * `scripts/e2e-app.mjs` builds it, starts it on a scratch profile and
 * points these specs at it (`FREALLY_APP_CDP`). The mocked-bridge browser
 * leg is `playwright.config.ts`; nothing here is mocked but the OS's own
 * file pickers (`e2e/app/fixtures.ts`).
 *
 * One window, one state: the specs run in file order, one at a time. The
 * licence is answered first; the inventory, which judges the whole run,
 * runs last, even after a red spec.
 */
export default defineConfig({
  testDir: "./e2e/app",
  testMatch: "**/*.spec.ts",
  fullyParallel: false,
  workers: 1,
  forbidOnly: !!process.env.CI,
  retries: 0,
  timeout: 90_000,
  expect: { timeout: 15_000 },
  // A click on a control that is not there fails in 15 s, not at the
  // test's 90 s (a long copy waits with its own timeout).
  // A failed test keeps a picture of the window: a page of thousands of
  // activity rows is too large for the text snapshot to be kept.
  use: { actionTimeout: 15_000, screenshot: "only-on-failure" },
  reporter: [
    ["list"],
    ["json", { outputFile: process.env.FREALLY_APP_REPORT ?? "../../target/e2e-app/report.json" }],
  ],
  // A folder per pass: each run of Playwright empties its own, and one
  // shared folder lost the main pass's failure pictures to the passes after it.
  outputDir: `../../target/e2e-app/results${PHASE ? `-${PHASE}` : ""}`,
  // The restart pass (`FREALLY_APP_PHASE=relaunch`, `scripts/e2e-app.mjs`):
  // the app killed and started again on the same profile, and only
  // `e2e/app/relaunch/` run against it. The intro pass
  // (`FREALLY_APP_PHASE=intro`): the app started plainly, as a person opens
  // it, by the spec's own worker, and only `e2e/app/intro/`. The main pass
  // never runs those.
  projects:
    PHASE === "relaunch" || PHASE === "intro"
      ? [{ name: PHASE, testMatch: new RegExp(`${PHASE}[\\\\/][^\\\\/]+\\.spec\\.ts$`) }]
      : [
          { name: "licence", testMatch: /licence\.spec\.ts$/, teardown: "inventory" },
          {
            name: "window",
            testIgnore: [/(licence|inventory)\.spec\.ts$/, /relaunch[\\/]/, /intro[\\/]/],
            dependencies: ["licence"],
          },
          { name: "inventory", testMatch: /inventory\.spec\.ts$/ },
        ],
});
