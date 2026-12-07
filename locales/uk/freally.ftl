app-name = Freally File Manager v1.1.0
window-title = Freally File Manager v1.1.0
shred-ssd-advisory = Попередження: цей об'єкт розташований на SSD. Багатопрохідне перезаписування ненадійно очищає флеш-пам'ять, оскільки вирівнювання зносу та надмірне резервування переміщують дані з-під логічної адреси блоку. Для твердотільних носіїв надавайте перевагу ATA SECURE ERASE, NVMe Format із Secure Erase або повному шифруванню диска з відкинутим ключем.

# Global aggregate states (header pill)
state-idle = Очікування
state-copying = Копіювання
state-verifying = Перевірка
job-copying-percent = Копіювання { $percent }
job-verifying-percent = Перевірка { $percent }
job-items-from = { $folder } — елементів: { $count }
state-paused = Призупинено
state-error = Помилка

# Per-job states (row badge)
state-pending = У черзі
state-running = Виконується
state-cancelled = Скасовано
state-succeeded = Готово
state-failed = Збій

# Actions
action-pause = Призупинити
action-resume = Відновити
action-cancel = Скасувати
action-pause-all = Призупинити всі завдання
action-resume-all = Відновити всі завдання
action-cancel-all = Скасувати всі завдання
action-close = Закрити
action-reveal = Показати в папці
action-add-files = Додати файли
action-add-folders = Додати папки

# Phase 13d — activity feed
activity-title = Активність
activity-follow = Автопрокручування
activity-show-label = Показати
activity-show-all = Усі елементи
activity-follow-hint = Тримати файл, що копіюється, на виду
activity-clear = Очистити список активності
activity-empty = Поки що немає активності з файлами.
activity-after-done = Після завершення:
activity-keep-open = Залишити застосунок відкритим
activity-close-app = Закрити застосунок
activity-shutdown = Вимкнути ПК
activity-logoff = Вийти з системи
activity-sleep = Сон

# Phase 14 — preflight free-space dialog
preflight-block-title = Недостатньо місця на призначенні
preflight-warn-title = Мало місця на призначенні
preflight-unknown-title = Не вдалося визначити вільне місце
preflight-unknown-body = Джерело надто велике, щоб швидко оцінити розмір, або том призначення не відповів. Можна продовжити; захист місця рушія акуратно зупинить копіювання, якщо місце закінчиться.
preflight-required = Потрібно
preflight-free = Вільно
preflight-reserve = Резерв
preflight-shortfall = Нестача
preflight-continue = Усе одно продовжити
preflight-pick-subset = Вибрати, що копіювати…
collision-modal-overwrite-older = Перезаписати лише старіші

# Phase 14e — subset picker
subset-title = Виберіть джерела для копіювання
subset-subtitle = Повний вибір не вміщається на призначенні. Позначте елементи, які хочете скопіювати; решта залишиться.
subset-loading = Вимірювання розмірів…
subset-too-large = завеликий для підрахунку
subset-budget = Доступно
subset-remaining = Залишилось
subset-confirm = Копіювати вибране
history-rerun-hint = Повторити це копіювання — повторно скануються всі файли в дереві джерела
history-clear-all = Очистити все
history-clear-all-confirm = Клацніть ще раз для підтвердження
history-clear-all-hint = Видалити кожен рядок історії. Потрібне повторне клацання для підтвердження.
toast-history-cleared = Історію очищено (видалено рядків: { $count })

# Phase 15 — source-list ordering in the drop staging dialog
drop-dialog-sort-label = Порядок:
sort-custom = Власний
sort-name-asc = Назва А → Я (спочатку файли)
sort-name-desc = Назва Я → А (спочатку файли)
sort-size-asc = Розмір від меншого (спочатку файли)
sort-size-desc = Розмір від більшого (спочатку файли)
sort-reorder = Змінити порядок
sort-move-top = Перемістити на початок
sort-move-up = Перемістити вгору
sort-move-down = Перемістити вниз
sort-move-bottom = Перемістити в кінець

# Phase 16 — sort preset names for the Activity list (shorter
# wording than the DropStagingDialog variants; the Activity list
# is files-only so the "(files first)" suffix isn't relevant).
sort-name-asc-simple = Назва А → Я
sort-name-desc-simple = Назва Я → А
sort-size-asc-simple = Розмір від меншого
sort-size-desc-simple = Розмір від більшого
activity-sort-locked = Сортування вимкнено під час копіювання. Призупиніть або дочекайтеся завершення, потім змініть порядок.

# Phase 17 — collision-policy picker in the DropStagingDialog
drop-dialog-collision-label = Якщо файл уже існує:
collision-policy-keep-both = Зберегти обидва (перейменувати нову копію на _2, _3, …)
collision-policy-skip = Пропустити нову копію
collision-policy-overwrite = Перезаписати наявний файл
collision-policy-overwrite-if-newer = Перезаписати лише якщо новіший
collision-policy-prompt = Питати щоразу

# Phase 18 — progress labels on the DropStagingDialog Start button
drop-dialog-busy-checking = Перевірка вільного місця…
drop-dialog-busy-enumerating = Підрахунок файлів…
drop-dialog-busy-starting = Початок копіювання…
toast-enumeration-deferred = Дерево джерела велике — попередній список файлів пропущено; рядки з'являтимуться в міру обробки рушієм.

# Context menu (per-row right-click)
menu-pause = Призупинити
menu-resume = Відновити
menu-cancel = Скасувати
menu-remove = Вилучити з черги
menu-reveal-source = Показати джерело в папці
menu-reveal-destination = Показати призначення в папці

# Header / toolbar
header-eta-label = Орієнтовний час, що залишився
header-toolbar-label = Глобальні елементи керування

# Footer
footer-queued = активних завдань
footer-total-bytes = у процесі
footer-errors = помилок
footer-history = Історія

# Empty state
empty-title = Перетягніть файли або папки для копіювання
empty-hint = Перетягніть елементи у вікно. Ми запитаємо призначення, потім поставимо в чергу одне завдання на кожне джерело.
empty-region-label = Список завдань

# Details drawer
details-drawer-label = Деталі завдання
details-source = Джерело
details-destination = Призначення
details-state = Стан
details-bytes = Байтів
details-files = Файлів
details-speed = Швидкість
details-eta = Час до завершення
details-error = Помилка

# Drop dialog
drop-dialog-title = Перенести перетягнуті елементи
drop-dialog-subtitle = { $count } елемент(ів) готові до перенесення. Виберіть папку призначення, щоб почати.
drop-dialog-mode = Операція
drop-dialog-copy = Копіювати
drop-dialog-move = Перемістити
drop-dialog-pick-destination = Вибрати призначення
drop-dialog-change-destination = Змінити призначення
drop-dialog-start-copy = Почати копіювання
drop-dialog-start-move = Почати переміщення

# ETA placeholders
eta-calculating = обчислення…
eta-unknown = невідомо

# Toast messages
toast-job-done = Перенесення завершено
toast-copy-queued = Копіювання в черзі
toast-move-queued = Переміщення в черзі
toast-error-resolved = Помилку усунено
toast-collision-resolved = Конфлікт усунено
toast-elevated-unavailable = Повтор із підвищеними правами з'явиться у Phase 17 — поки що недоступно
toast-clipboard-files-detected = Файли в буфері обміну — натисніть комбінацію вставлення, щоб скопіювати через Freally File Manager
toast-clipboard-no-files = У буфері обміну немає файлів для вставлення
toast-error-log-exported = Журнал помилок експортовано

# Error modal (Phase 8)
error-modal-title = Перенесення не вдалося
error-modal-retry = Повторити
error-modal-retry-elevated = Повторити з підвищеними правами
error-modal-skip = Пропустити
error-modal-skip-all-kind = Пропустити всі помилки цього типу
error-modal-abort = Перервати все
error-modal-path-label = Шлях
error-modal-code-label = Код
error-drawer-pending-count = Очікують інші помилки
error-drawer-toggle = Згорнути або розгорнути

# Error-kind labels (Phase 8). Source of truth — engine maps each
# `CopyErrorKind` to one of these keys via `localized_key()`.
err-not-found = Файл не знайдено
err-permission-denied = Доступ заборонено
err-disk-full = Диск призначення заповнений
err-interrupted = Операцію перервано
err-verify-failed = Перевірка після копіювання не вдалася
err-path-escape = Шлях відхилено — містить сегменти батьківського каталогу (..) або недопустимі байти
err-path-too-long = Шлях задовгий для Windows (понад 259 символів)
err-path-invalid-encoding = Шлях відхилено — рядок містить недопустимий UTF-8 / символи заміни
err-helper-invalid-json = Привілейований помічник отримав некоректний JSON; запит проігноровано
err-helper-grant-out-of-band = GrantCapabilities має оброблятися циклом виконання помічника, а не stateless-обробником
err-helper-root-proof = Привілейований помічник не зміг довести, що працює від імені root, тому його не було використано
err-randomness-unavailable = Генератор випадкових чисел ОС дав збій; неможливо створити ідентифікатор сеансу
err-sparseness-mismatch = Не вдалося зберегти розріджену структуру на призначенні
err-io-other = Невідома помилка вводу-виводу

# Collision modal (Phase 8)
collision-modal-title = Файл уже існує
collision-modal-overwrite = Перезаписати
collision-modal-overwrite-if-newer = Перезаписати якщо новіший
collision-modal-skip = Пропустити
collision-modal-keep-both = Зберегти обидва
collision-modal-rename = Перейменувати…
collision-modal-apply-to-all = Застосувати до всіх
collision-modal-source = Джерело
collision-modal-destination = Призначення
collision-modal-size = Розмір
collision-modal-modified = Змінено
collision-modal-hash-check = Швидкий хеш (SHA-256)
collision-modal-hash-computing = Обчислення…
collision-modal-hash-identical = Ідентичні
collision-modal-hash-different = Відрізняються
collision-modal-rename-placeholder = Нова назва файлу
collision-modal-confirm-rename = Перейменувати

# Error log drawer (Phase 8)
error-log-title = Журнал помилок
error-log-empty = Помилок не зареєстровано
error-log-export-csv = Експорт CSV
error-log-export-txt = Експорт тексту
error-log-clear = Очистити журнал
error-log-col-time = Час
error-log-col-job = Завдання
error-log-col-path = Шлях
error-log-col-code = Код
error-log-col-message = Повідомлення
error-log-col-resolution = Розв'язання

# History drawer (Phase 9)
history-title = Історія
history-empty = Поки що немає записаних завдань
history-unavailable = Історія копіювання недоступна. Застосунок не зміг відкрити сховище SQLite під час запуску.
history-filter-any = будь-який
history-filter-kind = Тип
history-filter-status = Статус
history-filter-text = Пошук
history-refresh = Оновити
history-export-csv = Експорт CSV
history-purge-30 = Очистити > 30 днів
history-rerun = Повторити
history-detail-open = Деталі
history-detail-title = Деталі завдання
history-detail-empty = Немає записаних елементів
history-col-date = Дата
history-col-kind = Тип
history-col-src = Джерело
history-col-dst = Призначення
history-col-files = Файлів
history-col-size = Розмір
history-col-status = Статус
history-col-duration = Тривалість
history-col-error = Помилка
toast-history-exported = Історію експортовано
toast-history-rerun-queued = Повтор поставлено в чергу

# Totals drawer (Phase 10)
footer-totals = Підсумки
totals-title = Підсумки
totals-loading = Завантаження підсумків…
totals-card-bytes = Усього скопійовано байтів
totals-card-files = Файлів
totals-card-jobs = Завдань
totals-card-avg-rate = Середня пропускна здатність
totals-errors = помилок
totals-spark-title = Останні 30 днів
# MT
totals-window-bytes = Скопійовано
totals-window-busiest = Найзавантаженіший день
totals-kinds-title = За типом
totals-saved-title = Зекономлено часу (орієнтовно)
totals-saved-note = Орієнтовно порівняно з базовим копіюванням того ж обсягу у файловому менеджері.
totals-reset = Скинути статистику
totals-reset-confirm = Це видалить усі збережені завдання й елементи. Продовжити?
totals-reset-confirm-yes = Так, скинути
toast-totals-reset = Статистику скинуто

# Phase 11a — i18n core: surface remaining user-visible strings so
# every string on a main-window screen flows through Fluent.

# Header language switcher (temporary placement — folds into
# Settings → General in Phase 12).
header-language-label = Мова
header-language-title = Змінити мову

# Job-kind labels. History filter, Totals breakdown, and history
# rows all map wire-format `kind` strings to these labels.
kind-copy = Копіювання
kind-move = Переміщення
kind-delete = Видалення
kind-secure-delete = Безпечне видалення
# MT
kind-verify = Перевірка

# History status labels. Distinct from `state-*` because the
# history wire format uses plain `running`/`succeeded`/... rather
# than the live `JobState` enum the queue exposes.
status-running = Виконується
status-succeeded = Успішно
status-failed = Збій
status-cancelled = Скасовано
# Per-item status (not job-level): `ok` / `skipped` are only
# reachable from the history detail view.
status-ok = OK
status-skipped = Пропущено

# History drawer: search field placeholder + purge toast.
history-search-placeholder = /шлях
toast-history-purged = Очищено завдань: { $count } старших за 30 днів

# User-facing command-layer validation errors. The Rust side
# returns these keys when input is missing; the toast layer looks
# them up rather than showing the raw English.
err-source-required = Потрібен щонайменше один шлях джерела.
err-destination-empty = Шлях призначення порожній.
err-source-empty = Шлях джерела порожній.

# Localised duration formatting for the Totals drawer and ETA
# fields. `{ $ms }`, `{ $s }`, `{ $m }`, `{ $h }` are integer
# placeables — the formatter passes pre-computed values in.
duration-lt-1s = < 1 с
duration-ms = { $ms } мс
duration-seconds = { $s } с
duration-minutes-seconds = { $m } хв { $s } с
duration-hours-minutes = { $h } год { $m } хв
duration-zero = 0 с

# Rate unit. Appended to a formatted byte size. Some languages
# render this with a leading space ("Ko/s"); keep it translatable
# even though the SI-derived "/s" is near-universal.
rate-unit-per-second = { $size }/с

# Phase 11b — Settings modal skeleton. Phase 12 expanded this into a
# full six-tab preferences window; the `settings-phase-12-hint` key
# is retired in favour of `settings-tab-profiles` + concrete labels.
settings-title = Налаштування
settings-tab-general = Загальні
settings-tab-appearance = Вигляд
settings-section-language = Мова
settings-phase-12-hint = Більше налаштувань (тема, типові параметри перенесення, алгоритм перевірки, профілі) з'явиться у Phase 12.

