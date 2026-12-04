# Roadmap

Urutan berdasarkan dampak ke pengguna kasir.

## Wajib sebelum dipakai di toko (v2.0)

- [ ] **Uji dengan printer sungguhan:** Bluetooth, USB (Spooler RAW), dan LAN. Sejauh ini baru teruji lewat
      Virtual Printer dan API.
- [ ] **Uji logo tercetak** dan bandingkan hasilnya dengan v1.
- [ ] **Uji tray & autostart** di PC kasir (login ulang Windows).
- [x] **Sambung ulang otomatis:** coba ulang 2× (jeda 1,5 detik) saat printer gagal tersambung.

## Penyempurnaan (v2.1)

- [x] **Menu tray Jalankan/Hentikan layanan**, tooltip tray ikut menampilkan status.
- [x] **Hapus printer LAN** dari daftar.
- [ ] **Scan printer LAN otomatis** (cari port 9100 di subnet).
- [x] **Log tersimpan ke file** harian secara otomatis (`logs/printbridge-YYYY-MM-DD.log`, 30 hari).
- [x] **Peringatan saat port dipakai aplikasi lain**, dengan tombol Coba lagi / Ganti port.
- [ ] **Cek WebView2** saat start; tampilkan pesan + tautan unduh kalau belum ada.
- [ ] **Code signing** exe supaya tidak muncul peringatan SmartScreen.

## Fitur baru (v2.x)

- [x] **QR code & barcode** (`GS ( k`, `GS k`) lewat field `qr` dan `barcode`.
- [ ] **Cetak gambar** (Base64/URL) dan **PDF/HTML** (render ke raster).
- [x] **Multi printer:** peran (kasir, dapur, bar, …) dengan printer cadangan kalau printer utama mati.
- [ ] **Cetak ke banyak printer sekaligus** dalam satu request (mis. kasir + dapur), dan pratinjau QR asli di
      Virtual Printer (sekarang masih penanda teks).
- [x] **Token autentikasi** API (opsional).
- [ ] **Auto update** dari GitHub Releases (`tauri-plugin-updater`).
- [ ] **Installer NSIS** sebagai opsi distribusi selain exe portable.

## Jangka panjang

- [ ] **Windows Service** sejati (berjalan tanpa login pengguna).
- [ ] **WebSocket / MQTT** untuk cetak real-time dari aplikasi cloud.
- [ ] **HTTPS** lokal.
