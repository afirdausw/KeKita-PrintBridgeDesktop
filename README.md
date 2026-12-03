# PrintBridge

Aplikasi desktop Windows yang menjadi jembatan antara **aplikasi web (POS/kasir)** dan **printer thermal ESC/POS**.
Web cukup memanggil REST API lokal, dan PrintBridge meneruskan data ke printer lewat Bluetooth, USB, atau LAN,
tanpa bergantung pada driver atau dialog cetak browser.

```js
await fetch("http://127.0.0.1:8080/print", {
  method: "POST",
  headers: { "Content-Type": "application/json" },
  body: JSON.stringify({ text: "Halo dari web!" }),
});
```

- **Versi 2** dibangun ulang dengan **Tauri 2 (Rust) + Svelte 5**: satu exe portable sekitar **3,7 MB**, RAM sekitar 30 MB.
- Versi 1 (Java/Swing) masih ada di branch `main`; dokumennya diarsipkan di [docs/docs_old](docs/docs_old/).

## Mulai cepat

| Mau apa | Perintah |
|---|---|
| Pasang dependensi (sekali) | `npm install` |
| Jalankan mode dev (jendela + hot reload) | `npm run tauri dev` |
| Build exe rilis ke `dist\` | `powershell -ExecutionPolicy Bypass -File .\build.ps1` |
| Unit test Rust | `cd src-tauri; cargo test --lib` |
| Cek tipe frontend | `npm run check` |

Prasyarat (Rust, C++ Build Tools, Node.js, WebView2) ada di [docs/development.md](docs/development.md).

## Dokumentasi

| Dokumen | Isi |
|---|---|
| [docs/PRD.md](docs/PRD.md) | Kebutuhan produk dan status setiap fitur |
| [docs/api.md](docs/api.md) | REST API untuk aplikasi web |
| [docs/architecture.md](docs/architecture.md) | Struktur kode, alur cetak, dan modul |
| [docs/development.md](docs/development.md) | Setup laptop, menjalankan, dan menguji |
| [docs/release.md](docs/release.md) | Build exe dan distribusi ke PC kasir |
| [docs/rules.md](docs/rules.md) | Aturan pengembangan |
| [docs/roadmap.md](docs/roadmap.md) | Yang belum ada dan rencana berikutnya |
| [docs/changelog.md](docs/changelog.md) | Riwayat versi |
