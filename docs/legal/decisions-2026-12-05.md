# Patent decisions of 2026-12-05 — the record

**Freally File Manager.** Kept as the record of what was found, what the owner decided, why, and what was changed, in case it is ever asked for. Written the night the decisions were made (2026-12-05, from about 20:00 to 21:00 US Central time) by Claude, the AI coding assistant working at the owner's direction. Claude is not a lawyer: each reading below is a reading of a patent's published claims against this program's code, not a legal opinion.

## Why the check was run

The owner's standing rule for every Freally project is *Nothing of anyone else's*: no feature may practise a patent in force (granted, or a pending application), use anyone's copyright, or use anyone's trademark. Patents whose owners license them royalty-free, irrevocably, to every implementer are allowed. On 2026-12-05 the owner asked for a check of the whole codebase, every branch and the plan before anything else was built. His words: *"ensure you check all patents/copyrights/trademarks before you even start the first task on the task list"*; *"start checking the patents/etc. before you start any coding/tasks on the task list altogether"*; *"once i okay everything and make my choices, then that goes in the roadmap as my choice and the build-prompts guides if they need to change whatsoever and in the changelog, to ensure nothing is ever infringed upon"*.

## How it was checked

1. Each technique the code uses, and each the plan will add, was listed from the code.
2. Candidate patents were found by web search; each candidate's own Google Patents page was read for its status line, its legal events (grants, maintenance fees, allowances) and its independent claims.
3. Each independent claim was compared, element by element, with the code. A claim "reads" when every element is present, word for word or by an equivalent.
4. The findings went to the owner with a recommendation, and nothing was changed until he chose.

The full searches, with every patent considered and why it does or doesn't read: [`patent-search-2026-12-05-copy-engine.md`](patent-search-2026-12-05-copy-engine.md), [`patent-search-2026-12-05-backup-sync.md`](patent-search-2026-12-05-backup-sync.md), [`patent-search-2026-12-05-crypto-network.md`](patent-search-2026-12-05-crypto-network.md). The register is [`../legal-review.md`](../legal-review.md).

## The decisions, each as theirs, then ours

The owner's rule of the same night (*"the original patent/copyright/trademarked "name/code/company/dates starting and ending for the claim" and my workaround after it on a separate paragraph/line telling my current app name, brand name, etc. the same and what i used, the code behind it"*): each item gives **theirs** first, then **ours** on its own lines. Dates marked *(est.)* are estimates; the rest are read from the patent's own page on 2026-12-05.

### 1. The crash and reboot resume journal — "Design around now"

**Theirs.** Patent application. *Resumable copy operation*, **US 2022/0365906 A1** (application 17/518,487). Owner: **Apple Inc.** Priority 2021-05-17 (provisional 63/189,664); filed 2021-11-03; published 2022-11-17; two final rejections (2024-02-21, 2025-02-04), an appeal (2025-07); allowed 2026-07-16, notice of allowance mailed 2026-07-17; not yet issued on 2026-12-05. End of the claim: about 2041-11-03 *(est., 20 years from filing, before any adjustment)*. The claims that came near (published 1 and 11): resuming an interrupted copy from metadata **stored on the destination's storage device, linked to the destination location**, recording the source and the files copied.

