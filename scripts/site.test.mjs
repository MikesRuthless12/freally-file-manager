/**
 * ⛔ The docs site's gate — Freally Flipcopy's `scripts/site.test.mjs`, ported
 * to Node's own test runner (`node --test`), so it needs no dependency.
 *
 *  - every relative link and source on every page resolves;
 *  - nothing is requested from a third party (no CDN, analytics, tracker or
 *    embedded font) — the only absolute URLs are links a reader clicks;
 *  - dark only: no light palette, no theme button, no `prefers-color-scheme`;
 *  - the family's palette, pinned;
 *  - the 18 catalogs pass the locale rules (`scripts/lib/locales.mjs`: the same
 *    keys, actually translated, no mojibake), and English is exactly what the
 *    markup says; Arabic is right to left;
 *  - the owner's wording rules: "free today; future versions may be sold",
 *    never a promise of "free forever", no "Report a bug" link in the footer,
 *    and none of the words that must never be written;
 *  - the ladder and the changelog agree, and the changelog is whole in every
 *    language.
 *
 * That the generated parts (the ladder, the changelog, the catalogue scripts,
 * the search index) are current is `site:check`'s (`build-docs-site.mjs
 * --check`); that nothing offers a download is `check-no-downloads.mjs`'s.
 */

import assert from 'node:assert/strict';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, it } from 'node:test';

import { ROOT, SITE as DOCS, walk } from './lib/common.mjs';
import { readLadder, STATE_WORDS } from './lib/ladder.mjs';
import { CODES, problems } from './lib/locales.mjs';
import { textOf } from './lib/markdown.mjs';

const PAGES = ['index.html', 'features.html', 'documentation.html', 'changelog.html'];
const html = Object.fromEntries(PAGES.map((p) => [p, readFileSync(join(DOCS, p), 'utf8')]));
const SITE_JS = readFileSync(join(DOCS, 'site.js'), 'utf8');
const SEARCH_JS = readFileSync(join(DOCS, 'search.js'), 'utf8');
const CSS = readFileSync(join(DOCS, 'styles.css'), 'utf8');

/** Words that are the same in every language on purpose: names and standards. */
const INVARIANT = [
  'Freally Teleprompt',
  'Freally',
  'Windows',
  'macOS',
  'Linux',
  'BPM',
  'PDF',
  'RTF',
  'Word',
  'Markdown',
  'MIDI',
  'OSC',
  'Vosk',
  'GitHub',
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
};

/**
 * Changelog blocks that are correctly the same as English in one language,
 * keyed by the block's English, each with its reason.
 */
const CHANGELOG_SAME_AS_ENGLISH = {
  fr: {
    Documentation: '"Documentation" is the French word.',
  },
};

/** The Freally family's site palette — Flipcopy's, the green of the icon. */
const PALETTE = {
  '--color-bg': '#090c09',
  '--color-surface': '#131813',
  '--color-surface-2': '#1a211a',
  '--color-border': '#27302a',
  '--color-primary': '#79d920',
  '--color-primary-hot': '#8cf523',
  '--color-on-primary': '#090c09',
  '--color-signal': '#22d3ee',
  '--color-text': '#e8eaf0',
  '--color-text-2': '#9aa3b2',
  '--color-text-3': '#858fa0',
  '--color-success': '#4ade80',
  '--color-warning': '#fbbf24',
  '--color-error': '#f87171',
};

/**
 * The three words that must never be written (owner), held as character codes
 * so they never appear literally in this repository — the way Freally
 * Flipcopy's `check-product-names.mjs` holds the word it forbids. The one
 * exception, the instrument whose name begins with the third, is allowed.
 */
const NEVER = [
  [67, 121, 109, 97, 116, 105, 99, 115],
  [66, 101, 110, 122, 111],
  [83, 116, 97, 114, 108, 105, 103, 104, 116],
].map((codes) => String.fromCharCode(...codes));
const FORBIDDEN = new RegExp(
  String.raw`\b(?:${NEVER[0]}|${NEVER[1]}|${NEVER[2]}(?! Piano))\b`,
  'i',
);

