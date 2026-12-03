import { readFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

import { Newest } from "../../src/lib/newest";

/**
 * Gemini's review, B-108: six components asked the backend again before an
 * earlier ask had answered, and whichever answered last was shown, even
 * when it was the older; two let a second click start a second UAC prompt;
 * one added a picked folder to whatever group had moved into its place.
 */
describe("only the newest answer is shown", () => {
  it("an older ask's answer is not the newest", () => {
    const newest = new Newest();
    const first = newest.ask();
    const second = newest.ask();
    expect(newest.isNewest(first)).toBe(false);
    expect(newest.isNewest(second)).toBe(true);
  });
});

describe("the components ask through it", () => {
  const dir = join(__dirname, "..", "..", "src", "lib", "components");
  const read = (rel: string) => readFileSync(join(dir, rel), "utf8");

  it("the history drawer: its search waits for the typing to stop, and its rows and items are the newest", () => {
    const src = read("HistoryDrawer.svelte");
    expect(src).toMatch(/const ticket = searches\.ask\(\);[\s\S]*?if \(!searches\.isNewest\(ticket\)\) return;/);
    expect(src).toMatch(/const ticket = itemAsks\.ask\(\);[\s\S]*?if \(itemAsks\.isNewest\(ticket\)\) items = /);
    expect(src).toMatch(
      /const wait = text === searchedText \? 0 : TYPING_WAIT_MS;[\s\S]*?setTimeout\(\(\) => void refresh\(\), wait\)/,
    );
  });

  it("a past job's files: a stale ask neither clears them nor ends the loading", () => {
    const src = read("window/HistoryFiles.svelte");
    expect(src).toMatch(/const ticket = asks\.ask\(\);/);
    expect(src).not.toMatch(/\.finally\(\(\) => \(loading = false\)\)/);
  });

  it("the hash inspector: new seeds are hashed even while it hashes, and an older report is dropped", () => {
    const src = read("HashInspectorModal.svelte");
    expect(src).not.toMatch(/if \(list\.length === 0 \|\| busy\) return;/);
    expect(src).toMatch(/if \(!runs\.isNewest\(ticket\)\) return;/);
  });

  it("the merge compare: the newest blend, and each wave its own inks", () => {
    const src = read("MergeCompare.svelte");
    expect(src).toMatch(/const ticket = blends\.ask\(\);/);
    expect(src).toMatch(/if \(blends\.isNewest\(ticket\)\) blended = url/);
    expect(src).not.toMatch(/const inks = nextInkPrefix\(\);/);
  });

  it("the error prompts ask for elevation once", () => {
    for (const rel of ["ErrorModal.svelte", "ErrorPromptDrawer.svelte"]) {
      const src = read(rel);
      const elevated = src.slice(src.indexOf("async function elevated("));
      expect(elevated, rel).toMatch(/if \(!head \|\| busy\) return;\s*busy = true;/);
    }
  });

  it("the affinity panel finds its group again after the picker", () => {
    const src = read("QueueAffinityPanel.svelte");
    expect(src).toMatch(/const group = groups\[index\];[\s\S]*?const at = groups\.indexOf\(group\);/);
  });
});
