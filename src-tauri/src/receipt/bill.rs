//! Struk "bill": port `ReceiptPayload` + `ReceiptBuilder` dari PrintBridge Android (Java).
//! Kontrak JSON: docs/receipt-json.md.

use super::java::{Fmt, Obj, format_number, num_field, str_field};
use super::{ReceiptSettings, Template};
use md5::{Digest, Md5};
use serde_json::Value;

pub struct Item {
    pub name: String,
    pub variant: String,
    pub note: String,
    pub qty: i32,
    pub subtotal: i32,
}

/// Isi struk setelah default diterapkan (sama dengan `ReceiptPayload` Java).
pub struct Payload<'a> {
    root: &'a Obj,
    data: &'a Obj,
    raw_items: Vec<&'a Value>,
    pub invoice: String,
    pub date: String,
    pub time: String,
    pub table: String,
    pub cashier: String,
    pub payment: String,
    pub items: Vec<Item>,
    pub total_grand: i32,
    pub total_order: i32,
    pub total_discount: i32,
    pub total_deduction: i32,
    pub total_voucher: i32,
    pub total_service: i32,
    pub total_tax: i32,
    pub total: i32,
    pub rounding: i32,
    pub total_paid: i32,
    pub total_exchange: i32,
    pub header_override: String,
    pub footer_override: String,
}

impl<'a> Payload<'a> {
    /// Dua bentuk: `{"data": {...}, "items": [...]}` atau objek datar.
    pub fn parse(root: &'a Obj) -> Result<Self, String> {
        let (data, raw_items): (&Obj, Vec<&Value>) = if root.contains_key("data") && root.contains_key("items") {
            let data = root.get("data").and_then(Value::as_object).ok_or("Field \"data\" harus berupa objek")?;
            let items = root.get("items").and_then(Value::as_array).ok_or("Field \"items\" harus berupa array")?;
            (data, items.iter().collect())
        } else {
            let items = root.get("items").and_then(Value::as_array).map(|a| a.iter().collect()).unwrap_or_default();
            (root, items)
        };

        let mut payment = str_field(data, "pembayaran");
        if payment.trim().is_empty() {
            payment = str_field(data, "tipe_transaksi"); // fallback data dummy lama
        }

        let mut items = Vec::new();
        let mut items_sum = 0i32;
        for it in raw_items.iter().filter_map(|v| v.as_object()) {
            let item = Item {
                name: str_field(it, "nama_produk"),
                variant: str_field(it, "nama_varian"),
                note: str_field(it, "catatan_item"),
                qty: num_field(it, "jumlah_produk", 0),
                subtotal: num_field(it, "subtotal", 0),
            };
            items_sum = items_sum.wrapping_add(item.subtotal);
            items.push(item);
        }

        let total_grand = num_field(data, "total_harus_dibayar", 0);
        let header = str_field(root, "setting_header");
        let footer = str_field(root, "setting_footer");

        Ok(Self {
            root,
            data,
            invoice: str_field(data, "invoice"),
            date: str_field(data, "tanggal_transaksi"),
            time: str_field(data, "jam_transaksi"),
            table: str_field(data, "meja"),
            cashier: str_field(data, "nama_lengkap"),
            payment,
            items,
            total_grand,
            total_order: if data.contains_key("total_pesanan") { num_field(data, "total_pesanan", 0) } else { items_sum },
            total_discount: num_field(data, "total_diskon", 0),
            total_deduction: num_field(data, "total_diskon_potongan", 0),
            total_voucher: num_field(data, "total_potongan", 0),
            total_service: num_field(data, "total_service", 0),
            total_tax: num_field(data, "total_ppn", 0),
            total: if data.contains_key("total") { num_field(data, "total", 0) } else { total_grand },
            rounding: num_field(data, "nilai_pembulatan", 0),
            total_paid: if data.contains_key("total_bayar") {
                num_field(data, "total_bayar", 0)
            } else {
                num_field(data, "bayar", 0)
            },
            total_exchange: num_field(data, "total_kembali", 0),
            header_override: if header.is_empty() { str_field(data, "setting_header") } else { header },
            footer_override: if footer.is_empty() { str_field(data, "setting_footer") } else { footer },
            raw_items,
        })
    }

    /// Item mentah dari JSON (termasuk yang bukan objek), untuk validasi.
    pub fn raw_items(&self) -> &[&'a Value] {
        &self.raw_items
    }

