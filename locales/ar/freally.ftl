app-name = Freally File Manager v1.1.0
window-title = Freally File Manager v1.1.0
shred-ssd-advisory = تحذير: هذا الهدف موجود على قرص SSD. عمليات الكتابة فوق البيانات متعددة المرات لا تمسح ذاكرة الفلاش بشكل موثوق، لأن موازنة التآكل والتخصيص الزائد ينقلان البيانات بعيدًا عن عنوان الكتلة المنطقي. بالنسبة لوسائط الحالة الصلبة، يُفضّل استخدام ATA SECURE ERASE أو NVMe Format مع المسح الآمن أو التشفير الكامل للقرص مع التخلص من المفتاح.

# Global aggregate states (header pill)
state-idle = خامل
state-copying = جارٍ النسخ
state-verifying = جارٍ التحقق
job-copying-percent = النسخ { $percent }
job-verifying-percent = التحقق { $percent }
job-items-from = { $folder } — العناصر: { $count }
state-paused = متوقف مؤقتًا
state-error = خطأ

# Per-job states (row badge)
state-pending = في قائمة الانتظار
state-running = قيد التشغيل
state-cancelled = أُلغي
state-succeeded = اكتمل
state-failed = فشل

# Actions
action-pause = إيقاف مؤقت
action-resume = استئناف
action-cancel = إلغاء
action-pause-all = إيقاف كل المهام مؤقتًا
action-resume-all = استئناف كل المهام
action-cancel-all = إلغاء كل المهام
action-close = إغلاق
action-reveal = إظهار في المجلد
action-add-files = إضافة ملفات
action-add-folders = إضافة مجلدات

# Phase 13d — activity feed
activity-title = النشاط
activity-follow = تمرير تلقائي
activity-show-label = عرض
activity-show-all = كل العناصر
activity-follow-hint = إبقاء الملف الجاري نسخه ظاهرًا
activity-clear = مسح قائمة النشاط
activity-empty = لا يوجد نشاط للملفات بعد.
activity-after-done = عند الانتهاء:
activity-keep-open = إبقاء التطبيق مفتوحًا
activity-close-app = إغلاق التطبيق
activity-shutdown = إيقاف تشغيل الكمبيوتر
activity-logoff = تسجيل الخروج
activity-sleep = وضع السكون

# Phase 14 — preflight free-space dialog
preflight-block-title = لا توجد مساحة كافية في الوجهة
preflight-warn-title = مساحة منخفضة في الوجهة
preflight-unknown-title = تعذّر تحديد المساحة الحرة
preflight-unknown-body = المصدر أكبر من أن يُحتسب حجمه بسرعة أو أن وحدة تخزين الوجهة لم تستجب. يمكنك المتابعة؛ فحارس المساحة في المحرك سيوقف النسخ بشكل سليم إذا نفدت المساحة.
preflight-required = المطلوب
preflight-free = المتاح
preflight-reserve = المحجوز
preflight-shortfall = العجز
preflight-continue = المتابعة على أي حال
preflight-pick-subset = اختر ما تريد نسخه…
collision-modal-overwrite-older = الكتابة فوق الأقدم فقط

# Phase 14e — subset picker
subset-title = اختر المصادر المراد نسخها
subset-subtitle = لا تتسع كل المحددات في الوجهة. حدّد العناصر التي تريد نسخها؛ والباقي يبقى كما هو.
subset-loading = جارٍ قياس الأحجام…
subset-too-large = أكبر من أن يُحتسب
subset-budget = المتاح
subset-remaining = المتبقي
subset-confirm = نسخ المحدد
history-rerun-hint = إعادة تشغيل هذا النسخ — يعيد فحص كل ملف في شجرة المصدر
history-clear-all = مسح الكل
history-clear-all-confirm = انقر مجددًا للتأكيد
history-clear-all-hint = حذف كل صفوف السجل. يتطلب نقرة ثانية للتأكيد.
toast-history-cleared = تم مسح السجل (أُزيل { $count } صف)

# Phase 15 — source-list ordering in the drop staging dialog
drop-dialog-sort-label = الترتيب:
sort-custom = مخصص
sort-name-asc = الاسم أ ← ي (الملفات أولًا)
sort-name-desc = الاسم ي ← أ (الملفات أولًا)
sort-size-asc = الحجم من الأصغر (الملفات أولًا)
sort-size-desc = الحجم من الأكبر (الملفات أولًا)
sort-reorder = إعادة الترتيب
sort-move-top = نقل إلى الأعلى
sort-move-up = نقل لأعلى
sort-move-down = نقل لأسفل
sort-move-bottom = نقل إلى الأسفل

# Phase 16 — sort preset names for the Activity list (shorter
# wording than the DropStagingDialog variants; the Activity list
# is files-only so the "(files first)" suffix isn't relevant).
sort-name-asc-simple = الاسم أ ← ي
sort-name-desc-simple = الاسم ي ← أ
sort-size-asc-simple = الحجم من الأصغر
sort-size-desc-simple = الحجم من الأكبر
activity-sort-locked = الترتيب معطّل أثناء تشغيل عملية نسخ. أوقفها مؤقتًا أو انتظر انتهاءها، ثم غيّر الترتيب.

# Phase 17 — collision-policy picker in the DropStagingDialog
drop-dialog-collision-label = إذا كان الملف موجودًا بالفعل:
collision-policy-keep-both = الاحتفاظ بكليهما (إعادة تسمية النسخة الجديدة إلى ‎_2‎ و‎_3‎ …)
collision-policy-skip = تخطّي النسخة الجديدة
collision-policy-overwrite = الكتابة فوق الملف الموجود
collision-policy-overwrite-if-newer = الكتابة فوقه فقط إذا كان أحدث
collision-policy-prompt = السؤال في كل مرة

# Phase 18 — progress labels on the DropStagingDialog Start button
drop-dialog-busy-checking = جارٍ التحقق من المساحة الحرة…
drop-dialog-busy-enumerating = جارٍ عدّ الملفات…
drop-dialog-busy-starting = جارٍ بدء النسخ…
toast-enumeration-deferred = شجرة المصدر كبيرة — سيتم تخطّي قائمة الملفات المسبقة؛ ستظهر الصفوف تباعًا مع تقدّم المحرك فيها.

# Context menu (per-row right-click)
menu-pause = إيقاف مؤقت
menu-resume = استئناف
menu-cancel = إلغاء
menu-remove = إزالة من قائمة الانتظار
menu-reveal-source = إظهار المصدر في المجلد
menu-reveal-destination = إظهار الوجهة في المجلد

# Header / toolbar
header-eta-label = الوقت المتبقي المقدّر
header-toolbar-label = عناصر التحكم العامة

# Footer
footer-queued = مهام نشطة
footer-total-bytes = قيد النقل
footer-errors = أخطاء
footer-history = السجل

# Empty state
empty-title = أفلِت الملفات أو المجلدات لنسخها
empty-hint = اسحب العناصر إلى النافذة. سنطلب منك تحديد وجهة، ثم نضيف مهمة لكل مصدر إلى قائمة الانتظار.
empty-region-label = قائمة المهام

# Details drawer
details-drawer-label = تفاصيل المهمة
details-source = المصدر
details-destination = الوجهة
details-state = الحالة
details-bytes = البايتات
details-files = الملفات
details-speed = السرعة
details-eta = الوقت المتبقي
details-error = الخطأ

# Drop dialog
drop-dialog-title = نقل العناصر المُفلتة
drop-dialog-subtitle = { $count } عنصر جاهز للنقل. اختر مجلد وجهة للبدء.
drop-dialog-mode = العملية
drop-dialog-copy = نسخ
drop-dialog-move = نقل
drop-dialog-pick-destination = اختيار الوجهة
drop-dialog-change-destination = تغيير الوجهة
drop-dialog-start-copy = بدء النسخ
drop-dialog-start-move = بدء النقل

# ETA placeholders
eta-calculating = جارٍ الحساب…
eta-unknown = غير معروف

# Toast messages
toast-job-done = اكتمل النقل
toast-copy-queued = أُضيف النسخ إلى قائمة الانتظار
toast-move-queued = أُضيف النقل إلى قائمة الانتظار
toast-error-resolved = تم حل الخطأ
toast-collision-resolved = تم حل التعارض
toast-elevated-unavailable = إعادة المحاولة بصلاحيات مرتفعة ستتوفر في المرحلة 17 — غير متاحة بعد
toast-clipboard-files-detected = توجد ملفات في الحافظة — اضغط اختصار اللصق لنسخها عبر Freally File Manager
toast-clipboard-no-files = لا توجد ملفات في الحافظة للصقها
toast-error-log-exported = تم تصدير سجل الأخطاء

# Error modal (Phase 8)
error-modal-title = فشل أحد عمليات النقل
error-modal-retry = إعادة المحاولة
error-modal-retry-elevated = إعادة المحاولة بصلاحيات مرتفعة
error-modal-skip = تخطّي
error-modal-skip-all-kind = تخطّي كل الأخطاء من هذا النوع
error-modal-abort = إيقاف الكل
error-modal-path-label = المسار
error-modal-code-label = الرمز
error-drawer-pending-count = أخطاء أخرى في الانتظار
error-drawer-toggle = طيّ أو توسيع

# Error-kind labels (Phase 8). Source of truth — engine maps each
# `CopyErrorKind` to one of these keys via `localized_key()`.
err-not-found = الملف غير موجود
err-permission-denied = تم رفض الإذن
err-disk-full = قرص الوجهة ممتلئ
err-interrupted = تمت مقاطعة العملية
err-verify-failed = فشل التحقق بعد النسخ
err-path-escape = تم رفض المسار — يحتوي على أجزاء للمجلد الأصل (..) أو بايتات غير مسموح بها
err-path-too-long = المسار أطول مما يحتمله Windows (أكثر من 259 حرفًا)
err-path-invalid-encoding = تم رفض المسار — تحتوي السلسلة على ترميز UTF-8 غير صالح / أحرف استبدال
err-helper-invalid-json = استلم المساعد المميّز بيانات JSON مشوّهة؛ يتم تجاهل هذا الطلب
err-helper-grant-out-of-band = يجب معالجة GrantCapabilities عبر حلقة تشغيل المساعد، وليس عبر المعالج عديم الحالة
err-helper-root-proof = لم يتمكن المساعد ذو الصلاحيات من إثبات أنه يعمل بصلاحيات root، لذلك لم يُستخدم
err-randomness-unavailable = فشل مولّد الأرقام العشوائية لنظام التشغيل؛ تعذّر إنشاء معرّف جلسة
err-sparseness-mismatch = تعذّر الحفاظ على التخطيط المتفرّق في الوجهة
err-io-other = خطأ إدخال/إخراج غير معروف

# Collision modal (Phase 8)
collision-modal-title = الملف موجود بالفعل
collision-modal-overwrite = الكتابة فوقه
collision-modal-overwrite-if-newer = الكتابة فوقه إذا كان أحدث
collision-modal-skip = تخطّي
collision-modal-keep-both = الاحتفاظ بكليهما
collision-modal-rename = إعادة التسمية…
collision-modal-apply-to-all = تطبيق على الكل
collision-modal-source = المصدر
collision-modal-destination = الوجهة
collision-modal-size = الحجم
collision-modal-modified = آخر تعديل
collision-modal-hash-check = تجزئة سريعة (SHA-256)
collision-modal-hash-computing = جارٍ الحساب…
collision-modal-hash-identical = متطابقة
collision-modal-hash-different = مختلفة
collision-modal-rename-placeholder = اسم ملف جديد
collision-modal-confirm-rename = إعادة التسمية

# Error log drawer (Phase 8)
error-log-title = سجل الأخطاء
error-log-empty = لم تُسجَّل أي أخطاء
error-log-export-csv = تصدير CSV
error-log-export-txt = تصدير نص
error-log-clear = مسح السجل
error-log-col-time = الوقت
error-log-col-job = المهمة
error-log-col-path = المسار
error-log-col-code = الرمز
error-log-col-message = الرسالة
error-log-col-resolution = الحل

# History drawer (Phase 9)
history-title = السجل
history-empty = لم تُسجَّل أي مهام بعد
history-unavailable = سجل النسخ غير متاح. تعذّر على التطبيق فتح مخزن SQLite عند بدء التشغيل.
history-filter-any = أي
history-filter-kind = النوع
history-filter-status = الحالة
history-filter-text = بحث
history-refresh = تحديث
history-export-csv = تصدير CSV
history-purge-30 = تطهير ما يزيد عن 30 يومًا
history-rerun = إعادة التشغيل
history-detail-open = التفاصيل
history-detail-title = تفاصيل المهمة
history-detail-empty = لم تُسجَّل أي عناصر
history-col-date = التاريخ
history-col-kind = النوع
history-col-src = المصدر
history-col-dst = الوجهة
history-col-files = الملفات
history-col-size = الحجم
history-col-status = الحالة
history-col-duration = المدة
history-col-error = الخطأ
toast-history-exported = تم تصدير السجل
toast-history-rerun-queued = أُضيفت إعادة التشغيل إلى قائمة الانتظار

# Totals drawer (Phase 10)
footer-totals = الإجماليات
totals-title = الإجماليات
totals-loading = جارٍ تحميل الإجماليات…
totals-card-bytes = إجمالي البايتات المنسوخة
totals-card-files = الملفات
totals-card-jobs = المهام
totals-card-avg-rate = متوسط معدّل النقل
totals-errors = أخطاء
totals-spark-title = آخر 30 يومًا
# MT
totals-window-bytes = تم النسخ
totals-window-busiest = أكثر الأيام نشاطًا
totals-kinds-title = حسب النوع
totals-saved-title = الوقت الموفَّر (تقديري)
totals-saved-note = تقديري مقارنةً بنسخ مدير ملفات أساسي لنفس حجم العمل.
totals-reset = إعادة تعيين الإحصائيات
totals-reset-confirm = سيؤدي هذا إلى حذف كل المهام والعناصر المخزّنة. هل تريد المتابعة؟
totals-reset-confirm-yes = نعم، أعد التعيين
toast-totals-reset = تمت إعادة تعيين الإحصائيات

# Phase 11a — i18n core: surface remaining user-visible strings so
# every string on a main-window screen flows through Fluent.

# Header language switcher (temporary placement — folds into
# Settings → General in Phase 12).
header-language-label = اللغة
header-language-title = تغيير اللغة

# Job-kind labels. History filter, Totals breakdown, and history
# rows all map wire-format `kind` strings to these labels.
kind-copy = نسخ
kind-move = نقل
kind-delete = حذف
kind-secure-delete = حذف آمن
# MT
kind-verify = تحقق

# History status labels. Distinct from `state-*` because the
# history wire format uses plain `running`/`succeeded`/... rather
# than the live `JobState` enum the queue exposes.
status-running = قيد التشغيل
status-succeeded = نجح
status-failed = فشل
status-cancelled = أُلغي
# Per-item status (not job-level): `ok` / `skipped` are only
# reachable from the history detail view.
status-ok = موافق
status-skipped = تم التخطّي

# History drawer: search field placeholder + purge toast.
history-search-placeholder = /path
toast-history-purged = تم تطهير { $count } مهمة أقدم من 30 يومًا

# User-facing command-layer validation errors. The Rust side
# returns these keys when input is missing; the toast layer looks
# them up rather than showing the raw English.
err-source-required = يجب توفير مسار مصدر واحد على الأقل.
err-destination-empty = مسار الوجهة فارغ.
err-source-empty = مسار المصدر فارغ.

# Localised duration formatting for the Totals drawer and ETA
# fields. `{ $ms }`, `{ $s }`, `{ $m }`, `{ $h }` are integer
# placeables — the formatter passes pre-computed values in.
duration-lt-1s = < ثانية واحدة
duration-ms = { $ms } مل.ث
duration-seconds = { $s } ث
duration-minutes-seconds = { $m } د { $s } ث
duration-hours-minutes = { $h } س { $m } د
duration-zero = 0 ث

# Rate unit. Appended to a formatted byte size. Some languages
# render this with a leading space ("Ko/s"); keep it translatable
# even though the SI-derived "/s" is near-universal.
rate-unit-per-second = { $size }/ث

# Phase 11b — Settings modal skeleton. Phase 12 expanded this into a
# full six-tab preferences window; the `settings-phase-12-hint` key
# is retired in favour of `settings-tab-profiles` + concrete labels.
settings-title = الإعدادات
settings-tab-general = عام
settings-tab-appearance = المظهر
settings-section-language = اللغة
settings-phase-12-hint = ستصل إعدادات إضافية (السمة، إعدادات النقل الافتراضية، خوارزمية التحقق، الملفات الشخصية) في المرحلة 12.

