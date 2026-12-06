//! Peniru perilaku Java yang dipakai struk lama (org.json Android + EscPosFormatter),
//! supaya hasil cetak versi Rust identik dengan aplikasi PrintBridge Android (Java).

use serde_json::{Map, Value};

pub type Obj = Map<String, Value>;

/// Angka sebagai teks seperti `String.valueOf` Java (Integer → "5", Double → "5.0").
fn number_to_string(n: &serde_json::Number) -> String {
    if let Some(i) = n.as_i64() {
        return i.to_string();
    }
    if let Some(u) = n.as_u64() {
        return u.to_string();
    }
    let f = n.as_f64().unwrap_or(0.0);
    if f.fract() == 0.0 && f.abs() < 1e7 { format!("{f:.1}") } else { f.to_string() }
}

/// `JSONObject.optString(key, fallback)` Android: null → "null", angka/boolean → teksnya.
pub fn opt_string(o: &Obj, key: &str, fallback: &str) -> String {
    match o.get(key) {
        None => fallback.to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Null) => "null".into(),
        Some(Value::Number(n)) => number_to_string(n),
        Some(Value::Bool(b)) => b.to_string(),
        Some(v) => v.to_string(),
    }
}

/// `JSONObject.optInt(key, fallback)` Android: angka dipotong ke int, teks dibaca sebagai double.
pub fn opt_int(o: &Obj, key: &str, fallback: i32) -> i32 {
    match o.get(key) {
        Some(Value::Number(n)) => match n.as_i64() {
            Some(i) => i as i32,
            None => n.as_f64().map(|f| f as i32).unwrap_or(fallback),
        },
        Some(Value::String(s)) => s.trim().parse::<f64>().map(|f| f as i32).unwrap_or(fallback),
        _ => fallback,
    }
}

pub fn opt_object<'a>(o: &'a Obj, key: &str) -> Option<&'a Obj> {
    o.get(key).and_then(Value::as_object)
}

/// `ReceiptPayload.str`: kosong bila tidak ada, null, atau literal "null".
pub fn str_field(o: &Obj, key: &str) -> String {
    match o.get(key) {
        None | Some(Value::Null) => String::new(),
        Some(_) => {
            let v = opt_string(o, key, "");
            if v.eq_ignore_ascii_case("null") { String::new() } else { v }
        }
    }
}

