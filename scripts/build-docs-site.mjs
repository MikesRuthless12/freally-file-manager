#!/usr/bin/env node
/**
 * ⛔⛔ **THE DOCS SITE'S GENERATED PARTS** — ported from Freally Flipcopy's
 * `scripts/build-docs-site.mjs`, so the Freally family's sites are built the
 * same way and look the same.
 *
 * ▶ Four things on the site are derived from something else, and each of them
 * is a place a public page could quietly stop matching the product:
 *
 *   1. **The ladder** on `index.html`, from `docs/ladder.json`.
 *   2. **`changelog.html`'s body**, from `scripts/site/changelog.md` — the
 *      public changelog, written for readers. ⚠ It is NOT `docs/CHANGELOG.md`:
 *      that file is the private working changelog (task IDs, internal phases,
 *      planned work), gitignored by policy and never published. The public one
 *      lives outside `docs/` so GitHub Pages never serves the raw Markdown, and
 *      under a name the `/docs/CHANGELOG.md` ignore rule cannot match on a
 *      case-insensitive checkout.
 *   3. **`i18n/<code>.js`**, one script per language from `docs/i18n/*.json`
 *      plus that language's changelog (`docs/i18n/changelog/<code>.json`),
 *      loaded by `site.js` only for the language a reader chose (a script, not
 *      a fetch, so the site works from `file://`).
 *   4. **`search-index.js`**, from the rendered pages themselves.
 *
 * ⛔ **`--check` is the gate and it writes nothing.** It regenerates in memory
 * and fails on any difference.
 *
 * ```
 * node scripts/build-docs-site.mjs          # write
 * node scripts/build-docs-site.mjs --check  # fail on drift (ci-local runs this)
 * ```
 *
 * ⚠ Plain Node, no dependencies: this repository has no root `package.json`.
 */

import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, readdirSync, unlinkSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { escapeHtml, renderInline, renderMarkdown, textOf } from './lib/markdown.mjs';
import { lf, ROOT, SITE } from './lib/site-common.mjs';

const DOCS = SITE;
const CHANGELOG_SOURCE = join(ROOT, 'scripts', 'site', 'changelog.md');
const CHECK = process.argv.includes('--check');

const problems = [];
const written = [];

/** A file's text with CRLF folded to LF, or `null` when it is not there. */
function current(path) {
  try {
    return lf(readFileSync(path, 'utf8'));
  } catch {
    return null;
  }
}

/**
 * Writes, or in `--check` mode compares and records a problem.
 *
 * ⚠ Compared with CRLF read as LF: a Windows checkout with `core.autocrlf`
 * must not read as drift (the site's files are also pinned to LF in
 * `.gitattributes`).
 */
function put(path, next, what) {
  const now = current(path);
  if (now === next) return;
  if (CHECK) {
    problems.push(
      now === null
        ? `⛔ ${what} has never been generated (${path} is missing)`
        : `⛔ ${what} is out of date — ${path}`,
    );
    return;
  }
  writeFileSync(path, next, 'utf8');
  written.push(what);
}

/** Replaces the text between two HTML comment markers. */
function betweenMarkers(source, name, replacement, path) {
  const start = `<!-- ${name}:START`;
  const end = `<!-- ${name}:END -->`;
  const from = source.indexOf(start);
  const to = source.indexOf(end);
  if (from === -1 || to === -1 || to < from) {
    problems.push(`⛔ ${path} has no ${name}:START / ${name}:END markers`);
    return source;
  }
  const afterStart = source.indexOf('-->', from) + '-->'.length;
  return source.slice(0, afterStart) + '\n' + replacement + '\n      ' + source.slice(to);
}

// ── 1. the ladder ───────────────────────────────────────────────────────────

/**
 * ⚠ Every rung's state is a word as well as a colour — a reader who cannot
 * tell the green from the grey still reads "Done" (owner, 2026-10-01: the
 * pills say "Done", never "landed", in every language).
 */
const STATE_WORDS = { done: 'Done', planned: 'Planned', goal: 'The goal', later: 'Later' };

