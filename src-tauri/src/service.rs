//! Logika cetak bersama untuk REST API dan UI: pilih printer, rakit byte, antre, kirim, catat.

use crate::config::Config;
use crate::escpos;
use crate::logger::LogStatus;
use crate::printer::{self, PrintError, Printer, PrinterKind, VIRTUAL_NAME};
use crate::state::AppState;
use base64::Engine;
use serde::Deserialize;
use serde_json::Value;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;
use tauri::Emitter;

/// Body JSON `/print` dan `/test` (kompatibel dengan versi Java; `qr` & `barcode` baru di v2).
#[derive(Deserialize, Default, Debug)]
#[serde(default)]
pub struct PrintRequest {
    /// Nama printer atau nama peran (mis. "dapur").
    pub printer: Option<String>,
    /// Data ESC/POS dalam Base64 (kalau bukan Base64 valid, dipakai sebagai teks UTF-8).
    pub data: Option<String>,
    pub text: Option<String>,
    /// "58" / "80" (string atau angka).
    pub paper: Option<Value>,
    pub copies: Option<u32>,
    /// Isi QR code, dicetak di bawah teks.
    pub qr: Option<String>,
    /// Isi barcode CODE128, dicetak di bawah teks/QR.
    pub barcode: Option<String>,
}

fn non_empty(s: &Option<String>) -> Option<&str> {
    s.as_deref().map(str::trim).filter(|s| !s.is_empty())
}

impl PrintRequest {
    pub fn paper(&self) -> Option<u8> {
        let n = match &self.paper {
            Some(Value::String(s)) => s.trim().parse().ok(),
            Some(Value::Number(n)) => n.as_u64(),
            _ => None,
        }?;
        matches!(n, 58 | 80).then_some(n as u8)
    }

    pub fn has_content(&self) -> bool {
        non_empty(&self.data).is_some()
            || self.text.as_deref().is_some_and(|t| !t.is_empty())
            || non_empty(&self.qr).is_some()
            || non_empty(&self.barcode).is_some()
    }

    /// Cek isi QR/barcode sebelum masuk antrean, supaya kesalahan input dibalas 400 (bukan 500).
    pub fn validate(&self) -> Result<(), String> {
        if let Some(q) = non_empty(&self.qr) {
            escpos::qr_code(q, 80)?;
        }
        if let Some(b) = non_empty(&self.barcode) {
            escpos::barcode128(b)?;
        }
        Ok(())
    }

    /// Rakit byte cetak: data/teks, lalu QR, lalu barcode.
    fn payload(&self, paper: u8) -> Result<Vec<u8>, String> {
        let mut out = if let Some(data) = non_empty(&self.data) {
            base64::engine::general_purpose::STANDARD.decode(data).unwrap_or_else(|_| data.as_bytes().to_vec())
        } else {
            match self.text.as_deref() {
                Some(t) if !t.is_empty() => escpos::text_payload(t),
                _ => Vec::new(),
            }
        };
        let (qr, barcode) = (non_empty(&self.qr), non_empty(&self.barcode));
        if out.is_empty() && (qr.is_some() || barcode.is_some()) {
            out.extend_from_slice(&escpos::INIT);
        }
        if let Some(q) = qr {
            out.extend(escpos::qr_code(q, paper)?);
        }
        if let Some(b) = barcode {
            out.extend(escpos::barcode128(b)?);
        }
        Ok(out)
    }
}

struct Job {
    printer: Option<String>,
    payload: Vec<u8>,
    paper: Option<u8>,
    copies: u32,
    /// Tambah logo / laci / potong kertas sesuai pengaturan.
    decorate: bool,
    /// Boleh membuka laci kasir (kalau diaktifkan). Tiket dapur dan recap tidak membuka laci.
    drawer: bool,
    success: String,
}

/// Tujuan cetak setelah nama peran diterjemahkan ke printer.
#[derive(Debug, PartialEq)]
struct Route {
    /// Untuk kolom "Printer" di log, mis. "dapur · COM9".
    label: String,
    primary: String,
    backup: Option<String>,
}

