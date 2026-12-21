# REST API

PrintBridge menjalankan server HTTP lokal untuk aplikasi web. Endpoint dan format respons sama dengan versi 1 (Java),
jadi aplikasi web yang sudah terhubung tidak perlu diubah.

- **Base URL:** `http://127.0.0.1:8080` (port bisa diubah di halaman **Server**)
- **Akses:** hanya dari komputer yang sama (127.0.0.1). Bisa dibuka ke jaringan dengan mematikan opsi
  **Hanya localhost** di halaman Server.
- **CORS:** semua origin diizinkan, termasuk header Private Network Access, jadi halaman **HTTPS** bisa memanggil
  `http://127.0.0.1` dari Chrome/Edge versi baru.
- **Batas body:** 10 MB.
- **Token (opsional):** lihat [Token API](#token-api).

## Format respons

Semua endpoint membalas JSON yang sama:

```json
{ "success": true, "message": "Print success", "data": null }
```

Saat gagal, `success` bernilai `false` dan `message` berisi alasan yang bisa dibaca manusia (tanpa stacktrace).

| Kode HTTP | Arti |
|---|---|
| 200 | Berhasil |
| 400 | Request tidak valid: body kosong, JSON rusak/bukan UTF-8, tidak ada isi cetak, isi QR/barcode tidak valid |
| 401 | Token API wajib tapi tidak dikirim atau salah |
| 404 | Endpoint tidak ada |
| 500 | Gagal mencetak: printer tidak ditemukan, mati, timeout, atau peran belum diberi printer |

## Token API

Bawaan **tanpa token**, sama seperti versi 1. Kalau token diisi di halaman **Server**, setiap request
(kecuali `/status` dan preflight CORS) wajib membawanya lewat salah satu cara ini:

| Cara | Contoh |
|---|---|
| Header `Authorization` (disarankan) | `Authorization: Bearer 8kQ2...` |
| Header `X-PrintBridge-Token` | `X-PrintBridge-Token: 8kQ2...` |
| Query | `/print/raw?token=8kQ2...` (untuk klien yang tidak bisa mengatur header) |

Tanpa token yang benar, request dibalas `401` dan tercatat di Log. Token sangat disarankan kalau opsi
**Hanya localhost** dimatikan.

## Memilih printer

Field `printer` (atau query `?printer=`) menerima:

| Nilai | Jenis |
|---|---|
| `Virtual Printer (Simulasi/Preview)` | Pratinjau di layar, tanpa kertas |
| `COM9` atau `COM9 (Standard Serial over Bluetooth link)` | Serial / Bluetooth SPP, 9600 baud |
| `192.168.1.200` atau `192.168.1.200:9100` | Printer LAN (raw TCP, port bawaan 9100) |
| Nama printer Windows, mis. `POS-80C` | USB lewat Windows Spooler (mode RAW) |
| Nama **peran**, mis. `dapur` | Printer yang diatur untuk peran itu (lihat di bawah) |

Kalau `printer` kosong, dipakai **printer aktif** dari halaman Printer. Kalau itu juga kosong, dipakai Virtual Printer.

### Peran printer (multi printer)

Di halaman Printer, kartu **Peran printer** memetakan nama peran ke printer, mis.:

| Peran | Printer utama | Cadangan |
|---|---|---|
| `kasir` | `COM9` | — |
| `dapur` | `192.168.1.50:9100` | `COM5` |

Aplikasi web cukup mengirim `"printer": "dapur"`, tanpa perlu tahu printer fisiknya. Nama peran tidak membedakan
huruf besar/kecil.

Kalau printer utama **gagal tersambung** (mati, kabel/Bluetooth putus) dan belum ada yang tercetak, struk otomatis
dialihkan ke **printer cadangan**. Kalau kiriman putus di tengah jalan, struk **tidak** dialihkan supaya tidak
tercetak dua kali. Peran tanpa printer utama dibalas `500`.

Setiap cetakan otomatis ditambah **logo** (di awal), **pulsa laci kasir**, dan **potong kertas** (di akhir)
sesuai pengaturan di halaman Printer, kecuali `/openDrawer`.

Tugas ke printer yang sama diproses **bergantian (antrean)**, jadi dua request bersamaan tidak berebut port.

---

## `GET|POST /status`

Cek apakah PrintBridge berjalan.

```json
{
  "success": true,
  "message": "PrintBridge is running",
  "data": { "application": "PrintBridge", "version": "2.0.0" }
}
```

## `GET|POST /printers`

Daftar printer yang terdeteksi. `default: true` menandai printer aktif.

```json
{
  "success": true,
  "message": "Printer list",
  "data": [
    { "name": "Virtual Printer (Simulasi/Preview)", "type": "virtual", "detail": "Pratinjau di layar, tanpa kertas", "default": false },
    { "name": "COM9 (Standard Serial over Bluetooth link)", "type": "bluetooth", "detail": "Bluetooth SPP · 9600 baud", "default": true },
    { "name": "POS-80C", "type": "usb", "detail": "Windows Spooler · RAW", "default": false },
    { "name": "192.168.1.200:9100", "type": "lan", "detail": "Jaringan · TCP 9100", "default": false }
  ]
}
```

`type`: `virtual` | `bluetooth` | `serial` | `usb` | `lan`. Field `type` dan `detail` baru di versi 2.

## `POST /print`

Alias: `/print/raw`, `/printer/raw`.

### A. JSON

```json
{
  "printer": "kasir",
  "text": "Halo dari web!",
  "qr": "https://toko.id/struk/INV-001",
  "barcode": "INV-001",
  "paper": "80",
  "copies": 1
}
```

| Field | Wajib | Keterangan |
|---|---|---|
| `text` | salah satu | Teks biasa. Otomatis diawali `ESC @` dan diakhiri 2 baris kosong (lihat catatan auto cut di bawah). |
| `data` | salah satu | Byte ESC/POS dalam **Base64** (untuk struk yang dirakit sendiri). Kalau bukan Base64 valid, dicetak sebagai teks. |
| `qr` | salah satu | Isi **QR code** (link struk digital, QRIS, dan sebagainya), maks. 1000 karakter. Dicetak di bawah teks, rata tengah. |
| `barcode` | salah satu | Isi **barcode CODE128**, maks. 40 karakter ASCII (huruf, angka, simbol). Dicetak di bawah QR, dengan teksnya. |
| `printer` | tidak | Nama printer atau nama peran. Lihat [Memilih printer](#memilih-printer). |
| `paper` | tidak | `"58"` / `"80"` (string atau angka). Menentukan lebar logo dan ukuran QR. Bawaan: pengaturan aplikasi. |
| `copies` | tidak | 1–10, bawaan 1. |

Minimal salah satu dari `text`, `data`, `qr`, atau `barcode` harus diisi; boleh dikombinasikan.
Urutan cetak: logo → `data`/`text` → QR → barcode → laci kasir → potong kertas.

**Auto cut:** kalau aktif, baris kosong di akhir cetakan (termasuk di akhir `data`) dibuang dan diganti jarak
**Jarak sebelum potong** dari halaman Printer (0–8 baris, bawaan 4), supaya panjang potongan konsisten.
Tanpa auto cut, cetakan dikirim apa adanya. Byte mentah (bagian B) tidak pernah diubah.

QR memakai perintah `GS ( k` (model 2). Hampir semua printer thermal modern mendukungnya; printer yang sangat lama
mungkin mencetak karakter acak. Cek dulu dengan Virtual Printer, lalu printer sungguhan.

Respons: `200 { "success": true, "message": "Print success" }`.
JSON tanpa isi cetak, JSON rusak (termasuk yang tidak dikirim sebagai UTF-8), atau QR/barcode yang tidak valid
dibalas `400` dan **tidak** dicetak.

### B. Byte mentah

Kirim byte ESC/POS apa adanya sebagai body, printer lewat query:

```js
await fetch("http://127.0.0.1:8080/print/raw?printer=COM9", { method: "POST", body: escposBytes });
```

Respons: `200 { "success": true, "message": "Direct raw print success" }`.

## `POST /receipt`

Alias: `/print/receipt`. Kirim **data transaksi** (bill, tiket dapur, atau laporan shift), PrintBridge yang merakit
struknya sesuai template, bahasa, dan header/footer di pengaturan. Mendukung `printer`, `copies`, dan `job_id`
untuk mencegah struk tercetak dua kali.

```js
await fetch("http://127.0.0.1:8080/receipt", {
  method: "POST",
  headers: { "Content-Type": "application/json" },
  body: JSON.stringify({ tipe: "bill", job_id: "trx-250823001", data: { invoice: "250823001", total_harus_dibayar: 33000 },
    items: [{ nama_produk: "Cappucino", jumlah_produk: 1, subtotal: 33000 }] }),
});
```

Respons: `200 { "success": true, "message": "Print success", "data": { "duplicate": false } }`.
Kontrak lengkap (semua field, contoh hasil cetak, dan Mode Antrean): **[receipt-json.md](receipt-json.md)**.

## `POST /test`

Cetak struk uji. Printer dari body `{ "printer": "..." }` atau `?printer=`; boleh kosong.

```
************************************************
                   PRINT TEST
                  PrintBridge
                 Version: 2.0.0
               Paper Size: 80 mm
                   Status: OK
************************************************
```

Respons: `200 { "success": true, "message": "Test print success" }`.

## `POST /openDrawer`

Buka laci kasir (`ESC p 0 25 250`) tanpa mencetak apa pun. Printer dari body atau query, sama seperti `/test`.

Respons: `200 { "success": true, "message": "Drawer opened" }`.

---

## Contoh lengkap

```js
const BRIDGE = "http://127.0.0.1:8080";
const TOKEN = ""; // isi kalau token API diaktifkan di halaman Server

async function cetakStruk(teks, { printer = "kasir", qr, barcode } = {}) {
  const res = await fetch(`${BRIDGE}/print`, {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      ...(TOKEN && { Authorization: `Bearer ${TOKEN}` }),
    },
    body: JSON.stringify({ printer, text: teks, qr, barcode }),
  });
  const json = await res.json();
  if (!json.success) throw new Error(json.message);
}

// Struk kasir dengan QR link struk digital, dan pesanan ke dapur
await cetakStruk("TOTAL 48.000", { qr: "https://toko.id/s/INV-001", barcode: "INV-001" });
await cetakStruk("Meja 5: 2x Kopi Susu", { printer: "dapur" });

// Cek dulu apakah PrintBridge berjalan
const ok = await fetch(`${BRIDGE}/status`).then((r) => r.ok).catch(() => false);
if (!ok) alert("PrintBridge belum berjalan di komputer ini.");
```

## Perbedaan dengan versi 1

| | Versi 1 (Java) | Versi 2 |
|---|---|---|
| Akses jaringan | Terbuka ke LAN | Hanya 127.0.0.1 (bisa dibuka) |
| `/openDrawer` | Belum ada | Ada |
| `copies`, `paper` | Diabaikan | Dipakai |
| JSON tanpa `text`/`data`, atau JSON rusak | Tercetak sebagai teks JSON | Ditolak `400` |
| `/printers` | `name`, `default` | Ditambah `type`, `detail` |
| Printer bernama "Com…" (mis. "Company PC") | Salah dianggap port COM | Diperbaiki |
| QR code & barcode | Belum ada | Field `qr`, `barcode` |
| Multi printer | Satu printer aktif | Peran printer + cadangan |
| Token API | Belum ada | Opsional (`401` kalau salah) |
