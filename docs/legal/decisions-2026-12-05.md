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

## The decisions

### 1. The crash and reboot resume journal — "Design around now"

- **Found:** Apple Inc.'s application **US 2022/0365906 A1**, *Resumable copy operation* (application 17/518,487; priority 2021-05-17; two final rejections, an appeal, then allowed: notice of allowance mailed 2026-07-17; not yet issued; a term to about 2041-11-03). Published claims 1 and 11 resume an interrupted copy from metadata **stored on the destination's storage device, linked to the destination location**, recording the source and the files copied.
- **This program:** keeps its resume journal in its own data folder. That folder is on the destination's device only when a copy goes onto the system drive. Whether "linked to the destination location" reaches such a record is a question of how far the claim reaches; the allowed claims are not public yet.
- **His decision (2026-12-05, in this session, choosing among options):** *"Design around now"*. A copy whose destination is on the journal's own drive keeps no resume journal; after a crash it shows in History as interrupted, and re-running it skips files already identical and redoes the partial ones. Copies to other drives keep mid-file resume. The allowed claims are to be re-read when the patent issues.

### 2. Three-tree sync — "Keep it off by default"

- **Found:** a family of sync-engine patents in force to about 2038–2039 (among them **US 10,949,445**, **US 10,776,386**, **US 10,324,903**, **US 11,423,048**), claiming a remote tree, a local tree and a sync tree kept by a content-management system with user accounts and a server state.
- **This program:** an optional three-tree mode, off by default, compares two folders through the file system: no account, no server. No claim reads on it.
- **His decision (2026-12-05):** *"Keep it off by default"*. The planned peer-to-peer phase (Phase 52) is to be built only as equal peers with no accounts or server role, per-file version vectors and a local journal, which stays outside the family's claims.

### 3. S3 — "S3 server open on this PC only; hold S3 backends"

- **Found:** Amazon Technologies, Inc.'s **US 11,356,457 B2**, *Parameter based key derivation* (granted 2022-05-17; 4th-year maintenance fee paid 2025-12-08; anticipated expiration 2032-03-28). It claims AWS Signature Version 4: a signing key derived from a shared secret through a date key, a region key and a service key; a signature over a canonicalized message; and (claim 1) the service checking the client's signature against its own. With it, **US 10,721,238 B2** (claim 1, the signing side) and **US 11,146,541 B2** (claim 16, read broadly). No royalty-free licence is offered.
- **This program:** claim 1 read element for element on its S3 server's password check; claim 7 read on its S3, Cloudflare R2 and Backblaze B2 cloud backends, which signed every request that way through the OpenDAL library.
- **His decision (2026-12-05):** *"S3 server open on this PC only; hold S3 backends"*. The S3 server serves only programs on this computer, with no password, and its signature code was taken out; the S3, R2 and B2 backends stay listed but are held, never signing anything; the library's S3 driver is not built; the signing crates are banned in `deny.toml`.

### 4. Google Cloud Storage — "Hold GCS too"

- **Found (while making decision 3):** the Google Cloud Storage backend's library (OpenDAL's `services-gcs`, through `reqsign-google`) always includes the same SigV4 signer (`reqsign-aws-v4`), which it uses for one credential type: a Google workload identity taken from an AWS account. Ordinary Google keys never run it, but the signing code would ship inside the program.
- **His decision (2026-12-05, about 20:40 Central):** *"Hold GCS too"*. Google Cloud Storage is held like S3, R2 and B2: listed but not available, its driver not built, so no SigV4 code ships at all. **Why:** the patent's claim 7 covers instructions stored on a medium that perform the signing; shipping them, used or not, was not to be risked. Google Drive, OneDrive, Dropbox, Azure Blob, WebDAV, FTP, SFTP and local folders stay.

### 5. The phone companion's pairing — "Direct only, no relay"

- **Found:** Microsoft Technology Licensing's **US 9,265,079 B2**, *Authentication and pairing of devices using a machine readable code* (anticipated expiration 2034-07-03; fees paid). Its claim 1: a mobile device reads a code from another device, takes a session id from it, sends it to a remote system, and is paired for communication over a channel through that remote system.
- **This program:** the phone reads a QR code holding the desktop's PeerJS id and meets it through PeerJS's free public broker. When two networks cannot connect directly, PeerJS relays the traffic through its own server (TURN), and then every element is present.
- **His decision (2026-12-05):** *"Direct only, no relay"*. Both sides use STUN only: the broker only introduces them, the traffic never runs through it, and a network that cannot connect directly is told so.

## Also recorded that night

- **Two items in the repository's history, to be removed on his word at the history rewrite** (before the repository is made public): the retired intro's audio and melody files, made from purchased sample packs (commits 2026-11-17 to 2026-11-30), and a real music producer's name used to describe that intro's style in four commit messages and old files.
- **Fixed at once (copyright and trademarks):** the product's own descriptions no longer name another product ("matches every TeraCopy feature" removed from the README, the installer and three package manifests); every published test value the tests compare against, and the website's fonts, are credited in `THIRD-PARTY-NOTICES.md`.

## Where each decision is written

Each decision is written in the roadmap (`docs/ROADMAP.md` › *THE LEGAL REVIEW*, as his choice, dated, in his words), in the build-prompts guide where it changes the plan (`freally-file-manager-Build-Prompts-Guide.md`), in the changelog (`docs/CHANGELOG.md` and the site's `scripts/site/changelog.md`), and in the register (`docs/legal-review.md`), whose release gate (`scripts/check-legal-flags.mjs`) refuses a release while any of them is still open. The commits that carry them are in this repository's history, dated.
