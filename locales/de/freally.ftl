app-name = Freally File Manager v1.1.0
window-title = Freally File Manager v1.1.0
shred-ssd-advisory = Warnung: Dieses Ziel liegt auf einer SSD. Mehrfaches Überschreiben säubert Flash-Speicher nicht zuverlässig, da Wear-Leveling und Over-Provisioning die Daten unter der logischen Blockadresse wegbewegen. Für Solid-State-Medien nutze stattdessen ATA SECURE ERASE, NVMe Format mit Secure Erase oder eine vollständige Festplattenverschlüsselung mit verworfenem Schlüssel.

# Global aggregate states (header pill)
state-idle = Bereit
state-copying = Kopieren
state-verifying = Prüfen
job-copying-percent = Kopieren { $percent }
job-verifying-percent = Prüfen { $percent }
job-items-from = { $count } Elemente aus { $folder }
state-paused = Pausiert
state-error = Fehler

# Per-job states (row badge)
state-pending = In Warteschlange
state-running = Läuft
state-cancelled = Abgebrochen
state-succeeded = Fertig
state-failed = Fehlgeschlagen

# Actions
action-pause = Pausieren
action-resume = Fortsetzen
action-cancel = Abbrechen
action-pause-all = Alle Aufträge pausieren
action-resume-all = Alle Aufträge fortsetzen
action-cancel-all = Alle Aufträge abbrechen
action-close = Schließen
action-reveal = Im Ordner anzeigen
action-add-files = Dateien hinzufügen
action-add-folders = Ordner hinzufügen

# Phase 13d — activity feed
activity-title = Aktivität
activity-follow = Automatisch scrollen
activity-show-label = Anzeigen
activity-show-all = Alle Einträge
activity-follow-hint = Die gerade kopierte Datei im Blick behalten
activity-clear = Aktivitätsliste leeren
activity-empty = Noch keine Dateiaktivität.
activity-after-done = Wenn fertig:
activity-keep-open = App geöffnet lassen
activity-close-app = App schließen
activity-shutdown = PC herunterfahren
activity-logoff = Abmelden
activity-sleep = Energiesparmodus

# Phase 14 — preflight free-space dialog
preflight-block-title = Nicht genügend Speicherplatz am Ziel
preflight-warn-title = Wenig Speicherplatz am Ziel
preflight-unknown-title = Freier Speicherplatz konnte nicht ermittelt werden
preflight-unknown-body = Die Quelle ist zu groß, um ihre Größe schnell zu bestimmen, oder das Ziellaufwerk hat nicht reagiert. Du kannst fortfahren; die Speicherplatzüberwachung der Engine stoppt den Kopiervorgang sauber, falls der Platz ausgeht.
preflight-required = Erforderlich
preflight-free = Frei
preflight-reserve = Reserve
preflight-shortfall = Fehlbetrag
preflight-continue = Trotzdem fortfahren
preflight-pick-subset = Auswahl zum Kopieren treffen…
collision-modal-overwrite-older = Nur ältere überschreiben

# Phase 14e — subset picker
subset-title = Quellen zum Kopieren auswählen
subset-subtitle = Die vollständige Auswahl passt nicht auf das Ziel. Wähle die Elemente aus, die du kopieren möchtest; der Rest bleibt zurück.
subset-loading = Größen werden ermittelt…
subset-too-large = zu groß zum Zählen
subset-budget = Verfügbar
subset-remaining = Verbleibend
subset-confirm = Auswahl kopieren
history-rerun-hint = Diesen Kopiervorgang erneut ausführen — scannt jede Datei im Quellverzeichnis neu
history-clear-all = Alle löschen
history-clear-all-confirm = Zum Bestätigen erneut klicken
history-clear-all-hint = Jede Verlaufszeile löschen. Erfordert einen zweiten Klick zur Bestätigung.
toast-history-cleared = Verlauf geleert ({ $count } Zeilen entfernt)

# Phase 15 — source-list ordering in the drop staging dialog
drop-dialog-sort-label = Reihenfolge:
sort-custom = Benutzerdefiniert
sort-name-asc = Name A → Z (Dateien zuerst)
sort-name-desc = Name Z → A (Dateien zuerst)
sort-size-asc = Größe aufsteigend (Dateien zuerst)
sort-size-desc = Größe absteigend (Dateien zuerst)
sort-reorder = Neu anordnen
sort-move-top = Ganz nach oben
sort-move-up = Nach oben
sort-move-down = Nach unten
sort-move-bottom = Ganz nach unten

# Phase 16 — sort preset names for the Activity list (shorter
# wording than the DropStagingDialog variants; the Activity list
# is files-only so the "(files first)" suffix isn't relevant).
sort-name-asc-simple = Name A → Z
sort-name-desc-simple = Name Z → A
sort-size-asc-simple = Größe aufsteigend
sort-size-desc-simple = Größe absteigend
activity-sort-locked = Sortieren ist deaktiviert, während ein Kopiervorgang läuft. Pausiere oder warte, bis er fertig ist, und ändere dann die Reihenfolge.

# Phase 17 — collision-policy picker in the DropStagingDialog
drop-dialog-collision-label = Wenn eine Datei bereits existiert:
collision-policy-keep-both = Beide behalten (neue Kopie zu _2, _3, … umbenennen)
collision-policy-skip = Neue Kopie überspringen
collision-policy-overwrite = Vorhandene Datei überschreiben
collision-policy-overwrite-if-newer = Nur überschreiben, wenn neuer
collision-policy-prompt = Jedes Mal fragen

# Phase 18 — progress labels on the DropStagingDialog Start button
drop-dialog-busy-checking = Freier Speicherplatz wird geprüft…
drop-dialog-busy-enumerating = Dateien werden gezählt…
drop-dialog-busy-starting = Kopiervorgang wird gestartet…
toast-enumeration-deferred = Der Quellbaum ist groß — die vorab erstellte Dateiliste wird übersprungen; Zeilen erscheinen, sobald die Engine sie abarbeitet.

# Context menu (per-row right-click)
menu-pause = Pausieren
menu-resume = Fortsetzen
menu-cancel = Abbrechen
menu-remove = Aus Warteschlange entfernen
menu-reveal-source = Quelle im Ordner anzeigen
menu-reveal-destination = Ziel im Ordner anzeigen

# Header / toolbar
header-eta-label = Geschätzte verbleibende Zeit
header-toolbar-label = Globale Steuerung

# Footer
footer-queued = aktive Aufträge
footer-total-bytes = in Bearbeitung
footer-errors = Fehler
footer-history = Verlauf

# Empty state
empty-title = Dateien oder Ordner zum Kopieren ablegen
empty-hint = Ziehe Elemente auf das Fenster. Wir fragen nach einem Ziel und stellen dann pro Quelle einen Auftrag in die Warteschlange.
empty-region-label = Auftragsliste

# Details drawer
details-drawer-label = Auftragsdetails
details-source = Quelle
details-destination = Ziel
details-state = Status
details-bytes = Bytes
details-files = Dateien
details-speed = Geschwindigkeit
details-eta = Restzeit
details-error = Fehler

# Drop dialog
drop-dialog-title = Abgelegte Elemente übertragen
drop-dialog-subtitle = { $count } Element(e) bereit zur Übertragung. Wähle einen Zielordner, um zu beginnen.
drop-dialog-mode = Vorgang
drop-dialog-copy = Kopieren
drop-dialog-move = Verschieben
drop-dialog-pick-destination = Ziel wählen
drop-dialog-change-destination = Ziel ändern
drop-dialog-start-copy = Kopieren starten
drop-dialog-start-move = Verschieben starten

# ETA placeholders
eta-calculating = wird berechnet…
eta-unknown = unbekannt

# Toast messages
toast-job-done = Übertragung abgeschlossen
toast-copy-queued = Kopiervorgang in Warteschlange
toast-move-queued = Verschieben in Warteschlange
toast-error-resolved = Fehler behoben
toast-collision-resolved = Konflikt gelöst
toast-elevated-unavailable = Wiederholung mit erhöhten Rechten kommt in Phase 17 — noch nicht verfügbar
toast-clipboard-files-detected = Dateien in der Zwischenablage — drücke dein Einfügen-Kürzel, um mit Freally File Manager zu kopieren
toast-clipboard-no-files = In der Zwischenablage sind keine Dateien zum Einfügen
toast-error-log-exported = Fehlerprotokoll exportiert

# Error modal (Phase 8)
error-modal-title = Eine Übertragung ist fehlgeschlagen
error-modal-retry = Wiederholen
error-modal-retry-elevated = Mit erhöhten Rechten wiederholen
error-modal-skip = Überspringen
error-modal-skip-all-kind = Alle Fehler dieser Art überspringen
error-modal-abort = Alle abbrechen
error-modal-path-label = Pfad
error-modal-code-label = Code
error-drawer-pending-count = Weitere Fehler warten
error-drawer-toggle = Ein- oder ausklappen

# Error-kind labels (Phase 8). Source of truth — engine maps each
# `CopyErrorKind` to one of these keys via `localized_key()`.
err-not-found = Datei nicht gefunden
err-permission-denied = Zugriff verweigert
err-disk-full = Ziellaufwerk ist voll
err-interrupted = Vorgang unterbrochen
err-verify-failed = Prüfung nach dem Kopieren fehlgeschlagen
err-path-escape = Pfad abgelehnt — enthält übergeordnete Verzeichnissegmente (..) oder unzulässige Bytes
err-path-too-long = Pfad für Windows zu lang (über 259 Zeichen)
err-path-invalid-encoding = Pfad abgelehnt — Zeichenkette enthält ungültiges UTF-8 / Ersatzzeichen
err-helper-invalid-json = Privilegierter Helfer hat fehlerhaftes JSON erhalten; diese Anfrage wird ignoriert
err-helper-grant-out-of-band = GrantCapabilities muss von der Helfer-Run-Loop verarbeitet werden, nicht vom zustandslosen Handler
err-helper-root-proof = Der privilegierte Helfer konnte nicht nachweisen, dass er als root läuft, und wurde daher nicht verwendet
err-randomness-unavailable = Zufallszahlengenerator des Betriebssystems fehlgeschlagen; es kann keine Sitzungs-ID erzeugt werden
err-sparseness-mismatch = Sparse-Layout konnte am Ziel nicht erhalten werden
err-io-other = Unbekannter E/A-Fehler

# Collision modal (Phase 8)
collision-modal-title = Datei existiert bereits
collision-modal-overwrite = Überschreiben
collision-modal-overwrite-if-newer = Überschreiben, wenn neuer
collision-modal-skip = Überspringen
collision-modal-keep-both = Beide behalten
collision-modal-rename = Umbenennen…
collision-modal-apply-to-all = Auf alle anwenden
collision-modal-source = Quelle
collision-modal-destination = Ziel
collision-modal-size = Größe
collision-modal-modified = Geändert
collision-modal-hash-check = Schnelle Prüfsumme (SHA-256)
collision-modal-hash-computing = Wird berechnet…
collision-modal-hash-identical = Identisch
collision-modal-hash-different = Unterschiedlich
collision-modal-rename-placeholder = Neuer Dateiname
collision-modal-confirm-rename = Umbenennen

# Error log drawer (Phase 8)
error-log-title = Fehlerprotokoll
error-log-empty = Keine Fehler protokolliert
error-log-export-csv = CSV exportieren
error-log-export-txt = Text exportieren
error-log-clear = Protokoll leeren
error-log-col-time = Zeit
error-log-col-job = Auftrag
error-log-col-path = Pfad
error-log-col-code = Code
error-log-col-message = Meldung
error-log-col-resolution = Lösung

# History drawer (Phase 9)
history-title = Verlauf
history-empty = Noch keine Aufträge erfasst
history-unavailable = Der Kopierverlauf ist nicht verfügbar. Die App konnte den SQLite-Speicher beim Start nicht öffnen.
history-filter-any = beliebig
history-filter-kind = Art
history-filter-status = Status
history-filter-text = Suchen
history-refresh = Aktualisieren
history-export-csv = CSV exportieren
history-purge-30 = > 30 Tage bereinigen
history-rerun = Erneut ausführen
history-detail-open = Details
history-detail-title = Auftragsdetails
history-detail-empty = Keine Elemente erfasst
history-col-date = Datum
history-col-kind = Art
history-col-src = Quelle
history-col-dst = Ziel
history-col-files = Dateien
history-col-size = Größe
history-col-status = Status
history-col-duration = Dauer
history-col-error = Fehler
toast-history-exported = Verlauf exportiert
toast-history-rerun-queued = Erneute Ausführung in Warteschlange

# Totals drawer (Phase 10)
footer-totals = Summen
totals-title = Summen
totals-loading = Summen werden geladen…
totals-card-bytes = Insgesamt kopierte Bytes
totals-card-files = Dateien
totals-card-jobs = Aufträge
totals-card-avg-rate = Durchschnittlicher Durchsatz
totals-errors = Fehler
totals-spark-title = Letzte 30 Tage
# MT
totals-window-bytes = Kopiert
totals-window-busiest = Stärkster Tag
totals-kinds-title = Nach Art
totals-saved-title = Gesparte Zeit (geschätzt)
totals-saved-note = Geschätzt im Vergleich zu einem Standard-Dateimanager bei gleicher Arbeitslast.
totals-reset = Statistik zurücksetzen
totals-reset-confirm = Dies löscht jeden gespeicherten Auftrag und jedes Element. Fortfahren?
totals-reset-confirm-yes = Ja, zurücksetzen
toast-totals-reset = Statistik zurückgesetzt

# Phase 11a — i18n core: surface remaining user-visible strings so
# every string on a main-window screen flows through Fluent.

# Header language switcher (temporary placement — folds into
# Settings → General in Phase 12).
header-language-label = Sprache
header-language-title = Sprache ändern

# Job-kind labels. History filter, Totals breakdown, and history
# rows all map wire-format `kind` strings to these labels.
kind-copy = Kopieren
kind-move = Verschieben
kind-delete = Löschen
kind-secure-delete = Sicher löschen
# MT
kind-verify = Prüfen

# History status labels. Distinct from `state-*` because the
# history wire format uses plain `running`/`succeeded`/... rather
# than the live `JobState` enum the queue exposes.
status-running = Läuft
status-succeeded = Erfolgreich
status-failed = Fehlgeschlagen
status-cancelled = Abgebrochen
# Per-item status (not job-level): `ok` / `skipped` are only
# reachable from the history detail view.
status-ok = OK
status-skipped = Übersprungen

# History drawer: search field placeholder + purge toast.
history-search-placeholder = /pfad
toast-history-purged = { $count } Aufträge älter als 30 Tage bereinigt

# User-facing command-layer validation errors. The Rust side
# returns these keys when input is missing; the toast layer looks
# them up rather than showing the raw English.
err-source-required = Mindestens ein Quellpfad ist erforderlich.
err-destination-empty = Der Zielpfad ist leer.
err-source-empty = Der Quellpfad ist leer.

# Localised duration formatting for the Totals drawer and ETA
# fields. `{ $ms }`, `{ $s }`, `{ $m }`, `{ $h }` are integer
# placeables — the formatter passes pre-computed values in.
duration-lt-1s = < 1 s
duration-ms = { $ms } ms
duration-seconds = { $s } s
duration-minutes-seconds = { $m } min { $s } s
duration-hours-minutes = { $h } h { $m } min
duration-zero = 0 s

# Rate unit. Appended to a formatted byte size. Some languages
# render this with a leading space ("Ko/s"); keep it translatable
# even though the SI-derived "/s" is near-universal.
rate-unit-per-second = { $size }/s

# Phase 11b — Settings modal skeleton. Phase 12 expanded this into a
# full six-tab preferences window; the `settings-phase-12-hint` key
# is retired in favour of `settings-tab-profiles` + concrete labels.
settings-title = Einstellungen
settings-tab-general = Allgemein
settings-tab-appearance = Darstellung
settings-section-language = Sprache
settings-phase-12-hint = Weitere Einstellungen (Design, Übertragungsstandards, Prüfalgorithmus, Profile) kommen in Phase 12.

# Phase 12 — full Settings window keys. Grouped by tab so the
# human-review pass can pick one section at a time. Every field
# label and every option label that the user will actually read
# has its own key; dynamic wire values (enum discriminants like
# "auto" / "prefer") stay untranslated on the wire.

