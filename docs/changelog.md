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
- **Log:** filter Berhasil/Gagal/Info dan ekspor ke file `logs/`.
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

### Dihapus

- Seluruh kode Java (Maven, Swing/FlatLaf, Javalin, jSerialComm). Masih tersedia di branch `main`.
- `docs/build.bat` (jpackage). Diganti `build.ps1`.
