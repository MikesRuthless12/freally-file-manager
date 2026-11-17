import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

import table from "../../src/fx/motion.json";
import { cubicBezier } from "../../src/lib/fx/motion";
import { modalIn, modalOut, panelIn, panelOut } from "../../src/lib/fx/transitions";

/**
 * THE INTERFACE SOUNDS (roadmap 17.5e): each sound exactly as long as its
 * move, the moves' durations and curves from the one timing table, and
 * every modal and drawer moving (and sounding) by them.
 */

const UI = join(__dirname, "..", "..");
const SFX = join(UI, "public", "ui", "sfx", "ui");
const COMPONENTS = join(UI, "src", "lib", "components");

/** A WAV's length in ms, from its header. */
function wavMs(file: string): number {
  const b = readFileSync(file);
  expect(b.toString("ascii", 0, 4)).toBe("RIFF");
  let at = 12;
  let rate = 0;
  let blockAlign = 0;
  while (at + 8 <= b.length) {
    const id = b.toString("ascii", at, at + 4);
    const size = b.readUInt32LE(at + 4);
    if (id === "fmt ") {
      rate = b.readUInt32LE(at + 12);
      blockAlign = b.readUInt16LE(at + 20);
    }
    if (id === "data") return (size / blockAlign / rate) * 1000;
    at += 8 + size + (size % 2);
  }
  throw new Error(`${file} has no data`);
}

describe("each sound lasts as long as its move", () => {
  for (const [name, m] of Object.entries(table.moves))
    it(`${name}: ${m.sound} is ${m.ms} ms, within 5 ms`, () => {
      expect(Math.abs(wavMs(join(SFX, m.sound)) - m.ms)).toBeLessThanOrEqual(5);
    });
  it(`the reduced-motion tick is ${table.still.ms} ms`, () => {
    expect(Math.abs(wavMs(join(SFX, table.still.sound)) - table.still.ms)).toBeLessThanOrEqual(5);
  });
});

describe("the moves take the table's durations and curves", () => {
  const node = document.createElement("div");
  it("each transition's duration is its move's", () => {
    expect(modalIn(node).duration).toBe(table.moves["modal.open"].ms);
    expect(modalOut(node).duration).toBe(table.moves["modal.close"].ms);
    expect(panelIn(node).duration).toBe(table.moves["panel.show"].ms);
    expect(panelOut(node).duration).toBe(table.moves["panel.hide"].ms);
  });
  it("the curve is the CSS curve the table names", () => {
    const ease = cubicBezier("cubic-bezier(0.2, 0.8, 0.2, 1)");
    expect(ease(0)).toBe(0);
    expect(ease(1)).toBe(1);
    expect(ease(0.5)).toBeGreaterThan(0.8);
    expect(cubicBezier("cubic-bezier(0.25, 0.25, 0.75, 0.75)")(0.3)).toBeCloseTo(0.3, 3);
  });
});

describe("every modal and drawer moves by the table", () => {
  const files = readdirSync(COMPONENTS).filter((f) => f.endsWith(".svelte"));
  const drawers = files.filter((f) => /class="drawer"/.test(readFileSync(join(COMPONENTS, f), "utf8")));
  it("every drawer slides in and away with the panel moves", () => {
    expect(drawers.length).toBeGreaterThanOrEqual(8);
    const missing = drawers.filter((f) => {
      const s = readFileSync(join(COMPONENTS, f), "utf8");
      return !/in:panelIn/.test(s) || !/out:panelOut/.test(s);
    });
    expect(missing).toEqual([]);
  });
  it("every dialog opens and closes with the modal moves", () => {
    const dialogs = files.filter((f) => {
      const s = readFileSync(join(COMPONENTS, f), "utf8");
      return /role="(alert)?dialog"/.test(s) && !/class="drawer"/.test(s);
    });
    expect(dialogs.length).toBeGreaterThan(10);
    const missing = dialogs.filter((f) => {
      const s = readFileSync(join(COMPONENTS, f), "utf8");
      return !/in:modalIn/.test(s) || !/out:modalOut/.test(s);
    });
    expect(missing).toEqual([]);
  });
});
