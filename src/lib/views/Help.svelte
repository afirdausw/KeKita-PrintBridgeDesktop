<script lang="ts">
  import { app, isTauri } from "$lib/app.svelte";
  import CopyButton from "$lib/components/CopyButton.svelte";
  import Icon from "$lib/components/Icon.svelte";

  const AUTHOR = "Afif Firdaus Wipayana";
  const GITHUB = "https://github.com/afirdausw";
  const year = new Date().getFullYear();

  // Header token hanya muncul kalau token API diisi di halaman Server.
  const headers = $derived(
    app.token.trim()
      ? `{
    "Content-Type": "application/json",
    "Authorization": "Bearer ${app.token.trim()}"
  }`
      : `{ "Content-Type": "application/json" }`,
  );
  const snippet = $derived(`fetch("${app.apiUrl}/print", {
  method: "POST",
  headers: ${headers},
  body: JSON.stringify({
    printer: "dapur",            // nama printer atau nama peran
    text: "Halo dari web!",
    qr: "https://toko.id/s/001",  // opsional
    barcode: "INV-001"            // opsional
  })
});`);
</script>

<h1 class="rise">Bantuan</h1>
<p class="sub rise">Cara memakai PrintBridge dari aplikasi web.</p>

<div class="card rise" style="--i:1">
  <div class="head"><h3>Contoh cetak dari browser</h3><CopyButton text={snippet} label="Salin kode" /></div>
  <pre>{snippet}</pre>
</div>

<div class="card mt rise" style="--i:2">
  <h3>Format respons</h3>
  <pre>{`{ "success": true, "message": "Print success", "data": null }`}</pre>
</div>

<div class="card mt rise about" style="--i:3">
  <h3>Tentang</h3>
  <div class="app">
    <div class="mark"><Icon name="printer" size={22} /></div>
    <div class="app-info">
      <b>PrintBridge</b> <span class="badge">v{app.version}</span>
      <p>Jembatan cetak ESC/POS untuk aplikasi web: Bluetooth, USB, dan LAN.</p>
    </div>
    {#if isTauri}
      {#if app.update}
        <button class="btn sm pri" disabled={app.updatePhase !== "idle"} onclick={() => app.installUpdate()}>
          <Icon name="download" size={14} />Perbarui ke {app.update.version}
        </button>
      {:else}
        <button class="btn sm" class:spin={app.updatePhase === "checking"} disabled={app.updatePhase !== "idle"} onclick={() => app.checkUpdate()}>
          <Icon name="refresh" size={14} />{app.updatePhase === "checking" ? "Memeriksa…" : "Cek pembaruan"}
        </button>
      {/if}
    {/if}
  </div>

  <div class="author">
    <span class="avatar" aria-hidden="true">AF</span>
    <div class="who">
      <small>Dibuat oleh</small>
      <b>{AUTHOR}</b>
    </div>
    <div class="row">
      <button class="btn sm" onclick={() => app.openLink(GITHUB)}><Icon name="github" size={14} />@afirdausw</button>
    </div>
  </div>

  <p class="foot">© {year} {AUTHOR} · Dibangun dengan Tauri &amp; Svelte</p>
</div>

<style>
  .head { display: flex; justify-content: space-between; align-items: center; margin-bottom: 4px; }
  .head h3 { margin: 0; }
  .head + pre { margin-top: 8px; }

  .about .app { display: flex; align-items: center; gap: 14px; }
  .about .mark {
    width: 44px; height: 44px; border-radius: 13px; flex: none; display: grid; place-items: center; color: #fff;
    background: linear-gradient(135deg, var(--accent), var(--accent2));
  }
  .about .app b { font-size: 15px; }
  .about .app p { color: var(--muted); font-size: 12.5px; margin-top: 2px; }
  .about .app-info { flex: 1; min-width: 0; }
  .spin :global(svg) { animation: spin 0.8s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }

  .author {
    display: flex; align-items: center; gap: 12px; margin-top: 16px; padding: 12px;
    border-radius: 10px; background: var(--card2); border: 1px solid var(--line);
  }
  .avatar {
    width: 38px; height: 38px; border-radius: 50%; flex: none; display: grid; place-items: center;
    background: var(--accent-soft); color: var(--accent); font-weight: 700; font-size: 13px; letter-spacing: 0.02em;
  }
  .who { flex: 1; min-width: 0; display: flex; flex-direction: column; }
  .who small { color: var(--faint); font-size: 11px; }
  .who b { font-size: 14px; }
  .foot { color: var(--faint); font-size: 11.5px; margin-top: 14px; text-align: center; }
</style>
