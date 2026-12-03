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
│     ├─ motion.ts             Transisi halaman & dialog
│     ├─ styles/app.css        Token warna, kurva gerak, gaya dasar
│     ├─ components/           TitleBar, Sidebar, Switch, Segmented, LogoCard, Receipt, Toasts, ...
│     └─ views/                Dashboard, Printers, PrintText, Server, Logs, Help
├─ static/                     Font Reddit Sans, favicon
├─ src-tauri/                  Backend Rust
│  ├─ tauri.conf.json          Jendela (tanpa bingkai Windows), ikon, bundle
│  ├─ capabilities/            Izin API jendela untuk UI
│  └─ src/
│     ├─ lib.rs                Bootstrap: plugin, tray, tutup-ke-tray, daftar command
│     ├─ config.rs             application.json (format sama dengan v1)
│     ├─ state.rs              State bersama: config, log, statistik, kunci antrean per printer
│     ├─ server.rs             REST API + CORS
│     ├─ service.rs            Logika cetak: pilih printer, rakit byte, antre, kirim, catat
│     ├─ commands.rs           Command untuk UI
│     ├─ escpos.rs             Byte ESC/POS: test print, teks, logo raster, laci, potong
│     ├─ logo.rs               Unggah logo → hitam-putih → simpan
│     ├─ logger.rs             Log di memori + ekspor ke file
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
2. `service.rs` menentukan nama printer: dari request → printer aktif di config → Virtual Printer.
3. `printer::resolve()` memilih jenis printer dari nama:
   Virtual → `COM<angka>` (serial/Bluetooth) → `ip[:port]` (LAN) → selain itu Windows Spooler.
4. Byte ditambah logo / laci / potong kertas (`escpos::decorate`) sesuai pengaturan.
5. Kunci per printer diambil (antrean), lalu data dikirim di thread terpisah (`spawn_blocking`)
   supaya server tetap responsif.
6. Hasil dicatat ke log dan statistik, lalu dikirim ke UI sebagai event. Untuk Virtual Printer, teks struk
   dikirim lewat event `virtual-print` dan ditampilkan sebagai pratinjau.

## Event backend → UI

| Event | Isi | Dipakai untuk |
|---|---|---|
| `log` | `{ id, time, printer, status, message }` | Halaman Log, aktivitas terbaru |
| `stats` | `{ jobs, queue, successRate }` | Angka di Dashboard |
| `service` | `{ running, apiUrl }` | Status Berjalan/Berhenti |
| `virtual-print` | teks struk | Dialog pratinjau Virtual Printer |

## Command UI → backend

`get_snapshot`, `list_printers`, `update_settings`, `set_autostart`, `start_service`, `stop_service`,
`test_print`, `print_text`, `clear_logs`, `export_logs`, `get_logo`, `upload_logo`, `delete_logo`.

Pengaturan disimpan otomatis: UI memanggil `update_settings` sekitar 0,45 detik setelah ada perubahan.
Kalau port atau opsi "Hanya localhost" berubah saat server berjalan, server dijalankan ulang.

## File di samping exe (mode portable)

| File | Isi |
|---|---|
| `application.json` | Semua pengaturan (dibuat otomatis kalau belum ada; file rusak tidak ditimpa) |
| `config/logo.png` | Logo hitam-putih hasil unggah |
| `logs/printbridge-*.txt` | Hasil ekspor log |

Contoh `application.json`:

```json
{
  "application": { "name": "PrintBridge", "version": "2.0.0" },
  "api": { "port": 8080, "localhostOnly": true },
  "printer": {
    "paperSize": 80,
    "autoReconnect": false,
    "defaultPrinter": "COM9 (Standard Serial over Bluetooth link)",
    "enableLogo": true,
    "logoPath": "config/logo.png",
    "enableCashDrawer": false,
    "autoCut": true,
    "networkPrinters": ["192.168.1.200:9100"]
  },
  "ui": { "closeToTray": true }
}
```

`localhostOnly`, `networkPrinters`, dan `ui` baru di versi 2; file `application.json` dari versi 1 tetap terbaca.

## Siklus hidup aplikasi

- **Single instance:** membuka exe lagi hanya memunculkan jendela yang sudah ada (`tauri-plugin-single-instance`).
- **Autostart:** saat login Windows, app dijalankan dengan `--minimized`, langsung ke tray (`tauri-plugin-autostart`).
- **Tutup jendela:** masuk ke tray (bisa dimatikan di halaman Server). Server tetap berjalan.
- **Keluar:** lewat menu tray **Keluar**; server dihentikan dengan rapi.

## Ukuran exe

Profil rilis di `src-tauri/Cargo.toml` (`opt-level = "z"`, LTO, `panic = "abort"`, `strip`) dan dependensi
seminimal mungkin (`axum` tanpa fitur bawaan, `image` hanya PNG/JPG/BMP). UI memakai WebView2 bawaan Windows,
jadi tidak ada browser yang ikut dibundel.
