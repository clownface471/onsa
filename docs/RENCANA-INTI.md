# Rencana inti: memisahkan inti Onsa untuk desktop dan Android

Dibuat 2026-12-04, dari kode v1.5.1 (`c724afd`). Arahnya ada di SPEC §17. Dokumen ini hanya
rencana: belum ada kode yang diubah. Keputusan pemilik proyek atas rencana ini (2026-12-04)
ada di §6 dan di `docs/DECISIONS.md`.

---

## 1. Peta kode sekarang

Workspace Cargo berisi enam crate dan satu aplikasi Tauri. Angka baris dihitung tanpa tes di
folder `tests/`.

| Bagian | Letak | Isi | Baris |
|---|---|---|---|
| Mesin audio | `crates/onsa-audio` | decode (symphonia), resample (rubato), antrean/gapless/crossfade (`engine/`), rantai DSP (`dsp/`: EQ, ReplayGain, limiter, dither, AutoEQ), output cpal dan sink offline (`output/`), analisis spektrum/meter | ±6.800 |
| Library | `crates/onsa-library` | SQLite + migrasi (`schema.rs`, `db.rs`), scanner dan pemantau folder (`scan.rs`, `watch.rs`), tag (`tags.rs`, `write.rs`), cover/thumbnail (`cover.rs`), playlist, smart playlist, M3U (`playlist.rs`, `smart.rs`, `m3u.rs`), statistik dan riwayat putar (`stats.rs`), pencarian FTS (`search.rs`), editan/override, rename, hapus ke Trash, perapihan (`edits.rs`, `rename.rs`, `delete.rs`, `clean.rs`, `auto.rs`), antrean unduhan (`downloads.rs`) | ±7.800 |
| Lirik | `crates/onsa-lyrics` | parser LRC, `.lrc` di sebelah lagu, lirik tertanam, pertanyaan dan jawaban LRCLIB (tanpa HTTP-nya sendiri) | ±1.200 |
| Pengunduh | `crates/onsa-downloader` | katalog dan pemasang program luar (yt-dlp, ffmpeg, Deno, fpcalc) dengan checksum, pembongkar arsip, menjalankan proses tanpa shell, Job Object / process group (`platform.rs`) | ±2.600 |
| Scrobble | `crates/onsa-scrobble` | baru tipe error (M9 dilewati) | 35 |
| CLI | `crates/onsa-cli` | menguji mesin audio tanpa UI | ±970 |
| Aplikasi | `src-tauri/src` | lem semuanya: 137 command, event, protokol `onsa://` untuk cover, dan logika aplikasi (rincian di bawah) | ±16.900 |
| Tampilan | `ui/src` | SvelteKit: 47 komponen di `lib/components`, state per bagian (`lib/*.svelte.ts`), tema (`lib/theme`), i18n (`lib/i18n`), bantuan (`lib/help`). Bicara ke backend hanya lewat `@tauri-apps/api/core` (invoke) dan `/event` | — |
| Tema bawaan | `themes/*.json` | enam tema, dikompilasi ke binary oleh `src-tauri/src/theme` | — |

Isi `src-tauri/src`, dikelompokkan menurut apakah berkasnya memakai Tauri:

- **Tanpa Tauri sama sekali** (bisa dipindah apa adanya): `queue.rs` (antrean), `settings.rs`
  (pengaturan dan pemetaannya ke tipe mesin), `net.rs` (satu-satunya klien HTTP),
  `proposal.rs` dan `musicbrainz.rs` (usulan metadata dari internet), `keys.rs`,
  `logging.rs`, `dto.rs`, `error.rs`, `theme/` (model, parser, tema bawaan), `ytdlp.rs`,
  `acoustid.rs` (memakai `onsa-downloader` untuk fpcalc).
- **Memakai Tauri, tapi isinya sebagian besar logika**: `player.rs` (mesin + keadaan pemutar +
  event), `lyrics.rs` (urutan sumber lirik + command), `sleep.rs`, `matching.rs`, `online.rs`,
  `editor.rs`, `tidy.rs`, `folders.rs`, `library.rs` (membuka library + protokol cover),
  `session.rs` (pemulihan keadaan + ukuran jendela).
