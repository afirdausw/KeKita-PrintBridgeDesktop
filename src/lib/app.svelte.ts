// State aplikasi (UI).
// Di dalam Tauri, data & aksi berasal dari backend Rust (invoke + event).
// Di browser biasa (preview desain), dipakai data contoh supaya UI tetap bisa dicoba.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type {
  AndroidAutostart, LogEntry, NetPrinterOptions, NetPrinterStatus, LogStatus, PaperSize, Platform, PrintExtras, PrintOptions, PrinterInfo, PrinterRole, QueueOptions, QueueStatus, UpdateInfo, UpdatePhase,
  ReceiptKind, ReceiptOptions, ServerOptions, Snapshot, Stats, ViewId,
} from "./types";
import type { IconName } from "./components/Icon.svelte";

export const VIRTUAL_PRINTER = "Virtual Printer (Simulasi/Preview)";
export const isTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

const MAX_LOGS = 1000;
const LAN_PATTERN = /^\d{1,3}(\.\d{1,3}){3}(:\d{1,5})?$/;

interface Toast { id: number; message: string; tone: LogStatus }

export interface ConfirmRequest {
  title: string;
  message: string;
  confirmLabel: string;
  cancelLabel?: string;
  icon?: IconName;
  /** Aksi berbahaya: tombol konfirmasi merah. */
  danger?: boolean;
  resolve: (ok: boolean) => void;
}

let seq = 0;
const nextId = () => ++seq;
const now = () => new Date().toTimeString().slice(0, 8);
const errText = (e: unknown) => (typeof e === "string" ? e : e instanceof Error ? e.message : String(e));
/** Teks struk + penanda QR/barcode, dengan format yang sama seperti pratinjau Virtual Printer dari backend. */
export const withExtras = (text: string, { qr, barcode }: PrintExtras = {}) =>
  [text.trimEnd(), qr?.trim() && `[QR: ${qr.trim()}]`, barcode?.trim() && `[BARCODE: ${barcode.trim()}]`]
    .filter(Boolean)
    .join("\n\n");

/**
 * Pisahkan nama printer jadi judul + keterangan dalam kurung:
 * "RPP02N (86:67:7A:91:06:ED)" → { title: "RPP02N", sub: "86:67:7A:91:06:ED" }.
 */
export const splitPrinterName = (name: string) => {
  const m = /^(.*?)\s*\(([^()]*)\)$/.exec(name.trim());
  return m && m[1] ? { title: m[1], sub: m[2] } : { title: name.trim(), sub: "" };
};
/** Nama pendek untuk label dan pilihan, mis. "COM9" atau "RPP02N". */
export const shortName = (name: string) => splitPrinterName(name).title;

/** Token acak 32 karakter (huruf & angka) untuk API. */
const randomToken = () => {
  const chars = "ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnpqrstuvwxyz23456789";
  return Array.from(crypto.getRandomValues(new Uint8Array(32)), (b) => chars[b % chars.length]).join("");
};

/** Pratinjau kasar untuk mode demo (browser tanpa Tauri). Struk asli dirakit backend. */
const demoReceipt = (kind: ReceiptKind, r: ReceiptOptions, paper: PaperSize) => {
  const w = paper === 80 ? 45 : 31;
  const center = (s: string) => s.padStart(Math.floor((w + s.length) / 2));
  const line = (a: string, b: string) => a.padEnd(w - 10) + " " + b.padStart(10);
  const sep = "-".repeat(w);
  const header = (r.headerText || "NAMA TOKO").split("\n").map(center).join("\n");
  if (kind === "order") {
    return [center("MEJA 2"), center("Pesanan Dapur"), sep, "No      : #250823001", "Pelayan : Andi", sep, "1x Special Juice", "   - Carrot", "1x Cappucino", "   * Less sugar", sep, "Total item: 2"].join("\n");
  }
  if (kind === "recap") {
    return [header, sep, center("LAPORAN PENJUALAN"), "Dari   : 08:00", "Sampai : 16:00", sep, line("Subtotal", "546.000"), sep, line("TOTAL", "628.000")].join("\n");
  }
  const inv = `${r.hashInvoice ? "#" : ""}${r.randomizeInvoice ? "6B1F0C2A9D3E4" : "250823001"}`;
  return [header, sep, `Invoice    : ${inv}`, "Kasir      : Kasir Pagi", sep, line("1x Special Juice - Carrot", "30.000"), line("1x Cappucino", "33.000"), sep, line("TOTAL DIBAYAR", "165.000"), "", center("*** Lunas ***"), (r.footerText || "").split("\n").map(center).join("\n")].join("\n");
};

