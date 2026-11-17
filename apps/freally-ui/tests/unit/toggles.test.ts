import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";

import { describe, expect, it } from "vitest";

/**
 * ⛔ TOGGLES UNDER THE POINTER (roadmap 17.5j; owner, 2026-10-23): *"it
 * should be white when it is off and the cursor is over it and green when it
 * is toggled on when the cursor is over it and green when the cursor isn't
 * over it and its toggled on and gray when its toggled off when the mouse
 * cursor isn't over it"*.
 *
 * Every toggle this app draws (the tabs and segments marked `.active` or
 * `aria-selected`, the fold marked `aria-expanded`, every checkbox and radio
 * marked `:checked`) has four looks: off gray, off under the pointer white,
 * on Freally green with or without the pointer. The on rule outranks every
 * hover rule that reaches the same element: its own `:hover` selector.
 * Read from the app's own stylesheets: each component's `<style>` and
 * `src/styles/`. Freally Flipcopy's `src/styles/toggles.test.ts` is the
 * reference.
 */

const UI = join(__dirname, "..", "..");
const SRC = join(UI, "src");

const ON = /\.active\b|\[aria-(?:pressed|checked|selected|expanded)=["']?true["']?\]|:checked\b/;
const GREEN = /var\(--color-primary(?:-ink)?\)/;
const GRAY = /var\(--color-text-3\)/;
const WHITE = /var\(--color-text\)/;
const PAINT = ["color", "background", "background-color", "border-color", "border-bottom-color"];

interface Rule {
  file: string;
  at: number;
  selector: string;
  decls: Map<string, string>;
}

function filesUnder(dir: string, pattern: RegExp): string[] {
  if (!existsSync(dir)) return [];
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) {
      // the kits are synced from their sources and never edited here
      return /-kit$/.test(name) ? [] : filesUnder(path, pattern);
    }
    return pattern.test(name) ? [path] : [];
  });
}

/** The stylesheet text of a file: a component's `<style>` blocks, or a sheet whole. */
function sheet(file: string): string {
  const text = readFileSync(file, "utf8");
  if (!file.endsWith(".svelte")) return text;
  return [...text.matchAll(/<style[^>]*>([\s\S]*?)<\/style>/g)].map((m) => m[1]).join("\n");
}

/** A selector list split at its top-level commas. */
function splitList(list: string): string[] {
  const out: string[] = [];
  let depth = 0;
  let start = 0;
  for (let i = 0; i < list.length; i += 1) {
    if (list[i] === "(") depth += 1;
    else if (list[i] === ")") depth -= 1;
    else if (list[i] === "," && depth === 0) {
      out.push(list.slice(start, i).trim());
      start = i + 1;
    }
  }
  out.push(list.slice(start).trim());
  return out.filter(Boolean);
}

/** `:global(x)` is Svelte's: it styles `x`. */
const unwrap = (selector: string) => selector.replace(/:global\(((?:[^()]|\([^()]*\))*)\)/g, "$1");

