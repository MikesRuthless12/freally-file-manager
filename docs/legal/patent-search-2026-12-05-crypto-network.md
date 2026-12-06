# Patent search C: Freally File Manager (2026-12-05)

A freedom-to-operate **search**, not legal advice. "Reads" means every element of an independent claim appears to be present in our implementation, literally or by an equivalent. A search can say only that nothing was found, never that a thing was never patented. Status and expiry dates are what Google Patents shows (its own assumption, not a legal conclusion), plus the USPTO fee events where the page listed them.

Method: our code read first (paths below), then candidates found by web search, then each candidate's Google Patents page read for status and independent claims. IETF datatracker was not read directly (it refuses automated reads); the RIPE IPR mirror and search results were used instead.

## Possible reads (summary)

| # | Patent | Owner | Status / expiry | What it reads on | Design-around |
|---|---|---|---|---|---|
| 1 | **US 11,356,457 B2** | Amazon Technologies | Active; 4th-year fee paid 2025-12-08; est. expiry 2032-03-28 | Claims 1 and 12: our S3 server's SigV4 verification (`crates/freally-server/src/s3.rs`, `verify_sigv4`, `derive_signing_key`, `ChunkSigner`). Claims 7 and 12 also: the S3 **client** in `crates/freally-cloud` (OpenDAL `services-s3` signs SigV4) | Server: drop SigV4 from the S3 surface (remove the S3 mode, keeping WebDAV with Basic/Bearer; or S3 only with `AuthMode::None` on loopback). Client: remove the S3-protocol backends (S3/R2/B2/S3-compatible) or hold them |
| 2 | **US 11,146,541 B2** | Amazon Technologies | Active; priority 2012-03-27 | Claim 16, read literally (very broad): a plurality of keys derived from an information set and another key, a key computed from them, a crypto operation. SigV4's kDate → kRegion → kService → kSigning chain fits | Same as #1 |
| 3 | **US 10,721,238 B2** | Amazon Technologies | Active; priority 2011-09-29 (est. 2032) | Claim 1 (signer side): the OpenDAL S3 client only, not our server | Same as #1 (client) |
| 4 | **US 9,265,079 B2** | Microsoft Technology Licensing | Active; fees paid 2019 and 2023; est. expiry 2034-07-03 | Claim 1: phone pairing by QR + PeerJS broker, at least when the WebRTC data channel falls back to PeerJS's TURN relay | Give both `new Peer(...)` calls a STUN-only `config.iceServers`, so no app traffic ever runs through a remote server |

Details, element by element, are under techniques 3 and 5.

---

## 1. Destination encryption (age) + zstd with a per-extension deny list

**Ours** (`crates/freally-crypt`): `age` 0.11 (X25519, scrypt passphrase, SSH ed25519/RSA recipients; ChaCha20-Poly1305 STREAM payload, HKDF-SHA256), bit-compatible with `rage`. zstd 0.13, compress-then-encrypt; `CompressionPolicy::Smart` skips a **fixed** list `DEFAULT_DENY_EXTENSIONS` (case-insensitive; files without an extension are skipped too); nothing is measured or learned. `EncryptionPolicy::allow_compression_before_encrypt` can turn compression off under encryption. AES-GCM is not used here (only in `crates/freally-chunk`, the repository).

