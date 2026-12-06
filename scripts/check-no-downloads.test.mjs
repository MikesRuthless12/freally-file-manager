// The no-downloads gate's reading of the workflows (node --test).
//
// ⛔ No installer on GitHub, ever (the owner, 2026-12-05; global CLAUDE.md):
// a workflow that builds the app keeps nothing: no `upload-artifact` of a
// build, no release upload. Before the repository went public (2026-12-06),
// release.yml still uploaded the installers on a v*.*.* tag, to a release and
// as an Actions artifact anyone signed in could download.

import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

import { activeUploads } from './check-no-downloads.mjs';

const ROOT = join(import.meta.dirname, '..');

test('an upload step that runs is found, by its name', () => {
  const yml = [
    'jobs:',
    '  build:',
    '    steps:',
    '      - name: Upload build artifacts',
    '        uses: actions/upload-artifact@v4',
    '      - name: Upload to GitHub Release',
    '        if: startsWith(github.ref, \'refs/tags/v\')',
    '        uses: softprops/action-gh-release@v2',
  ].join('\n');
  assert.deepEqual(activeUploads(yml), ['Upload build artifacts', 'Upload to GitHub Release']);
});

test('a step or a job switched off keeps nothing', () => {
  const yml = [
    'jobs:',
    '  build:',
    '    steps:',
    '      - name: Upload build artifacts',
    '        if: ${{ false }}',
    '        uses: actions/upload-artifact@v4',
    '  publish:',
    '    if: ${{ false }}',
    '    runs-on: ubuntu-latest',
    '    steps:',
    '      - name: Notes',
    '        run: gh release edit "$TAG" --notes-file notes.md',
  ].join('\n');
  assert.deepEqual(activeUploads(yml), []);
});

test("this repository's workflows keep nothing", () => {
  for (const name of ['release.yml', 'ci.yml']) {
    const yml = readFileSync(join(ROOT, '.github', 'workflows', name), 'utf8');
    assert.deepEqual(activeUploads(yml), [], name);
  }
});
