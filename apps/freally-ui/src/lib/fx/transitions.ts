/**
 * Every modal's and drawer's move (roadmap 17.5e), from the family's timing
 * table, with its sound played as the move starts:
 *
 *   <div class="backdrop" in:modalIn out:modalOut>   a dialog
 *   <aside class="drawer" in:panelIn out:panelOut>    a drawer
 *
 * The duration and the curve are the table's own, so each sound (made from
 * the same table) lasts exactly as long as its move. Reduced motion has no
 * move (duration 0) and its tick plays.
 */

import { cubicBezier, move, reducedMotion, type MoveName } from "./motion";
import { playMove } from "./sound";

interface Made {
  duration: number;
  easing: (t: number) => number;
  css: (t: number, u: number) => string;
}

function made(name: MoveName, css: (t: number, u: number) => string): Made {
  const m = move(name);
  playMove(name);
  if (reducedMotion()) return { duration: 0, easing: (t) => t, css: () => "" };
  return { duration: m.ms, easing: cubicBezier(m.ease), css };
}

/** A dialog opening: it fades in and rises a few pixels into place. */
export function modalIn(_node: Element): Made {
  return made("modal.open", (t) => `opacity: ${t}; transform: translateY(${(1 - t) * 6}px) scale(${0.985 + t * 0.015});`);
}

/** A dialog closing. */
export function modalOut(_node: Element): Made {
  return made("modal.close", (t) => `opacity: ${t}; transform: scale(${0.985 + t * 0.015});`);
}

/** A drawer sliding in from its edge (the right; the left in a right-to-left language). */
export function panelIn(node: Element): Made {
  const rtl = getComputedStyle(node).direction === "rtl";
  return made("panel.show", (t, u) => `transform: translateX(${(rtl ? -u : u) * 100}%); opacity: ${0.4 + t * 0.6};`);
}

/** A drawer sliding away. */
export function panelOut(node: Element): Made {
  const rtl = getComputedStyle(node).direction === "rtl";
  return made("panel.hide", (t, u) => `transform: translateX(${(rtl ? -u : u) * 100}%); opacity: ${0.4 + t * 0.6};`);
}
