# Freally File Manager — paid options, for later, if money allows

**Nothing here is planned, bought, signed or needed.** Freally File Manager is built so that none of it is required: free for the owner, free for everyone, every workaround his own (`docs/legal-review.md`, `docs/legal/decisions-2026-12-05.md`). This file lists what **could** be paid for one day, so the choice stays open for him and for anyone who takes the code (the owner, 2026-12-05 night: *"you need to also ensure that there are workarounds and offer your recommendation, plus multiple work arounds if they want to choose one of them, in case they only have one good one that is free/cheap (including mysself, but right now i don't have the money, but i might later in life)"*).

Each entry: what it is, what it would add or change, and its cost **as found on 2026-12-05** (approximate; every price is checked at the source before paying, and signing anything is his decision at the time). A paid option never replaces the free way in place; it would sit beside it. Freally OS's `docs/FreallyOSPaidOptions.md` is the reference for this file.

---

## Licences that would let a feature come back

| Option | What it would allow | Cost (as found, 2026-12-05) | The free way in place |
|---|---|---|---|
| **A licence from Apple** (US 2022/0365906 A1, allowed, not yet issued) | The crash and reboot resume journal for a copy onto the drive the app keeps its data on | negotiated; Apple rarely offers one | no journal on that drive: *Interrupted* in History, and its re-run skips what landed (the owner's choice, *"Design around now"*) |
| **A licence from Amazon** (US 11,356,457 B2, AWS Signature V4, in force to about 2032) | The Amazon S3, Cloudflare R2, Backblaze B2 and Google Cloud Storage destinations; the S3 server checking passwords and serving other computers | negotiated; none offered publicly | the four held, the S3 server for this computer's programs only, no password (the owner's choices, *"S3 server open on this PC only; hold S3 backends"*, *"Hold GCS too"*) |
| **A licence from Microsoft** (US 9,265,079 B2, to 2034-07-03) | The phone companion relayed through a server when two networks can't meet directly | negotiated; none offered publicly | direct only, STUN, never a relay; a network that blocks it says so (the owner's choice, *"Direct only, no relay"*) |
| **A licence from Dropbox** (the sync-engine family, US 10,949,445 and others, in force to about 2038–39) | Three-tree sync on by default, and Phase 52 as first planned | negotiated; unknown | three-tree sync built, off by default; Phase 52's plan kept outside the family (the owner's choice, *"Keep it off by default"*) |

## Registrations with a platform (free today, but their terms can change)

| Option | What it would allow | Cost (as found, 2026-12-05) | The free way in place |
|---|---|---|---|
| **A Microsoft app registration for OneDrive** (Microsoft Entra) | One-tap OneDrive sign-in with an app ID built in | **free today, but its terms can change** at any time (so not signed: the owner's rule *No terms that can change for him*) | the person's own app ID (Settings ▸ Remotes, Client ID); OneDrive's website |
| **A Google Cloud OAuth client for Google Drive** | One-tap Google Drive sign-in with an app ID built in | **free today, but its terms can change**; Drive's broad scopes for public use also need Google's verification, with a paid security assessment | the person's own app ID; Google Drive's website |
| **A Dropbox app (App Console)** | One-tap Dropbox sign-in with an app ID built in | **free today, but its terms can change**; production use beyond its development limit needs Dropbox's review | the person's own app ID; Dropbox's website |

## Signing and distribution

| Option | What it would allow | Cost (as found) | The free way in place |
|---|---|---|---|
| **A Windows code-signing certificate** | Windows opening the installer without SmartScreen's warning | an OV or EV certificate, yearly, a few hundred dollars | a free signing route for open-source projects (the SignPath Foundation's, to be verified), else unsigned, with the steps to open it |
| **Apple's Developer Program** | A notarized macOS app that opens without Gatekeeper's warning | about $99 a year | ad-hoc signed, not notarized, with the steps to open it |

No installer is posted anywhere today (*No installer on GitHub, ever*): people build it from the source. Before the first download is ever posted, the whole legal check runs again (the roadmap's *THE LEGAL CHECK BEFORE DOWNLOADS*).
