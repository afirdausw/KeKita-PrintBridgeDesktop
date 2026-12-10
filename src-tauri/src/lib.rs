mod activation;
#[cfg(target_os = "android")]
mod android;
mod commands;
mod config;
mod escpos;
mod http;
mod logger;
mod logo;
mod netprinter;
mod printed;
mod printer;
mod queue;
mod receipt;
mod server;
mod service;
mod state;
#[cfg(desktop)]
mod tray;
mod updater;
#[cfg(all(desktop, windows))]
mod webview2;
#[cfg(windows)]
mod win;

use logger::LogStatus;
use state::AppState;
use std::sync::Arc;
use tauri::{AppHandle, Manager, WindowEvent};

/// Argumen yang dipakai saat Windows menjalankan app otomatis: langsung ke tray tanpa membuka jendela.
#[cfg(desktop)]
const MINIMIZED_ARG: &str = "--minimized";

#[cfg(desktop)]
pub(crate) fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

pub(crate) fn quit(app: &AppHandle) {
    if let Some(state) = app.try_state::<Arc<AppState>>() {
        server::stop(&state);
        state.log("—", LogStatus::Info, "Aplikasi ditutup");
    }
    app.exit(0);
}

/// Plugin khusus desktop. Single-instance harus plugin pertama: app kedua yang dibuka cukup
/// memunculkan jendela yang sudah ada.
#[cfg(desktop)]
fn desktop_plugins(builder: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    builder
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            // `PrintBridge.exe --update` saat aplikasi sudah berjalan: instance ini yang memperbarui diri.
            if args.iter().any(|a| a == updater::UPDATE_ARG) {
                if let Some(state) = app.try_state::<Arc<AppState>>() {
                    updater::install_from_command_line(app.clone(), state.inner().clone());
                }
            } else {
                show_main(app);
            }
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![MINIMIZED_ARG]),
        ))
        .plugin(tauri_plugin_updater::Builder::new().build())
}

/// Cek WebView2 sebelum Tauri membuat jendela (lihat webview2.rs). False = aplikasi harus berhenti.
#[cfg(all(desktop, windows))]
pub fn webview2_ready() -> bool {
    webview2::ensure_installed()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(desktop)]
    let builder = desktop_plugins(builder);
    #[cfg(target_os = "android")]
    let builder = builder.plugin(android::init());

    builder
        .setup(|app| {
            // Android: folder di samping exe tidak bisa ditulis, pakai folder data aplikasi.
            #[cfg(mobile)]
            if let Ok(dir) = app.path().app_data_dir() {
                config::set_base_dir(dir);
            }

            let (mut cfg, warning) = config::load();
            // Satu sumber versi: tauri.conf.json (yang juga dipakai updater & installer), bukan Cargo.toml.
            cfg.application.version = app.package_info().version.to_string();
            let state = Arc::new(AppState::new(app.handle().clone(), cfg));
            state.log("—", LogStatus::Info, "Aplikasi dimulai");
            logger::cleanup_old_files(logger::KEEP_DAYS);
            if let Some(w) = warning {
                state.log("—", LogStatus::Err, w);
            }
            app.manage(state.clone());

            #[cfg(desktop)]
            {
                tray::build(app)?;
                if !std::env::args().any(|a| a == MINIMIZED_ARG) {
                    show_main(app.handle());
                }
                updater::start_background_checks(app.handle().clone(), state.clone());
            }
            #[cfg(target_os = "android")]
            android::migrate_legacy(state.clone());
            #[cfg(target_os = "android")]
            updater::start_background_checks(app.handle().clone(), state.clone());
            queue::start(state.clone());
            netprinter::start(state.clone());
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
            commands::open_logs_folder,
            commands::quit_app,
            commands::open_link,
            commands::check_update,
            commands::get_update_status,
            commands::install_update,
            commands::get_logo,
            commands::upload_logo,
            commands::delete_logo,
            commands::update_receipt_settings,
            commands::preview_receipt,
            commands::print_sample_receipt,
            commands::activate,
            commands::deactivate,
            commands::android_autostart_status,
            commands::open_android_settings,
            commands::move_to_background,
            commands::update_net_printer,
        ])
        .run(tauri::generate_context!())
        .expect("gagal menjalankan PrintBridge");
}
