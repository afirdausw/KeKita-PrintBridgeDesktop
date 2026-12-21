export type ViewId = "dashboard" | "printer" | "receipt" | "print" | "server" | "logs" | "help";

export type Platform = "desktop" | "android";

/** Android: jalan otomatis saat perangkat menyala. */
export interface AndroidAutostart {
  enabled: boolean;
  /** Android 10+: izin "Tampil di atas aplikasi lain" belum diberikan. */
  overlayNeeded: boolean;
  /** Perangkat Xiaomi: izin Autostart MIUI perlu dinyalakan manual. */
  xiaomi: boolean;
}

/** Jenis struk dari data transaksi. */
export type ReceiptKind = "bill" | "order" | "recap";

/** Format struk (bill/recap/order) dan Mode Antrean. */
export interface ReceiptOptions {
  template: 1 | 2 | 3;
  language: "indonesia" | "english";
  hashInvoice: boolean;
  randomizeInvoice: boolean;
  headerText: string;
  footerText: string;
}

export interface QueueOptions {
  enabled: boolean;
  url: string;
  intervalSecs: number;
  /** Printer atau peran; kosong = printer aktif. */
  printer: string;
}

/** Printer Wi-Fi: perangkat ini menerima cetakan raw (port 9100) dari perangkat lain. */
export interface NetPrinterOptions {
  enabled: boolean;
  port: number;
  /** Printer atau peran tujuan; kosong = printer aktif. */
  printer: string;
}

export interface NetPrinterStatus {
  active: boolean;
  port: number;
  /** Alamat perangkat ini di jaringan, mis. "192.168.1.102". */
  address: string | null;
  error: string | null;
}

export interface QueueStatus {
  active: boolean;
  lastCheck: string | null;
  error: string | null;
  printed: number;
}

export type PrinterType = "virtual" | "bluetooth" | "serial" | "usb" | "lan";

export interface PrinterInfo {
  name: string;
  type: PrinterType;
  detail: string;
  default?: boolean;
  /** Kemungkinan bukan printer (mis. headset Bluetooth): ditampilkan di grup terpisah. */
  other?: boolean;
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

/** Versi baru di GitHub Releases (desktop). */
export interface UpdateInfo {
  version: string;
  currentVersion: string;
  notes: string | null;
  date: string | null;
}

/** idle = belum/sudah dicek, checking, downloading (ada progres), installing (aplikasi akan ditutup). */
export type UpdatePhase = "idle" | "checking" | "downloading" | "installing";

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
  /** Baris kosong sebelum kertas dipotong (auto cut), 0–8. */
  cutFeedLines: number;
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
  receipt: ReceiptOptions & { client: string };
  queue: QueueOptions;
  netPrinter: NetPrinterOptions;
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
  queue: QueueStatus;
  netPrinter: NetPrinterStatus;
  platform: Platform;
}
