#!/usr/bin/env node
/**
 * ⛔ The family's shared scenes and sounds, adopted byte for byte, never a
 * second set (roadmap 17.5b; the owner's fleet-wide instruction: *"the exact
 * same images … for all of them"*). Made once, in the Freally playbook
 * (`Freally/blender/fader.py`, `ui_sfx.py`, and the one timing table
 * `Freally/ui-kit/src/fx/motion.json`); copied in here:
 *
 *   node scripts/family-art.mjs           copy the sets in and write the manifests
 *   node scripts/family-art.mjs --check   the gate
 *
 *  - the hardware set: `renders/hardware/{dark,light}/` (its WebP layers and
 *    `hardware.json`) → `public/ui/fader/{dark,light}/`, with one manifest;
 *  - the interface sounds: `renders/sfx/ui/` (the WAVs and their manifest) →
 *    `public/ui/sfx/ui/`, and the timing table they were made from →
 *    `src/fx/motion.json`.
 *
 * The gate, on every machine: every file each manifest lists is there with
 * exactly those bytes, and nothing else is; `motion.json` is the table the
 * sounds' manifest names. On a machine with the playbook (`../../../Freally`,
 * or `FREALLY_PLAYBOOK_DIR`) the manifests are also the playbook's exactly;
 * where it is absent the gate says so, never passing in silence.
 *
 * ⚠ The playbook has no skins scene yet (`skins.py`): 17.5d's chassis waits
 * for it, and this gate says so.
 *
 * Freally Flipcopy's `sync-fader-art.mjs` and `sync-ui-sfx.mjs`, joined.
 */

import { createHash } from 'node:crypto';
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { argv, env, exit } from 'node:process';
import { fileURLToPath } from 'node:url';

const UI = join(dirname(fileURLToPath(import.meta.url)), '..');
const FADER = join(UI, 'public', 'ui', 'fader');
const SFX = join(UI, 'public', 'ui', 'sfx', 'ui');
const TABLE = join(UI, 'src', 'fx', 'motion.json');
const VARIANTS = ['dark', 'light'];
const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');

export function playbookDir() {
  const dir = env.FREALLY_PLAYBOOK_DIR ?? join(UI, '..', '..', '..', 'Freally');
  return existsSync(join(dir, 'renders', 'hardware', 'dark', 'hardware.json')) ? dir : null;
}

/** The hardware set's files under `dir` (one folder per variant), as `variant/name`. */
function hardwareFiles(dir) {
  return VARIANTS.flatMap((v) =>
    existsSync(join(dir, v))
      ? readdirSync(join(dir, v))
          .filter((n) => n === 'hardware.json' || n.endsWith('.webp'))
          .sort()
          .map((n) => `${v}/${n}`)
      : [],
  );
}

function hardwareManifest(dir) {
  return {
    note: "The Freally playbook's hardware set (blender/fader.py), dark and light. Written by `node scripts/family-art.mjs`; held by its `--check`.",
    variants: VARIANTS,
    files: hardwareFiles(dir).map((path) => {
      const bytes = readFileSync(join(dir, path));
      return { path, bytes: bytes.length, sha256: sha256(bytes) };
    }),
  };
}

/** Every way the files in `dir` differ from `listed`; `extra` names files that should not be there. */
function setProblems(where, listed, dir, present) {
  const out = [];
  for (const f of listed) {
    const path = join(dir, f.path);
    if (!existsSync(path)) {
      out.push(`${where}: ${f.path} is missing`);
      continue;
    }
    const bytes = readFileSync(path);
    if (bytes.length !== f.bytes || sha256(bytes) !== f.sha256) out.push(`${where}: ${f.path} is not the set's bytes`);
  }
  const names = new Set(listed.map((f) => f.path));
  for (const p of present) if (!names.has(p)) out.push(`${where}: ${p} is not in the set`);
  return out;
}

