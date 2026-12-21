# Changelog

Format mengikuti [Keep a Changelog](https://keepachangelog.com/id-ID/1.1.0/).
Riwayat versi 1.x lengkap ada di [docs_old/changelog.md](docs_old/changelog.md).

## [2.0.5] — 2026-12-21

### Ditambahkan

- **Jarak sebelum potong (auto cut) bisa diatur:** pilihan 0 · 2 · 4 · 6 · 8 baris kosong (≈ 4 mm per baris) di
  halaman **Printer**, muncul saat Auto cut aktif. Bawaan 4, sama dengan struk JSON sebelumnya. Berguna karena jarak
  kepala cetak ke pisau berbeda antar model printer (ada klien yang potongannya terlalu pendek, ada yang terlalu panjang).

### Diubah

- Saat Auto cut aktif, baris kosong di akhir cetakan diganti jarak dari pengaturan, jadi panjang potongan sama untuk
  struk JSON, Cetak Teks, test print, dan `POST /print` (JSON). Cetak Teks dan test print kini sedikit lebih panjang
  dengan nilai bawaan (dulu 2 dan 3 baris). `/print` byte mentah dan Printer Wi-Fi tidak berubah.

## [2.0.4] — 2026-12-10

### Ditambahkan

- **Splash saat aplikasi dibuka (Android):**
  - logo muncul, ikon printer tergambar bertahap, lalu secarik struk keluar dari bawah logo,
  - ditutup setelah animasi selesai **dan** data awal termuat (paling lama 4 detik),
  - tanpa gerak kalau sistem diatur "kurangi animasi",
  - desktop tidak memakai splash: jendela sudah siap di bawah 1 detik dan biasanya berjalan di tray.
- **Android 12+:** splash bawaan sistem hanya menampilkan warna latar (tanpa ikon), supaya tidak ada dua logo
  berturut-turut sebelum splash aplikasi.
- **Pratinjau QR asli:** penanda `[QR: …]` di pratinjau struk (Virtual Printer, Cetak Teks, halaman Struk) kini
  tampil sebagai QR code yang bisa dipindai, dengan ukuran mendekati hasil cetak (koreksi error M, UTF-8).
  Memakai paket `qrcode-generator`. Barcode masih berupa penanda teks.

### Diubah

- Exe portable sedikit lebih kecil (sekitar 5,3 MB): updater tidak lagi membawa dukungan arsip `.zip` yang tidak
  dipakai.

## [2.0.3] — 2026-12-08

### Ditambahkan

- **Pembaruan dari dalam aplikasi untuk Android:**
  - membaca `latest.json` yang sama dengan desktop dan mengunduh APK,
  - **memeriksa tanda tangannya dengan kunci yang sama**, lalu membuka layar pemasangan Android,
  - Android juga menolak APK yang ditandatangani keystore lain,
  - pertama kali, PrintBridge membuka pengaturan izin "Instal aplikasi tidak dikenal".
- **Pembaruan otomatis (desktop)** dari GitHub Releases:
  - dicek 20 detik setelah dibuka lalu tiap 6 jam,
  - banner **"Versi … tersedia"** di Dashboard, dan tombol **Cek pembaruan / Perbarui** di Bantuan → Tentang,
  - installer diunduh dan **tanda tangannya dicek** (installer palsu ditolak), layanan berhenti beberapa detik,
    lalu PrintBridge terbuka lagi otomatis,
  - pengaturan, logo, dan log tetap aman,
  - `PrintBridge.exe --update` untuk memperbarui tanpa UI (IT / Task Scheduler).
- **Installer Windows (NSIS):**
  - dipasang per pengguna tanpa hak admin, dengan shortcut Start Menu dan Desktop,
  - memasang WebView2 otomatis kalau belum ada.
- **Cek WebView2 saat exe portable dibuka:** kalau belum terpasang, muncul pesan dengan tawaran membuka halaman
  unduhan resmi Microsoft, bukan tertutup tanpa pesan.
- **`build.ps1`** sekarang membuat semua berkas rilis di `dist\release-v<versi>\`:
  - installer + exe portable Windows,
  - APK Android,
  - satu `latest.json` untuk kedua platform.

### Diubah

- **Identifier desktop** diganti dari `id.robotku.printbridge` menjadi `devyana.kekita.printbridge` (sama dengan
  package Java dan Android). **Publisher** menjadi "Devyana".

- Ukuran exe portable sekitar 5,4 MB (klien HTTP + pemeriksa tanda tangan untuk pembaruan); installer 2,3 MB.

## [2.0.2]

Versi Android, struk dari JSON (`POST /receipt`), Mode Antrean, Printer Wi-Fi, aktivasi kode akses klien, dan anti
cetak dobel. Rincian per fitur ada di [roadmap.md](roadmap.md).

## [2.0.0]

Dibangun ulang dari nol dengan **Tauri 2 (Rust) + Svelte 5**, menggantikan Java/Swing.

### Ditambahkan

- **Satu exe portable sekitar 3,7 MB**, tanpa JRE (v1: jar 11 MB + JRE). RAM sekitar 30 MB.
- **UI baru:**
  - mode gelap, jendela tanpa bingkai Windows, sidebar dengan indikator yang meluncur,
  - transisi halaman searah navigasi, angka yang berhitung, notifikasi bertumpuk,
  - pratinjau struk sesuai lebar kertas (48/32 kolom).
- **`POST /openDrawer`** untuk membuka laci kasir tanpa mencetak.
- **Antrean per printer:** request bersamaan ke printer yang sama diproses bergantian.
- **Printer LAN** bisa ditambahkan dari UI (`ip[:port]`).
- **Logo:**
  - unggah dengan pilih file atau seret-lepas,
  - otomatis hitam-putih,
  - pratinjau di atas latar warna kertas.
- **Log:**
  - filter Berhasil/Gagal/Info dan ekspor ke file,
  - tersimpan otomatis ke `logs/printbridge-YYYY-MM-DD.log` (disimpan 30 hari),
  - tombol **Buka folder** di halaman Log.
- **Sambung ulang otomatis:** coba ulang 2× (jeda 1,5 detik) kalau printer gagal tersambung. Kiriman yang putus
  di tengah tidak diulang, supaya struk tidak tercetak dua kali.
- **Menu tray Jalankan/Hentikan layanan.** Tooltip tray menampilkan status (Berjalan / Berhenti / Gagal).
- **Hapus printer LAN** dari daftar (ikon tempat sampah muncul saat baris disorot).
- **Peringatan saat port dipakai aplikasi lain** di Dashboard dan Server, dengan tombol Coba lagi / Ganti port.
- **QR code & barcode:**
  - field `qr` (maks. 1000 karakter) dan `barcode` (CODE128, maks. 40 karakter ASCII) di `/print`,
  - juga bisa diisi dari halaman Cetak Teks,
  - tampil sebagai `[QR: …]` / `[BARCODE: …]` di pratinjau Virtual Printer.
- **Peran printer (multi printer):**
  - petakan nama peran (kasir, dapur, bar, …) ke printer utama + cadangan,
  - request cukup mengirim `"printer": "dapur"`,
  - kalau printer utama gagal tersambung, struk dialihkan ke cadangan.
- **Tombol power** di status sidebar: setelah konfirmasi, layanan dihentikan dan aplikasi ditutup sepenuhnya.
- **Kartu Tentang** di halaman Bantuan (pembuat dan tautan GitHub).
- **Ikon aplikasi baru** (exe, taskbar, tray) sama dengan logo di sidebar, tanpa shadow; sumbernya
  `src-tauri/icons/app-icon.svg`.
- **Token API opsional:**
  - lewat header `Authorization: Bearer`, `X-PrintBridge-Token`, atau `?token=`,
  - request tanpa token dibalas `401` dan tercatat di Log,
  - `/status` tetap terbuka,
  - halaman Server memperingatkan kalau server terbuka ke jaringan tanpa token.
- **Pratinjau Virtual Printer** tanpa karakter sampah dari perintah ESC/POS.
- **Header Private Network Access** pada CORS supaya halaman HTTPS bisa memanggil API lokal di Chrome/Edge baru.
- **Opsi:** "Hanya localhost" dan "Tutup ke System Tray".
- **`build.ps1`** untuk build exe ke `dist\`.

### Diubah

- **Server hanya mendengarkan 127.0.0.1** secara bawaan (v1 terbuka ke seluruh jaringan).
- **`paper` dan `copies`** pada `/print` sekarang dipakai (`copies` 1–10).
- **JSON tanpa `text`/`data`** dibalas `400`, tidak lagi tercetak sebagai teks JSON.
- **`/printers`** menambah field `type` dan `detail`. Field lama (`name`, `default`) tetap ada.
- **Label Dashboard** "Cetakan hari ini" menjadi "Cetakan sesi ini" (dihitung sejak app dibuka).

### Diperbaiki

- Printer Windows yang namanya diawali "Com" (mis. "Company PC") tidak lagi salah dianggap port COM.
- `application.json` yang disimpan dengan BOM UTF-8 (Notepad/PowerShell) sekarang terbaca. Sebelumnya semua
  pengaturan diam-diam kembali ke bawaan.
- Body `/print` yang diawali `{` tapi bukan JSON valid (mis. dikirim bukan sebagai UTF-8) sekarang ditolak `400`.
  Sebelumnya dianggap byte mentah dan teks JSON-nya ikut tercetak di kertas.

### Dihapus

- Seluruh kode Java (Maven, Swing/FlatLaf, Javalin, jSerialComm). Masih tersedia di branch `main`.
- `docs/build.bat` (jpackage). Diganti `build.ps1`.
