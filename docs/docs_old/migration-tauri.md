# Rencana Migrasi PrintBridge: Java → Tauri

Tujuan: ukuran minimal (exe portable, klik 2x), UI modern, perilaku API **identik** dengan v1.2.0 sehingga aplikasi web yang sudah terhubung tidak perlu diubah.

## 1. Kondisi sekarang (hasil baca kode)

| Area | Java sekarang | Catatan penting |
|---|---|---|
| HTTP | Javalin, port dari config | `GET/POST /status`, `GET/POST /printers`, `POST /print`, `/print/raw`, `/printer/raw`, `POST /test`. CORS semua origin. Bind default Javalin = semua interface (0.0.0.0) |
| Format respons | `{success, message, data}` | Error tidak boleh membawa stacktrace |
| `/print` | JSON `{printer, data(base64), text}`; kalau bukan JSON → body dianggap byte mentah, printer dari `?printer=` | `paper` dan `copies` ada di model tapi **belum dipakai** |
| Printer | Virtual, Serial/Bluetooth (COM, 9600 8N1, timeout 2 dtk, delay 200 ms), Network (TCP :9100), USB = **Windows spooler** (`javax.print`, AUTOSENSE) | Resolusi nama: `COMx...` → serial; `a.b.c.d[:port]` → jaringan; sisanya → spooler |
| Deteksi | `SerialPort.getCommPorts()` dengan nama `COM9 (Standard Serial over Bluetooth link)` + daftar spooler | Nama default di config memakai format ini, jadi format harus dipertahankan |
| Dekorasi payload | Logo raster di depan (maks 200 px untuk 80 mm, 150 px untuk 58 mm), pulsa laci `1B 70 00 19 FA`, auto cut `1D 56 41 01` | Dikontrol config |
| Test print | Garis `*` selebar 48 (80 mm) / 32 (58 mm) kolom + nama, versi, ukuran kertas | |
| UI | Swing: Dashboard, Printer, Server, Logs, Print Text, Help + sidebar | |
| Lainnya | Tray, single-instance, autostart Windows, log | |
| Config | `config/config.json`, `application.json` | Field: `api.port`, `printer.{paperSize, autoReconnect, defaultPrinter, enableLogo, logoPath, enableCashDrawer, autoCut}` |

Jumlah kode sekarang sekitar 4.000 baris Java, dengan UI sekitar 2.000 baris. Backend yang harus ditulis ulang cukup kecil.

## 2. Arsitektur target

```
printbridge/
├─ src-tauri/
│  ├─ Cargo.toml
│  ├─ tauri.conf.json
│  └─ src/
│     ├─ main.rs            # bootstrap, plugin, tray, close-to-tray
│     ├─ config.rs          # load/save config.json (serde)
│     ├─ logger.rs          # ring buffer + event "log" ke UI
│     ├─ server/            # axum: routes.rs, dto.rs, cors.rs
│     ├─ printer/
│     │  ├─ mod.rs          # trait Printer + resolver nama
│     │  ├─ serial.rs       # serialport
│     │  ├─ network.rs      # TcpStream
│     │  ├─ spooler.rs      # Win32 RAW (EnumPrinters/WritePrinter)
│     │  ├─ virtual.rs      # kirim event preview ke UI
│     │  └─ discovery.rs    # gabungkan semua sumber → Vec<PrinterInfo>
│     ├─ escpos/            # test payload, raster logo, drawer, cut
│     ├─ queue.rs           # antrean cetak (tokio mpsc) per printer
│     └─ commands.rs        # #[tauri::command] untuk UI
└─ src/                     # frontend (Vite + TS)
```

Aturan dari `rules.md` tetap berlaku: interface printer (trait), tidak ada hardcode, REST API first (UI hanya klien), satu file satu tanggung jawab.

Backend dan UI sama-sama memakai **satu inti logika**. Command Tauri dan route HTTP memanggil fungsi service yang sama, supaya tidak ada duplikasi.

## 3. Pemetaan komponen

