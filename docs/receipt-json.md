# Struk dari JSON (`POST /receipt`)

Aplikasi web cukup mengirim **data transaksi**; PrintBridge yang merakit struknya (rata kolom, format angka,
template, header/footer, logo, potong kertas, laci kasir). JSON yang sama dipakai di dua jalur:

- **Mode Bridge:** aplikasi web memanggil `POST /receipt` di perangkat yang sama (lihat [api.md](api.md)).
- **Mode Antrean:** PrintBridge mengambil baris dari server aplikasi web (lihat [Mode Antrean](#mode-antrean)).

Hasil struk **bill** dan **recap** identik dengan PrintBridge Android versi Java; dicek oleh 249 struk acuan
(`src-tauri/src/receipt/golden.jsonl`). Kode: `src-tauri/src/receipt/`.

## Endpoint

```
POST http://127.0.0.1:8080/receipt          (alias: /print/receipt)
Content-Type: application/json               (UTF-8)
```

Token API, CORS, dan batas body sama dengan endpoint lain ([api.md](api.md)).

### Field kontrol (di root JSON)

| Field | Isi | Bawaan |
|---|---|---|
| `tipe` | `bill`, `order` (atau `pesanan`), `recap` | `bill` |
| `printer` | Tujuan cetak, sama seperti [Memilih printer](api.md#memilih-printer) (termasuk nama peran). Bisa juga lewat `?printer=` | Printer aktif |
| `copies` | Jumlah salinan, 1–10 | `1` |
| `job_id` | ID unik dari aplikasi web untuk [anti cetak dobel](#anti-cetak-dobel) | — |
| `setting_header`, `setting_footer` | Ganti header/footer struk (lihat [catatan](#header--footer-dari-payload)) | Dari pengaturan |

### Respons

| Kode | `message` | `data` | Arti |
|---|---|---|---|
| 200 | `Print success` | `{"duplicate": false}` | Tercetak |
| 200 | `Struk ini sudah dicetak sebelumnya` | `{"duplicate": true}` | `job_id`/`id` sama sudah pernah dicetak; tidak dicetak ulang |
| 400 | mis. `Data struk tidak lengkap, field wajib hilang: invoice, items[0].subtotal` | `null` | Data tidak valid; mengulang tidak membantu |
| 500 | mis. `Printer Windows tidak ditemukan: POS-80C` | `null` | Gagal mencetak; boleh dicoba lagi |

```bash
curl -X POST http://127.0.0.1:8080/receipt \
  -H "Content-Type: application/json" \
  -d '{"job_id":"trx-250823001","data":{"invoice":"250823001","total_harus_dibayar":33000,"pembayaran":"Tunai","bayar":50000,"total_kembali":17000},"items":[{"nama_produk":"Cappucino","jumlah_produk":1,"subtotal":33000}]}'
```

## Aturan nilai

- **Teks** boleh string atau angka. `null`, field tidak ada, dan teks `"null"` dianggap kosong.
- **Angka** boleh number (`143000`, dibulatkan) atau string. String dibaca digitnya saja, jadi `"143.000"`,
  `"Rp 143.000"`, dan `"143000"` sama; awalan `-` dihormati (`"-500"`). Pecahan dalam string tidak didukung:
  `"1.5"` terbaca `15`. Di **recap**, `jumlah` dan `subtotal` item dibaca tanpa tanda minus.
- **Huruf non-ASCII** (é, ☕, huruf Arab, dan sebagainya) dicetak sebagai `?`, karena printer thermal memakai code page
  bawaannya, bukan UTF-8.
- **Lebar baris:** 31 karakter (kertas 58 mm) atau 45 karakter (80 mm). Nama item yang terlalu panjang di bill dan recap
  dipotong; di tiket order dibungkus ke baris berikutnya.
- **Ribuan** dicetak dengan titik: `143000` → `143.000`.

## Bill (`tipe: "bill"`)

Struk pembayaran untuk pelanggan. Dua bentuk diterima:

```jsonc
{ "data": { ...field transaksi... }, "items": [ ... ] }   // disarankan
{ ...field transaksi..., "items": [ ... ] }               // datar (data lama)
```

### Field transaksi (`data`)

| Field | Wajib | Keterangan |
|---|---|---|
| `invoice` | ✔ | Nomor struk. Dicetak `#250823001` kalau opsi **Tanda #** aktif |
| `total_harus_dibayar` | ✔ | Total akhir (baris **TOTAL DIBAYAR**) |
| `tanggal_transaksi` | | Mis. `2025-06-09` |
| `jam_transaksi` | | Mis. `12:30:27`; template 1 & 2 hanya mencetak `12:30` |
| `meja` | | Baris meja hanya muncul kalau diisi |
| `nama_lengkap` | | Nama kasir |
| `pembayaran` | | Metode bayar, mis. `Tunai`, `QRIS`. Kosong → struk ditandai **Tagihan Belum Dibayar** (cadangan: `tipe_transaksi`) |
| `total_pesanan` | | Subtotal. Kalau tidak ada: jumlah `subtotal` semua item |
| `total_diskon` | | Diskon |
| `total_diskon_potongan` | | Potongan |
| `total_potongan` | | Potongan voucher |
| `total_service` | | Service charge |
| `total_ppn` | | PPN |
| `total` | | Total sebelum pembulatan. Baris **Total** hanya muncul kalau berbeda dari `total_harus_dibayar` (tidak di template 3) |
| `nilai_pembulatan` | | Pembulatan, boleh negatif |
| `total_bayar` atau `bayar` | | Uang yang dibayar |
| `total_kembali` | | Kembalian |

Baris diskon, potongan, service, PPN, pembulatan, dan kembalian hanya dicetak kalau nilainya bukan 0.

Label persentase **tetap**: `Layanan (5%)` / `Service Charge (5%)` dan `PPN (10%)`, berapa pun nilainya
(sama dengan versi Java). Angkanya selalu dari `total_service` / `total_ppn`.

Kalau `pembayaran` berisi `card`, `edc`, `qris`, `kartu`, atau `transfer` dan uang dibayar 0, baris **Dibayar**
diisi sama dengan `total_harus_dibayar`.

### Item (`items[]`)

| Field | Wajib | Keterangan |
|---|---|---|
| `nama_produk` | ✔ | |
| `jumlah_produk` | ✔ | |
| `subtotal` | ✔ | Harga baris (jumlah × harga, setelah diskon item) |
| `nama_varian` | | Dicetak `Nama - Varian` |
| `catatan_item` | | Dicetak di bawah item: `(Less sugar)` |

### Contoh

```json
{
  "tipe": "bill",
  "job_id": "trx-250823001",
  "data": {
    "tanggal_transaksi": "2025-06-09", "jam_transaksi": "12:30:27", "meja": "02", "invoice": "250823001",
    "total_pesanan": "143000", "total_service": "7150", "total_ppn": "14300", "total": "164450",
    "nilai_pembulatan": "550", "total_harus_dibayar": "165000", "bayar": "165000",
    "pembayaran": "Tunai", "nama_lengkap": "Kasir Pagi"
  },
  "items": [
    {"nama_produk": "Special Juice", "nama_varian": "Carrot", "jumlah_produk": "1", "subtotal": "30000"},
    {"nama_produk": "Cappucino", "catatan_item": "Less sugar", "jumlah_produk": "1", "subtotal": "33000"},
    {"nama_produk": "Javanese Fried Noodle", "jumlah_produk": "1", "subtotal": "30000"},
    {"nama_produk": "Chicken Cordon Bleu", "jumlah_produk": "1", "subtotal": "50000"}
  ]
}
```

Hasil (58 mm, template 1, bahasa Indonesia, header kosong):

```
-------------------------------
Invoice    : #250823001
Waktu      : 2025-06-09 12:30
Kasir      : Kasir Pagi
Meja       : 02
Pembayaran : Tunai
-------------------------------
1x Special Juice - Ca     30.000
1x Cappucino              33.000
   (Less sugar)
1x Javanese Fried Noo     30.000
1x Chicken Cordon Ble     50.000
-------------------------------
Subtotal                 143.000
Layanan (5%)               7.150
PPN (10%)                 14.300
Total                    164.450
Pembulatan                   550
-------------------------------
TOTAL DIBAYAR            165.000
Dibayar                  165.000
-------------------------------

         *** Lunas ***
         Terima kasih
```

Template 2 dan 3 menyusun baris yang sama dengan label dan urutan berbeda. Pilih template di halaman **Struk & Antrean**,
pratinjaunya tampil di sana.

## Order (`tipe: "order"`)

Tiket untuk dapur/bar: **tanpa harga**, nomor meja besar, item huruf tinggi supaya terbaca dari jauh. Laci kasir
tidak dibuka. Memakai JSON yang sama dengan bill, jadi satu transaksi bisa dikirim dua kali: `bill` ke kasir,
`order` ke peran `dapur`.

Yang **wajib** hanya `items[].nama_produk` dan `items[].jumlah_produk`. `invoice`, harga, dan total boleh tidak ada.

| Field tambahan (`data`) | Keterangan |
|---|---|
| `nama_pelayan` | Dicetak **Pelayan**; kalau kosong dipakai `nama_lengkap` |
| `catatan` | Catatan pesanan di bagian bawah (cadangan: `catatan_pesanan`) |

Tanpa `meja`, judulnya **PESANAN**. `nama_varian` dicetak `- Carrot`, `catatan_item` dicetak `* Less sugar`.

Hasil contoh di atas dengan `"tipe": "order"`, `nama_pelayan: "Andi"`, dan `catatan` (58 mm):

```
MEJA 2                          ← huruf besar
Pesanan Dapur
-------------------------------
No      : #250823001
Waktu   : 09-06-2025 12:30
Pelayan : Andi
-------------------------------
1x Special Juice                ← huruf tinggi
   - Carrot
1x Cappucino
   * Less sugar
1x Javanese Fried Noodle
1x Chicken Cordon Bleu
-------------------------------
Total item: 4
Catatan: Meja dekat jendela,
sajikan bersamaan
```

## Recap (`tipe: "recap"`)

Laporan penjualan per shift. Tidak ada field wajib; bagian yang tidak dikirim tidak dicetak.

| Bagian | Field |
|---|---|
| `laporan` | `tanggal`, `waktu_awal`, `waktu_akhir` |
| `penjualan` | `items[]` (`produk_nama`, `produk_varian`, `jumlah`, `subtotal`, `jenis_produk`), `subtotal`, `diskon`, `potongan`, `service`, `ppn`, `pembulatan`, `total` |
| `penerimaan_aktual` | `tunai`, `qris`, `edc` (`{"BCA": 150000, ...}`), `transfer` (`{"Mandiri": 50000}`), `total`, `belum_bayar` |
| `penerimaan_pergantian` | Sama dengan `penerimaan_aktual` tanpa `belum_bayar`; dilewati kalau semuanya 0 |
| `penerimaan_sistem` | `penjualan`, `retur` |

- Item dikelompokkan per `jenis_produk` sesuai urutan kemunculan; tanpa jenis masuk **LAINNYA**.
- Urutan bank di `edc`/`transfer` mengikuti urutan di JSON.
- `setting_header`/`setting_footer` hanya dibaca di root (bukan di dalam bagian mana pun).

```json
{
  "tipe": "recap",
  "laporan": {"tanggal": "09-06-2025", "waktu_awal": "08:00", "waktu_akhir": "16:00"},
  "penjualan": {
    "items": [
      {"produk_nama": "Cappucino", "jumlah": "12", "subtotal": "396000", "jenis_produk": "Minuman"},
      {"produk_nama": "Javanese Fried Noodle", "jumlah": "5", "subtotal": "150000", "jenis_produk": "Makanan"}
    ],
    "subtotal": "546000", "diskon": "0", "potongan": "0", "service": "27300", "ppn": "54600",
    "pembulatan": "100", "total": "628000"
  },
  "penerimaan_aktual": {"tunai": 428000, "qris": 200000, "total": "628000", "belum_bayar": "0"},
  "penerimaan_sistem": {"penjualan": "628000", "retur": "0"}
}
```

## Anti cetak dobel

Struk dengan `job_id` (atau `id` di Mode Antrean) yang sudah tercetak **tidak dicetak ulang**, dan dibalas
`"duplicate": true`. Berguna kalau aplikasi web mengirim ulang karena timeout atau kasir menekan tombol dua kali.

- Diingat **24 jam** di `printed-jobs.json`, tetap ada setelah aplikasi ditutup.
- `job_id` harus unik per struk. Untuk mencetak ulang dengan sengaja, kirim tanpa `job_id` atau dengan `job_id` baru.
- Baris antrean tanpa `id` diingat dari isi JSON-nya selama 10 menit, supaya tidak tercetak di setiap pengecekan.
- Cetak contoh dari halaman **Struk & Antrean** tidak dicatat.

## Header / footer dari payload

`setting_header` dan `setting_footer` (di root, atau di `data` untuk bill/order) mengganti header/footer struk
**dan disimpan sebagai pengaturan**, sama dengan perilaku versi Java. Struk berikutnya yang tidak membawanya akan
memakai nilai terakhir itu. Multi baris dengan `\n`; setiap baris dicetak rata tengah.

## Pengaturan yang memengaruhi struk

Diatur di aplikasi, bukan di JSON:

| Pengaturan | Halaman | Pengaruh |
|---|---|---|
| Ukuran kertas 58 / 80 mm | Printer | Lebar 31 / 45 karakter |
| Template 1 / 2 / 3 | Struk & Antrean | Susunan & label bill |
| Bahasa Indonesia / Inggris | Struk & Antrean | Semua label |
| Tanda `#` di invoice | Struk & Antrean | `#250823001` |
| Acak nomor invoice | Struk & Antrean | Invoice dicetak sebagai 13 karakter pertama MD5-nya (hanya bill) |
| Header / footer | Struk & Antrean | Lihat di atas |
| Logo, auto cut, laci kasir | Printer | Logo di atas struk; potong kertas di akhir; laci hanya dibuka untuk **bill** |
| Jarak sebelum potong | Printer | Saat auto cut aktif: 0–8 baris kosong sebelum dipotong (bawaan 4) |

## Mode Antrean

Untuk perangkat yang tidak bisa memanggil `127.0.0.1` (mis. HP waiter), aplikasi web menaruh job di server dan
PrintBridge di perangkat ber-printer mengambilnya. Kontraknya sama dengan PrintBridge Android versi Java.

1. Setiap *interval* (1–60 detik, halaman **Struk & Antrean**) PrintBridge memanggil `GET {url}print_queue`.
   Balasan boleh berupa array baris, satu objek baris, atau `{"status": "empty"}`.
2. Setiap baris adalah JSON struk di atas ditambah:

   | Field | Wajib | Keterangan |
   |---|---|---|
   | `id` | ✔ | ID job di server; dipakai anti cetak dobel dan tanda selesai |
   | `printer` | | Tujuan cetak; kalau kosong dipakai printer Mode Antrean, lalu printer aktif |
   | `copies` | | Jumlah salinan, 1–10 |

3. Setelah tercetak (atau ternyata sudah pernah tercetak), PrintBridge memanggil
   `POST {url}print_queue_update` dengan `{"id": 12, "status": "done"}`. Kalau panggilan ini gagal, job akan muncul
   lagi, tetapi tidak dicetak ulang; hanya tanda selesainya yang dikirim ulang.
4. **Data tidak valid** (field wajib hilang): dicatat sekali di Log, lalu dilewati dan **tidak** ditandai selesai.
   Perbaiki datanya di server.
5. **Printer gagal:** sisa antrean ditunda, dicoba lagi setelah jeda tambahan 10 detik.

`{url}` adalah URL server di pengaturan Mode Antrean; garis miring di akhir boleh ada atau tidak
(`https://pos.toko.id/api` → `https://pos.toko.id/api/print_queue`).
