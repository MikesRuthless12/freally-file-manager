import { readFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

import { changedGroups, dirtyTabs, TAB_GROUPS, withDefaults, withGroup } from "../../src/lib/settings-draft";
import type { SettingsDto } from "../../src/lib/types";

/**
 * Settings: Restore Defaults, OK, Apply, Cancel (the owner, 2026-11-17:
 * "there should be an "OK", "Apply" and "Cancel" button for the settings
 * just like Sourcerer, so it doesn't apply any settings unless you actually
 * mean to change them"). The dialog edits a draft; what is saved changes
 * only on Apply, OK, or an action that saves its own part.
 */

const base = (): SettingsDto =>
  ({
    general: { theme: "auto", minimizeToTray: false, language: "" },
    dnd: { enabled: false },
    transfer: { verify: "off", bufferSizeBytes: 1048576 },
    crypt: { enabled: false },
    server: { http: false, bindAddr: "127.0.0.1:8080", webhooks: [] },
    audit: { enabled: false, filePath: "" },
    advanced: { errorPolicy: { kind: "ask" } },
    mount: { mountOnLaunch: false },
  }) as unknown as SettingsDto;

describe("the Settings draft", () => {
  it("is clean when it matches what is saved, and names each group that differs", () => {
    const saved = base();
    const draft = base();
    expect([...changedGroups(draft, saved)]).toEqual([]);
    (draft.general as { theme: string }).theme = "dark";
    (draft.server as { http: boolean }).http = true;
    expect([...changedGroups(draft, saved)].sort()).toEqual(["general", "server"]);
  });

  it("marks the tab that owns a changed group, and only that tab", () => {
    const saved = base();
    const draft = base();
    (draft.audit as { enabled: boolean }).enabled = true;
    expect([...dirtyTabs(draft, saved)]).toEqual(["advanced"]);
  });

  it("Restore Defaults fills only the open tab's groups, as unsaved changes", () => {
    const defaults = base();
    const draft = base();
    (draft.general as { theme: string }).theme = "dark";
    (draft.transfer as { verify: string }).verify = "blake3";
    const restored = withDefaults(draft, defaults, "general");
    expect((restored.general as { theme: string }).theme).toBe("auto");
    expect((restored.transfer as { verify: string }).verify, "another tab's change is kept").toBe("blake3");
    expect((draft.general as { theme: string }).theme, "the draft itself is not mutated").toBe("dark");
    expect(withDefaults(draft, defaults, "favorites"), "a tab of lists and actions has no defaults to restore").toEqual(draft);
  });

  it("an action saves only its own group: what is saved, plus that one group from the draft", () => {
    const saved = base();
    const draft = base();
    (draft.server as { http: boolean }).http = true;
    (draft.general as { theme: string }).theme = "dark";
    const next = withGroup(saved, draft, "server");
    expect((next.server as { http: boolean }).http).toBe(true);
    expect((next.general as { theme: string }).theme, "the theme waits for Apply").toBe("auto");
  });

  it("the Secure delete tab is gone, and its safety settings live in Transfer (the owner's word, 2026-11-18)", () => {
    expect(TAB_GROUPS["secure-delete"]).toBeUndefined();
    expect(TAB_GROUPS.transfer).toContain("safety");
  });

  it("every tab with settings of its own is mapped", () => {
    expect(Object.keys(TAB_GROUPS).sort()).toEqual(
      ["accessibility", "advanced", "general", "filters", "mobile", "network", "power", "provenance", "server", "shell", "transfer", "updater"].sort(),
    );
  });

  // B-69 (Gemini, 2026-12-01): the Transfer tab edits the long-path setting
  // and the Provenance tab its own group, but neither group was mapped: a
  // change there got no dot, and Restore Defaults left it as it was.
  it("marks and restores the long-path setting on Transfer, and Provenance's own", () => {
    const saved = {
      ...base(),
      safety: {},
      pathTranslation: { longPathStrategy: "win32-long-path" },
      provenance: { enabled: false },
    } as unknown as SettingsDto;
    const longPaths = { ...saved, pathTranslation: { longPathStrategy: "reject" } } as unknown as SettingsDto;
    expect([...dirtyTabs(longPaths, saved)]).toEqual(["transfer"]);
    expect(withDefaults(longPaths, saved, "transfer").pathTranslation).toEqual(saved.pathTranslation);
    const provenance = { ...saved, provenance: { enabled: true } } as unknown as SettingsDto;
    expect([...dirtyTabs(provenance, saved)]).toEqual(["provenance"]);
    expect(withDefaults(provenance, saved, "provenance").provenance).toEqual(saved.provenance);
  });
});

describe("the Settings dialog", () => {
  const source = readFileSync(join(__dirname, "..", "..", "src", "lib", "components", "SettingsModal.svelte"), "utf8");

  it("has Restore Defaults, OK, Cancel and Apply at its foot", () => {
    for (const key of ["settings-restore-defaults", "settings-ok", "action-cancel", "settings-apply"])
      expect(source, key).toContain(`t("${key}")`);
  });

  it("saves nothing when a control changes: no control writes the settings on its own", () => {
    expect(source).not.toMatch(/onchange=\{pushSettings\}/);
  });

  // B-69: the browser's own prompt() is no part of the dialog (macOS's web
  // view shows none, so Import did nothing there, and a native box shows
  // the system's arrow). Import names the profile from the name field.
  it("asks nothing through the browser's own prompt", () => {
    expect(source).not.toMatch(/(?<![\w.])prompt\(/);
    expect(source).not.toMatch(/window\.prompt/);
  });

  it("closing (Escape, the close button, a click outside) is Cancel", () => {
    expect(source).toMatch(/use:escapeToClose=\{cancel\}/);
    expect(source).not.toMatch(/onclick=\{closeSettings\}/);
  });
});
