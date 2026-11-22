/**
 * Tauri 2.x IPC shim, browser-side.
 *
 * The actual install runs as an inline `addInitScript()` callback in
 * `fixtures/test.ts` so the browser doesn't try to parse this file's
 * TypeScript syntax. This file keeps the shared type declarations.
 *
 * Why a browser shim instead of `tauri-driver` against the real
 * binary?
 *
 * - The canonical Tauri 2.x WebDriver harness pairs with
 *   WebdriverIO, not Playwright (Playwright doesn't speak the
 *   classic WebDriver protocol). Wiring Playwright into a real
 *   tauri-driver bridge is a research project; the docs/E2E.md
 *   "deferred work" section spells out the path.
 * - Frontend coverage of the §4 golden path checkboxes — clicks,
 *   modals, drop-stack drags, IPC payload shapes — is what's
 *   tractable today, and the IPC mock makes it deterministic.
 *   The Rust side is exercised by the per-crate smoke tests
 *   (`cargo test -p <crate>`); this harness covers the half that
 *   sits above the IPC boundary.
 */

export interface InvokeRecord {
  cmd: string;
  args: Record<string, unknown> | undefined;
  at: number;
}

export type InvokeHandler = (
  args: Record<string, unknown> | undefined,
) => unknown | Promise<unknown>;

export interface FreallyE2EHandle {
  /** Register or replace the handler for a single Tauri command. */
  setHandler: (cmd: string, handler: InvokeHandler) => void;
  /** Remove a registered handler so a later call falls back to the default. */
  clearHandler: (cmd: string) => void;
  /** Wipe every handler — called between tests. */
  reset: () => void;
  /** Dispatch a Tauri event to whatever listeners the UI registered. */
  emit: (event: string, payload: unknown) => void;
  /** Read-only view of every invoke() that's fired since the last reset. */
  calls: () => InvokeRecord[];
  /** Number of registered listeners for the named event. Useful as a sanity probe. */
  listenerCount: (event: string) => number;
  /** Default handler fired when no specific one is registered. */
  setDefaultHandler: (handler: InvokeHandler) => void;
}
