app-name = Freally File Manager v1.1.0
window-title = Freally File Manager v1.1.0
shred-ssd-advisory = Attention : cette cible se trouve sur un SSD. Les réécritures multipasses ne nettoient pas la mémoire flash de façon fiable, car le nivellement d'usure et le surprovisionnement déplacent les données hors de l'adresse de bloc logique. Pour les supports SSD, préférez ATA SECURE ERASE, NVMe Format avec Secure Erase ou le chiffrement intégral du disque avec destruction de la clé.

# Global aggregate states (header pill)
state-idle = Inactif
state-copying = Copie en cours
state-verifying = Vérification
job-copying-percent = Copie { $percent }
job-verifying-percent = Vérification { $percent }
job-items-from = { $count } éléments de { $folder }
state-paused = En pause
state-error = Erreur

# Per-job states (row badge)
state-pending = En file d'attente
state-running = En cours
state-cancelled = Annulé
state-succeeded = Terminé
state-failed = Échec

# Actions
action-pause = Pause
action-resume = Reprendre
action-cancel = Annuler
action-pause-all = Mettre en pause toutes les tâches
action-resume-all = Reprendre toutes les tâches
action-cancel-all = Annuler toutes les tâches
action-close = Fermer
action-reveal = Afficher dans le dossier
action-add-files = Ajouter des fichiers
action-add-folders = Ajouter des dossiers

# Phase 13d — activity feed
activity-title = Activité
activity-follow = Défilement automatique
activity-show-label = Afficher
activity-show-all = Tous les éléments
activity-follow-hint = Garder en vue le fichier en cours de copie
activity-clear = Effacer la liste d'activité
activity-empty = Aucune activité de fichier pour l'instant.
activity-after-done = Une fois terminé :
activity-keep-open = Garder l'application ouverte
activity-close-app = Fermer l'application
activity-shutdown = Éteindre le PC
activity-logoff = Se déconnecter
activity-sleep = Mettre en veille

# Phase 14 — preflight free-space dialog
preflight-block-title = Espace insuffisant sur la destination
preflight-warn-title = Espace faible sur la destination
preflight-unknown-title = Impossible de déterminer l'espace libre
preflight-unknown-body = La source est trop volumineuse pour être mesurée rapidement, ou le volume de destination n'a pas répondu. Vous pouvez continuer ; la protection d'espace du moteur arrêtera proprement la copie en cas de manque de place.
preflight-required = Requis
preflight-free = Libre
preflight-reserve = Réserve
preflight-shortfall = Déficit
preflight-continue = Continuer quand même
preflight-pick-subset = Choisir les éléments à copier…
collision-modal-overwrite-older = Remplacer uniquement les plus anciens

# Phase 14e — subset picker
subset-title = Choisir les sources à copier
subset-subtitle = La sélection complète ne tient pas sur la destination. Cochez les éléments à copier ; les autres seront ignorés.
subset-loading = Mesure des tailles…
subset-too-large = trop volumineux à mesurer
subset-budget = Disponible
subset-remaining = Restant
subset-confirm = Copier la sélection
history-rerun-hint = Relancer cette copie — réanalyse chaque fichier de l'arborescence source
history-clear-all = Tout effacer
history-clear-all-confirm = Cliquez à nouveau pour confirmer
history-clear-all-hint = Supprime toutes les lignes de l'historique. Nécessite un second clic pour confirmer.
toast-history-cleared = Historique effacé ({ $count } lignes supprimées)

