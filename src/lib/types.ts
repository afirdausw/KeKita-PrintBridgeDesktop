export type ViewId = "dashboard" | "printer" | "print" | "server" | "logs" | "help";

export type PrinterType = "virtual" | "bluetooth" | "serial" | "usb" | "lan";

export interface PrinterInfo {
  name: string;
  type: PrinterType;
  detail: string;
  default?: boolean;
}

export type LogStatus = "ok" | "err" | "info";

export interface LogEntry {
  id: number;
  time: string;
  printer: string;
  status: LogStatus;
  message: string;
}

export type PaperSize = 58 | 80;

/** Peran printer: request dengan printer = nama peran dikirim ke printer ini (dan cadangannya). */
export interface PrinterRole {
  name: string;
  printer: string;
  /** Kosong = tanpa cadangan. */
  backup: string;
}

/** Tambahan di bawah struk. */
export interface PrintExtras {
  qr?: string;
  barcode?: string;
}

export interface PrintOptions {
  enableLogo: boolean;
  autoCut: boolean;
  enableCashDrawer: boolean;
  autoReconnect: boolean;
}

export interface ServerOptions {
  port: number;
  autoStart: boolean;
  closeToTray: boolean;
  localhostOnly: boolean;
}

export interface Stats {
  jobs: number;
  queue: number;
  successRate: number;
}

/** Bentuk `application.json` dari backend Rust. */
export interface BackendConfig {
  api: { port: number; localhostOnly: boolean; token: string };
  printer: PrintOptions & {
    paperSize: number;
    defaultPrinter: string;
    networkPrinters: string[];
    roles: PrinterRole[];
  };
  ui: { closeToTray: boolean };
}

export interface Snapshot {
  version: string;
  running: boolean;
  apiUrl: string;
  serviceError: string | null;
  config: BackendConfig;
  autostart: boolean;
  stats: Stats;
  logs: LogEntry[];
}
