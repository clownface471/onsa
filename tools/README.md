# Alat uji

Alat kecil yang dipakai selama pengembangan dan masih berguna untuk sesi uji HP. Bukan bagian
dari aplikasi dan tidak dijalankan CI. Pemeriksa yang dijalankan CI ada di `scripts/`.

| Berkas | Gunanya | Cara pakai |
|---|---|---|
| `make-test-songs.py` | Membuat enam lagu WAV buatan (tempo 90/128/140/100, dengung, hening; satu nama berhuruf Jepang) untuk menguji ciri suara dan Untukmu tanpa musik berhak cipta. | `python tools/make-test-songs.py "<folder>"` (butuh `numpy`) |
| `cdp.mjs` | Menjalankan berkas JavaScript di halaman Onsa lewat port debugging (build uji desktop, atau webview HP lewat `adb forward`), dan bisa menyimpan tangkapan layar. | `node tools/cdp.mjs <port> langkah.js shot:hasil.png` |
| `qr-poster.py` | Menggambar kode QR pairing dari keadaan laptop (`sync_pair_start`, disimpan sebagai JSON) menjadi PNG besar, untuk ditempel di ruang virtual emulator. | `python tools/qr-poster.py state.json poster.png` (butuh `Pillow`) |
| `emulator-turn.mjs` | Memutar "HP" di emulator lewat gRPC (`setPhysicalModel`), supaya kamera virtual menghadap poster QR. | `node tools/emulator-turn.mjs <token> 1 <x> <y> <z>` |

Catatan:

- Port debugging hanya ada di build uji (`--features test-harness`, dijalankan dengan
  `ONSA_TEST_BACKGROUND=1`). Di HP: `adb forward tcp:9241 localabstract:webview_devtools_remote_<pid>`.
- `emulator-turn.mjs` butuh emulator dengan gRPC di port 8554 (`emulator -avd onsa-api34 -grpc 8554`).
  Tokennya ada di `grpc.token` dalam berkas `pid_<pid>.ini` di folder `avd/running` milik emulator
  (di Windows: `%LOCALAPPDATA%\Temp\avd\running`). Argumen kedua `1` berarti rotasi.
- Kamera virtual dan poster QR hanya untuk emulator. Caranya ada di catatan di akhir
  `docs/uji-hp.md`.