# Phase 12 — full Settings window keys. Grouped by tab so the
# human-review pass can pick one section at a time. Every field
# label and every option label that the user will actually read
# has its own key; dynamic wire values (enum discriminants like
# "auto" / "prefer") stay untranslated on the wire.

settings-loading = جارٍ تحميل الإعدادات…
settings-tab-transfer = النقل
settings-tab-filters = عوامل التصفية
settings-tab-shell = الصدفة
settings-tab-advanced = متقدم
settings-tab-updater = التحديثات
settings-tab-profiles = الملفات الشخصية

# Opt-in anonymous bug reporting (Havoc standard)
# MT
settings-tab-bugreport = الإبلاغ عن خطأ

# Phase 51 — end-to-end encrypted collaboration
# MT
settings-tab-collab = التعاون
collab-intro = تُشفَّر الملفات التي تشاركها بحيث لا يفتحها إلا الأشخاص المدرجون هنا. لكل شخص مفتاحه الخاص، ولا توجد كلمة مرور مشتركة.
collab-forward-only = إزالة شخص تغيّر من يستطيع فتح الملفات المشفَّرة بعد ذلك، ولا تستعيد ما كان بإمكانه قراءته سابقًا.
collab-members = الأشخاص
collab-none = لم يُضَف أحد بعد.
collab-label = الاسم
collab-recipient = مفتاحه العام
collab-add = إضافة
collab-remove = إزالة
collab-remove-confirm = إزالة { $name }؟ يحتفظ بأي ملف كان يستطيع فتحه؛ والملفات المختومة من الآن تستثنيه.
collab-generate = إنشاء مفتاح لشخص
collab-identity-once = انسخه الآن — يُعرض مرة واحدة فقط وهو الطريقة الوحيدة لفتح الملفات المشتركة:
collab-files-heading = ملفات الفريق
collab-files-hint = اختم ملفًا ليتمكن كل عضو من فتحه، أو افتح ملفًا مختومًا لك بالسر الذي أُعطي لك.
collab-encrypt-file = تشفير ملف للفريق…
collab-your-secret = سر هويتك
collab-decrypt-file = فك تشفير ملف…
toast-collab-encrypted = تم تشفير الملف للفريق
toast-collab-decrypted = تم فك تشفير الملف
collab-sas-label = رمز التحقق
collab-sas-hint = اقرأ الرمز بصوت عالٍ للطرف الآخر. إذا تطابق الرمزان فكل منكما يملك مفتاح الآخر الحقيقي.

# Phase 53 — optional decoded video frames (user-supplied ffmpeg)
# MT
merge-heading = معاينات الفيديو
merge-compare-title = مقارنة النسختين
merge-compare-open = مقارنة
merge-compare-reading = جارٍ قراءة النسختين…
merge-compare-none = لا توجد معاينة لهذا النوع من الملفات.
merge-compare-existing = موجود مسبقًا
merge-compare-incoming = قادم
merge-compare-file = الملف الآن
merge-compare-kept = النسخة المحفوظة بجانبه
merge-image-blend = مزج
merge-image-changes = التغييرات
merge-image-stats = تغيّر { $changed } من البكسلات ({ $width } × { $height }).
merge-psd-same = لم تتغير أي طبقة.
merge-psd-added = مضافة
merge-psd-removed = محذوفة
merge-psd-repainted = أُعيد رسمها
merge-psd-visibility-changed = أُظهرت أو أُخفيت
merge-psd-undecodable = تعذرت مقارنتها
merge-audio-wave = { $side }: موجته، بطول { $seconds }
merge-audio-same = العينات متطابقة.
merge-audio-differs = تختلفان: بفارق { $delta } في الطول و{ $loudness } في متوسط الشدة.
merge-video-reencode = الطول والحجم نفسهما والبايتات مختلفة: غالبًا أُعيد ترميزه.
merge-video-differs = يختلف طولاهما بمقدار { $delta }.
merge-video-ffmpeg-off = فعّل معاينات الفيديو في الإعدادات ← التعاون لرؤية إطاراتهما.
merge-pdf-pages = الصفحات: { $delta }
merge-pdf-resized = صفحات غُيّر حجمها: { $pages }
merge-pdf-rotated = صفحات مُدارة: { $pages }
merge-ffmpeg-hint = يمكن لـ Freally عرض لقطات من الفيديو عند مقارنة النسخ. يتطلب ذلك ffmpeg وهو غير مضمَّن — ثبّته بنفسك وسيستخدمه Freally. كل شيء آخر يعمل بدونه.
merge-ffmpeg-enable = استخدام ffmpeg للقطات الفيديو
merge-ffmpeg-path = مسار ffmpeg (اتركه فارغًا للبحث في PATH)
merge-ffmpeg-found = تم العثور عليه
merge-ffmpeg-missing = لم يُعثر على ffmpeg. تظل مقارنة الفيديو تعمل، لكنها تعرض المدة والحجم وتفاصيل المسارات بدل الصور.
merge-ffmpeg-disabled = إطارات الفيديو معطّلة. فعّل ffmpeg في الإعدادات لمقارنة الصور.

collab-revoked = مُزالون
collab-no-roster = لا توجد قائمة أشخاص بعد. أضف شخصًا قبل مشاركة الملفات.
collab-admin-key-corrupt = تعذّرت قراءة مفتاح المسؤول المحفوظ. قد يكون تالفًا.

bugreport-intro = التقارير مجهولة ولا تُرسل تلقائيًا أبدًا. أنت تختار ما يُرسل وتضغط إرسال بنفسك — لا يوجد خادم نُشغّله.
bugreport-picture-ready = صورة لهذه النافذة موجودة في الحافظة. بعد فتح المشكلة أو الرسالة، اضغط Ctrl+V (أو Cmd+V على Mac) داخل نصها لإضافتها.
bugreport-pending = هناك تقرير تعطّل من تشغيل سابق في الانتظار.
bugreport-description-label = ماذا حدث؟
bugreport-include-crash = تضمين تقرير التعطّل
bugreport-preview-label = اعرض بالضبط ما سيُرسل
bugreport-send-github = فتح مسألة على GitHub
bugreport-send-gmail = فتح Gmail
bugreport-send-email = فتح تطبيق البريد لديّ
bugreport-dismiss-crash = تجاهل تقرير التعطّل
bugreport-simulate = محاكاة تقرير تعطّل


# General tab additions
settings-section-theme = السمة
# MT
settings-interface-sounds = أصوات الواجهة
# MT
settings-interface-sounds-volume = مستوى صوت الواجهة
settings-theme-auto = تلقائي
settings-theme-light = فاتح
settings-theme-dark = داكن
settings-start-with-os = التشغيل عند بدء تشغيل النظام
settings-single-instance = نسخة واحدة قيد التشغيل
settings-minimize-to-tray = التصغير إلى علبة النظام عند الإغلاق
settings-error-display-mode = نمط مطالبة الخطأ
settings-error-display-modal = نافذة منبثقة (تحجب التطبيق)
settings-error-display-drawer = درج (غير حاجب)
settings-error-display-mode-hint = النافذة المنبثقة توقف قائمة الانتظار حتى تتخذ قرارًا. الدرج يُبقي قائمة الانتظار تعمل ويتيح لك فرز الأخطاء في الزاوية.
settings-paste-shortcut = لصق الملفات عبر اختصار عام
settings-paste-shortcut-combo = مجموعة الاختصار
settings-paste-shortcut-hint = اضغط هذه المجموعة في أي مكان على نظامك للصق الملفات المنسوخة من Explorer / Finder / Files عبر Freally File Manager. يُترجم CmdOrCtrl إلى Cmd على macOS وCtrl على Windows / Linux.
settings-clipboard-watcher = مراقبة الحافظة بحثًا عن الملفات المنسوخة
settings-clipboard-watcher-hint = إظهار إشعار عند ظهور عناوين ملفات في الحافظة، للتلميح بأنه يمكنك اللصق عبر Freally File Manager. يفحص كل 500 مل.ث أثناء التفعيل.

# Transfer tab
settings-buffer-size = حجم المخزن المؤقت
settings-verify = التحقق بعد النسخ
settings-verify-off = إيقاف
settings-concurrency = التزامن
settings-concurrency-auto = تلقائي
settings-reflink = Reflink / المسارات السريعة
settings-reflink-prefer = تفضيل
settings-reflink-avoid = تجنّب reflink
settings-reflink-disabled = استخدام المحرك غير المتزامن دائمًا
settings-fsync-on-close = المزامنة إلى القرص عند الإغلاق (أبطأ، أكثر أمانًا)
settings-preserve-timestamps = الحفاظ على الطوابع الزمنية
settings-preserve-permissions = الحفاظ على الأذونات
settings-preserve-acls = الحفاظ على قوائم ACL
settings-preserve-sparseness = الحفاظ على الملفات المتفرّقة
settings-preserve-sparseness-hint = نسخ المقاطع المخصّصة فقط من الملفات المتفرّقة (أقراص الأجهزة الافتراضية، ملفات قواعد البيانات) بحيث تبقى الوجهة بنفس الحجم على القرص كالمصدر.
settings-force-parallel-chunks = نسخ متوازٍ متعدد الأجزاء (RAID/المصفوفات فقط)
settings-force-parallel-chunks-hint = يقسّم كل نسخة كبيرة إلى أجزاء متزامنة. يفيد فقط مع وجهات التوزيع/RAID/الشبكة؛ ويُبطئ قرص SSD/NVMe الواحد (-25% إلى -76%). اتركه معطّلاً ما لم تكن الوجهة مصفوفة أقراص متعددة.

# Shell tab
settings-context-menu = تمكين إدخالات قائمة سياق الصدفة
settings-intercept-copy = اعتراض معالج النسخ الافتراضي (Windows)
settings-intercept-copy-hint = عند التفعيل، يمر Ctrl+C / Ctrl+V في Explorer عبر Freally File Manager. سيصل التسجيل في المرحلة 14.
settings-notify-completion = الإشعار عند اكتمال المهمة
notice-job-done-title = اكتمل النقل
notice-job-done-body = { $name }: { $files } ملف، { $size }
notice-job-failed-title = فشل النقل
notice-job-failed-body = { $name }: { $error }


# Advanced tab
settings-log-level = مستوى السجل
settings-applies-next-start = يسري في المرة التالية التي يبدأ فيها التطبيق.
settings-log-off = إيقاف
settings-telemetry = القياس عن بُعد
settings-telemetry-never = أبدًا — بلا أي اتصال خارجي عند أي مستوى تسجيل
settings-error-policy = سياسة الأخطاء الافتراضية
settings-error-policy-ask = السؤال
settings-error-policy-skip = التخطّي
settings-error-policy-retry = إعادة المحاولة مع تأخير تصاعدي
settings-error-policy-abort = الإيقاف عند أول فشل
settings-history-retention = الاحتفاظ بالسجل (أيام)
settings-history-retention-hint = 0 = الاحتفاظ إلى الأبد. أي قيمة أخرى تطهّر المهام الأقدم تلقائيًا عند بدء التشغيل.
settings-database-path = مسار قاعدة البيانات
settings-database-path-default = (افتراضي — دليل بيانات نظام التشغيل)
settings-reset-all = إعادة التعيين إلى الإعدادات الافتراضية
settings-ok = موافق
settings-apply = تطبيق
settings-restore-defaults = استعادة الإعدادات الافتراضية
settings-unsaved-changes = تغييرات غير محفوظة
settings-reset-confirm = إعادة تعيين كل تفضيل إلى قيمته الافتراضية؟ لن تتأثر الملفات الشخصية.

# Profiles tab
settings-profiles-hint = احفظ الإعدادات الحالية تحت اسم؛ ثم حمّلها لاحقًا للعودة إليها دون لمس كل خيار على حدة.
settings-profile-name-placeholder = اسم الملف الشخصي
settings-profile-save = حفظ
settings-profile-import = استيراد…
settings-profile-load = تحميل
settings-profile-export = تصدير…
settings-profile-delete = حذف
settings-profile-empty = لم يُحفظ أي ملف شخصي بعد.
settings-profile-import-prompt = اسم الملف الشخصي المستورد:

# Toasts driven by Phase 12 profile actions
toast-settings-reset = تمت إعادة تعيين الإعدادات
toast-profile-saved = تم حفظ الملف الشخصي
toast-profile-loaded = تم تحميل الملف الشخصي
toast-profile-exported = تم تصدير الملف الشخصي
toast-profile-imported = تم استيراد الملف الشخصي

# Phase 14a — enumeration-time filters
settings-filters-hint = تخطّي الملفات وقت الإحصاء بحيث لا يفتحها المحرك إطلاقًا. تنطبق عناصر التضمين على الملفات فقط؛ بينما عناصر الاستبعاد تقلّم المجلدات المطابقة أيضًا.
settings-filters-enabled = تمكين عوامل التصفية لنسخ الأشجار
settings-filters-include-globs = أنماط التضمين
settings-filters-include-globs-placeholder = **/*.txt
settings-filters-include-globs-hint = نمط واحد في كل سطر. عند عدم تركها فارغة، يجب أن يطابق الملف نمط تضمين واحدًا على الأقل لينجو. يتم الدخول إلى المجلدات دائمًا.
settings-filters-exclude-globs = أنماط الاستبعاد
settings-filters-exclude-globs-placeholder = **/node_modules
settings-filters-exclude-globs-hint = نمط واحد في كل سطر. تقلّم المطابقات الشجرة الفرعية بأكملها للمجلدات؛ ويتم تخطّي الملفات المطابقة.
settings-filters-size-range = نطاق حجم الملف
settings-filters-min-size-bytes = الحجم الأدنى (بايت، فارغ = بلا حد أدنى)
settings-filters-max-size-bytes = الحجم الأقصى (بايت، فارغ = بلا حد أقصى)
settings-filters-date-range = نطاق وقت التعديل
settings-filters-min-mtime = مُعدّل في أو بعد
settings-filters-max-mtime = مُعدّل في أو قبل
settings-filters-attributes = بتات السمات
settings-filters-skip-hidden = تخطّي الملفات / المجلدات المخفية
settings-filters-skip-system = تخطّي ملفات النظام (Windows فقط)
settings-filters-skip-readonly = تخطّي الملفات للقراءة فقط

# Phase 15 — auto-update
settings-updater-hint = يتحقق Freally File Manager من التحديثات الموقّعة مرة واحدة في اليوم على الأكثر. تُثبَّت التحديثات عند إنهاء التطبيق التالي.
settings-updater-auto-check = التحقق من التحديثات عند التشغيل
settings-updater-channel = قناة الإصدار
settings-updater-channel-stable = مستقر
settings-updater-channel-beta = تجريبي (ما قبل الإصدار)
settings-updater-last-check = آخر تحقق
settings-updater-last-never = أبدًا
settings-updater-check-now = التحقق من التحديثات الآن
settings-updater-checking = جارٍ التحقق…
settings-updater-available = يتوفر تحديث
settings-updater-up-to-date = أنت تشغّل أحدث إصدار.
settings-updater-dismiss = تخطّي هذا الإصدار
settings-updater-dismissed = تم التخطّي
toast-update-available = يتوفر إصدار أحدث
toast-update-up-to-date = أنت بالفعل على أحدث إصدار

# Phase 19a — disk-backed file enumeration (a scan database on disk)
scan-progress-title = جارٍ الفحص…
scan-progress-stats = { $files } ملف · { $bytes } حتى الآن
scan-pause-button = إيقاف الفحص مؤقتًا
scan-resume-button = استئناف الفحص
scan-cancel-button = إلغاء الفحص
scan-cancel-confirm = إلغاء الفحص وتجاهل التقدّم؟
scan-db-header = قاعدة بيانات الفحص
scan-db-hint = قاعدة بيانات فحص على القرص للمهام التي تضم ملايين الملفات.
advanced-scan-hash-during = حساب المجاميع الاختبارية أثناء الفحص
advanced-scan-db-path = موقع قاعدة بيانات الفحص
advanced-scan-retention-days = حذف عمليات الفحص المكتملة تلقائيًا بعد (أيام)
advanced-scan-max-keep = الحد الأقصى لعدد قواعد بيانات الفحص المحتفظ بها

