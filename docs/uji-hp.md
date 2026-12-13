# Uji di HP sungguhan

Satu sesi uji, dari atas ke bawah. Emulator sudah dipakai untuk semua yang bisa diuji di sana;
langkah di bawah ini hanya bisa dibuktikan dengan HP, kabel, Wi-Fi, dan DAC sungguhan.

Cara mengisi: centang `[x]` bila hasilnya sesuai, atau tulis **gagal:** dan apa yang terlihat
di bawah langkah itu. Langkah bertanda *(bila ada)* boleh dilewati.

**Siapkan dulu**

- APK rilis `onsa-<versi>-android-arm64.apk` dan `android-sha256.txt` dari halaman rilis
  (sha256 cocok). Laptop dengan Onsa versi yang sama (build biasa), library ≥ 100 lagu, sebagian
  bersampul dan ber-`.lrc`, dan satu playlist.
- Di HP: beberapa lagu di `Music`, satu di `Download`, satu lagu yang **juga** ada di laptop
  (tag sama), satu MV `.mp4` di `Music`, satu di `Download`, dan satu di folder lain (mis. `Movies`).
- Headset bertombol, HP lain untuk menelepon, Tanchjim Bunny, dan tiga berkas uji
  (44,1 kHz, 24-bit/96 kHz, 192 kHz) di HP dan di laptop.

| Perangkat | Isi |
|---|---|
| Merek dan model | |
| Versi Android | |
| Versi Android System WebView | |
| Tanggal | |

## 1. Pasang

- [ ] 1.1 Copot Onsa debug bila ada; pasang APK rilis. → Terpasang; Onsa terbuka.
- [ ] 1.2 Sambungkan HP lewat USB debugging, buka `chrome://inspect` di laptop. → Onsa **tidak** muncul sebagai WebView yang bisa diperiksa.
- [ ] 1.3 Pengaturan → Library → **Izinkan membaca lagu di HP** → **Jangan izinkan**. → Teks jingga dan tombol "Buka pengaturan aplikasi"; Onsa tidak macet.
- [ ] 1.4 Beri izin lewat tombol itu, kembali, lalu **Tambahkan lagu di HP ke library**. → Lagu `Music` dan `Download` muncul; nada dering dan rekaman suara tidak.
- [ ] 1.5 Putar satu lagu HP. → Berbunyi; sampul dalam tag tampil.
- [ ] 1.6 Tutup Onsa, salin lagu baru lewat kabel, buka Onsa. → Lagu baru muncul sendiri.
- [ ] 1.7 Editor lagu milik HP → ubah judul → **Tulis ke berkas**. → Pesan "hanya dibaca".
- [ ] 1.8 Cabut izin di pengaturan Android, buka Onsa, lalu beri izin lagi. → Lagu HP berstatus hilang, lalu kembali; Onsa tidak macet.
- [ ] 1.9 *(bila ada)* Android 10–13: ulangi 1.3–1.4. → Sama; nama izinnya bisa "File dan media" atau "Penyimpanan".
- [ ] 1.10 *(bila ada)* Android 10 dengan WebView lama. → Halaman "Perbarui Android System WebView", bukan layar kosong.

## 2. Sinkron & QR

- [ ] 2.1 Laptop: Pengaturan → Sinkron → izinkan HP. Dialog firewall Windows → izinkan **Privat**. → Nama dan alamat laptop tampil. Catat apakah dialognya muncul.
- [ ] 2.2 HP: Pengaturan → Sinkron → **Cari laptop**. → Laptop muncul dalam beberapa detik (kalau tidak: catat, ketik alamatnya).
- [ ] 2.3 Laptop: **Pasangkan HP**. HP: **Pindai kode QR**, izinkan kamera, arahkan ke layar laptop. → Kamera menutup sendiri; HP menampilkan nama laptop; QR di laptop hilang.
- [ ] 2.4 Pindai QR lain (bungkus produk). → Pesan "bukan kode pemasangan Onsa"; tidak ada yang berubah.
- [ ] 2.5 *(sekali saja)* Tolak izin kamera di pengaturan Android, tekan Pindai. → Pesan kamera tak bisa dipakai; ketik kode manual (salah dulu, lalu benar) tetap jalan.
- [ ] 2.6 **Sinkron sekarang**. Catat lamanya. → Lagu, sampul, lirik, dan playlist ada di HP; lagu yang ada di kedua sisi tampil **sekali**.
- [ ] 2.7 Tambah satu lagu dan ubah playlist di laptop, sinkron lagi. → Hanya lagu baru yang diunduh.
- [ ] 2.8 Taruh berkas ≥ 200 MB di laptop, sinkron, matikan Wi-Fi HP di tengah jalan, lalu nyalakan dan sinkron lagi. → Berhenti dengan pesan; lalu melanjutkan, tidak dari nol, tidak dobel.
- [ ] 2.9 Pindahkan > 20 lagu keluar library laptop, sinkron. → HP bertanya dulu; **Jangan hapus** membiarkannya. Kembalikan, sinkron: tidak ada unduhan ulang.
- [ ] 2.10 Keluarkan lagu "ada di kedua sisi" dari sinkron, sinkron lagi. → Salinan milik HP tampil lagi, berkasnya **tidak terhapus**.
- [ ] 2.11 Di HP putar lagu X lewat separuh, beri 3 bintang; geser lagu Y ke dekat akhir 10 detik. Sinkron dua kali. → Di laptop: X +1 putar, 3 bintang; Y tidak bertambah; tidak dobel.
- [ ] 2.12 Laptop: **Lupakan** HP ini, sinkron dari HP. → Ditolak; perlu dipasangkan ulang.

