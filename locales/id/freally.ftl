app-name = Freally File Manager v1.1.0
window-title = Freally File Manager v1.1.0
shred-ssd-advisory = Peringatan: target ini berada di SSD. Penimpaan multi-lintasan tidak dapat membersihkan memori flash secara andal karena wear-leveling dan over-provisioning memindahkan data keluar dari alamat blok logis. Untuk media solid-state, gunakan ATA SECURE ERASE, NVMe Format dengan Secure Erase, atau enkripsi seluruh disk dengan kunci yang dibuang.

# Global aggregate states (header pill)
state-idle = Diam
state-copying = Menyalin
state-verifying = Memverifikasi
job-copying-percent = Menyalin { $percent }
job-verifying-percent = Memverifikasi { $percent }
job-items-from = { $count } item dari { $folder }
state-paused = Dijeda
state-error = Galat

# Per-job states (row badge)
state-pending = Antre
state-running = Berjalan
state-cancelled = Dibatalkan
state-succeeded = Selesai
state-failed = Gagal

# Actions
action-pause = Jeda
action-resume = Lanjutkan
action-cancel = Batal
action-pause-all = Jeda semua tugas
action-resume-all = Lanjutkan semua tugas
action-cancel-all = Batalkan semua tugas
action-close = Tutup
action-reveal = Tampilkan di folder
action-add-files = Tambah berkas
action-add-folders = Tambah folder

# Phase 13d — activity feed
activity-title = Aktivitas
activity-follow = Gulir otomatis
activity-show-label = Tampilkan
activity-show-all = Semua item
activity-follow-hint = Tetap tampilkan file yang sedang disalin
activity-clear = Bersihkan daftar aktivitas
activity-empty = Belum ada aktivitas berkas.
activity-after-done = Saat selesai:
activity-keep-open = Biarkan aplikasi terbuka
activity-close-app = Tutup aplikasi
activity-shutdown = Matikan PC
activity-logoff = Keluar
activity-sleep = Tidur

# Phase 14 — preflight free-space dialog
preflight-block-title = Ruang tujuan tidak cukup
preflight-warn-title = Ruang tujuan menipis
preflight-unknown-title = Tidak dapat menentukan ruang kosong
preflight-unknown-body = Sumber terlalu besar untuk diukur dengan cepat atau volume tujuan tidak merespons. Anda dapat melanjutkan; penjaga ruang mesin akan menghentikan penyalinan dengan rapi jika kehabisan ruang.
preflight-required = Diperlukan
preflight-free = Kosong
preflight-reserve = Cadangan
preflight-shortfall = Kekurangan
preflight-continue = Tetap lanjutkan
preflight-pick-subset = Pilih yang akan disalin…
collision-modal-overwrite-older = Timpa yang lebih lama saja

# Phase 14e — subset picker
subset-title = Pilih sumber yang akan disalin
subset-subtitle = Seluruh pilihan tidak muat di tujuan. Centang item yang ingin Anda salin; sisanya akan ditinggalkan.
subset-loading = Mengukur ukuran…
subset-too-large = terlalu besar untuk dihitung
subset-budget = Tersedia
subset-remaining = Tersisa
subset-confirm = Salin pilihan
history-rerun-hint = Jalankan ulang penyalinan ini — memindai ulang setiap berkas di pohon sumber
history-clear-all = Bersihkan semua
history-clear-all-confirm = Klik lagi untuk konfirmasi
history-clear-all-hint = Hapus setiap baris riwayat. Memerlukan klik kedua untuk konfirmasi.
toast-history-cleared = Riwayat dibersihkan ({ $count } baris dihapus)

# Phase 15 — source-list ordering in the drop staging dialog
drop-dialog-sort-label = Urutan:
sort-custom = Khusus
sort-name-asc = Nama A → Z (berkas dulu)
sort-name-desc = Nama Z → A (berkas dulu)
sort-size-asc = Ukuran terkecil dulu (berkas dulu)
sort-size-desc = Ukuran terbesar dulu (berkas dulu)
sort-reorder = Atur ulang
sort-move-top = Pindah ke atas
sort-move-up = Naik
sort-move-down = Turun
sort-move-bottom = Pindah ke bawah

# Phase 16 — sort preset names for the Activity list (shorter
# wording than the DropStagingDialog variants; the Activity list
# is files-only so the "(files first)" suffix isn't relevant).
sort-name-asc-simple = Nama A → Z
sort-name-desc-simple = Nama Z → A
sort-size-asc-simple = Ukuran terkecil dulu
sort-size-desc-simple = Ukuran terbesar dulu
activity-sort-locked = Pengurutan dinonaktifkan saat penyalinan berjalan. Jeda atau tunggu hingga selesai, lalu ubah urutannya.

# Phase 17 — collision-policy picker in the DropStagingDialog
drop-dialog-collision-label = Jika berkas sudah ada:
collision-policy-keep-both = Simpan keduanya (ganti nama salinan baru menjadi _2, _3, …)
collision-policy-skip = Lewati salinan baru
collision-policy-overwrite = Timpa berkas yang ada
collision-policy-overwrite-if-newer = Timpa hanya jika lebih baru
collision-policy-prompt = Tanya setiap kali

# Phase 18 — progress labels on the DropStagingDialog Start button
drop-dialog-busy-checking = Memeriksa ruang kosong…
drop-dialog-busy-enumerating = Menghitung berkas…
drop-dialog-busy-starting = Memulai penyalinan…
toast-enumeration-deferred = Pohon sumber besar — melewati daftar berkas di awal; baris akan muncul seiring mesin memprosesnya.

# Context menu (per-row right-click)
menu-pause = Jeda
menu-resume = Lanjutkan
menu-cancel = Batal
menu-remove = Hapus dari antrean
menu-reveal-source = Tampilkan sumber di folder
menu-reveal-destination = Tampilkan tujuan di folder

# Header / toolbar
header-eta-label = Perkiraan waktu tersisa
header-toolbar-label = Kontrol global

# Footer
footer-queued = tugas aktif
footer-total-bytes = sedang berlangsung
footer-errors = galat
footer-history = Riwayat

# Empty state
empty-title = Letakkan berkas atau folder untuk disalin
empty-hint = Seret item ke jendela. Kami akan menanyakan tujuan, lalu mengantrekan satu tugas per sumber.
empty-region-label = Daftar tugas

# Details drawer
details-drawer-label = Detail tugas
details-source = Sumber
details-destination = Tujuan
details-state = Status
details-bytes = Bita
details-files = Berkas
details-speed = Kecepatan
details-eta = ETA
details-error = Galat

# Drop dialog
drop-dialog-title = Transfer item yang dijatuhkan
drop-dialog-subtitle = { $count } item siap ditransfer. Pilih folder tujuan untuk memulai.
drop-dialog-mode = Operasi
drop-dialog-copy = Salin
drop-dialog-move = Pindah
drop-dialog-pick-destination = Pilih tujuan
drop-dialog-change-destination = Ubah tujuan
drop-dialog-start-copy = Mulai menyalin
drop-dialog-start-move = Mulai memindahkan

# ETA placeholders
eta-calculating = menghitung…
eta-unknown = tidak diketahui

# Toast messages
toast-job-done = Transfer selesai
toast-copy-queued = Penyalinan diantrekan
toast-move-queued = Pemindahan diantrekan
toast-error-resolved = Galat teratasi
toast-collision-resolved = Tabrakan teratasi
toast-elevated-unavailable = Coba ulang dengan hak istimewa hadir di Fase 17 — belum tersedia
toast-clipboard-files-detected = Ada berkas di papan klip — tekan pintasan tempel untuk menyalin lewat Freally File Manager
toast-clipboard-no-files = Papan klip tidak punya berkas untuk ditempel
toast-error-log-exported = Log galat diekspor

# Error modal (Phase 8)
error-modal-title = Sebuah transfer gagal
error-modal-retry = Coba ulang
error-modal-retry-elevated = Coba ulang dengan izin yang ditinggikan
error-modal-skip = Lewati
error-modal-skip-all-kind = Lewati semua galat jenis ini
error-modal-abort = Batalkan semua
error-modal-path-label = Jalur
error-modal-code-label = Kode
error-drawer-pending-count = Galat lain menunggu
error-drawer-toggle = Ciutkan atau perluas

# Error-kind labels (Phase 8). Source of truth — engine maps each
# `CopyErrorKind` to one of these keys via `localized_key()`.
err-not-found = Berkas tidak ditemukan
err-permission-denied = Izin ditolak
err-disk-full = Disk tujuan penuh
err-interrupted = Operasi terganggu
err-verify-failed = Verifikasi pascasalin gagal
err-path-escape = Jalur ditolak — berisi segmen direktori induk (..) atau bita ilegal
err-path-too-long = Jalur terlalu panjang untuk Windows (lebih dari 259 karakter)
err-path-invalid-encoding = Jalur ditolak — string berisi UTF-8 tidak valid / karakter pengganti
err-helper-invalid-json = Helper berhak istimewa menerima JSON yang rusak; permintaan ini diabaikan
err-helper-grant-out-of-band = GrantCapabilities harus ditangani oleh run-loop helper, bukan handler tanpa keadaan
err-helper-root-proof = Pembantu berhak istimewa tidak dapat membuktikan bahwa ia berjalan sebagai root, jadi tidak digunakan
err-randomness-unavailable = Pembangkit angka acak OS gagal; tidak dapat membuat id sesi
err-sparseness-mismatch = Tata letak sparse tidak dapat dipertahankan di tujuan
err-io-other = Galat I/O tidak diketahui

# Collision modal (Phase 8)
collision-modal-title = Berkas sudah ada
collision-modal-overwrite = Timpa
collision-modal-overwrite-if-newer = Timpa jika lebih baru
collision-modal-skip = Lewati
collision-modal-keep-both = Simpan keduanya
collision-modal-rename = Ganti nama…
collision-modal-apply-to-all = Terapkan ke semua
collision-modal-source = Sumber
collision-modal-destination = Tujuan
collision-modal-size = Ukuran
collision-modal-modified = Diubah
collision-modal-hash-check = Hash cepat (SHA-256)
collision-modal-hash-computing = Menghitung…
collision-modal-hash-identical = Identik
collision-modal-hash-different = Berbeda
collision-modal-rename-placeholder = Nama berkas baru
collision-modal-confirm-rename = Ganti nama

# Error log drawer (Phase 8)
error-log-title = Log galat
error-log-empty = Tidak ada galat tercatat
error-log-export-csv = Ekspor CSV
error-log-export-txt = Ekspor teks
error-log-clear = Bersihkan log
error-log-col-time = Waktu
error-log-col-job = Tugas
error-log-col-path = Jalur
error-log-col-code = Kode
error-log-col-message = Pesan
error-log-col-resolution = Resolusi

# History drawer (Phase 9)
history-title = Riwayat
history-empty = Belum ada tugas tercatat
history-unavailable = Riwayat penyalinan tidak tersedia. Aplikasi tidak dapat membuka penyimpanan SQLite saat memulai.
history-filter-any = apa saja
history-filter-kind = Jenis
history-filter-status = Status
history-filter-text = Cari
history-refresh = Segarkan
history-export-csv = Ekspor CSV
history-purge-30 = Hapus > 30 hari
history-rerun = Jalankan ulang
history-detail-open = Detail
history-detail-title = Detail tugas
history-detail-empty = Tidak ada item tercatat
history-col-date = Tanggal
history-col-kind = Jenis
history-col-src = Sumber
history-col-dst = Tujuan
history-col-files = Berkas
history-col-size = Ukuran
history-col-status = Status
history-col-duration = Durasi
history-col-error = Galat
toast-history-exported = Riwayat diekspor
toast-history-rerun-queued = Jalankan ulang diantrekan

# Totals drawer (Phase 10)
footer-totals = Total
totals-title = Total
totals-loading = Memuat total…
totals-card-bytes = Total bita disalin
totals-card-files = Berkas
totals-card-jobs = Tugas
totals-card-avg-rate = Throughput rata-rata
totals-errors = galat
totals-spark-title = 30 hari terakhir
# MT
totals-window-bytes = Disalin
totals-window-busiest = Hari tersibuk
totals-kinds-title = Menurut jenis
totals-saved-title = Waktu dihemat (perkiraan)
totals-saved-note = Perkiraan dibanding penyalinan baku oleh pengelola berkas untuk beban kerja yang sama.
totals-reset = Atur ulang statistik
totals-reset-confirm = Ini menghapus setiap tugas dan item tersimpan. Lanjutkan?
totals-reset-confirm-yes = Ya, atur ulang
toast-totals-reset = Statistik diatur ulang

# Phase 11a — i18n core: surface remaining user-visible strings so
# every string on a main-window screen flows through Fluent.

# Header language switcher (temporary placement — folds into
# Settings → General in Phase 12).
header-language-label = Bahasa
header-language-title = Ubah bahasa

# Job-kind labels. History filter, Totals breakdown, and history
# rows all map wire-format `kind` strings to these labels.
kind-copy = Salin
kind-move = Pindah
kind-delete = Hapus
kind-secure-delete = Hapus aman
# MT
kind-verify = Verifikasi

# History status labels. Distinct from `state-*` because the
# history wire format uses plain `running`/`succeeded`/... rather
# than the live `JobState` enum the queue exposes.
status-running = Berjalan
status-succeeded = Berhasil
status-failed = Gagal
status-cancelled = Dibatalkan
# Per-item status (not job-level): `ok` / `skipped` are only
# reachable from the history detail view.
status-ok = OK
status-skipped = Dilewati

# History drawer: search field placeholder + purge toast.
history-search-placeholder = /jalur
toast-history-purged = Menghapus { $count } tugas yang lebih lama dari 30 hari

# User-facing command-layer validation errors. The Rust side
# returns these keys when input is missing; the toast layer looks
# them up rather than showing the raw English.
err-source-required = Setidaknya satu jalur sumber diperlukan.
err-destination-empty = Jalur tujuan kosong.
err-source-empty = Jalur sumber kosong.

# Localised duration formatting for the Totals drawer and ETA
# fields. `{ $ms }`, `{ $s }`, `{ $m }`, `{ $h }` are integer
# placeables — the formatter passes pre-computed values in.
duration-lt-1s = < 1d
duration-ms = { $ms } md
duration-seconds = { $s }d
duration-minutes-seconds = { $m }mnt { $s }d
duration-hours-minutes = { $h }j { $m }mnt
duration-zero = 0d

# Rate unit. Appended to a formatted byte size. Some languages
# render this with a leading space ("Ko/s"); keep it translatable
# even though the SI-derived "/s" is near-universal.
rate-unit-per-second = { $size }/d

# Phase 11b — Settings modal skeleton. Phase 12 expanded this into a
# full six-tab preferences window; the `settings-phase-12-hint` key
# is retired in favour of `settings-tab-profiles` + concrete labels.
settings-title = Pengaturan
settings-tab-general = Umum
settings-tab-appearance = Tampilan
settings-section-language = Bahasa
settings-phase-12-hint = Lebih banyak pengaturan (tema, default transfer, algoritma verifikasi, profil) hadir di Fase 12.

# Phase 12 — full Settings window keys. Grouped by tab so the
# human-review pass can pick one section at a time. Every field
# label and every option label that the user will actually read
# has its own key; dynamic wire values (enum discriminants like
# "auto" / "prefer") stay untranslated on the wire.

