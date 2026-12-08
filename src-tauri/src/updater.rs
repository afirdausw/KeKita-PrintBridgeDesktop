//! Pembaruan otomatis dari GitHub Releases, untuk desktop Windows dan Android.
//!
//! Satu `latest.json` per rilis berisi kedua platform:
//! - `windows-x86_64(-nsis)`: installer NSIS, dipasang oleh `tauri-plugin-updater`.
//! - `android`: APK, diunduh & diverifikasi di sini, lalu dipasang lewat layar pemasangan Android.
//! Keduanya ditandatangani kunci minisign yang sama (`plugins.updater.pubkey` di tauri.conf.json).
//!
//! - Dicek otomatis 20 detik setelah aplikasi dibuka, lalu tiap 6 jam. Kalau ada versi baru, UI diberi tahu
//!   (event `update-available`) dan tercatat di Log. Tidak pernah memasang sendiri tanpa diminta, supaya
//!   kasir tidak terganggu di tengah transaksi.
//! - Windows: unduh installer + cek tanda tangan, hentikan server, jalankan installer (mode pasif), lalu
//!   installer membuka PrintBridge lagi. Data di samping exe (application.json, logo, log) tidak disentuh.
//! - Android: unduh APK + cek tanda tangan, lalu buka layar pemasangan Android (pengguna mengetuk "Perbarui").
//!   Android juga menolak APK dari keystore lain. Data aplikasi tetap ada karena ini pembaruan, bukan pasang ulang.

use crate::logger::LogStatus;
use crate::state::AppState;
use serde::Serialize;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter};

#[cfg(desktop)]
use tauri_plugin_updater::{Update, UpdaterExt};

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub version: String,
    pub current_version: String,
    /// Catatan rilis (isi `notes` di latest.json).
    pub notes: Option<String>,
    /// Tanggal rilis, format YYYY-MM-DD.
    pub date: Option<String>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct UpdateProgress {
    downloaded: u64,
    total: Option<u64>,
}

fn emit_progress(app: &AppHandle, downloaded: u64, total: Option<u64>) {
    let _ = app.emit("update-progress", UpdateProgress { downloaded, total });
}

/// Pembaruan terakhir yang ditemukan, supaya UI yang baru dibuka tetap tahu.
static AVAILABLE: Mutex<Option<UpdateInfo>> = Mutex::new(None);

pub fn available() -> Option<UpdateInfo> {
    AVAILABLE.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

fn remember(info: Option<UpdateInfo>) {
    *AVAILABLE.lock().unwrap_or_else(|e| e.into_inner()) = info;
}

const FIRST_CHECK_DELAY: Duration = Duration::from_secs(20);
const CHECK_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);

/// Cek berkala di latar belakang. Gagal (mis. offline) didiamkan, dicoba lagi di jadwal berikutnya.
fn spawn_periodic_checks(app: AppHandle, state: Arc<AppState>) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(FIRST_CHECK_DELAY).await;
        let mut announced: Option<String> = None;
        loop {
            if let Ok(Some(info)) = check(&app).await {
                if announced.as_deref() != Some(info.version.as_str()) {
                    let msg = format!("Pembaruan tersedia: versi {} (sekarang {})", info.version, info.current_version);
                    state.log("—", LogStatus::Info, msg);
                    let _ = app.emit("update-available", &info);
                    announced = Some(info.version);
                }
            }
            tokio::time::sleep(CHECK_INTERVAL).await;
        }
    });
}

// ======================================================================================
// Desktop (Windows): tauri-plugin-updater
// ======================================================================================

/// `PrintBridge.exe --update`: pasang pembaruan yang tersedia tanpa UI (mis. untuk IT / Task Scheduler).
/// Kalau PrintBridge sudah berjalan, instance yang berjalan itulah yang memperbarui diri (lewat single-instance).
#[cfg(desktop)]
pub const UPDATE_ARG: &str = "--update";

#[cfg(desktop)]
async fn fetch(app: &AppHandle) -> Result<Option<Update>, String> {
    let updater = app.updater().map_err(|e| format!("Pembaruan otomatis tidak tersedia: {e}"))?;
    updater.check().await.map_err(|e| format!("Gagal memeriksa pembaruan (cek koneksi internet): {e}"))
}

