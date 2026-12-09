# Rilis Android: kunci tanda tangan

APK rilis Onsa ditandatangani dengan **kunci milik pemilik proyek** (keputusan 2026-12-09). Kunci
itu tidak pernah masuk repo dan tidak pernah lewat Claude. Workflow `release-build.yml` (job
`release (android)`) membacanya dari secret repo, menandatangani APK arm64, lalu melampirkannya
ke rilis bertag bersama installer desktop.

**Penting: cadangkan kunci dan kata sandinya.** Android hanya mau memasang pembaruan yang
ditandatangani kunci yang sama. Kalau kuncinya hilang, versi baru tidak bisa dipasang di atas versi
lama: pengguna harus mencopot Onsa (library di HP ikut hilang) lalu memasang ulang.

## Sekali saja: membuat kunci

Jalankan di PowerShell, di folder **di luar** repo (misalnya `Documents\onsa-kunci`). `keytool`
ikut JDK (di laptop ini: `C:\Program Files\Microsoft\jdk-17.0.21.21-hotspot\bin`).

```powershell
keytool -genkeypair -keystore onsa-release.jks -storetype PKCS12 -alias onsa -keyalg RSA -keysize 4096 -validity 10000 -dname "CN=Onsa"
```

`keytool` menanyakan kata sandi. Untuk PKCS12, kata sandi keystore dan kunci sama. Simpan
`onsa-release.jks` dan kata sandinya di dua tempat (misalnya pengelola kata sandi dan diska
cadangan).

## Sekali saja: mengisi secret di GitHub

Dari folder tempat `onsa-release.jks` berada. `gh` menanyakan nilainya dan tidak menampilkannya
di layar:

```powershell
[Convert]::ToBase64String([IO.File]::ReadAllBytes("$PWD\onsa-release.jks")) | gh secret set ONSA_ANDROID_KEYSTORE --repo clownface471/onsa
```

```powershell
gh secret set ONSA_ANDROID_KEYSTORE_PASSWORD --repo clownface471/onsa
```

```powershell
gh secret set ONSA_ANDROID_KEY_PASSWORD --repo clownface471/onsa
```

```powershell
gh secret set ONSA_ANDROID_KEY_ALIAS --body onsa --repo clownface471/onsa
```

`ONSA_ANDROID_KEY_PASSWORD` diisi kata sandi yang sama dengan keystore.

## Mencoba tanpa membuat rilis

GitHub → Actions → **Release build** → *Run workflow* di `main`. Job `release (android)` membuat
artefak `onsa-android-release` berisi `onsa-<versi>-android-arm64.apk` dan
`android-sha256.txt`. Log langkah "Check the signature" menampilkan sidik jari sertifikat
(`SHA-256 digest`); catat sekali dan bandingkan di rilis berikutnya: harus selalu sama.

## Saat rilis

Tag `v*` menjalankan workflow yang sama dan melampirkan APK beserta `android-sha256.txt` ke rilis
itu (catatan rilis di `docs/rilis/<tag>.md`, seperti untuk desktop).