# Phase 19b — filesystem-snapshot source for locked files.
# A destination too long for Windows, and Windows' own long paths (2026-11-21).
settings-long-paths = مسارات أطول مما يحتمله Windows
settings-long-paths-keep = إبقاؤها طويلة
settings-long-paths-shorten = تقصير اسم الملف ليتسع
settings-long-paths-skip = تخطي الملف مع ذكر السبب
settings-long-paths-hint = أكثر من 259 حرفًا. ينسخ Freally مسارًا بأي طول؛ أما البرامج التي لا تقرأ المسارات الطويلة (ومنها المستكشف ما لم تُفعَّل المسارات الطويلة في Windows) فلا تستطيع فتحه. التقصير يُبقي بداية الاسم وامتداده.
settings-windows-long-paths = المسارات الطويلة في Windows
settings-windows-long-paths-on = مفعّلة
settings-windows-long-paths-off = معطّلة
settings-windows-long-paths-turn-on = تفعيل…
settings-windows-long-paths-hint = إعداد واحد للحاسوب كله: عند تفعيله تستطيع البرامج التي تقرأ المسارات الطويلة فتحها. يطلب Windows إذنك مرة واحدة.
settings-windows-long-paths-failed = لم تُفعَّل المسارات الطويلة في Windows: { $error }
settings-on-locked = عندما يكون الملف مقفلًا
settings-on-locked-ask = السؤال في المرة الأولى
settings-on-locked-retry = إعادة المحاولة لفترة وجيزة، ثم إظهار الخطأ
settings-on-locked-skip = تخطّي الملف المقفل
settings-on-locked-snapshot = استخدام لقطة لنظام الملفات
settings-on-locked-hint = القضاء على أخطاء "الملف قيد الاستخدام من قبل عملية أخرى". يلتقط Freally File Manager لقطة لوحدة تخزين المصدر (VSS على Windows، وZFS/Btrfs على Linux، وAPFS على macOS) ويقرأ من نسخة اللقطة.
settings-conflict-profiles-heading = ملفات التعارض
settings-conflict-profiles-hint = الملف المحفوظ من نافذة التعارض يجيب عن التعارضات بقواعده. الملف المختار هنا يُطبَّق على كل مهمة جديدة.
settings-conflict-profiles-none = لا شيء: اسأل عن كل تعارض
settings-conflict-profiles-empty = لم يُحفظ أي ملف بعد. احفظ واحدًا من نافذة التعارض.
settings-conflict-profiles-delete = حذف الملف { $name }
settings-conflict-profiles-delete-confirm = حذف ملف التعارض «{ $name }»؟
snapshot-prompt-title = هذا الملف قيد الاستخدام من قبل عملية أخرى
snapshot-prompt-body = برنامج آخر يبقي { $path } مفتوحًا للكتابة الحصرية. اختر كيف ينبغي لـ Freally File Manager التعامل مع هذا الملف والملفات المشابهة على نفس وحدة التخزين.
snapshot-source-active = 📷 جارٍ القراءة من لقطة { $kind } لـ { $volume }
snapshot-create-failed = تعذّر إنشاء لقطة لوحدة تخزين المصدر
snapshot-vss-needs-elevation = القراءة من لقطة VSS تتطلب إذن المسؤول. سيطلب منك Freally File Manager السماح بذلك.
snapshot-cleanup-failed = أبلغ مساعد اللقطات عن فشل في التنظيف — قد تبقى نسخة ظل متبقية على وحدة التخزين.

# Phase 20 — durable resume journal.
resume-prompt-title = استئناف عمليات النقل السابقة؟
resume-prompt-body = اكتشف Freally File Manager { $count } عملية نقل غير مكتملة من جلسة سابقة. اختر ما تريد فعله بكل منها.
resume-prompt-resume = استئناف
resume-prompt-resume-all = استئناف الكل
resume-discard-one = عدم الاستئناف
resume-discard-all = تجاهل الكل
resume-aborted-hash-mismatch = أول { $offset } بايت في الوجهة لا تطابق المصدر — إعادة البدء من البداية.
settings-auto-resume = استئناف المهام المُقاطَعة تلقائيًا دون مطالبة
settings-auto-resume-hint = تخطّي مطالبة الاستئناف عند بدء التشغيل وإعادة إضافة كل مهمة غير مكتملة بصمت إلى قائمة الانتظار. مُعطّل افتراضيًا.

# Phase 21 — bandwidth shaping (GCRA token bucket + schedule + auto-throttle).
settings-tab-network = الشبكة
settings-network-hint = حدّ معدّل النقل لإبقاء بقية الشبكة قابلة للاستخدام. طبّقه على نطاق عام، أو اتبع جدولًا يوميًا، أو تفاعل تلقائيًا مع اتصالات Wi-Fi محدودة الاستخدام / البطارية / الخلوية.
settings-network-mode = حدّ النطاق الترددي
settings-network-mode-off = إيقاف (بلا حد)
settings-network-mode-fixed = قيمة ثابتة
settings-network-mode-schedule = استخدام جدول
settings-network-cap-mbps = الحد الأقصى (م.ب/ث)
settings-network-schedule = الجدول (تنسيق rclone)
settings-network-schedule-hint = حدود HH:MM,rate مفصولة بمسافات بيضاء بالإضافة إلى قواعد يومية اختيارية Mon-Fri,rate. المعدّلات: 512k و10M و2G وoff وunlimited. مثال: 08:00,512k 18:00,10M Sat-Sun,unlimited.
settings-network-schedule-valid = تمت قراءة { $count } قاعدة.
settings-network-schedule-invalid = ليس جدولًا بعد: { $error }
settings-network-auto-header = التقييد التلقائي
settings-network-auto-metered = على Wi-Fi محدود الاستخدام
settings-network-auto-battery = على البطارية
settings-network-auto-cellular = على الاتصال الخلوي
settings-network-auto-unchanged = عدم التجاوز
settings-network-auto-pause = إيقاف عمليات النقل مؤقتًا
settings-network-auto-cap = التقييد إلى قيمة ثابتة
shape-badge-paused = متوقف مؤقتًا
shape-badge-tooltip = حدّ النطاق الترددي نشط — انقر لفتح الإعدادات ← الشبكة
shape-badge-source-schedule = مجدول
shape-badge-source-metered = محدود الاستخدام
shape-badge-source-battery = على البطارية
shape-badge-source-cellular = خلوي
shape-badge-source-settings = نشط
shape-error-schedule-invalid = تنسيق الجدول غير صالح: { $message }

