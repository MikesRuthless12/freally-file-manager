/**
 * ⛔ The docs site's gate — ported from Freally Flipcopy's
 * `scripts/site.test.mjs`, on Node's own test runner because this repository
 * has no root `package.json` (and so no Vitest) to run it with:
 *
 *     node --test scripts/site.test.mjs
 *
 *  - every relative link and source on every page resolves;
 *  - nothing is requested from a third party (no CDN, analytics, tracker or
 *    embedded font) — the only absolute URLs are links a reader clicks;
 *  - the 18 catalogues pass the locale rules (`scripts/lib/locales.mjs`: the
 *    same keys, actually translated, no mojibake), and English is exactly what
 *    the markup says; the changelog is translated whole in every language;
 *  - the owner's site rules (2026-10-01): dark only, a Flipcopy-style language
 *    picker of all 18, "Done" pills, no Report-a-bug link, never "free
 *    forever", and none of the words that must never be written.
 *
 * That the generated parts are current is `build-docs-site.mjs --check`'s job,
 * and that no page offers a download is `check-no-downloads.mjs`'s.
 */

import assert from 'node:assert/strict';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, it } from 'node:test';

import { CODES, problems } from './lib/locales.mjs';
import { textOf } from './lib/markdown.mjs';
import { lf, ROOT, SITE as DOCS } from './lib/site-common.mjs';

const PAGES = ['index.html', 'features.html', 'documentation.html', 'changelog.html'];
const html = Object.fromEntries(PAGES.map((p) => [p, lf(readFileSync(join(DOCS, p), 'utf8'))]));
const SITE_JS = readFileSync(join(DOCS, 'site.js'), 'utf8');
const SEARCH_JS = readFileSync(join(DOCS, 'search.js'), 'utf8');
const CSS = readFileSync(join(DOCS, 'styles.css'), 'utf8');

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
  de: {
    'ladder.version': '"Version" is the German word.',
  },
  fr: {
    'ladder.version': '"Version" is the French word.',
    'nav.documentation': '"Documentation" is the French word.',
    'docs.title': '"Documentation" is the French word.',
  },
  nl: {
    'docs.server.protocol': '"Protocol" is the Dutch word.',
  },
};

/** `data-i18n-attr="placeholder:search.placeholder"` as `[[attribute, key]]`. */
const attrPairs = (value) =>
  value.split(',').map((pair) => {
    const [attr, key] = pair.split(':');
    return [attr.trim(), key.trim()];
  });

/** Every `data-i18n` key on the pages, with the English the markup holds. */
function markupEnglish() {
  const out = new Map();
  for (const source of Object.values(html)) {
    for (const m of source.matchAll(/<(\w+)[^>]*?\sdata-i18n="([^"]+)"[^>]*>([\s\S]*?)<\/\1\s*>/g)) {
      out.set(m[2], textOf(m[3]));
    }
    for (const m of source.matchAll(/<\w+[^>]*data-i18n-attr="([^"]+)"[^>]*>/g)) {
      for (const [attr, key] of attrPairs(m[1])) {
        const value = new RegExp(`\\s${attr}="([^"]*)"`).exec(m[0])?.[1] ?? '';
        out.set(key, textOf(value));
      }
    }
  }
  return out;
}

