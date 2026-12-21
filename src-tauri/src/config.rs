//! Konfigurasi aplikasi. Disimpan di `application.json` di samping exe,
//! dengan struktur yang sama seperti versi Java (field baru bersifat opsional).

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const CONFIG_FILE: &str = "application.json";
/// Batas jarak kertas (baris) sebelum auto cut.
pub const MAX_CUT_FEED_LINES: u8 = 8;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub application: AppInfo,
    pub api: ApiConfig,
    pub printer: PrinterConfig,
    pub ui: UiConfig,
    pub receipt: ReceiptConfig,
    pub queue: QueueConfig,
    pub net_printer: NetPrinterConfig,
    /// Android: pengaturan aplikasi PrintBridge lama (Java) sudah dipindahkan.
    pub legacy_migrated: bool,
}

/// Struk dari data transaksi (bill / recap / order).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ReceiptConfig {
    /// Nama klien hasil aktivasi kode akses (kosong = belum aktivasi).
    pub client: String,
    /// 1, 2, atau 3.
    pub template: u8,
    /// "indonesia" atau "english".
    pub language: String,
    /// Tanda "#" di depan nomor invoice.
    pub hash_invoice: bool,
    /// Nomor invoice dicetak sebagai kode acak (MD5, 13 karakter).
    pub randomize_invoice: bool,
    pub header_text: String,
    pub footer_text: String,
}

/// Printer Wi-Fi: perangkat ini menerima cetakan "raw" di port TCP (standar printer LAN, 9100)
/// dari perangkat lain di jaringan yang sama, lalu meneruskannya ke printernya sendiri.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NetPrinterConfig {
    pub enabled: bool,
    pub port: u16,
    /// Printer atau peran tujuan. Kosong = printer aktif.
    pub printer: String,
}

impl Default for NetPrinterConfig {
    fn default() -> Self {
        Self { enabled: false, port: 9100, printer: String::new() }
    }
}

