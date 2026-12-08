# Uji di HP sungguhan

Daftar centang untuk **satu sesi uji pemilik proyek sebelum A7** (keputusan 2026-12-08).
Emulator tidak bisa menguji hal-hal di bawah ini. Setiap milestone A menambah bagiannya sendiri.

Cara mengisi: tulis **lolos** atau **gagal** di kolom Hasil, lalu catatan singkat bila ada
(apa yang terlihat, berapa lama, pesan yang muncul). Satu langkah per baris; kerjakan berurutan.

APK yang dipakai: artefak `onsa-android-debug` dari CI terakhir di `main` (atau APK rilis bila
sudah ada).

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
