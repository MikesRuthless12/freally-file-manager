#!/usr/bin/env node
/**
 * ⛔ No downloads on the docs site — ported from Freally Flipcopy's
 * `scripts/check-no-downloads.mjs`.
 *
 * ▶ The owner, 2026-10-01: *"i also do not want to have downloads on any of my
 * sites for any of my apps yet"* — no download links, no download buttons and
 * no Download page or nav item, for every Freally app.
 *
 * ⚠ **Not version-gated, unlike Flipcopy's.** Flipcopy's gate opens at its own
 * `v1.0.0`; this repository is already at 1.0.0, so a version gate would open
 * it on day one. Lifting this rule is the owner's call, made by editing this
 * file — never by a version bump.
 *
 * Every page, script, stylesheet and data file the site publishes is read
 * (the phone app's built bundle under `docs/mobile/` too: it is served from the
 * same site), and any of these fails the run: a GitHub release-asset URL, a
 * link to a repository's Releases page, a `download` attribute, a link to an
 * installer or archive, a link to a download page, or the update manifest.
 *
 * ⛔ And the build workflows (release.yml, ci.yml) keep nothing: every step that
 * uploads a build or touches a release is switched off (`if: ${{ false }}`, on
 * the step or its job). The owner, 2026-12-05, *No installer on GitHub, ever*
 * (global CLAUDE.md); checked before the repository went public (2026-12-06).
 * Test screenshots and logs are not builds: visual-smoke.yml's renders stay.
 */

import { readFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { argv, exit } from 'node:process';
import { fileURLToPath } from 'node:url';

import { ROOT, SITE, walk } from './lib/site-common.mjs';

/** The public site's files. */
const SITE_EXT = new Set(['.html', '.js', '.mjs', '.json', '.css', '.xml', '.txt', '.webmanifest']);

/** An installer, archive or package, by extension. */
const EXT = String.raw`\.(?:exe|msi|msix|dmg|pkg|zip|7z|tar\.gz|tgz|appimage|deb|rpm|flatpak(?:ref)?|snap)`;
const ASSET = new RegExp(String.raw`${EXT}\b`, 'i');
const RULES = [
  [/releases\/(?:download|latest)/i, 'a GitHub release asset URL'],
  [/github\.com\/[^\s"'<>]+\/releases\b/i, "a link to a repository's Releases page"],
  // The attribute itself (`<a download …>`), not the word inside a URL.
  [/<a\b[^>]*\sdownload(?=[\s=>])/i, 'a download attribute'],
  [new RegExp(String.raw`href\s*=\s*["'][^"']*${EXT}["']`, 'i'), 'a link to an installer or archive'],
  [/href\s*=\s*["'][^"']*download[^"']*\.html/i, 'a link to a download page'],
  [/latest\.json/i, 'the update manifest'],
];

/** A line that uploads a build or touches a release. */
const UPLOAD = /uses:\s*(?:actions\/upload-artifact|softprops\/action-gh-release)|\bgh release (?:upload|create|edit)\b/;
/** A step's or a job's `if:` that never runs. */
const OFF = /^\s*if:\s*(?:\$\{\{\s*false\s*\}\}|false)\s*$/;
const STEP = /^\s*-\s+(?:name|uses|run):/;
const JOB = /^ {2}[A-Za-z0-9_-]+:\s*$/;

/**
 * The names of a workflow's steps that upload a build or touch a release and
 * would run: neither the step nor its job is switched off.
 *
 * @param {string} yml
 * @returns {string[]}
 */
export function activeUploads(yml) {
  const lines = yml.split(/\r?\n/);
  const found = [];
  lines.forEach((line, at) => {
    if (!UPLOAD.test(line)) return;
    let start = at;
    while (start > 0 && !STEP.test(lines[start])) start -= 1;
    let end = at + 1;
    while (end < lines.length && !STEP.test(lines[end]) && !JOB.test(lines[end])) end += 1;
    if (lines.slice(start, end).some((l) => OFF.test(l))) return;
    let job = start;
    while (job > 0 && !JOB.test(lines[job])) job -= 1;
    const head = lines.slice(job, start).filter((l) => !/^\s*steps:\s*$/.test(l));
    if (head.some((l) => /^ {4}if:/.test(l) && OFF.test(l))) return;
    const named = /^\s*-\s+name:\s*(.+?)\s*$/.exec(lines[start]);
    found.push(named ? named[1] : line.trim());
  });
  return found;
}

const isMain = argv[1] && fileURLToPath(import.meta.url) === argv[1];
if (isMain) {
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
  console.error('No Freally site offers downloads yet (owner, 2026-10-01).');
  exit(1);
}
for (const name of ['release.yml', 'ci.yml']) {
  const yml = readFileSync(join(ROOT, '.github', 'workflows', name), 'utf8');
  for (const step of activeUploads(yml)) findings.push(`.github/workflows/${name}: "${step}" uploads a build or a release`);
}
if (findings.length) {
  console.error('check-no-downloads: a workflow keeps a build:');
  for (const f of findings) console.error(`  - ${f}`);
  console.error('No installer on GitHub, ever (owner, 2026-12-05).');
  exit(1);
}
console.log(`check-no-downloads: ${scanned} site files, no download anywhere; the workflows keep nothing`);
}