# Phase 12 — full Settings window keys. Grouped by tab so the
# human-review pass can pick one section at a time. Every field
# label and every option label that the user will actually read
# has its own key; dynamic wire values (enum discriminants like
# "auto" / "prefer") stay untranslated on the wire.

settings-loading = Завантаження налаштувань…
settings-tab-transfer = Перенесення
settings-tab-filters = Фільтри
settings-tab-shell = Оболонка
settings-tab-advanced = Додатково
settings-tab-updater = Оновлення
settings-tab-profiles = Профілі

# Opt-in anonymous bug reporting (Havoc standard)
# MT
settings-tab-bugreport = Повідомити про помилку

# Phase 51 — end-to-end encrypted collaboration
# MT
settings-tab-collab = Спільна робота
collab-intro = Спільні файли шифруються так, щоб відкрити їх могли лише перелічені тут люди. У кожного свій ключ; спільного пароля немає.
collab-forward-only = Вилучення змінює, хто зможе відкривати файли, зашифровані після цього. Уже прочитані файли повернути不 можна.
collab-members = Учасники
collab-none = Ще нікого не додано.
collab-label = Ім’я
collab-recipient = Його відкритий ключ
collab-add = Додати
collab-remove = Вилучити
collab-remove-confirm = Видалити { $name }? Уже доступні файли лишаться в нього; файли, запечатані відтепер, його виключать.
collab-generate = Створити ключ для учасника
collab-identity-once = Скопіюйте зараз — показується один раз і це єдиний спосіб відкрити спільні файли:
collab-files-heading = Файли команди
collab-files-hint = Запечатайте файл, щоб його міг відкрити кожен учасник, або відкрийте запечатаний для вас файл виданим вам секретом.
collab-encrypt-file = Зашифрувати файл для команди…
collab-your-secret = Ваш секрет особи
collab-decrypt-file = Розшифрувати файл…
toast-collab-encrypted = Файл зашифровано для команди
toast-collab-decrypted = Файл розшифровано
collab-sas-label = Код підтвердження
collab-sas-hint = Прочитайте код уголос співрозмовнику. Якщо коди збігаються, у вас справжні ключі одне одного.

# Phase 53 — optional decoded video frames (user-supplied ffmpeg)
# MT
merge-heading = Попередній перегляд відео
merge-compare-title = Порівняти дві версії
merge-compare-open = Порівняти
merge-compare-reading = Читання обох версій…
merge-compare-none = Для цього типу файлу немає попереднього перегляду.
merge-compare-existing = Уже є
merge-compare-incoming = Вхідний
merge-compare-file = Файл зараз
merge-compare-kept = Копія, збережена поруч
merge-image-blend = Змішати
merge-image-changes = Зміни
merge-image-stats = Змінилося { $changed } пікселів ({ $width } × { $height }).
merge-psd-same = Жоден шар не змінився.
merge-psd-added = Додано
merge-psd-removed = Вилучено
merge-psd-repainted = Перемальовано
merge-psd-visibility-changed = Показано або сховано
merge-psd-undecodable = Не вдалося порівняти
merge-audio-wave = { $side }: форма хвилі, { $seconds }
merge-audio-same = Семпли ідентичні.
merge-audio-differs = Відрізняються: { $delta } за довжиною, { $loudness } за середньою гучністю.
merge-video-reencode = Та сама довжина й розмір, інші байти: імовірно, перекодовано.
merge-video-differs = Довжини відрізняються на { $delta }.
merge-video-ffmpeg-off = Увімкніть попередній перегляд відео в Налаштування → Співпраця, щоб побачити кадри.
merge-pdf-pages = Сторінки: { $delta }
merge-pdf-resized = Змінено розмір сторінок: { $pages }
merge-pdf-rotated = Повернуто сторінки: { $pages }
merge-ffmpeg-hint = Freally може показувати кадри з відео під час порівняння. Для цього потрібен ffmpeg, який не входить у комплект — встановіть його самі, і Freally його використає. Решта працює й без нього.
merge-ffmpeg-enable = Використовувати ffmpeg для кадрів
merge-ffmpeg-path = Шлях до ffmpeg (порожньо — шукати в PATH)
merge-ffmpeg-found = Знайдено
merge-ffmpeg-missing = ffmpeg не знайдено. Порівняння відео все одно працює: замість кадрів показує тривалість, розмір і доріжки.
merge-ffmpeg-disabled = Кадри відео вимкнено. Увімкніть ffmpeg у налаштуваннях, щоб порівнювати зображення.

collab-revoked = Вилучені
collab-no-roster = Списку людей ще немає. Додайте когось, перш ніж ділитися файлами.
collab-admin-key-corrupt = Не вдалося прочитати збережений ключ адміністратора. Можливо, його пошкоджено.

bugreport-intro = Звіти анонімні й ніколи не надсилаються автоматично. Ви самі обираєте вміст і натискаєте «Надіслати» — у нас немає сервера.
bugreport-picture-ready = Зображення цього вікна є в буфері обміну. Коли задача або лист відкриються, натисніть Ctrl+V (Cmd+V на Mac) у тексті, щоб додати його.
bugreport-pending = Очікує звіт про збій із попереднього запуску.
bugreport-description-label = Що сталося?
bugreport-include-crash = Додати звіт про збій
bugreport-preview-label = Показати, що саме буде надіслано
bugreport-send-github = Відкрити issue на GitHub
bugreport-send-gmail = Відкрити Gmail
bugreport-send-email = Відкрити поштову програму
bugreport-dismiss-crash = Відхилити звіт про збій
bugreport-simulate = Змоделювати звіт про збій


# General tab additions
settings-section-theme = Тема
# MT
settings-interface-sounds = Звуки інтерфейсу
# MT
settings-interface-sounds-volume = Гучність звуків інтерфейсу
settings-theme-auto = Авто
settings-theme-light = Світла
settings-theme-dark = Темна
settings-start-with-os = Запускати під час старту системи
settings-single-instance = Єдиний запущений екземпляр
settings-minimize-to-tray = Згортати в трей під час закриття
settings-error-display-mode = Стиль сповіщення про помилки
settings-error-display-modal = Модальне (блокує застосунок)
settings-error-display-drawer = Панель (не блокує)
settings-error-display-mode-hint = Модальне зупиняє чергу, доки ви не вирішите. Панель не зупиняє чергу й дає змогу розбирати помилки в кутку.
settings-paste-shortcut = Вставляти файли глобальною комбінацією
settings-paste-shortcut-combo = Комбінація клавіш
settings-paste-shortcut-hint = Натисніть цю комбінацію будь-де в системі, щоб вставити файли, скопійовані з Explorer / Finder / Files, через Freally File Manager. CmdOrCtrl відповідає Cmd на macOS, Ctrl на Windows / Linux.
settings-clipboard-watcher = Стежити за буфером обміну на копійовані файли
settings-clipboard-watcher-hint = Показувати сповіщення, коли в буфері обміну з'являються URL-адреси файлів, натякаючи, що можна вставити через Freally File Manager. Опитує кожні 500 мс, коли ввімкнено.

# Transfer tab
settings-buffer-size = Розмір буфера
settings-verify = Перевіряти після копіювання
settings-verify-off = Вимкнено
settings-concurrency = Паралелізм
settings-concurrency-auto = Авто
settings-reflink = Reflink / швидкі шляхи
settings-reflink-prefer = Надавати перевагу
settings-reflink-avoid = Уникати reflink
settings-reflink-disabled = Завжди використовувати асинхронний рушій
settings-fsync-on-close = Синхронізувати на диск під час закриття (повільніше, безпечніше)
settings-preserve-timestamps = Зберігати позначки часу
settings-preserve-permissions = Зберігати дозволи
settings-preserve-acls = Зберігати ACL
settings-preserve-sparseness = Зберігати розріджені файли
settings-preserve-sparseness-hint = Копіювати лише виділені екстенти розріджених файлів (диски ВМ, файли баз даних), щоб призначення мало той самий розмір на диску, що й джерело.
settings-force-parallel-chunks = Паралельне багатоблокове копіювання (лише RAID / масиви)
settings-force-parallel-chunks-hint = Розбиває кожне велике копіювання на паралельні блоки. Корисно лише для черезсмугових/RAID/мережевих призначень; СПОВІЛЬНЮЄ одиночний SSD/NVMe (-25%…-76%). Залиште вимкненим, якщо призначення не є масивом із кількох дисків.

# Shell tab
settings-context-menu = Увімкнути пункти контекстного меню оболонки
settings-intercept-copy = Перехоплювати типовий обробник копіювання (Windows)
settings-intercept-copy-hint = Коли ввімкнено, Ctrl+C / Ctrl+V у Explorer проходять через Freally File Manager. Реєстрація з'явиться у Phase 14.
settings-notify-completion = Сповіщати про завершення завдання
notice-job-done-title = Перенесення завершено
notice-job-done-body = { $name }: файлів: { $files }, { $size }
notice-job-failed-title = Передавання не вдалося
notice-job-failed-body = { $name }: { $error }


# Advanced tab
settings-log-level = Рівень журналювання
settings-applies-next-start = Набуде чинності під час наступного запуску застосунку.
settings-log-off = Вимкнено
settings-telemetry = Телеметрія
settings-telemetry-never = Ніколи — жодного зв'язку із сервером за будь-якого рівня журналювання
settings-error-policy = Типова політика помилок
settings-error-policy-ask = Питати
settings-error-policy-skip = Пропускати
settings-error-policy-retry = Повторювати з відкатом
settings-error-policy-abort = Переривати за першого збою
settings-history-retention = Зберігання історії (днів)
settings-history-retention-hint = 0 = зберігати назавжди. Будь-яке інше значення автоматично очищає старіші завдання під час запуску.
settings-database-path = Шлях до бази даних
settings-database-path-default = (типово — каталог даних ОС)
settings-reset-all = Скинути до типових
settings-ok = OK
settings-apply = Застосувати
settings-restore-defaults = Відновити типові
settings-unsaved-changes = незбережені зміни
settings-reset-confirm = Скинути всі налаштування до типових? Профілі не зачіпаються.

# Profiles tab
settings-profiles-hint = Збережіть поточні налаштування під назвою; завантажте їх пізніше, щоб повернутися, не торкаючись окремих параметрів.
settings-profile-name-placeholder = Назва профілю
settings-profile-save = Зберегти
settings-profile-import = Імпорт…
settings-profile-load = Завантажити
settings-profile-export = Експорт…
settings-profile-delete = Видалити
settings-profile-empty = Поки що немає збережених профілів.
settings-profile-import-prompt = Назва для імпортованого профілю:

# Toasts driven by Phase 12 profile actions
toast-settings-reset = Налаштування скинуто
toast-profile-saved = Профіль збережено
toast-profile-loaded = Профіль завантажено
toast-profile-exported = Профіль експортовано
toast-profile-imported = Профіль імпортовано

# Phase 14a — enumeration-time filters
settings-filters-hint = Пропускайте файли під час переліку, щоб рушій навіть не відкривав їх. Включення стосуються лише файлів; виключення також відсікають відповідні каталоги.
settings-filters-enabled = Увімкнути фільтри для копіювання дерев
settings-filters-include-globs = Включити шаблони
settings-filters-include-globs-placeholder = **/*.txt
settings-filters-include-globs-hint = Один шаблон на рядок. Коли непорожньо, файл має відповідати хоча б одному включенню, щоб уціліти. У каталоги завжди заходимо.
settings-filters-exclude-globs = Виключити шаблони
settings-filters-exclude-globs-placeholder = **/node_modules
settings-filters-exclude-globs-hint = Один шаблон на рядок. Збіги відсікають усе піддерево для каталогів; відповідні файли пропускаються.
settings-filters-size-range = Діапазон розміру файлу
settings-filters-min-size-bytes = Мінімальний розмір (байтів, порожньо = без нижньої межі)
settings-filters-max-size-bytes = Максимальний розмір (байтів, порожньо = без верхньої межі)
settings-filters-date-range = Діапазон часу зміни
settings-filters-min-mtime = Змінено в цей день або пізніше
settings-filters-max-mtime = Змінено в цей день або раніше
settings-filters-attributes = Біти атрибутів
settings-filters-skip-hidden = Пропускати приховані файли / папки
settings-filters-skip-system = Пропускати системні файли (лише Windows)
settings-filters-skip-readonly = Пропускати файли лише для читання

# Phase 15 — auto-update
settings-updater-hint = Freally File Manager перевіряє підписані оновлення не частіше ніж раз на день. Оновлення встановлюються під час наступного виходу із застосунку.
settings-updater-auto-check = Перевіряти оновлення під час запуску
settings-updater-channel = Канал випуску
settings-updater-channel-stable = Стабільний
settings-updater-channel-beta = Бета (попередній випуск)
settings-updater-last-check = Остання перевірка
settings-updater-last-never = Ніколи
settings-updater-check-now = Перевірити оновлення зараз
settings-updater-checking = Перевірка…
settings-updater-available = Доступне оновлення
settings-updater-up-to-date = У вас найновіший випуск.
settings-updater-dismiss = Пропустити цю версію
settings-updater-dismissed = Пропущено
toast-update-available = Доступна новіша версія
toast-update-up-to-date = У вас уже найновіша версія

# Phase 19a — disk-backed file enumeration (a scan database on disk)
scan-progress-title = Сканування…
scan-progress-stats = { $files } файлів · { $bytes } опрацьовано
scan-pause-button = Призупинити сканування
scan-resume-button = Відновити сканування
scan-cancel-button = Скасувати сканування
scan-cancel-confirm = Скасувати сканування та відкинути поступ?
scan-db-header = База даних сканування
scan-db-hint = Дискова база даних сканування для завдань на мільйони файлів.
advanced-scan-hash-during = Обчислювати контрольні суми під час сканування
advanced-scan-db-path = Розташування бази даних сканування
advanced-scan-retention-days = Автоматично видаляти завершені сканування через (днів)
advanced-scan-max-keep = Максимум баз даних сканування для зберігання

