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
        Self { port: 8080, localhost_only: true }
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
        Ok(text) => match serde_json::from_str::<Config>(&text) {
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

pub fn save(config: &Config) -> Result<(), String> {
    let text = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    std::fs::write(base_dir().join(CONFIG_FILE), text).map_err(|e| e.to_string())
}
