// Mencegah jendela konsol tambahan di Windows pada mode release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    printbridge_lib::run()
}
