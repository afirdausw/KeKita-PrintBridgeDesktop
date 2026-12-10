<script lang="ts">
  // QR asli di pratinjau struk. Ukurannya meniru hasil cetak: modul 6 dot (80 mm, lebar cetak 576 dot)
  // atau 5 dot (58 mm, 384 dot), sama dengan `escpos::qr_code`. Koreksi error M, isi dikodekan UTF-8.
  import qrcode from "qrcode-generator";
  import type { PaperSize } from "$lib/types";

  let { value, paper }: { value: string; paper: PaperSize } = $props();

  // Bawaan pustaka hanya mengambil 8 bit per karakter; printer menerima isi QR sebagai UTF-8.
  const utf8 = new TextEncoder();
  qrcode.stringToBytes = (s: string) => Array.from(utf8.encode(s));

  const qr = $derived.by(() => {
    try {
      const q = qrcode(0, "M");
      q.addData(value, "Byte");
      q.make();
      return q;
    } catch {
      return null; // terlalu panjang untuk QR: tampilkan teksnya saja
    }
  });

  /** Satu path untuk semua modul gelap (lebih ringan daripada ratusan <rect>). */
  const path = $derived.by(() => {
    if (!qr) return "";
    const n = qr.getModuleCount();
    let d = "";
    for (let r = 0; r < n; r++) for (let c = 0; c < n; c++) if (qr.isDark(r, c)) d += `M${c} ${r}h1v1h-1z`;
    return d;
  });

  const size = $derived(qr ? qr.getModuleCount() : 0);
  const width = $derived(Math.min(100, ((size * (paper === 80 ? 6 : 5)) / (paper === 80 ? 576 : 384)) * 100));
</script>

{#if qr}
  <svg class="qr" viewBox="0 0 {size} {size}" style="width:{width}%" shape-rendering="crispEdges" role="img" aria-label="QR: {value}">
    <path d={path} fill="currentColor" />
  </svg>
{:else}[QR: {value}]{/if}

<style>
  .qr { display: block; margin: 4px auto; aspect-ratio: 1; }
</style>
