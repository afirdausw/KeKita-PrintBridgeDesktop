<script lang="ts">
  import type { PaperSize } from "$lib/types";
  let { text, paper }: { text: string; paper: PaperSize } = $props();
</script>

<!-- Lebar disetel supaya muat tepat 48 kolom (80 mm) / 32 kolom (58 mm), seperti kertas asli. -->
<div class="paper" style="width:{paper === 80 ? 340 : 240}px">{text}</div>

<style>
  .paper {
    margin: 0 auto; min-height: 240px; padding: 18px 16px 22px;
    background: #fbfaf3; color: #222; border-radius: 4px 4px 0 0;
    max-width: 100%;
    font: 11.5px/1.45 var(--mono); white-space: pre-wrap; overflow-wrap: anywhere; user-select: text;
    filter: drop-shadow(0 10px 18px rgba(0, 0, 0, 0.45));
    transition: width var(--dur-slow) var(--ease-spring);
    /* tepi bawah bergerigi seperti kertas sobek */
    mask:
      linear-gradient(#000 0 0) top / 100% calc(100% - 8px) no-repeat,
      conic-gradient(from -45deg at bottom, #0000, #000 1deg 89deg, #0000 90deg) bottom / 12px 8px repeat-x;
  }
</style>
