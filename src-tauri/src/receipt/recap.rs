//! Struk "recap" (laporan penjualan per shift): port `PrinterService.handleRecapPayloadJson` (Java).

use super::ReceiptSettings;
use super::java::{Fmt, Obj, format_number, opt_int, opt_object, opt_string, parse_digits};
use serde_json::Value;

/// Header/footer dari payload recap hanya dibaca di root (beda dengan bill).
pub fn header_footer_override(root: &Obj) -> (Option<String>, Option<String>) {
    let pick = |key: &str| {
        let v = opt_string(root, key, "");
        (!v.trim().is_empty() && !v.eq_ignore_ascii_case("null")).then_some(v)
    };
    (pick("setting_header"), pick("setting_footer"))
}

pub fn render(data: &Obj, width: usize, s: &ReceiptSettings) -> String {
    let indo = s.indonesian();
    let tr = |id: &'static str, en: &'static str| if indo { id } else { en };
    let f = Fmt::new(width);
    let mut sb = String::new();
    let num = |v: &str| format_number(v);
    let num_i = |n: i32| format_number(&n.to_string());

    sb += &f.center(&s.header_text);
    sb += &f.separator();

    sb += &f.center(&format!("{}\n", tr("LAPORAN PENJUALAN", "SALES REPORT")));
    let laporan = opt_object(data, "laporan");
    if let Some(lap) = laporan {
        sb += &f.left(&format!("{}{}", tr("Dari   : ", "From   : "), opt_string(lap, "waktu_awal", "-")));
        sb += &f.left(&format!("{}{}", tr("Sampai : ", "To     : "), opt_string(lap, "waktu_akhir", "-")));
    }
    sb += &f.separator();

    // === PENJUALAN ===
    if let Some(penjualan) = opt_object(data, "penjualan") {
        sb += &f.center(tr("PENJUALAN", "SALES"));

        if let Some(items) = penjualan.get("items").and_then(Value::as_array) {
            // Kelompokkan per jenis produk, urutan kemunculan dipertahankan.
            let mut groups: Vec<(String, Vec<&Obj>)> = Vec::new();
            for it in items.iter().filter_map(Value::as_object) {
                let mut jenis = opt_string(it, "jenis_produk", "").trim().to_string();
                if jenis.is_empty() {
                    jenis = tr("Lainnya", "Others").into();
                }
                match groups.iter_mut().find(|(k, _)| *k == jenis) {
                    Some((_, list)) => list.push(it),
                    None => groups.push((jenis, vec![it])),
                }
            }
            for (jenis, list) in groups {
                sb += &f.left(&format!("\n== {} ==", jenis.to_uppercase()));
                for it in list {
                    let mut name = opt_string(it, "produk_nama", "");
                    let varian = opt_string(it, "produk_varian", "");
                    if !varian.trim().is_empty() && varian != "null" {
                        name = format!("{name} - {varian}");
                    }
                    let qty = parse_digits(&opt_string(it, "jumlah", "0"));
                    let subtotal = parse_digits(&opt_string(it, "subtotal", "0"));
                    sb += &f.format_item(&name, qty, subtotal);
                    sb.push('\n');
                }
            }
        }

        sb += &f.separator();
        if let Some(lap) = laporan {
            sb += &f.center(&opt_string(lap, "tanggal", "-"));
            sb += &f.center(&format!("{} - {}", opt_string(lap, "waktu_awal", "-"), opt_string(lap, "waktu_akhir", "-")));
        }
        let field = |k: &str| num(&opt_string(penjualan, k, "0"));
        sb += &f.line("Subtotal", &field("subtotal"));
        sb += &f.line(tr("Diskon", "Discount"), &field("diskon"));
        sb += &f.line(tr("Potongan", "Voucher Discount"), &field("potongan"));
        sb += &f.line("Service (5%)", &field("service"));
        sb += &f.line(tr("PPN (10%)", "Tax (10%)"), &field("ppn"));
        sb += &f.line(tr("Pembulatan", "Rounding"), &field("pembulatan"));
        sb += &f.separator();
        sb += &f.line("TOTAL", &field("total"));
    }

    // === PENERIMAAN AKTUAL ===
    if let Some(aktual) = opt_object(data, "penerimaan_aktual") {
        sb += &f.separator();
        sb += &f.center(tr("PENERIMAAN AKTUAL", "ACTUAL RECEIPT"));
        let tunai = opt_int(aktual, "tunai", 0);
        if tunai > 0 {
            sb += &f.line(tr("Tunai", "Cash"), &num_i(tunai));
        }
        let qris = opt_int(aktual, "qris", 0);
        if qris > 0 {
            sb += &f.line("QRIS", &num_i(qris));
        }
        for (prefix, key) in [("EDC", "edc"), ("Transfer", "transfer")] {
            if let Some(banks) = opt_object(aktual, key) {
                for bank in banks.keys() {
                    sb += &f.line(&format!("{prefix} {bank}"), &num_i(opt_int(banks, bank, 0)));
                }
            }
        }
        sb += &f.separator();
        sb += &f.line(tr("TOTAL AKTUAL", "ACTUAL TOTAL"), &num(&opt_string(aktual, "total", "0")));
        sb += &f.separator();
        sb += &f.line(tr("BELUM DIBAYAR", "UNPAID"), &num(&opt_string(aktual, "belum_bayar", "0")));
    }

    // === PENERIMAAN PERGANTIAN SHIFT ===
    if let Some(shift) = opt_object(data, "penerimaan_pergantian") {
        let tunai = opt_int(shift, "tunai", 0);
        let qris = opt_int(shift, "qris", 0);
        let edc = opt_object(shift, "edc");
        let transfer = opt_object(shift, "transfer");
        let total = opt_int(shift, "total", 0);
        let empty = tunai == 0
            && qris == 0
            && edc.is_none_or(|m| m.is_empty())
            && transfer.is_none_or(|m| m.is_empty())
            && total == 0;

        if !empty {
            sb += &f.separator();
            sb += &f.center(tr("PENERIMAAN PERGANTIAN SHIFT", "SHIFT REPLACEMENT RECEIPT"));
            sb.push('\n');
            if tunai > 0 {
                sb += &f.line(tr("Tunai", "Cash"), &num_i(tunai));
            }
            if qris > 0 {
                sb += &f.line("QRIS", &num_i(qris));
            }
            for (prefix, banks) in [("EDC", edc), ("Transfer", transfer)] {
                let Some(banks) = banks else { continue };
                for bank in banks.keys() {
                    let val = opt_int(banks, bank, 0);
                    if val > 0 {
                        sb += &f.line(&format!("{prefix} {bank}"), &num_i(val));
                    }
                }
            }
            sb += &f.separator();
            sb += &f.line(tr("TOTAL DARI PERGANTIAN SHIFT", "TOTAL SHIFT REPLACEMENT"), &num(&opt_string(shift, "total", "0")));
        }
    }

    // === PENERIMAAN SISTEM ===
    if let Some(sistem) = opt_object(data, "penerimaan_sistem") {
        sb += &f.separator();
        sb += &f.center(tr("PENERIMAAN SISTEM", "SYSTEM RECEIPT"));
        sb += &f.line(tr("Penjualan", "Sales"), &num(&opt_string(sistem, "penjualan", "0")));
        sb += &f.line(tr("Retur", "Return"), &num(&opt_string(sistem, "retur", "0")));
    }

    sb += &f.separator();
    sb.push('\n');
    sb += &f.center("=== END OF REPORT ===");
    sb
}
