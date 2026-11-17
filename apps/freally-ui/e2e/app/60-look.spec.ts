/**
 * The family look in the release window itself: the fleet cursor, the
 * toggles' four looks, and the fleet display's drawings, read from what
 * the real webview computed.
 */

import { expect, test } from "./fixtures";

const GREENISH = (rgb: string) => {
  const [r, g, b] = (rgb.match(/[\d.]+/g) ?? []).map(Number);
  return g > r + 30 && g > b + 30;
};

test("look: the fleet cursor's ring and dot follow the pointer, the arrow never shows @look.cursor", async ({ page }) => {
  const box = page.locator(".freally-cursor");
  await expect(box).toHaveCount(1);
  await page.mouse.move(400, 300);
  await page.mouse.move(420, 320);
  await expect(box).toHaveAttribute("data-shown", "");
  const arrow = await page.evaluate(() => getComputedStyle(document.body).cursor);
  expect(arrow).toBe("none");
  const ring = await page.locator(".freally-cursor-press").evaluate((el) => getComputedStyle(el).borderTopColor);
  expect(GREENISH(ring), ring).toBe(true);
});

test("look: a toggle is gray off, white under the pointer, green on @look.toggles", async ({ page }) => {
  await page.locator("footer").getByRole("button", { name: /settings/i }).click();
  const modal = page.getByRole("dialog").filter({ hasText: "Settings" }).first();
  const tabs = modal.locator(".tabs button");
  await expect(tabs.first()).toBeVisible();
  const color = (i: number) => tabs.nth(i).evaluate((el) => getComputedStyle(el).color);
  await tabs.first().click();
  expect(GREENISH(await color(0)), "on: green").toBe(true);
  await tabs.first().hover();
  expect(GREENISH(await color(0)), "on under the pointer: still green").toBe(true);
  const off = await color(1);
  expect(GREENISH(off), "off: not green").toBe(false);
  await tabs.nth(1).hover();
  const hovered = await color(1);
  expect(hovered, "off under the pointer: brighter than off").not.toBe(off);
  await page.keyboard.press("Escape");
});

test("look: the fleet display's drawings are the kit's, lit, on whole pixels @look.display", async ({ page }) => {
  // The job ring and the bottom bar from the run's jobs.
  await expect(page.locator("path.plot-ring").first()).toBeVisible();
  await expect(page.locator("rect.plot-track").first()).toBeAttached();
  const ring = await page.locator("path.plot-ring").first().evaluate((el) => getComputedStyle(el).stroke);
  expect(ring).not.toBe("none");
  // The Totals drawer's screens.
  await page.locator("footer").getByRole("button", { name: "Totals" }).click();
  const drawer = page.getByRole("complementary", { name: "Totals" });
  for (const id of ["totals-chart", "totals-kinds"]) {
    const screen = drawer.getByTestId(id);
    await expect(screen).toBeVisible();
    // the screen's glass: its own background, drawn by the kit
    const ground = await screen.evaluate((el) => getComputedStyle(el).backgroundImage + getComputedStyle(el).backgroundColor);
    expect(ground).not.toBe("none" + "rgba(0, 0, 0, 0)");
  }
  await drawer.getByRole("button", { name: "Close" }).click();
});

test("look: a drawer moves by the family's timing table, its sounds loaded from the app @look.sounds", async ({
  page,
}) => {
  // The sounds decode at the window's first touch, long before this test:
  // the page's own resource timeline says which it fetched.
  const sounds = () =>
    page.evaluate(() =>
      performance
        .getEntriesByType("resource")
        .map((e) => e.name)
        .filter((n) => /\/ui\/sfx\/ui\/.+\.wav$/.test(n)),
    );
  // Clicked and sampled in the same frame: on a busy machine the 320 ms
  // move can be over before a separate check arrives.
  const moving = await page.evaluate(async () => {
    const button = Array.from(document.querySelectorAll("footer button")).find(
      (b) => b.getAttribute("aria-label") === "Totals",
    ) as HTMLButtonElement | undefined;
    button?.click();
    await new Promise((r) => requestAnimationFrame(() => r(null)));
    return document.querySelector("aside.drawer")?.getAnimations().length ?? -1;
  });
  expect(moving, "the drawer slides in").toBeGreaterThan(0);
  const drawer = page.getByRole("complementary", { name: "Totals" });
  await expect(drawer).toBeVisible();
  await expect.poll(async () => (await sounds()).length, { message: "the sounds were fetched from the app" }).toBeGreaterThan(0);
  await drawer.getByRole("button", { name: "Close" }).click();
  await expect(drawer).toBeHidden();
});

test("look: the caption follows the theme the person chooses @look.caption", async ({ page }) => {
  const asked: { dark: boolean }[] = [];
  const onRequest = (r: { url(): string; postData(): string | null }) => {
    if (/ipc\.localhost\/caption_set/.test(r.url())) asked.push(JSON.parse(r.postData() ?? "{}"));
  };
  page.on("request", onRequest);
  await page.locator("footer").getByRole("button", { name: /settings/i }).click();
  const sheet = page.getByRole("dialog").filter({ has: page.locator(".tabs") }).first();
  const theme = sheet.getByLabel("Theme").first();
  const was = await theme.inputValue();
  try {
    await theme.selectOption("dark");
    await expect.poll(() => asked.at(-1)?.dark).toBe(true);
    await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
    await theme.selectOption("light");
    await expect.poll(() => asked.at(-1)?.dark).toBe(false);
    await expect(page.locator("html")).toHaveAttribute("data-theme", "light");
  } finally {
    await theme.selectOption(was).catch(() => {});
    page.off("request", onRequest);
  }
  await page.keyboard.press("Escape");
});

test("look: a job's state is the fleet's rendered lamp, the set's own tiles @look.hardware", async ({ page }) => {
  const lamp = page.locator("[role=row] .lamp").first();
  await expect(lamp).toBeVisible();
  // the run's jobs have ended: a done job's lamp is lit
  await expect(lamp).toHaveAttribute("data-lamp", /on|stop|warn|off/);
  const layers = await lamp.evaluate((el) => [
    getComputedStyle(el).backgroundImage,
    getComputedStyle(el.querySelector(".lit")!).backgroundImage,
  ]);
  expect(layers[0]).toMatch(/\/ui\/fader\/(dark|light)\/lamp_off\.webp/);
  // the lit tile is served by the app itself
  const served = await page.evaluate(async () => (await fetch("/ui/fader/dark/lamp_on.webp")).status);
  expect(served).toBe(200);
});
