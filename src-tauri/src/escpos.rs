//! Perintah ESC/POS: test print, teks, logo raster, laci kasir, potong kertas.
//! Byte yang dihasilkan sama dengan versi Java.

use crate::config::PrinterConfig;

pub const INIT: [u8; 2] = [0x1B, 0x40];
pub const ALIGN_CENTER: [u8; 3] = [0x1B, 0x61, 0x01];
/// ESC p 0 25 250 — pulsa pembuka laci kasir.
pub const OPEN_DRAWER: [u8; 5] = [0x1B, 0x70, 0x00, 0x19, 0xFA];
/// GS V 65 1 — potong kertas (partial cut dengan feed).
pub const CUT: [u8; 4] = [0x1D, 0x56, 0x41, 0x01];

/// ESC d n — cetak isi buffer lalu feed n baris.
pub fn feed_lines(n: u8) -> [u8; 3] {
    [0x1B, 0x64, n]
}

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
/// Dengan auto cut, baris kosong di akhir payload diganti jarak dari pengaturan (`cut_feed_lines`), supaya panjang
/// potongan sama untuk semua jenis cetakan dan bisa disesuaikan dengan jarak kepala cetak ke pisau tiap printer.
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
    let body = if opts.auto_cut {
        let end = payload.iter().rposition(|b| *b != b'\n').map_or(0, |i| i + 1);
        &payload[..end]
    } else {
        payload
    };
    out.extend_from_slice(body);
    if opts.enable_cash_drawer {
        out.extend_from_slice(&OPEN_DRAWER);
    }
    if opts.auto_cut {
        // Selalu dikirim (juga n = 0): ESC d mencetak baris terakhir yang masih di buffer.
        out.extend_from_slice(&feed_lines(opts.cut_feed_lines.min(crate::config::MAX_CUT_FEED_LINES)));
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

pub const ALIGN_LEFT: [u8; 3] = [0x1B, 0x61, 0x00];
/// Batas isi QR (byte). Lebih dari ini QR terlalu rapat untuk kertas thermal.
pub const MAX_QR_BYTES: usize = 1000;
/// Batas isi barcode CODE128 supaya masih muat di kertas 58 mm.
pub const MAX_BARCODE_CHARS: usize = 40;

/// QR code (GS ( k, model 2, koreksi error M), rata tengah.
pub fn qr_code(content: &str, paper: u8) -> Result<Vec<u8>, String> {
    let bytes = content.as_bytes();
    if bytes.is_empty() {
        return Err("Isi QR tidak boleh kosong.".into());
    }
    if bytes.len() > MAX_QR_BYTES {
        return Err(format!("Isi QR terlalu panjang (maks. {MAX_QR_BYTES} karakter)."));
    }
    let module_size = if paper == 80 { 6 } else { 5 };
    let len = bytes.len() + 3;

    let mut out = Vec::with_capacity(bytes.len() + 40);
    out.extend_from_slice(&ALIGN_CENTER);
    out.extend_from_slice(&[0x1D, 0x28, 0x6B, 0x04, 0x00, 0x31, 0x41, 0x32, 0x00]); // model 2
    out.extend_from_slice(&[0x1D, 0x28, 0x6B, 0x03, 0x00, 0x31, 0x43, module_size]); // ukuran modul
    out.extend_from_slice(&[0x1D, 0x28, 0x6B, 0x03, 0x00, 0x31, 0x45, 0x31]); // koreksi error M
    out.extend_from_slice(&[0x1D, 0x28, 0x6B, (len % 256) as u8, (len / 256) as u8, 0x31, 0x50, 0x30]);
    out.extend_from_slice(bytes); // simpan isi
    out.extend_from_slice(&[0x1D, 0x28, 0x6B, 0x03, 0x00, 0x31, 0x51, 0x30]); // cetak
    out.push(0x0A);
    out.extend_from_slice(&ALIGN_LEFT);
    Ok(out)
}

/// Barcode CODE128 (GS k 73), teks angka di bawahnya, rata tengah.
pub fn barcode128(content: &str) -> Result<Vec<u8>, String> {
    if content.is_empty() {
        return Err("Isi barcode tidak boleh kosong.".into());
    }
    if content.chars().count() > MAX_BARCODE_CHARS {
        return Err(format!("Isi barcode terlalu panjang (maks. {MAX_BARCODE_CHARS} karakter)."));
    }
    if !content.bytes().all(|b| (32..=126).contains(&b)) {
        return Err("Barcode hanya boleh berisi huruf, angka, dan simbol ASCII.".into());
    }
    // Code set B; "{" harus ditulis "{{" di CODE128 ESC/POS.
    let mut payload = b"{B".to_vec();
    payload.extend(content.replace('{', "{{").bytes());

    let mut out = Vec::with_capacity(payload.len() + 20);
    out.extend_from_slice(&ALIGN_CENTER);
    out.extend_from_slice(&[0x1D, 0x48, 0x02]); // teks di bawah barcode
    out.extend_from_slice(&[0x1D, 0x68, 80]); // tinggi 80 dot
    out.extend_from_slice(&[0x1D, 0x77, 0x02]); // lebar garis
    out.extend_from_slice(&[0x1D, 0x6B, 73, payload.len() as u8]);
    out.extend_from_slice(&payload);
    out.push(0x0A);
    out.extend_from_slice(&ALIGN_LEFT);
    Ok(out)
}

/// Penanda QR/barcode di pratinjau Virtual Printer, mis. "[QR: https://...]".
fn push_marker(text: &mut Vec<u8>, label: &str, content: &[u8]) {
    if text.last().is_some_and(|b| *b != b'\n') {
        text.push(b'\n');
    }
    text.extend_from_slice(format!("[{label}: ").as_bytes());
    text.extend_from_slice(content);
    text.extend_from_slice(b"]\n");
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
            0x1D => {
                let get = |k: usize| data.get(i + k).copied().unwrap_or(0) as usize;
                let slice = |from: usize, len: usize| {
                    let start = (i + from).min(data.len());
                    &data[start..(start + len).min(data.len())]
                };
                match next {
                    b'V' if matches!(data.get(i + 2), Some(65 | 66 | 97 | 98)) => 4,
                    // GS v 0 m xL xH yL yH + data (gambar raster)
                    b'v' => 8 + (get(4) + get(5) * 256) * (get(6) + get(7) * 256),
                    // GS ( k pL pH cn fn ... (QR). Fungsi 0x50 = simpan isi QR.
                    b'(' if get(2) == b'k' as usize => {
                        let len = get(3) + get(4) * 256;
                        if get(6) == 0x50 {
                            push_marker(&mut text, "QR", slice(8, len.saturating_sub(3)));
                        }
                        5 + len
                    }
                    // GS k m n data (barcode format B, m >= 65). Awalan "{B" milik CODE128 dibuang.
                    b'k' if get(2) >= 65 => {
                        let n = get(3);
                        let raw = slice(4, n);
                        push_marker(&mut text, "BARCODE", raw.strip_prefix(b"{B").unwrap_or(raw));
                        4 + n
                    }
                    _ => 3,
                }
            }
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
        assert_eq!(out, [b"X".as_slice(), &OPEN_DRAWER, &feed_lines(4), &CUT].concat());
    }

    #[test]
    fn decorate_replaces_trailing_newlines_with_cut_feed() {
        let opts = PrinterConfig { enable_logo: false, auto_cut: true, cut_feed_lines: 2, ..Default::default() };
        let (out, _) = decorate(b"A\nB\n\n\n\n", &opts, 80);
        assert_eq!(out, [b"A\nB".as_slice(), &feed_lines(2), &CUT].concat());

        // n = 0 tetap mengirim ESC d supaya baris terakhir tercetak; nilai di atas batas di-clamp.
        let zero = PrinterConfig { cut_feed_lines: 0, ..opts.clone() };
        assert_eq!(decorate(b"X\n", &zero, 80).0, [b"X".as_slice(), &feed_lines(0), &CUT].concat());
        let big = PrinterConfig { cut_feed_lines: 20, ..opts };
        assert!(decorate(b"X", &big, 80).0.ends_with(&[feed_lines(8).as_slice(), &CUT].concat()));
    }

    #[test]
    fn decorate_without_cut_keeps_payload() {
        let opts = PrinterConfig { enable_logo: false, auto_cut: false, cut_feed_lines: 2, ..Default::default() };
        assert_eq!(decorate(b"X\n\n\n", &opts, 80).0, b"X\n\n\n");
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

    #[test]
    fn qr_code_bytes() {
        let out = qr_code("ABC", 80).unwrap();
        // simpan data: GS ( k pL=6 pH=0 31 50 30 "ABC"
        let store = [0x1D, 0x28, 0x6B, 0x06, 0x00, 0x31, 0x50, 0x30, b'A', b'B', b'C'];
        assert!(out.windows(store.len()).any(|w| w == store));
        assert!(out.windows(8).any(|w| w == [0x1D, 0x28, 0x6B, 0x03, 0x00, 0x31, 0x43, 6]));
        assert!(qr_code("ABC", 58).unwrap().windows(8).any(|w| w == [0x1D, 0x28, 0x6B, 0x03, 0x00, 0x31, 0x43, 5]));
        assert!(qr_code("", 80).is_err());
        assert!(qr_code(&"x".repeat(MAX_QR_BYTES + 1), 80).is_err());
    }

    #[test]
    fn barcode_bytes() {
        let out = barcode128("INV-001").unwrap();
        let cmd = [0x1D, 0x6B, 73, 9, b'{', b'B', b'I', b'N', b'V', b'-', b'0', b'0', b'1'];
        assert!(out.windows(cmd.len()).any(|w| w == cmd));
        // "{" di-escape menjadi "{{" (aturan CODE128 ESC/POS); panjang n ikut bertambah.
        let escaped = [0x1D, 0x6B, 73, 6, b'{', b'B', b'a', b'{', b'{', b'b'];
        assert!(barcode128("a{b").unwrap().windows(escaped.len()).any(|w| w == escaped));
        assert!(barcode128("").is_err());
        assert!(barcode128("ÄÖ").is_err());
        assert!(barcode128(&"1".repeat(MAX_BARCODE_CHARS + 1)).is_err());
    }

    #[test]
    fn preview_shows_qr_and_barcode() {
        let mut data = text_payload("Total 48.000");
        data.extend(qr_code("https://kekita.id/s/1", 80).unwrap());
        data.extend(barcode128("INV-001").unwrap());
        data.extend_from_slice(&CUT);
        assert_eq!(printable_text(&data), "Total 48.000\n\n[QR: https://kekita.id/s/1]\n\n[BARCODE: INV-001]");
    }
}