const catalog = (code) => JSON.parse(readFileSync(join(DOCS, 'i18n', `${code}.json`), 'utf8'));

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

    it(`${page} loads nothing from a third party`, () => {
      const loads = [...html[page].matchAll(/<(?:script|img|video|source|iframe|link)\b[^>]*>/g)].map(
        (m) => m[0],
      );
      const remote = loads.filter((tag) => /\b(?:src|href|poster)="(?:[a-z]+:)?\/\//i.test(tag));
      assert.deepEqual(remote, []);
    });

    it(`${page} has Flipcopy's header: the icon, the name, the four pages and the picker`, () => {
      const header = /<header class="site-header">[\s\S]*?<\/header>/.exec(html[page])?.[0] ?? '';
      assert.match(header, /<img src="file-manager-icon\.png" alt="" width="28" height="28" \/>/);
      assert.match(header, /<span>Freally File Manager<\/span>/);
      const nav = [...header.matchAll(/<a href="([^"]+)" data-i18n="nav\.(\w+)"/g)].map((m) => m[1]);
      assert.deepEqual(nav, ['index.html', 'features.html', 'documentation.html', 'changelog.html']);
      assert.match(header, /<select class="locale"[^>]*data-i18n-attr="aria-label:nav\.language"/);
    });

    it(`${page} has no Report-a-bug link, no issue tracker and no mailto (owner)`, () => {
      const footer = /<footer[\s\S]*?<\/footer>/.exec(html[page])?.[0] ?? '';
      assert.doesNotMatch(footer, /report/i);
      assert.doesNotMatch(html[page], /href="mailto:|github\.com\/[^"]*\/issues|report\.html/i);
    });
  }

  it('the home page shows the icon at 96px', () => {
    assert.match(html['index.html'], /<img class="mark" src="file-manager-icon\.png" alt="" width="96" height="96" \/>/);
    assert.match(CSS, /\.hero img\.mark \{\s*width: 96px;\s*height: 96px;/);
  });

  it('the scripts build no absolute URL to load', () => {
    for (const [name, source] of [
      ['site.js', SITE_JS],
      ['search.js', SEARCH_JS],
    ]) {
      const code = source.replace(/\/\*[\s\S]*?\*\/|^\s*\/\/.*$/gm, '');
      assert.doesNotMatch(code, /(?:[a-z]+:)?\/\/[\w.-]+\.[a-z]{2,}/i, name);
      assert.doesNotMatch(code, /\bfetch\s*\(|XMLHttpRequest|sendBeacon|WebSocket/, name);
    }
  });

  it('the stylesheet imports nothing and embeds no font', () => {
    const css = CSS.replace(/\/\*[\s\S]*?\*\//g, '');
    assert.doesNotMatch(css, /@import|@font-face|url\(\s*['"]?(?:https?:)?\/\//);
  });

  it('is published as-is (no Jekyll)', () => {
    assert.ok(existsSync(join(DOCS, '.nojekyll')));
  });

  it('uses the Freally family palette, the same values as Flipcopy', () => {
    const FAMILY = {
      '--color-bg': '#090c09',
      '--color-surface': '#131813',
      '--color-surface-2': '#1a211a',
      '--color-border': '#27302a',
      '--color-primary': '#79d920',
      '--color-primary-hot': '#8cf523',
      '--color-on-primary': '#090c09',
      '--color-text': '#e8eaf0',
      '--color-text-2': '#9aa3b2',
      '--color-text-3': '#858fa0',
      '--color-success': '#4ade80',
      '--color-warning': '#fbbf24',
    };
    for (const [name, value] of Object.entries(FAMILY)) {
      assert.equal(new RegExp(`${name}:\\s*(#[0-9a-f]{6})`, 'i').exec(CSS)?.[1], value, name);
    }
  });
});

describe('the owner\'s site rules', () => {
  const everything = () => {
    const files = [...PAGES.map((p) => html[p]), SITE_JS, SEARCH_JS, CSS];
    for (const name of readdirSync(join(DOCS, 'i18n'))) {
      if (name.endsWith('.json')) files.push(readFileSync(join(DOCS, 'i18n', name), 'utf8'));
    }
    for (const name of readdirSync(join(DOCS, 'i18n', 'changelog'))) {
      files.push(readFileSync(join(DOCS, 'i18n', 'changelog', name), 'utf8'));
    }
    files.push(readFileSync(join(DOCS, 'ladder.json'), 'utf8'));
    files.push(readFileSync(join(ROOT, 'scripts', 'site', 'changelog.md'), 'utf8'));
    return files.join('\n');
  };

  it('is dark only: no light palette, no theme button, no light media query', () => {
    // Comments may name what the sheet refuses to do.
    assert.doesNotMatch(CSS.replace(/\/\*[\s\S]*?\*\//g, ''), /prefers-color-scheme/);
    assert.match(CSS, /color-scheme: dark;/);
    for (const page of PAGES) {
      assert.match(html[page], /<meta name="color-scheme" content="dark" \/>/, page);
      assert.doesNotMatch(html[page], /data-theme|theme-toggle|class="theme/i, page);
    }
    assert.doesNotMatch(SITE_JS, /prefers-color-scheme|data-theme/);
  });

  it('the picker offers exactly the 18, English first', () => {
    const picker = [...SITE_JS.matchAll(/\{ code: '([\w-]+)'/g)].map((m) => m[1]);
    assert.deepEqual(picker, CODES);
    assert.match(SITE_JS, /\{ code: 'ar', name: 'العربية', rtl: true \}/);
  });

  it('the ladder\'s pills say "Done", in every language', () => {
    assert.match(html['index.html'], /data-i18n="ladder\.state\.done">Done</);
    assert.doesNotMatch(html['index.html'], />\s*[Ll]anded\s*</);
    for (const code of CODES) assert.ok(catalog(code)['ladder.state.done'], code);
  });

  it('never promises "free forever", and says future versions may be sold', () => {
    const all = everything();
    // "might not be free forever" is the owner's own wording; a promise is not.
    assert.doesNotMatch(all, /(?<!not be )free forever|forever free|always be free|free for ever/i);
    for (const page of PAGES) assert.match(html[page], /future versions may be sold/, page);
  });

  it('never writes the words that must never be written', () => {
    // The pack names (scrubbed from every repository) and the product's old name.
    const banned = ['Cym' + 'atics', 'Ben' + 'zo', 'Star' + 'light', 'Copy' + 'That', 'Copy ' + 'That'];
    const all = everything();
    for (const word of banned) {
      assert.equal(all.toLowerCase().includes(word.toLowerCase()), false, `the site writes ${word}`);
    }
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
    for (const [key, value] of english) assert.equal(catalogs.en?.[key], value, key);
  });

  it('the 18 catalogues pass the locale rules: same keys, translated, no mojibake', () => {
    // A key is used when a page carries it, or `search.js` writes it itself.
    const used = new Set([
      ...english.keys(),
      ...Object.keys(catalogs.en ?? {}).filter((key) => SEARCH_JS.includes(`'${key}'`)),
    ]);
    assert.deepEqual(problems(catalogs, used, { preserved: INVARIANT, sameAsEnglish: SAME_AS_ENGLISH }), []);
  });

  it('each language but English has the catalogue script site.js loads', () => {
    assert.ok(SITE_JS.includes("'i18n/' + code + '.js'"));
    for (const code of CODES.filter((c) => c !== 'en')) {
      assert.ok(existsSync(join(DOCS, 'i18n', `${code}.js`)), `i18n/${code}.js`);
    }
    assert.equal(existsSync(join(DOCS, 'i18n', 'en.js')), false, 'English is the markup');
  });
});

/** ⛔ One changelog section per released rung, newest first. */
describe('the changelog', () => {
  const changelog = lf(readFileSync(join(ROOT, 'scripts', 'site', 'changelog.md'), 'utf8'));
  const headings = [...changelog.matchAll(/^## \[([^\]]+)\]/gm)].map((m) => `v${m[1]}`);
  const done = JSON.parse(readFileSync(join(DOCS, 'ladder.json'), 'utf8'))
    .rungs.filter((rung) => rung.state === 'done')
    .map((rung) => rung.version);

  it('has a section of its own for every rung the ladder calls done', () => {
    for (const version of done) assert.ok(headings.includes(version), `the changelog has no ${version}`);
  });

  it('lists each version once, newest first', () => {
    assert.equal(new Set(headings).size, headings.length);
    const order = (v) =>
      v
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

  it('carries no internal task IDs or phase numbers (the private changelog\'s)', () => {
    assert.doesNotMatch(changelog, /\bFFM-[A-Z]\d|\bPhase \d|\bBuild \d/);
  });

  const CHANGELOG_I18N = join(DOCS, 'i18n', 'changelog');
  const blocks = JSON.parse(readFileSync(join(CHANGELOG_I18N, 'en.json'), 'utf8'));

  it('keys every heading, paragraph and item on the page, and en.json is exactly those', () => {
    const page = html['changelog.html'];
    const body = page.slice(page.indexOf('<!-- CHANGELOG:START'), page.indexOf('<!-- CHANGELOG:END'));
    const unkeyed = [...body.matchAll(/<(h[2-6]|p|li)(\s[^>]*)?>/g)]
      .filter((m) => !/\sdata-i18n-html="/.test(m[2] ?? ''))
      .map((m) => m[0]);
    assert.deepEqual(unkeyed, []);
    const keys = new Set([...body.matchAll(/data-i18n-html="([^"]+)"/g)].map((m) => m[1]));
    assert.deepEqual([...keys].sort(), Object.keys(blocks).sort());
  });

  it('is translated whole in every language, keeping its code, link targets and bold', () => {
    const spans = (s) => (s.match(/`[^`]+`/g) ?? []).sort();
    const targets = (s) => [...s.matchAll(/\]\(([^)\s]+)\)/g)].map((m) => m[1]).sort();
    const bolds = (s) => (s.match(/\*\*/g) ?? []).length;
    for (const code of CODES.filter((c) => c !== 'en')) {
      const translated = JSON.parse(readFileSync(join(CHANGELOG_I18N, `${code}.json`), 'utf8'));
      assert.deepEqual(Object.keys(translated), Object.keys(blocks), `${code}: the keys of en.json, in its order`);
      for (const [key, english] of Object.entries(blocks)) {
        const text = translated[key];
        assert.equal(typeof text, 'string', `${code} ${key}`);
        assert.ok(text.trim() !== '' && text !== english, `${code} ${key} is translated`);
        assert.deepEqual(spans(text), spans(english), `${code} ${key}: code spans`);
        assert.deepEqual(targets(text), targets(english), `${code} ${key}: link targets`);
        assert.equal(bolds(text), bolds(english), `${code} ${key}: bold`);
      }
    }
  });

  it('is filled by site.js as HTML, and given back its English', () => {
    assert.ok(SITE_JS.includes("root.querySelectorAll('[data-i18n-html]')"));
    assert.match(SITE_JS, /strings === null \? englishMarkup :/);
    assert.match(SITE_JS, /\.innerHTML = markup;/);
  });
});
