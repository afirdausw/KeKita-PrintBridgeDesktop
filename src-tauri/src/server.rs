//! REST API lokal. Endpoint dan format respons sama dengan versi Java:
//! `{ "success": bool, "message": string, "data": any }`.

use crate::logger::LogStatus;
use crate::printer::discovery;
use crate::service::{self, PrintRequest};
use crate::state::AppState;
use axum::{
    Json, Router,
    body::Bytes,
    extract::{DefaultBodyLimit, Query, Request, State},
    http::{HeaderValue, Method, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::Arc;
use tokio::sync::oneshot;

const MAX_BODY: usize = 10 * 1024 * 1024;

pub struct ServerHandle {
    shutdown: oneshot::Sender<()>,
}

type AppStateArc = Arc<AppState>;

#[derive(Serialize)]
struct ApiResponse {
    success: bool,
    message: String,
    data: Value,
}

fn reply(status: StatusCode, success: bool, message: impl Into<String>, data: Value) -> Response {
    (status, Json(ApiResponse { success, message: message.into(), data })).into_response()
}

fn ok(message: impl Into<String>, data: Value) -> Response {
    reply(StatusCode::OK, true, message, data)
}

fn fail(status: StatusCode, message: impl Into<String>) -> Response {
    reply(status, false, message, Value::Null)
}

#[derive(Deserialize)]
struct PrinterQuery {
    printer: Option<String>,
}

pub async fn start(state: AppStateArc) -> Result<(), String> {
    if state.is_running() {
        return Ok(());
    }
    let cfg = state.config();
    let port = cfg.api.port;
    let host = if cfg.api.localhost_only { "127.0.0.1" } else { "0.0.0.0" };

    let listener = match tokio::net::TcpListener::bind((host, port)).await {
        Ok(l) => l,
        Err(e) => {
            let msg = if e.kind() == std::io::ErrorKind::AddrInUse {
                format!("Port {port} sedang dipakai aplikasi lain (mungkin PrintBridge versi lama masih berjalan). Tutup aplikasi itu, atau ganti port di halaman Server.")
            } else {
                format!("Gagal menjalankan HTTP Server pada port {port}: {e}")
            };
            state.log("—", LogStatus::Err, msg.clone());
            state.set_service_error(Some(msg.clone()));
            state.emit_service();
            return Err(msg);
        }
    };

    let (tx, rx) = oneshot::channel::<()>();
    let app = routes(state.clone());
    tauri::async_runtime::spawn(async move {
        let _ = axum::serve(listener, app).with_graceful_shutdown(async { rx.await.ok(); }).await;
    });

    *state.server.lock().unwrap_or_else(|e| e.into_inner()) = Some(ServerHandle { shutdown: tx });
    state.set_service_error(None);
    let scope = if cfg.api.localhost_only { "" } else { " (terbuka ke jaringan)" };
    state.log("—", LogStatus::Info, format!("HTTP Server berjalan di port {port}{scope}"));
    state.emit_service();
    Ok(())
}

pub fn stop(state: &AppState) {
    let handle = state.server.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(h) = handle {
        let _ = h.shutdown.send(());
        state.set_service_error(None);
        state.log("—", LogStatus::Info, "HTTP Server dihentikan");
        state.emit_service();
    }
}

fn routes(state: AppStateArc) -> Router {
    Router::new()
        .route("/status", get(status).post(status))
        .route("/printers", get(printers).post(printers))
        .route("/print", post(print))
        .route("/print/raw", post(print))
        .route("/printer/raw", post(print))
        .route("/receipt", post(print_receipt))
        .route("/print/receipt", post(print_receipt))
        .route("/test", post(test))
        .route("/openDrawer", post(open_drawer))
        .fallback(|| async { fail(StatusCode::NOT_FOUND, "Endpoint tidak ditemukan") })
        .layer(DefaultBodyLimit::max(MAX_BODY))
        .layer(middleware::from_fn_with_state(state.clone(), auth))
        // CORS paling luar: preflight dijawab tanpa token, dan respons 401 tetap membawa header CORS.
        .layer(middleware::from_fn(cors))
        .with_state(state)
}

/// CORS untuk semua origin + izin Private Network Access (Chrome) agar web HTTPS bisa memanggil localhost.
async fn cors(req: Request, next: Next) -> Response {
    let requested_headers = req.headers().get(header::ACCESS_CONTROL_REQUEST_HEADERS).cloned();
    let mut res = if req.method() == Method::OPTIONS {
        StatusCode::NO_CONTENT.into_response()
    } else {
        next.run(req).await
    };
    let h = res.headers_mut();
    h.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
    h.insert(header::ACCESS_CONTROL_ALLOW_METHODS, HeaderValue::from_static("GET, POST, OPTIONS"));
    h.insert(
        header::ACCESS_CONTROL_ALLOW_HEADERS,
        requested_headers.unwrap_or_else(|| HeaderValue::from_static("*")),
    );
    h.insert(header::ACCESS_CONTROL_MAX_AGE, HeaderValue::from_static("600"));
    h.insert("access-control-allow-private-network", HeaderValue::from_static("true"));
    res
}

/// Token API (opsional). Kalau `api.token` diisi, semua endpoint kecuali `/status` wajib membawa token.
async fn auth(State(state): State<AppStateArc>, req: Request, next: Next) -> Response {
    let expected = state.config().api.token.trim().to_string();
    if expected.is_empty() || req.uri().path() == "/status" {
        return next.run(req).await;
    }
    match provided_token(req.headers(), req.uri().query()) {
        Some(token) if same_token(&token, &expected) => next.run(req).await,
        provided => {
            let why = if provided.is_some() { "salah" } else { "tidak dikirim" };
            state.log("—", LogStatus::Err, format!("Request {} ditolak: token API {why}", req.uri().path()));
            fail(StatusCode::UNAUTHORIZED, "Token API tidak valid. Kirim header Authorization: Bearer <token>.")
        }
    }
}

/// Token dari header `Authorization: Bearer …`, header `X-PrintBridge-Token`, atau query `?token=`.
fn provided_token(headers: &axum::http::HeaderMap, query: Option<&str>) -> Option<String> {
    let header = |name: &str| headers.get(name).and_then(|v| v.to_str().ok()).map(str::trim);
    if let Some(bearer) = header("authorization").and_then(|v| v.strip_prefix("Bearer ").or(v.strip_prefix("bearer "))) {
        return Some(bearer.trim().to_string());
    }
    if let Some(token) = header("x-printbridge-token").filter(|t| !t.is_empty()) {
        return Some(token.to_string());
    }
    query?.split('&').find_map(|pair| pair.strip_prefix("token=")).map(str::to_string)
}

/// Bandingkan token dalam waktu yang sama panjang (tidak bocor lewat lama respons).
fn same_token(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

async fn status(State(state): State<AppStateArc>) -> Response {
    let cfg = state.config();
    ok("PrintBridge is running", json!({ "application": cfg.application.name, "version": cfg.application.version }))
}

async fn printers(State(state): State<AppStateArc>) -> Response {
    let cfg = state.config();
    match tauri::async_runtime::spawn_blocking(move || discovery::all(&cfg)).await {
        Ok(list) => ok("Printer list", json!(list)),
        Err(e) => fail(StatusCode::INTERNAL_SERVER_ERROR, format!("Gagal membaca daftar printer: {e}")),
    }
}

/// Body JSON `{printer, data, text, paper, copies}`, atau byte ESC/POS mentah dengan `?printer=`.
async fn print(State(state): State<AppStateArc>, Query(q): Query<PrinterQuery>, body: Bytes) -> Response {
    if body.is_empty() {
        return fail(StatusCode::BAD_REQUEST, "Request body tidak boleh kosong.");
    }
    let result = match serde_json::from_slice::<PrintRequest>(&body) {
        Ok(mut req) if req.has_content() => {
            if let Err(e) = req.validate() {
                return fail(StatusCode::BAD_REQUEST, e);
            }
            if req.printer.as_deref().is_none_or(|p| p.trim().is_empty()) {
                req.printer = q.printer;
            }
            service::print_request(state, req).await.map(|_| "Print success")
        }
        Ok(_) if looks_like_json(&body) => {
            return fail(StatusCode::BAD_REQUEST, "Data cetak (data / text / qr / barcode) tidak boleh kosong.");
        }
        // Body diawali "{" tapi rusak (mis. bukan UTF-8): tolak, jangan sampai teks JSON tercetak di kertas.
        Err(e) if looks_like_json(&body) => {
            return fail(StatusCode::BAD_REQUEST, format!("JSON tidak valid (pastikan dikirim sebagai UTF-8): {e}"));
        }
        _ => service::print_raw(state, q.printer, body.to_vec()).await.map(|_| "Direct raw print success"),
    };
    match result {
        Ok(msg) => ok(msg, Value::Null),
        Err(e) => fail(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

/// Byte ESC/POS mentah diawali perintah (mis. ESC @), bukan "{". Jadi body yang diawali "{" pasti maksudnya JSON.
fn looks_like_json(body: &[u8]) -> bool {
    body.iter().find(|b| !b.is_ascii_whitespace()) == Some(&b'{')
}

fn parse_body(body: &Bytes) -> PrintRequest {
    serde_json::from_slice(body).unwrap_or_default()
}

/// Struk dari data transaksi (Mode Bridge): JSON sama dengan baris antrean (`tipe` bill / recap / order),
/// ditambah opsional `printer`, `copies`, dan `job_id` (anti cetak dua kali).
async fn print_receipt(State(state): State<AppStateArc>, Query(q): Query<PrinterQuery>, body: Bytes) -> Response {
    let root = match serde_json::from_slice::<Value>(&body) {
        Ok(Value::Object(o)) => o,
        Ok(_) => return fail(StatusCode::BAD_REQUEST, "Body harus berupa objek JSON."),
        Err(e) => return fail(StatusCode::BAD_REQUEST, format!("JSON tidak valid (pastikan dikirim sebagai UTF-8): {e}")),
    };
    let printer = root
        .get("printer")
        .and_then(Value::as_str)
        .filter(|p| !p.trim().is_empty())
        .map(String::from)
        .or(q.printer);
    let copies = root.get("copies").and_then(Value::as_u64).unwrap_or(1).clamp(1, 10) as u32;
    match service::print_receipt(state, root, printer, copies, service::ReceiptSource::Local).await {
        Ok(service::ReceiptOutcome::Printed) => ok("Print success", json!({ "duplicate": false })),
        Ok(service::ReceiptOutcome::Duplicate) => ok("Struk ini sudah dicetak sebelumnya", json!({ "duplicate": true })),
        Err(service::ReceiptError::Invalid(e)) => fail(StatusCode::BAD_REQUEST, e),
        Err(service::ReceiptError::Print(e)) => fail(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

async fn test(State(state): State<AppStateArc>, Query(q): Query<PrinterQuery>, body: Bytes) -> Response {
    let req = parse_body(&body);
    let printer = req.printer.clone().filter(|p| !p.trim().is_empty()).or(q.printer);
    match service::test_print(state, printer, req.paper()).await {
        Ok(_) => ok("Test print success", Value::Null),
        Err(e) => fail(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

async fn open_drawer(State(state): State<AppStateArc>, Query(q): Query<PrinterQuery>, body: Bytes) -> Response {
    let req = parse_body(&body);
    let printer = req.printer.filter(|p| !p.trim().is_empty()).or(q.printer);
    match service::open_drawer(state, printer).await {
        Ok(_) => ok("Drawer opened", Value::Null),
        Err(e) => fail(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderMap;

    fn headers(pairs: &[(&'static str, &str)]) -> HeaderMap {
        let mut h = HeaderMap::new();
        for (k, v) in pairs {
            h.insert(*k, v.parse().unwrap());
        }
        h
    }

    #[test]
    fn reads_token_from_bearer_header_or_query() {
        assert_eq!(provided_token(&headers(&[("authorization", "Bearer abc123")]), None).as_deref(), Some("abc123"));
        assert_eq!(provided_token(&headers(&[("x-printbridge-token", "abc123")]), None).as_deref(), Some("abc123"));
        assert_eq!(provided_token(&HeaderMap::new(), Some("printer=COM9&token=abc123")).as_deref(), Some("abc123"));
        assert_eq!(provided_token(&HeaderMap::new(), Some("printer=COM9")), None);
        assert_eq!(provided_token(&headers(&[("authorization", "Basic xyz")]), None), None);
    }

    #[test]
    fn detects_json_body() {
        assert!(looks_like_json(b"  \n{\"text\":\"x\"}"));
        assert!(!looks_like_json(&[0x1B, 0x40, b'H', b'i']));
        assert!(!looks_like_json(b""));
    }

    #[test]
    fn compares_tokens_exactly() {
        assert!(same_token("abc123", "abc123"));
        assert!(!same_token("abc124", "abc123"));
        assert!(!same_token("abc", "abc123"));
    }
}
