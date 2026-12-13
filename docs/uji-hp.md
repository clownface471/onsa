# Uji di HP sungguhan

Daftar centang untuk **satu sesi uji gabungan pemilik proyek** (keputusan 2026-12-08; sejak
2026-12-09 sesi ini juga memuat A7, A5, dan A6, dan dijadwalkan sekitar dua pekan lagi).
Emulator tidak bisa menguji hal-hal di bawah ini. Setiap milestone A menambah bagiannya sendiri.

Cara mengisi: tulis **lolos** atau **gagal** di kolom Hasil, lalu catatan singkat bila ada
(apa yang terlihat, berapa lama, pesan yang muncul). Satu langkah per baris; kerjakan berurutan.

APK yang dipakai: artefak `onsa-android-debug` dari CI terakhir di `main` (atau APK rilis bila
sudah ada). Artefak CI hanya disimpan 1 hari: unduh sesaat sebelum sesi, atau jalankan ulang CI di
`main` lewat *Run workflow* bila sudah hilang.

## Perangkat

| Data | Isi |
|---|---|
| Merek | |
| Model | |
| Versi Android | |
| Versi Android System WebView (Setelan → Aplikasi → Android System WebView) | |
| Tanggal uji | |

## A3 · Putar di latar belakang, layar kunci, notifikasi

Siapkan dulu: beberapa lagu di library Onsa (minimal 30 menit kalau disambung), headset kabel
atau Bluetooth yang punya tombol, dan HP lain untuk menelepon.

| No | Langkah | Yang seharusnya terjadi | Hasil | Catatan |
|---|---|---|---|---|
| 3.1 | Putar lagu, lalu matikan layar. Biarkan 30 menit. | Lagu terus berbunyi dan pindah ke lagu berikutnya sendiri selama 30 menit. | | |
| 3.2 | Nyalakan layar tanpa membuka kunci. | Kartu media Onsa ada di layar kunci, dengan judul dan sampul lagu yang sedang diputar. | | |
| 3.3 | Di layar kunci, tekan jeda, putar, lalu berikutnya. | Ketiganya bekerja tanpa membuka kunci. | | |
| 3.4 | Pasang headset, putar lagu, lalu cabut headset (atau matikan Bluetooth-nya). | Lagu langsung jeda, tidak keluar dari speaker HP. | | |
| 3.5 | Pasang headset lagi. Tekan tombol headset sekali. | Lagu diputar. | | |
| 3.6 | Tekan tombol headset sekali lagi. | Lagu jeda. | | |
| 3.7 | Tekan tombol headset dua kali cepat (atau tombol "berikutnya" kalau ada). | Pindah ke lagu berikutnya. | | |
| 3.8 | Saat lagu diputar, telepon HP ini dari HP lain. | Lagu jeda saat dering. | | |
| 3.9 | Angkat telepon, bicara sebentar, lalu tutup. | Sesudah telepon ditutup, lagu lanjut sendiri. | | |
| 3.10 | Putar lagu, buka daftar aplikasi terbaru, lalu usap Onsa ke luar. | Catat apa yang terjadi: lagu berhenti atau terus, notifikasi hilang atau tetap. | | |
| 3.11 | Sesudah 3.10, buka Onsa lagi. | Onsa terbuka normal; antrean masih ada. | | |

## A4 · Sinkron dengan laptop lewat Wi-Fi

Siapkan dulu: laptop dengan Onsa (build biasa, bukan build uji) dan library berisi minimal 100
lagu, sebagian dengan sampul folder dan `.lrc`; HP dan laptop di Wi-Fi yang sama; minimal satu
playlist di laptop. Di emulator, penemuan otomatis tidak bisa diuji (jaringan emulator tidak
meneruskan siaran UDP), jadi langkah 4.3 hanya bisa dicoba di sini.

