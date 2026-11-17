/**
 * ⛔⛔ THE FREALLY EULA FORM: its core (the owner, 2026-11-17: "i want all the EULA forms to be
 * uniform across my apps like in Freally File Manager, not all different from one app to the
 * other"; "im talking about how it looks"). Framework-free: the agreement's Markdown as blocks,
 * and whether its reader has reached the end. The look is css/eula.css; the pieces are the
 * react and svelte layers. ⛔ Synced into each app, never edited there (check-eula-kit.mjs).
 */

/** How near the foot of the box counts as its end, px: sub-pixel scroll heights are real. */
export const END_SLACK = 24;

/**
 * The fleet's words for the form, in English (each app says them in its own locales, as Freally
 * File Manager's `eula-*` messages do). `{app}`, `{version}` and `{error}` are filled by the app.
 */
export const EULA_WORDS = Object.freeze({
  title: 'End User License Agreement',
  version: 'Version {version}',
  intro: 'Please review the agreement below. You must accept it before using {app}.',
  scrollHint: 'Scroll to the end to enable "I Agree".',
  thanks: 'Thanks for reading.',
  agree: 'I Agree',
  decline: 'Decline & Quit',
  close: 'Close',
  error: 'Could not record acceptance: {error}',
});

/**
 * A line's spans: `**strong**`, `*em*` and `` `code` ``, the rest text. ⚠ `**` is matched before
 * `*`, so a bold pair is never split into two emphasis runs; an emphasis opens on a character that
 * is not a space, so `a * b * c` stays text.
 */
export function inlineOf(text) {
  return text
    .split(/(\*\*[^*]+\*\*|\*[^*\s][^*]*\*|`[^`]+`)/g)
    .filter((part) => part.length > 0)
    .map((part) => {
      if (part.length > 4 && part.startsWith('**') && part.endsWith('**'))
        return { kind: 'strong', text: part.slice(2, -2) };
      if (part.length > 2 && part.startsWith('`') && part.endsWith('`'))
        return { kind: 'code', text: part.slice(1, -1) };
      if (part.length > 2 && part.startsWith('*') && part.endsWith('*'))
        return { kind: 'em', text: part.slice(1, -1) };
      return { kind: 'text', text: part };
    });
}

/**
 * The agreement as blocks: `h1` (`# `), `h2` (`## ` and deeper), `p`, `quote` (`> ` lines, one
 * block until a blank), `ul` (`- `, `* `, `+ `), `ol` (`1. `, with its `start`) and `rule`
 * (`---`). ⚠ The sources are hard-wrapped and a span can straddle the wrap, so a paragraph's,
 * a quote's and a list item's lines are joined before their spans are read; an indented line
 * under a list item carries on that item. No HTML is read: each app's framework escapes the text.
 */
export function eulaBlocks(text) {
  const blocks = [];
  let para = [];
  let quote = [];
  let list = null;
  const flushPara = () => {
    if (para.length > 0) blocks.push({ kind: 'p', parts: inlineOf(para.join(' ')) });
    para = [];
  };
  const flushQuote = () => {
    if (quote.length > 0) blocks.push({ kind: 'quote', parts: inlineOf(quote.join(' ')) });
    quote = [];
  };
  const flushList = () => {
    if (list !== null) {
      const block = { kind: list.kind, items: list.items.map((lines) => inlineOf(lines.join(' '))) };
      if (list.kind === 'ol') block.start = list.start;
      blocks.push(block);
    }
    list = null;
  };
  const flush = () => {
    flushPara();
    flushQuote();
    flushList();
  };
  const item = (kind, first, start) => {
    flushPara();
    if (list === null || list.kind !== kind) {
      flushList();
      list = { kind, start, items: [] };
    }
    list.items.push([first]);
  };
  for (const raw of String(text).replace(/\r\n?/g, '\n').split('\n')) {
    const line = raw.trim();
    if (line === '') {
      flush();
      continue;
    }
    let found = /^(#{1,6})\s+(.*)$/.exec(line);
    if (found) {
      flush();
      blocks.push({ kind: found[1].length === 1 ? 'h1' : 'h2', parts: inlineOf(found[2].trim()) });
      continue;
    }
    if (/^(-{3,}|\*{3,}|_{3,})$/.test(line)) {
      flush();
      blocks.push({ kind: 'rule' });
      continue;
    }
    found = /^>\s?(.*)$/.exec(line);
    if (found) {
      flushPara();
      flushList();
      if (found[1].trim() === '') flushQuote();
      else quote.push(found[1].trim());
      continue;
    }
    flushQuote();
    found = /^[-*+]\s+(.*)$/.exec(line);
    if (found) {
      item('ul', found[1]);
      continue;
    }
    found = /^(\d+)[.)]\s+(.*)$/.exec(line);
    if (found) {
      item('ol', found[2], Number(found[1]));
      continue;
    }
    if (list !== null && /^\s+\S/.test(raw)) {
      list.items[list.items.length - 1].push(line);
      continue;
    }
    flushList();
    para.push(line);
  }
  flush();
  return blocks;
}

/**
 * Whether the reader has reached the end of the box: within `slack` of its foot, or nothing to
 * scroll at all (⛔ a button that could never be reached because there is nothing to scroll would
 * be a dead app, and a tall window on a short agreement makes exactly that).
 */
export function atEnd(box, slack = END_SLACK) {
  if (box === null || box === undefined) return false;
  const { scrollTop, clientHeight, scrollHeight } = box;
  return scrollHeight <= clientHeight + 4 || scrollTop + clientHeight >= scrollHeight - slack;
}

/** A word with its `{name}`s filled: `fill(EULA_WORDS.intro, { app: 'Freally Oscillate' })`. */
export function fill(word, values = {}) {
  return String(word).replace(/\{(\w+)\}/g, (whole, name) =>
    name in values ? String(values[name]) : whole,
  );
}
