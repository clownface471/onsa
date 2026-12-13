# Onsa

Onsa (音叉, garpu tala) adalah pemutar musik desktop untuk Windows dan Linux, dibangun dengan Tauri 2, Rust, dan SvelteKit. Ia untuk orang yang menyimpan berkas musiknya sendiri dan ingin tahu apa yang sebenarnya terjadi pada suaranya: tampilannya panel instrumen, dan strip di bawah jendela menunjukkan rantai yang benar-benar dilewati sinyal — format sumber, resample, ReplayGain, EQ, limiter, sampai backend output. Tidak ada yang tersembunyi dan tidak ada yang menghubungi internet kecuali kamu menyalakannya.

Situs: <https://onsa.mufuyumoku.workers.dev/> (Indonesia: [/id/](https://onsa.mufuyumoku.workers.dev/id/), 日本語: [/ja/](https://onsa.mufuyumoku.workers.dev/ja/)). Unduhan terbaru selalu ada di [halaman rilis](https://github.com/clownface471/onsa/releases/latest).

![Jendela Onsa: layar Sedang Diputar dengan sampul, lirik yang bergerak mengikuti lagu, meter, dan strip jalur sinyal](docs/images/onsa.png)

## Yang ada di v1

- **Pemutaran**: gapless, crossfade, antrean yang bisa diurut ulang, playlist manual dan playlist pintar, sleep timer, mini player.
- **Rantai DSP yang terlihat**: ReplayGain, EQ sepuluh band atau parametrik (bisa mengimpor preset AutoEQ), limiter, meter puncak, spektrum. Tiap tahap bisa dimatikan dari strip jalur sinyal.
- **Library**: memindai folder, mengikuti perubahannya, pencarian teks penuh, penjelajahan per album, artis, genre, dan folder. Folder sumber bisa dilepas, diikuti ke tempat barunya (lagunya tetap lagu yang sama, beserta riwayat putar, playlist, dan editannya), dan dipersempit dengan mengecualikan subfolder.
- **Berkas di disk**: memindah berkas lewat pratinjau dan ringkasan, bisa dibatalkan lewat Riwayat; dan menghapus berkas ke Recycle Bin atau Trash — tidak pernah permanen, dan di tempat yang tidak punya keduanya Onsa menolak dan mengatakan alasannya.
- **Metadata**: editor tag satu lagu dan massal. Editan disimpan di Onsa dulu; "tulis ke berkas" aksi terpisah, dan tiap jalannya bisa dibatalkan. Ada rename berpola dengan pratinjau, perapihan otomatis tanpa jaringan, dan — bila dinyalakan — pencarian ke AcoustID, MusicBrainz, dan Cover Art Archive yang hasilnya selalu berupa usulan.
- **Lirik**: berkas `.lrc` di sebelah lagu, lirik di dalam tag, atau LRCLIB. Baris yang sedang dinyanyikan menyala, klik baris untuk melompat ke sana, dan geseran waktu disimpan per lagu.
- **Unduhan** lewat yt-dlp, beberapa sekaligus (bawaan 2, bisa 1–4). yt-dlp, ffmpeg, Deno, dan fpcalc diambil Onsa sendiri — hanya setelah kamu menyetujui sumbernya, dan dicocokkan dengan checksum yang diterbitkan rilisnya (atau sidik yang tersimpan di Onsa, untuk fpcalc). Hanya berkas jadinya yang pernah masuk folder library. Antrean yang belum selesai tetap ada sesudah Onsa ditutup, dan folder hasilnya bisa dipilih — kalau di luar library, Onsa bertanya apakah folder itu mau ditambahkan.
- **Enam tema bawaan** (dua gelap, empat terang), masing-masing dengan susunan khasnya sendiri, dan susunan yang bisa dipilih terpisah dari tema. Tema adalah berkas JSON: salin tema yang sedang dipakai dari Pengaturan → Tampilan sebagai titik mulai, ubah warnanya, buka Onsa lagi, dan tema itu muncul di daftar. Berkas tema yang tidak terbaca disebutkan di halaman yang sama, dengan alasannya.
- **Layar Sedang diputar yang bisa diatur**: sampul, rincian sinyal, lirik, dan visualizer masing-masing bisa dimatikan, dan pilihannya tersimpan. Dengan visualizer disembunyikan, analisis suaranya benar-benar berhenti.
- **Bantuan di dalam aplikasi**: tanda tanya di sudut yang sama pada tiap halaman, membuka penjelasan halaman itu beserta tiap kontrolnya, dan satu halaman Bantuan untuk hal yang tidak menempel di satu halaman.
- **Dua bahasa**, Indonesia dan Inggris. Semua fitur internet mati secara bawaan dan bisa dimatikan kapan saja.