**Ours.** App: **Freally File Manager**, brand **Freally**.
- *Does now:* a copy or move keeps a resume journal (a redb file, `freally-journal.redb`, in the app's own data folder) and resumes mid-file after a crash, **except** when the copy's destination is on the same drive as that journal: then it keeps no journal at all. Such a copy, cut short, shows in History as *Interrupted* at the next start, and re-running it skips the files already identical and copies the rest.
- *Uses:* its own code; the OS's volume identity (Windows' volume serial number, a Unix device number); its own collision rule *skip identical, else overwrite* (a size check, then a full byte-by-byte comparison).
- *The code:* `apps/freally-ui/src-tauri/src/runner.rs` (`journal_allowed`, `journal_allowed_for`, `journal_file`, `volume_of`, and the journal's start in `run_job`); `crates/freally-history/src/handle.rs` (`mark_running_interrupted`, run once as History opens in `apps/freally-ui/src-tauri/src/lib.rs`); `apps/freally-ui/src-tauri/src/commands.rs` (`rerun_collision`); the *Interrupted* label in History (`HistoryCard.svelte`, `HistoryDrawer.svelte`, 18 languages). Tests: `a_copy_onto_the_journals_drive_keeps_no_journal`, `a_job_left_running_is_marked_interrupted_and_a_finished_one_is_not`, `an_interrupted_job_reruns_skipping_identical_files`.
- *How it is different:* for a copy onto the journal's drive, nothing about the copy's progress is stored on the destination's storage device, and finishing it compares the files themselves instead of resuming from stored progress. For a copy to another drive, the journal sits on a device other than the destination's, which the claims require. History's own record of the job (its source and destination, for the History list) stays in the app's data folder, as every copy's does.
- *His decision:* *"Design around now"* (2026-12-05, about 20:30 US Central). The allowed claims are to be re-read when the patent issues.
- *Other ways he was offered:* keep crash-resume as it was and re-read the allowed claims when the patent issues (free; the flag stays open and nothing is released meanwhile); remove crash-resume for every copy (free; resume is lost everywhere); *for later, if money allows:* a licence from Apple Inc. (none offered publicly; to negotiate).
- *Proven and tested* (his rule of the same night, *Every workaround 100% free and battle-tested*): finishing a cut-short copy by running it again and skipping the files already identical at the destination is how rsync and Robocopy have long worked, in the open. Tested here by `a_copy_onto_the_journals_drive_keeps_no_journal`, `a_job_left_running_is_marked_interrupted_and_a_finished_one_is_not`, `rerun_tests`, and end to end by the app leg's `@relaunch.resume` on the release build (rewritten for it, `3e2f7a2`; its first run waits for the closeout's leg).

### 2. Three-tree sync — "Keep it off by default"

**Theirs.** Patents, one family. **US 10,324,903 B2**, **US 10,949,445 B2**, **US 10,776,386 B2**, **US 11,423,048 B2** (and the narrower US 10,877,993, 12,169,505, 11,080,297, 10,922,333, 11,500,899, 10,733,205). Owner: **Dropbox, Inc.** Filed 2017–2018 *(priority late 2017, est.)*; in force; ends: 2038-01-11, 2038-08-15 (adjusted), 2038-07-04 (adjusted), 2038-01-20 (adjusted). The claims that came near: a client sync engine keeping a **remote tree** (the server state of a **user account on a content management system**), a local tree and a sync tree, and deciding from comparing them.

**Ours.** App: **Freally File Manager**, brand **Freally**.
- *Does now:* two-way folder sync with per-file version vectors (the default); an optional three-tree mode (`tri_tree`, off by default) that compares two folders read through the file system.
- *Uses:* its own code (`crates/freally-sync`: `engine.rs`, `tri_tree.rs`); the setting `sync.tri_tree` (`crates/freally-settings`).
- *How it is different:* there is no content-management system, no user account and no server state: both sides are folders on disk. The planned peer-to-peer phase (Phase 52) is to be built only as equal peers with no accounts or server role, per-file version vectors (whose patents, US 6,317,754 and US 8,635,209, have expired) and a local journal, and with none of the family's narrower steps.
- *His decision:* *"Keep it off by default"* (2026-12-05).
- *Other ways he was offered:* take the option out of Settings entirely until Phase 52's redesign (free; the code stays); *for later, if money allows:* a licence from Dropbox, Inc. (none offered publicly; to negotiate).

### 3. S3 — "S3 server open on this PC only; hold S3 backends"

**Theirs.** Patents, one family. **US 11,356,457 B2**, *Parameter based key derivation*. Owner: **Amazon Technologies, Inc.** Priority 2011-09-29; filed 2020-06-03 (application 16/892,197); granted 2022-05-17; 4th-year maintenance fee paid 2025-12-08; ends 2032-03-28 (adjusted). With it: **US 10,721,238 B2** (priority 2011-09-29; ends about 2032 *(est.)*) and **US 11,146,541 B2** (priority 2012-03-27). No royalty-free licence offered. The claims that came near: AWS Signature Version 4: a signing key derived from a shared secret through a **date key, a region key and a service key**; a signature over a **canonicalized message**; claim 1, the service **checking** the client's signature against its own; claim 7, the client **signing and sending**.

