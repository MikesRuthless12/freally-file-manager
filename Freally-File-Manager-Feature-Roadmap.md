# Freally File Manager — Feature Roadmap: Must-Haves, Nice-to-Haves & Post-Stable Phases

**Date:** 2026-07-09
**Product:** Freally File Manager (Rust + Tauri 2 + Svelte 5, Windows / macOS / Linux) — Havoc Software, Mike Weaver
**Baseline:** v0.19.85 stable target, ~52 internal phases planned/shipped (see `README.md`, `COMPETITOR-TEST.md`, `QualityAssuranceChecklist.md`)

Freally already ships a TeraCopy-class-and-beyond surface: byte-exact verified copy with 8 hash algorithms, OS fast paths and reflink clones, locked-file copy with VSS snapshots, crash/reboot resume journal, two-way sync with vector clocks and live mirror, bandwidth shaping, sparse and security-metadata preservation, 12 cloud backends + SFTP, FUSE/WinFsp snapshot mounts, tamper-evident audit logging, age encryption + zstd, a content-addressed dedup repository with CDR-0 interchange and restic/Borg/Kopia migration, a WASM plugin runtime, per-drive queues, a mobile PWA remote control, a full JSON CLI, and headless server mode. This document proposes only what is **genuinely new** versus that inventory. Where a proposal extends an existing subsystem, the **new delta is stated explicitly**. Everything here was cross-checked against the README feature inventory, the Phase 47 competitor benchmark report, and the QA checklist before inclusion.

---

## ⛔⛔ THE OWNER'S FLEET-WIDE INSTRUCTION — 2026-10-09: SELLING, THROUGH POLAR (Polar until later that night) (every Freally app; above everything below)

- ⛔⛔ **THE STORE IS POLAR, NOT LEMON SQUEEZY — switched the same night** (owner, 2026-10-09: *"does Polar do the taxes for me as far as sales tax if there is any, if it does, let's use polar instead"*). It does: **Polar is the merchant of record** — it charges each buyer their own location's sales tax/VAT/GST (US sales tax, EU VAT, Canadian GST) and files and remits it; the owner pays only his own income tax. **Starter plan: no monthly fee, 5% + 50¢ per sale** (+1.5% on non-US cards; paid plans from $20/month lower the rate; $15 per chargeback). It hosts the paid download (up to 10 GB per file), issues licence keys, and new files reach existing customers automatically. The owner's quotes below still say *Lemon Squeezy* because that is what was said — read the store as **Polar**.

*"so can you put on all my apps that I will eventually use 'Lemon Squeezy' as long as i can keep my 'freallyproducts.com' site, and no, i will eventually be selling Oscillate as well, i told you that for all my repos, i might eventually be selling them, so they are free for now, but i have not posted downloads, and eventually i will ensure that they have a 'trial version' and a 'paid version' for all apps"*

