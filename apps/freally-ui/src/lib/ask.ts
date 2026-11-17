/**
 * Ask the person to confirm, and wait for the answer.
 *
 * ⛔ Always awaited. In the release app Tauri's dialog plugin replaces
 * `window.confirm` with an async function (tauri-plugin-dialog's init
 * script: `window.confirm = async function …`), so it returns a Promise,
 * and a Promise is always truthy: a bare `if (!confirm(…)) return;` went
 * ahead before the person answered (found 2026-11-16 by the app leg).
 * In a browser, `window.confirm` answers at once; both are handled here.
 * `tests/unit/ask.test.ts` holds that nothing else asks.
 */
export async function askConfirm(message: string): Promise<boolean> {
  const answer = await Promise.resolve(window.confirm(message) as unknown as boolean | Promise<boolean>);
  return answer === true;
}