settings-loading = Memuat pengaturan…
settings-tab-transfer = Transfer
settings-tab-filters = Filter
settings-tab-shell = Shell
settings-tab-advanced = Lanjutan
settings-tab-updater = Pembaruan
settings-tab-profiles = Profil

# Opt-in anonymous bug reporting (Havoc standard)
# MT
settings-tab-bugreport = Laporkan bug

# Phase 51 — end-to-end encrypted collaboration
# MT
settings-tab-collab = Kolaborasi
collab-intro = Berkas yang Anda bagikan dienkripsi sehingga hanya orang dalam daftar ini yang dapat membukanya. Masing-masing menyimpan kuncinya sendiri; tidak ada kata sandi bersama.
collab-forward-only = Menghapus seseorang mengubah siapa yang dapat membuka berkas yang dienkripsi setelahnya. Berkas yang sudah dapat ia baca tidak bisa ditarik kembali.
collab-members = Orang
collab-none = Belum ada yang ditambahkan.
collab-label = Nama
collab-recipient = Kunci publiknya
collab-add = Tambah
collab-remove = Hapus
collab-remove-confirm = Hapus { $name }? Berkas yang sudah bisa dibuka tetap miliknya; berkas yang disegel mulai sekarang tidak menyertakannya.
collab-generate = Buat kunci untuk seseorang
collab-identity-once = Salin sekarang — hanya ditampilkan sekali dan ini satu-satunya cara membuka berkas bersama:
collab-files-heading = Berkas tim
collab-files-hint = Segel berkas agar setiap anggota dapat membukanya, atau buka berkas yang disegel untuk Anda dengan rahasia yang diberikan.
collab-encrypt-file = Enkripsi berkas untuk tim…
collab-your-secret = Rahasia identitas Anda
collab-decrypt-file = Dekripsi berkas…
toast-collab-encrypted = Berkas dienkripsi untuk tim
toast-collab-decrypted = Berkas didekripsi
collab-sas-label = Kode verifikasi
collab-sas-hint = Bacakan kode ini kepada orang tersebut. Jika cocok, kalian masing-masing memegang kunci asli satu sama lain.

# Phase 53 — optional decoded video frames (user-supplied ffmpeg)
# MT
merge-heading = Pratinjau video
merge-compare-title = Bandingkan kedua versi
merge-compare-open = Bandingkan
merge-compare-reading = Membaca kedua versi…
merge-compare-none = Tidak ada pratinjau untuk jenis berkas ini.
merge-compare-existing = Sudah ada
merge-compare-incoming = Masuk
merge-compare-file = Berkas sekarang
merge-compare-kept = Salinan yang disimpan di sebelahnya
merge-image-blend = Campur
merge-image-changes = Perubahan
merge-image-stats = { $changed } piksel berubah ({ $width } × { $height }).
merge-psd-same = Tidak ada lapisan yang berubah.
merge-psd-added = Ditambahkan
merge-psd-removed = Dihapus
merge-psd-repainted = Dilukis ulang
merge-psd-visibility-changed = Ditampilkan atau disembunyikan
merge-psd-undecodable = Tidak dapat dibandingkan
merge-audio-wave = { $side }: gelombangnya, { $seconds }
merge-audio-same = Sampelnya identik.
merge-audio-differs = Berbeda: selisih { $delta } panjang, { $loudness } kekerasan rata-rata.
merge-video-reencode = Panjang dan ukuran sama, byte berbeda: kemungkinan dienkode ulang.
merge-video-differs = Panjangnya berbeda { $delta }.
merge-video-ffmpeg-off = Aktifkan pratinjau video di Pengaturan → Kolaborasi untuk melihat bingkainya.
merge-pdf-pages = Halaman: { $delta }
merge-pdf-resized = Halaman diubah ukurannya: { $pages }
merge-pdf-rotated = Halaman diputar: { $pages }
merge-ffmpeg-hint = Freally dapat menampilkan bingkai video saat membandingkan versi. Itu memerlukan ffmpeg, yang tidak disertakan — pasang sendiri dan Freally akan memakainya. Selebihnya tetap berfungsi tanpa itu.
merge-ffmpeg-enable = Gunakan ffmpeg untuk bingkai video
merge-ffmpeg-path = Lokasi ffmpeg (kosongkan untuk mencari di PATH)
merge-ffmpeg-found = Ditemukan
merge-ffmpeg-missing = ffmpeg tidak ditemukan. Perbandingan video tetap berjalan, hanya menampilkan durasi, ukuran, dan detail trek alih-alih gambar.
merge-ffmpeg-disabled = Bingkai video dimatikan. Aktifkan ffmpeg di Pengaturan untuk membandingkan gambar.

collab-revoked = Dihapus
collab-no-roster = Belum ada daftar orang. Tambahkan seseorang sebelum berbagi berkas.
collab-admin-key-corrupt = Kunci administrator yang tersimpan tidak dapat dibaca. Mungkin rusak.

bugreport-intro = Laporan bersifat anonim dan tidak pernah dikirim otomatis. Anda memilih isinya dan menekan Kirim sendiri — kami tidak menjalankan server apa pun.
bugreport-picture-ready = Gambar jendela ini ada di papan klip Anda. Setelah issue atau email terbuka, tekan Ctrl+V (Cmd+V di Mac) di teksnya untuk menambahkannya.
bugreport-pending = Ada laporan kerusakan dari sesi sebelumnya yang menunggu.
bugreport-description-label = Apa yang terjadi?
bugreport-include-crash = Sertakan laporan kerusakan
bugreport-preview-label = Tampilkan persis apa yang akan dikirim
bugreport-send-github = Buka issue GitHub
bugreport-send-gmail = Buka Gmail
bugreport-send-email = Buka aplikasi email saya
bugreport-dismiss-crash = Buang laporan kerusakan
bugreport-simulate = Simulasikan laporan kerusakan


# General tab additions
settings-section-theme = Tema
# MT
settings-interface-sounds = Suara antarmuka
# MT
settings-interface-sounds-volume = Volume suara antarmuka
settings-theme-auto = Otomatis
settings-theme-light = Terang
settings-theme-dark = Gelap
settings-start-with-os = Jalankan saat sistem dinyalakan
settings-single-instance = Satu instans berjalan
settings-minimize-to-tray = Kecilkan ke baki saat ditutup
settings-error-display-mode = Gaya prompt galat
settings-error-display-modal = Modal (memblokir aplikasi)
settings-error-display-drawer = Laci (tidak memblokir)
settings-error-display-mode-hint = Modal menghentikan antrean sampai Anda memutuskan. Laci membuat antrean tetap berjalan dan membiarkan Anda memilah galat di pojok.
settings-paste-shortcut = Tempel berkas lewat pintasan global
settings-paste-shortcut-combo = Kombinasi pintasan
settings-paste-shortcut-hint = Tekan kombinasi ini di mana pun pada sistem Anda untuk menempel berkas yang disalin dari Explorer / Finder / Files lewat Freally File Manager. CmdOrCtrl menjadi Cmd di macOS, Ctrl di Windows / Linux.
settings-clipboard-watcher = Pantau papan klip untuk berkas yang disalin
settings-clipboard-watcher-hint = Tampilkan toast saat URL berkas muncul di papan klip, mengisyaratkan Anda bisa menempel lewat Freally File Manager. Memantau setiap 500 md saat aktif.

# Transfer tab
settings-buffer-size = Ukuran buffer
settings-verify = Verifikasi setelah menyalin
settings-verify-off = Mati
settings-concurrency = Konkurensi
settings-concurrency-auto = Otomatis
settings-reflink = Reflink / jalur cepat
settings-reflink-prefer = Utamakan
settings-reflink-avoid = Hindari reflink
settings-reflink-disabled = Selalu gunakan mesin asinkron
settings-fsync-on-close = Sinkronkan ke disk saat menutup (lebih lambat, lebih aman)
settings-preserve-timestamps = Pertahankan stempel waktu
settings-preserve-permissions = Pertahankan izin
settings-preserve-acls = Pertahankan ACL
settings-preserve-sparseness = Pertahankan berkas sparse
settings-preserve-sparseness-hint = Salin hanya extent yang teralokasi dari berkas sparse (disk VM, berkas basis data) agar ukuran tujuan di disk tetap sama dengan sumber.
settings-force-parallel-chunks = Salinan multi-chunk paralel (hanya RAID / larik)
settings-force-parallel-chunks-hint = Membagi setiap salinan besar menjadi potongan serentak. Hanya membantu tujuan striped/RAID/jaringan; MEMPERLAMBAT satu SSD/NVMe (-25% hingga -76%). Biarkan nonaktif kecuali tujuan Anda adalah larik multi-disk.

# Shell tab
settings-context-menu = Aktifkan entri menu konteks shell
settings-intercept-copy = Cegat penangan salin bawaan (Windows)
settings-intercept-copy-hint = Saat aktif, Ctrl+C / Ctrl+V di Explorer dialihkan lewat Freally File Manager. Pendaftaran hadir di Fase 14.
settings-notify-completion = Beri tahu saat tugas selesai
notice-job-done-title = Transfer selesai
notice-job-done-body = { $name }: { $files } berkas, { $size }
notice-job-failed-title = Transfer gagal
notice-job-failed-body = { $name }: { $error }


# Advanced tab
settings-log-level = Tingkat log
settings-applies-next-start = Berlaku saat aplikasi dimulai berikutnya.
settings-log-off = Mati
settings-telemetry = Telemetri
settings-telemetry-never = Tidak pernah — tanpa phone-home pada tingkat log apa pun
settings-error-policy = Kebijakan galat default
settings-error-policy-ask = Tanya
settings-error-policy-skip = Lewati
settings-error-policy-retry = Coba ulang dengan backoff
settings-error-policy-abort = Batalkan pada kegagalan pertama
settings-history-retention = Retensi riwayat (hari)
settings-history-retention-hint = 0 = simpan selamanya. Nilai lain otomatis menghapus tugas lama saat memulai.
settings-database-path = Jalur basis data
settings-database-path-default = (default — direktori data OS)
settings-reset-all = Atur ulang ke default
settings-ok = OK
settings-apply = Terapkan
settings-restore-defaults = Pulihkan Bawaan
settings-unsaved-changes = perubahan belum disimpan
settings-reset-confirm = Atur ulang setiap preferensi ke defaultnya? Profil tidak terpengaruh.

# Profiles tab
settings-profiles-hint = Simpan pengaturan saat ini dengan sebuah nama; muat nanti untuk beralih kembali tanpa menyentuh setelan satu per satu.
settings-profile-name-placeholder = Nama profil
settings-profile-save = Simpan
settings-profile-import = Impor…
settings-profile-load = Muat
settings-profile-export = Ekspor…
settings-profile-delete = Hapus
settings-profile-empty = Belum ada profil tersimpan.
settings-profile-import-prompt = Nama untuk profil yang diimpor:

# Toasts driven by Phase 12 profile actions
toast-settings-reset = Pengaturan diatur ulang
toast-profile-saved = Profil disimpan
toast-profile-loaded = Profil dimuat
toast-profile-exported = Profil diekspor
toast-profile-imported = Profil diimpor

# Phase 14a — enumeration-time filters
settings-filters-hint = Lewati berkas saat enumerasi agar mesin tidak pernah membukanya. Sertakan hanya berlaku untuk berkas; pengecualian juga memangkas direktori yang cocok.
settings-filters-enabled = Aktifkan filter untuk penyalinan pohon
settings-filters-include-globs = Sertakan glob
settings-filters-include-globs-placeholder = **/*.txt
settings-filters-include-globs-hint = Satu glob per baris. Saat tidak kosong, sebuah berkas harus cocok dengan setidaknya satu penyertaan untuk bertahan. Direktori selalu ditelusuri.
settings-filters-exclude-globs = Kecualikan glob
settings-filters-exclude-globs-placeholder = **/node_modules
settings-filters-exclude-globs-hint = Satu glob per baris. Kecocokan memangkas seluruh subpohon untuk direktori; berkas yang cocok dilewati.
settings-filters-size-range = Rentang ukuran berkas
settings-filters-min-size-bytes = Ukuran minimum (bita, kosong = tanpa batas bawah)
settings-filters-max-size-bytes = Ukuran maksimum (bita, kosong = tanpa batas atas)
settings-filters-date-range = Rentang waktu modifikasi
settings-filters-min-mtime = Diubah pada atau setelah
settings-filters-max-mtime = Diubah pada atau sebelum
settings-filters-attributes = Bit atribut
settings-filters-skip-hidden = Lewati berkas / folder tersembunyi
settings-filters-skip-system = Lewati berkas sistem (Windows saja)
settings-filters-skip-readonly = Lewati berkas hanya-baca

# Phase 15 — auto-update
settings-updater-hint = Freally File Manager memeriksa pembaruan bertanda tangan paling banyak sekali sehari. Pembaruan terpasang saat aplikasi berikutnya ditutup.
settings-updater-auto-check = Periksa pembaruan saat diluncurkan
settings-updater-channel = Kanal rilis
settings-updater-channel-stable = Stabil
settings-updater-channel-beta = Beta (pra-rilis)
settings-updater-last-check = Terakhir diperiksa
settings-updater-last-never = Tidak pernah
settings-updater-check-now = Periksa pembaruan sekarang
settings-updater-checking = Memeriksa…
settings-updater-available = Pembaruan tersedia
settings-updater-up-to-date = Anda menjalankan rilis terbaru.
settings-updater-dismiss = Lewati versi ini
settings-updater-dismissed = Dilewati
toast-update-available = Versi yang lebih baru tersedia
toast-update-up-to-date = Anda sudah memakai versi terbaru

# Phase 19a — disk-backed file enumeration (a scan database on disk)
scan-progress-title = Memindai…
scan-progress-stats = { $files } berkas · { $bytes } sejauh ini
scan-pause-button = Jeda pemindaian
scan-resume-button = Lanjutkan pemindaian
scan-cancel-button = Batalkan pemindaian
scan-cancel-confirm = Batalkan pemindaian dan buang progres?
scan-db-header = Basis data pemindaian
scan-db-hint = Basis data pemindaian di disk untuk tugas berisi jutaan berkas.
advanced-scan-hash-during = Hitung checksum saat memindai
advanced-scan-db-path = Lokasi basis data pemindaian
advanced-scan-retention-days = Hapus otomatis pemindaian selesai setelah (hari)
advanced-scan-max-keep = Maksimum basis data pemindaian yang disimpan