| No | Langkah | Yang seharusnya terjadi | Hasil | Catatan |
|---|---|---|---|---|
| 4.1 | Di laptop: Pengaturan → Sinkron, centang "izinkan HP menyalin library". | Muncul nama laptop dan alamatnya (mis. `192.168.x.x:52741`). | | |
| 4.2 | Kalau Windows menampilkan dialog firewall, izinkan untuk jaringan **Privat**. | Dialog hilang; sinkron tetap menyala. Catat apakah dialognya muncul. | | |
| 4.3 | Di HP: Pengaturan → Sinkron → **Cari laptop**. | Laptop muncul dalam beberapa detik dengan namanya. Kalau tidak muncul, catat, lalu ketik alamat dari 4.1 secara manual. | | |
| 4.4 | Di laptop tekan **Tampilkan kode**. Di HP ketik kode yang salah dulu, lalu kode yang benar. | Kode salah ditolak dengan pesan; kode benar memasangkan HP. Nama HP muncul di daftar laptop. | | |
| 4.5 | Di HP tekan **Sinkron sekarang**. Catat berapa lama untuk 100 lagu. | Bilah kemajuan bergerak; semua lagu, sampul, lirik, dan playlist ada di HP sesudahnya. | | |
| 4.6 | Putar beberapa lagu hasil sinkron di HP. | Lagu berbunyi utuh; sampul dan lirik tampil. | | |
| 4.7 | Tambah satu lagu dan ubah satu playlist di laptop, lalu sinkron lagi dari HP. | Hanya lagu baru yang diunduh; playlist di HP ikut berubah. | | |
| 4.8 | Taruh satu berkas besar (≥ 200 MB) di laptop. Sinkron, dan matikan Wi-Fi HP di tengah unduhan. | Sinkron berhenti dengan pesan "laptop tidak bisa dihubungi"; tidak ada lagu rusak di library HP. | | |
| 4.9 | Nyalakan Wi-Fi lagi, sinkron lagi. | Unduhan melanjutkan dari titik terakhir (tidak mulai dari nol); lagu utuh, tidak dobel. | | |
| 4.10 | Di laptop pindahkan lebih dari 20 lagu ke luar folder library, lalu sinkron dari HP. | HP bertanya dulu sebelum menghapus. Pilih **Jangan hapus**: lagunya tetap ada di HP. | | |
| 4.11 | Kembalikan lagu-lagu itu, sinkron lagi. | Tidak ada yang diunduh ulang. | | |
| 4.12 | Matikan sinkron di laptop, lalu tekan Sinkron di HP. | Muncul pesan bahwa laptop tidak bisa dihubungi; HP tidak macet. | | |
| 4.13 | Nyalakan lagi, lalu di laptop **Lupakan** HP ini. Sinkron dari HP. | Ditolak dengan pesan; HP perlu dipasangkan ulang. | | |

## A4b · Statistik dengar

Siapkan dulu: HP sudah dipasangkan dan sudah sinkron (bagian A4). Pilih dua lagu yang panjangnya
lebih dari 3 menit: lagu **X** dan lagu **Y**.

| No | Langkah | Yang seharusnya terjadi | Hasil | Catatan |
|---|---|---|---|---|
| 4b.1 | Di HP, putar lagu X sampai lewat separuhnya (atau 4 menit). Tekan lama lagunya → Sunting tag → Statistik. | Jumlah putar 1, "Terakhir diputar" jam tadi. | | |
| 4b.2 | Di HP, putar lagu Y, geser ke dekat akhir, dengarkan 10 detik, lalu hentikan. | Jumlah putar Y tetap 0 (lompatan tidak dihitung). | | |
| 4b.3 | Di editor lagu X di HP, ketuk bintang ketiga. | Tiga bintang menyala. | | |
| 4b.4 | Sinkron dari HP. Di laptop buka editor lagu X. | Jumlah putar bertambah 1 dari sebelumnya, rating 3 bintang. | | |
| 4b.5 | Sinkron sekali lagi tanpa memutar apa pun. | Angka di laptop tidak berubah (tidak dobel). | | |
| 4b.6 | Di laptop putar lagu X sampai lewat separuh, dan beri 5 bintang. Sinkron dari HP. | Di HP: jumlah putar X sama dengan di laptop, rating 5. | | |
| 4b.7 | Matikan layar HP saat memutar lagu Z sampai habis, lalu buka editornya. | Jumlah putar Z bertambah 1 (lagu yang didengar dengan layar mati juga dihitung). | | |

## A7 · APK rilis

Siapkan dulu: APK rilis `onsa-<versi>-android-arm64.apk` dari rilis GitHub (atau artefak
`onsa-android-release` dari *Run workflow*), dan cocokkan sha256-nya dengan `android-sha256.txt`.
Bila ada, satu HP Android 10 dan satu HP Android 14.

