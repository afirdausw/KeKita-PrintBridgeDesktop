mod commands;
mod config;
mod escpos;
mod logger;
mod logo;
mod printer;
mod server;
mod service;
mod state;

use logger::LogStatus;
use state::AppState;
use std::sync::Arc;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, WindowEvent};

/// Argumen yang dipakai saat Windows menjalankan app otomatis: langsung ke tray tanpa membuka jendela.
const MINIMIZED_ARG: &str = "--minimized";

fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

fn quit(app: &AppHandle) {
    if let Some(state) = app.try_state::<Arc<AppState>>() {
        server::stop(&state);
        state.log("—", LogStatus::Info, "Aplikasi ditutup");
    }
    app.exit(0);
}

fn build_tray(app: &tauri::App) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "Buka PrintBridge", true, None::<&str>)?;
    let exit = MenuItem::with_id(app, "quit", "Keluar", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &PredefinedMenuItem::separator(app)?, &exit])?;

    let mut tray = TrayIconBuilder::with_id("main")
        .tooltip("PrintBridge")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => show_main(app),
            "quit" => quit(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                show_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Harus plugin pertama: app kedua yang dibuka cukup memunculkan jendela yang sudah ada.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_main(app)))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![MINIMIZED_ARG]),
        ))
        .setup(|app| {
            let (cfg, warning) = config::load();
            let state = Arc::new(AppState::new(app.handle().clone(), cfg));
            state.log("—", LogStatus::Info, "Aplikasi dimulai");
            if let Some(w) = warning {
                state.log("—", LogStatus::Err, w);
            }
            app.manage(state.clone());

            build_tray(app)?;
            if !std::env::args().any(|a| a == MINIMIZED_ARG) {
                show_main(app.handle());
            }
            tauri::async_runtime::spawn(async move {
                let _ = server::start(state).await;
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let to_tray = window
                    .try_state::<Arc<AppState>>()
                    .is_some_and(|s| s.config().ui.close_to_tray);
                api.prevent_close();
                if to_tray {
                    let _ = window.hide();
                } else {
                    quit(window.app_handle());
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_snapshot,
            commands::list_printers,
            commands::update_settings,
            commands::set_autostart,
            commands::start_service,
            commands::stop_service,
            commands::test_print,
            commands::print_text,
            commands::clear_logs,
            commands::export_logs,
            commands::get_logo,
            commands::upload_logo,
            commands::delete_logo,
        ])
        .run(tauri::generate_context!())
        .expect("gagal menjalankan PrintBridge");
}
