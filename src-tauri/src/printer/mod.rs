//! Jenis-jenis printer dan cara memilihnya dari nama.

mod network;
mod serial;
mod spooler;
pub mod discovery;

use serde::Serialize;
use std::net::Ipv4Addr;

pub use network::NetworkPrinter;
pub use serial::SerialPrinter;
pub use spooler::SpoolerPrinter;

pub const VIRTUAL_NAME: &str = "Virtual Printer (Simulasi/Preview)";

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum PrinterKind {
    Virtual,
    Bluetooth,
    Serial,
    Usb,
    Lan,
}

/// Kegagalan cetak, dibedakan supaya percobaan ulang tidak membuat struk tercetak dua kali.
#[derive(Debug, Clone, PartialEq)]
pub enum PrintError {
    /// Printer belum terhubung / tidak bisa dibuka. Belum ada data terkirim, aman dicoba ulang.
    Connect(String),
    /// Gagal di tengah pengiriman. Sebagian data mungkin sudah tercetak, jangan diulang.
    Send(String),
}

impl PrintError {
    pub fn retryable(&self) -> bool {
        matches!(self, PrintError::Connect(_))
    }

    pub fn into_message(self) -> String {
        match self {
            PrintError::Connect(m) | PrintError::Send(m) => m,
        }
    }
}

pub trait Printer: Send + Sync {
    fn print(&self, data: &[u8]) -> Result<(), PrintError>;
    /// Nama unik perangkat (dipakai sebagai kunci antrean).
    fn id(&self) -> String;
    fn kind(&self) -> PrinterKind;
}

/// Printer simulasi: tidak mengirim apa pun, pratinjau ditampilkan oleh UI.
pub struct VirtualPrinter;

impl Printer for VirtualPrinter {
    fn print(&self, _data: &[u8]) -> Result<(), PrintError> {
        Ok(())
    }
    fn id(&self) -> String {
        VIRTUAL_NAME.into()
    }
    fn kind(&self) -> PrinterKind {
        PrinterKind::Virtual
    }
}

/// Pilih implementasi printer dari nama, dengan aturan yang sama seperti versi Java:
/// Virtual → `COMx ...` (serial/Bluetooth) → `ip[:port]` (LAN) → sisanya Windows Spooler.
pub fn resolve(name: &str) -> Box<dyn Printer> {
    let name = name.trim();
    if name.is_empty() || name.eq_ignore_ascii_case(VIRTUAL_NAME) {
        return Box::new(VirtualPrinter);
    }
    if let Some(port) = com_port(name) {
        let bluetooth = name.to_ascii_lowercase().contains("bluetooth");
        return Box::new(SerialPrinter::new(port.to_string(), bluetooth));
    }
    if let Some((ip, port)) = parse_network(name) {
        return Box::new(NetworkPrinter::new(ip, port));
    }
    Box::new(SpoolerPrinter::new(name.to_string()))
}

/// Ambil "COM9" dari "COM9 (Standard ...)". Harus `COM` + angka, supaya printer Windows
/// bernama mis. "Company PC" tidak salah dianggap port serial (bug di versi Java).
pub fn com_port(name: &str) -> Option<&str> {
    let first = name.split_whitespace().next()?;
    let is_com = first.len() > 3
        && first[..3].eq_ignore_ascii_case("COM")
        && first[3..].bytes().all(|b| b.is_ascii_digit());
    is_com.then_some(first)
}

/// `192.168.1.200` atau `192.168.1.200:9100` (port bawaan 9100).
pub fn parse_network(name: &str) -> Option<(Ipv4Addr, u16)> {
    let (host, port) = match name.split_once(':') {
        Some((h, p)) => (h, p.parse().ok()?),
        None => (name, 9100),
    };
    Some((host.parse().ok()?, port))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_like_java() {
        assert_eq!(resolve("").kind(), PrinterKind::Virtual);
        assert_eq!(resolve(VIRTUAL_NAME).kind(), PrinterKind::Virtual);
        let bt = resolve("COM9 (Standard Serial over Bluetooth link)");
        assert_eq!((bt.kind(), bt.id()), (PrinterKind::Bluetooth, "COM9".to_string()));
        assert_eq!(resolve("COM12").kind(), PrinterKind::Serial);
        let lan = resolve("192.168.1.200");
        assert_eq!((lan.kind(), lan.id()), (PrinterKind::Lan, "192.168.1.200:9100".to_string()));
        assert_eq!(resolve("192.168.1.200:9200").id(), "192.168.1.200:9200");
        assert_eq!(resolve("POS-80C").kind(), PrinterKind::Usb);
        assert_eq!(resolve("Company PC").kind(), PrinterKind::Usb);
    }

    #[test]
    fn short_names() {
        assert_eq!(short_name("COM9 (Standard Serial over Bluetooth link)"), "COM9");
        assert_eq!(short_name(VIRTUAL_NAME), "Virtual");
        assert_eq!(short_name("POS-80C"), "POS-80C");
    }
}

/// Nama pendek untuk kolom "Printer" di log, mis. "COM9 (Standard ...)" → "COM9".
pub fn short_name(name: &str) -> String {
    if name.eq_ignore_ascii_case(VIRTUAL_NAME) {
        return "Virtual".into();
    }
    com_port(name).unwrap_or(name).to_string()
}
