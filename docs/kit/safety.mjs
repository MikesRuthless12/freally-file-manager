/**
 * ⛔ What a Freally page may load, link and run, checked tag by tag.
 *
 * Gemini's review of the site kit (2026-12-01; Home's S-1 and S-3, every site
 * the same) found the build's old check a set of regular expressions: an
 * `href` before its `rel`, `srcset`, `poster`, `<object data>`, `<SCRIPT>`,
 * `onclick=`, a `<style>` block or `style='…'` all went past it, and the
 * translations' rich strings were never looked at at all. So every opening
 * tag is read here the way a browser reads it (any case, any attribute order,
 * either quote, `/` between attributes), and judged by one set of rules:
 *
 * - **resources** (`src`, `srcset`, `poster`, `data`, `action`, a `<link>`'s
 *   `href`, …) are this site's own files, never another origin;
 * - **links** (`<a href>`, `<area href>`) are https, or this site's own;
 * - **no script but a file**, no event handler, no inline style, no `<style>`,
 *   no frame, object, embed or `<base>`, no `<meta http-equiv="refresh">`;
 * - **a translation's markup** carries only tags its English has
 *   (`markupWithin`), so a language file can never add a link, a script or a
 *   form the English page, which is checked, does not have.
 */

const FORBIDDEN = new Set(['style', 'iframe', 'frame', 'frameset', 'object', 'embed', 'applet', 'base', 'portal']);

/** Attributes holding a URL the page loads. */
const RESOURCE = new Set(['src', 'srcset', 'poster', 'data', 'action', 'formaction', 'background', 'ping', 'xlink:href']);

/** The few character references a URL could hide behind, decoded. */
export function decodeRefs(text) {
  return String(text).replace(/&(#x[0-9a-f]+|#\d+|amp|quot|apos|lt|gt|colon|tab|newline|sol);?/gi, (whole, ref) => {
    const r = ref.toLowerCase();
    if (r.startsWith('#x')) return String.fromCodePoint(parseInt(r.slice(2), 16));
    if (r.startsWith('#')) return String.fromCodePoint(parseInt(r.slice(1), 10));
    return { amp: '&', quot: '"', apos: "'", lt: '<', gt: '>', colon: ':', tab: '\t', newline: '\n', sol: '/' }[r] ?? whole;
  });
}

/**
 * Every opening tag, as a browser's tokenizer would see it: `{ name, attrs }`,
 * names lower-cased, values with their character references decoded. Comments
 * are skipped; a `<script>` or `<style>`'s text is not read as markup.
 */
export function tagsOf(html) {
  const s = String(html);
  const tags = [];
  let i = 0;
  while ((i = s.indexOf('<', i)) !== -1) {
    if (s.startsWith('<!--', i)) {
      // A browser ends a comment at `-->`, and at `<!-->`, `<!--->` and `--!>`
      // too: anything after one of those is markup again.
      if (s.startsWith('<!-->', i)) i += 5;
      else if (s.startsWith('<!--->', i)) i += 6;
      else {
        const ends = [
          [s.indexOf('-->', i + 4), 3],
          [s.indexOf('--!>', i + 4), 4],
        ].filter(([at]) => at !== -1);
        if (ends.length === 0) i = s.length;
        else {
          const [at, length] = ends.reduce((a, b) => (b[0] < a[0] ? b : a));
          i = at + length;
        }
      }
      continue;
    }
    const opened = /^<([a-zA-Z][^\s/>]*)/.exec(s.slice(i, i + 80));
    if (opened === null) {
      i += 1;
      continue;
    }
    const name = opened[1].toLowerCase();
    const attrs = [];
    let j = i + opened[0].length;
    for (;;) {
      while (j < s.length && /[\s/]/.test(s[j])) j += 1;
      if (j >= s.length || s[j] === '>') break;
      let attr = '';
      // A name runs to whitespace, `/`, `>` or `=` (a leading `=` is part of it).
      do {
        attr += s[j];
        j += 1;
      } while (j < s.length && !/[\s/>=]/.test(s[j]));
      while (j < s.length && /\s/.test(s[j])) j += 1;
      let value = '';
      if (s[j] === '=') {
        j += 1;
        while (j < s.length && /\s/.test(s[j])) j += 1;
        if (s[j] === '"' || s[j] === "'") {
          const quote = s[j];
          const end = s.indexOf(quote, j + 1);
          value = s.slice(j + 1, end === -1 ? s.length : end);
          j = end === -1 ? s.length : end + 1;
        } else {
          const from = j;
          while (j < s.length && !/[\s>]/.test(s[j])) j += 1;
          value = s.slice(from, j);
        }
      }
      attrs.push({ name: attr.toLowerCase(), value: decodeRefs(value) });
    }
    tags.push({ name, attrs });
    i = j + 1;
    // A raw-text element's content is not markup: skip to its end tag.
    if (name === 'script' || name === 'style' || name === 'textarea' || name === 'title') {
      const close = s.toLowerCase().indexOf(`</${name}`, i);
      i = close === -1 ? s.length : close;
    }
  }
  return tags;
}

