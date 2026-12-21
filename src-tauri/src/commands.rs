//! Command yang dipanggil UI lewat `invoke`.

use crate::config::{Config, PrinterRole};
use crate::logger::{LogEntry, LogStatus};
use crate::printer::discovery::{self, PrinterInfo};
use crate::state::{AppState, StatsSnapshot};
use crate::{logo, server, service};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tauri::{AppHandle, State};
#[cfg(desktop)]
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
    queue: crate::queue::QueueStatus,
    net_printer: crate::netprinter::NetPrinterStatus,
    /// "desktop" atau "android": UI menyesuaikan tampilan dan pilihan.
    platform: &'static str,
}

const PLATFORM: &str = if cfg!(target_os = "android") { "android" } else { "desktop" };

/// Pengaturan yang bisa diubah dari UI.
#[derive(Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    paper_size: u8,
    default_printer: String,
    enable_logo: bool,
    auto_cut: bool,
    cut_feed_lines: u8,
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
        version: app.package_info().version.to_string(),
        running: state.is_running(),
        api_url: state.api_url(),
        service_error: state.service_status().error,
        config: state.config(),
        autostart: autostart_enabled(&app),
        stats: state.stats(),
        logs: state.logger.all(),
        queue: crate::queue::status(),
        net_printer: crate::netprinter::status(),
        platform: PLATFORM,
    }
}

/// Pengaturan struk dan Mode Antrean yang bisa diubah dari UI (nama klien hanya lewat aktivasi).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceiptSettingsInput {
    template: u8,
    language: String,
    hash_invoice: bool,
    randomize_invoice: bool,
    header_text: String,
    footer_text: String,
    queue_enabled: bool,
    queue_url: String,
    queue_interval: u64,
    queue_printer: String,
}

#[tauri::command]
pub fn update_receipt_settings(state: St, settings: ReceiptSettingsInput) -> Result<(), String> {
    let url = settings.queue_url.trim().to_string();
    if settings.queue_enabled && url.is_empty() {
        return Err("Isi URL server antrean dulu, atau aktifkan dengan kode akses.".into());
    }
    if !url.is_empty() && !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err("URL server antrean harus diawali http:// atau https://".into());
    }
    state.update_config(|c| {
        c.receipt.template = settings.template.clamp(1, 3);
        c.receipt.language = if settings.language == "english" { "english".into() } else { "indonesia".into() };
        c.receipt.hash_invoice = settings.hash_invoice;
        c.receipt.randomize_invoice = settings.randomize_invoice;
        c.receipt.header_text = settings.header_text.clone();
        c.receipt.footer_text = settings.footer_text.clone();
        c.queue.enabled = settings.queue_enabled;
        c.queue.url = url.clone();
        c.queue.interval_secs = settings.queue_interval.clamp(1, 60);
        c.queue.printer = settings.queue_printer.trim().to_string();
    })?;
    Ok(())
}

/// Printer Wi-Fi (perangkat ini sebagai printer jaringan). Port dibuka/ditutup otomatis oleh `netprinter`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetPrinterInput {
    enabled: bool,
    port: u16,
    printer: String,
}

#[tauri::command]
pub fn update_net_printer(state: St, settings: NetPrinterInput) -> Result<(), String> {
    if settings.port < 1024 {
        return Err("Port printer Wi-Fi harus 1024–65535 (bawaan 9100)".into());
    }
    if settings.port == state.config().api.port {
        return Err("Port printer Wi-Fi tidak boleh sama dengan port server API".into());
    }
    state.update_config(|c| {
        c.net_printer.enabled = settings.enabled;
        c.net_printer.port = settings.port;
        c.net_printer.printer = settings.printer.trim().to_string();
    })?;
    Ok(())
}

fn parse_kind(kind: &str) -> crate::receipt::Kind {
    match kind {
        "recap" => crate::receipt::Kind::Recap,
        "order" => crate::receipt::Kind::Order,
        _ => crate::receipt::Kind::Bill,
    }
}

/// Pratinjau struk contoh dengan pengaturan saat ini (teks, tanpa perintah ESC/POS).
#[tauri::command]
pub fn preview_receipt(state: St, kind: String) -> Result<String, String> {
    let cfg = state.config();
    let sample = crate::receipt::sample(parse_kind(&kind));
    let settings = crate::receipt::ReceiptSettings::from_config(&cfg.receipt);
    let r = crate::receipt::render(sample.as_object().expect("contoh selalu objek"), &settings, cfg.printer.paper_size, false)?;
    Ok(crate::escpos::printable_text(&r.bytes))
}

