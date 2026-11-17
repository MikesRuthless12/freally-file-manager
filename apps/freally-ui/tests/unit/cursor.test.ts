import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import {
  cursorKind,
  DOT,
  follow,
  HOVER,
  LINE,
  mountCursor,
  PRESS,
  PRESS_MIN_MS,
  reachOf,
  RING,
} from "../../src/cursor-kit/cursor.js";

/**
 * ⛔ The fleet's cursor (`src/cursor-kit`, synced from `Freally Bugs/cursor-kit`;
 * the owner, 2026-10-23, and again 2026-11-16: *"ensure that all my apps have
 * the same mouse cursor as "Freally Oscillate" and "Freally MIDI Master""*): a
 * ring with a dot at its heart, trailing the way the pointer goes, a little
 * bigger over something to press, a little smaller while pressed, and only
 * where the cursor would be the arrow or the hand. Freally Flipcopy's
 * `src/lib/cursor.test.ts` is the reference this follows.
 */

const SRC = join(__dirname, "..", "..", "src");
/** The kits are synced bytes, not this app's code. */
const KITS = /[\\/](cursor-kit|ui-kit|plot-kit)[\\/]/;

function filesUnder(dir: string, pattern: RegExp): string[] {
  const out: string[] = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) out.push(...filesUnder(path, pattern));
    else if (pattern.test(entry.name)) out.push(path);
  }
  return out;
}

const withoutComments = (css: string) => css.replace(/\/\*[\s\S]*?\*\//g, "");

/** Every stylesheet this app writes: its `.css` files and its components' `<style>` blocks. */
function ownStylesheets(): { file: string; css: string }[] {
  const sheets: { file: string; css: string }[] = [];
  for (const file of filesUnder(SRC, /\.(css|svelte)$/)) {
    if (KITS.test(file)) continue;
    const text = readFileSync(file, "utf8");
    if (file.endsWith(".css")) {
      sheets.push({ file, css: withoutComments(text) });
      continue;
    }
    for (const block of text.matchAll(/<style[^>]*>([\s\S]*?)<\/style>/g))
      sheets.push({ file, css: withoutComments(block[1]) });
  }
  return sheets;
}

describe("what the ring stands in for", () => {
  it("the arrow and the hand, nothing else", () => {
    for (const arrow of ["", "none", "default"]) expect(cursorKind(arrow, false)).toBe("arrow");
    expect(cursorKind("auto", false)).toBe("arrow");
    expect(cursorKind("pointer", false)).toBe("hand");
    // a rule the ring took over asks for none, and says it was the hand or the arrow
    expect(cursorKind("none", false, "hand")).toBe("hand");
    expect(cursorKind("none", false, "arrow")).toBe("arrow");
    expect(cursorKind("not-allowed", false, "hand")).toBe("native");
  });

  it("every cursor that means something stays the system's", () => {
    for (const meant of [
      "not-allowed",
      "grab",
      "grabbing",
      "col-resize",
      "row-resize",
      "ns-resize",
      "ew-resize",
      "crosshair",
      "move",
      "text",
      "wait",
    ])
      expect(cursorKind(meant, false)).toBe("native");
    // where typing goes (the rename field, a path box), `auto` is the text cursor
    expect(cursorKind("auto", true)).toBe("native");
  });

  it("every cursor File Manager's own stylesheets ask for, but the arrow and the hand, stays", () => {
    const asked = new Set<string>();
    for (const { css } of ownStylesheets())
      for (const m of css.matchAll(/(?<![-\w])cursor\s*:\s*([^;!}]+)/g)) asked.add(m[1].trim());
    // a control that refuses a press, and a row being dragged
    for (const known of ["not-allowed", "grabbing"]) expect(asked).toContain(known);
    for (const value of asked) {
      if (["default", "pointer", "auto", "inherit", "none"].includes(value)) continue;
      expect(cursorKind(value, false), value).toBe("native");
    }
  });
});

