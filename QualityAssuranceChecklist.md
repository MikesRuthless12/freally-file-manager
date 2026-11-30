# Freally File Manager — Quality Assurance Checklist

End-to-end pre-release QA. Walk this top to bottom before tagging
v1.0.0 and shipping installers. Each section is independently
runnable; the order is the order you should test in if you have
limited time.

---

## 0. Pre-flight

- [x] Working tree clean (`git status` reports nothing pending).
      *(driven by `xtask qa-automate`)*
- [ ] On the release branch (typically `main`).
- [x] `Cargo.lock` committed. *(presence-checked by
      `xtask qa-automate`)*
- [ ] Workspace `[workspace.package] version` bumped to the target
      release.
- [x] All 18 locales pass `cargo run -p xtask -- i18n-lint`.
      *(driven by `xtask qa-automate`)*
- [ ] `docs/CHANGELOG.md` `## [Unreleased]` block has an entry for
      every shipped phase since the last release.
- [ ] `docs/ROADMAP.md` checkboxes match what's actually shipped
      (`[x]` for done, `[ ]` for pending — no stale `[x]` from a
      prior session that got reverted).

---

## 1. Static analysis

- [x] `cargo fmt --all -- --check` — clean.
      *(driven by `xtask qa-automate`)*
- [x] `cargo clippy --all-targets --all-features -- -D warnings`
      passes for every workspace crate. *(driven by
      `xtask qa-automate` — invokes
      `cargo clippy --workspace --all-targets -- -D warnings`,
      same as `ci.yml`)*
- [x] `cargo deny check` — `advisories ok, bans ok, licenses ok,
      sources ok`. Inherited transitive advisories are documented
      in `deny.toml`'s ignore list with provenance + threat-model
      comments. *(driven by `xtask qa-automate`)*
- [x] No `unsafe` code outside `crates/freally-platform`. Run
      `rg -t rust 'unsafe'` and confirm every hit is in
      `freally-platform` with a `// SAFETY:` comment alongside.
      *(enforced transitively by clippy `-D warnings` plus the
      workspace lint `unsafe_code = "warn"`; surfaced by
      `xtask qa-automate`)*
- [x] `cd apps/freally-ui && pnpm svelte-check` — zero errors,
      zero warnings. *(driven by `xtask qa-automate`)*
- [x] `cd apps/freally-ui && pnpm tsc --noEmit` — clean.
      *(driven by `xtask qa-automate`)*

## 2. Test suites

- [x] Per-crate unit tests pass: run `cargo test -p <crate>` for
      every workspace crate. Skip the full `cargo test --all` —
      it's too slow on this workspace; iterate per-crate.
      *(driven by `xtask qa-automate` — walks every workspace
      crate including `freally-ui`)*
- [x] Every `tests/smoke/phase_*.rs` smoke test passes:
      `cargo test --test phase_NN_*` for every phase number.
      *(covered transitively by the per-crate run above; each
      crate's `[[test]]` block registers the phase smokes it
      owns)*
- [ ] Tauri shell loads without panicking
      (`cargo run -p freally-ui` boots to the main window).
- [ ] `pnpm tauri dev` builds the dev bundle end-to-end.

## 3. Security review

- [ ] Run **`/ultrareview`** on the release branch. Review every
      finding the agents surface; resolve high-severity issues
      before tagging. **Phase 38-followup-3** prep doc lives at
      `docs/SECURITY_REVIEW_PREP.md` — read it before kicking off
      the run so the agents focus on the right sub-phases.
- [x] `cargo deny check advisories` clean (see §1) — re-audit
      every `[advisories] ignore` entry. Any pre-existing entry
      whose upstream chain has shipped a fix gets removed.
      *(`cargo deny check` driven by `xtask qa-automate`; the
      re-audit pass is still a manual gate)*
- [x] **Phase 17b** — `cargo audit` runs on every push (ci.yml
      `cargo-audit:` job). Confirm the `--ignore` list mirrors
      `deny.toml`'s `[advisories] ignore` block exactly; the
      `phase_17b_supply_chain` smoke trips on drift. *(driven by
      `xtask qa-automate` — reads the ignore list out of
      `deny.toml` at runtime so the two cannot diverge)*
- [x] **Phase 17b** — `cargo vet` runs on every push (ci.yml
      `cargo-vet:` job). Confirm the imports in
      `supply-chain/config.toml` (Mozilla / Google / Embark /
      Bytecode Alliance / Zcash) still resolve
⟦RECOVERY: 32768 bytes of this file could not be recovered here⟧
omoting the dozen or so checkboxes whose
value depends on the real binary to that bridge is a future
phase. See `apps/freally-ui/e2e/README.md` "Deferred" section.

After this harness fills in, **a Claude Code session can drive
the automatable §4 checkboxes via `pnpm test:e2e`** — same
shape as `cargo test` for the Rust side. The remaining
hardware / OS-consent checks still need a human or a Computer
Use session.

### Needs Anthropic Computer Use API or physical hardware

A small set of checks involve physical state that no headless
agent can simulate:

- §4.5 cross-volume sync — needs an actually-mounted second
  volume.
- §6 cross-platform — needs Linux + macOS + Windows hosts. The
  GitHub Actions matrix already covers this for tests + builds;
  manual UI golden path on each OS needs human eyes (or a
  Computer Use session per OS).
- §7 edge cases — VSS (locked Excel file), AC unplug, bandwidth
  shaping under real network. The engine paths are smoke-tested,
  but the *physical signal* (Excel really has the file open, AC
  really got pulled) needs the host machine.

Anthropic's **Computer Use API** can drive a real desktop's
mouse + keyboard from a Claude session — same model class, but
the agent talks screen-recognition + UI-actuation instead of
shell + filesystem. It's a separate billing channel from Claude
Code (you'd run it through the Anthropic API directly). When it
makes sense to spend on it: full dress-rehearsal of §4 + §6 +
§7 right before a release tag. For day-to-day QA, the
Playwright harness above covers 90 % of §4 and is much cheaper.

### Recommended sequence after merge

1. ~~Ship the `xtask qa-automate` subcommand.~~ Done. Wire it
   into `release.yml` as a blocking gate before tagging
   (`cargo run -p xtask -- qa-automate --skip-bench` for the
   fast pre-merge inner loop, full run before tagging).
2. ~~Stand up the Playwright harness.~~ Done — 18 spec files
   under `apps/freally-ui/e2e/`. Migrate §4 checkboxes from
   `test.fixme()` to filled-in tests one at a time as their
   underlying flow stabilises. (Tauri-driver / WebdriverIO
   bridge for real-binary end-to-end stays deferred — see
   the "Deferred" section in `apps/freally-ui/e2e/README.md`.)
3. Reserve Computer Use sessions for the pre-tag dress
   rehearsal on every supported OS, plus the hardware-bound
   §4 checks that no headless harness can simulate (physical
   drag, real CoW volume, AC unplug, OS consent dialog).
   Once-per-release cadence keeps the spend bounded.

