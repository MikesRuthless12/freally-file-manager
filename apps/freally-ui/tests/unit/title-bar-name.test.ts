import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

/**
 * ⛔⛔ THE NAME IN THE TITLE BAR (the owner, 2026-12-04, a fleet rule): *"i need
 * to ensure that i just have the titlebar from now on … keep the titlebar that
 * changes color with the app and keep the name inside the titlebar"*; asked how
 * the name should look, *"Plain text"*, *"like Desktop apps"*.
 *
 * File Manager keeps its native caption, painted in the theme's ground
 * (`caption.rs`), and that caption now draws the window's title, plain text,
 * as any desktop app's does. The family's 3D wordmark, which stood in for the
 * title while the caption drew none (17.5f), is retired: no wordmark anywhere.
 */

const UI = join(__dirname, "..", "..");
const read = (...path: string[]) => readFileSync(join(UI, ...path), "utf8");

function sources(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) return sources(path);
    return /\.(svelte|ts|css)$/.test(name) ? [path] : [];
  });
}

describe("the title bar", () => {
  it("carries the name: the main window's title, which the caption draws", () => {
    const conf = JSON.parse(read("src-tauri", "tauri.conf.json")) as {
      app: { windows: { label?: string; title?: string; hiddenTitle?: boolean }[] };
    };
    const main = conf.app.windows.find((w) => (w.label ?? "main") === "main")!;
    expect(main.title).toBe("Freally File Manager");
    expect(main.hiddenTitle ?? false).toBe(false);
  });

  it("is never told to stop drawing its title (Windows)", () => {
    const caption = read("src-tauri", "src", "caption.rs").replace(/\/\/.*$/gm, "");
    expect(caption).not.toMatch(/flags:\s*WTNCA_NODRAWCAPTION/);
    expect(caption).toMatch(/flags:\s*0\b/);
  });
});

describe("the window", () => {
  it("holds no wordmark", () => {
    const left = sources(join(UI, "src")).filter((path) => {
      const text = readFileSync(path, "utf8");
      return /Wordmark\.svelte|class="wordmark|\.wordmark__/.test(text);
    });
    expect(left.map((p) => p.slice(UI.length + 1))).toEqual([]);
  });
});
