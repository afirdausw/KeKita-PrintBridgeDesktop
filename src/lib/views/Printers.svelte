<script lang="ts">
  import { fly, slide } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { app, splitPrinterName } from "$lib/app.svelte";
  import type { PaperSize, PrinterInfo, PrinterType } from "$lib/types";
  import Icon from "$lib/components/Icon.svelte";
  import Switch from "$lib/components/Switch.svelte";
  import Segmented from "$lib/components/Segmented.svelte";
  import LogoCard from "$lib/components/LogoCard.svelte";
  import RolesCard from "$lib/components/RolesCard.svelte";
  import NetPrinterCard from "$lib/components/NetPrinterCard.svelte";

  const TYPE_LABEL: Record<PrinterType, string> = { virtual: "Virtual", bluetooth: "Bluetooth", serial: "Serial", usb: "USB", lan: "LAN" };
  const PAPER: { value: PaperSize; label: string }[] = [
    { value: 58, label: "58 mm" },
    { value: 80, label: "80 mm" },
  ];
  /** Jarak kertas sebelum auto cut (baris). Model printer beda jarak kepala cetak ke pisau. */
  const CUT_FEED = [0, 2, 4, 6, 8].map((n) => ({ value: n, label: String(n) }));

  let lan = $state("");
  function addLan(e: SubmitEvent) {
    e.preventDefault();
    if (app.addLanPrinter(lan)) lan = "";
  }

  // Perangkat yang jelas bukan printer (headset, ponsel, ...) dikumpulkan di grup yang bisa dibuka.
  const main = $derived(app.printers.filter((p) => !p.other));
  const others = $derived(app.printers.filter((p) => p.other));
  let showOthers = $state(false);
  const othersOpen = $derived(showOthers || others.some((p) => p.name === app.activePrinter));
</script>

