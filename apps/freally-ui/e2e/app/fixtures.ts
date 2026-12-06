/**
 * The app leg's one fixture (roadmap 17.5k): the release app's own window,
 * reached over its DevTools endpoint (`FREALLY_APP_CDP`, set by
 * `scripts/e2e-app.mjs`), and THE GUARD around every test.
 *
 * ⛔ Nothing here is mocked but what no browser can drive: the OS's own file
 * and folder pickers and message boxes. Every bridge call travels as a
 * request to `http://ipc.localhost/<command>`; a `plugin:dialog|*` request is
 * ALWAYS answered here over CDP, from the answers a test queued
 * (`pickers.answer(...)`), and never reaches the OS, so no real dialog can
 * open on the desktop the leg runs on (found 2026-11-16: the page's
 * `__TAURI_INTERNALS__.invoke` is read-only, so a wrapper there let the real
 * folder picker open). Every other request reaches the app's real bridge.
 * The pickers themselves are `Live-To-Do-List.md` rows. An OS drop is the
 * app's own `drop-received` event, emitted on its real event bus (`drop`);
 * the drag from Explorer is a row too.
 *
 * ⛔ THE GUARD (THE RC MARK, *the sweep and the guard*): after every test it
 * fails the test on any console error, uncaught exception, unhandled
 * rejection, failed bridge call (a reply marked `Tauri-Response: error`),
 * error toast or picker no test answered, and on any crash the app itself
 * recorded (`bug_report_context`'s pending crash) since the test began. A
 * test that means to fail a call says so first (`guard.expect(...)`).
 */

