# Onsa: Spesifikasi

Onsa (音叉, garpu tala) adalah music player desktop untuk Windows dan Linux. Tampilannya simpel dan mudah dipakai, sistemnya efisien, dan hampir semua aspek bisa dikustomisasi: tampilan maupun kualitas/spek pemutaran. Identitas visualnya adalah **panel instrumen**: aplikasi tampil seperti alat ukur yang jujur dan menunjukkan apa yang sebenarnya terjadi pada sinyal audio.

Dokumen ini adalah sumber kebenaran proyek. Aturan kerja ada di `CLAUDE.md`. Referensi visual ada di `docs/design/konsep-tema.md` dan `docs/design/konsep-tema/referensi/` (buka di browser).

---

## 1. Keputusan terkunci

Keputusan berikut sudah final. Jangan diubah tanpa persetujuan pemilik proyek.

| Area | Keputusan |
|---|---|
| Nama | Onsa. Nama program/paket `onsa`. Identifier aplikasi `io.github.mufuyumoku.onsa`. |
| Platform | Windows 10/11 dan Linux (x86_64). macOS tidak ditargetkan, tapi jangan sengaja memakai hal yang mustahil di-port. (Diperluas 2026-12-04, keputusan pemilik proyek: Android lewat Tauri 2 menyusul. Lihat §17.) |
| Shell aplikasi | Tauri 2 |
| Backend | Rust stable, Cargo workspace dengan crate terpisah per modul (lihat §2) |
| Frontend | SvelteKit (Svelte 5, TypeScript strict), `adapter-static`, SPA (`ssr = false`) |
| Styling | CSS biasa + CSS variables dari sistem tema. Tanpa Tailwind dan tanpa library komponen. |
| Database | SQLite via `rusqlite` (fitur `bundled`), migrasi berversi |
| Audio | `symphonia` (decode), `rubato` (resample), `cpal` (output), `rtrb` (ring buffer lock-free), `realfft` (analisis) |
| Tag | `lofty` (baca dan tulis) |
| HTTP | `reqwest` dengan TLS bawaannya (rustls), klien blocking. Satu klien untuk seluruh proyek: M7 sampai M10 memakai yang sama. Wajib: User-Agent `Onsa/<versi> (<kontak>)`, timeout koneksi dan timeout total, batas ukuran jawaban dan unduhan, serta kegagalan jaringan yang dikembalikan sebagai nilai — tidak boleh membuat aplikasi macet atau berhenti. |
| Tema bawaan | Enam: dua gelap (**Kokpit Tua**, Laut Dalam) dan empat terang (Jendela Biru, Lorong Kuning, Siang Mimpi, Krom Saku). Lihat §9.4 dan `docs/design/konsep-tema.md`. Onsa membuka dengan **Kokpit Tua**. (Diubah 2026-10-10, keputusan pemilik proyek: enam tema lama diganti; pilihan lama yang tersimpan dipetakan, §9.4.) |
| Bahasa UI | Indonesia dan Inggris, default mengikuti locale OS |

---

## 2. Arsitektur

Prinsip utamanya: **mesin audio terpisah total dari tampilan.** Mesin berjalan di thread sendiri dan tidak tahu apa-apa soal UI. UI hanyalah remote control yang bicara lewat command dan event Tauri. Seberat apa pun UI, pemutaran tidak boleh tersendat.

```
onsa/
├─ Cargo.toml                 (workspace)
├─ crates/
│  ├─ onsa-audio/             mesin audio: sumber, resample, crossfade, DSP, output, tap analisis
│  ├─ onsa-library/           SQLite, scanner, watcher, tag, cover, playlist, smart playlist, pencarian
│  ├─ onsa-downloader/        pengelola binary (yt-dlp, ffmpeg, deno) + runner unduhan
│  ├─ onsa-lyrics/            parser LRC, sumber lirik, cache
│  ├─ onsa-scrobble/          Last.fm (dan ListenBrainz nanti), antrean offline
│  ├─ onsa-core/              logika aplikasi tanpa Tauri, dipakai desktop dan Android (§17, RENCANA-INTI)
│  └─ onsa-cli/               CLI untuk menguji mesin audio tanpa UI
├─ src-tauri/                 shell Tauri untuk desktop dan Android: command, event, integrasi OS, tray
├─ ui/                        SvelteKit
├─ themes/                    enam tema bawaan (JSON), dibundel ke aplikasi
└─ docs/
```

Aturan dependensi antar-crate: `onsa-audio` tidak bergantung pada crate Onsa lain. `onsa-library`, `onsa-downloader`, `onsa-lyrics`, dan `onsa-scrobble` tidak saling bergantung. Contoh: downloader tidak tahu soal library, ia cukup mengembalikan path file hasil, lalu `src-tauri` yang menyerahkannya ke library.

`onsa-core` boleh bergantung pada `onsa-audio`, `onsa-library`, dan `onsa-lyrics`, dan **tidak** pada `onsa-downloader` (khusus desktop) maupun Tauri. Yang khusus desktop dan yang khusus Android disatukan di `src-tauri`, di balik `cfg(desktop)` dan `cfg(mobile)`. (Diubah 2026-12-04, keputusan pemilik proyek. Sebelumnya semua crate disatukan hanya di `src-tauri`. `onsa-core` baru ada sesudah I1 di `docs/RENCANA-INTI.md`.)

Komunikasi UI dan backend:

- **Command** (UI → backend): `invoke`, contohnya `play`, `seek`, `set_eq`, `library_query`.
- **Event** (backend → UI): posisi putar (≤ 10 Hz), ganti lagu, perubahan status, progres scan/unduhan, frame analisis (spektrum/meter, ≤ 60 Hz), dan error.
- Cover art dilayani lewat custom protocol (misal `onsa://cover/<id>/<ukuran>`), bukan base64 di event.

---

## 3. Mesin audio (`onsa-audio`)

### 3.1 Model thread

```
[thread kontrol] ←perintah (channel)── src-tauri
      │
[thread decode]  sumber A/B → decode → resample → ReplayGain per sumber → mix crossfade
      │ ring buffer (rtrb, f32 interleaved)
[callback output cpal]  EQ → preamp → limiter → volume → dither (bila perlu) → perangkat
      │ tap (rtrb, bila analisis aktif)
[thread analisis]  FFT, peak/RMS, spectral centroid → event ke UI
```

- Format internal `f32` interleaved.
- **Callback output wajib real-time safe**: tanpa alokasi, tanpa lock, tanpa I/O, tanpa logging. Parameter DSP diterima lewat atomics atau `rtrb`, lalu diterapkan dengan smoothing (ramp) supaya tidak ada zipper noise saat slider digeser.
- Tahap yang peka latensi (EQ, volume) ada di callback agar perubahan langsung terdengar. Tahap yang terikat per lagu (ReplayGain, crossfade) ada di thread decode.
- Mesin punya **sink offline** yang me-render ke buffer/WAV alih-alih ke perangkat. Sink ini dipakai untuk semua tes otomatis (§12).

### 3.2 Format

- Lewat symphonia: FLAC, MP3, AAC (M4A/MP4), ALAC, OGG Vorbis, WAV/AIFF.
- **Opus**: symphonia belum punya decoder Opus bawaan. Tambahkan decoder Opus (binding libopus, misalnya crate `opus`/`audiopus`) sebagai `Decoder` kustom yang disambungkan ke demuxer OGG/WebM symphonia. Ini dikerjakan di M11. Sampai saat itu, downloader memprioritaskan M4A (§7).
- File yang gagal di-decode ditandai di library, tidak membuat aplikasi crash.

### 3.3 Antrean, gapless, crossfade

- Mesin memegang antrean yang dikirim dari `src-tauri`. Lagu berikutnya dibuka lebih awal (pre-roll) supaya perpindahan mulus.
- **Gapless**: aktifkan `enable_gapless` di opsi format symphonia agar encoder delay/padding (LAME, iTunSMPB) dihormati. Tidak boleh ada jeda atau klik di batas lagu.
- **Crossfade**: mesin mampu memutar dua sumber bersamaan dan mencampurnya.
  - Durasi 0–12 detik, dengan 0 berarti mati. Kurva *equal-power* (default) atau linear.
  - Otomatis dimatikan untuk lagu berurutan dari album yang sama (album sama dan nomor trek berurutan). Perilaku ini bisa diubah pengguna.
  - Durasi crossfade untuk skip manual diatur terpisah (default 0,3 detik).
- **Micro-fade** 50–100 ms saat pause, resume, seek, dan stop supaya tidak ada klik.
- Seek akurat (sample-accurate bila format mendukung).

### 3.4 Output dan kualitas

| Pengaturan | Nilai |
|---|---|
| Perangkat output | Daftar perangkat dari cpal. Default sistem ikut berpindah otomatis. |
| Sample rate output | Ikuti perangkat (default) / samakan dengan sumber bila perangkat mendukung / nilai tetap |
| Kualitas resampler | Cepat / Seimbang (default) / Terbaik (preset parameter sinc rubato). Bila rasio tetap, boleh memakai resampler FFT. |
| Ukuran buffer | Rendah / Normal / Besar (latensi vs ketahanan) |
| Dither | TPDF otomatis saat output berformat integer 16-bit |
| Mode hemat daya | Mati / Nyala / Ikut sistem (default; menyala saat penghemat baterai OS aktif). Buffer besar, frame analisis diturunkan atau dimatikan, event posisi lebih jarang. Tidak pernah mengubah suara: resampler dan bit-perfect tetap seperti pilihan pengguna |
| Exclusive mode (Windows) | M11, lewat WASAPI langsung karena cpal tidak menyediakannya |

- Bila perangkat dicabut atau berubah (misalnya headphone), stream dibangun ulang ke perangkat default tanpa crash, dan posisi putar dipertahankan.
- Linux: cpal memakai ALSA. Pastikan jalan di sistem PipeWire/PulseAudio lewat lapisan kompatibilitas ALSA.

### 3.5 Sleep timer

Pilihannya: setelah N menit, di akhir lagu ini, atau setelah N lagu. Sebelum berhenti, volume diturunkan perlahan (durasi fade bisa diatur). Aksi akhirnya bisa pause, stop, atau tutup aplikasi.

---

## 4. Rantai DSP

Rantai DSP modular. Setiap tahap bisa dinyalakan dan dimatikan. Tahap di sisi callback bisa diurutkan ulang, kecuali volume dan dither yang selalu paling akhir.

Urutan default: `ReplayGain → EQ → preamp → limiter → volume → dither`

### 4.1 ReplayGain

- Mode: mati / track / album / otomatis (album bila antrean berisi satu album berurutan, selain itu track).
- Membaca tag `REPLAYGAIN_*` (ID3 TXXX, Vorbis comment, atom MP4). Ada preamp ReplayGain dan nilai cadangan untuk lagu tanpa tag.
- Pencegahan clipping memakai nilai peak dari tag.
- (Nanti, bukan milestone wajib) analisis loudness EBU R128 di latar untuk lagu tanpa tag.

### 4.2 EQ

- Satu mesin EQ berupa tumpukan filter biquad (rumus RBJ Audio EQ Cookbook, state dalam f64), maksimal 16 band. Koefisien dihitung ulang saat sample rate berubah.
- Jenis filter: peaking, low shelf, high shelf, low pass, high pass, notch.
- **Mode grafis**: 10 band peaking tetap di 31, 62, 125, 250, 500, 1k, 2k, 4k, 8k, 16k Hz dengan Q ≈ 1,41.
- **Mode parametrik**: frekuensi, gain, Q, dan jenis filter bebas per band.
- **Preamp otomatis**: bila aktif, preamp = −(puncak positif kurva respons gabungan). Kurva dihitung pada grid frekuensi logaritmik.
- **Import preset** berformat Equalizer APO / AutoEQ (`ParametricEQ.txt`). Baris `Preamp: X dB` dan `Filter N: ON <PK|LSC|HSC|LS|HS|LP|HP|NO> Fc <f> Hz Gain <g> dB Q <q>`. Baris yang tidak dikenal dilewati dengan peringatan, tidak membuat import gagal total.
- Preset tersimpan (bawaan dan buatan pengguna) bisa diekspor ke format yang sama.
- UI menampilkan kurva respons dan deretan fader (mode grafis) atau editor titik (mode parametrik).

