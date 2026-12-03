# Build & Rilis

## Build exe

```powershell
powershell -ExecutionPolicy Bypass -File .\build.ps1
```

Skrip ini:

1. memasang dependensi npm kalau belum ada,
2. menjalankan `npx tauri build --no-bundle` (frontend + Rust, profil rilis, sekitar 2–4 menit),
3. menyalin hasilnya ke **`dist\PrintBridge.exe`**,
4. menyalin `config\logo.png` ke `dist\config\` kalau di sana belum ada logo.

Hasil:

```
dist\
├─ PrintBridge.exe      sekitar 3,7 MB, cukup diklik 2x
└─ config\logo.png
```

`application.json` dibuat otomatis di samping exe saat pertama kali dijalankan.

## Sebelum rilis

1. Naikkan versi di **tiga** tempat (harus sama):
   - `package.json` → `version`
   - `src-tauri/Cargo.toml` → `version`
   - `src-tauri/tauri.conf.json` → `version`
2. Tambah catatan di [changelog.md](changelog.md).
3. `npm run check` dan `cd src-tauri; cargo test --lib` harus lolos.
4. Build, lalu uji di PC kasir (lihat daftar di bawah).

## Distribusi ke PC kasir

- Salin seluruh folder `dist\` (exe + `config\`). Pengaturan ikut tersimpan di folder itu.
- **Syarat:** Windows 10/11 64-bit dengan **WebView2**. Hampir semua PC modern sudah punya.
  Kalau jendela gagal terbuka, pasang WebView2 Runtime dari Microsoft
  (`MicrosoftEdgeWebview2Setup.exe`, sekitar 1,8 MB).
- Exe belum ditandatangani (code signing), jadi Windows SmartScreen bisa menampilkan peringatan saat pertama kali
  dibuka: pilih **More info → Run anyway**.
- Kalau PC kasir masih menjalankan PrintBridge v1 (Java), tutup dulu karena keduanya memakai port 8080.
  Autostart v2 memakai entri registry yang sama ("PrintBridge"), jadi menggantikan v1.

## Daftar uji di PC kasir

- [ ] Exe terbuka, status **Berjalan**, `http://127.0.0.1:8080/status` membalas
- [ ] Printer Bluetooth/USB/LAN terdeteksi di halaman Printer
- [ ] Test Print keluar di kertas, ukuran 58/80 mm sesuai
- [ ] Logo tercetak rapi di atas struk
- [ ] Auto cut dan laci kasir bekerja (kalau printernya mendukung)
- [ ] Cetak dari aplikasi web (halaman HTTPS) berhasil
- [ ] Tutup jendela → masuk tray, server tetap berjalan
- [ ] Autostart aktif → setelah login Windows, app berjalan di tray

## Installer (opsional)

Kalau butuh installer (shortcut Start Menu, uninstall), ganti `--no-bundle` dengan bundle NSIS:

```powershell
npx tauri build --bundles nsis
```

Hasilnya `<target>\release\bundle\nsis\PrintBridge_2.0.0_x64-setup.exe`. Installer otomatis mengunduh WebView2
kalau belum ada.
