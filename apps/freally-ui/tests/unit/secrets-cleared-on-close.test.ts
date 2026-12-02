import { readFileSync } from "node:fs";
import { join } from "node:path";

import { flushSync, mount, tick, unmount } from "svelte";
import { describe, expect, it, vi } from "vitest";

/**
 * Gemini's review, S-67 (2026-12-01): the Settings dialog and the
 * repository wizard stay mounted while closed, so a passphrase typed, a
 * recovery code shown or a shared secret made in one opening was still
 * there in the next. They are cleared when the dialog closes, and the
 * Pushover token is a password field.
 */

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(async (cmd: string) => (cmd === "repository_generate_recovery_key" ? "RECOVERY-CODE-1" : [])),
}));
vi.mock("@tauri-apps/api/event", () => ({ listen: vi.fn(async () => () => {}) }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: vi.fn(async () => null) }));

const { openRepositoryWizard, closeRepositoryWizard } = await import("../../src/lib/stores");
const { t } = await import("../../src/lib/i18n");
const { default: RepositoryWizard } = await import("../../src/lib/components/RepositoryWizard.svelte");

// jsdom has no Web Animations; the dialog's transitions need one that
// finishes at once.
Element.prototype.animate ??= function () {
  return {
    cancel() {},
    finish() {},
    currentTime: 0,
    playbackRate: 1,
    set onfinish(done: (() => void) | null) {
      if (done) queueMicrotask(done);
    },
    get onfinish() {
      return null;
    },
  } as unknown as Animation;
};

const passwords = () => [...document.querySelectorAll<HTMLInputElement>('input[type="password"]')];
const buttonNamed = (label: string) =>
  [...document.querySelectorAll<HTMLButtonElement>("button")].find((b) => b.textContent?.trim() === label);

function type(input: HTMLInputElement, value: string): void {
  input.value = value;
  input.dispatchEvent(new Event("input", { bubbles: true }));
}

describe("secrets go when a dialog closes", () => {
  it("the repository wizard forgets every passphrase and the recovery code", async () => {
    const app = mount(RepositoryWizard, { target: document.body });
    openRepositoryWizard();
    flushSync();
    // Show the change-passphrase and access-key panels.
    document.querySelectorAll<HTMLButtonElement>("button.link").forEach((b) => b.click());
    flushSync();
    expect(passwords().length).toBe(5);
    passwords().forEach((p) => type(p, "s3cret"));
    flushSync();
    buttonNamed(t("repo-action-recovery"))!.click();
    await tick();
    await tick();
    flushSync();
    expect(document.body.textContent).toContain("RECOVERY-CODE-1");

    closeRepositoryWizard();
    flushSync();
    openRepositoryWizard();
    flushSync();
    document.querySelectorAll<HTMLButtonElement>("button.link").forEach((b) => b.click());
    flushSync();
    // The panels start closed again, so the clicks above open all five.
    expect(passwords().length).toBe(5);
    expect(passwords().map((p) => p.value)).toStrictEqual(["", "", "", "", ""]);
    expect(document.body.textContent).not.toContain("RECOVERY-CODE-1");

    closeRepositoryWizard();
    flushSync();
    unmount(app);
  });

  it("Settings clears its shown secrets on close, and the Pushover token is hidden", () => {
    const src = readFileSync(
      join(__dirname, "..", "..", "src", "lib", "components", "SettingsModal.svelte"),
      "utf8",
    );
    expect(src).toMatch(/type="password"[^>]*bind:value=\{hook\.pushoverToken\}/);
    const onClose = src.match(/if \(!\$settingsOpen\) \{([^}]*)\}/);
    expect(onClose, "an effect that runs when Settings closes").not.toBeNull();
    for (const field of ["collabNewSecret = null", 'collabSecret = ""', "recoveryShown = false"]) {
      expect(onClose![1]).toContain(field);
    }
  });
});
