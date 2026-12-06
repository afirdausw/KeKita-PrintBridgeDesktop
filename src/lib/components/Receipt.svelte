<script lang="ts">
  import type { PaperSize } from "$lib/types";
  /** `cols`: lebar baris dalam karakter. Bawaan 48 (80 mm) / 32 (58 mm); template struk memakai 45 / 31. */
  let { text, paper, cols }: { text: string; paper: PaperSize; cols?: number } = $props();
  const columns = $derived(cols ?? (paper === 80 ? 48 : 32));
</script>

<!--
  Lebar kertas mengikuti ukuran asli (80 mm lebih lebar), tapi tidak melebihi layar.
  Ukuran huruf dihitung supaya satu baris struk selalu muat utuh, jadi tidak ada baris yang terlipat di layar HP.
-->
<div class="fit">
  <div class="paper" style="--w:{paper === 80 ? 340 : 240}px;--cols:{columns}">{text}</div>
</div>

<style>
  .fit { container-type: inline-size; }
  .paper {
    width: var(--w); max-width: 100%; margin: 0 auto; min-height: 240px; padding: 18px 16px 22px;
    background: #fbfaf3; color: #222; border-radius: 4px 4px 0 0;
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
