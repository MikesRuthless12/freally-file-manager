app-name = Freally File Manager v1.1.0
window-title = Freally File Manager v1.1.0
shred-ssd-advisory = Uyarı: bu hedef bir SSD üzerinde bulunuyor. Çok geçişli üzerine yazmalar flash belleği güvenilir şekilde temizlemez; çünkü aşınma dengeleme ve fazla yer ayırma, verileri mantıksal blok adresinin altından taşır. Katı hal ortamları için ATA SECURE ERASE, Güvenli Silmeli NVMe Format veya anahtarı imha edilen tam disk şifrelemesini tercih edin.

# Global aggregate states (header pill)
state-idle = Boşta
state-copying = Kopyalanıyor
state-verifying = Doğrulanıyor
job-copying-percent = Kopyalanıyor { $percent }
job-verifying-percent = Doğrulanıyor { $percent }
job-items-from = { $folder } içinden { $count } öğe
state-paused = Duraklatıldı
state-error = Hata

# Per-job states (row badge)
state-pending = Kuyrukta
state-running = Çalışıyor
state-cancelled = İptal edildi
state-succeeded = Tamamlandı
state-failed = Başarısız

# Actions
action-pause = Duraklat
action-resume = Devam et
action-cancel = İptal
action-pause-all = Tüm işleri duraklat
action-resume-all = Tüm işleri sürdür
action-cancel-all = Tüm işleri iptal et
action-close = Kapat
action-reveal = Klasörde göster
action-add-files = Dosya ekle
action-add-folders = Klasör ekle

# Phase 13d — activity feed
activity-title = Etkinlik
activity-follow = Otomatik kaydırma
activity-show-label = Göster
activity-show-all = Tüm öğeler
activity-follow-hint = Kopyalanan dosyayı görünür tut
activity-clear = Etkinlik listesini temizle
activity-empty = Henüz dosya etkinliği yok.
activity-after-done = Tamamlandığında:
activity-keep-open = Uygulamayı açık tut
activity-close-app = Uygulamayı kapat
activity-shutdown = Bilgisayarı kapat
activity-logoff = Oturumu kapat
activity-sleep = Uyku

# Phase 14 — preflight free-space dialog
preflight-block-title = Hedefte yeterli alan yok
preflight-warn-title = Hedefte alan az
preflight-unknown-title = Boş alan belirlenemedi
preflight-unknown-body = Kaynak, boyutunu hızlıca ölçmek için fazla büyük ya da hedef birim yanıt vermedi. Devam edebilirsiniz; alan yetmezse motorun alan koruması kopyalamayı düzgün şekilde durdurur.
preflight-required = Gerekli
preflight-free = Boş
preflight-reserve = Ayrılan
preflight-shortfall = Eksik
preflight-continue = Yine de devam et
preflight-pick-subset = Kopyalanacakları seç…
collision-modal-overwrite-older = Yalnızca eskileri üzerine yaz

# Phase 14e — subset picker
subset-title = Kopyalanacak kaynakları seçin
subset-subtitle = Seçimin tamamı hedefe sığmıyor. Kopyalamak istediğiniz öğeleri işaretleyin; geri kalanı atlanır.
subset-loading = Boyutlar ölçülüyor…
subset-too-large = saymak için çok büyük
subset-budget = Kullanılabilir
subset-remaining = Kalan
subset-confirm = Seçimi kopyala
history-rerun-hint = Bu kopyalamayı yeniden çalıştır — kaynak ağacındaki her dosyayı yeniden tarar
history-clear-all = Tümünü temizle
history-clear-all-confirm = Onaylamak için tekrar tıklayın
history-clear-all-hint = Tüm geçmiş satırlarını sil. Onay için ikinci bir tıklama gerekir.
toast-history-cleared = Geçmiş temizlendi ({ $count } satır kaldırıldı)

# Phase 15 — source-list ordering in the drop staging dialog
drop-dialog-sort-label = Sıralama:
sort-custom = Özel
sort-name-asc = Ad A → Z (önce dosyalar)
sort-name-desc = Ad Z → A (önce dosyalar)
sort-size-asc = Boyut küçükten büyüğe (önce dosyalar)
sort-size-desc = Boyut büyükten küçüğe (önce dosyalar)
sort-reorder = Yeniden sırala
sort-move-top = En üste taşı
sort-move-up = Yukarı taşı
sort-move-down = Aşağı taşı
sort-move-bottom = En alta taşı

# Phase 16 — sort preset names for the Activity list (shorter
# wording than the DropStagingDialog variants; the Activity list
# is files-only so the "(files first)" suffix isn't relevant).
sort-name-asc-simple = Ad A → Z
sort-name-desc-simple = Ad Z → A
sort-size-asc-simple = Boyut küçükten büyüğe
sort-size-desc-simple = Boyut büyükten küçüğe
activity-sort-locked = Kopyalama sürerken sıralama devre dışıdır. Duraklatın ya da bitmesini bekleyip sırayı değiştirin.

# Phase 17 — collision-policy picker in the DropStagingDialog
drop-dialog-collision-label = Bir dosya zaten varsa:
collision-policy-keep-both = İkisini de tut (yeni kopyayı _2, _3, … olarak yeniden adlandır)
collision-policy-skip = Yeni kopyayı atla
collision-policy-overwrite = Mevcut dosyanın üzerine yaz
collision-policy-overwrite-if-newer = Yalnızca daha yeniyse üzerine yaz
collision-policy-prompt = Her seferinde sor

# Phase 18 — progress labels on the DropStagingDialog Start button
drop-dialog-busy-checking = Boş alan denetleniyor…
drop-dialog-busy-enumerating = Dosyalar sayılıyor…
drop-dialog-busy-starting = Kopyalama başlatılıyor…
toast-enumeration-deferred = Kaynak ağaç büyük — önceden dosya listesi atlanıyor; satırlar motor onları işledikçe görünecek.

# Context menu (per-row right-click)
menu-pause = Duraklat
menu-resume = Devam et
menu-cancel = İptal
menu-remove = Kuyruktan kaldır
menu-reveal-source = Kaynağı klasörde göster
menu-reveal-destination = Hedefi klasörde göster

# Header / toolbar
header-eta-label = Tahmini kalan süre
header-toolbar-label = Genel denetimler

# Footer
footer-queued = etkin iş
footer-total-bytes = aktarımda
footer-errors = hata
footer-history = Geçmiş

# Empty state
empty-title = Kopyalamak için dosya veya klasör bırakın
empty-hint = Öğeleri pencereye sürükleyin. Bir hedef soracağız, ardından her kaynak için bir iş kuyruğa alacağız.
empty-region-label = İş listesi

# Details drawer
details-drawer-label = İş ayrıntıları
details-source = Kaynak
details-destination = Hedef
details-state = Durum
details-bytes = Bayt
details-files = Dosya
details-speed = Hız
details-eta = Kalan süre
details-error = Hata

# Drop dialog
drop-dialog-title = Bırakılan öğeleri aktar
drop-dialog-subtitle = { $count } öğe aktarıma hazır. Başlamak için bir hedef klasör seçin.
drop-dialog-mode = İşlem
drop-dialog-copy = Kopyala
drop-dialog-move = Taşı
drop-dialog-pick-destination = Hedef seç
drop-dialog-change-destination = Hedefi değiştir
drop-dialog-start-copy = Kopyalamayı başlat
drop-dialog-start-move = Taşımayı başlat

# ETA placeholders
eta-calculating = hesaplanıyor…
eta-unknown = bilinmiyor

# Toast messages
toast-job-done = Aktarım tamamlandı
toast-copy-queued = Kopyalama kuyruğa alındı
toast-move-queued = Taşıma kuyruğa alındı
toast-error-resolved = Hata çözüldü
toast-collision-resolved = Çakışma çözüldü
toast-elevated-unavailable = Yükseltilmiş yeniden deneme Aşama 17'de gelecek — henüz kullanılamıyor
toast-clipboard-files-detected = Panoda dosyalar var — Freally File Manager ile kopyalamak için yapıştırma kısayolunuza basın
toast-clipboard-no-files = Panoda yapıştırılacak dosya yok
toast-error-log-exported = Hata günlüğü dışa aktarıldı

# Error modal (Phase 8)
error-modal-title = Bir aktarım başarısız oldu
error-modal-retry = Yeniden dene
error-modal-retry-elevated = Yükseltilmiş izinlerle yeniden dene
error-modal-skip = Atla
error-modal-skip-all-kind = Bu türdeki tüm hataları atla
error-modal-abort = Tümünü durdur
error-modal-path-label = Yol
error-modal-code-label = Kod
error-drawer-pending-count = Bekleyen başka hatalar var
error-drawer-toggle = Daralt veya genişlet

# Error-kind labels (Phase 8). Source of truth — engine maps each
# `CopyErrorKind` to one of these keys via `localized_key()`.
err-not-found = Dosya bulunamadı
err-permission-denied = İzin reddedildi
err-disk-full = Hedef disk dolu
err-interrupted = İşlem kesintiye uğradı
err-verify-failed = Kopyalama sonrası doğrulama başarısız oldu
err-path-escape = Yol reddedildi — üst dizin (..) bölümleri veya geçersiz baytlar içeriyor
err-path-too-long = Windows için çok uzun yol (259 karakterden fazla)
err-path-invalid-encoding = Yol reddedildi — dize geçersiz UTF-8 / değiştirme karakterleri içeriyor
err-helper-invalid-json = Ayrıcalıklı yardımcı hatalı biçimli JSON aldı; bu istek yoksayılıyor
err-helper-grant-out-of-band = GrantCapabilities, durumsuz işleyici tarafından değil yardımcı çalıştırma döngüsü tarafından işlenmelidir
err-helper-root-proof = Ayrıcalıklı yardımcı root olarak çalıştığını kanıtlayamadı, bu yüzden kullanılmadı
err-randomness-unavailable = İşletim sistemi rastgele sayı üreteci başarısız oldu; bir oturum kimliği üretilemiyor
err-sparseness-mismatch = Seyrek düzen hedefte korunamadı
err-io-other = Bilinmeyen G/Ç hatası

# Collision modal (Phase 8)
collision-modal-title = Dosya zaten var
collision-modal-overwrite = Üzerine yaz
collision-modal-overwrite-if-newer = Daha yeniyse üzerine yaz
collision-modal-skip = Atla
collision-modal-keep-both = İkisini de tut
collision-modal-rename = Yeniden adlandır…
collision-modal-apply-to-all = Tümüne uygula
collision-modal-source = Kaynak
collision-modal-destination = Hedef
collision-modal-size = Boyut
collision-modal-modified = Değiştirilme
collision-modal-hash-check = Hızlı karma (SHA-256)
collision-modal-hash-computing = Hesaplanıyor…
collision-modal-hash-identical = Aynı
collision-modal-hash-different = Farklı
collision-modal-rename-placeholder = Yeni dosya adı
collision-modal-confirm-rename = Yeniden adlandır

# Error log drawer (Phase 8)
error-log-title = Hata günlüğü
error-log-empty = Günlüğe alınmış hata yok
error-log-export-csv = CSV dışa aktar
error-log-export-txt = Metin dışa aktar
error-log-clear = Günlüğü temizle
error-log-col-time = Zaman
error-log-col-job = İş
error-log-col-path = Yol
error-log-col-code = Kod
error-log-col-message = İleti
error-log-col-resolution = Çözüm

# History drawer (Phase 9)
history-title = Geçmiş
history-empty = Henüz kaydedilmiş iş yok
history-unavailable = Kopyalama geçmişi kullanılamıyor. Uygulama başlangıçta SQLite deposunu açamadı.
history-filter-any = herhangi
history-filter-kind = Tür
history-filter-status = Durum
history-filter-text = Ara
history-refresh = Yenile
history-export-csv = CSV dışa aktar
history-purge-30 = 30 günden eskileri temizle
history-rerun = Yeniden çalıştır
history-detail-open = Ayrıntılar
history-detail-title = İş ayrıntıları
history-detail-empty = Kaydedilmiş öğe yok
history-col-date = Tarih
history-col-kind = Tür
history-col-src = Kaynak
history-col-dst = Hedef
history-col-files = Dosya
history-col-size = Boyut
history-col-status = Durum
history-col-duration = Süre
history-col-error = Hata
toast-history-exported = Geçmiş dışa aktarıldı
toast-history-rerun-queued = Yeniden çalıştırma kuyruğa alındı

# Totals drawer (Phase 10)
footer-totals = Toplamlar
totals-title = Toplamlar
totals-loading = Toplamlar yükleniyor…
totals-card-bytes = Kopyalanan toplam bayt
totals-card-files = Dosya
totals-card-jobs = İş
totals-card-avg-rate = Ortalama verim
totals-errors = hata
totals-spark-title = Son 30 gün
# MT
totals-window-bytes = Kopyalanan
totals-window-busiest = En yoğun gün
totals-kinds-title = Türe göre
totals-saved-title = Kazanılan süre (tahmini)
totals-saved-note = Aynı iş yükünün temel bir dosya yöneticisi kopyalamasına kıyasla tahmini.
totals-reset = İstatistikleri sıfırla
totals-reset-confirm = Bu, kaydedilmiş her işi ve öğeyi siler. Devam edilsin mi?
totals-reset-confirm-yes = Evet, sıfırla
toast-totals-reset = İstatistikler sıfırlandı

# Phase 11a — i18n core: surface remaining user-visible strings so
# every string on a main-window screen flows through Fluent.

# Header language switcher (temporary placement — folds into
# Settings → General in Phase 12).
header-language-label = Dil
header-language-title = Dili değiştir

# Job-kind labels. History filter, Totals breakdown, and history
# rows all map wire-format `kind` strings to these labels.
kind-copy = Kopyala
kind-move = Taşı
kind-delete = Sil
kind-secure-delete = Güvenli silme
# MT
kind-verify = Doğrulama

# History status labels. Distinct from `state-*` because the
# history wire format uses plain `running`/`succeeded`/... rather
# than the live `JobState` enum the queue exposes.
status-running = Çalışıyor
status-succeeded = Başarılı
status-failed = Başarısız
status-cancelled = İptal edildi
# Per-item status (not job-level): `ok` / `skipped` are only
# reachable from the history detail view.
status-ok = Tamam
status-skipped = Atlandı

# History drawer: search field placeholder + purge toast.
history-search-placeholder = /yol
toast-history-purged = 30 günden eski { $count } iş temizlendi

# User-facing command-layer validation errors. The Rust side
# returns these keys when input is missing; the toast layer looks
# them up rather than showing the raw English.
err-source-required = En az bir kaynak yolu gereklidir.
err-destination-empty = Hedef yolu boş.
err-source-empty = Kaynak yolu boş.

# Localised duration formatting for the Totals drawer and ETA
# fields. `{ $ms }`, `{ $s }`, `{ $m }`, `{ $h }` are integer
# placeables — the formatter passes pre-computed values in.
duration-lt-1s = < 1 sn
duration-ms = { $ms } ms
duration-seconds = { $s } sn
duration-minutes-seconds = { $m } dk { $s } sn
duration-hours-minutes = { $h } sa { $m } dk
duration-zero = 0 sn

# Rate unit. Appended to a formatted byte size. Some languages
# render this with a leading space ("Ko/s"); keep it translatable
# even though the SI-derived "/s" is near-universal.
rate-unit-per-second = { $size }/sn

# Phase 11b — Settings modal skeleton. Phase 12 expanded this into a
# full six-tab preferences window; the `settings-phase-12-hint` key
# is retired in favour of `settings-tab-profiles` + concrete labels.
settings-title = Ayarlar
settings-tab-general = Genel
settings-tab-appearance = Görünüm
settings-section-language = Dil
settings-phase-12-hint = Daha fazla ayar (tema, aktarım varsayılanları, doğrulama algoritması, profiller) Aşama 12'de gelir.

# Phase 12 — full Settings window keys. Grouped by tab so the
# human-review pass can pick one section at a time. Every field
# label and every option label that the user will actually read
# has its own key; dynamic wire values (enum discriminants like
# "auto" / "prefer") stay untranslated on the wire.

