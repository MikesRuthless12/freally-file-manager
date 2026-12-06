#!/usr/bin/env node
/**
 * `THIRD-PARTY-NOTICES.md`, written from what ships (before going public,
 * 2026-12-05; Freally Sourcerer's `xtask third-party-notices` is the model).
 *
 * The Rust side is every crate the shipped programs link, read from
 * `cargo metadata` and walked from the programs a person installs (the app,
 * `freally-ui`; its privileged helper, `freally-helper`; Explorer's copy
 * handler, `freally-shellext`) along normal dependencies only: a build
 * script's or a test's crates are not in what ships. Every platform's are
 * listed, so the file is the same on each. The JavaScript side is the
 * window's production packages and the phone companion's (published on the
 * site at `docs/mobile/`), as `pnpm licenses list --prod` reports them, with
 * the development packages a build compiles into them. A `NOTICE` file,
 * which Apache-2.0 asks to travel with its work, is carried through whole.
 *
 * Usage: node scripts/third-party-notices.mjs [--check]
 * `--check` writes nothing and fails when the file no longer matches: a
 * dependency added, removed or moved without its credit (the CI gate).
 * Authors are named without their addresses.
 */

import { spawnSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { argv, exit } from 'node:process';
import { fileURLToPath, pathToFileURL } from 'node:url';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const OUT = join(ROOT, 'THIRD-PARTY-NOTICES.md');

/** The programs a person installs, by package name. */
export const PROGRAMS = ['freally-ui', 'freally-helper', 'freally-shellext'];

/**
 * Development packages whose code a build compiles into what ships (Svelte's
 * runtime, Vite's preload helper; the phone companion's service worker is
 * Workbox's, written by `vite-plugin-pwa`).
 */
export const COMPILED_IN = (name) => name === 'svelte' || name === 'vite' || name.startsWith('workbox-');

/** The frontends that ship: the window, and the phone companion's page. */
const FRONTENDS = [join(ROOT, 'apps', 'freally-ui'), join(ROOT, 'apps', 'freally-mobile')];

/** A fixed command line (no outside input in it): `pnpm` is a `.cmd` on Windows, so cmd.exe runs it there. */
function run(line, cwd) {
  const [cmd, args] = process.platform === 'win32' ? ['cmd', ['/d', '/s', '/c', line]] : ['sh', ['-c', line]];
  const out = spawnSync(cmd, args, { cwd, encoding: 'utf8', maxBuffer: 256 * 1024 * 1024, windowsHide: true });
  if (out.status !== 0) throw new Error(`${line} failed (${out.status}): ${out.stderr}`);
  return out.stdout;
}

/** `Jane Doe <jane@example.org>` → `Jane Doe`: names, never addresses. */
export function authors(list) {
  return list
    .filter((a) => typeof a === 'string')
    .map((a) =>
      a
        .split('<')[0]
        .split(/\s+/)
        .filter((word) => word && !word.includes('@'))
        .join(' '),
    )
    .filter(Boolean)
    .join(', ');
}

/** A table cell: one line, no column break. */
export function cell(s) {
  return String(s).replaceAll('|', '\\|').replace(/[\r\n]/g, ' ');
}

function noticeIn(dir) {
  for (const name of ['NOTICE', 'NOTICE.txt', 'NOTICE.md']) {
    try {
      const text = readFileSync(join(dir, name), 'utf8').replaceAll('\r\n', '\n').trim();
      if (text) return text;
    } catch {
      // none by that name
    }
  }
  return undefined;
}

const key = (c) => `${c.name}\u0000${c.version}\u0000${c.licence}\u0000${c.authors}\u0000${c.home}`;
const byKey = (a, b) => (key(a) < key(b) ? -1 : key(a) > key(b) ? 1 : 0);

function dedup(list) {
  const seen = new Map();
  for (const c of list) if (!seen.has(key(c))) seen.set(key(c), c);
  return [...seen.values()].sort(byKey);
}

/** The crates `programs` link: their normal dependencies, transitively, leaving out this repository's own. */
export function shippedCrates(meta, programs = PROGRAMS) {
  const packages = new Map(meta.packages.map((p) => [p.id, p]));
  const edges = new Map(
    meta.resolve.nodes.map((n) => [
      n.id,
      n.deps.filter((d) => d.dep_kinds.some((k) => k.kind === null)).map((d) => d.pkg),
    ]),
  );
  const todo = meta.packages.filter((p) => programs.includes(p.name) && p.source === null).map((p) => p.id);
  if (todo.length !== programs.length) throw new Error(`the workspace does not hold all of ${programs.join(', ')}`);
  const seen = new Set();
  while (todo.length) {
    const id = todo.pop();
    if (seen.has(id)) continue;
    seen.add(id);
    todo.push(...(edges.get(id) ?? []));
  }
  return dedup(
    [...seen]
      .map((id) => packages.get(id))
      // This repository's own crates have no source.
      .filter((p) => p && p.source !== null)
      .map((p) => ({
        name: p.name,
        version: p.version,
        licence: p.license ?? 'see its home',
        authors: authors(p.authors ?? []),
        home: p.repository ?? p.homepage ?? `https://crates.io/crates/${p.name}`,
        notice: noticeIn(dirname(p.manifest_path)),
      })),
  );
}

/** One `pnpm licenses list --json` answer, as credits. */
export function jsCredits(byLicence, keep = () => true) {
  const credits = [];
  for (const [licence, list] of Object.entries(byLicence)) {
    for (const p of list.filter((p) => keep(p.name))) {
      (p.versions ?? []).forEach((version, i) => {
        credits.push({
          name: p.name,
          version,
          licence,
          authors: authors([typeof p.author === 'string' ? p.author : (p.author?.name ?? '')]),
          home: p.homepage ?? `https://www.npmjs.com/package/${p.name}`,
          notice: p.paths?.[i] ? noticeIn(p.paths[i]) : undefined,
        });
      });
    }
  }
  return credits;
}

function shippedJs() {
  const credits = [];
  for (const ui of FRONTENDS) {
    credits.push(...jsCredits(JSON.parse(run('pnpm licenses list --prod --json', ui))));
    credits.push(...jsCredits(JSON.parse(run('pnpm licenses list --json', ui)), COMPILED_IN));
  }
  return dedup(credits);
}

/**
 * What the repository holds from others and never ships: the files Claude
 * Code reads while it works here. Each was checked against its source on
 * 2026-12-05.
 */
export const IN_THE_REPOSITORY = `## In the repository, never in the app

These files guide Claude Code while it works in this repository. They are never compiled, never in an installer and never in the app.

- **\`.claude/CLAUDE.md\`** is the \`CLAUDE.md\` of *andrej-karpathy-skills* by forrestchang, word for word, under the MIT License as that project states it (its README's *License* section and its \`.claude-plugin/plugin.json\`; the project has no \`LICENSE\` file and gives no copyright line). Source: <https://github.com/multica-ai/andrej-karpathy-skills> (formerly \`forrestchang/andrej-karpathy-skills\`). The MIT License's text, as it applies to that file:

> Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:
>
> The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.
>
> THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

- **\`.claude/skills/frontend-design/\`**, the *frontend-design* skill by Anthropic, word for word, under the Apache License 2.0, its text beside it in [\`LICENSE.txt\`](.claude/skills/frontend-design/LICENSE.txt). Source: <https://github.com/anthropics/skills/tree/main/skills/frontend-design>.
- **\`.claude/skills/security-audit-skill-main/\`**, the *security-audit* skill by Cloudflare, Inc., under the MIT License, its text and copyright notice beside it in [\`LICENSE\`](.claude/skills/security-audit-skill-main/LICENSE). Source: <https://github.com/cloudflare/security-audit-skill>.
- **\`.claude/skills/ui-ux-pro-max/\`**, the *ui-ux-pro-max* skill by Next Level Builder (installed from its commit \`ccce51c\`), under the MIT License, its text and copyright notice beside it in [\`LICENSE\`](.claude/skills/ui-ux-pro-max/LICENSE). Source: <https://github.com/nextlevelbuilder/ui-ux-pro-max-skill>.

`;

export function render(rust, js) {
  let out = '# Third-Party Notices\n\n';
  out +=
    'Freally File Manager is built on the work of others. This file credits every third-party library its programs carry ' +
    "(the app, its privileged helper and Explorer's copy handler) and every package its window and its phone companion run, " +
    'each with its licence, its authors and its home, and carries through the NOTICE files their licences ask for.\n\n' +
    'It is written from the lockfiles by `node scripts/third-party-notices.mjs`; a gate fails when it no longer matches what ships.\n\n';
  for (const [title, list] of [
    ['Rust crates', rust],
    ['JavaScript packages', js],
  ]) {
    out += `## ${title} (${list.length})\n\n| Name | Version | Licence | Authors | Home |\n|---|---|---|---|---|\n`;
    for (const c of list) {
      out += `| ${cell(c.name)} | ${cell(c.version)} | ${cell(c.licence)} | ${cell(c.authors)} | ${cell(c.home)} |\n`;
    }
    out += '\n';
  }
  out += IN_THE_REPOSITORY;
  const notices = [...rust, ...js].filter((c) => c.notice);
  if (notices.length) {
    out += '## NOTICE files\n\n';
    for (const c of notices) out += `### ${c.name} ${c.version}\n\n\`\`\`text\n${c.notice}\n\`\`\`\n\n`;
  }
  return out;
}

if (argv[1] && import.meta.url === pathToFileURL(argv[1]).href) {
  const check = argv.includes('--check');
  const meta = JSON.parse(run('cargo metadata --format-version 1 --locked', ROOT));
  const rust = shippedCrates(meta);
  const js = shippedJs();
  const text = render(rust, js);
  if (check) {
    let onDisk = '';
    try {
      onDisk = readFileSync(OUT, 'utf8').replaceAll('\r\n', '\n');
    } catch {
      // missing: fails below
    }
    if (onDisk !== text) {
      console.error(
        `THIRD-PARTY-NOTICES.md does not credit what ships (${rust.length} crates, ${js.length} packages): ` +
          'run `node scripts/third-party-notices.mjs` and commit it',
      );
      exit(1);
    }
    console.log(`third-party notices OK: ${rust.length} crates, ${js.length} packages credited`);
  } else {
    writeFileSync(OUT, text);
    console.log(`wrote ${OUT} (${rust.length} crates, ${js.length} packages)`);
  }
}
