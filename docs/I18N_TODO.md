# i18n review queue

**Scope: the entire app — 796 Fluent keys × 17 non-English locales —
needs human-translator review before a public v1.0 release.** Today's
non-English locales ship machine-translated drafts flagged `# MT`
inside `locales/<code>/freally.ftl`. The Rust / CI lint
(`cargo run -p xtask -- i18n-lint`) verifies *key parity*, *literal-
key coverage*, and *Fluent syntax* across every locale but **cannot
judge translation quality** — that's what this doc tracks.

Source-of-truth locale: `en` (authoritative English). The 17 target
locales below ship line-for-line drafts flagged with a trailing
`# MT` comment; a human translator's job is to replace those drafts
with polished prose and strip the `# MT` marker.

## Per-locale status

Key counts auto-audited from `grep -c "# MT" locales/<code>/freally.ftl`
as of Phase 43. The MT column is the backlog — flip those to polished
translations and remove the `# MT` markers. `Polished` is MT-flag-free
lines that are not the English brand strings.

| Locale  | Language               | Total keys | MT pending | Polished | Reviewer | RTL |
| ------- | ---------------------- | ---------- | ---------- | -------- | -------- | --- |
| `en`    | English (source)       | 796        | 0          | 796      | —        |     |
| `es`    | Spanish                | 796        | 720        | 76       | —        |     |
| `zh-CN` | Simplified Chinese     | 796        | 720        | 76       | —        |     |
| `hi`    | Hindi                  | 796        | 720        | 76       | —        |     |
| `ar`    | Arabic                 | 796        | 720        | 76       | —        | ✓   |
| `pt-BR` | Portuguese (Brazil)    | 796        | 720        | 76       | —        |     |
| `ru`    | Russian                | 796        | 720        | 76       | —        |     |
| `ja`    | Japanese               | 796        | 720        | 76       | —        |     |
| `de`    | German                 | 796        | 720        | 76       | —        |     |
| `fr`    | French                 | 796        | 720        | 76       | —        |     |
| `ko`    | Korean                 | 796        | 720        | 76       | —        |     |
| `it`    | Italian                | 796        | 720        | 76       | —        |     |
| `tr`    | Turkish                | 796        | 720        | 76       | —        |     |
| `vi`    | Vietnamese             | 796        | 720        | 76       | —        |     |
| `pl`    | Polish                 | 796        | 720        | 76       | —        |     |
| `nl`    | Dutch                  | 796        | 720        | 76       | —        |     |
| `id`    | Indonesian             | 796        | 720        | 76       | —        |     |
| `uk`    | Ukrainian              | 796        | 720        | 76       | —        |     |

**Total backlog:** `17 locales × 704 MT lines = 11 968 strings pending
human review.** Excludes the 75 / locale that are already polished
(Phase 3–4 prose + brand strings that don't change across locales).
Excludes `en`, which is the authoritative source.

## Phase 39 additions (browser-accessible recovery UI)

Eight Settings → Advanced → "Recovery web UI" prose keys, all flagged
`# MT` in the 17 non-English locales:

- `settings-recovery-heading`
- `settings-recovery-enable`
- `settings-recovery-bind-address`
- `settings-recovery-port`
- `settings-recovery-show-url`
- `settings-recovery-rotate-token`
- `settings-recovery-allow-non-loopback`
- `settings-recovery-non-loopback-warning` *(non-loopback bind warning;
  long sentence, prioritise polish so non-English users see the same
  threat language)*

## Phase 40 additions (SMB compression + cloud-VM offload)

Twelve new keys, all flagged `# MT` in the 17 non-English locales:

**SMB compression (6 keys):**

- `smb-compress-badge` *(header pill text — `🗜 SMB compress: { $algo }`;
  the `$algo` variable carries the wire-stable algorithm string from
  `CopyEvent::SmbCompressionActive`. RTL locales should keep the lock
  emoji on the leading edge of the badge)*
- `smb-compress-badge-tooltip` *(hover tooltip on the badge)*
- `smb-compress-toast-saved` *(post-completion toast — pluralisation
  context: `$bytes` is a pre-formatted human-readable string like
  `2.3 MiB`)*
- `smb-compress-algo-unknown` *(localised stand-in for the literal
  `"unknown"` algorithm wire string; only surfaces today since
  Windows does not expose the negotiated algorithm to user mode)*
