# Roadmap

Urutan berdasarkan dampak ke pengguna kasir.

## Wajib sebelum dipakai di toko (v2.0)

- [ ] **Uji dengan printer sungguhan:** Bluetooth, USB (Spooler RAW), dan LAN. Sejauh ini baru teruji lewat
      Virtual Printer dan API.
- [ ] **Uji logo tercetak** dan bandingkan hasilnya dengan v1.
- [ ] **Uji tray & autostart** di PC kasir (login ulang Windows).
- [ ] **Sambung ulang otomatis:** saklarnya sudah ada di UI tapi belum berfungsi. Pilihannya: implementasikan
      (coba ulang sekali kalau port Bluetooth gagal dibuka), atau sembunyikan saklarnya dulu.

## Penyempurnaan (v2.1)

- [ ] **Menu tray Jalankan/Hentikan layanan.** v1 punya; v2 baru punya Buka & Keluar.
- [ ] **Hapus printer LAN** dari daftar (sekarang hanya bisa menambah).
- [ ] **Scan printer LAN otomatis** (cari port 9100 di subnet).
- [ ] **Log tersimpan ke file** secara otomatis (sekarang di memori, bisa diekspor manual).
- [ ] **Notifikasi saat port 8080 dipakai aplikasi lain** (sekarang hanya tercatat di log).
- [ ] **Cek WebView2** saat start; tampilkan pesan + tautan unduh kalau belum ada.
- [ ] **Code signing** exe supaya tidak muncul peringatan SmartScreen.

## Fitur baru (v2.x)

- [ ] **QR code & barcode** (`GS ( k`, `GS k`) dari field JSON, mis. `{ "qr": "..." }`.
- [ ] **Cetak gambar** (Base64/URL) dan **PDF/HTML** (render ke raster).
- [ ] **Multi printer & grup:** kasir, dapur, bar; dengan printer cadangan kalau satu mati.
- [ ] **Token autentikasi** untuk API (penting kalau opsi "Hanya localhost" dimatikan).
- [ ] **Auto update** dari GitHub Releases (`tauri-plugin-updater`).
- [ ] **Installer NSIS** sebagai opsi distribusi selain exe portable.

## Jangka panjang

- [ ] **Windows Service** sejati (berjalan tanpa login pengguna).
- [ ] **WebSocket / MQTT** untuk cetak real-time dari aplikasi cloud.
- [ ] **HTTPS** lokal.
