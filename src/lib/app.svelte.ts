// State aplikasi (UI).
// Di dalam Tauri, data & aksi berasal dari backend Rust (invoke + event).
// Di browser biasa (preview desain), dipakai data contoh supaya UI tetap bisa dicoba.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type {
  LogEntry, LogStatus, PaperSize, PrintExtras, PrintOptions, PrinterInfo, PrinterRole, ServerOptions, Snapshot, Stats,
  ViewId,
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

/** Token acak 32 karakter (huruf & angka) untuk API. */
const randomToken = () => {
  const chars = "ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnpqrstuvwxyz23456789";
  return Array.from(crypto.getRandomValues(new Uint8Array(32)), (b) => chars[b % chars.length]).join("");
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
  options = $state<PrintOptions>({ enableLogo: false, autoCut: true, enableCashDrawer: false, autoReconnect: false });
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

  apiUrl = $derived(`http://127.0.0.1:${this.server.port}`);
  columns = $derived(this.paper === 80 ? 48 : 32);
  active = $derived(this.printers.find((p) => p.name === this.activePrinter));

  /** Urutan menu (dipakai untuk arah transisi). Diisi oleh Sidebar. */
  viewOrder: ViewId[] = [];
  private started = false;

  // ---------- inisialisasi ----------

  async init() {
    if (this.started) return;
    this.started = true;
    if (!isTauri) return this.loadDemo();

    try {
      const snap = await invoke<Snapshot>("get_snapshot");
      this.applySnapshot(snap);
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
      ]);
      this.logo = await invoke<string | null>("get_logo");
      await this.rescan(false);
      this.persistChanges();
    } catch (e) {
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
  }

  /** Simpan otomatis setiap kali pengaturan berubah (ditunda sebentar supaya tidak menyimpan tiap ketikan). */
  private persistChanges() {
    let timer: ReturnType<typeof setTimeout> | undefined;
    let firstSettings = true;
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
          invoke("update_settings", { settings }).catch((e) => this.toast(errText(e), "err"));
        }, 450);
      });

      $effect(() => {
        const enabled = this.server.autoStart;
        if (enabled === lastAutostart) return;
        lastAutostart = enabled;
        invoke("set_autostart", { enabled })
          .then(() => this.toast(enabled ? "Autostart diaktifkan" : "Autostart dimatikan", "info"))
          .catch((e) => {
            this.toast(errText(e), "err");
            lastAutostart = !enabled;
            this.server.autoStart = !enabled;
          });
      });
    });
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
    ];
    this.stats = { jobs: 128, queue: 0, successRate: 99.2 };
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
