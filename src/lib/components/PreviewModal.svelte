<script lang="ts">
  import { fade } from "svelte/transition";
  import { pop } from "$lib/motion";
  import { app } from "$lib/app.svelte";
  import Icon from "./Icon.svelte";
  import Receipt from "./Receipt.svelte";

  const close = () => (app.preview = null);
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && app.preview !== null && close()} />

{#if app.preview !== null}
  <div class="backdrop" transition:fade={{ duration: 200 }} onclick={close} role="presentation">
    <div
      class="box"
      role="dialog"
      aria-modal="true"
      aria-label="Pratinjau Virtual Printer"
      in:pop
      out:fade={{ duration: 140 }}
      onclick={(e) => e.stopPropagation()}
      onkeydown={() => {}}
      tabindex="-1"
    >
      <header>
        <b><Icon name="virtual" />Virtual Printer — Pratinjau</b>
        <button class="btn sm ghost" onclick={close}>Tutup</button>
      </header>
      <div class="feed"><Receipt text={app.preview} paper={app.paper} /></div>
      <p class="hint">Simulasi berhasil · tidak ada kertas yang dipakai</p>
    </div>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed; inset: 0; z-index: 10;
    display: grid; place-items: center;
    background: rgba(5, 7, 10, 0.6); backdrop-filter: blur(4px);
  }
  .box {
    width: 400px; max-width: 92vw; padding: 20px; outline: 0;
    background: var(--card); border: 1px solid var(--line); border-radius: 14px;
    box-shadow: 0 30px 80px rgba(0, 0, 0, 0.6);
  }
  header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 14px; }
  header b { display: flex; gap: 8px; align-items: center; }
  /* Struk "keluar" dari printer: terbuka dari atas ke bawah */
  .feed { overflow: hidden; animation: feed 700ms 120ms var(--ease-out) both; }
  @keyframes feed {
    from { clip-path: inset(0 0 100% 0); transform: translateY(-14px); }
    to { clip-path: inset(0 0 0 0); transform: none; }
  }
  .hint { text-align: center; }
</style>