# Phase 19b — filesystem-snapshot source for locked files.
# A destination too long for Windows, and Windows' own long paths (2026-11-21).
settings-long-paths = Шляхи, задовгі для Windows
settings-long-paths-keep = Лишати довгими
settings-long-paths-shorten = Скорочувати назву файлу, щоб вмістилася
settings-long-paths-skip = Пропускати файл і повідомляти причину
settings-long-paths-hint = Понад 259 символів. Freally копіює шлях будь-якої довжини; програми, що не читають довгі шляхи (зокрема Провідник, якщо довгі шляхи Windows вимкнено), не зможуть його відкрити. Під час скорочення зберігаються початок назви та розширення.
settings-windows-long-paths = Довгі шляхи Windows
settings-windows-long-paths-on = Увімкнено
settings-windows-long-paths-off = Вимкнено
settings-windows-long-paths-turn-on = Увімкнути…
settings-windows-long-paths-hint = Один параметр для всього комп’ютера: коли він увімкнений, програми, що читають довгі шляхи, можуть їх відкривати. Windows один раз попросить дозволу.
settings-windows-long-paths-failed = Довгі шляхи Windows не увімкнено: { $error }
settings-on-locked = Коли файл заблоковано
settings-on-locked-ask = Питати першого разу
settings-on-locked-retry = Коротко повторити, потім показати помилку
settings-on-locked-skip = Пропустити заблокований файл
settings-on-locked-snapshot = Використати знімок файлової системи
settings-on-locked-hint = Усуває помилки «файл використовується іншим процесом». Freally File Manager робить знімок тому джерела (VSS на Windows, ZFS/Btrfs на Linux, APFS на macOS) і читає з копії знімка.
settings-conflict-profiles-heading = Профілі конфліктів
settings-conflict-profiles-hint = Профіль, збережений у вікні конфліктів, розв’язує конфлікти за своїми правилами. Вибраний тут застосовується до кожного нового завдання.
settings-conflict-profiles-none = Немає: питати про кожен конфлікт
settings-conflict-profiles-empty = Профілів ще немає. Збережіть профіль у вікні конфліктів.
settings-conflict-profiles-delete = Видалити профіль { $name }
settings-conflict-profiles-delete-confirm = Видалити профіль конфліктів «{ $name }»?
snapshot-prompt-title = Цей файл використовується іншим процесом
snapshot-prompt-body = Інша програма тримає { $path } відкритим для ексклюзивного запису. Виберіть, як Freally File Manager має поводитися з цим та подібними файлами на тому ж томі.
snapshot-source-active = 📷 Читання зі знімка { $kind } тому { $volume }
snapshot-create-failed = Не вдалося створити знімок тому джерела
snapshot-vss-needs-elevation = Читання зі знімка VSS потребує прав адміністратора. Freally File Manager попросить дозвіл.
snapshot-cleanup-failed = Помічник знімків повідомив про збій очищення — на томі може залишитися тіньова копія.

# Phase 20 — durable resume journal.
resume-prompt-title = Відновити попередні перенесення?
resume-prompt-body = Freally File Manager виявив { $count } незавершене(их) перенесення з попереднього сеансу. Виберіть, що робити з кожним.
resume-prompt-resume = Відновити
resume-prompt-resume-all = Відновити всі
resume-discard-one = Не відновлювати
resume-discard-all = Відкинути всі
resume-aborted-hash-mismatch = Перші { $offset } байтів призначення не збігаються з джерелом — починаємо спочатку.
settings-auto-resume = Автоматично відновлювати перервані завдання без запиту
settings-auto-resume-hint = Пропускати запит про відновлення під час запуску й тихо ставити в чергу кожне незавершене завдання. Типово вимкнено.

# Phase 21 — bandwidth shaping (GCRA token bucket + schedule + auto-throttle).
settings-tab-network = Мережа
settings-network-hint = Обмежте швидкість перенесення, щоб решта мережі залишалася придатною для використання. Застосовуйте глобально, дотримуйтеся щоденного розкладу або реагуйте автоматично на лімітований Wi-Fi / батарею / мобільне з'єднання.
settings-network-mode = Обмеження пропускної здатності
settings-network-mode-off = Вимкнено (без обмеження)
settings-network-mode-fixed = Фіксоване значення
settings-network-mode-schedule = За розкладом
settings-network-cap-mbps = Обмеження (МБ/с)
settings-network-schedule = Розклад (формат rclone)
settings-network-schedule-hint = Розділені пробілами межі HH:MM,швидкість плюс необов'язкові правила днів Mon-Fri,швидкість. Швидкості: 512k, 10M, 2G, off, unlimited. Приклад: 08:00,512k 18:00,10M Sat-Sun,unlimited.
settings-network-schedule-valid = Прочитано правил: { $count }.
settings-network-schedule-invalid = Поки не розклад: { $error }
settings-network-auto-header = Автообмеження
settings-network-auto-metered = На лімітованому Wi-Fi
settings-network-auto-battery = Від батареї
settings-network-auto-cellular = На мобільному з'єднанні
settings-network-auto-unchanged = Не перевизначати
settings-network-auto-pause = Призупинити перенесення
settings-network-auto-cap = Обмежити до фіксованого значення
shape-badge-paused = призупинено
shape-badge-tooltip = Обмеження пропускної здатності активне — клацніть, щоб відкрити Налаштування → Мережа
shape-badge-source-schedule = за розкладом
shape-badge-source-metered = лімітоване
shape-badge-source-battery = від батареї
shape-badge-source-cellular = мобільне
shape-badge-source-settings = активне
shape-error-schedule-invalid = Формат розкладу недійсний: { $message }