/// Nama di request → peran (kalau cocok) → printer. Kosong = printer aktif, lalu Virtual Printer.
fn route(cfg: &Config, requested: Option<&str>) -> Result<Route, String> {
    let name = requested
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| Some(cfg.printer.default_printer.trim()).filter(|s| !s.is_empty()))
        .unwrap_or(VIRTUAL_NAME);

    let Some(role) = cfg.printer.role(name) else {
        return Ok(Route { label: printer::short_name(name), primary: name.to_string(), backup: None });
    };
    let primary = role.printer.trim();
    if primary.is_empty() {
        return Err(format!("Peran \"{}\" belum diberi printer. Atur di halaman Printer.", role.name.trim()));
    }
    let backup = Some(role.backup.trim())
        .filter(|b| !b.is_empty() && !b.eq_ignore_ascii_case(primary))
        .map(String::from);
    Ok(Route {
        label: format!("{} · {}", role.name.trim(), printer::short_name(primary)),
        primary: primary.to_string(),
        backup,
    })
}

async fn run(state: Arc<AppState>, job: Job) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || execute(&state, job))
        .await
        .map_err(|e| format!("Tugas cetak gagal dijalankan: {e}"))?
}

fn execute(state: &AppState, job: Job) -> Result<String, String> {
    let cfg = state.config();
    let route = match route(&cfg, job.printer.as_deref()) {
        Ok(r) => r,
        Err(e) => {
            state.stats.failed.fetch_add(1, Ordering::Relaxed);
            state.log("—", LogStatus::Err, e.clone());
            state.emit_stats();
            return Err(e);
        }
    };
    let paper = job.paper.unwrap_or(cfg.printer.paper_size);

    let bytes = if job.decorate {
        let mut opts = cfg.printer.clone();
        opts.enable_cash_drawer &= job.drawer;
        let (bytes, warning) = escpos::decorate(&job.payload, &opts, paper);
        if let Some(w) = warning {
            state.log(&route.label, LogStatus::Info, w);
        }
        bytes
    } else {
        job.payload.clone()
    };

    state.stats.queued.fetch_add(1, Ordering::Relaxed);
    state.emit_stats();

    let copies = job.copies.clamp(1, 10);
    let mut used = (route.primary.clone(), route.label.clone());
    let mut outcome = send(state, &cfg, &route.primary, &bytes, copies, &route.label);

    // Printer utama tidak tersambung dan belum ada yang tercetak → alihkan ke cadangan.
    if let (Err(failure), Some(backup)) = (&outcome, &route.backup) {
        if failure.printed == 0 && failure.error.retryable() {
            let label = format!("{} (cadangan)", printer::short_name(backup));
            let msg = format!("Printer utama gagal tersambung, dialihkan ke cadangan {label}");
            state.log(&route.label, LogStatus::Info, msg);
            outcome = send(state, &cfg, backup, &bytes, copies, &label);
            used = (backup.clone(), label);
        }
    }

    state.stats.queued.fetch_sub(1, Ordering::Relaxed);
    let result = match outcome {
        Ok(kind) => {
            state.stats.jobs.fetch_add(1, Ordering::Relaxed);
            state.stats.ok.fetch_add(1, Ordering::Relaxed);
            if kind == PrinterKind::Virtual {
                // Pratinjau dari data asli (tanpa byte logo) supaya tidak muncul karakter sampah.
                let _ = state.app.emit("virtual-print", escpos::printable_text(&job.payload));
            }
            state.log(&used.1, LogStatus::Ok, job.success.clone());
            Ok(used.0)
        }
        Err(failure) => {
            state.stats.failed.fetch_add(1, Ordering::Relaxed);
            let msg = failure.error.into_message();
            state.log(&used.1, LogStatus::Err, msg.clone());
            Err(msg)
        }
    };
    state.emit_stats();
    result
}

struct SendFailure {
    error: PrintError,
    /// Jumlah salinan yang sudah tercetak sebelum gagal.
    printed: u32,
}

/// Kirim semua salinan ke satu printer, memakai antrean printer itu dan sambung ulang otomatis.
fn send(state: &AppState, cfg: &Config, name: &str, bytes: &[u8], copies: u32, label: &str) -> Result<PrinterKind, SendFailure> {
    let target = printer::resolve(name);
    let lock = state.printer_lock(&target.id());
    let _turn = lock.lock().unwrap_or_else(|e| e.into_inner());

    let attempts = if cfg.printer.auto_reconnect { RECONNECT_ATTEMPTS } else { 0 };
    let on_retry = |n: u32| {
        let msg = format!("Printer belum tersambung, mencoba sambung ulang ({n}/{RECONNECT_ATTEMPTS})…");
        state.log(label, LogStatus::Info, msg);
    };
    for printed in 0..copies {
        if let Err(error) = print_with_reconnect(target.as_ref(), bytes, attempts, RECONNECT_DELAY, on_retry) {
            return Err(SendFailure { error, printed });
        }
    }
    Ok(target.kind())
}

