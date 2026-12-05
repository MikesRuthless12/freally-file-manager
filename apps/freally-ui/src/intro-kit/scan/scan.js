/**
 * ⛔⛔ THE FREALLY INTRO, from 2026-12-04: silent, and the website's scanner over the app's logo
 * (the owner: "the image for the actual intro using the same thing as the website does on the
 * freallyproducts.com main page with the logo …, where that scanner type of bar goes down it
 * and then starts back at the top, it can do that like 4 times and then go right into the app";
 * "less "flashy" and more commercial looking"; "no music, nothing else").
 *
 * The app's logo, still and at one size, inside a transparent, frameless window centred on the
 * screen; the scanner band of freallyproducts.com's home page sweeps down over it twice,
 * then the window fades and the app opens. No sound, no scene, no WebGL. The intro takes no
 * mouse (the window ignores the cursor; this page mounts no cursor kit). It plays on the app's
 * first run only, and never again (the owner: "literally a first run splash screen and literally
 * never show again", "for all my apps"): no Skip setting. Reduced motion: the still logo,
 * briefly, with no sweep (`scan.css`).
 *
 * ⛔ Synced into each app, never edited there (check-intro-kit.mjs).
 */

/** How many times the band sweeps down over the logo (the owner, 2026-12-04: "let's make it 2
 * times … so it's 2 seconds for each one, that would be 4 seconds"). */
export const SWEEPS = 2;
/** One sweep, top to bottom, ms. */
export const SWEEP_MS = 2000;
/** The whole scan, ms: then the window leaves. */
export const SCAN_MS = SWEEPS * SWEEP_MS;
/** Reduced motion: the still logo, this long. */
export const STILL_MS = 900;
/** The fade on the way out, ms (the window's, as every Freally intro has it). */
export const LEAVE_MS = 420;

/** How long the intro shows before it leaves, ms. */
export function scanLength({ reducedMotion }) {
  return reducedMotion ? STILL_MS : SCAN_MS;
}

/**
 * Puts the logo and its scanner into `root` (the intro window's page) and returns the element.
 * `accent` is the band's colour as `"r g b"` (Freally green when not given).
 */
export function mountScan(root, { logo, alt = '', accent } = {}) {
  const doc = root.ownerDocument;
  const scan = doc.createElement('div');
  scan.className = 'freally-scan';
  scan.setAttribute('role', 'img');
  if (alt) scan.setAttribute('aria-label', alt);
  if (accent) scan.style.setProperty('--freally-scan-accent', accent);
  scan.style.setProperty('--freally-scan-sweep', `${SWEEP_MS}ms`);
  const frame = doc.createElement('div');
  frame.className = 'freally-scan__frame';
  const img = doc.createElement('img');
  img.className = 'freally-scan__logo';
  img.src = logo;
  img.alt = '';
  img.draggable = false;
  frame.append(img);
  scan.append(frame);
  root.append(scan);
  return scan;
}
