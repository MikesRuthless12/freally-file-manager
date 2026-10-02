// "Report this" (owner, 2026-10-01) — the page's half, against a mocked
// backend. Which failures are faults is the backend's decision
// (`src-tauri/src/report.rs`, its own tests); this pins what the page does
// with the answer: a Report button only where there is a report id, an
// error toast that asks for one by its exact words, a toast that offers
// a report staying until it is dismissed, and the crash banner.

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { flushSync, mount, unmount } from "svelte";
import { get } from "svelte/store";

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke }));

import CrashBanner from "../../src/lib/components/CrashBanner.svelte";
import ReportButton from "../../src/lib/components/ReportButton.svelte";
import { reportFind } from "../../src/lib/ipc";
import { dismissToast, pushToast, toasts } from "../../src/lib/stores";

/** Run the effects a mount scheduled (`onMount` does not run during
 *  `mount`), let the promise chains they started settle, and render. */
async function settle(): Promise<void> {
  flushSync();
  for (let i = 0; i < 20; i++) await Promise.resolve();
  flushSync();
}

/** The backend's answers, by command. */
function backend(answers: Record<string, (args: unknown) => unknown>): void {
  invoke.mockImplementation(async (command: string, args?: unknown) => {
    const answer = answers[command];
    if (!answer) return undefined;
    return answer(args);
  });
}

/** Every call of `command`, with its arguments. */
const calls = (command: string) =>
  invoke.mock.calls.filter(([name]) => name === command).map(([, args]) => args);

let target: HTMLElement;

beforeEach(() => {
  invoke.mockReset();
  target = document.createElement("div");
  document.body.appendChild(target);
});

afterEach(() => {
  for (const toast of get(toasts)) dismissToast(toast.id);
  target.remove();
  vi.useRealTimers();
});

describe("report_find", () => {
  it("is null for no answer — a build without a key, or a refusal", async () => {
    backend({ report_find: () => undefined });
    expect(await reportFind("x")).toBeNull();
    backend({ report_find: () => null });
    expect(await reportFind("x")).toBeNull();
    backend({ report_find: () => 4 });
    expect(await reportFind("x")).toBe(4);
    expect(calls("report_find").at(-1)).toEqual({ message: "x" });
  });
});

describe("an error toast", () => {
  it("asks for a report by its exact words, offers it, and then stays", async () => {
    vi.useFakeTimers();
    backend({ report_find: (args) => ((args as { message: string }).message === "db locked" ? 9 : null) });

    const id = pushToast("error", "db locked");
    await settle();
    expect(calls("report_find")).toEqual([{ message: "db locked" }]);
    expect(get(toasts).find((t) => t.id === id)?.report).toBe(9);

    vi.advanceTimersByTime(10_000);
    expect(get(toasts).some((t) => t.id === id)).toBe(true);
  });

  it("without a fault behind it, is an ordinary toast that times out", async () => {
    vi.useFakeTimers();
    backend({ report_find: () => null });

    const id = pushToast("error", "There is not enough space on the disk.");
    await settle();
    expect(get(toasts).find((t) => t.id === id)?.report).toBeUndefined();

    vi.advanceTimersByTime(4_001);
    expect(get(toasts).some((t) => t.id === id)).toBe(false);
  });

  it("takes the backend's answer when it already gave one, and asks nothing", async () => {
    vi.useFakeTimers();
    backend({});

    const kept = pushToast("error", "verify mismatch", 4000, 12);
    const ordinary = pushToast("error", "disk full", 4000, null);
    await settle();
    expect(calls("report_find")).toEqual([]);
    expect(get(toasts).find((t) => t.id === kept)?.report).toBe(12);
    expect(get(toasts).find((t) => t.id === ordinary)?.report).toBeUndefined();

    vi.advanceTimersByTime(4_001);
    expect(get(toasts).map((t) => t.id)).toEqual([kept]);
  });

  it("is never asked about when it is not an error", async () => {
    backend({ report_find: () => 1 });
    pushToast("info", "toast-job-done");
    pushToast("success", "toast-job-done");
    await settle();
    expect(calls("report_find")).toEqual([]);
  });

  it("whose question went unanswered stays an ordinary toast", async () => {
    backend({
      report_find: () => {
        throw new Error("no backend");
      },
    });
    const id = pushToast("error", "anything");
    await settle();
    expect(get(toasts).find((t) => t.id === id)?.report).toBeUndefined();
  });
});

