# REST API

PrintBridge menjalankan server HTTP lokal untuk aplikasi web. Endpoint dan format respons sama dengan versi 1 (Java),
jadi aplikasi web yang sudah terhubung tidak perlu diubah.

- **Base URL:** `http://127.0.0.1:8080` (port bisa diubah di halaman **Server**)
- **Akses:** hanya dari komputer yang sama (127.0.0.1). Bisa dibuka ke jaringan dengan mematikan opsi
  **Hanya localhost** di halaman Server.
- **CORS:** semua origin diizinkan, termasuk header Private Network Access, jadi halaman **HTTPS** bisa memanggil
  `http://127.0.0.1` dari Chrome/Edge versi baru.
- **Batas body:** 10 MB.

## Format respons

Semua endpoint membalas JSON yang sama:

```json
{ "success": true, "message": "Print success", "data": null }
```

Saat gagal, `success` bernilai `false` dan `message` berisi alasan yang bisa dibaca manusia (tanpa stacktrace).

| Kode HTTP | Arti |
|---|---|
| 200 | Berhasil |
| 400 | Request tidak valid (mis. body kosong, tidak ada `data`/`text`) |
| 404 | Endpoint tidak ada |
| 500 | Gagal mencetak (printer tidak ditemukan, mati, timeout, dan sebagainya) |

## Memilih printer

Field `printer` (atau query `?printer=`) menerima:

| Nilai | Jenis |
|---|---|
| `Virtual Printer (Simulasi/Preview)` | Pratinjau di layar, tanpa kertas |
| `COM9` atau `COM9 (Standard Serial over Bluetooth link)` | Serial / Bluetooth SPP, 9600 baud |
| `192.168.1.200` atau `192.168.1.200:9100` | Printer LAN (raw TCP, port bawaan 9100) |
| Nama printer Windows, mis. `POS-80C` | USB lewat Windows Spooler (mode RAW) |

Kalau `printer` kosong, dipakai **printer aktif** dari halaman Printer. Kalau itu juga kosong, dipakai Virtual Printer.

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
  "printer": "COM9",
  "text": "Halo dari web!",
  "paper": "80",
  "copies": 1
}
```

| Field | Wajib | Keterangan |
|---|---|---|
| `text` | salah satu | Teks biasa. Otomatis diawali `ESC @` dan diakhiri 2 baris kosong. |
| `data` | salah satu | Byte ESC/POS dalam **Base64** (untuk struk yang dirakit sendiri). Kalau bukan Base64 valid, dicetak sebagai teks. |
| `printer` | tidak | Lihat [Memilih printer](#memilih-printer). |
| `paper` | tidak | `"58"` / `"80"` (string atau angka). Menentukan lebar logo. Bawaan: pengaturan aplikasi. |
| `copies` | tidak | 1–10, bawaan 1. |

Respons: `200 { "success": true, "message": "Print success" }`.
JSON tanpa `text`/`data` dibalas `400`.

### B. Byte mentah

Kirim byte ESC/POS apa adanya sebagai body, printer lewat query:

```js
await fetch("http://127.0.0.1:8080/print/raw?printer=COM9", { method: "POST", body: escposBytes });
```

Respons: `200 { "success": true, "message": "Direct raw print success" }`.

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

async function cetakStruk(teks) {
  const res = await fetch(`${BRIDGE}/print`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ text: teks }),
  });
  const json = await res.json();
  if (!json.success) throw new Error(json.message);
}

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
| JSON tanpa `text`/`data` | Tercetak sebagai teks JSON | Ditolak `400` |
| `/printers` | `name`, `default` | Ditambah `type`, `detail` |
| Printer bernama "Com…" (mis. "Company PC") | Salah dianggap port COM | Diperbaiki |
