app-name = Freally File Manager v1.1.0
window-title = Freally File Manager v1.1.0
shred-ssd-advisory = Waarschuwing: dit doel staat op een SSD. Meerdere overschrijfdoorgangen wissen flashgeheugen niet betrouwbaar, omdat wear-leveling en over-provisioning gegevens onder het logische blokadres vandaan verplaatsen. Gebruik voor solid-state media liever ATA SECURE ERASE, NVMe Format met Secure Erase of volledige-schijfversleuteling met een weggegooide sleutel.

# Global aggregate states (header pill)
state-idle = Inactief
state-copying = Bezig met kopiëren
state-verifying = Bezig met verifiëren
job-copying-percent = Kopiëren { $percent }
job-verifying-percent = Controleren { $percent }
job-items-from = { $count } items uit { $folder }
state-paused = Gepauzeerd
state-error = Fout

# Per-job states (row badge)
state-pending = In wachtrij
state-running = Actief
state-cancelled = Geannuleerd
state-succeeded = Voltooid
state-failed = Mislukt

# Actions
action-pause = Pauzeren
action-resume = Hervatten
action-cancel = Annuleren
action-pause-all = Alle taken pauzeren
action-resume-all = Alle taken hervatten
action-cancel-all = Alle taken annuleren
action-close = Sluiten
action-reveal = Tonen in map
action-add-files = Bestanden toevoegen
action-add-folders = Mappen toevoegen

# Phase 13d — activity feed
activity-title = Activiteit
activity-follow = Automatisch scrollen
activity-show-label = Tonen
activity-show-all = Alle items
activity-follow-hint = Het bestand dat wordt gekopieerd in beeld houden
activity-clear = Activiteitenlijst wissen
activity-empty = Nog geen bestandsactiviteit.
activity-after-done = Wanneer klaar:
activity-keep-open = App geopend houden
activity-close-app = App sluiten
activity-shutdown = Pc afsluiten
activity-logoff = Afmelden
activity-sleep = Slaapstand

# Phase 14 — preflight free-space dialog
preflight-block-title = Onvoldoende ruimte op de bestemming
preflight-warn-title = Weinig ruimte op de bestemming
preflight-unknown-title = Vrije ruimte kon niet worden bepaald
preflight-unknown-body = De bron is te groot om snel te meten of het bestemmingsvolume reageerde niet. Je kunt doorgaan; de ruimtebewaking van de engine stopt het kopiëren netjes als de ruimte opraakt.
preflight-required = Vereist
preflight-free = Vrij
preflight-reserve = Reserve
preflight-shortfall = Tekort
preflight-continue = Toch doorgaan
preflight-pick-subset = Selecteer wat je wilt kopiëren…
collision-modal-overwrite-older = Alleen oudere overschrijven

# Phase 14e — subset picker
subset-title = Kies welke bronnen je wilt kopiëren
subset-subtitle = De volledige selectie past niet op de bestemming. Vink de items aan die je wilt kopiëren; de rest blijft achter.
subset-loading = Groottes meten…
subset-too-large = te groot om te tellen
subset-budget = Beschikbaar
subset-remaining = Resterend
subset-confirm = Selectie kopiëren
history-rerun-hint = Deze kopie opnieuw uitvoeren — scant elk bestand in de bronstructuur opnieuw
history-clear-all = Alles wissen
history-clear-all-confirm = Klik nogmaals om te bevestigen
history-clear-all-hint = Verwijder elke geschiedenisregel. Vereist een tweede klik ter bevestiging.
toast-history-cleared = Geschiedenis gewist ({ $count } regels verwijderd)

# Phase 15 — source-list ordering in the drop staging dialog
drop-dialog-sort-label = Volgorde:
sort-custom = Aangepast
sort-name-asc = Naam A → Z (bestanden eerst)
sort-name-desc = Naam Z → A (bestanden eerst)
sort-size-asc = Grootte kleinste eerst (bestanden eerst)
sort-size-desc = Grootte grootste eerst (bestanden eerst)
sort-reorder = Herordenen
sort-move-top = Naar boven verplaatsen
sort-move-up = Omhoog verplaatsen
sort-move-down = Omlaag verplaatsen
sort-move-bottom = Naar onder verplaatsen

# Phase 16 — sort preset names for the Activity list (shorter
# wording than the DropStagingDialog variants; the Activity list
# is files-only so the "(files first)" suffix isn't relevant).
sort-name-asc-simple = Naam A → Z
sort-name-desc-simple = Naam Z → A
sort-size-asc-simple = Grootte kleinste eerst
sort-size-desc-simple = Grootte grootste eerst
activity-sort-locked = Sorteren is uitgeschakeld terwijl een kopie loopt. Pauzeer of wacht tot deze klaar is en wijzig dan de volgorde.

# Phase 17 — collision-policy picker in the DropStagingDialog
drop-dialog-collision-label = Als een bestand al bestaat:
collision-policy-keep-both = Beide behouden (nieuwe kopie hernoemen naar _2, _3, …)
collision-policy-skip = Nieuwe kopie overslaan
collision-policy-overwrite = Bestaand bestand overschrijven
collision-policy-overwrite-if-newer = Alleen overschrijven als nieuwer
collision-policy-prompt = Elke keer vragen

# Phase 18 — progress labels on the DropStagingDialog Start button
drop-dialog-busy-checking = Vrije ruimte controleren…
drop-dialog-busy-enumerating = Bestanden tellen…
drop-dialog-busy-starting = Kopiëren starten…
toast-enumeration-deferred = Bronstructuur is groot — vooraf opstellen van bestandslijst wordt overgeslagen; regels verschijnen terwijl de engine ze verwerkt.

# Context menu (per-row right-click)
menu-pause = Pauzeren
menu-resume = Hervatten
menu-cancel = Annuleren
menu-remove = Uit wachtrij verwijderen
menu-reveal-source = Bron tonen in map
menu-reveal-destination = Bestemming tonen in map

# Header / toolbar
header-eta-label = Geschatte resterende tijd
header-toolbar-label = Algemene besturing

# Footer
footer-queued = actieve taken
footer-total-bytes = onderweg
footer-errors = fouten
footer-history = Geschiedenis

# Empty state
empty-title = Sleep bestanden of mappen hierheen om te kopiëren
empty-hint = Sleep items op het venster. We vragen om een bestemming en plaatsen dan één taak per bron in de wachtrij.
empty-region-label = Takenlijst

# Details drawer
details-drawer-label = Taakdetails
details-source = Bron
details-destination = Bestemming
details-state = Status
details-bytes = Bytes
details-files = Bestanden
details-speed = Snelheid
details-eta = Resterende tijd
details-error = Fout

# Drop dialog
drop-dialog-title = Gesleepte items overdragen
drop-dialog-subtitle = { $count } item(s) klaar om over te dragen. Kies een bestemmingsmap om te beginnen.
drop-dialog-mode = Bewerking
drop-dialog-copy = Kopiëren
drop-dialog-move = Verplaatsen
drop-dialog-pick-destination = Bestemming kiezen
drop-dialog-change-destination = Bestemming wijzigen
drop-dialog-start-copy = Kopiëren starten
drop-dialog-start-move = Verplaatsen starten

# ETA placeholders
eta-calculating = berekenen…
eta-unknown = onbekend

# Toast messages
toast-job-done = Overdracht voltooid
toast-copy-queued = Kopie in wachtrij
toast-move-queued = Verplaatsing in wachtrij
toast-error-resolved = Fout opgelost
toast-collision-resolved = Conflict opgelost
toast-elevated-unavailable = Opnieuw proberen met verhoogde rechten komt in fase 17 — nog niet beschikbaar
toast-clipboard-files-detected = Bestanden op klembord — druk op je plaksneltoets om te kopiëren via Freally File Manager
toast-clipboard-no-files = Klembord bevat geen bestanden om te plakken
toast-error-log-exported = Foutenlogboek geëxporteerd

# Error modal (Phase 8)
error-modal-title = Een overdracht is mislukt
error-modal-retry = Opnieuw proberen
error-modal-retry-elevated = Opnieuw proberen met verhoogde rechten
error-modal-skip = Overslaan
error-modal-skip-all-kind = Alle fouten van dit soort overslaan
error-modal-abort = Alles afbreken
error-modal-path-label = Pad
error-modal-code-label = Code
error-drawer-pending-count = Meer fouten in wachtrij
error-drawer-toggle = Inklappen of uitklappen

# Error-kind labels (Phase 8). Source of truth — engine maps each
# `CopyErrorKind` to one of these keys via `localized_key()`.
err-not-found = Bestand niet gevonden
err-permission-denied = Toegang geweigerd
err-disk-full = Bestemmingsschijf is vol
err-interrupted = Bewerking onderbroken
err-verify-failed = Verificatie na kopiëren mislukt
err-path-escape = Pad geweigerd — bevat segmenten naar de bovenliggende map (..) of ongeldige bytes
err-path-too-long = Pad te lang voor Windows (meer dan 259 tekens)
err-path-invalid-encoding = Pad geweigerd — tekenreeks bevat ongeldige UTF-8 / vervangingstekens
err-helper-invalid-json = Bevoegde helper ontving onjuist gevormde JSON; dit verzoek wordt genegeerd
err-helper-grant-out-of-band = GrantCapabilities moet door de run-loop van de helper worden afgehandeld, niet door de stateless handler
err-helper-root-proof = De bevoorrechte helper kon niet aantonen dat hij als root draait en is daarom niet gebruikt
err-randomness-unavailable = Generator voor willekeurige getallen van het besturingssysteem is mislukt; kan geen sessie-id aanmaken
err-sparseness-mismatch = Sparse-indeling kon niet worden behouden op de bestemming
err-io-other = Onbekende I/O-fout

# Collision modal (Phase 8)
collision-modal-title = Bestand bestaat al
collision-modal-overwrite = Overschrijven
collision-modal-overwrite-if-newer = Overschrijven als nieuwer
collision-modal-skip = Overslaan
collision-modal-keep-both = Beide behouden
collision-modal-rename = Hernoemen…
collision-modal-apply-to-all = Op alles toepassen
collision-modal-source = Bron
collision-modal-destination = Bestemming
collision-modal-size = Grootte
collision-modal-modified = Gewijzigd
collision-modal-hash-check = Snelle hash (SHA-256)
collision-modal-hash-computing = Berekenen…
collision-modal-hash-identical = Identiek
collision-modal-hash-different = Verschillend
collision-modal-rename-placeholder = Nieuwe bestandsnaam
collision-modal-confirm-rename = Hernoemen

# Error log drawer (Phase 8)
error-log-title = Foutenlogboek
error-log-empty = Geen fouten gelogd
error-log-export-csv = CSV exporteren
error-log-export-txt = Tekst exporteren
error-log-clear = Logboek wissen
error-log-col-time = Tijd
error-log-col-job = Taak
error-log-col-path = Pad
error-log-col-code = Code
error-log-col-message = Bericht
error-log-col-resolution = Oplossing

# History drawer (Phase 9)
history-title = Geschiedenis
history-empty = Nog geen taken vastgelegd
history-unavailable = Kopieergeschiedenis is niet beschikbaar. De app kon de SQLite-opslag bij het opstarten niet openen.
history-filter-any = alle
history-filter-kind = Soort
history-filter-status = Status
history-filter-text = Zoeken
history-refresh = Vernieuwen
history-export-csv = CSV exporteren
history-purge-30 = Ouder dan 30 dagen wissen
history-rerun = Opnieuw uitvoeren
history-detail-open = Details
history-detail-title = Taakdetails
history-detail-empty = Geen items vastgelegd
history-col-date = Datum
history-col-kind = Soort
history-col-src = Bron
history-col-dst = Bestemming
history-col-files = Bestanden
history-col-size = Grootte
history-col-status = Status
history-col-duration = Duur
history-col-error = Fout
toast-history-exported = Geschiedenis geëxporteerd
toast-history-rerun-queued = Opnieuw uitvoeren in wachtrij

# Totals drawer (Phase 10)
footer-totals = Totalen
totals-title = Totalen
totals-loading = Totalen laden…
totals-card-bytes = Totaal aantal gekopieerde bytes
totals-card-files = Bestanden
totals-card-jobs = Taken
totals-card-avg-rate = Gemiddelde doorvoer
totals-errors = fouten
totals-spark-title = Laatste 30 dagen
# MT
totals-window-bytes = Gekopieerd
totals-window-busiest = Drukste dag
totals-kinds-title = Op soort
totals-saved-title = Bespaarde tijd (geschat)
totals-saved-note = Geschat ten opzichte van een standaard bestandsbeheerder die dezelfde werklast kopieert.
totals-reset = Statistieken resetten
totals-reset-confirm = Dit verwijdert elke opgeslagen taak en elk item. Doorgaan?
totals-reset-confirm-yes = Ja, resetten
toast-totals-reset = Statistieken gereset

# Phase 11a — i18n core: surface remaining user-visible strings so
# every string on a main-window screen flows through Fluent.

# Header language switcher (temporary placement — folds into
# Settings → General in Phase 12).
header-language-label = Taal
header-language-title = Taal wijzigen

# Job-kind labels. History filter, Totals breakdown, and history
# rows all map wire-format `kind` strings to these labels.
kind-copy = Kopiëren
kind-move = Verplaatsen
kind-delete = Verwijderen
kind-secure-delete = Veilig verwijderen
# MT
kind-verify = Verifiëren

# History status labels. Distinct from `state-*` because the
# history wire format uses plain `running`/`succeeded`/... rather
# than the live `JobState` enum the queue exposes.
status-running = Actief
status-succeeded = Geslaagd
status-failed = Mislukt
status-cancelled = Geannuleerd
# Per-item status (not job-level): `ok` / `skipped` are only
# reachable from the history detail view.
status-ok = OK
status-skipped = Overgeslagen

# History drawer: search field placeholder + purge toast.
history-search-placeholder = /pad
toast-history-purged = { $count } taken ouder dan 30 dagen gewist

# User-facing command-layer validation errors. The Rust side
# returns these keys when input is missing; the toast layer looks
# them up rather than showing the raw English.
err-source-required = Er is ten minste één bronpad vereist.
err-destination-empty = Bestemmingspad is leeg.
err-source-empty = Bronpad is leeg.

# Localised duration formatting for the Totals drawer and ETA
# fields. `{ $ms }`, `{ $s }`, `{ $m }`, `{ $h }` are integer
# placeables — the formatter passes pre-computed values in.
duration-lt-1s = < 1s
duration-ms = { $ms } ms
duration-seconds = { $s }s
duration-minutes-seconds = { $m }m { $s }s
duration-hours-minutes = { $h }u { $m }m
duration-zero = 0s

# Rate unit. Appended to a formatted byte size. Some languages
# render this with a leading space ("Ko/s"); keep it translatable
# even though the SI-derived "/s" is near-universal.
rate-unit-per-second = { $size }/s

# Phase 11b — Settings modal skeleton. Phase 12 expanded this into a
# full six-tab preferences window; the `settings-phase-12-hint` key
# is retired in favour of `settings-tab-profiles` + concrete labels.
settings-title = Instellingen
settings-tab-general = Algemeen
settings-tab-appearance = Weergave
settings-section-language = Taal
settings-phase-12-hint = Meer instellingen (thema, standaardwaarden voor overdracht, verificatiealgoritme, profielen) komen in fase 12.

