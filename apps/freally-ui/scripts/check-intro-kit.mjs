#!/usr/bin/env node
/**
 * ⛔ **The Freally intro kit is synced, never edited** (the owner, 2026-11-17: every app opens with its own
 * intro, "a Freally staple").
 * `src/intro-kit/` is a copy of the layers this app took from `Freally Bugs/intro-kit/kit/`, and
 * this gate a copy of that folder's `check-intro-kit.mjs`, both written by its `sync-kit.mjs`.
 * It refuses:
 *
 *   - a file the manifest lists that is missing or not its bytes (sha256);
 *   - a file in `src/intro-kit/` the manifest does not list, or one of a layer not taken;
 *   - a layer whose version is not the hash of its files;
 *   - on a machine with the kit's source: a layer that is not the source's (the copy is
 *     behind, or the source moved on without a sync), or a file of a taken layer left out.
 *
 *   node scripts/check-intro-kit.mjs                 the kit in <root>/src/intro-kit
 *   node scripts/check-intro-kit.mjs --dir=ui/src    the kit in <root>/ui/src/intro-kit
 *
 * Self-contained, so every app runs the same file: the web UI's root is this script's
 * folder's parent, and the source is `FREALLY_INTRO_KIT_DIR`, else
 * `Freally Bugs/intro-kit/kit` beside any folder above the root.
 */

import { createHash } from 'node:crypto';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { argv, env, exit } from 'node:process';
import { fileURLToPath } from 'node:url';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const MANIFEST = 'manifest.json';

const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');

/** Where this app's copy is: `<root>/<dir>/intro-kit`, `dir` from `--dir=` (default `src`). */
export function kitDir(args = argv) {
  const dir = args.find((arg) => arg.startsWith('--dir='))?.slice('--dir='.length) ?? 'src';
  return join(ROOT, ...dir.split(/[\\/]/), 'intro-kit');
}

function walk(dir) {
  const out = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) out.push(...walk(path));
    else out.push(path);
  }
  return out;
}

/** Where the kit's source is, or `null` on a machine without it. */
export function sourceDir() {
  if (env.FREALLY_INTRO_KIT_DIR) return resolve(env.FREALLY_INTRO_KIT_DIR);
  for (let at = ROOT; ; at = dirname(at)) {
    const kit = join(at, '..', 'Freally Bugs', 'intro-kit', 'kit');
    if (existsSync(join(kit, MANIFEST))) return resolve(kit);
    if (dirname(at) === at) return null;
  }
}

/** The version a set of files hashes to (`sync-kit.mjs`'s rule). */
export const versionOf = (files) =>
  sha256(
    Object.entries(files)
      .sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))
      .map(([path, hash]) => `${path} ${hash}`)
      .join('\n'),
  ).slice(0, 12);

/** The layer a kit file belongs to: its first folder. */
const layerOf = (path) => path.split('/')[0];

/** Everything wrong with the kit in `dir` against its own manifest, as sentences. */
export function problems(dir) {
  const at = join(dir, MANIFEST);
  if (!existsSync(at)) return [`${relative(ROOT, dir) || dir} has no ${MANIFEST}`];
  const manifest = JSON.parse(readFileSync(at, 'utf8'));
  const out = [];
  for (const [path, hash] of Object.entries(manifest.files)) {
    // ⛔ A manifest path stays inside the kit (Gemini's review of Flipcopy, S-9).
    if (/^[\\/]|^[a-z]:/i.test(path) || path.includes('\\') || path.split('/').includes('..')) {
      out.push(`${path} is not a path inside the kit`);
      continue;
    }
    const file = join(dir, ...path.split('/'));
    if (!(layerOf(path) in manifest.layers)) out.push(`${path} is of a layer the manifest does not take`);
    if (!existsSync(file)) out.push(`${path} is missing`);
    else if (sha256(readFileSync(file)) !== hash) out.push(`${path} is not the kit's (edited?)`);
  }
  for (const file of walk(dir)) {
    const path = relative(dir, file).split('\\').join('/');
    if (path !== MANIFEST && !(path in manifest.files)) out.push(`${path} is not in the kit`);
  }
  for (const [layer, version] of Object.entries(manifest.layers)) {
    const files = Object.fromEntries(
      Object.entries(manifest.files).filter(([path]) => layerOf(path) === layer),
    );
    if (Object.keys(files).length === 0) out.push(`the layer ${layer} is taken and has no file`);
    else if (versionOf(files) !== version)
      out.push(`the layer ${layer}'s version ${version} is not the hash of its files`);
  }
  return out;
}

/** Everything wrong with the kit in `dir` against the kit's source in `source`. */
export function behind(dir, source) {
  const ours = JSON.parse(readFileSync(join(dir, MANIFEST), 'utf8'));
  const theirs = JSON.parse(readFileSync(join(source, MANIFEST), 'utf8'));
  const out = [];
  for (const [layer, version] of Object.entries(ours.layers)) {
    if (!(layer in theirs.layers)) out.push(`the kit's source has no layer ${layer}`);
    else if (theirs.layers[layer] !== version)
      out.push(`the layer ${layer} is ${version}, the kit's source is ${theirs.layers[layer]}`);
  }
  for (const path of Object.keys(theirs.files)) {
    if (layerOf(path) in ours.layers && !(path in ours.files))
      out.push(`${path} of the kit's source is left out of the layer ${layerOf(path)}`);
  }
  if (out.length > 0)
    out.push(
      `run node "Freally Bugs/intro-kit/sync-kit.mjs" "<this web UI's root>" --layers=${Object.keys(ours.layers).join(',')}`,
    );
  return out;
}

function check() {
  const dir = kitDir();
  const where = relative(ROOT, dir).split('\\').join('/');
  const found = problems(dir);
  const source = sourceDir();
  if (found.length === 0 && source) found.push(...behind(dir, source));
  if (found.length > 0) {
    console.error(`check-intro-kit: ${where} is not the Freally intro kit:\n  · ${found.join('\n  · ')}`);
    exit(1);
  }
  const { version, layers, files } = JSON.parse(readFileSync(join(dir, MANIFEST), 'utf8'));
  console.log(
    `check-intro-kit: the Freally intro kit ${version} (${Object.keys(layers).join(' + ')}; ${Object.keys(files).length} files), byte for byte${source ? ", the source's" : ' (no source here: the manifest)'}`,
  );
}

if (argv[1] && resolve(argv[1]) === fileURLToPath(import.meta.url)) check();
