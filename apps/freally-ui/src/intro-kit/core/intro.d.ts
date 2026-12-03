/**
 * The Freally intro's engine, typed. See `intro.js`. ⛔ Synced, never edited (`check-intro-kit.mjs`).
 */

export const LEAVE_MS: number;
export const STILL_MS: number;
/** Each app's hold before the fade, ms, by the app's slug ('file-manager', 'midi-master', 'sourcerer', 'wavelyne'). */
export const HOLD_MS: Readonly<Record<'file-manager' | 'midi-master' | 'sourcerer' | 'wavelyne', number>>;
export const STALL_MS: number;

/** The intro's time, ms: the sound's (`heard`), handing over to the page's (`now`) if it stalls. */
export function introClock(clocks: { heard: () => number; now: () => number }): () => number;

/** One spark of light on the face: where (face px), how big, how bright, its colour. */
export interface IntroSpark {
  readonly x: number;
  readonly y: number;
  readonly size: number;
  readonly alpha: number;
  readonly color: readonly [number, number, number];
}

/** One frame of a scene. */
export interface IntroFrame {
  /** The face shader's uniforms. */
  readonly face: Readonly<Record<string, number | readonly unknown[]>>;
  readonly sparks?: readonly IntroSpark[];
  readonly camera: {
    /** The point of the face at the window's centre, 0–1 of its side. */
    readonly focus: readonly [number, number];
    readonly scale: number;
    readonly tilt?: number;
    readonly opacity?: number;
    readonly shift?: readonly [number, number];
    /** The window's edge the picture fades within, a share of the window. */
    readonly edge?: number;
  };
  readonly sweep?: number;
  readonly bloom?: number;
  readonly bloomThreshold?: number;
}

/** An app's scene. */
export interface IntroScene {
  /** The window's square, CSS px. */
  readonly canvas: number;
  /** The face's side, px (the picture's). */
  readonly face: number;
  /** The icon's share of the window at rest. */
  readonly fit: number;
  /** How long it plays, ms (the fade follows). */
  readonly duration: number;
  /** The moment drawn as the still (reduced motion). */
  readonly still?: number;
  /** The face's fragment shader (GLSL ES 3.00). */
  readonly shader: string;
  frame(ms: number): IntroFrame;
}

export interface Intro {
  readonly duration: number;
  draw(ms: number): void;
  /** Plays it to its end; the sound only on a running context, the picture always. */
  play(options?: { audio?: AudioBuffer | null; context?: AudioContext | null }): Promise<void>;
  still(): void;
  destroy(): void;
}

export function loadImage(url: string): Promise<HTMLImageElement>;
export function createIntro(
  canvas: HTMLCanvasElement,
  scene: IntroScene,
  image: TexImageSource,
  options?: { pixelRatio?: number },
): Intro;
