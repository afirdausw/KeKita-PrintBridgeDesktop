//! Printer serial / Bluetooth SPP (port COM).

use super::{Printer, PrinterKind};
use std::io::Write;
use std::sync::mpsc;
use std::time::Duration;

const BAUD_RATE: u32 = 9600;
/// Membuka port Bluetooth yang printernya mati bisa menggantung lama; batasi waktunya.
const OPEN_TIMEOUT: Duration = Duration::from_secs(4);

pub struct SerialPrinter {
    port: String,
    bluetooth: bool,
}

impl SerialPrinter {
    pub fn new(port: String, bluetooth: bool) -> Self {
        Self { port, bluetooth }
    }
}

impl Printer for SerialPrinter {
    fn print(&self, data: &[u8]) -> Result<(), String> {
        let port_name = self.port.clone();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let result = serialport::new(&port_name, BAUD_RATE)
                .data_bits(serialport::DataBits::Eight)
                .stop_bits(serialport::StopBits::One)
                .parity(serialport::Parity::None)
                .timeout(Duration::from_secs(2))
                .open();
            // Kalau penunggu sudah menyerah, port yang terlanjur terbuka langsung ditutup (di-drop).
            let _ = tx.send(result);
        });

        let mut port = match rx.recv_timeout(OPEN_TIMEOUT) {
            Ok(Ok(port)) => port,
            Ok(Err(e)) => return Err(format!("Port [{}] tidak bisa dibuka: {e}", self.port)),
            Err(_) => {
                return Err(format!(
                    "Port [{}] tidak merespon (timeout). Kemungkinan ini Incoming Port, atau printer Bluetooth mati/terputus.",
                    self.port
                ));
            }
        };

        port.write_all(data).map_err(|e| format!("Gagal mengirim data ke [{}]: {e}", self.port))?;
        port.flush().map_err(|e| format!("Gagal mengirim data ke [{}]: {e}", self.port))?;
        // Beri waktu buffer serial selesai terkirim sebelum port ditutup.
        std::thread::sleep(Duration::from_millis(200));
        Ok(())
    }

    fn id(&self) -> String {
        self.port.to_ascii_uppercase()
    }

    fn kind(&self) -> PrinterKind {
        if self.bluetooth { PrinterKind::Bluetooth } else { PrinterKind::Serial }
    }
}
