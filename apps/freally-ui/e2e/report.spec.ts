/**
 * "Report this" (owner, 2026-10-01) — the page's half.
 *
 * A failure that is the app's own (the backend kept it as a fault and
 * gave it a report id, `src-tauri/src/report.rs`) offers a **Report**
 * button where it is shown: the copy-error prompt, the job-failed toast,
 * and the toast of any command whose rejected words the backend kept
 * (`report_find`). An ordinary error — a full disk, a missing file, a
 * refused permission — offers nothing. Report asks the backend to open
 * the signed report page (`report_open`); the page here only ever holds
 * the id. The crash kept from the last run is offered once, by a banner
 * (`report_pending` / `report_crash`). The old opt-in reporter's
 * "Report a bug" settings pane (GitHub issue, Gmail, mail client) is gone.
 *
 * Which failures are faults is the backend's decision and is tested
 * there (`cargo test -p freally-ui report`); these specs mock its
 * answers.
 */

import type { Page } from "@playwright/test";

import { expect, test, type TauriFixture } from "./fixtures/test";
import { fullSettings } from "./fixtures/settings";

/** The main window is up (the EULA gate is absorbed by the fixture) and
 *  listening: `pending_resumes` is the last thing its boot asks for, after
 *  the event listeners and the Ctrl+Z handler are in place. */
async function boot(page: Page, tauri: TauriFixture): Promise<void> {
  await page.goto("/");
  await expect(page.getByText(/drop files or folders/i)).toBeVisible();
  await tauri.waitForCall("pending_resumes");
}

/** A copy-error prompt as the runner emits it. */
function prompt(report: number | null) {
  return {
    id: 7,
    jobId: 1,
    src: "/tmp/src/file.bin",
    dst: "/tmp/dst/file.bin",
    kind: report === null ? "disk-full" : "verify-failed",
    localizedKey: report === null ? "err-disk-full" : "err-verify-failed",
    message: report === null ? "There is not enough space on the disk." : "verify mismatch (blake3)",
    rawOsError: null,
    createdAtMs: Date.now(),
    report,
  };
}

