# Changelog

Format mengikuti [Keep a Changelog](https://keepachangelog.com/id-ID/1.1.0/).
Riwayat versi 1.x lengkap ada di [docs_old/changelog.md](docs_old/changelog.md).

## [2.0.0] — belum dirilis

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