/**
 * `data-i18n-attr="placeholder:search.placeholder"` as `[[attribute, key]]`,
 * both halves trimmed — exactly `attrPairs` in `docs/site.js`.
 */
const attrPairs = (value) =>
  value.split(',').map((pair) => {
    const [attr, key] = pair.split(':');
    return [attr.trim(), key.trim()];
  });

/** Every `data-i18n` key on the pages, with the English the markup holds. */
function markupEnglish() {
  const out = new Map();
  for (const source of Object.values(html)) {
    for (const m of source.matchAll(
      /<(\w+)[^>]*?\sdata-i18n="([^"]+)"[^>]*>([\s\S]*?)<\/\1\s*>/g,
    )) {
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
      assert.ok(local.length > 3);
      for (const url of local) assert.ok(existsSync(join(DOCS, url)), url);
    });

    it(`${page} loads nothing from a third party`, () => {
      const loads = [
        ...html[page].matchAll(/<(?:script|img|video|source|iframe|link)\b[^>]*>/g),
      ].map((m) => m[0]);
      const remote = loads.filter((tag) => /\b(?:src|href|poster)="(?:[a-z]+:)?\/\//i.test(tag));
      assert.deepEqual(remote, []);
    });

    it(`${page} wears the green icon, never the old one`, () => {
      assert.match(html[page], /<img src="teleprompt-icon\.png" alt="" width="28" height="28" \/>/);
      assert.doesNotMatch(html[page], /freally-icon\.png/);
    });
  }

  it("the home page's hero shows the icon at 96px", () => {
    assert.match(
      html['index.html'],
      /<section class="hero">\s*<img class="mark" src="teleprompt-icon\.png" alt="" width="96" height="96" \/>/,
    );
    assert.match(CSS, /\.hero img\.mark \{\s*width: 96px;\s*height: 96px;/);
  });

  it('the scripts build no absolute URL to load, and fetch nothing', () => {
    for (const [name, source] of [
      ['site.js', SITE_JS],
      ['search.js', SEARCH_JS],
    ]) {
      const code = source.replace(/\/\*[\s\S]*?\*\/|^\s*\/\/.*$/gm, '');
      assert.doesNotMatch(code, /(?:[a-z]+:)?\/\/[\w.-]+\.[a-z]{2,}/i, name);
      assert.doesNotMatch(code, /\bfetch\s*\(|XMLHttpRequest|sendBeacon|WebSocket/, name);
    }
  });

  it('no page carries a script of its own', () => {
    for (const [page, source] of Object.entries(html)) {
      assert.doesNotMatch(source, /<script>(?!<\/script>)/, page);
      assert.doesNotMatch(source, /<script(?![^>]*\ssrc=)[^>]*>/, page);
    }
  });

  it('the stylesheet imports nothing and embeds no font', () => {
    // Comments may name what the sheet refuses to do.
    const css = CSS.replace(/\/\*[\s\S]*?\*\//g, '');
    assert.doesNotMatch(css, /@import|@font-face|url\(\s*['"]?(?:https?:)?\/\//);
  });

  it('links no private repository: the source code is private', () => {
    for (const file of walk(DOCS, { ext: new Set(['.html', '.js', '.json']) })) {
      assert.doesNotMatch(
        readFileSync(file, 'utf8'),
        /github\.com\/MikesRuthless12/i,
        file,
      );
    }
  });
});

describe('the docs site: dark only', () => {
  it('has no light palette, no colour-scheme query and no theme button', () => {
    const css = CSS.replace(/\/\*[\s\S]*?\*\//g, '');
    assert.doesNotMatch(css, /prefers-color-scheme/);
    assert.doesNotMatch(css, /\[data-theme|\.light\b|theme-toggle/);
    assert.match(css, /:root \{\s*color-scheme: dark;/);
    const code = SITE_JS.replace(/\/\*[\s\S]*?\*\/|^\s*\/\/.*$/gm, '');
    assert.doesNotMatch(code, /prefers-color-scheme|data-theme|setTheme|theme/i);
    for (const [page, source] of Object.entries(html)) {
      assert.match(source, /<meta name="color-scheme" content="dark" \/>/, page);
      assert.doesNotMatch(source, /prefers-color-scheme|data-theme|class="theme/i, page);
    }
  });

  it("uses the Freally family's palette", () => {
    const value = (name) => new RegExp(`${name}:\\s*(#[0-9a-f]{6})`, 'i').exec(CSS)?.[1];
    for (const [name, hex] of Object.entries(PALETTE)) assert.equal(value(name), hex, name);
  });
});

describe("the docs site: the owner's wording", () => {
  const english = markupEnglish();
  const catalogs = Object.fromEntries(
    readdirSync(join(DOCS, 'i18n'))
      .filter((f) => f.endsWith('.json'))
      .map((f) => [f.replace(/\.json$/, ''), catalog(f.replace(/\.json$/, ''))]),
  );

  it('says "free today; future versions may be sold" on every page, and never promises free forever', () => {
    for (const [page, source] of Object.entries(html)) {
      const text = textOf(source);
      assert.match(text, /Free to use today; future versions may be sold\./, page);
      // ⛔ Only ever the negation the owner chose: "might not be free forever".
      assert.doesNotMatch(text.replace(/might not be free forever/gi, ''), /free forever|always free|free for life/i, page);
    }
    assert.equal(
      english.get('notice.price'),
      'Freally Teleprompt is free today, but it might not be free forever: future versions may be sold.',
    );
  });

  it('has no "Report a bug" link in the footer', () => {
    for (const [page, source] of Object.entries(html)) {
      const footer = /<footer class="site-footer">[\s\S]*?<\/footer>/.exec(source)?.[0] ?? '';
      assert.ok(footer !== '', `${page} has no footer`);
      assert.doesNotMatch(footer, /<a\b/, `${page}: the footer carries a link`);
      assert.doesNotMatch(footer, /report/i, `${page}: the footer mentions a report`);
    }
  });

  it('never writes the forbidden words, on any page or in any language', () => {
    for (const file of walk(DOCS, { ext: new Set(['.html', '.js', '.json', '.css']) })) {
      assert.doesNotMatch(readFileSync(file, 'utf8'), FORBIDDEN, file);
    }
    assert.doesNotMatch(readFileSync(join(ROOT, 'CHANGELOG.md'), 'utf8'), FORBIDDEN);
    assert.ok(Object.keys(catalogs).length > 0);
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

  it('the picker offers exactly the 18, English first, with Arabic right to left', () => {
    const picker = [...SITE_JS.matchAll(/\{ code: '([\w-]+)'/g)].map((m) => m[1]);
    assert.deepEqual(picker, CODES);
    assert.match(SITE_JS, /\{ code: 'ar', name: 'العربية', rtl: true \}/);
    assert.match(SITE_JS, /document\.documentElement\.dir = locale\.rtl === true \? 'rtl' : 'ltr';/);
  });

  it('every page has the picker', () => {
    for (const [page, source] of Object.entries(html)) {
      assert.match(source, /<select class="locale"[^>]*data-i18n-attr="aria-label:nav\.language"/, page);
    }
  });

  it('en.json is exactly the English on the pages', () => {
    for (const [key, value] of english) assert.equal(catalogs.en?.[key], value, key);
  });

  it('every pill is translated, unless it is a name', () => {
    for (const [page, source] of Object.entries(html)) {
      for (const [, list] of source.matchAll(/<ul class="chips">([\s\S]*?)<\/ul>/g)) {
        for (const [, attrs, text] of list.matchAll(/<li([^>]*)>([^<]*)<\/li>/g)) {
          if (/data-i18n=/.test(attrs)) continue;
          assert.ok(INVARIANT.includes(text.trim()), `${page}: the pill "${text}" is not translated`);
        }
      }
    }
  });

  it('the 18 catalogs pass the locale rules: same keys, translated, no mojibake', () => {
    // A key is used when a page carries it, or `search.js` writes it itself.
    const used = new Set([
      ...english.keys(),
      ...Object.keys(catalogs.en ?? {}).filter((key) => SEARCH_JS.includes(`'${key}'`)),
    ]);
    assert.deepEqual(
      problems(catalogs, used, { preserved: INVARIANT, sameAsEnglish: SAME_AS_ENGLISH }),
      [],
    );
  });

  it('each language but English has the catalogue script site.js loads', () => {
    assert.ok(SITE_JS.includes("'i18n/' + code + '.js'"));
    for (const code of CODES.filter((c) => c !== 'en')) {
      assert.ok(existsSync(join(DOCS, 'i18n', `${code}.js`)), `i18n/${code}.js`);
    }
    assert.equal(existsSync(join(DOCS, 'i18n', 'en.js')), false, 'English is the markup');
  });
});

/**
 * ⛔ The ladder and the changelog agree: one changelog section per released
 * rung, and a planned step never carries a version number nobody decided on.
 */
describe('the ladder and the changelog', () => {
  const changelog = readFileSync(join(ROOT, 'CHANGELOG.md'), 'utf8');
  const headings = [...changelog.matchAll(/^## \[([^\]]+)\]/gm)].map((m) => m[1]);
  const versions = headings.filter((h) => h !== 'Unreleased').map((h) => `v${h}`);
  const rungs = readLadder();

  it('every rung has a known state and a unique id, and only a released or goal rung a version', () => {
    const ids = rungs.map((r) => r.id);
    assert.equal(new Set(ids).size, ids.length);
    for (const rung of rungs) {
      assert.ok(rung.state in STATE_WORDS, rung.id);
      if (rung.state === 'planned') assert.equal(rung.version, undefined, rung.id);
      else assert.match(rung.version ?? '', /^v\d+\.\d+\.\d+$/, rung.id);
    }
  });

  it('has a changelog section for every rung it calls done, and calls every release done', () => {
    const done = rungs.filter((r) => r.state === 'done').map((r) => r.version);
    for (const version of done) assert.ok(versions.includes(version), `CHANGELOG.md has no ${version}`);
    for (const version of versions) assert.ok(done.includes(version), `the ladder misses ${version}`);
  });

  it('lists each version once, newest first', () => {
    assert.equal(new Set(versions).size, versions.length);
    const order = (v) =>
      v
        .slice(1)
        .split('.')
        .map((n) => Number.parseInt(n, 10) || 0);
    const sorted = [...versions].sort((a, b) => {
      const [x, y] = [order(a), order(b)];
      for (let i = 0; i < 3; i += 1) if (x[i] !== y[i]) return y[i] - x[i];
      return 0;
    });
    assert.deepEqual(versions, sorted);
  });

  // ⛔ The changelog in every language the site has. `build-docs-site.mjs` keys
  // each block by its English and refuses a language missing one; these hold
  // the page, the translations and `site.js` to it.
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
      const excused = CHANGELOG_SAME_AS_ENGLISH[code] ?? {};
      for (const [key, english] of Object.entries(blocks)) {
        const text = translated[key];
        assert.equal(typeof text, 'string', `${code} ${key}`);
        assert.ok(text.trim() !== '', `${code} ${key} is empty`);
        assert.ok(text !== english || english in excused, `${code} ${key} is not translated`);
        assert.deepEqual(spans(text), spans(english), `${code} ${key}: code spans`);
        assert.deepEqual(targets(text), targets(english), `${code} ${key}: link targets`);
        assert.equal(bolds(text), bolds(english), `${code} ${key}: bold`);
      }
      for (const english of Object.keys(excused)) {
        const key = Object.keys(blocks).find((k) => blocks[k] === english);
        assert.ok(key !== undefined && translated[key] === english, `${code}: the excuse for "${english}" is stale`);
      }
    }
  });

  it('is filled by site.js as HTML, and given back its English', () => {
    assert.ok(SITE_JS.includes("root.querySelectorAll('[data-i18n-html]')"));
    assert.match(SITE_JS, /strings === null \? englishMarkup :/);
    assert.match(SITE_JS, /\.innerHTML = markup;/);
  });
});
