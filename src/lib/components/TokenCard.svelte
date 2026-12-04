<script lang="ts">
  import { slide } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { app } from "$lib/app.svelte";
  import CopyButton from "./CopyButton.svelte";

  let { index = 0 }: { index?: number } = $props();
  let reveal = $state(false);

  const hasToken = $derived(!!app.token.trim());
  // Tanpa token dan terbuka ke jaringan = siapa pun di Wi-Fi yang sama bisa mencetak.
  const exposed = $derived(!app.server.localhostOnly && !hasToken);
</script>

<div class="card mt rise" style="--i:{index}">
  <div class="head">
    <h3>Token API</h3>
    <span class="badge" class:b-ok={hasToken}>{hasToken ? "Aktif" : "Tidak dipakai"}</span>
  </div>

  {#if exposed}
    <p class="warn" transition:slide={{ duration: 240, easing: cubicOut }}>
      Server terbuka ke jaringan tanpa token: perangkat lain di jaringan yang sama bisa mencetak. Buat token di bawah.
    </p>
  {/if}

  <p class="intro">
    Kalau diisi, aplikasi web wajib mengirim header <code>Authorization: Bearer &lt;token&gt;</code>.
    <code>/status</code> tetap bisa dipanggil tanpa token.
  </p>

  <div class="row">
    <input
      class="inp mono"
      type={reveal ? "text" : "password"}
      bind:value={app.token}
      placeholder="Kosong = tanpa token"
      autocomplete="off"
      spellcheck="false"
      aria-label="Token API"
    />
    {#if hasToken}
      <button class="btn sm ghost" onclick={() => (reveal = !reveal)}>{reveal ? "Sembunyikan" : "Lihat"}</button>
    {/if}
  </div>
  <div class="row mt">
    <button class="btn sm" onclick={() => { app.generateToken(); reveal = true; }}>{hasToken ? "Buat ulang" : "Buat token"}</button>
    {#if hasToken}
      <CopyButton text={app.token.trim()} label="Salin token" />
      <button class="btn sm danger" onclick={() => app.clearToken()}>Hapus</button>
    {/if}
  </div>
  {#if hasToken}
    <p class="hint">Mengganti token membuat aplikasi web yang memakai token lama langsung ditolak.</p>
  {/if}
</div>

<style>
  .head { display: flex; justify-content: space-between; align-items: center; margin-bottom: 10px; }
  .head h3 { margin: 0; }
  .intro { color: var(--muted); font-size: 12.5px; margin-bottom: 12px; }
  code { font: 12px var(--mono); color: var(--text); background: var(--bg); padding: 1px 5px; border-radius: 5px; }
  .mono { font-family: var(--mono); font-size: 13px; }
  .warn {
    margin-bottom: 12px; padding: 10px 12px; border-radius: 9px; font-size: 12.5px;
    background: var(--warn-soft); color: var(--warn); border: 1px solid rgba(251, 191, 36, 0.3);
  }
</style>
