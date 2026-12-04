//! Command yang dipanggil UI lewat `invoke`.

use crate::config::{Config, PrinterRole};
use crate::logger::{LogEntry, LogStatus};
use crate::printer::discovery::{self, PrinterInfo};
use crate::state::{AppState, StatsSnapshot};
use crate::{logo, server, service};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tauri::{AppHandle, State};
use tauri_plugin_autostart::ManagerExt;

type St<'a> = State<'a, Arc<AppState>>;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    version: String,
    running: bool,
    api_url: String,
    service_error: Option<String>,
    config: Config,
    autostart: bool,
    stats: StatsSnapshot,
    logs: Vec<LogEntry>,
}

/// Pengaturan yang bisa diubah dari UI.
#[derive(Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    paper_size: u8,
    default_printer: String,
    enable_logo: bool,
    auto_cut: bool,
    enable_cash_drawer: bool,
    auto_reconnect: bool,
    port: u16,
    localhost_only: bool,
    close_to_tray: bool,
    network_printers: Vec<String>,
    roles: Vec<PrinterRole>,
    token: String,
}

#[tauri::command]
pub fn get_snapshot(app: AppHandle, state: St) -> Snapshot {
    Snapshot {
        version: env!("CARGO_PKG_VERSION").into(),
        running: state.is_running(),
        api_url: state.api_url(),
        service_error: state.service_status().error,
        config: state.config(),
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
        stats: state.stats(),
        logs: state.logger.all(),
    }
}

#[tauri::command]
pub async fn list_printers(state: St<'_>) -> Result<Vec<PrinterInfo>, String> {
    let cfg = state.config();
    tauri::async_runtime::spawn_blocking(move || discovery::all(&cfg)).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_settings(state: St<'_>, settings: Settings) -> Result<(), String> {
    if settings.port == 0 {
        return Err("Port tidak valid".into());
    }
    let before = state.config();
    let cfg = state.update_config(|c| {
        c.printer.paper_size = if settings.paper_size == 58 { 58 } else { 80 };
        c.printer.default_printer = settings.default_printer.clone();
        c.printer.enable_logo = settings.enable_logo;
        c.printer.auto_cut = settings.auto_cut;
        c.printer.enable_cash_drawer = settings.enable_cash_drawer;
        c.printer.auto_reconnect = settings.auto_reconnect;
        c.printer.network_printers = settings.network_printers.clone();
        c.printer.roles = settings.roles.clone();
        c.api.token = settings.token.trim().to_string();
        c.api.port = settings.port;
        c.api.localhost_only = settings.localhost_only;
        c.ui.close_to_tray = settings.close_to_tray;
    })?;

    // Port / cakupan jaringan berubah saat server jalan → jalankan ulang server.
    let network_changed = before.api.port != cfg.api.port || before.api.localhost_only != cfg.api.localhost_only;
    if network_changed && state.is_running() {
        server::stop(&state);
        server::start(state.inner().clone()).await?;
    } else if network_changed {
        state.emit_service();
    }
    Ok(())
}

#[tauri::command]
pub fn set_autostart(app: AppHandle, state: St, enabled: bool) -> Result<(), String> {
    let launcher = app.autolaunch();
    let result = if enabled { launcher.enable() } else { launcher.disable() };
    result.map_err(|e| format!("Gagal mengubah autostart: {e}"))?;
    state.log("—", LogStatus::Info, if enabled { "Autostart diaktifkan" } else { "Autostart dimatikan" });
    Ok(())
}

#[tauri::command]
pub async fn start_service(state: St<'_>) -> Result<(), String> {
    server::start(state.inner().clone()).await
}

#[tauri::command]
pub fn stop_service(state: St) {
    server::stop(&state);
}

#[tauri::command]
pub async fn test_print(state: St<'_>, printer: Option<String>) -> Result<String, String> {
    service::test_print(state.inner().clone(), printer, None).await
}

#[tauri::command]
pub async fn print_text(
    state: St<'_>,
    text: String,
    printer: Option<String>,
    qr: Option<String>,
    barcode: Option<String>,
) -> Result<String, String> {
    let req = service::PrintRequest { printer, text: Some(text), qr, barcode, ..Default::default() };
    service::print_request(state.inner().clone(), req).await
}

#[tauri::command]
pub fn clear_logs(state: St) {
    state.logger.clear();
}

#[tauri::command]
pub fn export_logs(state: St) -> Result<String, String> {
    state.logger.export()
}

/// Buka folder log harian di Windows Explorer.
#[tauri::command]
pub fn open_logs_folder() -> Result<(), String> {
    let dir = crate::logger::log_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::process::Command::new("explorer").arg(&dir).spawn().map_err(|e| format!("Gagal membuka folder log: {e}"))?;
    Ok(())
}

/// Hentikan layanan lalu tutup aplikasi (tombol power di sidebar, setelah konfirmasi di UI).
#[tauri::command]
pub fn quit_app(app: AppHandle) {
    crate::quit(&app);
}

/// Tautan yang boleh dibuka dari UI (halaman Bantuan). Sengaja dibatasi supaya UI tidak bisa
/// menjalankan alamat sembarang lewat Explorer.
const EXTERNAL_LINKS: &[&str] = &["https://github.com/afirdausw"];

/// Buka tautan di browser bawaan Windows.
#[tauri::command]
pub fn open_link(url: String) -> Result<(), String> {
    if !EXTERNAL_LINKS.contains(&url.as_str()) {
        return Err("Tautan tidak diizinkan".into());
    }
    std::process::Command::new("explorer").arg(&url).spawn().map_err(|e| format!("Gagal membuka tautan: {e}"))?;
    Ok(())
}

/// Logo tersimpan (data URL) untuk pratinjau, atau None kalau belum ada.
#[tauri::command]
pub fn get_logo(state: St) -> Option<String> {
    logo::data_url(&state.config().printer.logo_path)
}

/// Terima gambar (Base64) dari UI, ubah ke hitam-putih, simpan, dan aktifkan cetak logo.
#[tauri::command]
pub async fn upload_logo(state: St<'_>, data: String, file_name: String) -> Result<String, String> {
    use base64::Engine;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(data.trim())
        .map_err(|_| "Data gambar tidak valid".to_string())?;
    if bytes.len() > logo::MAX_UPLOAD_BYTES {
        return Err("Ukuran gambar maksimal 15 MB".into());
    }

    let cfg = state.config();
    let (paper, path) = (cfg.printer.paper_size, cfg.printer.logo_path.clone());
    tauri::async_runtime::spawn_blocking(move || logo::process(&bytes, paper).and_then(|img| logo::save(&img, &path)))
        .await
        .map_err(|e| e.to_string())??;

    state.update_config(|c| c.printer.enable_logo = true)?;
    state.log("—", LogStatus::Ok, format!("Logo struk diperbarui dari {file_name}"));
    logo::data_url(&cfg.printer.logo_path).ok_or_else(|| "Logo tersimpan tapi tidak bisa dibaca ulang".into())
}

#[tauri::command]
pub fn delete_logo(state: St) -> Result<(), String> {
    logo::delete(&state.config().printer.logo_path)?;
    state.update_config(|c| c.printer.enable_logo = false)?;
    state.log("—", LogStatus::Info, "Logo struk telah dihapus");
    Ok(())
}
