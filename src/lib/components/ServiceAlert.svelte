<script lang="ts">
  import { slide } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { app } from "$lib/app.svelte";

  /** Tampilkan tombol ke halaman Server (dimatikan saat sudah di halaman Server). */
  let { showSettings = true }: { showSettings?: boolean } = $props();
</script>

{#if !app.running && app.serviceError}
  <div class="alert" role="alert" transition:slide={{ duration: 280, easing: cubicOut }}>
    <span class="mark">!</span>
    <div class="body">
      <b>Layanan tidak bisa berjalan</b>
      <p>{app.serviceError}</p>
      <div class="row">
        <button class="btn sm pri" onclick={() => app.toggleService()}>Coba lagi</button>
        {#if showSettings}<button class="btn sm" onclick={() => app.go("server")}>Ganti port</button>{/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .alert {
    display: flex; gap: 12px; margin-bottom: 14px; padding: 14px 16px;
    border-radius: var(--r); border: 1px solid rgba(248, 113, 113, 0.35); background: var(--err-soft);
  }
  .mark {
    width: 22px; height: 22px; border-radius: 50%; flex: none; display: grid; place-items: center;
    background: var(--err); color: #fff; font-weight: 700; font-size: 13px;
  }
  .body { min-width: 0; }
  .body b { color: var(--err); }
  .body p { color: var(--text); margin: 2px 0 10px; font-size: 13px; }
</style>
