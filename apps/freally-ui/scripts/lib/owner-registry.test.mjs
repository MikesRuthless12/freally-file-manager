// The owner's own Freally entries in the registry, put back after the app
// leg exactly as they were found (node --test).
//
// Found 2026-12-07: the leg's Explorer test judged "the owner has entries"
// by the paste command alone, and took his right-drag entries away; and the
// copy handler's choice, its program's path and its loader in the Run key
// were left as the leg's tests set them, with no record of what they were.

import assert from 'node:assert/strict';
import { test } from 'node:test';

import { OWNER_KEYS, RUN_KEY, RUN_VALUE, restoreSteps, runValueReg } from './owner-registry.mjs';

const keys = (files) => OWNER_KEYS.map((key, i) => ({ key, file: files[i] ?? null, text: files[i] ? `saved ${i}` : null }));

test('a key found as it is now is left alone; nothing is deleted to be put back', () => {
  const saved = { keys: keys(['a.reg', null, null, null]), runValue: null, runFile: null };
  const now = { keys: saved.keys.map((k) => k.text), runValue: null };
  assert.deepEqual(restoreSteps(saved, now), []);
});

test('a key the leg changed goes back to its saved copy', () => {
  const saved = { keys: keys(['a.reg', null, null, null]), runValue: null, runFile: null };
  const now = { keys: ['changed', null, null, null], runValue: null };
  assert.deepEqual(restoreSteps(saved, now), [
    { args: ['delete', OWNER_KEYS[0], '/f'], mayFail: true },
    { args: ['import', 'a.reg'] },
  ]);
});

test('a key the leg made where there was none is taken away', () => {
  const saved = { keys: keys([null, null, null, null]), runValue: null, runFile: null };
  const now = { keys: [null, 'made by the leg', null, null], runValue: null };
  assert.deepEqual(restoreSteps(saved, now), [{ args: ['delete', OWNER_KEYS[1], '/f'], mayFail: true }]);
});

test("the loader's Run value: put back as found, or taken away when there was none", () => {
  const none = { keys: keys([null, null, null, null]), runValue: null, runFile: null };
  assert.deepEqual(restoreSteps(none, { keys: [null, null, null, null], runValue: '"x.exe" --copy-handler' }), [
    { args: ['delete', RUN_KEY, '/v', RUN_VALUE, '/f'], mayFail: true },
  ]);
  const had = { ...none, runValue: '"old.exe" --copy-handler', runFile: 'run.reg' };
  assert.deepEqual(restoreSteps(had, { keys: [null, null, null, null], runValue: '"new.exe" --copy-handler' }), [
    { args: ['import', 'run.reg'] },
  ]);
  assert.deepEqual(restoreSteps(had, { keys: [null, null, null, null], runValue: '"old.exe" --copy-handler' }), []);
});

test("the Run value's file holds that one value, its quotes and backslashes escaped", () => {
  const text = runValueReg('"C:\\Apps\\Freally File Manager\\freally-file-manager.exe" --copy-handler');
  assert.equal(
    text,
    'Windows Registry Editor Version 5.00\r\n\r\n' +
      '[HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Run]\r\n' +
      '"FreallyCopyHandler"="\\"C:\\\\Apps\\\\Freally File Manager\\\\freally-file-manager.exe\\" --copy-handler"\r\n',
  );
});
