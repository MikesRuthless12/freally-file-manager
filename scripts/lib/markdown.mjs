/**
 * A small, deliberately limited Markdown renderer for the docs site — Freally
 * Flipcopy's, unchanged, so the family's sites render a changelog alike.
 *
 * ⛔⛔ **NOT A LIBRARY, AND THAT IS THE POINT.** The site's whole claim is that
 * it carries no third-party script and no CDN; adding a Markdown dependency to
 * render one file would put a package in `package-lock.json` and
 * `THIRD-PARTY.md` for the sake of a changelog. This covers exactly what
 * `CHANGELOG.md` uses and nothing else.
 *
 * ⛔ **Everything is escaped first and markup is produced second.** There is no
 * raw-HTML passthrough: a `<script>` written into `CHANGELOG.md` renders as the
 * text `<script>`. The source is a file in this repository rather than user
 * input, so this is defence in depth rather than a boundary — but a renderer
 * that can emit arbitrary HTML from a text file is one nobody can reason about
 * later.
 *
 * ⚠ **What it does NOT support, on purpose:** raw HTML, images, footnotes,
 * nested lists, block quotes, reference links, setext headings. If `CHANGELOG.md`
 * ever starts using one, the output is visibly wrong on the page rather than
 * silently mangled — which is the failure mode worth having.
 */

/** ⛔ First, always, and before anything else looks at the text. */
export function escapeHtml(text) {
  return String(text)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

/**
 * A heading's `id`, so every section of the changelog is linkable.
 *
 * ⚠ Not exported: `renderMarkdown` is the only caller, and an export nothing
 * imports is a second entry point nobody is maintaining.
 */
function slug(text) {
  return String(text)
    .toLowerCase()
    .replace(/[^\p{L}\p{N}]+/gu, '-')
    .replace(/^-+|-+$/g, '')
    .slice(0, 80);
}

/**
 * Inline spans: code, bold, italic, and links.
 *
 * ⚠ **Code first**, so a backtick span containing an asterisk is not also
 * italicised — which is most of what goes wrong in a hand-written renderer.
 * The span is lifted out, the rest is processed, and it is put back.
 */
function inline(text) {
  const held = [];
  // ⛔⛔ **THE SENTINEL'S INVARIANT IS ENFORCED HERE, NOT ASSERTED BELOW.**
  //
  // ▶ The note further down called U+0000 "a sentinel that cannot occur in the
  // source". A NUL byte absolutely can occur in a file, and the collision is not
  // harmless: a source containing `\u0000` `0` `\u0000` was replaced by held
  // span 0, and with an index past the end `held[Number(index)]` is `undefined`,
  // so the literal text "undefined" reached the published page.
  //
  // ⚠ So the character is removed from the input first, which makes the sentence
  // true rather than hopeful. It carries no meaning in a Markdown document and
  // nothing renders it.
  //
  // ⚠ `split`/`join` rather than a regex: a control character inside a `RegExp`
  // trips `no-control-regex`, and the disable directive for it sat one line away
  // from the regex as soon as Prettier split this chain — a suppression that
  // silently stops suppressing is worse than the warning.
  let work = escapeHtml(text)
    .split('\u0000')
    .join('')
    .replace(/`([^`]+)`/g, (_match, code) => {
      held.push(`<code>${code}</code>`);
      return `\u0000${held.length - 1}\u0000`;
    });

  work = work
    // ⚠ `**` before `*`, or every bold becomes two empty italics.
    .replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>')
    .replace(/(^|[^*])\*([^*]+)\*/g, '$1<em>$2</em>')
    // ⚠ Only `http(s)` and relative links. A `javascript:` href written into a
    // markdown file would otherwise become a live one.
    .replace(/\[([^\]]+)\]\((https?:\/\/[^\s)]+|[^\s):]+)\)/g, '<a href="$2">$1</a>');

  // ⛔ The control character is the POINT: a sentinel that cannot occur in the
  // source is the only kind that cannot collide with it — and it cannot occur in
  // the source because the line above removes it. See the note up there.
  //
  // ⚠ `?? ''` is belt and braces: with NUL stripped there is no way to reach an
  // index this array does not hold, and if some later edit finds one, an empty
  // span is a quieter failure on a public page than the word "undefined".
  // eslint-disable-next-line no-control-regex
  return work.replace(/\u0000(\d+)\u0000/g, (_match, index) => held[Number(index)] ?? '');
}

/** One line of inline Markdown as HTML — the spans a translated block is written in. */
export const renderInline = inline;

/**
 * One markdown table row into cells, tolerating the leading and trailing pipe.
 *
 * ⛔⛔ **A `|` INSIDE A CODE SPAN IS NOT A CELL BOUNDARY.** This used to be a
 * plain `.split('|')`, which runs long before `inline()` ever sees the backticks
 * — so a row reading ``| `x|y` | z |`` produced three cells in a two-column
 * table and rendered the backticks literally. `CHANGELOG.md` carries the version
 * ladder as a table, and the day a cell quotes a shell pipe or an SPDX `OR`
 * spelled `|`, that row gains a column on the published page.
 *
 * ⚠ An unbalanced backtick swallows the rest of the line into one cell. That is a
 * malformed row either way, and one wide cell is a more legible failure than a
 * silently mis-split one.
 */
function cells(line) {
  const trimmed = line.replace(/^\s*\|/, '').replace(/\|\s*$/, '');
  const out = [];
  let current = '';
  let code = false;
  for (const character of trimmed) {
    if (character === '`') code = !code;
    if (character === '|' && !code) {
      out.push(current.trim());
      current = '';
      continue;
    }
    current += character;
  }
  out.push(current.trim());
  return out;
}

