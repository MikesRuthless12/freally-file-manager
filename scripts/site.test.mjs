/**
 * ⛔ The docs site's gate, against what the Freally site kit builds
 * (`docs/kit/build.mjs`, owner, 2026-10-04: every Freally site the same format,
 * only the words differ). On Node's own test runner because this repository
 * has no root `package.json` (and so no Vitest) to run it with:
 *
 *     node --test scripts/site.test.mjs
 *
 *  - every relative link and source on every page resolves, and nothing is
 *    requested from a third party (no CDN, analytics, tracker or remote font) —
 *    the only absolute URLs are links a reader clicks;
 *  - the 18 catalogues pass the locale rules (`scripts/lib/locales.mjs`: the
 *    same keys, actually translated, no mojibake), English is exactly what the
 *    pages say, and the changelog is translated whole in every language;
 *  - the owner's site rules (2026-10-01): dark only in the Freally lime, a
 *    language picker of all 18, "Done" pills, no Report-a-bug link, free,
 *    forever (2026-11-30: never "free today" or "may be sold"), free software
 *    under the GNU AGPL (2026-12-04), no downloads
 *    (with `check-no-downloads.mjs`), every page keeps the Features page's
 *    comparison with the commercial tools, and none of the words that must
 *    never be written.
 *
 * That the pages are what the kit builds from `docs/src` — and that the kit is
 * the kit, byte for byte — is `build-docs-site.mjs --check`'s job.
 */

import assert from 'node:assert/strict';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, it } from 'node:test';

import { textOf } from '../docs/kit/markdown.mjs';
import { CODES, problems } from './lib/locales.mjs';
import { lf, ROOT, SITE as DOCS } from './lib/site-common.mjs';

const PAGES = ['index.html', 'features.html', 'documentation.html', 'changelog.html'];
const NAV = PAGES;
const html = Object.fromEntries(PAGES.map((p) => [p, lf(readFileSync(join(DOCS, p), 'utf8'))]));
const KIT = join(DOCS, 'kit');
const KIT_JS = readFileSync(join(KIT, 'kit.js'), 'utf8');
const CSS = readFileSync(join(KIT, 'kit.css'), 'utf8');
const SITE_JSON = JSON.parse(readFileSync(join(DOCS, 'site.json'), 'utf8'));
const CHANGELOG_MD = lf(readFileSync(join(ROOT, 'scripts', 'site', 'changelog.md'), 'utf8'));
const LADDER = JSON.parse(readFileSync(join(DOCS, 'ladder.json'), 'utf8'));

/** Words that are the same in every language on purpose: names and standards. */
const INVARIANT = [
  'Freally File Manager',
  'Freally',
  'Windows',
  'macOS',
  'Linux',
  'WebDAV',
  'HTTP',
  'S3',
  'SFTP',
  'FTP',
  'sftp',
  'scp',
  'FileZilla',
  'WinSCP',
  'rclone',
  'curl',
  'wget',
  'CDR-0',
  'restic',
  'Borg',
  'Kopia',
  'Robocopy',
  'FastCopy',
  'TeraCopy',
  'GoodSync',
  '→',
];

/**
 * Strings that are correctly the same as English in one language, each with
 * its reason — per locale and per key, never a blanket word list, and the
 * locale rules fail when an excuse outlives the match it excuses.
 */
const SAME_AS_ENGLISH = {
  nl: {
    'docs.server.protocol': '"Protocol" is the Dutch word.',
  },
};

/** Keys the kit owns (its own catalogues) or derives (changelog, manual). */
const notTheSites = (key) => /^(kit|changelog|manual)\./.test(key);

/** `data-i18n-attr="placeholder:a,aria-label:b"` as `[[attribute, key]]`. */
const attrPairs = (value) =>
  value.split(',').map((pair) => {
    const [attr, key] = pair.split(':');
    return [attr.trim(), key.trim()];
  });

const squash = (text) => text.replace(/\s+/g, ' ').trim();

/** Every site key on the pages, with the English the markup holds. */
function markupEnglish() {
  const out = new Map();
  for (const source of Object.values(html)) {
    for (const m of source.matchAll(/<(\w+)[^>]*?\sdata-i18n="([^"]+)"[^>]*>([\s\S]*?)<\/\1\s*>/g)) {
      out.set(m[2], textOf(m[3]));
    }
    for (const m of source.matchAll(/<(\w+)[^>]*?\sdata-i18n-html="([^"]+)"[^>]*>([\s\S]*?)<\/\1\s*>/g)) {
      out.set(m[2], squash(m[3]));
    }
    for (const m of source.matchAll(/<\w+[^>]*\sdata-cycle="([^"]+)"[^>]*\sdata-words="([^"]*)"[^>]*>/g)) {
      out.set(m[1], m[2]);
    }
    for (const m of source.matchAll(/<\w+[^>]*data-i18n-attr="([^"]+)"[^>]*>/g)) {
      for (const [attr, key] of attrPairs(m[1])) {
        const value = new RegExp(`\\s${attr}="([^"]*)"`).exec(m[0])?.[1] ?? '';
        out.set(key, textOf(value));
      }
    }
  }
  for (const key of [...out.keys()]) if (notTheSites(key)) out.delete(key);
  return out;
}

