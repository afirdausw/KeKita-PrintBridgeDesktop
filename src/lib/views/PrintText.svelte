<script lang="ts">
  import { slide } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { app, withExtras } from "$lib/app.svelte";
  import Icon from "$lib/components/Icon.svelte";
  import Receipt from "$lib/components/Receipt.svelte";

  let text = $state(`TOKO SEJAHTERA
Jl. Merdeka No. 10
--------------------------------
Kopi Susu          2   30.000
Roti Bakar         1   18.000
--------------------------------
TOTAL                  48.000
Terima kasih!`);
  let qr = $state("");
  let barcode = $state("");
  let showExtras = $state(false);

  // Aturan sama dengan backend (escpos::barcode128): ASCII yang bisa dicetak, maks. 40 karakter.
  const barcodeError = $derived(
    !barcode.trim()
      ? ""
      : !/^[\x20-\x7E]+$/.test(barcode.trim())
        ? "Hanya huruf, angka, dan simbol ASCII"
        : barcode.trim().length > 40
          ? "Maksimal 40 karakter"
          : "",
  );
  const qrError = $derived(qr.trim().length > 1000 ? "Maksimal 1000 karakter" : "");
  const extras = $derived(showExtras ? { qr, barcode } : {});
  const preview = $derived(withExtras(text, extras));
  const canPrint = $derived(!!text.trim() && !app.printing && !barcodeError && !qrError);
</script>

<h1 class="rise">Cetak Teks</h1>
<p class="sub rise">Kirim teks langsung ke printer aktif.</p>

<div class="wrap">
  <div class="card rise" style="--i:1">
    <div class="field">
      <label for="txt">Teks struk</label>
      <textarea id="txt" class="inp" bind:value={text} spellcheck="false"></textarea>
    </div>

    <button class="toggle" aria-expanded={showExtras} onclick={() => (showExtras = !showExtras)}>
      <span class="chev" class:open={showExtras}>›</span> QR code &amp; barcode
      {#if !showExtras && (qr.trim() || barcode.trim())}<span class="badge b-ok">terisi</span>{/if}
    </button>
    {#if showExtras}
      <div class="extras" transition:slide={{ duration: 260, easing: cubicOut }}>
        <div class="field">
          <label for="qr">QR code <small>(opsional, mis. link struk digital / QRIS)</small></label>
          <input id="qr" class="inp mono" bind:value={qr} placeholder="https://toko.id/struk/INV-001" />
          {#if qrError}<small class="err">{qrError}</small>{/if}
        </div>
        <div class="field">
          <label for="bc">Barcode CODE128 <small>(opsional)</small></label>
          <input id="bc" class="inp mono" bind:value={barcode} placeholder="INV-001" />
          {#if barcodeError}<small class="err">{barcodeError}</small>{/if}
        </div>
      </div>
    {/if}

    <div class="row">
      <button class="btn pri" disabled={!canPrint} onclick={() => app.print(text, extras)}>
        <Icon name="printer" />{app.printing ? "Mencetak…" : "Cetak"}
      </button>
      <span class="hint" style="margin:0">ke <b>{app.activePrinter.split(" ")[0]}</b> · {app.paper} mm</span>
    </div>
  </div>
  <div class="card rise" style="--i:2">
    <h3>Pratinjau</h3>
    <Receipt text={preview} paper={app.paper} />
  </div>
</div>

<style>
  .wrap { display: grid; gap: 14px; grid-template-columns: minmax(0, 1fr) 380px; }
  @media (max-width: 980px) {
    .wrap { grid-template-columns: minmax(0, 1fr); }
  }
  textarea { min-height: 220px; resize: vertical; font: 13px/1.5 var(--mono); }
  .mono { font-family: var(--mono); font-size: 13px; }
  .field label small { color: var(--faint); font-weight: 400; }
  .err { color: var(--err); font-size: 12px; }

  .toggle {
    display: flex; align-items: center; gap: 8px; margin: -4px 0 12px; padding: 4px 0;
    border: 0; background: none; color: var(--muted); font-weight: 600; font-size: 13px;
    transition: color var(--dur-fast);
  }
  .toggle:hover { color: var(--text); }
  .chev { display: inline-block; font-size: 16px; line-height: 1; transition: transform var(--dur) var(--ease-spring); }
  .chev.open { transform: rotate(90deg); }
</style>
