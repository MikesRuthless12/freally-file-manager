/**
 * The family's one timing table (`src/fx/motion.json`, copied byte for byte
 * from the Freally playbook by `scripts/family-art.mjs`; roadmap 17.5e):
 * every modal's and drawer's move takes its duration and its curve from
 * here, and its sound (`sound.ts`) was made exactly as long as the move.
 */

import table from "../../fx/motion.json";

export type MoveName = "modal.open" | "modal.close" | "panel.show" | "panel.hide";

export interface Move {
  ms: number;
  ease: string;
  sound: string;
}

export const MOVES = table.moves as Record<string, Move>;
/** Reduced motion has no move: its tick plays instead. */
export const STILL = table.still as { ms: number; sound: string };

/** The move named, as the table has it. */
export function move(name: MoveName): Move {
  const m = MOVES[name];
  if (!m) throw new Error(`motion.json has no move named ${name}`);
  return m;
}

/**
 * A CSS `cubic-bezier(x1, y1, x2, y2)` as an easing function of progress,
 * solved for x by Newton's method with a bisection fallback (the curve the
 * browser itself draws).
 */
export function cubicBezier(css: string): (t: number) => number {
  const m = css.match(/cubic-bezier\(\s*([-\d.]+)\s*,\s*([-\d.]+)\s*,\s*([-\d.]+)\s*,\s*([-\d.]+)\s*\)/);
  if (!m) return (t) => t;
  const [x1, y1, x2, y2] = m.slice(1).map(Number);
  const cx = 3 * x1;
  const bx = 3 * (x2 - x1) - cx;
  const ax = 1 - cx - bx;
  const cy = 3 * y1;
  const by = 3 * (y2 - y1) - cy;
  const ay = 1 - cy - by;
  const x = (s: number) => ((ax * s + bx) * s + cx) * s;
  const y = (s: number) => ((ay * s + by) * s + cy) * s;
  const dx = (s: number) => (3 * ax * s + 2 * bx) * s + cx;
  return (t: number) => {
    if (t <= 0) return 0;
    if (t >= 1) return 1;
    let s = t;
    for (let i = 0; i < 8; i += 1) {
      const err = x(s) - t;
      if (Math.abs(err) < 1e-6) return y(s);
      const d = dx(s);
      if (Math.abs(d) < 1e-6) break;
      s -= err / d;
    }
    let lo = 0;
    let hi = 1;
    s = t;
    for (let i = 0; i < 30; i += 1) {
      const v = x(s);
      if (Math.abs(v - t) < 1e-6) break;
      if (v < t) lo = s;
      else hi = s;
      s = (lo + hi) / 2;
    }
    return y(s);
  };
}

/** Whether the person asked for reduced motion (the OS, or the app's own switch). */
export function reducedMotion(): boolean {
  if (typeof document !== "undefined" && document.documentElement.dataset.motion === "reduce") return true;
  return typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;
}