describe("its ink", () => {
  it("is Freally green from the UI kit's tokens, in both themes, never the sites' fallback", () => {
    const css = readFileSync(join(SRC, "cursor-kit", "cursor.css"), "utf8");
    expect(css).toMatch(/var\(\s*--color-primary-ink\b/);
    const theme = withoutComments(readFileSync(join(SRC, "ui-kit", "theme.css"), "utf8"));
    const dark = theme.slice(theme.indexOf(":root[data-theme='dark']"), theme.indexOf(":root[data-theme='light']"));
    const light = theme.slice(theme.indexOf(":root[data-theme='light']"));
    expect(dark).toMatch(/--color-primary-ink:\s*#79d920/);
    expect(light).toMatch(/--color-primary-ink:\s*#2d6a06/);
  });

  it("both windows load the tokens, then the cursor, and mount it before their first render", () => {
    for (const entry of ["main.ts", "dropstack-main.ts"]) {
      const code = readFileSync(join(SRC, entry), "utf8");
      const tokens = code.indexOf('"./ui-kit/theme.css"');
      const look = code.indexOf('"./cursor-kit/cursor.css"');
      const mounted = code.indexOf("mountCursor(");
      const rendered = code.search(/\bmount\(\s*\w+\s*,/);
      expect(tokens, `${entry} imports the UI kit's tokens`).toBeGreaterThan(-1);
      expect(look, `${entry} imports the cursor's look`).toBeGreaterThan(tokens);
      expect(mounted, `${entry} mounts the cursor`).toBeGreaterThan(-1);
      expect(rendered, `${entry} renders its window`).toBeGreaterThan(mounted);
    }
  });
});

describe("the trail", () => {
  it("moving down and left, the dot sits in the ring's lower left", () => {
    const ring = follow({ x: 0, y: 0 }, { x: -100, y: 100 }, 16, reachOf(1));
    // the ring lags up and to the right of the dot …
    expect(ring.x).toBeGreaterThan(-100);
    expect(ring.y).toBeLessThan(100);
    // … and moving up and right, the other way
    const back = follow({ x: 0, y: 0 }, { x: 100, y: -100 }, 16, reachOf(1));
    expect(back.x).toBeLessThan(100);
    expect(back.y).toBeGreaterThan(-100);
  });

  it("never lets the dot out of the ring, at any size", () => {
    for (const scale of [1, HOVER, PRESS, HOVER * PRESS]) {
      const reach = reachOf(scale);
      let ring = { x: 0, y: 0 };
      for (let i = 0; i < 200; i += 1) {
        const dot = { x: Math.sin(i) * 400, y: Math.cos(i * 1.7) * 300 };
        ring = follow(ring, dot, 16, reach);
        expect(Math.hypot(ring.x - dot.x, ring.y - dot.y)).toBeLessThanOrEqual(reach + 1e-9);
      }
      expect(reach + DOT / 2 + LINE).toBeLessThanOrEqual((RING * scale) / 2 + 1e-9);
    }
  });
});

describe("on the page", () => {
  let frames: FrameRequestCallback[] = [];
  let clock = 0;
  let unmount = () => {};
  const raf = window.requestAnimationFrame;
  const caf = window.cancelAnimationFrame;

  const box = () => document.querySelector(".freally-cursor")!;
  const html = document.documentElement;
  const HIDE = "data-freally-cursor-hide";

  /** Runs the frames asked for, `ms` apart, until none is asked. */
  function settle(ms = 16, most = 100) {
    for (let i = 0; i < most && frames.length > 0; i += 1) {
      clock += ms;
      const due = frames;
      frames = [];
      for (const frame of due) frame(clock);
    }
  }

  function at(el: Element, x = 50, y = 50, pointerType?: string) {
    const e = new MouseEvent("pointermove", { bubbles: true, clientX: x, clientY: y });
    if (pointerType) Object.defineProperty(e, "pointerType", { value: pointerType });
    el.dispatchEvent(e);
  }

  function made(markup: string): HTMLElement {
    const host = document.createElement("div");
    host.innerHTML = markup;
    document.body.append(host);
    return host.firstElementChild as HTMLElement;
  }

  beforeEach(() => {
    vi.useFakeTimers();
    frames = [];
    clock = 0;
    window.requestAnimationFrame = (cb) => frames.push(cb);
    window.cancelAnimationFrame = () => {};
    unmount = mountCursor({ reducedMotion: () => false });
  });

  afterEach(() => {
    unmount();
    document.body.replaceChildren();
    window.requestAnimationFrame = raf;
    window.cancelAnimationFrame = caf;
    vi.useRealTimers();
  });

  it("puts one overlay on the body, hidden until a mouse moves, and the arrow already gone", () => {
    expect(document.querySelectorAll(".freally-cursor")).toHaveLength(1);
    expect(box().parentElement).toBe(document.body);
    expect(box().hasAttribute("data-shown")).toBe(false);
    // *"you can see the actual regular mouse cursor for a brief second"*: not any more
    expect(html.classList.contains("freally-cursor-on")).toBe(true);
    // mounting twice is the same cursor
    mountCursor();
    expect(document.querySelectorAll(".freally-cursor")).toHaveLength(1);
  });

  it("over a button (Add files, Pause all): a little bigger, and the hand gives way to it", () => {
    const button = made('<button style="cursor: pointer">Add files…</button>');
    at(button);
    expect(box().hasAttribute("data-hover")).toBe(true);
    expect(button.hasAttribute(HIDE)).toBe(true);
    // a tab the page draws no hand on still counts
    const tab = made('<div role="tab"><span>History</span></div>');
    at(tab.firstElementChild!);
    expect(box().hasAttribute("data-hover")).toBe(true);
    expect(button.hasAttribute(HIDE)).toBe(false);
  });

  it("over a refused control, a row being dragged or the rename field: the system's cursor stays", () => {
    at(made("<button>Copy</button>"));
    expect(box().hasAttribute("data-hover")).toBe(true);
    for (const markup of [
      '<div style="cursor: not-allowed">locked queue</div>',
      '<div style="cursor: grabbing">a row on the move</div>',
      '<input type="text" value="New name.txt" />',
      '<div data-cursor="native"><span>drawn</span></div>',
    ]) {
      const el = made(markup);
      const under = el.firstElementChild ?? el;
      at(under);
      expect(box().hasAttribute("data-native"), markup).toBe(true);
      expect(box().hasAttribute("data-hover"), markup).toBe(false);
      expect(under.hasAttribute(HIDE), markup).toBe(false);
    }
    // and back on the ground, the ring returns
    at(made("<div></div>"));
    expect(box().hasAttribute("data-native")).toBe(false);
  });

  it("a disabled button does not grow it", () => {
    at(made("<button disabled>Resume all</button>"));
    expect(box().hasAttribute("data-hover")).toBe(false);
  });

  it("the dot is at the pointer; the ring trails it and comes to rest on it", () => {
    const ground = made("<div></div>");
    at(ground, 100, 100);
    settle();
    const dot = box().querySelector<HTMLElement>(".freally-cursor-dot")!;
    const ring = box().querySelector<HTMLElement>(".freally-cursor-ring")!;
    expect(dot.style.transform).toBe("translate3d(100px, 100px, 0)");
    at(ground, 40, 160);
    expect(dot.style.transform).toBe("translate3d(40px, 160px, 0)");
    settle();
    expect(ring.style.transform).toBe("translate3d(40px, 160px, 0)");
    // a still pointer costs no frames
    expect(frames).toHaveLength(0);
  });

  it("a click: a little smaller for at least PRESS_MIN_MS, then back", () => {
    const button = made("<button>Copy</button>");
    at(button);
    button.dispatchEvent(new MouseEvent("pointerdown", { bubbles: true }));
    expect(box().hasAttribute("data-pressed")).toBe(true);
    button.dispatchEvent(new MouseEvent("pointerup", { bubbles: true }));
    expect(box().hasAttribute("data-pressed")).toBe(true);
    vi.advanceTimersByTime(PRESS_MIN_MS);
    expect(box().hasAttribute("data-pressed")).toBe(false);
  });

  it("a touch or a pen hands the cursor back to the system", () => {
    const ground = made("<div></div>");
    at(ground);
    at(ground, 50, 50, "touch");
    expect(box().hasAttribute("data-shown")).toBe(false);
    expect(html.classList.contains("freally-cursor-on")).toBe(false);
  });
});

describe("never the system's arrow or hand, not even for a frame", () => {
  const ASKED = "--freally-cursor-asked";
  let unmount = () => {};
  let sheet: HTMLStyleElement;
  const raf = window.requestAnimationFrame;
  const caf = window.cancelAnimationFrame;

  const rule = (selector: string) =>
    [...sheet.sheet!.cssRules].find(
      (r) => (r as CSSStyleRule).selectorText === selector,
    ) as CSSStyleRule;

  beforeEach(() => {
    sheet = document.createElement("style");
    // the shapes File Manager's own components ask in: a hand, an arrow,
    // a refused control, a dragged row
    sheet.textContent = [
      ".add { cursor: pointer; }",
      ".row { cursor: default; }",
      ".locked { cursor: not-allowed; }",
      ".dragging { cursor: grabbing; }",
    ].join("\n");
    document.head.append(sheet);
    window.requestAnimationFrame = () => 0;
    window.cancelAnimationFrame = () => {};
    unmount = mountCursor({ reducedMotion: () => false });
  });

  afterEach(() => {
    unmount();
    sheet.remove();
    document.body.replaceChildren();
    window.requestAnimationFrame = raf;
    window.cancelAnimationFrame = caf;
  });

  it("the page's own arrows and hands ask for none from the mount, and say what they were", () => {
    expect(rule(".add").style.cursor).toBe("none");
    expect(rule(".add").style.getPropertyValue(ASKED)).toBe("hand");
    expect(rule(".row").style.cursor).toBe("none");
    expect(rule(".row").style.getPropertyValue(ASKED)).toBe("arrow");
  });

  it("a refused control's and a dragged row's cursors are never touched", () => {
    expect(rule(".locked").style.cursor).toBe("not-allowed");
    expect(rule(".dragging").style.cursor).toBe("grabbing");
    expect(rule(".locked").style.getPropertyValue(ASKED)).toBe("");
  });

  it("unmounting puts every rule back", () => {
    unmount();
    unmount = () => {};
    expect(rule(".add").style.cursor).toBe("pointer");
    expect(rule(".row").style.cursor).toBe("default");
  });
});

/**
 * ⛔ The arrow and the hand are asked for in stylesheets, never inline (the
 * owner's fleet rule, 2026-10-23): the kit takes over a stylesheet's arrow and
 * hand from the mount, but an inline one is only hidden after it has shown,
 * the one-frame flash of the system's arrow he forbade.
 */
describe("the arrow and the hand, asked for", () => {
  it("never in an inline style in this app's own code", () => {
    const inline: string[] = [];
    const sets =
      /style\.cursor\s*=|setProperty\(\s*['"]cursor['"]|style:cursor\b|style="[^"]*\bcursor\s*:/;
    for (const file of filesUnder(SRC, /\.(svelte|ts)$/)) {
      if (KITS.test(file)) continue;
      readFileSync(file, "utf8")
        .split(/\r?\n/)
        .forEach((line, i) => {
          // a cursor set inline may only ever be one that means something, and says so
          if (sets.test(line) && !line.includes("meaning-only"))
            inline.push(`${file.slice(SRC.length + 1)}:${i + 1}: ${line.trim().slice(0, 80)}`);
        });
    }
    expect(inline).toEqual([]);
  });
});
