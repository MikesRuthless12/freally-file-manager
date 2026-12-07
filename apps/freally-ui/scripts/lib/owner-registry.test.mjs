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

// Found 2026-12-07: the leg stopped every copy-handler loader started after
// it began, and one was the owner's own, started by his Explorer while the
// leg ran its Library tests (his copy handler is Freally). Only a loader
// started while one of the leg's own Explorer tests ran is the leg's.
test('only a loader started while the leg ran its own Explorer tests is stopped', async () => {
  const { loadersToStop } = await import('./owner-registry.mjs');
  const at = (hhmm) => new Date(`2026-12-07T${hhmm}:00Z`);
  const since = at('11:50');
  const windows = [
    [at('12:00'), at('12:02')],
    [at('12:10'), at('12:11')],
  ];
  const found = [
    { pid: 1, created: at('11:40') }, // there before the leg: never the leg's
    { pid: 2, created: at('11:56') }, // the owner's Explorer, between the leg's tests
    { pid: 3, created: at('12:01') }, // inside an Explorer test: the leg's
    { pid: 4, created: at('12:10') }, // at a window's very start: the leg's
    { pid: 5, created: at('12:05') }, // between: his
  ];
  assert.deepEqual(loadersToStop(found, since, windows), [3, 4]);
  assert.deepEqual(loadersToStop(found, since, []), [], 'no Explorer test ran: nothing is the leg\'s');
});