const readAsDataUrl = (file: File) =>
  new Promise<string>((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result));
    reader.onerror = () => reject(new Error("Gagal membaca file gambar"));
    reader.readAsDataURL(file);
  });

class AppState {
  view = $state<ViewId>("dashboard");
  /** Arah perpindahan halaman: 1 = ke menu di bawahnya, -1 = ke atas. */
  navDir = $state(1);
  version = $state("2.0.0");
  /** Data awal dari backend sudah termuat (splash boleh ditutup). */
  ready = $state(false);
  running = $state(true);
  /** Alasan server gagal berjalan (mis. port dipakai aplikasi lain). */
  serviceError = $state<string | null>(null);
  paper = $state<PaperSize>(80);
  activePrinter = $state(VIRTUAL_PRINTER);
  scanning = $state(false);
  printing = $state(false);

  printers = $state<PrinterInfo[]>([]);
  networkPrinters = $state<string[]>([]);
  roles = $state<PrinterRole[]>([]);
  /** Token API; kosong = API tanpa token. */
  token = $state("");
  options = $state<PrintOptions>({ enableLogo: false, autoCut: true, cutFeedLines: 4, enableCashDrawer: false, autoReconnect: false });
  server = $state<ServerOptions>({ port: 8080, autoStart: false, closeToTray: true, localhostOnly: true });

  logs = $state<LogEntry[]>([]);
  stats = $state<Stats>({ jobs: 0, queue: 0, successRate: 100 });
  toasts = $state<Toast[]>([]);
  /** Dialog konfirmasi yang sedang tampil (lihat ConfirmDialog.svelte). */
  confirmRequest = $state<ConfirmRequest | null>(null);
  preview = $state<string | null>(null);
  /** Logo hitam-putih tersimpan (data URL), null kalau belum ada. */
  logo = $state<string | null>(null);
  logoBusy = $state(false);

  platform = $state<Platform>("desktop");
  /** Versi baru yang tersedia (null = tidak ada / belum dicek). */
  update = $state<UpdateInfo | null>(null);
  updatePhase = $state<UpdatePhase>("idle");
  /** Progres unduhan pembaruan, 0–1 (null kalau ukuran total tidak diketahui). */
  updateProgress = $state<number | null>(null);
  /** Menu "Lainnya" di tab bawah (mobile) sedang terbuka. */
  moreOpen = $state(false);
  /** Android: izin yang dibutuhkan supaya bisa jalan otomatis saat perangkat menyala. */
  androidAutostart = $state<AndroidAutostart>({ enabled: true, overlayNeeded: false, xiaomi: false });
  /** Layar sempit (browser preview). Di Android selalu tampilan mobile. */
  narrow = $state(typeof window !== "undefined" && window.matchMedia("(max-width: 760px)").matches);
  mobile = $derived(this.platform === "android" || this.narrow);

  /** Nama klien hasil aktivasi kode akses; kosong = belum aktivasi. */
  client = $state("");
  activating = $state(false);
  receipt = $state<ReceiptOptions>({
    template: 1, language: "indonesia", hashInvoice: true, randomizeInvoice: false, headerText: "", footerText: "Terima kasih",
  });
  queue = $state<QueueOptions>({ enabled: false, url: "", intervalSecs: 3, printer: "" });
  queueStatus = $state<QueueStatus>({ active: false, lastCheck: null, error: null, printed: 0 });
  netPrinter = $state<NetPrinterOptions>({ enabled: false, port: 9100, printer: "" });
  netPrinterStatus = $state<NetPrinterStatus>({ active: false, port: 9100, address: null, error: null });
  /** Naik setiap pengaturan tersimpan di backend (pratinjau struk memuat ulang). */
  savedVersion = $state(0);
  /** Ringkasan Mode Antrean untuk Dashboard dan halaman Struk. */
  queueSummary = $derived.by((): { tone: "off" | "ok" | "err" | "wait"; text: string } => {
    const s = this.queueStatus;
    if (!this.queue.enabled) return { tone: "off", text: "Mode Antrean mati" };
    if (!this.queue.url.trim()) return { tone: "err", text: "Isi URL server dulu" };
    if (!this.running) return { tone: "err", text: "Layanan berhenti, antrean tidak dicek" };
    if (s.error) return { tone: "err", text: s.error };
    if (s.lastCheck) return { tone: "ok", text: `Dicek ${s.lastCheck} · ${s.printed} struk tercetak sejak dibuka` };
    return { tone: "wait", text: "Menunggu pengecekan pertama…" };
  });

