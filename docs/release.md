# Build & Rilis (Windows + Android)

Sejak **2.0.3**, cara pasang utama di Windows adalah **installer** (`PrintBridge_<versi>_x64-setup.exe`). Hanya
PrintBridge yang dipasang lewat installer yang bisa **diperbarui otomatis**. Exe portable tetap dibuat untuk uji cepat
atau PC tanpa hak instalasi.

**Android** dirilis bersama (APK) di GitHub Release yang sama, dan juga diperbarui dari dalam aplikasi. Satu
`latest.json` berisi kedua platform.

## Sekali saja: kunci tanda tangan pembaruan

Setiap installer dan APK pembaruan ditandatangani. PrintBridge yang sudah terpasang **hanya mau memasang pembaruan yang
ditandatangani kunci yang sama**, jadi installer palsu atau rusak ditolak.

1. Buat kunci (jalankan sendiri di terminal; password diketik sendiri, boleh dikosongkan):

   ```powershell
   npx tauri signer generate -w "$env:USERPROFILE\.tauri\printbridge-updater.key"
   ```

   Hasilnya dua file:

   | File | Isi | Boleh dibagikan? |
   |---|---|---|
   | `printbridge-updater.key` | kunci rahasia | **Tidak.** Jangan masuk git. |
   | `printbridge-updater.key.pub` | kunci publik | Ya |

2. Salin isi `printbridge-updater.key.pub` ke `plugins.updater.pubkey` di `src-tauri/tauri.conf.json`, lalu commit.
3. **Cadangkan** kunci rahasia dan password-nya (mis. di password manager atau flashdisk). Kalau hilang, PrintBridge
   yang sudah terpasang di toko **tidak bisa diperbarui otomatis lagi**: harus dipasang ulang manual dengan
   installer baru.

Lokasi lain untuk kunci rahasia bisa diatur dengan env `PRINTBRIDGE_UPDATER_KEY`.

APK juga ditandatangani **keystore Android** (`src-tauri/gen/android/keystore.properties`, tidak masuk git). Itu
keystore yang sama dengan aplikasi Android lama, jadi APK baru terpasang sebagai pembaruan, bukan aplikasi terpisah.

## Langkah rilis

1. Naikkan versi di **tiga** tempat (harus sama):
   - `package.json` → `version`
   - `src-tauri/Cargo.toml` → `version`
   - `src-tauri/tauri.conf.json` → `version`
2. Tulis catatan di [changelog.md](changelog.md).
3. Pastikan lolos: `npm run check` dan `cd src-tauri; cargo test --lib`.
4. Build:

   ```powershell
   powershell -ExecutionPolicy Bypass -File .\build.ps1 -Notes "Ringkasan perubahan untuk pengguna"
   ```

   - Skrip menanyakan password kunci (Enter kalau tanpa password).
   - Yang dibuat: installer + exe portable Windows, lalu APK Android (arm64 + armv7, sekitar 5–10 menit).
   - Untuk Android dibutuhkan Android SDK (`D:\SDK`), NDK, dan JDK Android Studio. Lokasinya bisa ditimpa lewat env
     `ANDROID_HOME`, `NDK_HOME`, dan `JAVA_HOME`. Pakai `-SkipAndroid` untuk melewati Android.
   - Isi `-Notes` tampil di banner pembaruan di aplikasi pengguna.
   - Kalau kunci tidak ditemukan atau `pubkey` masih kosong, installer tetap dibuat tetapi **tanpa** `latest.json`.
     Hasil seperti itu jangan dirilis.
