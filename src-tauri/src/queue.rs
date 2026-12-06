//! Mode Antrean: ambil job cetak dari server aplikasi web, cetak, lalu tandai selesai.
//! Kontrak sama dengan PrintBridge Android (Java):
//! - `GET {url}print_queue` → array baris, satu objek, atau `{"status": "empty"}`
//! - `POST {url}print_queue_update` dengan `{"id": <id>, "status": "done"}`

use crate::logger::LogStatus;
use crate::receipt::{self, Obj};
use crate::service::{self, ReceiptError, ReceiptOutcome, ReceiptSource};
use crate::state::AppState;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::Emitter;

const HTTP_TIMEOUT: Duration = Duration::from_secs(8);
/// Jeda tambahan setelah cetak gagal (printer mati), supaya tidak mencoba terus-menerus.
const PRINT_FAIL_BACKOFF: Duration = Duration::from_secs(10);

#[derive(Serialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct QueueStatus {
    /// Mode Antrean aktif dan URL terisi.
    pub active: bool,
    /// Jam pengecekan terakhir yang berhasil, mis. "10:12:05".
    pub last_check: Option<String>,
    /// Masalah terakhir (server tidak bisa dihubungi, dsb.). None kalau lancar.
    pub error: Option<String>,
    /// Jumlah struk dari antrean yang tercetak sejak aplikasi dibuka.
    pub printed: u64,
}

static STATUS: Mutex<Option<QueueStatus>> = Mutex::new(None);

pub fn status() -> QueueStatus {
    STATUS.lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_default()
}

fn update_status(state: &AppState, f: impl FnOnce(&mut QueueStatus)) {
    let snapshot = {
        let mut guard = STATUS.lock().unwrap_or_else(|e| e.into_inner());
        let s = guard.get_or_insert_with(QueueStatus::default);
        let before = (s.active, s.error.clone(), s.printed, s.last_check.clone());
        f(s);
        if before == (s.active, s.error.clone(), s.printed, s.last_check.clone()) {
            return;
        }
        s.clone()
    };
    let _ = state.app.emit("queue", snapshot);
}

/// `https://x/api` → `https://x/api/` (versi Java menyambung string apa adanya).
fn endpoint(base: &str, path: &str) -> String {
    let base = base.trim();
    if base.ends_with('/') { format!("{base}{path}") } else { format!("{base}/{path}") }
}

pub fn agent() -> ureq::Agent {
    ureq::Agent::config_builder().timeout_global(Some(HTTP_TIMEOUT)).build().into()
}

/// Isi antrean: array baris, satu objek, atau kosong.
fn parse_rows(body: &str) -> Result<Vec<Obj>, String> {
    let value: Value = serde_json::from_str(body.trim()).map_err(|_| {
        let preview: String = body.trim().chars().take(80).collect();
        format!("Respons antrean bukan JSON: {preview}")
    })?;
    Ok(match value {
        Value::Array(rows) => rows.into_iter().filter_map(|v| v.as_object().cloned()).collect(),
        Value::Object(o) => vec![o],
        _ => Vec::new(),
    })
}

fn fetch(agent: &ureq::Agent, base: &str) -> Result<Vec<Obj>, String> {
    let url = endpoint(base, "print_queue");
    let mut res = agent.get(&url).call().map_err(|e| format!("Server antrean tidak bisa dihubungi: {e}"))?;
    let body = res.body_mut().read_to_string().map_err(|e| format!("Gagal membaca antrean: {e}"))?;
    parse_rows(&body)
}