/// Cetak struk contoh ke printer aktif.
#[tauri::command]
pub async fn print_sample_receipt(state: St<'_>, kind: String, printer: Option<String>) -> Result<(), String> {
    let sample = crate::receipt::sample(parse_kind(&kind));
    let root = sample.as_object().cloned().expect("contoh selalu objek");
    service::print_receipt(state.inner().clone(), root, printer, 1, service::ReceiptSource::Ui)
        .await
        .map(|_| ())
        .map_err(|e| e.message().to_string())
}

#[tauri::command]
pub async fn activate(state: St<'_>, code: String) -> Result<String, String> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || crate::activation::activate(&state, &code))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn deactivate(state: St) -> Result<(), String> {
    crate::activation::deactivate(&state)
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
        c.printer.cut_feed_lines = settings.cut_feed_lines.min(crate::config::MAX_CUT_FEED_LINES);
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

#[cfg(desktop)]
fn autostart_enabled(app: &AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

/// Android: dibaca terpisah lewat `android_autostart_status` (async), supaya snapshot tidak menunggu plugin.
#[cfg(mobile)]
fn autostart_enabled(_app: &AppHandle) -> bool {
    false
}

#[tauri::command]
#[cfg(desktop)]
pub fn set_autostart(app: AppHandle, state: St, enabled: bool) -> Result<(), String> {
    let launcher = app.autolaunch();
    let result = if enabled { launcher.enable() } else { launcher.disable() };
    result.map_err(|e| format!("Gagal mengubah autostart: {e}"))?;
    state.log("—", LogStatus::Info, if enabled { "Autostart diaktifkan" } else { "Autostart dimatikan" });
    Ok(())
}

// Command Android yang memanggil plugin Kotlin dibuat async: command sinkron berjalan di main thread,
// sedangkan plugin juga memakai main thread (bisa saling menunggu).
#[tauri::command]
#[cfg(target_os = "android")]
pub async fn set_autostart(state: St<'_>, enabled: bool) -> Result<(), String> {
    crate::android::set_autostart(enabled)?;
    let msg = if enabled { "Jalan otomatis saat perangkat menyala diaktifkan" } else { "Jalan otomatis saat perangkat menyala dimatikan" };
    state.log("—", LogStatus::Info, msg);
    Ok(())
}

#[tauri::command]
#[cfg(all(mobile, not(target_os = "android")))]
pub fn set_autostart(_app: AppHandle, _state: St, _enabled: bool) -> Result<(), String> {
    Err("Autostart belum tersedia di perangkat ini".into())
}

/// Android: status autostart + izin yang masih kurang. Desktop: None.
#[tauri::command]
pub async fn android_autostart_status() -> Result<Option<serde_json::Value>, String> {
    #[cfg(target_os = "android")]
    return crate::android::autostart_status()
        .and_then(|s| serde_json::to_value(s).map_err(|e| e.to_string()))
        .map(Some);
    #[cfg(not(target_os = "android"))]
    Ok(None)
}

/// Android: buka layar pengaturan sistem ("overlay" = tampil di atas aplikasi lain, "autostart" = MIUI).
#[tauri::command]
pub async fn open_android_settings(page: String) -> Result<(), String> {
    #[cfg(target_os = "android")]
    return crate::android::run(match page.as_str() {
        "overlay" => "openOverlaySettings",
        "autostart" => "openAutostartSettings",
        _ => return Err("Halaman pengaturan tidak dikenal".into()),
    });
    #[cfg(not(target_os = "android"))]
    {
        let _ = page;
        Err("Hanya tersedia di Android".into())
    }
}

/// Android: pindahkan aplikasi ke latar (tombol back kedua di Beranda). Layanan tetap berjalan.
#[tauri::command]
pub async fn move_to_background() -> Result<(), String> {
    #[cfg(target_os = "android")]
    return crate::android::run("moveToBack");
    #[cfg(not(target_os = "android"))]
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

/// Cek versi terbaru di GitHub Releases (tombol "Cek pembaruan"). None = sudah terbaru.
#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<Option<crate::updater::UpdateInfo>, String> {
    crate::updater::check(&app).await
}

/// Pembaruan yang sudah ditemukan pengecekan otomatis (tanpa menghubungi GitHub lagi).
#[tauri::command]
pub fn get_update_status() -> Option<crate::updater::UpdateInfo> {
    crate::updater::available()
}

/// Unduh dan pasang pembaruan. Di Windows aplikasi ditutup installer lalu dibuka lagi otomatis.
#[tauri::command]
pub async fn install_update(app: AppHandle, state: St<'_>) -> Result<(), String> {
    crate::updater::install(app, state.inner().clone()).await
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