**Ours.** App: **Freally File Manager**, brand **Freally**.
- *Does now:* the S3-compatible server serves only programs on this computer (a loopback address) and only with no password; it derives no key and checks no signature; a client's `Authorization` header and chunk signatures are read past. The Amazon S3, Cloudflare R2 and Backblaze B2 backends are listed in Settings, marked *Not available*, and never build a connection or sign a request.
- *Uses:* its own S3 path-style server (axum); OpenDAL **without** its `services-s3` driver; `deny.toml` bans `reqsign-aws-v4` and `aws-sigv4`.
- *The code:* `crates/freally-server/src/s3.rs` (`authorize`; the signature code removed), `crates/freally-server/src/lib.rs` (`s3_refusal`, called by `serve`); `crates/freally-cloud/Cargo.toml`, `crates/freally-cloud/src/backend.rs` (`BackendKind::is_held`, `make_operator`); `apps/freally-ui/src/lib/components/RemotesTab.svelte`; `deny.toml`. Tests: `only_an_open_s3_server_is_served`, `a_chunk_signature_is_read_past_never_checked`, `s3_mixed_or_bearer_configs_are_rejected` (a password, a token, or an address off loopback refused), `make_operator_holds_every_s3_class_backend`, `is_enabled_matches_phase_32f_scope`.
- *How it is different:* nothing in the shipped program derives a date, region or service key, signs a canonicalized message, or checks a signature: none of the claimed steps is performed.
- *His decision:* *"S3 server open on this PC only; hold S3 backends"* (2026-12-05, about 20:35 US Central).
- *Other ways he was offered:* take the S3 server out entirely and hold the backends (free; WebDAV and HTTP still serve with a password); hold everything S3 without removing code (free; decided later); *for later, if money allows:* a licence from Amazon Technologies, Inc. (none offered publicly; to negotiate).
- *Proven and tested:* unsigned S3 requests are a documented, open way of using S3: the AWS command line's `--no-sign-request` and anonymous access to public buckets; local S3 servers for development serve without checking signatures. Free for him and every user. Tested here by the server's unit tests (`only_an_open_s3_server_is_served`, `a_request_from_a_web_page_is_refused`, `a_request_addressed_to_another_name_is_refused`, `this_computers_own_programs_are_served`) and `phase_48_server` over real HTTP; a real client (the AWS command line, rclone) against the release build's server is the roadmap's task until the app leg drives one.

### 4. Google Cloud Storage — "Hold GCS too"

**Theirs.** The same patent: **US 11,356,457 B2**, Amazon Technologies, Inc. (dates as in item 3), through a library: OpenDAL's `services-gcs` uses `reqsign-google` 3.2.0 (Apache-2.0), which depends on `reqsign-aws-v4` 3.3.1, the SigV4 signer, for one credential type: a Google *external account* whose source is an AWS identity. The claim that came near: claim 7, instructions stored on a medium that sign a request.

