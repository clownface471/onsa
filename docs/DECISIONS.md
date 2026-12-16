# Keputusan

Catatan keputusan yang diambil saat spesifikasi kurang jelas. Format: tanggal, konteks, keputusan, alasan. Keputusan terkunci ada di `SPEC.md` §1 dan tidak dicatat ulang di sini.

---

## 2026-09-10 · Identifier aplikasi

- **Konteks**: SPEC §1 memakai placeholder `io.github.<pemilik>.onsa`.
- **Keputusan**: `io.github.mufuyumoku.onsa`, sesuai arahan pemilik proyek. SPEC sudah diperbarui.

## 2026-09-10 · Edisi Rust dan versi minimum

- **Konteks**: SPEC hanya menyebut "Rust stable".
- **Keputusan**: edisi 2021, `rust-version = "1.82"` di workspace.
- **Alasan**: edisi 2021 paling sedikit gesekan dengan ekosistem Tauri 2. Versi minimum di bawah MSRV dependensi yang dipakai, dan CI memakai stable terbaru.

## 2026-09-10 · Isi crate modul di M0

- **Konteks**: M0 meminta workspace sesuai §2, tapi isi tiap modul baru dikerjakan di milestone masing-masing.
- **Keputusan**: crate `onsa-audio`, `onsa-library`, `onsa-downloader`, `onsa-lyrics`, dan `onsa-scrobble` hanya berisi tipe error (`thiserror`) dan alias `Result`. `src-tauri` belum bergantung pada crate-crate ini; dependensi ditambahkan saat modulnya benar-benar dipakai.
- **Alasan**: tidak ada kode mati atau dependensi yang tidak dipakai, dan aturan batas crate tetap terlihat dari struktur folder.

## 2026-09-10 · Letak pemuat tema

- **Konteks**: §2 tidak menyebut crate khusus tema.
- **Keputusan**: pemuat tema menjadi modul `theme` di `src-tauri`. Tema bawaan dikompilasi ke dalam binary dengan `include_str!` dari `themes/*.json`.
- **Alasan**: pilihan paling sederhana yang konsisten dengan §2. Tema bawaan selalu tersedia walau folder data rusak.

## 2026-09-10 · Validasi tema

- **Konteks**: §9.3 meminta field yang hilang atau salah diganti default, dan tema tidak boleh merusak aplikasi.
- **Keputusan**: tema dibaca sebagai `serde_json::Value`, lalu setiap field diambil satu per satu dengan default dan peringatan. Nilai warna hanya diterima dalam bentuk hex, `rgb()/rgba()`, `hsl()/hsla()`, atau `transparent`. Nilai varian yang tidak dikenal kembali ke default. Angka di luar rentang dijepit ke rentangnya. File yang bukan objek JSON ditolak utuh.
- **Alasan**: deserialisasi serde biasa gagal total pada satu field yang salah. Pembatasan notasi warna mencegah tema menyelipkan CSS lain lewat nilai variabel.

## 2026-09-10 · Tema awal sebelum layar pertama

- **Konteks**: pilihan tema baru ada di layar pertama (M4).
- **Keputusan**: sampai saat itu, jendela memakai `kaca-asap` (`DEFAULT_THEME_ID`). Pilihan tema belum disimpan.

## 2026-09-10 · Font belum dibundel di M0

- **Konteks**: font setiap tema harus dibundel di `ui/static/fonts/` beserta lisensinya (§9.4). M0 hanya meminta jendela kosong bertema.
- **Keputusan**: di M0 font belum dibundel. Stack font sudah menyebut keluarga dari tema, lalu jatuh ke font sistem. Font dan lisensinya ditambahkan di M4 bersama sistem tema lengkap.
- **Alasan**: font adalah bagian dari kecocokan visual dengan `palet-preview.html`, yang baru menjadi kriteria di M4. Tidak ada yang dimuat dari internet.

## 2026-09-10 · Log di M0

- **Konteks**: §13 meminta log bergulir di folder log aplikasi.
- **Keputusan**: M0 hanya menulis log `tracing` ke stderr, difilter lewat env `ONSA_LOG`. File log bergulir dikerjakan di M4 bersama integrasi OS.

## 2026-09-10 · SPA tanpa prerender

- **Konteks**: §1 meminta `adapter-static` dan `ssr = false`.
- **Keputusan**: `ssr = false`, `prerender = false`, dengan `fallback: 'index.html'`. Konfigurasi SvelteKit ada di `ui/vite.config.ts` (format bawaan `sv create` terbaru).
- **Alasan**: satu dokumen fallback untuk seluruh jendela adalah bentuk SPA paling sederhana dan tidak bentrok dengan prerender.

## 2026-09-10 · Error lewat batas command

- **Konteks**: teks UI tidak boleh ditulis langsung di komponen (§9.6), termasuk pesan error dari backend.
- **Keputusan**: command mengembalikan error sebagai objek berkode stabil, misalnya `{"code":"theme_not_found"}`. UI memetakan kode ke kunci kamus.

## 2026-09-10 · Ikon

- **Konteks**: ikon final belum ada (§16).
- **Keputusan**: ikon di `src-tauri/icons/` dibuat dengan `cargo tauri icon` dari `assets/icon.svg`. Hanya ukuran untuk Windows dan Linux yang disimpan (tanpa iOS, Android, macOS, dan logo Microsoft Store).

## 2026-09-10 · Frontend harus di-build sebelum pemeriksaan Rust

- **Konteks**: `tauri::generate_context!` membaca `frontendDist` (`ui/build`) saat kompilasi.
- **Keputusan**: CI dan skrip `scripts/check.*` menjalankan `npm run build` di `ui/` sebelum `cargo clippy` dan `cargo test`.

## 2026-09-10 · Build aplikasi di CI tanpa bundling

- **Konteks**: §12 meminta CI membangun aplikasi. Bundling installer adalah pekerjaan M12.
- **Keputusan**: CI menjalankan `tauri build --no-bundle` lewat `@tauri-apps/cli` yang dipasang sebagai devDependency di `ui/`. Bundling (NSIS, deb, AppImage) masuk CI di M12.
- **Alasan**: memverifikasi build rilis tanpa mengunduh alat bundling tambahan.

## 2026-09-10 · Advisori `npm audit`

- **Konteks**: `npm audit` melaporkan advisori tingkat rendah pada `cookie` lewat `@sveltejs/kit`.
- **Keputusan**: dibiarkan. Advisori itu menyangkut parsing cookie di server, sedangkan Onsa tidak punya server (SPA statis). Perbaikan otomatis yang ditawarkan justru menurunkan SvelteKit ke versi lama.

## 2026-09-10 · Akhir baris

- **Keputusan**: `.gitattributes` memaksa LF untuk semua teks, kecuali `*.ps1`, `*.cmd`, dan `*.bat` yang memakai CRLF.
- **Alasan**: `scripts/check.sh` harus tetap bisa dijalankan di Linux walau di-checkout dari Windows.

## 2026-09-11 · `clap` untuk `onsa-cli`

- **Konteks**: `onsa-cli` di M1 butuh subperintah `play`, `queue`, `devices`, dan `render-wav`. `clap` tidak tercantum di SPEC.
- **Keputusan**: disetujui pemilik proyek, **khusus untuk `onsa-cli`** (fitur `derive`). Crate lain tidak memakainya.
- **Alasan**: parsing argumen, bantuan, dan pesan error yang rapi tanpa parser buatan sendiri.

## 2026-09-11 · Verifikasi Linux dikumpulkan per milestone

- **Konteks**: M0 hanya diverifikasi di Windows.
- **Keputusan**: status Linux tetap "belum diverifikasi". Verifikasi Linux dilakukan di milestone yang memang bergantung pada Linux: M1 (ALSA), M4 (MPRIS/tray), M12 (installer). Build dan tes Linux ditangani CI Ubuntu setelah repositori dipush.

## 2026-09-11 · Advisori `cookie` dan font

- Pemilik proyek menyetujui advisori `cookie` dibiarkan dan font ditunda ke M4 (lihat dua keputusan sebelumnya).

## 2026-09-11 · Versi crate audio dan Rust minimum

- **Konteks**: SPEC §1 mengunci pustaka audio tanpa versi.
- **Keputusan**: versi terbaru saat M1 dimulai: `symphonia` 0.6, `rubato` 5, `cpal` 0.18, `rtrb` 0.4. `rust-version` workspace naik dari 1.82 ke **1.87** karena `rubato` 5 membutuhkannya.
- **Alasan**: memulai dari API terbaru menghindari migrasi besar nanti. Mesin dan CI memakai stable (1.93).

## 2026-09-11 · Thread kontrol dan thread decode digabung

- **Konteks**: SPEC §3.1 menggambar thread kontrol dan thread decode terpisah.
- **Keputusan**: satu thread mesin (`onsa-audio`) menangani perintah sekaligus decode. Perintah datang lewat channel dan diproses di sela pengisian buffer. Handle `Engine` di sisi pemanggil hanya mengirim perintah, jadi pemanggil tidak pernah terblokir.
- **Alasan**: paling sederhana dan tanpa lock antar-thread. Saat pause atau stop, thread tidur di channel perintah sehingga CPU idle nol (SPEC §13.1). Saat bermain, thread bangun tiap seperempat panjang buffer (5–50 ms).

## 2026-09-11 · Lane untuk gapless dengan resampling

- **Konteks**: gapless harus tetap mulus meski sumber di-resample.
- **Keputusan**: lagu berurutan dengan sample rate sama dan tanpa crossfade disambung di dalam satu *lane* yang memakai satu resampler, sehingga resampler melihat sinyal kontinu. Seek, skip, crossfade, atau pergantian sample rate memulai lane baru. Delay resampler dipangkas di awal, dan ekornya di-flush sampai jumlah frame keluaran tepat `round(input × rasio)`.

## 2026-09-11 · Tempat micro-fade

- **Keputusan**: pause dan resume di-fade di callback output (raised cosine, 60 ms), tanpa membuang buffer. Seek, stop, dan pergantian antrean memakai *flush*: callback fade-out, membuang isi ring buffer, lalu fade-in saat audio baru datang. Skip manual saat bermain memakai crossfade di dalam stream (default 0,3 detik, minimal sepanjang micro-fade), jadi tidak ada flush. Skip saat pause memakai flush tanpa crossfade.
- **Alasan**: pause dan seek terasa langsung (~60 ms), sedangkan skip mendapat crossfade yang diminta SPEC. Latensi skip sama dengan panjang buffer.

## 2026-09-11 · Crossfade butuh panjang lagu

- **Keputusan**: crossfade dimulai saat sisa lane kurang dari durasi crossfade. Kalau panjang lagu tidak diketahui (container tanpa jumlah frame), lagu berikutnya disambung tanpa crossfade. Aturan album memakai override di `QueueItem` bila ada, lalu tag album dan nomor trek dari file. "Berurutan" berarti album sama (tidak peka huruf besar/kecil) dan nomor trek naik satu.

## 2026-09-11 · Preset resampler dan ukuran buffer

- **Keputusan**: Cepat = `Async` polinomial kubik; Seimbang (default) = `Fft` sinkron; Terbaik = `Async` sinc 256 tap dengan oversampling 256 dan jendela Blackman-Harris². Buffer Rendah/Normal/Besar = 50/150/500 ms ring buffer antara mesin dan callback; buffer perangkat memakai default cpal.

## 2026-09-11 · Mode sample rate output di M1

- **Konteks**: SPEC §3.4 menyebut ikuti perangkat, samakan dengan sumber, atau nilai tetap.
- **Keputusan**: M1 menyediakan "ikuti perangkat" (default) dan "nilai tetap" (`--rate` di CLI). "Samakan dengan sumber" butuh membangun ulang stream setiap sample rate lagu berubah dan menjadi pengaturan di M4, jadi ditunda ke M4.

## 2026-09-11 · Pemulihan dan pengikutan perangkat

- **Keputusan**: bila cpal melaporkan stream hilang (perangkat dicabut, stream invalid), mesin mencatat posisi putar, menutup stream, lalu mencoba membuka perangkat default setiap 1 detik. Setelah terbuka, mesin melanjutkan dari posisi yang sama dengan fade-in. Untuk pilihan "default sistem", selama bermain mesin juga memeriksa ID perangkat default setiap 2 detik dan pindah bila berubah. Laporan `DeviceChanged` dari cpal (backend sudah memindahkan stream sendiri) tidak memicu pembangunan ulang.

## 2026-09-11 · Fixture tes audio

- **Konteks**: SPEC §12 menyebut fixture WAV/FLAC.
- **Keputusan**: tes mesin M1 memakai WAV float 32-bit yang ditulis saat tes berjalan (penulis WAV sendiri di `onsa_audio::wav`), di folder bernama Jepang dan berspasi. Belum ada encoder FLAC atau lossy di dependensi, jadi gapless untuk MP3/AAC (delay encoder) diverifikasi pemilik proyek dengan telinga (langkah di laporan M1). Fixture FLAC ditambahkan saat library (M3) membutuhkannya.

## 2026-09-11 · Tombol "sebelumnya"

- **Keputusan**: bila posisi lebih dari 3 detik, "sebelumnya" mengulang lagu dari awal; kalau tidak, pindah ke lagu sebelumnya. Perilaku umum di pemutar musik.

## 2026-09-11 · Persetujuan pemilik proyek atas keputusan M1

- "Samakan dengan sumber" untuk sample rate output ditunda ke M4: **disetujui**.
- `rust-version` workspace 1.87 (dari 1.82, karena `rubato` 5): **disetujui**.

## 2026-09-11 · Trim encoder MP4 dibaca sendiri

- **Konteks**: tes gapless lossy menunjukkan setiap potongan M4A (AAC dari ffmpeg) diputar 1024 frame terlalu panjang. symphonia 0.6 mem-parse `elst` tapi tidak memakainya, dan tidak membaca `iTunSMPB`, sehingga priming AAC ikut terdengar di setiap sambungan.
- **Keputusan**: `onsa-audio` membaca sendiri trim untuk file MP4 (`.m4a`, `.m4b`, `.mp4`, `.m4p`) bila symphonia tidak melaporkan delay: `iTunSMPB` dari tag lebih dulu, lalu edit list (`media_time` untuk delay; panjang dari `segment_duration` bila timescale film minimal sama dengan sample rate, selain itu dari durasi `mdhd` dikurangi delay). Priming dibuang di awal, pembacaan dibatasi sampai panjang yang bisa diputar, dan target seek digeser sebesar priming. Parser box-nya kecil (hanya `moov/mvhd`, `trak/mdia/hdlr`, `mdhd`, `edts/elst`) dan tidak menambah dependensi.
- **Alasan**: tanpa ini album M4A tidak gapless. Bila versi symphonia berikutnya menangani edit list sendiri (melaporkan `delay`), jalur ini otomatis tidak dipakai.
- **Tes lossy**: `lossy_gapless` memeriksa lima hal. (1) Panjang tiap potongan tepat. (2) Keselarasan dengan sinus asli di bagian stabil (galat < 0,02). (3) Tidak ada lubang (RMS per jendela > 0,2). (4) Seluruh sinyal sama dengan decode ffmpeg atas file yang sama, disambung dengan panjang asli (selisih < 0,005). (5) Hening setelah akhir. Area sambungan tidak dibandingkan dengan sinus murni, karena encoder membuat transien sendiri saat sumbernya dipotong keras: encoder AAC ffmpeg menyimpang sampai 0,48 di awal potongan, dan decode ffmpeg menunjukkan hal yang sama. Sambungan Onsa identik bit-per-bit dengan decode ffmpeg.

## 2026-09-11 · Repositori GitHub privat

- **Keputusan**: repositori `MufuyuMoku/onsa` dibuat **privat**, sesuai pilihan pemilik proyek, karena lisensi belum diputuskan (SPEC §16). Kuota GitHub Actions privat berlaku (runner Windows dihitung 2×). Visibilitas bisa diubah kapan saja.

## 2026-09-11 · Rantai DSP (M2)

- **Latensi konstan 5 ms**: delay lookahead limiter selalu berjalan, juga saat limiter dimatikan. Kalau delay-nya ikut hilang dan muncul, menyalakan atau mematikan limiter di tengah lagu akan menggeser sinyal dalam waktu dan terdengar klik. Tes yang membandingkan sampel secara presisi memperhitungkan latensi ini.
- **Limiter aktif secara default**: di bawah ceiling −0,1 dBFS limiter transparan bit-per-bit (hanya tertunda 5 ms), dan melindungi dari clipping keras saat EQ atau preamp menaikkan level.
- **Jaminan ceiling**: gain limiter adalah rata-rata bergerak dari minimum bergerak kebutuhan gain di sepanjang jendela lookahead, sehingga gain yang dipakai tidak pernah melebihi kebutuhan frame yang sedang keluar. Release memakai satu kutub yang hanya boleh naik.
- **Perubahan tanpa klik**: perubahan EQ di-crossfade 20 ms antara bank filter lama dan baru (bank baru mewarisi memori filter lama). Preamp dan volume memakai penghalus dua kutub berjenjang (critically damped, total sekitar 10 ms), sehingga kurva gain tidak punya sudut sama sekali.
- **Parameter lock-free**: pengaturan diterjemahkan di thread mesin menjadi `ChainParams` berukuran tetap dan dikirim ke callback lewat `rtrb`. Callback tidak pernah mengalokasi, mengunci, atau menunggu.
- **Dither**: TPDF ±1 LSB hanya saat perangkat memakai integer 16-bit atau lebih sempit. Output float dan 24/32-bit tidak di-dither.
- **Hemat CPU**: setelah 1 detik input hening dan semua filter reda, rantai DSP dilewati dan output tetap hening digital (tanpa derau dither). Thread analisis diparkir saat tidak aktif, bukan polling (SPEC §13.1).
- **ReplayGain otomatis**: gain album dipakai bila seluruh antrean adalah satu album berurutan menurut `album` dan `track_number` di `QueueItem`. Info itu diisi pemanggil: library di M3/M4, dan di CLI dari tag file. Kalau ada lagu tanpa info itu, dipakai gain per lagu. Preamp ReplayGain hanya berlaku untuk lagu bertag; lagu tanpa tag memakai nilai cadangan.
- **Preset EQ bawaan dan penyimpanan preset** ada di M4 bersama halaman pengaturan. M2 menyediakan import/export format AutoEQ dan pengaturan lewat CLI.

## 2026-09-11 · Dependensi library (M3)

- **Konteks**: cache cover (SPEC §5.2) butuh decode, resize, dan encode gambar, serta hash isi gambar. SPEC tidak menyebut crate untuk keduanya.
- **Keputusan pemilik proyek**:
  - **`image`** tanpa fitur default, hanya decode JPEG, PNG, dan WebP, serta encode JPEG untuk thumbnail. WebP ikut karena sebagian file (terutama hasil unduhan) menyematkan cover WebP. Cover yang gagal di-decode atau berformat lain (misalnya AVIF) **tidak menggagalkan scan**: lagunya tetap masuk library tanpa cover, dan kejadiannya dicatat di log sebagai peringatan.
  - **`sha2` (SHA-256)** untuk hash isi cover. Alasannya: M10 tetap butuh SHA-256 untuk memverifikasi `SHA2-256SUMS` rilis yt-dlp (SPEC §7.1), jadi seluruh proyek cukup memakai satu algoritma hash.
- **Pemantau folder**: `notify` 8.2 dan `notify-debouncer-full` 0.7, versi stabil terbaru. Versi yang lebih baru di crates.io masih RC.

## 2026-09-11 · Rancangan library (M3)

- **Skema v1 hanya berisi yang dipakai M3**: `folders`, `tracks`, `albums`, `covers`, `overrides`, `stats`, `plays`, `settings`, dan `tracks_fts`. Tabel playlist, lirik, antrean scrobble, dan unduhan dibuat lewat migrasi baru di milestone yang memakainya, supaya rancangannya diputuskan saat kebutuhannya jelas. Versi skema disimpan di `PRAGMA user_version`. Database dengan versi lebih baru dari yang dikenal build ini ditolak utuh, tidak dimodifikasi.
- **Nilai yang tampil**: view `track_view` memilih override bila ada, selain itu nilai dari file. FTS5 mengindeks dari view yang sama, sehingga pencarian melihat hasil editan. Input pencarian diubah menjadi istilah awalan yang dikutip (`"kata"*`), sehingga sintaks FTS yang diketik pengguna diperlakukan sebagai teks biasa. Nilainya selalu parameter terikat.
- **Scan bertahap**: file dilewati bila mtime (milidetik) dan ukurannya sama, dan statusnya bukan `missing`. File yang gagal dibaca dicatat dengan status `failed` supaya terlihat oleh pengguna, dan tidak dibaca ulang selama file-nya tidak berubah. Penulisan dilakukan per 200 file dalam satu transaksi, dan progres dilaporkan setiap batch.
- **Hilang, bukan dihapus**: file yang tidak ditemukan, termasuk seluruh isi folder yang tidak bisa diakses (misalnya drive dilepas), diberi status `missing`. Penghapusan hanya lewat `purge_missing` atas perintah pengguna.
- **Pindah atau ganti nama**: pemantau memperbarui path lagu (atau semua lagu di bawah folder yang dipindah) tanpa mengubah id-nya, sehingga statistik dan riwayat putar tetap utuh. Windows melaporkan setiap pemindahan antar-folder sebagai "hapus" dan "buat", bukan rename. Karena itu, dalam satu batch pemantau, pasangan hapus dan buat dianggap pemindahan bila file di lokasi baru belum dikenal library dan ukuran serta mtime-nya sama dengan yang lama (pemindahan mempertahankan keduanya). Untuk folder, cukup satu file di dalamnya yang dicocokkan. Bila pasangan itu terpisah ke dua batch, atau file dipindah saat Onsa tidak berjalan, lagu lama menjadi `missing` dan file di lokasi baru masuk sebagai lagu baru.
- **Album**: diidentifikasi dari judul album ditambah album artist (atau artis lagu bila album artist kosong). Tahun dan cover album diambil dari lagu pertama yang memilikinya.
- **Cover**: gambar tertanam (cover depan bila ditandai), lalu `cover.*`, `folder.*`, `front.*`. Cover disimpan sekali per hash SHA-256. Cover yang gagal di-decode dicatat sekali per hash, lalu tidak dicoba lagi di scan yang sama.
- **Path**: disimpan sebagai path absolut (`std::path::absolute`, tanpa prefiks `\?\` di Windows) dalam UTF-8. Path yang bukan Unicode valid dilewati dengan peringatan. Folder tersembunyi dan folder symlink tidak ditelusuri, supaya loop symlink tidak membuat scan macet.
- **Format**: scanner mengikuti SPEC §3.2. Opus ikut masuk bersama decoder-nya di M11.
- **Pemantau**: debounce 750 ms. Handler berjalan di thread debouncer dan hanya menyerahkan daftar perubahan. Library diterapkan oleh thread pemiliknya lewat `apply_changes`, karena koneksi SQLite tidak dibagi antar-thread.
- **Pengukuran di mesin pemilik**: `onsa-cli` hanya menguji mesin audio dan tidak bergantung pada `onsa-library` (modul fitur hanya disatukan di `src-tauri`). Karena itu pengukuran scan pertama dan scan ulang disediakan sebagai contoh di crate library (`cargo run -p onsa-library --release --example scan`).

## 2026-09-11 · Batas waktu langkah apt di CI

- **Konteks**: di run `479caf6`, langkah `apt-get` di job Ubuntu memakan 31 menit 21 detik karena mirror paket yang lambat. Biasanya langkah ini selesai di bawah satu menit (55 detik di run M3).
- **Keputusan**: langkah itu diberi `timeout-minutes: 10`. Bila mirror macet, job gagal cepat dan bisa dijalankan ulang, alih-alih menghabiskan menit Actions. Tidak memakai action pihak ketiga untuk cache paket apt.
- **Alasan**: satu baris konfigurasi sudah membatasi kerugian terburuk. Cache apt pihak ketiga menambah dependensi pada kode luar, padahal langkah ini biasanya cepat.

## 2026-09-12 · Font tema dibundel (M4a)

- **Konteks**: setiap tema menyebut keluarga fontnya sendiri, dan font harus dibundel beserta lisensinya, tidak dimuat dari internet (SPEC §9.4, §14). Di M0 ini ditunda; pemilik proyek memberi izin mengunduhnya di M4a.
- **Sumber dan versi yang dipatok**:
  - `google/fonts` commit `8e44913e4ff26fc997e6856c1ec40ff4791c98c5`: Chakra Petch (Regular, SemiBold), Share Tech Mono (Regular), B612 (Regular, Bold), B612 Mono (Regular), Barlow (Regular, Medium), Barlow Condensed (Medium, SemiBold), masing-masing dengan `OFL.txt`-nya.
  - `notofonts/noto-cjk` tag `Sans2.004`: `Sans/Variable/OTF/Subset/NotoSansJP-VF.otf` beserta `LICENSE`.
- **Hanya bobot yang benar-benar dipakai tema** yang diambil. Totalnya sekitar 9 MB, dan 8,1 MB di antaranya adalah Noto Sans JP.
- **Noto Sans JP memakai versi variable OTF** dari repo noto-cjk karena itu bentuk resmi yang paling kecil: 8,1 MB, dibanding 9,6 MB untuk TTF variable di google/fonts dan sekitar 9 MB untuk dua file statis Regular + Medium.
- **Tanpa WOFF2**: tidak ada rilis WOFF2 resmi di kedua repo, dan mesin build tidak punya alat konversinya (fontTools/brotli maupun `woff2_compress`). Font dimuat dari dalam aplikasi, jadi ukurannya hanya memengaruhi ukuran binary, bukan waktu unduh.
- **Aksara di luar Noto Sans JP** (Hangul, Devanagari, dan lainnya) memakai font sistem sebagai fallback terakhir pada stack font.

## 2026-09-12 · Irisan uji M4a

- **Konteks**: pemilik proyek ingin menguji hasil M1–M3 lewat aplikasi, bukan CLI. Irisan ini adalah bagian M4 yang sesungguhnya, dibangun di atas arsitektur final, bukan kode sementara yang dibuang.
- **Dua tambahan di `onsa-audio`** (disetujui pemilik proyek):
  - `Engine::set_output` untuk mengganti perangkat atau sample rate tanpa menghentikan lagu. Jalurnya sama dengan pemulihan saat perangkat hilang: posisi disimpan, output lama diredupkan lalu ditutup, output baru dibuka, dan pemutaran dilanjutkan.
  - `Engine::take_events` menyerahkan receiver event ke thread pendengar. Tanpa itu, `src-tauri` harus memegang `Engine` di balik mutex dan melakukan polling, yang melanggar target CPU nol saat idle (SPEC §13.1).
- **Library dengan dua koneksi**: satu koneksi melayani UI, satu lagi dimiliki thread library yang men-scan dan menerapkan perubahan dari pemantau folder. Menjelajah tidak menunggu scan, dan scan pertama berjalan di latar (SPEC §13.1). Thread-nya tidur di channel pekerjaan, jadi library yang diam tidak memakai CPU.
- **Tiga dependensi kecil**: `tauri-plugin-dialog` (pemilih folder dan file preset), `tauri-plugin-opener` (tombol "buka folder log"), dan `tracing-appender` (file log harian). Dua yang pertama plugin resmi Tauri, dan ketiganya hanya dipakai dari sisi Rust sehingga tidak menambah izin JavaScript.
- **Volume lewat `settings_set_dsp`**, bukan perintah tersendiri. Volume adalah bagian dari `DspSettings`; kalau ada dua jalur, pengaturan DSP yang dikirim berikutnya bisa mengembalikan volume ke nilai lama.
- **Kurva EQ dan export AutoEQ dihitung backend** dari `DspPrefs` yang sama. Dengan begitu UI tidak menduplikasi Q tetap EQ grafis (1,41) maupun aturan preamp otomatis.
- **Cover lewat custom protocol** `onsa://cover/<id>/<ukuran>` (SPEC §2), bukan base64 di event. CSP diperlebar khusus untuk skema itu.
- **Pengaturan disimpan sebagai JSON** di tabel `settings` milik library, satu kunci per kelompok. Nilai yang rusak atau hilang jatuh ke default per field, dengan peringatan di log, sehingga satu setelan rusak tidak menghalangi aplikasi terbuka.
- **Fitur yang belum dikerjakan tidak ditampilkan sama sekali**: tidak ada tombol mati atau placeholder di UI.
- **Log**: file harian di folder log aplikasi, disimpan tujuh hari terakhir, plus toggle "Log debug" di Tentang yang mengganti filter `tracing` saat aplikasi berjalan lewat reload layer.

## 2026-09-12 · Sisa M4: antrean, integrasi OS, dan jendela

- **Repeat ada di mesin audio, bukan di aplikasi.** Mengulang satu lagu harus tetap gapless, dan itu hanya mungkin kalau mesin yang memilih lagu berikutnya saat pre-roll. Repeat "satu lagu" karena itu tidak memancarkan event "lagu dimulai" yang baru: bagi mesin itu lagu yang sama berlanjut, dan yang terlihat di UI adalah posisi putar yang kembali ke awal. Kalau nanti scrobble (M9) butuh batas pemutaran, mesin perlu penanda pemutaran ke berapa.
- **Mengedit antrean tidak memotong lagu.** `Engine::update_queue` mengganti isi antrean dan menggeser semua nomor antrean yang diingat mesin (timeline, lane, dan info lagu) mengikuti perpindahan lagu yang sedang berbunyi. Satu batasannya: lagu yang sudah di-pre-roll saat pengeditan terjadi tetap akan diputar berikutnya.
- **Shuffle ada di aplikasi, bukan di mesin.** Aplikasi menyimpan urutan asli, mengacak sisanya, lalu mengirim urutan baru lewat `update_queue`. Lagu yang sedang berbunyi tidak terputus, dan mematikan shuffle mengembalikan urutan semula.
- **Pemulihan keadaan** (SPEC §13) disimpan di tabel `settings`: kunci `queue` berisi id lagu, posisi antrean, dan status shuffle, sedangkan kunci `position` berisi detik pemutaran dan ditulis paling sering setiap 10 detik. Keduanya dipisah supaya playhead bisa sering disimpan tanpa menulis ulang seluruh antrean. Antrean selalu kembali dalam keadaan **jeda**: membuka Onsa tidak pernah langsung mengeluarkan suara.
- **Kontrol media OS** memakai `souvlaki` (SPEC §13). Di Windows objek SMTC terikat pada thread jendela, jadi objeknya disimpan di thread local milik thread utama dan setiap pembaruan dikirim lewat `run_on_main_thread`. Tombol dari sistem masuk seperti perintah biasa.
- **Label menu tray dikirim dari UI.** Semua teks UI hanya boleh ada di kamus (SPEC §9.6), jadi UI menyerahkan labelnya setelah tahu bahasanya, dan menyerahkannya lagi setiap bahasa diganti.
- **Mini player memakai jendela yang sama**, hanya diubah ukurannya dan disetel selalu di atas. Jendela kedua akan menggandakan pemulihan keadaan dan pengaturan posisi jendela tanpa keuntungan yang sepadan.
- **Sleep timer** memeriksa keadaan tiap 500 milidetik, tapi hanya selama timer aktif; saat mati tidak ada yang berjalan. Volume diturunkan bertahap lalu **dikembalikan** ke nilai pengaturan, supaya pemutaran berikutnya tidak senyap.
- **Samakan dengan sumber** (SPEC §3.4, ditunda dari M1): saat lagu dengan sample rate berbeda mulai, mesin mengirim perintah ke dirinya sendiri untuk membuka ulang output pada rate itu. Lewat channel perintah, bukan panggilan langsung, supaya tidak ada rekursi. Uji coba menemukan bug di sini: output yang dibuka ulang tepat di awal lagu belum punya posisi putar, sehingga antrean dianggap habis. Sekarang mesin memulai lagunya dari awal dalam kasus itu, dan ada tesnya.
- **File dari luar** (argumen "Buka dengan Onsa", instance kedua, dan drag-and-drop) ditangani satu jalur: folder masuk ke library, file audio langsung diputar. File yang belum dikenal library tetap bisa diputar dengan id −1, dan karena itu tidak ikut dipulihkan saat aplikasi dibuka lagi.
- **Asosiasi file** dideklarasikan di `tauri.conf.json`. Pendaftarannya ke Windows baru terjadi lewat installer, jadi efeknya baru terasa di M12.

## 2026-09-12 · Identitas entri antrean (perbaikan bug)

- **Konteks**: pemilik proyek menemukan bug yang bisa diulang. Saat baris antrean dihapus cepat-cepat selagi lagu berjalan, lagu yang terlihat di UI berbeda dengan lagu yang terdengar. Penelusuran menemukan **tiga sebab**, semuanya satu akar: nomor urut antrean dipakai sebagai identitas lagu.
  1. **Mesin audio**: `Engine::update_queue` menggeser semua nomor yang diingatnya sebesar satu selisih (`current` baru dikurangi `current` lama). Selisih itu hanya benar kalau perubahan terjadi sebelum lagu yang berbunyi. Saat lagu yang sedang berbunyi sendiri dihapus, selisihnya nol, sehingga mesin terus memutar lagu lama sementara nomor itu sudah menunjuk lagu lain.
  2. **Aplikasi**: `Player` menghitung sendiri nomor lagu yang sedang diputar pada setiap pengeditan, sejajar dengan perhitungan mesin. Dua tebakan atas satu fakta yang sama, dan keduanya bisa berbeda.
  3. **UI**: perintah antrean dikirim memakai nomor baris (`remove(index)`, `move(from, to)`, `jump(index)`). Daftar di layar baru diperbarui setelah perintah selesai, jadi klik cepat berikutnya mengirim nomor dari daftar yang sudah basi dan menghapus baris yang salah.
- **Keputusan: setiap entri antrean punya id sendiri.** `QueueItem` di `onsa-audio` membawa `QueueId`, dibuat sekali saat entri dibuat dan hidup selama entri ada di antrean. Nomor urut tetap ada, tapi hanya sebagai posisi, tidak pernah sebagai identitas.
- **Mesin audio adalah sumber kebenaran** soal lagu yang sedang diputar. `update_queue` tidak lagi menerima `current`: mesin mencari sendiri entri yang sedang dimainkannya lewat id, lalu memetakan ulang semua nomor yang diingatnya (timeline, lane, dan info lagu) ke posisi barunya. Event `TrackStarted` membawa id entri, dan aplikasi memakai id itu, bukan hitungannya sendiri.
- **UI selalu mengikuti mesin**: entri antrean dikirim ke UI sebagai `{ entryId, track }`, dan `currentId` di snapshot menentukan baris mana yang disorot. Perintah hapus, pindah, dan lompat memakai `entryId`. Menghapus entri yang sudah tidak ada tidak melakukan apa-apa, sehingga klik ganda atau klik cepat beruntun tidak pernah mengenai baris yang salah.
- **Perilaku saat lagu yang sedang berbunyi dihapus**: pemutaran **langsung pindah ke lagu berikutnya** yang masih ada di antrean. Alasannya, pendengar baru saja membuang lagu itu, jadi membiarkannya selesai adalah jawaban yang salah, sementara berhenti sama sekali mengagetkan padahal antrean masih berisi. Kalau tidak ada lagi lagu sesudahnya, pemutaran berhenti; kalau repeat "seluruh antrean" menyala, pemutaran kembali ke lagu pertama. Aturan yang sama dipakai mesin dan aplikasi.
- **Perpindahan itu tidak berbunyi klik**: mesin memakai jalur yang sama dengan seek, yaitu output diredupkan lalu isinya dibuang sebelum lane baru dimulai.
- **Kasus batas lain**: menghapus lagu-lagu sesudah yang sedang berbunyi tidak mengganggu apa pun (hanya pre-roll yang dihitung ulang); mengosongkan antrean saat lagu berjalan menghentikan pemutaran; menghapus banyak baris beruntun dengan cepat aman karena setiap perintah menyebut id.
- **Jalur lain yang ikut diperiksa**: tarik untuk mengurutkan ulang, shuffle, "putar berikutnya", dan "tambah ke antrean" kini tidak lagi menghitung nomor lagu yang sedang diputar sama sekali — identitasnya tidak berubah ke mana pun entri itu berpindah. Satu-satunya nomor yang tersisa di perintah adalah **tujuan** tarik-lepas, yang memang posisi menurut definisinya; salah tempat karena daftar basi hanya menggeser posisi, tidak pernah menukar lagu.
- **Antrean aplikasi pindah ke modulnya sendiri** (`src-tauri/src/queue.rs`) supaya aturannya bisa diuji langsung tanpa menjalankan aplikasi.
- Keputusan ini menggantikan poin "Mengedit antrean tidak memotong lagu" pada catatan sisa M4 di atas.

## 2026-09-12 · Ruang disk runner Ubuntu dan ukuran folder target

- **Konteks**: setelah aplikasi punya dependensinya, job Ubuntu gagal di `Post Run Swatinem/rust-cache` dengan `No space left on device`, padahal semua langkah nyata lulus.
- **Runner dibersihkan lebih dulu**: langkah "Free disk space" menghapus toolchain bawaan runner yang tidak dipakai Onsa (dotnet, Android, GHC, Boost, Swift, dan tool cache), yang membebaskan lebih dari 20 GB. Setelah itu kedua job hijau.
- **Debug info dimatikan untuk profil `dev` dan `test`** di `Cargo.toml` workspace. Itu isi terbesar `target/`, dan tes maupun build pengembangan tidak membutuhkannya: panic tetap menyebut nama fungsinya. `strip` saja tidak cukup — `strip` hanya merapikan binary jadi, bukan library yang ditinggalkan setiap crate, dan justru library itu yang membuat cache besar. Pasang `debug = true` lagi secara lokal saat butuh debugger.
- **Cache tetap menyertakan `target/`** (bukan hanya dependensi). Dengan dua langkah di atas, ruangnya cukup, dan membuang cache target akan menambah waktu tiap run.

## 2026-09-12 · M5: visualizer, warna nada, dan mode hemat daya

- **Analisis mengikuti apa yang terlihat, bukan apa yang berjalan.** Setiap meter dan visualizer "mendaftar" selama ada di layar dan mencabut pendaftarannya saat pergi; aplikasi menjumlahkannya lalu memberi tahu mesin. Tanpa satu pun yang terdaftar, tap di callback output mati dan thread analisis tidur, jadi tidak ada beban sama sekali (SPEC §4.4, §13.1).
- **Spektrum terpisah dari meter.** `AnalysisSettings` sekarang punya `spectrum`: kalau hanya meter yang tampil, FFT tidak dijalankan sama sekali dan frame hanya membawa level. Spectral centroid ikut FFT, jadi warna nada butuh spektrum menyala — dan memang hanya ada gunanya saat ada yang diwarnai.
- **Jendela yang tidak terlihat diputuskan di Rust, bukan di UI.** Minimize dan restore tidak memancarkan event DOM yang bisa diandalkan di WebView; Tauri melaporkannya sebagai resize, jadi `remember_window` memeriksa `is_minimized`/`is_visible` dan mematikan analisis. Menyembunyikan ke tray juga langsung mematikannya, dan memunculkan kembali dari tray menyalakannya lagi.
- **Frame analisis lewat satu event.** Spektrum, peak-hold, meter, dan centroid dikirim bersama di `player://meter`, bukan dua aliran event terpisah, supaya UI selalu melihat satu potret yang konsisten dan jumlah pesan tidak berlipat.
- **Laju frame mengikuti kebutuhan**: 60 per detik saat visualizer tampil, 30 saat hanya meter, 20 saat mode hemat daya (SPEC §4.4).
- **Mode hemat daya menimpa, bukan menimpa permanen.** Saat menyala, mesin memakai buffer Besar, resampler Cepat, event posisi tiap 500 ms, dan warna nada dimatikan. Pilihan buffer dan resampler milik pengguna tetap tersimpan apa adanya dan berlaku lagi begitu mode ini dimatikan.
- **Interval event posisi jadi setelan mesin** (`PlaybackSettings.position_interval`), bukan konstanta, karena mode hemat daya perlu menurunkannya.
- **Warna nada dihitung di UI.** Mesin mengirim centroid mentah; UI-lah yang menghaluskannya dengan rata-rata bergerak (sekitar satu detik) lalu memetakannya ke `hue-rotate`. Pemetaannya: 1,2 kHz sebagai titik tengah tanpa geseran, lalu ±2,5 oktaf ke tepi rentang yang ditentukan tema (`toneColor.range`). Suara terang naik ke rona dingin, suara berat turun ke rona hangat. Hanya elemen yang disebut `toneColor.targets` yang ikut bergeser; ketiga tema bawaan menyebut spektrum saja.
- **Tiga varian spektrum** mengikuti tema dan acuan visual `palet-preview.html`: `segment` (blok bertumpuk dengan segmen mati yang tetap samar, Kaca asap), `bar` (batang polos di atas sumur samar, Kokpit kaca), dan `soft` (kolom hangat yang memudar dari bawah dengan penanda puncak merah, Deck malam).
- **Spektrum memakai warna lit tema, bukan gradien level meter.** Hijau–kuning–merah punya arti di peak meter (mendekati batas) dan tidak punya arti di spektrum; acuan visualnya pun memakai satu warna per tema. Penanda peak-hold-lah yang berbeda per tema: lit untuk Kaca asap, warna label untuk Kokpit kaca, warna clip untuk Deck malam.
- **Visualizer hanya ada di Sedang Diputar.** Menaruhnya juga di transport akan membuatnya berjalan terus-menerus di setiap layar, yang persis berlawanan dengan tujuan tap yang bisa dimatikan.

## 2026-09-13 · Mode jendela punya satu sumber kebenaran (perbaikan bug)

- **Konteks**: dilaporkan pemilik proyek. Dari jendela yang dimaksimalkan, masuk mini player lalu kembali menghasilkan jendela normal, bukan maximized seperti semula.
- **Akar masalahnya**: keluar dari mini player selalu memasang ukuran tetap 1180×760. Tidak ada apa pun yang mengingat jendela sebelum mini player mengambil alih — tidak ukurannya, tidak posisinya, apalagi keadaan maximized-nya. Selain itu, mode jendela hidup di tiga tempat sekaligus: sebuah `AtomicBool` di backend, `mini` di store UI, dan jendela sungguhan itu sendiri.
- **Keputusan**: `WindowMode` menyimpan mode **dan** jendela yang dipinjam mini player. Ia satu-satunya yang tahu Onsa sedang di mode mana. Semua jalan masuk — tombol, Ctrl+M, dan pemulihan sesi — lewat `session::set_mini`, yang menghitung bentuk tujuannya, menerapkannya, mencatat modenya, menyimpan sesi, lalu **memancarkan event `window://mode`**. UI tidak lagi menyimpulkan modenya sendiri: ia memakai jawaban perintah dan event itu.
- **Masuk mini dari jendela maximized meng-unmaximize dulu**, baru membaca geometrinya. Jendela yang dimaksimalkan seukuran layar dan tidak mengatakan apa-apa tentang tempatnya saat tidak dimaksimalkan; yang dicatat adalah yang sebenarnya akan dikembalikan nanti.
- **Keluar dari mini selalu memasang ukuran dulu, baru maximize kalau perlu.** Ukuran itulah yang dipakai Windows saat pengguna menekan tombol restore; kalau dibiarkan, yang tersisa di sana adalah strip mini player selebar 660 piksel.
- **Sesi menyimpan jendela penuh, bukan strip**, dan menyimpan jendela maximized pada ukuran sebelum dimaksimalkan. Membuka Onsa lagi lalu menekan restore memberi jendela yang dulu dipakai, bukan jendela seukuran layar.
- **Ukuran dibaca dari `inner_size`, bukan `outer_size`.** Di Windows, `set_size` mendarat pada ukuran dalam sementara `outer_size` melaporkan bingkai di sekelilingnya. Membaca yang satu lalu menulis yang lain membuat jendela **tumbuh 18×47 piksel setiap kali kembali dari mini player** — terukur persis begitu, tiga putaran berturut-turut, sebelum diperbaiki.

## 2026-09-13 · Warna nada: dua warna per tema dan kekuatan yang bisa diatur

- **Konteks**: pemilik proyek hampir tidak menyadari warna nada, terutama di Deck malam.
- **Akar masalahnya**: `hue-rotate` bekerja baik pada warna pekat seperti fosfor teal, tapi hampir tidak terlihat pada krem hangat yang saturasinya rendah — memutar rona krem tetap menghasilkan krem. Rentang 70° yang sama dipakai ketiga tema, padahal artinya berbeda-beda.
- **Keputusan: geseran warna, bukan putaran rona.** Setiap tema menyebut dua warnanya sendiri di `toneColor`: `warm` (tujuan suara berat) dan `cool` (tujuan suara terang). Warna elemen digeser dari warna aslinya ke salah satu ujung itu. Cara ini bekerja untuk palet mana pun, dan hasilnya tidak pernah mendarat di warna yang tidak dipilih temanya. `range` dalam derajat dihapus dari skema tema.
  - **Kaca asap**: teal fosfor, hangat ke amber (filter kedua tema ini), dingin ke biru fosfor `#4FA8FF`.
  - **Kokpit kaca**: hijau display, hangat ke amber "hati-hati" miliknya, dingin ke cyan "bisa diatur" miliknya.
  - **Deck malam**: krem lampu hangat, hangat ke merah jarum VU `#C8401F`, dingin ke baja dingin `#7FA6C8`.
- **Pencampuran dilakukan lewat cahaya** (kuadrat nilai kanal), bukan lewat angka mentahnya, supaya campuran setengah jalan benar-benar terlihat setengah jalan.
- **Kekuatan diatur pengguna**: mati / halus / sedang / kuat, dengan **sedang sebagai bawaan** — bukan lagi sekadar hidup-mati. Halus setengah jalan, sedang sepenuh rentang tema, kuat 1,6 kali (tetap berhenti di warna ujung tema). Pada tiga tema bawaan, "sedang" menggeser warna sejauh 37 sampai 79 dari 255 pada dua pertiga rentang — jelas terlihat tanpa jadi lampu disko.
- **Rentang centroid dipersempit** dari ±2,5 oktaf ke ±2,2 oktaf di sekitar 1,2 kHz, sehingga musik biasa memakai lebih banyak bagian rentangnya.
- **Elemen yang ikut bergeser ditentukan per tema.** Meter **tidak pernah** ikut: hijau, kuning, dan merahnya berarti "mendekati batas", dan menggesernya akan merusak arti itu. Deck malam menggeser bar posisinya juga, karena spektrumnya lebih kecil dan lebih hangat daripada dua tema layar lainnya; dua tema itu cukup dengan spektrum.
- **Setelan lama yang tersimpan** (`toneColor: true`) tidak bisa dibaca sebagai kekuatan, jadi kelompok setelan tampilan jatuh ke bawaannya, yaitu "sedang" — persis yang diinginkan.

## 2026-09-13 · Tata letak yang menyesuaikan lebar jendela

- **Konteks**: dilaporkan pemilik proyek. Saat jendela dikecilkan sampai ukuran paling kecil, judul kolom saling menindih, panel antrean tetap memaksa lebarnya, strip jalur sinyal pecah jadi dua baris, dan tombol kanan transport terdorong keluar layar.
- **Akar masalahnya ada dua.** Pertama, tidak ada satu pun tahap penyesuaian: semua panel memaksa lebarnya, dan kolom yang menyempit sampai nol tetap digambar sehingga teksnya saling menindih. Kedua, **ukuran minimum jendela dipasang dalam piksel fisik** (`PhysicalSize`) sementara `tauri.conf.json` menyebutnya dalam piksel logis; di layar 125%, minimum 880×560 itu sebenarnya hanya 704×448 — jauh lebih kecil daripada yang dimaksud.
- **Semua ukuran jendela sekarang dalam piksel logis**: minimum, ukuran mini player, ukuran bawaan, dan geometri yang disimpan. Itu satuan yang dipakai `tauri.conf.json`, yang dipakai UI untuk menata dirinya, dan yang dilihat pengguna. Efek sampingnya: mini player 660×146 selama ini sebenarnya tampil 528×117 di layar 125%, dan sekarang seukuran yang dimaksud.
- **Minimum jendela 820×600 logis**, naik dari 880×560 fisik yang menyesatkan itu. Itu lantai keras; di bawahnya tata letaknya tidak punya tempat lagi untuk melangkah mundur.
- **Tahapannya, dalam piksel CSS lebar jendela**: ≥1160 antrean punya kolom sendiri; ≥1040 sidebar dengan kata-katanya; 880–1039 sidebar jadi strip ikon; <880 sidebar jadi laci yang dibuka lewat tombol. Semua angka itu ada di satu tempat (`ui/src/lib/layout.svelte.ts`), bukan tersebar di CSS tiap komponen.
- **Panel yang menimpa hanya menutupi area konten**, bukan seluruh jendela: transport dan strip jalur sinyal tetap terjangkau saat antrean atau laci terbuka.
- **Kolom daftar lagu dibuang menurut prioritas, bukan disempitkan**: tahun (di bawah 880), lalu album (740), lalu artis (560); judul dan durasi selalu bertahan. Komponen mengukur **kotaknya sendiri**, bukan lebar jendela, karena sidebar dan antrean sudah mengambil bagiannya lebih dulu. Setiap sel juga dipotong dengan elipsis, jadi bahkan saat transisi tidak ada yang bisa menindih.
- **Strip jalur sinyal selalu satu baris** (`flex-wrap: nowrap` dan `overflow: hidden`). Saat menyempit ia melepas angka-angkanya (≥1060 penuh), lalu memendekkan namanya (≥900), lalu melipat ReplayGain dan Limiter ke tombol "…" yang membukanya di tempat (<780). Yang dilipat adalah tahap yang paling jarang disentuh; sumber, EQ, dan output selalu terlihat.
- **Transport menjaga tombol putar, posisi, dan volume** di lebar berapa pun. Meter hilang di bawah 1000, cover di bawah 760, dan tombol tambahan (Sedang diputar, sleep timer, mini player) pindah ke tombol "…" di bawah 1120.
- **Halaman pengaturan memakai container query**, bukan media query: yang menentukan bukan lebar jendela melainkan lebar area konten yang tersisa setelah sidebar dan antrean. Label pindah ke atas kontrolnya di bawah 520, dan fader EQ menyempit. Tabel EQ parametrik adalah satu-satunya yang menyimpan scroll mendatarnya sendiri: deretan angka itu tidak bisa dilipat tanpa berbohong soal isinya, dan scroll-nya tertahan di dalam kotaknya.
- **Sedang Diputar menumpuk** cover di atas keterangan di bawah 700. Cover diberi lebar **dan** tinggi: sebuah baris grid tidak bisa menghitung tinggi dari `aspect-ratio`, dan akibatnya cover sempat duduk di atas judul — ketahuan lewat pemeriksaan tumpang tindih, bukan lewat mata.

## 2026-09-13 · M6: playlist biasa, playlist pintar, dan M3U8

- **Aturan playlist pintar dikompilasi jadi SQL berparameter, selalu.** `Rules` (JSON) diterjemahkan ke satu statement dengan `?` untuk setiap nilai; tidak ada satu pun nilai dari pengguna yang pernah masuk ke teks SQL-nya. Nama kolom tidak pernah dibangun dari input: setiap `Field` memetakan ke satu ekspresi kolom yang sudah tertulis di kode. Ada tes yang menyimpan `'; DROP TABLE tracks; --` sebagai nilai aturan dan memastikan library-nya utuh setelahnya, dan tes lain yang memastikan `%` diperlakukan sebagai karakter biasa, bukan wildcard (`ESCAPE '\'`).
- **Playlist pintar tidak pernah menyimpan daftar lagunya.** Yang tersimpan hanya aturannya; lagunya ditanyakan ulang setiap kali playlist dibuka, jadi ia otomatis ikut berubah saat library berubah (SPEC §6.3). Batas atasnya 10.000 baris supaya aturan tanpa limit tidak menarik seluruh library sekaligus ke UI.
- **Operator terikat pada jenis kolomnya.** Kolom teks hanya menerima operator teks, kolom angka hanya operator angka, kolom tanggal hanya operator tanggal. Aturan yang tidak cocok ditolak saat dikompilasi, bukan diam-diam dianggap tidak cocok — dan editornya hanya menawarkan operator yang berlaku, jadi aturan yang ditolak backend tidak bisa dibangun dari UI.
- **Aturan "tidak" ikut mencakup lagu yang kolomnya kosong.** "Genre tidak mengandung pop" harus juga memuat lagu tanpa genre; kalau tidak, aturan negatif akan diam-diam membuang lagu yang belum ditandai.
- **Posisi playlist dinomori ulang seluruhnya saat sebuah baris dipindahkan.** `(playlist_id, position)` adalah primary key, jadi menggeser baris satu per satu akan menabrak tetangganya (SQLite tidak menjanjikan urutan baris saat UPDATE). Menulis ulang urutannya sederhana dan jelas benar; panjang playlist tidak sampai membuat itu terasa.
- **Lagu yang sama boleh dua kali dalam satu playlist biasa** (SPEC §6.2), jadi identitas barisnya adalah posisinya, bukan track id-nya.
- **Menghapus lagu dari library menghapusnya dari playlist**, lewat `ON DELETE CASCADE`. Tapi file yang hilang hanya ditandai `missing` dan **tetap ada di playlist**, sesuai SPEC §5.2 — ia baru pergi kalau pengguna sendiri membersihkannya.
- **M3U8 ditulis dengan path relatif kalau bisa**, supaya playlist yang disimpan di sebelah musiknya ikut berpindah bersama musiknya. Selalu UTF-8 tanpa BOM, selalu garis miring depan, dan selalu diakhiri baris baru — itu yang dibaca pemutar lain di kedua sistem. Ekspor dengan path absolut tetap tersedia di lapisan library.
- **Impor melaporkan apa yang tidak ditemukan, tidak membuangnya diam-diam** (SPEC §6.4). `#EXTINF` dibaca hanya untuk tempatnya: tag milik library lebih baik daripada tulisan di file playlist. Path relatif yang naik keluar foldernya (`../`) tetap diikuti, dan di Windows path dibandingkan tanpa memandang besar-kecil huruf.
- **Perintah playlist menulis lewat koneksi pembaca**, bukan lewat thread library. Perubahan playlist adalah perbuatan pengguna sendiri dan harus terlihat begitu perintahnya kembali; databasenya WAL dengan busy timeout, jadi scan yang sedang berjalan tetap bisa membaca sementara transaksi pendek ini di-commit.
- **Satu event untuk daftar playlist** (`library://playlists`). UI memuat ulang daftarnya saat event itu datang, dan juga saat library berubah — karena jumlah lagu playlist pintar ikut berubah tanpa ada yang menyentuh playlist-nya.
- **Antrean bisa disimpan jadi playlist** lewat tombol di panel antrean (SPEC §6.2); namanya diusulkan berisi tanggal hari ini dan tinggal diganti.

### Dua bug yang ditangkap tesnya sebelum ada yang memakainya

- Kolom "folder" memanggil fungsi SQL `parent_of`, padahal yang didaftarkan ke koneksi bernama `onsa_parent`. Setiap aturan folder akan gagal.
- Memindahkan baris playlist menabrak primary key-nya, seperti dijelaskan di atas.

## 2026-09-13 · Jendela yang diminimalkan tidak menimpa sesi (perbaikan bug)

- **Konteks**: ketahuan saat memverifikasi M6. Onsa terbuka sekecil-kecilnya di pojok layar, padahal ditinggalkan dalam jendela besar. Yang tersimpan di sesi: `{"width":0,"height":0,"x":-25600,"y":-25600}`.
- **Akar masalahnya**: sesi disimpan saat jendela kehilangan fokus dan saat ditutup. Jendela yang **diminimalkan** kehilangan fokus juga — dan jendela yang diminimalkan melaporkan ukuran nol dan tempat jauh di luar layar. Itulah yang tersimpan.
- **Keputusan**: `WindowMode` menolak geometri yang tidak layak jadi jendela penuh (`usable`) dan menyimpan jendela terakhir yang layak sebagai gantinya. Selain itu setiap ukuran yang dilewati jendela **selagi terlihat** dicatat, jadi meminimalkan tepat sebelum menutup tidak menghilangkan tempat terakhir yang sungguhan. Strip mini player otomatis ikut tertolak oleh aturan yang sama, karena lebih kecil daripada jendela penuh terkecil.
- Kalau tidak ada satu pun yang layak diingat, sesi menyimpan ukuran bawaan tanpa posisi, sehingga sistem yang menempatkannya.

## 2026-09-14 · Tarik-lepas tidak memakai HTML5, dan satu mekanisme untuk semua

- **Konteks**: dilaporkan pemilik proyek. Mengurutkan playlist dengan tarik-lepas tidak berfungsi; hanya tombol panah yang jalan.
- **Akar masalahnya ada di Tauri, bukan di kode Onsa.** Target file-drop milik Tauri memegang drag loop milik Windows. Dokumentasi Tauri sendiri menyebutnya: *"Disabling it is required to use HTML5 drag and drop on the frontend on Windows"*, dan bawaannya menyala. Onsa membutuhkannya untuk "jatuhkan file ke jendela untuk memutarnya" (SPEC §13), jadi mematikannya bukan pilihan. Panel antrean punya masalah yang sama persis karena memakai API yang sama.
- **Keputusan: satu mekanisme berbasis pointer event** (`ui/src/lib/reorder.ts`), dipakai antrean dan playlist. Pointer event tidak dicegat siapa pun dan berperilaku sama di Windows maupun Linux. Baris membawa nomor urutnya di `data-index`, jadi daftar yang hanya menggambar yang terlihat (antrean) bekerja sama seperti yang menggambar semuanya.
- **Tanpa `setPointerCapture`.** Menangkap pointer akan mengirim klik dan klik-dua-kali ke wadahnya, bukan ke barisnya — dan klik-dua-kali adalah cara memutar sebuah baris. Pendengarnya dipasang di `window` selama penekanan berlangsung.
- **Ada jalan lewat keyboard**: Alt+panah memindahkan baris yang sedang difokus, di antrean maupun di playlist.
- **Tanda jatuh digambar lewat atribut** (`data-drop`, `data-grabbed`) yang dipasang langsung ke elemennya, bukan lewat state reaktif, supaya daftar tervirtualisasi ikut terlayani. Selektornya di CSS memakai `:global(...)` karena Svelte tidak bisa melihat atribut yang dipasang saat berjalan.

## 2026-09-14 · Lebar kolom milik pengguna, dan aturan penyempitan

- **Lebar kolom disimpan per tampilan** (`display.columns` di setelan): Lagu, Album, Artis, Genre, Folder, playlist, dan hasil pencarian masing-masing punya susunannya sendiri. Tampilan yang belum pernah diatur tidak disimpan sama sekali, jadi mengubah bawaan nanti tetap sampai ke orang yang belum pernah berpendapat soal kolom itu.
- **Hanya lebar yang dilepas yang ditulis**, bukan setiap piksel selama menarik.
- **Kolom dibuang hanya kalau benar-benar tidak muat.** Ambang tetap lama (tahun di bawah 880, album 740, artis 560) diganti perhitungan sungguhan: judul boleh menyusut sampai batas minimumnya dulu, baru kolom berprioritas terendah keluar — tahun, lalu album, lalu artis. Judul dan durasi tidak pernah keluar. Akibatnya, pada lebar bawaan sekarang lebih banyak kolom yang bertahan di jendela sempit daripada sebelumnya, dan itu memang lebih baik: dengan lebar yang pasti, kolom tidak lagi bisa saling menindih.
- **Judul memakai `minmax(lantai, 1fr)`**: lebar yang ditarik pengguna jadi lantainya, bukan ukurannya, supaya jendela lebar tidak menyisakan lubang di kanan. Kalau ruangnya kurang dari lantai itu, judul yang mengalah lebih dulu — sampai batas minimumnya sendiri, tidak lebih.
- **Padding baris dan celah antar-sel ikut dihitung.** Dengan kolom `fr` keduanya terserap sendiri; dengan lebar piksel tidak. Tidak menghitungnya membuat kepala tabel menjorok keluar **tepat 88 piksel** (2×14 padding + 6×10 celah) — ketahuan oleh pemeriksa tata letak, bukan oleh mata.
- **Penarik pembatas sengaja menjorok** 7 piksel ke celah di sebelahnya: di situlah garis antara dua kolom berada. Sel kepala karena itu tidak boleh memotong isinya (`overflow: visible`), dan pemeriksa tata letak diberi pengecualian untuk elemen ini, seperti tabel EQ parametrik.
- **Menu kolom menempati kolom sendiri di ujung kanan** (22 piksel), bukan mengambang di atas grid, supaya kepala dan baris memakai kisi yang sama persis.
- **Tes antarmuka masuk ke pemeriksaan.** Bagian yang murni hitungan — di mana sebuah baris mendarat, kolom mana yang muat — diuji dengan `node --test` (`npm test` di `ui/`), dan ikut dijalankan CI. `@types/node` masuk sebagai dependensi pengembangan supaya berkas tesnya ikut diperiksa tipenya.

## 2026-09-14 · Membawa lagu ke playlist, dan playlist di sidebar

- **Membawa dan menjatuhkan memakai dasar yang sama dengan mengurutkan**: pointer event, bukan HTML5 drag-and-drop, karena alasannya sama persis (target file-drop Tauri). Keduanya juga sepakat soal rasanya: sebuah penekanan baru jadi tarikan setelah menempuh jarak tertentu, jadi klik dan klik-dua-kali tetap sampai ke barisnya.
- **Sasaran jatuh mendaftar lewat atribut** (`data-drop-target`), dan yang membawa mencari lewat `elementsFromPoint`. Dengan begitu sasaran tidak perlu tahu apa pun tentang asal muatannya, dan sebaliknya.
- **Yang dibawa adalah satu baris yang ditekan**, bukan seluruh daftar tempatnya berasal. Untuk memasukkan seluruh album atau seluruh artis sekaligus ada tombol tersendiri di kepala halamannya, yang mengirim `PlayContext`-nya apa adanya — backend yang menentukan lagu mana saja, jadi tidak ada daftar yang perlu disusun di UI lebih dulu.
- **Sidebar menampilkan enam playlist terakhir berubah**, lalu "Lihat semua". Enam cukup untuk jadi sasaran jatuh tanpa mendorong pengaturan keluar layar; sisanya satu klik jauhnya. Di mode ikon daftar itu tidak muncul: strip selebar ikon tidak punya tempat untuk nama.
- **Lencana yang mengikuti kursor tidak menerima pointer event** (`pointer-events: none`), supaya ia tidak menutupi sasaran yang ada persis di bawahnya.

## 2026-09-14 · Kunci layanan luar: dari mana, dan apa yang boleh dilihat

- **Satu variabel lingkungan per layanan**, dinamai seperti kunci Last.fm: `ONSA_ACOUSTID_API_KEY`.
- **Tiga sumber, yang pertama menang**: (1) kunci yang diketik pengguna di Pengaturan dan disimpan di database miliknya sendiri, (2) variabel lingkungan aplikasi yang sedang berjalan, (3) variabel lingkungan mesin yang mem-build (lewat `option_env!`). Kunci kosong dianggap tidak ada, jadi mengosongkan kolomnya jatuh kembali ke sumber berikutnya.
- **Kunci tidak pernah kembali ke antarmuka.** UI bisa menulisnya dan bisa bertanya *apakah* ada dan *dari mana*, tapi tidak pernah membacanya lagi. Yang tidak pernah meninggalkan backend tidak bisa berakhir di log atau laporan. Ada tes yang memeriksa bahwa JSON statusnya tidak memuat nilai kuncinya.
- **Log hanya mencatat bahwa sebuah kunci tersimpan**, bukan kuncinya (`acoustid=true`).
- **AcoustID punya dua jenis kunci, dan yang dibutuhkan adalah yang application.** Dokumentasi web service-nya menyebut `client` sebagai *"application's API key"* yang wajib untuk `/v2/lookup`, dan `user` sebagai *"user's API key"* yang hanya tambahan untuk `/v2/submit`, dengan catatan tegas: *"You should not store this key in your application code, each user should provide their own"*. Onsa hanya melakukan lookup, jadi yang dipakai adalah kunci aplikasi dari `acoustid.org/new-application`.
- **Fitur internet mati secara bawaan** (`MetadataPrefs.online = false`). Persetujuan pengguna adalah syarat, jadi keadaan awalnya bukan menyala.
- **Perintah uji ada di `onsa-cli`, bukan di aplikasi**: `onsa-cli acoustid-check` membaca variabel lingkungan dan melaporkan ada/tidak, jumlah karakter, dan keluhan yang lazim (masih ada tanda kutip, ada spasi di dalamnya, ada karakter yang bukan milik kunci AcoustID). Jumlah karakter bukan isi kuncinya dan itulah yang menangkap tempelan yang terpotong.

## 2026-09-14 · Klien HTTP untuk seluruh proyek: reqwest dengan rustls

- **Konteks**: SPEC tidak menyebut klien HTTP di mana pun, padahal M7 (MusicBrainz, AcoustID, Cover Art Archive), M8 (LRCLIB), M9 (Last.fm), dan M10 (unduh binary) semuanya membutuhkannya. Karena ini lintas milestone, diputuskan bersama pemilik proyek dan dimasukkan ke SPEC §1 sebagai keputusan terkunci.
- **`reqwest`, dengan TLS bawaannya.** Tauri sendiri sudah mengompilasi reqwest, jadi crate-nya bukan tambahan; yang baru hanya backend TLS-nya. Ternyata **reqwest 0.13 memakai rustls di fitur bawaannya** — Tauri-lah yang mematikannya (`default-features = false`), yang membuat pohon dependensi tampak tanpa TLS sama sekali. Menyalakan fitur bawaan cukup untuk mendapatkan rustls, dan tidak ada OpenSSL maupun native-tls yang masuk (diperiksa di `Cargo.lock`).
- **Blocking, bukan async.** Tidak ada permintaan jaringan di Onsa yang perlu ditunggu di thread yang penting: library punya thread sendiri, perintah yang lama menyerahkan kerjanya ke `spawn_blocking`, dan mesin audio tidak pernah menyentuh jaringan. Klien blocking membuat kode pemanggilnya lurus, dan aturan "jangan panggil dari thread runtime async" ditulis di modulnya.
- **Aturan yang berlaku di semua permintaan**, satu tempat di `src-tauri/src/net.rs`:
  - **User-Agent** `Onsa/<versi> ( <url repo> )`, yang diminta MusicBrainz (SPEC §8);
  - **timeout koneksi 10 detik dan timeout total 30 detik**;
  - **batas ukuran jawaban 8 MB**, diperiksa dua kali: panjang yang diklaim server, lalu pembacaannya sendiri dibatasi — server yang berbohong soal panjang tetap tidak bisa membuat Onsa membaca selamanya;
  - **maksimal 3 redirect**;
  - **kegagalan dikembalikan sebagai nilai**, tidak pernah panic. Klien yang gagal dibangun pun mengembalikan `None`, dan fitur yang membutuhkannya berkata "tidak tersedia".
- **URL tidak pernah masuk log.** Kunci API hidup di query string, jadi pesan error dibersihkan dari URL-nya lebih dulu. Ada tesnya: sebuah error sungguhan dengan kunci di URL-nya harus keluar tanpa kunci itu.
- **Modul ini tumbuh bersama pemakainya.** Yang ada sekarang hanya yang benar-benar dipanggil; batas unduhan dan pembungkus permintaan yang lebih lengkap menyusul bersama pemakai pertamanya di M7 dan M10, supaya tidak ada kode mati yang menunggu.
- **Uji kunci AcoustID tanpa membaca audio**: lookup lewat `trackid` tidak membutuhkan fingerprint, jadi satu-satunya hal yang benar-benar ditanyakan permintaan itu adalah kuncinya. AcoustID tidak mendokumentasikan kode error-nya, jadi jawabannya dibaca apa adanya: `status: ok` berarti kunci lolos, error yang menyebut "api key" berarti tidak, dan error tentang hal lain tetap berarti kuncinya lolos — ia sudah sampai ke tahap mengeluhkan sisa permintaannya.
- **Tombol "Coba kunci" menghormati sakelar internet.** Selama "Ambil metadata dari internet" mati, tombol itu tidak menghubungi apa pun dan berkata begitu. "Bisa dimatikan total" berarti total.

## 2026-09-14 · Kolom aturan tentang file itu sendiri, dan pratinjau yang menampilkan lagunya

- **Diminta pemilik proyek** untuk mengumpulkan file unduhan yang tagnya kosong, sebagai bahan perapian di M7.
- **Lima kolom baru**: sample rate, kedalaman bit, bitrate (ketiganya angka), serta "cover" dan "tag artis" sebagai pertanyaan ya-atau-tidak.
- **Jenis kolom baru, `Flag`**, dengan dua operator sendiri (`yes` dan `no`) dan **tanpa nilai**: pertanyaannya sudah utuh di perbandingannya. Editor tidak menampilkan kolom nilai untuk kolom semacam ini, dan aturannya tidak mengikat satu parameter pun.
- **"Tag artis" berarti tag yang berisi sesuatu**: `TRIM(artist)` yang kosong dihitung tidak ada, karena tag berisi spasi persis sama tidak bergunanya dengan tag yang hilang.
- **Angka yang tidak ada sekarang dihitung "bukan angka itu".** Sebelumnya `tahun != 2000` melewatkan lagu yang tahunnya kosong, karena perbandingan dengan NULL di SQL menghasilkan NULL. Sekarang `Ne` ditulis `(kolom IS NULL OR kolom <> ?)`, sejalan dengan aturan teks "tidak mengandung" yang sudah lebih dulu begitu. Ini mengubah perilaku `!=` pada kolom tahun juga, dan ke arah yang benar.
- **Pratinjau menampilkan delapan lagu pertama**, bukan hanya jumlahnya, supaya aturannya bisa dilihat mengenai lagu yang dimaksud — bukan sekadar dihitung.

## 2026-09-14 · Satu tempat untuk mengambil nama file dari sebuah path

- Tujuh komponen masing-masing punya salinan `fileName()` yang sama. Salah satunya ditulis `/[\/]/` alih-alih `/[\/]/`, sehingga path Windows tidak pernah terpotong dan pratinjau aturan menampilkan `C:\Users\...\lagu.mp3` utuh sebagai judul.
- Sekarang fungsinya satu, di `ui/src/lib/format.ts`, **dengan tesnya sendiri** untuk path Windows, path Linux, path campuran, dan string yang memang sudah berupa nama file.
- Tesnya bukan hiasan: kesalahan yang sama terjadi **dua kali** dalam satu sesi, keduanya karena satu backslash hilang saat berkas ditulis, dan keduanya terlihat benar sampai sebuah path Windows melewatinya.

## 2026-09-14 · Pengaman sebelum metadata otomatis menyentuh library

Diminta pemilik proyek: pengaman dulu, baru jaringan. Semua di bawah ini ada dan teruji **sebelum** ada satu pun penulisan massal.

- **Batalkan bekerja per batch, bukan per langkah.** Satu kali jalan adalah satu batch; membatalkan setengahnya lebih buruk daripada kedua ujungnya. Setiap langkah dicatat di `edit_steps` dengan nilai **sebelum** dan **sesudah**, dan pembatalan berjalan mundur dari langkah terakhir.
- **Urutan mundurnya penting.** Sebuah file yang di-retag lalu dipindah harus dipulihkan dengan urutan terbalik: tagnya dikembalikan selagi file masih memakai nama barunya, baru namanya dikembalikan. Itulah sebabnya langkah diurutkan `position DESC`.
- **`track_id` di jurnal sengaja bukan foreign key.** Catatan tentang apa yang terjadi harus hidup lebih lama daripada baris track-nya: sebuah file bisa keluar dari library dan tetap perlu dikembalikan namanya.
- **Tiga lapis, dan pembatalan menuruni tangga yang sama.** Editan masuk `overrides` dulu (tidak ada file yang tersentuh), "tulis ke file" adalah aksi kedua, memindahkan file aksi ketiga. Ini yang diminta SPEC §8, dan kebetulan juga membuat lapisan yang paling sering dipakai adalah yang paling murah dibatalkan.
- **Run yang tidak mengubah apa pun tidak dicatat.** Usulan yang isinya sama dengan yang sudah ada bukan perubahan, jadi tidak meninggalkan langkah — membatalkan run tidak lantas "mengembalikan" sesuatu yang tidak pernah diubah siapa pun.
- **Cakupan folder diuji terhadap path yang sudah dirapikan**, sehingga `salinan/../asli/lagu.mp3` tidak bisa menyelinap, dan folder bertetangga bernama mirip (`salinan-lama`) bukan bagian dari `salinan`. Folder itu sendiri bukan file di dalamnya. Di Windows perbandingannya mengabaikan besar-kecil huruf.
- **Cakupan diperiksa dua kali untuk pemindahan**: sekali saat rencana disusun, sekali lagi saat rencana dijalankan. Sebuah rencana bisa dibuat, disimpan, lalu dijalankan belakangan.
- **Batas per sekali jalan 50, dengan langit-langit keras 500.** Yang menentukan bukan kemampuan mesin melainkan kemampuan orang membaca ulang dan membatalkannya kalau ada yang salah.
- **Penulisan ke file dibaca ulang sebelum menggantikan aslinya.** Salinan sementara ditulis, lalu dibaca kembali; kalau tidak berisi apa yang diminta, salinan itu dibuang dan file aslinya tidak pernah tersentuh. Ini bukan kehati-hatian teoretis: lofty **kehilangan tag ID3v2 di dalam WAV pada penulisan kedua berturut-turut** — terlihat langsung saat menulis di tempat. Pendekatan salin-lalu-ganti menghindarinya, dan pembacaan ulang menangkapnya kalau kasus serupa muncul lagi.
- **Nilai angka dibandingkan sebagai angka** saat pembacaan ulang: tag yang diberi `05` mengembalikan `5`, dan itu nomor trek yang sama, bukan penulisan yang gagal.
- **Nilai ditulis ke semua tag yang dipunyai file.** File yang memegang ID3v2 sekaligus RIFF INFO kalau tidak begitu akan bertentangan dengan dirinya sendiri, dan menentukan mana yang dipercaya pemutar lain bukan hak Onsa.
- **Rename selalu punya dry-run.** Rencananya menyebutkan asal, tujuan, dan alasan sebuah file tidak bisa dipindah — dua lagu yang akan mendarat di nama yang sama, atau nama yang sudah ditempati. Yang bentrok tetap ditampilkan, tidak dibuang diam-diam, dan tidak ikut dijalankan.
- **Pemisah path di dalam nilai tag ikut diganti.** `AC/DC` tidak boleh berubah menjadi dua folder: bentuk path ditentukan polanya, bukan tagnya.
- **Usulan berkeyakinan rendah tidak tercentang.** Ambangnya 0,85. Di bawah itu usulannya tetap ditampilkan untuk dibaca, tapi tidak satu pun field-nya tercentang — menekan "terapkan" tanpa membaca tidak mengubah apa-apa. Field yang mengusulkan persis nilai yang sudah ada juga tidak pernah tercentang.
- **Batas laju ditunggu di thread yang meminta**, bukan dijadwalkan. Thread itu selalu thread pekerja, jadi antrean lookup memperlambat dirinya sendiri, bukan hal yang sedang dilihat pengguna. MusicBrainz 1 permintaan per detik (SPEC §8), AcoustID 3 per detik sesuai dokumentasinya.

## 2026-09-14 · Halaman Rapikan: cakupan yang selalu terlihat, ringkasan sebelum tombol

- **`ONSA_DATA_DIR` memindahkan database, cover, dan log sekaligus.** Dibuat supaya pengujian bisa berjalan terhadap library sekali pakai tanpa pernah membuka library sungguhan pemilik proyek — dan nanti berguna lagi untuk build portable (M12). Satu variabel memindahkan ketiganya, karena library tanpa cover-nya bukan library yang sama.
- **Cakupan disimpan, bukan ditanyakan tiap kali.** Folder yang sedang dibatasi adalah satu-satunya hal yang tidak boleh diragukan, jadi ia harus bisa ditampilkan terus-menerus, juga setelah aplikasi dibuka lagi.
- **Spanduk cakupan diberi warna menurut isinya**: dibatasi folder memakai warna "aktif", sementara "seluruh library" memakai warna peringatan beserta satu kalimat yang menyebutkan akibatnya. Keadaan yang lebih berbahaya harus terlihat lebih berbahaya.
- **Nama folder ditampilkan lebih dulu, path lengkapnya di bawahnya dan dibungkus, bukan dipotong.** Path yang dipotong di tengah menyembunyikan justru ujungnya — bagian yang membedakan satu folder dari yang lain.
- **Tombol terapkan milik komponen ringkasan**, dan secara struktur berada di bawah angka-angkanya. Ringkasan yang harus digulir balik untuk dibaca adalah ringkasan yang tidak dibaca.
- **Ringkasan basi dihapus begitu permintaannya berubah.** Mengganti field, nilai, pola, atau folder tujuan langsung mengosongkan ringkasan; ringkasan basi di atas tombol terapkan persis hal yang harus dihindari.
- **Rencana rename disusun ulang di backend saat diterapkan**, bukan diambil dari antarmuka. Nama yang keburu ditempati sejak rencana dibuat ketahuan sekarang, bukan dipercaya dari semenit lalu.
- **Tujuan rename ditampilkan relatif terhadap folder tujuan.** Semua baris berawalan sama dan terlalu panjang untuk dibaca utuh; yang membedakan satu baris dari yang lain ada di ujungnya.
- **Menulis file dan memindahkan file berjalan di `spawn_blocking`.** Membaca dan menulis ratusan file bukan pekerjaan thread yang menjawab antarmuka.

## 2026-09-14 · Path tidak lagi dipotong sendiri-sendiri di komponen

- Regex pemisah path ditulis ulang di berbagai komponen, dan **empat kali dalam satu sesi sebuah backslash hilang saat berkasnya ditulis** (`/[\/]/` alih-alih `/[\\/]/`). Tiap kali hasilnya terlihat benar sampai sebuah path Windows melewatinya, lalu path utuh muncul di tempat nama berkas seharusnya.
- Sekarang `fileName()` dan `relativeTo()` ada satu-satunya di `ui/src/lib/format.ts`, **dengan tesnya**, dan tidak ada komponen yang menulis regex path lagi. Tesnya yang menangkap kesalahan itu, bukan mata.

## 2026-09-15 · AcoustID, MusicBrainz, dan Cover Art Archive lewat pintu yang sama

- **Usulan dari internet tidak punya jalur terapkan sendiri.** Pencocokan hanya menghasilkan daftar; yang dicentang dikirim ke `tidy_preview_edits` dan `tidy_apply_edits` — perintah yang sama persis dengan nilai yang diketik tangan. Jadi cakupan folder, ringkasan sebelum tombol, dan riwayat yang bisa dibatalkan berlaku otomatis, bukan karena diingat untuk diberlakukan lagi.
- **Pengelola program luar dibuat sekali, di `onsa-downloader`.** `fpcalc` (M7) dan yt-dlp, ffmpeg, Deno (M10) adalah persoalan yang sama: array argumen tanpa shell, `CREATE_NO_WINDOW` di Windows, tenggat waktu dengan kill di ujungnya, dan keluaran dibaca di thread sendiri supaya pipa yang penuh tidak membuat Onsa menunggu selamanya. Urutan pencarian: pilihan pengguna, folder `bin` milik Onsa, lalu PATH sistem (SPEC §7.1).
- **Mengunduh binary-nya sendiri ditunda ke M10.** Di sana ffmpeg, Deno, dan yt-dlp butuh pembongkaran arsip (zip, tar.gz, tar.xz) beserta alur persetujuan dan checksum-nya. Membuat setengahnya sekarang untuk satu program berarti membuatnya dua kali. Untuk M7, fpcalc ditunjuk lewat Pengaturan atau diambil dari PATH, dan kalau tidak ada, hanya lagu yang sudah bertag yang bisa dicari — dikatakan di layar, bukan gagal diam-diam.
- **Sidik suara tidak mengirim audio.** Yang dikirim ke AcoustID adalah ringkasan Chromaprint, panjang lagu, dan API key. Ringkasan itu tidak bisa dikembalikan menjadi rekamannya.
- **Tingkat keyakinan menentukan perilaku, bukan sekadar ditampilkan.** Sidik suara memakai skor AcoustID apa adanya. Pencarian teks MusicBrainz memakai skornya sendiri, **tapi ditahan di bawah 0,85 kalau hasilnya tidak sama dengan judul *dan* artis yang ada di file** — skor pencarian mengatakan dua teks mirip, bukan bahwa ini rekaman yang benar. Tebakan dari nama file bernilai 0,6 (ada artis dan judul) atau 0,35 (judul saja), dan hasil MusicBrainz yang ditanyakan berdasarkan tebakan itu dikalikan dengan nilai tebakannya — rantai hanya sekuat mata rantai terlemahnya.
- **Dua sumber yang berbeda: keduanya ditampilkan, tidak ada yang tercentang.** Itu baris yang harus diputuskan orang, dan memilih salah satunya diam-diam berarti mesin memutuskan sambil tampak tidak memutuskan.
- **Tapi yang terlalu lemah untuk ditampilkan tidak bisa menghalangi.** Berkas bernama `03 kosong` akan mengaku berjudul "kosong"; kalau itu dihitung sebagai "sumber yang berbeda", hampir setiap lagu tanpa tag harus diputuskan satu per satu — padahal justru itu yang mau dibantu. Jadi hanya usulan di atas 0,5 yang bisa berselisih. Perbandingannya mengabaikan besar-kecil huruf dan tanda baca: "BANG BANG" dan "Bang Bang" bukan perselisihan.
- **Satu baris bisa membawa usulan sekaligus keluhan.** Berkas yang suaranya tidak terbaca tetap punya nama yang bisa dibaca; barisnya menyebut keduanya.
- **Cover diambil sekali per rilis, bukan sekali per lagu**, disimpan di `cache/covers/proposed/` dengan nama hash gambarnya, dan disajikan lewat protokol `onsa://` — bukan base64 di dalam event (SPEC §2). Menyetujuinya tidak mengunduh ulang apa pun. Nama yang dipakai di path harus hash buatan Onsa sendiri; selain itu tidak dibaca.
- **Cover masuk ke database, bukan ke dalam file.** Ia berdiri di lapisan yang sama dengan `overrides`: murah dibatalkan, dan "tulis ke file" tetap aksi terpisah. Menanamkan gambar ke dalam tag belum dikerjakan.
- **Mati berarti mati, termasuk yang sedang berjalan.** Mematikan fitur internet menghentikan run yang sedang jalan. Yang sudah ditemukan tetap ada — dipegang aplikasi, bukan thread-nya, jadi berhenti, gagal, atau layanan yang mati di tengah jalan tidak menghapus lagu-lagu yang sudah selesai.
- **Alamat layanan bisa dipindahkan ke mesin ini, dan hanya ke mesin ini.** `ONSA_ACOUSTID_URL`, `ONSA_MUSICBRAINZ_URL`, dan `ONSA_COVERART_URL` hanya dipatuhi kalau menunjuk ke loopback; selain itu diabaikan dan dicatat di log. Dengan begitu seluruh alurnya bisa diuji terhadap build rilis — lewat HTTP sungguhan, klien yang sama, batas laju yang sama — tanpa key, tanpa internet, dan tanpa menyentuh musik siapa pun; sementara sebuah env var tidak bisa dipakai mengirim key ke tempat baru.
- **Nilai tag tidak bisa menjadi bagian dari query.** Judul dan artis masuk ke pencarian MusicBrainz sebagai satu frasa berkutip, dengan tanda kutip dan backslash dibuang lebih dulu. Id MusicBrainz yang masuk ke path harus berbentuk id; selain itu tidak diminta.

## 2026-09-15 · Perapihan otomatis: aturan yang malu-malu

- **Tanpa jaringan sama sekali.** Ini library membaca dirinya sendiri: sisa nama unduhan, huruf besar-kecil, cara menulis `feat.`, dan nama yang tertulis beda-beda. Hasilnya usulan, dan diterapkan lewat perintah yang sama dengan editan manual.
- **Yang terlihat disengaja tidak disentuh.** Teks yang sudah mencampur huruf besar dan kecil (`iPhone`, `dArkSide`), kata yang mengandung angka (`MP3`, `1985`), dan aksara yang tidak punya huruf besar-kecil (`夜明けのうた`) dilewati. Perapih yang menimpa kesengajaan lebih buruk daripada tidak ada perapih.
- **Satu kata bukan teriakan.** `AC/DC`, `LILITH`, `deadmau5` — satu kata dalam satu jenis huruf sama seringnya merupakan cara menulis nama. Usulan huruf besar-kecil hanya untuk frasa, minimal dua kata. Ini ditemukan dengan melihat daftarnya sendiri: `AC/DC → Ac/Dc` muncul di layar, dan itu jelas salah.
- **Kata yang menonjol tetap menonjol.** Di teks yang tidak semuanya huruf besar, kata yang seluruhnya huruf besar (`DJ`, `MINA`) dibiarkan — ia ditulis begitu supaya menonjol. Tapi di teks yang *semuanya* huruf besar, tidak ada yang menonjol, jadi aturan itu tidak berlaku; kalau tidak, `THE END OF THE LINE` hanya akan separuh dirapikan.
- **Penulisan nama ditentukan oleh library, bukan oleh Onsa.** Ejaan dikelompokkan dengan mengabaikan huruf besar-kecil, spasi, dan tanda baca; yang menang adalah ejaan yang dipakai paling banyak lagu — dan selalu ejaan yang memang sudah ada, tidak pernah dikarang. **Seri berarti tidak ada usulan**: kalau library sendiri belum memutuskan, Onsa apalagi.
- **Penulisan nama dihitung dari seluruh library**, bukan dari folder cakupan saja: sepuluh lagu tidak bisa menentukan ejaan mana yang lazim. Yang diusulkan berubah tetap hanya lagu di dalam folder.
- **Nama yang menang tidak diperbaiki huruf besar-kecilnya lagi.** Kalau library-nya menulis `LILITH` di mana-mana, itu ejaannya. Mengoreksinya sesudah itu berarti Onsa berdebat dengan library.
- **Usulan huruf besar-kecil tidak tercentang otomatis**, termasuk kalau di baris yang sama ada perbaikan lain — nilai yang diterapkan adalah hasil rapi seutuhnya, huruf besar-kecil termasuk. Sisanya (sisa unduhan, penulisan `feat.`, penulisan nama, artis album kosong) tercentang.
- **Artis album kosong diisi dengan artis utama** (bagian sebelum `feat.`), supaya satu album tidak terpecah menjadi empat album satu lagu.
- **Memisahkan artis kolaborasi menjadi beberapa artis belum dikerjakan.** Itu butuh library yang tahu satu lagu bisa punya beberapa artis, bukan satu teks — perubahan skema tersendiri. Yang dikerjakan sekarang: penulisan kreditnya diseragamkan dan album difilekan di bawah artis utamanya.

## 2026-09-18 · Skema tema diperdalam, dan tiga tema terang

- **Kosakatanya yang diperdalam, bukan temanya yang di-hardcode.** Supaya sebuah tema bisa tampak dicetak-timbul, berbaris, atau berbilah judul, yang ditambah adalah kosakata skema (§9.3) — bukan kode yang tahu nama tema tertentu. Aturan yang dipegang: kalau sebuah tema butuh sesuatu yang belum ada di skema, skemanya yang diperdalam.
- **Warna tepi (`color.edge`) adalah kuncinya.** Satu sisi kena cahaya, satu sisi tidak. Dengan dua token itu, tombol, panel, scrollbar, tooltip, dan dialog bisa tampak moulded tanpa satu pun aturan CSS yang menyebut nama tema.
- **Semua bawaan baru harus persis seperti sebelumnya.** Tiap field yang ditambahkan default-nya sama dengan tampilan Onsa sebelum field itu ada, dan ada tesnya — kalau tidak, setiap tema yang sudah ditulis orang akan berubah sendiri begitu Onsa diperbarui. `rows` default-nya `plain` justru karena daftar lagu Onsa memang tidak bergaris.
- **Tema boleh mengatur tempo, tidak boleh mengatur perangai.** `motion.fast` dan `motion.slow` dijepit ke rentang yang tetap cepat, dan keempat kurva yang tersedia berhenti tanpa memantul (SPEC §9.1). Ada tes yang membuktikan titik kontrol tiap kurva tidak melewati 0–1.
- **Onsa menggambar tooltip-nya sendiri** untuk catatan pendek di atas instrumen, karena tooltip milik sistem tidak bisa ditema. Tooltip sistem tetap dipakai untuk path panjang: menunggu sebentar lalu membungkus teks adalah yang orang harapkan dari nama berkas.
- **Garis-belang mengikuti nomor baris, bukan urutan baris yang sedang digambar.** Daftar lagu hanya menggambar yang terlihat; belang yang ikut bergeser saat digulir lebih buruk daripada tidak ada belang.
- **Bilah judul dialog memakai warna `adjustable`, tulisannya memakai warna `surface.body`.** Keduanya dipunyai setiap tema dan jaraknya sejauh warna tema itu sendiri, jadi namanya terbaca entah temanya terang atau gelap. Diperiksa di keenam tema.

### Tiga tema terang

- **Keputusan pemilik proyek (2026-09-18)**: tema terang boleh, dan ikut dibundel. SPEC §1 diperbarui menjadi enam tema bawaan (tiga gelap, tiga terang); butir "tema terang dan tema tambahan" dihapus dari §16. Onsa tetap membuka dengan tema gelap.
- **Terinspirasi, bukan meniru.** Tidak ada logo, ikon, wallpaper, atau aset asli dari mana pun. Yang diambil adalah *watak*: kantor awal 2000-an yang bersudut siku dan bertepi timbul, plastik bening milenium, dan pagi bersalju di utara. Nama temanya pun tidak menyebut produk atau negara mana pun.
- **Tidak ada font baru.** Ketiganya memakai font yang sudah dibundel (Barlow, Barlow Condensed, B612, B612 Mono, Chakra Petch, Share Tech Mono), dipilih ulang untuk masing-masing watak. Menambah font berarti mengunduh berkas baru dan menambah lisensi baru ke repo; memilih ulang yang sudah ada memberi tiga suara yang berbeda tanpa keduanya.
- **Tema terang tidak butuh CSS baru.** Seluruh antarmuka sudah memakai token, jadi yang berubah hanya nilainya. Yang diperiksa: panel benar-benar terang, teks benar-benar gelap (ada tesnya), dan pemeriksa tata letak dijalankan di tema terang berscrollbar lebar.

## 2026-09-18 · Urutan milestone diubah pemilik proyek

- **Keputusan**: sesudah M7a, yang dikerjakan adalah **pengambil binary eksternal dari M10** (unduh, verifikasi checksum, bongkar arsip) dengan **yt-dlp sebagai konsumen pertama**, lalu **integrasi yt-dlp** itu sendiri, baru **M8 (lirik)**. **M9 (scrobble) dilewati**, tanpa tanggal.
- **Alasan pemilik proyek**: empat hal yang menentukan rilis pertama adalah tema, tata letak, lirik, dan yt-dlp. Dua yang pertama sudah selesai.
- Ini menyimpang dari `CLAUDE.md` ("kerjakan milestone secara berurutan"). Dicatat di sini supaya jejaknya jujur, bukan supaya aturannya dianggap tidak ada.
- **M7 ditutup sebagai M7a**; sisa §8 (hapus/ekspor sampul, menanam sampul ke berkas, aturan 1200 px, "(beragam)", tiga field yang belum bisa di-override) menjadi **M7b**, dikerjakan setelah M10 penuh. **Editor tag satuan pindah ke M8**, karena lirik adalah salah satu field yang diedit di sana dan membangun editornya dua kali tidak masuk akal.
- **Deno dan ffmpeg menunggu M10 penuh.** Pengambil binary yang dikerjakan sekarang mengambil **berkas tunggal** saja — yt-dlp memang berkas tunggal dengan `SHA2-256SUMS` di rilisnya — jadi tidak ada dependensi baru yang ditambahkan. Keputusan soal pembongkar zip/tar.xz diambil di M10 penuh, bukan sekarang.
- **Job Object di Windows ikut dalam integrasi yt-dlp**, tidak ditunda: tanpa itu kriteria selesai M10 ("tombol batal menghentikan semua proses turunan") tidak terpenuhi. Di Linux process group sudah dipasang sejak pengelola program luar dibuat.
- **Halaman Unduhan dibuat sekarang**, dan daftar persetujuan §7.1 tinggal di sana sejak awal — tidak menumpang di Pengaturan, supaya tidak dipindahkan dua kali.

## 2026-09-18 · Utang yang sengaja dibiarkan, supaya tidak terlupa

- **Prioritas format unduhan tetap `bestaudio[ext=m4a]/bestaudio`** sesuai SPEC §7.2, dan **akan diubah menjadi `bestaudio` di M11**, setelah decoder Opus ada. Sampai saat itu Onsa mengunduh m4a dengan sengaja, bukan karena lupa. Kriteria selesai M11 ("file Opus hasil yt-dlp bisa diputar gapless") justru baru bisa diuji setelah pengunduh ada, jadi urutan yang diubah ini membantu yang satu itu.
- **Nomor migrasi mengikuti urutan pengerjaan, bukan nomor milestone.** Antrean unduhan mendapat versi berikutnya yang kosong, dan lirik mendapat versi sesudahnya — jadi nomor migrasi tidak lagi sejajar dengan nomor milestone. Yang menentukan tetap satu hal: migrasi yang sudah diterapkan tidak pernah diubah.
- **M9 dilewati, dan tidak ada pola penyimpanan rahasia kedua yang dibangun sekarang.** Keyring menunggu M9; `keys.rs` tetap satu-satunya jalan (Pengaturan → env aplikasi → env build). Menyatukannya dengan keyring adalah urusan M9.

## 2026-09-18 · Mengunduh: apa yang dipegang di mana

- **Yang memasang tidak pernah bicara ke jaringan.** `onsa-downloader::install` menyebutkan sumber resmi, membaca daftar checksum, dan menaruh berkasnya; `src-tauri` yang mengambil, dengan klien HTTP yang sama dengan seluruh proyek (SPEC §1). Pembagian yang sama dengan sampul: yang mengambil ada di satu tempat, yang tahu untuk apa ada di tempat lain.
- **Sumber rilis ditulis di kode, bukan diambil dari yang diunduh.** URL, nama berkas yang dicari di daftar checksum, dan perkiraan ukurannya semuanya tetap. Tidak ada yang bisa mengarahkan Onsa ke berkas lain.
- **Checksum diambil lebih dulu, baru berkasnya.** Mengunduh 18 MB untuk kemudian menemukan tidak ada yang bisa dipakai membandingkan adalah unduhan yang terbuang.
- **Yang tidak cocok tidak ditulis ke mana pun**, bahkan tidak untuk dilihat. Binary yang tidak bisa dijamin Onsa bukan binary yang pantas disimpan.
- **Argumen yt-dlp disusun di satu tempat** (`ytdlp::arguments`), supaya bisa dibaca sekali pandang — dan supaya prioritas format yang harus berubah di M11 adalah satu baris, bukan pencarian.
- **Satu-satunya sumber nama berkas hasil adalah `--print after_move:filepath`.** Menebaknya dari pola keluaran berarti menebak apa yang dilakukan yt-dlp terhadap nama yang mengandung karakter aneh.
- **Baris yang tidak dikenali masuk log dan tidak menggagalkan apa pun** (SPEC §7.2). yt-dlp berbicara banyak; hanya dua bentuk baris yang berarti bagi Onsa.
- **Penghentian memakai Job Object di Windows dan process group di Linux**, dan keduanya dibuat sejak proses dijalankan, bukan dicari saat hendak dihentikan. Job Object-nya diberi `KILL_ON_JOB_CLOSE`, jadi unduhan tidak hidup lebih lama daripada Onsa yang memulainya. Tidak ada dependensi baru: `windows-sys` dan `libc` sudah ada di pohon dependensi lewat Tauri dan cpal.
- **Hasil unduhan ditaruh di dalam folder library**, di subfolder `Unduhan`, supaya ia muncul di library dengan sendirinya. Kalau belum ada folder library sama sekali, Onsa menolak mengunduh alih-alih mengarang tempat: berkas yang tidak diminta, di tempat yang tidak dipilih, lebih buruk daripada penolakan yang jelas.
- **Satu unduhan pada satu waktu untuk sekarang.** Antrean paralel dan antrean yang disimpan di database adalah M10b.

## 2026-09-18 · Lirik: apa yang diingat, dan siapa yang memegang apa

- **Yang dekat dibaca ulang, yang jauh diingat.** `.lrc` di sebelah lagu dan lirik di dalam tag dibaca tiap kali lagu berganti; hanya jawaban dari internet yang masuk cache. Membaca berkas teks kecil lebih murah daripada memutuskan apakah yang diingat tentangnya masih benar.
- **"Tidak ada liriknya" juga diingat**, supaya lagu yang memang tak berlirik tidak ditanyakan tiap kali diputar. Tapi **layanan yang tidak bisa dihubungi bukan jawaban**: tidak ada yang diingat, dan lagunya ditanyakan lagi lain kali. Itu sebabnya `net::ask_json` kini mengembalikan status bersama isinya — menelan status membuat layanan yang tumbang tak bisa dibedakan dari layanan yang berkata tidak tahu.
- **Cache dan offset dalam satu baris, tapi umurnya berbeda.** Offset yang disetel dengan telinga milik lagunya, bukan milik jawabannya: mengganti atau melupakan lirik tidak menghapusnya.
- **`[offset:]` milik berkas diterapkan saat parsing**, jadi yang tersisa hanya satu offset — milik pendengar, dengan satu arah: positif berarti lirik datang lebih lambat. Dua offset dengan tanda berlawanan adalah jebakan bagi siapa pun yang membaca kodenya nanti.
- **Lirik adalah field tag biasa** (`overrides`), bukan penyimpanan tersendiri. Dengan begitu menyuntingnya lewat jalan yang sama dengan judul: disimpan di Onsa dulu, masuk riwayat yang sama, bisa dibatalkan, dan "tulis ke berkas" tetap tombol terpisah.
- **Dua nama untuk satu field.** ID3 menyimpan lirik di `USLT` (lofty menyebutnya `UnsyncLyrics`); Vorbis dan MP4 memakai nama biasa. Keduanya dibersihkan lalu yang diterima tag itulah yang ditulis, jadi tidak ada berkas yang menyimpan lirik baru di satu tempat dan lirik lama di tempat lain. Format yang tidak bisa menampung keduanya (RIFF INFO di WAV) membuat penulisan **ditolak** — pemeriksaan baca-ulang yang sudah ada menangkapnya, dan berkas aslinya utuh.
- **Editor tag satuan dijepit ke folder lagunya sendiri**, dengan batas satu lagu. Editor yang terbuka atas satu lagu tidak punya cara menyentuh yang lain, bahkan karena salah ketik.
- **Parser LRC memaafkan, bukan menolak.** Berkas lirik ditulis tangan dan oleh seratus program berbeda. Yang tidak terbaca tetap menjadi baris teks; tidak ada lagu yang kehilangan liriknya karena satu tanda kurung.
- **Batas ukuran `.lrc` 512 KiB.** Lirik lagu terpanjang beberapa kilobyte; yang seratus kali lipat itu berkas lain yang kebetulan berakhiran `.lrc`.

## 2026-09-19 · Penyiapan v1: janji yang ditepati atau dicabut

Sisiran seluruh antarmuka sebelum rilis, mencari hal yang mengarah ke fitur v1.1. Keputusan pemilik proyek atas temuannya:

- **Unduhan jalan tanpa ffmpeg.** `-x`, `--embed-metadata`, dan `--embed-thumbnail` semuanya pekerjaan ffmpeg, dan mengirimnya ke mesin yang tidak punya ffmpeg **menggagalkan seluruh unduhan** — termasuk format "Asli" yang tidak mengonversi apa pun. Sekarang ketiganya hanya dikirim bila ada ffmpeg. Tanpa ffmpeg audionya diambil apa adanya: tanpa tag tertanam, tanpa sampul, tanpa konversi — dan halamannya mengatakan itu di tempat pilihannya dibuat.
- **Yang ditanya adalah PATH yang akan dilihat yt-dlp, bukan pencarian Onsa** (`Programs::reachable`). yt-dlp mencari PATH atas namanya sendiri, jadi mematikan "pakai program sistem" tidak membuat ffmpeg hilang dari pandangannya. Menanyakan pertanyaan Onsa di tempat pertanyaan yt-dlp yang berlaku adalah cara sebuah unduhan gagal dengan alasan yang tidak bisa dijelaskan apa pun di jendela. Diuji dengan menjalankan aplikasi ber-PATH bersih; itu satu-satunya bukti yang berlaku.
- **MP3 dan FLAC dinonaktifkan, bukan disembunyikan.** Orang perlu tahu fitur itu ada dan apa syaratnya.
- **Prioritas format tidak lagi punya penadah `bestaudio`.** Yang diminta hanya format yang bisa diputar Onsa (`m4a`, `mp3`, `aac`). Dengan penadah, sumber yang hanya punya Opus akan mengirim berkas yang **mendarat di disk lalu tidak pernah muncul di library** — gagal tanpa sepatah kata. Tanpa penadah, yt-dlp menolak di muka dan Onsa mengatakannya. Opus menyusul di v1.1 bersama decoder-nya (M11).
- **ffprobe tidak lagi jadi baris sendiri** di halaman Unduhan: ia datang bersama ffmpeg, dari folder yang sama. Dua baris untuk satu hal adalah dua pekerjaan yang sebenarnya satu.
- **Deno dihapus dari daftar v1.** Tidak ada pengambilnya, perilakunya belum diuji, dan `--js-runtimes` tidak lagi dikirim — yt-dlp mencari sendiri kalau memang ada. Menampilkan program yang perilakunya belum dipahami lebih buruk daripada tidak menampilkannya.
- **Alasan gagal dibawa sampai ke jendela.** Dua sebab yang bisa ditindaklanjuti pendengar diterjemahkan (tidak ada ffmpeg; tidak ada format yang bisa diputar); sisanya menampilkan kalimat yt-dlp sendiri. Onsa sudah memegang informasinya — membuangnya dan menulis "gagal" adalah kerugian gratis.
- **Aplikasi tidak menunjuk berkas repo.** Catatan di editor tag tidak lagi menyebut `docs/PROGRESS.md`.
- **Versi dinaikkan ke 1.0.0.**
- **Menghapus folder library tetap v1.1**, dicatat di README sebagai batasan yang diketahui. Menambah fitur di minggu rilis lebih berisiko daripada menyebutnya dengan jujur.

## 2026-09-19 · v1.0.1: apa yang dikatakan Onsa saat gagal

- **Kegagalan membuka database tidak boleh mematikan proses.** `setup()` Tauri yang mengembalikan `Err` menghentikan aplikasi **sebelum jendela pertama dibuat**, jadi satu-satunya gejala adalah ikon yang diklik dan tidak terjadi apa-apa. Sekarang kegagalannya ditangkap, disimpan sebagai state (`startup::Startup`), jendelanya tetap dibuka, dan halaman pertama menanyakannya sebelum yang lain. Aplikasi yang tidak bisa bekerja tetap harus bisa menjelaskan kenapa.
- **Onsa tidak menyentuh database yang rusak.** Tidak menghapus, tidak mengganti nama, tidak "memperbaiki". Itu satu-satunya salinan riwayat dengar, playlist, dan suntingan tag seseorang, dan alat pemulihan SQLite yang baik ada di luar Onsa. Jendelanya menunjukkan letaknya, membuka foldernya bila diminta, dan mengatakan dengan jelas bahwa tidak ada yang diubah.
- **Dua jenis kegagalan, dua kalimat.** Database dari Onsa yang lebih baru (`Error::UnsupportedSchema`, atau "schema version" di rantai sebabnya) bukan database rusak: yang perlu diperbarui adalah aplikasinya, dan datanya baik-baik saja. Menyatukan keduanya di bawah satu kata "rusak" akan membuat orang membuang data yang sebenarnya utuh.
- **Penandaan "hilang" hanya bila berkasnya memang tidak ada.** Pemutaran bisa gagal karena berkasnya cacat, karena izinnya, atau karena formatnya; hanya `!path.exists()` yang berarti hilang. Menandai baris karena sebab lain membuat tanda itu tidak bisa dipercaya.
- **Pesan URL tinggal di bagian URL.** Tempat pesan bersama di halaman Unduhan dibersihkan tiap kali status program dibaca ulang beberapa detik sekali, jadi kalimat yang ditaruh di sana berkedip lalu hilang sebelum sempat dibaca. Pesan milik satu bagian disimpan oleh bagian itu.
- **`notAUrl` dan `urlRefused` dipisah.** Teks yang bukan alamat sama sekali adalah salah ketik yang bisa diperbaiki pengetiknya; alamat sungguhan yang tidak bisa dibaca yt-dlp adalah hal lain. Satu kalimat untuk keduanya membuat yang pertama terdengar seperti kesalahan Onsa dan yang kedua seperti kesalahan pengguna.
- **Keluhan tema dibawa bersama temanya**, bukan dikirim lewat jalur lain: `read_user_dir` mengembalikan `(Vec<Theme>, Vec<Trouble>)`. Yang memuat tema dan yang tahu tema mana yang gagal adalah satu pembacaan folder yang sama; memisahkannya berarti membacanya dua kali dan bisa berbeda.
- **Tombol salin tema menyalin tema yang sedang dipakai**, bukan membuat tema kosong. Contoh yang bisa diubah sedikit demi sedikit lebih berguna daripada berkas kosong yang skemanya harus dicari sendiri. Nama berkasnya dibersihkan (`safe_stem`) dan **tidak pernah menimpa**: yang sudah ada mendapat akhiran angka.
- **Batasan ditulis di tempat batasan itu ditemui.** Kalimat "folder belum bisa dihapus" ada di halaman Library, bukan hanya di README, karena di sanalah orang mencarinya.

## 2026-09-20 · v1.1: bagaimana Onsa menjelaskan dirinya

- **Bantuan menempel pada halaman, bukan satu dokumen panjang.** Yang dibaca orang adalah halaman yang sedang membingungkannya, bukan daftar isi. Karena itu tombol tanda tanya ada di sudut yang sama di tiap halaman dan panelnya hanya berisi halaman itu. Halaman Bantuan tetap ada untuk hal yang tidak menempel di satu halaman mana pun.
- **Nama kontrol di bantuan adalah kunci kamus milik kontrol itu sendiri.** Menuliskannya ulang berarti dua tempat yang harus diubah bersama dan, cepat atau lambat, bantuan yang menyebut kata yang tidak ada di layar. Dengan memakai kunci yang sama, bantuannya ikut berganti bahasa dan ikut berganti kata setiap kali kontrolnya berganti nama.
- **Panel bantuan tidak pernah menghalangi halaman.** Tidak ada scrim, tidak ada jebakan fokus, dan di jendela sempit pun halamannya tetap menerima klik. Bantuan yang menghentikan pekerjaan bukan bantuan; dan yang membaca bantuan biasanya sedang ingin mencoba hal yang dijelaskannya.
- **Kontrol yang namanya data diwakili satu entri umum.** "Baris lagu", "Kartu album", "Baris artis": judul lagu seseorang tidak mungkin ada di kamus. Aturan perwakilan itu ditulis di pemeriksanya dan ikut dicetak per kontrol, supaya bisa dinilai dari luar, bukan disembunyikan di dalam alat ujinya.
- **Contoh berkas tema tidak masuk kamus i18n.** Ia isi berkas, bukan kalimat, dan sama persis di kedua bahasa. Menaruhnya di kamus berarti dua salinan yang harus dijaga sama.
- **Kalimat asli yt-dlp disimpan, tidak dibuang.** Kata yang diterjemahkan untuk yang memakai; kalimat aslinya untuk yang memperbaiki — dan keduanya orang yang sama ketika ia diminta melaporkan masalah. Karena itu pemeriksaan URL tidak lagi memakai `ErrorCode` biasa: ia mengembalikan bentuknya sendiri (`code` + `said`), karena dua hal harus sampai ke jendela, bukan satu.
- **Sebab gagal dipisah sejauh yang bisa ditindaklanjuti, tidak lebih.** 404 dan 500 dua kalimat berbeda karena yang bisa dilakukan berbeda: satu berarti alamatnya salah, satu berarti menunggu. Sebaliknya "tidak bisa dihubungi" cukup satu kalimat untuk semua bentuk kegagalan sambungan.
- **Baris ffmpeg menyebut siapa yang memakainya.** Yang membingungkan bukan jawabannya melainkan pertanyaannya: saklar itu mengatur program yang dijalankan **Onsa**, sedangkan yt-dlp mencari ffmpeg atas namanya sendiri. Sekali keduanya disebut di baris yang sama, tidak ada lagi yang terbaca seperti saklar rusak.
- **Folder yang hilang ditanyakan ke disk, bukan ditunggu kabarnya.** Pengintai folder tidak mengabarkan apa-apa ketika drive-nya dicabut — tidak ada lagi yang bisa diintai. Menanyakan keberadaan beberapa jalur tiap empat detik, hanya selama halamannya terbuka, adalah harga yang jauh lebih murah daripada tidak bisa mengatakannya sama sekali.
- **Folder yang hilang tidak menghapus apa pun.** Tidak dihapus dari daftar, dan lagunya tidak ditandai hilang hanya karena foldernya tidak terlihat: drive yang dicabut satu menit bukan alasan untuk mengubah catatan tentang ratusan lagu. Yang ditandai hilang tetap yang benar-benar gagal dibuka atau yang tidak ditemukan saat scan ulang.

## 2026-09-21 · v1.2: membuktikan yang selama ini hanya ditiru

- **Layanan tiruan tetap untuk CI, layanan sungguhan sekali sebelum diserahkan.** CI tidak boleh bergantung pada internet, jadi tiruan di 127.0.0.1 tidak diganti. Tapi tiruan hanya menjawab apa yang sudah diduga; yang tidak pernah diduga — status HTTP yang tidak dibaca, kalimat yang salah untuk layanan tumbang — baru muncul ketika layanan aslinya yang menjawab.
- **Sumber uji unduhan dipilih menurut asal-usul lisensinya, bukan menurut mudahnya.** Yang dipakai adalah rilis netlabel yang labelnya sendiri menerbitkannya di bawah Creative Commons, bukan album orang yang diunggah ulang seseorang sambil mengaku CC0. Klaim lisensi dari pihak ketiga atas rilis orang lain tidak dipercaya.
- **Status HTTP dibaca sebelum isinya, di mana pun jawaban layanan dinilai.** "Coba kunci" dulu hanya membaca badan jawaban dan menyimpulkan kunci lolos ketika keluhannya bukan soal kunci; layanan yang tumbang kebetulan juga begitu. Pola yang sama sudah pernah salah di M8 (`ask_json` menelan status 503); kali ini di tempat lain. Aturannya sekarang: jawaban bukan jawaban sampai statusnya diperiksa.
- **Kegagalan yang tidak bisa dijelaskan tidak pernah berhenti di log.** Tiga tempat kini seragam: sebab dalam kalimat manusia, kalimat asli di balik "Lihat detail". Yang membedakan bukan jenis kegagalannya melainkan siapa yang membacanya — orang yang sama yang nanti diminta melaporkan.
- **Sebab kegagalan disimpan terpisah dari hal yang gagal.** `progress` dihapus begitu pengambilan berhenti, jadi alasan yang menumpang di sana ikut hilang sebelum sempat dibaca. Alasan hidup lebih lama daripada prosesnya.

## 2026-09-21 · Kunci dan siapa yang membangun apa

- **Build lokal boleh membawa kunci; yang diserahkan ke orang lain hanya dari CI.** `option_env!` tetap seperti semula, karena memang berguna: salinan yang dibangun pemilik proyek untuk dirinya sendiri langsung punya kuncinya. Yang berubah adalah dari mana berkas pemasang berasal — dari CI, yang tidak punya kunci siapa pun.
- **Buktinya build itu sendiri, bukan janji tentang lingkungannya.** `ONSA_KEYLESS` menyalakan penjaga di `keys.rs` yang membuat kompilasi **gagal** kalau ada kunci yang akan ikut tertanam. Dengan begitu, berkas pemasang yang ada berarti berkas pemasang tanpa kunci — bukan sekadar berkas yang kebetulan dibangun di mesin yang variabelnya tidak disetel. Diuji dua arah: dengan kunci di lingkungan, `cargo build` berhenti dengan pesan; tanpa kunci, build jalan seperti biasa.
- **Dua lapis, karena satu lapis hanya berlaku saat kompilasi.** Penjaga itu dibaca compiler; satu tes biasa mengatakan hal yang sama saat dijalankan, dan workflow-nya memeriksa lingkungannya sendiri sebelum mulai. Ketiganya memeriksa hal yang sama dari sudut berbeda.
- **Berkas pemasang diunggah oleh CI, bukan oleh siapa pun.** Yang sampai ke tester adalah berkas yang dibangun workflow itu, tidak melewati mesin siapa pun di tengah jalan.
- **Tidak ada penandatanganan kode.** Sertifikatnya berbayar dan belum dibeli; yang dilakukan adalah menjelaskan peringatan Windows itu apa adanya kepada tester, bukan menyembunyikannya.

## 2026-09-25 · v1.3-a: memilih fpcalc

- **Berkas yang ditunjuk dijalankan dulu, baru dipercaya.** Jendela pemilih berkas hanya bisa menyaring menurut ekstensi, saringannya bisa diganti di jendela itu juga, dan di Linux sebuah program tidak punya ekstensi sama sekali. Jadi yang menjadi penjaga sebenarnya bukan saringan itu melainkan pertanyaan langsung kepada berkasnya: ia dijalankan sekali dengan tanda versinya, dan harus menjawab sebagai dirinya sendiri. Berlaku sama di Windows dan di Linux.
- **Nama program harus mengawali baris versinya, bukan sekadar ada di dalamnya.** fpcalc menyebut ffmpeg di baris versinya sendiri (`fpcalc version 1.5.1 (FFmpeg ...)`), jadi pemeriksaan yang hanya mencari kata akan menerima fpcalc sebagai ffmpeg. Yang diperiksa adalah pembuka baris pertama.
- **yt-dlp tidak menyebut namanya, dan itu ditulis apa adanya.** Jawabannya hanya tanggal versi, jadi untuk yt-dlp yang bisa diminta cuma "berjalan dan menjawab". Memaksakan pemeriksaan nama untuk semua program berarti menolak yt-dlp yang sungguhan.
- **Pilihan yang ditolak tidak disimpan.** Pilihan yang tidak bisa dipakai lebih buruk daripada tidak ada pilihan, karena ia menutupi salinan yang tadinya akan ditemukan sendiri oleh Onsa.
- **Tiga sebab kegagalan yang selama ini satu.** "fpcalc belum ada", "ada berkasnya tapi bukan fpcalc", dan "berkas lagu ini yang gagal dibaca" adalah tiga hal berbeda dengan tiga tindakan berbeda. Sebelumnya semua kegagalan menjalankan fpcalc jatuh ke kalimat tentang berkas lagunya — yang mengirim orang memeriksa berkas yang tidak apa-apa.
- **Hanya fpcalc yang sudah terbukti fpcalc yang boleh menyalahkan sebuah lagu.** Karena itu fpcalc ditanya lebih dulu — sekali untuk seluruh putaran, bukan sekali per lagu — dan kalau yang menjawab bukan fpcalc, semua lagu dalam putaran itu mendapat kalimat tentang fpcalc dan tidak ada satu pun yang disalahkan.
- **Halaman Metadata memisahkan "ada berkasnya" dari "berkasnya benar".** Sebelumnya status hanya menanyakan apakah berkasnya ada, sehingga berkas yang salah — termasuk pilihan lama dari sebelum pemeriksaan ini ada — tetap terbaca "terpasang". Sekarang berkas yang ditemukan ikut ditanya siapa dirinya, dengan ongkos yang sama seperti menanyakan versinya seperti dulu.
- **Nama tombol menyebut yang dicari.** "Pilih berkasnya" tidak mengatakan berkas apa; "Cari fpcalc…" mengatakan. Di bawahnya ada letak yang biasa di Windows dan di Linux, supaya orang tidak menebak-nebak lalu menunjuk berkas yang salah.

## 2026-09-25 · v1.3-b: rencana, lisensi, dan jalan keluar ke halaman resmi

**Rencana**

- **Pekerjaan dikelompokkan per rilis, bukan per nomor milestone berurutan.** Sesudah v1 terbit, yang menentukan urutan bukan lagi nomor di SPEC melainkan apa yang pantas diserahkan sekaligus: v1.3 "Rapi", v1.4 "Unduhan penuh", v1.5 "Tampilan", v1.6 "Lirik & metadata", v1.7 "Video". Nomor milestone tetap dipakai sebagai nama isi, bukan sebagai antrean.
- **Laporan tester bukan gerbang.** Menunggu laporan berarti menghentikan pekerjaan untuk sesuatu yang waktunya tidak bisa diatur. Laporan yang datang masuk ke rilis patch berikutnya (v1.x.y).
- **Milestone baru ditulis dengan kriteria yang bisa dijalankan orang, di kedua OS.** "Selesai bila" tiap milestone baru menyebut hal yang bisa dicoba di aplikasi yang berjalan — berkas yang benar-benar ada di Recycle Bin, daftar yang ikut berubah saat yt-dlp diganti versi — bukan "tesnya lulus". Tes tetap ada, tapi bukan itu yang membuktikan sebuah milestone selesai.
- **M16 tidak boleh dimulai dari kode.** Tiap tema butuh dokumen konsep yang disetujui pemilik proyek lebih dulu, dan preset layout adalah sumbu terpisah dari tema: tema mengatur rupa, preset mengatur susunan, tiap gabungan harus bisa dipakai.
- **fpcalc masuk daftar sumber §7.1.** Rilis Chromaprint tidak menerbitkan daftar checksum, jadi untuk fpcalc Onsa menyimpan sidik SHA-256 versi yang sudah diperiksa di dalam kodenya dan menolak berkas yang tidak cocok. Tidak ada jalan ketiga: berkas yang diunduh tidak pernah dipasang tanpa dicocokkan dengan sesuatu yang sudah ada di dalam Onsa atau yang diterbitkan rilisnya sendiri.
- **Lisensi proyek ditahan.** Repo sengaja tanpa berkas lisensi, supaya semua pilihan tetap terbuka termasuk versi tertutup. Tidak ada `LICENSE`, dan field `license` di `Cargo.toml` maupun `package.json` sengaja dibiarkan kosong.
- **Ikon final dibuat pemilik proyek**, dan versi 16 serta 32 px diserahkan terpisah — ikon sekecil itu digambar ulang, bukan diperkecil dari gambar besar.

**Lisensi dependensi**

- **Yang menjaga pilihan lisensi tetap terbuka adalah pemeriksaan di CI, bukan ingatan.** Sebuah dependensi ber-GPL yang masuk diam-diam memutuskan untuk proyek ini apa yang boleh diterbitkan. `deny.toml` mengizinkan MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, Unicode-3.0, dan MPL-2.0; GPL, LGPL, dan AGPL ditolak karena tidak ada di daftar itu.
- **MPL-2.0 ikut diizinkan** karena ia copyleft per berkas: ia menjangkau berkas yang diubah, bukan aplikasi di sekitarnya. Symphonia — decoder audio Onsa — ada di bawahnya.
- **Yang dijalankan hanya `check licenses`.** Pemeriksaan advisory butuh basis data keamanan dari jaringan, dan CI tidak boleh bergantung pada internet di luar mengambil dependensi (SPEC §12). Keamanan dependensi pertanyaan lain, dan tempatnya bukan di sini.
- **Crate milik Onsa sendiri dihitung privat, bukan pelanggaran.** Semuanya `publish = false`, jadi tidak punya field lisensi adalah fakta tentang mereka, bukan yang hilang.
- **Dua pengecualian ditulis di berkasnya, dikunci ke versi persis, dan menunggu keputusan pemilik proyek**: `notify` (CC0-1.0) dan `target-lexicon` (Apache-2.0 WITH LLVM-exception). Keduanya bukan copyleft dan keduanya sama permisifnya atau lebih; mereka ditulis sebagai pengecualian dan bukan dimasukkan ke daftar izin supaya terlihat, dan dikunci ke versi supaya kenaikan versi membawa pertanyaannya kembali.
- **Action resmi cargo-deny dipakai di CI**, bukan `cargo install` yang memakan beberapa menit tiap jalan. Sumbernya sama dengan tool-nya sendiri, seperti `dtolnay/rust-toolchain` dan `Swatinem/rust-cache` yang sudah dipakai.

**Tombol halaman unduhan resmi**

- **Yang dikirim ke backend adalah nama program, bukan alamat.** Alamatnya tetap dan tertulis di `install::release_page`, bersebelahan dengan alamat berkas yang diunduh Onsa sendiri (SPEC §7.1). Dengan begitu tidak ada yang datang dari masukan pengguna atau dari jawaban layanan yang bisa memutuskan ke mana jendela browser dibuka.
- **Halaman rilis dan berkas yang diunduh harus satu proyek**, dan itu diuji: pemilik dan nama repositori keduanya dibandingkan.
- **Nama paket distro datang dari backend, bukan ditebak antarmuka.** Antarmuka tidak menebak OS dari user agent; backend menjawab nama paketnya hanya di sistem yang memang memakai paket, dan kalimat yang membungkusnya tetap di kamus i18n.
- **Deno tidak diberi nama paket** karena tidak ada di Debian maupun Ubuntu. Menyebut paket yang tidak ada lebih buruk daripada tidak menyebut apa-apa.
- **Kalimat tentang ffmpeg diperbaiki supaya menunjuk sumber yang sama dengan tombolnya.** Sebelumnya ia menyuruh mengunduh dari ffmpeg.org sementara §7.1 memakai build BtbN; satu halaman tidak boleh menyebut dua sumber berbeda untuk satu program.

## 2026-09-25 · v1.3-c: dua lisensi masuk daftar izin

Keputusan pemilik proyek atas hasil pemeriksaan pertama cargo deny. Dua pengecualian yang dikunci versi dihapus; **CC0-1.0** dan **Apache-2.0 WITH LLVM-exception** masuk daftar izin.

- **Keduanya permisif dan tidak membawa kewajiban copyleft**, jadi tidak satu pun dari keduanya menghalangi versi tertutup — yang memang alasan daftar ini ada.
- **CC0-1.0 tidak memberi izin paten.** Itu perbedaan nyata dengan MIT dan Apache-2.0, dan risikonya diterima untuk `notify`.
- **Apache-2.0 WITH LLVM-exception memberi lebih banyak izin daripada Apache-2.0 biasa.** Mengizinkan yang biasa lalu menolak yang ini berarti menolak yang lebih permisif dari keduanya.
- **Pengecualian yang dikunci versi dihapus** karena pertanyaannya sudah dijawab: yang diputuskan adalah lisensinya, bukan versi satu crate. Kenaikan versi `notify` atau `target-lexicon` tidak perlu menanyakannya lagi.
- **GPL, LGPL, dan AGPL tetap ditolak**, dengan cara yang sama seperti sebelumnya: tidak ada di daftar izin.

## 2026-09-26 · v1.3-c: empat bug

- **Posisi gulir disimpan bersama urutannya, bukan sendirian.** Baris keempat ratus menurut judul adalah lagu yang lain daripada baris keempat ratus menurut tahun. Posisi dari urutan lain tidak dipaksakan; daftarnya dibuka di lagu yang sedang diputar.
- **Urutan daftar ikut disimpan.** Tanpa itu, tiap kali Onsa dibuka daftarnya kembali ke urutan bawaan dan tiap posisi tersimpan berbicara tentang daftar yang sudah tidak ada di layar.
- **Baris mana yang sedang diputar ditanyakan ke database.** Daftar lagunya dihalaman-halamankan; antarmuka tidak memegang seluruh library dan tidak boleh berpura-pura memegangnya.
- **Tema memilih apa yang ikut bergeser; pengguna yang boleh mematikan fiturnya** (SPEC §9.5). Karena itu tombol kekuatan warna nada tidak lagi dimatikan oleh tema, dan tema yang tidak menggeser apa pun mengatakannya.
- **Tema yang mengaku bergeser harus bisa bergeser ke dua arah**, dan itu dijaga tes: harus ada yang digeser, meter tidak pernah ikut, dan kedua ujungnya berbeda dari warna yang digeser. Tiga tema terang gagal aturan ini sejak ditambahkan; sekarang tidak.
- **`TrackStarted` menyebut dari detik ke berapa.** "Mesin yang punya kata terakhir soal apa yang sedang diputar" juga harus punya kata terakhir soal di mana playhead-nya, kalau tidak lapisan di atasnya akan menebak nol — dan menuliskan nol itu ke tempat penyimpanan.
- **Lebar kolom: yang mengalah adalah kolom sesudahnya, bukan judul di sebelah kirinya.** Sisa ruang duduk di ujung kanan baris. Itulah satu-satunya susunan yang membuat pembatas yang dipegang bergerak mengikuti pointer tanpa baris yang bisa digulir ke samping.
- **Seretan berhenti, bukan menjatuhkan kolom.** Aturan "kolom mengalah saat jendela sempit" tetap berlaku untuk jendela yang menyempit, bukan untuk tangan yang sedang menyeret.

## 2026-09-26 · v1.3-d: ujung warna nada diukur, bukan ditaksir

- **Beda rona ikut dijaga, bukan cuma jarak warna.** Ujung dingin Kubikel biru yang lama berjarak CIEDE2000 11,2 dari warna yang digeser — di atas ambang "minimal 10" — dan tetap tidak terlihat, karena ia biru yang sama hanya lebih gelap. Yang dibaca mata adalah rona; karena itu tesnya menuntut minimal 20° beda rona, dan dengan itu data lama kedua tema gagal.
- **Aritmetikanya diuji terhadap angka terbitan.** CIEDE2000 mudah ditulis hampir benar; lima pasang dari data uji Sharma, Wu dan Dalal dipakai sebagai patokan. Satu di antaranya menangkap ingatanku sendiri yang keliru soal nilai yang benar.
- **Yang diubah hanya ujung dinginnya.** Ujung hangat kedua tema sudah berbeda rona sejak awal dan bergerak jauh; menggantinya berarti mengubah rupa tema tanpa alasan.
- **Ujung dingin diambil dari keluarga warna temanya sendiri**: teal untuk kantor, teal cemara untuk musim dingin utara. Keduanya lebih gelap daripada warna dasarnya di latar terang, jadi kontrasnya naik, bukan turun.
- **Mesin uji yang bisu adalah pengukuran yang batal.** Saat volume di profil uji ternyata −90 dB, karakter suara berhenti diperbarui dan warna lama tertinggal di layar. Sejak itu tiap pembacaan membawa bukti bahwa ada bunyi yang dianalisis; tanpa itu, sebuah layar diam gampang terbaca sebagai hasil.

## 2026-09-27 · M13: janji "hapus tidak pernah permanen" dijaga Onsa sendiri

- **Crate `trash` dipakai (MIT), atas izin pemilik proyek.** Ia satu-satunya yang berbicara
  dengan kedua protokol yang benar: `IFileOperation` di Windows dan trash freedesktop di Linux.
  Memindahkan berkas ke suatu folder sendiri bukan "masuk Recycle Bin"; yang begitu tidak muncul
  di jendela Recycle Bin dan tidak punya Restore.
- **Tapi crate itu tidak bisa dipegang janjinya.** Di Windows ia memanggil `DeleteItem` dengan
  `FOF_NO_UI | FOF_ALLOWUNDO | FOF_WANTNUKEWARNING`. `FOF_NO_UI` membawa `FOF_NOCONFIRMATION`,
  yang menjawab "Yes to All" untuk setiap kotak dialog — termasuk peringatan "berkas ini tidak
  bisa masuk Recycle Bin". Di drive jaringan dan sebagian drive USB, panggilannya berhasil dan
  berkasnya hilang untuk selamanya, tanpa sepatah kata pun. Di Linux, mount lain bisa tidak punya
  `.Trash-uid` sama sekali.
- **Karena itu Onsa menyelidiki dulu, dengan berkas miliknya sendiri.** Sebelum penghapusan
  pertama di sebuah tempat: tulis `.onsa-trash-check` di sana, buang ke tempat sampah, lalu cari
  di tempat sampah. Ketemu — tempatnya menepati janji, penyelidiknya dimusnahkan supaya tidak
  jadi sampah di Recycle Bin orang, dan penghapusan sungguhan boleh jalan. Tidak ketemu — tidak
  ada satu berkas pun milik pendengar yang dihapus, dan layar mengatakan alasannya.
  **Pertanyaan yang tidak bisa dijawab dihitung sebagai penolakan**, bukan sebagai izin.
- **Jawabannya diingat per folder, bukan per huruf drive.** Menggabungkannya per drive akan
  lebih murah — satu penyelidikan untuk seluruh `C:` — tetapi sebuah volume bisa dipasang ke
  dalam sebuah folder di Windows, dan sebuah share bisa dipetakan ke dalam folder di kedua
  sistem. Dua folder di bawah satu huruf drive belum tentu pertanyaan yang sama, dan salah di
  sini berarti berkas orang hilang untuk selamanya.
- **Tes yang boleh mundur dengan sopan tidak boleh mundur diam-diam di CI.** `cargo test`
  menyembunyikan keluaran tes yang lolos, jadi tes yang benar-benar membuktikan trash dan tes
  yang menemukan alasan untuk tidak melihat terlihat sama persis dari luar: sama-sama hijau.
  Karena itu di CI langkah mundurnya jadi kegagalan — dan langsung menjawab pertanyaannya:
  ubuntu membuktikannya, Windows-nya tidak punya Recycle Bin sama sekali. Yang kedua bukan bug,
  melainkan tempat penolakan yang sungguhan, dan sekarang dipakai sebagai tesnya.
- **Berkas yang dihapus tetap jadi lagu, ditandai hilang.** Bukan dihapus dari library: kalau
  ia dikembalikan dari Recycle Bin, ia kembali sebagai lagu yang sama beserta riwayatnya. Itu
  yang membuat "Restore" milik sistem benar-benar berarti mengembalikan.
- **Pemindahan berkas memakai mesin `RenamePlan` yang sudah ada, bukan mesin baru.** SPEC §15
  memintanya "persis seperti penulisan tag": pratinjau, ringkasan, riwayat, dan pembatalan sudah
  ada di sana; yang dibutuhkan hanya rencana yang mempertahankan nama berkasnya.
- **`claim_moved` mempercayai disk, bukan database.** Sistem operasi boleh melaporkan
  kedatangan sebuah berkas tanpa pernah melaporkan kepergiannya — Windows menyatukan kedua sisi
  rename, dan di mesin sibuk itu benar-benar terjadi. Jadi yang ditanyakan bukan "apakah baris
  ini sudah ditandai hilang", melainkan "apakah berkas lamanya masih ada di sana". Dua berkas
  yang sama-sama cocok dibiarkan, tidak ditebak: riwayat dengar orang bukan bahan tebakan.

## 2026-09-27 · M14: panel sebagai data, dan dua tambahan dari M13

- **Panel mana yang tampil adalah data, bukan cabang di dalam komponen halaman.** Bentuknya peta
  nama panel → tampil/tidak. M16 akan menambahkan preset layout, dan sebuah preset adalah peta
  berbentuk sama, bukan cabang lain lagi di dalam `NowPlaying.svelte`. Pintunya sudah ada
  (`setPanels`) meski belum dipakai, supaya preset nanti mengatur data yang sama.
- **Aturannya dipisahkan dari state-nya.** `panels.ts` tidak tahu apa-apa soal penyimpanan dan
  bisa diuji sendirian; `panels.svelte.ts` hanya lapisan tipis di atasnya. Pemisahan yang sama
  seperti `places.ts` dan `places.svelte.ts`.
- **Yang disimpan adalah keputusan, bukan salinan nilai bawaan.** Panel yang dikembalikan ke
  keadaan semula keluar dari peta. Peta yang penuh berisi salinan nilai bawaan membuat perubahan
  nilai bawaan di kemudian hari tidak sampai ke siapa pun — dan itulah yang membuat sebuah "nilai
  bawaan" berhenti berarti apa-apa.
- **Menyembunyikan visualizer harus benar-benar menghentikan analisisnya**, bukan menyembunyikan
  gambarnya. Karena itu panelnya dipasang dengan `{#if}` dan bukan dengan CSS: komponennya keluar
  dari halaman dan klaimnya atas tap analisis ikut dilepas. Aturan M5, dijaga dengan cara yang
  sudah ada.
- **Penulisan pengaturan tampilan digabungkan, seperti jalur DSP.** Beberapa penulisan yang
  berjalan bersamaan tidak punya urutan yang dijamin, jadi yang mendarat terakhir belum tentu
  yang terbaru — dan sebuah panel yang menyala bisa tersimpan sebagai tersembunyi. Satu penulisan
  pada satu waktu, nilai terbaru selalu menang. Posisi gulir dan lebar kolom lewat pintu yang
  sama, jadi ini memperbaiki lebih dari panelnya saja.
- **Jawaban tentang tempat sampah diikat pada identitas volume, dan pada satu sesi.** Sebuah
  folder bisa berpindah volume tanpa berpindah nama: drive dicabut dan diganti, share dipetakan
  ulang, volume dipasang ke dalam folder. Jawaban "di sini aman" adalah jawaban tentang sebuah
  disk, bukan tentang sebuah nama. Volume yang tidak bisa dinamai sistem tidak pernah dianggap
  sama dengan yang sebelumnya: salah di arah itu berarti berkas orang hilang selamanya, sementara
  salah di arah sebaliknya hanya berarti satu penyelidikan lagi.
- **`windows-sys` dipakai untuk menanyakan nomor seri volume**, dengan `GetVolumePathNameW` lalu
  `GetVolumeInformationW`. Ia sudah ada di pohon dependensi lewat tauri dan notify, jadi yang
  ditambahkan adalah sebuah sisi, bukan sebuah build; lisensinya (MIT/Apache-2.0) sudah lolos
  daftar izin yang ada. Pustaka standar tidak bisa menjawabnya: `MetadataExt::volume_serial_number`
  masih di belakang fitur `windows_by_handle` yang belum stabil. Di Linux tidak ada yang
  ditambahkan — `st_dev` ada di pustaka standar.
- **Hook `pre-push` hanya berisi pemeriksaan yang cepat dan tidak bergantung pada mesin.**
  Format dan lint berangkat bersama push; tes tidak, karena push tidak boleh menunggu menit-menit
  untuk suite yang sebentar lagi dijalankan CI secara penuh. Hook ini tidak menyala sendiri dari
  clone — Git memang tidak menjalankan hook dari repo tanpa diminta — jadi cara menyalakannya
  ditulis di README, bukan diandalkan diam-diam.

## 2026-09-28 · v1.4-a: paket Linux dibangun dan dicoba di CI

- **Dua paket, bukan satu.** `.deb` untuk sistem yang punya pengelola paket yang bisa
  diserahi dependensinya, dan AppImage untuk sisanya — satu berkas yang jalan di tempat ia
  diletakkan. Keduanya x86_64; arsitektur lain belum punya alasan sampai ada yang memintanya.
- **Dibangun pada tiap push ke `main`, bukan hanya saat rilis.** Paket yang baru dibangun
  pertama kali pada hari rilis adalah paket yang diuji pertama kali pada hari rilis. Ia
  ditinggalkan sebagai artifact yang bisa diunduh siapa saja, jadi ada yang bisa dicoba
  sebelum ada yang ditandai. Tidak pada pull request: ini soal punya sesuatu untuk diambil
  dari `main`, dan build rilis jauh lebih mahal daripada pemeriksaannya.
- **Pembuktiannya di runner kedua, yang tidak pernah membangun apa pun.** Memasang `.deb` di
  mesin yang barusan membangunnya tidak membuktikan apa-apa soal dependensi: semua pustaka
  `-dev` sudah ada di sana. Jadi job `installs` berjalan di runner sendiri, mengunduh
  artifact-nya, dan memasangnya seperti orang memasangnya.
- **Yang bisa dibuktikan tanpa layar dikatakan, yang tidak juga dikatakan.** Yang terbukti:
  dependensinya terselesaikan oleh apt, tidak ada pustaka yang hilang saat `ldd`, dan
  prosesnya hidup lalu tetap hidup di bawah layar virtual. Yang tidak terbukti: rupa
  jendelanya dan keluarnya suara. Runner tidak punya mata dan tidak punya kartu suara, dan
  sebuah tes yang berpura-pura punya lebih buruk daripada tes yang mengakui tidak punya.
- **Dependensi ALSA ditulis sebagai alternatif, `libasound2t64 | libasound2`.** Ubuntu 24.04
  mengganti nama paketnya dalam perpindahan `time_t` 64-bit. Satu nama saja akan benar di
  satu sisi perpindahan itu dan salah di sisi lain; alternatif benar di keduanya, dan itu
  sintaks Debian biasa, bukan akal-akalan.
- **AppImage dijalankan dengan `--appimage-extract-and-run` di CI.** Runner tidak punya
  FUSE, jadi ia tidak bisa memasang dirinya sendiri. Yang dibuktikan dengan cara itu adalah
  isinya, bukan pemasangannya — dan itu yang dicatat, bukan diklaim lebih.
- **Layar virtual dan bus disediakan, sisanya tidak.** Runner hanya dipasangi `xvfb` dan
  `dbus-x11`: keduanya alat untuk melihat, bukan sesuatu yang Onsa butuhkan. Apa pun yang
  dibutuhkan Onsa harus datang dari paketnya sendiri, dan itulah yang sedang diuji.

## 2026-09-29 · M10b: membuka arsip milik orang lain

- **Empat crate untuk arsip, semuanya Rust murni** (`zip`, `tar`, `flate2`, `lzma-rs`), atas izin
  pemilik proyek dengan lima syarat yang sekarang jadi aturan yang diuji, bukan janji di komentar.
  Rust murni dipilih supaya tidak ada C yang harus dibangun di kedua sistem.
- **Arsip tidak pernah dipercaya soal isinya.** Checksum diperiksa sebelum dibuka; entri yang
  absolut, mengandung `..`, menyebut huruf drive, atau berupa tautan menolak **seluruh** arsip,
  bukan cuma dirinya. Tidak ada membongkar separuh yang baik dari sesuatu yang mencoba menulis di
  luar foldernya.
- **Jalur dinilai dari apa yang ditulisnya, bukan dari hasil resolusinya di disk.** Meresolusinya
  berarti sudah mengikuti apa pun yang ada di sana.
- **Yang tidak diminta tidak ditulis.** Build ffmpeg membawa ffplay yang tidak pernah dijalankan
  Onsa; menuliskannya berarti menaruh setengah gigabyte di disk orang untuk dihapus sedetik
  kemudian. Tiap entri tetap diperiksa — entri jahat yang tidak diminta pun tetap menolak seluruh
  arsipnya.
- **Dua batas, bukan satu.** `MAX_UNPACKED` membatasi yang ditulis ke disk; `MAX_STREAM`
  membatasi yang didekompresi ke memori. Sebuah tar harus didekompresi utuh sebelum entrinya bisa
  dibaca, dan tar ffmpeg jauh lebih besar daripada dua berkas yang diambil darinya.
- **ffmpeg dipatok ke rilis bertanggal.** BtbN menerbitkan `latest` yang bergerak tanpa checksum,
  dan rilis bertanggal harian yang menerbitkannya. Berkas yang bergerak tidak bisa dicocokkan
  dengan apa pun, dan checksum di dalam kode untuk berkas yang berubah tiap hari sudah salah esok
  harinya. Harganya: ffmpeg ikut bergerak saat Onsa bergerak — arah yang benar untuk sesuatu yang
  dipertanggungjawabkan Onsa.
- **fpcalc adalah satu-satunya yang sidiknya dibawa Onsa sendiri**, karena Chromaprint tidak
  menerbitkan checksum sama sekali. Karena itu URL-nya menyebut versi, bukan `latest`: sidik di
  dalam kode mematok versi, dan sebuah tes memastikan keduanya tidak pernah berpisah.
- **Berkas checksum dibaca dari bentuknya, bukan dari nama di dalamnya.** Deno menerbitkan
  checksum satu-berkas, dan kedua mesin pembangunnya menulisnya dengan cara berbeda — yang satu
  `sha256sum`, yang lain `Get-FileHash` PowerShell lengkap dengan jalur mesin pembangunnya. Yang
  dicari Onsa adalah satu-satunya hal berbentuk SHA-256 di dalamnya; berkas yang berisi dua
  ditolak, karena berkas tentang dua hal bukan berkas yang dibaca pembaca ini.
- **Tiga unduhan sekaligus.** Unduhan sebagian besar menunggu jaringan, dan tiap satunya
  menjalankan ffmpeg sendiri. Beberapa sekaligus membuat sambungan terpakai tanpa membuat laptop
  meraung. Antrean paralel yang diminta, bukan antrean tanpa batas.
- **Deno ditunjuk, bukan dipasang di PATH.** yt-dlp mencari runtime di PATH sendiri; salinan yang
  diunduh Onsa tidak ada di PATH. Onsa memberitahukannya lewat `--js-runtimes deno:<jalur>`,
  persis bentuk yang didokumentasikan yt-dlp yang terpasang — dan tidak mengatakan apa-apa saat
  Onsa tidak punya Deno, supaya yt-dlp tetap berperilaku bawaannya.

## 2026-09-29 · M15: daftar yang ditanyakan, bukan daftar yang ditulis

- **Daftarnya milik yt-dlp, bukan milik Onsa.** Menuliskannya di dalam kode akan membuatnya jadi
  daftar tentang yt-dlp yang dipakai saat Onsa dibangun, lalu diam-diam menyimpang dari yt-dlp
  yang sebenarnya bekerja. Ditanyakan ke program yang terpasang, daftarnya selalu tentang program
  itu — dan halamannya menyebut versinya, supaya jelas ini daftar tentang apa.
- **Tanda "sedang rusak" diteruskan apa adanya.** yt-dlp menandai sendiri extractor yang ia tahu
  sedang tidak jalan. Menyembunyikannya akan membuat daftar ini terdengar seperti janji;
  menampilkannya membuat kalimat "ada di daftar tidak berarti berhasil" jadi sesuatu yang bisa
  dilihat, bukan sekadar dibaca.
- **Ditanyakan sekali per versi per jalannya Onsa.** Menjalankan sebuah program untuk mencetak
  tujuh belas ratus nama bukan pekerjaan yang diulang tiap ketukan tombol; dan karena yang
  disimpan diikat pada versi yt-dlp, memperbarui yt-dlp otomatis membuat daftarnya ditanyakan
  ulang.
- **Yang digambar dibatasi 120 baris.** Tujuh belas ratus baris bukan daftar yang bisa dibaca
  siapa pun; sisanya disebutkan jumlahnya dengan ajakan mempersempit pencarian.
- **Tanpa yt-dlp, halamannya menunjuk ke halaman Unduhan** alih-alih menampilkan daftar kosong.
  Daftar kosong terbaca seperti "tidak ada yang bisa diunduh"; yang sebenarnya terjadi adalah
  belum ada yang bisa ditanyai.


## 2026-10-05 · Sebelum v1.4.0: patokan ffmpeg, berkas antara, unduhan paralel

- **ffmpeg dipatok ke build terakhir sebuah bulan, bukan build harian mana pun.** "Release
  Retention Policy" di README BtbN/FFmpeg-Builds: hanya 14 build harian terakhir yang disimpan,
  sementara build terakhir tiap bulan disimpan **dua tahun**. Patokan sebelumnya
  (`autobuild-2026-09-28-13-06`) adalah build harian biasa dan akan dihapus sekitar dua minggu
  sesudah terbit — semua salinan v1.4 lalu mendapat 404 untuk ffmpeg. Tes yang ada tidak akan
  menangkapnya, karena memakai server lokal. Patokan sekarang `autobuild-2026-09-30-13-08`
  (`N-127021-ge0c94b2d1c`). Keberadaan rilisnya diperiksa lewat API GitHub, dan checksum kedua
  berkasnya di `checksums.sha256` rilis itu sama dengan digest aset yang dilaporkan GitHub.
  Tes `ffmpeg_is_pinned_to_a_build_btbn_keeps` menolak patokan yang tanggalnya bukan hari
  terakhir bulannya.
- **Build akhir bulan pun kedaluwarsa, sesudah dua tahun.** Jadi **setiap rilis memeriksa
  patokannya**: tag-nya masih ada di daftar rilis BtbN, dan berkasnya masih cocok dengan
  `checksums.sha256`-nya. Patokan yang umurnya mendekati dua tahun dipindah ke build akhir bulan
  yang lebih baru. Tes hanya bisa menjaga bentuk patokannya; umurnya harus dilihat orang.
- **404 dan 410 dibedakan dari "tidak terjangkau".** Sebelumnya, rilis yang sudah hilang
  terbaca "Rilisnya tidak terjangkau. Coba lagi nanti." — saran yang mengirim orang berputar,
  karena mencoba lagi tidak akan pernah berhasil. Sekarang `NetError::Gone` menjadi kalimat
  tersendiri: rilis yang ditunjuk Onsa versi ini sudah tidak ada, perbarui Onsa atau ambil
  sendiri lewat halaman unduhan resminya.
- **`ONSA_RELEASES_URL` untuk menguji itu di aplikasi yang berjalan**, dengan aturan yang sama
  dengan `ONSA_*_URL` milik layanan metadata: hanya alamat mesin ini yang diterima, selain itu
  diabaikan dan dicatat di log. Dengan itu sebuah server lokal yang menjawab 404 bisa berdiri di
  tempat GitHub tanpa menunggu rilis BtbN benar-benar hilang, dan variabel itu tidak bisa dipakai
  untuk mengambil program dari tempat lain.
- **yt-dlp bekerja di luar library; hanya hasil akhirnya yang masuk.** Sebelumnya yt-dlp menulis
  langsung ke `<folder library>/Unduhan`, jadi `.m4a` sebelum konversi (dan thumbnail sebelum
  ditanam) terlihat pemantau folder, masuk library, lalu tertinggal sebagai baris **hilang**.
  Pilihan yang ditimbang:
  1. *Pemantau mengabaikan folder tersembunyi* (`.onsa-partial/` di dalam folder library).
     Ditolak: itu mengubah perilaku `onsa-library` untuk semua orang demi satu pemakai, dan
     benar-tidaknya bergantung pada aturan pemantau yang bisa berubah.
  2. *Daftar ekstensi sementara yang diabaikan.* Ditolak: berkas antara yt-dlp ber-ekstensi
     audio biasa (`.m4a`, `.webm`), justru itu masalahnya.
  3. **Folder kerja di luar library** (dipilih). yt-dlp diberi `-o` ke
     `<cache>/downloads/<id>/…`; sesudah selesai, Onsa sendiri memindahkan berkas yang dicetak
     `after_move:filepath` ke `<folder library>/Unduhan/…`, dengan subfolder artis yang sama.
     Di satu drive itu satu `rename`: berkasnya belum ada, lalu ada, utuh. Di drive berbeda,
     berkasnya disalin ke nama tersembunyi berakhiran `.onsa-arriving` di sebelah tujuannya —
     tidak dibaca pemindai mana pun sebagai audio — lalu di-rename sekali selesai. Folder
     kerjanya dihapus sesudah tiap unduhan, berhasil atau tidak, dan seluruh folder
     `downloads` dibersihkan saat antrean mulai dari keadaan diam (sisa dari Onsa yang mati di
     tengah unduhan).
  Konsekuensi: yt-dlp tidak lagi melihat berkas yang sudah ada di library, jadi mengunduh
  ulang lagu yang sama **menimpa** berkasnya alih-alih dilewati. Baris library-nya tetap satu
  (path yang sama).
- **Jumlah unduhan paralel mengikuti SPEC §7.3: bisa diatur, bawaan 2.** M10b memasangnya
  tetap di 3 tanpa pengaturan; itu menyimpang dari SPEC dan diluruskan. Rentangnya 1–4: satu
  adalah antrean biasa, dan lewat empat laptop bekerja lebih keras tanpa sambungan jadi lebih
  sibuk, karena tiap unduhan menjalankan ffmpeg-nya sendiri. Disimpan di pengaturan
  `downloads`, berlaku untuk unduhan berikutnya; yang sedang berjalan dibiarkan selesai.
- **Versi dijaga tes.** Paket Linux dinamai dari `tauri.conf.json`, dan v1.4 hampir terbit
  dengan nama `Onsa_1.3.0`. Tes `every_place_that_carries_the_version_says_the_same`
  memastikan `Cargo.toml`, `tauri.conf.json`, dan `ui/package.json` menyebut versi yang sama.
- **Hasil unduhan dikenali dari isi folder kerja, bukan dari path yang dicetak yt-dlp.** Di
  Windows yt-dlp mencetak ke pipa dalam code page konsol, jadi judul ber-aksara Korea kembali
  tanpa huruf Koreanya dan path cetakannya tidak menunjuk berkas mana pun. Folder kerja satu
  unduhan hanya berisi apa yang diselesaikan yt-dlp (ia menghapus audio sumber konversi dan
  thumbnail yang sudah ditanam), jadi berkas audio yang tersisa di sana adalah hasilnya. Path
  cetakan tetap masuk log. Keluaran program luar juga dibaca sebagai byte dan diterjemahkan
  dengan lunak, supaya baris yang bukan UTF-8 tidak menghentikan pembacaan pipa.
- **Peringatan tanpa Deno ditampilkan Onsa sendiri.** Onsa menjalankan yt-dlp dengan
  `--no-warnings` supaya keluaran progresnya bersih, jadi peringatan "No supported JavaScript
  runtime" milik yt-dlp tidak pernah sampai ke layar. Baris Deno di halaman Unduhan menampilkan
  peringatan berwarna *caution* selama Deno belum ada; kalimatnya tidak menjanjikan kegagalan,
  karena hari ini video yang diuji tetap berhasil tanpa Deno.

## 2026-10-05 · Keputusan pemilik proyek atas laporan M10b

- **Peringatan Deno di baris Deno: disetujui.**
- **Tombol halaman rilis resmi: SPEC §7.1 yang diubah, bukan kodenya.** Tombol itu muncul di
  tempat Onsa tidak bisa memasang program itu sendiri — program di luar katalognya, rilis yang
  menjawab 404, atau unduhan yang gagal — bukan di setiap baris yang belum terpasang. Baris yang
  bisa dipasang Onsa sudah punya tindakan yang lebih langsung: tombol setujunya. Menaruh dua
  jalan di setiap baris membuat yang benar (biarkan Onsa memasang dan memeriksanya) jadi pilihan
  yang setara dengan mengunduh sendiri tanpa diperiksa.
  *Catatan keadaan kode hari ini:* di halaman Unduhan tombol itu muncul sesudah 404; sesudah
  kegagalan lain (checksum, tidak terjangkau) belum. Itu selisih terhadap kalimat SPEC yang baru,
  dicatat di PROGRESS, dan tidak diubah tanpa keputusan.
- **Antrean di DB dan pertanyaan folder output: tidak masuk v1.4.0**, menjadi sisa M10b yang
  dikerjakan di v1.4.1, sebelum M16 (SPEC §15). Akibatnya bagi pemakai v1.4.0 disebut di catatan
  rilis: antrean yang belum selesai hilang bila Onsa ditutup.
- **Rentang unduhan paralel 1–4: diterima.**

## 2026-10-10 · v1.4.1: sisa M10b

- **Antrean disimpan sebagai "yang masih harus dikerjakan".** Tabel `download_queue` (migrasi 7)
  memuat satu baris per unduhan yang diminta, dan baris itu dihapus begitu unduhannya berakhir —
  selesai, gagal, atau dihentikan. Yang tertinggal saat Onsa ditutup adalah persis yang belum
  selesai. Unduhan yang gagal **tidak** diulang sendiri sesudah restart, dan yang dihentikan
  memang dihentikan dengan sengaja.
- **Antrean yang pulih menunggu tombol "Lanjutkan", tidak berjalan sendiri.** Membuka Onsa tidak
  boleh mulai mengambil dari internet tanpa ditekan apa pun — sejalan dengan "tidak ada yang
  menghubungi internet kecuali kamu menyalakannya". Halaman Unduhan menyebut berapa yang belum
  selesai, dan satu tekanan melanjutkannya. Meminta unduhan baru juga menjalankan yang menunggu:
  meminta unduhan berarti meminta antrean berjalan.
- **Tiap baris membawa format dan folder tujuannya sendiri.** Sebelumnya format dan folder
  dibawa oleh *pekerja*, dari permintaan pertama yang memulainya: dua permintaan dengan format
  berbeda yang tumpang tindih membuat yang kedua diunduh dengan format yang pertama. Sekarang
  tidak bisa, dan antrean yang pulih sesudah restart tetap ke tempat dan format yang diminta.
- **`AUTOINCREMENT` pada `download_queue`.** Id baris juga dipakai layar untuk mengikuti
  unduhan. Tanpa `AUTOINCREMENT`, SQLite memberi id 1 lagi begitu tabelnya kosong, dan unduhan
  baru tertukar dengan unduhan lama yang sudah selesai (ditemukan saat pengujian: item baru
  tertahan "sedang diunduh" selamanya). Migrasi 7 **diubah sebelum pernah dirilis**; aturan
  "migrasi yang sudah diterapkan tidak pernah diubah" berlaku untuk yang sudah sampai ke
  pemakai. Profil uji di mesin pengembangan yang sudah memakai versi 7 dibetulkan manual.
- **Folder output bisa dipilih**, karena tanpa itu pertanyaan SPEC §7.3 tidak pernah punya
  kesempatan muncul. Bawaannya tetap `Unduhan` di folder library pertama. Bila folder yang
  dipakai ada di luar library, halaman Unduhan bertanya — "Tambahkan ke library" atau "Biarkan
  di luar" — dan bertanya terus sampai dijawab. "Biarkan di luar" diingat **per folder** (folder
  terakhir yang dijawab begitu); memilih folder lain bertanya lagi. Menambahkan ke library
  memakai jalan yang sama dengan Pengaturan → Library. "Di dalam library" berarti di dalam salah
  satu folder library dan tidak di subfolder yang dikecualikan.
- **Tombol halaman rilis resmi sesudah pemasangan gagal karena alasan apa pun**, di halaman
  Unduhan maupun Metadata, kecuali bila pendengar sendiri yang menghentikannya. Di halaman
  Metadata tombol itu sebelumnya selalu tampil selama fpcalc belum ada; sekarang hanya sesudah
  unduhannya gagal (atau bila Onsa tidak bisa memasangnya sama sekali), sesuai §7.1 yang baru.
  Alasan kegagalan fpcalc kini tetap terlihat — sebelumnya terhapus oleh pembacaan ulang daftar
  program sesudahnya.
- **`windows-sha256.txt` dibuat di setiap build rilis**, bukan hanya saat tag, dan ikut
  artifact `onsa-installer-windows`. Dengan begitu build uji yang dijalankan manual sudah
  membuktikan isinya sebelum ada tag. Formatnya sama dengan yang dibaca `sha256sum -c`: hash, dua
  spasi, nama berkas — ditulis sendiri, karena `sha256sum` di Windows menandai berkas dengan
  bintang.

## 2026-10-10 · M16: konsep enam tema baru (keputusan pemilik proyek)

Dokumen konsep `docs/design/konsep-tema.md` disetujui pemilik proyek pada 2026-10-10, sebagai
"dokumen konsep yang disetujui" yang diminta M16 untuk keenam tema sekaligus. Acuan rupanya ada di
`docs/design/konsep-tema/referensi/` (satu HTML per tema); angka di dokumen menang atas yang
terlihat di referensi. Keputusan yang mengubah aturan yang sebelumnya terkunci:

- **Keputusan terkunci §1 "Tema bawaan" diubah oleh pemilik proyek**: enam tema lama diganti
  Kokpit Tua (gelap, pembuka), Laut Dalam (gelap), Jendela Biru, Lorong Kuning, Siang Mimpi, dan
  Krom Saku (terang). Jumlahnya tetap enam, dan Onsa tetap membuka dengan tema gelap. Kalimat M16
  "jumlah dan nama keenam tema bawaan tidak berubah" dihapus.
- **Pilihan tema lama yang tersimpan dipetakan**, supaya tidak ada yang membuka Onsa lalu
  mendapati temanya hilang tanpa penjelasan: `kaca-asap` → `laut-dalam`; `kokpit-kaca` dan
  `deck-malam` → `kokpit-tua`; `kubikel-biru` → `jendela-biru`; `kilau-milenium` → `krom-saku`;
  `musim-dingin` → `kokpit-tua`.
- **§9.1 "tidak ada dekorasi tanpa fungsi" dilonggarkan**: dekorasi boleh bila tidak mengganggu
  keterbacaan, yang bergerak mati di hemat daya dan gerak dikurangi, dan tidak ada yang berkedip
  lebih dari sekali per detik. Ditambah aturan **tidak ada tombol palsu**.
- **§9.4 "tema tambahan tidak menambah font baru" dicabut**: tiap tema boleh membawa font sendiri,
  dengan lisensi OFL atau lebih bebas, dibundel beserta lisensinya, hanya bobot yang dipakai.
  Font yang tidak lagi dipakai tema mana pun (Chakra Petch, Share Tech Mono, Barlow, Barlow
  Condensed, dan B612 biasa bila tidak terpakai) dihapus dari bundel. Sumber, versi yang
  dipatok, dan ukuran total dicatat di sini saat font dibundel.
- **Skema tema (§9.3) bertambah tiga lapis**: font per tema, teks hiasan (kunci kamus i18n,
  `aria-hidden`, tidak pernah menggantikan nama fungsi), dan layout khas (sebagai data, lanjutan
  `setPanels` M14 — tidak ada cabang kode yang menyebut nama tema).
- **Tiga preset standar** (Klasik, Galeri, Layar penuh) wajib bisa dipakai dengan setiap tema;
  layout khas tiap tema menjadi bawaan saat tema dipilih dan hanya tersedia untuk temanya.
- **Kriteria selesai M16 diganti** dengan bagian 10 dokumen konsep, ditambah syarat lama yang
  tetap berlaku: tema buatan pengguna dari skema lama terbaca atau ditolak dengan alasan jelas.
- Dua pertanyaan Jendela Biru (bilah judul dan baris menu) diputuskan Claude Code dan dilaporkan
  ke pemilik proyek **sebelum** tema itu dikerjakan; keputusannya dicatat di sini saat itu.

## 2026-10-11 · M16: skema, tiga preset standar, dan Kokpit Tua

- **Tiga lapis skema baru (SPEC §9.3).** `fonts.display` (judul) dan `fonts.lyrics` (lirik)
  menyusul `ui`, `label`, `numeric`; yang tidak disebut jatuh ke label dan ke ui. `ornament`
  adalah daftar kunci kamus berbentuk `ornament.<tema>.<nama>`; kunci yang bentuknya lain
  ditolak dengan peringatan. `decor` memilih dari daftar tertutup dekorasi yang bisa digambar
  Onsa (sekarang `rivets`, `hazard-stripe`); tema tidak membawa gambar sendiri. `signature`
  memuat id, nama, dan susunan (`Arrangement`) — bentuk yang **sama** dengan ketiga preset
  standar, jadi jendela membaca nilai, bukan menanyakan nama tema. Tiap kolom susunan memilih
  dari daftar tertutup (`nowPlaying: classic | immersive | instrument`, `cover`, `position`,
  `chrome`, dan seterusnya); daftar itu bertambah satu per satu bersama tema yang memakainya,
  dan tema mana pun — termasuk buatan pengguna — boleh memakai pilihan mana pun.
- **Hanya font yang dibundel yang bisa disebut tema.** Nama keluarga lain diganti font bawaan
  dan disebut sebagai peringatan, yang terbaca di halaman Tampilan. Daftar itu dan `fonts.css`
  dijaga sejalan oleh tes, termasuk berkas dan lisensinya. Tema lama buatan pengguna yang
  menyebut font yang kelak dihapus (Barlow dan lainnya) tetap terbaca, dengan peringatan itu.
- **Pilihan susunan disimpan di pengaturan tampilan** (`layout`: `classic`, `gallery`,
  `fullscreen`, atau `signature`). Memilih tema mengosongkannya, sehingga tema yang punya
  susunan khas langsung memakainya dan tema tanpa susunan khas memakai Klasik; pengguna bisa
  memilih preset lain sesudahnya. Tema tanpa susunan khas yang tersimpan `signature` dibaca
  sebagai Klasik, jadi jendela selalu punya susunan.
- **Pilihan panel Sedang diputar disimpan per susunan.** Klasik tetap memakai simpanan M14
  (`panels`) supaya pilihan yang sudah ada tidak hilang; susunan lain punya simpanannya sendiri
  (`panelsBy`) dan mulai dari panel yang ditunjukkan susunan itu (Layar penuh: sampul dan
  lirik). Versi pertama menulis panel Layar penuh ke simpanan M14, sehingga spektrum ikut
  hilang di susunan lain; itu ketahuan dari tangkapan layar dan diganti cara ini.
- **Preset standar**: Klasik = susunan Onsa selama ini. Galeri = antrean selalu di atas konten,
  transport satu bilah tanpa meter, tanpa strip jalur sinyal, dan halaman Album sebagai grid
  sampul virtual (memuat per halaman seperti daftar). Layar penuh = menu di balik tombol,
  transport hanya kontrol, posisi, dan volume, Sedang diputar dengan sampul besar dan lirik.
  Volume tetap ada di Layar penuh: pemutar musik tanpa volume yang terlihat bukan "kontrol
  minimum", melainkan kontrol yang hilang.
- **Tema lama tetap ada sampai keenam tema baru selesai**, di belakang tema baru dalam daftar.
  Pemetaan pilihan lama (SPEC §9.4) baru berlaku untuk id yang tidak lagi dikirim Onsa, jadi
  selama masa peralihan tidak ada pilihan yang dipindah ke tema yang belum ada.
- **Kokpit Tua.** Font: Saira Stencil One (label, judul, menu, pelat), B612 Mono (teks, angka,
  lirik). Saira Stencil One diambil dari `google/fonts` commit
  `bd8f81ddb5c74d5c8897b36ad88b440266245103` (`ofl/sairastencilone`), 109.944 byte,
  SHA-256 `781496fdaf8e04cf6741b31025f6b4ba84f66021b097a8e0d85cbea2180cf223`, dengan `OFL.txt`-nya. Garis peringatan memakai warna
  baru `lit.stripe` (`#E2B53A`), karena dokumen konsep membedakannya dari `caution`.
  Dekorasi "brushed" tidak dijadikan dekorasi tersendiri: teksturnya sudah ada sebagai
  `panelTexture: brushed`.
- **Layout khas Panel Instrumen** mematikan panel rincian sinyal sebagai bawaannya dan
  menggantinya dengan satu baris format di bawah judul, seperti di referensi; tabel lengkapnya
  tetap bisa dinyalakan dengan tombol "Rincian sinyal". Tanpa itu, kotak lirik terjepit sampai
  kosong pada 1280×800.
- **Dial posisi hanya menunjukkan**, tidak bisa diseret: menyeret tetap tugas bilah posisi di
  transport, dan dial tidak tampak seperti tombol (§9.1, tidak ada tombol palsu).
- **Jarum VU memakai balistik ±300 ms** (transisi CSS), bukan lompatan 90 ms.
- **Lirik hanya menggulir kotaknya sendiri.** `scrollIntoView` ikut menggulir setiap wadah di
  sekitarnya, sehingga seluruh halaman Sedang diputar bergeser tiap baris berganti. Sekarang
  kotak lirik digulir langsung, dan tanpa animasi saat gerak dikurangi.
- **Pengujian visual tanpa bunyi.** Analisis spektrum dan meter membaca sinyal sesudah volume,
  jadi membisukan Onsa juga membekukan visualnya. Profil uji mengarahkan output Onsa ke
  perangkat virtual (VB-Audio Virtual Cable) lewat pengaturan output Onsa sendiri; tidak ada
  yang terdengar di speaker. Library uji dibuat ffmpeg: nada sintetis, sampul gradien, lirik
  karangan sendiri, dan satu album beraksara Jepang.

## 2026-10-16 · M16: Laut Dalam, Lorong Kuning, Siang Mimpi, Krom Saku, dan tema lama yang pergi

- **Font keempat tema**, semuanya dari `google/fonts` commit
  `bd8f81ddb5c74d5c8897b36ad88b440266245103`, masing-masing dengan `OFL.txt`-nya:

  | Tema | Font | Berkas | Byte | SHA-256 |
  |---|---|---|---|---|
  | Laut Dalam | Cormorant Garamond (judul, lirik) | `CormorantGaramond-VF.ttf` | 1.195.560 | `b20b7d9626dd956b2c5e558692ad328b1f19e3275e2782db4fa07670d83f35e0` |
  | | | `CormorantGaramond-Italic-VF.ttf` | 715.644 | `0f48ea6abb2084537854f7174c470991a463b13036309e3b50a81511611c530d` |
  | | Martian Mono (teks, angka) | `MartianMono-VF.ttf` | 148.460 | `c3467843ec1c2574b05fbcfd7147c7bfbcf63ddca8fc2bcb9d117f1bfb1b22e7` |
  | Lorong Kuning | Courier Prime | `CourierPrime-Regular.ttf` | 71.188 | `72f793376f8e2841656bf21d77a5de010f2929bd6956a22ee848ad0c7eb978af` |
  | | | `CourierPrime-Bold.ttf` | 72.856 | `ff1f38786c849d1c41fa8e447960abdb2bd75fdfb0cfcdeb524fad65a5af3638` |
  | | VT323 (aksen: cap waktu, papan) | `VT323-Regular.ttf` | 153.116 | `cf4de751ada78ceac033dbe16a687742939995b77bc2a052ae17a4957958594d` |
  | Siang Mimpi | Pixelify Sans (teks) | `PixelifySans-VF.ttf` | 79.160 | `9ba86cd010a4de309d263ceff8e8044092c9db7efda869620cb9ff1c4389e8a5` |
  | | Gloock (judul, lirik) | `Gloock-Regular.ttf` | 98.096 | `c3a67e0212f7da01764796ae721cb9bab3e122d142354f97cf9c63fb763e6d77` |
  | Krom Saku | Exo 2 (teks) | `Exo2-VF.ttf` | 303.940 | `205a448676a2586f9c57c25f3d5c58ca8db7e6cf5edf7506783a010c6fe2bfb5` |
  | | Orbitron (angka, layar) | `Orbitron-VF.ttf` | 38.576 | `f42db2dd16e642258e35782916eceb1dcdbea06fb958d77ad71dc5963587e8fd` |

  Total 2.911.824 byte. **Font variabel dibundel apa adanya** (disetujui pemilik proyek
  2026-10-16): Cormorant Garamond, Martian Mono, Pixelify Sans, Orbitron, dan Exo 2 hanya
  diterbitkan `google/fonts` sebagai font variabel, jadi aturan "hanya bobot yang dipakai" tidak
  bisa dipenuhi tanpa membuat ulang berkasnya sendiri.
- **Warna konsep yang diubah supaya lolos kriteria 3** (disetujui pemilik proyek 2026-10-16;
  tes `the_new_themes_can_be_read` mengukurnya terhadap panel dan tiap warna gradien latar):
  Siang Mimpi posisi `#5A7FD8` → `#3A55B0`, ujung warna nada `#E89A3A` → `#C7801F` dan
  `#3FB8A8` → `#2A9A8C`; Krom Saku posisi `#FF5FA8` → `#C2207A`; Lorong Kuning teks kedua
  `#6B5E2A`; Laut Dalam lirik yang tidak sedang dinyanyikan `#8FB0C0` (referensinya `#2E4A5A`,
  sekitar 1,6:1).
- **Kosakata skema yang bertambah bersama keempat tema** (semuanya bisa dipakai tema mana pun):
  latar `surface.backdrop` (gradien tegak 2–6 warna); warna `lit.highlight`, `ground`,
  `ornament`, `paper`, `paperEdge`, `lcd`, `lcdInk`, `lcdEdge`; bentuk kontrol `ring`, `box`,
  `chrome`; bingkai `card`, `candy`; meter `line`, `lcd`; spektrum `dots`, `grass`, `lcd`;
  penanda tahap `glow-text`, `brackets`, `text`; isian posisi `stars`, `blocks`; sasaran warna
  nada `backlight` (lampu latar layar, tidak pernah pikselnya — tesnya mengukur ujung warna
  nada terhadap `lcdInk`); dekorasi `marine-snow`, `lure`, `wallpaper`, `carpet`, `exit-sign`,
  `clouds`, `sparkles`, `sky-eye`, `brushed-lines`, `hologram`; susunan `dive`, `memo`,
  `meadow`, `pocket`, sampul `photo`, `door`, `disc`, posisi `depth`, bingkai jendela
  `corridor`, `meadow`.
- **Tema lama pergi begitu penggantinya ada**, bukan menunggu keenamnya: Kaca Asap, Kokpit Kaca,
  Deck Malam, Kilau Milenium, dan Musim Dingin dihapus, sehingga pemetaan pilihan lama (SPEC
  §9.4) kini benar-benar berlaku untuk kelimanya. Kubikel Biru tetap sampai Jendela Biru
  selesai, supaya pilihannya tidak dipindah ke tema yang belum ada. Font yang hanya dipakai
  tema yang pergi ikut dihapus: Chakra Petch, Share Tech Mono, dan B612 biasa (B612 Mono tetap
  untuk Kokpit Tua). Barlow dan Barlow Condensed menyusul bersama Kubikel Biru. Tema buatan
  pengguna yang menyebut font yang dihapus tetap terbaca: font itu diganti font bawaan dengan
  peringatan.
- **Pemeriksa tata letak dan pemeriksa gerak kini ada di repo** (`scripts/layout-check.mjs`,
  `scripts/motion-check.mjs`). Pemeriksa tata letak yang dipakai sejak M3 hanya pernah hidup di
  scratchpad sesi lama dan sudah hilang, padahal kriteria 2 M16 menyebutnya "yang sudah ada".
  Keduanya mengendalikan halaman Onsa sendiri lewat port debugging WebView2 dan tidak menyentuh
  apa pun di luar Onsa. Pemeriksa tata letak melewati setiap tema × setiap susunan yang
  ditawarkannya × empat halaman × dua ukuran (1280×800 dan ukuran minimum 820×600). Ia mencari
  lima hal: gulir ke samping, teks terpotong tanpa elipsis, teks menindih teks, kontrol tertutup
  sesuatu, dan **tombol palsu** (tombol tanpa penangan, atau kursor tangan di atas sesuatu yang
  tidak bisa ditekan). Mode `--self-test` menanam satu cacat dari tiap jenis dan gagal kalau ada
  yang lolos, supaya hasil "0 temuan" berarti sesuatu. Pemeriksa gerak menolak berjalan kalau
  tidak ada lagu yang diputar, karena cakram Krom Saku hanya berputar selama lagu berjalan.
  Keduanya hanya untuk Windows: WebKitGTK tidak punya port semacam itu.
- **`ONSA_DATA_DIR` ikut memindahkan folder tema pengguna** (ke `<root>/config/themes`). Selama
  ini variabel itu memindahkan database, sampul, dan log, tetapi tema pengguna tetap dibaca dari
  folder konfigurasi Onsa yang sungguhan. Akibatnya, menguji tema buatan pengguna berarti menulis
  ke folder milik pemilik mesin. Folder konfigurasi tidak dipakai untuk hal lain.
- **Tema pengguna yang terbaca dengan perbaikan disebut di halaman Tampilan.** Entri 2026-10-11
  menyatakan bahwa font yang tidak dibundel "disebut sebagai peringatan, yang terbaca di halaman
  Tampilan", tetapi peringatan itu ternyata hanya masuk log. Pemeriksaan kriteria 9 menemukannya.
  Sekarang halaman Tampilan punya kelompok "Tema yang dipakai dengan perbaikan", terpisah dari
  "Berkas tema yang tidak terpakai".

## 2026-10-16 · M16: Jendela Biru, tema lama terakhir, dan pergantian tema yang tidak dijelaskan

- **Dua pertanyaan Jendela Biru** (diusulkan Claude Code, disetujui pemilik proyek 2026-10-16):
  bilah judul **hiasan** di dalam aplikasi tanpa tombol perkecil, perbesar, atau tutup; bingkai
  sistem operasi tetap, dan dialah yang menyeret dan menutup jendela. Alasannya: jendela tanpa
  bingkai menghilangkan Snap Layouts Windows 11 dan bayangan jendela, membuat ukuran jendela
  bergeser setiap kali tema berganti, dan di Linux (Wayland, GNOME, KDE, tiling WM) mengubah
  ukuran serta urutan tombolnya tidak bisa diandalkan. **Baris menu berfungsi penuh**, hanya di
  layout Jendela. Polanya menubar ARIA: panah, Home/End, Enter/Spasi, Esc, dan Alt+huruf yang
  digarisbawahi. Alt sendirian tidak dipakai, karena window manager Linux memakainya. Setiap
  entri memanggil aksi yang sudah ada; tidak ada entri tanpa aksi. Tombol "onsa" di bilah tugas
  membuka menu Berkas, nama lagu di bilah tugas membuka Sedang diputar, dan jamnya jam sungguhan
  yang berganti tepat di pergantian menit.
- **Skema bertambah untuk jendela di dalam jendela**: kelompok warna `color.chrome` (`outer`,
  `frame`, `title`, `titleText`, `pane`, `paneBox`, `paneText`, `taskbar`, `taskbarText`,
  `start`, `tray`). Warna yang ditulis sebagai daftar menjadi gradien tegak berisi 1–6 warna.
  Setiap token jatuh ke peran warna yang sudah ada, jadi tema lama tetap terbaca. Selain itu
  ada `lit.highlightText` (baris lirik yang dinyanyikan, ditulis di atas sorotan; bawaannya
  warna posisi), kontrol `glossy`, penanda tahap `check`, dan spektrum `sunken` (batang di kotak
  cekung berwarna `lit.lcd`). Spektrum tidak bisa memakai `surface.well`, karena well juga latar
  kolom pencarian yang teksnya hitam.
- **Tes kontras untuk jendela di dalam jendela**: judul di atas setiap warna gradien bilah
  judul, kata-kata dan jam di atas setiap warna bilah tugas minimal 4,5:1, entri panel tugas
  4,5:1, dan tombol "onsa" 3:1 (ditulis 19 px tebal). Tes warna nada untuk spektrum `sunken`
  mengukur ujung warnanya terhadap kotak itu, bukan terhadap well. **`lit.secondary` kini ikut
  diukur** (minimal 3:1): warna itu dipakai untuk nama artis, dan selama ini tidak diperiksa.
- **Warna konsep Jendela Biru yang diubah** supaya lolos tes itu (angka WCAG):
  - posisi `#3EBE3F` → `#2A7F2A` (1,99:1 → 4,13:1 di krem); `active` tetap `#3EBE3F` untuk
    lampu dan centang;
  - pita terang `#3D95FF` di puncak gradien bilah judul dihapus (teks putih 3,03:1) dan diganti
    kilau tipis `box-shadow`; sisa gradiennya 5,61:1 sampai 9,54:1;
  - pita `#4993E6` di bilah tugas dihapus (3,18:1) dan juga diganti kilau; sisa gradiennya
    minimal 5,16:1;
  - gradien jam `#139EE9`/`#18B9ED` (2,96:1 / 2,28:1) → `#0C59B9`, `#0E6FC8`, `#0B5AB0`
    (minimal 5,09:1);
  - tombol "onsa" tanpa `#59B858` (2,49:1): `#3C9A3C` → `#2E7B2E`, minimal 3,57:1, ditulis
    19 px tebal sehingga terhitung teks besar;
  - nama artis memakai `#333333` (10,36:1) seperti di referensi, bukan `caution`.

  Teks panel tugas `#215DC6` tetap seperti di konsep: 4,57:1 di atas `#D6DFF7`.
- **DejaVu Sans Condensed 2.37**, dari rilis resmi `dejavu-fonts/dejavu-fonts` tag
  `version_2_37` (`dejavu-fonts-ttf-2.37.zip`, 5.522.795 byte, SHA-256
  `7576310b219e04159d35ff61dd4a4ec4cdba4f35c00e002a136f00e96a908b0a`). Yang dibundel hanya
  Regular (680.264 byte, `8550cd5c…c5e549`), Bold (665.028 byte, `38098d0b…766d20`), dan
  BoldOblique (611.836 byte, `43f9fd6b…e128f`) untuk bilah tugas, beserta `LICENSE`. Lisensinya
  Bitstream Vera, dengan perubahan DejaVu di domain publik dan glif Arev berlisensi serupa: bebas
  dibundel dan didistribusikan selama berkasnya tidak diubah atau diganti nama dengan kata
  "Bitstream"/"Vera", dan pemberitahuannya disertakan. Lisensi ini **bukan OFL**. Berkasnya
  dibundel apa adanya.
- **Tema lama terakhir pergi**: Kubikel Biru dihapus, bersama Barlow dan Barlow Condensed, dan
  `docs/design/palet-preview.html`. Pilihan `kubikel-biru` yang tersimpan kini dibuka sebagai
  Jendela Biru.
- **Alasan penolakan berkas tema diterjemahkan.** Setiap masalah membawa kode alasan (`builtinName`,
  `unreadable`, `notJson`, `notObject`, `mended`) yang dikatakan lewat kamus. Kalimat parser yang
  asli, dalam bahasa Inggris, ada di balik "Lihat detail", seperti kegagalan unduhan.
- **Pergantian tema di profil uji yang tidak dijelaskan** (dilaporkan 2026-10-16). Pemilik proyek
  tidak menyentuh jendelanya. Riwayat WAL SQLite di profil itu menunjukkan sembilan penulisan
  pilihan tema di antara 02:19:58 dan 06:28:49 UTC: kubikel, krom, siang, lorong, laut, kokpit,
  lorong, laut, lorong. Pada rentang itu transkrip sesi Claude Code tidak menjalankan satu
  perintah pun. **Yang sudah disingkirkan:**
  1. *Penulisan pengaturan tampilan yang digabung tidak bisa menulis tema.* Tema adalah kunci
     tersendiri (`theme`), dan `display` tidak memuatnya. WAL juga tidak menunjukkan penulisan
     `display` di sela-sela itu.
  2. *Pemeriksa tata letak tidak pernah berjalan di profil itu.* Profil tersebut disalin sesudah
     putaran terakhir pemeriksa, dan semua frame WAL berada dalam satu generasi sesudah salinan.
  3. *Urutannya bukan urutan pemeriksa mana pun.* Kedua pemeriksa berjalan maju menurut daftar;
     yang tercatat sebagian mundur lalu bolak-balik.
  4. *Satu-satunya penulis* adalah perintah `set_theme`, yang hanya dipanggil `selectTheme` saat
     chip tema diaktifkan (klik atau Enter). Pemuatan tema saat start tidak menulis apa pun,
     tidak ada pintasan keyboard yang mengganti tema, dan Spasi dicegat pintasan putar/jeda.
  5. *Tidak ada sesi Claude lain* yang menyentuh port debugging 9241 hari itu (transkrip dan
     scratchpad sesi lain diperiksa).

  Sebabnya **tidak ketemu**. Yang tersisa hanya masukan yang mencapai jendela tanpa tercatat
  (jendela uji yang dibuka `Start-Process` merebut fokus), atau proses lokal lain yang memakai
  port debugging yang terbuka. Yang diubah: setiap pergantian tema kini dicatat di log dengan
  waktunya (`theme chosen`); kedua pemeriksa memilih ulang tema dan susunan pengguna saat
  selesai; dan jendela uji ditutup sesudah setiap langkah, tidak dibiarkan menyala tanpa
  pengawasan.

## 2026-10-17 · M16: ukuran milik layout, port debugging, dan dugaan soal pergantian tema

- **Layout khas boleh mengatur ukurannya sendiri** (keputusan pemilik proyek). Susunan mendapat
  `sizes` yang semuanya opsional: `cover` (lebar sampul, 96–480 px), `title` (ukuran judul lagu,
  16–64 px), `lyrics` (tinggi kotak lirik, 96–480 px), dan `spectrum` (tinggi spektrum, 60–400
  px). Ukuran yang tidak disebut tetap memakai ukuran gaya susunannya, dan nilai di luar
  rentang dibawa ke batasnya dengan peringatan. Ukuran sampul tetap mengecil di jendela sempit
  (paling besar 32% lebar konten, atau 60% saat konten bertumpuk).
- **Jendela Biru** memakai sampul 190 px dan judul 22 px seperti referensi. Kotak lirik dan
  spektrum ikut diatur (spektrum 100 px). Susunan Sedang diputar-nya diganti dari `classic` ke
  `instrument`, dengan pelat dan dial dimatikan: yang menaruh judul, format, dan lirik di samping
  sampul dan spektrum di bawahnya memang susunan itu, sama seperti referensi. Dengan Klasik dan
  sampul 190 px, lirik dan spektrum tetap jatuh di bawah lipatan pada 1280×800, karena Klasik
  menumpuk semuanya ke bawah.
- **Port debugging diputuskan di `src-tauri/src/inspection.rs`.** Sebelum ini tidak diputuskan di
  mana pun: WebView2 membuka port bila variabel lingkungan `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`
  memintanya, **termasuk di installer rilis**, dan WebKitGTK membuka inspector bila
  `WEBKIT_INSPECTOR_SERVER` atau `WEBKIT_INSPECTOR_HTTP_SERVER` ada. Sekarang:
  - langkah pertama `run()`, sebelum jendela ada, membuang `--remote-debugging-port`,
    `--remote-debugging-pipe`, dan `--remote-debugging-address` dari argumen WebView2, menghapus
    kedua variabel WebKitGTK, lalu mencatat penolakannya di log;
  - pengecualian hanya untuk build dengan fitur cargo `test-harness` (`src-tauri/Cargo.toml`),
    yang tidak pernah dipakai workflow rilis;
  - **CI** (`release-build.yml`) menjalankan biner yang baru dikemas dengan port diminta, dan
    gagal kalau port menjawab atau kalau log tidak menyebut penolakan
    (`scripts/port-check.mjs closed`; di Linux lewat `xvfb-run`). Sesudahnya CI membuat build
    `test-harness` dan menuntut port **terbuka** (`… open`), supaya hasil "tertutup" tadi tidak
    bisa lulus hanya karena WebView gagal jalan;
  - clippy kini juga dijalankan untuk build `test-harness`.

  Kontrol positif itu langsung berguna. Pada putaran CI pertamanya, build uji di runner Windows
  **tidak** membuka port, padahal lognya menyatakan permintaan port dibiarkan. Penyebabnya:
  proses browser WebView2 dari pemeriksaan sebelumnya masih hidup (mematikan Onsa tidak
  mematikan proses web view anaknya) dan memegang folder data web view yang sama. WebView2 lalu
  memakai ulang proses itu beserta argumennya sendiri. Sekarang setiap pemeriksaan memakai folder
  data web view sendiri (`WEBVIEW2_USER_DATA_FOLDER`) dan mematikan pohon prosesnya sendiri,
  bukan web view milik aplikasi lain. Tanpa kontrol positif, "tertutup" di Windows akan lulus
  untuk alasan yang salah.

  Itu belum cukup. Diagnosis berikutnya membaca baris perintah proses web view Onsa di runner:
  `--user-data-dir` dari lingkungan sampai, tetapi `--remote-debugging-port` tidak. WebView2 154
  di runner tidak memakai `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` begitu Tauri memberinya argumen
  browser sendiri, sedangkan WebView2 155 di mesin pengembang memakainya. Karena itu build
  `test-harness` kini meneruskan permintaan port lewat `additionalBrowserArgs` jendelanya
  (`inspection::test_browser_args`, ditambah argumen bawaan wry supaya tidak hilang). Fungsi itu
  tidak ada di build lain. Sebuah tes juga memastikan `tauri.conf.json` sendiri tidak meminta
  port dan tidak menyalakan devtools.

  **Batas yang tersisa:** di runner Windows, build rilis pun tidak akan membuka port dari
  variabel lingkungan, dengan atau tanpa `inspection::close`. Jadi langkah "tertutup" di Windows
  CI membuktikan penolakan lewat lognya, bukan lewat port. Bukti lewat port untuk Windows ada di
  mesin dengan WebView2 yang memakai variabel itu: di mesin pengembang, build uji yang sama
  membuka port dari variabel lingkungan. Pemilik proyek bisa memeriksanya pada installer (lihat
  laporan 2026-10-18). Di Linux, kedua arah terbukti lewat port di CI.

  Yang tidak tertutup oleh ini: kebijakan WebView2 yang dipasang administrator lewat registry
  (`HKLM\Software\Policies\Microsoft\Edge\WebView2\AdditionalBrowserArguments`). Itu butuh hak
  admin di mesin itu, dan Onsa tidak bisa menimpanya.
- **Jendela uji dibuka tanpa merebut fokus.** Build `test-harness` yang dijalankan dengan
  `ONSA_TEST_BACKGROUND=1` membuat jendelanya dengan `focus: false`. Sudah dicoba: jendela yang
  memegang fokus sebelum dan delapan detik sesudah Onsa uji menyala tetap sama (dibaca dengan
  `GetForegroundWindow`, tanpa menyentuh jendela mana pun).
- **Pergantian tema 2026-10-16: dugaan, bukan kepastian.** Pemilik proyek menduga ketikannya
  sendiri masuk ke jendela uji yang merebut fokus dan dibiarkan menyala empat jam. Dugaan itu
  cocok dengan bukti: jendela uji dibuka dengan `Start-Process`, yang memberinya fokus;
  penulisan tema datang dalam rentang waktu yang panjang, bukan berderet; dan tidak ada
  penulis lain yang ditemukan. Satu koreksi dari kode: **tombol panah tidak berpindah di antara
  chip tema**. Panah kiri/kanan adalah pintasan mundur/maju posisi lagu, dan chip-chip itu tombol
  biasa tanpa navigasi panah. Yang bisa mengganti tema dari keyboard adalah Tab atau Shift+Tab
  untuk memindah fokus, lalu Enter. Ini dicoba di aplikasi (lewat port debugging Onsa sendiri):
  tiga kali panah kiri dan tiga kali panah kanan pada chip tema tidak mengubah tema maupun
  fokus, sedangkan Shift+Tab lalu Enter, atau Tab lalu Enter, menggantinya. Urutan yang tercatat (mundur, lalu bolak-balik) cocok dengan
  Shift+Tab dan Tab yang diselingi Enter. Kesimpulan ini **tidak terbukti**. Yang diubah supaya
  tidak terulang: jendela uji tidak lagi merebut fokus, setiap pergantian tema dicatat di log
  beserta waktunya, dan jendela uji ditutup sesudah setiap langkah.

## 2026-10-24 · Situs promosi Onsa (`site/`)

Permintaan pemilik proyek: halaman promosi tiga bahasa di GitHub Pages, terpisah dari kode
aplikasi.

- **HTML biasa yang dirakit skrip Node tanpa dependensi** (`site/build.mjs`), bukan Astro.
  Satu template (`site/src/page.html`), satu berkas teks per bahasa (`site/i18n/*.json`), dan
  hasilnya `site/dist/`. Tidak ada `npm install`, tidak ada framework yang harus diperbarui,
  dan halaman jadinya tidak memuat JavaScript sama sekali. Build berhenti kalau satu bahasa
  kekurangan kunci yang ada di bahasa lain.
- **Bahasa Inggris di akar situs** (`/`), bahasa Indonesia di `/id/`, bahasa Jepang di `/ja/`,
  dengan `hreflang` di setiap halaman. Inggris dipilih untuk akar karena dibaca paling banyak
  orang, dan tidak ada pengalihan otomatis berdasarkan bahasa browser (itu butuh JavaScript).
  Halaman Jepang memakai nama tema dalam bahasa Inggris, seperti yang tampil di aplikasi, dan
  menyebut terus terang bahwa Onsa belum berbahasa Jepang.
- **Tombol unduh selalu ke `releases/latest`**; nomor versi tidak ditulis di halaman.
  `site/check.mjs` gagal kalau ada nomor versi, kalau tombol unduh mengarah ke tempat lain,
  kalau ada tautan atau gambar yang tidak ada, kalau ada tautan keluar selain ke repo Onsa,
  kalau ada `<script>`, `<iframe>`, atau sumber pihak ketiga, kalau ada berkas lisensi, atau
  kalau halaman menyebut Onsa "open source" dalam bahasa apa pun.
- **Hanya fitur yang sudah rilis di v1.5.0** yang ditulis sebagai fitur, dicocokkan dengan SPEC,
  PROGRESS, catatan rilis, dan kode. Yang belum ada ditulis di kotak "Belum ada" dengan
  rilisnya: menempel lirik dan sinkron dengan mengetuk (v1.6), Opus dan video (v1.7), dan
  scrobble Last.fm (belum dijadwalkan). Pencocokan lewat sidik suara disebut butuh API key
  AcoustID milik pengguna, karena build rilis tidak membawa kunci.
- **Rupa diambil dari Kokpit Tua**: warnanya dari `themes/kokpit-tua.json`, dan fontnya (Saira
  Stencil One dan B612 Mono) disalin dari bundel aplikasi beserta berkas OFL-nya. Teks Jepang
  memakai font sistem pembaca, supaya halaman tetap ringan. Mode terang mengikuti
  `prefers-color-scheme` dan memakai krem muka meter tema yang sama.
- **Deploy** lewat `.github/workflows/site.yml`, yang hanya berjalan kalau `site/**` (atau
  workflow itu sendiri) berubah di `main`, atau dijalankan manual. GitHub Pages repo ini memakai
  sumber "GitHub Actions". `site/dist/` tidak di-commit.
- **Tangkapan layar dan ikon** disediakan pemilik proyek. Sampai saat itu ada placeholder
  bertuliskan nama berkas dan ukurannya (daftar di `site/README.md`), dan ikonnya salinan ikon
  placeholder aplikasi.

## 2026-10-24 · Tangkapan layar situs

- **Konteks**: pemilik proyek meminta tangkapan keenam tema dari profil uji M16 dipakai di
  situs, asal tidak memuat jalur dengan nama akun, nama mesin, atau data pribadi lain.
- **Temuan**: tangkapan M16 tidak memuat jalur, nama akun, atau nama mesin, tetapi strip jalur
  sinyal menulis nama perangkat audio mesin pemilik ("CABLE Input (VB-Audio Virtual Cable)
  [Speaker] via S/PDIF"). Profil uji M16 sendiri ternyata juga memuat lagu sungguhan berhak
  cipta di library-nya, jadi tidak boleh dipakai untuk gambar publik.
- **Keputusan**: tangkapan diambil ulang dengan build uji v1.5.0 (`--features test-harness`,
  jendela di latar) dan **profil baru** yang hanya berisi library contoh sintetis, di Sedang
  diputar, tiap tema dengan susunan khasnya. Sebelum tiap tangkapan, nama perangkat di halaman
  diganti teks "Speakers"; selain itu tidak ada yang diubah. `og.png` adalah tangkapan Kokpit
  Tua yang diperkecil ke lebar 1200 dan dipotong setinggi 630. Aturan untuk tangkapan
  berikutnya ditulis di `site/README.md`.
- **Alasan**: nama perangkat bukan rahasia besar, tetapi tetap milik mesin pemilik, dan aturan
  pemilik proyek meminta gambar publik bebas data mesin. Library contoh menjamin tidak ada
  lagu atau sampul pihak lain di situs.

## 2026-10-24 · Ikon final

- **Konteks**: SPEC §16 menyerahkan ikon final kepada pemilik proyek. Pada 2026-10-24 pemilik
  proyek mengubah keputusannya: **ikon final dibuat Claude Code dari sketsa pemilik proyek, atas
  keputusan pemilik proyek**. Sketsanya: dua not berbalok yang naik ke kanan, mahkota sederhana
  berarsir di kiri, dan quaver berkepala bolong di dalamnya.
- **Jalannya**: putaran pertama digambar dari deskripsi dan ditolak karena tidak mengikuti
  sketsa. Putaran kedua dijiplak dari foto sketsa (koordinat dibaca dari foto yang diberi kisi,
  dan jiplakannya ditumpuk di atas foto untuk dibandingkan). Atas permintaan pemilik proyek,
  mahkotanya dipindah ke ujung atas tangkai kiri, diperkecil, dan diarsir silang; baloknya satu
  dan padat; dan goresannya tetap bergaya tangan, dengan tangkai yang sedikit melengkung dan
  ujung yang meruncing. Dari tiga varian (garis tipis, padat, Kokpit Tua), pemilik proyek
  memilih **padat**: tinta `#121310` di atas gading `#FBFAF6`.
- **Ukuran kecil**: 32 dan 16 px digambar per piksel di kisinya sendiri, tidak diperkecil dari
  SVG. Di 32 px kisi mahkota menjadi papan catur abu-abu, karena lubang sungguhan terbaca
  seperti mata. Di 16 px mahkotanya padat dengan dua puncak, dan quaver kecilnya berupa cincin
  empat piksel dengan tangkai, tanpa bendera.
- **Pemasangan**: `src-tauri/icons` dibuat dengan `tauri icon` dari render 1024 px (yang
  disalin hanya berkas yang dirujuk `tauri.conf.json`). Lalu `32x32.png` diganti gambar tangan,
  dan `icon.ico` disusun ulang supaya entri 16 dan 32 px-nya gambar tangan; entri 24, 48, 64,
  dan 256 tetap dari gambar besar. Di situs, favicon (`favicon.ico`, `icon-16.png`,
  `icon-32.png`) memakai gambar tangan, dan logo di kepala halaman memakai `icon-32.png`
  di layar biasa serta `icon.svg` di layar rapat. `site/check.mjs` kini juga memeriksa `srcset`.
- **Orisinalitas**: bentuknya dari sketsa pemilik proyek. Tidak ada logo aplikasi musik yang
  dijadikan acuan.


## 2026-12-04 · Arah 2026-12: Android, sinkron tanpa server, dan selera offline (keputusan pemilik proyek)

- **Konteks**: sesudah v1.5.1, pemilik proyek menetapkan arah baru Onsa. Arah ini memperluas
  keputusan terkunci "Platform" di SPEC §1, jadi keputusannya datang dari pemilik proyek, bukan
  diambil sendiri.
- **Keputusan**: SPEC mendapat §17 "Arah 2026-12". Isinya: kalimat inti; Android lewat Tauri 2
  di samping Windows dan Linux; dua ciri khas (audio sejernih mungkin, dan mengenal selera
  secara offline); pembeda berupa satu library di HP dan laptop yang disinkronkan lewat Wi-Fi
  tanpa server dan dipasangkan dengan kode QR, dengan laptop sebagai satu-satunya pengunduh;
  daftar fitur wajib, fitur nanti, dan yang tidak dibuat; serta tiga modul yang nanti dipakai
  bersama Komaya dan MyuDAW (mesin lirik, pengunduh, sinkron). Baris "Platform" di SPEC §1
  diberi catatan yang menunjuk ke §17.
- **Yang tidak berubah**: milestone dan garis rilis di §15 tetap seperti tertulis sampai pemilik
  proyek memutuskan urutannya terhadap rencana pemindahan kode (`docs/RENCANA-INTI.md`). Modul
  bersama hanya dicatat, belum dibangun.
- **Alasan**: HP tidak bisa menjalankan yt-dlp dan ffmpeg dengan wajar, jadi pekerjaan berat
  (mengunduh, membuat thumbnail dari MV) tetap di laptop, dan HP cukup menerima hasilnya.
  Fitur "mengenal selera" dibuat offline supaya sejalan dengan §14: tidak ada telemetri dan
  tidak ada akses jaringan yang tidak dinyalakan pengguna.

## 2026-12-04 · Keputusan pemilik proyek atas RENCANA-INTI, dan batch lirik

- **Konteks**: `docs/RENCANA-INTI.md` menyisakan enam hal untuk diputuskan pemilik proyek, dan
  pemilik proyek menambah satu fitur wajib.
- **Keputusan**:
  1. `onsa-core` boleh bergantung pada `onsa-audio`, `onsa-library`, dan `onsa-lyrics`, tidak
     pada `onsa-downloader` maupun Tauri. SPEC §2 diubah.
  2. Satu shell `src-tauri` untuk desktop dan Android (`cfg(desktop)` / `cfg(mobile)`).
  3. Urutan: I0–I3, lalu M17, lalu I4–I6. Dicatat di SPEC §15. Letak M7b terhadap I4–I6
     belum diputuskan.
  4. Di HP, lagu mula-mula hanya datang dari sinkron. Membaca folder musik HP tetap fitur wajib
     dan dikerjakan sesudahnya (SPEC §17.4).
  5. Android minimum: 10 (SPEC §17.1).
  6. CI Android mulai di I6, hanya cek kompilasi.
  7. **Batch lirik** menjadi fitur wajib (SPEC §17.4) dan masuk M17, menggantikan butir "ambil
     lirik massal untuk satu album atau playlist". Urutan sumbernya sama dengan §10, simpannya
     memakai cara yang sudah ada (cache DB, ditambah `.lrc` di sebelah lagu bila pengaturannya
     menyala), dan logikanya ditulis di `onsa-core` supaya nanti jalan di Android. Whisper untuk
     lagu yang tidak ketemu menyusul nanti.
- **Cek lisensi** (rinciannya di RENCANA-INTI §5): Chromaprint asli secara keseluruhan LGPL 2.1
  karena memuat kode FFmpeg, jadi tidak boleh ditautkan. `fpcalc` di desktop tetap boleh karena
  dijalankan sebagai program terpisah. Penggantinya untuk Android: `rusty-chromaprint` (MIT, Rust
  murni), setelah diuji cocok dengan `fpcalc`. Untuk Whisper: whisper.cpp (MIT) dan Candle (MIT
  atau Apache-2.0) lolos; `whisper-rs` berlisensi Unlicense, yang belum ada di `deny.toml`.
- **Alasan**: memindahkan lirik ke `onsa-core` (I3) sebelum M17 berarti batch lirik ditulis
  sekali saja di tempat yang dipakai kedua platform, bukan ditulis di `src-tauri` lalu dipindah.

## 2026-12-04 · Unlicense, dan letak M7b (keputusan pemilik proyek)

- **Unlicense**: boleh. Lisensi itu ditambahkan ke daftar izin `deny.toml` **hanya saat
  `whisper-rs` benar-benar dipasang**, tidak sekarang, supaya daftar izin tidak lebih longgar
  dari yang dipakai.
- **M7b**: dikerjakan sesudah I6. Aturan umumnya: fitur yang menyentuh kode yang akan dipindah
  ke `onsa-core` dikerjakan sesudah kode itu dipindah, supaya tidak ditulis dua kali. SPEC §15
  dan RENCANA-INTI §6 diperbarui.

## 2026-12-04 · Cara memindah modul ke `onsa-core` (I1)

- **Konteks**: I1 meminta modul dipindah apa adanya dan `src-tauri` memakainya lewat
  `use onsa_core::…`, dengan tes lama lulus tanpa diubah selain baris `use`.
- **Keputusan**:
  - Akar crate `src-tauri` (`lib.rs`) memasukkan modul yang dipindah dengan
    `use onsa_core::{keys, musicbrainz, net, proposal, queue, settings};` dan
    `pub use onsa_core::theme;`. Dengan begitu setiap path `crate::queue::…`, `crate::net::…`, dan
    lainnya di `src-tauri` tetap berlaku tanpa diubah, dan `onsa::theme` tetap ada.
  - Dua tipe yang tinggal di `src-tauri` tetapi dipakai modul yang dipindah ikut pindah ke modul
    pemakainya: `QueuePlace` (dari `dto.rs` ke `onsa_core::queue`) dan `KeyTest` (dari
    `commands.rs` ke `onsa_core::net`). `onsa-core` tidak boleh bergantung balik ke `src-tauri`.
    `dto.rs` mengekspor ulang `QueuePlace` di path lamanya; `commands.rs` memakai
    `crate::net::KeyTest`. Bentuk JSON keduanya tidak berubah (tes patokan menjaganya).
  - `onsa-core` memakai `#![warn(missing_docs)]` seperti `src-tauri`. Dua field publik
    `FetchTrouble` yang belum berkomentar dokumentasi diberi komentar.
  - Workflow rilis menjalankan penjaga key dengan `cargo test --release -p onsa-core keys::`;
    dengan `-p onsa` perintah itu tidak menemukan tes dan lulus begitu saja.
- **Alasan**: pilihan dengan perubahan paling sedikit di `src-tauri`. Diff tiap modul hampir
  seluruhnya `git mv` ditambah satu baris `use`.

## 2026-12-04 · Event lewat trait, folder lewat parameter (I2)

- **Konteks**: I2 meminta trait kecil di `onsa-core` untuk mengirim event, yang diisi `src-tauri`
  dengan `AppHandle::emit`, dan folder aplikasi diberikan shell ke core.
- **Keputusan**:
  - `onsa_core::events::Events` punya satu metode generik
    `emit<T: Serialize + Clone>(&self, event, payload)`. Payload diteruskan apa adanya ke
    `tauri::Emitter::emit`, bukan diubah dulu ke `serde_json::Value`: `Value` akan mengubah
    angka `f32` (`0.1` menjadi `0.10000000149011612`) di `player://meter`. Akibatnya trait ini
    tidak bisa dipakai sebagai `dyn`; kode core di I3 memakainya sebagai parameter generik.
  - Aturan orphan Rust melarang `impl Events for AppHandle` di `src-tauri`, jadi `src-tauri`
    membungkusnya: `ToWindow(&app).emit(…)`. Yang dialihkan hanya modul yang akan pindah ke
    core di I3/I4 (`player`, `sleep`, `lyrics`, `library`, `editor`, `matching`). `commands`,
    `downloads`, dan mode jendela di `session` tetap memakai `Emitter`, karena tetap di shell.
  - Nama metodenya sengaja `emit`, supaya pembaca tes patokan (yang mencari
    `.emit(event, payload)`) tetap menemukan setiap pengiriman. Pembaca itu kini juga membaca
    `crates/onsa-core/src`.
  - `onsa_core::paths::Folders` memuat `data`, `cache`, `logs`, `config`. `setup` menentukannya
    sekali (dari `ONSA_DATA_DIR` lewat `Folders::under`, atau dari Tauri) dan mendaftarkannya
    sebelum library dibuka, supaya tema pengguna tetap terbaca bila library gagal dibuka.
    Folder konfigurasi kini ditentukan saat mulai, bukan saat daftar tema diminta; di Windows
    dan Linux folder itu berasal dari sumber yang sama dengan folder data, yang memang sudah
    wajib ada.
- **Alasan**: perubahan paling kecil yang membuat I3 bisa memindah kode pengirim event tanpa
  membawa Tauri, sementara JSON yang sampai ke jendela dijamin tidak berubah.

## 2026-12-04 · Pemutar, timer, dan lirik lewat `Host` (I3)

- **Konteks**: I3 memindah logika `player.rs`, `sleep.rs`, dan urutan sumber lirik ke
  `onsa-core`, sementara command tetap di `src-tauri`.
- **Keputusan**:
  - Tiap modul punya trait `Host` sendiri berisi hanya yang ia butuhkan dari shell (di atas
    `Events`). `src-tauri` mengisi ketiganya pada satu tipe, `Shell(AppHandle)`, di modul
    masing-masing. Karena `Events` generik, `Host` juga dipakai sebagai parameter generik:
    `Player<H>`, dan `src-tauri` menulis `type Player = Player<Shell>` supaya semua
    `State<Player>` dan command tidak berubah.
  - Yang masih bergantung pada kode yang baru pindah di I4/I5 (tampilan media sistem, penyimpanan
    sesi, `LibraryService`) tetap di `src-tauri` di belakang metode `Host`, dengan isi yang sama
    persis.
  - `ErrorCode`, `TrackDto`/`QueueEntryDto`, dan `QueueState` dipindah dulu apa adanya, masing-
    masing satu commit, karena pemutar dan lirik menjawab dengannya.
  - `SleepTimer` kini `Clone` (isinya sudah `Arc`), supaya utas timer membersihkan dirinya lewat
    salinannya sendiri, bukan mencari timer lagi di state aplikasi.
- **Alasan**: perubahan paling kecil yang mengeluarkan Tauri dari ketiga modul tanpa mengubah
  nama, argumen, jawaban, atau event apa pun.

## 2026-12-04 · Timer "akhir lagu" berhenti di mesin, bukan di timer

- **Konteks**: timer tidur mode "akhir lagu" melihat pemutar tiap 0,5 detik, jadi lagu berikutnya
  sudah mulai (atau sudah masuk crossfade) sekitar 0,4 detik sebelum timer menjeda.
- **Keputusan**: mesin audio mendapat tanda "berhenti sesudah entri ini" (`Engine::end_after`,
  memakai `QueueId` supaya tahan suntingan antrean). Dengan tanda itu mesin tidak membuka lagu
  berikutnya (tidak ada gapless dan tidak ada crossfade ke sana), lalu tepat setelah sampel
  terakhir terdengar ia menjeda di awal lagu berikutnya dan mengirim `Event::EndedAfter`. Timer
  memasang tanda itu begitu dinyalakan, memindahnya bila pendengar melompat lagu, dan baru
  mengembalikan volume setelah mesin berhenti. Sama untuk lagu terakhir mode "sesudah N lagu".
  Tanda dipasang dan dilepas di bawah kunci yang sama dengan pembatalan timer, supaya utas timer
  lama tidak bisa memasangnya lagi sesudah dibatalkan.
- **Batas**: bila tanda datang saat lagu berikutnya sudah ada di ring buffer, mesin mengulang dari
  posisi pendengar dengan flush. Flush memudar selama 60 ms memakai audio yang tersangga, jadi
  timer yang dinyalakan kurang dari 60 ms sebelum akhir lagu masih membiarkan awal lagu berikutnya
  terdengar memudar (dicatat sebagai `shortcut:` di `worker.rs`).
- **Tambahan (audit)**: bila mesin sudah menjeda sendiri, timer tidak memanggil jeda lagi; ia
  baru tahu paling lambat satu detak (0,5 s) kemudian, dan jeda kedua itu menjeda lagu yang
  pendengar putar di sela waktu itu. Aksi "berhenti" dan "tutup" tetap dijalankan.
- **Alasan**: hanya mesin yang tahu batas lagu sampai ke sampelnya.

## 2026-12-04 · Batch lirik (M17)

- **Konteks**: SPEC M17 meminta "Cari lirik semua" untuk banyak lagu, satu folder, atau seluruh
  library, di background, bisa dihentikan dan dilanjutkan, tanpa menimpa lirik yang sudah ada.
- **Keputusan**:
  - Daftar lagu sebuah run disimpan di tabel baru `lyrics_batch` (skema v8): satu baris per lagu
    (`track_id` kunci utama, jadi tidak bisa dobel), dengan `kind` kosong selama belum dikerjakan.
    Menambah lagu ke run yang belum selesai menambah daftarnya; run yang sudah selesai dihapus
    dulu. Run tidak dilanjutkan otomatis saat Onsa dibuka; pendengar menekan "Lanjutkan".
  - "Sudah punya lirik" berarti ada lirik dari mana pun: ketikan/tempelan pendengar, `.lrc`,
    lirik tertanam, atau cache LRCLIB. Lagu seperti itu tidak disentuh dan masuk laporan dengan
    tanda "sudah ada". Lagu yang sebelumnya dijawab LRCLIB "tidak ada" tidak ditanyakan lagi.
  - Hanya hasil LRCLIB yang ditulis, dengan cara yang sama seperti pencarian satu lagu (cache DB,
    ditambah `.lrc` bila pengaturannya menyala).
  - LRCLIB ditanya paling sering sekali tiap 1,5 detik. Bila dua kali berturut-turut tidak bisa
    dihubungi, run berhenti sendiri dan lagu itu tetap menunggu, alih-alih menandai sisa library
    sebagai gagal.
  - Pilihan "banyak lagu" memakai daftar yang sedang dilihat (album, playlist, hasil cari), karena
    daftar lagu belum punya pilihan banyak baris. Folder diambil dari lagu yang diklik kanan, jadi
    tidak perlu dialog folder.
- **Alasan**: penyimpanan di library sudah menjamin "aman bila ditutup" dan "tanpa dobel" sekaligus,
  tanpa berkas status terpisah.
- **Tambahan (audit, sebelum dirilis)**:
  - Status run dikirim sekali per lagu, jadi dihitung dengan satu query hitung atas tabel
    `lyrics_batch` saja, tanpa join ke `track_view`. Daftar lengkap hanya dibaca untuk laporan.
    Indeks run diganti menjadi indeks parsial atas lagu yang belum dikerjakan
    (`lyrics_batch_todo`), supaya mencari lagu berikutnya tidak melewati semua lagu yang sudah
    selesai. Skema v8 diubah di tempat karena belum pernah dirilis.
  - "Lanjutkan" atau "Cari" yang datang saat utas run sedang berakhir tidak lagi hilang: resume
    membatalkan permintaan berhenti pada utas yang masih hidup, dan utas memeriksa daftar sekali
    lagi di bawah kunci yang sama sebelum berakhir.
  - Layout-check mengabaikan apa yang menurut `checkVisibility()` tidak digambar. WebView2
    menyimpan kotak isi `<details>` yang tertutup, sehingga laporan run terbaca bertumpuk.

## 2026-12-04 · Tempel lirik dan editor ketuk (sisa M17)

- **Konteks**: SPEC M17 meminta teks lirik yang ditempel dirapikan otomatis (label bagian, baris
  iklan, nama kontributor dibuang), dan editor ketuk-untuk-sinkron, tanpa membongkar halaman web.
  Pemilik proyek menambahkan: lirik yang sudah ada tidak boleh hilang tanpa konfirmasi.
- **Keputusan**:
  - Pembersih (`onsa_core::lyrics::paste::tidy`) bekerja per baris dengan aturan tetap:
    spasi aneh dan karakter lebar-nol dibuang; label dalam kurung siku atau kurawal dibuang;
    label dalam kurung bulat atau tanpa kurung dibuang hanya bila menyebut bagian lagu (Verse,
    Chorus, Reff, Bait, dan sejenisnya), supaya "(ooh, ooh)" dan "Hook me up" tetap ada; nomor
    baris `1.` / `2)` / `03 -` di depan dibuang (angka tanpa tanda baca seperti "99 balon"
    tetap); baris yang hanya angka, "N Contributors", "… Lyrics", "You might also like",
    "See … Live", tautan, dan akhiran "12Embed" dibuang; baris kosong berturut-turut menjadi satu.
    Baris berwaktu dan tag LRC (`[ar:…]`) dibiarkan.
  - Pembersih tidak jalan sendiri saat menempel: pendengar menekan "Rapikan" dan melihat hasilnya
    sebelum menyimpan.
  - Lirik sendiri disimpan sebagai suntingan tag (sumber "edited", lewat `apply_edits`), sama
    seperti lirik yang diketik di editor tag. Jadi penggantiannya tercatat di Riwayat dan bisa
    dibatalkan. Berkas `.lrc` dan tag di dalam berkas lagu tidak pernah ditulis.
  - Menyimpan saat lagu sudah punya lirik dari sumber mana pun (sunting, `.lrc`, tag, cache
    LRCLIB) ditolak dengan kode `would_replace`, kecuali pendengar sudah setuju lewat dialog
    "Ganti lirik yang ada?". Teks yang sama dengan yang sudah ada tidak dianggap penggantian.
  - Editor ketuk bekerja pada lagu yang sedang diputar. Waktu ketukan diambil dari posisi
    terakhir yang dilaporkan, ditambah jam sejak laporan itu selama lagu diputar, karena posisi
    hanya dilaporkan 10 kali per detik. Ketukan tidak pernah lebih awal dari baris di atasnya.
    Baris yang tidak diketuk disimpan tanpa waktu. Baris kosong tidak ikut.
  - Lirik bersinkron yang disimpan pendengar mengembalikan geseran waktu lagu itu ke 0, karena
    geseran lama dibuat untuk lirik lain.
- **Alasan**: aturan tetap yang bisa diuji lebih mudah diperiksa daripada tebakan, dan menyimpan
  lewat suntingan memakai riwayat yang sudah ada alih-alih membuat cadangan sendiri.

## 2026-12-05 · Batch lirik saat LRCLIB menolak, membatasi, atau mati

- **Konteks**: di library pemilik proyek, batch berhenti di lagu ke-131 dari 477 dengan "LRCLIB
  tidak bisa dihubungi", dan berhenti lagi setiap kali dilanjutkan. Lagu itu satu album penuh
  dalam satu berkas (8088 detik). LRCLIB menjawab HTTP 400 `"duration: must be between 1 and
  3600"`, dan Onsa menganggap semua jawaban selain 2xx/404 sebagai "tidak bisa dihubungi".
  Bukan 429, bukan timeout, bukan DNS. Lognya tidak menyebut penyebabnya, karena detail galat
  hanya dicatat di level debug.
- **Keputusan**:
  - Durasi di atas 3600 detik tidak dikirim ke LRCLIB.
  - Jawaban LRCLIB dibagi tiga (`net::Verdict`): menjawab (2xx, 404); "belum bisa" (408, 429,
    5xx, koneksi gagal, timeout); pertanyaannya ditolak (4xx lain). Yang ditolak dicatat di
    laporan sebagai tidak ketemu dengan alasan "LRCLIB menolak pertanyaannya". Ini tidak disimpan
    di cache lirik, dan batch berjalan terus.
  - Saat "belum bisa", lagu yang sama ditanyakan lagi sesudah 5 s, 15 s, 60 s, lalu 5 menit.
    Kalau ada `Retry-After` dalam detik, nilainya yang dipakai, paling lama 15 menit. Sesudah
    percobaan terakhir batch berhenti sendiri dengan pesan, dan lagu itu tetap di daftar.
    Lanjutkan meneruskan dari lagu itu.
  - Sesudah 429, jeda dasar antarpertanyaan dalam batch itu dilipatgandakan, dari 1,5 s sampai
    paling lama 12 s.
  - Penolakan yang badannya bukan JSON (halaman 429 dari Cloudflare) tetap dibaca status dan
    `Retry-After`-nya. Ini lewat `ask_json_or_refusal`, khusus LRCLIB. `ask_json` untuk
    MusicBrainz dan AcoustID tidak berubah.
  - Lanjutkan, bila internet menyala, membuka lagi lagu yang terlewat karena internet mati
    (alasan `offline`). Bila tidak ada lagu tersisa, tombolnya "Coba lagi yang terlewat".
  - Kegagalan mengirim permintaan (timeout, DNS, koneksi ditolak) dicatat di log pada level
    info, beserta rantai sebabnya.
  - Waktu tunggu tidak pernah lebih pendek dari jeda dasar saat itu, supaya angka yang
    ditampilkan sama dengan tunggu sebenarnya. Backend mengirim lamanya sekali saat mulai
    menunggu, dan halaman Lirik menghitung mundur sendiri tiap detik.
- **Alasan**: satu lagu yang tidak bisa ditanyakan tidak boleh menghentikan sisa library.
  Gangguan sesaat ditunggu, bukan dicatat sebagai "tidak ketemu". Waktu tunggu total sekitar 6
  menit sebelum berhenti: cukup untuk gangguan singkat, tanpa membuat batch diam sepanjang
  malam.

## 2026-12-05 · Library, sesi, editor, tidy, folder, dan pencocokan ke `onsa-core` (I4)

- **Konteks**: I4 memindah logika `library.rs`, bagian antrean/posisi `session.rs`, `editor.rs`,
  `tidy.rs`, `folders.rs`, dan `matching.rs`/`online.rs` ke `onsa-core`, kecuali bagian fpcalc.
- **Keputusan**:
  - `LibraryService<E>` generik atas `Events`; `src-tauri` menulis
    `type LibraryService = LibraryService<Shell>`, jadi semua `State<LibraryService>` tetap.
    Membuka database dan memutuskan rescan pertama tetap di shell, karena galat pembukaan
    dibaca `startup.rs` sebagai `anyhow` (termasuk `UnsupportedSchema`).
  - Fungsi core menerima `&LibraryService<E>` dan bersifat sinkron. Command yang menulis atau
    memindah berkas tetap `async` di shell dan memanggil core di `spawn_blocking`, seperti dulu.
  - Pemilih folder/berkas (dialog), perintah program luar (`program_*`), dan protokol `onsa://`
    tetap di shell. Menjalankan fpcalc ada di balik trait kecil `acoustid::Fingerprinter`
    (`present`, `check`, `read`); `src-tauri` mengisinya dengan `Fpcalc(Programs)`, karena
    `onsa-core` tidak boleh memakai `onsa-downloader`. Pertanyaan ke AcoustID ikut pindah ke
    `onsa_core::acoustid`.
  - Nama field editor dan tidy sama persis, jadi editor memakai `tidy::field_of`.
  - Tes patokan mencari pemeriksa hash sampul (`is_a_hash`) di semua crate, bukan hanya di
    `src-tauri`; isi rekamannya tidak berubah.
- **Alasan**: perubahan terkecil yang mengeluarkan Tauri dari logika ini tanpa mengubah nama,
  argumen, jawaban, atau event apa pun.

## 2026-12-06 · Pagar desktop di `src-tauri/src/desktop/` (I5)

- **Konteks**: I5 mengumpulkan yang khusus desktop di balik `cfg(desktop)` tanpa mengubah
  perilaku desktop.
- **Keputusan**:
  - Modul dipindah apa adanya ke `src-tauri/src/desktop/`. `lib.rs` memasangnya dengan
    `#[cfg(desktop)] mod desktop;` dan `#[cfg(desktop)] use desktop::{…};`, jadi semua jalur
    `crate::tray`, `crate::downloads`, dan lainnya tetap berlaku.
  - Command yang hanya untuk desktop (`tray_setup`, `window_set_mini`) pindah ke modulnya, dan
    entri di `generate_handler!` diberi `#[cfg(desktop)]`. Tauri 2.11 menerima atribut itu, dan
    tes patokan tetap membaca nama yang sama.
  - `session.rs` dipecah: bagian jendela ke `desktop/window.rs`; `save`, `load`, dan
    `MAIN_WINDOW` tetap bersama (dipakai pemutar dan layar galat saat mulai).
  - `app_state` menerima `AppHandle` sebagai ganti `State<WindowMode>`. Keduanya diisi Tauri,
    jadi argumen IPC-nya sama; di luar desktop `mini` selalu `false`.
  - `delete.rs`: di Android/iOS crate `trash` tidak dipasang dan setiap tempat dijawab
    `NoTrashHere`. Janji "tidak pernah menghapus permanen" tetap berlaku.
  - `online.rs` tidak dipindah (tidak ada di daftar I5). Ia masih memakai `onsa-downloader` dan
    `Fpcalc`, jadi `src-tauri` belum terkompilasi untuk Android. Ini dibereskan saat aplikasi
    Android dibuat.
- **Alasan**: perubahan terkecil yang memagari kode desktop sambil menjaga nama, argumen,
  jawaban, dan event tetap sama.

## 2026-12-06 · Cek kompilasi Android memakai NDK di runner (I6)

- **Konteks**: `rusqlite` (bundled) dan `aws-lc-sys` (TLS untuk `reqwest`) mengompilasi kode C,
  jadi `cargo check` untuk Android butuh compiler C untuk target itu.
- **Keputusan**: pakai NDK yang sudah terpasang di `ubuntu-latest` (`ANDROID_NDK_LATEST_HOME`),
  lewat `CC_`/`CXX_`/`AR_aarch64_linux_android` dengan clang API 29, tanpa action atau unduhan
  tambahan. Hanya `aarch64-linux-android`, dan dengan `-D warnings`, supaya kode mati di balik
  `cfg` ikut ketahuan.
- **Alasan**: tidak menambah dependensi CI, dan cukup untuk syarat I6. Target lain (armv7,
  x86_64) ditambahkan bila aplikasi Android sungguhan dibuat.

## 2026-12-06 · Sampul sebagai editan, dan "(beragam)" di Rapikan (M7b)

- **Konteks**: SPEC §8 meminta sampul bisa diganti, dihapus, dan diekspor, serta ditanam ke
  berkas paling besar 1200 px dengan opsi mempertahankan aslinya. Selama ini sampul hanya
  penunjuk di database dan thumbnail di cache. Edit massal juga belum mengenal "(beragam)".
- **Keputusan**:
  - Perubahan sampul disimpan sebagai override biasa bernama `cover`. Nilainya hash gambar,
    atau `-` untuk "tanpa sampul" (bukan NULL, supaya tetap bisa dibedakan dari "tidak ada
    override" di catatan urungkan). Jadi "Tulis ke berkas", ringkasan, dan Riwayat bekerja
    seperti untuk field lain. Tanpa migrasi.
  - Gambar utuh disimpan di cache sampul sebagai `<hash>.orig`, hanya untuk gambar yang
    diberikan ke Onsa (Cover Art Archive) dan gambar berkas yang akan ditimpa (untuk urungkan).
    Sampul hasil pindai tetap dibaca dari berkasnya atau dari `cover.*` di foldernya.
  - Yang dihitung sampul di berkas adalah gambar bertipe *front cover* dan gambar tanpa tipe.
    Foto band atau sampul belakang tidak disentuh saat sampul diganti atau dihapus.
  - Gambar yang lebih besar dari 1200 px diubah ke JPEG kualitas 90. Pemeriksaan sesudah
    menulis untuk sampul hanya mengecek ada/tidaknya gambar, karena isinya memang berbeda dari
    aslinya bila diperkecil.
  - Pemindai menerapkan override `cover` sesudah membaca berkas, supaya sampul yang dihapus di
    Onsa tidak kembali dari `cover.jpg` di folder.
  - Opsi ukuran asli disimpan di `MetadataPrefs.keep_full_covers` (bawaan mati).
  - Total trek, total disk, dan komentar tidak dimasukkan ke `track_view`. Editor membacanya
    dari berkas seperti komposer dan lirik, sehingga tidak perlu migrasi.
  - "(beragam)" ditempatkan di edit massal halaman Rapikan, yang sudah punya cakupan, ringkasan,
    dan Riwayat. Daftar lagu belum punya pilihan banyak baris, dan menambahkannya hanya untuk ini
    akan lebih besar dari fiturnya sendiri.
  - Mengganti sampul dengan berkas gambar dari disk belum dibuat; mengganti tetap lewat Cover Art
    Archive.
- **Alasan**: memakai jalur override yang sudah ada memberi pratinjau, penulisan aman, dan
  urungkan tanpa membangunnya dua kali.

## 2026-12-07 · Shell Android yang terkompilasi (A1)

- **Konteks**: keputusan pemilik proyek 2026-12-07 menaruh Android sebelum v1.7, mulai dari A1.
  SPEC §15 A1 meminta `src-tauri` bisa dibangun untuk Android tanpa fitur baru, dengan tes
  patokan desktop lulus tanpa diperbarui.
- **Keputusan**:
  - Command `program_*` dan pengelola program pindah ke `desktop/programs.rs`. Pencocokan
    meminta fingerprinter lewat satu fungsi: `fpcalc` di desktop, dan di HP fingerprinter yang
    selalu "tidak ada" (pesan yang sama dengan desktop tanpa fpcalc).
  - Dependensi khusus desktop memakai tabel target
    `cfg(not(any(target_os = "android", target_os = "ios")))`, bukan hanya `android` seperti
    tertulis di SPEC, supaya sama persis dengan `cfg(desktop)` dan dengan `trash` di
    `onsa-library`.
  - Tiga command pemilih folder (`pick_folder`, `folders_pick`, `tidy_pick_folder`) hanya
    dibangun di desktop, karena `blocking_pick_folder` di tauri-plugin-dialog memang khusus
    desktop.
  - Folder library di HP adalah `Music` di dalam folder data aplikasi, bukan folder data itu
    sendiri, supaya `library.db` dan `bin/` tidak ikut dipindai. Folder ini dibuat dan
    ditambahkan di setiap start (menambah folder yang sudah ada tidak mengubah apa-apa, lalu
    memindai ulang).
  - UI mengenali Android dari `navigator.userAgent` (`onPhone` di `backend.ts`), seperti
    deteksi Windows yang sudah ada, supaya tidak ada perubahan tipe IPC. Layar pertama dilewati
    di HP, dan tombol tambah/pindah/kecualikan folder disembunyikan.
  - Alamat sampul (`protocolUrl`) belum diubah untuk Android, karena tes patokan
    `cover-address.txt` menjaganya dan A1 mensyaratkan patokan tidak diperbarui. Kalau webview
    Android butuh bentuk `http://onsa.localhost`, itu dikerjakan di A2.
  - Nama crate library menjadi `onsa_lib` dengan `crate-type = ["staticlib", "cdylib", "rlib"]`
    (pola templat Tauri). Nama program tetap `onsa`. Tanpa nama berbeda, Windows menulis
    `onsa.pdb` dua kali. Arahan log debug mendapat `onsa_lib=debug`.
  - Proyek Android (`src-tauri/gen/android`) dibuat ulang di CI dengan `tauri android init`,
    belum disimpan di repo, sampai ada milestone yang perlu mengubahnya (A3).
  - `minSdkVersion` 29 di `tauri.conf.json`. Bawaan Tauri adalah 24, dan di bawah API 26 NDK
    tidak punya `libaaudio`, sehingga linker gagal.
  - tauri dinaikkan dari 2.11.5 ke 2.12.5 (dan `@tauri-apps/api` ke 2.12.5). Di tao 0.35, yang
    dipakai tauri 2.11, `ndk-context` tidak pernah diisi, jadi cpal panic saat membuka AAudio dan
    mesin audio berhenti. tao 0.37 mengisinya saat activity dibuat. tauri 2.13 tidak dipilih
    karena ia menaikkan gtk ke 0.19 dan bentrok dengan tauri-plugin-dialog 2.7. Lisensi
    dependensi baru lolos `cargo deny`.
  - CLI Tauri untuk Android dijalankan lewat `npm run tauri` dari `ui/`, dengan
    `TAURI_APP_PATH`/`TAURI_FRONTEND_PATH`. Sesudah `android init`, `rootDirRel` di
    `app/build.gradle.kts` diarahkan ke `ui/`, karena Gradle memanggil CLI lagi dari folder itu
    dan `src-tauri/` tidak punya `package.json`.
  - Uji emulator dikerjakan lewat `adb` (`screencap`, `input tap`, `run-as`), yang hanya bekerja
    di dalam emulator. Computer use sedang dipakai sesi lain saat uji berjalan. Ini juga tetap
    di dalam aturan CLAUDE.md tentang tidak mengendalikan aplikasi lain.
- **Alasan**: perubahan terkecil yang membuat shell terkompilasi untuk Android tanpa mengubah
  command, event, atau tipe IPC desktop.

## 2026-12-07 · Susunan HP (A2)

- **Konteks**: SPEC §15 A2 meminta preset **HP** yang dipilih otomatis di layar sempit, target
  sentuh 48 dp, tekan lama pengganti hover, dan pemeriksa tata letak di 360×800 dan 412×915.
- **Keputusan**:
  - HP adalah `Arrangement` biasa di `arrangement.ts` (data, seperti preset lain), dipakai bila
    lebar jendela di bawah 600 px, apa pun pilihan pengguna. Pilihannya tidak disimpan, jadi
    jendela desktop yang dipersempit lalu dilebarkan kembali ke susunan semula. Di halaman
    Tampilan, pilihan susunan diganti satu kalimat penjelasan selama HP berlaku.
  - Mode sentuh ditentukan dari Android di user agent **atau** `(pointer: coarse)`, dan ditandai
    `data-onsa-touch` di `<html>`. Emulator melaporkan pointer `fine`, jadi media query saja
    tidak cukup. Gaya sentuh memakai `:root[data-onsa-touch]`, bukan `@media (pointer: coarse)`.
  - 48 dp diterapkan lewat satu aturan luas di `app.css` (tombol, select, tab, opsi, label kotak
    centang) ditambah aturan per komponen untuk baris daftar (48 px) dan fader EQ (lebar 48 px,
    dua baris berisi lima di layar sempit). Pegangan seret di daftar lagu disembunyikan; tombol
    hapus di antrean selalu tampak.
  - Tekan lama: menu konteks sudah datang sendiri dari WebView Android (`contextmenu` saat
    ditekan lama). Tooltip tema (`use:tip`) muncul setelah jari ditahan 500 ms dan hilang saat
    jari diangkat. `title` bawaan tidak diganti.
  - Fitur desktop yang tidak punya padanan di HP (Unduhan, program luar, pemilih folder, tray,
    pemutar mini, folder log) disembunyikan, bukan ditampilkan sebagai tombol mati.
  - `protocolUrl` memakai `http://onsa.localhost` di Android, seperti di Windows. Di emulator
    `onsa://` gagal dan `http://onsa.localhost/cover/1/128` termuat. Tes patokan
    `cover-address.txt` diperbarui untuk baris ini saja; alamat di Windows dan Linux tidak berubah.
  - Halaman diberi padding `env(safe-area-inset-*)` dan `viewport-fit=cover`, karena templat
    Tauri menyalakan `enableEdgeToEdge()`. Di desktop nilainya 0.
  - Menu konteks daftar lagu digeser masuk bila keluar dari jendela, diukur dari posisi nyata
    menu (di Chrome 113 kotak container query menjadi kotak penampung `position: fixed`).
  - Diperbaiki sekalian: di jendela sempit (di bawah 700 px konten) semua susunan Sedang diputar
    menumpuk di satu sel grid, karena penempatan `grid-area` milik tiap susunan lebih kuat dari
    aturan penumpuk. Ini juga terjadi di desktop dengan jendela sempit.
- **Alasan**: memakai sistem susunan yang sudah ada, tanpa tipe IPC baru dan tanpa mengubah
  perilaku desktop di lebar biasa.

## 2026-12-07 · Android 10 dengan WebView 111 atau lebih baru

- **Konteks**: uji A1 di emulator Android 10 menunjukkan mesin jalan tetapi layar kosong. Image
  `google_apis` Android 10 membawa Android System WebView 74, yang tidak bisa diperbarui di
  emulator. Pemilik proyek memutuskan (2026-12-07): **terima**, catat syaratnya di SPEC, jangan
  unduh WebView dari luar dl.google.com, dan tampilkan pesan, bukan layar kosong.
- **Keputusan**:
  - Versi minimum **111**, dari fitur yang benar-benar dipakai: `color-mix()` di enam berkas gaya
    (Chrome 111), dan target build bawaan Vite 8 (`baseline-widely-available`, yaitu
    `chrome111`), yang berarti sintaks JS di bundel tidak diturunkan di bawah 111. Fitur lain
    lebih rendah: container query, `cqw`, dan `:has()` 105; `?.` dan `??` 80. Target Vite tidak
    diturunkan, karena `color-mix()` tetap mengikat di 111.
  - Pengaman di `ui/static/webview-check.js`, dimuat lewat `<script src>` di `<head>` sebelum
    aplikasi (CSP hanya mengizinkan skrip `'self'`). Ditulis ES5, membaca `Chrome/<versi>` dari
    user agent; tanpa `Chrome/` (WebKitGTK) atau di 111 ke atas ia tidak berbuat apa-apa. Di
    bawah 111 isi `<body>` diganti judul dan satu paragraf.
  - Pengecualian aturan: teks pesan (id/en, dipilih dari `navigator.language`) dan warnanya
    ditulis langsung di berkas itu, bukan lewat kamus i18n dan variabel tema, karena kamus dan
    tema ada di bundel yang justru tidak bisa jalan di WebView setua itu.
- **Alasan**: WebView di HP Android 10 sungguhan diperbarui Play Store, jadi menurunkan target
  build demi WebView 74 tidak sebanding. Pesan yang jelas lebih baik daripada layar kosong.

## 2026-12-08 · Putar di latar belakang dan kontrol media di Android (A3)

- **Konteks**: SPEC §15 A3 meminta plugin Tauri berbahasa Kotlin untuk *foreground service*,
  `MediaSession`, kontrol di notifikasi dan layar kunci, *audio focus*, headset dicabut, dan
  baris lirik di notifikasi. Pemilik proyek (2026-12-07) juga meminta inset bawah diambil dari
  Kotlin, karena WebView tidak melaporkan garis gestur.
- **Keputusan**:
  - Plugin baru `crates/tauri-plugin-onsa-phone` (Rust + `android/` Kotlin), dibuat dengan pola
    plugin resmi Tauri (`tauri-plugin` sebagai build-dependency, `links`). Kotlin hanya memakai
    API Android bawaan (`android.media.session.MediaSession`, `Notification.MediaStyle`,
    `AudioFocusRequest`), ditambah appcompat yang sudah dipakai tauri-plugin-dialog. Tidak ada
    dependensi baru selain itu.
  - Arah komunikasi tanpa WebView, karena WebView dijeda saat layar mati: Rust memanggil
    `update` (apa yang diputar), dan satu thread Rust menunggu `nextAction` yang dijawab Kotlin
    saat tombol ditekan. Tombol diteruskan ke `Player` seperti di `desktop/media.rs`.
  - Baris lirik dihitung di Rust (`android/media.rs`, aturan yang sama dengan `line_at`) setiap
    250 ms selama memutar, dari lirik yang sudah ada (`assemble` tanpa memulai pencarian).
    Android 14 punya tempat resmi untuknya: teks kedua kartu media (diuji di emulator).
  - Notifikasi baru muncul saat lagu pertama kali diputar, bukan saat antrean dipulihkan dalam
    keadaan jeda. Service latar depan hidup sejak mulai memutar sampai pemutaran berhenti.
  - Fokus audio: kehilangan sementara (panggilan) menjeda lalu melanjutkan; kehilangan permanen
    hanya menjeda; *ducking* diserahkan ke sistem.
  - Teks notifikasi (nama kanal, label tombol) memakai string resource Android (`values`,
    `values-in`), bukan kamus i18n antarmuka, karena dibaca oleh sistem, bukan oleh halaman.
  - Inset: Kotlin membaca `WindowInsets` (bilah sistem dan potongan layar) dalam piksel CSS.
    Halaman memintanya lewat perintah plugin `insets` saat mulai dan saat ukuran berubah, lalu
    `body` memakai yang lebih besar antara itu dan `env(safe-area-inset-*)`. Izinnya
    (`onsa-phone:default`) masuk capability `default`; plugin didaftarkan di semua platform
    supaya izin itu dikenal, dan di desktop ia tidak berbuat apa-apa.
  - Tes patokan `ipc-types.txt` bertambah dua tipe plugin (`NowPlaying`, `Action`). Keduanya
    lewat antara Rust dan Kotlin, bukan ke jendela; patokan memang mencatat semua tipe serde.
- **Alasan**: kontrol media yang tetap jalan saat layar mati harus hidup di luar WebView; API
  bawaan Android cukup untuk itu tanpa menambah pustaka.

## 2026-12-08 · A3 diterima sebagai "selesai di emulator" (keputusan pemilik proyek)

- **Konteks**: kriteria selesai A3 (SPEC §15) meminta uji di HP sungguhan: 30 menit layar mati,
  kontrol layar kunci dan headset, panggilan masuk, merek HP dicatat. Semua yang bisa diuji di
  emulator Android 14 lolos (PROGRESS 2026-12-08 · A3).
- **Keputusan**: A3 diterima sebagai selesai di emulator. Uji di HP sungguhan tidak menahan A4;
  semuanya dikumpulkan menjadi **satu sesi uji pemilik proyek sebelum A7**, dengan daftar
  centang di `docs/uji-hp.md`. Setiap milestone A berikutnya menambah bagiannya sendiri ke
  berkas itu.
- **Alasan**: hanya pemilik proyek yang punya HP sungguhan; satu sesi uji sebelum rilis lebih
  hemat daripada satu sesi per milestone, dan A7 (rilis) memang butuh HP sungguhan juga.

## 2026-12-08 · Sinkron HP–laptop (A4)

- **Konteks**: SPEC §15 A4. Pemilik proyek memutuskan (2026-12-08): HTTP lokal dengan kunci hasil
  pairing; statistik dua arah (jumlah putar dikirim sebagai selisih, rating yang terakhir diubah,
  "terakhir diputar" yang paling baru); lagu yang hilang dari laptop dihapus dari HP, tetapi HP
  bertanya dulu bila lebih dari 20 lagu atau lebih dari 10%; pairing dengan kode dulu, QR nanti.
  Pemilik proyek juga meminta jalur sambung manual bila penemuan otomatis tidak jalan di jaringan
  emulator.
- **Keputusan**:
  - **Batas crate**: crate baru `onsa-sync` hanya mengurus pengiriman (HTTP/1.1 kecil di atas
    `std::net`, tanda tangan HMAC-SHA256, unduhan yang bisa dilanjutkan, penemuan lewat UDP).
    Ia tidak bergantung pada crate Onsa lain, supaya kelak bisa dipakai Komaya dan MyuDAW
    (SPEC §17.7). Isi sinkron (manifest, statistik, migrasi V9) ada di `onsa-library::sync`.
    Keduanya disatukan di `onsa-core::sync` (laptop dan HP), dan `src-tauri/src/sync.rs` hanya
    berisi command.
  - **Tanpa crate server dan tanpa mDNS**: server HTTP-nya ±250 baris di atas `std::net` (satu
    permintaan per sambungan, `Content-Length`, `Range: bytes=N-`). Penemuan otomatis memakai
    siaran UDP biasa di port 52741, bukan mDNS: tanpa crate tambahan, dan HP boleh mengirim
    siaran tanpa *multicast lock* yang diminta Android untuk menerima multicast. Dependensi baru
    satu saja: `getrandom` (sudah ada di tree lewat `rand`) untuk kunci dan kode.
  - **Port tetap 52741** (TCP untuk HTTP, UDP untuk ditemukan). Sinkron di laptop **mati sampai
    dinyalakan** di Pengaturan → Sinkron, dan pilihan itu diingat.
  - **Pairing**: laptop menampilkan kode 6 digit yang berlaku 5 menit untuk satu HP; 5 kode
    salah mengakhiri pairing. HP mengirim kode dan namanya (merek + model dari Kotlin); laptop
    menjawab id perangkat dan kunci 32 byte acak. Batasnya: kunci itu lewat jaringan tanpa
    enkripsi satu kali, saat pairing, jadi penyadap di Wi-Fi yang sama pada detik itu bisa
    mencatatnya. QR nanti menutup celah ini: kuncinya ada di layar, tidak lewat jaringan.
  - **Tanda tangan**: `HMAC(kunci, metode \n path \n waktu \n sha256(isi))`, waktu boleh
    berselisih 5 menit. Jawaban laptop tidak ditandatangani (keputusan "tanpa enkripsi" menerima
    itu).
  - **Yang boleh diminta HP**: hanya berkas yang disebut manifest terakhir untuk HP itu, dicari
    lewat peta di laptop, jadi path dari HP tidak pernah menjadi path di laptop. Kalau berkasnya
    berubah (ukuran atau waktu ubah) sejak manifest dibuat, laptop menjawab 409 dan HP
    mengambilnya di sinkron berikutnya.
  - **Di HP**: lagu masuk ke `Music/Laptop/<nama folder library>/...` di folder aplikasi.
    Path dari laptop diperiksa per bagian; `..`, path absolut, dan drive ditolak. Unduhan ditulis
    ke `<nama>.part` (tidak dipindai karena ekstensinya) lalu diganti nama setelah ukurannya
    pas, jadi berkas rusak tidak pernah masuk library dan unduhan yang terputus dilanjutkan dari
    byte terakhir. Lagu yang dipindah di laptop dipindah juga di HP tanpa dikirim ulang.
  - **Yang ikut**: berkas lagu, sampul folder (`cover/folder/front.*`), `.lrc` di samping lagu,
    editan yang disimpan di Onsa (termasuk sampul pilihan, yang gambarnya diambil terpisah),
    lirik dari internet beserta geseran waktunya, statistik, dan playlist (manual dan pintar).
    Playlist dari laptop menimpa salinannya di HP; playlist buatan HP sendiri tidak disentuh.
  - **Statistik tanpa dobel**: HP membuat satu "batch" berisi selisih sejak sinkron terakhir dan
    menyimpannya sebelum dikirim; laptop mencatat batch terakhir per HP dan tidak menambahkan
    batch yang sama dua kali. Batch yang jawabannya hilang dikirim ulang dengan nama yang sama.
    Rating sekarang menyimpan kapan diberikan (`stats.rating_at`, migrasi V9).
  - **Bertanya sebelum menghapus**: HP berhenti sebelum mengubah apa pun dan menanyakan; pilihan
    "Jangan hapus" tetap menjalankan sisa sinkron dan membiarkan lagunya.
  - **Lagu dikenali dari tempatnya dulu**: id lagu di laptop bisa bergeser (folder dihapus lalu
    ditambah lagi memberi id baru). Karena itu HP mencocokkan lebih dulu lewat path relatif,
    ukuran, dan waktu ubah; kalau sama, berkasnya dipakai dengan id yang baru ("adopt") tanpa
    diunduh. Sebuah lagu baru dianggap "dipindah" hanya bila path lamanya tidak diminta lagi dan
    path barunya kosong, dan HP hanya menghapus path yang tidak ada lagi di manifest. Setiap
    selisih statistik membawa path-nya; laptop melewatkan selisih yang id-nya kini menunjuk ke
    lagu lain, jadi jumlah putar tidak pernah tercatat di lagu yang salah.
  - **Sampul dan `.lrc` diambil lebih dulu** daripada lagu. Kalau tidak, pemindai di HP sempat
    mengindeks lagu sebelum `cover.png`-nya ada, dan di uji emulator hanya 2 dari 100 lagu yang
    bersampul.
  - **Temuan**: aplikasi belum pernah memanggil `record_play`, `record_skip`, atau `set_rating`;
    tidak ada antarmuka yang mencatat putaran atau memberi rating. Sinkron statistik sudah jalan
    dan diuji lewat tes Rust, tapi di aplikasi belum ada angka yang bisa dikirim sampai pencatatan
    itu disambung (di luar A4, perlu keputusan pemilik proyek kapan).
  - **Uji**: build uji boleh membatasi server ke mesin sendiri dengan `ONSA_SYNC_BIND=127.0.0.1`
    (hanya dengan `--features test-harness`), supaya tidak memunculkan dialog firewall Windows.
    Emulator mencapai laptop lewat `10.0.2.2`, yang diteruskan ke 127.0.0.1 laptop.
  - Tes patokan desktop bertambah 11 command, 2 event (`sync://laptop`, `sync://progress`), dan
    tipe-tipe sinkron; skema library naik ke versi 9. Perubahan ini memang dimaksud A4.
- **Alasan**: protokol sesederhana mungkin yang tetap menolak perangkat asing dan tidak pernah
  membuat berkas rusak atau dobel; tanpa dependensi besar.

## 2026-12-08 · Kunci pairing tanpa enkripsi diterima sampai pairing QR

- **Konteks**: di A4, kunci hasil pairing lewat jaringan tanpa enkripsi satu kali, saat pairing.
- **Keputusan** (pemilik proyek): batas ini diterima sampai pairing lewat kode QR ada. Sarannya:
  pasangkan HP di Wi-Fi rumah, bukan di Wi-Fi umum. Laptop sudah punya tombol **Lupakan
  perangkat** di Pengaturan → Sinkron, yang menghapus kunci HP itu; permintaan dari HP itu
  sesudahnya ditolak (diuji di `crates/onsa-core/tests/sync.rs`). Labelnya diganti dari
  "Lupakan" menjadi "Lupakan perangkat" supaya jelas.
- **Alasan**: celahnya hanya ada pada detik pairing, dan kunci yang bocor bisa dicabut dari laptop.

## 2026-12-08 · A4b: statistik dengar dicatat aplikasi

- **Konteks**: temuan A4: aplikasi belum pernah mencatat putaran atau rating. Pemilik proyek
  menjadikannya milestone sebelum A7, dengan aturan hitung "didengar minimal 50% atau 4 menit".
- **Keputusan**:
  - Yang dihitung adalah waktu yang **benar-benar didengar**: posisi pemutar yang maju sedikit
    demi sedikit (paling jauh 2 detik per langkah). Seek, atau lompatan lain, tidak dihitung.
    Durasi yang tidak diketahui memakai batas 4 menit saja. Tanpa syarat panjang minimal (beda
    dengan aturan scrobble §11 yang meminta lagu lebih dari 30 detik), karena pemilik proyek tidak
    menyebutnya.
  - Dicatat sekali, saat batasnya tercapai, bukan saat lagu selesai: menutup aplikasi sesudah
    itu tidak menghilangkan hitungan. Logikanya di `onsa-core::listening` (diuji tersendiri),
    dipanggil pemutar lewat `Host::track_played`, lalu `Library::record_play`.
  - Jumlah skip **tidak** dicatat: aturannya belum diputuskan.
  - Rating diberikan di editor lagu (bagian Statistik, lima bintang; mengetuk bintang yang sama
    menghapus rating) dan langsung tersimpan, tidak menunggu "Simpan di Onsa", karena rating
    tidak pernah ditulis ke berkas. Di layar sempit bagian itu disusun satu kolom supaya lima
    bintang 48 px muat.
  - Tes patokan bertambah satu command (`track_rate`) dan field `stats` di `TrackFieldsDto`.
- **Alasan**: perubahan terkecil yang membuat statistik ada di kedua sisi, memakai API library
  yang sudah ada.

## 2026-12-09 · A7: rilis Android

- **Konteks**: SPEC §15 A7 dan §16 menyerahkan distribusi dan kunci tanda tangan ke pemilik proyek.
- **Keputusan** (pemilik proyek): APK dibagikan **hanya sebagai lampiran rilis GitHub**, seperti
  installer desktop; **arm64 saja**; **kunci tanda tangan dibuat pemilik proyek sendiri** (pilihan
  awal "Claude yang buat" direvisi). Langkahnya di `docs/rilis-android.md`.
- **Cara**:
  - Proyek Android tetap dibuat ulang di CI (`tauri android init`). Konfigurasi tanda tangan ada
    di `src-tauri/android-signing.gradle.kts` dan ditempelkan ke `build.gradle.kts` hasil init
    hanya di job rilis; kuncinya dibaca dari env (`ONSA_ANDROID_KEYSTORE_FILE`, kata sandi, alias).
  - Job `release (android)` di `release-build.yml`: kunci dari secret (base64) ke berkas sementara,
    APK rilis arm64, berkas kunci dihapus, `apksigner verify --print-certs`, nama
    `onsa-<versi>-android-arm64.apk` dan `android-sha256.txt`, dilampirkan ke rilis bertag. Tanpa
    secret, job berhenti dengan pesan yang menunjuk ke `docs/rilis-android.md`. Pengaman
    `ONSA_KEYLESS` berlaku juga untuk APK.
  - `versionCode` diturunkan Tauri dari versi (1.6.1 → 1006001), jadi setiap versi lebih tinggi.
- **Temuan saat uji**: APK rilis di emulator tetap membuka soket `webview_devtools_remote`. Sebabnya
  image emulator `userdebug` (`ro.debuggable=1`), yang membuka debugging untuk semua WebView;
  library APK rilis tidak memanggil `setWebContentsDebuggingEnabled` (wry hanya memanggilnya
  dengan `debug_assertions` atau fitur `devtools`, dan keduanya tidak aktif). Di HP sungguhan
  (build `user`) port itu seharusnya tidak ada; diperiksa di `docs/uji-hp.md` (A7).
- **Alasan**: jalur paling sederhana, tanpa akun toko, dan kunci tidak pernah dipegang pihak lain.

## 2026-12-09 · Draf v1.6.1 dipindah ke main dan membawa APK

- **Konteks**: draf v1.6.1 menunjuk `04cad95` (6 Des), sebelum ada kode Android, jadi APK
  bertanda tangan tidak bisa dibangun dari sana.
- **Keputusan** (pemilik proyek): target draf dipindah ke `main` (`d6eb315`), dan semua lampirannya
  (installer Windows, .deb, AppImage, APK, berkas sha256) dibangun ulang dari commit itu. Jadi v1.6.1
  juga berisi aplikasi Android, sinkron (A4), dan statistik dengar (A4b); catatan rilisnya ditambah.
  Rilis tetap draf; pemilik proyek memasangnya dulu, lalu menerbitkannya sendiri.
- **Cara**: Release build dijalankan lewat *Run workflow* di `d6eb315` (run 48242145011, ketiga job
  hijau), artefaknya diunduh, sha256-nya dicocokkan, lalu diunggah ke draf dengan
  `gh release upload --clobber`. Tidak lewat tag, supaya tidak ada tag `v1.6.1` sebelum diterbitkan;
  tag dibuat GitHub saat draf diterbitkan, di target tadi.

## 2026-12-09 · A5: folder Musik HP dibaca lewat path, hanya baca

- **Konteks**: SPEC A5 menyebut `MediaStore` atau folder pilihan pengguna (`content://`), dan
  pemindai mendapat sumber berkas kedua di samping `PathBuf`.
- **Keputusan** (opsi paling sederhana): folder Musik bersama HP
  (`Environment.DIRECTORY_MUSIC`, biasanya `/storage/emulated/0/Music`) dibaca **lewat path biasa**
  dengan izin media: `READ_MEDIA_AUDIO` di Android 13+, `READ_EXTERNAL_STORAGE` (maxSdk 32) di
  bawahnya, dan `requestLegacyExternalStorage` untuk Android 10. Sejak Android 11 akses path ke
  berkas media lewat FUSE sudah cukup, jadi pemindai tetap memakai `PathBuf` dan tidak perlu sumber
  kedua. `content://` dan pemilih folder (SAF) belum dibuat.
- **Cara**:
  - Izin diminta saat dibutuhkan, dari Pengaturan → Library → "Musik di HP". Sesudah diizinkan,
    folder itu ditambahkan sebagai folder library biasa, jadi dipindai ulang setiap Onsa dibuka
    (lagu baru terdeteksi) dan bisa dilepas seperti folder lain.
  - Bila ditolak: penjelasan dan tombol "Buka pengaturan aplikasi"; Onsa tetap jalan dengan lagu
    sinkron. Bila izin dicabut belakangan, lagunya berstatus hilang (baris, rating, dan statistik
    tetap), dan kembali begitu izin diberikan lagi.
  - Hanya baca: `Library::keep_writes_under` membatasi penulisan ke folder data aplikasi di HP.
    Tulis tag, ganti nama, pindah, dan lirik di samping lagu ditolak (`read_only`) untuk berkas di
    luar folder itu. Edit tetap tersimpan sebagai override di Onsa. Hapus berkas sudah tidak ada di
    HP (tidak ada Sampah).
- **Batas yang diketahui**: dengan izin audio saja, `cover.png` dan `.lrc` di samping lagu tidak
  terlihat (emulator Android 14: sampul folder tidak terbaca). Sampul di dalam tag tetap terbaca.
  Hanya folder Musik yang dibaca, bukan Download atau kartu SD.
- **Alasan**: tanpa lapisan berkas baru di `onsa-library`, dan perilaku folder (pindai ulang,
  lepas, hilang lalu kembali) sudah teruji di desktop.


## 2026-12-09 · M11 dibagi: bit-perfect dan mode eksklusif dulu, Opus menyusul

- **Konteks**: pemilik proyek meminta bit-perfect di mesin audio dan mode eksklusif WASAPI desktop
  dikerjakan sebelum A6, dan dibuktikan di laptop. Decoder Opus (bagian lain M11) belum.
- **Keputusan**: satu pilihan **Bit-perfect** di Pengaturan → Output (desktop; di HP menunggu A6).
  Saat menyala:
  - sample rate perangkat mengikuti tiap lagu (seperti "ikuti sumber");
  - ReplayGain, EQ, preamp, limiter, volume, dither, dan crossfade dilewati (`ChainParams.bypass`);
    micro-fade bernilai tepat 1,0 sesudah naik, jadi sampel tidak berubah;
  - Windows: mode eksklusif WASAPI lewat crate `windows` 0.62 (sudah ada di pohon dependensi lewat
    cpal, jadi bukan dependensi baru), thread sendiri dengan prioritas MMCSS "Pro Audio", format
    dicoba 32/32, 32/24, 24/24, 16/16; **hanya sample rate lagu yang diminta**, tidak pernah rate
    perangkat;
  - Linux: "langsung" berarti perangkat `alsa:hw:…`; format bulat (I32, I24) didahulukan.
- **Bila perangkat menolak sample rate lagu** (misalnya 192 kHz di DAC yang hanya 44,1/48/96):
  Onsa **memberi tahu dengan jelas** dan memakai keluaran biasa (shared) di rate perangkat sendiri,
  dengan resampler Onsa yang terlihat di strip. Tidak pernah membuka shared mode di rate lagu, karena
  mixer Windows akan me-resample diam-diam. Strip menampilkan "Bukan bit-perfect: Perangkat tidak
  mendukung 192 kHz: keluaran biasa, di-resample ke 48 kHz" dengan warna caution. Rate yang sudah
  ditolak tidak diminta lagi untuk lagu berikutnya yang sama rate-nya; lagu dengan rate yang
  didukung kembali ke eksklusif.
- **Pergantian rate di batas lagu**: mesin berhenti mengisi, menunggu lagu sebelumnya habis
  terdengar, lalu membuka ulang perangkat dan mulai di awal lagu baru (tidak ada potongan atau
  ping-pong buka-tutup).
- **Alasan tidak bit-perfect** yang dilaporkan: `rate`, `shared` (eksklusif tidak tersedia),
  `lossy` (berkas MP3/AAC/Opus), `narrow` (format perangkat lebih sempit dari berkas).
- **Batas pembuktian di laptop**: VB-Cable memotong sampel 24-bit ke kelipatan 32, jadi bukti
  loopback memakai berkas 16-bit; kebenaran 24-bit dibuktikan dengan tes mesin offline. Bukti di
  DAC sungguhan (Tanchjim Bunny DSP) ada di `docs/uji-hp.md`, supaya keluaran bawaan pemilik
  proyek tidak direbut saat uji otomatis.

## 2026-12-10 · A6: bit-perfect lewat DAC USB di Android

- **Konteks**: A6 dibangun di atas mesin bit-perfect M11. SPEC menulis pilihannya tidak tampil di
  Android lama, sedangkan permintaan pemilik proyek meminta strip menyebut alasan di bawah Android
  14. Pemilik proyek memilih (2026-12-10): **sakelar tampil di semua HP**.
- **Keputusan**:
  - Saat Bit-perfect menyala, keluaran HP memakai AAudio sendiri (`output/aaudio.rs`, crate `ndk`
    0.9 yang sudah ada di pohon lewat cpal, kini dependensi langsung dengan `api-level-29`) dengan
    format 32-bit, 24-bit packed, float, lalu 16-bit. Mati: tetap lewat cpal seperti sebelumnya.
  - Setiap kali perangkat dibuka untuk sebuah lagu, mesin bertanya ke sisi Kotlin (`bitPerfect`
    lewat `set_router`). Di Android 14+ dengan DAC USB, Kotlin memilih `AudioMixerAttributes`
    ber-perilaku `MIXER_BEHAVIOR_BIT_PERFECT` untuk rate lagu dan stereo (format bulat terlebar
    dulu), memanggil `setPreferredMixerAttributes`, dan stream AAudio dibuka tepat dengan format,
    rate, dan id perangkat itu.
  - Bila tidak bisa, Onsa memutar lewat mixer Android **di rate mixer itu sendiri** (resample
    Onsa terlihat; mixer Android tidak pernah me-resample diam-diam), dan menyebut alasannya:
    `android` (di bawah 14), `noDac`, `rate` (DAC tidak punya mixer bit-perfect di rate lagu,
    misalnya 192 kHz di Bunny), atau `mixer` (Android menolak).
  - Mixer bit-perfect dilepas (`clearPreferredMixerAttributes`) saat sakelar dimatikan, saat rate
    berikutnya tidak didukung, dan saat Onsa ditutup, supaya suara lain terdengar lagi.
  - Di HP, strip sinyal tidak tampil; tanda Bit-perfect/Bukan bit-perfect ada di baris format dan
    di "Detail sinyal" Now Playing, dan di Pengaturan → Output.
  - **DAC dicabut**: stream AAudio putus, mesin membuka ulang ke speaker (mulai dari hening dengan
    micro-fade), dan perilaku A3 tetap: Android mengirim "becoming noisy", Onsa berhenti (pause).
    Jadi tidak ada suara keras tiba-tiba; tekan putar untuk lanjut di speaker. Speaker memakai
    volume Android-nya sendiri, terpisah dari volume DAC.
- **Batas yang diketahui**: DAC yang dicolok di tengah lagu (tanpa stream putus) baru dipakai
  bit-perfect mulai lagu berikutnya. Emulator tidak punya perangkat USB, jadi jalur mixer
  bit-perfect hanya diuji di HP sungguhan (`docs/uji-hp.md`, bagian A6).

## 2026-12-10 · A5 diperluas: semua lagu di HP lewat MediaStore, tanpa duplikat

- **Konteks**: A5 versi 2026-12-09 hanya membaca folder `Music` HP. Pemilik proyek meminta semua
  lagu di HP lewat MediaStore, dan memutuskan (2026-12-10): **semua musik di HP**; bila lagu yang
  sama ada di HP dan dikirim laptop, **salinan laptop yang tampil**; dua berkas dianggap sama bila
  **artis, judul, dan album sama** (tanpa beda huruf besar-kecil) **dan durasi selisih ≤ 2 detik**,
  atau, untuk berkas tanpa tag, nama berkas (tanpa ekstensi) dan durasi sama.
- **Keputusan**:
  - Lagu HP masuk sebagai satu folder library, `/storage` (penyimpanan HP dan kartu SD). Isinya
    **tidak ditelusuri**: daftar berkasnya diambil dari MediaStore (`IS_MUSIC != 0`, semua volume)
    setiap kali library dipindai (`Library::list_folder`). Nada dering, notifikasi, rekaman, dan
    pesan suara tidak ikut. Folder itu juga tidak diawasi watcher; lagu baru terdeteksi saat Onsa
    dibuka (dan sesudah sinkron).
  - Berkas tetap dibaca lewat path (sudah cukup sejak Android 11 dengan izin media), jadi pemindai
    dan pemutar tidak berubah. Pengecualian subfolder yang sudah ada tetap berlaku.
  - Duplikat: sesudah folder HP dipindai, salinan HP yang cocok dengan lagu kiriman laptop
    (`sync_files`) dikeluarkan dari library dan dicatat di tabel baru `hidden_copies` (migrasi
    V10) beserta tag dan durasinya, supaya tidak dibaca ulang setiap pindai. Bila salinan laptop
    hilang (laptop menariknya lewat sinkron), catatan itu dilepas dan salinan HP tampil lagi pada
    pindai berikutnya. Berkasnya tidak pernah disentuh. Sesudah sinkron selesai, library dipindai
    ulang supaya duplikat langsung tersembunyi.
  - Statistik dan rating salinan HP yang tersembunyi tidak dipertahankan: yang berlaku milik
    salinan laptop.
  - Sinkron tidak bisa menghapus lagu milik HP: penghapusan sinkron hanya menyentuh berkas yang
    tercatat di `sync_files` dan berada di dalam folder sinkron (`local_path` menolak `..`). Tes
    baru memastikan berkas HP tetap ada sesudah laptop menarik salinannya.
  - Izin: tidak diminta otomatis. Hanya ketika pengguna mengetuk "Izinkan"; bila sudah ditolak
    permanen, Android tidak menampilkan dialog lagi dan Onsa hanya menampilkan cara memberi izin.
  - Folder `Music` versi lama (hanya pernah ada di emulator) dilepas saat Onsa dibuka.
- **Batas yang diketahui**: berkas yang belum diindeks MediaStore (mis. disalin dengan cara yang
  tidak memicu pemindaian media) belum terlihat sampai Android mengindeksnya. Lagu tersembunyi
  yang ada di playlist buatan HP keluar dari playlist itu.

## 2026-12-10 · Decoder Opus (M11): libopus lewat `audiopus_sys`

- **Konteks**: SPEC §3.2 meminta decoder Opus lewat binding libopus (`opus`/`audiopus`) yang
  disambungkan ke demuxer OGG/WebM symphonia. Pemilik proyek memilih libopus lewat audiopus dan
  memintanya di desktop **dan** HP sekaligus (2026-12-10).
- **Keputusan**:
  - Dipakai `audiopus_sys` 0.2.2 langsung (lisensi ISC), bukan `audiopus`: satu-satunya
    `audiopus` yang memakai sys 0.2 masih 0.3.0-rc, dan yang dibutuhkan hanya tiga fungsi
    (`create`, `decode_float`, `destroy`). `audiopus_sys` 0.1 tidak dipakai karena di Windows ia
    menautkan `.lib` siap pakai yang ikut di crate, dan di Android tidak bisa dibangun dari host
    Windows.
  - Fitur `static`: libopus dibangun dari sumber bawaan crate dengan CMake dan ditautkan statis di
    semua OS, jadi paket `.deb` dan APK tidak butuh libopus dari sistem. Alat build bertambah satu:
    CMake (README). Di laptop ini dipakai CMake 3.22.1 dari Android SDK (dl.google.com, lewat
    `sdkmanager`) dengan generator Ninja, karena CMake 3.22 belum mengenal Visual Studio 2026.
  - `audiopus_sys` selalu dioptimasi, juga di build debug (`profile.dev.package`): build Debug
    libopus menautkan C runtime debug MSVC, yang tidak cocok dengan biner Rust.
  - Decoder didaftarkan di registri codec milik Onsa (codec bawaan symphonia ditambah Opus).
    Hanya mono dan stereo (mapping family 0), yang ditulis yt-dlp dan encoder musik; surround
    ditandai gagal decode.
  - Gapless: symphonia 0.6 tidak menerapkan pre-skip Opus (timestamp OGG mulai di 0 tanpa trim)
    dan menghitung panjang OGG dari granule terakhir yang masih menyertakan pre-skip. Decoder
    membuang frame sebelum titik awal (pre-skip dibaca dari OpusHead), dan panjang lagu OGG
    dikurangi pre-skip. Hasilnya sama persis dengan decoder acuan ffmpeg.
  - WebM: diputar, tetapi padding di ujungnya (≤ 20 ms) belum dipotong karena demuxer MKV
    symphonia tidak membaca DiscardPadding. yt-dlp menulis `.opus` (OGG) setiap kali ffmpeg ada,
    jadi ini hanya mengenai unduhan tanpa ffmpeg.

## 2026-12-10 · Unduhan `bestaudio`, ffmpeg wajib di CI, dan penyimpanan Actions

- **Format unduhan** (SPEC §7.2, sesudah decoder Opus): dengan ffmpeg, Onsa meminta `bestaudio`
  dan yt-dlp mengekstraknya (`-x`) ke berkas yang bisa diputar dan dibaca tagnya (`.opus`,
  `.m4a`, ...). Tanpa ffmpeg tidak ada ekstraksi; berkas mendarat apa adanya, dan WebM bisa
  diputar tetapi tagnya tidak terbaca (lofty tidak mengenal Matroska), sehingga akan tercatat
  gagal di library. Untuk kasus itu prioritas lama tetap dipakai (m4a/mp3/aac). Pemindai library
  mengenal `.opus`; `.webm` tidak. Pesan "Opus menyusul" dan batasan Opus di Bantuan dihapus.
- **ffmpeg di CI**: tes yang membuat fixture dengan ffmpeg (MP3, M4A, Opus, ReplayGain) tetap
  dilewati di laptop tanpa ffmpeg, tetapi gagal bila `ONSA_REQUIRE_FFMPEG` diset. CI memasang
  ffmpeg (apt di Ubuntu, Chocolatey di Windows), menyetel variabel itu, dan menjalankan ulang tes
  gapless dengan `--nocapture` supaya log menunjukkan tiap codec benar-benar diuji.
- **libopus arm64**: job Android di CI memeriksa `libopus.a` hasil build dengan `llvm-readelf`,
  dan gagal bila ada objek yang bukan AArch64.
- **Penyimpanan Actions** (permintaan pemilik proyek, kuota akun 0,5 GB penuh): artifact CI
  disimpan 1 hari (main sudah memakai 1 hari lewat a599322; permintaan awal 3 hari); PR hanya build dan tes tanpa mengunggah APK; artifact build rilis juga 1 hari
  karena berkas rilis disimpan di GitHub Release. Artifact lama dihapus lewat `gh api` (90 buah),
  disisakan hanya yang dari run sukses terakhir di cabang utama tiap repo; cache Actions lama dan
  cache cabang/PR dihapus (onsa 12, pyonkuro 6), disisakan satu terbaru per jenis di `main`.

## 2026-12-10 · Mode hemat daya mengikuti penghemat baterai sistem (M11)

- **Konteks**: SPEC §15 M11 meminta penyempurnaan mode hemat daya, termasuk mengikuti keadaan
  baterai. Pilihan pemilik proyek (2026-12-10): tiga pilihan, pemicu penghemat baterai OS,
  di Windows, Linux, dan Android.
- **Aturan pemilik proyek**: hemat daya hanya mengubah hal di luar suara. Karena itu resampler
  tidak lagi dipaksa Cepat (SPEC §3.4 diperbarui); kualitas resampler dan bit-perfect tetap
  pilihan pengguna. Yang tetap ikut: buffer Besar, frame analisis 20 fps, event posisi tiap
  500 ms, warna nada dan dekorasi bergerak berhenti.
- **Setelan**: `powerMode` = `off` / `on` / `system`, default `system`. Setelan lama
  `powerSave: true` dibaca sebagai `on`, `false` sebagai `system` (dulu memang default-nya).
- **Membaca penghemat**: Windows `GetSystemPowerStatus().SystemStatusFlag` (energy saver),
  Linux profil `power-saver` dari power-profiles-daemon lewat D-Bus (zbus 5, sudah ada di tree
  lewat plugin Tauri), Android `PowerManager.isPowerSaveMode`. Dibaca tiap 30 detik di thread
  sendiri (jalan pintas; notifikasi OS bisa menyusul bila jedanya terasa). Sistem yang tidak bisa
  menjawab (mis. Linux tanpa power-profiles-daemon) dianggap tidak dalam penghemat.
- **Antarmuka**: status nyata dikirim di snapshot pemutar (`savingPower`), jadi warna nada dan
  dekorasi mengikuti penghemat sistem, bukan hanya setelan.

## 2026-12-11 · Release build dari tag melewati rilis yang sudah berlampiran

- **Konteks**: rilis dibuat sebagai draf dari build manual, dicoba pemilik proyek, lalu
  diterbitkan. Menerbitkan membuat tag, dan tag memicu Release build lagi yang akan menimpa
  lampiran yang sudah dicoba dengan berkas ber-sha256 lain. Di v1.6.1 dan v1.7.0 run itu harus
  dihentikan tangan.
- **Keputusan**: job `check` membaca jumlah lampiran rilis untuk tag itu; kalau lebih dari nol,
  job build dilewati. Tag tetap jadi pemicu, jadi tag tanpa draf masih dibangun dan diterbitkan
  otomatis.
- **Alasan**: lebih kecil daripada membuang pemicu tag, dan tidak mengubah alur yang ada.
  Pengecekan yang gagal (selain "rilis tidak ada") menghentikan run, karena membangun karena salah
  baca adalah yang menimpa berkas.

## 2026-12-12 · M18 video: keputusan pemilik proyek dan hasil uji awal

- **Keputusan pemilik proyek (2026-12-12)**, dari daftar yang diajukan:
  1. **Penyimpanan (1C)**: hasil unduhan = lagu audio + **video pendamping tanpa audio** di
     sebelahnya; MV lokal yang sudah punya audio diputar dari berkasnya sendiri.
  2. **Pengunduh (2C)**: per unduhan "Audio" (bawaan) atau "Audio + video".
  3. **Format (3B)**: video VP9 maksimal 1080p, H.264 sebagai cadangan.
  4. **Grid (4B)**: mode "Daftar | Grid" di halaman lagu, di semua preset; Galeri membukanya
     sebagai Grid. Kotak 16:9.
  5. **Preview (5A)**: dari berkas lokal, mulai di 30% durasi, berulang 8 detik, sesudah kursor
     diam 600 ms; satu preview sekaligus; mati di hemat daya dan gerak dikurangi.
  6. **Pemutaran (6A)**: video menggantikan sampul di Sedang diputar dan Layar penuh; tanpa
     jendela terpisah. Webview hanya menggambar (`muted`); gambar mengikuti posisi mesin,
     selisih kecil dikejar lewat `playbackRate`, selisih > 150 ms lewat seek. Bit-perfect dan
     eksklusif tidak terpengaruh.
  7. **Android (7A, lalu 7C)**: video pendamping tidak ikut sinkron; thumbnail ikut.
  8. **Tema (8A)**: video mengisi tempat sampul di tiap susunan; grid memakai peran warna tema.
  9. **Preview di HP**: tekan lama pada kotak; tidak ada yang berputar sendiri saat menggulir.
  10. **Thumbnail 16:9 terpisah dari sampul**: sampul persegi tetap untuk tag dan halaman album.
      Thumbnail dari yt-dlp disimpan saat unduh; MV lokal tanpa thumbnail diambil satu frame di
      ±30% durasi lewat ffmpeg. Thumbnail ikut sinkron (§17.4).
  11. **"Unduh video" untuk lagu lama** yang punya URL sumber, satu atau banyak sekaligus, tanpa
      mengunduh ulang audionya. Lagu tanpa URL sumber dilewati beserta alasannya.
- **Uji awal (2026-12-12)**:
  - Mesin audio membaca audio dari `.webm` (VP9 + Opus, di path berhuruf Jepang dan spasi),
    `.mkv` (H.264 + AAC, VP9 + Opus), dan `.mp4` lewat `onsa-cli render-wav`: 10 detik penuh.
    Demuxer Matroska sudah ikut lewat fitur bawaan symphonia. Berkas video tanpa audio ditolak
    dengan alasan "no audio track", tidak membuat mesin macet.
  - **WebView2** (Edge 158, build uji Onsa sendiri): VP9 dalam WebM, VP9 tanpa audio, dan H.264
    dalam MP4 terputar `muted`, seek ke detik 6 mendarat, 0 frame hilang.
  - **WebKitGTK** (Ubuntu di CI, `.github/workflows/video-check.yml`): VP9 terputar dan bisa
    di-seek hanya dengan paket yang ditarik `libwebkit2gtk-4.1-0` sendiri
    (`gstreamer1.0-plugins-good` adalah dependensinya). H.264 baru jalan sesudah
    `gstreamer1.0-libav` dipasang. Jadi VP9 dipilih sebagai format utama, dan README menyebut
    libav hanya untuk cadangan H.264.
  - Mesin ini tidak punya distro Linux (WSL hanya berisi `docker-desktop`), jadi uji Linux
    berjalan di runner CI.
- **Rincian yang diputuskan sendiri (pilihan paling sederhana)**:
  - **Nama berkas pendamping**: `<nama lagu>.video.webm` (atau `.video.mp4`) dan
    `<nama lagu>.thumb.jpg`, di folder yang sama. Nama yang tetap membuat pasangannya jelas tanpa
    tabel tambahan, dan scanner tidak pernah membacanya sebagai lagu. Thumbnail di sebelah lagu
    ikut sinkron dengan cara yang sama seperti `.lrc` dan sampul folder.
  - **Thumbnail masuk tabel `covers`** (cache 128/512 yang sudah ada, rasio aslinya tetap) dan
    ditunjuk kolom baru `tracks.thumb_id`; sampul (`cover_id`) tidak disentuh. Grid memakai
    thumbnail, atau sampul bila tidak ada.
  - **Kolom `tracks.video`**: nama berkas video pendamping, atau nama berkas lagu itu sendiri
    untuk MV lokal. Diisi scanner saat lagu dibaca, dan diperbarui Onsa sendiri sesudah ia
    menulis video atau thumbnail. Jalan pintas: pendamping yang ditaruh tangan di sebelah lagu
    yang tidak berubah baru terbaca saat pemantau melihatnya atau lagu itu dibaca ulang.
  - **Video disajikan rute `video/<id lagu>`** di protokol `onsa` yang sudah ada, dengan dukungan
    `Range` (206), bukan dengan menyalakan protokol `asset` Tauri: yang bisa dibuka hanya video
    yang tercatat untuk sebuah lagu, tidak pernah path dari antarmuka.
  - **WebM/MKV dibaca tagnya lewat symphonia** karena lofty tidak mengenal Matroska; judul jatuh
    ke nama berkas bila tidak ada tag.
  - **URL sumber** untuk "Unduh video" dibaca dari tag komentar lagu (yt-dlp
    `--embed-metadata` menulis `webpage_url` ke sana). Lagu yang diunduh tanpa ffmpeg tidak
    punya tag itu dan dilewati dengan alasan "tidak ada URL sumber".
  - **"Unduh video" memakai antrean unduhan yang sudah ada** (disimpan di DB, paralel, bisa
    dibatalkan), dengan format `video` dan target berkas lagunya. Tidak ada antrean kedua.
  - **MV lokal yang videonya sekaligus sumber audio** ikut tersinkron utuh ke HP, karena berkas
    itulah lagunya; yang tidak ikut hanya video pendamping.

## 2026-12-12 · M18: rincian yang diputuskan sendiri saat membangun UI

- **Konteks**: pilihan "Daftar | Grid" perlu disimpan, dan di HP video hanya bisa datang dari
  satu jalan.
- **Keputusan**: (1) pilihan disimpan di `display.trackView`; kosong berarti susunan yang
  menentukan (Galeri → Grid, lainnya → Daftar). (2) Di HP, kotak minimal 140 px (dua kolom),
  di desktop 220 px. (3) Di HP, tekan lama hanya memutar preview; mengangkat jari sesudahnya
  tidak memutar lagu, ketuk biasa tetap memutar. (4) Bilah pemutar dan pemutar mini memakai
  thumbnail bila lagu tidak punya sampul. (5) MV di folder Musik HP tidak terbaca, karena
  Onsa membaca daftar audio MediaStore (A5); video di HP datang lewat sinkron.
- **Alasan**: paling sederhana dan konsisten dengan pilihan pemilik proyek (4B, 9, 10) dan
  izin media HP yang sudah ada (hanya audio).

## 2026-12-12 · M18 7C: sakelar "Sinkron video ke HP"

- **Konteks**: pemilik proyek meminta 7C sekarang: video pendamping boleh ikut ke HP lewat
  sakelar di pengaturan sinkron, bawaannya mati.
- **Keputusan**:
  1. Sakelar ada di sisi **HP** (halaman Sinkron), disimpan di pengaturan HP `sync.videos`.
     Ruang simpan yang terpakai milik HP, jadi HP yang memutuskan.
  2. Laptop selalu mencantumkan video pendamping di daftar terpisah (`Manifest.videos`,
     `serde(default)` supaya HP dan laptop versi lama tetap saling mengerti). HP mengambilnya
     hanya kalau sakelar nyala, lewat jalur unduhan yang sama dengan lagu (berkas `.part`,
     dilanjutkan dari byte terakhir pada sinkron berikutnya). MV yang berkasnya sendiri video
     tetap ikut sebagai lagu seperti sebelumnya.
  3. Perkiraan ukuran ditanyakan ke laptop saat sakelar dinyalakan (jumlah dan ukuran video yang
     belum ada di HP), lalu ditampilkan sebelum pemilik menekan "Nyalakan". Kalau laptop tidak
     terjangkau, sakelar tetap boleh dinyalakan dan ukurannya tampil di progres sinkron.
  4. Saat sakelar dimatikan dan ada video dari laptop di HP, HP bertanya: "Simpan di HP" atau
     "Hapus video". Selama sakelar mati, video yang tersimpan tidak diambil ulang dan tidak
     dihapus oleh sinkron. Saat sakelar nyala, video yang sudah dihapus di laptop ikut terhapus
     di HP, sama seperti lagu.
- **Alasan**: memakai ulang jalur sinkron yang sudah teruji (lanjut-unduhan, pencatatan
  `sync_files`), tanpa protokol baru; pilihan hapus yang eksplisit menghindari hilangnya data
  tanpa sengaja.

## 2026-12-12 · Sisa kecil sesudah v1.8.0, dan M19 "Selera & mood" (keputusan pemilik proyek)

- **Konteks**: pemilik proyek meminta tiga sisa kecil (skip, pairing QR, MV dari folder HP) dan
  milestone baru tentang selera dan mood, semuanya offline. Pilihan diajukan, pemilik proyek
  memilih.
- **Keputusan, Bagian 1**:
  - **1a Skip (A)**: lagu dihitung dilewati bila pendengar **pindah sendiri** ke lagu lain
    (Berikutnya, atau memilih lagu lain) sebelum lagu itu terhitung diputar, berapa pun lamanya
    sudah didengar. Stop, Sebelumnya, antrean habis, timer tidur, dan menutup aplikasi tidak
    dihitung. Jumlah skip ikut sinkron sebagai selisih, seperti jumlah putar.
  - **1b-1 Pemindai QR (C)**: CameraX + ZXing di plugin Kotlin, tanpa pustaka Google; izin kamera
    diminta saat memindai. Dependensi baru disetujui: crate `qrcode` (laptop), ZXing, CameraX;
    harus lolos `deny.toml`.
  - **1b-2 Isi QR (B)**: alamat laptop, kode pairing, dan rahasia acak sekali pakai. Kunci pasangan
    diturunkan dari rahasia itu di kedua sisi dan tidak lewat Wi-Fi. Jalur kode manual tetap.
  - **1c-1 MV dari HP (C+)**: video di `Music/` dan `Download/` dibaca lewat MediaStore video, dengan
    aturan A5 (hanya dibaca, tampil sekali bila sama dengan kiriman laptop). Pendengar bisa
    menambah folder lain sendiri, mirip daftar kecualikan folder di A5.
  - **1c-2 Thumbnail (A)**: satu frame di 30% durasi dengan pengambil frame bawaan Android.
- **Keputusan, M19**: sinyal lengkap termasuk ciri suara (1C); mood dari gabungan analisis suara
  dan label pendengar, tanpa model AI (2C); analisis beberapa potongan per lagu di latar, berhenti
  saat hemat daya (3B); halaman Untukmu dan "Lanjutkan dari lagu ini" (4B); setiap saran diberi
  alasan singkat (5A); analisis di laptop lalu disinkron, penilaian di tiap perangkat, riwayat putar
  dan skip dikirim dua arah sebagai selisih, lagu khusus HP dianalisis saat mengisi daya (6C);
  koreksi "jangan sarankan" (lagu/artis) dan "bukan mood ini", bisa dibatalkan, ikut sinkron (7B);
  halaman Untukmu tampil sejak awal (8B). Tambahan: sebelum diberi label, kelompok mood memakai
  nama netral dari petanya ("Tenang · gelap", "Bersemangat · terang"); sesudah diberi label, nama
  itu diganti.
- **Urutan**: Bagian 1 (1a → 1b → 1c), draf v1.9.0, berhenti; M19 sesudah pemilik proyek bilang
  lanjut.

## 2026-12-12 · Pairing QR: cara kerjanya (1b)

- **Konteks**: pemilik proyek memilih QR berisi alamat, kode, dan rahasia sekali pakai, dengan
  kunci yang tidak lewat Wi-Fi (1b-2 B). Rinciannya diputuskan di sini.
- **Keputusan**:
  1. QR berisi teks `onsa://pair?v=1&a=<alamat:port>&c=<kode>&s=<rahasia 32 byte, hex>`. HP
     menolak QR lain, alamat yang bukan IP:port, dan rahasia yang panjangnya salah.
  2. HP mengirim kode, namanya, dan bukti bahwa ia membaca rahasia (HMAC rahasia, bukan rahasianya).
     Laptop menolak bukti yang salah seperti kode yang salah (dihitung ke batas 5 percobaan), jadi
     QR palsu tidak membuat perangkat terdaftar.
  3. Laptop menjawab dengan id perangkat dan buktinya sendiri, tanpa kunci. Kedua sisi membuat
     kunci = HMAC(rahasia, id perangkat). HP memeriksa bukti laptop sebelum menyimpan apa pun.
  4. Kode yang diketik tetap memakai jalur lama (kunci dikirim sekali).
  5. QR digambar oleh jendela dari baris modul yang dikirim backend (crate `qrcode` tanpa fitur
     gambar), selalu gelap di atas terang dengan zona tenang, di tema apa pun.
  6. Pemindai adalah aktivitas Kotlin sendiri (CameraX + ZXing core). Izin kamera diminta saat
     tombol "Pindai kode QR" ditekan; HP tanpa kamera tetap bisa dipasang (`required="false"`).
     Kamera ditolak atau QR bukan milik Onsa memberi pesan yang menyebut jalan lain (ketik kode).
- **Alasan**: rahasia tidak pernah lewat jaringan, kunci tidak pernah lewat jaringan, dan laptop
  yang berpura-pura tidak bisa menipu HP karena tidak tahu rahasianya.

## 2026-12-12 · Video musik dari HP: cara kerjanya (1c)

- **Konteks**: pemilik proyek memilih video di `Music/` dan `Download/` plus folder tambahan pilihan
  sendiri (1c-1 C), dengan thumbnail dari frame 30% (1c-2 A). Android tidak punya pemilih folder
  di Onsa, jadi caranya menambah folder diputuskan di sini.
- **Keputusan**:
  1. Izin video (`READ_MEDIA_VIDEO`) diminta bersama izin lagu. Bila izin lagu sudah ada dari
     versi lama, Pengaturan → Library menampilkan tombol "Izinkan membaca video di HP".
  2. Video dibaca dari MediaStore video, hanya yang folder relatifnya diawali `Music/`,
     `Download/`, atau folder tambahan. Video lain (kamera, WhatsApp, film) tidak masuk.
  3. **Menambah folder**: "Tambah folder video…" menampilkan folder lain yang menurut MediaStore
     berisi video (mis. `Movies/Clips/`); pendengar mengetuk Tambah, dan bisa Lepas lagi. Daftar
     disimpan di pengaturan `phone.video_folders` dan library dipindai ulang.
  4. Video HP diperlakukan seperti lagu di folder HP (A5): hanya dibaca, dan disembunyikan bila
     sama dengan kiriman laptop (aturan "salinan kiriman laptop" yang sudah ada).
  5. Thumbnail: frame pada 30% durasi dengan `MediaMetadataRetriever`, diperkecil ke lebar paling
     besar 1280, disimpan di cache sampul (`covers/frames/<sha256 jalur>.jpg`), karena folder HP
     tidak boleh ditulisi. Pemindai memakai berkas itu bila tidak ada `.thumb.jpg` di samping lagu.
- **Alasan**: memilih dari folder yang memang berisi video lebih aman dan lebih mudah daripada
  mengetik jalur; tidak ada berkas yang ditulis ke penyimpanan bersama HP.

## 2026-12-13 · M19: mengukur ciri suara (cara kerjanya)

- **Konteks**: pemilik proyek memilih ciri suara tanpa model AI, beberapa potongan per lagu di
  latar yang berhenti saat hemat daya (3B), dan analisis di laptop yang ikut sinkron, sementara lagu
  milik HP diukur saat mengisi daya (6C). Rinciannya diputuskan di sini.
- **Keputusan**:
  1. Tiga potongan 30 detik di 25%, 50%, dan 75% lagu; lagu yang lebih pendek dari 90 detik
     (atau yang panjangnya tidak diketahui) diukur dari awal sampai 90 detik. Mono, frame ±46 ms.
  2. Ukuran: **tempo** (autokorelasi kekuatan onset, 60–200 BPM, condong ke sekitar 120 seperti
     telinga; kosong bila tidak ada ketukan yang jelas), **kekerasan** (rata-rata dBFS bagian yang
     berbunyi), **terang-gelap** (spectral centroid, Hz), **dinamika** (jarak persentil 95 dan 10
     level blok 0,4 detik, dB). Lagu yang sunyi atau tak terbaca dicatat sebagai tak terbaca dan
     tidak dicoba lagi sampai versi ukuran naik (`FEATURES_VERSION`).
  3. Satu thread, satu lagu sekali jalan, bekerja ±25% waktu (20 ms kerja, 60 ms istirahat), jadi
     pemutaran tidak terganggu tanpa perlu mengatur prioritas thread per OS. Berhenti saat hemat
     daya aktif (pilihan pendengar atau sistem), diperiksa tiap 5 detik; lagu yang terhenti di
     tengah diukur ulang nanti.
  4. Di HP: hanya lagu milik HP (bukan kiriman laptop), hanya saat mengisi daya dan tidak hemat
     daya. Kiriman laptop membawa ukurannya di daftar sinkron (`SyncTrack.features`, kosong pada
     laptop versi lama).
  5. Skip kini juga dicatat dengan waktunya (tabel `skips`), seperti putar di `plays`. Kolom
     `origin` di keduanya disiapkan untuk riwayat dari perangkat lain (bagian berikutnya).
- **Alasan**: ukuran sinyal biasa cukup untuk peta tenang–bersemangat dan gelap–terang, bisa diuji
  dengan sinyal buatan, dan tidak butuh dependensi baru (memakai realfft dan symphonia yang sudah
  ada).

## 2026-12-13 · M19: halaman Untukmu dan "Lanjutkan dari lagu ini" (cara kerjanya)

- **Konteks**: pemilik proyek memilih halaman Untukmu dan "Lanjutkan dari lagu ini" (4B), alasan
  singkat di setiap saran (5A), mood dari analisis suara ditambah label pendengar tanpa model AI
  (2C), koreksi yang bisa dibatalkan (7B), dan halaman yang tampil sejak awal (8B). Rinciannya
  diputuskan di sini; semuanya dihitung di `onsa_core::taste`.
- **Keputusan**:
  1. **Peta mood**: tiap ukuran diubah jadi peringkat di library (0 terendah, 1 tertinggi), supaya
     library mana pun tersebar rata. Tenang–bersemangat = 0,6 × kekerasan + 0,4 × tempo;
     gelap–terang = terang-gelap. Dibelah di tengah jadi **empat mood**: "Tenang · gelap",
     "Tenang · terang", "Bersemangat · gelap", "Bersemangat · terang". Mood baru digambar bila ada
     paling sedikit 4 lagu terukur; rak mood tampil bila berisi paling sedikit 2 lagu.
  2. **Label**: "Beri nama" di judul rak mood mengganti nama netral itu; nama kosong
     mengembalikannya. Lagu yang masuk mood itu otomatis ikut label yang sama.
  3. **Belajar dari koreksi**: "Bukan mood ini" mengeluarkan lagu itu dari raknya dan menurunkan
     lagu yang suaranya mirip dengannya di rak yang sama.
  4. **Rak Untukmu**, masing-masing paling banyak 12 lagu:
     - "Jam segini biasanya": lagu yang paling sedikit dua kali diputar dalam ±1 jam dari jam
       sekarang (hari kerja dan akhir pekan dibedakan), kecuali yang diputar 3 jam terakhir.
     - "Favorit yang lama tak didengar": diputar ≥3 kali atau berbintang ≥4, terakhir diputar lebih
       dari 30 hari lalu.
     - "Baru dan belum diputar": belum pernah diputar atau dilewati, masuk 60 hari terakhir (atau,
       di library yang semuanya baru, 60 hari dari lagu terbaru). Rak inilah yang membuat halaman
       berisi sejak hari pertama.
     - Satu rak per mood, diurutkan dari yang paling disukai dan paling khas untuk mood itu.
     Kesukaan = log(1 + putar) + bintang − hukuman skip (bagian skip dari putar+skip).
  5. **"Lanjutkan dari lagu ini"** ada di menu lagu (daftar lagu dan kartu Untukmu). Lagu itu
     diputar, lalu 20 lagu saran menyusul sebagai antrean baru, dan halaman "Lanjutkan dari …"
     menampilkan alasannya. Bobotnya: sering diputar sesudahnya (dari riwayat), artis sama, album
     sama, genre sama, suara mirip, ditambah sedikit kesukaan. Alasan yang tampil adalah bobot
     terbesar.
  6. **Koreksi** ("Jangan sarankan lagu ini", "Jangan sarankan <artis>", "Bukan mood ini") ada di
     menu ⋯ tiap kartu. Daftar **Yang disembunyikan** ada di bagian bawah halaman Untukmu, dengan
     tombol Batalkan. Koreksi yang dibatalkan tetap disimpan (nonaktif, dengan waktunya) supaya
     sinkron bisa memilih perubahan yang terakhir (tabel `taste_marks`, migrasi 13).
  7. Jam dihitung dengan zona waktu antarmuka (`getTimezoneOffset`), jadi tidak perlu dependensi
     zona waktu di Rust.
- **Alasan**: aturan sederhana yang bisa dijelaskan dalam satu baris alasan, dan diuji dengan data
  buatan; peringkat per library membuat peta tetap berguna untuk library kecil maupun besar.

## 2026-12-13 · M19: riwayat dan koreksi ikut sinkron (cara kerjanya)

- **Konteks**: pemilik proyek memilih penilaian saran di tiap perangkat, dengan riwayat putar dan
  skip dikirim dua arah sebagai selisih (6C), dan koreksi yang ikut sinkron dengan aturan yang
  terakhir diubah menang (7B).
- **Keputusan**:
  1. Laptop menaruh di daftar sinkronnya putar dan skip yang didengar **di laptop sendiri** dalam
     400 hari terakhir, dan semua koreksi. HP menaruh di kiriman statistiknya putar dan skip yang
     didengar **di HP** sejak kiriman sebelumnya (diingat per nomor baris, ikut mekanisme kiriman
     yang diulang bila hilang), dan semua koreksinya.
  2. Riwayat dari perangkat lain disimpan dengan asalnya (`origin`: `laptop` atau id HP) dan hanya
     sekali (indeks unik lagu + waktu + asal). Riwayat itu **tidak** menambah hitungan putar/skip,
     karena hitungan sudah datang sebagai selisih tersendiri (A4b). Riwayat dari perangkat lain
     tidak dikirim lagi, jadi tidak memantul.
  3. Koreksi digabung per jenis dan subjek: yang `changed_at`-nya lebih baru menang, termasuk
     pembatalan. Lagu disebut dengan id laptop di jalan dan diterjemahkan di HP; koreksi untuk lagu
     yang hanya ada di HP tetap di HP. Artis dan nama mood dikirim apa adanya.
  4. Semua kolom baru di daftar dan kiriman bernilai bawaan kosong, jadi laptop dan HP versi lama
     tetap bisa sinkron dengan versi ini (yang lama mengabaikannya).
- **Alasan**: memakai jalur statistik yang sudah teruji; penilaian tetap lokal di tiap perangkat.

## 2026-12-14 · v1.11.0: unduhan, artis kolaborasi, dan repeat (cara kerjanya)

- **Konteks**: keputusan pemilik proyek atas laporan pra-rilis v1.10.1 (tahap 1).
- **Keputusan**:
  1. **Artis kolaborasi** (pilihan 1): kredit `A, B`, `A、B`, `A & B`, `A × B`, `A feat. B`, dan
     `A (feat. B)` dihitung di bawah tiap artisnya di halaman Artis; tag tetap satu teks. Pemecahan
     dihitung saat halaman dibaca, dari daftar kredit yang berbeda (satu baris per kredit, bukan
     per lagu), **bukan** dari tabel lagu–artis yang disimpan. Hasilnya sama di layar, tetapi tidak
     ada tabel yang harus selalu diperbarui setiap kali scan, override, atau daftar pengecualian
     berubah, dan tidak perlu migrasi. ` x ` dan `/` tidak dipakai sebagai pemisah (`Malcolm X`,
     `AC/DC`). Nama yang tetap utuh disimpan di setting `joinedArtists` dan bisa diubah di
     Pengaturan > Library; bawaannya delapan nama (`Tyler, the Creator`, `Earth, Wind & Fire`, ...).
  2. **Folder unduhan** (pilihan 2): yt-dlp menamai folder dengan `%(artists.0,artist,uploader)s`;
     sesudah itu Onsa mengambil artis utama dengan aturan yang sama (dan pengecualian yang sama),
     lalu memakai ejaan folder yang sudah ada bila hanya beda huruf besar atau tanda baca.
  3. **Rapikan folder artis**: pekerjaan baru di Rapikan, hanya untuk folder **tepat di bawah folder
     unduhan** (`<unduhan>/<artis>/<lagu>`), supaya folder album di tempat lain yang namanya
     berkoma tidak ikut diubah. Memakai rencana pindah, Riwayat, dan Batalkan yang sudah ada;
     folder yang menjadi kosong dibuang ke Recycle Bin/Trash.
  4. **Pendamping ikut pindah**: setiap pindah atau ganti nama (dan pembatalannya) kini membawa
     `.lrc`, `.video.webm/.mp4`, dan `.thumb.jpg` lagu itu. Sebelumnya pendamping tertinggal.
  5. **Subtitle → `.lrc`** (pilihan 1): hanya subtitle buatan pengunggah, bahasa ja/ko/zh/en/id
     (supaya video dengan 25 terjemahan tidak butuh 25 permintaan). Bahasa lagu ditebak dari aksara
     judul (kana → ja, hangul → ko, Han → zh lalu ja, huruf Latin → satu-satunya subtitle atau en),
     karena kolom bahasa YouTube sering salah ("en" untuk lagu Jepang). Hanya baris pertama tiap
     potongan. `.lrc` yang sudah ada tidak ditimpa.
  6. **Repeat satu lagu**: lagu tidak di-crossfade ke dirinya sendiri; disambung gapless. Video
     musik diputar lagi bila berhenti di ujung saat lagunya masih berputar.
- **Alasan**: pilihan pemilik proyek; cara paling kecil yang memberi hasil yang diminta.

## 2026-12-14 · M20: kualitas video dan Mix YouTube

- **Konteks**: pengukuran 2026-12-14 (PROGRESS): 1080p VP9 ±30 MB, 1440p ±200 MB, 4K ±450 MB per
  lagu 3:46; AV1 jalan di WebView2 tetapi di WebKitGTK butuh `gstreamer1.0-plugins-bad`.
- **Keputusan pemilik proyek** (semua rekomendasi):
  1. Kualitas tinggi tetap **VP9**; AV1 masuk Nanti.
  2. Bila resolusi yang diminta tidak ada, diambil yang tertinggi di bawahnya, dengan catatan di
     baris antrean ("dapat 1080p").
  3. Ukuran sebelum mengunduh: **pasti** untuk satu URL, **perkiraan** dari durasi untuk playlist.
  4. Pilihan kualitas ada di dialog unduh **dan** di "Unduh video"; pilihan terakhir diingat.
  5. Video di atas 1080p **tidak dikirim** ke HP saat sinkron.
  6. Lagu sumber Mix: bawaannya 5 lagu teratas (putaran 90 hari terakhir dan bintang ≥ 4) yang
     punya URL sumber, ditambah "Cari Mix dari lagu ini" di menu lagu.
  7. YouTube hanya ditanya saat tombol "Cari usulan" ditekan; tidak ada pencarian berkala.
  8. Tampil sebagai tab **Usulan** di halaman Unduhan, dikelompokkan per lagu sumber, dengan kotak
     centang, "Unduh yang dipilih" (format dan kualitas biasa), dan "Abaikan" (selamanya).
  9. Duplikat dicegah lewat id video di nama berkas (`[id]`), antrean dan riwayat unduhan, dan
     daftar "Abaikan". URL sumber dari tag di database masuk Nanti.
  10. Dibuang: lagu sumber itu sendiri, siaran langsung, dan video di bawah 1 menit atau di atas
      10 menit. Paling banyak 25 entri per Mix.
  11. "Bukan bot": berhenti untuk semua sumber, kode pesan baru `notABot` (juga untuk unduhan),
      Mix dijeda 1 jam; jeda 2 detik antarsumber; tidak pernah memakai cookie atau login.
  12. Sakelar di halaman Unduhan, bawaannya mati; saat mati tab Usulan tersembunyi dan tidak ada
      permintaan ke YouTube. Hanya di laptop.
- **Alasan**: pilihan pemilik proyek; VP9 diputar di kedua OS tanpa paket tambahan, dan Mix hanya
  menyentuh internet atas permintaan.

## 2026-12-14 · Isi unduhan

- **Konteks**: sebelum v1.12.0 terbit, pemilik proyek meminta isi unduhan bisa diatur. Sampai
  sekarang metadata, deskripsi, sampul tertanam, thumbnail, dan lirik subtitle selalu ikut, dan MP3
  memakai bawaan yt-dlp (VBR 5, ±130 kbps).
- **Keputusan pemilik proyek**:
  1. Metadata selalu ikut. Alamat sumber dipakai "Unduh video", Mix, dan pencegahan duplikat.
  2. Deskripsi panjang bisa dimatikan. Diuji 2026-12-14: `--parse-metadata ":(?P<meta_description>)"`
     dan `":(?P<meta_synopsis>)"` mengosongkan `synopsis` dan deskripsi di `comment`, sementara
     alamat sumber tetap ada di `comment` dan `purl`.
  3. Thumbnail di samping lagu, 4. sampul tertanam, dan 5. lirik dari subtitle masing-masing
     punya sakelar.
  6. Tidak ada pilihan kualitas audio. MP3 dipatok ke V0 (`--audio-quality 0`).
  7. Pengaturan dibaca saat unduhan mulai berjalan, termasuk antrean yang dilanjutkan.
  8. Sakelar yang sama berlaku untuk tab Unduh, Usulan, dan "Unduh video" (di sana hanya
     thumbnail). Semua sakelar diingat, dan bawaannya nyala.
- **Alasan**: pilihan pemilik proyek. Metadata tidak diberi sakelar supaya fitur yang bergantung
  pada alamat sumber tidak diam-diam berhenti.

## 2026-12-16 · v1.14.0: membetulkan path campuran yang sudah tersimpan

**Konteks:** `24b9013` mencegah path campuran yang baru, tapi library Windows yang sudah pernah
menjalankan Rapikan berpola folder masih menyimpan path seperti `D:\Musik\Rian/Lagu.flac`.
Belum di-Rescan: path itu masih bisa dibuka, tapi tidak cocok dengan path dari scan berikutnya.
Sudah di-Rescan: ada dua catatan untuk satu berkas (yang lama hilang, yang baru normal), dan
riwayat ada di yang lama. Kedua keadaan dibuktikan dengan tes yang gagal dulu.

**Keputusan:**
- Saat library dibuka, **hanya di Windows** (di Linux `\` bisa jadi bagian nama berkas): setiap
  path ber-`/` ditulis ulang dengan `\`. Kalau tidak ada catatan lain dengan path itu, hanya
  path-nya yang dibetulkan.
- Kalau ada catatan lain dengan path yang persis sama setelah pemisahnya diseragamkan, keduanya
  digabung. Tidak ada pencocokan lewat judul atau durasi. Catatan ber-path campuran (yang lama,
  pemilik riwayat) yang dipertahankan, jadi id-nya tetap.
- **Aturan bila nilainya berbeda:**
  - Data berkas (tag hasil scan, durasi, status): dari catatan yang berkasnya ditemukan; kalau
    keduanya ditemukan, dari yang lebih baru.
  - Jumlah putar dan lewati: dijumlahkan; baris riwayat putar dan lewati semuanya dipindahkan;
    terakhir diputar: yang paling akhir.
  - Rating: yang diberikan paling akhir (`rating_at`). Rating tanpa waktu dianggap lebih lama.
  - Editan tag per kolom: dari catatan baru, karena catatan baru baru ada sesudah yang lama hilang,
    jadi editannya pasti lebih akhir. Kolom yang hanya diedit di catatan lama tetap ada.
  - Lirik: yang diambil paling akhir (`fetched_at`). Ukuran suara: versi pengukuran lebih baru.
  - Tanda selera per lagu: yang diubah paling akhir (`changed_at`).
  - Playlist: semua tempatnya ikut. Playlist yang memuat kedua catatan memuat lagunya sekali.
  - Langkah Rapikan dan edit tag yang bisa dibatalkan ikut pindah. Tanggal ditambahkan: yang lebih
    awal. ID sumber: yang ada.
- Sebelum mengubah apa pun dibuat `library-before-paths.backup.db`, kecuali pembukaan yang sama
  sudah membuat cadangan migrasi (`library-v14.backup.db` saat naik ke v1.14.0).
- Semuanya dalam satu transaksi. Setelah selesai tidak ada path ber-`/`, jadi pembukaan berikutnya
  tidak melakukan apa-apa (diuji dengan membuka dua kali).
- **HP:** HP yang sudah menyinkronkan catatan baru menyimpan id yang sekarang hilang. Pada sinkron
  berikutnya HP mengenali berkas yang sama di tempat yang sama dan memakai id yang dipertahankan,
  tanpa mengunduh ulang (`sync.rs`, "adopt"). Belum diuji di HP sungguhan.

## 2026-12-15 · v1.14.0: cegah unduhan ganda

**Konteks:** rencana di SPEC ("Rencana v1.14.0"), disetujui pemilik proyek: kolom ID sumber di
`tracks`, isi-ulang di latar yang bisa dilanjutkan, dan label sebelum mengunduh.

**Keputusan:**
- **Migrasi v15:** `ALTER TABLE tracks ADD COLUMN source_id TEXT` dan indeks parsial. Tabel tidak
  dibangun ulang. Cadangan `library-v14.backup.db` dibuat sebelum migrasi oleh jalur cadangan yang
  sudah ada sejak v1.13.1.
- **Diisi saat berkas dibaca:** scanner mengambil `[id]` dari nama berkas (pola nama unduhan Onsa)
  dan tidak pernah mengosongkan ID yang sudah ada (`COALESCE`), jadi Rapikan dan pola nama yang
  membuang `[id]` tidak menghapusnya.
- **Isi-ulang lagu lama** di thread `onsa-origins`: 50 lagu per putaran, dari nama berkas lalu dari
  URL di tag (comment/PURL). Batas id terakhir yang sudah dilihat disimpan di `settings`
  (`source_ids.checked`) dalam transaksi yang sama dengan ID yang ditemukan. Putaran yang terputus
  diulang, yang sebelumnya tidak. Lagu yang ditambah kemudian ikut terlihat karena id-nya lebih
  besar. Tag dibaca tanpa memegang kunci library.
- **Pencocokan hanya dari database:** tidak ada berkas atau folder yang dibaca saat playlist
  dilihat. "Sudah punya" berarti ID sama dan status `ok`. ID sama dengan status `missing` berarti
  "pernah punya", dihitung baru dan dicentang.
- **"Mungkin sudah punya":** semua kata judul lagu di library (tanpa kata hiasan seperti official,
  MV, lyrics, audio) ada di judul video, durasi selisih paling banyak 2 detik, dan penanda versi
  sama (live, cover, remix, acoustic, instrumental, karaoke, nightcore, sped up, 歌ってみた, dan
  sejenisnya). Tidak dicentang; pengguna memilih. Bisa dimatikan ("Tandai judul yang mirip" di
  halaman Unduhan, `DownloadPrefs.alikeTitles`, nyala bawaan).
- **Lagu hilang yang diunduh lagi memakai baris lamanya:** saat berkas ber-`[id]` belum punya baris,
  baris dengan ID yang sama yang berstatus `missing` atau berkasnya sudah tidak ada dipakai ulang
  (path dan folder diperbarui). Dua salinan dari video yang sama yang sama-sama ada tetap dua lagu.
- **Mix** membaca ID dari kolom ini dan dari nama berkas.

**Temuan sampingan, diperbaiki:** Rapikan dengan pola berisi `/` menulis path campuran
(`folder\Artis/Judul.wav`) di Windows. Rescan sesudahnya tidak mengenali path itu, sehingga lagu
yang dipindah mendapat baris baru dan riwayatnya tertinggal di baris lama. Path tujuan kini
dibangun per bagian folder. Cadangan library pemilik (v1.13.1) tidak berisi path campuran dan
belum pernah menjalankan Rapikan, jadi tidak ada data yang perlu dibetulkan.

## 2026-12-15 · Video layar penuh dan progres unduhan (v1.13.0)

- **Konteks**: pemilik proyek meminta video layar penuh ala YouTube dan progres unduhan yang
  terlihat, dengan pilihan paling umum kecuali ada keputusan yang benar-benar perlu ditanyakan.
- **Keputusan** (pilihan paling umum, tidak ada yang perlu ditanyakan):
  1. Masuk lewat tombol di sudut video, klik dua kali, atau F; keluar lewat Esc, F, atau tombol.
     F diabaikan saat mengetik di kolom isian. Kontrol hilang 3 detik setelah mouse diam.
  2. Di layar penuh hanya ada putar/jeda, posisi, volume, lirik (baris yang sedang dinyanyikan,
     hanya lirik bersinkron), dan keluar. Sebelumnya/berikutnya tetap di tombol pintas yang ada.
  3. Video tetap bisu dan mengikuti jam mesin Onsa, jadi bit-perfect dan eksklusif tidak berubah.
  4. Jendela ikut layar penuh (`window_set_fullscreen`). Bila webview menolak layar penuh elemen,
     dan selalu di HP, video ditaruh di lapisan teratas halaman (popover) supaya tidak ada yang
     menutupinya. Di HP: landscape dan bilah sistem disembunyikan sampai diusap.
  5. Progres per baris: tahap (Audio, Video, Proses), persen, ukuran sudah/total, kecepatan, dan
     sisa waktu. Tahap Audio/Video hanya untuk Audio + video; "Proses" muncul sesudah setiap
     berkas selesai diambil (konversi, penggabungan, tag).
  6. Ringkasan di atas antrean (berjalan, menunggu, rata-rata persen, kecepatan total), persen di
     menu samping (titik saat menu menyempit), dan bilah di tombol taskbar Windows.
- **Ditemukan saat menguji**: progres unduhan tidak pernah tampil sejak awal. yt-dlp tidak
  mencetak awalan `download:` dari templat progres, dan `--print` membuatnya diam kecuali diberi
  `--progress`. Keduanya diperbaiki.

## 2026-12-15 · v1.13.1: lagu hilang

Laporan pengguna: lagu yang berkasnya sudah dihapus tetap "hilang", Scan ulang tidak
menghilangkannya, dan yang berhasil hanya "Berhenti memakai" lalu menambah foldernya lagi. Banyak
lagu hilang punya kembaran normal dengan judul dan durasi sama tapi artis beda.

- **"Hilang" yang bertahan setelah scan memang disengaja** (2026-09-11), tapi `purge_missing`
  tidak pernah dipasang di aplikasi. Jadi satu-satunya jalan pengguna adalah "Berhenti memakai",
  yang menghapus jauh lebih banyak.
- **Kembaran berasal dari salinan penulisan tag.** Penulisan tag memakai salinan
  `.onsa-<stamp>-<nama>` di folder yang sama. Scanner hanya melewati *folder* tersembunyi, jadi
  salinan itu masuk library bila scan atau pemantau melihatnya sebelum ditukar, lalu tertinggal
  hilang dengan tag sebelum diedit. Keputusannya: `is_supported` menolak nama berawalan `.onsa-`.
  Tidak memperbarui catatan lama, karena baris salinan memang bukan lagu; lagu aslinya tetap di
  barisnya sendiri. Tes `the_copy_a_tag_write_works_on_is_never_a_song` gagal dulu (scan
  mengambilnya, id 2), lalu lolos.
- **Dugaan `claim_moved` terbukti.** Salinan yang sudah masuk lalu di-rename menimpa lagu
  membuat `claim_moved` memindahkan baris salinan ke path lagu yang sudah punya baris: `UNIQUE
  constraint failed: tracks.path`, dan seluruh batch pemantau gagal. Sekarang path yang sudah
  punya baris tidak pernah "diklaim". Tes `a_copy_renamed_over_a_known_song_is_not_a_move`.
- **Temuan tambahan, lebih berat:** `file_renamed` selalu menghapus baris di path tujuan sebelum
  memindahkan. Rename salinan yang tidak dikenal ke atas lagu (langkah terakhir penulisan tag,
  bila pemantau melaporkannya sebagai rename utuh) menghapus baris lagu itu beserta jumlah putar
  dan playlist-nya. Di Windows pemantau melaporkannya sebagai hapus + ubah di path yang sama
  (diuji dengan pemantau sungguhan: riwayat selamat); di Linux inotify biasanya melaporkan rename
  utuh, tapi itu belum diuji dengan pemantau sungguhan di Linux.
  Keputusannya: rename dari path yang tidak dikenal library diperlakukan sebagai perubahan lagu
  tujuan. Rename dari lagu yang dikenal tetap seperti dulu (berkas yang dipindah membawa
  identitasnya, yang tertimpa keluar).
- **Pembersihan atas permintaan, dengan daftar.** `missing_tracks` memberi path lengkap dan
  tanda `held`. Lagu ditahan (tidak ditawarkan dan tidak dihapus walau diminta per id) bila folder
  library-nya tidak ada (drive dicabut), folder terdekat di atasnya yang ada tidak bisa dibaca,
  atau berkasnya sudah kembali. Folder album yang benar-benar dihapus (folder library masih ada
  dan terbaca) boleh dibersihkan. Yang tidak bisa dipastikan dihitung ditahan.
  `forget_missing` menanyakan disk lagi saat menghapus, tidak percaya daftar di layar. Berkas
  tidak pernah disentuh.
- **Tanda selera ikut pergi lewat trigger, bukan per jalur.** Ada tujuh tempat yang menghapus
  baris `tracks` (berhenti memakai folder, mengecualikan subfolder, bersihkan, sinkron, rename
  menimpa, dan lain-lain). Trigger `AFTER DELETE ON tracks` menangkap semuanya, termasuk jalur
  yang dibuat nanti. Migrasi v14 juga menghapus tanda lama yang lagunya sudah tidak ada.
- **Cadangan sebelum migrasi:** library yang akan dimigrasi disalin dulu lewat `VACUUM INTO` ke
  `library-v<versi>.backup.db` di sebelahnya. Cadangan yang gagal menghentikan pembukaan: tidak
  ada migrasi tanpa salinan. Library baru tidak disalin.
- **Sinkron HP: id yang dipakai ulang terbukti salah sasaran.** Angka putar dari HP sudah dijaga
  oleh path, tapi riwayat putar per kejadian dan tanda selera hanya dicek id-nya. HP baru tahu id
  baru pada sinkron berikutnya, jadi yang didengar di HP bisa tercatat di lagu lain. Tes
  `a_phone_with_old_ids_adds_to_the_song_at_its_path` gagal dulu (putarnya tercatat di B), lalu
  lolos. Keputusannya: laptop mencari setiap lagu lewat path yang dikirim HP dan memakai id di
  path itu sekarang; HP kini mengirim path untuk semua lagu dari laptop, termasuk yang belum
  pernah diputar (supaya tanda selera untuk lagu itu tetap sampai). HP versi lama yang belum
  diperbarui: tanda selera untuk lagu yang belum pernah diputar di HP tidak terbawa sampai HP-nya
  diperbarui.
- **`AUTOINCREMENT` tidak dipasang di rilis ini** (keputusan pemilik: jangan membangun ulang
  `tracks`). SQLite tidak bisa menambahkannya tanpa membangun ulang tabel. Risikonya bila nanti
  dikerjakan: tabel dengan 13 tabel lain yang bergantung lewat foreign key, view `track_view`,
  FTS dengan trigger, dan migrasi yang harus mematikan `foreign_keys` di tengah. Satu kesalahan
  di sana menghapus riwayat lewat cascade. Dengan trigger tanda selera dan sinkron lewat path,
  jalur yang diketahui untuk id yang dipakai ulang sudah tertutup; sisanya dicatat di "Nanti".
- **"Berhenti memakai" kini menyebut apa yang ikut hilang**: riwayat, rating, tempat di
  playlist, lirik tersimpan, tanda selera, dan editan tag yang belum ditulis, serta bahwa
  menambah foldernya lagi tidak mengembalikannya. Di desktop ia menunjuk "Folder ini pindah…".
- **Berkas yang dipindah saat Onsa tertutup** tidak dikerjakan (keputusan pemilik), masuk "Nanti".

## 2026-12-15 · v1.13.1: rencana cegah unduhan ganda (v1.14.0)

Dicatat saja, belum dikerjakan. Rencana lengkapnya di SPEC "Rencana v1.14.0".

- **Unduhan ganda, temuan:** ID video YouTube tidak disimpan di database. Ia hanya ada di nama
  berkas (`judul [id].ext`, pola yt-dlp Onsa), yang dibaca `known_video_ids` untuk usulan Mix.
  Rapikan dan pola nama membuang `[id]` itu. URL sumber ada di tag comment/PURL hanya bila ffmpeg
  tersedia saat mengunduh. Antrean unduhan dihapus begitu unduhan selesai, jadi tidak bisa jadi
  sumber.
- **Keputusan pemilik:** kolom ID sumber di `tracks`, plus isi-ulang satu kali untuk lagu lama
  dari nama berkas dan tag, berjalan di latar dan bisa dilanjutkan. Masuk v1.14.0.

## 2026-12-15 · v1.13.1: baris lirik kembar

Laporan pengguna: di Sedang diputar, lirik "ALiCE&u" (Ayunda Risu, sekitar 1:34–1:37, sumber
berkas `.lrc`, tema Laut Dalam) menampilkan baris yang sama berkali-kali, dan kotak liriknya hanya
setinggi satu baris saat visualizer tampil.

- **Berkasnya tidak ada di mesin ini** (library lokal 484 lagu, pencarian luas tidak menemukan
  lagunya), jadi pola jeda 0,3–0,6 detik dan asal subtitle karaokenya belum dilihat langsung.
  Dugaan yang masuk akal: subtitle karaoke YouTube menulis satu baris berkali-kali (warna per
  kata bergeser), dan cue itu berselang-seling di berkas `.vtt`. `vtt.rs` sudah membuang cue
  kembar, tapi hanya yang berurutan di berkas dan sebelum diurutkan menurut waktu, jadi yang
  berselang-seling lolos.
- **Pengulangan asli di data lokal:** 39 berkas `.lrc` punya 129 baris yang diulang langsung,
  dengan jeda kuartil 0,59 / 1,84 / 2,48 / 3,07 / 8,48 detik. Semuanya memang dinyanyikan ulang,
  jadi ambang tetap (misalnya 1 detik) akan salah menggabungkan beberapa di antaranya.
- **Aturan:** baris bertanda waktu yang teksnya sama persis dengan baris sebelumnya digabung bila
  jaraknya ke kemunculan sebelumnya lebih pendek dari waktu minimum untuk menyanyikannya: 100 ms
  per suku kata (huruf Latin: deret vokal per kata), per mora (kana, kana kecil tidak dihitung),
  2 per kanji, 1 per suku kata Hangul. Jarak diukur dari kemunculan sebelumnya, bukan yang
  pertama, supaya rantai karaoke panjang tetap jadi satu. Waktunya ikut baris pertama. "♪" tidak
  bersuku kata, jadi tidak pernah digabung. Dijalankan atas 101 berkas `.lrc` lokal: 0 baris
  tergabung.
- **Kapan:** saat lirik dibaca untuk ditampilkan (berkas lama ikut beres, berkas pengguna tidak
  pernah ditulis ulang; jalur tempel, offset, dan lirik massal tidak memakainya), dan saat
  subtitle diubah jadi lirik untuk unduhan baru (`vtt::parse`).
- **Kotak lirik:** tinggi minimum 5 baris (`--np-words-min`), dipakai di kotak lirik dan di baris
  grid lirik di keenam susunan, menggantikan batas 0–120 px sebelumnya. Baris pertama dan
  terakhir diberi ruang supaya bisa berada di tengah. Di jendela kecil (820×600) halaman Sedang
  diputar jadi bisa digulir; kotak lirik tidak lagi menyusut.
- **Sorot per kata** tidak dikerjakan sekarang, masuk "Nanti".

## 2026-12-15 · v1.13.1: lirik karaoke YouTube dengan U+200B

Pemilik mengirim tiga berkas `.lrc` asli (ALiCE&u, Sing Out, MIR//or; Ayunda Risu). Berkas itu
berisi lirik, jadi tidak di-commit; tesnya memakai lirik karangan dengan pola yang sama.

- **Penyebab pasti:** hampir setiap baris dibungkus U+200B
  (`​​​ ​…​ ​​`), dan satu U+200B lagi bergeser di dalam
  teks mengikuti karaoke (`hi​rumu`, `hiru​mu`, …). Baris yang tampak sama berbeda
  sebagai string, jadi aturan sebelumnya (teks persis sama, bersebelahan) tidak pernah
  menggabungkannya. Di MIR//or dua baris juga bergantian (A, B, A, B), sehingga baris kembar
  tidak bersebelahan.
- **Membandingkan:** tanpa U+200B, U+200C, U+200D, U+2060, U+FEFF, dan dengan spasi dirapikan
  (`comparable`). **Menampilkan:** hanya U+200B, U+2060, U+FEFF yang dibuang; ZWJ dan ZWNJ
  dibiarkan karena beberapa aksara dan emoji membutuhkannya.
- **Karaoke YouTube** dikenali bila lebih dari separuh baris bertanda waktu yang berisi diawali
  dan diakhiri U+200B. Di sana teks yang sama digabung bila kembali kurang dari 4 detik sesudah
  kemunculan sebelumnya (salinan yang digabung ikut dihitung), walau diselingi baris lain; waktunya
  ikut yang pertama. Berkas lain tetap memakai aturan suku kata.
- **Baris bertanda waktu sama** (lirik dan terjemahan) menyala bersamaan. Perubahannya kecil: panel
  lirik menyalakan semua baris yang waktunya sama dengan baris aktif. Teks lirik di layar video
  tetap satu baris.
- Fungsi `without_doubles` berganti nama jadi `for_showing`, karena sekarang juga merapikan teks.
- **Diperiksa:** ketiga berkas jadi 65, 90, dan 124 baris berisi, sama dengan hitungan pemilik
  (Sing Out 479 karena satu dari 480 barisnya hanya berisi karakter tak terlihat). Ke-101 berkas
  `.lrc` lokal tidak berubah sama sekali.
- **Nanti:** posisi U+200B bisa dipakai untuk sorot per suku kata.