function ladderRows() {
  const ladder = JSON.parse(readFileSync(join(DOCS, 'ladder.json'), 'utf8'));
  const rows = ['<tbody>'];
  for (const rung of ladder.rungs) {
    const word = STATE_WORDS[rung.state];
    if (word === undefined) {
      problems.push(
        `⛔ ${rung.version} has the state "${rung.state}", which is not one of ${Object.keys(STATE_WORDS).join(', ')}`,
      );
      continue;
    }
    rows.push('            <tr>');
    rows.push(`              <td><code>${escapeHtml(rung.version)}</code></td>`);
    rows.push(
      `              <td><span class="state state-${escapeHtml(rung.state)}" data-i18n="ladder.state.${escapeHtml(rung.state)}">${escapeHtml(word)}</span></td>`,
    );
    // Keyed like every other string, so the 18 catalogues translate the ladder
    // too; the site gate holds en.json to exactly this English.
    rows.push(
      `              <td data-i18n="ladder.rung.${escapeHtml(rung.version)}">${escapeHtml(rung.summary)}</td>`,
    );
    rows.push('            </tr>');
  }
  rows.push('          </tbody>');
  return rows.join('\n');
}

const indexPath = join(DOCS, 'index.html');
const indexNext = betweenMarkers(current(indexPath) ?? '', 'LADDER', ladderRows(), 'docs/index.html');
put(indexPath, indexNext, 'the version ladder on index.html');

// ── 2. the changelog ────────────────────────────────────────────────────────

/**
 * ⛔ **The changelog in every language the site has.**
 *
 * ▶ Each heading, paragraph and list item is keyed by its own English —
 * `changelog.` and the first twelve hex digits of its SHA-256 — and carries the
 * key as `data-i18n-html`, which `site.js` fills with that language's HTML.
 * `docs/i18n/changelog/en.json` is GENERATED: every key and its English
 * Markdown, in page order, which is what a translation is made from.
 * `docs/i18n/changelog/<code>.json` is the translation: the same keys, each
 * block's Markdown in that language.
 *
 * ⚠ **A changed block is an untranslated block, by construction**: new English
 * is a new key. A language missing a key fails the build and names the block.
 */
const CHANGELOG_I18N = join(DOCS, 'i18n', 'changelog');
const changelogEnglish = new Map();
const changelogKey = (markdown) => {
  const key = `changelog.${createHash('sha256').update(markdown).digest('hex').slice(0, 12)}`;
  changelogEnglish.set(key, markdown);
  return key;
};

const changelogPath = join(DOCS, 'changelog.html');
const changelogBody = renderMarkdown(lf(readFileSync(CHANGELOG_SOURCE, 'utf8')), {
  // ⚠ The page already has its `<h1>`; the document's own title is dropped.
  skipFirstHeading: true,
  blockKey: changelogKey,
})
  .split('\n')
  .map((line) => `      ${line}`)
  .join('\n');
const changelogNext = betweenMarkers(
  current(changelogPath) ?? '',
  'CHANGELOG',
  `      <h1 data-i18n="nav.changelog">Changelog</h1>\n${changelogBody}`,
  'docs/changelog.html',
);
put(changelogPath, changelogNext, "changelog.html's body");

if (!CHECK) mkdirSync(CHANGELOG_I18N, { recursive: true });
put(
  join(CHANGELOG_I18N, 'en.json'),
  `${JSON.stringify(Object.fromEntries(changelogEnglish), null, 2)}\n`,
  "the changelog's English blocks (i18n/changelog/en.json)",
);

/**
 * `code`'s changelog, as `{ key: HTML }` for its catalogue script — every block
 * the page has, or a problem naming each one it lacks.
 */
function changelogIn(code) {
  const path = join(CHANGELOG_I18N, `${code}.json`);
  const translated = existsSync(path) ? JSON.parse(readFileSync(path, 'utf8')) : {};
  const html = {};
  for (const key of changelogEnglish.keys()) {
    const markdown = translated[key];
    if (typeof markdown !== 'string' || markdown.trim() === '') {
      problems.push(
        `⛔ the changelog has no ${code} for ${key}: "${changelogEnglish.get(key).slice(0, 70)}…" (docs/i18n/changelog/${code}.json)`,
      );
      continue;
    }
    html[key] = renderInline(markdown);
  }
  const gone = Object.keys(translated).filter((key) => !changelogEnglish.has(key));
  if (gone.length > 0) {
    const kept = Object.fromEntries(
      Object.entries(translated).filter(([key]) => changelogEnglish.has(key)),
    );
    put(
      path,
      `${JSON.stringify(kept, null, 2)}\n`,
      `the ${code} changelog without ${gone.length} block(s) it no longer has`,
    );
  }
  return html;
}

// ── 3. the catalogues ───────────────────────────────────────────────────────

const localeFiles = readdirSync(join(DOCS, 'i18n'))
  .filter((name) => name.endsWith('.json'))
  .sort();

const catalogues = {};
for (const name of localeFiles) {
  const code = name.replace(/\.json$/, '');
  catalogues[code] = JSON.parse(readFileSync(join(DOCS, 'i18n', name), 'utf8'));
}

