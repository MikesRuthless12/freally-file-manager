/**
 * §4.7 Mount (Phase 33) — Manual UI golden path.
 *
 * Drives the History → Mount snapshot flow. Random-access reads
 * inside the mount are engine-side (covered by
 * `cargo test -p freally-mount`).
 */

import { expect, test } from "./fixtures/test";

test.describe("§4.7 Mount (Phase 33)", () => {
  test("History → Mount snapshot → mount_snapshot invoked with mountpoint", async ({
    page,
    tauri,
  }) => {
    // Mount is offered only where the build has a mount backend: this one
    // says it has (asked once, as the window opens).
    await page.addInitScript(() => {
      const mock = (window as unknown as { __freally_e2e__?: { setHandler(c: string, f: () => unknown): void } }).__freally_e2e__;
      mock?.setHandler("mount_backend_name", () => "winfsp");
      mock?.setHandler("list_mounts", () => []);
    });
    await page.goto("/");
    await expect(page.getByText(/drop files or folders/i)).toBeVisible();

    await tauri.handles({
      history_search: () => [
        {
          rowId: 7,
          kind: "copy",
          status: "succeeded",
          startedAtMs: 1_700_000_000_000,
          finishedAtMs: 1_700_000_001_000,
          srcRoot: "/tmp/src",
          dstRoot: "/tmp/dst",
          totalBytes: 1024,
          filesOk: 1,
          filesFailed: 0,
          verifyAlgo: "blake3",
          optionsJson: null,
        },
      ],
      "plugin:dialog|open": () => "/mnt/cp-7",
      mount_snapshot: () => ({ mountpoint: "/mnt/cp-7" }),
    });

    // Open the History drawer via the Footer button.
    await page.locator("footer").getByRole("button", { name: /^\s*history\s*$/i }).click();
    await expect(
      page.getByText(/\/tmp\/src|\/tmp\/dst|history/i).first(),
    ).toBeVisible({ timeout: 5_000 });

    // Click the Mount action on the first history row.
    await page.getByRole("button", { name: /mount/i }).first().click();

    const mountCall = await tauri.waitForCall("mount_snapshot");
    expect(mountCall.args?.jobRowId).toBe(7);
    expect(mountCall.args?.mountpoint).toBe("/mnt/cp-7");
  });

  test("No mount backend in the build: no Mount is offered", async ({ page, tauri }) => {
    await page.addInitScript(() => {
      const mock = (window as unknown as { __freally_e2e__?: { setHandler(c: string, f: () => unknown): void } }).__freally_e2e__;
      mock?.setHandler("mount_backend_name", () => "noop");
    });
    await page.goto("/");
    await tauri.handles({
      history_search: () => [
        { rowId: 7, kind: "copy", status: "succeeded", startedAtMs: 1_700_000_000_000, finishedAtMs: 1_700_000_001_000, srcRoot: "/tmp/src", dstRoot: "/tmp/dst", totalBytes: 1024, filesOk: 1, filesFailed: 0, verifyAlgo: "blake3", optionsJson: null },
      ],
    });
    await page.locator("footer").getByRole("button", { name: /^\s*history\s*$/i }).click();
    await expect(page.getByText("/tmp/src").first()).toBeVisible({ timeout: 5_000 });
    await expect(page.getByRole("button", { name: "Mount snapshot" })).toHaveCount(0);
  });
});
