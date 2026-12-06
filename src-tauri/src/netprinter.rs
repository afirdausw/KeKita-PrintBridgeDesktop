//! Printer Wi-Fi: perangkat ini menyamar sebagai printer jaringan biasa (raw TCP, port 9100).
//!
//! Byte ESC/POS yang dikirim perangkat lain di jaringan yang sama (mis. PrintBridge desktop dengan
//! printer LAN `192.168.1.102:9100`, atau aplikasi kasir yang mendukung printer LAN) diteruskan ke
//! printer perangkat ini (mis. printer Bluetooth di HP kasir). Tanpa server dan tanpa internet.

use crate::logger::LogStatus;
use crate::service;
use crate::state::AppState;
use serde::Serialize;
use std::collections::HashMap;
use std::io::{ErrorKind, Read};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};
use tauri::Emitter;

/// Batas satu kiriman (logo + struk panjang masih jauh di bawah ini).
const MAX_JOB_BYTES: usize = 10 * 1024 * 1024;
/// Kiriman dianggap selesai kalau pengirim diam selama ini (sebagian pengirim tidak menutup koneksi).
const IDLE_END: Duration = Duration::from_millis(1500);
/// Batas waktu satu koneksi, supaya koneksi menggantung tidak memakan thread selamanya.
const MAX_CONNECTION: Duration = Duration::from_secs(30);

#[derive(Serialize, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NetPrinterStatus {
    /// Sedang menerima cetakan.
    pub active: bool,
    pub port: u16,
    /// Alamat perangkat ini di jaringan (untuk diisi di perangkat pengirim), mis. "192.168.1.102".
    pub address: Option<String>,
    /// Gagal membuka port (mis. dipakai aplikasi lain).
    pub error: Option<String>,
}

static STATUS: Mutex<Option<NetPrinterStatus>> = Mutex::new(None);
/// Waktu (detik) peringatan "permintaan web" terakhir per pengirim.
static LAST_WEB_WARNING: LazyLock<Mutex<HashMap<IpAddr, u64>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

pub fn status() -> NetPrinterStatus {
    STATUS.lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_default()
}

fn set_status(state: &AppState, next: NetPrinterStatus) {
    let mut guard = STATUS.lock().unwrap_or_else(|e| e.into_inner());
    if guard.as_ref() != Some(&next) {
        *guard = Some(next.clone());
        let _ = state.app.emit("netprinter", next);
    }
}

/// Alamat IPv4 perangkat ini di jaringan lokal. Socket UDP hanya "diarahkan" (tanpa mengirim paket)
/// supaya sistem memilih antarmuka yang dipakai ke luar, biasanya Wi-Fi.
pub fn local_address() -> Option<String> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (!ip.is_loopback() && !ip.is_unspecified()).then(|| ip.to_string())
}

/// Jalankan di thread sendiri (sekali saat aplikasi mulai). Port dibuka/ditutup mengikuti
/// pengaturan dan status layanan, dibaca ulang tiap detik.
pub fn start(state: Arc<AppState>) {
    std::thread::Builder::new()
        .name("printbridge-netprinter".into())
        .spawn(move || run(state))
        .expect("gagal menjalankan thread printer Wi-Fi");
}

fn run(state: Arc<AppState>) {
    let mut listener: Option<(u16, TcpListener)> = None;
    let mut last_error: Option<String> = None;

    loop {
        let cfg = state.config().net_printer;
        let wanted = cfg.enabled && state.is_running();

        match (&listener, wanted) {
            (Some((port, _)), true) if *port == cfg.port => {}
            (_, true) => {
                listener = None;
                match open(cfg.port) {
                    Ok(l) => {
                        last_error = None;
                        let address = local_address();
                        let shown = address.clone().unwrap_or_else(|| "alamat-perangkat".into());
                        state.log("—", LogStatus::Info, format!("Printer Wi-Fi aktif di {shown}:{}", cfg.port));
                        listener = Some((cfg.port, l));
                        set_status(&state, NetPrinterStatus { active: true, port: cfg.port, address, error: None });
                    }
                    Err(e) => {
                        if last_error.as_deref() != Some(e.as_str()) {
                            state.log("—", LogStatus::Err, e.clone());
                            last_error = Some(e.clone());
                        }
                        set_status(&state, NetPrinterStatus { active: false, port: cfg.port, address: None, error: Some(e) });
                    }
                }
            }
            (Some(_), false) => {
                listener = None;
                state.log("—", LogStatus::Info, "Printer Wi-Fi dimatikan");
                set_status(&state, NetPrinterStatus { port: cfg.port, ..Default::default() });
            }
            (None, false) => {
                last_error = None;
                set_status(&state, NetPrinterStatus { port: cfg.port, ..Default::default() });
            }
        }

        let Some((_, l)) = &listener else {
            std::thread::sleep(Duration::from_secs(1));
            continue;
        };
        // Terima koneksi selama sekitar 1 detik, lalu cek ulang pengaturan.
        let until = Instant::now() + Duration::from_secs(1);
        while Instant::now() < until {
            match l.accept() {
                Ok((stream, peer)) => {
                    let state = state.clone();
                    let printer = Some(cfg.printer.clone());
                    std::thread::spawn(move || handle(&state, stream, peer, printer));
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(100)),
                Err(_) => std::thread::sleep(Duration::from_millis(200)),
            }
        }
    }
}