/// Cek versi terbaru di GitHub Releases. None = sudah versi terbaru.
#[cfg(desktop)]
pub async fn check(app: &AppHandle) -> Result<Option<UpdateInfo>, String> {
    let info = fetch(app).await?.as_ref().map(|u| UpdateInfo {
        version: u.version.clone(),
        current_version: u.current_version.clone(),
        notes: u.body.clone().filter(|n| !n.trim().is_empty()),
        date: u.date.map(|d| d.date().to_string()),
    });
    remember(info.clone());
    Ok(info)
}

/// Unduh, cek tanda tangan, dan pasang pembaruan. Di Windows aplikasi ditutup oleh installer lalu dibuka lagi.
#[cfg(desktop)]
pub async fn install(app: AppHandle, state: Arc<AppState>) -> Result<(), String> {
    let update = fetch(&app).await?.ok_or("PrintBridge sudah versi terbaru.")?;
    let version = update.version.clone();
    state.log("—", LogStatus::Info, format!("Mengunduh pembaruan versi {version}…"));

    let progress_app = app.clone();
    let mut downloaded = 0u64;
    let bytes = update
        .download(
            move |chunk, total| {
                downloaded += chunk as u64;
                emit_progress(&progress_app, downloaded, total);
            },
            || {},
        )
        .await
        .map_err(|e| format!("Gagal mengunduh pembaruan: {e}"))?;

    state.log("—", LogStatus::Info, format!("Memasang versi {version}. PrintBridge akan dibuka lagi otomatis."));
    crate::server::stop(&state);
    if let Err(e) = update.install(bytes) {
        let msg = format!("Gagal memasang pembaruan: {e}");
        state.log("—", LogStatus::Err, msg.clone());
        let _ = crate::server::start(state).await;
        return Err(msg);
    }
    // Windows: installer sudah menutup proses ini. Platform lain: buka ulang sendiri.
    app.restart()
}

/// Jalankan pembaruan tanpa UI (argumen `--update`). Hasilnya hanya dicatat di Log.
#[cfg(desktop)]
pub fn install_from_command_line(app: AppHandle, state: Arc<AppState>) {
    tauri::async_runtime::spawn(async move {
        state.log("—", LogStatus::Info, format!("Perintah {UPDATE_ARG}: memeriksa pembaruan…"));
        match fetch(&app).await {
            Ok(Some(_)) => {
                if let Err(e) = install(app, state.clone()).await {
                    state.log("—", LogStatus::Err, e);
                }
            }
            Ok(None) => state.log("—", LogStatus::Info, "PrintBridge sudah versi terbaru."),
            Err(e) => state.log("—", LogStatus::Err, e),
        }
    });
}

#[cfg(desktop)]
pub fn start_background_checks(app: AppHandle, state: Arc<AppState>) {
    if std::env::args().any(|a| a == UPDATE_ARG) {
        install_from_command_line(app.clone(), state.clone());
    }
    spawn_periodic_checks(app, state);
}

// ======================================================================================
// Android: latest.json → APK → verifikasi minisign → layar pemasangan Android
// ======================================================================================

/// Kunci platform Android di `latest.json` (ditulis build.ps1).
#[cfg(any(target_os = "android", test))]
const ANDROID_PLATFORM: &str = "android";
/// Batas ukuran APK yang diunduh.
#[cfg(target_os = "android")]
const MAX_APK_BYTES: u64 = 200 * 1024 * 1024;

#[cfg(any(target_os = "android", test))]
#[derive(serde::Deserialize, Debug)]
struct Manifest {
    version: String,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    pub_date: Option<String>,
    #[serde(default)]
    platforms: std::collections::HashMap<String, PlatformAsset>,
}

#[cfg(any(target_os = "android", test))]
#[derive(serde::Deserialize, Debug, Clone)]
struct PlatformAsset {
    url: String,
    signature: String,
}

/// "2.0.10" > "2.0.9". Akhiran seperti "-beta" diabaikan.
#[cfg(any(target_os = "android", test))]
fn is_newer(candidate: &str, current: &str) -> bool {
    let parse = |v: &str| -> Vec<u64> {
        v.trim().trim_start_matches('v').split(['-', '+']).next().unwrap_or("")
            .split('.').map(|p| p.parse().unwrap_or(0)).collect()
    };
    parse(candidate) > parse(current)
}

