# Phase 42 — PeerJS Replacement Evaluation & Migration Plan

**Status:** Research complete; **no code change applied**.
**Recommendation:** **Stay on `peerjs@^1.5.5`** (with mitigations) — see "Decision" below.
**Backup option (if a future audit re-flags):** **`trystero`** with a thin shim, or **`simple-peer` + roll-our-own-broker**.

---

## 0. Why this document exists

The Phase 42 ten-agent security review flagged the frontend's `peerjs@^1.5.4`
dependency as "supply-chain stale" — the agent's stated grounds were:

> PeerJS — Dec 2021, GitHub repo archived, no recent maintenance.

**On verification (April 26, 2026), every part of that claim is false.** This
document records the verification, evaluates four candidate replacements
against our actual constraints, and documents what a migration would look
like *if* we choose to do one.

---

## 1. Where the dependency lives

The `peerjs` npm package is a dependency of the **mobile companion PWA**, not
the desktop UI:

| File                                                  | Role                                                                                          |
| ----------------------------------------------------- | --------------------------------------------------------------------------------------------- |
| `apps/freally-mobile/package.json`                   | **Declares `"peerjs": "^1.5.4"`** as a runtime dep. (Not `apps/freally-ui/package.json`.)    |
| `apps/freally-mobile/src/peer.ts`                    | Sole import site. Wraps PeerJS in a `PeerLink` class — the only abstraction layer.            |
| `apps/freally-mobile/src/App.svelte`                 | Instantiates `new PeerLink()`.                                                                |
| `apps/freally-mobile/src/views/Dashboard.svelte`     | Consumes the `PeerLink` instance via prop.                                                    |
| `apps/freally-mobile/src-tauri/tauri.conf.json`      | CSP `connect-src wss://*.peerjs.com https://*.peerjs.com` for the broker.                     |
| `apps/freally-ui/src/lib/components/MobilePanel.svelte` | Desktop-side settings UI: lets the user override broker host (`peerjsBroker` text field). |
| `apps/freally-ui/src/lib/types.ts`                   | `peerjsBroker: string` field on `MobileSettings` DTO.                                         |
| `apps/freally-ui/src-tauri/src/ipc.rs`               | `peerjs_broker` field on persisted `MobileSettings`.                                          |
| `crates/freally-mobile/src/settings.rs`              | `peerjs_broker: "0.peerjs.com"` default.                                                      |
| `crates/freally-mobile/src/settings_bridge.rs`       | Same default.                                                                                 |

**Important correction to the Phase 42 brief:** the brief tells us to update
`apps/freally-ui/package.json`, but `peerjs` is **not** a dependency of
`freally-ui`. The desktop only references PeerJS by *name* in code comments
and in a settings field (`peerjsBroker`) that the user can override. The
desktop hosts no PeerJS client; it's a Rust + Tauri app with no npm `peerjs`
import. The actual JS dependency to swap is in `apps/freally-mobile/package.json`.

---

## 2. Candidate evaluation matrix

Verified against the live npm registry and GitHub API on **2026-04-26**.

| Library                  | Latest version           | Last commit       | Stars  | Weekly DLs (Apr 19-25, 2026) | License | Repo archived? | Built-in signaling broker? | API model                                | Drop-in vs PeerJS?                                            |
| ------------------------ | ------------------------ | ----------------- | ------ | ----------------------------:| ------- | -------------- | -------------------------- | ---------------------------------------- | ------------------------------------------------------------- |
| **peerjs** (current)     | `1.5.5` (Jun 7, 2025)    | **2025-07-18**    | 13,307 |                       61,658 | **MIT** | **NO**     
⟦RECOVERY: 16384 bytes of this file could not be recovered here⟧
om-id for stable addressing.                       |
| Bundle-size delta — trystero+strategy is ~30-60 KB gzipped vs         | LOW      | Acceptable for a PWA install footprint.                                                 |
| peerjs ~25 KB.                                                        |          |                                                                                         |
| End-to-end testing churn — Playwright specs in                        | MED      | Update fixtures that reference `peerjsBroker`. Re-record the network-request golden     |
| `apps/freally-ui/e2e/qa-section-4-11*-mobile*.spec.ts`.              |          | files for `qa-section-4-11`.                                                            |
| Tauri 2 webview compatibility — WebKitGTK on older Linux distros      | MED      | Verify on the lowest target distro (Ubuntu 22.04). PeerJS works there today; trystero   |
| can lag on `RTCDataChannel` features.                                 |          | uses the same primitives so should also work, but smoke-test before ship.               |
| Network-restricted environments — corporate proxies that block        | LOW      | Same caveat applies to PeerJS today; user can configure custom signaling URL.           |
| outbound to public relays.                                            |          |                                                                                         |

