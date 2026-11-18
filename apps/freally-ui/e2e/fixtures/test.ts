/**
 * Extended Playwright test fixture.
 *
 * Boots every spec with the Tauri IPC shim already installed and
 * exposes a `tauri` handle that lets tests register invoke
 * responders, dispatch events, and inspect the call log without
 * dropping into raw `page.evaluate()` boilerplate.
 *
 * Usage:
 *
 * ```ts
 * import { expect, test } from "./fixtures/test";
 *
 * test("Drop Stack lights up after a drop", async ({ page, tauri }) => {
 *   await tauri.handle("start_copy", () => [42]);
 *   await tauri.handle("globals", () => ({ ... }));
 *   await page.goto("/");
 *   await tauri.emit("drop-received", { paths: ["/tmp/foo.bin"] });
 *   await expect(page.getByRole("dialog")).toBeVisible();
 * });
 * ```
 *
 * The `tauri` fixture is auto-reset between tests, so handlers and
 * the call log don't leak. See `apps/freally-ui/e2e/README.md` for
 * the design notes and the deferred true-end-to-end tauri-driver
 * path.
 */

import { test as base, expect, type Page } from "@playwright/test";
import { fileURLToPath } from "node:url";
import { dirname, resolve } from "node:path";
import { readFileSync, existsSync } from "node:fs";

import type {
  FreallyE2EHandle,
  InvokeHandler,
  InvokeRecord,
} from "./tauri-shim";
import { fullSettings } from "./settings";

/**
 * ⛔ A picture of a panel never carries the fleet cursor (`src/cursor-kit`):
 * every screenshot that is not about the cursor passes this as its `style`,
 * so the ring a click left behind is not in the frame.
 */
export const NO_CURSOR = ".freally-cursor { display: none !important; }";

const __filename = fileURLToPath(import.meta.url);
const __dirname = dirname(__filename);
// fixtures/ → e2e/ → freally-ui/ → apps/ → repo root
const REPO_ROOT = resolve(__dirname, "../../../..");

// Mirror of the Rust-side i18n parser: collects `key = value` pairs,
// skipping comments / continuations / attributes. Loaded once per
// worker so every test sees the real en + locale strings without
// re-reading the .ftl files on every page.
const TRANSLATION_LOCALES = [
  "en", "es", "zh-CN", "hi", "ar", "pt-BR", "ru", "ja", "de",
  "fr", "ko", "it", "tr", "vi", "pl", "nl", "id", "uk",
] as const;
type LocaleCode = (typeof TRANSLATION_LOCALES)[number];

const translationCache: Record<string, Record<string, string>> = {};
export const ALL_LOCALES = TRANSLATION_LOCALES;
export function translationsFor(locale: string): Record<string, string> {
  return loadTranslations(locale);
}
function loadTranslations(locale: string): Record<string, string> {
  if (translationCache[locale]) return translationCache[locale];
  const path = resolve(REPO_ROOT, "locales", locale, "freally.ftl");
  if (!existsSync(path)) {
    translationCache[locale] = {};
    return {};
  }
  const out: Record<string, string> = {};
  for (const raw of readFileSync(path, "utf8").split(/\r?\n/)) {
    if (!raw.length) continue;
    const first = raw[0];
    if (first === " " || first === "\t" || first === "." || first === "*" ||
        first === "[" || first === "}" || first === "#") continue;
    const eq = raw.indexOf("=");
    if (eq < 0) continue;
    const key = raw.slice(0, eq).trim();
    if (!key) continue;
    out[key] = raw.slice(eq + 1).trim();
  }
  translationCache[locale] = out;
  return out;
}
// Pre-warm the en bundle since every page boot needs it.
loadTranslations("en");

declare global {
  interface Window {
    __freally_e2e__?: FreallyE2EHandle;
  }
}

/**
 * Public surface of the `tauri` test fixture. All methods round-trip
 * through `page.evaluate()` so the call sites stay readable in the
 * specs.
 */
export interface TauriFixture {
  /**
   * Register a handler for a single Tauri command. Replaces any
   * previously installed handler for the same name. The handler can
   * return a value or a promise; Tauri's `invoke()` resolves to it.
   */
  handle: (
    cmd: string,
    handler: (args: Record<string, unknown> | undefined) => unknown,
  ) => Promise<void>;