settings-loading = Einstellungen werden geladen…
settings-tab-transfer = Übertragung
settings-tab-filters = Filter
settings-tab-shell = Shell
settings-tab-advanced = Erweitert
settings-tab-updater = Updates
settings-tab-profiles = Profile

# Opt-in anonymous bug reporting (Havoc standard)
# MT
settings-tab-bugreport = Fehler melden

# Phase 51 — end-to-end encrypted collaboration
# MT
settings-tab-collab = Zusammenarbeit
collab-intro = Freigegebene Dateien werden so verschlüsselt, dass nur die hier gelisteten Personen sie öffnen können. Jede Person behält ihren eigenen Schlüssel; es gibt kein gemeinsames Passwort.
collab-forward-only = Ein Entfernen ändert, wer künftig verschlüsselte Dateien öffnen kann. Bereits lesbare Dateien lassen sich nicht zurückholen.
collab-members = Personen
collab-none = Es wurde noch niemand hinzugefügt.
collab-label = Name
collab-recipient = Ihr öffentlicher Schlüssel
collab-add = Hinzufügen
collab-remove = Entfernen
collab-remove-confirm = { $name } entfernen? Bereits lesbare Dateien behält die Person; ab jetzt versiegelte Dateien schließen sie aus.
collab-generate = Schlüssel für jemanden erzeugen
collab-identity-once = Jetzt kopieren — wird nur einmal angezeigt und ist der einzige Weg, freigegebene Dateien zu öffnen:
collab-files-heading = Team-Dateien
collab-files-hint = Versiegeln Sie eine Datei, damit jedes Mitglied sie öffnen kann, oder öffnen Sie eine für Sie versiegelte mit dem Ihnen gegebenen Geheimnis.
collab-encrypt-file = Datei für das Team verschlüsseln…
collab-your-secret = Ihr Identitätsgeheimnis
collab-decrypt-file = Datei entschlüsseln…
toast-collab-encrypted = Datei für das Team verschlüsselt
toast-collab-decrypted = Datei entschlüsselt
collab-sas-label = Bestätigungscode
collab-sas-hint = Lesen Sie den Code der anderen Person vor. Stimmen die Codes überein, besitzen Sie jeweils den echten Schlüssel des anderen.

# Phase 53 — optional decoded video frames (user-supplied ffmpeg)
# MT
merge-heading = Videovorschauen
merge-compare-title = Beide Versionen vergleichen
merge-compare-open = Vergleichen
merge-compare-reading = Beide Versionen werden gelesen…
merge-compare-none = Für diese Art Datei gibt es keine Vorschau.
merge-compare-existing = Bereits vorhanden
merge-compare-incoming = Neu
merge-compare-file = Die Datei jetzt
merge-compare-kept = Die daneben behaltene Kopie
merge-image-blend = Überblenden
merge-image-changes = Änderungen
merge-image-stats = { $changed } der Pixel geändert ({ $width } × { $height }).
merge-psd-same = Keine Ebene geändert.
merge-psd-added = Hinzugefügt
merge-psd-removed = Entfernt
merge-psd-repainted = Neu gemalt
merge-psd-visibility-changed = Ein- oder ausgeblendet
merge-psd-undecodable = Nicht vergleichbar
merge-audio-wave = { $side }: die Wellenform, { $seconds } lang
merge-audio-same = Die Samples sind identisch.
merge-audio-differs = Sie unterscheiden sich: { $delta } in der Länge, im Mittel { $loudness } in der Lautheit.
merge-video-reencode = Gleiche Länge und Größe, andere Bytes: vermutlich neu kodiert.
merge-video-differs = Ihre Längen unterscheiden sich um { $delta }.
merge-video-ffmpeg-off = Videovorschauen unter Einstellungen → Zusammenarbeit einschalten, um die Bilder zu sehen.
merge-pdf-pages = Seiten: { $delta }
merge-pdf-resized = Seiten mit neuer Größe: { $pages }
merge-pdf-rotated = Gedrehte Seiten: { $pages }
merge-ffmpeg-hint = Freally kann beim Vergleichen Einzelbilder aus einem Video zeigen. Dafür wird ffmpeg benötigt, das nicht mitgeliefert wird — installieren Sie es selbst, dann nutzt Freally es. Alles andere funktioniert auch ohne.
merge-ffmpeg-enable = ffmpeg für Videobilder verwenden
merge-ffmpeg-path = ffmpeg-Pfad (leer lassen, um PATH zu durchsuchen)
merge-ffmpeg-found = Gefunden
merge-ffmpeg-missing = ffmpeg wurde nicht gefunden. Der Videovergleich funktioniert weiterhin, zeigt aber Länge, Größe und Spurdetails statt Bildern.
merge-ffmpeg-disabled = Videobilder sind ausgeschaltet. Aktivieren Sie ffmpeg in den Einstellungen, um Bilder zu vergleichen.

collab-revoked = Entfernt
collab-no-roster = Es gibt noch keine Personenliste. Fügen Sie jemanden hinzu, bevor Sie Dateien teilen.
collab-admin-key-corrupt = Der gespeicherte Administratorschlüssel konnte nicht gelesen werden. Er ist möglicherweise beschädigt.

bugreport-intro = Berichte sind anonym und werden nie automatisch gesendet. Sie wählen den Inhalt und senden selbst — wir betreiben keinen Server.
bugreport-picture-ready = Ein Bild dieses Fensters liegt in deiner Zwischenablage. Sobald das Issue oder die E-Mail offen ist, drücke im Text Strg+V (auf einem Mac Cmd+V), um es einzufügen.
bugreport-pending = Ein Absturzbericht aus einem früheren Lauf wartet.
bugreport-description-label = Was ist passiert?
bugreport-include-crash = Absturzbericht einschließen
bugreport-preview-label = Genau anzeigen, was gesendet wird
bugreport-send-github = GitHub-Issue öffnen
bugreport-send-gmail = Gmail öffnen
bugreport-send-email = E-Mail-Programm öffnen
bugreport-dismiss-crash = Absturzbericht verwerfen
bugreport-simulate = Absturzbericht simulieren


# General tab additions
settings-section-theme = Design
# MT
settings-interface-sounds = Oberflächenklänge
# MT
settings-interface-sounds-volume = Lautstärke der Oberflächenklänge
settings-theme-auto = Automatisch
settings-theme-light = Hell
settings-theme-dark = Dunkel
settings-start-with-os = Beim Systemstart starten
settings-single-instance = Nur eine laufende Instanz
settings-minimize-to-tray = Beim Schließen in den Infobereich minimieren
settings-error-display-mode = Stil der Fehlermeldung
settings-error-display-modal = Modal (blockiert die App)
settings-error-display-drawer = Seitenleiste (nicht blockierend)
settings-error-display-mode-hint = Modal stoppt die Warteschlange, bis du entscheidest. Die Seitenleiste hält die Warteschlange in Bewegung und lässt dich Fehler in der Ecke abarbeiten.
settings-paste-shortcut = Dateien per globalem Tastenkürzel einfügen
settings-paste-shortcut-combo = Tastenkombination
settings-paste-shortcut-hint = Drücke diese Kombination überall auf deinem System, um aus Explorer / Finder / Files kopierte Dateien per Freally File Manager einzufügen. CmdOrCtrl entspricht Cmd unter macOS, Ctrl unter Windows / Linux.
settings-clipboard-watcher = Zwischenablage auf kopierte Dateien überwachen
settings-clipboard-watcher-hint = Zeigt eine Benachrichtigung, wenn Datei-URLs in der Zwischenablage erscheinen, mit dem Hinweis, dass du per Freally File Manager einfügen kannst. Prüft alle 500 ms, solange aktiviert.

# Transfer tab
settings-buffer-size = Puffergröße
settings-verify = Nach dem Kopieren prüfen
settings-verify-off = Aus
settings-concurrency = Parallelität
settings-concurrency-auto = Automatisch
settings-reflink = Reflink / schnelle Pfade
settings-reflink-prefer = Bevorzugen
settings-reflink-avoid = Reflink vermeiden
settings-reflink-disabled = Immer asynchrone Engine verwenden
settings-fsync-on-close = Beim Schließen auf Datenträger synchronisieren (langsamer, sicherer)
settings-preserve-timestamps = Zeitstempel beibehalten
settings-preserve-permissions = Berechtigungen beibehalten
settings-preserve-acls = ACLs beibehalten
settings-preserve-sparseness = Sparse-Dateien beibehalten
settings-preserve-sparseness-hint = Kopiert nur die belegten Bereiche von Sparse-Dateien (VM-Festplatten, Datenbankdateien), sodass das Ziel dieselbe Größe auf dem Datenträger behält wie die Quelle.
settings-force-parallel-chunks = Paralleles Mehrfach-Chunk-Kopieren (nur RAID / Arrays)
settings-force-parallel-chunks-hint = Teilt jede große Kopie in gleichzeitige Chunks auf. Hilft nur bei Striped-/RAID-/Netzwerkzielen; verlangsamt eine einzelne SSD/NVMe (-25% bis -76%). Lassen Sie es aus, sofern das Ziel kein Array aus mehreren Datenträgern ist.

# Shell tab
settings-context-menu = Einträge im Shell-Kontextmenü aktivieren
settings-intercept-copy = Standard-Kopierhandler abfangen (Windows)
settings-intercept-copy-hint = Wenn aktiviert, werden Strg+C / Strg+V im Explorer über Freally File Manager geleitet. Die Registrierung kommt in Phase 14.
settings-notify-completion = Bei Auftragsabschluss benachrichtigen
notice-job-done-title = Übertragung abgeschlossen
notice-job-done-body = { $name }: { $files } Datei(en), { $size }
notice-job-failed-title = Übertragung fehlgeschlagen
notice-job-failed-body = { $name }: { $error }


# Advanced tab
settings-log-level = Protokollebene
settings-applies-next-start = Gilt ab dem nächsten Start der App.
settings-log-off = Aus
settings-telemetry = Telemetrie
settings-telemetry-never = Niemals — kein Phone-Home auf keiner Protokollebene
settings-error-policy = Standard-Fehlerverhalten
settings-error-policy-ask = Fragen
settings-error-policy-skip = Überspringen
settings-error-policy-retry = Mit Wartezeit wiederholen
settings-error-policy-abort = Beim ersten Fehler abbrechen
settings-history-retention = Verlauf aufbewahren (Tage)
settings-history-retention-hint = 0 = für immer behalten. Jeder andere Wert bereinigt ältere Aufträge automatisch beim Start.
settings-database-path = Datenbankpfad
settings-database-path-default = (Standard — Datenverzeichnis des Betriebssystems)
settings-reset-all = Auf Standard zurücksetzen
settings-ok = OK
settings-apply = Übernehmen
settings-restore-defaults = Standard wiederherstellen
settings-unsaved-changes = ungespeicherte Änderungen
settings-reset-confirm = Jede Einstellung auf ihren Standard zurücksetzen? Profile sind nicht betroffen.

# Profiles tab
settings-profiles-hint = Speichere die aktuellen Einstellungen unter einem Namen; lade sie später, um zurückzuwechseln, ohne einzelne Optionen anzupassen.
settings-profile-name-placeholder = Profilname
settings-profile-save = Speichern
settings-profile-import = Importieren…
settings-profile-load = Laden
settings-profile-export = Exportieren…
settings-profile-delete = Löschen
settings-profile-empty = Noch keine Profile gespeichert.
settings-profile-import-prompt = Name für das importierte Profil:

# Toasts driven by Phase 12 profile actions
toast-settings-reset = Einstellungen zurückgesetzt
toast-profile-saved = Profil gespeichert
toast-profile-loaded = Profil geladen
toast-profile-exported = Profil exportiert
toast-profile-imported = Profil importiert

# Phase 14a — enumeration-time filters
settings-filters-hint = Überspringt Dateien beim Einlesen, sodass die Engine sie gar nicht erst öffnet. Includes gelten nur für Dateien; Excludes entfernen auch passende Verzeichnisse.
settings-filters-enabled = Filter für Baumkopien aktivieren
settings-filters-include-globs = Include-Globs
settings-filters-include-globs-placeholder = **/*.txt
settings-filters-include-globs-hint = Ein Glob pro Zeile. Wenn nicht leer, muss eine Datei mindestens einem Include entsprechen, um erhalten zu bleiben. In Verzeichnisse wird immer hinabgestiegen.
settings-filters-exclude-globs = Exclude-Globs
settings-filters-exclude-globs-placeholder = **/node_modules
settings-filters-exclude-globs-hint = Ein Glob pro Zeile. Treffer entfernen bei Verzeichnissen den gesamten Unterbaum; passende Dateien werden übersprungen.
settings-filters-size-range = Dateigrößenbereich
settings-filters-min-size-bytes = Mindestgröße (Bytes, leer = keine Untergrenze)
settings-filters-max-size-bytes = Maximalgröße (Bytes, leer = keine Obergrenze)
settings-filters-date-range = Änderungszeitraum
settings-filters-min-mtime = Geändert am oder nach
settings-filters-max-mtime = Geändert am oder vor
settings-filters-attributes = Attributbits
settings-filters-skip-hidden = Versteckte Dateien / Ordner überspringen
settings-filters-skip-system = Systemdateien überspringen (nur Windows)
settings-filters-skip-readonly = Schreibgeschützte Dateien überspringen

# Phase 15 — auto-update
settings-updater-hint = Freally File Manager sucht höchstens einmal täglich nach signierten Updates. Updates werden beim nächsten Beenden der App installiert.
settings-updater-auto-check = Beim Start nach Updates suchen
settings-updater-channel = Release-Kanal
settings-updater-channel-stable = Stabil
settings-updater-channel-beta = Beta (Vorabversion)
settings-updater-last-check = Zuletzt geprüft
settings-updater-last-never = Niemals
settings-updater-check-now = Jetzt nach Updates suchen
settings-updater-checking = Wird geprüft…
settings-updater-available = Update verfügbar
settings-updater-up-to-date = Du nutzt die neueste Version.
settings-updater-dismiss = Diese Version überspringen
settings-updater-dismissed = Übersprungen
toast-update-available = Eine neuere Version ist verfügbar
toast-update-up-to-date = Du nutzt bereits die neueste Version

# Phase 19a — disk-backed file enumeration (a scan database on disk)
scan-progress-title = Wird gescannt…
scan-progress-stats = { $files } Dateien · { $bytes } bisher
scan-pause-button = Scan pausieren
scan-resume-button = Scan fortsetzen
scan-cancel-button = Scan abbrechen
scan-cancel-confirm = Scan abbrechen und Fortschritt verwerfen?
scan-db-header = Scan-Datenbank
scan-db-hint = Datenträgerbasierte Scan-Datenbank für Aufträge mit mehreren Millionen Dateien.
advanced-scan-hash-during = Prüfsummen während des Scans berechnen
advanced-scan-db-path = Speicherort der Scan-Datenbank
advanced-scan-retention-days = Abgeschlossene Scans automatisch löschen nach (Tagen)
advanced-scan-max-keep = Maximale Anzahl aufzubewahrender Scan-Datenbanken

