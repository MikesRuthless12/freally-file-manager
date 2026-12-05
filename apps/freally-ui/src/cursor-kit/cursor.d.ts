/**
 * The Freally cursor (`cursor.js`, whose header says how it behaves and why).
 * Synced from `Freally Bugs/cursor-kit/kit/`, never edited in place.
 */

export interface Point {
  x: number;
  y: number;
}

/** `'arrow'` and `'hand'` are the ring's; `'native'` stays the system's. */
export type CursorKind = 'arrow' | 'hand' | 'native';

export interface CursorOptions {
  /** The document to put the cursor on (default: `document`). */
  doc?: Document;
  /** Asked each frame (default: `html[data-motion='reduce']` or the system's setting). */
  reducedMotion?: () => boolean;
}

export declare const RING: number;
export declare const LINE: number;
export declare const DOT: number;
export declare const HOVER: number;
export declare const PRESS: number;
export declare const FOLLOW_MS: number;
export declare const PRESS_MIN_MS: number;
export declare const PRESSABLE: string;

/** A rule `takeRules` took: its declarations, and the cursor and priority to put back. */
export type TakenRule = [style: CSSStyleDeclaration, cursor: string, priority: string];

/** `asked` is `--freally-cursor-asked` where the cursor is `none`: `'hand'` or `'arrow'`. */
export declare function cursorKind(
  cursor: string,
  editable: boolean,
  asked?: string,
): CursorKind;
export declare function takeRules(rules: Iterable<CSSRule>, taken: TakenRule[]): void;
export declare function giveRules(taken: TakenRule[]): void;
export declare function isEditable(el: Element): boolean;
export declare function isPressable(el: Element): boolean;
export declare function reachOf(scale: number): number;
export declare function follow(
  ring: Point,
  dot: Point,
  dtMs: number,
  reach: number,
  followMs?: number,
): Point;
/** Puts the cursor's box on top of the top layer (above a modal dialog); false where the browser has no popovers. */
export declare function toTopLayer(box: HTMLElement): boolean;
export declare function mountCursor(options?: CursorOptions): () => void;