fn open(port: u16) -> Result<TcpListener, String> {
    let l = TcpListener::bind(("0.0.0.0", port)).map_err(|e| {
        if e.kind() == ErrorKind::AddrInUse {
            format!("Printer Wi-Fi: port {port} sedang dipakai aplikasi lain. Ganti port di halaman Printer.")
        } else {
            format!("Printer Wi-Fi gagal dibuka di port {port}: {e}")
        }
    })?;
    l.set_nonblocking(true).map_err(|e| e.to_string())?;
    Ok(l)
}

/// Awal kiriman berupa permintaan web (browser, `fetch`, cek kesehatan), bukan data printer.
/// HTTP: "GET / HTTP/1.1", "POST /print HTTP/1.1", dst. HTTPS: TLS ClientHello diawali 0x16 0x03.
fn is_web_request(data: &[u8]) -> bool {
    if data.len() >= 2 && data[0] == 0x16 && data[1] == 0x03 {
        return true;
    }
    let line_end = data.iter().position(|b| *b == b'\n').unwrap_or(data.len()).min(512);
    let first = String::from_utf8_lossy(&data[..line_end]);
    let methods = ["GET ", "POST ", "HEAD ", "PUT ", "OPTIONS ", "DELETE ", "PATCH ", "CONNECT "];
    methods.iter().any(|m| first.starts_with(m)) && first.contains(" HTTP/")
}

const WEB_REPLY: &str = "HTTP/1.1 400 Bad Request\r\nContent-Type: text/plain; charset=utf-8\r\nConnection: close\r\n\r\n\
Ini alamat printer Wi-Fi PrintBridge (raw TCP), bukan halaman web.\n\
Pakai alamat ini sebagai printer LAN di PrintBridge desktop atau aplikasi kasir, jangan dibuka di browser.\n\
Aplikasi web memanggil PrintBridge lewat http://127.0.0.1:8080 di perangkatnya sendiri.\n";

/// Kumpulkan byte sampai pengirim menutup koneksi atau diam sejenak, lalu cetak.
fn handle(state: &AppState, mut stream: TcpStream, peer: SocketAddr, printer: Option<String>) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(IDLE_END));
    let started = Instant::now();
    let mut data = Vec::new();
    let mut buf = [0u8; 16 * 1024];

    loop {
        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                let first_chunk = data.is_empty();
                data.extend_from_slice(&buf[..n]);
                // Browser / fetch ke port printer: jangan dicetak (teks HTTP akan keluar di kertas).
                if first_chunk && is_web_request(&data) {
                    use std::io::Write;
                    if data[0] != 0x16 {
                        let _ = stream.write_all(WEB_REPLY.as_bytes());
                    }
                    let now = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_secs())
                        .unwrap_or(0);
                    // Satu catatan per menit per pengirim, supaya favicon/ulang browser tidak membanjiri log.
                    let mut last = LAST_WEB_WARNING.lock().unwrap_or_else(|e| e.into_inner());
                    if last.get(&peer.ip()).is_none_or(|t| now - t >= 60) {
                        last.insert(peer.ip(), now);
                        state.log(
                            "—",
                            LogStatus::Info,
                            format!(
                                "Printer Wi-Fi: permintaan web dari {} diabaikan (alamat printer dibuka di browser?)",
                                peer.ip()
                            ),
                        );
                    }
                    return;
                }
                if data.len() > MAX_JOB_BYTES {
                    state.log("—", LogStatus::Err, format!("Kiriman dari {} terlalu besar, diabaikan", peer.ip()));
                    return;
                }
            }
            // Diam sejenak setelah ada data = kiriman selesai. Belum ada data = tunggu lagi (sampai batas).
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                if !data.is_empty() || started.elapsed() > MAX_CONNECTION {
                    break;
                }
            }
            Err(_) => break,
        }
        if started.elapsed() > MAX_CONNECTION {
            break;
        }
    }

    if data.is_empty() {
        return; // mis. pengecekan koneksi tanpa data
    }
    // Hasil cetak (berhasil/gagal) sudah dicatat ke log oleh service.
    let _ = service::print_passthrough_blocking(state, printer, data, &peer.ip().to_string());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_web_requests() {
        assert!(is_web_request(b"GET / HTTP/1.1\r\nHost: 192.168.1.102:9100\r\n\r\n"));
        assert!(is_web_request(b"POST /print HTTP/1.1\r\nContent-Type: application/json\r\n"));
        assert!(is_web_request(b"OPTIONS /receipt HTTP/1.1\r\n"));
        assert!(is_web_request(&[0x16, 0x03, 0x01, 0x02, 0x00])); // TLS ClientHello
        // Data printer sungguhan
        assert!(!is_web_request(&[0x1B, 0x40, b'G', b'E', b'T', b' ']));
        assert!(!is_web_request(b"GET READY\nTotal 48.000\n")); // teks biasa tanpa " HTTP/"
        assert!(!is_web_request(b"Halo dunia\n"));
    }

    #[test]
    fn finds_no_loopback_address() {
        // Di mesin uji tanpa jaringan boleh None, tapi tidak pernah 127.0.0.1.
        assert_ne!(local_address().as_deref(), Some("127.0.0.1"));
    }
}