function isTableSeparator(line) {
  return /^\s*\|?[\s:|-]+\|[\s:|-]*$/.test(line) && line.includes('-');
}

/**
 * Renders a whole Markdown document.
 *
 * @param {string} source
 * @param {{ skipFirstHeading?: boolean, blockKey?: (text: string) => string }} [options]
 *   `skipFirstHeading` drops the document's own title when the page already has
 *   one — two `<h1>`s is an outline a screen reader cannot navigate.
 *   `blockKey` names each heading, paragraph and list item for translation: it
 *   is given the block's own Markdown and its answer becomes the element's
 *   `data-i18n-html` (the docs site's changelog, in every language).
 * @returns {string} HTML
 *
 * ⚠ There was a `headingOffset` option here and nothing ever passed one, so its
 * clamp — the branch its own comment explained — had never run. An option with
 * no caller is a documented behaviour nobody has tested.
 */
export function renderMarkdown(source, options = {}) {
  const lines = String(source).replace(/\r\n/g, '\n').split('\n');
  const out = [];

  let paragraph = [];
  let list = null;
  let inCode = false;
  let code = [];
  let seenHeading = false;

  // ⛔⛔ **EVERY ID ON THE PAGE IS UNIQUE.** ▶ Review, 2026-09-24 (CRH7): the
  // published changelog carried `id="fixed"` four times and `id="changed"` four
  // times — a changelog repeats its section names by design — so a link to the
  // second *Fixed* landed on the first, and `search-index.js`, which is built
  // from these ids, sent most *Fixed* results to the wrong release.
  //
  // ⚠ **A sub-heading is named after its release ALWAYS, not only on a
  // collision** — `unreleased-fixed`, `0-1-0-2026-08-25-fixed`. Prefixing only
  // the second one would make an id depend on what sits ABOVE it, so every link
  // would move the day a newer release was added at the top. ⚠ The `-2` suffix
  // is the last resort for two identical headings inside one section.
  const usedIds = new Map();
  let section = null;
  const uniqueId = (text, level) => {
    const own = slug(text);
    const base = level > 2 && section !== null ? `${section}-${own}` : own;
    const seen = usedIds.get(base) ?? 0;
    usedIds.set(base, seen + 1);
    const id = seen === 0 ? base : `${base}-${seen + 1}`;
    // ⚠ A suffixed id can itself collide with a heading literally called
    // "… 2". Recorded, so a later heading of that name is suffixed in turn.
    if (seen > 0) usedIds.set(id, (usedIds.get(id) ?? 0) + 1);
    if (level === 2) section = id;
    if (level === 1) section = null;
    return id;
  };

  /** ` data-i18n-html="…"` for a block whose Markdown is `text`, or nothing. */
  const keyed = (text) =>
    options.blockKey ? ` data-i18n-html="${escapeHtml(options.blockKey(text))}"` : '';

  const flushParagraph = () => {
    if (paragraph.length === 0) return;
    const text = paragraph.join(' ');
    out.push(`<p${keyed(text)}>${inline(text)}</p>`);
    paragraph = [];
  };
  const flushList = () => {
    if (list === null) return;
    out.push(`<${list.tag}>`);
    for (const item of list.items) out.push(`<li${keyed(item)}>${inline(item)}</li>`);
    out.push(`</${list.tag}>`);
    list = null;
  };
  const flush = () => {
    flushParagraph();
    flushList();
  };

  for (let i = 0; i < lines.length; i += 1) {
    const line = lines[i];

    // ── fenced code ────────────────────────────────────────────────────────
    if (/^\s*```/.test(line)) {
      if (inCode) {
        out.push(`<pre><code>${escapeHtml(code.join('\n'))}</code></pre>`);
        code = [];
        inCode = false;
      } else {
        flush();
        inCode = true;
      }
      continue;
    }
    if (inCode) {
      code.push(line);
      continue;
    }

    // ── blank ──────────────────────────────────────────────────────────────
    if (line.trim() === '') {
      flush();
      continue;
    }

    // ── heading ────────────────────────────────────────────────────────────
    const heading = /^(#{1,6})\s+(.*)$/.exec(line);
    if (heading !== null) {
      flush();
      const isFirst = !seenHeading;
      seenHeading = true;
      if (isFirst && options.skipFirstHeading === true) continue;
      const level = heading[1].length;
      const text = heading[2].replace(/\s+#+\s*$/, '');
      out.push(
        `<h${level} id="${escapeHtml(uniqueId(text, level))}"${keyed(text)}>${inline(text)}</h${level}>`,
      );
      continue;
    }

    // ── horizontal rule ────────────────────────────────────────────────────
    if (/^\s*(?:---+|\*\*\*+|___+)\s*$/.test(line)) {
      flush();
      out.push('<hr />');
      continue;
    }

    // ── table ──────────────────────────────────────────────────────────────
    if (line.includes('|') && i + 1 < lines.length && isTableSeparator(lines[i + 1])) {
      flush();
      const header = cells(line);
      out.push('<table class="ladder"><thead><tr>');
      for (const cell of header) out.push(`<th>${inline(cell)}</th>`);
      out.push('</tr></thead><tbody>');
      i += 1;
      while (i + 1 < lines.length && lines[i + 1].includes('|') && lines[i + 1].trim() !== '') {
        i += 1;
        out.push('<tr>');
        for (const cell of cells(lines[i])) out.push(`<td>${inline(cell)}</td>`);
        out.push('</tr>');
      }
      out.push('</tbody></table>');
      continue;
    }

    // ── list ───────────────────────────────────────────────────────────────
    const bullet = /^\s*[-*+]\s+(.*)$/.exec(line);
    const numbered = /^\s*\d+[.)]\s+(.*)$/.exec(line);
    if (bullet !== null || numbered !== null) {
      flushParagraph();
      const tag = bullet !== null ? 'ul' : 'ol';
      const text = (bullet ?? numbered)[1];
      if (list === null || list.tag !== tag) {
        flushList();
        list = { tag, items: [] };
      }
      list.items.push(text);
      continue;
    }

    // ── a continuation of the item or paragraph above ──────────────────────
    if (list !== null) {
      list.items[list.items.length - 1] += ` ${line.trim()}`;
      continue;
    }
    paragraph.push(line.trim());
  }

  if (inCode) out.push(`<pre><code>${escapeHtml(code.join('\n'))}</code></pre>`);
  flush();
  return out.join('\n');
}

/**
 * The visible text of an HTML fragment, for the search index.
 *
 * ⚠ Tags out, entities back, whitespace collapsed. It is not a parser and does
 * not need to be: the input is this file's own output.
 */
export function textOf(html) {
  return String(html)
    .replace(/<(script|style)[\s\S]*?<\/\1>/gi, ' ')
    .replace(/<[^>]+>/g, ' ')
    .replace(/&amp;/g, '&')
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&quot;/g, '"')
    .replace(/&#39;/g, "'")
    .replace(/&nbsp;/g, ' ')
    .replace(/\s+/g, ' ')
    .trim();
}