{#snippet row(p: PrinterInfo, i: number)}
  {@const manual = app.isManualLan(p.name)}
  {@const n = splitPrinterName(p.name)}
  <div
    class="prow"
    style="--i:{i}"
    in:fly={{ y: 14, duration: 360, easing: cubicOut }}
    out:fly={{ x: -24, duration: 220, easing: cubicOut }}
  >
    <button class="printer" class:sel={p.name === app.activePrinter} onclick={() => app.selectPrinter(p.name)}>
      <span class="ic"><Icon name={p.type} /></span>
      <span class="info">
        <span class="nm">{n.title}</span>
        <span class="ds">
          {#if n.sub && p.type !== "virtual"}<span class="addr">{n.sub}</span><span class="dot">·</span>{/if}{p.detail}
        </span>
      </span>
      <span class="badge b-{p.type}">{TYPE_LABEL[p.type]}</span>
      {#if manual}<span class="rm-slot"></span>{/if}
      <span class="radio"></span>
    </button>
    {#if manual}
      <button class="rm" title="Hapus printer LAN" aria-label="Hapus {p.name}" onclick={() => app.removeLanPrinter(p.name)}>
        <Icon name="trash" size={15} />
      </button>
    {/if}
  </div>
{/snippet}

<div class="toolbar rise">
  <div><h1>Printer</h1><p class="sub">Pilih printer aktif dan atur pengaturan cetak.</p></div>
  <button class="btn" class:spin={app.scanning} disabled={app.scanning} onclick={() => app.rescan()}>
    <Icon name="refresh" />{app.scanning ? "Mencari…" : "Cari ulang"}
  </button>
</div>

<div class="layout">
  <div class="main-col">
  <div class="card rise" style="--i:1">
    <h3>Printer terdeteksi</h3>
    <div class="plist" class:scanning={app.scanning}>
      {#each main as p, i (p.name)}{@render row(p, i)}{/each}
    </div>
    {#if others.length}
      <button class="more" aria-expanded={othersOpen} onclick={() => (showOthers = !showOthers)}>
        <span class="chev" class:open={othersOpen}>›</span>
        Perangkat Bluetooth lain <span class="count">{others.length}</span>
        <small>headset, ponsel, dll.</small>
      </button>
      {#if othersOpen}
        <div class="plist" transition:slide={{ duration: 260, easing: cubicOut }}>
          {#each others as p, i (p.name)}{@render row(p, i)}{/each}
        </div>
      {/if}
    {/if}
    <form class="row mt" onsubmit={addLan}>
      <input class="inp" bind:value={lan} placeholder="Tambah printer LAN, mis. 192.168.1.200:9100" />
      <button class="btn" type="submit"><Icon name="plus" />Tambah</button>
    </form>
  </div>
  <RolesCard index={2} />
  <NetPrinterCard index={3} />
  </div>

  <div class="aside">
    <div class="card rise" style="--i:2">
      <h3>Ukuran kertas</h3>
      <Segmented options={PAPER} bind:value={app.paper} />
      <p class="hint">Lebar baris: <b>{app.columns}</b> kolom.</p>
    </div>
    <div class="mt"><LogoCard index={3} /></div>
    <div class="card mt rise" style="--i:4">
      <h3>Opsi cetak</h3>
      <div class="tg"><div><b>Auto cut</b><small>Potong kertas otomatis</small></div><Switch label="Auto cut" bind:checked={app.options.autoCut} /></div>
      {#if app.options.autoCut}
        <div class="tg feed" transition:slide={{ duration: 260, easing: cubicOut }}>
          <div><b>Jarak sebelum potong</b><small>Baris kosong, ≈ 4 mm per baris. Coba Test Print setelah mengubah.</small></div>
          <Segmented options={CUT_FEED} bind:value={app.options.cutFeedLines} />
        </div>
      {/if}
      <div class="tg"><div><b>Buka laci kasir</b><small>Pulsa laci setelah cetak</small></div><Switch label="Buka laci kasir" bind:checked={app.options.enableCashDrawer} /></div>
      <div class="tg"><div><b>Sambung ulang otomatis</b><small>Saat printer terputus</small></div><Switch label="Sambung ulang otomatis" bind:checked={app.options.autoReconnect} /></div>
    </div>
  </div>
</div>

<style>
  .layout { display: grid; gap: 14px; grid-template-columns: minmax(0, 1.2fr) minmax(290px, 1fr); }
  /* Panel pengaturan tetap terlihat saat daftar printer di-scroll. */
  .aside { position: sticky; top: 0; align-self: start; }
  /* Jendela sempit: satu kolom, supaya nama printer tidak terjepit jadi satu huruf per baris. */
  @media (max-width: 980px) {
    .layout { grid-template-columns: minmax(0, 1fr); }
    .aside { position: static; }
  }
  .plist { display: flex; flex-direction: column; gap: 8px; }

  .printer {
    display: flex; align-items: center; gap: 14px; width: 100%; text-align: left;
    padding: 13px 14px; border: 1px solid var(--line); border-radius: 10px; background: var(--card2);
    transition: border-color var(--dur) var(--ease-out), background-color var(--dur) var(--ease-out),
      transform var(--dur-fast) var(--ease-out);
  }
  .printer:hover { border-color: var(--faint); }
  .printer:active { transform: scale(0.99); }
  .printer.sel { border-color: var(--accent); background: var(--accent-soft); }
  .ic {
    width: 38px; height: 38px; border-radius: 10px; flex: none; display: grid; place-items: center;
    background: var(--bg); color: var(--muted); transition: color var(--dur) var(--ease-out);
  }
  .sel .ic { color: var(--accent); }
  .info { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 1px; }
  .nm { font-weight: 600; overflow-wrap: anywhere; }
  .ds { font-size: 12px; color: var(--muted); }
  .addr { font: 11.5px var(--mono); color: var(--text); opacity: 0.75; }
  .dot { margin: 0 6px; color: var(--faint); }

  /* Grup "Perangkat Bluetooth lain" */
  .more {
    display: flex; align-items: center; gap: 8px; width: 100%; margin: 12px 0 8px; padding: 6px 2px;
    border: 0; background: none; color: var(--muted); font-size: 13px; font-weight: 600; text-align: left;
  }
  .more small { margin-left: auto; color: var(--faint); font-weight: 400; font-size: 12px; }
  .more .count { background: var(--card2); border-radius: 99px; padding: 0 8px; font-size: 11px; }
  .chev { display: inline-block; font-size: 16px; line-height: 1; transition: transform var(--dur) var(--ease-spring); }
  .chev.open { transform: rotate(90deg); }

  /* Layar HP: baris ringkas, nama satu baris, jenis cukup dari ikon + keterangan (tanpa badge). */
  @media (max-width: 760px) {
    .printer { gap: 12px; padding: 11px 12px; }
    .ic { width: 34px; height: 34px; border-radius: 9px; }
    .nm { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
    .badge { display: none; }
    .rm { right: 40px; opacity: 1; }
  }

  .radio {
    width: 18px; height: 18px; border-radius: 50%; flex: none; display: grid; place-items: center;
    border: 2px solid var(--faint); transition: border-color var(--dur) var(--ease-out);
  }
  .radio::after {
    content: ""; width: 8px; height: 8px; border-radius: 50%; background: var(--accent);
    transform: scale(0); transition: transform var(--dur) var(--ease-spring);
  }
  .sel .radio { border-color: var(--accent); }
  .sel .radio::after { transform: scale(1); }

  /* Tombol hapus printer LAN: muncul saat baris disorot, duduk di antara badge dan radio. */
  .prow { position: relative; }
  .rm-slot { width: 30px; flex: none; }
  .rm {
    position: absolute; top: 50%; right: 44px; width: 30px; height: 30px; margin-top: -15px;
    display: grid; place-items: center; border: 0; border-radius: 8px;
    background: none; color: var(--muted); opacity: 0;
    transition: opacity var(--dur-fast), color var(--dur-fast), background-color var(--dur-fast),
      transform var(--dur) var(--ease-spring);
  }
  .prow:hover .rm, .rm:focus-visible { opacity: 1; }
  .rm:hover { color: var(--err); background: var(--err-soft); transform: scale(1.08); }

  /* Saat mencari ulang: kilau berjalan di atas daftar */
  .scanning .printer { position: relative; overflow: hidden; }
  .scanning .printer::after {
    content: ""; position: absolute; inset: 0;
    background: linear-gradient(100deg, transparent 30%, rgba(255, 255, 255, 0.06) 50%, transparent 70%);
    animation: shimmer 1s var(--ease-out) infinite; animation-delay: calc(var(--i) * 80ms);
  }
  @keyframes shimmer { from { transform: translateX(-100%); } to { transform: translateX(100%); } }
  .spin :global(svg) { animation: spin 0.8s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }

  .tg:first-of-type { padding-top: 0; }
  /* Pilihan jarak turun ke baris sendiri kalau kartu sempit. */
  .feed { flex-wrap: wrap; }
</style>