  apiUrl = $derived(`http://127.0.0.1:${this.server.port}`);
  /** Pilihan tujuan cetak (peran printer, lalu printer terdeteksi) untuk Mode Antrean dan printer Wi-Fi. */
  printTargets = $derived([
    ...this.roles.filter((r) => r.name.trim()).map((r) => ({ value: r.name.trim(), label: `Peran: ${r.name.trim()}` })),
    ...this.printers.filter((p) => !p.other).map((p) => ({ value: p.name, label: shortName(p.name) })),
  ]);
  columns = $derived(this.paper === 80 ? 48 : 32);
  active = $derived(this.printers.find((p) => p.name === this.activePrinter));

  /** Urutan menu (dipakai untuk arah transisi). Diisi oleh Sidebar. */
  viewOrder: ViewId[] = [];
  private started = false;

  // ---------- inisialisasi ----------

  async init() {
    if (this.started) return;
    this.started = true;
    if (typeof window !== "undefined") {
      window.matchMedia("(max-width: 760px)").addEventListener("change", (e) => (this.narrow = e.matches));
    }
    if (!isTauri) {
      this.loadDemo();
      this.ready = true;
      return;
    }

    try {
      const snap = await invoke<Snapshot>("get_snapshot");
      this.applySnapshot(snap);
      this.ready = true;
      if (this.platform === "android") {
        // Sebelum persistChanges(): nilai autostart awal tidak dianggap perubahan dari pengguna.
        await Promise.all([this.installBackHandler(), this.loadAutostart()]);
        // Kembali dari layar pengaturan Android (izin overlay / Autostart): muat ulang statusnya.
        document.addEventListener("visibilitychange", () => {
          if (!document.hidden) this.loadAutostart().catch(() => {});
        });
      }
      await Promise.all([
        listen<LogEntry>("log", (e) => {
          this.logs.unshift(e.payload);
          if (this.logs.length > MAX_LOGS) this.logs.length = MAX_LOGS;
        }),
        listen<Stats>("stats", (e) => (this.stats = e.payload)),
        listen<{ running: boolean; error: string | null }>("service", (e) => {
          this.running = e.payload.running;
          this.serviceError = e.payload.error;
        }),
        listen<string>("virtual-print", (e) => (this.preview = e.payload)),
        listen<QueueStatus>("queue", (e) => (this.queueStatus = e.payload)),
        listen<NetPrinterStatus>("netprinter", (e) => (this.netPrinterStatus = e.payload)),
        listen<UpdateInfo>("update-available", (e) => (this.update = e.payload)),
        listen<{ downloaded: number; total: number | null }>("update-progress", (e) => {
          const { downloaded, total } = e.payload;
          this.updateProgress = total ? Math.min(1, downloaded / total) : null;
        }),
      ]);
      this.logo = await invoke<string | null>("get_logo");
      this.update = await invoke<UpdateInfo | null>("get_update_status");
      await this.rescan(false);
      this.persistChanges();
    } catch (e) {
      this.ready = true;
      this.toast(`Gagal memuat data: ${errText(e)}`, "err");
    }
  }

