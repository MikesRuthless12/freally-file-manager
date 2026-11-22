/**
 * What the release app draws while it sits idle: every running animation
 * and every caller of requestAnimationFrame over two seconds. An idle
 * window should draw nothing (found 2026-11-21: an idle window kept a
 * third of a core and the GPU busy, and every copy on the PC ran slower
 * while it was open).
 *
 * Usage: node scripts/idle-probe.mjs [--wait=<s>]
 */
import { invoke, mainWindow, startApp } from './lib/app.mjs';

const waitArg = process.argv.find((a) => a.startsWith('--wait='));
const waitSeconds = waitArg ? Number(waitArg.slice('--wait='.length)) : 15;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const app = await startApp({ tool: 'idle-probe', env: { WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: '--mute-audio' } });
try {
  const { page } = await mainWindow(app.endpoint);
  const eula = await invoke(page, 'eula_status');
  if (!eula?.accepted) await invoke(page, 'eula_accept');
  await page.reload();
  await sleep(waitSeconds * 1000);
  const found = await page.evaluate(async () => {
    const animations = document.getAnimations().map((a) => {
      const target = a.effect?.target;
      const where = target
        ? `${target.tagName?.toLowerCase()}${target.id ? '#' + target.id : ''}.${String(target.className?.baseVal ?? target.className ?? '').split(' ').slice(0, 3).join('.')}`
        : '?';
      return `${a.animationName ?? a.transitionProperty ?? a.constructor.name} on ${where} (${a.playState}, iterations ${a.effect?.getTiming().iterations})`;
    });
    const callers = new Map();
    const original = window.requestAnimationFrame;
    window.requestAnimationFrame = (cb) => {
      const stack = (new Error().stack ?? '').split('\n').slice(2, 5).map((s) => s.trim()).join(' ← ');
      callers.set(stack, (callers.get(stack) ?? 0) + 1);
      return original.call(window, cb);
    };
    await new Promise((r) => setTimeout(r, 2000));
    window.requestAnimationFrame = original;
    return { animations, frames: [...callers.entries()].sort((a, b) => b[1] - a[1]) };
  });
  console.log(`animations running after ${waitSeconds} s idle: ${found.animations.length}`);
  for (const a of found.animations) console.log(`  ${a}`);
  console.log('requestAnimationFrame callers over 2 s:');
  for (const [stack, n] of found.frames) console.log(`  ${n}×  ${stack}`);
  // Where each spinner is: its row's text, so the component is known.
  const spinners = await page.evaluate(() =>
    [...document.querySelectorAll('.spinner')].map((s) => {
      const row = s.closest('[role=row], [data-testid], section, li, div');
      return `${row?.getAttribute('data-testid') ?? row?.className ?? '?'}: ${(row?.textContent ?? '').trim().slice(0, 80)}`;
    }),
  );
  for (const s of spinners) console.log(`  spinner in ${s}`);

  // `--copy-test=<engine exe>|<src>|<dst root>`: the engine's copy timed with
  // the window's animations running, the wordmark paused, and all paused.
  const copyArg = process.argv.find((a) => a.startsWith('--copy-test='));
  if (copyArg) {
    const [exe, src, root] = copyArg.slice('--copy-test='.length).split('|');
    const { spawnSync } = await import('node:child_process');
    const time = (label) => {
      const out = spawnSync(exe, [src, root, ''], { encoding: 'utf8', windowsHide: true });
      console.log(`  ${label.padEnd(34)} ${out.stdout.trim()}`);
    };
    const pause = (css) =>
      page.evaluate((rule) => {
        const s = document.createElement('style');
        s.textContent = rule;
        document.head.append(s);
      }, css);
    time('animations running');
    await pause('.wordmark__spin { animation-play-state: paused !important; }');
    await sleep(1000);
    time('the wordmark paused');
    await pause('* { animation-play-state: paused !important; }');
    await sleep(1000);
    time('every animation paused');
  }
} finally {
  app.stop();
}
