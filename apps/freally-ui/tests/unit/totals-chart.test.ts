import { flushSync, mount, unmount } from "svelte";
import { afterEach, describe, expect, it } from "vitest";

import TotalsChart from "../../src/lib/components/TotalsChart.svelte";
import type { DayTotalDto } from "../../src/lib/types";

/**
 * THE FLEET DISPLAY (roadmap 17.5o): the Totals drawer's thirty days on
 * the plot kit's pen. Each day a lit bar standing on a calibrated grid,
 * its figures the drawer's own byte sizes; a ruler of dates; nothing drawn
 * that the data does not say.
 */

const GIB = 1024 ** 3;
const DAY_MS = 86_400_000;

function month(gib: number[]): DayTotalDto[] {
  const today = Math.floor(Date.UTC(2026, 10, 16) / DAY_MS) * DAY_MS;
  return gib.map((g, i) => ({
    dateMs: today - (gib.length - 1 - i) * DAY_MS,
    bytes: Math.round(g * GIB),
    files: Math.round(g * 100),
    jobs: g > 0 ? 1 : 0,
  }));
}

let mounted: ReturnType<typeof mount> | null = null;
function draw(days: DayTotalDto[]): HTMLElement {
  const target = document.createElement("div");
  document.body.append(target);
  mounted = mount(TotalsChart, { target, props: { days } });
  flushSync();
  return target;
}

afterEach(() => {
  if (mounted) unmount(mounted);
  mounted = null;
  document.body.replaceChildren();
});

describe("the thirty days, on the kit's screen", () => {
  const days = month([0.2, 0, 1.4, 2.1, 0.6, 0, 0, 3.8, 5.2, 2.4, 0.9, 0, 1.1, 1.8, 0.4, 0, 6.1, 7.4, 3.3, 1.2, 0, 0.7, 2.9, 4.4, 1.6, 0, 0.3, 2.2, 3.1, 1.9]);

  it("is a glass screen with a plot, its words for a reader", () => {
    const at = draw(days);
    const screen = at.querySelector("figure.plot-screen");
    expect(screen).not.toBeNull();
    expect(screen!.getAttribute("aria-label")).toBeTruthy();
    expect(screen!.querySelector("svg.plot")).not.toBeNull();
  });

  it("stands a lit bar for each day that copied, the busiest the tallest, a quiet day none", () => {
    const at = draw(days);
    const bars = [...at.querySelectorAll("rect.plot-column")];
    const quiet = days.filter((d) => d.bytes === 0).length;
    expect(bars).toHaveLength(30 - quiet);
    const dayOf = (bar: Element) => Number(bar.parentElement!.getAttribute("data-at"));
    const heights = new Map(bars.map((b) => [dayOf(b), Number(b.getAttribute("height"))]));
    const tallest = [...heights.entries()].reduce((a, b) => (b[1] > a[1] ? b : a));
    expect(tallest[0]).toBe(17);
    expect(heights.has(1)).toBe(false);
    // every bar is filled from the plot's own ink, never a colour of its own
    for (const bar of bars) expect(bar.getAttribute("fill")).toMatch(/^url\(#.+-body\)$/);
    const inkId = bars[0].getAttribute("fill")!.slice(5, -1);
    expect(at.querySelector(`linearGradient#${CSS.escape(inkId)}`)).not.toBeNull();
  });

  it("stands its bars on a calibrated grid whose figures are byte sizes", () => {
    const at = draw(days);
    const figures = [...at.querySelectorAll("text.plot-grid-text")].map((t) => t.textContent);
    expect(figures.length).toBeGreaterThanOrEqual(3);
    expect(figures).toContain("0");
    // round in the busiest day's unit: the top row is 8 GiB, not 7.45
    expect(figures).toContain("8 GiB");
    expect(figures.every((f) => f === "0" || /^\d+ GiB$/.test(f ?? ""))).toBe(true);
    expect(at.querySelector("line[data-zero='true']")).not.toBeNull();
  });

  it("names its days on a ruler, and tells the window's total on its head", () => {
    const at = draw(days);
    expect(at.querySelectorAll("text.plot-ruler-text").length).toBeGreaterThanOrEqual(3);
    const readouts = [...at.querySelectorAll(".plot-readout dd")].map((d) => d.textContent);
    // the window's own total, never the lifetime card's words beside it
    expect(readouts[0]).toMatch(/GiB$/);
    const labels = [...at.querySelectorAll(".plot-readout dt")].map((d) => d.textContent ?? "");
    expect(labels).toHaveLength(2);
    expect(labels.join(" ")).not.toMatch(/totals-card|Total bytes copied/);
    // the busiest day is the tallest bar's
    expect(readouts[1]).toMatch(/7\.\d+ GiB$/);
  });

  it("draws no colour of its own: every ink is the kit's", () => {
    const at = draw(days);
    expect(at.innerHTML).not.toMatch(/#[0-9a-f]{3,8}\b(?![^"]*-body)|rgb\(|hsl\(/i);
  });

  it("draws nothing before there are days: the screen says it is waiting", () => {
    const at = draw([]);
    expect(at.querySelectorAll("rect.plot-column")).toHaveLength(0);
    expect(at.querySelector("text.plot-waiting")).not.toBeNull();
  });

  it("a month that copied nothing says so, never a grid of fractional bytes", () => {
    const today = Math.floor(Date.now() / 86_400_000) * 86_400_000;
    const empty = Array.from({ length: 30 }, (_, i) => ({ dateMs: today - (29 - i) * 86_400_000, bytes: 0, files: 0, jobs: 0 }));
    const at = draw(empty);
    expect(at.querySelector("text.plot-waiting")?.textContent).toMatch(/^(No jobs recorded yet|{history-empty})$/);
    const figures = [...at.querySelectorAll("[data-testid='plot-rows'] text")].map((t) => t.textContent ?? "");
    expect(figures.filter((f) => /^0\.\d+ B$/.test(f))).toEqual([]);
  });
});