/** A URL as a browser resolves it: tabs and line breaks gone, ends trimmed. */
const clean = (url) => String(url).replace(/[\t\n\r]/g, '').trim();

/** True for a URL that leaves this site: a scheme, `//host`, or `\` (which browsers read as `/`). */
export function isElsewhere(url) {
  const u = clean(url);
  return /^[a-z][a-z0-9+.-]*:/i.test(u) || /^[/\\]{2}/.test(u) || u.startsWith('\\');
}

/** The URLs a `srcset` names. */
const srcsetUrls = (value) =>
  value
    .split(',')
    .map((candidate) => candidate.trim().split(/\s+/)[0])
    .filter((url) => url !== '');

/**
 * Every problem with one page: `exists(file)` says whether a site-relative
 * file is on the site. `what` names the page in each message.
 */
export function scanPage(html, { what, exists }) {
  const problems = [];
  const local = (url, verb) => {
    const file = clean(url).split('#')[0].split('?')[0];
    if (file === '') return;
    if (!exists(file)) problems.push(`⛔ ${what} ${verb} ${file}, which is not on the site`);
  };
  const resource = (url) => {
    const u = clean(url);
    if (u === '' || u.startsWith('#')) return;
    if (isElsewhere(u)) problems.push(`⛔ ${what} loads ${u} from another origin`);
    else local(u, 'points at');
  };
  const link = (url) => {
    const u = clean(url);
    if (u === '' || u.startsWith('#')) return;
    if (/^https:\/\/[^/\\]/i.test(u)) return;
    if (isElsewhere(u)) problems.push(`⛔ ${what} links ${u}, which is not https`);
    else local(u, 'points at');
  };

  for (const { name, attrs } of tagsOf(html)) {
    if (FORBIDDEN.has(name)) problems.push(`⛔ ${what} has a <${name}> (the kit allows none)`);
    const get = (attr) => attrs.find((a) => a.name === attr)?.value;
    if (name === 'script' && get('src') === undefined) problems.push(`⛔ ${what} has an inline script`);
    if (name === 'meta' && /refresh/i.test(get('http-equiv') ?? '')) problems.push(`⛔ ${what} has a <meta http-equiv="refresh">`);
    for (const { name: attr, value } of attrs) {
      if (attr.startsWith('on')) problems.push(`⛔ ${what} has an event handler (${attr}=) on a <${name}>`);
      else if (attr === 'style') problems.push(`⛔ ${what} has an inline style attribute (the CSP blocks it)`);
      else if (attr === 'srcdoc') problems.push(`⛔ ${what} has a srcdoc on a <${name}>`);
      else if (attr === 'srcset') srcsetUrls(value).forEach(resource);
      else if (RESOURCE.has(attr)) resource(value);
      else if (attr === 'href') (name === 'a' || name === 'area' ? link : resource)(value);
    }
  }
  return problems;
}

/**
 * Attributes that hold only words a reader sees (a cycling headline's words,
 * an image's alt text, a tooltip): a translation's own words there, never a URL
 * or code, so their values are not compared.
 */
export const WORDS = new Set(['data-words', 'alt', 'title', 'aria-label', 'aria-description', 'placeholder']);

/** One tag as a comparable line: its name and its attributes, sorted. */
const signature = ({ name, attrs }) =>
  [name, ...attrs.map((a) => (WORDS.has(a.name) ? a.name : `${a.name}=${JSON.stringify(a.value)}`)).sort()].join(' ');

/**
 * The tags in `translated` that `english` does not have (none means the
 * translation adds no markup): a language may drop an emphasis, never add a
 * tag, an attribute or a URL.
 */
export function markupWithin(translated, english) {
  const available = tagsOf(english).map((tag) => ({ tag, used: false }));
  // A translated tag fits an English one of the same name that has every
  // attribute it has, with the same value (words aside): it may leave an
  // attribute out, never add one or change a URL.
  const fits = (mine, theirs) =>
    mine.name === theirs.name &&
    mine.attrs.every((a) => theirs.attrs.some((b) => b.name === a.name && (WORDS.has(a.name) || b.value === a.value)));
  const extra = [];
  for (const tag of tagsOf(translated)) {
    const match = available.find((e) => !e.used && fits(tag, e.tag));
    if (match) match.used = true;
    else extra.push(signature(tag));
  }
  return extra;
}

/**
 * A Markdown link's URL, if the kit may write it: https, or this site's own
 * (no scheme, no `//host`, no `\`); never one holding the code-span sentinel.
 */
export function safeLinkUrl(url) {
  const u = String(url);
  if (u.includes('\u0000')) return false;
  if (/^https:\/\/[^/\\]/i.test(u)) return true;
  return !isElsewhere(u) && !u.includes(':') && !u.includes('\\');
}
