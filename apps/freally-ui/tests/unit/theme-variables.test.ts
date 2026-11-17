import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

/**
 * Every colour a component asks the theme for, the theme has, in both
 * themes.
 *
 * Found by the owner (2026-11-17: "there was one modal you went to where
 * the text was light colored and it didn't show all the options"): the
 * Sync drawer, the repository wizard, the Task center and the resume
 * prompt asked for `--text`, `--input-bg`, `--button-bg` … which no theme
 * defined, so their own fallbacks (picked for a dark window: white text,
 * black inputs) painted the light theme white on white. A name the theme
 * never defines is a colour that cannot follow it.
 */

const SRC = join(__dirname, "..", "..", "src");
const read = (p: string) => readFileSync(p, "utf8");

function files(dir: string, out: string[] = []): string[] {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) files(path, out);
    else if (/\.(svelte|css)$/.test(name)) out.push(path);
  }
  return out;
}

/** The custom properties set inside the first block that starts with `selector`. */
function block(source: string, selector: string): Set<string> {
  const at = source.indexOf(selector);
  if (at < 0) throw new Error(`no ${selector} block`);
  const body = source.slice(source.indexOf("{", at) + 1, source.indexOf("}", at));
  return new Set([...body.matchAll(/(--[a-z0-9-]+)\s*:/g)].map((m) => m[1]));
}

/** Set by the element itself (`style="--x: …"`), by a kit, or by the cursor. */
const NOT_THEME = new Set(["--x", "--y", "--ring-size", "--freally-cursor-color"]);

describe("the theme", () => {
  const app = read(join(SRC, "App.svelte"));
  const everywhere = block(app, ":root {");
  const dark = block(app, ':global(html[data-theme="dark"])');
  const light = block(app, ':global(html:not([data-theme="dark"]))');
  // The kits' own tokens follow the theme by themselves.
  const kits = new Set(
    files(SRC)
      .filter((f) => /ui-kit|plot-kit|cursor-kit/.test(f))
      .flatMap((f) => [...read(f).matchAll(/(--[a-z0-9-]+)\s*:/g)].map((m) => m[1])),
  );

  it("defines every colour, font and surface a component asks for, in both themes", () => {
    const missing = new Map<string, Set<string>>();
    for (const file of files(join(SRC, "lib")).filter((f) => !/ui-kit|plot-kit|cursor-kit/.test(f))) {
      const source = read(file);
      const style = source.slice(Math.max(0, source.indexOf("<style")));
      const own = new Set([...source.matchAll(/(--[a-z0-9-]+)\s*:/g)].map((m) => m[1]));
      const isThemed = (name: string) => everywhere.has(name) || (dark.has(name) && light.has(name));
      for (const [, name, fallback] of style.matchAll(/var\(\s*(--[a-z0-9-]+)\s*(?:,\s*([^;]*))?/g)) {
        if (isThemed(name) || kits.has(name) || own.has(name) || NOT_THEME.has(name)) continue;
        // An optional override whose fallback is itself the theme's
        // (`var(--header-bg, var(--surface))`) follows the theme already.
        const inner = fallback?.match(/^var\(\s*(--[a-z0-9-]+)/)?.[1];
        if (inner && isThemed(inner)) continue;
        if (!missing.has(name)) missing.set(name, new Set());
        missing.get(name)!.add(file.slice(SRC.length + 1).replace(/\\/g, "/"));
      }
    }
    expect(
      [...missing].map(([name, where]) => `${name} (${[...where].join(", ")})`),
      "asked for, never defined: the component's own fallback paints one theme only",
    ).toEqual([]);
  });
});
