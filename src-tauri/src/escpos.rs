//! Perintah ESC/POS: test print, teks, logo raster, laci kasir, potong kertas.
//! Byte yang dihasilkan sama dengan versi Java.

use crate::config::PrinterConfig;

pub const INIT: [u8; 2] = [0x1B, 0x40];
pub const ALIGN_CENTER: [u8; 3] = [0x1B, 0x61, 0x01];
/// ESC p 0 25 250 — pulsa pembuka laci kasir.
pub const OPEN_DRAWER: [u8; 5] = [0x1B, 0x70, 0x00, 0x19, 0xFA];
/// GS V 65 1 — potong kertas (partial cut dengan feed).
pub const CUT: [u8; 4] = [0x1D, 0x56, 0x41, 0x01];

pub fn columns(paper: u8) -> usize {
    if paper == 80 { 48 } else { 32 }
}

pub fn test_payload(paper: u8, app_name: &str, version: &str) -> Vec<u8> {
    let divider = "*".repeat(columns(paper));
    let body = format!(
        "{divider}\nPRINT TEST\n{app_name}\nVersion: {version}\nPaper Size: {paper} mm\nStatus: OK\n{divider}\n\n\n"
    );
    let mut out = Vec::with_capacity(body.len() + 5);
    out.extend_from_slice(&INIT);
    out.extend_from_slice(&ALIGN_CENTER);
    out.extend(body.bytes().filter(u8::is_ascii));
    out
}

pub fn text_payload(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() + 4);
    out.extend_from_slice(&INIT);
    out.extend_from_slice(text.as_bytes());
    out.extend_from_slice(b"\n\n");
    out
}

/// Tambah logo (di depan), pulsa laci, dan potong kertas sesuai pengaturan.
pub fn decorate(payload: &[u8], opts: &PrinterConfig, paper: u8) -> (Vec<u8>, Option<String>) {
    let mut out = Vec::with_capacity(payload.len() + 16);
    let mut warning = None;

    if opts.enable_logo {
        let path = crate::config::resolve_path(&opts.logo_path);
        if path.exists() {
            let max_width = crate::logo::max_width(paper);
            match logo_raster(&path, max_width) {
                Ok(bytes) => out.extend(bytes),
                Err(e) => warning = Some(format!("Gagal memuat logo: {e}")),
            }
        }
    }
    out.extend_from_slice(payload);
    if opts.enable_cash_drawer {
        out.extend_from_slice(&OPEN_DRAWER);
    }
    if opts.auto_cut {
        out.extend_from_slice(&CUT);
    }
    (out, warning)
}

/// Gambar → raster 1-bit `GS v 0`, rata tengah, diakhiri line feed.
pub fn logo_raster(path: &std::path::Path, max_width: u32) -> Result<Vec<u8>, String> {
    let img = image::open(path).map_err(|e| e.to_string())?.to_rgba8();
    let img = crate::logo::flatten_and_fit(img, max_width);

    let (width, height) = img.dimensions();
    let width_bytes = width.div_ceil(8);
    let mut out = Vec::with_capacity(12 + (width_bytes * height) as usize);
    out.extend_from_slice(&ALIGN_CENTER);
    out.extend_from_slice(&[
        0x1D, 0x76, 0x30, 0x00,
        (width_bytes % 256) as u8, (width_bytes / 256) as u8,
        (height % 256) as u8, (height / 256) as u8,
    ]);
    for y in 0..height {
        for xb in 0..width_bytes {
            let mut b = 0u8;
            for bit in 0..8 {
                let x = xb * 8 + bit;
                if x < width && img.get_pixel(x, y)[0] < 128 {
                    b |= 1 << (7 - bit);
                }
            }
            out.push(b);
        }
    }
    out.push(0x0A);
    Ok(out)
}

/// Teks yang terbaca dari data ESC/POS (untuk pratinjau Virtual Printer).
/// Perintah ESC/GS/FS dilewati supaya tidak muncul sebagai karakter sampah.
pub fn printable_text(data: &[u8]) -> String {
    let mut text = Vec::with_capacity(data.len());
    let mut i = 0;
    while i < data.len() {
        let b = data[i];
        let next = data.get(i + 1).copied().unwrap_or(0);
        i += match b {
            0x1B => match next {
                b'@' | b'2' => 2,
                b'p' => 5,
                _ => 3,
            },
            0x1D => match next {
                b'V' if matches!(data.get(i + 2), Some(65 | 66 | 97 | 98)) => 4,
                b'v' => {
                    // GS v 0 m xL xH yL yH + data
                    let get = |k: usize| data.get(i + k).copied().unwrap_or(0) as usize;
                    8 + (get(4) + get(5) * 256) * (get(6) + get(7) * 256)
                }
                _ => 3,
            },
            0x1C => 3,
            _ => {
                text.push(b);
                1
            }
        };
    }
    String::from_utf8_lossy(&text)
        .chars()
        .filter(|c| *c == '\n' || !c.is_control())
        .collect::<String>()
        .trim_end()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_payload_matches_java() {
        let bytes = test_payload(80, "PrintBridge", "2.0.0");
        let stars = "*".repeat(48);
        let mut expected = vec![0x1B, 0x40, 0x1B, 0x61, 0x01];
        expected.extend(
            format!("{stars}\nPRINT TEST\nPrintBridge\nVersion: 2.0.0\nPaper Size: 80 mm\nStatus: OK\n{stars}\n\n\n").bytes(),
        );
        assert_eq!(bytes, expected);
        assert!(String::from_utf8_lossy(&test_payload(58, "A", "1")).contains(&format!("{}\n", "*".repeat(32))));
    }

    #[test]
    fn decorate_appends_drawer_then_cut() {
        let opts = PrinterConfig { enable_logo: false, enable_cash_drawer: true, auto_cut: true, ..Default::default() };
        let (out, warn) = decorate(b"X", &opts, 80);
        assert!(warn.is_none());
        assert_eq!(out, [b"X".as_slice(), &OPEN_DRAWER, &CUT].concat());
    }

    #[test]
    fn printable_text_skips_commands() {
        let mut data = text_payload("Halo\nDunia");
        data.extend_from_slice(&[0x1B, 0x61, 0x01]);
        data.extend_from_slice(&[0x1D, 0x76, 0x30, 0x00, 1, 0, 2, 0, 0x41, 0x42]); // raster 1x2 byte
        data.extend_from_slice(&OPEN_DRAWER);
        data.extend_from_slice(&CUT);
        data.extend_from_slice(b"Akhir");
        assert_eq!(printable_text(&data), "Halo\nDunia\n\nAkhir");
    }
}