/// Verifikasi tanda tangan minisign buatan `tauri signer` (pubkey & signature dalam Base64).
#[cfg(any(target_os = "android", test))]
fn verify_signature(data: &[u8], signature_b64: &str, pubkey_b64: &str) -> Result<(), String> {
    use base64::Engine;
    let decode = |s: &str| -> Result<String, String> {
        let bytes = base64::engine::general_purpose::STANDARD.decode(s.trim()).map_err(|e| e.to_string())?;
        String::from_utf8(bytes).map_err(|e| e.to_string())
    };
    let key = minisign_verify::PublicKey::decode(&decode(pubkey_b64)?).map_err(|e| format!("Kunci publik tidak valid: {e}"))?;
    let sig = minisign_verify::Signature::decode(&decode(signature_b64)?).map_err(|e| format!("Tanda tangan tidak valid: {e}"))?;
    key.verify(data, &sig, true).map_err(|_| "Tanda tangan APK tidak cocok: file ditolak.".to_string())
}

/// (endpoint latest.json, pubkey) dari `plugins.updater` di tauri.conf.json.
#[cfg(target_os = "android")]
fn updater_config(app: &AppHandle) -> Result<(String, String), String> {
    let cfg = app.config().plugins.0.get("updater").ok_or("Konfigurasi pembaruan tidak ada")?;
    let endpoint = cfg["endpoints"][0].as_str().unwrap_or_default().to_string();
    let pubkey = cfg["pubkey"].as_str().unwrap_or_default().to_string();
    if endpoint.is_empty() || pubkey.is_empty() {
        return Err("Pembaruan otomatis belum diaktifkan di build ini.".into());
    }
    Ok((endpoint, pubkey))
}

#[cfg(target_os = "android")]
fn http() -> ureq::Agent {
    ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(300))).build().into()
}

/// Versi baru untuk Android (None = sudah terbaru, atau rilis terbaru tidak berisi APK).
#[cfg(target_os = "android")]
fn fetch_android(app: &AppHandle) -> Result<Option<(Manifest, PlatformAsset)>, String> {
    let (endpoint, _) = updater_config(app)?;
    let manifest: Manifest = http()
        .get(&endpoint)
        .call()
        .and_then(|mut r| r.body_mut().read_json())
        .map_err(|e| format!("Gagal memeriksa pembaruan (cek koneksi internet): {e}"))?;
    let current = app.package_info().version.to_string();
    Ok(match manifest.platforms.get(ANDROID_PLATFORM).cloned() {
        Some(asset) if is_newer(&manifest.version, &current) => Some((manifest, asset)),
        _ => None,
    })
}

#[cfg(target_os = "android")]
pub async fn check(app: &AppHandle) -> Result<Option<UpdateInfo>, String> {
    let app2 = app.clone();
    let found = tauri::async_runtime::spawn_blocking(move || fetch_android(&app2))
        .await
        .map_err(|e| e.to_string())??;
    let info = found.map(|(m, _)| UpdateInfo {
        version: m.version,
        current_version: app.package_info().version.to_string(),
        notes: m.notes.filter(|n| !n.trim().is_empty()),
        date: m.pub_date.map(|d| d.chars().take(10).collect()),
    });
    remember(info.clone());
    Ok(info)
}

/// Unduh APK ke folder cache, cek tanda tangan, lalu buka layar pemasangan Android.
#[cfg(target_os = "android")]
pub async fn install(app: AppHandle, state: Arc<AppState>) -> Result<(), String> {
    use std::io::Read;
    use tauri::Manager;

    let app2 = app.clone();
    tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
        let (_, pubkey) = updater_config(&app2)?;
        let (manifest, asset) = fetch_android(&app2)?.ok_or("PrintBridge sudah versi terbaru.")?;
        let version = manifest.version;
        state.log("—", LogStatus::Info, format!("Mengunduh pembaruan versi {version}…"));

        let mut res = http().get(&asset.url).call().map_err(|e| format!("Gagal mengunduh pembaruan: {e}"))?;
        let total = res.headers().get("content-length").and_then(|v| v.to_str().ok()).and_then(|v| v.parse().ok());
        let mut reader = res.body_mut().with_config().limit(MAX_APK_BYTES).reader();
        let mut apk = Vec::with_capacity(total.unwrap_or(0) as usize);
        let mut buf = [0u8; 64 * 1024];
        loop {
            let n = reader.read(&mut buf).map_err(|e| format!("Gagal mengunduh pembaruan: {e}"))?;
            if n == 0 {
                break;
            }
            apk.extend_from_slice(&buf[..n]);
            emit_progress(&app2, apk.len() as u64, total);
        }

        verify_signature(&apk, &asset.signature, &pubkey).inspect_err(|e| state.log("—", LogStatus::Err, e.clone()))?;

        let dir = app2.path().app_cache_dir().map_err(|e| e.to_string())?.join("updates");
        let _ = std::fs::remove_dir_all(&dir); // APK versi lama yang tertinggal
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = dir.join(format!("PrintBridge-{version}.apk"));
        std::fs::write(&path, &apk).map_err(|e| format!("Gagal menyimpan APK: {e}"))?;

        crate::android::install_apk(&path.to_string_lossy())?;
        state.log("—", LogStatus::Info, format!("Layar pemasangan versi {version} dibuka. Ketuk Perbarui untuk memasang."));
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(target_os = "android")]
pub fn start_background_checks(app: AppHandle, state: Arc<AppState>) {
    spawn_periodic_checks(app, state);
}