settings-loading = Ayarlar yükleniyor…
settings-tab-transfer = Aktarım
settings-tab-filters = Filtreler
settings-tab-shell = Kabuk
settings-tab-advanced = Gelişmiş
settings-tab-updater = Güncellemeler
settings-tab-profiles = Profiller

# Opt-in anonymous bug reporting (Havoc standard)
# MT
settings-tab-bugreport = Hata bildir

# Phase 51 — end-to-end encrypted collaboration
# MT
settings-tab-collab = İş birliği
collab-intro = Paylaştığınız dosyalar yalnızca burada listelenen kişilerin açabileceği şekilde şifrelenir. Herkes kendi anahtarını saklar; ortak parola yoktur.
collab-forward-only = Birini kaldırmak, bundan sonra şifrelenen dosyaları kimin açabileceğini değiştirir. Daha önce okuyabildiklerini geri almaz.
collab-members = Kişiler
collab-none = Henüz kimse eklenmedi.
collab-label = Ad
collab-recipient = Açık anahtarı
collab-add = Ekle
collab-remove = Kaldır
collab-remove-confirm = { $name } kaldırılsın mı? Zaten açabildiği dosyalar onda kalır; bundan sonra mühürlenen dosyalar onu dışarıda bırakır.
collab-generate = Biri için anahtar üret
collab-identity-once = Şimdi kopyalayın — yalnızca bir kez gösterilir ve paylaşılan dosyaları açmanın tek yoludur:
collab-files-heading = Ekip dosyaları
collab-files-hint = Bir dosyayı her üyenin açabileceği şekilde mühürleyin ya da size verilen sırla sizin için mühürlenmiş bir dosyayı açın.
collab-encrypt-file = Ekip için dosya şifrele…
collab-your-secret = Kimlik sırrınız
collab-decrypt-file = Dosyanın şifresini çöz…
toast-collab-encrypted = Dosya ekip için şifrelendi
toast-collab-decrypted = Dosyanın şifresi çözüldü
collab-sas-label = Doğrulama kodu
collab-sas-hint = Kodu karşı tarafa yüksek sesle okuyun. Kodlar eşleşiyorsa her biriniz diğerinin gerçek anahtarına sahipsiniz.

# Phase 53 — optional decoded video frames (user-supplied ffmpeg)
# MT
merge-heading = Video önizlemeleri
merge-compare-title = İki sürümü karşılaştır
merge-compare-open = Karşılaştır
merge-compare-reading = İki sürüm okunuyor…
merge-compare-none = Bu tür dosyanın önizlemesi yok.
merge-compare-existing = Zaten var
merge-compare-incoming = Gelen
merge-compare-file = Dosyanın şimdiki hali
merge-compare-kept = Yanında tutulan kopya
merge-image-blend = Karıştır
merge-image-changes = Değişiklikler
merge-image-stats = Piksellerin { $changed } kadarı değişti ({ $width } × { $height }).
merge-psd-same = Hiçbir katman değişmedi.
merge-psd-added = Eklendi
merge-psd-removed = Kaldırıldı
merge-psd-repainted = Yeniden boyandı
merge-psd-visibility-changed = Gösterildi veya gizlendi
merge-psd-undecodable = Karşılaştırılamadı
merge-audio-wave = { $side }: dalga biçimi, { $seconds }
merge-audio-same = Örnekler aynı.
merge-audio-differs = Farklılar: uzunlukta { $delta }, ortalama ses düzeyinde { $loudness }.
merge-video-reencode = Aynı uzunluk ve boyut, farklı baytlar: büyük olasılıkla yeniden kodlandı.
merge-video-differs = Uzunlukları { $delta } farklı.
merge-video-ffmpeg-off = Karelerini görmek için Ayarlar → İş birliği’nde video önizlemelerini açın.
merge-pdf-pages = Sayfalar: { $delta }
merge-pdf-resized = Boyutu değişen sayfalar: { $pages }
merge-pdf-rotated = Döndürülen sayfalar: { $pages }
merge-ffmpeg-hint = Freally sürümleri karşılaştırırken videodan kareler gösterebilir. Bunun için ffmpeg gerekir; ürünle birlikte gelmez — kendiniz kurun, Freally onu kullanır. Geri kalan her şey onsuz da çalışır.
merge-ffmpeg-enable = Video kareleri için ffmpeg kullan
merge-ffmpeg-path = ffmpeg konumu (boş bırakılırsa PATH aranır)
merge-ffmpeg-found = Bulundu
merge-ffmpeg-missing = ffmpeg bulunamadı. Video karşılaştırma yine çalışır; görüntü yerine süre, boyut ve iz bilgilerini gösterir.
merge-ffmpeg-disabled = Video kareleri kapalı. Görüntüleri karşılaştırmak için Ayarlar'dan ffmpeg'i açın.

collab-revoked = Kaldırılanlar
collab-no-roster = Henüz bir kişi listesi yok. Dosya paylaşmadan önce birini ekleyin.
collab-admin-key-corrupt = Kayıtlı yönetici anahtarı okunamadı. Bozulmuş olabilir.

bugreport-intro = Bildirimler anonimdir ve asla otomatik gönderilmez. Ne göndereceğinizi siz seçer ve Gönder’e siz basarsınız — bizim işlettiğimiz bir sunucu yok.
bugreport-picture-ready = Bu pencerenin bir görüntüsü panonuzda. Sorun ya da e-posta açılınca metninde Ctrl+V'ye (Mac'te Cmd+V) basarak ekleyin.
bugreport-pending = Önceki çalışmadan bir çökme raporu bekliyor.
bugreport-description-label = Ne oldu?
bugreport-include-crash = Çökme raporunu ekle
bugreport-preview-label = Tam olarak ne gönderileceğini göster
bugreport-send-github = GitHub’da konu aç
bugreport-send-gmail = Gmail’i aç
bugreport-send-email = E-posta uygulamamı aç
bugreport-dismiss-crash = Çökme raporunu sil
bugreport-simulate = Çökme raporu benzetimi yap


# General tab additions
settings-section-theme = Tema
# MT
settings-interface-sounds = Arayüz sesleri
# MT
settings-interface-sounds-volume = Arayüz sesi düzeyi
settings-theme-auto = Otomatik
settings-theme-light = Açık
settings-theme-dark = Koyu
settings-start-with-os = Sistem başlangıcında çalıştır
settings-single-instance = Tek çalışan örnek
settings-minimize-to-tray = Kapatınca sistem tepsisine küçült
settings-error-display-mode = Hata istemi biçimi
settings-error-display-modal = Kalıcı pencere (uygulamayı engeller)
settings-error-display-drawer = Çekmece (engellemez)
settings-error-display-mode-hint = Kalıcı pencere, siz karar verene kadar kuyruğu durdurur. Çekmece kuyruğu sürdürür ve hataları köşede ayıklamanıza olanak tanır.
settings-paste-shortcut = Dosyaları genel kısayolla yapıştır
settings-paste-shortcut-combo = Kısayol birleşimi
settings-paste-shortcut-hint = Explorer / Finder / Files'tan kopyalanan dosyaları Freally File Manager ile yapıştırmak için bu birleşime sisteminizin herhangi bir yerinde basın. CmdOrCtrl, macOS'ta Cmd, Windows / Linux'ta Ctrl olarak çözümlenir.
settings-clipboard-watcher = Kopyalanan dosyalar için panoyu izle
settings-clipboard-watcher-hint = Panoda dosya URL'leri belirdiğinde, Freally File Manager ile yapıştırabileceğinizi belirten bir bildirim göster. Etkinken her 500 ms'de bir yoklar.

# Transfer tab
settings-buffer-size = Arabellek boyutu
settings-verify = Kopyalamadan sonra doğrula
settings-verify-off = Kapalı
settings-concurrency = Eşzamanlılık
settings-concurrency-auto = Otomatik
settings-reflink = Reflink / hızlı yollar
settings-reflink-prefer = Tercih et
settings-reflink-avoid = Reflink'ten kaçın
settings-reflink-disabled = Her zaman eşzamansız motoru kullan
settings-fsync-on-close = Kapatırken diske eşitle (daha yavaş, daha güvenli)
settings-preserve-timestamps = Zaman damgalarını koru
settings-preserve-permissions = İzinleri koru
settings-preserve-acls = ACL'leri koru
settings-preserve-sparseness = Seyrek dosyaları koru
settings-preserve-sparseness-hint = Yalnızca seyrek dosyaların (VM diskleri, veritabanı dosyaları) ayrılmış bölümlerini kopyala; böylece hedef, diskte kaynakla aynı boyutta kalır.
settings-force-parallel-chunks = Paralel çok parçalı kopyalama (yalnızca RAID / diziler)
settings-force-parallel-chunks-hint = Her büyük kopyalamayı eşzamanlı parçalara böler. Yalnızca şeritli/RAID/ağ hedeflerinde yardımcı olur; tek bir SSD/NVMe'yi YAVAŞLATIR (-%25 ila -%76). Hedef çok diskli bir dizi değilse kapalı bırakın.

# Shell tab
settings-context-menu = Kabuk bağlam menüsü girişlerini etkinleştir
settings-intercept-copy = Varsayılan kopyalama işleyicisini yakala (Windows)
settings-intercept-copy-hint = Açıkken Explorer'ın Ctrl+C / Ctrl+V işlemleri Freally File Manager üzerinden yönlendirilir. Kayıt Aşama 14'te gelir.
settings-notify-completion = İş tamamlandığında bildir
notice-job-done-title = Aktarım tamamlandı
notice-job-done-body = { $name }: { $files } dosya, { $size }
notice-job-failed-title = Aktarım başarısız oldu
notice-job-failed-body = { $name }: { $error }


# Advanced tab
settings-log-level = Günlük düzeyi
settings-applies-next-start = Uygulama bir sonraki başlatılışında geçerli olur.
settings-log-off = Kapalı
settings-telemetry = Telemetri
settings-telemetry-never = Asla — hiçbir günlük düzeyinde sunucuya veri gönderilmez
settings-error-policy = Varsayılan hata ilkesi
settings-error-policy-ask = Sor
settings-error-policy-skip = Atla
settings-error-policy-retry = Geri çekilmeyle yeniden dene
settings-error-policy-abort = İlk hatada durdur
settings-history-retention = Geçmiş saklama süresi (gün)
settings-history-retention-hint = 0 = sonsuza dek tut. Diğer değerler, başlangıçta eski işleri otomatik temizler.
settings-database-path = Veritabanı yolu
settings-database-path-default = (varsayılan — işletim sistemi veri dizini)
settings-reset-all = Varsayılanlara sıfırla
settings-ok = Tamam
settings-apply = Uygula
settings-restore-defaults = Varsayılanları Geri Yükle
settings-unsaved-changes = kaydedilmemiş değişiklikler
settings-reset-confirm = Her tercih varsayılanına sıfırlansın mı? Profiller etkilenmez.

# Profiles tab
settings-profiles-hint = Geçerli ayarları bir adla kaydedin; tek tek ayarlara dokunmadan geri dönmek için sonra yükleyin.
settings-profile-name-placeholder = Profil adı
settings-profile-save = Kaydet
settings-profile-import = İçe aktar…
settings-profile-load = Yükle
settings-profile-export = Dışa aktar…
settings-profile-delete = Sil
settings-profile-empty = Henüz kaydedilmiş profil yok.
settings-profile-import-prompt = İçe aktarılan profilin adı:

# Toasts driven by Phase 12 profile actions
toast-settings-reset = Ayarlar sıfırlandı
toast-profile-saved = Profil kaydedildi
toast-profile-loaded = Profil yüklendi
toast-profile-exported = Profil dışa aktarıldı
toast-profile-imported = Profil içe aktarıldı

# Phase 14a — enumeration-time filters
settings-filters-hint = Motor onları hiç açmasın diye dosyaları sıralama anında atlayın. Dahil etmeler yalnızca dosyalara uygulanır; hariç tutmalar eşleşen dizinleri de budar.
settings-filters-enabled = Ağaç kopyalamaları için filtreleri etkinleştir
settings-filters-include-globs = Dahil etme glob'ları
settings-filters-include-globs-placeholder = **/*.txt
settings-filters-include-globs-hint = Satır başına bir glob. Boş değilken bir dosyanın hayatta kalması için en az bir dahil etmeyle eşleşmesi gerekir. Dizinlerin içine her zaman inilir.
settings-filters-exclude-globs = Hariç tutma glob'ları
settings-filters-exclude-globs-placeholder = **/node_modules
settings-filters-exclude-globs-hint = Satır başına bir glob. Eşleşmeler dizinler için tüm alt ağacı budar; eşleşen dosyalar atlanır.
settings-filters-size-range = Dosya boyutu aralığı
settings-filters-min-size-bytes = En küçük boyut (bayt, boş = alt sınır yok)
settings-filters-max-size-bytes = En büyük boyut (bayt, boş = üst sınır yok)
settings-filters-date-range = Değiştirilme zamanı aralığı
settings-filters-min-mtime = Şu tarihte veya sonrasında değiştirilmiş
settings-filters-max-mtime = Şu tarihte veya öncesinde değiştirilmiş
settings-filters-attributes = Öznitelik bitleri
settings-filters-skip-hidden = Gizli dosyaları / klasörleri atla
settings-filters-skip-system = Sistem dosyalarını atla (yalnızca Windows)
settings-filters-skip-readonly = Salt okunur dosyaları atla

# Phase 15 — auto-update
settings-updater-hint = Freally File Manager, imzalı güncellemeleri günde en fazla bir kez denetler. Güncellemeler uygulamadan sonraki çıkışta yüklenir.
settings-updater-auto-check = Başlangıçta güncellemeleri denetle
settings-updater-channel = Sürüm kanalı
settings-updater-channel-stable = Kararlı
settings-updater-channel-beta = Beta (ön sürüm)
settings-updater-last-check = Son denetlenme
settings-updater-last-never = Hiçbir zaman
settings-updater-check-now = Şimdi güncellemeleri denetle
settings-updater-checking = Denetleniyor…
settings-updater-available = Güncelleme var
settings-updater-up-to-date = En son sürümü çalıştırıyorsunuz.
settings-updater-dismiss = Bu sürümü atla
settings-updater-dismissed = Atlandı
toast-update-available = Daha yeni bir sürüm var
toast-update-up-to-date = Zaten en son sürümdesiniz

# Phase 19a — disk-backed file enumeration (a scan database on disk)
scan-progress-title = Taranıyor…
scan-progress-stats = { $files } dosya · şu ana dek { $bytes }
scan-pause-button = Taramayı duraklat
scan-resume-button = Taramayı sürdür
scan-cancel-button = Taramayı iptal et
scan-cancel-confirm = Tarama iptal edilip ilerleme atılsın mı?
scan-db-header = Tarama veritabanı
scan-db-hint = Milyonlarca dosyalı işler için disk üzerinde tarama veritabanı.
advanced-scan-hash-during = Tarama sırasında sağlama toplamlarını hesapla
advanced-scan-db-path = Tarama veritabanı konumu
advanced-scan-retention-days = Tamamlanan taramaları şu süre sonra otomatik sil (gün)
advanced-scan-max-keep = Tutulacak en fazla tarama veritabanı sayısı