/// Jumlah percobaan ulang saat "Sambung ulang otomatis" aktif, dan jeda di antaranya
/// (printer Bluetooth biasanya butuh 1–3 detik untuk tersambung setelah dinyalakan).
const RECONNECT_ATTEMPTS: u32 = 2;
const RECONNECT_DELAY: Duration = Duration::from_millis(1500);

/// Kirim ke printer. Kalau gagal tersambung (belum ada data terkirim) dan sambung ulang aktif,
/// coba lagi beberapa kali. Kegagalan di tengah pengiriman tidak diulang supaya struk tidak dobel.
fn print_with_reconnect(
    target: &dyn Printer,
    data: &[u8],
    attempts: u32,
    delay: Duration,
    mut on_retry: impl FnMut(u32),
) -> Result<(), PrintError> {
    let mut attempt = 0;
    loop {
        match target.print(data) {
            Err(e) if e.retryable() && attempt < attempts => {
                attempt += 1;
                on_retry(attempt);
                std::thread::sleep(delay);
            }
            other => return other,
        }
    }
}

pub async fn print_request(state: Arc<AppState>, req: PrintRequest) -> Result<String, String> {
    let paper = req.paper().unwrap_or(state.config().printer.paper_size);
    let payload = req.payload(paper)?;
    if payload.is_empty() {
        return Err("Data cetak (data / text / qr / barcode) tidak boleh kosong.".into());
    }
    let job = Job {
        printer: req.printer.clone(),
        paper: Some(paper),
        copies: req.copies.unwrap_or(1),
        payload,
        decorate: true,
        drawer: true,
        success: "Pencetakan berhasil diproses".into(),
    };
    run(state, job).await
}

pub async fn print_raw(state: Arc<AppState>, printer: Option<String>, bytes: Vec<u8>) -> Result<String, String> {
    if bytes.is_empty() {
        return Err("Byte data cetak tidak boleh kosong.".into());
    }
    let job = Job {
        printer,
        payload: bytes,
        paper: None,
        copies: 1,
        decorate: true,
        drawer: true,
        success: "Pencetakan berhasil diproses".into(),
    };
    run(state, job).await
}

/// Printer Wi-Fi: byte dari perangkat lain diteruskan apa adanya (pengirim sudah merakit logo, potong
/// kertas, dsb.), jadi tanpa dekorasi. Blocking: dipanggil dari thread koneksi.
pub fn print_passthrough_blocking(state: &AppState, printer: Option<String>, bytes: Vec<u8>, from: &str) -> Result<String, String> {
    // Jangan teruskan ke printer LAN: bisa berputar tanpa henti (ke diri sendiri, atau dua perangkat saling meneruskan).
    let cfg = state.config();
    if let Ok(r) = route(&cfg, printer.as_deref().filter(|p| !p.trim().is_empty()))
        && printer::resolve(&r.primary).kind() == PrinterKind::Lan
    {
        let msg = "Printer Wi-Fi tidak bisa meneruskan ke printer LAN. Pilih printer Bluetooth/USB di \"Teruskan ke\".";
        state.log("—", LogStatus::Err, msg);
        return Err(msg.into());
    }
    let job = Job {
        printer: printer.filter(|p| !p.trim().is_empty()),
        payload: bytes,
        paper: None,
        copies: 1,
        decorate: false,
        drawer: false,
        success: format!("Cetakan dari {from} diteruskan (printer Wi-Fi)"),
    };
    execute(state, job)
}

pub async fn test_print(state: Arc<AppState>, printer: Option<String>, paper: Option<u8>) -> Result<String, String> {
    let cfg = state.config();
    let paper = paper.unwrap_or(cfg.printer.paper_size);
    let payload = escpos::test_payload(paper, &cfg.application.name, &cfg.application.version);
    let job = Job {
        printer,
        payload,
        paper: Some(paper),
        copies: 1,
        decorate: true,
        drawer: true,
        success: "Test print berhasil".into(),
    };
    run(state, job).await
}

pub async fn open_drawer(state: Arc<AppState>, printer: Option<String>) -> Result<String, String> {
    let mut payload = escpos::INIT.to_vec();
    payload.extend_from_slice(&escpos::OPEN_DRAWER);
    let job = Job {
        printer,
        payload,
        paper: None,
        copies: 1,
        decorate: false,
        drawer: false,
        success: "Laci kasir dibuka".into(),
    };
    run(state, job).await
}