# Phase 19b — filesystem-snapshot source for locked files.
# A destination too long for Windows, and Windows' own long paths (2026-11-21).
settings-long-paths = Pfade, die für Windows zu lang sind
settings-long-paths-keep = Lang lassen
settings-long-paths-shorten = Dateinamen kürzen, bis er passt
settings-long-paths-skip = Datei überspringen und den Grund nennen
settings-long-paths-hint = Über 259 Zeichen. Freally kopiert Pfade jeder Länge; Programme, die keine langen Pfade lesen (darunter der Explorer, solange die langen Pfade von Windows aus sind), können sie nicht öffnen. Beim Kürzen bleiben der Anfang des Namens und die Endung erhalten.
settings-windows-long-paths = Lange Pfade in Windows
settings-windows-long-paths-on = Ein
settings-windows-long-paths-off = Aus
settings-windows-long-paths-turn-on = Einschalten…
settings-windows-long-paths-hint = Eine Einstellung für den ganzen Computer: Ist sie an, können Programme, die lange Pfade lesen, sie öffnen. Windows fragt einmal um Erlaubnis.
settings-windows-long-paths-failed = Die langen Pfade von Windows wurden nicht eingeschaltet: { $error }
settings-on-locked = Wenn eine Datei gesperrt ist
settings-on-locked-ask = Beim ersten Mal fragen
settings-on-locked-retry = Kurz wiederholen, dann den Fehler anzeigen
settings-on-locked-skip = Gesperrte Datei überspringen
settings-on-locked-snapshot = Dateisystem-Snapshot verwenden
settings-on-locked-hint = Beseitigt Fehler "Datei wird von einem anderen Prozess verwendet". Freally File Manager erstellt einen Snapshot des Quelllaufwerks (VSS unter Windows, ZFS/Btrfs unter Linux, APFS unter macOS) und liest aus der Snapshot-Kopie.
settings-conflict-profiles-heading = Konfliktprofile
settings-conflict-profiles-hint = Ein im Konfliktdialog gespeichertes Profil beantwortet Konflikte nach seinen Regeln. Das hier gewählte gilt für jeden neuen Auftrag.
settings-conflict-profiles-none = Keins: bei jedem Konflikt fragen
settings-conflict-profiles-empty = Noch kein Profil gespeichert. Speichern Sie eins im Konfliktdialog.
settings-conflict-profiles-delete = Profil { $name } löschen
settings-conflict-profiles-delete-confirm = Konfliktprofil „{ $name }“ löschen?
snapshot-prompt-title = Diese Datei wird von einem anderen Prozess verwendet
snapshot-prompt-body = Ein anderes Programm hat { $path } exklusiv zum Schreiben geöffnet. Wähle, wie Freally File Manager diese und ähnliche Dateien auf demselben Laufwerk behandeln soll.
snapshot-source-active = 📷 Liest aus { $kind }-Snapshot von { $volume }
snapshot-create-failed = Es konnte kein Snapshot des Quelllaufwerks erstellt werden
snapshot-vss-needs-elevation = Das Lesen aus einem VSS-Snapshot erfordert Administratorrechte. Freally File Manager wird dich um Erlaubnis bitten.
snapshot-cleanup-failed = Der Snapshot-Helfer hat einen Aufräumfehler gemeldet — eine übrig gebliebene Schattenkopie könnte auf dem Laufwerk verbleiben.

# Phase 20 — durable resume journal.
resume-prompt-title = Vorherige Übertragungen fortsetzen?
resume-prompt-body = Freally File Manager hat { $count } unvollständige Übertragung(en) aus einer vorherigen Sitzung erkannt. Wähle, was mit jeder geschehen soll.
resume-prompt-resume = Fortsetzen
resume-prompt-resume-all = Alle fortsetzen
resume-discard-one = Nicht fortsetzen
resume-discard-all = Alle verwerfen
resume-aborted-hash-mismatch = Die ersten { $offset } Bytes des Ziels stimmen nicht mit der Quelle überein — der Vorgang wird von vorn begonnen.
settings-auto-resume = Unterbrochene Aufträge ohne Nachfrage automatisch fortsetzen
settings-auto-resume-hint = Überspringt die Fortsetzungsabfrage beim Start und reiht jeden unvollständigen Auftrag stillschweigend wieder ein. Standardmäßig aus.

# Phase 21 — bandwidth shaping (GCRA token bucket + schedule + auto-throttle).
settings-tab-network = Netzwerk
settings-network-hint = Begrenze deine Übertragungsrate, damit der Rest des Netzwerks nutzbar bleibt. Wende sie global an, folge einem Tagesplan oder reagiere automatisch auf getaktete WLAN- / Akku- / Mobilfunkverbindungen.
settings-network-mode = Bandbreitenbegrenzung
settings-network-mode-off = Aus (keine Begrenzung)
settings-network-mode-fixed = Fester Wert
settings-network-mode-schedule = Zeitplan verwenden
settings-network-cap-mbps = Begrenzung (MB/s)
settings-network-schedule = Zeitplan (rclone-Format)
settings-network-schedule-hint = Durch Leerzeichen getrennte HH:MM,Rate-Grenzen plus optionale Mon-Fri,Rate-Tagesregeln. Raten: 512k, 10M, 2G, off, unlimited. Beispiel: 08:00,512k 18:00,10M Sat-Sun,unlimited.
settings-network-schedule-valid = { $count } Regel(n) gelesen.
settings-network-schedule-invalid = Noch kein gültiger Zeitplan: { $error }
settings-network-auto-header = Automatische Drosselung
settings-network-auto-metered = Bei getaktetem WLAN
settings-network-auto-battery = Im Akkubetrieb
settings-network-auto-cellular = Bei Mobilfunk
settings-network-auto-unchanged = Nicht überschreiben
settings-network-auto-pause = Übertragungen pausieren
settings-network-auto-cap = Auf festen Wert begrenzen
shape-badge-paused = pausiert
shape-badge-tooltip = Bandbreitenbegrenzung aktiv — klicken, um Einstellungen → Netzwerk zu öffnen
shape-badge-source-schedule = geplant
shape-badge-source-metered = getaktet
shape-badge-source-battery = im Akkubetrieb
shape-badge-source-cellular = Mobilfunk
shape-badge-source-settings = aktiv
shape-error-schedule-invalid = Zeitplanformat ist ungültig: { $message }