## Lingkup v1, apa adanya

- **ffmpeg dan Deno opsional.** Tanpa ffmpeg unduhan tetap berjalan: audionya diambil apa adanya, tanpa tag dan sampul tertanam, dan konversi ke MP3 atau FLAC tidak tersedia. Tanpa Deno, sebagian format YouTube bisa tidak tersedia. Halaman Unduhan mengatakan keduanya.
- **Sumber yang hanya menyediakan Opus ditolak**, dengan pesan, karena Onsa belum punya decoder Opus. Lebih baik ditolak di muka daripada berkasnya mendarat lalu tidak pernah muncul di library.
- **Belum ada scrobble Last.fm.**

Rilis sesudah v1.0.0 tidak menambah fitur sampai v1.3: **v1.0.1** memperbaiki temuan audit,
**v1.1.0** menambahkan bantuan di dalam aplikasi, dan **v1.2.0** adalah paket untuk tester
beserta berkas pemasang Windows yang dibangun CI.

**v1.3.0 "Rapi" (selesai)** berisi: validasi fpcalc dan tombol ke halaman unduhan resminya;
pemeriksaan lisensi dependensi di CI; empat bug dari pengujian pemilik proyek; warna nada
yang benar-benar terlihat di keenam tema, dengan kriteria terukur; **M13** pengelolaan
folder sumber — melepas folder, mengikutinya pindah, mengecualikan subfolder, memindah dan
menghapus berkas; dan **M14** panel Sedang diputar yang bisa dimatikan sendiri-sendiri.
Seluruhnya diuji di Windows; sisi Linux hanya lewat CI.

**v1.4.0 "Unduhan penuh" (selesai)** berisi: **M10b** — ffmpeg, Deno, dan fpcalc diambil Onsa
sendiri dari rilis resminya dengan checksum, antrean yang menjalankan beberapa unduhan
sekaligus, dan berkas sementara yang tidak pernah terlihat di library; **M15** daftar situs
yang bisa diunduh di Bantuan; dan paket Linux (`.deb` dan AppImage) yang dibangun CI. Diuji
di Windows, dan sisi Linux di WSL.

**v1.5.0 "Tampilan" (selesai)** berisi: **M16** enam tema bawaan yang baru — Kokpit Tua dan
Laut Dalam (gelap), Jendela Biru, Lorong Kuning, Siang Mimpi, dan Krom Saku (terang) —
masing-masing dengan susunan khasnya; susunan yang terpisah dari tema (susunan khas, Klasik,
Galeri, atau Layar penuh), dengan pilihan panel Sedang diputar diingat per susunan; baris
menu yang berfungsi di Jendela Biru; dan alasan penolakan berkas tema dalam bahasa
pengguna. Pilihan tema lama berpindah sendiri ke tema baru. Dari sisi keamanan, build rilis
kini menolak permintaan port debugging web view dari variabel lingkungan, dan CI
menggagalkan rilis yang membukanya. Diuji di Windows, dan sisi Linux di WSL.

**v1.5.1** hanya membawa ikon final, yang digambar dari sketsa pemilik proyek, dan perbaikan
dokumen. Tidak ada fitur baru.

**v1.6.0 "Lirik" (selesai)** berisi **M17**: mencari lirik banyak lagu sekaligus (seluruh library,
satu daftar, atau satu folder), dengan laporan di akhir; menempel dan merapikan lirik sendiri;
dan menyinkronkannya dengan mengetuk sambil lagunya diputar. Lirik yang sudah ada tidak diganti
tanpa persetujuan. Timer tidur "di akhir lagu" kini berhenti tepat di akhir lagu.

**v1.6.1** menutup v1.6 "Lirik & metadata" dengan **M7b**: sampul bisa diekspor, dihapus, dan
ditanam ke berkas saat ditulis (paling besar 1200 px, atau ukuran asli bila dipilih); total
trek, total disk, dan komentar bisa diedit; dan edit massal menampilkan field yang isinya
berbeda sebagai "(beragam)".

**v1.7.0** berisi **M11**: keluaran bit-perfect (mode eksklusif WASAPI di Windows, perangkat
`hw:` di Linux), decoder Opus dan unduhan dengan audio terbaik, serta mode hemat daya yang bisa
mengikuti penghemat baterai sistem tanpa mengubah suara. Di Android: semua lagu di HP terbaca
(A5) dan DAC USB bit-perfect di Android 14 (A6).

