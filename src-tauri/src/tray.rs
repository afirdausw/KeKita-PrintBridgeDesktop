//! Ikon & menu System Tray: Buka, Jalankan/Hentikan layanan, Keluar.

use crate::server;
use crate::state::AppState;
use std::sync::{Arc, OnceLock};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

const TRAY_ID: &str = "main";

/// Item menu yang teksnya berubah mengikuti status layanan.
static SERVICE_ITEM: OnceLock<MenuItem<Wry>> = OnceLock::new();

fn service_label(running: bool) -> &'static str {
    if running { "Hentikan layanan" } else { "Jalankan layanan" }
}

pub fn build(app: &tauri::App) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "Buka PrintBridge", true, None::<&str>)?;
    let service = MenuItem::with_id(app, "service", service_label(false), true, None::<&str>)?;
    let exit = MenuItem::with_id(app, "quit", "Keluar", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&show, &service, &separator, &exit])?;
    let _ = SERVICE_ITEM.set(service);

    let mut tray = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("PrintBridge")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => crate::show_main(app),
            "service" => toggle_service(app),
            "quit" => crate::quit(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                crate::show_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

fn toggle_service(app: &AppHandle) {
    let Some(state) = app.try_state::<Arc<AppState>>() else { return };
    if state.is_running() {
        server::stop(&state);
    } else {
        let state = state.inner().clone();
        tauri::async_runtime::spawn(async move {
            let _ = server::start(state).await;
        });
    }
}

/// Samakan teks menu & tooltip dengan status layanan. Dipanggil setiap status berubah.
pub fn sync(app: &AppHandle, running: bool, error: Option<&str>) {
    if let Some(item) = SERVICE_ITEM.get() {
        let _ = item.set_text(service_label(running));
    }
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let tooltip = match (running, error) {
            (true, _) => "PrintBridge — Berjalan".to_string(),
            (false, Some(_)) => "PrintBridge — Gagal berjalan (lihat Log)".to_string(),
            (false, None) => "PrintBridge — Berhenti".to_string(),
        };
        let _ = tray.set_tooltip(Some(tooltip));
    }
}