**Ours.** App: **Freally File Manager**, brand **Freally**.
- *Does now:* the Google Cloud Storage backend is listed in Settings, marked *Not available*, and builds nothing; its driver is not compiled, so no SigV4 code ships inside the program.
- *Uses:* OpenDAL **without** `services-gcs`.
- *The code:* `crates/freally-cloud/Cargo.toml`; `crates/freally-cloud/src/backend.rs` (`BackendKind::is_held`, `make_operator`'s `Gcs` arm); `RemotesTab.svelte`. Check: `cargo tree -i reqsign-aws-v4` finds nothing; `cargo deny` bans it.
- *How it is different:* the program contains no signing instructions at all; Google Drive, OneDrive, Dropbox, Azure Blob, WebDAV, FTP, SFTP and local folders remain, none of which signs this way.
- *His decision:* *"Hold GCS too"* (2026-12-05, about 20:40 US Central), and his word that it be kept as a task with its reason, *"in case i ever get a subpoena or something"*.
- *Other ways he was offered:* keep Google Cloud Storage working with ordinary keys and refuse the AWS-based credential type (free; the signer's code would still ship inside the program, unused); *for later, if money allows:* the same licence from Amazon as in item 3.

### 5. The phone companion's pairing — "Direct only, no relay"

**Theirs.** Patent. *Authentication and pairing of devices using a machine readable code*, **US 9,265,079 B2**. Owner: **Microsoft Technology Licensing, LLC**. Priority 2014-03-13; in force (fees paid); ends 2034-07-03 (anticipated). The claim that came near (claim 1): a mobile device reads a code from another device, takes a session id from it, sends it to a remote system, and is paired for communication **over a channel through that remote system**.

**Ours.** App: **Freally File Manager** and its phone companion (the web app at `docs/mobile/`), brand **Freally**.
- *Does now:* the phone reads the desktop's QR code (its PeerJS id), the two meet through PeerJS's free public broker, and their traffic runs **directly** between them over WebRTC; both sides are given a public STUN server only, never a TURN relay, so nothing they say passes through a server. A network that blocks a direct connection fails to connect and says so.
- *Uses:* PeerJS (MIT) and WebRTC; Google's public STUN server (no account).
- *The code:* `apps/freally-ui/src/lib/mobile-transport.ts` (`DIRECT_ONLY_ICE`, `peerOptions`); `apps/freally-mobile/src/peer.ts` (the phone's peer options); the phone app rebuilt into `docs/mobile/`. Tests: `pairing-direct-only.test.ts`, `mobile-peer-link.test.ts` (*asks for STUN only, never a relay*).
- *How it is different:* the communication channel never runs through a remote system; the broker only exchanges the two sides' connection offers.
- *His decision:* *"Direct only, no relay"* (2026-12-05, about 20:35 US Central).
- *Other ways he was offered:* pairing only on the same network, with no broker at all (free; fully outside the claim, no pairing across networks); hold the phone companion until later (free); *for later, if money allows:* a licence from Microsoft (none offered publicly; to negotiate).
- *Proven and tested:* a WebRTC data channel set up through STUN alone, with no relay, is ICE's ordinary path (RFC 8445), used openly by browsers and WebRTC apps; Google's public STUN server needs no account, free for him and every user, and its terms are Google's to change (the fallback that depends on no one: pairing on the same network). Tested here by `pairing-direct-only.test.ts` and `mobile-peer-link.test.ts`; end to end, a real phone against the public PeerJS broker, is a *needs you* Live-To-Do row.

### 6. Another product's name in the product's descriptions (trademark) — fixed

**Theirs.** Trademark (name). **TeraCopy**, a file-copy program by **Code Sector Inc.**; its registration was not looked up; treated as a mark in use.

**Ours.** App: **Freally File Manager**, brand **Freally**.
- *Did:* the README's first line, the installer's description and the Flatpak, Chocolatey and winget descriptions said it *"matches every TeraCopy feature"*; eighteen translator comments called parts of the app *"TeraCopy-style"*.
- *Does now:* each description speaks of the app in its own words; the comments are plain. TeraCopy is named only where the app works with it (it finds other copy handlers by name and asks before removing them) and in dated, measured speed tables: factual mentions.
- *The code:* commit `9695417` (`README.md`, `apps/freally-ui/src-tauri/tauri.conf.json`, `packaging/`, `locales/*/freally.ftl`).

### 7. A real person's name (likeness and name) — fixed at the tip, history waits for his word

**Theirs.** A real music producer's stage name, used to describe the retired intro's beat as a *"…-type beat"*.

**Ours.** App: **Freally File Manager**, brand **Freally**.
- *Does now:* no file at the tip names him (`docs/ROADMAP.md` fixed in `9695417`). Four commit messages (`c89207c`, `67606b7`, `3cc51ef`, `5e37cc6`) and old revisions of four files still do; they are to be rewritten at the history rewrite before the repository goes public, on his word.

### 8. Others' published test values and fonts (copyright) — credited

**Theirs.** RFC 1321's MD5 test suite (1992); NIST FIPS 180-2's SHA examples (a US government work); the BLAKE3 team's test vectors (CC0-1.0 / Apache-2.0); xxHash's reference outputs (BSD-2-Clause); RFC 7636's PKCE example (IETF, 2015); the fonts Inter (The Inter Project Authors, 2016, SIL OFL 1.1) and JetBrains Mono (The JetBrains Mono Project Authors, 2020, SIL OFL 1.1).

**Ours.** App: **Freally File Manager**, brand **Freally**.
- *Does now:* the tests compare its results with those values as facts; nothing of their texts or code is copied; each is credited in `THIRD-PARTY-NOTICES.md` (written by `scripts/third-party-notices.mjs`, held by its tests and a gate), commit `9695417`. The AWS Signature V4 example values went out with the signature tests (item 3).

### 9. The old intro's sounds (copyright, a sample maker's licence) — in history, waits for his word

**Theirs.** Purchased sample packs and a purchased loop, whose licences allow them in his music, not inside software.

**Ours.** App: **Freally File Manager**, brand **Freally**.
- *Does now:* the intro is the fleet's silent scanner over the app's own logo; the sample-made `intro.wav` and `music.json` left the tip on 2026-11-30 (`73a51f8`). They remain in commits of 2026-11-17 to 2026-11-30 and are to be removed from the history at its rewrite, on his word.

### 10. The owner's guided pass (patents, WalkMe Ltd.) — cleared, nothing to change

**Theirs.**
- **US 12,136,422 B2**, *Automatically executing operations sequences with clickable elements*. Owner: WalkMe Ltd. Priority 2015-09-22; filed 2022-10-09; granted 2024-11-05; anticipated expiration 2035-09-22 (its Google Patents page). Active on 2026-12-05. The claim that came near: replaying a sequence of operations recorded while a user performed it.
- **US 12,405,809 B2**, *GUI element acquisition using a plurality of alternative representations of the GUI element*. Owner: WalkMe Ltd. Priority 2019-04-30; filed 2021-10-28; granted 2025-09-02; adjusted expiration 2040-04-20 (its Google Patents page). Active on 2026-12-05. The claim that came near: finding an interface element by several alternative representations that must all identify the same single element.

Both were found and read by Freally Sourcerer's check the same night (its record 5, with the dates its own pages give); File Manager's pass was checked against them here.

**Ours.** App: **Freally File Manager**, brand **Freally**.
- *Does now:* the owner's guided pass (roadmap 17.5m part 6) walks each open row of `Live-To-Do-List.md`'s *Needs you* section, shows its step on the release app over its DevTools connection while he watches, and waits for his OK. It is test tooling run on his own PC (`pnpm test:guided`: `e2e/guided/pass.ts`, `panel.ts`, `routines.ts`, `setups.json`; `scripts/guided/steps.mjs`, `answers.mjs`); nothing of it is in the app's own code.
- *Uses:* Playwright (Apache-2.0) over WebView2's DevTools protocol.
- *How it differs:* its steps are the list's own rows, written by hand, and a few routines written by hand in code; nothing is ever recorded from a person's actions, so US 12,136,422 does not read. Each control is found by one locator (a role and a name, or one selector); nothing asks several representations to agree, so US 12,405,809 does not read.
- *The other ways, had one read:* free: a checklist he works by hand, with no automation; *for later, if money allows:* a licence from WalkMe Ltd., to negotiate.
- *Decision:* none needed: no claim reads. He is told with this night's report, and it stays as built; if he would rather hold it, it is test tooling and the app loses nothing.

## Where each decision is written

Each decision is written in the roadmap (`docs/ROADMAP.md` › *THE LEGAL REVIEW*, as his choice, dated, in his words), in the build-prompts guide where it changes the plan (`freally-file-manager-Build-Prompts-Guide.md`), in the changelog (`docs/CHANGELOG.md` and the site's `scripts/site/changelog.md`), and in the register (`docs/legal-review.md`), whose release gate (`scripts/check-legal-flags.mjs`) refuses a release while any of them is still open. The commits that carry them are in this repository's history, dated.
