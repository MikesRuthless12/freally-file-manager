/**
 * The Freally EULA kit's core, typed. See `eula.js` for what each piece does.
 * ⛔ Synced, never edited (`check-eula-kit.mjs`).
 */

/** One span of a line. */
export interface EulaSpan {
  readonly kind: 'text' | 'strong' | 'em' | 'code';
  readonly text: string;
}

/** One block of the agreement. */
export type EulaBlock =
  | { readonly kind: 'h1' | 'h2' | 'p' | 'quote'; readonly parts: readonly EulaSpan[] }
  | { readonly kind: 'ul'; readonly items: readonly (readonly EulaSpan[])[] }
  | { readonly kind: 'ol'; readonly start: number; readonly items: readonly (readonly EulaSpan[])[] }
  | { readonly kind: 'rule' };

/** What a scrolled box tells: where it is and how tall it and its content are. */
export interface EulaBox {
  readonly scrollTop: number;
  readonly clientHeight: number;
  readonly scrollHeight: number;
}

/** The form's words, every one said (an app fills them from its own locale). */
export interface EulaWords {
  /** The form's title: *End User License Agreement*. */
  readonly title: string;
  /** The agreement's version, said (*Version 1.2*), or nothing to leave it out. */
  readonly version?: string | undefined;
  /** The line under the title. */
  readonly intro?: string | undefined;
  /** The hint while the reader has not reached the end. */
  readonly scrollHint: string;
  /** The hint once they have. */
  readonly thanks: string;
  readonly agree: string;
  readonly decline: string;
  /** Review's one button (the agreement read again, nothing to accept). */
  readonly close?: string | undefined;
}

export const END_SLACK: number;
export const EULA_WORDS: Readonly<{
  title: string;
  version: string;
  intro: string;
  scrollHint: string;
  thanks: string;
  agree: string;
  decline: string;
  close: string;
  error: string;
}>;

export function inlineOf(text: string): EulaSpan[];
export function eulaBlocks(text: string): EulaBlock[];
export function atEnd(box: EulaBox | null | undefined, slack?: number): boolean;
export function fill(word: string, values?: Readonly<Record<string, string | number>>): string;