/// Asal struk, untuk pesan log.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReceiptSource {
    /// Mode Antrean (server aplikasi web).
    Queue,
    /// Mode Bridge (POST /receipt dari aplikasi web di perangkat ini).
    Local,
    /// Tombol cetak uji di UI.
    Ui,
}

pub enum ReceiptOutcome {
    Printed,
    /// Sudah tercetak sebelumnya (kunci `id` / `job_id` sama): tidak dicetak ulang.
    Duplicate,
}

pub enum ReceiptError {
    /// Data struk tidak valid. Mengulang tidak akan membantu.
    Invalid(String),
    /// Gagal mencetak (printer mati, dsb.). Boleh dicoba lagi.
    Print(String),
}

impl ReceiptError {
    pub fn message(&self) -> &str {
        match self {
            ReceiptError::Invalid(m) | ReceiptError::Print(m) => m,
        }
    }
}

/// Rakit struk dari JSON transaksi lalu cetak (blocking). Dipakai antrean, endpoint `/receipt`, dan UI.
pub fn print_receipt_blocking(
    state: &AppState,
    root: &crate::receipt::Obj,
    printer: Option<String>,
    copies: u32,
    source: ReceiptSource,
) -> Result<ReceiptOutcome, ReceiptError> {
    use crate::receipt::{self, ReceiptSettings};

    let from_queue = source == ReceiptSource::Queue;
    let mut keys = receipt::job_keys(root);
    if keys.is_empty() && from_queue {
        // Baris antrean tanpa id: cegah tercetak tiap pengecekan, sama seperti hotfix versi Java.
        use md5::{Digest, Md5};
        let digest = Md5::digest(serde_json::to_string(root).unwrap_or_default().as_bytes());
        keys.push(format!("h:{}", digest.iter().map(|b| format!("{b:02x}")).collect::<String>()));
    }
    if source != ReceiptSource::Ui && crate::printed::was_printed(&keys) {
        return Ok(ReceiptOutcome::Duplicate);
    }

    let cfg = state.config();
    let paper = cfg.printer.paper_size;
    let settings = ReceiptSettings::from_config(&cfg.receipt);
    let rendered = receipt::render(root, &settings, paper, from_queue).map_err(|e| {
        state.stats.failed.fetch_add(1, Ordering::Relaxed);
        state.log("—", LogStatus::Err, e.clone());
        state.emit_stats();
        ReceiptError::Invalid(e)
    })?;

    // Header/footer dari payload disimpan sebagai pengaturan (perilaku versi Java).
    let (header, footer) = (rendered.header.clone(), rendered.footer.clone());
    if header.as_ref().is_some_and(|h| *h != cfg.receipt.header_text)
        || footer.as_ref().is_some_and(|f| *f != cfg.receipt.footer_text)
    {
        let _ = state.update_config(|c| {
            if let Some(h) = header {
                c.receipt.header_text = h;
            }
            if let Some(f) = footer {
                c.receipt.footer_text = f;
            }
        });
    }

    let origin = match source {
        ReceiptSource::Queue => " (antrean)",
        ReceiptSource::Local => " (langsung)",
        ReceiptSource::Ui => " (uji)",
    };
    let invoice = crate::receipt::invoice_label(root);
    let job = Job {
        printer: printer.filter(|p| !p.trim().is_empty()),
        payload: rendered.bytes,
        paper: Some(paper),
        copies,
        decorate: true,
        drawer: rendered.kind == receipt::Kind::Bill,
        success: format!("Struk {}{invoice} dicetak{origin}", rendered.kind.label()),
    };
    execute(state, job).map_err(ReceiptError::Print)?;
    if source != ReceiptSource::Ui {
        crate::printed::remember(&keys);
    }
    Ok(ReceiptOutcome::Printed)
}

