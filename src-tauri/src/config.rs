//! Konfigurasi aplikasi. Disimpan di `application.json` di samping exe,
//! dengan struktur yang sama seperti versi Java (field baru bersifat opsional).

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const CONFIG_FILE: &str = "application.json";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub application: AppInfo,
    pub api: ApiConfig,
    pub printer: PrinterConfig,
    pub ui: UiConfig,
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

impl Default for Config {
    fn default() -> Self {
        Self {
            application: AppInfo::default(),
            api: ApiConfig::default(),
            printer: PrinterConfig::default(),
            ui: UiConfig::default(),
        }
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

/// Folder tempat exe berada. Semua file (config, logo, log) relatif ke sini (mode portable).
pub fn base_dir() -> PathBuf {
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
    }
}