| No | Langkah | Yang seharusnya terjadi | Hasil | Catatan |
|---|---|---|---|---|
| 7.1 | Copot Onsa debug bila ada. Pasang APK rilis (izinkan "pasang dari sumber ini"). | Terpasang tanpa peringatan selain sumber tak dikenal; Onsa terbuka. | | |
| 7.2 | Sinkron dengan laptop (bagian A4), putar satu lagu, beri rating. | Semuanya bekerja seperti di APK debug. | | |
| 7.3 | Sambungkan HP ke laptop dengan USB debugging, buka `chrome://inspect` di Chrome laptop. | Onsa **tidak** muncul sebagai WebView yang bisa diperiksa. | | |
| 7.4 | Pasang APK rilis versi berikutnya di atasnya (tanpa mencopot). | Terpasang sebagai pembaruan; lagu, rating, dan pasangan laptop tetap ada. | | |
| 7.5 | Di Android 10 dengan WebView lama (kurang dari 111), buka Onsa. | Halaman "Perbarui Android System WebView", bukan layar kosong. | | |

## A5 · Lagu yang sudah ada di HP

Siapkan dulu: beberapa lagu di folder `Music` HP dan satu di `Download` (sebaiknya ada yang
bersampul di dalam tag), disalin lewat kabel. Untuk 5.9–5.11: satu lagu yang **juga** ada di
library laptop, dengan tag artis/judul/album yang sama.

| No | Langkah | Yang seharusnya terjadi | Hasil | Catatan |
|---|---|---|---|---|
| 5.1 | Pengaturan → Library → "Musik di HP" → "Izinkan membaca lagu di HP". | Dialog izin Android "Musik dan audio" muncul. | | |
| 5.2 | Pilih **Jangan izinkan**. | Teks jingga "Izin ditolak…" dan tombol "Buka pengaturan aplikasi"; Onsa tidak macet. Ketuk "Izinkan" sekali lagi: catat apakah dialog muncul lagi (Android biasanya berhenti bertanya sesudah dua kali ditolak). | | |
| 5.3 | Ketuk "Buka pengaturan aplikasi", beri izin "Musik dan audio", kembali ke Onsa. | Bagian itu berganti ke "Tambahkan lagu di HP ke library". Ketuk: lagu di `Music` **dan** `Download` muncul; nada dering dan rekaman suara tidak. | | |
| 5.4 | Putar satu lagu dari HP. | Terputar; sampul dalam tag tampil. | | |
| 5.5 | Tutup Onsa, salin satu lagu baru ke HP lewat kabel, buka Onsa. | Lagu baru muncul tanpa menekan apa pun. | | |
| 5.6 | Buka editor lagu milik HP, ubah judul, tekan "Tulis ke berkas". | Pesan "hanya dibaca"; berkasnya tidak berubah (cek di laptop). | | |
| 5.7 | Cabut izin di pengaturan Android, buka Onsa. | Lagu milik HP berstatus hilang, lagu sinkron tetap bisa diputar; Onsa tidak macet. Beri izin lagi: lagunya kembali. | | |
| 5.8 | (Bila ada) HP Android 10–12: ulangi 5.1–5.5. | Sama; izinnya bernama "File dan media" atau "Penyimpanan". | | |
| 5.9 | Sinkronkan dengan laptop (lagu dari persiapan ikut terkirim). | Lagu itu tampil **sekali** di library HP, dengan editan/rating dari laptop. | | |
| 5.10 | Di laptop, keluarkan lagu itu dari sinkron, lalu sinkronkan lagi. | Salinan milik HP tampil lagi (sekali); berkas milik HP **tidak terhapus** (cek di aplikasi berkas). | | |
| 5.11 | Sinkronkan lagi tanpa perubahan apa pun. | Tidak ada lagu milik HP yang hilang dari library atau dari penyimpanan. | | |
| 5.12 | (Bila ada) HP Android 13: ulangi 5.1–5.3 dan 5.7. | Izinnya bernama "Musik dan audio" (READ_MEDIA_AUDIO, sama seperti Android 14); tolak lalu beri izin berlaku sama. Belum pernah diuji di emulator Android 13. | | |


## M11 · Bit-perfect di laptop dengan Tanchjim Bunny DSP