/**
 * ⛔ **One script per language, loaded only by a reader who chose it.**
 * `docs/i18n/<code>.js` adds that one catalogue to `window.FFM_I18N`, and
 * `site.js` adds its `<script>` when the language is chosen.
 *
 * ⛔ **English has no script, and that is not a gap.** Every translatable node
 * ships its English text in the markup — that is what makes the site readable
 * with JavaScript off — and `site.js` reads it back from there.
 */
const catalogueScripts = new Set();
for (const [code, strings] of Object.entries(catalogues)) {
  if (code === 'en') continue;
  const name = `${code}.js`;
  catalogueScripts.add(name);
  const script = [
    `/* ⛔ GENERATED by scripts/build-docs-site.mjs from docs/i18n/${code}.json.`,
    ' * Do not edit by hand — `node scripts/build-docs-site.mjs --check` fails if you do. */',
    `(window.FFM_I18N = window.FFM_I18N || {})[${JSON.stringify(code)}] = ${JSON.stringify({ ...strings, ...changelogIn(code) })};`,
    '',
  ].join('\n');
  put(join(DOCS, 'i18n', name), script, `the ${code} catalogue script (i18n/${name})`);
}

/**
 * A generated file with nothing left to generate it is stale: `--check` fails
 * on it and a build deletes it, so the site never serves a catalogue nobody
 * maintains.
 */
const stale = readdirSync(join(DOCS, 'i18n'))
  .filter((name) => name.endsWith('.js') && !catalogueScripts.has(name))
  .map((name) => join(DOCS, 'i18n', name))
  .filter((path) => existsSync(path));
for (const path of stale) {
  if (CHECK) {
    problems.push(`⛔ ${path} is generated by nothing any more — run the build to delete it`);
  } else {
    unlinkSync(path);
    written.push(`deleted ${path}`);
  }
}

// ── 4. the search index ─────────────────────────────────────────────────────

/**
 * ⛔ **Built from the RENDERED pages**, so a section that exists on the site is
 * findable and a section that does not is not.
 */
function sectionsOf(html, url) {
  const entries = [];
  const pattern = /<h([23])[^>]*\bid="([^"]+)"[^>]*>([\s\S]*?)<\/h\1>/g;
  const found = [];
  let match = pattern.exec(html);
  while (match !== null) {
    found.push({ at: match.index, end: pattern.lastIndex, id: match[2], title: textOf(match[3]) });
    match = pattern.exec(html);
  }
  for (let i = 0; i < found.length; i += 1) {
    const until = i + 1 < found.length ? found[i + 1].at : html.length;
    entries.push({
      url: `${url}#${found[i].id}`,
      heading: found[i].title,
      text: textOf(html.slice(found[i].end, until)).slice(0, 1200),
    });
  }
  return entries;
}

const pages = [
  ['index.html', indexNext],
  ['features.html', current(join(DOCS, 'features.html')) ?? ''],
  ['documentation.html', current(join(DOCS, 'documentation.html')) ?? ''],
  ['changelog.html', changelogNext],
];

const index = [];
for (const [url, html] of pages) index.push(...sectionsOf(html, url));

const searchJs = [
  '/*',
  ' * ⛔ GENERATED by scripts/build-docs-site.mjs from the rendered pages.',
  ' * Do not edit by hand.',
  ' *',
  ' * ⚠ There is no search service behind the box on this site. Typing in it',
  ' * contacts nothing — the index is this file, which the page already loaded.',
  ' */',
  `window.FFM_SEARCH_INDEX = ${JSON.stringify(index, null, 1)};`,
  '',
].join('\n');
put(join(DOCS, 'search-index.js'), searchJs, 'the search index (search-index.js)');

// ── report ──────────────────────────────────────────────────────────────────

if (problems.length > 0) {
  process.stderr.write('\n⛔ THE DOCS SITE IS OUT OF DATE\n');
  for (const problem of problems) process.stderr.write(`  · ${problem}\n`);
  process.stderr.write('\nRun `node scripts/build-docs-site.mjs` and commit the result.\n');
  process.exit(1);
}

if (CHECK) {
  process.stdout.write(
    `docs site: generated parts are current — ${localeFiles.length} locales, ` +
      `${index.length} indexed sections\n`,
  );
} else if (written.length === 0) {
  process.stdout.write('docs site: nothing changed\n');
} else {
  process.stdout.write(`docs site: wrote ${written.length} —\n`);
  for (const what of written) process.stdout.write(`  · ${what}\n`);
}
