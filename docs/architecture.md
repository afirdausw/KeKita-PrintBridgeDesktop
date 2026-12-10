# Arsitektur

PrintBridge v2 = **backend Rust** (server HTTP, printer, tray) + **UI Svelte** di dalam WebView2, dibungkus **Tauri 2**.
UI hanyalah antarmuka: semua fitur juga bisa dipakai lewat REST API.

```
 Aplikasi web (POS) ──HTTP──▶ server.rs (axum, 127.0.0.1:8080) ─┐
                                                                  ├─▶ service.rs ─▶ printer/* ─▶ Printer fisik
 UI Svelte (WebView2) ──invoke──▶ commands.rs ───────────────────┘        │
        ▲                                                                  │
        └──────────── event: log, stats, service, virtual-print ◀──────────┘
```

## Struktur folder

```
├─ src/                        UI (SvelteKit, mode SPA)
│  ├─ routes/+page.svelte      Kerangka jendela + transisi antar halaman
│  └─ lib/
│     ├─ app.svelte.ts         State UI + pemanggilan backend (invoke/listen)
│     ├─ types.ts              Tipe data bersama
│     ├─ motion.ts             Transisi halaman, dialog & splash
│     ├─ styles/app.css        Token warna, kurva gerak, gaya dasar
│     ├─ components/           TitleBar, Sidebar, Switch, Segmented, Receipt, Toasts,
│     │                        LogoCard, RolesCard, TokenCard, ServiceAlert, ...
│     └─ views/                Dashboard, Printers, PrintText, Server, Logs, Help
├─ static/                     Font Reddit Sans, favicon
├─ src-tauri/                  Backend Rust
│  ├─ tauri.conf.json          Jendela (tanpa bingkai Windows), ikon, bundle
│  ├─ capabilities/            Izin API jendela untuk UI
│  └─ src/
│     ├─ lib.rs                Bootstrap: plugin, tutup-ke-tray, daftar command
│     ├─ tray.rs               Ikon & menu tray (Buka, Jalankan/Hentikan layanan, Keluar)
│     ├─ updater.rs            Pembaruan otomatis dari GitHub Releases (Windows: plugin updater + --update;
│     │                        Android: unduh APK, cek tanda tangan, layar pemasangan)
│     ├─ webview2.rs           Cek WebView2 sebelum jendela dibuat (Windows)
│     ├─ win.rs                Helper string UTF-16 untuk Win32 API
│     ├─ config.rs             application.json (format sama dengan v1)
│     ├─ state.rs              State bersama: config, log, statistik, kunci antrean per printer
│     ├─ server.rs             REST API + CORS + token API
│     ├─ service.rs            Logika cetak: peran → printer, rakit byte, antre, kirim, cadangan, catat
│     ├─ commands.rs           Command untuk UI
│     ├─ escpos.rs             Byte ESC/POS: test print, teks, logo raster, laci, potong
│     ├─ logo.rs               Unggah logo → hitam-putih → simpan
│     ├─ logger.rs             Log di memori + file harian logs/ + ekspor
│     └─ printer/
│        ├─ mod.rs             Trait Printer + aturan memilih printer dari nama
│        ├─ serial.rs          COM / Bluetooth SPP (crate serialport)
│        ├─ network.rs         LAN raw TCP
│        ├─ spooler.rs         USB via Windows Spooler, datatype RAW (Win32)
│        └─ discovery.rs       Deteksi: port COM (nama dari Device Manager), printer Windows, LAN dari config
├─ config/logo.png             Logo contoh (disalin ke dist saat build)
├─ build.ps1                   Build exe rilis ke dist\
└─ docs/                       Dokumen ini; docs_old/ = arsip versi 1
```

## Alur satu cetakan

1. Request masuk dari web (`server.rs`) atau UI (`commands.rs`).
   - Dari web, middleware `cors` lalu `auth` (token, kalau diaktifkan) berjalan lebih dulu.
   - Isi QR/barcode divalidasi di sini, supaya input salah dibalas `400` sebelum masuk antrean.
2. `service::route()` menentukan tujuan: nama dari request → printer aktif → Virtual Printer.
   Kalau nama itu cocok dengan **peran** (`printer.roles`), diganti dengan printer utama peran itu,
   dan printer cadangannya diingat.
3. `printer::resolve()` memilih jenis printer dari nama:
   Virtual → `COM<angka>` (serial/Bluetooth) → `ip[:port]` (LAN) → selain itu Windows Spooler.
4. Byte dirakit: `data`/`text` → QR (`escpos::qr_code`) → barcode (`escpos::barcode128`), lalu ditambah
   logo / laci / potong kertas (`escpos::decorate`) sesuai pengaturan.
5. Kunci per printer diambil (antrean), lalu data dikirim di thread terpisah (`spawn_blocking`)
   supaya server tetap responsif. Kalau **Sambung ulang otomatis** aktif dan printer gagal tersambung
   (`PrintError::Connect`), dicoba ulang 2× dengan jeda 1,5 detik. Kegagalan di tengah kiriman
   (`PrintError::Send`) tidak diulang supaya struk tidak dobel.