# Phase 19b — filesystem-snapshot source for locked files.
# A destination too long for Windows, and Windows' own long paths (2026-11-21).
settings-long-paths = Jalur yang terlalu panjang untuk Windows
settings-long-paths-keep = Biarkan tetap panjang
settings-long-paths-shorten = Pendekkan nama file agar muat
settings-long-paths-skip = Lewati file dan sebutkan alasannya
settings-long-paths-hint = Lebih dari 259 karakter. Freally menyalin jalur sepanjang apa pun; program yang tidak membaca jalur panjang (termasuk Explorer, kecuali jalur panjang Windows aktif) tidak dapat membukanya. Pemendekan mempertahankan awal nama dan ekstensinya.
settings-windows-long-paths = Jalur panjang Windows
settings-windows-long-paths-on = Aktif
settings-windows-long-paths-off = Nonaktif
settings-windows-long-paths-turn-on = Aktifkan…
settings-windows-long-paths-hint = Satu pengaturan untuk seluruh komputer: bila aktif, program yang membaca jalur panjang dapat membukanya. Windows meminta izin Anda sekali.
settings-windows-long-paths-failed = Jalur panjang Windows tidak diaktifkan: { $error }
settings-on-locked = Saat sebuah berkas terkunci
settings-on-locked-ask = Tanya pertama kali
settings-on-locked-retry = Coba ulang sebentar, lalu munculkan galat
settings-on-locked-skip = Lewati berkas yang terkunci
settings-on-locked-snapshot = Gunakan snapshot sistem berkas
settings-on-locked-hint = Hilangkan galat "berkas sedang digunakan oleh proses lain". Freally File Manager membuat snapshot volume sumber (VSS di Windows, ZFS/Btrfs di Linux, APFS di macOS) dan membaca dari salinan snapshot.
settings-conflict-profiles-heading = Profil konflik
settings-conflict-profiles-hint = Profil yang disimpan dari dialog konflik menjawab bentrokan dengan aturannya. Profil yang dipilih di sini berlaku untuk setiap tugas baru.
settings-conflict-profiles-none = Tidak ada: tanyakan setiap bentrokan
settings-conflict-profiles-empty = Belum ada profil tersimpan. Simpan satu dari dialog konflik.
settings-conflict-profiles-delete = Hapus profil { $name }
settings-conflict-profiles-delete-confirm = Hapus profil konflik “{ $name }”?
snapshot-prompt-title = Berkas ini sedang digunakan oleh proses lain
snapshot-prompt-body = Program lain membuka { $path } untuk penulisan eksklusif. Pilih cara Freally File Manager menangani berkas ini dan yang serupa di volume yang sama.
snapshot-source-active = 📷 Membaca dari snapshot { $kind } pada { $volume }
snapshot-create-failed = Tidak dapat membuat snapshot volume sumber
snapshot-vss-needs-elevation = Membaca dari snapshot VSS memerlukan izin Administrator. Freally File Manager akan meminta Anda mengizinkannya.
snapshot-cleanup-failed = Helper snapshot melaporkan kegagalan pembersihan — salinan bayangan sisa mungkin masih ada di volume.

# Phase 20 — durable resume journal.
resume-prompt-title = Lanjutkan transfer sebelumnya?
resume-prompt-body = Freally File Manager mendeteksi { $count } transfer yang belum selesai dari sesi sebelumnya. Pilih tindakan untuk masing-masing.
resume-prompt-resume = Lanjutkan
resume-prompt-resume-all = Lanjutkan semua
resume-discard-one = Jangan lanjutkan
resume-discard-all = Buang semua
resume-aborted-hash-mismatch = { $offset } bita pertama di tujuan tidak cocok dengan sumber — memulai ulang dari awal.
settings-auto-resume = Lanjutkan otomatis tugas yang terganggu tanpa bertanya
settings-auto-resume-hint = Lewati prompt lanjutan saat memulai dan diam-diam mengantrekan ulang setiap tugas yang belum selesai. Mati secara default.

# Phase 21 — bandwidth shaping (GCRA token bucket + schedule + auto-throttle).
settings-tab-network = Jaringan
settings-network-hint = Batasi laju transfer agar sisa jaringan tetap dapat digunakan. Terapkan secara global, ikuti jadwal harian, atau bereaksi otomatis terhadap Wi-Fi terukur / baterai / koneksi seluler.
settings-network-mode = Batas bandwidth
settings-network-mode-off = Mati (tanpa batas)
settings-network-mode-fixed = Nilai tetap
settings-network-mode-schedule = Gunakan jadwal
settings-network-cap-mbps = Batas (MB/d)
settings-network-schedule = Jadwal (format rclone)
settings-network-schedule-hint = Batas HH:MM,laju dipisah spasi ditambah aturan hari Mon-Fri,laju opsional. Laju: 512k, 10M, 2G, off, unlimited. Contoh: 08:00,512k 18:00,10M Sat-Sun,unlimited.
settings-network-schedule-valid = { $count } aturan terbaca.
settings-network-schedule-invalid = Belum menjadi jadwal: { $error }
settings-network-auto-header = Throttle otomatis
settings-network-auto-metered = Pada Wi-Fi terukur
settings-network-auto-battery = Pada baterai
settings-network-auto-cellular = Pada seluler
settings-network-auto-unchanged = Jangan timpa
settings-network-auto-pause = Jeda transfer
settings-network-auto-cap = Batasi ke nilai tetap
shape-badge-paused = dijeda
shape-badge-tooltip = Batas bandwidth aktif — klik untuk membuka Pengaturan → Jaringan
shape-badge-source-schedule = terjadwal
shape-badge-source-metered = terukur
shape-badge-source-battery = pada baterai
shape-badge-source-cellular = seluler
shape-badge-source-settings = aktif
shape-error-schedule-invalid = Format jadwal tidak valid: { $message }