**v1.8.0** berisi **M18**: video musik. MV `.webm`/`.mkv`/`.mp4` diputar sebagai lagu, video
dan thumbnail 16:9 bisa disimpan di sebelah lagu (diunduh bersama lagu atau menyusul lewat
"Unduh video"), gambarnya mengikuti jam mesin audio tanpa mengubah jalur suara, halaman Lagu
punya tampilan Grid dengan preview, dan video bisa ikut sinkron ke HP lewat sakelar.

**v1.9.0** berisi tiga sisa kecil: jumlah lagu yang dilewati dicatat (dan ikut sinkron),
HP bisa dipasangkan dengan memindai kode QR laptop tanpa kunci lewat Wi-Fi, dan video musik yang
sudah ada di folder Music/Download HP (plus folder pilihan) masuk library dengan thumbnail.

**v1.10.0** menambah halaman **Untukmu**: saran lagu dengan alasan singkat, dihitung di perangkat
dari riwayat dengar dan dari ciri suara tiap lagu (diukur di latar belakang, tanpa layanan luar),
rak per mood yang bisa diberi nama, koreksi yang bisa dibatalkan, dan "Lanjutkan dari lagu ini".
Riwayat dan koreksi ikut sinkron ke HP dua arah.

Garis berikutnya ada di [`docs/SPEC.md`](docs/SPEC.md) §15 dan
[`docs/PROGRESS.md`](docs/PROGRESS.md).

## Memasang di Linux

Dua paket untuk x86_64, keduanya dibangun CI dan tidak pernah membawa kunci API. Yang
dilampirkan ke [halaman rilis](https://github.com/clownface471/onsa/releases) adalah berkas
yang dibangun CI itu sendiri, beserta `linux-sha256.txt` untuk memeriksanya. Versi yang
belum dirilis bisa diambil dari artifact **onsa-linux-packages** di jalannya CI pada `main`.

**.deb** (Debian, Ubuntu, dan turunannya) — `apt` yang mengurus dependensinya:

```sh
sudo apt install ./Onsa_1.10.0_amd64.deb
onsa
```

**AppImage** — satu berkas, jalan di tempatnya diletakkan:

```sh
chmod +x Onsa_1.10.0_amd64.AppImage
./Onsa_1.10.0_amd64.AppImage
```

AppImage butuh FUSE untuk memasang dirinya sendiri. Di sistem yang tidak punya (`libfuse2`
tidak terpasang), jalankan dengan `--appimage-extract-and-run`; ia akan membongkar dirinya
ke folder sementara alih-alih memasangnya.

Di luar yang ditarik paketnya sendiri, Onsa butuh **WebKitGTK 4.1** (`libwebkit2gtk-4.1-0`)
dan **ALSA** (`libasound2t64`, atau `libasound2` di sistem yang lebih lama). Keduanya sudah
disebut sebagai dependensi `.deb`, jadi `apt` memasangnya sendiri; untuk AppImage, keduanya
harus sudah ada di sistem. Di PipeWire atau PulseAudio, suaranya lewat lapisan kompatibilitas
ALSA mereka.

Video musik (M18) diputar lewat GStreamer milik WebKitGTK. Video VP9, bentuk yang diunduh
Onsa, sudah jalan dengan paket di atas. Untuk video H.264 (`.mp4`, cadangan bila VP9 tidak
ada), pasang juga `gstreamer1.0-libav`; tanpanya video itu tidak tampil, tapi lagunya
tetap berbunyi dan sampulnya yang tampil.

### Mencobanya di WSL (Windows 11)

Windows 11 menjalankan aplikasi berjendela Linux lewat WSLg, jadi Onsa versi Linux bisa
dicoba tanpa memasang Linux sungguhan. Dari PowerShell:

```powershell
wsl --install -d Ubuntu
```

lalu di dalam Ubuntu-nya:

```sh
sudo apt update
sudo apt install ./Onsa_1.10.0_amd64.deb
onsa
```

Jendelanya muncul di desktop Windows seperti aplikasi biasa. Suara lewat WSLg juga jalan
lewat PulseAudio yang disediakannya. Kalau jendelanya tidak muncul sama sekali, pastikan
WSL-nya versi 2 dan sudah diperbarui (`wsl --update`); WSLg tidak ada di WSL 1.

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
