/**
 * When this file's tests ran, written down for the leg (found 2026-12-07):
 * the tests that run the release app outside portable mode can start the
 * copy handler's loader (`--copy-handler`), and the leg stops it after. A
 * loader the owner's own Explorer starts while other tests run is his, so
 * the leg stops only one started while a test of a file that calls this ran
 * (`scripts/lib/owner-registry.mjs`, `loadersToStop`).
 */

import { appendFileSync } from "node:fs";
import { join } from "node:path";

import { LOADER_WINDOWS } from "../../scripts/lib/owner-registry.mjs";
import { ENV, test } from "./fixtures";

/** Write down each of this file's tests' run times, with two seconds after. */
export function recordLoaderWindows(): void {
  let began = 0;
  test.beforeEach(() => {
    began = Date.now();
  });
  test.afterEach(() => {
    appendFileSync(join(ENV.home || ".", "..", LOADER_WINDOWS), `${JSON.stringify([began, Date.now() + 2_000])}\n`);
  });
}
