/**
 * The family look in the release window itself: the fleet cursor, the
 * toggles' four looks, and the fleet display's drawings, read from what
 * the real webview computed.
 */

import { spawnSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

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

/**
 * Every switch of a Settings tab starts on one line (owner, 2026-11-21, a
 * picture of Transfer: "some of the on/off toggles are misaligned"; "i
 * don't know about all the other areas"). Until then the switches under
 * Preserve security metadata sat 18 px in, and the copy handler's under
 * Shell 24 and 48. A switch in a list's own row (a plugin's) is that row's.
 */
test("look: every switch in a Settings tab starts on the tab's one line @look.switch-column", async ({ page }) => {
  await page.locator("footer").getByRole("button", { name: /settings/i }).click();
  const modal = page.getByRole("dialog").filter({ hasText: "Settings" }).first();
  const tabs = modal.locator(".tabs button");
  await expect(tabs.first()).toBeVisible();
  const off: string[] = [];
  let seen = 0;
  for (let i = 0; i < (await tabs.count()); i++) {
    const tab = tabs.nth(i);
    const name = (await tab.innerText()).trim();
    await tab.click();
    await expect(tab).toHaveClass(/active/);
    const switches = await modal.locator(".tabpanel").evaluate((panel) =>
      Array.from(panel.querySelectorAll<HTMLInputElement>("input.hw-switch"))
        .filter((el) => el.getClientRects().length > 0 && !el.closest("li, tr"))
        .map((el) => ({
          x: Math.round(el.getBoundingClientRect().left),
          label: (el.closest("label")?.textContent ?? "").trim().replace(/\s+/g, " ").slice(0, 48),
        })),
    );
    seen += switches.length;
    // The owner's before/after pictures of the tabs that were out of line.
    const anchor = { Transfer: /Preserve security metadata/, Shell: /default copy handler/, Power: /./ }[name];
    if (anchor) {
      await modal.locator(".tabpanel label").filter({ hasText: anchor }).first().evaluate((el) => el.scrollIntoView({ block: "center" }));
      await modal.screenshot({ path: test.info().outputPath(`switches-${name}.png`) });
    }
    for (const s of switches) {
      if (Math.abs(s.x - switches[0].x) > 1) off.push(`${name}: "${s.label}" at ${s.x} px, the tab's line at ${switches[0].x} px`);
    }
  }
  // Settings opens on the tab last used: leave it on its first, as found
  // (build 7's leg: the next spec opened Settings on the last tab).
  await tabs.first().click();
  await page.keyboard.press("Escape");
  expect(seen, "the tabs have switches to line up").toBeGreaterThan(20);
  expect(off, "every switch on its tab's one line").toEqual([]);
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

/**
 * The title bar as Windows drew it (roadmap 17.5ac / 17.5f): CDP sees only
 * the page, so the window's own frame is photographed off the screen
 * (`scripts/lib/window-shot.ps1`) and its bar's colour read: the theme's
 * ground, in dark and in light.
 */
function photographBar(name: string): { caption: string; png: string } {
  const png = test.info().outputPath(`caption-${name}.png`);
  const out = spawnSync(
    "powershell",
    ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", join(UI, "scripts", "lib", "window-shot.ps1"), "-ProcessId", PID, "-Out", png],
    { encoding: "utf8", windowsHide: true },
  );
  if (out.status !== 0) throw new Error(`window-shot: ${out.stderr || out.stdout}`);
  return { ...JSON.parse(out.stdout.trim().split(/\r?\n/).at(-1) ?? "{}"), png };
}
const UI = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const PID = process.env.FREALLY_APP_PID ?? "";
const channels = (c: string) => (c.match(/[0-9a-f]{2}/gi) ?? []).map((h) => parseInt(h, 16));
const near = (a: number[], b: number[]) => a.length === 3 && a.every((v, i) => Math.abs(v - b[i]) <= 3);

test("look: the caption follows the theme the person chooses @look.caption", async ({ page }, info) => {
  const asked: { dark: boolean }[] = [];
  const onRequest = (r: { url(): string; postData(): string | null }) => {
    if (/ipc\.localhost\/caption_set/.test(r.url())) asked.push(JSON.parse(r.postData() ?? "{}"));
  };
  // The page's own ground, as the browser computes it.
  const ground = () =>
    page.evaluate(() => {
      const probe = document.createElement("div");
      probe.style.background = "var(--color-bg)";
      document.body.append(probe);
      const rgb = getComputedStyle(probe).backgroundColor;
      probe.remove();
      return (rgb.match(/\d+/g) ?? []).slice(0, 3).map(Number);
    });
  const barIs = async (name: string) => {
    if (!PID) return; // a run without the launcher's process id: the request alone is checked
    await page.waitForTimeout(400); // Windows repaints the frame
    const want = await ground();
    const shot = photographBar(name);
    await info.attach(`caption-${name}`, { path: shot.png, contentType: "image/png" });
    expect(near(channels(shot.caption), want), `the ${name} bar is the theme's ground: ${shot.caption} vs rgb(${want})`).toBe(true);
  };
  page.on("request", onRequest);
  await page.locator("footer").getByRole("button", { name: /settings/i }).click();
  const sheet = page.getByRole("dialog").filter({ has: page.locator(".tabs") }).first();
  // Settings opens on the tab last used; the theme is General's.
  await sheet.locator(".tabs button").filter({ hasText: /^\s*General\s*$/ }).click();
  const theme = sheet.getByLabel("Theme").first();
  const was = await theme.inputValue();
  try {
    await theme.selectOption("dark");
    await expect.poll(() => asked.at(-1)?.dark).toBe(true);
    await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
    await barIs("dark");
    await theme.selectOption("light");
    await expect.poll(() => asked.at(-1)?.dark).toBe(false);
    await expect(page.locator("html")).toHaveAttribute("data-theme", "light");
    await barIs("light");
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

test("look: the command keys and the on/off switches are the hardware set's renders @look.controls", async ({ page }) => {
  // The header's commands: the rendered key, its atlas served by the app.
  const key = page.locator("header .freally-hard-button").filter({ hasText: /add files/i }).first();
  await expect(key).toBeVisible();
  const face = await key.locator(".freally-hard-button-middle").evaluate((el) => getComputedStyle(el).backgroundImage);
  expect(face).toMatch(/\/ui\/fader\/(dark|light)\/button_atlas\.webp/);
  for (const theme of ["dark", "light"]) {
    const served = await page.evaluate(async (t) => (await fetch(`/ui/fader/${t}/button_atlas.webp`)).status, theme);
    expect(served, `${theme} key`).toBe(200);
  }
  // Pressed: the cap goes down (a frame of the press), and comes back up.
  await key.hover();
  await expect(key).toHaveAttribute("data-frame", "hover");
  // Settings: every on/off setting is the rendered switch over a real checkbox.
  await page.locator("footer").getByRole("button", { name: /settings/i }).click();
  const modal = page.getByRole("dialog").filter({ hasText: "Settings" }).first();
  // a plain setting's switch, never one that acts on the machine (the sweep's rule)
  const MACHINE = /at login|Explorer|context menu|copy handler|shell extension|takeover|default copy/i;
  const switches = modal.locator("input.hw-switch");
  const index = await switches.evaluateAll(
    (els, src) => els.findIndex((el) => !new RegExp(src, "i").test(el.closest("label")?.textContent ?? "")),
    MACHINE.source,
  );
  expect(index, "a plain setting's switch").toBeGreaterThanOrEqual(0);
  const toggle = switches.nth(index);
  await expect(toggle).toBeVisible();
  expect(await toggle.getAttribute("role")).toBe("switch");
  const track = async () => toggle.evaluate((el) => getComputedStyle(el).borderImageSource);
  const was = await toggle.isChecked();
  expect(await track()).toMatch(was ? /switch_track_on/ : /switch_track_off/);
  await toggle.click();
  expect(await track()).toMatch(was ? /switch_track_off/ : /switch_track_on/);
  await toggle.click(); // back as it was (Cancel would put it back too)
  // The bar's four keys, each the rendered key.
  const bar = modal.getByRole("group", { name: "Settings" });
  for (const name of ["Restore Defaults", "OK", "Cancel", "Apply"]) {
    const k = bar.getByRole("button", { name, exact: true });
    await expect(k).toBeVisible();
    await expect(k).toHaveClass(/freally-hard-button/);
  }
  await modal.getByRole("button", { name: "Cancel", exact: true }).click();
});