# Phase 22 — aggregate conflict dialog v2 (thumbnails, per-pattern
# rules, and reusable conflict profiles). Every key below is user-
# visible text in the `ConflictBatchModal.svelte` component.
conflict-batch-title = { $count } konflik berkas di { $jobname }
conflict-batch-state-pending = Tertunda
conflict-batch-state-resolved = Teratasi
conflict-batch-action-overwrite = Timpa
conflict-batch-action-skip = Lewati
conflict-batch-action-keep-both = Simpan keduanya
conflict-batch-action-newer-wins = Yang lebih baru menang
conflict-batch-action-larger-wins = Yang lebih besar menang
conflict-batch-bulk-apply-selected = Terapkan ke yang dipilih
conflict-batch-bulk-apply-extension = Terapkan ke semua ekstensi ini
conflict-batch-bulk-apply-glob = Terapkan ke glob yang cocok…
conflict-batch-bulk-apply-remaining = Terapkan ke semua sisanya
conflict-batch-bulk-glob-placeholder = mis. **/*.tmp
conflict-batch-save-profile = Simpan aturan ini sebagai profil…
conflict-batch-profile-placeholder = Nama profil
conflict-batch-matched-rule = lewat aturan '{ $rule }' → { $action }
conflict-batch-empty = Semua konflik teratasi
conflict-batch-source-vs-destination = Sumber vs. tujuan
conflict-batch-source-label = Sumber
conflict-batch-destination-label = Tujuan
conflict-batch-size-label = Ukuran
conflict-batch-modified-label = Diubah
conflict-batch-close = Tutup
conflict-batch-profile-saved = Profil konflik disimpan

# Phase 23 — sparse-file preservation. The toast fires once per
# destination volume when the filesystem can't preserve holes; the
# warning line is surfaced in the job detail drawer so the user knows
# the dst is larger on disk than the source was.
sparse-not-supported-title = Tujuan mengisi penuh berkas sparse
sparse-not-supported-body = { $dst_fs } tidak mendukung berkas sparse. Lubang pada sumber ditulis sebagai nol, sehingga tujuan lebih besar di disk.
# A move into a folder already there leaves the source folders it emptied (Apple's US 8,694,550; the owner's choice, 2026-12-07).
move-folders-kept = Folder sumber yang dikosongkan dibiarkan di tempatnya: { $count }, di { $path }. Hapus jika sudah tidak diperlukan.
sparse-warning-densified = Tata letak sparse dipertahankan: hanya extent teralokasi yang disalin.
sparse-warning-mismatch = Ketidakcocokan tata letak sparse — tujuan mungkin lebih besar dari yang diharapkan.

# Phase 24 — security-metadata preservation. The Mark-of-the-Web
# (Zone.Identifier ADS) toggle is security-sensitive: turning it off
# lets a downloaded executable shed its SmartScreen / Office Protected
# View flag on copy, which is why the tooltip carries an explicit
# warning. AppleDouble fallback emits `._<filename>` sidecars on
# destination filesystems that can't hold the foreign metadata.
settings-preserve-security-metadata = Pertahankan metadata keamanan
settings-preserve-security-metadata-hint = Tangkap dan terapkan ulang aliran metadata out-of-band (NTFS ADS / xattr / POSIX ACL / konteks SELinux / kapabilitas berkas Linux / resource fork macOS) di setiap penyalinan.
settings-preserve-motw = Pertahankan Mark-of-the-Web (tanda diunduh-dari-internet)
settings-preserve-motw-hint = Penting untuk keamanan. SmartScreen dan Office Protected View memakai aliran ini untuk memperingatkan berkas yang diunduh dari internet. Menonaktifkannya membuat eksekutabel unduhan kehilangan penanda asalnya saat menyalin dan melewati pengaman sistem operasi.
settings-preserve-posix-acls = Pertahankan POSIX ACL dan atribut diperluas
settings-preserve-posix-acls-hint = Bawa xattr user.* / system.* / trusted.* dan daftar kontrol akses POSIX melintasi penyalinan.
settings-preserve-selinux = Pertahankan konteks SELinux
settings-preserve-selinux-hint = Bawa label security.selinux melintasi penyalinan agar daemon yang berjalan di bawah kebijakan MAC tetap dapat mengakses berkas.
settings-preserve-resource-forks = Pertahankan resource fork macOS dan info Finder
settings-preserve-resource-forks-hint = Bawa resource fork warisan dan FinderInfo (tag warna, metadata Carbon) melintasi penyalinan.
settings-appledouble-fallback = Gunakan sidecar AppleDouble pada sistem berkas yang tidak kompatibel
meta-translated-to-appledouble = Metadata asing disimpan dalam sidecar AppleDouble (._{ $ext })

# Phase 25 — two-way sync with vector-clock conflict detection.
# The drawer lists configured sync pairs; each pair runs an
# independent reconciliation round against a per-pair `.freally-sync.db`
# state store. Concurrent edits from a common ancestor surface as
# conflicts rather than silent overwrites; the losing side's content
# is preserved as `name.sync-conflict-YYYYMMDD-HHMMSS-<host>.ext`.
footer-sync = Sinkron
sync-drawer-title = Sinkronisasi dua arah
sync-drawer-hint = Jaga dua folder tetap sinkron tanpa penimpaan diam-diam. Suntingan bersamaan muncul sebagai konflik yang dapat Anda selesaikan.
sync-add-pair = Tambah pasangan
sync-add-cancel = Batal
sync-refresh = Segarkan
sync-add-save = Simpan pasangan
sync-add-saving = Menyimpan…
sync-add-missing-fields = Label, jalur kiri, dan jalur kanan semuanya wajib diisi.
sync-remove-confirm = Hapus pasangan sinkron ini? Basis data status dipertahankan; folder tidak tersentuh.
sync-field-label = Label
sync-field-label-placeholder = mis. Dokumen ↔ NAS
sync-field-left = Folder kiri
sync-field-left-placeholder = Pilih atau tempel jalur absolut
sync-field-right = Folder kanan
sync-field-right-placeholder = Pilih atau tempel jalur absolut
sync-field-mode = Mode
sync-mode-two-way = Dua arah
sync-mode-mirror-left-to-right = Cermin (kiri → kanan)
sync-mode-mirror-right-to-left = Cermin (kanan → kiri)
sync-mode-contribute-left-to-right = Kontribusi (kiri → kanan, tanpa hapus)
sync-no-pairs = Belum ada pasangan sinkron yang dikonfigurasi. Klik "Tambah pasangan" untuk memulai.
sync-loading = Memuat pasangan yang dikonfigurasi…
sync-never-run = Belum pernah dijalankan
sync-running = Berjalan
sync-reading = Membaca folder…
sync-progress = { $done } dari { $total } berkas
sync-run-now = Jalankan sekarang
sync-cancel = Batal
sync-remove-pair = Hapus
sync-view-conflicts = Lihat konflik ({ $count })
sync-conflicts-heading = Konflik
sync-no-conflicts = Tidak ada konflik dari proses terakhir.
sync-winner = Pemenang
sync-side-left-to-right = kiri
sync-side-right-to-left = kanan
sync-conflict-kind-concurrent-write = Suntingan bersamaan
sync-conflict-kind-delete-edit = Hapus ↔ sunting
sync-conflict-kind-add-add = Kedua sisi menambahkan
sync-conflict-kind-corrupt-equal = Konten menyimpang tanpa penulisan baru
sync-resolve-keep-left = Simpan kiri
sync-resolve-keep-right = Simpan kanan
sync-resolve-keep-both = Simpan keduanya
sync-pause = Jeda
sync-resume = Lanjutkan
sync-engine-tri-tree = Mesin konflik tiga pohon
sync-engine-tri-tree-hint = Memutuskan setiap konflik dari kedua sisi dan keadaan bersama terakhirnya. Berlaku sejak jalannya berikutnya setiap pasangan.
sync-error-prefix = Galat sinkron

# Phase 26 — real-time mirror watcher. "Live mirror" starts a
# filesystem watcher on the pair's left side; every debounced event
# triggers a re-sync. The watcher filters vim swap files / Office
# lock files / atomic-save temp names so one logical save becomes
# exactly one sync round.
live-mirror-start = Mulai cermin langsung
live-mirror-stop = Hentikan cermin langsung
live-mirror-watching = Memantau
live-mirror-toggle-hint = Sinkronkan ulang otomatis pada setiap perubahan sistem berkas yang terdeteksi. Satu utas latar per pasangan aktif.
watch-event-prefix = Perubahan berkas
watch-overflow-recovered = Buffer pemantau meluap; enumerasi ulang untuk memulihkan

# Phase 27 — content-defined chunk store. Enables delta-resume (a
# retry only re-writes chunks that actually changed) and same-job
# dedup (files sharing content blocks store those blocks once). The
# store is disk-backed under `<data-dir>/chunks/` by default and is
# the foundation for the Phase 49–51 moonshot repository phases.
chunk-store-section = Penyimpanan chunk
chunk-store-enable = Aktifkan penyimpanan chunk (delta-resume dan dedup)
chunk-store-enable-hint = Memecah setiap berkas tersalin menurut konten (FastCDC) dan menyimpan chunk dengan pengalamatan konten. Percobaan ulang hanya menulis ulang chunk yang berubah; berkas dengan konten bersama otomatis ter-dedup.
chunk-store-location = Lokasi penyimpanan chunk
chunk-store-max-size = Ukuran maksimum penyimpanan chunk
chunk-store-prune = Pangkas chunk yang lebih lama dari (hari)
chunk-store-savings = Hemat { $gib } GiB lewat dedup chunk
chunk-store-disk-usage = Memakai { $size } di { $chunks } chunk

# Phase 28 — tray-resident Drop Stack. The stack is a persistent list
# of paths gathered from multiple sources (Explorer drag, main-window
# context menu, CLI, drag onto the Drop Stack window) that the user
# can dispatch to a destination in one go.
dropstack-window-title = Drop Stack
dropstack-tray-open = Drop Stack
tray-show = Tampilkan
tray-quit = Keluar
dropstack-empty-title = Drop Stack kosong
dropstack-empty-hint = Seret berkas ke sini dari Explorer untuk menambahkannya.
dropstack-add-to-stack = Tambah ke Drop Stack
dropstack-copy-all-to = Salin semua ke…
dropstack-move-all-to = Pindahkan semua ke…
dropstack-clear = Bersihkan tumpukan
dropstack-remove-row = Hapus dari tumpukan
dropstack-path-missing-toast = { $path } dijatuhkan — berkas tidak ada lagi.
dropstack-always-on-top = Jaga Drop Stack selalu di atas
dropstack-show-tray-icon = Tampilkan ikon baki Freally File Manager
dropstack-open-on-start = Buka Drop Stack otomatis saat aplikasi dimulai
dropstack-count = { $count } jalur

# Phase 29 — spring-loaded folders + native DnD polish. The Settings
# → General tab carries the knobs; DropTarget / DestinationPicker
# Svelte components use the dropzone-* keys at runtime.
settings-dnd-heading = Seret dan jatuhkan
settings-dnd-spring-load = Buka folder otomatis saat menyeret
settings-dnd-spring-delay = Jeda buka otomatis (md)
settings-dnd-thumbnails = Tampilkan thumbnail seret
settings-dnd-invalid-highlight = Sorot target jatuh yang tidak valid
dropzone-invalid-title = Bukan target jatuh yang valid
dropzone-invalid-readonly = Tujuan hanya-baca
dropzone-picker-title = Pilih tujuan
dropzone-picker-up = Naik
dropzone-picker-path = Jalur saat ini
dropzone-picker-root = Akar
dropzone-picker-use-this = Gunakan folder ini
dropzone-picker-empty = Tidak ada subfolder
dropzone-picker-cancel = Batal

# Phase 30 — cross-platform path translation. Settings → Transfer
# exposes these under a "Cross-platform compatibility" subsection.
translate-heading = Kompatibilitas lintas platform
translate-unicode-label = Normalisasi Unicode
translate-unicode-auto = Deteksi tujuan otomatis
translate-unicode-windows = NFC (Windows / Linux)
translate-unicode-macos = Biarkan apa adanya (macOS / APFS)
translate-line-endings-label = Terjemahkan akhir baris untuk berkas teks
translate-line-endings-allowlist = Ekstensi berkas teks
reserved-name-label = Penanganan nama cadangan Windows
reserved-name-suffix = Tambahkan "_" (CON.txt → CON_.txt)
reserved-name-reject = Tolak dan peringatkan
long-path-label = Gunakan awalan jalur panjang Windows (\\?\) saat lebih dari 260 karakter
long-path-hint = Beberapa berbagi jaringan dan alat lawas tidak menghormati ruang nama \\?\.

# Phase 31 — power-aware copying. Settings → Power & State tab + the
# header badge that renders "⏸ Paused — Zoom call detected" when the
# runner's power subscriber has paused or capped due to a policy match.
power-heading = Daya & Status
power-enabled = Aktifkan aturan sadar-daya
power-battery-label = Pada baterai
power-metered-label = Pada Wi-Fi terukur
power-cellular-label = Pada seluler
power-presentation-label = Saat presentasi (Zoom / Teams / Keynote)
power-fullscreen-label = Saat sebuah aplikasi layar penuh
power-thermal-label = Saat CPU melakukan thermal-throttling
power-rule-continue = Lanjutkan dengan kecepatan penuh
power-rule-pause = Jeda semua tugas
power-rule-cap = Batasi bandwidth
power-rule-cap-percent = Batasi ke persentase dari laju saat ini
power-reason-on-battery = pada baterai
power-reason-metered-network = jaringan terukur
power-reason-cellular-network = jaringan seluler
power-reason-presenting = mode presentasi
power-reason-fullscreen = aplikasi layar penuh
power-reason-thermal-throttling = CPU melakukan throttling

# Phase 31b — ambient power badge
# MT
power-badge-paused = Dijeda
power-badge-capped = Dibatasi
power-badge-tooltip = Kebijakan daya sedang membatasi transfer. Buka Pengaturan → Daya.


# Phase 32 — cloud backend matrix via OpenDAL. Settings → Remotes
# tab + the Add-backend wizard that writes one entry per remote into
# the keychain-backed credential store.
remote-heading = Backend jarak jauh
remote-add = Tambah backend
remote-list-empty = Tidak ada backend jarak jauh yang dikonfigurasi
remote-test = Uji koneksi
remote-test-success = Koneksi berhasil
remote-test-failed = Koneksi gagal
remote-remove = Hapus backend
remote-key = Kunci objek di { $name }
remote-key-placeholder = Kunci objek (folder/nama.ext)
remote-upload = Unggah berkas…
remote-download = Unduh…
remote-uploaded = { $key } terkirim ({ $size })
remote-downloaded = { $key } diambil ({ $size })
remote-transfers-running = { $count } transfer berjalan
remote-name-label = Nama tampilan
remote-kind-label = Jenis backend
remote-save = Simpan backend
remote-cancel = Batal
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
backend-local-fs = Sistem berkas lokal
cloud-config-bucket = Bucket
cloud-config-region = Wilayah
cloud-config-endpoint = URL endpoint
cloud-config-root = Jalur akar
cloud-error-invalid-config = Konfigurasi backend tidak valid
cloud-error-network = Galat jaringan saat menghubungi backend
cloud-error-not-found = Objek tidak ditemukan di jalur yang diminta
cloud-error-permission = Izin ditolak oleh backend jarak jauh
cloud-error-keychain = Akses keychain OS gagal
settings-tab-remotes = Jarak jauh
settings-tab-mobile = Seluler

# Phase 33 — mount Freally File Manager's chunk store + history archive as a
# read-only filesystem (FUSE / WinFsp). Surfaced by the History tab
# context menu's "Mount snapshot" action + the Settings → Advanced
# "Mount latest on launch" toggle.
mount-heading = Pasang snapshot
mount-action-mount = Pasang snapshot
mount-action-unmount = Lepas pasang
mount-status-mounted = Terpasang di { $path }
mount-error-unsafe-mountpoint = Jalur titik pasang tidak aman
mount-error-mountpoint-not-empty = Titik pasang harus berupa direktori kosong
mount-error-backend-unavailable = Backend pemasangan tidak tersedia di sistem ini
mount-error-archive-read = Pembacaan arsip gagal
mount-picker-title = Pilih direktori titik pasang
mount-toast-mounted = Snapshot terpasang di { $path }
mount-toast-unmounted = Snapshot dilepas
mount-toast-failed = Pemasangan gagal: { $reason }
settings-mount-heading = Pasang snapshot
settings-mount-hint = Ekspos arsip riwayat sebagai sistem berkas hanya-baca. Fase 33b menyambungkan alur runner; backend kernel FUSE/WinFsp hadir di Fase 33c.
settings-mount-on-launch = Pasang snapshot terbaru saat diluncurkan
settings-mount-on-launch-path = Jalur titik pasang
settings-mount-on-launch-path-placeholder = mis. C:\Mounts\freally

# Phase 34 — enterprise-grade audit log export + WORM (write-once-read-
# many) tamper-resistance. Settings → Advanced → Audit log collects the
# format + destination + rotation + WORM toggle; runtime records job and
# file events into the tamper-evident chain-hashed sink.
settings-audit-heading = Log audit
settings-audit-hint = Log tahan-rusak hanya-tambah dari setiap peristiwa tugas dan berkas. Format meliputi CSV, JSON-lines, Syslog RFC 5424, ArcSight CEF, dan QRadar LEEF.
settings-audit-enable = Aktifkan pencatatan audit
settings-audit-format = Format log
settings-audit-format-json-lines = JSON lines (default yang disarankan)
settings-audit-format-csv = CSV (ramah lembar kerja)
settings-audit-format-syslog = Syslog (RFC 5424)
settings-audit-format-cef = CEF (ArcSight)
settings-audit-format-leef = LEEF 2.0 (IBM QRadar)
settings-audit-file-path = Jalur berkas log
settings-audit-file-path-placeholder = mis. C:\ProgramData\Freally\audit.log
settings-audit-max-size = Putar setelah (bita, 0 = tidak pernah)
settings-audit-worm = Aktifkan mode WORM (write-once-read-many)
settings-audit-worm-hint = Menerapkan flag hanya-tambah platform (Linux chattr +a, macOS chflags uappnd, atribut hanya-baca Windows) setelah setiap pembuatan atau pemutaran. Bahkan administrator harus secara eksplisit menghapus flag untuk memangkas log.
settings-audit-test-write = Uji tulis
settings-audit-verify-chain = Verifikasi rantai
settings-audit-verify-file = Verifikasi log lain…
settings-audit-status-writing = Menulis ke { $path } ({ $bytes } sejauh ini).
settings-audit-status-closed = Log tidak dapat dibuka, jadi tidak ada yang ditulis. Periksa jalurnya.
toast-audit-test-write-ok = Uji tulis log audit berhasil
toast-audit-verify-ok = Rantai audit terverifikasi utuh
toast-audit-verify-failed = Verifikasi rantai audit melaporkan ketidakcocokan

# Phase 35 — destination encryption via age (X25519 / passphrase /
# SSH) + on-the-fly zstd compression with a per-extension deny
# heuristic. Surfaced through Settings → Transfer → Encryption +
# Compression; engine short-circuits to the crypt pipeline when
# either stage is active.
settings-crypt-heading = Enkripsi & kompresi
settings-crypt-status-encrypting = Sesuai yang disimpan: salinan baru dienkripsi untuk { $count } penerima ({ $kinds }).
settings-crypt-status-not-encrypting = Sesuai yang disimpan: salinan baru tidak dienkripsi.
settings-crypt-status-compressing = Dikompresi pada level { $level }; { $skipped } jenis file yang sudah terkompresi dibiarkan.
settings-crypt-status-not-compressing = Tidak dikompresi.
settings-crypt-hint = Ubah isi berkas sebelum tiba di tujuan. Enkripsi memakai format age; kompresi memakai zstd dan dapat melewati media yang sudah terkompresi menurut ekstensi.
settings-crypt-encryption-mode = Enkripsi
settings-crypt-encryption-off = Mati
settings-crypt-encryption-passphrase = Frasa sandi (tanya saat penyalinan dimulai)
settings-crypt-encryption-recipients = Kunci penerima dari berkas
settings-crypt-encryption-hint = Frasa sandi hanya disimpan di memori selama penyalinan berlangsung. Berkas penerima mencantumkan satu kunci publik age1… atau ssh- per baris.
settings-crypt-recipients-file = Jalur berkas penerima
settings-crypt-recipients-file-placeholder = mis. C:\Users\me\recipients.txt
settings-crypt-compression-mode = Kompresi
settings-crypt-compression-off = Mati
settings-crypt-compression-always = Selalu
settings-crypt-compression-smart = Cerdas (lewati media yang sudah terkompresi)
settings-crypt-compression-hint = Mode cerdas melewati jpg, mp4, zip, 7z dan format serupa yang tidak diuntungkan oleh zstd. Mode selalu mengompresi setiap berkas pada tingkat yang dipilih.
settings-crypt-compression-level = Tingkat zstd (1-22)
settings-crypt-compression-level-hint = Angka lebih rendah lebih cepat; angka lebih tinggi mengompresi lebih kuat. Tingkat 3 menyamai default CLI zstd.
compress-footer-savings = 💾 { $original } → { $compressed } ({ $percent }% dihemat)
compress-savings-toast = Terkompresi { $percent }% ({ $bytes } dihemat)
crypt-toast-recipients-loaded = Memuat { $count } penerima enkripsi
crypt-toast-recipients-error = Gagal memuat penerima: { $reason }
crypt-toast-passphrase-required = Enkripsi memerlukan frasa sandi sebelum penyalinan dimulai
crypt-toast-passphrase-set = Frasa sandi enkripsi ditangkap
crypt-footer-encrypted-badge = 🔒 Terenkripsi (age)
crypt-footer-compressed-badge = 📦 Terkompresi (zstd)

# Phase 36 — freally CLI surface. Documented exit codes + the
# user-facing strings for plan/apply/verify/config. Help text stays
# in English (engineering accessibility) but error / info / status
# strings are localized so a localized desktop installation surfaces
# CLI errors in the same language as the GUI.
cli-help-tagline = Freally File Manager CLI — penyalinan, sinkronisasi, verifikasi, dan audit berkas byte-exact untuk pipeline CI/CD.
cli-help-exit-codes = Kode keluar: 0 berhasil, 1 galat, 2 tertunda, 3 tabrakan, 4 verify-fail, 5 net, 6 perm, 7 disk-full, 8 batal, 9 config.
cli-error-bad-args = copy/move memerlukan setidaknya satu sumber dan satu tujuan
cli-error-unknown-algo = Algoritma verifikasi tidak diketahui: { $algo }
cli-error-missing-spec = --spec diperlukan untuk plan/apply
cli-error-spec-parse = Gagal mengurai jobspec { $path }: { $reason }
cli-error-spec-empty-sources = Daftar sumber jobspec kosong
cli-info-shape-recorded = Bentuk bandwidth "{ $rate }" tercatat; penegakan disalurkan via freally-shape
cli-info-stub-deferred = { $command } disiapkan untuk penyambungan lanjutan Fase 36
cli-plan-summary = Rencana: { $actions } tindakan, { $bytes } bita; { $already_done } sudah pada tempatnya
cli-plan-pending = Rencana melaporkan tindakan tertunda; jalankan ulang dengan `apply` untuk mengeksekusi
cli-plan-already-done = Rencana melaporkan tidak ada yang perlu dilakukan (idempoten)
cli-apply-success = Apply selesai tanpa galat
cli-apply-failed = Apply selesai dengan satu galat atau lebih
cli-verify-ok = Verifikasi ok: { $algo } { $digest }
cli-verify-failed = Verifikasi GAGAL untuk { $path } ({ $algo })
cli-config-set = Atur { $key } = { $value }
cli-config-reset = Atur ulang { $key } ke default
cli-config-unknown-key = Kunci config tidak diketahui: { $key }
cli-completions-emitted = Penyelesaian shell untuk { $shell } dicetak ke stdout

# Phase 37 — desktop-side mobile companion. Settings → Mobile panel
# strings + the SAS-confirmation modal + push-notification toasts.
# The actual mobile UI lives in the Phase 37 follow-up Tauri Mobile
# target; the phone displays its own localized SAS prompt.
settings-mobile-heading = Pendamping seluler
settings-mobile-hint = Pasangkan iPhone atau ponsel Android untuk menelusuri riwayat, memulai profil tersimpan dan jobspec Fase 36, serta menerima notifikasi penyelesaian.
settings-mobile-pair-toggle = Izinkan pemasangan baru
settings-mobile-pair-active = Server pasangan aktif — pindai QR dengan aplikasi seluler Freally File Manager
settings-mobile-pair-connecting = A phone is connecting — comparing codes in a moment…
settings-mobile-pair-button = Mulai pemasangan
settings-mobile-revoke-button = Cabut
settings-mobile-no-pairings = Belum ada perangkat berpasangan
settings-mobile-pair-port = Port pengikatan (0 = pilih yang bebas)
pair-sas-prompt = Kedua layar harus menampilkan empat emoji yang sama. Ketuk Cocok jika sesuai.
pair-sas-confirm = Cocok
pair-sas-reject = Tidak cocok — batalkan
pair-toast-success = Berpasangan dengan { $device }
pair-toast-failed = Pemasangan gagal: { $reason }
push-toast-sent = Push terkirim ke { $device }
push-toast-failed = Push ke { $device } gagal: { $reason }

# Phase 38 — aggregate destination dedup + reflink fallback ladder.
# Settings → Transfer → Dedup panel + per-job-row badges (⚡
# Reflinked / 🔗 Hardlinked / 🧩 Chunk-shared / 📋 Copied) +
# pre-pass dedup-scan modal.
settings-dedup-heading = Dedup tujuan
settings-dedup-hint = Saat sumber dan tujuan berbagi volume, Freally File Manager dapat mengklona berkas di tingkat sistem berkas alih-alih menyalin bita. Reflink instan + aman; hardlink lebih cepat tetapi kedua nama berbagi keadaan.
settings-dedup-mode-auto = Tangga otomatis (reflink → hardlink → chunk → salin)
settings-dedup-mode-reflink-only = Reflink saja
settings-dedup-mode-hardlink-aggressive = Agresif (reflink + hardlink bahkan pada berkas yang dapat ditulis)
settings-dedup-mode-off = Dinonaktifkan (selalu salin bita)
settings-dedup-hardlink-policy = Kebijakan hardlink
settings-dedup-prescan = Pra-pindai pohon tujuan untuk konten duplikat
dedup-badge-reflinked = ⚡ Reflinked
dedup-badge-hardlinked = 🔗 Hardlinked
dedup-badge-chunk-shared = 🧩 Chunk-shared
dedup-badge-copied = 📋 Disalin
phase42-paranoid-verify-label = Verifikasi paranoid
phase42-paranoid-verify-hint = Membuang halaman cache tujuan dan membaca ulang dari disk untuk menangkap kebohongan write-cache dan korupsi diam-diam. Sekitar 50% lebih lambat dari verifikasi default; mati secara default.
phase42-sharing-violation-retries-label = Upaya coba ulang pada berkas sumber terkunci
phase42-sharing-violation-retries-hint = Berapa kali mencoba ulang saat proses lain memegang berkas sumber terbuka dengan kunci eksklusif. Backoff menggandakan tiap upaya (50 md / 100 md / 200 md secara default). Default 3, menyamai Robocopy /R:3.
phase42-cloud-placeholder-warning = { $name } adalah berkas OneDrive khusus-cloud. Menyalinnya akan memicu unduhan — hingga { $size } melalui koneksi jaringan Anda.
phase42-defender-exclusion-hint = Untuk throughput penyalinan maksimum, tambahkan folder tujuan ke pengecualian Microsoft Defender sebelum transfer massal. Lihat docs/PERFORMANCE_TUNING.md.

# Phase 39 — Browser-accessible recovery UI. Settings → Advanced
# exposes these strings; the recovery server itself renders askama
# templates that always read English — these eight keys are the
# Settings prose the user actually reads in their preferred locale.
settings-recovery-heading = UI web pemulihan
settings-recovery-hint = Halaman di peramban Anda untuk melihat riwayat salinan saat jendela ini tidak bisa dibuka. Halaman meminta tokennya.
settings-recovery-running = Berjalan di port { $port }.
settings-recovery-stopped = Tidak berjalan.
settings-recovery-rotate-confirm = Buat token baru? Tautan dan markah dengan token lama berhenti berfungsi.
settings-recovery-enable = Aktifkan UI web pemulihan
settings-recovery-bind-address = Alamat pengikatan
settings-recovery-port = Port (0 = pilih yang bebas)
settings-recovery-show-url = Tampilkan URL & token
settings-recovery-rotate-token = Putar token
settings-recovery-allow-non-loopback = Izinkan pengikatan non-loopback
settings-recovery-non-loopback-warning = PERINGATAN: mengaktifkan pengikatan non-loopback mengekspos UI pemulihan ke jaringan lokal Anda. Siapa pun yang mengetahui token dapat menelusuri riwayat salinan Anda. Lapisi dengan TLS atau reverse proxy jika LAN tidak tepercaya.

# Phase 40 — SMB compression negotiation + cloud-VM offload helper.
# 6 SMB keys (header badge + Settings prose) + 6 cloud-offload keys
# (Remotes tab wizard for cross-cloud copy templates).
smb-compress-badge = 🗜 Kompres SMB: { $algo }
smb-compress-badge-tooltip = Lalu lintas jaringan ke tujuan ini sedang dikompresi saat transit (SMB 3.1.1).
smb-compress-toast-saved = Hemat { $bytes } melalui jaringan
smb-compress-algo-unknown = algoritma tidak diketahui
settings-smb-compress-heading = Kompresi jaringan SMB
settings-smb-compress-hint = Otomatis menegosiasikan kompresi lalu lintas SMB 3.1.1 pada tujuan UNC. Keuntungan gratis di tautan lambat; diabaikan pada tujuan lokal.
cloud-offload-heading = Helper offload Cloud-VM
cloud-offload-hint = Saat menyalin langsung antara dua cloud, render templat penyebaran yang menjalankan penyalinan dari VM efemeral mungil di cloud — bita tidak pernah menyentuh jaringan laptop Anda.
cloud-offload-render-button = Render templat
cloud-offload-copy-clipboard = Salin ke papan klip
cloud-offload-template-format = Format templat
cloud-offload-self-destruct-warning = VM mati otomatis setelah { $minutes } menit — konfirmasi peran IAM + wilayah sebelum menyebarkan.

# Phase 41 — animated before/after tree-diff preview. The `Preview
# changes` modal renders the rolled-up plan before the engine starts
# work; 14 keys cover the title, the summary header / counts, the
# row-reason labels, and the two action buttons.
preview-modal-title = Pratinjau perubahan
preview-summary-header = Apa yang akan terjadi
preview-category-additions = { $count } penambahan
preview-category-replacements = { $count } penggantian
preview-category-skips = { $count } dilewati
preview-category-conflicts = { $count } konflik
preview-category-unchanged = { $count } tidak berubah
preview-bytes-to-transfer = { $bytes } untuk ditransfer
preview-reason-source-newer = Sumber lebih baru
preview-reason-dest-newer = Tujuan lebih baru — akan dilewati
preview-reason-content-different = Konten berbeda
preview-reason-identical = Identik dengan sumber
preview-button-run = Jalankan rencana
preview-button-reduce = Kurangi rencana saya…

# Phase 42 — perceptual-hash visual-similarity dedup. Eight keys cover
# the pre-copy "looks visually identical" warning + the Settings panel.
perceptual-warn-title = Tampak identik secara visual
perceptual-warn-body = { $name } di tujuan tampak cocok dengan gambar sumber. Tetap lanjutkan menyalin?
perceptual-warn-keep-both = Simpan keduanya
perceptual-warn-skip = Lewati berkas ini
perceptual-warn-overwrite = Tetap timpa
perceptual-settings-heading = Dedup kemiripan visual
perceptual-settings-hint = Deteksi gambar identik secara visual di tujuan sebelum ditimpa. Hash bersifat perseptual (mengenali gambar yang sama disimpan ulang dalam format berbeda), bukan byte-exact.
perceptual-settings-threshold-label = Ambang peringatan (lebih rendah = kecocokan lebih ketat)

# Phase 42 Part B — per-file rolling versions (Time Machine for any
# destination). 8 keys cover the version-list panel + retention picker.
version-list-heading = Versi sebelumnya
version-list-empty = Tidak ada versi terdahulu dari berkas ini
version-list-restore = Pulihkan versi ini
version-retention-heading = Simpan versi sebelumnya saat menimpa
version-retention-none = Simpan setiap versi selamanya
version-retention-last-n = Simpan { $n } versi terakhir
version-retention-older-than-days = Buang versi yang lebih lama dari { $days } hari
version-retention-gfs = Per jam { $h } · harian { $d } · mingguan { $w } · bulanan { $m }

# Phase 43 — forensic chain-of-custody manifests + BLAKE3 verified
# streaming. 14 keys cover the Settings → Provenance panel
# (heading, hint, toggles, TSA URL, signing-key management) plus
# the post-job manifest notification + the verify command's two
# headline result lines.
provenance-settings-heading = Rantai pengawasan forensik
provenance-settings-hint = Tanda tangani setiap tugas penyalinan dengan manifes BLAKE3 + ed25519. Peninjau dapat menghitung ulang hash pohon tujuan nanti dan membuktikan tidak ada bita yang berubah sejak penyalinan.
provenance-settings-enable-default = Tanda tangani setiap tugas baru secara default
provenance-settings-show-after-job = Tampilkan manifes setelah setiap tugas selesai
provenance-settings-tsa-url-label = URL otoritas stempel waktu RFC 3161 default
provenance-settings-tsa-url-hint = Opsional. Saat diatur, manifes membawa stempel waktu TSA gratis yang membuktikan bita ada pada titik waktu ini. Kosongkan untuk melewati.
provenance-settings-keys-heading = Kunci penanda tangan
provenance-settings-keys-generate = Buat kunci baru
provenance-settings-keys-import = Impor kunci…
provenance-settings-keys-export = Ekspor kunci publik…
provenance-job-completed-title = Manifes provenans disimpan
provenance-job-completed-body = { $count } berkas ditandatangani → { $path }
provenance-verify-clean = Manifes valid untuk { $count } berkas; tanda tangan { $sig }; akar merkle OK.
provenance-verify-tampered = Manifes TIDAK VALID — { $tampered } dirusak, { $missing } hilang.
# Roadmap 17.5t — the forensic tab, wired: its key, its manifests.
# MT
provenance-job-completed-unsigned-body = { $count } berkas dicatat, tanpa tanda tangan → { $path }
provenance-stamp-failed = Manifes ditulis tanpa stempel waktu: { $reason }
provenance-settings-keys-none = Belum ada kunci tanda tangan: manifes ditulis tanpa tanda tangan.
provenance-settings-keys-locked = Kunci penandatanganan drive ini disimpan di berkas kredensialnya: buka kuncinya di panel Cloud untuk menandatangani manifes.
provenance-settings-keys-replace-confirm = Ganti kunci tanda tangan? Manifes yang ditandatangani dengan kunci lama hanya dapat diverifikasi dengan kunci publiknya.
provenance-settings-keys-made = Kunci tanda tangan baru telah dibuat.
provenance-settings-keys-imported = Kunci tanda tangan telah diimpor.
provenance-settings-keys-exported = Kunci publik telah disimpan.

# Phase 44 — SSD-aware whole-drive sanitize (NVMe Sanitize / OPAL
# Crypto Erase) + the per-file shred refusal on copy-on-write
# filesystems. 16 keys cover the new "Drive sanitize" Settings
# subsection and the localized error messages.
sanitize-heading = Sanitasi aman seluruh drive
sanitize-hint = NVMe Sanitize, OPAL Crypto Erase, dan ATA Secure Erase menghapus drive flash di lapisan firmware dalam milidetik. Penimpaan per berkas tidak berarti pada flash — shred multi-lintasan hanya membakar NAND. Gunakan ini untuk pembersihan tuntas.
sanitize-pick-device = Pilih drive yang akan disanitasi
sanitize-mode-label = Metode sanitasi
sanitize-mode-nvme-format = NVMe Format (dengan secure erase)
sanitize-mode-nvme-sanitize-block = NVMe Sanitize — Block Erase (lambat, setiap sel)
sanitize-mode-nvme-sanitize-crypto = NVMe Sanitize — Crypto Erase (instan)
sanitize-mode-ata-secure-erase = ATA Secure Erase (SSD SATA lawas)
sanitize-mode-opal-crypto-erase = TCG OPAL Crypto Erase (Self-Encrypting Drives)
sanitize-mode-apfs-crypto-erase = APFS Crypto Erase (putar kunci FileVault, macOS saja)
sanitize-confirm-1 = Ini menghancurkan SETIAP bita di { $device }. Tidak ada pembatalan.
sanitize-confirm-2 = Saya memahami bahwa semua partisi, semua berkas, dan semua snapshot di { $device } akan tidak terbaca secara permanen.
sanitize-confirm-3 = Ketik nama model drive untuk melanjutkan: { $model }
sanitize-running = Menyanitasi { $device } ({ $mode }) — ini dapat memakan waktu dari milidetik (crypto erase) hingga puluhan menit (block erase). Jangan matikan daya.
sanitize-completed = Sanitasi selesai — { $device } sekarang kosong.
ssd-honest-shred-meaningless = Shred per berkas pada sistem berkas copy-on-write (Btrfs / ZFS / APFS) tidak dapat menjangkau blok yang mendasarinya. Gunakan sanitasi seluruh drive plus rotasi kunci enkripsi seluruh disk sebagai gantinya.
ssd-honest-advisory = Berkas ini berada di flash. Penimpaan per berkas menghabiskan keausan NAND dan TIDAK menjamin sel asli tidak dapat dipulihkan. Untuk data sensitif, sanitasi seluruh drive.

# Phase 44.1f post-review — placeholder toast for SanitizeTab
# buttons whose Tauri IPC has not yet landed.
sanitize-action-staged = Fase 44.1 — penyambungan IPC untuk tindakan ini hadir di commit lanjutan.

# Phase 45.3 — named-queue tab strip (Subfeature A). Tabs surface
# once the QueueRegistry holds at least one queue; the synthesised
# default tab keeps legacy single-queue jobs reachable.
queue-tab-default = Default
queue-tab-empty-state = Antrean tugas
queue-badge-tooltip = Tugas tertunda dan berjalan di antrean ini

# Phase 45.4 — drag-progress-merge (Subfeature B). Drag a queue tab
# onto another to merge their job lists. The default tab is neither
# draggable nor a drop target; only registry queues participate.
queue-drag-hint = Seret ke antrean lain untuk menggabungkan
queue-merge-confirm = Jatuhkan untuk menggabungkan
queue-merge-toast = Antrean digabungkan

# Phase 45.5 — F2-queue UX (Subfeature C). F2 toggles
# `auto_enqueue_next` so every fresh enqueue piles into the running
# queue rather than spawning a parallel one. Status pill renders in
# the Footer; pulsing dot renders on the running tab.
queue-f2-active-hint = Mode F2: setiap antrean baru masuk ke antrean ini
queue-f2-toggled-on = Mode antrean F2 AKTIF — antrean baru bergabung ke antrean berjalan
queue-f2-toggled-off = Mode antrean F2 NONAKTIF — antrean baru memunculkan antrean paralel
queue-f2-status-bar = Mode antrean F2: AKTIF

# Phase 45.6 — tray destination targets (Subfeature D). Pinned
# destinations appear in the OS tray menu; clicking one arms it as
# the active drop target so the next file drop bypasses the
# DropStagingDialog. Settings → General hosts the list editor.
tray-target-section-title = Tujuan baki
tray-target-section-hint = Tujuan yang disematkan muncul di menu baki. Klik salah satu untuk menjadikannya target jatuh berikutnya.
tray-target-empty = Belum ada tujuan baki yang disematkan.
tray-target-remove = Hapus
tray-target-add-label = Label
tray-target-add-path = Jalur atau URI backend
tray-target-add = Tambah
tray-target-armed-toast = Jatuhkan berkas berikutnya untuk mengirimnya ke { $label }
tray-target-active-pill = → { $label }

# Phase 45.7 follow-up — pinned-destination validation errors. The
# `queue_pin_destination` IPC returns these Fluent keys verbatim
# when input fails the IPC-boundary checks; the toast layer renders
# them via `t(...)` (Toast.svelte detects kebab-case-lowercase and
# routes through the locale table). Phase 17e's `err-path-escape` /
# `err-destination-empty` cover the path-traversal + empty cases for
# a routed job (`start_copy`); the keys below are pin-specific.
err-pinned-destination-label-empty = Label tujuan baki tidak boleh kosong.
err-pinned-destination-path-empty = Jalur tujuan baki tidak boleh kosong.
err-pinned-destination-label-too-long = Label tujuan baki terlalu panjang (maks 64 karakter).
err-pinned-destination-path-too-long = Jalur tujuan baki terlalu panjang (maks 1024 karakter).
err-pinned-destination-label-invalid = Label tujuan baki berisi karakter yang tidak diizinkan (baris baru, return, atau NUL).
err-pinned-destination-path-invalid = Jalur tujuan baki berisi karakter yang tidak diizinkan (baris baru, return, atau NUL).
err-pinned-destination-too-many = Anda telah mencapai batas 50 tujuan baki. Hapus satu untuk menambah yang lain.

# Phase 46.6 — Settings → Plugins tab. The IPC layer in
# `apps/freally-ui/src-tauri/src/plugin_commands.rs` enumerates the
# per-user plugin store under `<config_dir>/plugins/`; the
# `PluginsTab.svelte` component renders these strings against the
# returned manifest + grant state.
settings-tab-plugins = Plugin
plugin-heading = Plugin
plugin-hint = Plugin WASM tersandbox memperluas Freally File Manager dengan hook khusus. Setiap plugin berjalan di bawah batas CPU dan memori per panggilan dan hanya melihat kapabilitas host yang Anda berikan.
plugin-list-empty = Belum ada plugin terpasang.
plugin-enabled = Aktif
plugin-disabled = Nonaktif
plugin-hooks = Hook
plugin-capabilities = Kapabilitas
plugin-no-capabilities = (tidak ada)
plugin-directory = Lokasi
plugin-install-from-file = Pasang dari berkas…
plugin-install-from-url = Pasang dari URL…
plugin-url-wasm = URL WASM
plugin-url-manifest = URL manifes
plugin-url-hash = Hash BLAKE3
plugin-url-preview = Pratinjau
plugin-url-confirm = Konfirmasi pemasangan

# Phase 31b — power-policy settings (Power tab).
settings-tab-power = Daya
settings-power-hint = Batasi atau jeda penyalinan berdasarkan status daya: baterai, jaringan berkuota/seluler, saat presentasi/layar penuh, atau saat CPU throttling termal.
settings-power-enabled = Aktifkan pembatasan berbasis daya
settings-power-battery = Saat memakai baterai
settings-power-metered = Di jaringan berkuota
settings-power-cellular = Di jaringan seluler
settings-power-presentation = Saat presentasi
settings-power-fullscreen = Saat layar penuh
settings-power-thermal = Saat throttling termal
settings-power-continue = Lanjutkan
settings-power-pause = Jeda
err-server-not-implemented = Mode server belum tersedia.
err-webhook-not-implemented = Pengiriman webhook belum tersedia.

# Phase 47 — "why is this slow?" diagnostics (bottleneck badge + tooltip).
bottleneck-source-io = Sumber I/O
bottleneck-dest-io = Tujuan I/O
bottleneck-network = Jaringan
bottleneck-antivirus = Antivirus
bottleneck-cpu = CPU
bottleneck-thermal = Termal
bottleneck-unknown = Tidak diketahui
diag-aria = Hambatan: { $cause }
diag-tooltip = Dibatasi oleh { $cause } · { $rate }
diag-spark-aria = Throughput dalam satu menit terakhir
diag-keeping-up = Mengimbangi
diag-label = Diagnostik

# Phase 48 — server mode + observability (Settings → Server).
settings-tab-server = Server
server-hint = Jalankan Freally File Manager sebagai server berkas tanpa antarmuka. Pilih protokol yang akan diekspos, atur alamat dan folder yang akan dilayani, dan secara opsional wajibkan autentikasi.
server-protocols = Protokol
server-bind-addr = Alamat bind
server-root = Folder yang dilayani
server-readonly = Hanya-baca (tolak unggahan dan penghapusan)
server-auth-mode = Autentikasi
server-auth-none = Tidak ada
server-auth-bearer = Token Bearer
server-auth-basic = Dasar (nama pengguna + kata sandi)
server-auth-token = Token
server-auth-user = Nama pengguna
server-auth-password = Kata sandi
otel-endpoint = Endpoint OpenTelemetry
webhook-section = Webhook
webhook-url = URL webhook
webhook-add = Tambah webhook
webhook-remove = Hapus
webhook-empty = Tidak ada webhook yang dikonfigurasi.
webhook-pushover-token = Token Pushover
webhook-pushover-user = Pengguna Pushover
server-start = Mulai server
server-stop = Hentikan server
server-status-running = Berjalan di { $addr }
server-status-stopped = Dihentikan
server-metrics-url = Metrik
err-server-no-protocols = Pilih setidaknya satu protokol sebelum memulai server.
err-server-bind = Tidak dapat mengikat alamat server. Mungkin sudah digunakan.

# Laci Pustaka (Phase 49) — tampilan repositori beralamat konten terpadu.
footer-library = Pustaka
library-title = Pustaka
library-loading = Memuat repositori…
library-unavailable = Repositori tidak tersedia
library-tab-live = Langsung
library-tab-snapshots = Snapshot
library-hero-savings = Menyajikan { $effective } efektif · { $pct } dihemat
library-hero-empty = { $chunks } chunk tersimpan — belum ada snapshot
library-stat-stored = Tersimpan di disk
library-stat-effective = Data efektif
library-stat-snapshots = Snapshot
library-stat-chunks = Chunk unik
library-snapshot-empty = Belum ada snapshot
library-snapshot-files = { $n } berkas
repo-kind-copy = Salin
repo-kind-sync = Sinkron
repo-kind-version = Versi
repo-kind-backup = Cadangan
# Phase 49o — snapshot diff / compare.
library-tab-compare = Bandingkan
repo-change-added = Ditambahkan
repo-change-removed = Dihapus
repo-change-modified = Diubah
repo-change-unchanged = Tidak ada perubahan
repo-diff-summary = { $added } ditambahkan · { $removed } dihapus · { $modified } diubah
repo-diff-bytes-added = { $bytes } baru
repo-diff-pick-two = Pilih dua snapshot untuk dibandingkan
# Phase 49r — statistics / reports.
library-tab-reports = Laporan
report-growth-title = Pertumbuhan penyimpanan
report-by-kind-title = Menurut jenis
report-top-files-title = File teratas
report-dedup-ratio = { $pct }% terdeduplikasi
report-export = Ekspor laporan
report-exported = Laporan disimpan ke { $path }
report-file-versions = { $n } versi
# Phase 49p — pinning / prune.
repo-pin = Sematkan
repo-unpin = Lepas sematan
repo-pinned-badge = Tersemat
repo-prune-title = Pangkas
repo-prune-keep-last = Simpan terbaru
repo-prune-removed = { $n } snapshot dipangkas
repo-prune-none = Tidak ada yang dipangkas

# Phase 49c — sumber cadangan.
library-tab-sources = Sumber
backup-add-source = Tambah sumber…
backup-source-path-ph = Folder untuk dicadangkan…
backup-exclude-ph = Glob pengecualian (dipisahkan koma)
backup-now = Cadangkan sekarang
backup-remove = Hapus
backup-edit-name = Nama sumber
backup-edit-excludes = Kecualikan (pola, dipisah koma)
backup-empty = Belum ada sumber cadangan
backup-never-run = Belum pernah dicadangkan
backup-last-run = Pencadangan terakhir { $when }
backup-running = Mencadangkan… { $files } berkas
backup-toast-started = Mencadangkan { $label }…
backup-toast-completed = { $label } dicadangkan: { $files } berkas
backup-toast-failed = Pencadangan { $label } gagal: { $reason }
# Phase 49e — per-source retention + prune.
backup-retention = Retensi
backup-retention-keep-all = Simpan semua
backup-retention-last = Simpan { $n } terakhir
backup-retention-days = Lebih lama dari { $days } hari
backup-retention-gfs = Rotasi GFS
backup-prune-now = Pangkas sekarang
backup-prune-none = Tidak ada yang dipangkas
backup-prune-confirm = Pangkas { $count } snapshot sumber ini sesuai retensinya? Ruangnya dibebaskan oleh Ambil kembali ruang.
backup-prune-result = { $removed } snapshot dihapus · { $bytes } dipulihkan
# Phase 49f — per-source scheduling.
backup-schedule = Jadwal
backup-schedule-manual = Manual
backup-schedule-hourly = Setiap jam
backup-schedule-daily = Harian
backup-schedule-weekly = Mingguan
backup-next-run = Eksekusi berikutnya { $when }
backup-not-scheduled = Tidak dijadwalkan
# Phase 49g — source filters.
backup-include-ph = Sertakan glob (dipisah koma)
backup-skip-hidden = Lewati tersembunyi
# Phase 49q — notifications.
notify-title = Notifikasi
notify-on-success = Saat berhasil
notify-on-failure = Saat gagal
notify-test = Kirim tes
notify-test-sent = Tes dikirim ke { $n } tujuan

# Phase 49d — penjelajah pemulihan.
restore-browse = Pulihkan…
restore-title = Pulihkan dari snapshot
restore-select-all = Pilih semua
restore-dest = Pulihkan ke
restore-confirm = Pulihkan { $n } berkas
restore-empty = Snapshot ini tidak memiliki berkas
restore-conflict-body = { $count } berkas terpilih sudah ada di tujuan.
restore-conflict-overwrite = Timpa
restore-conflict-skip = Lewati yang ada
restore-conflict-keep-both = Simpan keduanya
restore-toast-done = { $restored } dipulihkan, { $skipped } dilewati
restore-toast-failed = Pemulihan gagal: { $reason }
snapshot-forget = Lupakan

# Phase 49p — inline snapshot metadata editing
# MT
snapshot-field-label = Nama
snapshot-field-description = Deskripsi
snapshot-field-tags = Tag (dipisahkan koma)

snapshot-forget-toast = Snapshot dilupakan — jalankan Klaim ulang ruang untuk membebaskannya
library-reclaim = Klaim ulang ruang
# Phase 49i — full compaction.
library-compact = Pemadatan penuh
library-compact-started = Pemadatan dimulai — lihat Tugas
# Phase 49h — compression.
library-stat-compression = Dihemat oleh kompresi
storage-compression = Kompresi
storage-compression-off = Mati
storage-compression-auto = Otomatis (lewati yang tidak dapat dikompresi)
storage-compression-always = Selalu
storage-compression-restart = Berlaku saat peluncuran berikutnya
# Phase 49j — tasks & progress center.
footer-tasks = Tugas
tasks-title = Tugas
tasks-empty = Belum ada tugas
tasks-running = Berjalan
tasks-recent = Terbaru
tasks-cancel = Batal
task-state-running = Berjalan
task-state-completed = Selesai
task-state-failed = Gagal
task-state-cancelled = Dibatalkan
# Phase 49k — repository setup/connect wizard.
repo-wizard-title = Hubungkan repositori
repo-wizard-create-tab = Buat baru
repo-wizard-connect-tab = Hubungkan yang ada
repo-field-name = Nama
repo-field-path = Lokasi
repo-field-password = Frasa sandi (opsional)
repo-action-create = Buat
repo-action-connect = Hubungkan
repo-action-browse = Telusuri…
repo-switcher-label = Repositori
repo-action-forget = Lupakan
repo-action-change-pass = Ubah frasa sandi…

# Phase 50i — repository access key slots
# MT
repo-keys-title = Kunci akses
repo-keys-empty = Repositori ini tidak memiliki kunci frasa sandi.
repo-key-label = Label
repo-key-password = Kata sandi baru
repo-key-auth = Kata sandi saat ini
repo-action-add-key = Tambah kunci
repo-action-remove-key = Cabut
repo-action-recovery = Buat kunci pemulihan

# Phase 50h — repository replication (3-2-1)
# MT
repo-action-replicate = Replikasi ke…

# Phase 50g — per-repository pack storage backend
# MT
repo-remote-label = Penyimpanan pack
repo-remote-local = Disk lokal
repo-remote-restart = Perubahan berlaku saat aplikasi dijalankan berikutnya.
repo-remote-unknown = Remote itu belum dikonfigurasi.
repo-remote-not-empty = Repositori ini sudah berisi data. Penyimpanan paket hanya dapat dipilih selagi masih kosong — gunakan Replikasi untuk menyalin ke repositori baru.

repo-replicate-done = Direplikasi: { $copied } snapshot disalin, { $skipped } sudah ada
repo-replicate-same-path = Tujuan sama dengan repositori sumber.
repo-replicate-password = Frasa sandi tujuan (jika ada)

repo-recovery-once = Simpan sekarang — hanya ditampilkan sekali:

repo-password-old = Frasa sandi saat ini
repo-password-new = Frasa sandi baru
repo-error-exists = Sudah ada repositori di lokasi ini
repo-error-not-found = Tidak ada repositori yang ditemukan di lokasi ini
repo-error-bad-pass = Frasa sandi salah
repo-note-no-encryption = Frasa sandi hanya mengatur akses; enkripsi data tersimpan akan hadir di rilis berikutnya
repo-confirm-forget = Hapus "{ $name }" dari daftar? Data Anda tetap ada di disk.
repo-toast-created = Repositori "{ $name }" dibuat
repo-toast-connected = Terhubung ke "{ $name }"
repo-toast-pass-changed = Frasa sandi diperbarui
# Phase 49l — Sources dashboard.
library-tab-overview = Ikhtisar
library-source-empty = Belum ada sumber
library-source-unknown = (sumber tidak ditentukan)
library-source-snapshots = { $n } snapshot
library-source-latest = Terbaru { $when }
# Phase 49n — verify & repair.
repo-action-verify = Verifikasi
repo-action-verify-deep = Verifikasi (baca semua data)
repo-action-repair = Perbaiki…
repo-verify-clean = { $files } berkas / { $chunks } potongan diverifikasi — tidak ada kerusakan
repo-verify-damaged = { $missing } hilang, { $corrupt } potongan rusak
repo-repair-confirm = Hapus { $n } snapshot yang tidak dapat dipulihkan lagi?
repo-repair-removed = { $n } snapshot rusak dihapus
repo-repair-none = Tidak ada yang perlu diperbaiki — repositori bersih
repo-gc-done = { $bytes } diklaim ulang ({ $chunks } potongan)
restore-toast-partial = { $restored } dipulihkan, { $skipped } dilewati, { $failed } gagal

# More Freally apps (embedded Central panel) — host chrome
# First-run EULA acceptance gate.
eula-title = Perjanjian Lisensi Pengguna Akhir
eula-version = Versi { $version }
eula-intro = Harap tinjau perjanjian di bawah ini. Anda harus menyetujuinya sebelum menggunakan Freally File Manager.
eula-scroll-hint = Gulir sampai akhir untuk mengaktifkan "Saya Setuju".
eula-thanks = Terima kasih telah membaca.
eula-agree = Saya Setuju
eula-decline = Tolak & Keluar
eula-error = Tidak dapat menyimpan persetujuan: { $error }

# FFM-M01 — Explorer copy-verb takeover.
settings-intercept-copy-unsupported = Intersepsi salinan hanya tersedia di Windows.
settings-intercept-copy-needs-menu = Aktifkan dulu integrasi menu konteks — penangan salin harus terdaftar sebelum intersepsi dapat mengambil alih.
settings-revert-copy-handler = Kembalikan ke penangan salin Windows
toast-copy-handler-reverted = Dikembalikan ke penangan salin Windows
settings-context-menu-hint = Mendaftarkan atau menghapus menu klik kanan dan penangan salin Freally di OS (per pengguna, tanpa admin).
paste-chooser-title = Salin & Tempel
first-run-copy-later = Freally dimulai bersama Windows agar dapat menangkapnya. Anda dapat mengubahnya nanti di Pengaturan → Shell.
first-run-copy-ask-hint = Pilih Windows Explorer atau Freally File Manager untuk setiap tempel
first-run-copy-ask = Tanyakan setiap kali
first-run-copy-freally-hint = Jadikan penangan salin bawaan: setiap tempel dan seret disalin dengan Freally
first-run-copy-freally = Freally File Manager
first-run-copy-lead = Saat Anda menempel atau menyeret file di Windows Explorer:
first-run-copy-title = Siapa yang menyalin file di Explorer?
paste-chooser-moving = Memindahkan { $count } item ke
paste-chooser-copying = Menyalin { $count } item ke
paste-chooser-close = Tutup
paste-chooser-files = { $count } berkas — pilih tujuan
paste-chooser-system-copy = Windows Explorer
paste-chooser-system-move = Windows Explorer
paste-chooser-system-hint = Salinan milik Windows sendiri
paste-chooser-freally-copy = Freally File Manager
paste-chooser-freally-move = Freally File Manager
paste-chooser-freally-hint = Transfer terverifikasi byte demi byte
settings-paste-engine = Penangan salin (tempel dan seret di Explorer)
settings-paste-engine-ask = Tanyakan setiap kali
settings-paste-engine-freally = Freally File Manager (penangan salin bawaan)
settings-paste-engine-windows = Windows Explorer
settings-paste-engine-hint = Siapa yang menyalin apa yang Anda tempel atau seret di Windows Explorer.
toast-system-paste-done = { $items } item ditempel

# FFM-M02 — transactional undo.
undo-title-copy = Urungkan salin — hapus berkas yang disalin?
undo-title-move = Urungkan pindah — kembalikan berkas?
undo-summary = { $ready } dari { $total } item dapat diurungkan; sisanya berubah, hilang, atau konflik.
undo-action-trash = Ke tempat sampah
undo-action-move-back = Kembalikan
undo-status-ready = Siap
undo-status-skip-missing = Hilang — dilewati
undo-status-skip-changed = Berubah — dilewati
undo-status-conflict = Jalur asal terpakai
undo-cancel = Batal
undo-confirm = Urungkan { $count } item
toast-undo-done = Pengurungan selesai: { $done } selesai, { $skipped } dilewati, { $failed } gagal
toast-undo-nothing = Tidak ada yang bisa diurungkan
history-undo = Urungkan
history-undo-hint = Membalik pekerjaan ini: berkas yang disalin masuk tempat sampah, yang dipindah kembali ke lokasi asal

# FFM-M03 — trash-aware delete.
menu-trash-source = Hapus sumber ke tempat sampah
trash-confirm = Kirim ke tempat sampah?
{ $path }
toast-trash-done = Dipindahkan ke tempat sampah: { $trashed } item, { $failed } gagal
settings-safety-confirm-trash = Konfirmasi sebelum menghapus ke tempat sampah
settings-safety-move-to-trash = Kirim berkas sumber yang dipindah ke tempat sampah
settings-safety-move-to-trash-hint = Saat memindahkan, kirim sumber ke tempat sampah alih-alih menghapusnya — pemindahan yang dapat dipulihkan.

# FFM-M04/M05 — eject + keep-awake.
menu-eject-destination = Keluarkan volume tujuan
toast-eject-done = Volume dikeluarkan — aman dicabut
toast-eject-failed = Tidak dapat mengeluarkan: { $error }
settings-power-keep-awake = Jaga komputer tetap aktif saat tugas berjalan
settings-power-keep-awake-hint = Menahan kunci sistem (tanpa tidur, tanpa screensaver) selama ada tugas yang menyalin.

# FFM-M06 — content-aware collision policies.
collision-policy-skip-identical-else-overwrite = Timpa hanya jika isinya berbeda
collision-policy-skip-identical-else-prompt = Lewati jika identik, jika tidak tanyakan

# FFM-M07 — failed-file ledger + retry.
history-retry-failed = Coba lagi yang gagal
history-retry-failed-hint = Salin ulang hanya berkas yang gagal di tugas ini
history-export-failed = Ekspor yang gagal
history-export-failed-hint = Simpan daftar berkas gagal sebagai CSV / TXT / JSON
toast-retry-failed-none = Tidak ada berkas gagal untuk dicoba lagi
toast-retry-failed-queued = { $count } berkas gagal diantre ulang
toast-failed-exported = Daftar gagal diekspor

# FFM-M08 — checksum sidecars.
menu-create-checksums = Buat checksum (SHA-256)
toast-checksums-created = Checksum ditulis untuk { $files } berkas
sidecar-verify-clean-title = Semua berkas terverifikasi
sidecar-verify-bad-title = Verifikasi checksum gagal
sidecar-verify-summary = { $ok } OK, { $failed } gagal, { $missing } hilang
sidecar-verify-failed = Tidak cocok
sidecar-verify-missing = Hilang
sidecar-verify-close = Tutup

# FFM-M09 — hash inspector + clipboard compare.
footer-hash = Hash
hash-inspector-title = Inspektur hash
hash-inspector-algo-label = Algoritme
hash-inspector-add-files = Tambah berkas…
hash-inspector-add-folders = Tambah folder…
hash-inspector-run = Hitung hash
hash-inspector-hashing = Menghitung…
hash-inspector-clear = Bersihkan
hash-inspector-close = Tutup
hash-inspector-empty = Pilih berkas atau folder, lalu hitung hash-nya.
hash-inspector-compare-label = Bandingkan dengan sebuah hash
hash-inspector-compare-placeholder = Tempel hash, baris checksum, atau baris SFV
hash-inspector-compare-invalid = Itu tidak tampak seperti hash.
hash-inspector-pair-identical = Kedua berkas identik
hash-inspector-pair-different = Kedua berkas berbeda
hash-inspector-truncated = Menampilkan { $rows } berkas pertama; sisa pilihan dilewati.

# FFM-M10 — copy-verification certificate export.
history-export-certificate = Sertifikat
history-export-certificate-hint = Ekspor tugas ini sebagai sertifikat verifikasi HTML / CSV / JSON yang siap cetak
certificate-sign-prompt = Tanda tangani sertifikat dengan kunci privat ed25519? Batal akan mengekspor tanpa tanda tangan.
certificate-key-picker-title = Pilih kunci penanda tangan ed25519 (PKCS#8 PEM)
toast-certificate-exported = Sertifikat diekspor ({ $files } berkas)
toast-certificate-exported-signed = Sertifikat bertanda tangan diekspor ({ $files } berkas)

# FFM-M11 — verify-only re-audit.
footer-reaudit = Verifikasi ulang
history-reverify = Verifikasi ulang
history-reverify-hint = Meng-hash ulang sumber dan tujuan tugas ini dan melaporkan penyimpangan (tidak menulis apa pun)
reaudit-title = Audit khusus verifikasi
reaudit-hint = Meng-hash ulang pasangan sumber/tujuan dan melaporkan penyimpangan — tidak menulis apa pun
reaudit-pick-source = Pilih folder sumber untuk diverifikasi ulang
reaudit-pick-destination = Pilih folder tujuan untuk dibandingkan
reaudit-clean-title = Tidak ada penyimpangan — kedua pohon cocok
reaudit-drift-title = Penyimpangan terdeteksi
reaudit-summary = { $ok } cocok, { $differs } berbeda, { $missing } hilang, { $extra } berlebih, { $errors } tidak terbaca ({ $algo })
reaudit-status-differs = Berbeda
reaudit-status-missing = Tidak ada di tujuan
reaudit-status-extra = Hanya di tujuan
reaudit-status-error = Tidak terbaca
reaudit-close = Tutup

# FFM-M12 — cross-filesystem filename doctor.
doctor-title = Dokter nama berkas
doctor-summary = { $flagged } dari { $scanned } nama yang tidak diterima tujuan { $target }
doctor-issue-reserved-name = Nama perangkat yang dipesan
doctor-issue-illegal-char = Karakter tidak sah
doctor-issue-trailing-dot-space = Titik atau spasi di akhir
doctor-issue-component-too-long = Nama terlalu panjang
doctor-issue-path-too-long = Jalur terlalu panjang
doctor-issue-case-collision = Tabrakan huruf besar/kecil
doctor-no-rename = Tidak ada penggantian nama yang aman
doctor-apply = Ganti nama { $count } berkas
doctor-toast-applied = { $renamed } diganti nama, { $failed } gagal

# FFM-M13 — file-list import as a copy source.
action-import-list = Impor daftar…
filelist-title = Impor daftar berkas
filelist-hint = Gunakan daftar jalur TXT / CSV / JSON sebagai kumpulan sumber tugas
filelist-picker-title = Pilih daftar berkas (TXT / CSV / JSON)
filelist-summary = { $found } berkas ditemukan, { $missing } hilang
filelist-missing-header = { $count } jalur dalam daftar sudah tidak ada
filelist-preserve-structure = Pertahankan struktur folder relatif terhadap sebuah akar
filelist-relative-root-placeholder = Akar relatif
filelist-toast-queued = { $files } berkas dari daftar masuk antrean
filelist-toast-empty = Daftar itu tidak berisi jalur

# FFM-M14 — preflight / dry-run report export.
preflight-report-action = Ekspor rencana
preflight-report-hint = Simpan uji-coba ini sebagai HTML / CSV / JSON sebelum apa pun disalin
preflight-report-toast = Rencana diekspor — { $files } berkas, { $findings } temuan nama

# FFM-M15 — damaged-media salvage.
footer-salvage = Selamatkan
salvage-title = Selamatkan dari media rusak
salvage-hint = Memulihkan semua yang terbaca dari berkas bermasalah, memetakan yang tak terbaca, dan lain kali hanya mencoba ulang celahnya
salvage-pick-source = Pilih berkas yang akan diselamatkan
salvage-pick-destination = Tempat menulis salinan hasil penyelamatan
salvage-toast-complete = Penyelamatan selesai — { $bytes } bita, tanpa celah
salvage-toast-gaps = { $bytes } bita diselamatkan; { $missing } bita tak terbaca pada { $gaps } celah

# FFM-M16 — whole-job elevated batch with a consent ledger.
history-elevate-batch = Naikkan semua
history-elevate-batch-hint = Coba lagi semua jalur tugas ini yang izinnya ditolak dengan satu persetujuan
elevate-batch-none = Tidak ada jalur dengan izin ditolak untuk dinaikkan
elevate-batch-confirm = Berikan satu peningkatan hak untuk { $count } jalur? ({ $skipped } kegagalan lain tidak dapat diperbaiki dengan ini.) Pembantu akan menyalin jalur berikut:
elevate-batch-toast = Batch dinaikkan — { $copied } tersalin, { $failed } gagal

# ===== Build 3 (FFM-M17..M24) =====

# FFM-M23
err-source-changed = Berkas sumber berubah saat sedang dibaca
job-source-changed = Sumber berubah selama penyalinan
settings-source-stability-label = Jika berkas sumber berubah saat menyalin
settings-source-stability-description = Memeriksa ulang ukuran dan tanda waktu setiap sumber setelah dibaca. Verifikasi saja tidak dapat mendeteksinya.
settings-source-stability-off = Jangan periksa
settings-source-stability-warn = Peringatkan dan tandai berkas
settings-source-stability-recopy = Salin ulang berkas
settings-source-stability-fail = Tandai berkas sebagai gagal

# FFM-M17
err-schedule-id-invalid = Pengenal jadwal tidak valid
err-schedule-label-invalid = Nama jadwal tidak valid
err-schedule-verb-invalid = Jadwal hanya dapat menyalin atau memindahkan
err-schedule-trigger-invalid = Waktu jadwal tidak valid
err-schedule-too-many = Terlalu banyak tugas terjadwal
err-schedule-install-failed = Penjadwal sistem menolak jadwal ini
err-schedule-remove-failed = Penjadwal sistem tidak dapat menghapus jadwal ini
err-schedule-no-program = Tidak dapat menentukan lokasi aplikasi ini
err-schedule-portable = Penjadwalan tidak tersedia dalam mode portabel
settings-schedules-title = Tugas terjadwal
settings-schedules-empty = Belum ada tugas terjadwal.
settings-schedule-add = Tambah jadwal
settings-schedule-trigger-hourly = Setiap jam
settings-schedule-trigger-daily = Setiap hari
settings-schedule-trigger-weekly = Setiap minggu
settings-schedule-next-run = Jalan berikutnya
settings-schedule-missed = Jalankan jadwal yang terlewat sesegera mungkin
settings-schedule-missed-unsupported = Sistem ini selalu menjalankan jadwal yang terlewat saat bangun.
settings-schedule-not-installed = Tidak ada di penjadwal sistem

# FFM-M18
err-affinity-too-many = Terlalu banyak grup antrean diska
err-affinity-name-invalid = Nama grup tidak valid
err-affinity-name-duplicate = Grup lain sudah memakai nama ini
err-affinity-prefixes-invalid = Grup memerlukan setidaknya satu folder
err-affinity-workers-invalid = Jumlah pekerja tidak valid
settings-affinity-title = Antrean diska
settings-affinity-description = Tentukan sendiri tujuan mana yang berbagi satu antrean transfer ketika deteksi diska keliru.
settings-affinity-add = Tambah grup
settings-affinity-workers = Pekerja
settings-affinity-workers-auto = Otomatis

# FFM-M19
err-queue-unknown = Antrean tidak dikenal
action-boost = Prioritaskan
action-clear-boost = Hentikan prioritas
action-move-to-queue = Pindahkan ke antrean

# FFM-M20
err-favorite-label-invalid = Nama favorit tidak valid
err-favorite-kind-invalid = Jenis favorit tidak valid
err-favorite-hotkey-invalid = Pintasan tidak valid
err-favorite-too-many = Terlalu banyak favorit
settings-favorites-title = Favorit
settings-favorites-empty = Belum ada favorit.
settings-favorites-add = Tambah favorit
favorites-recent-title = Pasangan terbaru
favorites-kind-source = Sumber
favorites-kind-destination = Tujuan
favorites-kind-pair = Pasangan

# FFM-M21
err-shell-portable = Integrasi shell tidak tersedia dalam mode portabel
settings-portable-title = Mode portabel
settings-portable-active = Mode portabel aktif. Pengaturan, riwayat, dan jurnal disimpan di { $path }.
settings-portable-keychain-warning = Kredensial cloud disimpan dalam berkas terenkripsi di drive portabel, dibuka dengan frasa sandi pilihan Anda — tidak ditulis ke komputer ini. Jika frasa sandi terlupa, kredensial tersimpan tidak dapat dipulihkan.

# FFM-M21 — portable credential store (age-encrypted file)
# MT
cloud-error-credentials-locked = Kredensial cloud terkunci. Buka kunci berkas kredensial di drive ini untuk memakai backend ini.
cloud-error-credentials-bad-passphrase = Frasa sandi itu tidak membuka berkas kredensial.
cloud-error-credentials-empty-passphrase = Masukkan frasa sandi.
cloud-error-credentials-not-portable = Instalasi ini menyimpan kredensial di keychain sistem, jadi tidak ada yang perlu dibuka.
portable-credentials-title = Kredensial cloud portabel
portable-credentials-unlock-body = Masukkan frasa sandi yang melindungi berkas kredensial di drive ini.
portable-credentials-create-body = Pilih frasa sandi untuk melindungi kredensial cloud di drive ini. Tidak dapat dipulihkan jika lupa.
portable-credentials-passphrase-label = Frasa sandi
portable-credentials-unlock-action = Buka kunci
portable-credentials-lock-action = Kunci


# FFM-M24
err-autostart-portable = Mulai saat masuk tidak tersedia dalam mode portabel
err-autostart-failed = Tidak dapat mengubah pengaturan mulai saat masuk
settings-autostart-label = Mulai Freally saat masuk
settings-autostart-description = Mulai terminimalkan ke baki agar integrasi shell, pintasan, pemantau, dan jadwal aktif sejak masuk.
settings-autostart-unavailable-portable = Tidak tersedia dalam mode portabel — entri mulai akan menunjuk ke diska lepas-pasang ini.
settings-autostart-unavailable-platform = Mulai saat masuk tidak tersedia di sistem ini.

# ===== Build 3 panel labels =====

action-edit = Ubah
action-remove = Hapus
action-save = Simpan
action-browse = Telusuri…
settings-tab-schedules = Jadwal
settings-tab-queues = Antrean diska
settings-tab-favorites = Favorit
settings-schedule-name = Nama
settings-schedule-verb = Tindakan
settings-schedule-verb-copy = Salin
settings-schedule-verb-move = Pindahkan
settings-schedule-manifest = Daftar berkas
settings-schedule-destination = Tujuan
settings-schedule-when = Frekuensi
settings-schedule-weekday = Hari dalam minggu (0 = Minggu)
settings-schedule-hour = Jam
settings-schedule-minute = Menit
settings-affinity-name = Nama grup
settings-affinity-paths = Folder
settings-affinity-path-add = Tambah folder…
settings-favorites-name = Nama
settings-favorites-kind = Jenis
settings-favorites-path = Folder
settings-favorites-destination = Tujuan

# FFM-M22 — screen-reader queue announcement
a11y-queue-status = { $running } berjalan, { $done } selesai, { $failed } gagal

err-favorite-id-invalid = Pengenal favorit tidak valid

# Previously hard-coded in the Svelte markup, so they stayed English
# in every locale. Product names (Freally File Manager, PeerJS) and
# the IAM / TRIM / QR / ID initialisms are intentionally untranslated.
remote-account-name = Nama akun
remote-service-account = Akun layanan
remote-client-id = ID klien
remote-secret = Rahasia (kunci akses / kata sandi / token)
remote-job-name = Nama tugas
remote-instance-size = Ukuran instans
remote-iam-role = Peran / identitas IAM
pair-always-connect = Selalu sambungkan ke aplikasi seluler
pair-broker-url = URL broker PeerJS (kosong = default publik)
pair-devices-heading = Perangkat yang dipasangkan
pair-onboarding-title = Dapatkan aplikasi pendamping seluler Freally File Manager
pair-onboarding-loading-qr = Memuat QR…
sanitize-confirm-backup = Saya mengonfirmasi memiliki cadangan semua data yang ingin saya simpan
sanitize-model-mismatch = Nama model drive tidak cocok.
sanitize-trim-heading = TRIM ruang kosong
details-avg-speed = Kecepatan rata-rata
pair-onboarding-body = Pantau tugas salin dan pindah di desktop dari ponsel Anda melalui tautan WebRTC pribadi: jeda, lanjutkan, atau batalkan, dan jalankan lagi tugas sebelumnya. Pindai QR di bawah dengan kamera ponsel untuk membuka URL pemasangan di peramban, lalu ketuk "Tambahkan ke Layar Utama" — tanpa App Store.
pair-onboarding-have-app = Saya punya aplikasinya, pasangkan sekarang
pair-onboarding-later = Mungkin nanti
pair-no-device-warning = Sambung otomatis aktif, tetapi belum ada ponsel yang dipasangkan. Pasang PWA seluler Freally File Manager di ponsel Anda (pindai QR di bawah dengan kamera), lalu klik "Mulai pemasangan" agar desktop tahu ke mana harus menghubungi.
pair-desktop-peer-id = Peer-id desktop:
sanitize-probe = Periksa kemampuan
sanitize-run = Jalankan sanitasi
sanitize-run-trim = Jalankan TRIM ruang kosong

## The copy handler (2026-11-17)
settings-shell-integration = Integrasi shell
settings-register-copy-handler = Daftarkan penangan salin
settings-register-copy-handler-hint = Tangani seret dan lepas dengan tombol kiri mouse, serta Salin dan Tempel di Explorer.
settings-default-copy-handler = Gunakan Freally File Manager sebagai penangan salin bawaan
settings-copy-handler-scroll-lock = Hanya saat Scroll Lock mati
copy-rivals-title = Penangan salin lain menjawab lebih dulu: { $names }
copy-rivals-lead = Freally File Manager kini penangan salin bawaan Anda, tetapi yang ini mengambil salinan Explorer lebih dulu.
copy-rivals-remove = Hapus, Freally File Manager yang menyalin
copy-rivals-remove-hint = { $names } tetap terpasang. Untuk menjadikannya bawaan lagi, nyalakan kembali opsinya sendiri. Explorer dimulai ulang untuk menyelesaikan.
copy-rivals-permission = Windows meminta izin terlebih dahulu.
copy-rivals-keep = Jangan sekarang
copy-rivals-keep-hint = { $names } masih bisa mengambil salinan Explorer lebih dulu.
copy-rivals-working = Menghapus. Windows mungkin meminta izin, lalu Explorer dimulai ulang.
copy-rivals-done = Dihapus. Kini Freally File Manager yang menyalin untuk Explorer.
copy-rivals-failed = Tidak dapat menghapus: { $error }
settings-win11-menu = Menu klik kanan pertama Windows 11
settings-win11-menu-hint = Tanpa ini, entri Freally ada di “Tampilkan opsi lainnya”. Menambahkannya meminta izin Windows sekali.
settings-win11-menu-on = Di menu pertama
settings-win11-menu-off = Di “Tampilkan opsi lainnya”
settings-win11-menu-add = Tambah
settings-win11-menu-remove = Hapus
settings-win11-menu-failed = Tidak dapat mengubah menu Windows 11: { $error }
settings-jobs-at-once = Tugas sekaligus
settings-jobs-at-once-hint = Yang lain menunggu dalam antrean dan mulai berurutan. 0 menjalankan semuanya sekaligus.

## The main window (2026-11-17)
history-status-succeeded = Selesai
history-status-failed = Gagal
history-status-cancelled = Dihentikan
history-status-running = Berjalan
history-remove = Hapus dari riwayat
window-jobs-count = Tugas: { $count }
window-running = Berjalan
window-jobs-in-line = Tugas dalam antrean
window-stop = Hentikan
window-unattended = Tanpa pengawasan
window-unattended-hint = Jangan tanyakan apa pun selama tugas ini berjalan: berkas yang sudah ada, atau yang gagal, dilewati
window-verify-when-done-hint = Saat tugas ini selesai, bandingkan setiap berkas yang disalin dengan sumbernya
window-speed-graph = Kecepatan salin dari waktu ke waktu
window-files-done = Disalin
window-file-progress = Berkas yang sedang disalin
window-total-progress = Seluruh tugas
window-new-job = Tugas baru
window-restarted = Dimulai lagi
window-clear-history = Bersihkan riwayat…
window-clear-history-confirm = Hapus semua tugas dari riwayat? Berkasnya sendiri tetap ada.
window-tab-files = Daftar berkas
window-tab-target = Tujuan
window-tab-options = Opsi
window-tab-status = Status
window-tab-log = Log
window-job = Tugas
window-source = Sumber
window-target = Tujuan
window-no-files = Belum ada berkas
window-no-target = Belum ada tujuan
window-actions = Tindakan tugas
window-copy = Salin…
window-move = Pindahkan…
window-test = Uji
window-verify = Verifikasi
window-tabs = Tampilan tugas
window-target-browse = Telusuri…
window-target-placeholder = Ketik atau tempel folder
window-free = { $size } kosong
window-target-star = Simpan sebagai favorit
window-target-favorites = Favorit & terbaru
window-target-none = Favorit dan tujuan terbaru muncul di sini.
window-target-open = Terbuka di pengelola berkas
window-target-open-none = Tidak ada jendela folder terbuka.
window-target-drives = Drive
window-drive-free = { $free } / { $total } kosong
window-drive-used = Ruang terpakai
window-options-along = Ikut disalin
window-options-data = Data
window-options-times = Stempel waktu
window-options-attributes = Atribut dan izin
window-options-sparse = Berkas jarang tetap jarang
window-options-motw = Tanda unduhan
window-options-forks = Resource fork
window-options-security = Keamanan
window-options-acl = Daftar akses (ACL)
window-options-owner = Metadata keamanan
window-options-selinux = Label SELinux
window-options-transfer = Transfer
window-options-exists = Jika berkas sudah ada
window-options-exists-ask = Tanyakan saya
window-options-exists-skip = Lewati
window-options-exists-overwrite = Timpa
window-options-exists-newer = Timpa jika lebih lama
window-options-exists-both = Simpan keduanya
window-options-exists-identical = Lewati jika sama, jika tidak tanyakan
window-options-hash = Periksa dengan
window-options-hash-off = Tanpa pemeriksaan
window-options-buffer = Buffer
window-options-threads = Thread
window-options-auto = Otomatis
window-options-locked = Berkas terkunci
window-options-locked-retry = Coba lagi
window-options-locked-snapshot = Salin dari shadow copy
window-options-flush = Tulis ke disk sebelum selesai
window-options-hint = Berlaku untuk tugas berikutnya yang Anda mulai di sini. Simpan sebagai bawaan berlaku untuk semua.
window-options-save-default = Simpan sebagai bawaan
window-options-reset-default = Kembalikan bawaan
window-options-saved = Disimpan sebagai bawaan untuk setiap tugas.
window-files-all = Semua
window-files-copied = Disalin
window-files-skipped = Dilewati
window-files-failed = Gagal
window-files-filter = Tampilkan
window-files-none = Tidak ada berkas untuk ditampilkan.
window-files-more = Menampilkan { $shown } pertama.
window-status-state = Status
window-status-started = Mulai
window-status-elapsed = Lama
window-status-files = Berkas
window-status-bytes = Ukuran
window-status-speed = Kecepatan
window-status-left = Sisa waktu
window-status-error = Galat terakhir
window-status-finished = Selesai
window-status-failed = Berkas gagal
window-status-hash = Diperiksa dengan
window-status-running = Tugas berjalan
window-status-errors = Galat
window-log-none = Tidak ada yang salah.
window-history-column = Kolom riwayat
window-compact = Tampilan ringkas
window-compact-idle = Tidak ada yang disalin
window-compact-in-flight = Berkas yang sedang diproses
window-compact-none = Tidak ada berkas yang diproses
window-compact-expand = Perluas
paste-chooser-system-mac = Finder
paste-chooser-system-mac-hint = Salinan Finder sendiri
paste-chooser-system-linux = Pengelola berkas Anda
paste-chooser-system-linux-hint = Salinan pengelola berkas sendiri

# Asked before an action that cannot be undone (S-68)
snapshot-forget-confirm = Lupakan snapshot ini? Snapshot ini tidak dapat dipulihkan lagi.
repo-prune-confirm = Simpan { $n } snapshot terbaru dan lupakan sisanya? Snapshot yang disematkan tetap disimpan.
repo-key-remove-confirm = Cabut kunci akses “{ $name }”? Kunci itu tidak dapat membuka repositori ini lagi.
remote-remove-confirm = Hapus backend “{ $name }” beserta kredensial tersimpannya? Berkas yang disimpan di sana tidak tersentuh.
backup-source-remove-confirm = Hapus sumber cadangan ini? Snapshot yang sudah dibuatnya tetap ada di repositori.
schedule-remove-confirm = Hapus jadwal ini? Jadwal ini juga dihapus dari penjadwal tugas sistem.
settings-profile-delete-confirm = Hapus profil “{ $name }”?
resume-discard-one-confirm = Jangan lanjutkan transfer ini? Kemajuannya dibuang dan tidak dapat dilanjutkan nanti.
resume-discard-all-confirm = Buang semua transfer yang terputus? Tidak ada yang dapat dilanjutkan nanti.

# Settings ▸ Accessibility (2026-12-05)
settings-tab-accessibility = Aksesibilitas
settings-accessibility-hint = Warna yang membawa makna diwarnai ulang untuk mode yang Anda pilih; setiap makna juga punya kata atau tanda.
settings-color-vision = Penglihatan warna
settings-color-vision-none = Standar
settings-color-vision-red-green = Merah-hijau
settings-color-vision-blue-yellow = Biru-kuning
settings-color-vision-mono = Monokrom
settings-contrast = Kontras
settings-contrast-system = Ikuti sistem
settings-contrast-normal = Normal
settings-contrast-high = Tinggi
settings-motion = Gerakan
settings-motion-system = Ikuti sistem
settings-motion-on = Dikurangi
settings-motion-off = Penuh
settings-text-size = Ukuran teks

# Roadmap 17.5aj — the copy chain: each copy from Explorer its own small panel.
chain-panel = Salinan dalam rantai salinan
chain-waiting = Menunggu giliran di drive ini
chain-copying = Menyalin
chain-moving = Memindahkan
chain-copying-verifying = Menyalin { $copied }% · Memverifikasi { $verified }%
chain-paused = Dijeda
chain-done = Selesai
chain-done-problems = Selesai, dengan masalah untuk dilihat
chain-failed = Gagal: { $reason }
chain-cancelled = Dibatalkan
chain-files = { $done } dari { $total } file
chain-progress = Kemajuan
chain-move = Pindahkan rantai (seret atau gunakan tombol panah)
chain-expand = Tampilkan di jendela penuh
chain-close = Tutup
chain-cancel = Batalkan penyalinan
chain-show-problems = Tampilkan yang salah
chain-in-window = Salinan dari rantai salinan ini ditampilkan di sini.
chain-restore = Kembali ke rantai

# The owner's choices, 2026-12-05: S3, R2, B2 and Google Cloud Storage held (docs/legal-review.md).
remote-kind-held = Tidak tersedia: layanan ini menandatangani permintaannya dengan metode yang dipatenkan

# A copy a crash cut short (the owner's choice, 2026-12-05: its re-run finishes it).
status-interrupted = Terputus
history-status-interrupted = Terputus: jalankan lagi untuk menyelesaikan