- `settings-smb-compress-heading` *(Settings → Network → "SMB network
  compression" group heading)*
- `settings-smb-compress-hint` *(prose under the heading explaining
  the negotiation behaviour and that it's free / opt-out)*

**Cloud-VM offload (6 keys):**

- `cloud-offload-heading` *(Remotes-tab modal heading)*
- `cloud-offload-hint` *(prose — long sentence, prioritise polish; the
  user reads this before choosing whether to render a deployment
  template)*
- `cloud-offload-render-button` *(primary CTA — verb)*
- `cloud-offload-copy-clipboard` *(secondary CTA in the rendered-
  template view)*
- `cloud-offload-template-format` *(label above the template-picker
  combo box that lists the four output formats)*
- `cloud-offload-self-destruct-warning` *(prose with `$minutes`
  variable; warning string the user sees before acknowledging)*

Glossary entries that stay literal across locales: `cloud-init`,
`Terraform`, `ARM`, `Deployment Manager`, `IAM`, `XPRESS_LZ77`,
`XPRESS_HUFFMAN`, `LZNT1`, `SMB 3.1.1`, `UNC` — these are spec
identifiers and product names, not prose.

## Phase 44 additions (SSD-aware whole-drive sanitize)

Sixteen new keys, all flagged `# MT` in the 17 non-English
locales. They cover the Settings → Drive sanitize subsection, the
three-confirmation prose ("ALL DATA WILL BE DESTROYED"), and the
localized `ShredErrorKind::ShredMeaningless` / SSD-advisory text:

- `sanitize-heading`, `sanitize-hint` *(panel header + long-form
  hint; the hint mentions "NAND" — keep that literal across
  locales as a hardware term)*
- `sanitize-pick-device`, `sanitize-mode-label` *(form labels)*
- `sanitize-mode-{nvme-format, nvme-sanitize-block,
  nvme-sanitize-crypto, ata-secure-erase, opal-crypto-erase}` *(5
  mode labels; the NVM Express / TCG OPAL / ATA spec names stay
  literal — they're the terms the user will look up)*
- `sanitize-confirm-1`, `sanitize-confirm-2`, `sanitize-confirm-3`
  *(three-confirmation prose; carries `$device` and `$model`
  placeables; the wording "There is no undo" is intentionally
  blunt — preserve the urgency in translation)*
- `sanitize-running` *(progress text; `$device` + `$mode`
  placeables; mentions "milliseconds" and "tens of minutes" —
  keep both time-scales explicit so the user understands the
  range)*
- `sanitize-completed` *(success text; `$device` placeable)*
- `ssd-honest-shred-meaningless` *(localized error for
  ShredErrorKind::ShredMeaningless on CoW filesystems; long
  sentence — prioritise polish so non-EN users see the same
  "Btrfs / ZFS / APFS" framing as EN readers)*
- `ssd-honest-advisory` *(per-file shred SSD advisory — the
  existing `shred-ssd-advisory` from Phase 4 is still live; the
  Phase 44 key adds a stricter "for sensitive data, sanitize the
  whole drive" steer)*

Glossary entries that stay literal across locales: `NVMe`,
`NVMe Sanitize`, `NVMe Format`, `OPAL`, `TCG OPAL`, `ATA`,
`ATA Secure Erase`, `Crypto Erase`, `Block Erase`, `NAND`,
`Self-Encrypting Drive`, `SED`, `Btrfs`, `ZFS`, `APFS`,
`thin-provisioned LVM` — these are spec identifiers + storage-
industry terminology that the user will Google.

## Phase 43 additions (forensic chain-of-custody)

Fourteen new `provenance-*` keys, all flagged `# MT` in the 17 non-
English locales. They cover the Settings → Provenance panel + the
post-job toast + the verify command's two headline result lines:

- `provenance-settings-heading` *(panel header AND tab-button label —
  appears twice in the rendered Settings modal; same string is fine
  because the tab and the panel sit side-by-side)*
- `provenance-settings-hint` *(prose under the heading; long
  sentence — prioritise polish so non-English users see the same
  threat-model framing as English readers)*
- `provenance-settings-enable-default` *(toggle label)*
- `provenance-settings-show-after-job` *(toggle label)*
- `provenance-settings-tsa-url-label` *(URL input label)*
- `provenance-settings-tsa-url-hint` *(hint text under the URL field —
  contains the prose "free TSA timestamp"; the abbreviation `TSA`
  stays literal in every locale)*
- `provenance-settings-keys-heading` *(sub-section header)*
- `provenance-settings-keys-generate` *(button label — verb)*
- `provenance-settings-keys-import` *(button label — verb)*
- `provenance-settings-keys-export` *(button label — verb)*
- `provenance-job-completed-title` *(post-job toast title)*
- `provenance-job-completed-body` *(toast body with `$count` + `$path`
  placeables; the `→` glyph is intentional, do not replace with
  ASCII)*
- `provenance-verify-clean` *(verify command's success line — has
  `$count` and `$sig` placeables. `$sig` resolves to one of
  `VALID`, `INVALID`, `ABSENT` — those four words ship verbatim in
  every locale because the CLI inlines them into the message)*
- `provenance-verify-tampered` *(verify command's failure line — has
  `$tampered` + `$missing` placeables)*

Glossary entries that stay literal across locales: `BLAKE3`,
`ed25519`, `RFC 3161`, `TSA`, `merkle root`, `CBOR` — these are
spec identifiers + crypto primitives the user encounters identically
in every locale.

## Release-gate contract

- **v1.0 public launch** (`Freally File Manager`) requires **every** MT-
  flagged line in the 17 non-English locales to be reviewed and the
  `# MT` marker stripped. That's the hard gate — a locale's column
  in the table above must read `MT pending: 0` before the locale
  ships in a stable release.
- **v1.0 beta / RC builds** may ship with MT drafts as-is; the
  in-app locale picker prefixes non-reviewed locales with a draft
  indicator in a future phase.
- **A locale that regresses below parity** (a new key added without
  a `# MT`-flagged draft landing in every other locale the same
  phase) fails `xtask i18n-lint` and blocks the commit, so MT
  drafts stay synchronised with `en` by construction.

## Glossary — stay-literal terms

The following terms stay in English (or their canonical spec
spelling) across **every** locale — they are command names, proper
nouns, or spec identifiers:

- **Product brand.** `Freally File Manager`, `Freally File Manager`. Only the
  surrounding prose changes per locale.
- **Security / crypto primitives.** `ATA SECURE ERASE`, `NVMe
  Format`, `Secure Erase`, `BLAKE3`, `SHA-256`, `SHA-512`,
  `xxHash3`, `CRC32`, `MD5`, `age`, `X25519`, `ChaCha20-Poly1305`,
  `scrypt`, `ed25519`, `zstd`, `FastCDC`.
- **SIEM format names.** `CEF`, `LEEF`, `Syslog`, `JSON`, `RFC 5424`.
- **Filesystem primitives.** `chattr +a`, `chflags uappnd`, `FUSE`,
  `WinFsp`, `VSS`, `APFS`, `ZFS`, `Btrfs`, `ReFS`, `NTFS`, `ext4`,
  `xfs`, `exFAT`, `FAT32`.
- **Cloud / network protocol names.** `S3`, `GCS`, `Azure Blob`,
  `R2`, `B2`, `OneDrive`, `Google Drive`, `Dropbox`, `WebDAV`,
  `SFTP`, `FTP`, `OAuth`, `PKCE`, `HMAC`, `SHA-1`.
- **Schedule grammar tokens.** `HH:MM`, `512k`, `10M`, `off`,
  `unlimited` — these are the parser's accepted literal tokens, not
  prose.
- **File-extension lists.** `**/*.txt`, `**/node_modules`,
  `.jpg`, `.mp4`, `.zip`, etc. — glob syntax and extension
  literals.

## Placeables — must be preserved

Fluent values often embed `{ $name }` placeables. Translators must
preserve the exact placeable text (same name, same braces, same
spacing) or `xtask i18n-lint` fails at commit time. Known
placeables:

- `{ $path }` — file path; on `snapshot-prompt-body`,
  `mount-status-mounted`, `settings-mount-on-launch-path` toasts,
  `mount-toast-mounted`.
- `{ $count }` — count of items; on `toast-history-cleared`,
  `resume-prompt-body`.
- `{ $offset }` — byte position; on `resume-aborted-hash-mismatch`.
- `{ $reason }` — free-text reason; on `mount-toast-failed`,
  `shape-error-schedule-invalid`.
- `{ $kind }` / `{ $volume }` — snapshot metadata; on
  `snapshot-source-active`.
- `{ $message }` — parser error; on `shape-error-schedule-invalid`.

## Process for new strings (applies to every phase ≥ 11a)

1. Add the new key to `locales/en/freally.ftl` with the final
   polished English prose. This is the translator brief.
2. Copy the key verbatim into all 17 other locale files with a
   trailing `  # MT` marker. Example:
   ```
   settings-audit-heading = Audit log  # MT
   ```
3. Record the key list + per-phase context in the *Per-phase key
   inventory* section below (one entry per phase). Translators work
   phase-by-phase from that inventory.
4. Re-run `cargo run -p xtask -- i18n-lint` and confirm it exits 0.
   The lint enforces key parity, Fluent syntax, and literal-key
   coverage — a missing / stray key blocks the commit.
5. If the key introduces a new `{ $var }` placeable, make sure every
   non-English value preserves it (the Phase 11c substitute smoke
   test fails otherwise).

## Process for reviewing MT drafts → polished translations

For each locale and each `# MT`-flagged line:

1. Open `locales/<code>/freally.ftl` and find a `# MT`-tagged
   line.
2. Cross-reference the matching key in `locales/en/freally.ftl` to
   get the authoritative English source.
3. Translate into the target locale's polished prose. Preserve every
   `{ $placeable }` exactly; preserve glossary terms (see above) as
   literals.
4. **Remove the trailing `# MT` comment** on the completed line.
5. Bump the `Polished` column for the locale in the table above by
   the count of lines you un-flagged.
6. Submit a PR titled `i18n(<locale>): polish Phase <NN> keys` with
   the reviewer's name in the `Reviewer` column of the table. The
   phase's smoke test (`phase_11c_substitute.rs`) should still
   pass — a polished translation that breaks placeables fails
   there.

## Per-phase key inventory (translator brief)

### Phase 0 — brand

- `app-name` (1 key). `Freally File Manager`. Do **not** translate the
  brand; only the trailing version number updates when the project
  version bumps.

### Phase 4 — secure-delete advisory

- `shred-ssd-advisory` (1 key). Multi-sentence prose warning about
  SSD flash memory. Glossary: `ATA SECURE ERASE`, `NVMe Format`,
  `Secure Erase` stay literal.

### Phase 5 — GUI shell (57 keys)

- Global + per-job state labels (`state-*`), pause / resume / cancel
  action captions (`action-*`), context-menu entries (`menu-*`),
  footer counters (`footer-*`), empty-state copy (`empty-*`), the
  details drawer (`details-*`), the drop-staging modal
  (`drop-dialog-*`), ETA fallbacks (`eta-calculating` / `eta-unknown`),
  and three toasts (`toast-job-done`, `toast-copy-queued`,
  `toast-move-queued`).

### Phase 8 — error + collision UX (~50 keys)

- Error modal, collision modal, error-kind labels, error-log drawer.
  Keys: `error-modal-*`, `collision-modal-*`, `err-*`,
  `error-log-*`.

### Phases 9 / 10 — history + lifetime totals (~30 keys)

- History drawer + lifetime-totals drawer. Keys: `history-*`,
  `totals-*`.

### Phase 11a — shell polish (20 keys)

- `header-language-*`, `kind-*`, `status-*`, `history-search-placeholder`,
  `toast-history-purged`, `err-*` command-layer validation errors,
  `duration-*` unit-word set, `rate-unit-per-second`.

### Phase 11b — settings title + tabs (5 keys)

- `settings-title`, `settings-tab-general`, `settings-tab-appearance`,
  `settings-section-language`, `settings-phase-12-hint`.

### Phase 12 — Settings modal (67 keys)

- Five new tab labels, theme section + three theme options, three
  general toggles, eight Transfer controls + three reflink preferences,
  three Shell controls + intercept hint, Secure-delete method + six
  options + confirm-twice, Advanced log level + four error-policy
  options + history retention + database-path, reset-all + confirm,
  Profiles hint + placeholder + five buttons + empty state + import
  prompt, five profile toasts. Enum wire values (`"auto"`, `"prefer"`,
  `"dod-3-pass"`, …) stay untranslated — only display labels go
  through Fluent.

### Phase 14a — Filters tab (19 keys)

- `settings-tab-filters`, `settings-filters-*` set covering include /
  exclude globs, size range, date range, attribute toggles. Glob
  placeholders (`**/*.txt`, `**/node_modules`) stay literal — they're
  syntax examples, not prose.

### Phase 19b — snapshot / locked-file (12 keys)

- `settings-on-locked-*` set, `snapshot-prompt-*` set,
  `snapshot-source-active`, `snapshot-create-failed`,
  `snapshot-vss-needs-elevation`, `snapshot-cleanup-failed`.
  Placeables: `{ $path }` on `snapshot-prompt-body`; `{ $kind }`,
  `{ $volume }` on `snapshot-source-active`.

### Phase 20 — resume modal (9 keys)

- `resume-prompt-*` set, `resume-discard-one` / `-all`,
  `resume-aborted-hash-mismatch`, `settings-auto-resume` +
  `-hint`. Placeables: `{ $count }` on `resume-prompt-body`;
  `{ $offset }` on `resume-aborted-hash-mismatch`.

### Phase 21 — Network tab + bandwidth shape (24 keys)

- `settings-tab-network`, `settings-network-*` set (mode + options,
  fixed cap, schedule + hint, auto-throttle rows + actions),
  `shape-badge-*` set, `shape-error-schedule-invalid`. Schedule
  grammar tokens (`HH:MM,rate`, `512k`, `10M`, `off`, `unlimited`)
  stay literal. Placeables: `{ $message }` on
  `shape-error-schedule-invalid`.

### Phase 29 — drag-and-drop polish (14 keys)

- `settings-dnd-*` set, `dropzone-*` set covering the DropTarget +
  DestinationPicker Svelte components.

### Phase 33 — mount-as-filesystem (12 keys)

- `mount-heading`, `mount-action-mount` / `-unmount`,
  `mount-status-mounted`, `mount-error-*` set (4 error kinds),
  `mount-picker-title`, `mount-toast-*` set (3 toasts), plus
  `settings-mount-*` set (5 settings labels). Placeables: `{ $path }`
  on `mount-status-mounted` and `mount-toast-mounted`;
  `{ $reason }` on `mount-toast-failed`.

### Phase 34 — audit log + WORM (19 keys)

- `settings-audit-*` set covering enable toggle, format picker,
  five format-specific labels (`json-lines`, `csv`, `syslog`,
  `cef`, `leef`), file path + placeholder, max size, WORM toggle +
  hint, test-write + verify-chain buttons. Plus three toasts
  (`toast-audit-test-write-ok`, `toast-audit-verify-ok`,
  `toast-audit-verify-failed`). Glossary literals: `CEF`, `LEEF`,
  `Syslog`, `JSON`, `chattr +a`, `chflags uappnd`.

### Phase 35 — encryption + compression (24 keys)

- `settings-crypt-*` set covering encryption mode picker (`-off`,
  `-passphrase`, `-recipients`), encryption hint, recipients-file
  path + placeholder, compression mode picker (`-off`, `-always`,
  `-smart`), compression hint, zstd level + level hint.
- `compress-footer-savings` (with `{ $original }` / `{ $compressed }`
  / `{ $percent }` placeables) and `compress-savings-toast`
  (with `{ $percent }` / `{ $bytes }`).
- `crypt-toast-recipients-loaded` (with `{ $count }`),
  `crypt-toast-recipients-error` (with `{ $reason }`),
  `crypt-toast-passphrase-required`, `crypt-toast-passphrase-set`,
  `crypt-footer-encrypted-badge`, `crypt-footer-compressed-badge`.
- Glossary literals: `age`, `zstd`, `age1…`, `ssh-`, `X25519`,
  `passphrase`, `recipients`, `jpg`, `mp4`, `zip`, `7z`. These stay
  literal across every locale — they're spec / format names or
  file-extension examples, not prose.

### Roadmap 17.5t — the forensic tab, wired (7 keys, 2026-11-18)

- `provenance-job-completed-unsigned-body` (with `{ $count }` /
  `{ $path }`), `provenance-stamp-failed` (with `{ $reason }`, the
  TSA's own error, left in English).
- `provenance-settings-keys-none`, `-replace-confirm`, `-made`,
  `-imported`, `-exported`.
- Retired: `provenance-action-staged` (the placeholder's "staged" toast).
- Glossary literals: `RFC 3161`, `TSA`, `ed25519`, `PEM`, `BLAKE3`.

## RTL

- `ar` (Arabic) ships with `dir="rtl"` applied to `<html>` via
  `applyHtmlAttributes` in `apps/freally-ui/src/lib/i18n.ts`.
  Confirmed by the Phase 11a smoke test.
- Per-locale visual-regression pixelmatch (screenshot diffs across
  all 18 locales at 1920×1080 + 1280×720) is deferred to the v1.0
  release polish.

## Lint enforcement recap

`cargo run -p xtask -- i18n-lint` runs in CI on every push and
enforces:

1. **Key parity.** Every key in `en/freally.ftl` exists in all 17
   other locale files; no locale carries extra keys.
2. **Fluent syntax.** Every `.ftl` file parses cleanly with no
   duplicate-key collisions.
3. **Literal-key coverage.** Every `t("...")` / `t!("...")` /
   `$t("...")` / `localized_key: "..."` reference found in `.svelte`
   / `.ts` / `.rs` source resolves to a key defined in `en`.
4. **Dynamic-prefix coverage.** Whitelisted dynamic prefixes
   (`state-`, `kind-`, `status-`, `err-`, …) must have at least one
   matching key in `en` — kills dead prefix references.

The lint does **not** enforce translation quality or the absence of
`# MT` markers. That's this doc's job.