const catalog = (code) => JSON.parse(readFileSync(join(DOCS, 'i18n', `${code}.json`), 'utf8'));

/** A generated catalogue script (`i18n/<code>.js`), as the object it defines. */
function catalogueScript(code) {
  const source = readFileSync(join(DOCS, 'i18n', `${code}.js`), 'utf8');
  const json = /\]\s*=\s*(\{[\s\S]*\});\s*$/.exec(source)?.[1];
  assert.ok(json, `i18n/${code}.js defines its catalogue`);
  return JSON.parse(json);
}

/** Every file under `dir` with one of `exts`. */
function filesUnder(dir, exts) {
  const out = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) out.push(...filesUnder(path, exts));
    else if (exts.some((ext) => entry.name.endsWith(ext))) out.push(path);
  }
  return out;
}

/** Everything the site publishes or is built from, as one text. */
function everything() {
  const files = [
    ...PAGES.map((p) => join(DOCS, p)),
    join(DOCS, 'site.json'),
    join(DOCS, 'ladder.json'),
    join(DOCS, 'search-index.js'),
    join(ROOT, 'scripts', 'site', 'changelog.md'),
    ...filesUnder(join(DOCS, 'src'), ['.html']),
    ...filesUnder(join(DOCS, 'i18n'), ['.json', '.js']),
    ...filesUnder(KIT, ['.js', '.mjs', '.css', '.json', '.svg']),
  ];
  return files.map((path) => readFileSync(path, 'utf8')).join('\n');
}