### 4.3 Limiter

Peak limiter dengan lookahead pendek (~5 ms), ceiling −0,1 dBFS, release bisa diatur. Saat limiter bekerja, indikator clip di UI menyala.

### 4.4 Tap analisis dan meter

- Callback menyalin sampel pasca-DSP ke ring buffer tap **hanya bila analisis aktif** (flag atomik). Bila visualizer dan meter tidak tampil, tap mati sehingga tidak ada beban sama sekali.
- Thread analisis menghitung:
  - Spektrum: FFT (window Hann, ukuran 2048 default), dipetakan ke band logaritmik (default 64), dengan peak-hold.
  - Meter: peak dan RMS per kanal, beserta status clip.
  - **Spectral centroid** untuk fitur warna nada (§9.5).
- Frame dikirim ke UI dalam bentuk ringkas (misalnya `u8` per band), maksimal 60 fps. Mode hemat daya menurunkannya ke 20 fps atau mematikannya.

---

## 5. Library (`onsa-library`)

### 5.1 Skema database (arahan)

Nama tabel dan kolom di bawah adalah arahan, boleh disempurnakan selama semua kebutuhan terpenuhi. Setiap perubahan skema lewat migrasi berversi.

| Tabel | Isi |
|---|---|
| `folders` | folder musik yang dipantau |
| `tracks` | path (unik), folder, mtime, ukuran, durasi, codec, sample rate, bit depth, kanal, bitrate, tag dasar (judul, artis, album, album artist, nomor trek/disk, tahun, genre, komposer), nilai ReplayGain, `album_id`, `cover_id`, status (ok / hilang / gagal decode), waktu ditambahkan |
| `albums` | judul, album artist, tahun, cover |
| `covers` | hash isi gambar, path thumbnail di cache |
| `overrides` | editan metadata per lagu per field (§8), beserta flag "belum ditulis ke file" |
| `stats` | jumlah putar, jumlah skip, terakhir diputar, rating (0–5) |
| `plays` | riwayat putar (lagu, waktu mulai, durasi didengar) |
| `playlists`, `playlist_items` | playlist manual dan smart (§6) |
| `lyrics` | cache lirik (§10) |
| `scrobble_queue` | antrean scrobble offline (§11) |
| `downloads` | riwayat dan status unduhan (§7) |
| `settings` | pengaturan (key → JSON) |
| `tracks_fts` | tabel FTS5 untuk pencarian (judul, artis, album, album artist, genre) |

Nilai tag yang tampil = nilai `overrides` bila ada, selain itu nilai dari file.

### 5.2 Scanner dan pemantau

- Pemindaian pertama: telusuri semua folder, baca tag dengan lofty, lalu tulis ke DB dalam batch transaksi. Progres dikirim ke UI sebagai event.
- Pemindaian ulang bersifat bertahap: file yang mtime dan ukurannya tidak berubah dilewati.
- Pemantau folder memakai `notify` + debouncer. File baru, berubah, dihapus, atau dipindah langsung tercermin di library.
- File yang hilang tidak langsung dihapus dari DB. Statusnya ditandai "hilang" supaya statistik dan playlist tidak rusak bila drive sedang dilepas. Pengguna bisa membersihkannya secara manual.
- Cover diambil dari gambar tertanam, lalu dari `cover.*`, `folder.*`, atau `front.*` di folder yang sama. Thumbnail 128 px dan 512 px dibuat dan disimpan di cache. Daftar lagu tidak pernah memuat gambar resolusi penuh.
- Format yang didukung scanner mengikuti §3.2.

### 5.3 Penjelajahan dan pencarian

- Tampilan: Lagu, Album, Artis, Genre, Folder.
- Sorting per kolom. Setiap daftar panjang wajib memakai **virtual list** (hanya baris yang terlihat yang di-render).
- Pencarian cepat memakai FTS5, dengan hasil yang dikelompokkan (lagu, album, artis).

---

## 6. Antrean dan playlist

### 6.1 Antrean

- Antrean terpisah dari playlist, dan disimpan sehingga pulih saat aplikasi dibuka lagi.
- Operasi: putar sekarang, putar berikutnya, tambah ke akhir, drag untuk mengurutkan, hapus, kosongkan, dan simpan antrean sebagai playlist.
- Shuffle tidak merusak urutan: urutan asli disimpan, jadi mematikan shuffle mengembalikan urutan semula.
- Mode repeat: mati, semua, satu.

### 6.2 Playlist manual

Playlist manual punya urutan (`position`), bisa berisi lagu yang sama lebih dari sekali, dan bisa diganti nama, diduplikasi, serta dihapus.

### 6.3 Smart playlist

Aturan disimpan sebagai JSON, lalu dikompilasi menjadi **SQL berparameter**. Nilai dari pengguna tidak pernah digabung langsung ke string SQL.

```json
{
  "match": "all",
  "rules": [
    { "field": "rating", "op": ">=", "value": 4 },
    { "field": "last_played", "op": "not_in_last", "value": { "days": 30 } }
  ],
  "sort": { "field": "random" },
  "limit": 100
}
```

- Field: judul, artis, album, album artist, genre, tahun, rating, jumlah putar, terakhir diputar, waktu ditambahkan, codec, durasi, folder.
- Operator menyesuaikan tipe field: teks (`contains`, `is`, `starts_with`, dan negasinya), angka (`=`, `!=`, `<`, `<=`, `>`, `>=`, `between`), dan tanggal (`in_last`, `not_in_last`, `before`, `after`).
- Isi smart playlist dihitung ulang saat dibuka dan saat library berubah.

### 6.4 Import dan export

Mendukung M3U8 dengan `#EXTINF`, dengan pilihan path relatif atau absolut. Saat import, path dicocokkan ke library. Entri yang tidak ditemukan dilaporkan ke pengguna, bukan dibuang diam-diam.

---

## 7. Downloader (`onsa-downloader`)

Downloader punya bagian tersendiri di UI. yt-dlp dijalankan sebagai proses terpisah yang dikendalikan Onsa, bukan dilebur ke kode.

### 7.1 Pengelolaan binary

- Onsa membutuhkan tiga program untuk pengunduh: **yt-dlp**, **ffmpeg** (beserta ffprobe), dan **Deno**. Deno dibutuhkan yt-dlp untuk dukungan YouTube yang lengkap. Metadata (§8) menambah satu lagi: **fpcalc** dari Chromaprint, untuk sidik suara AcoustID.
- Pengelola program luar ini **satu untuk semuanya** (`onsa-downloader::programs`), dipakai M7 maupun M10: pencarian (pilihan pengguna → folder `bin` Onsa → PATH sistem), menjalankan, dan menanyakan versi.
- Lokasi: `<app_data>/bin/`.
- Saat bagian downloader pertama kali dibuka, tampilkan daftar yang akan diunduh (nama, sumber, perkiraan ukuran). Unduhan baru dimulai setelah pengguna menekan tombol setuju.
- Sumber hanya dari rilis resmi di GitHub:
  - yt-dlp: rilis resmi (`yt-dlp.exe` untuk Windows, `yt-dlp_linux` untuk Linux). Verifikasi dengan `SHA2-256SUMS` yang disertakan di rilis.
  - Deno: rilis resmi (`deno-x86_64-pc-windows-msvc.zip` / `deno-x86_64-unknown-linux-gnu.zip`).
  - ffmpeg: build BtbN FFmpeg-Builds (win64 / linux64).
  - fpcalc: rilis resmi Chromaprint (`chromaprint-fpcalc-<versi>-windows-x86_64.zip` / `chromaprint-fpcalc-<versi>-linux-x86_64.tar.gz`).
- **Bila rilisnya tidak menerbitkan checksum**, Onsa menyimpan sidik SHA-256 versi yang sudah diperiksa di dalam kodenya dan menolak berkas yang tidak cocok. Rilis Chromaprint tidak menerbitkan daftar checksum, jadi fpcalc memakai cara ini. Tidak ada jalan ketiga: sebuah berkas yang diunduh tidak pernah dipasang tanpa dicocokkan dengan sesuatu yang sudah ada di dalam Onsa atau diterbitkan rilisnya sendiri.
- Unduhan otomatis fpcalc dikerjakan di **M10b**, memakai pembongkar arsip yang sama dengan ffmpeg dan Deno. Aturan persetujuan di atas — nama, sumber, perkiraan ukuran, lalu tombol setuju — berlaku sama untuk fpcalc.
- Di tempat Onsa **tidak bisa memasang sebuah program sendiri** — program yang tidak ada di katalognya, rilis yang menjawab 404, atau unduhan yang gagal — Onsa menyediakan tombol yang membuka **halaman rilis resmi** program itu di browser. Baris program yang belum terpasang tapi bisa dipasang Onsa cukup menampilkan tombol setujunya. URL halaman itu tetap dan tertulis di kode, tidak pernah berasal dari masukan pengguna atau dari jawaban layanan mana pun. (Diubah 2026-10-05, keputusan pemilik proyek.)
- Opsi **"pakai program sistem"**: bila yt-dlp, ffmpeg, atau Deno sudah ada di PATH (umum di Linux), pengguna bisa memakai itu.
- Ada tombol update untuk yt-dlp (`yt-dlp -U` atau unduh ulang) dan tampilan versi setiap binary.

### 7.2 Alur

1. Pengguna menempelkan URL.
2. Onsa menjalankan `yt-dlp -J --flat-playlist <url>` lalu menampilkan pratinjau: judul, durasi, thumbnail, dan isi playlist (dengan checkbox per item).
3. Pengguna memilih format:
   - **Asli (disarankan)**: `-x` tanpa konversi, dengan prioritas `bestaudio[ext=m4a]/bestaudio` sampai decoder Opus ada (M11). Setelah itu prioritasnya `bestaudio`.
   - Konversi (MP3, FLAC, dsb.) tetap tersedia, tapi UI memberi catatan singkat bahwa konversi tidak menambah kualitas: FLAC hanya memperbesar ukuran, MP3 menurunkan kualitas.
4. Unduhan berjalan dengan argumen kira-kira seperti ini (sesuaikan bila perlu):
   ```
   --ffmpeg-location <bin> --js-runtimes deno:<bin>/deno
   --embed-metadata --embed-thumbnail
   --newline --progress-template "download:%(progress)j"
   --print after_move:filepath
   -o "<folder_output>/%(artist,uploader)s/%(title)s [%(id)s].%(ext)s"
   ```
5. Progres diparse per baris dan dikirim ke UI sebagai progress bar (persen, kecepatan, ETA). Parser harus toleran: baris yang tidak dikenali disimpan ke log unduhan, tidak membuat proses gagal.
6. Path hasil akhir diserahkan `src-tauri` ke library untuk diimpor. Lagu langsung muncul di library.

### 7.3 Aturan proses

- Proses dijalankan dengan **array argumen, tidak pernah lewat shell**, supaya URL tidak bisa menyuntikkan perintah.
- Windows: gunakan flag `CREATE_NO_WINDOW` supaya tidak ada jendela konsol yang muncul.
- Batal = hentikan seluruh pohon proses (process group di Linux, Job Object di Windows), supaya ffmpeg yang dijalankan yt-dlp ikut berhenti.
- Jumlah unduhan paralel bisa diatur (default 2), dan antrean unduhan disimpan di DB.
- Folder output default ada di dalam salah satu folder library. Bila folder output di luar library, tanyakan apakah folder itu mau ditambahkan ke library.
- UI menampilkan catatan singkat dan netral bahwa pengguna bertanggung jawab atas hak konten yang diunduh.

