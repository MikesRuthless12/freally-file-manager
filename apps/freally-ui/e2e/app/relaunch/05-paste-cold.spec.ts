/**
 * The restart pass started the app as Explorer starts it when it is
 * closed: "Paste with Freally File Manager" on a folder, two files copied
 * in Explorer waiting on the clipboard (`scripts/e2e-app.mjs`). The paste
 * must reach the app (found 2026-11-17: with the app closed, Explorer's
 * entries did nothing at all), and bring up only the chooser's own small
 * window, not the app (owner, 2026-11-17: "not when the app first starts").
 * Freally chosen, the copy runs in its own small panel of the copy chain,
 * never the full window, and a copy never starts with the intro (roadmap
 * 17.5aj, owner 2026-11-22).
 */

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { chooserOpen, chooserWindow, ENV, expect, invoke, test } from "../fixtures";

test("restart: a paste from Explorer that started the closed app brings up the chooser alone @relaunch.paste-cold", async ({
  page,
}) => {
  const dest = join(ENV.dest, "explorer-cold");
  // The near-closed cap the main pass's last spec left (so its copy outlasts
  // the kill) is lifted first: the two pasted files must not wait for a
  // share of it behind the resumed copy.
  const settings = await invoke<{ network: Record<string, unknown> }>(page, "get_settings");
  await invoke(page, "update_settings", { dto: { ...settings, network: { ...settings.network, mode: "off" } } });
  const chooser = await chooserWindow(page);
  // The app's own window stays out of sight: only the chooser came up.
  // (Asked of the window itself: a page's visibilityState can say
  // "visible" for a hidden WebView2 window.)
  const mainShown = () => invoke<boolean>(page, "plugin:window|is_visible", { label: "main" });
  expect(await mainShown(), "the main window, hidden").toBe(false);
  await expect(chooser.getByRole("main"), "on the folder the paste was chosen on").toContainText(dest);
  // Every window that opens from here on: the copy's panel, and no intro.
  const opened: import("@playwright/test").Page[] = [];
  for (const context of page.context().browser()?.contexts() ?? []) context.on("page", (p) => opened.push(p));
  await chooser.getByRole("button", { name: /Freally File Manager/ }).click();
  // A refused answer shows on the chooser itself: said, not a timeout.
  const refusal = await chooser.getByRole("alert").textContent({ timeout: 1_500 }).catch(() => null);
  expect(refusal, "the chooser's answer was refused").toBeNull();
  // It closes, even with the interrupted copy resuming (a close of any
  // window once asked "Cancel running jobs?", found 2026-11-17).
  await expect.poll(() => chooserOpen(page)).toBe(false);
  await expect.poll(() => readdirSync(dest).sort(), { timeout: 30_000 }).toEqual(["one.txt", "two.txt"]);
  expect(readFileSync(join(dest, "two.txt"), "utf8")).toBe("two two");
  // Freally chosen: the copy's own panel on the copy chain (roadmap 17.5aj),
  // never the full window; and no intro for a copy, cold or warm.
  // Every page of the app, looked at again each time: a window opened after
  // the listener can come in a context of its own (2026-12-06: the panel
  // opened, and the listener never heard it).
  const pages = () => page.context().browser()?.contexts().flatMap((c) => c.pages()) ?? [];
  const seen = (re: RegExp) => [...opened, ...pages()].some((p) => re.test(p.url()));
  await expect.poll(() => seen(/chain\.html/), { message: "the copy's own panel" }).toBe(true);
  expect(await mainShown(), "the main window, still hidden").toBe(false);
  expect(seen(/splash\.html/), "no intro window for a copy").toBe(false);
});