  private applySnapshot(s: Snapshot) {
    const c = s.config;
    this.version = s.version;
    this.running = s.running;
    this.serviceError = s.serviceError;
    this.paper = c.printer.paperSize === 58 ? 58 : 80;
    this.activePrinter = c.printer.defaultPrinter || VIRTUAL_PRINTER;
    this.networkPrinters = c.printer.networkPrinters ?? [];
    this.roles = c.printer.roles ?? [];
    this.token = c.api.token ?? "";
    this.options = {
      enableLogo: c.printer.enableLogo,
      autoCut: c.printer.autoCut,
      cutFeedLines: c.printer.cutFeedLines ?? 4,
      enableCashDrawer: c.printer.enableCashDrawer,
      autoReconnect: c.printer.autoReconnect,
    };
    this.server = {
      port: c.api.port,
      localhostOnly: c.api.localhostOnly,
      closeToTray: c.ui.closeToTray,
      autoStart: s.autostart,
    };
    this.stats = s.stats;
    this.logs = s.logs;
    this.platform = s.platform;
    this.applyReceiptConfig(c);
    this.queueStatus = s.queue;
    this.netPrinter = { ...c.netPrinter };
    this.netPrinterStatus = s.netPrinter;
  }

  private applyReceiptConfig(c: Snapshot["config"]) {
    const { client, ...receipt } = c.receipt;
    this.client = client;
    this.receipt = { ...receipt, template: ([1, 2, 3].includes(receipt.template) ? receipt.template : 1) as 1 | 2 | 3 };
    this.queue = { ...c.queue };
  }

  /** Simpan otomatis setiap kali pengaturan berubah (ditunda sebentar supaya tidak menyimpan tiap ketikan). */
  private persistChanges() {
    let timer: ReturnType<typeof setTimeout> | undefined;
    let receiptTimer: ReturnType<typeof setTimeout> | undefined;
    let firstSettings = true;
    let firstReceipt = true;
    let netTimer: ReturnType<typeof setTimeout> | undefined;
    let firstNet = true;
    let lastAutostart = this.server.autoStart;

    $effect.root(() => {
      $effect(() => {
        const settings = {
          paperSize: this.paper,
          defaultPrinter: this.activePrinter,
          ...$state.snapshot(this.options),
          port: Number(this.server.port),
          localhostOnly: this.server.localhostOnly,
          closeToTray: this.server.closeToTray,
          networkPrinters: $state.snapshot(this.networkPrinters),
          roles: $state.snapshot(this.roles),
          token: this.token.trim(),
        };
        if (firstSettings) return void (firstSettings = false);
        if (!Number.isInteger(settings.port) || settings.port < 1 || settings.port > 65535) return;
        clearTimeout(timer);
        timer = setTimeout(() => {
          invoke("update_settings", { settings })
            .then(() => (this.savedVersion += 1))
            .catch((e) => this.toast(errText(e), "err"));
        }, 450);
      });

      $effect(() => {
        const settings = { ...$state.snapshot(this.netPrinter), port: Number(this.netPrinter.port) };
        if (firstNet) return void (firstNet = false);
        if (!Number.isInteger(settings.port) || settings.port < 1024 || settings.port > 65535) return;
        clearTimeout(netTimer);
        netTimer = setTimeout(() => {
          invoke("update_net_printer", { settings }).catch((e) => this.toast(errText(e), "err"));
        }, 450);
      });

      $effect(() => {
        const settings = {
          ...$state.snapshot(this.receipt),
          queueEnabled: this.queue.enabled,
          queueUrl: this.queue.url.trim(),
          queueInterval: Number(this.queue.intervalSecs) || 3,
          queuePrinter: this.queue.printer,
        };
        if (firstReceipt) return void (firstReceipt = false);
        clearTimeout(receiptTimer);
        receiptTimer = setTimeout(() => {
          invoke("update_receipt_settings", { settings })
            .then(() => (this.savedVersion += 1))
            .catch((e) => this.toast(errText(e), "err"));
        }, 450);
      });

      $effect(() => {
        const enabled = this.server.autoStart;
        if (enabled === lastAutostart) return;
        lastAutostart = enabled;
        invoke("set_autostart", { enabled })
          .then(() => {
            this.toast(enabled ? "Autostart diaktifkan" : "Autostart dimatikan", "info");
            if (this.platform === "android") return this.loadAutostart();
          })
          .catch((e) => {
            this.toast(errText(e), "err");
            lastAutostart = !enabled;
            this.server.autoStart = !enabled;
          });
      });
    });
  }

