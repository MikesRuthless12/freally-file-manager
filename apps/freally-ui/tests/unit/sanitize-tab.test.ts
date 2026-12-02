import { flushSync, mount, tick, unmount } from "svelte";
import { afterEach, describe, expect, it, vi } from "vitest";

const { invoke } = vi.hoisted(() => ({
  invoke: vi.fn(async (cmd: string, args?: { device?: string }) => {
    if (cmd === "sanitize_list_devices") return [];
    if (cmd === "sanitize_capabilities_cmd") {
      return {
        model: args?.device === "/dev/a" ? "Disk A" : "Disk B",
        modes: ["nvme-sanitize-crypto"],
        bus: "nvme",
      };
    }
    return null;
  }),
}));
vi.mock("@tauri-apps/api/core", () => ({ invoke }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn(async () => () => {}),
}));

import SanitizeTab from "../../src/lib/components/SanitizeTab.svelte";

let mounted: ReturnType<typeof mount> | null = null;

afterEach(() => {
  if (mounted) unmount(mounted);
  mounted = null;
  document.body.replaceChildren();
});

async function settle(): Promise<void> {
  for (let i = 0; i < 5; i += 1) {
    await tick();
    await Promise.resolve();
  }
  flushSync();
}

function typeInto(input: HTMLInputElement, value: string): void {
  input.value = value;
  input.dispatchEvent(new Event("input", { bubbles: true }));
  flushSync();
}

/**
 * S-50 (Gemini, 2026-12-01): the confirmations, the typed model and the
 * probe belonged to the drive chosen when they were made. Choosing
 * another drive kept them, so an irreversible wipe stood ready against a
 * drive nobody had confirmed (two identical SSDs, say).
 */
describe("the drive wipe's confirmations", () => {
  it("start over when another drive is chosen", async () => {
    const target = document.createElement("div");
    document.body.append(target);
    mounted = mount(SanitizeTab, { target });
    await settle();

    const device =
      target.querySelector<HTMLInputElement>('input[type="text"]')!;
    typeInto(device, "/dev/a");
    target.querySelector<HTMLButtonElement>("button.secondary")!.click();
    await settle();

    const [first, second] = target.querySelectorAll<HTMLInputElement>(
      'input[type="checkbox"]',
    );
    first.click();
    second.click();
    const model =
      target.querySelectorAll<HTMLInputElement>('input[type="text"]')[1];
    typeInto(model, "Disk A");
    await settle();
    const run = target.querySelector<HTMLButtonElement>("button.danger")!;
    expect(run.disabled, "ready against the confirmed drive").toBe(false);

    typeInto(device, "/dev/b");
    await settle();

    expect(first.checked).toBe(false);
    expect(second.checked).toBe(false);
    expect(model.value).toBe("");
    expect(run.disabled).toBe(true);
  });
});
