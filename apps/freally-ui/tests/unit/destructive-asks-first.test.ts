import { readFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

/**
 * Gemini's review, S-68 (2026-12-01): these actions cannot be undone, and
 * each ran on a single click. Each now asks first, through askConfirm
 * (which waits for the answer: see ask.test.ts), before the call that
 * does it.
 */

const UI = join(__dirname, "..", "..", "src", "lib", "components");

const CASES: [file: string, handler: string, does: string][] = [
  ["LibraryDrawer.svelte", "forget", "repositoryForget("],
  ["LibraryDrawer.svelte", "doPrune", "repositoryPrunePolicy("],
  ["RepositoryWizard.svelte", "removeKey", "repositoryRemoveKey("],
  ["RemotesTab.svelte", "onRemove", "removeBackend("],
  ["BackupSourcesView.svelte", "removeSource", "sourcesRemove("],
  ["SchedulerPanel.svelte", "remove", "scheduleRemove("],
  ["SettingsModal.svelte", "onDeleteProfile", "deleteProfile("],
  ["ResumePromptModal.svelte", "confirmDiscard", "discard("],
  ["ResumePromptModal.svelte", "discardAll", '"discard_all_resumes"'],
];

/** The handler's text, from its name to its closing brace at script indent. */
function handlerBody(src: string, handler: string): string {
  const start = src.indexOf(`async function ${handler}(`);
  expect(start, `${handler} is defined`).toBeGreaterThan(-1);
  return src.slice(start, src.indexOf("\n  }\n", start));
}

describe("an action that cannot be undone asks first", () => {
  it.each(CASES)("%s: %s asks before %s", (file, handler, does) => {
    const body = handlerBody(readFileSync(join(UI, file), "utf8"), handler);
    const asks = body.indexOf("await askConfirm(");
    expect(asks, `${handler} asks`).toBeGreaterThan(-1);
    expect(body.indexOf(does, asks), `${handler} acts only after asking`).toBeGreaterThan(asks);
  });

  it("Don't resume goes through the asking handler (discard itself stays quiet for the automatic path)", () => {
    const src = readFileSync(join(UI, "ResumePromptModal.svelte"), "utf8");
    // Through orToast since B-114, so a failure is shown.
    expect(src).toMatch(/onclick=\{\(\) => (void |orToast\()confirmDiscard\(row\)\)?\}/);
    expect(src).not.toMatch(/onclick=\{\(\) => (void |orToast\()discard\(row\)/);
  });
});
