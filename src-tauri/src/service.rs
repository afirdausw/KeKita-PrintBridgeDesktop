//! Logika cetak bersama untuk REST API dan UI: pilih printer, rakit byte, antre, kirim, catat.

use crate::escpos;
use crate::logger::LogStatus;
use crate::printer::{self, PrinterKind, VIRTUAL_NAME};
use crate::state::AppState;
use base64::Engine;
use serde::Deserialize;
use serde_json::Value;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use tauri::Emitter;

/// Body JSON `/print` dan `/test` (sama dengan versi Java).
#[derive(Deserialize, Default, Debug)]
#[serde(default)]
pub struct PrintRequest {
    pub printer: Option<String>,
    /// Data ESC/POS dalam Base64 (kalau bukan Base64 valid, dipakai sebagai teks UTF-8).
    pub data: Option<String>,
    pub text: Option<String>,
    /// "58" / "80" (string atau angka).
    pub paper: Option<Value>,
    pub copies: Option<u32>,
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
        self.data.as_deref().is_some_and(|d| !d.trim().is_empty()) || self.text.as_deref().is_some_and(|t| !t.is_empty())
    }

    fn payload(&self) -> Vec<u8> {
        if let Some(data) = self.data.as_deref().map(str::trim).filter(|d| !d.is_empty()) {
            return base64::engine::general_purpose::STANDARD
                .decode(data)
                .unwrap_or_else(|_| data.as_bytes().to_vec());
        }
        match self.text.as_deref() {
            Some(t) if !t.is_empty() => escpos::text_payload(t),
            _ => Vec::new(),
        }
    }
}

struct Job {
    printer: Option<String>,
    payload: Vec<u8>,
    paper: Option<u8>,
    copies: u32,
    /// Tambah logo / laci / potong kertas sesuai pengaturan.
    decorate: bool,
    success: &'static str,
}

async fn run(state: Arc<AppState>, job: Job) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || execute(&state, job))
        .await
        .map_err(|e| format!("Tugas cetak gagal dijalankan: {e}"))?
}

fn execute(state: &AppState, job: Job) -> Result<String, String> {
    let cfg = state.config();
    let name = job
        .printer
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| Some(cfg.printer.default_printer.trim()).filter(|s| !s.is_empty()))
        .unwrap_or(VIRTUAL_NAME)
        .to_string();
    let short = printer::short_name(&name);
    let target = printer::resolve(&name);
    let paper = job.paper.unwrap_or(cfg.printer.paper_size);

    let bytes = if job.decorate {
        let (bytes, warning) = escpos::decorate(&job.payload, &cfg.printer, paper);
        if let Some(w) = warning {
            state.log(&short, LogStatus::Info, w);
        }
        bytes
    } else {
        job.payload.clone()
    };

    state.stats.queued.fetch_add(1, Ordering::Relaxed);
    state.emit_stats();

    let result = {
        let lock = state.printer_lock(&target.id());
        let _turn = lock.lock().unwrap_or_else(|e| e.into_inner());
        (0..job.copies.clamp(1, 10)).try_for_each(|_| target.print(&bytes))
    };

    state.stats.queued.fetch_sub(1, Ordering::Relaxed);
    match &result {
        Ok(()) => {
            state.stats.jobs.fetch_add(1, Ordering::Relaxed);
            state.stats.ok.fetch_add(1, Ordering::Relaxed);
            if target.kind() == PrinterKind::Virtual {
                // Pratinjau dari data asli (tanpa byte logo) supaya tidak muncul karakter sampah.
                let _ = state.app.emit("virtual-print", escpos::printable_text(&job.payload));
            }
            state.log(&short, LogStatus::Ok, job.success);
        }
        Err(e) => {
            state.stats.failed.fetch_add(1, Ordering::Relaxed);
            state.log(&short, LogStatus::Err, e.clone());
        }
    }
    state.emit_stats();
    result.map(|_| name)
}

pub async fn print_request(state: Arc<AppState>, req: PrintRequest) -> Result<String, String> {
    let payload = req.payload();
    if payload.is_empty() {
        return Err("Data cetak (data / text) tidak boleh kosong.".into());
    }
    let job = Job {
        printer: req.printer.clone(),
        paper: req.paper(),
        copies: req.copies.unwrap_or(1),
        payload,
        decorate: true,
        success: "Pencetakan berhasil diproses",
    };
    run(state, job).await
}

pub async fn print_raw(state: Arc<AppState>, printer: Option<String>, bytes: Vec<u8>) -> Result<String, String> {
    if bytes.is_empty() {
        return Err("Byte data cetak tidak boleh kosong.".into());
    }
    let job = Job { printer, payload: bytes, paper: None, copies: 1, decorate: true, success: "Pencetakan berhasil diproses" };
    run(state, job).await
}

pub async fn test_print(state: Arc<AppState>, printer: Option<String>, paper: Option<u8>) -> Result<String, String> {
    let cfg = state.config();
    let paper = paper.unwrap_or(cfg.printer.paper_size);
    let payload = escpos::test_payload(paper, &cfg.application.name, &cfg.application.version);
    let job = Job { printer, payload, paper: Some(paper), copies: 1, decorate: true, success: "Test print berhasil" };
    run(state, job).await
}

pub async fn open_drawer(state: Arc<AppState>, printer: Option<String>) -> Result<String, String> {
    let mut payload = escpos::INIT.to_vec();
    payload.extend_from_slice(&escpos::OPEN_DRAWER);
    let job = Job { printer, payload, paper: None, copies: 1, decorate: false, success: "Laci kasir dibuka" };
    run(state, job).await
}
