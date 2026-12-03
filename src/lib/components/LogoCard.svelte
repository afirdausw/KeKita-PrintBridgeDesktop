<script lang="ts">
  import { fade } from "svelte/transition";
  import { pop } from "$lib/motion";
  import { app } from "$lib/app.svelte";
  import Icon from "./Icon.svelte";
  import Switch from "./Switch.svelte";

  let { index = 0 }: { index?: number } = $props();

  let input: HTMLInputElement;
  let dragOver = $state(false);

  const pick = () => !app.logoBusy && input.click();

  function onFile(file: File | undefined) {
    dragOver = false;
    if (file) app.uploadLogo(file);
  }
</script>

<div class="card rise" style="--i:{index}">
  <div class="head">
    <h3>Logo struk</h3>
    <Switch label="Cetak logo" bind:checked={app.options.enableLogo} />
  </div>

  <div
    class="drop"
    class:over={dragOver}
    class:busy={app.logoBusy}
    class:off={!app.options.enableLogo}
    role="button"
    tabindex="0"
    aria-label="Pilih gambar logo"
    onclick={pick}
    onkeydown={(e) => (e.key === "Enter" || e.key === " ") && pick()}
    ondragover={(e) => {
      e.preventDefault();
      dragOver = true;
    }}
    ondragleave={() => (dragOver = false)}
    ondrop={(e) => {
      e.preventDefault();
      onFile(e.dataTransfer?.files[0]);
    }}
  >
    {#key app.logo}
      {#if app.logo}
        <img src={app.logo} alt="Logo struk hitam-putih" in:pop />
      {:else}
        <div class="empty" in:fade={{ duration: 200 }}>
          <Icon name="image" size={22} />
          <b>Klik atau seret gambar ke sini</b>
          <small>PNG, JPG, atau BMP</small>
        </div>
      {/if}
    {/key}
    {#if app.logoBusy}<div class="veil" transition:fade={{ duration: 150 }}><span class="spinner"></span>Mengonversi…</div>{/if}
  </div>

  <div class="row mt">
    <button class="btn sm" disabled={app.logoBusy} onclick={pick}><Icon name="upload" size={14} />{app.logo ? "Ganti logo" : "Pilih gambar"}</button>
    {#if app.logo}
      <button class="btn sm danger" disabled={app.logoBusy} onclick={() => app.deleteLogo()} transition:fade={{ duration: 150 }}>
        <Icon name="trash" size={14} />Hapus
      </button>
    {/if}
  </div>
  <p class="hint">
    Otomatis diubah ke hitam-putih, lebar maks. {app.paper === 80 ? 200 : 150} px, rata tengah.
    Gambar berlatar putih memberi hasil terbaik.
  </p>

  <input
    bind:this={input}
    type="file"
    accept="image/png,image/jpeg,image/bmp"
    hidden
    onchange={(e) => {
      onFile(e.currentTarget.files?.[0]);
      e.currentTarget.value = "";
    }}
  />
</div>

<style>
  .head { display: flex; justify-content: space-between; align-items: center; margin-bottom: 12px; }
  .head h3 { margin: 0; }

  /* Area pratinjau berwarna kertas thermal, supaya terlihat seperti hasil cetak. */
  .drop {
    position: relative; display: grid; place-items: center; min-height: 120px; padding: 16px;
    border-radius: 10px; cursor: pointer; overflow: hidden;
    background: #fbfaf3; color: #555;
    outline: 2px dashed transparent; outline-offset: -6px;
    transition: outline-color var(--dur) var(--ease-out), transform var(--dur) var(--ease-spring),
      opacity var(--dur) var(--ease-out), filter var(--dur) var(--ease-out);
  }
  .drop:hover { outline-color: rgba(0, 0, 0, 0.15); }
  .drop.over { outline-color: var(--accent); transform: scale(1.02); }
  .drop.off { opacity: 0.55; filter: grayscale(1); }
  .drop img { grid-area: 1 / 1; max-width: 100%; image-rendering: pixelated; }
  .empty { grid-area: 1 / 1; display: flex; flex-direction: column; align-items: center; gap: 4px; text-align: center; }
  .empty b { font-size: 13px; }
  .empty small { color: #888; }

  .veil {
    position: absolute; inset: 0; display: flex; align-items: center; justify-content: center; gap: 10px;
    background: rgba(251, 250, 243, 0.85); color: #333; font-weight: 600;
  }
  .spinner {
    width: 16px; height: 16px; border-radius: 50%;
    border: 2px solid rgba(0, 0, 0, 0.15); border-top-color: var(--accent);
    animation: spin 0.7s linear infinite;
  }
  @keyframes spin { to { transform: rotate(360deg); } }
</style>
