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
            let msg = format!("Gagal menjalankan HTTP Server pada port {port}: {e}");
            state.log("—", LogStatus::Err, msg.clone());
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
    let scope = if cfg.api.localhost_only { "" } else { " (terbuka ke jaringan)" };
    state.log("—", LogStatus::Info, format!("HTTP Server berjalan di port {port}{scope}"));
    state.emit_service();
    Ok(())
}

pub fn stop(state: &AppState) {
    let handle = state.server.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(h) = handle {
        let _ = h.shutdown.send(());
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
        .route("/test", post(test))
        .route("/openDrawer", post(open_drawer))
        .fallback(|| async { fail(StatusCode::NOT_FOUND, "Endpoint tidak ditemukan") })
        .layer(DefaultBodyLimit::max(MAX_BODY))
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
            if req.printer.as_deref().is_none_or(|p| p.trim().is_empty()) {
                req.printer = q.printer;
            }
            service::print_request(state, req).await.map(|_| "Print success")
        }
        Ok(_) if body.first() == Some(&b'{') => {
            return fail(StatusCode::BAD_REQUEST, "Data cetak (data / text) tidak boleh kosong.");
        }
        _ => service::print_raw(state, q.printer, body.to_vec()).await.map(|_| "Direct raw print success"),
    };
    match result {
        Ok(msg) => ok(msg, Value::Null),
        Err(e) => fail(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

fn parse_body(body: &Bytes) -> PrintRequest {
    serde_json::from_slice(body).unwrap_or_default()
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