  /**
   * Tombol back Android, lewat API resmi Tauri (`onBackButtonPress`). Urutan: tutup dialog/menu →
   * kembali ke Beranda → di Beranda, tekan dua kali dalam 2 detik untuk pindah ke latar.
   * Aplikasi tidak ditutup, supaya layanan cetak dan Mode Antrean tetap berjalan.
   */
  private async installBackHandler() {
    const { onBackButtonPress } = await import("@tauri-apps/api/app");
    let lastPress = 0;
    await onBackButtonPress(() => {
      if (this.confirmRequest) return this.answerConfirm(false);
      if (this.preview !== null) return void (this.preview = null);
      if (this.moreOpen) return void (this.moreOpen = false);
      if (this.view !== "dashboard") return this.go("dashboard");

      const now = Date.now();
      if (now - lastPress < 2000) {
        lastPress = 0;
        invoke("move_to_background").catch((e) => this.toast(errText(e), "err"));
        return;
      }
      lastPress = now;
      this.toast("Tekan kembali sekali lagi untuk keluar", "info");
    });
  }

  /** Android: status jalan otomatis saat perangkat menyala, dan izin yang masih kurang. */
  async loadAutostart() {
    const status = await invoke<AndroidAutostart | null>("android_autostart_status");
    if (status) {
      this.androidAutostart = status;
      this.server.autoStart = status.enabled;
    }
  }

  async openAndroidSettings(page: "overlay" | "autostart") {
    await invoke("open_android_settings", { page }).catch((e) => this.toast(errText(e), "err"));
  }

  // ---------- navigasi & notifikasi ----------

  go(id: ViewId) {
    if (id === this.view) return;
    this.navDir = this.viewOrder.indexOf(id) > this.viewOrder.indexOf(this.view) ? 1 : -1;
    this.view = id;
  }

  toast(message: string, tone: LogStatus = "ok") {
    const id = nextId();
    this.toasts.push({ id, message, tone });
    setTimeout(() => (this.toasts = this.toasts.filter((t) => t.id !== id)), tone === "err" ? 4200 : 2600);
  }

  // ---------- aksi ----------

  async toggleService() {
    const starting = !this.running;
    if (!isTauri) {
      this.running = starting;
      this.demoLog("—", "info", starting ? `HTTP Server berjalan di port ${this.server.port}` : "HTTP Server dihentikan");
    } else {
      try {
        await invoke(starting ? "start_service" : "stop_service");
      } catch (e) {
        return this.toast(errText(e), "err");
      }
    }
    this.toast(starting ? "Layanan dijalankan" : "Layanan dihentikan", starting ? "ok" : "info");
  }

  selectPrinter(name: string) {
    if (name === this.activePrinter) return;
    this.activePrinter = name;
    this.toast("Printer aktif diganti");
  }

  // ---------- peran printer ----------

  /** Tambah peran baru. Nama yang sama (tanpa membedakan huruf besar/kecil) ditolak. */
  addRole(name = "") {
    const clean = name.trim();
    if (clean && this.roles.some((r) => r.name.trim().toLowerCase() === clean.toLowerCase())) {
      return this.toast(`Peran "${clean}" sudah ada`, "info");
    }
    this.roles.push({ name: clean, printer: this.activePrinter, backup: "" });
  }

  removeRole(index: number) {
    const [removed] = this.roles.splice(index, 1);
    if (removed?.name.trim()) this.toast(`Peran "${removed.name.trim()}" dihapus`, "info");
  }

  // ---------- token API ----------

  generateToken() {
    this.token = randomToken();
    this.toast("Token baru dibuat. Salin ke aplikasi web Anda.");
  }

  clearToken() {
    this.token = "";
    this.toast("Token dihapus, API bisa dipakai tanpa token", "info");
  }

  /** Printer LAN yang ditambahkan manual (bisa dihapus dari daftar). */
  isManualLan(name: string) {
    return this.networkPrinters.includes(name);
  }

  removeLanPrinter(name: string) {
    this.networkPrinters = this.networkPrinters.filter((n) => n !== name);
    this.printers = this.printers.filter((p) => p.name !== name);
    if (this.activePrinter === name) this.activePrinter = VIRTUAL_PRINTER;
    this.toast("Printer LAN dihapus", "info");
  }