Bagian ini dikerjakan di **laptop Windows**, bisa kapan saja (tidak perlu menunggu sesi HP). Bunny
menerima 24-bit di 44,1, 48, dan 96 kHz saja. Siapkan tiga berkas FLAC atau WAV: satu 44,1 kHz,
satu 24-bit/96 kHz, dan satu 192 kHz. Kecilkan volume Bunny dulu: di mode bit-perfect volume Onsa
tidak dipakai.

| No | Langkah | Yang seharusnya terjadi | Hasil | Catatan |
|---|---|---|---|---|
| M.1 | Colok Bunny. Pengaturan → Output: pilih Bunny, nyalakan **Bit-perfect**. Putar lagu 44,1 kHz. | Strip: "Bit-perfect", keluaran "WASAPI … 44,1 kHz". Suara normal tanpa letupan. | | |
| M.2 | Putar lagu 24/96. | Strip tetap "Bit-perfect", keluaran 96 kHz. Pergantian lagu bersih (paling-paling jeda sangat singkat). | | |
| M.3 | Putar lagu 192 kHz. | Strip berwarna jingga: "Bukan bit-perfect · Perangkat tidak mendukung 192 kHz: keluaran biasa, di-resample ke …". Lagu tetap terdengar. | | |
| M.4 | Lanjut ke lagu 44,1 kHz. | Kembali "Bit-perfect". | | |
| M.5 | Saat bit-perfect, geser volume Onsa dan nyalakan EQ +12 dB di satu band. | Suara tidak berubah sama sekali (keduanya dilewati). | | |
| M.6 | Saat bit-perfect memutar, buka YouTube di browser. | Suara browser tidak terdengar lewat Bunny (Onsa memegang perangkat secara eksklusif). Tutup Onsa: browser terdengar lagi. | | |
| M.7 | Cabut Bunny saat memutar, lalu colok lagi. | Onsa tidak macet; keluaran pindah ke perangkat lain atau berhenti, dan kembali ke Bunny sesudah dicolok (bila Bunny yang dipilih). | | |
| M.8 | Matikan Bit-perfect. | Strip kembali menampilkan ReplayGain, EQ, limiter; volume Onsa bekerja lagi; browser bisa bersuara bersamaan. | | |

Langkah Bunny di HP ada di bagian A6.

## A6 · Bit-perfect di HP dengan Tanchjim Bunny DSP

Butuh HP Android 14 atau lebih baru, Bunny, dan tiga berkas di folder Musik HP: satu 44,1 kHz,
satu 24-bit/96 kHz, satu 192 kHz. Kecilkan volume HP dulu. "Detail sinyal" ada di Now Playing
(tombol di atas sampul).

| No | Langkah | Yang seharusnya terjadi | Hasil | Catatan |
|---|---|---|---|---|
| 6.1 | Tanpa Bunny: Pengaturan → Output, nyalakan **Bit-perfect**. Putar lagu 96 kHz. | Lagu terdengar dari speaker. Pengaturan dan Detail sinyal: "Tidak ada DAC USB: lewat mixer Android" berwarna jingga; Resample 96 → 48 kHz (atau rate speaker HP). | | |
| 6.2 | Colok Bunny, putar lagu 24/96 dari awal. | Detail sinyal: "Bit-perfect", Keluaran "AAudio · TANCHJIM BUNNY DSP · 96 kHz", tanpa baris Resample. | | |
| 6.3 | Putar lagu 44,1 kHz. | Tetap "Bit-perfect", keluaran 44,1 kHz. Pergantian lagu bersih. | | |
| 6.4 | Putar lagu 192 kHz. | Jingga: "Perangkat tidak mendukung 192 kHz: keluaran biasa, di-resample ke …". Lagu tetap terdengar dari Bunny. | | |
| 6.5 | Lanjut ke lagu 44,1 kHz lagi. | Kembali "Bit-perfect". | | |
| 6.6 | Saat bit-perfect, nyalakan EQ +12 dB di satu band dan geser volume Onsa. | Suara tidak berubah (keduanya dilewati). | | |
| 6.7 | Saat bit-perfect, minta notifikasi berbunyi (mis. kirim pesan ke HP sendiri). | Catat apa yang terjadi: Android biasanya membisukan atau menahan suara lain selama mixer bit-perfect dipakai. | | |
| 6.8 | Cabut Bunny saat lagu diputar. | Onsa tidak macet dan berhenti (pause) tanpa suara keras dari speaker. Tekan putar: lagu lanjut dari speaker dengan volume speaker biasa, dan Detail sinyal menulis "Tidak ada DAC USB". | | |
| 6.9 | Colok Bunny lagi, putar lagu berikutnya. | Kembali "Bit-perfect" lewat Bunny. | | |
| 6.10 | Matikan Bit-perfect. | Tanda bit-perfect hilang; notifikasi dan aplikasi lain terdengar normal lagi; volume Onsa bekerja. | | |
| 6.11 | (Bila ada) HP Android 13 atau lebih lama dengan Bunny: nyalakan Bit-perfect, putar lagu 96 kHz. | Sakelar ada; lagu terdengar dari Bunny; jingga: "Android di bawah 14 tidak punya mixer bit-perfect: lewat mixer Android". | | |
| 6.12 | (Bila ada) HP Android 13 tanpa DAC: nyalakan Bit-perfect, putar lagu apa pun, buka "Detail sinyal". | Lagu terdengar dari speaker; jingga "Bukan bit-perfect" dengan alasan Android di bawah 14 (bukan "tidak ada DAC USB"). Belum pernah diuji di emulator Android 13. | | |