---

## 8. Metadata

- Editor tag mendukung semua format lewat lofty (ID3v2, Vorbis comment, atom MP4, APE).
- Field: judul, artis, album, album artist, nomor trek/total, nomor disk/total, tahun, genre, komposer, komentar, lirik, dan ReplayGain (baca saja).
- **Edit banyak lagu sekaligus**: field yang nilainya berbeda antar-lagu ditampilkan sebagai "(beragam)" dan tidak disentuh kecuali diubah.
- Cover art bisa diganti, dihapus, atau diekspor. Gambar besar diperkecil dulu (maksimal 1200 px, dengan opsi mempertahankan asli).
- **Editan disimpan di database dulu** (tabel `overrides`). "Tulis ke file" adalah aksi terpisah, per lagu atau massal. Dengan begitu, pengguna bisa punya koreksi yang hanya berlaku di Onsa tanpa mengubah file asli.
- **Penulisan ke file yang aman**: salin file ke file sementara di folder yang sama, tulis tag ke file sementara, fsync, lalu rename atomik menimpa file asli. Ada opsi menyimpan cadangan. Bila gagal, file asli tetap utuh.
- **Rename/pindah file berdasarkan pola**, misalnya `{album_artist}/{album}/{disc}-{track:02} {title}`. Selalu tampilkan pratinjau (dry-run) dan daftar bentrokan sebelum dijalankan. Karakter ilegal di Windows diganti otomatis.
- **Perapihan otomatis** dari apa yang sudah ada, tanpa jaringan: sisa nama unduhan yang menempel di tag, huruf besar-kecil, penulisan `feat.` yang diseragamkan, nama artis yang tertulis beda-beda diseragamkan ke ejaan yang paling banyak dipakai di library itu sendiri, dan artis album yang kosong diisi dari artis utama. Semuanya berupa usulan yang melewati ringkasan dan bisa dibatalkan; yang menyangkut huruf besar-kecil tidak tercentang otomatis.
- **Mencari tahu lewat internet** (akhir M7). Semuanya mati secara bawaan dan bisa dimatikan total kapan saja, termasuk menghentikan pencarian yang sedang berjalan.
  - **AcoustID lewat sidik suara** untuk lagu yang tagnya kosong, dengan `fpcalc` sebagai program luar (lihat §7.1 dan §7.3). Yang dikirim hanya ringkasan sidik suara, panjang lagu, dan API key — bukan audio.
  - **Nama file sebagai jalur cadangan**: sisa nama unduhan (`[j9RGt9Z_UeE]`, `(Official Video)`) dibersihkan lebih dulu. Bila sidik suara dan nama file memberi hasil berbeda, keduanya ditampilkan dan pengguna yang memilih.
  - **MusicBrainz** untuk lagu yang sudah bertag, dan untuk melengkapi tahun rilis. Wajib memakai User-Agent `Onsa/<versi> (<kontak>)` dan batas 1 request per detik.
  - **Cover Art Archive** untuk sampul, diambil sekali per rilis, ditampilkan sebagai gambar sebelum disetujui.
  - Hasilnya **selalu berupa usulan**. Tiap usulan menyebut tingkat keyakinannya; yang rendah tidak tercentang otomatis. Menerapkannya melewati jalur yang sama dengan editan manual: cakupan folder, ringkasan sebelum tombol, dan riwayat yang bisa dibatalkan.
  - Jaringan yang mati atau lambat tidak boleh membekukan aplikasi, dan hasil yang sudah terkumpul tidak boleh hilang.

---

## 9. Tampilan, struktur UI, dan tema

### 9.1 Prinsip identitas

- Onsa tampil seperti alat ukur yang jujur: rapi, dan menunjukkan apa yang terjadi pada sinyal.
- Kekayaan visual datang dari **material** (logam, plastik, kertas, kaca) dan **warna yang punya arti**, bukan dari banyaknya warna.
- **Dekorasi boleh** (diubah 2026-10-10, sebelumnya "tidak ada dekorasi tanpa fungsi"), dengan tiga syarat:
  1. tidak pernah mengganggu keterbacaan meter, waktu, judul, lirik, dan semua teks kontrol;
  2. dekorasi yang **bergerak** mati di mode hemat daya dan saat `prefers-reduced-motion`; dekorasi diam boleh tetap ada;
  3. **tidak ada kedip cepat**: paling banyak satu kedipan per detik, dan tidak ada kilatan terang besar (keselamatan fotosensitif).
- **Tidak ada tombol palsu.** Apa pun yang terlihat seperti tombol harus benar-benar berfungsi; yang tidak berfungsi tidak boleh tampak bisa diklik, dan disembunyikan dari pembaca layar bila ia hiasan.
- Animasi kontrol cepat (100–150 ms) dan tanpa efek memantul. Yang bergerak terus-menerus hanya meter, visualizer, dan dekorasi bergerak yang memenuhi syarat di atas.
- Hormati `prefers-reduced-motion`: meter tetap berjalan, tapi transisi dan dekorasi yang bergerak dimatikan.
- Semua angka memakai tabular numbers agar digit tidak bergoyang.
- Teks UI pendek, teknis, dan tepat.

### 9.2 Struktur jendela

```
┌────────┬──────────────────────────────────────┬──────────────┐
│Sidebar │ Konten utama                         │ Panel kanan  │
│        │ (Library / Playlist / Downloader /   │ (Antrean /   │
│        │  Pengaturan / Now Playing)           │  Lirik)      │
├────────┴──────────────────────────────────────┴──────────────┤
│ Transport: cover · judul · kontrol · posisi · volume · meter │
├──────────────────────────────────────────────────────────────┤
│ Strip jalur sinyal: FLAC 44.1 kHz 16-bit → Resample → RG →   │
│ EQ → Limiter → WASAPI  (klik tahap = toggle / buka setelan)  │
└──────────────────────────────────────────────────────────────┘
```

- **Sidebar**: Library (Lagu, Album, Artis, Genre, Folder), Playlist, Downloader, Pengaturan.
- **Now Playing** (layar penuh di area konten): cover besar, visualizer, lirik sinkron, info teknis.
- **Strip jalur sinyal** adalah elemen khas Onsa. Isinya rantai DSP yang sebenarnya, dengan format sumber, setiap tahap aktif atau nonaktif, dan backend output. Klik tahap untuk menyalakan atau mematikannya, klik kanan atau tahan untuk membuka pengaturannya.
- **Peak meter L/R** di dekat volume, dengan indikator clip.
- **Mini player**: jendela ringkas satu baris seperti satu unit rak alat audio (cover kecil, judul, waktu, meter, kontrol), dengan opsi always-on-top.
- **Pengaturan**: Output & Kualitas, DSP & EQ, Library, Tampilan, Lirik, Integrasi (Last.fm), Downloader, Pintasan, Tentang.
- **Layar pertama** (first-run): pilih folder musik, lalu pilih salah satu dari enam tema (dengan pratinjau langsung), lalu scan dimulai.

### 9.3 Skema tema

Tema adalah file JSON. Tema bawaan ada di `themes/` dan bersifat baca saja. Pengguna bisa menduplikasi lalu mengeditnya. Tema buatan pengguna disimpan di `<app_config>/themes/*.json`. Tema divalidasi saat dimuat: field yang hilang atau salah diganti nilai default, dan tema tidak boleh membuat aplikasi rusak.

Tema terdiri dari delapan lapis (lapis 6–8 sejak M16):

1. **Token warna**, termasuk **peran warna berbasis arti** yang wajib diisi setiap tema:

   | Peran | Arti |
   |---|---|
   | `label` | teks label tetap |
   | `adjustable` | nilai yang bisa diatur pengguna |
   | `active` | tahap/fitur yang sedang aktif |
   | `position` | posisi putar, playhead |
   | `caution` | level mendekati batas |
   | `clip` | clipping / error |

   Peran boleh berbagi warna yang sama (misalnya di tema Kaca asap), tapi komponen selalu memakai peran, bukan warna mentah.

   Selain peran, ada **warna tepi** (`color.edge.light` dan `color.edge.dark`): sisi yang kena cahaya dan sisi yang tidak. Itulah yang membuat sebuah kontrol bisa tampak dicetak atau dicetak-timbul tanpa satu baris kode pun yang tahu tema mana yang sedang dipakai.

2. **Bentuk**: radius sudut, kerapatan baris, tebal hairline, **bentuk kontrol** (`soft`, `square`, `pill`, `bevel`), dan **bingkai panel** (`hairline`, `inset`, `raised`, `none`).

3. **Varian komponen**: gaya meter (`bar`, `segment`, `needle`), gaya spektrum (`segment`, `bar`, `soft`), tekstur panel (`glass`, `bezel`, `brushed`), indikator tahap (`glow-chip`, `outline-chip`, `led`), tampilan waktu (`ghost-segment`, `plain`), **baris daftar** (`plain`, `lines`, `stripes`), **scrollbar** (`thin`, `classic`, `hidden`), **tooltip** (`plain`, `panel`), dan **dialog** (`flat`, `raised`, `titled`).

4. **Gerak** (`motion`): `fast` dan `slow` dalam milidetik, dan `ease` (`standard`, `linear`, `snap`, `soft`). Tema boleh mengatur temponya, tidak boleh mengatur perangainya: kedua durasi dijepit ke rentang yang tetap cepat, dan semua kurva yang tersedia berhenti tanpa memantul (§9.1).

5. **Efek dan aset**: glow, pantulan kaca, grain, dan gambar tekstur opsional.

6. **Font per tema**: tema menyebut keluarga font untuk perannya masing-masing (tampilan/judul, teks, angka). Hanya font yang **dibundel** Onsa yang bisa disebut — berlisensi OFL atau lebih bebas, di `ui/static/fonts/` beserta lisensinya, tidak pernah dimuat dari internet (§14). Noto Sans JP selalu jadi fallback CJK. Font yang tidak dikenal diganti font bawaan dan disebutkan di halaman Tampilan.

7. **Teks hiasan**: kalimat yang hanya hiasan ("kamu pernah ke sini sebelumnya."). Tema hanya menyebut **kunci kamus**-nya; teksnya ada di kamus i18n (`id` dan `en`) di bawah kunci milik tema itu. Teks hiasan tidak pernah menggantikan nama fungsi — menu, tombol, dan pengaturan tetap kata yang sama di semua tema — dan disembunyikan dari pembaca layar (`aria-hidden`).

8. **Layout khas**: satu susunan milik tema itu, sebagai **data** (lanjutan `setPanels` dari M14), bukan cabang kode yang menyebut nama tema. Saat tema dipilih, layout khasnya menjadi bawaan; pengguna tetap bisa memilih preset lain sesudahnya. Layout khas hanya tersedia untuk temanya sendiri. Lihat juga **preset layout** di M16.

Token diterjemahkan menjadi CSS variables berprefiks `--onsa-`. Varian dipasang sebagai atribut `data-*` pada root, dan komponen membaca varian tersebut. Contoh lengkapnya ada di file `themes/*.json`.

### 9.4 Enam tema bawaan

Rinciannya — palet per peran, font, komponen, gerak, dekorasi, layout khas, dan daftar "Dilarang" tiap tema — ada di **`docs/design/konsep-tema.md`** (disetujui pemilik proyek 2026-10-10), dengan acuan rupa di `docs/design/konsep-tema/referensi/`. Angka di dokumen itu menang atas yang terlihat di berkas referensinya. Ringkasnya:

