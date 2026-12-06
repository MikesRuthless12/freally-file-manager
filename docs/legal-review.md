# Legal review — Freally File Manager

Kept under the owner's rule *Always legal, always disclosed* (2026-11-30). Claude is not a lawyer: this records what was checked, against which licence or rule, and what was done. It is clean by construction: the owner's own work, others' only under a licence the AGPL-3.0 can include, everything disclosed. Rebuilt in full on 2026-12-05 (TASK-LEGAL1, the owner's word of 2026-12-04 night: *"yes, both tonight"*). **The gate:** nothing flagged is released. `scripts/check-legal-flags.mjs` reads the register below and refuses while any row says *flagged*; the release workflow and `ci:local` run it, and `scripts/check-legal-flags.test.mjs` pins it. The repository is private; going public waits for the owner's review of this audit (his word, 2026-12-04 night).

## The register (2026-12-05)

| What | Verdict | Why |
|---|---|---|
| The copy engine, verify after copy, hashing and checksum files, crash and reboot resume, history, re-runs and undo (`freally-core`, `freally-hash`, `freally-journal`, `freally-history`) | cleared | the owner's own code over the operating systems' documented file APIs and their own fast paths (copy offload, clone, sparse files) |
| Being Explorer's copy handler (`freally-shellext`) | cleared | the shell's documented, public extension points (`IFileOperation`, `ICopyHook`), installed only when the user chooses; nothing of Windows is altered or bypassed |
| Sync and live mirror, the folder watcher (`freally-sync`, `freally-watch`) | cleared | the owner's own code; the user's own folders |
| The built-in file server (`freally serve`, `freally-server`) | cleared | off until the user starts it; serves only what the user shares, with the authentication described in `docs/SECURITY.md` |
| Snapshots, backups and their repository format (`freally-snapshot`, `freally-chunk`, `freally-chunk-remote`, CDR-0 and its Python reader `cdr-py`) | cleared | the owner's own code and format; `cdr-py` is the owner's own, dual MIT/Apache-2.0 so anyone can read their own backups |
| Cloud targets (`freally-cloud`: SFTP and object stores) | cleared | the user's own accounts and keys, kept in the operating system's store; no service of the owner's |
| Encryption (`freally-crypt`) | cleared | standard algorithms from the RustCrypto and dalek crates and `age` (AES-GCM, X25519, Ed25519, scrypt, BLAKE2/BLAKE3, SHA-1/SHA-2 for checksums and the formats that need them, HMAC, RSA where a cloud protocol requires it; MIT/Apache-2.0). **Export:** open source with standard cryptography only; under the US EAR (§ 740.13(e), as amended 2021) publicly available source using only standard cryptography needs no notification. Nothing proprietary or non-standard |
| Secure delete (`freally-secure-delete`) and the planned default delete handler (TASK-DH1) | cleared | the owner's own code; the user's own files, on their command |
| Disk rescue (`freally-recovery`) | cleared | reads the user's own failing disk; no protection or encryption is bypassed |
| The visual-duplicate warning (`freally-perceptual`) | cleared | a gradient ("dHash") perceptual hash from the `image-hasher` crate (MIT/Apache-2.0): an old, published, well-known technique with no patent known to the review |
| Merge previews (`freally-mergeview`) | changed | images, PSD, PDF and audio previews of the user's own files. **2026-12-05:** the AAC decoder was taken out (later AAC patents may still run; the clean alternative, as MIDI Master did); `deny.toml` bans it; the preview reads WAV, MP3 (patents expired 2017) and FLAC. **Video thumbnails** run a copy of FFmpeg the user installed, only when they turn it on: nothing of FFmpeg is shipped, linked or distributed |
| Mounting a backup as a drive (`freally-mount`) | cleared | `fuser` (MIT) on Linux and macOS; on Windows `winfsp_wrs` (MIT), and the WinFsp driver the user installs themselves (GPL-3.0 with its FLOSS exception); the GPL `winfsp-sys` is deliberately not used |
| Plugins (`freally-plugin`) | cleared | WebAssembly run in `wasmtime` (Apache-2.0 with the LLVM exception), sandboxed; plugin downloads refuse loopback, private and link-local addresses (S-19/S-22) |
| The phone companion (`freally-mobile`, `docs/mobile/`) | cleared | WebRTC between the user's own devices; the meeting point is PeerJS's free public broker (no account, nobody's renewal, the rule *Nothing to pay for, renew or remember*) or one the user sets; PeerJS is MIT. **Data:** the broker sees two connection ids and network addresses, never a file |
| Collaboration (`freally-collab`) and webhooks | cleared | peer-to-peer between the user's own invitees; webhooks go where the user points them (a local ntfy included) |
| Provenance signing (`freally-provenance`) | cleared | Ed25519 signatures with keys in the operating system's store (S-48: the portable plain key is moved and wiped) |
| Keep-awake, paste catcher, diagnostics, settings, the CLI (`freally-power`, `freally-paste-catch`, `freally-diag`, `freally-settings`, `freally-cli`) | cleared | the owner's own code over documented OS APIs; diagnostics stay on the machine unless the user sends a report |
| The Report button | cleared | the fleet's no-server report: a GitHub issue or an email the person reads and sends; a private app's issues go to the public `freally-bugs` |
| The interface sounds (`public/ui/sfx/ui/`) | cleared | synthesised in code by the playbook's `blender/ui_sfx.py` (numpy DSP, no samples), held byte for byte to the set's manifest |
| The hardware art, cursor, plot, EULA, UI and intro kits | cleared | the owner's own (Freally Bugs and the playbook), synced, never edited here |
| The intro | cleared | the owner's own logo and the fleet's scanner, silent (intro kit `f1e814712e6c`); the old trap-beat intro, made from purchased sample packs, was removed on 2026-11-30 under the rule *No purchased sample, ever* |
| Fonts | cleared | Inter and JetBrains Mono on the docs site (SIL OFL 1.1, with their licences); the app uses the system's own faces |
| The docs site (`docs/`) | cleared | the fleet's site kit; the features page compares six commercial tools from their makers' own pages, checked 2026-10-02, with its sources listed (nominative and dated; to be re-checked or dropped when stale); no download is offered (`scripts/check-no-downloads.mjs`) |
| Names of products and companies | cleared | plain factual mentions (Windows, Explorer, macOS, Linux, the compared tools, cloud providers, FFmpeg, WinFsp, PeerJS); no logo of theirs. The supply-chain audit records (`supply-chain/imports.lock`) name the auditors of other organisations' published `cargo vet` audits, as that format requires |
| `.claude/skills/` (`frontend-design`, `ui-ux-pro-max`, `security-audit-skill-main`) | cleared | development aids for Claude, not shipped: Anthropic's (Apache-2.0), Next Level Builder's and Cloudflare's (MIT), each with its licence beside it and credited in `THIRD-PARTY-NOTICES.md`; each checked against its public source on 2026-12-05. `dark-luxury-design` sits on the owner's PC only (git-ignored, never committed) |
| `.claude/CLAUDE.md` | cleared | a development aid for Claude, not shipped: the `CLAUDE.md` of *andrej-karpathy-skills* (forrestchang), word for word, MIT as that project states it; credited with the MIT text in `THIRD-PARTY-NOTICES.md` (2026-12-05; the morning's "no licence" reading was wrong) |

## Third-party code

1,615 packages (the Rust and npm lock files, read 2026-12-05 by `Havoc Software\tools\agpl\licence_compat.py`): 1,597 permissive (MIT, Apache-2.0, BSD, ISC, Zlib, Unicode, CC0, OFL and the like), 18 under MPL-2.0 or GPL-3.0 that the AGPL-3.0 can include (Tauri's `cssparser` and `selectors`, `symphonia`'s remaining crates, `option-ext`, `dtoa-short`, the build-time `lightningcss`, and the fleet's own `freally-window-picture`, GPL-3.0 at its `window-picture-v1` tag), none that it can't. `cargo deny check licenses` enforces the allow-list on every build. **`THIRD-PARTY-NOTICES.md`** (written 2026-12-05 by `scripts/third-party-notices.mjs`, held by its `--check` gate and test in `ci:local`) credits every crate the shipped programs link (1,008: the app, the privileged helper, Explorer's copy handler) and every package the window and the phone companion run (28), with licence, authors and home, and carries their NOTICE files through.

## The history (every pushed commit, every branch; checked 2026-12-05)

- **Authors:** all 738 pushed commits are the owner's (his own addresses and his GitHub account) or Claude's at his direction; no outside contribution was ever merged.
- **No secret or key:** the scan's seven hits are the strings `BEGIN … PRIVATE KEY` in doc comments and in a test that builds a dummy key (`AAAA`), not keys; no key file was ever committed. **No personal data** beyond the owner's commit address, which he has said may be public (2026-11-30), and freallyproducts@gmail.com; the other addresses are placeholders in tests and docs (`attacker.com`, a service-account example) and the PeerJS bundle's own. **No real person's name** (the 2,352 names of MIDI Master's former roster, exact case: the matches are ordinary words and translations, "Total", "Case", "Future", German "Solange" and "Metrik"); **no sample-pack name**; **no paid-plan wording** at the tip.
- **Media:** the seven interface sounds (above), nothing else.
- **Releases:** five, all drafts. No Actions artifact is live.

## Found and changed

- **2026-11-30 — the intro's trap beat** was built from purchased sample packs, whose terms don't allow them in software; removed, and the intro replaced (now the silent scanner).
- **2026-12-05 — the merge preview decoded AAC**, whose later patents may still run: the decoder is out and banned (above).
- **2026-12-05 — `docs/SECURITY.md` had lost its build-hardening section** in the November recovery, and the build scripts' comments claimed Control Flow Guard and pointer authentication that aren't on. Both now say what is true.

## The licence: AGPL-3.0-only, with a commercial licence on request (2026-12-04)

- **What changed.** From 2026-12-04 the project's own code is under the GNU Affero General Public License,
  version 3 only (`LICENSE`, the text as gnu.org serves it). Before then it was All Rights Reserved and source-visible, in a private repository; nothing was ever released, so no published version carries that licence. The author also offers a closed-source
  commercial licence on request (freallyproducts@gmail.com), for anyone who wants to keep their changes
  closed; the app itself stays free for everyone. The owner's words: *"i want to ensure that anyone can
  modify it, but if they do they have to share their code"*; *"if they want my version then they have to
  contact me and buy a license from me"*; *"i am never planning on selling it"*; and for every repository,
  public and private: *"i want all my repos, public and private to adopt this dual-licensing"*.
- **Who can relicense.** Only the copyright holder. Every commit in this repository's history is the owner's
  (under his two author names) or written by Claude at his direction; no outside contribution has been merged.
  Checked 2026-12-04: of the 1,294 commits on every branch, 1,291 are authored by Mike Weaver (his own addresses) or Mike DoubleYou (his GitHub account, MikesRuthless12, for pull-request merges) and 3 by Claude at his direction; the only co-authors are Claude models.
- **Outside contributions.** None accepted without a contributor licence agreement, since the commercial
  licence needs the author to hold the copyright of all of the code (`CONTRIBUTING.md`, said in the README).
  There is no CLA yet, so pull requests are closed unmerged and the change is asked for as an issue.
- **AI-written code (an open question, disclosed).** Much of the code was written by Claude (an AI) at the
  owner's direction. The US Copyright Office's report of 29 January 2025 (*Copyright and Artificial
  Intelligence, Part 2: Copyrightability*) says copyright needs human authorship: purely AI-generated
  material is not protected, prompts alone generally don't make one its author, and a human's creative
  selection, arrangement and changes can be (upheld in *Thaler v. Perlmutter*, D.C. Cir., March 2025). How
  far the owner's own authorship reaches in this repository is unsettled. It bears on how far the AGPL (or
  a commercial licence) can be enforced, not on anyone's right to use the code. So a commercial licence is
  offered *as is*, says the code was written with AI assistance under his direction, and promises no more
  than he holds; his direction and decisions are recorded in the roadmaps, handoffs and commits.
- **Third-party parts** keep their own licences (`THIRD-PARTY-NOTICES.md` and `deny.toml`); a commercial licence covers the author's own code
  only, and never the Freally names or icons (`TRADEMARKS.md`, AGPL-3.0 § 7(e)). Every dependency's licence
  is one the AGPL-3.0 can include (GPL-3.0 code may be combined with it under § 13 of both). `deny.toml` still allows only permissive licences for third parties (it refused the GPL-3.0 `winfsp-sys` before, and still would), so a closed commercial licence can ship every dependency; only the owner's own crates and plugins are AGPL.
- **Where it is said:** `LICENSE`, the manifests (`AGPL-3.0-only`), the README's top line and its *Licence*
  section, `CONTRIBUTING.md`, `TRADEMARKS.md`, `EULA.md` (dated 2026-12-04 and shown again: the AGPL's agreement, without the draft banner, the old restrictions, indemnity, termination or the blank governing law), the installer's licence page, the Flatpak metadata, the winget manifest, the Finder extension's copyright, the Nautilus extension's header, `deny.toml`, the site's footer and its free-forever lines in all 18 languages, and the changelog.