- **Memang urusan shell**: `lib.rs` (setup dan daftar command), `commands.rs`, `downloads.rs`,
  `sources.rs`, `tray.rs`, `media.rs` (souvlaki: SMTC/MPRIS), `open.rs` (single instance,
  "Buka dengan", seret-lepas), `startup.rs`, `inspection.rs` (port debugging build uji).

Kode yang khusus OS saat ini: `media.rs` dan label backend di `player.rs` (`src-tauri`),
`platform.rs`/`install.rs`/`archive.rs` (`onsa-downloader`), dan `delete.rs` (`onsa-library`).

---

## 2. Pembagian

### (a) INTI — dipakai bersama desktop dan Android

| Bagian | Sekarang di | Catatan |
|---|---|---|
| Pemutaran dan decode | `onsa-audio` (kecuali pemilihan perangkat dan mode eksklusif) | murni Rust; cpal punya backend Android (AAudio) |
| Rantai DSP dan EQ | `onsa-audio/src/dsp` | murni Rust |
| Database library | `onsa-library` (`db`, `schema`, `scan`, `search`) | `rusqlite` bundled butuh kompiler C dari NDK, tapi jalan |
| Metadata dan cover | `onsa-library` (`tags`, `write`, `cover`, `edits`, `clean`) | `lofty` dan `image` murni Rust |
| Lirik | `onsa-lyrics` + logika di `src-tauri/src/lyrics.rs` | |
| Playlist dan smart playlist | `onsa-library` (`playlist`, `smart`, `m3u`) | |
| Statistik dengar | `onsa-library` (`stats`) | dasar untuk recap dan "mengenal selera" (SPEC §17) |
| Antrean, pengaturan, pemutar, timer tidur | `src-tauri/src` (`queue`, `settings`, `player`, `sleep`) | perlu dilepas dari Tauri dulu |
| Klien HTTP | `src-tauri/src/net.rs` | `reqwest` + rustls jalan di Android |
| Tema | `src-tauri/src/theme` | data tampilan, sama di kedua platform |

### (b) KHUSUS DESKTOP

| Bagian | Letak | Kenapa |
|---|---|---|
| yt-dlp, ffmpeg, Deno, fpcalc | `onsa-downloader`, `ytdlp.rs`, `downloads.rs`, `sources.rs`, `acoustid.rs` | Android tidak mengizinkan aplikasi menjalankan program yang diunduhnya sendiri (sejak Android 10). Sesuai SPEC §17.3, laptop yang mengunduh |
| Mode eksklusif / bit-perfect desktop | belum ada (M11) | WASAPI langsung di Windows, ALSA `hw:` di Linux |
| Tray | `tray.rs` | Android tidak punya tray |
| Kontrol media OS | `media.rs` (souvlaki) | souvlaki hanya SMTC/MPRIS; Android butuh MediaSession |
| Jendela: ukuran, mini player, always-on-top | `session.rs` (bagian jendela) | konsep jendela tidak ada di Android |
| Single instance, "Buka dengan", seret-lepas | `open.rs`, plugin `single-instance` | |
| Port debugging build uji | `inspection.rs` | khusus build uji desktop |

### (c) Bermasalah di Android, dan alasannya

1. **Akses berkas.** Pemilih folder Android memberi alamat `content://`, bukan path biasa.
   Scanner, pemantau folder, penulis tag, rename, dan M13 semuanya memakai `PathBuf`. Jalan
   keluar paling sederhana: di HP, library tinggal di folder milik aplikasi sendiri, yang diisi
   lewat sinkron. Di sana path biasa tetap jalan.
2. **Hapus ke Trash.** Crate `trash` (dipakai `delete.rs`) tidak mendukung Android, jadi
   `onsa-library` tidak akan terkompilasi untuk Android tanpa `cfg`.
3. **Jalan di background dan layar kunci.** Butuh *foreground service* dan MediaSession,
   keduanya kode Kotlin sebagai plugin Tauri. Tidak ada di Rust. Beberapa merek HP juga
   mematikan aplikasi di background dengan agresif.
