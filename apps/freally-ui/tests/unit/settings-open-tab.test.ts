import { readFileSync } from "node:fs";
import { join } from "node:path";

import { get } from "svelte/store";
import { describe, expect, it } from "vitest";

import { closeSettings, openSettings, settingsOpen, settingsTabRequest } from "../../src/lib/stores";

/**
 * Found by the app leg (2026-11-17, `@job.menu`): the header's bandwidth
 * badge says "Bandwidth limit active — click to open Settings → Network",
 * and opened Settings on whichever tab was open last. Settings can now be
 * opened on a named tab, and the badge names Network.
 */
describe("opening Settings on a tab", () => {
  it("names the tab to open on, and opening plainly names none", () => {
    openSettings("network");
    expect(get(settingsOpen)).toBe(true);
    expect(get(settingsTabRequest)).toBe("network");
    closeSettings();
    openSettings();
    expect(get(settingsTabRequest)).toBeNull();
    closeSettings();
  });

  it("the bandwidth badge asks for Network, and the dialog follows the request", () => {
    const ui = join(__dirname, "..", "..", "src", "lib", "components");
    const header = readFileSync(join(ui, "Header.svelte"), "utf8");
    expect(header).toMatch(/openSettings\("network"\)/);
    // The power badge says "Open Settings → Power": the same.
    expect(header).toMatch(/openSettings\("power"\)/);
    expect(header).not.toMatch(/openSettings\(\)/);
    // The phone onboarding's "I have the app, pair now" opens on Mobile, where pairing is.
    expect(readFileSync(join(ui, "..", "..", "App.svelte"), "utf8")).toMatch(/onOpenSettings=\{\(\) => openSettings\("mobile"\)\}/);
    // A click handler never hands its event in as the tab.
    expect(readFileSync(join(ui, "Footer.svelte"), "utf8")).not.toMatch(/onclick=\{openSettings\}/);
    expect(readFileSync(join(ui, "SettingsModal.svelte"), "utf8")).toMatch(/\$settingsTabRequest/);
  });
});