test.describe("Report this", () => {
  test("the copier's own failure in the error prompt offers Report, which opens its id", async ({
    page,
    tauri,
  }) => {
    await boot(page, tauri);
    await tauri.handles({ resolve_error: () => undefined, report_open: () => undefined });

    await tauri.emit("error-raised", prompt(41));
    const modal = page.getByRole("alertdialog");
    await expect(modal).toBeVisible();
    await modal.getByTestId("error-report").click();

    const opened = await tauri.waitForCall("report_open");
    expect(opened.args).toEqual({ report: 41 });
  });

  test("an ordinary copy error — a full disk — offers no Report", async ({ page, tauri }) => {
    await boot(page, tauri);
    await tauri.handles({ resolve_error: () => undefined });

    await tauri.emit("error-raised", prompt(null));
    const modal = page.getByRole("alertdialog");
    await expect(modal).toBeVisible();
    await expect(modal.getByTestId("error-report")).toHaveCount(0);
  });

  test("a failed job the backend kept as a fault: its toast offers Report and stays", async ({
    page,
    tauri,
  }) => {
    await boot(page, tauri);
    await tauri.handles({ report_open: () => undefined });

    await tauri.emit("job-failed", {
      id: 1,
      message: "verify mismatch (blake3): src=ab dst=cd",
      report: 12,
    });
    const report = page.getByTestId("toast-report");
    await expect(report).toBeVisible();
    // ⛔ an ordinary toast leaves after four seconds; one that offers a
    // report waits for the person
    await page.waitForTimeout(4_500);
    await expect(report).toBeVisible();

    await report.click();
    const opened = await tauri.waitForCall("report_open");
    expect(opened.args).toEqual({ report: 12 });
    // the backend already decided: no second question about the words
    expect(await tauri.callsFor("report_find")).toHaveLength(0);
  });

  test("a failed job that is an ordinary failure offers no Report", async ({ page, tauri }) => {
    await boot(page, tauri);
    await tauri.emit("job-failed", {
      id: 1,
      message: "There is not enough space on the disk. (os error 112)",
      report: null,
    });
    await expect(page.getByText(/not enough space/i)).toBeVisible();
    await expect(page.getByTestId("toast-report")).toHaveCount(0);
  });

  test("a command whose rejected words the backend kept offers Report; others do not", async ({
    page,
    tauri,
  }) => {
    await boot(page, tauri);
    await tauri.handles({
      undo_last_candidate: () => Promise.reject("database disk image is malformed"),
      report_find: (args) =>
        (args as { message?: string } | undefined)?.message === "database disk image is malformed"
          ? 21
          : null,
      report_open: () => undefined,
    });

    // Ctrl+Z asks for the newest undoable job; the rejection is toasted.
    await page.keyboard.press("Control+z");
    const report = page.getByTestId("toast-report");
    await expect(report).toBeVisible();
    const asked = await tauri.waitForCall("report_find");
    expect(asked.args).toEqual({ message: "database disk image is malformed" });

    await report.click();
    const opened = await tauri.waitForCall("report_open");
    expect(opened.args).toEqual({ report: 21 });

    // Dismissed by a click on its words.
    await page.getByText("database disk image is malformed").click();
    await expect(page.getByTestId("toast-report")).toHaveCount(0);

    // An error the backend did not keep: the toast says it, nothing more.
    await tauri.handles({
      undo_last_candidate: () => Promise.reject("the undo journal is busy"),
    });
    await page.keyboard.press("Control+z");
    await expect(page.getByText("the undo journal is busy")).toBeVisible();
    await expect.poll(async () => (await tauri.callsFor("report_find")).length).toBe(2);
    await expect(page.getByTestId("toast-report")).toHaveCount(0);
  });

  test("a report page that could not be opened says so", async ({ page, tauri }) => {
    await boot(page, tauri);
    await tauri.handles({ report_open: () => Promise.reject("report-unavailable") });

    await tauri.emit("job-failed", { id: 1, message: "the device is not ready", report: 3 });
    await page.getByTestId("toast-report").click();
    await expect(page.getByText("The report page could not be opened.")).toBeVisible();
  });

  test("the crash kept from the last run is offered, and Report sends it", async ({
    page,
    tauri,
  }) => {
    await page.addInitScript(() => {
      const reg = (window as unknown as {
        __freally_e2e__?: { setHandler: (cmd: string, h: (a: unknown) => unknown) => void };
      }).__freally_e2e__;
      reg?.setHandler("report_pending", () => ({
        message: "the len is 3 but the index is 7",
        location: "crates/freally-core/src/engine.rs:212:17",
        time: 1_759_300_000,
      }));
      reg?.setHandler("report_crash", () => undefined);
    });
    await boot(page, tauri);

    const banner = page.getByTestId("crash-banner");
    await expect(banner).toBeVisible();
    await expect(banner).toHaveAttribute("role", "alert");
    await expect(banner).toContainText("Freally File Manager stopped unexpectedly last time.");
    await banner.getByRole("button", { name: "Report" }).click();
    await expect(banner).toHaveCount(0);
    const sent = await tauri.waitForCall("report_crash");
    expect(sent.args).toEqual({ send: true });
  });

  test("the kept crash can be dismissed without a report", async ({ page, tauri }) => {
    await page.addInitScript(() => {
      const reg = (window as unknown as {
        __freally_e2e__?: { setHandler: (cmd: string, h: (a: unknown) => unknown) => void };
      }).__freally_e2e__;
      reg?.setHandler("report_pending", () => ({
        message: "x",
        location: "a.rs:1:1",
        time: 1,
      }));
      reg?.setHandler("report_crash", () => undefined);
    });
    await boot(page, tauri);

    const banner = page.getByTestId("crash-banner");
    await banner.getByRole("button", { name: "Dismiss" }).click();
    await expect(banner).toHaveCount(0);
    const sent = await tauri.waitForCall("report_crash");
    expect(sent.args).toEqual({ send: false });
  });

  test("no crash kept, or a build that cannot report: no banner", async ({ page, tauri }) => {
    await boot(page, tauri);
    await tauri.waitForCall("report_pending");
    await expect(page.getByTestId("crash-banner")).toHaveCount(0);
  });

  test("Settings has no free-form bug-report pane any more", async ({ page, tauri }) => {
    await boot(page, tauri);
    await tauri.handleValue("get_settings", fullSettings());
    await tauri.handles({ list_profiles: () => [] });
    await page.getByRole("button", { name: /settings/i }).first().click();
    const modal = page.getByRole("dialog").filter({ hasText: /settings/i });
    await expect(modal).toBeVisible();
    await expect(modal.getByRole("tab", { name: /report a bug/i })).toHaveCount(0);
    await expect(modal.getByRole("tab", { name: /^general$/i })).toBeVisible();
  });
});
