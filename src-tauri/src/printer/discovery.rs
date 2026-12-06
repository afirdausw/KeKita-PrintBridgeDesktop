//! Deteksi printer: Virtual, port COM (serial/Bluetooth), Windows Spooler, dan printer LAN dari config.

use super::{PrinterKind, VIRTUAL_NAME, parse_network};
use crate::config::Config;
use serde::Serialize;
#[cfg(windows)]
use std::ptr::{null, null_mut};
#[cfg(windows)]
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    DIGCF_PRESENT, GUID_DEVCLASS_PORTS, SP_DEVINFO_DATA, SPDRP_FRIENDLYNAME, SetupDiDestroyDeviceInfoList,
    SetupDiEnumDeviceInfo, SetupDiGetClassDevsW, SetupDiGetDeviceRegistryPropertyW,
};

#[derive(Serialize, Clone, Debug)]
pub struct PrinterInfo {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: PrinterKind,
    pub detail: String,
    /// Nama field sama dengan respons `/printers` versi Java.
    #[serde(rename = "default")]
    pub is_default: bool,
    /// Perangkat yang kemungkinan bukan printer (mis. headset Bluetooth). UI menaruhnya di grup terpisah.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub other: bool,
}

pub struct ComPort {
    /// Contoh: "COM9"
    pub port: String,
    /// Contoh: "Standard Serial over Bluetooth link"
    pub description: String,
}

impl ComPort {
    /// Format nama sama dengan versi Java: "COM9 (Standard Serial over Bluetooth link)".
    pub fn display_name(&self) -> String {
        if self.description.is_empty() || self.description.eq_ignore_ascii_case(&self.port) {
            self.port.clone()
        } else {
            format!("{} ({})", self.port, self.description)
        }
    }
}

/// Port COM yang ada, lengkap dengan nama ramah dari Device Manager.
#[cfg(windows)]
pub fn com_ports() -> Vec<ComPort> {
    let mut ports = Vec::new();
    unsafe {
        let set = SetupDiGetClassDevsW(&GUID_DEVCLASS_PORTS, null(), null_mut(), DIGCF_PRESENT);
        if set as isize == -1 {
            return ports;
        }
        let mut info: SP_DEVINFO_DATA = std::mem::zeroed();
        info.cbSize = size_of::<SP_DEVINFO_DATA>() as u32;
        let mut index = 0;
        while SetupDiEnumDeviceInfo(set, index, &mut info) != 0 {
            index += 1;
            let mut buf = [0u16; 512];
            let mut required = 0u32;
            let ok = SetupDiGetDeviceRegistryPropertyW(
                set,
                &info,
                SPDRP_FRIENDLYNAME,
                null_mut(),
                buf.as_mut_ptr().cast(),
                (buf.len() * 2) as u32,
                &mut required,
            );
            if ok == 0 {
                continue;
            }
            let len = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
            let friendly = String::from_utf16_lossy(&buf[..len]);
            if let Some(port) = parse_friendly(&friendly) {
                ports.push(port);
            }
        }
        SetupDiDestroyDeviceInfoList(set);
    }
    ports.sort_by_key(|p| p.port[3..].parse::<u32>().unwrap_or(u32::MAX));
    ports
}

/// "Standard Serial over Bluetooth link (COM9)" → COM9 + deskripsi. Port LPT diabaikan.
#[cfg(windows)]
fn parse_friendly(friendly: &str) -> Option<ComPort> {
    let open = friendly.rfind('(')?;
    let port = friendly[open + 1..].trim_end_matches(')').trim();
    if !port.to_ascii_uppercase().starts_with("COM") {
        return None;
    }
    Some(ComPort { port: port.to_ascii_uppercase(), description: friendly[..open].trim().to_string() })
}

pub fn all(config: &Config) -> Vec<PrinterInfo> {
    let configured = config.printer.default_printer.trim();
    let mut list = vec![PrinterInfo {
        name: VIRTUAL_NAME.into(),
        kind: PrinterKind::Virtual,
        detail: "Pratinjau di layar, tanpa kertas".into(),
        is_default: configured.eq_ignore_ascii_case(VIRTUAL_NAME),
        other: false,
    }];

    #[cfg(windows)]
    add_windows_printers(&mut list, configured);

    #[cfg(target_os = "android")]
    for d in super::android_bt::paired() {
        let name = super::android_bt::display_name(&d);
        list.push(PrinterInfo {
            is_default: !configured.is_empty()
                && super::android_bt::address_from_name(configured).as_deref() == Some(d.address.to_ascii_uppercase().as_str()),
            name,
            kind: PrinterKind::Bluetooth,
            detail: "Bluetooth SPP".into(),
            other: d.is_other(),
        });
    }

    for name in &config.printer.network_printers {
        if let Some((_, port)) = parse_network(name) {
            list.push(PrinterInfo {
                name: name.clone(),
                kind: PrinterKind::Lan,
                detail: format!("Jaringan · TCP {port}"),
                is_default: name.eq_ignore_ascii_case(configured),
                other: false,
            });
        }
    }
    list
}

/// Port COM (serial/Bluetooth) dan printer Windows Spooler.
#[cfg(windows)]
fn add_windows_printers(list: &mut Vec<PrinterInfo>, configured: &str) {
    use super::spooler;
    let configured_port = configured.split_whitespace().next().unwrap_or("");

    for p in com_ports() {
        let bluetooth = p.description.to_ascii_lowercase().contains("bluetooth");
        list.push(PrinterInfo {
            is_default: !configured.is_empty() && p.port.eq_ignore_ascii_case(configured_port),
            name: p.display_name(),
            kind: if bluetooth { PrinterKind::Bluetooth } else { PrinterKind::Serial },
            detail: format!("{} · 9600 baud", if bluetooth { "Bluetooth SPP" } else { "Serial" }),
            other: false,
        });
    }

    let system_default = spooler::default_printer();
    for name in spooler::list() {
        let is_default = if configured.is_empty() {
            system_default.as_deref() == Some(name.as_str())
        } else {
            name.eq_ignore_ascii_case(configured)
        };
        list.push(PrinterInfo { name, kind: PrinterKind::Usb, detail: "Windows Spooler · RAW".into(), is_default, other: false });
    }
}