    /// Field wajib yang hilang (kosong = valid). `require_queue_id`: baris antrean wajib punya "id".
    pub fn validate(&self, require_queue_id: bool) -> Vec<String> {
        let mut missing = Vec::new();
        if require_queue_id && super::queue_id(self.root).is_none() {
            missing.push("id".into());
        }
        if self.invoice.is_empty() {
            missing.push("invoice".into());
        }
        if self.data.get("total_harus_dibayar").is_none_or(Value::is_null) {
            missing.push("total_harus_dibayar".into());
        }
        if self.raw_items.is_empty() {
            missing.push("items".into());
        }
        for (i, v) in self.raw_items.iter().enumerate() {
            let Some(it) = v.as_object() else {
                missing.push(format!("items[{i}]"));
                continue;
            };
            for key in ["nama_produk", "jumlah_produk", "subtotal"] {
                if it.get(key).is_none_or(Value::is_null) {
                    missing.push(format!("items[{i}].{key}"));
                }
            }
        }
        missing
    }
}

/// MD5 → hex besar, 13 karakter pertama (opsi "Acak No Invoice").
fn randomize_invoice(invoice: &str) -> String {
    let digest = Md5::digest(invoice.as_bytes());
    let hex: String = digest.iter().map(|b| format!("{b:02X}")).collect();
    hex.chars().take(13).collect()
}

struct Labels {
    invoice: &'static str,
    time: &'static str,
    cashier: &'static str,
    table: &'static str,
    payment: &'static str,
    discount: &'static str,
    deduction: &'static str,
    voucher: &'static str,
    service: &'static str,
    tax: &'static str,
    rounding: &'static str,
    total_paid: &'static str,
    paid: &'static str,
    exchange: &'static str,
    unpaid: &'static str,
    paid_banner: &'static str,
}

fn labels(t: Template, indo: bool) -> Labels {
    use Template::*;
    let pick = |t3: &'static str, id1: &'static str, id2: &'static str, en1: &'static str, en2: &'static str| match (t, indo) {
        (T3, _) => t3,
        (T2, true) => id2,
        (T1, true) => id1,
        (T2, false) => en2,
        (T1, false) => en1,
    };
    let by_lang = |t3: &'static str, id: &'static str, en: &'static str| match (t, indo) {
        (T3, _) => t3,
        (_, true) => id,
        (_, false) => en,
    };
    Labels {
        invoice: pick("Kode Struk : ", "Invoice    : ", "Kode struk : ", "Invoice  : ", "Invoice : "),
        time: pick("Tanggal : ", "Waktu      : ", "Tanggal : ", "Time     : ", "Time : "),
        cashier: pick("Kasir : ", "Kasir      : ", "Kasir : ", "Cashier  : ", "Cashier : "),
        table: pick("No Meja : ", "Meja       : ", "No Meja : ", "Table    : ", "Table : "),
        payment: pick("Pembayaran: ", "Pembayaran : ", "Pembayaran: ", "Payment  : ", "Payment : "),
        discount: by_lang("Diskon", "Diskon", "Discount"),
        deduction: by_lang("Potongan", "Potongan", "Deduction"),
        voucher: by_lang("Potongan Voucher", "Potongan Voucher", "Voucher Discount"),
        service: by_lang("Service Charge (5%)", "Layanan (5%)", "Service Charge (5%)"),
        tax: "PPN (10%)",
        rounding: by_lang("Pembulatan", "Pembulatan", "Rounding"),
        total_paid: by_lang("Total", "TOTAL DIBAYAR", "TOTAL PAID"),
        paid: by_lang("Dibayar", "Dibayar", "Paid"),
        exchange: by_lang("kembali", "Kembali", "Exchange"),
        unpaid: by_lang("--- Tagihan Belum Dibayar ---", "--- Tagihan Belum Dibayar ---", "--- Unpaid Bill ---"),
        paid_banner: by_lang("** LUNAS **", "*** Lunas ***", "*** Paid ***"),
    }
}

