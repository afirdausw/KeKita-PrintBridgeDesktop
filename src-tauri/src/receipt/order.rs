//! Tiket pesanan "order" untuk dapur/bar: tanpa harga, meja huruf besar, item mudah dibaca.
//! Memakai JSON yang sama dengan bill (`data` + `items`), dengan `tipe: "order"`.

use super::ReceiptSettings;
use super::bill::Payload;
use super::java::{Obj, str_field};
use serde_json::Value;

const ALIGN_LEFT: &[u8] = &[0x1B, 0x61, 0x00];
const ALIGN_CENTER: &[u8] = &[0x1B, 0x61, 0x01];
/// ESC ! n: 0x00 normal, 0x10 tinggi ganda, 0x30 tinggi + lebar ganda.
const FONT_NORMAL: &[u8] = &[0x1B, 0x21, 0x00];
const FONT_TALL: &[u8] = &[0x1B, 0x21, 0x10];
const FONT_BIG: &[u8] = &[0x1B, 0x21, 0x30];

/// Field wajib untuk tiket dapur (harga tidak wajib).
pub fn validate(root: &Obj, p: &Payload, require_queue_id: bool) -> Vec<String> {
    let mut missing = Vec::new();
    if require_queue_id && super::queue_id(root).is_none() {
        missing.push("id".into());
    }
    if p.raw_items().is_empty() {
        missing.push("items".into());
    }
    for (i, it) in p.raw_items().iter().enumerate() {
        let Some(it) = it.as_object() else {
            missing.push(format!("items[{i}]"));
            continue;
        };
        for key in ["nama_produk", "jumlah_produk"] {
            if it.get(key).is_none_or(Value::is_null) {
                missing.push(format!("items[{i}].{key}"));
            }
        }
    }
    missing
}

/// Pecah teks per kata supaya muat `width` karakter; baris lanjutan diberi `indent`.
fn wrap(text: &str, width: usize, indent: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let limit = if lines.is_empty() { width } else { width - indent };
        let mut word = word.to_string();
        // Kata yang lebih panjang dari satu baris dipotong paksa.
        while word.chars().count() > limit {
            if !line.is_empty() {
                lines.push(std::mem::take(&mut line));
            }
            let head: String = word.chars().take(limit).collect();
            word = word.chars().skip(limit).collect();
            lines.push(head);
        }
        let limit = if lines.is_empty() { width } else { width - indent };
        let needed = line.chars().count() + usize::from(!line.is_empty()) + word.chars().count();
        if !line.is_empty() && needed > limit {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(&word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    let pad = " ".repeat(indent);
    lines.into_iter().enumerate().map(|(i, l)| if i == 0 { l } else { format!("{pad}{l}") }).collect()
}

/// "2026-12-05" → "05-12-2026"; format lain dibiarkan.
fn short_date(date: &str) -> String {
    let c: Vec<char> = date.chars().collect();
    if c.len() >= 10 && c[4] == '-' && c[7] == '-' {
        let part = |a: usize, b: usize| c[a..b].iter().collect::<String>();
        format!("{}-{}-{}", part(8, 10), part(5, 7), part(0, 4))
    } else {
        date.to_string()
    }
}

pub fn render(root: &Obj, p: &Payload, width: usize, s: &ReceiptSettings) -> Vec<u8> {
    let indo = s.indonesian();
    let tr = |id: &'static str, en: &'static str| if indo { id } else { en };
    let data = root.get("data").and_then(Value::as_object).unwrap_or(root);
    let mut out: Vec<u8> = Vec::new();
    let text = |out: &mut Vec<u8>, s: &str| out.extend_from_slice(s.as_bytes());

    // Judul besar: nomor meja (atau "PESANAN" kalau tanpa meja).
    let table = p.table.trim();
    let table = table.parse::<i32>().map(|n| n.to_string()).unwrap_or_else(|_| table.to_string());
    out.extend_from_slice(ALIGN_CENTER);
    out.extend_from_slice(FONT_BIG);
    if table.is_empty() {
        text(&mut out, &format!("{}\n", tr("PESANAN", "ORDER")));
    } else {
        text(&mut out, &format!("{} {table}\n", tr("MEJA", "TABLE")));
    }
    out.extend_from_slice(FONT_NORMAL);
    text(&mut out, &format!("{}\n", tr("Pesanan Dapur", "Kitchen Order")));
    out.extend_from_slice(ALIGN_LEFT);
    text(&mut out, &format!("{}\n", "-".repeat(width)));

    let label = |name: &str| format!("{name:<8}: ");
    if !p.invoice.is_empty() {
        let mut invoice = p.invoice.clone();
        if s.hash_invoice {
            invoice = format!("#{invoice}");
        }
        text(&mut out, &format!("{}{invoice}\n", label("No")));
    }
    let time: String = p.time.chars().take(5).collect();
    let when = format!("{} {time}", short_date(&p.date));
    if !when.trim().is_empty() {
        text(&mut out, &format!("{}{}\n", label(tr("Waktu", "Time")), when.trim()));
    }
    let mut waiter = str_field(data, "nama_pelayan");
    if waiter.is_empty() {
        waiter = p.cashier.clone();
    }
    if !waiter.is_empty() {
        text(&mut out, &format!("{}{waiter}\n", label(tr("Pelayan", "Waiter"))));
    }
    text(&mut out, &format!("{}\n", "-".repeat(width)));

    // Item: huruf tinggi supaya mudah dibaca dari jarak jauh.
    let mut total_qty = 0i32;
    for it in &p.items {
        total_qty = total_qty.wrapping_add(it.qty);
        out.extend_from_slice(FONT_TALL);
        for line in wrap(&format!("{}x {}", it.qty, it.name), width, 3) {
            text(&mut out, &format!("{line}\n"));
        }
        out.extend_from_slice(FONT_NORMAL);
        if !it.variant.is_empty() {
            for line in wrap(&format!("- {}", it.variant), width - 3, 2) {
                text(&mut out, &format!("   {line}\n"));
            }
        }
        if !it.note.is_empty() {
            for line in wrap(&format!("* {}", it.note), width - 3, 2) {
                text(&mut out, &format!("   {line}\n"));
            }
        }
    }

    text(&mut out, &format!("{}\n", "-".repeat(width)));
    text(&mut out, &format!("{}: {total_qty}\n", tr("Total item", "Total items")));

    let mut note = str_field(data, "catatan");
    if note.is_empty() {
        note = str_field(data, "catatan_pesanan");
    }
    if !note.is_empty() {
        for line in wrap(&format!("{}: {note}", tr("Catatan", "Note")), width, 0) {
            text(&mut out, &format!("{line}\n"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_long_names() {
        assert_eq!(wrap("2x Nasi Goreng Kampung Spesial Telur", 20, 3), vec!["2x Nasi Goreng", "   Kampung Spesial", "   Telur"]);
        assert_eq!(wrap("abcdefghij", 4, 0), vec!["abcd", "efgh", "ij"]);
        assert_eq!(wrap("", 10, 0), Vec::<String>::new());
    }

    #[test]
    fn dates() {
        assert_eq!(short_date("2026-12-05"), "05-12-2026");
        assert_eq!(short_date("05/12"), "05/12");
    }
}