# Phase 19b — filesystem-snapshot source for locked files.
# A destination too long for Windows, and Windows' own long paths (2026-11-21).
settings-long-paths = Windows için çok uzun yollar
settings-long-paths-keep = Uzun bırak
settings-long-paths-shorten = Sığması için dosya adını kısalt
settings-long-paths-skip = Dosyayı atla ve nedenini söyle
settings-long-paths-hint = 259 karakterden uzun. Freally her uzunlukta yolu kopyalar; uzun yolları okumayan programlar (Windows uzun yolları açık değilse Gezgin de) bunları açamaz. Kısaltma, adın başını ve uzantısını korur.
settings-windows-long-paths = Windows uzun yolları
settings-windows-long-paths-on = Açık
settings-windows-long-paths-off = Kapalı
settings-windows-long-paths-turn-on = Aç…
settings-windows-long-paths-hint = Tüm bilgisayar için tek bir ayar: açıkken uzun yolları okuyan programlar bunları açabilir. Windows bir kez izninizi ister.
settings-windows-long-paths-failed = Windows uzun yolları açılamadı: { $error }
settings-on-locked = Bir dosya kilitliyken
settings-on-locked-ask = İlk seferinde sor
settings-on-locked-retry = Kısa süre yeniden dene, sonra hatayı bildir
settings-on-locked-skip = Kilitli dosyayı atla
settings-on-locked-snapshot = Bir dosya sistemi anlık görüntüsü kullan
settings-on-locked-hint = "Dosya başka bir işlem tarafından kullanılıyor" hatalarını ortadan kaldırır. Freally File Manager, kaynak birimin anlık görüntüsünü alır (Windows'ta VSS, Linux'ta ZFS/Btrfs, macOS'ta APFS) ve anlık görüntü kopyasından okur.
settings-conflict-profiles-heading = Çakışma profilleri
settings-conflict-profiles-hint = Çakışma penceresinden kaydedilen bir profil, çakışmaları kurallarıyla yanıtlar. Burada seçilen her yeni işe uygulanır.
settings-conflict-profiles-none = Hiçbiri: her çakışmada sor
settings-conflict-profiles-empty = Henüz kayıtlı profil yok. Çakışma penceresinden bir tane kaydedin.
settings-conflict-profiles-delete = { $name } profilini sil
settings-conflict-profiles-delete-confirm = “{ $name }” çakışma profili silinsin mi?
snapshot-prompt-title = Bu dosya başka bir işlem tarafından kullanılıyor
snapshot-prompt-body = Başka bir program { $path } dosyasını özel yazma için açık tutuyor. Freally File Manager'in bu ve aynı birimdeki benzer dosyaları nasıl ele alacağını seçin.
snapshot-source-active = 📷 { $volume } biriminin { $kind } anlık görüntüsünden okunuyor
snapshot-create-failed = Kaynak birimin anlık görüntüsü oluşturulamadı
snapshot-vss-needs-elevation = Bir VSS anlık görüntüsünden okumak Yönetici izni gerektirir. Freally File Manager sizden buna izin vermenizi isteyecek.
snapshot-cleanup-failed = Anlık görüntü yardımcısı bir temizleme hatası bildirdi — birimde kalıntı bir gölge kopya kalmış olabilir.

# Phase 20 — durable resume journal.
resume-prompt-title = Önceki aktarımlar sürdürülsün mü?
resume-prompt-body = Freally File Manager, önceki bir oturumdan { $count } tamamlanmamış aktarım algıladı. Her biri için ne yapılacağını seçin.
resume-prompt-resume = Devam et
resume-prompt-resume-all = Tümünü sürdür
resume-discard-one = Devam etme
resume-discard-all = Tümünü at
resume-aborted-hash-mismatch = Hedefin ilk { $offset } baytı kaynakla eşleşmiyor — baştan başlatılıyor.
settings-auto-resume = Kesintiye uğrayan işleri sormadan otomatik sürdür
settings-auto-resume-hint = Başlangıçtaki sürdürme istemini atla ve her tamamlanmamış işi sessizce yeniden kuyruğa al. Varsayılan olarak kapalı.

# Phase 21 — bandwidth shaping (GCRA token bucket + schedule + auto-throttle).
settings-tab-network = Ağ
settings-network-hint = Ağın geri kalanını kullanılabilir tutmak için aktarım hızınızı sınırlayın. Genel olarak uygulayın, günlük bir programı izleyin ya da sınırlı Wi-Fi / pil / hücresel bağlantılara otomatik tepki verin.
settings-network-mode = Bant genişliği sınırı
settings-network-mode-off = Kapalı (sınır yok)
settings-network-mode-fixed = Sabit değer
settings-network-mode-schedule = Program kullan
settings-network-cap-mbps = Sınır (MB/sn)
settings-network-schedule = Program (rclone biçimi)
settings-network-schedule-hint = Boşlukla ayrılmış HH:MM,hız sınırları ve isteğe bağlı Mon-Fri,hız gün kuralları. Hızlar: 512k, 10M, 2G, off, unlimited. Örnek: 08:00,512k 18:00,10M Sat-Sun,unlimited.
settings-network-schedule-valid = { $count } kural okundu.
settings-network-schedule-invalid = Henüz bir zamanlama değil: { $error }
settings-network-auto-header = Otomatik kısma
settings-network-auto-metered = Sınırlı Wi-Fi'de
settings-network-auto-battery = Pildeyken
settings-network-auto-cellular = Hücreseldeyken
settings-network-auto-unchanged = Geçersiz kılma
settings-network-auto-pause = Aktarımları duraklat
settings-network-auto-cap = Sabit değere sınırla
shape-badge-paused = duraklatıldı
shape-badge-tooltip = Bant genişliği sınırı etkin — Ayarlar → Ağ'ı açmak için tıklayın
shape-badge-source-schedule = programlı
shape-badge-source-metered = sınırlı
shape-badge-source-battery = pildeyken
shape-badge-source-cellular = hücresel
shape-badge-source-settings = etkin
shape-error-schedule-invalid = Program biçimi geçerli değil: { $message }

# Phase 22 — aggregate conflict dialog v2 (thumbnails, per-pattern
# rules, and reusable conflict profiles). Every key below is user-
# visible text in the `ConflictBatchModal.svelte` component.
conflict-batch-title = { $jobname } içinde { $count } dosya çakışması
conflict-batch-state-pending = Bekliyor
conflict-batch-state-resolved = Çözüldü
conflict-batch-action-overwrite = Üzerine yaz
conflict-batch-action-skip = Atla
conflict-batch-action-keep-both = İkisini de tut
conflict-batch-action-newer-wins = Yeni olan kazanır
conflict-batch-action-larger-wins = Büyük olan kazanır
conflict-batch-bulk-apply-selected = Seçilenlere uygula
conflict-batch-bulk-apply-extension = Bu uzantının tümüne uygula
conflict-batch-bulk-apply-glob = Eşleşen glob'a uygula…
conflict-batch-bulk-apply-remaining = Kalan tümüne uygula
conflict-batch-bulk-glob-placeholder = ör. **/*.tmp
conflict-batch-save-profile = Bu kuralları profil olarak kaydet…
conflict-batch-profile-placeholder = Profil adı
conflict-batch-matched-rule = '{ $rule }' kuralı yoluyla → { $action }
conflict-batch-empty = Tüm çakışmalar çözüldü
conflict-batch-source-vs-destination = Kaynak ile hedef
conflict-batch-source-label = Kaynak
conflict-batch-destination-label = Hedef
conflict-batch-size-label = Boyut
conflict-batch-modified-label = Değiştirilme
conflict-batch-close = Kapat
conflict-batch-profile-saved = Çakışma profili kaydedildi

# Phase 23 — sparse-file preservation. The toast fires once per
# destination volume when the filesystem can't preserve holes; the
# warning line is surfaced in the job detail drawer so the user knows
# the dst is larger on disk than the source was.
sparse-not-supported-title = Hedef, seyrek dosyaları dolduruyor
sparse-not-supported-body = { $dst_fs } seyrek dosyaları desteklemiyor. Kaynaktaki boşluklar sıfır olarak yazıldı; bu nedenle hedef diskte daha büyük.
# A move into a folder already there leaves the source folders it emptied (Apple's US 8,694,550; the owner's choice, 2026-12-07).
move-folders-kept = Boşaltılan kaynak klasörler yerinde bırakıldı: { $count }, { $path } içinde. Artık gerekmediğinde onları silin.
sparse-warning-densified = Seyrek düzen korundu: yalnızca ayrılmış bölümler kopyalandı.
sparse-warning-mismatch = Seyrek düzen uyuşmazlığı — hedef beklenenden büyük olabilir.

# Phase 24 — security-metadata preservation. The Mark-of-the-Web
# (Zone.Identifier ADS) toggle is security-sensitive: turning it off
# lets a downloaded executable shed its SmartScreen / Office Protected
# View flag on copy, which is why the tooltip carries an explicit
# warning. AppleDouble fallback emits `._<filename>` sidecars on
# destination filesystems that can't hold the foreign metadata.
settings-preserve-security-metadata = Güvenlik meta verilerini koru
settings-preserve-security-metadata-hint = Her kopyalamada bant dışı meta veri akışlarını (NTFS ADS / xattr'lar / POSIX ACL'leri / SELinux bağlamları / Linux dosya yetenekleri / macOS kaynak çatalları) yakala ve yeniden uygula.
settings-preserve-motw = Mark-of-the-Web'i koru (internetten indirildi işareti)
settings-preserve-motw-hint = Güvenlik için kritik. SmartScreen ve Office Korumalı Görünüm, internetten indirilen dosyalar hakkında uyarmak için bu akışı kullanır. Devre dışı bırakmak, indirilen bir yürütülebilir dosyanın kopyalanırken köken işaretini bırakmasına ve işletim sistemi korumalarını aşmasına izin verir.
settings-preserve-posix-acls = POSIX ACL'lerini ve genişletilmiş öznitelikleri koru
settings-preserve-posix-acls-hint = user.* / system.* / trusted.* xattr'larını ve POSIX erişim denetim listelerini kopyalama boyunca taşı.
settings-preserve-selinux = SELinux bağlamlarını koru
settings-preserve-selinux-hint = security.selinux etiketini kopyalama boyunca taşı; böylece MAC ilkeleri altında çalışan arka plan hizmetleri dosyaya yine erişebilir.
settings-preserve-resource-forks = macOS kaynak çatallarını ve Finder bilgisini koru
settings-preserve-resource-forks-hint = Eski kaynak çatalını ve FinderInfo'yu (renk etiketleri, Carbon meta verisi) kopyalama boyunca taşı.
settings-appledouble-fallback = Uyumsuz dosya sistemlerinde AppleDouble yan dosyası kullan
meta-translated-to-appledouble = Yabancı meta veri AppleDouble yan dosyasında saklandı (._{ $ext })

# Phase 25 — two-way sync with vector-clock conflict detection.
# The drawer lists configured sync pairs; each pair runs an
# independent reconciliation round against a per-pair `.freally-sync.db`
# state store. Concurrent edits from a common ancestor surface as
# conflicts rather than silent overwrites; the losing side's content
# is preserved as `name.sync-conflict-YYYYMMDD-HHMMSS-<host>.ext`.
footer-sync = Eşitleme
sync-drawer-title = İki yönlü eşitleme
sync-drawer-hint = İki klasörü sessiz üzerine yazmalar olmadan eşitleyin. Eşzamanlı düzenlemeler, çözebileceğiniz çakışmalar olarak ortaya çıkar.
sync-add-pair = Çift ekle
sync-add-cancel = İptal
sync-refresh = Yenile
sync-add-save = Çifti kaydet
sync-add-saving = Kaydediliyor…
sync-add-missing-fields = Etiket, sol yol ve sağ yolun tümü gereklidir.
sync-remove-confirm = Bu eşitleme çifti kaldırılsın mı? Durum veritabanı korunur; klasörlere dokunulmaz.
sync-field-label = Etiket
sync-field-label-placeholder = ör. Belgeler ↔ NAS
sync-field-left = Sol klasör
sync-field-left-placeholder = Mutlak bir yol seçin veya yapıştırın
sync-field-right = Sağ klasör
sync-field-right-placeholder = Mutlak bir yol seçin veya yapıştırın
sync-field-mode = Mod
sync-mode-two-way = İki yönlü
sync-mode-mirror-left-to-right = Yansıt (sol → sağ)
sync-mode-mirror-right-to-left = Yansıt (sağ → sol)
sync-mode-contribute-left-to-right = Katkıda bulun (sol → sağ, silme yok)
sync-no-pairs = Henüz yapılandırılmış eşitleme çifti yok. Başlamak için "Çift ekle"ye tıklayın.
sync-loading = Yapılandırılmış çiftler yükleniyor…
sync-never-run = Hiç çalıştırılmadı
sync-running = Çalışıyor
sync-reading = Klasörler okunuyor…
sync-progress = { $total } dosyadan { $done } tanesi
sync-run-now = Şimdi çalıştır
sync-cancel = İptal
sync-remove-pair = Kaldır
sync-view-conflicts = Çakışmaları görüntüle ({ $count })
sync-conflicts-heading = Çakışmalar
sync-no-conflicts = Son çalıştırmadan çakışma yok.
sync-winner = Kazanan
sync-side-left-to-right = sol
sync-side-right-to-left = sağ
sync-conflict-kind-concurrent-write = Eşzamanlı düzenleme
sync-conflict-kind-delete-edit = Silme ↔ düzenleme
sync-conflict-kind-add-add = Her iki taraf da ekledi
sync-conflict-kind-corrupt-equal = İçerik yeni bir yazma olmadan ayrıştı
sync-resolve-keep-left = Solu tut
sync-resolve-keep-right = Sağı tut
sync-resolve-keep-both = İkisini de tut
sync-pause = Duraklat
sync-resume = Sürdür
sync-engine-tri-tree = Üç ağaçlı çakışma motoru
sync-engine-tri-tree-hint = Her çakışmayı iki tarafa ve son ortak durumlarına bakarak karara bağlar. Her çiftin bir sonraki çalışmasından itibaren geçerlidir.
sync-error-prefix = Eşitleme hatası

# Phase 26 — real-time mirror watcher. "Live mirror" starts a
# filesystem watcher on the pair's left side; every debounced event
# triggers a re-sync. The watcher filters vim swap files / Office
# lock files / atomic-save temp names so one logical save becomes
# exactly one sync round.
live-mirror-start = Canlı yansıtmayı başlat
live-mirror-stop = Canlı yansıtmayı durdur
live-mirror-watching = İzleniyor
live-mirror-toggle-hint = Algılanan her dosya sistemi değişikliğinde otomatik yeniden eşitle. Etkin çift başına bir arka plan iş parçacığı.
watch-event-prefix = Dosya değişikliği
watch-overflow-recovered = İzleyici arabelleği taştı; kurtarmak için yeniden sıralanıyor

# Phase 27 — content-defined chunk store. Enables delta-resume (a
# retry only re-writes chunks that actually changed) and same-job
# dedup (files sharing content blocks store those blocks once). The
# store is disk-backed under `<data-dir>/chunks/` by default and is
# the foundation for the Phase 49–51 moonshot repository phases.
chunk-store-section = Yığın deposu
chunk-store-enable = Yığın deposunu etkinleştir (delta sürdürme ve yinelenenleri ayıklama)
chunk-store-enable-hint = Kopyalanan her dosyayı içeriğine göre (FastCDC) böler ve yığınları içerik adresli depolar. Yeniden denemeler yalnızca değişen yığınları yeniden yazar; içerik paylaşan dosyalar otomatik olarak yinelenenleri ayıklar.
chunk-store-location = Yığın deposu konumu
chunk-store-max-size = En fazla yığın deposu boyutu
chunk-store-prune = Şu süreden eski yığınları buda (gün)
chunk-store-savings = Yığın yinelenenleri ayıklama ile { $gib } GiB kazanıldı
chunk-store-disk-usage = { $chunks } yığın genelinde { $size } kullanılıyor

# Phase 28 — tray-resident Drop Stack. The stack is a persistent list
# of paths gathered from multiple sources (Explorer drag, main-window
# context menu, CLI, drag onto the Drop Stack window) that the user
# can dispatch to a destination in one go.
dropstack-window-title = Drop Stack
dropstack-tray-open = Drop Stack
tray-show = Göster
tray-quit = Çık
dropstack-empty-title = Drop Stack boş
dropstack-empty-hint = Eklemek için buraya Explorer'dan dosya sürükleyin.
dropstack-add-to-stack = Drop Stack'e ekle
dropstack-copy-all-to = Tümünü şuraya kopyala…
dropstack-move-all-to = Tümünü şuraya taşı…
dropstack-clear = Yığını temizle
dropstack-remove-row = Yığından kaldır
dropstack-path-missing-toast = { $path } bırakıldı — dosya artık yok.
dropstack-always-on-top = Drop Stack'i her zaman üstte tut
dropstack-show-tray-icon = Freally File Manager tepsi simgesini göster
dropstack-open-on-start = Uygulama başlangıcında Drop Stack'i otomatik aç
dropstack-count = { $count } yol

# Phase 29 — spring-loaded folders + native DnD polish. The Settings
# → General tab carries the knobs; DropTarget / DestinationPicker
# Svelte components use the dropzone-* keys at runtime.
settings-dnd-heading = Sürükle ve bırak
settings-dnd-spring-load = Sürüklerken klasörleri otomatik aç
settings-dnd-spring-delay = Otomatik açma gecikmesi (ms)
settings-dnd-thumbnails = Sürükleme küçük resimlerini göster
settings-dnd-invalid-highlight = Geçersiz bırakma hedeflerini vurgula
dropzone-invalid-title = Geçerli bir bırakma hedefi değil
dropzone-invalid-readonly = Hedef salt okunur
dropzone-picker-title = Bir hedef seçin
dropzone-picker-up = Yukarı
dropzone-picker-path = Geçerli yol
dropzone-picker-root = Kökler
dropzone-picker-use-this = Bu klasörü kullan
dropzone-picker-empty = Alt klasör yok
dropzone-picker-cancel = İptal

# Phase 30 — cross-platform path translation. Settings → Transfer
# exposes these under a "Cross-platform compatibility" subsection.
translate-heading = Platformlar arası uyumluluk
translate-unicode-label = Unicode normalleştirme
translate-unicode-auto = Hedefi otomatik algıla
translate-unicode-windows = NFC (Windows / Linux)
translate-unicode-macos = Olduğu gibi bırak (macOS / APFS)
translate-line-endings-label = Metin dosyaları için satır sonlarını çevir
translate-line-endings-allowlist = Metin dosyası uzantıları
reserved-name-label = Windows ayrılmış ad işleme
reserved-name-suffix = "_" ekle (CON.txt → CON_.txt)
reserved-name-reject = Reddet ve uyar
long-path-label = 260 karakteri aşınca Windows uzun yol önekini (\\?\) kullan
long-path-hint = Bazı ağ paylaşımları ve eski araçlar \\?\ ad alanını desteklemez.

# Phase 31 — power-aware copying. Settings → Power & State tab + the
# header badge that renders "⏸ Paused — Zoom call detected" when the
# runner's power subscriber has paused or capped due to a policy match.
power-heading = Güç ve Durum
power-enabled = Güce duyarlı kuralları etkinleştir
power-battery-label = Pildeyken
power-metered-label = Sınırlı Wi-Fi'de
power-cellular-label = Hücreseldeyken
power-presentation-label = Sunum yaparken (Zoom / Teams / Keynote)
power-fullscreen-label = Bir uygulama tam ekrandayken
power-thermal-label = CPU ısı kısıtlaması yaparken
power-rule-continue = Tam hızda devam et
power-rule-pause = Tüm işleri duraklat
power-rule-cap = Bant genişliğini sınırla
power-rule-cap-percent = Geçerli hızın bir yüzdesine sınırla
power-reason-on-battery = pildeyken
power-reason-metered-network = sınırlı ağ
power-reason-cellular-network = hücresel ağ
power-reason-presenting = sunum modu
power-reason-fullscreen = tam ekran uygulaması
power-reason-thermal-throttling = CPU kısıtlama yapıyor

# Phase 31b — ambient power badge
# MT
power-badge-paused = Duraklatıldı
power-badge-capped = Sınırlandı
power-badge-tooltip = Bir güç ilkesi aktarımları sınırlıyor. Ayarlar → Güç bölümünü açın.


# Phase 32 — cloud backend matrix via OpenDAL. Settings → Remotes
# tab + the Add-backend wizard that writes one entry per remote into
# the keychain-backed credential store.
remote-heading = Uzak arka uçlar
remote-add = Arka uç ekle
remote-list-empty = Yapılandırılmış uzak arka uç yok
remote-test = Bağlantıyı sına
remote-test-success = Bağlantı başarılı
remote-test-failed = Bağlantı başarısız
remote-remove = Arka ucu kaldır
remote-key = { $name } üzerindeki nesne anahtarı
remote-key-placeholder = Nesne anahtarı (klasör/ad.uzantı)
remote-upload = Dosya yükle…
remote-download = İndir…
remote-uploaded = { $key } gönderildi ({ $size })
remote-downloaded = { $key } alındı ({ $size })
remote-transfers-running = { $count } aktarım sürüyor
remote-name-label = Görünen ad
remote-kind-label = Arka uç türü
remote-save = Arka ucu kaydet
remote-cancel = İptal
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
backend-local-fs = Yerel dosya sistemi
cloud-config-bucket = Kova
cloud-config-region = Bölge
cloud-config-endpoint = Uç nokta URL'si
cloud-config-root = Kök yol
cloud-error-invalid-config = Arka uç yapılandırması geçersiz
cloud-error-network = Arka uca bağlanırken ağ hatası
cloud-error-not-found = İstenen yolda nesne bulunamadı
cloud-error-permission = Uzak arka uç izni reddetti
cloud-error-keychain = İşletim sistemi anahtar zinciri erişimi başarısız oldu
settings-tab-remotes = Uzak konumlar
settings-tab-mobile = Mobil

# Phase 33 — mount Freally File Manager's chunk store + history archive as a
# read-only filesystem (FUSE / WinFsp). Surfaced by the History tab
# context menu's "Mount snapshot" action + the Settings → Advanced
# "Mount latest on launch" toggle.
mount-heading = Anlık görüntü bağla
mount-action-mount = Anlık görüntü bağla
mount-action-unmount = Bağlantıyı kaldır
mount-status-mounted = { $path } konumunda bağlandı
mount-error-unsafe-mountpoint = Bağlama noktası yolu güvenli değil
mount-error-mountpoint-not-empty = Bağlama noktası boş bir dizin olmalıdır
mount-error-backend-unavailable = Bağlama arka ucu bu sistemde kullanılamıyor
mount-error-archive-read = Arşiv okuması başarısız oldu
mount-picker-title = Bağlama noktası dizinini seçin
mount-toast-mounted = Anlık görüntü { $path } konumunda bağlandı
mount-toast-unmounted = Anlık görüntü bağlantısı kaldırıldı
mount-toast-failed = Bağlama başarısız: { $reason }
settings-mount-heading = Anlık görüntüleri bağla
settings-mount-hint = Geçmiş arşivini salt okunur bir dosya sistemi olarak sun. Aşama 33b çalıştırma akışını bağlar; çekirdek FUSE/WinFsp arka uçları Aşama 33c'de gelir.
settings-mount-on-launch = En son anlık görüntüyü başlangıçta bağla
settings-mount-on-launch-path = Bağlama noktası yolu
settings-mount-on-launch-path-placeholder = ör. C:\Mounts\freally

# Phase 34 — enterprise-grade audit log export + WORM (write-once-read-
# many) tamper-resistance. Settings → Advanced → Audit log collects the
# format + destination + rotation + WORM toggle; runtime records job and
# file events into the tamper-evident chain-hashed sink.
settings-audit-heading = Denetim günlüğü
settings-audit-hint = Her iş ve dosya olayının yalnızca eklemeli, kurcalamaya karşı kanıtlı günlüğü. Biçimler CSV, JSON satırları, RFC 5424 Syslog, ArcSight CEF ve QRadar LEEF içerir.
settings-audit-enable = Denetim günlüğünü etkinleştir
settings-audit-format = Günlük biçimi
settings-audit-format-json-lines = JSON satırları (önerilen varsayılan)
settings-audit-format-csv = CSV (elektronik tabloya uygun)
settings-audit-format-syslog = Syslog (RFC 5424)
settings-audit-format-cef = CEF (ArcSight)
settings-audit-format-leef = LEEF 2.0 (IBM QRadar)
settings-audit-file-path = Günlük dosyası yolu
settings-audit-file-path-placeholder = ör. C:\ProgramData\Freally\audit.log
settings-audit-max-size = Şu boyuttan sonra döndür (bayt, 0 = asla)
settings-audit-worm = WORM modunu etkinleştir (bir kez yaz, çok kez oku)
settings-audit-worm-hint = Her oluşturma veya döndürmeden sonra platformun yalnızca eklemeli bayrağını uygular (Linux chattr +a, macOS chflags uappnd, Windows salt okunur özniteliği). Bir yönetici bile günlüğü kısaltmak için bayrağı açıkça temizlemelidir.
settings-audit-test-write = Yazmayı sına
settings-audit-verify-chain = Zinciri doğrula
settings-audit-verify-file = Başka bir günlüğü doğrula…
settings-audit-status-writing = { $path } konumuna yazılıyor (şimdiye kadar { $bytes }).
settings-audit-status-closed = Günlük açılamadı, bu yüzden hiçbir şey yazılmıyor. Yolunu denetleyin.
toast-audit-test-write-ok = Denetim günlüğü yazma sınaması başarılı oldu
toast-audit-verify-ok = Denetim zinciri sağlam olarak doğrulandı
toast-audit-verify-failed = Denetim zinciri doğrulaması uyuşmazlık bildirdi

# Phase 35 — destination encryption via age (X25519 / passphrase /
# SSH) + on-the-fly zstd compression with a per-extension deny
# heuristic. Surfaced through Settings → Transfer → Encryption +
# Compression; engine short-circuits to the crypt pipeline when
# either stage is active.
settings-crypt-heading = Şifreleme ve sıkıştırma
settings-crypt-status-encrypting = Kaydedildiği gibi: yeni kopyalar { $count } alıcı için şifrelenir ({ $kinds }).
settings-crypt-status-not-encrypting = Kaydedildiği gibi: yeni kopyalar şifrelenmez.
settings-crypt-status-compressing = { $level } düzeyinde sıkıştırılır; zaten sıkıştırılmış { $skipped } dosya türü olduğu gibi kalır.
settings-crypt-status-not-compressing = Sıkıştırılmaz.
settings-crypt-hint = Dosya içeriklerini hedefe ulaşmadan önce dönüştürün. Şifreleme age biçimini kullanır; sıkıştırma zstd kullanır ve uzantıya göre zaten sıkıştırılmış medyayı atlayabilir.
settings-crypt-encryption-mode = Şifreleme
settings-crypt-encryption-off = Kapalı
settings-crypt-encryption-passphrase = Parola (kopyalama başında sorulur)
settings-crypt-encryption-recipients = Dosyadan alıcı anahtarları
settings-crypt-encryption-hint = Parolalar yalnızca kopyalama süresince bellekte tutulur. Alıcı dosyaları satır başına bir age1… veya ssh- ortak anahtarı listeler.
settings-crypt-recipients-file = Alıcılar dosyası yolu
settings-crypt-recipients-file-placeholder = ör. C:\Users\me\recipients.txt
settings-crypt-compression-mode = Sıkıştırma
settings-crypt-compression-off = Kapalı
settings-crypt-compression-always = Her zaman
settings-crypt-compression-smart = Akıllı (zaten sıkıştırılmış medyayı atla)
settings-crypt-compression-hint = Akıllı mod, zstd'den yarar görmeyen jpg, mp4, zip, 7z ve benzeri biçimleri atlar. Her zaman modu her dosyayı seçilen düzeyde sıkıştırır.
settings-crypt-compression-level = zstd düzeyi (1-22)
settings-crypt-compression-level-hint = Düşük sayılar daha hızlıdır; yüksek sayılar daha sıkı sıkıştırır. Düzey 3, zstd'nin CLI varsayılanıyla eşleşir.
compress-footer-savings = 💾 { $original } → { $compressed } (%{ $percent } kazanç)
compress-savings-toast = %{ $percent } sıkıştırıldı ({ $bytes } kazanıldı)
crypt-toast-recipients-loaded = { $count } şifreleme alıcısı yüklendi
crypt-toast-recipients-error = Alıcılar yüklenemedi: { $reason }
crypt-toast-passphrase-required = Şifreleme, kopyalama başlamadan önce bir parola gerektirir
crypt-toast-passphrase-set = Şifreleme parolası yakalandı
crypt-footer-encrypted-badge = 🔒 Şifrelendi (age)
crypt-footer-compressed-badge = 📦 Sıkıştırıldı (zstd)

# Phase 36 — freally CLI surface. Documented exit codes + the
# user-facing strings for plan/apply/verify/config. Help text stays
# in English (engineering accessibility) but error / info / status
# strings are localized so a localized desktop installation surfaces
# CLI errors in the same language as the GUI.
cli-help-tagline = Freally File Manager CLI — CI/CD ardışık düzenleri için bayt düzeyinde tam dosya kopyalama, eşitleme, doğrulama ve denetim.
cli-help-exit-codes = Çıkış kodları: 0 başarı, 1 hata, 2 bekliyor, 3 çakışma, 4 doğrulama-başarısız, 5 ağ, 6 izin, 7 disk-dolu, 8 iptal, 9 yapılandırma.
cli-error-bad-args = copy/move en az bir kaynak ve bir hedef gerektirir
cli-error-unknown-algo = Bilinmeyen doğrulama algoritması: { $algo }
cli-error-missing-spec = plan/apply için --spec gereklidir
cli-error-spec-parse = jobspec { $path } ayrıştırılamadı: { $reason }
cli-error-spec-empty-sources = Jobspec kaynak listesi boş
cli-info-shape-recorded = Bant genişliği şekli "{ $rate }" kaydedildi; uygulama freally-shape aracılığıyla bağlanır
cli-info-stub-deferred = { $command } Aşama 36 takip bağlantısı için hazırlandı
cli-plan-summary = Plan: { $actions } eylem, { $bytes } bayt; { $already_done } zaten yerinde
cli-plan-pending = Plan bekleyen eylemler bildiriyor; yürütmek için `apply` ile yeniden çalıştırın
cli-plan-already-done = Plan yapılacak bir şey olmadığını bildiriyor (etkisiz)
cli-apply-success = Apply hatasız tamamlandı
cli-apply-failed = Apply bir veya daha fazla hatayla tamamlandı
cli-verify-ok = Doğrulama tamam: { $algo } { $digest }
cli-verify-failed = { $path } için doğrulama BAŞARISIZ ({ $algo })
cli-config-set = { $key } = { $value } ayarlandı
cli-config-reset = { $key } varsayılana sıfırlandı
cli-config-unknown-key = Bilinmeyen yapılandırma anahtarı: { $key }
cli-completions-emitted = { $shell } için kabuk tamamlamaları stdout'a yazdırıldı

# Phase 37 — desktop-side mobile companion. Settings → Mobile panel
# strings + the SAS-confirmation modal + push-notification toasts.
# The actual mobile UI lives in the Phase 37 follow-up Tauri Mobile
# target; the phone displays its own localized SAS prompt.
settings-mobile-heading = Mobil yardımcı
settings-mobile-hint = Geçmişe göz atmak, kaydedilmiş profilleri ve Aşama 36 jobspec'lerini başlatmak ve tamamlanma bildirimleri almak için bir iPhone veya Android telefon eşleştirin.
settings-mobile-pair-toggle = Yeni eşleştirmelere izin ver
settings-mobile-pair-active = Eşleştirme sunucusu etkin — QR'yi Freally File Manager mobil uygulamasıyla tarayın
settings-mobile-pair-connecting = A phone is connecting — comparing codes in a moment…
settings-mobile-pair-button = Eşleştirmeyi başlat
settings-mobile-revoke-button = İptal et
settings-mobile-no-pairings = Henüz eşleştirilmiş cihaz yok
settings-mobile-pair-port = Bağlama bağlantı noktası (0 = boş olanı seç)
pair-sas-prompt = Her iki ekran da aynı dört emojiyi göstermeli. Aynılarsa Eşleşiyor'a dokunun.
pair-sas-confirm = Eşleşiyor
pair-sas-reject = Uyuşmuyor — iptal et
pair-toast-success = { $device } ile eşleştirildi
pair-toast-failed = Eşleştirme başarısız: { $reason }
push-toast-sent = { $device } cihazına push gönderildi
push-toast-failed = { $device } cihazına push başarısız: { $reason }

# Phase 38 — aggregate destination dedup + reflink fallback ladder.
# Settings → Transfer → Dedup panel + per-job-row badges (⚡
# Reflinked / 🔗 Hardlinked / 🧩 Chunk-shared / 📋 Copied) +
# pre-pass dedup-scan modal.
settings-dedup-heading = Hedef yinelenenleri ayıklama
settings-dedup-hint = Kaynak ve hedef aynı birimi paylaştığında Freally File Manager, baytları kopyalamak yerine dosyaları dosya sistemi düzeyinde klonlayabilir. Reflink anlık ve güvenlidir; hardlink daha hızlıdır ama her iki ad da durumu paylaşır.
settings-dedup-mode-auto = Otomatik merdiven (reflink → hardlink → yığın → kopya)
settings-dedup-mode-reflink-only = Yalnızca reflink
settings-dedup-mode-hardlink-aggressive = Agresif (yazılabilir dosyalarda bile reflink + hardlink)
settings-dedup-mode-off = Devre dışı (her zaman bayt kopyası)
settings-dedup-hardlink-policy = Hardlink ilkesi
settings-dedup-prescan = Yinelenen içerik için hedef ağacını önceden tara
dedup-badge-reflinked = ⚡ Reflink yapıldı
dedup-badge-hardlinked = 🔗 Hardlink yapıldı
dedup-badge-chunk-shared = 🧩 Yığın paylaşımlı
dedup-badge-copied = 📋 Kopyalandı
phase42-paranoid-verify-label = Paranoyak doğrulama
phase42-paranoid-verify-hint = Hedefin önbelleğe alınmış sayfalarını atar ve yazma önbelleği yalanlarını ve sessiz bozulmayı yakalamak için diskten yeniden okur. Varsayılan doğrulamadan yaklaşık %50 daha yavaştır; varsayılan olarak kapalı.
phase42-sharing-violation-retries-label = Kilitli kaynak dosyalarda yeniden deneme sayısı
phase42-sharing-violation-retries-hint = Başka bir işlem kaynak dosyayı özel kilitle açık tuttuğunda kaç kez yeniden denenecek. Geri çekilme her denemede iki katına çıkar (varsayılan olarak 50 ms / 100 ms / 200 ms). Varsayılan 3, Robocopy /R:3 ile eşleşir.
phase42-cloud-placeholder-warning = { $name } yalnızca bulutta bulunan bir OneDrive dosyasıdır. Kopyalamak bir indirmeyi tetikler — ağ bağlantınız üzerinden { $size } kadar.
phase42-defender-exclusion-hint = En yüksek kopyalama verimi için toplu aktarımlardan önce hedef klasörü Microsoft Defender hariç tutmalarına ekleyin. docs/PERFORMANCE_TUNING.md belgesine bakın.

# Phase 39 — Browser-accessible recovery UI. Settings → Advanced
# exposes these strings; the recovery server itself renders askama
# templates that always read English — these eight keys are the
# Settings prose the user actually reads in their preferred locale.
settings-recovery-heading = Kurtarma web arayüzü
settings-recovery-hint = Bu pencere açılamadığında kopyalama geçmişini görmek için tarayıcınızda bir sayfa. Kendi belirtecini ister.
settings-recovery-running = { $port } bağlantı noktasında çalışıyor.
settings-recovery-stopped = Çalışmıyor.
settings-recovery-rotate-confirm = Yeni bir belirteç oluşturulsun mu? Eskisini içeren bağlantılar ve yer imleri çalışmaz.
settings-recovery-enable = Kurtarma web arayüzünü etkinleştir
settings-recovery-bind-address = Bağlama adresi
settings-recovery-port = Bağlantı noktası (0 = boş olanı seç)
settings-recovery-show-url = URL ve belirteci göster
settings-recovery-rotate-token = Belirteci döndür
settings-recovery-allow-non-loopback = Geri döngü dışı bağlamaya izin ver
settings-recovery-non-loopback-warning = UYARI: geri döngü dışı bağlamayı etkinleştirmek kurtarma arayüzünü yerel ağınıza açar. Belirteci öğrenen herkes kopyalama geçmişinize göz atabilir. LAN güvenilir değilse önüne TLS veya ters proxy koyun.

# Phase 40 — SMB compression negotiation + cloud-VM offload helper.
# 6 SMB keys (header badge + Settings prose) + 6 cloud-offload keys
# (Remotes tab wizard for cross-cloud copy templates).
smb-compress-badge = 🗜 SMB sıkıştırma: { $algo }
smb-compress-badge-tooltip = Bu hedefe giden ağ trafiği aktarım sırasında sıkıştırılıyor (SMB 3.1.1).
smb-compress-toast-saved = Ağ üzerinden { $bytes } kazanıldı
smb-compress-algo-unknown = bilinmeyen algoritma
settings-smb-compress-heading = SMB ağ sıkıştırması
settings-smb-compress-hint = UNC hedeflerinde SMB 3.1.1 trafik sıkıştırmasını otomatik olarak müzakere et. Yavaş bağlantılarda bedava kazanç; yerel hedeflerde yoksayılır.
cloud-offload-heading = Bulut VM boşaltma yardımcısı
cloud-offload-hint = Doğrudan iki bulut arasında kopyalarken, kopyalamayı bulutta küçük bir geçici VM'den çalıştıran bir dağıtım şablonu oluştur — baytlar dizüstü bilgisayarınızın ağına hiç dokunmaz.
cloud-offload-render-button = Şablonu oluştur
cloud-offload-copy-clipboard = Panoya kopyala
cloud-offload-template-format = Şablon biçimi
cloud-offload-self-destruct-warning = VM, { $minutes } dakika sonra otomatik kapanır — dağıtmadan önce IAM rolünü ve bölgeyi doğrulayın.

# Phase 41 — animated before/after tree-diff preview. The `Preview
# changes` modal renders the rolled-up plan before the engine starts
# work; 14 keys cover the title, the summary header / counts, the
# row-reason labels, and the two action buttons.
preview-modal-title = Değişiklikleri önizle
preview-summary-header = Ne olacak
preview-category-additions = { $count } ekleme
preview-category-replacements = { $count } değiştirme
preview-category-skips = { $count } atlandı
preview-category-conflicts = { $count } çakışma
preview-category-unchanged = { $count } değişmedi
preview-bytes-to-transfer = aktarılacak { $bytes }
preview-reason-source-newer = Kaynak daha yeni
preview-reason-dest-newer = Hedef daha yeni — atlanacak
preview-reason-content-different = İçerik farklı
preview-reason-identical = Kaynakla aynı
preview-button-run = Planı çalıştır
preview-button-reduce = Planımı küçült…

# Phase 42 — perceptual-hash visual-similarity dedup. Eight keys cover
# the pre-copy "looks visually identical" warning + the Settings panel.
perceptual-warn-title = Görsel olarak aynı görünüyor
perceptual-warn-body = Hedefteki { $name }, kaynak resimle eşleşiyor gibi görünüyor. Yine de kopyalamaya devam edilsin mi?
perceptual-warn-keep-both = İkisini de tut
perceptual-warn-skip = Bu dosyayı atla
perceptual-warn-overwrite = Yine de üzerine yaz
perceptual-settings-heading = Görsel benzerlik yinelenenleri ayıklama
perceptual-settings-hint = Hedefteki görsel olarak aynı görüntüleri, üzerlerine yazılmadan önce algıla. Karma, bayt düzeyinde değil algısaldır (aynı resmi farklı bir biçimde yeniden kaydedilmiş olarak tanır).
perceptual-settings-threshold-label = Uyarı eşiği (düşük = daha sıkı eşleşme)

# Phase 42 Part B — per-file rolling versions (Time Machine for any
# destination). 8 keys cover the version-list panel + retention picker.
version-list-heading = Önceki sürümler
version-list-empty = Bu dosyanın önceki sürümü yok
version-list-restore = Bu sürümü geri yükle
version-retention-heading = Üzerine yazınca önceki sürümleri tut
version-retention-none = Her sürümü sonsuza dek tut
version-retention-last-n = Son { $n } sürümü tut
version-retention-older-than-days = { $days } günden eski sürümleri at
version-retention-gfs = Saatlik { $h } · günlük { $d } · haftalık { $w } · aylık { $m }

# Phase 43 — forensic chain-of-custody manifests + BLAKE3 verified
# streaming. 14 keys cover the Settings → Provenance panel
# (heading, hint, toggles, TSA URL, signing-key management) plus
# the post-job manifest notification + the verify command's two
# headline result lines.
provenance-settings-heading = Adli vesayet zinciri
provenance-settings-hint = Her kopyalama işini BLAKE3 + ed25519 bildirimiyle imzalayın. İncelemeciler hedef ağacı sonra yeniden karmalayıp kopyalamadan bu yana hiçbir baytın değişmediğini kanıtlayabilir.
provenance-settings-enable-default = Her yeni işi varsayılan olarak imzala
provenance-settings-show-after-job = Tamamlanan her işin ardından bildirimi göster
provenance-settings-tsa-url-label = Varsayılan RFC 3161 zaman damgası yetkilisi URL'si
provenance-settings-tsa-url-hint = İsteğe bağlı. Ayarlandığında bildirimler, baytların bu zaman noktasında var olduğunu kanıtlayan ücretsiz bir TSA zaman damgası taşır. Atlamak için boş bırakın.
provenance-settings-keys-heading = İmzalama anahtarları
provenance-settings-keys-generate = Yeni anahtar oluştur
provenance-settings-keys-import = Anahtar içe aktar…
provenance-settings-keys-export = Ortak anahtarı dışa aktar…
provenance-job-completed-title = Köken bildirimi kaydedildi
provenance-job-completed-body = { $count } dosya imzalandı → { $path }
provenance-verify-clean = Bildirim { $count } dosya için geçerli; imza { $sig }; merkle kökü tamam.
provenance-verify-tampered = Bildirim GEÇERSİZ — { $tampered } kurcalanmış, { $missing } eksik.
# Roadmap 17.5t — the forensic tab, wired: its key, its manifests.
# MT
provenance-job-completed-unsigned-body = { $count } dosya kaydedildi, imzasız → { $path }
provenance-stamp-failed = Manifest zaman damgası olmadan yazıldı: { $reason }
provenance-settings-keys-none = Henüz imza anahtarı yok: manifestler imzasız yazılır.
provenance-settings-keys-locked = Bu sürücünün imzalama anahtarı kimlik bilgisi dosyasında saklanıyor: manifestleri imzalamak için Bulut bölmesinde kilidini açın.
provenance-settings-keys-replace-confirm = İmza anahtarı değiştirilsin mi? Eski anahtarla imzalanan manifestler yalnızca onun açık anahtarıyla doğrulanabilir.
provenance-settings-keys-made = Yeni bir imza anahtarı oluşturuldu.
provenance-settings-keys-imported = İmza anahtarı içe aktarıldı.
provenance-settings-keys-exported = Açık anahtar kaydedildi.

# Phase 44 — SSD-aware whole-drive sanitize (NVMe Sanitize / OPAL
# Crypto Erase) + the per-file shred refusal on copy-on-write
# filesystems. 16 keys cover the new "Drive sanitize" Settings
# subsection and the localized error messages.
sanitize-heading = Tüm sürücüyü güvenli temizleme
sanitize-hint = NVMe Sanitize, OPAL Crypto Erase ve ATA Secure Erase, bir flash sürücüyü milisaniyeler içinde donanım yazılımı katmanında siler. Dosya başına üzerine yazma flash'ta anlamsızdır — çok geçişli parçalama yalnızca NAND'ı yıpratır. Gerçek temizleme için bunu kullanın.
sanitize-pick-device = Temizlenecek sürücüyü seçin
sanitize-mode-label = Temizleme yöntemi
sanitize-mode-nvme-format = NVMe Format (güvenli silmeli)
sanitize-mode-nvme-sanitize-block = NVMe Sanitize — Blok Silme (yavaş, her hücre)
sanitize-mode-nvme-sanitize-crypto = NVMe Sanitize — Crypto Erase (anlık)
sanitize-mode-ata-secure-erase = ATA Secure Erase (eski SATA SSD'leri)
sanitize-mode-opal-crypto-erase = TCG OPAL Crypto Erase (Kendinden Şifrelemeli Sürücüler)
sanitize-mode-apfs-crypto-erase = APFS Crypto Erase (FileVault anahtarını döndür, yalnızca macOS)
sanitize-confirm-1 = Bu, { $device } üzerindeki HER baytı yok eder. Geri alınamaz.
sanitize-confirm-2 = { $device } üzerindeki tüm bölümlerin, tüm dosyaların ve tüm anlık görüntülerin kalıcı olarak okunamaz hâle geleceğini anlıyorum.
sanitize-confirm-3 = Devam etmek için sürücünün model adını yazın: { $model }
sanitize-running = { $device } temizleniyor ({ $mode }) — bu, milisaniyelerden (crypto erase) onlarca dakikaya (blok silme) kadar sürebilir. Gücü kapatmayın.
sanitize-completed = Temizleme tamamlandı — { $device } artık boş.
ssd-honest-shred-meaningless = Bir kopyala-yaz dosya sisteminde (Btrfs / ZFS / APFS) dosya başına parçalama, alttaki bloklara ulaşamaz. Bunun yerine tüm sürücüyü güvenli temizleyin ve tam disk şifreleme anahtarını döndürün.
ssd-honest-advisory = Bu dosya flash üzerinde bulunuyor. Dosya başına üzerine yazma NAND yıpranmasına yol açar ve özgün hücrelerin kurtarılamaz olduğunu GARANTİ ETMEZ. Hassas veriler için tüm sürücüyü güvenli temizleyin.

# Phase 44.1f post-review — placeholder toast for SanitizeTab
# buttons whose Tauri IPC has not yet landed.
sanitize-action-staged = Aşama 44.1 — bu eylem için IPC bağlantısı bir takip işlemesinde gelir.

# Phase 45.3 — named-queue tab strip (Subfeature A). Tabs surface
# once the QueueRegistry holds at least one queue; the synthesised
# default tab keeps legacy single-queue jobs reachable.
queue-tab-default = Varsayılan
queue-tab-empty-state = İş kuyrukları
queue-badge-tooltip = Bu kuyruktaki bekleyen ve çalışan işler

# Phase 45.4 — drag-progress-merge (Subfeature B). Drag a queue tab
# onto another to merge their job lists. The default tab is neither
# draggable nor a drop target; only registry queues participate.
queue-drag-hint = Birleştirmek için başka bir kuyruğun üzerine sürükleyin
queue-merge-confirm = Birleştirmek için bırakın
queue-merge-toast = Kuyruklar birleştirildi

# Phase 45.5 — F2-queue UX (Subfeature C). F2 toggles
# `auto_enqueue_next` so every fresh enqueue piles into the running
# queue rather than spawning a parallel one. Status pill renders in
# the Footer; pulsing dot renders on the running tab.
queue-f2-active-hint = F2 modu: her yeni kuyruğa alma bu kuyruğa düşer
queue-f2-toggled-on = F2 kuyruk modu AÇIK — yeni kuyruğa almalar çalışan kuyruğa katılır
queue-f2-toggled-off = F2 kuyruk modu KAPALI — yeni kuyruğa almalar paralel kuyruklar oluşturur
queue-f2-status-bar = F2 kuyruk modu: AÇIK

# Phase 45.6 — tray destination targets (Subfeature D). Pinned
# destinations appear in the OS tray menu; clicking one arms it as
# the active drop target so the next file drop bypasses the
# DropStagingDialog. Settings → General hosts the list editor.
tray-target-section-title = Tepsi hedefleri
tray-target-section-hint = Sabitlenmiş hedefler tepsi menüsünde görünür. Bir sonraki bırakma hedefi olarak hazırlamak için birine tıklayın.
tray-target-empty = Henüz sabitlenmiş tepsi hedefi yok.
tray-target-remove = Kaldır
tray-target-add-label = Etiket
tray-target-add-path = Yol veya arka uç URI'si
tray-target-add = Ekle
tray-target-armed-toast = Bir sonraki dosyanızı { $label } hedefine göndermek için bırakın
tray-target-active-pill = → { $label }

# Phase 45.7 follow-up — pinned-destination validation errors. The
# `queue_pin_destination` IPC returns these Fluent keys verbatim
# when input fails the IPC-boundary checks; the toast layer renders
# them via `t(...)` (Toast.svelte detects kebab-case-lowercase and
# routes through the locale table). Phase 17e's `err-path-escape` /
# `err-destination-empty` cover the path-traversal + empty cases for
# a routed job (`start_copy`); the keys below are pin-specific.
err-pinned-destination-label-empty = Tepsi hedefi etiketi boş olamaz.
err-pinned-destination-path-empty = Tepsi hedefi yolu boş olamaz.
err-pinned-destination-label-too-long = Tepsi hedefi etiketi çok uzun (en fazla 64 karakter).
err-pinned-destination-path-too-long = Tepsi hedefi yolu çok uzun (en fazla 1024 karakter).
err-pinned-destination-label-invalid = Tepsi hedefi etiketi izin verilmeyen karakterler içeriyor (satır sonu, satır başı veya NUL).
err-pinned-destination-path-invalid = Tepsi hedefi yolu izin verilmeyen karakterler içeriyor (satır sonu, satır başı veya NUL).
err-pinned-destination-too-many = 50 tepsi hedefi sınırına ulaştınız. Başka bir tane eklemek için birini kaldırın.

# Phase 46.6 — Settings → Plugins tab. The IPC layer in
# `apps/freally-ui/src-tauri/src/plugin_commands.rs` enumerates the
# per-user plugin store under `<config_dir>/plugins/`; the
# `PluginsTab.svelte` component renders these strings against the
# returned manifest + grant state.
settings-tab-plugins = Eklentiler
plugin-heading = Eklentiler
plugin-hint = Yalıtılmış WASM eklentileri Freally File Manager'i özel kancalarla genişletir. Her eklenti çağrı başına CPU ve bellek sınırları altında çalışır ve yalnızca verdiğiniz ana bilgisayar yeteneklerini görür.
plugin-list-empty = Henüz yüklü eklenti yok.
plugin-enabled = Etkin
plugin-disabled = Devre dışı
plugin-hooks = Kancalar
plugin-capabilities = Yetenekler
plugin-no-capabilities = (yok)
plugin-directory = Konum
plugin-install-from-file = Dosyadan yükle…
plugin-install-from-url = URL'den yükle…
plugin-url-wasm = WASM URL'si
plugin-url-manifest = Bildirim URL'si
plugin-url-hash = BLAKE3 karması
plugin-url-preview = Önizleme
plugin-url-confirm = Yüklemeyi onayla

# Phase 31b — power-policy settings (Power tab).
settings-tab-power = Güç
settings-power-hint = Kopyalamayı güç durumuna göre kısıtla veya duraklat: pil, sayaçlı/hücresel ağ, sunum/tam ekran veya CPU termal kısıtlaması.
settings-power-enabled = Güce duyarlı kısıtlamayı etkinleştir
settings-power-battery = Pildeyken
settings-power-metered = Sayaçlı ağda
settings-power-cellular = Hücresel ağda
settings-power-presentation = Sunum sırasında
settings-power-fullscreen = Tam ekranda
settings-power-thermal = Termal kısıtlamada
settings-power-continue = Devam et
settings-power-pause = Duraklat
err-server-not-implemented = Sunucu modu henüz kullanılamıyor.
err-webhook-not-implemented = Webhook teslimi henüz kullanılamıyor.

# Phase 47 — "why is this slow?" diagnostics (bottleneck badge + tooltip).
bottleneck-source-io = Kaynak I/O
bottleneck-dest-io = Hedef I/O
bottleneck-network = Ağ
bottleneck-antivirus = Antivirüs
bottleneck-cpu = CPU
bottleneck-thermal = Termal
bottleneck-unknown = Bilinmiyor
diag-aria = Darboğaz: { $cause }
diag-tooltip = { $cause } ile sınırlı · { $rate }
diag-spark-aria = Son bir dakikadaki aktarım hızı
diag-keeping-up = Yetişiyor
diag-label = Tanılama

# Phase 48 — server mode + observability (Settings → Server).
settings-tab-server = Sunucu
server-hint = Freally File Manager'i arayüzsüz bir dosya sunucusu olarak çalıştırın. Sunulacak protokolleri seçin, adresi ve sunulacak klasörü ayarlayın ve isteğe bağlı olarak kimlik doğrulaması isteyin.
server-protocols = Protokoller
server-bind-addr = Bağlama adresi
server-root = Sunulan klasör
server-readonly = Salt okunur (yüklemeleri ve silmeleri reddet)
server-auth-mode = Kimlik doğrulama
server-auth-none = Yok
server-auth-bearer = Bearer belirteci
server-auth-basic = Temel (kullanıcı adı + parola)
server-auth-token = Belirteç
server-auth-user = Kullanıcı adı
server-auth-password = Parola
otel-endpoint = OpenTelemetry uç noktası
webhook-section = Web kancaları
webhook-url = Web kancası URL'si
webhook-add = Web kancası ekle
webhook-remove = Kaldır
webhook-empty = Yapılandırılmış web kancası yok.
webhook-pushover-token = Pushover belirteci
webhook-pushover-user = Pushover kullanıcısı
server-start = Sunucuyu başlat
server-stop = Sunucuyu durdur
server-status-running = { $addr } üzerinde çalışıyor
server-status-stopped = Durduruldu
server-metrics-url = Metrikler
err-server-no-protocols = Sunucuyu başlatmadan önce en az bir protokol seçin.
err-server-bind = Sunucu adresi bağlanamadı. Zaten kullanımda olabilir.

# Kitaplık çekmecesi (Phase 49) — birleşik içerik adresli depo görünümü.
footer-library = Kitaplık
library-title = Kitaplık
library-loading = Depo yükleniyor…
library-unavailable = Depo kullanılamıyor
library-tab-live = Canlı
library-tab-snapshots = Anlık görüntüler
library-hero-savings = { $effective } etkin veri sunuluyor · { $pct } tasarruf
library-hero-empty = { $chunks } yığın depolandı — henüz anlık görüntü yok
library-stat-stored = Diskte saklanan
library-stat-effective = Etkin veri
library-stat-snapshots = Anlık görüntüler
library-stat-chunks = Benzersiz yığınlar
library-snapshot-empty = Henüz anlık görüntü yok
library-snapshot-files = { $n } dosya
repo-kind-copy = Kopya
repo-kind-sync = Eşitleme
repo-kind-version = Sürüm
repo-kind-backup = Yedek
# Phase 49o — snapshot diff / compare.
library-tab-compare = Karşılaştır
repo-change-added = Eklendi
repo-change-removed = Kaldırıldı
repo-change-modified = Değiştirildi
repo-change-unchanged = Değişiklik yok
repo-diff-summary = { $added } eklendi · { $removed } kaldırıldı · { $modified } değiştirildi
repo-diff-bytes-added = { $bytes } yeni
repo-diff-pick-two = Karşılaştırmak için iki anlık görüntü seçin
# Phase 49r — statistics / reports.
library-tab-reports = Raporlar
report-growth-title = Depolama büyümesi
report-by-kind-title = Türe göre
report-top-files-title = Öne çıkan dosyalar
report-dedup-ratio = %{ $pct } tekilleştirildi
report-export = Raporu dışa aktar
report-exported = Rapor { $path } konumuna kaydedildi
report-file-versions = { $n } sürüm
# Phase 49p — pinning / prune.
repo-pin = Sabitle
repo-unpin = Sabitlemeyi kaldır
repo-pinned-badge = Sabitlendi
repo-prune-title = Buda
repo-prune-keep-last = En yenileri tut
repo-prune-removed = { $n } anlık görüntü budandı
repo-prune-none = Budanacak bir şey yok

# Phase 49c — yedekleme kaynakları.
library-tab-sources = Kaynaklar
backup-add-source = Kaynak ekle…
backup-source-path-ph = Yedeklenecek klasör…
backup-exclude-ph = Hariç tutma kalıpları (virgülle ayrılmış)
backup-now = Şimdi yedekle
backup-remove = Kaldır
backup-edit-name = Kaynak adı
backup-edit-excludes = Hariç tut (virgülle ayrılmış desenler)
backup-empty = Henüz yedekleme kaynağı yok
backup-never-run = Hiç yedeklenmedi
backup-last-run = Son yedekleme { $when }
backup-running = Yedekleniyor… { $files } dosya
backup-toast-started = { $label } yedekleniyor…
backup-toast-completed = { $label } yedeklendi: { $files } dosya
backup-toast-failed = { $label } yedeklemesi başarısız: { $reason }
# Phase 49e — per-source retention + prune.
backup-retention = Saklama
backup-retention-keep-all = Tümünü tut
backup-retention-last = Son { $n } tanesini tut
backup-retention-days = { $days } günden eski
backup-retention-gfs = GFS döngüsü
backup-prune-now = Şimdi buda
backup-prune-none = Budanacak bir şey yok
backup-prune-confirm = Saklama kuralına göre bu kaynağın { $count } anlık görüntüsü budansın mı? Alan, Alanı geri kazan ile boşalır.
backup-prune-result = { $removed } anlık görüntü kaldırıldı · { $bytes } geri kazanıldı
# Phase 49f — per-source scheduling.
backup-schedule = Zamanlama
backup-schedule-manual = Manuel
backup-schedule-hourly = Saatlik
backup-schedule-daily = Günlük
backup-schedule-weekly = Haftalık
backup-next-run = Sonraki çalıştırma { $when }
backup-not-scheduled = Zamanlanmadı
# Phase 49g — source filters.
backup-include-ph = Dahil etme glob'ları (virgülle ayrılmış)
backup-skip-hidden = Gizlileri atla
# Phase 49q — notifications.
notify-title = Bildirimler
notify-on-success = Başarılı olduğunda
notify-on-failure = Başarısız olduğunda
notify-test = Test gönder
notify-test-sent = { $n } hedefe test gönderildi

# Phase 49d — geri yükleme tarayıcısı.
restore-browse = Geri yükle…
restore-title = Anlık görüntüden geri yükle
restore-select-all = Tümünü seç
restore-dest = Şuraya geri yükle
restore-confirm = { $n } dosyayı geri yükle
restore-empty = Bu anlık görüntüde dosya yok
restore-conflict-body = Seçilen { $count } dosya hedefte zaten var.
restore-conflict-overwrite = Üzerine yaz
restore-conflict-skip = Var olanları atla
restore-conflict-keep-both = İkisini de tut
restore-toast-done = { $restored } geri yüklendi, { $skipped } atlandı
restore-toast-failed = Geri yükleme başarısız: { $reason }
snapshot-forget = Unut

# Phase 49p — inline snapshot metadata editing
# MT
snapshot-field-label = Ad
snapshot-field-description = Açıklama
snapshot-field-tags = Etiketler (virgülle ayrılmış)

snapshot-forget-toast = Anlık görüntü unutuldu — boşaltmak için Alanı geri kazan'ı çalıştırın
library-reclaim = Alanı geri kazan
# Phase 49i — full compaction.
library-compact = Tam birleştirme
library-compact-started = Birleştirme başlatıldı — Görevler'i izleyin
# Phase 49h — compression.
library-stat-compression = Sıkıştırmayla kazanılan
storage-compression = Sıkıştırma
storage-compression-off = Kapalı
storage-compression-auto = Otomatik (sıkıştırılamayanları atla)
storage-compression-always = Her zaman
storage-compression-restart = Sonraki başlatmada uygulanır
# Phase 49j — tasks & progress center.
footer-tasks = Görevler
tasks-title = Görevler
tasks-empty = Henüz görev yok
tasks-running = Çalışıyor
tasks-recent = Son
tasks-cancel = İptal
task-state-running = Çalışıyor
task-state-completed = Tamamlandı
task-state-failed = Başarısız
task-state-cancelled = İptal edildi
# Phase 49k — repository setup/connect wizard.
repo-wizard-title = Depoya bağlan
repo-wizard-create-tab = Yeni oluştur
repo-wizard-connect-tab = Mevcuda bağlan
repo-field-name = Ad
repo-field-path = Konum
repo-field-password = Parola (isteğe bağlı)
repo-action-create = Oluştur
repo-action-connect = Bağlan
repo-action-browse = Gözat…
repo-switcher-label = Depo
repo-action-forget = Unut
repo-action-change-pass = Parolayı değiştir…

# Phase 50i — repository access key slots
# MT
repo-keys-title = Erişim anahtarları
repo-keys-empty = Bu depoda parola kilidi yok.
repo-key-label = Etiket
repo-key-password = Yeni parola
repo-key-auth = Mevcut parola
repo-action-add-key = Anahtar ekle
repo-action-remove-key = İptal et
repo-action-recovery = Kurtarma anahtarı oluştur

# Phase 50h — repository replication (3-2-1)
# MT
repo-action-replicate = Şuraya çoğalt…

# Phase 50g — per-repository pack storage backend
# MT
repo-remote-label = Paket deposu
repo-remote-local = Yerel disk
repo-remote-restart = Değişiklikler bir sonraki açılışta geçerli olur.
repo-remote-unknown = Bu uzak depo yapılandırılmamış.
repo-remote-not-empty = Bu depo zaten veri içeriyor. Paket depolama yalnızca boşken seçilebilir — bunun yerine yeni bir depoya çoğaltın.

repo-replicate-done = Çoğaltıldı: { $copied } anlık görüntü kopyalandı, { $skipped } zaten mevcut
repo-replicate-same-path = Hedef, kaynakla aynı depo.
repo-replicate-password = Hedefin parolası (varsa)

repo-recovery-once = Şimdi kaydedin — yalnızca bir kez gösterilir:

repo-password-old = Mevcut parola
repo-password-new = Yeni parola
repo-error-exists = Bu konumda zaten bir depo var
repo-error-not-found = Bu konumda depo bulunamadı
repo-error-bad-pass = Yanlış parola
repo-note-no-encryption = Parola yalnızca erişimi denetler; durağan veri şifrelemesi sonraki bir sürümde gelecek
repo-confirm-forget = "{ $name }" listeden kaldırılsın mı? Verileriniz diskte kalır.
repo-toast-created = "{ $name }" deposu oluşturuldu
repo-toast-connected = "{ $name }" deposuna bağlanıldı
repo-toast-pass-changed = Parola güncellendi
# Phase 49l — Sources dashboard.
library-tab-overview = Genel bakış
library-source-empty = Henüz kaynak yok
library-source-unknown = (belirtilmemiş kaynak)
library-source-snapshots = { $n } anlık görüntü
library-source-latest = En son { $when }
# Phase 49n — verify & repair.
repo-action-verify = Doğrula
repo-action-verify-deep = Doğrula (tüm verileri oku)
repo-action-repair = Onar…
repo-verify-clean = { $files } dosya / { $chunks } yığın doğrulandı — hasar yok
repo-verify-damaged = { $missing } eksik, { $corrupt } bozuk yığın
repo-repair-confirm = Artık geri yüklenemeyen { $n } anlık görüntü kaldırılsın mı?
repo-repair-removed = { $n } hasarlı anlık görüntü kaldırıldı
repo-repair-none = Onarılacak bir şey yok — depo temiz
repo-gc-done = { $bytes } geri kazanıldı ({ $chunks } yığın)
restore-toast-partial = { $restored } geri yüklendi, { $skipped } atlandı, { $failed } başarısız

# More Freally apps (embedded Central panel) — host chrome
# First-run EULA acceptance gate.
eula-title = Son Kullanıcı Lisans Sözleşmesi
eula-version = Sürüm { $version }
eula-intro = Lütfen aşağıdaki sözleşmeyi inceleyin. Freally File Manager'ı kullanmadan önce kabul etmeniz gerekir.
eula-scroll-hint = "Kabul Ediyorum" seçeneğini etkinleştirmek için sona kadar kaydırın.
eula-thanks = Okuduğunuz için teşekkürler.
eula-agree = Kabul Ediyorum
eula-decline = Reddet ve Çık
eula-error = Kabul kaydedilemedi: { $error }

# FFM-M01 — Explorer copy-verb takeover.
settings-intercept-copy-unsupported = Kopya araya girme yalnızca Windows'ta kullanılabilir.
settings-intercept-copy-needs-menu = Önce bağlam menüsü tümleşmesini etkinleştirin — araya girmenin devralabilmesi için kopyalama işleyicisinin kayıtlı olması gerekir.
settings-revert-copy-handler = Windows kopyalama işleyicisine geri dön
toast-copy-handler-reverted = Windows kopyalama işleyicisine geri dönüldü
settings-context-menu-hint = Freally'nin sağ tık menüsünü ve kopyalama işleyicisini işletim sisteminde kaydeder veya kaldırır (kullanıcı başına, yönetici gerekmez).
paste-chooser-title = Kopyala ve Yapıştır
first-run-copy-later = Freally bunları yakalayabilmek için Windows ile başlar. Bunu daha sonra Ayarlar → Shell’den değiştirebilirsiniz.
first-run-copy-ask-hint = Her yapıştırmada Windows Gezgini veya Freally File Manager’ı seç
first-run-copy-ask = Her seferinde sor
first-run-copy-freally-hint = Varsayılan kopyalama işleyicisi yap: her yapıştırma ve sürükleme Freally ile kopyalanır
first-run-copy-freally = Freally File Manager
first-run-copy-lead = Windows Gezgini’nde dosya yapıştırdığınızda veya sürüklediğinizde:
first-run-copy-title = Gezgin’de dosyaları kim kopyalasın?
paste-chooser-moving = { $count } öğe şuraya taşınıyor:
paste-chooser-copying = { $count } öğe şuraya kopyalanıyor:
paste-chooser-close = Kapat
paste-chooser-files = { $count } dosya — bir hedef seçin
paste-chooser-system-copy = Windows Gezgini
paste-chooser-system-move = Windows Gezgini
paste-chooser-system-hint = Windows’un kendi kopyası
paste-chooser-freally-copy = Freally File Manager
paste-chooser-freally-move = Freally File Manager
paste-chooser-freally-hint = Doğrulanmış bayt düzeyinde aktarım
settings-paste-engine = Kopyalama işleyicisi (Gezgin’de yapıştırma ve sürükleme)
settings-paste-engine-ask = Her seferinde sor
settings-paste-engine-freally = Freally File Manager (varsayılan kopyalama işleyicisi)
settings-paste-engine-windows = Windows Gezgini
settings-paste-engine-hint = Windows Gezgini’nde yapıştırdıklarınızı veya sürüklediklerinizi kimin kopyalayacağı.
toast-system-paste-done = { $items } öğe yapıştırıldı

# FFM-M02 — transactional undo.
undo-title-copy = Kopyalamayı geri al — kopyalanan dosyalar kaldırılsın mı?
undo-title-move = Taşımayı geri al — dosyalar geri taşınsın mı?
undo-summary = { $total } öğeden { $ready } tanesi geri alınabilir; kalanı değişti, kayboldu veya çakışıyor.
undo-action-trash = Çöp kutusuna
undo-action-move-back = Geri taşı
undo-status-ready = Hazır
undo-status-skip-missing = Eksik — atlandı
undo-status-skip-changed = Değişti — atlandı
undo-status-conflict = Özgün yol dolu
undo-cancel = İptal
undo-confirm = { $count } öğeyi geri al
toast-undo-done = Geri alma bitti: { $done } tamamlandı, { $skipped } atlandı, { $failed } başarısız
toast-undo-nothing = Geri alınacak bir şey yok
history-undo = Geri al
history-undo-hint = Bu işi tersine çevirir: kopyalanan dosyalar çöp kutusuna gider, taşınanlar özgün konumuna döner

# FFM-M03 — trash-aware delete.
menu-trash-source = Kaynağı çöp kutusuna sil
trash-confirm = Çöp kutusuna gönderilsin mi?
{ $path }
toast-trash-done = Çöp kutusuna taşındı: { $trashed } öğe, { $failed } başarısız
settings-safety-confirm-trash = Çöp kutusuna silmeden önce onayla
settings-safety-move-to-trash = Taşınan kaynak dosyaları çöp kutusuna gönder
settings-safety-move-to-trash-hint = Taşıma sırasında kaynağı silmek yerine çöp kutusuna gönder — geri alınabilir bir taşıma.

# FFM-M04/M05 — eject + keep-awake.
menu-eject-destination = Hedef birimi çıkar
toast-eject-done = Birim çıkarıldı — güvenle kaldırılabilir
toast-eject-failed = Çıkarılamadı: { $error }
settings-power-keep-awake = İşler çalışırken bilgisayarı uyanık tut
settings-power-keep-awake-hint = Bir iş kopyaladığı sürece sistem uyanık kilidini tutar (uyku yok, ekran koruyucu yok).

# FFM-M06 — content-aware collision policies.
collision-policy-skip-identical-else-overwrite = Yalnızca içerik farklıysa üzerine yaz
collision-policy-skip-identical-else-prompt = Aynıysa atla, değilse sor

# FFM-M07 — failed-file ledger + retry.
history-retry-failed = Başarısızları yeniden dene
history-retry-failed-hint = Yalnızca bu işte başarısız olan dosyaları yeniden kopyala
history-export-failed = Başarısızları dışa aktar
history-export-failed-hint = Başarısız dosya listesini CSV / TXT / JSON olarak kaydet
toast-retry-failed-none = Yeniden denenecek başarısız dosya yok
toast-retry-failed-queued = { $count } başarısız dosya yeniden kuyruğa alındı
toast-failed-exported = Başarısız listesi dışa aktarıldı

# FFM-M08 — checksum sidecars.
menu-create-checksums = Sağlama toplamları oluştur (SHA-256)
toast-checksums-created = { $files } dosya için sağlama toplamları yazıldı
sidecar-verify-clean-title = Tüm dosyalar doğrulandı
sidecar-verify-bad-title = Sağlama toplamı doğrulaması başarısız
sidecar-verify-summary = { $ok } tamam, { $failed } başarısız, { $missing } eksik
sidecar-verify-failed = Uyuşmuyor
sidecar-verify-missing = Eksik
sidecar-verify-close = Kapat

# FFM-M09 — hash inspector + clipboard compare.
footer-hash = Özet
hash-inspector-title = Özet denetleyicisi
hash-inspector-algo-label = Algoritma
hash-inspector-add-files = Dosya ekle…
hash-inspector-add-folders = Klasör ekle…
hash-inspector-run = Özet al
hash-inspector-hashing = Hesaplanıyor…
hash-inspector-clear = Temizle
hash-inspector-close = Kapat
hash-inspector-empty = Dosya veya klasör seçin, ardından özetlerini alın.
hash-inspector-compare-label = Bir özetle karşılaştır
hash-inspector-compare-placeholder = Bir özet, sağlama toplamı satırı veya SFV satırı yapıştırın
hash-inspector-compare-invalid = Bu bir özete benzemiyor.
hash-inspector-pair-identical = İki dosya aynı
hash-inspector-pair-different = İki dosya farklı
hash-inspector-truncated = İlk { $rows } dosya gösteriliyor; seçimin geri kalanı atlandı.

# FFM-M10 — copy-verification certificate export.
history-export-certificate = Sertifika
history-export-certificate-hint = Bu işi yazdırılabilir HTML / CSV / JSON doğrulama sertifikası olarak dışa aktar
certificate-sign-prompt = Sertifika bir ed25519 özel anahtarıyla imzalansın mı? İptal edilirse imzasız dışa aktarılır.
certificate-key-picker-title = ed25519 imzalama anahtarını seçin (PKCS#8 PEM)
toast-certificate-exported = Sertifika dışa aktarıldı ({ $files } dosya)
toast-certificate-exported-signed = İmzalı sertifika dışa aktarıldı ({ $files } dosya)

# FFM-M11 — verify-only re-audit.
footer-reaudit = Yeniden doğrula
history-reverify = Yeniden doğrula
history-reverify-hint = Bu işin kaynağını ve hedefini yeniden özetler ve sapmaları bildirir (hiçbir şey yazmaz)
reaudit-title = Yalnızca doğrulama denetimi
reaudit-hint = Bir kaynak/hedef çiftini yeniden özetler ve sapmaları bildirir — hiçbir şey yazmaz
reaudit-pick-source = Yeniden doğrulanacak kaynak klasörü seçin
reaudit-pick-destination = Karşılaştırılacak hedef klasörü seçin
reaudit-clean-title = Sapma yok — ağaçlar eşleşiyor
reaudit-drift-title = Sapma bulundu
reaudit-summary = { $ok } eşleşti, { $differs } farklı, { $missing } eksik, { $extra } fazla, { $errors } okunamadı ({ $algo })
reaudit-status-differs = Farklı
reaudit-status-missing = Hedefte yok
reaudit-status-extra = Yalnızca hedefte
reaudit-status-error = Okunamıyor
reaudit-close = Kapat

# FFM-M12 — cross-filesystem filename doctor.
doctor-title = Dosya adı doktoru
doctor-summary = { $scanned } addan { $flagged } tanesini { $target } hedefi kabul etmiyor
doctor-issue-reserved-name = Ayrılmış aygıt adı
doctor-issue-illegal-char = Geçersiz karakter
doctor-issue-trailing-dot-space = Sonda nokta veya boşluk
doctor-issue-component-too-long = Ad çok uzun
doctor-issue-path-too-long = Yol çok uzun
doctor-issue-case-collision = Büyük/küçük harf çakışması
doctor-no-rename = Güvenli yeniden adlandırma yok
doctor-apply = { $count } dosyayı yeniden adlandır
doctor-toast-applied = { $renamed } yeniden adlandırıldı, { $failed } başarısız

# FFM-M13 — file-list import as a copy source.
action-import-list = Liste içe aktar…
filelist-title = Dosya listesi içe aktar
filelist-hint = TXT / CSV / JSON yol listesini işin kaynak kümesi olarak kullan
filelist-picker-title = Bir dosya listesi seçin (TXT / CSV / JSON)
filelist-summary = { $found } dosya bulundu, { $missing } eksik
filelist-missing-header = Listedeki { $count } yol artık mevcut değil
filelist-preserve-structure = Klasör yapısını bir köke göre koru
filelist-relative-root-placeholder = Göreli kök
filelist-toast-queued = Listeden { $files } dosya kuyruğa alındı
filelist-toast-empty = Bu liste hiç yol içermiyordu

# FFM-M14 — preflight / dry-run report export.
preflight-report-action = Planı dışa aktar
preflight-report-hint = Hiçbir şey kopyalanmadan önce bu prova çalışmasını HTML / CSV / JSON olarak kaydedin
preflight-report-toast = Plan dışa aktarıldı — { $files } dosya, { $findings } ad bulgusu

# FFM-M15 — damaged-media salvage.
footer-salvage = Kurtar
salvage-title = Hasarlı ortamdan kurtarma
salvage-hint = Bozuk bir dosyadan okunabilen her şeyi kurtarır, okunamayanı haritalar ve bir sonraki seferde yalnızca boşlukları yeniden dener
salvage-pick-source = Kurtarılacak dosyayı seçin
salvage-pick-destination = Kurtarılan kopya nereye yazılsın
salvage-toast-complete = Kurtarma tamamlandı — { $bytes } bayt, boşluk yok
salvage-toast-gaps = { $bytes } bayt kurtarıldı; { $gaps } boşlukta { $missing } bayt okunamadı

# FFM-M16 — whole-job elevated batch with a consent ledger.
history-elevate-batch = Tümünü yükselt
history-elevate-batch-hint = Bu işteki izin reddedilen tüm yolları tek bir yükseltme onayıyla yeniden dene
elevate-batch-none = Yükseltilecek, izni reddedilmiş yol yok
elevate-batch-confirm = { $count } yol için tek bir yetki yükseltmesi verilsin mi? (Diğer { $skipped } hata yükseltmeyle düzelmez.) Yardımcı şu yolları kopyalayacak:
elevate-batch-toast = Yükseltilmiş toplu iş — { $copied } kopyalandı, { $failed } başarısız

# ===== Build 3 (FFM-M17..M24) =====

# FFM-M23
err-source-changed = Kaynak dosya okunurken değişti
job-source-changed = Kopyalama sırasında kaynak değişti
settings-source-stability-label = Kopyalama sırasında bir kaynak dosya değişirse
settings-source-stability-description = Her kaynağın boyutunu ve zaman damgasını okuduktan sonra yeniden denetler. Doğrulama tek başına bunu yakalayamaz.
settings-source-stability-off = Denetleme
settings-source-stability-warn = Uyar ve dosyayı işaretle
settings-source-stability-recopy = Dosyayı yeniden kopyala
settings-source-stability-fail = Dosyayı başarısız say

# FFM-M17
err-schedule-id-invalid = Geçersiz zamanlama tanımlayıcısı
err-schedule-label-invalid = Geçersiz zamanlama adı
err-schedule-verb-invalid = Bir zamanlama yalnızca kopyalayabilir veya taşıyabilir
err-schedule-trigger-invalid = Geçersiz zamanlama saati
err-schedule-too-many = Çok fazla zamanlanmış görev
err-schedule-install-failed = Sistem zamanlayıcısı bu zamanlamayı reddetti
err-schedule-remove-failed = Sistem zamanlayıcısı bu zamanlamayı kaldıramadı
err-schedule-no-program = Uygulamanın konumu belirlenemedi
err-schedule-portable = Zamanlama taşınabilir modda kullanılamaz
settings-schedules-title = Zamanlanmış görevler
settings-schedules-empty = Henüz zamanlanmış görev yok.
settings-schedule-add = Zamanlama ekle
settings-schedule-trigger-hourly = Her saat
settings-schedule-trigger-daily = Her gün
settings-schedule-trigger-weekly = Her hafta
settings-schedule-next-run = Sonraki çalışma
settings-schedule-missed = Kaçırılan bir çalışmayı en kısa sürede yürüt
settings-schedule-missed-unsupported = Bu sistem kaçırılan bir zamanlamayı uyanınca her zaman çalıştırır.
settings-schedule-not-installed = Sistem zamanlayıcısında bulunmuyor

# FFM-M18
err-affinity-too-many = Çok fazla sürücü kuyruğu grubu
err-affinity-name-invalid = Geçersiz grup adı
err-affinity-name-duplicate = Bu adı kullanan başka bir grup zaten var
err-affinity-prefixes-invalid = Bir grup en az bir klasör gerektirir
err-affinity-workers-invalid = Geçersiz işleyici sayısı
settings-affinity-title = Sürücü kuyrukları
settings-affinity-description = Sürücü algılama yanıldığında hangi hedeflerin tek bir aktarım kuyruğunu paylaşacağını siz belirleyin.
settings-affinity-add = Grup ekle
settings-affinity-workers = İşleyiciler
settings-affinity-workers-auto = Otomatik

# FFM-M19
err-queue-unknown = Bilinmeyen kuyruk
action-boost = Önceliklendir
action-clear-boost = Önceliği kaldır
action-move-to-queue = Kuyruğa taşı

# FFM-M20
err-favorite-label-invalid = Geçersiz sık kullanılan adı
err-favorite-kind-invalid = Geçersiz sık kullanılan türü
err-favorite-hotkey-invalid = Geçersiz kısayol
err-favorite-too-many = Çok fazla sık kullanılan
settings-favorites-title = Sık kullanılanlar
settings-favorites-empty = Henüz sık kullanılan yok.
settings-favorites-add = Sık kullanılan ekle
favorites-recent-title = Son çiftler
favorites-kind-source = Kaynak
favorites-kind-destination = Hedef
favorites-kind-pair = Çift

# FFM-M21
err-shell-portable = Kabuk tümleştirmesi taşınabilir modda kullanılamaz
settings-portable-title = Taşınabilir mod
settings-portable-active = Taşınabilir mod etkin. Ayarlar, geçmiş ve günlükler { $path } içinde saklanıyor.
settings-portable-keychain-warning = Bulut kimlik bilgileri taşınabilir sürücüde şifreli bir dosyada tutulur ve seçtiğiniz parolayla açılır — bu bilgisayara yazılmaz. Parolayı unutursanız kayıtlı kimlik bilgileri kurtarılamaz.

# FFM-M21 — portable credential store (age-encrypted file)
# MT
cloud-error-credentials-locked = Bulut kimlik bilgileri kilitli. Bu arka ucu kullanmak için bu sürücüdeki kimlik dosyasının kilidini açın.
cloud-error-credentials-bad-passphrase = Bu parola kimlik dosyasını açmıyor.
cloud-error-credentials-empty-passphrase = Bir parola girin.
cloud-error-credentials-not-portable = Bu kurulum kimlik bilgilerini sistem anahtarlığında tutar, bu yüzden açılacak bir şey yok.
portable-credentials-title = Taşınabilir bulut kimlik bilgileri
portable-credentials-unlock-body = Bu sürücüdeki kimlik dosyasını koruyan parolayı girin.
portable-credentials-create-body = Bu sürücüdeki bulut kimlik bilgilerini korumak için bir parola seçin. Unutulursa kurtarılamaz.
portable-credentials-passphrase-label = Parola
portable-credentials-unlock-action = Kilidi aç
portable-credentials-lock-action = Kilitle


# FFM-M24
err-autostart-portable = Oturum açılışında başlatma taşınabilir modda kullanılamaz
err-autostart-failed = Oturum açılışında başlatma ayarı değiştirilemedi
settings-autostart-label = Freally'yi oturum açılışında başlat
settings-autostart-description = Kabuk tümleştirmesi, kısayollar, izleyiciler ve zamanlamalar oturum açılışından itibaren etkin olsun diye simge durumunda başlar.
settings-autostart-unavailable-portable = Taşınabilir modda kullanılamaz — bir başlangıç kaydı bu çıkarılabilir sürücüyü gösterirdi.
settings-autostart-unavailable-platform = Oturum açılışında başlatma bu sistemde kullanılamıyor.

# ===== Build 3 panel labels =====

action-edit = Düzenle
action-remove = Kaldır
action-save = Kaydet
action-browse = Gözat…
settings-tab-schedules = Zamanlamalar
settings-tab-queues = Sürücü kuyrukları
settings-tab-favorites = Sık kullanılanlar
settings-schedule-name = Ad
settings-schedule-verb = Eylem
settings-schedule-verb-copy = Kopyala
settings-schedule-verb-move = Taşı
settings-schedule-manifest = Dosya listesi
settings-schedule-destination = Hedef
settings-schedule-when = Sıklık
settings-schedule-weekday = Haftanın günü (0 = Pazar)
settings-schedule-hour = Saat
settings-schedule-minute = Dakika
settings-affinity-name = Grup adı
settings-affinity-paths = Klasörler
settings-affinity-path-add = Klasör ekle…
settings-favorites-name = Ad
settings-favorites-kind = Tür
settings-favorites-path = Klasör
settings-favorites-destination = Hedef

# FFM-M22 — screen-reader queue announcement
a11y-queue-status = { $running } çalışıyor, { $done } tamamlandı, { $failed } başarısız

err-favorite-id-invalid = Geçersiz sık kullanılan tanımlayıcısı

# Previously hard-coded in the Svelte markup, so they stayed English
# in every locale. Product names (Freally File Manager, PeerJS) and
# the IAM / TRIM / QR / ID initialisms are intentionally untranslated.
remote-account-name = Hesap adı
remote-service-account = Hizmet hesabı
remote-client-id = İstemci kimliği
remote-secret = Gizli anahtar (erişim anahtarı / parola / belirteç)
remote-job-name = İş adı
remote-instance-size = Örnek boyutu
remote-iam-role = IAM rolü / kimliği
pair-always-connect = Mobil uygulamaya her zaman bağlan
pair-broker-url = PeerJS aracı URL'si (boş = genel varsayılan)
pair-devices-heading = Eşleştirilmiş cihazlar
pair-onboarding-title = Freally File Manager mobil yardımcı uygulamasını edinin
pair-onboarding-loading-qr = QR yükleniyor…
sanitize-confirm-backup = Saklamak istediğim tüm verilerin yedeğine sahip olduğumu onaylıyorum
sanitize-model-mismatch = Sürücü model adı eşleşmiyor.
sanitize-trim-heading = Boş alan TRIM
details-avg-speed = Ort. hız
pair-onboarding-body = Masaüstündeki kopyalama ve taşıma işlerini özel bir WebRTC bağlantısı üzerinden telefonunuzdan izleyin: duraklatın, sürdürün ya da iptal edin ve önceki işleri yeniden çalıştırın. Aşağıdaki QR kodunu telefon kameranızla tarayıp kurulum adresini tarayıcıda açın, ardından "Ana Ekrana Ekle" seçeneğine dokunun — App Store gerekmez.
pair-onboarding-have-app = Uygulama bende, şimdi eşleştir
pair-onboarding-later = Belki daha sonra
pair-no-device-warning = Otomatik bağlanma açık, ancak henüz eşleştirilmiş bir telefon yok. Telefonunuza Freally File Manager mobil PWA'sını kurun (aşağıdaki QR kodunu kamerayla tarayın), ardından masaüstünün nereye bağlanacağını bilmesi için "Eşleştirmeyi başlat"a tıklayın.
pair-desktop-peer-id = Masaüstü peer-id:
sanitize-probe = Yetenekleri sorgula
sanitize-run = Temizlemeyi çalıştır
sanitize-run-trim = Boş alan TRIM işlemini çalıştır

## The copy handler (2026-11-17)
settings-shell-integration = Kabuk tümleştirmesi
settings-register-copy-handler = Kopyalama işleyicisini kaydet
settings-register-copy-handler-hint = Sol fare tuşuyla sürükle-bırakı ve Gezgin’de Kopyala ile Yapıştır’ı üstlen.
settings-default-copy-handler = Freally File Manager’ı varsayılan kopyalama işleyicisi yap
settings-copy-handler-scroll-lock = Yalnızca Scroll Lock kapalıyken
copy-rivals-title = Başka bir kopyalama işleyicisi önce yanıt veriyor: { $names }
copy-rivals-lead = Freally File Manager artık varsayılan kopyalama işleyiciniz, ancak bu işleyici Gezgin’in kopyalarını ondan önce alıyor.
copy-rivals-remove = Kaldır, Freally File Manager kopyalasın
copy-rivals-remove-hint = { $names } yüklü kalır. Yeniden varsayılan yapmak için kendi seçeneğini tekrar açın. Bitirmek için Gezgin yeniden başlar.
copy-rivals-permission = Windows önce izin ister.
copy-rivals-keep = Şimdi değil
copy-rivals-keep-hint = { $names } Gezgin’in kopyalarını hâlâ önce alabilir.
copy-rivals-working = Kaldırılıyor. Windows izin isteyebilir, ardından Gezgin yeniden başlar.
copy-rivals-done = Kaldırıldı. Gezgin’in kopyalarını artık Freally File Manager yapıyor.
copy-rivals-failed = Kaldırılamadı: { $error }
settings-win11-menu = Windows 11'in ilk sağ tık menüsü
settings-win11-menu-hint = Bu olmadan Freally'nin öğeleri “Daha fazla seçenek göster” altındadır. Eklemek Windows'tan bir kez izin ister.
settings-win11-menu-on = İlk menüde
settings-win11-menu-off = “Daha fazla seçenek göster” altında
settings-win11-menu-add = Ekle
settings-win11-menu-remove = Kaldır
settings-win11-menu-failed = Windows 11 menüsü değiştirilemedi: { $error }
settings-jobs-at-once = Aynı anda iş
settings-jobs-at-once-hint = Diğerleri sırada bekler ve sırayla başlar. 0 hepsini aynı anda çalıştırır.

## The main window (2026-11-17)
history-status-succeeded = Tamam
history-status-failed = Başarısız
history-status-cancelled = Durduruldu
history-status-running = Sürüyor
history-remove = Geçmişten kaldır
window-jobs-count = İşler: { $count }
window-running = Çalışıyor
window-jobs-in-line = Sıradaki işler
window-stop = Durdur
window-unattended = Gözetimsiz
window-unattended-hint = Bu iş sürerken hiçbir şey sorma: zaten var olan ya da başarısız olan dosya atlanır
window-verify-when-done-hint = Bu iş bitince kopyalanan her dosyayı kaynağıyla karşılaştır
window-speed-graph = Zaman içinde kopyalama hızı
window-files-done = Kopyalandı
window-file-progress = Kopyalanan dosya
window-total-progress = İşin tamamı
window-new-job = Yeni iş
window-restarted = Yeniden başlatıldı
window-clear-history = Geçmişi temizle…
window-clear-history-confirm = Tüm işler geçmişten kaldırılsın mı? Dosyaların kendisi kalır.
window-tab-files = Dosya listesi
window-tab-target = Hedef
window-tab-options = Seçenekler
window-tab-status = Durum
window-tab-log = Günlük
window-job = İş
window-source = Kaynak
window-target = Hedef
window-no-files = Dosya eklenmedi
window-no-target = Hedef yok
window-actions = İş eylemleri
window-copy = Kopyala…
window-move = Taşı…
window-test = Test et
window-verify = Doğrula
window-tabs = İşin görünümleri
window-target-browse = Gözat…
window-target-placeholder = Bir klasör yazın ya da yapıştırın
window-free = { $size } boş
window-target-star = Sık kullanılan olarak tut
window-target-favorites = Sık kullanılanlar ve son
window-target-none = Sık kullanılan ve son hedefler burada görünür.
window-target-open = Dosya yöneticisinde açık
window-target-open-none = Açık klasör penceresi yok.
window-target-drives = Sürücüler
window-drive-free = { $free } / { $total } boş
window-drive-used = Kullanılan alan
window-options-along = Birlikte kopyala
window-options-data = Veri
window-options-times = Zaman damgaları
window-options-attributes = Öznitelikler ve izinler
window-options-sparse = Seyrek dosyalar seyrek kalır
window-options-motw = İndirildi işareti
window-options-forks = Kaynak çatalları
window-options-security = Güvenlik
window-options-acl = Erişim listeleri (ACL)
window-options-owner = Güvenlik meta verileri
window-options-selinux = SELinux etiketleri
window-options-transfer = Aktarım
window-options-exists = Dosya varsa
window-options-exists-ask = Bana sor
window-options-exists-skip = Atla
window-options-exists-overwrite = Üzerine yaz
window-options-exists-newer = Daha eskiyse üzerine yaz
window-options-exists-both = İkisini de tut
window-options-exists-identical = Aynıysa atla, değilse sor
window-options-hash = Şununla denetle
window-options-hash-off = Denetim yok
window-options-buffer = Arabellek
window-options-threads = İş parçacıkları
window-options-auto = Otomatik
window-options-locked = Kilitli dosyalar
window-options-locked-retry = Yeniden dene
window-options-locked-snapshot = Gölge kopyadan kopyala
window-options-flush = Bitirmeden önce diske yaz
window-options-hint = Burada başlatacağınız sonraki işe uygulanır. Varsayılan olarak kaydet hepsine uygular.
window-options-save-default = Varsayılan olarak kaydet
window-options-reset-default = Varsayılana sıfırla
window-options-saved = Her iş için varsayılan olarak kaydedildi.
window-files-all = Tümü
window-files-copied = Kopyalanan
window-files-skipped = Atlanan
window-files-failed = Başarısız
window-files-filter = Göster
window-files-none = Gösterilecek dosya yok.
window-files-more = İlk { $shown } gösteriliyor.
window-status-state = Durum
window-status-started = Başlangıç
window-status-elapsed = Süre
window-status-files = Dosyalar
window-status-bytes = Boyut
window-status-speed = Hız
window-status-left = Kalan süre
window-status-error = Son hata
window-status-finished = Bitiş
window-status-failed = Başarısız dosyalar
window-status-hash = Şununla denetlendi
window-status-running = Süren işler
window-status-errors = Hatalar
window-log-none = Hiçbir şey ters gitmedi.
window-history-column = Geçmiş sütunu
window-compact = Küçük görünüm
window-compact-idle = Kopyalanan bir şey yok
window-compact-in-flight = Aktarılan dosyalar
window-compact-none = Aktarılan dosya yok
window-compact-expand = Genişlet
paste-chooser-system-mac = Finder
paste-chooser-system-mac-hint = Finder’ın kendi kopyalaması
paste-chooser-system-linux = Dosya yöneticiniz
paste-chooser-system-linux-hint = Dosya yöneticisinin kendi kopyalaması

# Asked before an action that cannot be undone (S-68)
snapshot-forget-confirm = Bu anlık görüntü unutulsun mu? Artık geri yüklenemez.
repo-prune-confirm = En yeni { $n } anlık görüntü tutulup gerisi unutulsun mu? Sabitlenmiş anlık görüntüler korunur.
repo-key-remove-confirm = “{ $name }” erişim anahtarı iptal edilsin mi? Bu depoyu artık açamaz.
remote-remove-confirm = “{ $name }” arka ucu ve kayıtlı kimlik bilgileri kaldırılsın mı? Orada depolanan dosyalara dokunulmaz.
backup-source-remove-confirm = Bu yedekleme kaynağı kaldırılsın mı? Daha önce oluşturduğu anlık görüntüler depoda kalır.
schedule-remove-confirm = Bu zamanlama kaldırılsın mı? Sistemin görev zamanlayıcısından da kaldırılır.
settings-profile-delete-confirm = “{ $name }” profili silinsin mi?
resume-discard-one-confirm = Bu aktarım sürdürülmesin mi? İlerlemesi atılır ve daha sonra sürdürülemez.
resume-discard-all-confirm = Kesintiye uğrayan tüm aktarımlar atılsın mı? Hiçbiri daha sonra sürdürülemez.

# Settings ▸ Accessibility (2026-12-05)
settings-tab-accessibility = Erişilebilirlik
settings-accessibility-hint = Anlam taşıyan renkler seçtiğiniz moda göre yeniden boyanır; her anlamın ayrıca bir sözcüğü ya da işareti vardır.
settings-color-vision = Renk görme
settings-color-vision-none = Standart
settings-color-vision-red-green = Kırmızı-yeşil
settings-color-vision-blue-yellow = Mavi-sarı
settings-color-vision-mono = Tek renkli
settings-contrast = Kontrast
settings-contrast-system = Sistemi izle
settings-contrast-normal = Normal
settings-contrast-high = Yüksek
settings-motion = Hareket
settings-motion-system = Sistemi izle
settings-motion-on = Azaltılmış
settings-motion-off = Tam
settings-text-size = Metin boyutu

# Roadmap 17.5aj — the copy chain: each copy from Explorer its own small panel.
chain-panel = Kopya zincirindeki bir kopya
chain-waiting = Bu sürücüde sırasını bekliyor
chain-copying = Kopyalanıyor
chain-moving = Taşınıyor
chain-copying-verifying = Kopyalanıyor %{ $copied } · Doğrulanıyor %{ $verified }
chain-paused = Duraklatıldı
chain-done = Bitti
chain-done-problems = Bitti, bakılacak sorunlar var
chain-failed = Başarısız: { $reason }
chain-cancelled = İptal edildi
chain-files = { $done } / { $total } dosya
chain-progress = İlerleme
chain-move = Zinciri taşı (sürükleyin veya ok tuşlarını kullanın)
chain-expand = Tam pencerede göster
chain-close = Kapat
chain-cancel = Kopyalamayı iptal et
chain-show-problems = Neyin ters gittiğini göster
chain-in-window = Kopya zincirindeki bu kopya burada gösteriliyor.
chain-restore = Zincire geri dön

# The owner's choices, 2026-12-05: S3, R2, B2 and Google Cloud Storage held (docs/legal-review.md).
remote-kind-held = Kullanılamıyor: bu hizmet isteklerini patentli bir yöntemle imzalıyor

# A copy a crash cut short (the owner's choice, 2026-12-05: its re-run finishes it).
status-interrupted = Kesildi
history-status-interrupted = Kesildi: bitirmek için yeniden çalıştırın