4. **Lirik di layar kunci.** Android tidak punya tempat resmi untuk lirik di layar kunci.
   Kemungkinan lewat notifikasi yang diperbarui per baris; perlu dicoba.
5. **DAC USB bit-perfect.** cpal tidak menyediakannya. Android 14 ke atas punya API untuk
   itu, lewat Kotlin. HP yang lebih tua hanya dapat jalur campuran biasa.
6. **Program luar.** fpcalc (fitur "kenali lagu lewat mikrofon") dan Whisper harus menjadi
   pustaka yang ikut dikompilasi, bukan program yang dijalankan. Lisensinya perlu dicocokkan
   dengan `deny.toml` dulu.
7. **Tampilan.** UI sekarang disusun untuk jendela minimal 820×600 dengan tiga kolom, kursor,
   dan pintasan keyboard. HP butuh susunan sendiri, dan hover diganti tekan lama.
8. **Build.** CI perlu Android SDK dan NDK. Waktu build bertambah.

---

## 3. Usulan struktur

```
onsa/
├─ crates/
│  ├─ onsa-audio/        tetap (tidak bergantung pada crate Onsa lain)
│  ├─ onsa-library/      tetap (+ cfg untuk Android di delete.rs)
│  ├─ onsa-lyrics/       tetap
│  ├─ onsa-downloader/   tetap, khusus desktop
│  ├─ onsa-scrobble/     tetap
│  ├─ onsa-cli/          tetap
│  └─ onsa-core/         BARU: logika aplikasi tanpa Tauri
│                        (pemutar, antrean, pengaturan, timer tidur, urutan sumber lirik,
│                         klien HTTP, tema, pemulihan keadaan). Mengirim event lewat
│                         trait kecil, bukan lewat AppHandle.
├─ src-tauri/            tetap di tempatnya: shell Tauri untuk desktop SEKARANG dan Android NANTI
│  └─ src/
│     ├─ (command tipis yang memanggil onsa-core, protokol onsa://, setup)
│     ├─ desktop/        #[cfg(desktop)]: tray, media (souvlaki), jendela, open, unduhan
│     └─ mobile/         nanti, #[cfg(mobile)]: MediaSession, foreground service, DAC USB
└─ ui/                   satu SvelteKit; susunan HP menjadi preset layout (data, SPEC §9.3)
```

Kenapa tidak dua aplikasi terpisah (desktop dan Android)? Tauri 2 membangun Android dari crate
yang sama dengan desktop, dibedakan dengan `cfg(desktop)` dan `cfg(mobile)`. Dua shell berarti
137 command ditulis dua kali. `src-tauri` juga tidak dipindah, supaya CI, installer,
`tauri.conf.json`, dan build uji tidak ikut berubah.

Aturan dependensi yang berubah (SPEC §2, disetujui 2026-12-04): `onsa-core` boleh bergantung pada `onsa-audio`,
`onsa-library`, dan `onsa-lyrics`, tapi **tidak** pada `onsa-downloader`. Yang khusus desktop
tetap disatukan di `src-tauri`.

---

## 4. Langkah pemindahan

Urutannya (keputusan 2026-12-04): **I0 → I1 → I2 → I3 → M17 → I4 → I5 → I6.**

Syarat untuk setiap milestone I di bawah:

- Onsa desktop berperilaku persis seperti sebelum milestone itu (v1.5.1 untuk I0–I3, hasil M17 untuk I4–I6): nama dan bentuk command serta event sama,
  tidak ada migrasi database, format berkas pengaturan sama, tidak ada teks UI baru.
- Empat pemeriksaan CLAUDE.md lulus, `scripts/layout-check.mjs` 0 temuan, CI hijau di Windows
  dan Linux.
- Satu modul per commit, supaya perubahan yang tak sengaja mudah dilacak.