# Phase 12 — full Settings window keys. Grouped by tab so the
# human-review pass can pick one section at a time. Every field
# label and every option label that the user will actually read
# has its own key; dynamic wire values (enum discriminants like
# "auto" / "prefer") stay untranslated on the wire.

settings-loading = Instellingen laden…
settings-tab-transfer = Overdracht
settings-tab-filters = Filters
settings-tab-shell = Shell
settings-tab-advanced = Geavanceerd
settings-tab-updater = Updates
settings-tab-profiles = Profielen

# Opt-in anonymous bug reporting (Havoc standard)
# MT
settings-tab-bugreport = Een bug melden

# Phase 51 — end-to-end encrypted collaboration
# MT
settings-tab-collab = Samenwerking
collab-intro = Gedeelde bestanden worden versleuteld zodat alleen de personen in deze lijst ze kunnen openen. Ieder houdt de eigen sleutel; er is geen gedeeld wachtwoord.
collab-forward-only = Iemand verwijderen verandert wie voortaan versleutelde bestanden kan openen. Het haalt niet terug wat die persoon al kon lezen.
collab-members = Personen
collab-none = Er is nog niemand toegevoegd.
collab-label = Naam
collab-recipient = Hun publieke sleutel
collab-add = Toevoegen
collab-remove = Verwijderen
collab-remove-confirm = { $name } verwijderen? Wat al geopend kon worden, blijft; bestanden die vanaf nu worden verzegeld, sluiten hen uit.
collab-generate = Een sleutel voor iemand genereren
collab-identity-once = Kopieer dit nu — het wordt maar één keer getoond en is de enige manier om gedeelde bestanden te openen:
collab-files-heading = Teambestanden
collab-files-hint = Verzegel een bestand zodat elk lid het kan openen, of open er een dat voor u is verzegeld met het geheim dat u kreeg.
collab-encrypt-file = Bestand versleutelen voor het team…
collab-your-secret = Uw identiteitsgeheim
collab-decrypt-file = Bestand ontsleutelen…
toast-collab-encrypted = Bestand versleuteld voor het team
toast-collab-decrypted = Bestand ontsleuteld
collab-sas-label = Verificatiecode
collab-sas-hint = Lees deze code hardop voor. Komen ze overeen, dan hebt u elkaars echte sleutel.

# Phase 53 — optional decoded video frames (user-supplied ffmpeg)
# MT
merge-heading = Videovoorbeelden
merge-compare-title = Beide versies vergelijken
merge-compare-open = Vergelijken
merge-compare-reading = Beide versies worden gelezen…
merge-compare-none = Geen voorbeeld voor dit soort bestand.
merge-compare-existing = Al aanwezig
merge-compare-incoming = Binnenkomend
merge-compare-file = Het bestand nu
merge-compare-kept = De kopie ernaast bewaard
merge-image-blend = Mengen
merge-image-changes = Wijzigingen
merge-image-stats = { $changed } van de pixels gewijzigd ({ $width } × { $height }).
merge-psd-same = Geen laag gewijzigd.
merge-psd-added = Toegevoegd
merge-psd-removed = Verwijderd
merge-psd-repainted = Opnieuw geschilderd
merge-psd-visibility-changed = Getoond of verborgen
merge-psd-undecodable = Niet te vergelijken
merge-audio-wave = { $side }: de golfvorm, { $seconds }
merge-audio-same = De samples zijn identiek.
merge-audio-differs = Ze verschillen: { $delta } in lengte, { $loudness } in gemiddelde luidheid.
merge-video-reencode = Zelfde lengte en grootte, andere bytes: waarschijnlijk opnieuw gecodeerd.
merge-video-differs = Hun lengtes verschillen { $delta }.
merge-video-ffmpeg-off = Zet videovoorbeelden aan in Instellingen → Samenwerking om de beelden te zien.
merge-pdf-pages = Pagina’s: { $delta }
merge-pdf-resized = Pagina’s van formaat veranderd: { $pages }
merge-pdf-rotated = Gedraaide pagina’s: { $pages }
merge-ffmpeg-hint = Freally kan beelden uit een video tonen bij het vergelijken. Daarvoor is ffmpeg nodig, dat niet wordt meegeleverd — installeer het zelf en Freally gebruikt het. De rest werkt ook zonder.
merge-ffmpeg-enable = ffmpeg gebruiken voor videobeelden
merge-ffmpeg-path = ffmpeg-pad (leeg laten om PATH te doorzoeken)
merge-ffmpeg-found = Gevonden
merge-ffmpeg-missing = ffmpeg is niet gevonden. Video vergelijken werkt nog steeds; het toont lengte, grootte en sporen in plaats van beelden.
merge-ffmpeg-disabled = Videobeelden staan uit. Schakel ffmpeg in bij Instellingen om beelden te vergelijken.

collab-revoked = Verwijderd
collab-no-roster = Er is nog geen lijst met personen. Voeg iemand toe voordat u bestanden deelt.
collab-admin-key-corrupt = De opgeslagen beheerderssleutel kon niet worden gelezen. Mogelijk is deze beschadigd.

bugreport-intro = Meldingen zijn anoniem en worden nooit automatisch verzonden. U kiest wat u verstuurt en drukt zelf op Verzenden — wij draaien geen server.
bugreport-picture-ready = Een afbeelding van dit venster staat op je klembord. Zodra de issue of de e-mail open is, druk je in de tekst op Ctrl+V (Cmd+V op een Mac) om hem toe te voegen.
bugreport-pending = Er staat nog een crashrapport van een eerdere sessie klaar.
bugreport-description-label = Wat gebeurde er?
bugreport-include-crash = Crashrapport meesturen
bugreport-preview-label = Toon precies wat er verzonden wordt
bugreport-send-github = Een GitHub-issue openen
bugreport-send-gmail = Gmail openen
bugreport-send-email = Mijn e-mailprogramma openen
bugreport-dismiss-crash = Crashrapport verwijderen
bugreport-simulate = Een crashrapport simuleren


# General tab additions
settings-section-theme = Thema
# MT
settings-interface-sounds = Interfacegeluiden
# MT
settings-interface-sounds-volume = Volume van interfacegeluiden
settings-theme-auto = Automatisch
settings-theme-light = Licht
settings-theme-dark = Donker
settings-start-with-os = Starten bij opstarten van systeem
settings-single-instance = Eén actieve instantie
settings-minimize-to-tray = Bij sluiten minimaliseren naar systeemvak
settings-error-display-mode = Stijl van foutmelding
settings-error-display-modal = Modaal (blokkeert de app)
settings-error-display-drawer = Lade (blokkeert niet)
settings-error-display-mode-hint = Modaal stopt de wachtrij totdat je beslist. De lade houdt de wachtrij in beweging en laat je fouten in de hoek afhandelen.
settings-paste-shortcut = Bestanden plakken via globale sneltoets
settings-paste-shortcut-combo = Sneltoetscombinatie
settings-paste-shortcut-hint = Druk deze combinatie ergens op je systeem in om bestanden te plakken die zijn gekopieerd uit Explorer / Finder / Files via Freally File Manager. CmdOrCtrl wordt Cmd op macOS, Ctrl op Windows / Linux.
settings-clipboard-watcher = Klembord bewaken op gekopieerde bestanden
settings-clipboard-watcher-hint = Toon een melding wanneer bestands-URL's op het klembord verschijnen, met de hint dat je via Freally File Manager kunt plakken. Controleert elke 500 ms wanneer ingeschakeld.

# Transfer tab
settings-buffer-size = Buffergrootte
settings-verify = Verifiëren na kopiëren
settings-verify-off = Uit
settings-concurrency = Gelijktijdigheid
settings-concurrency-auto = Automatisch
settings-reflink = Reflink / snelle paden
settings-reflink-prefer = Voorkeur
settings-reflink-avoid = Reflink vermijden
settings-reflink-disabled = Altijd async-engine gebruiken
settings-fsync-on-close = Bij sluiten naar schijf synchroniseren (trager, veiliger)
settings-preserve-timestamps = Tijdstempels behouden
settings-preserve-permissions = Rechten behouden
settings-preserve-acls = ACL's behouden
settings-preserve-sparseness = Sparse-bestanden behouden
settings-preserve-sparseness-hint = Kopieer alleen de toegewezen extents van sparse-bestanden (vm-schijven, databasebestanden) zodat de bestemming op schijf dezelfde grootte houdt als de bron.
settings-force-parallel-chunks = Parallelle multi-chunk kopie (alleen RAID / arrays)
settings-force-parallel-chunks-hint = Splitst elke grote kopie in gelijktijdige chunks. Helpt alleen bij gestripte/RAID/netwerkbestemmingen; VERTRAAGT een enkele SSD/NVMe (-25% tot -76%). Laat uit tenzij de bestemming een array met meerdere schijven is.

# Shell tab
settings-context-menu = Items in shell-contextmenu inschakelen
settings-intercept-copy = Standaard kopieerafhandeling onderscheppen (Windows)
settings-intercept-copy-hint = Wanneer ingeschakeld, lopen Ctrl+C / Ctrl+V van Explorer via Freally File Manager. Registratie komt in fase 14.
settings-notify-completion = Melden bij voltooiing van taak
notice-job-done-title = Overdracht voltooid
notice-job-done-body = { $name }: { $files } bestand(en), { $size }
notice-job-failed-title = Overdracht mislukt
notice-job-failed-body = { $name }: { $error }


# Advanced tab
settings-log-level = Logniveau
settings-applies-next-start = Gaat in bij de volgende start van de app.
settings-log-off = Uit
settings-telemetry = Telemetrie
settings-telemetry-never = Nooit — geen verzending naar huis op enig logniveau
settings-error-policy = Standaard foutbeleid
settings-error-policy-ask = Vragen
settings-error-policy-skip = Overslaan
settings-error-policy-retry = Opnieuw proberen met wachttijd
settings-error-policy-abort = Afbreken bij eerste fout
settings-history-retention = Geschiedenisbewaring (dagen)
settings-history-retention-hint = 0 = voor altijd bewaren. Elke andere waarde wist oudere taken automatisch bij het opstarten.
settings-database-path = Databasepad
settings-database-path-default = (standaard — gegevensmap van besturingssysteem)
settings-reset-all = Terugzetten naar standaard
settings-ok = OK
settings-apply = Toepassen
settings-restore-defaults = Standaardwaarden herstellen
settings-unsaved-changes = niet-opgeslagen wijzigingen
settings-reset-confirm = Elke voorkeur terugzetten naar de standaard? Profielen blijven ongewijzigd.

# Profiles tab
settings-profiles-hint = Sla de huidige instellingen op onder een naam; laad deze later om terug te schakelen zonder afzonderlijke knoppen aan te raken.
settings-profile-name-placeholder = Profielnaam
settings-profile-save = Opslaan
settings-profile-import = Importeren…
settings-profile-load = Laden
settings-profile-export = Exporteren…
settings-profile-delete = Verwijderen
settings-profile-empty = Nog geen profielen opgeslagen.
settings-profile-import-prompt = Naam voor het geïmporteerde profiel:

# Toasts driven by Phase 12 profile actions
toast-settings-reset = Instellingen gereset
toast-profile-saved = Profiel opgeslagen
toast-profile-loaded = Profiel geladen
toast-profile-exported = Profiel geëxporteerd
toast-profile-imported = Profiel geïmporteerd

# Phase 14a — enumeration-time filters
settings-filters-hint = Sla bestanden over tijdens het opstellen, zodat de engine ze nooit opent. Insluitingen gelden alleen voor bestanden; uitsluitingen snoeien ook overeenkomende mappen.
settings-filters-enabled = Filters inschakelen voor structuurkopieën
settings-filters-include-globs = Insluitings-globs
settings-filters-include-globs-placeholder = **/*.txt
settings-filters-include-globs-hint = Eén glob per regel. Wanneer niet leeg, moet een bestand op minstens één insluiting passen om te overleven. Mappen worden altijd betreden.
settings-filters-exclude-globs = Uitsluitings-globs
settings-filters-exclude-globs-placeholder = **/node_modules
settings-filters-exclude-globs-hint = Eén glob per regel. Bij overeenkomst wordt de hele substructuur van een map gesnoeid; overeenkomende bestanden worden overgeslagen.
settings-filters-size-range = Bereik bestandsgrootte
settings-filters-min-size-bytes = Minimale grootte (bytes, leeg = geen ondergrens)
settings-filters-max-size-bytes = Maximale grootte (bytes, leeg = geen bovengrens)
settings-filters-date-range = Bereik wijzigingstijd
settings-filters-min-mtime = Gewijzigd op of na
settings-filters-max-mtime = Gewijzigd op of voor
settings-filters-attributes = Attribuutbits
settings-filters-skip-hidden = Verborgen bestanden / mappen overslaan
settings-filters-skip-system = Systeembestanden overslaan (alleen Windows)
settings-filters-skip-readonly = Alleen-lezen bestanden overslaan

# Phase 15 — auto-update
settings-updater-hint = Freally File Manager controleert maximaal eenmaal per dag op ondertekende updates. Updates worden geïnstalleerd bij het volgende afsluiten van de app.
settings-updater-auto-check = Bij opstarten controleren op updates
settings-updater-channel = Releasekanaal
settings-updater-channel-stable = Stabiel
settings-updater-channel-beta = Beta (pre-release)
settings-updater-last-check = Laatst gecontroleerd
settings-updater-last-never = Nooit
settings-updater-check-now = Nu controleren op updates
settings-updater-checking = Controleren…
settings-updater-available = Update beschikbaar
settings-updater-up-to-date = Je gebruikt de nieuwste release.
settings-updater-dismiss = Deze versie overslaan
settings-updater-dismissed = Overgeslagen
toast-update-available = Er is een nieuwere versie beschikbaar
toast-update-up-to-date = Je gebruikt al de nieuwste versie

# Phase 19a — disk-backed file enumeration (a scan database on disk)
scan-progress-title = Scannen…
scan-progress-stats = { $files } bestanden · { $bytes } tot nu toe
scan-pause-button = Scan pauzeren
scan-resume-button = Scan hervatten
scan-cancel-button = Scan annuleren
scan-cancel-confirm = Scan annuleren en voortgang verwerpen?
scan-db-header = Scandatabase
scan-db-hint = Scandatabase op schijf voor taken met miljoenen bestanden.
advanced-scan-hash-during = Controlesommen berekenen tijdens scan
advanced-scan-db-path = Locatie van scandatabase
advanced-scan-retention-days = Voltooide scans automatisch verwijderen na (dagen)
advanced-scan-max-keep = Maximaal aantal te bewaren scandatabases