describe('the docs site: files and requests', () => {
  for (const page of PAGES) {
    it(`${page} links only files that exist`, () => {
      const local = [...html[page].matchAll(/\b(?:href|src|poster)="([^"]+)"/g)]
        .map((m) => m[1])
        .filter((url) => !/^[a-z]+:|^\/\/|^#/i.test(url))
        .map((url) => url.replace(/[?#].*$/, ''));
      assert.ok(local.length > 3, `${page} has almost no local links`);
      for (const url of local) assert.ok(existsSync(join(DOCS, url)), `${page} links ${url}`);
    });

    it(`${page} loads nothing from a third party, and runs no inline script`, () => {
      const loads = [...html[page].matchAll(/<(?:script|img|video|source|iframe|link)\b[^>]*>/g)].map((m) => m[0]);
      const remote = loads.filter((tag) => /\b(?:src|href|poster)="(?:[a-z]+:)?\/\//i.test(tag));
      assert.deepEqual(remote, []);
      assert.doesNotMatch(html[page], /<script(?![^>]*\ssrc=)[^>]*>/);
    });

    it(`${page} has the family header: the icon, the name, the four pages and the picker`, () => {
      const header = /<header class="nav">[\s\S]*?<\/header>/.exec(html[page])?.[0] ?? '';
      assert.match(header, /<img src="file-manager-icon\.png" alt="" width="28" height="28" \/>/);
      assert.match(header, /<span>Freally File Manager<\/span>/);
      const nav = /<nav class="site-nav"[\s\S]*?<\/nav>/.exec(header)?.[0] ?? '';
      const links = [...nav.matchAll(/<a href="([^"]+)" data-i18n="kit\.nav\.\w+"/g)].map((m) => m[1]);
      assert.deepEqual(links, NAV);
      assert.match(header, /<select class="locale"[^>]*data-i18n-attr="aria-label:kit\.nav\.language"/);
    });

    it(`${page} has no Report-a-bug link, no issue tracker and no mailto (owner)`, () => {
      const footer = /<footer[\s\S]*?<\/footer>/.exec(html[page])?.[0] ?? '';
      assert.doesNotMatch(footer, /report/i);
      assert.doesNotMatch(html[page], /href="mailto:|github\.com\/[^"]*\/issues|report\.html|\/report\/"/i);
    });
  }

  it('the home page shows the green icon, a square PNG of 96px or more', () => {
    assert.equal(SITE_JSON.icon, 'file-manager-icon.png');
    assert.match(html['index.html'], /<img class="app-icon" src="file-manager-icon\.png"/);
    const png = readFileSync(join(DOCS, SITE_JSON.icon));
    assert.equal(png.subarray(1, 4).toString('latin1'), 'PNG');
    const [width, height] = [png.readUInt32BE(16), png.readUInt32BE(20)];
    assert.equal(width, height, 'square');
    assert.ok(width >= 96, `${width}px`);
  });

  it("the kit's script builds no absolute URL to load and talks to no server", () => {
    const code = KIT_JS.replace(/\/\*[\s\S]*?\*\/|^\s*\/\/.*$/gm, '');
    assert.doesNotMatch(code, /(?:[a-z]+:)?\/\/[\w.-]+\.[a-z]{2,}/i);
    assert.doesNotMatch(code, /\bfetch\s*\(|XMLHttpRequest|sendBeacon|WebSocket/);
  });

  it('the stylesheet imports nothing, and every font and image it names is on the site', () => {
    const css = CSS.replace(/\/\*[\s\S]*?\*\//g, '');
    assert.doesNotMatch(css, /@import/);
    for (const [, raw] of css.matchAll(/url\(\s*([^)]+?)\s*\)/g)) {
      const url = raw.replace(/^['"]|['"]$/g, '');
      if (url.startsWith('data:')) continue;
      assert.doesNotMatch(url, /^(?:[a-z]+:)?\/\//i, `kit.css loads ${url}`);
      assert.ok(existsSync(join(KIT, url)), `kit.css names ${url}, which is not on the site`);
    }
  });

  it('is published as-is (no Jekyll)', () => {
    assert.ok(existsSync(join(DOCS, '.nojekyll')));
  });

  it('the old hand-built site is gone: the kit replaces it', () => {
    for (const name of ['styles.css', 'site.js', 'search.js']) {
      assert.equal(existsSync(join(DOCS, name)), false, `docs/${name} is the old site's`);
    }
  });

  it('is the Freally family palette: the ground #090c09 and the lime #79d920', () => {
    assert.equal(/--bg-base:\s*(#[0-9a-f]{6})/i.exec(CSS)?.[1], '#090c09');
    assert.equal(/--accent:\s*(#[0-9a-f]{6})/i.exec(CSS)?.[1], '#79d920');
    assert.equal(/--accent-bright:\s*(#[0-9a-f]{6})/i.exec(CSS)?.[1], '#8cf523');
    for (const page of PAGES) assert.match(html[page], /<meta name="theme-color" content="#090c09" \/>/, page);
  });
});

describe("the owner's site rules", () => {
  it('is dark only: no light palette, no theme button, no light media query', () => {
    // Comments may name what the sheet refuses to do.
    assert.doesNotMatch(CSS.replace(/\/\*[\s\S]*?\*\//g, ''), /prefers-color-scheme/);
    assert.match(CSS, /color-scheme: dark;/);
    for (const page of PAGES) {
      assert.match(html[page], /<meta name="color-scheme" content="dark" \/>/, page);
      assert.doesNotMatch(html[page], /data-theme|theme-toggle|class="theme/i, page);
    }
    assert.doesNotMatch(KIT_JS.replace(/\/\*[\s\S]*?\*\/|^\s*\/\/.*$/gm, ''), /prefers-color-scheme|data-theme/);
  });

  it('the picker offers exactly the 18, English first, Arabic right to left', () => {
    const picker = [...KIT_JS.matchAll(/\{ code: '([\w-]+)'/g)].map((m) => m[1]);
    assert.deepEqual(picker, CODES);
    assert.match(KIT_JS, /\{ code: 'ar', name: 'العربية', rtl: true \}/);
  });

  it('the ladder\'s pills say "Done", in every language', () => {
    const pills = [...html['index.html'].matchAll(/<span class="state state-done" data-i18n="kit\.ladder\.done">([^<]+)</g)];
    assert.equal(pills.length, LADDER.rungs.filter((r) => r.state === 'done').length);
    for (const [, word] of pills) assert.equal(word, 'Done');
    assert.doesNotMatch(html['index.html'], />\s*[Ll]anded\s*</);
    for (const code of CODES.filter((c) => c !== 'en')) {
      const done = catalogueScript(code)['kit.ladder.done'];
      assert.ok(typeof done === 'string' && done.trim() !== '' && done !== 'Done', code);
    }
  });

  // ⛔ Owner, 2026-11-30: free, forever, never "free today" or "may be sold" (this test said the
  // opposite until 2026-12-04); free software under the GNU AGPL since 2026-12-04.
  it('says free, forever and the GNU AGPL on every page, and never that it is free only today', () => {
    assert.doesNotMatch(everything(), /free today|free to use today|may be sold|might not be free|all rights reserved|proprietary/i);
    for (const page of PAGES) {
      assert.match(html[page], /Free software under the GNU AGPL, version 3\. © Mike Weaver\. Free to use, forever\./, page);
    }
  });

  it('says there are no downloads, and offers none (check-no-downloads.mjs scans every file)', () => {
    assert.match(html['index.html'], /data-i18n="kit\.noDownloads">There are no downloads yet/);
    for (const page of PAGES) {
      assert.doesNotMatch(html[page], /<a\b[^>]*\sdownload(?=[\s=>])|href="[^"]*download[^"]*\.html"/i, page);
    }
    assert.equal(SITE_JSON.pages.includes('download'), false);
  });

  it('keeps the Features page and its comparison with the commercial tools', () => {
    assert.deepEqual(SITE_JSON.pages, ['index', 'features', 'documentation', 'changelog']);
    const table = /<table class="compare" id="compare-table">[\s\S]*?<\/table>/.exec(html['features.html'])?.[0] ?? '';
    const columns = [...table.matchAll(/<th scope="col"[^>]*>([\s\S]*?)<\/th>/g)].map((m) => textOf(m[1]));
    assert.deepEqual(columns.slice(1), [
      'Freally File Manager 1.0.0',
      'TeraCopy Pro 4',
      'Directory Opus 13',
      'Total Commander 11',
      'ForkLift 4',
      'Beyond Compare 5 Pro',
      'GoodSync Personal',
    ]);
    const rows = [...table.matchAll(/<tr>\s*<th scope="row"[\s\S]*?<\/tr>/g)].map((m) => m[0]);
    assert.ok(rows.length >= 9, `${rows.length} rows`);
    for (const row of rows) assert.equal([...row.matchAll(/<td\b/g)].length, 7, textOf(row).slice(0, 40));
    // ⛔ No tick characters and no emoji: the kit's drawn marks only.
    assert.doesNotMatch(table, /[✓✗◐✔✘❌✅]/u);
  });

  it('never writes the words that must never be written', () => {
    // The pack names (scrubbed from every repository) and the product's old name.
    const banned = ['Cym' + 'atics', 'Ben' + 'zo', 'Star' + 'light', 'Copy' + 'That', 'Copy ' + 'That'];
    const all = everything().toLowerCase();
    for (const word of banned) assert.equal(all.includes(word.toLowerCase()), false, `the site writes ${word}`);
  });

  it('carries no internal task IDs or phase numbers (the private plan\'s)', () => {
    const published = [CHANGELOG_MD, JSON.stringify(LADDER), ...PAGES.map((p) => textOf(html[p]))].join('\n');
    assert.doesNotMatch(published, /\bFFM-[A-Z]\d|\bPhase \d|\bBuild \d/);
  });
});

describe('the docs site: 18 languages', () => {
  const english = markupEnglish();
  const catalogs = Object.fromEntries(
    readdirSync(join(DOCS, 'i18n'))
      .filter((f) => f.endsWith('.json'))
      .map((f) => f.replace(/\.json$/, ''))
      .map((code) => [code, catalog(code)]),
  );

  it('en.json is exactly the English on the pages', () => {
    assert.ok(english.size > 200, `${english.size} keys`);
    for (const [key, value] of english) assert.equal(catalogs.en?.[key], value, key);
  });

  it('the 18 catalogues pass the locale rules: same keys, translated, no mojibake', () => {
    assert.deepEqual(problems(catalogs, new Set(english.keys()), { preserved: INVARIANT, sameAsEnglish: SAME_AS_ENGLISH }), []);
  });

  it('each language but English has its catalogue script, with every string the pages ask for', () => {
    const kitKeys = new Set();
    for (const source of Object.values(html)) {
      for (const m of source.matchAll(/data-i18n(?:-html)?="(kit\.[^"]+)"/g)) kitKeys.add(m[1]);
    }
    for (const code of CODES.filter((c) => c !== 'en')) {
      const strings = catalogueScript(code);
      for (const key of [...english.keys(), ...kitKeys]) {
        assert.ok(typeof strings[key] === 'string' && strings[key] !== '', `${code}: ${key}`);
      }
    }
    assert.equal(existsSync(join(DOCS, 'i18n', 'en.js')), false, 'English is the markup');
  });

  it('a translated headline keeps its colour contrast and its cycling words', () => {
    for (const code of CODES.filter((c) => c !== 'en')) {
      const headline = catalogs[code]['hero.headline'];
      assert.match(headline, /^<span class="hl-muted">[^<]+<\/span> ?<span class="cycle" data-cycle="hero\.cycle">[^<]+<\/span>$/, code);
      const words = catalogs[code]['hero.cycle'].split('|');
      assert.equal(words.length, english.get('hero.cycle').split('|').length, code);
      assert.ok(headline.includes(`>${words[0]}</span>`), `${code}: the headline starts on the first cycling word`);
    }
  });
});

/** ⛔ One changelog section per released rung, newest first. */
describe('the changelog', () => {
  const headings = [...CHANGELOG_MD.matchAll(/^## \[([^\]]+)\]/gm)].map((m) => `v${m[1]}`);
  const done = LADDER.rungs.filter((rung) => rung.state === 'done').map((rung) => rung.version);

  it('is the public changelog, never the private one', () => {
    assert.equal(SITE_JSON.changelog, '../scripts/site/changelog.md');
  });

  it('has a section of its own for every rung the ladder calls done', () => {
    for (const version of done) assert.ok(headings.includes(version), `the changelog has no ${version}`);
  });

  it('lists each version once, newest first', () => {
    assert.equal(new Set(headings).size, headings.length);
    // `[Unreleased]` is newer than every version: it sorts first.
    const order = (v) =>
      /unreleased/i.test(v)
        ? [Infinity, Infinity, Infinity]
        : v
            .slice(1)
            .split(/[.-]/)
            .map((n) => Number.parseInt(n, 10) || 0);
    const sorted = [...headings].sort((a, b) => {
      const [x, y] = [order(a), order(b)];
      for (let i = 0; i < 3; i += 1) if (x[i] !== y[i]) return y[i] - x[i];
      return 0;
    });
    assert.deepEqual(headings, sorted);
  });

  const CHANGELOG_I18N = join(DOCS, 'i18n', 'changelog');
  const blocks = JSON.parse(readFileSync(join(CHANGELOG_I18N, 'en.json'), 'utf8'));

  it('keys every heading, paragraph and item on the page, and en.json is exactly those', () => {
    const page = html['changelog.html'];
    const body = /<div class="releases">[\s\S]*?<\/div>\s*<\/div>\s*<\/section>/.exec(page)?.[0] ?? '';
    assert.ok(body.length > 1000, 'the page has its releases');
    const unkeyed = [...body.matchAll(/<(h[2-6]|p|li)(\s[^>]*)?>/g)]
      .filter((m) => !/\sdata-i18n-html="/.test(m[2] ?? ''))
      .map((m) => m[0]);
    assert.deepEqual(unkeyed, []);
    const keys = new Set([...body.matchAll(/data-i18n-html="([^"]+)"/g)].map((m) => m[1]));
    assert.deepEqual([...keys].sort(), Object.keys(blocks).sort());
    for (const version of done) assert.match(body, new RegExp(`class="release__ver">${version.replace(/\./g, '\\.')}<`));
  });

  it('is translated whole in every language, keeping its code, link targets and bold', () => {
    const spans = (s) => (s.match(/`[^`]+`/g) ?? []).sort();
    const targets = (s) => [...s.matchAll(/\]\(([^)\s]+)\)/g)].map((m) => m[1]).sort();
    const bolds = (s) => (s.match(/\*\*/g) ?? []).length;
    for (const code of CODES.filter((c) => c !== 'en')) {
      const translated = JSON.parse(readFileSync(join(CHANGELOG_I18N, `${code}.json`), 'utf8'));
      assert.deepEqual(Object.keys(translated), Object.keys(blocks), `${code}: the keys of en.json, in its order`);
      const script = catalogueScript(code);
      for (const [key, english] of Object.entries(blocks)) {
        const text = translated[key];
        assert.equal(typeof text, 'string', `${code} ${key}`);
        assert.ok(text.trim() !== '' && text !== english, `${code} ${key} is translated`);
        assert.deepEqual(spans(text), spans(english), `${code} ${key}: code spans`);
        assert.deepEqual(targets(text), targets(english), `${code} ${key}: link targets`);
        assert.equal(bolds(text), bolds(english), `${code} ${key}: bold`);
        assert.ok(typeof script[key] === 'string' && script[key] !== '', `${code} ${key}: in i18n/${code}.js`);
      }
    }
  });

  it('is filled by the kit as HTML, and given back its English', () => {
    assert.ok(KIT_JS.includes("querySelectorAll('[data-i18n-html]')"));
    assert.match(KIT_JS, /strings === null \? englishMarkup :/);
    assert.match(KIT_JS, /\.innerHTML = markup;/);
  });
});