| Tema | id | | Watak | Font | Layout khas |
|---|---|---|---|---|---|
| **Kokpit Tua** | `kokpit-tua` | gelap, **pembuka** | panel instrumen pesawat tua: logam berpaku keling, pelat label hitam, jarum VU bermuka krem, lampu pijar | Saira Stencil One, B612 Mono | **Panel Instrumen**: sampul dalam bingkai instrumen, posisi sebagai jam jarum berlabel MENIT, VU jarum L/R |
| Laut Dalam | `laut-dalam` | gelap | menyelam: makin ke bawah makin gelap, cahaya hanya dari makhluk yang bercahaya | Cormorant Garamond, Martian Mono | **Menyelam**: skala kedalaman vertikal sebagai progress (bisa diklik dan diseret), spektrum plankton |
| Jendela Biru | `jendela-biru` | terang | rasa desktop awal 2000-an: bilah judul biru mengilap, tombol krem timbul, panel tugas biru | DejaVu Sans Condensed | **Jendela**: aplikasi sebagai sebuah jendela dengan panel tugas dan bilah tugas berisi lagu dan jam sungguhan |
| Lorong Kuning | `lorong-kuning` | terang | kantor kosong yang terlalu tenang: kertas dinding kuning bergaris, neon, memo | Courier Prime, VT323 | **Lorong**: plafon bernyala neon, memo, sampul tertempel, cap waktu handycam |
| Siang Mimpi | `siang-mimpi` | terang | mimpi siang yang akrab tapi janggal: langit terlalu terang, padang, pintu yang berdiri sendiri | Gloock, Pixelify Sans | **Padang**: judul dan lirik melayang di langit, sampul di balik pintu, spektrum rumput |
| Krom Saku | `krom-saku` | terang | pemutar CD saku sekitar 2000: krom, plastik biru bening, LCD hijau-abu, stiker hologram | Orbitron, Exo 2 | **Pemutar Saku**: sampul sebagai label cakram yang berputar, LCD, kotak lirik plastik |

- **Batas meniru**: boleh meniru rasa dan susunan sebuah era atau gaya, digambar ulang dengan CSS atau gambar buatan sendiri. Tidak boleh memakai aset asli (wallpaper, ikon, logo, suara, foto), nama produk atau merek sebagai nama tema atau teks di layar, dan font milik pihak lain. Tiap tema punya daftar "Dilarang"-nya sendiri di dokumen konsep, sebagai tambahan aturan ini.
- **Tidak ada kode yang tahu nama tema tertentu** — semuanya lewat skema §9.3, termasuk layout khas.
- **Pilihan tema lama yang tersimpan dipetakan**: `kaca-asap` → `laut-dalam`; `kokpit-kaca` dan `deck-malam` → `kokpit-tua`; `kubikel-biru` → `jendela-biru`; `kilau-milenium` → `krom-saku`; `musim-dingin` → `kokpit-tua`.

Semua tema memakai **Noto Sans JP** sebagai fallback untuk teks Jepang/CJK. Semua font **dibundel di dalam aplikasi** (tidak dimuat dari internet), di `ui/static/fonts/`, lengkap dengan berkas lisensinya, dan hanya bobot yang dipakai. Font yang tidak lagi dipakai tema mana pun dihapus dari bundel beserta lisensinya.

### 9.5 Warna nada

Fitur khas Onsa: rona spektrum (dan elemen lain yang dipilih tema) bergeser mengikuti karakter suara yang sedang diputar. Suara terang bergeser ke rona dingin, suara berat ke rona hangat.

- Sumber data: spectral centroid dari thread analisis (§4.4), dihaluskan (misalnya EMA sekitar 1 detik) supaya pergeseran warna terasa tenang, tidak berkedip.
- Implementasi di UI: `hue-rotate` atau interpolasi warna dalam rentang yang ditentukan tema (`toneColor.range`, dalam derajat).
- Setiap tema menentukan elemen mana yang ikut bergeser. Pengguna bisa mematikan fitur ini. Mode hemat daya ikut mematikannya.

### 9.6 Aksesibilitas dan internasionalisasi

- Kontras teks terhadap latar mengikuti WCAG AA untuk teks utama.
- Semua kontrol bisa dipakai lewat keyboard dan punya fokus yang terlihat.
- String UI disimpan di kamus `id` dan `en`. Tidak boleh ada teks UI yang ditulis langsung di komponen.
- Judul, artis, dan lirik dengan aksara Jepang, Korea, atau Cina harus tampil benar.

---

## 10. Lirik (`onsa-lyrics`)

- Urutan sumber:
  1. File `.lrc` di sebelah file lagu dengan nama dasar yang sama.
  2. Lirik tertanam di file (USLT/SYLT di ID3, `LYRICS` di Vorbis, `©lyr` di MP4).
  3. **LRCLIB** (`https://lrclib.net/api/get` dengan artis, judul, album, dan durasi; bila tidak ada, pakai `/api/search`). Gratis, tanpa API key. Kirim User-Agent Onsa.
- Hasil dari internet disimpan di cache DB. Ada opsi menulis `.lrc` ke sebelah file lagu.
- Parser LRC mendukung beberapa timestamp dalam satu baris, tag `[offset:]`, dan (opsional) timing per kata `<mm:ss.xx>`.
- Tampilan: baris aktif disorot, klik baris untuk seek ke posisi itu, dan baris otomatis bergulir. Lirik tanpa timing ditampilkan sebagai teks biasa.
- Offset waktu bisa diatur per lagu (tombol ±), dan nilainya disimpan.
- Pengambilan lirik dari internet bisa dimatikan total.

---

## 11. Scrobble (`onsa-scrobble`)

- **Last.fm API 2.0**:
  - Autentikasi desktop: `auth.getToken`, lalu buka browser ke halaman otorisasi, lalu `auth.getSession`. Session key disimpan di **credential store OS** (crate `keyring`), bukan di DB atau file teks.
  - `track.updateNowPlaying` dikirim saat lagu mulai.
  - `track.scrobble` dikirim bila lagu berdurasi > 30 detik dan sudah diputar ≥ 50% durasinya atau ≥ 4 menit, mana yang lebih dulu. Timestamp yang dipakai adalah waktu mulai lagu dalam UTC.
  - Bila offline atau gagal, scrobble masuk `scrobble_queue` dan dikirim ulang dalam batch (maksimal 50 per request) saat koneksi kembali.
  - Signature `api_sig` = MD5 dari parameter yang diurutkan ditambah secret.
- **API key dan secret**: dimasukkan saat build lewat environment variable (`ONSA_LASTFM_API_KEY`, `ONSA_LASTFM_API_SECRET`) dan tidak pernah di-commit. Di pengaturan, pengguna bisa memakai key miliknya sendiri. Catat di dokumentasi bahwa secret di aplikasi open-source tidak bisa benar-benar dirahasiakan.
- Modul ini hanya mendengarkan event mesin audio (mulai, pause, resume, seek, selesai) untuk menghitung durasi yang benar-benar didengar.
- (Nanti) ListenBrainz: cukup memakai token pengguna dan endpoint submit-listens.

---

## 12. Pengujian

- **Jangan pernah meng-commit file musik berhak cipta.** Fixture audio dibuat saat tes berjalan: sinus, sweep, noise, dan hening dalam format WAV/FLAC, beserta tag hasil tulisan tes sendiri.
- Mesin audio diuji lewat **sink offline** (§3.1):
  - Gapless: dua file hasil potongan satu sinus kontinu diputar berurutan, lalu output-nya dibandingkan dengan sinus utuh. Tidak boleh ada diskontinuitas.
  - Crossfade: level di titik tengah sesuai kurva equal-power.
  - Micro-fade: tidak ada lompatan sampel saat pause atau seek.
