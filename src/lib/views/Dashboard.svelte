<script lang="ts">
  import { Tween } from "svelte/motion";
  import { cubicOut } from "svelte/easing";
  import { fly, slide } from "svelte/transition";
  import { flip } from "svelte/animate";
  import { app } from "$lib/app.svelte";
  import Icon from "$lib/components/Icon.svelte";
  import StatusDot from "$lib/components/StatusDot.svelte";
  import CopyButton from "$lib/components/CopyButton.svelte";
  import ServiceAlert from "$lib/components/ServiceAlert.svelte";
  import UpdateBanner from "$lib/components/UpdateBanner.svelte";

  // Angka "berhitung" naik saat halaman dibuka dan saat nilainya berubah.
  const jobs = new Tween(0, { duration: 900, easing: cubicOut });
  const queue = new Tween(0, { duration: 600, easing: cubicOut });
  const rate = new Tween(0, { duration: 1100, easing: cubicOut });
  $effect(() => {
    jobs.target = app.stats.jobs;
    queue.target = app.stats.queue;
    rate.target = app.stats.successRate;
  });

  const recent = $derived(app.logs.slice(0, 4));
  const fmtRate = (n: number) => n.toFixed(1).replace(".", ",") + "%";
</script>

<h1 class="rise">Dashboard</h1>
<p class="sub rise">Ringkasan layanan dan printer aktif.</p>

<ServiceAlert />
<UpdateBanner />

