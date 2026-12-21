# Roadmap

Urutan berdasarkan dampak ke pengguna kasir. Versi sekarang: **2.0.5** (desktop Windows + Android).

## Sudah ada di v2.0.x

- [x] **Uji di printer sungguhan:** exe dipakai harian; laci kasir dan auto cut teruji di printer klien.
- [x] **Sambung ulang otomatis:** coba ulang 2× (jeda 1,5 detik) saat printer gagal tersambung.
- [x] **Menu tray** Jalankan/Hentikan layanan, tooltip tray menampilkan status.
- [x] **Printer LAN** tambah/hapus dari daftar.
- [x] **Log harian otomatis** (`logs/printbridge-YYYY-MM-DD.log`, 30 hari).
- [x] **Peringatan port dipakai** aplikasi lain, dengan tombol Coba lagi / Ganti port.
- [x] **QR code & barcode** (`GS ( k`, `GS k`) lewat field `qr` dan `barcode`.
- [x] **Peran printer** (kasir, dapur, bar, …) dengan printer cadangan.
- [x] **Token API** opsional.
- [x] **PrintBridge Android** (build Tauri yang sama): Bluetooth, autostart saat HP menyala, migrasi pengaturan
      dari aplikasi Android lama (Java). *(v2.0.2)*
- [x] **Struk dari JSON** (`POST /receipt`): struk bill dirakit PrintBridge dari data transaksi. *(v2.0.2)*
- [x] **Mode Antrean:** ambil job cetak dari server aplikasi web (`print_queue`), cetak, tandai selesai. *(v2.0.2)*
- [x] **Printer Wi-Fi:** perangkat ini menerima kiriman raw TCP port 9100 dari perangkat lain dan meneruskannya
      ke printernya sendiri. *(v2.0.2)*
- [x] **Aktivasi kode akses klien:** nama klien, URL antrean, header/footer, dan logo struk diisi otomatis. *(v2.0.2)*
- [x] **Anti cetak dobel:** job yang sudah tercetak diingat (`printed-jobs.json`). *(v2.0.2)*

## v2.0.3 (dirilis 2026-12-08)

- [x] **Pembaruan otomatis** dari GitHub Releases (`tauri-plugin-updater`): banner + tombol "Perbarui",
      tanda tangan dicek, `--update` untuk tanpa UI.
- [x] **Installer NSIS** per pengguna (tanpa hak admin) sebagai cara pasang utama; exe portable tetap ada.
- [x] **Cek WebView2** saat exe portable dibuka: pesan + tawaran membuka halaman unduhan.
- [x] **Pembaruan dari dalam aplikasi untuk Android**: APK dari rilis yang sama, tanda tangan dicek.
- [x] **Identifier & publisher** disamakan dengan package Java/Android (`devyana.kekita.printbridge`, Devyana).
- [x] **Uji pembaruan Android** di emulator (Android 15, build `.dev`): banner, unduh + cek tanda tangan, izin
      "Instal aplikasi tidak dikenal", layar pemasangan, data tetap ada.
- [x] **Kunci tanda tangan pembaruan** dibuat & `pubkey` diisi (lihat [release.md](release.md)), lalu v2.0.3 dirilis
      di GitHub Releases.

## v2.0.4 (dirilis 2026-12-10)

- [x] **Splash saat aplikasi dibuka (khusus Android):** logo beranimasi + struk keluar; splash sistem Android 12+
      tanpa ikon. Desktop sengaja tanpa splash.
- [x] **Perkecil exe:** updater tanpa fitur `zip`, 5,43 → 5,32 MB. Batas ukuran dilonggarkan menjadi 10 MB; menyatukan
      klien HTTP `ureq`/`reqwest` tidak dilanjutkan (hemat kecil, berisiko).
- [x] **Pratinjau QR asli** di Virtual Printer, Cetak Teks, dan pratinjau struk (dulu penanda teks `[QR: …]`).
      Barcode masih berupa penanda `[BARCODE: …]`.
- [ ] **Uji pembaruan otomatis dari rilis sungguhan** (2.0.3 → 2.0.4):
  - Windows: banner muncul, installer terunduh & tanda tangan lolos, app terbuka lagi dengan versi baru, pengaturan tetap.
  - Android (MI 5X, Samsung A55, tablet klien): APK terunduh & tanda tangan lolos, izin "Instal aplikasi tidak dikenal",
    layar pemasangan, data tetap ada; dengan izin "Tampil di atas aplikasi lain" aktif, app terbuka sendiri setelah
    diperbarui.

## v2.0.5 (dirilis 2026-12-21)

- [x] **Jarak sebelum potong (auto cut) bisa diatur:** 0 · 2 · 4 · 6 · 8 baris, satu pengaturan per perangkat.
- [ ] **Uji di printer klien:** Test Print dengan 0, 4, dan 8 baris di printer yang potongannya terlalu pendek/panjang.

## Berikutnya

- [ ] **Cetak ke banyak printer sekaligus** dalam satu request (mis. `"printer": ["kasir", "dapur"]`).
- [ ] **Cetak gambar** (Base64/URL); PDF/HTML (render ke raster) belakangan.
- [x] **Dokumentasi [`receipt-json.md`](receipt-json.md)**: kontrak `POST /receipt` (bill, order, recap) dan Mode Antrean,
      ditautkan dari `api.md`.
- [ ] **Changelog v2.0.1–2.0.2** (sekarang hanya ringkasan satu paragraf).
- [ ] **Uji tray & autostart** setelah login ulang Windows di PC kasir.
- [ ] **Scan printer LAN otomatis** (cari port 9100 di subnet).

## Perlu keputusan

- [ ] **Code signing** exe supaya tidak muncul peringatan SmartScreen (butuh sertifikat berbayar).

## Jangka panjang

- [ ] **Windows Service** sejati (berjalan tanpa login pengguna).
- [ ] **WebSocket / MQTT** untuk cetak real-time dari aplikasi cloud.
- [ ] **HTTPS** lokal (belum perlu: Chrome mengizinkan `http://127.0.0.1` dari halaman HTTPS).