---

## 7. Estimated effort

| Path                                     | Engineering | QA   | Total       |
| ---------------------------------------- | ----------- | ---- | ----------- |
| **Stay (current rec):**                  |             |      |             |
| - Pin exact version in package.json      | 5 min       |   0  | 5 min       |
| - Add to dependency-watch in SECURITY.md | 10 min      |   0  | 10 min      |
| - (Future) self-host peerjs-server       | 0.5 day     | 1 day| 1.5 days    |
| **Migrate to trystero (deferred):**      |             |      |             |
| - Shim `PeerLink`                        | 0.5 day     |      |             |
| - CSP + settings rename                  | 0.5 day     |      |             |
| - Full pairing-flow QA                   | —           | 1 day|             |
| - **Total**                              | **1 day**   |1 day | **2 days**  |
| **Migrate to simple-peer + own broker:** |             |      |             |
| - Self-host peerjs-server (the broker    | 0.5 day     | —    |             |
|   we'd need anyway)                      |             |      |             |
| - Rewrite `PeerLink` against simple-peer | 1.5 days    | —    |             |
|   + signaling client                     |             |      |             |
| - Full pairing-flow QA                   | —           | 1 day|             |
| - **Total**                              | **2 days**  |1 day | **3 days**  |

---

## 8. Action items applied this phase

| Action                                                                 | Status                                                               |
| ---------------------------------------------------------------------- | -------------------------------------------------------------------- |
| Verify PeerJS upstream maintenance state                               | **Done** — actively maintained, NOT archived.                        |
| Verify license of all candidates                                       | **Done** — peerjs MIT, simple-peer MIT, trystero MIT, peer-lite MIT. |
| Score candidates                                                       | **Done** — see section 2.                                            |
| Pick primary + backup                                                  | **Done** — primary: stay on peerjs; backup: trystero.                |
| Update `apps/freally-mobile/package.json` to swap dep                 | **NOT applied** — see "Decision" rationale.                          |
| Update `apps/freally-ui/package.json` (per Phase 42 brief instruction)| **N/A** — peerjs is not a dependency of `freally-ui`. The brief    |
|                                                                        | targeted the wrong package.json; corrected in section 1.             |
| Document migration plan for future phase                               | **Done** — sections 4-7.                                             |

---

## 9. References

- PeerJS GitHub repo metadata API response (2026-04-26):
  `archived: false`, `pushed_at: 2026-02-27`, latest release `v1.5.5`
  (2025-06-07).
- npm `peerjs@1.5.5` registry record: license MIT, signed dist tarball,
  three current maintainers.
- simple-peer GitHub: `pushed_at: 2024-06-26`, last code commit
  `2022-02-17`.
- trystero GitHub: `pushed_at: 2026-04-26`, last commit
  `2026-04-26T19:31:49Z`, latest release `0.23.1` (2026-04-21).
- npm download counts (week of 2026-04-19 → 2026-04-25):
  peerjs 61,658 / simple-peer 230,253 / trystero 2,783 / peer-lite 56.
- GitHub Security Advisory database: zero advisories filed against
  `peerjs`, `simple-peer`, or `trystero` npm packages as of query.
