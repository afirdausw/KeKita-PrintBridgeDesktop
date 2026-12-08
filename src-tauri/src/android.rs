//! Jembatan ke plugin Kotlin `PrintBridgePlugin` (Android): Bluetooth, dan migrasi pengaturan
//! dari aplikasi PrintBridge lama (Java) saat aplikasi diperbarui di perangkat yang sama.

use crate::logger::LogStatus;
use crate::state::AppState;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use tauri::Wry;
use tauri::plugin::{PluginHandle, TauriPlugin};

static HANDLE: OnceLock<PluginHandle<Wry>> = OnceLock::new();

pub fn init() -> TauriPlugin<Wry> {
    tauri::plugin::Builder::new("printbridge-android")
        .setup(|_app, api| {
            let handle = api.register_android_plugin("devyana.kekita.printbridge", "PrintBridgePlugin")?;
            let _ = HANDLE.set(handle);
            Ok(())
        })
        .build()
}

pub fn handle() -> Option<&'static PluginHandle<Wry>> {
    HANDLE.get()
}

/// Autostart saat perangkat menyala (disimpan di sisi Android, lihat BootReceiver.kt).
#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(rename_all = "camelCase", default)]
pub struct AutostartStatus {
    pub enabled: bool,
    /// Android 10+ tanpa izin "Tampil di atas aplikasi lain": aplikasi tidak bisa membuka diri saat boot.
    pub overlay_needed: bool,
    /// Perangkat Xiaomi (MIUI): izin Autostart harus dinyalakan manual.
    pub xiaomi: bool,
}

#[derive(Serialize)]
struct AutostartArgs {
    enabled: bool,
}

fn plugin() -> Result<&'static PluginHandle<Wry>, String> {
    handle().ok_or_else(|| "Modul Android belum siap".to_string())
}

pub fn autostart_status() -> Result<AutostartStatus, String> {
    plugin()?.run_mobile_plugin("getAutostart", ()).map_err(|e| e.to_string())
}

pub fn set_autostart(enabled: bool) -> Result<AutostartStatus, String> {
    plugin()?.run_mobile_plugin("setAutostart", AutostartArgs { enabled }).map_err(|e| e.to_string())
}

#[derive(Serialize)]
struct InstallApkArgs<'a> {
    path: &'a str,
}

/// Buka layar pemasangan Android untuk APK pembaruan yang sudah diverifikasi (lihat updater.rs).
pub fn install_apk(path: &str) -> Result<(), String> {
    plugin()?
        .run_mobile_plugin::<serde_json::Value>("installApk", InstallApkArgs { path })
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Jalankan perintah plugin tanpa argumen dan tanpa hasil (buka pengaturan, pindah ke latar).
pub fn run(command: &str) -> Result<(), String> {
    plugin()?.run_mobile_plugin::<serde_json::Value>(command, ()).map(|_| ()).map_err(|e| e.to_string())
}

/// Data aplikasi lama: tabel `settings` (SQLite) + SharedPreferences `printbridge_prefs`.
#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct Legacy {
    found: bool,
    settings: HashMap<String, String>,
    printer_address: String,
    printer_name: String,
    paper_width: String,
}

/// Pindahkan pengaturan aplikasi lama sekali saja (dijalankan di thread terpisah setelah start).
pub fn migrate_legacy(state: Arc<AppState>) {
    if state.config().legacy_migrated {
        return;
    }
    std::thread::spawn(move || {
        // Plugin Kotlin siap setelah activity dibuat; coba beberapa kali.
        let legacy = (0..10).find_map(|_| {
            let r = handle().and_then(|h| h.run_mobile_plugin::<Legacy>("legacySettings", ()).ok());
            if r.is_none() {
                std::thread::sleep(Duration::from_millis(800));
            }
            r
        });
        let Some(legacy) = legacy else {
            state.log("—", LogStatus::Info, "Data aplikasi lama tidak bisa dibaca, dilewati");
            return;
        };
        if let Err(e) = apply(&state, legacy) {
            state.log("—", LogStatus::Err, format!("Gagal memindahkan pengaturan lama: {e}"));
        }
    });
}

fn apply(state: &AppState, legacy: Legacy) -> Result<(), String> {
    if !legacy.found {
        state.update_config(|c| c.legacy_migrated = true)?;
        return Ok(());
    }
    let s = &legacy.settings;
    let get = |k: &str| s.get(k).map(|v| v.trim().to_string()).filter(|v| !v.is_empty());

    // Logo struk hasil aktivasi lama (file di folder data aplikasi lama).
    let paper = if legacy.paper_width == "80" { 80 } else { 58 };
    let logo_path = state.config().printer.logo_path;
    let logo_ok = get("logo_print")
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|bytes| crate::logo::process(&bytes, paper).ok())
        .is_some_and(|img| crate::logo::save(&img, &logo_path).is_ok());

    let client = get("client").unwrap_or_default();
    state.update_config(|c| {
        c.legacy_migrated = true;
        c.printer.paper_size = paper;
        if !legacy.printer_address.is_empty() {
            let name = if legacy.printer_name.is_empty() { "Printer".to_string() } else { legacy.printer_name.clone() };
            c.printer.default_printer = format!("{name} ({})", legacy.printer_address.to_ascii_uppercase());
        }
        if logo_ok {
            c.printer.enable_logo = true;
        }
        c.receipt.client = client.clone();
        c.receipt.template = match get("template").as_deref() {
            Some("template_2") => 2,
            Some("template_3") => 3,
            _ => 1,
        };
        // Default versi Java: bahasa kosong = English, tanda "#" aktif, acak invoice mati.
        c.receipt.language = if get("language").is_some_and(|l| l.eq_ignore_ascii_case("indonesia")) {
            "indonesia".into()
        } else {
            "english".into()
        };
        c.receipt.hash_invoice = get("use_hash_invoice").is_none_or(|v| v == "true");
        c.receipt.randomize_invoice = get("randomize_invoice").is_some_and(|v| v == "true");
        c.receipt.header_text = s.get("header_text").cloned().unwrap_or_default();
        c.receipt.footer_text = s.get("footer_text").cloned().unwrap_or_default();
        if let Some(url) = get("url") {
            c.queue.url = url;
            c.queue.enabled = true;
        }
    })?;
    let who = if client.is_empty() { String::new() } else { format!(" ({client})") };
    state.log("—", LogStatus::Ok, format!("Pengaturan dari PrintBridge versi lama dipindahkan{who}"));
    Ok(())
}