function sync(from) {
  const hw = join(from, 'renders', 'hardware');
  rmSync(FADER, { recursive: true, force: true });
  for (const path of hardwareFiles(hw)) {
    mkdirSync(join(FADER, path, '..'), { recursive: true });
    copyFileSync(join(hw, path), join(FADER, path));
  }
  writeFileSync(join(FADER, 'manifest.json'), `${JSON.stringify(hardwareManifest(hw), null, 2)}\n`);

  const sfx = join(from, 'renders', 'sfx', 'ui');
  const manifest = JSON.parse(readFileSync(join(sfx, 'manifest.json'), 'utf8'));
  rmSync(SFX, { recursive: true, force: true });
  mkdirSync(SFX, { recursive: true });
  for (const f of manifest.files) copyFileSync(join(sfx, f.path), join(SFX, f.path));
  copyFileSync(join(sfx, 'manifest.json'), join(SFX, 'manifest.json'));
  mkdirSync(dirname(TABLE), { recursive: true });
  copyFileSync(join(from, 'ui-kit', 'src', 'fx', 'motion.json'), TABLE);
  console.log(
    `family-art: ${hardwareFiles(hw).length} hardware files, ${manifest.files.length} sounds and the timing table copied from ${from}`,
  );
}

function check() {
  const found = [];
  const hwAt = join(FADER, 'manifest.json');
  const sfxAt = join(SFX, 'manifest.json');
  if (!existsSync(hwAt) || !existsSync(sfxAt)) {
    console.error('family-art: the shared sets are not in public/ui — run `node scripts/family-art.mjs`');
    return 1;
  }
  const hw = JSON.parse(readFileSync(hwAt, 'utf8'));
  found.push(...setProblems('public/ui/fader', hw.files, FADER, hardwareFiles(FADER)));
  const sfxRaw = readFileSync(sfxAt);
  const sfx = JSON.parse(sfxRaw.toString('utf8'));
  const sounds = readdirSync(SFX).filter((n) => n !== 'manifest.json');
  found.push(...setProblems('public/ui/sfx/ui', sfx.files, SFX, sounds));
  const table = existsSync(TABLE) ? readFileSync(TABLE) : null;
  if (!table) found.push('src/fx/motion.json is missing');
  else if (sfx.motion && (table.length !== sfx.motion.bytes || sha256(table) !== sfx.motion.sha256))
    found.push('src/fx/motion.json is not the timing table the sounds were made from');

  const from = playbookDir();
  if (from) {
    const theirs = hardwareManifest(join(from, 'renders', 'hardware'));
    if (JSON.stringify(theirs.files) !== JSON.stringify(hw.files))
      found.push(`the playbook's hardware set has moved on (${from}) — run \`node scripts/family-art.mjs\``);
    if (!readFileSync(join(from, 'renders', 'sfx', 'ui', 'manifest.json')).equals(sfxRaw))
      found.push(`the playbook's sounds have moved on (${from}) — run \`node scripts/family-art.mjs\``);
    if (table && !readFileSync(join(from, 'ui-kit', 'src', 'fx', 'motion.json')).equals(table))
      found.push("src/fx/motion.json is not the playbook's timing table");
  }
  if (found.length) {
    console.error('family-art: the shared sets are not the playbook\'s:');
    for (const p of found) console.error(`  - ${p}`);
    return 1;
  }
  const skins = from && existsSync(join(from, 'blender', 'skins.py'));
  console.log(
    `family-art: ${hw.files.length} hardware files and ${sfx.files.length} sounds match their manifests; ` +
      (from ? `the playbook (${from}) has the same sets` : 'the playbook is not on this machine, so it was SKIPPED — only the committed manifests were compared') +
      (skins ? '' : '; the skins scene is not in the playbook yet (17.5d waits for it)'),
  );
  return 0;
}

const isMain = process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1];
if (isMain) {
  if (argv.includes('--check')) exit(check());
  const from = playbookDir();
  if (!from) {
    console.error('family-art: the Freally playbook is not on this machine (set FREALLY_PLAYBOOK_DIR)');
    exit(1);
  }
  sync(from);
}
