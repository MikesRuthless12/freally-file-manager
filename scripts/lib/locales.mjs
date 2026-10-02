/**
 * ⛔ The docs site's locale rules, written once and read by
 * `scripts/site.test.mjs`. Ported from Freally Flipcopy's
 * `scripts/lib/locales.mjs`, which holds the family's app catalogs and sites to
 * the same rules.
 *
 * Every string exists in all 18 catalogs with the same keys and the same
 * `{{placeholders}}`, actually translated, with no mojibake. Every key a page
 * asks for is defined, and every defined key is asked for somewhere.
 */

/** The eighteen, English first (the Freally family's set, as the app ships it). */
export const CODES = [
  'en',
  'ar',
  'de',
  'es',
  'fr',
  'hi',
  'id',
  'it',
  'ja',
  'ko',
  'nl',
  'pl',
  'pt-BR',
  'ru',
  'tr',
  'uk',
  'vi',
  'zh-CN',
];

export const placeholders = (s) => [...s.matchAll(/\{\{(\w+)\}\}/g)].map((m) => m[1]).sort();

/**
 * Whether `value` is made only of `preserved` words, placeholders, digits and
 * punctuation — and so may equal English.
 */
export function onlyInvariant(value, preserved) {
  let rest = value.replace(/\{\{\w+\}\}/g, ' ');
  // ⚠ Longest first, so "Freally File Manager" is taken whole before "Freally".
  for (const term of [...preserved].sort((a, b) => b.length - a.length)) {
    rest = rest.split(term).join(' ');
  }
  return rest.replace(/[\s·.,:;!?…—–()/%0-9$+×→-]/g, '') === '';
}

const MOJIBAKE = /[ÂÃ][\u0080-¿]|�/;

/**
 * Every problem with a set of catalogs. `catalogs` maps a code to its flat
 * `key → string` map; `used` is the set of keys the pages ask for.
 * `preserved` is the site's invariant words (names and standards) and
 * `sameAsEnglish` its per-locale, per-key excuses, each with a reason — a
 * second check fails when an excuse outlives the match it excuses.
 */
export function problems(catalogs, used, { preserved, sameAsEnglish }) {
  const out = [];
  const codes = Object.keys(catalogs).sort();
  const expected = [...CODES].sort();
  if (JSON.stringify(codes) !== JSON.stringify(expected)) {
    out.push(`the catalogs are [${codes.join(', ')}], not the 18: [${expected.join(', ')}]`);
  }
  const en = catalogs.en ?? {};
  for (const key of used) if (!(key in en)) out.push(`en: "${key}" is used but not defined`);
  for (const key of Object.keys(en)) {
    if (!used.has(key)) out.push(`en: "${key}" is defined but nothing asks for it`);
  }
  for (const code of codes.filter((c) => c !== 'en')) {
    const catalog = catalogs[code];
    const excused = sameAsEnglish[code] ?? {};
    const keys = Object.keys(catalog).sort();
    const missing = Object.keys(en).filter((k) => !(k in catalog));
    const extra = keys.filter((k) => !(k in en));
    for (const k of missing) out.push(`${code}: "${k}" is missing`);
    for (const k of extra) out.push(`${code}: "${k}" is not an English key`);
    for (const [key, value] of Object.entries(catalog)) {
      if (!(key in en)) continue;
      if (typeof value !== 'string' || value.trim() === '') {
        out.push(`${code}: "${key}" is empty`);
        continue;
      }
      if (JSON.stringify(placeholders(value)) !== JSON.stringify(placeholders(en[key]))) {
        out.push(
          `${code}: "${key}" has placeholders ${placeholders(value)} (en: ${placeholders(en[key])})`,
        );
      }
      if (MOJIBAKE.test(value)) out.push(`${code}: "${key}" is mojibake: ${value}`);
      if (value === en[key] && !onlyInvariant(value, preserved) && !(key in excused)) {
        out.push(`${code}: "${key}" is a copy of English, not a translation`);
      }
    }
    for (const key of Object.keys(excused)) {
      if (catalog[key] !== en[key])
        out.push(`${code}: the same-as-English excuse for "${key}" is stale`);
    }
  }
  return out;
}
