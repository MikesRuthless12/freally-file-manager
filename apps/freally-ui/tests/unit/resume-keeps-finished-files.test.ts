import { readFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

/**
 * Owner, 2026-12-02: a job started with no clash rule now asks before
 * replacing (it used to skip). Resuming after a crash relied on that
 * skip: the files finished before the crash are left as they are, and
 * only those the crash left half-made are copied again (resumeSinceMs).
 * It names its rule now, so a resume never asks about every finished file.
 */
describe("resuming after a crash", () => {
  it("skips the files already finished, by name", () => {
    const modal = readFileSync(
      join(__dirname, "..", "..", "src", "lib", "components", "ResumePromptModal.svelte"),
      "utf8",
    );
    expect(modal).toMatch(/options: \{ resumeSinceMs: row\.startedAtMs, collision: "skip" \}/);
  });
});
