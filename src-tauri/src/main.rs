// Mencegah jendela konsol tambahan di Windows pada mode release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    #[cfg(windows)]
    if !printbridge_lib::webview2_ready() {
        return;
    }
    printbridge_lib::run()
}