- **Freally File Manager is free *for now*, and will be sold.** It gets a **trial version** and a **paid version**.
- **Polar** is the store: checkout, sales tax/VAT (merchant of record), licence keys and the paid version's download (Starter plan: 5% + 50¢ per sale, no monthly fee, as checked 2026-10-09). **freallyproducts.com stays** (GitHub Pages, the Freally site kit) and links to Polar's checkout; it never hosts an installer (GitHub Pages: 1 GB per site, 100 MB per file).
- ⛔ **No installer is ever public** (owner, 2026-10-09, later the same night: *"and i am doing LemonSqueezy, i do not want installers to be public at all"*). Every download — the trial and the paid version — is delivered **only through Polar**; there is no public installers repository on GitHub or anywhere else, and the source repository stays private. ⚠ So an auto-updater cannot read a public release: where updates come from is designed together with the Polar integration (licence-gated), never as a public file.
- ▶ **Updates without a public installer — the approach for every app** (owner, 2026-10-09: *"how will i get to do the auto-updater using 'LemonSqueezy'? is that possible, because i don't want my downloads for installers to be public, so how do i get them to be private and available for end users to access updates?"*). Polar sells, issues licence keys and gives a buyer every file attached to the product in their customer portal; it runs no update feed, so the app's updater is built on top of it in one of two shapes. **(1) Notify only — first, with no server:** the app reads a tiny public version file on freallyproducts.com (a version number and its notes, never an installer) and, when a newer version exists, sends the buyer to their Polar order email / *customer portal* for the new file. **(2) Real one-click auto-update — when silent updates are wanted:** installers live in private storage (e.g. a Cloudflare R2 bucket nobody can browse); a small update service (e.g. a Cloudflare Worker on `updates.freallyproducts.com`) receives each update check with the licence key (or the trial's id), validates it with Polar's licence API, and answers with the update manifest and a download link that expires within minutes; the installer stays signed with the app's own updater key, so a tampered file is refused. Trial installs get trial builds the same way. Likely within the free tiers of both at the start (check current pricing). ⚠ Nothing of this is built before the owner turns sales on.
- ⛔ **OPTION 1 CHOSEN — notify only** (owner, 2026-10-09: *"Option 1, notify only … this is the option i am going with as long as people that already own a serial key can get access to the updates"*). The app reads a small public version file on freallyproducts.com (version and notes, never an installer) and sends the buyer to their Polar order to download; no update server. ✅ Polar confirms existing buyers get every new file added to the product from their *customer portal* (polar.sh/docs/features/benefits/file-downloads: "Adding or re-enabling files gives all current customers … access") — ⚠ and lose a file that is deleted, so a new version is uploaded before the old one is removed (Polar can also *disable* a file, which keeps it for existing customers and hides it from new ones). Option 2 (the private auto-update service) is not built.
- ▶ **Licence (serial) keys through Polar — how every Freally app does it** (owner, 2026-10-09: *"so how would i do license keys through polar and can you tell all roadmaps in the 'Havoc Software' folder how to implement that so that I can have serial keys for all my licenses to all my downloads for my products?"*). ⚠ Built only when the owner turns sales on, **once, in the Freally playbook, then copied into every app** — never designed per app.
  - **In Polar, once per product (the owner):** a product per app with a one-time price; two benefits on it — **License Keys** (a brand prefix such as `OSC-`, an **activation limit** such as 2 computers, no expiry for a lifetime licence) and **File Downloads** (the installers). Note the organisation ID and each product's **benefit ID**. Develop against Polar's **sandbox** (`sandbox-api.polar.sh`) first.
  - **Trial:** the same installer runs without a key in **trial mode** (limited by days or by features — decided per app); a key unlocks the paid version in place. No second download.
  - **Activation — the one network call, made only when the producer presses *Activate*:** `POST https://api.polar.sh/v1/customer-portal/license-keys/activate` with `key`, `organization_id`, a `label` for this computer and `conditions` (a hash of the machine id and the app's major version, so a v2 can be a new sale). **No secret token is needed** — the endpoint is built to be called from desktop apps. Polar answers `granted`, or 403 (revoked, disabled, expired, or the activation limit reached) / 404 (no such key). The app then checks the answer's **`benefit_id` is this product's** (a key for one app must never unlock another), and stores the activation id, key, `expires_at` and the date locally.
  - **After that it works offline** — the apps never phone home on their own (each app's charter). The key is re-checked (`POST …/license-keys/validate` with the key, `organization_id`, `activation_id` and the same `conditions`) **only when the producer is online by their own choice anyway** — the opt-in update check, or a *Check licence* press — which is what catches a refund or a revoked key. A failed re-check never locks a producer out mid-session; it says so and returns to trial mode at the next launch.
  - **Moving to a new computer:** the buyer frees a device in **Polar's customer portal** (Polar documents no deactivation API), and the app links there from its licence screen.
  - **Plugins and anything with a no-network rule:** activation happens in the standalone app or a small activator, never inside a host; the plugin only reads the stored licence.
  - ⚠ **Keys can be shared or cracked; activation limits are the defence**, not DRM. The time goes into the product, not into copy protection.
- ⛔ **No downloads are posted anywhere until the owner has tested the app himself** (owner, the same night: *"i need to do major testing … with the 'Live-To-Do' and ensure everything works as planned before posting any downloads"*).
- ⚠ Any plan in this file that says *free, permanently*, *no trial*, *no licence key* or *no payment code* is **superseded** by this instruction. Until the owner turns sales on, nothing changes in the product: no payment or licence code is written ahead of his decision.

---

## ⛔⛔ THE OWNER'S FLEET-WIDE INSTRUCTIONS — 2026-10-06, verbatim (every Freally app; above everything below)

1. *"i changed my mind about skins, i only want light and dark mode like i have now..i don't think i need skins for the app, but if you could still make my dark/light mode across my app more modern/sleek/futuristic with the /frontend-deisgn skill, then that would be great for all apps, and you can put that in their roadmaps or build-prompts-guides"*, *"i want all my apps to be done in light and dark mode with the "Freally green" for all apps in my fleet"*, *"just like Flipcopy"* → **No skins.** Every Freally app has exactly two themes, **light and dark, on Freally green** (`#79d920`, Freally Flipcopy's `--color-primary`), as Flipcopy has them, both made **modern, sleek and futuristic with the `/frontend-design` skill**, from the shared Freally UI kit. Wherever this file plans skins (the five skins, "Plain", "per theme and skin", a skin picker, skin tokens, skin gates, skin screenshots), read **light and dark only**: those tasks shrink to the two modes, and everything about skins is dropped.
2. *"i want to use the sliders/on & off toggles/completely done mixers/knobs across all my apps, not just "Freally Flipcopy", but every single app in my fleet, including any of my new one's in the "Havoc Software" folder that have not been built yet or been started in their roadmaps, i want to use the exact same images, etc. for all of them"* → **One hardware set, the exact same images, in every app.** Every slider, on/off switch, knob, fader, mixer channel strip, meter and command key is the Freally playbook's Blender hardware set — `Freally/blender/fader.py`, rendered to `Freally/renders/hardware/{dark,light}`, copied in byte for byte by a sync script with a `--check` gate (Flipcopy's `npm run art:fader`, `scripts/sync-fader-art.mjs`) — drawn by the same components, ported exactly from Freally Flipcopy: `src/components/hardware` (`Range`, `Switch`), `src/components/knob`, `src/components/mixer` (`Fader`, `Meter`, the fader law), `src/components/button` (`HardButton`, `HardToggle`), with `slider.css`, `switch.css`, `knob.css`, `mixer.css`, `button.css` and their tokens. A mixer is Flipcopy's mixer. **Every button is a rendered key** — no flat button anywhere (*"can you also ensure that the buttons you created are used across the apps fleet as well … and can you ensure that the buttons have both a light and dark mode?"*) — in the light and the dark render, and keys that sit together, side by side or stacked, **share one width**, never under a generous minimum, so a good amount of text fits (*"match the width of the buttons to ensure that they are all about the same size … so that they are a big enough width to fit a good amount of text"*; Flipcopy's `.keys` and `.keys--stack`). A new control joins the set in the playbook first, never in one app alone.
3. *"put to contact "freallyproducts@gmail.com" for the actual email for the EULA and bug reports, etc."*, *"across all my apps"*, *"and my docs site"* → **freallyproducts@gmail.com** is the contact in every EULA, LICENSE, SECURITY and PRIVACY page, package author field, plugin vendor email, bug-report mailer and docs-site page — never a personal address.

---

## ⛔⛔ THE FREALLY UI KIT AND THE HARDWARE SET — adopt them from Freally Flipcopy (owner, 2026-10-06)

The owner said: *"ensure that this UI kit is in my entire fleet of apps across "Freally" in the entire "Havoc Software" folder for all roadmaps"*, then *"the same with the buttons/controls/etc./mixer/etc."*. Earlier the same day: *"i am copying this look across all my apps, not just this one"*, *"ensure that the "Freally UI kit" is done with the /frontend-design skill"* and *"that it is modern, sleek, and futuristic"*.

This app takes both, **as they are**, from Freally Flipcopy, where they were made and approved first (Flipcopy Phase 4.9, `v0.5.9`). It never designs its own variant. A change lands in the kit's source or in Flipcopy first, then every app copies it.

**1. The Freally UI kit: the two themes, light and dark, on Freally green.**
- **Source:** `Freally Bugs/ui-kit/`:
  - `kit/theme.css` and `kit/manifest.json`;
  - `sync-kit.mjs`;
  - a `README.md` with the rules.
- **Install:** `node "Freally Bugs/ui-kit/sync-kit.mjs" "<this repo>"` writes `src/ui-kit/{theme.css,manifest.json}`. Never edit that copy.
- **Gate:** Flipcopy's `scripts/check-ui-kit.mjs` refuses a copy that differs, byte for byte, or a manifest behind the source. Add `src/ui-kit/** -text` to `.gitattributes`.
- **Import:** `@import '../ui-kit/theme.css';` comes first in the app's token sheet.
- **The two blocks:** dark is `:root, :root[data-theme='dark']`; light is `:root[data-theme='light']`.
- **The producer chooses:** Settings → Appearance writes `html[data-theme]` through the app's preferences, using Flipcopy's `src/lib/theme.ts`. The OS changes nothing on its own: there is no `prefers-color-scheme` anywhere. An app that offers *System* resolves it and writes the attribute.
- **What the kit holds:**
  - the room: ground, dim, surfaces, border;
  - Freally green: `--color-primary` `#79d920` in **both** themes, plus `--color-primary-ink` and `--color-focus`, the icon's deep green in light;
  - signals and text;
  - the meters' LEDs;
  - the hardware chrome and sizes;
  - depth;
  - **the chassis:** a raised panel with a lime light seam along its top bevel, like the copier's light pipe, a top-edge highlight, layered shadow and grain (`--chassis-fill`, `--chassis-edge`, `--chassis-shadow`, `--chassis-flat`);
  - the well;
  - the glass for dialogs and menus (`--glass-bg`, `--glass-blur`, `--glass-edge`);
  - the turning wordmark's colours (`--wordmark-*`).
- ⛔ **Lime is light, never ink.** Green text, lines and borders are `--color-primary-ink`, and focus rings are `--color-focus`. `--color-primary` is for fills and glows only. On the light ground lime is 1.6:1.
- ⛔ **Every pair is measured in both themes:** text at 4.5:1 or better, graphics at 3:1 or better (Flipcopy's `tokens.contrast.test.ts`, per theme).
- **A rendered machine follows the theme.** Any Blender-rendered machine (Flipcopy's copier, for example) is rendered on each theme's ground, and its ground gates run per theme.
- **Canvases follow the theme too.** A canvas that paints a token re-reads it when the theme changes (Flipcopy's `src/fx/palette.ts` and `src/components/pianoroll/palette.ts`).
- **The turning wordmark** holds flat (`rotateY(0deg)`) under reduced motion, and takes half its time at *Quick*.
- **The docs sites stay dark only** (owner, 2026-10-01).

**2. The hardware set: every key, knob, fader, mixer channel strip, meter, slider and on/off switch.**
- **The art:** the Freally playbook's Blender renders, `Freally/renders/hardware/{dark,light}`. Flipcopy's `scripts/sync-fader-art.mjs` copies them byte for byte (VARIANTS dark and light) into `public/ui/fader/{dark,light}/` with one manifest. Add `public/ui/fader/** -text`.
- **The components, ported exactly from Flipcopy:**
  - `src/components/hardware/{Range,Switch}.tsx`;
  - `src/components/knob/*`, where `cap.ts`'s `art()` returns `var(--hw-art-<stem>)`, picked by `html[data-theme]` so a theme switch needs no re-render;
  - `src/components/mixer/*`: `Fader`, `Meter`, the fader law, the ballistics;
  - `src/components/button/*`: `HardButton`, `HardToggle`.
- **The stylesheets:** `src/styles/{slider,switch,knob,mixer,button}.css`.
- **Their helpers:** `lib/motion`, `lib/pointer`, `lib/useSteady`, `fx/useFrameLoop`, and the i18n strings `switch.on` and `switch.off`.
- **No flat buttons.** Every button is a rendered key in its light and dark render. Keys that sit together share one width, never under `--keys-min-w`, so a good amount of text fits.
- **A mixer is Flipcopy's mixer.** A new control joins the set in the playbook first, never in one app alone.

**How to apply:** this app's light/dark or GUI rung adopts both, in that rung's own session and under its own definition of done. Its screenshots are looked at in both themes, and its contrast gate runs for both. Where a task in this file plans skins, Blender GUI chrome or an app-designed theme, read it as *adopt the Freally UI kit and the hardware set from Flipcopy*.

---

## ⛔⛔ THE FLEET CURSOR — a ring and its dot, from the cursor kit (owner, 2026-10-23; every Freally app)

**Owner instructions, 2026-10-23, verbatim:** *"is there anyway to turn my mouse cursor into the circle with the dot in the middle where the dot moves to the bottom left of the circle if that's the direction your mouse is going or the top right if that's the direction your mouse is going for a cursor for all my projects for my "ENTIRE FLEET""*; *"then when you go to hover over a button the cursor gets a little bigger"*; *"then when you click somewhere with the dot, the circle gets a little smaller so it looks like you've clicked something and then goes back to its regular size"*; *"i only want it to do this where the regular cursor goes for all my apps, but for stuff like the "BPM" selector where it has the up and down arrow curosor or the "[" or "]" for the resizing of different notes for my midi features for different apps, i want those to stay like that"*; *"i want to ensure that all my apps adopt this behavior across every single app in the "Havoc Software" folder"*; and, for the roadmaps, *"i want to put it in all roadmaps for the next phase that isn't started yet across all my apps, if i haven't started an app yet, then i want it in the phase 1 section for the roadmap for those apps"*. Asked where it goes: **apps and docs sites**.

- **What:** the cursor in the app's window, and on its docs site, is a ring with a dot at its heart. The dot is the pointer's hotspot, drawn where the pointer is. The ring trails it and never lets it out, so moving down and left the dot rides in the ring's lower left, and moving up and right in its upper right. Over anything a press acts on (the hand, a button, a link, a tab, a switch) the ring grows a little; pressed, it shrinks a little, for at least 140 ms, then comes back. Mouse only; off in forced colours; reduced motion drops the trail. A still pointer costs no frames.
- ⛔ **Only the arrow and the hand.** The kit reads the cursor the page asks for under the pointer and stands in for `default`, `auto` and `pointer` alone. Every cursor that means something stays the system's, and the ring steps aside: a BPM field's or a knob's up and down (`ns-resize`), a note's `[` `]` resize edges (`ew-resize`), a splitter (`col-resize`), a crosshair, grab, the text cursor in a field, not-allowed, a drawn `url(…)` cursor. `data-cursor="native"` keeps a whole region the system's.
- ⛔ **Never the system's arrow or hand, not even for a frame** (owner, 2026-10-23, after trying it in Freally Flipcopy: *"can you redraw it faster on my app's screen, because you can see the actual regular mouse cursor for a brief second, and i want it to render the new mouse cursor as quick as possible"*; then *"ensure that every roadmap gets this fix as well so it knows exactly what it needs to do to stay consistent with this app's mouse cursor"*). The browser picks the cursor *before* the page hears the pointer move, so nothing may wait for the pointer. Cursor kit `035d0c667378` or later does all of it, and a sync brings it:
  - from `mountCursor` on, `<html>` carries `freally-cursor-on`, and keeps it when the pointer leaves the window, so its return shows the ring first, never the arrow;
  - the page's own rules that ask for `pointer` or `default` are taken over in place (`cursor: none` plus `--freally-cursor-asked: hand|arrow`, in the same place, at the same specificity and importance, so every cursor that means something still wins), and a stylesheet added later is taken before the pointer reads it;
  - the browser's own arrow and hand (buttons, form controls, labels, links) give way in `cursor.css`;
  - the ring is drawn at the pointer in the very frame it appears, and `pointerrawupdate` feeds the dot the newest position.

  What the app must do: mount it at the entry **before** the first render, as Flipcopy's `src/main.tsx` does, and ask for the arrow and the hand in a stylesheet, never an inline `style.cursor` (that one is caught a frame late). A touch or a pen hands every cursor back to the system. Flipcopy's `src/lib/cursor.test.ts` (*never the system's arrow or hand*) pins all of it.
- **Adopt it, never rebuild it:** `node "Freally Bugs/cursor-kit/sync-kit.mjs" "<web UI root>"` writes `src/cursor-kit/` and `scripts/check-cursor-kit.mjs`. The steps:
  - mount it once at the entry, outside anything scaled: `mountCursor({ reducedMotion })` and `cursor-kit/cursor.css`;
  - the gate runs in `ci:local` and `ci:linux`;
  - the copy stays byte for byte: `src/cursor-kit/** -text`, and the lint and format ignores;
  - screenshots hide it (Playwright's `stylePath`, and `NO_CURSOR` for raw ones);
  - the showcase's drawn arrow steps aside wherever the ring shows.

  `Freally Bugs/cursor-kit/README.md` has every step. Freally Flipcopy is the reference: `src/main.tsx`, `src/lib/cursor.test.ts`, `e2e/cursor.spec.ts`, `scripts/check-cursor-kit*.mjs`.
- **The docs site:** every site takes it together, in one fleet-wide site-kit sync (the kit's README, *The sites*), never one site on its own: `publish.py` refuses a site whose kit is not the source's.
- **When:** Phase 8.5 (*The Freally family look*, `docs/ROADMAP.md` Phase 17.5), as FFM-L09: the next phase not yet started, as the owner asked.

---

## ⛔⛔ TOGGLES UNDER THE POINTER — gray, white, green (owner, 2026-10-23; every Freally app)

**Owner instructions, 2026-10-23, verbatim** (after trying Freally Flipcopy's loop and autoplay toggles under the fleet cursor): *"can you ensure that these all turn green when toggled on underneath the mouse cursor, because it turns white when it is over it, but it doesn't toggle green so you can see it changing, and the same with any other app's labels that are toggled on and off"*; *"it should be white when it is off and the cursor is over it and green when it is toggled on when the cursor is over it and green when the cursor isn't over it and its toggled on and gray when its toggled off when the mouse cursor isn't over it like it normally is"*; *"ensure that is "Havoc Software" folder apps wide"*.

- **Every toggle has four looks:**

  | | pointer away | pointer over |
  |---|---|---|
  | **off** | gray, as it is (`--color-text-2` or `--color-text-3`) | white (`--color-text`) |
  | **on** | Freally green | Freally green |

- **A toggle** is anything a press switches on and off that says so (`aria-pressed`, `aria-checked`, or a `data-on` the app's CSS draws). That covers an icon toggle (loop, autoplay, a metronome), a word or chip (a tag filter, solo, mute, a fold), a segmented choice, and a star. Green is `--color-primary-ink` for a glyph, a word or a line, and `--color-primary` under `--color-on-primary` for a filled key. It is never the signal colour and never gold. The hardware set's art (the switch, the toggle key, a meter's light) draws its own lit state and stays as it is.
- ⛔ **The on rule outranks the hover rule.** That is the bug the owner saw: `.icon-button:hover:not(:disabled)` (specificity 0,3,0) beat `.icon-button--toggle[aria-pressed='true']` (0,2,0), so a toggle switched on under the pointer stayed white until the pointer left. Give every on rule its own `:hover` selector that outranks the hover, `.x[aria-pressed='true'], .x[aria-pressed='true']:hover:not(:disabled) { … }`, and give every off toggle a hover that turns it white.
- **Pinned by a test** over the app's own stylesheets, as Freally Flipcopy's `src/styles/toggles.test.ts` does. It checks that every on rule is green, and that each outranks every hover rule that can reach the same element through the classes the components put beside it. It was watched failing on the old stylesheets. Flipcopy is the reference: `src/styles/{app,copy-settings,explorer,preview,studio,pianoroll}.css`.
- **When:** Phase 8.5 (*The Freally family look*, `docs/ROADMAP.md` Phase 17.5), as FFM-L10: the next phase not yet started, as the owner asked. Beside the fleet cursor's task.

---

## ⛔ FLEET-WIDE TASKS — 2026-10-06 (the owner's, for every Freally app; schedule them into the rung that builds motion or the title)

- [ ] **TASK-F01** — **Reduce lays the title flat** (owner, 2026-10-06: *"ensure that … when you click the "Reduce" button that it actually straightens the titlebar label so that it is flat, instead of kind of tilted"*; *"add those two tasks to all my apps' roadmaps too … for all apps in the freally fleet"*): with reduced motion — the app's own *Reduce* setting, or the system's — every turning wordmark (the title in the standalone's bar, the plugin's title, the docs-site-style mark) stops **square to the viewer** (`rotateY(0)`), flat and level, never held at an angle, in light and dark. A test reads its computed transform as the identity under the app's reduce flag and under `prefers-reduced-motion`. (Freally Flipcopy: TASK-083XA.)
  Files: the app's title/wordmark stylesheet, its motion test
  Notes: reduced motion removes the motion and the tilt both.

- [ ] **TASK-F02** — **Quick turns it quicker** (owner, 2026-10-06: *"ensure that when you press the "Quick" button that it actually goes quicker instead of the same pace as normal does for the rotations"*): the app's *Speed: Quick* reaches every motion the speed governs, **the turning title included** — the speed is written on the document (`data-speed`, beside the reduce flag) and every turning or spinning thing takes a shorter duration at *Quick* (half, unless the owner picks another), its holds and easing kept. Reduced motion still wins over both speeds. A test reads the turn's duration at *Normal* and at *Quick*. (Freally Flipcopy: TASK-083XB.)
  Files: the app's motion/preferences module, its title stylesheet, its motion test
  Notes: every motion the speed scales is listed in one place, so a new animation joins the speed by using it.

---

> **⚠️ DoD amendment — 2026-07-15: every phase's Definition of Done includes a `/simplify` pass.**
> Run **`/simplify` on the full phase diff** — in unison with **`/code-review`** and
> **`/security-review`** — and apply its cleanups (reuse over duplication, no speculative
> abstraction/config, remove orphans the change created) before the phase is called done and
> before any push. Standing DoD item for **all remaining and future phases**.
> Since 2026-10-17 this pass is steps 1 and 2 of **THE PHASE CLOSEOUT** (eleven steps, just
> before *Post-stable phases*), which every phase's Definition of Done carries.

## How to read this

- **Must-Haves (`FFM-M__`)** are the stable-gate: close these across **Builds 1–3 (v0.20.0 → v0.22.0)**; **v0.22.0 is the stable release**. They are competitive table-stakes for a copy powerhouse (TeraCopy/FastCopy/Robocopy parity gaps), safety/quality gates, or small high-leverage items that would look like omissions in reviews of a "stable" release.
- **Nice-to-Haves (`FFM-N__`)** are **post-stable**: every one of them is sequenced into exactly one themed post-stable phase in the "Post-stable phases" section, each phase sized at 5–10 features and closed by a verifiable Definition of Done; the nine phases ship as **Builds 4–12** (v0.23.0 → v0.30.0, final build **v1.0.0**).
- **Constraints reaffirmed — every feature in this document satisfies all of them:**
  - **No AI/ML.** Heuristics, perceptual hashing, rolling hashes, and magic-number detection only (all with existing precedent in the app).
  - **$0 to Mike and to end users.** No paid APIs, services, certificates, or infrastructure. No GPL/LGPL dependencies — everything sketched here is implementable with the existing workspace or MIT/Apache/BSD-class crates, per the `cargo deny` allowlist (the project already swapped GPL-blocked `winfsp-sys` for MIT `winfsp_wrs`).
  - **Local-only.** Features run on-device. A small number are **LAN-only and labeled "(LAN-only, no internet)"**; they are off by default and never touch the internet. No new cloud services beyond the user's already-configured backends, no accounts, no telemetry.
  - **Solo-dev buildable**, user-mode only, no paid OS code-signing, no kernel drivers (FUSE/WinFsp precedent stands).
- Attribution format: each feature ends with *(Inspired by: X)* naming the researched competitor(s) that motivated it, or *(Freally-unique — none of the researched apps have this)*.

---

## Versioned build plan — 12 builds, one release each, ending at v1.0.0

> **Amendment 2026-07-19 (Mike):** every Must-Have and Nice-to-Have feature is grouped into
> **12 sequential builds of exactly 8 features** (within the 5–10 rule). Each build ships as its
> own release with a version bump; the **final build is v1.0.0**. This supersedes the earlier
> "tag v0.19.85 stable" target — the stable gate now closes with **Build 3 (v0.22.0)**, and the
> nine post-stable phases follow as Builds 4–12. A build ships only when its full Definition of
> Done is green (including the standing `/simplify` + `/code-review` + `/security-review` pass).

| Build | Version | Theme | Features |
|---|---|---|---|
| 1 | v0.20.0 | Copy-handler takeover, undo & safety nets | FFM-M01–M08 |
| 2 | v0.21.0 | Hashing, reports, preflight & salvage | FFM-M09–M16 |
| 3 | v0.22.0 | Scheduling, queues, portability & a11y — **stable gate closes** | FFM-M17–M24 |
| 4 | v0.23.0 | Rename, metadata & organization (Phase 1) | FFM-N01–N08 |
| 5 | v0.24.0 | Duplicates & disk insight (Phase 2) | FFM-N09–N16 |
| 6 | v0.25.0 | Compare, merge & sync power (Phase 3) | FFM-N17–N24 |
| 7 | v0.26.0 | Archives, images & device sources (Phase 4) | FFM-N25–N32 |
| 8 | v0.27.0 | Resilience, media health & integrity (Phase 5) | FFM-N33–N40 |
| 9 | v0.28.0 | Links, permissions & filesystem depth (Phase 6) | FFM-N41–N48 |
| 10 | v0.29.0 | Automation & desktop integration (Phase 7) | FFM-N49–N56 |
| 11 | v0.30.0 | LAN & device-to-device (Phase 8) | FFM-N57–N64 |
| 11.5 | v0.31.0 | The Freally family look — Blender-rendered controls, five skins in light and dark, interface sounds, the dark title bar (Phase 8.5, inserted 2026-10-01) | FFM-L01–L08 |
| 12 | **v1.0.0** | Cloud & repository power (Phase 9) | FFM-N65–N72 |

> **Amendment 2026-10-01 (Mike) — the Freally family look, before v1.0.0:** *"i want the
> buttons/skins/etc. to be universal to my apps, just like 'Freally MIDI Master', 'Freally
> Unloop', 'Freally Flipcopy' and 'Freally Oscillate' will have so that way my products are all
> aligned properly"*, *"so put that in all the other roadmaps please"* and *"before v1.0.0"*.
> One inserted build, **Build 11.5 · v0.31.0** (Phase 8.5 below, FFM-L01–L08), between v0.30.0
> and v1.0.0; no other build moves. Its eight items sit **outside** the counted Must-/Nice-to-Have
> sets. `docs/ROADMAP.md` tracks the same work as Phase 17.5 (17.5a–17.5h).

---

## Competitor research summary

Live research performed 2026-07-09 (web). Features listed are the ones **mined for this roadmap** — i.e., things Freally does not have today.

| App | What it is | Standout features mined |
|---|---|---|
| **TeraCopy 3.x/4 (RC)** | The Windows copy-dialog replacement Freally benchmarks against | Default copy handler intercepting Explorer copy/drag; confirm drag-and-drop; **LocalSend protocol receive** (new in 4); import file lists from text; multi-target move; favorite folders; saved reports/logs with hashes; checksum-file validation with "continue"; delete lists |
| **FastCopy** | Fastest classic Win32 copier | DiskMode (auto/same/diff physical-disk override); listing mode (file-list output); non-stop mode (never blocks on errors); wipe & delete; include/exclude on one line; job registration |
| **Ultracopier** | Cross-platform copy-dialog replacement | Per-copy speed limitation; session autostart (catches copies from login); resume-on-error UX |
| **FreeFileSync + RealTimeSync** | Leading free folder sync | Full pre-sync action grid with per-row overrides; content-level compare variant; destination-capability warnings; symlink handling per job; recycle-bin-first deletion |
| **GoodSync** | Commercial sync (free tier) | **Block-level delta copy**; USN-journal change detection instead of full rescan; scheduler UI; auto-run on device/network arrival; per-job speed limits |
| **SyncBackFree** | Free Windows backup/sync | Run-programs-before/after job hooks; compressed (zip) backup destinations; scheduler integration; unattended profiles |
| **Syncthing** | P2P LAN sync daemon | Per-folder ignore-pattern files (`.stignore`); LAN discovery; untrusted/receive-only modes (conceptual) |
| **rsync / rclone** | The CLI transfer gold standards | `--files-from` manifests; `check` (verify-only re-audit); `--inplace` delta; **crypt overlay with filename encryption**; `mount` for remotes; remote→remote transfers; `cleanup` (abort stale multipart uploads); `rc` local JSON-RPC control API; "file changed as we read it" guard |
| **Beyond Compare** | Folder/file compare & merge (BC-class is the bar) | Saved compare sessions; rules-based comparison (size/date/hash/byte); selective per-row folder merge; 3-pane text merge; exportable compare reports |
| **Total Commander** | Grandfather of orthodox file managers | File split/combine; print/export directory listings; directory hotlist; background transfer manager reordering; portable mode; MTP/WPD access via plugin |
| **Directory Opus** | Power-user Windows file manager | Copy-queue manipulation (reorder, run-next); undo of file operations; per-job link handling |
| **Double Commander / muCommander / Q-Dir** | Free cross-platform commanders | Built-in checksum create/verify jobs (GNU formats); internal viewers; multi-pane workflows |
| **XYplorer / OneCommander** | Modern Windows explorers | Catalog/favorites panels; recent-locations recall; quick file-type stats |
| **Files (community app)** | Modern open-source Windows file manager | First-class accessibility (keyboard-only, narrator labels); archive-transparent browsing; tags |
| **WinDirStat / WizTree / TreeSize Free** | Disk-usage analyzers | Treemap visualization; **direct NTFS MFT scan for near-instant enumeration**; top-largest-files; file-type statistics; exportable reports |
| **Czkawka / dupeGuru** | Duplicate/junk finders (Rust/GTK & Python) | Tiered duplicate detection (size → partial hash → full hash); similar-image scan; music duplicates by tags; empty folder/file finder; **bad-extension (magic-number mismatch) detection**; invalid-symlink finder; temp-file cleaner |
| **Bulk Rename Utility / Advanced Renamer / PowerRename** | Batch renamers | Regex rename with live preview + undo; EXIF/ID3 metadata tokens; counters; case ops; timestamp editing from metadata; preset libraries |
| **7-Zip / PeaZip / NanaZip** | Archivers | Copy into/out of archives without full extract; archive test; archive conversion; split/join; checksum tools |
| **OpenHashTab / HashTab** | Explorer hash property sheet | Hash any file from the shell; compare against clipboard digest; sidecar (.sfv/.md5/sum) create + verify in place |
| **Link Shell Extension** | NTFS link tooling | Create hardlinks/junctions/symlinks from the shell; link inventory; "smart copy" link awareness |
| **Unstoppable Copier / Roadkil suite** | Damaged-media salvage copiers | Per-block retry ladder with shrinking reads; skip-and-map unreadable ranges; zero-fill gaps; **resumable salvage maps**; batch salvage |
| **Carbon Copy Cloner / ChronoSync (macOS)** | Mac backup/clone tools | Task chaining (run job B after A); pre/post-task scripts; unmount/eject destination after job; sleep prevention during jobs; SafetyNet-style protective deletes |
| **DropIt** | Watch-folder automation | Pattern rules → move/copy/rename/compress/extract/delete actions; floating always-on-top drop target; scheduled folder monitoring |
| **par2 / MultiPar** | Recovery-record tools | Reed-Solomon parity volumes alongside data; verify/repair from percent-level redundancy; open PAR2 spec |
| **LocalSend** | Open-source AirDrop alternative | Open REST/HTTPS LAN transfer protocol (v2) with device discovery + PIN/TOFU trust — now consumed by TeraCopy 4 |

Primary sources: [TeraCopy changelog](https://ideas.codesector.com/changelog), [FastCopy help](https://fastcopy.jp/help/fastcopy_eng.htm), [FreeFileSync manual](https://freefilesync.org/manual.php?topic=synchronization-settings), [GoodSync block-level delta](https://help.goodsync.com/hc/en-us/articles/360002346092-How-to-achieve-block-level-delta-copy) and [features](https://www.goodsync.com/features), [rclone docs](https://rclone.org/docs/) / [bisync](https://rclone.org/bisync/) / [rc API](https://rclone.org/rc/), [Beyond Compare 4 documentation](https://documentation.help/BeyondCompare4/documentation.pdf), [Total Commander features](https://www.ghisler.com/featurel.htm), [Czkawka](https://github.com/qarmin/czkawka), [WizTree](https://www.diskanalyzer.com/), [Advanced Renamer](https://www.advancedrenamer.com/), [PowerRename](https://learn.microsoft.com/en-us/windows/powertoys/powerrename), [Link Shell Extension](https://schinagl.priv.at/nt/hardlinkshellext/linkshellextension.html), [OpenHashTab](https://github.com/namazso/OpenHashTab), [Unstoppable Copier](https://www.roadkil.net/program.php?ProgramID=29), [CCC SafetyNet](https://bombich.com/en/kb/ccc/6/protecting-data-already-on-your-destination-volume-carbon-copy-cloner-safetynet) and [pre/post actions](https://bombich.com/en/kb/ccc/5/performing-actions-before-and-after-backup-task), [DropIt](https://www.dropitproject.com/), [Syncthing docs](https://docs.syncthing.net/users/security.html), [LocalSend protocol](https://github.com/localsend/protocol), [NanaZip](https://github.com/M2Team/NanaZip), [Double Commander](https://doublecmd.sourceforge.io/), [Ultracopier](https://github.com/alphaonex86/Ultracopier).

---

## Must-Have features (stable-gate)

Close these across Builds 1–3 — one release per build of 8 features (v0.20.0, v0.21.0, v0.22.0); v0.22.0 is the stable release. 24 features.

### Build 1 — v0.20.0 (FFM-M01–M08)

**FFM-M01 — Explorer copy takeover (default copy handler).** Optional per-user shell integration that intercepts Explorer's own Ctrl+C/Ctrl+V paste and drag-drop copy/move operations and routes them into Freally's queue — TeraCopy's signature capability and the one thing reviewers will test first. Includes a "confirm drag and drop" prompt option and a one-click revert to the OS handler; Windows-only with the exception documented (macOS/Linux keep the existing context-menu + global-paste-hotkey paths, since Finder/GTK expose no equivalent hook). New delta vs the existing IExplorerCommand menu and Ctrl+Shift+V hotkey: zero-keystroke interception of the native copy verbs. *(Inspired by: TeraCopy)* **✅ Shipped 2026-07-19 (Build 1):** Settings→Shell toggles now drive the real registry state (context-menu checkbox registers/unregisters the COM classes + verbs; interception arms only when the handler class is registered, so Ctrl+C can never break; one-click "Revert to Windows copy handler"); paste-time **Copy & Paste chooser** (TeraCopy-style, all platforms) offers System copy/move (plain, unverified) vs Freally verified vs Freally replace-older, plus "More options…" into the staging dialog. The chooser confirms every intercepted/pasted batch, so the separate "confirm drag and drop" toggle was deliberately not shipped (our DelegateExecute hook cannot distinguish drag from paste; the chooser subsumes the prompt).

**FFM-M02 — Transactional undo of the last operation.** Ctrl+Z for file jobs: journaled undo of a completed copy (remove verified destinations), a move (move back, restore timestamps), or a collision-rename batch, with a preview of exactly what undo will touch and multi-level history scoped per job. The redb journal and history DB already know everything needed; today nothing exposes reversal. *(Inspired by: Directory Opus / Explorer Ctrl+Z)* **✅ Shipped 2026-07-19 (Build 1):** `undo_plan`/`undo_apply`/`undo_last_candidate` — history-driven planned reversal with a full preview modal (per-row action + ready/skip-changed/skip-missing/conflict status); copy-undo deletes only destinations that still match the recorded size + verify hash and parks them in the OS trash (`trash` crate — never a hard unlink); move-undo renames back with a cross-device fallback and refuses occupied original paths; every undo is recorded as its own `undo-copy`/`undo-move` history job (multi-level, auditable). Ctrl+Z targets the newest succeeded copy/move; an Undo button sits on every eligible history row.

**FFM-M03 — Trash-aware delete + move-to-trash safety net.** A plain "Delete to Recycle Bin/Trash" job kind (today only shred/secure-delete exists), plus two safety options: collision *Overwrite* can park the displaced file in the OS trash, and move jobs can send the verified source to trash instead of unlinking it. Uses the MIT/Apache `trash` crate; ties into FFM-M02 undo. *(Inspired by: FreeFileSync recycle-bin-first deletion / CCC SafetyNet)* **✅ Shipped 2026-07-19 (Build 1):** `trash_delete` — a plain Delete-to-Trash action (context-menu "Delete source to Trash", recorded as a `delete` history job, confirm-gated by a Settings toggle), plus the **move-source-to-trash** safety net wired into the runner's Move dispatch (verified copy first, source to trash only on success). New `SafetySettings` group (`confirm_trash_delete` on by default, `move_source_to_trash` off by default). **Deferred sub-option:** parking a *collision-overwritten* destination in the trash is a per-file freally-core engine change; the existing Phase 42 version-store already snapshots overwritten content, so no data is lost meanwhile.

**FFM-M04 — Eject / safely-remove after job.** New when-done action alongside shutdown/sleep: flush write caches, verify dismount, and safely eject the destination volume (per-queue arming fits the per-drive queue model); if open handles block ejection, name the blocking processes where the OS exposes them. *(Inspired by: Carbon Copy Cloner unmount-after-backup)* **✅ Shipped 2026-07-19 (Build 1):** `eject_volume` — flush + safe dismount of a destination's volume via the OS's own user-mode tool (`mountvol /p` on Windows, `diskutil eject` on macOS, `eject` on Linux), surfaced as a "Eject destination volume" job context-menu action; the OS error (e.g. "still in use") is reported back. Path→volume resolution helpers are unit-tested. **Deferred:** per-queue "arm eject when done" and named blocking-process listing (the eject action is per-job today).

**FFM-M05 — Automatic sleep-inhibit while jobs run.** Desktop-side wake lock for the duration of any active job (default on, setting to disable). New delta: the `SetThreadExecutionState` / `IOPMAssertionCreateWithName` / `org.freedesktop.ScreenSaver.Inhibit` glue exists in `freally-platform` for the Phase 37 PWA toggle, but nothing arms it locally when a copy is running and no phone is paired. *(Inspired by: Carbon Copy Cloner)* **✅ Shipped 2026-07-19 (Build 1):** a reference-counted `KeepAwake` coordinator (`keep_awake.rs`) armed by the runner for the lifetime of every job via an RAII guard (disarms on every exit path incl. unwind), so many concurrent jobs share one wake-lock and it releases the instant the last job ends. Independent of the mobile "keep desktop awake" toggle. Gated by `power.keep_awake_during_jobs` (default on); Settings → Power toggle.

**FFM-M06 — Content-aware collision auto-policies.** Two new collision policies: *Skip if content identical (hash), else ask/overwrite* and *Overwrite only if content differs* — the engine batch-hashes conflict pairs with the configured verify algorithm (size short-circuit first). New delta vs the existing manual per-conflict "Quick hash (SHA-256)" button: fully automatic, whole-job, policy-driven. *(Inspired by: FreeFileSync content compare / rsync `--checksum`)* **✅ Shipped 2026-07-19 (Build 1):** two new engine `CollisionPolicy` variants — `SkipIdenticalElsePrompt` ("Skip if identical, else ask") and `SkipIdenticalElseOverwrite` ("Overwrite only if content differs") — selectable in the drop dialog. Content equality is a dependency-free `files_identical` (size short-circuit, then a streamed 64 KiB byte-compare that holds no whole file in memory); any I/O error falls through to overwrite/prompt rather than silently skipping. Unit-tested against identical / byte-diff / size-diff / missing-file cases.

**FFM-M07 — Failed-file ledger + retry-failed pass.** End-of-job summary listing every failed path with error class, a one-click "Retry failed only" pass, and export of the failed set (TXT/CSV/JSON) that feeds FFM-M13 as a source manifest. New delta vs the per-file *Retry N times* error policy: recovery *after* the job, not just at failure time. *(Inspired by: TeraCopy error re-copy / Robocopy retry workflow)* **✅ Shipped 2026-07-19 (Build 1):** `job_failed_items` surfaces each failed path with its error class/message from the history DB; the History drawer shows "Retry failed" (re-enqueues only the failed sources, grouped by destination folder so each lands at its exact path, through the normal verified copy) and "Export failed" (`export_failed_items` → TXT one-path-per-line / CSV / JSON — the TXT form is directly consumable as an FFM-M13 `--files-from` manifest). Buttons appear only on rows with failures. Export renderers unit-tested (CSV quoting, TXT, JSON).

**FFM-M08 — Checksum sidecar jobs (create + verify).** First-class jobs that generate `.sfv` / `.md5` / `.sha1` / `.sha256` / `.b3` sidecars (GNU and BSD styles) for whole trees, and verify jobs triggered by dragging a sidecar onto the window — with progress, failed-line report, and history rows. New delta vs today: the CLI can only verify a single file against a GNU-style sidecar; there is no create path, no SFV, no tree scale, no GUI. *(Inspired by: OpenHashTab / TeraCopy checksum validation / Double Commander)* **✅ Shipped 2026-07-19 (Build 1):** `sidecar_create` walks a whole tree and writes a `.md5`/`.sha1`/`.sha256`/`.sha512`/`.b3`/`.sfv` sidecar in GNU, BSD-tagged, or SFV style (portable forward-slash relpaths, coreutils-compatible); a "Create checksums (SHA-256)" job context-menu action drives it. `sidecar_verify` re-hashes every referenced file relative to the sidecar's dir — **dragging a sidecar onto the window** runs a verify and shows a pass/fail result modal (bounded problem list). Both record history rows. Line-format + extension→algorithm + tree-walk helpers unit-tested.

### Build 2 — v0.21.0 (FFM-M09–M16)

**FFM-M09 — Hash inspector + clipboard compare.** A standalone hash panel and a shell-menu verb: hash any file/folder with any of the 8 algorithms, compare against a digest pasted from the clipboard, or compare two picked files — verdict UI reusing the collision dialog's Identical/Different treatment. *(Inspired by: OpenHashTab / HashTab)* **✅ Shipped 2026-07-24 (Build 2):** `hash_inspect` hashes any mix of picked files and folders (folders expand through the same tree walk FFM-M08's sidecar jobs use, capped at 2000 rows with a "truncated" notice) with any of the eight algorithms, returning a per-file digest + size + per-row error. Picking a folder and then a file inside it used to expand onto the same path twice, and the frontend keys its row list by path — a repeat made Svelte throw `each_key_duplicate` and blank the panel (found by the DoD `/code-review`); the expansion now de-duplicates the *expanded* files, not just the picked roots. `hash_parse_digest` normalizes whatever the user pastes — a bare digest, a GNU/coreutils line (`*` binary prefix included), a BSD-tagged line, or an SFV row — into lowercase hex; every row then shows the collision dialog's own **Identical / Different** treatment, and a two-file pick with nothing pasted gets a headline pair verdict instead. Reachable from a Footer → **Hash** button, from `freally --hash <paths…>`, and from a **third Explorer verb** — "Hash with Freally File Manager" (new CLSID `{A7D2C003-…}`, `HashCommand`/`HashFactory`, registered by the same Settings → Shell context-menu toggle). The hash verb deliberately does *not* travel the `--enqueue` path: hashing creates no job, so it takes its own `CliAction::Hash` and emits `hash-inspect` to the panel.

**FFM-M10 — Copy-verification certificate export.** One-click export of a completed job as a human-readable report (HTML for print/PDF-via-browser, plus CSV/JSON): per-file digests, sizes, timings, collision decisions, error ledger, engine/version details — optionally detach-signed with the existing Phase 43 ed25519 provenance key. New delta vs the CBOR provenance manifest: that is a machine-verifiable artifact needing the CLI; this is the artifact you hand a client or attach to a ticket. *(Inspired by: TeraCopy saved reports — plus signing, which none of the researched apps offer)* **✅ Shipped 2026-07-24 (Build 2):** `export_job_certificate` renders any history job — long after it ran, straight from the Phase 9 DB — as a **self-contained printable HTML** document (no scripts, no external CSS, no network references, so browser → PDF is faithful and offline), or as CSV / JSON. It carries job metadata + timings + duration, bytes, files OK/failed, the verify algorithm, the app build that produced it, and one row per file with its verify digest, size, status and error. Signing is opt-in per export: point it at a Phase 43 PKCS#8 PEM ed25519 key and it writes a detached `<report>.sig` beside the report — plain JSON carrying the SPKI public key + hex signature over the report's exact bytes, so a recipient verifies with any ed25519 tool and no Freally install. `freally-provenance` gained `sign_detached` / `verify_detached` for this (the UI crate signs through them rather than taking an `ed25519-dalek` dependency of its own). **Not included:** per-file *collision decisions* — history persists a resolved-by-skip collision only as that file's `skipped` status, which is what the ledger reports; a richer decision log would need an engine-side schema change.

**FFM-M11 — Verify-only re-audit jobs.** "Re-verify now" on any history row — and a standalone job type over any source/destination pair — that re-hashes both trees and reports drift without writing a byte. New delta: provenance verify requires a manifest written at copy time, and CLI `verify` is single-file-vs-sidecar; this needs neither. *(Inspired by: rclone `check`)* **✅ Shipped 2026-07-24 (Build 2):** `reaudit_run` walks both trees, matches them on the relative path each file holds under its own root, and reports five outcomes — matched, **differs** (with `size` vs `hash` as the reason), **missing at destination**, **only at destination**, and **unreadable**. Length is compared first, so a file whose size already diverged is reported without either side being hashed; an unreadable side is an *error*, never silently a difference. Writes nothing, and records itself as a `verify` history row. Two entry points: **Re-verify** on any history row (re-uses that job's recorded source + destination) and a **Re-verify** footer button that picks an arbitrary source/destination pair. Only drifted rows cross IPC (capped at 1000); the counts stay exact.

**FFM-M12 — Cross-filesystem filename doctor.** Preflight scan for names the destination cannot hold: reserved device names (`CON`, `NUL`, …), illegal characters, trailing dots/spaces, component/path length overflows, and case-fold collisions (two Linux files differing only by case landing on NTFS/APFS). Produces an interactive, undoable rename plan wired into the TreeDiffPreview gate. New delta vs Phase 30: that ships NFC/NFD Unicode normalization only — encoding, not legality/collision. *(Inspired by: rclone restricted-character mapping / FreeFileSync error surfacing)* **✅ Shipped 2026-07-24 (Build 2):** `filename_doctor_scan` walks the source and flags six classes against the **destination's** rule set (`windows` / `macos` / `linux` / `auto`): reserved device names (reusing Phase 30's `is_reserved_windows_name` table), illegal characters, trailing dots/spaces, over-long components, path-length overflow *judged against where the file will land*, and case-fold collisions (flagged across the whole set, since it is a property of the set and not of one name). Each row carries a suggested safe name; a pure case-collision or a depth-driven path overflow honestly offers **no** rename rather than guessing. `filename_doctor_apply` renames the accepted rows in place, refuses to clobber an existing target, rejects any "name" containing a separator, and records the batch as a `rename` history job. Surfaced as `FilenameDoctorPanel` — silent on a clean tree — inside **both** pre-copy gates: the drop-staging dialog (the gate users actually reach) and `TreeDiffPreview`. **Note:** renames land on the *source*, because Phase 30's `translate_path` is a pure library the runner never calls — there is no per-file destination-rename hook to feed today; wiring one is engine work outside M12. **Security (found by the DoD `/security-review`, fixed before commit):** `root.join(rel)` silently discards `root` when `rel` is absolute or carries a Windows drive prefix, and neither shape contains `..`, so the traversal gate alone waved them through — the module's documented containment did not actually hold, and `C:evil` as a "new name" (no separator, not `..`) escaped the same way. Apply now requires `rel` to be a purely relative path of ordinary components, requires the new name to be exactly one component, and re-asserts that both ends still sit under the scanned root. **Further bugs found by the DoD `/code-review` (xhigh):** (1) that containment gate routed the joined path back through `validate_ipc_path`, which **trims** — so `tree/notes ` resolved to the unflagged sibling `tree/notes` and renamed *that*, meaning the `trailing-dot-space` class the feature exists to fix either failed outright or corrupted the wrong file; the join is no longer re-gated, because `is_contained_relative` already subsumes the traversal check; (2) apply joined `rel` onto `root`, but for a **single-file root** — the common drop case — `collect_files` returns the file's own basename anchored at its *parent*, so every rename targeted `<file>/<file>` and failed with NotFound, making the feature inoperable for dropped files; apply now anchors exactly as `reaudit_commands::walk_root` does; (3) the panel defaulted `target` to `auto`, which resolves to the **host** OS — so a Linux host copying to an exFAT/NTFS stick skipped the reserved-name, illegal-character, trailing-dot and case-collision checks entirely and reported a clean tree. It now defaults to the strictest (`windows`) set: over-flagging is per-row declinable, under-flagging is silent. **Worth revisiting:** a destination-filesystem probe would beat a fixed default, and would let same-OS copies drop the extra noise.

**FFM-M13 — File-list import as copy source.** Accept a manifest of paths (TXT one-per-line, CSV, JSON — including FFM-M07 failed-list exports) as a job's source set, with a relative-root option to preserve structure; `--files-from` on the CLI. New delta: the TOML jobspec takes a single source root, not an arbitrary file list. *(Inspired by: TeraCopy file-list import / rsync `--files-from` / FastCopy)* **✅ Shipped 2026-07-24 (Build 2):** one parser, three shapes — TXT (one path per line, `#` comments skipped), CSV (first column, with an RFC-4180 quoted-field reader and the FFM-M07 `src,dst,error_code,error_msg` header auto-dropped), and JSON (a bare string array *or* the FFM-M07 export's array of `{src: …}` objects). `filelist_import` splits the entries into found vs **missing** — surfaced, never silently dropped, because a manifest is usually a previous run's output — and offers the deepest common ancestor as the relative root. `filelist_plan` turns the list into the jobs to enqueue: flat (one group at the destination root) or **structured**, where each file keeps its path relative to the chosen root; since the engine takes one destination root per job, structure is preserved by grouping on the relative directory and enqueueing one job per group (the same shape FFM-M07's retry-failed pass uses). A path outside the relative root falls back to the flat group rather than being dropped. **Bugs found by the DoD `/code-review` (xhigh):** (1) the CSV branch split on physical lines and reset quote state at each boundary, so an RFC-4180 field containing an embedded newline — exactly what FFM-M07's own exporter emits for a multi-line OS error — was torn apart and its tail surfaced as a bogus "missing" path; parsing is now record-oriented and carries quote state across lines (CRLF and a missing final newline covered); (2) `common_root` walked ancestors with case-sensitive `starts_with`, so a list mixing mixed-case directory components collapsed the suggested root to the drive and rebuilt the whole tree under the destination. Surfaced as **Header → Import list…**, and on the CLI as `freally --enqueue copy --files-from <manifest> --destination <dst> [--relative-to <root>]` — argv paths and a manifest compose.

**FFM-M14 — Preflight & dry-run report export.** Export the TreeDiffPreview / `plan` result as CSV/JSON/HTML: per-category rows (add/replace/skip/conflict/unchanged), bytes to transfer, collision list, filename-doctor findings — attachable to history before the job ever runs. New delta: CLI `plan --json` already emits machine events, but there is no GUI export and no human-readable artifact. *(Inspired by: Beyond Compare folder reports / rclone `--dry-run`)* **✅ Shipped 2026-07-24 (Build 2):** `export_preflight_report` composes Phase 41's tree diff with FFM-M12's filename doctor — both reused, not restated, so the paper artifact and the on-screen gates can never disagree — and writes the plan as **self-contained printable HTML**, CSV, or JSON. It carries the source/destination, byte totals (to transfer vs total), file count, every add / replace / skip / conflict / unchanged row with its reason, and every filename finding; CSV and HTML render from one shared `flat_rows` so the two formats can't drift. The HTML states plainly that **nothing has been written**. The run itself records a `preflight` history row, so a plan is attachable to history before a byte moves. Surfaced as an **Export plan** button (`PreflightReportButton`, one component) in both pre-copy gates — the drop-staging dialog and `TreeDiffPreview`. **Bugs found by the DoD `/code-review` (xhigh):** (1) the button was handed the picked destination *root*, but the engine writes each source into `destination/<basename>`, so the exported plan diffed the wrong directory and listed an already-backed-up tree as entirely new — the document a change window signs off described a different operation than the one that runs; (2) `compute_tree_diff` hard-errors unless the source is a directory, so any file-only selection failed with a raw error and produced no report at all — a single-file source now builds its own one-row plan.

**FFM-M15 — Damaged-media salvage mode v1.** Per-file salvage ladder for failing sources: shrink read sizes on error, per-block retry budgets, skip-and-map unreadable ranges, zero-fill gaps in the destination, and write a `.freally-salvage.json` gap manifest so a later run re-attempts *only* the gaps. Salvaged files are flagged distinctly in verify/reports (they are intentionally not byte-exact); never engages on healthy media. *(Inspired by: Unstoppable Copier / Roadkil)* **✅ Shipped 2026-07-24 (Build 2):** `salvage_copy` runs the full ladder per file — 1 MiB blocks, a per-block retry budget, then **binary descent** (halve, retry each half) down to a 4 KiB floor, so a single bad sector costs one 4 KiB hole instead of a megabyte. A range that still fails at the floor is skipped, **zero-filled** in the destination so every later byte keeps its true offset, and mapped; touching holes merge so a bad region is one manifest entry, not hundreds. Gaps are written to `<dest>.freally-salvage.json`, and re-running the same pair re-attempts **only those gaps** (a cooled-down drive or a second copy of the same disc costs minutes, not hours); a full recovery deletes the manifest rather than leaving litter. A resume is refused unless the manifest's recorded size *and* the destination length still match the source — stale offsets describe a different file. Salvaged output is deliberately not byte-exact, so a run with surviving gaps records its history item as **`salvaged`** with an `unreadable-ranges` error class, which is what the FFM-M10 certificate and FFM-M07 ledger then display. Explicit only (Footer → **Salvage**); a healthy copy never takes this path. **Bugs found by the DoD `/code-review` (xhigh) and fixed before release:** (1) nothing checked that `dst != src`, so pointing the save dialog back at the source truncated the only copy on the dying media *before reading it*, then read the zeros back cleanly and certified a complete recovery — now refused up front, comparing canonicalized paths so an indirect route to the same file is caught too; (2) the resume guard matched a prior manifest on **byte size alone**, ignoring the `source`/`destination` it already stores, so a second disc of identical length re-read only the first run's gap ranges and produced a silently spliced image marked byte-complete — the manifest must now name this exact pair; (3) `record_finish` hard-coded `files_ok = 1` alongside `files_failed = 1`, so a gapped one-file salvage claimed the same file both succeeded and failed, and the FFM-M10 certificate printed it. The ladder is written against `BlockReader`/`BlockWriter` traits and unit-tested against a fault-injecting fake disk — bad sectors, transient failures inside the retry budget, whole-block loss, gap-only resume, and healed media — because the failure matrix cannot be exercised on real dying hardware in CI.

**FFM-M16 — Whole-job elevated batch with consent ledger.** When a job hits many permission-denied paths, offer one elevation consent for the batch: enumerate exactly which paths the helper will touch, show the ledger for approval, run through the existing DACL-restricted single-capability helper, and append the ledger to the audit log. New delta vs the existing one-click *single-file* elevated retry. *(Freally-unique — none of the researched apps have this)* **✅ Shipped 2026-07-24 (Build 2):** `elevate_batch_ledger` enumerates exactly which paths the helper would touch — every failed item of a job whose error class is a permission denial, source *and* destination — and reports how many other failures were **excluded** because elevation cannot fix them (a full disk does not deserve a consent prompt). The UI shows that concrete list for approval. `elevate_batch_apply` then retries every pair **unprivileged first**, so denials that were fixed in the meantime cost no escalation at all, and sends only what is still denied through **one** spawn of the existing DACL-restricted, single-capability (`Capability::ElevatedRetry`) helper — the consent dialog belongs to the spawn, so a 200-file batch asks once instead of 200 times. This came from making the Phase 17d handshake driver loop (`Hello` → `GrantCapabilities` → *N* × `ElevatedRetry` → `Shutdown`); the helper already ran a request loop until `Shutdown`, so no wire-contract change was needed, and `elevated_retry` is now a one-pair wrapper over `elevated_retry_batch`. The audit log gains an `ElevationGranted` event (job + exact path count) written **before** the prompt fires — so the record shows what was asked for even if the user cancels — followed by the usual per-file records, letting an auditor reconcile the consent against what it actually authorised. A cancelled or unavailable consent leaves each row reporting the same `retry-elevated-unavailable` key the single-file path uses. **Bugs found by the DoD `/code-review` (xhigh) and fixed before release:** (1) the anti-tamper check compared only *counts*, so a duplicated submitted row kept the length intact while silently displacing a genuinely approved path out of the batch — now a set comparison that rejects repeats, extracted into a pure `reconcile_against_ledger` so the rule guarding a privileged operation is unit-tested; (2) paths were reconciled as raw wire strings but resolved through `validate_ipc_path` *after*, which trims — so a ledger path ending in whitespace passed the consent check and the helper was then handed a different file, while the audit still named the approved one; gating now happens **before** reconciliation and the gated paths are what both execute and get recorded; (3) a mid-batch helper failure discarded every response already collected, so a pipe break at file 51 of 60 reported all 60 as failed and wrote 60 `FileFailed` audit records for 50 files that were already copied — `run_handshake` now preserves what it has and marks only the remainder; (4) `ElevationGranted` recorded the post-tier-1 remainder rather than the count the user approved, leaving an auditor unable to reconcile consent against the per-file records. **Security (found by the DoD `/security-review`, fixed before commit):** the first cut let the *caller* name the src/dst pairs to escalate, which a forged WebView script could have used to hand arbitrary paths to a helper running as Administrator/root — or to swap the list between the consent dialog and execution so the user approved one set and a different set ran. `elevate_batch_apply` now re-derives the authoritative ledger from the history DB and treats the submitted list as a *selection only*: a subset is fine (the user deselected rows), a superset aborts the whole batch with `elevate-batch-ledger-mismatch`. This restores the property `commands::retry_elevated` always had — the frontend never names an elevated path.

### Build 3 — v0.22.0 (FFM-M17–M24) — closes the stable gate

**FFM-M17 — Scheduler UI.** In-app calendar/interval editor that creates, lists, edits, and removes user-level scheduled runs of saved profiles/jobspecs — installing `schtasks` tasks, LaunchAgents, or systemd user timers on the user's behalf (no admin), with next-run preview and a missed-run policy. New delta vs Phase 14d: today the CLI only renders artifacts for the user to paste in manually. *(Inspired by: GoodSync / SyncBackFree schedulers)* **✅ Shipped 2026-07-31 (Build 3):** `freally_platform::scheduler` installs the real artifact on all three hosts — a Task Scheduler task under a `\Freally\` folder created from generated Task Scheduler **XML** (not the `/SC` flag set, because the missed-run policy is `<StartWhenAvailable>`, which the flags cannot express; the XML is written UTF-16LE-with-BOM since `schtasks /XML` rejects anything else), a `~/Library/LaunchAgents/dev.freally.job.<id>.plist` loaded with `launchctl load -w`, or a `freally-<id>.service` + `.timer` pair enabled with `systemctl --user enable --now`. The missed-run policy maps to `<StartWhenAvailable>` and `Persistent=true`; launchd has **no** equivalent because it always runs a missed calendar job at wake, so `policy_is_honored()` reports that and the panel says so rather than showing a control that silently does nothing. **What a schedule runs is never caller-supplied:** the program is always `current_exe()` invoked with the already-shipped `--enqueue <verb> --files-from <manifest> --destination <dst>` CLI, so the frontend supplies a file list and a destination, never a command line — otherwise this feature would be a persistence primitive for anything that could forge one IPC call. Ids are `[a-z0-9-]{1,48}` (they become filenames and task-path components), labels and argv reject control characters outright rather than escaping them, and every path goes through the standing Phase 17e IPC gate. `schedule_list` reports the **OS's** view, so a task deleted behind the app's back shows as "Missing from the system scheduler" instead of being claimed as live. Next-run preview is a pure `next_run_after(trigger, local_secs)` — offset in, offset out, no timezone database — so the whole trigger matrix is unit-testable on any host; DST is deliberately not modelled because the OS schedulers themselves fire on local wall-clock, and predicting the one duplicated hour a year would make the preview disagree with the thing that actually runs the job.

**FFM-M18 — Queue-affinity + concurrency overrides.** Manual override when physical-drive detection is wrong: mark two volumes as the same physical device (the repo's own T:-VHDX-backed-by-C: benchmark case), force-merge or split per-drive queues, and set per-queue worker counts / HDD-mode. New delta vs the automatic `volume_id`/`st_dev` partitioning. *(Inspired by: FastCopy DiskMode auto/same/diff)* **✅ Shipped 2026-07-31 (Build 3):** one concept covers both corrections — an **affinity group is a name plus a set of path prefixes that share one queue**. Listing two prefixes in one group force-merges them (the VHDX case); giving each its own group force-splits paths the probe wrongly lumped together. `QueueRegistry::route` consults the groups **instead of** the probe for any path a group claims, because the whole premise of the override is that detection got that path wrong. Longest matching prefix wins so a nested rule beats its parent, and matching is by `Path::starts_with` (component-wise) so `/drive/AB` is never captured by a `/drive/A` group the way a string-prefix test would capture it. Bucket ids are derived from a hash of the group **name**, not its index, so reordering the list in Settings doesn't silently re-bucket a queue the user is looking at, and they carry a high-bit tag that a real Windows volume serial or Unix `st_dev` can never set. Per-group `workers` (0 = inherit the global setting, 1 = HDD-mode) is resolved from the **destination** at enqueue time, so the override actually reaches the engine's tree concurrency rather than only renaming a tab. Overrides are republished into the live registry at startup — without that, a restart would quietly drop every correction until the user reopened the pane.

**FFM-M19 — Per-job priority, reorder & queue move.** Drag to reorder pending jobs within a queue, move a single job to another drive queue, "run next", and a temporary boost that pauses sibling jobs. New delta vs Phase 45: tabs can only drag-merge *entire* queues, and F2 only serialises future enqueues. *(Inspired by: Directory Opus copy-queue control / Total Commander background transfer manager)* **⚠️ Partially shipped 2026-07-31 (Build 3), reorder & "run next" withdrawn 2026-08-02:** `boost_job` pauses only *running* siblings and **returns the exact ids it paused**, which `clear_boost(&ids)` then resumes; resuming "everything" instead would restart jobs the user had paused by hand before the boost. `QueueRegistry::move_job_to_queue` finds the source queue by searching for the job rather than trusting a caller-named queue id (a stale tab index would otherwise move a job the user never touched), preserves the job's id and control handle across the move, and **refuses any job a runner task still owns — Running *or* Paused**; a paused job's runner still holds the source queue handle, so letting it move would strand the job in a non-terminal state when `finish_ok`/`finish_fail` found no matching entry. **Reorder and "run next" were removed before release rather than shipped broken:** `enqueue_jobs` spawns a runner for every source at enqueue time and `run_job` calls `queue.start()` as its first act, so no job is ever `Pending` and queue order is display-only — both would have reported success while changing nothing the user could observe. They are worth restoring alongside a per-queue permit pool that genuinely starts jobs in queue order; that pool is the real prerequisite and is deferred to a later build. Surfaced on the job context menu as Prioritize / Stop prioritizing.

**FFM-M20 — Favorites & recent pairs.** In-app bookmark manager for sources, destinations, and source→destination pairs with labels, hotkeys, and pinned recents — surfaced in the drop dialog, pickers, and staging flows. New delta vs Phase 45 tray-pinned destinations: those are tray-menu-only and destination-only. *(Inspired by: TeraCopy favorite folders / Total Commander directory hotlist)* **✅ Shipped 2026-07-31 (Build 3):** typed bookmarks (`source` / `destination` / `pair`) with labels and optional accelerators, plus an automatically-maintained MRU ring of source→destination pairs that the panel can promote into a permanent pair in one click. Ids are minted backend-side from the label (readable in `settings.toml`, and no uuid dependency for one field) with a collision suffix, so two rapid creates can't collide on a renderer-side guess. A non-`pair` bookmark drops the destination field rather than persisting one its own kind says is meaningless. Both sides of a pair go through the Phase 17e IPC gate. **Portable-aware:** a bookmark inside the portable root is stored *relative* to it and re-absolutized on the way out, so the same stick works when it mounts as `E:` on one machine and `/media/usb` on the next; bookmarks pointing at the host's own disk stay absolute because they were never portable.

**FFM-M21 — Portable mode.** A zip-distributed build (plus `--portable` flag / marker file) that keeps settings, history, journal, and repository beside the binary, uses relative bookmark paths, skips shell registration and autostart, and falls back to an encrypted local secrets file (with an explicit warning) since no OS keychain entry should outlive the stick. *(Inspired by: Total Commander / FastCopy portable editions)* **✅ Shipped 2026-07-31 (Build 3):** `freally_settings::portable` settles the mode **once**, at startup, before anything resolves a path — decided twice and the app would read settings from one root and write them to another. Two signals: a `--portable` flag (folded in via `portable::init(bool)` rather than the app mutating its own environment, which would need an `unsafe set_var` in a crate that forbids it) or a `freally-portable.txt` marker beside the binary, which is what makes the zip build work on a double-click launch with no flag. `config_root()` / `data_root()` then resolve to `<exe-dir>/FreallyData`, and `settings.toml` + the profile store follow them. **Shipped incomplete, deliberately recorded as such:** only those two are wired. The history DB, resume journal, audit log, chunk store, scan index, thumbnail cache, drop-stack, and plugin directory still resolve `ProjectDirs` in their own crates, so a portable install *does* still leave a record of every path the user touched on the host — `data_root()` exists for exactly those call sites and wiring them is the follow-up. The roadmap line above ("keeps settings, history, journal, and repository beside the binary") is therefore **not yet fully met**; the user-facing copy was written against what the code does, not against this sentence. `allows_os_integration()` is `false` under portable mode and **shell registration, launch-at-login and saving a schedule are all refused**: each writes an absolute path into host-global state that outlives the removable volume, leaving the host with an entry pointing at a drive letter that now belongs to something else. (`schedule_save` was the one that missed this gate — it baked `current_exe()` into a Task Scheduler task or a LaunchAgent while the other two already honoured it; fixed as §2.5 of the Build 3 closeout.) Disabling still works, so a user who went portable *after* registering can clean up. `allows_os_keychain()` is likewise false — but it is a **reported capability, not an enforced policy**, and the DoD `/security-review` caught it claiming otherwise. It has no callers outside the status DTO: `freally_cloud::Credentials` still writes to the host keystore unconditionally, and the encrypted-local-file fallback this roadmap line promises does not exist. The first cut of the Settings banner told the user their credentials stayed on the stick, which would have led someone to type an S3 secret into a borrowed machine believing it left with them. The string now states the opposite — that credentials **are** written to the host keychain and to remove added remotes before handing the machine back — because describing what the code does is the only honest option until the fallback ships. Resolvers are side-effect-free — a probe from a Settings screen never litters a `FreallyData` folder next to a normal install's binary.

**FFM-M22 — Accessibility stable-gate.** Full keyboard operability (visible focus order, no traps, all modals escapable), screen-reader labels and live-region progress announcements across the queue/dialogs, and a high-contrast + reduced-motion audit — verified in RTL and all 18 locales. Today only the F2 pulse honors `prefers-reduced-motion`; nothing else is audited. *(Inspired by: Files community app's accessibility bar)* **✅ Shipped 2026-07-31 (Build 3):** the audit found real gaps, not a rubber stamp. **Escape:** nine overlays (ConflictBatchModal, PreflightModal, RestoreModal, SubsetPickerModal, and the ErrorLog / History / Library / Totals drawers) had no Escape handling at all, and the ones that did used an `onkeydown` on the dialog element plus `tabindex={-1}` — which stops working the moment focus leaves the dialog body, with no visible reason. A shared `escapeToClose` Svelte action listens on **`window`** instead, so the key works from anywhere while the overlay is mounted; it deliberately does *not* trap focus, because the stable-gate requirement is that nothing traps the keyboard and a home-grown trap is a likelier source of one than its absence. Stacked overlays close topmost-first (`stopPropagation`, and `window` listeners fire in registration order). **Reduced motion:** only the F2 pulse honored it; rather than auditing each component's transitions — and having the next one added quietly reintroduce the problem — motion is now killed globally under `prefers-reduced-motion: reduce`, at `0.01ms` rather than `0` so `transitionend` handlers still fire and nothing waits forever for an event that never comes. **Focus + contrast:** a global `:focus-visible` ring (not `:focus`, so a mouse click doesn't paint one), thickened under `prefers-contrast: more`. **Announcements:** a polite `role="status"` live region reports the running / done / failed **counts**; deliberately not the percentage, because a live region on a continuously-changing number announces over everything else the user is doing. The `sr-only` class uses clipping, not `display: none`, so the text stays available to assistive tech.

**FFM-M23 — Source-stability guard.** Re-stat each source (size/mtime) after its read pass; a mismatch flags "source changed during copy" with policy options (warn / auto re-copy / fail) and a distinct marker in reports and history — closing the torn-copy window that verify-against-running-source-hash cannot see. *(Inspired by: rsync's "file has changed as we read it" warning)* **✅ Shipped 2026-07-31 (Build 3):** `copy_file` now brackets the copy with a before/after `stat` of the source. This is the only thing in the engine that can see the tear: post-copy verify re-hashes the **current** source, so a file rewritten mid-read hashes equal to whatever bytes landed and the torn copy verifies *green* — and provenance manifests certify the same current source. The stamp is size + mtime + a platform identity signal (inode on Unix; creation time on Windows, with the NTFS file-system-tunneling caveat documented in the code, since `MetadataExt::file_index` is still nightly-only). `Warn` (the default) records `CopyEvent::SourceChanged` and keeps the bytes; `Fail` surfaces the new `CopyErrorKind::SourceChanged` / `source-changed` error class; `Recopy` copies once more and then falls back to a warning — **one** retry only, because a source under continuous write would otherwise livelock, rewriting the whole destination each pass. `Off` skips both stats so a caller that can't afford them keeps exactly the old cost. A destination flagged this way is deliberately **not** deleted: when the source is a file something else is actively writing, the partial copy is often the only rescued bytes there are. A missing stamp on either side yields "stable" rather than a failure, so a platform that can't produce metadata never turns a good copy into a failed one. Detection is proven deterministically at the stamp level and the policy matrix exhaustively by pure unit tests; there is no "race a writer against a live copy" test, because that is inherently timing-dependent and would be a flaky suite rather than a proof.

**FFM-M24 — Launch at login (background agent).** Optional user-level autostart (HKCU Run key / LaunchAgent / XDG autostart) starting minimized to tray so shell hooks, the paste hotkey, clipboard watcher, schedules, and watchers are live from login. Off by default. *(Inspired by: Ultracopier session autostart)* **✅ Shipped 2026-07-31 (Build 3):** `Settings::general::start_with_os` had been a persisted preference with **nothing behind it** since Phase 12 — a toggle that saved a boolean and did not register anything. `freally_platform::autostart` is the implementation: an `HKCU\…\CurrentVersion\Run` value, a `RunAtLoad` LaunchAgent, or an XDG `.desktop` entry, each carrying the app's own `--start-minimized` flag so a login launch lands in the tray with no window — which is the entire point, since the feature exists to make the tray, shell hooks, paste hotkey, clipboard watcher, and schedules live from login. `autostart_status()` reports what the **OS** holds rather than the stored flag, so the switch tells the truth after an entry was removed by hand or by a startup-manager tool, and settings is written only *after* the OS call succeeds so the preference can never claim a login item that was never created. Refused under portable mode with a localized reason. Registration paths are quoted per-platform (`"C:\Program Files\…" --start-minimized`, an `Exec=` with a quoted program, an XML-escaped plist argv) and every rendered form is unit-tested to carry the flag.

**Cross-cutting fix found while building Build 3 — silent settings data loss.** Adding three backend-owned settings groups (schedules, favorites, affinity) surfaced a pre-existing bug in the Settings modal's save path. `SettingsDto` models only the groups the modal renders, and `SettingsDto::into_settings()` rebuilds from `Settings::default()`; `update_settings` then carried over exactly **one** group, `eula`. Every other group absent from the DTO — pinned tray destinations, registered repositories, cloud remotes, sync pairs, backup sources, conflict profiles, chunk-store config, notification and drop-stack preferences — was silently reset to its default by an ordinary "Save" in the Settings modal. Pin a tray destination, then change your theme, and the pin was gone. `reset_settings` had the same shape, and would additionally have orphaned a Build 3 OS schedule: still installed, still firing, with nothing left in the app that knew about it. The fix is `Settings::carry_backend_owned_from`, which lives in `freally-settings` beside the group list itself (the one place a new group gets added) and is applied by `update_settings`, `reset_settings`, `save_profile` (strip — profiles are shareable, and repositories / remotes / schedules name machine-local paths and OS artifacts), and `load_profile` (carry — applying a profile must not deregister this install's OS state). Guarded by `backend_owned_groups_survive_a_wholesale_replace`, which populates every backend-owned group with a non-default value and asserts each one survives a simulated modal save.

---

## Nice-to-Have features

72 features, FFM-N01–FFM-N72. Each appears in exactly one post-stable phase below (Phase 1 = N01–N08, Phase 2 = N09–N16, … Phase 9 = N65–N72). Phases 1–9 ship as Builds 4–12 (v0.23.0 → v0.30.0; Build 12 is **v1.0.0**).

### Rename, metadata & organization (Phase 1)

**FFM-N01 — Batch-rename engine.** Find/replace, full regex with capture groups, case operations, numbering counters (start/step/padding), and slice/crop ops — with a live preview grid that validates collisions and illegal names (reusing FFM-M12 rules) before an atomic, journaled apply. *(Inspired by: PowerRename / Bulk Rename Utility)*

**FFM-N02 — Metadata rename tokens.** Tokens from EXIF (date taken, camera model), audio tags (ID3/Vorbis/FLAC via the MIT/Apache `lofty` crate), image dimensions, file times, and content-hash short codes, with a token-picker UI. New delta vs the `organize-by-exif` sample WASM plugin: engine-native, previewed, and available to renames — the plugin only proposes destination paths. *(Inspired by: Advanced Renamer)*

**FFM-N03 — Rename presets + undo journal.** Save token recipes as named presets with optional hotkeys, and revert any past rename batch from history in one click. *(Inspired by: Advanced Renamer presets / Bulk Rename Utility favourites)*

**FFM-N04 — Timestamp & attribute batch editor.** Set or shift created/modified/accessed times (including "from EXIF" and "from filename pattern"), toggle hidden/read-only/system attributes and Unix mode bits — preview-first with undo. Today Freally preserves these on copy but cannot edit them. *(Inspired by: Bulk Rename Utility timestamp tools / Advanced Renamer)*

**FFM-N05 — Per-extension/pattern routing rules on copy.** Optional per-job rules that route matching files into destination subpaths (e.g. `*.jpg → photos/{YYYY}/{MM}`) during a normal copy, previewed in TreeDiffPreview and undoable. New delta vs the sample plugin: first-class engine feature with preview, not a post-hoc hook proposal. *(Inspired by: DropIt sorting rules)*

**FFM-N06 — Directory listing & tree report export.** Export any folder tree (or a job's source set) as TXT/CSV/JSON/HTML with sizes, times, attributes, and optional hashes. New delta vs History's CSV export: that exports *jobs*, not file inventories. *(Inspired by: Total Commander print directory / TreeSize reports)*

**FFM-N07 — Extension-mismatch scan.** Magic-number vs extension audit (MIT `infer` crate — pure signature matching, no ML): finds the `.jpg` that is really a `.png`, with rename suggestions feeding FFM-N01. *(Inspired by: Czkawka "bad extensions")*

**FFM-N08 — Filename sanitization profiles.** Named character-map/transliteration profiles extending FFM-M12 — "NAS-safe", "FAT-safe", ASCII-transliterate, custom maps — selectable per destination or per job. *(Inspired by: rclone restricted-character mapping)*

### Duplicates & disk insight (Phase 2)

**FFM-N09 — Duplicate finder (tiered).** Content-duplicate scan across arbitrary folder sets using the classic tiers — size → first/last 4 KiB partial hash → full BLAKE3 — with protected-folder rules and grouped results with keep-heuristics (newest, shortest path). New delta vs Phase 38 (copy-time dedup ladder) and Phase 42 (overwrite-time image warning): a standalone audit of *existing* trees, no copy involved. *(Inspired by: Czkawka / dupeGuru)*

**FFM-N10 — Dedupe actions + undo.** Act on duplicate groups: delete-to-trash, hardlink-replace, or reflink-replace (same-volume guards enforced), or move-to-folder — journaled and undoable, trash-first by default. New delta vs Phase 38's planned pre-pass scan: that proposes dedup for a copy's destination; this operates in place on any tree. *(Inspired by: Czkawka / jdupes-style workflows)*

**FFM-N11 — Similar-image bulk scan.** Run the existing `freally-perceptual` DoubleGradient hasher across whole trees with an adjustable threshold, side-by-side compare, and resolution/size keep-heuristics. New delta vs Phase 42: today perceptual hashing fires only at overwrite time on a single pair. *(Inspired by: Czkawka similar images / dupeGuru picture mode)*

**FFM-N12 — Music duplicate scan by tags.** Group audio by normalized artist/title/album/duration from `lofty`-read tags (exact/fuzzy string rules, no fingerprinting, no ML). *(Inspired by: dupeGuru music mode)*

**FFM-N13 — Treemap + sunburst disk-usage analyzer.** Per-volume/folder visualization with drill-down, top-100 largest files, file-type statistics — and selections flow straight into copy/delete/dedupe queues. *(Inspired by: WinDirStat / WizTree / TreeSize)*

**FFM-N14 — NTFS MFT fast scan.** Near-instant enumeration by reading the NTFS MFT directly (volume handle via the existing elevated-helper seam), feeding N09/N13; standard walker everywhere else (Windows-only fast path, documented exception). *(Inspired by: WizTree)*

**FFM-N15 — Empty-folder & zero-byte cleaner.** Find nested-empty directories and 0-byte files with exclusions, preview-first removal to trash, and undo. *(Inspired by: Czkawka)*

**FFM-N16 — Junk/temp cleaner presets.** Opt-in pattern presets (`Thumbs.db`, `.DS_Store`, `~$*`, `*.tmp`, …) — all off by default, preview-first, trash-only unless the user escalates. *(Inspired by: Czkawka temporary files / DropIt rules)*

### Compare, merge & sync power (Phase 3)

**FFM-N17 — Standalone folder-compare sessions.** Two-root compare as its own workspace: rules-based equality (size+date, content hash, byte-by-byte), filters, orphan/newer/older classes, swap sides, and saved sessions. New delta vs Phase 41 tree-diff: that is a one-shot copy preflight bound to a pending job. *(Inspired by: Beyond Compare)*

**FFM-N18 — Selective merge from the compare grid.** Per-row actions in the compare view — copy left→right, right→left, delete, exclude — executed as a normal verified engine job with collision policies. *(Inspired by: Beyond Compare folder merge)*

**FFM-N19 — Text diff + 3-pane merge for sync conflicts.** Resolve `.sync-conflict-*` files with a built-in line-level diff/merge (choose hunks from either side) instead of whole-file keep-left/keep-right/keep-both. *(Inspired by: Beyond Compare text merge)*

**FFM-N20 — Snapshot-diff viewer.** Diff any two Library snapshots (added/removed/changed, byte deltas), with export via the FFM-M14 report path. New delta vs the Library: today snapshots list and restore, but cannot be compared. *(Inspired by: Beyond Compare snapshot compare; restic/Kopia diff workflows Freally already targets for migration)*

**FFM-N21 — Sync preview grid with per-row overrides.** A full pre-sync action grid (every planned propagate/delete/conflict), where the user can flip direction or exclude per row before running. New delta vs the Sync drawer: it surfaces conflicts only. *(Inspired by: FreeFileSync)*

**FFM-N22 — Per-folder ignore files (`.freallyignore`).** gitignore-style pattern files honored by the walker, sync, and compare — inheritable down the tree, overriding the per-install Settings filters. *(Inspired by: Syncthing `.stignore`)*

**FFM-N23 — Change-journal accelerated rescan.** Use the NTFS USN journal (Windows) and FSEvents event IDs (macOS) to enumerate what changed since the last sync round instead of full-tree rescans; Linux falls back to the existing walk (no persistent journal — documented exception). New delta vs live mirror: watchers only help while running; this accelerates cold starts after downtime. *(Inspired by: GoodSync USN-based detection)*

**FFM-N24 — Block-level delta overwrite.** When overwriting a large existing destination file, compute a rolling-hash diff (reusing the FastCDC chunker) and rewrite only changed ranges in place — journal-protected and fsync-ordered, with verify still asserting whole-file equality afterward. Transforms repeat VM-image/database copies to USB/NAS. *(Inspired by: GoodSync block-level delta / rsync `--inplace`)*

### Archives, images & device sources (Phase 4)

**FFM-N25 — Archive as source.** Enumerate and copy out of zip/7z/tar(.gz/.zst) without full extraction — archive entries join the source list and respect filters. Permissive crates only (`zip`, `sevenz-rust`, `tar`, `flate2`, `zstd`). New delta vs Phase 35: that is per-file stream compression, not container handling. *(Inspired by: Total Commander / 7-Zip)*

**FFM-N26 — Archive as destination.** "Copy into archive": create or append zip/7z/tar.zst as a job target, honoring collision policies inside the container and verifying via stored CRC/hash on completion. *(Inspired by: SyncBackFree compressed backups / PeaZip)*

**FFM-N27 — Archive test & salvage-extract jobs.** Integrity-test archives (CRC/hash walk) as a job type, and extract-what's-readable from damaged archives with a gap report in the FFM-M15 style. *(Inspired by: 7-Zip test / PeaZip)*

**FFM-N28 — Archive conversion.** Streamed re-pack between zip/7z/tar.zst without a full temp extraction where formats allow, preserving entry metadata. *(Inspired by: PeaZip archive conversion)*

**FFM-N29 — ISO/UDF image as source.** Read ISO 9660/Joliet/UDF images as a copy source through an in-house reader (both specs are open) — no kernel mount required. New delta vs Phase 33: mounting covers Freally's own snapshot history, not foreign disc images. *(Inspired by: Total Commander / Directory Opus ISO handling)*

**FFM-N30 — File split & join.** Split to sized parts plus a `.freally-split.json` manifest with per-part hashes; join re-verifies; plain `.001` sequences readable for interop. *(Inspired by: Total Commander split/combine)*

**FFM-N31 — MTP/PTP device support.** Phones and cameras as source/destination: Windows Portable Devices COM API on Windows, ImageCaptureCore on macOS, and consumption of existing gvfs MTP mounts on Linux (documented exception) — with per-device quirk profiles (no sparse/links, coarse timestamps) feeding the capability card. No GPL `libmtp` anywhere. *(Inspired by: Total Commander WPD plugin; Explorer/Finder parity)*

**FFM-N32 — Camera/DCIM import preset.** One-click import: date-tree routing via FFM-N05, skip-already-imported via content hash against the Library, optional verify + eject (FFM-M04) at the end. *(Inspired by: DropIt sorting + Advanced Renamer photo workflows)*

### Resilience, media health & integrity (Phase 5)

**FFM-N33 — Recovery-record sidecars.** Optional Reed-Solomon parity sidecars (configurable redundancy %) generated during copy via MIT `reed-solomon-erasure`, plus verify+repair jobs; read PAR2 where practical and publish Freally's sidecar format openly, CDR-0-style. *(Inspired by: par2 / MultiPar)*

**FFM-N34 — Salvage v2.** Reverse-direction reads, multi-pass strategies with per-device retry tuning, and salvage-map merging across sessions and source clones (two partial reads fill each other's gaps). New delta vs FFM-M15 v1. *(Inspired by: Unstoppable Copier recovery maps)*

**FFM-N35 — Network-flap auto-pause/resume.** Reachability probes on SMB/cloud endpoints mid-job: unreachable pauses the job instead of failing it, and it auto-resumes on return with a configurable grace window. New delta vs Phase 14f: that queues jobs awaiting *local volume arrival* before start; this handles live jobs losing a network target. *(Inspired by: Robocopy `/Z` restartable ethos / GoodSync auto-retry)*

**FFM-N36 — Stalled-I/O watchdog.** Per-file forward-progress watchdog (no bytes for N seconds) with skip/retry/abort policy distinct from hard errors, surfaced through the Phase 47 bottleneck badge. *(Inspired by: FastCopy non-stop mode)*

**FFM-N37 — SMART / drive-health monitor + pre-job gate.** Read-only SMART/NVMe health (reallocated/pending sectors, wear, temperature) through the existing IOCTL probe seam and elevated helper, with an optional pre-job gate that warns or blocks writes to failing media. New delta vs Phase 44 probes: those enumerate sanitize capabilities, not health. *(Freally-unique — none of the researched apps have this)*

**FFM-N38 — Read-only surface scan.** Map unreadable regions of a volume or folder before committing to a big job; results seed FFM-M15/N34 salvage planning. Never writes. *(Inspired by: Roadkil toolset)*

**FFM-N39 — Per-volume storage benchmark.** Safe, space-checked seq/random read+write profiling with temp files; results stored per volume to calibrate the topology heuristics and ETA, and shown to the user. *(Freally-unique — none of the researched apps have this)*

**FFM-N40 — Repository deep-scrub.** `freally repo check`: re-hash packs, manifests, and snapshot reachability to catch bit-rot; repair from source copies when available; schedulable via FFM-M17. New delta vs Phase 49 GC (reachability only, no content re-verification). *(Inspired by: rclone `check` / Kopia maintenance ethos)*

### Links, permissions & filesystem depth (Phase 6)

**FFM-N41 — Link manager.** Create hardlinks, junctions, and symlinks from the GUI and shell menu (relative/absolute choice), plus an inventory view of all links under a tree with their targets. New delta vs Phase 42 scaffolding: that preserves hardlink sets during copies; nothing creates or inspects links. *(Inspired by: Link Shell Extension)*

**FFM-N42 — Broken-link scanner + fixer.** Find dangling symlinks/junctions, suggest relink targets after moves via path heuristics, batch fix or remove. *(Inspired by: Czkawka invalid symlinks / Link Shell Extension)*

**FFM-N43 — Permission doctor.** Preview-first repair of unreadable/unwritable trees: take-ownership, ACL reset/inheritance repair, chmod/chown batches — executed through the elevated helper with the FFM-M16 consent ledger and audit records. *(Inspired by: Robocopy `/SECFIX` workflows, as a guided GUI)*

**FFM-N44 — Permissions-only sync.** Re-apply source ACLs/owner/xattrs onto an already-copied destination tree without rewriting data. *(Inspired by: Robocopy `/SECFIX` + `/COPY:S`)*

**FFM-N45 — Permissions & ownership report.** Export a tree's ACL/owner/mode snapshot (CSV/JSON) and drift-compare two snapshots. *(Freally-unique — none of the researched apps have this)*

**FFM-N46 — ADS & xattr inspector.** List, preview, extract, add, and strip NTFS alternate data streams and POSIX/macOS xattrs per file, with MOTW-aware warnings on stripping. New delta vs Phase 24: preservation toggles exist only as copy-time behavior; nothing inspects or edits streams. *(Freally-unique — none of the researched apps have this)*

**FFM-N47 — NTFS compress-destination job.** Post-copy WOF compression (XPRESS4K/8K/16K, LZX) applied to destination trees with a savings report — the `compact.exe` workflow as a first-class job (Windows-only, documented exception). *(Freally-unique — none of the researched apps have this)*

**FFM-N48 — Per-job link policy picker.** Choose follow / skip / preserve / materialize-as-copy for symlinks and junctions per job, with junction-loop guards surfaced. New delta vs today's single global preserve-then-degrade behavior. *(Inspired by: rsync link flags / FreeFileSync symlink handling)*

### Automation & desktop integration (Phase 7)

**FFM-N49 — Watch-folder rules engine.** Monitored folders with pattern/size/age rules mapped to actions — move/copy (verified engine jobs), rename via FFM-N01 tokens, compress via FFM-N26, delete-to-trash, enqueue-for-review — with dry-run mode and per-rule logs. New delta vs live mirror: mirror replicates a tree; this executes arbitrary rules. *(Inspired by: DropIt)*

**FFM-N50 — Job chaining & pipelines.** Run saved job B on A's success (or failure), with a simple DAG editor, abort-chain policy, and chain steps recorded in history/audit — e.g. copy → verify-only re-audit → sidecar create → eject. *(Inspired by: Carbon Copy Cloner task chaining / ChronoSync containers)*

**FFM-N51 — Clipboard queue multi-sets.** Stack successive file-copy captures as discrete named sets; paste sets individually, reorder, or batch-run with per-set destinations. New delta vs the single Drop Stack and paste hotkey (one implicit set). *(Freally-unique — none of the researched apps have this)*

**FFM-N52 — Floating drop basket.** An always-on-top mini drop target to fling files at from any app; click to open staging; baskets can pin a destination (FFM-M20 favorites). *(Inspired by: DropIt's floating target)*

**FFM-N53 — Global hotkeys for saved profiles.** Bind saved jobs/profiles to system-wide shortcuts, reusing the configurable global-shortcut plumbing that the paste hotkey already established. *(Inspired by: Total Commander user-command hotkeys)*

**FFM-N54 — Post-job command hooks.** Optional per-profile pre/post external command with environment variables (paths, status, report location) — off by default, explicit security warning, capability-style consent, audit-logged. New delta vs WASM plugins (sandboxed, no process exec) and webhooks (HTTP-only). *(Inspired by: SyncBackFree run-before/after / CCC pre- and post-task scripts)*

**FFM-N55 — Local automation API.** JSON-RPC over named pipe / UNIX domain socket (localhost-only, token-gated, off by default): enqueue, query, pause/resume, collision answers, settings read — so scripts and tiling-WM users can drive the GUI instance. New delta vs the Phase 40 broker (argv forwarding only) and `serve` (file protocols, not control). *(Inspired by: rclone `rc`)*

**FFM-N56 — Freally Sourcerer bridge.** Local IPC handshake with Havoc's search tool: Sourcerer result sets enqueue directly as copy sources (query provenance recorded in history), and Freally exposes "reveal in Sourcerer". Local IPC only. *(Freally-unique — none of the researched apps have this)*

### LAN & device-to-device (Phase 8) — every feature here is LAN-only, no internet, off by default

**FFM-N57 — LAN neighborhood browser.** Discover SMB hosts and shares via mDNS/DNS-SD + WS-Discovery (no SMB1/NetBIOS revival) and pick them as sources/destinations. (LAN-only, no internet.) *(Inspired by: Total Commander network neighborhood)*

**FFM-N58 — Desktop↔desktop LAN transfer (LocalSend-compatible).** Implement the open LocalSend v2 REST protocol for send *and* receive between Freally desktops (and any LocalSend app), with PIN/TOFU pairing and Freally's own verified, resumable transfer semantics layered on top. (LAN-only, no internet.) New delta vs the mobile PWA: that is remote *control* via a WebRTC broker, not file transfer. *(Inspired by: LocalSend / TeraCopy 4's LocalSend receive)*

**FFM-N59 — Wake-on-LAN.** Store MAC addresses for LAN targets and send magic packets before scheduled jobs, with a reachability wait. (LAN-only, no internet.) *(Inspired by: SyncBack family WoL)*

**FFM-N60 — SMB credential manager.** Per-share credentials in the OS keychain, applied for the job's duration (net-use on Windows, gio/mount helpers where present on Linux/macOS — platform exceptions documented). (LAN-only, no internet.) *(Inspired by: GoodSync / Total Commander network auth)*

**FFM-N61 — Phone↔desktop file beam.** Send/receive files over the already-paired PWA data channel (WebRTC is peer-to-peer; the broker only signals) with verify and collision policies. New delta vs Phase 37: today the PWA is control-only. *(Inspired by: LocalSend ethos / TeraCopy 4)*

**FFM-N62 — Per-job & per-remote bandwidth caps.** Override the global shaper per job, per queue, and per configured backend, with live re-apply. New delta: the Phase 21 cap is explicitly global across all in-flight jobs. *(Inspired by: Ultracopier per-copy speed limitation / GoodSync per-job limits)*

**FFM-N63 — Offline-remote queue.** Jobs targeting unreachable remotes/shares park in a "waiting on network" state with a reachability watcher and auto-start. New delta vs Phase 14f: that watches *local volume* arrival. *(Inspired by: GoodSync auto-run on connect)*

**FFM-N64 — Destination-capability preflight card.** One unified preflight matrix per destination: sparse support, ADS/xattr, link support, case sensitivity, max path/name length, max file size (FAT32 4 GiB), timestamp granularity — each risk with an action (rename plan, densify, sidecar, split). New delta vs today's scattered one-shot toasts (sparse densify, AppleDouble fallback). *(Inspired by: FreeFileSync's warning system)*

### Cloud & repository power (Phase 9)

**FFM-N65 — Mount cloud remotes.** Read-only FUSE/WinFsp mount of any configured backend with attribute/directory caching and TTLs. New delta vs Phase 33: mounting today covers only Freally's snapshot history. *(Inspired by: rclone mount)*

**FFM-N66 — Remote→remote streamed transfer.** Copy between two configured backends by streaming through the desktop with no local staging file (and use backend-native server-side copy when source and destination are the same provider). New delta vs the Phase 40 cloud-VM offload wizard, which requires deploying an external VM. *(Inspired by: rclone remote:→remote: copy)*

**FFM-N67 — Remote browser pane.** Browse configured backends (prefix-aware listing), drag objects/prefixes into the queue, and perform basic confirmed operations (rename/delete). *(Inspired by: rclone ncdu / Total Commander FTP panel ethos)*

**FFM-N68 — Cloud housekeeping.** Detect and abort stale multipart uploads, list orphaned temporary objects, and surface storage classes — manual and schedulable. *(Inspired by: rclone cleanup)*

**FFM-N69 — Encrypted remote overlay.** An rclone-crypt-style overlay on any backend: age-based content encryption plus deterministic filename encryption so listings leak nothing. New delta vs Phase 35: age encrypts content only; names remain cleartext. *(Inspired by: rclone crypt)*

**FFM-N70 — Repository replicate-to-drive.** Incremental repo→repo replication onto an external drive in CDR-0 layout with end-to-end verification and a safe-eject handoff (FFM-M04). New delta vs Phase 50 export/migrate: those are one-shot format conversions, not repeatable verified replication. *(Inspired by: rclone sync + Kopia replication workflows)*

**FFM-N71 — Repository repack/compaction.** Rewrite partially-dead packs to reclaim space after GC, with space-goal and time-budget knobs. New delta vs Phase 49 GC, which by design only deletes *wholly* dead pack files. *(Inspired by: Kopia/Borg compaction — already Freally's migration targets)*

**FFM-N72 — Retention simulator.** A what-if panel for retention policies (Last-N, age, GFS): which versions/snapshots would be dropped, projected bytes reclaimed, and a keep/drop timeline — before committing the policy. *(Freally-unique — none of the researched apps have this)*

---

## ⛔ THE PHASE CLOSEOUT — the same eleven steps, after every phase

> *"can you ensure that all 11 closeout steps are in all of my other apps for Freally across the fleet's repos, and i mean every app?"* — the owner, 2026-10-17, verbatim.

Every phase below (and every build after them) closes with these eleven steps, in this order, **on top of** its own Definition of Done. File Manager is a desktop app with no plugin format, so nothing is ever written into a plugin folder. It has no root `package.json`: its commands are `node scripts/…`, `cargo run -p xtask --release -- …` and `pnpm` inside `apps/freally-ui`. The house rules behind them: one commit per phase, `[skip ci]` on every commit and no GitHub run (owner, 2026-10-02: *"ensure that you commit and push 'Freally File Manager', 'Freally Teleprompt', 'Freally Capture', and 'Freally Sourcerer' with [skip ci] and ensure no CI runs"*), and the Standing Per-Phase Rules of the build-prompts guides.

1. **`/simplify` on the full phase diff — fix everything it finds** (the 2026-07-15 DoD amendment: reuse over duplication, no speculative abstraction or config, remove orphans the change created).
2. **`/code-review` + `/security-review`, run together with step 1 — fix every bug they surface, each with a test watched failing first** (standing owner permission to fix without asking).
3. **Version the rung, and update all the docs and the docs site** — **before** CI, because CI's gates read them (`xtask i18n-lint`, the site check). The version in the workspace `Cargo.toml`, `apps/freally-ui/src-tauri/tauri.conf.json`, `apps/freally-ui/package.json` and the packaging manifests `docs/RELEASE_CHECKLIST.md` § 2 lists, with `node scripts/version.mjs set X.Y.Z` (not in the repo yet; until it is, by hand from that list); this file's ✅ Shipped notes and `docs/ROADMAP.md`'s ticks; `docs/CHANGELOG.md` (Keep-a-Changelog, `[Unreleased]`); `README.md`, `docs/ARCHITECTURE.md`, `docs/SECURITY.md` when the threat model changed, `EULA.md` if behaviour changed, `Live-To-Do-List.md`, and the module docs (`//!`) of every new or changed crate; every new Fluent key in all 18 `locales/<code>/freally.ftl` (machine drafts marked `# MT` and listed in `docs/I18N_TODO.md`); `docs/documentation.html` current (the docs hub rule); and the docs site — the public changelog `scripts/site/changelog.md` and its 18 languages in `docs/i18n/changelog/`, `docs/ladder.json`, the pages and the search index, rebuilt by `node scripts/build-docs-site.mjs`.
4. **Local CI green (Windows, self-hosted)** — `node scripts/ci-local.mjs`: fmt, `xtask i18n-lint`, clippy `-D warnings`, the unfiltered `cargo test --workspace` (the phase's smoke test `tests/smoke/phase_NN_<name>.rs` with it, its output pasted into the closeout record), `cargo deny` and `cargo audit` (where installed), the Tauri debug build and the site gates. Then the UI gates `ci-local.mjs` does not run: `pnpm --dir apps/freally-ui check`, `test:unit` and Playwright `test:e2e`.
5. **Linux CI green (self-hosted, Docker Desktop)** — the `docker/linux-parity` harness (`docker build -t freally-linux-parity:latest docker/linux-parity`, then `docker run … bash /work/docker/linux-parity/run-parity.sh`, as its README gives it), so `cfg(unix)` code is compiled and run. **After** step 4, never beside it (16 GB laptop: check other sessions and free RAM first).
6. **The release app installed where it is used** — the release build (`pnpm tauri build` in `apps/freally-ui`) installed from its own installer, with one UAC prompt (an elevated PowerShell step) that first removes every older copy of File Manager. The UAC click is the owner's; when no one is there to press it, it waits on `Live-To-Do-List.md`. This is the copy the owner tests before any download is posted (2026-10-09). The install script, `node scripts/install-app.mjs`, is not in the repo yet; until it is, the step is done by hand and the record says so.
7. **Commit and push with `[skip ci]`** — one Conventional-Commits commit for the phase (`feat(phase-NN): <title> [skip ci]`, with its `Smoke-Test:` line), then `git pull --rebase origin main` and `git push origin main`; never `--force` or `--no-verify`. Confirm `gh repo view --json visibility` still says `PRIVATE`.
8. **Tag the phase's version and push the tag** — `git tag -a vX.Y.Z -m "vX.Y.Z — <title> [skip ci]"` and `git push origin vX.Y.Z` (annotated, not GPG-signed, until `GPG_SIGNING_KEY` is wired per `docs/SIGNING_UPGRADE.md`). `release.yml` and `visual-smoke.yml` still list a `v*.*.*` tag trigger in the file: after the push, confirm with `gh run list` that nothing started, and never dispatch either.
9. **Local release builds for the tag, kept off GitHub** — `cargo run -p xtask --release -- release` (the free-first packaging path, on this machine). No GitHub release, no `release.yml` run, no winget, Chocolatey, Homebrew, Flathub or AUR upload: no installer is ever public (owner, 2026-10-09), and downloads come only through Polar, once the owner says.
10. **Clean `target/`** — afterwards only the release app and its installer are left; the script deletes nothing if either is missing. `node scripts/clean-target.mjs` is not in the repo yet; until it is, the step is done by hand and the record says so.
11. **Close the phase on paper** — the phase's closeout record under its Definition of Done (every step with its evidence; a step not run says so, and why), and a ✅ Shipped note on each feature, as Builds 1–3 have; the build-plan row and `docs/ladder.json`; the handoff for the next session (a gitignored `BUILD<N>-HANDOFF.md` at the repo root, like `BUILD3-HANDOFF.md`); the session memory; the owner's checks on `Live-To-Do-List.md`. The docs site is **published only on the owner's word**: from `Freally Bugs`, `.venv\Scripts\python publish.py --dry`, its exact file list checked first (`docs/` here also holds private, gitignored Markdown — `ROADMAP.md`, `RELEASE_CHECKLIST.md`, `SECURITY.md`, `I18N_TODO.md`, `CHANGELOG.md` — and none of it may be in the list), then `.venv\Scripts\python publish.py`. **Never claim a step you did not run.**

⛔ **The release app, end to end, at every closeout** (owner, 2026-10-24; FFM-L11, `docs/ROADMAP.md` 17.5k): once it is built, `pnpm --dir apps/freally-ui test:e2e:app` runs at every closeout as a step of its own after step 4's UI gates, owner's word or not, and it runs **the whole app leg**: every feature of the entire app on the release build, never only the phase's new ones, every benchmark within its threshold. And every task that adds or changes a feature adds or updates that feature's app-leg spec (and its benchmark, where speed matters) and its coverage-list entry in the same task; a task isn't done until its feature has an app-leg spec.

**Nothing is closed until step 11.**

Builds closed before 2026-10-17 had no numbered closeout: they followed the seven Standing Per-Phase Rules and the 2026-07-15 amendment. Their review pass is steps 1 and 2 here; their rules 1–3 (docs, CHANGELOG, 18 languages) are step 3; rules 4–5 (smoke test, green build) are step 4; rules 6–7 (commit, push) are step 7. Steps 5, 6, 8, 9, 10 and 11 had no counterpart there.

---

## Post-stable phases

Nine themed post-stable phases (suggested internal numbering: Phase 53–61). Each phase contains 5–10 Nice-to-Have features — every FFM-N appears in exactly one phase — and ends with a Definition of Done. Ordering front-loads the highest user-visible payoff (organization + duplicates) and defers the deepest engine/protocol work. Each phase is one versioned build (see the build plan): Phase 1 = Build 4 (v0.23.0), advancing one minor version per phase to Phase 8 = Build 11 (v0.30.0); Phase 9 = Build 12 ships **v1.0.0**.

### Phase 1 — Rename, metadata & organization toolkit (FFM-N01–N08) — Build 4 · v0.23.0

- FFM-N01 Batch-rename engine
- FFM-N02 Metadata rename tokens (EXIF/audio tags)
- FFM-N03 Rename presets + undo journal
- FFM-N04 Timestamp & attribute batch editor
- FFM-N05 Per-extension/pattern routing rules on copy
- FFM-N06 Directory listing & tree report export
- FFM-N07 Extension-mismatch scan
- FFM-N08 Filename sanitization profiles

### Definition of Done — Phase 1

Closed by **THE PHASE CLOSEOUT, all eleven steps, in order** (§ THE PHASE CLOSEOUT, above), plus these ten items of its own:

1. All eight features implemented on Windows + macOS + Linux (no platform exceptions expected in this phase); behavior parity documented.
2. Unit/integration suites green workspace-wide, including new per-feature tests (regex/counter rename matrix, EXIF/tag token extraction fixtures, timestamp-shift round-trips, routing-rule preview vs apply equivalence, `infer` mismatch corpus).
3. Byte-exactness and verify invariants preserved where the copy path is touched: routing rules (N05) change destination *paths* only — copied bytes still hash-verify; renames never rewrite content.
4. Every rename/edit batch is preview-first, atomic, journaled, and reverting a batch restores names/timestamps/attributes exactly (round-trip test).
5. Manual smoke on Windows 11, macOS, and Ubuntu per new QA-checklist section rows.
6. `xtask bench-ci` throughput within the agreed budget vs the committed baseline (rename/report code must not slow the copy hot path).
7. Docs + CHANGELOG updated; all new Fluent keys land in all 18 locales (EN authoritative, MT drafts flagged); `xtask i18n-lint` passes.
8. No new network calls anywhere in this phase.
9. `cargo deny check` passes; new crates (`lofty`, `infer`, EXIF reader) are MIT/Apache/BSD-class and listed in the phase notes.
10. Settings defaults sane: routing rules and sanitization profiles off by default; nothing renames without an explicit apply.

### Phase 2 — Duplicates & disk insight (FFM-N09–N16) — Build 5 · v0.24.0

- FFM-N09 Duplicate finder (tiered)
- FFM-N10 Dedupe actions + undo
- FFM-N11 Similar-image bulk scan
- FFM-N12 Music duplicate scan by tags
- FFM-N13 Treemap + sunburst disk-usage analyzer
- FFM-N14 NTFS MFT fast scan
- FFM-N15 Empty-folder & zero-byte cleaner
- FFM-N16 Junk/temp cleaner presets

### Definition of Done — Phase 2

Closed by **THE PHASE CLOSEOUT, all eleven steps, in order** (§ THE PHASE CLOSEOUT, above), plus these ten items of its own:

1. All features implemented Win+macOS+Linux, with the N14 MFT fast path Windows-only as a documented exception (other platforms use the standard walker).
2. Tests green incl. new per-feature suites: duplicate-tier correctness on seeded corpora (hash-collision-free grouping), MFT-scan vs walker parity on a fixture volume, treemap aggregation totals equal `du`-style ground truth, empty-folder nesting cases.
3. Destructive-action invariant: every dedupe/cleaner action is preview-first, defaults to trash (never permanent), honors protected-folder rules, and is undoable — enforced by tests.
4. Verify invariants untouched: hardlink/reflink-replace actions re-hash both sides as identical before replacing, and same-volume guards are tested.
5. Manual smoke on all three OSes, including a ≥1 M-file scan staying within the documented memory envelope (Phase 19a scanner discipline).
6. Throughput regression suite within budget vs baseline; MFT scan benchmarked and documented vs the standard walker.
7. Docs + CHANGELOG + 18-locale i18n keys updated; i18n-lint passes.
8. No new network calls in this phase.
9. `cargo deny` license policy passes (no GPL/LGPL; treemap/scan code is in-house).
10. Settings defaults sane: junk presets all off by default; similar-image threshold defaults to the established `SIMILARITY_DEFAULT_THRESHOLD`.

### Phase 3 — Compare, merge & sync power (FFM-N17–N24) — Build 6 · v0.25.0

- FFM-N17 Standalone folder-compare sessions
- FFM-N18 Selective merge from the compare grid
- FFM-N19 Text diff + 3-pane merge for sync conflicts
- FFM-N20 Snapshot-diff viewer
- FFM-N21 Sync preview grid with per-row overrides
- FFM-N22 Per-folder ignore files (`.freallyignore`)
- FFM-N23 Change-journal accelerated rescan
- FFM-N24 Block-level delta overwrite

### Definition of Done — Phase 3

Closed by **THE PHASE CLOSEOUT, all eleven steps, in order** (§ THE PHASE CLOSEOUT, above), plus these ten items of its own:

1. Implemented Win+macOS+Linux; N23 documented exceptions stated (USN on Windows, FSEvents on macOS, Linux falls back to full walk).
2. Tests green incl. new suites: compare-rule truth tables (size/date vs hash vs byte), merge-grid actions produce byte-identical results to equivalent manual jobs, 3-pane merge output fixtures, `.freallyignore` precedence/inheritance matrix, USN catch-up vs full-rescan equivalence on a mutation script.
3. **Byte-exactness invariant for N24 proven:** after a delta overwrite, the destination's full-file hash equals the source's across the 8 verify algorithms, including sparse and >4 GiB fixtures; power-cut simulation mid-delta recovers via journal without corruption.
4. Sync safety preserved: per-row overrides can never produce a silent destructive resolution; vector-clock conflict semantics and `.sync-conflict` preservation still hold (regression-tested).
5. Manual smoke on 3 OSes, including one real two-machine SMB sync pair exercise.
6. Throughput suite within budget; N24 shows measured wins on the repeat-VM-image workload and no regression on cold copies.
7. Docs + CHANGELOG + 18-locale keys updated; i18n-lint passes.
8. No new network calls; N23/N24 operate purely on local/remote paths already configured.
9. `cargo deny` passes (diff/merge implemented in-house or via permissive crates such as `similar`).
10. Defaults sane: delta overwrite opt-in per job/profile at introduction; ignore files honored only when the feature toggle is on.

### Phase 4 — Archives, images & device sources (FFM-N25–N32) — Build 7 · v0.26.0

- FFM-N25 Archive as source
- FFM-N26 Archive as destination
- FFM-N27 Archive test & salvage-extract jobs
- FFM-N28 Archive conversion
- FFM-N29 ISO/UDF image as source
- FFM-N30 File split & join
- FFM-N31 MTP/PTP device support
- FFM-N32 Camera/DCIM import preset

### Definition of Done — Phase 4

Closed by **THE PHASE CLOSEOUT, all eleven steps, in order** (§ THE PHASE CLOSEOUT, above), plus these ten items of its own:

1. Implemented Win+macOS+Linux with documented exceptions: N31 uses WPD (Windows) / ImageCaptureCore (macOS) / gvfs-mount consumption (Linux).
2. Tests green incl. new suites: archive round-trip (copy in → copy out → hash-identical) across zip/7z/tar.zst, damaged-archive salvage fixtures, ISO 9660/Joliet/UDF fixture reads, split/join manifest round-trips incl. `.001` interop.
3. Verify invariants: everything extracted or joined re-verifies byte-exact against recorded hashes; archive-destination jobs verify entries via stored CRC/hash before reporting success.
4. Metadata rules honored: entry timestamps/attributes preserved where the container supports them; capability card (later N64) notes archive limits — interim toasts documented.
5. Manual smoke on 3 OSes including at least one real Android MTP device and one camera/SD import.
6. Throughput suite within budget vs baseline (archive code paths must not affect plain-copy hot path).
7. Docs + CHANGELOG + 18-locale keys updated; i18n-lint passes.
8. No new network calls in this phase.
9. `cargo deny` passes: `zip`/`sevenz-rust`/`tar` are permissive; **no `libmtp` (LGPL)** — platform APIs only; ISO reader in-house.
10. Defaults sane: archive-as-destination and DCIM preset are explicit user choices; device quirk profiles default conservative.

### Phase 5 — Resilience, media health & integrity (FFM-N33–N40) — Build 8 · v0.27.0

- FFM-N33 Recovery-record sidecars
- FFM-N34 Salvage v2
- FFM-N35 Network-flap auto-pause/resume
- FFM-N36 Stalled-I/O watchdog
- FFM-N37 SMART / drive-health monitor + pre-job gate
- FFM-N38 Read-only surface scan
- FFM-N39 Per-volume storage benchmark
- FFM-N40 Repository deep-scrub

### Definition of Done — Phase 5

Closed by **THE PHASE CLOSEOUT, all eleven steps, in order** (§ THE PHASE CLOSEOUT, above), plus these ten items of its own:

1. Implemented Win+macOS+Linux; SMART/NVMe probe exceptions documented per platform (helper-mediated where privilege is required).
2. Tests green incl. new suites: RS sidecar repair restores injected corruption up to the configured redundancy; salvage-map merge unions gaps correctly; watchdog triggers on synthetic stalls without false-firing on slow-but-progressing media; repo-scrub detects a flipped bit in a pack fixture.
3. Read-only guarantees enforced by tests: N37/N38/N39 never write to the probed volume outside the benchmark's own temp files (which are space-checked and cleaned even on abort); salvage never writes to the source.
4. Verify semantics honest: salvaged files are always flagged non-byte-exact in UI, reports, history, and audit; recovery-repaired files re-verify byte-exact and say so.
5. Manual smoke on 3 OSes plus one deliberately-flaky USB medium exercising salvage v2 and surface scan.
6. Throughput suite within budget; watchdog and probes add no measurable hot-path overhead (guarded by bench assertions).
7. Docs + CHANGELOG + 18-locale keys updated; sidecar format published in `docs/spec/` alongside CDR-0; i18n-lint passes.
8. No new network calls; N35 probes only hosts already named in the job.
9. `cargo deny` passes (`reed-solomon-erasure` MIT; SMART via in-house IOCTLs, **no GPL smartmontools linkage**).
10. Defaults sane: health gate warns (never blocks) by default; benchmark manual-only; scrub scheduled off by default.

### Phase 6 — Links, permissions & filesystem depth (FFM-N41–N48) — Build 9 · v0.28.0

- FFM-N41 Link manager
- FFM-N42 Broken-link scanner + fixer
- FFM-N43 Permission doctor
- FFM-N44 Permissions-only sync
- FFM-N45 Permissions & ownership report
- FFM-N46 ADS & xattr inspector
- FFM-N47 NTFS compress-destination job
- FFM-N48 Per-job link policy picker

### Definition of Done — Phase 6

Closed by **THE PHASE CLOSEOUT, all eleven steps, in order** (§ THE PHASE CLOSEOUT, above), plus these ten items of its own:

1. Implemented Win+macOS+Linux with documented exceptions: junctions/ADS/WOF-compress (N47) are Windows-only; xattr paths cover macOS/Linux.
2. Tests green incl. new suites: link create/inspect round-trips per type, broken-link fixtures with relink suggestions, ACL reset preview-vs-apply equivalence, permissions-only sync leaves data bytes untouched (hash-identical before/after), WOF-compressed trees re-verify byte-exact on read.
3. Privilege invariant: every elevated action flows through the existing DACL-restricted helper with the FFM-M16 consent ledger and lands in the audit log — no silent elevation (tested).
4. Verify invariants: N47 compression is transparent-read (hashes unchanged); N48 policies produce exactly the documented link materialization per mode.
5. Manual smoke on 3 OSes including a Windows→Linux tree with links, ACLs, and ADS exercising the inspector and doctor.
6. Throughput suite within budget vs baseline.
7. Docs + CHANGELOG + 18-locale keys updated; i18n-lint passes; MOTW-strip warnings reviewed for security wording.
8. No new network calls in this phase.
9. `cargo deny` passes; all link/ACL work via `windows-rs`/libc in `freally-platform` with `// SAFETY:` discipline intact.
10. Defaults sane: doctor and strip operations preview-first; per-job link policy defaults to the current global behavior.

### Phase 7 — Automation & desktop integration (FFM-N49–N56) — Build 10 · v0.29.0

- FFM-N49 Watch-folder rules engine
- FFM-N50 Job chaining & pipelines
- FFM-N51 Clipboard queue multi-sets
- FFM-N52 Floating drop basket
- FFM-N53 Global hotkeys for saved profiles
- FFM-N54 Post-job command hooks
- FFM-N55 Local automation API
- FFM-N56 Freally Sourcerer bridge

### Definition of Done — Phase 7

Closed by **THE PHASE CLOSEOUT, all eleven steps, in order** (§ THE PHASE CLOSEOUT, above), plus these ten items of its own:

1. Implemented Win+macOS+Linux (hotkey/tray/basket differences documented per desktop environment).
2. Tests green incl. new suites: rules-engine pattern matrix with dry-run parity (dry-run predicts exactly what apply does), chain DAG execution incl. failure branches, automation-API contract tests (schema-stable JSON-RPC), hook env-var injection fixtures.
3. Safety invariants: watch-folder actions are verified engine jobs honoring collision policies; chains stop on failure by default; hooks and the API are off by default, consent-gated, and audit-logged (tested).
4. Automation API is localhost/named-pipe/UDS only with token auth; a negative test proves no TCP listener exists unless explicitly enabled.
5. Byte-exactness untouched: automation only *orchestrates* the existing verified engine paths.
6. Manual smoke on 3 OSes: a DropIt-style sort rule, a copy→re-audit→eject chain, a Sourcerer round-trip (or documented stub if Sourcerer's IPC isn't released yet).
7. Throughput suite within budget vs baseline.
8. Docs + CHANGELOG + 18-locale keys updated; i18n-lint passes; API schema documented in `docs/`.
9. `cargo deny` passes; no new network-facing crates.
10. Defaults sane: every Phase 7 surface (rules, hooks, API, hotkeys, autolaunch interplay) ships disabled until the user turns it on.

### Phase 8 — LAN & device-to-device (FFM-N57–N64) — Build 11 · v0.30.0 — all LAN-only, no internet

- FFM-N57 LAN neighborhood browser
- FFM-N58 Desktop↔desktop LAN transfer (LocalSend-compatible)
- FFM-N59 Wake-on-LAN
- FFM-N60 SMB credential manager
- FFM-N61 Phone↔desktop file beam
- FFM-N62 Per-job & per-remote bandwidth caps
- FFM-N63 Offline-remote queue
- FFM-N64 Destination-capability preflight card

### Definition of Done — Phase 8

Closed by **THE PHASE CLOSEOUT, all eleven steps, in order** (§ THE PHASE CLOSEOUT, above), plus these ten items of its own:

1. Implemented Win+macOS+Linux; credential-manager platform exceptions documented (net-use vs gio/mount availability).
2. Tests green incl. new suites: LocalSend v2 protocol conformance against recorded fixtures (send + receive), discovery parses mDNS/WS-D announcements safely (fuzzed), capability-card matrix per FS fixture (FAT32 4 GiB guard, case sensitivity, timestamp granularity), shaper override precedence tests.
3. Network posture proven: every feature is **off by default**, LAN-scoped (link-local/mDNS/private ranges), and labeled "(LAN-only, no internet)" in UI; a negative test asserts zero WAN destinations and zero new calls when features are off.
4. Transfer integrity: N58/N61 transfers hash-verify end-to-end with Freally's verify vocabulary; interrupted transfers resume; pairing requires explicit user confirmation both sides.
5. Secrets discipline: N60 credentials live only in the OS keychain, never in settings/logs (grep-tested like the Phase 37 pass).
6. Manual smoke on 3 OSes including one real two-machine LocalSend exchange (Freally↔Freally and Freally↔LocalSend app) and one NAS wake+copy.
7. Throughput suite within budget vs baseline; per-job caps accurate to the GCRA tolerance established in Phase 21.
8. Docs + CHANGELOG + 18-locale keys updated; i18n-lint passes.
9. `cargo deny` passes (mDNS/WoL via permissive crates such as `mdns-sd`; LocalSend protocol implemented in-house against the open spec).
10. Defaults sane: discovery, beam, and WoL all opt-in; capability card informational by default with per-risk actions.

### Phase 8.5 — The Freally family look (FFM-L01–L17) — Build 11.5 · v0.31.0 — inserted 2026-10-01

Inserted by Mike on 2026-10-01 (*"before v1.0.0"*; the amendment under the build plan quotes him in full), **outside** the counted Must-/Nice-to-Have sets. File Manager looks, presses and sounds like the rest of the Freally family. **One set, eight apps:** the Blender scenes, their renders and the interface sounds are made **once**, in the Freally playbook (`C:\Users\miken\Desktop\Havoc Software\Freally\`, the renders from its `blender/` folder), and all eight Freally apps — Flipcopy, MIDI Master, Oscillate, Unloop, Sourcerer, Teleprompt, File Manager and Capture — ship **the same files to the same specs**, held byte for byte by a gate, so the products stay aligned. Freally Flipcopy specified the design (TASK-082A, TASK-083I, TASK-083S, TASK-083W); Freally MIDI Master (Phase 6.5), Freally Oscillate (Phase 10.5, v0.6.5) and Freally Unloop (Phase 5.5, v0.6.5) carry the same rung, and whoever reaches it first makes the shared files; Freally Oscillate's mixer is the style. The instrument library the audio apps share is audio-only and not part of this. Build steps: `docs/ROADMAP.md` Phase 17.5 (17.5a–17.5h).

- FFM-L01 The family's command buttons
- FFM-L02 Rendered switches, sliders and knobs
- FFM-L03 Five skins, each in light and dark, plus Plain
- FFM-L04 Theme choice: System, Dark, Light
- FFM-L05 Settings → Appearance
- FFM-L06 Interface sounds
- FFM-L07 The dark, title-less title bar
- FFM-L08 One set in all eight apps, held byte for byte
- FFM-L09 The fleet cursor: a ring and its dot, from `Freally Bugs/cursor-kit` (owner, 2026-10-23; `docs/ROADMAP.md` 17.5i). ⛔ Kit `035d0c667378` or later, so the system's arrow and hand never show, not even for a frame (*Never the system's arrow or hand, not even for a frame* in the section above): mount it at the entry before the first render, and ask for the arrow and the hand in stylesheets, never in an inline style. ✅ Done 2026-11-16 (`7089967`).
- FFM-L10 Toggles under the pointer: gray, white, green (owner, 2026-10-23; `docs/ROADMAP.md` 17.5j). Off: gray. Off under the pointer: white. On: Freally green, under the pointer or not. Every on rule outranks every hover rule, pinned by a test, as Freally Flipcopy's `src/styles/toggles.test.ts` does. ✅ Done 2026-11-16 (`4d4eec0`).
- FFM-L11 THE RELEASE APP, END TO END: the release app driven through every feature, with benchmarks (owner, 2026-10-24; `docs/ROADMAP.md` 17.5k). `pnpm --dir apps/freally-ui test:e2e:app` builds the release app (the real IPC, never the mock), starts it on a scratch profile over fixture trees and drives the real window over WebView2's CDP, as Freally Flipcopy's `scripts/e2e-app.mjs` does: a spec per feature, a coverage list that fails on any feature with no spec, and benchmarks against thresholds (copy and verify throughput against `xtask bench-ci`'s baseline, a 10 000-file job with the UI responsive, start-up). ⛔ From here on, every build that adds or changes a feature adds or updates that feature's app-leg spec (and its benchmark, where speed matters) and its coverage-list entry with it, and isn't done without them; ⛔ every closeout runs the whole app leg, every feature of the entire app, never only the build's new ones.
- FFM-L12 THE FLEET DISPLAY: every drawing lit, smooth and crisp, from `Freally Bugs/plot-kit` (owner, 2026-11-16: *"can you ensure that all my apps (including Freally MIDI Master) have this look and feel, this is PHENOMENAL!"*; *"including "Freally Sourcerer", "Freally File Manager", etc."*; to this app's session: *"ensure it looks as crisp and clean as this: …display-AFTER-dark"*; `docs/ROADMAP.md` 17.5o). The progress ring and bars, the Header's diagnostics sparkline, the Totals drawer's chart and kinds bar, the Library drawer's sparkline and the Sanitize tab's progress on the kit's one pen: shapes filled with light, monotone curves that never overshoot, 1 px lines on whole device pixels, a calibrated grid with mono figures, a glass screen, nothing drawn before the data arrives, both themes. ⛔ The kit's `core/`, `plot.css` and `svelte/` synced into `apps/freally-ui/src/plot-kit/` and held by `check-plot-kit.mjs`; never copied by hand, never edited here. A before/after picture of each surface for the owner. ✅ Done 2026-11-16 (`a280ab8`, `c4e0c98`).
- FFM-L13 THE REAL HARDWARE: meters and every piece rendered art can make real, from the shared Blender set (owner, 2026-11-16: *"can you ensure that all my meters and anything else that can use blender to look and feel "ULTRA-REALISTIC" can do so within these apps, across the entire fleet?"*; `docs/ROADMAP.md` 17.5p). The screen glass and bezel, a lamp for a job's state, a level ladder where the app shows a level; layers the page lights, never a baked reading. ⛔ Waits for the pieces in `Freally/renders/hardware/`; never rendered or retouched here.
- FFM-L14 The app copies as fast as its benchmark says (owner, 2026-11-16: *"the benchmarks are lying on my machine where they once said that they were copying a lot of files fast, they no longer are"*; `docs/ROADMAP.md` 17.5q). The benchmarks timed the bare engine; the app added, per copied file, a history row flushed to the medium and four events to the window. The history on a write-ahead log with batched rows, the runner's events gathered and throttled, and a benchmark of the app's own path held against the engine's. ✅ Done 2026-11-16 (`51d4406`, `33ff2a3`): the app 1.6× robocopy on every tree.
- FFM-L15 History and activity rows keyed by file (found 2026-11-16; `docs/ROADMAP.md` 17.5r): with several files copying at once a history row, a verify digest or a done tick could land on the wrong file. ✅ Done 2026-11-16 (`51d4406`).
- FFM-L16 `Live-To-Do-List.md` for quality assurance (owner, 2026-11-16: *"only things that need human touch should be my tasks"*; `docs/ROADMAP.md` 17.5m, part 5, in the `v1.0.0` RC closeout): every row a CDP spec proves ticked, the rest labeled *needs you*, *needs you watching* or *another OS*, the first two at the top.
- FFM-L17 THE OWNER'S GUIDED PASS (owner, 2026-11-16: *"it sets up everything for me and all i have to do is watch and only do human intervention when i absolutely have to and moves on to the next step only after i press an ok button"*; `docs/ROADMAP.md` 17.5m, part 6, in the `v1.0.0` RC closeout; Freally Oscillate's TASK-533A): `--guided-test` on the release app, watch mode the default, OK moves on, the Live-To-Do updated after every row.

**FFM-L01 — The family's command buttons.** Every command button — Add files and folders, Import list, Pause/Resume/Cancel all, the drop-staging dialog's Copy and Move, every modal's actions — is the Blender-rendered button for the active theme and skin, with the pressed sequence on press and release (the cap travels down, its shadow tightens, a short light ring blooms from where it was struck); reduced motion keeps the press and drops the bloom; each stays a real `<button>` with its focus ring, keys and accessible name. *(Freally family — Flipcopy TASK-083I)*

**FFM-L02 — Rendered switches, sliders and knobs.** Every on/off setting is the set's rendered switch over a native checkbox (`role="switch"`); any slider or knob File Manager gains is the shared render through one component (a knob keeps MIDI Master's behaviour), never a second style. Values and labels are drawn live, never baked into a render; 1× and 2× renders, crisp at every DPR. If the playbook's set has no switch or slider, it is added there once, for every app. *(Freally family — playbook `10` and `11`)*

**FFM-L03 — Five skins, each in light and dark, plus Plain.** A raised, modern chassis per skin (the family's working names *Brushed Steel, Black Anodized, Copper, Carbon Fibre, Walnut & Brass* — Mike's to rename), nine-sliced to the main window at any size from its 960 × 420 minimum and to the tray Drop Stack, never distorted, each setting its own tokens; *Plain* has no chassis; Windows high-contrast / `forced-colors` still wins over every skin. *(Freally family — Flipcopy TASK-083S)*

**FFM-L04 — Theme choice: System, Dark, Light.** Today the theme only follows the OS; the user picks System (the default, today's behaviour), Dark or Light, and every skin has both. A test holds every text-on-surface pair to WCAG AA in every theme × skin. *(Freally family)*

**FFM-L05 — Settings → Appearance.** A new Settings tab: Theme and Skin, each previewed as a swatch from its own art, switched live with no reload and no flash of the other ground, kept per machine in `freally-settings` (in portable mode, beside the binary with the rest — FFM-M21); an unknown value loads System and *Plain*. *(Freally family — Flipcopy TASK-083V)*

**FFM-L06 — Interface sounds.** The family's short synthesized sounds for every modal opening and closing and every drawer shown and hidden — each exactly as long as its animation (one timing table, `motion.json`, copied from the playbook; every WAV held to its move within 5 ms by a test) — and a short tick under reduced motion. File Manager has no pop-out panels, so the pop-out and pop-in sounds ship unplayed. On by default, with their own switch and volume, kept per machine; Web Audio only, bundled with the app, no network; never in the CLI, `freally serve`, the shell extensions or the helper; a sound never delays a job. *(Freally family — Flipcopy TASK-082A)*

**FFM-L07 — The dark, title-less title bar.** The native caption follows the theme — dark in dark mode, painted the active skin's ground on Windows 11 (DWM caption colour), light in light mode, re-applied live — and draws no title, because the family's turning wordmark is the title: File Manager has none today, so its Header takes Freally MIDI Master's, ported to Svelte number for number and held by a test. The taskbar and Alt-Tab keep the name; the tray Drop Stack follows the same rule. *(Freally family — Flipcopy TASK-083W)*

**FFM-L08 — One set in all eight apps, held byte for byte.** `xtask family-art` copies the playbook's renders, skins and sounds into the app under the same names as every other app's, and `xtask family-art --check` holds them to the playbook's manifests byte for byte (watched red by one changed byte; against the committed manifests everywhere, and the playbook too where it is present). If none of the other apps has made the playbook's scenes and sounds when this build starts, File Manager makes them there once, exactly as MIDI Master's TASK-223 specifies — never a File-Manager-only set. *(Freally family)*

### Definition of Done — Phase 8.5

Closed by **THE PHASE CLOSEOUT, all eleven steps, in order** (§ THE PHASE CLOSEOUT, above), plus these ten items of its own:

1. Implemented on Windows + macOS + Linux; caption exceptions documented (the caption colour is Windows 11's DWM; macOS hides the title; Linux gets what GTK honours), with a `Live-To-Do-List.md` row for each thing the platform will not let us force.
2. Tests green incl. new suites: the shared-art and sound gate (every file against its manifest, watched red), every WAV's length against `motion.json` within 5 ms, the wordmark's numbers against MIDI Master's, WCAG AA contrast in every theme × skin, and the smoke test `tests/smoke/phase_17_5_family_look.rs`.
3. Byte-exactness and verify invariants untouched: no copy, move, verify or shred path changes; a theme or skin switch mid-job changes nothing about the job, and a sound never delays one.
4. Accessibility holds (FFM-M22): every rendered control keeps its native element, focus ring, keys and accessible name; reduced motion keeps the press and drops the bloom; RTL (Arabic) correct.
5. Every theme × skin seen: Playwright screenshots of the main window, every modal and drawer, Settings → Appearance and a pressed button at DPR 1 and 2, **looked at**; manual smoke on Windows 11, macOS and Ubuntu, the sounds listened to.
6. `xtask bench-ci` throughput within budget vs the committed baseline (the look never touches the copy hot path); only the active skin's art loads.
7. Docs + CHANGELOG updated; new Fluent keys in all 18 locales (EN authoritative, MT drafts flagged); `xtask i18n-lint` passes; the docs site's screenshots retaken where the look changed (owner-made material only).
8. No new network calls: every render and sound ships inside the app.
9. `cargo deny check` passes; no new crate expected, any addition permissive-only; the standing `/simplify` + `/code-review` + `/security-review` pass is clean.
10. Defaults sane: Theme System and Skin *Plain* until the user chooses; interface sounds on by default (the family's rule) with their own switch and volume.

### Phase 9 — Cloud & repository power (FFM-N65–N72) — Build 12 · v1.0.0

- FFM-N65 Mount cloud remotes
- FFM-N66 Remote→remote streamed transfer
- FFM-N67 Remote browser pane
- FFM-N68 Cloud housekeeping
- FFM-N69 Encrypted remote overlay
- FFM-N70 Repository replicate-to-drive
- FFM-N71 Repository repack/compaction
- FFM-N72 Retention simulator

### Definition of Done — Phase 9

Closed by **THE PHASE CLOSEOUT, all eleven steps, in order** (§ THE PHASE CLOSEOUT, above), plus these ten items of its own:

1. Implemented Win+macOS+Linux; mount exceptions documented (FUSE vs WinFsp feature flags, as Phase 33 established).
2. Tests green incl. new suites: overlay encrypt/decrypt round-trips with deterministic filename mapping, remote→remote streams hash-verified end-to-end, repack preserves every reachable chunk (reachability set identical pre/post), replicate-to-drive incremental runs converge and verify, retention simulator predictions exactly match subsequent policy application on fixtures.
3. Repository safety: repack and replicate honor the exclusive/concurrent lease model so GC/record races remain impossible (concurrency tests); a simulated power-cut mid-repack leaves the repo readable.
4. No new cloud services: everything targets backends the user already configured; no accounts, no telemetry; housekeeping only touches the user's own buckets after preview.
5. Verify invariants: restored/replicated data re-verifies byte-exact; overlay-encrypted objects round-trip to byte-identical plaintext (age compatibility maintained).
6. Manual smoke on 3 OSes including one real S3-class backend and one external-drive replicate + eject cycle.
7. Throughput suite within budget vs baseline; mount read paths meet the Phase 33 chunk-streaming memory discipline.
8. Docs + CHANGELOG + 18-locale keys updated; CDR-0 spec addendum for replication layout if needed; i18n-lint passes.
9. `cargo deny` passes; zero new dependencies preferred (OpenDAL + existing crypto/chunk crates), any additions permissive-only.
10. Defaults sane: recording/housekeeping/repack all opt-in; simulator is read-only by construction.

---

## Backlog — unscheduled UX ideas

_Parked 2026-07-18 (Mike) for future scheduling. These sit **outside** the counted Must-/Nice-to-Have sets and phase totals below — promote one into a numbered phase (and `product-roadmap.md`) when it's picked up._

- **Modal background-blur (IObit-style).** When any modal or dialog opens, softly blur and dim the rest of the app behind it while the dialog stays crisp on top, so attention lands on the active dialog and the window reads as layered and modern. Implement once in the shared modal shell so every dialog inherits it; honor reduced-transparency / reduced-motion preferences and ship both light- and dark-theme backdrops. A suite-wide consistency goal across the Freally apps. **✅ Implemented 2026-07-19:** one global `.backdrop` rule in `App.svelte` (6px backdrop-filter, reduced-transparency fallback); every modal overlay carries the `backdrop` class (RestoreModal + RepositoryWizard normalized onto it), topmost-dialog-stays-crisp stacking by construction.

## Coverage check

- **Must-Haves:** FFM-M01–FFM-M24 → **24 features** (within the 20–30 band).
- **Nice-to-Haves:** FFM-N01–FFM-N72 → **72 features** (within the 60–85 band).
- **Grand total:** 24 + 72 = **96 features** (within the required 85–120). No duplicate IDs; numbering is contiguous.
- **Phases:** **9 post-stable phases**, each containing exactly **8 features** (within the 5–10 rule), each ending with a **Definition of Done** of 10 verifiable items, closed by THE PHASE CLOSEOUT's eleven steps (2026-10-17), the 10 covering: 3-OS implementation or documented exceptions; green unit/integration tests including new per-feature tests; byte-exactness/verify invariants where the copy path is touched; manual smoke on Windows/macOS/Linux; throughput-regression budget vs baseline; docs + CHANGELOG + 18-locale i18n updates; no new network calls (or opt-in, off by default); cargo-deny license policy; sane settings defaults.
- **Phase membership (every FFM-N in exactly one phase):** Phase 1 = N01–N08 · Phase 2 = N09–N16 · Phase 3 = N17–N24 · Phase 4 = N25–N32 · Phase 5 = N33–N40 · Phase 6 = N41–N48 · Phase 7 = N49–N56 · Phase 8 = N57–N64 · Phase 9 = N65–N72. (72/72 assigned, none twice.)
- **Builds & versions:** 12 versioned builds of exactly 8 features each (within the 5–10 rule): Builds 1–3 = Must-Haves (v0.20.0 / v0.21.0 / v0.22.0 — the stable gate closes at v0.22.0); Builds 4–12 = post-stable Phases 1–9 (v0.23.0 → v0.30.0, final build **v1.0.0**). One release + one version bump per build.
- **Inserted rung (2026-10-01, Mike):** Build 11.5 · v0.31.0 — Phase 8.5, the Freally family look, FFM-L01–L08 — sits **outside** the counted sets: the totals above (24 + 72 = 96) and the 12 counted builds are unchanged, and v1.0.0 stays the final build. It ships the Freally playbook's shared renders and sounds, the same files and specs as the other seven Freally apps.
- **Constraints reaffirmed:** no AI/ML anywhere (perceptual/rolling hashes and magic numbers only); **$0** to developer and users — no paid APIs/services/certs/infra, no GPL/LGPL dependencies (cargo-deny allowlist enforced in every phase DoD); **local-only** — the only networked additions are user-invoked LAN features explicitly labeled "(LAN-only, no internet)" and off by default, plus operations against the user's own already-configured backends; no accounts, no telemetry; solo-dev buildable, user-mode, no paid signing.
- **Novelty audit:** every feature was checked against the README master inventory, COMPETITOR-TEST.md, and the QA checklist; where a feature extends an existing subsystem (e.g., M05/M06/M11/M12/M14/M16–M20, N02/N05/N09–N11, N20/N21/N23, N35, N40/N41, N46/N48, N51, N54/N55, N61–N65, N69–N71), the new delta versus the shipped behavior is stated in its description.