- DSP: respons biquad di beberapa frekuensi uji sesuai perhitungan (toleransi ±0,1 dB), preamp otomatis mencegah clipping, parser AutoEQ diuji dengan contoh valid dan rusak.
- Library: scan folder fixture, scan ulang bertahap, pemantau folder (tambah, hapus, pindah), kompilasi smart playlist ke SQL, dan round-trip M3U8.
- Metadata: round-trip tulis dan baca tag per format, serta simulasi kegagalan penulisan yang harus menyisakan file asli utuh.
- Parser: LRC, progres yt-dlp (dari contoh output yang direkam), dan respons Last.fm/LRCLIB (dari contoh JSON, tanpa jaringan).
- Frontend: `svelte-check` bersih. Uji komponen utama seperlunya.
- CI (GitHub Actions): matriks `windows-latest` dan `ubuntu-latest`, menjalankan `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, `svelte-check`, dan build aplikasi.

---

## 13. Integrasi OS dan perilaku aplikasi

- **Kontrol media sistem** memakai `souvlaki`: SMTC di Windows (butuh HWND jendela Tauri) dan MPRIS di Linux (pilih backend zbus bila tersedia supaya tidak butuh libdbus). Tombol media keyboard, overlay volume/media Windows, dan widget media desktop Linux harus terhubung.
- **Tray icon**: play/pause, next, prev, tampilkan jendela, keluar. Ada opsi "tutup ke tray".
- **Single instance**: membuka file saat Onsa sudah berjalan akan mengirim file itu ke instance yang ada (putar atau tambah ke antrean).
- **Asosiasi file** "Buka dengan Onsa" dan drag-and-drop file/folder ke jendela.
- **Pulihkan keadaan** saat dibuka: antrean, lagu dan posisi terakhir (dalam keadaan pause), volume, tema, EQ, ukuran dan posisi jendela, serta mode jendela (penuh atau mini).
- **Pintasan keyboard default** (bisa diubah di M4 atau nanti):

  | Aksi | Tombol |
  |---|---|
  | Play/pause | Space |
  | Seek ±5 detik | ← / → |
  | Lagu sebelumnya/berikutnya | Ctrl+← / Ctrl+→ |
  | Volume ± | Ctrl+↑ / Ctrl+↓ |
  | Cari | Ctrl+F |
  | Mini player | Ctrl+M |
  | Now Playing | Ctrl+N |
  | Pengaturan | Ctrl+, |

- **Log** memakai `tracing`, ditulis ke file bergulir di folder log aplikasi. Ada tombol "buka folder log" di Tentang.

### 13.1 Target efisiensi

- Saat pause atau idle, penggunaan CPU mendekati nol: tidak ada polling, dan analisis serta event posisi berhenti.
- Library berisi 10.000 lagu bisa di-scroll mulus, dan pencarian terasa instan.
- Scan pertama berjalan di latar tanpa membuat UI tersendat. Lagu bisa diputar selama scan berlangsung.
- Frontend tidak menyimpan seluruh library di memori. Data diambil per halaman lewat command.

---

## 14. Keamanan dan privasi

- Semua proses eksternal dijalankan dengan array argumen, tanpa shell.
- Binary yang diunduh hanya berasal dari URL rilis resmi yang tercantum di §7.1 dan diverifikasi checksum-nya bila tersedia.
- Secret (session Last.fm) disimpan di credential store OS.
- Tidak ada telemetri. Akses jaringan hanya terjadi untuk fitur yang pengguna nyalakan: LRCLIB, Last.fm, MusicBrainz, dan unduhan binary/yt-dlp. Setiap fitur jaringan bisa dimatikan.
- CSP Tauri dibuat ketat. Frontend tidak memuat sumber daya dari internet, termasuk font.

## Status (2026-12-14)

**Pengembangan v1 utuh selesai di v1.10.0** (M19 terakhir). v1.11.0 menambah perbaikan unduhan,
artis kolaborasi, dan repeat (DECISIONS 2026-12-14); draf v1.10.0 dan v1.10.1 diganti v1.11.0.
**M20** (video 1440p/4K dan usulan dari Mix YouTube) selesai di v1.12.0. v1.13.0 menambah video layar penuh dan progres unduhan (DECISIONS 2026-12-15); v1.13.1 memperbaiki lagu hilang (DECISIONS 2026-12-15, v1.13.1). Status: **menunggu uji HP** sungguhan oleh pemilik
proyek (`docs/uji-hp.md`). Lisensi proyek: **ditahan, keputusan pemilik** (§16).

### Nanti

Sengaja ditunda; satu baris per hal, belum ada rencana.

- Lirik per kata lewat Whisper.
- Playlist otomatis / antrean yang mengisi sendiri dari saran Untukmu.
- Bingkai video per tema.
- Jendela video melayang.
- Scrobble Last.fm (M9).
- Model AI untuk mood (sekarang tanpa model, dari ciri suara dan label).
- Uji Linux di layar sungguhan (sejauh ini lewat CI dan WSLg).
- Folder pintar (§6.5) dan ekspor playlist saat keluar.
- Halaman Tentang dengan daftar lisensi pihak ketiga (sisa M12).
- Nama folder unduhan tanpa akhiran kanal ("OFFICIAL CHANNEL", "Official", "- Topic"), supaya MV dan lagu Topic satu musisi masuk satu folder.
- Hasil pencarian artis masih per kredit utuh ("A, B"); halaman Artis sudah memecahnya.
- Lirik dari subtitle: lagu berjudul huruf Latin dengan beberapa subtitle selalu memilih bahasa Inggris.
- WebM Opus gapless sampai ujung (selisih ≤ 20 ms).
- Inset bawah bilah gestur Android bila WebView HP tidak melaporkannya.
- Fitur nanti di §17.5 (recap, kenali lagu lewat mikrofon, tempo/nada, widget, terjemahan lirik, chord).
- Distribusi tambahan (Flatpak, AUR, winget), EBU R128, ListenBrainz (§16).
- `zip` 7 → 9: advisorinya (RUSTSEC-2026-0367…0548) tidak terjangkau; Onsa tidak memakai `extract()`, `ZipStreamReader`, AES, atau decoder lama, dan menolak symlink sendiri.
- SvelteKit 2 → 3: advisorinya khusus server (form action, fungsi remote, header cache prerender, `cookie`); Onsa memakai adapter statis tanpa server.
- AV1 untuk video 1440p/4K (kadang 25–30% lebih kecil dari VP9, kadang tidak). Di Linux butuh `gstreamer1.0-plugins-bad` (±140 MB, 59 paket); di Windows jalan.
- `.webm` yang hanya berisi audio dianggap video: pengambilan thumbnail gagal dan menulis satu peringatan di log, tanpa akibat lain.
- Berkas yang dipindah atau diganti nama saat Onsa tertutup: scan ulang penuh tidak mencocokkannya dengan baris lamanya (pemantau mencocokkan, scan penuh tidak), jadi lagu lama jadi hilang dan berkas di tempat baru masuk sebagai lagu baru tanpa riwayat.
- `tracks.id` tanpa `AUTOINCREMENT`: id lagu yang dihapus bisa dipakai lagi. Jalur yang diketahui sudah dijaga (tanda selera, sinkron HP); mengubahnya butuh membangun ulang tabel `tracks` (DECISIONS v1.13.1).
- Lirik: sorot per kata (karaoke), dari subtitle yang warnanya bergeser per kata atau LRC bertanda waktu per kata. v1.13.1 hanya menggabungkan baris kembarnya.
- Lirik: posisi U+200B di dalam baris karaoke YouTube menandai sampai mana lagu sudah dinyanyikan, jadi bisa dipakai untuk sorot per suku kata. Datanya ada di contoh ALiCE&u dan Sing Out (Ayunda Risu), hampir tidak ada di MIR//or. v1.13.1 membuang tanda itu saat menggabungkan baris.
- Lirik: konversi subtitle unduhan baru (sejak v1.13.1) membuang U+200B, jadi data waktu per suku kata dari karaoke YouTube ikut hilang di berkas `.lrc` baru. Kalau sorot per suku kata dibuat, waktunya perlu disimpan terpisah (misalnya tanda waktu per kata di LRC atau berkas tersendiri) sebelum tanda itu dibuang.

---

## 15. Milestone

Kerjakan berurutan. Milestone berikutnya dimulai setelah **kriteria selesai** milestone sebelumnya terpenuhi dan dilaporkan di `docs/PROGRESS.md`.

Urutannya pernah diubah dua kali, atas keputusan pemilik proyek. Alasannya beserta utang yang timbul ada di `docs/DECISIONS.md`.

**2026-09-18**: sesudah M7a, yang dikerjakan adalah sebagian M10 (pengambil binary dan yt-dlp) lalu M8, dan M9 dilewati.

**2026-09-25**: sesudah v1 terbit, pekerjaannya dikelompokkan per rilis dan bukan lagi per nomor milestone berurutan. Garisnya:

| Rilis | Isinya |
|---|---|
| v1.1 | Bantuan di dalam aplikasi (selesai) |
| v1.2 | Paket untuk tester (selesai) |
| v1.3 "Rapi" | v1.3-a pemilihan fpcalc (selesai), v1.3-b dokumen dan pemeriksaan lisensi (selesai), v1.3-c dan v1.3-d perbaikan dari pengujian (selesai), **M13** (selesai di Windows; sisi Linux lewat CI), **M14** (selesai di Windows; sisi Linux lewat CI) |
| v1.4 "Unduhan penuh" | **M10b** (termasuk unduhan otomatis fpcalc), **M15**, dan paket Linux (AppImage dan deb) yang dibangun CI — sebagian M12 (selesai, `v1.4.0`) |
| v1.4.1 | **Sisa M10b**: antrean unduhan disimpan di DB, dan pertanyaan apakah folder output di luar library mau ditambahkan (§7.3) — beserta folder output yang bisa dipilih. Dikerjakan sebelum M16 (selesai, `v1.4.1`) |
| v1.5 "Tampilan" | **M16** |
| v1.6 "Lirik & metadata" | **M17** dan **M7b** |
| v1.7 "Video" | **M11** (decoder Opus lebih dulu), lalu **M18** |

**2026-12-04** (keputusan pemilik proyek, arah §17): sebelum v1.6 dikerjakan **I0–I3** dari `docs/RENCANA-INTI.md` (memindahkan inti ke `onsa-core` tanpa mengubah perilaku desktop), lalu **M17** (termasuk batch lirik, yang ditulis di `onsa-core`), lalu **I4–I6**. **M7b dikerjakan sesudah I6.** Aturan umumnya: fitur yang menyentuh kode yang akan dipindah ke `onsa-core` dikerjakan sesudah kode itu dipindah. Milestone Android sendiri ditulis di sini setelah I6.

M9 (scrobble) tetap dilewati dan belum punya tanggal. Sisa M12 — halaman Tentang beserta daftar lisensi pihak ketiga, dan lisensi proyek — menunggu keputusan pemilik proyek (§16). Ikon final sudah ada (2026-10-24, §16).

Laporan dari tester tidak menjadi gerbang bagi rilis mana pun: laporan yang datang masuk ke rilis patch berikutnya (v1.x.y).

### M0. Kerangka proyek
Workspace Cargo sesuai §2, Tauri 2 + SvelteKit berjalan di Windows dan Linux, CI sesuai §12, dan pemuat tema (stub) yang sudah membaca satu tema bawaan.
**Selesai bila:** jendela kosong bertema terbuka di kedua OS, dan CI hijau.

### M1. Mesin audio inti (tanpa UI)
Decode (§3.2 kecuali Opus), resample, output cpal, sink offline, antrean, gapless, crossfade, micro-fade, seek, pemulihan saat perangkat berubah, dan `onsa-cli` (`play`, `queue`, `devices`, `render-wav`).
**Selesai bila:** `onsa-cli` memutar daftar file secara gapless di kedua OS, dan tes gapless, crossfade, serta micro-fade (§12) lulus.

### M2. Rantai DSP
ReplayGain, EQ (grafis dan parametrik), preamp otomatis, import/export AutoEQ, limiter, volume, dither, parameter lock-free dengan smoothing, dan tap analisis (spektrum, meter, centroid). Semua bisa dikendalikan dari `onsa-cli`.
**Selesai bila:** tes DSP (§12) lulus, dan mengubah EQ saat lagu berjalan tidak menimbulkan glitch atau klik.

### M3. Library
Skema DB dan migrasi, scanner, pemantau folder, cache cover, FTS, statistik dan riwayat putar.
**Selesai bila:** tes library lulus, dan scan ulang folder yang tidak berubah selesai jauh lebih cepat daripada scan pertama.

### M4. UI dasar dan integrasi OS
Command dan event Tauri, layar pertama, sidebar dan tampilan library (virtual list), transport, strip jalur sinyal, panel antrean, Now Playing, pengaturan (Output & Kualitas, DSP & EQ, Library, Tampilan), sistem tema lengkap dengan **tiga tema bawaan**, mini player, sleep timer, kontrol media OS, tray, single instance, pintasan, pemulihan keadaan, dan i18n id/en.
**Selesai bila:** seluruh alur dari pilih folder, scan, jelajah, putar, atur EQ, sampai ganti tema bisa dilakukan tanpa CLI di kedua OS, dan ketiga tema sesuai `palet-preview.html`.

### M5. Visualizer, meter, warna nada
Visualizer spektrum dan meter dengan varian per tema (segmen, batang, jarum VU), warna nada, dan perilaku di mode hemat daya.
**Selesai bila:** saat visualizer disembunyikan atau aplikasi di-minimize, tap analisis berhenti (terverifikasi lewat log atau tes), dan warna nada bisa dinyalakan dan dimatikan.

### M6. Playlist
Playlist manual, smart playlist beserta editor aturannya, simpan antrean sebagai playlist, dan import/export M3U8.
**Selesai bila:** tes smart playlist dan M3U8 lulus, dan smart playlist ikut berubah saat library berubah.

### M7. Metadata
Editor tag satuan dan massal, cover, `overrides` dengan aksi "tulis ke file", penulisan aman, rename berdasarkan pola dengan pratinjau, lalu MusicBrainz (opsional).
**Selesai bila:** tes metadata lulus, termasuk simulasi kegagalan penulisan.

Dibelah atas keputusan pemilik proyek (2026-09-18): **M7a** (edit massal, penulisan aman, rename, pengaman, dan pencarian online) selesai; **M7b** (hapus/ekspor sampul, menanam sampul ke berkas beserta aturan 1200 px, "(beragam)", dan tiga field yang belum bisa di-override) dikerjakan setelah M10 penuh; **editor tag satuan pindah ke M8**, karena lirik salah satu field di dalamnya.

### M8. Lirik
Tiga sumber lirik, cache, parser LRC, tampilan sinkron, klik untuk seek, offset per lagu, dan **editor tag satuan** (pindahan dari M7).
**Selesai bila:** lirik `.lrc` lokal dan lirik dari LRCLIB tampil sinkron, dan offset tersimpan.

### M9. Scrobble
Autentikasi Last.fm, now playing, aturan scrobble, antrean offline, dan keyring.
**Selesai bila:** scrobble tercatat di akun Last.fm penguji, dan scrobble saat offline terkirim setelah koneksi kembali.

### M10. Downloader
Pengelolaan binary (persetujuan, checksum, update, opsi program sistem), pratinjau URL/playlist, pilihan format, antrean unduhan paralel, progres, batal, dan impor otomatis ke library.
**Selesai bila:** URL satu video dan satu playlist bisa diunduh sampai muncul di library di kedua OS, tidak ada jendela konsol di Windows, dan tombol batal menghentikan semua proses turunan.

Dikerjakan lebih awal dan dibelah atas keputusan pemilik proyek (2026-09-18): **M10a** = pengambil binary berkas tunggal (unduh + checksum) dengan yt-dlp sebagai konsumen pertama, integrasi yt-dlp, dan halaman Unduhan beserta persetujuan §7.1. **M10b** = Deno dan ffmpeg (yang butuh pembongkar arsip), antrean paralel, dan sisanya. Urutan barunya: M7a → M10a → M8 → M10b.

**Sisa M10b** (keputusan pemilik proyek 2026-10-05): antrean unduhan yang disimpan di DB dan pertanyaan folder output di luar library (§7.3) tidak masuk v1.4.0. Keduanya dikerjakan di **v1.4.1**, sebelum M16. Sampai itu, antrean hanya ada di memori: unduhan yang belum selesai hilang bila Onsa ditutup, dan hasil unduhan selalu masuk `Unduhan` di dalam folder library pertama.

### M11. Kualitas lanjutan
Decoder Opus (lalu ubah prioritas format downloader), exclusive mode WASAPI, dan penyempurnaan mode hemat daya.
**Selesai bila:** file Opus hasil yt-dlp bisa diputar dengan gapless, dan exclusive mode bisa dinyalakan dan dimatikan tanpa crash.

### M12. Rilis
Bundling installer (Windows: NSIS/MSI; Linux: AppImage dan deb), ikon final, halaman Tentang beserta daftar lisensi pihak ketiga, dan README.
**Selesai bila:** installer terpasang dan berjalan di mesin bersih untuk kedua OS.

Sebagian sudah jalan sejak v1.2: berkas pemasang Windows dibangun dan diterbitkan CI dari tag versi. Paket Linux (AppImage dan deb) menyusul di v1.4. Sisanya menunggu §16.

### M13. Pengelolaan folder sumber
Folder library bisa dilepas, dipindahkan, dan dipersempit; berkas di disk bisa dipindah dan dihapus dari dalam Onsa.

- **"Berhenti memakai folder ini"**: foldernya keluar dari library beserta lagunya. Berkas di disk tidak disentuh sama sekali.
- **"Folder ini pindah tempat"** (huruf drive berubah, folder dipindahkan, atau disk yang sama dipasang di jalur lain): lagunya dikenali sebagai lagu yang sama, dan riwayat putar, keanggotaan playlist, serta editan yang belum ditulis ke berkas ikut pindah bersamanya.
- **Mengecualikan subfolder dari pemindaian**, untuk folder sampel, berkas kerja, atau apa pun yang bukan musik yang mau didengarkan.
- **Memindah dan menghapus berkas sungguhan di disk.** Menghapus berarti ke Recycle Bin (Windows) atau Trash (Linux), **tidak pernah permanen**. Pemindahan melewati pratinjau, ringkasan, dan riwayat yang bisa dibatalkan, persis seperti penulisan tag (§8).

**Selesai bila:** di kedua OS — sebuah folder dilepas dan lagunya hilang dari library sementara berkasnya masih ada di disk; folder yang sama dipasang kembali dari jalur yang berbeda dan jumlah putar, playlist, serta editan yang belum ditulis tetap menempel pada lagu yang sama, bukan menjadi lagu baru; subfolder yang dikecualikan tidak muncul lagi sesudah pindai ulang; satu berkas yang dihapus dari dalam Onsa benar-benar ada di Recycle Bin atau Trash dan bisa dikembalikan dari sana; dan satu pemindahan yang dibatalkan lewat Riwayat mengembalikan berkasnya ke tempat semula.

### M14. Panel Sedang diputar
Tiap panel di layar Sedang diputar — lirik, visualizer, dan panel lain yang ada di sana — bisa dinyalakan dan dimatikan sendiri-sendiri, dan pilihannya tersimpan.

Aturan M5 tetap berlaku: tap analisis berhenti saat visualizer disembunyikan.

**Selesai bila:** di kedua OS — tiap panel bisa dimatikan dan dinyalakan lagi, keadaannya sama sesudah Onsa ditutup dan dibuka kembali, dan dengan visualizer disembunyikan tap analisis berhenti (terverifikasi lewat log atau tes, seperti di M5).

### M15. Daftar sumber unduhan di Bantuan
Halaman Bantuan memuat daftar situs yang bisa diunduh, **diambil dari yt-dlp yang terpasang** (`--list-extractors`), bukan ditulis tangan.

- Bisa dicari, dan sumber musik yang umum ditaruh di atas.
- Kalimatnya jujur: ada di daftar tidak selalu berarti berhasil. Sebagian butuh masuk akun, sebagian sedang rusak, dan daftar ini hanya mengatakan yt-dlp mengenal namanya.
- Bila yt-dlp belum terpasang, halaman itu mengatakannya dan menunjuk ke halaman Unduhan, bukan menampilkan daftar kosong.

**Selesai bila:** di kedua OS — daftarnya terisi dari yt-dlp yang benar-benar terpasang (isinya ikut berubah bila yt-dlp diganti versi, karena tidak ada daftar tetap di dalam kode), pencarian menyaringnya, dan di mesin tanpa yt-dlp halaman itu mengatakannya serta menunjuk ke halaman Unduhan.

### M16. Tampilan: skema tema baru, keenam tema dirombak, preset layout
**Preset layout adalah sumbu terpisah dari tema**: tema mengatur rupa, preset layout mengatur susunan. Keduanya dipilih sendiri-sendiri dan tiap gabungan harus bisa dipakai.

- Layout terinspirasi pola yang sudah dikenal dari aplikasi streaming (sidebar + grid sampul + bar pemutar; layar penuh sampul atau video + lirik), **tanpa meniru rupa aplikasi tertentu**.
- Skema tema diperluas di luar warna: huruf (yang dibundel, §9), material permukaan, bingkai dan bevel, gaya meter dan visualizer, animasi, teks hiasan, dan layout khas tema itu (§9.3).
- **Tiap tema butuh dokumen konsep yang disetujui pemilik proyek sebelum dikerjakan.** Keenamnya disetujui sekaligus pada 2026-10-10: `docs/design/konsep-tema.md`.
- **Tiga preset standar** yang wajib bisa dipakai bersama **setiap** tema:
  - **Klasik**: susunan Onsa sekarang (sidebar, konten, panel kanan, transport, strip jalur sinyal; §9.2).
  - **Galeri**: sidebar, grid sampul untuk library, bar pemutar di bawah.
  - **Layar penuh**: sampul atau visual besar dengan lirik, kontrol minimum.
- **Layout khas** tiap tema (§9.3 lapis 8, §9.4) menjadi bawaan saat tema itu dipilih, dan hanya tersedia untuk temanya. Di preset standar, tema tetap tampil dengan rupanya (warna, font, material) tapi tanpa susunan khasnya — misalnya Laut Dalam di Klasik memakai progress bar horizontal biasa berwarna laut, bukan skala kedalaman.
- `docs/design/palet-preview.html` boleh dihapus sesudah tema baru selesai.

**Selesai bila:** di kedua OS —
1. Keenam tema tampil sesuai `docs/design/konsep-tema.md` dan berkas referensinya, di layout khasnya masing-masing; tangkapan layar tiap tema dinilai pemilik proyek.
2. Tiap tema bisa dipakai di ketiga preset standar dan sebaliknya: 18 susunan preset standar ditambah 6 layout khas, semuanya lolos pemeriksa tata letak yang sudah ada (tidak ada tumpang tindih, tidak ada gulir ke samping, tidak ada teks terpotong tanpa elipsis).
3. Teks utama lolos WCAG AA di keenam tema; lirik tidak aktif dan label minimal 3:1. Warna yang gagal digelapkan atau diterangkan, dan angkanya dilaporkan.
4. Warna nada lolos kriteria yang sudah dijaga tes (CIEDE2000 dan beda rona), dengan ujung-ujung usulan dokumen konsep; ujung yang gagal diganti dan dilaporkan.
5. Semua dekorasi yang bergerak berhenti di mode hemat daya dan saat gerak dikurangi, dan tidak ada yang berkedip lebih dari sekali per detik.
6. Tidak ada font yang dimuat dari internet; semuanya dibundel dengan lisensinya.
7. Pilihan tema lama yang tersimpan berpindah sesuai pemetaan §9.4.
8. Tidak ada tombol palsu di layout mana pun.
9. Berkas tema buatan pengguna dari skema lama tetap terbaca atau ditolak dengan alasan yang jelas di halaman Tampilan (§9.3).

### M17. Lirik lanjutan
Dikerjakan sesudah I3 di `docs/RENCANA-INTI.md` (keputusan pemilik proyek 2026-12-04).

- **Batch lirik** (fitur wajib §17.4; menggantikan "ambil lirik massal untuk satu album atau playlist"):
  - Pilih banyak lagu, satu folder, atau seluruh library, lalu **"Cari lirik semua"**.
  - Lagu yang sudah punya lirik dilewati.
  - Urutan sumber sama dengan §10: `.lrc` di sebelah lagu → lirik tertanam → LRCLIB. LRCLIB hanya ditanya bila pengambilan lirik dari internet dinyalakan (§10, §14).
  - Disimpan otomatis dengan cara simpan yang sudah ada: cache lirik di DB, ditambah `.lrc` di sebelah lagu bila pengaturan itu menyala.
  - Jalan di background dengan progres, bisa dihentikan, dan aman bila aplikasi ditutup di tengah jalan: lagu yang sudah selesai tetap tersimpan, dan sisanya bisa dilanjutkan.
  - Laporan akhir berisi tiga kelompok beserta daftar lagunya: dapat lirik sinkron, hanya teks biasa, tidak ketemu.
  - Logikanya ditulis di **`onsa-core`**, bukan di `src-tauri`, supaya nanti juga jalan di Android.
  - Nanti, bukan di M17: lagu yang tidak ketemu diproses Whisper (§17.5).
- **Tempel teks lirik**, lalu dirapikan otomatis: label bagian (`[Verse 1]`, `[Chorus]`), baris iklan, nama kontributor, dan sampah sejenis dibuang.
- **Editor ketuk-untuk-sinkron**: teks polos diubah menjadi lirik bersinkron dengan mengetuk mengikuti lagunya.
- Tanpa Genius, dan **tanpa membongkar halaman web mana pun**.

**Selesai bila:** di kedua OS — batch lirik untuk satu folder berjalan di background, melewati lagu yang sudah berlirik, bisa dihentikan, berlanjut dengan benar sesudah Onsa ditutup dan dibuka di tengah jalan, dan laporannya membagi lagu menjadi sinkron / teks biasa / tidak ketemu; teks yang ditempel keluar bersih dari label bagian dan baris iklan, dan satu lagu yang liriknya polos disinkronkan lewat editor ketuk lalu tampil bergerak mengikuti lagunya.

### M18. Video
Pemutaran video musik lokal dan unduhan video lewat yt-dlp.

- **Audionya diputar mesin Onsa**, bukan webview: ia melewati jalur DSP dan muncul di strip jalur sinyal seperti audio lain.
- Videonya dibisukan di webview, dan gambarnya disinkronkan ke jam mesin audio.
- Format unduhan dipilih yang **terbukti bisa diputar webview di Windows dan Linux**. Codec yang tersedia di webkit2gtk bergantung pada plugin GStreamer yang terpasang; apa yang dibutuhkan ditulis di README.
- Bergantung pada M10b (ffmpeg) dan M11 (Opus).

Keputusan pemilik proyek 2026-12-12 (rincian dan hasil uji awal di `docs/DECISIONS.md`):

- **Penyimpanan**: hasil unduhan = lagu audio + video pendamping tanpa audio di sebelahnya (`<nama>.video.webm`). MV lokal yang sudah berisi audio (`.mp4`, `.m4v`, `.webm`, `.mkv`) diputar dari berkasnya sendiri.
- **Pengunduh**: per unduhan "Audio" (bawaan) atau "Audio + video". Video VP9 maksimal 1080p, H.264 sebagai cadangan. VP9 terbukti jalan di WebView2 dan di WebKitGTK dengan paket bawaannya; H.264 di Linux butuh `gstreamer1.0-libav`.
- **Thumbnail 16:9** disimpan terpisah dari sampul (`<nama>.thumb.jpg`): dari yt-dlp saat unduh, atau satu frame di ±30% durasi lewat ffmpeg untuk MV lokal. Sampul persegi tetap dipakai untuk tag dan halaman album. Thumbnail ikut sinkron ke HP; video pendamping tidak.
- **"Unduh video"** untuk lagu lama yang punya URL sumber, satu atau banyak sekaligus, tanpa mengunduh ulang audionya. Lagu tanpa URL sumber dilewati beserta alasannya.
- **Grid**: mode "Daftar | Grid" di halaman lagu, di semua preset; Galeri membukanya sebagai Grid. Kotak 16:9.
- **Preview bisu**: dari berkas lokal, mulai di 30% durasi, berulang 8 detik; desktop sesudah kursor diam 600 ms, HP dengan tekan lama. Tidak ada yang berputar sendiri saat menggulir. Satu preview sekaligus, dan mati di mode hemat daya dan saat gerak dikurangi.
- **Pemutaran**: video menggantikan sampul di Sedang diputar dan di Layar penuh, di tempat yang disediakan tiap susunan untuk sampul. Tidak ada jendela terpisah (jendela melayang tetap §17.5). Di bit-perfect dan eksklusif video tetap tampil, karena webview hanya menggambar.

**Selesai bila:** di kedua OS — satu berkas video musik lokal dan satu hasil unduhan video diputar dengan audionya lewat mesin Onsa (terlihat di strip jalur sinyal), gambar dan suaranya tetap sinkron sesudah seek dan jeda, tidak ada suara ganda dari webview, dan yang dibutuhkan Linux tertulis di README.

### M19. Selera & mood (offline)

Keputusan pemilik proyek 2026-12-12 (DECISIONS). Dikerjakan sesudah pemilik proyek bilang lanjut.

- **Sinyal**: jumlah putar dan skip, rating, terakhir diputar, jam dan hari diputar, diputar sampai habis atau tidak, lagu yang sering diputar berurutan, lagu baru, genre dan artis, dan ciri suara. Skip disimpan sebagai riwayat bertanggal.
- **Ciri suara**: tempo, energi/kekerasan, terang-gelap (spectral centroid), dan dinamika, dari beberapa potongan per lagu, dianalisis di latar dengan prioritas rendah dan berhenti saat hemat daya. Tanpa model AI. Rinciannya (tiga potongan 30 detik, kerja ±25% waktu, versi ukuran) di DECISIONS 2026-12-13.
- **Mood**: analisis menaruh lagu di peta ("tenang ↔ bersemangat", "gelap ↔ terang"); kelompok diberi nama netral dari petanya ("Tenang · gelap") sampai pendengar memberi label, lalu Onsa menyarankan label yang sama untuk lagu yang mirip dan belajar dari koreksi.
- **Tampil**: halaman **Untukmu** (baris "Jam segini biasanya", "Favorit yang lama tak didengar", "Baru dan belum diputar", satu baris per mood) dan **"Lanjutkan dari lagu ini"** di menu lagu. Setiap saran diberi alasan singkat. Halaman tampil sejak awal, dengan catatan bahwa sarannya makin akurat.
- **HP**: ciri suara dianalisis di laptop dan ikut sinkron per lagu; penilaian saran dihitung di tiap perangkat; riwayat putar dan skip dikirim dua arah sebagai selisih; lagu yang hanya ada di HP dianalisis di HP saat mengisi daya.
- **Koreksi**: "jangan sarankan lagu ini", "jangan sarankan artis ini", "bukan mood ini"; semuanya bisa dibatalkan di daftar "Yang disembunyikan" dan ikut sinkron (yang terakhir diubah menang).

**Selesai bila:** analisis berjalan di latar tanpa mengganggu pemutaran dan bisa dilanjutkan; halaman Untukmu dan "Lanjutkan dari lagu ini" memberi saran beralasan sejak library baru; koreksi dihormati di laptop dan HP sesudah sinkron.

### M20. Kualitas video dan Mix YouTube

Keputusan pemilik proyek 2026-12-14; rinciannya (keputusan 1–12) di DECISIONS 2026-12-14 "M20".

- **Kualitas video**: pilihan per unduhan "Tinggi (≤1440p)" dan "Maksimal (4K)"; bawaan tetap 1080p (VP9). Sebelum dibuat: ukur ukuran unduhan 4K sungguhan, dan cek apakah AV1 bisa diputar di WebKitGTK (Linux).
- **Mix YouTube**: daftar usulan lagu untuk diunduh, diambil dari Mix YouTube (`watch?v=<id>&list=RD<id>`, tanpa login) lagu favorit pendengar menurut data M19, paling banyak 25 per lagu. Hanya untuk lagu yang punya URL sumber. Di bawah sakelar internet yang **bawaannya mati**. **Tidak** dicampur ke halaman Untukmu (yang tetap offline).
- Risiko yang sudah diketahui (uji 2026-12-14): tanpa batas yt-dlp terus menarik daftar (5486 entri dalam 41 detik), judul datang dalam bahasa Inggris, isi bisa video non-musik, dan YouTube bisa mengubah atau membatasinya.

**Selesai bila:** dua pilihan kualitas baru mengunduh resolusi yang dijanjikan dan ukurannya tertulis di layar sebelum mengunduh; daftar Mix muncul hanya saat sakelarnya dinyalakan, berisi paling banyak 25 lagu per lagu favorit, dan tidak ada permintaan ke YouTube saat sakelarnya mati.

### Rencana v1.14.0: cegah unduhan ganda

Keputusan pemilik proyek 2026-12-15; dinaikkan dari daftar Nanti. **Dikerjakan 2026-12-15** (PROGRESS v1.14.0). Temuan awalnya di DECISIONS 2026-12-15 · v1.13.1 ("Unduhan ganda").

- **Kolom ID sumber di `tracks`** (migrasi berversi, tanpa membangun ulang tabel), diisi untuk setiap unduhan baru. Juga menggantikan pembacaan `[id]` dari nama berkas di usulan Mix, supaya lagu yang namanya diubah (Rapikan, pola nama) tidak diusulkan lagi.
- **Isi-ulang satu kali untuk lagu lama**: ID diambil dari `[id]` di nama berkas atau dari URL sumber di tag (comment/PURL). Berjalan di latar, dan bisa dilanjutkan kalau terputus (aplikasi ditutup di tengah jalan).
- Sebelum mengunduh: ambil daftar isi playlist saja (ID, judul, durasi; `yt-dlp -J --flat-playlist`). Cocokkan dengan database library, tanpa memindai ulang disk.
- ID sama dan berkasnya masih ada: dilewati otomatis, berlabel "sudah punya".
- Judul mirip dan durasi selisih paling banyak 2 detik: berlabel "mungkin sudah punya"; pengguna memilih lewat centang. Bagian ini bisa dimatikan di pengaturan.
- Lagu berstatus hilang tidak dihitung sudah punya. Kalau diunduh lagi, catatan lamanya dipakai (riwayat dan playlist ikut), tidak membuat entri baru.
- Ringkasan sebelum mulai: "N baru, N sudah punya, N mungkin sama", dengan pilihan "Tetap unduh semua".

**Selesai bila:** tes lolos untuk ID sama, judul mirip, versi live atau cover (tidak dianggap sama), dan lagu hilang yang diunduh ulang (memakai barisnya yang lama); isi-ulang yang diputus di tengah jalan selesai saat dijalankan lagi tanpa mengulang dari awal.

### Usulan: aplikasi Android (ditulis 2026-12-06, menunggu keputusan urutan)

Ditulis sesudah I6 (`docs/RENCANA-INTI.md`), seperti diminta keputusan 2026-12-04. **Ini usulan.** Belum ada yang dikerjakan, dan nomornya sementara (A1–A7). Nomor M dan tempatnya di garis rilis diberikan pemilik proyek saat urutannya diputuskan. Yang sudah ada sebagai dasar: `onsa-audio`, `onsa-library`, `onsa-lyrics`, dan `onsa-core` lolos `cargo check` untuk `aarch64-linux-android` di CI, dan yang khusus desktop di `src-tauri` ada di balik `cfg(desktop)` (I5).

Untuk semua milestone A berlaku syarat yang sama dengan I0–I6: perilaku desktop tidak berubah kecuali milestone itu menyebutnya, tes patokan menjaga command dan event desktop, dan CI desktop tetap hijau.

#### A1. Shell Android yang terkompilasi
Membuat `src-tauri` bisa dibangun untuk Android, tanpa fitur baru.

- `tauri android init`, minimum Android 10 (API 29), satu target `aarch64` dulu.
- **Syarat WebView** (keputusan pemilik proyek 2026-12-07): Android 10+ dengan Android System WebView **111 atau lebih baru**, yang diperbarui lewat Play Store. Antarmuka memakai `color-mix()` (Chrome 111) dan dibangun Vite dengan target `chrome111`; container query dan `:has()` butuh 105, `?.` dan `??` butuh 80. WebView yang lebih tua mendapat halaman pesan "Perbarui Android System WebView di Play Store" (`ui/static/webview-check.js`), bukan layar kosong.
- **Membereskan `online.rs` untuk `cfg(mobile)`**: bagian MusicBrainz dan Cover Art Archive (status, mulai, sampul) dipakai bersama. Command `program_*`, `Fpcalc`, dan semua yang memakai `onsa-downloader` pindah ke `desktop/`. Di HP, `onsa_core::acoustid::Fingerprinter` diisi implementasi "tidak ada fingerprinter", jadi pencocokan berjalan lewat tag dan nama berkas saja (sampai §17.5 mengganti fpcalc dengan `rusty-chromaprint`).
- Dependensi yang hanya untuk desktop (`onsa-downloader`, souvlaki, `tauri-plugin-single-instance`) dipindah ke tabel `[target.'cfg(not(target_os = "android"))'.dependencies]`, dan pemakaiannya diberi `cfg`.
- Folder data aplikasi dipakai sebagai satu-satunya folder library (§17.4, keputusan 2026-12-04 no. 4). Pemilih folder disembunyikan di HP.
- CI: job yang membangun APK debug (tanpa tanda tangan rilis) dan menjalankan `cargo clippy --target aarch64-linux-android -p onsa`.

**Selesai bila:** APK debug terbangun di CI, terbuka di emulator Android 10 dan Android 14, dan sebuah WAV yang diletakkan di folder aplikasi terpindai lalu terputar; build desktop tidak berubah (tes patokan lulus tanpa diperbarui).

#### A2. Susunan HP
- Preset layout baru **HP** sebagai data (§9.3), dipilih otomatis di layar sempit: satu kolom, bar pemutar di bawah, Sedang diputar layar penuh.
- Hover diganti tekan lama, dan target sentuh minimal 48 dp.
- Pemeriksa tata letak diperluas ke ukuran 360×800 dan 412×915, untuk keenam tema.

**Selesai bila:** semua halaman bisa dipakai dengan jari di 360×800 untuk keenam tema, pemeriksa tata letak 0 temuan, dan tidak ada fitur desktop yang tampil sebagai tombol mati di HP.

#### A3. Background, layar kunci, dan notifikasi
- Plugin Tauri berbahasa Kotlin: *foreground service* dan `MediaSession`, kontrol di notifikasi dan layar kunci, *audio focus* (panggilan masuk menjeda), dan headset dicabut menjeda.
- Baris lirik yang sedang dinyanyikan tampil di notifikasi (§17.4). Kalau Android tidak memberi tempat resmi, ini dicatat sebagai batas (RENCANA-INTI §2c no. 4).

**Selesai bila:** di HP sungguhan (bukan hanya emulator) — musik tetap jalan 30 menit dengan layar mati, kontrol di layar kunci dan headset bekerja, panggilan masuk menjeda lalu melanjutkan, dan merek HP yang diuji dicatat di PROGRESS.

#### A4. Sinkron HP–laptop (§17.3)
- Pasangan perangkat lewat kode QR, lewat Wi-Fi lokal, tanpa server.
- Yang disinkron: berkas lagu, thumbnail, lirik, playlist, dan statistik dengar. Laptop yang mengunduh; HP hanya menerima.
- **Keputusan pemilik proyek (2026-12-08)**:
  - Protokol: HTTP lokal tanpa enkripsi; setiap permintaan ditandatangani HMAC-SHA256 dengan kunci hasil pairing, jadi perangkat yang belum dipasangkan ditolak.
  - Statistik dua arah. Jumlah putar dijumlah: HP mengirim selisih sejak sinkron terakhir, bukan total, supaya tidak dobel. Rating memakai yang terakhir diubah, dan "terakhir diputar" memakai tanggal paling baru.
  - Laptop adalah sumber. Lagu yang dihapus di laptop dihapus dari HP pada sinkron berikutnya; menghapus di HP hanya berlaku di HP. Kalau satu sinkron akan menghapus lebih dari 20 lagu atau lebih dari 10% lagu dari laptop, HP bertanya dulu, karena folder library yang tidak terbaca terlihat persis seperti itu.
  - Pairing lewat kode 6 digit dan alamat laptop (ditemukan otomatis di Wi-Fi yang sama, atau diketik). Kode QR beserta pemindai kamera di HP menjadi milestone tersendiri nanti.
  - **Pairing QR** (keputusan pemilik proyek 2026-12-12): laptop menampilkan QR berisi alamat, kode pairing, dan rahasia acak sekali pakai; HP memindainya dengan CameraX + ZXing (tanpa pustaka Google). Kunci pasangan diturunkan dari rahasia itu di kedua sisi, jadi tidak lewat Wi-Fi. Jalur kode manual tetap ada.

**Selesai bila:** HP yang baru dipasangkan menerima satu folder berisi 100 lagu beserta sampul dan liriknya; perubahan di laptop (lagu baru, playlist diubah) sampai ke HP pada sinkron berikutnya tanpa mengirim ulang yang sudah ada; sinkron yang terputus di tengah bisa dilanjutkan; dan perangkat yang belum dipasangkan ditolak.

#### A4b. Statistik dengar (keputusan pemilik proyek 2026-12-08)
Sebelum A7. Aplikasi mencatat sendiri jumlah putar, terakhir diputar, dan rating, di desktop dan di HP, supaya sinkron statistik A4 punya angka untuk dikirim.

- Lagu dihitung diputar kalau **didengar** minimal 50% durasinya atau 4 menit, mana yang lebih dulu. Lompatan (seek) tidak dihitung sebagai mendengar. Satu kali diputar dihitung satu kali.
- Rating 0–5 diberikan di editor lagu, yang juga menampilkan jumlah putar dan terakhir diputar.
- **Skip** (keputusan pemilik proyek 2026-12-12): lagu dihitung dilewati bila pendengar pindah sendiri ke lagu lain (Berikutnya, atau memilih lagu lain) sebelum lagu itu terhitung diputar. Stop, Sebelumnya, antrean habis, timer tidur, dan menutup aplikasi tidak dihitung. Ikut sinkron sebagai selisih.

**Selesai bila:** di emulator, lagu yang diputar di HP dan diberi rating di HP muncul dengan angka yang sama di laptop sesudah sinkron, dan sebaliknya; sinkron ulang tidak menggandakan jumlah putar; rating yang terakhir diubah yang menang.

#### A5. Membaca folder musik di HP (§17.4)
- Membaca musik lewat `MediaStore` atau folder yang dipilih pengguna (alamat `content://`), dengan izin yang diminta saat dibutuhkan.
- Pemindai `onsa-library` mendapat sumber berkas kedua di samping `PathBuf`. Penulisan tag, ganti nama, dan hapus berkas mati untuk lagu dari sumber ini sampai ada keputusan lain.