5. Uji installer di PC (lihat [Daftar uji](#daftar-uji-di-pc-kasir)).
6. Buat **GitHub Release** di <https://github.com/afirdausw/KeKita-PrintBridgeDesktop/releases/new>:
   - **Tag:** `v<versi>` (mis. `v2.0.3`). Harus persis, karena alamat unduhan di `latest.json` memakai tag ini.
   - **Lampiran:** unggah semua isi `dist\release-v<versi>\`:
     - `PrintBridge_<versi>_x64-setup.exe`
     - `PrintBridge-<versi>.apk`
     - `PrintBridge-<versi>-portable.exe`
     - `latest.json`
   - **Target:** branch `tauri-v2`. Bawaannya `main`, yang masih berisi kode Java.
   - Jangan centang **pre-release**: pembaruan otomatis hanya membaca rilis *latest*.

Setelah rilis terbit, PrintBridge di toko menemukan versi baru dalam beberapa jam (dicek 20 detik setelah dibuka,
lalu tiap 6 jam), lalu menampilkan banner **"Versi … tersedia"** di Dashboard.

> **Satu rilis untuk dua platform:** Windows dan Android memakai versi yang sama dan `latest.json` yang sama.
> - Rilis yang dibuat dengan `-SkipAndroid` tidak berisi entri `android`, jadi perangkat Android tidak melihat versi itu.
> - Rilis tanpa `latest.json` sama sekali membuat semua pembaruan otomatis berhenti mendeteksi versi baru.

## Hasil build

```
dist\
├─ PrintBridge.exe                       exe portable (uji cepat)
├─ config\logo.png
└─ release-v2.0.3\                       diunggah ke GitHub Release v2.0.3
   ├─ PrintBridge_2.0.3_x64-setup.exe    installer Windows
   ├─ PrintBridge-2.0.3.apk              APK Android
   ├─ PrintBridge-2.0.3-portable.exe     exe portable
   └─ latest.json                        info versi untuk pembaruan otomatis (Windows + Android)
```

Build cepat tanpa installer: `.\build.ps1 -PortableOnly`.

## Cara kerja pembaruan

1. PrintBridge mengambil `releases/latest/download/latest.json` dari GitHub.
2. Kalau versinya lebih baru, muncul banner di Dashboard dan catatan di Log. **Tidak pernah memasang sendiri**,
   supaya kasir tidak terganggu di tengah transaksi.
3. Klik **Perbarui** (Dashboard atau Bantuan → Tentang), lalu:
   - installer diunduh dan tanda tangannya dicek,
   - layanan dihentikan dengan rapi,
   - installer berjalan dalam mode pasif (jendela progres kecil),
   - PrintBridge terbuka lagi otomatis. Layanan berhenti hanya beberapa detik.
4. Data di folder instalasi tetap aman: `application.json`, `config\logo.png`, `logs\`, dan `printed-jobs.json`.
   Installer hanya mengganti file program, dan uninstall pun tidak menghapus data ini.

**Android** sama, tetapi setelah APK diunduh dan tanda tangannya dicek, terbuka **layar pemasangan Android**:
- Ketuk **Perbarui**.
- Pertama kali, Android meminta izin "Instal aplikasi tidak dikenal" untuk PrintBridge. PrintBridge membuka
  pengaturannya: nyalakan, lalu tekan Perbarui lagi.
- Pengaturan dan printer tetap ada (ini pembaruan, bukan pasang ulang).
- Setelah terpasang, PrintBridge **membuka diri lagi** kalau Autostart aktif dan izin "Tampil di atas aplikasi lain"
  sudah diberikan (halaman Server). Kalau belum, ketuk **Buka** di layar "Aplikasi terpasang" supaya server cetak
  jalan lagi.

Tanpa klik (Windows): `PrintBridge.exe --update` memasang pembaruan yang tersedia (untuk IT / Task Scheduler). Kalau
PrintBridge sudah berjalan, instance yang berjalan itulah yang memperbarui diri. Hasilnya tercatat di Log.

## Distribusi ke PC kasir

- **Installer (disarankan):**
  - dipasang per pengguna di `%LOCALAPPDATA%\PrintBridge`, tanpa hak admin,
  - membuat shortcut Start Menu dan Desktop,
  - memasang **WebView2** otomatis kalau belum ada (butuh internet saat itu).
- **Portable:** salin `PrintBridge.exe` (+ `config\`) ke folder mana saja. Pengaturan tersimpan di folder itu.
  Tidak bisa diperbarui otomatis.
  - Kalau WebView2 belum ada, muncul pesan dengan tawaran membuka halaman unduhan resmi Microsoft.
- **Pindah dari portable ke installer:**
  1. Tutup PrintBridge lewat tray → **Keluar**.
  2. Pasang installer.
  3. Salin `application.json` dan folder `config\` dari folder portable ke `%LOCALAPPDATA%\PrintBridge`.
  4. Buka PrintBridge, lalu matikan dan nyalakan lagi **Autostart** (supaya mengarah ke exe baru).
- **Syarat:** Windows 10/11 64-bit.
- **SmartScreen:** exe belum ditandatangani sertifikat code signing, jadi Windows bisa memperingatkan saat pertama
  kali dibuka. Pilih **More info → Run anyway**.
- **Pindah dari v1 (Java):** tutup v1 dulu karena keduanya memakai port 8080. Autostart v2 memakai entri registry
  yang sama ("PrintBridge").

## Daftar uji di PC kasir

- [ ] Installer selesai tanpa error, shortcut muncul, PrintBridge terbuka
- [ ] Status **Berjalan**, `http://127.0.0.1:8080/status` membalas dengan versi yang benar
- [ ] Printer Bluetooth/USB/LAN terdeteksi di halaman Printer
- [ ] Test Print keluar di kertas, ukuran 58/80 mm sesuai
- [ ] Logo, auto cut, dan laci kasir bekerja (kalau printernya mendukung)
- [ ] Cetak dari aplikasi web (halaman HTTPS) berhasil
- [ ] Tutup jendela → masuk tray, server tetap berjalan
- [ ] Autostart aktif → setelah login Windows, app berjalan di tray
- [ ] Bantuan → Tentang → **Cek pembaruan** membalas "sudah versi terbaru" (atau menawarkan versi baru)
