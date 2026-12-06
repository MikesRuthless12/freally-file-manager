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

/**
 * Published values the tests check against (known answers): short facts from
 * standards and documentation, credited with where they come from and on what
 * terms (the owner's rule *Nothing of anyone else's*, 2026-12-05).
 */
export const TEST_DATA = `## Test data from published standards and documentation

The tests compare the app's results with these published values. They are used as expected answers only; none of their texts or code is copied into the app.

| Values | Used in | Source | Terms |
|---|---|---|---|
| MD5 digests of the RFC 1321 test suite (§ A.5) | \`crates/freally-hash\` tests | RFC 1321 (R. Rivest, 1992) | published test results, used as facts; the RFC's reference code is not used |
| SHA-1, SHA-256 and SHA-512 example digests | \`crates/freally-hash\` tests | NIST FIPS 180-2, Appendices A–C | a work of the US government, not subject to copyright in the US |
| BLAKE3 digests of the empty input and of one zero byte | \`crates/freally-hash\` tests | the BLAKE3 team's \`test_vectors/test_vectors.json\` (<https://github.com/BLAKE3-team/BLAKE3>) | CC0-1.0, or Apache-2.0 (with or without the LLVM exception), at the user's choice |
| xxHash3 digests of short inputs | \`crates/freally-hash\` tests | computed with the xxHash reference tool (<https://github.com/Cyan4973/xxHash>) | xxHash is BSD-2-Clause; the values are its outputs |
| The PKCE example verifier and challenge | \`crates/freally-cloud\` tests | RFC 7636 Appendix B (IETF, 2015) | the IETF Trust's Legal Provisions for RFCs; used as facts |
| The Signature Version 4 example secret, date, scope and string-to-sign | \`crates/freally-server\` tests | Amazon Web Services' published SigV4 examples | AWS's documentation; short example values used as test inputs, the expected signature computed independently |

## On the website, never in the app

The product's pages (\`docs/\`, published on freallyproducts.com) are set in two fonts, served with their licences beside them; the app uses the system's own faces.

| Font | Licence | Source |
|---|---|---|
| Inter (\`docs/kit/fonts/inter-*.woff2\`) | SIL Open Font License 1.1, [\`OFL-Inter.txt\`](docs/kit/fonts/OFL-Inter.txt) | <https://github.com/rsms/inter> |
| JetBrains Mono (\`docs/kit/fonts/jetbrains-mono-*.woff2\`) | SIL Open Font License 1.1, [\`OFL-JetBrainsMono.txt\`](docs/kit/fonts/OFL-JetBrainsMono.txt) | <https://github.com/JetBrains/JetBrainsMono> |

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
  out += TEST_DATA;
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
