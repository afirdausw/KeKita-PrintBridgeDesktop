<script lang="ts">
  import { fade, fly } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { app } from "$lib/app.svelte";
  import type { ViewId } from "$lib/types";
  import Icon from "./Icon.svelte";
  import { NAV, type NavItem } from "./Sidebar.svelte";

  /** Tab utama di bawah layar; sisanya di menu "Lainnya". */
  const MAIN: { id: ViewId; label: string }[] = [
    { id: "dashboard", label: "Beranda" },
    { id: "printer", label: "Printer" },
    { id: "receipt", label: "Struk" },
    { id: "logs", label: "Log" },
  ];
  const tabs = MAIN.map((t) => ({ ...NAV.find((n) => n.id === t.id)!, label: t.label }));
  const more: NavItem[] = NAV.filter((n) => !MAIN.some((t) => t.id === n.id));

  const inMore = $derived(more.some((n) => n.id === app.view));

  function open(id: ViewId) {
    app.moreOpen = false;
    app.go(id);
  }
</script>

{#if app.moreOpen}
  <button class="scrim" aria-label="Tutup menu" onclick={() => (app.moreOpen = false)} transition:fade={{ duration: 180 }}></button>
  <div class="sheet" role="menu" transition:fly={{ y: 40, duration: 260, easing: cubicOut }}>
    {#each more as n (n.id)}
      <button role="menuitem" class="item" class:on={app.view === n.id} onclick={() => open(n.id)}>
        <Icon name={n.icon} /><span>{n.label}</span>
      </button>
    {/each}
  </div>
{/if}

<nav class="tabs">
  {#each tabs as t (t.id)}
    <button class="tab" class:on={app.view === t.id && !app.moreOpen} onclick={() => open(t.id)} aria-current={app.view === t.id ? "page" : undefined}>
      <Icon name={t.icon} size={20} /><span>{t.label}</span>
    </button>
  {/each}
  <button class="tab" class:on={inMore || app.moreOpen} onclick={() => (app.moreOpen = !app.moreOpen)} aria-expanded={app.moreOpen}>
    <Icon name="menu" size={20} /><span>Lainnya</span>
  </button>
</nav>

<style>
  .tabs {
    flex: none; display: grid; grid-template-columns: repeat(5, 1fr);
    background: var(--side); border-top: 1px solid var(--line); position: relative; z-index: 3;
  }
  .tab {
    display: flex; flex-direction: column; align-items: center; gap: 3px; padding: 9px 2px 10px;
    border: 0; background: none; color: var(--muted); font-size: 11px; font-weight: 600;
    transition: color var(--dur) var(--ease-out);
  }
  .tab :global(svg) { transition: transform var(--dur) var(--ease-spring); }
  .tab.on { color: var(--accent); }
  .tab.on :global(svg) { transform: translateY(-1px) scale(1.08); }

  .scrim { position: fixed; inset: 0; z-index: 2; border: 0; background: rgba(0, 0, 0, 0.45); }
  .sheet {
    position: fixed; left: 10px; right: 10px; bottom: 70px; z-index: 3;
    display: flex; flex-direction: column; gap: 4px; padding: 8px;
    background: var(--card); border: 1px solid var(--line); border-radius: 14px;
    box-shadow: 0 16px 40px rgba(0, 0, 0, 0.5);
  }
  .item {
    display: flex; align-items: center; gap: 12px; padding: 12px 14px; border: 0; border-radius: 10px;
    background: none; text-align: left; color: var(--text); font-weight: 600;
  }
  .item.on { background: var(--accent-soft); color: var(--accent); }
</style>