# Phase 19b — filesystem-snapshot source for locked files.
# A destination too long for Windows, and Windows' own long paths (2026-11-21).
settings-long-paths = Paden die te lang zijn voor Windows
settings-long-paths-keep = Lang laten
settings-long-paths-shorten = De bestandsnaam inkorten tot hij past
settings-long-paths-skip = Het bestand overslaan en zeggen waarom
settings-long-paths-hint = Meer dan 259 tekens. Freally kopieert een pad van elke lengte; programma’s die geen lange paden lezen (waaronder Verkenner, tenzij de lange paden van Windows aan staan) kunnen het niet openen. Inkorten houdt het begin van de naam en de extensie.
settings-windows-long-paths = Lange paden van Windows
settings-windows-long-paths-on = Aan
settings-windows-long-paths-off = Uit
settings-windows-long-paths-turn-on = Inschakelen…
settings-windows-long-paths-hint = Eén instelling voor de hele computer: staat ze aan, dan kunnen programma’s die lange paden lezen ze openen. Windows vraagt één keer om toestemming.
settings-windows-long-paths-failed = De lange paden van Windows zijn niet ingeschakeld: { $error }
settings-on-locked = Wanneer een bestand vergrendeld is
settings-on-locked-ask = De eerste keer vragen
settings-on-locked-retry = Kort opnieuw proberen en daarna de fout tonen
settings-on-locked-skip = Het vergrendelde bestand overslaan
settings-on-locked-snapshot = Een bestandssysteem-snapshot gebruiken
settings-on-locked-hint = Voorkom "bestand in gebruik door een ander proces"-fouten. Freally File Manager maakt een snapshot van het bronvolume (VSS op Windows, ZFS/Btrfs op Linux, APFS op macOS) en leest uit de snapshotkopie.
settings-conflict-profiles-heading = Conflictprofielen
settings-conflict-profiles-hint = Een profiel dat in het conflictvenster is opgeslagen, beantwoordt conflicten volgens zijn regels. Het profiel dat u hier kiest, geldt voor elke nieuwe taak.
settings-conflict-profiles-none = Geen: bij elk conflict vragen
settings-conflict-profiles-empty = Nog geen profiel opgeslagen. Sla er een op in het conflictvenster.
settings-conflict-profiles-delete = Profiel { $name } verwijderen
settings-conflict-profiles-delete-confirm = Conflictprofiel “{ $name }” verwijderen?
snapshot-prompt-title = Dit bestand wordt gebruikt door een ander proces
snapshot-prompt-body = Een ander programma heeft { $path } geopend met exclusieve schrijftoegang. Kies hoe Freally File Manager dit en soortgelijke bestanden op hetzelfde volume moet afhandelen.
snapshot-source-active = 📷 Lezen uit { $kind }-snapshot van { $volume }
snapshot-create-failed = Kon geen snapshot van het bronvolume maken
snapshot-vss-needs-elevation = Lezen uit een VSS-snapshot vereist beheerdersrechten. Freally File Manager vraagt je dit toe te staan.
snapshot-cleanup-failed = De snapshothelper meldde een opschoonfout — er kan een achtergebleven schaduwkopie op het volume staan.

# Phase 20 — durable resume journal.
resume-prompt-title = Eerdere overdrachten hervatten?
resume-prompt-body = Freally File Manager heeft { $count } onvoltooide overdracht(en) van een vorige sessie gedetecteerd. Kies wat je met elke wilt doen.
resume-prompt-resume = Hervatten
resume-prompt-resume-all = Alles hervatten
resume-discard-one = Niet hervatten
resume-discard-all = Alles verwerpen
resume-aborted-hash-mismatch = De eerste { $offset } bytes van de bestemming komen niet overeen met de bron — opnieuw beginnen vanaf het begin.
settings-auto-resume = Onderbroken taken automatisch hervatten zonder vragen
settings-auto-resume-hint = Sla de hervatprompt bij het opstarten over en zet stilletjes elke onvoltooide taak opnieuw in de wachtrij. Standaard uit.

# Phase 21 — bandwidth shaping (GCRA token bucket + schedule + auto-throttle).
settings-tab-network = Netwerk
settings-network-hint = Beperk je overdrachtssnelheid zodat de rest van het netwerk bruikbaar blijft. Pas dit globaal toe, volg een dagschema of reageer automatisch op gemeten wifi-, batterij- of mobiele verbindingen.
settings-network-mode = Bandbreedtelimiet
settings-network-mode-off = Uit (geen limiet)
settings-network-mode-fixed = Vaste waarde
settings-network-mode-schedule = Schema gebruiken
settings-network-cap-mbps = Limiet (MB/s)
settings-network-schedule = Schema (rclone-formaat)
settings-network-schedule-hint = Door spaties gescheiden HH:MM,snelheid-grenzen plus optionele Mon-Fri,snelheid-dagregels. Snelheden: 512k, 10M, 2G, off, unlimited. Voorbeeld: 08:00,512k 18:00,10M Sat-Sun,unlimited.
settings-network-schedule-valid = { $count } regel(s) gelezen.
settings-network-schedule-invalid = Nog geen schema: { $error }
settings-network-auto-header = Automatisch beperken
settings-network-auto-metered = Op gemeten wifi
settings-network-auto-battery = Op batterij
settings-network-auto-cellular = Op mobiel netwerk
settings-network-auto-unchanged = Niet overschrijven
settings-network-auto-pause = Overdrachten pauzeren
settings-network-auto-cap = Beperken tot vaste waarde
shape-badge-paused = gepauzeerd
shape-badge-tooltip = Bandbreedtelimiet actief — klik om Instellingen → Netwerk te openen
shape-badge-source-schedule = gepland
shape-badge-source-metered = gemeten
shape-badge-source-battery = op batterij
shape-badge-source-cellular = mobiel
shape-badge-source-settings = actief
shape-error-schedule-invalid = Schemaformaat is ongeldig: { $message }

