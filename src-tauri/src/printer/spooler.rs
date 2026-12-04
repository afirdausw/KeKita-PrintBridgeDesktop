//! Printer USB lewat Windows Print Spooler.
//! Data dikirim dengan datatype RAW supaya byte ESC/POS tidak diubah driver.

use super::{PrintError, Printer, PrinterKind};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Graphics::Printing::{
    ClosePrinter, DOC_INFO_1W, EndDocPrinter, EndPagePrinter, EnumPrintersW, GetDefaultPrinterW, OpenPrinterW,
    PRINTER_ENUM_CONNECTIONS, PRINTER_ENUM_LOCAL, PRINTER_HANDLE, PRINTER_INFO_4W, StartDocPrinterW, StartPagePrinter,
    WritePrinter,
};

pub struct SpoolerPrinter {
    name: String,
}

impl SpoolerPrinter {
    pub fn new(name: String) -> Self {
        Self { name }
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn from_wide(ptr: *const u16) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let mut len = 0;
    while unsafe { *ptr.add(len) } != 0 {
        len += 1;
    }
    String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(ptr, len) })
}

impl Printer for SpoolerPrinter {
    fn print(&self, data: &[u8]) -> Result<(), PrintError> {
        if !list().iter().any(|p| p.eq_ignore_ascii_case(&self.name)) {
            return Err(PrintError::Connect(format!("Printer Windows tidak ditemukan: {}", self.name)));
        }

        let name = wide(&self.name);
        let mut doc_name = wide("PrintBridge");
        let mut datatype = wide("RAW");

        unsafe {
            let mut handle = PRINTER_HANDLE::default();
            if OpenPrinterW(name.as_ptr(), &mut handle, null()) == 0 {
                return Err(PrintError::Connect(format!("Printer [{}] tidak bisa dibuka", self.name)));
            }

            let doc = DOC_INFO_1W {
                pDocName: doc_name.as_mut_ptr(),
                pOutputFile: null_mut(),
                pDatatype: datatype.as_mut_ptr(),
            };

            let result = (|| {
                if StartDocPrinterW(handle, 1, &doc) == 0 {
                    return Err(PrintError::Connect(format!("Printer [{}] menolak tugas cetak RAW", self.name)));
                }
                StartPagePrinter(handle);
                let mut written = 0u32;
                let ok = WritePrinter(handle, data.as_ptr().cast(), data.len() as u32, &mut written);
                EndPagePrinter(handle);
                EndDocPrinter(handle);
                if ok == 0 || written as usize != data.len() {
                    return Err(PrintError::Send(format!("Gagal mengirim data ke printer [{}]", self.name)));
                }
                Ok(())
            })();

            ClosePrinter(handle);
            result
        }
    }

    fn id(&self) -> String {
        self.name.to_lowercase()
    }

    fn kind(&self) -> PrinterKind {
        PrinterKind::Usb
    }
}

/// Daftar nama printer yang terpasang di Windows.
pub fn list() -> Vec<String> {
    let flags = PRINTER_ENUM_LOCAL | PRINTER_ENUM_CONNECTIONS;
    let mut needed = 0u32;
    let mut count = 0u32;
    unsafe {
        EnumPrintersW(flags, null(), 4, null_mut(), 0, &mut needed, &mut count);
        if needed == 0 {
            return Vec::new();
        }
        // Buffer u64 supaya alignment struct terjamin.
        let mut buf = vec![0u64; (needed as usize).div_ceil(8)];
        if EnumPrintersW(flags, null(), 4, buf.as_mut_ptr().cast(), needed, &mut needed, &mut count) == 0 {
            return Vec::new();
        }
        let infos = std::slice::from_raw_parts(buf.as_ptr().cast::<PRINTER_INFO_4W>(), count as usize);
        infos.iter().map(|i| from_wide(i.pPrinterName)).filter(|n| !n.is_empty()).collect()
    }
}

/// Printer default Windows (kalau ada).
pub fn default_printer() -> Option<String> {
    let mut len = 0u32;
    unsafe {
        GetDefaultPrinterW(null_mut(), &mut len);
        if len == 0 {
            return None;
        }
        let mut buf = vec![0u16; len as usize];
        if GetDefaultPrinterW(buf.as_mut_ptr(), &mut len) == 0 {
            return None;
        }
        Some(from_wide(buf.as_ptr())).filter(|s| !s.is_empty())
    }
}
