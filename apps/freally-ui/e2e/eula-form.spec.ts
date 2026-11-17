/**
 * The first-run EULA form is the fleet's (`Freally Bugs/eula-kit`, synced
 * into `src/eula-kit/`): its markup, its green I Agree, and I Agree held
 * until the agreement is read to its end (owner, 2026-11-17: "ensure that
 * my EULA form for this app has the same green buttons as the "Freally
 * Bugs" kit does for the eula forms").
 */

import { expect, test } from "./fixtures/test";

const LONG = ["# Agreement", "", ...Array.from({ length: 60 }, (_, i) => `- Clause ${i + 1}.`)].join("\n");

test("the EULA form is the kit's: green I Agree, held until read to the end", async ({ page, tauri }) => {
  void tauri;
  await page.addInitScript((text) => {
    const mock = (window as unknown as { __freally_e2e__?: { setHandler(c: string, f: () => unknown): void } })
      .__freally_e2e__;
    mock?.setHandler("eula_status", () => ({ version: "1.0", text, accepted: false }));
  }, LONG);
  await page.goto("/");
  const agree = page.getByTestId("eula-agree");
  await expect(page.getByTestId("eula-gate")).toBeVisible();
  await expect(agree).toBeDisabled();
  await page.getByTestId("eula-text").focus();
  await page.keyboard.press("End");
  await expect(agree).toBeEnabled();
  // Freally green, the ui-kit's own: never the old blue.
  const colours = await agree.evaluate((el) => {
    const probe = document.createElement("span");
    probe.style.color = "var(--color-primary)";
    document.body.append(probe);
    const green = getComputedStyle(probe).color;
    probe.remove();
    return { button: getComputedStyle(el).backgroundColor, green };
  });
  expect(colours.button).toBe(colours.green);
});
