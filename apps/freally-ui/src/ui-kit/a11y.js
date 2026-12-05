/**
 * Settings ▸ Accessibility, applied: the Freally UI kit's framework-free part
 * (the owner, 2026-12-04). Any app can use it, kit theme or not: it writes the
 * attributes a11y.css (or the app's own stylesheet) reads, and the zoom.
 *
 *   const chosen = { ...DEFAULTS, ...saved };       // from the app's own preferences
 *   applyAccessibility(resolveAccessibility(chosen));
 *
 * "system" follows the operating system: Windows' and macOS's high-contrast and
 * increased-contrast settings, and their reduced-motion setting.
 */

/** The colour-vision modes, in the order Settings lists them. */
export const COLOR_VISION = ['none', 'red-green', 'blue-yellow', 'mono'];

/** Text size, as a share of the app's own: 100 % to 200 %. */
export const TEXT_SCALES = [1, 1.1, 1.25, 1.5, 1.75, 2];

/** What a new install starts with: follow the OS, no colour remap, 100 %. */
export const DEFAULTS = Object.freeze({
  colorVision: 'none',
  contrast: 'system', // 'system' | 'normal' | 'high'
  reduceMotion: 'system', // 'system' | 'on' | 'off'
  textScale: 1,
});

const query = (media, q) => {
  try {
    return Boolean(media && media(q).matches);
  } catch {
    return false;
  }
};

/** The settings made concrete: what to draw now. `media` is matchMedia (a test passes its own). */
export function resolveAccessibility(settings = DEFAULTS, media = globalThis.matchMedia?.bind(globalThis)) {
  const s = { ...DEFAULTS, ...settings };
  const colorVision = COLOR_VISION.includes(s.colorVision) ? s.colorVision : 'none';
  const highContrast =
    s.contrast === 'high' ||
    (s.contrast === 'system' && (query(media, '(prefers-contrast: more)') || query(media, '(forced-colors: active)')));
  const reduceMotion = s.reduceMotion === 'on' || (s.reduceMotion === 'system' && query(media, '(prefers-reduced-motion: reduce)'));
  const scale = Number(s.textScale);
  const textScale = Number.isFinite(scale) ? Math.min(2, Math.max(1, scale)) : 1;
  return { colorVision, highContrast, reduceMotion, textScale };
}

/** Writes the resolved settings onto the page (`<html>` by default). */
export function applyAccessibility(resolved, root = globalThis.document?.documentElement) {
  if (!root) return;
  if (resolved.colorVision === 'none') root.removeAttribute('data-color-vision');
  else root.setAttribute('data-color-vision', resolved.colorVision);
  root.setAttribute('data-contrast', resolved.highContrast ? 'high' : 'normal');
  root.setAttribute('data-reduce-motion', String(resolved.reduceMotion));
  root.style.zoom = resolved.textScale === 1 ? '' : String(resolved.textScale);
}

/**
 * Calls `onChange` whenever an OS setting that "system" follows changes.
 * Returns the cleanup.
 */
export function watchSystemAccessibility(onChange, media = globalThis.matchMedia?.bind(globalThis)) {
  if (!media) return () => {};
  const lists = ['(prefers-contrast: more)', '(forced-colors: active)', '(prefers-reduced-motion: reduce)'].map((q) => media(q));
  for (const list of lists) list.addEventListener?.('change', onChange);
  return () => {
    for (const list of lists) list.removeEventListener?.('change', onChange);
  };
}

/** WCAG 2.x contrast ratio of two `#rrggbb` colours (for the apps' own gates). */
export function contrastRatio(a, b) {
  const lum = (hex) => {
    const n = hex.replace('#', '');
    const c = [0, 2, 4].map((i) => parseInt(n.slice(i, i + 2), 16) / 255);
    const [r, g, bl] = c.map((v) => (v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * bl;
  };
  const [hi, lo] = [lum(a), lum(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}
