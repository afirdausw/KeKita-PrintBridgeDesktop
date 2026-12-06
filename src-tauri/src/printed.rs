//! Catatan job yang sudah tercetak, supaya struk yang sama tidak tercetak dua kali:
//! - antrean: tanda selesai (`print_queue_update`) gagal terkirim, job muncul lagi;
//! - Mode Bridge: aplikasi web mengirim ulang / jatuh ke antrean setelah cetak langsung berhasil.
//!
//! Disimpan di `printed-jobs.json` supaya tetap berlaku setelah aplikasi dibuka ulang.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const FILE: &str = "printed-jobs.json";
/// `id:` (antrean) dan `job:` (aplikasi web) diingat 24 jam.
const KEY_TTL_MS: i64 = 24 * 60 * 60 * 1000;
/// `h:` (isi baris antrean tanpa id) cukup 10 menit.
const HASH_TTL_MS: i64 = 10 * 60 * 1000;

static JOBS: Mutex<Option<HashMap<String, i64>>> = Mutex::new(None);

fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

fn ttl(key: &str) -> i64 {
    if key.starts_with("h:") { HASH_TTL_MS } else { KEY_TTL_MS }
}

fn with_jobs<T>(f: impl FnOnce(&mut HashMap<String, i64>) -> T) -> T {
    let mut guard = JOBS.lock().unwrap_or_else(|e| e.into_inner());
    let jobs = guard.get_or_insert_with(|| {
        std::fs::read_to_string(crate::config::base_dir().join(FILE))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    });
    f(jobs)
}

/// Salah satu kunci sudah tercetak dan belum kedaluwarsa.
pub fn was_printed(keys: &[String]) -> bool {
    let now = now_ms();
    with_jobs(|jobs| keys.iter().any(|k| jobs.get(k).is_some_and(|at| now - at < ttl(k))))
}

/// Catat kunci sebagai tercetak, buang yang kedaluwarsa, lalu simpan ke file.
pub fn remember(keys: &[String]) {
    if keys.is_empty() {
        return;
    }
    let now = now_ms();
    with_jobs(|jobs| {
        jobs.retain(|k, at| now - *at < ttl(k));
        for k in keys {
            jobs.insert(k.clone(), now);
        }
        if let Ok(text) = serde_json::to_string(jobs) {
            let _ = std::fs::write(crate::config::base_dir().join(FILE), text);
        }
    });
}
