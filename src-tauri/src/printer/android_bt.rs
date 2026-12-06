//! Printer Bluetooth Classic (SPP) di Android, lewat plugin Kotlin `PrintBridgePlugin`.

use super::{PrintError, Printer, PrinterKind};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct PairedDevice {
    pub name: String,
    pub address: String,
    /// `BluetoothClass.Device.Major` Android, -1 kalau tidak diketahui.
    #[serde(default = "unknown_major")]
    pub major: i32,
}

fn unknown_major() -> i32 {
    -1
}

impl PairedDevice {
    /// Jelas bukan printer: komputer, ponsel, audio/video, periferal (keyboard/gamepad), wearable, mainan, kesehatan.
    /// Printer thermal biasanya "imaging" (0x0600) atau "uncategorized" (0x1F00), jadi tetap tampil.
    pub fn is_other(&self) -> bool {
        matches!(self.major, 0x0100 | 0x0200 | 0x0400 | 0x0500 | 0x0700 | 0x0800 | 0x0900)
    }
}

#[derive(Deserialize)]
struct PairedList {
    devices: Vec<PairedDevice>,
}

/// Printer Bluetooth yang sudah dipasangkan di pengaturan Android.
pub fn paired() -> Vec<PairedDevice> {
    let Some(h) = crate::android::handle() else { return Vec::new() };
    h.run_mobile_plugin::<PairedList>("listPaired", ()).map(|l| l.devices).unwrap_or_default()
}

/// Nama tampilan, mis. "RPP02N (66:22:3D:11:AA:01)". Format ini juga yang dikenali `resolve`.
pub fn display_name(d: &PairedDevice) -> String {
    format!("{} ({})", d.name, d.address)
}

/// Ambil alamat MAC dari "Nama (AA:BB:CC:DD:EE:FF)" atau alamat polos.
pub fn address_from_name(name: &str) -> Option<String> {
    let inner = match (name.rfind('('), name.rfind(')')) {
        (Some(open), Some(close)) if close > open => &name[open + 1..close],
        _ => name,
    };
    let inner = inner.trim();
    let parts: Vec<&str> = inner.split(':').collect();
    let valid = parts.len() == 6 && parts.iter().all(|p| p.len() == 2 && p.bytes().all(|b| b.is_ascii_hexdigit()));
    valid.then(|| inner.to_ascii_uppercase())
}

#[derive(Serialize)]
struct PrintArgs<'a> {
    address: &'a str,
    data: String,
}

pub struct AndroidBtPrinter {
    address: String,
}

impl AndroidBtPrinter {
    pub fn new(address: String) -> Self {
        Self { address }
    }
}

impl Printer for AndroidBtPrinter {
    fn print(&self, data: &[u8]) -> Result<(), PrintError> {
        use base64::Engine;
        let h = crate::android::handle().ok_or_else(|| PrintError::Connect("Modul Bluetooth belum siap".into()))?;
        let args = PrintArgs { address: &self.address, data: base64::engine::general_purpose::STANDARD.encode(data) };
        h.run_mobile_plugin::<serde_json::Value>("print", args).map(|_| ()).map_err(|e| match e {
            tauri::plugin::mobile::PluginInvokeError::InvokeRejected(r) => {
                let msg = r.message.unwrap_or_else(|| "Gagal mencetak lewat Bluetooth".into());
                if r.code.as_deref() == Some("send") { PrintError::Send(msg) } else { PrintError::Connect(msg) }
            }
            other => PrintError::Connect(other.to_string()),
        })
    }

    fn id(&self) -> String {
        self.address.clone()
    }

    fn kind(&self) -> PrinterKind {
        PrinterKind::Bluetooth
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_address() {
        assert_eq!(address_from_name("RPP02N (66:22:3d:11:aa:01)").as_deref(), Some("66:22:3D:11:AA:01"));
        assert_eq!(address_from_name("66:22:3D:11:AA:01").as_deref(), Some("66:22:3D:11:AA:01"));
        assert_eq!(address_from_name("POS-80C"), None);
        assert_eq!(address_from_name("Printer (COM9)"), None);
    }
}
