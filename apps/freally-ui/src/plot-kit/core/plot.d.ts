/**
 * The Freally plot kit's core, typed. See `plot.js` for what each does and why.
 * ⛔ Synced, never edited (`check-plot-kit.mjs`).
 */

/** A drawn point, px. */
export interface Point {
  readonly x: number;
  readonly y: number;
}

/** A mark on a scale across: where it stands and its value. */
export interface Mark {
  readonly x: number;
  readonly value: number;
}

/** A mark that keeps its words, or stands too close to its neighbour's to carry its own. */
export type Spaced<M> = M & { readonly labelled: boolean };

/** A row across a plot: where it lies, what it says, whether it is the line at 0. */
export interface Row {
  readonly y: number;
  readonly value: number;
  readonly text: string;
  readonly zero: boolean;
}

/** A scale up a plot. */
export interface LevelScale {
  readonly top: number;
  readonly foot: number;
  readonly y: (value: number) => number;
  readonly rows: readonly Row[];
}

/** One linear window. */
export interface LinearAxis {
  readonly span: number;
  readonly x: (value: number) => number;
  readonly marks: readonly Spaced<Mark>[];
}

/** A mark of the frequency scale. */
export interface HzMark extends Mark {
  readonly text: string;
}

/** A bar: its place and size, px, and the value it stands for. */
export interface Bar {
  /** Its place in the values given. */
  readonly at: number;
  readonly value: number;
  readonly x: number;
  readonly y: number;
  readonly width: number;
  readonly height: number;
}

/** A lying bar: `share` its length as a share of the longest. */
export interface BarAcross extends Bar {
  readonly share: number;
}

export function timeText(seconds: number): string;
export function readoutTime(seconds: number | null): string;
export function clockText(seconds: number | null): string;
export function dbText(db: number | null): string;
export function peakText(linear: number | null): string;
export function signedText(value: number, places?: number): string;
export function hzText(hz: number): string;
export function percentText(share: number | null, places?: number): string;
export function levelDb(linear: number): number;

export function niceStep(span: number, most: number, steps?: readonly number[]): number;
export function niceStepOver(span: number, most: number): number;
export function spaced<M extends { readonly x: number }>(
  marks: readonly M[],
  width: number,
  gap: number,
): Spaced<M>[];
export function marksOver(from: number, to: number, step: number, x: (value: number) => number): Mark[];
export function linearAxis(span: number, width: number, gap?: number): LinearAxis;
export function clockAxis(seconds: number, width: number, gap?: number): LinearAxis;

export const HZ_FROM: number;
export const HZ_TO: number;
export function hzScale(
  width: number,
  gap?: number,
): { readonly at: (hz: number) => number; readonly marks: readonly Spaced<HzMark>[] };

export function levelScale(
  top: number,
  foot: number,
  height: number,
  pad?: number,
  steps?: readonly number[],
  most?: number,
  places?: number,
): LevelScale;
export function countScale(
  most: number,
  height: number,
  pad?: number,
  rows?: number,
  text?: (value: number) => string,
): LevelScale;
export function heldIn(y: number, top: number, foot: number): number;
export function crisp(value: number, ratio?: number): number;

export function smoothThrough(points: readonly Point[]): string;
export function realPoints<P extends Point>(points: readonly P[]): P[];
export function lineThrough(points: readonly Point[]): string;
export function straightThrough(points: readonly Point[]): string;
export function areaTo(points: readonly Point[], level: number): string;
export function areaBetween(points: readonly Point[], line: (x: number) => number): string;
export function lineAt(from: Point, to: Point): (x: number) => number;
export function steadied(values: readonly number[], reach: number): readonly number[];
export function binsWithin(
  values: readonly number[],
  from: number,
  to: number,
  start: number,
  end: number,
): { readonly values: readonly number[]; readonly from: number; readonly to: number };
export function binPoints(
  values: readonly number[],
  from: number,
  to: number,
  x: (place: number) => number,
  y: (value: number) => number,
): Point[];

export function waveArea(
  peaks: readonly number[],
  x0: number,
  width: number,
  mid: number,
  half: number,
  from?: number,
  to?: number,
): string;
/** A waveform's layers: each an SVG path, empty where there is nothing to draw. */
export interface WaveLayers {
  /** The band between each slice's lowest and highest sample, closed. */
  readonly peak: string;
  /** The loudness inside the band, closed; empty where none was given. */
  readonly body: string;
  /** The band's upper and lower edges, open: the lit line along each. */
  readonly top: string;
  readonly foot: string;
}
export function waveLayers(
  /** Each slice's highest sample, −1 to 1 (or its loudest, 0 to 1, with no `lows`). */
  highs: readonly number[],
  /** Each slice's lowest sample, −1 to 1; `null`: drawn the same both ways. */
  lows: readonly number[] | null | undefined,
  x0: number,
  width: number,
  mid: number,
  half: number,
  options?: {
    /** Each slice's loudness (RMS), 0 to 1. */
    readonly body?: readonly number[] | null | undefined;
    readonly from?: number | undefined;
    readonly to?: number | undefined;
  },
): WaveLayers;
export function wavePairs(pairs: readonly (readonly [number, number])[]): {
  readonly lows: number[];
  readonly highs: number[];
};
export function onPixels(share: number, width: number): number;
export function waveX(share: number, x0: number, width: number): number;

