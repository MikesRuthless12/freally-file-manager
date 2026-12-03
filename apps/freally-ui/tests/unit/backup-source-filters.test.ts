import { readFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it, vi } from "vitest";

/**
 * A backup source's include filter and its skip-hidden switch were saved by
 * an add but never sent back to the window, and an edit couldn't change
 * them (Gemini's review, B-85). The edit sends both.
 */

const invoke = vi.hoisted(() => vi.fn(async () => ({}) as unknown));
vi.mock("@tauri-apps/api/core", () => ({ invoke }));

const ipc = await import("../../src/lib/ipc");

describe("a backup source's filters", () => {
  it("an edit sends what the source keeps and whether it skips hidden files", async () => {
    await ipc.sourcesUpdate("s1", "Photos", "C:/Photos", ["*.tmp"], ["*.jpg"], true);
    expect(invoke.mock.lastCall).toStrictEqual([
      "sources_update",
      {
        id: "s1",
        label: "Photos",
        path: "C:/Photos",
        excludeGlobs: ["*.tmp"],
        includeGlobs: ["*.jpg"],
        skipHidden: true,
      },
    ]);
  });

  it("the edit form offers both and saves them", () => {
    const view = readFileSync(
      join(__dirname, "..", "..", "src", "lib", "components", "BackupSourcesView.svelte"),
      "utf8",
    );
    expect(view).toContain("bind:value={editing.includes}");
    expect(view).toContain("bind:checked={editing.skipHidden}");
    expect(view).toMatch(/splitGlobs\(editing\.includes\),\s*editing\.skipHidden,/);
  });
});
