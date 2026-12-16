# Progres

Status tiap milestone dari `SPEC.md` §15. Diperbarui di akhir setiap milestone.

---

## Garis rilis (diperbarui 2026-10-24)

Yang benar-benar ditandai:

| Tag | Commit | Tanggal | Isi |
|---|---|---|---|
| `v1.0.0` | `533a2b0` | 2026-09-19 | Pemutar lengkap, unduhan satu per satu, tanpa Opus: M0–M8 dan M10a. Sesudah M8 tidak ada fitur baru yang masuk v1. |
| `v1.0.1` | `c21e923` | 2026-09-19 | Enam perbaikan dari sesi audit. Tidak ada fitur baru. |
| `v1.1.0` | `4af6879` | 2026-09-20 | Bantuan di dalam aplikasi. Tidak ada kemampuan baru. |
| `v1.2.0` | `26132f9` | 2026-09-21 | Paket untuk tester: tiap jalur internet dibuktikan terhadap layanan sungguhan, dan berkas pemasang Windows dibangun CI. Tidak ada fitur baru. |
| `v1.3.0` | (lihat tagnya) | 2026-09-27 | **v1.3 "Rapi", selesai.** Validasi fpcalc dan tombol ke halaman unduhan resminya; empat bug dari pengujian pemilik proyek; warna nada yang terlihat di keenam tema, dengan kriteria terukur; **M13** pengelolaan folder sumber; **M14** panel Sedang diputar. |
| `v1.4.0` | (lihat tagnya) | 2026-10-09 | **v1.4 "Unduhan penuh", selesai.** **M10b** (ffmpeg, Deno, fpcalc diunduh Onsa sendiri; unduhan paralel bawaan 2; berkas antara di luar library), **M15** daftar situs di Bantuan, paket Linux dari CI. Sisa M10b ke v1.4.1. |
| `v1.4.1` | (lihat tagnya) | 2026-10-11 | **Sisa M10b**: antrean unduhan disimpan di DB, folder output bisa dipilih beserta pertanyaan §7.3, tombol halaman resmi sesudah pemasangan gagal, `windows-sha256.txt`. |
| `v1.5.0` | (lihat tagnya) | 2026-10-23 | **v1.5 "Tampilan", selesai.** **M16**: skema tema yang diperdalam, tiga preset susunan, keenam tema baru dengan susunan khasnya (pilihan tema lama dipetakan), ukuran milik susunan, dan port debugging yang hanya terbuka di build uji (build sebelumnya membukanya bila diminta lewat variabel lingkungan). |
| `v1.5.1` | (lihat tagnya) | 2026-10-24 | **Ikon final** dari sketsa pemilik proyek (16 dan 32 px digambar terpisah) dan perbaikan dokumen. Tanpa fitur baru. |
| `v1.6.0` | `747234d` | 2026-12-05 | **M17** lirik lanjutan: batch lirik (dengan coba ulang saat LRCLIB terganggu), tempel dan rapikan lirik, editor ketuk; timer "akhir lagu" berhenti di mesin. M7b belum masuk. |
| `v1.6.1` | `d6eb315` | 2026-12-09 | **M7b**: ekspor, hapus, dan tanam sampul (≤1200 px atau asli), total trek/disk dan komentar, "(beragam)" di edit massal; aplikasi Android pertama, sinkron (A4), statistik dengar (A4b). |
| `v1.7.0` | (draf) | 2026-12-11 | **M11**: bit-perfect dan mode eksklusif WASAPI, decoder Opus dan unduhan `bestaudio`, hemat daya ikut penghemat baterai sistem; Android **A5** (semua lagu di HP, tanpa duplikat) dan **A6** (DAC USB bit-perfect). Draf, belum diterbitkan. |

Garis rilis yang diputuskan pada 2026-09-19 menempatkan M7b, M10b, M11, dan M12 di v1.1.
Bukan itu yang terjadi: yang ditandai v1.1.0 adalah bantuan di dalam aplikasi, dan v1.2.0
paket untuk tester. Berkas pemasang Windows di v1.2.0 dibuat untuk tester dan belum
menutup M12.

Garis selanjutnya, keputusan pemilik proyek 2026-09-25:

| Rilis | Isinya |
|---|---|
| ~~**v1.3 "Rapi"**~~ | **Selesai, ditandai `v1.3.0` pada 2026-09-27.** v1.3-a pemilihan fpcalc, v1.3-b dokumen dan pemeriksaan lisensi, v1.3-c empat bug dari pengujian, v1.3-d warna nada di keenam tema, **M13** pengelolaan folder sumber, **M14** panel Sedang diputar |
| ~~**v1.4 "Unduhan penuh"**~~ | **Selesai, ditandai `v1.4.0` pada 2026-10-09.** v1.4-a paket Linux yang dibangun CI (selesai, 2026-09-28) — sebagian M12; lalu **M10b** (Deno, ffmpeg, antrean paralel, dan unduhan otomatis fpcalc) dan **M15** daftar sumber unduhan di Bantuan |
| ~~**v1.4.1**~~ | **Selesai, ditandai `v1.4.1` pada 2026-10-11.** **Sisa M10b**: antrean unduhan disimpan di DB, dan pertanyaan folder output di luar library. Dikerjakan sebelum M16 (keputusan pemilik proyek 2026-10-05) |
| ~~**v1.5 "Tampilan"**~~ | **Selesai, ditandai `v1.5.0` pada 2026-10-23.** **M16**: skema tema baru, keenam tema dirombak, preset layout sebagai sumbu terpisah |
| **v1.6 "Lirik & metadata"** | **M17 ditandai `v1.6.0` pada 2026-12-05.** **M7b** selesai 2026-12-06, untuk `v1.6.1` |
| **v1.7 "Video"** | **M11 selesai 2026-12-11, untuk `v1.7.0`**; lalu **M18** video |

M9 (scrobble) tetap dilewati dan belum punya tanggal. Sisa M12 — ikon final, halaman Tentang
beserta daftar lisensi pihak ketiga, dan lisensi proyek — menunggu keputusan pemilik proyek
(SPEC §16); lisensi proyek sendiri **ditahan** dengan sengaja.

**Laporan tester bukan gerbang.** Tidak ada rilis di atas yang menunggu laporan tester;
laporan yang datang masuk ke rilis patch berikutnya (v1.x.y).

**Yang terbukti di v1.4.0:** setiap bagiannya diuji di Windows, dan pemilik proyek menguji
installer Windows dan paket Linux dari build CI `5ebe455` — Linux di WSL (Ubuntu lewat WSLg):
lancar dan normal, tanpa temuan. Mesin Linux sungguhan (bukan WSL) belum pernah
menampilkan Onsa.

---

## M0. Kerangka proyek — selesai (2026-09-11)

**Kriteria selesai**: jendela kosong bertema terbuka di kedua OS, dan CI hijau.

| Kriteria | Windows 11 | Linux |
|---|---|---|
| Jendela kosong bertema terbuka | ✅ terverifikasi | ⏳ belum diverifikasi |
| CI hijau (lewat skrip lokal) | ✅ `scripts/check.ps1` dan `scripts/check.sh` (Git Bash) lulus | ✅ CI Ubuntu dan `scripts/check.sh` di WSL Ubuntu 26.04 |

### Yang dibuat

- Repositori git lokal (`main`) dengan `.gitignore` dan `.gitattributes`. Belum ada remote.
- Identifier aplikasi `io.github.mufuyumoku.onsa` di SPEC §1 dan `tauri.conf.json`.
- Workspace Cargo sesuai §2: `onsa-audio`, `onsa-library`, `onsa-downloader`, `onsa-lyrics`, `onsa-scrobble`, `onsa-cli`, dan `src-tauri`. Crate modul baru berisi tipe error; isinya menyusul di milestone masing-masing.
- `src-tauri`: jendela Tauri 2 dengan CSP ketat, capability minimal (`core:default`), command `app_info`, `theme_list`, `theme_get`, dan log `tracing` ke stderr (filter lewat `ONSA_LOG`).
- Pemuat tema (stub): tiga tema bawaan dikompilasi ke binary, dibaca dengan parser toleran (field hilang atau salah jadi default dan dilaporkan sebagai peringatan).
- `ui/`: SvelteKit (Svelte 5 runes, TypeScript strict, `adapter-static`, SPA). Tema diterapkan sebagai CSS variables `--onsa-*` dan atribut `data-onsa-*`. Kamus i18n `id` dan `en`, default mengikuti locale OS. Panel M0 sengaja kosong, hanya ada pilihan tema dan bahasa untuk memverifikasi pemuat.
- Ikon dari placeholder `assets/icon.svg` (ukuran Windows dan Linux saja).
- Workflow GitHub Actions `.github/workflows/ci.yml` (matriks `windows-latest` dan `ubuntu-latest`), plus `scripts/check.ps1` dan `scripts/check.sh`.
- `README.md` (cara build, dependensi sistem Linux), `docs/DECISIONS.md`, dan file ini.

### Cara verifikasi

- **Jendela bertema (Windows)**:
  - `tauri dev`: jendela "Onsa" terbuka. DOM di webview dibaca lewat port remote debugging WebView2: `data-onsa-theme="kaca-asap"`, `data-onsa-panel-texture="glass"`, `--onsa-role-active: #5CF2CF`, bahasa `en` sesuai locale OS.
  - Ketiga tema diganti lewat tombol, lalu di-screenshot dari webview. Kaca asap (kaca, teal), Kokpit kaca (bezel, hijau/putih), dan Deck malam (logam sikat, LED biru, label kapital) semuanya tampil sesuai tokennya.
  - Build rilis `tauri build --no-bundle` dijalankan tanpa dev server: halaman `http://tauri.localhost/` termuat dari frontend yang dibundel, dengan tema Kaca asap.
- **CI hijau (Windows)**: `scripts/check.ps1` dan `sh scripts/check.sh` sama-sama selesai dengan "All checks passed": `svelte-check` 0 error 0 warning, `cargo fmt --check` bersih, `cargo clippy --workspace --all-targets -- -D warnings` bersih, `cargo test --workspace` 11 tes lulus.

### Tertunda / belum diverifikasi

- **Linux belum diverifikasi**: jendela bertema dan skrip `scripts/check.sh` belum dijalankan di Linux.
- **GitHub Actions belum pernah berjalan** karena repositori belum punya remote. Workflow ditulis supaya langsung aktif setelah push.
- Font tema belum dibundel (M4, lihat DECISIONS).
- Log ke file bergulir (M4).
- Tema buatan pengguna di `<app_config>/themes/` dan penyimpanan pilihan tema (M4).

---

## M1. Mesin audio inti (tanpa UI) — selesai (2026-09-11)

**Kriteria selesai**: `onsa-cli` memutar daftar file secara gapless di kedua OS, dan tes gapless, crossfade, serta micro-fade (§12) lulus.

| Kriteria | Windows 11 | Linux |
|---|---|---|
| `onsa-cli` memutar daftar file secara gapless | ✅ terverifikasi (WASAPI) | ✅ WSL: ALSA → PulseAudio WSLg |
| Tes gapless, crossfade, micro-fade lulus | ✅ lewat sink offline | ✅ CI Ubuntu (commit `f22e6c6`) |
| Skrip pemeriksaan (`check.ps1`, `check.sh`) | ✅ hijau | ✅ `check.sh` hijau di WSL |

### Yang dibuat

- `onsa-audio`:
  - Decode lewat symphonia 0.6 (FLAC, MP3, AAC/M4A, ALAC, OGG Vorbis, WAV, AIFF; Opus di M11), dengan pemangkasan delay/padding encoder untuk gapless, seek akurat per sampel, dan pembacaan tag album/nomor trek.
  - Resampler streaming di atas rubato 5 dengan preset Cepat/Seimbang/Terbaik. Jumlah frame keluaran selalu tepat.
  - Pemetaan kanal (mono, stereo, downmix 5.1/7.1 ke stereo tanpa clipping).
  - Output stage real-time safe di callback cpal: ring buffer `rtrb`, komunikasi hanya lewat atomics, tanpa alokasi/lock/I/O/log. Micro-fade 60 ms saat pause, resume, seek, dan stop.
  - Sink perangkat (semua format sampel cpal) dan sink offline (dipakai semua tes).
  - Thread mesin: antrean, pre-roll, *lane* untuk gapless (termasuk saat resampling), crossfade equal-power/linear 0–12 detik, aturan album berurutan, crossfade 0,3 detik saat skip, seek, stop, event (lagu mulai, posisi ≤ 10 Hz, status, seek, gagal, antrean habis, output), pemulihan saat perangkat hilang dengan posisi dipertahankan, dan mengikuti perangkat default sistem.
- `onsa-cli`: `devices`, `play`, `queue` (file atau `--list`), `render-wav`, dengan kontrol keyboard berbasis baris.

### Cara verifikasi

- **Tes otomatis** (`cargo test --workspace`): 40 tes lulus, yaitu 11 di `src-tauri`, 17 unit dan 12 integrasi di `onsa-audio`. Tes integrasi memakai fixture yang dibuat saat tes berjalan di folder berisi aksara Jepang dan spasi:
  - Gapless: dua potongan satu sinus, output sama persis dengan sinus utuh (galat < 1e-6). Dengan resampling 44,1 → 48 kHz, output sama dengan file utuh (galat < 1e-5).
  - Crossfade: level di titik silang 0,3536 untuk equal-power (0,5 × 0,7071) dan 0,25 untuk linear, durasi ≈ 1 detik. Lagu berurutan satu album tidak di-crossfade.
  - Micro-fade: tidak ada lompatan sampel saat pause/resume, seek, dan skip (langkah maksimum ≤ langkah alami sinus). Seek mendarat tepat di sampel tujuan.
  - Pergantian output (simulasi perangkat berganti ke 44,1 kHz) melanjutkan dari posisi yang sama. File rusak dilaporkan lalu dilewati.
  - **Gapless lossy** (`tests/lossy_gapless.rs`, fixture dibuat dengan ffmpeg saat tes; dilewati dengan pesan bila ffmpeg tidak ada): dua potongan satu sinus di-encode ke MP3 (LAME 320k) dan M4A (AAC 256k). Panjang tiap potongan tepat sama dengan aslinya, sinyal selaras dengan sinus asli (galat 0,0002 MP3 / 0,0006 AAC), tidak ada lubang di sambungan, hening setelah akhir, dan output identik dengan decode ffmpeg atas file yang sama. Tes ini sempat menemukan bahwa symphonia 0.6 tidak membuang priming AAC (1024 frame per lagu); sekarang `onsa-audio` membaca edit list MP4 dan iTunSMPB sendiri (lihat DECISIONS).
- **Perangkat nyata (Windows, WASAPI)**: `onsa-cli queue` memutar dua potongan sinus 44,1 kHz (di-resample ke 48 kHz) lewat perangkat VB-Audio Cable sampai antrean habis dalam 6,6 detik untuk 6 detik audio, lalu dua potongan 48 kHz dengan crossfade 2 detik dalam 4,3 detik. `render-wav` atas pasangan yang sama menghasilkan 6 detik penuh tanpa lompatan di titik sambung. Jalur berisi aksara Jepang dan spasi berjalan normal.
- **Pemeriksaan**: `scripts/check.ps1` dan `scripts/check.sh` (Git Bash) hijau: fmt, clippy `-D warnings`, tes, dan `svelte-check`.

### Tertunda / belum diverifikasi

- **Linux (ALSA) belum diverifikasi**: tidak ada mesin Linux di sini (WSL hanya berisi `docker-desktop`). Build dan seluruh tes lulus di CI Ubuntu (commit `f22e6c6`), dan pemutaran lewat ALSA terverifikasi di WSL (lihat bagian M2). Uji cabut/colok perangkat di Linux tetap belum diverifikasi sampai M12.
- **Uji dengar oleh pemilik proyek**: gapless dengan album sungguhan (MP3/AAC sudah diuji otomatis), crossfade, klik saat pause/seek, dan pencabutan headphone dengan file musik sungguhan (langkahnya ada di laporan M1).
- Mode sample rate "samakan dengan sumber" ditunda ke M4 (lihat DECISIONS).
- Dither TPDF, volume, dan rantai DSP adalah bagian M2.

---

## M2. Rantai DSP — selesai (2026-09-11)

**Kriteria selesai**: tes DSP (§12) lulus, dan mengubah EQ saat lagu berjalan tidak menimbulkan glitch atau klik.

| Kriteria | Windows 11 | Linux |
|---|---|---|
| Tes DSP (§12) lulus | ✅ | ✅ CI Ubuntu dan `check.sh` di WSL |
| Mengubah EQ saat lagu berjalan tanpa klik | ✅ tes otomatis (unit dan lewat engine) + perangkat nyata | ✅ tes otomatis di WSL; perubahan live lewat ALSA |
| Semua bisa dikendalikan dari `onsa-cli` | ✅ | ✅ WSL |

### Yang dibuat

- `onsa-audio/src/dsp/`:
  - **Biquad** RBJ (peaking, low/high shelf, low/high pass, notch), state f64, dengan clamp supaya preset liar tidak membuat filter tidak stabil.
  - **EQ** grafis (10 band tetap, Q 1,41) dan parametrik (maksimal 16 band), kurva respons pada grid logaritmik, dan **preamp otomatis** (−puncak positif kurva).
  - **Import/export AutoEQ** (`ParametricEQ.txt`): baris tidak dikenal dilewati dengan peringatan, maksimal 16 filter, export yang bisa dibaca kembali tanpa kehilangan isi.
  - **Limiter** lookahead 5 ms, ceiling −0,1 dBFS dijamin, release bisa diatur, delay konstan walau limiter dimatikan.
  - **Dither** TPDF ±1 LSB, hanya untuk output integer 16-bit atau lebih sempit.
  - **ReplayGain**: mode mati/track/album/otomatis, preamp, nilai cadangan, pencegahan clipping dari peak. Tag dibaca dari ID3 TXXX, Vorbis comment, atom MP4, dan APE.
  - **Rantai callback**: urutan EQ/preamp/limiter bisa diubah, volume dan dither selalu terakhir. Parameter lock-free (`ChainParams` lewat `rtrb`), perubahan EQ di-crossfade 20 ms, preamp dan volume memakai penghalus dua kutub. Saat hening dan filter reda, rantai dilewati.
- **Tap analisis** (`analysis.rs`): aktif hanya bila analisis dinyalakan dan lagu diputar. Menghasilkan spektrum FFT Hann 2048 dengan 64 band log dan peak-hold, meter peak/RMS per kanal, status clip dan limiter, serta spectral centroid, maksimal 60 fps. Thread-nya diparkir saat pause.
- **Engine**: `Engine::set_dsp` dan `Engine::set_analysis`, event `Analysis`, ReplayGain per blok di thread decode dengan glide 10 ms antarlagu.
- **`onsa-cli`**:
  - opsi `--eq`, `--eq-file`, `--preamp`, `--auto-preamp`, `--no-limiter`, `--limiter-release`, `--volume`, `--replaygain`, `--rg-preamp`, `--rg-fallback`, `--no-dither`, `--meter`;
  - perintah saat lagu berjalan: `eq BAND DB`, `eq on/off/flat`, `pre DB`, `auto`, `vol DB`, `lim on/off`, `rg MODE`, `m`;
  - subperintah `eq-check`.

### Cara verifikasi

- **Tes otomatis** (`cargo test --workspace`): 83 tes lulus, yaitu 11 di `src-tauri`, 53 unit, 10 engine, 2 gapless lossy, dan 5 DSP lewat engine di `onsa-audio`, serta 2 di `onsa-cli`:
  - **Biquad**: respons yang diukur dengan sinus sama dengan respons hitungan dalam ±0,1 dB, untuk tujuh filter di tujuh frekuensi. Peaking tepat +6 dB di frekuensi tengah, LP/HP −3,01 dB di frekuensi sudut, notch di bawah −40 dB. Preset liar tetap stabil.
  - **Preamp otomatis** menjaga sinus full-scale yang di-boost +9 dB di bawah 0 dBFS. Tanpa preamp otomatis, puncaknya di atas 2,0.
  - **Parser AutoEQ**: contoh valid terbaca utuh; contoh rusak (tipe tidak dikenal, Fc hilang, gain hilang, BW, baris asing) melewati baris yang salah dan tetap mempertahankan yang benar; round-trip export lalu import identik.
  - **Tanpa klik**: menggeser EQ drastis (+12 dB di 1 kHz, −12 dB di 125 Hz) saat sinus berjalan tidak menimbulkan lonjakan turunan kedua di atas kelengkungan alami sinus, baik di unit chain maupun lewat seluruh engine. Glide volume dan preamp juga mulus.
  - **Limiter** tidak pernah melewati −0,1 dBFS (sinus +12 dB, lonjakan tunggal ×3), transparan bit-per-bit di bawah ceiling, dan pulih setelah burst.
  - **ReplayGain** dari FLAC bertag buatan ffmpeg: mati 0,5, track 0,25, album 0,125, otomatis mengikuti antrean, dan gain +12 dB dengan peak 0,5 dibatasi di 1,0.
  - **Analisis**: sinus 1 kHz di −6 dBFS terbaca peak −6,02 dB, RMS −9,03 dB, centroid ≈ 1 kHz. Frame hanya muncul saat analisis aktif dan lagu diputar, lalu berhenti saat pause dan saat analisis dimatikan.
- **Perangkat nyata** (WASAPI, VB-Audio Cable): meter `--meter` membaca −8,0/−11,0 dB untuk sinus 0,4 (teori −7,96/−10,97 dB). EQ, preamp otomatis, volume, dan limiter diganti lewat stdin saat lagu berjalan dan diterapkan. `eq-check` membaca preset AutoEQ, melaporkan baris rusak, dan mengekspornya ulang.
- **Pemeriksaan**: `scripts/check.ps1` hijau.
- **Linux, lewat WSL** (Ubuntu 26.04.1, kernel WSL2 6.18, rustc 1.98.1, Node 24.21.0 lewat nvm, gcc 15.2):
  - `scripts/check.sh` hijau dalam 120 detik: 83 tes yang sama lulus, `svelte-check` bersih, fmt dan clippy bersih. Build release `onsa-cli` berhasil.
  - Pemutaran lewat ALSA ke PulseAudio WSLg (`~/.asoundrc` mengarahkan `default` ke `pulse`): antrean gapless dua potongan sinus 44,1 kHz, di-resample ke 48 kHz, habis dalam 6,137 detik untuk 6 detik audio. Meter membaca −28,0/−31,0 dB (sinus 0,4 pada volume −20 dB: teori −27,96/−30,97 dB). EQ, preamp otomatis, dan volume diganti lewat stdin saat lagu berjalan. Fixture berada di folder berisi aksara Jepang dan spasi.
  - Saat enumerasi perangkat, libasound mencetak pesan tentang plugin yang tidak ada di WSL (JACK, OSS, card 0). Pesan itu berasal dari ALSA sendiri; daftar perangkat Onsa tetap benar (`default`, `pulse`, `null`).
- **CI GitHub Actions** hijau di Windows dan Ubuntu untuk commit M2 (`a321ccf`).
- **Menit CI** (repo privat; menit Windows dihitung dua kali). Durasi job:

  | Run | Windows | Ubuntu |
  |---|---|---|
  | `f22e6c6`, tanpa cache | 24 menit 45 detik | 9 menit 42 detik |
  | `a321ccf` (M2), dengan cache Rust dan npm | 8 menit 22 detik | 3 menit 32 detik |
  | `479caf6`, cache tetap disimpan saat gagal, build aplikasi debug | 4 menit 56 detik | 33 menit 39 detik |
  | `c2cfa0c` (M3), dependensi library baru | 10 menit 44 detik | 6 menit 35 detik |

  Angka Ubuntu di `479caf6` bukan akibat perubahan workflow. 31 menit 21 detik habis di langkah `apt-get` (mirror runner yang lambat; di run sebelumnya 33 detik), sedangkan semua langkah Rust sama atau lebih cepat (build aplikasi 1:00 → 0:39). Tanpa langkah apt, job Ubuntu sekitar 2 menit 18 detik.

  Commit yang hanya mengubah `docs/` atau `*.md` tidak menjalankan CI.

### Tertunda / belum diverifikasi

- **Linux**: uji cabut/colok perangkat tetap belum diverifikasi sampai M12 (sesuai arahan pemilik proyek).
- **Uji dengar oleh pemilik proyek**: menggeser EQ saat lagu berjalan, preset AutoEQ untuk headphone sendiri, preamp otomatis, limiter, dan ReplayGain (langkahnya ada di laporan M2).
- Preset EQ bawaan, penyimpanan preset, dan tampilan kurva di UI ada di M4. Visualizer dan meter di UI ada di M5.
- Analisis loudness EBU R128 untuk lagu tanpa tag tetap opsional (SPEC §4.1).

---

## M3. Library — selesai (2026-09-11)

**Kriteria selesai**: tes library lulus, dan scan ulang folder yang tidak berubah selesai jauh lebih cepat daripada scan pertama.

| Kriteria | Windows 11 | Linux |
|---|---|---|
| Tes library (§12) lulus | ✅ 21 tes (14 unit, 7 integrasi) | ✅ `check.sh` di WSL, pemantau lewat inotify |
| Scan ulang folder tak berubah jauh lebih cepat | ✅ folder musik nyata, 620 file: 8,06 detik → 0,021 detik (377×) | ✅ tes otomatis di WSL (ambang ≥ 5×) |

### Yang dibuat

- **Database** (`onsa-library`, rusqlite dengan SQLite bundel):
  - skema v1 lewat migrasi berversi (`PRAGMA user_version`), WAL, foreign key aktif;
  - database dari versi yang lebih baru ditolak tanpa diubah;
  - tabel `folders`, `tracks`, `albums`, `covers`, `overrides`, `stats`, `plays`, `settings`, view `track_view` (override di atas nilai file), dan indeks FTS5 `tracks_fts` yang dijaga trigger.
- **Tag** lewat lofty:
  - judul, artis, album, album artist, nomor trek dan disk (beserta totalnya), tahun, genre, komposer, ReplayGain, dan gambar tertanam;
  - properti stream: durasi, codec, sample rate, bit depth, kanal, bitrate.
- **Scanner bertahap**:
  - file dilewati bila mtime dan ukurannya sama;
  - penulisan per 200 file dalam satu transaksi, dengan callback progres;
  - status `ok`/`missing`/`failed`; file yang hilang atau folder yang tidak terjangkau ditandai `missing`, tidak dihapus (`purge_missing` atas perintah pengguna);
  - album dibuat otomatis dari judul dan album artist.
- **Cache cover**:
  - sumber: gambar tertanam, lalu `cover.*`, `folder.*`, `front.*`;
  - thumbnail JPEG 128 dan 512 px, satu per hash SHA-256, ditulis atomik;
  - cover yang gagal di-decode (misalnya AVIF) hanya dicatat sebagai peringatan; lagunya tetap masuk tanpa cover.
- **Pemantau folder** (notify-debouncer-full, debounce 750 ms):
  - tambah/ubah, hapus, dan pindah/ganti nama untuk file maupun folder;
  - pemindahan mempertahankan id lagu, sehingga statistik dan riwayat ikut;
  - pasangan hapus+buat dalam satu batch dikenali sebagai pemindahan (cara Windows melaporkan pemindahan antar-folder).
- **Jelajah dan pencarian**:
  - daftar per halaman: lagu (8 pilihan urutan), album beserta lagunya, artis, genre, folder;
  - pencarian FTS5 berawalan, tanpa membedakan diakritik, dikelompokkan menjadi lagu/album/artis;
  - input pengguna selalu parameter terikat, dan sintaks FTS yang diketik diperlakukan sebagai teks biasa.
- **Override**: disimpan dan langsung terlihat di daftar maupun pencarian. Penulisan ke file ada di M7.
- **Statistik dan riwayat**: jumlah putar, jumlah skip, terakhir diputar, rating 0–5, dan riwayat putar per lagu.
- Contoh `scan` untuk mengukur scan pertama dan scan ulang pada folder sungguhan (lihat README).

### Cara verifikasi

- **Tes otomatis** (`cargo test --workspace`): 104 tes lulus, yaitu 83 dari M2 ditambah 21 di `onsa-library`. Tes integrasi (`tests/library.rs`) membuat fixture WAV bertag saat tes berjalan, di folder berisi aksara Jepang dan spasi:
  - **Scan folder fixture**:
    - 7 file terlihat: 6 terbaca, dan 1 FLAC palsu tercatat `failed`; `notes.txt` diabaikan;
    - album dikelompokkan dengan benar, termasuk album artist yang kosong;
    - dua cover unik, masing-masing dengan dua thumbnail; cover rusak dilewati tanpa menggagalkan lagunya;
    - pencarian awalan, aksara Jepang, dan "cafe creme" menemukan "Café Crème".
  - **Scan ulang bertahap**:
    - tanpa perubahan, 0 file dibaca ulang;
    - dengan 1 file diubah, 1 dihapus, dan 1 ditambah, tepat 2 file dibaca dan 1 ditandai `missing`, dan id lagu yang diubah tetap sama;
    - file yang kembali mendapatkan identitas lamanya;
    - folder yang tidak terjangkau membuat semua lagunya `missing`, lalu `purge_missing` membersihkannya.
  - **Kecepatan**: 160 file dengan cover, 1,31 detik untuk scan pertama dan 4,8 milidetik untuk scan ulang (build debug). Tes mensyaratkan scan ulang minimal 5× lebih cepat.
  - **Pemantau nyata**: file yang ditambah terdeteksi, file yang dipindah mempertahankan id dan jumlah putarnya, dan file yang dihapus menjadi `missing`. Ada juga tes deterministik untuk rename file, rename folder, pasangan hapus+buat (file dan folder), dan file lain yang tidak boleh dianggap pemindahan.
  - **Override dan statistik**: override tampil dan bisa dicari, dan menghapusnya mengembalikan nilai file. Rating dibatasi 5, riwayat terbaru tampil lebih dulu, dan statistik bertahan setelah file dan foldernya dipindah.
- **Temuan saat tes**:
  - di Windows, pemindahan file antar-folder dilaporkan sebagai hapus+buat, bukan rename, sehingga lagu sempat kehilangan statistiknya; ini diperbaiki dengan mencocokkan pasangan tersebut (lihat DECISIONS);
  - query pencarian sempat gagal karena nama kolom yang ambigu.
- **Folder musik nyata** (Windows, build release, `examples/scan.rs`): 620 file (3,5 GB) dan 97 album, tanpa file gagal. Scan pertama 8,057 detik, scan ulang 0,021 detik.
- **Setiap commit M3** lulus `cargo clippy -p onsa-library --all-targets -- -D warnings` secara terpisah.
- **Pemeriksaan**: `cargo fmt --check`, clippy workspace, dan `svelte-check` (0 error) bersih di Windows.
- **Linux, lewat WSL**: `scripts/check.sh` hijau dalam 88 detik, dengan 104 tes yang sama lulus. Di inotify, pemindahan dalam folder yang dipantau dilaporkan sebagai rename sungguhan. File yang masuk dari luar folder hanya muncul sebagai perubahan pada folder induknya, lalu ditemukan saat folder itu ditelusuri.

### Tertunda / belum diverifikasi

- Library belum disambungkan ke `src-tauri` dan UI. Command, event, dan tampilan library ada di M4.
- Smart playlist dan M3U8 ada di M6. Menulis override ke file ada di M7. Opus masuk bersama decoder-nya di M11. Tabel playlist, lirik, scrobble, dan unduhan dibuat lewat migrasi di milestone masing-masing.
- File yang dipindah saat Onsa tidak berjalan tercatat sebagai `missing` ditambah lagu baru, sehingga statistiknya tidak ikut pindah.
- Tidak ada yang tertunda dari sisi CI. Lihat baris `c2cfa0c` di tabel menit CI (bagian M2).

**CI GitHub Actions** hijau di Windows dan Ubuntu untuk commit M3 (`c2cfa0c`, sembilan commit di-push sekaligus). Job Windows makan 10 menit 44 detik, yang sebagian besar adalah biaya sekali:
- 3 menit 22 detik untuk menyimpan cache Rust baru, karena `Cargo.lock` berubah;
- sebagian dari 2 menit 40 detik `cargo test` untuk mengompilasi dependensi baru, termasuk SQLite dalam C.

Run berikutnya dengan dependensi yang sama diperkirakan kembali ke sekitar 5–6 menit.

---

## M4a. Irisan uji dari M4 — selesai (2026-09-12)

Bagian M4 yang dikerjakan lebih dulu atas permintaan pemilik proyek, supaya hasil M1–M3 bisa diuji lewat aplikasi, bukan lewat CLI. Semua isinya adalah bagian M4 yang sesungguhnya, dibangun di atas arsitektur final, bukan kode sementara.

**Kriteria yang dipakai**: seluruh alur pilih folder, scan, jelajah, putar, atur EQ, dan ganti tema bisa dilakukan tanpa CLI.

| Kriteria | Windows 11 | Linux |
|---|---|---|
| Alur lengkap tanpa CLI | ✅ terverifikasi pada build rilis portable | ⏳ belum diverifikasi (bagian kriteria M4 penuh) |
| Pemeriksaan (fmt, clippy, tes, `svelte-check`) | ✅ | ✅ CI Ubuntu |

### Yang dibuat

- **`onsa-audio`** (dua tambahan, disetujui pemilik proyek):
  - `Engine::set_output`: ganti perangkat atau sample rate tanpa menghentikan lagu, memakai jalur yang sama dengan pemulihan perangkat hilang;
  - `Engine::take_events`: menyerahkan receiver event supaya aplikasi tidak perlu polling.
- **`onsa-library`**: `TrackRow` membawa codec, sample rate, bit depth, dan kanal untuk strip jalur sinyal; `album_count` untuk virtual list; `cover_file` untuk protokol cover.
- **`src-tauri`**: 34 command dan lima event (status pemutar, posisi, meter, progres scan, perubahan library). Player dengan thread pendengar tanpa polling, library dengan dua koneksi (UI dan thread scan/pemantau), pengaturan JSON di tabel `settings`, protokol `onsa://cover/<id>/<ukuran>`, dan log harian dengan toggle debug.
- **UI (SvelteKit)**:
  - layar pertama: pilih folder, pilih tema dengan pratinjau langsung, lalu scan dengan progres;
  - library: daftar lagu dan album dengan virtual list dan pengurutan per kolom, halaman album, serta pencarian yang dikelompokkan;
  - transport: putar/jeda, lagu sebelumnya/berikutnya, bar posisi, volume, dan peak meter L/R dengan indikator CLIP dan LIM (varian batang, segmen, atau jarum VU sesuai tema);
  - panel antrean: menyorot lagu yang berjalan dan bisa diklik untuk melompat;
  - strip jalur sinyal: format sumber, resample, ReplayGain, EQ, limiter, dan perangkat output; klik untuk menyalakan atau mematikan, klik kanan untuk membuka pengaturannya;
  - pengaturan Output & Kualitas (perangkat, sample rate, kualitas resampler, buffer, crossfade, ReplayGain, dither) dan DSP & EQ (EQ grafis 10 band dengan kurva respons, mode parametrik sampai 16 filter, import dan export AutoEQ lewat pemilih file, preamp otomatis, limiter);
  - Tampilan (tema dan bahasa) dan Tentang (versi, buka folder log, toggle log debug);
  - pintasan keyboard dasar: spasi, panah, Ctrl+panah, Ctrl+F, Ctrl+koma.
- **Font tema dibundel** di `ui/static/fonts/` beserta lisensinya: Chakra Petch, Share Tech Mono, B612, B612 Mono, Barlow, Barlow Condensed, dan Noto Sans JP (lihat DECISIONS untuk sumber dan versi yang dipatok).
- **`docs/UJI-M4a.md`**: panduan uji coba untuk pemilik proyek, dalam bahasa sehari-hari.

### Cara verifikasi

Semuanya dijalankan pada build rilis portable (`dist-test/Onsa-M4a.exe`) di Windows 11, dengan folder musik sungguhan berisi 620 file, dan dikendalikan lewat port debug WebView2 supaya setiap langkah tercatat:

- **Layar pertama**: dialog folder Windows terbuka dengan judul dari kamus UI, folder terpilih, dan scan 620 file selesai dalam 3,8 detik dengan progres yang terlihat bertambah.
- **Scan ulang**: saat aplikasi dibuka lagi, 620 file yang tidak berubah diperiksa dalam 13 milidetik.
- **Library**: daftar lagu dan album tampil lewat virtual list, urutannya sama persis dengan urutan backend, dan judul beraksara Jepang tampil benar.
- **Pemutaran**: klik dua kali memutar lagu yang tepat; `next` maju satu per satu (1, 2, 3) dan lompat ke antrean nomor 10 mendarat di lagu yang benar; jeda, lanjut, geser posisi ke detik 45, dan volume −12 dB semuanya diterapkan.
- **Strip jalur sinyal** menampilkan MP3 48 kHz, EQ, limiter, dan perangkat WASAPI yang sedang dipakai, dan meter bergerak mengikuti sinyal.
- **EQ saat lagu berjalan**: menggeser dua fader (+9 dB di 31 Hz, −6 dB di 1 kHz) langsung mengubah kurva dan diterapkan ke mesin.
- **AutoEQ**: export menulis preset 10 filter, lalu import membacanya kembali dan memindahkan EQ ke mode parametrik dengan nilai yang sama.
- **Ganti perangkat output** saat lagu berjalan berpindah dari satu perangkat ke perangkat lain, lagu tetap berjalan dan posisinya tidak terputus.
- **Tema**: ketiga tema berganti langsung, termasuk bentuk meter (segmen, batang, jarum VU) dan indikator tahap (glow, outline, LED).
- **Bahasa**: tampilan Indonesia dan Inggris, keduanya lengkap.
- **Tersimpan setelah ditutup dan dibuka lagi**: tema, bahasa, volume, EQ, dan status log debug.
- **Pemeriksaan**: `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings`, `cargo test --workspace`, dan `svelte-check` bersih.

### Tertunda / belum diverifikasi

- **Linux belum diverifikasi untuk UI**: build dan tes lewat CI Ubuntu, tetapi jendela, dialog, dan audio lewat aplikasi belum dicoba di Linux. Itu bagian kriteria M4 penuh.
- **Uji dengar oleh pemilik proyek** sesuai `docs/UJI-M4a.md`: gapless, crossfade, klik saat jeda dan seek, cabut/colok headphone, EQ saat lagu berjalan, preset AutoEQ, preamp otomatis, limiter, dan ReplayGain.
- **Satu kejadian yang belum bisa dijelaskan**: pada percobaan pertama, klik dua kali di baris pertama berakhir memutar lagu ke-282 dalam antrean. Tidak terulang dalam tiga percobaan berikutnya, penomoran antrean terbukti benar (`next` dan lompat ke indeks tertentu), dan log tidak menunjukkan lagu yang gagal atau dilewati. Kalau terjadi lagi saat uji dengar, log debug sekarang mencatat setiap lagu yang mulai diputar.
- **Belum masuk irisan ini** (bagian M4 dan M5 berikutnya): visualizer dan warna nada, Now Playing, mini player, sleep timer, kontrol media OS dan tray, single instance, asosiasi file dan drag-and-drop, pemulihan antrean beserta posisi terakhir, tema buatan pengguna, pengaturan pintasan, dan pengurutan ulang antrean.

---

## M4. UI dasar dan integrasi OS — selesai (2026-09-12)

Lanjutan dari irisan uji M4a, yang sudah lulus uji dengar pemilik proyek untuk M1–M3.

**Kriteria selesai**: seluruh alur dari pilih folder, scan, jelajah, putar, atur EQ, sampai ganti tema bisa dilakukan tanpa CLI di kedua OS, dan ketiga tema sesuai `palet-preview.html`.

| Kriteria | Windows 11 | Linux |
|---|---|---|
| Alur lengkap tanpa CLI | ✅ terverifikasi pada build rilis portable | ✅ jendela terbuka lewat WSLg, library dan output ALSA jalan; dialog, tray, dan uji dengar belum dicoba di Linux |
| Ketiga tema sesuai acuan visual | ✅ termasuk font yang dibundel dan varian meter per tema | ⏳ belum diperiksa langsung |
| Tes (§12) | ✅ 114 tes | ✅ 114 tes di WSL |

### Yang dibuat (di luar yang sudah ada di M4a)

- **Jelajah** Artis, Genre, dan Folder, masing-masing dengan daftar per halaman dan halaman isinya.
- **Antrean** (SPEC §6.1): putar berikutnya, tambah ke akhir, hapus satu entri, tarik untuk mengurutkan ulang, kosongkan, shuffle yang menyimpan urutan asli, dan repeat mati/semua/satu. Semua perubahan diterapkan **tanpa memotong lagu yang sedang berbunyi**.
- **Sedang diputar**: cover besar, judul, artis, album, bar posisi, serta format sumber dan perangkat output.
- **Mini player**: jendela yang sama diringkas jadi satu baris dan selalu di atas, dengan cover, judul, kontrol, posisi, dan meter.
- **Sleep timer** (SPEC §3.5): setelah N menit, di akhir lagu, atau setelah N lagu; volume diturunkan perlahan lalu dikembalikan, dan aksinya jeda, berhenti, atau tutup Onsa.
- **Integrasi OS** (SPEC §13): kontrol media sistem (SMTC di Windows, MPRIS di Linux) lengkap dengan judul, artis, album, cover, dan posisi; ikon tray dengan menu berbahasa UI dan opsi tutup-ke-tray; single instance; file dan folder yang diseret ke jendela atau dibuka lewat "Buka dengan Onsa"; serta deklarasi asosiasi file.
- **Pemulihan keadaan**: antrean, lagu dan posisi terakhir (dalam keadaan jeda), volume, tema, bahasa, EQ, ukuran dan posisi jendela, serta mode mini.
- **Mode sample rate "samakan dengan sumber"** (ditunda dari M1), dengan strip jalur sinyal yang menunjukkan tahap Resample hilang saat perangkat mengikuti rate lagu.
- **Tema buatan pengguna** dari `<app config>/themes/*.json`, dengan tombol pembuka foldernya di Tampilan.
- **Pintasan keyboard** bawaan SPEC §13, termasuk Ctrl+M untuk mini player dan Ctrl+N untuk Sedang diputar.

### Cara verifikasi

Dijalankan pada build rilis portable di Windows 11, dikendalikan lewat port debug WebView2, dengan folder musik sungguhan berisi 620 file:

- **Antrean**: memutar album, menambah album lain ke akhir, menyisipkan satu lagu sebagai berikutnya, memindahkan entri, menghapus entri, lalu menyalakan dan mematikan shuffle. Setiap langkah diperiksa: posisi putar terus berjalan dan statusnya tetap "playing".
- **Repeat**: tersimpan dan diterapkan; tes mesin membuktikan repeat seluruh antrean kembali ke lagu pertama dan repeat satu lagu menghasilkan tiga putaran yang sama persis dengan satu sinus utuh (galat < 1e-6).
- **Jelajah**: 110 artis, 1 genre, dan 4 folder dari library nyata tampil, termasuk nama folder beraksara Jepang, dan membukanya menampilkan lagunya.
- **Sleep timer**: dipasang 1 menit, sisa waktunya terlihat, lalu dibatalkan.
- **Mini player**: jendela menyusut, tetap bisa memutar, dan mode itu kembali saat aplikasi dibuka lagi.
- **Pemulihan keadaan**: setelah ditutup dan dibuka lagi, antrean kembali dalam keadaan jeda, begitu pula mode jendela.
- **Single instance dan buka file**: menjalankan exe untuk kedua kalinya dengan sebuah file tidak membuka jendela kedua; jendela yang ada maju ke depan dan memutar file itu. Ini juga jalur yang sama dengan drag-and-drop.
- **Tutup ke tray**: menutup jendela menyembunyikannya dan prosesnya tetap hidup; menjalankan exe lagi memunculkannya kembali.
- **Samakan dengan sumber**: file 44,1 kHz membuat perangkat dibuka ulang di 44,1 kHz, tahap Resample hilang, dan pemutaran berlanjut.
- **Tema pengguna**: sebuah file tema di folder tema muncul di daftar bersama tiga tema bawaan.
- **Kontrol media**: log mencatat "system media controls ready" di kedua OS, dan di Linux `org.mpris.MediaPlayer2.onsa` benar-benar terdaftar di session bus.
- **Linux (WSL Ubuntu + WSLg)**: build rilis berhasil, 114 tes lulus, jendela Onsa terbuka (terlihat sebagai jendela WSLg dari sisi Windows), database dibuat, dan output ALSA terbuka.
- **Pemeriksaan**: `cargo fmt --check`, clippy `-D warnings`, `cargo test --workspace` (114 tes), dan `svelte-check` (202 file) bersih.

### Temuan saat pengujian (sudah diperbaiki)

- Mode "samakan dengan sumber" membuka ulang output tepat saat lagu mulai, dan saat itu belum ada posisi putar yang bisa dilanjutkan, sehingga antrean langsung dianggap habis. Sekarang lagunya dimulai dari awal dalam kasus itu, dengan tes yang menutupnya.
- Tata letak mini player terlalu sempit pada ukuran awal, sehingga judul dan waktu berdesakan; ukurannya dan proporsinya diperbaiki.

### Tertunda / belum diverifikasi

- **Linux**: dialog pemilih file, ikon tray, drag-and-drop, dan uji dengar lewat aplikasi belum dicoba. Uji cabut/colok perangkat di Linux tetap menunggu M12.
- **Uji dengar oleh pemilik proyek** untuk fitur baru (langkahnya ada di `docs/arsip/UJI-M4.md`), terutama mengubah antrean saat lagu berjalan, repeat satu lagu, sleep timer, tombol media, dan tray.
- **Repeat satu lagu tidak memancarkan event "lagu dimulai" baru**; kalau M9 (scrobble) butuh batas pemutaran, mesin perlu penanda pemutaran keberapa (lihat DECISIONS).
- **Asosiasi file** baru terdaftar lewat installer (M12).
- Visualizer, warna nada, dan mode hemat daya ada di M5. Lirik di M8. Playlist, termasuk menyimpan antrean sebagai playlist, ada di M6. Pengaturan pintasan keyboard menyusul.

---

## Perbaikan setelah uji coba M4 (2026-09-12)

### Lagu yang terdengar berbeda dengan yang terlihat, setelah antrean diedit cepat

Dilaporkan pemilik proyek dan bisa diulang: klik dua kali satu lagu, lalu hapus baris antrean cepat-cepat termasuk baris yang sedang berbunyi. Hasilnya UI dan suara tidak sejalan, dan baru pulih setelah memilih lagu lain lalu kembali.

**Akar masalahnya satu**: nomor urut antrean dipakai sebagai identitas lagu, di tiga tempat sekaligus — mesin audio menggeser nomor yang diingatnya dengan satu selisih yang hanya benar untuk perubahan sebelum lagu yang berbunyi; aplikasi menghitung sendiri nomor lagu yang diputar, sejajar dengan perhitungan mesin; dan UI mengirim perintah memakai nomor baris dari daftar yang sudah basi saat klik berikutnya datang. Rinciannya di `docs/DECISIONS.md`.

**Perbaikannya**: setiap entri antrean sekarang membawa id sendiri (`QueueId`) yang dibuat sekali dan hidup selama entri ada. Mesin audio yang menentukan lagu mana yang sedang diputar; ia mencari entrinya kembali lewat id dan memetakan ulang semua nomor yang diingatnya, sedangkan UI menyorot baris berdasarkan id dari mesin dan mengirim perintah hapus, pindah, dan lompat memakai id entri, bukan nomor baris. Antrean aplikasi dipindah ke modul `src-tauri/src/queue.rs` supaya aturannya bisa diuji langsung.

**Perilaku yang ditetapkan** (lihat DECISIONS): menghapus lagu yang sedang berbunyi langsung pindah ke lagu berikutnya yang masih ada, tanpa klik, karena memakai jalur peredupan yang sama dengan seek; berhenti kalau tidak ada lagi sesudahnya; kembali ke lagu pertama kalau repeat seluruh antrean menyala.

**Tes yang menutupnya** (semuanya gagal pada kode lama):

- `onsa-audio`: menghapus entri yang sedang berbunyi lalu memeriksa lagu mana yang benar-benar terdengar; menghapus entri sesudahnya tanpa mengganggu yang berbunyi; empat penghapusan beruntun secepat perintah bisa dikirim; mengosongkan antrean saat lagu berjalan; dan mengurutkan ulang antrean sambil memeriksa nomor yang dilaporkan mesin.
- `src-tauri`: sembilan tes unit untuk aturan antrean — hapus yang sedang diputar, hapus yang terakhir (dengan dan tanpa repeat), hapus semua sesudahnya, penghapusan beruntun termasuk id yang sama dua kali, kosongkan, tarik-lepas, putar berikutnya dan tambah ke akhir, shuffle beserta kembalinya urutan asli, dan mesin sebagai penentu akhir.

### Ukuran folder target dan cache CI

Job Ubuntu sempat gagal di langkah penyimpanan cache dengan `No space left on device`, padahal semua langkah nyata lulus. Runner kini dibersihkan dari toolchain yang tidak dipakai sebelum build (lebih dari 20 GB), dan debug info dimatikan untuk profil `dev` dan `test` di `Cargo.toml` workspace supaya `target/` dan cache-nya jauh lebih kecil.

---

## M5. Visualizer, meter, warna nada — selesai (2026-09-13)

**Kriteria selesai**: saat visualizer disembunyikan atau aplikasi di-minimize, tap analisis berhenti (terverifikasi lewat log atau tes), dan warna nada bisa dinyalakan dan dimatikan.

| Kriteria | Hasil |
|---|---|
| Tap berhenti saat tidak ada yang menampilkannya | ✅ terlihat di log aplikasi dan ditutup dua tes |
| Warna nada bisa dinyalakan dan dimatikan | ✅ lewat Pengaturan → Tampilan, terverifikasi pada build rilis |
| Tes (§12) | ✅ 132 tes |

### Yang dibuat

- **Visualizer spektrum** di layar Sedang Diputar, dengan **tiga varian tema** sesuai `palet-preview.html`: `segment` (blok bertumpuk, segmen mati tetap samar — Kaca asap), `bar` (batang polos di atas sumur samar — Kokpit kaca), dan `soft` (kolom hangat yang memudar dari bawah — Deck malam). Semuanya menggambar 64 band beserta garis peak-hold dalam warna lit temanya, dan ikut menyala saat tema memakai glow.
- **Warna nada** (SPEC §9.5): spectral centroid dari thread analisis dihaluskan dengan rata-rata bergerak sekitar satu detik, lalu dipetakan ke `hue-rotate` dalam rentang yang ditentukan tema. Suara terang bergeser ke rona dingin, suara berat ke rona hangat. Bisa dimatikan di Pengaturan → Tampilan, dan ikut mati saat mode hemat daya menyala.
- **Analisis mengikuti apa yang terlihat**: setiap meter dan visualizer mendaftarkan dirinya selama ada di layar. Tanpa satu pun yang terdaftar, atau saat jendela di-minimize atau disembunyikan ke tray, tap di callback output mati dan thread analisis tidur. Kalau hanya meter yang tampil, FFT di balik spektrum tidak dijalankan sama sekali.
- **Mode hemat daya** (SPEC §3.4): buffer Besar, resampler Cepat, frame analisis 20 per detik, event posisi tiap 500 ms, dan warna nada mati. Pilihan buffer dan resampler milik pengguna tetap tersimpan dan berlaku lagi saat mode ini dimatikan.
- **Laju frame mengikuti kebutuhan**: 60 per detik saat visualizer tampil, 30 saat hanya meter, 20 saat hemat daya.

### Cara verifikasi

Dijalankan pada build rilis portable di Windows 11 dengan library 620 lagu, dikendalikan lewat port debug WebView2:

- **Visualizer**: kolomnya benar-benar berubah mengikuti musik, tiap tema menggambar variannya sendiri, dan warna yang dihitung browser cocok dengan acuan visual: Kaca asap teal bermasker segmen di atas sumur samar, Kokpit kaca hijau 85% dengan penanda puncak putih, Deck malam gradien hangat dengan penanda puncak merah.
- **Warna nada**: `hue-rotate(15,4°)` saat menyala, `none` setelah dimatikan lewat Pengaturan → Tampilan, dan kembali setelah dinyalakan lagi.
- **Tap berhenti** (kriteria selesai), dari log aplikasi:
  - masuk Sedang Diputar → `analysis enabled=true spectrum=true fps=60`
  - kembali ke library → `analysis enabled=true spectrum=false fps=30`
  - jendela di-minimize → `analysis enabled=false`
  - jendela dikembalikan → `analysis enabled=true`
- **Laju event diukur langsung**: dalam 2 detik, mode biasa menghasilkan 60 frame analisis dan 15 event posisi; mode hemat daya 40 frame dan 4 event posisi — persis 20 fps dan 500 ms.
- **Tes**: `Analyzer` tanpa spektrum hanya menghitung level tanpa FFT; mesin tetap mengirim frame setelah serangkaian perubahan setelan analisis; aturan "analisis hanya untuk yang terlihat" diuji langsung; dan pemetaan mode hemat daya diuji termasuk kembalinya pilihan pengguna.
- **Pemeriksaan**: `cargo fmt --check`, clippy `-D warnings`, `cargo test --workspace` (132 tes), dan `svelte-check` (204 file) bersih.

### Temuan saat pengujian (sudah diperbaiki)

- Efek yang menghaluskan centroid membaca dan menulis state yang sama, sehingga Svelte masuk ke loop pembaruan (`effect_update_depth_exceeded`) dan **seluruh UI berhenti diperbarui** — meter ikut membeku, padahal backend tetap mengirim 60 frame per detik. Rata-rata bergeraknya sekarang disimpan di luar graf reaktif. Ini hanya ketahuan lewat uji coba pada aplikasi sungguhan, bukan lewat tes.

### Tertunda / belum diverifikasi

- **Linux**: visualizer dan warna nada belum dicoba lewat WSLg.
- **Uji dengar dan uji pandang oleh pemilik proyek** (langkahnya di `docs/arsip/UJI-M5.md`).
- **Penyempurnaan mode hemat daya** ada di M11, termasuk mengikuti keadaan baterai sistem.
- Warna nada baru menyentuh elemen yang disebut tema; ketiga tema bawaan menyebut spektrum saja.

---

## Perbaikan setelah uji coba M5 (2026-09-13)

### Keadaan jendela hilang saat bolak-balik mini player

Dilaporkan pemilik proyek: dari jendela yang dimaksimalkan, masuk mini player lalu kembali menghasilkan jendela normal, bukan maximized.

**Akar masalahnya**: keluar dari mini player selalu memasang ukuran tetap 1180×760, dan tidak ada apa pun yang mengingat jendela sebelumnya. Mode jendela juga hidup di tiga tempat sekaligus (backend, store UI, dan jendela sungguhan).

**Perbaikannya**: `WindowMode` sekarang menyimpan mode **dan** jendela yang dipinjam mini player, dan menjadi satu-satunya sumber kebenaran. Semua jalan masuk lewat `session::set_mini`, yang menerapkan bentuknya, mencatat modenya, menyimpan sesi, lalu memancarkan event `window://mode` yang diikuti UI. Rinciannya di `docs/DECISIONS.md`.

**Dua bug lain ikut ketahuan saat memverifikasinya**:

1. Setelah kembali maximized, ukuran "restore" yang diingat Windows adalah strip mini player selebar 660 piksel — menekan tombol restore memberi sliver jendela. Sekarang ukuran penuh selalu dipasang lebih dulu, baru dimaksimalkan.
2. `outer_size()` dan `set_size()` tidak simetris di Windows: yang satu melaporkan bingkai luar, yang satu mendarat di ukuran dalam. Jendelanya **tumbuh 18×47 piksel setiap kali kembali dari mini player**, terukur persis begitu tiga putaran berturut-turut. Sekarang keduanya memakai ukuran dalam.

**Tes**: enam tes unit untuk aturan modenya (mini mengembalikan jendela yang dipinjamnya, maximized kembali maximized, sesi menyimpan jendela penuh bukan strip, jendela maximized disimpan pada ukuran sebelum dimaksimalkan, dan jendela yang tidak masuk akal jatuh ke ukuran wajar).

**Verifikasi langsung** pada build rilis, diukur dari luar aplikasi lewat Win32 (`GetWindowRect`, `IsZoomed`):

- maximized → mini → kembali: maximized lagi, 1550×974 sama persis;
- tombol restore setelah itu memberi jendela penuh, bukan strip;
- jendela biasa → mini → kembali: ukuran dan posisi sama persis, dan tetap sama setelah tiga putaran;
- Ctrl+M: sama seperti tombolnya, maximized tetap kembali;
- ditutup dan dibuka lagi saat maximized: kembali maximized;
- ditutup dan dibuka lagi saat mini: kembali mini, dan keluar dari mini memberi jendela maximized yang ditinggalkan;
- instance kedua (jalur yang sama dengan tray): memunculkan jendela tanpa mengubah modenya;
- meminta mode yang sedang dipakai: tidak mengubah apa pun.

### Warna nada terlalu tipis

Dilaporkan pemilik proyek, terutama di Deck malam.

**Akar masalahnya**: `hue-rotate` hampir tidak terlihat pada krem hangat, dan rentang 70° yang sama dipakai ketiga tema.

**Perbaikannya**: warna nada sekarang **menggeser warna di antara dua warna yang disebut temanya sendiri** (`warm` dan `cool`), bukan memutar rona, dan kekuatannya bisa dipilih di Pengaturan → Tampilan: mati, halus, sedang (bawaan), atau kuat. Deck malam menggeser krem lampunya ke merah jarum untuk suara berat dan ke baja dingin untuk suara terang, serta menggeser bar posisinya juga; dua tema lainnya cukup dengan spektrum. Meter tidak pernah ikut bergeser, karena warnanya berarti "mendekati batas".

**Verifikasi**: matematika pergeserannya diperiksa terhadap ketiga tema bawaan (setiap tingkat kekuatan menggeser lebih jauh, suara berat dan terang ke arah berlawanan, dan ujungnya tidak pernah melewati warna tema), lalu pada aplikasi sungguhan: "mati" meninggalkan warna tema apa adanya, "sedang" menggeser 57 sampai 143 dari 255 pada musik nyata, bar posisi hanya bergeser di Deck malam, dan mode hemat daya menghentikan pergeseran sepenuhnya.

### Tata letak berantakan saat jendela dikecilkan (2026-09-13)

Dilaporkan pemilik proyek: pada ukuran jendela paling kecil, judul kolom saling menindih, panel antrean memaksa lebarnya, strip jalur sinyal pecah dua baris, dan tombol kanan transport terdorong keluar layar.

**Akar masalahnya dua**: tidak ada tahap penyesuaian sama sekali (semua panel memaksa lebarnya, kolom menyempit sampai nol tapi tetap digambar), dan **ukuran minimum jendela dipasang dalam piksel fisik** padahal `tauri.conf.json` menyebutnya logis — di layar 125% minimum 880×560 itu sebenarnya 704×448. Rinciannya di `docs/DECISIONS.md`.

**Yang dikerjakan**:

- Semua ukuran jendela kini dalam piksel logis, dan minimumnya 820×600. Mini player ikut terkoreksi: selama ini 660×146 sebenarnya tampil 528×117 di layar 125%.
- Tahapan lebar ada di satu tempat (`ui/src/lib/layout.svelte.ts`): antrean punya kolom sendiri di ≥1160, sidebar berkata-kata di ≥1040, jadi ikon di 880–1039, dan jadi laci di bawah itu. Antrean dan laci yang menimpa hanya menutupi area konten, sehingga transport tetap terjangkau.
- Kolom daftar lagu dibuang menurut prioritas — tahun, lalu album, lalu artis — dengan judul dan durasi selalu bertahan, dan setiap sel dipotong elipsis.
- Strip jalur sinyal selalu satu baris: melepas angkanya, lalu memendekkan namanya, lalu melipat ReplayGain dan Limiter ke tombol "…".
- Transport selalu menyisakan tombol putar, posisi, dan volume; meter, cover, dan tombol tambahan mundur satu per satu.
- Halaman pengaturan, DSP & EQ, dan Sedang Diputar memakai container query terhadap lebar area konten.

**Cara verifikasi**: sebuah pemeriksa otomatis menjalankan aplikasi rilis di enam lebar jendela (1546, 1266, 1086, 946, 806, dan 686 piksel CSS — dua terakhir pada dan di bawah lantai minimum) dan tujuh halaman, lalu pada tiap kombinasi memeriksa empat hal di dalam halaman: tidak ada scroll mendatar, tidak ada elemen yang melewati kotaknya, tidak ada teks yang terpotong tanpa elipsis, dan **tidak ada dua elemen bersebelahan yang saling menindih**. Panel antrean, laci, dan kedua tombol "…" juga diperiksa dalam keadaan terbuka. Semuanya bersih, dan tangkapan layar tiap kombinasi disimpan.

Pemeriksaan tumpang tindih itu langsung berguna: ia menemukan cover Sedang Diputar duduk di atas judul lagu pada lebar sempit, karena baris grid tidak bisa menghitung tinggi dari `aspect-ratio`.

## M6. Playlist — selesai (2026-09-13)

**Kriteria selesai**: tes playlist pintar dan M3U8 lulus, dan playlist pintar ikut berubah saat library berubah.

| Kriteria | Hasil |
|---|---|
| Tes playlist pintar lulus | ✅ 7 tes integrasi di `crates/onsa-library/tests/playlists.rs` |
| Tes M3U8 lulus | ✅ ekspor–impor pulang pergi, relatif dan absolut, plus entri yang tidak ditemukan |
| Playlist pintar ikut berubah saat library berubah | ✅ lagu baru yang cocok masuk sendiri setelah scan, tanpa playlist-nya disentuh |
| Tes (§12) | ✅ 150 tes Rust dan 15 tes antarmuka |

### Yang dibuat

- **Skema versi 2**: tabel `playlists` dan `playlist_items`, lewat migrasi berversi, jadi library yang sudah ada ikut naik tanpa kehilangan apa pun. `playlist_items` memakai `(playlist_id, position)` sebagai primary key dan `ON DELETE CASCADE` ke `tracks`.
- **Playlist biasa** (SPEC §6.2): buat, ganti nama, gandakan, hapus, tambah, hapus baris, pindahkan baris, dan ganti isinya sekaligus. Lagu yang sama boleh dua kali.
- **Playlist pintar** (SPEC §6.3): aturan JSON (`Rules`) dikompilasi jadi **SQL berparameter**, dengan 13 kolom, 17 operator yang terikat jenis kolomnya, urutan (termasuk acak), dan batas. Isinya tidak pernah disimpan — selalu ditanyakan ulang, jadi ia mengikuti library.
- **M3U8 keluar dan masuk** (SPEC §6.4): ekspor menulis `#EXTM3U` dengan `#EXTINF` per lagu dan path relatif terhadap file playlist bila bisa; impor mencocokkan kembali ke library dan **melaporkan entri yang tidak ditemukan** alih-alih membuangnya.
- **Perintah dan antarmuka**: 15 perintah baru, halaman **Playlist** di sidebar, halaman satu playlist dengan tarik-lepas dan tombol naik/turun/hapus, **editor aturan** dengan pratinjau langsung, klik kanan sebuah lagu → **Tambah ke playlist**, dan tombol **simpan antrean sebagai playlist** di panel antrean.
- **Satu event** `library://playlists` memberi tahu antarmuka saat daftarnya berubah; daftar juga dimuat ulang saat library berubah, karena jumlah lagu playlist pintar ikut berubah dengan sendirinya.

### Cara verifikasi

- **Tes integrasi** dengan fixture yang dibuat saat tes berjalan, di folder beraksara Jepang dan berspasi: urutan playlist biasa bertahan lewat pindah-hapus-gandakan; lagu yang dibuang dari library ikut hilang dari playlist sementara file yang hanya *missing* tetap tinggal; aturan dikompilasi ke SQL tanpa satu pun nilai pengguna di dalam teksnya; `'; DROP TABLE tracks; --` sebagai nilai aturan tidak menyentuh library; `%` diperlakukan sebagai karakter, bukan wildcard; lagu baru yang cocok masuk sendiri ke playlist pintar setelah scan; dan M3U8 pulang pergi dalam path relatif, absolut, dan relatif yang naik keluar foldernya.
- **Pada build rilis** dengan library 620 lagu, dikendalikan lewat port debug WebView2 — 24 pemeriksaan, semuanya lulus: urutan playlist lewat perintah dan lewat tombol di antarmuka, lagu yang sama dua kali, memutar playlist dari baris yang diklik, menyimpan antrean, aturan pintar beserta batas dan pratinjaunya, suntikan SQL, editor aturan yang tidak menyimpan apa pun sampai disuruh, dan halaman playlist pada ukuran jendela terkecil.
- **M3U8 lewat dialog file yang sungguhan** (dijawab dari luar aplikasi lewat Win32): ekspor menulis file tanpa BOM dengan garis miring depan dan sepasang baris per lagu; impor membacanya kembali menjadi playlist dengan lagu yang sama dalam urutan yang sama, tanpa satu pun entri hilang.
- **Pemeriksa tata letak** dijalankan ulang dengan dua halaman playlist ikut di dalamnya: 6 lebar jendela × 10 halaman + 4 panel yang menimpa — 64 pemeriksaan, semuanya bersih.
- **Pemeriksaan**: `cargo fmt --check`, clippy `-D warnings`, `cargo test --workspace` (148 tes), dan `svelte-check` bersih.

### Temuan saat pengujian (sudah diperbaiki)

- **Dua bug ditangkap tesnya sebelum ada yang memakainya**: kolom "folder" memanggil fungsi SQL `parent_of` padahal yang terdaftar bernama `onsa_parent` (setiap aturan folder akan gagal), dan memindahkan baris playlist menabrak primary key-nya karena SQLite tidak menjanjikan urutan baris saat UPDATE.
- **Daftar lagu playlist pintar tidak tergambar**: halamannya memakai baris grid tetap, sementara baris pemberitahuannya hanya kadang ada, jadi daftarnya jatuh ke baris setinggi isinya sendiri dan mengerut jadi 30 piksel. Sekarang halamannya kolom flex. Ketahuan lewat tangkapan layar verifikasi, lalu ditutup dengan pemeriksaan tinggi daftar.
- **Jendela yang diminimalkan menimpa sesi dengan geometri omong kosong** — lihat di bawah.

### Perbaikan yang ikut masuk: sesi kehilangan ukuran jendela

Ketahuan saat memverifikasi M6, bukan dilaporkan. Sesi disimpan saat jendela kehilangan fokus; jendela yang **diminimalkan** kehilangan fokus juga, dan melaporkan ukuran nol di tempat jauh di luar layar. Yang tersimpan: `{"width":0,"height":0,"x":-25600,"y":-25600}` — dan Onsa berikutnya terbuka sekecil mungkin.

`WindowMode` sekarang menolak geometri yang tidak layak jadi jendela penuh dan menyimpan jendela terakhir yang layak; setiap ukuran yang dilewati jendela selagi terlihat dicatat, jadi meminimalkan tepat sebelum menutup tidak menghilangkan tempat terakhir yang sungguhan. Ditutup empat tes unit.

### Tertunda / belum diverifikasi

- **Linux**: halaman playlist dan dialog file belum dicoba lewat WSLg.
- **Uji coba oleh pemilik proyek** (langkahnya di `docs/arsip/UJI-M6.md`).
- Playlist belum bisa **ditarik-lepas dari daftar lagu**; menambahkan lewat klik kanan sudah ada, satu album atau satu artis sekaligus belum.
- Daftar playlist belum muncul **di dalam sidebar**; sidebar baru punya satu pintu masuk ke halamannya.
- **Folder pintar** (SPEC §6.5) dan ekspor playlist **saat keluar** belum dikerjakan.

## Perbaikan setelah uji coba M6 (2026-09-14)

### Tarik-lepas untuk mengurutkan tidak berfungsi

Dilaporkan pemilik proyek: mengurutkan playlist dengan tarik-lepas tidak jalan, hanya tombol panah.

**Akar masalahnya ada di Tauri.** Target file-drop miliknya memegang drag loop Windows, dan dokumentasinya sendiri menyebut bahwa mematikannya adalah syarat agar HTML5 drag-and-drop bekerja di Windows. Onsa membutuhkan file-drop untuk SPEC §13, jadi HTML5 drag-and-drop memang tidak tersedia — dan panel antrean punya masalah yang sama karena memakai API yang sama.

**Perbaikannya**: satu mekanisme berbasis pointer event (`ui/src/lib/reorder.ts`) dipakai antrean dan playlist, lengkap dengan garis penanda tempat jatuh, gulir otomatis di tepi daftar, dan **Alt+panah** sebagai jalan lewat keyboard. Rinciannya di `docs/DECISIONS.md`.

**Cara verifikasi** — dengan **mouse sungguhan**, digerakkan lewat Win32 di luar aplikasi, bukan lewat kejadian buatan di dalam halaman (itu justru melewati jalur OS yang rusak dan akan selalu "berhasil"):

- menjatuhkan baris pertama di paruh atas baris keempat menaruhnya tepat di atas baris itu; di paruh bawah, satu tempat lebih jauh;
- menariknya kembali ke depan mengembalikan urutan semula;
- klik-dua-kali tetap memutar baris yang ditekan dan tidak mengubah urutan;
- antrean ikut terurut dengan cara yang sama;
- Alt+panah memindahkan baris yang difokus.

Ditambah lima tes unit untuk hitungannya (`ui/src/lib/reorder.test.ts`).

### Lebar kolom yang bisa diatur

- Pembatas kolom bisa ditarik; lebarnya disimpan **per tampilan** (Lagu, Album, Artis, Genre, Folder, playlist, pencarian) dan pulih setelah aplikasi dibuka lagi.
- Menu di ujung kanan kepala tabel memilih kolom mana yang tampil, dengan satu jalan kembali ke bawaan.
- Panah kiri/kanan menggeser pembatas yang difokus, jadi ini pun tidak butuh tetikus.
- Lebar pilihan pengguna dihormati **selama muat**; kalau tidak, kolom dibuang menurut prioritas lama — tahun, lalu album, lalu artis — dan judul serta durasi selalu bertahan.

**Cara verifikasi**: delapan tes unit untuk hitungannya, dua tes Rust untuk penyimpanannya (termasuk setelan yang ditulis versi sebelum kolom ada), lalu pada aplikasi rilis dengan mouse sungguhan — 14 pemeriksaan: menarik pembatas melebarkan kolom (170 → 280 piksel), lebarnya tersimpan untuk daftar itu saja, daftar lain tetap memakai bawaannya, menu menyembunyikan kolom dan mengingatnya, pada jendela terkecil tidak ada kolom yang menindih atau menyempit di bawah batasnya, kolom yang dilebarkan melampaui ruang mendorong keluar yang berprioritas lebih rendah, dan jalan kembali ke bawaan mengembalikan semuanya. Susunan kolom juga diperiksa **setelah aplikasi benar-benar ditutup dan dibuka lagi**.

**Pemeriksa tata letak dijalankan ulang**: 6 lebar jendela × 10 halaman + 4 panel yang menimpa — 64 pemeriksaan, bersih. Ia menemukan satu bug nyata dalam proses: padding baris dan celah antar-sel tidak ikut dihitung, sehingga kepala tabel menjorok keluar tepat 88 piksel.

**Tes antarmuka sekarang ikut CI** (`npm test` di `ui/`, dengan `node --test`).

### Membawa lagu ke playlist, dan satu album sekaligus

Diminta bersama perbaikan tarik-lepas, karena mekanismenya sama.

- Sebuah baris daftar lagu bisa **ditarik ke playlist di sidebar**; sidebar sekarang menampilkan enam playlist yang terakhir berubah, lalu "Lihat semua". Sebuah lencana mengikuti kursor, dan playlist yang dilewati menyala.
- Halaman album, artis, genre, dan folder punya tombol **Tambah ke playlist** yang memasukkan seluruhnya sekaligus, termasuk ke playlist baru yang dibuat saat itu juga.

**Cara verifikasi**, dengan mouse sungguhan pada build rilis: membawa sebuah baris ke playlist di sidebar menambahkannya; melepasnya di tempat yang bukan sasaran tidak menambah apa pun; dan tombol di halaman album memasukkan ketiga lagunya sekaligus. Pemeriksa tata letak dijalankan ulang dengan sidebar yang sudah berisi playlist — 64 pemeriksaan, bersih.

### Awal M7: kunci layanan luar, klien HTTP, dan kolom aturan baru

- **Klien HTTP untuk seluruh proyek** masuk SPEC §1 sebagai keputusan terkunci: `reqwest` dengan TLS bawaannya (rustls), klien blocking. Satu tempat memegang aturannya — User-Agent, timeout koneksi dan total, batas ukuran jawaban, batas redirect, dan kegagalan yang dikembalikan sebagai nilai. URL tidak pernah masuk log, karena di situlah kunci API menumpang.
- **Kunci AcoustID** datang dari Pengaturan, variabel lingkungan `ONSA_ACOUSTID_API_KEY`, atau lingkungan saat build — yang pertama ada menang. Kunci tidak pernah kembali ke antarmuka; yang bisa ditanyakan hanya *apakah* ada dan *dari mana*. Halaman Pengaturan → Metadata punya sakelar internet yang **mati secara bawaan**, kolom kunci, dan tombol **Coba kunci** yang benar-benar bertanya ke AcoustID (lewat lookup `trackid`, jadi tidak perlu membaca audio sama sekali).
- **Lima kolom aturan baru** untuk mengumpulkan file yang perlu dirapikan: sample rate, kedalaman bit, bitrate, punya cover, punya tag artis. Pada library 624 lagu milik pemilik proyek: 455 lagu tanpa tag artis, 473 tanpa cover, 436 di atas 44,1 kHz, 114 di bawah 192 kbit/s.
- **Pratinjau aturan menampilkan delapan lagu pertama**, bukan hanya jumlahnya.

**Cara verifikasi**: 159 tes Rust dan 20 tes antarmuka; rantai kunci diperiksa pada aplikasi sungguhan (setelan menang atas lingkungan, mengosongkannya jatuh kembali, dan nilainya tidak muncul di jawaban perintah mana pun maupun di log); tombol Coba kunci menjawab `offline` saat sakelarnya mati dan `refused` untuk kunci palsu — jawaban sungguhan dari AcoustID, jadi jalur TLS-nya ikut terbukti; perintah itu berjalan di `spawn_blocking`, dan perintah lain tetap dijawab dalam 1 ms selagi ia menunggu. Pemeriksa tata letak dijalankan ulang (64 pemeriksaan) beserta pemeriksa khusus untuk editor aturan di tiga ukuran jendela.

**Temuan saat pengujian (sudah diperbaiki)**: `fileName()` disalin di tujuh komponen, dan satu salinannya kehilangan sebuah backslash sehingga path Windows tampil utuh sebagai judul lagu di pratinjau aturan. Sekarang fungsinya satu di `ui/src/lib/format.ts` dengan tesnya sendiri — kesalahan yang sama sempat terjadi dua kali dalam satu sesi.

### Pengaman metadata, sebelum apa pun ditulis (2026-09-14)

Diminta pemilik proyek sebagai syarat sebelum metadata otomatis dijalankan ke library sungguhan. Semuanya ada di lapisan library dan mesin, dengan tesnya, **sebelum** kode pencocokan ditulis.

| Yang diminta | Keadaannya |
|---|---|
| Batalkan ada dan teruji sebelum penulisan massal pertama, termasuk nama file yang sudah diubah dan dipindahkan | ✅ jurnal per batch, pembatalan mundur, mencakup override, tag di dalam file, dan pemindahan file |
| Mode uji coba di folder terbatas | ✅ `Scope` dengan folder; diperiksa dua kali untuk pemindahan |
| Tingkat keyakinan ditampilkan, yang rendah tidak tercentang otomatis | ✅ ambang 0,85; di bawah itu tidak satu pun field tercentang |
| Batas jumlah lagu per sekali jalan | ✅ bawaan 50, langit-langit keras 500 |
| Batas laju MusicBrainz dan AcoustID, tanpa membuat aplikasi tersendat | ✅ 1/detik dan 3/detik, ditunggu di thread pekerja |

**Yang dibuat**: skema versi 3 (`edit_batches`, `edit_steps`); `edits.rs` (cakupan folder, batas, penerapan berjurnal, pembatalan); `write.rs` (penulisan tag yang aman lewat salinan sementara, pembacaan ulang sebelum mengganti, pemindahan file); `rename.rs` (pola, dry-run, daftar bentrok, penerapan berjurnal); `proposal.rs` (model usulan dengan keyakinan); batas laju di `net.rs`.

**Cara verifikasi**: 186 tes Rust, di antaranya 12 tes integrasi khusus pengaman ini — run yang dibatasi folder tidak menyentuh folder lain, cakupan tidak bisa diakali lewat `..` atau nama folder yang mirip, batas per run ditaati, run bisa dibatalkan utuh (termasuk mengembalikan nilai override yang sebelumnya ada, bukan sekadar menghapusnya), penulisan ke file bisa dibatalkan dan file tetap bisa diputar sesudahnya, penulisan yang gagal tidak menyentuh file asli dan tidak meninggalkan sampah, rename punya dry-run yang mendaftar bentrokan, dan pemindahan bisa dikembalikan berikut path di library.

**Temuan**: lofty kehilangan tag ID3v2 di dalam WAV pada penulisan kedua berturut-turut. Pendekatan salin-lalu-ganti menghindarinya, dan pembacaan ulang sebelum penggantian menangkapnya seandainya kasus serupa muncul di format lain.

**Tertunda**: belum ada apa pun yang bisa diklik. Pengaman ini fondasi; pencocokan MusicBrainz/AcoustID, daftar usulan, dan tombol batalkan di antarmuka menyusul.

### Halaman Rapikan, diuji sendiri di folder buatan (2026-09-14)

Sesuai permintaan pemilik proyek: berkas ujinya dibuat sendiri, seluruh alurnya diuji sendiri sampai tuntas, dan cakupan foldernya dibuktikan mengunci — sebelum ia mencobanya.

**Antarmukanya** (`Rapikan` di sidebar, tanpa jaringan sama sekali): edit massal satu field, tulis ke file, dan ganti nama berpola. Ketiganya berjalan dengan pola yang sama — sebutkan yang diinginkan, baca ringkasannya, lalu tekan tombol yang ada **di bawah** ringkasan itu. Riwayat di bagian bawah bisa membatalkan tiap run.

- **Spanduk cakupan** selalu ada di atas pekerjaan. Dibatasi folder: warna aktif, nama folder besar, path lengkap di bawahnya. Tanpa batas: warna peringatan, tulisan "SELURUH LIBRARY", dan satu kalimat yang menyebutkan akibatnya.
- **Ringkasan** menyebut berapa lagu terkena, berapa nilai field berubah, berapa file ditulis ulang, berapa dipindah — dan berapa yang dilewati beserta alasannya (di luar folder, melewati batas, sudah sama, namanya bentrok).

**Berkas ujinya** dibuat dengan ffmpeg dari nada uji, bukan dari musik siapa pun, di folder sementara sistem — tidak di repo, tidak di folder musik: FLAC bercover dengan judul dan folder beraksara Jepang, MP3 bertag sebagian, M4A tanpa tag sama sekali, WAV bernama sangat panjang berspasi, OGG dengan tag berisi karakter yang tidak boleh ada di path (`AC/DC`, `B:Side`, `What? *Really*: yes`), dua MP3 yang akan mendarat di nama yang sama setelah rename, satu FLAC yang sengaja rusak, dan dua berkas di folder lain yang tidak boleh tersentuh.

**Pengujiannya** dijalankan terhadap **library sekali pakai** lewat `ONSA_DATA_DIR`, jadi library sungguhan pemilik proyek tidak pernah dibuka. Diperiksa sesudahnya: dua kali jalan terakhir memakai folder data sementara, dan tidak satu berkas pun di folder musik yang tersentuh.

36 pemeriksaan pada aplikasi rilis, semuanya lulus:

- berkas yang bukan berkas suara ditandai `failed` saat scan, dan saat penulisan ia **ditolak dengan alasan** sementara tujuh lainnya tetap ditulis;
- hanya lagu di dalam folder cakupan yang ditawarkan;
- **perintah yang diarahkan langsung ke berkas di luar folder ditolak** — nol perubahan, dihitung sebagai di luar cakupan, tidak ada run yang tercatat, dan lagu di luar itu tetap seperti semula;
- ringkasan dihitung sebelum apa pun terjadi, dan tidak mengubah apa pun;
- yang diterapkan sama persis dengan yang dikatakan ringkasan;
- tag di dalam berkas benar-benar berubah di disk (diperiksa dengan ffprobe, bukan dengan Onsa sendiri), dan berkas di luar folder tidak;
- pembatalan mengembalikan tag persis seperti semula, dan berkasnya masih bisa diputar;
- **membatalkan run yang sama dua kali ditolak**;
- rename ditampilkan lebih dulu: dua berkas yang akan bentrok ditandai dan tidak dijalankan, tag berisi `AC/DC` tidak berubah jadi dua folder, judul dan folder beraksara Jepang tersusun benar;
- pembatalan rename mengembalikan nama lama dan menghapus yang baru, berikut path di library;
- **setelah aplikasi ditutup dan dibuka lagi**: cakupan foldernya masih sama, run yang belum dibatalkan masih ada, bisa dibatalkan, dan berkasnya kembali persis seperti semula.

Pemeriksa tata letak dijalankan ulang dengan halaman ini ikut di dalamnya — 6 lebar × 11 halaman + 4 panel, bersih.

**Temuan**: regex pemisah path yang disalin di banyak komponen kehilangan sebuah backslash **empat kali dalam satu sesi**. Sekarang `fileName()` dan `relativeTo()` ada satu-satunya di `ui/src/lib/format.ts` dengan tesnya, dan tidak ada komponen yang menulis regex path lagi.

### Mencari tahu lewat internet: AcoustID, MusicBrainz, Cover Art Archive (2026-09-15)

Semuanya masuk lewat pintu yang sudah ada. Pencocokan hanya menghasilkan **daftar usulan**; yang dicentang dikirim ke perintah yang sama dengan editan manual, jadi cakupan folder, ringkasan sebelum tombol, dan riwayat yang bisa dibatalkan berlaku dengan sendirinya. Tidak ada jalur pintas — itu yang diuji, bukan sekadar diklaim.

**Pengelola program luar** (`onsa-downloader::programs`) dibuat sekali dan dipakai bersama: `fpcalc` sekarang, yt-dlp/ffmpeg/Deno di M10. Array argumen tanpa shell, `CREATE_NO_WINDOW` di Windows, tenggat dengan kill di ujungnya, keluaran dibaca di thread sendiri. Dicari di pilihan pengguna → folder `bin` Onsa → PATH sistem. Mengunduh binary-nya sendiri ditunda ke M10, tempat tiga program lain butuh pembongkaran arsip yang sama.

**Tingkat keyakinan menentukan perilaku.** Sidik suara memakai skor AcoustID; pencarian teks MusicBrainz ditahan di bawah ambang centang kalau tidak sama dengan judul *dan* artis yang ada di file; tebakan dari nama file bernilai 0,6 atau 0,35. Di bawah 0,85 tidak ada yang tercentang. Kalau sidik suara dan nama file berbeda, **keduanya ditampilkan dan tidak ada yang tercentang**; kalau usulan keduanya terlalu lemah untuk ditampilkan (misalnya berkas bernama `03 kosong` yang "berjudul" kosong), ia tidak dihitung sebagai perselisihan — kalau tidak, hampir semua lagu tanpa tag harus diputuskan satu per satu.

**Cover** diambil sekali per rilis, ditampilkan sebagai gambar lewat protokol `onsa://` sebelum disetujui, masuk ke database (bukan ke dalam berkas), dan bisa dibatalkan seperti perubahan lain. Menanamkan gambar ke dalam tag belum dikerjakan.

**Pengujiannya** memakai layanan tiruan yang berdiri di 127.0.0.1 dan `fpcalc` tiruan di folder `bin` sekali pakai. Alamat layanan hanya bisa dipindahkan ke loopback — di luar itu diabaikan dan dicatat — jadi seluruh alurnya diuji terhadap **build rilis**, lewat HTTP sungguhan dengan klien dan batas laju yang sama, tanpa key sungguhan, tanpa internet, dan tanpa menyentuh musik siapa pun. Berkas ujinya bertambah dua: nama unduhan tanpa tag, satu beraksara Latin dan satu beraksara Jepang.

48 pemeriksaan pada perintah, 18 pada antarmuka, semuanya lulus. Yang terpenting:

- **fitur internet mati = tidak ada satu pun permintaan** yang sampai ke layanan, dan tombolnya mati;
- mematikannya di tengah jalan **menghentikan run yang sedang berjalan**, dan yang sudah ditemukan tetap ada;
- lagu tanpa tag dikenali lewat suaranya, lengkap dengan tahun dari MusicBrainz, dan **sudah tercentang** karena keyakinannya 96%;
- lagu yang nama berkasnya bertentangan dengan suaranya **ditandai, dan tidak satu field pun tercentang**;
- nama berkas dibaca tanpa `[dQw4w9WgXcQ]` dan tanpa `(Official Video)`;
- berkas yang bukan berkas suara menyebut alasannya dan tidak menghentikan yang lain;
- usulan 55% ditampilkan tapi tidak tercentang;
- sampul tampil sebagai gambar yang benar-benar termuat, dipasang, lalu dibatalkan sampai kembali kosong;
- **aplikasi tetap menjawab dalam 2 ms** sementara layanan yang lambat membuat run berjalan puluhan detik;
- layanan yang mati di tengah jalan: run tetap selesai, tiap lagu menyebut apa yang terjadi, dan yang sudah selesai tidak hilang;
- ringkasan muncul hanya setelah diminta, tombolnya di bawah angka-angkanya, dan **mengubah satu centang langsung menghapus ringkasannya**;
- run yang diterapkan sebelum aplikasi ditutup **masih bisa dibatalkan setelah dibuka lagi**, sementara daftar usulannya sendiri tidak ikut disimpan;
- perintah yang diarahkan langsung ke berkas di luar folder tetap ditolak.

Pemeriksa tata letak dijalankan ulang dengan daftar usulan terbuka di dalamnya — 6 lebar × 12 halaman + 4 panel.

**Temuan**: heredoc bash di lingkungan ini memakan satu backslash, **untuk kelima kalinya dalam dua sesi** — kali ini di sebuah skrip uji, yang membuat folder cakupan menjadi omong kosong. Kebetulan itu membuktikan cakupannya tidak tertipu (nol lagu, nol perubahan), tapi pelajarannya tetap: berkas yang mengandung backslash ditulis lewat alat tulis berkas, tidak pernah lewat heredoc.

### Perapihan otomatis, tanpa jaringan (2026-09-15)

Chip kelima di halaman Rapikan: `Rapikan otomatis`. Library membaca dirinya sendiri dan menyebutkan apa yang akan ditulisnya berbeda — sisa nama unduhan yang menempel di judul, judul yang berteriak atau berbisik, `ft`/`FEAT`/`Featuring` yang jadi satu bentuk, nama artis yang tertulis beda-beda di library yang sama, dan album tanpa artis album. Tiap baris menyebut alasannya.

Diterapkan lewat pintu yang sama seperti sebelumnya: ringkasan dulu, tombol di bawahnya, riwayat yang bisa dibatalkan. Yang jelas perbaikan tercentang; yang menyangkut huruf besar-kecil tidak — sering kali itu memang ditulis begitu dengan sengaja, dan halaman itu mengatakannya.

Diuji pada folder buatan yang sama, 14 pemeriksaan pada perintah dan 9 pada antarmuka, semuanya lulus:

- nama yang ditulis tiga cara menetap pada ejaan yang dipakai paling banyak — dan **seri tidak menghasilkan usulan apa pun**;
- judul kehilangan `(Official Video)` dan berhenti berteriak, dengan dua alasan tercantum;
- `Mina ft Lilith` menjadi `Mina feat. Lilith`;
- tidak ada satu pun usulan untuk lagu di luar folder cakupan;
- yang diterapkan sama persis dengan ringkasannya, file di disk tidak tersentuh, dan pembatalan mengembalikan ejaan lamanya;
- bertanya lagi sesudahnya tidak menemukan lagi apa yang baru saja diperbaiki.

**Temuan dari melihat daftarnya sendiri**: baris pertama mengusulkan `AC/DC → Ac/Dc`. Satu kata dalam satu jenis huruf sama seringnya adalah cara menulis nama, bukan teriakan; sekarang usulan huruf besar-kecil hanya berlaku untuk frasa dua kata atau lebih. `LILITH` dan `deadmau5` ikut selamat karena aturan yang sama.

### Skema tema diperdalam, dan tiga tema terang (2026-09-18)

**Skemanya** kini lima lapis, bukan tiga (SPEC §9.3). Yang bertambah: warna tepi (`color.edge`), bentuk kontrol (`soft`, `square`, `pill`, `bevel`), bingkai panel (`hairline`, `inset`, `raised`, `none`), gaya baris daftar (`plain`, `lines`, `stripes`), scrollbar (`thin`, `classic`, `hidden`), tooltip (`plain`, `panel`), dialog (`flat`, `raised`, `titled`), dan gerak (`motion.fast`, `motion.slow`, `motion.ease`).

Aturannya: **kalau sebuah tema butuh sesuatu, skemanya yang diperdalam, bukan kodenya yang diberi pengecualian.** Tidak ada satu pun aturan CSS yang menyebut nama tema. Dan tiap field baru default-nya persis seperti tampilan Onsa sebelum field itu ada — ada tesnya, supaya tema yang sudah ditulis siapa pun tidak berubah sendiri.

Tema boleh mengatur tempo, tidak boleh mengatur perangai: kedua durasi dijepit ke rentang yang tetap cepat, dan keempat kurva yang tersedia dibuktikan tidak memantul.

Onsa juga menggambar **tooltip-nya sendiri** sekarang untuk catatan pendek di atas instrumen; tooltip sistem tetap dipakai untuk path panjang.

**Tiga tema bawaan yang lama** kini menyebutkan dirinya lewat kosakata baru itu: Kaca asap lembut dan cekung dan bergerak pelan; Kokpit kaca bersudut siku, timbul, dan bergerak patah; Deck malam bertepi timbul, berbaris belang, dengan scrollbar yang bisa dipegang pakai sarung tangan.

**Tiga tema baru** (atas persetujuan pemilik proyek, SPEC §1 diperbarui jadi enam bawaan — tiga gelap, tiga terang; Onsa tetap membuka dengan yang gelap):

- **Kubikel biru** — kantor awal 2000-an: panel krem-abu, kontrol siku bertepi timbul, bilah judul dialog biru, scrollbar lebar, garis tipis antar baris.
- **Kilau milenium** — plastik bening: kontrol kapsul, kaca, glow, playhead merah muda, baris berselang-seling.
- **Musim dingin utara** — pagi bersalju: putih kebiruan, meter jarum bermuka krem, aksen tembaga, panel sedikit cekung, label kapital kecil.

Ketiganya **terinspirasi, bukan meniru**: tidak ada logo, ikon, wallpaper, atau aset asli dari mana pun, dan namanya tidak menyebut produk atau negara. Tidak ada font baru — enam font yang sudah dibundel dipilih ulang untuk masing-masing watak.

**Diperiksa**: keenam tema dibuka satu per satu dan dibuktikan benar-benar memakai apa yang dikatakannya (atribut di root, token bernilai, tepi yang benar-benar timbul, garis baris yang benar-benar ada); nama dialog dibuktikan terbaca di atas bilahnya di keenam tema; dan pemeriksa tata letak dijalankan ulang dua kali lagi — sekali di tema berscrollbar lebar, sekali di tema terang — 6 lebar × 13 halaman + 4 panel, bersih.

**Temuan**: sebuah backslash hilang lagi, kali ini dimakan template literal JavaScript di skrip pemeriksa, membuat regex-nya diam-diam tidak pernah cocok sehingga pemeriksaan kontras membaca latar yang salah. Pelajarannya sama dengan heredoc: di tempat yang memproses escape, jangan menulis regex — pemeriksaannya ditulis ulang tanpa satu backslash pun.

## M7a. Metadata — selesai (2026-09-18)

**Kriteria selesai** (SPEC §15): tes metadata lulus, termasuk simulasi kegagalan penulisan.

| Kriteria | Hasil |
|---|---|
| Tes metadata lulus | ✅ 23 tes integrasi di `crates/onsa-library/tests/edits.rs`, ditambah tes unit `write`, `rename`, `clean`, `auto`, `edits` |
| Simulasi kegagalan penulisan | ✅ `a_write_that_fails_leaves_the_original_alone`: berkas yang tidak bisa dibaca lofty ditolak, aslinya tetap **byte per byte** seperti semula, dan tidak ada berkas sementara yang tertinggal di sebelahnya |
| Tes (§12) | ✅ 273 tes Rust dan 29 tes antarmuka; `cargo fmt --check`, clippy `-D warnings`, dan `svelte-check` bersih |
| CI | ✅ hijau di windows-latest dan ubuntu-latest |

Milestone ini ditutup sebagai **M7a** atas keputusan pemilik proyek (2026-09-18): sisa §8 yang belum dikerjakan dicatat sebagai **M7b** di bawah, dan **editor tag satuan pindah ke M8** karena lirik adalah salah satu field yang diedit di sana — membangun editornya dua kali tidak masuk akal.

### Yang dibuat

- **Skema versi 3 dan 4**: `edit_batches` dan `edit_steps` — catatan apa yang Onsa ubah, supaya bisa dikembalikan. `track_id` sengaja bukan foreign key: catatannya harus hidup lebih lama daripada baris track-nya. Versi 4 melebarkan catatan itu agar bisa memuat sampul.
- **Tiga lapis yang bisa dibatalkan** (SPEC §8): editan masuk `overrides` dulu (tidak ada berkas yang tersentuh), "tulis ke berkas" aksi kedua, memindahkan berkas aksi ketiga. Pembatalan menuruni tangga yang sama, langkah terakhir lebih dulu.
- **Penulisan aman**: salin ke berkas sementara di folder yang sama, tulis, `fsync`, **baca ulang setiap field sebelum menggantikan aslinya**, lalu rename atomik. Bila gagal di mana pun, yang asli tidak pernah tersentuh.
- **Rename berpola dengan dry-run**: pola `{album_artist}/{album}/{track:02} {title}`, karakter yang tidak boleh ada di path diganti (termasuk pemisah path di dalam nilai tag, supaya `AC/DC` tidak menjadi dua folder), bentrokan ditampilkan dan tidak dijalankan, dan rencananya disusun ulang di backend saat diterapkan.
- **Pengaman** (diminta pemilik proyek sebelum apa pun ditulis): cakupan folder yang selalu terlihat, batas per sekali jalan (50, langit-langit 500), ringkasan sebelum tombol, dan riwayat yang bisa dibatalkan — termasuk setelah aplikasi ditutup dan dibuka lagi.
- **Halaman Rapikan** dengan lima pekerjaan: edit massal, tulis ke berkas, ganti nama berpola, **rapikan otomatis** (tanpa jaringan), dan **cari data online**.
- **AcoustID, MusicBrainz, dan Cover Art Archive** di belakang pintu yang sama persis: pencocokan hanya menghasilkan usulan, dan yang dicentang dikirim ke perintah yang sama dengan editan manual. Tingkat keyakinan menentukan apa yang tercentang sendiri; dua sumber yang berbeda ditampilkan berdua tanpa satu pun tercentang.
- **Pengelola program luar** (`onsa-downloader::programs`), dibuat sekali untuk M7 dan M10.
- **Klien HTTP tunggal** (SPEC §1): User-Agent, timeout, batas ukuran jawaban, batas laju per layanan, dan kegagalan yang dikembalikan sebagai nilai.

### Cara verifikasi

Semuanya di `docs/PROGRESS.md` bagian-bagian di atas: 36 pemeriksaan untuk halaman Rapikan, 48 + 19 untuk pencarian online, 14 + 9 untuk perapihan otomatis — seluruhnya terhadap **build rilis** dengan library sekali pakai (`ONSA_DATA_DIR`), berkas uji buatan sendiri, dan layanan tiruan di loopback. Tag diperiksa dengan ffprobe, bukan dengan Onsa sendiri.

### M7b — utang §8 yang belum dikerjakan (selesai 2026-12-06, lihat catatan tanggal itu)

Dikerjakan **setelah M10 penuh**, atas keputusan pemilik proyek:

- **Sampul belum bisa dihapus atau diekspor.** Sekarang hanya bisa diganti (dari Cover Art Archive).
- **Sampul belum ditanam ke berkas.** Yang ada baru pointer di database plus thumbnail 128/512 di cache; aturan §8 "gambar besar diperkecil dulu, maksimal 1200 px, dengan opsi mempertahankan asli" belum berlaku karena belum ada yang menulis gambar ke tag.
- **"(beragam)" belum ada.** Edit massal menyetel satu nilai untuk semua lagu; field yang nilainya berbeda antar-lagu belum ditampilkan sebagai "(beragam)" dan dibiarkan.
- **Empat field belum bisa di-override**: nomor trek total, nomor disk total, dan komentar. (Lirik ikut M8.)

### Pindah ke M8

- **Editor tag satuan (per lagu)** — lirik adalah salah satu field di dalamnya.

## M10a. Pengambil binary dan yt-dlp — selesai (2026-09-18)

Dikerjakan lebih awal atas keputusan pemilik proyek (lihat `docs/DECISIONS.md`): bagian M10 yang menentukan rilis pertama, dikerjakan sebelum M8.

**Kriteria selesai M10** belum terpenuhi seluruhnya — itu milik M10b. Yang sudah terpenuhi dari kriteria itu:

| Kriteria M10 | Keadaan |
|---|---|
| URL satu video diunduh sampai muncul di library | ✅ diuji ujung ke ujung terhadap build rilis |
| URL satu playlist | ⏳ pratinjau playlist sudah ada dan bisa dicentang per item; antrean paralel M10b |
| Tidak ada jendela konsol di Windows | ✅ `CREATE_NO_WINDOW` di semua proses luar sejak pengelola program dibuat |
| Tombol batal menghentikan semua proses turunan | ✅ Job Object di Windows, process group di Linux — diuji dengan menghitung proses sebelum, saat, dan sesudah |
| Pengelolaan binary: persetujuan, checksum, opsi program sistem, versi | ✅ untuk berkas tunggal (yt-dlp). Update = unduh ulang. Deno dan ffmpeg (arsip) M10b |

### Yang dibuat

- **Pengambil binary** (`onsa-downloader::install`): katalog sumber resmi yang **ditulis di kode** (URL, nama berkas di daftar checksum, perkiraan ukuran), pembacaan `SHA2-256SUMS`, dan pemasangan yang menulis ke berkas sementara, `fsync`, memberi izin jalan di Unix, lalu rename. **Yang checksum-nya tidak cocok tidak ditulis ke mana pun.**
- **Halaman Unduhan** dengan persetujuan §7.1 sejak awal: nama, sumber, perkiraan ukuran, lalu tombol — tidak ada yang diambil sebelum ditekan. Program yang berbentuk arsip menyebutkan dirinya begitu, bukan diam-diam hilang. Opsi "pakai program sistem" ada di halaman itu, dan nilainya datang dari yang tersimpan, bukan dari tebakan.
- **Pengambilan bertahap** lewat klien HTTP yang sama dengan seluruh proyek, dengan batas ukuran, laporan kemajuan, dan tombol hentikan.
- **Penghentian sampai ke anak-anaknya** (`onsa-downloader::platform::Group`): Job Object di Windows (dengan `KILL_ON_JOB_CLOSE`, jadi unduhan tidak hidup lebih lama daripada Onsa) dan process group di Linux. Tidak ada dependensi baru: `windows-sys` dan `libc` sudah ada di pohon dependensi.
- **Aliran baris** (`onsa-downloader::runner`): tiap baris yt-dlp dibaca saat dicetak, stderr dikuras di thread sendiri supaya pipa penuh tidak membuat semuanya berhenti, dan permintaan berhenti dijawab di antara baris.
- **yt-dlp** (`src-tauri::ytdlp`): pratinjau `-J --flat-playlist` (satu video maupun playlist), argumen §7.2 **di satu tempat** supaya prioritas format yang harus berubah di M11 satu baris, parser progres yang toleran (baris asing masuk log, tidak menggagalkan apa pun), dan `--print after_move:filepath` sebagai satu-satunya sumber nama berkas hasil.
- **Antrean** satu per satu di memori, dengan status per baris (menunggu, sedang diunduh, selesai, gagal, dihentikan), kecepatan, dan sisa waktu. Berkas yang selesai diserahkan ke library, jadi lagunya langsung muncul.

### Cara verifikasi

**Berkas uji dibuat sendiri dan dilayani dari mesin ini**: sepotong nada 90 detik dibuat dengan ffmpeg lalu disajikan lewat HTTP di 127.0.0.1, dengan varian yang sengaja lambat. Jadi seluruh alur unduhan diuji tanpa mengambil musik siapa pun dan tanpa bergantung pada layanan mana pun.

- **Pengambil binary, 15 pemeriksaan**: halaman menyebut sumber dan ukuran sebelum apa pun terjadi; yt-dlp benar-benar diunduh dari rilis resminya; **hasilnya dibandingkan byte per byte dengan checksum yang diterbitkan rilis itu** (diperiksa di luar Onsa, dengan hash sendiri); tidak ada `.part` atau `.old` tertinggal; versinya terbaca; memasang ulang mengganti; opsi program sistem berpengaruh; program yang belum bisa dipasang ditolak.
- **yt-dlp, 16 pemeriksaan**: URL ditanyakan tanpa mengunduh; yang bukan alamat web ditolak; antrean menerima, berjalan, dan selesai; berkasnya benar-benar ada, utuh, di folder yang disebutkan; **muncul di library**; lalu unduhan lambat dihentikan — **jumlah proses yt-dlp dan ffmpeg sebelum dan sesudah sama**, dan barisnya menyebut dirinya dihentikan.
- **Antarmuka, 8 pemeriksaan**: bagian URL muncul hanya setelah yt-dlp ada; daftar isinya bisa dicentang; catatan "konversi tidak menambah kualitas" muncul hanya saat konversi dipilih; antrean menunjukkan yang sedang berjalan lalu selesai.
- **Pemeriksa tata letak** dijalankan ulang dengan halaman Unduhan di dalamnya.

### Temuan saat pengujian (sudah diperbaiki)

- Bar kemajuan menggambar **penuh** selama panjang berkas belum diketahui — terbaca seperti sudah selesai. Sekarang kosong sampai ada yang bisa diisi.
- Dua pembacaan daftar program bisa berjalan bersamaan, dan yang lambat bisa mendarat di atas yang baru — saklar "pakai program sistem" tampak tidak berfungsi. Sekarang jawaban yang lebih baru selalu menang.
- Saklar itu juga digambar dari tebakan, bukan dari yang tersimpan; sekarang nilainya ikut dalam jawaban yang sama dengan daftarnya.
- Daftar programnya kosong selama beberapa detik pertama (memeriksa versi tiap program butuh waktu), tanpa mengatakan apa-apa. Sekarang ia mengatakannya.

### Belum dikerjakan (M10b)

- Deno dan ffmpeg: keduanya arsip, jadi butuh pembongkar arsip beserta keputusan dependensinya.
- Antrean paralel (bawaan 2) dan antrean yang disimpan di database.
- Menanyakan apakah folder keluaran mau ditambahkan ke library bila ia di luar library (sekarang hasil unduhan selalu ditaruh di dalam folder library pertama, dan Onsa menolak mengunduh bila belum ada folder library sama sekali).
- Tombol update khusus yt-dlp (`yt-dlp -U`) — sekarang "perbarui" berarti mengunduh ulang rilis terbaru, yang hasilnya sama.

## M8. Lirik dan editor tag satuan — selesai (2026-09-19)

Termasuk **editor tag satuan**, pindahan dari M7 atas keputusan pemilik proyek: lirik salah satu field yang diedit di sana, jadi membangunnya dua kali tidak masuk akal.

**Kriteria selesai M8** ("lirik `.lrc` lokal dan lirik dari LRCLIB tampil sinkron, dan offset tersimpan") terpenuhi, diuji ujung ke ujung terhadap build rilis.

### Yang dibuat

- **Format LRC** (`onsa-lyrics::lrc`): parser yang memaafkan apa yang benar-benar ditulis orang — beberapa waktu dalam satu baris, titik dua di tempat titik, tag tentang berkas (`[ti:]`, `[offset:]`), baris yang urutannya terbalik, timing per kata `<mm:ss.xx>`, dan berkas yang bukan UTF-8. Tidak ada yang ditolak, dan yang tak terbaca tetap jadi baris teks, bukan hilang.
- **Empat sumber, yang terdekat lebih dulu** (`src-tauri::lyrics`): suntingan sendiri → `.lrc` di sebelah lagu → tag di dalam lagu → LRCLIB. Tiga yang pertama dibaca tiap kali lagu berganti (membaca berkas kecil lebih murah daripada mengingat); hanya yang keempat yang keluar dari mesin ini.
- **LRCLIB** (`onsa-lyrics::lrclib`): pertanyaan dan pembacaan jawaban ada di crate; yang mengambil adalah klien HTTP yang sama dengan seluruh proyek. Yang dikirim hanya artis, judul, album, dan durasi. Hasil pencarian yang durasinya meleset lebih dari tiga detik dianggap rekaman lain.
- **Cache dan offset dalam satu baris** (migrasi 5). Yang diingat hanya jawaban dari internet — termasuk "tidak ada liriknya", supaya lagu itu tidak ditanyakan terus. Offset yang disetel pendengar hidup lebih lama daripada liriknya: mengganti atau melupakan lirik tidak menghapus setengah detik yang disetel dengan telinga.
- **Panel kanan jadi dua tab** (Antrean / Lirik, SPEC §9.2), dan lirik yang sama muncul besar di layar Sedang Diputar. Baris yang sedang dinyanyikan memakai warna yang di seluruh jendela berarti "di sini"; klik baris untuk melompat; lirik menggulir sendiri, kecuali saat pendengar sedang menggulirnya.
- **Tombol ± per lagu** menggeser lirik terhadap lagu (0,25 detik sekali tekan, dijepit ±30 detik) dan nilainya tersimpan.
- **Menyimpan `.lrc` di sebelah lagu**, baik lewat tombol maupun otomatis untuk hasil dari internet (opsional, mati secara bawaan) — supaya liriknya jadi milik pendengar dan tetap ada tanpa internet.
- **Pengaturan → Lirik**: satu saklar untuk jaringan (mati secara bawaan) dan satu untuk menyimpan `.lrc`. Mematikannya juga **menghentikan pencarian yang sedang di udara**: apa pun yang kembali dibuang, tidak disimpan dan tidak ditampilkan.
- **Editor tag satuan** (`src-tauri::editor`): sepuluh field termasuk lirik, dengan tanda pada yang nilainya milik Onsa dan tombol untuk mengembalikannya ke isi berkas. Suntingan masuk ke `overrides` dulu; "tulis ke berkas" tetap tombol terpisah. Cakupan satu jalannya adalah **folder lagu itu sendiri**, jadi editor yang terbuka atas satu lagu tidak bisa menyentuh yang lain. ReplayGain ditampilkan dan tidak ditawarkan untuk diubah.
- **Lirik jadi field tag biasa**, jadi undo, riwayat, dan "tulis ke berkas" dipakai bersama. ID3 menyimpannya di `USLT`, Vorbis dan MP4 di nama biasa; format yang tidak bisa menampungnya (RIFF INFO di WAV) membuat penulisan **ditolak**, bukan liriknya diam-diam hilang.

### Cara verifikasi

**Berkas uji dibuat sendiri**: lima nada tiga detik dibuat dengan ffmpeg dan ditandai (`lirik uji/`), satu dengan `.lrc` di sebelahnya, satu dengan lirik tertanam di tag, satu yang liriknya hanya ada di layanan tanpa waktu, satu yang tidak dikenal siapa pun, dan satu yang liriknya **hanya** ada di layanan dan **bersinkron**. LRCLIB berdiri di 127.0.0.1. Tidak ada musik siapa pun yang disentuh dan tidak ada yang keluar dari mesin ini.

- **Dari perintah, 43 pemeriksaan**: urutan sumber (yang terdekat menang, termasuk atas layanan); tag `[ti:]` tidak jadi baris lagu; waktu terbaca benar; dengan jaringan mati **tidak ada satu pun permintaan** dan "cari lagi" ditolak; dengan jaringan hidup jawabannya kembali seketika sementara layanan ditanya di thread lain; jawabannya diingat dan tidak ditanyakan berulang; **layanan yang mati tidak dicatat sebagai "lagu ini tidak punya lirik"**, dan liriknya datang sendiri setelah layanan kembali; mematikan jaringan saat pencarian di udara membuang hasilnya; offset tersimpan dan dijepit; `.lrc` bisa ditulis dan langsung jadi sumbernya; editor menyimpan ke Onsa tanpa menyentuh berkas (**diperiksa dengan ffprobe di luar Onsa**), lalu menulis ke berkas saat diminta, dan satu jalannya bisa dibatalkan lewat riwayat yang sama.
- **Dari jendela, 22 pemeriksaan**: dua tab di panel kanan; lagu tanpa lirik mengatakannya; baris yang sedang dinyanyikan menyala dan berpindah saat lagu berjalan; klik baris melompat; tombol ± menggeser dan jendela menyebut berapa; layar Sedang Diputar menampilkan lirik yang sama; menu klik-kanan membuka editor; sepuluh field; menyimpan mengatakan "berkas belum diubah"; mengembalikan ke isi berkas jalan; lirik yang diketik di editor muncul di panel tanpa berganti lagu; halaman pengaturan menyebut apa yang dikirim.
- **Editor di jendela terkecil, 6 pemeriksaan** (686×483 dan 1000×700): tidak ada yang tumpah, tidak ada yang menggulir ke samping, tombol tetap terjangkau.
- **Kriteria selesai M8 diuji tersendiri, 8 pemeriksaan**: lagu yang liriknya tidak ada di mana pun kecuali di layanan menerima lirik **bersinkron**, tiap barisnya punya waktu sendiri, baris yang sedang dinyanyikan menyala di jendela dan berpindah saat lagu berjalan, dan **offset yang disetel masih ada setelah jendela dimuat ulang**.
- **Pemeriksa tata letak** dijalankan ulang dengan halaman Pengaturan → Lirik di dalamnya: ALL CLEAR.

### Temuan saat pengujian (sudah diperbaiki)

- **Layanan yang menjawab 503 dianggap menjawab.** `ask_json` menelan status, jadi layanan yang tumbang terlihat persis seperti layanan yang berkata "tidak ada liriknya" — dan lagunya dicatat tak berlirik gara-gara jaringan sedang buruk satu menit. Status kini ikut dibawa, dan tiap pemanggil menentukan artinya sendiri.
- **Lirik memakai warna lampu.** Satu blok lirik mengambil amber yang seharusnya untuk indikator, jadi semua baris berteriak dan baris yang sedang dinyanyikan tidak punya sisa untuk membedakan diri. Sekarang lirik adalah teks; yang sedang dinyanyikan memakai warna "di sini".
- **Jawaban yang salah urutan.** Panel menjawab "pencarian lewat internet mati" padahal pertanyaan pertama pendengar adalah "ada liriknya tidak?". Sekarang yang pertama dijawab dulu, yang kedua ditambahkan di bawahnya.
- **Lirik yang baru diketik tidak sampai ke panel** sampai lagunya berganti. Panel kini ikut mendengarkan kabar "library berubah" yang sudah dikirim editor.
- **Dialog panjang mendorong tombolnya sendiri keluar layar.** `max-height: 100%` pada panel tidak punya tinggi pasti untuk dijadikan persentase. Diperbaiki di `Modal` yang dipakai bersama, jadi semua dialog ikut benar.

### Belum dikerjakan

- **Total trek, total disk, dan komentar** belum bisa di-override, jadi belum ada di editor — bagian dari **M7b** (bersama hapus/ekspor sampul dan aturan 1200 px), dikerjakan setelah M10 penuh.
- **Edit banyak lagu sekaligus lewat editor ini** (dengan "(beragam)") juga M7b; edit massal yang sudah ada tetap lewat halaman Perapihan.
- Timing per kata dibaca dan disimpan, tapi belum digambar per kata — barisnya yang menyala, bukan katanya.

## Penyiapan rilis v1 (2026-09-19)

Tidak ada fitur baru. Tiga hal: menyisir janji yang tidak bisa ditepati, menjalankan dari keadaan benar-benar baru, dan membangun rilis untuk kedua sistem.

### Janji yang dicabut atau ditepati

Temuan lengkap dan keputusannya ada di `docs/DECISIONS.md`. Yang terbesar: **unduhan gagal seluruhnya di mesin tanpa ffmpeg** — termasuk format "Asli" yang tidak mengonversi apa pun — karena `-x` dan penanaman metadata/sampul semuanya pekerjaan ffmpeg. Sekarang ketiganya hanya diminta bila ffmpeg ada; tanpa ffmpeg audionya diambil apa adanya dan halamannya mengatakan apa yang hilang. Selain itu: ffprobe digabung ke baris ffmpeg, Deno dihapus dari daftar, kata "belum" diganti keterangan cara memasang sendiri, prioritas format tidak lagi punya penadah yang bisa membawa Opus, alasan gagal dibawa sampai ke jendela, dan rujukan `docs/PROGRESS.md` di editor tag dihapus.

**Cara verifikasi**: aplikasi dijalankan dengan PATH yang benar-benar bersih (`C:\Windows\system32;C:\Windows`), jadi yt-dlp pun tidak bisa menemukan ffmpeg di mana pun — satu-satunya bukti yang berlaku, karena mematikan "pakai program sistem" hanya menghentikan Onsa mencari, bukan yt-dlp. 12 pemeriksaan: daftar berisi dua program, konversi dilaporkan tidak tersedia, "Asli" terunduh sampai muncul di library, konversi yang tetap diminta hanya tidak dikonversi, dan kegagalan menyebut alasannya dengan kalimat. Lalu 5 pemeriksaan di mesin yang **punya** ffmpeg: tag tertanam kembali ada dan konversi ke MP3 tetap jalan.

### Dari keadaan benar-benar baru

Tanpa database, tanpa pengaturan, tanpa folder library, dan dengan PATH bersih:

- Layar pertama muncul, menolak mulai sebelum ada folder, dan menunjukkan keenam tema sebelum dipilih.
- Ke-15 halaman dibuka satu per satu, **dua kali**: dalam bahasa Inggris dan dalam bahasa Indonesia. Semuanya terbuka, mengatakan sesuatu yang benar untuk library kosong, tidak ada yang menggulir ke samping, tidak ada kunci kamus yang bocor ke layar, dan tidak ada yang melempar kesalahan.
- Sedang Diputar tidak bisa dibuka saat tidak ada yang diputar — tombolnya mati, bukan membuka layar kosong. Mini player terbuka dan mengembalikan jendela.

### Build rilis

Ditambahkan `.github/workflows/release-build.yml`, dijalankan hanya bila diminta.

- **Windows**: biner rilis dijalankan dari PATH bersih sepanjang pengujian di atas. Tidak ada `vcruntime`/`msvcp` di antara 27 DLL yang diimpornya — hanya DLL sistem Windows dan penerus UCRT, jadi tidak perlu Visual C++ redistributable dan tidak perlu toolchain.
- **Linux**: dibangun di runner Ubuntu yang bersih, lalu **dijalankan di Ubuntu 26.04** (WSLg) dari salinan artefak: 123 pustaka, **tidak ada yang hilang**, jendela bernama "Onsa" benar-benar terbuka, database dan log dibuat, dan mesin audio membuka output ALSA.

Catatan: build Linux tidak bisa dijalankan langsung di WSL mesin ini karena jaringan WSL-nya mati (cargo tidak bisa mengunduh crate), jadi yang membangun adalah CI dan yang dijalankan adalah artefaknya.

## v1.0.1 — enam perbaikan dari sesi audit (2026-09-19)

Tidak ada fitur baru dan tidak ada yang diambil dari v1.1. Semuanya berasal dari sesi audit: hal-hal yang Onsa lakukan tanpa berkata apa-apa kepada orang yang tidak punya penulisnya di sebelahnya.

### Yang diperbaiki

- **Database yang tidak bisa dibuka kini punya jendela.** Sebelumnya `setup()` Tauri mengembalikan `Err` dan prosesnya mati sebelum satu jendela pun ada: mengklik ikon tidak menghasilkan apa-apa, dan satu-satunya keterangan ada di berkas log yang tidak diketahui siapa pun. Sekarang kegagalannya ditangkap, jendelanya tetap dibuka, dan isinya (`startup.rs`, `StartupTrouble.svelte`) membedakan **dua hal yang berbeda**: database dari Onsa yang lebih baru (skemanya dikenali, versinya di depan) dan database yang tidak terbaca. Keduanya menyebutkan apa yang terjadi, di mana berkasnya, dengan tombol untuk membuka foldernya, apa yang bisa dilakukan, dan kalimat mentah dari mesinnya di bagian yang bisa dibuka. **Onsa tidak menghapus dan tidak memperbaiki database itu sendiri** — itu data pengguna, dan jendelanya mengatakan bahwa tidak ada yang disentuh.
- **Berkas lagu yang hilang ditandai, bukan didiamkan.** Saat mesin audio gagal membuka berkas, Onsa sudah mengatakannya di transport; yang belum ada adalah tanda di barisnya. Sekarang `Library::mark_missing` dipanggil dari jalur kegagalan pemutaran (hanya bila berkasnya memang tidak ada di disk), lalu kabar "library berubah" dikirim supaya daftarnya ikut berubah tanpa memindai ulang.
- **`downloads.notAUrl` akhirnya sampai ke layar.** Kalimatnya sudah ada di kamus sejak lama tapi tidak punya kode kesalahan yang mengantarkannya. Ditambah `NotAUrl` dan `UrlRefused`, jadi "itu bukan alamat web" dan "yt-dlp tidak bisa membaca URL itu" adalah dua kalimat yang berbeda. Pesannya ditaruh di bagian URL, bukan di tempat pesan bersama, karena yang di sana terhapus tiap kali status program dibaca ulang.
- **Berkas tema yang cacat mengeluh di layar.** Pembacanya sudah mencatat tiap berkas yang gagal di log, lengkap dengan nama dan alasannya; yang belum ada adalah jalan ke jendela. `read_user_dir` kini mengembalikan daftar keluhan bersama temanya, dan Pengaturan → Tampilan menampilkannya. Di halaman yang sama ada **tombol untuk menyalin tema yang sedang dipakai** ke folder tema sebagai titik mulai — sebelumnya orang harus menulis JSON tema dari nol tanpa contoh.
- **Alasan gagal menulis tag tidak lagi kosong.** Kalimatnya dulu berisi tempat untuk alasan yang tidak pernah diisi. Sekarang alasannya dibawa dari `report.failed[0]` dan ditampilkan di bawahnya; kalimat utamanya tidak lagi punya lubang.
- **Halaman Library mengatakan batasnya.** Satu baris: folder belum bisa dihapus di versi ini.

### Cara verifikasi

Tiap perbaikan diuji dengan cara yang sama persis seperti waktu ditemukan, pada aplikasi yang berjalan, bukan lewat tes.

- **Database**: berkas `library.db` ditimpa dengan teks yang bukan SQLite → jendela terbuka dan berkata "Onsa tidak bisa membuka pustakanya" dengan jenis `unreadable`. Lalu `PRAGMA user_version` dinaikkan ke angka di depan skema yang dikenal → jendela yang sama dengan kalimat yang lain, jenis `fromNewerOnsa`. Tombol foldernya membuka Explorer di tempat yang benar, dan berkas databasenya **tidak berubah** sesudahnya (ukuran dan isinya diperiksa dari luar Onsa).
- **Berkas lagu hilang**: mengganti nama berkas di folder yang sama ternyata dibaca pengintai folder sebagai **perpindahan** — dan memang begitu, berkasnya masih ada. Jadi diuji dua kali lagi: (a) berkasnya disalin ke luar lalu dihapus → barisnya berbunyi "Tiga hilang" dalam hitungan detik, dan kembali normal setelah berkasnya dikembalikan dan dipindai ulang; (b) lagu di drive yang **dicabut saat Onsa berjalan** (`subst`), yaitu satu-satunya jalur di mana pengintai folder tidak melihat apa pun dan hanya mesin audio yang tahu → transport berkata "Lagu tidak bisa diputar dan dilewati: lagu.flac" dan barisnya jadi `missing`.
- **URL**: menempel "halo dunia ini bukan alamat" → "Itu bukan alamat web." dan kalimatnya **tetap ada** setelah enam detik (inilah yang dulu terhapus). Menempel alamat yang tidak bisa dibaca yt-dlp → "yt-dlp tidak bisa membaca URL itu." Dua kalimat berbeda untuk dua keadaan berbeda.
- **Tema**: dua berkas cacat ditaruh di folder tema yang sebenarnya (`%APPDATA%\io.github.mufuyumoku.onsa\themes`) — satu JSON terpotong, satu kosong → keduanya muncul di Pengaturan → Tampilan dengan nama berkas dan alasan dari parsernya. Tombol salin menghasilkan `tema-saya.json` di folder itu dan halamannya mengatakan berkas apa yang dibuat. Berkas ujinya dihapus lagi sesudahnya.
- **Menulis tag**: berkas dikunci dari proses lain (`FileShare.None`) lalu "tulis ke berkas" ditekan → "Tidak bisa menulis ke berkas." dengan alasan dari sistem operasi di bawahnya.
- **Halaman Library**: kalimatnya ada di layar.

### Dua temuan audit yang ternyata salah, dan itu salahku

- **"Berkas hilang tidak dikatakan di transport"** — Onsa mengatakannya, dan sudah sejak sebelum v1.0.0: "Lagu tidak bisa diputar dan dilewati: 03 Tiga.flac". Pemeriksaku mencari kata Indonesia sementara jendelanya sedang berbahasa Inggris, jadi yang kulaporkan adalah keheningan pemeriksaku sendiri. Yang benar-benar kurang hanyalah tanda di barisnya, dan itulah yang diperbaiki.
- **"Tema cacat didiamkan"** — log-nya memperingatkan per berkas, dengan nama dan alasan. Berkas ujiku kutaruh di `<ONSA_DATA_DIR>/config/themes`, tempat yang tidak pernah dibaca Onsa: `ONSA_DATA_DIR` mengalihkan data, cache, dan log, tapi folder tema selalu di folder konfigurasi aplikasi yang sebenarnya. Yang benar-benar kurang adalah jalan dari log ke layar, dan contoh untuk memulai.

### Ditunda ke v1.1

- **Pesan mentah yt-dlp** masih muncul apa adanya untuk sebab yang belum diterjemahkan.
- **Folder library yang hilang** (drive dicabut, folder dipindah) masih butuh pindai ulang manual; belum ada yang mengatakannya sendiri.
- **Baris ffmpeg di halaman Unduhan versus saklar "pakai program sistem"**: keduanya benar sendiri-sendiri tapi belum menjelaskan hubungannya.
- **Tur atau menu bantuan** untuk pemakai pertama kali.

### Perilaku yang belum diketahui

- **Disk penuh saat mengunduh atau saat menulis tag** belum bisa diuji di mesin ini, jadi belum diketahui apa yang dikatakan Onsa. Penanganannya tidak dikarang tanpa bisa diuji; dicatat di sini sampai ada cara mengujinya.

## v1.1 — Onsa menjelaskan dirinya (2026-09-20)

Tidak ada kemampuan baru. Tujuannya satu: orang yang baru pertama membuka Onsa bisa memakainya tanpa bertanya kepada pemiliknya dan tanpa membaca README.

### 1. Layar pertama menyebutkan apa saja yang ada

Sesudah scan selesai, layar pertama menambahkan satu langkah penutup, **"Selebihnya"**: tiga baris, masing-masing satu kalimat, dengan nama halamannya bisa diklik — Rapikan, Unduhan, dan Lirik. Bukan tur berlangkah banyak: satu layar, bisa dilewati lewat tombol "Buka library" tepat di bawahnya, dan bisa dibuka lagi dari halaman Bantuan. Layar itu kini tahu kalau ia dibuka ulang: langkah penutupnya langsung terlihat, kalimat pembukanya berganti, dan tombolnya jadi "Tutup".

**Cara verifikasi**: dijalankan dari keadaan benar-benar baru — tanpa database, tanpa pengaturan, tanpa folder library. Layar demi layar: layar pertama (Inggris), bahasa diganti dari layar itu juga, dialog folder Windows yang sungguhan dijawab dengan jalur folder musik, scan, lalu langkah penutupnya muncul. Mengklik "Rapikan" benar-benar membuka halaman Rapikan, bukan sekadar menutup layar pertama. Diulang di jendela terkecil (686×483): tidak ada gulir ke samping dan tombol terakhirnya tetap terjangkau.

### 2. Bantuan dua lapis

**Lapis 1**: tombol tanda tanya di sudut yang sama di semua halaman, membuka panel berisi halaman itu saja — satu paragraf "untuk apa", tiap kontrol dengan kalimatnya sendiri, apa yang terjadi pada berkas asli bila halaman itu bisa menyentuhnya, dan batasan yang berlaku di sana. Panelnya berdiri di kolom sendiri bila jendelanya ≥900 px dan menumpuk di atas halaman bila tidak, tanpa scrim dan tanpa jebakan fokus. Nama kontrol di bantuan memakai kunci kamus yang dipakai kontrol itu sendiri, jadi bantuannya selalu menyebut kata yang benar-benar ada di layar.

**Lapis 2**: halaman Bantuan di navigasi. Daftar isi 25 entri (tiap halaman, halaman rincian, hasil pencarian, dan tiga perabot tetap jendela); mengklik satu membuka halamannya sekaligus penjelasannya. Di bawahnya hal-hal yang tidak menempel di satu halaman: urutan empat sumber lirik dan geseran per lagu, isi berkas tema `.json` dengan contoh yang bisa disalin, arti "belum ditulis ke berkas" beserta daftar empat hal yang bisa menyentuh berkas, yt-dlp dan ffmpeg, batasan versi ini, cara menyalakan log debug dan mengirimnya, dan tombol membuka layar pertama lagi.

**Cara verifikasi**: tiap halaman dibuka satu per satu dengan **library kosong dan library terisi**, panelnya dibuka, isinya dibaca apa adanya. Lalu pemeriksaan yang lebih keras: tiap kontrol di layar didaftar dan dicocokkan dengan isi panelnya — 206 kontrol di 25 halaman (library terisi) dan 142 kontrol di 20 halaman (library kosong), **nol yang belum disebut**. Kontrol yang namanya data (judul lagu, nama album, nama artis, nama halaman di daftar isi) diwakili satu entri umum, dan aturan perwakilan itu tertulis di pemeriksanya serta ikut tercetak per kontrol. Pemeriksaan itu menemukan 54 kontrol yang tidak tersebut; semuanya diperbaiki, bukan ditambal: tiap pilihan di dalam sebuah setelan kini disebut namanya, tiap tahap jalur sinyal disebut, dan tiga entri baru ditambahkan.

**Tidak menghalangi halaman**: di jendela 686×483 dengan panel menutupi sebagian baris lagu (352 dari 657 px yang terlihat), lagu itu diklik dua kali lewat bagian yang tersisa dan benar-benar diputar, sementara panelnya tetap terbuka. Di empat lebar (1400, 1000, 880, 686): tidak ada gulir ke samping, panel tidak pernah menutupi baris atas, tombol tutupnya bekerja.

**Istilah**: seluruh teks bantuan disisir untuk kata yang harus dijelaskan dulu. *offset*, *sidecar*, *transcode*, dan *gapless* tidak dipakai sama sekali; *tag*, *scan*, *cakupan*, *genre*, dan *.lrc* selalu dijelaskan di kalimat yang sama.

### 3. Dua sisa audit

- **Alasan gagal unduh** kini punya sembilan sebab berkalimat manusia, dan **kalimat asli yt-dlp disimpan di balik "Lihat detail"**. Berlaku juga di pemeriksaan URL ("Lihat isinya"), tempat orang pertama kali bertemu penolakan — dulu semuanya dijawab satu kalimat umum dan kalimat yt-dlp dibuang ke log.
- **Baris ffmpeg** tidak lagi berkata "dari sistem" saat saklar program sistem dimatikan. Sekarang: "ada di sistem, dipakai yt-dlp sendiri", dengan kalimat yang menjelaskan bahwa saklar itu hanya mengatur program yang dijalankan Onsa, sementara yt-dlp mencari ffmpeg atas namanya sendiri.

**Cara verifikasi**: lima alamat yang benar-benar gagal pada aplikasi yang berjalan — bukan alamat sama sekali (0,5 dtk), situs tak dikenal yt-dlp (4,6 dtk), alamat tanpa yang menjawab (3,6 dtk), alamat yang menjawab 404 (1,5 dtk), dan alamat yang menjawab 500 (1,5 dtk) — masing-masing dengan kalimatnya di layar dan kalimat yt-dlp di balik "Lihat detail". Lalu saklar program sistem dimatikan dan dinyalakan lagi sambil membaca baris yt-dlp dan ffmpeg.

**Yang belum bisa dibuktikan**: empat sebab lain (butuh masuk akun, ditolak karena negara, ditolak situs 403, terlalu banyak permintaan 429) hanya diuji lewat pola terhadap kalimat yt-dlp yang sudah dikenal bentuknya, karena membuktikannya berarti menyentuh situs berhak cipta. Dicatat untuk dibuktikan di v1.2.

### 4. Folder library yang hilang

Halaman Library menanyakan ke disk tiap folder — saat daftarnya dibaca, dan **setiap empat detik selama halaman itu terbuka**, karena sebuah drive bisa dicabut sementara halamannya di layar. Folder yang tidak ada ditandai di daftar, dengan kalimat tentang sebabnya dan apa yang bisa dilakukan. **Tidak ada data yang dihapus**: foldernya tetap terdaftar, lagunya tetap di library.

**Cara verifikasi**: sebuah drive dibuat dengan `subst`, ditambahkan sebagai folder library, lalu dicabut sungguhan selagi halaman Library terbuka — tanpa menyentuh apa pun, halamannya berkata "tidak ada di tempatnya" dalam **2,6 detik**. Sesudah itu diperiksa dari luar: foldernya masih terdaftar, lagunya masih ada, statusnya masih `ok`. Drive dicolokkan lagi, "Scan ulang" ditekan seperti yang disuruh kalimat di layar, dan halamannya kembali normal.

### Belum dikerjakan

- Tur berlangkah banyak: memang tidak dibuat, atas permintaan pemilik proyek.
- Paket untuk tester (installer Windows, berkas untuk tester, dan pembuktian tiap jalur internet terhadap layanan sungguhan) adalah v1.2.

## v1.2 — paket untuk tester (2026-09-21)

Tidak ada fitur baru. Tiga hal: membuktikan tiap jalur internet terhadap layanan aslinya, membuat berkas pemasang untuk Windows, dan menulis berkas untuk relawan tester.

### A. Tiap jalur internet, terhadap layanan sungguhan

Selama ini semuanya diuji terhadap layanan tiruan di 127.0.0.1 — itu tetap dipertahankan untuk CI, karena CI tidak boleh bergantung pada internet. Sebelum diserahkan, tiap jalur dibuktikan sekali terhadap layanan aslinya, di mesin uji tanpa satu pun pengalihan `ONSA_*_URL`.

| Jalur | Hasil | Lama |
|---|---|---|
| Pengambil binary | yt-dlp 2026.08.19 dari rilis resminya, di mesin yang belum punya apa-apa | 2,5 detik |
| yt-dlp | satu lagu dari Internet Archive sampai muncul di library dan diputar | 3,6 dtk membaca isi + 61,8 dtk mengunduh |
| MusicBrainz | dua lagu dikenali; release-group id yang dijawabnya sama dengan yang tertulis di halaman sumbernya | 9,1 dtk untuk 4 lagu |
| Cover Art Archive | sampul 500×500 diambil dan ditawarkan sebagai usulan | bagian dari 9,1 dtk itu |
| AcoustID | kunci diterima layanannya (`works`); **lagu tidak dikenali** — lihat "yang tidak terbukti" | 0,6 dtk |
| LRCLIB | 21 baris bersinkron, baris pertama 5,06 dtk, terakhir 113,3 dtk, baris yang dinyanyikan menyala | 1,0 dtk |

**Checksum diperiksa dari luar Onsa**: SHA-256 berkas yang ditulis Onsa sama persis dengan yang diterbitkan `SHA2-256SUMS` rilis yt-dlp itu.

**Sumber unduhan**: [HAZE 077] Faustino Goyena — *De Neatins* (HAZE netlabel, 2009) di Internet Archive, halamannya menyatakan lisensi **Creative Commons Attribution-Noncommercial-No Derivative Works 3.0**. Rilis netlabel, bukan situs berbagi video, dan bukan karya yang diambil tanpa izin.

**Kalau layanannya lambat atau menolak** (dibuktikan lewat layanan tiruan yang menjawab 403, 429, 503, dan yang menjawab sangat lambat): unduhan menyerah di 23 dtk, lirik di 21 dtk, "Cari data online" di 61 dtk untuk satu lagu, "Coba kunci" di 30 dtk. Semuanya berakhir dengan kalimat yang bisa ditindaklanjuti, tidak ada yang menggantung. 403 dan 429 — dua sebab yang di v1.1 baru berupa pola — kini terbukti diterjemahkan dengan benar.

### Tiga cacat yang ditemukan pengujian ini

1. **"Coba kunci" menjawab "AcoustID menerima kunci ini" kepada layanan yang sedang tumbang.** Status HTTP-nya tidak dilihat sama sekali. Sekarang hanya 2xx dan 400 (cara AcoustID menolak permintaan) yang dibaca sebagai jawaban tentang kunci; sisanya "tidak bisa dihubungi".
2. **Panel lirik berkata "Tidak ada lirik untuk lagu ini" ketika layanannya tidak bisa dihubungi.** Yang tercatat di database sudah benar sejak M8 — kegagalan tidak pernah diingat — tapi jendelanya tidak punya cara tahu. Sekarang: "Layanan liriknya tidak bisa dihubungi. Lagunya mungkin punya lirik; coba lagi nanti."
3. **Kegagalan mengunduh program luar berakhir sebagai "Detailnya ada di log".** Sebabnya sudah diketahui dan dibuang di tengah jalan. Sekarang sama seperti kegagalan mengunduh lagu: kalimat yang menyebut sebab dan menyuruh coba lagi, dengan kalimat asli di balik "Lihat detail".

### Yang tidak bisa dibuktikan jujur

- **AcoustID mengenali satu lagu dari bunyinya.** fpcalc dipasang (Chromaprint 1.6.1 resmi), sidik jari dihitung, permintaan terkirim dan dijawab — tapi dua rekaman yang boleh dipakai (lagu netlabel itu dan nada uji buatan sendiri) memang tidak ada di basis data AcoustID. Jalurnya terbukti sampai "layanan menjawab"; "lagu dikenali" tidak, karena membuktikannya berarti memegang rekaman komersial orang.
- **Ditolak karena butuh masuk akun, dan ditolak karena negara.** Keduanya sengaja tidak dipaksakan: mengujinya berarti sengaja mencari sumber yang diproteksi. Keduanya tetap berupa pola yang belum terbukti.

### B. Berkas pemasang Windows

`Onsa_1.1.0_x64-setup.exe`, **11,6 MB**, dari build rilis. Dipasang per pengguna ke `%LOCALAPPDATA%\Onsa` — **tidak butuh hak administrator**, tidak menyentuh Program Files, dan pemasangannya selesai dalam 5 detik.

- **Tidak butuh toolchain apa pun.** Binernya meminta 27 DLL, semuanya milik Windows; **tidak ada satu pun runtime Visual C++** (`vcruntime*`, `msvcp*`), hanya penerus UCRT yang memang bagian dari Windows 10 dan 11.
- **Dijalankan dari keadaan benar-benar baru** — data folder kosong, dan PATH hanya `C:\Windows\system32;C:\Windows`, jadi tidak ada yt-dlp dan tidak ada ffmpeg: layar pertama muncul, folder dipilih, 5 lagu terbaca, lagu diputar, dan strip jalur sinyal menunjukkan rantai yang sebenarnya. Halaman Unduhan menyebut keduanya "belum ada" dan menjelaskan cara memasang masing-masing.
- **Nama benar di tiga tempat**: jendela pemasang "Onsa Setup", pintasan Start Menu "Onsa", judul jendela aplikasinya "Onsa", dan di daftar program: Onsa 1.1.0.
- **Dua hal diperbaiki setelah diperiksa**: berkas pemasangnya semula memakai ikon bawaan NSIS (gambar globe Nullsoft), sekarang memakai ikon Onsa; dan di daftar program ia semula tercatat dengan penerbit "github" (dari bagian tengah identifier), sekarang "MufuyuMoku".
- **Pencopotan bersih**: sesudah uninstaller dijalankan, folder pemasangan, pintasan Start Menu, dan entri di daftar program ketiganya hilang.

**SmartScreen**: berkasnya **tidak ditandatangani** (`NotSigned`) — menandatanganinya butuh sertifikat berbayar. Ditandai sebagai berkas yang diunduh dari internet (Mark of the Web) lalu dijalankan, di mesin ini **tidak muncul peringatan SmartScreen**; proses SmartScreen memang berjalan, jadi berkasnya dinilai dan dibiarkan lewat. Itu tidak bisa dijadikan janji: keputusan SmartScreen bergantung pada reputasi berkas itu di layanan Microsoft, setelan Windows di mesin yang memakainya, dan berkas ini sudah beberapa kali dijalankan di mesin ini. Berkas tak bertanda tangan yang baru biasanya memang dihadang. Karena itu `docs/UNTUK-TESTER.md` tetap menjelaskan peringatan itu beserta apa yang harus diklik.

**Sebersih apa lingkungan ujinya**: Windows Sandbox tidak ada di Windows 11 Home, dan membuat akun pengguna baru butuh hak administrator — jadi pemasangannya diuji di mesin pengembang ini sendiri, dengan data folder baru dan PATH yang dibersihkan. Yang membuktikan "tidak butuh toolchain" bukan lingkungan itu melainkan daftar DLL yang diminta binernya.

### Kunci AcoustID di dalam build rilis

**Build rilis di mesin ini membawa kunci AcoustID pemiliknya ke dalam binernya.** `keys.rs` memakai `option_env!`, yang dibaca saat kompilasi: variabel `ONSA_ACOUSTID_API_KEY` yang ada di lingkungan mesin ini ikut tertanam. Diperiksa tiga kali: kunci itu ada di dalam `onsa.exe` hasil build, ada di dalam salinan yang dipasang berkas pemasang, dan salinan yang dipasang itu — dijalankan tanpa kunci apa pun di lingkungannya — berkata `source: "build"`, yaitu "Memakai kunci yang dipasang saat build".

Artinya: berkas pemasang yang dibangun sambil variabel itu ada akan memberi tiap tester kunci pribadi pemiliknya, yang bisa dibaca siapa pun dari binernya. Build kedua dibuat dengan variabel itu dikosongkan, dan di situ kuncinya tidak ada di mana pun: halaman Metadata berkata "Belum ada kunci. Pengenalan lewat AcoustID tidak akan berjalan."

**Apa yang dilihat tester tanpa kunci dan tanpa fpcalc**: halaman Metadata menyebut keduanya belum ada, menjelaskan kuncinya gratis beserta tempat mengambilnya, dan menyebut fpcalc ada di paket Chromaprint. Halaman Rapikan menampilkan dua kalimat sebelum apa pun dijalankan: "Belum ada API key AcoustID. Tanpa itu, pencocokan lewat suara tidak bisa jalan." dan "fpcalc belum terpasang. Tanpa itu, hanya lagu yang sudah bertag yang bisa dicari." Tombol "Mulai cari" tetap hidup, dan menjalankannya tetap berguna: dari lima lagu uji, empat mendapat usulan dari MusicBrainz lewat keterangan lagunya; hanya yang memang perlu dikenali dari bunyinya yang kembali dengan sebab `noKey`.

### Berkas pemasang datang dari CI, bukan dari mesin pemilik

Karena build lokal membawa kunci pemiliknya, berkas pemasang untuk orang lain tidak lagi dibuat di mesin itu. `release-build.yml` sekarang juga berjalan pada tag versi, membangun berkas pemasang Windows, dan mengunggahnya sendiri ke Rilis GitHub — jadi berkas yang sampai ke tester adalah berkas yang dibangun CI, tanpa melewati mesin siapa pun.

Yang membuktikan tidak ada kunci di dalamnya ada tiga lapis, saling bebas:

1. **Penjaga saat kompilasi** di `keys.rs`: dengan `ONSA_KEYLESS` disetel, kompilasi **gagal** kalau ada kunci yang akan ikut tertanam. Diuji dua arah di mesin pengembang — dengan kunci di lingkungan, `cargo build` berhenti dengan pesan "this build was told to carry no keys, but an AcoustID key was in the build environment"; tanpa kunci, build jalan seperti biasa.
2. **Satu tes biasa** yang mengatakan hal yang sama saat dijalankan, dijalankan CI sesudah build.
3. **Langkah di workflow** yang memeriksa lingkungannya sendiri sebelum apa pun dibangun, dan berhenti kalau salah satu variabel kunci berisi sesuatu.

Versi dinaikkan ke **1.2.0**, karena berkas pemasang bernama 1.1.0 padahal isinya sudah lewat tag v1.1.0.

### Rilis v1.2.0

Tag `v1.2.0` memicu `release-build.yml`, yang membangun berkas pemasang Windows dan mengunggahnya sendiri ke Rilis GitHub: <https://github.com/MufuyuMoku/onsa/releases/tag/v1.2.0>

`Onsa_1.2.0_x64-setup.exe`, **12.141.112 bita (11,58 MB)**, sha256 `8604ab5032b6a1a41f560d0266253bd5b84e0c2035b65eac017f3b60436902d5`.

Diperiksa sesudah terbit, bukan sebelum:

- Berkas yang diunduh dari halaman rilis **sama persis** dengan yang dibangun CI — sha256 keduanya cocok, jadi tidak ada yang melewati mesin siapa pun di tengah jalan.
- Di log CI: ketiga variabel kunci kosong sebelum apa pun dibangun, dan tes `a_keyless_build_has_no_key_built_in` lulus pada build rilis itu sendiri.
- Berkas pemasang itu dipasang, dan salinan hasilnya — dijalankan tanpa kunci apa pun di lingkungannya — berkata `{"acoustid":{"present":false,"source":"none"}}`. Di daftar program: Onsa 1.2.0, penerbit MufuyuMoku. Pencopotannya bersih.

## 2026-09-25 · v1.3-a: memperbaiki pemilihan fpcalc

Tombol "Pilih berkasnya" dulu menerima berkas apa pun, termasuk berkas lagu. Sesudah itu tiap kegagalan sidik suara terbaca seolah-olah berkas lagunya yang bermasalah. Lima hal diperbaiki, dan semuanya diperiksa pada aplikasi yang benar-benar berjalan, bukan hanya lewat tes.

**1. Berkas yang dipilih diperiksa dengan menjalankannya.** `onsa_downloader::identify` menjalankan berkas itu dengan tanda versinya, dengan tenggat sepuluh detik, array argumen, dan tanpa shell seperti semua proses luar lainnya. Jawabannya harus dibuka oleh nama programnya sendiri. Kalau gagal, pilihannya ditolak dan tidak disimpan.

**2. Jendela pemilih berkas menyebut yang dicari.** Di Windows nama berkasnya sudah terisi `fpcalc.exe` dan saringannya `fpcalc.exe (*.exe)` — dibaca langsung dari kontrol jendelanya: `Edit [1148]: fpcalc.exe`, `ComboBox [1136]: fpcalc.exe (*.exe)`. Di Linux tidak ada ekstensi yang bisa disaring, jadi di sana penjaganya hanya nomor 1.

**3. Kegagalan fpcalc dan kegagalan berkas lagu dipisah.** `Failure::BadFingerprinter` baru, dengan kalimatnya sendiri yang menyebut fpcalc dan mengatakan berkas lagunya tidak apa-apa. fpcalc ditanya sekali di awal tiap putaran; kalau yang di tempatnya bukan fpcalc, tidak ada lagu yang disalahkan.

**4. Tombolnya bernama "Cari fpcalc…"**, dengan letak yang biasa di Windows dan di Linux tertulis di bawahnya.

**5. Panduannya diperbarui**: panel bantuan halaman Metadata menyebut pemeriksaan itu, dan halaman Bantuan mendapat bagian sendiri untuk fpcalc — apa dia, dia tidak wajib, di mana mencarinya, dan kenapa berkas yang salah ditolak di tempat.

### Apa yang benar-benar dicoba pada aplikasi yang berjalan

Satu mesin uji tersendiri: data folder sendiri, folder musik berisi dua berkas yang dibuat saat itu juga dengan ffmpeg (satu bertuliskan keterangan, satu tanpa keterangan apa pun), dan `PATH` yang dibersihkan sehingga tidak ada fpcalc di mana pun.

- **Berkas lagu ditunjuk sebagai fpcalc** — lewat jendela pemilih berkas yang sungguhan, dijawab dengan jalur berkas `nada uji.flac`. Yang muncul di layar: "Berkas ini bukan fpcalc. Pilihannya tidak disimpan. Yang dicari adalah program fpcalc, bukan berkas lagu dan bukan program lain." Dan sesudahnya backend tetap berkata fpcalc belum ada — pilihannya memang tidak tersimpan.
- **Program sungguhan tapi bukan yang ini**: ffmpeg yang asli ditunjuk sebagai fpcalc — ditolak.
- **Program sungguhan yang memang benar**: ffmpeg yang asli ditunjuk sebagai ffmpeg — diterima, dan versinya ikut terbaca. Pemeriksaannya bukan "tolak semuanya".
- **Berkas yang salah duduk di tempat fpcalc**: sebuah program lain disalin ke folder program milik Onsa dengan nama `fpcalc.exe` — jalan yang tidak lewat tombol mana pun. Halaman Metadata berkata "fpcalc ada berkasnya, tapi bukan fpcalc". Putaran "Cari data online" atas kedua lagu berakhir dengan kalimat yang sama untuk keduanya: "Tidak bisa dicari lewat suara: berkas yang ditunjuk sebagai fpcalc tidak bisa dijalankan atau bukan fpcalc. Berkas lagu ini sendiri tidak apa-apa." Tidak ada lagu yang disalahkan.

### fpcalc yang sungguhan: terbukti (2026-09-25)

Saat v1.3-a ditutup, fpcalc yang asli tidak ada di mesin ini dan tidak diunduh — SPEC §7.1
waktu itu hanya menyebut yt-dlp, ffmpeg dan Deno. Jalur "program asli diterima" waktu itu
hanya dibuktikan dengan ffmpeg asli lewat kode yang persis sama, dan dengan kalimat versi
fpcalc yang dibaca dari sumber Chromaprint sendiri (`src/cmd/fpcalc.cpp`):
`fprintf(stdout, "fpcalc version %s (FFmpeg %s %s %s)\n", ...)`.

**Sekarang sudah dijalankan sungguhan.** Pemilik proyek memasang `fpcalc.exe` dari rilis
resmi Chromaprint, memilihnya lewat tombol "Cari fpcalc…", dan menjalankan pengenalan lewat
suara sampai berhasil. Pemeriksaan menerima fpcalc yang asli, seperti yang diharapkan.

Yang tersisa sebagai risiko yang diketahui: kalau suatu hari Chromaprint mengubah kalimat
versinya, fpcalc yang sungguhan akan ditolak.

`cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` dan `npm run check` bersih.

## 2026-09-25 · v1.3-b: rencana di dokumen, lisensi dependensi, tombol halaman resmi

### 1. Dokumen

- **`SPEC.md` §15** mendapat garis rilis baru di paragraf pembukanya (perubahan urutan kedua, 2026-09-25) beserta enam milestone baru: **M13** pengelolaan folder sumber, **M14** panel Sedang diputar, **M15** daftar sumber unduhan di Bantuan, **M16** tampilan, **M17** lirik lanjutan, **M18** video. Tiap milestone menyebut isinya dan "Selesai bila" yang bisa dicoba orang di aplikasi yang berjalan, di kedua OS.
- **`SPEC.md` §7.1** menambahkan fpcalc dari rilis resmi Chromaprint ke daftar sumber, beserta aturan untuk rilis yang tidak menerbitkan checksum (sidik SHA-256 tersimpan di kode, berkas yang tidak cocok ditolak), catatan bahwa unduhan otomatisnya masuk M10b memakai pembongkar arsip yang sama dengan ffmpeg dan Deno, dan aturan persetujuan yang sama.
- **`SPEC.md` §16**: lisensi proyek **ditahan** dengan alasannya, dan ikon final dibuat pemilik proyek dengan versi 16 dan 32 px yang diserahkan terpisah.
- **`PROGRESS.md`** dan **`README.md`**: garis rilis ditulis ulang sesuai kenyataan — v1.1 bantuan di dalam aplikasi, v1.2 paket tester — lalu v1.3 sampai v1.7.
- **v1.3-a**: "fpcalc asli diterima" tidak lagi berstatus belum terbukti. Pemilik proyek memasang fpcalc.exe dari rilis resmi Chromaprint, memilihnya lewat "Cari fpcalc…", dan menjalankannya sampai berhasil.

### 2. Pemeriksaan lisensi dependensi

`deny.toml` baru dan satu job `licences` di CI yang menjalankan `cargo deny check licenses`.
Izin: MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, Unicode-3.0, MPL-2.0.

**Hasil pemeriksaan pertama** (cargo-deny 0.20.2, atas Windows dan Linux sekaligus, semua fitur):

- **Tidak ada GPL, LGPL, atau AGPL di mana pun di pohon dependensi.** Itu pertanyaan yang sebenarnya, dan jawabannya bersih.
- Tujuh crate "tanpa lisensi" adalah crate Onsa sendiri. Semuanya `publish = false`, jadi dihitung privat.
- **Dua crate ditolak**, keduanya bukan copyleft:
  - **`notify` 8.2.0 — CC0-1.0.** Penyerahan ke domain publik; dalam praktiknya lebih permisif daripada MIT dan tidak meminta apa pun dari aplikasi di sekitarnya. Ia pengintai folder, dan kodenya memang ikut di dalam Onsa (`onsa-library`).
  - **`target-lexicon` 0.12.16 — Apache-2.0 WITH LLVM-exception.** Apache-2.0 dengan pengecualian yang **menambah** izin, dan ia **dependensi build saja**: masuk lewat `system-deps` di bawah binding GTK di Linux, jadi kodenya tidak pernah sampai ke biner yang dijalankan orang.

Tidak ada dependensi yang diganti. Keduanya ditulis sebagai pengecualian di `deny.toml`, dikunci ke versi persis dan diberi alasannya, sambil menunggu keputusan pemilik proyek; kenaikan versi salah satunya akan membuat pemeriksaan berhenti lagi dan menanyakan ulang.

### 3. Tombol "Buka halaman unduhan resmi"

Di tiga tempat: halaman Pengaturan → Metadata (saat fpcalc belum ada atau bukan fpcalc), halaman Rapikan (di sebelah kalimat "fpcalc belum terpasang"), dan halaman Unduhan (di baris program yang belum bisa diunduh Onsa sendiri, hari ini ffmpeg).

Yang dikirim ke backend adalah nama program; alamatnya tetap di `install::release_page`. Di Linux, nama paket distronya ikut ditampilkan di bawah tombol (fpcalc: `libchromaprint-tools`), karena Onsa sudah mencari program di PATH.

**Diperiksa pada aplikasi yang berjalan**, dengan menekan tombolnya dan melihat jendela apa yang muncul:

| Ditekan dari | Jendela browser yang terbuka |
|---|---|
| Pengaturan → Metadata | "Releases · acoustid/chromaprint — Google Chrome" |
| Rapikan | "Releases · acoustid/chromaprint — Google Chrome" |
| Unduhan, baris ffmpeg | "Releases · BtbN/FFmpeg-Builds — Google Chrome" |

Alamatnya juga tertulis di layar di bawah tombolnya, jadi bisa dibaca sebelum ditekan.

**Pemeriksaan bantuan v1.1 tetap nol yang terlewat**: seluruh halaman dijalani ulang dengan library terisi — 0 kontrol yang belum disebut di panel bantuannya. Tombol baru ini ada di topik bantuan ketiga halaman itu, dan bagian fpcalc di halaman Bantuan menyebutnya.

`cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `npm run check`, tes UI, dan `cargo deny check licenses` semuanya bersih.

## 2026-09-26 · v1.3-c: empat bug dari pengujian pemilik proyek

Tidak ada fitur baru. Tiap bug direproduksi dulu pada aplikasi yang berjalan, diperbaiki di
akarnya, diberi tes yang menangkapnya, lalu diperiksa ulang di jendela biasa (1400×950) dan
di jendela terkecil yang diizinkan Onsa (820×600).

Mesin ujinya: 125 lagu yang dibuat saat itu juga dari nada uji — 120 pendek supaya daftarnya
harus digulir, 5 sepanjang empat menit untuk menguji posisi putar, ditambah satu nada 200 Hz
dan satu 6 kHz untuk menguji warna nada dari kedua ujungnya.

### 1. Halaman Lagu selalu mulai dari paling atas

**Sebab akarnya**: tidak ada apa pun yang mengingat posisi gulir. Ia hidup di dalam keadaan
komponen daftar virtualnya sendiri, dan ikut dibuang begitu halamannya ditinggalkan. Satu
lagi di belakangnya: **urutan daftar juga tidak pernah disimpan**, jadi seandainya posisinya
disimpan pun, sesudah Onsa dibuka lagi daftarnya kembali ke urutan bawaan dan baris ke-400
menjadi lagu yang lain.

**Yang dikerjakan**: posisi disimpan dua lapis — di memori (seketika, untuk pindah halaman)
dan di pengaturan tampilan 0,7 detik sesudah gulirannya berhenti (untuk hidup lebih lama
daripada aplikasinya). Urutan daftar ikut disimpan. Posisi selalu dibawa bersama urutan yang
berlaku saat itu, dan posisi dari urutan lain tidak dipaksakan. Ada tombol "Ke lagu yang
diputar" di kepala tiap daftar dengan pintasan **Ctrl+J**; baris yang dituju ditandai sebentar.
Daftar yang belum punya posisi tersimpan dibuka pada lagu yang sedang diputar. Baris mana yang
dituju ditanyakan ke database (`library_track_place`), karena daftarnya dihalaman-halamankan
dan antarmukanya memang tidak memegang seluruh library.

**Diperiksa**: digulir ke 1600 px, pindah ke Album, kembali — 1600 px, baris yang sama.
Ditinggalkan di 2048 px lalu Onsa ditutup dan dibuka lagi — 2048 px, baris "053 Sunyi", urutan
yang sama. Tombol dan Ctrl+J sama-sama menggulir ke "Panjang 3" dan menandainya. Urutan diganti
ke Artis — posisi lama tidak dipaksakan, daftarnya kembali ke atas. Keduanya di 1400×950 dan
820×600.

### 2. Warna nada dan visualizer

**Yang ternyata tidak rusak**: tombolnya. Tiap penekanan tersimpan (`off`, `subtle`, `medium`,
`strong`) dan aria-pressed-nya ikut. Frame analisis juga sampai ke layar: spektrumnya bergerak,
dan aturan M5 tetap berlaku — begitu visualizer disembunyikan, `spectrum=false` di log.

**Sebab akarnya ada di data temanya**, dan ada tiga tema terang yang tidak pernah diselesaikan:

| Tema | Apa yang salah |
|---|---|
| Kubikel biru | `toneColor.enabled: false` dan `targets: []` — fiturnya dimatikan oleh temanya, yang **ikut mematikan keempat tombol milik pengguna**. SPEC §9.5 mengatakan temanya memilih bagian mana yang bergeser; yang boleh mematikan fiturnya adalah pengguna. |
| Kilau milenium | `cool` = `#0090B0`, persis warna yang digeser, jadi suara terang tidak menggeser apa pun. `progress`-nya pun sudah berwarna `warm`. |
| Musim dingin utara | `cool` = `#35648F`, sama persis juga. Ia juga meminta **meter** ikut bergeser, padahal keputusan 2026-09-13 menyebut meter tidak pernah ikut: hijau, kuning, dan merahnya berarti "mendekati batas". |

**Yang dikerjakan**: tiap tema diberi ujung dingin yang benar-benar dingin — Kilau milenium ke
ungu listriknya sendiri `#6A4CE0`, Kubikel biru ke `#17407A`, Musim dingin ke `#2A4E7A` — meter
dan progress yang tidak bisa bergeser dilepas dari daftar targetnya, dan tombol kekuatan tidak
lagi dimatikan oleh tema (tema yang tidak menggeser apa pun mengatakannya, bukan meninggalkan
empat tombol mati tanpa alasan). Satu tes atas keenam tema bawaan sekarang menolak keadaan
seperti itu: tema yang mengaku bergeser harus menyebut sesuatu yang digeser, tidak boleh
menyebut meter, dan kedua ujungnya harus berbeda dari warna yang digeser. Tes itu menangkap
kasus keempat sewaktu ditulis.

**Diperiksa dengan mengukur warna yang benar-benar tergambar** (`getComputedStyle` pada batang
spektrum; varian "soft" menggambar dengan gradien, jadi yang dibaca `background-image`-nya),
sambil memutar nada 200 Hz lalu 6 kHz:

| Tema | Suara terang: mati → kuat | Sebelumnya |
|---|---|---|
| Kaca asap | `92,242,207` → `79,168,255` | sudah bekerja |
| Kokpit kaca | `63,224,138` → `53,208,242` | sudah bekerja |
| Deck malam | `#F3D9A4` → `127,166,200` | sudah bekerja |
| Kubikel biru | `31,95,169` → `23,64,122` | **tombolnya mati** |
| Kilau milenium | `#0090B0` → `106,76,224` | **tidak ada bedanya** |
| Musim dingin | `53,100,143` → `42,78,122` | **tidak ada bedanya** |

Karena ujung dinginnya lebih gelap, kontras batang spektrum terhadap sumurnya di ketiga tema
terang itu ikut naik saat bergeser: 3,3 → 4,9 (Kilau milenium), 6,4 → 10,2 (Kubikel biru),
5,3 → 7,3 (Musim dingin).

**Yang tidak ditemukan**: "kontras visualizer" sebagai sebuah kontrol. Tidak ada pengatur
kontras di mana pun di Onsa — bukan di Tampilan, bukan di Sedang diputar, dan tidak ada
kuncinya di kamus. Yang bisa diukur adalah kontras batang terhadap latar sumurnya per tema,
dan angkanya ada di atas. Bagian ini menunggu penjelasan pemilik proyek dan **belum dikerjakan**.

### 3. Progres lagu kembali ke nol sesudah Onsa dibuka lagi

**Sebab akarnya**: antrean memang dipulihkan pada posisi yang tersimpan, dan mesin audio memang
menempatkan playhead-nya di sana — tetapi event `TrackStarted` tidak membawa posisi, dan
`player.rs` menulis `state.position = 0.0` begitu menerimanya. Nol itu lalu **ditulis balik ke
tempat penyimpanannya** lewat `remember_queue`, jadi posisinya bukan cuma salah tampil,
melainkan hilang saat dibaca.

**Yang dikerjakan**: `TrackStarted` sekarang menyebut `at` — di detik ke berapa playhead berada
di dalam lagu yang ia sebut. Nol untuk lagu yang memang baru mulai, dan posisi yang dipulihkan
untuk lagu yang antreannya dipulihkan di tengah. Tesnya ada di `crates/onsa-audio/tests/engine.rs`:
antrean disetel pada detik ke-4, dan eventnya harus mengatakan 4.

**Diperiksa**: ditinggalkan dijeda pada 1:36 dari 4:00, Onsa ditutup dan dibuka lagi — transport
langsung menunjukkan "Panjang 4", 1:36 / 4:00, slider di 96,4 dari 240, tanpa menekan apa pun.
Digeser ke 2:30 sebelum Play: ikut. Play ditekan: lanjut dari 2:32. Di 1400×950 dan 820×600.

### 4. Pengatur lebar kolom

**Yang salah saat direproduksi** (diukur dari `grid-template-columns` sebelum, selama, dan
sesudah seretan):

- Kolom **Judul tidak bisa diseret sama sekali**. Lebarnya hanya menjadi batas bawah dari
  `minmax(lebar, 1fr)`, dan selama masih ada ruang ia tidak pernah tercapai.
- Menyeret pembatas lain **tidak menggerakkan pembatas itu**: melebarkan Artis 120 px mengambil
  120 px dari Judul di sebelah kirinya, sehingga tepi kanan Artis tidak bergeser satu piksel pun.
- Menyeret terlalu jauh **menghilangkan dua kolom sekaligus** di tengah seretan, karena barisnya
  kehabisan ruang dan aturan "kolom mengalah" ikut campur saat tangan masih memegang.
- **Tidak ada klik ganda** untuk menyesuaikan lebar dengan isinya.
- Yang sudah benar sejak awal: kursornya berubah, ada lebar minimum, dan menyeret tidak memicu
  pengurutan.

**Sebab akarnya**: judulnya adalah kolom yang menyerap seluruh sisa ruang (`1fr`), jadi setiap
perubahan lebar diserap olehnya — dan judul berada di sebelah **kiri** pembatas yang dipegang.

**Yang dikerjakan**: tiap kolom kini selebar yang diberikan, judul termasuk, dan sisa ruang
jatuh ke strip di ujung kanan. Kolom yang melebar mengambil sisa ruang lebih dulu, lalu dari
kolom-kolom **sesudahnya**, yang terdekat lebih dulu, masing-masing sampai batas terkecilnya,
dan berhenti kalau tidak ada lagi yang bisa diambil — tidak ada kolom yang didorong keluar
baris. Yang ada di sebelah kiri pembatas tidak pernah bergerak. Pegangannya menangkap pointer
selama seretan, seretan dimulai dari lebar yang tampak di layar, dan klik ganda menyesuaikan
lebar dengan isi baris-baris yang tergambar. Aturannya pindah ke `columns.ts` beserta lima tes.

**Diperiksa** di 1400×950 dan 820×600: Artis +120 → Artis +120 tepat, Judul tidak bergerak,
Album yang mengalah; Judul +120 → Judul +120, Artis yang mengalah; kolom yang sudah di batas
terkecilnya tidak menyusut lagi; klik ganda pada pembatas Judul melebarkannya sesuai isi;
pengurutan tidak pernah terpicu; lebarnya utuh sesudah Onsa ditutup dan dibuka lagi; dan
halamannya tidak pernah bisa digulir ke samping.

`cargo fmt --check`, `clippy -D warnings`, `cargo test --workspace`, `npm run check`, tes UI,
dan `cargo deny check licenses` semuanya bersih.

## 2026-09-26 · v1.3-d: warna nada yang benar-benar terlihat di dua tema terang

Laporan pemilik proyek atas build sesudah v1.3-c: di empat tema lain pergeserannya terlihat,
di Kubikel biru dan Musim dingin utara tidak — walau tombolnya berfungsi.

### Yang diperiksa lebih dulu: data tema, bukan analisis suara

Dua lagu dengan karakter yang jauh berbeda dibuat saat itu juga — nada 200 Hz (berat) dan
6 kHz (terang), tiga menit masing-masing — lalu warna yang benar-benar tergambar di batang
spektrum dibaca dari layar, pada keempat kekuatan, di kedua tema.

| | Kubikel biru | Musim dingin utara |
|---|---|---|
| Suara berat (200 Hz) | `31,95,169` → `169,102,10` | `53,100,143` → `140,79,36` |
| Suara terang (6 kHz) | `31,95,169` → `23,64,122` | `53,100,143` → `42,78,122` |

**Analisisnya tidak salah**: kedua arah dikenali, dan sisi hangatnya bergerak jauh di kedua
tema. Yang tidak bergerak hanya sisi dinginnya, dan ia tidak bergerak karena **ujung dinginnya
memang hampir sama dengan warna yang digeser** — biru yang sama, hanya lebih gelap. Jarak
warnanya CIEDE2000 11,2 (Kubikel biru) dan 7,8 (Musim dingin), dengan beda rona 3° dan 8°.
Angka pikselnya berubah; matanya tidak menangkapnya sebagai perubahan warna.

Satu putaran pengukuran pertama harus dibuang: mesin audionya ternyata dibisukan (volume
−90 dB di profil uji itu), jadi karakter suaranya berhenti diperbarui dan warna lama
tertinggal di layar seolah-olah hasil pengukuran. Profil yang benar-benar baru dibuka untuk
memastikan bawaan volumenya 0 dB — memang 0 dB, jadi itu hanya keadaan mesin uji, bukan
cacat Onsa. Sejak itu tiap pembacaan membawa bukti bahwa ada bunyi yang dianalisis (band
mana yang tertinggi dan berapa band yang terisi).

### Yang diubah

Hanya ujung dinginnya, dan hanya di dua tema itu:

| Tema | cool lama | cool baru | |
|---|---|---|---|
| Kubikel biru | `#17407A` | **`#0E7C86`** | teal, rona 70° dari biru kantornya |
| Musim dingin utara | `#2A4E7A` | **`#1C7A6B`** | teal cemara, rona 87° dari biru bajanya |

Ujung hangatnya sudah berbeda rona sejak awal (`#A9660A` dan `#8C4F24`) dan tidak disentuh.
Bagian yang tidak boleh ikut bergeser tetap tidak bergeser: keduanya hanya menyebut
`spectrum`, dan meter tetap di luar (keputusan 2026-09-13).

**Diukur ulang pada aplikasi yang berjalan**, dengan lagu dan cara yang sama:

| Tema | Suara terang: Mati → Halus → Sedang → Kuat |
|---|---|
| Kubikel biru | `31,95,169` → `24,110,153` → `14,124,134` → `14,124,134` |
| Musim dingin utara | `53,100,143` → `42,112,126` → `28,122,107` → `28,122,107` |

Sisi hangatnya tidak berubah dari sebelumnya. Halus dan Sedang terlihat berjenjang di
antaranya; pada suara yang berada di ujung rentang, Sedang memang sudah menyentuh warna
ujungnya, jadi Kuat tidak bisa lebih jauh lagi — itu sifat bobotnya, bukan datanya.

### Kriteria yang sekarang dijaga tes

Tes keenam tema dari v1.3-c ditulis ulang dengan angka, bukan lagi "warnanya berbeda":

- jarak CIEDE2000 antara ujung dingin dan hangat **minimal 20**;
- jarak tiap ujung ke warna yang digeser **minimal 10**;
- beda **rona** tiap ujung terhadap warna yang digeser **minimal 20°** — ini yang menangkap
  "biru yang sama, hanya lebih gelap", yang lolos dari pemeriksaan sebelumnya;
- kontras tiap ujung terhadap sumurnya sendiri **minimal 3:1** (WCAG untuk objek grafis);
- ditambah aturan lama: harus ada yang digeser, dan meter tidak pernah ikut.

Perhitungan CIEDE2000-nya diuji terhadap angka terbitan Sharma, Wu dan Dalal (lima pasang),
supaya yang dipakai memang aritmetika yang dimaksud orang, bukan tafsiran sendiri.

**Tes ini gagal pada data lama kedua tema**, masing-masing dengan kalimatnya sendiri —
dibuktikan dengan mengembalikan nilainya satu per satu:

```
theme kubikel-biru: Spectrum and its cool end are 3° apart in hue, which is the same
colour a little darker rather than another colour
theme musim-dingin: Spectrum moves only 7.8 towards its cool end
```

**Keempat tema lain lolos kriteria baru ini tanpa diubah.** Angkanya:

| Tema | cool: dE00 / rona | warm: dE00 / rona | ujung↔ujung | kontras cool / warm |
|---|---|---|---|---|
| Kaca asap | 38,3 / 97° | 48,1 / 106° | 51,4 | 8,0 / 10,0 |
| Kokpit kaca | 35,5 / 72° | 43,7 / 77° | 49,6 | 10,8 / 10,8 |
| Deck malam | 39,1 / 170° | 42,3 / 45° | 46,6 | 7,6 / 3,9 |
| Kilau milenium | 29,3 / 73° | 58,8 / 120° | 27,1 | 4,9 / 3,5 |
| **Kubikel biru** | **23,2 / 70°** | 48,8 / 150° | 41,6 | 4,9 / 4,6 |
| **Musim dingin** | **25,4 / 87°** | 38,6 / 153° | 40,3 | 4,4 / 5,5 |

Empat gambar spektrum — kedua tema di ujung dingin dan ujung hangat, pada Kuat — dikirim ke
pemilik proyek untuk dinilai.

`cargo fmt --check`, `clippy -D warnings`, `cargo test --workspace`, `npm run check`, tes UI,
dan `cargo deny check licenses` semuanya bersih.

## 2026-09-27 · M13: pengelolaan folder sumber

Folder library bisa dilepas, diikuti ke tempat barunya, dan dipersempit; berkas di disk bisa
dipindah dan dihapus dari dalam Onsa. Hapus berarti Recycle Bin atau Trash, tidak pernah permanen.

### Di sisi library

- **Migrasi V6**: tabel `folder_exclusions`, subfolder yang ditinggalkan pemindaian.
- **`folders.rs`** (baru): `move_folder`, `exclude`, `include`, `exclusions`. Tidak satu pun dari
  ketiganya menyentuh berkas di disk. `move_folder` menulis ulang jalur folder, jalur tiap lagu,
  dan jalur kecualian di bawahnya lewat awalannya, jadi **id lagunya tidak berubah** — dan
  bersamanya riwayat putar, keanggotaan playlist, serta editan yang belum ditulis ke berkas,
  yang semuanya menggantung pada `tracks.id` dan bukan pada jalur.
- **Pemindai dan pengintai sama-sama melewati subfolder yang dikecualikan.** Folder yang
  dikecualikan dipangkas dari penelusuran, jadi tidak pernah dibaca sama sekali; dan
  `folder_for` menjawab "bukan milik folder mana pun" untuk jalur di dalamnya, jadi peristiwa
  dari pengintai pun diabaikan.
- **`delete.rs`** (baru): menghapus berkas ke Recycle Bin/Trash, dengan janji yang dijaga Onsa
  sendiri — lihat DECISIONS hari ini.
- **`move_plan`**: memindahkan berkas ke satu folder dengan nama yang sudah ada, memakai
  `RenamePlan`/`apply_rename` yang sudah ada, jadi pratinjau, ringkasan, riwayat, dan pembatalan
  adalah mesin yang sama dengan penulisan tag (SPEC §8).

### Bug yang ditemukan sambil jalan

- **Pemindahan yang terbelah dua batch kehilangan identitas lagunya.** `pair_moves` hanya
  memasangkan "hilang" dengan "datang" **di dalam satu batch**. Di mesin sibuk, dua sisi satu
  rename bisa jatuh di dua sisi jendela debounce; kalau itu terjadi, lagunya jadi lagu baru dan
  jumlah putarnya tertinggal di baris lama. Sekarang `claim_moved` mengurusnya.
- **Lebih jauh lagi: kepergiannya bisa tidak pernah dilaporkan.** Pada satu dari lima puluh
  jalan di bawah beban, batch yang tertangkap hanya `Changed(pindah.wav)` — Windows menyatukan
  kedua sisi rename jadi satu pemberitahuan. Karena itu `claim_moved` tidak lagi menunggu baris
  itu ditandai hilang: yang menentukan adalah **berkas lamanya benar-benar tidak ada lagi**,
  dengan mtime dan ukuran yang sama, dan tepat satu calon. Disk yang punya kata terakhir, bukan
  apa yang sempat diberitahukan ke database.
- **Baris yang dipindah Onsa sendiri tidak lagi sempat terbaca "hilang".** `apply_rename` dan
  pembatalannya sekarang ikut mengembalikan status: Onsa yang memindahkan berkasnya, jadi Onsa
  tahu berkas itu ada di tempat yang baru ditulisnya.

### Tes pengintai dibuat deterministik, lalu dibuktikan

Tes `the_watcher_follows_added_moved_and_removed_files` dulu menunggu dengan jeda tetap.
Sekarang:

- setiap penantian punya batas waktu dan menunggu **peristiwa yang diharapkan**, bukan lamanya;
- sebelum apa pun diuji, tesnya membuktikan pengintainya hidup dengan berkas penyelidik
  (`watcher_is_awake`) — pendaftaran folder dan mulai mengalirnya peristiwa bukan momen yang sama;
- langkah pemindahan menunggu **dua-duanya**: statusnya `ok` **dan** id lagunya masih id yang sama.

**50 jalan berturut-turut dengan 24 proses pembeban di mesin ini: 0 gagal.** Sebelum perbaikan
kedua, susunan yang sama gagal 1 dari 50.

Tiga tes deterministik baru menjaga hal yang sama tanpa bergantung pada mesin yang sibuk:
`a_move_split_across_two_batches_is_still_a_move`,
`an_arrival_with_no_departure_is_still_a_move`,
`two_files_that_match_each_other_are_left_where_they_are`.

### Hapus berkas: dibuktikan di Recycle Bin yang sungguhan

Di Windows, pada mesin ini:

1. Onsa menghapus satu berkas lewat menu barisnya.
2. Recycle Bin — ditanyakan lewat `Shell.Application`, yaitu isi jendela Recycle Bin yang sama
   yang dilihat orang — memuat berkas itu, dengan folder asal yang benar.
3. Berkasnya dikembalikan lewat **butir menu "R&estore" milik sistem**, bukan lewat Onsa.
4. Berkasnya kembali di tempat semula, dan pengintai membuatnya `ok` lagi sebagai **lagu yang
   sama** (id yang sama, bukan lagu baru).

Tidak ada drive jaringan atau drive USB tanpa Recycle Bin di mesin ini, jadi kasus penolakannya
tidak bisa dibuat-buat di sini.

**Tapi CI memberikannya.** Waktu tes hapus dibuat menuntut pembuktian sungguhan di CI, runner
**Windows**-nya gagal dengan kalimat ini:

```
this machine cannot prove the trash here: this place has no Recycle Bin or Trash
```

Akun layanan yang menjalankan runner itu tidak punya Recycle Bin untuk folder sementaranya. Itu
persis keadaan yang ditakutkan: tempat di mana `IFileOperation` akan menghapus berkasnya untuk
selamanya tanpa sepatah kata. **Onsa tidak menghapusnya** — ia menyelidiki dulu, tidak menemukan
penyelidiknya di tempat sampah, dan menolak. Tempat semacam itu sekarang ikut dijaga tes: di CI
Windows, yang diperiksa justru penolakannya (`Refusal::NoTrashHere`) dan berkasnya yang tetap utuh.

**Linux terbukti di CI.** Dengan tuntutan yang sama menyala, runner ubuntu **lolos**: berkasnya
masuk trash freedesktop, ditemukan di sana, dikembalikan, lalu dipindai ulang sebagai lagu yang
sama beserta jumlah putarnya. Yang belum ada adalah pembuktian lewat jendela Trash yang dilihat
orang di layar Linux; itu menunggu mesin Linux.

### Diuji di aplikasi yang berjalan

Seluruh alurnya dijalankan pada build rilis lewat port debug WebView2, memakai perintah Tauri
yang sama dengan yang dipakai tombolnya:

| yang diuji | hasilnya |
|---|---|
| subfolder dikecualikan | 2 lagu keluar, berkasnya tetap di disk, dan **tetap di luar sesudah pindai ulang** |
| dilihat lagi | kelima lagunya kembali |
| folder pindah tempat | 5 lagu ikut pindah; id 1 tetap id 1, statusnya `ok`, judul editan "Judul yang ditahan" tetap, dan lagunya masih di playlist |
| hapus berkas | `files_delete_allowed` menjawab `ok`, berkasnya hilang dari disk, lagunya ditandai hilang, dan berkasnya ada di Recycle Bin |
| berhenti memakai folder | library kosong, ketiga berkas masih utuh di disk |
| pindahkan berkas | rencananya ditampilkan dulu (2 langkah, folder tujuan masih kosong), lalu dijalankan |
| pembatalan lewat Riwayat | `{"restored":2}`; kedua berkas kembali ke folder asalnya, statusnya `ok` |

### Antarmuka

- **Pengaturan → Library**: tiap folder punya "Folder ini pindah…" dan "Berhenti memakai"
  (yang kedua lewat konfirmasi), ditambah bagian baru "Subfolder yang tidak dipindai" dengan
  "Kecualikan subfolder…" dan "Pindai lagi". Catatan lama "folder belum bisa dihapus" dihapus.
- **Menu baris di daftar lagu**: "Hapus berkasnya…", yang menanyakan tempatnya dulu sebelum ada
  tombol yang bisa ditekan, dan mengatakan ke mana berkasnya pergi.
- **Rapikan** mendapat pekerjaan keenam, "Pindahkan berkas", persis di samping "Ganti nama
  berpola" dan memakai ringkasan serta Riwayat yang sama.
- Semua teks lewat kamus (`id`, `en`), dan keempat kendali baru punya kalimatnya di Bantuan.

`cargo fmt --check`, `clippy -D warnings`, `cargo test --workspace`, `npm run check`, tes UI,
dan `cargo deny check licenses` semuanya bersih.

## 2026-09-27 · M14: panel Sedang diputar

Layar Sedang diputar punya empat panel — **Sampul**, **Keterangan**, **Lirik**, **Visualizer** —
dan masing-masing bisa dimatikan sendiri-sendiri lewat deretan sakelar di baris atasnya.

### Keadaannya data, bukan logika di dalam komponen

Ini diminta tersendiri karena M16 akan menaruh preset layout di atas data yang sama.

- **`ui/src/lib/panels.ts`**: aturannya saja — daftar panelnya, mana yang tampil bila belum ada
  yang berpendapat, dan fungsi untuk memutuskan satu panel atau beberapa sekaligus. Tidak tahu
  apa-apa soal state maupun penyimpanan, jadi bisa dibaca dan diuji sendirian. **Enam tes.**
- **`ui/src/lib/panels.svelte.ts`**: lapisan tipis yang membacanya dari pengaturan tampilan dan
  menulis perubahannya kembali. `setPanels` sudah ada dan belum dipakai siapa pun: itulah pintu
  masuk preset layout M16, supaya preset mengatur data yang sama, bukan menumbuhkan cara kedua
  untuk menyatakan apa yang ada di layar.
- **`DisplayPrefs.panels`** di sisi Rust, sebuah peta nama panel → tampil/tidak.
- **Yang disimpan hanya keputusan, bukan salinan nilai bawaan.** Panel yang dikembalikan ke
  keadaan semula keluar lagi dari petanya. Kalau nanti nilai bawaannya berubah, perubahan itu
  sampai ke semua orang yang memang tidak pernah berpendapat.

### Aturan M5 tetap berlaku, dan terbukti

Dengan visualizer disembunyikan, komponennya benar-benar keluar dari halaman dan ikut membawa
klaimnya atas tap analisis. Log dari aplikasi yang berjalan, dari satu sesi yang sama:

```
analysis enabled=true spectrum=true  fps=60     <- visualizer tampil
analysis enabled=true spectrum=false fps=30     <- visualizer disembunyikan
analysis enabled=true spectrum=true  fps=60     <- ditampilkan lagi
```

FFT-nya berhenti dan frame-nya turun ke laju meter. `enabled` tetap `true` karena meter puncak
di baris transport masih di layar dan meter memang butuh tap — itu perilaku M5 yang sudah ada,
dan tesnya (`analysis_only_runs_for_what_is_on_screen`) menjaganya: tanpa satu pun dari keduanya
di layar, `enabled` jadi `false`.

### Diuji di aplikasi yang berjalan

| yang diuji | hasilnya |
|---|---|
| tiap panel dimatikan | elemennya benar-benar hilang dari halaman, bukan disembunyikan dengan CSS |
| sampul dimatikan | keterangan lagunya memakai selebar layar (`.now.wide`) |
| ditutup lalu dibuka lagi | keempat sakelar dan isi layarnya persis sama |
| semuanya dinyalakan lagi | yang tersimpan kembali jadi `{}` — catatan keputusan, bukan catatan nilai bawaan |
| panel bantuan halaman ini | keempat sakelar punya kalimatnya sendiri; nol kontrol terlewat |

### Bug yang ketahuan gara-gara empat sakelar berturut-turut

Menekan beberapa sakelar dalam sedetik meninggalkan beberapa penulisan pengaturan tampilan
sekaligus, dan yang mendarat terakhir yang menentukan isi simpanan — yang **bukan** selalu yang
terbaru. Di layar visualizernya menyala, sementara yang tersimpan `{"visualizer":false}`; sesudah
ditutup dan dibuka lagi, panelnya kembali tersembunyi.

`updateDisplay` sekarang digabungkan persis seperti jalur DSP: satu penulisan pada satu waktu, dan
nilai terbaru selalu yang menang. Sesudahnya, empat sakelar berturut-turut menyimpan
`{"cover":false,"details":false,"lyrics":false}` — sama persis dengan yang di layar.

Ini bukan hanya soal panel: posisi gulir tiap daftar dan lebar kolom lewat pintu yang sama.

### Tambahan dari M13

**1. Hasil penyelidikan tempat sampah tidak lagi berlaku selamanya.** Jawabannya sekarang
diingat bersama identitas volume di bawah folder itu — nomor seri volume di Windows (ditanyakan
tentang mount point foldernya sendiri, bukan huruf drive-nya, jadi volume yang dipasang ke dalam
sebuah folder jadi jawabannya sendiri) dan device id di Linux. Kalau identitasnya berbeda dari
saat jawaban itu dibuat, tempatnya diselidiki ulang. Volume yang tidak bisa dinamai sistem tidak
pernah dianggap sama dengan yang sebelumnya. Ingatannya juga tidak pernah lebih panjang dari satu
sesi Onsa: satu drive bisa dicabut dan diganti drive lain di huruf yang sama antara satu malam dan
malam berikutnya.

Dua tes: satu untuk aturannya (`same_ground`), satu yang menaruh jawaban palsu di ingatannya
dengan volume yang bukan volume di sana, lalu memastikan Onsa **menyelidiki ulang** alih-alih
langsung memakai jawaban lama — dan sebaliknya, dengan volume yang sama, memakai ingatannya.

**2. Hook `pre-push`.** `.githooks/pre-push` menjalankan `cargo fmt --check` dan
`cargo clippy --workspace --all-targets -- -D warnings`, dan menggagalkan push bila salah satunya
gagal. Dinyalakan sekali dengan `git config core.hooksPath .githooks`, dan dicatat di README.
Tesnya tidak ikut: push tidak boleh menunggu suite penuh yang sebentar lagi dijalankan CI.
Alasannya langsung terbukti — push M13 yang lalu merah di CI karena satu lint clippy, persis
jenis kesalahan yang hook ini tangkap sebelum berangkat.

`cargo fmt --check`, `clippy -D warnings`, `cargo test --workspace`, `npm run check`, tes UI
(49), dan `cargo deny check licenses` semuanya bersih.

## 2026-09-28 · v1.4-a: paket Linux dibangun dan dicoba di CI

Dua paket untuk x86_64, dibangun CI tanpa kunci: `.deb` dan AppImage. Keduanya dilampirkan ke
halaman rilis pada tag versi, dan dibangun juga pada tiap push ke `main` sebagai artifact
**onsa-linux-packages** — supaya paketnya bisa dicoba sebelum ada yang ditandai, bukan pertama
kali dicoba pada hari rilis.

### Apa yang dibangun

Dari jalan CI `36414502822`:

| Paket | Ukuran | sha256 |
|---|---|---|
| `Onsa_1.3.0_amd64.deb` | 19.735.586 | `5695efcf6c56b494da12d8c6e1cb430df314f7a0990c69dc973dc50c436d614e` |
| `Onsa_1.3.0_amd64.AppImage` | 94.153.208 | `b31af903f4f78c0f6bf7d495928076aab18655ab01b7b1d8fe19d91a3ba6b1ff` |

Hash-nya berubah tiap build — build-nya tidak reproducible byte per byte, dan tidak ada yang
menjanjikan itu. Yang dijanjikan: berkas yang dilampirkan ke rilis adalah berkas yang dibangun
CI, beserta `linux-sha256.txt` di halaman yang sama untuk memeriksanya.

Yang diminta `.deb`-nya dari sistem:

```
Depends: libasound2t64 | libasound2, libayatana-appindicator3-1, libwebkit2gtk-4.1-0, libgtk-3-0
Installed-Size: 50347
```

### Apa yang terbukti

Job `installs` berjalan di runner kedua yang **tidak pernah membangun apa pun** — tidak ada satu
pun pustaka `-dev` di sana — dan memasang paketnya seperti orang memasangnya. Yang terbukti:

- **`apt` menyelesaikan dependensinya sendiri** dari berkas `.deb` itu: `Setting up onsa (1.3.0) ...`,
  lalu `apt-get check` bersih.
- **Tidak ada pustaka yang hilang**: `ldd /usr/bin/onsa` tidak menyebut satu pun "not found".
- **Prosesnya hidup dan tetap hidup** di bawah layar virtual (`xvfb-run` + `dbus-run-session`):
  muncul dalam tiga detik, masih jalan sepuluh detik kemudian. Lognya menunjukkan ia benar-benar
  mulai bekerja, bukan sekadar belum mati:

  ```
  INFO onsa: Onsa starting version="1.3.0" data=/home/runner/work/_temp/onsa-profile/data
  INFO onsa_library::db: library schema migrated version=1 … version=6
  ERROR onsa::player: no audio output can be opened: ... device is not available
  INFO onsa::media: system media controls ready
  ```

  Migrasi sampai **versi 6** berarti skema M13 pun berjalan di Linux. Kesalahan output audio itu
  memang benar: runner tidak punya kartu suara — dan yang penting, Onsa **tidak mati karenanya**.
- **AppImage-nya juga hidup**, dijalankan dengan `--appimage-extract-and-run`.

### Apa yang tidak terbukti

- **Rupa jendelanya.** Layar virtual membuat aplikasinya bisa mulai; tidak ada yang melihat
  hasilnya. Tidak ada tangkapan layar, tidak ada perbandingan tema.
- **Suaranya.** Runner tidak punya kartu suara, dan lognya mengatakan itu apa adanya.
- **Pemasangan AppImage lewat FUSE.** Runner tidak punya FUSE, jadi yang dijalankan adalah isinya
  yang dibongkar, bukan berkas yang memasang dirinya sendiri.
- **Distribusi selain Ubuntu 24.04**, dan arsitektur selain x86_64.

Ketiga hal pertama menunggu orang dengan layar Linux. Itulah yang diminta dari pemilik proyek
di langkah berikutnya, lewat WSL.

### Satu kegagalan di jalan, dan apa penyebabnya

Jalan pertama (`36412697902`) gagal di job pemasangannya. Bukan paketnya: artifact-nya
mempertahankan folder `deb/` dan `appimage/` yang dibuat bundler, sementara glob-nya menganggap
berkasnya rata di satu folder. Sekarang berkasnya dicari dengan `find`, bukan ditebak jalurnya.

### Yang perlu dicatat tentang membangun AppImage

Bundler Tauri mengunduh `linuxdeploy` dan `linuxdeploy-plugin-appimage` dari GitHub saat
membangun AppImage. Itu jaringan di jalur build, di luar sekadar mengunduh dependensi crate dan
npm. Masih di dalam batas SPEC §12 ("CI tidak bergantung pada internet selain untuk mengunduh
dependensi"), tapi disebutkan di sini supaya tidak jadi hal yang ditemukan orang lain belakangan.

`cargo fmt --check`, `clippy -D warnings`, `cargo test --workspace`, `npm run check`, tes UI,
dan `cargo deny check licenses` semuanya bersih; CI `36414502822` hijau di kelima job-nya.

## 2026-09-29 · M10b: Deno, ffmpeg, fpcalc, dan antrean paralel

Keempat program luar sekarang diunduh Onsa sendiri, dan antrean unduhannya berjalan beberapa
sekaligus.

### Pembongkar arsip

Deno, ffmpeg, dan fpcalc diterbitkan sebagai arsip, jadi Onsa harus bisa membukanya. Empat crate
Rust murni ditambahkan atas izin pemilik proyek: `zip`, `tar`, `flate2` (backend miniz_oxide),
dan `lzma-rs`. Kelima syarat yang menyertai izin itu dijadikan aturan yang diuji:

| Syarat | Bagaimana dijaga |
|---|---|
| checksum diperiksa **sebelum** dibongkar | `install_archive` membandingkan sidiknya lebih dulu; tes `an_archive_that_does_not_match_its_fingerprint_is_never_opened` memastikan foldernya tetap kosong |
| tolak jalur absolut, `..`, symlink, hardlink | `safe_relative` menolak jalur, tar menolak tipe entri selain berkas dan folder, zip menolak mode `0o120000` |
| satu entri ditolak = seluruh arsip ditolak | `one_bad_entry_refuses_the_whole_archive`, dan foldernya dihapus lagi |
| batasi ukuran dan jumlah entri | `MAX_UNPACKED` 400 MB untuk yang ditulis, `MAX_STREAM` 1 GB untuk aliran terkompresi, `MAX_ENTRIES` 4096 |
| bongkar ke folder sementara dulu | `.unpacking-<pid>` di dalam `bin/`, dipindahkan hanya bila semuanya berhasil |

**17 tes**, dengan arsipnya ditulis byte per byte di dalam tesnya sendiri — arsip yang bermaksud
keluar dari foldernya tidak akan ditulis oleh pustaka yang sopan, jadi tesnya tidak memakai satu.

### Tiga cara sebuah rilis dipertanggungjawabkan

Tidak ada cara keempat, dan tidak ada "tanpa diperiksa":

| Program | Berkas | Dibuktikan dengan |
|---|---|---|
| yt-dlp | `yt-dlp.exe` / `yt-dlp_linux` | `SHA2-256SUMS` yang diterbitkan rilisnya |
| ffmpeg | `.zip` / `.tar.xz` build BtbN | `checksums.sha256` rilis bertanggalnya |
| Deno | `.zip` | berkas checksum satu-berkas di sebelahnya |
| fpcalc | `.zip` / `.tar.gz` | **sidik SHA-256 di dalam kode Onsa** — Chromaprint tidak menerbitkan checksum |

Berkas checksum Deno ditulis berbeda oleh kedua mesin yang membangunnya: Linux memakai
`sha256sum`, Windows memakai `Get-FileHash` milik PowerShell yang menuliskan jalur mesin
pembangunnya. Yang dibaca Onsa adalah **satu-satunya** hal berbentuk SHA-256 di dalam berkas itu,
apa pun bentuk tulisannya; berkas yang berisi dua ditolak.

**ffmpeg dipatok ke rilis bertanggal**, bukan ke `latest` milik BtbN, karena `latest` tidak punya
checksum apa pun di sebelahnya dan berubah tiap hari.

### Deno diberitahukan ke yt-dlp

yt-dlp yang terpasang mendokumentasikan `--js-runtimes RUNTIME[:PATH]`. Onsa memakai persis itu,
dan hanya ketika ia punya Deno sendiri untuk ditunjuk — kalau tidak, yt-dlp dibiarkan mencari
sendiri di PATH seperti biasanya.

### Apa yang benar-benar dibuktikan di mesin ini

Seluruhnya lewat aplikasi yang berjalan, dengan profil kosong:

| | hasil |
|---|---|
| fpcalc | diunduh, cocok dengan sidik di kode, dibongkar dari `.zip`, menjawab `fpcalc version 1.6.1` |
| Deno | diunduh (43 MB `.zip`), menjawab `deno 2.9.7` |
| yt-dlp | diunduh, menjawab `2026.08.19` |
| ffmpeg | diunduh (196 MB `.zip`), menjawab `N-126947-g45f3fecca9-20260928` — **build yang persis dipatok** |
| isi folder `bin/` | kelimanya, tanpa sisa `.unpacking`, **tanpa ffplay** |
| satu video YouTube | masuk library sebagai `Me at the zoo — jawed`, tag terpasang lewat ffmpeg milik Onsa |
| satu playlist | 19 item dibaca, **2 dicentang**, 2 itu saja yang diunduh |
| antrean paralel | tiga item dijalankan bersamaan, terukur: `3,3,3,3,3,3,3,3,2,2,2,2,2,2,1,0` |

### Deno: apa yang tidak bisa dibuktikan hari ini

Yang diminta: satu unduhan yang **berhasil karena Deno ada** dan **gagal dengan pesan jelas bila
tidak ada**. Setengahnya terbukti, setengahnya tidak, dan itu perlu dikatakan apa adanya.

Tanpa runtime JavaScript, yt-dlp 2026.06.09 mengatakannya dengan jelas pada tiap URL YouTube:

```
WARNING: [youtube] No supported JavaScript runtime could be found. Only deno is enabled
by default; to use another runtime add --js-runtimes RUNTIME[:PATH] ... YouTube extraction
without a JS runtime has been deprecated, and some formats may be missing.
```

Dengan Deno, peringatan itu hilang dan yt-dlp melaporkan `JS runtimes: deno-2.9.0` serta
`JS Challenge Providers: ... deno`.

> **Koreksi 2026-10-05.** Baris `deno-2.9.0` dan yt-dlp `2026.06.09` di atas **bukan** dari
> salinan milik Onsa, melainkan dari Deno dan yt-dlp yang dipasang WinGet di PATH sistem mesin
> ini, dijalankan dari terminal biasa. Bukti ulang dengan salinan Onsa saja dan PATH bersih ada
> di bagian "2026-10-05 · Sebelum tag v1.4.0".

**Tapi pada video yang diuji hari ini, keduanya sama-sama berhasil.** Klien `android_vr` yang
dipakai yt-dlp secara bawaan tidak butuh JavaScript untuk video-video itu. Saat klien `web`
dipaksa — yang memang butuh — muncul `n challenge solving failed` tanpa runtime, tapi dengan Deno
pun permintaannya ditolak YouTube karena alasan lain, jadi itu bukan perbandingan yang bersih.

Jadi: **Deno terpasang, terhubung, dan yt-dlp mengakui melihatnya.** Apakah sebuah video tertentu
gagal tanpanya bergantung pada apa yang sedang dilakukan YouTube hari itu, dan hari ini tidak ada
yang gagal. Yang bisa dikatakan jujur bukan "gagal tanpa Deno", melainkan "diperingatkan dengan
jelas tanpa Deno, dan sebagian format bisa hilang".

### Hal lain yang perlu diketahui penguji

- **Dua dari enam unduhan uji gagal**, masing-masing dengan alasannya sendiri: `noPlayableFormat`
  (sumber hanya punya Opus — batasan v1 yang sudah tercatat) dan `siteRefused`.
- **Berkas antara ikut terindeks sesaat.** Saat mengunduh dengan konversi, berkas `.m4a`
  sementara yt-dlp sempat terlihat pengintai folder dan masuk library, lalu ditandai **hilang**
  begitu dihapus. Itu perilaku yang benar dan bisa dibersihkan lewat "buang yang hilang", tapi
  penguji akan melihatnya.

`cargo fmt --check`, `clippy -D warnings`, `cargo test --workspace`, `npm run check`, tes UI, dan
`cargo deny check licenses` semuanya bersih.

## 2026-09-29 · M15: daftar sumber unduhan di Bantuan

Halaman Bantuan mendapat bagian baru, **"Situs yang bisa diunduh"**, yang isinya ditanyakan
langsung ke yt-dlp yang terpasang lewat `--list-extractors`.

### Apa yang dibuktikan di aplikasi yang berjalan

| | hasil |
|---|---|
| dari yt-dlp yang terpasang | **1751 situs**, dari **yt-dlp 2026.08.19** — versinya disebut di halaman itu |
| bukan ditulis tangan | tidak ada satu pun nama situs di dalam kode Onsa; ganti versi yt-dlp, daftarnya ikut berubah |
| sumber musik di atas | **52 baris** musik lebih dulu: youtube → soundcloud → Bandcamp → mixcloud → audiomack → Jamendo → archive.org → vimeo, masing-masing beserta halaman turunannya |
| bisa dicari | mengetik `band` menyisakan Bandcamp (4 baris) dan Bandlab (2 baris) |
| kalimat jujurnya | ada, dan diperkuat oleh **136 situs yang ditandai "sedang rusak"** — tanda itu datang dari yt-dlp sendiri, bukan dari tebakan Onsa |
| tanpa yt-dlp | halamannya mengatakannya dan tombol **"Buka halaman Unduhan"** membuka halaman Unduhan (diuji dengan menyembunyikan yt-dlp dan mematikan "pakai program sistem") |

### Tesnya tidak menyentuh jaringan

Tiga tes unit membaca keluaran `--list-extractors` yang **direkam** di dalam tesnya sendiri:
sebuah nama dibaca, yang ditandai `(CURRENTLY BROKEN)` ditandai, baris yang bukan nama (peringatan
yang nyasar ke aliran yang sama) dibuang, urutan musik-dulu dijaga, dan keluaran kosong berarti
nol situs, bukan tebakan.

### Yang tidak ditampilkan sekaligus

1751 baris bukan daftar yang bisa dibaca, jadi yang digambar paling banyak 120 baris dan sisanya
disebutkan jumlahnya dengan ajakan mempersempit pencarian. Daftarnya juga ditanyakan sekali per
versi per jalannya Onsa — menjalankan sebuah program untuk mencetak tujuh belas ratus nama bukan
pekerjaan yang diulang tiap ketukan tombol.

Kedua kendali barunya — kotak pencarian dan tombol ke halaman Unduhan — punya kalimatnya di panel
bantuan halaman itu. **Nol kontrol terlewat.**

`cargo fmt --check`, `clippy -D warnings`, `cargo test --workspace`, `npm run check`, tes UI (49),
dan `cargo deny check licenses` semuanya bersih.


## 2026-10-05 · Sebelum tag v1.4.0: patokan ffmpeg, versi, berkas antara, bukti Deno

Atas permintaan pemilik proyek, empat hal diselesaikan sebelum `v1.4.0` ditandai. **Tag belum
dibuat.**

### 1. Patokan ffmpeg

| | |
|---|---|
| masalahnya | BtbN hanya menyimpan 14 build harian terakhir; build terakhir tiap bulan disimpan dua tahun ("Release Retention Policy" di README BtbN/FFmpeg-Builds). Patokan lama `autobuild-2026-09-28-13-06` build harian biasa: sekitar dua minggu sesudah terbit, semua salinan v1.4 akan mendapat 404 |
| patokan baru | `autobuild-2026-09-30-13-08`, `ffmpeg-N-127021-ge0c94b2d1c-{win64-gpl.zip, linux64-gpl.tar.xz}` |
| rilisnya ada | daftar rilis BtbN lewat API GitHub memuat tag itu, bersama build akhir bulan sejak `2024-11-30` — kebijakannya terlihat berlaku |
| checksum cocok | `85c4a463…718a1` (win64) dan `3a2a94e7…f2b66` (linux64) di `checksums.sha256` rilis itu **sama** dengan digest aset yang dilaporkan GitHub |
| dipasang sungguhan | di aplikasi yang berjalan, profil kosong: diunduh, cocok dengan checksum, dibongkar, menjawab `ffmpeg version N-127021-ge0c94b2d1c-20260930` |
| dijaga tes | `ffmpeg_is_pinned_to_a_build_btbn_keeps` menolak patokan yang tanggalnya bukan hari terakhir bulannya; `only_the_last_day_of_a_month_counts_as_month_end` mencakup patokan lama dan tahun kabisat |
| tetap harus dilihat orang | build akhir bulan pun hilang sesudah dua tahun, jadi tiap rilis memeriksa patokannya (DECISIONS 2026-10-05) |

**Kalau URL yang dipatok menjawab 404**, sebelumnya Onsa mengatakan "Rilisnya tidak terjangkau.
Coba lagi nanti." — salah, karena mencoba lagi tidak akan pernah berhasil. Sekarang 404/410
menjadi kalimatnya sendiri. Disimulasikan di aplikasi yang berjalan dengan server lokal yang
menjawab 404 untuk semua jalur, lewat `ONSA_RELEASES_URL` (hanya menerima alamat mesin ini).
Yang tampil sesudah menekan "Setuju dan unduh" pada ffmpeg:

> Rilis yang ditunjuk Onsa versi ini sudah tidak ada di sumbernya (404), jadi mencoba lagi tidak
> akan menolong. Perbarui Onsa, atau ambil programnya sendiri lewat "Buka halaman unduhan resmi".

disertai tombol **Buka halaman unduhan resmi** tepat di bawahnya dan, di "Lihat detail",
`the release answered 404 Not Found`. Server lokalnya mencatat satu permintaan,
`/BtbN/FFmpeg-Builds/releases/download/autobuild-2026-09-30-13-08/checksums.sha256`: daftar
checksum diambil lebih dulu, jadi 190 MB tidak diunduh untuk sesuatu yang tidak bisa diperiksa.

### 2. Versi

`1.4.0` di `Cargo.toml` (dan `Cargo.lock`), `src-tauri/tauri.conf.json`, `ui/package.json`
(dan `package-lock.json`), serta nama paket di README. Tes baru
`every_place_that_carries_the_version_says_the_same` gagal bila ketiganya berbeda.

### 3. Berkas antara tidak pernah terlihat oleh pemantau folder

**Diperbaiki dulu, baru dibuktikan.** yt-dlp sekarang bekerja di `<cache>/downloads/<id>/`, di
luar semua folder library; Onsa sendiri yang memindahkan berkas akhirnya ke
`<folder library>/Unduhan/<artis>/`. Alasan pemilihan caranya di DECISIONS 2026-10-05.

Dibuktikan di aplikasi yang berjalan (build rilis, profil kosong, PATH bersih), dengan folder
library ber-aksara Jepang dan spasi (`musik uji 音楽`), dan sebuah pengamat terpisah yang
membaca seluruh isi folder library **tiap ~10 ms** dan mencatat setiap nama yang pernah muncul:

| unduhan | format | hasil |
|---|---|---|
| Me at the zoo | MP3 (konversi) | selesai |
| Me at the zoo | FLAC (konversi) | selesai |
| Me at the zoo | Asli (`.m4a`, tanpa konversi) | selesai |

- **14.398 kali dibaca dalam 156 detik; nama yang pernah terlihat: tepat tiga**, yaitu ketiga
  berkas akhir. Tidak ada `.m4a` sebelum konversi, `.temp.m4a`, `.webp`, atau `.png` thumbnail.
- Semua itu memang ada — di folder kerja. Baris perintah ffmpeg yang direkam saat berjalan
  menulis `…\cache\downloads\1\jawed\Me at the zoo [jNQXAC9IVRw].m4a`, `.temp.m4a`, `.webp`,
  dan `.png` di sana.
- **Database: sebelum 0 baris, sesudah 3 baris, 3 berstatus `ok`, 0 berstatus hilang.**
- Folder kerja kosong lagi sesudahnya.

Putaran kedua: tiga lagu sekaligus (MP3), salah satunya berjudul Korea. Putaran ini menemukan
**dua bug**, keduanya diperbaiki lalu diulang:

- yt-dlp di Windows mencetak path hasil lewat pipa dalam code page konsol, jadi
  `PSY - GANGNAM STYLE(강남스타일) M⧸V` tercetak tanpa huruf Koreanya, dan berkas yang
  disebutkan tidak ada. Sebelum perbaikan berkas antara, bug ini tersembunyi — path cetakan
  hanya masuk log. Sekarang Onsa mengambil berkas audio yang memang ada di folder kerja, bukan
  path cetakan.
- Pembaca stderr di `runner` berhenti membaca pada baris pertama yang bukan UTF-8. Pipa yang tidak
  dibaca lagi bisa penuh dan menghentikan yt-dlp. Sekarang keluaran dibaca sebagai byte dan
  diterjemahkan dengan lunak.

Ulangan: **ketiganya selesai**, judul Korea masuk dengan nama aslinya; dua yang sudah ada
**ditimpa** dengan baris library yang sama (id 4 dan 5 tetap); **6 baris, 0 hilang**; pengamat
hanya melihat berkas akhir.

### 4. Bukti Deno, dengan salinan milik Onsa saja

**Asal baris lama.** `deno-2.9.0` dan yt-dlp `2026.06.09` adalah Deno dan yt-dlp WinGet di PATH
sistem mesin ini, dijalankan dari terminal biasa — bukan salinan milik Onsa (lihat koreksi di
bagian M10b).

**Ulangan.** PATH diganti `C:\Windows\system32;C:\Windows`; `where deno` dan `where yt-dlp`
tidak menemukan apa pun. Onsa memasang sendiri yt-dlp `2026.08.19`, Deno `2.9.7`, dan ffmpeg.
Baris perintah yang **benar-benar dikirim Onsa** ke yt-dlp, direkam dari daftar proses saat unduhan
berjalan (jalur folder uji disingkat `…`):

```
"…\profil\data\bin\yt-dlp.exe" --newline --no-warnings --progress-template download:%(progress)j
  --print after_move:filepath --no-playlist -f bestaudio[ext=m4a]/bestaudio[ext=mp3]/bestaudio[ext=aac]
  --embed-metadata --embed-thumbnail -x --ffmpeg-location …\profil\data\bin\ffmpeg.exe
  --audio-format mp3 --js-runtimes deno:…\profil\data\bin\deno.exe
  -o "…\profil\cache\downloads\1\%(artist,uploader)s/%(title)s [%(id)s].%(ext)s"
  https://www.youtube.com/watch?v=jNQXAC9IVRw
```

Argumen yang sama ditambah `-v`, dengan yt-dlp milik Onsa dan PATH bersih:

```
[debug] yt-dlp version stable@2026.08.19 from yt-dlp/yt-dlp [594bd50c2] (win_exe)
[debug] exe versions: ffmpeg N-127021-ge0c94b2d1c-20260930 (setts), ffprobe N-127021-ge0c94b2d1c-20260930
[debug] JS runtimes: deno-2.9.7
[debug] [youtube] [jsc] JS Challenge Providers: bun (unavailable), deno, node (unavailable), quickjs (unavailable)
```

Tanpa Deno (salinan yt-dlp yang sama di folder tanpa Deno di sebelahnya, PATH bersih):

```
[debug] JS runtimes: none
WARNING: [youtube] No supported JavaScript runtime could be found. Only deno is enabled by default; ...
```

**Hal yang perlu diketahui:**

- yt-dlp juga mencari Deno **di foldernya sendiri**. Karena Deno milik Onsa berada di sebelah
  `yt-dlp.exe` di `bin/`, yt-dlp menemukannya walau tanpa `--js-runtimes`. Argumen itu tetap
  dikirim karena menyebut jalurnya dengan pasti.
- **Peringatan yt-dlp tidak pernah sampai ke layar Onsa**, karena Onsa menjalankannya dengan
  `--no-warnings`. Teks penjelasan Deno ada di kamus sejak M10b tapi tidak pernah ditampilkan
  komponen mana pun. Supaya "diperingatkan dengan jelas tanpa Deno" benar di aplikasi, baris Deno
  di halaman Unduhan sekarang menampilkan peringatan berwarna *caution* selama Deno belum ada.
  Perubahan ini **di luar empat poin yang diminta** dan dilaporkan di sini, bukan ditambal diam-diam.

### Jumlah unduhan paralel

Diluruskan ke SPEC §7.3: **bisa diatur, bawaan 2** (rentang 1–4, pilihan "Sekaligus" di samping
pilihan format). Di aplikasi yang berjalan: bawaan terbaca 2; disetel 3 → 3, 9 → 4, 0 → 1. Tiga lagu
diantrekan dengan pengaturan 2: jumlah yang berjalan per sampel 0,5 detik `2×20, 1×15, 0×1`,
**maksimal 2**.

### Laporan M10b terhadap SPEC §7.1, §7.3, dan "Belum dikerjakan (M10b)"

| Butir | Status | Keterangan |
|---|---|---|
| §7.1 tiga program pengunduh (yt-dlp, ffmpeg+ffprobe, Deno) + fpcalc | selesai | keempatnya diunduh Onsa sendiri |
| §7.1 satu pengelola untuk semuanya; pencarian pilihan → `bin` → PATH | selesai | `onsa-downloader::programs` |
| §7.1 lokasi `<app_data>/bin/` | selesai | |
| §7.1 daftar nama, sumber, perkiraan ukuran sebelum tombol setuju | selesai | termasuk fpcalc di halaman Metadata |
| §7.1 sumber hanya rilis resmi GitHub | selesai | yt-dlp, Deno, BtbN, Chromaprint; dijaga tes |
| §7.1 verifikasi checksum; sidik di kode bila rilis tidak menerbitkan | selesai | tiga cara, tanpa cara keempat |
| §7.1 unduhan otomatis fpcalc dengan pembongkar yang sama | selesai | |
| §7.1 tombol ke halaman rilis resmi "di tempat sebuah program disebut belum ada" | **menyimpang** → SPEC diubah | keputusan 2026-10-05: tombol itu untuk tempat Onsa tidak bisa memasang sendiri (lihat di bawah tabel) |
| §7.1 opsi "pakai program sistem" | selesai | |
| §7.1 tombol update yt-dlp (`-U` **atau unduh ulang**) dan versi tiap binary | selesai | "Perbarui" mengunduh ulang rilis terbaru; versi tiap program tampil |
| §7.3 array argumen, tanpa shell | selesai | |
| §7.3 `CREATE_NO_WINDOW` | selesai | diuji di M10a, tidak diuji ulang hari ini |
| §7.3 batal menghentikan seluruh pohon proses | selesai | diuji di M10a; folder kerja ikut dihapus saat batal, tapi itu belum diuji di aplikasi |
| §7.3 unduhan paralel bisa diatur, bawaan 2 | selesai (hari ini) | M10b memasangnya tetap 3 tanpa pengaturan — itu menyimpang dan sudah diluruskan |
| §7.3 antrean unduhan disimpan di DB | **belum** → v1.4.1 | antrean hanya di memori; hilang saat Onsa ditutup |
| §7.3 folder output default di dalam folder library | selesai | `<folder library pertama>/Unduhan` |
| §7.3 bila folder output di luar library, tanyakan apakah ditambahkan | **belum** → v1.4.1 | folder output tidak bisa dipilih sama sekali, jadi pertanyaannya tidak pernah muncul |
| §7.3 catatan tanggung jawab hak konten | selesai | |
| M10a-belum: Deno dan ffmpeg (arsip) | selesai | |
| M10a-belum: antrean paralel (bawaan 2) | selesai (hari ini) | lihat §7.3 |
| M10a-belum: antrean disimpan di database | **belum** → v1.4.1 | |
| M10a-belum: menanyakan folder keluaran di luar library | **belum** → v1.4.1 | |
| M10a-belum: tombol `yt-dlp -U` khusus | **menyimpang** (diizinkan SPEC) | unduh ulang, yang SPEC §7.1 izinkan |
| (temuan) peringatan tanpa Deno tidak tampil | selesai (hari ini) | lihat poin 4 |
| (temuan) berkas antara masuk library lalu hilang | selesai (hari ini) | lihat poin 3 |

**Keputusan pemilik proyek atas tabel ini (2026-10-05):** peringatan Deno disetujui; rentang
paralel 1–4 diterima; SPEC §7.1 diubah supaya tombol halaman rilis resmi muncul di tempat Onsa
tidak bisa memasang program itu sendiri (sesudah 404 atau unduhan yang gagal), bukan di setiap
baris yang belum terpasang; antrean di DB dan pertanyaan folder output menjadi **sisa M10b di
v1.4.1**, sebelum M16.

**Selisih yang tersisa terhadap SPEC §7.1 yang baru:** kodenya menampilkan tombol itu sesudah
404, tapi belum sesudah kegagalan unduhan lainnya (checksum tidak cocok, rilis tidak
terjangkau). Tidak diubah — keputusan kali ini hanya dokumen.

### Pemeriksaan

`cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
`cargo test --workspace`, `npm run check`, dan tes UI bersih di Windows (`scripts/check.sh`).

## 2026-10-10 · v1.4.1: sisa M10b

Empat hal yang diminta pemilik proyek. **Tag belum dibuat.**

### 1. Antrean unduhan disimpan di DB

Migrasi 7 menambah tabel `download_queue`; satu baris per unduhan yang belum berakhir, dengan
format dan folder tujuannya. Saat Onsa dibuka, yang tersisa kembali sebagai **menunggu**, dan
halaman Unduhan menyebutnya: "*n* unduhan belum selesai sejak Onsa terakhir ditutup", dengan
tombol **Lanjutkan**. Alasan tidak berjalan sendiri di DECISIONS 2026-10-10.

Dibuktikan di aplikasi yang berjalan (build rilis, PATH bersih), dengan **proses Onsa dimatikan
paksa** — lebih keras daripada menutup jendela:

| | hasil |
|---|---|
| migrasi pada profil lama (versi 6, 6 lagu) | naik ke versi 7 tanpa kehilangan apa pun |
| 3 unduhan FLAC, 1 sekaligus; Onsa dimatikan saat item ke-2 berjalan | DB menyimpan yang belum berakhir; tidak ada yt-dlp/ffmpeg yang tertinggal hidup |
| Onsa dibuka lagi | yang tersisa kembali sebagai *menunggu*; tidak ada yang berjalan sendiri |
| yang sedang berjalan saat dimatikan ("lima", dua berkas `.part`/thumbnail di folder kerja) | kembali sebagai *menunggu*; folder kerjanya dibersihkan saat Onsa dibuka |
| tombol **Lanjutkan** ditekan di layar | selesai; antrean di DB kosong lagi |
| ulangan dengan build final: Queen (berjalan) + PSY (menunggu), dimatikan, dibuka, Lanjutkan | keduanya kembali *menunggu*, keduanya selesai; **15 lagu, 0 hilang**, folder kerja kosong |

**Bug yang ditemukan dan diperbaiki saat menguji:** sesudah antrean di DB kosong, SQLite memberi
id 1 lagi, sehingga unduhan baru tertukar dengan unduhan lama di layar dan tertahan "sedang
diunduh". Sekarang `AUTOINCREMENT`, dijaga tes
`an_id_is_never_given_out_twice_even_once_the_queue_is_empty`.

Satu hal yang tidak berubah: judul di antrean adalah judul dari pratinjau. Kode untuk menyimpan
judul asli dari progres yt-dlp ada, tapi keluaran progres yang diminta Onsa tidak membawa judul,
jadi jalur itu tidak pernah terpakai di uji ini.

### 2. Folder output dan pertanyaan §7.3

Folder output **bisa dipilih** ("Pilih folder…", dan "Kembali ke folder bawaan"), karena tanpa
itu pertanyaannya tidak punya kesempatan muncul. Dibuktikan di aplikasi yang berjalan:

| | hasil |
|---|---|
| tombol "Pilih folder…" membuka dialog Windows yang sungguhan, folder dipilih | tersimpan; pertanyaan "Folder ini di luar library … Tambahkan folder ini ke library?" muncul dengan dua tombol |
| "Biarkan di luar" | pertanyaannya hilang, diganti catatan; unduhan MP3 masuk ke `di luar 外\jawed\…`; **library tetap 11 lagu** |
| Onsa dimatikan dan dibuka lagi dengan folder yang sama | **tidak ditanya lagi** |
| folder lain di luar library, "Tambahkan ke library" | folder masuk daftar folder library; unduhan ke sana muncul sebagai lagu ke-13, status `ok` |
| "Kembali ke folder bawaan" | kembali ke `musik uji 音楽\Unduhan` |

**Yang tidak sepenuhnya terbukti:** dialog folder Windows hanya bisa dikendalikan lewat
keyboard dari luar, dan ketikan itu meleset — dialog memilih folder lain milik pemilik mesin
(`Documents\Call of Duty MWII`), hanya ke pengaturan profil uji, dan tidak ada yang ditulis ke
sana. Jadi untuk folder uji tertentu, path-nya diberikan ke perintah yang sama yang dipanggil
tombol itu sesudah dialog menjawab, lalu tampilannya dimuat ulang. Bagian dialog → pengaturan →
pertanyaan muncul tetap terbukti dari pilihan yang meleset itu.

### 3. Tombol halaman resmi sesudah pemasangan gagal

Disimulasikan dengan server lokal di tempat GitHub (`ONSA_RELEASES_URL`):

| kegagalan | halaman | yang tampil |
|---|---|---|
| checksum tidak cocok (yt-dlp) | Unduhan | "Checksum-nya tidak cocok…" + **Buka halaman unduhan resmi** |
| rilis menjawab 500 (ffmpeg) | Unduhan | "Rilisnya tidak terjangkau…" + **Buka halaman unduhan resmi** |
| checksum tidak cocok, lalu 500 (fpcalc) | Metadata | alasannya + **Buka halaman unduhan resmi** |
| sebelum ada yang gagal | keduanya | tombol itu **tidak ada** — yang ada tombol setuju/"Unduh fpcalc" |

Dua hal ikut diperbaiki: di halaman Metadata, alasan kegagalan fpcalc dulu terhapus oleh
pembacaan ulang daftar program sesudahnya; dan tombol halaman resmi di sana dulu selalu tampil
selama fpcalc belum ada, yang kini tidak sesuai §7.1.

### 4. `windows-sha256.txt`

Dibuat di setiap build rilis dan ikut artifact `onsa-installer-windows`; pada tag ia diunggah ke
halaman rilis bersama installer, seperti `linux-sha256.txt`. Formatnya diuji dengan
`sha256sum -c`. Unggahan ke halaman rilis baru bisa terbukti saat tag.

### Temuan dari v1.4.0 yang ikut ditutup

Pilihan **"Sekaligus"** di v1.4.0 tidak punya baris di panel bantuan halaman Unduhan, padahal
setiap kontrol harus punya. Sekarang ada, bersama kontrol baru v1.4.1. Teks bantuan berkas di
halaman Unduhan (versi Inggris menyebut subfolder "Downloads", padahal namanya `Unduhan`) dan
penjelasan fpcalc di Bantuan ikut diluruskan.

### Pemeriksaan

`cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
`cargo test --workspace`, `npm run check`, dan tes UI bersih di Windows (`scripts/check.sh`).

**Uji pemilik proyek (2026-10-11)** atas build 38014769295: checksum installer cocok dengan
`windows-sha256.txt`, pengaturan lama aman sesudah memasang menimpa, antrean pulih, dan keempat
langkah dengan pemilih folder sungguhan sesuai. Bagian yang di atas tercatat "tidak sepenuhnya
terbukti" (dialog folder) kini terbukti oleh pemilik proyek. Ditandai `v1.4.1`.

## 2026-10-16 · M16: tampilan — selesai, ditandai `v1.5.0` pada 2026-10-23

**Selesai**: skema tema yang diperdalam (font per tema, teks hiasan, dekorasi, layout khas
sebagai data, warna jendela-di-dalam-jendela), tiga preset standar (Klasik, Galeri, Layar
penuh), dan keenam tema baru — Kokpit Tua, Laut Dalam, Jendela Biru, Lorong Kuning, Siang
Mimpi, Krom Saku — masing-masing dengan layout khasnya. Keenam tema lama dan font yang hanya
mereka pakai (Chakra Petch, Share Tech Mono, B612 biasa, Barlow, Barlow Condensed) sudah
dihapus, begitu juga `palet-preview.html`. Rinciannya di `docs/DECISIONS.md` 2026-10-10,
2026-10-11, dan 2026-10-16.

**Kriteria selesai (bagian 10 konsep), cara verifikasinya di Windows:**

| # | Kriteria | Bukti |
|---|---|---|
| 1 | Tampil sesuai konsep di layout khasnya | Tangkapan layar keenam tema dikirim ke pemilik proyek untuk dinilai |
| 2 | 18 susunan preset + 6 layout khas bersih | `scripts/layout-check.mjs`: 192 tampilan (6 tema × 4 susunan × 4 halaman × 1280×800 dan 820×600), 0 temuan; `--self-test` menangkap keenam jenis cacat yang ditanam |
| 3 | Kontras | `the_new_themes_can_be_read`, `the_window_inside_the_window_can_be_read`; warna yang diubah tercatat di DECISIONS |
| 4 | Warna nada | `a_theme_that_leans_leans_somewhere_you_can_see` (CIEDE2000, beda rona, keterbacaan di latar sebenarnya) |
| 5 | Dekorasi bergerak berhenti, tak berkedip >1/detik | `scripts/motion-check.mjs`: semua animasi berhenti di hemat daya (lewat kotak centangnya sendiri) dan gerak dikurangi; yang tercepat 6 detik |
| 6 | Font dibundel dengan lisensi | `every_font_a_theme_may_name_is_bundled_with_its_licence` |
| 7 | Pilihan tema lama berpindah | tes `a_choice_of_a_theme_that_has_gone_…`; di aplikasi: `kaca-asap` → Laut Dalam, `kubikel-biru` → Jendela Biru |
| 8 | Tidak ada tombol palsu | pemeriksa tata letak: tiap tombol punya aksi, kursor tangan hanya di yang bisa ditekan; bilah judul Jendela Biru tanpa tombol |
| 9 | Tema pengguna skema lama terbaca atau ditolak dengan alasan jelas | tes `a_theme_written_before_m16_…`; di aplikasi: tema lama terbaca dengan perbaikan yang disebut, berkas rusak ditolak dengan alasan berbahasa Indonesia dan "Lihat detail" |

Baris menu Jendela Biru diuji lewat port debugging Onsa sendiri: Alt+B ↓↓ Enter membuka Playlist,
Alt+T → Enter membuka Rapikan, Esc mengembalikan fokus, tombol "onsa" membuka Berkas, Putar >
Jeda menjeda dan memutar lagi, Alt sendirian tidak membuka apa pun. Pengujian itu menemukan satu
bug (menu terbuka sendiri saat layout dipasang ulang), yang sudah diperbaiki.

**Belum terbukti / tertunda:**
- **Linux**: kedua pemeriksa hanya jalan di Windows (WebKitGTK tidak punya port debugging seperti
  WebView2). Pemilik proyek menguji paket Linux di WSL.
- **Pergantian tema di profil uji** pada 2026-10-16: dugaannya ketikan yang masuk ke jendela uji
  yang merebut fokus (DECISIONS 2026-10-17), tidak terbukti. Jendela uji kini dibuka tanpa
  fokus, dan setiap pergantian tema dicatat di log.

**Sebelum tag v1.5 (2026-10-17, permintaan pemilik proyek):**
- **Ukuran milik layout**: susunan mendapat `sizes` (sampul, judul, kotak lirik, spektrum).
  Jendela Biru memakai sampul 190 px dan susunan `instrument` tanpa pelat dan dial, sehingga
  judul, format, lirik, dan spektrum terlihat tanpa gulir pada 1280×800. Pemeriksa tata letak
  dijalankan ulang: 192 tampilan, 0 temuan; pemeriksa gerak: 0 kesalahan.
- **Port debugging hanya di build uji** (`src-tauri/src/inspection.rs`, fitur cargo
  `test-harness`). Sebelumnya installer rilis pun membuka port kalau variabel lingkungannya ada.
  CI menjalankan build rilis dengan port diminta dan gagal kalau port menjawab; build uji
  dipakai sebagai kontrol bahwa port memang bisa terlihat (`scripts/port-check.mjs`). Di mesin
  ini kontrol positifnya sudah dicoba (build uji menjawab); pemeriksaan "tertutup" berjalan di
  CI.
- **Jendela uji tanpa merebut fokus** (`ONSA_TEST_BACKGROUND`, hanya di build uji): jendela
  yang memegang fokus tidak berubah sesudah Onsa uji menyala.

**Ditandai `v1.5.0` (2026-10-23)** sesudah pemilik proyek menguji build CI 39088286913 di
Windows dan WSL, termasuk pemeriksaan port debugging: lancar.

## 2026-10-24 · Situs promosi (`site/`)

**Selesai**: halaman promosi tiga bahasa (Inggris di `/`, Indonesia di `/id/`, Jepang di
`/ja/`) dengan hero, galeri keenam tema, fitur, program pendukung, platform, tanya jawab, dan
footer. Situs dibangun `site/build.mjs` dan diperiksa `site/check.mjs`, lalu dideploy ke
GitHub Pages lewat `.github/workflows/site.yml`. Keputusannya di DECISIONS 2026-10-24.

**Cara verifikasi**: `check.mjs` lulus di ketiga halaman, dan diuji dengan menanam tiga cacat
(kata "open source", gambar yang hilang, tombol unduh berversi) yang ketiganya tertangkap. Di
browser, lebar 375 px tidak menggulir ke samping di ketiga bahasa, mode terang dan gelap
dicoba, dan pemilih bahasa diklik (Indonesia → Jepang → Inggris). Tautan keluar dicek dengan
`curl`: repo, rilis, dan Issues 200, dan `releases/latest` sampai di v1.5.0.

**Tertunda**: tidak ada.

**Sesudahnya (2026-10-24)**: tangkapan keenam tema dan `og.png` dipasang (DECISIONS
2026-10-24, "Tangkapan layar situs"); README menyebut dua tema gelap dan empat terang,
ringkasan v1.5, dan tautan ke situs; kolom Homepage repo kini ke situs. Ikon final dibuat dari
sketsa pemilik proyek dan dipasang di aplikasi dan situs (DECISIONS 2026-10-24, "Ikon final").

**Ditandai `v1.5.1` (2026-10-24)**: ikon final dan perbaikan dokumen sejak `v1.5.0`, tanpa fitur
baru (keputusan pemilik proyek). Berikutnya v1.6 "Lirik & metadata" (M17, lalu M7b), dimulai
sesudah pemilik proyek mengonfirmasi.

## 2026-12-04 · I0: patokan perilaku v1.5.1 (RENCANA-INTI)

**Selesai**: tes yang merekam apa yang bisa dilihat antarmuka dari backend, supaya pemindahan kode
ke `onsa-core` (I1–I6) tidak bisa mengubahnya diam-diam. Kode aplikasi tidak disentuh; yang
ditambah hanya dua berkas tes dan empat berkas rekaman.

| Rekaman | Berkas | Isi |
|---|---|---|
| Command | `src-tauri/tests/baseline/commands.txt` | 137 command yang didaftarkan `lib.rs`, masing-masing dengan argumen yang dikirim antarmuka dan jawabannya |
| Tipe JSON | `src-tauri/tests/baseline/ipc-types.txt` | 136 tipe yang dibaca atau ditulis serde (DTO, event, pengaturan, aturan smart playlist), diringkas ke yang menentukan JSON-nya |
| Event | `src-tauri/tests/baseline/events.txt` | 13 nama event |
| Skema DB | `crates/onsa-library/tests/baseline/schema.txt` | `user_version 7` dan setiap tabel, indeks, dan trigger library baru |

**Cara kerjanya**: tes `src-tauri/tests/baseline.rs` membaca sumber Rust (bukan menjalankan
aplikasi), membuang komentar dan modul tes, lalu mencatat tiap tipe ber-`Serialize`/`Deserialize`
hanya sejauh yang menentukan JSON: nama field dan varian, tipenya, serta atribut `serde` dan
`cfg`. Visibilitas, derive lain, komentar, tata letak, dan path modul tidak ikut, jadi sebuah tipe
boleh pindah berkas atau crate tanpa menggagalkan tes. Tes skema membuat library baru lewat
`Library::open` dan membaca `sqlite_master`. Bila perubahan memang disengaja (misalnya M17
menambah command), tes dijalankan sekali dengan `ONSA_BASELINE_UPDATE=1` dan berkas rekamannya
di-commit bersama perubahannya.

**Bukti bahwa tes menangkap perubahan** (perubahan sementara, dikembalikan dengan
`git checkout` sesudahnya):

| Perubahan sementara | Hasil |
|---|---|
| Command `app_info` diganti nama `about_app` | `the_commands_are_the_ones_recorded` gagal: `- app_info()->AppInfo`, `+ about_app()->AppInfo` |
| Field `track_id` di `ChangeDto` diganti `song_id` | `the_ipc_types_are_the_ones_recorded` gagal dan menunjuk baris `ChangeDto` lama dan baru |
| Event `player://sleep` diganti `player://sleep-timer` | `the_events_are_the_ones_recorded` gagal |
| Kolom `note` ditambahkan ke `download_queue` di migrasi V7 | `a_new_library_has_the_recorded_schema` gagal |
| Komentar baru, `pub` → `pub(crate)`, dan derive lain di `ChangeDto` | keempat tes **tetap lulus** (bukan perubahan kontrak) |

**Batas yang perlu diketahui**: tes membaca deklarasi, bukan nilai JSON yang benar-benar
dikirim. Yang tidak tertangkap: tipe *mana* yang dikirim sebuah event (nama event dan bentuk
tiap tipe tertangkap, pasangannya tidak), dan `impl Serialize` buatan tangan (saat ini tidak
ada). Format URL protokol `onsa://cover/...` juga belum direkam.

**Koreksi angka**: RENCANA-INTI semula menyebut 138 command. Yang benar 137; hitungan lama ikut
menghitung baris `tauri::generate_handler!` sendiri. RENCANA-INTI sudah dibetulkan.

**Pemeriksaan** (Windows): `cargo fmt --check` bersih; `cargo clippy --workspace --all-targets
-- -D warnings` bersih; `cargo test --workspace` lulus semua, termasuk lima tes baru; `npm run
check` 0 galat dan 0 peringatan; `scripts/layout-check.mjs` pada build uji (`--features
test-harness`, `ONSA_TEST_BACKGROUND=1`, profil baru berisi enam berkas sinus sintetis di folder
beraksara Jepang dan berspasi, lagu sedang diputar): 192 tampilan, 0 temuan. Jendela uji ditutup
sesudahnya. Sisi Linux lewat CI.

**Tertunda**: tidak ada. Berikutnya I1, sesudah pemilik proyek mengonfirmasi. (Dua batas di atas,
pasangan event dan URL cover, ditutup di langkah 0 I1.)

## 2026-12-04 · I1: crate `onsa-core` dan modul yang sudah bebas Tauri (RENCANA-INTI)

**Langkah 0, tambahan patokan** (commit terpisah, sebelum ada yang dipindah):

| Rekaman | Berkas | Isi |
|---|---|---|
| Isi event | `src-tauri/tests/baseline/event-payloads.txt` | 13 baris `event <- tipe`, dibaca dari setiap `emit` beserta bentuk JSON tipenya (mis. `player://sleep <- struct Status{…}`, `lyrics://arrived <- i64`) |
| Alamat cover | `src-tauri/tests/baseline/cover-address.txt` | skema `onsa` di `lib.rs`; yang dibaca `cover_protocol` dan `proposed_cover` dari path (literal, tipe `parse`, nilai bawaan 512, kode status, header), `is_a_hash`, `THUMB_SIZES`; dan cara `backend.ts` menulis alamatnya (`cover/{id}/{size}`, `proposed/{key}/{size}`, `http://onsa.localhost/` di Windows, `onsa://localhost/` di tempat lain) |

Tipe isi event dicari dengan aturan sederhana (literal struct, `Tipe::fn`, nama lokal dari `let`
atau parameter, panggilan method yang tipe kembaliannya satu-satunya). Bila suatu saat tipenya tak
bisa ditentukan, tes gagal dengan pesan yang menyebut ekspresinya, bukan diam.

Bukti (perubahan sementara, lalu dikembalikan): event `player://sleep` dikirim dengan `()` → muncul
`+ player://sleep <- ()`; bawaan ukuran di `cover_protocol` diganti 128 → baris server lama/baru
muncul; `coverUrl` menulis `covers/` → baris `ui` lama/baru muncul.

**Langkah 1, pemindahan** (satu commit per modul): `queue`, `settings`, `net`, `keys`, `proposal`,
`musicbrainz`, `theme/` sekarang di `crates/onsa-core`. `src-tauri/src/lib.rs` memasukkannya dengan
`use onsa_core::{…}` (dan `pub use onsa_core::theme`), jadi semua path `crate::…` lama tetap
berlaku. Yang tidak bisa dipindah persis apa adanya (rincian di DECISIONS 2026-12-04):

- `QueuePlace` (dari `dto.rs`) dan `KeyTest` (dari `commands.rs`) ikut pindah ke `queue` dan `net`,
  karena modul itu memakainya dan `onsa-core` tidak boleh bergantung balik ke `src-tauri`.
- `include_str!` tema bawaan dan path font di tes tema bertambah satu `../`.
- Dua field `FetchTrouble` diberi komentar dokumentasi karena `missing_docs`.
- Workflow rilis: penjaga key kini `cargo test --release -p onsa-core keys::`. Dengan `-p onsa`
  perintah lama tidak menemukan tes dan lulus begitu saja.

Tes lama tidak diubah selain baris `use` (`use crate::commands::KeyTest;` di tes `net` dihapus).
Jumlah tes unit aplikasi + inti tetap 142; tes patokan lulus tanpa perlu diperbarui.
`cargo tree -p onsa-core` tidak memuat Tauri maupun `onsa-downloader`.

**Pemeriksaan** (Windows): `cargo fmt --check` bersih; `cargo clippy --workspace --all-targets
-- -D warnings` dan versi `--features test-harness` bersih; `cargo test --workspace` 440 lulus, 0
gagal; `npm run check` 0 galat dan 0 peringatan; `scripts/layout-check.mjs` pada build uji
(profil baru, enam sinus sintetis di folder beraksara Jepang dan berspasi, lagu diputar): 192
tampilan, 0 temuan. Jendela uji ditutup sesudahnya. Sisi Linux lewat CI.

**Tertunda**: tidak ada. Berikutnya I2, sesudah pemilik proyek mengonfirmasi.

## 2026-12-04 · Sebelum I2: CI, penjaga key, dan galat tema

- **CI `be2174f`**: hijau (Windows, Linux, lisensi, paket Linux, `.deb` di mesin bersih). Run
  untuk `f188dbd` (I0) merah, tetapi karena `apt` di job paket Linux habis waktu 10 menit, bukan
  karena kode; I1 berjalan di atasnya dan lulus.
- **Penjaga key di workflow rilis** kini menghitung tes yang jalan dan gagal bila 0, atau bila
  `a_keyless_build_has_no_key_built_in` tidak ikut. Dicoba di sini: dengan `-p onsa-core` lulus
  (6 tes), dengan `-p onsa` gagal dengan pesan yang jelas. Filter lain di CI dan rilis yang
  menyebut crate hanya `clippy -p onsa --features test-harness`, yang memeriksa fitur milik
  `onsa` dan tidak menjalankan tes.
- **`theme/parse.rs`** memakai `thiserror` (`ThemeError`), bukan `anyhow`. Teks galatnya tampil
  ke pengguna lewat `Trouble::said`, jadi ada tes baru yang mengunci teksnya; tes itu lulus dulu
  pada versi `anyhow`, lalu pada versi baru. Pengecualian di DECISIONS dihapus. Commit ini juga
  menyelaraskan `Cargo.lock`, yang tertinggal di commit pemindahan tema.

## 2026-12-04 · I2: event lewat trait, folder lewat parameter (RENCANA-INTI)

**Selesai** (satu langkah per commit):

1. `onsa_core::events::Events`, trait satu metode untuk mengirim event, dengan tes bahwa payload
   sampai apa adanya.
2. Tes patokan event juga membaca `crates/onsa-core/src`, dan mengenali payload literal
   (`true`, `"teks"`, `1u8`). Bukti: event percobaan di core memunculkan
   `+ player://probe` dan `+ player://probe <- u8`, lalu dikembalikan.
3. `src-tauri` mengisi trait dengan `ToWindow(&AppHandle)` di atas `AppHandle::emit`. Event dari
   `player`, `sleep`, `lyrics`, `library`, `editor`, dan `matching` kini lewat trait. Rekaman
   event dan isinya tidak perlu diperbarui.
4. `onsa_core::paths::Folders` (data, cache, log, konfigurasi). Tauri ditanya sekali di `setup`.
   Perintah daftar tema tidak lagi bertanya ke Tauri sendiri.

**Verifikasi di build uji** (profil baru dengan enam sinus sintetis, ditambah satu tema pengguna
di `config/themes`): tema pengguna muncul di `theme_list`, jadi folder konfigurasi yang
diberikan memang dipakai. Event yang diterima jendela dalam 3 detik pemutaran:
`player://meter`, `player://position`, `player://state`, dan `player://sleep` (dari
`sleep_arm`), dengan JSON camelCase seperti sebelumnya. Layout-check: 224 tampilan (tujuh tema,
termasuk tema uji), 0 temuan. Log tanpa galat. Jendela uji ditutup sesudahnya.

**Pemeriksaan** (Windows): `cargo fmt --check` bersih; clippy workspace dan `--features
test-harness` bersih; `cargo test --workspace` 443 lulus, 0 gagal; `npm run check` 0 galat dan 0
peringatan. Sisi Linux lewat CI.

**Tertunda**: tidak ada. Berikutnya I3, sesudah pemilik proyek mengonfirmasi.

## 2026-12-04 · Sebelum I3: apt di job paket Linux

Langkah apt di job `linux packages` dicoba sampai tiga kali, masing-masing dengan batas 6 menit
dan `Acquire::Retries=3`. Baru tiga kali gagal berturut-turut yang membuat job merah, dengan
pesan bahwa penyebabnya apt (jaringan atau mirror), bukan kode. Skripnya dicoba di sini dengan
`sudo` tiruan: lulus di percobaan ketiga, dan gagal dengan pesan itu bila ketiganya gagal.

## 2026-12-04 · I3: pemutar, timer tidur, lirik (RENCANA-INTI)

**Selesai** (satu modul per commit):

1. Yang dibutuhkan pemutar pindah lebih dulu, apa adanya: `ErrorCode`, `TrackDto` dan
   `QueueEntryDto`, serta bentuk antrean tersimpan (`QueueState`, `QUEUE_KEY`, `POSITION_KEY`).
   `src-tauri` mengekspor ulang dari tempat lamanya.
2. `onsa_core::player::Player<H>`: pemutar lama dengan `AppHandle` diganti `Host` kecil
   (event, tampilan media sistem, menyimpan sesi, memberi tahu library bahwa berkas hilang).
   Ketiga yang terakhir tetap di `src-tauri` di atas `Shell` (media sampai I5, sesi dan library
   sampai I4). `src-tauri` menyimpan `Player` sebagai alias tipe.
3. `onsa_core::sleep`: timer dengan `Host` yang memberi pemutar dan menutup Onsa. Tes baru untuk
   memasang dan membatalkan, sampai JSON yang diterima jendela.
4. `onsa_core::lyrics`: urutan sumber (sunting pengguna, `.lrc`, tag, jawaban LRCLIB yang
   tersimpan, lalu LRCLIB), utas pencarian, dan jawaban ke jendela. Ketujuh command tetap di
   `src-tauri`, masing-masing satu baris. Tes baru untuk tidak ada, `.lrc` kosong, dan `.lrc`
   berisi (path beraksara Jepang dan spasi).

Rekaman tes patokan (command, tipe IPC, event dan isinya) tidak berubah satu baris pun.

**Cek pemutaran di build uji** (profil baru, enam sinus 20 detik, `.lrc` bersinkron di lagu 1):

- putar: playhead maju; jeda: playhead diam;
- seek ke 12 s: 12,6 s sesudah 0,7 s;
- berikut/sebelumnya: 02 → 03 → 04; sebelumnya sesudah lewat 3 s kembali ke awal lagu, sekali
  lagi ke lagu sebelumnya;
- gapless: 19,65 s lagu 4 langsung disusul 0,30 s lagu 5, tanpa keadaan berhenti;
- crossfade 3 s: lagu berikut mulai saat lagu lama di sekitar 17 s;
- EQ: peaking −12 dB di 330 Hz menurunkan puncak dari −20,8 ke −32,8 dB, kembali saat dimatikan;
- timer tidur "akhir lagu", fade 2 s, jeda: hitung mundur, volume turun sampai −60 dB, lalu jeda,
  setelan volume kembali 0 dB, status timer bersih;
- lirik sinkron: baris yang menyala di layar Now Playing mengikuti posisi (1; 3,5; 6,5; 9,5 s);
- pemulihan antrean: dijeda di lagu 3 pada 7,42 s, proses dihentikan, dibuka lagi: 6 lagu,
  lagu 3, 7,42 s, jeda; putar melanjutkan dari situ.

Layout-check: 192 tampilan, 0 temuan. Jendela uji ditutup sesudahnya.

**Pemeriksaan** (Windows): `cargo fmt --check` bersih; clippy workspace dan `--features
test-harness` bersih; `cargo test --workspace` 445 lulus, 0 gagal; `npm run check` 0 galat dan 0
peringatan. Sisi Linux lewat CI.

**Tertunda / dicatat**:

- Timer "akhir lagu" menjeda sekitar 0,4 s sesudah lagu berikut mulai (detak 0,5 s ditambah fade
  yang dimulai saat sisa ≤ fade). Perilaku ini sudah ada sebelum I3; tidak diubah karena I3 tidak
  boleh mengubah perilaku.
- Pemulihan antrean dicek dengan menghentikan proses, bukan tombol tutup: menutup jendela hanya
  menambah ukuran jendela ke sesi, sementara antrean dan posisi sudah ditulis setiap berubah.
- Kasus "sunting pengguna menang atas `.lrc`" belum punya tes di core, karena override butuh lagu
  hasil scan.

Berikutnya M17, sesudah pemilik proyek mengonfirmasi.

## 2026-12-04 · M17: batch lirik, dan dua perbaikan sebelumnya

**Selesai**:

1. Timer tidur "akhir lagu" menjeda di mesin, tepat di akhir lagu (`Engine::end_after`), juga
   saat gapless dan crossfade. Ada 4 tes mesin baru. Sesudah audit: timer tidak menjeda lagi
   apa yang sudah dijeda mesin.
2. Tes core: lirik ketikan pengguna menang atas `.lrc` dan lirik tertanam, pada lagu hasil scan.
3. Batch lirik:
   - skema v8 berisi tabel `lyrics_batch` dan indeks parsial `lyrics_batch_todo`;
   - modul `onsa_core::lyrics::batch` dengan 5 tes;
   - 6 command dan event `lyrics://batch`;
   - di UI: kartu di setelan Lirik, menu klik kanan "lirik untuk daftar/folder ini", teks id/en,
     dan artikel di Bantuan.
4. Perbaikan dari audit:
   - status batch dihitung dengan satu query tanpa join;
   - resume yang datang saat utas berakhir tidak hilang (2 tes yang gagal pada kode lama).
5. Tes patokan diperbarui sekali: command, event, tipe IPC, skema. Isinya hanya tambahan.

**Cek di build uji** (profil baru, 10 lagu WAV 6 detik di folder `lirik campur テスト`):

- Isi library uji:
  - 01 punya `.lrc` sinkron, 02 punya `.lrc` teks biasa, 03 punya lirik tertanam;
  - 04 diberi lirik ketikan;
  - 05, 06, 08 tidak dikenal LRCLIB, 07 dan 09 dikenal;
  - 10 tidak punya artis.
- Internet dan simpan `.lrc` dinyalakan. Batch seluruh library dihentikan pada 6/10. Onsa ditutup
  lewat permintaan tutup biasa, lalu dibuka lagi: status 6/10, tidak berjalan. Batch dilanjutkan
  sampai 10/10.
- Laporan:
  - sinkron: 3 (01 berkas; 07 dan 09 dari LRCLIB);
  - teks biasa: 3 (02 berkas, 03 tag, 04 ketikan);
  - tidak ketemu: 4 (05, 06, 08 "LRCLIB tidak punya"; 10 "kurang info").
- 10 lagu, masing-masing sekali. Lirik ketikan 04 utuh. Checksum `.lrc` 01 dan 02 tidak berubah.
  `.lrc` baru hanya untuk 07 dan 09.
- Timer "akhir lagu", jeda, fade 0, dua putaran masing-masing:
  - crossfade 3 s: terjeda di lagu berikut pada 0,000 s, lagu berikut tidak pernah berbunyi;
  - gapless: hasil yang sama;
  - 1,5 s kemudian pemutaran masih terjeda dan timer sudah mati;
  - putar yang ditekan langsung sesudah jeda tetap berjalan.
- Layout-check: 240 tampilan (halaman setelan Lirik ditambahkan), 0 temuan. Satu putaran
  sebelumnya mencatat satu tampilan Now Playing 820×600 bertumpuk sesaat, kemungkinan karena
  lirik datang di tengah pengukuran. Tampilan itu tidak muncul lagi dalam 3 putaran tema itu dan
  1 putaran penuh.
- Jendela uji ditutup sesudahnya.

**Tes seek berulang** (seluruh tes mesin, 110 kali per commit, sebelum dan sesudah perbaikan
timer, bergantian): `seek_is_smooth_and_sample_accurate` lulus semuanya.

**Pemeriksaan** (Windows):
- `cargo fmt --check` bersih;
- clippy workspace dan `--features test-harness` bersih;
- `cargo test --workspace` 458 lulus, 0 gagal;
- `npm run check` 0 galat dan 0 peringatan.

Sisi Linux lewat CI.

**Tertunda / dicatat**:

- Timer "akhir lagu" yang dinyalakan kurang dari 60 ms sebelum akhir lagu masih membiarkan awal
  lagu berikutnya terdengar memudar (`shortcut:` di `worker.rs`).

## 2026-12-04 · M17 lengkap: tempel lirik dan editor ketuk

**Selesai**:

1. `repeat_all_starts_the_queue_over` goyah karena tesnya, bukan kodenya. Satu kali `drain` bisa
   membawa dua awal lagu ketika thread mesin tertinggal di bawah beban, sehingga tes melihat
   `[0, 1, 0, 1]`: urutannya benar, hanya lebih satu. Tes sekarang memeriksa tiga yang pertama.
   Lulus 100 dari 100 run seluruh tes mesin.
2. Pembersih teks tempelan dan pembuat LRC dari ketukan di `onsa_core::lyrics::paste`, dengan 3
   tes.
3. `save_words` menyimpan lirik sebagai suntingan, sehingga bisa dibatalkan di Riwayat. Lirik
   yang sudah ada dari sumber mana pun tidak diganti tanpa persetujuan (kode `would_replace`).
   `.lrc` dan tag lagu tidak ditulis. Lirik bersinkron baru mengembalikan geseran waktu ke 0.
   Ada 1 tes, termasuk membatalkan lewat riwayat.
4. Tiga command tipis: `lyrics_tidy`, `lyrics_from_taps`, `lyrics_save`. Tes patokan hanya
   bertambah: 3 command dan kode galat `WouldReplace`.
5. UI: tombol "Ubah lirik" di panel lirik membuka dialog tempel/rapikan/ketuk, dengan dialog
   konfirmasi penggantian. Teks id/en dan artikel Bantuan ditambahkan.

**Cek di build uji** (profil M17, lagu 02 yang punya `.lrc` teks biasa, dikendalikan lewat
halaman Onsa sendiri):

- Teks tempelan berisi:
  - "3 Contributors", judul "… Lyrics", `[Intro]`, `[Chorus]`, "Reff:";
  - nomor `1.` dan `2)`;
  - spasi tak-putus, tab, dan karakter lebar-nol;
  - tiga baris kosong berturut-turut, baris "7", "You might also like", dan "…12Embed".

  "Rapikan" menyisakan empat baris bersih dengan satu baris kosong di antara bait.
- Tiga baris diketuk pada 0,7 / 1,9 / 3,3 s dan tercatat 0,70 / 1,91 / 3,31 s. Spasi pada
  tombol Ketuk tidak menjeda lagu. Baris keempat disimpan tanpa waktu.
- Simpan memunculkan "Ganti lirik yang ada?" karena ada `.lrc`. Sesudah disetujui, sumbernya
  "edited", bersinkron, geseran 0. Checksum `.lrc` sama sebelum dan sesudah.
- Diputar ulang dari awal: baris yang menyala di Now Playing berganti pada 0,83 / 1,97 / 3,38 s
  (diambil tiap 100 ms).
- Dialog editor diperiksa di 820×600 dan 1280×800, mode teks dan mode ketuk: tidak ada yang
  bergeser ke samping, tertutup, terpotong, atau bertumpuk.
- Layout-check: 240 tampilan, 0 temuan.
- Jendela uji ditutup.

**Pemeriksaan** (Windows):
- `cargo fmt --check` bersih;
- clippy workspace dan `--features test-harness` bersih;
- `cargo test --workspace` 462 lulus;
- `npm run check` 0 galat dan 0 peringatan.

Sisi Linux lewat CI.

**Tertunda / dicatat**:

- Pembersih memakai aturan tetap. Iklan atau label dengan bentuk lain dari yang tercantum di
  DECISIONS tetap tertinggal dan bisa dihapus tangan sebelum menyimpan.
- Editor ketuk hanya untuk lagu yang sedang diputar.
- CI Ubuntu pertama gagal di `after_ending_the_next_track_waits_paused` (tes dari perbaikan timer
  M17). Penyebabnya tes: `resume()` diterima thread mesin belakangan, dan sampai saat itu sink uji
  merender hening tanpa menunggu. Tes sekarang menunggu keadaan Playing dulu, seperti tes jeda
  lain. Lulus 100 dari 100 run, dua sekaligus. Kegagalan lama tidak muncul di Windows dengan
  beban yang sama, jadi buktinya penalaran atas kode sink, bukan reproduksi.
- Belum ada tag rilis, sesuai permintaan.

## 2026-12-05 · v1.6.0: draf rilis, belum diterbitkan

- Versi 1.6.0 di `Cargo.toml`, `Cargo.lock`, `tauri.conf.json`, `ui/package.json`,
  `ui/package-lock.json`, dan README. Catatan rilis id + en di `docs/rilis/v1.6.0.md`.
- Workflow rilis dijalankan manual pada commit `9e1b9d7` (run 47356280430), tanpa key: ketiga
  variabel key kosong, dan penjaga key menjalankan 6 tes di Windows dan di Ubuntu, termasuk
  `a_keyless_build_has_no_key_built_in`. Pemeriksaan port debugging lulus di keduanya.
- GitHub Release `v1.6.0` dibuat sebagai **draf** dengan installer Windows, `.deb`, AppImage,
  dan kedua berkas sha256 dari run itu. Tag belum ada; tag dibuat GitHub saat draf diterbitkan.
- Isi v1.6.0 hanya M17. M7b (sampul) belum masuk.

## 2026-12-05 · v1.6.0: batch lirik berhenti di ±130 lagu (laporan pemilik proyek)

**Penyebab** (dari log dan library di laptop pemilik proyek, dibaca tanpa diubah):

- Log hanya berisi "the lyrics run stopped: LRCLIB cannot be reached" pada 00:48:42, lalu tiga
  kali lagi sesudah Lanjutkan. Detail galatnya tidak tercatat karena di level debug.
- Di `lyrics_batch`, 130 lagu selesai dan 347 masih menunggu. Lagu pertama yang menunggu (urutan
  131) adalah satu album penuh dalam satu berkas, 8088 detik.
- Selisih dari lagu 130 (00:48:36) ke henti (00:48:42) pas untuk dua permintaan cepat plus jeda
  1,5 s dan 3 s. Jadi permintaannya ditolak cepat, bukan timeout.
- Permintaan yang sama ke LRCLIB menghasilkan **HTTP 400** `{"message":"duration: must be
  between 1 and 3600","name":"ValidationError"}`. Tanpa durasi: 404 biasa.
- Kesimpulan: bukan 429, bukan timeout, bukan DNS. Onsa menganggap 400 sebagai "tidak bisa
  dihubungi", jadi batch selalu berhenti di lagu itu.
- **Tidak ada lagu yang salah dicatat "tidak ketemu"**: lagu yang gagal tetap menunggu (`kind`
  NULL). Ke-74 lagu "none/none" adalah jawaban 404 dari LRCLIB.

**Diubah** (keputusan di DECISIONS 2026-12-05):

1. Durasi di atas 3600 s tidak dikirim (`onsa-lyrics`, 1 tes).
2. Jawaban LRCLIB dibagi tiga: menjawab, "belum bisa" (408/429/5xx/koneksi), dan pertanyaan
   ditolak (4xx lain). Yang ditolak dicatat "LRCLIB menolak pertanyaannya" dan batch jalan terus.
3. "Belum bisa": coba lagi lagu yang sama sesudah 5 s, 15 s, 60 s, 5 menit, atau sesuai
   `Retry-After` (maksimum 15 menit). Sesudah itu batch berhenti dengan pesan, dan Lanjutkan
   mulai dari lagu itu. Selama menunggu, halaman Lirik menyebut kapan dicoba lagi (`retryIn`).
4. Sesudah 429 jeda dasar dilipatgandakan (1,5 s sampai 12 s). Halaman 429 yang bukan JSON
   tetap terbaca status dan `Retry-After`-nya.
5. Lanjutkan membuka lagi lagu yang terlewat karena internet mati. Bila tak ada yang tersisa,
   tombolnya "Coba lagi yang terlewat (n)".
6. Kegagalan koneksi dicatat di log level info beserta alasannya.
7. Tes patokan: hanya bertambah field `retryIn` di `BatchStatus`.

**Tes baru**: 429 dengan Retry-After dan jeda yang melebar; timeout dua kali lalu berhasil;
server mati sampai batch berhenti lalu hidup lagi dan Lanjutkan mulai dari lagu itu; pertanyaan
ditolak; lagu offline dibuka lagi; klasifikasi status; 429 berbadan HTML lewat server loopback.

**Pemeriksaan** (Windows): fmt bersih, clippy workspace dan `--features test-harness` bersih,
`cargo test --workspace` 470 lulus, `npm run check` 0/0.

**Cek di build uji** (sesudah pemilik proyek menutup Onsa-nya; LRCLIB palsu di loopback lewat
`ONSA_LRCLIB_URL`, profil baru per skenario, 10 lagu M17, dikendalikan lewat halaman Onsa sendiri):

- **429 + `Retry-After: 3` berbadan HTML**, dua kali: lagu yang sama ditanya lagi sesudah 3 s,
  lalu 6 s (jeda dasar sudah dilipatgandakan). Sesudahnya jeda antarlagu 6 s, dan batch selesai
  10/10 tanpa berhenti.
- **Server memutus koneksi terus**: lagu yang sama ditanya lagi pada +5, +15, +60, dan +300 s,
  lalu batch berhenti sendiri (383,9 s). Halaman Lirik menampilkan pesan berhenti dan tombol
  Lanjutkan. Laporan hanya berisi 3 lagu yang sudah selesai, tanpa "tidak ketemu" palsu.
- **Server hidup lagi**: Lanjutkan diklik, dan batch mulai dari lagu yang gagal ("Nada Empat")
  sampai 10/10.
- **Hitungan mundur**: tangkapan layar 4 s setelah tunggu 60 s dimulai menampilkan "tried again
  in 55 seconds". Ini dua perbaikan dari cek ini: pesan semula statis, dan angka yang dilaporkan
  bisa lebih pendek dari tunggu sebenarnya (Retry-After 3 s, padahal jedanya 6 s).
- **Offline lalu online**: 5 lagu tercatat `offline`. Dengan internet menyala muncul "Coba lagi
  yang terlewat (5)". Sesudah diklik, keempat lagu yang bisa ditanyakan dapat lirik, dan lagu
  tanpa artis tercatat "kurang info".
- **Log** kini menyertakan sebab dasar kegagalan koneksi, bukan hanya "error sending request"
  (perbaikan ketiga dari cek ini, dengan 1 tes).
- Layout-check: 240 tampilan, 0 temuan. Jendela uji dan server palsu ditutup.
- Pemeriksaan sesudah perbaikan: fmt, clippy (juga `test-harness`), `cargo test --workspace` 471
  lulus, `npm run check` 0/0.

## 2026-12-05 · v1.6.0 diterbitkan

Pemilik proyek menguji installer draf di library aslinya: batch selesai sampai 477, dan lagu 131
lewat sebagai "tidak ketemu". Draf diterbitkan, dan tag `v1.6.0` dibuat GitHub di `747234d`. Tag itu
menjalankan workflow rilis (run 47487349001, sukses; penjaga key 6 tes di kedua sistem), dan
workflow mengganti kelima aset dengan hasil build-nya sendiri, 8–10 menit sesudah terbit. Ketiga
berkas yang diunduh dari rilis cocok dengan daftar hash-nya:

- `Onsa_1.6.0_x64-setup.exe` `3c424ba159b76ed5dfbfd27bd4eb0ca1db4677d7bf25709f1140de34887e456d`
- `Onsa_1.6.0_amd64.deb` `62422ce0b75f1a7c3c83cd40332e7ea1efe0f150d12ff7067d57aabd675a39f9`
- `Onsa_1.6.0_amd64.AppImage` `d85f882e50c19269c291bc325cf98c06d5dd5d45b3d4333c7ac14ba5edef5d46`

Halaman Onsa di situs portofolio diperbarui ke v1.6.0 (repo myu-porto, `e8ec63e`).

## 2026-12-05 · I4: library, sesi, editor, tidy, folder, pencocokan (RENCANA-INTI)

**Selesai** (satu modul per commit):

1. `onsa_core::library`: utas library, job, status scan, dan pengawas folder, generik atas
   `Events`. Shell membuka kedua koneksi, memutuskan rescan pertama, dan tetap melayani sampul.
2. `onsa_core::session`: membaca/menyimpan nilai sesi dan memulihkan antrean saat Onsa dibuka.
   Ukuran, letak, dan mode jendela tetap di shell.
3. `onsa_core::tidy`: scope, usulan, pratinjau, terapkan, tulis, ganti nama, pindah, riwayat,
   urungkan. Pemilih folder tetap di shell.
4. `onsa_core::editor`: field satu lagu, pratinjau, terapkan, tulis (memakai `tidy::field_of`).
5. `onsa_core::folders`: lepas, ikuti, kecualikan/sertakan subfolder, buang ke Recycle Bin.
6. `onsa_core::matching`, `onsa_core::acoustid` (pertanyaan ke AcoustID), `onsa_core::online`
   (status, mulai, sampul). Menjalankan fpcalc tetap di shell lewat trait `Fingerprinter`,
   begitu juga perintah program luar.

Rekaman tes patokan tidak berubah; tes patokan kini mencari `is_a_hash` di semua crate.
Tes core baru: library (tambah folder → scan → event), sesi (antrean dan posisi), tidy
(edit → riwayat → urungkan), folder (kecualikan → sertakan → lepas), fpcalc dicek sekali per run.

**Cek di build uji** (profil baru, 10 WAV di folder beraksara Jepang dan spasi, MusicBrainz palsu
di loopback lewat `ONSA_MUSICBRAINZ_URL`):

- folder ditambahkan lewat command `library_add_folder` (dialog OS tidak dikendalikan, lihat
  di bawah); scan 10/10, 44 ms;
- putar: `playing`, playhead 1,41 s;
- edit tag judul lewat editor → tersimpan sebagai sunting; urungkan di Riwayat → judul kembali,
  run tercatat sudah diurungkan;
- tidy: pratinjau, terapkan, urungkan satu run; rencana ganti nama `{artist} - {title}` benar.
  `tidy_auto` tidak punya usulan untuk berkas uji yang tagnya sudah rapi;
- usulan metadata online: 10/10 lagu, tiap lagu punya usulan MusicBrainz (keyakinan 1,00, judul,
  artis, album, tahun, nomor trek); tanpa fpcalc, `fingerprinter: false`;
- event `library://scan`, `library://changed`, `match://progress` tetap sampai ke jendela.

Layout-check: 240 tampilan, 0 temuan. Jendela uji dan server palsu ditutup sesudahnya.

**Pemeriksaan** (Windows): `cargo fmt --check` bersih; clippy workspace dan `--features
test-harness` bersih; `cargo test --workspace` 475 lulus, 0 gagal; `npm run check` 0 galat dan 0
peringatan. Sisi Linux lewat CI.

**Untuk pemilik proyek** (dialog OS tidak dikendalikan dari sini): di build biasa, Pengaturan →
Library → tambah folder → pilih folder musik di dialog → pastikan scan berjalan dan lagu muncul;
di halaman Rapikan, tombol pilih folder membuka dialog dan folder terpilih tampil sebagai scope.

**Tertunda**: tidak ada untuk I4. Berikutnya I5, sesudah pemilik proyek mengonfirmasi.

## 2026-12-06 · I5: pagar desktop (RENCANA-INTI)

**Selesai** (satu modul per commit):

1. `inspection` → `src-tauri/src/desktop/inspection.rs`; rujukan path di CI, skrip, CLAUDE.md,
   dan `Cargo.toml` ikut diperbarui.
2. `tray`, beserta command `tray_setup` (pindah dari `commands.rs`).
3. `media` (souvlaki); `Host::now_playing` memanggilnya hanya di `cfg(desktop)`.
4. Bagian jendela dari `session` → `desktop/window.rs`: `WindowMode`, ukuran/letak, mini
   player, `window_set_mini`, `remember_window`, `close_to_tray`. Di `session.rs` tinggal
   `save`, `load`, dan `MAIN_WINDOW`. `app_state` membaca mode mini lewat `AppHandle`.
5. `open`, beserta plugin single-instance.
6. `acoustid` (`Fpcalc`), 7. `sources`, 8. `ytdlp`, 9. `downloads`.
10. `onsa-library`: `trash` hanya dipasang di luar Android/iOS. Di sana setiap tempat dijawab
    `NoTrashHere`, jadi tidak ada berkas yang dihapus.

`src-tauri/src/desktop/` dipasang dengan `#[cfg(desktop)]` (diset `tauri-build`). `lib.rs`
mengimpor ulang nama modulnya, jadi jalur `crate::tray` dan seterusnya tetap. Pemanggilan dari
kode bersama (setup, daftar handler, `player.rs`, `app_state`) juga diberi `#[cfg(desktop)]`.
Nama command dan event tidak berubah, tidak ada migrasi, tidak ada teks UI baru.

**Pemeriksaan** (Windows): `cargo fmt --check` bersih; clippy workspace dan `-p onsa
--features test-harness` bersih; `cargo test --workspace` 475 lulus, 0 gagal (rekaman tes
patokan tidak berubah); `npm run check` 0 galat, 0 peringatan. Sisi Linux lewat CI.

**Tidak dijalankan**: uji di build uji dan layout-check, atas permintaan pemilik proyek (akan
dites sesudah semuanya stabil). Tidak ada berkas `ui/` yang berubah. `cargo check` untuk
Android belum bisa di mesin ini (tidak ada NDK untuk `libsqlite3-sys`); itu tugas job CI I6.

**Tertunda**: `src-tauri` belum bisa dikompilasi untuk Android. `online.rs` (command
`program_*`, fpcalc) dan dependensi `onsa-downloader`/souvlaki/single-instance masih dipakai
tanpa syarat. Itu bagian milestone aplikasi Android, bukan I6 (yang hanya mengecek crate inti).

CI run 47599331650 hijau untuk I5: check Windows dan Linux, licences, paket Linux, dan instal .deb.

## 2026-12-06 · I6: cek kompilasi Android di CI (RENCANA-INTI)

**Selesai**: job `android core (cargo check)` di `.github/workflows/ci.yml` menjalankan
`cargo check --target aarch64-linux-android -p onsa-audio -p onsa-library -p onsa-lyrics
-p onsa-core` dengan `RUSTFLAGS=-D warnings`. Compiler C diambil dari NDK yang ada di runner
(API 29 = Android 10), untuk `libsqlite3-sys` dan `aws-lc-sys`. Job desktop tidak diubah.

**Verifikasi**: sebelum masuk `main`, job dicoba sendirian di branch sementara
(`i6-android-trial`, run 47599419117): hijau dalam 1 menit 4 detik. Di log, keempat crate Onsa
tercantum sebagai "Checking", dan `trash` tidak ikut dikompilasi, jadi cabang `delete.rs` dari I5
yang berlaku. Branch itu sudah dihapus. Di `main`, run 47600028842 hijau: job Android 1 menit
5 detik, dan check Windows/Linux, licences, serta paket Linux tetap lulus.

**Tertunda**: rencana RENCANA-INTI selesai sampai I6. Berikutnya M7b (keputusan 2026-12-04 no.
8), atau milestone aplikasi Android, tergantung keputusan pemilik proyek.

## 2026-12-06 · M7b: sampul, "(beragam)", total dan komentar

**Selesai** (SPEC §8; tiga commit fitur):

1. **Total trek, total disk, dan komentar** bisa diedit di editor tag. Seperti komposer dan
   lirik, nilainya dibaca dari berkas bila Onsa belum menyimpan editan. Tanpa migrasi.
2. **Sampul**: di editor tag, sampul lagu tampil dengan tombol **Ekspor sampul…** (gambar
   utuh, lewat dialog simpan) dan **Hapus sampul**. Mengganti (lewat Cover Art Archive) dan
   menghapus sampul kini menunggu sebagai editan; **Tulis ke berkas** menanam gambarnya, dengan
   sisi terpanjang paling besar 1200 px (gambar yang lebih besar diubah ke JPEG 90). Opsi
   **Tanam sampul dengan ukuran aslinya** ada di Pengaturan → Metadata. Gambar yang ada di berkas
   sebelum ditimpa disimpan di cache, jadi urungkan mengembalikan gambar yang persis sama.
   Pindai ulang tidak menghapus sampul yang dipilih atau dihapus di Onsa.
3. **"(beragam)"**: edit massal di halaman Rapikan kini menampilkan kelima field sekaligus.
   Field yang isinya sama di semua lagu cakupan terisi nilainya; yang berbeda tampil
   "(beragam)" dan dibiarkan kecuali diisi.

Rekaman tes patokan diperbarui sekali, hanya dengan yang baru dari M7b: command
`track_cover_remove` dan `track_cover_export`, argumen `keep_full_covers` (opsional) di
`settings_set_metadata`, dan field baru di `MetadataPrefs`, `MetadataDto`, `TrackFieldsDto`.

**Tes baru**: total dan komentar tertulis lalu terbaca balik (MP3 ber-ID3v2 yang dibuat saat tes);
sampul 2400×1600 tertanam 1200×800, bertahan saat pindai ulang, dihapus dari berkas, urungkan
mengembalikan gambar yang sama, dan tertanam utuh bila diminta; `fit_for_tag` tidak menyentuh
gambar kecil.

**Pemeriksaan** (Windows): `cargo fmt --check` bersih; clippy workspace dan `test-harness`
bersih; `cargo test --workspace` 478 lulus, 0 gagal; `npm run check` 0/0; tes antarmuka 56
lulus.

**Tidak dijalankan**: uji di build uji dan layout-check, atas permintaan pemilik proyek.

**Untuk pemilik proyek** (dialog OS tidak dikendalikan dari sini): Sunting tag sebuah lagu →
Ekspor sampul… → simpan → buka gambarnya; Hapus sampul → Tulis ke berkas → pemutar lain tidak
lagi menampilkan sampulnya; Riwayat → urungkan → sampulnya kembali. Di halaman Rapikan, pilih
folder berisi album berbeda dan periksa bahwa Album tampil "(beragam)".

**Batas**: gambar sampul yang hanya ada di cache bisa hilang bila folder cache dibersihkan
sebelum ditulis; penulisan lalu gagal dengan pesan, dan berkasnya tetap utuh. Format yang tidak
bisa menyimpan gambar (WAV dengan RIFF INFO saja) ditolak saat menulis, seperti lirik.

CI run 47602695820 hijau untuk M7b (check Windows/Linux, Android core, licences, paket Linux).

## 2026-12-06 · v1.6.1: draf rilis, belum diterbitkan

- Versi 1.6.1 di `Cargo.toml`, `Cargo.lock`, `tauri.conf.json`, `ui/package.json`,
  `ui/package-lock.json`, dan README (`04cad95`). Catatan rilis id + en di `docs/rilis/v1.6.1.md`.
  CI untuk commit itu hijau (run 47603507513).
- Workflow rilis dijalankan manual pada `04cad95` (run 47603514157), tanpa key. Penjaga key: 6 tes
  lulus, termasuk `a_keyless_build_has_no_key_built_in`. Pemeriksaan port debugging lulus di
  Windows dan Linux ("port 9555 stayed closed").
- GitHub Release `v1.6.1` dibuat sebagai **draf** dengan target `04cad95`, berisi installer Windows,
  `.deb`, AppImage, `windows-sha256.txt` dari run itu, dan `linux-sha256.txt` yang dihitung dari
  kedua paket yang diunduh:
  - `Onsa_1.6.1_x64-setup.exe` `bb77acd30e9b60ee5fb4bd5f2ab62cdb542577a7da10376d30b725a516fb92ae`
  - `Onsa_1.6.1_amd64.deb` `898a31987421e619c43a1127a75ba3873ff1f96c7b94588b613420300fa4913d`
  - `Onsa_1.6.1_amd64.AppImage` `01e444ddce1058dc2275e72c006393cebe8aa7427b887410983c2730835e0a63`
- Tag belum ada; GitHub membuatnya saat draf diterbitkan pemilik proyek. Uji manual dilewati atas
  permintaan pemilik proyek, jadi draf ini belum pernah dipasang.

## 2026-12-06 · Usulan milestone aplikasi Android

Ditulis di SPEC §15 sebagai A1–A7 (shell Android yang terkompilasi, termasuk membereskan
`online.rs` untuk `cfg(mobile)`; susunan HP; background dan layar kunci; sinkron HP–laptop;
membaca folder musik HP; DAC USB; rilis Android), dengan urutan yang disarankan. Belum ada yang
dikerjakan. Menunggu keputusan pemilik proyek tentang urutannya (SPEC §16).

## 2026-12-07 · A1: shell Android yang terkompilasi

Dikerjakan atas keputusan pemilik proyek 2026-12-07 (Android sebelum v1.7; urutan A1 → A2 → A3 →
A4 → A7, lalu A5, A6). Rinciannya di DECISIONS dengan tanggal yang sama.

- `online.rs` dipisah: command `program_*` dan pengelola program ada di `desktop/programs.rs`. Di HP
  pencocokan memakai fingerprinter yang "tidak ada".
- `onsa-downloader`, souvlaki, dan `tauri-plugin-single-instance` hanya dibangun untuk desktop. Tiga
  command pemilih folder hanya ada di desktop.
- Di HP, folder library adalah `Music` di folder data aplikasi
  (`/data/user/0/io.github.mufuyumoku.onsa/Music`), dibuat dan dipindai setiap start. UI
  menyembunyikan pemilih folder dan melewati layar pertama di Android.
- Crate library bernama `onsa_lib` (staticlib, cdylib, rlib) dengan `tauri::mobile_entry_point`.
  `minSdkVersion` 29. tauri naik ke 2.12.5 supaya AAudio bisa dibuka.
- CI: job `android (clippy, debug APK)` menjalankan `cargo check` crate inti, clippy shell untuk
  `aarch64-linux-android`, `tauri android init`, dan build APK debug aarch64 sebagai artefak
  `onsa-android-debug`. CI run 47737277956 di `main` hijau: check Windows/Linux, paket Linux,
  android, licences.

**Pemeriksaan desktop** (Windows): `cargo fmt --check` bersih; clippy workspace bersih;
`cargo test --workspace` 478 lulus, 0 gagal; tes patokan lulus **tanpa diperbarui**; `npm run check`
0/0; tes antarmuka 56 lulus; `cargo deny check licenses` lulus.

**Uji emulator** (laptop ini, Android SDK command-line tools, NDK 30.0.16248370, emulator AVD
`onsa-api34`: Pixel 6, Android 14, google_apis x86_64, akselerasi WHPX). APK debug x86_64 dibangun
lokal dan dipasang dengan `adb install`:
- Aplikasi terbuka, database dibuat (migrasi 1–8), folder `Music` ditambahkan.
- `sinus-440.wav` (sinus 440 Hz, 20 detik, 44,1 kHz 16-bit stereo, dibuat saat uji) disalin ke
  `Music` lewat `adb push` dan `run-as`. Sesudah aplikasi dibuka ulang, log mencatat
  `scan finished seen=1 read=1`, dan lagunya tampil di daftar (0:20).
- Ketuk dua kali di barisnya: lagu terputar. Layar menunjukkan 0:04 dari 0:20, sinyal
  "WAV 44.1 kHz 16-bit" dengan resampler aktif, dan log mencatat
  `output opened device=Default Device rate=48000 channels=2 format=f32`. `dumpsys audio`
  menunjukkan stream AAudio milik aplikasi berstatus `started`.
- Layar diambil dengan `adb exec-out screencap`, dan ketukan dengan `adb shell input tap`.
  Computer use sedang dipakai sesi lain.

**Tertunda**:
- **Android 10: mesin jalan, layar kosong.** Image `system-images;android-29;google_apis;x86_64`
  (r13) diunduh langsung dari dl.google.com dengan izin pemilik proyek, sha1
  `50c2953ab13f312ed797a961577ee74a911d087d` cocok, lalu AVD `onsa-api29` dibuat (salinan
  `onsa-api34` dengan image Android 10). APK x86_64 terpasang dan aplikasinya terbuka: migrasi
  jalan, folder `Music` ditambahkan, `scan finished seen=1 read=1`, `output opened ... format=f32`,
  dan `dumpsys audio` menunjukkan stream AAudio aplikasi `started`. Tetapi halamannya kosong:
  image ini membawa Android System WebView **74.0.3729.185** (2019), yang belum mengenal `?.`,
  `??`, method privat, dan container query (diperiksa langsung di halaman lewat port
  debugging). Antarmuka Onsa butuh WebView yang jauh lebih baru. HP Android 10 sungguhan
  memperbarui WebView lewat Play Store; image `google_apis` tidak bisa. Jadi kriteria "terbuka
  di Android 10" baru terpenuhi untuk shell dan mesinnya, belum untuk antarmuka. Pemilik proyek
  menerima ini (2026-12-07): syaratnya WebView 111+, dan WebView yang lebih tua kini mendapat
  halaman pesan. Diuji: di emulator Android 10 (WebView 74) tampil "Update Android System
  WebView in the Play Store" dengan versi 74 disebut; di Android 14 (WebView 113) aplikasi
  tampil seperti biasa.
- Susunan di HP masih susunan desktop. Itu A2.
- Gambar sampul di Android: dikerjakan di A2 (`protocolUrl` memakai `http://onsa.localhost`).
- Gradle mengunduh Build-Tools 35 sendiri dari Google saat build pertama.

## 2026-12-07 · A2: susunan HP

Rinciannya di DECISIONS dengan tanggal yang sama.

- Preset **HP** (`arrangement.ts`) dipakai otomatis di bawah lebar 600 px: satu kolom, sidebar
  menjadi laci, antrean mengambang, bar pemutar di bawah (dua baris, tanpa slider volume),
  Sedang diputar layar penuh.
- Mode sentuh (Android atau pointer kasar): kontrol minimal 48 px, baris daftar 48 px, fader EQ
  48 px dalam dua baris, tooltip lewat tekan lama, menu konteks lewat tekan lama dan tetap di
  dalam layar, halaman tidak tertutup bilah status.
- Fitur khusus desktop disembunyikan di HP. Sampul lewat `http://onsa.localhost`.
- Diperbaiki sekalian: Sedang diputar menumpuk di satu sel pada jendela sempit (semua susunan,
  juga di desktop).

**Pemeriksaan desktop** (Windows): `cargo fmt --check` bersih; clippy workspace bersih;
`cargo test --workspace` 478 lulus, 0 gagal; tes patokan lulus dengan satu pembaruan yang
disengaja (`cover-address.txt`, baris `protocolUrl`); `npm run check` 0/0; tes antarmuka 57
lulus. CI run 47827609135 di `main` hijau (check Windows/Linux, paket Linux, .deb, android,
licences).

**Uji emulator** (AVD `onsa-api34`, Android 14, WebView 113, APK debug x86_64):
- `node scripts/layout-check.mjs --phone` lewat `adb forward` ke port debugging webview:
  **192 tampilan, 0 temuan** (enam tema × 360×800 dan 412×915 × Sedang diputar dan setiap
  halaman di laci). Awalnya 2231 temuan.
- Tekan lama di baris lagu membuka menu konteks; menu dekat tepi kanan bergeser masuk (kanan
  408 dari 412 px).
- Sampul: `http://onsa.localhost/cover/1/128` termuat (128 px), `onsa://localhost/...` gagal.
- WAV di subfolder dengan spasi di nama (`Sampul/uji sampul.wav`) terpindai dan tampil 0:20.

**Tertunda / batas**:
- **Bilah gestur bawah masih menutupi sebagian tombol transport di emulator.** WebView 113
  hanya melaporkan inset atas (49 px); inset bawah 0. WebView baru di HP sungguhan diharapkan
  melaporkannya, tetapi belum diuji. Kalau tidak, insetnya perlu diberikan dari sisi Kotlin
  (A3 menambah plugin Kotlin).
- Tooltip tekan lama belum dicoba di perangkat: dua pemakainya (jalur sinyal, skor cocok di
  Rapikan) tidak tampil dengan data uji ini.
- Pemeriksa tata letak desktop (`layout-check.mjs` tanpa `--phone`) tidak dijalankan ulang.
- "Bisa dipakai dengan jari" diperiksa lewat ukuran target dan tumpang-tindih, bukan dengan
  jari sungguhan.

## 2026-12-08 · Sebelum A3: pengaman WebView dan pemeriksa desktop

- Keputusan pemilik proyek 2026-12-07: Android 10+ dengan WebView 111+ (SPEC §15 A1).
  Pengaman `ui/static/webview-check.js` diuji: Android 10 (WebView 74) menampilkan pesan
  "perbarui WebView"; Android 14 (WebView 113) normal.
- Pemeriksa tata letak **desktop** dijalankan ulang (build uji `--features test-harness`, profil
  baru, enam sinus FLAC di folder `音楽 テスト`, lagu diputar): **240 tampilan, 0 temuan**.
  Jendela uji ditutup sesudahnya.

## 2026-12-08 · A3: latar belakang, layar kunci, dan notifikasi

Rinciannya di DECISIONS dengan tanggal yang sama.

- Plugin `tauri-plugin-onsa-phone`: `MediaSession`, notifikasi media, service latar depan
  `mediaPlayback`, fokus audio, headset dicabut, dan inset bilah sistem.
- `src-tauri/src/android/media.rs`: notifikasi mengikuti pemain (termasuk baris lirik), tombol
  diteruskan ke pemain.
- Bar transport tidak lagi tertutup garis gestur.

**Pemeriksaan desktop** (Windows): `cargo fmt --check` bersih; clippy workspace bersih, dan
clippy `--target x86_64-linux-android` untuk `onsa` dan plugin bersih; `cargo test --workspace`
478 lulus, 0 gagal; tes patokan lulus dengan satu pembaruan yang disengaja (`ipc-types.txt`, dua
tipe plugin); `npm run check` 0/0; tes antarmuka 57 lulus; `cargo deny check licenses` lulus. CI run
47953920923 di `main` hijau (termasuk job android).

**Uji emulator** (AVD `onsa-api34`, Android 14, APK debug x86_64, lewat `adb`):
- Saat memutar: `PlaybackService` berjalan sebagai service latar depan (tipe `mediaPlayback`),
  MediaSession aktif `PLAYING`, notifikasi media ada.
- Layar dimatikan (`KEYCODE_SLEEP`): lagu terus jalan dan antrean pindah ke lagu berikutnya;
  baris lirik di notifikasi terus berganti selama layar mati.
- Layar kunci (PIN sementara di emulator, dihapus sesudahnya): kartu media tampil; ketuk
  berikutnya mengganti lagu, jeda dan putar bekerja.
- Panel notifikasi: kartu media menampilkan judul, baris lirik dari `.lrc` di samping lagu, dan
  sampul `folder.jpg`; ketuk berikutnya mengganti lagu.
- Panggilan masuk (`adb emu gsm call`): lagu jeda; setelah panggilan dibatalkan, lagu lanjut.
- Antrean habis: sesi menjadi `STOPPED`, notifikasi dan service hilang.
- Inset dari Kotlin: atas 49 px, bawah 24 px; tombol transport di atas garis gestur
  (tangkapan layar).

**Tertunda**:
- **Kriteria SPEC A3 menuntut HP sungguhan**: 30 menit dengan layar mati, headset, panggilan
  sungguhan, dan merek HP dicatat. Belum ada; di emulator hanya diuji beberapa menit.
- Headset dicabut (`ACTION_AUDIO_BECOMING_NOISY`) belum diuji: siaran itu dilindungi sistem dan
  tidak bisa dikirim dari `adb`.
- Tombol headset fisik belum diuji (MediaSession meneruskannya ke `onPlay`/`onPause` bawaan).
- Kalau Onsa diusap dari daftar aplikasi terbaru, perilakunya belum diperiksa.

## 2026-12-08 · Pemeliharaan emulator (laptop ini)

Bukan perubahan kode. Ruang disk laptop menipis, jadi lingkungan uji Android dirampingkan:
- AVD `onsa-api29` dan image `system-images;android-29;google_apis;x86_64` dihapus; uji A1 di
  Android 10 sudah selesai. Kalau perlu lagi: `android sdk install` image yang sama (dari
  dl.google.com), lalu buat ulang AVD sebagai salinan `onsa-api34` dengan image Android 10.
- AVD `onsa-api34` tetap ada untuk A4. Snapshot Quick Boot-nya (`snapshots/default_boot`,
  ±2,5 GB) dihapus, dan penyimpanan snapshot saat emulator ditutup dimatikan supaya tidak tumbuh
  lagi: `~/.android/avd/onsa-api34.avd/quickbootChoice.ini` berisi `saveOnExit = false` (sama
  dengan Extended controls → Snapshots → Settings → *Auto-save current state to Quickboot: No*).
  Untuk sekali jalan tanpa mengubah config: `emulator -avd onsa-api34 -no-snapshot-save`.
  Akibatnya emulator selalu cold boot (lebih lambat menyala, tapi tidak menyimpan ±2,5 GB).

## 2026-12-08 · A3 diterima (di emulator)

Pemilik proyek menerima A3 sebagai "selesai di emulator" (DECISIONS 2026-12-08). Uji di HP
sungguhan dipindah ke satu sesi uji pemilik proyek sebelum A7; daftar centangnya
`docs/uji-hp.md` (bagian A3: 30 menit layar mati, headset dicabut, tombol headset, panggilan
sungguhan, usap dari aplikasi terbaru, data perangkat).

## 2026-12-08 · A4: sinkron HP–laptop lewat Wi-Fi

Rinciannya di DECISIONS dengan tanggal yang sama ("Sinkron HP–laptop (A4)").

- Crate baru `onsa-sync`: HTTP/1.1 kecil di atas `std::net`, tanda tangan HMAC-SHA256, unduhan
  yang bisa dilanjutkan (`Range`), penemuan lewat siaran UDP di port 52741.
- `onsa-library::sync` dan migrasi V9: perangkat terpasang, berkas hasil sinkron, playlist hasil
  sinkron, `stats.rating_at`; manifest di laptop, rencana dan penerapan di HP.
- `onsa-core::sync`: laptop (server, pairing dengan kode 6 digit) dan HP (cari, pasangkan,
  sinkron); dua kode galat baru, `unreachable` dan `refused`.
- Plugin HP: nama perangkat (merek + model). `src-tauri`: 11 command, 2 event.
- Antarmuka: Pengaturan → Sinkron, untuk laptop (nyalakan, kode, daftar HP) dan HP (cari,
  alamat dan kode manual, sinkron, kemajuan, pertanyaan sebelum menghapus).
- Sidebar tema Jendela Biru tidak lagi memotong kotak grupnya saat isinya bertambah; panelnya
  bergulir.

**Pemeriksaan**: `cargo fmt --check` bersih; clippy workspace dan clippy
`--target x86_64-linux-android -p onsa` bersih; `cargo test --workspace` lulus (termasuk uji
ujung-ke-ujung laptop + HP lewat loopback di `crates/onsa-core/tests/sync.rs`); tes patokan lulus
dengan pembaruan yang disengaja (11 command, 2 event, tipe sinkron, skema versi 9);
`npm run check` 0/0; tes antarmuka lulus; `cargo deny check licenses` lulus. Pemeriksa tata letak
desktop: 288 tampilan, 0 temuan. Pemeriksa tata letak HP (`--phone --port 9242` di emulator):
204 tampilan, 0 temuan.

**Uji emulator** (AVD `onsa-api34`, Android 14; laptop = build uji di mesin ini dengan
`ONSA_SYNC_BIND=127.0.0.1`; HP mencapainya lewat `10.0.2.2:52741`):
- Penemuan otomatis: tidak menemukan apa pun (NAT emulator tidak meneruskan siaran). Jalur
  manual (alamat + kode) dipakai dan bekerja; penemuan otomatis masuk `docs/uji-hp.md` (4.3).
- Kode salah ditolak, kode benar memasangkan; nama HP tampil di laptop.
- Sinkron pertama: 144 berkas (100 lagu, 10 sampul, 34 `.lrc`); 100 dari 100 lagu bersampul;
  urutan playlist sama dengan laptop; lirik dibaca dari `.lrc`; tidak ada `.part` tersisa.
- Sinkron tanpa perubahan: 0 berkas diunduh. Satu lagu baru + playlist ditambah/dikurangi/diganti
  nama: 1 berkas diunduh, playlist di HP ikut berubah.
- Terputus di antara berkas (aplikasi dihentikan paksa): sinkron berikutnya melanjutkan dan
  selesai, 117 lagu.
- Terputus di tengah berkas WAV 200 MB (dihentikan paksa di ±120 MB): `.part` berisi 90,9 MB,
  sinkron berikutnya melanjutkan dari situ; sha256 di laptop dan HP sama; 128 lagu, tidak dobel.
- Satu lagu dihapus di laptop: terhapus di HP tanpa bertanya. Lima album (50 dari 127 lagu)
  dipindah keluar: HP bertanya dulu (tangkapan layar); "Jangan hapus" membiarkan semuanya.
  Album dikembalikan: 0 berkas diunduh.
- Server sinkron di laptop menyala lagi sendiri saat aplikasi dibuka ulang.
- Catatan: emulator sempat mati sendiri sekali di tengah pemeriksa tata letak HP; dinyalakan ulang
  (cold boot), pemeriksaan diulang dan lulus.

**Tertunda / batas**:
- Penemuan otomatis, Wi-Fi sungguhan, dan dialog firewall Windows belum diuji: masuk
  `docs/uji-hp.md` bagian A4.
- Statistik hanya terbukti lewat tes Rust: aplikasi belum mencatat putaran atau rating sama
  sekali (lihat temuan di DECISIONS). Perlu keputusan pemilik proyek kapan itu disambung.
- Kunci pairing lewat jaringan tanpa enkripsi satu kali, saat pairing; QR nanti menutupnya.
- Sampul yang diedit di HP lalu ditimpa editan dari laptop: laptop yang menang (sinkron satu
  arah untuk editan).

## 2026-12-08 · CI A4 dan A4b: statistik dengar

CI run 48076616427 (commit A4) hijau di semua job.

Rinciannya di DECISIONS dengan tanggal yang sama ("Kunci pairing tanpa enkripsi…" dan "A4b").

- Tombol "Lupakan perangkat" di laptop sudah ada sejak A4 dan mencabut kunci HP; labelnya
  diperjelas.
- `onsa-core::listening`: lagu dihitung diputar sesudah didengar 50% atau 4 menit; seek tidak
  dihitung. Pemutar mencatatnya lewat `Library::record_play`.
- Editor lagu: bagian Statistik (jumlah putar, terakhir diputar, rating lima bintang).

**Uji emulator** (AVD `onsa-api34`; laptop = build uji di mesin ini; lagu uji 2 detik):
- Lima lagu yang diputar di HP masing-masing tercatat satu kali; lagu yang diputar di laptop
  tercatat di laptop.
- Sinkron: angka dari HP (jumlah putar, rating 4) sampai di laptop, dan angka dari laptop (jumlah
  putar, rating 3) sampai di HP, untuk lagu yang sama menurut path.
- Sinkron ulang tanpa memutar: angka tidak berubah. Lagu yang sama diputar sekali di HP dan
  sekali di laptop, lalu sinkron: 3 di kedua sisi (1 + 1 + 1), tidak dobel.
- Rating terakhir menang, dua arah: laptop 5 lalu HP 2 → keduanya 2; HP 1 lalu laptop 4 →
  keduanya 4.
- Rating lewat ketukan sungguhan di HP (`adb input tap` pada bintang ketiga): tersimpan 3, dan
  sampai di laptop sesudah sinkron. Tangkapan layar editor di HP dan desktop diperiksa; bintang
  kelima sempat terpotong di HP dan sudah diperbaiki (satu kolom di layar sempit).

**Pemeriksaan**: lihat commit; fmt, clippy desktop + Android, tes Rust, tes patokan (pembaruan
yang disengaja: `track_rate`, `stats`), `npm run check`, tes antarmuka, dan lisensi dijalankan
sebelum push. Pemeriksa tata letak tidak dijalankan ulang: perubahan antarmukanya hanya di dalam
editor lagu, yang tidak dibuka oleh pemeriksa; editor itu diperiksa lewat tangkapan layar.

**Tertunda**:
- Jumlah skip belum dicatat (aturannya belum diputuskan).
- Uji di HP sungguhan: `docs/uji-hp.md` bagian A4b.

## 2026-12-09 · A7: rilis Android (menunggu kunci pemilik proyek)

Rinciannya di DECISIONS 2026-12-09. CI run 48080495562 (A4b) hijau setelah job ubuntu dijalankan
ulang (langkah apt sempat habis waktu 10 menit; bukan kesalahan kode).

- `src-tauri/android-signing.gradle.kts` dan job `release (android)` di `release-build.yml`:
  APK rilis arm64 bertanda tangan, diperiksa `apksigner`, dilampirkan ke rilis bertag.
- `docs/rilis-android.md`: cara pemilik proyek membuat kunci dan mengisi empat secret.

**Uji lokal** (APK rilis x86_64, ditandatangani **kunci uji sekali pakai** di scratchpad, bukan
kunci rilis; `apksigner` mengenali sertifikatnya):
- Android 14 (`onsa-api34`), setelah APK debug dicopot: 1.6.1 rilis terpasang bersih
  (`versionCode` 1006001, tidak debuggable), dipasangkan, sinkron 183 berkas (127 lagu), satu
  lagu diberi rating. Lalu 1.6.2 (versi dinaikkan sementara, dikembalikan) dipasang di atasnya:
  127 lagu, rating, dan pasangan laptop tetap; sinkron berikutnya 0 berkas diunduh.
- Android 10 (image API 29 diunduh lagi dari dl.google.com, AVD dibuat, lalu dihapus lagi
  sesudah uji untuk menghemat disk): 1.6.1 rilis terpasang bersih dan terbuka; WebView 74 →
  halaman "Perbarui Android System WebView" (keputusan A1). 1.6.2 terpasang di atasnya dan terbuka.
- Pengaman `ONSA_KEYLESS` menolak build lokal karena laptop ini menyimpan key AcoustID di env;
  di CI env itu kosong. Uji lokal dibangun tanpa pengaman itu dan tidak dibagikan.

**Belum (menunggu pemilik proyek)**:
- Kunci dan empat secret (`docs/rilis-android.md`), lalu *Run workflow* untuk melihat job
  `release (android)` hijau dan sidik jari sertifikatnya.
- Kriteria SPEC A7 meminta APK **dari tag versi** di HP bersih Android 10 dan 14; itu butuh tag
  rilis (v1.6.1 masih draf) dan HP sungguhan: `docs/uji-hp.md` bagian A7.

## 2026-12-09 · Draf v1.6.1 dengan APK bertanda tangan

Pemilik proyek mengisi empat secret Android. Release build run 48242145011 di `d6eb315` hijau untuk
Windows, Linux, dan Android. Draf v1.6.1 kini menunjuk `d6eb315` dan berisi installer Windows,
.deb, AppImage, `onsa-1.6.1-android-arm64.apk` (versionCode 1006001), dan tiga berkas sha256;
semuanya dari run itu dan sha256-nya cocok setelah diunduh. Masih **draf**; tag `v1.6.1` belum ada.

- Sertifikat APK: `CN=Onsa`, SHA-256
  `00aec7e7de6c48173e907fd4cc7d4c5e2269a30bd9b69cf8e61b772a7df1637b`. Rilis berikutnya harus
  menunjukkan sidik jari yang sama.
- Catatan kecil: karena alias kunci (`onsa`) disimpan sebagai secret, GitHub menyamarkan setiap
  kata "onsa" di log Actions menjadi `***`. Nama berkas yang diunggah tidak terpengaruh.

**Tertunda**: pemilik proyek memasang di laptop dan HP (`docs/uji-hp.md` bagian A7), lalu
menerbitkan draf. Kriteria A7 "dari tag versi" terpenuhi saat draf diterbitkan.

## 2026-12-09 · v1.6.1 terbit; A7 selesai kecuali uji HP sungguhan

Pemilik proyek mencoba installer desktop v1.6.1 (normal) dan meminta rilisnya diterbitkan. Draf
diterbitkan (2026-12-09 07:05 UTC); tag `v1.6.1` dibuat GitHub di `d6eb315`. Tag itu memicu Release
build (run 48249109197), yang dihentikan sebelum sempat mengunggah: tanpa itu, lampiran yang sudah
dicoba pemilik proyek akan ditimpa hasil build baru dengan sha256 lain. Lampiran sesudah terbit
sama dengan isi draf (7 berkas, ukuran sama).

**A7 selesai**, kecuali uji di HP sungguhan (Android 10 dan 14, APK dari tag), yang masuk sesi uji
gabungan pemilik proyek (`docs/uji-hp.md`, bagian A7). Situs mengarah ke `releases/latest`, jadi
ikut ke v1.6.1, tapi belum menyebut Android.

## 2026-12-09 · A5: membaca folder Musik HP

Rinciannya di DECISIONS dengan tanggal yang sama.

- Plugin HP: izin `READ_MEDIA_AUDIO` / `READ_EXTERNAL_STORAGE` (maxSdk 32), command `music`,
  `askMusic`, `openAppSettings`. Shell: `phone_music`, `phone_music_ask`, `phone_music_settings`
  (hanya Android).
- Pengaturan → Library mendapat bagian "Musik di HP" (hanya di HP): izinkan, penjelasan bila
  ditolak, buka pengaturan aplikasi.
- `onsa-library`: `keep_writes_under` / `may_write`; tulis tag, ganti nama, pindah, dan lirik di
  samping lagu menolak berkas di luar folder data aplikasi di HP. Galat baru `read_only`.

**Uji emulator** (`onsa-api34`, APK debug x86_64), tanpa menyentuh dialog OS (izin diatur dengan
`pm grant/revoke` dan flag `user-fixed`):
- Awal: izin belum ada, library 0 lagu. Empat WAV di `/sdcard/Music/HP Album`.
- Ditolak: "Izinkan" mengembalikan `granted:false` tanpa dialog; teks penolakan dan tombol
  "Buka pengaturan aplikasi" tampil; tombol itu membuka halaman Onsa di Settings; Onsa tetap jalan.
- Diizinkan: tombol "Tambahkan" menambah folder, library 4 lagu.
- Lagu kelima disalin saat Onsa tertutup: sesudah dibuka, library 5 lagu; lagu terputar.
- `track_write` dan `lyrics_write_beside` pada lagu folder Musik: `read_only`.
- Izin dicabut: 5 baris tetap, folder 0 lagu; izin diberikan lagi: 5 lagu `ok`.
- `cover.png` di folder tidak terbaca (batas yang dicatat).
- `layout-check --phone`: 204 tampilan, 0 temuan.

Tertunda ke sesi uji HP sungguhan: dialog izin yang sebenarnya, Android 10, `.lrc` di samping lagu
(`docs/uji-hp.md`, bagian A5).


## 2026-12-09 · M11 (sebagian): bit-perfect dan mode eksklusif WASAPI

Rinciannya di DECISIONS dengan tanggal yang sama. Decoder Opus belum (sisa M11).

- `onsa-audio`: `OutputSettings.bit_perfect`, rantai DSP dilewati, pergantian rate di batas lagu
  (`RateSwitch`), keluaran eksklusif WASAPI (`output/wasapi.rs`), `OutputOpened` membawa `direct`,
  `bits`, `refused_rate`.
- `onsa-core`: `OutputPrefs.bit_perfect`; `SignalPath.bitPerfect` (tercapai atau alasannya).
- `onsa-cli`: `--bit-perfect`, dan pesan "not bit-perfect" bila perangkat menolak rate lagu.
- UI: pilihan Bit-perfect di Output (desktop), tahap Bit-perfect/Bukan bit-perfect di strip; tahap
  ReplayGain, EQ, dan limiter disembunyikan karena dilewati.

**Bukti**:
- Tes mesin offline: WAV 24-bit derau, dengan EQ, preamp, volume, dan ReplayGain menyala: semua
  sampel keluar sama persis; tanpa bit-perfect hampir semua berubah.
- Laptop, `onsa-cli` ke VB-Cable (eksklusif, 48 kHz, 24-bit): derau 16-bit dengan volume −6 dB, EQ,
  dan ReplayGain: 278.400 dari 278.400 sampel sama; mode biasa dengan DSP yang sama: 1 sampel.
- Speaker Realtek, antrean hening 44,1 / 96 / 44,1 / 192 / 96 kHz: satu buka ulang per pergantian,
  semuanya eksklusif 24-bit, sampai akhir antrean. 384 kHz ditolak: pesan jelas, keluaran biasa 48
  kHz dengan resample terlihat; lagu 44,1 berikutnya kembali eksklusif.
- Aplikasi (build uji): 96 kHz → strip "Bit-perfect"; 384 kHz → "Bukan bit-perfect" berwarna caution
  dengan alasannya. `layout-check`: 288 tampilan, tidak ada temuan baru (6 temuan Blue Window ·
  Window "Sync tertutup transport" sudah ada sebelumnya dan baru terlihat karena ada lagu dimuat).

Tertunda: uji dengan DAC Bunny di laptop (`docs/uji-hp.md`, bagian M11), decoder Opus, A6.

## 2026-12-10 · A6: DAC USB bit-perfect di Android

Rinciannya di DECISIONS dengan tanggal yang sama.

- `onsa-audio`: keluaran AAudio 32/24/float/16-bit (`output/aaudio.rs`), `set_router` untuk sisi
  platform, alasan `why_not_direct` di `OutputOpened`; `quantize` pindah ke `output/pcm.rs`.
- Plugin HP: command Kotlin `bitPerfect` dan `endBitPerfect` (`AudioMixerAttributes`, Android 14).
- Shell: `android/audio.rs` menyambungkan mesin ke plugin; sakelar dimatikan melepas mixer.
- `onsa-core`: alasan platform masuk ke `SignalPath.bitPerfect`; backend HP bernama "AAudio".
- UI: sakelar Bit-perfect juga di HP (dengan penjelasan khusus HP); Now Playing menyebut
  Bit-perfect/Bukan bit-perfect di baris format dan di Detail sinyal.

**Uji emulator** (`onsa-api34`, APK debug x86_64; tanpa DAC USB):
- Bit-perfect menyala, berkas 44,1 dan 96 kHz: AAudio terbuka **32-bit** di 48 kHz, resample
  terlihat (96 → 48 kHz), alasan "Tidak ada DAC USB: lewat mixer Android" di Detail sinyal dan
  di Pengaturan → Output.
- Sakelar dimatikan dari halaman Onsa: kembali ke keluaran cpal (float), tanpa tanda bit-perfect.
- `layout-check --phone` dengan bit-perfect menyala dan lagu dimuat: 204 tampilan, 0 temuan.

Tertunda ke sesi uji HP sungguhan dengan Bunny (`docs/uji-hp.md`, bagian A6): mixer bit-perfect
Android 14, 192 kHz ditolak, DAC dicabut dan dicolok, Android 13.

## 2026-12-10 · A5 diperluas: semua lagu di HP, tanpa duplikat

Rinciannya di DECISIONS dengan tanggal yang sama ("A5 diperluas").

- `onsa-library`: folder yang isinya diambil dari daftar (`Library::list_folder`), bukan dari
  penelusuran; migrasi V10 `hidden_copies`; fungsi SQL `onsa_stem`; salinan HP yang sama dengan
  lagu kiriman laptop disembunyikan dan tampil lagi saat salinan laptop ditarik.
- `onsa-core`: folder berdaftar tidak diawasi watcher.
- Plugin HP: perintah `musicFiles` (MediaStore, `IS_MUSIC`, semua volume, kosong tanpa izin).
- `src-tauri`: folder `/storage` memakai daftar MediaStore; folder `Music` versi lama dilepas;
  library dipindai ulang sesudah sinkron.
- Antarmuka: teks "Musik di HP" menyebut semua lagu di HP dan nama izin per versi Android.

**Pemeriksaan**: `cargo fmt` bersih; clippy workspace dan clippy Android bersih;
`cargo test --workspace` lulus (termasuk tes baru folder berdaftar + duplikat); tes patokan lulus
dengan pembaruan yang disengaja (skema versi 10, satu tipe IPC); `npm run check` 0/0; tes
antarmuka 57 lulus; `cargo deny check licenses` lulus. Pemeriksa tata letak HP di emulator: 204
tampilan, 0 temuan.

**Uji emulator Android 14** (`onsa-api34`):
- Izin diberikan (`pm grant`): 9 lagu, termasuk satu di `Download`; nada dering di `Ringtones`
  tidak ikut.
- Izin ditolak permanen (`pm revoke` + `user-fixed`): dialog tidak muncul lagi, Onsa tetap jalan,
  lagu HP berstatus hilang, pesan cara memberi izin tampil. Izin diberikan lagi: semua kembali `ok`.
- Duplikat (uji 5.9–5.11, laptop = build uji di mesin ini, HP menyambung manual ke
  `10.0.2.2:52741` seperti A4; lagu `301 Song 301.wav` disalin dari HP ke library laptop):
  sesudah sinkron, lagu itu tampil sekali sebagai salinan laptop dan berkas HP tetap ada;
  sinkron tanpa perubahan: 0 diunduh, tetap sekali; laptop menarik lagunya: salinan laptop
  terhapus, salinan HP tampil lagi (`ok`), berkas HP utuh.
- Duplikat bertag (susulan, berkas dibuat dengan ffmpeg): `phone pagi.mp3` di HP (10 dtk, "Uji
  Tag" / "Pagi Tag" / "Album A") dan `laptop pagi.flac` di laptop (11,2 dtk, tag sama dengan huruf
  besar-kecil berbeda): sesudah sinkron tampil sekali, salinan laptop; laptop menariknya: salinan
  HP tampil lagi, berkasnya utuh. Kasus negatif: `Senja Tag` di "Album B" (HP) dan "Album C"
  (laptop) tampil dua kali.
- Bug lama A4 yang ketemu saat uji: menyalakan server sinkron laptop yang sudah menyala membuat
  server itu tak terjangkau (port lama belum dilepas). Sekarang permintaan itu dibiarkan saja.

**Tertunda**:
- **Android 13 diuji di sesi HP** (`docs/uji-hp.md` 5.12 dan 6.12). Unduhan system image
  `system-images;android-33;google_apis;x86_64` dari dl.google.com terputus dua kali di koneksi
  ini; atas keputusan pemilik proyek (2026-12-10) unduhan dihentikan dan berkas setengah jadinya
  dihapus.
- Langkah HP sungguhan di `docs/uji-hp.md` (5.1–5.11).

## 2026-12-10 · M11: decoder Opus

Rinciannya di DECISIONS ("Decoder Opus (M11)" dan "Unduhan `bestaudio`...").

- `onsa-audio`: decoder Opus lewat libopus (`audiopus_sys`, statis, dibangun dengan CMake),
  didaftarkan di registri codec symphonia; pre-skip dan panjang OGG dikoreksi di sekitar
  symphonia 0.6. Mono dan stereo.
- `onsa-library`: `.opus` dikenali pemindai. Shell: unduhan meminta `bestaudio` bila ada ffmpeg;
  `.opus` ikut asosiasi berkas.
- Antarmuka: batasan "Opus ditolak" dihapus dari Bantuan dan pesan unduhan.
- CI: CMake, ffmpeg wajib untuk tes audio, log tes gapless terlihat, pemeriksaan libopus arm64,
  artifact 1 hari dan tanpa unggahan di PR.

**Pemeriksaan**: fmt, clippy workspace, clippy Android (x86_64 dan aarch64) bersih; tes workspace
lulus dengan `ONSA_REQUIRE_FFMPEG=1`; tanpa ffmpeg di PATH dan variabel itu diset, tes gapless
gagal dengan pesan yang jelas, tanpa variabel itu dilewati. Uji gapless Opus (OGG) di laptop:
panjang tepat, sinyal sejajar, sama persis dengan decoder acuan ffmpeg (selisih 0,00000).
libopus aarch64: 145 dari 145 objek AArch64. `npm run check` 0/0, tes antarmuka 57 lulus.

**Uji emulator Android 14**: dua bagian satu sinus 4 detik di-encode ke `.opus` dengan ffmpeg;
di library HP tampil dengan tag dan durasi 2016 + 1984 ms; diputar sebagai album: codec Opus
48 kHz stereo, pindah ke bagian 2 tanpa jeda, berhenti di 4 detik, tidak ada lagu gagal.
Pemeriksa tata letak HP: 204 tampilan, 0 temuan.

**Tertunda (sisa M11)**: penyempurnaan mode hemat daya, termasuk mengikuti keadaan baterai
sistem (dicatat di M5). WebM Opus belum gapless di ujungnya (≤ 20 ms; hanya unduhan tanpa
ffmpeg, yang kini tidak meminta WebM).

## 2026-12-10 · M11: mode hemat daya ikut penghemat baterai

Rinciannya di DECISIONS ("Mode hemat daya mengikuti penghemat baterai sistem").

- Mati / Nyala / Ikut sistem (default). Hemat daya tidak lagi mengubah resampler; suara dan
  bit-perfect tidak tersentuh.
- Penghemat dibaca di Windows, Linux (power-profiles-daemon), dan Android.

**Pemeriksaan**: fmt, clippy workspace, clippy Android aarch64 bersih; tes workspace lulus
(tes baru: hemat daya tidak mengubah resampler; mode dan setelan lama terbaca); baseline IPC
diperbarui (`powerMode`, `savingPower`). `npm run check` 0/0, tes antarmuka 57 lulus. Pembaca
D-Bus Linux dicek kompilasi dan clippy di crate terpisah; jalannya di Linux sungguhan belum diuji.

**Uji build uji Windows**: log `system battery saver now=Some(false)` (laptop tidak dalam
penghemat); setelan lama terbaca sebagai Ikut sistem; Nyala → `savingPower` dan dekorasi diam,
Mati dan Ikut sistem → tidak; resampler tetap Seimbang.

**Uji emulator Android 14**: penghemat baterai dinyalakan lewat adb (`cmd power set-mode 1`):
Onsa ikut hemat daya dalam ±14 detik; dimatikan: kembali normal dalam ±30 detik.

**Untuk pemilik proyek**: coba nyalakan Energy saver Windows (Pengaturan → Sistem → Daya &
baterai) dengan Onsa terbuka di "Ikut sistem"; dalam 30 detik catatan "Penghemat baterai sistem
sedang aktif" muncul di Pengaturan → Output.

**M11 selesai** bila hasil itu sesuai.

## 2026-12-11 · M11 selesai

Pemilik proyek menguji Energy saver Windows dengan Onsa di "Ikut sistem": catatan "Penghemat
baterai sistem sedang aktif" muncul. Dengan itu semua bagian M11 selesai: bit-perfect dan mode
eksklusif WASAPI (2026-12-09), decoder Opus dan unduhan `bestaudio` (2026-12-10), dan mode hemat
daya yang mengikuti penghemat baterai (2026-12-10).

Yang belum diuji, dibawa ke catatan rilis v1.7.0: pembaca hemat daya Linux di Linux sungguhan,
bit-perfect dengan DAC USB di laptop (`docs/uji-hp.md`, bagian M11), dan seluruh sisi Android di
HP sungguhan.

## 2026-12-11 · v1.7.0: draf rilis, belum diterbitkan

- Versi 1.7.0 di `Cargo.toml`, `Cargo.lock`, `tauri.conf.json`, `ui/package.json`,
  `ui/package-lock.json`, dan README; catatan rilis (bahasa Indonesia) di `docs/rilis/v1.7.0.md`.
  CI hijau (PR #6), main di `08f5f06`. Nomor minor karena isinya fitur baru, dan M11 adalah bagian
  pertama garis v1.7 (M18 video menyusul sebagai v1.7.x).
- Release build dijalankan manual di `08f5f06` (run 48684338903, ketiga job hijau), tanpa tag.
  Artefaknya diunduh dan sha256 Windows/APK dicocokkan dengan berkas sha256 dari build;
  `linux-sha256.txt` dihitung dari kedua paket.
  - `Onsa_1.7.0_x64-setup.exe` `9bb4464b384ca1174ee0d6b9ba11c2085ec7caac498eb4c02ad23ee996e6284e`
  - `Onsa_1.7.0_amd64.deb` `f4d8c68f8ae0580115042dbb3e703b9a83f95642553041625201dbe2b56f1e57`
  - `Onsa_1.7.0_amd64.AppImage` `7be7b7f2521901049d79f84f7c1cdd4f3dc56b92a300988c05819767c56b98fb`
  - `onsa-1.7.0-android-arm64.apk` `48bcde310c9cade143e2a83ba2f1beb1dbe548c514b987893a519b592068771b`
- GitHub Release `v1.7.0` dibuat sebagai **draf** dengan target `08f5f06` dan ketujuh berkas itu.
  Tag dibuat GitHub saat pemilik proyek menerbitkannya; Release build yang dipicu tag itu harus
  dihentikan sebelum mengunggah, seperti v1.6.1, supaya lampiran yang sudah dicoba tidak ditimpa.

## 2026-12-11 · v1.7.0 terbit; Release build dari tag tidak menimpa lagi

- Pemilik proyek menerbitkan `v1.7.0`. Release build yang dipicu tagnya (run 48727455439)
  dihentikan sebelum mengunggah; ketujuh lampiran tetap yang dicoba (sha256 sama, waktu unggah
  01:03–01:05 UTC tidak berubah).
- `release-build.yml` mendapat job `check` di depan: pada tag yang rilisnya sudah punya lampiran,
  ketiga job build dilewati. Tag tanpa rilis (atau rilis kosong) dan jalan manual dibangun seperti
  dulu. Kalau pengecekan gagal karena alasan lain selain "rilis tidak ada", run berhenti, tidak
  membangun.
- Diuji dengan menjalankan skrip langkah itu secara lokal (hanya membaca rilis): `v1.7.0` → tidak
  dibangun (7 berkas); tag tanpa rilis → dibangun; cabang `main` → dibangun; token salah → berhenti
  dengan galat. Run sungguhan dari tag baru terlihat di rilis berikutnya.

## 2026-12-12 · M18: video musik (belum dirilis)

Keputusan pemilik proyek dan hasil uji awal ada di DECISIONS (2026-12-12) dan SPEC M18.

- **Pustaka**: MV `.webm`/`.mkv`/`.mp4` jadi lagu dengan videonya sendiri (judul dan durasi
  Matroska dibaca); video pendamping `<nama>.video.webm|mp4` dan thumbnail `<nama>.thumb.jpg`
  di sebelah lagu, bukan lagu. Migrasi V11: `tracks.video`, `tracks.thumb_id`. Sampul persegi
  tetap terpisah dari thumbnail.
- **Unduhan**: pilihan "Audio" (bawaan) / "Audio + video" (VP9 ≤1080p, H.264 cadangan);
  thumbnail YouTube ikut disimpan. "Unduh video" per lagu, daftar, folder, atau seluruh pustaka
  memakai antrean unduhan; lagu tanpa URL sumber, yang sudah punya video, atau berkasnya hilang
  dilewati dengan alasan. MV lokal tanpa thumbnail diberi frame 30% durasi lewat ffmpeg.
- **Pemutaran**: video menggantikan sampul di Sedang diputar (semua susunan), bisu; suaranya
  tetap dari mesin Onsa (bit-perfect/eksklusif tidak berubah). Gambar mengikuti jam mesin:
  selisih kecil dikejar lewat kecepatan putar (maks ±10%), selisih >150 ms dengan lompat.
  Video yang gagal diputar → sampul.
- **Grid**: halaman Lagu punya "Daftar | Grid" (tersimpan; Galeri bawaan Grid), kotak 16:9,
  dua kolom di HP. Preview bisu dari 30% durasi, berulang 8 detik: kursor diam 600 ms di desktop,
  tekan lama 500 ms di HP; tidak saat menggulir, hemat daya, atau gerak dikurangi.
- **HP**: thumbnail ikut sinkron, video pendamping tidak; MV utuh ikut sebagai lagu. Lagu dari
  MediaStore HP hanya yang audio (A5), jadi video di HP datang lewat sinkron.

Diuji:
- `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings`,
  `cargo test --workspace`, `npm run check` (lihat commit terakhir M18).
- Tes baru: `onsa-library/tests/video.rs` (fixture ffmpeg di folder beraksara Jepang dan spasi:
  MV jadi lagu, pendamping terpasang dan lepas lewat watcher, URL sumber dari komentar,
  thumbnail masuk manifest sinkron dan video tidak), `byte_ranges…`, tes ytdlp.
- Desktop (build `test-harness`, WebView2): MV VP9 dan video pendamping diputar sinkron
  (selisih ≤0,1 dtk saat main, tepat saat jeda, sesudah seek 25 dtk ≤0,03 dtk); strip jalur sinyal
  tetap menunjukkan mesin Onsa; grid dan preview hover; "Unduh video" sungguhan (video
  YouTube publik 19 dtk) dan "Audio + video" sungguhan; layout-check 288 tampilan, 0 temuan.
- Emulator (API 34, x86_64): grid dua kolom, tekan lama memutar preview VP9 dan melepas
  menghentikannya tanpa memutar lagu; video di Sedang diputar sinkron dengan mesin
  (screencap adb, karena tangkapan CDP tidak merekam lapisan video).
- Linux: WebKitGTK di CI (video-check): VP9 jalan dengan paket bawaan, H.264 butuh
  `gstreamer1.0-libav` (README).

Tertunda: belum diuji di HP sungguhan.

## 2026-12-12 · M18 7C: sinkron video ke HP

- Sakelar "Sinkron video ke HP" di halaman Sinkron HP, bawaannya mati (DECISIONS 2026-12-12 7C).
  Nyala: perkiraan jumlah dan ukuran ditanyakan ke laptop dan ditampilkan sebelum dinyalakan;
  video pendamping ikut lewat jalur `.part` yang bisa dilanjutkan. Mati: kalau ada video dari
  laptop di HP, ditanya simpan atau hapus.
- Tes: `onsa-library/tests/video.rs` memeriksa daftar video di manifest dan rencana HP
  (mati → tidak diambil, yang ada tetap; nyala → diambil; dihapus di laptop → dihapus di HP).
- CI untuk push M18 (`1481447`): CI dan Video check hijau.
- Emulator (API 34) dipasangkan dengan laptop uji (build `test-harness`): sinkron sakelar mati
  membawa thumbnail tanpa video; perkiraan "3 video, sekitar 2,8 MB" sama dengan ukuran di laptop;
  sinkron sakelar nyala membawa ketiga video dengan md5 sama persis, termasuk satu yang
  dilanjutkan dari `.part` separuh yang ditaruh lebih dulu, dan lagunya langsung punya video;
  mati + "Hapus video" menghapus berkasnya dan lagu kembali ke thumbnail; mati + "Simpan di HP"
  menyimpannya, dan sinkron berikutnya tidak mengambil ulang atau menghapus.

## 2026-12-12 · v1.8.0: draf rilis, belum diterbitkan

- Versi 1.8.0 (M18 + 7C) di `Cargo.toml`, `Cargo.lock`, `tauri.conf.json`, `ui/package.json`,
  `ui/package-lock.json`, dan README; catatan rilis di `docs/rilis/v1.8.0.md` (termasuk Linux H.264
  butuh `gstreamer1.0-libav` dan APK belum diuji di HP sungguhan).
- Release build manual di `902cd70` (run 48929338889, ketiga job hijau), tanpa tag. sha256 Windows
  dan APK dicocokkan dengan berkas sha256 dari build; `linux-sha256.txt` dihitung dari kedua paket.
  - `Onsa_1.8.0_x64-setup.exe` `f2c5b2b71d60fc24a552b2c92aea2e2d28502743be7fe776bf815567ca7c502e`
  - `Onsa_1.8.0_amd64.deb` `e3c0e4c08b8b3739f2c32d490930f59deb2f345f8d9f2131ef263a79ad9e885c`
  - `Onsa_1.8.0_amd64.AppImage` `8d6c9f7da39d3a61148a285e70eb0cdc08e1633826e1524c29094681c8481df5`
  - `onsa-1.8.0-android-arm64.apk` `9eccf7a92b084c106263dc067b7c6b7f6d871ae2cc5fcc1bac93ccce4009b165`
- GitHub Release `v1.8.0` dibuat sebagai **draf** dengan target `902cd70` dan ketujuh berkas itu.
  Tag dibuat GitHub saat pemilik proyek menerbitkannya; job `check` di Release build melewati
  build ulang karena rilisnya sudah punya lampiran.

## 2026-12-13 · Bagian 1 sesudah v1.8.0: skip, pairing QR, video dari HP

- **1a Skip** (`dce1f07`): lagu yang ditinggalkan dengan Berikutnya, memilih lagu lain, atau
  lompat di antrean sebelum terhitung diputar dicatat sebagai skip (`Listen::skipped_for`,
  `Host::track_skipped` → `record_skip`); Stop, Sebelumnya, antrean habis, dan timer tidak.
  Angkanya tampil di Statistik editor lagu dan sudah ikut sinkron sebagai selisih.
  Tes: `listening::moving_on_by_hand_before_it_counts_is_a_skip`.
- **1b Pairing QR** (`8c4325e`): laptop menggambar QR (crate `qrcode`, lolos `cargo deny`), HP
  memindai dengan aktivitas CameraX + ZXing. Kunci = HMAC(rahasia QR, id HP) di kedua sisi; HP
  dan laptop saling membuktikan tahu rahasianya (DECISIONS 2026-12-12 "Pairing QR").
  - Tes: `onsa-core/tests/sync.rs::a_phone_pairs_by_qr_code_without_the_key_crossing_the_network`
    (QR palsu ditolak tanpa mendaftarkan perangkat; QR asli memasangkan dan sinkron berjalan
    dengan kunci turunan), `sign` dan `QrPairing` punya tes sendiri.
  - Emulator (API 34, kamera virtual `virtualscene`, poster QR dipasang lewat konsol emulator
    dan kamera diarahkan lewat gRPC emulator): pemindai terbuka, QR terbaca, HP terpasang ke
    laptop uji, laptop menampilkan HP dan kodenya hangus, lalu sinkron berjalan dengan kunci
    dari QR. Batal di kamera tidak mengubah apa pun; QR yang kodenya sudah kedaluwarsa ditolak.
  - Laptop uji (build `test-harness`): QR tampil gelap di atas terang di tema gelap.
  - Kamera HP sungguhan dan dialog izin kamera: `docs/uji-hp.md` bagian 1b.
- **1c Video dari HP**: `d1d20dd`. MediaStore video di `Music/`, `Download/`, dan folder
  tambahan; frame 30% lewat `MediaMetadataRetriever` ke `covers/frames/`; melepas folder
  mengeluarkan videonya dari library (DECISIONS 2026-12-12 "Video musik dari HP").
  - Tes: `onsa-library/tests/video.rs::a_phone_music_video_gets_its_frame_from_the_cache`
    (MP4 di folder yang hanya dibaca jadi lagu, frame dari cache jadi thumbnail dan bertahan
    sesudah pindai ulang, tidak ada berkas ditulis di samping video, folder dilepas → keluar).
  - Emulator (API 34), lima MP4 uji (Music/, Download/ ×2, Movies/Clips/, DCIM/Camera/):
    - HP yang izin lagunya dari versi lama: tombol izin memunculkan dialog Android "photos and
      videos"; sesudah "Allow all", `videos` = true.
    - Library memuat MV di Music/ dan Download/; Movies/Clips/ dan DCIM/Camera/ hanya ditawarkan
      di "Tambah folder video…". Tambah Movies/Clips/ → videonya masuk; Lepas → keluar dari
      library, berkasnya tetap; lagu laptop lain yang berstatus hilang tidak tersentuh.
    - Salinan HP "Me at the zoo" dengan durasi yang sama disembunyikan, yang tampil kiriman laptop.
    - Thumbnail frame dibuat untuk tiap video HP; tidak ada berkas ditulis di folder HP.
    - MV dari Music/ diputar di Now Playing dengan gambar (640×360) dan suara lewat mesin Onsa.

## 2026-12-13 · v1.9.0: draf rilis, belum diterbitkan

- Versi 1.9.0 (Bagian 1: skip, pairing QR, video dari HP) di `Cargo.toml`, `Cargo.lock`,
  `tauri.conf.json`, `ui/package.json`, `ui/package-lock.json`, dan README; catatan rilis di
  `docs/rilis/v1.9.0.md`.
- CI untuk `af08ca4` hijau. Release build manual di `af08ca4` (run 49052173821, ketiga job hijau),
  tanpa tag. sha256 Windows dan APK cocok dengan berkas sha256 dari build; `linux-sha256.txt`
  dihitung dari kedua paket.
  - `Onsa_1.9.0_x64-setup.exe` `f574fc07ccbd103e4625156f556c88d556e93938d04266907cba02286e0a8994`
  - `Onsa_1.9.0_amd64.deb` `bd7b63cd7b2231c626df324f11f1140a414356d79a43f1e66d185888fad6e99b`
  - `Onsa_1.9.0_amd64.AppImage` `f017e21bd3befbadbc422eb601b8b3861a210657b0a6d9b50b7b20f52d8600ef`
  - `onsa-1.9.0-android-arm64.apk` `74e5eee0e3f2dfc6259f6d02bb7bc84491857825149d5e2b0281bc53eea06d2e`
- GitHub Release `v1.9.0` dibuat sebagai **draf** dengan target `af08ca4` dan ketujuh berkas itu.
  Belum ada tag; M19 menunggu pemilik proyek bilang lanjut.

## 2026-12-13 · M19 bagian 1: ciri suara diukur dan disimpan

- Sebelum mulai: emulator dimatikan dan kamera belakang AVD `onsa-api34` dikembalikan ke `emulated`.
  Cara uji QR dengan kamera virtual dicatat di `docs/uji-hp.md` (bagian 1b).
- `onsa-audio::features`: tempo, kekerasan, terang-gelap, dinamika dari tiga potongan. Tes dengan
  sinyal buatan: klik 90/120/140 BPM terbaca ±3 BPM; nada datar tanpa tempo; derau lebih terang dari
  nada rendah; beda level 24 dB terbaca; dinamika naik pada lagu pelan-lalu-keras; berkas WAV dengan
  nama Jepang dibaca per potongan dan bisa dihentikan.
- Migrasi 12: tabel `features`, `skips` (skip bertanggal), kolom `plays.origin`.
- Pekerja latar `src-tauri/src/features.rs` (desktop dan HP), perintah `features_progress`, dan
  baris "Ciri suara: X dari Y lagu sudah diukur" di Pengaturan → Library.
- Ukuran ikut sinkron ke HP; HP tidak mengukur ulang kiriman laptop (tes `onsa-core/tests/sync.rs`).
- Uji desktop (build uji, profil baru, enam lagu buatan di folder `音楽 テスト`): keenamnya terukur
  dalam ±20 detik. Tempo 89,9 / 128,6 / 139,7 / 99,9 BPM untuk lagu 90 / 128 / 140 / 100 BPM;
  dengung tanpa ketukan dan lagu sunyi tanpa tempo; lagu sunyi dicatat tak terbaca; dinamika lagu
  pelan-lalu-keras 27,4 dB, yang lain 3–9 dB; terang 7570 Hz untuk lagu berderau, 151 Hz untuk
  dengung rendah.

## 2026-12-13 · M19 bagian 2: Untukmu, "Lanjutkan dari lagu ini", koreksi, dan nama mood

- `onsa_core::taste`: rak Untukmu, peta mood, "Lanjutkan dari lagu ini", daftar yang disembunyikan.
  Lima tes: library baru tetap dapat saran; jam biasa dan favorit lama ditemukan; mood bernama
  netral sampai diberi nama, dan "bukan mood ini" menurunkan lagu yang mirip; lagu dan artis yang
  disembunyikan tidak pernah disarankan; "Lanjutkan" mengikuti kebiasaan, lalu artis, lalu suara.
- Migrasi 13 (`taste_marks`), perintah `taste_for_you`, `taste_continue`, `taste_mark`.
- Antarmuka: menu samping **Untukmu** (paling atas), `ForYouView`, `ContinueView`, item menu lagu
  "Lanjutkan dari lagu ini", dan label nama di `NamePrompt`.
- Uji desktop (build uji, profil enam lagu buatan dengan riwayat dengar buatan): rak "Jam segini
  biasanya", "Favorit yang lama tak didengar" (04: diputar 5 kali, 75 hari lalu), "Baru dan belum
  diputar", dan "Bersemangat · terang" tampil dengan alasannya. "Lanjutkan dari lagu ini" pada 05
  memutar 05 lalu lima saran, dengan alasan. Mood diberi nama "Pagi", lalu diganti "Pagi cerah"
  lewat dialog; "Bukan mood ini" dan "Jangan sarankan lagu ini" masuk daftar Yang disembunyikan dan
  lagunya hilang dari rak.

## 2026-12-13 · M19 bagian 3: riwayat dan koreksi ikut sinkron dua arah

- `SyncHistory` dan `SyncMark` di daftar sinkron laptop dan kiriman statistik HP; penggabungan di
  `onsa-library/src/taste.rs`.
- Tes `onsa-core/tests/sync.rs`: putar dan skip HP sampai di laptop sekali saja walau sinkron dua
  kali; putar baru di laptop sampai di HP dengan id HP; "jangan sarankan" di laptop dan "bukan mood
  ini" di HP sampai di sisi lain dengan id yang benar; nama mood yang diganti belakangan di HP
  menang di kedua sisi.

## 2026-12-13 · M19: uji emulator (AVD onsa-api34, APK debug x86_64)

- Lagu khusus HP (`hp-saja-110.wav`) dan 23 lagu lain: daya dicabut (`adb emu power ac off`) →
  0 terukur; daya dicolok → 16 terukur dalam semenit, termasuk lagu khusus HP.
- Dipasangkan dengan build uji laptop (profil enam lagu buatan) lalu sinkron: enam lagu datang
  sudah terukur (tidak diukur ulang di HP); di HP muncul rak "Jam segini biasanya" dan "Favorit
  yang lama tak didengar" dari riwayat laptop, mood bernama "Pagi cerah", dan dua koreksi laptop
  di daftar Yang disembunyikan dengan lagu yang benar.
- Arah sebaliknya: "Batalkan" di HP (lagu id 35) sampai di laptop sebagai lagu 6, nonaktif.
- Halaman Untukmu di layar HP tampil rapi (tangkapan layar diperiksa). Emulator dimatikan
  sesudahnya.

## 2026-12-13 · Draf rilis v1.10.0 (M19)

- Versi 1.10.0 (commit `2a23d0b`), build rilis CI 49058489889 lulus di Windows, Linux, dan Android.
- sha256 Windows dan Android cocok dengan berkas yang diunduh; `linux-sha256.txt` dihitung dari
  `.deb` dan `.AppImage`.
- Draf "Onsa v1.10.0" dengan 7 berkas, catatan dari `docs/rilis/v1.10.0.md`. Belum ada tag
  `v1.10.0` di remote (diperiksa `git ls-remote`); belum diterbitkan.

## 2026-12-13 · Pengembangan v1 utuh selesai (v1.10.0): menunggu uji HP

- Status dan daftar "Nanti" ada di awal `docs/SPEC.md`. Lisensi: ditahan, keputusan pemilik.
- Pembersihan: branch `wip/2026-11-29` (hanya berisi `.claude/launch.json`) dihapus lokal dan di
  GitHub; branch `porto-manifes` dibiarkan karena dibaca portofolio. Penanda `dead_code` usang
  di `MUSICBRAINZ` dihapus.

## 2026-12-13 · Pembersihan pasca-pengembangan (lanjutan)

- Alat uji yang masih berguna untuk sesi HP dipindah ke `tools/` (pembuat lagu uji, klien port
  debugging, poster QR, pemutar kamera virtual emulator lewat gRPC), dengan `tools/README.md`.
  Folder sementara di luar repo (unduhan rilis 1.8.0/1.9.0/1.10.0, profil dan skrip uji M18/M19,
  gambar QR) dihapus atas persetujuan pemilik proyek.
- Tujuh ekspor frontend yang tidak dipakai dihapus. `docs/UJI-M4.md`, `UJI-M5.md`, dan `UJI-M6.md`
  pindah ke `docs/arsip/`.
- README ditulis ulang (deskripsi, fitur utama, pemasangan Windows/Linux/APK, catatan GStreamer);
  `docs/uji-hp.md` menjadi satu urutan: pasang, sinkron & QR, latar & layar kunci, DAC Bunny,
  video, Untukmu.
- **Audit dependensi** (`cargo deny check`, `npm audit`; `cargo audit` tidak terpasang, dan
  `cargo deny` membaca basis data RustSec yang sama):
  - Diperbarui dalam versi yang kompatibel: `rustls` 0.23.49, `rustls-webpki` 0.103.17,
    `serde_json` 1.0.157, `url` 2.5.9, `cookie` 0.18.4; di UI `@sveltejs/kit` 2.70.4, `vite` 8.4.2,
    `devalue` 5.9.4, `source-map-js` 1.3.0, `@sveltejs/adapter-static` 3.0.11 (`npm audit fix`
    tanpa `--force`).
  - **Menunggu keputusan pemilik** (butuh versi mayor):
    - `zip` 7 → 9 (sembilan advisori). Semuanya tentang `extract()`, `ZipStreamReader`, AES, atau
      decoder lama; Onsa tidak memakai satu pun (membongkar sendiri per entri, menolak symlink,
      memeriksa path, hanya fitur `deflate`), dan arsipnya hanya dari rilis resmi dengan checksum.
    - `rusqlite` 0.40 → versi yang membawa `libsqlite3-sys` ≥ 0.39 (CVE SQLite, RUSTSEC-2026-0459).
    - `@sveltejs/kit` 2 → 3 (form action, fungsi remote, header cache prerender, `cookie` < 0.7).
      Onsa memakai adapter statis tanpa server, jadi jalur itu tidak ada di aplikasi.
  - Tidak dirawat lagi, tanpa pengganti langsung (dicatat saja): `audiopus_sys`, `chrono` (lewat
    `trash`), `derivative` dan `zbus_names`/`zvariant` (lewat `souvlaki` → `zbus` 3), `paste`
    (lewat `lofty`), `proc-macro-error` (lewat GTK 0.18 milik Tauri).
  - `cargo deny check licenses`, `bans`, `sources`: lolos.

## 2026-12-13 · rusqlite 0.41 (SQLite yang ditambal) dan draf v1.10.1

- `rusqlite` 0.40 → 0.41.1 (`libsqlite3-sys` 0.39.1), langkah terkecil yang menutup
  RUSTSEC-2026-0459. Tidak ada perubahan kode; clippy bersih.
- **Uji migrasi dengan salinan library laptop pemilik** (database + WAL, disalin; aslinya tidak
  disentuh; skema 10, 477 lagu): dibuka build v1.10.0 → skema 13 (478 lagu, 71 album), lalu
  dibuka build baru → `integrity_check` ok, angka sama, Untukmu dan pengukuran jalan. Salinan
  skema 10 yang dibuka langsung build baru: migrasi 11, 12, 13 tercatat di log, `integrity_check` ok.
- Uji emulator (APK debug x86_64, data HP lama di skema 13): dipasangkan dengan build uji laptop
  berisi enam lagu buatan; 6 lagu terkirim, nama mood laptop sampai di HP, nama mood yang diganti
  di HP sampai di laptop. Emulator dimatikan sesudahnya.
- Temuan di luar perubahan ini (sudah ada di v1.10.0, dicatat di "Nanti"): `.webm` berisi audio
  saja dianggap video, jadi thumbnail-nya gagal dengan satu peringatan di log.
- `zip` 9 dan SvelteKit 3 dibiarkan atas keputusan pemilik; alasannya di "Nanti".

## 2026-12-13 · Draf rilis v1.10.1

- Versi 1.10.1 (commit `2b8cef8`), build rilis CI 49081105032 lulus di Windows, Linux, dan Android.
- sha256 Windows dan Android cocok; `linux-sha256.txt` dihitung dari `.deb` dan `.AppImage`.
- Draf "Onsa v1.10.1" dengan 7 berkas, catatan dari `docs/rilis/v1.10.1.md`. Belum ada tag
  `v1.10.1` di remote; belum diterbitkan.

## 2026-12-14 · v1.11.0: unduhan, artis kolaborasi, dan repeat

Keputusan pemilik proyek atas laporan pra-rilis (tahap 1); rinciannya di DECISIONS 2026-12-14.

- **Repeat satu lagu**: tanpa crossfade ke dirinya sendiri (tes mesin offline baru, gagal sebelum
  perbaikan); video musik tetap berjalan di putaran berikutnya. Diuji di build uji desktop dan di
  emulator (posisi video mengikuti audio tanpa jeda di tiap putaran).
- **Artis kolaborasi**: halaman Artis memecah kredit (`A, B`, `A & B`, `A feat. B`, ...), dengan
  daftar nama yang tetap utuh di Pengaturan → Library. Tag tidak diubah. Diuji di build uji.
- **Folder unduhan**: artis utama + ejaan folder yang ada. **Rapikan → Folder artis**: pratinjau
  per folder, pendamping ikut pindah, bisa dibatalkan, folder kosong ke Recycle Bin. Diuji di
  build uji dengan folder unduhan buatan (termasuk `Tyler, the Creator` yang tetap utuh).
- **Pendamping ikut pindah** pada setiap pindah, ganti nama, dan pembatalannya (sebelumnya
  tertinggal).
- **Subtitle → `.lrc`**: unduhan sungguhan satu MV di build uji menghasilkan `.lrc` Jepang 58 baris
  yang tampil bertiming di Sedang diputar; berkas uji dihapus sesudahnya.
- M20 (kualitas video, Mix YouTube) ditulis di SPEC, belum dikerjakan.
- Pemeriksaan penuh lulus: `cargo fmt --check`, clippy, `cargo test --workspace`, `npm run check`.
- Belum: uji di HP sungguhan; hasil pencarian artis masih per kredit utuh (dicatat di "Nanti").

## 2026-12-14 · Draf rilis v1.11.0

- Draf v1.10.0 dan v1.10.1 dihapus atas keputusan pemilik; isinya masuk v1.11.0.
- Versi 1.11.0 (commit `060f443`), build rilis CI 49194028800 lulus di Windows, Linux, dan Android.
- sha256 Windows dan Android cocok; `linux-sha256.txt` dihitung dari `.deb` dan `.AppImage`.
- Draf "Onsa v1.11.0" dengan 7 berkas, catatan dari `docs/rilis/v1.11.0.md`. Belum ada tag
  `v1.11.0` di remote; belum diterbitkan.

## 2026-12-14 · M20 langkah pertama: pengukuran dan cek AV1

- Ukuran (daftar format YouTube; satu berkas AV1 1440p diunduh ke folder sementara dan cocok persis,
  145,37 MiB, lalu dihapus): アイドル 3:46 — VP9 1080p 30 MB, 1440p 216 MB, 4K 443 MB; AV1 1440p
  207 MB, 4K 461 MB. KICK BACK 3:47 — VP9 1080p 33 MB, 1440p 193 MB, 4K 448 MB; AV1 1440p 145 MB,
  4K 320 MB.
- WebView2: AV1 dan VP9 1440p diputar di build uji (2560×1440, sinkron, 1 frame jatuh dari 161).
- WebKitGTK (CI, branch sementara yang sudah dihapus): AV1 gagal dengan plugins-good + libav,
  jalan setelah `gstreamer1.0-plugins-bad`.

## 2026-12-14 · M20: kualitas video dan Mix YouTube (v1.12.0)

- **Kualitas video** (keputusan 1–4): VP9 sampai 1080p/1440p/2160p, turun ke yang tertinggi yang ada
  dengan catatan "dapat …p" di antrean; pilihan ada di halaman Unduhan dan menu "Unduh video",
  disimpan di pengaturan unduhan. Ukuran pasti dari daftar format untuk satu URL, perkiraan per
  menit untuk playlist.
- **Sinkron** (keputusan 5): pembaca kecil header WebM/MP4 (`video_height.rs`, tanpa dependensi
  baru) menahan video di atas 1080p di laptop. Dicoba dengan berkas ffmpeg sungguhan 1440p WebM,
  1080p MP4 dengan `moov` di akhir, 2160p MKV.
- **`notABot`** (keputusan 11): kode pesan sendiri, didahulukan dari "perlu masuk".
- **Mix** (keputusan 6–12): `desktop/mix.rs`; sakelar bawaannya mati, tab Usulan, "Cari Mix dari
  lagu ini", penyaring, daftar Abaikan, jeda 1 jam, jeda 2 detik antarsumber.
- **Uji sendiri** (build `test-harness`, profil sementara, lagu sinus bertag sumber YouTube):
  Mix sungguhan 24 dari 25 entri (lagu sumber dibuang) dalam 2,8 detik; Abaikan dan berkas
  `[id]` di library masing-masing menghilangkan usulannya; yang masuk antrean juga hilang. Satu
  usulan diunduh dengan pilihan 4K ke folder sementara: videonya hanya ada sampai 720p, antrean
  menulis "dapat 720p", dan ukuran berkasnya (15.395.476 byte) sama persis dengan yang ditampilkan
  sebelum unduh. Semua berkas uji dihapus.
- Pemeriksaan penuh lulus: `cargo fmt --check`, clippy workspace, `cargo test --workspace`,
  `npm run check`.
- Belum: pesan "bukan bot" yang sungguhan tidak bisa dipancing; pemetaannya diuji dengan kalimat
  yt-dlp yang direkam. Linux lewat CI.

## 2026-12-14 · Draf rilis v1.12.0

- CI `main` merah sejak v1.11.0: clippy CI yang lebih baru (Rust 1.100) menolak array satu
  `RangeInclusive` di `sung_in`, sehingga tes tidak pernah jalan. Diperbaiki (`17ff361`). Sesudah
  itu tes folder artis gagal di runner Windows yang tidak punya Recycle Bin. Tes kini menerima
  folder kosong yang tetap ada di sana, seperti tes hapus di `tests/library.rs` (`8735628`).
  CI hijau.
- Build rilis CI 49296218208 (commit `8735628`) lulus. sha256 Windows dan Android cocok, dan
  `linux-sha256.txt` dihitung dari `.deb` dan `.AppImage`.
- Draf "Onsa v1.12.0" dibuat dengan 7 berkas dan catatan dari `docs/rilis/v1.12.0.md`. Belum ada
  tag `v1.12.0` di remote, dan draf belum diterbitkan.

## 2026-12-14 · Isi unduhan (masuk v1.12.0)

- Sakelar deskripsi, thumbnail, sampul tertanam, dan lirik subtitle. Diingat di pengaturan unduhan
  dan dibaca saat unduhan mulai berjalan. MP3 dipatok ke V0.
- Cara mengosongkan deskripsi (`--parse-metadata` untuk `meta_description` dan `meta_synopsis`)
  dicoba dulu dengan yt-dlp sungguhan. Alamat sumber tetap ada di `comment` dan `purl`.
- Uji di build uji, satu unduhan MP3 dengan semua sakelar mati ke library sementara: lagu
  terbaca normal (judul, artis, durasi, status ok). Hanya berkas MP3 itu yang ada (tanpa
  thumbnail dan `.lrc`), tanpa sampul dan deskripsi di dalamnya, rata-rata 265 kbps (V0).
  "Unduh video" masih membaca alamat sumbernya. Berkas uji dihapus.
- Draf v1.12.0 diperbarui dari build rilis CI 49303997692 (commit `b85475c`, CI hijau). sha256
  Windows dan Android cocok, `linux-sha256.txt` dihitung ulang, dan ketujuh berkas diganti. Masih
  tanpa tag dan belum diterbitkan.

## v1.13.0 · Video layar penuh dan progres unduhan (2026-12-15)

- Video layar penuh: tombol, klik dua kali, F, Esc; kontrol muncul saat mouse bergerak dan hilang
  sesudah 3 detik; baris lirik bisa dimatikan. Di HP: landscape lewat plugin (`fullscreen`).
- Progres unduhan: tahap, persen, ukuran, kecepatan, sisa waktu, ringkasan, persen di menu
  samping, dan bilah di taskbar.
- Bug lama diperbaiki: progres yt-dlp tidak pernah terbaca (awalan `download:` dan `--progress`).
- Uji di build uji dengan profil dan library sementara (lagu sinus 40 detik dan video uji
  `.video.webm`, suara dimatikan):
  - F dan klik dua kali masuk layar penuh, kontrol hilang sesudah 4 detik diam, Esc dan tombol
    keluar mengembalikan. Waktu di gambar video cocok dengan posisi suara (5,6 dtk vs 0:05).
  - Jalur cadangan sempat ditembus elemen lain; dipindah ke popover dan diuji ulang bersih.
  - Satu unduhan Audio + video (MP3) ke folder sementara: Audio 8% → Proses → Video 79% →
    selesai, dengan ukuran, kecepatan, ringkasan, dan persen di menu samping. Berkas uji dihapus.
- Belum diuji: layar penuh di HP sungguhan dan bilah taskbar Windows (di luar halaman Onsa).
- Pemeriksaan penuh lulus: fmt, clippy, test workspace, `npm run check`.
- Draf v1.13.0 dibuat dari build rilis CI 49433574317 (commit `4287f97`, CI 49432521037 hijau).
  sha256 Windows dan Android cocok, `linux-sha256.txt` dihitung lokal. Tanpa tag.

## v1.13.1 · Lagu hilang (2026-12-15)

Rinciannya di DECISIONS 2026-12-15 · v1.13.1.

- Terbit 2026-12-15 dari build rilis CI 49551416410 (commit `fe25ce6`, CI 49551382280 hijau);
  tag `v1.13.1` di `b69e31b` (hanya catatan rilis yang berbeda). sha256 Windows dan Android
  cocok, `linux-sha256.txt` dihitung lokal, dan installer serta APK yang diunduh ulang dari
  halaman rilis cocok dengan sha256-nya. Build yang dipicu tag melewati semua job, jadi berkas
  yang dicoba tidak tertimpa. Catatan rilisnya hanya berisi v1.13.1: v1.13.0 ternyata sudah
  terbit sebelumnya (2026-12-15 01:16 UTC), jadi catatan itu cukup merujuknya (keputusan pemilik).

- Salinan penulisan tag (`.onsa-…`) tidak pernah masuk library lagi; inilah sumber kembaran
  "hilang" berartis lama.
- `claim_moved` tidak lagi mengklaim path yang sudah punya baris (sebelumnya batch pemantau gagal
  dengan `UNIQUE constraint failed`). `file_renamed` tidak lagi menghapus baris lagu saat path
  asal tidak dikenal (sebelumnya riwayat lagu hilang di Linux setiap kali tag ditulis).
- Pengaturan > Library: "N lagu hilang" dengan tombol "Bersihkan yang hilang…". Daftarnya
  menampilkan path lengkap dan menyebut riwayat, rating, dan posisi playlist ikut terhapus. Lagu
  yang drive atau foldernya tidak terbaca ditampilkan terpisah dan tidak ditawarkan.
- Klik kanan lagu hilang: "Hapus dari library…" (menggantikan "Hapus berkas", yang memang
  tidak bisa jalan untuk berkas yang tidak ada).
- Peringatan "Berhenti memakai" menyebut semua yang ikut hilang.
- Tanda selera per lagu ikut terhapus di semua jalur (trigger, migrasi v14), dan tanda lama yang
  lagunya sudah tidak ada dibersihkan saat migrasi. Database dicadangkan sebelum migrasi.
- Sinkron HP mencocokkan lewat path, jadi id yang dipakai ulang tidak lagi membuat riwayat dan
  tanda selera dari HP tercatat di lagu lain.
- Tes yang gagal dulu lalu lolos: salinan `.onsa-` (scan dan pemantau), `claim_moved` ke path
  yang sudah punya baris, rename salinan menimpa lagu, sinkron HP dengan id lama. Tes baru lain:
  file dihapus, folder album dihapus, file dipindah, drive dicabut (tidak bisa dibersihkan walau
  per id, kembali utuh saat dicolokkan), tanda selera saat berhenti memakai folder, cadangan
  sebelum migrasi, pembersihan tanda lama oleh migrasi. Tes "folder tidak terjangkau" yang lama
  disesuaikan: lagunya tidak lagi bisa dibersihkan selama foldernya tidak ada.
- Penulisan tag di bawah pemantau sungguhan (Windows): batchnya `Removed` + `Changed` di path
  yang sama, riwayat selamat, tanpa kembaran.
- Dicoba di build uji (`--features test-harness`, `ONSA_DATA_DIR` ke profil uji; log mencatat
  folder data uji, dan hash database asli sama sebelum dan sesudah): banner muncul setelah
  Rescan; daftar menampilkan path lengkap beraksara Jepang; Batal tidak menghapus apa pun;
  Bersihkan hanya mengeluarkan lagu yang berkasnya hilang; folder "drive" yang dicabut tampil
  terpisah, tidak ikut keluar, dan setelah kembali putarannya (4) dan posisinya di dua playlist
  utuh; klik kanan "Hapus dari library…" hanya mengeluarkan lagu itu; peringatan Berhenti memakai
  tampil lalu Batal. Cadangan `library-v13.backup.db` lolos `integrity_check`, berversi 13, dan
  ke-29 tabelnya sama dengan database asal termasuk isi WAL (playlist dan putaran yang hanya ada
  di WAL ikut). Hasil uji ini memperbaiki dua hal: path panjang di dialog Berhenti memakai kini
  dibungkus (dulu menggulir ke samping), dan hitungan bahasa Inggris tidak lagi "1 songs".

### Lirik kembar dan kotak lirik (v1.13.1)

Rinciannya di DECISIONS 2026-12-15 · v1.13.1: baris lirik kembar.

- Baris berurutan yang teksnya sama persis digabung bila jaraknya lebih pendek dari waktu minimum
  untuk menyanyikan baris itu (100 ms per suku kata atau mora). Waktunya ikut baris pertama.
  Dilakukan saat lirik dibaca untuk ditampilkan, jadi berkas `.lrc` lama ikut beres tanpa diubah,
  dan saat subtitle YouTube diubah jadi lirik untuk unduhan baru.
- Kotak lirik di Sedang diputar minimal setinggi 5 baris di keenam susunan, dengan baris aktif
  di tengah (termasuk baris pertama dan terakhir). Di jendela kecil halamannya digulir.
- Tes: baris karaoke kembar (LRC dan subtitle berselang-seling), reff yang memang diulang
  (4,5 detik, juga "You have left" 0,59 detik dan "Blast away" 0,72 detik), lirik biasa yang
  tidak berubah, dan hitungan suku kata. Aturan ini dijalankan atas 101 berkas `.lrc` di mesin
  ini: tidak ada baris yang tergabung.
- Dicoba di build uji dengan lagu uji berlirik karaoke kembar: 15 baris berkas jadi 10 baris
  tampil; kotaknya 246 px, 5 baris penuh, baris aktif tepat di tengah, di keenam tema (susunan
  instrument, dive, memo, meadow, pocket) pada 1180×760 dan 820×600 (ukuran jendela terkecil).
- Belum: berkas "ALiCE&u" milik pengguna tidak ada di mesin ini, jadi pola 0,3–0,6 detik dan
  asal subtitle karaokenya belum dilihat langsung. Sorot per kata masuk daftar Nanti.

### Lirik karaoke YouTube dengan U+200B (v1.13.1, lanjutan)

Penyebab pastinya dari tiga berkas `.lrc` asli yang dikirim pemilik (tidak di-commit). Rinciannya
di DECISIONS 2026-12-15 · v1.13.1: lirik karaoke YouTube dengan U+200B.

- Baris dibandingkan tanpa karakter tak terlihat (U+200B, U+200C, U+200D, U+2060, U+FEFF) dan
  dengan spasi dirapikan. Yang tampil kehilangan U+200B, U+2060, dan U+FEFF.
- Berkas yang sebagian besar barisnya dibungkus U+200B dianggap karaoke YouTube: teks yang sama
  digabung bila kembali kurang dari 4 detik sesudah kemunculan sebelumnya, walau diselingi baris
  lain, dengan waktu pertama. Berkas lain tetap memakai aturan suku kata. Berlaku juga saat
  subtitle unduhan baru diubah jadi lirik.
- Baris dengan waktu yang sama (lirik dan terjemahannya) menyala bersamaan di panel lirik.
- Hasil, tanpa baris kosong: ALiCE&u 528 → 65, Sing Out 479 → 90, MIR//or 402 → 124, sama
  dengan perkiraan pemilik. Sing Out punya 480 baris; satu hanya berisi karakter tak terlihat.
- Ke-101 berkas `.lrc` di mesin ini: tidak ada yang dianggap karaoke, dan tidak ada yang berubah
  (jumlah baris maupun teks).
- Tes dengan lirik karangan berpola U+200B: baris berselang-seling A, B, A, B; reff yang
  dinyanyikan lagi lebih dari 4 detik kemudian; lirik dan terjemahan berwaktu sama; berkas biasa
  dengan satu U+200B tetap memakai aturan suku kata; subtitle unduhan baru tanpa tanda tak
  terlihat.

## v1.14.0 · Cegah unduhan ganda (2026-12-15)

Rencana di SPEC ("Rencana v1.14.0"); keputusan rinci di DECISIONS 2026-12-15 · v1.14.0.

- Migrasi v15: kolom `tracks.source_id` dan indeks parsial, tanpa membangun ulang tabel. Cadangan
  `library-v14.backup.db` dibuat sebelum migrasi.
- Scanner mengisi ID dari `[id]` di nama berkas dan tidak pernah mengosongkannya. Berkas ber-`[id]`
  yang belum punya baris memakai baris lagu hilang dengan ID yang sama.
- Isi-ulang lagu lama di thread `onsa-origins`, 50 lagu per putaran, dari nama berkas lalu URL di
  tag; batasnya disimpan di `settings` bersama hasilnya, jadi bisa dilanjutkan.
- `download_judge` menilai isi playlist dari database saja: sudah punya, pernah punya (hilang),
  mungkin sama (judul mirip, durasi ±2 detik, penanda versi sama), atau baru.
  `download_set_alike` menyalakan atau mematikan bagian "mungkin sama".
- Halaman Unduhan: label per lagu, ringkasan "N baru, N sudah punya, N mungkin sama", tombol
  "Tetap unduh semua", dan sakelar "Tandai judul yang mirip". Yang sudah punya dan mungkin sama
  tidak dicentang.
- Mix membaca ID dari kolom ini juga.
- Diperbaiki sambil jalan: Rapikan dengan pola berfolder menulis path campuran `\` dan `/` di
  Windows, sehingga lagu yang dipindah jadi lagu baru pada rescan berikutnya.
- Tes: ID sama (dari kolom dan dari URL), judul mirip, live/cover/歌ってみた tidak dianggap sama,
  pengaturan mati, lagu hilang yang diunduh ulang (riwayat, rating, playlist ikut; tidak ada entri
  baru), berkas dihapus lalu diunduh ulang sebelum rescan, dua salinan tetap dua lagu, ID tetap ada
  sesudah Rapikan, isi-ulang yang terputus dilanjutkan tanpa melihat lagu dua kali, dan migrasi dari
  v14 (cadangan dibuat, baris lama ikut, ID terisi lewat isi-ulang).
- Path campuran yang sudah tersimpan (DECISIONS 2026-12-16): dibetulkan saat library dibuka di
  Windows, sesudah cadangan. Catatan kembar untuk berkas yang sama digabung. Tes yang gagal dulu:
  belum di-Rescan (path dibetulkan, riwayat dan playlist tetap), sudah di-Rescan (jumlah putar,
  riwayat, rating, playlist, editan tag, lirik, tanda selera tidak hilang; aman dibuka dua kali),
  dan berkas lain dengan tag sama yang tidak boleh digabung.
- **Terbit 2026-12-16** sebagai v1.14.0 (Latest), dari build rilis CI 49744986577 atas `c97ff28`.
  Tag `v1.14.0` di `c97ff28`. CI pertama gagal di job Android karena dua command baru belum
  bertanda `cfg(desktop)`; diperbaiki di `c97ff28` sebelum build rilis. Ketujuh berkas diunduh ulang
  dari halaman rilis dan cocok dengan sha256-nya. Build yang dipicu tag melewati semua job.
  Catatan rilis memuat perubahan sejak v1.13.1. Installer lokal dihapus.