## 3. Latar & layar kunci

- [ ] 3.1 Putar lagu, matikan layar, biarkan 30 menit. → Terus berbunyi dan pindah lagu sendiri.
- [ ] 3.2 Nyalakan layar tanpa membuka kunci; tekan jeda, putar, berikutnya. → Kartu media dengan judul dan sampul; ketiganya bekerja.
- [ ] 3.3 Cabut headset saat memutar. → Langsung jeda, tidak keluar dari speaker.
- [ ] 3.4 Pasang lagi; tombol headset sekali, sekali lagi, lalu dua kali cepat. → Putar, jeda, lagu berikutnya.
- [ ] 3.5 Telepon HP ini dari HP lain, angkat, tutup. → Jeda saat dering, lanjut sesudah ditutup.
- [ ] 3.6 Putar lagu Z sampai habis dengan layar mati, buka editornya. → Jumlah putar Z +1.
- [ ] 3.7 Usap Onsa dari daftar aplikasi terbaru, lalu buka lagi. → Catat apa yang terjadi; antrean masih ada.

## 4. DAC Bunny

Kecilkan volume dulu: di bit-perfect volume Onsa tidak dipakai. Langkah 4.1–4.4 di **laptop
Windows**, sisanya di HP Android 14+.

- [ ] 4.1 Laptop: Output → Bunny → **Bit-perfect**; putar 44,1 lalu 24/96. → Strip "Bit-perfect", WASAPI 44,1 lalu 96 kHz, tanpa letupan.
- [ ] 4.2 Putar 192 kHz, lalu 44,1 lagi. → Jingga "Perangkat tidak mendukung 192 kHz…", lalu kembali "Bit-perfect".
- [ ] 4.3 Geser volume dan EQ +12 dB; buka YouTube di browser. → Suara tidak berubah; browser tak terdengar lewat Bunny (kembali setelah Onsa ditutup).
- [ ] 4.4 Cabut dan colok Bunny saat memutar; matikan Bit-perfect. → Tidak macet, kembali ke Bunny; lalu strip normal, volume dan browser bekerja.
- [ ] 4.5 HP tanpa Bunny: **Bit-perfect** nyala, putar 96 kHz. → Dari speaker; jingga "Tidak ada DAC USB"; ada Resample.
- [ ] 4.6 Colok Bunny, putar 24/96, 44,1, lalu 192, lalu 44,1. → "Bit-perfect · AAudio · TANCHJIM BUNNY DSP", tanpa Resample; 192 jingga; lalu kembali.
- [ ] 4.7 Saat bit-perfect: EQ +12 dB, geser volume, kirim notifikasi ke HP. → Suara tak berubah; catat apa yang terjadi pada notifikasi.
- [ ] 4.8 Cabut Bunny saat memutar, tekan putar, colok lagi. → Jeda tanpa suara keras; lanjut di speaker; kembali "Bit-perfect".
- [ ] 4.9 *(bila ada)* Android 13 atau lebih lama, dengan dan tanpa Bunny. → Jingga dengan alasan "Android di bawah 14…".

## 5. Video

- [ ] 5.1 Pengaturan → Library → **Izinkan membaca video di HP** → "Izinkan semua". → MV dari `Music` dan `Download` muncul di Lagu dengan thumbnail; folder lain belum.
- [ ] 5.2 Putar satu MV, buka Sedang diputar. → Video di tempat sampul, sinkron dengan suara.
- [ ] 5.3 **Tambah folder video…** → pilih folder lain, lalu lepas lagi. → MV-nya muncul, lalu hilang dari library; berkasnya tetap ada.
- [ ] 5.4 Halaman Lagu → **Grid**, tekan lama satu kotak. → Preview bisu berputar; berhenti saat dilepas.

## 6. Untukmu

- [ ] 6.1 Biarkan HP di charger ± 10 menit dengan Onsa terbuka, lalu Pengaturan → Library → Ciri suara. → Angka "terukur" naik; berhenti naik saat charger dicabut.
- [ ] 6.2 Buka **Untukmu**. → Rak "Baru dan belum diputar" dan rak mood; setiap kartu punya alasan.
- [ ] 6.3 Laptop: beri nama satu mood dan sembunyikan satu lagu; sinkron. → Nama dan lagu tersembunyi itu terlihat di HP.
- [ ] 6.4 HP: **Batalkan** penyembunyian itu; sinkron. → Di laptop lagunya tidak tersembunyi lagi.
- [ ] 6.5 Menu ⋯ sebuah kartu → **Lanjutkan dari lagu ini**. → Lagu itu diputar, disusul daftar saran beralasan.
- [ ] 6.6 Menu ⋯ → **Bukan mood ini**. → Lagu pindah ke "Yang disembunyikan" dan hilang dari rak itu.

---

*Uji pemindai QR di emulator* (bukan bagian sesi ini): kamera belakang AVD `onsa-api34` diubah
sementara ke `hw.camera.back=virtualscene` di `~/.android/avd/onsa-api34.avd/config.ini`
(bawaannya `emulated`). Poster QR dibuat dengan `tools/qr-poster.py`, dipasang dengan
`adb emu virtualscene-image wall <berkas-baru.png>` sebelum pemindai dibuka, dan "HP"-nya diputar
dengan `tools/emulator-turn.mjs` (lihat `tools/README.md`). Kembalikan ke `emulated` sesudahnya.
