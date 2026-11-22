/**
 * ⛔⛔ THE OWNER'S GUIDED PASS (roadmap 17.5m part 6): his answers, written as
 * they are given, and `Live-To-Do-List.md` brought up to them after each one.
 *
 * - `private/guided-results.json` (git-ignored) holds every answer by step id
 *   (`steps.mjs`): `ok`, `wrong` (with his note and a screenshot) or
 *   `skipped`. A pass that stops resumes at the first step not answered.
 * - In §1, an OK ticks the row (`[x]`) and ends it with *Tested by the owner
 *   on Windows, <date> (the guided pass).*; something wrong marks its first
 *   line `❌ <his note> (the guided pass) — `, so the row reopens as a bug and
 *   is asked again once the mark is taken off (its fix).
 * - §1's counts are said in one line under its heading, rewritten after every
 *   answer.
 */
import { existsSync, mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
import { dirname } from 'node:path';

import { MARK, rowsOf, TESTED } from './steps.mjs';

/** The answers a step can be given; `skipped` stays open, asked again at the end. */
export const ANSWERS = ['ok', 'wrong', 'skipped'];

/** The results file as it stands, or an empty one. */
export function readResults(file) {
  if (!existsSync(file)) return { version: 1, answers: {} };
  const held = JSON.parse(readFileSync(file, 'utf8'));
  return { version: 1, answers: held.answers ?? {} };
}

/** Written whole and then moved into place, so a pass stopped mid-write loses nothing. */
export function writeResults(file, results) {
  mkdirSync(dirname(file), { recursive: true });
  const temporary = `${file}.part`;
  writeFileSync(temporary, `${JSON.stringify(results, null, 2)}\n`);
  renameSync(temporary, file);
}

/** `results` with `id`'s answer recorded. */
export function answered(results, id, answer, { note = '', screenshot = '', at = new Date() } = {}) {
  if (!ANSWERS.includes(answer)) throw new Error(`no such answer: ${answer}`);
  const given = { answer, at: at.toISOString() };
  if (note) given.note = note;
  if (screenshot) given.screenshot = screenshot;
  return { ...results, answers: { ...results.answers, [id]: given } };
}

/**
 * `results` as a new pass starts: a listed step answered wrong had its mark
 * taken off (a marked row is not listed), so it has been fixed and is asked
 * again. Every other answer stays.
 */
export function freshResults(steps, results) {
  const answers = { ...results.answers };
  for (const step of steps) if (answers[step.id]?.answer === 'wrong') delete answers[step.id];
  return { ...results, answers };
}

/**
 * Where the pass goes next: the first step not answered from `from` on, then
 * from the top, then the skipped ones; `-1` when every step has its answer.
 */
export function nextStep(steps, results, from = 0) {
  const state = (step) => results.answers[step.id]?.answer;
  for (let i = from; i < steps.length; i++) if (state(steps[i]) === undefined) return i;
  for (let i = 0; i < from; i++) if (state(steps[i]) === undefined) return i;
  return steps.findIndex((step) => state(step) === 'skipped');
}

const COUNTS = '**The guided pass:**';

/** §1's counts line, from the steps and their answers. */
export function countsLine(steps, results, { elsewhere = 0, at = new Date() } = {}) {
  let ok = 0;
  let wrong = 0;
  let skipped = 0;
  for (const step of steps) {
    const answer = results.answers[step.id]?.answer;
    if (answer === 'ok') ok++;
    else if (answer === 'wrong') wrong++;
    else if (answer === 'skipped') skipped++;
  }
  const answeredNow = ok + wrong;
  const share = steps.length ? ((answeredNow / steps.length) * 100).toFixed(1) : '100.0';
  const later = skipped ? `, ${skipped} skipped for later` : '';
  const away = elsewhere ? ` ${elsewhere} more need another OS (not testable on this PC).` : '';
  const when = at.toISOString().slice(0, 16).replace('T', ' ');
  return (
    `${COUNTS} Windows: ${answeredNow} of ${steps.length} rows tested (${share} %) · passed ${ok} · ` +
    `failed ${wrong}${later}.${away} Last answer ${when}.`
  );
}

/**
 * `liveToDo` with `step`'s row answered in §1, and the counts line written
 * under §1's heading. A row no longer there (the file changed while he
 * answered) leaves the rows as they are. `on` is the answer's date.
 */
export function applyAnswer(liveToDo, step, answer, note, counts, on = new Date()) {
  const eol = liveToDo.includes('\r\n') ? '\r\n' : '\n';
  const { lines, begin, rows } = rowsOf(liveToDo);
  const row = rows.find((r) => r.section === step.section && r.text === step.text);
  if (row && answer !== 'skipped') {
    // The row as it was asked: open, unmarked, untested; then this answer.
    const first = /^- \[[ x]\] (.*)$/.exec(lines[row.start])[1].replace(MARK, '');
    lines[row.start] = `- [ ] ${first}`;
    const lastAt = row.end - 1;
    lines[lastAt] = lines[lastAt].replace(TESTED, '');
    if (answer === 'ok') {
      lines[row.start] = `- [x] ${first}`;
      lines[lastAt] += ` ✅ Tested by the owner on Windows, ${on.toISOString().slice(0, 10)} (the guided pass).`;
    } else if (answer === 'wrong') {
      const said = (note ?? '').replace(/\s+/g, ' ').trim() || 'something is wrong';
      lines[row.start] = `- [ ] ❌ ${said} (the guided pass) — ${first}`;
    }
  }
  const counted = lines.findIndex((line, i) => i > begin && line.startsWith(COUNTS));
  if (counted >= 0) lines[counted] = counts;
  else lines.splice(begin + 1, 0, '', counts);
  return lines.join(eol);
}