# Phase 22 — aggregate conflict dialog v2 (thumbnails, per-pattern
# rules, and reusable conflict profiles). Every key below is user-
# visible text in the `ConflictBatchModal.svelte` component.
conflict-batch-title = { $count } bestandsconflicten in { $jobname }
conflict-batch-state-pending = In behandeling
conflict-batch-state-resolved = Opgelost
conflict-batch-action-overwrite = Overschrijven
conflict-batch-action-skip = Overslaan
conflict-batch-action-keep-both = Beide behouden
conflict-batch-action-newer-wins = Nieuwere wint
conflict-batch-action-larger-wins = Grotere wint
conflict-batch-bulk-apply-selected = Toepassen op selectie
conflict-batch-bulk-apply-extension = Toepassen op alle van deze extensie
conflict-batch-bulk-apply-glob = Toepassen op overeenkomende glob…
conflict-batch-bulk-apply-remaining = Toepassen op alle resterende
conflict-batch-bulk-glob-placeholder = bijv. **/*.tmp
conflict-batch-save-profile = Deze regels opslaan als profiel…
conflict-batch-profile-placeholder = Profielnaam
conflict-batch-matched-rule = via regel '{ $rule }' → { $action }
conflict-batch-empty = Alle conflicten opgelost
conflict-batch-source-vs-destination = Bron vs. bestemming
conflict-batch-source-label = Bron
conflict-batch-destination-label = Bestemming
conflict-batch-size-label = Grootte
conflict-batch-modified-label = Gewijzigd
conflict-batch-close = Sluiten
conflict-batch-profile-saved = Conflictprofiel opgeslagen

# Phase 23 — sparse-file preservation. The toast fires once per
# destination volume when the filesystem can't preserve holes; the
# warning line is surfaced in the job detail drawer so the user knows
# the dst is larger on disk than the source was.
sparse-not-supported-title = Bestemming vult sparse-bestanden op
sparse-not-supported-body = { $dst_fs } ondersteunt geen sparse-bestanden. Gaten in de bron zijn als nullen weggeschreven, dus de bestemming is groter op schijf.
# A move into a folder already there leaves the source folders it emptied (Apple's US 8,694,550; the owner's choice, 2026-12-07).
move-folders-kept = Geleegde bronmappen laten staan: { $count }, in { $path }. Verwijder ze wanneer u ze niet meer nodig hebt.
sparse-warning-densified = Sparse-indeling behouden: alleen toegewezen extents zijn gekopieerd.
sparse-warning-mismatch = Verschil in sparse-indeling — bestemming kan groter zijn dan verwacht.

# Phase 24 — security-metadata preservation. The Mark-of-the-Web
# (Zone.Identifier ADS) toggle is security-sensitive: turning it off
# lets a downloaded executable shed its SmartScreen / Office Protected
# View flag on copy, which is why the tooltip carries an explicit
# warning. AppleDouble fallback emits `._<filename>` sidecars on
# destination filesystems that can't hold the foreign metadata.
settings-preserve-security-metadata = Beveiligingsmetadata behouden
settings-preserve-security-metadata-hint = Leg bij elke kopie out-of-band metadatastromen vast en pas ze opnieuw toe (NTFS ADS / xattrs / POSIX-ACL's / SELinux-contexten / Linux-bestandscapabilities / macOS-resource forks).
settings-preserve-motw = Mark-of-the-Web behouden (vlag voor gedownload-van-internet)
settings-preserve-motw-hint = Cruciaal voor de beveiliging. SmartScreen en Office Protected View gebruiken deze stroom om te waarschuwen voor van internet gedownloade bestanden. Uitschakelen laat een gedownload uitvoerbaar bestand zijn herkomstmarkering bij het kopiëren afwerpen en de beveiligingen van het besturingssysteem omzeilen.
settings-preserve-posix-acls = POSIX-ACL's en uitgebreide attributen behouden
settings-preserve-posix-acls-hint = Neem user.* / system.* / trusted.* xattrs en POSIX-toegangsbeheerlijsten mee over de kopie.
settings-preserve-selinux = SELinux-contexten behouden
settings-preserve-selinux-hint = Neem het security.selinux-label mee over de kopie zodat daemons onder MAC-beleid het bestand kunnen blijven openen.
settings-preserve-resource-forks = macOS-resource forks en Finder-info behouden
settings-preserve-resource-forks-hint = Neem de oude resource fork en FinderInfo (kleurlabels, Carbon-metadata) mee over de kopie.
settings-appledouble-fallback = AppleDouble-sidecar gebruiken op incompatibele bestandssystemen
meta-translated-to-appledouble = Vreemde metadata opgeslagen in AppleDouble-sidecar (._{ $ext })

# Phase 25 — two-way sync with vector-clock conflict detection.
# The drawer lists configured sync pairs; each pair runs an
# independent reconciliation round against a per-pair `.freally-sync.db`
# state store. Concurrent edits from a common ancestor surface as
# conflicts rather than silent overwrites; the losing side's content
# is preserved as `name.sync-conflict-YYYYMMDD-HHMMSS-<host>.ext`.
footer-sync = Synchroniseren
sync-drawer-title = Tweerichtingssynchronisatie
sync-drawer-hint = Houd twee mappen gesynchroniseerd zonder stille overschrijvingen. Gelijktijdige wijzigingen verschijnen als conflicten die je kunt oplossen.
sync-add-pair = Paar toevoegen
sync-add-cancel = Annuleren
sync-refresh = Vernieuwen
sync-add-save = Paar opslaan
sync-add-saving = Opslaan…
sync-add-missing-fields = Label, linkerpad en rechterpad zijn allemaal vereist.
sync-remove-confirm = Dit synchronisatiepaar verwijderen? De statusdatabase blijft behouden; de mappen blijven ongemoeid.
sync-field-label = Label
sync-field-label-placeholder = bijv. Documenten ↔ NAS
sync-field-left = Linkermap
sync-field-left-placeholder = Kies of plak een absoluut pad
sync-field-right = Rechtermap
sync-field-right-placeholder = Kies of plak een absoluut pad
sync-field-mode = Modus
sync-mode-two-way = Tweerichtings
sync-mode-mirror-left-to-right = Spiegelen (links → rechts)
sync-mode-mirror-right-to-left = Spiegelen (rechts → links)
sync-mode-contribute-left-to-right = Bijdragen (links → rechts, geen verwijderingen)
sync-no-pairs = Nog geen synchronisatieparen geconfigureerd. Klik op "Paar toevoegen" om te beginnen.
sync-loading = Geconfigureerde paren laden…
sync-never-run = Nooit uitgevoerd
sync-running = Actief
sync-reading = Mappen worden gelezen…
sync-progress = { $done } van { $total } bestanden
sync-run-now = Nu uitvoeren
sync-cancel = Annuleren
sync-remove-pair = Verwijderen
sync-view-conflicts = Conflicten bekijken ({ $count })
sync-conflicts-heading = Conflicten
sync-no-conflicts = Geen conflicten bij de laatste uitvoering.
sync-winner = Winnaar
sync-side-left-to-right = links
sync-side-right-to-left = rechts
sync-conflict-kind-concurrent-write = Gelijktijdige wijziging
sync-conflict-kind-delete-edit = Verwijderen ↔ wijzigen
sync-conflict-kind-add-add = Beide kanten toegevoegd
sync-conflict-kind-corrupt-equal = Inhoud is uiteengelopen zonder nieuwe schrijfactie
sync-resolve-keep-left = Links behouden
sync-resolve-keep-right = Rechts behouden
sync-resolve-keep-both = Beide behouden
sync-pause = Pauzeren
sync-resume = Hervatten
sync-engine-tri-tree = Drieboom-conflictengine
sync-engine-tri-tree-hint = Beslist elk conflict op basis van beide kanten en hun laatste gemeenschappelijke staat. Geldt vanaf de volgende run van elk paar.
sync-error-prefix = Synchronisatiefout

# Phase 26 — real-time mirror watcher. "Live mirror" starts a
# filesystem watcher on the pair's left side; every debounced event
# triggers a re-sync. The watcher filters vim swap files / Office
# lock files / atomic-save temp names so one logical save becomes
# exactly one sync round.
live-mirror-start = Live-spiegeling starten
live-mirror-stop = Live-spiegeling stoppen
live-mirror-watching = Bewaken
live-mirror-toggle-hint = Automatisch opnieuw synchroniseren bij elke gedetecteerde wijziging in het bestandssysteem. Eén achtergrondthread per actief paar.
watch-event-prefix = Bestandswijziging
watch-overflow-recovered = Buffer van bewaker liep over; opnieuw opstellen om te herstellen

# Phase 27 — content-defined chunk store. Enables delta-resume (a
# retry only re-writes chunks that actually changed) and same-job
# dedup (files sharing content blocks store those blocks once). The
# store is disk-backed under `<data-dir>/chunks/` by default and is
# the foundation for the Phase 49–51 moonshot repository phases.
chunk-store-section = Chunkopslag
chunk-store-enable = Chunkopslag inschakelen (delta-hervatten en dedup)
chunk-store-enable-hint = Splitst elk gekopieerd bestand op inhoud (FastCDC) en slaat chunks inhoudsgeadresseerd op. Nieuwe pogingen herschrijven alleen gewijzigde chunks; bestanden met gedeelde inhoud worden automatisch gededupliceerd.
chunk-store-location = Locatie van chunkopslag
chunk-store-max-size = Maximale grootte van chunkopslag
chunk-store-prune = Chunks ouder dan (dagen) snoeien
chunk-store-savings = { $gib } GiB bespaard via chunk-dedup
chunk-store-disk-usage = { $size } in gebruik over { $chunks } chunks

# Phase 28 — tray-resident Drop Stack. The stack is a persistent list
# of paths gathered from multiple sources (Explorer drag, main-window
# context menu, CLI, drag onto the Drop Stack window) that the user
# can dispatch to a destination in one go.
dropstack-window-title = Drop Stack
dropstack-tray-open = Drop Stack
tray-show = Tonen
tray-quit = Afsluiten
dropstack-empty-title = Drop Stack is leeg
dropstack-empty-hint = Sleep hier bestanden naartoe vanuit Explorer om ze toe te voegen.
dropstack-add-to-stack = Toevoegen aan Drop Stack
dropstack-copy-all-to = Alles kopiëren naar…
dropstack-move-all-to = Alles verplaatsen naar…
dropstack-clear = Stapel wissen
dropstack-remove-row = Uit stapel verwijderen
dropstack-path-missing-toast = { $path } gesleept — het bestand bestaat niet meer.
dropstack-always-on-top = Drop Stack altijd op de voorgrond houden
dropstack-show-tray-icon = Het Freally File Manager-systeemvakpictogram tonen
dropstack-open-on-start = Drop Stack automatisch openen bij starten van app
dropstack-count = { $count } pad

# Phase 29 — spring-loaded folders + native DnD polish. The Settings
# → General tab carries the knobs; DropTarget / DestinationPicker
# Svelte components use the dropzone-* keys at runtime.
settings-dnd-heading = Slepen en neerzetten
settings-dnd-spring-load = Mappen tijdens slepen automatisch openen
settings-dnd-spring-delay = Vertraging voor automatisch openen (ms)
settings-dnd-thumbnails = Sleepminiaturen tonen
settings-dnd-invalid-highlight = Ongeldige sleepdoelen markeren
dropzone-invalid-title = Geen geldig sleepdoel
dropzone-invalid-readonly = Bestemming is alleen-lezen
dropzone-picker-title = Kies een bestemming
dropzone-picker-up = Omhoog
dropzone-picker-path = Huidig pad
dropzone-picker-root = Hoofdmappen
dropzone-picker-use-this = Deze map gebruiken
dropzone-picker-empty = Geen submappen
dropzone-picker-cancel = Annuleren

# Phase 30 — cross-platform path translation. Settings → Transfer
# exposes these under a "Cross-platform compatibility" subsection.
translate-heading = Platformoverschrijdende compatibiliteit
translate-unicode-label = Unicode-normalisatie
translate-unicode-auto = Bestemming automatisch detecteren
translate-unicode-windows = NFC (Windows / Linux)
translate-unicode-macos = Ongewijzigd laten (macOS / APFS)
translate-line-endings-label = Regeleinden vertalen voor tekstbestanden
translate-line-endings-allowlist = Tekstbestandsextensies
reserved-name-label = Afhandeling van gereserveerde namen in Windows
reserved-name-suffix = "_" toevoegen (CON.txt → CON_.txt)
reserved-name-reject = Weigeren en waarschuwen
long-path-label = Windows long-path-voorvoegsel (\\?\) gebruiken bij meer dan 260 tekens
long-path-hint = Sommige netwerkshares en oude tools ondersteunen de \\?\-naamruimte niet.

# Phase 31 — power-aware copying. Settings → Power & State tab + the
# header badge that renders "⏸ Paused — Zoom call detected" when the
# runner's power subscriber has paused or capped due to a policy match.
power-heading = Energie en status
power-enabled = Energiebewuste regels inschakelen
power-battery-label = Op batterij
power-metered-label = Op gemeten wifi
power-cellular-label = Op mobiel netwerk
power-presentation-label = Tijdens presenteren (Zoom / Teams / Keynote)
power-fullscreen-label = Wanneer een app op volledig scherm staat
power-thermal-label = Wanneer de CPU thermisch wordt beperkt
power-rule-continue = Doorgaan op volle snelheid
power-rule-pause = Alle taken pauzeren
power-rule-cap = Bandbreedte beperken
power-rule-cap-percent = Beperken tot een percentage van de huidige snelheid
power-reason-on-battery = op batterij
power-reason-metered-network = gemeten netwerk
power-reason-cellular-network = mobiel netwerk
power-reason-presenting = presentatiemodus
power-reason-fullscreen = app op volledig scherm
power-reason-thermal-throttling = CPU wordt beperkt

# Phase 31b — ambient power badge
# MT
power-badge-paused = Gepauzeerd
power-badge-capped = Beperkt
power-badge-tooltip = Een energiebeleid beperkt overdrachten. Open Instellingen → Energie.


# Phase 32 — cloud backend matrix via OpenDAL. Settings → Remotes
# tab + the Add-backend wizard that writes one entry per remote into
# the keychain-backed credential store.
remote-heading = Externe backends
remote-add = Backend toevoegen
remote-list-empty = Geen externe backends geconfigureerd
remote-test = Verbinding testen
remote-test-success = Verbinding geslaagd
remote-test-failed = Verbinding mislukt
remote-remove = Backend verwijderen
remote-key = Objectsleutel op { $name }
remote-key-placeholder = Objectsleutel (map/naam.ext)
remote-upload = Bestand uploaden…
remote-download = Downloaden…
remote-uploaded = { $key } verzonden ({ $size })
remote-downloaded = { $key } opgehaald ({ $size })
remote-transfers-running = { $count } overdracht(en) bezig
remote-name-label = Weergavenaam
remote-kind-label = Backendtype
remote-save = Backend opslaan
remote-cancel = Annuleren
backend-s3 = Amazon S3
backend-r2 = Cloudflare R2
backend-b2 = Backblaze B2
backend-azure-blob = Azure Blob Storage
backend-gcs = Google Cloud Storage
backend-onedrive = OneDrive
backend-google-drive = Google Drive
backend-dropbox = Dropbox
backend-webdav = WebDAV
backend-sftp = SFTP
backend-ftp = FTP
backend-local-fs = Lokaal bestandssysteem
cloud-config-bucket = Bucket
cloud-config-region = Regio
cloud-config-endpoint = Endpoint-URL
cloud-config-root = Hoofdpad
cloud-error-invalid-config = Backendconfiguratie is ongeldig
cloud-error-network = Netwerkfout bij contact met backend
cloud-error-not-found = Object niet gevonden op het opgevraagde pad
cloud-error-permission = Toegang geweigerd door externe backend
cloud-error-keychain = Toegang tot sleutelhanger van besturingssysteem mislukt
settings-tab-remotes = Externe opslag
settings-tab-mobile = Mobiel

# Phase 33 — mount Freally File Manager's chunk store + history archive as a
# read-only filesystem (FUSE / WinFsp). Surfaced by the History tab
# context menu's "Mount snapshot" action + the Settings → Advanced
# "Mount latest on launch" toggle.
mount-heading = Snapshot koppelen
mount-action-mount = Snapshot koppelen
mount-action-unmount = Ontkoppelen
mount-status-mounted = Gekoppeld op { $path }
mount-error-unsafe-mountpoint = Pad van koppelpunt is onveilig
mount-error-mountpoint-not-empty = Koppelpunt moet een lege map zijn
mount-error-backend-unavailable = Koppelbackend is niet beschikbaar op dit systeem
mount-error-archive-read = Lezen van archief mislukt
mount-picker-title = Kies map voor koppelpunt
mount-toast-mounted = Snapshot gekoppeld op { $path }
mount-toast-unmounted = Snapshot ontkoppeld
mount-toast-failed = Koppelen mislukt: { $reason }
settings-mount-heading = Snapshots koppelen
settings-mount-hint = Stel het geschiedenisarchief beschikbaar als een alleen-lezen bestandssysteem. Fase 33b verbindt de runnerstroom; de kernel-FUSE/WinFsp-backends komen in fase 33c.
settings-mount-on-launch = De nieuwste snapshot koppelen bij starten
settings-mount-on-launch-path = Pad van koppelpunt
settings-mount-on-launch-path-placeholder = bijv. C:\Mounts\freally

# Phase 34 — enterprise-grade audit log export + WORM (write-once-read-
# many) tamper-resistance. Settings → Advanced → Audit log collects the
# format + destination + rotation + WORM toggle; runtime records job and
# file events into the tamper-evident chain-hashed sink.
settings-audit-heading = Auditlogboek
settings-audit-hint = Alleen-toevoegen, manipulatiebestendig logboek van elke taak- en bestandsgebeurtenis. Formaten zijn onder meer CSV, JSON-lines, RFC 5424 Syslog, ArcSight CEF en QRadar LEEF.
settings-audit-enable = Auditlogboek inschakelen
settings-audit-format = Logformaat
settings-audit-format-json-lines = JSON lines (aanbevolen standaard)
settings-audit-format-csv = CSV (geschikt voor spreadsheets)
settings-audit-format-syslog = Syslog (RFC 5424)
settings-audit-format-cef = CEF (ArcSight)
settings-audit-format-leef = LEEF 2.0 (IBM QRadar)
settings-audit-file-path = Pad van logbestand
settings-audit-file-path-placeholder = bijv. C:\ProgramData\Freally\audit.log
settings-audit-max-size = Roteren na (bytes, 0 = nooit)
settings-audit-worm = WORM-modus inschakelen (write-once-read-many)
settings-audit-worm-hint = Past de alleen-toevoegen-vlag van het platform toe (Linux chattr +a, macOS chflags uappnd, alleen-lezen-attribuut van Windows) na elke aanmaak of rotatie. Zelfs een beheerder moet de vlag expliciet wissen om het logboek in te korten.
settings-audit-test-write = Testschrijfactie
settings-audit-verify-chain = Keten verifiëren
settings-audit-verify-file = Ander logboek controleren…
settings-audit-status-writing = Schrijft naar { $path } (tot nu toe { $bytes }).
settings-audit-status-closed = Het logboek kon niet worden geopend, dus er wordt niets geschreven. Controleer het pad.
toast-audit-test-write-ok = Testschrijfactie van auditlogboek geslaagd
toast-audit-verify-ok = Auditketen intact geverifieerd
toast-audit-verify-failed = Verificatie van auditketen meldde verschillen

# Phase 35 — destination encryption via age (X25519 / passphrase /
# SSH) + on-the-fly zstd compression with a per-extension deny
# heuristic. Surfaced through Settings → Transfer → Encryption +
# Compression; engine short-circuits to the crypt pipeline when
# either stage is active.
settings-crypt-heading = Versleuteling en compressie
settings-crypt-status-encrypting = Zoals opgeslagen: nieuwe kopieën worden versleuteld voor { $count } ontvanger(s) ({ $kinds }).
settings-crypt-status-not-encrypting = Zoals opgeslagen: nieuwe kopieën worden niet versleuteld.
settings-crypt-status-compressing = Gecomprimeerd op niveau { $level }; { $skipped } al gecomprimeerde bestandstypen blijven zoals ze zijn.
settings-crypt-status-not-compressing = Niet gecomprimeerd.
settings-crypt-hint = Transformeer bestandsinhoud voordat deze op de bestemming belandt. Versleuteling gebruikt het age-formaat; compressie gebruikt zstd en kan reeds gecomprimeerde media op extensie overslaan.
settings-crypt-encryption-mode = Versleuteling
settings-crypt-encryption-off = Uit
settings-crypt-encryption-passphrase = Wachtwoordzin (vragen bij start van kopie)
settings-crypt-encryption-recipients = Ontvangerssleutels uit bestand
settings-crypt-encryption-hint = Wachtwoordzinnen blijven alleen in het geheugen voor de duur van de kopie. Ontvangersbestanden bevatten één age1… of ssh- publieke sleutel per regel.
settings-crypt-recipients-file = Pad van ontvangersbestand
settings-crypt-recipients-file-placeholder = bijv. C:\Users\me\recipients.txt
settings-crypt-compression-mode = Compressie
settings-crypt-compression-off = Uit
settings-crypt-compression-always = Altijd
settings-crypt-compression-smart = Slim (reeds gecomprimeerde media overslaan)
settings-crypt-compression-hint = Slimme modus slaat jpg, mp4, zip, 7z en soortgelijke formaten over die geen baat hebben bij zstd. De modus Altijd comprimeert elk bestand op het gekozen niveau.
settings-crypt-compression-level = zstd-niveau (1-22)
settings-crypt-compression-level-hint = Lagere getallen zijn sneller; hogere getallen comprimeren sterker. Niveau 3 komt overeen met de CLI-standaard van zstd.
compress-footer-savings = 💾 { $original } → { $compressed } ({ $percent }% bespaard)
compress-savings-toast = { $percent }% gecomprimeerd ({ $bytes } bespaard)
crypt-toast-recipients-loaded = { $count } versleutelingsontvangers geladen
crypt-toast-recipients-error = Laden van ontvangers mislukt: { $reason }
crypt-toast-passphrase-required = Versleuteling heeft een wachtwoordzin nodig voordat de kopie start
crypt-toast-passphrase-set = Wachtwoordzin voor versleuteling vastgelegd
crypt-footer-encrypted-badge = 🔒 Versleuteld (age)
crypt-footer-compressed-badge = 📦 Gecomprimeerd (zstd)

# Phase 36 — freally CLI surface. Documented exit codes + the
# user-facing strings for plan/apply/verify/config. Help text stays
# in English (engineering accessibility) but error / info / status
# strings are localized so a localized desktop installation surfaces
# CLI errors in the same language as the GUI.
cli-help-tagline = Freally File Manager CLI — byte-exacte bestandskopie, synchronisatie, verificatie en audit voor CI/CD-pijplijnen.
cli-help-exit-codes = Exitcodes: 0 succes, 1 fout, 2 in behandeling, 3 conflict, 4 verificatie mislukt, 5 net, 6 rechten, 7 schijf vol, 8 annuleren, 9 config.
cli-error-bad-args = copy/move vereist ten minste één bron en een bestemming
cli-error-unknown-algo = Onbekend verificatiealgoritme: { $algo }
cli-error-missing-spec = --spec is vereist voor plan/apply
cli-error-spec-parse = Parsen van jobspec { $path } mislukt: { $reason }
cli-error-spec-empty-sources = Bronlijst van jobspec is leeg
cli-info-shape-recorded = Bandbreedte-shape "{ $rate }" vastgelegd; handhaving loopt via freally-shape
cli-info-stub-deferred = { $command } staat klaar voor de vervolgbedrading van fase 36
cli-plan-summary = Plan: { $actions } actie(s), { $bytes } byte(s); { $already_done } al aanwezig
cli-plan-pending = Plan meldt openstaande acties; voer opnieuw uit met `apply` om uit te voeren
cli-plan-already-done = Plan meldt dat er niets te doen is (idempotent)
cli-apply-success = Toepassen voltooid zonder fouten
cli-apply-failed = Toepassen voltooid met een of meer fouten
cli-verify-ok = Verificatie ok: { $algo } { $digest }
cli-verify-failed = Verificatie MISLUKT voor { $path } ({ $algo })
cli-config-set = { $key } = { $value } ingesteld
cli-config-reset = { $key } teruggezet naar standaard
cli-config-unknown-key = Onbekende configuratiesleutel: { $key }
cli-completions-emitted = Shell-completions voor { $shell } afgedrukt naar stdout

# Phase 37 — desktop-side mobile companion. Settings → Mobile panel
# strings + the SAS-confirmation modal + push-notification toasts.
# The actual mobile UI lives in the Phase 37 follow-up Tauri Mobile
# target; the phone displays its own localized SAS prompt.
settings-mobile-heading = Mobiele metgezel
settings-mobile-hint = Koppel een iPhone of Android-telefoon om de geschiedenis te doorbladeren, opgeslagen profielen en jobspecs uit fase 36 te starten en meldingen bij voltooiing te ontvangen.
settings-mobile-pair-toggle = Nieuwe koppelingen toestaan
settings-mobile-pair-active = Koppelserver actief — scan de QR met de Freally File Manager mobiele app
settings-mobile-pair-connecting = A phone is connecting — comparing codes in a moment…
settings-mobile-pair-button = Koppelen starten
settings-mobile-revoke-button = Intrekken
settings-mobile-no-pairings = Nog geen gekoppelde apparaten
settings-mobile-pair-port = Bindpoort (0 = kies een vrije)
pair-sas-prompt = Beide schermen moeten dezelfde vier emoji's tonen. Tik op Komt overeen als ze gelijk zijn.
pair-sas-confirm = Komt overeen
pair-sas-reject = Komt niet overeen — annuleren
pair-toast-success = Gekoppeld met { $device }
pair-toast-failed = Koppelen mislukt: { $reason }
push-toast-sent = Pushmelding verzonden naar { $device }
push-toast-failed = Pushmelding naar { $device } mislukt: { $reason }

# Phase 38 — aggregate destination dedup + reflink fallback ladder.
# Settings → Transfer → Dedup panel + per-job-row badges (⚡
# Reflinked / 🔗 Hardlinked / 🧩 Chunk-shared / 📋 Copied) +
# pre-pass dedup-scan modal.
settings-dedup-heading = Bestemmingsdedup
settings-dedup-hint = Wanneer de bron en bestemming een volume delen, kan Freally File Manager bestanden op bestandssysteemniveau klonen in plaats van bytes te kopiëren. Reflink is direct + veilig; hardlink is sneller maar beide namen delen dan hun status.
settings-dedup-mode-auto = Automatische ladder (reflink → hardlink → chunk → kopie)
settings-dedup-mode-reflink-only = Alleen reflink
settings-dedup-mode-hardlink-aggressive = Agressief (reflink + hardlink, zelfs bij beschrijfbare bestanden)
settings-dedup-mode-off = Uitgeschakeld (altijd byte-kopie)
settings-dedup-hardlink-policy = Hardlink-beleid
settings-dedup-prescan = Bestemmingsstructuur vooraf scannen op dubbele inhoud
dedup-badge-reflinked = ⚡ Reflinked
dedup-badge-hardlinked = 🔗 Hardlinked
dedup-badge-chunk-shared = 🧩 Chunk-gedeeld
dedup-badge-copied = 📋 Gekopieerd
phase42-paranoid-verify-label = Paranoïde verificatie
phase42-paranoid-verify-hint = Wist de gecachete pagina's van de bestemming en leest opnieuw van schijf om leugens van de schrijfcache en stille corruptie te betrappen. Ongeveer 50% trager dan de standaardverificatie; standaard uit.
phase42-sharing-violation-retries-label = Aantal nieuwe pogingen bij vergrendelde bronbestanden
phase42-sharing-violation-retries-hint = Hoe vaak opnieuw proberen wanneer een ander proces het bronbestand met een exclusieve vergrendeling open houdt. De wachttijd verdubbelt bij elke poging (standaard 50 ms / 100 ms / 200 ms). Standaard 3, overeenkomend met Robocopy /R:3.
phase42-cloud-placeholder-warning = { $name } is een OneDrive-bestand dat alleen in de cloud staat. Het kopiëren start een download — tot { $size } over je netwerkverbinding.
phase42-defender-exclusion-hint = Voeg voor maximale kopieersnelheid de bestemmingsmap toe aan de Microsoft Defender-uitsluitingen vóór bulkoverdrachten. Zie docs/PERFORMANCE_TUNING.md.

# Phase 39 — Browser-accessible recovery UI. Settings → Advanced
# exposes these strings; the recovery server itself renders askama
# templates that always read English — these eight keys are the
# Settings prose the user actually reads in their preferred locale.
settings-recovery-heading = Herstel-web-UI
settings-recovery-hint = Een pagina in uw browser om de kopieergeschiedenis te zien als dit venster niet opent. Ze vraagt om haar token.
settings-recovery-running = Actief op poort { $port }.
settings-recovery-stopped = Niet actief.
settings-recovery-rotate-confirm = Een nieuw token maken? Links en bladwijzers met het oude werken dan niet meer.
settings-recovery-enable = Herstel-web-UI inschakelen
settings-recovery-bind-address = Bindadres
settings-recovery-port = Poort (0 = kies een vrije)
settings-recovery-show-url = URL & token tonen
settings-recovery-rotate-token = Token roteren
settings-recovery-allow-non-loopback = Niet-loopback-binding toestaan
settings-recovery-non-loopback-warning = WAARSCHUWING: het inschakelen van een niet-loopback-binding stelt de herstel-UI bloot aan je lokale netwerk. Iedereen die het token achterhaalt, kan je kopieergeschiedenis doorbladeren. Zet er TLS of een reverse proxy voor als het LAN niet vertrouwd is.

# Phase 40 — SMB compression negotiation + cloud-VM offload helper.
# 6 SMB keys (header badge + Settings prose) + 6 cloud-offload keys
# (Remotes tab wizard for cross-cloud copy templates).
smb-compress-badge = 🗜 SMB-compressie: { $algo }
smb-compress-badge-tooltip = Netwerkverkeer naar deze bestemming wordt onderweg gecomprimeerd (SMB 3.1.1).
smb-compress-toast-saved = { $bytes } bespaard over het netwerk
smb-compress-algo-unknown = onbekend algoritme
settings-smb-compress-heading = SMB-netwerkcompressie
settings-smb-compress-hint = Onderhandel automatisch over SMB 3.1.1-verkeercompressie op UNC-bestemmingen. Gratis winst op trage verbindingen; genegeerd bij lokale bestemmingen.
cloud-offload-heading = Cloud-vm-offloadhelper
cloud-offload-hint = Bij rechtstreeks kopiëren tussen twee clouds genereer je een implementatiesjabloon die de kopie uitvoert vanaf een kleine tijdelijke vm in de cloud — bytes raken nooit het netwerk van je laptop.
cloud-offload-render-button = Sjabloon genereren
cloud-offload-copy-clipboard = Kopiëren naar klembord
cloud-offload-template-format = Sjabloonformaat
cloud-offload-self-destruct-warning = De vm wordt automatisch uitgeschakeld na { $minutes } minuten — bevestig de IAM-rol + regio voordat je implementeert.

# Phase 41 — animated before/after tree-diff preview. The `Preview
# changes` modal renders the rolled-up plan before the engine starts
# work; 14 keys cover the title, the summary header / counts, the
# row-reason labels, and the two action buttons.
preview-modal-title = Wijzigingen bekijken
preview-summary-header = Wat er gaat gebeuren
preview-category-additions = { $count } toevoegingen
preview-category-replacements = { $count } vervangingen
preview-category-skips = { $count } overgeslagen
preview-category-conflicts = { $count } conflicten
preview-category-unchanged = { $count } ongewijzigd
preview-bytes-to-transfer = { $bytes } over te dragen
preview-reason-source-newer = Bron is nieuwer
preview-reason-dest-newer = Bestemming is nieuwer — wordt overgeslagen
preview-reason-content-different = Inhoud verschilt
preview-reason-identical = Identiek aan bron
preview-button-run = Plan uitvoeren
preview-button-reduce = Mijn plan verkleinen…

# Phase 42 — perceptual-hash visual-similarity dedup. Eight keys cover
# the pre-copy "looks visually identical" warning + the Settings panel.
perceptual-warn-title = Ziet er visueel identiek uit
perceptual-warn-body = { $name } op de bestemming lijkt overeen te komen met de bronafbeelding. Toch doorgaan met kopiëren?
perceptual-warn-keep-both = Beide behouden
perceptual-warn-skip = Dit bestand overslaan
perceptual-warn-overwrite = Toch overschrijven
perceptual-settings-heading = Visuele-gelijkenisdedup
perceptual-settings-hint = Detecteer visueel identieke afbeeldingen op de bestemming voordat ze worden overschreven. De hash is perceptueel (herkent dezelfde afbeelding opnieuw opgeslagen in een ander formaat), niet byte-exact.
perceptual-settings-threshold-label = Waarschuwingsdrempel (lager = strenger overeenkomen)

# Phase 42 Part B — per-file rolling versions (Time Machine for any
# destination). 8 keys cover the version-list panel + retention picker.
version-list-heading = Vorige versies
version-list-empty = Geen eerdere versies van dit bestand
version-list-restore = Deze versie herstellen
version-retention-heading = Vorige versies behouden bij overschrijven
version-retention-none = Elke versie voor altijd behouden
version-retention-last-n = Laatste { $n } versies behouden
version-retention-older-than-days = Versies ouder dan { $days } dagen verwijderen
version-retention-gfs = Per uur { $h } · per dag { $d } · per week { $w } · per maand { $m }

# Phase 43 — forensic chain-of-custody manifests + BLAKE3 verified
# streaming. 14 keys cover the Settings → Provenance panel
# (heading, hint, toggles, TSA URL, signing-key management) plus
# the post-job manifest notification + the verify command's two
# headline result lines.
provenance-settings-heading = Forensische chain-of-custody
provenance-settings-hint = Onderteken elke kopieertaak met een BLAKE3 + ed25519-manifest. Reviewers kunnen de bestemmingsstructuur later opnieuw hashen en bewijzen dat er sinds de kopie geen byte is gewijzigd.
provenance-settings-enable-default = Elke nieuwe taak standaard ondertekenen
provenance-settings-show-after-job = Manifest tonen na elke voltooide taak
provenance-settings-tsa-url-label = Standaard-URL van RFC 3161-tijdstempelautoriteit
provenance-settings-tsa-url-hint = Optioneel. Indien ingesteld, dragen manifesten een gratis TSA-tijdstempel die bewijst dat de bytes op dit tijdstip bestonden. Laat leeg om over te slaan.
provenance-settings-keys-heading = Ondertekeningssleutels
provenance-settings-keys-generate = Nieuwe sleutel genereren
provenance-settings-keys-import = Sleutel importeren…
provenance-settings-keys-export = Publieke sleutel exporteren…
provenance-job-completed-title = Provenance-manifest opgeslagen
provenance-job-completed-body = { $count } bestanden ondertekend → { $path }
provenance-verify-clean = Manifest geldig voor { $count } bestanden; handtekening { $sig }; merkle-root OK.
provenance-verify-tampered = Manifest ONGELDIG — { $tampered } gemanipuleerd, { $missing } ontbreekt.
# Roadmap 17.5t — the forensic tab, wired: its key, its manifests.
# MT
provenance-job-completed-unsigned-body = { $count } bestanden vastgelegd, niet ondertekend → { $path }
provenance-stamp-failed = Het manifest is zonder tijdstempel geschreven: { $reason }
provenance-settings-keys-none = Nog geen ondertekeningssleutel: manifesten worden niet ondertekend.
provenance-settings-keys-locked = De ondertekeningssleutel van deze schijf staat in het referentiebestand: ontgrendel het in het Cloud-paneel om manifesten te ondertekenen.
provenance-settings-keys-replace-confirm = Ondertekeningssleutel vervangen? Manifesten die met de oude sleutel zijn ondertekend, blijven alleen met de bijbehorende publieke sleutel controleerbaar.
provenance-settings-keys-made = Er is een nieuwe ondertekeningssleutel gemaakt.
provenance-settings-keys-imported = De ondertekeningssleutel is geïmporteerd.
provenance-settings-keys-exported = De publieke sleutel is opgeslagen.

# Phase 44 — SSD-aware whole-drive sanitize (NVMe Sanitize / OPAL
# Crypto Erase) + the per-file shred refusal on copy-on-write
# filesystems. 16 keys cover the new "Drive sanitize" Settings
# subsection and the localized error messages.
sanitize-heading = Volledige schijf veilig wissen
sanitize-hint = NVMe Sanitize, OPAL Crypto Erase en ATA Secure Erase wissen een flashschijf op firmwareniveau in milliseconden. Overschrijven per bestand is zinloos op flash — meerdere shred-doorgangen verslijten alleen de NAND. Gebruik dit voor een echte purge.
sanitize-pick-device = Kies de schijf om te wissen
sanitize-mode-label = Wismethode
sanitize-mode-nvme-format = NVMe Format (met secure erase)
sanitize-mode-nvme-sanitize-block = NVMe Sanitize — Block Erase (traag, elke cel)
sanitize-mode-nvme-sanitize-crypto = NVMe Sanitize — Crypto Erase (direct)
sanitize-mode-ata-secure-erase = ATA Secure Erase (oudere SATA-SSD's)
sanitize-mode-opal-crypto-erase = TCG OPAL Crypto Erase (zelfversleutelende schijven)
sanitize-mode-apfs-crypto-erase = APFS Crypto Erase (FileVault-sleutel roteren, alleen macOS)
sanitize-confirm-1 = Dit vernietigt ELKE byte op { $device }. Dit kan niet ongedaan worden gemaakt.
sanitize-confirm-2 = Ik begrijp dat alle partities, alle bestanden en alle snapshots op { $device } permanent onleesbaar worden.
sanitize-confirm-3 = Typ de modelnaam van de schijf om door te gaan: { $model }
sanitize-running = { $device } wordt gewist ({ $mode }) — dit kan van milliseconden (crypto erase) tot tientallen minuten (block erase) duren. Schakel niet uit.
sanitize-completed = Wissen voltooid — { $device } is nu leeg.
ssd-honest-shred-meaningless = Shred per bestand op een copy-on-write-bestandssysteem (Btrfs / ZFS / APFS) kan de onderliggende blokken niet bereiken. Gebruik in plaats daarvan het veilig wissen van de hele schijf plus rotatie van de volledige-schijfversleutelingssleutel.
ssd-honest-advisory = Dit bestand staat op flash. Overschrijven per bestand kost NAND-slijtage en garandeert NIET dat de oorspronkelijke cellen onherstelbaar zijn. Wis voor gevoelige gegevens de hele schijf.

# Phase 44.1f post-review — placeholder toast for SanitizeTab
# buttons whose Tauri IPC has not yet landed.
sanitize-action-staged = Fase 44.1 — de IPC-bedrading voor deze actie komt in een vervolgcommit.

# Phase 45.3 — named-queue tab strip (Subfeature A). Tabs surface
# once the QueueRegistry holds at least one queue; the synthesised
# default tab keeps legacy single-queue jobs reachable.
queue-tab-default = Standaard
queue-tab-empty-state = Takenwachtrijen
queue-badge-tooltip = Openstaande en actieve taken in deze wachtrij

# Phase 45.4 — drag-progress-merge (Subfeature B). Drag a queue tab
# onto another to merge their job lists. The default tab is neither
# draggable nor a drop target; only registry queues participate.
queue-drag-hint = Sleep op een andere wachtrij om samen te voegen
queue-merge-confirm = Neerzetten om samen te voegen
queue-merge-toast = Wachtrijen samengevoegd

# Phase 45.5 — F2-queue UX (Subfeature C). F2 toggles
# `auto_enqueue_next` so every fresh enqueue piles into the running
# queue rather than spawning a parallel one. Status pill renders in
# the Footer; pulsing dot renders on the running tab.
queue-f2-active-hint = F2-modus: elke nieuwe taak belandt in deze wachtrij
queue-f2-toggled-on = F2-wachtrijmodus AAN — nieuwe taken sluiten aan bij de actieve wachtrij
queue-f2-toggled-off = F2-wachtrijmodus UIT — nieuwe taken starten parallelle wachtrijen
queue-f2-status-bar = F2-wachtrijmodus: AAN

# Phase 45.6 — tray destination targets (Subfeature D). Pinned
# destinations appear in the OS tray menu; clicking one arms it as
# the active drop target so the next file drop bypasses the
# DropStagingDialog. Settings → General hosts the list editor.
tray-target-section-title = Systeemvakbestemmingen
tray-target-section-hint = Vastgezette bestemmingen verschijnen in het systeemvakmenu. Klik er een aan om die als volgende sleepdoel scherp te zetten.
tray-target-empty = Nog geen systeemvakbestemmingen vastgezet.
tray-target-remove = Verwijderen
tray-target-add-label = Label
tray-target-add-path = Pad of backend-URI
tray-target-add = Toevoegen
tray-target-armed-toast = Zet je volgende bestand neer om het naar { $label } te sturen
tray-target-active-pill = → { $label }

# Phase 45.7 follow-up — pinned-destination validation errors. The
# `queue_pin_destination` IPC returns these Fluent keys verbatim
# when input fails the IPC-boundary checks; the toast layer renders
# them via `t(...)` (Toast.svelte detects kebab-case-lowercase and
# routes through the locale table). Phase 17e's `err-path-escape` /
# `err-destination-empty` cover the path-traversal + empty cases for
# a routed job (`start_copy`); the keys below are pin-specific.
err-pinned-destination-label-empty = Label van systeemvakbestemming mag niet leeg zijn.
err-pinned-destination-path-empty = Pad van systeemvakbestemming mag niet leeg zijn.
err-pinned-destination-label-too-long = Label van systeemvakbestemming is te lang (max. 64 tekens).
err-pinned-destination-path-too-long = Pad van systeemvakbestemming is te lang (max. 1024 tekens).
err-pinned-destination-label-invalid = Label van systeemvakbestemming bevat tekens die niet zijn toegestaan (regeleinde, return of NUL).
err-pinned-destination-path-invalid = Pad van systeemvakbestemming bevat tekens die niet zijn toegestaan (regeleinde, return of NUL).
err-pinned-destination-too-many = Je hebt de limiet van 50 systeemvakbestemmingen bereikt. Verwijder er een om een andere toe te voegen.

# Phase 46.6 — Settings → Plugins tab. The IPC layer in
# `apps/freally-ui/src-tauri/src/plugin_commands.rs` enumerates the
# per-user plugin store under `<config_dir>/plugins/`; the
# `PluginsTab.svelte` component renders these strings against the
# returned manifest + grant state.
settings-tab-plugins = Plug-ins
plugin-heading = Plug-ins
plugin-hint = Sandboxed WASM-plug-ins breiden Freally File Manager uit met aangepaste hooks. Elke plug-in draait onder CPU- en geheugenlimieten per aanroep en ziet alleen de hostcapabilities die je toekent.
plugin-list-empty = Nog geen plug-ins geïnstalleerd.
plugin-enabled = Ingeschakeld
plugin-disabled = Uitgeschakeld
plugin-hooks = Hooks
plugin-capabilities = Capabilities
plugin-no-capabilities = (geen)
plugin-directory = Locatie
plugin-install-from-file = Installeren vanuit bestand…
plugin-install-from-url = Installeren vanuit URL…
plugin-url-wasm = WASM-URL
plugin-url-manifest = Manifest-URL
plugin-url-hash = BLAKE3-hash
plugin-url-preview = Voorbeeld
plugin-url-confirm = Installatie bevestigen

# Phase 31b — power-policy settings (Power tab).
settings-tab-power = Energie
settings-power-hint = Beperk of pauzeer kopieën op basis van energiestatus: accu, gedoseerd/mobiel netwerk, presentatie/volledig scherm of thermische CPU-throttling.
settings-power-enabled = Energiebewuste beperking inschakelen
settings-power-battery = Op accu
settings-power-metered = Op een gedoseerd netwerk
settings-power-cellular = Op mobiel netwerk
settings-power-presentation = Tijdens presenteren
settings-power-fullscreen = In volledig scherm
settings-power-thermal = Bij thermische throttling
settings-power-continue = Doorgaan
settings-power-pause = Pauzeren
err-server-not-implemented = De servermodus is nog niet beschikbaar.
err-webhook-not-implemented = Webhook-bezorging is nog niet beschikbaar.

# Phase 47 — "why is this slow?" diagnostics (bottleneck badge + tooltip).
bottleneck-source-io = Bron I/O
bottleneck-dest-io = Bestemming I/O
bottleneck-network = Netwerk
bottleneck-antivirus = Antivirus
bottleneck-cpu = CPU
bottleneck-thermal = Thermisch
bottleneck-unknown = Onbekend
diag-aria = Knelpunt: { $cause }
diag-tooltip = Beperkt door { $cause } · { $rate }
diag-spark-aria = Doorvoer van de afgelopen minuut
diag-keeping-up = Houdt bij
diag-label = Diagnostiek

# Phase 48 — server mode + observability (Settings → Server).
settings-tab-server = Server
server-hint = Voer Freally File Manager uit als headless bestandsserver. Kies de protocollen om beschikbaar te stellen, stel het adres en de te delen map in en vereis optioneel authenticatie.
server-protocols = Protocollen
server-bind-addr = Bind-adres
server-root = Gedeelde map
server-readonly = Alleen-lezen (uploads en verwijderingen weigeren)
server-auth-mode = Authenticatie
server-auth-none = Geen
server-auth-bearer = Bearer-token
server-auth-basic = Basis (gebruikersnaam + wachtwoord)
server-auth-token = Token
server-auth-user = Gebruikersnaam
server-auth-password = Wachtwoord
otel-endpoint = OpenTelemetry-eindpunt
webhook-section = Webhooks
webhook-url = Webhook-URL
webhook-add = Webhook toevoegen
webhook-remove = Verwijderen
webhook-empty = Geen webhooks geconfigureerd.
webhook-pushover-token = Pushover-token
webhook-pushover-user = Pushover-gebruiker
server-start = Server starten
server-stop = Server stoppen
server-status-running = Actief op { $addr }
server-status-stopped = Gestopt
server-metrics-url = Statistieken
err-server-no-protocols = Selecteer ten minste één protocol voordat u de server start.
err-server-bind = Kan het serveradres niet binden. Mogelijk is het al in gebruik.

# Library drawer (Phase 49) — unified content-addressed repository view.
footer-library = Bibliotheek
library-title = Bibliotheek
library-loading = Repository laden…
library-unavailable = Repository niet beschikbaar
library-tab-live = Live
library-tab-snapshots = Snapshots
library-hero-savings = { $effective } effectieve gegevens geleverd · { $pct } bespaard
library-hero-empty = { $chunks } chunks opgeslagen — nog geen snapshots
library-stat-stored = Op schijf opgeslagen
library-stat-effective = Effectieve gegevens
library-stat-snapshots = Snapshots
library-stat-chunks = Unieke chunks
library-snapshot-empty = Nog geen snapshots
library-snapshot-files = { $n } bestanden
repo-kind-copy = Kopie
repo-kind-sync = Synchronisatie
repo-kind-version = Versie
repo-kind-backup = Back-up
# Phase 49o — snapshot diff / compare.
library-tab-compare = Vergelijken
repo-change-added = Toegevoegd
repo-change-removed = Verwijderd
repo-change-modified = Gewijzigd
repo-change-unchanged = Geen wijzigingen
repo-diff-summary = { $added } toegevoegd · { $removed } verwijderd · { $modified } gewijzigd
repo-diff-bytes-added = { $bytes } nieuw
repo-diff-pick-two = Kies twee snapshots om te vergelijken
# Phase 49r — statistics / reports.
library-tab-reports = Rapporten
report-growth-title = Opslaggroei
report-by-kind-title = Op type
report-top-files-title = Topbestanden
report-dedup-ratio = { $pct }% gededupliceerd
report-export = Rapport exporteren
report-exported = Rapport opgeslagen in { $path }
report-file-versions = { $n } versies
# Phase 49p — pinning / prune.
repo-pin = Vastmaken
repo-unpin = Losmaken
repo-pinned-badge = Vastgemaakt
repo-prune-title = Opschonen
repo-prune-keep-last = Nieuwste behouden
repo-prune-removed = { $n } snapshots opgeschoond
repo-prune-none = Niets op te schonen

# Phase 49c — back-upbronnen.
library-tab-sources = Bronnen
backup-add-source = Bron toevoegen…
backup-source-path-ph = Map om te back-uppen…
backup-exclude-ph = Uitsluitingspatronen (komma-gescheiden)
backup-now = Nu back-uppen
backup-remove = Verwijderen
backup-edit-name = Naam van de bron
backup-edit-excludes = Weglaten (patronen, door komma’s gescheiden)
backup-empty = Nog geen back-upbronnen
backup-never-run = Nooit geback-upt
backup-last-run = Laatste back-up { $when }
backup-running = Back-uppen… { $files } bestanden
backup-toast-started = { $label } back-uppen…
backup-toast-completed = { $label } geback-upt: { $files } bestanden
backup-toast-failed = Back-up van { $label } mislukt: { $reason }
# Phase 49e — per-source retention + prune.
backup-retention = Bewaarbeleid
backup-retention-keep-all = Alles behouden
backup-retention-last = Laatste { $n } behouden
backup-retention-days = Ouder dan { $days } dagen
backup-retention-gfs = GFS-rotatie
backup-prune-now = Nu opschonen
backup-prune-none = Niets op te schonen
backup-prune-confirm = { $count } momentopname(n) van deze bron snoeien volgens de bewaring? Ruimte vrijmaken geeft de ruimte vrij.
backup-prune-result = { $removed } momentopnames verwijderd · { $bytes } vrijgemaakt
# Phase 49f — per-source scheduling.
backup-schedule = Planning
backup-schedule-manual = Handmatig
backup-schedule-hourly = Elk uur
backup-schedule-daily = Dagelijks
backup-schedule-weekly = Wekelijks
backup-next-run = Volgende uitvoering { $when }
backup-not-scheduled = Niet gepland
# Phase 49g — source filters.
backup-include-ph = Insluitings-globs (door komma's gescheiden)
backup-skip-hidden = Verborgen overslaan
# Phase 49q — notifications.
notify-title = Meldingen
notify-on-success = Bij succes
notify-on-failure = Bij mislukking
notify-test = Test verzenden
notify-test-sent = Test verzonden naar { $n } bestemming(en)

# Phase 49d — herstelbrowser.
restore-browse = Herstellen…
restore-title = Herstellen vanuit momentopname
restore-select-all = Alles selecteren
restore-dest = Herstellen naar
restore-confirm = { $n } bestanden herstellen
restore-empty = Deze momentopname bevat geen bestanden
restore-conflict-body = { $count } geselecteerde bestanden bestaan al op de bestemming.
restore-conflict-overwrite = Overschrijven
restore-conflict-skip = Bestaande overslaan
restore-conflict-keep-both = Beide behouden
restore-toast-done = { $restored } hersteld, { $skipped } overgeslagen
restore-toast-failed = Herstellen mislukt: { $reason }
snapshot-forget = Vergeten

# Phase 49p — inline snapshot metadata editing
# MT
snapshot-field-label = Naam
snapshot-field-description = Beschrijving
snapshot-field-tags = Labels (door komma’s gescheiden)

snapshot-forget-toast = Momentopname vergeten — voer Ruimte vrijmaken uit om deze vrij te geven
library-reclaim = Ruimte vrijmaken
# Phase 49i — full compaction.
library-compact = Volledige compactie
library-compact-started = Compactie gestart — bekijk Taken
# Phase 49h — compression.
library-stat-compression = Bespaard door compressie
storage-compression = Compressie
storage-compression-off = Uit
storage-compression-auto = Automatisch (niet-comprimeerbare overslaan)
storage-compression-always = Altijd
storage-compression-restart = Wordt bij volgende start toegepast
# Phase 49j — tasks & progress center.
footer-tasks = Taken
tasks-title = Taken
tasks-empty = Nog geen taken
tasks-running = Actief
tasks-recent = Recent
tasks-cancel = Annuleren
task-state-running = Actief
task-state-completed = Voltooid
task-state-failed = Mislukt
task-state-cancelled = Geannuleerd
# Phase 49k — repository setup/connect wizard.
repo-wizard-title = Repository verbinden
repo-wizard-create-tab = Nieuw aanmaken
repo-wizard-connect-tab = Bestaande verbinden
repo-field-name = Naam
repo-field-path = Locatie
repo-field-password = Wachtwoordzin (optioneel)
repo-action-create = Aanmaken
repo-action-connect = Verbinden
repo-action-browse = Bladeren…
repo-switcher-label = Repository
repo-action-forget = Vergeten
repo-action-change-pass = Wachtwoordzin wijzigen…

# Phase 50i — repository access key slots
# MT
repo-keys-title = Toegangssleutels
repo-keys-empty = Deze repository heeft geen wachtwoordzin-slot.
repo-key-label = Label
repo-key-password = Nieuw wachtwoord
repo-key-auth = Bestaand wachtwoord
repo-action-add-key = Sleutel toevoegen
repo-action-remove-key = Intrekken
repo-action-recovery = Herstelsleutel genereren

# Phase 50h — repository replication (3-2-1)
# MT
repo-action-replicate = Repliceren naar…

# Phase 50g — per-repository pack storage backend
# MT
repo-remote-label = Packopslag
repo-remote-local = Lokale schijf
repo-remote-restart = Wijzigingen gelden vanaf de volgende start.
repo-remote-unknown = Die remote is niet geconfigureerd.
repo-remote-not-empty = Deze repository bevat al gegevens. De pakketopslag kan alleen worden gekozen zolang deze leeg is — repliceer in plaats daarvan naar een nieuwe repository.

repo-replicate-done = Gerepliceerd: { $copied } momentopname(n) gekopieerd, { $skipped } al aanwezig
repo-replicate-same-path = De bestemming is dezelfde repository als de bron.
repo-replicate-password = Wachtwoordzin van de bestemming (als die er een heeft)

repo-recovery-once = Bewaar deze nu — hij wordt maar één keer getoond:

repo-password-old = Huidige wachtwoordzin
repo-password-new = Nieuwe wachtwoordzin
repo-error-exists = Op deze locatie bestaat al een repository
repo-error-not-found = Geen repository gevonden op deze locatie
repo-error-bad-pass = Onjuiste wachtwoordzin
repo-note-no-encryption = De wachtwoordzin regelt alleen de toegang; versleuteling in rust komt in een latere versie
repo-confirm-forget = "{ $name }" uit de lijst verwijderen? Je gegevens blijven op de schijf.
repo-toast-created = Repository "{ $name }" aangemaakt
repo-toast-connected = Verbonden met "{ $name }"
repo-toast-pass-changed = Wachtwoordzin bijgewerkt
# Phase 49l — Sources dashboard.
library-tab-overview = Overzicht
library-source-empty = Nog geen bronnen
library-source-unknown = (niet-opgegeven bron)
library-source-snapshots = { $n } momentopnamen
library-source-latest = Laatste { $when }
# Phase 49n — verify & repair.
repo-action-verify = Verifiëren
repo-action-verify-deep = Verifiëren (alle gegevens lezen)
repo-action-repair = Repareren…
repo-verify-clean = { $files } bestanden / { $chunks } blokken geverifieerd — geen schade
repo-verify-damaged = { $missing } ontbreekt, { $corrupt } beschadigde blokken
repo-repair-confirm = { $n } momentopnamen verwijderen die niet meer hersteld kunnen worden?
repo-repair-removed = { $n } beschadigde momentopnamen verwijderd
repo-repair-none = Niets te repareren — de repository is schoon
repo-gc-done = { $bytes } vrijgemaakt ({ $chunks } blokken)
restore-toast-partial = { $restored } hersteld, { $skipped } overgeslagen, { $failed } mislukt

# More Freally apps (embedded Central panel) — host chrome
# First-run EULA acceptance gate.
eula-title = Licentieovereenkomst voor eindgebruikers
eula-version = Versie { $version }
eula-intro = Lees de onderstaande overeenkomst. U moet deze accepteren voordat u Freally File Manager kunt gebruiken.
eula-scroll-hint = Scrol naar het einde om "Ik ga akkoord" in te schakelen.
eula-thanks = Bedankt voor het lezen.
eula-agree = Ik ga akkoord
eula-decline = Weigeren & afsluiten
eula-error = Kon acceptatie niet opslaan: { $error }

# FFM-M01 — Explorer copy-verb takeover.
settings-intercept-copy-unsupported = Kopie-onderschepping is alleen beschikbaar op Windows.
settings-intercept-copy-needs-menu = Schakel eerst de contextmenu-integratie in — de kopie-handler moet geregistreerd zijn voordat onderschepping het kan overnemen.
settings-revert-copy-handler = Terug naar Windows-kopieerhandler
toast-copy-handler-reverted = Teruggezet naar de Windows-kopieerhandler
settings-context-menu-hint = Registreert of verwijdert Freally's contextmenu en kopieerhandler in het besturingssysteem (per gebruiker, geen admin).
paste-chooser-title = Kopiëren & plakken
first-run-copy-later = Freally start met Windows mee om ze op te vangen. U kunt dit later wijzigen in Instellingen → Shell.
first-run-copy-ask-hint = Kies bij elk plakken Windows Verkenner of Freally File Manager
first-run-copy-ask = Elke keer vragen
first-run-copy-freally-hint = Maak het de standaard kopieerhandler: elk plakken en slepen kopieert met Freally
first-run-copy-freally = Freally File Manager
first-run-copy-lead = Als u bestanden plakt of sleept in Windows Verkenner:
first-run-copy-title = Wie kopieert bestanden in Verkenner?
paste-chooser-moving = { $count } item(s) verplaatsen naar
paste-chooser-copying = { $count } item(s) kopiëren naar
paste-chooser-close = Sluiten
paste-chooser-files = { $count } bestand(en) — kies een bestemming
paste-chooser-system-copy = Windows Verkenner
paste-chooser-system-move = Windows Verkenner
paste-chooser-system-hint = De kopie van Windows zelf
paste-chooser-freally-copy = Freally File Manager
paste-chooser-freally-move = Freally File Manager
paste-chooser-freally-hint = Geverifieerde byte-exacte overdracht
settings-paste-engine = Kopieerhandler (plakken en slepen in Verkenner)
settings-paste-engine-ask = Elke keer vragen
settings-paste-engine-freally = Freally File Manager (standaard kopieerhandler)
settings-paste-engine-windows = Windows Verkenner
settings-paste-engine-hint = Wie kopieert wat u plakt of sleept in Windows Verkenner.
toast-system-paste-done = { $items } item(s) geplakt

# FFM-M02 — transactional undo.
undo-title-copy = Kopiëren ongedaan maken — gekopieerde bestanden verwijderen?
undo-title-move = Verplaatsen ongedaan maken — bestanden terugzetten?
undo-summary = { $ready } van { $total } item(s) kunnen ongedaan worden gemaakt; de rest is gewijzigd, verdwenen of conflicteert.
undo-action-trash = Naar prullenbak
undo-action-move-back = Terugzetten
undo-status-ready = Gereed
undo-status-skip-missing = Ontbreekt — overgeslagen
undo-status-skip-changed = Gewijzigd — overgeslagen
undo-status-conflict = Oorspronkelijk pad bezet
undo-cancel = Annuleren
undo-confirm = { $count } item(s) ongedaan maken
toast-undo-done = Ongedaan maken voltooid: { $done } gedaan, { $skipped } overgeslagen, { $failed } mislukt
toast-undo-nothing = Niets om ongedaan te maken
history-undo = Ongedaan maken
history-undo-hint = Keert deze taak om: gekopieerde bestanden gaan naar de prullenbak, verplaatste keren terug naar hun oorspronkelijke locatie

# FFM-M03 — trash-aware delete.
menu-trash-source = Bron naar prullenbak verwijderen
trash-confirm = Naar de prullenbak sturen?
{ $path }
toast-trash-done = Naar prullenbak verplaatst: { $trashed } item(s), { $failed } mislukt
settings-safety-confirm-trash = Bevestigen voor verwijderen naar prullenbak
settings-safety-move-to-trash = Verplaatste bronbestanden naar prullenbak
settings-safety-move-to-trash-hint = Bij een verplaatsing de bron naar de prullenbak sturen in plaats van te verwijderen — een herstelbare verplaatsing.

# FFM-M04/M05 — eject + keep-awake.
menu-eject-destination = Doelvolume uitwerpen
toast-eject-done = Volume uitgeworpen — veilig te verwijderen
toast-eject-failed = Uitwerpen mislukt: { $error }
settings-power-keep-awake = Computer wakker houden terwijl taken lopen
settings-power-keep-awake-hint = Houdt een systeemvergrendeling vast (geen slaapstand of screensaver) zolang een taak kopieert.

# FFM-M06 — content-aware collision policies.
collision-policy-skip-identical-else-overwrite = Alleen overschrijven als de inhoud verschilt
collision-policy-skip-identical-else-prompt = Overslaan indien identiek, anders vragen

# FFM-M07 — failed-file ledger + retry.
history-retry-failed = Mislukte opnieuw
history-retry-failed-hint = Kopieer alleen de bestanden die in deze taak mislukten
history-export-failed = Mislukte exporteren
history-export-failed-hint = Sla de lijst met mislukte bestanden op als CSV / TXT / JSON
toast-retry-failed-none = Geen mislukte bestanden om opnieuw te proberen
toast-retry-failed-queued = { $count } mislukt(e) bestand(en) opnieuw in wachtrij
toast-failed-exported = Lijst met mislukte geëxporteerd

# FFM-M08 — checksum sidecars.
menu-create-checksums = Controlesommen maken (SHA-256)
toast-checksums-created = Controlesommen geschreven voor { $files } bestand(en)
sidecar-verify-clean-title = Alle bestanden geverifieerd
sidecar-verify-bad-title = Verificatie van controlesommen mislukt
sidecar-verify-summary = { $ok } OK, { $failed } mislukt, { $missing } ontbreekt
sidecar-verify-failed = Komt niet overeen
sidecar-verify-missing = Ontbreekt
sidecar-verify-close = Sluiten

# FFM-M09 — hash inspector + clipboard compare.
footer-hash = Hash
hash-inspector-title = Hash-inspecteur
hash-inspector-algo-label = Algoritme
hash-inspector-add-files = Bestanden toevoegen…
hash-inspector-add-folders = Mappen toevoegen…
hash-inspector-run = Hashen
hash-inspector-hashing = Bezig met hashen…
hash-inspector-clear = Wissen
hash-inspector-close = Sluiten
hash-inspector-empty = Kies bestanden of mappen en hash ze.
hash-inspector-compare-label = Vergelijken met een hash
hash-inspector-compare-placeholder = Plak een hash, een checksumregel of een SFV-regel
hash-inspector-compare-invalid = Dat lijkt geen hash te zijn.
hash-inspector-pair-identical = De twee bestanden zijn identiek
hash-inspector-pair-different = De twee bestanden verschillen
hash-inspector-truncated = De eerste { $rows } bestanden worden getoond; de rest van de selectie is overgeslagen.

# FFM-M10 — copy-verification certificate export.
history-export-certificate = Certificaat
history-export-certificate-hint = Exporteer deze taak als afdrukbaar HTML-/CSV-/JSON-verificatiecertificaat
certificate-sign-prompt = Het certificaat ondertekenen met een ed25519-privésleutel? Annuleren exporteert het zonder ondertekening.
certificate-key-picker-title = Kies de ed25519-ondertekeningssleutel (PKCS#8 PEM)
toast-certificate-exported = Certificaat geëxporteerd ({ $files } bestand(en))
toast-certificate-exported-signed = Ondertekend certificaat geëxporteerd ({ $files } bestand(en))

# FFM-M11 — verify-only re-audit.
footer-reaudit = Opnieuw verifiëren
history-reverify = Opnieuw verifiëren
history-reverify-hint = Hasht de bron en bestemming van deze taak opnieuw en meldt afwijkingen (schrijft niets)
reaudit-title = Alleen-verifiëren audit
reaudit-hint = Hasht een bron/bestemming-paar opnieuw en meldt afwijkingen — schrijft niets
reaudit-pick-source = Kies de bronmap om opnieuw te verifiëren
reaudit-pick-destination = Kies de bestemmingsmap om mee te vergelijken
reaudit-clean-title = Geen afwijking — de bomen komen overeen
reaudit-drift-title = Afwijking gevonden
reaudit-summary = { $ok } gelijk, { $differs } afwijkend, { $missing } ontbrekend, { $extra } extra, { $errors } onleesbaar ({ $algo })
reaudit-status-differs = Wijkt af
reaudit-status-missing = Ontbreekt op bestemming
reaudit-status-extra = Alleen op bestemming
reaudit-status-error = Onleesbaar
reaudit-close = Sluiten

# FFM-M12 — cross-filesystem filename doctor.
doctor-title = Bestandsnaamdokter
doctor-summary = { $flagged } van { $scanned } naam/namen die de bestemming ({ $target }) niet aankan
doctor-issue-reserved-name = Gereserveerde apparaatnaam
doctor-issue-illegal-char = Ongeldig teken
doctor-issue-trailing-dot-space = Punt of spatie aan het einde
doctor-issue-component-too-long = Naam te lang
doctor-issue-path-too-long = Pad te lang
doctor-issue-case-collision = Hoofdlettersbotsing
doctor-no-rename = Geen veilige hernoeming
doctor-apply = { $count } bestand(en) hernoemen
doctor-toast-applied = { $renamed } hernoemd, { $failed } mislukt

# FFM-M13 — file-list import as a copy source.
action-import-list = Lijst importeren…
filelist-title = Bestandslijst importeren
filelist-hint = Gebruik een TXT-/CSV-/JSON-lijst met paden als bronset van de taak
filelist-picker-title = Kies een bestandslijst (TXT / CSV / JSON)
filelist-summary = { $found } bestand(en) gevonden, { $missing } ontbrekend
filelist-missing-header = { $count } pad(en) uit de lijst bestaan niet meer
filelist-preserve-structure = Mapstructuur behouden ten opzichte van een hoofdmap
filelist-relative-root-placeholder = Relatieve hoofdmap
filelist-toast-queued = { $files } bestand(en) uit de lijst in de wachtrij
filelist-toast-empty = Die lijst bevatte geen paden

# FFM-M14 — preflight / dry-run report export.
preflight-report-action = Plan exporteren
preflight-report-hint = Sla deze proefrun op als HTML / CSV / JSON voordat er iets wordt gekopieerd
preflight-report-toast = Plan geëxporteerd — { $files } bestand(en), { $findings } naambevinding(en)

# FFM-M15 — damaged-media salvage.
footer-salvage = Redden
salvage-title = Redden van beschadigde media
salvage-hint = Herstelt alles wat leesbaar is uit een defect bestand, brengt het onleesbare in kaart en probeert de volgende keer alleen de gaten opnieuw
salvage-pick-source = Kies het te redden bestand
salvage-pick-destination = Waar de geredde kopie wordt geschreven
salvage-toast-complete = Redding voltooid — { $bytes } byte(s), geen gaten
salvage-toast-gaps = { $bytes } byte(s) gered; { $missing } byte(s) onleesbaar in { $gaps } gat(en)

# FFM-M16 — whole-job elevated batch with a consent ledger.
history-elevate-batch = Alles verhogen
history-elevate-batch-hint = Probeer alle paden van deze taak met geweigerde rechten opnieuw met één toestemming
elevate-batch-none = Geen paden met geweigerde rechten om te verhogen
elevate-batch-confirm = Eén rechtenverhoging verlenen voor { $count } pad(en)? ({ $skipped } andere fout(en) zijn hiermee niet op te lossen.) De helper kopieert deze paden:
elevate-batch-toast = Verhoogde batch — { $copied } gekopieerd, { $failed } mislukt

# ===== Build 3 (FFM-M17..M24) =====

# FFM-M23
err-source-changed = Het bronbestand is tijdens het lezen gewijzigd
job-source-changed = Bron gewijzigd tijdens het kopiëren
settings-source-stability-label = Als een bronbestand tijdens het kopiëren verandert
settings-source-stability-description = Controleert grootte en tijdstempel van elke bron opnieuw na het lezen. Verificatie alleen kan dit niet ontdekken.
settings-source-stability-off = Niet controleren
settings-source-stability-warn = Waarschuwen en bestand markeren
settings-source-stability-recopy = Bestand opnieuw kopiëren
settings-source-stability-fail = Bestand als mislukt markeren

# FFM-M17
err-schedule-id-invalid = Ongeldige planningsidentificatie
err-schedule-label-invalid = Ongeldige planningsnaam
err-schedule-verb-invalid = Een planning kan alleen kopiëren of verplaatsen
err-schedule-trigger-invalid = Ongeldig planningstijdstip
err-schedule-too-many = Te veel geplande taken
err-schedule-install-failed = De systeemplanner heeft deze planning geweigerd
err-schedule-remove-failed = De systeemplanner kon deze planning niet verwijderen
err-schedule-no-program = Kan de locatie van deze toepassing niet bepalen
err-schedule-portable = Planning is niet beschikbaar in draagbare modus
settings-schedules-title = Geplande taken
settings-schedules-empty = Nog geen geplande taken.
settings-schedule-add = Planning toevoegen
settings-schedule-trigger-hourly = Elk uur
settings-schedule-trigger-daily = Elke dag
settings-schedule-trigger-weekly = Elke week
settings-schedule-next-run = Volgende uitvoering
settings-schedule-missed = Een gemiste uitvoering zo snel mogelijk alsnog uitvoeren
settings-schedule-missed-unsupported = Dit systeem voert een gemiste planning altijd uit bij het ontwaken.
settings-schedule-not-installed = Ontbreekt in de systeemplanner

# FFM-M18
err-affinity-too-many = Te veel schijfwachtrijgroepen
err-affinity-name-invalid = Ongeldige groepsnaam
err-affinity-name-duplicate = Een andere groep gebruikt deze naam al
err-affinity-prefixes-invalid = Een groep heeft minstens één map nodig
err-affinity-workers-invalid = Ongeldig aantal werkprocessen
settings-affinity-title = Schijfwachtrijen
settings-affinity-description = Bepaal zelf welke bestemmingen één overdrachtswachtrij delen wanneer schijfdetectie het mis heeft.
settings-affinity-add = Groep toevoegen
settings-affinity-workers = Werkprocessen
settings-affinity-workers-auto = Automatisch

# FFM-M19
err-queue-unknown = Onbekende wachtrij
action-boost = Voorrang geven
action-clear-boost = Voorrang opheffen
action-move-to-queue = Naar wachtrij verplaatsen

# FFM-M20
err-favorite-label-invalid = Ongeldige favorietnaam
err-favorite-kind-invalid = Ongeldig favoriettype
err-favorite-hotkey-invalid = Ongeldige sneltoets
err-favorite-too-many = Te veel favorieten
settings-favorites-title = Favorieten
settings-favorites-empty = Nog geen favorieten.
settings-favorites-add = Favoriet toevoegen
favorites-recent-title = Recente paren
favorites-kind-source = Bron
favorites-kind-destination = Bestemming
favorites-kind-pair = Paar

# FFM-M21
err-shell-portable = Shell-integratie is niet beschikbaar in draagbare modus
settings-portable-title = Draagbare modus
settings-portable-active = De draagbare modus is actief. Instellingen, geschiedenis en journaals worden opgeslagen in { $path }.
settings-portable-keychain-warning = Cloudreferenties staan in een versleuteld bestand op het draagbare station, ontgrendeld met een zelfgekozen wachtwoordzin — ze worden niet op deze computer opgeslagen. Bent u de wachtwoordzin kwijt, dan zijn de referenties niet te herstellen.

# FFM-M21 — portable credential store (age-encrypted file)
# MT
cloud-error-credentials-locked = Cloudreferenties zijn vergrendeld. Ontgrendel het referentiebestand op dit station om deze backend te gebruiken.
cloud-error-credentials-bad-passphrase = Die wachtwoordzin opent het referentiebestand niet.
cloud-error-credentials-empty-passphrase = Voer een wachtwoordzin in.
cloud-error-credentials-not-portable = Deze installatie bewaart referenties in de systeemsleutelhanger, dus er valt niets te ontgrendelen.
portable-credentials-title = Draagbare cloudreferenties
portable-credentials-unlock-body = Voer de wachtwoordzin in die het referentiebestand op dit station beschermt.
portable-credentials-create-body = Kies een wachtwoordzin om cloudreferenties op dit station te beschermen. Deze kan niet worden hersteld als u haar vergeet.
portable-credentials-passphrase-label = Wachtwoordzin
portable-credentials-unlock-action = Ontgrendelen
portable-credentials-lock-action = Vergrendelen


# FFM-M24
err-autostart-portable = Starten bij aanmelden is niet beschikbaar in draagbare modus
err-autostart-failed = Kan de instelling voor starten bij aanmelden niet wijzigen
settings-autostart-label = Freally starten bij aanmelden
settings-autostart-description = Start geminimaliseerd in het systeemvak, zodat shell-integratie, sneltoetsen, bewakingen en planningen vanaf het aanmelden actief zijn.
settings-autostart-unavailable-portable = Niet beschikbaar in draagbare modus — een opstartvermelding zou naar deze verwisselbare schijf wijzen.
settings-autostart-unavailable-platform = Starten bij aanmelden is niet beschikbaar op dit systeem.

# ===== Build 3 panel labels =====

action-edit = Bewerken
action-remove = Verwijderen
action-save = Opslaan
action-browse = Bladeren…
settings-tab-schedules = Planningen
settings-tab-queues = Schijfwachtrijen
settings-tab-favorites = Favorieten
settings-schedule-name = Naam
settings-schedule-verb = Actie
settings-schedule-verb-copy = Kopiëren
settings-schedule-verb-move = Verplaatsen
settings-schedule-manifest = Bestandslijst
settings-schedule-destination = Bestemming
settings-schedule-when = Frequentie
settings-schedule-weekday = Dag van de week (0 = zondag)
settings-schedule-hour = Uur
settings-schedule-minute = Minuut
settings-affinity-name = Groepsnaam
settings-affinity-paths = Mappen
settings-affinity-path-add = Map toevoegen…
settings-favorites-name = Naam
settings-favorites-kind = Type
settings-favorites-path = Map
settings-favorites-destination = Bestemming

# FFM-M22 — screen-reader queue announcement
a11y-queue-status = { $running } bezig, { $done } klaar, { $failed } mislukt

err-favorite-id-invalid = Ongeldige favoriet-id

# Previously hard-coded in the Svelte markup, so they stayed English
# in every locale. Product names (Freally File Manager, PeerJS) and
# the IAM / TRIM / QR / ID initialisms are intentionally untranslated.
remote-account-name = Accountnaam
remote-service-account = Serviceaccount
remote-client-id = Client-ID
remote-secret = Geheim (toegangssleutel / wachtwoord / token)
remote-job-name = Taaknaam
remote-instance-size = Instantiegrootte
remote-iam-role = IAM-rol / -identiteit
pair-always-connect = Altijd verbinden met mobiele app
pair-broker-url = PeerJS-broker-URL (leeg = openbare standaard)
pair-devices-heading = Gekoppelde apparaten
pair-onboarding-title = Download de mobiele metgezel-app van Freally File Manager
pair-onboarding-loading-qr = QR laden…
sanitize-confirm-backup = Ik bevestig dat ik een back-up heb van alle gegevens die ik wil behouden
sanitize-model-mismatch = De modelnaam van de schijf komt niet overeen.
sanitize-trim-heading = TRIM van vrije ruimte
details-avg-speed = Gem. snelheid
pair-onboarding-body = Volg de kopieer- en verplaatstaken van je desktop vanaf je telefoon via een privé-WebRTC-verbinding: pauzeer, hervat of annuleer ze, en start eerdere opnieuw. Scan de QR hieronder met je telefooncamera om de installatie-URL in je browser te openen en tik daarna op "Zet op beginscherm" — geen App Store nodig.
pair-onboarding-have-app = Ik heb de app, nu koppelen
pair-onboarding-later = Misschien later
pair-no-device-warning = Automatisch verbinden staat aan, maar er is nog geen telefoon gekoppeld. Installeer de mobiele PWA van Freally File Manager op je telefoon (scan de QR hieronder met je camera) en klik daarna op "Koppelen starten" zodat de desktop weet waarheen te verbinden.
pair-desktop-peer-id = Desktop-peer-id:
sanitize-probe = Mogelijkheden opvragen
sanitize-run = Wissen uitvoeren
sanitize-run-trim = TRIM van vrije ruimte uitvoeren

## The copy handler (2026-11-17)
settings-shell-integration = Shell-integratie
settings-register-copy-handler = Kopieerhandler registreren
settings-register-copy-handler-hint = Slepen en neerzetten met de linkermuisknop, en Kopiëren en Plakken in Verkenner afhandelen.
settings-default-copy-handler = Freally File Manager als standaard kopieerhandler gebruiken
settings-copy-handler-scroll-lock = Alleen als Scroll Lock uit staat
copy-rivals-title = Een andere kopieerhandler is eerst: { $names }
copy-rivals-lead = Freally File Manager is nu je standaard kopieerhandler, maar deze neemt de kopieën van Verkenner eerder over.
copy-rivals-remove = Verwijderen, Freally File Manager kopieert
copy-rivals-remove-hint = { $names } blijft geïnstalleerd. Zet de eigen optie weer aan om hem opnieuw standaard te maken. Verkenner start opnieuw om af te ronden.
copy-rivals-permission = Windows vraagt eerst om toestemming.
copy-rivals-keep = Niet nu
copy-rivals-keep-hint = { $names } kan de kopieën van Verkenner nog steeds eerst overnemen.
copy-rivals-working = Bezig met verwijderen. Windows vraagt mogelijk om toestemming, daarna start Verkenner opnieuw.
copy-rivals-done = Verwijderd. Freally File Manager doet nu de kopieën van Verkenner.
copy-rivals-failed = Kon niet verwijderen: { $error }
settings-win11-menu = Eerste snelmenu van Windows 11
settings-win11-menu-hint = Zonder dit staan de items van Freally onder ‘Meer opties weergeven’. Toevoegen vraagt één keer om toestemming van Windows.
settings-win11-menu-on = In het eerste menu
settings-win11-menu-off = Onder ‘Meer opties weergeven’
settings-win11-menu-add = Toevoegen
settings-win11-menu-remove = Verwijderen
settings-win11-menu-failed = Kon het menu van Windows 11 niet wijzigen: { $error }
settings-jobs-at-once = Taken tegelijk
settings-jobs-at-once-hint = De rest wacht in de wachtrij en start op volgorde. 0 voert alles tegelijk uit.

## The main window (2026-11-17)
history-status-succeeded = Klaar
history-status-failed = Mislukt
history-status-cancelled = Gestopt
history-status-running = Bezig
history-remove = Uit geschiedenis verwijderen
window-jobs-count = Taken: { $count }
window-running = Bezig
window-jobs-in-line = Taken in de rij
window-stop = Stoppen
window-unattended = Onbeheerd
window-unattended-hint = Tijdens deze taak niets vragen: een bestand dat er al is, of dat mislukt, wordt overgeslagen
window-verify-when-done-hint = Als deze taak klaar is, elk gekopieerd bestand met de bron vergelijken
window-speed-graph = Kopieersnelheid in de tijd
window-files-done = Gekopieerd
window-file-progress = Het bestand dat wordt gekopieerd
window-total-progress = De hele taak
window-new-job = Nieuwe taak
window-restarted = Opnieuw gestart
window-clear-history = Geschiedenis wissen…
window-clear-history-confirm = Alle taken uit de geschiedenis verwijderen? De bestanden zelf blijven.
window-tab-files = Bestandenlijst
window-tab-target = Doel
window-tab-options = Opties
window-tab-status = Status
window-tab-log = Logboek
window-job = De taak
window-source = Bron
window-target = Doel
window-no-files = Geen bestanden toegevoegd
window-no-target = Geen doel
window-actions = Taakacties
window-copy = Kopiëren…
window-move = Verplaatsen…
window-test = Testen
window-verify = Controleren
window-tabs = Weergaven van de taak
window-target-browse = Bladeren…
window-target-placeholder = Typ of plak een map
window-free = { $size } vrij
window-target-star = Als favoriet bewaren
window-target-favorites = Favorieten en recent
window-target-none = Favorieten en recente doelen staan hier.
window-target-open = Open in bestandsbeheer
window-target-open-none = Geen mapvenster open.
window-target-drives = Stations
window-drive-free = { $free } / { $total } vrij
window-drive-used = Gebruikte ruimte
window-options-along = Mee kopiëren
window-options-data = Gegevens
window-options-times = Tijdstempels
window-options-attributes = Kenmerken en rechten
window-options-sparse = Sparse bestanden blijven sparse
window-options-motw = Gedownload-markering
window-options-forks = Resource forks
window-options-security = Beveiliging
window-options-acl = Toegangslijsten (ACL)
window-options-owner = Beveiligingsmetadata
window-options-selinux = SELinux-labels
window-options-transfer = Overdracht
window-options-exists = Als een bestand bestaat
window-options-exists-ask = Mij vragen
window-options-exists-skip = Overslaan
window-options-exists-overwrite = Overschrijven
window-options-exists-newer = Overschrijven als ouder
window-options-exists-both = Beide houden
window-options-exists-identical = Overslaan als gelijk, anders vragen
window-options-hash = Controleren met
window-options-hash-off = Geen controle
window-options-buffer = Buffer
window-options-threads = Threads
window-options-auto = Automatisch
window-options-locked = Vergrendelde bestanden
window-options-locked-retry = Opnieuw proberen
window-options-locked-snapshot = Kopiëren uit een schaduwkopie
window-options-flush = Naar schijf schrijven voor het einde
window-options-hint = Gelden voor de volgende taak die je hier start. Opslaan als standaard maakt ze voor elke taak.
window-options-save-default = Opslaan als standaard
window-options-reset-default = Standaard herstellen
window-options-saved = Opgeslagen als standaard voor elke taak.
window-files-all = Alles
window-files-copied = Gekopieerd
window-files-skipped = Overgeslagen
window-files-failed = Mislukt
window-files-filter = Toon
window-files-none = Geen bestanden om te tonen.
window-files-more = De eerste { $shown } worden getoond.
window-status-state = Status
window-status-started = Gestart
window-status-elapsed = Duur
window-status-files = Bestanden
window-status-bytes = Grootte
window-status-speed = Snelheid
window-status-left = Resterende tijd
window-status-error = Laatste fout
window-status-finished = Klaar om
window-status-failed = Mislukte bestanden
window-status-hash = Gecontroleerd met
window-status-running = Lopende taken
window-status-errors = Fouten
window-log-none = Er ging niets mis.
window-history-column = Geschiedeniskolom
window-compact = Compacte weergave
window-compact-idle = Er wordt niets gekopieerd
window-compact-in-flight = Bestanden onderweg
window-compact-none = Geen bestand onderweg
window-compact-expand = Uitvouwen
paste-chooser-system-mac = Finder
paste-chooser-system-mac-hint = De eigen kopie van Finder
paste-chooser-system-linux = Je bestandsbeheer
paste-chooser-system-linux-hint = De eigen kopie van het bestandsbeheer

# Asked before an action that cannot be undone (S-68)
snapshot-forget-confirm = Deze momentopname vergeten? Deze kan daarna niet meer worden hersteld.
repo-prune-confirm = De nieuwste { $n } momentopname(n) bewaren en de rest vergeten? Vastgezette momentopnamen blijven behouden.
repo-key-remove-confirm = De toegangssleutel “{ $name }” intrekken? Deze kan deze repository dan niet meer openen.
remote-remove-confirm = De backend “{ $name }” en de opgeslagen inloggegevens verwijderen? De bestanden die daar staan, blijven ongemoeid.
backup-source-remove-confirm = Deze back-upbron verwijderen? De momentopnamen die al gemaakt zijn, blijven in de repository.
schedule-remove-confirm = Deze planning verwijderen? Deze wordt ook uit de taakplanner van het systeem verwijderd.
settings-profile-delete-confirm = Het profiel “{ $name }” verwijderen?
resume-discard-one-confirm = Deze overdracht niet hervatten? De voortgang wordt weggegooid en kan later niet meer worden hervat.
resume-discard-all-confirm = Alle onderbroken overdrachten weggooien? Geen ervan kan later worden hervat.

# Settings ▸ Accessibility (2026-12-05)
settings-tab-accessibility = Toegankelijkheid
settings-accessibility-hint = Kleuren met een betekenis worden voor de gekozen modus opnieuw gekleurd; elke betekenis heeft ook een woord of een teken.
settings-color-vision = Kleurenzien
settings-color-vision-none = Standaard
settings-color-vision-red-green = Rood-groen
settings-color-vision-blue-yellow = Blauw-geel
settings-color-vision-mono = Monochroom
settings-contrast = Contrast
settings-contrast-system = Volgens het systeem
settings-contrast-normal = Normaal
settings-contrast-high = Hoog
settings-motion = Beweging
settings-motion-system = Volgens het systeem
settings-motion-on = Beperkt
settings-motion-off = Volledig
settings-text-size = Tekstgrootte

# Roadmap 17.5aj — the copy chain: each copy from Explorer its own small panel.
chain-panel = Een kopie in de kopieerketen
chain-waiting = Wacht op zijn beurt op dit station
chain-copying = Kopiëren
chain-moving = Verplaatsen
chain-copying-verifying = Kopiëren { $copied }% · Controleren { $verified }%
chain-paused = Gepauzeerd
chain-done = Klaar
chain-done-problems = Klaar, met problemen om te bekijken
chain-failed = Mislukt: { $reason }
chain-cancelled = Geannuleerd
chain-files = { $done } van { $total } bestanden
chain-progress = Voortgang
chain-move = De keten verplaatsen (slepen of pijltoetsen)
chain-expand = In het volledige venster tonen
chain-close = Sluiten
chain-cancel = De kopie annuleren
chain-show-problems = Tonen wat er misging
chain-in-window = Deze kopie uit de kopieerketen wordt hier getoond.
chain-restore = Terug naar de keten

# The owner's choices, 2026-12-05: S3, R2, B2 and Google Cloud Storage held (docs/legal-review.md).
remote-kind-held = Niet beschikbaar: deze dienst ondertekent zijn verzoeken met een gepatenteerde methode

# A copy a crash cut short (the owner's choice, 2026-12-05: its re-run finishes it).
status-interrupted = Onderbroken
history-status-interrupted = Onderbroken: voer het opnieuw uit om het af te maken