/// Versi async untuk server HTTP dan command UI.
pub async fn print_receipt(
    state: Arc<AppState>,
    root: crate::receipt::Obj,
    printer: Option<String>,
    copies: u32,
    source: ReceiptSource,
) -> Result<ReceiptOutcome, ReceiptError> {
    tauri::async_runtime::spawn_blocking(move || print_receipt_blocking(&state, &root, printer, copies, source))
        .await
        .map_err(|e| ReceiptError::Print(format!("Tugas cetak gagal dijalankan: {e}")))?
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// Printer palsu: mengembalikan hasil sesuai antrean, lalu berhasil.
    struct FakePrinter {
        results: Mutex<Vec<Result<(), PrintError>>>,
        calls: Mutex<u32>,
    }

    impl FakePrinter {
        fn new(results: Vec<Result<(), PrintError>>) -> Self {
            Self { results: Mutex::new(results), calls: Mutex::new(0) }
        }
        fn calls(&self) -> u32 {
            *self.calls.lock().unwrap()
        }
    }

    impl Printer for FakePrinter {
        fn print(&self, _data: &[u8]) -> Result<(), PrintError> {
            *self.calls.lock().unwrap() += 1;
            let mut r = self.results.lock().unwrap();
            if r.is_empty() { Ok(()) } else { r.remove(0) }
        }
        fn id(&self) -> String {
            "fake".into()
        }
        fn kind(&self) -> PrinterKind {
            PrinterKind::Bluetooth
        }
    }

    const NO_WAIT: Duration = Duration::ZERO;

    #[test]
    fn reconnects_after_connect_failure() {
        let p = FakePrinter::new(vec![Err(PrintError::Connect("mati".into()))]);
        let mut retries = vec![];
        assert!(print_with_reconnect(&p, b"x", 2, NO_WAIT, |n| retries.push(n)).is_ok());
        assert_eq!((p.calls(), retries), (2, vec![1]));
    }

    #[test]
    fn gives_up_after_max_attempts() {
        let fail = || Err(PrintError::Connect("mati".into()));
        let p = FakePrinter::new(vec![fail(), fail(), fail(), fail()]);
        assert!(print_with_reconnect(&p, b"x", 2, NO_WAIT, |_| {}).is_err());
        assert_eq!(p.calls(), 3);
    }

    #[test]
    fn never_retries_send_failure_to_avoid_double_print() {
        let p = FakePrinter::new(vec![Err(PrintError::Send("putus".into()))]);
        assert!(print_with_reconnect(&p, b"x", 2, NO_WAIT, |_| {}).is_err());
        assert_eq!(p.calls(), 1);
    }

    fn cfg_with_roles() -> Config {
        let mut cfg = Config::default();
        cfg.printer.default_printer = "COM9 (Standard Serial over Bluetooth link)".into();
        cfg.printer.roles = vec![
            crate::config::PrinterRole { name: "Dapur".into(), printer: "192.168.1.50:9100".into(), backup: "COM5".into() },
            crate::config::PrinterRole { name: "bar".into(), printer: "".into(), backup: "".into() },
        ];
        cfg
    }

    #[test]
    fn routes_role_to_printer_with_backup() {
        let r = route(&cfg_with_roles(), Some("dapur")).unwrap(); // tidak membedakan huruf besar/kecil
        assert_eq!(r.primary, "192.168.1.50:9100");
        assert_eq!(r.backup.as_deref(), Some("COM5"));
        assert_eq!(r.label, "Dapur · 192.168.1.50:9100");
    }

    #[test]
    fn routes_plain_name_and_default() {
        let cfg = cfg_with_roles();
        assert_eq!(route(&cfg, Some("POS-80C")).unwrap().primary, "POS-80C");
        let r = route(&cfg, None).unwrap();
        assert_eq!((r.primary.as_str(), r.label.as_str(), r.backup), ("COM9 (Standard Serial over Bluetooth link)", "COM9", None));
        assert_eq!(route(&Config::default(), Some("  ")).unwrap().primary, VIRTUAL_NAME);
    }

    #[test]
    fn role_without_printer_is_an_error() {
        let err = route(&cfg_with_roles(), Some("BAR")).unwrap_err();
        assert!(err.contains("bar") && err.contains("belum diberi printer"));
    }

    #[test]
    fn payload_with_qr_and_barcode_only() {
        let req = PrintRequest { qr: Some("https://x.id".into()), barcode: Some("INV-1".into()), ..Default::default() };
        assert!(req.has_content());
        let bytes = req.payload(80).unwrap();
        assert!(bytes.starts_with(&escpos::INIT));
        assert_eq!(escpos::printable_text(&bytes), "[QR: https://x.id]\n\n[BARCODE: INV-1]");
    }

    #[test]
    fn payload_rejects_invalid_barcode() {
        let req = PrintRequest { text: Some("Halo".into()), barcode: Some("Ä".into()), ..Default::default() };
        assert!(req.payload(80).is_err());
    }

    #[test]
    fn no_retry_when_disabled() {
        let p = FakePrinter::new(vec![Err(PrintError::Connect("mati".into()))]);
        assert!(print_with_reconnect(&p, b"x", 0, NO_WAIT, |_| {}).is_err());
        assert_eq!(p.calls(), 1);
    }
}
