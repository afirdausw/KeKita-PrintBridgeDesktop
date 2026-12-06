<script lang="ts">
  import { app } from "$lib/app.svelte";
  import Icon from "./Icon.svelte";
  import StatusDot from "./StatusDot.svelte";
</script>

<!-- Pengganti title bar + sidebar di layar HP/tablet: merek dan status layanan. -->
<header class="mh">
  <div class="brand">
    <span class="mark"><Icon name="printer" size={16} /></span>
    <span><b>PrintBridge</b>{#if app.client}<small>{app.client}</small>{/if}</span>
  </div>
  <button class="status" class:off={!app.running} onclick={() => app.go("dashboard")} aria-label="Status layanan">
    <StatusDot on={app.running} />{app.running ? "Berjalan" : "Berhenti"}
  </button>
</header>

<style>
  .mh {
    flex: none; display: flex; align-items: center; justify-content: space-between; gap: 12px;
    padding: 10px 16px; background: var(--side); border-bottom: 1px solid var(--line);
  }
  .brand { display: flex; align-items: center; gap: 10px; min-width: 0; }
  .brand b { display: block; font-size: 15px; line-height: 1.2; }
  .brand small { display: block; color: var(--faint); font-size: 11px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .mark {
    width: 30px; height: 30px; border-radius: 9px; display: grid; place-items: center; color: #fff; flex: none;
    background: linear-gradient(135deg, var(--accent), var(--accent2));
  }
  .status {
    display: inline-flex; align-items: center; gap: 8px; flex: none;
    padding: 5px 12px; border-radius: 99px; border: 1px solid var(--line); background: var(--card);
    font-size: 12px; font-weight: 600;
    transition: border-color var(--dur) var(--ease-out);
  }
  .status.off { border-color: rgba(248, 113, 113, 0.35); color: var(--err); }
</style>