6. Kalau printer utama sebuah peran tetap gagal tersambung dan belum ada salinan yang tercetak, langkah 5
   diulang ke **printer cadangan**.
7. Hasil dicatat ke log dan statistik, lalu dikirim ke UI sebagai event. Untuk Virtual Printer, teks struk
   dikirim lewat event `virtual-print` dan ditampilkan sebagai pratinjau.

## Event backend → UI

| Event | Isi | Dipakai untuk |
|---|---|---|
| `log` | `{ id, time, printer, status, message }` | Halaman Log, aktivitas terbaru |
| `stats` | `{ jobs, queue, successRate }` | Angka di Dashboard |
| `service` | `{ running, apiUrl, error }` | Status Berjalan/Berhenti, peringatan port dipakai |
| `virtual-print` | teks struk | Dialog pratinjau Virtual Printer |

## Command UI → backend

`get_snapshot`, `list_printers`, `update_settings`, `set_autostart`, `start_service`, `stop_service`,
`test_print`, `print_text`, `clear_logs`, `export_logs`, `open_logs_folder`, `get_logo`, `upload_logo`, `delete_logo`,
`check_update`, `get_update_status`, `install_update`, dan command fitur v2.0.2 (struk, antrean, aktivasi, Android).

Event pembaruan (desktop): `update-available` (`{ version, currentVersion, notes, date }`) dan `update-progress`
(`{ downloaded, total }`).

Pengaturan disimpan otomatis: UI memanggil `update_settings` sekitar 0,45 detik setelah ada perubahan.
Kalau port atau opsi "Hanya localhost" berubah saat server berjalan, server dijalankan ulang.

## File di samping exe (mode portable)

| File | Isi |
|---|---|
| `application.json` | Semua pengaturan (dibuat otomatis kalau belum ada; file rusak tidak ditimpa) |
| `config/logo.png` | Logo hitam-putih hasil unggah |
| `logs/printbridge-YYYY-MM-DD.log` | Log harian otomatis (dihapus setelah 30 hari) |
| `logs/printbridge-*.txt` | Hasil ekspor log |

Contoh `application.json`:

```json
{
  "application": { "name": "PrintBridge", "version": "2.0.0" },
  "api": { "port": 8080, "localhostOnly": true, "token": "" },
  "printer": {
    "paperSize": 80,
    "autoReconnect": false,
    "defaultPrinter": "COM9 (Standard Serial over Bluetooth link)",
    "enableLogo": true,
    "logoPath": "config/logo.png",
    "enableCashDrawer": false,
    "autoCut": true,
    "networkPrinters": ["192.168.1.200:9100"],
    "roles": [
      { "name": "dapur", "printer": "192.168.1.200:9100", "backup": "COM5" }
    ]
  },
  "ui": { "closeToTray": true }
}
```

`localhostOnly`, `token`, `networkPrinters`, `roles`, dan `ui` baru di versi 2; file `application.json` dari versi 1 tetap terbaca.

## Siklus hidup aplikasi

- **Single instance:** membuka exe lagi hanya memunculkan jendela yang sudah ada (`tauri-plugin-single-instance`).
- **Autostart:** saat login Windows, app dijalankan dengan `--minimized`, langsung ke tray (`tauri-plugin-autostart`).
- **Tutup jendela:** masuk ke tray (bisa dimatikan di halaman Server). Server tetap berjalan.
- **Keluar:** lewat menu tray **Keluar** atau tombol power di sidebar; server dihentikan dengan rapi.
- **Splash (khusus Android):** `Splash.svelte` tampil saat halaman dimuat, ditutup setelah animasi selesai dan
  `app.ready` (snapshot dari backend termuat), paling lama 4 detik. Android dikenali dari user agent karena
  `app.platform` baru terisi setelah snapshot. Desktop tidak memakai splash (jendela siap di bawah 1 detik).
- **WebView2:** dicek di `main()` sebelum Tauri berjalan. Kalau tidak ada, muncul `MessageBox` lalu app berhenti.
- **Pembaruan:** dicek di latar belakang (20 detik setelah start, lalu tiap 6 jam). Pasang hanya atas permintaan
  (tombol Perbarui atau `--update`). Installer NSIS berjalan pasif lalu membuka app lagi (lihat [release.md](release.md)).

## Ukuran exe

Profil rilis di `src-tauri/Cargo.toml` (`opt-level = "z"`, LTO, `panic = "abort"`, `strip`) dan dependensi
seminimal mungkin (`axum` tanpa fitur bawaan, `image` hanya PNG/JPG/BMP). UI memakai WebView2 bawaan Windows,
jadi tidak ada browser yang ikut dibundel.

Batasnya 10 MB. `tauri-plugin-updater` dipakai tanpa fitur `zip` (pembaruan memakai installer NSIS langsung).
Mode Antrean (`ureq`) dan updater (`reqwest`) masih membawa klien HTTP masing-masing; keduanya sudah berbagi
rustls + ring. Menyatukannya hanya menghemat sedikit dan mengubah jalur koneksi, jadi sengaja tidak dilakukan.
