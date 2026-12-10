# Aturan Pengembangan

## Prinsip

1. **REST API first.** Semua fitur harus bisa dipakai lewat API. UI hanyalah antarmuka. Logika cetak ditulis
   sekali di `service.rs` dan dipakai bersama oleh server HTTP dan command UI.
2. **Kompatibel dengan v1.** Endpoint, format respons `{success, message, data}`, dan `application.json` tidak
   boleh berubah secara merusak. Field baru selalu opsional dengan nilai bawaan.
3. **Ukuran minimal.** Jangan tambah crate/paket npm tanpa alasan kuat. Matikan fitur bawaan
   (`default-features = false`) dan pilih hanya yang dipakai. Batas exe 10 MB (sekarang sekitar 5,3 MB).
4. **Tidak ada hardcode** untuk hal yang bisa diatur pengguna (port, printer, kertas, logo, dan sebagainya):
   semuanya di `application.json`.
5. **Satu tanggung jawab per file.** File di atas sekitar 300 baris adalah tanda perlu dipecah.
6. **Tidak ada duplikasi.** Kode yang dipakai lebih dari sekali dijadikan helper (contoh: `logo::flatten_and_fit`
   dipakai unggah logo dan cetak logo; `printer::com_port` dipakai `resolve` dan `short_name`).

## Rust (`src-tauri/`)

- Edition 2024, `cargo fmt`, tanpa warning saat `cargo build`.
- Error ke pengguna berupa `Result<_, String>` dengan **pesan Bahasa Indonesia yang jelas**, tanpa stacktrace.
- Jangan `unwrap()` pada data dari luar (request, file, perangkat). Mutex: `lock().unwrap_or_else(|e| e.into_inner())`.
- Operasi yang bisa lambat atau memblokir (cetak, deteksi printer, proses gambar) dijalankan dengan
  `spawn_blocking`, jangan di thread server/UI.
- Akses perangkat yang bisa menggantung (port Bluetooth) wajib diberi batas waktu.
- `unsafe` hanya untuk Win32 (`spooler.rs`, `discovery.rs`), dibungkus fungsi kecil yang aman dipakai.
- Logika murni (byte ESC/POS, parsing nama, konversi gambar) wajib punya unit test.

## UI (`src/`)

- Svelte 5 runes (`$state`, `$derived`, `$effect`, `$props`), TypeScript.
- State global hanya di `app.svelte.ts`; komponen membaca `app` dan memanggil method-nya.
- Semua teks UI Bahasa Indonesia.
- Mode gelap. Warna, radius, dan durasi gerak **hanya** dari token di `styles/app.css`
  (`--accent`, `--ease-spring`, `--dur`, dan sebagainya). Jangan menulis warna/durasi baru di komponen.
- Gaya yang dipakai di lebih dari satu komponen masuk ke `app.css` (contoh: `.btn`, `.card`, `.badge`).

### Gerak & transisi

- Transisi harus terasa matang: halus, cepat, tidak berlebihan.
  - Masuk: 260–420 ms, `--ease-out` atau `--ease-spring`.
  - Keluar: lebih cepat (120–180 ms) supaya tidak menumpuk.
- Pola yang sudah ada dan harus dipakai ulang:
  - pindah halaman → `pageIn`/`pageOut` di `motion.ts`,
  - dialog → `pop`,
  - kartu saat halaman dibuka → kelas `.rise` + `style="--i:n"`,
  - daftar → `animate:flip` + `in:fly`,
  - angka → `Tween`.
- Hormati `prefers-reduced-motion` (sudah diatur global di `app.css` dan `motion.ts`).

## Git

- Pengembangan v2 di branch `tauri-v2` (sampai digabung ke `main`). Branch fitur dibuat dari `tauri-v2`.
- Pesan commit singkat, format `feat:`, `fix:`, `docs:`, `refactor:`, `build:`.
- Jangan commit `dist/`, `node_modules/`, folder target Rust, atau `application.json` hasil runtime.