| Java | Rust | Risiko |
|---|---|---|
| Javalin | `axum` di runtime tokio milik Tauri, bind **127.0.0.1** | Rendah |
| Jackson | `serde` / `serde_json` | Rendah |
| `BluetoothPrinter` (jSerialComm) | `serialport` (open, set 9600 8N1, write, flush, tunda 200 ms) | Sedang: lihat §5.1 |
| `NetworkPrinter` | `std::net::TcpStream` + timeout | Rendah |
| `UsbPrinter` (spooler) | crate `windows`: `OpenPrinterW`, `StartDocPrinterW` dengan datatype `"RAW"`, `WritePrinter`, `EnumPrintersW` | **Tinggi**: lihat §5.2 |
| `EscPosImageUtil` | crate `image` (resize, threshold luminance, lalu `GS v 0`) | Sedang: output harus sama dengan Java |
| `VirtualPrinter` (dialog Swing) | emit event `virtual-print` → panel preview di UI | Rendah |
| `SingleInstanceGuard` | `tauri-plugin-single-instance` | Rendah |
| `WindowsStartupUtil` | `tauri-plugin-autostart` | Rendah |
| Tray | `tauri::tray` (fitur `tray-icon`) | Rendah |
| `Log` | `tracing` + ring buffer + event ke UI + file log | Rendah |

## 4. Frontend

Default yang disarankan: **Vite + TypeScript + Svelte** (bundle paling kecil, sintaks ringkas). Alternatif: React + Tailwind, kalau kamu lebih nyaman dengannya. Ukuran bundle frontend tidak berpengaruh besar ke exe, tapi tetap dijaga kecil.

- Halaman: Dashboard, Printer, Server, Logs, Print Text, Help. Sama seperti sekarang, dengan sidebar.
- Dark mode dulu (sesuai rules), nanti bisa tambah tema terang.
- Font Reddit Sans dibundel lokal. Tidak ada CDN, karena app harus bisa jalan offline.
- Panel "Virtual Printer Preview" menggantikan dialog Swing.
- Semua teks UI memakai Bahasa Indonesia seperti sekarang.
- Desain sebaiknya dibuat dulu sebagai mockup HTML statis. Setelah disetujui, baru dihubungkan ke backend.

## 5. Titik teknis yang perlu perhatian

### 5.1 Serial / Bluetooth
- `serialport` tidak memberi nama ramah seperti "Standard Serial over Bluetooth link" untuk port Bluetooth. Ambil dari registry (`HKLM\SYSTEM\CurrentControlSet\Enum`, `FriendlyName`) atau SetupAPI, lalu susun format `COM9 (deskripsi)` agar `defaultPrinter` lama di config tetap cocok.
- Pertahankan logika "Incoming Port tidak merespon (timeout 2 dtk)" dan pesan errornya.
- Untuk port COM bernomor ≥ 10, path-nya harus `\\.\COM10`. Crate sudah menangani ini, tapi tetap diuji.

### 5.2 USB lewat spooler (paling berisiko)
- Java memakai `DocFlavor.INPUT_STREAM.AUTOSENSE`. Di Rust, tulis langsung dengan datatype **RAW** supaya byte ESC/POS tidak diubah driver.
- Perlu diuji pada printer USB asli: ada driver yang menolak RAW atau menambah halaman kosong.
- Kalau gagal, fallback: buka printer USB langsung (`usbprint`/`rusb`), tapi hanya jika benar-benar perlu.

### 5.3 Logo
- Hasil raster harus identik dengan Java (threshold luminance 0.299/0.587/0.114, latar transparan jadi putih). Bandingkan byte output Java vs Rust dengan logo yang sama.

### 5.4 Keamanan dan browser
- Bind ke `127.0.0.1` saja. Java sekarang kemungkinan terbuka ke LAN, dan itu sebaiknya ditutup.
- Chrome modern meminta header `Access-Control-Allow-Private-Network: true` pada preflight bila web HTTPS memanggil localhost. Tambahkan di middleware CORS.
- Batasi ukuran body (misalnya 5 MB) dan beri timeout cetak.
- Opsional (sesuai Future Feature): token autentikasi dan daftar origin yang diizinkan.

### 5.5 Antrean cetak
- PRD meminta antrean, tapi kode Java mencetak sinkron. Di versi baru: satu worker per printer (mpsc), request menunggu hasilnya. Dengan begitu dua request bersamaan tidak berebut port COM.