# Phase 22 — aggregate conflict dialog v2 (thumbnails, per-pattern
# rules, and reusable conflict profiles). Every key below is user-
# visible text in the `ConflictBatchModal.svelte` component.
conflict-batch-title = { $count } конфліктів файлів у { $jobname }
conflict-batch-state-pending = Очікує
conflict-batch-state-resolved = Розв'язано
conflict-batch-action-overwrite = Перезаписати
conflict-batch-action-skip = Пропустити
conflict-batch-action-keep-both = Зберегти обидва
conflict-batch-action-newer-wins = Перемагає новіший
conflict-batch-action-larger-wins = Перемагає більший
conflict-batch-bulk-apply-selected = Застосувати до вибраних
conflict-batch-bulk-apply-extension = Застосувати до всіх із цим розширенням
conflict-batch-bulk-apply-glob = Застосувати за шаблоном…
conflict-batch-bulk-apply-remaining = Застосувати до всіх решти
conflict-batch-bulk-glob-placeholder = напр. **/*.tmp
conflict-batch-save-profile = Зберегти ці правила як профіль…
conflict-batch-profile-placeholder = Назва профілю
conflict-batch-matched-rule = за правилом '{ $rule }' → { $action }
conflict-batch-empty = Усі конфлікти розв'язано
conflict-batch-source-vs-destination = Джерело проти призначення
conflict-batch-source-label = Джерело
conflict-batch-destination-label = Призначення
conflict-batch-size-label = Розмір
conflict-batch-modified-label = Змінено
conflict-batch-close = Закрити
conflict-batch-profile-saved = Профіль конфліктів збережено

# Phase 23 — sparse-file preservation. The toast fires once per
# destination volume when the filesystem can't preserve holes; the
# warning line is surfaced in the job detail drawer so the user knows
# the dst is larger on disk than the source was.
sparse-not-supported-title = Призначення заповнює розріджені файли
sparse-not-supported-body = { $dst_fs } не підтримує розріджені файли. Порожнини в джерелі записано нулями, тому призначення займає більше місця на диску.
# A move into a folder already there leaves the source folders it emptied (Apple's US 8,694,550; the owner's choice, 2026-12-07).
move-folders-kept = Спорожнілі вихідні папки залишено на місці: { $count }, у { $path }. Видаліть їх, коли вони більше не знадобляться.
sparse-warning-densified = Розріджену структуру збережено: скопійовано лише виділені екстенти.
sparse-warning-mismatch = Невідповідність розрідженої структури — призначення може бути більшим, ніж очікувалося.

# Phase 24 — security-metadata preservation. The Mark-of-the-Web
# (Zone.Identifier ADS) toggle is security-sensitive: turning it off
# lets a downloaded executable shed its SmartScreen / Office Protected
# View flag on copy, which is why the tooltip carries an explicit
# warning. AppleDouble fallback emits `._<filename>` sidecars on
# destination filesystems that can't hold the foreign metadata.
settings-preserve-security-metadata = Зберігати метадані безпеки
settings-preserve-security-metadata-hint = Захоплювати й повторно застосовувати позасмугові потоки метаданих (NTFS ADS / xattrs / POSIX ACL / контексти SELinux / можливості файлів Linux / гілки ресурсів macOS) під час кожного копіювання.
settings-preserve-motw = Зберігати Mark-of-the-Web (позначку «завантажено з інтернету»)
settings-preserve-motw-hint = Критично для безпеки. SmartScreen та Office Protected View використовують цей потік, щоб попереджати про файли, завантажені з інтернету. Вимкнення дає змогу завантаженому виконуваному файлу скинути позначку походження під час копіювання й обійти захист операційної системи.
settings-preserve-posix-acls = Зберігати POSIX ACL та розширені атрибути
settings-preserve-posix-acls-hint = Переносити xattrs user.* / system.* / trusted.* та списки контролю доступу POSIX під час копіювання.
settings-preserve-selinux = Зберігати контексти SELinux
settings-preserve-selinux-hint = Переносити мітку security.selinux під час копіювання, щоб демони під політиками MAC і далі мали доступ до файлу.
settings-preserve-resource-forks = Зберігати гілки ресурсів macOS та інформацію Finder
settings-preserve-resource-forks-hint = Переносити застарілу гілку ресурсів та FinderInfo (кольорові теги, метадані Carbon) під час копіювання.
settings-appledouble-fallback = Використовувати супутній файл AppleDouble на несумісних файлових системах
meta-translated-to-appledouble = Сторонні метадані збережено в супутньому файлі AppleDouble (._{ $ext })

# Phase 25 — two-way sync with vector-clock conflict detection.
# The drawer lists configured sync pairs; each pair runs an
# independent reconciliation round against a per-pair `.freally-sync.db`
# state store. Concurrent edits from a common ancestor surface as
# conflicts rather than silent overwrites; the losing side's content
# is preserved as `name.sync-conflict-YYYYMMDD-HHMMSS-<host>.ext`.
footer-sync = Синхронізація
sync-drawer-title = Двостороння синхронізація
sync-drawer-hint = Тримайте дві папки синхронізованими без тихих перезаписів. Одночасні зміни постають як конфлікти, які можна розв'язати.
sync-add-pair = Додати пару
sync-add-cancel = Скасувати
sync-refresh = Оновити
sync-add-save = Зберегти пару
sync-add-saving = Збереження…
sync-add-missing-fields = Мітка, лівий шлях та правий шлях обов'язкові.
sync-remove-confirm = Вилучити цю пару синхронізації? База даних стану зберігається; папки не зачіпаються.
sync-field-label = Мітка
sync-field-label-placeholder = напр. Документи ↔ NAS
sync-field-left = Ліва папка
sync-field-left-placeholder = Виберіть або вставте абсолютний шлях
sync-field-right = Права папка
sync-field-right-placeholder = Виберіть або вставте абсолютний шлях
sync-field-mode = Режим
sync-mode-two-way = Двосторонній
sync-mode-mirror-left-to-right = Дзеркало (ліворуч → праворуч)
sync-mode-mirror-right-to-left = Дзеркало (праворуч → ліворуч)
sync-mode-contribute-left-to-right = Внесок (ліворуч → праворуч, без видалень)
sync-no-pairs = Поки що не налаштовано пар синхронізації. Клацніть «Додати пару», щоб почати.
sync-loading = Завантаження налаштованих пар…
sync-never-run = Ніколи не запускалося
sync-running = Виконується
sync-reading = Читання тек…
sync-progress = { $done } з { $total } файлів
sync-run-now = Запустити зараз
sync-cancel = Скасувати
sync-remove-pair = Вилучити
sync-view-conflicts = Переглянути конфлікти ({ $count })
sync-conflicts-heading = Конфлікти
sync-no-conflicts = Немає конфліктів з останнього запуску.
sync-winner = Переможець
sync-side-left-to-right = ліворуч
sync-side-right-to-left = праворуч
sync-conflict-kind-concurrent-write = Одночасна зміна
sync-conflict-kind-delete-edit = Видалення ↔ зміна
sync-conflict-kind-add-add = Додано з обох сторін
sync-conflict-kind-corrupt-equal = Вміст розійшовся без нового запису
sync-resolve-keep-left = Зберегти лівий
sync-resolve-keep-right = Зберегти правий
sync-resolve-keep-both = Зберегти обидва
sync-pause = Пауза
sync-resume = Продовжити
sync-engine-tri-tree = Тридеревний рушій конфліктів
sync-engine-tri-tree-hint = Вирішує кожен конфлікт за обома сторонами та їхнім останнім спільним станом. Діє з наступного запуску кожної пари.
sync-error-prefix = Помилка синхронізації

# Phase 26 — real-time mirror watcher. "Live mirror" starts a
# filesystem watcher on the pair's left side; every debounced event
# triggers a re-sync. The watcher filters vim swap files / Office
# lock files / atomic-save temp names so one logical save becomes
# exactly one sync round.
live-mirror-start = Запустити живе дзеркало
live-mirror-stop = Зупинити живе дзеркало
live-mirror-watching = Спостереження
live-mirror-toggle-hint = Автоматично пересинхронізовувати за кожної виявленої зміни у файловій системі. Один фоновий потік на активну пару.
watch-event-prefix = Зміна файлу
watch-overflow-recovered = Буфер спостерігача переповнився; повторний перелік для відновлення

# Phase 27 — content-defined chunk store. Enables delta-resume (a
# retry only re-writes chunks that actually changed) and same-job
# dedup (files sharing content blocks store those blocks once). The
# store is disk-backed under `<data-dir>/chunks/` by default and is
# the foundation for the Phase 49–51 moonshot repository phases.
chunk-store-section = Сховище фрагментів
chunk-store-enable = Увімкнути сховище фрагментів (дельта-відновлення й дедуплікація)
chunk-store-enable-hint = Розбиває кожен скопійований файл за вмістом (FastCDC) і зберігає фрагменти з адресацією за вмістом. Повтори переписують лише змінені фрагменти; файли зі спільним вмістом дедуплікуються автоматично.
chunk-store-location = Розташування сховища фрагментів
chunk-store-max-size = Максимальний розмір сховища фрагментів
chunk-store-prune = Видаляти фрагменти, старші за (днів)
chunk-store-savings = Зекономлено { $gib } ГіБ завдяки дедуплікації фрагментів
chunk-store-disk-usage = Використано { $size } у { $chunks } фрагментах

# Phase 28 — tray-resident Drop Stack. The stack is a persistent list
# of paths gathered from multiple sources (Explorer drag, main-window
# context menu, CLI, drag onto the Drop Stack window) that the user
# can dispatch to a destination in one go.
dropstack-window-title = Drop Stack
dropstack-tray-open = Drop Stack
tray-show = Показати
tray-quit = Вийти
dropstack-empty-title = Drop Stack порожній
dropstack-empty-hint = Перетягніть сюди файли з Explorer, щоб додати їх.
dropstack-add-to-stack = Додати до Drop Stack
dropstack-copy-all-to = Копіювати все до…
dropstack-move-all-to = Перемістити все до…
dropstack-clear = Очистити стек
dropstack-remove-row = Вилучити зі стека
dropstack-path-missing-toast = Перетягнуто { $path } — файл більше не існує.
dropstack-always-on-top = Тримати Drop Stack завжди зверху
dropstack-show-tray-icon = Показувати піктограму Freally File Manager у треї
dropstack-open-on-start = Автоматично відкривати Drop Stack під час запуску застосунку
dropstack-count = { $count } шлях

# Phase 29 — spring-loaded folders + native DnD polish. The Settings
# → General tab carries the knobs; DropTarget / DestinationPicker
# Svelte components use the dropzone-* keys at runtime.
settings-dnd-heading = Перетягування
settings-dnd-spring-load = Автовідкривання папок під час перетягування
settings-dnd-spring-delay = Затримка автовідкривання (мс)
settings-dnd-thumbnails = Показувати ескізи під час перетягування
settings-dnd-invalid-highlight = Підсвічувати недопустимі цілі скидання
dropzone-invalid-title = Недопустима ціль скидання
dropzone-invalid-readonly = Призначення лише для читання
dropzone-picker-title = Виберіть призначення
dropzone-picker-up = Угору
dropzone-picker-path = Поточний шлях
dropzone-picker-root = Корені
dropzone-picker-use-this = Використати цю папку
dropzone-picker-empty = Немає підпапок
dropzone-picker-cancel = Скасувати

# Phase 30 — cross-platform path translation. Settings → Transfer
# exposes these under a "Cross-platform compatibility" subsection.
translate-heading = Кросплатформна сумісність
translate-unicode-label = Нормалізація Unicode
translate-unicode-auto = Автовизначення призначення
translate-unicode-windows = NFC (Windows / Linux)
translate-unicode-macos = Залишити як є (macOS / APFS)
translate-line-endings-label = Перетворювати закінчення рядків для текстових файлів
translate-line-endings-allowlist = Розширення текстових файлів
reserved-name-label = Обробка зарезервованих імен Windows
reserved-name-suffix = Додавати "_" (CON.txt → CON_.txt)
reserved-name-reject = Відхиляти й попереджати
long-path-label = Використовувати префікс довгих шляхів Windows (\\?\) понад 260 символів
long-path-hint = Деякі мережеві ресурси та застарілі інструменти не підтримують простір імен \\?\.

# Phase 31 — power-aware copying. Settings → Power & State tab + the
# header badge that renders "⏸ Paused — Zoom call detected" when the
# runner's power subscriber has paused or capped due to a policy match.
power-heading = Живлення та стан
power-enabled = Увімкнути правила з урахуванням живлення
power-battery-label = Від батареї
power-metered-label = На лімітованому Wi-Fi
power-cellular-label = На мобільному з'єднанні
power-presentation-label = Під час презентації (Zoom / Teams / Keynote)
power-fullscreen-label = Коли застосунок у повноекранному режимі
power-thermal-label = Коли ЦП троттлиться через нагрів
power-rule-continue = Продовжувати на повній швидкості
power-rule-pause = Призупинити всі завдання
power-rule-cap = Обмежити пропускну здатність
power-rule-cap-percent = Обмежити до відсотка поточної швидкості
power-reason-on-battery = від батареї
power-reason-metered-network = лімітована мережа
power-reason-cellular-network = мобільна мережа
power-reason-presenting = режим презентації
power-reason-fullscreen = повноекранний застосунок
power-reason-thermal-throttling = ЦП троттлиться

# Phase 31b — ambient power badge
# MT
power-badge-paused = Призупинено
power-badge-capped = Обмежено
power-badge-tooltip = Політика живлення обмежує передавання. Відкрийте «Налаштування → Живлення».


# Phase 32 — cloud backend matrix via OpenDAL. Settings → Remotes
# tab + the Add-backend wizard that writes one entry per remote into
# the keychain-backed credential store.
remote-heading = Віддалені бекенди
remote-add = Додати бекенд
remote-list-empty = Не налаштовано віддалених бекендів
remote-test = Перевірити з'єднання
remote-test-success = З'єднання успішне
remote-test-failed = З'єднання не вдалося
remote-remove = Вилучити бекенд
remote-key = Ключ об’єкта в { $name }
remote-key-placeholder = Ключ об’єкта (тека/ім’я.ext)
remote-upload = Надіслати файл…
remote-download = Завантажити…
remote-uploaded = Надіслано: { $key } ({ $size })
remote-downloaded = Отримано: { $key } ({ $size })
remote-transfers-running = Триває передач: { $count }
remote-name-label = Відображувана назва
remote-kind-label = Тип бекенда
remote-save = Зберегти бекенд
remote-cancel = Скасувати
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
backend-local-fs = Локальна файлова система
cloud-config-bucket = Сегмент
cloud-config-region = Регіон
cloud-config-endpoint = URL-адреса кінцевої точки
cloud-config-root = Кореневий шлях
cloud-error-invalid-config = Конфігурація бекенда недійсна
cloud-error-network = Мережева помилка під час звернення до бекенда
cloud-error-not-found = Об'єкт не знайдено за вказаним шляхом
cloud-error-permission = Доступ заборонено віддаленим бекендом
cloud-error-keychain = Не вдалося отримати доступ до сховища ключів ОС
settings-tab-remotes = Віддалені
settings-tab-mobile = Мобільний

# Phase 33 — mount Freally File Manager's chunk store + history archive as a
# read-only filesystem (FUSE / WinFsp). Surfaced by the History tab
# context menu's "Mount snapshot" action + the Settings → Advanced
# "Mount latest on launch" toggle.
mount-heading = Монтувати знімок
mount-action-mount = Монтувати знімок
mount-action-unmount = Демонтувати
mount-status-mounted = Змонтовано в { $path }
mount-error-unsafe-mountpoint = Шлях точки монтування небезпечний
mount-error-mountpoint-not-empty = Точка монтування має бути порожнім каталогом
mount-error-backend-unavailable = Бекенд монтування недоступний у цій системі
mount-error-archive-read = Не вдалося прочитати архів
mount-picker-title = Виберіть каталог точки монтування
mount-toast-mounted = Знімок змонтовано в { $path }
mount-toast-unmounted = Знімок демонтовано
mount-toast-failed = Монтування не вдалося: { $reason }
settings-mount-heading = Монтувати знімки
settings-mount-hint = Надати доступ до архіву історії як до файлової системи лише для читання. Phase 33b підключає потік виконання; ядрові бекенди FUSE/WinFsp з'являться у Phase 33c.
settings-mount-on-launch = Монтувати найновіший знімок під час запуску
settings-mount-on-launch-path = Шлях точки монтування
settings-mount-on-launch-path-placeholder = напр. C:\Mounts\freally

# Phase 34 — enterprise-grade audit log export + WORM (write-once-read-
# many) tamper-resistance. Settings → Advanced → Audit log collects the
# format + destination + rotation + WORM toggle; runtime records job and
# file events into the tamper-evident chain-hashed sink.
settings-audit-heading = Журнал аудиту
settings-audit-hint = Журнал лише для додавання, захищений від підробки, для кожної події завдань і файлів. Формати: CSV, JSON-lines, RFC 5424 Syslog, ArcSight CEF та QRadar LEEF.
settings-audit-enable = Увімкнути журналювання аудиту
settings-audit-format = Формат журналу
settings-audit-format-json-lines = JSON lines (рекомендовано типово)
settings-audit-format-csv = CSV (зручно для таблиць)
settings-audit-format-syslog = Syslog (RFC 5424)
settings-audit-format-cef = CEF (ArcSight)
settings-audit-format-leef = LEEF 2.0 (IBM QRadar)
settings-audit-file-path = Шлях до файлу журналу
settings-audit-file-path-placeholder = напр. C:\ProgramData\Freally\audit.log
settings-audit-max-size = Ротація після (байтів, 0 = ніколи)
settings-audit-worm = Увімкнути режим WORM (write-once-read-many)
settings-audit-worm-hint = Застосовує прапор платформи «лише для додавання» (Linux chattr +a, macOS chflags uappnd, атрибут «лише для читання» Windows) після кожного створення чи ротації. Навіть адміністратор має явно зняти прапор, щоб скоротити журнал.
settings-audit-test-write = Тестовий запис
settings-audit-verify-chain = Перевірити ланцюжок
settings-audit-verify-file = Перевірити інший журнал…
settings-audit-status-writing = Запис у { $path } (поки { $bytes }).
settings-audit-status-closed = Журнал не вдалося відкрити, тож нічого не записується. Перевірте шлях.
toast-audit-test-write-ok = Тестовий запис у журнал аудиту успішний
toast-audit-verify-ok = Ланцюжок аудиту перевірено, цілісність збережена
toast-audit-verify-failed = Перевірка ланцюжка аудиту виявила невідповідності

# Phase 35 — destination encryption via age (X25519 / passphrase /
# SSH) + on-the-fly zstd compression with a per-extension deny
# heuristic. Surfaced through Settings → Transfer → Encryption +
# Compression; engine short-circuits to the crypt pipeline when
# either stage is active.
settings-crypt-heading = Шифрування та стиснення
settings-crypt-status-encrypting = Як збережено: нові копії шифруються для одержувачів: { $count } ({ $kinds }).
settings-crypt-status-not-encrypting = Як збережено: нові копії не шифруються.
settings-crypt-status-compressing = Стиснення на рівні { $level }; { $skipped } типів уже стиснених файлів лишаються як є.
settings-crypt-status-not-compressing = Без стиснення.
settings-crypt-hint = Перетворюйте вміст файлів, перш ніж вони потраплять у призначення. Шифрування використовує формат age; стиснення використовує zstd і може пропускати вже стиснені медіа за розширенням.
settings-crypt-encryption-mode = Шифрування
settings-crypt-encryption-off = Вимкнено
settings-crypt-encryption-passphrase = Парольна фраза (запит на початку копіювання)
settings-crypt-encryption-recipients = Ключі одержувачів з файлу
settings-crypt-encryption-hint = Парольні фрази зберігаються лише в пам'яті на час копіювання. Файли одержувачів містять по одному відкритому ключу age1… або ssh- на рядок.
settings-crypt-recipients-file = Шлях до файлу одержувачів
settings-crypt-recipients-file-placeholder = напр. C:\Users\me\recipients.txt
settings-crypt-compression-mode = Стиснення
settings-crypt-compression-off = Вимкнено
settings-crypt-compression-always = Завжди
settings-crypt-compression-smart = Розумне (пропускати вже стиснені медіа)
settings-crypt-compression-hint = Розумний режим пропускає jpg, mp4, zip, 7z та подібні формати, яким zstd не дає переваг. Режим «Завжди» стискає кожен файл на вибраному рівні.
settings-crypt-compression-level = Рівень zstd (1-22)
settings-crypt-compression-level-hint = Менші числа швидші; більші стискають сильніше. Рівень 3 відповідає типовому значенню CLI zstd.
compress-footer-savings = 💾 { $original } → { $compressed } (зекономлено { $percent }%)
compress-savings-toast = Стиснено на { $percent }% (зекономлено { $bytes })
crypt-toast-recipients-loaded = Завантажено одержувачів шифрування: { $count }
crypt-toast-recipients-error = Не вдалося завантажити одержувачів: { $reason }
crypt-toast-passphrase-required = Шифрування потребує парольної фрази перед початком копіювання
crypt-toast-passphrase-set = Парольну фразу шифрування збережено
crypt-footer-encrypted-badge = 🔒 Зашифровано (age)
crypt-footer-compressed-badge = 📦 Стиснено (zstd)

# Phase 36 — freally CLI surface. Documented exit codes + the
# user-facing strings for plan/apply/verify/config. Help text stays
# in English (engineering accessibility) but error / info / status
# strings are localized so a localized desktop installation surfaces
# CLI errors in the same language as the GUI.
cli-help-tagline = Freally File Manager CLI — побайтово точне копіювання, синхронізація, перевірка та аудит файлів для конвеєрів CI/CD.
cli-help-exit-codes = Коди виходу: 0 успіх, 1 помилка, 2 очікування, 3 конфлікт, 4 збій перевірки, 5 мережа, 6 права, 7 диск повний, 8 скасування, 9 конфігурація.
cli-error-bad-args = copy/move потребує щонайменше одного джерела й призначення
cli-error-unknown-algo = Невідомий алгоритм перевірки: { $algo }
cli-error-missing-spec = --spec обов'язковий для plan/apply
cli-error-spec-parse = Не вдалося розібрати jobspec { $path }: { $reason }
cli-error-spec-empty-sources = Список джерел jobspec порожній
cli-info-shape-recorded = Профіль пропускної здатності "{ $rate }" записано; застосування підключається через freally-shape
cli-info-stub-deferred = { $command } заплановано для подальшого підключення у Phase 36
cli-plan-summary = План: { $actions } дій, { $bytes } байтів; { $already_done } уже на місці
cli-plan-pending = План повідомляє про очікувані дії; запустіть знову з `apply` для виконання
cli-plan-already-done = План повідомляє, що робити нічого (ідемпотентно)
cli-apply-success = Apply завершено без помилок
cli-apply-failed = Apply завершено з однією або кількома помилками
cli-verify-ok = Перевірка успішна: { $algo } { $digest }
cli-verify-failed = Перевірка НЕ ВДАЛАСЯ для { $path } ({ $algo })
cli-config-set = Установлено { $key } = { $value }
cli-config-reset = Скинуто { $key } до типового
cli-config-unknown-key = Невідомий ключ конфігурації: { $key }
cli-completions-emitted = Доповнення оболонки для { $shell } виведено в stdout

# Phase 37 — desktop-side mobile companion. Settings → Mobile panel
# strings + the SAS-confirmation modal + push-notification toasts.
# The actual mobile UI lives in the Phase 37 follow-up Tauri Mobile
# target; the phone displays its own localized SAS prompt.
settings-mobile-heading = Мобільний компаньйон
settings-mobile-hint = Підключіть iPhone або Android-телефон, щоб переглядати історію, запускати збережені профілі та jobspec з Phase 36 й отримувати сповіщення про завершення.
settings-mobile-pair-toggle = Дозволити нові підключення
settings-mobile-pair-active = Сервер підключення активний — відскануйте QR за допомогою мобільного застосунку Freally File Manager
settings-mobile-pair-connecting = A phone is connecting — comparing codes in a moment…
settings-mobile-pair-button = Почати підключення
settings-mobile-revoke-button = Відкликати
settings-mobile-no-pairings = Поки що немає підключених пристроїв
settings-mobile-pair-port = Порт прив'язки (0 = вибрати вільний)
pair-sas-prompt = На обох екранах мають відображатися однакові чотири емодзі. Торкніться «Збігається», якщо вони однакові.
pair-sas-confirm = Збігається
pair-sas-reject = Не збігається — скасувати
pair-toast-success = Підключено до { $device }
pair-toast-failed = Підключення не вдалося: { $reason }
push-toast-sent = Push надіслано на { $device }
push-toast-failed = Push на { $device } не вдалося: { $reason }

# Phase 38 — aggregate destination dedup + reflink fallback ladder.
# Settings → Transfer → Dedup panel + per-job-row badges (⚡
# Reflinked / 🔗 Hardlinked / 🧩 Chunk-shared / 📋 Copied) +
# pre-pass dedup-scan modal.
settings-dedup-heading = Дедуплікація призначення
settings-dedup-hint = Коли джерело й призначення на одному томі, Freally File Manager може клонувати файли на рівні файлової системи замість копіювання байтів. Reflink миттєвий і безпечний; hardlink швидший, але обидві назви спільно використовують стан.
settings-dedup-mode-auto = Авто-драбина (reflink → hardlink → фрагмент → копія)
settings-dedup-mode-reflink-only = Лише reflink
settings-dedup-mode-hardlink-aggressive = Агресивно (reflink + hardlink навіть для записуваних файлів)
settings-dedup-mode-off = Вимкнено (завжди побайтова копія)
settings-dedup-hardlink-policy = Політика hardlink
settings-dedup-prescan = Попередньо сканувати дерево призначення на дублікати вмісту
dedup-badge-reflinked = ⚡ Reflink
dedup-badge-hardlinked = 🔗 Hardlink
dedup-badge-chunk-shared = 🧩 Спільні фрагменти
dedup-badge-copied = 📋 Скопійовано
phase42-paranoid-verify-label = Параноїдальна перевірка
phase42-paranoid-verify-hint = Скидає кешовані сторінки призначення й перечитує з диска, щоб виявити брехню кешу запису та тиху пошкодженість. Приблизно на 50% повільніше за типову перевірку; типово вимкнено.
phase42-sharing-violation-retries-label = Спроби повтору для заблокованих файлів джерела
phase42-sharing-violation-retries-hint = Скільки разів повторювати, коли інший процес тримає файл джерела відкритим з ексклюзивним блокуванням. Відкат подвоюється з кожною спробою (типово 50 мс / 100 мс / 200 мс). Типово 3, як у Robocopy /R:3.
phase42-cloud-placeholder-warning = { $name } — це хмарний файл OneDrive. Його копіювання запустить завантаження — до { $size } через ваше мережеве з'єднання.
phase42-defender-exclusion-hint = Для максимальної пропускної здатності копіювання додайте папку призначення до винятків Microsoft Defender перед масовими перенесеннями. Див. docs/PERFORMANCE_TUNING.md.

# Phase 39 — Browser-accessible recovery UI. Settings → Advanced
# exposes these strings; the recovery server itself renders askama
# templates that always read English — these eight keys are the
# Settings prose the user actually reads in their preferred locale.
settings-recovery-heading = Вебінтерфейс відновлення
settings-recovery-hint = Сторінка в браузері, щоб бачити історію копіювання, коли це вікно не відкривається. Вона просить свій токен.
settings-recovery-running = Працює на порту { $port }.
settings-recovery-stopped = Не працює.
settings-recovery-rotate-confirm = Створити новий токен? Посилання й закладки зі старим перестануть працювати.
settings-recovery-enable = Увімкнути вебінтерфейс відновлення
settings-recovery-bind-address = Адреса прив'язки
settings-recovery-port = Порт (0 = вибрати вільний)
settings-recovery-show-url = Показати URL і токен
settings-recovery-rotate-token = Змінити токен
settings-recovery-allow-non-loopback = Дозволити прив'язку поза loopback
settings-recovery-non-loopback-warning = ПОПЕРЕДЖЕННЯ: увімкнення прив'язки поза loopback відкриває вебінтерфейс відновлення для локальної мережі. Будь-хто, хто дізнається токен, зможе переглядати історію копіювання. Закрийте його через TLS або зворотний проксі, якщо локальна мережа недовірена.

# Phase 40 — SMB compression negotiation + cloud-VM offload helper.
# 6 SMB keys (header badge + Settings prose) + 6 cloud-offload keys
# (Remotes tab wizard for cross-cloud copy templates).
smb-compress-badge = 🗜 SMB-стиснення: { $algo }
smb-compress-badge-tooltip = Мережевий трафік до цього призначення стискається під час передавання (SMB 3.1.1).
smb-compress-toast-saved = Зекономлено { $bytes } у мережі
smb-compress-algo-unknown = невідомий алгоритм
settings-smb-compress-heading = Мережеве стиснення SMB
settings-smb-compress-hint = Автоматично узгоджувати стиснення трафіку SMB 3.1.1 на призначеннях UNC. Безкоштовна перевага на повільних каналах; ігнорується для локальних призначень.
cloud-offload-heading = Помічник розвантаження на хмарну ВМ
cloud-offload-hint = Під час копіювання безпосередньо між двома хмарами згенеруйте шаблон розгортання, що виконує копіювання з крихітної тимчасової ВМ у хмарі — байти ніколи не торкаються мережі вашого ноутбука.
cloud-offload-render-button = Згенерувати шаблон
cloud-offload-copy-clipboard = Копіювати в буфер обміну
cloud-offload-template-format = Формат шаблону
cloud-offload-self-destruct-warning = ВМ автоматично вимикається через { $minutes } хв — підтвердьте роль IAM і регіон перед розгортанням.

# Phase 41 — animated before/after tree-diff preview. The `Preview
# changes` modal renders the rolled-up plan before the engine starts
# work; 14 keys cover the title, the summary header / counts, the
# row-reason labels, and the two action buttons.
preview-modal-title = Попередній перегляд змін
preview-summary-header = Що станеться
preview-category-additions = { $count } додавань
preview-category-replacements = { $count } замін
preview-category-skips = { $count } пропущено
preview-category-conflicts = { $count } конфліктів
preview-category-unchanged = { $count } без змін
preview-bytes-to-transfer = { $bytes } до перенесення
preview-reason-source-newer = Джерело новіше
preview-reason-dest-newer = Призначення новіше — буде пропущено
preview-reason-content-different = Вміст відрізняється
preview-reason-identical = Ідентично джерелу
preview-button-run = Виконати план
preview-button-reduce = Скоротити мій план…

# Phase 42 — perceptual-hash visual-similarity dedup. Eight keys cover
# the pre-copy "looks visually identical" warning + the Settings panel.
perceptual-warn-title = Виглядає візуально ідентичним
perceptual-warn-body = { $name } у призначенні, схоже, збігається із зображенням джерела. Усе одно продовжити копіювання?
perceptual-warn-keep-both = Зберегти обидва
perceptual-warn-skip = Пропустити цей файл
perceptual-warn-overwrite = Усе одно перезаписати
perceptual-settings-heading = Дедуплікація за візуальною схожістю
perceptual-settings-hint = Виявляти візуально ідентичні зображення в призначенні перед їх перезаписом. Хеш перцептивний (розпізнає те саме зображення, пересохранене в іншому форматі), а не побайтово точний.
perceptual-settings-threshold-label = Поріг попередження (нижче = суворіший збіг)

# Phase 42 Part B — per-file rolling versions (Time Machine for any
# destination). 8 keys cover the version-list panel + retention picker.
version-list-heading = Попередні версії
version-list-empty = Немає попередніх версій цього файлу
version-list-restore = Відновити цю версію
version-retention-heading = Зберігати попередні версії під час перезапису
version-retention-none = Зберігати кожну версію назавжди
version-retention-last-n = Зберігати останні { $n } версій
version-retention-older-than-days = Видаляти версії, старші за { $days } днів
version-retention-gfs = Щогодинно { $h } · щодня { $d } · щотижня { $w } · щомісяця { $m }

# Phase 43 — forensic chain-of-custody manifests + BLAKE3 verified
# streaming. 14 keys cover the Settings → Provenance panel
# (heading, hint, toggles, TSA URL, signing-key management) plus
# the post-job manifest notification + the verify command's two
# headline result lines.
provenance-settings-heading = Криміналістичний ланцюжок зберігання
provenance-settings-hint = Підписуйте кожне завдання копіювання маніфестом BLAKE3 + ed25519. Рецензенти можуть пізніше повторно хешувати дерево призначення й довести, що жоден байт не змінився після копіювання.
provenance-settings-enable-default = Типово підписувати кожне нове завдання
provenance-settings-show-after-job = Показувати маніфест після кожного завершеного завдання
provenance-settings-tsa-url-label = Типова URL-адреса служби позначок часу RFC 3161
provenance-settings-tsa-url-hint = Необов'язково. Коли задано, маніфести містять безкоштовну позначку часу TSA, що доводить існування байтів у цей момент часу. Залиште порожнім, щоб пропустити.
provenance-settings-keys-heading = Ключі підпису
provenance-settings-keys-generate = Згенерувати новий ключ
provenance-settings-keys-import = Імпортувати ключ…
provenance-settings-keys-export = Експортувати відкритий ключ…
provenance-job-completed-title = Маніфест походження збережено
provenance-job-completed-body = Підписано файлів: { $count } → { $path }
provenance-verify-clean = Маніфест дійсний для { $count } файлів; підпис { $sig }; корінь merkle OK.
provenance-verify-tampered = Маніфест НЕДІЙСНИЙ — { $tampered } підроблено, { $missing } відсутні.
# Roadmap 17.5t — the forensic tab, wired: its key, its manifests.
# MT
provenance-job-completed-unsigned-body = Записано файлів: { $count }, без підпису → { $path }
provenance-stamp-failed = Маніфест записано без мітки часу: { $reason }
provenance-settings-keys-none = Ключа підпису ще немає: маніфести записуються без підпису.
provenance-settings-keys-locked = Ключ підпису цього диска зберігається у файлі облікових даних: розблокуйте його на панелі «Хмара», щоб підписувати маніфести.
provenance-settings-keys-replace-confirm = Замінити ключ підпису? Маніфести, підписані старим ключем, можна буде перевірити лише його відкритим ключем.
provenance-settings-keys-made = Створено новий ключ підпису.
provenance-settings-keys-imported = Ключ підпису імпортовано.
provenance-settings-keys-exported = Відкритий ключ збережено.

# Phase 44 — SSD-aware whole-drive sanitize (NVMe Sanitize / OPAL
# Crypto Erase) + the per-file shred refusal on copy-on-write
# filesystems. 16 keys cover the new "Drive sanitize" Settings
# subsection and the localized error messages.
sanitize-heading = Безпечне очищення всього диска
sanitize-hint = NVMe Sanitize, OPAL Crypto Erase та ATA Secure Erase стирають флеш-диск на рівні прошивки за мілісекунди. Перезапис кожного файлу безглуздий на флеші — багатопрохідне знищення лише зношує NAND. Використовуйте це для справжнього очищення.
sanitize-pick-device = Виберіть диск для очищення
sanitize-mode-label = Метод очищення
sanitize-mode-nvme-format = NVMe Format (з безпечним стиранням)
sanitize-mode-nvme-sanitize-block = NVMe Sanitize — Block Erase (повільно, кожна комірка)
sanitize-mode-nvme-sanitize-crypto = NVMe Sanitize — Crypto Erase (миттєво)
sanitize-mode-ata-secure-erase = ATA Secure Erase (застарілі SATA SSD)
sanitize-mode-opal-crypto-erase = TCG OPAL Crypto Erase (самошифрувальні диски)
sanitize-mode-apfs-crypto-erase = APFS Crypto Erase (зміна ключа FileVault, лише macOS)
sanitize-confirm-1 = Це знищить КОЖЕН байт на { $device }. Скасувати неможливо.
sanitize-confirm-2 = Я розумію, що всі розділи, усі файли та всі знімки на { $device } стануть назавжди нечитабельними.
sanitize-confirm-3 = Введіть назву моделі диска, щоб продовжити: { $model }
sanitize-running = Очищення { $device } ({ $mode }) — це може тривати від мілісекунд (crypto erase) до десятків хвилин (block erase). Не вимикайте живлення.
sanitize-completed = Очищення завершено — { $device } тепер порожній.
ssd-honest-shred-meaningless = Перезапис кожного файлу на файловій системі copy-on-write (Btrfs / ZFS / APFS) не може дістатися до базових блоків. Натомість використовуйте очищення всього диска плюс зміну ключа повного шифрування диска.
ssd-honest-advisory = Цей файл розташований на флеші. Перезапис кожного файлу зношує NAND і НЕ гарантує, що оригінальні комірки неможливо відновити. Для конфіденційних даних очистіть весь диск.

# Phase 44.1f post-review — placeholder toast for SanitizeTab
# buttons whose Tauri IPC has not yet landed.
sanitize-action-staged = Phase 44.1 — підключення IPC для цієї дії з'явиться в подальшому коміті.

# Phase 45.3 — named-queue tab strip (Subfeature A). Tabs surface
# once the QueueRegistry holds at least one queue; the synthesised
# default tab keeps legacy single-queue jobs reachable.
queue-tab-default = Типова
queue-tab-empty-state = Черги завдань
queue-badge-tooltip = Очікувані та виконувані завдання в цій черзі

# Phase 45.4 — drag-progress-merge (Subfeature B). Drag a queue tab
# onto another to merge their job lists. The default tab is neither
# draggable nor a drop target; only registry queues participate.
queue-drag-hint = Перетягніть на іншу чергу для злиття
queue-merge-confirm = Скиньте для злиття
queue-merge-toast = Черги об'єднано

# Phase 45.5 — F2-queue UX (Subfeature C). F2 toggles
# `auto_enqueue_next` so every fresh enqueue piles into the running
# queue rather than spawning a parallel one. Status pill renders in
# the Footer; pulsing dot renders on the running tab.
queue-f2-active-hint = Режим F2: кожне нове завдання потрапляє в цю чергу
queue-f2-toggled-on = Режим черги F2 УВІМКНЕНО — нові завдання приєднуються до поточної черги
queue-f2-toggled-off = Режим черги F2 ВИМКНЕНО — нові завдання створюють паралельні черги
queue-f2-status-bar = Режим черги F2: УВІМКНЕНО

# Phase 45.6 — tray destination targets (Subfeature D). Pinned
# destinations appear in the OS tray menu; clicking one arms it as
# the active drop target so the next file drop bypasses the
# DropStagingDialog. Settings → General hosts the list editor.
tray-target-section-title = Призначення в треї
tray-target-section-hint = Закріплені призначення з'являються в меню трея. Клацніть одне, щоб зробити його наступною ціллю скидання.
tray-target-empty = Поки що не закріплено призначень у треї.
tray-target-remove = Вилучити
tray-target-add-label = Мітка
tray-target-add-path = Шлях або URI бекенда
tray-target-add = Додати
tray-target-armed-toast = Скиньте наступний файл, щоб надіслати його до { $label }
tray-target-active-pill = → { $label }

# Phase 45.7 follow-up — pinned-destination validation errors. The
# `queue_pin_destination` IPC returns these Fluent keys verbatim
# when input fails the IPC-boundary checks; the toast layer renders
# them via `t(...)` (Toast.svelte detects kebab-case-lowercase and
# routes through the locale table). Phase 17e's `err-path-escape` /
# `err-destination-empty` cover the path-traversal + empty cases for
# a routed job (`start_copy`); the keys below are pin-specific.
err-pinned-destination-label-empty = Мітка призначення в треї не може бути порожньою.
err-pinned-destination-path-empty = Шлях призначення в треї не може бути порожнім.
err-pinned-destination-label-too-long = Мітка призначення в треї надто довга (макс. 64 символи).
err-pinned-destination-path-too-long = Шлях призначення в треї надто довгий (макс. 1024 символи).
err-pinned-destination-label-invalid = Мітка призначення в треї містить недопустимі символи (новий рядок, повернення каретки або NUL).
err-pinned-destination-path-invalid = Шлях призначення в треї містить недопустимі символи (новий рядок, повернення каретки або NUL).
err-pinned-destination-too-many = Ви досягли межі в 50 призначень у треї. Вилучіть одне, щоб додати інше.

# Phase 46.6 — Settings → Plugins tab. The IPC layer in
# `apps/freally-ui/src-tauri/src/plugin_commands.rs` enumerates the
# per-user plugin store under `<config_dir>/plugins/`; the
# `PluginsTab.svelte` component renders these strings against the
# returned manifest + grant state.
settings-tab-plugins = Плагіни
plugin-heading = Плагіни
plugin-hint = Ізольовані WASM-плагіни розширюють Freally File Manager власними хуками. Кожен плагін працює в межах обмежень ЦП і пам'яті на виклик і бачить лише надані вами можливості хоста.
plugin-list-empty = Поки що не встановлено плагінів.
plugin-enabled = Увімкнено
plugin-disabled = Вимкнено
plugin-hooks = Хуки
plugin-capabilities = Можливості
plugin-no-capabilities = (немає)
plugin-directory = Розташування
plugin-install-from-file = Установити з файлу…
plugin-install-from-url = Установити з URL…
plugin-url-wasm = WASM URL
plugin-url-manifest = URL маніфесту
plugin-url-hash = Хеш BLAKE3
plugin-url-preview = Попередній перегляд
plugin-url-confirm = Підтвердити встановлення

# Phase 31b — power-policy settings (Power tab).
settings-tab-power = Живлення
settings-power-hint = Обмежувати або призупиняти копіювання залежно від живлення: батарея, лімітна/мобільна мережа, презентація/повний екран або тепловий тротлінг ЦП.
settings-power-enabled = Увімкнути обмеження за живленням
settings-power-battery = Від батареї
settings-power-metered = У лімітній мережі
settings-power-cellular = У мобільній мережі
settings-power-presentation = Під час презентації
settings-power-fullscreen = У повноекранному режимі
settings-power-thermal = При тепловому тротлінгу
settings-power-continue = Продовжити
settings-power-pause = Пауза
err-server-not-implemented = Режим сервера ще недоступний.
err-webhook-not-implemented = Доставка вебхуків ще недоступна.

# Phase 47 — "why is this slow?" diagnostics (bottleneck badge + tooltip).
bottleneck-source-io = Джерело I/O
bottleneck-dest-io = Призначення I/O
bottleneck-network = Мережа
bottleneck-antivirus = Антивірус
bottleneck-cpu = CPU
bottleneck-thermal = Перегрів
bottleneck-unknown = Невідомо
diag-aria = Вузьке місце: { $cause }
diag-tooltip = Обмежено: { $cause } · { $rate }
diag-spark-aria = Пропускна здатність за останню хвилину
diag-keeping-up = Встигає
diag-label = Діагностика

# Phase 48 — server mode + observability (Settings → Server).
settings-tab-server = Сервер
server-hint = Запустіть Freally File Manager як файловий сервер без інтерфейсу. Виберіть протоколи для надання, задайте адресу та теку для роздавання й за потреби увімкніть автентифікацію.
server-protocols = Протоколи
server-bind-addr = Адреса прив'язки
server-root = Тека, що надається
server-readonly = Лише читання (забороняти завантаження та видалення)
server-auth-mode = Автентифікація
server-auth-none = Немає
server-auth-bearer = Токен Bearer
server-auth-basic = Базова (ім'я користувача + пароль)
server-auth-token = Токен
server-auth-user = Ім'я користувача
server-auth-password = Пароль
otel-endpoint = Кінцева точка OpenTelemetry
webhook-section = Webhooks
webhook-url = URL вебхука
webhook-add = Додати вебхук
webhook-remove = Вилучити
webhook-empty = Вебхуки не налаштовані.
webhook-pushover-token = Токен Pushover
webhook-pushover-user = Користувач Pushover
server-start = Запустити сервер
server-stop = Зупинити сервер
server-status-running = Працює на { $addr }
server-status-stopped = Зупинено
server-metrics-url = Метрики
err-server-no-protocols = Виберіть принаймні один протокол перед запуском сервера.
err-server-bind = Не вдалося прив'язати адресу сервера. Можливо, вона вже використовується.

# Library drawer (Phase 49) — unified content-addressed repository view.
footer-library = Бібліотека
library-title = Бібліотека
library-loading = Завантаження репозиторію…
library-unavailable = Репозиторій недоступний
library-tab-live = Наживо
library-tab-snapshots = Знімки
library-hero-savings = надано { $effective } ефективних даних · { $pct } заощаджено
library-hero-empty = { $chunks } фрагментів збережено — ще немає знімків
library-stat-stored = Збережено на диску
library-stat-effective = Ефективні дані
library-stat-snapshots = Знімки
library-stat-chunks = Унікальні фрагменти
library-snapshot-empty = Ще немає знімків
library-snapshot-files = { $n } файлів
repo-kind-copy = Копія
repo-kind-sync = Синхронізація
repo-kind-version = Версія
repo-kind-backup = Резервна копія
# Phase 49o — snapshot diff / compare.
library-tab-compare = Порівняти
repo-change-added = Додано
repo-change-removed = Видалено
repo-change-modified = Змінено
repo-change-unchanged = Без змін
repo-diff-summary = { $added } додано · { $removed } видалено · { $modified } змінено
repo-diff-bytes-added = { $bytes } нових
repo-diff-pick-two = Виберіть два знімки для порівняння
# Phase 49r — statistics / reports.
library-tab-reports = Звіти
report-growth-title = Зростання сховища
report-by-kind-title = За типом
report-top-files-title = Топ файлів
report-dedup-ratio = Дедупльовано { $pct }%
report-export = Експорт звіту
report-exported = Звіт збережено в { $path }
report-file-versions = { $n } версій
# Phase 49p — pinning / prune.
repo-pin = Закріпити
repo-unpin = Відкріпити
repo-pinned-badge = Закріплено
repo-prune-title = Очистити
repo-prune-keep-last = Залишити найновіші
repo-prune-removed = Очищено знімків: { $n }
repo-prune-none = Немає чого очищати

# Phase 49c — джерела резервних копій.
library-tab-sources = Джерела
backup-add-source = Додати джерело…
backup-source-path-ph = Папка для резервної копії…
backup-exclude-ph = Шаблони виключення (через кому)
backup-now = Створити копію зараз
backup-remove = Вилучити
backup-edit-name = Назва джерела
backup-edit-excludes = Виключити (шаблони через кому)
backup-empty = Ще немає джерел резервних копій
backup-never-run = Резервну копію не створювали
backup-last-run = Остання копія { $when }
backup-running = Створення копії… { $files } файлів
backup-toast-started = Створення копії { $label }…
backup-toast-completed = { $label } скопійовано: { $files } файлів
backup-toast-failed = Не вдалося створити копію { $label }: { $reason }
# Phase 49e — per-source retention + prune.
backup-retention = Зберігання
backup-retention-keep-all = Зберігати все
backup-retention-last = Зберігати останні { $n }
backup-retention-days = Старші за { $days } днів
backup-retention-gfs = Ротація GFS
backup-prune-now = Очистити зараз
backup-prune-none = Немає чого очищати
backup-prune-confirm = Видалити за правилом зберігання знімків цього джерела: { $count }? Місце звільнить «Звільнити місце».
backup-prune-result = Видалено { $removed } знімків · звільнено { $bytes }
# Phase 49f — per-source scheduling.
backup-schedule = Розклад
backup-schedule-manual = Вручну
backup-schedule-hourly = Щогодини
backup-schedule-daily = Щоденно
backup-schedule-weekly = Щотижня
backup-next-run = Наступний запуск { $when }
backup-not-scheduled = Не заплановано
# Phase 49g — source filters.
backup-include-ph = Включити шаблони (через кому)
backup-skip-hidden = Пропускати приховані
# Phase 49q — notifications.
notify-title = Сповіщення
notify-on-success = У разі успіху
notify-on-failure = У разі помилки
notify-test = Надіслати тест
notify-test-sent = Тест надіслано до { $n } призначень

# Phase 49d — браузер відновлення.
restore-browse = Відновити…
restore-title = Відновити зі знімка
restore-select-all = Вибрати все
restore-dest = Відновити до
restore-confirm = Відновити { $n } файлів
restore-empty = Цей знімок не містить файлів
restore-conflict-body = { $count } вибраних файлів уже існують у місці призначення.
restore-conflict-overwrite = Перезаписати
restore-conflict-skip = Пропустити наявні
restore-conflict-keep-both = Зберегти обидва
restore-toast-done = Відновлено { $restored }, пропущено { $skipped }
restore-toast-failed = Помилка відновлення: { $reason }
snapshot-forget = Забути

# Phase 49p — inline snapshot metadata editing
# MT
snapshot-field-label = Ім’я
snapshot-field-description = Опис
snapshot-field-tags = Теги (через кому)

snapshot-forget-toast = Знімок забуто — запустіть «Звільнити місце», щоб очистити
library-reclaim = Звільнити місце
# Phase 49i — full compaction.
library-compact = Повне ущільнення
library-compact-started = Ущільнення розпочато — дивіться Завдання
# Phase 49h — compression.
library-stat-compression = Зекономлено стисненням
storage-compression = Стиснення
storage-compression-off = Вимкнено
storage-compression-auto = Авто (пропускати нестисливі)
storage-compression-always = Завжди
storage-compression-restart = Застосується під час наступного запуску
# Phase 49j — tasks & progress center.
footer-tasks = Завдання
tasks-title = Завдання
tasks-empty = Поки немає завдань
tasks-running = Виконується
tasks-recent = Нещодавні
tasks-cancel = Скасувати
task-state-running = Виконується
task-state-completed = Завершено
task-state-failed = Збій
task-state-cancelled = Скасовано
# Phase 49k — repository setup/connect wizard.
repo-wizard-title = Підключити репозиторій
repo-wizard-create-tab = Створити новий
repo-wizard-connect-tab = Підключити наявний
repo-field-name = Назва
repo-field-path = Розташування
repo-field-password = Парольна фраза (необов'язково)
repo-action-create = Створити
repo-action-connect = Підключити
repo-action-browse = Огляд…
repo-switcher-label = Репозиторій
repo-action-forget = Забути
repo-action-change-pass = Змінити парольну фразу…

# Phase 50i — repository access key slots
# MT
repo-keys-title = Ключі доступу
repo-keys-empty = Цей репозиторій не має парольного захисту.
repo-key-label = Мітка
repo-key-password = Новий пароль
repo-key-auth = Поточний пароль
repo-action-add-key = Додати ключ
repo-action-remove-key = Відкликати
repo-action-recovery = Створити ключ відновлення

# Phase 50h — repository replication (3-2-1)
# MT
repo-action-replicate = Реплікувати до…

# Phase 50g — per-repository pack storage backend
# MT
repo-remote-label = Сховище пакетів
repo-remote-local = Локальний диск
repo-remote-restart = Зміни наберуть чинності після наступного запуску.
repo-remote-unknown = Це віддалене сховище не налаштовано.
repo-remote-not-empty = У цьому репозиторії вже є дані. Сховище пакетів можна вибрати, лише поки він порожній — натомість реплікуйте до нового репозиторію.

repo-replicate-done = Репліковано: скопійовано знімків — { $copied }, вже було — { $skipped }
repo-replicate-same-path = Призначення збігається з вихідним репозиторієм.
repo-replicate-password = Парольна фраза призначення (якщо є)

repo-recovery-once = Збережіть зараз — показується лише один раз:

repo-password-old = Поточна парольна фраза
repo-password-new = Нова парольна фраза
repo-error-exists = У цьому розташуванні вже існує репозиторій
repo-error-not-found = У цьому розташуванні репозиторій не знайдено
repo-error-bad-pass = Неправильна парольна фраза
repo-note-no-encryption = Парольна фраза керує лише доступом; шифрування даних у стані спокою з'явиться в наступному випуску
repo-confirm-forget = Вилучити "{ $name }" зі списку? Ваші дані залишаться на диску.
repo-toast-created = Репозиторій "{ $name }" створено
repo-toast-connected = Підключено до "{ $name }"
repo-toast-pass-changed = Парольну фразу оновлено
# Phase 49l — Sources dashboard.
library-tab-overview = Огляд
library-source-empty = Поки немає джерел
library-source-unknown = (джерело не вказано)
library-source-snapshots = { $n } знімків
library-source-latest = Останній { $when }
# Phase 49n — verify & repair.
repo-action-verify = Перевірити
repo-action-verify-deep = Перевірити (читати всі дані)
repo-action-repair = Виправити…
repo-verify-clean = Перевірено { $files } файлів / { $chunks } блоків — пошкоджень немає
repo-verify-damaged = { $missing } відсутні, { $corrupt } пошкоджених блоків
repo-repair-confirm = Вилучити { $n } знімків, які більше не можна відновити?
repo-repair-removed = Вилучено { $n } пошкоджених знімків
repo-repair-none = Немає що виправляти — репозиторій чистий
repo-gc-done = Звільнено { $bytes } ({ $chunks } блоків)
restore-toast-partial = Відновлено { $restored }, пропущено { $skipped }, не вдалося { $failed }

# More Freally apps (embedded Central panel) — host chrome
# First-run EULA acceptance gate.
eula-title = Ліцензійна угода з кінцевим користувачем
eula-version = Версія { $version }
eula-intro = Ознайомтеся з угодою нижче. Її потрібно прийняти перед використанням Freally File Manager.
eula-scroll-hint = Прокрутіть до кінця, щоб активувати «Приймаю».
eula-thanks = Дякуємо за прочитання.
eula-agree = Приймаю
eula-decline = Відхилити та вийти
eula-error = Не вдалося зберегти прийняття: { $error }

# FFM-M01 — Explorer copy-verb takeover.
settings-intercept-copy-unsupported = Перехоплення копіювання доступне лише у Windows.
settings-intercept-copy-needs-menu = Спершу увімкніть інтеграцію з контекстним меню — обробник копіювання має бути зареєстрований, перш ніж перехоплення зможе взяти керування.
settings-revert-copy-handler = Повернути обробник копіювання Windows
toast-copy-handler-reverted = Повернено обробник копіювання Windows
settings-context-menu-hint = Реєструє або вилучає контекстне меню та обробник копіювання Freally в системі (для користувача, без адміністратора).
paste-chooser-title = Копіювати та вставити
first-run-copy-later = Freally запускається разом із Windows, щоб перехоплювати їх. Це можна змінити згодом у Налаштування → Shell.
first-run-copy-ask-hint = Під час кожного вставлення обирати Провідник Windows або Freally File Manager
first-run-copy-ask = Питати щоразу
first-run-copy-freally-hint = Зробити обробником копіювання за замовчуванням: кожне вставлення й перетягування копіює Freally
first-run-copy-freally = Freally File Manager
first-run-copy-lead = Коли ви вставляєте або перетягуєте файли в Провіднику Windows:
first-run-copy-title = Хто копіює файли в Провіднику?
paste-chooser-moving = Переміщення { $count } елем. до
paste-chooser-copying = Копіювання { $count } елем. до
paste-chooser-close = Закрити
paste-chooser-files = { $count } файл(ів) — виберіть призначення
paste-chooser-system-copy = Провідник Windows
paste-chooser-system-move = Провідник Windows
paste-chooser-system-hint = Власне копіювання Windows
paste-chooser-freally-copy = Freally File Manager
paste-chooser-freally-move = Freally File Manager
paste-chooser-freally-hint = Перевірене побайтово точне перенесення
settings-paste-engine = Обробник копіювання (вставлення й перетягування в Провіднику)
settings-paste-engine-ask = Питати щоразу
settings-paste-engine-freally = Freally File Manager (обробник за замовчуванням)
settings-paste-engine-windows = Провідник Windows
settings-paste-engine-hint = Хто копіює те, що ви вставляєте чи перетягуєте в Провіднику Windows.
toast-system-paste-done = Вставлено { $items } елемент(ів)

# FFM-M02 — transactional undo.
undo-title-copy = Скасувати копіювання — вилучити скопійовані файли?
undo-title-move = Скасувати переміщення — повернути файли?
undo-summary = { $ready } з { $total } елементів можна скасувати; решта змінилися, зникли або конфліктують.
undo-action-trash = До смітника
undo-action-move-back = Повернути
undo-status-ready = Готово
undo-status-skip-missing = Відсутній — пропущено
undo-status-skip-changed = Змінено — пропущено
undo-status-conflict = Початковий шлях зайнято
undo-cancel = Скасувати
undo-confirm = Скасувати { $count } елемент(ів)
toast-undo-done = Скасування завершено: { $done } виконано, { $skipped } пропущено, { $failed } невдало
toast-undo-nothing = Нема чого скасовувати
history-undo = Скасувати
history-undo-hint = Обертає це завдання: скопійовані файли йдуть до смітника, переміщені повертаються на початкове місце

# FFM-M03 — trash-aware delete.
menu-trash-source = Видалити джерело до смітника
trash-confirm = Надіслати до смітника?
{ $path }
toast-trash-done = Переміщено до смітника: { $trashed } елемент(ів), { $failed } невдало
settings-safety-confirm-trash = Підтверджувати перед видаленням до смітника
settings-safety-move-to-trash = Надсилати переміщені початкові файли до смітника
settings-safety-move-to-trash-hint = Під час переміщення надсилати джерело до смітника замість видалення — переміщення з можливістю відновлення.

# FFM-M04/M05 — eject + keep-awake.
menu-eject-destination = Витягнути цільовий том
toast-eject-done = Том витягнуто — можна безпечно від'єднати
toast-eject-failed = Не вдалося витягнути: { $error }
settings-power-keep-awake = Не давати комп'ютеру засинати під час завдань
settings-power-keep-awake-hint = Утримує системне блокування (без сну та заставки), доки триває копіювання.

# FFM-M06 — content-aware collision policies.
collision-policy-skip-identical-else-overwrite = Перезаписувати лише за різного вмісту
collision-policy-skip-identical-else-prompt = Пропускати, якщо ідентично, інакше запитати

# FFM-M07 — failed-file ledger + retry.
history-retry-failed = Повторити невдалі
history-retry-failed-hint = Перекопіювати лише файли, що не вдалися в цьому завданні
history-export-failed = Експортувати невдалі
history-export-failed-hint = Зберегти список невдалих файлів як CSV / TXT / JSON
toast-retry-failed-none = Немає невдалих файлів для повтору
toast-retry-failed-queued = Повторно поставлено в чергу { $count } невдалих файлів
toast-failed-exported = Список невдалих експортовано

# FFM-M08 — checksum sidecars.
menu-create-checksums = Створити контрольні суми (SHA-256)
toast-checksums-created = Контрольні суми записано для { $files } файл(ів)
sidecar-verify-clean-title = Усі файли перевірено
sidecar-verify-bad-title = Перевірка контрольних сум не вдалася
sidecar-verify-summary = { $ok } ОК, { $failed } невдало, { $missing } відсутні
sidecar-verify-failed = Розбіжність
sidecar-verify-missing = Відсутній
sidecar-verify-close = Закрити

# FFM-M09 — hash inspector + clipboard compare.
footer-hash = Хеш
hash-inspector-title = Інспектор хешів
hash-inspector-algo-label = Алгоритм
hash-inspector-add-files = Додати файли…
hash-inspector-add-folders = Додати теки…
hash-inspector-run = Обчислити хеш
hash-inspector-hashing = Обчислення…
hash-inspector-clear = Очистити
hash-inspector-close = Закрити
hash-inspector-empty = Виберіть файли або теки та обчисліть їхні хеші.
hash-inspector-compare-label = Порівняти з хешем
hash-inspector-compare-placeholder = Вставте хеш, рядок контрольної суми або рядок SFV
hash-inspector-compare-invalid = Це не схоже на хеш.
hash-inspector-pair-identical = Обидва файли ідентичні
hash-inspector-pair-different = Файли відрізняються
hash-inspector-truncated = Показано перші { $rows } файлів; решту вибору пропущено.

# FFM-M10 — copy-verification certificate export.
history-export-certificate = Сертифікат
history-export-certificate-hint = Експортувати це завдання як придатний до друку сертифікат перевірки HTML / CSV / JSON
certificate-sign-prompt = Підписати сертифікат закритим ключем ed25519? Скасування — експорт без підпису.
certificate-key-picker-title = Виберіть ключ підпису ed25519 (PKCS#8 PEM)
toast-certificate-exported = Сертифікат експортовано (файлів: { $files })
toast-certificate-exported-signed = Підписаний сертифікат експортовано (файлів: { $files })

# FFM-M11 — verify-only re-audit.
footer-reaudit = Перевірити знову
history-reverify = Перевірити знову
history-reverify-hint = Заново хешує джерело та призначення цього завдання і повідомляє про розбіжності (нічого не записує)
reaudit-title = Перевірка без запису
reaudit-hint = Заново хешує пару джерело/призначення і повідомляє про розбіжності — нічого не записує
reaudit-pick-source = Виберіть вихідну теку для повторної перевірки
reaudit-pick-destination = Виберіть теку призначення для порівняння
reaudit-clean-title = Розбіжностей немає — дерева збігаються
reaudit-drift-title = Виявлено розбіжності
reaudit-summary = збіглося { $ok }, відрізняється { $differs }, бракує { $missing }, зайвих { $extra }, нечитних { $errors } ({ $algo })
reaudit-status-differs = Відрізняється
reaudit-status-missing = Немає у призначенні
reaudit-status-extra = Лише у призначенні
reaudit-status-error = Не читається
reaudit-close = Закрити

# FFM-M12 — cross-filesystem filename doctor.
doctor-title = Доктор імен файлів
doctor-summary = { $flagged } з { $scanned } імен, які не прийме призначення ({ $target })
doctor-issue-reserved-name = Зарезервоване ім'я пристрою
doctor-issue-illegal-char = Неприпустимий символ
doctor-issue-trailing-dot-space = Крапка або пробіл у кінці
doctor-issue-component-too-long = Занадто довге ім'я
doctor-issue-path-too-long = Занадто довгий шлях
doctor-issue-case-collision = Конфлікт регістру
doctor-no-rename = Немає безпечного перейменування
doctor-apply = Перейменувати файлів: { $count }
doctor-toast-applied = Перейменовано { $renamed }, помилок { $failed }

# FFM-M13 — file-list import as a copy source.
action-import-list = Імпорт списку…
filelist-title = Імпорт списку файлів
filelist-hint = Використати список шляхів TXT / CSV / JSON як джерело завдання
filelist-picker-title = Виберіть список файлів (TXT / CSV / JSON)
filelist-summary = знайдено файлів: { $found }, бракує: { $missing }
filelist-missing-header = шляхів зі списку більше не існує: { $count }
filelist-preserve-structure = Зберігати структуру тек відносно кореня
filelist-relative-root-placeholder = Відносний корінь
filelist-toast-queued = У чергу додано файлів зі списку: { $files }
filelist-toast-empty = У цьому списку немає шляхів

# FFM-M14 — preflight / dry-run report export.
preflight-report-action = Експорт плану
preflight-report-hint = Зберегти цей пробний прогін як HTML / CSV / JSON до початку копіювання
preflight-report-toast = План експортовано — файлів: { $files }, зауважень до імен: { $findings }

# FFM-M15 — damaged-media salvage.
footer-salvage = Порятунок
salvage-title = Порятунок із пошкодженого носія
salvage-hint = Витягує все читабельне зі збійного файлу, позначає нечитабельне і наступного разу повторює лише прогалини
salvage-pick-source = Виберіть файл для порятунку
salvage-pick-destination = Куди записати врятовану копію
salvage-toast-complete = Порятунок завершено — байтів: { $bytes }, прогалин немає
salvage-toast-gaps = Врятовано байтів: { $bytes }; нечитабельно: { $missing } у прогалинах: { $gaps }

# FFM-M16 — whole-job elevated batch with a consent ledger.
history-elevate-batch = Підвищити всі
history-elevate-batch-hint = Повторити всі шляхи цього завдання з відмовою в доступі, запитавши згоду один раз
elevate-batch-none = Немає шляхів із відмовою в доступі
elevate-batch-confirm = Надати одне підвищення прав для шляхів: { $count }? (Інші помилки — { $skipped } — так не виправити.) Помічник скопіює ці шляхи:
elevate-batch-toast = Пакет із підвищенням прав — скопійовано { $copied }, помилок { $failed }

# ===== Build 3 (FFM-M17..M24) =====

# FFM-M23
err-source-changed = Вихідний файл змінився під час читання
job-source-changed = Джерело змінилося під час копіювання
settings-source-stability-label = Якщо вихідний файл змінюється під час копіювання
settings-source-stability-description = Повторно перевіряє розмір і час зміни кожного джерела після читання. Сама лише перевірка цього не виявить.
settings-source-stability-off = Не перевіряти
settings-source-stability-warn = Попередити й позначити файл
settings-source-stability-recopy = Скопіювати файл знову
settings-source-stability-fail = Вважати файл невдалим

# FFM-M17
err-schedule-id-invalid = Недійсний ідентифікатор розкладу
err-schedule-label-invalid = Недійсна назва розкладу
err-schedule-verb-invalid = Розклад може лише копіювати або переміщувати
err-schedule-trigger-invalid = Недійсний час розкладу
err-schedule-too-many = Забагато запланованих завдань
err-schedule-install-failed = Планувальник системи відхилив цей розклад
err-schedule-remove-failed = Планувальнику системи не вдалося вилучити цей розклад
err-schedule-no-program = Не вдалося визначити розташування програми
err-schedule-portable = Планування недоступне в портативному режимі
settings-schedules-title = Заплановані завдання
settings-schedules-empty = Запланованих завдань ще немає.
settings-schedule-add = Додати розклад
settings-schedule-trigger-hourly = Щогодини
settings-schedule-trigger-daily = Щодня
settings-schedule-trigger-weekly = Щотижня
settings-schedule-next-run = Наступний запуск
settings-schedule-missed = Виконати пропущений запуск за першої нагоди
settings-schedule-missed-unsupported = Ця система завжди виконує пропущений запуск після пробудження.
settings-schedule-not-installed = Відсутній у планувальнику системи

# FFM-M18
err-affinity-too-many = Забагато груп черг дисків
err-affinity-name-invalid = Недійсна назва групи
err-affinity-name-duplicate = Інша група вже використовує цю назву
err-affinity-prefixes-invalid = Групі потрібна хоча б одна тека
err-affinity-workers-invalid = Недійсна кількість робочих процесів
settings-affinity-title = Черги дисків
settings-affinity-description = Визначте вручну, які призначення поділяють одну чергу передавання, якщо визначення дисків помиляється.
settings-affinity-add = Додати групу
settings-affinity-workers = Робочі процеси
settings-affinity-workers-auto = Автоматично

# FFM-M19
err-queue-unknown = Невідома черга
action-boost = Підвищити пріоритет
action-clear-boost = Зняти пріоритет
action-move-to-queue = Перемістити до черги

# FFM-M20
err-favorite-label-invalid = Недійсна назва обраного
err-favorite-kind-invalid = Недійсний тип обраного
err-favorite-hotkey-invalid = Недійсне сполучення клавіш
err-favorite-too-many = Забагато обраного
settings-favorites-title = Обране
settings-favorites-empty = Обраного ще немає.
settings-favorites-add = Додати до обраного
favorites-recent-title = Нещодавні пари
favorites-kind-source = Джерело
favorites-kind-destination = Призначення
favorites-kind-pair = Пара

# FFM-M21
err-shell-portable = Інтеграція з оболонкою недоступна в портативному режимі
settings-portable-title = Портативний режим
settings-portable-active = Портативний режим активний. Налаштування, історія та журнали зберігаються в { $path }.
settings-portable-keychain-warning = Хмарні облікові дані зберігаються в зашифрованому файлі на портативному диску й відкриваються обраною вами парольною фразою — на цей комп’ютер вони не записуються. Якщо забути фразу, збережені дані відновити не вдасться.

# FFM-M21 — portable credential store (age-encrypted file)
# MT
cloud-error-credentials-locked = Хмарні облікові дані заблоковано. Розблокуйте файл облікових даних на цьому диску, щоб скористатися цим бекендом.
cloud-error-credentials-bad-passphrase = Ця парольна фраза не відкриває файл облікових даних.
cloud-error-credentials-empty-passphrase = Введіть парольну фразу.
cloud-error-credentials-not-portable = Ця інсталяція зберігає облікові дані у системному сховищі ключів, тож розблоковувати нічого.
portable-credentials-title = Портативні хмарні облікові дані
portable-credentials-unlock-body = Введіть парольну фразу, що захищає файл облікових даних на цьому диску.
portable-credentials-create-body = Оберіть парольну фразу для захисту хмарних облікових даних на цьому диску. Відновити її неможливо.
portable-credentials-passphrase-label = Парольна фраза
portable-credentials-unlock-action = Розблокувати
portable-credentials-lock-action = Заблокувати


# FFM-M24
err-autostart-portable = Запуск під час входу недоступний у портативному режимі
err-autostart-failed = Не вдалося змінити запуск під час входу
settings-autostart-label = Запускати Freally під час входу
settings-autostart-description = Запускається згорнутим у лоток, щоб інтеграція з оболонкою, сполучення клавіш, спостерігачі та розклади працювали від моменту входу.
settings-autostart-unavailable-portable = Недоступно в портативному режимі — запис автозапуску вказував би на цей знімний диск.
settings-autostart-unavailable-platform = Запуск під час входу недоступний у цій системі.

# ===== Build 3 panel labels =====

action-edit = Змінити
action-remove = Вилучити
action-save = Зберегти
action-browse = Огляд…
settings-tab-schedules = Розклади
settings-tab-queues = Черги дисків
settings-tab-favorites = Обране
settings-schedule-name = Назва
settings-schedule-verb = Дія
settings-schedule-verb-copy = Копіювати
settings-schedule-verb-move = Перемістити
settings-schedule-manifest = Список файлів
settings-schedule-destination = Призначення
settings-schedule-when = Періодичність
settings-schedule-weekday = День тижня (0 — неділя)
settings-schedule-hour = Година
settings-schedule-minute = Хвилина
settings-affinity-name = Назва групи
settings-affinity-paths = Теки
settings-affinity-path-add = Додати теку…
settings-favorites-name = Назва
settings-favorites-kind = Тип
settings-favorites-path = Тека
settings-favorites-destination = Призначення

# FFM-M22 — screen-reader queue announcement
a11y-queue-status = виконується: { $running }, готово: { $done }, з помилкою: { $failed }

err-favorite-id-invalid = Недійсний ідентифікатор обраного

# Previously hard-coded in the Svelte markup, so they stayed English
# in every locale. Product names (Freally File Manager, PeerJS) and
# the IAM / TRIM / QR / ID initialisms are intentionally untranslated.
remote-account-name = Ім'я облікового запису
remote-service-account = Сервісний обліковий запис
remote-client-id = ID клієнта
remote-secret = Секрет (ключ доступу / пароль / токен)
remote-job-name = Назва завдання
remote-instance-size = Розмір інстансу
remote-iam-role = Роль / ідентичність IAM
pair-always-connect = Завжди підключатися до мобільного застосунку
pair-broker-url = URL брокера PeerJS (порожньо = публічний за замовчуванням)
pair-devices-heading = Спарені пристрої
pair-onboarding-title = Отримайте мобільний застосунок-компаньйон Freally File Manager
pair-onboarding-loading-qr = Завантаження QR-коду…
sanitize-confirm-backup = Підтверджую, що маю резервну копію всіх даних, які хочу зберегти
sanitize-model-mismatch = Назва моделі накопичувача не збігається.
sanitize-trim-heading = TRIM вільного простору
details-avg-speed = Середня швидкість
pair-onboarding-body = Стежте з телефона за завданнями копіювання та переміщення на комп'ютері через приватне WebRTC-з'єднання: призупиняйте, відновлюйте чи скасовуйте їх і запускайте попередні знову. Відскануйте QR-код нижче камерою телефона, відкрийте посилання встановлення у браузері й торкніться «На головний екран» — магазин застосунків не потрібен.
pair-onboarding-have-app = Застосунок є, спарити зараз
pair-onboarding-later = Можливо, пізніше
pair-no-device-warning = Автопідключення увімкнено, але жоден телефон ще не спарено. Встановіть мобільний PWA Freally File Manager на телефон (відскануйте QR-код нижче камерою), а потім натисніть «Почати спарення», щоб комп'ютер знав, куди підключатися.
pair-desktop-peer-id = Peer-id комп'ютера:
sanitize-probe = Перевірити можливості
sanitize-run = Запустити очищення
sanitize-run-trim = Виконати TRIM вільного простору

## The copy handler (2026-11-17)
settings-shell-integration = Інтеграція з оболонкою
settings-register-copy-handler = Зареєструвати обробник копіювання
settings-register-copy-handler-hint = Обробляти перетягування лівою кнопкою миші, а також Копіювати й Вставити у Провіднику.
settings-default-copy-handler = Використовувати Freally File Manager як обробник копіювання за замовчуванням
settings-copy-handler-scroll-lock = Лише коли Scroll Lock вимкнено
copy-rivals-title = Інший обробник копіювання відповідає першим: { $names }
copy-rivals-lead = Freally File Manager тепер ваш обробник копіювання за замовчуванням, але цей перехоплює копіювання Провідника раніше.
copy-rivals-remove = Видалити його, копіює Freally File Manager
copy-rivals-remove-hint = { $names } залишається встановленим. Щоб знову зробити його основним, увімкніть його власний параметр. Провідник перезапуститься.
copy-rivals-permission = Windows спершу попросить дозвіл.
copy-rivals-keep = Не зараз
copy-rivals-keep-hint = { $names } може й надалі першим перехоплювати копіювання Провідника.
copy-rivals-working = Видалення. Windows може попросити дозвіл, потім Провідник перезапуститься.
copy-rivals-done = Видалено. Тепер копіюванням Провідника займається Freally File Manager.
copy-rivals-failed = Не вдалося видалити: { $error }
settings-win11-menu = Перше контекстне меню Windows 11
settings-win11-menu-hint = Без цього пункти Freally в «Показати більше параметрів». Додавання один раз попросить дозвіл Windows.
settings-win11-menu-on = У першому меню
settings-win11-menu-off = У «Показати більше параметрів»
settings-win11-menu-add = Додати
settings-win11-menu-remove = Прибрати
settings-win11-menu-failed = Не вдалося змінити меню Windows 11: { $error }
settings-jobs-at-once = Завдань одночасно
settings-jobs-at-once-hint = Решта чекає в черзі й запускається по черзі. 0 — усі одразу.

## The main window (2026-11-17)
history-status-succeeded = Готово
history-status-failed = Помилка
history-status-cancelled = Зупинено
history-status-running = Виконується
history-remove = Прибрати з історії
window-jobs-count = Завдань: { $count }
window-running = Виконується
window-jobs-in-line = Завдання в черзі
window-stop = Зупинити
window-unattended = Без нагляду
window-unattended-hint = Нічого не питати під час цього завдання: файл, що вже існує або не вдається, пропускається
window-verify-when-done-hint = Після завершення завдання порівняти кожен скопійований файл із джерелом
window-speed-graph = Швидкість копіювання в часі
window-files-done = Скопійовано
window-file-progress = Файл, що копіюється
window-total-progress = Усе завдання
window-new-job = Нове завдання
window-restarted = Запущено знову
window-clear-history = Очистити історію…
window-clear-history-confirm = Прибрати всі завдання з історії? Самі файли залишаться.
window-tab-files = Список файлів
window-tab-target = Ціль
window-tab-options = Параметри
window-tab-status = Стан
window-tab-log = Журнал
window-job = Завдання
window-source = Джерело
window-target = Ціль
window-no-files = Файли не додано
window-no-target = Немає цілі
window-actions = Дії завдання
window-copy = Копіювати…
window-move = Перемістити…
window-test = Перевірити
window-verify = Звірити
window-tabs = Види завдання
window-target-browse = Огляд…
window-target-placeholder = Введіть або вставте папку
window-free = Вільно { $size }
window-target-star = Зберегти в обране
window-target-favorites = Обране й нещодавні
window-target-none = Тут з’являться обрані й нещодавні цілі.
window-target-open = Відкриті у провіднику
window-target-open-none = Немає відкритих вікон папок.
window-target-drives = Диски
window-drive-free = Вільно { $free } з { $total }
window-drive-used = Зайнято місця
window-options-along = Копіювати також
window-options-data = Дані
window-options-times = Мітки часу
window-options-attributes = Атрибути й дозволи
window-options-sparse = Розріджені файли лишаються розрідженими
window-options-motw = Мітка завантаження
window-options-forks = Гілки ресурсів
window-options-security = Безпека
window-options-acl = Списки доступу (ACL)
window-options-owner = Метадані безпеки
window-options-selinux = Мітки SELinux
window-options-transfer = Передавання
window-options-exists = Якщо файл існує
window-options-exists-ask = Запитати
window-options-exists-skip = Пропустити
window-options-exists-overwrite = Замінити
window-options-exists-newer = Замінити, якщо старіший
window-options-exists-both = Зберегти обидва
window-options-exists-identical = Пропустити однакові, інакше запитати
window-options-hash = Перевіряти
window-options-hash-off = Без перевірки
window-options-buffer = Буфер
window-options-threads = Потоки
window-options-auto = Авто
window-options-locked = Заблоковані файли
window-options-locked-retry = Повторити
window-options-locked-snapshot = Копіювати з тіньової копії
window-options-flush = Записати на диск перед завершенням
window-options-hint = Діють для наступного завдання, запущеного тут. «Зберегти за замовчуванням» — для всіх.
window-options-save-default = Зберегти за замовчуванням
window-options-reset-default = Скинути до замовчування
window-options-saved = Збережено за замовчуванням для всіх завдань.
window-files-all = Усі
window-files-copied = Скопійовано
window-files-skipped = Пропущено
window-files-failed = З помилкою
window-files-filter = Показати
window-files-none = Немає файлів для показу.
window-files-more = Показано перші { $shown }.
window-status-state = Стан
window-status-started = Початок
window-status-elapsed = Тривалість
window-status-files = Файли
window-status-bytes = Розмір
window-status-speed = Швидкість
window-status-left = Залишилось
window-status-error = Остання помилка
window-status-finished = Кінець
window-status-failed = Файли з помилкою
window-status-hash = Перевірено
window-status-running = Виконується завдань
window-status-errors = Помилки
window-log-none = Усе пройшло без помилок.
window-history-column = Колонка історії
window-compact = Компактний вигляд
window-compact-idle = Нічого не копіюється
window-compact-in-flight = Файли в роботі
window-compact-none = Немає файлів у роботі
window-compact-expand = Розгорнути
paste-chooser-system-mac = Finder
paste-chooser-system-mac-hint = Власне копіювання Finder
paste-chooser-system-linux = Ваш файловий менеджер
paste-chooser-system-linux-hint = Власне копіювання файлового менеджера

# Asked before an action that cannot be undone (S-68)
snapshot-forget-confirm = Забути цей знімок? З нього більше не можна буде відновити файли.
repo-prune-confirm = Залишити { $n } найновіших знімків і забути решту? Закріплені знімки зберігаються.
repo-key-remove-confirm = Відкликати ключ доступу «{ $name }»? Ним більше не можна буде відкрити цей репозиторій.
remote-remove-confirm = Вилучити бекенд «{ $name }» і його збережені облікові дані? Файли, що там зберігаються, не зачіпаються.
backup-source-remove-confirm = Вилучити це джерело резервного копіювання? Уже створені ним знімки залишаються в репозиторії.
schedule-remove-confirm = Вилучити цей розклад? Його також буде вилучено з планувальника завдань системи.
settings-profile-delete-confirm = Видалити профіль «{ $name }»?
resume-discard-one-confirm = Не відновлювати цю передачу? Її поступ буде відкинуто, і відновити її пізніше не вдасться.
resume-discard-all-confirm = Відкинути всі перервані передачі? Жодну з них не вдасться відновити пізніше.

# Settings ▸ Accessibility (2026-12-05)
settings-tab-accessibility = Доступність
settings-accessibility-hint = Кольори, що несуть значення, перефарбовуються для обраного режиму; кожне значення має також слово або знак.
settings-color-vision = Кольоровий зір
settings-color-vision-none = Стандартний
settings-color-vision-red-green = Червоно-зелений
settings-color-vision-blue-yellow = Синьо-жовтий
settings-color-vision-mono = Монохромний
settings-contrast = Контраст
settings-contrast-system = Як у системі
settings-contrast-normal = Звичайний
settings-contrast-high = Високий
settings-motion = Анімація
settings-motion-system = Як у системі
settings-motion-on = Зменшена
settings-motion-off = Повна
settings-text-size = Розмір тексту

# Roadmap 17.5aj — the copy chain: each copy from Explorer its own small panel.
chain-panel = Копіювання в ланцюжку
chain-waiting = Чекає своєї черги на цьому диску
chain-copying = Копіювання
chain-moving = Переміщення
chain-copying-verifying = Копіювання { $copied }% · Перевірка { $verified }%
chain-paused = Призупинено
chain-done = Готово
chain-done-problems = Готово, є проблеми
chain-failed = Помилка: { $reason }
chain-cancelled = Скасовано
chain-files = { $done } з { $total } файлів
chain-progress = Перебіг
chain-move = Перемістити ланцюжок (перетягніть або скористайтеся стрілками)
chain-expand = Показати в повному вікні
chain-close = Закрити
chain-cancel = Скасувати копіювання
chain-show-problems = Показати, що пішло не так
chain-in-window = Це копіювання з ланцюжка показано тут.
chain-restore = Повернути в ланцюжок

# The owner's choices, 2026-12-05: S3, R2, B2 and Google Cloud Storage held (docs/legal-review.md).
remote-kind-held = Недоступно: цей сервіс підписує запити запатентованим способом

# A copy a crash cut short (the owner's choice, 2026-12-05: its re-run finishes it).
status-interrupted = Перервано
history-status-interrupted = Перервано: запустіть знову, щоб завершити
