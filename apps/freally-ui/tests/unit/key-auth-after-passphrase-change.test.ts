import { flushSync, mount, tick, unmount } from "svelte";
import { describe, expect, it, vi } from "vitest";

/**
 * Found 2026-12-05 by the app leg (@library.keys): in the repository wizard a
 * person types the existing password, changes the passphrase, then revokes a
 * key, and the revoke failed with "incorrect repository passphrase". The
 * passphrase change cleared its own fields but left the old passphrase in
 * "Existing password", which every key action sends (S-34). A passphrase that
 * no longer opens the repository is never sent again.
 */

const calls: Array<{ cmd: string; args: unknown }> = [];
vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(async (cmd: string, args: unknown) => {
    calls.push({ cmd, args });
    if (cmd === "repository_list_keys")
      return [
        { label: "leg", kind: "password" },
        { label: "recovery-1", kind: "recovery" },
      ];
    return null;
  }),
}));
vi.mock("@tauri-apps/api/event", () => ({ listen: vi.fn(async () => () => {}) }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: vi.fn(async () => null) }));
vi.mock("../../src/lib/ask", () => ({ askConfirm: vi.fn(async () => true) }));

const { openRepositoryWizard, closeRepositoryWizard } = await import("../../src/lib/stores");
const { t } = await import("../../src/lib/i18n");
const { default: RepositoryWizard } = await import("../../src/lib/components/RepositoryWizard.svelte");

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

const inputUnder = (label: string) =>
  [...document.querySelectorAll<HTMLLabelElement>("label")]
    .find((l) => l.textContent?.trim().startsWith(label))!
    .querySelector("input")!;
const buttons = (label: string) =>
  [...document.querySelectorAll<HTMLButtonElement>("button")].filter((b) => b.textContent?.trim() === label);
function type(input: HTMLInputElement, value: string): void {
  input.value = value;
  input.dispatchEvent(new Event("input", { bubbles: true }));
}
const settle = async () => {
  for (let i = 0; i < 5; i++) {
    await tick();
    await Promise.resolve();
  }
  flushSync();
};

describe("the repository wizard's key actions", () => {
  it("after a passphrase change, a revoke sends the new passphrase, never the old", async () => {
    const app = mount(RepositoryWizard, { target: document.body });
    openRepositoryWizard();
    flushSync();
    document.querySelectorAll<HTMLButtonElement>("button.link").forEach((b) => b.click());
    await settle();

    type(inputUnder(t("repo-key-auth")), "pw-one");
    type(inputUnder(t("repo-password-old")), "pw-one");
    type(inputUnder(t("repo-password-new")), "pw-two");
    flushSync();
    buttons(t("repo-action-change-pass")).find((b) => !b.classList.contains("link"))!.click();
    await settle();

    const revoke = [...document.querySelectorAll<HTMLLIElement>(".key-slots li")]
      .find((li) => li.textContent?.includes("recovery-1"))!
      .querySelector("button")!;
    revoke.click();
    await settle();

    const removal = calls.find((c) => c.cmd === "repository_remove_key");
    expect(removal?.args).toEqual({ label: "recovery-1", auth: "pw-two" });

    closeRepositoryWizard();
    flushSync();
    unmount(app);
  });
});
