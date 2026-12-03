//! Printer jaringan (raw TCP, biasanya port 9100).

use super::{Printer, PrinterKind};
use std::io::Write;
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpStream};
use std::time::Duration;

pub struct NetworkPrinter {
    addr: SocketAddr,
}

impl NetworkPrinter {
    pub fn new(ip: Ipv4Addr, port: u16) -> Self {
        Self { addr: SocketAddr::from((ip, port)) }
    }
}

impl Printer for NetworkPrinter {
    fn print(&self, data: &[u8]) -> Result<(), String> {
        let mut stream = TcpStream::connect_timeout(&self.addr, Duration::from_secs(3))
            .map_err(|e| format!("Printer LAN [{}] tidak bisa dihubungi: {e}", self.addr))?;
        stream.set_write_timeout(Some(Duration::from_secs(10))).ok();
        stream
            .write_all(data)
            .and_then(|_| stream.flush())
            .map_err(|e| format!("Gagal mengirim data ke [{}]: {e}", self.addr))?;
        let _ = stream.shutdown(Shutdown::Both);
        Ok(())
    }

    fn id(&self) -> String {
        self.addr.to_string()
    }

    fn kind(&self) -> PrinterKind {
        PrinterKind::Lan
    }
}