### 5.6 Kompatibilitas config
- Baca `config/config.json` yang ada (field sama), supaya pengguna lama tidak perlu mengatur ulang.
- Lokasi config dan log: **di samping exe** (mode portable), bukan AppData.

## 6. Fase kerja

| Fase | Isi | Hasil / uji selesai |
|---|---|---|
| 0. Persiapan | Pasang Rust + Tauri CLI, buat proyek, set profil rilis | `cargo tauri dev` membuka jendela kosong |
| 1. Inti | `config`, `logger`, trait `Printer`, `escpos` (test payload, cut, drawer) | Unit test test-print payload sama byte-per-byte dengan Java |
| 2. Printer | `network`, `serial`, `spooler`, `virtual`, `discovery` | Cetak nyata ke printer Bluetooth, USB, dan LAN |
| 3. Server | `axum`, semua route lama, CORS, format respons, antrean | Skrip uji memanggil semua endpoint, hasilnya sama dengan Java |
| 4. Shell | Tray, close-to-tray, single-instance, autostart, start/stop service | Perilaku sama dengan PRD §2–4 dan §10 |
| 5. UI | Mockup disetujui → implementasi 6 halaman → hubungkan command/event | Semua fitur desktop berjalan dari UI |
| 6. Logo & polishing | Raster logo, pengaturan kertas 58/80, log page | Struk dengan logo cocok dengan Java |
| 7. Rilis | Build, ukur ukuran dan RAM, uji di Windows 10 dan 11 bersih | Memenuhi target §7 |

Estimasi kasar: fase 0–4 sekitar 1–1,5 minggu, fase 5–7 sekitar 1 minggu, dengan asumsi printer fisik tersedia untuk uji.

## 7. Target dan ukuran

| Metrik | Target (dari PRD) |
|---|---|
| Startup | < 3 dtk |
| Respons API | < 100 ms |
| RAM | < 150 MB (jendela tertutup di tray jauh di bawahnya) |
| CPU idle | < 1% |
| Ukuran exe | sekitar 3–8 MB |

Profil rilis di `Cargo.toml`:

```toml
[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
panic = "abort"
strip = true
```

Tips ukuran: matikan fitur Tauri yang tidak dipakai, pakai `default-features = false` untuk `image` (hanya `png`/`jpeg`), dan jangan tambah crate besar tanpa alasan.

## 8. Distribusi

- Utama: **exe portable** dengan WebView2 sistem (sudah ada di Windows 10/11 modern).
- Cadangan: sertakan `MicrosoftEdgeWebview2Setup.exe` (sekitar 1,8 MB) di sebelah exe, atau buat installer NSIS dengan `downloadBootstrapper`.
- Ikon dan tray memakai `icons/icon.ico` dan `tray_icon.png` yang sudah ada.

## 9. Strategi uji

1. Skrip uji kontrak API (`scratch/`): kirim request yang sama ke Java v1.2.0 dan ke Tauri, bandingkan status dan body.
2. Uji byte: payload test print, logo, dan dekorasi harus identik.
3. Uji perangkat nyata: printer Bluetooth (COM), USB (spooler), dan LAN (9100).
4. Uji web: `fetch` dari halaman HTTPS ke `http://127.0.0.1:8080` di Chrome dan Edge.
5. Uji siklus hidup: tutup ke tray, buka lagi, jalankan dua kali (single-instance), autostart setelah login.

## 10. Keputusan yang perlu kamu pilih

1. **Framework UI:** Svelte (disarankan) atau React.
2. **Fitur `/openDrawer`:** ada di PRD tapi belum ada di kode Java. Mau ikut dibuat di versi baru?
3. **Parameter `paper` dan `copies`:** belum dipakai di Java. Mau diaktifkan?
4. **Binding jaringan:** hanya `127.0.0.1` (disarankan), atau tetap terbuka ke LAN?
5. **Repo:** buat proyek Tauri di folder baru di dalam repo ini (misalnya `tauri/`), atau repo terpisah. Versi Java tetap dipertahankan sampai paritas tercapai.
