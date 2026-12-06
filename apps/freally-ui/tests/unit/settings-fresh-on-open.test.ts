import { readFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

/**
 * Found by the app leg (2026-12-05, `@settings.forensic`): Settings reopened,
 * "Sign every new job" unticked, OK, and the setting was still on. The dialog
 * stays mounted while closed and kept its last copy of the settings, so it
 * showed that copy at once on the next opening; its fresh read (one per
 * opening) landed a moment later and put the switch back, and OK, finding
 * nothing changed, saved nothing. A person quick enough loses a change the
 * same way.
 *
 * The copy goes when the dialog closes: the next opening shows "Loading"
 * until its read lands, and nothing can be changed on a stale copy.
 */
describe("Settings opens on what is saved now", () => {
  const src = readFileSync(join(__dirname, "..", "..", "src", "lib", "components", "SettingsModal.svelte"), "utf8");

  it("forgets its copy of the settings when it closes", () => {
    const onClose = src.match(/if \(!\$settingsOpen\) \{([^}]*)\}/);
    expect(onClose, "an effect that runs when Settings closes").not.toBeNull();
    expect(onClose![1]).toContain("settings = null");
    expect(onClose![1]).toContain("saved = null");
  });

  it("shows nothing to change until its read has landed", () => {
    expect(src).toMatch(/\{#if settings === null\}\s*<p class="loading">/);
    // The read for each opening sets the copy and what is saved together.
    expect(src).toMatch(/settings = s;\s*saved = snap\(s\);/);
  });
});