<div class="card hero rise" class:off={!app.running} style="--i:1">
  <div>
    <div class="big">
      <StatusDot on={app.running} />
      {#key app.running}
        <span in:fly={{ y: 8, duration: 260, easing: cubicOut }}>{app.running ? "Berjalan" : "Berhenti"}</span>
      {/key}
    </div>
    <div class="addr">
      <small>API untuk aplikasi di perangkat ini</small>
      <div class="url"><code>{app.apiUrl}</code><CopyButton text={app.apiUrl} /></div>
    </div>
    {#if app.netPrinter.enabled && app.netPrinterStatus.active && app.netPrinterStatus.address}
      {@const wifi = `${app.netPrinterStatus.address}:${app.netPrinterStatus.port}`}
      <div class="addr" transition:slide={{ duration: 240, easing: cubicOut }}>
        <small>Printer Wi-Fi untuk perangkat lain (tambahkan sebagai printer LAN)</small>
        <div class="url"><code>{wifi}</code><CopyButton text={wifi} /></div>
      </div>
    {/if}
  </div>
  <button class="btn" class:danger={app.running} class:pri={!app.running} onclick={() => app.toggleService()}>
    {app.running ? "Hentikan Layanan" : "Jalankan Layanan"}
  </button>
</div>

{#if app.queue.enabled}
  <button class="card queue mt rise {app.queueSummary.tone}" style="--i:2" onclick={() => app.go("receipt")}>
    <span class="qic"><Icon name="cloud" /></span>
    <span class="qinfo"><b>Mode Antrean</b><small>{app.queueSummary.text}</small></span>
    <StatusDot on={app.queueSummary.tone === "ok"} />
  </button>
{/if}

<div class="grid g3 mt">
  <div class="card stat rise" style="--i:2"><div class="n">{Math.round(jobs.current)}</div><div class="l">Cetakan sesi ini</div></div>
  <div class="card stat rise" style="--i:3"><div class="n">{Math.round(queue.current)}</div><div class="l">Antrean cetak</div></div>
  <div class="card stat rise" style="--i:4"><div class="n">{fmtRate(rate.current)}</div><div class="l">Tingkat berhasil</div></div>
</div>

<div class="grid g2 mt">
  <div class="card rise" style="--i:5">
    <h3>Printer aktif</h3>
    <div class="active">
      <div class="ic"><Icon name={app.active?.type ?? "printer"} /></div>
      <div class="info">
        {#key app.activePrinter}
          <div class="nm" in:fly={{ x: 10, duration: 280, easing: cubicOut }}>{app.activePrinter}</div>
        {/key}
        <div class="ds">{app.paper} mm · {app.options.autoCut ? "Auto cut aktif" : "Tanpa auto cut"}</div>
      </div>
    </div>
    <div class="row mt">
      <button class="btn pri" disabled={app.printing} onclick={() => app.print()}><Icon name="printer" />{app.printing ? "Mencetak…" : "Test Print"}</button>
      <button class="btn" onclick={() => app.go("printer")}>Ganti printer</button>
    </div>
  </div>

  <div class="card rise" style="--i:6">
    <h3>Aktivitas terbaru</h3>
    {#if recent.length}
      <ul class="feed">
        {#each recent as l (l.id)}
          <li animate:flip={{ duration: 300, easing: cubicOut }} in:fly={{ y: -10, duration: 320, easing: cubicOut }}>
            <span class="t">{l.time}</span><span class="m s-{l.status}">{l.message}</span>
          </li>
        {/each}
      </ul>
    {:else}
      <p class="hint">Belum ada aktivitas.</p>
    {/if}
  </div>
</div>

<style>
  .hero {
    display: flex; align-items: center; justify-content: space-between; gap: 20px;
    background: linear-gradient(135deg, rgba(91, 140, 255, 0.12), rgba(139, 92, 246, 0.08));
    position: relative; overflow: hidden;
  }
  /* lapisan merah memudar masuk saat layanan berhenti */
  .hero::before {
    content: ""; position: absolute; inset: 0; pointer-events: none; opacity: 0;
    background: linear-gradient(135deg, rgba(248, 113, 113, 0.12), rgba(248, 113, 113, 0.03));
    transition: opacity var(--dur-slow) var(--ease-out);
  }
  .hero.off::before { opacity: 1; }
  .hero > * { position: relative; }
  @media (max-width: 760px) {
    .hero { flex-wrap: wrap; gap: 14px; }
    .big { font-size: 22px; }
    .stat .n { font-size: 22px; }
  }
  .big { display: flex; align-items: center; gap: 12px; font-size: 26px; font-weight: 700; height: 39px; }
  .addr { margin-top: 10px; }
  .addr small { display: block; color: var(--muted); font-size: 11.5px; }
  .url { display: flex; align-items: center; gap: 8px; margin-top: 4px; flex-wrap: wrap; }
  .url code {
    background: var(--bg); padding: 4px 10px; border-radius: 7px; border: 1px solid var(--line);
    font: 13px var(--mono); user-select: text;
  }
  .queue {
    display: flex; align-items: center; gap: 14px; width: 100%; text-align: left; padding: 13px 16px;
  }
  .queue:hover { border-color: var(--faint); }
  .queue.err { border-color: rgba(248, 113, 113, 0.35); }
  .qic { width: 36px; height: 36px; border-radius: 10px; background: var(--bg); color: var(--accent); display: grid; place-items: center; flex: none; }
  .queue.err .qic { color: var(--err); }
  .qinfo { flex: 1; min-width: 0; display: flex; flex-direction: column; }
  .qinfo small { color: var(--muted); font-size: 12px; overflow-wrap: anywhere; }
  .queue.err small { color: var(--err); }
  .stat .n { font-size: 28px; font-weight: 700; letter-spacing: -0.02em; font-variant-numeric: tabular-nums; }
  .stat .l { color: var(--muted); font-size: 12px; }

  .active {
    display: flex; align-items: center; gap: 14px; padding: 13px 14px;
    border: 1px solid var(--accent); border-radius: 10px; background: var(--accent-soft);
  }
  .ic { width: 38px; height: 38px; border-radius: 10px; background: var(--bg); display: grid; place-items: center; color: var(--accent); flex: none; }
  .info { min-width: 0; }
  .nm { font-weight: 600; overflow-wrap: anywhere; }
  .ds { font-size: 12px; color: var(--muted); }

  .feed { list-style: none; display: flex; flex-direction: column; }
  .feed li { display: flex; gap: 12px; padding: 7px 0; font-size: 13px; }
  .feed li + li { border-top: 1px solid var(--line); }
  .t { font-family: var(--mono); color: var(--muted); flex: none; }
  .s-err { color: var(--err); }
</style>