**Selesai bila:** lagu di folder Musik HP muncul di library tanpa sinkron, lagu baru terdeteksi saat Onsa dibuka, dan izin yang ditolak menampilkan penjelasan tanpa membuat aplikasi macet.

- **Video musik dari HP** (keputusan pemilik proyek 2026-12-12): video di `Music/` dan `Download/` dibaca lewat MediaStore video dengan aturan yang sama (hanya dibaca, tampil sekali bila sama dengan kiriman laptop). Pendengar bisa menambah folder lain. Thumbnail diambil dari satu frame di 30% durasi dengan pengambil frame bawaan Android.

#### A6. DAC USB bit-perfect (Android 14 ke atas)
- Lewat API Android untuk keluaran USB tanpa pencampuran (Kotlin). ~~Di Android yang lebih tua, pilihannya tidak tampil.~~ Diubah pemilik proyek 2026-12-10: pilihannya tampil di semua HP; di Android yang lebih tua atau tanpa DAC, lagu tetap diputar 24/32-bit dan strip menyebut alasannya.

**Selesai bila:** dengan DAC USB di Android 14, strip jalur sinyal menyebut bit-perfect untuk berkas 24/96, dan sample rate perangkat mengikuti lagu; di Android 13 strip menyebut "Bukan bit-perfect" beserta alasannya.