  addLanPrinter(address: string) {
    const name = address.trim();
    const port = Number(name.split(":")[1] ?? 9100);
    if (!LAN_PATTERN.test(name) || port < 1 || port > 65535) {
      this.toast("Format alamat tidak valid, contoh 192.168.1.200:9100", "err");
      return false;
    }
    if (this.printers.some((p) => p.name === name)) {
      this.toast("Printer sudah ada di daftar", "info");
      return false;
    }
    this.networkPrinters.push(name);
    this.printers.push({ name, type: "lan", detail: `Jaringan · TCP ${port}` });
    this.toast("Printer LAN ditambahkan");
    return true;
  }

  async rescan(notify = true) {
    this.scanning = true;
    try {
      if (isTauri) {
        this.printers = await invoke<PrinterInfo[]>("list_printers");
      } else {
        await new Promise((r) => setTimeout(r, 900));
      }
      if (notify) this.toast(`${this.printers.length} printer ditemukan`);
    } catch (e) {
      this.toast(`Gagal mencari printer: ${errText(e)}`, "err");
    } finally {
      this.scanning = false;
    }
  }

  async print(text?: string, extras: PrintExtras = {}) {
    if (this.printing) return;
    if (!isTauri) return this.demoPrint(text, extras);

    this.printing = true;
    try {
      const qr = extras.qr?.trim() || null;
      const barcode = extras.barcode?.trim() || null;
      await invoke(text ? "print_text" : "test_print", { text, printer: this.activePrinter, qr, barcode });
      if (this.activePrinter !== VIRTUAL_PRINTER) this.toast(text ? "Dikirim ke printer" : "Test print dikirim");
    } catch (e) {
      this.toast(errText(e), "err");
    } finally {
      this.printing = false;
    }
  }

  async clearLogs() {
    if (isTauri) await invoke("clear_logs").catch(() => {});
    this.logs = [];
  }

  /** Tampilkan dialog konfirmasi; hasilnya true kalau pengguna menekan tombol konfirmasi. */
  confirm(request: Omit<ConfirmRequest, "resolve">) {
    this.confirmRequest?.resolve(false);
    return new Promise<boolean>((resolve) => (this.confirmRequest = { ...request, resolve }));
  }

  answerConfirm(ok: boolean) {
    const req = this.confirmRequest;
    this.confirmRequest = null;
    req?.resolve(ok);
  }

  /** Tombol power di sidebar: hentikan layanan dan tutup aplikasi setelah dikonfirmasi. */
  // ---------- pembaruan (desktop) ----------

  /** Cek manual dari tombol "Cek pembaruan". */
  async checkUpdate() {
    if (this.updatePhase !== "idle") return;
    if (!isTauri) return this.toast("Mode demo: pembaruan hanya bisa dicek di aplikasi", "info");
    this.updatePhase = "checking";
    try {
      this.update = await invoke<UpdateInfo | null>("check_update");
      if (!this.update) this.toast(`PrintBridge sudah versi terbaru (${this.version})`);
    } catch (e) {
      this.toast(errText(e), "err");
    } finally {
      this.updatePhase = "idle";
    }
  }

  /** Pasang pembaruan setelah dikonfirmasi. Aplikasi ditutup installer lalu dibuka lagi otomatis. */
  async installUpdate() {
    if (!this.update || this.updatePhase !== "idle") return;
    const android = this.platform === "android";
    const ok = await this.confirm({
      title: `Perbarui ke versi ${this.update.version}?`,
      message: android
        ? "PrintBridge akan mengunduh pembaruan lalu membuka layar pemasangan Android: ketuk Perbarui. Pengaturan dan printer tetap aman."
        : "PrintBridge akan mengunduh pembaruan, menutup sebentar (layanan cetak berhenti beberapa detik), lalu terbuka lagi otomatis. Pengaturan, logo, dan log tetap aman.",
      confirmLabel: "Perbarui sekarang",
      icon: "download",
    });
    if (!ok) return;
    this.updatePhase = "downloading";
    this.updateProgress = 0;
    try {
      await invoke("install_update");
      if (android) {
        // Layar pemasangan Android sudah terbuka; kalau dibatalkan, tombol Perbarui bisa dipakai lagi.
        this.updatePhase = "idle";
        this.updateProgress = null;
      } else {
        this.updatePhase = "installing";
      }
    } catch (e) {
      this.updatePhase = "idle";
      this.updateProgress = null;
      this.toast(errText(e), "err");
    }
  }

