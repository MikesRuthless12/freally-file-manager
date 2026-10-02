/**
 * The version ladder on the docs site's home page, decided in one place:
 * `docs/ladder.json` read and checked, for the generator and the site test.
 *
 * ⚠ Freally Flipcopy's `ladder.mjs` decided when its site may offer downloads
 * (from 1.0.0). This site never does: the owner's rule for the family's sites
 * is no download page, link or button at all, and `check-no-downloads.mjs`
 * enforces it whatever the version — so that half is not ported.
 */

import { readFileSync } from 'node:fs';
import { join } from 'node:path';

import { SITE } from './common.mjs';

/**
 * ⚠ Every rung's state is one of these, and the word is drawn as well as the
 * colour — a reader who cannot tell the green from the grey still reads "Done".
 */
export const STATE_WORDS = { done: 'Done', planned: 'Planned', goal: 'The goal' };

/**
 * The rungs, oldest first. Each has an `id` (its key: `ladder.rung.<id>`), a
 * `state`, a `summary` written for the site, and a `version` once it has one —
 * ⛔ a planned step is never given a version number nobody has decided on.
 */
export function readLadder() {
  return JSON.parse(readFileSync(join(SITE, 'ladder.json'), 'utf8')).rungs;
}
