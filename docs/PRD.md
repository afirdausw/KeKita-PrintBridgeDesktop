# PRD — PrintBridge v2

## Tujuan

Aplikasi desktop Windows yang menerima perintah cetak dari aplikasi web dan meneruskannya ke printer ESC/POS
melalui USB, Bluetooth, atau LAN, **tanpa bergantung pada driver printer atau dialog cetak browser**.

Versi 2 membangun ulang v1 (Java/Swing) dengan target:

- **Ukuran minimal:** satu exe portable, tanpa JRE.
- **UI modern** dengan transisi yang halus.
- **Kompatibel penuh** dengan aplikasi web yang sudah memakai API v1.

## Pengguna

Kasir di restoran, kafe, retail, klinik, rumah sakit, dan perpustakaan, beserta developer aplikasi web POS
yang mengintegrasikannya.

## Platform

Windows 10 / 11 (64-bit) dengan WebView2.

## Kriteria sukses

Aplikasi web cukup memanggil:

```js
fetch("http://127.0.0.1:8080/print", { method: "POST", body: JSON.stringify({ text: "..." }) });
```

dan struk keluar di printer, tanpa instalasi driver khusus di browser.

## Kebutuhan fungsional & status

| # | Kebutuhan | Status v2 |
|---|---|---|
| 1 | REST API lokal: `/status`, `/printers`, `/print`, `/test`, `/openDrawer` | ✅ Selesai ([api.md](api.md)) |
| 2 | Jalankan / hentikan layanan dari UI | ✅ Selesai |
| 3 | Autostart saat login Windows (langsung ke tray) | ✅ Selesai |
| 4 | Deteksi printer USB (Spooler), Bluetooth/Serial (COM), LAN | ✅ Selesai; LAN ditambah manual (belum scan otomatis) |
| 5 | Pilih printer aktif | ✅ Selesai |
| 6 | Test print | ✅ Selesai |
| 7 | Ukuran kertas 58 / 80 mm | ✅ Selesai |
| 8 | Simpan konfigurasi otomatis | ✅ Selesai (`application.json`) |
| 9 | Tutup jendela → masuk System Tray | ✅ Selesai (bisa dimatikan) |
| 10 | Antrean cetak | ✅ Selesai (antrean per printer) |
| 11 | Halaman log: waktu, printer, status, pesan | ✅ Selesai, plus filter & ekspor |
| 12 | Logo struk: unggah, otomatis hitam-putih | ✅ Selesai |
| 13 | Laci kasir & auto cut | ✅ Selesai |
| 14 | Cetak teks bebas dari UI dengan pratinjau | ✅ Selesai |
| 15 | Virtual Printer (pratinjau tanpa kertas) | ✅ Selesai |
| 16 | Sambung ulang otomatis printer terputus | ✅ Selesai (coba ulang 2× saat gagal tersambung; tidak mengulang kiriman yang putus di tengah) |
| 17 | Menu tray Jalankan/Hentikan layanan | ✅ Selesai |
| 18 | Log tersimpan otomatis ke file harian | ✅ Selesai (`logs/`, disimpan 30 hari) |
| 19 | Peringatan jelas saat port dipakai aplikasi lain | ✅ Selesai |
| 20 | QR code & barcode (CODE128) di struk | ✅ Selesai |
| 21 | Multi printer: peran (kasir/dapur/bar) + printer cadangan | ✅ Selesai |
| 22 | Token API opsional | ✅ Selesai |

## Kebutuhan non-fungsional

| Kebutuhan | Target | Hasil v2 |
|---|---|---|
| Startup | < 3 detik | Di bawah 1 detik sampai server siap |
| Respons API | < 100 ms | `/status` beberapa ms (cetak tergantung printer) |
| Memori | < 150 MB | Sekitar 30 MB proses utama, ditambah WebView2 saat jendela dibuka |
| CPU idle | < 1% | Mendekati 0% |
| Ukuran | Di bawah 10 MB | Exe sekitar 5,3 MB sejak pembaruan otomatis (v1: jar 11 MB + JRE) |
| Keamanan | Tidak terbuka ke jaringan tanpa sengaja | Bawaan hanya 127.0.0.1 |

## Di luar cakupan v2.0

Lihat [roadmap.md](roadmap.md): cetak HTML/PDF/gambar, cetak ke banyak printer dalam satu request,
HTTPS, WebSocket/MQTT, cloud sync. (Pembaruan otomatis sudah ada sejak v2.0.3.)
