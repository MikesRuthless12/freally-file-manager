/**
 * Plumbing the docs-site scripts share, written once: the repository root, the
 * site folder, and a directory walk. Ported from Freally Flipcopy's
 * `scripts/lib/common.mjs`, trimmed to what the site needs.
 */

import { readdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

/**
 * The repository root, whatever directory a script is run from — resolved from
 * this file's own path, so `node scripts/…` works from anywhere.
 */
export const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..');

/**
 * ⛔ The docs site is `docs/`, committed in this repository (unlike Flipcopy,
 * whose site is a nested private repository). Nothing private may ever be put
 * there.
 *
 * ⚠ Three things in `docs/` are not pages of the site, and no page links them:
 * `docs/mobile/` is the phone companion app, built from `apps/freally-mobile`
 * and served at `…/mobile/` because the app's pairing QR opens it there;
 * `docs/spec/` is the CDR-0 repository format and its conformance corpus; and
 * `docs/MANUAL-UAC-TEST.md` is a developer's runbook for the elevation prompt.
 * The site's gates still scan all three — a download or a forbidden word is
 * refused anywhere under `docs/`.
 */
export const SITE = join(ROOT, 'docs');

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