export function barsUp(
  values: readonly number[],
  x0: number,
  width: number,
  foot: number,
  y: (value: number) => number,
  gap?: number,
): Bar[];
export function barsAcross(
  values: readonly number[],
  x0: number,
  width: number,
  top: number,
  most: number,
  row?: number,
  gap?: number,
): BarAcross[];
export function barsAcrossHeight(count: number, row?: number, gap?: number): number;

export const METER_CELL: number;
export const METER_GAP: number;
export const METER_FLOOR_DB: number;
export function ladderCells(height: number, share: number | null): { count: number; lit: number };
export function meterCells(height: number, db: number | null): { count: number; lit: number };
export function ladderCellY(height: number, at: number): number;
export function ringArc(cx: number, cy: number, r: number, share: number): string;
export function progressWidth(share: number, width: number): number;
export function cornerY(endY: number, height: number): number;

/** An ink: `body` and `soft` fall down the plot, `up` and `down` from a centre, `swing` and `sway` away from a line of no change, `core` brightest at a centre. */
export type InkKind = 'body' | 'soft' | 'up' | 'down' | 'swing' | 'sway' | 'core';
/** A stop of an ink. */
export type InkAt = 'top' | 'mid' | 'foot' | 'zero';

export const INK_STOPS: Readonly<{
  body: Readonly<{ top: number; mid: number; foot: number }>;
  soft: Readonly<{ top: number; mid: number; foot: number }>;
  up: Readonly<{ top: number; mid: number; foot: number }>;
  down: Readonly<{ top: number; mid: number; foot: number }>;
  swing: Readonly<{ top: number; zero: number }>;
  sway: Readonly<{ top: number; zero: number }>;
  core: Readonly<{ top: number; zero: number }>;
}>;
export const INK_MID: number;

export function inkId(prefix: string, kind: InkKind): string;
export function inkUrl(prefix: string, kind: InkKind): string;
export function nextInkPrefix(): string;

/** One gradient a plot defines. */
export interface InkDef {
  readonly id: string;
  readonly kind: InkKind;
  /** Where the gradient starts and ends up the plot, px (user space). */
  readonly y1: number;
  readonly y2: number;
  readonly stops: readonly { readonly offset: number; readonly kind: InkKind; readonly at: InkAt }[];
}

/** Which inks a plot defines. */
export interface InkOptions {
  /** The level axis's top, px. */
  readonly top: number;
  /** The plot's foot, px. */
  readonly foot: number;
  /** A centre line: adds `up`, `down` and `core`. */
  readonly centre?: number | undefined;
  /** A line of no change: adds `swing`. */
  readonly zero?: number | undefined;
  /** With `zero`: `sway` too. */
  readonly soft?: boolean | undefined;
}

export function inkDefs(prefix: string, options: InkOptions): InkDef[];
export function inkDefsMarkup(prefix: string, options: InkOptions): string;
export function inkStrength(kind: InkKind, at: InkAt): number;

/** The pen's colours as a canvas needs them. */
export interface CanvasInks {
  /** The accent, a computed `rgb(…)`. */
  readonly accent: string;
  /** The display's own ink (figures, a live dot). */
  readonly ink: string;
  /** The grid's and the labels' tone. */
  readonly label: string;
  /** The screen's ground. */
  readonly ground: string;
  /** A meter's warning cells. */
  readonly warn: string;
  /** How much a lit line glows, 0 to 1 (0 in the light theme). */
  readonly glow: number;
  /** The figures' face (`font-family`). */
  readonly mono: string;
  /** The words' face. */
  readonly face: string;
}

export function withAlpha(colour: string, alpha: number): string;
export function readInks(element: Element): CanvasInks;
export function canvasInk(
  context: CanvasRenderingContext2D,
  accent: string,
  kind: InkKind,
  top: number,
  foot: number,
  zero?: number,
): CanvasGradient;
export function strokeLit(
  context: CanvasRenderingContext2D,
  inks: Pick<CanvasInks, 'accent' | 'glow'>,
  path?: Path2D | null,
  width?: number,
): void;
/** The waveform's look on a canvas: `plot.css`'s `.plot-wave-*` figures. */
export const WAVE_LOOK: Readonly<{
  played: Readonly<{ peak: number; edge: number; bodyGlow: number; edgeGlow: number }>;
  rest: Readonly<{ peak: number; body: number; edge: number }>;
}>;
/** A waveform's layers for a canvas: path strings (`waveLayers(…)`'s), or `Path2D`s kept between frames. */
export interface CanvasWaveLayers {
  readonly peak: string | Path2D | null;
  readonly body: string | Path2D | null;
  readonly top: string | Path2D | null;
  readonly foot: string | Path2D | null;
}
/** A waveform in depth on a canvas: `waveLayers(…)`'s layers, as the stylesheet draws them. */
export function paintWave(
  context: CanvasRenderingContext2D,
  inks: Pick<CanvasInks, 'accent' | 'label' | 'glow'>,
  layers: CanvasWaveLayers,
  options?: {
    /** Where the core ink reaches, and its centre line (brightest). */
    readonly top?: number;
    readonly foot?: number;
    readonly mid?: number;
    /** `rest`: the part not yet played, matte. */
    readonly part?: 'played' | 'rest';
    /** The wave's own colour (a hex or an `rgb(…)`), where it is not the screen's accent. */
    readonly accent?: string;
    /** The edge's width, in the canvas's user space. */
    readonly width?: number;
  },
): void;
