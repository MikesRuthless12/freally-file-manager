import { readFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

/**
 * Gemini's review, O-26: the phone's dashboard asked the desktop for its
 * jobs, history and totals every 5 s for good, with the app in the
 * background too, draining the battery, and on a slow link a new wave
 * started before the last had answered. It polls only while it is seen
 * (once at once when it comes back), and never two waves at a time.
 * (The phone app has no unit suite of its own; its page is read here.)
 */
describe("the phone's dashboard", () => {
  const page = readFileSync(
    join(__dirname, "..", "..", "..", "freally-mobile", "src", "views", "Dashboard.svelte"),
    "utf8",
  );

  it("stops polling while the app is in the background", () => {
    expect(page).toContain('addEventListener("visibilitychange", onVisibility)');
    expect(page).toContain('removeEventListener("visibilitychange", onVisibility)');
    expect(page).toMatch(/if \(document\.hidden\) \{\s*stopPolling\(\);/);
  });

  it("never starts a second refresh while one is running", () => {
    const refresh = page.slice(page.indexOf("async function refresh()"));
    expect(refresh).toMatch(/^async function refresh\(\) \{\s*if \(refreshing\) return;/);
    expect(refresh).toContain("refreshing = false;");
  });
});
