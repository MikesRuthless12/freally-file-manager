#!/usr/bin/env node
/**
 * ⛔⛔ **THE DOCS SITE IS BUILT BY THE FREALLY SITE KIT** — `docs/kit/build.mjs`,
 * copied whole and byte-identical into every Freally site from
 * `Freally Bugs/site-kit/kit` (owner, 2026-10-04: *"ensure all docs sites are
 * the same across the board"*). This script only runs it, so `ci-local.mjs`
 * and anyone used to the old name keep one command.
 *
 * ▶ What the site supplies, and the kit turns into the published pages:
 *
 *   docs/site.json                 the product: name, icon, pages, chips, strings
 *   docs/src/<page>.html           each page's own sections, in kit components
 *   docs/ladder.json               the road to 1.0
 *   scripts/site/changelog.md      the PUBLIC changelog (⚠ never the private,
 *                                  gitignored docs/CHANGELOG.md)
 *   docs/i18n/<code>.json          the site's strings in each of 17 languages
 *   docs/i18n/changelog/<code>.json  the changelog's blocks in each language
 *
 * and the kit writes `docs/{index,features,documentation,changelog}.html`,
 * `docs/i18n/en.json`, `docs/i18n/changelog/en.json`, `docs/i18n/<code>.js`
 * and `docs/search-index.js`.
 *
 * ```
 * node scripts/build-docs-site.mjs          # write
 * node scripts/build-docs-site.mjs --check  # write nothing; fail on drift (ci-local runs this)
 * ```
 *
 * ⛔ Never edit anything under `docs/kit/`: `--check` refuses a kit that
 * differs from its manifest. Re-sync it from Freally Bugs instead.
 *
 * ⚠ Plain Node, no dependencies: this repository has no root `package.json`.
 */

import { spawnSync } from 'node:child_process';
import { join } from 'node:path';

import { SITE } from './lib/site-common.mjs';

const run = spawnSync(process.execPath, [join(SITE, 'kit', 'build.mjs'), ...process.argv.slice(2)], {
  stdio: 'inherit',
});
if (run.error) throw run.error;
process.exit(run.status ?? 1);
