<script lang="ts">
  import type { PaperSize } from "$lib/types";
  import QrCode from "./QrCode.svelte";
  /** `cols`: lebar baris dalam karakter. Bawaan 48 (80 mm) / 32 (58 mm); template struk memakai 45 / 31. */
  let { text, paper, cols }: { text: string; paper: PaperSize; cols?: number } = $props();
  const columns = $derived(cols ?? (paper === 80 ? 48 : 32));

  /** Baris penanda "[QR: isi]" (dari backend `escpos::printable_text` atau `withExtras`) jadi gambar QR. */
  const QR_LINE = /^\[QR: (.*)\]$/gm;
  const parts = $derived.by(() => {
    const out: { text?: string; qr?: string }[] = [];
    let last = 0;
    for (const m of text.matchAll(QR_LINE)) {
      // Baris baru tepat sebelum/sesudah penanda tidak dipakai: QR sudah jadi blok sendiri.
      out.push({ text: text.slice(last, m.index).replace(/\n$/, "") }, { qr: m[1] });
      last = m.index + m[0].length;
      if (text[last] === "\n") last++;
    }
    out.push({ text: text.slice(last) });
    return out.filter((p) => p.qr !== undefined || p.text);
  });
</script>

<!--
  Lebar kertas mengikuti ukuran asli (80 mm lebih lebar), tapi tidak melebihi layar.
  Ukuran huruf dihitung supaya satu baris struk selalu muat utuh, jadi tidak ada baris yang terlipat di layar HP.
-->
<div class="fit">
  <div class="paper" style="--w:{paper === 80 ? 340 : 240}px;--cols:{columns}">{#each parts as part}{#if part.qr !== undefined}<QrCode value={part.qr} {paper} />{:else}{part.text}{/if}{/each}</div>
</div>

<style>
  .fit { container-type: inline-size; }
  .paper {
    width: var(--w); max-width: 100%; margin: 0 auto; min-height: 240px; padding: 18px 16px 22px;
    background: var(--paper); color: #222; border-radius: 4px 4px 0 0;
    font-family: var(--mono); line-height: 1.45;
    /* Lebar huruf mono ≈ 0,6 em (Android), 0,55 em (Consolas); 0,62 memberi sedikit ruang aman.
       Fallback 11,5px untuk WebView tanpa container query. */
    font-size: 11.5px;
    font-size: min(11.5px, calc((min(100cqw, var(--w)) - 32px) / var(--cols) / 0.62));
    white-space: pre-wrap; overflow-wrap: anywhere; user-select: text;
    filter: drop-shadow(0 10px 18px rgba(0, 0, 0, 0.45));
    transition: width var(--dur-slow) var(--ease-spring);
    /* tepi bawah bergerigi seperti kertas sobek */
    mask:
      linear-gradient(#000 0 0) top / 100% calc(100% - 8px) no-repeat,
      conic-gradient(from -45deg at bottom, #0000, #000 1deg 89deg, #0000 90deg) bottom / 12px 8px repeat-x;
  }
</style>