// iOS tidak didukung.
#[cfg(all(mobile, not(target_os = "android")))]
pub async fn check(_app: &AppHandle) -> Result<Option<UpdateInfo>, String> {
    Err("Pembaruan otomatis tidak didukung di perangkat ini.".into())
}

#[cfg(all(mobile, not(target_os = "android")))]
pub async fn install(_app: AppHandle, _state: Arc<AppState>) -> Result<(), String> {
    Err("Pembaruan otomatis tidak didukung di perangkat ini.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions() {
        assert!(is_newer("2.0.4", "2.0.3"));
        assert!(is_newer("2.0.10", "2.0.9"));
        assert!(is_newer("v2.1.0", "2.0.99"));
        assert!(!is_newer("2.0.3", "2.0.3"));
        assert!(!is_newer("2.0.2", "2.0.3"));
        assert!(!is_newer("2.0.3-beta", "2.0.3"));
    }

    #[test]
    fn reads_combined_latest_json() {
        let json = r#"{"version":"2.0.4","notes":"x","pub_date":"2026-12-08T02:16:19Z","platforms":{
            "windows-x86_64-nsis":{"signature":"s1","url":"https://a/setup.exe"},
            "android":{"signature":"s2","url":"https://a/PrintBridge-2.0.4.apk"}}}"#;
        let m: Manifest = serde_json::from_str(json).unwrap();
        assert_eq!((m.version.as_str(), m.notes.as_deref(), m.pub_date.as_deref()), ("2.0.4", Some("x"), Some("2026-12-08T02:16:19Z")));
        let android = &m.platforms[ANDROID_PLATFORM];
        assert_eq!((android.url.as_str(), android.signature.as_str()), ("https://a/PrintBridge-2.0.4.apk", "s2"));
    }

    /// Vektor dari `tauri signer sign` (format yang sama dengan rilis), memakai kunci uji sekali pakai
    /// yang BUKAN kunci rilis. Data yang ditandatangani: "test".
    const TEST_PUBKEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDVGQzQwNjRCRUZFMDdBNjcKUldSbmV1RHZTd2JFWHlVMXROajU1MjBuWXlnM3NuYjY5NHpGanFLMVpXV01CQkZhRlF6TGlwMysK";
    const TEST_SIG: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVSbmV1RHZTd2JFWDl2MW55OGp4RmxLSHQ3NDd5OXIraWx1dTBNUjhaeHpFclhFQXRMZk16bThOMldlQ0tuQVpqaGlaT2FkYlVPNkI0TUxJTEFRZmhyQVhFVnFHUEwxMWdVPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk2Njk2ODc2CWZpbGU6dmVjdG9yLnR4dApybTRWeWFYSEhIWW9ybytBdTAvdXFBYkRETFozek1BekxVQS9NQmg3V1pjTFo3L2Y2UlgzcC8zekphelNKbFhFRlh0NjIxRVBpKzRGeDh3RWd6R3hDdz09Cg==";

    #[test]
    fn verifies_tauri_signer_signature() {
        assert!(verify_signature(b"test", TEST_SIG, TEST_PUBKEY).is_ok());
    }

    #[test]
    fn rejects_modified_file() {
        let err = verify_signature(b"test-diubah", TEST_SIG, TEST_PUBKEY).unwrap_err();
        assert!(err.contains("ditolak"));
    }
}