/// `ReceiptPayload.num`: angka dibulatkan; teks seperti "143.000" / "-500" dibaca digitnya saja.
pub fn num_field(o: &Obj, key: &str, def: i32) -> i32 {
    match o.get(key) {
        None | Some(Value::Null) => def,
        Some(Value::Number(n)) => n.as_f64().map(|f| f.round() as i64 as i32).unwrap_or(def),
        Some(v) => {
            let s = match v {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            parse_int_safe(&s)
        }
    }
}

/// `ReceiptPayload.parseIntSafe`: tanda minus di depan + semua digit; gagal/meluap → 0.
pub fn parse_int_safe(val: &str) -> i32 {
    let negative = val.trim().starts_with('-');
    let digits: String = val.chars().filter(char::is_ascii_digit).collect();
    match digits.parse::<i32>() {
        Ok(v) if negative => -v,
        Ok(v) => v,
        Err(_) => 0,
    }
}

/// `EscPosFormatter.parseIntSafe` (khusus recap): hanya digit, tanpa tanda minus.
pub fn parse_digits(val: &str) -> i32 {
    val.chars().filter(char::is_ascii_digit).collect::<String>().parse().unwrap_or(0)
}

/// `String.split("\n")` Java: string kosong → [""], string trailing kosong dibuang.
fn java_split_lines(text: &str) -> Vec<&str> {
    if !text.contains('\n') {
        return vec![text];
    }
    let mut parts: Vec<&str> = text.split('\n').collect();
    while parts.last().is_some_and(|p| p.is_empty()) {
        parts.pop();
    }
    parts
}

fn take_chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// `EscPosFormatter`: lebar dalam karakter (58 mm = 31, 80 mm = 45).
pub struct Fmt {
    pub width: usize,
}

impl Fmt {
    pub fn new(width: usize) -> Self {
        Self { width }
    }

    pub fn center(&self, text: &str) -> String {
        let mut out = String::new();
        for line in java_split_lines(text) {
            let len = line.chars().count();
            if len < self.width {
                out.push_str(&" ".repeat((self.width - len) / 2));
            }
            out.push_str(line);
            out.push('\n');
        }
        out
    }

    pub fn left(&self, text: &str) -> String {
        format!("{text}\n")
    }

    pub fn separator(&self) -> String {
        format!("{}\n", "-".repeat(self.width))
    }

    pub fn sub_line(&self, text: &str) -> String {
        format!("   ({text})\n")
    }

    /// `String.format("%-Ns %10s\n")` dengan N = lebar - 10. Tidak memotong teks yang lebih panjang.
    pub fn line(&self, label: &str, value: &str) -> String {
        let w = self.width - 10;
        format!("{label:<w$} {value:>10}\n")
    }

    fn item_line(&self, text: &str, subtotal: i32) -> String {
        let w = self.width - 10;
        let text = if text.chars().count() > w { take_chars(text, w) } else { text.to_string() };
        format!("{text:<w$} {:>10}", format_number(&subtotal.to_string()))
    }

    /// Template 1: "2x Nama".
    pub fn format_item(&self, name: &str, qty: i32, subtotal: i32) -> String {
        self.item_line(&format!("{qty}x {name}"), subtotal)
    }

    /// Template 2/3: "Nama x2".
    pub fn format_item_t2(&self, name: &str, qty: i32, subtotal: i32) -> String {
        self.item_line(&format!("{name} x{qty}"), subtotal)
    }
}

/// `EscPosFormatter.formatNumber`: pemisah ribuan titik; ada "-" di mana pun → negatif.
pub fn format_number(val: &str) -> String {
    let negative = val.contains('-');
    let digits: String = val.chars().filter(char::is_ascii_digit).collect();
    let Ok(num) = digits.parse::<i64>() else { return val.to_string() };
    let raw = num.to_string();
    let mut grouped = String::with_capacity(raw.len() + raw.len() / 3);
    for (i, c) in raw.chars().enumerate() {
        if i > 0 && (raw.len() - i) % 3 == 0 {
            grouped.push('.');
        }
        grouped.push(c);
    }
    if negative { format!("-{grouped}") } else { grouped }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn numbers_like_java() {
        assert_eq!(format_number("1234567"), "1.234.567");
        assert_eq!(format_number("-500"), "-500");
        assert_eq!(format_number("0"), "0");
        assert_eq!(format_number("abc"), "abc");
        assert_eq!(parse_int_safe("1.234.000"), 1_234_000);
        assert_eq!(parse_int_safe(" -500"), -500);
        assert_eq!(parse_int_safe("99999999999"), 0);
    }

    #[test]
    fn json_like_android() {
        let o = json!({"a": null, "b": 5, "c": 5.5, "d": "150000", "e": "1.000", "f": "null"});
        let o = o.as_object().unwrap();
        assert_eq!(opt_string(o, "a", "-"), "null");
        assert_eq!(opt_string(o, "x", "-"), "-");
        assert_eq!(opt_string(o, "c", ""), "5.5");
        assert_eq!(opt_int(o, "d", 0), 150_000);
        assert_eq!(opt_int(o, "e", 0), 1);
        assert_eq!(str_field(o, "a"), "");
        assert_eq!(str_field(o, "f"), "");
        assert_eq!(str_field(o, "b"), "5");
    }

    #[test]
    fn center_like_java_split() {
        let f = Fmt::new(10);
        assert_eq!(f.center("ab"), "    ab\n");
        assert_eq!(f.center("ab\n"), "    ab\n");
        assert_eq!(f.center(""), "     \n");
        assert_eq!(f.center("a\n\nb"), "    a\n     \n    b\n");
    }
}
