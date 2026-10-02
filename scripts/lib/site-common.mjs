/**
 * Plumbing the docs-site scripts share: where the repository and the site
 * are, and a directory walker. Ported from Freally Flipcopy's
 * `scripts/lib/common.mjs` (only the parts the site needs).
 *
 * ⚠ Unlike Flipcopy's, this site is not a private repository nested at
 * `docs/`: it is the tracked HTML in this repository's own `docs/`, so every
 * gate always has a site to read and none of them skips.
 */

import { readdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

/** The repository root, whatever directory a script is run from. */
export const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..');

/** The published site: GitHub Pages serves this folder as it is. */
export const SITE = join(ROOT, 'docs');

/**
 * ⛔ What the site serves but did not come from this site's design: the
 * phone app (a built Vite bundle) and the CDR-0 specification. The site's
 * gates read the four pages and their catalogues, never these.
 */
export const NOT_THE_SITE = new Set(['mobile', 'spec']);

/** A text file read with Windows line endings folded to `\n`. */
export const lf = (text) => text.replace(/\r\n/g, '\n');

/**
 * Every file under `dir`, recursively, as absolute paths. `skipDirs` are
 * directory names never entered; `ext` (a Set of lower-case extensions with the
 * dot) keeps only those files.
 */
export function* walk(dir, { skipDirs = new Set(), ext = null } = {}) {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const full = join(dir, entry.name);
    if (entry.isDirectory()) {
      if (!skipDirs.has(entry.name)) yield* walk(full, { skipDirs, ext });
    } else if (!ext || ext.has(entry.name.slice(entry.name.lastIndexOf('.')).toLowerCase())) {
      yield full;
    }
  }
}
