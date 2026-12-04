<script lang="ts">
  import { app } from "$lib/app.svelte";
  import Switch from "$lib/components/Switch.svelte";
  import ServiceAlert from "$lib/components/ServiceAlert.svelte";
  import TokenCard from "$lib/components/TokenCard.svelte";

  const ENDPOINTS = [
    { m: "GET", path: "/status", desc: "Status layanan" },
    { m: "GET", path: "/printers", desc: "Daftar printer" },
    { m: "POST", path: "/print", desc: "Cetak data" },
    { m: "POST", path: "/test", desc: "Test print" },
    { m: "POST", path: "/openDrawer", desc: "Buka laci kasir" },
  ];
</script>

<h1 class="rise">Server</h1>
<p class="sub rise">Pengaturan REST API lokal.</p>

<ServiceAlert showSettings={false} />

<div class="grid g2">
  <div class="card rise" style="--i:1">
    <h3>Layanan</h3>
    <div class="field">
      <label for="port">Port</label>
      <input id="port" class="inp" type="number" min="1" max="65535" bind:value={app.server.port} style="max-width:140px" />
    </div>
    <button class="btn" class:danger={app.running} class:pri={!app.running} onclick={() => app.toggleService()}>
      {app.running ? "Hentikan Layanan" : "Jalankan Layanan"}
    </button>
    <div class="tgs">
      <div class="tg"><div><b>Jalankan saat Windows login</b><small>Autostart</small></div><Switch label="Autostart" bind:checked={app.server.autoStart} /></div>
      <div class="tg"><div><b>Tutup ke System Tray</b><small>Aplikasi tetap berjalan</small></div><Switch label="Tutup ke tray" bind:checked={app.server.closeToTray} /></div>
      <div class="tg"><div><b>Hanya localhost</b><small>Tidak terbuka ke jaringan (127.0.0.1)</small></div><Switch label="Hanya localhost" bind:checked={app.server.localhostOnly} /></div>
    </div>
  </div>

  <div>
  <div class="card rise" style="--i:2">
    <h3>Endpoint</h3>
    {#each ENDPOINTS as e, i}
      <div class="ep rise" style="--i:{i + 3}">
        <span class="m {e.m.toLowerCase()}">{e.m}</span><code>{e.path}</code><span class="d">{e.desc}</span>
      </div>
    {/each}
  </div>
  <TokenCard index={4} />
  </div>
</div>

<style>
  .tgs { margin-top: 16px; }
  .tg {
    display: flex; align-items: center; justify-content: space-between; gap: 16px;
    padding: 12px 0; border-bottom: 1px solid var(--line);
  }
  .tg:last-child { border: 0; padding-bottom: 0; }
  .tg b { display: block; font-weight: 600; }
  .tg small { color: var(--muted); }

  .ep { display: flex; align-items: center; gap: 12px; padding: 9px 0; border-bottom: 1px solid var(--line); }
  .ep:last-child { border: 0; }
  .ep code { font: 13px var(--mono); }
  .d { margin-left: auto; color: var(--muted); font-size: 12px; }
  .m { width: 50px; text-align: center; border-radius: 6px; font-size: 11px; font-weight: 700; padding: 2px 0; }
  .m.get { background: var(--ok-soft); color: var(--ok); }
  .m.post { background: var(--accent-soft); color: var(--accent); }
</style>
