<script lang="ts">
  import { fly } from "svelte/transition";
  import { flip } from "svelte/animate";
  import { cubicOut } from "svelte/easing";
  import { app } from "$lib/app.svelte";
  import type { PaperSize, PrinterType } from "$lib/types";
  import Icon from "$lib/components/Icon.svelte";
  import Switch from "$lib/components/Switch.svelte";
  import Segmented from "$lib/components/Segmented.svelte";
  import LogoCard from "$lib/components/LogoCard.svelte";
  import RolesCard from "$lib/components/RolesCard.svelte";

  const TYPE_LABEL: Record<PrinterType, string> = { virtual: "Virtual", bluetooth: "Bluetooth", serial: "Serial", usb: "USB", lan: "LAN" };
  const PAPER: { value: PaperSize; label: string }[] = [
    { value: 58, label: "58 mm" },
    { value: 80, label: "80 mm" },
  ];

  let lan = $state("");
  function addLan(e: SubmitEvent) {
    e.preventDefault();
    if (app.addLanPrinter(lan)) lan = "";
  }
</script>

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
      {#each app.printers as p, i (p.name)}
        {@const manual = app.isManualLan(p.name)}
        <div
          class="prow"
          style="--i:{i}"
          animate:flip={{ duration: 320, easing: cubicOut }}
          in:fly={{ y: 14, duration: 360, easing: cubicOut }}
          out:fly={{ x: -24, duration: 220, easing: cubicOut }}
        >
          <button class="printer" class:sel={p.name === app.activePrinter} onclick={() => app.selectPrinter(p.name)}>
            <span class="ic"><Icon name={p.type} /></span>
            <span class="info"><span class="nm">{p.name}</span><span class="ds">{p.detail}</span></span>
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
      {/each}
    </div>
    <form class="row mt" onsubmit={addLan}>
      <input class="inp" bind:value={lan} placeholder="Tambah printer LAN, mis. 192.168.1.200:9100" />
      <button class="btn" type="submit"><Icon name="plus" />Tambah</button>
    </form>
  </div>
  <RolesCard index={2} />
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
  .info { flex: 1; min-width: 0; display: flex; flex-direction: column; }
  .nm { font-weight: 600; overflow-wrap: anywhere; }
  .ds { font-size: 12px; color: var(--muted); }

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

  .tg {
    display: flex; align-items: center; justify-content: space-between; gap: 16px;
    padding: 12px 0; border-bottom: 1px solid var(--line);
  }
  .tg:first-of-type { padding-top: 0; }
  .tg:last-child { border: 0; padding-bottom: 0; }
  .tg b { display: block; font-weight: 600; }
  .tg small { color: var(--muted); }
</style>