  async quitApp() {
    const ok = await this.confirm({
      title: "Matikan PrintBridge?",
      message:
        "Layanan cetak akan dihentikan dan aplikasi ditutup sepenuhnya (tidak ke tray). Aplikasi web tidak bisa mencetak sampai PrintBridge dibuka lagi.",
      confirmLabel: "Matikan & tutup",
      icon: "power",
      danger: true,
    });
    if (!ok) return;
    if (!isTauri) return this.toast("Mode demo: aplikasi tidak ditutup", "info");
    await invoke("quit_app").catch((e) => this.toast(errText(e), "err"));
  }

  /** Buka tautan di browser bawaan (hanya tautan yang diizinkan backend). */
  async openLink(url: string) {
    if (!isTauri) return void window.open(url, "_blank", "noopener");
    await invoke("open_link", { url }).catch((e) => this.toast(errText(e), "err"));
  }

  async openLogsFolder() {
    if (!isTauri) return this.toast("Folder log hanya bisa dibuka di aplikasi", "info");
    await invoke("open_logs_folder").catch((e) => this.toast(errText(e), "err"));
  }

  async exportLogs() {
    if (!isTauri) return this.toast("Log diekspor");
    try {
      const path = await invoke<string>("export_logs");
      this.toast(`Log disimpan: ${path}`);
    } catch (e) {
      this.toast(`Gagal mengekspor log: ${errText(e)}`, "err");
    }
  }

  /** Unggah gambar logo: backend mengubahnya ke hitam-putih lalu mengaktifkan cetak logo. */
  async uploadLogo(file: File) {
    if (this.logoBusy) return;
    if (!/^image\/(png|jpeg|bmp)$/.test(file.type)) {
      return this.toast("Pilih gambar PNG, JPG, atau BMP", "err");
    }
    if (file.size > 15 * 1024 * 1024) return this.toast("Ukuran gambar maksimal 15 MB", "err");

    this.logoBusy = true;
    try {
      const dataUrl = await readAsDataUrl(file);
      this.logo = isTauri
        ? await invoke<string>("upload_logo", { data: dataUrl.split(",")[1] ?? "", fileName: file.name })
        : dataUrl;
      this.options.enableLogo = true;
      this.toast("Logo diubah ke hitam-putih dan disimpan");
    } catch (e) {
      this.toast(errText(e), "err");
    } finally {
      this.logoBusy = false;
    }
  }

  async deleteLogo() {
    try {
      if (isTauri) await invoke("delete_logo");
      this.logo = null;
      this.options.enableLogo = false;
      this.toast("Logo dihapus", "info");
    } catch (e) {
      this.toast(errText(e), "err");
    }
  }

  // ---------- struk & antrean ----------

  /** Aktifkan kode akses klien: backend mengisi URL antrean, header/footer, dan logo struk. */
  async activate(code: string) {
    if (this.activating || !code.trim()) return false;
    this.activating = true;
    try {
      if (!isTauri) {
        await new Promise((r) => setTimeout(r, 700));
        this.client = "Kusuma Kitchen (demo)";
      } else {
        this.client = await invoke<string>("activate", { code: code.trim() });
        const snap = await invoke<Snapshot>("get_snapshot");
        this.applyReceiptConfig(snap.config);
        this.options.enableLogo = snap.config.printer.enableLogo;
        this.logo = await invoke<string | null>("get_logo");
      }
      this.toast(`Aktivasi berhasil: ${this.client}`);
      return true;
    } catch (e) {
      this.toast(errText(e), "err");
      return false;
    } finally {
      this.activating = false;
    }
  }

  async deactivate() {
    const ok = await this.confirm({
      title: "Lepas aktivasi?",
      message: `Data klien ${this.client} dilepas dan Mode Antrean dimatikan. Pengaturan printer tetap.`,
      confirmLabel: "Lepas aktivasi",
      danger: true,
    });
    if (!ok) return;
    try {
      if (isTauri) await invoke("deactivate");
      this.client = "";
      this.queue.enabled = false;
      this.queue.url = "";
      this.toast("Aktivasi dilepas", "info");
    } catch (e) {
      this.toast(errText(e), "err");
    }
  }

