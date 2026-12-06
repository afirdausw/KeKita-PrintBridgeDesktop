//! Struk dari data transaksi JSON (bill, recap, order), dirakit di PrintBridge.
//! Bill dan recap identik dengan PrintBridge Android (Java); dicek oleh tes `golden` di bawah.

mod bill;
mod java;
mod order;
mod recap;

use crate::config::ReceiptConfig;
use serde_json::Value;

pub use java::Obj;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Template {
    T1,
    T2,
    T3,
}

/// Pengaturan yang memengaruhi isi struk.
#[derive(Clone, Debug)]
pub struct ReceiptSettings {
    pub template: Template,
    pub language: String,
    /// Tanda "#" di depan nomor invoice.
    pub hash_invoice: bool,
    /// Nomor invoice dicetak sebagai kode MD5 13 karakter.
    pub randomize_invoice: bool,
    pub header_text: String,
    pub footer_text: String,
}

impl ReceiptSettings {
    pub fn from_config(c: &ReceiptConfig) -> Self {
        Self {
            template: match c.template {
                2 => Template::T2,
                3 => Template::T3,
                _ => Template::T1,
            },
            language: c.language.clone(),
            hash_invoice: c.hash_invoice,
            randomize_invoice: c.randomize_invoice,
            header_text: c.header_text.clone(),
            footer_text: c.footer_text.clone(),
        }
    }