# Phase 22 — aggregate conflict dialog v2 (thumbnails, per-pattern
# rules, and reusable conflict profiles). Every key below is user-
# visible text in the `ConflictBatchModal.svelte` component.
conflict-batch-title = { $count } تعارضات ملفات في { $jobname }
conflict-batch-state-pending = معلّق
conflict-batch-state-resolved = تم الحل
conflict-batch-action-overwrite = الكتابة فوقه
conflict-batch-action-skip = تخطّي
conflict-batch-action-keep-both = الاحتفاظ بكليهما
conflict-batch-action-newer-wins = الأحدث يفوز
conflict-batch-action-larger-wins = الأكبر يفوز
conflict-batch-bulk-apply-selected = تطبيق على المحدد
conflict-batch-bulk-apply-extension = تطبيق على كل ما يحمل هذا الامتداد
conflict-batch-bulk-apply-glob = تطبيق على النمط المطابق…
conflict-batch-bulk-apply-remaining = تطبيق على كل المتبقي
conflict-batch-bulk-glob-placeholder = مثل **/*.tmp
conflict-batch-save-profile = حفظ هذه القواعد كملف شخصي…
conflict-batch-profile-placeholder = اسم الملف الشخصي
conflict-batch-matched-rule = عبر القاعدة '{ $rule }' ← { $action }
conflict-batch-empty = تم حل كل التعارضات
conflict-batch-source-vs-destination = المصدر مقابل الوجهة
conflict-batch-source-label = المصدر
conflict-batch-destination-label = الوجهة
conflict-batch-size-label = الحجم
conflict-batch-modified-label = آخر تعديل
conflict-batch-close = إغلاق
conflict-batch-profile-saved = تم حفظ ملف التعارضات الشخصي

# Phase 23 — sparse-file preservation. The toast fires once per
# destination volume when the filesystem can't preserve holes; the
# warning line is surfaced in the job detail drawer so the user knows
# the dst is larger on disk than the source was.
sparse-not-supported-title = الوجهة تملأ الملفات المتفرّقة
sparse-not-supported-body = لا يدعم { $dst_fs } الملفات المتفرّقة. كُتبت الفجوات في المصدر على هيئة أصفار، لذا أصبحت الوجهة أكبر على القرص.
# A move into a folder already there leaves the source folders it emptied (Apple's US 8,694,550; the owner's choice, 2026-12-07).
move-folders-kept = تُركت مجلدات المصدر التي أُفرغت في مكانها: { $count }، في { $path }. احذفها عندما لا تعود بحاجة إليها.
sparse-warning-densified = تم الحفاظ على التخطيط المتفرّق: نُسخت المقاطع المخصّصة فقط.
sparse-warning-mismatch = عدم تطابق في التخطيط المتفرّق — قد تكون الوجهة أكبر من المتوقع.

# Phase 24 — security-metadata preservation. The Mark-of-the-Web
# (Zone.Identifier ADS) toggle is security-sensitive: turning it off
# lets a downloaded executable shed its SmartScreen / Office Protected
# View flag on copy, which is why the tooltip carries an explicit
# warning. AppleDouble fallback emits `._<filename>` sidecars on
# destination filesystems that can't hold the foreign metadata.
settings-preserve-security-metadata = الحفاظ على بيانات الأمان الوصفية
settings-preserve-security-metadata-hint = التقاط تدفقات البيانات الوصفية الخارجية وإعادة تطبيقها (NTFS ADS / xattrs / POSIX ACLs / سياقات SELinux / إمكانات ملفات Linux / تشعّبات موارد macOS) في كل نسخة.
settings-preserve-motw = الحفاظ على Mark-of-the-Web (علامة التنزيل من الإنترنت)
settings-preserve-motw-hint = أساسي للأمان. يستخدم SmartScreen وOffice Protected View هذا التدفق للتحذير من الملفات المنزَّلة من الإنترنت. تعطيله يتيح لملف تنفيذي منزَّل التخلص من علامة مصدره عند النسخ وتجاوز ضمانات نظام التشغيل.
settings-preserve-posix-acls = الحفاظ على قوائم POSIX ACL والسمات الموسّعة
settings-preserve-posix-acls-hint = نقل سمات user.* / system.* / trusted.* الموسّعة وقوائم التحكم في الوصول POSIX عبر النسخ.
settings-preserve-selinux = الحفاظ على سياقات SELinux
settings-preserve-selinux-hint = نقل علامة security.selinux عبر النسخ بحيث تستطيع الخدمات العاملة تحت سياسات MAC الوصول إلى الملف.
settings-preserve-resource-forks = الحفاظ على تشعّبات موارد macOS ومعلومات Finder
settings-preserve-resource-forks-hint = نقل تشعّب الموارد القديم ومعلومات FinderInfo (علامات الألوان، بيانات Carbon الوصفية) عبر النسخ.
settings-appledouble-fallback = استخدام ملف AppleDouble الجانبي على أنظمة الملفات غير المتوافقة
meta-translated-to-appledouble = البيانات الوصفية الخارجية مخزّنة في ملف AppleDouble الجانبي (._{ $ext })

# Phase 25 — two-way sync with vector-clock conflict detection.
# The drawer lists configured sync pairs; each pair runs an
# independent reconciliation round against a per-pair `.freally-sync.db`
# state store. Concurrent edits from a common ancestor surface as
# conflicts rather than silent overwrites; the losing side's content
# is preserved as `name.sync-conflict-YYYYMMDD-HHMMSS-<host>.ext`.
footer-sync = المزامنة
sync-drawer-title = مزامنة ثنائية الاتجاه
sync-drawer-hint = أبقِ مجلدين متزامنين دون كتابة فوق صامتة. تظهر التعديلات المتزامنة كتعارضات يمكنك حلها.
sync-add-pair = إضافة زوج
sync-add-cancel = إلغاء
sync-refresh = تحديث
sync-add-save = حفظ الزوج
sync-add-saving = جارٍ الحفظ…
sync-add-missing-fields = التسمية والمسار الأيسر والمسار الأيمن كلها مطلوبة.
sync-remove-confirm = إزالة زوج المزامنة هذا؟ يتم الحفاظ على قاعدة بيانات الحالة؛ ولا تُمس المجلدات.
sync-field-label = التسمية
sync-field-label-placeholder = مثل المستندات ↔ NAS
sync-field-left = المجلد الأيسر
sync-field-left-placeholder = اختر أو الصق مسارًا مطلقًا
sync-field-right = المجلد الأيمن
sync-field-right-placeholder = اختر أو الصق مسارًا مطلقًا
sync-field-mode = الوضع
sync-mode-two-way = ثنائي الاتجاه
sync-mode-mirror-left-to-right = نسخ مطابق (الأيسر ← الأيمن)
sync-mode-mirror-right-to-left = نسخ مطابق (الأيمن ← الأيسر)
sync-mode-contribute-left-to-right = إسهام (الأيسر ← الأيمن، بلا حذف)
sync-no-pairs = لم يتم تكوين أي أزواج مزامنة بعد. انقر "إضافة زوج" للبدء.
sync-loading = جارٍ تحميل الأزواج المكوّنة…
sync-never-run = لم يُشغَّل قط
sync-running = قيد التشغيل
sync-reading = جارٍ قراءة المجلدات…
sync-progress = { $done } من { $total } ملف
sync-run-now = التشغيل الآن
sync-cancel = إلغاء
sync-remove-pair = إزالة
sync-view-conflicts = عرض التعارضات ({ $count })
sync-conflicts-heading = التعارضات
sync-no-conflicts = لا توجد تعارضات من التشغيل الأخير.
sync-winner = الفائز
sync-side-left-to-right = الأيسر
sync-side-right-to-left = الأيمن
sync-conflict-kind-concurrent-write = تعديل متزامن
sync-conflict-kind-delete-edit = حذف ↔ تعديل
sync-conflict-kind-add-add = أُضيف من كلا الجانبين
sync-conflict-kind-corrupt-equal = تباعد المحتوى دون كتابة جديدة
sync-resolve-keep-left = الاحتفاظ بالأيسر
sync-resolve-keep-right = الاحتفاظ بالأيمن
sync-resolve-keep-both = الاحتفاظ بكليهما
sync-pause = إيقاف مؤقت
sync-resume = استئناف
sync-engine-tri-tree = محرك التعارض ثلاثي الأشجار
sync-engine-tri-tree-hint = يحسم كل تعارض من الجانبين وآخر حالة مشتركة بينهما. يُطبَّق من التشغيل التالي لكل زوج.
sync-error-prefix = خطأ في المزامنة

# Phase 26 — real-time mirror watcher. "Live mirror" starts a
# filesystem watcher on the pair's left side; every debounced event
# triggers a re-sync. The watcher filters vim swap files / Office
# lock files / atomic-save temp names so one logical save becomes
# exactly one sync round.
live-mirror-start = بدء النسخ المطابق المباشر
live-mirror-stop = إيقاف النسخ المطابق المباشر
live-mirror-watching = قيد المراقبة
live-mirror-toggle-hint = إعادة المزامنة تلقائيًا عند كل تغيير مكتشف في نظام الملفات. خيط خلفي واحد لكل زوج نشط.
watch-event-prefix = تغيير في الملف
watch-overflow-recovered = فاض مخزن المراقب المؤقت؛ يُعاد الإحصاء للتعافي

# Phase 27 — content-defined chunk store. Enables delta-resume (a
# retry only re-writes chunks that actually changed) and same-job
# dedup (files sharing content blocks store those blocks once). The
# store is disk-backed under `<data-dir>/chunks/` by default and is
# the foundation for the Phase 49–51 moonshot repository phases.
chunk-store-section = مخزن الأجزاء
chunk-store-enable = تمكين مخزن الأجزاء (استئناف تفاضلي وإزالة تكرار)
chunk-store-enable-hint = يقسّم كل ملف منسوخ حسب المحتوى (FastCDC) ويخزّن الأجزاء بعنونة المحتوى. تعيد المحاولات كتابة الأجزاء المتغيّرة فقط؛ والملفات ذات المحتوى المشترك تُزال تكراراتها تلقائيًا.
chunk-store-location = موقع مخزن الأجزاء
chunk-store-max-size = الحجم الأقصى لمخزن الأجزاء
chunk-store-prune = تقليم الأجزاء الأقدم من (أيام)
chunk-store-savings = تم توفير { $gib } غ.ب عبر إزالة تكرار الأجزاء
chunk-store-disk-usage = استخدام { $size } عبر { $chunks } جزء

# Phase 28 — tray-resident Drop Stack. The stack is a persistent list
# of paths gathered from multiple sources (Explorer drag, main-window
# context menu, CLI, drag onto the Drop Stack window) that the user
# can dispatch to a destination in one go.
dropstack-window-title = Drop Stack
dropstack-tray-open = Drop Stack
tray-show = إظهار
tray-quit = إنهاء
dropstack-empty-title = Drop Stack فارغ
dropstack-empty-hint = اسحب الملفات إلى هنا من Explorer لإضافتها.
dropstack-add-to-stack = إضافة إلى Drop Stack
dropstack-copy-all-to = نسخ الكل إلى…
dropstack-move-all-to = نقل الكل إلى…
dropstack-clear = مسح المكدّس
dropstack-remove-row = إزالة من المكدّس
dropstack-path-missing-toast = أُفلت { $path } — لم يعد الملف موجودًا.
dropstack-always-on-top = إبقاء Drop Stack في المقدمة دائمًا
dropstack-show-tray-icon = إظهار أيقونة Freally File Manager في علبة النظام
dropstack-open-on-start = فتح Drop Stack تلقائيًا عند بدء التطبيق
dropstack-count = { $count } مسار

# Phase 29 — spring-loaded folders + native DnD polish. The Settings
# → General tab carries the knobs; DropTarget / DestinationPicker
# Svelte components use the dropzone-* keys at runtime.
settings-dnd-heading = السحب والإفلات
settings-dnd-spring-load = فتح المجلدات تلقائيًا أثناء السحب
settings-dnd-spring-delay = تأخير الفتح التلقائي (مل.ث)
settings-dnd-thumbnails = إظهار صور مصغّرة أثناء السحب
settings-dnd-invalid-highlight = إبراز أهداف الإفلات غير الصالحة
dropzone-invalid-title = ليس هدف إفلات صالحًا
dropzone-invalid-readonly = الوجهة للقراءة فقط
dropzone-picker-title = اختر وجهة
dropzone-picker-up = للأعلى
dropzone-picker-path = المسار الحالي
dropzone-picker-root = الجذور
dropzone-picker-use-this = استخدام هذا المجلد
dropzone-picker-empty = لا توجد مجلدات فرعية
dropzone-picker-cancel = إلغاء

# Phase 30 — cross-platform path translation. Settings → Transfer
# exposes these under a "Cross-platform compatibility" subsection.
translate-heading = التوافق بين المنصات
translate-unicode-label = توحيد ترميز Unicode
translate-unicode-auto = الكشف التلقائي عن الوجهة
translate-unicode-windows = NFC (Windows / Linux)
translate-unicode-macos = الإبقاء كما هو (macOS / APFS)
translate-line-endings-label = ترجمة نهايات الأسطر للملفات النصية
translate-line-endings-allowlist = امتدادات الملفات النصية
reserved-name-label = التعامل مع الأسماء المحجوزة في Windows
reserved-name-suffix = إلحاق "_" (CON.txt ← CON_.txt)
reserved-name-reject = الرفض والتحذير
long-path-label = استخدام بادئة المسار الطويل في Windows (\\?\) عند تجاوز 260 حرفًا
long-path-hint = بعض مشاركات الشبكة والأدوات القديمة لا تحترم مساحة الأسماء \\?\.

# Phase 31 — power-aware copying. Settings → Power & State tab + the
# header badge that renders "⏸ Paused — Zoom call detected" when the
# runner's power subscriber has paused or capped due to a policy match.
power-heading = الطاقة والحالة
power-enabled = تمكين القواعد المراعية للطاقة
power-battery-label = على البطارية
power-metered-label = على Wi-Fi محدود الاستخدام
power-cellular-label = على الاتصال الخلوي
power-presentation-label = أثناء العرض التقديمي (Zoom / Teams / Keynote)
power-fullscreen-label = عندما يكون تطبيق ما في وضع ملء الشاشة
power-thermal-label = عند تقييد وحدة المعالجة بسبب الحرارة
power-rule-continue = المتابعة بكامل السرعة
power-rule-pause = إيقاف كل المهام مؤقتًا
power-rule-cap = تقييد النطاق الترددي
power-rule-cap-percent = التقييد إلى نسبة من المعدّل الحالي
power-reason-on-battery = على البطارية
power-reason-metered-network = شبكة محدودة الاستخدام
power-reason-cellular-network = شبكة خلوية
power-reason-presenting = وضع العرض التقديمي
power-reason-fullscreen = تطبيق بملء الشاشة
power-reason-thermal-throttling = وحدة المعالجة تُقيَّد حراريًا

# Phase 31b — ambient power badge
# MT
power-badge-paused = موقوف مؤقتًا
power-badge-capped = مقيَّد
power-badge-tooltip = هناك سياسة طاقة تقيّد عمليات النقل. افتح الإعدادات ← الطاقة.


# Phase 32 — cloud backend matrix via OpenDAL. Settings → Remotes
# tab + the Add-backend wizard that writes one entry per remote into
# the keychain-backed credential store.
remote-heading = الواجهات الخلفية البعيدة
remote-add = إضافة واجهة خلفية
remote-list-empty = لم يتم تكوين أي واجهات خلفية بعيدة
remote-test = اختبار الاتصال
remote-test-success = نجح الاتصال
remote-test-failed = فشل الاتصال
remote-remove = إزالة الواجهة الخلفية
remote-key = مفتاح الكائن على { $name }
remote-key-placeholder = مفتاح الكائن (مجلد/اسم.امتداد)
remote-upload = رفع ملف…
remote-download = تنزيل…
remote-uploaded = أُرسل { $key } ({ $size })
remote-downloaded = جُلب { $key } ({ $size })
remote-transfers-running = عمليات نقل جارية: { $count }
remote-name-label = الاسم المعروض
remote-kind-label = نوع الواجهة الخلفية
remote-save = حفظ الواجهة الخلفية
remote-cancel = إلغاء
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
backend-local-fs = نظام الملفات المحلي
cloud-config-bucket = الحاوية
cloud-config-region = المنطقة
cloud-config-endpoint = عنوان URL لنقطة النهاية
cloud-config-root = مسار الجذر
cloud-error-invalid-config = تكوين الواجهة الخلفية غير صالح
cloud-error-network = خطأ شبكة أثناء الاتصال بالواجهة الخلفية
cloud-error-not-found = لم يُعثر على الكائن في المسار المطلوب
cloud-error-permission = رفضت الواجهة الخلفية البعيدة الإذن
cloud-error-keychain = فشل الوصول إلى سلسلة مفاتيح نظام التشغيل
settings-tab-remotes = الأجهزة البعيدة
settings-tab-mobile = الجوال

# Phase 33 — mount Freally File Manager's chunk store + history archive as a
# read-only filesystem (FUSE / WinFsp). Surfaced by the History tab
# context menu's "Mount snapshot" action + the Settings → Advanced
# "Mount latest on launch" toggle.
mount-heading = تركيب اللقطة
mount-action-mount = تركيب اللقطة
mount-action-unmount = إلغاء التركيب
mount-status-mounted = مُركَّبة في { $path }
mount-error-unsafe-mountpoint = مسار نقطة التركيب غير آمن
mount-error-mountpoint-not-empty = يجب أن تكون نقطة التركيب دليلًا فارغًا
mount-error-backend-unavailable = الواجهة الخلفية للتركيب غير متاحة على هذا النظام
mount-error-archive-read = فشلت قراءة الأرشيف
mount-picker-title = اختر دليل نقطة التركيب
mount-toast-mounted = تم تركيب اللقطة في { $path }
mount-toast-unmounted = تم إلغاء تركيب اللقطة
mount-toast-failed = فشل التركيب: { $reason }
settings-mount-heading = تركيب اللقطات
settings-mount-hint = إظهار أرشيف السجل كنظام ملفات للقراءة فقط. تربط المرحلة 33b تدفق المشغّل؛ وتصل الواجهات الخلفية FUSE/WinFsp على مستوى النواة في المرحلة 33c.
settings-mount-on-launch = تركيب أحدث لقطة عند التشغيل
settings-mount-on-launch-path = مسار نقطة التركيب
settings-mount-on-launch-path-placeholder = مثل C:\Mounts\freally

# Phase 34 — enterprise-grade audit log export + WORM (write-once-read-
# many) tamper-resistance. Settings → Advanced → Audit log collects the
# format + destination + rotation + WORM toggle; runtime records job and
# file events into the tamper-evident chain-hashed sink.
settings-audit-heading = سجل التدقيق
settings-audit-hint = سجل لكل مهمة وحدث ملف للإضافة فقط ويكشف العبث. تشمل التنسيقات CSV وJSON-lines وRFC 5424 Syslog وArcSight CEF وQRadar LEEF.
settings-audit-enable = تمكين تسجيل التدقيق
settings-audit-format = تنسيق السجل
settings-audit-format-json-lines = JSON lines (الافتراضي الموصى به)
settings-audit-format-csv = CSV (مناسب لجداول البيانات)
settings-audit-format-syslog = Syslog (RFC 5424)
settings-audit-format-cef = CEF (ArcSight)
settings-audit-format-leef = LEEF 2.0 (IBM QRadar)
settings-audit-file-path = مسار ملف السجل
settings-audit-file-path-placeholder = مثل C:\ProgramData\Freally\audit.log
settings-audit-max-size = التدوير بعد (بايت، 0 = أبدًا)
settings-audit-worm = تمكين وضع WORM (الكتابة مرة والقراءة عدة مرات)
settings-audit-worm-hint = يطبّق علامة الإضافة فقط الخاصة بالمنصة (Linux chattr +a، وmacOS chflags uappnd، وسمة القراءة فقط في Windows) بعد كل إنشاء أو تدوير. حتى المسؤول يجب أن يمسح العلامة صراحةً لاقتطاع السجل.
settings-audit-test-write = اختبار الكتابة
settings-audit-verify-chain = التحقق من السلسلة
settings-audit-verify-file = تحقق من سجل آخر…
settings-audit-status-writing = الكتابة إلى { $path } ({ $bytes } حتى الآن).
settings-audit-status-closed = تعذر فتح السجل، لذا لا يُكتب شيء. تحقق من مساره.
toast-audit-test-write-ok = نجح اختبار الكتابة لسجل التدقيق
toast-audit-verify-ok = تم التحقق من سلامة سلسلة التدقيق
toast-audit-verify-failed = أبلغ التحقق من سلسلة التدقيق عن عدم تطابق

# Phase 35 — destination encryption via age (X25519 / passphrase /
# SSH) + on-the-fly zstd compression with a per-extension deny
# heuristic. Surfaced through Settings → Transfer → Encryption +
# Compression; engine short-circuits to the crypt pipeline when
# either stage is active.
settings-crypt-heading = التشفير والضغط
settings-crypt-status-encrypting = كما حُفظ: النسخ الجديدة مشفرة لـ { $count } مستلم ({ $kinds }).
settings-crypt-status-not-encrypting = كما حُفظ: النسخ الجديدة غير مشفرة.
settings-crypt-status-compressing = مضغوطة بالمستوى { $level }، مع ترك { $skipped } نوعًا من الملفات المضغوطة مسبقًا كما هي.
settings-crypt-status-not-compressing = غير مضغوطة.
settings-crypt-hint = تحويل محتوى الملفات قبل وصولها إلى الوجهة. يستخدم التشفير تنسيق age؛ ويستخدم الضغط zstd ويمكنه تخطّي الوسائط المضغوطة مسبقًا حسب الامتداد.
settings-crypt-encryption-mode = التشفير
settings-crypt-encryption-off = إيقاف
settings-crypt-encryption-passphrase = عبارة مرور (مطالبة عند بدء النسخ)
settings-crypt-encryption-recipients = مفاتيح المستلمين من ملف
settings-crypt-encryption-hint = تُحفظ عبارات المرور في الذاكرة فقط طوال مدة النسخ. تسرد ملفات المستلمين مفتاحًا عامًا واحدًا من نوع age1… أو ssh- في كل سطر.
settings-crypt-recipients-file = مسار ملف المستلمين
settings-crypt-recipients-file-placeholder = مثل C:\Users\me\recipients.txt
settings-crypt-compression-mode = الضغط
settings-crypt-compression-off = إيقاف
settings-crypt-compression-always = دائمًا
settings-crypt-compression-smart = ذكي (تخطّي الوسائط المضغوطة مسبقًا)
settings-crypt-compression-hint = يتخطّى الوضع الذكي صيغ jpg وmp4 وzip و7z والصيغ المشابهة التي لا تستفيد من zstd. ويضغط الوضع الدائم كل ملف بالمستوى المختار.
settings-crypt-compression-level = مستوى zstd (1-22)
settings-crypt-compression-level-hint = الأرقام الأقل أسرع؛ والأرقام الأعلى تضغط بقوة أكبر. المستوى 3 يطابق الإعداد الافتراضي لواجهة zstd.
compress-footer-savings = 💾 { $original } ← { $compressed } (تم توفير { $percent }%)
compress-savings-toast = تم الضغط بنسبة { $percent }% (تم توفير { $bytes })
crypt-toast-recipients-loaded = تم تحميل { $count } من مستلمي التشفير
crypt-toast-recipients-error = فشل تحميل المستلمين: { $reason }
crypt-toast-passphrase-required = يحتاج التشفير إلى عبارة مرور قبل بدء النسخ
crypt-toast-passphrase-set = تم التقاط عبارة مرور التشفير
crypt-footer-encrypted-badge = 🔒 مشفّر (age)
crypt-footer-compressed-badge = 📦 مضغوط (zstd)

# Phase 36 — freally CLI surface. Documented exit codes + the
# user-facing strings for plan/apply/verify/config. Help text stays
# in English (engineering accessibility) but error / info / status
# strings are localized so a localized desktop installation surfaces
# CLI errors in the same language as the GUI.
cli-help-tagline = Freally File Manager CLI — نسخ ومزامنة وتحقق وتدقيق دقيق على مستوى البايت للملفات لخطوط أنابيب CI/CD.
cli-help-exit-codes = رموز الخروج: 0 نجاح، 1 خطأ، 2 معلّق، 3 تعارض، 4 فشل تحقق، 5 شبكة، 6 إذن، 7 قرص ممتلئ، 8 إلغاء، 9 تكوين.
cli-error-bad-args = يتطلب copy/move مصدرًا واحدًا على الأقل ووجهة
cli-error-unknown-algo = خوارزمية تحقق غير معروفة: { $algo }
cli-error-missing-spec = ‏--spec مطلوب لـ plan/apply
cli-error-spec-parse = فشل تحليل jobspec ‏{ $path }: { $reason }
cli-error-spec-empty-sources = قائمة مصادر jobspec فارغة
cli-info-shape-recorded = تم تسجيل شكل النطاق الترددي "{ $rate }"؛ يُفرض عبر freally-shape
cli-info-stub-deferred = { $command } مُجدول لربط متابعة المرحلة 36
cli-plan-summary = الخطة: { $actions } إجراء، { $bytes } بايت؛ { $already_done } جاهز بالفعل
cli-plan-pending = تُبلغ الخطة عن إجراءات معلّقة؛ أعد التشغيل بـ `apply` للتنفيذ
cli-plan-already-done = تُبلغ الخطة بعدم وجود ما يلزم فعله (متكافئ)
cli-apply-success = اكتمل apply دون أخطاء
cli-apply-failed = اكتمل apply مع خطأ واحد أو أكثر
cli-verify-ok = نجح التحقق: { $algo } { $digest }
cli-verify-failed = فشل التحقق لـ { $path } ({ $algo })
cli-config-set = تعيين { $key } = { $value }
cli-config-reset = إعادة تعيين { $key } إلى الافتراضي
cli-config-unknown-key = مفتاح تكوين غير معروف: { $key }
cli-completions-emitted = تمت طباعة إكمالات الصدفة لـ { $shell } إلى stdout

# Phase 37 — desktop-side mobile companion. Settings → Mobile panel
# strings + the SAS-confirmation modal + push-notification toasts.
# The actual mobile UI lives in the Phase 37 follow-up Tauri Mobile
# target; the phone displays its own localized SAS prompt.
settings-mobile-heading = رفيق الجوال
settings-mobile-hint = اقترِن بهاتف iPhone أو Android لتصفّح السجل، وبدء الملفات الشخصية المحفوظة وjobspecs المرحلة 36، وتلقّي إشعارات الاكتمال.
settings-mobile-pair-toggle = السماح بالاقترانات الجديدة
settings-mobile-pair-active = خادم الاقتران نشط — امسح رمز QR بتطبيق Freally File Manager للجوال
settings-mobile-pair-connecting = A phone is connecting — comparing codes in a moment…
settings-mobile-pair-button = بدء الاقتران
settings-mobile-revoke-button = إلغاء
settings-mobile-no-pairings = لا توجد أجهزة مقترنة بعد
settings-mobile-pair-port = منفذ الربط (0 = اختيار منفذ حر)
pair-sas-prompt = يجب أن تُظهر كلتا الشاشتين نفس الرموز التعبيرية الأربعة. اضغط مطابقة إذا تطابقت.
pair-sas-confirm = مطابقة
pair-sas-reject = عدم تطابق — إلغاء
pair-toast-success = تم الاقتران مع { $device }
pair-toast-failed = فشل الاقتران: { $reason }
push-toast-sent = تم إرسال إشعار دفع إلى { $device }
push-toast-failed = فشل إرسال الإشعار إلى { $device }: { $reason }

# Phase 38 — aggregate destination dedup + reflink fallback ladder.
# Settings → Transfer → Dedup panel + per-job-row badges (⚡
# Reflinked / 🔗 Hardlinked / 🧩 Chunk-shared / 📋 Copied) +
# pre-pass dedup-scan modal.
settings-dedup-heading = إزالة تكرار الوجهة
settings-dedup-hint = عندما يتشارك المصدر والوجهة وحدة تخزين، يستطيع Freally File Manager استنساخ الملفات على مستوى نظام الملفات بدلًا من نسخ البايتات. الـ reflink فوري وآمن؛ والـ hardlink أسرع لكن الاسمين يتشاركان الحالة.
settings-dedup-mode-auto = سلّم تلقائي (reflink ← hardlink ← chunk ← نسخ)
settings-dedup-mode-reflink-only = reflink فقط
settings-dedup-mode-hardlink-aggressive = حازم (reflink + hardlink حتى على الملفات القابلة للكتابة)
settings-dedup-mode-off = معطّل (نسخ بايت دائمًا)
settings-dedup-hardlink-policy = سياسة hardlink
settings-dedup-prescan = فحص مسبق لشجرة الوجهة بحثًا عن محتوى مكرّر
dedup-badge-reflinked = ⚡ مرتبط بـ reflink
dedup-badge-hardlinked = 🔗 مرتبط بـ hardlink
dedup-badge-chunk-shared = 🧩 جزء مشترك
dedup-badge-copied = 📋 منسوخ
phase42-paranoid-verify-label = تحقق مفرط
phase42-paranoid-verify-hint = يُسقط الصفحات المخزّنة مؤقتًا للوجهة ويعيد القراءة من القرص لكشف أكاذيب ذاكرة الكتابة والتلف الصامت. أبطأ بنحو 50% من التحقق الافتراضي؛ معطّل افتراضيًا.
phase42-sharing-violation-retries-label = محاولات إعادة المحاولة على ملفات المصدر المقفلة
phase42-sharing-violation-retries-hint = عدد مرات إعادة المحاولة عندما تبقي عملية أخرى ملف المصدر مفتوحًا بقفل حصري. يتضاعف التأخير في كل محاولة (50 مل.ث / 100 مل.ث / 200 مل.ث افتراضيًا). الافتراضي 3، مطابقًا لـ Robocopy /R:3.
phase42-cloud-placeholder-warning = { $name } ملف OneDrive سحابي فقط. سيؤدي نسخه إلى بدء تنزيل — يصل إلى { $size } عبر اتصال شبكتك.
phase42-defender-exclusion-hint = لأقصى معدّل نقل، أضِف مجلد الوجهة إلى استثناءات Microsoft Defender قبل عمليات النقل الكبيرة. راجع docs/PERFORMANCE_TUNING.md.

# Phase 39 — Browser-accessible recovery UI. Settings → Advanced
# exposes these strings; the recovery server itself renders askama
# templates that always read English — these eight keys are the
# Settings prose the user actually reads in their preferred locale.
settings-recovery-heading = واجهة الاسترداد عبر الويب
settings-recovery-hint = صفحة في متصفحك لرؤية سجل النسخ عندما لا تفتح هذه النافذة. تطلب رمزها.
settings-recovery-running = يعمل على المنفذ { $port }.
settings-recovery-stopped = لا يعمل.
settings-recovery-rotate-confirm = إنشاء رمز جديد؟ ستتوقف الروابط والإشارات المرجعية بالرمز القديم.
settings-recovery-enable = تمكين واجهة الاسترداد عبر الويب
settings-recovery-bind-address = عنوان الربط
settings-recovery-port = المنفذ (0 = اختيار منفذ حر)
settings-recovery-show-url = إظهار عنوان URL والرمز المميّز
settings-recovery-rotate-token = تدوير الرمز المميّز
settings-recovery-allow-non-loopback = السماح بالربط على غير loopback
settings-recovery-non-loopback-warning = تحذير: تمكين الربط على غير loopback يعرّض واجهة الاسترداد لشبكتك المحلية. أي شخص يعرف الرمز المميّز يمكنه تصفّح سجل نسخك. ضعها خلف TLS أو وكيل عكسي إذا كانت الشبكة المحلية غير موثوقة.

# Phase 40 — SMB compression negotiation + cloud-VM offload helper.
# 6 SMB keys (header badge + Settings prose) + 6 cloud-offload keys
# (Remotes tab wizard for cross-cloud copy templates).
smb-compress-badge = 🗜 ضغط SMB: { $algo }
smb-compress-badge-tooltip = حركة الشبكة إلى هذه الوجهة يتم ضغطها أثناء النقل (SMB 3.1.1).
smb-compress-toast-saved = تم توفير { $bytes } عبر الشبكة
smb-compress-algo-unknown = خوارزمية غير معروفة
settings-smb-compress-heading = ضغط شبكة SMB
settings-smb-compress-hint = التفاوض تلقائيًا على ضغط حركة SMB 3.1.1 على وجهات UNC. مكسب مجاني على الوصلات البطيئة؛ ويُتجاهل على الوجهات المحلية.
cloud-offload-heading = مساعد التفريغ عبر جهاز افتراضي سحابي
cloud-offload-hint = عند النسخ مباشرةً بين سحابتين، أنشئ قالب نشر يشغّل النسخ من جهاز افتراضي عابر صغير في السحابة — فلا تمر البايتات عبر شبكة حاسوبك المحمول مطلقًا.
cloud-offload-render-button = إنشاء القالب
cloud-offload-copy-clipboard = نسخ إلى الحافظة
cloud-offload-template-format = تنسيق القالب
cloud-offload-self-destruct-warning = يتوقف الجهاز الافتراضي تلقائيًا بعد { $minutes } دقيقة — أكّد دور IAM والمنطقة قبل النشر.

# Phase 41 — animated before/after tree-diff preview. The `Preview
# changes` modal renders the rolled-up plan before the engine starts
# work; 14 keys cover the title, the summary header / counts, the
# row-reason labels, and the two action buttons.
preview-modal-title = معاينة التغييرات
preview-summary-header = ما الذي سيحدث
preview-category-additions = { $count } إضافة
preview-category-replacements = { $count } استبدال
preview-category-skips = { $count } تم تخطّيها
preview-category-conflicts = { $count } تعارض
preview-category-unchanged = { $count } دون تغيير
preview-bytes-to-transfer = { $bytes } للنقل
preview-reason-source-newer = المصدر أحدث
preview-reason-dest-newer = الوجهة أحدث — سيتم التخطّي
preview-reason-content-different = المحتوى مختلف
preview-reason-identical = مطابق للمصدر
preview-button-run = تشغيل الخطة
preview-button-reduce = تقليص خطتي…

# Phase 42 — perceptual-hash visual-similarity dedup. Eight keys cover
# the pre-copy "looks visually identical" warning + the Settings panel.
perceptual-warn-title = يبدو متطابقًا بصريًا
perceptual-warn-body = يبدو أن { $name } في الوجهة يطابق صورة المصدر. هل تريد المتابعة في النسخ على أي حال؟
perceptual-warn-keep-both = الاحتفاظ بكليهما
perceptual-warn-skip = تخطّي هذا الملف
perceptual-warn-overwrite = الكتابة فوقه على أي حال
perceptual-settings-heading = إزالة التكرار حسب التشابه البصري
perceptual-settings-hint = اكتشاف الصور المتطابقة بصريًا في الوجهة قبل الكتابة فوقها. التجزئة إدراكية (تتعرّف على الصورة نفسها وقد أُعيد حفظها بتنسيق مختلف)، وليست دقيقة على مستوى البايت.
perceptual-settings-threshold-label = عتبة التحذير (أقل = مطابقة أكثر صرامة)

# Phase 42 Part B — per-file rolling versions (Time Machine for any
# destination). 8 keys cover the version-list panel + retention picker.
version-list-heading = الإصدارات السابقة
version-list-empty = لا توجد إصدارات سابقة لهذا الملف
version-list-restore = استعادة هذا الإصدار
version-retention-heading = الاحتفاظ بالإصدارات السابقة عند الكتابة فوقها
version-retention-none = الاحتفاظ بكل إصدار إلى الأبد
version-retention-last-n = الاحتفاظ بآخر { $n } إصدار
version-retention-older-than-days = إسقاط الإصدارات الأقدم من { $days } يومًا
version-retention-gfs = كل ساعة { $h } · يوميًا { $d } · أسبوعيًا { $w } · شهريًا { $m }

# Phase 43 — forensic chain-of-custody manifests + BLAKE3 verified
# streaming. 14 keys cover the Settings → Provenance panel
# (heading, hint, toggles, TSA URL, signing-key management) plus
# the post-job manifest notification + the verify command's two
# headline result lines.
provenance-settings-heading = سلسلة عهدة جنائية
provenance-settings-hint = وقّع كل مهمة نسخ ببيان BLAKE3 + ed25519. يستطيع المراجعون إعادة تجزئة شجرة الوجهة لاحقًا وإثبات عدم تغيّر أي بايت منذ النسخ.
provenance-settings-enable-default = توقيع كل مهمة جديدة افتراضيًا
provenance-settings-show-after-job = إظهار البيان بعد كل مهمة مكتملة
provenance-settings-tsa-url-label = عنوان URL الافتراضي لهيئة الطوابع الزمنية RFC 3161
provenance-settings-tsa-url-hint = اختياري. عند التعيين، تحمل البيانات طابعًا زمنيًا مجانيًا من TSA يثبت وجود البايتات في هذه اللحظة الزمنية. اتركه فارغًا للتخطّي.
provenance-settings-keys-heading = مفاتيح التوقيع
provenance-settings-keys-generate = إنشاء مفتاح جديد
provenance-settings-keys-import = استيراد مفتاح…
provenance-settings-keys-export = تصدير المفتاح العام…
provenance-job-completed-title = تم حفظ بيان المصدر
provenance-job-completed-body = تم توقيع { $count } ملف ← { $path }
provenance-verify-clean = البيان صالح لـ { $count } ملف؛ التوقيع { $sig }؛ جذر Merkle سليم.
provenance-verify-tampered = البيان غير صالح — { $tampered } تم العبث بها، { $missing } مفقودة.
# Roadmap 17.5t — the forensic tab, wired: its key, its manifests.
# MT
provenance-job-completed-unsigned-body = تم تسجيل { $count } ملفات، دون توقيع ← { $path }
provenance-stamp-failed = كُتب البيان دون ختم زمني: { $reason }
provenance-settings-keys-none = لا يوجد مفتاح توقيع بعد: تُكتب البيانات دون توقيع.
provenance-settings-keys-locked = مفتاح التوقيع على هذا المحرّك محفوظ في ملف بيانات الاعتماد: افتح قفله في جزء السحابة لتوقيع البيانات الوصفية.
provenance-settings-keys-replace-confirm = استبدال مفتاح التوقيع؟ تبقى البيانات الموقعة بالمفتاح القديم قابلة للتحقق بمفتاحه العام فقط.
provenance-settings-keys-made = تم إنشاء مفتاح توقيع جديد.
provenance-settings-keys-imported = تم استيراد مفتاح التوقيع.
provenance-settings-keys-exported = تم حفظ المفتاح العام.

# Phase 44 — SSD-aware whole-drive sanitize (NVMe Sanitize / OPAL
# Crypto Erase) + the per-file shred refusal on copy-on-write
# filesystems. 16 keys cover the new "Drive sanitize" Settings
# subsection and the localized error messages.
sanitize-heading = مسح آمن لكامل القرص
sanitize-hint = تمسح NVMe Sanitize وOPAL Crypto Erase وATA Secure Erase قرص فلاش على طبقة البرنامج الثابت خلال أجزاء من الثانية. الكتابة فوق الملف الواحد بلا معنى على الفلاش — والتمزيق متعدد المرات يستهلك NAND فقط. استخدم هذا للمسح الفعلي.
sanitize-pick-device = اختر القرص المراد مسحه
sanitize-mode-label = طريقة المسح الآمن
sanitize-mode-nvme-format = NVMe Format (مع المسح الآمن)
sanitize-mode-nvme-sanitize-block = NVMe Sanitize — مسح بالكتل (بطيء، لكل خلية)
sanitize-mode-nvme-sanitize-crypto = NVMe Sanitize — مسح تشفيري (فوري)
sanitize-mode-ata-secure-erase = ATA Secure Erase (أقراص SATA SSD القديمة)
sanitize-mode-opal-crypto-erase = TCG OPAL Crypto Erase (الأقراص ذاتية التشفير)
sanitize-mode-apfs-crypto-erase = APFS Crypto Erase (تدوير مفتاح FileVault، macOS فقط)
sanitize-confirm-1 = هذا يدمّر كل بايت على { $device }. لا يمكن التراجع.
sanitize-confirm-2 = أُدرك أن كل الأقسام وكل الملفات وكل اللقطات على { $device } ستصبح غير قابلة للقراءة بشكل دائم.
sanitize-confirm-3 = اكتب اسم طراز القرص للمتابعة: { $model }
sanitize-running = جارٍ مسح { $device } ({ $mode }) — قد يستغرق هذا من أجزاء من الثانية (المسح التشفيري) إلى عشرات الدقائق (المسح بالكتل). لا توقف التشغيل.
sanitize-completed = اكتمل المسح الآمن — أصبح { $device } فارغًا الآن.
ssd-honest-shred-meaningless = التمزيق للملف الواحد على نظام ملفات بالكتابة عند النسخ (Btrfs / ZFS / APFS) لا يمكنه الوصول إلى الكتل الأساسية. استخدم بدلًا من ذلك المسح الآمن لكامل القرص مع تدوير مفتاح التشفير الكامل للقرص.
ssd-honest-advisory = هذا الملف موجود على فلاش. الكتابة فوق الملف الواحد تستهلك NAND ولا تضمن أن الخلايا الأصلية غير قابلة للاسترداد. للبيانات الحساسة، امسح كامل القرص بأمان.

# Phase 44.1f post-review — placeholder toast for SanitizeTab
# buttons whose Tauri IPC has not yet landed.
sanitize-action-staged = المرحلة 44.1 — سيصل ربط IPC لهذا الإجراء في التزام لاحق.

# Phase 45.3 — named-queue tab strip (Subfeature A). Tabs surface
# once the QueueRegistry holds at least one queue; the synthesised
# default tab keeps legacy single-queue jobs reachable.
queue-tab-default = افتراضي
queue-tab-empty-state = قوائم انتظار المهام
queue-badge-tooltip = المهام المعلّقة والجارية في قائمة الانتظار هذه

# Phase 45.4 — drag-progress-merge (Subfeature B). Drag a queue tab
# onto another to merge their job lists. The default tab is neither
# draggable nor a drop target; only registry queues participate.
queue-drag-hint = اسحب فوق قائمة انتظار أخرى للدمج
queue-merge-confirm = أفلِت للدمج
queue-merge-toast = تم دمج قوائم الانتظار

# Phase 45.5 — F2-queue UX (Subfeature C). F2 toggles
# `auto_enqueue_next` so every fresh enqueue piles into the running
# queue rather than spawning a parallel one. Status pill renders in
# the Footer; pulsing dot renders on the running tab.
queue-f2-active-hint = وضع F2: كل إضافة جديدة تذهب إلى هذه القائمة
queue-f2-toggled-on = وضع قائمة F2 مفعّل — الإضافات الجديدة تنضم إلى القائمة الجارية
queue-f2-toggled-off = وضع قائمة F2 معطّل — الإضافات الجديدة تنشئ قوائم انتظار متوازية
queue-f2-status-bar = وضع قائمة F2: مفعّل

# Phase 45.6 — tray destination targets (Subfeature D). Pinned
# destinations appear in the OS tray menu; clicking one arms it as
# the active drop target so the next file drop bypasses the
# DropStagingDialog. Settings → General hosts the list editor.
tray-target-section-title = وجهات علبة النظام
tray-target-section-hint = تظهر الوجهات المثبّتة في قائمة علبة النظام. انقر إحداها لتجهيزها كهدف الإفلات التالي.
tray-target-empty = لم تُثبَّت أي وجهات لعلبة النظام بعد.
tray-target-remove = إزالة
tray-target-add-label = التسمية
tray-target-add-path = المسار أو عنوان URI للواجهة الخلفية
tray-target-add = إضافة
tray-target-armed-toast = أفلِت ملفك التالي لإرساله إلى { $label }
tray-target-active-pill = ← { $label }

# Phase 45.7 follow-up — pinned-destination validation errors. The
# `queue_pin_destination` IPC returns these Fluent keys verbatim
# when input fails the IPC-boundary checks; the toast layer renders
# them via `t(...)` (Toast.svelte detects kebab-case-lowercase and
# routes through the locale table). Phase 17e's `err-path-escape` /
# `err-destination-empty` cover the path-traversal + empty cases for
# a routed job (`start_copy`); the keys below are pin-specific.
err-pinned-destination-label-empty = لا يمكن أن تكون تسمية وجهة علبة النظام فارغة.
err-pinned-destination-path-empty = لا يمكن أن يكون مسار وجهة علبة النظام فارغًا.
err-pinned-destination-label-too-long = تسمية وجهة علبة النظام طويلة جدًا (بحد أقصى 64 حرفًا).
err-pinned-destination-path-too-long = مسار وجهة علبة النظام طويل جدًا (بحد أقصى 1024 حرفًا).
err-pinned-destination-label-invalid = تحتوي تسمية وجهة علبة النظام على أحرف غير مسموح بها (سطر جديد أو رجوع أو NUL).
err-pinned-destination-path-invalid = يحتوي مسار وجهة علبة النظام على أحرف غير مسموح بها (سطر جديد أو رجوع أو NUL).
err-pinned-destination-too-many = لقد بلغت حد 50 وجهة لعلبة النظام. أزِل واحدة لإضافة أخرى.

# Phase 46.6 — Settings → Plugins tab. The IPC layer in
# `apps/freally-ui/src-tauri/src/plugin_commands.rs` enumerates the
# per-user plugin store under `<config_dir>/plugins/`; the
# `PluginsTab.svelte` component renders these strings against the
# returned manifest + grant state.
settings-tab-plugins = الإضافات
plugin-heading = الإضافات
plugin-hint = توسّع إضافات WASM المعزولة Freally File Manager بخطافات مخصّصة. تعمل كل إضافة ضمن حدود لوحدة المعالجة والذاكرة لكل استدعاء، ولا ترى سوى إمكانات المضيف التي تمنحها لها.
plugin-list-empty = لم تُثبَّت أي إضافات بعد.
plugin-enabled = مفعّلة
plugin-disabled = معطّلة
plugin-hooks = الخطافات
plugin-capabilities = الإمكانات
plugin-no-capabilities = (لا شيء)
plugin-directory = الموقع
plugin-install-from-file = التثبيت من ملف…
plugin-install-from-url = التثبيت من عنوان URL…
plugin-url-wasm = عنوان URL لـ WASM
plugin-url-manifest = عنوان URL للبيان
plugin-url-hash = تجزئة BLAKE3
plugin-url-preview = معاينة
plugin-url-confirm = تأكيد التثبيت

# Phase 31b — power-policy settings (Power tab).
settings-tab-power = الطاقة
settings-power-hint = تقييد أو إيقاف النسخ حسب حالة الطاقة: البطارية، الشبكات محدودة الاستهلاك/الخلوية، أثناء العرض/ملء الشاشة، أو عند خفض تردد المعالج حرارياً.
settings-power-enabled = تفعيل التقييد حسب الطاقة
settings-power-battery = على البطارية
settings-power-metered = على شبكة محدودة الاستهلاك
settings-power-cellular = على الشبكة الخلوية
settings-power-presentation = أثناء العرض التقديمي
settings-power-fullscreen = في وضع ملء الشاشة
settings-power-thermal = عند الخفض الحراري
settings-power-continue = متابعة
settings-power-pause = إيقاف مؤقت
err-server-not-implemented = وضع الخادم غير متاح بعد.
err-webhook-not-implemented = تسليم الـ Webhook غير متاح بعد.

# Phase 47 — "why is this slow?" diagnostics (bottleneck badge + tooltip).
bottleneck-source-io = المصدر I/O
bottleneck-dest-io = الوجهة I/O
bottleneck-network = الشبكة
bottleneck-antivirus = مكافح الفيروسات
bottleneck-cpu = CPU
bottleneck-thermal = حراري
bottleneck-unknown = غير معروف
diag-aria = عنق الزجاجة: { $cause }
diag-tooltip = مقيَّد بـ { $cause } · { $rate }
diag-spark-aria = الإنتاجية خلال الدقيقة الأخيرة
diag-keeping-up = مواكب
diag-label = التشخيص

# Phase 48 — server mode + observability (Settings → Server).
settings-tab-server = الخادم
server-hint = شغّل Freally File Manager كخادم ملفات بلا واجهة. اختر البروتوكولات التي تريد إتاحتها، واضبط العنوان والمجلد المراد تقديمه، واطلب المصادقة اختياريًا.
server-protocols = البروتوكولات
server-bind-addr = عنوان الربط
server-root = المجلد المقدَّم
server-readonly = للقراءة فقط (رفض التحميل والحذف)
server-auth-mode = المصادقة
server-auth-none = لا شيء
server-auth-bearer = رمز Bearer
server-auth-basic = أساسية (اسم المستخدم + كلمة المرور)
server-auth-token = الرمز
server-auth-user = اسم المستخدم
server-auth-password = كلمة المرور
otel-endpoint = نقطة نهاية OpenTelemetry
webhook-section = Webhooks
webhook-url = عنوان Webhook
webhook-add = إضافة Webhook
webhook-remove = إزالة
webhook-empty = لم تُهيَّأ أي webhooks.
webhook-pushover-token = رمز Pushover
webhook-pushover-user = مستخدم Pushover
server-start = بدء الخادم
server-stop = إيقاف الخادم
server-status-running = يعمل على { $addr }
server-status-stopped = متوقف
server-metrics-url = المقاييس
err-server-no-protocols = اختر بروتوكولًا واحدًا على الأقل قبل بدء الخادم.
err-server-bind = تعذّر ربط عنوان الخادم. قد يكون قيد الاستخدام بالفعل.

# درج المكتبة (Phase 49) — عرض موحَّد للمستودع المعنون بالمحتوى.
footer-library = المكتبة
library-title = المكتبة
library-loading = جارٍ تحميل المستودع…
library-unavailable = المستودع غير متوفر
library-tab-live = مباشر
library-tab-snapshots = اللقطات
library-hero-savings = يقدّم { $effective } فعلية · تم توفير { $pct }
library-hero-empty = تم تخزين { $chunks } جزء — لا توجد لقطات بعد
library-stat-stored = مُخزَّن على القرص
library-stat-effective = البيانات الفعلية
library-stat-snapshots = اللقطات
library-stat-chunks = أجزاء فريدة
library-snapshot-empty = لا توجد لقطات بعد
library-snapshot-files = { $n } ملف
repo-kind-copy = نسخ
repo-kind-sync = مزامنة
repo-kind-version = إصدار
repo-kind-backup = نسخ احتياطي
# Phase 49o — snapshot diff / compare.
library-tab-compare = مقارنة
repo-change-added = مُضاف
repo-change-removed = محذوف
repo-change-modified = مُعدّل
repo-change-unchanged = لا تغييرات
repo-diff-summary = { $added } مُضاف · { $removed } محذوف · { $modified } مُعدّل
repo-diff-bytes-added = { $bytes } جديد
repo-diff-pick-two = اختر لقطتين للمقارنة
# Phase 49r — statistics / reports.
library-tab-reports = التقارير
report-growth-title = نمو التخزين
report-by-kind-title = حسب النوع
report-top-files-title = أهم الملفات
report-dedup-ratio = تمت إزالة التكرار بنسبة { $pct }%
report-export = تصدير التقرير
report-exported = تم حفظ التقرير في { $path }
report-file-versions = { $n } إصدارات
# Phase 49p — pinning / prune.
repo-pin = تثبيت
repo-unpin = إلغاء التثبيت
repo-pinned-badge = مثبّت
repo-prune-title = تقليم
repo-prune-keep-last = الاحتفاظ بالأحدث
repo-prune-removed = تم تقليم { $n } لقطة
repo-prune-none = لا شيء للتقليم

# Phase 49c — مصادر النسخ الاحتياطي.
library-tab-sources = المصادر
backup-add-source = إضافة مصدر…
backup-source-path-ph = مجلد للنسخ الاحتياطي…
backup-exclude-ph = أنماط الاستبعاد (مفصولة بفواصل)
backup-now = انسخ احتياطيًا الآن
backup-remove = إزالة
backup-edit-name = اسم المصدر
backup-edit-excludes = استبعاد (أنماط مفصولة بفواصل)
backup-empty = لا توجد مصادر نسخ احتياطي بعد
backup-never-run = لم يُنسخ احتياطيًا قط
backup-last-run = آخر نسخة احتياطية { $when }
backup-running = جارٍ النسخ الاحتياطي… { $files } ملفات
backup-toast-started = جارٍ نسخ { $label } احتياطيًا…
backup-toast-completed = تم نسخ { $label } احتياطيًا: { $files } ملفات
backup-toast-failed = فشل النسخ الاحتياطي لـ { $label }: { $reason }
# Phase 49e — per-source retention + prune.
backup-retention = الاحتفاظ
backup-retention-keep-all = الاحتفاظ بالكل
backup-retention-last = الاحتفاظ بآخر { $n }
backup-retention-days = أقدم من { $days } يوم
backup-retention-gfs = تدوير GFS
backup-prune-now = تنظيف الآن
backup-prune-none = لا شيء للتنظيف
backup-prune-confirm = تقليم { $count } لقطة من هذا المصدر كما تنص سياسة الاحتفاظ؟ تُحرَّر مساحتها عبر «استعادة المساحة».
backup-prune-result = تمت إزالة { $removed } لقطة · تم استرجاع { $bytes }
# Phase 49f — per-source scheduling.
backup-schedule = الجدولة
backup-schedule-manual = يدوي
backup-schedule-hourly = كل ساعة
backup-schedule-daily = يوميًا
backup-schedule-weekly = أسبوعيًا
backup-next-run = التشغيل التالي { $when }
backup-not-scheduled = غير مجدول
# Phase 49g — source filters.
backup-include-ph = أنماط التضمين (مفصولة بفواصل)
backup-skip-hidden = تخطّي المخفية
# Phase 49q — notifications.
notify-title = الإشعارات
notify-on-success = عند النجاح
notify-on-failure = عند الفشل
notify-test = إرسال اختبار
notify-test-sent = تم إرسال اختبار إلى { $n } وجهة

# Phase 49d — متصفح الاستعادة.
restore-browse = استعادة…
restore-title = الاستعادة من لقطة
restore-select-all = تحديد الكل
restore-dest = الاستعادة إلى
restore-confirm = استعادة { $n } ملفات
restore-empty = لا توجد ملفات في هذه اللقطة
restore-conflict-body = توجد { $count } ملفات محددة بالفعل في الوجهة.
restore-conflict-overwrite = الكتابة فوقها
restore-conflict-skip = تخطّي الموجود
restore-conflict-keep-both = الاحتفاظ بكليهما
restore-toast-done = تمت استعادة { $restored }، وتخطّي { $skipped }
restore-toast-failed = فشلت الاستعادة: { $reason }
snapshot-forget = نسيان

# Phase 49p — inline snapshot metadata editing
# MT
snapshot-field-label = الاسم
snapshot-field-description = الوصف
snapshot-field-tags = الوسوم (مفصولة بفواصل)

snapshot-forget-toast = تم نسيان اللقطة — شغّل "استرجاع المساحة" لتحريرها
library-reclaim = استرجاع المساحة
# Phase 49i — full compaction.
library-compact = ضغط كامل
library-compact-started = بدأ الضغط الكامل — راقب المهام
# Phase 49h — compression.
library-stat-compression = التوفير بالضغط
storage-compression = الضغط
storage-compression-off = إيقاف
storage-compression-auto = تلقائي (تخطّي البيانات غير القابلة للضغط)
storage-compression-always = دائمًا
storage-compression-restart = يُطبَّق عند التشغيل التالي
# Phase 49j — tasks & progress center.
footer-tasks = المهام
tasks-title = المهام
tasks-empty = لا توجد مهام بعد
tasks-running = قيد التشغيل
tasks-recent = الأخيرة
tasks-cancel = إلغاء
task-state-running = قيد التشغيل
task-state-completed = اكتمل
task-state-failed = فشل
task-state-cancelled = أُلغي
# Phase 49k — repository setup/connect wizard.
repo-wizard-title = ربط المستودع
repo-wizard-create-tab = إنشاء جديد
repo-wizard-connect-tab = ربط موجود
repo-field-name = الاسم
repo-field-path = الموقع
repo-field-password = عبارة مرور (اختياري)
repo-action-create = إنشاء
repo-action-connect = ربط
repo-action-browse = تصفّح…
repo-switcher-label = المستودع
repo-action-forget = نسيان
repo-action-change-pass = تغيير عبارة المرور…

# Phase 50i — repository access key slots
# MT
repo-keys-title = مفاتيح الوصول
repo-keys-empty = لا يحتوي هذا المستودع على قفل بعبارة مرور.
repo-key-label = التسمية
repo-key-password = كلمة مرور جديدة
repo-key-auth = كلمة المرور الحالية
repo-action-add-key = إضافة مفتاح
repo-action-remove-key = إبطال
repo-action-recovery = إنشاء مفتاح استرداد

# Phase 50h — repository replication (3-2-1)
# MT
repo-action-replicate = النسخ إلى…

# Phase 50g — per-repository pack storage backend
# MT
repo-remote-label = تخزين الحزم
repo-remote-local = قرص محلي
repo-remote-restart = تُطبَّق التغييرات عند التشغيل التالي.
repo-remote-unknown = هذا المستودع البعيد غير مُهيّأ.
repo-remote-not-empty = يحتوي هذا المستودع على بيانات بالفعل. لا يمكن اختيار مكان تخزين الحزم إلا وهو فارغ — استخدم النسخ المتماثل للنسخ إلى مستودع جديد.

repo-replicate-done = تم النسخ: { $copied } لقطة منسوخة، { $skipped } موجودة بالفعل
repo-replicate-same-path = الوجهة هي نفس مستودع المصدر.
repo-replicate-password = عبارة مرور الوجهة (إن كانت لها واحدة)

repo-recovery-once = احفظه الآن — يُعرض مرة واحدة فقط:

repo-password-old = عبارة المرور الحالية
repo-password-new = عبارة مرور جديدة
repo-error-exists = يوجد مستودع بالفعل في هذا الموقع
repo-error-not-found = لم يُعثر على مستودع في هذا الموقع
repo-error-bad-pass = عبارة المرور غير صحيحة
repo-note-no-encryption = عبارة المرور تتحكم في الوصول فقط؛ سيأتي تشفير البيانات الساكنة في إصدار لاحق
repo-confirm-forget = إزالة "{ $name }" من القائمة؟ تبقى بياناتك على القرص.
repo-toast-created = تم إنشاء المستودع "{ $name }"
repo-toast-connected = تم الاتصال بـ "{ $name }"
repo-toast-pass-changed = تم تحديث عبارة المرور
# Phase 49l — Sources dashboard.
library-tab-overview = نظرة عامة
library-source-empty = لا توجد مصادر بعد
library-source-unknown = (مصدر غير محدد)
library-source-snapshots = { $n } لقطة
library-source-latest = الأحدث { $when }
# Phase 49n — verify & repair.
repo-action-verify = تحقّق
repo-action-verify-deep = تحقّق (قراءة كل البيانات)
repo-action-repair = إصلاح…
repo-verify-clean = تم التحقق من { $files } ملف / { $chunks } كتلة — لا يوجد تلف
repo-verify-damaged = { $missing } مفقودة، { $corrupt } كتلة تالفة
repo-repair-confirm = إزالة { $n } لقطة لم يعد بالإمكان استعادتها؟
repo-repair-removed = تمت إزالة { $n } لقطة تالفة
repo-repair-none = لا شيء لإصلاحه — المستودع سليم
repo-gc-done = تم استرجاع { $bytes } ({ $chunks } كتلة)
restore-toast-partial = تمت استعادة { $restored }، وتخطّي { $skipped }، وفشل { $failed }

# More Freally apps (embedded Central panel) — host chrome
# First-run EULA acceptance gate.
eula-title = اتفاقية ترخيص المستخدم النهائي
eula-version = الإصدار { $version }
eula-intro = يرجى مراجعة الاتفاقية أدناه. يجب قبولها قبل استخدام Freally File Manager.
eula-scroll-hint = مرّر إلى النهاية لتفعيل "أوافق".
eula-thanks = شكرًا لقراءتك.
eula-agree = أوافق
eula-decline = الرفض والخروج
eula-error = تعذّر تسجيل القبول: { $error }

# FFM-M01 — Explorer copy-verb takeover.
settings-intercept-copy-unsupported = اعتراض النسخ متاح على Windows فقط.
settings-intercept-copy-needs-menu = فعّل تكامل قائمة السياق أولاً — يجب تسجيل معالج النسخ قبل أن يتمكن الاعتراض من التولّي.
settings-revert-copy-handler = الرجوع إلى معالج النسخ في Windows
toast-copy-handler-reverted = تمت العودة إلى معالج النسخ في Windows
settings-context-menu-hint = يسجّل أو يزيل قائمة Freally بالنقر الأيمن ومعالج النسخ في النظام (لكل مستخدم، بدون صلاحيات المسؤول).
paste-chooser-title = نسخ ولصق
first-run-copy-later = يبدأ Freally مع Windows حتى يلتقطها. يمكنك تغيير هذا لاحقًا في الإعدادات ← Shell.
first-run-copy-ask-hint = اختر مستكشف Windows أو Freally File Manager لكل لصق
first-run-copy-ask = اسألني في كل مرة
first-run-copy-freally-hint = اجعله معالج النسخ الافتراضي: كل لصق وسحب يُنسخ بـ Freally
first-run-copy-freally = Freally File Manager
first-run-copy-lead = عندما تلصق ملفات أو تسحبها في مستكشف Windows:
first-run-copy-title = من ينسخ الملفات في المستكشف؟
paste-chooser-moving = نقل { $count } عنصر إلى
paste-chooser-copying = نسخ { $count } عنصر إلى
paste-chooser-close = إغلاق
paste-chooser-files = { $count } ملف(ات) — اختر وجهة
paste-chooser-system-copy = مستكشف Windows
paste-chooser-system-move = مستكشف Windows
paste-chooser-system-hint = نسخ Windows نفسه
paste-chooser-freally-copy = Freally File Manager
paste-chooser-freally-move = Freally File Manager
paste-chooser-freally-hint = نقل متحقق منه بايت ببايت
settings-paste-engine = معالج النسخ (اللصق والسحب في المستكشف)
settings-paste-engine-ask = اسأل في كل مرة
settings-paste-engine-freally = Freally File Manager (معالج النسخ الافتراضي)
settings-paste-engine-windows = مستكشف Windows
settings-paste-engine-hint = من ينسخ ما تلصقه أو تسحبه في مستكشف Windows.
toast-system-paste-done = تم لصق { $items } عنصر(عناصر)

# FFM-M02 — transactional undo.
undo-title-copy = التراجع عن النسخ — إزالة الملفات المنسوخة؟
undo-title-move = التراجع عن النقل — إعادة الملفات؟
undo-summary = يمكن التراجع عن { $ready } من { $total } عنصرًا؛ الباقي تغيّر أو اختفى أو متعارض.
undo-action-trash = إلى سلة المهملات
undo-action-move-back = إعادة
undo-status-ready = جاهز
undo-status-skip-missing = مفقود — تم التخطي
undo-status-skip-changed = تغيّر — تم التخطي
undo-status-conflict = المسار الأصلي مشغول
undo-cancel = إلغاء
undo-confirm = التراجع عن { $count } عنصر(عناصر)
toast-undo-done = اكتمل التراجع: { $done } تم، { $skipped } تم تخطيه، { $failed } فشل
toast-undo-nothing = لا شيء للتراجع عنه
history-undo = تراجع
history-undo-hint = يعكس هذه المهمة: الملفات المنسوخة تذهب إلى سلة المهملات، والمنقولة تعود إلى موقعها الأصلي

# FFM-M03 — trash-aware delete.
menu-trash-source = حذف المصدر إلى سلة المهملات
trash-confirm = الإرسال إلى سلة المهملات؟
{ $path }
toast-trash-done = تم النقل إلى سلة المهملات: { $trashed } عنصر(عناصر)، { $failed } فشل
settings-safety-confirm-trash = التأكيد قبل الحذف إلى سلة المهملات
settings-safety-move-to-trash = إرسال ملفات المصدر المنقولة إلى سلة المهملات
settings-safety-move-to-trash-hint = عند النقل، أرسل المصدر إلى سلة المهملات بدلاً من حذفه — نقل قابل للاسترداد.

# FFM-M04/M05 — eject + keep-awake.
menu-eject-destination = إخراج وحدة تخزين الوجهة
toast-eject-done = تم إخراج وحدة التخزين — يمكن إزالتها بأمان
toast-eject-failed = تعذّر الإخراج: { $error }
settings-power-keep-awake = إبقاء الجهاز مستيقظًا أثناء تشغيل المهام
settings-power-keep-awake-hint = يحافظ على قفل النظام (بلا سكون ولا شاشة توقف) طالما هناك مهمة نسخ جارية.

# FFM-M06 — content-aware collision policies.
collision-policy-skip-identical-else-overwrite = الكتابة فوقه فقط إذا اختلف المحتوى
collision-policy-skip-identical-else-prompt = التخطي إذا كان مطابقًا، وإلا اسأل

# FFM-M07 — failed-file ledger + retry.
history-retry-failed = إعادة محاولة الفاشلة
history-retry-failed-hint = إعادة نسخ الملفات التي فشلت في هذه المهمة فقط
history-export-failed = تصدير الفاشلة
history-export-failed-hint = حفظ قائمة الملفات الفاشلة بصيغة CSV / TXT / JSON
toast-retry-failed-none = لا توجد ملفات فاشلة لإعادة المحاولة
toast-retry-failed-queued = تمت إعادة إدراج { $count } ملف(ات) فاشلة
toast-failed-exported = تم تصدير قائمة الفاشلة

# FFM-M08 — checksum sidecars.
menu-create-checksums = إنشاء المجاميع الاختبارية (SHA-256)
toast-checksums-created = تمت كتابة المجاميع لـ { $files } ملف(ات)
sidecar-verify-clean-title = تم التحقق من جميع الملفات
sidecar-verify-bad-title = فشل التحقق من المجاميع الاختبارية
sidecar-verify-summary = { $ok } سليم، { $failed } فشل، { $missing } مفقود
sidecar-verify-failed = عدم تطابق
sidecar-verify-missing = مفقود
sidecar-verify-close = إغلاق

# FFM-M09 — hash inspector + clipboard compare.
footer-hash = التجزئة
hash-inspector-title = فاحص التجزئة
hash-inspector-algo-label = الخوارزمية
hash-inspector-add-files = إضافة ملفات…
hash-inspector-add-folders = إضافة مجلدات…
hash-inspector-run = احسب التجزئة
hash-inspector-hashing = جارٍ الحساب…
hash-inspector-clear = مسح
hash-inspector-close = إغلاق
hash-inspector-empty = اختر ملفات أو مجلدات ثم احسب تجزئتها.
hash-inspector-compare-label = قارن بتجزئة
hash-inspector-compare-placeholder = الصق تجزئة أو سطر مجموع تحقق أو سطر SFV
hash-inspector-compare-invalid = هذا لا يبدو تجزئة.
hash-inspector-pair-identical = الملفان متطابقان
hash-inspector-pair-different = الملفان مختلفان
hash-inspector-truncated = يتم عرض أول { $rows } ملفات؛ وتم تخطي بقية التحديد.

# FFM-M10 — copy-verification certificate export.
history-export-certificate = الشهادة
history-export-certificate-hint = صدّر هذه المهمة كشهادة تحقق قابلة للطباعة بصيغة HTML / CSV / JSON
certificate-sign-prompt = هل تريد توقيع الشهادة بمفتاح ed25519 خاص؟ الإلغاء يصدّرها دون توقيع.
certificate-key-picker-title = اختر مفتاح التوقيع ed25519 (PKCS#8 PEM)
toast-certificate-exported = تم تصدير الشهادة ({ $files } ملف)
toast-certificate-exported-signed = تم تصدير الشهادة الموقَّعة ({ $files } ملف)

# FFM-M11 — verify-only re-audit.
footer-reaudit = إعادة التحقق
history-reverify = إعادة التحقق
history-reverify-hint = يعيد حساب تجزئة المصدر والوجهة لهذه المهمة ويبلّغ عن الفروق (لا يكتب شيئًا)
reaudit-title = تدقيق للتحقق فقط
reaudit-hint = يعيد حساب تجزئة زوج المصدر/الوجهة ويبلّغ عن الفروق — لا يكتب شيئًا
reaudit-pick-source = اختر مجلد المصدر لإعادة التحقق
reaudit-pick-destination = اختر مجلد الوجهة للمقارنة
reaudit-clean-title = لا فروق — الشجرتان متطابقتان
reaudit-drift-title = تم اكتشاف فروق
reaudit-summary = { $ok } متطابق، { $differs } مختلف، { $missing } مفقود، { $extra } زائد، { $errors } غير مقروء ({ $algo })
reaudit-status-differs = مختلف
reaudit-status-missing = غير موجود في الوجهة
reaudit-status-extra = في الوجهة فقط
reaudit-status-error = غير مقروء
reaudit-close = إغلاق

# FFM-M12 — cross-filesystem filename doctor.
doctor-title = طبيب أسماء الملفات
doctor-summary = { $flagged } من { $scanned } اسمًا لا تقبلها الوجهة { $target }
doctor-issue-reserved-name = اسم جهاز محجوز
doctor-issue-illegal-char = محرف غير مسموح
doctor-issue-trailing-dot-space = نقطة أو مسافة في النهاية
doctor-issue-component-too-long = الاسم طويل جدًا
doctor-issue-path-too-long = المسار طويل جدًا
doctor-issue-case-collision = تعارض في حالة الأحرف
doctor-no-rename = لا توجد إعادة تسمية آمنة
doctor-apply = إعادة تسمية { $count } ملف
doctor-toast-applied = تمت إعادة تسمية { $renamed }، وفشل { $failed }

# FFM-M13 — file-list import as a copy source.
action-import-list = استيراد قائمة…
filelist-title = استيراد قائمة ملفات
filelist-hint = استخدم قائمة مسارات TXT / CSV / JSON كمجموعة مصدر المهمة
filelist-picker-title = اختر قائمة ملفات (TXT / CSV / JSON)
filelist-summary = تم العثور على { $found } ملف، و{ $missing } مفقود
filelist-missing-header = { $count } مسار في القائمة لم يعد موجودًا
filelist-preserve-structure = حافظ على بنية المجلدات بالنسبة إلى جذر
filelist-relative-root-placeholder = الجذر النسبي
filelist-toast-queued = تمت إضافة { $files } ملف من القائمة إلى الطابور
filelist-toast-empty = لم تحتوِ تلك القائمة على أي مسارات

# FFM-M14 — preflight / dry-run report export.
preflight-report-action = تصدير الخطة
preflight-report-hint = احفظ هذا التشغيل التجريبي بصيغة HTML / CSV / JSON قبل نسخ أي شيء
preflight-report-toast = تم تصدير الخطة — { $files } ملف، و{ $findings } ملاحظة على الأسماء

# FFM-M15 — damaged-media salvage.
footer-salvage = الإنقاذ
salvage-title = الإنقاذ من وسائط تالفة
salvage-hint = يستعيد كل ما يمكن قراءته من ملف معطوب، ويرسم خريطة لما تعذّرت قراءته، ويعيد المحاولة في المرة القادمة على الفجوات فقط
salvage-pick-source = اختر الملف المراد إنقاذه
salvage-pick-destination = أين تُكتب النسخة المنقذة
salvage-toast-complete = اكتمل الإنقاذ — { $bytes } بايت، بلا فجوات
salvage-toast-gaps = تم إنقاذ { $bytes } بايت؛ و{ $missing } بايت غير مقروء في { $gaps } فجوة

# FFM-M16 — whole-job elevated batch with a consent ledger.
history-elevate-batch = رفع الصلاحيات للكل
history-elevate-batch-hint = أعد محاولة كل المسارات المرفوضة الصلاحية في هذه المهمة بموافقة رفع واحدة
elevate-batch-none = لا توجد مسارات مرفوضة الصلاحية لرفعها
elevate-batch-confirm = هل تمنح رفع صلاحيات واحدًا لـ { $count } مسارًا؟ ({ $skipped } إخفاقات أخرى لا يصلحها الرفع.) سينسخ المساعد هذه المسارات:
elevate-batch-toast = دفعة مرفوعة الصلاحية — نُسخ { $copied }، وفشل { $failed }

# ===== Build 3 (FFM-M17..M24) =====

# FFM-M23
err-source-changed = تغيّر الملف المصدر أثناء قراءته
job-source-changed = تغيّر المصدر أثناء النسخ
settings-source-stability-label = إذا تغيّر ملف مصدر أثناء النسخ
settings-source-stability-description = يعيد فحص حجم كل مصدر وطابعه الزمني بعد قراءته. التحقق وحده لا يكتشف ذلك.
settings-source-stability-off = عدم الفحص
settings-source-stability-warn = التحذير ووضع علامة على الملف
settings-source-stability-recopy = نسخ الملف مرة أخرى
settings-source-stability-fail = اعتبار الملف فاشلًا

# FFM-M17
err-schedule-id-invalid = معرّف جدولة غير صالح
err-schedule-label-invalid = اسم جدولة غير صالح
err-schedule-verb-invalid = يمكن للجدولة النسخ أو النقل فقط
err-schedule-trigger-invalid = وقت جدولة غير صالح
err-schedule-too-many = عدد المهام المجدولة كبير جدًا
err-schedule-install-failed = رفض مجدول النظام هذه الجدولة
err-schedule-remove-failed = تعذّر على مجدول النظام إزالة هذه الجدولة
err-schedule-no-program = تعذّر تحديد موقع هذا التطبيق
err-schedule-portable = الجدولة غير متاحة في الوضع المحمول
settings-schedules-title = المهام المجدولة
settings-schedules-empty = لا توجد مهام مجدولة بعد.
settings-schedule-add = إضافة جدولة
settings-schedule-trigger-hourly = كل ساعة
settings-schedule-trigger-daily = كل يوم
settings-schedule-trigger-weekly = كل أسبوع
settings-schedule-next-run = التشغيل التالي
settings-schedule-missed = تشغيل الجدولة الفائتة في أقرب وقت ممكن
settings-schedule-missed-unsupported = يشغّل هذا النظام دائمًا الجدولة الفائتة عند الاستيقاظ.
settings-schedule-not-installed = غير موجودة في مجدول النظام

# FFM-M18
err-affinity-too-many = عدد مجموعات طوابير الأقراص كبير جدًا
err-affinity-name-invalid = اسم مجموعة غير صالح
err-affinity-name-duplicate = هناك مجموعة أخرى تستخدم هذا الاسم بالفعل
err-affinity-prefixes-invalid = تحتاج المجموعة إلى مجلد واحد على الأقل
err-affinity-workers-invalid = عدد العمليات غير صالح
settings-affinity-title = طوابير الأقراص
settings-affinity-description = حدّد بنفسك أي وجهات تشترك في طابور نقل واحد عندما يخطئ اكتشاف الأقراص.
settings-affinity-add = إضافة مجموعة
settings-affinity-workers = العمليات
settings-affinity-workers-auto = تلقائي

# FFM-M19
err-queue-unknown = طابور غير معروف
action-boost = إعطاء أولوية
action-clear-boost = إلغاء الأولوية
action-move-to-queue = النقل إلى الطابور

# FFM-M20
err-favorite-label-invalid = اسم مفضّلة غير صالح
err-favorite-kind-invalid = نوع مفضّلة غير صالح
err-favorite-hotkey-invalid = اختصار غير صالح
err-favorite-too-many = عدد المفضّلات كبير جدًا
settings-favorites-title = المفضّلة
settings-favorites-empty = لا توجد مفضّلات بعد.
settings-favorites-add = إضافة مفضّلة
favorites-recent-title = الأزواج الأخيرة
favorites-kind-source = المصدر
favorites-kind-destination = الوجهة
favorites-kind-pair = زوج

# FFM-M21
err-shell-portable = تكامل الصدفة غير متاح في الوضع المحمول
settings-portable-title = الوضع المحمول
settings-portable-active = الوضع المحمول مُفعّل. تُخزَّن الإعدادات والسجل ودفاتر اليومية في { $path }.
settings-portable-keychain-warning = تُحفظ بيانات اعتماد السحابة في ملف مشفَّر على القرص المحمول، ويُفتح بعبارة مرور تختارها — ولا تُكتب على هذا الحاسوب. وإذا نسيت العبارة، فلا يمكن استعادة بيانات الاعتماد المحفوظة.

# FFM-M21 — portable credential store (age-encrypted file)
# MT
cloud-error-credentials-locked = بيانات اعتماد السحابة مقفلة. افتح ملف بيانات الاعتماد على هذا القرص لاستخدام هذه الواجهة الخلفية.
cloud-error-credentials-bad-passphrase = عبارة المرور هذه لا تفتح ملف بيانات الاعتماد.
cloud-error-credentials-empty-passphrase = أدخل عبارة مرور.
cloud-error-credentials-not-portable = يحفظ هذا التثبيت بيانات الاعتماد في سلسلة مفاتيح النظام، فلا يوجد ما يُفتح.
portable-credentials-title = بيانات اعتماد السحابة المحمولة
portable-credentials-unlock-body = أدخل عبارة المرور التي تحمي ملف بيانات الاعتماد على هذا القرص.
portable-credentials-create-body = اختر عبارة مرور لحماية بيانات اعتماد السحابة على هذا القرص. لا يمكن استعادتها إذا نسيتها.
portable-credentials-passphrase-label = عبارة المرور
portable-credentials-unlock-action = فتح القفل
portable-credentials-lock-action = قفل


# FFM-M24
err-autostart-portable = التشغيل عند تسجيل الدخول غير متاح في الوضع المحمول
err-autostart-failed = تعذّر تغيير إعداد التشغيل عند تسجيل الدخول
settings-autostart-label = تشغيل Freally عند تسجيل الدخول
settings-autostart-description = يبدأ مصغّرًا في شريط الإشعارات ليكون تكامل الصدفة والاختصارات والمراقبات والجداول فعّالة منذ تسجيل الدخول.
settings-autostart-unavailable-portable = غير متاح في الوضع المحمول — سيشير عنصر بدء التشغيل إلى هذا القرص القابل للإزالة.
settings-autostart-unavailable-platform = التشغيل عند تسجيل الدخول غير متاح على هذا النظام.

# ===== Build 3 panel labels =====

action-edit = تحرير
action-remove = إزالة
action-save = حفظ
action-browse = استعراض…
settings-tab-schedules = الجدولات
settings-tab-queues = طوابير الأقراص
settings-tab-favorites = المفضّلة
settings-schedule-name = الاسم
settings-schedule-verb = الإجراء
settings-schedule-verb-copy = نسخ
settings-schedule-verb-move = نقل
settings-schedule-manifest = قائمة الملفات
settings-schedule-destination = الوجهة
settings-schedule-when = التكرار
settings-schedule-weekday = يوم الأسبوع (0 = الأحد)
settings-schedule-hour = الساعة
settings-schedule-minute = الدقيقة
settings-affinity-name = اسم المجموعة
settings-affinity-paths = المجلدات
settings-affinity-path-add = إضافة مجلد…
settings-favorites-name = الاسم
settings-favorites-kind = النوع
settings-favorites-path = المجلد
settings-favorites-destination = الوجهة

# FFM-M22 — screen-reader queue announcement
a11y-queue-status = { $running } قيد التنفيذ، { $done } مكتملة، { $failed } فاشلة

err-favorite-id-invalid = معرّف مفضّلة غير صالح

# Previously hard-coded in the Svelte markup, so they stayed English
# in every locale. Product names (Freally File Manager, PeerJS) and
# the IAM / TRIM / QR / ID initialisms are intentionally untranslated.
remote-account-name = اسم الحساب
remote-service-account = حساب الخدمة
remote-client-id = معرّف العميل
remote-secret = السر (مفتاح الوصول / كلمة المرور / الرمز)
remote-job-name = اسم المهمة
remote-instance-size = حجم المثيل
remote-iam-role = دور / هوية IAM
pair-always-connect = الاتصال دائمًا بتطبيق الجوال
pair-broker-url = عنوان وسيط PeerJS (فارغ = الافتراضي العام)
pair-devices-heading = الأجهزة المقترنة
pair-onboarding-title = احصل على تطبيق Freally File Manager المرافق للجوال
pair-onboarding-loading-qr = جارٍ تحميل رمز QR…
sanitize-confirm-backup = أؤكد أن لدي نسخة احتياطية من أي بيانات أرغب في الاحتفاظ بها
sanitize-model-mismatch = اسم طراز محرك الأقراص غير مطابق.
sanitize-trim-heading = TRIM للمساحة الحرة
details-avg-speed = متوسط السرعة
pair-onboarding-body = تابع مهام النسخ والنقل على سطح المكتب من هاتفك عبر رابط WebRTC خاص: أوقفها مؤقتًا أو استأنفها أو ألغِها، وأعد تشغيل المهام السابقة. امسح رمز QR أدناه بكاميرا هاتفك لفتح رابط التثبيت في المتصفح، ثم اضغط على "إضافة إلى الشاشة الرئيسية" — دون الحاجة إلى متجر التطبيقات.
pair-onboarding-have-app = لديّ التطبيق، اقترن الآن
pair-onboarding-later = ربما لاحقًا
pair-no-device-warning = الاتصال التلقائي مفعّل، لكن لم يتم اقتران أي هاتف بعد. ثبّت تطبيق Freally File Manager المحمول (PWA) على هاتفك (امسح رمز QR أدناه بالكاميرا)، ثم انقر على "بدء الاقتران" ليعرف سطح المكتب وجهة الاتصال.
pair-desktop-peer-id = معرّف نظير سطح المكتب:
sanitize-probe = فحص القدرات
sanitize-run = تشغيل التطهير
sanitize-run-trim = تشغيل TRIM للمساحة الحرة

## The copy handler (2026-11-17)
settings-shell-integration = تكامل الواجهة
settings-register-copy-handler = تسجيل معالج النسخ
settings-register-copy-handler-hint = التعامل مع السحب والإفلات بزر الفأرة الأيسر، ومع النسخ واللصق في المستكشف.
settings-default-copy-handler = استخدام Freally File Manager معالجَ النسخ الافتراضي
settings-copy-handler-scroll-lock = فقط عندما يكون Scroll Lock مطفأً
copy-rivals-title = معالج نسخ آخر يستجيب أولاً: { $names }
copy-rivals-lead = أصبح Freally File Manager معالج النسخ الافتراضي، لكن هذا المعالج يأخذ نسخ المستكشف قبله.
copy-rivals-remove = أزله، ويتولى Freally File Manager النسخ
copy-rivals-remove-hint = يبقى { $names } مثبتاً. لجعله الافتراضي مجدداً، فعّل خياره الخاص مرة أخرى. يُعاد تشغيل المستكشف للإنهاء.
copy-rivals-permission = سيطلب Windows الإذن أولاً.
copy-rivals-keep = ليس الآن
copy-rivals-keep-hint = قد يظل { $names } يأخذ نسخ المستكشف أولاً.
copy-rivals-working = جارٍ الإزالة. قد يطلب Windows الإذن، ثم يُعاد تشغيل المستكشف.
copy-rivals-done = تمت الإزالة. أصبح Freally File Manager يتولى نسخ المستكشف.
copy-rivals-failed = تعذّرت الإزالة: { $error }
settings-win11-menu = القائمة الأولى للنقر بزر الفأرة الأيمن في Windows 11
settings-win11-menu-hint = بدونها تكون عناصر Freally ضمن «إظهار المزيد من الخيارات». تطلب الإضافة إذن Windows مرة واحدة.
settings-win11-menu-on = في القائمة الأولى
settings-win11-menu-off = ضمن «إظهار المزيد من الخيارات»
settings-win11-menu-add = إضافة
settings-win11-menu-remove = إزالة
settings-win11-menu-failed = تعذّر تغيير قائمة Windows 11: { $error }
settings-jobs-at-once = المهام في وقت واحد
settings-jobs-at-once-hint = تنتظر البقية في الطابور وتبدأ بالترتيب. 0 يشغّل الجميع معاً.

## The main window (2026-11-17)
history-status-succeeded = تم
history-status-failed = فشل
history-status-cancelled = متوقف
history-status-running = قيد التشغيل
history-remove = إزالة من السجل
window-jobs-count = المهام: { $count }
window-running = قيد التشغيل
window-jobs-in-line = المهام في الانتظار
window-stop = إيقاف
window-unattended = دون مراقبة
window-unattended-hint = لا تسأل عن شيء أثناء هذه المهمة: يُتخطّى الملف الموجود مسبقًا أو الذي يفشل
window-verify-when-done-hint = عند انتهاء هذه المهمة، قارن كل ملف منسوخ بمصدره
window-speed-graph = سرعة النسخ عبر الوقت
window-files-done = نُسخت
window-file-progress = الملف الذي يُنسخ
window-total-progress = المهمة كلها
window-new-job = مهمة جديدة
window-restarted = بدأت من جديد
window-clear-history = مسح السجل…
window-clear-history-confirm = إزالة كل المهام من السجل؟ تبقى الملفات نفسها.
window-tab-files = قائمة الملفات
window-tab-target = الهدف
window-tab-options = الخيارات
window-tab-status = الحالة
window-tab-log = السجل
window-job = المهمة
window-source = المصدر
window-target = الهدف
window-no-files = لم تُضف ملفات
window-no-target = لا هدف
window-actions = إجراءات المهمة
window-copy = نسخ…
window-move = نقل…
window-test = اختبار
window-verify = تحقق
window-tabs = عروض المهمة
window-target-browse = استعراض…
window-target-placeholder = اكتب مجلداً أو الصقه
window-free = { $size } متاحة
window-target-star = احتفظ به في المفضلة
window-target-favorites = المفضلة والأخيرة
window-target-none = تظهر هنا المفضلة والأهداف الأخيرة.
window-target-open = مفتوحة في مدير الملفات
window-target-open-none = لا توجد نافذة مجلد مفتوحة.
window-target-drives = محركات الأقراص
window-drive-free = { $free } / { $total } متاحة
window-drive-used = المساحة المستخدمة
window-options-along = انسخ معها
window-options-data = البيانات
window-options-times = الطوابع الزمنية
window-options-attributes = السمات والأذونات
window-options-sparse = تبقى الملفات المتفرقة متفرقة
window-options-motw = علامة التنزيل
window-options-forks = تفرعات الموارد
window-options-security = الأمان
window-options-acl = قوائم الوصول (ACL)
window-options-owner = البيانات الوصفية الأمنية
window-options-selinux = تسميات SELinux
window-options-transfer = النقل
window-options-exists = إذا كان الملف موجوداً
window-options-exists-ask = اسألني
window-options-exists-skip = تخطَّه
window-options-exists-overwrite = استبدله
window-options-exists-newer = استبدله إن كان أقدم
window-options-exists-both = احتفظ بالاثنين
window-options-exists-identical = تخطَّ المتطابق وإلا اسأل
window-options-hash = التحقق باستخدام
window-options-hash-off = دون تحقق
window-options-buffer = المخزن المؤقت
window-options-threads = الخيوط
window-options-auto = تلقائي
window-options-locked = الملفات المقفلة
window-options-locked-retry = أعد المحاولة
window-options-locked-snapshot = انسخ من نسخة الظل
window-options-flush = اكتب إلى القرص قبل الإنهاء
window-options-hint = تنطبق على المهمة التالية التي تبدؤها هنا. الحفظ كافتراضي يجعلها لكل مهمة.
window-options-save-default = حفظ كافتراضي
window-options-reset-default = إعادة الافتراضي
window-options-saved = حُفظ كافتراضي لكل مهمة.
window-files-all = الكل
window-files-copied = منسوخة
window-files-skipped = متخطاة
window-files-failed = فاشلة
window-files-filter = عرض
window-files-none = لا ملفات للعرض.
window-files-more = يُعرض أول { $shown }.
window-status-state = الحالة
window-status-started = البدء
window-status-elapsed = المدة
window-status-files = الملفات
window-status-bytes = الحجم
window-status-speed = السرعة
window-status-left = الوقت المتبقي
window-status-error = آخر خطأ
window-status-finished = الانتهاء
window-status-failed = ملفات فاشلة
window-status-hash = تحقق باستخدام
window-status-running = المهام الجارية
window-status-errors = الأخطاء
window-log-none = لم يحدث أي خطأ.
window-history-column = عمود السجل
window-compact = عرض مضغوط
window-compact-idle = لا يُنسخ شيء
window-compact-in-flight = ملفات قيد النقل
window-compact-none = لا ملفات قيد النقل
window-compact-expand = توسيع
paste-chooser-system-mac = Finder
paste-chooser-system-mac-hint = نسخ Finder نفسه
paste-chooser-system-linux = مدير ملفاتك
paste-chooser-system-linux-hint = نسخ مدير الملفات نفسه

# Asked before an action that cannot be undone (S-68)
snapshot-forget-confirm = نسيان هذه اللقطة؟ لن يعود بالإمكان الاستعادة منها.
repo-prune-confirm = الإبقاء على أحدث { $n } لقطة ونسيان الباقي؟ تُحفظ اللقطات المثبّتة.
repo-key-remove-confirm = إلغاء مفتاح الوصول «{ $name }»؟ لن يتمكن بعد الآن من فتح هذا المستودع.
remote-remove-confirm = إزالة الواجهة الخلفية «{ $name }» وبيانات الاعتماد المحفوظة لها؟ لا تُمس الملفات المخزنة هناك.
backup-source-remove-confirm = إزالة مصدر النسخ الاحتياطي هذا؟ تبقى اللقطات التي أنشأها في المستودع.
schedule-remove-confirm = إزالة هذا الجدول؟ يُزال أيضًا من مجدول المهام في النظام.
settings-profile-delete-confirm = حذف الملف الشخصي «{ $name }»؟
resume-discard-one-confirm = عدم استئناف هذا النقل؟ يُتجاهل تقدّمه ولا يمكن استئنافه لاحقًا.
resume-discard-all-confirm = تجاهل كل عمليات النقل المتوقفة؟ لا يمكن استئناف أيٍّ منها لاحقًا.

# Settings ▸ Accessibility (2026-12-05)
settings-tab-accessibility = إمكانية الوصول
settings-accessibility-hint = يُعاد تلوين الألوان ذات المعنى وفق الوضع الذي تختاره؛ ولكل معنى كلمة أو علامة أيضًا.
settings-color-vision = رؤية الألوان
settings-color-vision-none = قياسي
settings-color-vision-red-green = أحمر-أخضر
settings-color-vision-blue-yellow = أزرق-أصفر
settings-color-vision-mono = أحادي اللون
settings-contrast = التباين
settings-contrast-system = اتّباع النظام
settings-contrast-normal = عادي
settings-contrast-high = عالٍ
settings-motion = الحركة
settings-motion-system = اتّباع النظام
settings-motion-on = مخفّضة
settings-motion-off = كاملة
settings-text-size = حجم النص

# Roadmap 17.5aj — the copy chain: each copy from Explorer its own small panel.
chain-panel = نسخة في سلسلة النسخ
chain-waiting = ينتظر دوره على هذا القرص
chain-copying = جارٍ النسخ
chain-moving = جارٍ النقل
chain-copying-verifying = النسخ { $copied }% · التحقق { $verified }%
chain-paused = متوقف مؤقتًا
chain-done = تم
chain-done-problems = تم، مع مشكلات تستحق النظر
chain-failed = فشل: { $reason }
chain-cancelled = أُلغي
chain-files = { $done } من { $total } ملفات
chain-progress = التقدم
chain-move = حرّك السلسلة (اسحب أو استخدم مفاتيح الأسهم)
chain-expand = اعرض في النافذة الكاملة
chain-close = إغلاق
chain-cancel = ألغِ النسخ
chain-show-problems = اعرض ما الذي حدث خطأ
chain-in-window = تُعرض هنا هذه النسخة من سلسلة النسخ.
chain-restore = العودة إلى السلسلة

# The owner's choices, 2026-12-05: S3, R2, B2 and Google Cloud Storage held (docs/legal-review.md).
remote-kind-held = غير متاح: تُوقّع هذه الخدمة طلباتها بطريقة محمية ببراءة اختراع

# A copy a crash cut short (the owner's choice, 2026-12-05: its re-run finishes it).
status-interrupted = متوقف
history-status-interrupted = متوقف: شغّله مرة أخرى لإكماله