# Phase 22 — aggregate conflict dialog v2 (thumbnails, per-pattern
# rules, and reusable conflict profiles). Every key below is user-
# visible text in the `ConflictBatchModal.svelte` component.
conflict-batch-title = { $count } Dateikonflikte in { $jobname }
conflict-batch-state-pending = Ausstehend
conflict-batch-state-resolved = Gelöst
conflict-batch-action-overwrite = Überschreiben
conflict-batch-action-skip = Überspringen
conflict-batch-action-keep-both = Beide behalten
conflict-batch-action-newer-wins = Neuere gewinnt
conflict-batch-action-larger-wins = Größere gewinnt
conflict-batch-bulk-apply-selected = Auf Auswahl anwenden
conflict-batch-bulk-apply-extension = Auf alle dieser Erweiterung anwenden
conflict-batch-bulk-apply-glob = Auf passende Glob anwenden…
conflict-batch-bulk-apply-remaining = Auf alle übrigen anwenden
conflict-batch-bulk-glob-placeholder = z. B. **/*.tmp
conflict-batch-save-profile = Diese Regeln als Profil speichern…
conflict-batch-profile-placeholder = Profilname
conflict-batch-matched-rule = über Regel '{ $rule }' → { $action }
conflict-batch-empty = Alle Konflikte gelöst
conflict-batch-source-vs-destination = Quelle vs. Ziel
conflict-batch-source-label = Quelle
conflict-batch-destination-label = Ziel
conflict-batch-size-label = Größe
conflict-batch-modified-label = Geändert
conflict-batch-close = Schließen
conflict-batch-profile-saved = Konfliktprofil gespeichert

# Phase 23 — sparse-file preservation. The toast fires once per
# destination volume when the filesystem can't preserve holes; the
# warning line is surfaced in the job detail drawer so the user knows
# the dst is larger on disk than the source was.
sparse-not-supported-title = Ziel füllt Sparse-Dateien auf
sparse-not-supported-body = { $dst_fs } unterstützt keine Sparse-Dateien. Lücken in der Quelle wurden als Nullen geschrieben, daher belegt das Ziel mehr Platz auf dem Datenträger.
# A move into a folder already there leaves the source folders it emptied (Apple's US 8,694,550; the owner's choice, 2026-12-07).
move-folders-kept = Geleerte Quellordner bleiben erhalten: { $count }, in { $path }. Löschen Sie sie, wenn Sie sie nicht mehr brauchen.
sparse-warning-densified = Sparse-Layout erhalten: Es wurden nur belegte Bereiche kopiert.
sparse-warning-mismatch = Abweichung im Sparse-Layout — das Ziel könnte größer als erwartet sein.

# Phase 24 — security-metadata preservation. The Mark-of-the-Web
# (Zone.Identifier ADS) toggle is security-sensitive: turning it off
# lets a downloaded executable shed its SmartScreen / Office Protected
# View flag on copy, which is why the tooltip carries an explicit
# warning. AppleDouble fallback emits `._<filename>` sidecars on
# destination filesystems that can't hold the foreign metadata.
settings-preserve-security-metadata = Sicherheitsmetadaten beibehalten
settings-preserve-security-metadata-hint = Erfasst und überträgt bei jedem Kopiervorgang Out-of-Band-Metadatenströme (NTFS ADS / xattrs / POSIX-ACLs / SELinux-Kontexte / Linux-Dateifähigkeiten / macOS-Resource-Forks) erneut.
settings-preserve-motw = Mark-of-the-Web beibehalten (Aus-dem-Internet-heruntergeladen-Markierung)
settings-preserve-motw-hint = Sicherheitskritisch. SmartScreen und die geschützte Office-Ansicht nutzen diesen Stream, um vor aus dem Internet heruntergeladenen Dateien zu warnen. Beim Deaktivieren kann eine heruntergeladene ausführbare Datei ihre Herkunftsmarkierung beim Kopieren ablegen und Schutzmechanismen des Betriebssystems umgehen.
settings-preserve-posix-acls = POSIX-ACLs und erweiterte Attribute beibehalten
settings-preserve-posix-acls-hint = Überträgt user.* / system.* / trusted.* xattrs und POSIX-Zugriffssteuerungslisten beim Kopieren.
settings-preserve-selinux = SELinux-Kontexte beibehalten
settings-preserve-selinux-hint = Überträgt die security.selinux-Kennzeichnung beim Kopieren, damit unter MAC-Richtlinien laufende Daemons weiterhin auf die Datei zugreifen können.
settings-preserve-resource-forks = macOS-Resource-Forks und Finder-Infos beibehalten
settings-preserve-resource-forks-hint = Überträgt den klassischen Resource-Fork und FinderInfo (Farbmarkierungen, Carbon-Metadaten) beim Kopieren.
settings-appledouble-fallback = AppleDouble-Sidecar auf inkompatiblen Dateisystemen verwenden
meta-translated-to-appledouble = Fremde Metadaten in AppleDouble-Sidecar gespeichert (._{ $ext })

# Phase 25 — two-way sync with vector-clock conflict detection.
# The drawer lists configured sync pairs; each pair runs an
# independent reconciliation round against a per-pair `.freally-sync.db`
# state store. Concurrent edits from a common ancestor surface as
# conflicts rather than silent overwrites; the losing side's content
# is preserved as `name.sync-conflict-YYYYMMDD-HHMMSS-<host>.ext`.
footer-sync = Sync
sync-drawer-title = Zwei-Wege-Synchronisierung
sync-drawer-hint = Halte zwei Ordner synchron, ohne stille Überschreibungen. Gleichzeitige Änderungen erscheinen als Konflikte, die du lösen kannst.
sync-add-pair = Paar hinzufügen
sync-add-cancel = Abbrechen
sync-refresh = Aktualisieren
sync-add-save = Paar speichern
sync-add-saving = Wird gespeichert…
sync-add-missing-fields = Bezeichnung, linker Pfad und rechter Pfad sind alle erforderlich.
sync-remove-confirm = Dieses Sync-Paar entfernen? Die Statusdatenbank bleibt erhalten; die Ordner bleiben unverändert.
sync-field-label = Bezeichnung
sync-field-label-placeholder = z. B. Dokumente ↔ NAS
sync-field-left = Linker Ordner
sync-field-left-placeholder = Absoluten Pfad auswählen oder einfügen
sync-field-right = Rechter Ordner
sync-field-right-placeholder = Absoluten Pfad auswählen oder einfügen
sync-field-mode = Modus
sync-mode-two-way = Zwei-Wege
sync-mode-mirror-left-to-right = Spiegeln (links → rechts)
sync-mode-mirror-right-to-left = Spiegeln (rechts → links)
sync-mode-contribute-left-to-right = Beitragen (links → rechts, keine Löschungen)
sync-no-pairs = Noch keine Sync-Paare konfiguriert. Klicke auf "Paar hinzufügen", um zu beginnen.
sync-loading = Konfigurierte Paare werden geladen…
sync-never-run = Nie ausgeführt
sync-running = Läuft
sync-reading = Ordner werden gelesen…
sync-progress = { $done } von { $total } Dateien
sync-run-now = Jetzt ausführen
sync-cancel = Abbrechen
sync-remove-pair = Entfernen
sync-view-conflicts = Konflikte ansehen ({ $count })
sync-conflicts-heading = Konflikte
sync-no-conflicts = Keine Konflikte aus dem letzten Durchlauf.
sync-winner = Gewinner
sync-side-left-to-right = links
sync-side-right-to-left = rechts
sync-conflict-kind-concurrent-write = Gleichzeitige Änderung
sync-conflict-kind-delete-edit = Löschen ↔ Bearbeiten
sync-conflict-kind-add-add = Beide Seiten hinzugefügt
sync-conflict-kind-corrupt-equal = Inhalt abweichend ohne neue Schreiboperation
sync-resolve-keep-left = Links behalten
sync-resolve-keep-right = Rechts behalten
sync-resolve-keep-both = Beide behalten
sync-pause = Pausieren
sync-resume = Fortsetzen
sync-engine-tri-tree = Drei-Baum-Konfliktmodul
sync-engine-tri-tree-hint = Entscheidet jeden Konflikt anhand beider Seiten und ihres letzten gemeinsamen Stands. Gilt ab dem nächsten Lauf jedes Paars.
sync-error-prefix = Sync-Fehler

# Phase 26 — real-time mirror watcher. "Live mirror" starts a
# filesystem watcher on the pair's left side; every debounced event
# triggers a re-sync. The watcher filters vim swap files / Office
# lock files / atomic-save temp names so one logical save becomes
# exactly one sync round.
live-mirror-start = Live-Spiegelung starten
live-mirror-stop = Live-Spiegelung stoppen
live-mirror-watching = Wird überwacht
live-mirror-toggle-hint = Automatisch bei jeder erkannten Dateisystemänderung neu synchronisieren. Ein Hintergrund-Thread pro aktivem Paar.
watch-event-prefix = Dateiänderung
watch-overflow-recovered = Watcher-Puffer übergelaufen; erneutes Einlesen zur Wiederherstellung

# Phase 27 — content-defined chunk store. Enables delta-resume (a
# retry only re-writes chunks that actually changed) and same-job
# dedup (files sharing content blocks store those blocks once). The
# store is disk-backed under `<data-dir>/chunks/` by default and is
# the foundation for the Phase 49–51 moonshot repository phases.
chunk-store-section = Chunk-Speicher
chunk-store-enable = Chunk-Speicher aktivieren (Delta-Fortsetzung und Dedup)
chunk-store-enable-hint = Teilt jede kopierte Datei nach Inhalt auf (FastCDC) und speichert Chunks inhaltsadressiert. Wiederholungen schreiben nur geänderte Chunks neu; Dateien mit gemeinsamen Inhalten werden automatisch dedupliziert.
chunk-store-location = Speicherort des Chunk-Speichers
chunk-store-max-size = Maximale Größe des Chunk-Speichers
chunk-store-prune = Chunks bereinigen, die älter sind als (Tage)
chunk-store-savings = { $gib } GiB durch Chunk-Dedup gespart
chunk-store-disk-usage = { $size } über { $chunks } Chunks belegt

# Phase 28 — tray-resident Drop Stack. The stack is a persistent list
# of paths gathered from multiple sources (Explorer drag, main-window
# context menu, CLI, drag onto the Drop Stack window) that the user
# can dispatch to a destination in one go.
dropstack-window-title = Drop Stack
dropstack-tray-open = Drop Stack
tray-show = Anzeigen
tray-quit = Beenden
dropstack-empty-title = Drop Stack ist leer
dropstack-empty-hint = Ziehe Dateien aus dem Explorer hierher, um sie hinzuzufügen.
dropstack-add-to-stack = Zum Drop Stack hinzufügen
dropstack-copy-all-to = Alle kopieren nach…
dropstack-move-all-to = Alle verschieben nach…
dropstack-clear = Stack leeren
dropstack-remove-row = Aus Stack entfernen
dropstack-path-missing-toast = { $path } abgelegt — die Datei existiert nicht mehr.
dropstack-always-on-top = Drop Stack immer im Vordergrund halten
dropstack-show-tray-icon = Das Freally File Manager-Infobereichssymbol anzeigen
dropstack-open-on-start = Drop Stack beim App-Start automatisch öffnen
dropstack-count = { $count } Pfad

# Phase 29 — spring-loaded folders + native DnD polish. The Settings
# → General tab carries the knobs; DropTarget / DestinationPicker
# Svelte components use the dropzone-* keys at runtime.
settings-dnd-heading = Ziehen und Ablegen
settings-dnd-spring-load = Ordner beim Ziehen automatisch öffnen
settings-dnd-spring-delay = Verzögerung beim automatischen Öffnen (ms)
settings-dnd-thumbnails = Vorschaubilder beim Ziehen anzeigen
settings-dnd-invalid-highlight = Ungültige Ablageziele hervorheben
dropzone-invalid-title = Kein gültiges Ablageziel
dropzone-invalid-readonly = Ziel ist schreibgeschützt
dropzone-picker-title = Ziel auswählen
dropzone-picker-up = Nach oben
dropzone-picker-path = Aktueller Pfad
dropzone-picker-root = Stammverzeichnisse
dropzone-picker-use-this = Diesen Ordner verwenden
dropzone-picker-empty = Keine Unterordner
dropzone-picker-cancel = Abbrechen

# Phase 30 — cross-platform path translation. Settings → Transfer
# exposes these under a "Cross-platform compatibility" subsection.
translate-heading = Plattformübergreifende Kompatibilität
translate-unicode-label = Unicode-Normalisierung
translate-unicode-auto = Ziel automatisch erkennen
translate-unicode-windows = NFC (Windows / Linux)
translate-unicode-macos = Unverändert lassen (macOS / APFS)
translate-line-endings-label = Zeilenenden für Textdateien umwandeln
translate-line-endings-allowlist = Textdatei-Erweiterungen
reserved-name-label = Behandlung von reservierten Windows-Namen
reserved-name-suffix = "_" anhängen (CON.txt → CON_.txt)
reserved-name-reject = Ablehnen und warnen
long-path-label = Windows-Langpfad-Präfix (\\?\) bei über 260 Zeichen verwenden
long-path-hint = Manche Netzwerkfreigaben und ältere Tools beachten den \\?\-Namensraum nicht.

# Phase 31 — power-aware copying. Settings → Power & State tab + the
# header badge that renders "⏸ Paused — Zoom call detected" when the
# runner's power subscriber has paused or capped due to a policy match.
power-heading = Energie & Status
power-enabled = Energiebewusste Regeln aktivieren
power-battery-label = Im Akkubetrieb
power-metered-label = Bei getaktetem WLAN
power-cellular-label = Bei Mobilfunk
power-presentation-label = Bei Präsentationen (Zoom / Teams / Keynote)
power-fullscreen-label = Wenn eine App im Vollbild ist
power-thermal-label = Wenn die CPU thermisch drosselt
power-rule-continue = Mit voller Geschwindigkeit fortfahren
power-rule-pause = Alle Aufträge pausieren
power-rule-cap = Bandbreite begrenzen
power-rule-cap-percent = Auf einen Prozentsatz der aktuellen Rate begrenzen
power-reason-on-battery = im Akkubetrieb
power-reason-metered-network = getaktetes Netzwerk
power-reason-cellular-network = Mobilfunknetz
power-reason-presenting = Präsentationsmodus
power-reason-fullscreen = Vollbild-App
power-reason-thermal-throttling = CPU drosselt

# Phase 31b — ambient power badge
# MT
power-badge-paused = Angehalten
power-badge-capped = Begrenzt
power-badge-tooltip = Eine Energierichtlinie begrenzt Übertragungen. Einstellungen → Energie öffnen.


# Phase 32 — cloud backend matrix via OpenDAL. Settings → Remotes
# tab + the Add-backend wizard that writes one entry per remote into
# the keychain-backed credential store.
remote-heading = Remote-Backends
remote-add = Backend hinzufügen
remote-list-empty = Keine Remote-Backends konfiguriert
remote-test = Verbindung testen
remote-test-success = Verbindung erfolgreich
remote-test-failed = Verbindung fehlgeschlagen
remote-remove = Backend entfernen
remote-key = Objektschlüssel auf { $name }
remote-key-placeholder = Objektschlüssel (Ordner/name.ext)
remote-upload = Datei hochladen…
remote-download = Herunterladen…
remote-uploaded = { $key } gesendet ({ $size })
remote-downloaded = { $key } geholt ({ $size })
remote-transfers-running = { $count } Übertragung(en) laufen
remote-name-label = Anzeigename
remote-kind-label = Backend-Typ
remote-save = Backend speichern
remote-cancel = Abbrechen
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
backend-local-fs = Lokales Dateisystem
cloud-config-bucket = Bucket
cloud-config-region = Region
cloud-config-endpoint = Endpunkt-URL
cloud-config-root = Stammpfad
cloud-error-invalid-config = Backend-Konfiguration ist ungültig
cloud-error-network = Netzwerkfehler beim Kontaktieren des Backends
cloud-error-not-found = Objekt am angeforderten Pfad nicht gefunden
cloud-error-permission = Zugriff vom Remote-Backend verweigert
cloud-error-keychain = Zugriff auf den Schlüsselbund des Betriebssystems fehlgeschlagen
settings-tab-remotes = Remotes
settings-tab-mobile = Mobil

# Phase 33 — mount Freally File Manager's chunk store + history archive as a
# read-only filesystem (FUSE / WinFsp). Surfaced by the History tab
# context menu's "Mount snapshot" action + the Settings → Advanced
# "Mount latest on launch" toggle.
mount-heading = Snapshot einbinden
mount-action-mount = Snapshot einbinden
mount-action-unmount = Aushängen
mount-status-mounted = Eingebunden unter { $path }
mount-error-unsafe-mountpoint = Einbindungspfad ist unsicher
mount-error-mountpoint-not-empty = Der Einbindungspunkt muss ein leeres Verzeichnis sein
mount-error-backend-unavailable = Das Einbindungs-Backend ist auf diesem System nicht verfügbar
mount-error-archive-read = Lesen des Archivs fehlgeschlagen
mount-picker-title = Verzeichnis für Einbindungspunkt auswählen
mount-toast-mounted = Snapshot eingebunden unter { $path }
mount-toast-unmounted = Snapshot ausgehängt
mount-toast-failed = Einbinden fehlgeschlagen: { $reason }
settings-mount-heading = Snapshots einbinden
settings-mount-hint = Stellt das Verlaufsarchiv als schreibgeschütztes Dateisystem bereit. Phase 33b verdrahtet den Runner-Ablauf; die FUSE/WinFsp-Kernel-Backends kommen in Phase 33c.
settings-mount-on-launch = Den neuesten Snapshot beim Start einbinden
settings-mount-on-launch-path = Einbindungspfad
settings-mount-on-launch-path-placeholder = z. B. C:\Mounts\freally

# Phase 34 — enterprise-grade audit log export + WORM (write-once-read-
# many) tamper-resistance. Settings → Advanced → Audit log collects the
# format + destination + rotation + WORM toggle; runtime records job and
# file events into the tamper-evident chain-hashed sink.
settings-audit-heading = Audit-Protokoll
settings-audit-hint = Manipulationssicheres Protokoll im Anhängemodus für jedes Auftrags- und Dateiereignis. Formate umfassen CSV, JSON-Lines, RFC 5424 Syslog, ArcSight CEF und QRadar LEEF.
settings-audit-enable = Audit-Protokollierung aktivieren
settings-audit-format = Protokollformat
settings-audit-format-json-lines = JSON-Lines (empfohlener Standard)
settings-audit-format-csv = CSV (tabellenkalkulationsfreundlich)
settings-audit-format-syslog = Syslog (RFC 5424)
settings-audit-format-cef = CEF (ArcSight)
settings-audit-format-leef = LEEF 2.0 (IBM QRadar)
settings-audit-file-path = Pfad der Protokolldatei
settings-audit-file-path-placeholder = z. B. C:\ProgramData\Freally\audit.log
settings-audit-max-size = Rotieren nach (Bytes, 0 = nie)
settings-audit-worm = WORM-Modus aktivieren (write-once-read-many)
settings-audit-worm-hint = Wendet nach jedem Erstellen oder Rotieren das Nur-Anhängen-Flag der Plattform an (Linux chattr +a, macOS chflags uappnd, Windows-Schreibschutzattribut). Selbst ein Administrator muss das Flag ausdrücklich aufheben, um das Protokoll zu kürzen.
settings-audit-test-write = Testschreibung
settings-audit-verify-chain = Kette prüfen
settings-audit-verify-file = Anderes Protokoll prüfen…
settings-audit-status-writing = Schreibt nach { $path } (bisher { $bytes }).
settings-audit-status-closed = Das Protokoll ließ sich nicht öffnen, daher wird nichts geschrieben. Prüfen Sie den Pfad.
toast-audit-test-write-ok = Testschreibung des Audit-Protokolls erfolgreich
toast-audit-verify-ok = Audit-Kette als unversehrt bestätigt
toast-audit-verify-failed = Prüfung der Audit-Kette meldete Abweichungen

# Phase 35 — destination encryption via age (X25519 / passphrase /
# SSH) + on-the-fly zstd compression with a per-extension deny
# heuristic. Surfaced through Settings → Transfer → Encryption +
# Compression; engine short-circuits to the crypt pipeline when
# either stage is active.
settings-crypt-heading = Verschlüsselung & Komprimierung
settings-crypt-status-encrypting = Gespeichert: Neue Kopien werden für { $count } Empfänger verschlüsselt ({ $kinds }).
settings-crypt-status-not-encrypting = Gespeichert: Neue Kopien werden nicht verschlüsselt.
settings-crypt-status-compressing = Komprimiert mit Stufe { $level }; { $skipped } bereits komprimierte Dateitypen bleiben unverändert.
settings-crypt-status-not-compressing = Nicht komprimiert.
settings-crypt-hint = Wandelt Dateiinhalte um, bevor sie am Ziel ankommen. Die Verschlüsselung nutzt das age-Format; die Komprimierung nutzt zstd und kann bereits komprimierte Medien anhand der Erweiterung überspringen.
settings-crypt-encryption-mode = Verschlüsselung
settings-crypt-encryption-off = Aus
settings-crypt-encryption-passphrase = Passphrase (Abfrage beim Kopierstart)
settings-crypt-encryption-recipients = Empfängerschlüssel aus Datei
settings-crypt-encryption-hint = Passphrasen werden nur für die Dauer des Kopiervorgangs im Speicher gehalten. Empfängerdateien listen einen age1…- oder ssh-Public-Key pro Zeile auf.
settings-crypt-recipients-file = Pfad der Empfängerdatei
settings-crypt-recipients-file-placeholder = z. B. C:\Users\me\recipients.txt
settings-crypt-compression-mode = Komprimierung
settings-crypt-compression-off = Aus
settings-crypt-compression-always = Immer
settings-crypt-compression-smart = Intelligent (bereits komprimierte Medien überspringen)
settings-crypt-compression-hint = Der intelligente Modus überspringt jpg, mp4, zip, 7z und ähnliche Formate, die von zstd nicht profitieren. Der Immer-Modus komprimiert jede Datei mit der gewählten Stufe.
settings-crypt-compression-level = zstd-Stufe (1-22)
settings-crypt-compression-level-hint = Niedrigere Zahlen sind schneller; höhere Zahlen komprimieren stärker. Stufe 3 entspricht dem CLI-Standard von zstd.
compress-footer-savings = 💾 { $original } → { $compressed } ({ $percent } % gespart)
compress-savings-toast = { $percent } % komprimiert ({ $bytes } gespart)
crypt-toast-recipients-loaded = { $count } Verschlüsselungsempfänger geladen
crypt-toast-recipients-error = Empfänger konnten nicht geladen werden: { $reason }
crypt-toast-passphrase-required = Die Verschlüsselung benötigt eine Passphrase, bevor der Kopiervorgang startet
crypt-toast-passphrase-set = Verschlüsselungspassphrase erfasst
crypt-footer-encrypted-badge = 🔒 Verschlüsselt (age)
crypt-footer-compressed-badge = 📦 Komprimiert (zstd)

# Phase 36 — freally CLI surface. Documented exit codes + the
# user-facing strings for plan/apply/verify/config. Help text stays
# in English (engineering accessibility) but error / info / status
# strings are localized so a localized desktop installation surfaces
# CLI errors in the same language as the GUI.
cli-help-tagline = Freally File Manager CLI — bytegenaues Kopieren, Synchronisieren, Prüfen und Auditieren von Dateien für CI/CD-Pipelines.
cli-help-exit-codes = Exit-Codes: 0 Erfolg, 1 Fehler, 2 ausstehend, 3 Konflikt, 4 Prüfung fehlgeschlagen, 5 Netz, 6 Berechtigung, 7 Datenträger voll, 8 Abbruch, 9 Konfiguration.
cli-error-bad-args = copy/move erfordert mindestens eine Quelle und ein Ziel
cli-error-unknown-algo = Unbekannter Prüfalgorithmus: { $algo }
cli-error-missing-spec = --spec ist für plan/apply erforderlich
cli-error-spec-parse = Jobspec { $path } konnte nicht geparst werden: { $reason }
cli-error-spec-empty-sources = Quellliste der Jobspec ist leer
cli-info-shape-recorded = Bandbreitenform "{ $rate }" aufgezeichnet; die Durchsetzung erfolgt über freally-shape
cli-info-stub-deferred = { $command } ist für die Folgeverdrahtung in Phase 36 vorgemerkt
cli-plan-summary = Plan: { $actions } Aktion(en), { $bytes } Byte(s); { $already_done } bereits vorhanden
cli-plan-pending = Plan meldet ausstehende Aktionen; mit `apply` erneut ausführen, um sie auszuführen
cli-plan-already-done = Plan meldet, dass nichts zu tun ist (idempotent)
cli-apply-success = Apply ohne Fehler abgeschlossen
cli-apply-failed = Apply mit einem oder mehreren Fehlern abgeschlossen
cli-verify-ok = Prüfung ok: { $algo } { $digest }
cli-verify-failed = Prüfung FEHLGESCHLAGEN für { $path } ({ $algo })
cli-config-set = { $key } = { $value } gesetzt
cli-config-reset = { $key } auf Standard zurückgesetzt
cli-config-unknown-key = Unbekannter Konfigurationsschlüssel: { $key }
cli-completions-emitted = Shell-Vervollständigungen für { $shell } nach stdout ausgegeben

# Phase 37 — desktop-side mobile companion. Settings → Mobile panel
# strings + the SAS-confirmation modal + push-notification toasts.
# The actual mobile UI lives in the Phase 37 follow-up Tauri Mobile
# target; the phone displays its own localized SAS prompt.
settings-mobile-heading = Mobiler Begleiter
settings-mobile-hint = Koppele ein iPhone oder Android-Telefon, um den Verlauf zu durchsuchen, gespeicherte Profile und Phase-36-Jobspecs zu starten und Abschlussbenachrichtigungen zu erhalten.
settings-mobile-pair-toggle = Neue Kopplungen zulassen
settings-mobile-pair-active = Kopplungsserver aktiv — scanne den QR-Code mit der Freally File Manager-Mobil-App
settings-mobile-pair-connecting = A phone is connecting — comparing codes in a moment…
settings-mobile-pair-button = Kopplung starten
settings-mobile-revoke-button = Widerrufen
settings-mobile-no-pairings = Noch keine gekoppelten Geräte
settings-mobile-pair-port = Bindungsport (0 = einen freien wählen)
pair-sas-prompt = Beide Bildschirme sollten dieselben vier Emojis zeigen. Tippe auf Übereinstimmung, wenn sie übereinstimmen.
pair-sas-confirm = Übereinstimmung
pair-sas-reject = Keine Übereinstimmung — abbrechen
pair-toast-success = Mit { $device } gekoppelt
pair-toast-failed = Kopplung fehlgeschlagen: { $reason }
push-toast-sent = Push an { $device } gesendet
push-toast-failed = Push an { $device } fehlgeschlagen: { $reason }

# Phase 38 — aggregate destination dedup + reflink fallback ladder.
# Settings → Transfer → Dedup panel + per-job-row badges (⚡
# Reflinked / 🔗 Hardlinked / 🧩 Chunk-shared / 📋 Copied) +
# pre-pass dedup-scan modal.
settings-dedup-heading = Ziel-Deduplizierung
settings-dedup-hint = Wenn Quelle und Ziel sich ein Laufwerk teilen, kann Freally File Manager Dateien auf Dateisystemebene klonen, statt Bytes zu kopieren. Reflink ist sofort + sicher; Hardlink ist schneller, aber beide Namen teilen sich den Zustand.
settings-dedup-mode-auto = Automatische Stufenfolge (Reflink → Hardlink → Chunk → Kopie)
settings-dedup-mode-reflink-only = Nur Reflink
settings-dedup-mode-hardlink-aggressive = Aggressiv (Reflink + Hardlink auch bei beschreibbaren Dateien)
settings-dedup-mode-off = Deaktiviert (immer Byte-Kopie)
settings-dedup-hardlink-policy = Hardlink-Richtlinie
settings-dedup-prescan = Zielbaum vorab auf doppelte Inhalte scannen
dedup-badge-reflinked = ⚡ Reflink
dedup-badge-hardlinked = 🔗 Hardlink
dedup-badge-chunk-shared = 🧩 Chunk-geteilt
dedup-badge-copied = 📋 Kopiert
phase42-paranoid-verify-label = Paranoide Prüfung
phase42-paranoid-verify-hint = Verwirft die zwischengespeicherten Seiten des Ziels und liest erneut vom Datenträger, um Lügen des Schreibcaches und stille Beschädigungen zu erkennen. Etwa 50 % langsamer als die Standardprüfung; standardmäßig aus.
phase42-sharing-violation-retries-label = Wiederholungsversuche bei gesperrten Quelldateien
phase42-sharing-violation-retries-hint = Wie oft wiederholt wird, wenn ein anderer Prozess die Quelldatei mit einer exklusiven Sperre offen hält. Die Wartezeit verdoppelt sich bei jedem Versuch (standardmäßig 50 ms / 100 ms / 200 ms). Standard 3, entsprechend Robocopy /R:3.
phase42-cloud-placeholder-warning = { $name } ist eine reine Cloud-OneDrive-Datei. Beim Kopieren wird ein Download ausgelöst — bis zu { $size } über deine Netzwerkverbindung.
phase42-defender-exclusion-hint = Für maximalen Kopierdurchsatz füge den Zielordner vor Massenübertragungen den Microsoft-Defender-Ausnahmen hinzu. Siehe docs/PERFORMANCE_TUNING.md.

# Phase 39 — Browser-accessible recovery UI. Settings → Advanced
# exposes these strings; the recovery server itself renders askama
# templates that always read English — these eight keys are the
# Settings prose the user actually reads in their preferred locale.
settings-recovery-heading = Web-UI zur Wiederherstellung
settings-recovery-hint = Eine Seite im Browser, um den Kopierverlauf zu sehen, wenn dieses Fenster nicht öffnet. Sie fragt nach ihrem Token.
settings-recovery-running = Läuft auf Port { $port }.
settings-recovery-stopped = Läuft nicht.
settings-recovery-rotate-confirm = Neues Token erstellen? Links und Lesezeichen mit dem alten funktionieren nicht mehr.
settings-recovery-enable = Web-UI zur Wiederherstellung aktivieren
settings-recovery-bind-address = Bindungsadresse
settings-recovery-port = Port (0 = einen freien wählen)
settings-recovery-show-url = URL & Token anzeigen
settings-recovery-rotate-token = Token rotieren
settings-recovery-allow-non-loopback = Nicht-Loopback-Bindung zulassen
settings-recovery-non-loopback-warning = WARNUNG: Das Aktivieren einer Nicht-Loopback-Bindung stellt die Wiederherstellungs-UI deinem lokalen Netzwerk zur Verfügung. Jeder, der das Token erfährt, kann deinen Kopierverlauf durchsuchen. Stelle ihr TLS oder einen Reverse-Proxy voran, falls das LAN nicht vertrauenswürdig ist.

# Phase 40 — SMB compression negotiation + cloud-VM offload helper.
# 6 SMB keys (header badge + Settings prose) + 6 cloud-offload keys
# (Remotes tab wizard for cross-cloud copy templates).
smb-compress-badge = 🗜 SMB-Komprimierung: { $algo }
smb-compress-badge-tooltip = Der Netzwerkverkehr zu diesem Ziel wird während der Übertragung komprimiert (SMB 3.1.1).
smb-compress-toast-saved = { $bytes } über das Netzwerk gespart
smb-compress-algo-unknown = unbekannter Algorithmus
settings-smb-compress-heading = SMB-Netzwerkkomprimierung
settings-smb-compress-hint = Verhandelt automatisch SMB-3.1.1-Verkehrskomprimierung bei UNC-Zielen. Kostenloser Vorteil bei langsamen Verbindungen; bei lokalen Zielen ignoriert.
cloud-offload-heading = Cloud-VM-Auslagerungshelfer
cloud-offload-hint = Beim direkten Kopieren zwischen zwei Clouds wird eine Bereitstellungsvorlage erzeugt, die den Kopiervorgang von einer winzigen kurzlebigen VM in der Cloud ausführt — die Bytes berühren nie das Netzwerk deines Laptops.
cloud-offload-render-button = Vorlage erzeugen
cloud-offload-copy-clipboard = In die Zwischenablage kopieren
cloud-offload-template-format = Vorlagenformat
cloud-offload-self-destruct-warning = Die VM fährt nach { $minutes } Minuten automatisch herunter — bestätige IAM-Rolle + Region vor der Bereitstellung.

# Phase 41 — animated before/after tree-diff preview. The `Preview
# changes` modal renders the rolled-up plan before the engine starts
# work; 14 keys cover the title, the summary header / counts, the
# row-reason labels, and the two action buttons.
preview-modal-title = Änderungen in der Vorschau
preview-summary-header = Was geschehen wird
preview-category-additions = { $count } Hinzufügungen
preview-category-replacements = { $count } Ersetzungen
preview-category-skips = { $count } übersprungen
preview-category-conflicts = { $count } Konflikte
preview-category-unchanged = { $count } unverändert
preview-bytes-to-transfer = { $bytes } zu übertragen
preview-reason-source-newer = Quelle ist neuer
preview-reason-dest-newer = Ziel ist neuer — wird übersprungen
preview-reason-content-different = Inhalt unterscheidet sich
preview-reason-identical = Identisch mit der Quelle
preview-button-run = Plan ausführen
preview-button-reduce = Meinen Plan reduzieren…

# Phase 42 — perceptual-hash visual-similarity dedup. Eight keys cover
# the pre-copy "looks visually identical" warning + the Settings panel.
perceptual-warn-title = Sieht visuell identisch aus
perceptual-warn-body = { $name } am Ziel scheint mit dem Quellbild übereinzustimmen. Trotzdem weiterkopieren?
perceptual-warn-keep-both = Beide behalten
perceptual-warn-skip = Diese Datei überspringen
perceptual-warn-overwrite = Trotzdem überschreiben
perceptual-settings-heading = Deduplizierung nach visueller Ähnlichkeit
perceptual-settings-hint = Erkennt visuell identische Bilder am Ziel, bevor sie überschrieben werden. Der Hash ist perzeptuell (erkennt dasselbe Bild, das in einem anderen Format neu gespeichert wurde), nicht bytegenau.
perceptual-settings-threshold-label = Warnschwelle (niedriger = strengere Übereinstimmung)

# Phase 42 Part B — per-file rolling versions (Time Machine for any
# destination). 8 keys cover the version-list panel + retention picker.
version-list-heading = Vorherige Versionen
version-list-empty = Keine früheren Versionen dieser Datei
version-list-restore = Diese Version wiederherstellen
version-retention-heading = Vorherige Versionen beim Überschreiben behalten
version-retention-none = Jede Version für immer behalten
version-retention-last-n = Letzte { $n } Versionen behalten
version-retention-older-than-days = Versionen löschen, die älter sind als { $days } Tage
version-retention-gfs = Stündlich { $h } · täglich { $d } · wöchentlich { $w } · monatlich { $m }

# Phase 43 — forensic chain-of-custody manifests + BLAKE3 verified
# streaming. 14 keys cover the Settings → Provenance panel
# (heading, hint, toggles, TSA URL, signing-key management) plus
# the post-job manifest notification + the verify command's two
# headline result lines.
provenance-settings-heading = Forensische Lückenlose-Beweiskette
provenance-settings-hint = Signiere jeden Kopierauftrag mit einem BLAKE3 + ed25519-Manifest. Prüfer können den Zielbaum später erneut hashen und nachweisen, dass sich seit dem Kopiervorgang kein Byte geändert hat.
provenance-settings-enable-default = Jeden neuen Auftrag standardmäßig signieren
provenance-settings-show-after-job = Manifest nach jedem abgeschlossenen Auftrag anzeigen
provenance-settings-tsa-url-label = Standard-URL der RFC-3161-Zeitstempelstelle
provenance-settings-tsa-url-hint = Optional. Wenn gesetzt, tragen Manifeste einen kostenlosen TSA-Zeitstempel, der nachweist, dass die Bytes zu diesem Zeitpunkt existierten. Leer lassen, um zu überspringen.
provenance-settings-keys-heading = Signaturschlüssel
provenance-settings-keys-generate = Neuen Schlüssel erzeugen
provenance-settings-keys-import = Schlüssel importieren…
provenance-settings-keys-export = Öffentlichen Schlüssel exportieren…
provenance-job-completed-title = Provenienz-Manifest gespeichert
provenance-job-completed-body = { $count } Dateien signiert → { $path }
provenance-verify-clean = Manifest gültig für { $count } Dateien; Signatur { $sig }; Merkle-Wurzel OK.
provenance-verify-tampered = Manifest UNGÜLTIG — { $tampered } manipuliert, { $missing } fehlend.
# Roadmap 17.5t — the forensic tab, wired: its key, its manifests.
# MT
provenance-job-completed-unsigned-body = { $count } Dateien erfasst, unsigniert → { $path }
provenance-stamp-failed = Das Manifest wurde ohne Zeitstempel geschrieben: { $reason }
provenance-settings-keys-none = Noch kein Signaturschlüssel: Manifeste werden unsigniert geschrieben.
provenance-settings-keys-locked = Der Signaturschlüssel dieses Laufwerks liegt in seiner Zugangsdatei: Entsperren Sie sie im Cloud-Bereich, um Manifeste zu signieren.
provenance-settings-keys-replace-confirm = Signaturschlüssel ersetzen? Mit dem alten Schlüssel signierte Manifeste bleiben nur mit dessen öffentlichem Schlüssel prüfbar.
provenance-settings-keys-made = Ein neuer Signaturschlüssel wurde erstellt.
provenance-settings-keys-imported = Der Signaturschlüssel wurde importiert.
provenance-settings-keys-exported = Der öffentliche Schlüssel wurde gespeichert.

# Phase 44 — SSD-aware whole-drive sanitize (NVMe Sanitize / OPAL
# Crypto Erase) + the per-file shred refusal on copy-on-write
# filesystems. 16 keys cover the new "Drive sanitize" Settings
# subsection and the localized error messages.
sanitize-heading = Sichere Bereinigung des gesamten Laufwerks
sanitize-hint = NVMe Sanitize, OPAL Crypto Erase und ATA Secure Erase löschen ein Flash-Laufwerk in Millisekunden auf Firmware-Ebene. Das Überschreiben einzelner Dateien ist auf Flash bedeutungslos — mehrfaches Schreddern verbraucht nur NAND. Nutze dies für eine echte Bereinigung.
sanitize-pick-device = Zu bereinigendes Laufwerk auswählen
sanitize-mode-label = Bereinigungsmethode
sanitize-mode-nvme-format = NVMe Format (mit Secure Erase)
sanitize-mode-nvme-sanitize-block = NVMe Sanitize — Block Erase (langsam, jede Zelle)
sanitize-mode-nvme-sanitize-crypto = NVMe Sanitize — Crypto Erase (sofort)
sanitize-mode-ata-secure-erase = ATA Secure Erase (ältere SATA-SSDs)
sanitize-mode-opal-crypto-erase = TCG OPAL Crypto Erase (selbstverschlüsselnde Laufwerke)
sanitize-mode-apfs-crypto-erase = APFS Crypto Erase (FileVault-Schlüssel rotieren, nur macOS)
sanitize-confirm-1 = Dies zerstört JEDES Byte auf { $device }. Es gibt kein Rückgängig.
sanitize-confirm-2 = Ich verstehe, dass alle Partitionen, alle Dateien und alle Snapshots auf { $device } dauerhaft unlesbar werden.
sanitize-confirm-3 = Gib den Modellnamen des Laufwerks ein, um fortzufahren: { $model }
sanitize-running = { $device } wird bereinigt ({ $mode }) — dies kann von Millisekunden (Crypto Erase) bis zu mehreren zehn Minuten (Block Erase) dauern. Nicht ausschalten.
sanitize-completed = Bereinigung abgeschlossen — { $device } ist jetzt leer.
ssd-honest-shred-meaningless = Das Schreddern einzelner Dateien auf einem Copy-on-Write-Dateisystem (Btrfs / ZFS / APFS) kann die zugrunde liegenden Blöcke nicht erreichen. Nutze stattdessen die Bereinigung des gesamten Laufwerks plus Rotation des Schlüssels der vollständigen Festplattenverschlüsselung.
ssd-honest-advisory = Diese Datei liegt auf Flash. Das Überschreiben einzelner Dateien verursacht NAND-Verschleiß und garantiert NICHT, dass die ursprünglichen Zellen unwiederherstellbar sind. Für sensible Daten bereinige das gesamte Laufwerk.

# Phase 44.1f post-review — placeholder toast for SanitizeTab
# buttons whose Tauri IPC has not yet landed.
sanitize-action-staged = Phase 44.1 — die IPC-Verdrahtung für diese Aktion kommt in einem Folge-Commit.

# Phase 45.3 — named-queue tab strip (Subfeature A). Tabs surface
# once the QueueRegistry holds at least one queue; the synthesised
# default tab keeps legacy single-queue jobs reachable.
queue-tab-default = Standard
queue-tab-empty-state = Auftragswarteschlangen
queue-badge-tooltip = Ausstehende und laufende Aufträge in dieser Warteschlange

# Phase 45.4 — drag-progress-merge (Subfeature B). Drag a queue tab
# onto another to merge their job lists. The default tab is neither
# draggable nor a drop target; only registry queues participate.
queue-drag-hint = Auf eine andere Warteschlange ziehen, um zusammenzuführen
queue-merge-confirm = Zum Zusammenführen ablegen
queue-merge-toast = Warteschlangen zusammengeführt

# Phase 45.5 — F2-queue UX (Subfeature C). F2 toggles
# `auto_enqueue_next` so every fresh enqueue piles into the running
# queue rather than spawning a parallel one. Status pill renders in
# the Footer; pulsing dot renders on the running tab.
queue-f2-active-hint = F2-Modus: Jede neue Einreihung landet in dieser Warteschlange
queue-f2-toggled-on = F2-Warteschlangenmodus EIN — neue Einreihungen schließen sich der laufenden Warteschlange an
queue-f2-toggled-off = F2-Warteschlangenmodus AUS — neue Einreihungen erzeugen parallele Warteschlangen
queue-f2-status-bar = F2-Warteschlangenmodus: EIN

# Phase 45.6 — tray destination targets (Subfeature D). Pinned
# destinations appear in the OS tray menu; clicking one arms it as
# the active drop target so the next file drop bypasses the
# DropStagingDialog. Settings → General hosts the list editor.
tray-target-section-title = Infobereich-Ziele
tray-target-section-hint = Angeheftete Ziele erscheinen im Infobereichsmenü. Klicke eines an, um es als nächstes Ablageziel scharfzuschalten.
tray-target-empty = Noch keine Infobereich-Ziele angeheftet.
tray-target-remove = Entfernen
tray-target-add-label = Bezeichnung
tray-target-add-path = Pfad oder Backend-URI
tray-target-add = Hinzufügen
tray-target-armed-toast = Lege deine nächste Datei ab, um sie an { $label } zu senden
tray-target-active-pill = → { $label }

# Phase 45.7 follow-up — pinned-destination validation errors. The
# `queue_pin_destination` IPC returns these Fluent keys verbatim
# when input fails the IPC-boundary checks; the toast layer renders
# them via `t(...)` (Toast.svelte detects kebab-case-lowercase and
# routes through the locale table). Phase 17e's `err-path-escape` /
# `err-destination-empty` cover the path-traversal + empty cases for
# a routed job (`start_copy`); the keys below are pin-specific.
err-pinned-destination-label-empty = Die Bezeichnung des Infobereich-Ziels darf nicht leer sein.
err-pinned-destination-path-empty = Der Pfad des Infobereich-Ziels darf nicht leer sein.
err-pinned-destination-label-too-long = Die Bezeichnung des Infobereich-Ziels ist zu lang (max. 64 Zeichen).
err-pinned-destination-path-too-long = Der Pfad des Infobereich-Ziels ist zu lang (max. 1024 Zeichen).
err-pinned-destination-label-invalid = Die Bezeichnung des Infobereich-Ziels enthält nicht erlaubte Zeichen (Zeilenumbruch, Wagenrücklauf oder NUL).
err-pinned-destination-path-invalid = Der Pfad des Infobereich-Ziels enthält nicht erlaubte Zeichen (Zeilenumbruch, Wagenrücklauf oder NUL).
err-pinned-destination-too-many = Du hast das Limit von 50 Infobereich-Zielen erreicht. Entferne eines, um ein weiteres hinzuzufügen.

# Phase 46.6 — Settings → Plugins tab. The IPC layer in
# `apps/freally-ui/src-tauri/src/plugin_commands.rs` enumerates the
# per-user plugin store under `<config_dir>/plugins/`; the
# `PluginsTab.svelte` component renders these strings against the
# returned manifest + grant state.
settings-tab-plugins = Plugins
plugin-heading = Plugins
plugin-hint = In der Sandbox laufende WASM-Plugins erweitern Freally File Manager um eigene Hooks. Jedes Plugin läuft unter CPU- und Speicherlimits pro Aufruf und sieht nur die Host-Fähigkeiten, die du ihm gewährst.
plugin-list-empty = Noch keine Plugins installiert.
plugin-enabled = Aktiviert
plugin-disabled = Deaktiviert
plugin-hooks = Hooks
plugin-capabilities = Fähigkeiten
plugin-no-capabilities = (keine)
plugin-directory = Speicherort
plugin-install-from-file = Aus Datei installieren…
plugin-install-from-url = Aus URL installieren…
plugin-url-wasm = WASM-URL
plugin-url-manifest = Manifest-URL
plugin-url-hash = BLAKE3-Hash
plugin-url-preview = Vorschau
plugin-url-confirm = Installation bestätigen

# Phase 31b — power-policy settings (Power tab).
settings-tab-power = Energie
settings-power-hint = Kopien je nach Energiezustand drosseln oder pausieren: Akku, getaktetes/Mobilfunknetz, Präsentation/Vollbild oder thermische CPU-Drosselung.
settings-power-enabled = Energieabhängige Drosselung aktivieren
settings-power-battery = Im Akkubetrieb
settings-power-metered = In getaktetem Netzwerk
settings-power-cellular = Im Mobilfunknetz
settings-power-presentation = Während einer Präsentation
settings-power-fullscreen = Im Vollbild
settings-power-thermal = Bei thermischer Drosselung
settings-power-continue = Fortsetzen
settings-power-pause = Pausieren
err-server-not-implemented = Der Servermodus ist noch nicht verfügbar.
err-webhook-not-implemented = Webhook-Zustellung ist noch nicht verfügbar.

# Phase 47 — "why is this slow?" diagnostics (bottleneck badge + tooltip).
bottleneck-source-io = Quelle I/O
bottleneck-dest-io = Ziel I/O
bottleneck-network = Netzwerk
bottleneck-antivirus = Antivirus
bottleneck-cpu = CPU
bottleneck-thermal = Thermisch
bottleneck-unknown = Unbekannt
diag-aria = Engpass: { $cause }
diag-tooltip = Begrenzt durch { $cause } · { $rate }
diag-spark-aria = Durchsatz der letzten Minute
diag-keeping-up = Hält Schritt
diag-label = Diagnose

# Phase 48 — server mode + observability (Settings → Server).
settings-tab-server = Server
server-hint = Führen Sie Freally File Manager als headless Dateiserver aus. Wählen Sie die bereitzustellenden Protokolle, legen Sie Adresse und freizugebenden Ordner fest und verlangen Sie optional eine Authentifizierung.
server-protocols = Protokolle
server-bind-addr = Bind-Adresse
server-root = Freigegebener Ordner
server-readonly = Schreibgeschützt (Uploads und Löschungen ablehnen)
server-auth-mode = Authentifizierung
server-auth-none = Keine
server-auth-bearer = Bearer-Token
server-auth-basic = Basic (Benutzername + Passwort)
server-auth-token = Token
server-auth-user = Benutzername
server-auth-password = Passwort
otel-endpoint = OpenTelemetry-Endpunkt
webhook-section = Webhooks
webhook-url = Webhook-URL
webhook-add = Webhook hinzufügen
webhook-remove = Entfernen
webhook-empty = Keine Webhooks konfiguriert.
webhook-pushover-token = Pushover-Token
webhook-pushover-user = Pushover-Benutzer
server-start = Server starten
server-stop = Server stoppen
server-status-running = Läuft auf { $addr }
server-status-stopped = Gestoppt
server-metrics-url = Metriken
err-server-no-protocols = Wählen Sie mindestens ein Protokoll, bevor Sie den Server starten.
err-server-bind = Die Serveradresse konnte nicht gebunden werden. Sie ist möglicherweise bereits belegt.

# Library drawer (Phase 49) — unified content-addressed repository view.
footer-library = Bibliothek
library-title = Bibliothek
library-loading = Repository wird geladen…
library-unavailable = Repository nicht verfügbar
library-tab-live = Live
library-tab-snapshots = Snapshots
library-hero-savings = { $effective } effektive Daten bereitgestellt · { $pct } gespart
library-hero-empty = { $chunks } Chunks gespeichert — noch keine Snapshots
library-stat-stored = Auf Datenträger gespeichert
library-stat-effective = Effektive Daten
library-stat-snapshots = Snapshots
library-stat-chunks = Eindeutige Chunks
library-snapshot-empty = Noch keine Snapshots
library-snapshot-files = { $n } Dateien
repo-kind-copy = Kopie
repo-kind-sync = Sync
repo-kind-version = Version
repo-kind-backup = Backup
# Phase 49o — snapshot diff / compare.
library-tab-compare = Vergleichen
repo-change-added = Hinzugefügt
repo-change-removed = Entfernt
repo-change-modified = Geändert
repo-change-unchanged = Keine Änderungen
repo-diff-summary = { $added } hinzugefügt · { $removed } entfernt · { $modified } geändert
repo-diff-bytes-added = { $bytes } neu
repo-diff-pick-two = Zwei Snapshots zum Vergleichen auswählen
# Phase 49r — statistics / reports.
library-tab-reports = Berichte
report-growth-title = Speicherwachstum
report-by-kind-title = Nach Art
report-top-files-title = Top-Dateien
report-dedup-ratio = { $pct }% dedupliziert
report-export = Bericht exportieren
report-exported = Bericht gespeichert unter { $path }
report-file-versions = { $n } Versionen
# Phase 49p — pinning / prune.
repo-pin = Anheften
repo-unpin = Lösen
repo-pinned-badge = Angeheftet
repo-prune-title = Bereinigen
repo-prune-keep-last = Neueste behalten
repo-prune-removed = { $n } Snapshots bereinigt
repo-prune-none = Nichts zu bereinigen

# Phase 49c — Sicherungsquellen.
library-tab-sources = Quellen
backup-add-source = Quelle hinzufügen…
backup-source-path-ph = Zu sichernder Ordner…
backup-exclude-ph = Ausschluss-Globs (kommagetrennt)
backup-now = Jetzt sichern
backup-remove = Entfernen
backup-edit-name = Name der Quelle
backup-edit-excludes = Auslassen (Muster, durch Kommas getrennt)
backup-empty = Noch keine Sicherungsquellen
backup-never-run = Nie gesichert
backup-last-run = Letzte Sicherung { $when }
backup-running = Sicherung läuft… { $files } Dateien
backup-toast-started = { $label } wird gesichert…
backup-toast-completed = { $label } gesichert: { $files } Dateien
backup-toast-failed = Sicherung von { $label } fehlgeschlagen: { $reason }
# Phase 49e — per-source retention + prune.
backup-retention = Aufbewahrung
backup-retention-keep-all = Alle behalten
backup-retention-last = Letzte { $n } behalten
backup-retention-days = Älter als { $days } Tage
backup-retention-gfs = GFS-Rotation
backup-prune-now = Jetzt bereinigen
backup-prune-none = Nichts zu bereinigen
backup-prune-confirm = { $count } Snapshot(s) dieser Quelle nach ihrer Aufbewahrung entfernen? Den Platz gibt „Speicher freigeben“ frei.
backup-prune-result = { $removed } Snapshots entfernt · { $bytes } freigegeben
# Phase 49f — per-source scheduling.
backup-schedule = Zeitplan
backup-schedule-manual = Manuell
backup-schedule-hourly = Stündlich
backup-schedule-daily = Täglich
backup-schedule-weekly = Wöchentlich
backup-next-run = Nächste Ausführung { $when }
backup-not-scheduled = Nicht geplant
# Phase 49g — source filters.
backup-include-ph = Include-Globs (kommagetrennt)
backup-skip-hidden = Versteckte überspringen
# Phase 49q — notifications.
notify-title = Benachrichtigungen
notify-on-success = Bei Erfolg
notify-on-failure = Bei Fehler
notify-test = Test senden
notify-test-sent = Test an { $n } Ziel(e) gesendet

# Phase 49d — Wiederherstellungs-Browser.
restore-browse = Wiederherstellen…
restore-title = Aus Snapshot wiederherstellen
restore-select-all = Alle auswählen
restore-dest = Wiederherstellen nach
restore-confirm = { $n } Dateien wiederherstellen
restore-empty = Dieser Snapshot enthält keine Dateien
restore-conflict-body = { $count } ausgewählte Dateien sind am Ziel bereits vorhanden.
restore-conflict-overwrite = Überschreiben
restore-conflict-skip = Vorhandene überspringen
restore-conflict-keep-both = Beide behalten
restore-toast-done = { $restored } wiederhergestellt, { $skipped } übersprungen
restore-toast-failed = Wiederherstellung fehlgeschlagen: { $reason }
snapshot-forget = Vergessen

# Phase 49p — inline snapshot metadata editing
# MT
snapshot-field-label = Name
snapshot-field-description = Beschreibung
snapshot-field-tags = Schlagwörter (durch Komma getrennt)

snapshot-forget-toast = Snapshot vergessen — „Speicher freigeben“ ausführen, um ihn freizugeben
library-reclaim = Speicher freigeben
# Phase 49i — full compaction.
library-compact = Vollständige Kompaktierung
library-compact-started = Kompaktierung gestartet — siehe Aufgaben
# Phase 49h — compression.
library-stat-compression = Durch Komprimierung gespart
storage-compression = Komprimierung
storage-compression-off = Aus
storage-compression-auto = Automatisch (nicht komprimierbare überspringen)
storage-compression-always = Immer
storage-compression-restart = Wird beim nächsten Start angewendet
# Phase 49j — tasks & progress center.
footer-tasks = Aufgaben
tasks-title = Aufgaben
tasks-empty = Noch keine Aufgaben
tasks-running = Läuft
tasks-recent = Kürzlich
tasks-cancel = Abbrechen
task-state-running = Läuft
task-state-completed = Abgeschlossen
task-state-failed = Fehlgeschlagen
task-state-cancelled = Abgebrochen
# Phase 49k — repository setup/connect wizard.
repo-wizard-title = Repository verbinden
repo-wizard-create-tab = Neu erstellen
repo-wizard-connect-tab = Vorhandenes verbinden
repo-field-name = Name
repo-field-path = Speicherort
repo-field-password = Passphrase (optional)
repo-action-create = Erstellen
repo-action-connect = Verbinden
repo-action-browse = Durchsuchen…
repo-switcher-label = Repository
repo-action-forget = Vergessen
repo-action-change-pass = Passphrase ändern…

# Phase 50i — repository access key slots
# MT
repo-keys-title = Zugangsschlüssel
repo-keys-empty = Dieses Repository hat keine Passphrase-Sperre.
repo-key-label = Bezeichnung
repo-key-password = Neues Passwort
repo-key-auth = Vorhandenes Passwort
repo-action-add-key = Schlüssel hinzufügen
repo-action-remove-key = Widerrufen
repo-action-recovery = Wiederherstellungsschlüssel erzeugen

# Phase 50h — repository replication (3-2-1)
# MT
repo-action-replicate = Replizieren nach…

# Phase 50g — per-repository pack storage backend
# MT
repo-remote-label = Pack-Speicher
repo-remote-local = Lokale Festplatte
repo-remote-restart = Änderungen am Pack-Speicher gelten ab dem nächsten Start.
repo-remote-unknown = Dieses Remote ist nicht konfiguriert.
repo-remote-not-empty = Dieses Repository enthält bereits Daten. Der Speicherort für Pakete lässt sich nur wählen, solange es leer ist — replizieren Sie stattdessen in ein neues Repository.

repo-replicate-done = Repliziert: { $copied } Snapshot(s) kopiert, { $skipped } bereits vorhanden
repo-replicate-same-path = Das Ziel ist dasselbe Repository wie die Quelle.
repo-replicate-password = Passphrase des Ziels (falls es eine hat)

repo-recovery-once = Jetzt sichern — wird nur einmal angezeigt:

repo-password-old = Aktuelle Passphrase
repo-password-new = Neue Passphrase
repo-error-exists = An diesem Speicherort existiert bereits ein Repository
repo-error-not-found = An diesem Speicherort wurde kein Repository gefunden
repo-error-bad-pass = Falsche Passphrase
repo-note-no-encryption = Die Passphrase regelt nur den Zugriff; Verschlüsselung im Ruhezustand folgt in einer späteren Version
repo-confirm-forget = "{ $name }" aus der Liste entfernen? Deine Daten bleiben auf der Festplatte.
repo-toast-created = Repository "{ $name }" erstellt
repo-toast-connected = Mit "{ $name }" verbunden
repo-toast-pass-changed = Passphrase aktualisiert
# Phase 49l — Sources dashboard.
library-tab-overview = Übersicht
library-source-empty = Noch keine Quellen
library-source-unknown = (nicht angegebene Quelle)
library-source-snapshots = { $n } Snapshots
library-source-latest = Neueste { $when }
# Phase 49n — verify & repair.
repo-action-verify = Prüfen
repo-action-verify-deep = Prüfen (alle Daten lesen)
repo-action-repair = Reparieren…
repo-verify-clean = { $files } Dateien / { $chunks } Blöcke geprüft — keine Schäden
repo-verify-damaged = { $missing } fehlend, { $corrupt } beschädigte Blöcke
repo-repair-confirm = { $n } Snapshots entfernen, die nicht mehr wiederhergestellt werden können?
repo-repair-removed = { $n } beschädigte Snapshots entfernt
repo-repair-none = Nichts zu reparieren — das Repository ist sauber
repo-gc-done = { $bytes } freigegeben ({ $chunks } Blöcke)
restore-toast-partial = { $restored } wiederhergestellt, { $skipped } übersprungen, { $failed } fehlgeschlagen

# More Freally apps (embedded Central panel) — host chrome
# First-run EULA acceptance gate.
eula-title = Endbenutzer-Lizenzvereinbarung
eula-version = Version { $version }
eula-intro = Bitte lesen Sie die folgende Vereinbarung. Sie müssen ihr zustimmen, bevor Sie Freally File Manager verwenden können.
eula-scroll-hint = Zum Ende scrollen, um „Ich stimme zu" zu aktivieren.
eula-thanks = Danke fürs Lesen.
eula-agree = Ich stimme zu
eula-decline = Ablehnen & Beenden
eula-error = Zustimmung konnte nicht gespeichert werden: { $error }

# FFM-M01 — Explorer copy-verb takeover.
settings-intercept-copy-unsupported = Kopie-Interception ist nur unter Windows verfügbar.
settings-intercept-copy-needs-menu = Zuerst die Kontextmenü-Integration aktivieren — der Kopier-Handler muss registriert sein, bevor die Interception übernehmen kann.
settings-revert-copy-handler = Auf Windows-Kopier-Handler zurücksetzen
toast-copy-handler-reverted = Auf den Windows-Kopier-Handler zurückgesetzt
settings-context-menu-hint = Registriert oder entfernt Freallys Rechtsklick-Menü und Kopier-Handler im Betriebssystem (pro Benutzer, ohne Admin).
paste-chooser-title = Kopieren & Einfügen
first-run-copy-later = Freally startet mit Windows, um sie abzufangen. Sie können das später unter Einstellungen → Shell ändern.
first-run-copy-ask-hint = Für jedes Einfügen Windows-Explorer oder Freally File Manager wählen
first-run-copy-ask = Jedes Mal fragen
first-run-copy-freally-hint = Als Standard-Kopierprogramm festlegen: jedes Einfügen und Ziehen kopiert mit Freally
first-run-copy-freally = Freally File Manager
first-run-copy-lead = Wenn Sie im Windows-Explorer Dateien einfügen oder ziehen:
first-run-copy-title = Wer kopiert Dateien im Explorer?
paste-chooser-moving = { $count } Element(e) werden verschoben nach
paste-chooser-copying = { $count } Element(e) werden kopiert nach
paste-chooser-close = Schließen
paste-chooser-files = { $count } Datei(en) — Ziel wählen
paste-chooser-system-copy = Windows-Explorer
paste-chooser-system-move = Windows-Explorer
paste-chooser-system-hint = Die Kopie von Windows selbst
paste-chooser-freally-copy = Freally File Manager
paste-chooser-freally-move = Freally File Manager
paste-chooser-freally-hint = Verifizierte byte-genaue Übertragung
settings-paste-engine = Kopierprogramm (Einfügen und Ziehen im Explorer)
settings-paste-engine-ask = Jedes Mal fragen
settings-paste-engine-freally = Freally File Manager (Standard-Kopierprogramm)
settings-paste-engine-windows = Windows-Explorer
settings-paste-engine-hint = Wer kopiert, was Sie im Windows-Explorer einfügen oder ziehen.
toast-system-paste-done = { $items } Element(e) eingefügt

# FFM-M02 — transactional undo.
undo-title-copy = Kopieren rückgängig — kopierte Dateien entfernen?
undo-title-move = Verschieben rückgängig — Dateien zurückverschieben?
undo-summary = { $ready } von { $total } Einträgen können rückgängig gemacht werden; der Rest wurde geändert, fehlt oder steht in Konflikt.
undo-action-trash = In den Papierkorb
undo-action-move-back = Zurückverschieben
undo-status-ready = Bereit
undo-status-skip-missing = Fehlt — übersprungen
undo-status-skip-changed = Geändert — übersprungen
undo-status-conflict = Ursprünglicher Pfad belegt
undo-cancel = Abbrechen
undo-confirm = { $count } Einträge rückgängig machen
toast-undo-done = Rückgängig abgeschlossen: { $done } erledigt, { $skipped } übersprungen, { $failed } fehlgeschlagen
toast-undo-nothing = Nichts rückgängig zu machen
history-undo = Rückgängig
history-undo-hint = Diesen Auftrag umkehren: kopierte Dateien wandern in den Papierkorb, verschobene kehren an ihren Ursprungsort zurück

# FFM-M03 — trash-aware delete.
menu-trash-source = Quelle in den Papierkorb
trash-confirm = In den Papierkorb verschieben?
{ $path }
toast-trash-done = In den Papierkorb verschoben: { $trashed } Element(e), { $failed } fehlgeschlagen
settings-safety-confirm-trash = Vor dem Löschen in den Papierkorb bestätigen
settings-safety-move-to-trash = Verschobene Quelldateien in den Papierkorb
settings-safety-move-to-trash-hint = Beim Verschieben die Quelle in den Papierkorb legen statt sie zu löschen — ein wiederherstellbares Verschieben.

# FFM-M04/M05 — eject + keep-awake.
menu-eject-destination = Ziellaufwerk auswerfen
toast-eject-done = Laufwerk ausgeworfen — sicher entfernbar
toast-eject-failed = Auswerfen fehlgeschlagen: { $error }
settings-power-keep-awake = Computer wach halten, während Aufträge laufen
settings-power-keep-awake-hint = Hält eine System-Wachsperre (kein Schlaf, kein Bildschirmschoner), solange ein Auftrag kopiert.

# FFM-M06 — content-aware collision policies.
collision-policy-skip-identical-else-overwrite = Nur überschreiben, wenn der Inhalt abweicht
collision-policy-skip-identical-else-prompt = Überspringen, wenn identisch, sonst fragen

# FFM-M07 — failed-file ledger + retry.
history-retry-failed = Fehlgeschlagene wiederholen
history-retry-failed-hint = Nur die in diesem Auftrag fehlgeschlagenen Dateien erneut kopieren
history-export-failed = Fehlgeschlagene exportieren
history-export-failed-hint = Die Liste fehlgeschlagener Dateien als CSV / TXT / JSON speichern
toast-retry-failed-none = Keine fehlgeschlagenen Dateien zum Wiederholen
toast-retry-failed-queued = { $count } fehlgeschlagene Datei(en) erneut eingereiht
toast-failed-exported = Fehlerliste exportiert

# FFM-M08 — checksum sidecars.
menu-create-checksums = Prüfsummen erstellen (SHA-256)
toast-checksums-created = Prüfsummen für { $files } Datei(en) geschrieben
sidecar-verify-clean-title = Alle Dateien verifiziert
sidecar-verify-bad-title = Prüfsummenüberprüfung fehlgeschlagen
sidecar-verify-summary = { $ok } OK, { $failed } fehlgeschlagen, { $missing } fehlend
sidecar-verify-failed = Abweichung
sidecar-verify-missing = Fehlt
sidecar-verify-close = Schließen

# FFM-M09 — hash inspector + clipboard compare.
footer-hash = Hash
hash-inspector-title = Hash-Inspektor
hash-inspector-algo-label = Algorithmus
hash-inspector-add-files = Dateien hinzufügen…
hash-inspector-add-folders = Ordner hinzufügen…
hash-inspector-run = Hashen
hash-inspector-hashing = Wird gehasht…
hash-inspector-clear = Leeren
hash-inspector-close = Schließen
hash-inspector-empty = Dateien oder Ordner auswählen und dann hashen.
hash-inspector-compare-label = Mit einem Hashwert vergleichen
hash-inspector-compare-placeholder = Hashwert, Prüfsummenzeile oder SFV-Zeile einfügen
hash-inspector-compare-invalid = Das sieht nicht nach einem Hashwert aus.
hash-inspector-pair-identical = Die beiden Dateien sind identisch
hash-inspector-pair-different = Die beiden Dateien unterscheiden sich
hash-inspector-truncated = Es werden die ersten { $rows } Dateien angezeigt; der Rest der Auswahl wurde übersprungen.

# FFM-M10 — copy-verification certificate export.
history-export-certificate = Zertifikat
history-export-certificate-hint = Diesen Auftrag als druckbares HTML-/CSV-/JSON-Prüfzertifikat exportieren
certificate-sign-prompt = Zertifikat mit einem privaten ed25519-Schlüssel signieren? Abbrechen exportiert es unsigniert.
certificate-key-picker-title = ed25519-Signaturschlüssel wählen (PKCS#8 PEM)
toast-certificate-exported = Zertifikat exportiert ({ $files } Datei(en))
toast-certificate-exported-signed = Signiertes Zertifikat exportiert ({ $files } Datei(en))

# FFM-M11 — verify-only re-audit.
footer-reaudit = Erneut prüfen
history-reverify = Erneut prüfen
history-reverify-hint = Quelle und Ziel dieses Auftrags neu hashen und Abweichungen melden (schreibt nichts)
reaudit-title = Reine Überprüfung
reaudit-hint = Ein Quell-/Zielpaar neu hashen und Abweichungen melden — schreibt nichts
reaudit-pick-source = Quellordner zum erneuten Prüfen wählen
reaudit-pick-destination = Zielordner zum Vergleichen wählen
reaudit-clean-title = Keine Abweichung — die Bäume stimmen überein
reaudit-drift-title = Abweichung festgestellt
reaudit-summary = { $ok } gleich, { $differs } abweichend, { $missing } fehlend, { $extra } zusätzlich, { $errors } unlesbar ({ $algo })
reaudit-status-differs = Abweichend
reaudit-status-missing = Am Ziel nicht vorhanden
reaudit-status-extra = Nur am Ziel
reaudit-status-error = Unlesbar
reaudit-close = Schließen

# FFM-M12 — cross-filesystem filename doctor.
doctor-title = Dateinamen-Prüfer
doctor-summary = { $flagged } von { $scanned } Namen kann das Ziel ({ $target }) nicht aufnehmen
doctor-issue-reserved-name = Reservierter Gerätename
doctor-issue-illegal-char = Unzulässiges Zeichen
doctor-issue-trailing-dot-space = Punkt oder Leerzeichen am Ende
doctor-issue-component-too-long = Name zu lang
doctor-issue-path-too-long = Pfad zu lang
doctor-issue-case-collision = Groß-/Kleinschreibungs-Kollision
doctor-no-rename = Keine sichere Umbenennung
doctor-apply = { $count } Datei(en) umbenennen
doctor-toast-applied = { $renamed } umbenannt, { $failed } fehlgeschlagen

# FFM-M13 — file-list import as a copy source.
action-import-list = Liste importieren…
filelist-title = Dateiliste importieren
filelist-hint = Eine TXT-/CSV-/JSON-Pfadliste als Quellmenge des Auftrags verwenden
filelist-picker-title = Dateiliste wählen (TXT / CSV / JSON)
filelist-summary = { $found } Datei(en) gefunden, { $missing } fehlen
filelist-missing-header = { $count } aufgeführte Pfad(e) existieren nicht mehr
filelist-preserve-structure = Ordnerstruktur relativ zu einem Stammverzeichnis erhalten
filelist-relative-root-placeholder = Relatives Stammverzeichnis
filelist-toast-queued = { $files } Datei(en) aus der Liste eingereiht
filelist-toast-empty = Diese Liste enthielt keine Pfade

# FFM-M14 — preflight / dry-run report export.
preflight-report-action = Plan exportieren
preflight-report-hint = Diesen Probelauf als HTML / CSV / JSON speichern, bevor etwas kopiert wird
preflight-report-toast = Plan exportiert — { $files } Datei(en), { $findings } Namensbefund(e)

# FFM-M15 — damaged-media salvage.
footer-salvage = Rettung
salvage-title = Von beschädigten Medien retten
salvage-hint = Alles Lesbare aus einer defekten Datei retten, Unlesbares kartieren und beim nächsten Mal nur die Lücken erneut versuchen
salvage-pick-source = Zu rettende Datei wählen
salvage-pick-destination = Wohin die gerettete Kopie geschrieben wird
salvage-toast-complete = Rettung abgeschlossen — { $bytes } Byte(s), keine Lücken
salvage-toast-gaps = { $bytes } Byte(s) gerettet; { $missing } Byte(s) unlesbar in { $gaps } Lücke(n)

# FFM-M16 — whole-job elevated batch with a consent ledger.
history-elevate-batch = Alle erhöhen
history-elevate-batch-hint = Alle Pfade dieses Auftrags mit verweigerter Berechtigung mit einer einzigen Zustimmung erneut versuchen
elevate-batch-none = Keine Pfade mit verweigerter Berechtigung vorhanden
elevate-batch-confirm = Eine Rechteerhöhung für { $count } Pfad(e) gewähren? ({ $skipped } weitere Fehler lassen sich dadurch nicht beheben.) Diese Pfade kopiert der Helfer:
elevate-batch-toast = Erhöhter Stapel — { $copied } kopiert, { $failed } fehlgeschlagen

# ===== Build 3 (FFM-M17..M24) =====

# FFM-M23
err-source-changed = Die Quelldatei wurde während des Lesens geändert
job-source-changed = Quelle während des Kopierens geändert
settings-source-stability-label = Wenn sich eine Quelldatei während des Kopierens ändert
settings-source-stability-description = Prüft Größe und Zeitstempel jeder Quelle nach dem Lesen erneut. Die Überprüfung allein kann dies nicht erkennen.
settings-source-stability-off = Nicht prüfen
settings-source-stability-warn = Warnen und Datei markieren
settings-source-stability-recopy = Datei erneut kopieren
settings-source-stability-fail = Datei als fehlgeschlagen werten

# FFM-M17
err-schedule-id-invalid = Ungültige Zeitplan-Kennung
err-schedule-label-invalid = Ungültiger Zeitplanname
err-schedule-verb-invalid = Ein Zeitplan kann nur kopieren oder verschieben
err-schedule-trigger-invalid = Ungültige Zeitplanzeit
err-schedule-too-many = Zu viele geplante Ausführungen
err-schedule-install-failed = Die Systemaufgabenplanung hat diesen Zeitplan abgelehnt
err-schedule-remove-failed = Die Systemaufgabenplanung konnte diesen Zeitplan nicht entfernen
err-schedule-no-program = Speicherort der Anwendung konnte nicht ermittelt werden
err-schedule-portable = Zeitpläne sind im portablen Modus nicht verfügbar
settings-schedules-title = Geplante Ausführungen
settings-schedules-empty = Noch keine geplanten Ausführungen.
settings-schedule-add = Zeitplan hinzufügen
settings-schedule-trigger-hourly = Stündlich
settings-schedule-trigger-daily = Täglich
settings-schedule-trigger-weekly = Wöchentlich
settings-schedule-next-run = Nächste Ausführung
settings-schedule-missed = Verpasste Ausführung schnellstmöglich nachholen
settings-schedule-missed-unsupported = Dieses System holt eine verpasste Ausführung beim Aufwachen immer nach.
settings-schedule-not-installed = In der Systemaufgabenplanung nicht vorhanden

# FFM-M18
err-affinity-too-many = Zu viele Laufwerks-Warteschlangengruppen
err-affinity-name-invalid = Ungültiger Gruppenname
err-affinity-name-duplicate = Eine andere Gruppe verwendet diesen Namen bereits
err-affinity-prefixes-invalid = Eine Gruppe benötigt mindestens einen Ordner
err-affinity-workers-invalid = Ungültige Anzahl an Arbeitsprozessen
settings-affinity-title = Laufwerks-Warteschlangen
settings-affinity-description = Legen Sie selbst fest, welche Ziele eine Übertragungswarteschlange teilen, wenn die Laufwerkserkennung falsch liegt.
settings-affinity-add = Gruppe hinzufügen
settings-affinity-workers = Arbeitsprozesse
settings-affinity-workers-auto = Automatisch

# FFM-M19
err-queue-unknown = Unbekannte Warteschlange
action-boost = Bevorzugen
action-clear-boost = Bevorzugung aufheben
action-move-to-queue = In Warteschlange verschieben

# FFM-M20
err-favorite-label-invalid = Ungültiger Favoritenname
err-favorite-kind-invalid = Ungültiger Favoritentyp
err-favorite-hotkey-invalid = Ungültiges Tastenkürzel
err-favorite-too-many = Zu viele Favoriten
settings-favorites-title = Favoriten
settings-favorites-empty = Noch keine Favoriten.
settings-favorites-add = Favorit hinzufügen
favorites-recent-title = Zuletzt verwendete Paare
favorites-kind-source = Quelle
favorites-kind-destination = Ziel
favorites-kind-pair = Paar

# FFM-M21
err-shell-portable = Die Shell-Integration ist im portablen Modus nicht verfügbar
settings-portable-title = Portabler Modus
settings-portable-active = Der portable Modus ist aktiv. Einstellungen, Verlauf und Journale werden in { $path } gespeichert.
settings-portable-keychain-warning = Cloud-Zugangsdaten liegen in einer verschlüsselten Datei auf dem Wechseldatenträger und werden mit einer selbst gewählten Passphrase entsperrt — sie werden nicht auf diesem Computer gespeichert. Ist die Passphrase vergessen, sind die Zugangsdaten nicht wiederherstellbar.

# FFM-M21 — portable credential store (age-encrypted file)
# MT
cloud-error-credentials-locked = Cloud-Zugangsdaten sind gesperrt. Entsperren Sie die Zugangsdatei auf diesem Laufwerk, um dieses Backend zu verwenden.
cloud-error-credentials-bad-passphrase = Mit dieser Passphrase lässt sich die Zugangsdatei nicht öffnen.
cloud-error-credentials-empty-passphrase = Geben Sie eine Passphrase ein.
cloud-error-credentials-not-portable = Diese Installation speichert Zugangsdaten im Systemschlüsselbund; es gibt nichts zu entsperren.
portable-credentials-title = Portable Cloud-Zugangsdaten
portable-credentials-unlock-body = Geben Sie die Passphrase ein, die die Zugangsdatei auf diesem Laufwerk schützt.
portable-credentials-create-body = Wählen Sie eine Passphrase zum Schutz der Cloud-Zugangsdaten auf diesem Laufwerk. Sie kann nicht wiederhergestellt werden.
portable-credentials-passphrase-label = Passphrase
portable-credentials-unlock-action = Entsperren
portable-credentials-lock-action = Sperren


# FFM-M24
err-autostart-portable = Der Start bei der Anmeldung ist im portablen Modus nicht verfügbar
err-autostart-failed = Die Einstellung für den Start bei der Anmeldung konnte nicht geändert werden
settings-autostart-label = Freally bei der Anmeldung starten
settings-autostart-description = Startet minimiert im Infobereich, damit Shell-Integration, Tastenkürzel, Überwachungen und Zeitpläne ab der Anmeldung aktiv sind.
settings-autostart-unavailable-portable = Im portablen Modus nicht verfügbar — ein Anmeldeeintrag würde auf dieses Wechsellaufwerk verweisen.
settings-autostart-unavailable-platform = Der Start bei der Anmeldung ist auf diesem System nicht verfügbar.

# ===== Build 3 panel labels =====

action-edit = Bearbeiten
action-remove = Entfernen
action-save = Speichern
action-browse = Durchsuchen…
settings-tab-schedules = Zeitpläne
settings-tab-queues = Laufwerks-Warteschlangen
settings-tab-favorites = Favoriten
settings-schedule-name = Name
settings-schedule-verb = Aktion
settings-schedule-verb-copy = Kopieren
settings-schedule-verb-move = Verschieben
settings-schedule-manifest = Dateiliste
settings-schedule-destination = Ziel
settings-schedule-when = Läuft
settings-schedule-weekday = Wochentag (0 = Sonntag)
settings-schedule-hour = Stunde
settings-schedule-minute = Minute
settings-affinity-name = Gruppenname
settings-affinity-paths = Ordner
settings-affinity-path-add = Ordner hinzufügen…
settings-favorites-name = Name
settings-favorites-kind = Typ
settings-favorites-path = Ordner
settings-favorites-destination = Ziel

# FFM-M22 — screen-reader queue announcement
a11y-queue-status = { $running } laufend, { $done } fertig, { $failed } fehlgeschlagen

err-favorite-id-invalid = Ungültige Favoritenkennung

# Previously hard-coded in the Svelte markup, so they stayed English
# in every locale. Product names (Freally File Manager, PeerJS) and
# the IAM / TRIM / QR / ID initialisms are intentionally untranslated.
remote-account-name = Kontoname
remote-service-account = Dienstkonto
remote-client-id = Client-ID
remote-secret = Geheimnis (Zugriffsschlüssel / Passwort / Token)
remote-job-name = Auftragsname
remote-instance-size = Instanzgröße
remote-iam-role = IAM-Rolle / -Identität
pair-always-connect = Immer mit der mobilen App verbinden
pair-broker-url = PeerJS-Broker-URL (leer = öffentlicher Standard)
pair-devices-heading = Gekoppelte Geräte
pair-onboarding-title = Hol dir die mobile Begleit-App von Freally File Manager
pair-onboarding-loading-qr = QR wird geladen…
sanitize-confirm-backup = Ich bestätige, dass ich eine Sicherung aller Daten habe, die ich behalten möchte
sanitize-model-mismatch = Der Modellname des Laufwerks stimmt nicht überein.
sanitize-trim-heading = TRIM des freien Speichers
details-avg-speed = Durchschnittsgeschw.
pair-onboarding-body = Verfolge die Kopier- und Verschiebeaufträge deines Desktops vom Handy aus über eine private WebRTC-Verbindung: pausieren, fortsetzen oder abbrechen, und frühere erneut ausführen. Scanne den QR-Code unten mit der Handykamera, öffne die Installations-URL im Browser und tippe auf „Zum Home-Bildschirm“ — kein App Store nötig.
pair-onboarding-have-app = App ist installiert, jetzt koppeln
pair-onboarding-later = Vielleicht später
pair-no-device-warning = Automatische Verbindung ist aktiv, aber es ist noch kein Telefon gekoppelt. Installiere die mobile PWA von Freally File Manager auf deinem Telefon (scanne den QR-Code unten mit der Kamera) und klicke dann auf „Kopplung starten“, damit der Desktop weiß, wohin er sich verbinden soll.
pair-desktop-peer-id = Desktop-Peer-ID:
sanitize-probe = Fähigkeiten ermitteln
sanitize-run = Bereinigung ausführen
sanitize-run-trim = TRIM des freien Speichers ausführen

## The copy handler (2026-11-17)
settings-shell-integration = Shell-Integration
settings-register-copy-handler = Kopier-Handler registrieren
settings-register-copy-handler-hint = Ziehen und Ablegen mit der linken Maustaste sowie Kopieren und Einfügen im Explorer übernehmen.
settings-default-copy-handler = Freally File Manager als Standard-Kopier-Handler verwenden
settings-copy-handler-scroll-lock = Nur wenn die Rollen-Taste aus ist
copy-rivals-title = Ein anderer Kopier-Handler kommt zuerst: { $names }
copy-rivals-lead = Freally File Manager ist jetzt Ihr Standard-Kopier-Handler, aber dieser übernimmt die Kopien des Explorers vorher.
copy-rivals-remove = Entfernen, Freally File Manager kopiert
copy-rivals-remove-hint = { $names } bleibt installiert. Um ihn wieder zum Standard zu machen, schalten Sie seine eigene Option wieder ein. Der Explorer startet zum Abschluss neu.
copy-rivals-permission = Windows fragt zuerst nach der Berechtigung.
copy-rivals-keep = Nicht jetzt
copy-rivals-keep-hint = { $names } kann die Kopien des Explorers weiterhin zuerst übernehmen.
copy-rivals-working = Wird entfernt. Windows fragt eventuell nach der Berechtigung, dann startet der Explorer neu.
copy-rivals-done = Entfernt. Freally File Manager übernimmt jetzt die Kopien des Explorers.
copy-rivals-failed = Konnte nicht entfernt werden: { $error }
settings-win11-menu = Erstes Kontextmenü von Windows 11
settings-win11-menu-hint = Ohne dies stehen die Einträge von Freally unter „Weitere Optionen anzeigen“. Das Hinzufügen fragt einmal nach der Berechtigung.
settings-win11-menu-on = Im ersten Menü
settings-win11-menu-off = Unter „Weitere Optionen anzeigen“
settings-win11-menu-add = Hinzufügen
settings-win11-menu-remove = Entfernen
settings-win11-menu-failed = Das Menü von Windows 11 konnte nicht geändert werden: { $error }
settings-jobs-at-once = Aufträge gleichzeitig
settings-jobs-at-once-hint = Die übrigen warten in der Warteschlange und starten der Reihe nach. 0 startet alle sofort.

## The main window (2026-11-17)
history-status-succeeded = Fertig
history-status-failed = Fehlgeschlagen
history-status-cancelled = Abgebrochen
history-status-running = Läuft
history-remove = Aus dem Verlauf entfernen
window-jobs-count = Aufträge: { $count }
window-running = Läuft
window-jobs-in-line = Aufträge in der Warteschlange
window-stop = Stopp
window-unattended = Unbeaufsichtigt
window-unattended-hint = Während dieses Auftrags nichts fragen: Eine schon vorhandene oder fehlschlagende Datei wird übersprungen
window-verify-when-done-hint = Wenn dieser Auftrag endet, jede kopierte Datei mit ihrer Quelle vergleichen
window-speed-graph = Kopiergeschwindigkeit im Zeitverlauf
window-files-done = Kopiert
window-file-progress = Die Datei, die gerade kopiert wird
window-total-progress = Der ganze Auftrag
window-new-job = Neuer Auftrag
window-restarted = Neu gestartet
window-clear-history = Verlauf leeren…
window-clear-history-confirm = Alle Aufträge aus dem Verlauf entfernen? Die Dateien selbst bleiben.
window-tab-files = Dateiliste
window-tab-target = Ziel
window-tab-options = Optionen
window-tab-status = Status
window-tab-log = Protokoll
window-job = Der Auftrag
window-source = Quelle
window-target = Ziel
window-no-files = Keine Dateien hinzugefügt
window-no-target = Kein Ziel
window-actions = Auftragsaktionen
window-copy = Kopieren…
window-move = Verschieben…
window-test = Testen
window-verify = Prüfen
window-tabs = Ansichten des Auftrags
window-target-browse = Durchsuchen…
window-target-placeholder = Ordner eingeben oder einfügen
window-free = { $size } frei
window-target-star = Als Favorit merken
window-target-favorites = Favoriten & zuletzt
window-target-none = Favoriten und zuletzt genutzte Ziele erscheinen hier.
window-target-open = Im Dateimanager geöffnet
window-target-open-none = Kein Ordnerfenster geöffnet.
window-target-drives = Laufwerke
window-drive-free = { $free } / { $total } frei
window-drive-used = Belegter Platz
window-options-along = Mitkopieren
window-options-data = Daten
window-options-times = Zeitstempel
window-options-attributes = Attribute und Berechtigungen
window-options-sparse = Dünne Dateien bleiben dünn
window-options-motw = Heruntergeladen-Markierung
window-options-forks = Ressourcen-Forks
window-options-security = Sicherheit
window-options-acl = Zugriffslisten (ACL)
window-options-owner = Sicherheitsmetadaten
window-options-selinux = SELinux-Kennzeichnungen
window-options-transfer = Übertragung
window-options-exists = Wenn eine Datei existiert
window-options-exists-ask = Mich fragen
window-options-exists-skip = Überspringen
window-options-exists-overwrite = Überschreiben
window-options-exists-newer = Überschreiben, wenn älter
window-options-exists-both = Beide behalten
window-options-exists-identical = Gleiche überspringen, sonst fragen
window-options-hash = Prüfen mit
window-options-hash-off = Keine Prüfung
window-options-buffer = Puffer
window-options-threads = Threads
window-options-auto = Automatisch
window-options-locked = Gesperrte Dateien
window-options-locked-retry = Erneut versuchen
window-options-locked-snapshot = Aus einer Schattenkopie kopieren
window-options-flush = Vor dem Abschluss auf die Platte schreiben
window-options-hint = Gilt für den nächsten Auftrag, den Sie hier starten. „Als Standard speichern“ macht es für jeden Auftrag.
window-options-save-default = Als Standard speichern
window-options-reset-default = Auf Standard zurücksetzen
window-options-saved = Als Standard für jeden Auftrag gespeichert.
window-files-all = Alle
window-files-copied = Kopiert
window-files-skipped = Übersprungen
window-files-failed = Fehlgeschlagen
window-files-filter = Zeigen
window-files-none = Keine Dateien anzuzeigen.
window-files-more = Die ersten { $shown } werden gezeigt.
window-status-state = Status
window-status-started = Gestartet
window-status-elapsed = Dauer
window-status-files = Dateien
window-status-bytes = Größe
window-status-speed = Tempo
window-status-left = Restzeit
window-status-error = Letzter Fehler
window-status-finished = Beendet
window-status-failed = Fehlgeschlagene Dateien
window-status-hash = Geprüft mit
window-status-running = Laufende Aufträge
window-status-errors = Fehler
window-log-none = Nichts ist schiefgegangen.
window-history-column = Verlaufsspalte
window-compact = Kompakte Ansicht
window-compact-idle = Es wird nichts kopiert
window-compact-in-flight = Dateien in Arbeit
window-compact-none = Keine Datei in Arbeit
window-compact-expand = Erweitern
paste-chooser-system-mac = Finder
paste-chooser-system-mac-hint = Die eigene Kopie des Finders
paste-chooser-system-linux = Ihr Dateimanager
paste-chooser-system-linux-hint = Die eigene Kopie des Dateimanagers

# Asked before an action that cannot be undone (S-68)
snapshot-forget-confirm = Diesen Snapshot vergessen? Er kann danach nicht mehr wiederhergestellt werden.
repo-prune-confirm = Die neuesten { $n } Snapshot(s) behalten und den Rest vergessen? Angeheftete Snapshots bleiben erhalten.
repo-key-remove-confirm = Den Zugangsschlüssel „{ $name }“ widerrufen? Er kann dieses Repository danach nicht mehr öffnen.
remote-remove-confirm = Das Backend „{ $name }“ und seine gespeicherten Zugangsdaten entfernen? Die dort gespeicherten Dateien bleiben unberührt.
backup-source-remove-confirm = Diese Sicherungsquelle entfernen? Die bereits erstellten Snapshots bleiben im Repository.
schedule-remove-confirm = Diesen Zeitplan entfernen? Er wird auch aus der Aufgabenplanung des Systems entfernt.
settings-profile-delete-confirm = Das Profil „{ $name }“ löschen?
resume-discard-one-confirm = Diese Übertragung nicht fortsetzen? Ihr Fortschritt wird verworfen, und sie lässt sich später nicht mehr fortsetzen.
resume-discard-all-confirm = Alle unterbrochenen Übertragungen verwerfen? Keine davon lässt sich später fortsetzen.

# Settings ▸ Accessibility (2026-12-05)
settings-tab-accessibility = Barrierefreiheit
settings-accessibility-hint = Farben mit Bedeutung werden für den gewählten Modus neu eingefärbt; jede Bedeutung hat zusätzlich ein Wort oder ein Zeichen.
settings-color-vision = Farbsehen
settings-color-vision-none = Standard
settings-color-vision-red-green = Rot-Grün
settings-color-vision-blue-yellow = Blau-Gelb
settings-color-vision-mono = Monochrom
settings-contrast = Kontrast
settings-contrast-system = Wie das System
settings-contrast-normal = Normal
settings-contrast-high = Hoch
settings-motion = Bewegung
settings-motion-system = Wie das System
settings-motion-on = Reduziert
settings-motion-off = Voll
settings-text-size = Textgröße

# Roadmap 17.5aj — the copy chain: each copy from Explorer its own small panel.
chain-panel = Eine Kopie in der Kopierkette
chain-waiting = Wartet, bis dieses Laufwerk frei ist
chain-copying = Kopiert
chain-moving = Verschiebt
chain-copying-verifying = Kopiert { $copied } % · Prüft { $verified } %
chain-paused = Angehalten
chain-done = Fertig
chain-done-problems = Fertig, mit Problemen zum Ansehen
chain-failed = Fehlgeschlagen: { $reason }
chain-cancelled = Abgebrochen
chain-files = { $done } von { $total } Dateien
chain-progress = Fortschritt
chain-move = Kette verschieben (ziehen oder Pfeiltasten)
chain-expand = Im großen Fenster zeigen
chain-close = Schließen
chain-cancel = Kopie abbrechen
chain-show-problems = Zeigen, was schiefging
chain-in-window = Diese Kopie aus der Kopierkette wird hier gezeigt.
chain-restore = Zurück in die Kette

# The owner's choices, 2026-12-05: S3, R2, B2 and Google Cloud Storage held (docs/legal-review.md).
remote-kind-held = Nicht verfügbar: Dieser Dienst signiert seine Anfragen mit einem patentierten Verfahren

# A copy a crash cut short (the owner's choice, 2026-12-05: its re-run finishes it).
status-interrupted = Unterbrochen
history-status-interrupted = Unterbrochen: erneut ausführen, um es abzuschließen
