# Onsa

Onsa (音叉, garpu tala) adalah pemutar musik untuk **Windows, Linux, dan Android**, untuk orang
yang menyimpan berkas musiknya sendiri. Tampilannya panel instrumen: strip di bawah jendela
menunjukkan rantai yang benar-benar dilewati sinyal, dari format sumber, resample, ReplayGain,
EQ, dan limiter sampai backend output. Tidak ada akun, tidak ada katalog lagu, dan tidak ada yang
menghubungi internet kecuali kamu menyalakannya.

Situs: <https://onsa.mufuyumoku.workers.dev/> (Indonesia: [/id/](https://onsa.mufuyumoku.workers.dev/id/),
日本語: [/ja/](https://onsa.mufuyumoku.workers.dev/ja/)). Unduhan terbaru ada di
[halaman rilis](https://github.com/clownface471/onsa/releases/latest).

![Jendela Onsa: layar Sedang Diputar dengan sampul, lirik yang bergerak mengikuti lagu, meter, dan strip jalur sinyal](docs/images/onsa.png)

**Status:** pengembangan v1 utuh selesai di **v1.10.0** (v1.13.1: lagu hilang bisa dibersihkan, riwayat tidak lagi terhapus saat tag ditulis). Yang tersisa adalah uji di HP
sungguhan. Hal yang sengaja ditunda tercatat di bagian "Nanti" di awal [`docs/SPEC.md`](docs/SPEC.md).

## Fitur utama

- **Suara**: gapless, crossfade, ReplayGain, EQ sepuluh band atau parametrik (preset AutoEQ),
  limiter, meter, dan spektrum. Bit-perfect dan mode eksklusif WASAPI di Windows, perangkat `hw:`
  di Linux, dan DAC USB bit-perfect di Android 14 ke atas.
- **Library**: memindai dan mengikuti folder, pencarian teks penuh, album, artis, genre, folder,
  playlist manual dan pintar, impor M3U/CSV, serta cadangan dan pemulihan.
- **Metadata dan lirik**: editor tag satu lagu dan massal yang bisa dibatalkan, rename berpola,
  sampul, pencarian AcoustID/MusicBrainz yang hasilnya berupa usulan, lirik sinkron (`.lrc`, tag,
  LRCLIB), batch lirik, dan editor ketuk.
- **Unduhan** lewat yt-dlp (audio, atau audio + video). yt-dlp, ffmpeg, Deno, dan fpcalc diambil
  dari rilis resminya dengan checksum, hanya setelah kamu setuju.
- **Video musik**: MV diputar dengan audionya lewat mesin Onsa, ada tampilan Grid dengan preview
  dan thumbnail 16:9.
- **Untukmu**: saran lagu beralasan dari riwayat dengar dan ciri suara yang diukur di perangkat,
  rak per mood yang bisa diberi nama, koreksi yang bisa dibatalkan, dan "Lanjutkan dari lagu ini".
- **HP dan laptop**: satu library lewat Wi-Fi tanpa server, dipasangkan dengan kode QR. Lagu,
  sampul, thumbnail, statistik, riwayat, dan koreksi ikut sinkron. Di HP: pemutaran di latar,
  kontrol dan lirik di layar kunci.
- **Enam tema bawaan** dengan susunan khasnya, tema sendiri berupa berkas JSON, bantuan di dalam
  aplikasi, dan dua bahasa (Indonesia dan Inggris).

## Memasang

Semua berkas ada di [halaman rilis](https://github.com/clownface471/onsa/releases/latest), dibangun
CI, beserta berkas `*-sha256.txt` untuk memeriksanya.

### Windows 10/11

Unduh `Onsa_<versi>_x64-setup.exe`, lalu jalankan. Bisa dipasang menimpa versi lama; pengaturan dan
library tetap ada. Programnya belum ditandatangani, jadi bila muncul **"Windows melindungi PC
Anda"**, klik **Info selengkapnya** → **Tetap jalankan**.

### Linux (x86_64)

**.deb** (Debian, Ubuntu, dan turunannya); `apt` memasang dependensinya sendiri:

```sh
sudo apt install ./Onsa_1.13.1_amd64.deb
onsa
```

**AppImage**, satu berkas yang jalan di tempatnya:

```sh
chmod +x Onsa_1.13.1_amd64.AppImage
./Onsa_1.13.1_amd64.AppImage
```

AppImage butuh FUSE (`libfuse2`); tanpanya, jalankan dengan `--appimage-extract-and-run`. AppImage
juga butuh **WebKitGTK 4.1** (`libwebkit2gtk-4.1-0`) dan **ALSA** (`libasound2t64`, atau `libasound2`
di sistem lama) yang sudah terpasang. Di PipeWire atau PulseAudio, suaranya lewat lapisan
kompatibilitas ALSA mereka.

**Catatan GStreamer (video):** video diputar lewat GStreamer milik WebKitGTK. VP9, bentuk yang
diunduh Onsa, jalan dengan paket bawaan. Video **H.264** (`.mp4`) butuh `gstreamer1.0-libav`:

```sh
sudo apt install gstreamer1.0-libav
```

Tanpa paket itu, videonya tidak tampil, tetapi lagunya tetap berbunyi dan sampulnya yang tampil.

Di Windows 11, versi Linux bisa dicoba lewat WSL (`wsl --install -d Ubuntu`, lalu pasang `.deb` di
dalamnya); jendelanya muncul lewat WSLg.

### Android 10 ke atas (arm64)

Unduh `onsa-<versi>-android-arm64.apk` di HP, buka, dan izinkan pemasangan dari sumber itu bila
diminta. Bisa dipasang menimpa versi lama. Untuk menghubungkannya dengan laptop: di laptop,
Pengaturan → Sinkron; di HP, Pengaturan → Sinkron → **Pindai kode QR**.

## Membangun dan menjalankan

Semua sistem: Rust stable (dengan `rustfmt` dan `clippy`), Node.js 24 atau lebih baru, dan **CMake** 3.x di PATH (libopus, decoder Opus, dibangun dari sumbernya saat build). Di Windows, set `CMAKE_GENERATOR=Ninja` bila CMake-nya lebih lama dari Visual Studio yang terpasang.

Windows 10/11: Microsoft C++ Build Tools (workload "Desktop development with C++") dan WebView2 Runtime, yang sudah ada di Windows 11.

Linux (nama paket Debian/Ubuntu):

```sh
sudo apt install build-essential curl wget file pkg-config libssl-dev \
  libwebkit2gtk-4.1-dev libxdo-dev libayatana-appindicator3-dev librsvg2-dev \
  libasound2-dev cmake
```

`libasound2-dev` dipakai output audio; di sistem PipeWire atau PulseAudio, suaranya lewat lapisan kompatibilitas ALSA mereka.

```sh
npm ci --prefix ui                       # sekali saja
npx --prefix ui tauri dev                # jalankan
npx --prefix ui tauri build --no-bundle  # satu berkas di target/release/
```

Sebelum mendorong perubahan, nyalakan hook `pre-push` sekali:

```sh
git config core.hooksPath .githooks
```

Ia menjalankan `cargo fmt --check` dan `cargo clippy --workspace --all-targets -- -D warnings`, dan menggagalkan push bila salah satunya gagal — dua pemeriksaan yang sama yang akan menolak di CI, tapi ditemukan selagi masih murah diperbaiki. Tesnya sengaja tidak ikut: push tidak boleh menunggu suite penuh yang sebentar lagi dijalankan CI. Untuk push yang memang bermaksud melewatinya, pakai `git push --no-verify`.

Berkas hasilnya berjalan tanpa dipasang dan tanpa toolchain apa pun di mesin itu. `ONSA_LOG=debug` menaikkan tingkat log. Mesin audionya juga bisa dijalankan tanpa antarmuka lewat `cargo run -p onsa-cli -- --help`.

## Cara kerja proyek ini

Spesifikasinya ditulis lebih dulu, sebelum baris kode pertama; pekerjaannya dibagi menjadi milestone yang dikerjakan berurutan; dan setiap keputusan yang tidak jelas dari kode dicatat beserta alasannya.

- [`docs/SPEC.md`](docs/SPEC.md) — spesifikasi lengkap: arsitektur, keputusan yang terkunci, dan milestone.
- [`docs/PROGRESS.md`](docs/PROGRESS.md) — apa yang selesai di tiap milestone, bagaimana diverifikasi, dan apa yang tertunda.
- [`docs/DECISIONS.md`](docs/DECISIONS.md) — keputusan yang diambil di sepanjang jalan, dengan alasannya.