/// Mode Antrean: ambil job cetak dari server aplikasi web (`print_queue`).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct QueueConfig {
    pub enabled: bool,
    /// URL dasar API, mis. `https://pos.toko.id/api/`. Endpoint: `print_queue` dan `print_queue_update`.
    pub url: String,
    /// Jeda antar pengecekan (detik).
    pub interval_secs: u64,
    /// Printer atau peran untuk job antrean. Kosong = printer aktif.
    pub printer: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppInfo {
    pub name: String,
    pub version: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ApiConfig {
    pub port: u16,
    /// true = hanya bisa diakses dari komputer ini (127.0.0.1).
    pub localhost_only: bool,
    /// Kalau diisi, setiap request (kecuali /status) wajib membawa token ini. Kosong = tanpa token.
    pub token: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PrinterConfig {
    pub paper_size: u8,
    pub auto_reconnect: bool,
    pub default_printer: String,
    pub enable_logo: bool,
    pub logo_path: String,
    pub enable_cash_drawer: bool,
    pub auto_cut: bool,
    /// Baris kosong sebelum kertas dipotong (auto cut), 0..=MAX_CUT_FEED_LINES. Tiap model printer beda jarak ke pisau.
    pub cut_feed_lines: u8,
    /// Printer LAN yang ditambahkan manual, format `ip[:port]`.
    pub network_printers: Vec<String>,
    /// Peran printer, mis. "dapur" → printer tertentu (+ cadangan). Request bisa memakai nama peran.
    pub roles: Vec<PrinterRole>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PrinterRole {
    /// Nama peran yang dipakai di request, mis. "dapur" (tidak membedakan huruf besar/kecil).
    pub name: String,
    pub printer: String,
    /// Printer cadangan kalau printer utama gagal tersambung. Kosong = tanpa cadangan.
    pub backup: String,
}

impl PrinterConfig {
    pub fn role(&self, name: &str) -> Option<&PrinterRole> {
        let name = name.trim();
        self.roles.iter().find(|r| !r.name.trim().is_empty() && r.name.trim().eq_ignore_ascii_case(name))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UiConfig {
    pub close_to_tray: bool,
}

impl Default for ReceiptConfig {
    fn default() -> Self {
        Self {
            client: String::new(),
            template: 1,
            language: "indonesia".into(),
            hash_invoice: true,
            randomize_invoice: false,
            header_text: String::new(),
            footer_text: "Terima kasih".into(),
        }
    }
}

impl Default for QueueConfig {
    fn default() -> Self {
        Self { enabled: false, url: String::new(), interval_secs: 3, printer: String::new() }
    }
}

impl Default for AppInfo {
    fn default() -> Self {
        Self { name: "PrintBridge".into(), version: env!("CARGO_PKG_VERSION").into() }
    }
}

impl Default for ApiConfig {
    fn default() -> Self {
        Self { port: 8080, localhost_only: true, token: String::new() }
    }
}

impl Default for PrinterConfig {
    fn default() -> Self {
        Self {
            paper_size: 80,
            auto_reconnect: false,
            default_printer: String::new(),
            enable_logo: false,
            logo_path: "config/logo.png".into(),
            enable_cash_drawer: false,
            auto_cut: true,
            cut_feed_lines: 4,
            network_printers: Vec::new(),
            roles: Vec::new(),
        }
    }
}

impl Default for UiConfig {
    fn default() -> Self {
        Self { close_to_tray: true }
    }
}

/// Folder data yang diatur saat start (Android: folder data aplikasi).
static BASE_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Atur folder data. Harus dipanggil sebelum `load()`; panggilan berikutnya diabaikan.
#[cfg_attr(desktop, allow(dead_code))]
pub fn set_base_dir(dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let _ = BASE_DIR.set(dir);
}

/// Folder semua file (config, logo, log). Desktop: folder tempat exe berada (mode portable).
pub fn base_dir() -> PathBuf {
    if let Some(dir) = BASE_DIR.get() {
        return dir.clone();
    }
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn resolve_path(path: &str) -> PathBuf {
    let p = PathBuf::from(path);
    if p.is_absolute() { p } else { base_dir().join(p) }
}

/// Memuat config. Mengembalikan config + pesan peringatan (kalau ada) untuk dicatat di log.
pub fn load() -> (Config, Option<String>) {
    let path = base_dir().join(CONFIG_FILE);
    let (mut config, warning) = match std::fs::read_to_string(&path) {
        Ok(text) => match parse(&text) {
            Ok(c) => (c, None),
            // File rusak: pakai default, tapi JANGAN timpa file milik pengguna.
            Err(e) => (Config::default(), Some(format!("Gagal membaca {CONFIG_FILE}, memakai pengaturan bawaan: {e}"))),
        },
        Err(_) => {
            let c = Config::default();
            let warning = save(&c).err().map(|e| format!("Gagal membuat {CONFIG_FILE}: {e}"));
            (c, warning)
        }
    };
    config.application.version = env!("CARGO_PKG_VERSION").into();
    if config.printer.paper_size != 58 {
        config.printer.paper_size = 80;
    }
    config.receipt.template = config.receipt.template.clamp(1, 3);
    config.queue.interval_secs = config.queue.interval_secs.clamp(1, 60);
    (config, warning)
}

/// Baca isi application.json. BOM UTF-8 (ditambahkan Notepad/PowerShell saat menyimpan) diabaikan.
pub fn parse(text: &str) -> Result<Config, serde_json::Error> {
    serde_json::from_str(text.trim_start_matches('\u{feff}'))
}

pub fn save(config: &Config) -> Result<(), String> {
    let text = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    std::fs::write(base_dir().join(CONFIG_FILE), text).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_file_with_utf8_bom() {
        let cfg = parse("\u{feff}{ \"api\": { \"port\": 18080 } }").unwrap();
        assert_eq!(cfg.api.port, 18080);
        assert!(cfg.api.localhost_only, "field yang tidak ada memakai nilai bawaan");
    }

    #[test]
    fn reads_v1_java_config() {
        let v1 = r#"{"application":{"name":"PrintBridge","version":"1.2.0"},"api":{"port":8080},
            "printer":{"paperSize":58,"autoReconnect":false,"defaultPrinter":"COM9 (Standard Serial over Bluetooth link)",
            "enableLogo":true,"logoPath":"config/logo.png","enableCashDrawer":true,"autoCut":false}}"#;
        let cfg = parse(v1).unwrap();
        assert_eq!((cfg.printer.paper_size, cfg.printer.enable_cash_drawer, cfg.printer.auto_cut), (58, true, false));
        assert_eq!(cfg.printer.default_printer, "COM9 (Standard Serial over Bluetooth link)");
        assert_eq!(cfg.printer.cut_feed_lines, 4, "file lama tanpa cutFeedLines memakai jarak bawaan");
    }
}
