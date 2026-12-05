export type ColorVision = 'none' | 'red-green' | 'blue-yellow' | 'mono';
export type ContrastChoice = 'system' | 'normal' | 'high';
export type MotionChoice = 'system' | 'on' | 'off';

export interface AccessibilitySettings {
  colorVision: ColorVision;
  contrast: ContrastChoice;
  reduceMotion: MotionChoice;
  /** 1 to 2 (100 % to 200 %). */
  textScale: number;
}

export interface ResolvedAccessibility {
  colorVision: ColorVision;
  highContrast: boolean;
  reduceMotion: boolean;
  textScale: number;
}

export const COLOR_VISION: readonly ColorVision[];
export const TEXT_SCALES: readonly number[];
export const DEFAULTS: Readonly<AccessibilitySettings>;
export function resolveAccessibility(
  settings?: Partial<AccessibilitySettings>,
  media?: (query: string) => { matches: boolean },
): ResolvedAccessibility;
export function applyAccessibility(resolved: ResolvedAccessibility, root?: HTMLElement): void;
export function watchSystemAccessibility(
  onChange: () => void,
  media?: (query: string) => MediaQueryList,
): () => void;
export function contrastRatio(a: string, b: string): number;
