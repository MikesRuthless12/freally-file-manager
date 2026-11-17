import { defineConfig } from "@playwright/test";

/**
 * THE EXPLORER PASS (`node scripts/explorer-pass.mjs`): the default copy
 * handler on the real Windows Explorer, the release app running as an
 * installed copy. One window, one state, in order.
 */
export default defineConfig({
  testDir: "./e2e/explorer",
  testMatch: "**/*.spec.ts",
  fullyParallel: false,
  workers: 1,
  retries: 0,
  timeout: 120_000,
  expect: { timeout: 20_000 },
  use: { actionTimeout: 15_000, screenshot: "only-on-failure" },
  reporter: [["list"], ["json", { outputFile: process.env.FREALLY_APP_REPORT ?? "../../target/e2e-app/report-explorer.json" }]],
  outputDir: "../../target/e2e-app/results-explorer",
});
