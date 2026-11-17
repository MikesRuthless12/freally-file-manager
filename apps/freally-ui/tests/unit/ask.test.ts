import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";

import { afterEach, describe, expect, it, vi } from "vitest";

import { askConfirm } from "../../src/lib/ask";

/**
 * "Are you sure?" waits for the answer (found 2026-11-16 by the app leg).
 * In the release app Tauri's dialog plugin replaces `window.confirm` with
 * an async function (tauri-plugin-dialog's init script), so it returns a
 * Promise, which is always truthy: every bare `if (!confirm(…)) return;`
 * went ahead before the person answered. Delete to Trash, Reset to
 * defaults, Remove sync pair, Clear Drop Stack, the repository repair and
 * the certificate's signing question all did.
 */

const SRC = join(__dirname, "..", "..", "src");

function sources(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) return /-kit$/.test(name) ? [] : sources(path);
    return /\.(svelte|ts)$/.test(name) ? [path] : [];
  });
}

afterEach(() => vi.unstubAllGlobals());

describe("asking to confirm", () => {
  it("waits for the app's dialog, whose confirm answers later", async () => {
    vi.stubGlobal("confirm", vi.fn(() => Promise.resolve(false)));
    expect(await askConfirm("Delete?")).toBe(false);
    vi.stubGlobal("confirm", vi.fn(() => Promise.resolve(true)));
    expect(await askConfirm("Delete?")).toBe(true);
  });

  it("works with a browser's own confirm, which answers at once", async () => {
    vi.stubGlobal("confirm", vi.fn(() => false));
    expect(await askConfirm("Delete?")).toBe(false);
    vi.stubGlobal("confirm", vi.fn(() => true));
    expect(await askConfirm("Delete?")).toBe(true);
  });

  it("is the only way the interface asks: no bare confirm() is left", () => {
    const bare = sources(SRC)
      .filter((f) => !f.endsWith(join("lib", "ask.ts")))
      .flatMap((f) =>
        readFileSync(f, "utf8")
          .split(/\r?\n/)
          .map((line, i) => ({ line, at: `${f.slice(SRC.length + 1)}:${i + 1}` }))
          .filter(({ line }) => /(^|[^\w.])(window\.)?confirm\(/.test(line) && !/function confirm|onclick=\{confirm\}|confirm\(\)/.test(line)),
      )
      .map(({ at }) => at);
    expect(bare).toEqual([]);
  });
});