    pub fn indonesian(&self) -> bool {
        self.language.eq_ignore_ascii_case("indonesia")
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Bill,
    Recap,
    Order,
}

impl Kind {
    /// Field `tipe`; kosong = bill (sama dengan versi Java).
    pub fn from_payload(root: &Obj) -> Result<Self, String> {
        let tipe = java::opt_string(root, "tipe", "bill");
        match tipe.trim().to_ascii_lowercase().as_str() {
            "bill" | "" => Ok(Kind::Bill),
            "recap" => Ok(Kind::Recap),
            "order" | "pesanan" => Ok(Kind::Order),
            other => Err(format!("Tipe struk \"{other}\" tidak dikenal (bill / recap / order)")),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Kind::Bill => "bill",
            Kind::Recap => "recap",
            Kind::Order => "order",
        }
    }
}

/// Lebar struk dalam karakter, sama dengan versi Java (58 mm = 31, 80 mm = 45).
pub fn columns(paper: u8) -> usize {
    if paper == 80 { 45 } else { 31 }
}

/// `id` antrean (`optInt("id", -1)` Java): None kalau tidak ada.
pub fn queue_id(root: &Obj) -> Option<i64> {
    let id = java::opt_int(root, "id", -1);
    (id != -1).then_some(id as i64)
}

/// Kunci anti cetak dua kali: `id` antrean dan/atau `job_id` dari aplikasi web.
pub fn job_keys(root: &Obj) -> Vec<String> {
    let mut keys = Vec::new();
    if let Some(id) = queue_id(root) {
        keys.push(format!("id:{id}"));
    }
    let job = java::str_field(root, "job_id");
    if !job.trim().is_empty() {
        keys.push(format!("job:{}", job.trim()));
    }
    keys
}

/// " INV-001" untuk pesan log (kosong kalau tidak ada nomor invoice).
pub fn invoice_label(root: &Obj) -> String {
    let data = root.get("data").and_then(Value::as_object).unwrap_or(root);
    let invoice = java::str_field(data, "invoice");
    if invoice.is_empty() { String::new() } else { format!(" {invoice}") }
}

pub struct Rendered {
    pub kind: Kind,
    /// Byte siap kirim: ESC @ + isi + 4 baris kosong (logo/laci/potong ditambahkan saat cetak).
    pub bytes: Vec<u8>,
    /// Header/footer baru dari payload, untuk disimpan ke pengaturan (perilaku versi Java).
    pub header: Option<String>,
    pub footer: Option<String>,
}

/// Karakter non-ASCII diganti "?" (printer thermal memakai code page bawaan, bukan UTF-8).
pub fn encode(text: &str) -> Vec<u8> {
    text.chars().map(|c| if c.is_ascii() { c as u8 } else { b'?' }).collect()
}

/// Rakit struk dari payload. `from_queue`: baris antrean wajib punya `id`.
pub fn render(root: &Obj, settings: &ReceiptSettings, paper: u8, from_queue: bool) -> Result<Rendered, String> {
    let kind = Kind::from_payload(root)?;
    let width = columns(paper);
    let mut s = settings.clone();
    let (header, footer, body) = match kind {
        Kind::Bill | Kind::Order => {
            let p = bill::Payload::parse(root)?;
            let missing = if kind == Kind::Bill { p.validate(from_queue) } else { order::validate(root, &p, from_queue) };
            if !missing.is_empty() {
                return Err(format!("Data struk tidak lengkap, field wajib hilang: {}", missing.join(", ")));
            }
            let header = Some(p.header_override.clone()).filter(|h| !h.trim().is_empty());
            let footer = Some(p.footer_override.clone()).filter(|f| !f.trim().is_empty());
            if let Some(h) = &header {
                s.header_text = h.clone();
            }
            if let Some(f) = &footer {
                s.footer_text = f.clone();
            }
            let body = if kind == Kind::Bill {
                encode(&bill::render(&p, width, &s))
            } else {
                order::render(root, &p, width, &s)
            };
            (header, footer, body)
        }
        Kind::Recap => {
            let (header, footer) = recap::header_footer_override(root);
            if let Some(h) = &header {
                s.header_text = h.clone();
            }
            if let Some(f) = &footer {
                s.footer_text = f.clone();
            }
            (header, footer, encode(&recap::render(root, width, &s)))
        }
    };

    let mut bytes = crate::escpos::INIT.to_vec();
    bytes.extend(body);
    bytes.extend_from_slice(b"\n\n\n\n");
    Ok(Rendered { kind, bytes, header, footer })
}

/// Contoh transaksi untuk pratinjau dan cetak uji di UI (sama dengan contoh di versi Java).
pub fn sample(kind: Kind) -> Value {
    let bill = serde_json::json!({
        "data": {
            "tanggal_transaksi": "2025-06-09", "jam_transaksi": "12:30:27", "meja": "02", "invoice": "250823001",
            "total_pesanan": "143000", "total_service": "7150", "total_ppn": "14300", "total": "164450",
            "nilai_pembulatan": "550", "total_harus_dibayar": "165000", "bayar": "165000",
            "pembayaran": "Tunai", "nama_lengkap": "Kasir Pagi"
        },
        "items": [
            {"nama_produk": "Special Juice", "nama_varian": "Carrot", "jumlah_produk": "1", "subtotal": "30000"},
            {"nama_produk": "Cappucino", "catatan_item": "Less sugar", "jumlah_produk": "1", "subtotal": "33000"},
            {"nama_produk": "Javanese Fried Noodle", "jumlah_produk": "1", "subtotal": "30000"},
            {"nama_produk": "Chicken Cordon Bleu", "jumlah_produk": "1", "subtotal": "50000"}
        ]
    });
    match kind {
        Kind::Bill => bill,
        Kind::Order => {
            let mut v = bill;
            v["tipe"] = "order".into();
            v["data"]["nama_pelayan"] = "Andi".into();
            v["data"]["catatan"] = "Meja dekat jendela, sajikan bersamaan".into();
            v
        }
        Kind::Recap => serde_json::json!({
            "tipe": "recap",
            "laporan": {"tanggal": "09-06-2025", "waktu_awal": "08:00", "waktu_akhir": "16:00"},
            "penjualan": {
                "items": [
                    {"produk_nama": "Cappucino", "jumlah": "12", "subtotal": "396000", "jenis_produk": "Minuman"},
                    {"produk_nama": "Javanese Fried Noodle", "jumlah": "5", "subtotal": "150000", "jenis_produk": "Makanan"}
                ],
                "subtotal": "546000", "diskon": "0", "potongan": "0", "service": "27300", "ppn": "54600",
                "pembulatan": "100", "total": "628000"
            },
            "penerimaan_aktual": {"tunai": 428000, "qris": 200000, "total": "628000", "belum_bayar": "0"},
            "penerimaan_sistem": {"penjualan": "628000", "retur": "0"}
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOLDEN: &str = include_str!("golden.jsonl");

    /// Pengaturan versi Java (tabel settings SQLite) → ReceiptSettings, dengan default Java.
    fn settings_from_java(map: &Obj) -> ReceiptSettings {
        let get = |k: &str| map.get(k).and_then(Value::as_str);
        ReceiptSettings {
            template: match get("template") {
                Some("template_2") => Template::T2,
                Some("template_3") => Template::T3,
                _ => Template::T1,
            },
            language: get("language").unwrap_or("").to_string(),
            hash_invoice: get("use_hash_invoice").is_none_or(|v| v == "true"),
            randomize_invoice: get("randomize_invoice") == Some("true"),
            header_text: get("header_text").unwrap_or("").to_string(),
            footer_text: get("footer_text").unwrap_or("").to_string(),
        }
    }

    /// Setiap struk acuan dari kode Java asli (dijalankan di HP Android) harus identik.
    #[test]
    fn golden_matches_java() {
        let mut checked = 0;
        for line in GOLDEN.lines().filter(|l| !l.trim().is_empty()) {
            let case: Value = serde_json::from_str(line).unwrap();
            let name = case["case"].as_str().unwrap();
            let payload: Value = serde_json::from_str(case["payload"].as_str().unwrap()).unwrap();
            let root = payload.as_object().unwrap();
            let mut s = settings_from_java(case["settings"].as_object().unwrap());
            let width = case["width"].as_u64().unwrap() as usize;
            let expected = case["out"].as_str().unwrap();

            let actual = match case["kind"].as_str().unwrap() {
                "bill" => {
                    let p = bill::Payload::parse(root).unwrap();
                    if !p.header_override.trim().is_empty() {
                        s.header_text = p.header_override.clone();
                    }
                    if !p.footer_override.trim().is_empty() {
                        s.footer_text = p.footer_override.clone();
                    }
                    bill::render(&p, width, &s)
                }
                _ => {
                    let (h, f) = recap::header_footer_override(root);
                    if let Some(h) = h {
                        s.header_text = h;
                    }
                    if let Some(f) = f {
                        s.footer_text = f;
                    }
                    recap::render(root, width, &s)
                }
            };
            assert_eq!(actual, expected, "struk berbeda dari versi Java: {name}");
            checked += 1;
        }
        assert_eq!(checked, 249);
    }

    fn settings() -> ReceiptSettings {
        ReceiptSettings::from_config(&ReceiptConfig::default())
    }

    #[test]
    fn render_adds_init_and_feed() {
        let v = sample(Kind::Bill);
        let r = render(v.as_object().unwrap(), &settings(), 58, false).unwrap();
        assert_eq!(r.kind, Kind::Bill);
        assert!(r.bytes.starts_with(&crate::escpos::INIT));
        assert!(r.bytes.ends_with(b"\n\n\n\n"));
    }

    #[test]
    fn queue_rows_need_id() {
        let v = sample(Kind::Bill);
        let err = render(v.as_object().unwrap(), &settings(), 58, true).err().unwrap();
        assert!(err.contains("id"), "{err}");
    }

    #[test]
    fn order_ticket_has_no_prices() {
        let v = sample(Kind::Order);
        let r = render(v.as_object().unwrap(), &settings(), 58, false).unwrap();
        let text = crate::escpos::printable_text(&r.bytes);
        assert!(text.contains("MEJA 2"), "{text}");
        assert!(text.contains("1x Special Juice"));
        assert!(text.contains("- Carrot"));
        assert!(text.contains("* Less sugar"));
        assert!(text.contains("Pelayan : Andi"));
        assert!(!text.contains("30.000"), "tiket dapur tanpa harga: {text}");
    }

    #[test]
    fn order_without_subtotal_is_valid() {
        let v = serde_json::json!({"tipe": "order", "data": {"meja": "7"}, "items": [{"nama_produk": "Teh", "jumlah_produk": 2}]});
        assert!(render(v.as_object().unwrap(), &settings(), 80, false).is_ok());
        let bad = serde_json::json!({"tipe": "order", "items": [{"jumlah_produk": 2}]});
        assert!(render(bad.as_object().unwrap(), &settings(), 80, false).is_err());
    }

    #[test]
    fn keys_for_dedupe() {
        let v = serde_json::json!({"id": "12", "job_id": "abc"});
        assert_eq!(job_keys(v.as_object().unwrap()), vec!["id:12", "job:abc"]);
        assert!(job_keys(serde_json::json!({}).as_object().unwrap()).is_empty());
    }

    #[test]
    fn unknown_type_is_rejected() {
        let v = serde_json::json!({"tipe": "struk"});
        assert!(Kind::from_payload(v.as_object().unwrap()).is_err());
    }
}