import { appendFileSync, mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { chromium, expect, test as base, type Browser, type Page, type Request, type Response } from "@playwright/test";

import { startApp } from "../../scripts/lib/app.mjs";

/** Where the leg's launcher put everything. */
export const ENV = {
  cdp: process.env.FREALLY_APP_CDP ?? "",
  trees: process.env.FREALLY_APP_TREES ?? "",
  dest: process.env.FREALLY_APP_DEST ?? "",
  data: process.env.FREALLY_APP_DATA ?? "",
  home: process.env.FREALLY_APP_HOME ?? "",
  partial: process.env.FREALLY_APP_PARTIAL === "1",
  /** Which pass: the main one (empty), `relaunch` or `intro`. */
  phase: process.env.FREALLY_APP_PHASE ?? "",
  /** The release app, for the intro pass, which starts it itself. */
  exe: process.env.FREALLY_APP_EXE ?? "",
};

/**
 * The intro pass starts the app itself, the moment its worker is up: the
 * intro plays for eight seconds from the start, and a launcher that started
 * it before Playwright's own start-up left too little of it to see. On the
 * profile the main pass left (`keep`), plainly, as a person opens the app.
 */
export function startPlain() {
  return startApp({ tool: "e2e-app", exe: ENV.exe || undefined, keep: true });
}

/** The file every test's worked commands and controls are added to (the inventory reads it). */
export const WORKED = join(ENV.home || ".", "..", "worked.jsonl");

const IPC = /^https?:\/\/ipc\.localhost\/([^?]+)/;
/** The bridge command a request carries, or null. */
const commandOf = (url: string) => {
  const m = url.match(IPC);
  return m ? decodeURIComponent(m[1]) : null;
};

/** Installed in the page once, and again on any reload: the ledger of controls worked. */
function doors() {
  const w = window as unknown as { __e2eLedger?: { worked: string[]; rejections: string[] } };
  if (w.__e2eLedger) return;
  const ledger = { worked: [] as string[], rejections: [] as string[] };
  w.__e2eLedger = ledger;
  const name = (el: Element) =>
    (el.getAttribute("aria-label") || el.getAttribute("title") || (el as HTMLElement).innerText || "")
      .trim()
      .replace(/\s+/g, " ")
      .slice(0, 60);
  const note = (event: Event) => {
    const el = (event.target as Element | null)?.closest?.(
      "button, [role=button], [role=tab], [role=switch], [role=menuitem], input, select, textarea, a[href]",
    );
    if (!el) return;
    const kind = el.getAttribute("role") || el.tagName.toLowerCase();
    ledger.worked.push(`${kind}:${name(el)}`);
  };
  document.addEventListener("click", note, true);
  document.addEventListener("change", note, true);
  window.addEventListener("unhandledrejection", (e) => {
    ledger.rejections.push(String((e.reason as Error)?.message ?? e.reason));
  });
}

async function mainWindow(browser: Browser): Promise<Page> {
  const started = Date.now();
  while (Date.now() - started < 30_000) {
    const page = browser
      .contexts()
      .flatMap((c) => c.pages())
      // Never a small window of the app's own: the drop stack, the paste
      // chooser, the intro, a copy-chain panel (a worker restarted beside a
      // panel took it for the window, 2026-12-05: "Target page ... closed").
      .find((p) => /tauri\.localhost/.test(p.url()) && !/dropstack|paste-chooser|splash|chain\.html/.test(p.url()));
    if (page) {
      await page.waitForFunction(
        () => Boolean((window as { __TAURI_INTERNALS__?: { invoke?: unknown } }).__TAURI_INTERNALS__?.invoke),
        null,
        { timeout: 30_000 },
      );
      return page;
    }
    await new Promise((r) => setTimeout(r, 200));
  }
  throw new Error("the release app opened no main window");
}

/**
 * The paste chooser's own small window (a paste from Explorer), once it is
 * open: the app's second page over CDP.
 */
export async function chooserWindow(page: Page, timeout = 20_000): Promise<Page> {
  const started = Date.now();
  while (Date.now() - started < timeout) {
    const found = page
      .context()
      .browser()
      ?.contexts()
      .flatMap((c) => c.pages())
      .find((p) => /paste-chooser/.test(p.url()) && !p.isClosed());
    if (found) {
      await found.getByRole("button", { name: /Freally File Manager/ }).waitFor({ timeout });
      return found;
    }
    await new Promise((r) => setTimeout(r, 200));
  }
  throw new Error("no paste chooser window opened");
}

/** Whether a paste chooser window is open now. */
export function chooserOpen(page: Page): boolean {
  return (
    page
      .context()
      .browser()
      ?.contexts()
      .flatMap((c) => c.pages())
      .some((p) => /paste-chooser/.test(p.url()) && !p.isClosed()) ?? false
  );
}

/** One command of the app's real bridge, called from its own page. */
export function invoke<T = unknown>(page: Page, command: string, args: Record<string, unknown> = {}): Promise<T> {
  // Said to the ledger here as well as by the request: a window whose bridge
  // fell back to postMessage sends no request a test could hear.
  APP_OF.get(page)?.calls.add(command);
  return page.evaluate(
    ([c, a]) =>
      (window as unknown as { __TAURI_INTERNALS__: { invoke: (c: string, a: unknown) => Promise<unknown> } }).__TAURI_INTERNALS__.invoke(c, a),
    [command, args] as const,
  ) as Promise<T>;
}

/** An OS drop of `paths` on the window: the app's own `drop-received` event on its real bus. */
export function drop(page: Page, paths: string[]): Promise<unknown> {
  return invoke(page, "plugin:event|emit", { event: "drop-received", payload: { paths } });
}

interface Guard {
  /** A bridge call this test means to fail (its command, or a pattern of its message). */
  expect(failure: string | RegExp): void;
  /** A console line this test means to cause. */
  allowConsole(line: RegExp): void;
  /** An error toast this test means to raise. */
  allowToast(text: RegExp): void;
}

interface Pickers {
  /** What the next OS picker returns: a folder, a list of paths, or null (cancelled). */
  answer(...answers: unknown[]): Promise<void>;
}

/** The run's one window and what its traffic says, shared by every test of the worker. */
interface App {
  browser: Browser;
  page: Page;
  answers: unknown[];
  unanswered: string[];
  calls: Set<string>;
  failed: { cmd: string; error: string }[];
  /** The intro pass's own start of the app, ended (the other passes' launcher ends theirs). */
  stop: () => void;
}

/**
 * Every window of the app said to the guard and the ledger, not only the
 * main one: the paste chooser and the intro are windows of their own, and
 * their bridge calls went unseen (the coverage check, 2026-11-17: the
 * chooser's `paste_choose` "called by no test" of a run that clicked it).
 */
function heard(app: App, page: Page) {
  if (HEARD.has(page)) return;
  HEARD.add(page);
  APP_OF.set(page, app);
  // Tauri's bridge goes over postMessage for good once one request of a
  // window fails, and from then on no request is seen: its calls reach the
  // ledger only through `invoke`, and a picker never reaches the route that
  // answers it. Said aloud: the intro pass's ledger was empty (2026-12-05).
  page.on("console", (m) => {
    if (/IPC custom protocol failed/.test(m.text()))
      console.log(`▶ ${page.url()}: Tauri's bridge fell back to postMessage, unheard by the ledger`);
  });
  page.on("request", (r: Request) => {
    const cmd = commandOf(r.url());
    if (cmd) app.calls.add(cmd);
  });
  page.on("response", async (r: Response) => {
    const cmd = commandOf(r.url());
    if (!cmd) return;
    const headers = await r.allHeaders().catch(() => ({}) as Record<string, string>);
    if (headers["tauri-response"] === "error") {
      const error = await r.text().catch(() => "");
      app.failed.push({ cmd, error: error.slice(0, 300) });
    }
  });
}
const HEARD = new WeakSet<Page>();
/** Each heard window's app, for `invoke`'s own note in the ledger. */
const APP_OF = new WeakMap<Page, App>();

export const test = base.extend<{ guard: Guard; pickers: Pickers }, { app: App }>({
  app: [
    async ({}, use) => {
      const started = ENV.phase === "intro" ? await startPlain() : null;
      const endpoint = started?.endpoint ?? ENV.cdp;
      if (!endpoint) throw new Error("FREALLY_APP_CDP is not set: run the app leg with `pnpm test:e2e:app`");
      // A worker restarted after a failed test reconnects to the same
      // window; WebView2 sometimes leaves that handshake hanging, so each
      // try gets 15 s and there are three.
      let browser: Browser | null = null;
      for (let attempt = 1; attempt <= 3 && !browser; attempt += 1) {
        browser = await chromium.connectOverCDP(endpoint, { timeout: 15_000 }).catch((error: Error) => {
          if (attempt === 3) throw error;
          return null;
        });
      }
      if (!browser) throw new Error("no DevTools connection to the release app");
      const page = await mainWindow(browser);
      const app: App = {
        browser,
        page,
        answers: [],
        unanswered: [],
        calls: new Set(),
        failed: [],
        stop: () => started?.stop(),
      };
      for (const context of browser.contexts()) {
        for (const other of context.pages()) heard(app, other);
        context.on("page", (other) => heard(app, other));
      }
      // ⛔ Every OS dialog answered here, never the OS's: a queued answer, or
      // a cancel, said to the guard as a picker no test answered.
      await page.route(/^https?:\/\/ipc\.localhost\/plugin(%3A|:)dialog(%7C|\|)/i, async (route) => {
        const cmd = commandOf(route.request().url()) ?? "plugin:dialog";
        let answer: unknown = null;
        if (app.answers.length > 0) answer = app.answers.shift();
        else app.unanswered.push(cmd);
        // A yes/no: since tauri-plugin-dialog 2.8, `window.confirm` asks
        // `plugin:dialog|message` with OkCancel buttons and goes ahead only
        // on "Ok" (a `true` here read as No: found 2026-11-18).
        if (/\|message$/.test(cmd) && typeof answer === "boolean") answer = answer ? "Ok" : "Cancel";
        await route.fulfill({
          status: 200,
          headers: {
            "Content-Type": "application/json",
            "Tauri-Response": "ok",
            "Access-Control-Expose-Headers": "Tauri-Response",
            "Access-Control-Allow-Origin": "*",
          },
          body: JSON.stringify(answer),
        });
      });
      await page.context().addInitScript(doors);
      await page.evaluate(doors);
      await use(app);
      await browser.close().catch(() => {});
      app.stop();
    },
    { scope: "worker" },
  ],

  page: async ({ app }, use) => {
    await app.page.evaluate(doors);
    await use(app.page);
  },

  pickers: async ({ app }, use) => {
    await use({
      answer: async (...answers) => {
        app.answers.push(...answers);
      },
    });
  },

  guard: [
    async ({ app, page }, use, info) => {
      const consoleErrors: string[] = [];
      const pageErrors: string[] = [];
      const allowedConsole: RegExp[] = [];
      const allowedToasts: RegExp[] = [];
      const expected: (string | RegExp)[] = [];
      const onConsole = (m: { type(): string; text(): string }) => {
        if (m.type() === "error") consoleErrors.push(m.text());
      };
      const onPageError = (e: Error) => pageErrors.push(e.message);
      page.on("console", onConsole);
      page.on("pageerror", onPageError);
      app.answers.length = 0;
      app.unanswered.length = 0;
      app.failed.length = 0;
      app.calls.clear();
      await page.evaluate(() => {
        const l = (window as unknown as { __e2eLedger: { worked: string[]; rejections: string[] } }).__e2eLedger;
        l.worked = [];
        l.rejections = [];
      });
      const crashBefore = await invoke<{ pendingCrash: string | null }>(page, "bug_report_context")
        .then((c) => c.pendingCrash)
        .catch(() => null);
      // Who copies Explorer's pastes, as this test found it: a test that leaves
      // it changed sends every later paste another way (2026-12-05: the restart
      // pass's cold paste found "freally", and showed no chooser).
      const copier = () =>
        invoke<{ shell: { pasteEngine: string } }>(page, "get_settings")
          .then((s) => s.shell.pasteEngine)
          .catch(() => null);
      const copierBefore = await copier();

      await use({
        expect: (f) => expected.push(f),
        allowConsole: (l) => allowedConsole.push(l),
        allowToast: (t) => allowedToasts.push(t),
      });

      page.off("console", onConsole);
      page.off("pageerror", onPageError);
      const ledger = await page
        .evaluate(() => (window as unknown as { __e2eLedger: { worked: string[]; rejections: string[] } }).__e2eLedger)
        .catch(() => ({ worked: [] as string[], rejections: [] as string[] }));
      // What this test worked, for the inventory and the coverage check.
      mkdirSync(join(WORKED, ".."), { recursive: true });
      appendFileSync(
        WORKED,
        JSON.stringify({ test: info.title, calls: [...app.calls], worked: [...new Set(ledger.worked)] }) + "\n",
      );
      const toasts = await page
        .locator('.toast[data-kind="error"]')
        .allInnerTexts()
        .catch(() => [] as string[]);
      const copierAfter = await copier();
      const crashAfter = await invoke<{ pendingCrash: string | null }>(page, "bug_report_context")
        .then((c) => c.pendingCrash)
        .catch(() => null);

      const meant = (f: { cmd: string; error: string }) =>
        expected.some((e) => (typeof e === "string" ? e === f.cmd : e.test(f.error) || e.test(f.cmd)));
      const failed = [...app.failed];
      const faults = [
        ...failed.filter((f) => !meant(f)).map((f) => `a bridge call failed: ${f.cmd}: ${f.error}`),
        ...app.unanswered.map((c) => `an OS dialog opened that no test answered (cancelled here): ${c}`),
        ...ledger.rejections
          .filter((r) => !failed.some((f) => meant(f) && r.includes(f.error.replace(/^"|"$/g, ""))))
          .map((r) => `an unhandled rejection: ${r}`),
        ...pageErrors.map((e) => `an uncaught exception: ${e}`),
        ...consoleErrors
          .filter((l) => !allowedConsole.some((a) => a.test(l)))
          .filter((l) => !failed.some((f) => meant(f) && l.includes(f.error.replace(/^"|"$/g, ""))))
          .map((l) => `a console error: ${l}`),
        ...toasts.filter((t) => !allowedToasts.some((a) => a.test(t))).map((t) => `an error toast: ${t}`),
        ...(crashAfter && crashAfter !== crashBefore ? [`the app recorded a crash: ${crashAfter.slice(0, 400)}`] : []),
        ...(copierBefore !== null && copierAfter !== null && copierAfter !== copierBefore
          ? [`the test left Explorer's copier changed: ${copierBefore} → ${copierAfter} (Settings ▸ Shell)`]
          : []),
      ];
      // Dismiss what this test left open, so the next starts at rest: a
      // drawer over a modal needs more than one Escape, and each waits out
      // its move (the longest, a panel's, is 320 ms). Alert dialogs too (a
      // conflict or an error prompt left unanswered by a failed test sat
      // over the window and failed every test after it, 2026-11-17).
      for (let i = 0; i < 3; i += 1) {
        const open = await page
          .locator("aside.drawer, [role=dialog], [role=alertdialog]")
          .count()
          .catch(() => 0);
        if (open === 0) break;
        await page.keyboard.press("Escape").catch(() => {});
        await page.waitForTimeout(400);
      }
      // A job a test left going (a red one stops halfway) is cancelled, so
      // with one job at a time it never holds every copy after it in line
      // (found 2026-11-17: one stuck job failed eleven tests after it). Not
      // the restart pass's own copy, left going on purpose.
      if (!info.title.includes("@relaunch.resume")) {
        const going = await invoke<{ state: string }[]>(page, "list_jobs")
          .then((list) => list.filter((j) => ["running", "pending", "paused"].includes(j.state)).length)
          .catch(() => 0);
        if (going > 0) await invoke(page, "cancel_all").catch(() => {});
      }
      expect(faults, "THE GUARD: what went wrong in the app during this test").toEqual([]);
    },
    { auto: true },
  ],
});

export { expect };

/**
 * The leg's own trees and a destination for one spec. The destination
 * exists, as anything the OS's folder picker returns does.
 */
export function paths(spec: string) {
  mkdirSync(join(ENV.dest, spec), { recursive: true });
  return {
    photos: join(ENV.trees, "Photos"),
    moveMe: join(ENV.trees, "MoveMe"),
    shredMe: join(ENV.trees, "ShredMe"),
    many: join(ENV.trees, "Many"),
    queue: join(ENV.trees, "Queue"),
    slow: join(ENV.trees, "Slow"),
    dest: join(ENV.dest, spec),
  };
}

/** Read one JSON line file (`worked.jsonl`). */
export function readLines<T>(file: string): T[] {
  try {
    return readFileSync(file, "utf8")
      .split(/\r?\n/)
      .filter(Boolean)
      .map((l) => JSON.parse(l) as T);
  } catch {
    return [];
  }
}
