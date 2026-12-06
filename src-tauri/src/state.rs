//! State bersama yang dipakai UI (command Tauri) dan server HTTP.

use crate::config::Config;
use crate::logger::{LogStatus, Logger};
use crate::server::ServerHandle;
use serde::Serialize;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use tauri::{AppHandle, Emitter};

#[derive(Default)]
pub struct Stats {
    pub jobs: AtomicU64,
    pub ok: AtomicU64,
    pub failed: AtomicU64,
    pub queued: AtomicU64,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct StatsSnapshot {
    pub jobs: u64,
    pub queue: u64,
    pub success_rate: f64,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ServiceStatus {
    pub running: bool,
    pub api_url: String,
    /// Alasan server gagal berjalan (mis. port dipakai aplikasi lain). None kalau tidak ada masalah.
    pub error: Option<String>,
}

pub struct AppState {
    pub app: AppHandle,
    pub config: RwLock<Config>,
    pub logger: Logger,
    pub server: Mutex<Option<ServerHandle>>,
    pub stats: Stats,
    service_error: Mutex<Option<String>>,
    /// Satu kunci per printer: tugas ke printer yang sama dijalankan bergantian (antrean).
    printer_locks: Mutex<HashMap<String, Arc<Mutex<()>>>>,
}

impl AppState {
    pub fn new(app: AppHandle, config: Config) -> Self {
        Self {
            app,
            config: RwLock::new(config),
            logger: Logger::default(),
            server: Mutex::new(None),
            stats: Stats::default(),
            service_error: Mutex::new(None),
            printer_locks: Mutex::new(HashMap::new()),
        }
    }

    pub fn config(&self) -> Config {
        self.config.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn update_config(&self, f: impl FnOnce(&mut Config)) -> Result<Config, String> {
        let mut cfg = self.config.write().unwrap_or_else(|e| e.into_inner());
        f(&mut cfg);
        crate::config::save(&cfg)?;
        Ok(cfg.clone())
    }

    pub fn log(&self, printer: &str, status: LogStatus, message: impl Into<String>) {
        let entry = self.logger.push(printer, status, message.into());
        let _ = self.app.emit("log", &entry);
    }

    pub fn stats(&self) -> StatsSnapshot {
        let ok = self.stats.ok.load(Ordering::Relaxed);
        let failed = self.stats.failed.load(Ordering::Relaxed);
        StatsSnapshot {
            jobs: self.stats.jobs.load(Ordering::Relaxed),
            queue: self.stats.queued.load(Ordering::Relaxed),
            success_rate: if ok + failed == 0 { 100.0 } else { ok as f64 * 100.0 / (ok + failed) as f64 },
        }
    }

    pub fn emit_stats(&self) {
        let _ = self.app.emit("stats", self.stats());
    }

    pub fn printer_lock(&self, id: &str) -> Arc<Mutex<()>> {
        let mut locks = self.printer_locks.lock().unwrap_or_else(|e| e.into_inner());
        locks.entry(id.to_string()).or_default().clone()
    }

    pub fn is_running(&self) -> bool {
        self.server.lock().unwrap_or_else(|e| e.into_inner()).is_some()
    }

    pub fn api_url(&self) -> String {
        format!("http://127.0.0.1:{}", self.config().api.port)
    }

    pub fn service_status(&self) -> ServiceStatus {
        let error = self.service_error.lock().unwrap_or_else(|e| e.into_inner()).clone();
        ServiceStatus { running: self.is_running(), api_url: self.api_url(), error }
    }

    pub fn set_service_error(&self, error: Option<String>) {
        *self.service_error.lock().unwrap_or_else(|e| e.into_inner()) = error;
    }

    /// Kabarkan status layanan ke UI dan tray.
    pub fn emit_service(&self) {
        let status = self.service_status();
        #[cfg(desktop)]
        crate::tray::sync(&self.app, status.running, status.error.as_deref());
        let _ = self.app.emit("service", status);
    }
}