#### A7. Rilis Android
- APK rilis bertanda tangan. Kunci tanda tangan disimpan di secret CI, tidak pernah di repo. Distribusinya (unduhan langsung di halaman rilis, F-Droid, atau Play Store) diputuskan pemilik proyek (§16).

**Selesai bila:** APK rilis dari tag versi terpasang di HP bersih (Android 10 dan 14), dan memperbarui ke versi berikutnya tidak menghapus library.

**Urutan yang disarankan**: A1 → A2 → A3, lalu A4 (pembeda utama §17.3) → A4b → A7, lalu A5 dan A6. A1–A3 menghasilkan pemutar HP yang bisa dipakai dengan lagu yang disalin ke folder aplikasi. Tanpa A4, lagu di HP hanya datang lewat salin manual.

---

## 16. Hal yang belum diputuskan

Hal-hal di bawah tidak menghalangi milestone M0–M11. Tanyakan ke pemilik proyek saat sampai di titik yang membutuhkannya.

- **Lisensi proyek: ditahan** (keputusan pemilik proyek, 2026-09-25). Repo sengaja dibiarkan tanpa berkas lisensi, supaya semua pilihan tetap terbuka termasuk versi tertutup. **Jangan menambahkan `LICENSE`, dan jangan mengisi field `license` di `Cargo.toml` atau `package.json`.** Yang menjaga pilihan itu tetap terbuka adalah pemeriksaan lisensi dependensi di CI (`deny.toml`): hanya lisensi permisif dan MPL-2.0 yang diizinkan, GPL/LGPL/AGPL ditolak.
- **Ikon final: selesai** (2026-10-24). Ikon final dibuat Claude Code dari sketsa pemilik proyek, atas keputusan pemilik proyek (keputusan 2026-09-25 bahwa pemilik proyek sendiri yang membuatnya diganti pemilik proyek pada 2026-10-24). Bentuknya: dua not berbalok yang naik ke kanan, mahkota berarsir silang yang dipakai tangkai kiri, dan quaver berkepala bolong di dalamnya; pemilik proyek memilih varian "padat" (tinta di atas gading). Gambar besar ada di `assets/icon.svg`. Versi 16 dan 32 px (`assets/icon-16.png`, `assets/icon-32.png`) digambar terpisah per piksel dan **tidak diturunkan dari gambar besar**; di 16 px arsiran mahkota dihilangkan dan quaver kecilnya tanpa bendera. Keduanya dipakai di `icon.ico` aplikasi, `src-tauri/icons/32x32.png`, dan favicon situs.
- Distribusi tambahan: Flatpak/Flathub, AUR, winget.
- Analisis loudness EBU R128 dan ListenBrainz.
- **Aplikasi Android** (§15, A1–A7): urutan sudah diputuskan (sebelum v1.7 "Video", 2026-12-07) dan protokol sinkron A4 juga (2026-12-08). Distribusi APK diputuskan 2026-12-09: lampiran rilis GitHub saja, arm64, kunci dibuat pemilik proyek (A7). Yang tersisa: kapan pemindai QR untuk pairing dibuat.