| # | Isi | Selesai bila |
|---|---|---|
| **I0. Patokan** | Rekam perilaku sekarang sebagai tes: daftar nama 137 command, bentuk JSON tiap DTO dan event, dan versi skema DB. Belum ada kode yang dipindah. | Tes patokan ada dan lulus di v1.5.1. Tes ini yang menjaga I1–I6. |
| **I1. Crate `onsa-core` + yang sudah bebas Tauri** | Buat `crates/onsa-core`. Pindahkan apa adanya: `queue`, `settings`, `net`, `keys`, `proposal`, `musicbrainz`, `theme/`. `src-tauri` memakainya lewat `use onsa_core::…`. | Tes patokan dan semua tes lama lulus tanpa diubah selain baris `use`. |
| **I2. Event lewat trait, path lewat parameter** | Di `onsa-core`, trait kecil untuk mengirim event. `src-tauri` mengisinya dengan `AppHandle::emit`. Folder data/konfigurasi/cache/log diberikan shell ke core (sekarang ditanyakan ke Tauri di 4 tempat). | Tes patokan lulus; event yang sama keluar dengan nama dan isi yang sama. |
| **I3. Pemutar, timer tidur, lirik** | Pindahkan logika `player.rs`, `sleep.rs`, dan urutan sumber di `lyrics.rs` ke `onsa-core`. Command-nya tetap di `src-tauri` sebagai pembungkus tipis. | Tes patokan lulus; di build uji: putar, seek, ganti lagu, EQ, timer tidur, dan lirik sinkron jalan seperti sebelumnya. |
| **M17** | *Bukan pemindahan.* Lirik lanjutan, termasuk **batch lirik** (SPEC M17), ditulis di `onsa-core` di atas urutan sumber lirik hasil I3. Ini satu-satunya langkah di daftar ini yang boleh mengubah perilaku desktop: fitur baru, migrasi untuk menyimpan antrean batch, dan teks UI baru. | Kriteria M17 di SPEC §15, dan tes patokan diperbarui sekali, hanya dengan command, event, dan versi skema baru dari M17. |
| **I4. Sisa logika aplikasi** | Pindahkan bagian logika `library.rs` (membuka library), `session.rs` (bagian antrean dan posisi, bukan jendela), `editor.rs`, `tidy.rs`, `folders.rs`, `matching.rs`/`online.rs` (kecuali bagian fpcalc). | Tes patokan lulus; alur pilih folder → scan → putar → edit tag → riwayat batal jalan di build uji. |
| **I5. Pagar desktop** | Kumpulkan `tray`, `media`, bagian jendela dari `session`, `open`, `downloads`, `ytdlp`, `sources`, `acoustid`, `inspection` ke `src-tauri/src/desktop/` di balik `cfg(desktop)`. Di `onsa-library`, `delete.rs` diberi cabang untuk sistem tanpa Trash. | Build desktop identik perilakunya (di desktop `cfg(desktop)` selalu benar). |
| **I6. Cek kompilasi Android di CI** | Tambah job CI yang menjalankan `cargo check --target aarch64-linux-android` untuk `onsa-audio`, `onsa-library`, `onsa-lyrics`, `onsa-core`. Tidak ada aplikasi Android yang dibuat. | Job itu hijau; build desktop tidak tersentuh. |

Sesudah I6, inti sudah siap dipakai Android. Membuat aplikasi Android sungguhan (`tauri android
init`, susunan HP, MediaSession, sinkron) adalah milestone baru di luar rencana ini, dan
ditulis di SPEC §15 setelah pemilik proyek memutuskan urutannya.

---

## 5. Risiko

- **Perubahan perilaku yang tak sengaja** saat memindah ±10.000 baris. Penangkalnya tes
  patokan I0 dan satu modul per commit.
- **Android tidak bisa menjalankan yt-dlp, ffmpeg, atau fpcalc.** Sudah sejalan dengan arah:
  laptop yang mengunduh dan membuat thumbnail, HP hanya menerima.
- **Background di Android** bisa dimatikan sistem atau merek HP tertentu. Ini butuh kode Kotlin
  dan diuji di HP sungguhan, bukan hanya emulator.
- **Bit-perfect lewat DAC USB** hanya ada di Android 14 ke atas.
- **Lirik di layar kunci Android** tidak punya cara resmi; hasilnya mungkin terbatas.
- **Lisensi**: lihat hasil pengecekan di bawah.
- **CI lebih lama** karena butuh Android SDK dan NDK.

### Hasil cek lisensi (2026-12-04)

