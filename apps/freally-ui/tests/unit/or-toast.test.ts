import { readFileSync } from "node:fs";
import { join } from "node:path";

import { get } from "svelte/store";
import { describe, expect, it } from "vitest";

import { orToast } from "../../src/lib/or-toast";
import { toasts } from "../../src/lib/stores";

/**
 * Buttons and menu items started an IPC call and dropped what it returned:
 * a failure was an unhandled rejection, and the person saw nothing
 * (Gemini's review, B-114).
 */
describe("a control's failure is shown", () => {
  it("as an error toast", async () => {
    orToast(Promise.reject(new Error("the queue is gone")));
    await new Promise((r) => setTimeout(r, 0));
    expect(get(toasts).some((t) => t.kind === "error" && String(t.message).includes("the queue is gone"))).toBe(true);
  });

  it("at every call Gemini named", () => {
    const ui = join(__dirname, "..", "..", "src");
    const read = (rel: string) => readFileSync(join(ui, rel), "utf8");
    const app = read("App.svelte");
    for (const call of ["pauseJob(job.id)", "resumeJob(job.id)", "cancelJob(job.id)", "removeJob(job.id)", "revealInFolder(job.src)", "revealInFolder(job.dst!)"]) {
      expect(app, call).toContain(`orToast(${call})`);
    }
    const header = read("lib/components/Header.svelte");
    for (const call of ["pauseAll()", "resumeAll()", "cancelAll()"]) {
      expect(header, call).toContain(`orToast(${call})`);
    }
    expect(read("lib/components/DetailsDrawer.svelte")).toContain("orToast(revealInFolder(job.dst!))");
    expect(read("lib/components/window/CompactView.svelte")).toContain("orToast(expand())");
    const resume = read("lib/components/ResumePromptModal.svelte");
    for (const call of ["resumeAll()", "discardAll()", "resume(row)", "confirmDiscard(row)"]) {
      expect(resume, call).toContain(`orToast(${call})`);
    }
    const scheduler = read("lib/components/SchedulerPanel.svelte");
    expect(scheduler).toContain("orToast(browseManifest())");
    expect(scheduler).toContain("orToast(browseDestination())");
    expect(read("lib/components/QueueAffinityPanel.svelte")).toContain("orToast(addPath(gi))");
  });
});
