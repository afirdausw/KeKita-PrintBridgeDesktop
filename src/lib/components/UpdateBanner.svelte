<script lang="ts">
  import { slide } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { app } from "$lib/app.svelte";
  import Icon from "./Icon.svelte";

  const show = $derived(!!app.update);
  const busy = $derived(app.updatePhase === "downloading" || app.updatePhase === "installing");
  const percent = $derived(app.updateProgress === null ? null : Math.round(app.updateProgress * 100));
</script>

{#if show && app.update}
  <div class="banner" role="status" transition:slide={{ duration: 280, easing: cubicOut }}>
    <span class="ic"><Icon name="download" size={18} /></span>
    <div class="body">
      <b>Versi {app.update.version} tersedia</b>
      {#if busy}
        <p>{app.updatePhase === "installing" ? "Memasang… PrintBridge akan terbuka lagi otomatis." : `Mengunduh${percent === null ? "…" : ` ${percent}%`}`}</p>
        <div class="bar"><span style="width:{percent ?? 100}%" class:indeterminate={percent === null}></span></div>
      {:else}
        <p>Sekarang {app.update.currentVersion}{app.update.date ? ` · dirilis ${app.update.date}` : ""}</p>
        {#if app.update.notes}<p class="notes">{app.update.notes}</p>{/if}
      {/if}
    </div>
    {#if !busy}
      <button class="btn sm pri" onclick={() => app.installUpdate()}>Perbarui</button>
    {/if}
  </div>
{/if}

<style>
  .banner {
    display: flex; align-items: flex-start; gap: 12px; margin-bottom: 14px; padding: 14px 16px;
    border-radius: var(--r); border: 1px solid rgba(91, 140, 255, 0.35); background: var(--accent-soft);
  }
  .ic {
    width: 32px; height: 32px; border-radius: 9px; flex: none; display: grid; place-items: center;
    background: var(--accent); color: #fff;
  }
  .body { flex: 1; min-width: 0; }
  .body b { color: var(--text); }
  .body p { color: var(--muted); font-size: 12.5px; margin-top: 2px; }
  .notes { white-space: pre-line; color: var(--text) !important; }
  .btn { align-self: center; }

  .bar { height: 6px; margin-top: 8px; border-radius: 99px; background: rgba(255, 255, 255, 0.08); overflow: hidden; }
  .bar span {
    display: block; height: 100%; border-radius: 99px; background: var(--accent);
    transition: width var(--dur) var(--ease-out);
  }
  .bar span.indeterminate { width: 35% !important; animation: slide 1.1s var(--ease-out) infinite; }
  @keyframes slide { from { transform: translateX(-100%); } to { transform: translateX(300%); } }
</style>
