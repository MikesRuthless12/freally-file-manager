/**
 * The fleet's cursor in the real page (`src/cursor-kit`, synced from
 * `Freally Bugs/cursor-kit`; the owner, 2026-10-23 and 2026-11-16: *"ensure
 * that all my apps have the same mouse cursor as "Freally Oscillate" and
 * "Freally MIDI Master""*): a ring with a dot at its heart stands in for the
 * arrow and the hand, grows over something to press, shrinks while pressed,
 * and steps aside wherever the cursor means something.
 *
 * `tests/unit/cursor.test.ts` pins the rules; this drives a real pointer over
 * the real window. With `CURSOR_SHOTS=1` it also photographs the ring in both
 * themes into `target/visual/` for the owner to look at.
 */

import { mkdirSync } from "node:fs";

import { fullSettings } from "./fixtures/settings";
import { expect, test } from "./fixtures/test";

const OUT = "../../target/visual";
const shots = !!process.env.CURSOR_SHOTS;

for (const scheme of ["dark", "light"] as const) {
  test.describe(`the fleet cursor, ${scheme}`, () => {
    test.use({ colorScheme: scheme, viewport: { width: 1120, height: 640 } });

    test("a ring and its dot stand in for the arrow and the hand", async ({ page, tauri }) => {
      await page.goto("/");
      // The window is up (the mocked bridge's defaults serve its start),
      // and Settings has what it opens with.
      await expect(page.getByText(/drop files or folders/i)).toBeVisible();
      await tauri.handleValue("get_settings", fullSettings());
      await tauri.handleValue("list_profiles", []);
      const html = page.locator("html");
      const cursor = page.locator(".freally-cursor");

      // One overlay, on <body>, and the system's arrow already gone before
      // the pointer has moved: never the arrow, not even for a frame.
      await expect(cursor).toHaveCount(1);
      await expect(html).toHaveClass(/freally-cursor-on/);
      await expect(html).toHaveAttribute("data-theme", scheme);
      expect(await page.evaluate(() => getComputedStyle(document.body).cursor)).toBe("none");

      // Over plain ground: the ring at its own size.
      await page.mouse.move(560, 420);
      await expect(cursor).toHaveAttribute("data-shown", "");
      await expect(cursor).not.toHaveAttribute("data-hover", "");
      await expect(cursor).not.toHaveAttribute("data-native", "");

      // Its ink is Freally green, from the UI kit's tokens: the lime on the
      // dark ground, the icon's deep green on the light one.
      const ink = await page
        .locator(".freally-cursor-press")
        .evaluate((ring) => getComputedStyle(ring).borderTopColor);
      expect(ink).toBe(scheme === "dark" ? "rgb(121, 217, 32)" : "rgb(45, 106, 6)");

      // Over a button: a little bigger, and the hand has given way to it.
      const button = page.getByRole("button", { name: /settings/i }).first();
      await button.hover();
      await expect(cursor).toHaveAttribute("data-hover", "");
      expect(await button.evaluate((el) => getComputedStyle(el).cursor)).toBe("none");
      if (shots) {
        mkdirSync(OUT, { recursive: true });
        // let the ring catch the dot up, so the picture is the cursor at rest
        await page.waitForTimeout(400);
        await page.screenshot({ path: `${OUT}/cursor-${scheme}-over-a-button.png` });
      }

      // Pressed: a little smaller, then back.
      await page.mouse.down();
      await expect(cursor).toHaveAttribute("data-pressed", "");
      await page.mouse.up();
      await expect(cursor).not.toHaveAttribute("data-pressed", "");

      // Where typing goes, the system's text cursor stays and the ring steps
      // aside: the dialog the press opened has fields.
      const field = page.locator('input[type="text"], input[type="number"], input:not([type])').first();
      await field.waitFor({ state: "visible", timeout: 10_000 });
      await field.hover();
      await expect(cursor).toHaveAttribute("data-native", "");
      await expect(cursor).not.toHaveAttribute("data-hover", "");
      if (shots) await page.screenshot({ path: `${OUT}/cursor-${scheme}-over-a-field.png` });
    });
  });
}
