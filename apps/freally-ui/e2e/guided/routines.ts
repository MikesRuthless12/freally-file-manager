import type { Page } from "@playwright/test";

import setups from "./setups.json" with { type: "json" };

/**
 * ⛔⛔ THE OWNER'S GUIDED PASS (roadmap 17.5m part 6): what the app does for
 * a step on the real window, the fleet cursor moving, so he watches rather
 * than does.
 *
 * `setup` puts the window where the step starts, once; `show` performs the
 * step, and the pass runs it over and over until he answers. A step whose
 * words `setups.json` names no routine for is only asked: its words say what
 * to do.
 *
 * ⚠ The pointer the routines move is the page's own (the DevTools
 * protocol's mouse), and the fleet cursor's ring follows it, so he sees where
 * the app is. Nothing here closes the window, quits, deletes, opens a system
 * dialog or sends anything off the machine: a key is pressed down and the
 * pointer leaves it before it is let go (no click, so Add files opens no
 * picker), and Settings is always left by Escape, which is its Cancel (what
 * was shown live goes back as it was).
 */
export interface Routine {
  /** What it shows, said in the box before the step starts. */
  says: string;
  setup?: (page: Page) => Promise<void>;
  show: (page: Page) => Promise<void>;
}

const pause = (ms: number) => new Promise((done) => setTimeout(done, ms));

const footerButton = (page: Page, name: string) => page.locator("footer").getByRole("button", { name, exact: true });

/** The footer's `name` pressed, the pointer moving to it first. */
async function pressFooter(page: Page, name: string): Promise<void> {
  const button = footerButton(page, name).first();
  if (!(await button.isVisible().catch(() => false))) return;
  const box = await button.boundingBox();
  if (box) await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2, { steps: 20 });
  await button.click();
}

const settingsSheet = (page: Page) => page.getByRole("dialog").filter({ has: page.locator(".tabs") }).first();

async function openSettings(page: Page): Promise<void> {
  if (await settingsSheet(page).isVisible().catch(() => false)) return;
  await pressFooter(page, "Settings");
  await settingsSheet(page).waitFor({ state: "visible", timeout: 5000 }).catch(() => undefined);
  await pause(600);
}

/** Settings left by Escape: its Cancel, so nothing chosen in it is kept. */
async function leaveSettings(page: Page): Promise<void> {
  await page.keyboard.press("Escape");
  await pause(700);
}

/** A key of the hardware set pressed down, held, and the pointer slid off it before release: no click. */
async function pressAndSlideOff(page: Page, name: string): Promise<void> {
  const key = page.locator("header").getByRole("button", { name, exact: true }).first();
  const box = await key.boundingBox().catch(() => null);
  if (!box) return;
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2, { steps: 18 });
  await pause(300);
  await page.mouse.down();
  await pause(450);
  await page.mouse.move(box.x + box.width / 2, box.y + box.height + 60, { steps: 10 });
  await page.mouse.up();
  await pause(500);
}

export const ROUTINES: Record<string, Routine> = {
  titlebar: {
    says: "The app opens Settings, chooses the dark theme, then the light one: watch the title bar follow, then Settings is cancelled.",
    show: async (page) => {
      await openSettings(page);
      const theme = settingsSheet(page).getByLabel("Theme").first();
      const box = await theme.boundingBox().catch(() => null);
      if (box) await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2, { steps: 20 });
      await theme.selectOption("dark").catch(() => undefined);
      await page.mouse.move(400, 12, { steps: 20 });
      await pause(2000);
      await theme.selectOption("light").catch(() => undefined);
      await pause(2000);
      await leaveSettings(page);
    },
  },
  keys: {
    says: "The app presses the header's keys down and back (sliding off each, so nothing opens), then flips an on/off switch in Settings both ways and cancels.",
    show: async (page) => {
      for (const name of ["Add files", "Add folders", "Import list"]) await pressAndSlideOff(page, name);
      await openSettings(page);
      const flip = settingsSheet(page).locator("input.hw-switch:visible").first();
      const box = await flip.boundingBox().catch(() => null);
      if (box) {
        await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2, { steps: 18 });
        await flip.click().catch(() => undefined);
        await pause(900);
        await flip.click().catch(() => undefined);
        await pause(900);
      }
      await leaveSettings(page);
    },
  },
  sounds: {
    says: "The app opens and closes the History, Sync and Library drawers and Settings, one after another: listen to each move.",
    show: async (page) => {
      for (const name of ["History", "Sync", "Library"]) {
        await pressFooter(page, name);
        await pause(1300);
        await page.keyboard.press("Escape");
        await pause(1100);
      }
      await openSettings(page);
      await pause(800);
      await leaveSettings(page);
    },
  },
  locales: {
    says: "The app opens Settings and shows the window in Arabic (right to left), Chinese, Japanese and Korean, then cancels back to English.",
    show: async (page) => {
      await openSettings(page);
      const language = settingsSheet(page).locator("select:has(option[value='de']):has(option[value='en'])").first();
      for (const code of ["ar", "zh-CN", "ja", "ko"]) {
        await language.selectOption(code).catch(() => undefined);
        await pause(1800);
      }
      await leaveSettings(page);
    },
  },
  blur: {
    says: "The app opens Settings over the window, then the Sync drawer: the window behind dims (blurred unless reduce transparency is on) and the top dialog stays crisp.",
    show: async (page) => {
      await openSettings(page);
      await pause(1800);
      await leaveSettings(page);
      await pressFooter(page, "Sync");
      await pause(1800);
      await page.keyboard.press("Escape");
      await pause(900);
    },
  },
};

interface Setup {
  /** A pattern of the row's words. */
  match: string;
  routine: keyof typeof ROUTINES;
}

/** The routine for a step, by `setups.json`'s first match on its words; none when it is only asked. */
export function routineFor(text: string): Routine | null {
  for (const setup of setups as Setup[]) if (new RegExp(setup.match, "i").test(text)) return ROUTINES[setup.routine] ?? null;
  return null;
}