| Candidate | Owner | Status | Independent claims (brief) | Reading |
|---|---|---|---|---|
| US 9,626,249 B1 *Avoiding compression of high-entropy data during creation of a backup* | StorageCraft | Active, est. 2036-06-14 | 1 and 12: compress a chunk of a file during the backup, compute its compression ratio, and if it is under a threshold designate the file type/extension high-entropy and skip compressing later files of it (11, 20: media) | **Clear.** Our list is fixed in advance; no chunk is compressed and measured to decide. Keep it that way: never add extensions automatically from a measured ratio |
| US 11,234,023 B2 *Features of range asymmetric number system encoding and decoding* | Microsoft | Active, est. 2039-06-28 | 1, 19, 20: an **rANS** decoder with a two-phase loop (update state; merge input; output a symbol only when the state exceeds a threshold) | **Clear.** zstd codes with tANS/FSE tables and Huffman literals, not rANS |
| US 7,991,152 B2 *Speeding up GCM computations* | Intel | Expired, fee related | carry-less reduction for GCM | **Expired** |
| US 8,804,951 B2 (its continuation) | Intel | Lapsed 2022-08-12 (fee not paid) | same | **Expired** |
| US 8,340,280 B2 *SIMD instruction to speed up GCM* | Intel | Expired, fee related | same | **Expired** |
| zstd itself | Meta | Facebook's PATENTS grant was removed in zstd 1.3.1 (2017), now BSD/GPLv2 | no patent found | Nothing found |
| age, X25519, ChaCha20-Poly1305, scrypt, HKDF | — | — | — | Nothing found |

