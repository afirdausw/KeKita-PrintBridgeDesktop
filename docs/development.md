# Pengembangan

## Prasyarat (sekali per laptop)

| Alat | Cara pasang | Catatan |
|---|---|---|
| Microsoft C++ Build Tools | `winget install Microsoft.VisualStudio.2022.BuildTools --override "--passive --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"` | Wajib untuk kompilasi Rust di Windows (beberapa GB) |
| Rust | `winget install Rustlang.Rustup` | Toolchain `stable-x86_64-pc-windows-msvc` |
| Node.js LTS | `winget install OpenJS.NodeJS.LTS` | |
| WebView2 | Sudah ada di Windows 10/11 modern | |
| Editor | VS Code + ekstensi yang disarankan di `.vscode/extensions.json` | Svelte, Tauri, rust-analyzer |

Setelah memasang Rust, buka terminal baru supaya `cargo` terbaca di PATH.

Opsional: set `CARGO_TARGET_DIR` (mis. `D:\Cargo-Target`) supaya cache build Rust tidak memenuhi folder proyek.

## Menjalankan

```powershell
npm install          # sekali, atau setelah package.json berubah
npm run tauri dev    # buka jendela aplikasi + hot reload
```

- Perubahan di `src/` (UI) langsung terlihat tanpa restart.
- Perubahan di `src-tauri/` (Rust) membuat aplikasi dikompilasi ulang dan dibuka ulang otomatis.
- Kompilasi Rust pertama sekitar 3 menit; berikutnya beberapa detik.
- Mode dev memakai `application.json` di folder build (`<target>\debug\`), terpisah dari exe rilis.

### Hanya UI (di browser)

```powershell
npm run dev          # http://localhost:1420
```

Di browser biasa (bukan jendela Tauri), UI memakai **data contoh** supaya desain dan transisi bisa dicoba tanpa
backend. Aksi cetak, simpan pengaturan, dan unggah logo tidak menyentuh backend di mode ini.

## Menguji

```powershell
npm run check                      # cek tipe Svelte/TypeScript
cd src-tauri; cargo test --lib     # unit test Rust
```

Unit test mencakup: isi test print sama byte-per-byte dengan v1, urutan laci + potong kertas, pratinjau teks yang
melewati perintah ESC/POS, aturan memilih printer dari nama, dan konversi logo hitam-putih.

### Uji API manual (saat app berjalan)

```powershell
curl.exe http://127.0.0.1:8080/status
curl.exe -X POST http://127.0.0.1:8080/test -d "{\"printer\":\"Virtual Printer (Simulasi/Preview)\"}"
curl.exe -X POST http://127.0.0.1:8080/print -d "{\"text\":\"Halo\",\"printer\":\"COM9\"}"
```

Pakai **Virtual Printer** untuk uji tanpa membuang kertas: hasilnya muncul sebagai pratinjau di jendela aplikasi.

## Menambah fitur

- **Endpoint baru:** tambah route di `server.rs`, logikanya di `service.rs` (supaya bisa dipakai UI juga).
- **Jenis printer baru:** buat file di `src-tauri/src/printer/`, implementasikan trait `Printer`, lalu daftarkan
  di `resolve()` dan `discovery::all()`.
- **Pengaturan baru:** tambah field di `config.rs` (dengan nilai bawaan), `Settings` di `commands.rs`,
  `BackendConfig` di `src/lib/types.ts`, lalu sambungkan di `app.svelte.ts`.
- **Halaman baru:** buat komponen di `src/lib/views/`, daftarkan di `NAV` (`Sidebar.svelte`) dan `VIEWS`
  (`+page.svelte`).

Lihat [rules.md](rules.md) untuk aturan gaya kode.
