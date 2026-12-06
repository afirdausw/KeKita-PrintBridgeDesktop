<script lang="ts" module>
  import type { ViewId } from "$lib/types";
  import type { IconName } from "./Icon.svelte";

  export interface NavItem { id: ViewId; label: string; icon: IconName; bottom?: boolean }

  export const NAV: NavItem[] = [
    { id: "dashboard", label: "Dashboard", icon: "dashboard" },
    { id: "printer", label: "Printer", icon: "printer" },
    { id: "receipt", label: "Struk & Antrean", icon: "receipt" },
    { id: "print", label: "Cetak Teks", icon: "text" },
    { id: "server", label: "Server", icon: "server" },
    { id: "logs", label: "Log", icon: "logs" },
    { id: "help", label: "Bantuan", icon: "help", bottom: true },
  ];
</script>

<script lang="ts">
  import { app } from "$lib/app.svelte";
  import Icon from "./Icon.svelte";
  import StatusDot from "./StatusDot.svelte";

  const buttons: Record<string, HTMLButtonElement> = {};
  let navHeight = $state(0);
  let pill = $state({ y: 0, h: 0 });
  // Transisi baru diaktifkan setelah posisi awal terpasang, supaya indikator tidak "terbang" saat app dibuka.
  let pillReady = $state(false);

  // Indikator aktif meluncur ke tombol yang dipilih (ikut dihitung ulang saat ukuran berubah).
  $effect(() => {
    navHeight;
    const el = buttons[app.view];
    if (!el) return;
    pill = { y: el.offsetTop, h: el.offsetHeight };
  });
  $effect(() => {
    requestAnimationFrame(() => (pillReady = true));
  });

  const top = NAV.filter((n) => !n.bottom);
  const bottom = NAV.filter((n) => n.bottom);
</script>

{#snippet item(n: NavItem)}
  <button
    class="nav"
    class:on={app.view === n.id}
    bind:this={buttons[n.id]}
    onclick={() => app.go(n.id)}
    aria-current={app.view === n.id ? "page" : undefined}
  >
    <Icon name={n.icon} /><span>{n.label}</span>
  </button>
{/snippet}

<aside class="side">
  <div class="brand">
    <div class="mark"><Icon name="printer" /></div>
    <div><strong>PrintBridge</strong><small>v{app.version}</small></div>
  </div>

  <nav bind:clientHeight={navHeight}>
    <span class="pill" class:ready={pillReady} style="transform:translateY({pill.y}px);height:{pill.h}px"></span>
    {#each top as n (n.id)}{@render item(n)}{/each}
    <div class="spacer"></div>
    {#each bottom as n (n.id)}{@render item(n)}{/each}
  </nav>

  <div class="status" class:off={!app.running}>
    <div class="info">
      <div class="row"><StatusDot on={app.running} />{app.running ? "Berjalan" : "Berhenti"}</div>
      <span>{app.apiUrl.replace("http://", "")}</span>
    </div>
    <button class="power" title="Matikan layanan & tutup aplikasi" aria-label="Matikan layanan dan tutup aplikasi" onclick={() => app.quitApp()}>
      <Icon name="power" size={17} />
    </button>
  </div>
</aside>

<style>
  .side {
    width: 220px; flex: none; display: flex; flex-direction: column; gap: 4px;
    padding: 16px 12px; background: var(--side); border-right: 1px solid var(--line);
  }
  .brand { display: flex; align-items: center; gap: 10px; padding: 4px 8px 16px; }
  .mark {
    width: 34px; height: 34px; border-radius: 10px; display: grid; place-items: center; color: #fff;
    background: linear-gradient(135deg, var(--accent), var(--accent2));
    box-shadow: 0 6px 18px rgba(91, 140, 255, 0.3);
  }
  .brand strong { display: block; font-size: 15px; line-height: 1.2; }
  .brand small { color: var(--faint); font-size: 11px; }

  nav { position: relative; flex: 1; display: flex; flex-direction: column; gap: 4px; }
  .spacer { flex: 1; }
  .pill {
    position: absolute; left: 0; right: 0; top: 0; border-radius: 9px;
    background: var(--accent-soft);
    pointer-events: none;
  }
  .pill.ready { transition: transform var(--dur-slow) var(--ease-spring), height var(--dur) var(--ease-out); }

  .nav {
    position: relative; display: flex; align-items: center; gap: 12px; width: 100%;
    padding: 10px 12px; border: 0; border-radius: 9px; background: none; text-align: left;
    color: var(--muted);
    transition: color var(--dur) var(--ease-out), background-color var(--dur-fast);
  }
  .nav:hover:not(.on) { background: rgba(255, 255, 255, 0.03); color: var(--text); }
  .nav.on { color: var(--accent); font-weight: 600; }
  .nav :global(svg) { transition: transform var(--dur) var(--ease-spring); }
  .nav:hover :global(svg) { transform: translateX(2px); }

  .status {
    margin: 8px 0 0; padding: 12px; border-radius: 10px;
    background: var(--card); border: 1px solid var(--line);
    font-size: 12px; color: var(--muted);
    transition: border-color var(--dur) var(--ease-out);
  }
  .status.off { border-color: rgba(248, 113, 113, 0.3); }
  .status { display: flex; align-items: center; gap: 8px; }
  .status .info { flex: 1; min-width: 0; }
  .status .row { color: var(--text); font-weight: 600; font-size: 13px; margin-bottom: 2px; }

  .power {
    width: 34px; height: 34px; flex: none; display: grid; place-items: center;
    border: 1px solid var(--line); border-radius: 9px; background: var(--card2); color: var(--muted);
    transition: color var(--dur-fast), background-color var(--dur-fast), border-color var(--dur-fast),
      transform var(--dur) var(--ease-spring);
  }
  .power:hover { color: var(--err); background: var(--err-soft); border-color: rgba(248, 113, 113, 0.35); }
  .power:active { transform: scale(0.92); }
</style>