  /** Teks pratinjau struk contoh dengan pengaturan tersimpan. */
  async previewReceipt(kind: ReceiptKind) {
    if (!isTauri) return demoReceipt(kind, this.receipt, this.paper);
    return invoke<string>("preview_receipt", { kind });
  }

  async printSample(kind: ReceiptKind) {
    if (this.printing) return;
    if (!isTauri) {
      this.preview = demoReceipt(kind, this.receipt, this.paper);
      return;
    }
    this.printing = true;
    try {
      await invoke("print_sample_receipt", { kind, printer: this.activePrinter });
      if (this.activePrinter !== VIRTUAL_PRINTER) this.toast("Struk contoh dikirim ke printer");
    } catch (e) {
      this.toast(errText(e), "err");
    } finally {
      this.printing = false;
    }
  }

  // ---------- mode demo (browser tanpa Tauri) ----------

  testReceipt() {
    const w = this.columns;
    const line = "*".repeat(w);
    const center = (s: string) => s.padStart(Math.floor((w + s.length) / 2));
    return [line, center("PRINT TEST"), center("PrintBridge"), center(`Version: ${this.version}`), center(`Paper Size: ${this.paper} mm`), center("Status: OK"), line].join("\n");
  }

  private demoLog(printer: string, status: LogStatus, message: string) {
    this.logs.unshift({ id: nextId(), time: now(), printer, status, message });
  }

  private demoPrint(text?: string, extras: PrintExtras = {}) {
    this.demoLog(this.activePrinter.split(" ")[0], "ok", text ? "Pencetakan berhasil diproses" : "Test print berhasil");
    this.stats.jobs += 1;
    if (this.activePrinter === VIRTUAL_PRINTER) this.preview = text ? withExtras(text, extras) : this.testReceipt();
    else this.toast(text ? "Dikirim ke printer" : "Test print dikirim");
  }

  private loadDemo() {
    this.activePrinter = "COM9 (Standard Serial over Bluetooth link)";
    this.options.enableLogo = true;
    this.printers = [
      { name: VIRTUAL_PRINTER, type: "virtual", detail: "Pratinjau di layar, tanpa kertas" },
      { name: "COM9 (Standard Serial over Bluetooth link)", type: "bluetooth", detail: "Bluetooth SPP · 9600 baud" },
      { name: "POS-80C", type: "usb", detail: "Windows Spooler · RAW" },
      { name: "192.168.1.200:9100", type: "lan", detail: "Jaringan · TCP 9100" },
      { name: "RPP02N (86:67:7A:91:06:ED)", type: "bluetooth", detail: "Bluetooth SPP" },
      { name: "SOUNDPEATS Clear (7D:67:E3:29:9A:7C)", type: "bluetooth", detail: "Bluetooth SPP", other: true },
      { name: "4Connect MF Audio Receiver (E8:53:61:6D:17:52)", type: "bluetooth", detail: "Bluetooth SPP", other: true },
    ];
    this.stats = { jobs: 128, queue: 0, successRate: 99.2 };
    this.client = "Kusuma Kitchen";
    this.receipt.headerText = "KUSUMA KITCHEN\nJl. Merdeka No. 1";
    this.queue = { enabled: true, url: "https://pos.kusuma.id/api/", intervalSecs: 3, printer: "" };
    this.queueStatus = { active: true, lastCheck: "10:42:30", error: null, printed: 37 };
    this.netPrinter = { enabled: true, port: 9100, printer: "" };
    this.netPrinterStatus = { active: true, port: 9100, address: "192.168.1.102", error: null };
    this.logs = ([
      { id: nextId(), time: "10:30:10", printer: "—", status: "info", message: "Aplikasi dimulai" },
      { id: nextId(), time: "10:30:11", printer: "—", status: "info", message: "HTTP Server berjalan di port 8080" },
      { id: nextId(), time: "10:35:02", printer: "POS-80C", status: "err", message: "Printer Windows tidak ditemukan: POS-80C" },
      { id: nextId(), time: "10:41:56", printer: "COM9", status: "ok", message: "Test print berhasil" },
      { id: nextId(), time: "10:42:18", printer: "COM9", status: "ok", message: "Pencetakan berhasil diproses" },
    ] satisfies LogEntry[]).reverse();
  }
}

export const app = new AppState();
