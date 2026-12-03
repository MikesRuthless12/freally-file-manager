import { describe, expect, it } from "vitest";

import { withWindowPicture } from "../../src/lib/bugPicture";

/**
 * ⛔ The owner, 2026-12-03: the same picture in the GitHub issue and the email,
 * copied when the person sends a report. Report a bug lives in Settings, so
 * Settings steps aside while the picture is taken: the picture is the app, not
 * the dialog. It comes back whatever happens.
 */
describe("withWindowPicture", () => {
  it("hides the dialog, lets it leave the screen, takes the picture, then shows it again", async () => {
    const steps: string[] = [];
    const ok = await withWindowPicture(
      (hidden) => steps.push(hidden ? "hide" : "show"),
      async () => {
        steps.push("take");
        return true;
      },
      async () => {
        steps.push("frame");
      },
    );
    expect(ok).toBe(true);
    expect(steps).toEqual(["hide", "frame", "take", "show"]);
  });

  it("shows the dialog again and says no picture when taking one fails", async () => {
    const steps: string[] = [];
    const ok = await withWindowPicture(
      (hidden) => steps.push(hidden ? "hide" : "show"),
      () => Promise.reject(new Error("no window")),
      async () => undefined,
    );
    expect(ok).toBe(false);
    expect(steps).toEqual(["hide", "show"]);
  });
});
