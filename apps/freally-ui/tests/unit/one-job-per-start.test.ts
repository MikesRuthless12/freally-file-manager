import { readFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

const lib = join(__dirname, "..", "..", "src", "lib");
const read = (...parts: string[]) => readFileSync(join(lib, ...parts), "utf8");

/**
 * Owner, 2026-12-02: one paste of many items is one job, and so is the
 * window's own Add files, Add folders, a drop and the staging dialog's
 * Start: each hands its whole list in one start, never one start per item.
 */
describe("one start, one job", () => {
  it("starts the whole list at once from every place the window starts jobs", () => {
    expect(read("components", "DropStagingDialog.svelte")).toContain(
      "await startCopy(finalPaths, destination, { collision });",
    );
    expect(read("components", "window", "JobPane.svelte")).toContain(
      "startMove(files, $newTarget, $jobOptions) : startCopy(files, $newTarget, $jobOptions)",
    );
    // A paste Freally copies: the whole list in one start, its panel on the
    // copy chain after (roadmap 17.5aj).
    expect(read("stores.ts")).toContain(
      'dto.verb === "move" ? await startMove(dto.paths, destination) : await startCopy(dto.paths, destination)',
    );
    const all = [
      read("components", "DropStagingDialog.svelte"),
      read("components", "window", "JobPane.svelte"),
      read("components", "PasteChooserModal.svelte"),
      read("stores.ts"),
    ].join("\n");
    expect(all).not.toMatch(/for \([^)]*\)\s*\{?\s*(await\s+)?start(Copy|Move)\(/);
    expect(all).not.toMatch(/\.(map|forEach)\(\([^)]*\)\s*=>\s*start(Copy|Move)\(/);
  });
});