describe("ReportButton", () => {
  it("offers nothing beside an ordinary error: no id, no button", () => {
    for (const report of [undefined, null]) {
      const button = mount(ReportButton, { target, props: { report, onUnavailable: () => {} } });
      flushSync();
      expect(target.querySelector("button")).toBeNull();
      unmount(button);
    }
  });

  it("opens the fault the backend kept under the id it gave", async () => {
    backend({ report_open: () => undefined });
    let unavailable = false;
    const button = mount(ReportButton, {
      target,
      props: { report: 5, onUnavailable: () => (unavailable = true) },
    });
    flushSync();
    target.querySelector<HTMLButtonElement>('[data-testid="report"]')!.click();
    await settle();
    expect(calls("report_open")).toEqual([{ report: 5 }]);
    expect(unavailable).toBe(false);
    unmount(button);
  });

  it("says so when the report page could not be opened", async () => {
    backend({
      report_open: () => {
        throw "report-unavailable";
      },
    });
    let unavailable = false;
    const button = mount(ReportButton, {
      target,
      props: { report: 5, onUnavailable: () => (unavailable = true) },
    });
    flushSync();
    target.querySelector("button")!.click();
    await settle();
    expect(unavailable).toBe(true);
    unmount(button);
  });
});

describe("the crash kept from the last run", () => {
  const crash = {
    message: "the len is 3 but the index is 7",
    location: "crates/freally-core/src/engine.rs:212:17",
    time: 1_759_300_000,
  };

  it("is not offered by a build that cannot report", async () => {
    backend({ report_pending: () => null });
    const banner = mount(CrashBanner, { target });
    await settle();
    expect(calls("report_pending")).toHaveLength(1);
    expect(target.querySelector('[data-testid="crash-banner"]')).toBeNull();
    unmount(banner);
  });

  it("is offered, and Report sends it (`report_crash` with send)", async () => {
    backend({ report_pending: () => crash, report_crash: () => undefined });
    const banner = mount(CrashBanner, { target });
    await settle();
    const shown = target.querySelector('[data-testid="crash-banner"]');
    expect(shown?.getAttribute("role")).toBe("alert");
    target.querySelector<HTMLButtonElement>('[data-testid="crash-report"]')!.click();
    await settle();
    expect(calls("report_crash")).toEqual([{ send: true }]);
    expect(target.querySelector('[data-testid="crash-banner"]')).toBeNull();
    unmount(banner);
  });

  it("is dismissed without a report (`report_crash` without send)", async () => {
    backend({ report_pending: () => crash, report_crash: () => undefined });
    const banner = mount(CrashBanner, { target });
    await settle();
    target.querySelector<HTMLButtonElement>('[data-testid="crash-dismiss"]')!.click();
    flushSync();
    expect(target.querySelector('[data-testid="crash-banner"]')).toBeNull();
    await settle();
    expect(calls("report_crash")).toEqual([{ send: false }]);
    unmount(banner);
  });

  it("stays, saying so, when the report page could not be opened", async () => {
    backend({
      report_pending: () => crash,
      report_crash: () => {
        throw "report-unavailable";
      },
    });
    const banner = mount(CrashBanner, { target });
    await settle();
    target.querySelector<HTMLButtonElement>('[data-testid="crash-report"]')!.click();
    await settle();
    const shown = target.querySelector('[data-testid="crash-banner"]');
    expect(shown).not.toBeNull();
    // i18n is not loaded here: the key itself is what `t()` falls back to
    expect(shown!.textContent).toContain("report-unavailable");
    expect(target.querySelector('[data-testid="crash-dismiss"]')).not.toBeNull();
    unmount(banner);
  });
});
