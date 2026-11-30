
⟦RECOVERY: 12288 bytes of this file could not be recovered here⟧

   UX win, small throughput gain.
4. **Profile the interactive UI path** to confirm there's no
   second hot spot once the boot overhead is gone.

Tier-2+ items (IoRing, scatter/gather, NT layer, raw volume,
DirectStorage, kernel driver) all yield <5 % or kill end-user
UX. Skipped per [`RESEARCH_PHASE_39.md`](RESEARCH_PHASE_39.md)
verdict.

## End-user impact summary

Phase 41 changes are **all user-mode, no admin install, no
service install, no driver install**. The named-pipe broker
runs entirely inside the existing `freally-ui.exe`. The mutex
+ pipe live in the user's session — no system-wide footprint,
nothing to clean up on uninstall.

Zero end-user friction. Maximum throughput.
