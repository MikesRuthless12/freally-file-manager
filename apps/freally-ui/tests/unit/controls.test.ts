import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

import { BUTTON, frameRow, PRESS_DOWN, PRESS_UP, rowPosition } from "../../src/lib/components/controls/art";

/**
 * ⛔⛔ THE HARDWARE SET IN FILE MANAGER (roadmap 17.5c): the playbook's
 * rendered key and switch, synced into `public/ui/fader/` and drawn by
 * `src/styles/controls.css` and `controls/HardButton.svelte`, never a second
 * style. Held here: every layer the stylesheet asks for is a synced file in
 * both themes, the two themes' renders share their anchors, the toggles'
 * rule leaves the rendered switch to its art, and every on/off setting is the
 * switch.
 */

const UI = join(__dirname, "..", "..");
const read = (rel: string) => readFileSync(join(UI, rel), "utf8");
const hardware = (theme: string) => JSON.parse(read(`public/ui/fader/${theme}/hardware.json`));

describe("the hardware set's key and switch", () => {
  it("asks for layers the set has, in both themes", () => {
    const css = read("src/styles/controls.css");
    const asked = [...css.matchAll(/--hw-art-([\w-]+):\s*url\('\/ui\/fader\/(dark|light)\/([\w.-]+)'\)/g)];
    expect(asked.length).toBeGreaterThanOrEqual(10);
    for (const [, token, theme, file] of asked) {
      expect(file.replace(/\.webp$/, ""), `${token} names its own file`).toBe(token);
      expect(existsSync(join(UI, "public", "ui", "fader", theme, file)), `${theme}/${file}`).toBe(true);
    }
    for (const theme of ["dark", "light"])
      for (const token of ["button_atlas", "switch_knob", "switch_knob_shadow", "switch_track_off", "switch_track_on"])
        expect(asked.some(([, t, th]) => t === token && th === theme), `${theme} ${token}`).toBe(true);
  });

  it("reads one render on two grounds: the anchors match", () => {
    const dark = hardware("dark");
    const light = hardware("light");
    expect(light.button).toEqual(dark.button);
    expect(light.switch).toEqual(dark.switch);
    // the key's anchors in art.ts are the set's own
    expect(BUTTON).toEqual(dark.button);
  });

  it("plays the press down and back through the atlas's rows", () => {
    expect([...PRESS_DOWN, ...PRESS_UP].map(frameRow)).toEqual([2, 3, 4, 5, 6, 7]);
    expect(rowPosition(0)).toBe("0%");
    expect(rowPosition(BUTTON.frames.length - 1)).toBe("100%");
    expect(frameRow("nonsense"), "an unknown frame is rest").toBe(0);
  });

  it("leaves the rendered switch to its art: no checkbox rule of the toggles reaches it", () => {
    const toggles = read("src/styles/toggles.css");
    const checkboxRules = [...toggles.matchAll(/input\[type='checkbox'\][^,{]*/g)].map((m) => m[0]);
    expect(checkboxRules.length).toBeGreaterThan(5);
    for (const rule of checkboxRules) expect(rule, rule).toContain(":not(.hw-switch)");
    // …and the switch paints no colour of its own on :checked (the toggles' own test holds that).
    const css = read("src/styles/controls.css");
    const checked = [...css.matchAll(/\.hw-switch:checked[^{]*\{([^}]*)\}/g)].map((m) => m[1]);
    for (const body of checked) expect(body).not.toMatch(/(^|[\s;])(color|background|background-color|border-color):/);
  });

  it("draws every on/off setting as the switch", () => {
    for (const file of [
      "src/lib/components/SettingsModal.svelte",
      "src/lib/components/MobilePanel.svelte",
      "src/lib/components/ProvenanceTab.svelte",
      "src/lib/components/SchedulerPanel.svelte",
    ]) {
      const inputs = [...read(file).matchAll(/<input\b[^>]*?type="checkbox"[^>]*?\/?>/gs)].map((m) => m[0]);
      expect(inputs.length, file).toBeGreaterThan(0);
      for (const tag of inputs) {
        expect(tag, `${file}: ${tag.slice(0, 80)}`).toContain('class="hw-switch"');
        expect(tag, `${file}: ${tag.slice(0, 80)}`).toContain('role="switch"');
      }
    }
  });

  it("puts the command keys on the render: the header's and the Settings bar's", () => {
    const header = read("src/lib/components/Header.svelte");
    for (const handler of ["onAddFiles", "onAddFolders", "onImportList"])
      expect(header).toMatch(new RegExp(`<HardButton[^>]*onclick=\\{${handler}\\}`));
    const settings = read("src/lib/components/SettingsModal.svelte");
    for (const handler of ["restoreDefaults", "ok", "cancel", "apply"])
      expect(settings).toMatch(new RegExp(`<HardButton[^>]*onclick=\\{${handler}\\}`));
  });
});
