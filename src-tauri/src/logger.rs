//! Log aktivitas di memori (untuk halaman Log) + ekspor ke file.

use serde::Serialize;
use std::collections::VecDeque;
use std::fmt::Write as _;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

const MAX_ENTRIES: usize = 1000;

#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum LogStatus {
    Ok,
    Err,
    Info,
}

impl LogStatus {
    fn label(self) -> &'static str {
        match self {
            LogStatus::Ok => "BERHASIL",
            LogStatus::Err => "GAGAL",
            LogStatus::Info => "INFO",
        }
    }
}

#[derive(Serialize, Clone, Debug)]
pub struct LogEntry {
    pub id: u64,
    pub time: String,
    pub printer: String,
    pub status: LogStatus,
    pub message: String,
}

#[derive(Default)]
pub struct Logger {
    /// Terbaru di depan.
    entries: Mutex<VecDeque<LogEntry>>,
    next_id: AtomicU64,
}

impl Logger {
    pub fn push(&self, printer: &str, status: LogStatus, message: String) -> LogEntry {
        let entry = LogEntry {
            id: self.next_id.fetch_add(1, Ordering::Relaxed) + 1,
            time: chrono::Local::now().format("%H:%M:%S").to_string(),
            printer: printer.to_string(),
            status,
            message,
        };
        #[cfg(debug_assertions)]
        eprintln!("[{}] [{}] {} {}", entry.time, status.label(), entry.printer, entry.message);

        let mut entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        entries.push_front(entry.clone());
        entries.truncate(MAX_ENTRIES);
        entry
    }

    pub fn all(&self) -> Vec<LogEntry> {
        self.entries.lock().unwrap_or_else(|e| e.into_inner()).iter().cloned().collect()
    }

    pub fn clear(&self) {
        self.entries.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }

    /// Tulis log ke `logs/printbridge-<tanggal>.txt` di samping exe. Mengembalikan path file.
    pub fn export(&self) -> Result<String, String> {
        let dir = crate::config::base_dir().join("logs");
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = dir.join(format!("printbridge-{}.txt", chrono::Local::now().format("%Y%m%d-%H%M%S")));

        let mut text = String::new();
        for e in self.all().iter().rev() {
            let _ = writeln!(text, "{}\t{}\t{}\t{}", e.time, e.status.label(), e.printer, e.message);
        }
        std::fs::write(&path, text).map_err(|e| e.to_string())?;
        Ok(path.display().to_string())
    }
}