---

## 17. Arah 2026-12

Ditetapkan pemilik proyek pada 2026-12-04. Bagian ini menunjukkan ke mana Onsa menuju sesudah v1.5.1. Bagian lain dokumen ini tetap berlaku sampai diubah oleh milestone yang mengerjakannya. Rencana pemindahan kodenya ada di `docs/RENCANA-INTI.md`.

**Kalimat inti**: *Onsa adalah pemutar musik pribadi dengan suara sejernih mungkin, yang mengenal seleramu tanpa butuh internet.*

### 17.1 Platform

Desktop (Windows dan Linux, seperti sekarang) ditambah **Android 10 ke atas**, keduanya lewat Tauri 2 dengan satu shell `src-tauri` (keputusan pemilik proyek 2026-12-04). Fitur yang butuh versi Android lebih baru (misalnya DAC USB bit-perfect, Android 14) hanya aktif di versi itu.

### 17.2 Ciri khas

1. **Kualitas audio tertinggi**: bit-perfect dan mode eksklusif di desktop (lanjutan M11), dan dukungan DAC USB di Android.
2. **Mengenal selera dan mood secara offline**: dari analisis lagu di library sendiri ditambah kebiasaan dengar. Tidak ada yang dikirim ke internet untuk ini.

### 17.3 Pembeda

**Satu library yang sama di HP dan laptop**, disinkronkan lewat Wi-Fi tanpa server. Perangkat dipasangkan dengan kode QR.

- Laptop yang mengunduh (yt-dlp). HP menerima lagunya lewat sinkron, jadi HP **tidak butuh yt-dlp**.
- Thumbnail ikut tersinkron (§17.4), jadi HP juga tidak perlu ffmpeg untuk membuatnya.

### 17.4 Fitur wajib

- Putar lagu lokal, ditambah **mode video (MV)** (lanjutan M18).
- **Tampilan library ala YouTube**: grid thumbnail besar, dengan preview video tanpa suara saat kursor di atasnya (desktop) atau saat ditekan lama (Android). Bisa diganti ke tampilan daftar.
- **Thumbnail disimpan lokal**: dari yt-dlp, atau diambil dari satu frame MV. Thumbnail ikut tersinkron.
- Lirik sinkron per baris.
- **Batch lirik**: cari lirik untuk banyak lagu, satu folder, atau seluruh library sekaligus, di background (rincian di M17).
- Lirik dan kontrol di layar kunci dan notifikasi.
- Tetap jalan di background dan saat layar mati.
- EQ.
- Timer tidur.
- Impor playlist M3U dan CSV.
- Cadangan dan pemulihan.
- Pairing HP–laptop lewat kode QR.
- **Membaca folder musik yang sudah ada di HP.** Di Android, lagu mula-mula hanya datang lewat sinkron (folder milik aplikasi). Membaca folder musik HP sendiri tetap wajib, dan dikerjakan sesudahnya.

### 17.5 Fitur nanti

- Recap dengar dan streak.
- Kenali lagu lewat mikrofon: offline, hanya mencocokkan ke library sendiri, memakai fpcalc (Chromaprint).
- Lirik per kata, lewat Whisper.
- Tempo/nada dan gaya suara (nightcore, slowed, dan sejenisnya). Semuanya **otomatis mati di mode bit-perfect**.
- Widget.
- Jendela melayang.
- Terjemahan lirik.
- Chord gitar.

### 17.6 Tidak dibuat

- Akun YouTube Music, Spotify, atau Apple Music.
- Radio.
- Podcast.
- Poster atau video lirik untuk story.

### 17.7 Modul bersama dengan Komaya dan MyuDAW

Tiga modul nanti dipakai bersama proyek Komaya dan MyuDAW: **mesin lirik** (Whisper), **pengunduh lagu**, dan **sinkron antar perangkat**. Untuk sekarang ini hanya dicatat. Belum ada yang dibangun, dan batas crate-nya baru diputuskan saat modul itu dikerjakan.