  /**
   * Bulk-register a stable set of handlers in one round-trip. Useful
   * for the "default" set of IPC responders most tests need
   * (globals, list_jobs, get_settings, etc.).
   */
  handles: (
    map: Record<
      string,
      (args: Record<string, unknown> | undefined) => unknown
    >,
  ) => Promise<void>;

  /**
   * Dispatch a Tauri event to whatever listeners the UI has
   * registered. Returns the number of listeners that received it
   * (0 means nobody was listening, which is usually a test bug).
   */
  emit: (event: string, payload: unknown) => Promise<number>;

  /** Read-only view of every invoke() the page has made so far. */
  calls: () => Promise<InvokeRecord[]>;

  /** Calls filtered to a single command name, in order. */
  callsFor: (cmd: string) => Promise<InvokeRecord[]>;

  /** Wait until at least one invoke() of the named command has fired. */
  waitForCall: (cmd: string, timeoutMs?: number) => Promise<InvokeRecord>;

  /** Set the default handler used when no specific handler matches. */
  setDefault: (
    handler: (args: Record<string, unknown> | undefined) => unknown,
  ) => Promise<void>;

  /**
   * Register a handler that returns a static JSON-serializable value
   * — useful when the value is built from helpers in Node (e.g.
   * `fullSettings({...})`) since `handle()` / `handles()` can't
   * close over Node-side scope (function bodies are stringified
   * and re-evaluated in the page context).
   */
  handleValue: (cmd: string, value: unknown) => Promise<void>;
}

interface Fixtures {
  tauri: TauriFixture;
}

