import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

const app = readFileSync(
  join(
    dirname(fileURLToPath(import.meta.url)),
    "..",
    "..",
    "src",
    "App.svelte",
  ),
  "utf8",
);
const markup = app.slice(app.indexOf("</script>"));

/** Where the block opened at `open` ends: its own `{/if}`, nested ifs counted. */
function blockEnd(text: string, open: number): number {
  const tag = /\{#if\b|\{\/if\}/g;
  tag.lastIndex = open;
  let depth = 0;
  for (let m = tag.exec(text); m; m = tag.exec(text)) {
    depth += m[0] === "{/if}" ? -1 : 1;
    if (depth === 0) return m.index;
  }
  return -1;
}

describe("the compact view keeps the prompts", () => {
  // B-67 (Gemini, 2026-12-01): the compact view replaced the whole main
  // view, prompts included. A collision or an error raised in it had no
  // prompt to answer it, so the paused copy waited for good, and the
  // footer's When done never fired.
  it("mounts every prompt, dialog and the When done watcher in both views", () => {
    const open = markup.indexOf("{#if $compactView}");
    expect(open, "the compact and full views are one block").toBeGreaterThan(
      -1,
    );
    const end = blockEnd(markup, open);
    expect(end).toBeGreaterThan(open);
    const shared = markup.slice(end);
    for (const piece of [
      "<WhenDoneWatcher />",
      "<DropStagingDialog",
      "<ErrorPromptDrawer />",
      "<ErrorModal />",
      "<ConflictBatchModal />",
      "<ResumePromptModal",
      "<SettingsModal />",
      "<Toast />",
    ]) {
      expect(shared, piece).toContain(piece);
    }
  });

  it("leaves When done to the watcher, not the footer", () => {
    const footer = readFileSync(
      join(
        dirname(fileURLToPath(import.meta.url)),
        "..",
        "..",
        "src",
        "lib",
        "components",
        "Footer.svelte",
      ),
      "utf8",
    );
    expect(footer).not.toMatch(/postCompletionAction\(/);
  });
});
