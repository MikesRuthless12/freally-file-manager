import { describe, expect, it, vi } from "vitest";

/**
 * The prune commands used the clock the page sent, so a page with a wrong
 * clock, or a forged call carrying a far-future time, made every unpinned
 * snapshot look old enough to remove (Gemini's review, S-65). The engine
 * reads its own clock now, and the page sends none.
 *
 * `toStrictEqual`, not `toHaveBeenCalledWith`: the latter ignores a
 * property that is present but undefined.
 */

const invoke = vi.hoisted(() => vi.fn(async () => [] as unknown));
vi.mock("@tauri-apps/api/core", () => ({ invoke }));

const ipc = await import("../../src/lib/ipc");

describe("the prune commands send no clock", () => {
  it("the keep-last / keep-within prune", async () => {
    await ipc.repositoryPrunePolicy(3, null);
    expect(invoke.mock.lastCall).toStrictEqual([
      "repository_prune_policy",
      { keepLast: 3, keepWithinMs: null },
    ]);
  });

  it("a source's prune and its preview", async () => {
    await ipc.repositoryPrunePreview("s1");
    expect(invoke.mock.lastCall).toStrictEqual(["repository_prune_preview", { id: "s1" }]);
    await ipc.repositoryPrune("s1");
    expect(invoke.mock.lastCall).toStrictEqual(["repository_prune", { id: "s1" }]);
  });
});
