//! Aktivasi kode akses klien, sama dengan wizard PrintBridge Android (Java):
//! `GET https://devyana.my.id/verify.php?kode=...` mengembalikan nama klien, URL antrean,
//! header/footer struk, dan logo struk.

use crate::logger::LogStatus;
use crate::state::AppState;
use serde::Deserialize;

const VERIFY_URL: &str = "https://devyana.my.id/verify.php";

#[derive(Deserialize)]
struct VerifyResponse {
    client: String,
    settings: VerifySettings,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct VerifySettings {
    url: String,
    logo_print: String,
    header_text: String,
    footer_text: String,
}

/// Aktifkan kode akses: isi pengaturan klien dan Mode Antrean. Mengembalikan nama klien.
pub fn activate(state: &AppState, code: &str) -> Result<String, String> {
    let code = code.trim();
    if code.is_empty() {
        return Err("Kode akses tidak boleh kosong".into());
    }
    let agent = crate::queue::agent();
    let mut res = agent.get(VERIFY_URL).query("kode", code).call().map_err(|e| match e {
        ureq::Error::StatusCode(_) => "Kode akses tidak valid".to_string(),
        other => format!("Server aktivasi tidak bisa dihubungi: {other}"),
    })?;
    let body = res.body_mut().read_to_string().map_err(|e| format!("Gagal membaca respons aktivasi: {e}"))?;
    let verified: VerifyResponse =
        serde_json::from_str(body.trim()).map_err(|_| "Kode akses tidak valid".to_string())?;

    // Logo struk: unduh, ubah ke hitam-putih, simpan. Gagal unduh logo tidak membatalkan aktivasi.
    let cfg = state.config();
    let logo_saved = if verified.settings.logo_print.trim().is_empty() {
        false
    } else {
        match download_logo(&agent, verified.settings.logo_print.trim(), cfg.printer.paper_size, &cfg.printer.logo_path) {
            Ok(()) => true,
            Err(e) => {
                state.log("—", LogStatus::Info, format!("Logo struk tidak bisa diunduh: {e}"));
                false
            }
        }
    };

    let client = verified.client.trim().to_string();
    let s = verified.settings;
    state.update_config(|c| {
        c.receipt.client = client.clone();
        c.receipt.header_text = s.header_text;
        c.receipt.footer_text = s.footer_text;
        if !s.url.trim().is_empty() {
            c.queue.url = s.url.trim().to_string();
            c.queue.enabled = true;
        }
        if logo_saved {
            c.printer.enable_logo = true;
        }
    })?;
    state.log("—", LogStatus::Ok, format!("Aktivasi berhasil: {client}"));
    Ok(client)
}

fn download_logo(agent: &ureq::Agent, url: &str, paper: u8, logo_path: &str) -> Result<(), String> {
    let mut res = agent.get(url).call().map_err(|e| e.to_string())?;
    let bytes = res
        .body_mut()
        .with_config()
        .limit(crate::logo::MAX_UPLOAD_BYTES as u64)
        .read_to_vec()
        .map_err(|e| e.to_string())?;
    let img = crate::logo::process(&bytes, paper)?;
    crate::logo::save(&img, logo_path)
}

/// Lepas aktivasi: hapus data klien dan matikan Mode Antrean (pengaturan printer tetap).
pub fn deactivate(state: &AppState) -> Result<(), String> {
    let client = state.config().receipt.client;
    state.update_config(|c| {
        c.receipt.client.clear();
        c.queue.enabled = false;
        c.queue.url.clear();
    })?;
    state.log("—", LogStatus::Info, format!("Aktivasi {client} dilepas"));
    Ok(())
}
