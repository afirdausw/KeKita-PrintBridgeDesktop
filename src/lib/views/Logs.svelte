<script lang="ts">
  import { fly, fade } from "svelte/transition";
  import { flip } from "svelte/animate";
  import { cubicOut } from "svelte/easing";
  import { app } from "$lib/app.svelte";
  import type { LogStatus } from "$lib/types";
  import Icon from "$lib/components/Icon.svelte";

  type Filter = "all" | LogStatus;
  const FILTERS: { id: Filter; label: string }[] = [
    { id: "all", label: "Semua" },
    { id: "ok", label: "Berhasil" },
    { id: "err", label: "Gagal" },
    { id: "info", label: "Info" },
  ];
  const STATUS: Record<LogStatus, [string, string]> = {
    ok: ["b-ok", "Berhasil"], err: ["b-err", "Gagal"], info: ["", "Info"],
  };

  let filter = $state<Filter>("all");
  const rows = $derived(app.logs.filter((l) => filter === "all" || l.status === filter));
  const count = (f: Filter) => (f === "all" ? app.logs.length : app.logs.filter((l) => l.status === f).length);
</script>

<div class="toolbar rise">
  <div><h1>Log</h1><p class="sub">Riwayat aktivitas aplikasi.</p></div>
  <div class="row">
    {#if app.platform !== "android"}
      <button class="btn sm" title="Log harian tersimpan otomatis di folder logs" onclick={() => app.openLogsFolder()}><Icon name="folder" size={14} />Buka folder</button>
    {/if}
    <button class="btn sm" onclick={() => app.exportLogs()}><Icon name="download" size={14} />Ekspor</button>
    <button class="btn sm danger" disabled={!app.logs.length} onclick={() => app.clearLogs()}><Icon name="trash" size={14} />Bersihkan</button>
  </div>
</div>

<div class="chips rise" style="--i:1">
  {#each FILTERS as f}
    <button class="chip" class:on={filter === f.id} onclick={() => (filter = f.id)}>
      {f.label}<span class="c">{count(f.id)}</span>
    </button>
  {/each}
</div>

<div class="card rise" style="--i:2">
  <table class="tbl">
    <thead><tr><th>Waktu</th><th>Printer</th><th>Status</th><th>Pesan</th></tr></thead>
    <tbody>
      {#each rows as l (l.id)}
        <tr
          animate:flip={{ duration: 280, easing: cubicOut }}
          in:fly={{ y: -8, duration: 300, easing: cubicOut }}
          out:fade={{ duration: 160 }}
        >
          <td class="time">{l.time}</td><td class="pr">{l.printer}</td>
          <td><span class="badge {STATUS[l.status][0]}">{STATUS[l.status][1]}</span></td>
          <td class="msg">{l.message}</td>
        </tr>
      {/each}
    </tbody>
  </table>
  {#if !rows.length}
    <p class="empty" in:fade={{ duration: 200, delay: 150 }}>Belum ada log.</p>
  {/if}
</div>

<style>
  .chips { display: flex; gap: 8px; margin-bottom: 14px; flex-wrap: wrap; }
  .chip {
    display: inline-flex; align-items: center; gap: 8px;
    border: 1px solid var(--line); background: none; border-radius: 99px; padding: 5px 8px 5px 14px;
    color: var(--muted); font-size: 12px; font-weight: 600;
    transition: background-color var(--dur) var(--ease-out), color var(--dur) var(--ease-out), border-color var(--dur);
  }
  .chip:hover { color: var(--text); }
  .chip.on { background: var(--accent-soft); border-color: transparent; color: var(--accent); }
  .c { background: var(--card2); border-radius: 99px; padding: 0 7px; font-size: 11px; font-variant-numeric: tabular-nums; }
  .chip.on .c { background: rgba(91, 140, 255, 0.2); }
  .empty { color: var(--faint); text-align: center; padding: 26px 0 8px; }

  /* Layar HP: tiap log jadi kartu dua baris (waktu · printer · status, lalu pesan). */
  @media (max-width: 760px) {
    thead { display: none; }
    tbody tr {
      display: grid; grid-template-columns: auto minmax(0, 1fr) auto; gap: 4px 10px; align-items: center;
      padding: 10px 0; border-top: 1px solid var(--line);
    }
    tbody tr:first-child { border-top: 0; padding-top: 0; }
    td { padding: 0; border: 0; }
    .pr { color: var(--muted); font-size: 12px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    .msg { grid-column: 1 / -1; overflow-wrap: anywhere; }
  }
</style>
