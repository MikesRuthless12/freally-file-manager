import { defineConfig, devices } from "@playwright/test";

/**
 * ⛔⛔ THE WEBKIT LEG (roadmap 17.5l; the owner, 2026-10-24: "can you add this
 * beta webkit playwright leg to each one of my roadmaps"; Freally Flipcopy's
 * TASK-097, Freally Takelight's way). macOS runs the interface in WKWebView
 * and Linux in WebKitGTK: WebKit, which the app leg (WebView2 over CDP) never
 * reaches. So every feature of the coverage list (`e2e/app/coverage.json`)
 * has one short test here, tagged `@<id>` (`e2e/webkit/`), on the release
 * build of the interface (`vite build`, served as it ships) with the mocked
 * bridge, held by `scripts/check-app-coverage.mjs --webkit`.
 *
 * ⚠ Fast: the whole leg in a minute or two, never the 30-45 minute run the
 * owner refused. One worker, every wait ×6 (`timeout`), as Flipcopy's: WebKit
 * draws in software in the container.
 *
 * Run where `ci:linux` runs it (the Linux container,
 * `docker/linux-parity/run-parity.sh` with `RUN_WEBKIT=1`) at the RC marks,
 * `v1.0.0-rc` and `v2.0.0-rc`; anywhere Playwright's WebKit is installed by
 * hand: `pnpm exec playwright test -c playwright.webkit.config.ts`. A red
 * test is re-run by itself: `-- --grep "@copy\.drop"`.
 */

const PORT = Number(process.env.FREALLY_WEBKIT_PORT ?? 1443);
const OUT = "../../target/e2e-webkit/dist";
/** Every wait ×6 in the container (WebKit draws in software there); a local run may set 1. */
const STRETCH = Number(process.env.FREALLY_WEBKIT_STRETCH ?? 6);

export default defineConfig({
  testDir: "./e2e/webkit",
  testMatch: "**/*.spec.ts",
  fullyParallel: false,
  workers: 1,
  retries: 0,
  forbidOnly: !!process.env.CI,
  // WebKit draws in software in the container: every wait stretched ×6.
  timeout: STRETCH * 30_000,
  expect: { timeout: STRETCH * 5_000 },
  reporter: [
    ["list"],
    ["json", { outputFile: process.env.FREALLY_WEBKIT_REPORT ?? "../../target/e2e-webkit/report.json" }],
  ],
  outputDir: "../../target/e2e-webkit/results",
  use: {
    baseURL: `http://127.0.0.1:${PORT}`,
    actionTimeout: STRETCH * 5_000,
    screenshot: "only-on-failure",
  },
  projects: [
    {
      name: "webkit",
      use: {
        ...devices["Desktop Safari"],
        viewport: { width: 1280, height: 800 },
        deviceScaleFactor: 1,
        // A machine whose own download of Playwright's WebKit stalled names
        // another build (as the Chromium leg's FREALLY_E2E_CHROME does); the
        // Linux container installs its own.
        launchOptions: process.env.FREALLY_WEBKIT_EXE ? { executablePath: process.env.FREALLY_WEBKIT_EXE } : {},
      },
    },
  ],
  // The interface as it ships: built, then served as built (never the dev server).
  webServer: {
    // Its own folder: never the app's `dist/`, which a release build embeds.
    command: `pnpm exec vite build --outDir ${OUT} --emptyOutDir && pnpm exec vite preview --outDir ${OUT} --port ${PORT} --strictPort --host 127.0.0.1`,
    url: `http://127.0.0.1:${PORT}`,
    reuseExistingServer: false,
    timeout: 300_000,
  },
});
