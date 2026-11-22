import { defineConfig } from "@playwright/test";

/**
 * ⛔⛔ THE OWNER'S GUIDED PASS (roadmap 17.5m part 6): the release window the
 * app leg starts (`scripts/e2e-app.mjs --guided-test`), and the pass alone, as
 * long as he takes. `pnpm test:guided`.
 */
export default defineConfig({
  testDir: "./e2e/guided",
  testMatch: /guided\.spec\.ts$/,
  fullyParallel: false,
  workers: 1,
  retries: 0,
  timeout: 0,
  expect: { timeout: 20_000 },
  reporter: [["list"]],
  outputDir: "../../target/e2e-app/results-guided",
});