/// Teks struk bill. Header/footer dari payload (kalau ada) sudah diterapkan di `s` oleh pemanggil.
pub fn render(p: &Payload, width: usize, s: &ReceiptSettings) -> String {
    use Template::*;
    let t = s.template;
    let t23 = matches!(t, T2 | T3);
    let l = labels(t, s.indonesian());
    let f = Fmt::new(width);
    let mut sb = String::new();

    let item_count: i32 = p.items.iter().map(|i| i.qty).fold(0, i32::wrapping_add);
    let lbl_subtotal = if t23 { format!("Subtotal x{item_count}") } else { "Subtotal".to_string() };

    // === HEADER ===
    sb += &f.center(&s.header_text);
    if t23 {
        sb.push('\n');
    } else {
        sb += &f.separator();
    }

    let mut invoice = p.invoice.clone();
    if s.randomize_invoice {
        invoice = randomize_invoice(&invoice);
    }
    if s.hash_invoice {
        invoice = format!("#{invoice}");
    }
    sb += &f.left(&format!("{}{invoice}", l.invoice));

    let has_table = !p.table.trim().is_empty();
    let short_time = || if p.time.chars().count() >= 5 { p.time.chars().take(5).collect() } else { p.time.clone() };
    match t {
        T3 => {
            let table = p.table.parse::<i32>().map(|m| m.to_string()).unwrap_or_else(|_| p.table.clone());
            let chars: Vec<char> = p.date.chars().collect();
            let date = if chars.len() >= 10 {
                let part = |a: usize, b: usize| chars[a..b].iter().collect::<String>();
                format!("{}-{}-{}", part(8, 10), part(5, 7), part(0, 4))
            } else {
                p.date.clone()
            };
            if has_table {
                sb += &f.left(&format!("{}{table}", l.table));
            }
            sb += &f.left(&format!("{}{date} {}", l.time, p.time));
            sb += &f.left(&format!("{}{}", l.cashier, p.cashier));
        }
        T2 => {
            if has_table {
                sb += &f.left(&format!("{}{}", l.table, p.table));
            }
            sb += &f.left(&format!("{}{} {}", l.time, p.date, short_time()));
            sb += &f.left(&format!("{}{}", l.cashier, p.cashier));
        }
        T1 => {
            sb += &f.left(&format!("{}{} {}", l.time, p.date, short_time()));
            sb += &f.left(&format!("{}{}", l.cashier, p.cashier));
            if has_table {
                sb += &f.left(&format!("{}{}", l.table, p.table));
            }
        }
    }

    let payment = &p.payment;
    let lower = payment.to_lowercase();
    let card_or_edc = ["card", "edc", "qris", "kartu", "transfer"].iter().any(|k| lower.contains(k));

    if t == T1 && !payment.trim().is_empty() {
        sb += &f.left(&format!("{}{payment}", l.payment));
    }
    sb += &f.separator();

    // === ITEM ===
    for it in &p.items {
        let mut name = it.name.clone();
        if !it.variant.is_empty() {
            name = format!("{name} - {}", it.variant);
        }
        if t23 {
            sb += &f.format_item_t2(&name, it.qty, it.subtotal);
        } else {
            sb += &f.format_item(&name, it.qty, it.subtotal);
        }
        sb.push('\n');
        if !it.note.is_empty() {
            if t23 {
                sb += &f.left(&format!("({})", it.note));
            } else {
                sb += &f.sub_line(&it.note);
            }
        }
    }

    // === TOTAL ===
    let mut total_paid = p.total_paid;
    if card_or_edc && total_paid == 0 {
        total_paid = p.total_grand; // bayar pakai kartu: samakan dengan total yang harus dibayar
    }
    let num = |n: i32| format_number(&n.to_string());

    sb += &f.separator();
    sb += &f.line(&lbl_subtotal, &num(p.total_order));
    if p.total_discount > 0 {
        sb += &f.line(l.discount, &num(p.total_discount));
    }
    if p.total_deduction > 0 {
        sb += &f.line(l.deduction, &num(p.total_deduction));
    }
    if p.total_voucher > 0 {
        sb += &f.line(l.voucher, &num(p.total_voucher));
    }
    if p.total_service > 0 {
        sb += &f.line(l.service, &num(p.total_service));
    }
    if p.total_tax > 0 {
        sb += &f.line(l.tax, &num(p.total_tax));
    }
    if t != T3 && p.total != p.total_grand {
        sb += &f.line("Total", &num(p.total));
    }
    if p.rounding != 0 {
        sb += &f.line(l.rounding, &num(p.rounding));
    }

    sb += &f.separator();
    sb += &f.line(l.total_paid, &num(p.total_grand));

    match t {
        T3 => {
            let method = if payment.is_empty() { "Tunai" } else { payment.as_str() };
            sb += &f.line(method, &num(total_paid));
            // Java: `pembayaran != null || ...` selalu benar, jadi baris kembali selalu tercetak.
            sb += &f.line(l.exchange, &num(p.total_exchange));
        }
        T2 if card_or_edc => {
            sb += &f.line(payment, &num(total_paid));
            sb += &f.line(l.exchange, "0");
        }
        _ => {
            if total_paid != 0 {
                sb += &f.line(l.paid, &num(total_paid));
            }
            if p.total_exchange > 0 {
                sb += &f.line(l.exchange, &num(p.total_exchange));
            }
        }
    }

    if !t23 {
        sb += &f.separator();
    }
    sb.push('\n');

    if payment.trim().is_empty() {
        sb += &f.center(&format!("{}\n", l.unpaid));
    } else {
        sb += &f.center(&format!("{}\n", l.paid_banner));
    }
    if t == T3 {
        sb.push('\n');
    }
    sb += &f.center(&s.footer_text);
    if t == T3 {
        sb.push('\n');
    }
    sb
}