`deny.toml` sekarang mengizinkan: MIT, Apache-2.0 (juga dengan LLVM-exception), BSD-2/3-Clause,
ISC, Zlib, Unicode-3.0, MPL-2.0, CC0-1.0. Yang lain ditolak. Perlu dicatat: `cargo deny` hanya
memeriksa crate Rust, dan target yang diperiksanya baru Windows dan Linux. Kode C yang
dikompilasi lewat crate `-sys` tetap harus dicek dengan tangan.

| Kandidat | Lisensi | Lolos? | Catatan |
|---|---|---|---|
| Chromaprint (pustaka C asli) | kodenya sendiri MIT, tapi memuat potongan FFmpeg berlisensi LGPL 2.1, jadi secara keseluruhan LGPL 2.1. Bila dibangun dengan FFTW3, hasilnya GPL | **Tidak** | Tetap boleh dipakai seperti sekarang di desktop: `fpcalc` dijalankan sebagai program terpisah, bukan ditautkan |
| `chromaprint-sys` / binding sejenis | menautkan Chromaprint di atas | **Tidak** | |
| `chromaprint-next` | sebagian besar MIT, tapi memuat port resampler FFmpeg berlisensi LGPL-2.1+ | **Tidak** | |
| **`rusty-chromaprint`** | MIT | **Ya** | Port Chromaprint dalam Rust murni, tanpa C, jadi juga mudah untuk Android. Masih ditandai "sedang dikerjakan": sidiknya harus diuji cocok dengan `fpcalc` sebelum dipakai |
| whisper.cpp | MIT | **Ya** | Kode C/C++; dikompilasi dengan NDK untuk Android |
| `whisper-rs` (binding whisper.cpp) | Unlicense | **Belum** | Unlicense tidak ada di daftar izin. Bisa lolos kalau Unlicense ditambahkan ke `deny.toml` (lisensi bebas, setara domain publik) — itu keputusan pemilik proyek |
| Candle (Hugging Face, Rust murni, punya contoh Whisper) | MIT atau Apache-2.0 | **Ya** | Tanpa C. Lebih lambat dari whisper.cpp di CPU, perlu diukur di HP |
| Bobot model Whisper (OpenAI) | MIT | **Ya** | Model tidak dibundel; diunduh atas persetujuan pengguna, seperti program luar di SPEC §7.1 |

Kesimpulan: untuk sidik suara, pakai **`rusty-chromaprint`** (setelah diuji cocok dengan
`fpcalc`). Untuk Whisper, ada dua jalan yang lolos: **Candle** (Rust murni, lolos tanpa
mengubah apa pun) atau **whisper.cpp dengan binding buatan sendiri / `whisper-rs` bila
Unlicense diizinkan**. Pilihannya diputuskan saat fitur Whisper dikerjakan (SPEC §17.5), sesudah
kecepatannya diukur di HP. Semua lisensi di atas dicek dari halaman proyek dan registri crate
pada 2026-12-04; cek ulang versi yang benar-benar dipakai sebelum menambahkannya.

## 6. Keputusan pemilik proyek (2026-12-04)

1. **Aturan crate**: `onsa-core` boleh bergantung pada `onsa-audio`, `onsa-library`, dan
   `onsa-lyrics`. SPEC §2 sudah diubah.
2. **Satu shell**: satu `src-tauri` untuk desktop dan Android.
3. **Urutan**: I0–I3, lalu M17 (termasuk batch lirik), lalu I4–I6.
4. **Lagu di HP**: mula-mula hanya dari sinkron. Membaca folder musik HP tetap fitur wajib,
   dikerjakan sesudahnya (SPEC §17.4).
5. **Android minimum**: 10.
6. **CI Android**: mulai di I6, hanya cek kompilasi.

Ditambah kemudian pada hari yang sama:

7. **Unlicense** boleh, tapi baru ditambahkan ke `deny.toml` saat `whisper-rs` benar-benar
   dipasang.
8. **M7b** dikerjakan sesudah I6. Aturan umumnya: fitur yang menyentuh kode yang akan dipindah
   ke `onsa-core` dikerjakan sesudah kode itu dipindah.