**Verdict: clear** (Intel's GCM patents confirmed expired).

## 2. End-to-end encrypted collaboration (`crates/freally-collab`, roadmap Phase 51)

**Ours**: a `Roster` of labels and age X25519 recipients; `encrypt_for` has age wrap a fresh per-file key to every member. Removing a member bumps the epoch (later encryptions exclude them) and mints a `RevocationToken` signed with the roster's Ed25519 admin key (v2 signs roster id, label, recipient, epoch; `verify_strict`). SAS: BLAKE3 over a domain tag and the two keys (lower-cased, sorted, length-prefixed), first 5 bytes as five 3-digit groups, read aloud. A building block, not yet wired into the engine. Phase 51: per-file keys wrapped per member, add/remove, rotation, signed revocation, SAS for new members.

| Candidate | Owner | Status | Claims (brief) | Reading |
|---|---|---|---|---|
| US 11,546,341 B2 *Secure group file sharing* | SAP | Active, est. 2040-06-30 | an enclave in a trusted execution environment sets up trust, attaches permissions, decrypts and serves files | **Clear**: no enclave/TEE |
| US 9,619,667 B2 *Encryption on a plurality of devices* | BicDroid | Active, est. 2035-08-10 | (claims page truncated; summary) a server account holding a key status string; key seeds derived per device | **Clear**: no server, no key seeds |
| US 8,386,782 B2 *Authenticated group key agreement in ad-hoc groups* | Nokia | Active, est. 2030-11-01 | 1, 12, 13: three or more devices; commit to a random number, reveal it, check commitments, hash all randoms with the shared data to accept or reject | **Clear**: two parties; no commit/reveal |
| US 7,730,309 B2 *Key management in VoIP* (Zimmermann, ZRTP; IETF IPR #1272/#1484) | P. Zimmermann | Expired, fee related | SAS for VoIP key agreement | **Expired** |
| US 8,225,094 B2 *Device authentication in a PKI* (digits shown on both devices) | Certicom | Expired 2022-08-30 | | **Expired** |
| Combined "safety number" (Signal/WhatsApp style) | — | — | — | Nothing found |

**Verdict: clear.** Re-search when the roster gains its own signature and a peer-import path.

## 3. Phone companion (`crates/freally-mobile`, `apps/freally-mobile`, `apps/freally-ui/src/lib/mobile-transport.ts`)

**Ours**: the desktop registers a stable PeerJS peer id with the public broker (0.peerjs.com) and shows a QR: `cthat-pair://<peer-id>?sas=<256-bit seed>&dpk=<desktop key>` (or the PWA's web URL). The phone (PWA) connects through the broker; WebRTC DTLS data channel. **ICE servers are PeerJS's defaults** (Google STUN plus PeerJS's TURN relays `eu-0`/`us-0.turn.peerjs.com`): neither `new Peer(...)` call overrides them. SAS: SHA-256(seed ‖ desktop key ‖ phone id)[0..4] → four emoji from a 32-glyph table on both screens; the user taps Match; later sessions run a nonce challenge-response. Commands: list/pause/resume/cancel jobs, collisions, history, start copy, secure delete. Push: APNs (ES256 JWT from a .p8 key) and FCM HTTP v1 (RS256 service-account JWT exchanged for an OAuth token).

**US 9,265,079 B2** *Authentication and pairing of devices using a machine readable code* (Microsoft; priority 2014-03-13; active; est. 2034-07-03). Only one independent claim:
- Claim 1: (a) a mobile device receives an MR code from a client device; (b) obtains a session id from it; (c) sends the session id to a remote system; (d) in response, receives a pairing input that pairs it with the client device for communication over a communication channel through the remote system.
- Reading: (a) the desktop's QR: present. (b) the peer id identifies the desktop's live registration at the broker; in the patent the session id identifies the browser's session at the web service. Same function, way and result: present by equivalence. (c) the phone's PeerJS client sends the peer id to the broker to connect: present. (d) the user's Match after connecting pairs them; the data channel is peer-to-peer when ICE finds a direct path, but **through PeerJS's TURN relay when it doesn't**. In that case (d) is present. With a direct path only signalling passes the broker, which is the arguable part.
- **Possible read.** Design-around: pass `config: { iceServers: [{ urls: "stun:stun.l.google.com:19302" }] }` (STUN only, no TURN) to both `Peer` constructors, so app traffic never runs through a remote server. Some NAT pairs will then fail to connect; say so in the panel. The fully clean alternative is pairing on the local network with no remote system at all.
- Dependent claims: 2–3 (a user token), 4–8 (control inputs relayed through the remote system; content links into a browser).

Its continuations:
| Patent | Status | Independent claims (brief) | Reading |
|---|---|---|---|
| US 9,668,289 B2 | Active (fees 2020, 2024) | 1, 8: the remote system authenticates the user from authentication information and enables the pairing; 15: the client device shows the code, pairs through a remote system, and receives content from the remote system | **Clear**: the broker authenticates no user; the desktop receives no content from it (signalling only) |
| US 10,362,614 B2 | Active | 1: a computing system sends an instruction over a network to display an MR code, receives a scan indication, establishes the session, sends content | **Clear**: a server-side method we don't run |
| US 10,979,413 B2 | Active | 1, 7: a server sends the MR code, authorizes the scanner, sends content | **Clear**: no such server |
| US 10,004,094 B2 | Expired, fee related | | **Expired** |

Other candidates:
| Candidate | Owner | Status | Claims (brief) | Reading |
|---|---|---|---|---|
| US 12,278,817 B1 *Verifying devices in an encrypted messaging system* | WhatsApp LLC | Active, est. 2042-10-03 | 1, 8, 15: the primary device reads a code, extracts a reference and an identifier, generates a secondary-device signature, encrypts the authorized-device list with a pairing key, sends an add-device request to a server | **Clear**: none of signature, list or server request |
| US 10,666,642 B2 *Service-assisted mobile pairing of password-less computer login* | Symantec/CA | (status not fetched) | QR pairing used to log in to a computer with a stored, encrypted login password | **Clear**: no computer login |
| US 12,219,063 B2 (*Event signifiers … visual representations of cryptographic objects*), WO 2021/158953 family (emoji IDs for blockchain wallet addresses; EP 4101122, CA 3167092), US 11,880,830 (emoji sequence tokens) | Emoji ID LLC | 12,219,063 active, est. 2043-07-27 | emoji sequences mapped to wallet addresses or tokens | **Clear**: no wallet address or token; ours is a short-lived SAS from a hash. (12,219,063's claims were truncated on the page; title and family describe wallet/token IDs) |
| US 8,204,232 B2 *Accelerated verification of digital signatures* | Certicom, now Malikie | Active, est. 2029-08-19 | 1, 16, 31, 32: **verifier-side**: shorter integers whose ratio equals a scalar replace it in the verification | **Clear**: we only sign ES256 |
| Emoji SAS (Matrix 2019, Telegram), provider-side APNs/FCM JWT, remote control of copy jobs | — | — | — | Nothing found (prior art: Bareos, Xerox Workplace QR pairing) |

Side note (not a patent matter): APNs needs Apple's paid developer programme, which the owner's free rule rules out.

**Verdict: possible read on US 9,265,079 (the TURN path); design-around: STUN-only.**

## 4. Provenance manifests (`crates/freally-provenance`)

**Ours**: per-file BLAKE3 root and Bao outboard; a Merkle root over the roots, sorted by path; canonical CBOR (ciborium); optional Ed25519 detached signature; optional RFC 3161 request (SHA-256 imprint, nonce, certReq) to a TSA (default freetsa.org, `tsa` feature, off by default); verify re-hashes.

| Candidate | Status | Reading |
|---|---|---|
| IETF IPR #4464 (Patent and IP Recoveries Grup LLC, 2020-11-06) on RFC 3161 / rfc3161bis. The same holder's related disclosures name US 6,370,629 and US 6,393,126 (Datum) | 6,370,629 expired 2018-10-29; 6,393,126 expired 2019-06-23 | **Expired.** (#4464's own text was not read: the datatracker refuses automated reads. That it cites these same two numbers is not confirmed.) |
| Surety's LTANS disclosure (RIPE mirror `surty-ipr-3rd-party.txt`): US 4,309,569 (Merkle), US 5,136,646 (Haber–Stornetta) | long expired | **Expired** |
| Entrust's PKIX disclosure: US 5,699,431 (CRL management) | granted 1997, expired | not used; **expired** |
| RFC 8032 (Ed25519), RFC 8949 (CBOR) | no IPR disclosure found | Nothing found |
| US 8,719,576 B2 *Document verification with distributed calendar* | Guardtime; expired, fee related | **Expired** |
| US 2007/0283158 A1 *Generating a forensic file* | Microsoft; abandoned | **Clear** (abandoned) |
| Bao / BLAKE3 verified streaming | — | Nothing found |

**Verdict: clear/expired.**

## 5. Server mode (`crates/freally-server`)

**Ours**: axum; WebDAV through `dav-server`; path-style S3. `verify_sigv4` builds the canonical request from the client's request, then the string to sign, then `derive_signing_key(secret, date, region, service)` (the kDate → kRegion → kService → kSigning HMAC chain), an HMAC, and a constant-time compare. `ChunkSigner` checks `STREAMING-AWS4-HMAC-SHA256-PAYLOAD` chunks chained from the seed signature with the same signing key. Also Prometheus `/metrics` and Basic/Bearer auth. The S3 client in `crates/freally-cloud` (OpenDAL `services-s3`, for Amazon S3, R2, B2 and other S3-compatible stores) **signs** SigV4.

The Amazon family (priority 2011-09-29):

**US 11,356,457 B2** (active; 4th-year fee 2025-12-08; est. 2032-03-28). **Possible read.**
- Claim 1: [a] a key that is a shared secret between client and service; [b] a date key derived from it and the date; [c] a region key from the date key and the region; [d] a service key from the region key and the service; [e] at the service, obtain a canonicalized message from the client and a first signature; [f] derive a second signature from the canonicalized message and the signing key; [g] authentic if they match.
  - Our server: [a]–[d] in `derive_signing_key`; [f]–[g] in `verify_sigv4`. [e]: the canonical request is built from the client's request, literally or by an equivalent. All present.
- Claim 12: a system obtains a signing key by hashing the shared secret with date, region and service information, obtains a canonicalized message, and signs it. Read **literally on the server** (it computes the expected signature) **and on the OpenDAL client**.
- Claim 7 (signer: the chain, canonicalize, sign, transmit): reads on the OpenDAL client.

**US 11,146,541 B2** *Hierarchical data access … derived cryptographic material* (active; priority 2012-03-27). **Possible read on a literal reading.**
- Claim 16: obtain a plurality of keys (a first and a second) based on an information set and at least one other distinct key; compute a cryptographic key based on the plurality; cause crypto operations with it.
- The SigV4 chain fits literally. Read this broadly, it would cover almost any chained key derivation (TLS 1.3's key schedule). In its context (combining keys from several key holders) it would not read on a single-secret chain. A lawyer-only question, so take the design-around.

| Other members of the family | Status | Independent claims | Reading |
|---|---|---|---|
| US 10,721,238 B2 | Active | 1: signer derives a second key from a first key and a plurality of restriction identifiers, signs a request, gets access when the verifier's expected signature matches; 9, 20: derive a plurality of keys and distribute them among services | **Possible read** (claim 1) on the OpenDAL client. **Clear** for our server |
| US 9,178,701 B2 | Active, est. 2032-04-05 | 1, 7, 22: resources in one of several key zones, keys from a central key authority; 16: key zones | **Clear**: a single local server, no key zones, no key authority |
| US 9,197,409 B2 | Active, est. 2032-07-07 | 1, 8: central key authority + key zone; 18, 24: credential for resources "in a key zone of a plurality of key zones" | **Clear** for our server. The client signing for AWS's many regions could meet 24; unresolved, and covered by the same client design-around |
| US 9,203,613 B2 (client-constructed sessions) | Active, est. 2032-05-20 | all four require a plurality of key zones (1 also a central key authority) | **Clear** for the server; the client against AWS: as above |
| US 9,954,866 B2 | Active | delegation request; a session key handed to a first entity for a second | **Clear** |

- Chunk-chain signatures: no separate patent found (they are covered anyway by the signing-key claims above).
- WebDAV (RFC 2518, 1999), Basic and Bearer auth, Prometheus' text format: nothing found, and the prior art is old.

**Design-around**
- **Server:** take SigV4 out of the S3 mode. Either drop the S3 mode (WebDAV covers the same need, with Basic/Bearer), or allow S3 only with `AuthMode::None` on loopback. SigV2 (no date/region/service derivation) would avoid these claims, but 2006-era Amazon filings were not searched, so don't adopt it without a search.
- **Client:** every S3 endpoint requires SigV4, so the only clean path is to remove or hold the S3-protocol backends in `freally-cloud`. Whether Amazon's own customer terms license signing requests to AWS was not established.

**Verdict: possible read (server and client).**

## 6. Secure deletion (`crates/freally-secure-delete`, `sanitize_commands.rs`)

**Ours**: `shred_file`: stat; for each pass, rewind, write the pattern in 1 MiB chunks, `sync_all`, optional verify; then truncate, rename to a random hex name, unlink. Methods: Zero, Random, DoD 3/7, Gutmann 35, Schneier 7, VSITR 7, NIST Clear; per-file Purge is refused; an SSD advisory; copy-on-write volumes refused. Whole-drive sanitize through the helper: on Linux `nvme format -s1`, `nvme sanitize -a1/-a2` with `sanitize-log` polling, `hdparm` security erase, `sedutil-cli --PSIDrevert`; free-space TRIM. `opal.rs` (feature `experimental-tcg-opal`) only encodes ComPacket/Packet/SubPacket and RevertSP; it has no transport.

| Candidate | Status | Reading |
|---|---|---|
| US 5,991,778 / 6,070,174 / 6,314,437 *Real-time secure file deletion* (Infraworks) | Expired 2017-09-30 | **Expired** |
| US 6,507,911 *Securely deleting plaintext data* (Entrust; priority 1998, granted 2003) | expired by 2020 at the latest (term arithmetic; page not fetched) | **Expired** |
| US 7,650,473 *Secure deletion from HDD* (Acronis) | Expired 2025-12-07 | **Expired** |
| US 9,111,621 *SSD with secure erase function* | device-side (status not fetched) | **Clear**: we make no drive |
| DoD 5220.22-M, Gutmann (1996), Schneier, VSITR, ATA Secure Erase | 1990s publications | Expired / prior art |
| TCG Opal (RevertSP, PSID) | The TCG specification licence expressly grants no patent rights; members' patent licences come only through membership; no TCG IP policy text found; no specific patent found on host-side RevertSP or PSID revert | Nothing found (RAND pool not public) |
| NVMe Sanitize | NVMe IPR policy (2015): "Necessary Claims" of members for compliant portions; the specification gives non-members no licence; no specific patent found on host-issued sanitize | Nothing found |

**Verdict: clear** for everything found; TCG and NVMe are "nothing found", their pools not being public.

## 7. Planned TASK-DH1 (Explorer's delete handler)

**Planned**: wrap `IFileOperation`'s `DeleteItems`/`DeleteItem` in the existing shell-extension interceptor, read `SetOperationFlags`, hand off with `--handoff delete`, secure delete by default, a confirmation, and Windows for anything unknown.

| Candidate | Status | Reading |
|---|---|---|
| Microsoft's shell copy-hook patents US 5,689,662 and US 5,838,322 (1997/98) | expired (term arithmetic) | **Expired** |
| The Infraworks family and Entrust 6,507,911 | above | **Expired** |
| Intercepting IFileOperation and redirecting Explorer's deletes to an app | — | Nothing found |

**Verdict: clear (nothing found).** Search again when it is built.

## 8. WebAssembly plugin runtime (`crates/freally-plugin`)

**Ours**: wasmtime 50 (cranelift, async); fuel per call; epoch-interruption wall-time budget; a `ResourceLimiter` memory cap; a JSON-over-linear-memory ABI; a manifest and capability gate. **No WASI and no file-system access**: the engine does the gated I/O itself. Hooks BeforeJob/BeforeFile/AfterFile/AfterJob/OnError return Continue/SkipFile/AbortJob/Notify.

| Candidate | Status | Reading |
|---|---|---|
| US 12,657,285 B2 *File system access during runtime of a portable executable program* (NetApp) | Active, est. 2044-06-03 | Claim 1: the host creates an abstraction layer with a virtual file system, and the program's module exchanges file-system commands with it, translated to the real file system. **Clear**: our plugins have no file system. **Re-check if WASI preopens are ever added** (the deferred item in `lib.rs`) |
| A copy engine's hooks returning skip or abort | — | Nothing found (prior art: Bareos `bRC_Skip`, JFrog `beforeFileReplication`, CCC's preflight abort) |
| wasmtime itself | Apache-2.0, whose patent grant from contributors covers the runtime | — |

**Verdict: clear.**

## 9. US 9,171,386 B2 (Microsoft, *Caching coverage values for rendering text using anti-aliasing*)

Active; fees paid 2019 and 2023; est. 2034-06-17.
- Claims 1 and 16: map glyph shapes onto sub-pixels, compute sub-pixel anti-aliasing coverage, and cache the processed values in video memory in RGB channels the GPU reads natively.
- Claim 9: fetch the cached coverage, have the GPU composite it, and draw.

Our code:
- Rust: no font or glyph rasterizer and no GPU renderer (no fontdue, ab_glyph, rusttype, cosmic-text, glyphon, wgpu, skia or swash anywhere; the `image` crate only decodes thumbnails).
- Front end: no WebGL (the intro kit says so). The only canvas text is `apps/freally-ui/src/lib/dragThumbnail.ts` (Canvas 2D `fillText` for the drag picture's label, its "+N" badge and a file emoji). Its glyphs are rasterized by the webview engine (WebView2, Microsoft's own, on Windows; WebKit on macOS and Linux), not by our code.

**Verdict: clear for our implementation.**