const RULES: Rule[] = [
  ...filesUnder(join(SRC, "lib"), /\.svelte$/),
  ...filesUnder(SRC, /^App\.svelte$/),
  ...filesUnder(join(SRC, "styles"), /\.css$/),
].flatMap((file) =>
  [...sheet(file).replace(/\/\*[\s\S]*?\*\//g, "").matchAll(/([^{}]+)\{([^{}]*)\}/g)]
    .filter((m) => !m[1].trim().startsWith("@"))
    .flatMap((m) => {
      const decls = new Map(
        m[2]
          .split(";")
          .map((d) => d.split(/:(.*)/s).map((s) => s.trim()))
          .filter(([p, v]) => p && v)
          .map(([p, v]) => [p, v] as [string, string]),
      );
      return splitList(m[1]).map((selector) => ({
        file,
        at: m.index ?? 0,
        selector: unwrap(selector),
        decls,
      }));
    }),
);

/** CSS specificity as [ids, classes/attributes/pseudo-classes, types]. */
function specificity(selector: string): [number, number, number] {
  const sum: [number, number, number] = [0, 0, 0];
  let s = selector.replace(/:where\((?:[^()]|\([^()]*\))*\)/g, "");
  s = s.replace(/:(?:not|is|has)\(((?:[^()]|\([^()]*\))*)\)/g, (_, inner: string) => {
    const most = splitList(inner)
      .map(specificity)
      .reduce((a, b) => (compare(a, b) >= 0 ? a : b), [0, 0, 0] as [number, number, number]);
    sum[0] += most[0];
    sum[1] += most[1];
    sum[2] += most[2];
    return "";
  });
  sum[1] += (s.match(/\[[^\]]*\]/g) ?? []).length;
  s = s.replace(/\[[^\]]*\]/g, "");
  sum[0] += (s.match(/#[\w-]+/g) ?? []).length;
  sum[1] += (s.match(/\.[\w-]+|:(?!:)[\w-]+/g) ?? []).length;
  sum[2] += (s.match(/(?:^|[\s>+~])[a-z][\w-]*|::[\w-]+/gi) ?? []).length;
  return sum;
}

const compare = (a: number[], b: number[]) => a[0] - b[0] || a[1] - b[1] || a[2] - b[2];

/** The last compound of a selector: the element it styles. */
const subject = (selector: string) => selector.split(/\s*[\s>+~]\s*(?![^(]*\))/).pop() ?? "";
/** What names the element: its classes, or its tag and type for an input. */
const names = (compound: string) => {
  const bare = compound.replace(/\([^)]*\)/g, "");
  const classes = [...bare.matchAll(/\.([\w-]+)/g)].map((m) => m[1]).filter((c) => c !== "active");
  const input = bare.match(/^input\[type=["']?(checkbox|radio)["']?\]/);
  return input ? [`input:${input[1]}`] : classes.length ? classes : [bare.match(/^[a-z]+/)?.[0] ?? ""];
};
const where = (r: Rule) => `${relative(UI, r.file)}: ${r.selector}`;
/** Whether a compound draws the on state (what a `:not(...)` names is the opposite). */
const isOn = (compound: string) => ON.test(compound.replace(/:not\((?:[^()]|\([^()]*\))*\)/g, ""));

const onRules = RULES.filter((r) => isOn(subject(r.selector)));

/** Each toggle the app draws: its file and the element's own name. */
const TOGGLES = [
  ["JobListTabs.svelte", "tab"],
  ["LibraryDrawer.svelte", "tab"],
  ["SettingsModal.svelte", "button"],
  ["RepositoryWizard.svelte", "button"],
  ["FileActivityList.svelte", "toggle"],
  ["toggles.css", "input:checkbox"],
  ["toggles.css", "input:radio"],
] as const;

const of = (file: string, name: string) =>
  RULES.filter((r) => r.file.endsWith(file) && names(subject(r.selector)).includes(name));

describe("every toggle has four looks", () => {
  it("reads every toggle the app draws", () => {
    for (const [file, name] of TOGGLES)
      expect(
        onRules.some((r) => r.file.endsWith(file) && names(subject(r.selector)).includes(name)),
        `${file} ${name}`,
      ).toBe(true);
  });

  it("off: gray", () => {
    const wrong = TOGGLES.flatMap(([file, name]) => {
      const off = of(file, name).filter((r) => !/:hover|:focus|:disabled/.test(subject(r.selector)) && !isOn(subject(r.selector)));
      const painted = off.filter((r) => r.decls.has("color") || r.decls.has("border-color"));
      return painted.some((r) => GRAY.test(r.decls.get("color") ?? r.decls.get("border-color") ?? ""))
        ? []
        : [`${file} ${name}: ${painted.map((r) => r.selector).join(" | ") || "no off rule"}`];
    });
    expect(wrong).toEqual([]);
  });

  it("off under the pointer: white", () => {
    const wrong = TOGGLES.flatMap(([file, name]) => {
      const hover = of(file, name).filter((r) => /:hover/.test(subject(r.selector)) && !isOn(subject(r.selector)));
      return hover.some((r) => WHITE.test(r.decls.get("color") ?? r.decls.get("border-color") ?? ""))
        ? []
        : [`${file} ${name}: ${hover.map((r) => r.selector).join(" | ") || "no hover rule"}`];
    });
    expect(wrong).toEqual([]);
  });

  it("on: Freally green, never the old blue or a written-out colour", () => {
    const notGreen = onRules
      .filter((r) => PAINT.some((p) => r.decls.has(p)))
      .filter((r) => !PAINT.some((p) => GREEN.test(r.decls.get(p) ?? "")))
      .map(where);
    expect(notGreen).toEqual([]);
  });

  it("on, under the pointer: still green, its own :hover outranks every hover that reaches it", () => {
    const lost: string[] = [];
    for (const on of onRules) {
      const mine = names(subject(on.selector));
      const painted = PAINT.filter((p) => on.decls.has(p));
      const siblings = onRules.filter((r) => r.file === on.file && r.at === on.at);
      for (const hover of RULES) {
        if (hover.file !== on.file) continue;
        const what = subject(hover.selector);
        if (!/:hover/.test(what) || isOn(what)) continue;
        if (!names(what).every((n) => mine.includes(n))) continue;
        const shared = painted.filter((p) => hover.decls.has(p));
        if (shared.length === 0) continue;
        const wins = siblings.some((r) => {
          const order = compare(specificity(r.selector), specificity(hover.selector));
          return order > 0 || (order === 0 && r.at > hover.at);
        });
        if (!wins) lost.push(`${where(on)} loses ${shared.join(", ")} to ${hover.selector}`);
      }
    }
    expect(lost).toEqual([]);
    for (const [file, name] of TOGGLES)
      expect(
        onRules.some(
          (r) => r.file.endsWith(file) && names(subject(r.selector)).includes(name) && /:hover/.test(r.selector),
        ),
        `${file} ${name}: an on rule with its own :hover`,
      ).toBe(true);
  });

  it("the rule itself: specificity as the browser counts it", () => {
    expect(specificity(".tab:hover:not(:disabled)")).toEqual([0, 3, 0]);
    expect(specificity(".tab.active")).toEqual([0, 2, 0]);
    expect(specificity(".tab.active:hover")).toEqual([0, 3, 0]);
    expect(specificity("input[type='checkbox']:checked:hover")).toEqual([0, 3, 1]);
  });
});