export const test = base.extend<Fixtures>({
  tauri: async ({ page }, use) => {
    // Install the shim before any of the page's own scripts run.
    // The shim body has to be a plain inline function — `path` mode
    // would feed Playwright a TypeScript source it can't parse, and
    // we want zero build step in the e2e harness.
    await page.addInitScript(() => {
      if ((window as unknown as { __freally_e2e__?: unknown }).__freally_e2e__) return;

      const handlers = new Map<string, (args: Record<string, unknown> | undefined) => unknown | Promise<unknown>>();
      const callbacks = new Map<number, (response: unknown) => void>();
      const calls: { cmd: string; args: Record<string, unknown> | undefined; at: number }[] = [];
      const listenersByEvent = new Map<string, Set<number>>();
      let nextCallbackId = 1;
      let defaultHandler: ((args: Record<string, unknown> | undefined) => unknown | Promise<unknown>) | null = () => undefined;

      const transformCallback = (callback: (response: unknown) => void, once?: boolean): number => {
        const id = nextCallbackId++;
        if (once) {
          callbacks.set(id, (response: unknown) => {
            callbacks.delete(id);
            callback(response);
          });
        } else {
          callbacks.set(id, callback);
        }
        return id;
      };

      const invoke = async (cmd: string, args?: Record<string, unknown>): Promise<unknown> => {
        calls.push({ cmd, args, at: Date.now() });
        if (cmd === "plugin:event|listen" && args) {
          const event = args.event as string | undefined;
          const handlerId = args.handler as number | undefined;
          if (typeof event === "string" && typeof handlerId === "number") {
            let set = listenersByEvent.get(event);
            if (!set) {
              set = new Set();
              listenersByEvent.set(event, set);
            }
            set.add(handlerId);
            return handlerId;
          }
        }
        if (cmd === "plugin:event|unlisten" && args) {
          const event = args.event as string | undefined;
          const handlerId = args.eventId as number | undefined;
          if (typeof event === "string" && typeof handlerId === "number") {
            listenersByEvent.get(event)?.delete(handlerId);
            callbacks.delete(handlerId);
          }
          return undefined;
        }
        const handler = handlers.get(cmd) ?? defaultHandler;
        if (!handler) {
          throw new Error("[freally e2e] no handler for invoke('" + cmd + "')");
        }
        // The default handler is told the command too (a list where a list is meant).
        return await (handler as (a: typeof args, c: string) => unknown)(args, cmd);
      };

      // Tauri's event plugin keeps its own internals beside the bridge: an
      // unlisten (a dialog closing) calls into them (WebKit's guard caught
      // the missing piece, 2026-11-18).
      (window as unknown as { __TAURI_EVENT_PLUGIN_INTERNALS__: unknown }).__TAURI_EVENT_PLUGIN_INTERNALS__ = {
        unregisterListener: (event: string, eventId: number) => {
          listenersByEvent.get(event)?.delete(eventId);
          callbacks.delete(eventId);
        },
      };
      (window as unknown as { __TAURI_INTERNALS__: unknown }).__TAURI_INTERNALS__ = {
        invoke,
        transformCallback,
        metadata: {
          currentWindow: { label: "main" },
          currentWebview: { label: "main" },
        },
        convertFileSrc: (filePath: string) => filePath,
        runtimeAuthToken: "freally-e2e-shim",
      };

      (window as unknown as { __freally_e2e__: unknown }).__freally_e2e__ = {
        setHandler(cmd: string, handler: (args: Record<string, unknown> | undefined) => unknown | Promise<unknown>) {
          handlers.set(cmd, handler);
        },
        setHandlerIfMissing(cmd: string, handler: (args: Record<string, unknown> | undefined) => unknown | Promise<unknown>) {
          if (!handlers.has(cmd)) handlers.set(cmd, handler);
        },
        clearHandler(cmd: string) {
          handlers.delete(cmd);
        },
        reset() {
          handlers.clear();
          callbacks.clear();
          listenersByEvent.clear();
          calls.length = 0;
          nextCallbackId = 1;
          defaultHandler = () => undefined;
        },
        emit(event: string, payload: unknown) {
          const set = listenersByEvent.get(event);
          if (!set) return;
          const message = { event, id: 0, payload };
          for (const id of set) {
            const cb = callbacks.get(id);
            cb?.(message);
          }
        },
        calls() {
          return calls.slice();
        },
        listenerCount(event: string) {
          return listenersByEvent.get(event)?.size ?? 0;
        },
        setDefaultHandler(handler: (args: Record<string, unknown> | undefined) => unknown | Promise<unknown>) {
          defaultHandler = handler;
        },
      };
    });

    // Real en translations preloaded into every page so `t(...)`
    // calls hit actual strings rather than the `{key}` placeholder.
    // Tests that exercise locale switching can override the
    // `translations` handler per test.
    const enTranslations = loadTranslations("en");
    // Per-test default handlers cover the boot path so a spec
    // that only asserts on, say, the drop-stack flow doesn't have
    // to pre-register `globals`, `list_jobs`, etc. Specs that need
    // a different shape override these by name.
    await page.addInitScript((seed: { en: Record<string, string>; settings: unknown }) => {
      const reg = window.__freally_e2e__ as unknown as {
        setHandler: (cmd: string, h: (args: Record<string, unknown> | undefined) => unknown) => void;
        setHandlerIfMissing: (cmd: string, h: (args: Record<string, unknown> | undefined) => unknown) => void;
        setDefaultHandler: (h: (args: Record<string, unknown> | undefined) => unknown) => void;
      } | undefined;
      if (!reg) return;
      const noop = () => undefined;
      // Stash the en bundle so the default `translations` handler
      // can serve it; tests that override `translations` for non-en
      // locales just re-register their own handler.
      const enBundle = seed.en;
      // `setHandlerIfMissing` is the right primitive here: this init
      // script re-runs on every navigation, but a test may have
      // already registered overrides via `tauri.handles({...})` on
      // the about:blank page. Using `setHandler` would clobber those
      // overrides on `page.goto("/")` — surfaced as IPC mocks that
      // silently revert to the default value mid-test.
      reg.setHandlerIfMissing("globals", () => ({
        state: "idle",
        activeJobs: 0,
        queuedJobs: 0,
        pausedJobs: 0,
        failedJobs: 0,
        succeededJobs: 0,
        bytesDone: 0,
        bytesTotal: 0,
        rateBps: 0,
        etaSeconds: null,
        errors: 0,
      }));
      reg.setHandlerIfMissing("list_jobs", () => []);
      reg.setHandlerIfMissing("error_log", () => []);
      reg.setHandlerIfMissing("history_search", () => []);
      reg.setHandlerIfMissing("history_totals", () => ({
        bytes: 0,
        files: 0,
        jobs: 0,
        avgRateBps: 0,
        peakRateBps: 0,
      }));
      reg.setHandlerIfMissing("history_daily", () => []);
      reg.setHandlerIfMissing("available_locales", () => [
        "en", "es", "zh-CN", "hi", "ar", "pt-BR", "ru", "ja", "de",
        "fr", "ko", "it", "tr", "vi", "pl", "nl", "id", "uk",
      ]);
      reg.setHandlerIfMissing("system_locale", () => "en");
      reg.setHandlerIfMissing("translations", (args) => {
        const locale = (args?.locale as string | undefined) ?? "en";
        return locale === "en" ? enBundle : {};
      });
      // Absorb the first-run EULA gate the same way the mobile
      // onboarding modal is absorbed below — e2e specs test the main
      // UI, not the gate.
      reg.setHandlerIfMissing("eula_status", () => ({
        version: "e2e",
        text: "# End User License Agreement\n(e2e fixture)",
        accepted: true,
      }));
      // `fullSettings()` is the single source of truth for a complete
      // `SettingsDto` — 12 specs already build their overrides from it.
      // Inlining a second copy here let the two drift: the inline one
      // used `general.locale` (the DTO field is `language`) and omitted
      // `server.s3`, and it was missing shell / secureDelete / safety /
      // advanced / filters / updater outright. A pane that reads a
      // missing branch throws mid-render, and Svelte leaves the
      // *previous* pane's DOM on screen — so a spec that opens Filters
      // and asserts on what it finds is really asserting against
      // Transfer, and passes.
      // The value itself, carried in: a handler body is sent into the page,
      // where `fullSettings` does not exist (every boot's first read threw
      // "fullSettings is not defined" until 2026-11-18, the WebKit leg's
      // guard the first to notice).
      const settings = seed.settings;
      reg.setHandlerIfMissing("get_settings", () => settings);
      reg.setHandlerIfMissing("pending_resumes", () => []);
      reg.setHandlerIfMissing("plugin:dialog|open", () => null);
      // Build 3 (FFM-M17–M24) added these to the boot and
      // settings-open paths. Without them the shim's `undefined`
      // reaches the panes and the Settings modal never leaves
      // "Loading settings…", which is what stranded 11 specs.
      reg.setHandlerIfMissing("portable_status", () => ({
        portable: false,
        dataRoot: "/tmp/freally-e2e",
        osIntegrationAllowed: true,
        osKeychainAllowed: true,
      }));
      reg.setHandlerIfMissing("autostart_status", () => ({
        enabled: false,
        supported: true,
        reasonKey: "",
      }));
      reg.setHandlerIfMissing("tasks_list", () => []);
      reg.setHandlerIfMissing("queue_list", () => []);
      reg.setHandlerIfMissing("queue_get_pinned", () => []);
      reg.setHandlerIfMissing("current_shape_rate", () => null);
      reg.setHandlerIfMissing("active_cloud_transfer_count", () => 0);
      reg.setHandlerIfMissing("mobile_onboarding_qr", () => ({
        url: "http://localhost:1420/pwa",
        qrPngBase64: "",
      }));
      // Build 4 (Phases 51-53). The Settings modal's Collaboration tab
      // fires `merge_ffmpeg_status`, `merge_ffmpeg_prefs_get` and
      // `collab_roster` the moment it opens, and the shim answers an
      // unregistered command with `undefined`. An `undefined` reaching
      // a pane is indistinguishable from a product bug — it renders as
      // a stuck "Loading settings…" or throws mid-render and leaves the
      // *previous* pane's DOM on screen. That is precisely what
      // stranded 50 specs when Build 3 landed; these defaults keep the
      // same thing from happening again.
      reg.setHandlerIfMissing("collab_roster", () => ({
        initialized: false,
        epoch: 0,
        members: [],
        revoked: [],
      }));
      reg.setHandlerIfMissing("collab_generate_identity", () => [
        "AGE-SECRET-KEY-1E2ETESTONLYNOTAREALKEY000000000000000000000000000000000",
        "age1e2etestonlynotarealkey00000000000000000000000000000000000",
      ]);
      reg.setHandlerIfMissing("collab_sas", () => "123 456 789 012 345");
      reg.setHandlerIfMissing("merge_ffmpeg_status", () => ({
        available: false,
        path: null,
        version: null,
      }));
      reg.setHandlerIfMissing("merge_ffmpeg_prefs_get", () => ({
        enabled: false,
        path: "",
      }));
      reg.setHandlerIfMissing("bug_report_context", () => ({
        version: "1.0.0",
        os: "windows",
        arch: "x86_64",
        hasCrash: false,
      }));
      reg.setHandlerIfMissing("bug_report_pending", () => null);
      reg.setHandlerIfMissing("list_conflict_profiles", () => ({ names: [], active: null }));
      reg.setDefaultHandler(noop);
    }, { en: enTranslations, settings: fullSettings() });

    const fixture: TauriFixture = {
      async handle(cmd, handler) {
        const fnSrc = handler.toString();
        await page.evaluate(
          ({ cmd, fnSrc }) => {
            // Reconstitute the function in the page context.
            const fn = new Function("args", `return (${fnSrc})(args);`) as InvokeHandler;
            window.__freally_e2e__?.setHandler(cmd, fn);
          },
          { cmd, fnSrc },
        );
      },
      async handles(map) {
        const entries = Object.entries(map).map(([cmd, fn]) => ({
          cmd,
          fnSrc: fn.toString(),
        }));
        await page.evaluate((entries) => {
          for (const { cmd, fnSrc } of entries) {
            const fn = new Function("args", `return (${fnSrc})(args);`) as InvokeHandler;
            window.__freally_e2e__?.setHandler(cmd, fn);
          }
        }, entries);
      },
      async emit(event, payload) {
        return await page.evaluate(
          ({ event, payload }) => {
            const reg = window.__freally_e2e__;
            if (!reg) return 0;
            const before = reg.listenerCount(event);
            reg.emit(event, payload);
            return before;
          },
          { event, payload },
        );
      },
      async calls() {
        return await page.evaluate(() => window.__freally_e2e__?.calls() ?? []);
      },
      async callsFor(cmd) {
        return await page.evaluate(
          (cmd) =>
            (window.__freally_e2e__?.calls() ?? []).filter(
              (r: InvokeRecord) => r.cmd === cmd,
            ),
          cmd,
        );
      },
      async waitForCall(cmd, timeoutMs = 5000) {
        const handle = await page.waitForFunction(
          (cmd) => {
            const calls = window.__freally_e2e__?.calls() ?? [];
            return calls.find((r: InvokeRecord) => r.cmd === cmd) ?? null;
          },
          cmd,
          { timeout: timeoutMs },
        );
        return (await handle.jsonValue()) as InvokeRecord;
      },
      async setDefault(handler) {
        const fnSrc = handler.toString();
        await page.evaluate((fnSrc) => {
          const fn = new Function("args", `return (${fnSrc})(args);`) as InvokeHandler;
          window.__freally_e2e__?.setDefaultHandler(fn);
        }, fnSrc);
      },
      async handleValue(cmd, value) {
        await page.evaluate(
          ({ cmd, value }) => {
            const v = value;
            window.__freally_e2e__?.setHandler(cmd, () => v);
          },
          { cmd, value },
        );
      },
    };

    await use(fixture);

    // Reset between tests so handler state doesn't bleed across
    // specs in the same worker.
    await resetSafely(page);
  },
});

async function resetSafely(page: Page): Promise<void> {
  if (page.isClosed()) return;
  try {
    await page.evaluate(() => window.__freally_e2e__?.reset());
  } catch {
    // Page may have navigated to about:blank during teardown; the
    // reset is best-effort.
  }
}

export { expect };

/**
 * Settings saves nothing until Apply or OK (roadmap 17.5v, the fleet's
 * rule): a spec that changes a setting and waits for `update_settings`
 * presses the open Settings dialog's Apply first.
 */
export async function applySettings(page: import("@playwright/test").Page): Promise<void> {
  const sheet = page.getByRole("dialog").filter({ hasText: /settings/i }).first();
  await sheet.getByRole("button", { name: "Apply", exact: true }).click();
}
