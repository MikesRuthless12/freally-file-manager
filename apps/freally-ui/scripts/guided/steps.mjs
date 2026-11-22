/**
 * ⛔⛔ THE OWNER'S GUIDED PASS (roadmap 17.5m part 6; Freally MIDI Master's
 * TASK-228E is the reference): its steps, one for every open row of
 * `Live-To-Do-List.md`'s §1 (*Needs you*), read when the pass starts.
 *
 * ⚠ **Read from the file, never copied into the repository.** The list is
 * private (git-ignored); a step list written out beside the code would carry
 * its rows into every clone. What the repository holds is only how a step is
 * shown (`e2e/guided/setups.json`), matched on the row's words, and the
 * answers go to `private/guided-results.json` (git-ignored).
 *
 * A row is a `- [ ] ` line and the indented lines under it; its words are
 * read as one line. A step's id is a hash of its section and its words: an
 * answer stays with the row it was given to, and a row reworded since is
 * asked again. Rows only another OS can prove (*needs you, on a Mac*, *on
 * Linux*) are not this PC's to show: they stay out of the pass and are only
 * counted.
 */
import { createHash } from 'node:crypto';

/** §1's heading; the block runs to the next `## `. */
const BLOCK = /^## .*§1\b/;

/** What a step needs of the owner, as the pass says it before the step starts. */
export const NEEDS = {
  watching: 'Needs you watching',
  you: 'Needs you',
};

/** A Mac, a Linux or Wayland desktop: nothing this PC can show. */
const ELSEWHERE = /\b(on a mac|on linux|wayland)\b/i;

/** The mark a wrong answer leaves on a row's first line (`answers.mjs`). */
export const MARK = /^❌ .*? \(the guided pass\) — /;
/** What an OK leaves at a row's end (`answers.mjs`). */
export const TESTED = / ✅ Tested by the owner on Windows, \d{4}-\d{2}-\d{2} \(the guided pass\)\.$/;

/** The step's id: its section and its words. */
export function idOf(section, text) {
  return createHash('sha256').update(`${section}\n${text}`).digest('hex').slice(0, 12);
}

/**
 * What a row needs of the owner, from its own bold label: `watching` (eyes or
 * ears), `you` (his hands), or `elsewhere` (another OS).
 */
export function needsOf(text) {
  const label = /^\*\*(needs[^*]*)\*\*/i.exec(text)?.[1] ?? '';
  if (ELSEWHERE.test(label)) return 'elsewhere';
  if (/watching|listening/i.test(label)) return 'watching';
  return 'you';
}

/** A row's words as asked: its decorations from earlier answers taken off. */
export function wordsOf(text) {
  return text.replace(MARK, '').replace(TESTED, '');
}

/**
 * Every row of §1, open or ticked, in its order: `{ section, start, end,
 * open, marked, text }` (`start`/`end` its lines, `end` exclusive; `text`
 * its words without the answers' decorations).
 */
export function rowsOf(liveToDo) {
  const lines = liveToDo.split(/\r?\n/);
  const begin = lines.findIndex((line) => BLOCK.test(line));
  if (begin < 0) throw new Error('Live-To-Do-List.md has no §1 block');
  let end = lines.findIndex((line, i) => i > begin && /^## /.test(line));
  if (end < 0) end = lines.length;
  const rows = [];
  let section = null;
  for (let i = begin + 1; i < end; i++) {
    const head = /^### (.+)$/.exec(lines[i]);
    if (head) {
      section = head[1].trim();
      continue;
    }
    const row = /^- \[( |x)\] (.+)$/.exec(lines[i]);
    if (!row || section === null) continue;
    let last = i + 1;
    while (last < end && /^\s+\S/.test(lines[last])) last++;
    const raw = [row[2], ...lines.slice(i + 1, last).map((l) => l.trim())].join(' ').replace(/\s+/g, ' ').trim();
    rows.push({
      section,
      start: i,
      end: last,
      open: row[1] === ' ',
      marked: MARK.test(raw),
      text: wordsOf(raw),
    });
    i = last - 1;
  }
  return { lines, begin, end, rows };
}

/**
 * Every open row of §1 this PC can show, in its order: `{ id, section, text,
 * needs }`. A row the pass marked wrong waits for its fix (the mark taken
 * off) and is not asked. A row repeated word for word under one section is
 * one row asked twice, and the second takes `-2` after its id.
 */
export function stepsOf(liveToDo) {
  const seen = new Map();
  const steps = [];
  for (const row of rowsOf(liveToDo).rows) {
    if (!row.open || row.marked) continue;
    const needs = needsOf(row.text);
    if (needs === 'elsewhere') continue;
    const base = idOf(row.section, row.text);
    const count = (seen.get(base) ?? 0) + 1;
    seen.set(base, count);
    steps.push({ id: count === 1 ? base : `${base}-${count}`, section: row.section, text: row.text, needs });
  }
  return steps;
}

/** The open rows only another OS can prove: counted, never asked here. */
export function elsewhereOf(liveToDo) {
  return rowsOf(liveToDo).rows.filter((row) => row.open && needsOf(row.text) === 'elsewhere').length;
}
