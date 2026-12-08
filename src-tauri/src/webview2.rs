//! Cek Microsoft Edge WebView2 Runtime sebelum jendela dibuat.
//!
//! Tanpa WebView2, Tauri gagal membuat jendela dan exe tertutup tanpa pesan. Di sini kita cek dulu
//! di registry; kalau belum terpasang, tampilkan pesan Windows biasa dengan tawaran membuka
//! halaman unduhan resmi Microsoft. (Installer NSIS memasang WebView2 sendiri; cek ini untuk exe portable.)

use crate::win::wide;
use std::ptr::null_mut;
use windows_sys::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
use windows_sys::Win32::UI::WindowsAndMessaging::{IDYES, MB_ICONWARNING, MB_YESNO, MessageBoxW};

/// GUID "Microsoft Edge WebView2 Runtime" di EdgeUpdate (dokumentasi distribusi WebView2).
const CLIENT_KEY: &str = r"SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";
const CLIENT_KEY_WOW64: &str = r"SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";
/// Evergreen Bootstrapper resmi Microsoft (sekitar 2 MB).
pub const DOWNLOAD_URL: &str = "https://go.microsoft.com/fwlink/p/?LinkId=2124703";

/// Versi WebView2 yang terpasang (per mesin atau per pengguna), None kalau belum ada.
pub fn installed_version() -> Option<String> {
    let places: [(HKEY, &str); 3] = [
        (HKEY_LOCAL_MACHINE, CLIENT_KEY_WOW64),
        (HKEY_LOCAL_MACHINE, CLIENT_KEY),
        (HKEY_CURRENT_USER, CLIENT_KEY),
    ];
    places.iter().find_map(|(root, key)| read_version(*root, key))
}

fn read_version(root: HKEY, key: &str) -> Option<String> {
    let key = wide(key);
    let value = wide("pv");
    let mut buf = [0u16; 64];
    let mut size = (buf.len() * 2) as u32;
    let rc = unsafe {
        RegGetValueW(root, key.as_ptr(), value.as_ptr(), RRF_RT_REG_SZ, null_mut(), buf.as_mut_ptr().cast(), &mut size)
    };
    if rc != 0 {
        return None;
    }
    let len = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
    let version = String::from_utf16_lossy(&buf[..len]);
    // "0.0.0.0" tertinggal di registry setelah WebView2 di-uninstall.
    Some(version).filter(|v| !v.is_empty() && v != "0.0.0.0")
}

/// True kalau WebView2 siap. Kalau belum: tampilkan pesan, tawarkan unduhan, dan kembalikan false
/// supaya aplikasi berhenti dengan rapi.
pub fn ensure_installed() -> bool {
    if installed_version().is_some() {
        return true;
    }
    let text = wide(
        "PrintBridge membutuhkan Microsoft Edge WebView2 Runtime, tetapi komponen itu belum terpasang di komputer ini.\n\n\
         Buka halaman unduhan resmi Microsoft sekarang?\n\n\
         Setelah terpasang, buka PrintBridge lagi.",
    );
    let title = wide("PrintBridge");
    let answer = unsafe { MessageBoxW(null_mut(), text.as_ptr(), title.as_ptr(), MB_YESNO | MB_ICONWARNING) };
    if answer == IDYES {
        let _ = std::process::Command::new("explorer").arg(DOWNLOAD_URL).spawn();
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bergantung pada mesin: jalankan manual dengan `cargo test --lib webview2 -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn detects_installed_runtime() {
        let version = installed_version();
        println!("WebView2 terdeteksi: {version:?}");
        assert!(version.is_some());
    }
}
