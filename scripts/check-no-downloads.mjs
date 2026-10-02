#!/usr/bin/env node
/**
 * ⛔ No downloads on the docs site — no download page, link or button.
 *
 * ▶ Ported from Freally Flipcopy's gate. Flipcopy's opens at its 1.0.0;
 * ⚠ this one does not open at any version. Freally File Manager is already
 * past 1.0.0 — its old site carried a Download menu of seven installers — and
 * the owner's rule for the family's sites (2026-10-01: *"remove those download
 * links now"*) is that the site offers no downloads at all. So
 * any page or script under `docs/` that links a release asset, a GitHub
 * releases page, an installer, the updater's manifest, carries a `download`
 * attribute, or labels a link or button "Download" fails the run. A gate, not
 * a promise.
 */

import { readFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { exit } from 'node:process';

import { ROOT, SITE, walk } from './lib/common.mjs';

/** The public site's files: everything under docs/ is published as-is. */
const SITE_EXT = new Set([
  '.html',
  '.js',
  '.mjs',
  '.json',
  '.css',
  '.xml',
  '.txt',
  '.webmanifest',
]);

/** An installer, archive or app bundle, by extension. */
const EXT = String.raw`\.(?:exe|msi|dmg|pkg|zip|tar\.gz|tgz|appimage|deb|rpm)`;
const ASSET = new RegExp(String.raw`${EXT}\b`, 'i');
const RULES = [
  [/releases\/(?:download|latest)/i, 'a GitHub release asset URL'],
  [/github\.com\/[^\s"'<>]+\/releases\b/i, 'a link to a releases page'],
  // The attribute itself (`<a download …>`), not the word inside a URL.
  [/<a\b[^>]*\sdownload(?=[\s=>])/i, 'a download attribute'],
  [
    new RegExp(String.raw`href\s*=\s*["'][^"']*${EXT}["']`, 'i'),
    'a link to an installer or bundle',
  ],
  [/latest\.json/i, "the updater's manifest"],
  // A link, button or menu whose own text offers a download (the old site's
  // was a `<summary>Download ▾`). Prose that says "nothing is downloaded" is
  // not a control and does not match.
  [/<(?:a|button|summary)\b[^>]*>[^<]*\bdownload/i, 'a download link, button or menu'],
];

const findings = [];
let scanned = 0;
for (const file of walk(SITE, { ext: SITE_EXT })) {
  scanned += 1;
  const where = relative(ROOT, file);
  readFileSync(file, 'utf8')
    .split('\n')
    .forEach((line, at) => {
      for (const [pattern, what] of RULES) {
        if (pattern.test(line))
          findings.push(`${where}:${at + 1}: ${what}: ${line.trim().slice(0, 100)}`);
      }
      // Every URL on the line, not only the first.
      for (const [url] of line.matchAll(/https?:\/\/\S+/g)) {
        if (ASSET.test(url)) findings.push(`${where}:${at + 1}: an asset URL: ${url}`);
      }
    });
}

if (scanned === 0) {
  console.error(
    'check-no-downloads: no site files found under docs/ — the gate is looking in the wrong place',
  );
  exit(1);
}
if (findings.length) {
  console.error('check-no-downloads: the docs site offers a download:');
  for (const f of findings) console.error(`  - ${f}`);
  console.error('The site has no downloads at all — no page, link or button (owner, 2026-10-01).');
  exit(1);
}
console.log(`check-no-downloads: ${scanned} site files, no download anywhere`);
