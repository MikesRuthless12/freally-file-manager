// `node --test scripts/third-party-notices.test.mjs`: the notices credit what
// ships, name no one's address, and credit what the repository holds from
// others that never ships (before going public, 2026-12-05).

import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

import { authors, cell, COMPILED_IN, jsCredits, render, shippedCrates } from './third-party-notices.mjs';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');

test('authors are named without their addresses', () => {
  assert.equal(
    authors(['Jane Doe <jane@example.org>', 'someone@example.org', 'Rich Writer rich@example.org', 'The Project Developers']),
    'Jane Doe, Rich Writer, The Project Developers',
  );
});

test('a cell never breaks the table', () => {
  assert.equal(cell('MIT | Apache\nmore'), 'MIT \\| Apache more');
});

test("only what the programs link is credited: no build or test crate, none of the repository's own", () => {
  const pkg = (id, source = 'registry+https://github.com/rust-lang/crates.io-index') => ({
    id,
    name: id,
    version: '1.0.0',
    source,
    license: 'MIT',
    authors: [],
    manifest_path: join(ROOT, 'no-such-dir', id, 'Cargo.toml'),
  });
  const dep = (pkg, kind = null) => ({ pkg, dep_kinds: [{ kind }] });
  const meta = {
    packages: [pkg('freally-ui', null), pkg('freally-core', null), pkg('serde'), pkg('cc'), pkg('tempfile')],
    resolve: {
      nodes: [
        { id: 'freally-ui', deps: [dep('freally-core'), dep('cc', 'build'), dep('tempfile', 'dev')] },
        { id: 'freally-core', deps: [dep('serde')] },
        { id: 'serde', deps: [] },
        { id: 'cc', deps: [] },
        { id: 'tempfile', deps: [] },
      ],
    },
  };
  assert.deepEqual(
    shippedCrates(meta, ['freally-ui']).map((c) => c.name),
    ['serde'],
  );
});

test('the window keeps what a build compiles into it, and nothing else of its tools', () => {
  const list = {
    MIT: [
      { name: 'svelte', versions: ['5.0.0'], paths: [] },
      { name: 'vitest', versions: ['3.0.0'], paths: [] },
      { name: 'workbox-window', versions: ['7.0.0'], paths: [] },
    ],
  };
  assert.deepEqual(
    jsCredits(list, COMPILED_IN).map((c) => c.name),
    ['svelte', 'workbox-window'],
  );
});

// The owner's choice (2026-12-05): the S3 signature tests and their AWS
// example values are gone with the signing code (Amazon US 11,356,457).
test('the notices credit no AWS signing example, now that nothing signs', () => {
  assert.ok(!render([], []).includes('Signature Version 4'));
});

test('the notices credit what the repository holds and never ships', () => {
  const out = render([], []);
  for (const needle of [
    '## In the repository, never in the app',
    '`.claude/CLAUDE.md`',
    'andrej-karpathy-skills',
    '`.claude/skills/frontend-design/`',
    'Apache License 2.0',
    '`.claude/skills/security-audit-skill-main/`',
    'Cloudflare, Inc.',
    '`.claude/skills/ui-ux-pro-max/`',
    'Next Level Builder',
    '## Test data from published standards and documentation',
    'RFC 1321',
    'FIPS 180-2',
    'BLAKE3',
    'RFC 7636',
    '## On the website, never in the app',
    'OFL-Inter.txt',
    'OFL-JetBrainsMono.txt',
    'Permission is hereby granted, free of charge',
  ]) {
    assert.ok(out.includes(needle), `the notices lack ${needle}`);
  }
});

test('the committed notices credit the runtime the window is compiled with, and the phone companion', () => {
  const notices = readFileSync(join(ROOT, 'THIRD-PARTY-NOTICES.md'), 'utf8');
  for (const name of ['svelte', 'vite', 'peerjs', '@tauri-apps/api', 'tauri', 'tokio']) {
    assert.ok(notices.includes(`| ${name} | `), `${name} is not credited`);
  }
});