# Phase 15 — source-list ordering in the drop staging dialog
drop-dialog-sort-label = Ordre :
sort-custom = Personnalisé
sort-name-asc = Nom A → Z (fichiers d'abord)
sort-name-desc = Nom Z → A (fichiers d'abord)
sort-size-asc = Taille croissante (fichiers d'abord)
sort-size-desc = Taille décroissante (fichiers d'abord)
sort-reorder = Réorganiser
sort-move-top = Placer en haut
sort-move-up = Monter
sort-move-down = Descendre
sort-move-bottom = Placer en bas

# Phase 16 — sort preset names for the Activity list (shorter
# wording than the DropStagingDialog variants; the Activity list
# is files-only so the "(files first)" suffix isn't relevant).
sort-name-asc-simple = Nom A → Z
sort-name-desc-simple = Nom Z → A
sort-size-asc-simple = Taille croissante
sort-size-desc-simple = Taille décroissante
activity-sort-locked = Le tri est désactivé pendant une copie. Mettez en pause ou attendez la fin, puis modifiez l'ordre.

# Phase 17 — collision-policy picker in the DropStagingDialog
drop-dialog-collision-label = Si un fichier existe déjà :
collision-policy-keep-both = Conserver les deux (renommer la nouvelle copie en _2, _3, …)
collision-policy-skip = Ignorer la nouvelle copie
collision-policy-overwrite = Remplacer le fichier existant
collision-policy-overwrite-if-newer = Remplacer uniquement si plus récent
collision-policy-prompt = Demander à chaque fois

# Phase 18 — progress labels on the DropStagingDialog Start button
drop-dialog-busy-checking = Vérification de l'espace libre…
drop-dialog-busy-enumerating = Comptage des fichiers…
drop-dialog-busy-starting = Démarrage de la copie…
toast-enumeration-deferred = L'arborescence source est volumineuse — la liste des fichiers est ignorée au départ ; les lignes apparaîtront à mesure que le moteur les traite.

# Context menu (per-row right-click)
menu-pause = Pause
menu-resume = Reprendre
menu-cancel = Annuler
menu-remove = Retirer de la file
menu-reveal-source = Afficher la source dans le dossier
menu-reveal-destination = Afficher la destination dans le dossier

# Header / toolbar
header-eta-label = Temps restant estimé
header-toolbar-label = Commandes globales

# Footer
footer-queued = tâches actives
footer-total-bytes = en transit
footer-errors = erreurs
footer-history = Historique

# Empty state
empty-title = Déposez des fichiers ou des dossiers à copier
empty-hint = Faites glisser des éléments sur la fenêtre. Nous demanderons une destination, puis créerons une tâche par source.
empty-region-label = Liste des tâches

# Details drawer
details-drawer-label = Détails de la tâche
details-source = Source
details-destination = Destination
details-state = État
details-bytes = Octets
details-files = Fichiers
details-speed = Vitesse
details-eta = Temps restant
details-error = Erreur

# Drop dialog
drop-dialog-title = Transférer les éléments déposés
drop-dialog-subtitle = { $count } élément(s) prêt(s) à transférer. Choisissez un dossier de destination pour commencer.
drop-dialog-mode = Opération
drop-dialog-copy = Copier
drop-dialog-move = Déplacer
drop-dialog-pick-destination = Choisir une destination
drop-dialog-change-destination = Changer de destination
drop-dialog-start-copy = Démarrer la copie
drop-dialog-start-move = Démarrer le déplacement

# ETA placeholders
eta-calculating = calcul en cours…
eta-unknown = inconnu

# Toast messages
toast-job-done = Transfert terminé
toast-copy-queued = Copie mise en file
toast-move-queued = Déplacement mis en file
toast-error-resolved = Erreur résolue
toast-collision-resolved = Conflit résolu
toast-elevated-unavailable = La nouvelle tentative avec élévation arrive en Phase 17 — pas encore disponible
toast-clipboard-files-detected = Fichiers dans le presse-papiers — appuyez sur votre raccourci coller pour copier via Freally File Manager
toast-clipboard-no-files = Le presse-papiers ne contient aucun fichier à coller
toast-error-log-exported = Journal des erreurs exporté

# Error modal (Phase 8)
error-modal-title = Un transfert a échoué
error-modal-retry = Réessayer
error-modal-retry-elevated = Réessayer avec des autorisations élevées
error-modal-skip = Ignorer
error-modal-skip-all-kind = Ignorer toutes les erreurs de ce type
error-modal-abort = Tout abandonner
error-modal-path-label = Chemin
error-modal-code-label = Code
error-drawer-pending-count = D'autres erreurs en attente
error-drawer-toggle = Réduire ou développer

# Error-kind labels (Phase 8). Source of truth — engine maps each
# `CopyErrorKind` to one of these keys via `localized_key()`.
err-not-found = Fichier introuvable
err-permission-denied = Autorisation refusée
err-disk-full = Le disque de destination est plein
err-interrupted = Opération interrompue
err-verify-failed = La vérification après copie a échoué
err-path-escape = Chemin rejeté — contient des segments de dossier parent (..) ou des octets illégaux
err-path-too-long = Chemin trop long pour Windows (plus de 259 caractères)
err-path-invalid-encoding = Chemin rejeté — la chaîne contient des caractères UTF-8 / de remplacement invalides
err-helper-invalid-json = L'assistant privilégié a reçu un JSON malformé ; requête ignorée
err-helper-grant-out-of-band = GrantCapabilities doit être traité par la boucle d'exécution de l'assistant, pas par le gestionnaire sans état
err-helper-root-proof = L'assistant privilégié n'a pas pu prouver qu'il s'exécute en tant que root ; il n'a donc pas été utilisé
err-randomness-unavailable = Le générateur de nombres aléatoires du système a échoué ; impossible de créer un identifiant de session
err-sparseness-mismatch = La disposition creuse n'a pas pu être préservée sur la destination
err-io-other = Erreur d'E/S inconnue

# Collision modal (Phase 8)
collision-modal-title = Le fichier existe déjà
collision-modal-overwrite = Remplacer
collision-modal-overwrite-if-newer = Remplacer si plus récent
collision-modal-skip = Ignorer
collision-modal-keep-both = Conserver les deux
collision-modal-rename = Renommer…
collision-modal-apply-to-all = Appliquer à tout
collision-modal-source = Source
collision-modal-destination = Destination
collision-modal-size = Taille
collision-modal-modified = Modifié
collision-modal-hash-check = Hachage rapide (SHA-256)
collision-modal-hash-computing = Calcul en cours…
collision-modal-hash-identical = Identiques
collision-modal-hash-different = Différents
collision-modal-rename-placeholder = Nouveau nom de fichier
collision-modal-confirm-rename = Renommer

# Error log drawer (Phase 8)
error-log-title = Journal des erreurs
error-log-empty = Aucune erreur enregistrée
error-log-export-csv = Exporter en CSV
error-log-export-txt = Exporter en texte
error-log-clear = Effacer le journal
error-log-col-time = Heure
error-log-col-job = Tâche
error-log-col-path = Chemin
error-log-col-code = Code
error-log-col-message = Message
error-log-col-resolution = Résolution

# History drawer (Phase 9)
history-title = Historique
history-empty = Aucune tâche enregistrée pour l'instant
history-unavailable = L'historique des copies n'est pas disponible. L'application n'a pas pu ouvrir la base SQLite au démarrage.
history-filter-any = tous
history-filter-kind = Type
history-filter-status = Statut
history-filter-text = Rechercher
history-refresh = Actualiser
history-export-csv = Exporter en CSV
history-purge-30 = Purger > 30 jours
history-rerun = Relancer
history-detail-open = Détails
history-detail-title = Détails de la tâche
history-detail-empty = Aucun élément enregistré
history-col-date = Date
history-col-kind = Type
history-col-src = Source
history-col-dst = Destination
history-col-files = Fichiers
history-col-size = Taille
history-col-status = Statut
history-col-duration = Durée
history-col-error = Erreur
toast-history-exported = Historique exporté
toast-history-rerun-queued = Relance mise en file

# Totals drawer (Phase 10)
footer-totals = Totaux
totals-title = Totaux
totals-loading = Chargement des totaux…
totals-card-bytes = Total d'octets copiés
totals-card-files = Fichiers
totals-card-jobs = Tâches
totals-card-avg-rate = Débit moyen
totals-errors = erreurs
totals-spark-title = 30 derniers jours
# MT
totals-window-bytes = Copié
totals-window-busiest = Jour le plus chargé
totals-kinds-title = Par type
totals-saved-title = Temps gagné (estimé)
totals-saved-note = Estimé par rapport à une copie de référence par le gestionnaire de fichiers pour la même charge.
totals-reset = Réinitialiser les statistiques
totals-reset-confirm = Cette action supprime toutes les tâches et tous les éléments enregistrés. Continuer ?
totals-reset-confirm-yes = Oui, réinitialiser
toast-totals-reset = Statistiques réinitialisées

# Phase 11a — i18n core: surface remaining user-visible strings so
# every string on a main-window screen flows through Fluent.

# Header language switcher (temporary placement — folds into
# Settings → General in Phase 12).
header-language-label = Langue
header-language-title = Changer de langue

# Job-kind labels. History filter, Totals breakdown, and history
# rows all map wire-format `kind` strings to these labels.
kind-copy = Copie
kind-move = Déplacement
kind-delete = Suppression
kind-secure-delete = Suppression sécurisée
# MT
kind-verify = Vérifier

# History status labels. Distinct from `state-*` because the
# history wire format uses plain `running`/`succeeded`/... rather
# than the live `JobState` enum the queue exposes.
status-running = En cours
status-succeeded = Réussi
status-failed = Échec
status-cancelled = Annulé
# Per-item status (not job-level): `ok` / `skipped` are only
# reachable from the history detail view.
status-ok = OK
status-skipped = Ignoré

# History drawer: search field placeholder + purge toast.
history-search-placeholder = /chemin
toast-history-purged = { $count } tâches de plus de 30 jours purgées

# User-facing command-layer validation errors. The Rust side
# returns these keys when input is missing; the toast layer looks
# them up rather than showing the raw English.
err-source-required = Au moins un chemin source est requis.
err-destination-empty = Le chemin de destination est vide.
err-source-empty = Le chemin source est vide.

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
settings-title = Paramètres
settings-tab-general = Général
settings-tab-appearance = Apparence
settings-section-language = Langue
settings-phase-12-hint = D'autres paramètres (thème, valeurs par défaut de transfert, algorithme de vérification, profils) arrivent en Phase 12.

# Phase 12 — full Settings window keys. Grouped by tab so the
# human-review pass can pick one section at a time. Every field
# label and every option label that the user will actually read
# has its own key; dynamic wire values (enum discriminants like
# "auto" / "prefer") stay untranslated on the wire.

settings-loading = Chargement des paramètres…
settings-tab-transfer = Transfert
settings-tab-filters = Filtres
settings-tab-shell = Shell
settings-tab-advanced = Avancé
settings-tab-updater = Mises à jour
settings-tab-profiles = Profils

# Opt-in anonymous bug reporting (Havoc standard)
# MT
settings-tab-bugreport = Signaler un bug

# Phase 51 — end-to-end encrypted collaboration
# MT
settings-tab-collab = Collaboration
collab-intro = Les fichiers partagés sont chiffrés pour que seules les personnes listées ici puissent les ouvrir. Chacune garde sa propre clé ; il n’y a pas de mot de passe commun.
collab-forward-only = Retirer quelqu’un change qui pourra ouvrir les fichiers chiffrés ensuite. Cela ne reprend pas ceux qu’il pouvait déjà lire.
collab-members = Personnes
collab-none = Personne n’a encore été ajouté.
collab-label = Nom
collab-recipient = Sa clé publique
collab-add = Ajouter
collab-remove = Retirer
collab-remove-confirm = Retirer { $name } ? La personne garde les fichiers qu’elle pouvait déjà ouvrir ; ceux scellés désormais l’excluent.
collab-generate = Générer une clé pour quelqu’un
collab-identity-once = Copiez-la maintenant — affichée une seule fois, c’est le seul moyen d’ouvrir les fichiers partagés :
collab-files-heading = Fichiers de l’équipe
collab-files-hint = Scellez un fichier pour que chaque membre puisse l’ouvrir, ou ouvrez-en un scellé pour vous avec le secret qu’on vous a donné.
collab-encrypt-file = Chiffrer un fichier pour l’équipe…
collab-your-secret = Votre secret d’identité
collab-decrypt-file = Déchiffrer un fichier…
toast-collab-encrypted = Fichier chiffré pour l’équipe
toast-collab-decrypted = Fichier déchiffré
collab-sas-label = Code de vérification
collab-sas-hint = Lisez ce code à voix haute. S’ils correspondent, vous détenez chacun la vraie clé de l’autre.

# Phase 53 — optional decoded video frames (user-supplied ffmpeg)
# MT
merge-heading = Aperçus vidéo
merge-compare-title = Comparer les deux versions
merge-compare-open = Comparer
merge-compare-reading = Lecture des deux versions…
merge-compare-none = Pas d’aperçu pour ce type de fichier.
merge-compare-existing = Déjà présent
merge-compare-incoming = Arrivant
merge-compare-file = Le fichier maintenant
merge-compare-kept = La copie gardée à côté
merge-image-blend = Fondu
merge-image-changes = Changements
merge-image-stats = { $changed } des pixels ont changé ({ $width } × { $height }).
merge-psd-same = Aucun calque n’a changé.
merge-psd-added = Ajouté
merge-psd-removed = Retiré
merge-psd-repainted = Repeint
merge-psd-visibility-changed = Affiché ou masqué
merge-psd-undecodable = Comparaison impossible
merge-audio-wave = { $side } : sa forme d’onde, { $seconds }
merge-audio-same = Les échantillons sont identiques.
merge-audio-differs = Ils diffèrent : { $delta } d’écart de durée, { $loudness } de volume moyen.
merge-video-reencode = Même durée et même taille, octets différents : sans doute réencodé.
merge-video-differs = Leurs durées diffèrent de { $delta }.
merge-video-ffmpeg-off = Activez les aperçus vidéo dans Paramètres → Collaboration pour voir leurs images.
merge-pdf-pages = Pages : { $delta }
merge-pdf-resized = Pages redimensionnées : { $pages }
merge-pdf-rotated = Pages pivotées : { $pages }
merge-ffmpeg-hint = Freally peut afficher des images d’une vidéo lors d’une comparaison. Cela nécessite ffmpeg, qui n’est pas fourni — installez-le et Freally l’utilisera. Tout le reste fonctionne sans.
merge-ffmpeg-enable = Utiliser ffmpeg pour les images vidéo
merge-ffmpeg-path = Chemin de ffmpeg (vide pour chercher dans PATH)
merge-ffmpeg-found = Trouvé
merge-ffmpeg-missing = ffmpeg est introuvable. La comparaison vidéo fonctionne toujours : elle affiche la durée, la taille et les pistes au lieu d’images.
merge-ffmpeg-disabled = Les images vidéo sont désactivées. Activez ffmpeg dans les Réglages pour comparer les images.

collab-revoked = Retirées
collab-no-roster = Il n'y a pas encore de liste de personnes. Ajoutez quelqu'un avant de partager des fichiers.
collab-admin-key-corrupt = La clé d'administrateur enregistrée n'a pas pu être lue. Elle est peut-être endommagée.

bugreport-intro = Les rapports sont anonymes et ne sont jamais envoyés automatiquement. Vous choisissez le contenu et cliquez sur Envoyer — nous n’hébergeons aucun serveur.
bugreport-picture-ready = Une image de cette fenêtre est dans votre presse-papiers. Une fois l'issue ou l'e-mail ouvert, appuyez sur Ctrl+V (Cmd+V sur un Mac) dans son texte pour l'ajouter.
bugreport-pending = Un rapport de plantage d’une exécution précédente est en attente.
bugreport-description-label = Que s’est-il passé ?
bugreport-include-crash = Inclure le rapport de plantage
bugreport-preview-label = Afficher exactement ce qui sera envoyé
bugreport-send-github = Ouvrir un ticket GitHub
bugreport-send-gmail = Ouvrir Gmail
bugreport-send-email = Ouvrir mon client de messagerie
bugreport-dismiss-crash = Supprimer le rapport de plantage
bugreport-simulate = Simuler un rapport de plantage


# General tab additions
settings-section-theme = Thème
# MT
settings-interface-sounds = Sons de l'interface
# MT
settings-interface-sounds-volume = Volume des sons de l'interface
settings-theme-auto = Auto
settings-theme-light = Clair
settings-theme-dark = Sombre
settings-start-with-os = Lancer au démarrage du système
settings-single-instance = Instance unique en cours d'exécution
settings-minimize-to-tray = Réduire dans la barre d'état à la fermeture
settings-error-display-mode = Style d'invite d'erreur
settings-error-display-modal = Modale (bloque l'application)
settings-error-display-drawer = Panneau (non bloquant)
settings-error-display-mode-hint = La modale arrête la file jusqu'à votre décision. Le panneau garde la file active et vous permet de trier les erreurs dans le coin.
settings-paste-shortcut = Coller des fichiers via un raccourci global
settings-paste-shortcut-combo = Combinaison de touches
settings-paste-shortcut-hint = Appuyez sur cette combinaison n'importe où sur votre système pour coller des fichiers copiés depuis Explorer / Finder / Files via Freally File Manager. CmdOrCtrl correspond à Cmd sur macOS, Ctrl sur Windows / Linux.
settings-clipboard-watcher = Surveiller le presse-papiers pour les fichiers copiés
settings-clipboard-watcher-hint = Affiche une notification lorsque des URL de fichiers apparaissent dans le presse-papiers, suggérant de les coller via Freally File Manager. Interrogation toutes les 500 ms lorsque l'option est activée.

# Transfer tab
settings-buffer-size = Taille de la mémoire tampon
settings-verify = Vérifier après la copie
settings-verify-off = Désactivé
settings-concurrency = Simultanéité
settings-concurrency-auto = Auto
settings-reflink = Reflink / chemins rapides
settings-reflink-prefer = Préférer
settings-reflink-avoid = Éviter le reflink
settings-reflink-disabled = Toujours utiliser le moteur asynchrone
settings-fsync-on-close = Synchroniser sur le disque à la fermeture (plus lent, plus sûr)
settings-preserve-timestamps = Préserver les horodatages
settings-preserve-permissions = Préserver les autorisations
settings-preserve-acls = Préserver les ACL
settings-preserve-sparseness = Préserver les fichiers creux
settings-preserve-sparseness-hint = Copie uniquement les extents alloués des fichiers creux (disques de VM, fichiers de base de données) afin que la destination conserve la même taille sur disque que la source.
settings-force-parallel-chunks = Copie parallèle multi-blocs (RAID / matrices uniquement)
settings-force-parallel-chunks-hint = Divise chaque copie volumineuse en blocs simultanés. N'aide que pour les destinations en bandes/RAID/réseau ; RALENTIT un SSD/NVMe unique (-25 % à -76 %). Laissez désactivé sauf si la destination est une matrice multidisque.

# Shell tab
settings-context-menu = Activer les entrées du menu contextuel du shell
settings-intercept-copy = Intercepter le gestionnaire de copie par défaut (Windows)
settings-intercept-copy-hint = Lorsque cette option est activée, Ctrl+C / Ctrl+V d'Explorer passe par Freally File Manager. L'enregistrement arrive en Phase 14.
settings-notify-completion = Notifier à la fin d'une tâche
notice-job-done-title = Transfert terminé
notice-job-done-body = { $name } : { $files } fichier(s), { $size }
notice-job-failed-title = Échec du transfert
notice-job-failed-body = { $name } : { $error }


# Advanced tab
settings-log-level = Niveau de journalisation
settings-applies-next-start = Prend effet au prochain démarrage de l’application.
settings-log-off = Désactivé
settings-telemetry = Télémétrie
settings-telemetry-never = Jamais — aucune transmission, quel que soit le niveau de journalisation
settings-error-policy = Politique d'erreur par défaut
settings-error-policy-ask = Demander
settings-error-policy-skip = Ignorer
settings-error-policy-retry = Réessayer avec temporisation
settings-error-policy-abort = Abandonner au premier échec
settings-history-retention = Conservation de l'historique (jours)
settings-history-retention-hint = 0 = conserver indéfiniment. Toute autre valeur purge automatiquement les tâches plus anciennes au démarrage.
settings-database-path = Chemin de la base de données
settings-database-path-default = (par défaut — dossier de données du système)
settings-reset-all = Rétablir les valeurs par défaut
settings-ok = OK
settings-apply = Appliquer
settings-restore-defaults = Rétablir les valeurs par défaut
settings-unsaved-changes = modifications non enregistrées
settings-reset-confirm = Rétablir toutes les préférences à leur valeur par défaut ? Les profils ne sont pas affectés.

# Profiles tab
settings-profiles-hint = Enregistrez les paramètres actuels sous un nom ; chargez-les plus tard pour revenir en arrière sans toucher à chaque réglage.
settings-profile-name-placeholder = Nom du profil
settings-profile-save = Enregistrer
settings-profile-import = Importer…
settings-profile-load = Charger
settings-profile-export = Exporter…
settings-profile-delete = Supprimer
settings-profile-empty = Aucun profil enregistré pour l'instant.
settings-profile-import-prompt = Nom du profil importé :

# Toasts driven by Phase 12 profile actions
toast-settings-reset = Paramètres réinitialisés
toast-profile-saved = Profil enregistré
toast-profile-loaded = Profil chargé
toast-profile-exported = Profil exporté
toast-profile-imported = Profil importé

# Phase 14a — enumeration-time filters
settings-filters-hint = Ignore des fichiers au moment de l'énumération pour que le moteur ne les ouvre même pas. Les inclusions s'appliquent uniquement aux fichiers ; les exclusions élaguent aussi les dossiers correspondants.
settings-filters-enabled = Activer les filtres pour les copies d'arborescence
settings-filters-include-globs = Motifs d'inclusion
settings-filters-include-globs-placeholder = **/*.txt
settings-filters-include-globs-hint = Un motif par ligne. Lorsqu'il n'est pas vide, un fichier doit correspondre à au moins une inclusion pour être conservé. Les dossiers sont toujours parcourus.
settings-filters-exclude-globs = Motifs d'exclusion
settings-filters-exclude-globs-placeholder = **/node_modules
settings-filters-exclude-globs-hint = Un motif par ligne. Pour les dossiers, une correspondance élague tout le sous-arbre ; les fichiers correspondants sont ignorés.
settings-filters-size-range = Plage de taille de fichier
settings-filters-min-size-bytes = Taille minimale (octets, vide = aucun minimum)
settings-filters-max-size-bytes = Taille maximale (octets, vide = aucun maximum)
settings-filters-date-range = Plage de date de modification
settings-filters-min-mtime = Modifié le ou après
settings-filters-max-mtime = Modifié le ou avant
settings-filters-attributes = Bits d'attribut
settings-filters-skip-hidden = Ignorer les fichiers / dossiers cachés
settings-filters-skip-system = Ignorer les fichiers système (Windows uniquement)
settings-filters-skip-readonly = Ignorer les fichiers en lecture seule

# Phase 15 — auto-update
settings-updater-hint = Freally File Manager recherche des mises à jour signées au plus une fois par jour. Les mises à jour s'installent au prochain arrêt de l'application.
settings-updater-auto-check = Rechercher les mises à jour au lancement
settings-updater-channel = Canal de publication
settings-updater-channel-stable = Stable
settings-updater-channel-beta = Bêta (préversion)
settings-updater-last-check = Dernière vérification
settings-updater-last-never = Jamais
settings-updater-check-now = Rechercher les mises à jour maintenant
settings-updater-checking = Vérification…
settings-updater-available = Mise à jour disponible
settings-updater-up-to-date = Vous utilisez la dernière version.
settings-updater-dismiss = Ignorer cette version
settings-updater-dismissed = Ignorée
toast-update-available = Une version plus récente est disponible
toast-update-up-to-date = Vous utilisez déjà la dernière version

# Phase 19a — disk-backed file enumeration (a scan database on disk)
scan-progress-title = Analyse…
scan-progress-stats = { $files } fichiers · { $bytes } jusqu'à présent
scan-pause-button = Mettre en pause l'analyse
scan-resume-button = Reprendre l'analyse
scan-cancel-button = Annuler l'analyse
scan-cancel-confirm = Annuler l'analyse et abandonner la progression ?
scan-db-header = Base de données d'analyse
scan-db-hint = Base de données d'analyse sur disque pour les tâches de plusieurs millions de fichiers.
advanced-scan-hash-during = Calculer les sommes de contrôle pendant l'analyse
advanced-scan-db-path = Emplacement de la base de données d'analyse
advanced-scan-retention-days = Supprimer automatiquement les analyses terminées après (jours)
advanced-scan-max-keep = Nombre maximal de bases de données d'analyse à conserver

# Phase 19b — filesystem-snapshot source for locked files.
# A destination too long for Windows, and Windows' own long paths (2026-11-21).
settings-long-paths = Chemins trop longs pour Windows
settings-long-paths-keep = Les garder longs
settings-long-paths-shorten = Raccourcir le nom du fichier pour qu’il tienne
settings-long-paths-skip = Ignorer le fichier et dire pourquoi
settings-long-paths-hint = Plus de 259 caractères. Freally copie un chemin de n’importe quelle longueur ; les programmes qui ne lisent pas les chemins longs (dont l’Explorateur, sauf si les chemins longs de Windows sont activés) ne peuvent pas l’ouvrir. Le raccourcissement garde le début du nom et son extension.
settings-windows-long-paths = Chemins longs de Windows
settings-windows-long-paths-on = Activés
settings-windows-long-paths-off = Désactivés
settings-windows-long-paths-turn-on = Activer…
settings-windows-long-paths-hint = Un seul réglage pour tout l’ordinateur : activé, les programmes qui lisent les chemins longs peuvent les ouvrir. Windows demande votre autorisation une fois.
settings-windows-long-paths-failed = Les chemins longs de Windows n’ont pas été activés : { $error }
settings-on-locked = Lorsqu'un fichier est verrouillé
settings-on-locked-ask = Demander la première fois
settings-on-locked-retry = Réessayer brièvement, puis signaler l'erreur
settings-on-locked-skip = Ignorer le fichier verrouillé
settings-on-locked-snapshot = Utiliser un instantané du système de fichiers
settings-on-locked-hint = Élimine les erreurs « fichier utilisé par un autre processus ». Freally File Manager crée un instantané du volume source (VSS sous Windows, ZFS/Btrfs sous Linux, APFS sous macOS) et lit à partir de la copie de l'instantané.
settings-conflict-profiles-heading = Profils de conflit
settings-conflict-profiles-hint = Un profil enregistré depuis la fenêtre de conflit règle les conflits selon ses règles. Celui choisi ici s’applique à chaque nouvelle tâche.
settings-conflict-profiles-none = Aucun : demander à chaque conflit
settings-conflict-profiles-empty = Aucun profil enregistré. Enregistrez-en un depuis la fenêtre de conflit.
settings-conflict-profiles-delete = Supprimer le profil { $name }
settings-conflict-profiles-delete-confirm = Supprimer le profil de conflit « { $name } » ?
snapshot-prompt-title = Ce fichier est utilisé par un autre processus
snapshot-prompt-body = Un autre programme a ouvert { $path } en écriture exclusive. Choisissez comment Freally File Manager doit traiter ce fichier et les fichiers similaires sur le même volume.
snapshot-source-active = 📷 Lecture depuis l'instantané { $kind } de { $volume }
snapshot-create-failed = Impossible de créer un instantané du volume source
snapshot-vss-needs-elevation = La lecture depuis un instantané VSS nécessite des droits d'administrateur. Freally File Manager vous demandera l'autorisation.
snapshot-cleanup-failed = L'assistant d'instantané a signalé un échec de nettoyage — une copie shadow résiduelle peut subsister sur le volume.

# Phase 20 — durable resume journal.
resume-prompt-title = Reprendre les transferts précédents ?
resume-prompt-body = Freally File Manager a détecté { $count } transfert(s) inachevé(s) d'une session précédente. Choisissez quoi faire de chacun.
resume-prompt-resume = Reprendre
resume-prompt-resume-all = Tout reprendre
resume-discard-one = Ne pas reprendre
resume-discard-all = Tout abandonner
resume-aborted-hash-mismatch = Les { $offset } premiers octets de la destination ne correspondent pas à la source — redémarrage depuis le début.
settings-auto-resume = Reprendre automatiquement les tâches interrompues sans demander
settings-auto-resume-hint = Ignore l'invite de reprise au démarrage et remet silencieusement en file chaque tâche inachevée. Désactivé par défaut.

# Phase 21 — bandwidth shaping (GCRA token bucket + schedule + auto-throttle).
settings-tab-network = Réseau
settings-network-hint = Limitez votre débit de transfert pour garder le reste du réseau utilisable. Appliquez-le globalement, suivez un programme quotidien ou réagissez automatiquement aux connexions Wi-Fi à consommation limitée / batterie / cellulaires.
settings-network-mode = Limite de bande passante
settings-network-mode-off = Désactivé (aucune limite)
settings-network-mode-fixed = Valeur fixe
settings-network-mode-schedule = Utiliser un programme
settings-network-cap-mbps = Plafond (Mo/s)
settings-network-schedule = Programme (format rclone)
settings-network-schedule-hint = Limites HH:MM,débit séparées par des espaces, plus des règles de jour facultatives Mon-Fri,débit. Débits : 512k, 10M, 2G, off, unlimited. Exemple : 08:00,512k 18:00,10M Sat-Sun,unlimited.
settings-network-schedule-valid = { $count } règle(s) lue(s).
settings-network-schedule-invalid = Pas encore un planning : { $error }
settings-network-auto-header = Limitation automatique
settings-network-auto-metered = Sur Wi-Fi à consommation limitée
settings-network-auto-battery = Sur batterie
settings-network-auto-cellular = Sur réseau cellulaire
settings-network-auto-unchanged = Ne pas modifier
settings-network-auto-pause = Mettre les transferts en pause
settings-network-auto-cap = Plafonner à une valeur fixe
shape-badge-paused = en pause
shape-badge-tooltip = Limite de bande passante active — cliquez pour ouvrir Paramètres → Réseau
shape-badge-source-schedule = programmé
shape-badge-source-metered = consommation limitée
shape-badge-source-battery = sur batterie
shape-badge-source-cellular = cellulaire
shape-badge-source-settings = actif
shape-error-schedule-invalid = Le format du programme n'est pas valide : { $message }

# Phase 22 — aggregate conflict dialog v2 (thumbnails, per-pattern
# rules, and reusable conflict profiles). Every key below is user-
# visible text in the `ConflictBatchModal.svelte` component.
conflict-batch-title = { $count } conflits de fichiers dans { $jobname }
conflict-batch-state-pending = En attente
conflict-batch-state-resolved = Résolu
conflict-batch-action-overwrite = Remplacer
conflict-batch-action-skip = Ignorer
conflict-batch-action-keep-both = Conserver les deux
conflict-batch-action-newer-wins = Le plus récent l'emporte
conflict-batch-action-larger-wins = Le plus volumineux l'emporte
conflict-batch-bulk-apply-selected = Appliquer à la sélection
conflict-batch-bulk-apply-extension = Appliquer à toute cette extension
conflict-batch-bulk-apply-glob = Appliquer au motif correspondant…
conflict-batch-bulk-apply-remaining = Appliquer à tout le reste
conflict-batch-bulk-glob-placeholder = ex. **/*.tmp
conflict-batch-save-profile = Enregistrer ces règles comme profil…
conflict-batch-profile-placeholder = Nom du profil
conflict-batch-matched-rule = via la règle « { $rule } » → { $action }
conflict-batch-empty = Tous les conflits sont résolus
conflict-batch-source-vs-destination = Source vs destination
conflict-batch-source-label = Source
conflict-batch-destination-label = Destination
conflict-batch-size-label = Taille
conflict-batch-modified-label = Modifié
conflict-batch-close = Fermer
conflict-batch-profile-saved = Profil de conflit enregistré

# Phase 23 — sparse-file preservation. The toast fires once per
# destination volume when the filesystem can't preserve holes; the
# warning line is surfaced in the job detail drawer so the user knows
# the dst is larger on disk than the source was.
sparse-not-supported-title = La destination remplit les fichiers creux
sparse-not-supported-body = { $dst_fs } ne prend pas en charge les fichiers creux. Les trous de la source ont été écrits sous forme de zéros, la destination est donc plus volumineuse sur disque.
# A move into a folder already there leaves the source folders it emptied (Apple's US 8,694,550; the owner's choice, 2026-12-07).
move-folders-kept = Dossiers source vidés laissés en place : { $count }, dans { $path }. Supprimez-les quand vous n'en avez plus besoin.
sparse-warning-densified = Disposition creuse préservée : seuls les extents alloués ont été copiés.
sparse-warning-mismatch = Incohérence de disposition creuse — la destination peut être plus volumineuse que prévu.

# Phase 24 — security-metadata preservation. The Mark-of-the-Web
# (Zone.Identifier ADS) toggle is security-sensitive: turning it off
# lets a downloaded executable shed its SmartScreen / Office Protected
# View flag on copy, which is why the tooltip carries an explicit
# warning. AppleDouble fallback emits `._<filename>` sidecars on
# destination filesystems that can't hold the foreign metadata.
settings-preserve-security-metadata = Préserver les métadonnées de sécurité
settings-preserve-security-metadata-hint = Capture et réapplique les flux de métadonnées hors bande (NTFS ADS / xattrs / ACL POSIX / contextes SELinux / capacités de fichier Linux / forks de ressources macOS) à chaque copie.
settings-preserve-motw = Préserver le Mark-of-the-Web (indicateur de téléchargement Internet)
settings-preserve-motw-hint = Essentiel pour la sécurité. SmartScreen et Office Protected View utilisent ce flux pour avertir des fichiers téléchargés depuis Internet. Le désactiver permet à un exécutable téléchargé de perdre son marqueur d'origine à la copie et de contourner les protections du système d'exploitation.
settings-preserve-posix-acls = Préserver les ACL POSIX et les attributs étendus
settings-preserve-posix-acls-hint = Transporte les xattrs user.* / system.* / trusted.* et les listes de contrôle d'accès POSIX lors de la copie.
settings-preserve-selinux = Préserver les contextes SELinux
settings-preserve-selinux-hint = Transporte l'étiquette security.selinux lors de la copie afin que les démons exécutés sous des politiques MAC puissent toujours accéder au fichier.
settings-preserve-resource-forks = Préserver les forks de ressources et les infos Finder de macOS
settings-preserve-resource-forks-hint = Transporte l'ancien fork de ressources et FinderInfo (étiquettes de couleur, métadonnées Carbon) lors de la copie.
settings-appledouble-fallback = Utiliser un sidecar AppleDouble sur les systèmes de fichiers incompatibles
meta-translated-to-appledouble = Métadonnées étrangères stockées dans un sidecar AppleDouble (._{ $ext })

# Phase 25 — two-way sync with vector-clock conflict detection.
# The drawer lists configured sync pairs; each pair runs an
# independent reconciliation round against a per-pair `.freally-sync.db`
# state store. Concurrent edits from a common ancestor surface as
# conflicts rather than silent overwrites; the losing side's content
# is preserved as `name.sync-conflict-YYYYMMDD-HHMMSS-<host>.ext`.
footer-sync = Synchro
sync-drawer-title = Synchronisation bidirectionnelle
sync-drawer-hint = Gardez deux dossiers synchronisés sans écrasements silencieux. Les modifications concurrentes apparaissent comme des conflits que vous pouvez résoudre.
sync-add-pair = Ajouter une paire
sync-add-cancel = Annuler
sync-refresh = Actualiser
sync-add-save = Enregistrer la paire
sync-add-saving = Enregistrement…
sync-add-missing-fields = L'étiquette, le chemin de gauche et le chemin de droite sont tous requis.
sync-remove-confirm = Supprimer cette paire de synchronisation ? La base d'état est conservée ; les dossiers ne sont pas touchés.
sync-field-label = Étiquette
sync-field-label-placeholder = ex. Documents ↔ NAS
sync-field-left = Dossier de gauche
sync-field-left-placeholder = Choisissez ou collez un chemin absolu
sync-field-right = Dossier de droite
sync-field-right-placeholder = Choisissez ou collez un chemin absolu
sync-field-mode = Mode
sync-mode-two-way = Bidirectionnel
sync-mode-mirror-left-to-right = Miroir (gauche → droite)
sync-mode-mirror-right-to-left = Miroir (droite → gauche)
sync-mode-contribute-left-to-right = Contribution (gauche → droite, sans suppression)
sync-no-pairs = Aucune paire de synchronisation configurée pour l'instant. Cliquez sur « Ajouter une paire » pour commencer.
sync-loading = Chargement des paires configurées…
sync-never-run = Jamais exécutée
sync-running = En cours
sync-reading = Lecture des dossiers…
sync-progress = { $done } fichiers sur { $total }
sync-run-now = Exécuter maintenant
sync-cancel = Annuler
sync-remove-pair = Supprimer
sync-view-conflicts = Voir les conflits ({ $count })
sync-conflicts-heading = Conflits
sync-no-conflicts = Aucun conflit lors de la dernière exécution.
sync-winner = Gagnant
sync-side-left-to-right = gauche
sync-side-right-to-left = droite
sync-conflict-kind-concurrent-write = Modification concurrente
sync-conflict-kind-delete-edit = Suppression ↔ modification
sync-conflict-kind-add-add = Ajouté des deux côtés
sync-conflict-kind-corrupt-equal = Contenu divergent sans nouvelle écriture
sync-resolve-keep-left = Conserver la gauche
sync-resolve-keep-right = Conserver la droite
sync-resolve-keep-both = Conserver les deux
sync-pause = Suspendre
sync-resume = Reprendre
sync-engine-tri-tree = Moteur de conflits à trois arbres
sync-engine-tri-tree-hint = Tranche chaque conflit d’après les deux côtés et leur dernier état commun. S’applique dès la prochaine exécution de chaque paire.
sync-error-prefix = Erreur de synchronisation

# Phase 26 — real-time mirror watcher. "Live mirror" starts a
# filesystem watcher on the pair's left side; every debounced event
# triggers a re-sync. The watcher filters vim swap files / Office
# lock files / atomic-save temp names so one logical save becomes
# exactly one sync round.
live-mirror-start = Démarrer le miroir en direct
live-mirror-stop = Arrêter le miroir en direct
live-mirror-watching = Surveillance
live-mirror-toggle-hint = Resynchronise automatiquement à chaque changement de système de fichiers détecté. Un thread d'arrière-plan par paire active.
watch-event-prefix = Changement de fichier
watch-overflow-recovered = Le tampon du surveillant a débordé ; réénumération pour récupérer

# Phase 27 — content-defined chunk store. Enables delta-resume (a
# retry only re-writes chunks that actually changed) and same-job
# dedup (files sharing content blocks store those blocks once). The
# store is disk-backed under `<data-dir>/chunks/` by default and is
# the foundation for the Phase 49–51 moonshot repository phases.
chunk-store-section = Magasin de blocs
chunk-store-enable = Activer le magasin de blocs (reprise delta et déduplication)
chunk-store-enable-hint = Divise chaque fichier copié par contenu (FastCDC) et stocke les blocs adressés par contenu. Les nouvelles tentatives ne réécrivent que les blocs modifiés ; les fichiers au contenu partagé sont dédupliqués automatiquement.
chunk-store-location = Emplacement du magasin de blocs
chunk-store-max-size = Taille maximale du magasin de blocs
chunk-store-prune = Élaguer les blocs plus anciens que (jours)
chunk-store-savings = { $gib } Gio économisés grâce à la déduplication de blocs
chunk-store-disk-usage = Utilisation de { $size } sur { $chunks } blocs

# Phase 28 — tray-resident Drop Stack. The stack is a persistent list
# of paths gathered from multiple sources (Explorer drag, main-window
# context menu, CLI, drag onto the Drop Stack window) that the user
# can dispatch to a destination in one go.
dropstack-window-title = Drop Stack
dropstack-tray-open = Drop Stack
tray-show = Afficher
tray-quit = Quitter
dropstack-empty-title = La Drop Stack est vide
dropstack-empty-hint = Faites glisser des fichiers ici depuis Explorer pour les ajouter.
dropstack-add-to-stack = Ajouter à la Drop Stack
dropstack-copy-all-to = Tout copier vers…
dropstack-move-all-to = Tout déplacer vers…
dropstack-clear = Vider la pile
dropstack-remove-row = Retirer de la pile
dropstack-path-missing-toast = { $path } déposé — le fichier n'existe plus.
dropstack-always-on-top = Garder la Drop Stack toujours au premier plan
dropstack-show-tray-icon = Afficher l'icône Freally File Manager dans la barre d'état
dropstack-open-on-start = Ouvrir automatiquement la Drop Stack au démarrage de l'application
dropstack-count = { $count } chemin

# Phase 29 — spring-loaded folders + native DnD polish. The Settings
# → General tab carries the knobs; DropTarget / DestinationPicker
# Svelte components use the dropzone-* keys at runtime.
settings-dnd-heading = Glisser-déposer
settings-dnd-spring-load = Ouvrir automatiquement les dossiers pendant le glissement
settings-dnd-spring-delay = Délai d'ouverture automatique (ms)
settings-dnd-thumbnails = Afficher les miniatures de glissement
settings-dnd-invalid-highlight = Mettre en évidence les cibles de dépôt invalides
dropzone-invalid-title = Cible de dépôt non valide
dropzone-invalid-readonly = La destination est en lecture seule
dropzone-picker-title = Choisir une destination
dropzone-picker-up = Remonter
dropzone-picker-path = Chemin actuel
dropzone-picker-root = Racines
dropzone-picker-use-this = Utiliser ce dossier
dropzone-picker-empty = Aucun sous-dossier
dropzone-picker-cancel = Annuler

# Phase 30 — cross-platform path translation. Settings → Transfer
# exposes these under a "Cross-platform compatibility" subsection.
translate-heading = Compatibilité multiplateforme
translate-unicode-label = Normalisation Unicode
translate-unicode-auto = Détecter automatiquement la destination
translate-unicode-windows = NFC (Windows / Linux)
translate-unicode-macos = Laisser tel quel (macOS / APFS)
translate-line-endings-label = Convertir les fins de ligne pour les fichiers texte
translate-line-endings-allowlist = Extensions de fichiers texte
reserved-name-label = Gestion des noms réservés Windows
reserved-name-suffix = Ajouter « _ » (CON.txt → CON_.txt)
reserved-name-reject = Rejeter et avertir
long-path-label = Utiliser le préfixe de chemin long Windows (\\?\) au-delà de 260 caractères
long-path-hint = Certains partages réseau et anciens outils ne respectent pas l'espace de noms \\?\.

# Phase 31 — power-aware copying. Settings → Power & State tab + the
# header badge that renders "⏸ Paused — Zoom call detected" when the
# runner's power subscriber has paused or capped due to a policy match.
power-heading = Alimentation et état
power-enabled = Activer les règles tenant compte de l'alimentation
power-battery-label = Sur batterie
power-metered-label = Sur Wi-Fi à consommation limitée
power-cellular-label = Sur réseau cellulaire
power-presentation-label = Pendant une présentation (Zoom / Teams / Keynote)
power-fullscreen-label = Lorsqu'une application est en plein écran
power-thermal-label = Lorsque le processeur réduit sa fréquence pour cause de chaleur
power-rule-continue = Continuer à pleine vitesse
power-rule-pause = Mettre en pause toutes les tâches
power-rule-cap = Limiter la bande passante
power-rule-cap-percent = Limiter à un pourcentage du débit actuel
power-reason-on-battery = sur batterie
power-reason-metered-network = réseau à consommation limitée
power-reason-cellular-network = réseau cellulaire
power-reason-presenting = mode présentation
power-reason-fullscreen = application en plein écran
power-reason-thermal-throttling = le processeur réduit sa fréquence

# Phase 31b — ambient power badge
# MT
power-badge-paused = En pause
power-badge-capped = Limité
power-badge-tooltip = Une politique d’alimentation limite les transferts. Ouvrez Paramètres → Alimentation.


# Phase 32 — cloud backend matrix via OpenDAL. Settings → Remotes
# tab + the Add-backend wizard that writes one entry per remote into
# the keychain-backed credential store.
remote-heading = Backends distants
remote-add = Ajouter un backend
remote-list-empty = Aucun backend distant configuré
remote-test = Tester la connexion
remote-test-success = Connexion réussie
remote-test-failed = Échec de la connexion
remote-remove = Supprimer le backend
remote-key = Clé de l’objet sur { $name }
remote-key-placeholder = Clé de l’objet (dossier/nom.ext)
remote-upload = Envoyer un fichier…
remote-download = Télécharger…
remote-uploaded = { $key } envoyé ({ $size })
remote-downloaded = { $key } récupéré ({ $size })
remote-transfers-running = { $count } transfert(s) en cours
remote-name-label = Nom d'affichage
remote-kind-label = Type de backend
remote-save = Enregistrer le backend
remote-cancel = Annuler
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
backend-local-fs = Système de fichiers local
cloud-config-bucket = Bucket
cloud-config-region = Région
cloud-config-endpoint = URL de point de terminaison
cloud-config-root = Chemin racine
cloud-error-invalid-config = La configuration du backend n'est pas valide
cloud-error-network = Erreur réseau lors de la connexion au backend
cloud-error-not-found = Objet introuvable au chemin demandé
cloud-error-permission = Autorisation refusée par le backend distant
cloud-error-keychain = Échec de l'accès au trousseau du système
settings-tab-remotes = Backends distants
settings-tab-mobile = Mobile

# Phase 33 — mount Freally File Manager's chunk store + history archive as a
# read-only filesystem (FUSE / WinFsp). Surfaced by the History tab
# context menu's "Mount snapshot" action + the Settings → Advanced
# "Mount latest on launch" toggle.
mount-heading = Monter l'instantané
mount-action-mount = Monter l'instantané
mount-action-unmount = Démonter
mount-status-mounted = Monté sur { $path }
mount-error-unsafe-mountpoint = Le chemin du point de montage n'est pas sûr
mount-error-mountpoint-not-empty = Le point de montage doit être un dossier vide
mount-error-backend-unavailable = Le backend de montage n'est pas disponible sur ce système
mount-error-archive-read = Échec de la lecture de l'archive
mount-picker-title = Choisir le dossier du point de montage
mount-toast-mounted = Instantané monté sur { $path }
mount-toast-unmounted = Instantané démonté
mount-toast-failed = Échec du montage : { $reason }
settings-mount-heading = Monter les instantanés
settings-mount-hint = Expose l'archive d'historique comme système de fichiers en lecture seule. La Phase 33b câble le flux d'exécution ; les backends FUSE/WinFsp du noyau arrivent en Phase 33c.
settings-mount-on-launch = Monter le dernier instantané au lancement
settings-mount-on-launch-path = Chemin du point de montage
settings-mount-on-launch-path-placeholder = ex. C:\Mounts\freally

# Phase 34 — enterprise-grade audit log export + WORM (write-once-read-
# many) tamper-resistance. Settings → Advanced → Audit log collects the
# format + destination + rotation + WORM toggle; runtime records job and
# file events into the tamper-evident chain-hashed sink.
settings-audit-heading = Journal d'audit
settings-audit-hint = Journal en ajout seul, infalsifiable, de chaque événement de tâche et de fichier. Les formats incluent CSV, JSON-lines, Syslog RFC 5424, ArcSight CEF et QRadar LEEF.
settings-audit-enable = Activer la journalisation d'audit
settings-audit-format = Format du journal
settings-audit-format-json-lines = JSON lines (valeur par défaut recommandée)
settings-audit-format-csv = CSV (compatible tableur)
settings-audit-format-syslog = Syslog (RFC 5424)
settings-audit-format-cef = CEF (ArcSight)
settings-audit-format-leef = LEEF 2.0 (IBM QRadar)
settings-audit-file-path = Chemin du fichier journal
settings-audit-file-path-placeholder = ex. C:\ProgramData\Freally\audit.log
settings-audit-max-size = Effectuer une rotation après (octets, 0 = jamais)
settings-audit-worm = Activer le mode WORM (write-once-read-many)
settings-audit-worm-hint = Applique l'indicateur d'ajout seul de la plateforme (Linux chattr +a, macOS chflags uappnd, attribut lecture seule Windows) après chaque création ou rotation. Même un administrateur doit explicitement effacer l'indicateur pour tronquer le journal.
settings-audit-test-write = Test d'écriture
settings-audit-verify-chain = Vérifier la chaîne
settings-audit-verify-file = Vérifier un autre journal…
settings-audit-status-writing = Écriture dans { $path } ({ $bytes } jusqu’ici).
settings-audit-status-closed = Le journal n’a pas pu être ouvert : rien n’est écrit. Vérifiez son chemin.
toast-audit-test-write-ok = Test d'écriture du journal d'audit réussi
toast-audit-verify-ok = Chaîne d'audit vérifiée et intacte
toast-audit-verify-failed = La vérification de la chaîne d'audit a signalé des incohérences

# Phase 35 — destination encryption via age (X25519 / passphrase /
# SSH) + on-the-fly zstd compression with a per-extension deny
# heuristic. Surfaced through Settings → Transfer → Encryption +
# Compression; engine short-circuits to the crypt pipeline when
# either stage is active.
settings-crypt-heading = Chiffrement et compression
settings-crypt-status-encrypting = Tel qu’enregistré : les nouvelles copies sont chiffrées pour { $count } destinataire(s) ({ $kinds }).
settings-crypt-status-not-encrypting = Tel qu’enregistré : les nouvelles copies ne sont pas chiffrées.
settings-crypt-status-compressing = Compressées au niveau { $level } ; { $skipped } types de fichiers déjà compressés restent tels quels.
settings-crypt-status-not-compressing = Non compressées.
settings-crypt-hint = Transforme le contenu des fichiers avant qu'ils n'atteignent la destination. Le chiffrement utilise le format age ; la compression utilise zstd et peut ignorer les médias déjà compressés selon leur extension.
settings-crypt-encryption-mode = Chiffrement
settings-crypt-encryption-off = Désactivé
settings-crypt-encryption-passphrase = Phrase secrète (demandée au début de la copie)
settings-crypt-encryption-recipients = Clés des destinataires depuis un fichier
settings-crypt-encryption-hint = Les phrases secrètes ne sont conservées en mémoire que pendant la durée de la copie. Les fichiers de destinataires listent une clé publique age1… ou ssh- par ligne.
settings-crypt-recipients-file = Chemin du fichier des destinataires
settings-crypt-recipients-file-placeholder = ex. C:\Users\me\recipients.txt
settings-crypt-compression-mode = Compression
settings-crypt-compression-off = Désactivée
settings-crypt-compression-always = Toujours
settings-crypt-compression-smart = Intelligente (ignorer les médias déjà compressés)
settings-crypt-compression-hint = Le mode intelligent ignore les formats jpg, mp4, zip, 7z et similaires qui ne bénéficient pas de zstd. Le mode Toujours compresse chaque fichier au niveau choisi.
settings-crypt-compression-level = Niveau zstd (1-22)
settings-crypt-compression-level-hint = Les valeurs plus basses sont plus rapides ; les valeurs plus élevées compressent davantage. Le niveau 3 correspond à la valeur par défaut de la CLI de zstd.
compress-footer-savings = 💾 { $original } → { $compressed } ({ $percent } % économisés)
compress-savings-toast = Compressé de { $percent } % ({ $bytes } économisés)
crypt-toast-recipients-loaded = { $count } destinataires de chiffrement chargés
crypt-toast-recipients-error = Échec du chargement des destinataires : { $reason }
crypt-toast-passphrase-required = Le chiffrement nécessite une phrase secrète avant le début de la copie
crypt-toast-passphrase-set = Phrase secrète de chiffrement enregistrée
crypt-footer-encrypted-badge = 🔒 Chiffré (age)
crypt-footer-compressed-badge = 📦 Compressé (zstd)

# Phase 36 — freally CLI surface. Documented exit codes + the
# user-facing strings for plan/apply/verify/config. Help text stays
# in English (engineering accessibility) but error / info / status
# strings are localized so a localized desktop installation surfaces
# CLI errors in the same language as the GUI.
cli-help-tagline = Freally File Manager CLI — copie, synchronisation, vérification et audit de fichiers octet par octet pour les pipelines CI/CD.
cli-help-exit-codes = Codes de sortie : 0 succès, 1 erreur, 2 en attente, 3 conflit, 4 échec vérification, 5 réseau, 6 autorisation, 7 disque plein, 8 annulation, 9 configuration.
cli-error-bad-args = copy/move nécessite au moins une source et une destination
cli-error-unknown-algo = Algorithme de vérification inconnu : { $algo }
cli-error-missing-spec = --spec est requis pour plan/apply
cli-error-spec-parse = Échec de l'analyse du jobspec { $path } : { $reason }
cli-error-spec-empty-sources = La liste des sources du jobspec est vide
cli-info-shape-recorded = Limite de bande passante « { $rate } » enregistrée ; l'application est gérée via freally-shape
cli-info-stub-deferred = { $command } est planifié pour le câblage de suivi de la Phase 36
cli-plan-summary = Plan : { $actions } action(s), { $bytes } octet(s) ; { $already_done } déjà en place
cli-plan-pending = Le plan signale des actions en attente ; relancez avec `apply` pour exécuter
cli-plan-already-done = Le plan ne signale rien à faire (idempotent)
cli-apply-success = Application terminée sans erreur
cli-apply-failed = Application terminée avec une ou plusieurs erreurs
cli-verify-ok = Vérification réussie : { $algo } { $digest }
cli-verify-failed = ÉCHEC de la vérification pour { $path } ({ $algo })
cli-config-set = { $key } défini sur { $value }
cli-config-reset = { $key } réinitialisé à la valeur par défaut
cli-config-unknown-key = Clé de configuration inconnue : { $key }
cli-completions-emitted = Complétions de shell pour { $shell } imprimées sur stdout

# Phase 37 — desktop-side mobile companion. Settings → Mobile panel
# strings + the SAS-confirmation modal + push-notification toasts.
# The actual mobile UI lives in the Phase 37 follow-up Tauri Mobile
# target; the phone displays its own localized SAS prompt.
settings-mobile-heading = Compagnon mobile
settings-mobile-hint = Associez un iPhone ou un téléphone Android pour parcourir l'historique, lancer des profils enregistrés et des jobspecs de la Phase 36, et recevoir des notifications de fin.
settings-mobile-pair-toggle = Autoriser les nouvelles associations
settings-mobile-pair-active = Serveur d'association actif — scannez le QR avec l'application mobile Freally File Manager
settings-mobile-pair-connecting = A phone is connecting — comparing codes in a moment…
settings-mobile-pair-button = Démarrer l'association
settings-mobile-revoke-button = Révoquer
settings-mobile-no-pairings = Aucun appareil associé pour l'instant
settings-mobile-pair-port = Port de liaison (0 = en choisir un libre)
pair-sas-prompt = Les deux écrans doivent afficher les mêmes quatre émojis. Touchez Correspond s'ils sont identiques.
pair-sas-confirm = Correspond
pair-sas-reject = Différent — annuler
pair-toast-success = Associé avec { $device }
pair-toast-failed = Échec de l'association : { $reason }
push-toast-sent = Notification envoyée à { $device }
push-toast-failed = Échec de l'envoi de la notification à { $device } : { $reason }

# Phase 38 — aggregate destination dedup + reflink fallback ladder.
# Settings → Transfer → Dedup panel + per-job-row badges (⚡
# Reflinked / 🔗 Hardlinked / 🧩 Chunk-shared / 📋 Copied) +
# pre-pass dedup-scan modal.
settings-dedup-heading = Déduplication de la destination
settings-dedup-hint = Lorsque la source et la destination partagent un volume, Freally File Manager peut cloner les fichiers au niveau du système de fichiers au lieu de copier les octets. Le reflink est instantané et sûr ; le lien physique est plus rapide mais les deux noms partagent leur état.
settings-dedup-mode-auto = Échelle auto (reflink → lien physique → bloc → copie)
settings-dedup-mode-reflink-only = Reflink uniquement
settings-dedup-mode-hardlink-aggressive = Agressif (reflink + lien physique même sur les fichiers modifiables)
settings-dedup-mode-off = Désactivé (toujours copier les octets)
settings-dedup-hardlink-policy = Politique de lien physique
settings-dedup-prescan = Pré-analyser l'arborescence de destination pour le contenu en double
dedup-badge-reflinked = ⚡ Reflink
dedup-badge-hardlinked = 🔗 Lien physique
dedup-badge-chunk-shared = 🧩 Bloc partagé
dedup-badge-copied = 📋 Copié
phase42-paranoid-verify-label = Vérification paranoïaque
phase42-paranoid-verify-hint = Vide les pages en cache de la destination et relit depuis le disque pour détecter les mensonges du cache d'écriture et la corruption silencieuse. Environ 50 % plus lent que la vérification par défaut ; désactivé par défaut.
phase42-sharing-violation-retries-label = Tentatives sur les fichiers source verrouillés
phase42-sharing-violation-retries-hint = Nombre de nouvelles tentatives lorsqu'un autre processus maintient le fichier source ouvert avec un verrou exclusif. La temporisation double à chaque tentative (50 ms / 100 ms / 200 ms par défaut). Par défaut 3, comme Robocopy /R:3.
phase42-cloud-placeholder-warning = { $name } est un fichier OneDrive uniquement dans le cloud. Le copier déclenchera un téléchargement — jusqu'à { $size } via votre connexion réseau.
phase42-defender-exclusion-hint = Pour un débit de copie maximal, ajoutez le dossier de destination aux exclusions de Microsoft Defender avant les transferts en masse. Voir docs/PERFORMANCE_TUNING.md.

# Phase 39 — Browser-accessible recovery UI. Settings → Advanced
# exposes these strings; the recovery server itself renders askama
# templates that always read English — these eight keys are the
# Settings prose the user actually reads in their preferred locale.
settings-recovery-heading = Interface web de récupération
settings-recovery-hint = Une page dans votre navigateur pour voir l’historique des copies quand cette fenêtre ne s’ouvre pas. Elle demande son jeton.
settings-recovery-running = En marche sur le port { $port }.
settings-recovery-stopped = Arrêtée.
settings-recovery-rotate-confirm = Créer un nouveau jeton ? Les liens et favoris avec l’ancien cesseront de fonctionner.
settings-recovery-enable = Activer l'interface web de récupération
settings-recovery-bind-address = Adresse de liaison
settings-recovery-port = Port (0 = en choisir un libre)
settings-recovery-show-url = Afficher l'URL et le jeton
settings-recovery-rotate-token = Renouveler le jeton
settings-recovery-allow-non-loopback = Autoriser la liaison hors boucle locale
settings-recovery-non-loopback-warning = ATTENTION : activer une liaison hors boucle locale expose l'interface de récupération à votre réseau local. Quiconque connaît le jeton peut parcourir votre historique de copies. Protégez-la avec TLS ou un proxy inverse si le réseau local n'est pas de confiance.

# Phase 40 — SMB compression negotiation + cloud-VM offload helper.
# 6 SMB keys (header badge + Settings prose) + 6 cloud-offload keys
# (Remotes tab wizard for cross-cloud copy templates).
smb-compress-badge = 🗜 Compression SMB : { $algo }
smb-compress-badge-tooltip = Le trafic réseau vers cette destination est compressé en transit (SMB 3.1.1).
smb-compress-toast-saved = { $bytes } économisés sur le réseau
smb-compress-algo-unknown = algorithme inconnu
settings-smb-compress-heading = Compression réseau SMB
settings-smb-compress-hint = Négocie automatiquement la compression du trafic SMB 3.1.1 sur les destinations UNC. Gain facile sur les liaisons lentes ; ignoré sur les destinations locales.
cloud-offload-heading = Assistant de délégation cloud-VM
cloud-offload-hint = Lors d'une copie directe entre deux clouds, génère un modèle de déploiement qui exécute la copie depuis une petite VM éphémère dans le cloud — les octets ne touchent jamais le réseau de votre ordinateur portable.
cloud-offload-render-button = Générer le modèle
cloud-offload-copy-clipboard = Copier dans le presse-papiers
cloud-offload-template-format = Format de modèle
cloud-offload-self-destruct-warning = La VM s'arrête automatiquement après { $minutes } minutes — vérifiez le rôle IAM et la région avant de déployer.

# Phase 41 — animated before/after tree-diff preview. The `Preview
# changes` modal renders the rolled-up plan before the engine starts
# work; 14 keys cover the title, the summary header / counts, the
# row-reason labels, and the two action buttons.
preview-modal-title = Aperçu des modifications
preview-summary-header = Ce qui va se passer
preview-category-additions = { $count } ajouts
preview-category-replacements = { $count } remplacements
preview-category-skips = { $count } ignorés
preview-category-conflicts = { $count } conflits
preview-category-unchanged = { $count } inchangés
preview-bytes-to-transfer = { $bytes } à transférer
preview-reason-source-newer = La source est plus récente
preview-reason-dest-newer = La destination est plus récente — sera ignorée
preview-reason-content-different = Le contenu diffère
preview-reason-identical = Identique à la source
preview-button-run = Exécuter le plan
preview-button-reduce = Réduire mon plan…

# Phase 42 — perceptual-hash visual-similarity dedup. Eight keys cover
# the pre-copy "looks visually identical" warning + the Settings panel.
perceptual-warn-title = Semble visuellement identique
perceptual-warn-body = { $name } à la destination semble correspondre à l'image source. Continuer la copie quand même ?
perceptual-warn-keep-both = Conserver les deux
perceptual-warn-skip = Ignorer ce fichier
perceptual-warn-overwrite = Remplacer quand même
perceptual-settings-heading = Déduplication par similarité visuelle
perceptual-settings-hint = Détecte les images visuellement identiques à la destination avant qu'elles ne soient remplacées. Le hachage est perceptuel (reconnaît la même image réenregistrée dans un autre format), pas octet par octet.
perceptual-settings-threshold-label = Seuil d'avertissement (plus bas = correspondance plus stricte)

# Phase 42 Part B — per-file rolling versions (Time Machine for any
# destination). 8 keys cover the version-list panel + retention picker.
version-list-heading = Versions précédentes
version-list-empty = Aucune version antérieure de ce fichier
version-list-restore = Restaurer cette version
version-retention-heading = Conserver les versions précédentes lors d'un remplacement
version-retention-none = Conserver toutes les versions indéfiniment
version-retention-last-n = Conserver les { $n } dernières versions
version-retention-older-than-days = Supprimer les versions plus anciennes que { $days } jours
version-retention-gfs = Toutes les heures { $h } · quotidien { $d } · hebdomadaire { $w } · mensuel { $m }

# Phase 43 — forensic chain-of-custody manifests + BLAKE3 verified
# streaming. 14 keys cover the Settings → Provenance panel
# (heading, hint, toggles, TSA URL, signing-key management) plus
# the post-job manifest notification + the verify command's two
# headline result lines.
provenance-settings-heading = Chaîne de responsabilité forensique
provenance-settings-hint = Signe chaque tâche de copie avec un manifeste BLAKE3 + ed25519. Les vérificateurs peuvent rehacher l'arborescence de destination plus tard et prouver qu'aucun octet n'a changé depuis la copie.
provenance-settings-enable-default = Signer chaque nouvelle tâche par défaut
provenance-settings-show-after-job = Afficher le manifeste après chaque tâche terminée
provenance-settings-tsa-url-label = URL de l'autorité d'horodatage RFC 3161 par défaut
provenance-settings-tsa-url-hint = Facultatif. Lorsqu'elle est définie, les manifestes portent un horodatage TSA gratuit prouvant que les octets existaient à ce moment précis. Laissez vide pour ignorer.
provenance-settings-keys-heading = Clés de signature
provenance-settings-keys-generate = Générer une nouvelle clé
provenance-settings-keys-import = Importer une clé…
provenance-settings-keys-export = Exporter la clé publique…
provenance-job-completed-title = Manifeste de provenance enregistré
provenance-job-completed-body = { $count } fichiers signés → { $path }
provenance-verify-clean = Manifeste valide pour { $count } fichiers ; signature { $sig } ; racine Merkle OK.
provenance-verify-tampered = Manifeste INVALIDE — { $tampered } altérés, { $missing } manquants.
# Roadmap 17.5t — the forensic tab, wired: its key, its manifests.
# MT
provenance-job-completed-unsigned-body = { $count } fichiers enregistrés, non signés → { $path }
provenance-stamp-failed = Le manifeste a été écrit sans horodatage : { $reason }
provenance-settings-keys-none = Pas encore de clé de signature : les manifestes sont écrits non signés.
provenance-settings-keys-locked = La clé de signature de ce lecteur est conservée dans son fichier d’identifiants : déverrouillez-le dans le volet Cloud pour signer les manifestes.
provenance-settings-keys-replace-confirm = Remplacer la clé de signature ? Les manifestes signés avec l’ancienne clé ne restent vérifiables qu’avec sa clé publique.
provenance-settings-keys-made = Une nouvelle clé de signature a été créée.
provenance-settings-keys-imported = La clé de signature a été importée.
provenance-settings-keys-exported = La clé publique a été enregistrée.

# Phase 44 — SSD-aware whole-drive sanitize (NVMe Sanitize / OPAL
# Crypto Erase) + the per-file shred refusal on copy-on-write
# filesystems. 16 keys cover the new "Drive sanitize" Settings
# subsection and the localized error messages.
sanitize-heading = Effacement sécurisé du disque entier
sanitize-hint = NVMe Sanitize, OPAL Crypto Erase et ATA Secure Erase effacent un disque flash au niveau du firmware en quelques millisecondes. La réécriture par fichier n'a aucun sens sur la mémoire flash — la destruction multipasses ne fait qu'user le NAND. Utilisez ceci pour une véritable purge.
sanitize-pick-device = Choisir le disque à effacer
sanitize-mode-label = Méthode d'effacement
sanitize-mode-nvme-format = NVMe Format (avec secure erase)
sanitize-mode-nvme-sanitize-block = NVMe Sanitize — Block Erase (lent, chaque cellule)
sanitize-mode-nvme-sanitize-crypto = NVMe Sanitize — Crypto Erase (instantané)
sanitize-mode-ata-secure-erase = ATA Secure Erase (anciens SSD SATA)
sanitize-mode-opal-crypto-erase = TCG OPAL Crypto Erase (disques à chiffrement automatique)
sanitize-mode-apfs-crypto-erase = APFS Crypto Erase (rotation de la clé FileVault, macOS uniquement)
sanitize-confirm-1 = Cette action détruit CHAQUE octet de { $device }. Il n'y a aucune annulation possible.
sanitize-confirm-2 = Je comprends que toutes les partitions, tous les fichiers et tous les instantanés de { $device } deviendront définitivement illisibles.
sanitize-confirm-3 = Saisissez le nom de modèle du disque pour continuer : { $model }
sanitize-running = Effacement de { $device } ({ $mode }) — cela peut prendre de quelques millisecondes (crypto erase) à plusieurs dizaines de minutes (block erase). Ne pas éteindre.
sanitize-completed = Effacement terminé — { $device } est maintenant vide.
ssd-honest-shred-meaningless = La destruction par fichier sur un système de fichiers à copie sur écriture (Btrfs / ZFS / APFS) ne peut pas atteindre les blocs sous-jacents. Utilisez plutôt l'effacement sécurisé du disque entier ainsi que la rotation de la clé de chiffrement intégral du disque.
ssd-honest-advisory = Ce fichier se trouve sur de la mémoire flash. La réécriture par fichier use le NAND et ne garantit PAS que les cellules d'origine soient irrécupérables. Pour les données sensibles, effacez le disque entier.

# Phase 44.1f post-review — placeholder toast for SanitizeTab
# buttons whose Tauri IPC has not yet landed.
sanitize-action-staged = Phase 44.1 — le câblage IPC de cette action arrive dans un commit ultérieur.

# Phase 45.3 — named-queue tab strip (Subfeature A). Tabs surface
# once the QueueRegistry holds at least one queue; the synthesised
# default tab keeps legacy single-queue jobs reachable.
queue-tab-default = Par défaut
queue-tab-empty-state = Files de tâches
queue-badge-tooltip = Tâches en attente et en cours dans cette file

# Phase 45.4 — drag-progress-merge (Subfeature B). Drag a queue tab
# onto another to merge their job lists. The default tab is neither
# draggable nor a drop target; only registry queues participate.
queue-drag-hint = Faites glisser sur une autre file pour fusionner
queue-merge-confirm = Déposez pour fusionner
queue-merge-toast = Files fusionnées

# Phase 45.5 — F2-queue UX (Subfeature C). F2 toggles
# `auto_enqueue_next` so every fresh enqueue piles into the running
# queue rather than spawning a parallel one. Status pill renders in
# the Footer; pulsing dot renders on the running tab.
queue-f2-active-hint = Mode F2 : chaque nouvelle mise en file rejoint cette file
queue-f2-toggled-on = Mode file F2 ACTIVÉ — les nouvelles mises en file rejoignent la file en cours
queue-f2-toggled-off = Mode file F2 DÉSACTIVÉ — les nouvelles mises en file créent des files parallèles
queue-f2-status-bar = Mode file F2 : ACTIVÉ

# Phase 45.6 — tray destination targets (Subfeature D). Pinned
# destinations appear in the OS tray menu; clicking one arms it as
# the active drop target so the next file drop bypasses the
# DropStagingDialog. Settings → General hosts the list editor.
tray-target-section-title = Destinations de la barre d'état
tray-target-section-hint = Les destinations épinglées apparaissent dans le menu de la barre d'état. Cliquez sur l'une d'elles pour l'armer comme prochaine cible de dépôt.
tray-target-empty = Aucune destination épinglée dans la barre d'état pour l'instant.
tray-target-remove = Supprimer
tray-target-add-label = Étiquette
tray-target-add-path = Chemin ou URI de backend
tray-target-add = Ajouter
tray-target-armed-toast = Déposez votre prochain fichier pour l'envoyer vers { $label }
tray-target-active-pill = → { $label }

# Phase 45.7 follow-up — pinned-destination validation errors. The
# `queue_pin_destination` IPC returns these Fluent keys verbatim
# when input fails the IPC-boundary checks; the toast layer renders
# them via `t(...)` (Toast.svelte detects kebab-case-lowercase and
# routes through the locale table). Phase 17e's `err-path-escape` /
# `err-destination-empty` cover the path-traversal + empty cases for
# a routed job (`start_copy`); the keys below are pin-specific.
err-pinned-destination-label-empty = L'étiquette de la destination ne peut pas être vide.
err-pinned-destination-path-empty = Le chemin de la destination ne peut pas être vide.
err-pinned-destination-label-too-long = L'étiquette de la destination est trop longue (64 caractères maximum).
err-pinned-destination-path-too-long = Le chemin de la destination est trop long (1024 caractères maximum).
err-pinned-destination-label-invalid = L'étiquette de la destination contient des caractères non autorisés (saut de ligne, retour chariot ou NUL).
err-pinned-destination-path-invalid = Le chemin de la destination contient des caractères non autorisés (saut de ligne, retour chariot ou NUL).
err-pinned-destination-too-many = Vous avez atteint la limite de 50 destinations dans la barre d'état. Supprimez-en une pour en ajouter une autre.

# Phase 46.6 — Settings → Plugins tab. The IPC layer in
# `apps/freally-ui/src-tauri/src/plugin_commands.rs` enumerates the
# per-user plugin store under `<config_dir>/plugins/`; the
# `PluginsTab.svelte` component renders these strings against the
# returned manifest + grant state.
settings-tab-plugins = Plugins
plugin-heading = Plugins
plugin-hint = Des plugins WASM en bac à sable étendent Freally File Manager avec des hooks personnalisés. Chaque plugin s'exécute sous des limites de processeur et de mémoire par appel et ne voit que les capacités hôtes que vous lui accordez.
plugin-list-empty = Aucun plugin installé pour l'instant.
plugin-enabled = Activé
plugin-disabled = Désactivé
plugin-hooks = Hooks
plugin-capabilities = Capacités
plugin-no-capabilities = (aucune)
plugin-directory = Emplacement
plugin-install-from-file = Installer depuis un fichier…
plugin-install-from-url = Installer depuis une URL…
plugin-url-wasm = URL WASM
plugin-url-manifest = URL du manifeste
plugin-url-hash = Hachage BLAKE3
plugin-url-preview = Aperçu
plugin-url-confirm = Confirmer l'installation

# Phase 31b — power-policy settings (Power tab).
settings-tab-power = Alimentation
settings-power-hint = Limiter ou suspendre les copies selon l'alimentation : batterie, réseau facturé à l'usage/mobile, présentation/plein écran ou limitation thermique du CPU.
settings-power-enabled = Activer la limitation selon l'alimentation
settings-power-battery = Sur batterie
settings-power-metered = Sur réseau facturé à l'usage
settings-power-cellular = Sur réseau mobile
settings-power-presentation = Pendant une présentation
settings-power-fullscreen = En plein écran
settings-power-thermal = En limitation thermique
settings-power-continue = Continuer
settings-power-pause = Suspendre
err-server-not-implemented = Le mode serveur n'est pas encore disponible.
err-webhook-not-implemented = La distribution des webhooks n'est pas encore disponible.

# Phase 47 — "why is this slow?" diagnostics (bottleneck badge + tooltip).
bottleneck-source-io = Source I/O
bottleneck-dest-io = Destination I/O
bottleneck-network = Réseau
bottleneck-antivirus = Antivirus
bottleneck-cpu = CPU
bottleneck-thermal = Thermique
bottleneck-unknown = Inconnu
diag-aria = Goulot d'étranglement : { $cause }
diag-tooltip = Limité par { $cause } · { $rate }
diag-spark-aria = Débit de la dernière minute
diag-keeping-up = Suit le rythme
diag-label = Diagnostic

# Phase 48 — server mode + observability (Settings → Server).
settings-tab-server = Serveur
server-hint = Exécutez Freally File Manager comme un serveur de fichiers sans interface. Choisissez les protocoles à exposer, définissez l'adresse et le dossier à servir, et exigez éventuellement une authentification.
server-protocols = Protocoles
server-bind-addr = Adresse de liaison
server-root = Dossier servi
server-readonly = Lecture seule (refuser les envois et suppressions)
server-auth-mode = Authentification
server-auth-none = Aucune
server-auth-bearer = Jeton Bearer
server-auth-basic = Basique (utilisateur + mot de passe)
server-auth-token = Jeton
server-auth-user = Nom d'utilisateur
server-auth-password = Mot de passe
otel-endpoint = Point de terminaison OpenTelemetry
webhook-section = Webhooks
webhook-url = URL du webhook
webhook-add = Ajouter un webhook
webhook-remove = Supprimer
webhook-empty = Aucun webhook configuré.
webhook-pushover-token = Jeton Pushover
webhook-pushover-user = Utilisateur Pushover
server-start = Démarrer le serveur
server-stop = Arrêter le serveur
server-status-running = En cours d'exécution sur { $addr }
server-status-stopped = Arrêté
server-metrics-url = Métriques
err-server-no-protocols = Sélectionnez au moins un protocole avant de démarrer le serveur.
err-server-bind = Impossible de lier l'adresse du serveur. Elle est peut-être déjà utilisée.

# Library drawer (Phase 49) — unified content-addressed repository view.
footer-library = Bibliothèque
library-title = Bibliothèque
library-loading = Chargement du dépôt…
library-unavailable = Dépôt indisponible
library-tab-live = En direct
library-tab-snapshots = Instantanés
library-hero-savings = { $effective } effectifs servis · { $pct } économisé
library-hero-empty = { $chunks } blocs stockés — aucun instantané pour l'instant
library-stat-stored = Stocké sur le disque
library-stat-effective = Données effectives
library-stat-snapshots = Instantanés
library-stat-chunks = Blocs distincts
library-snapshot-empty = Aucun instantané pour l'instant
library-snapshot-files = { $n } fichiers
repo-kind-copy = Copie
repo-kind-sync = Synchronisation
repo-kind-version = Version
repo-kind-backup = Sauvegarde
# Phase 49o — snapshot diff / compare.
library-tab-compare = Comparer
repo-change-added = Ajouté
repo-change-removed = Supprimé
repo-change-modified = Modifié
repo-change-unchanged = Aucune modification
repo-diff-summary = { $added } ajoutés · { $removed } supprimés · { $modified } modifiés
repo-diff-bytes-added = { $bytes } nouveaux
repo-diff-pick-two = Choisissez deux instantanés à comparer
# Phase 49r — statistics / reports.
library-tab-reports = Rapports
report-growth-title = Croissance du stockage
report-by-kind-title = Par type
report-top-files-title = Fichiers principaux
report-dedup-ratio = { $pct }% dédupliqué
report-export = Exporter le rapport
report-exported = Rapport enregistré dans { $path }
report-file-versions = { $n } versions
# Phase 49p — pinning / prune.
repo-pin = Épingler
repo-unpin = Désépingler
repo-pinned-badge = Épinglé
repo-prune-title = Élaguer
repo-prune-keep-last = Conserver les plus récents
repo-prune-removed = { $n } instantanés élagués
repo-prune-none = Rien à élaguer

# Phase 49c — sources de sauvegarde.
library-tab-sources = Sources
backup-add-source = Ajouter une source…
backup-source-path-ph = Dossier à sauvegarder…
backup-exclude-ph = Motifs d'exclusion (séparés par des virgules)
backup-now = Sauvegarder maintenant
backup-remove = Retirer
backup-edit-name = Nom de la source
backup-edit-excludes = Exclure (motifs séparés par des virgules)
backup-empty = Aucune source de sauvegarde pour l'instant
backup-never-run = Jamais sauvegardé
backup-last-run = Dernière sauvegarde { $when }
backup-running = Sauvegarde… { $files } fichiers
backup-toast-started = Sauvegarde de { $label }…
backup-toast-completed = { $label } sauvegardé : { $files } fichiers
backup-toast-failed = Échec de la sauvegarde de { $label } : { $reason }
# Phase 49e — per-source retention + prune.
backup-retention = Rétention
backup-retention-keep-all = Tout conserver
backup-retention-last = Conserver les { $n } derniers
backup-retention-days = Plus de { $days } jours
backup-retention-gfs = Rotation GFS
backup-prune-now = Élaguer maintenant
backup-prune-none = Rien à élaguer
backup-prune-confirm = Élaguer { $count } instantané(s) de cette source selon sa rétention ? L’espace est libéré par Récupérer l’espace.
backup-prune-result = { $removed } instantanés supprimés · { $bytes } récupérés
# Phase 49f — per-source scheduling.
backup-schedule = Planification
backup-schedule-manual = Manuel
backup-schedule-hourly = Toutes les heures
backup-schedule-daily = Tous les jours
backup-schedule-weekly = Toutes les semaines
backup-next-run = Prochaine exécution { $when }
backup-not-scheduled = Non planifié
# Phase 49g — source filters.
backup-include-ph = Motifs d'inclusion (séparés par des virgules)
backup-skip-hidden = Ignorer les cachés
# Phase 49q — notifications.
notify-title = Notifications
notify-on-success = En cas de succès
notify-on-failure = En cas d'échec
notify-test = Envoyer un test
notify-test-sent = Test envoyé à { $n } destination(s)

# Phase 49d — explorateur de restauration.
restore-browse = Restaurer…
restore-title = Restaurer depuis l'instantané
restore-select-all = Tout sélectionner
restore-dest = Restaurer vers
restore-confirm = Restaurer { $n } fichiers
restore-empty = Cet instantané ne contient aucun fichier
restore-conflict-body = { $count } fichiers sélectionnés existent déjà à destination.
restore-conflict-overwrite = Écraser
restore-conflict-skip = Ignorer les existants
restore-conflict-keep-both = Garder les deux
restore-toast-done = { $restored } restaurés, { $skipped } ignorés
restore-toast-failed = Échec de la restauration : { $reason }
snapshot-forget = Oublier

# Phase 49p — inline snapshot metadata editing
# MT
snapshot-field-label = Nom
snapshot-field-description = Description
snapshot-field-tags = Étiquettes (séparées par des virgules)

snapshot-forget-toast = Instantané oublié — lancez « Récupérer de l'espace » pour le libérer
library-reclaim = Récupérer de l'espace
# Phase 49i — full compaction.
library-compact = Compactage complet
library-compact-started = Compactage démarré — voir Tâches
# Phase 49h — compression.
library-stat-compression = Économisé par compression
storage-compression = Compression
storage-compression-off = Désactivée
storage-compression-auto = Auto (ignorer les incompressibles)
storage-compression-always = Toujours
storage-compression-restart = S'applique au prochain lancement
# Phase 49j — tasks & progress center.
footer-tasks = Tâches
tasks-title = Tâches
tasks-empty = Aucune tâche pour l'instant
tasks-running = En cours
tasks-recent = Récentes
tasks-cancel = Annuler
task-state-running = En cours
task-state-completed = Terminé
task-state-failed = Échec
task-state-cancelled = Annulé
# Phase 49k — repository setup/connect wizard.
repo-wizard-title = Connecter un dépôt
repo-wizard-create-tab = Créer un dépôt
repo-wizard-connect-tab = Connecter un dépôt existant
repo-field-name = Nom
repo-field-path = Emplacement
repo-field-password = Phrase secrète (facultative)
repo-action-create = Créer
repo-action-connect = Connecter
repo-action-browse = Parcourir…
repo-switcher-label = Dépôt
repo-action-forget = Oublier
repo-action-change-pass = Changer la phrase secrète…

# Phase 50i — repository access key slots
# MT
repo-keys-title = Clés d’accès
repo-keys-empty = Ce dépôt n’a pas de verrou par phrase secrète.
repo-key-label = Libellé
repo-key-password = Nouveau mot de passe
repo-key-auth = Mot de passe existant
repo-action-add-key = Ajouter une clé
repo-action-remove-key = Révoquer
repo-action-recovery = Générer une clé de récupération

# Phase 50h — repository replication (3-2-1)
# MT
repo-action-replicate = Répliquer vers…

# Phase 50g — per-repository pack storage backend
# MT
repo-remote-label = Stockage des paquets
repo-remote-local = Disque local
repo-remote-restart = Les changements s’appliquent au prochain démarrage.
repo-remote-unknown = Ce dépôt distant n’est pas configuré.
repo-remote-not-empty = Ce dépôt contient déjà des données. Le stockage des paquets ne peut être choisi que tant qu'il est vide — utilisez plutôt Répliquer vers un nouveau dépôt.

repo-replicate-done = Répliqué : { $copied } instantané(s) copiés, { $skipped } déjà présents
repo-replicate-same-path = La destination est le même dépôt que la source.
repo-replicate-password = Phrase secrète de la destination (si elle en a une)

repo-recovery-once = Conservez-la maintenant — affichée une seule fois :

repo-password-old = Phrase secrète actuelle
repo-password-new = Nouvelle phrase secrète
repo-error-exists = Un dépôt existe déjà à cet emplacement
repo-error-not-found = Aucun dépôt trouvé à cet emplacement
repo-error-bad-pass = Phrase secrète incorrecte
repo-note-no-encryption = La phrase secrète ne contrôle que l'accès ; le chiffrement au repos arrivera dans une version ultérieure
repo-confirm-forget = Retirer "{ $name }" de la liste ? Vos données restent sur le disque.
repo-toast-created = Dépôt "{ $name }" créé
repo-toast-connected = Connecté à "{ $name }"
repo-toast-pass-changed = Phrase secrète mise à jour
# Phase 49l — Sources dashboard.
library-tab-overview = Vue d'ensemble
library-source-empty = Aucune source pour l'instant
library-source-unknown = (source non spécifiée)
library-source-snapshots = { $n } instantanés
library-source-latest = Dernier { $when }
# Phase 49n — verify & repair.
repo-action-verify = Vérifier
repo-action-verify-deep = Vérifier (lire toutes les données)
repo-action-repair = Réparer…
repo-verify-clean = { $files } fichiers / { $chunks } blocs vérifiés — aucun dommage
repo-verify-damaged = { $missing } manquants, { $corrupt } blocs corrompus
repo-repair-confirm = Supprimer { $n } instantanés qui ne peuvent plus être restaurés ?
repo-repair-removed = { $n } instantanés endommagés supprimés
repo-repair-none = Rien à réparer — le dépôt est sain
repo-gc-done = { $bytes } récupérés ({ $chunks } blocs)
restore-toast-partial = { $restored } restaurés, { $skipped } ignorés, { $failed } en échec

# More Freally apps (embedded Central panel) — host chrome
# First-run EULA acceptance gate.
eula-title = Contrat de licence utilisateur final
eula-version = Version { $version }
eula-intro = Veuillez lire le contrat ci-dessous. Vous devez l'accepter avant d'utiliser Freally File Manager.
eula-scroll-hint = Faites défiler jusqu'à la fin pour activer « J'accepte ».
eula-thanks = Merci de votre lecture.
eula-agree = J'accepte
eula-decline = Refuser et quitter
eula-error = Impossible d'enregistrer l'acceptation : { $error }

# FFM-M01 — Explorer copy-verb takeover.
settings-intercept-copy-unsupported = L'interception de copie n'est disponible que sous Windows.
settings-intercept-copy-needs-menu = Activez d'abord l'intégration au menu contextuel : le gestionnaire de copie doit être enregistré avant que l'interception puisse prendre le relais.
settings-revert-copy-handler = Rétablir le gestionnaire de copie de Windows
toast-copy-handler-reverted = Gestionnaire de copie de Windows rétabli
settings-context-menu-hint = Enregistre ou supprime le menu contextuel et le gestionnaire de copie de Freally dans le système (par utilisateur, sans admin).
paste-chooser-title = Copier-coller
first-run-copy-later = Freally démarre avec Windows pour pouvoir les intercepter. Vous pourrez le changer plus tard dans Paramètres → Shell.
first-run-copy-ask-hint = Choisir l’Explorateur Windows ou Freally File Manager à chaque collage
first-run-copy-ask = Me demander à chaque fois
first-run-copy-freally-hint = En faire le gestionnaire de copie par défaut : chaque collage et glisser copie avec Freally
first-run-copy-freally = Freally File Manager
first-run-copy-lead = Quand vous collez ou faites glisser des fichiers dans l’Explorateur Windows :
first-run-copy-title = Qui copie les fichiers dans l’Explorateur ?
paste-chooser-moving = Déplacement de { $count } élément(s) vers
paste-chooser-copying = Copie de { $count } élément(s) dans
paste-chooser-close = Fermer
paste-chooser-files = { $count } fichier(s) — choisissez une destination
paste-chooser-system-copy = Explorateur Windows
paste-chooser-system-move = Explorateur Windows
paste-chooser-system-hint = La copie de Windows lui-même
paste-chooser-freally-copy = Freally File Manager
paste-chooser-freally-move = Freally File Manager
paste-chooser-freally-hint = Transfert vérifié octet par octet
settings-paste-engine = Gestionnaire de copie (collages et glisser dans l’Explorateur)
settings-paste-engine-ask = Demander à chaque fois
settings-paste-engine-freally = Freally File Manager (gestionnaire de copie par défaut)
settings-paste-engine-windows = Explorateur Windows
settings-paste-engine-hint = Qui copie ce que vous collez ou faites glisser dans l’Explorateur Windows.
toast-system-paste-done = { $items } élément(s) collé(s)

# FFM-M02 — transactional undo.
undo-title-copy = Annuler la copie — supprimer les fichiers copiés ?
undo-title-move = Annuler le déplacement — remettre les fichiers ?
undo-summary = { $ready } élément(s) sur { $total } peuvent être annulés ; le reste a changé, disparu ou est en conflit.
undo-action-trash = Vers la corbeille
undo-action-move-back = Remettre
undo-status-ready = Prêt
undo-status-skip-missing = Manquant — ignoré
undo-status-skip-changed = Modifié — ignoré
undo-status-conflict = Chemin d'origine occupé
undo-cancel = Annuler
undo-confirm = Annuler { $count } élément(s)
toast-undo-done = Annulation terminée : { $done } faits, { $skipped } ignorés, { $failed } échoués
toast-undo-nothing = Rien à annuler
history-undo = Annuler
history-undo-hint = Inverse ce travail : les fichiers copiés vont à la corbeille, les fichiers déplacés retournent à leur emplacement d'origine

# FFM-M03 — trash-aware delete.
menu-trash-source = Supprimer la source vers la corbeille
trash-confirm = Envoyer à la corbeille ?
{ $path }
toast-trash-done = Déplacé vers la corbeille : { $trashed } élément(s), { $failed } échoués
settings-safety-confirm-trash = Confirmer avant de supprimer vers la corbeille
settings-safety-move-to-trash = Envoyer les fichiers source déplacés à la corbeille
settings-safety-move-to-trash-hint = Lors d'un déplacement, envoie la source à la corbeille au lieu de la supprimer — un déplacement récupérable.

# FFM-M04/M05 — eject + keep-awake.
menu-eject-destination = Éjecter le volume de destination
toast-eject-done = Volume éjecté — retrait sûr
toast-eject-failed = Éjection impossible : { $error }
settings-power-keep-awake = Garder l'ordinateur éveillé pendant les tâches
settings-power-keep-awake-hint = Maintient un verrou système (pas de veille ni d'écran de veille) tant qu'une tâche copie.

# FFM-M06 — content-aware collision policies.
collision-policy-skip-identical-else-overwrite = Écraser seulement si le contenu diffère
collision-policy-skip-identical-else-prompt = Ignorer si identique, sinon demander

# FFM-M07 — failed-file ledger + retry.
history-retry-failed = Réessayer les échecs
history-retry-failed-hint = Recopier uniquement les fichiers en échec de cette tâche
history-export-failed = Exporter les échecs
history-export-failed-hint = Enregistrer la liste des fichiers en échec en CSV / TXT / JSON
toast-retry-failed-none = Aucun fichier en échec à réessayer
toast-retry-failed-queued = { $count } fichier(s) en échec remis en file
toast-failed-exported = Liste des échecs exportée

# FFM-M08 — checksum sidecars.
menu-create-checksums = Créer des sommes de contrôle (SHA-256)
toast-checksums-created = Sommes écrites pour { $files } fichier(s)
sidecar-verify-clean-title = Tous les fichiers vérifiés
sidecar-verify-bad-title = Échec de la vérification des sommes
sidecar-verify-summary = { $ok } OK, { $failed } échouées, { $missing } manquantes
sidecar-verify-failed = Différence
sidecar-verify-missing = Manquant
sidecar-verify-close = Fermer

# FFM-M09 — hash inspector + clipboard compare.
footer-hash = Hachage
hash-inspector-title = Inspecteur de hachage
hash-inspector-algo-label = Algorithme
hash-inspector-add-files = Ajouter des fichiers…
hash-inspector-add-folders = Ajouter des dossiers…
hash-inspector-run = Hacher
hash-inspector-hashing = Hachage…
hash-inspector-clear = Effacer
hash-inspector-close = Fermer
hash-inspector-empty = Choisissez des fichiers ou des dossiers, puis hachez-les.
hash-inspector-compare-label = Comparer à une empreinte
hash-inspector-compare-placeholder = Collez une empreinte, une ligne de somme de contrôle ou une ligne SFV
hash-inspector-compare-invalid = Cela ne ressemble pas à une empreinte.
hash-inspector-pair-identical = Les deux fichiers sont identiques
hash-inspector-pair-different = Les deux fichiers diffèrent
hash-inspector-truncated = Affichage des { $rows } premiers fichiers ; le reste de la sélection a été ignoré.

# FFM-M10 — copy-verification certificate export.
history-export-certificate = Certificat
history-export-certificate-hint = Exporter ce travail comme certificat de vérification imprimable HTML / CSV / JSON
certificate-sign-prompt = Signer le certificat avec une clé privée ed25519 ? Annuler l'exporte sans signature.
certificate-key-picker-title = Choisissez la clé de signature ed25519 (PKCS#8 PEM)
toast-certificate-exported = Certificat exporté ({ $files } fichier(s))
toast-certificate-exported-signed = Certificat signé exporté ({ $files } fichier(s))

# FFM-M11 — verify-only re-audit.
footer-reaudit = Revérifier
history-reverify = Revérifier
history-reverify-hint = Recalcule l'empreinte de la source et de la destination de ce travail et signale les écarts (n'écrit rien)
reaudit-title = Audit de vérification seule
reaudit-hint = Recalcule l'empreinte d'une paire source/destination et signale les écarts — n'écrit rien
reaudit-pick-source = Choisissez le dossier source à revérifier
reaudit-pick-destination = Choisissez le dossier de destination à comparer
reaudit-clean-title = Aucun écart — les arborescences correspondent
reaudit-drift-title = Écart détecté
reaudit-summary = { $ok } identiques, { $differs } différents, { $missing } manquants, { $extra } en trop, { $errors } illisibles ({ $algo })
reaudit-status-differs = Différent
reaudit-status-missing = Absent de la destination
reaudit-status-extra = Uniquement dans la destination
reaudit-status-error = Illisible
reaudit-close = Fermer

# FFM-M12 — cross-filesystem filename doctor.
doctor-title = Docteur des noms de fichiers
doctor-summary = { $flagged } nom(s) sur { $scanned } que la destination { $target } ne peut pas accueillir
doctor-issue-reserved-name = Nom de périphérique réservé
doctor-issue-illegal-char = Caractère interdit
doctor-issue-trailing-dot-space = Point ou espace final
doctor-issue-component-too-long = Nom trop long
doctor-issue-path-too-long = Chemin trop long
doctor-issue-case-collision = Collision de casse
doctor-no-rename = Aucun renommage sûr
doctor-apply = Renommer { $count } fichier(s)
doctor-toast-applied = { $renamed } renommé(s), { $failed } en échec

# FFM-M13 — file-list import as a copy source.
action-import-list = Importer une liste…
filelist-title = Importer une liste de fichiers
filelist-hint = Utiliser une liste de chemins TXT / CSV / JSON comme ensemble source du travail
filelist-picker-title = Choisissez une liste de fichiers (TXT / CSV / JSON)
filelist-summary = { $found } fichier(s) trouvé(s), { $missing } introuvable(s)
filelist-missing-header = { $count } chemin(s) de la liste n'existent plus
filelist-preserve-structure = Conserver la structure des dossiers par rapport à une racine
filelist-relative-root-placeholder = Racine relative
filelist-toast-queued = { $files } fichier(s) de la liste mis en file d'attente
filelist-toast-empty = Cette liste ne contenait aucun chemin

# FFM-M14 — preflight / dry-run report export.
preflight-report-action = Exporter le plan
preflight-report-hint = Enregistrer cette simulation en HTML / CSV / JSON avant toute copie
preflight-report-toast = Plan exporté — { $files } fichier(s), { $findings } signalement(s) de nom

# FFM-M15 — damaged-media salvage.
footer-salvage = Récupérer
salvage-title = Récupérer depuis un support endommagé
salvage-hint = Récupère tout ce qui est lisible d'un fichier défaillant, cartographie l'illisible et ne réessaie que les trous la fois suivante
salvage-pick-source = Choisissez le fichier à récupérer
salvage-pick-destination = Où écrire la copie récupérée
salvage-toast-complete = Récupération terminée — { $bytes } octet(s), aucun trou
salvage-toast-gaps = { $bytes } octet(s) récupérés ; { $missing } octet(s) illisibles dans { $gaps } trou(s)

# FFM-M16 — whole-job elevated batch with a consent ledger.
history-elevate-batch = Tout élever
history-elevate-batch-hint = Réessayer tous les chemins de ce travail refusés pour permissions avec un seul consentement
elevate-batch-none = Aucun chemin refusé pour permissions à élever
elevate-batch-confirm = Accorder une élévation pour { $count } chemin(s) ? ({ $skipped } autre(s) échec(s) ne peuvent pas être corrigés par l'élévation.) L'assistant copiera ces chemins :
elevate-batch-toast = Lot élevé — { $copied } copiés, { $failed } en échec

# ===== Build 3 (FFM-M17..M24) =====

# FFM-M23
err-source-changed = Le fichier source a été modifié pendant sa lecture
job-source-changed = Source modifiée pendant la copie
settings-source-stability-label = Si un fichier source change pendant la copie
settings-source-stability-description = Revérifie la taille et la date de chaque source après lecture. La vérification seule ne peut pas le détecter.
settings-source-stability-off = Ne pas vérifier
settings-source-stability-warn = Avertir et marquer le fichier
settings-source-stability-recopy = Copier le fichier à nouveau
settings-source-stability-fail = Marquer le fichier en échec

# FFM-M17
err-schedule-id-invalid = Identifiant de planification invalide
err-schedule-label-invalid = Nom de planification invalide
err-schedule-verb-invalid = Une planification ne peut que copier ou déplacer
err-schedule-trigger-invalid = Heure de planification invalide
err-schedule-too-many = Trop d'exécutions planifiées
err-schedule-install-failed = Le planificateur système a refusé cette planification
err-schedule-remove-failed = Le planificateur système n'a pas pu supprimer cette planification
err-schedule-no-program = Impossible de déterminer l'emplacement de l'application
err-schedule-portable = La planification est indisponible en mode portable
settings-schedules-title = Exécutions planifiées
settings-schedules-empty = Aucune exécution planifiée pour l'instant.
settings-schedule-add = Ajouter une planification
settings-schedule-trigger-hourly = Toutes les heures
settings-schedule-trigger-daily = Tous les jours
settings-schedule-trigger-weekly = Toutes les semaines
settings-schedule-next-run = Prochaine exécution
settings-schedule-missed = Rattraper dès que possible une exécution manquée
settings-schedule-missed-unsupported = Ce système rattrape toujours une exécution manquée au réveil.
settings-schedule-not-installed = Absente du planificateur système

# FFM-M18
err-affinity-too-many = Trop de groupes de files de disque
err-affinity-name-invalid = Nom de groupe invalide
err-affinity-name-duplicate = Un autre groupe porte déjà ce nom
err-affinity-prefixes-invalid = Un groupe nécessite au moins un dossier
err-affinity-workers-invalid = Nombre de processus invalide
settings-affinity-title = Files de disque
settings-affinity-description = Décidez vous-même quelles destinations partagent une file de transfert lorsque la détection de disque se trompe.
settings-affinity-add = Ajouter un groupe
settings-affinity-workers = Processus
settings-affinity-workers-auto = Automatique

# FFM-M19
err-queue-unknown = File inconnue
action-boost = Prioriser
action-clear-boost = Arrêter de prioriser
action-move-to-queue = Déplacer vers la file

# FFM-M20
err-favorite-label-invalid = Nom de favori invalide
err-favorite-kind-invalid = Type de favori invalide
err-favorite-hotkey-invalid = Raccourci invalide
err-favorite-too-many = Trop de favoris
settings-favorites-title = Favoris
settings-favorites-empty = Aucun favori pour l'instant.
settings-favorites-add = Ajouter un favori
favorites-recent-title = Paires récentes
favorites-kind-source = Source
favorites-kind-destination = Destination
favorites-kind-pair = Paire

# FFM-M21
err-shell-portable = L'intégration au shell est indisponible en mode portable
settings-portable-title = Mode portable
settings-portable-active = Le mode portable est actif. Les paramètres, l'historique et les journaux sont stockés dans { $path }.
settings-portable-keychain-warning = Les identifiants cloud sont conservés dans un fichier chiffré sur le lecteur amovible, déverrouillé par une phrase secrète que vous choisissez — ils ne sont pas écrits sur cet ordinateur. Si vous l’oubliez, les identifiants enregistrés sont irrécupérables.

# FFM-M21 — portable credential store (age-encrypted file)
# MT
cloud-error-credentials-locked = Les identifiants cloud sont verrouillés. Déverrouillez le fichier d’identifiants de ce lecteur pour utiliser ce backend.
cloud-error-credentials-bad-passphrase = Cette phrase secrète n’ouvre pas le fichier d’identifiants.
cloud-error-credentials-empty-passphrase = Saisissez une phrase secrète.
cloud-error-credentials-not-portable = Cette installation conserve les identifiants dans le trousseau système ; il n’y a rien à déverrouiller.
portable-credentials-title = Identifiants cloud portables
portable-credentials-unlock-body = Saisissez la phrase secrète qui protège le fichier d’identifiants de ce lecteur.
portable-credentials-create-body = Choisissez une phrase secrète pour protéger les identifiants cloud sur ce lecteur. Elle est irrécupérable en cas d’oubli.
portable-credentials-passphrase-label = Phrase secrète
portable-credentials-unlock-action = Déverrouiller
portable-credentials-lock-action = Verrouiller


# FFM-M24
err-autostart-portable = Le démarrage à l'ouverture de session est indisponible en mode portable
err-autostart-failed = Impossible de modifier le démarrage à l'ouverture de session
settings-autostart-label = Démarrer Freally à l'ouverture de session
settings-autostart-description = Démarre réduit dans la zone de notification afin que l'intégration au shell, les raccourcis, les surveillances et les planifications soient actifs dès l'ouverture de session.
settings-autostart-unavailable-portable = Indisponible en mode portable — une entrée de démarrage pointerait vers ce lecteur amovible.
settings-autostart-unavailable-platform = Le démarrage à l'ouverture de session n'est pas disponible sur ce système.

# ===== Build 3 panel labels =====

action-edit = Modifier
action-remove = Supprimer
action-save = Enregistrer
action-browse = Parcourir…
settings-tab-schedules = Planifications
settings-tab-queues = Files de disque
settings-tab-favorites = Favoris
settings-schedule-name = Nom
settings-schedule-verb = Action
settings-schedule-verb-copy = Copier
settings-schedule-verb-move = Déplacer
settings-schedule-manifest = Liste de fichiers
settings-schedule-destination = Destination
settings-schedule-when = Fréquence
settings-schedule-weekday = Jour de la semaine (0 = dimanche)
settings-schedule-hour = Heure
settings-schedule-minute = Minute
settings-affinity-name = Nom du groupe
settings-affinity-paths = Dossiers
settings-affinity-path-add = Ajouter un dossier…
settings-favorites-name = Nom
settings-favorites-kind = Type
settings-favorites-path = Dossier
settings-favorites-destination = Destination

# FFM-M22 — screen-reader queue announcement
a11y-queue-status = { $running } en cours, { $done } terminés, { $failed } en échec

err-favorite-id-invalid = Identifiant de favori invalide

# Previously hard-coded in the Svelte markup, so they stayed English
# in every locale. Product names (Freally File Manager, PeerJS) and
# the IAM / TRIM / QR / ID initialisms are intentionally untranslated.
remote-account-name = Nom du compte
remote-service-account = Compte de service
remote-client-id = ID client
remote-secret = Secret (clé d'accès / mot de passe / jeton)
remote-job-name = Nom de la tâche
remote-instance-size = Taille de l'instance
remote-iam-role = Rôle / identité IAM
pair-always-connect = Toujours se connecter à l'application mobile
pair-broker-url = URL du broker PeerJS (vide = valeur publique par défaut)
pair-devices-heading = Appareils appairés
pair-onboarding-title = Obtenez l'application mobile compagnon de Freally File Manager
pair-onboarding-loading-qr = Chargement du QR…
sanitize-confirm-backup = Je confirme disposer d'une sauvegarde de toutes les données que je souhaite conserver
sanitize-model-mismatch = Le nom du modèle du disque ne correspond pas.
sanitize-trim-heading = TRIM de l'espace libre
details-avg-speed = Vitesse moyenne
pair-onboarding-body = Suivez depuis votre téléphone les tâches de copie et de déplacement de votre ordinateur via une liaison WebRTC privée : mettez-les en pause, reprenez-les ou annulez-les, et relancez les précédentes. Scannez le QR ci-dessous avec l'appareil photo de votre téléphone pour ouvrir l'URL d'installation dans votre navigateur, puis appuyez sur « Sur l'écran d'accueil » — aucun App Store requis.
pair-onboarding-have-app = J'ai l'application, appairer maintenant
pair-onboarding-later = Plus tard
pair-no-device-warning = La connexion automatique est activée, mais aucun téléphone n'est encore appairé. Installez la PWA mobile Freally File Manager sur votre téléphone (scannez le QR ci-dessous avec l'appareil photo), puis cliquez sur « Démarrer l'appairage » pour que l'ordinateur sache où se connecter.
pair-desktop-peer-id = Peer-id du bureau :
sanitize-probe = Sonder les capacités
sanitize-run = Lancer l'effacement
sanitize-run-trim = Lancer le TRIM de l'espace libre

## The copy handler (2026-11-17)
settings-shell-integration = Intégration au shell
settings-register-copy-handler = Enregistrer le gestionnaire de copie
settings-register-copy-handler-hint = Prendre en charge le glisser-déposer au bouton gauche, ainsi que Copier et Coller dans l’Explorateur.
settings-default-copy-handler = Utiliser Freally File Manager comme gestionnaire de copie par défaut
settings-copy-handler-scroll-lock = Seulement quand Arrêt défil est désactivé
copy-rivals-title = Un autre gestionnaire de copie répond d’abord : { $names }
copy-rivals-lead = Freally File Manager est maintenant votre gestionnaire de copie par défaut, mais celui-ci prend les copies de l’Explorateur avant lui.
copy-rivals-remove = Le retirer, Freally File Manager copie
copy-rivals-remove-hint = { $names } reste installé. Pour qu’il redevienne celui par défaut, réactivez sa propre option. L’Explorateur redémarre pour terminer.
copy-rivals-permission = Windows demande d’abord l’autorisation.
copy-rivals-keep = Pas maintenant
copy-rivals-keep-hint = { $names } peut encore prendre les copies de l’Explorateur en premier.
copy-rivals-working = Retrait en cours. Windows peut demander l’autorisation, puis l’Explorateur redémarre.
copy-rivals-done = Retiré. Freally File Manager fait maintenant les copies de l’Explorateur.
copy-rivals-failed = Impossible de le retirer : { $error }
settings-win11-menu = Premier menu contextuel de Windows 11
settings-win11-menu-hint = Sans cela, les entrées de Freally sont sous « Afficher plus d’options ». L’ajout demande une fois l’autorisation de Windows.
settings-win11-menu-on = Dans le premier menu
settings-win11-menu-off = Sous « Afficher plus d’options »
settings-win11-menu-add = Ajouter
settings-win11-menu-remove = Retirer
settings-win11-menu-failed = Impossible de modifier le menu de Windows 11 : { $error }
settings-jobs-at-once = Tâches simultanées
settings-jobs-at-once-hint = Les autres attendent en file et démarrent dans l’ordre. 0 les lance toutes à la fois.

## The main window (2026-11-17)
history-status-succeeded = Terminé
history-status-failed = Échec
history-status-cancelled = Arrêté
history-status-running = En cours
history-remove = Retirer de l’historique
window-jobs-count = Tâches : { $count }
window-running = En cours
window-jobs-in-line = Tâches en file
window-stop = Arrêter
window-unattended = Sans surveillance
window-unattended-hint = Ne rien demander pendant cette tâche : un fichier déjà présent, ou qui échoue, est ignoré
window-verify-when-done-hint = À la fin de cette tâche, comparer chaque fichier copié à sa source
window-speed-graph = Vitesse de copie dans le temps
window-files-done = Copiés
window-file-progress = Le fichier en cours de copie
window-total-progress = Toute la tâche
window-new-job = Nouvelle tâche
window-restarted = Relancée
window-clear-history = Vider l’historique…
window-clear-history-confirm = Retirer toutes les tâches de l’historique ? Les fichiers restent.
window-tab-files = Liste des fichiers
window-tab-target = Cible
window-tab-options = Options
window-tab-status = État
window-tab-log = Journal
window-job = La tâche
window-source = Source
window-target = Cible
window-no-files = Aucun fichier ajouté
window-no-target = Aucune cible
window-actions = Actions de la tâche
window-copy = Copier…
window-move = Déplacer…
window-test = Tester
window-verify = Vérifier
window-tabs = Vues de la tâche
window-target-browse = Parcourir…
window-target-placeholder = Saisissez ou collez un dossier
window-free = { $size } libres
window-target-star = Garder en favori
window-target-favorites = Favoris et récents
window-target-none = Les favoris et cibles récentes s’affichent ici.
window-target-open = Ouverts dans l’explorateur
window-target-open-none = Aucune fenêtre de dossier ouverte.
window-target-drives = Lecteurs
window-drive-free = { $free } / { $total } libres
window-drive-used = Espace utilisé
window-options-along = Copier aussi
window-options-data = Données
window-options-times = Horodatages
window-options-attributes = Attributs et autorisations
window-options-sparse = Les fichiers creux restent creux
window-options-motw = Marque de téléchargement
window-options-forks = Ressources (forks)
window-options-security = Sécurité
window-options-acl = Listes d’accès (ACL)
window-options-owner = Métadonnées de sécurité
window-options-selinux = Étiquettes SELinux
window-options-transfer = Transfert
window-options-exists = Si un fichier existe
window-options-exists-ask = Me demander
window-options-exists-skip = L’ignorer
window-options-exists-overwrite = L’écraser
window-options-exists-newer = Écraser s’il est plus ancien
window-options-exists-both = Garder les deux
window-options-exists-identical = Ignorer si identique, sinon demander
window-options-hash = Vérifier avec
window-options-hash-off = Pas de vérification
window-options-buffer = Tampon
window-options-threads = Fils
window-options-auto = Auto
window-options-locked = Fichiers verrouillés
window-options-locked-retry = Réessayer
window-options-locked-snapshot = Copier depuis un cliché instantané
window-options-flush = Écrire sur le disque avant de finir
window-options-hint = S’appliquent à la prochaine tâche lancée ici. « Enregistrer par défaut » les applique à toutes.
window-options-save-default = Enregistrer par défaut
window-options-reset-default = Rétablir par défaut
window-options-saved = Enregistré par défaut pour toutes les tâches.
window-files-all = Tous
window-files-copied = Copiés
window-files-skipped = Ignorés
window-files-failed = En échec
window-files-filter = Afficher
window-files-none = Aucun fichier à afficher.
window-files-more = Affichage des { $shown } premiers.
window-status-state = État
window-status-started = Début
window-status-elapsed = Durée
window-status-files = Fichiers
window-status-bytes = Taille
window-status-speed = Vitesse
window-status-left = Temps restant
window-status-error = Dernière erreur
window-status-finished = Fin
window-status-failed = Fichiers en échec
window-status-hash = Vérifié avec
window-status-running = Tâches en cours
window-status-errors = Erreurs
window-log-none = Aucun problème.
window-history-column = Colonne d’historique
window-compact = Vue compacte
window-compact-idle = Aucune copie en cours
window-compact-in-flight = Fichiers en cours
window-compact-none = Aucun fichier en cours
window-compact-expand = Agrandir
paste-chooser-system-mac = Finder
paste-chooser-system-mac-hint = La copie du Finder
paste-chooser-system-linux = Votre gestionnaire de fichiers
paste-chooser-system-linux-hint = La copie du gestionnaire de fichiers

# Asked before an action that cannot be undone (S-68)
snapshot-forget-confirm = Oublier cet instantané ? Il ne pourra plus être restauré.
repo-prune-confirm = Garder les { $n } instantané(s) les plus récents et oublier le reste ? Les instantanés épinglés sont conservés.
repo-key-remove-confirm = Révoquer la clé d’accès « { $name } » ? Elle ne pourra plus ouvrir ce dépôt.
remote-remove-confirm = Retirer le backend « { $name } » et ses identifiants enregistrés ? Les fichiers qui y sont stockés ne sont pas touchés.
backup-source-remove-confirm = Retirer cette source de sauvegarde ? Les instantanés déjà créés restent dans le dépôt.
schedule-remove-confirm = Supprimer cette planification ? Elle est aussi retirée du planificateur de tâches du système.
settings-profile-delete-confirm = Supprimer le profil « { $name } » ?
resume-discard-one-confirm = Ne pas reprendre ce transfert ? Sa progression est abandonnée et il ne pourra plus être repris.
resume-discard-all-confirm = Abandonner tous les transferts interrompus ? Aucun ne pourra plus être repris.

# Settings ▸ Accessibility (2026-12-05)
settings-tab-accessibility = Accessibilité
settings-accessibility-hint = Les couleurs porteuses de sens sont repeintes selon le mode choisi ; chaque sens est aussi donné par un mot ou un signe.
settings-color-vision = Vision des couleurs
settings-color-vision-none = Standard
settings-color-vision-red-green = Rouge-vert
settings-color-vision-blue-yellow = Bleu-jaune
settings-color-vision-mono = Monochrome
settings-contrast = Contraste
settings-contrast-system = Comme le système
settings-contrast-normal = Normal
settings-contrast-high = Élevé
settings-motion = Mouvement
settings-motion-system = Comme le système
settings-motion-on = Réduit
settings-motion-off = Complet
settings-text-size = Taille du texte

# Roadmap 17.5aj — the copy chain: each copy from Explorer its own small panel.
chain-panel = Une copie dans la chaîne de copies
chain-waiting = En attente de son tour sur ce lecteur
chain-copying = Copie en cours
chain-moving = Déplacement en cours
chain-copying-verifying = Copie { $copied } % · Vérification { $verified } %
chain-paused = En pause
chain-done = Terminé
chain-done-problems = Terminé, avec des problèmes à voir
chain-failed = Échec : { $reason }
chain-cancelled = Annulé
chain-files = { $done } sur { $total } fichiers
chain-progress = Progression
chain-move = Déplacer la chaîne (glisser ou touches fléchées)
chain-expand = Afficher dans la fenêtre complète
chain-close = Fermer
chain-cancel = Annuler la copie
chain-show-problems = Voir ce qui n’a pas marché
chain-in-window = Cette copie de la chaîne de copies est affichée ici.
chain-restore = Revenir à la chaîne

# The owner's choices, 2026-12-05: S3, R2, B2 and Google Cloud Storage held (docs/legal-review.md).
remote-kind-held = Indisponible : ce service signe ses requêtes avec une méthode brevetée

# A copy a crash cut short (the owner's choice, 2026-12-05: its re-run finishes it).
status-interrupted = Interrompu
history-status-interrupted = Interrompu : relancez-le pour le terminer