fn mark_done(agent: &ureq::Agent, base: &str, id: i64) -> Result<(), String> {
    agent
        .post(&endpoint(base, "print_queue_update"))
        .send_json(json!({ "id": id, "status": "done" }))
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Jalankan Mode Antrean di thread sendiri (sekali saat aplikasi mulai).
/// Hanya mengecek saat layanan berjalan dan Mode Antrean aktif; pengaturan dibaca ulang tiap putaran.
pub fn start(state: Arc<AppState>) {
    std::thread::Builder::new()
        .name("printbridge-queue".into())
        .spawn(move || run(state))
        .expect("gagal menjalankan thread antrean");
}

fn run(state: Arc<AppState>) {
    let agent = agent();
    // Baris yang datanya tidak valid: dicatat sekali, lalu dilewati (mengulang tidak membantu).
    let mut invalid: HashSet<String> = HashSet::new();
    // Pesan error server terakhir yang sudah dicatat ke log.
    let mut last_logged_error: Option<String> = None;

    loop {
        let cfg = state.config();
        let base = cfg.queue.url.trim().to_string();
        let active = cfg.queue.enabled && !base.is_empty();
        update_status(&state, |s| {
            s.active = active;
            if !active {
                s.error = None;
            }
        });
        if !active || !state.is_running() {
            std::thread::sleep(Duration::from_secs(2));
            continue;
        }

        let mut backoff = Duration::ZERO;
        match fetch(&agent, &base) {
            Ok(rows) => {
                if last_logged_error.take().is_some() {
                    state.log("—", LogStatus::Info, "Server antrean tersambung kembali");
                }
                update_status(&state, |s| {
                    s.error = None;
                    s.last_check = Some(chrono::Local::now().format("%H:%M:%S").to_string());
                });
                for row in rows {
                    if process(&state, &agent, &base, &cfg.queue.printer, &row, &mut invalid) {
                        backoff = PRINT_FAIL_BACKOFF;
                        break; // printer bermasalah: sisa antrean dicoba putaran berikutnya
                    }
                }
            }
            Err(e) => {
                // Catat ke log hanya saat pesannya berubah, supaya log tidak penuh saat server mati lama.
                if last_logged_error.as_deref() != Some(e.as_str()) {
                    state.log("—", LogStatus::Err, e.clone());
                    last_logged_error = Some(e.clone());
                }
                update_status(&state, |s| s.error = Some(e));
            }
        }
        std::thread::sleep(Duration::from_secs(cfg.queue.interval_secs.clamp(1, 60)) + backoff);
    }
}

/// Proses satu baris. Mengembalikan true kalau printer gagal (putaran ini dihentikan).
fn process(
    state: &AppState,
    agent: &ureq::Agent,
    base: &str,
    queue_printer: &str,
    row: &Obj,
    invalid: &mut HashSet<String>,
) -> bool {
    if row.get("status").and_then(Value::as_str) == Some("empty") {
        return false;
    }
    let id = receipt::queue_id(row);
    let row_key = serde_json::to_string(row).unwrap_or_default();
    if invalid.contains(&row_key) {
        return false;
    }

    let printer = row
        .get("printer")
        .and_then(Value::as_str)
        .filter(|p| !p.trim().is_empty())
        .map(String::from)
        .or_else(|| Some(queue_printer.to_string()));
    let copies = row.get("copies").and_then(Value::as_u64).unwrap_or(1) as u32;

    match service::print_receipt_blocking(state, row, printer, copies, ReceiptSource::Queue) {
        Ok(outcome) => {
            let printed = matches!(outcome, ReceiptOutcome::Printed);
            if printed {
                update_status(state, |s| s.printed += 1);
            }
            if let Some(id) = id {
                // Kalau gagal, job muncul lagi tapi tidak dicetak ulang (sudah tercatat); yang diulang
                // hanya tanda selesainya. Dicatat ke log sekali, saat struk baru saja tercetak.
                if let Err(e) = mark_done(agent, base, id)
                    && printed
                {
                    state.log("—", LogStatus::Info, format!("Tanda selesai job {id} gagal terkirim, diulang nanti: {e}"));
                }
            }
            false
        }
        Err(ReceiptError::Invalid(_)) => {
            invalid.insert(row_key);
            false
        }
        Err(ReceiptError::Print(_)) => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_endpoint() {
        assert_eq!(endpoint("http://x/api/", "print_queue"), "http://x/api/print_queue");
        assert_eq!(endpoint(" http://x/api ", "print_queue"), "http://x/api/print_queue");
    }

    #[test]
    fn parses_queue_shapes() {
        assert_eq!(parse_rows(r#"[{"id":1},{"id":2},5]"#).unwrap().len(), 2);
        assert_eq!(parse_rows(r#"{"status":"empty"}"#).unwrap().len(), 1);
        assert!(parse_rows("[]").unwrap().is_empty());
        assert!(parse_rows("<html>error</html>").is_err());
    }
}