## 1b · Pairing lewat kode QR (kamera asli)

Butuh laptop dan HP di Wi-Fi yang sama. Di emulator, pemindaian sudah diuji dengan kamera
virtual (poster QR di ruangan 3D); di sini yang diuji kamera HP sungguhan.

> Untuk menguji ulang pemindai di emulator: kamera belakang AVD `onsa-api34` perlu diubah sementara
> ke `hw.camera.back=virtualscene` di `~/.android/avd/onsa-api34.avd/config.ini` (bawaannya
> `emulated`, dikembalikan 2026-12-13). Gambar QR dipasang dengan
> `adb emu virtualscene-image wall <berkas.png>`; pakai nama berkas baru tiap kali karena emulator
> menyimpan gambar menurut namanya, dan pasang sebelum pemindai dibuka. Kembalikan ke `emulated`
> sesudahnya.

| No | Langkah | Yang seharusnya terjadi | Hasil | Catatan |
|---|---|---|---|---|
| QR.1 | Laptop: Pengaturan → Sinkron → Pasangkan HP. | Kode QR (gelap di atas terang) tampil di atas kode enam angka. | | |
| QR.2 | HP: Pengaturan → Sinkron → **Pindai kode QR**. | Android menanyakan izin kamera (sekali saja). Izinkan; kamera belakang terbuka dengan petunjuk dan tombol Batal. | | |
| QR.3 | Arahkan kamera ke QR di layar laptop. | Kamera menutup sendiri dalam beberapa detik; HP menampilkan nama laptop; laptop menampilkan HP di daftar dan QR hilang. | | |
| QR.4 | Tekan Sinkron di HP. | Sinkron berjalan seperti biasa (kunci dari QR diterima laptop). | | |
| QR.5 | Pindai QR lain (mis. QR di bungkus produk). | Pesan "Kode QR itu bukan kode pemasangan Onsa…"; tidak ada yang berubah. | | |
| QR.6 | Tolak izin kamera (Pengaturan Android → Aplikasi → Onsa → Izin → Kamera → Jangan izinkan), lalu tekan Pindai lagi. | Pesan bahwa kamera tidak bisa dipakai, dengan saran mengetik kode. Jalur kode manual tetap berfungsi. | | |

## 1c · Video musik yang sudah ada di HP

Taruh satu MV (`.mp4`) di folder `Music` HP, satu di `Download`, dan satu di folder lain yang
berisi video (mis. `Movies`). Kalau HP sudah memakai Onsa versi lama, izin lagu sudah ada.

| No | Langkah | Yang seharusnya terjadi | Hasil | Catatan |
|---|---|---|---|---|
| V.1 | Pengaturan → Library → **Izinkan membaca video di HP**. | Android menanyakan akses foto dan video. Pilih "Izinkan semua". | | |
| V.2 | Buka halaman Lagu. | MV dari `Music` dan `Download` muncul seperti lagu, dengan thumbnail dari tengah video. MV di folder lain belum muncul. | | |
| V.3 | Putar salah satu MV, buka Sedang diputar. | Video tampil di tempat sampul, sinkron dengan suara. | | |
| V.4 | Pengaturan → Library → **Tambah folder video…**, pilih folder lain itu. | MV di folder itu ikut muncul sesudah pindai. Lepas lagi → hilang dari library, berkasnya tetap ada di HP. | | |
